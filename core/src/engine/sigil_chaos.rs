//! Rogue sigil Pure Chaos's rules beyond the other sigils': a second
//! Normal Summon of one kind (`extra_normal_summon_of`), second attacks
//! (`extra_attack_for`), flips (`monster_flipped`) and the lasting `grant`,
//! kept apart from the rest of the engine, which calls these hooks.

use super::*;
use super::ops::OpFlow;
use crate::effects::EventKind;

/// What Pure Chaos keeps track of during a duel.
#[derive(Debug, Clone, Default)]
pub(super) struct SigilChaosState {
    /// The turn each player last made their extra Normal Summon in.
    extra_summoned: [Option<u32>; 2],
}

impl Duel {
    /// The extra Normal Summons `p` can make after their Normal Summon or
    /// Set this turn: those of monsters an `extra_normal_summon_of` of theirs
    /// covers, once per turn.
    pub(super) fn sigc_extra_summons(&self, p: PlayerId, out: &mut Vec<Action>) {
        if self.sigc.extra_summoned[p] == Some(self.turn) {
            return;
        }
        let filters: Vec<(CardRef, CardFilter)> = self
            .statics()
            .into_iter()
            .filter_map(|(owner, src, s)| match s {
                Static::ExtraNormalSummonOf { filter } if owner == p => Some((src, CardFilter { zone: Vec::new(), ..*filter })),
                _ => None,
            })
            .collect();
        if filters.is_empty() {
            return;
        }
        let mut all = Vec::new();
        self.summon_actions(p, &mut all);
        out.extend(all.into_iter().filter(|a| match a {
            Action::NormalSummon { hand_idx, .. } => {
                let r = CardRef::hand(p, *hand_idx);
                filters.iter().any(|(src, f)| self.matches(f, p, r, Some(*src)))
            }
            _ => false,
        }));
    }

    /// `p` is about to Normal Summon their hand's `hand_idx` before their
    /// Normal Summon of the turn: if an `extra_normal_summon_of` of theirs
    /// covers it and is unused, it takes that extra one instead (true).
    pub(super) fn sigc_extra_first(&mut self, p: PlayerId, hand_idx: usize) -> bool {
        if self.players[p].normal_summoned_this_turn || self.sigc.extra_summoned[p] == Some(self.turn) {
            return false;
        }
        let r = CardRef::hand(p, hand_idx);
        let covered = self.statics().into_iter().any(|(owner, src, s)| match s {
            Static::ExtraNormalSummonOf { filter } if owner == p => {
                self.matches(&CardFilter { zone: Vec::new(), ..*filter }, p, r, Some(src))
            }
            _ => false,
        });
        if covered {
            self.sigc.extra_summoned[p] = Some(self.turn);
        }
        covered
    }

    /// `p` Normal Summons (one that counts): after their first this turn,
    /// it is the extra one.
    pub(super) fn sigc_note_normal_summon(&mut self, p: PlayerId) {
        if self.players[p].normal_summoned_this_turn {
            self.sigc.extra_summoned[p] = Some(self.turn);
        }
    }

    /// Whether an `extra_attack_for` lets the monster at `r` attack twice.
    pub(super) fn sigc_extra_attack(&self, r: CardRef) -> bool {
        self.statics().into_iter().any(|(owner, src, s)| match s {
            Static::ExtraAttackFor { filter } => {
                owner == r.player && self.matches(&CardFilter { include_self: true, ..*filter }, owner, r, Some(src))
            }
            _ => false,
        })
    }

    /// The monster at `r` was flipped face-up.
    pub(super) fn sigc_flipped(&mut self, r: CardRef) {
        self.happen(EventKind::MonsterFlipped, r.player, Some(r));
    }

    pub(super) fn sigc_op(&mut self, op: &Operation, picked: Vec<CardRef>) -> OpFlow {
        let &Operation::Grant { piercing, battle_proof, .. } = op else { return OpFlow::Next(0) };
        let mut done = 0;
        for r in picked.into_iter().filter(|r| r.loc == Location::Monster) {
            let Some(m) = self.field_card_mut(r) else { continue };
            m.granted_piercing |= piercing;
            m.granted_battle_proof |= battle_proof;
            done += 1;
        }
        OpFlow::Next(done)
    }
}
