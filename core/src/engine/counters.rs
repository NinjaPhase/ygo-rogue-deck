//! Spell Counters (Breaker the Magical Warrior, Royal Magical Library):
//! which cards can hold them, placing and removing them, a card gaining one
//! as a Spell Card resolves, and a cost that removes them from a player's
//! field, the player choosing from where (rule `spell-counters`).

use super::*;

impl Duel {
    /// The face-up card at `r` can hold Spell Counters now: the most
    /// (0: no limit), and whether it gains one as each Spell Card resolves.
    /// A card whose effects are negated holds none.
    pub(super) fn spell_counter_kind(&self, r: CardRef) -> Option<(u32, bool)> {
        let f = self.field_card(r).filter(|f| f.position.is_face_up())?;
        let found = self.card(f.card)?.continuous().find_map(|c| match *c {
            Continuous::SpellCounters { max, per_spell } => Some((max, per_spell)),
            _ => None,
        })?;
        (!self.negated_at(r)).then_some(found)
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
        if let Some(f) = self.field_card_mut(r) {
            f.spell_counters += n;
        }
        n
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
        let Some((p, n)) = self.counter_cost(li) else { return false };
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

    /// `remove_field_spell_counters(players, n)` as the cost is paid: the
    /// counters picked (`ask_counter_cost`), or with no choice those there.
    pub(super) fn remove_field_spell_counters(&mut self, p: PlayerId, n: u32) {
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
        self.counters_removed(p, removed);
    }
}
