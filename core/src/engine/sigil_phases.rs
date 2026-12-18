//! Rogue sigils' phase, token and summoning effects (ygo-rogue-duelist's
//! relics: Waning Star, Echo Glass, Stars Aligned, Twin Eyes, Dark Lotus,
//! Blue-Eyes Radiance, Dragon Blood Fusion ...), kept apart from the rest
//! of the engine, which calls these hooks.

use super::*;
use super::ops::OpFlow;

impl Duel {
    // ------------------------------------------------------------- conditions

    pub(super) fn phs_condition(&self, c: &Condition, me: PlayerId, this: Option<CardRef>) -> bool {
        match c {
            Condition::SameLevel { filter } => self.shared_level(filter, me, this).is_some(),
            // The first player's first turn is turn 1, the other's turn 2.
            Condition::FirstTurn => {
                self.turn_player == me && self.turn == if self.cfg.first_player == me { 1 } else { 2 }
            }
            Condition::FirstLpPayment => self.players[me].lp_payments == 1,
            _ => false,
        }
    }

    /// The Level every card matching `f` has, if at least one does and
    /// they all have the same Level (1 or more).
    pub(super) fn shared_level(&self, f: &CardFilter, me: PlayerId, this: Option<CardRef>) -> Option<u8> {
        let mut level = None;
        for r in self.candidates(f, me, this) {
            let l = self.level_of(r);
            if l == 0 || level.is_some_and(|x| x != l) {
                return None;
            }
            level = Some(l);
        }
        level
    }

    // ------------------------------------------------------------- filters

    /// The parts of a filter these sigils added (see `CardFilter`).
    pub(super) fn phs_matches(&self, f: &CardFilter, me: PlayerId, r: CardRef, this: Option<CardRef>) -> bool {
        if let Some(inner) = &f.same_level_as
            && self.shared_level(inner, me, this) != Some(self.level_of(r))
        {
            return false;
        }
        if f.listed_in_extra {
            let Some(id) = self.card_at(r) else { return false };
            if !self.players[r.player].extra.iter().any(|&fid| self.lists_material(fid, id)) {
                return false;
            }
        }
        true
    }

    /// Whether the Fusion Monster `fusion` lists `id` by name as a Fusion
    /// Material.
    pub(super) fn lists_material(&self, fusion: CardId, id: CardId) -> bool {
        self.effect(fusion, Trigger::Fusion).is_some_and(|e| e.materials.iter().any(|m| m.ids.contains(&id)))
    }

    // ------------------------------------------------------------- hand Levels

    /// How many Levels lower `p`'s `id` in their hand counts this turn
    /// (Waning Star).
    pub(super) fn hand_level_down(&self, p: PlayerId, id: CardId) -> i32 {
        self.players[p].hand_level_down.iter().filter(|&&(c, turn, _)| c == id && turn == self.turn).map(|&(_, _, by)| by as i32).sum()
    }

    /// `p`'s `id` left the hand: a Waning Star Level-down on it goes with it
    /// (upstream resets it on leaving the field, not on reaching it).
    pub(super) fn level_down_left_hand(&mut self, p: PlayerId, id: CardId) {
        let turn = self.turn;
        let pl = &mut self.players[p];
        if let Some(i) = pl.hand_level_down.iter().position(|&(c, t, _)| c == id && t == turn) {
            let e = pl.hand_level_down.remove(i);
            pl.moved_level_down.retain(|&(_, t, _)| t == turn);
            pl.moved_level_down.push(e);
        }
    }

    /// How many Levels lower the face-up monster at `r`, placed this turn
    /// from the hand, still counts (Waning Star, until the end of the turn).
    pub(super) fn field_level_down(&self, r: CardRef, id: CardId) -> i32 {
        if !self.field_card(r).is_some_and(|m| m.placed_turn == self.turn && m.position.is_face_up()) {
            return 0;
        }
        self.players[r.player].moved_level_down.iter().filter(|&&(c, t, _)| c == id && t == self.turn).map(|&(_, _, by)| by as i32).sum()
    }

    // ------------------------------------------------------------- unaffected

    /// Whether the effect of `card` doesn't reach the monster at `r`: it is
    /// unaffected by other cards' effects (Blue-Eyes Radiance). Its own
    /// effects and Rogue sigils' still reach it.
    pub(super) fn phs_unaffected(&self, r: CardRef, card: CardId) -> bool {
        r.loc == Location::Monster
            && card < SIGIL_ID_BASE
            && self.field_card(r).is_some_and(|m| m.card != card && m.unaffected_until.is_some_and(|t| t >= self.turn))
    }

    // ------------------------------------------------------------- operations

    pub(super) fn phs_op(&mut self, op: &Operation, me: PlayerId, picked: Vec<CardRef>, ev: &mut Vec<Event>) -> OpFlow {
        let mut done = 0;
        match op {
            Operation::HandLevelDown { by, .. } => {
                let turn = self.turn;
                for r in picked.into_iter().filter(|r| r.loc == Location::Hand) {
                    let Some(id) = self.card_at(r) else { continue };
                    self.players[r.player].hand_level_down.retain(|&(_, t, _)| t == turn);
                    self.players[r.player].hand_level_down.push((id, turn, *by));
                    done += 1;
                }
            }
            Operation::AddCopyToHand { .. } => {
                // Ashen Droll, amplified: nothing to the hand.
                let picked = if self.hand_add_blocked(me) { Vec::new() } else { picked };
                for r in picked {
                    let Some(id) = self.card_at(r) else { continue };
                    if self.card(id).is_some_and(|c| c.is_token()) {
                        continue;
                    }
                    self.put_in_hand(me, id, true, ev);
                    done += 1;
                }
            }
            Operation::UnaffectedFor { lasts, .. } => {
                let until = match lasts {
                    Duration::Forever => u32::MAX,
                    Duration::NextTurn => self.turn + 1,
                    _ => self.turn,
                };
                for r in picked.into_iter().filter(|r| r.loc == Location::Monster) {
                    if let Some(m) = self.field_card_mut(r) {
                        m.unaffected_until = Some(until);
                        done += 1;
                    }
                }
            }
            _ => return OpFlow::Skip,
        }
        OpFlow::Next(done)
    }
}
