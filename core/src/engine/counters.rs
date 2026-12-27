//! Spell Counters (Breaker the Magical Warrior, Royal Magical Library):
//! which cards can hold them, placing and removing them, a card gaining one
//! as a Spell Card resolves, and a cost that removes them from a player's
//! field, the player choosing from where (rule `spell-counters`).

use super::sigils::News;
use super::*;
use crate::script::op::{event, players_rule, rule};

impl Duel {
    /// The face-up card at `r` can hold Spell Counters now: the most
    /// (0: no limit), and whether it gains one as each Spell Card resolves.
    /// A card whose effects are negated holds none. An Equip Card on a
    /// monster can by its player's sigil too (Inlaid Gem), negated or not.
    pub(super) fn spell_counter_kind(&self, r: CardRef) -> Option<(u32, bool)> {
        let f = self.field_card(r).filter(|f| f.position.is_face_up())?;
        let own = self.card(f.card)?.continuous().find_map(|c| match *c {
            Continuous::SpellCounters { max, per_spell } => Some((max, per_spell)),
            _ => None,
        });
        // A Dragon equipped with a Normal Spell Card (Spelleater), on top of
        // its own.
        if let Some(most) = self.swallowed_counters(r) {
            return Some(match own.filter(|_| !self.negated_at(r)) {
                Some((0, per)) => (0, per),
                Some((max, per)) => (max.max(most), per),
                None => (most, false),
            });
        }
        match own {
            Some(found) => (!self.negated_at(r)).then_some(found),
            None if r.loc == Location::SpellTrap && f.equipped_to.is_some() && !f.tie.link => {
                self.players_rules(r.player, players_rule::EQUIPS_HOLD_COUNTERS).into_iter().max().map(|max| (max as u32, false))
            }
            None => None,
        }
    }


    /// How many more Spell Counters the card at `r` can be given now
    /// (`u32::MAX`: no limit).
    pub(super) fn spell_counter_room(&self, r: CardRef) -> u32 {
        match self.spell_counter_kind(r) {
            Some((0, _)) => u32::MAX,
            Some((max, _)) => max.saturating_sub(self.field_card(r).map_or(0, |f| f.spell_counters)),
            None => 0,
        }
    }

    /// Place up to `n` Spell Counters on the card at `r`, no more than it
    /// can hold: how many.
    pub(super) fn add_spell_counters(&mut self, r: CardRef, n: u32) -> u32 {
        let n = n.min(self.spell_counter_room(r));
        if n > 0
            && let Some(f) = self.field_card_mut(r)
        {
            f.spell_counters += n;
            // One that counts Spell Cards answers these too, with no Spell
            // Card's player (rule `tower-of-babel`).
            let (t, id) = (f.tracked(), f.card);
            if self.live_rules(rule::COUNTS_SPELLS).iter().any(|&(at, _)| at == r) {
                self.lasting.counted_for.retain(|&(u, _)| u != t);
                self.spawn_trigger(r, id, Trigger::SpellCounted, None);
            }
        }
        n
    }

    /// The card at `r` is leaving the field with Spell Counters on it: heard
    /// once it has (Moonlit Basin).
    pub(super) fn counters_leaving(&mut self, r: CardRef) {
        let n = self.field_card(r).map_or(0, |f| f.spell_counters);
        if n > 0 && !self.no_sigils() {
            let found = self.sigils_answering(event::COUNTERS_LEFT_FIELD, r.player, 0, None, News::amount(n as i32));
            self.sigils_hear_left(r, found);
        }
    }

    /// The cards on the field that gain a Spell Counter when a Spell Card
    /// activated now resolves (rule `spell-counters`): face-up now.
    pub(super) fn spell_counter_watchers(&self) -> Vec<Tracked> {
        self.all_field_refs().into_iter().filter(|&r| self.spell_counter_kind(r).is_some_and(|(_, per)| per)).filter_map(|r| self.tracked(r)).collect()
    }

    /// Every card zone on both fields.
    fn all_field_refs(&self) -> Vec<CardRef> {
        (0..2)
            .flat_map(|p| {
                (0..MONSTER_ZONES)
                    .map(move |z| CardRef::monster(p, z))
                    .chain((0..SPELL_TRAP_ZONES).map(move |z| CardRef::spell_trap(p, z)))
                    .chain(std::iter::once(CardRef::field_zone(p)))
            })
            .filter(|&r| self.field_card(r).is_some())
            .collect()
    }

    /// A Spell Card's activation resolved: each card that watched it gains
    /// a Spell Counter, if it is still that card, face-up, and can hold one.
    pub(super) fn spell_counters_on_resolve(&mut self, link: &Link) {
        for &t in &link.spell_watchers {
            if let Some(r) = self.find(t).filter(|&r| is_field(r.loc))
                && self.spell_counter_kind(r).is_some_and(|(_, per)| per)
            {
                self.add_spell_counters(r, 1);
            }
        }
    }

    /// A card that can't hold Spell Counters now loses those it has (Skill
    /// Drain on Breaker the Magical Warrior): a state check.
    pub(super) fn drop_spell_counters(&mut self) {
        for r in self.all_field_refs() {
            // A negated Spell or Trap keeps its counters (Pitch-Black Power
            // Stone under Royal Decree); a negated monster loses them (Skill
            // Drain).
            let kept = r.loc != Location::Monster
                && self.field_card(r).is_some_and(|f| f.position.is_face_up())
                && self.card_at(r).and_then(|c| self.card(c)).is_some_and(|c| c.continuous().any(|k| matches!(k, Continuous::SpellCounters { .. })));
            if !kept && self.field_card(r).is_some_and(|f| f.spell_counters > 0) && self.spell_counter_kind(r).is_none()
                && let Some(f) = self.field_card_mut(r)
            {
                f.spell_counters = 0;
            }
        }
    }

    /// The Spell Counters on `p`'s face-up cards, each card as often as it
    /// has them, less those `taken` already.
    fn counters_left(&self, p: PlayerId, taken: &[CardRef]) -> Vec<(CardRef, u32)> {
        self.all_field_refs()
            .into_iter()
            .filter(|r| r.player == p)
            .filter_map(|r| {
                let have = self.field_card(r).filter(|f| f.position.is_face_up()).map_or(0, |f| f.spell_counters);
                let left = have.saturating_sub(taken.iter().filter(|&&t| t == r).count() as u32);
                (left > 0).then_some((r, left))
            })
            .collect()
    }

    /// The player of the link at `li` picks, one at a time, the cards its
    /// cost removes Spell Counters from, while there is a choice: whether
    /// they are asked (the rest are taken as they must be).
    pub(super) fn ask_counter_cost(&mut self, li: usize) -> bool {
        let Some((p, n, None)) = self.counter_cost(li) else { return false };
        let n = n.saturating_sub(self.lasting.sigils.from_spirit.unwrap_or(0));
        loop {
            let need = n.saturating_sub(self.counter_picks.len() as u32);
            if need == 0 {
                return false;
            }
            let left = self.counters_left(p, &self.counter_picks);
            let total: u32 = left.iter().map(|&(_, k)| k).sum();
            if total < need {
                return false;
            }
            // No choice: every counter left goes, or all are on one card.
            if total == need || left.len() == 1 {
                let r = left[0].0;
                self.counter_picks.push(r);
                continue;
            }
            let (me, id) = (self.chain[li].player, self.chain[li].card);
            let done = self.counter_picks.len() as u32 + 1;
            let options = left.into_iter().map(|(r, _)| r).collect();
            self.picking = Some(Picking::new(me, id, format!("Choose a card to remove a Spell Counter from ({done} of {n})"), options, 1, 1));
            self.counter_cost_link = Some(li);
            return true;
        }
    }

    /// The most Spell Counters `p`'s Duel Spirit can give for those a card
    /// they control removes from their field, and how many more it gives
    /// each time (Ley Line, rule `ley-line`).
    fn spirit_gives(&self, p: PlayerId) -> Option<(u32, u32)> {
        let more = self.players_rules(p, players_rule::SPIRIT_COUNTERS_INSTEAD).into_iter().min()? as u32;
        Some((self.spirit_counters(p).saturating_sub(more), more))
    }

    pub(super) fn spirit_counters_instead(&self, p: PlayerId) -> u32 {
        self.spirit_gives(p).map_or(0, |(most, _)| most)
    }

    /// `k` of the Spell Counters removed come from `p`'s Duel Spirit, and
    /// those more: how many in all.
    pub(super) fn take_from_spirit(&mut self, p: PlayerId, k: u32) -> u32 {
        let Some((most, more)) = self.spirit_gives(p).filter(|_| k > 0) else { return 0 };
        let n = k.min(most) + more;
        self.lasting.sigils.spirit_counters[p] -= n;
        n
    }

    /// The labels for `k` of `n` Spell Counters from the Duel Spirit, the
    /// others `there`.
    fn spirit_split_labels(&self, p: PlayerId, n: u32, there: &str, ks: &[u16]) -> Vec<String> {
        let more = self.spirit_gives(p).map_or(0, |(_, more)| more);
        ks.iter()
            .map(|&k| u32::from(k))
            .map(|k| {
                let spirit = format!("{} from your Duel Spirit", k + more);
                match (k, n - k) {
                    (0, _) => format!("Remove {n} from {there}"),
                    (_, 0) => format!("Remove {spirit}"),
                    (_, left) => format!("Remove {left} from {there} and {spirit}"),
                }
            })
            .collect()
    }

    /// The player of the link at `li` says how many of the Spell Counters its
    /// cost removes come from their Duel Spirit (Ley Line): whether they are
    /// asked. With one way only, it is that.
    pub(super) fn ask_spirit_counter_cost(&mut self, li: usize) -> bool {
        if self.lasting.sigils.from_spirit.is_some() || self.no_sigils() || self.chain.get(li).is_none_or(|l| self.is_sigil(l.source)) {
            return false;
        }
        let Some((p, n, on)) = self.counter_cost(li) else { return false };
        let Some((most, _)) = self.spirit_gives(p).filter(|_| on.is_none_or(|r| r.player == p)) else { return false };
        let have = match on {
            Some(r) => self.field_card(r).map_or(0, |f| f.spell_counters),
            None => self.counters_left(p, &[]).iter().map(|&(_, k)| k).sum(),
        };
        let ks: Vec<u16> = (0..=n.min(most)).filter(|k| have >= n - k).map(|k| k as u16).collect();
        if ks.len() < 2 {
            self.lasting.sigils.from_spirit = Some(ks.first().map_or(0, |&k| u32::from(k)));
            return false;
        }
        let there = on.and_then(|r| self.card_at(r)).and_then(|id| self.card(id)).map_or("your field".to_string(), |c| format!("\"{}\"", c.name));
        let labels = self.spirit_split_labels(p, n, &there, &ks);
        self.declaring = Some((p, self.chain[li].card, DeclareKind::Option, labels, ks));
        self.lasting.sigils.from_spirit_link = Some(li);
        true
    }

    /// `clear_spell_counters(cards)` by `me`'s card as it resolves. With Ley
    /// Line they first say how many of their field's come from their Duel
    /// Spirit, then where that many stay (`said`): the next question, or
    /// `None` once they are gone.
    pub(super) fn clear_spell_counters(&mut self, me: PlayerId, cards: &[CardRef], said: &[u16]) -> Option<(Vec<String>, Vec<u16>)> {
        let mut mine: Vec<(CardRef, u32)> = self.counters_left(me, &[]).into_iter().filter(|(r, _)| cards.contains(r)).collect();
        let all: u32 = mine.iter().map(|&(_, n)| n).sum();
        let most = self.spirit_counters_instead(me).min(all);
        let mut keeps = 0;
        let mut kept = Vec::new();
        if most > 0 {
            let Some((&k, picks)) = said.split_first() else {
                let ks: Vec<u16> = (0..=most as u16).collect();
                return Some((self.spirit_split_labels(me, all, "your field", &ks), ks));
            };
            keeps = u32::from(k);
            let mut picks = picks.iter();
            while (kept.len() as u32) < keeps {
                mine.retain(|&(_, n)| n > 0);
                let left: u32 = mine.iter().map(|&(_, n)| n).sum();
                // No choice: every one left stays, or all are on one card.
                let i = if left == keeps - kept.len() as u32 || mine.len() == 1 {
                    0
                } else if let Some(&i) = picks.next() {
                    i as usize
                } else {
                    let labels = mine.iter().map(|&(r, _)| {
                        let name = self.card_at(r).and_then(|id| self.card(id)).map(|c| c.name.clone()).unwrap_or_default();
                        let zone = match r.loc {
                            Location::Monster => format!("Monster Zone {}", r.idx + 1),
                            Location::SpellTrap => format!("Spell & Trap Zone {}", r.idx + 1),
                            _ => "Field Zone".to_string(),
                        };
                        format!("Keep 1 on \"{name}\" ({zone})")
                    });
                    return Some((labels.collect(), (0..mine.len() as u16).collect()));
                };
                let Some(m) = mine.get_mut(i) else { break };
                m.1 -= 1;
                kept.push(m.0);
            }
        }
        let mut removed = 0;
        for &r in cards {
            let stay = kept.iter().filter(|&&k| k == r).count() as u32;
            if let Some(f) = self.field_card_mut(r) {
                removed += f.spell_counters.saturating_sub(stay);
                f.spell_counters = f.spell_counters.min(stay);
            }
        }
        removed += self.take_from_spirit(me, keeps);
        self.counters_removed(me, removed);
        None
    }

    /// `remove_field_spell_counters(players, n)` as the cost is paid: the
    /// counters picked (`ask_counter_cost`), or with no choice those there.
    pub(super) fn remove_field_spell_counters(&mut self, p: PlayerId, n: u32) {
        let k = self.lasting.sigils.from_spirit.take().unwrap_or(0).min(n);
        let n = n - k;
        let mut picks = std::mem::take(&mut self.counter_picks);
        while (picks.len() as u32) < n {
            let left = self.counters_left(p, &picks);
            let Some(&(r, _)) = left.first() else { break };
            debug_assert!(left.len() == 1 || left.iter().map(|&(_, k)| k).sum::<u32>() == n - picks.len() as u32, "a Spell Counter cost with a choice not asked");
            picks.push(r);
        }
        let removed = picks.len() as u32;
        for r in picks {
            if let Some(f) = self.field_card_mut(r) {
                f.spell_counters = f.spell_counters.saturating_sub(1);
            }
        }
        let removed = removed + self.take_from_spirit(p, k);
        self.counters_removed(p, removed);
    }
}
