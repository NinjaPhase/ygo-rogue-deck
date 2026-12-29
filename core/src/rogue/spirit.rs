//! Spirit Mode's side of a run (`docs/spirit/SPIRIT_MODE.md`). A Spirit run
//! is a [`RogueRun`] on its own data ([`RogueData::load_spirit`]), played as
//! a Duel Spirit: its sigils go in a few slots, those of one group wake it,
//! and each won Shadow Duel gives the Spirit a buff.
//!
//! `RogueRun::sigils` are the ones in slots, the only ones in force; what
//! doesn't fit is a spare, put in and out between Duels.

use rand::SeedableRng;
use rand::seq::SliceRandom;
use rand_chacha::ChaCha8Rng;
use serde::{Deserialize, Serialize};

use crate::card::{CardDb, CardId};
use crate::engine::{DuelSpirit, SigilCard, TOP_RANK};

use super::data::RogueData;
use super::run::{RogueRun, Stage};
use super::sigil::{SigilDef, SigilKind};

/// Sigil slots at the start; each won Shadow Duel opens another.
pub const START_SLOTS: usize = 3;
/// The slots the Shadow Duels open (Wider Circuit's comes on top).
pub const BOSS_SLOTS: usize = 2;
/// Buffs offered after a won Shadow Duel, and how many of them are the
/// Spirit's own.
pub const BUFF_CHOICES: usize = 3;
pub const OWN_BUFFS: usize = 2;
/// Rerolls of a buff offer.
pub const BUFF_REROLLS: u32 = 1;

/// Sigils that were taken out of the game, and what they cost: a run from
/// before gets its coins back.
const RETIRED: [(&str, u32); 3] = [("runesmiths_hammer", 70), ("runed_blade", 85), ("tea_set", 80)];

/// What a Spirit run keeps besides a Rogue run's.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SpiritRun {
    /// Sigils owned and in no slot (ids).
    #[serde(default)]
    pub spares: Vec<String>,
    /// The buffs gained, oldest first (ids).
    #[serde(default)]
    pub buffs: Vec<String>,
    /// The sigils that were in slots in the last Duel: what the shop after
    /// it goes by (Loyalty Card, Shop Sign), not those put in since.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub fought: Vec<String>,
    /// The cards won from the card roulette, each once, in order.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub won: Vec<CardId>,
    /// The buffs to choose from after a won Shadow Duel.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub offer: Option<BuffOffer>,
}

/// One of `options` must be taken before the shop or the next Duel.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BuffOffer {
    pub options: Vec<String>,
    pub rerolls_left: u32,
}

/// A group and how far some sigils bring it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GroupRank<'a> {
    pub group: &'a SigilDef,
    /// Its sigils among them.
    pub count: usize,
    /// 0 (not active) to 3.
    pub rank: u32,
}

/// The Rank of a group with `count` sigils in slots: I with 2, II with 3,
/// III with 4 or more.
pub fn group_rank(count: usize) -> u32 {
    (count as u32).saturating_sub(1).min(TOP_RANK)
}

impl RogueData {
    /// Spirit Mode's data: its runs are played as Duel Spirits.
    pub fn is_spirit(&self) -> bool {
        self.characters.iter().any(|c| c.spirit.is_some())
    }

    /// The groups any of `sigils` belong to, the highest Rank first, then
    /// the most sigils, then as the data has them.
    pub fn group_ranks<'a>(&'a self, sigils: &[String]) -> Vec<GroupRank<'a>> {
        let mut out: Vec<GroupRank> = self
            .sigils
            .iter()
            .filter(|g| g.kind == SigilKind::Group)
            .map(|group| {
                let count = sigils.iter().filter_map(|id| self.sigil(id)).map(|s| s.groups.iter().filter(|g| **g == group.id).count()).sum();
                GroupRank { group, count, rank: group_rank(count) }
            })
            .filter(|g| g.count > 0)
            .collect();
        out.sort_by_key(|g| std::cmp::Reverse((g.rank, g.count)));
        out
    }
}

impl RogueRun {
    /// The sigils owned and in no slot (none in Rogue Mode).
    pub fn spares(&self) -> &[String] {
        self.spirit.as_ref().map_or(&[], |s| &s.spares)
    }

    /// The cards won from the card roulette this run.
    pub fn won_cards(&self) -> &[CardId] {
        self.spirit.as_ref().map_or(&[], |s| &s.won)
    }

    /// Every sigil owned: in slots, then the spares.
    pub fn all_sigils(&self) -> Vec<String> {
        self.sigils.iter().chain(self.spares()).cloned().collect()
    }

    /// The sigils whose effects on the shop hold: in a Spirit run those that
    /// were in slots in the last Duel, else every one owned.
    pub fn shop_sigils(&self) -> &[String] {
        self.spirit.as_ref().map_or(&self.sigils, |s| &s.fought)
    }

    /// A Duel was played with the sigils now in slots.
    pub fn note_fought(&mut self) {
        if let Some(s) = self.spirit.as_mut() {
            s.fought = self.sigils.clone();
        }
    }

    /// The buffs gained.
    pub fn buffs<'a>(&'a self, data: &'a RogueData) -> impl Iterator<Item = &'a SigilDef> + 'a {
        // Manifest was a buff before it was a group.
        self.spirit.iter().flat_map(|s| &s.buffs).filter_map(|id| data.sigil(id)).filter(|b| b.kind == SigilKind::Buff)
    }

    /// Bring an older Spirit run up to date: sigils no longer in the game
    /// are gone, their coins returned (the answer), and a buff that is none
    /// any more is chosen again.
    pub(crate) fn retire(&mut self, data: &RogueData, seed: u64) -> u32 {
        let is_buff = |id: &String| data.sigil(id).is_none_or(|b| b.kind == SigilKind::Buff);
        let Some(s) = self.spirit.as_mut() else { return 0 };
        let mut coins = 0;
        for ids in [&mut self.sigils, &mut s.spares] {
            ids.retain(|id| {
                let gone = RETIRED.iter().find(|(r, _)| r == id && data.sigil(id).is_none());
                coins += gone.map_or(0, |g| g.1);
                gone.is_none()
            });
        }
        if let Some(shop) = &mut self.shop {
            shop.sigils.retain(|(id, _)| data.sigil(id).is_some());
        }
        let had = s.buffs.len();
        s.buffs.retain(is_buff);
        let lost = s.buffs.len() < had;
        let stale = s.offer.as_ref().filter(|o| !o.options.iter().all(is_buff)).map(|o| o.rerolls_left);
        if let Some(left) = stale {
            let options = self.roll_buffs(data, &[], seed);
            if let Some(s) = self.spirit.as_mut() {
                s.offer = (!options.is_empty()).then_some(BuffOffer { options, rerolls_left: left });
            }
        } else if lost && self.buff_offer().is_none() {
            self.offer_buffs(data, seed);
        }
        coins
    }

    /// The run's Duel Spirit (`None`: not chosen, or not a Spirit run).
    pub fn duel_spirit<'a>(&self, data: &'a RogueData) -> Option<(&'a super::CharacterDef, &'a super::SpiritDef)> {
        let c = data.character(self.character.as_deref()?)?;
        Some((c, c.spirit.as_ref()?))
    }

    /// How many sigils are in force at most (a Rogue run: any number).
    pub fn slots(&self, data: &RogueData) -> usize {
        if self.spirit.is_none() {
            return usize::MAX;
        }
        START_SLOTS + (self.bosses_beaten as usize).min(BOSS_SLOTS) + self.buffs(data).map(|b| b.slots).sum::<usize>()
    }

    /// The groups of the sigils in slots, with their Ranks (before what a
    /// Duel changes: True Form).
    pub fn group_ranks<'a>(&self, data: &'a RogueData) -> Vec<GroupRank<'a>> {
        self.group_ranks_with(data, &self.sigils)
    }

    /// [`Self::group_ranks`] with `sigils` in the slots. The Spirit's passive
    /// may count as sigils itself (Gaia the Dragon Champion's as 2).
    pub fn group_ranks_with<'a>(&self, data: &'a RogueData, sigils: &[String]) -> Vec<GroupRank<'a>> {
        let passive = self.duel_spirit(data).map(|(_, s)| s.passive.clone());
        data.group_ranks(&sigils.iter().cloned().chain(passive).collect::<Vec<_>>())
    }

    /// Sigils can be put in and out of slots: between Duels.
    pub fn can_change_slots(&self) -> bool {
        self.spirit.is_some() && self.stage == Stage::Ready && !self.in_duel
    }

    /// Put spare `spare` in a free slot, or, with `slot`, in that one, whose
    /// sigil becomes a spare in its place. `Err`: no such spare or slot, no
    /// free slot, or a Duel is on.
    #[allow(clippy::result_unit_err)]
    pub fn put_in(&mut self, data: &RogueData, spare: usize, slot: Option<usize>) -> Result<(), ()> {
        let slots = self.slots(data);
        if !self.can_change_slots() || spare >= self.spares().len() {
            return Err(());
        }
        let Some(s) = self.spirit.as_mut() else { return Err(()) };
        match slot.filter(|&i| i < self.sigils.len()) {
            Some(i) => std::mem::swap(&mut self.sigils[i], &mut s.spares[spare]),
            None if self.sigils.len() < slots && slot.is_none_or(|i| i < slots) => self.sigils.push(s.spares.remove(spare)),
            None => return Err(()),
        }
        Ok(())
    }

    /// Take the sigil in slot `slot` out: it becomes a spare.
    #[allow(clippy::result_unit_err)]
    pub fn take_out(&mut self, slot: usize) -> Result<(), ()> {
        if !self.can_change_slots() || slot >= self.sigils.len() {
            return Err(());
        }
        let id = self.sigils.remove(slot);
        self.spirit.as_mut().ok_or(())?.spares.push(id);
        Ok(())
    }

    /// The buffs that can be offered now: the Spirit's own, and any
    /// Spirit's.
    fn buff_pools(&self, data: &RogueData, but: &[String]) -> [Vec<String>; 2] {
        let has = |id: &String| self.spirit.as_ref().is_some_and(|s| s.buffs.contains(id)) || but.contains(id);
        let open = |b: &&SigilDef| b.kind == SigilKind::Buff && b.implemented && !has(&b.id) && self.bosses_beaten >= b.after_bosses;
        let own = |b: &SigilDef| b.spirit.is_some() && b.spirit == self.character;
        let pool = |mine: bool| data.sigils.iter().filter(open).filter(|b| if mine { own(b) } else { b.spirit.is_none() }).map(|b| b.id.clone()).collect();
        [pool(true), pool(false)]
    }

    /// [`BUFF_CHOICES`] buffs, [`OWN_BUFFS`] of them the Spirit's own; with
    /// too few of one kind left, more of the other. None of `but`.
    fn roll_buffs(&self, data: &RogueData, but: &[String], seed: u64) -> Vec<String> {
        let mut rng = ChaCha8Rng::seed_from_u64(seed ^ 0x7370_6972_6974);
        let [mut own, mut any] = self.buff_pools(data, but);
        own.shuffle(&mut rng);
        any.shuffle(&mut rng);
        let more = own.split_off(own.len().min(OWN_BUFFS));
        let mut out = own;
        out.extend(any.into_iter().chain(more).take(BUFF_CHOICES - out.len()));
        out
    }

    /// After a won Shadow Duel the run goes on from: offer buffs, and hold
    /// the shop back until one is taken.
    pub fn offer_buffs(&mut self, data: &RogueData, seed: u64) {
        let options = self.roll_buffs(data, &[], seed);
        if self.stage != Stage::Ready || options.is_empty() {
            return;
        }
        if let Some(s) = self.spirit.as_mut() {
            s.offer = Some(BuffOffer { options, rerolls_left: BUFF_REROLLS });
            self.shop = None;
        }
    }

    pub fn buff_offer(&self) -> Option<&BuffOffer> {
        self.spirit.as_ref()?.offer.as_ref()
    }

    /// Other buffs, none of those on offer (`Err`: no offer, no reroll
    /// left, or no others).
    #[allow(clippy::result_unit_err)]
    pub fn reroll_buffs(&mut self, data: &RogueData, seed: u64) -> Result<(), ()> {
        let last = self.buff_offer().filter(|o| o.rerolls_left > 0).ok_or(())?.clone();
        let options = self.roll_buffs(data, &last.options, seed);
        if options.is_empty() {
            return Err(());
        }
        self.log_buffs(last.options, None);
        self.spirit.as_mut().ok_or(())?.offer = Some(BuffOffer { options, rerolls_left: last.rerolls_left - 1 });
        Ok(())
    }

    /// Take buff `id` from the offer.
    #[allow(clippy::result_unit_err)]
    pub fn choose_buff(&mut self, id: &str) -> Result<(), ()> {
        if !self.buff_offer().is_some_and(|o| o.options.iter().any(|x| x == id)) {
            return Err(());
        }
        let options = self.buff_offer().map(|o| o.options.clone()).unwrap_or_default();
        self.log_buffs(options, Some(&id.to_string()));
        let s = self.spirit.as_mut().ok_or(())?;
        s.buffs.push(id.to_string());
        s.offer = None;
        Ok(())
    }

    /// What the Spirit brings to a Duel besides the sigils in slots: its
    /// passive, the active groups and the buffs, and itself. The coins are
    /// the save's (`SaveData::bring_coins`).
    pub fn spirit_in_duel(&self, data: &RogueData, db: &CardDb) -> Option<(DuelSpirit, Vec<SigilCard>)> {
        let (_, spirit) = self.duel_spirit(data)?;
        let mut cards: Vec<SigilCard> = data.sigil(&spirit.passive).and_then(|p| p.duel_card(db)).into_iter().collect();
        let mut groups = Vec::new();
        for g in self.group_ranks(data).into_iter().filter(|g| g.rank > 0) {
            if let Some(c) = g.group.duel_card(db) {
                groups.push(c.id.clone());
                cards.push(SigilCard { carried: g.rank, ..c });
            }
        }
        cards.extend(self.buffs(data).filter_map(|b| b.duel_card(db)));
        Some((DuelSpirit { card: spirit.card, races: spirit.races.clone(), max_level: spirit.max_level, groups, coins: 0, won: self.won_cards().to_vec() }, cards))
    }
}
