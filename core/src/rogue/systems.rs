//! Sigils with a system of their own around the duel: Magic Mirror (a
//! copy of another sigil each duel), Blank Relic (becomes an Orb), Golden
//! Card Sleeve (coins for using a chosen card), Bounty List (an objective
//! each duel), Pure Chaos (a rolled effect; see `pure_chaos.rs`) and
//! Protection Charm (lifts a curse). Upstream: `campaign_expansion.py`
//! (`prepare_duel`, `finish_duel`, `ensure_bounty`, `bounty_possible`,
//! `bounty_complete`), `golden_cards.py` and `pure_chaos.py`.

use rand::seq::SliceRandom;
use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;
use serde::{Deserialize, Serialize};

use crate::card::{CardDb, CardId, CardKind, Subtype};

use super::sigil::SigilDef;
use super::stats::DuelStats;
use super::{Chosen, Fusion, RogueData, RogueRun, RunEffect};

/// A Bounty List objective (upstream's `BOUNTY_OBJECTIVES`), with the coins
/// it pays, rolled with it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Bounty {
    pub id: String,
    pub title: String,
    pub description: String,
    pub reward: u32,
}

/// Every objective: id, title, description.
pub const BOUNTIES: [(&str, &str, &str); 5] = [
    ("ritual_summon", "Ritual Summon", "Ritual Summon a monster this Duel."),
    ("fusion_summon", "Fusion Summon", "Fusion Summon a monster this Duel."),
    ("five_monsters", "Full Field", "Control at least 5 monsters at once this Duel."),
    ("eleven_activations", "Keep the Pressure", "Activate at least 11 cards or effects this Duel."),
    ("over_3000_atk", "Heavy Hitter", "Control a monster with over 3,000 ATK this Duel."),
];

/// Whether the card pool (`pool`, card ids) can meet objective `id`
/// (upstream's `bounty_possible`): a Fusion Summon needs a Fusion Monster
/// and a card that Fusion Summons; a Ritual Summon a Ritual Monster and a
/// Ritual Spell for it (one naming none works for any). Others: always.
pub fn bounty_possible(db: &CardDb, pool: &[CardId], id: &str) -> bool {
    let cards: Vec<&crate::card::CardData> = pool.iter().filter_map(|id| db.get(*id)).collect();
    match id {
        "fusion_summon" => {
            cards.iter().any(|c| c.is_monster() && c.subtypes.contains(&Subtype::Fusion))
                && cards.iter().any(|c| {
                    !c.subtypes.contains(&Subtype::Fusion)
                        && ["Fusion Summon", "Fusion Monster", "Polymerization"].iter().any(|w| c.text.contains(w))
                        && c.text.contains("Summon")
                })
        }
        "ritual_summon" => {
            let ritual = |c: &&&crate::card::CardData| c.subtypes.contains(&Subtype::Ritual);
            let monsters: Vec<&str> = cards.iter().filter(|c| c.is_monster()).filter(ritual).map(|c| c.name.as_str()).collect();
            if monsters.is_empty() {
                return false;
            }
            let every: Vec<String> = db
                .ids()
                .into_iter()
                .filter_map(|id| db.get(id))
                .filter(|c| c.is_monster() && c.subtypes.contains(&Subtype::Ritual))
                .map(|c| c.name.clone())
                .collect();
            cards.iter().filter(|c| c.kind == CardKind::Spell).filter(ritual).any(|s| {
                let named: Vec<&String> = every.iter().filter(|n| s.text.contains(&format!("\"{n}\""))).collect();
                named.is_empty() || named.iter().any(|n| monsters.contains(&n.as_str()))
            })
        }
        _ => true,
    }
}

/// Whether a duel with `stats` met objective `b` (upstream's
/// `bounty_complete`).
pub fn bounty_met(b: &Bounty, stats: &DuelStats) -> bool {
    match b.id.as_str() {
        "ritual_summon" => stats.ritual_summons > 0,
        "fusion_summon" => stats.fusion_summons > 0,
        "five_monsters" => stats.most_monsters >= 5,
        "eleven_activations" => stats.activations() >= 11,
        "over_3000_atk" => stats.highest_atk > 3000,
        _ => false,
    }
}

/// A seed from a run's progress and `salt` (upstream seeds these rolls
/// from the run's start, loop and round).
fn run_seed(run: &RogueRun, salt: u64, extra: u64) -> u64 {
    let parts = [run.curse_seed, run.round as u64, run.stats.duels as u64, extra, salt];
    parts.iter().fold(0xcbf2_9ce4_8422_2325u64, |h, &p| (h ^ p).wrapping_mul(0x100_0000_01b3).rotate_left(17))
}

impl RogueRun {
    /// `s`, or Pure Chaos's rolled effect for Pure Chaos.
    pub fn as_rolled<'a>(&'a self, s: &'a SigilDef) -> &'a SigilDef {
        match &self.chaos {
            Some(c) if s.run.contains(&RunEffect::PureChaos) => &c.sigil,
            _ => s,
        }
    }

    /// What held sigil `s` does now, for the screens: its text (Pure
    /// Chaos's rolled one), then what its choice, copy or objective is
    /// ("Chosen: Dragon.", "Copying Merchant Urn this Duel.", the bounty).
    pub fn sigil_text(&self, data: &RogueData, db: Option<&CardDb>, s: &SigilDef) -> String {
        let mut out = self.as_rolled(s).text();
        if let Some(c) = self.chosen.get(&s.id) {
            out += &format!(" Chosen: {}.", c.label(db));
        }
        for e in &s.run {
            match e {
                RunEffect::MirrorSigil { .. } => {
                    if let Some(copy) = self.mirrored(data) {
                        out += &format!(" Copying \"{}\" until the next Duel starts.", copy.name);
                    }
                }
                RunEffect::Bounty { .. } => {
                    if let Some(b) = &self.bounty {
                        out += &format!(" Bounty: {} ({} coins). {}", b.title, b.reward, b.description);
                    }
                }
                RunEffect::Choose { pick: super::ChoiceKind::DeckCard, .. } if !self.chosen.contains_key(&s.id) => {
                    out += " No card marked yet: mark one in your trunk.";
                }
                _ => {}
            }
        }
        out
    }

    fn effects_of<'a>(&'a self, data: &'a RogueData) -> impl Iterator<Item = (&'a SigilDef, &'a RunEffect)> + 'a {
        self.held(data).flat_map(|s| s.run.iter().map(move |e| (s, e)))
    }

    /// The sigil Magic Mirror copies this duel, if it is held and so is
    /// the copy.
    pub fn mirrored<'a>(&'a self, data: &'a RogueData) -> Option<&'a SigilDef> {
        let id = self.mirror_copy.as_deref()?;
        let has_mirror = self.effects_of(data).any(|(_, e)| matches!(e, RunEffect::MirrorSigil { .. }));
        let copy = self.held(data).find(|s| s.id == id)?;
        has_mirror.then(|| self.as_rolled(copy))
    }

    /// As a duel starts: Magic Mirror copies 1 random other held sigil
    /// (none listed in its `except`) until the next duel starts. Copycat
    /// Mirror copies the one chosen ([`RogueRun::ask_copy`]), else its only
    /// option, else a random one.
    pub fn begin_duel(&mut self, data: &RogueData, seed: u64) {
        let mirror = self.effects_of(data).find_map(|(s, e)| match e {
            RunEffect::MirrorSigil { except, choose } => Some((s.id.clone(), except.clone(), *choose)),
            _ => None,
        });
        self.mirror_copy = mirror.and_then(|(me, except, choose)| {
            let others = self.copy_candidates(data, &me, &except);
            if choose && let Some(c) = self.copy_choice.as_ref().filter(|c| others.contains(c)) {
                return Some(c.clone());
            }
            others.choose(&mut ChaCha8Rng::seed_from_u64(seed ^ 0x6d69_7272_6f72)).cloned()
        });
    }

    /// Whether Lucky Loot gives nothing to this run's duelist: Copycat
    /// and Dueling Engine (upstream's `copies_deck` / `engine_deck`).
    pub fn loot_excluded(&self) -> bool {
        matches!(self.character.as_deref(), Some("copycat" | "dueling_engine"))
    }

    /// The held sigils mirror `me` may copy, in the order gained: not
    /// itself, a mirror, or one in `except`.
    fn copy_candidates(&self, data: &RogueData, me: &str, except: &[String]) -> Vec<String> {
        self.held(data)
            .filter(|s| s.id != me && !except.contains(&s.id))
            .filter(|s| !s.run.iter().any(|e| matches!(e, RunEffect::MirrorSigil { .. })))
            .map(|s| s.id.clone())
            .collect()
    }

    /// What Copycat Mirror may copy in the next duel (none: no such mirror).
    pub fn copy_options(&self, data: &RogueData) -> Vec<String> {
        let mirror = self.effects_of(data).find_map(|(s, e)| match e {
            RunEffect::MirrorSigil { except, choose: true } => Some((s.id.clone(), except.clone())),
            _ => None,
        });
        mirror.map_or_else(Vec::new, |(me, except)| self.copy_candidates(data, &me, &except))
    }

    /// Before a duel: if Copycat Mirror has 2 or more sigils to copy and
    /// none chosen, ask which (a pending choice). Returns whether it asks.
    pub fn ask_copy(&mut self, data: &RogueData) -> bool {
        let options = self.copy_options(data);
        if options.len() < 2 || self.copy_choice.as_ref().is_some_and(|c| options.contains(c)) {
            return false;
        }
        if self.pending.iter().any(|p| p.kind == super::ChoiceKind::CopySigil) {
            return true;
        }
        let sigil = self
            .effects_of(data)
            .find_map(|(s, e)| matches!(e, RunEffect::MirrorSigil { choose: true, .. }).then(|| s.id.clone()))
            .expect("checked");
        self.pending.push(super::PendingChoice { sigil, kind: super::ChoiceKind::CopySigil, options, count: 0, rerolls: 0 });
        true
    }

    /// Answer Copycat Mirror's waiting choice: copy `sigil` next duel.
    #[allow(clippy::result_unit_err)]
    pub fn answer_copy(&mut self, sigil: &str) -> Result<(), ()> {
        let p = self.pending.first().filter(|p| p.kind == super::ChoiceKind::CopySigil).ok_or(())?;
        if !p.options.iter().any(|o| o == sigil) {
            return Err(());
        }
        self.pending.remove(0);
        self.copy_choice = Some(sigil.to_string());
        Ok(())
    }

    /// The sigils in force under Relic Seal: the held ones not at a
    /// `sealed` index, then Magic Mirror's copy if the Mirror is kept
    /// (upstream's `duel_run`).
    pub fn unsealed<'a>(&'a self, data: &'a RogueData, sealed: &[usize]) -> Vec<&'a SigilDef> {
        let kept: Vec<&SigilDef> =
            self.held(data).enumerate().filter(|(i, _)| !sealed.contains(i)).map(|(_, s)| self.as_rolled(s)).collect();
        let mirror_kept = kept.iter().any(|s| s.run.iter().any(|e| matches!(e, RunEffect::MirrorSigil { .. })));
        let copy = self.mirrored(data).filter(|_| mirror_kept);
        kept.into_iter().chain(copy).collect()
    }

    /// The indices (into `curses`) Protection Charm lifts for the next
    /// Shadow Duel: `count` random ones, none if Relic Seal is among them.
    pub fn warded_curses(&self, data: &RogueData) -> Vec<usize> {
        let count: u32 = self
            .held(data)
            .flat_map(|s| &s.run)
            .map(|e| match e {
                RunEffect::WardCurses { count } => *count,
                _ => 0,
            })
            .sum();
        if count == 0 || self.curses.is_empty() || self.curses.iter().any(|c| c == "relic_seal") {
            return Vec::new();
        }
        let mut rng = ChaCha8Rng::seed_from_u64(self.curse_seed ^ 0x6368_6172_6d ^ ((self.round as u64) << 40));
        let mut at: Vec<usize> = (0..self.curses.len()).collect();
        at.shuffle(&mut rng);
        at.truncate(count as usize);
        at.sort_unstable();
        at
    }

    /// The curses in force in the next Shadow Duel: the run's, less those
    /// Protection Charm lifts.
    pub fn duel_curses(&self, data: &RogueData) -> Vec<String> {
        let lifted = self.warded_curses(data);
        self.curses.iter().enumerate().filter(|(i, _)| !lifted.contains(i)).map(|(_, c)| c.clone()).collect()
    }

    /// After a duel: a held Blank Relic becomes the Orb of the most common
    /// Attribute among the monsters of `deck` (each copy counts; a tie goes
    /// to the first seen), or its default Orb. Returns the fusion the Orb
    /// completed, if any.
    pub fn become_orb(&mut self, data: &RogueData, db: &CardDb, deck: &[CardId]) -> Option<Fusion> {
        let (blank, orbs, default) = self.effects_of(data).find_map(|(s, e)| match e {
            RunEffect::BecomeOrb { orbs, default } => Some((s.id.clone(), orbs.clone(), default.clone())),
            _ => None,
        })?;
        let mut counts: Vec<(String, usize)> = Vec::new();
        for c in deck.iter().filter_map(|id| db.get(*id)).filter(|c| c.is_monster()) {
            let Some(a) = c.attribute.as_ref().map(|a| a.to_lowercase()) else { continue };
            match counts.iter_mut().find(|(x, _)| *x == a) {
                Some((_, n)) => *n += 1,
                None => counts.push((a, 1)),
            }
        }
        let most = counts.iter().map(|(_, n)| *n).max().unwrap_or(0);
        let top = counts.iter().find(|(_, n)| *n == most && most > 0).map(|(a, _)| a.clone());
        let orb = top.and_then(|a| orbs.get(&a).cloned()).unwrap_or(default);
        self.sigils.retain(|s| data.sigil(s).is_none_or(|d| d.id != blank));
        self.blank_became = Some(orb.clone());
        self.add_sigil(data, &orb)
    }

    /// Roll Bounty List's objective for the next duel: one the card pool
    /// (`pool`) can meet, not the last duel's when another is left, paying
    /// the sigil's `min` to `max` coins. Nothing (and none kept) without
    /// Bounty List.
    pub fn roll_bounty(&mut self, db: &CardDb, data: &RogueData, pool: &[CardId], seed: u64) {
        let Some((min, max)) = self.effects_of(data).find_map(|(_, e)| match e {
            RunEffect::Bounty { min, max } => Some((*min, *max)),
            _ => None,
        }) else {
            self.bounty = None;
            return;
        };
        let previous = self.last_bounty.as_ref().map(|(b, _)| b.id.clone());
        let possible: Vec<&(&str, &str, &str)> = BOUNTIES.iter().filter(|b| bounty_possible(db, pool, b.0)).collect();
        let fresh: Vec<&(&str, &str, &str)> = possible.iter().copied().filter(|b| Some(b.0) != previous.as_deref()).collect();
        let all: Vec<&(&str, &str, &str)> = BOUNTIES.iter().collect();
        let choices = if !fresh.is_empty() { fresh } else if !possible.is_empty() { possible } else { all };
        let mut rng = ChaCha8Rng::seed_from_u64(seed ^ 0x626f_756e_7479);
        let pick = choices[rng.gen_range(0..choices.len())];
        self.bounty = Some(Bounty {
            id: pick.0.into(),
            title: pick.1.into(),
            description: pick.2.into(),
            reward: rng.gen_range(min.min(max)..=max.max(min)),
        });
    }

    /// The run's own seed for the rolls between duels (`salt` keeps them
    /// apart).
    pub fn between_seed(&self, salt: u64, extra: u64) -> u64 {
        run_seed(self, salt, extra)
    }

    /// The data's Pure Chaos (the sigil with a `pure_chaos` effect).
    fn chaos_base<'a>(&self, data: &'a RogueData) -> Option<&'a SigilDef> {
        data.sigils.iter().find(|s| s.run.contains(&RunEffect::PureChaos))
    }

    /// Roll a new Pure Chaos effect for `deck` (Main and Extra Deck, one id
    /// per copy), avoiding the last one's kind.
    pub fn roll_chaos(&mut self, db: &CardDb, data: &RogueData, deck: &[CardId], seed: u64) {
        let Some(base) = self.chaos_base(data) else { return };
        let avoid = self.chaos.as_ref().map(|c| c.template.clone());
        let mut rng = ChaCha8Rng::seed_from_u64(seed ^ 0x6368_616f_73);
        let attributes = self.transplants(data);
        self.chaos = super::pure_chaos::generate(db, base, deck, &mut rng, avoid.as_deref(), &attributes);
    }

    /// Keep a Pure Chaos effect for `deck`: roll one if there is none, or
    /// if the kept one no longer works with any of its cards (a Deck edit),
    /// is about an Attribute a Transplant sigil took away, or has no script
    /// that compiles (one from an older version of the game).
    pub fn ensure_chaos(&mut self, db: &CardDb, data: &RogueData, deck: &[CardId]) {
        let attributes = self.transplants(data);
        if deck.is_empty() || self.chaos.as_ref().is_some_and(|c| c.touches_deck(deck) && c.keeps_attribute(&attributes) && c.compiles(db)) {
            return;
        }
        let seed = self.between_seed(0x656e_7375_7265, deck.len() as u64);
        self.roll_chaos(db, data, deck, seed);
    }

    /// The sigils' coins for a won duel's choices and objectives: Golden
    /// Card Sleeve (`coins` each time the chosen card was Summoned, Set or
    /// activated) and Bounty List (its reward if met).
    pub(super) fn system_coins(&self, data: &RogueData, stats: &DuelStats, mut line: impl FnMut(&str, String, u32)) {
        // Held, not copied: a Mirror's copy pays no more (upstream checks
        // these relics are owned at all).
        for s in self.held(data) {
            for e in &s.run {
                match e {
                    RunEffect::UseCoins { coins } => {
                        let Some(Chosen::Card(card)) = self.chosen.get(&s.id) else { continue };
                        let hits = stats.used_by.get(card).copied().unwrap_or(0);
                        if hits > 0 {
                            line(&s.name, format!("chosen card used {hits} times"), hits * coins);
                        }
                    }
                    RunEffect::Bounty { .. } => {
                        if let Some(b) = self.bounty.as_ref().filter(|b| bounty_met(b, stats)) {
                            line(&s.name, format!("bounty met: {}", b.title), b.reward);
                        }
                    }
                    _ => {}
                }
            }
        }
    }
}
