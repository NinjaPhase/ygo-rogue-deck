//! Soul of the Duelist (SOD): the engine features its cards need (the "LV"
//! monsters, Level Up!, Muko, Greed, Gorgon's Eye ...), kept apart from the
//! rest of the engine, which calls these hooks.

use super::*;
use super::ops::OpFlow;
use crate::effects::{Static, NO_ZONE};

/// What SOD's cards keep track of during a duel.
#[derive(Debug, Clone, Default)]
pub(super) struct SodState {
    /// The card whose effect is resolving (or being paid for) now.
    pub acting_card: Option<CardId>,
    /// Monsters that left the field and the card whose effect Special
    /// Summoned them: (their controller, the card, that card).
    gone_summoned_by: Vec<(PlayerId, CardId, CardId)>,
    /// The turn each player takes no damage from the opponent's card
    /// effects in (Hallowed Life Barrier).
    no_damage: [Option<u32>; 2],
    /// The turn each player's attacks are direct attacks in (Absolute End).
    direct: [Option<u32>; 2],
    /// The turn the effects of Defense Position monsters are negated in
    /// (Gorgon's Eye).
    gorgon: Option<u32>,
    /// Cards each player drew with card effects while a `DrawPenalty` card
    /// was face-up: (the turn, how many) (Greed).
    effect_draws: [(u32, u32); 2],
    /// Chain links whose draws go to the GY (Muko).
    muko: Vec<usize>,
    /// Monsters with these ids can't attack in that turn: (id, turn)
    /// (Inferno Fire Blast).
    no_attack: Vec<(CardId, u32)>,
}

/// Whether a card name is an "LV" monster's: it ends in "LV" and a number
/// (Level Up!; not Silver Fang or Dissolverock).
pub(super) fn is_lv_name(name: &str) -> bool {
    name.rsplit_once(" LV").is_some_and(|(_, n)| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
}

impl Duel {
    // ------------------------------------------------------------- summons

    /// A monster just Special Summoned by the effect in `ctx`: remember
    /// whose effect it was (Dark Mimic LV3).
    pub(super) fn sod_summoned_by(&mut self, r: CardRef, ctx: &Ctx) {
        if ctx.card == 0 || ctx.procedure {
            return;
        }
        if let Some(m) = self.field_card_mut(r) {
            m.summoned_by = Some(ctx.card);
        }
    }

    /// A monster leaving the field: who summoned it stays known.
    pub(super) fn sod_left_field(&mut self, p: PlayerId, m: &FieldCard) {
        let Some(by) = m.summoned_by else { return };
        self.sod.gone_summoned_by.push((p, m.card, by));
        let n = self.sod.gone_summoned_by.len();
        if n > 16 {
            self.sod.gone_summoned_by.drain(..n - 16);
        }
    }

    /// The card whose effect Special Summoned the card at `r` (on the
    /// field, or since it left).
    pub(super) fn summoned_by_of(&self, r: CardRef) -> Option<CardId> {
        if let Some(m) = self.field_card(r) {
            return m.summoned_by;
        }
        let id = self.card_at(r)?;
        self.sod.gone_summoned_by.iter().rev().find(|e| e.0 == r.player && e.1 == id).map(|e| e.2)
    }

    /// Read from the card in the hand: it can't be Normal Summoned, only
    /// Set (Mystic Swordsman LV4).
    pub(super) fn set_only(&self, id: CardId) -> bool {
        self.card(id).is_some_and(|c| c.effects.iter().any(|e| e.statics.contains(&Static::NoNormalSummon)))
    }

    /// The monsters the "LV" monsters `ids` list (Level Up!).
    pub(super) fn levels_up_to(&self, ids: &[CardId]) -> Vec<CardId> {
        ids.iter()
            .filter_map(|&id| self.card(id))
            .flat_map(|c| c.effects.iter().flat_map(|e| e.statics.iter()))
            .filter_map(|s| match s {
                Static::LevelsUpTo { ids } => Some(ids.clone()),
                _ => None,
            })
            .flatten()
            .collect()
    }

    // ----------------------------------------------------------- conditions

    /// The conditions added for SOD.
    pub(super) fn sod_condition(&self, c: &Condition, _me: PlayerId, this: Option<CardRef>) -> bool {
        match c {
            Condition::KilledThisTurn => {
                this.and_then(|t| self.field_card(t)).is_some_and(|m| !m.battle_kills.is_empty())
            }
            Condition::SummonedBy { ids } => this.and_then(|t| self.summoned_by_of(t)).is_some_and(|by| ids.contains(&by)),
            Condition::ChainLastDraws => self.chain.last().and_then(|l| self.link_effect(l)).is_some_and(|e| draws(&e.operation)),
            _ => false,
        }
    }

    // ----------------------------------------------------------- operations

    pub(super) fn sod_op(&mut self, op: &Operation, ctx: &mut Ctx, me: PlayerId, _ev: &mut Vec<Event>) -> OpFlow {
        let turn = self.turn;
        match op {
            Operation::NoDamageThisTurn { to } => {
                for p in players_for(*to, me) {
                    self.sod.no_damage[p] = Some(turn);
                }
            }
            Operation::AttacksDirectThisTurn { of } => {
                for p in players_for(*of, me) {
                    self.sod.direct[p] = Some(turn);
                    // An attack already declared becomes direct too.
                    if let Some((a, _)) = self.attack.filter(|(a, _)| a.player == p) {
                        self.attack = Some((a, AttackTarget::Direct));
                    }
                }
            }
            Operation::DrawsToGrave => {
                // The link it answers resolves next.
                if let Some(l) = ctx.link.and_then(|l| l.checked_sub(1)) {
                    self.sod.muko.push(l);
                }
            }
            Operation::NegateDefenseUntilEnd => self.sod.gorgon = Some(turn),
            Operation::NoAttackThisTurnNamed { ids } => {
                self.sod.no_attack.retain(|&(_, t)| t == turn);
                self.sod.no_attack.extend(ids.iter().map(|&id| (id, turn)));
            }
            _ => return OpFlow::Skip,
        }
        OpFlow::Next(1)
    }

    /// `p` takes no damage from this effect of `user`'s (Hallowed Life
    /// Barrier).
    pub(super) fn sod_damage_blocked(&self, p: PlayerId, user: PlayerId) -> bool {
        user != p && self.sod.no_damage[p] == Some(self.turn)
    }

    /// `p`'s attacks this turn are direct attacks (Absolute End).
    pub(super) fn sod_attacks_direct(&self, p: PlayerId) -> bool {
        self.sod.direct[p] == Some(self.turn)
    }

    /// Monsters named `id` can't attack this turn (Inferno Fire Blast).
    pub(super) fn sod_no_attack(&self, id: CardId) -> bool {
        self.sod.no_attack.iter().any(|&(x, t)| x == id && t == self.turn)
    }

    /// Gorgon's Eye negates the effects of the monster at `r`.
    pub(super) fn sod_gorgon_negates(&self, r: CardRef) -> bool {
        r.loc == Location::Monster
            && self.sod.gorgon == Some(self.turn)
            && self.field_card(r).is_some_and(|m| !m.position.is_attack())
    }

    // ---------------------------------------------------------------- draws

    /// `p` drew a card with a card effect (Greed counts it).
    pub(super) fn sod_effect_draw(&mut self, p: PlayerId) {
        if !self.any_static(|_, _, s| matches!(s, Static::DrawPenalty { .. })) {
            return;
        }
        let turn = self.turn;
        let d = &mut self.sod.effect_draws[p];
        *d = if d.0 == turn { (turn, d.1 + 1) } else { (turn, 1) };
    }

    /// Cards the effect in `ctx` drew: shown and sent to the GY if Muko
    /// answered it.
    pub(super) fn sod_drawn(&mut self, ctx: &Ctx, drawn: &[(PlayerId, CardId)], ev: &mut Vec<Event>) -> bool {
        let Some(l) = ctx.link.filter(|l| self.sod.muko.contains(l)) else { return false };
        self.sod.muko.retain(|&x| x != l);
        for &(p, card) in drawn {
            ev.push(Event::Revealed { player: p, card });
            let Some(i) = self.players[p].hand.iter().rposition(|&c| c == card) else { continue };
            self.players[p].hand.remove(i);
            self.discarding = true;
            self.put_in_grave(p, card, false, CardRef::hand(p, i), ev);
            self.discarding = false;
            ev.push(Event::Discard { player: p, card });
            self.happen(EventKind::Discard, p, None);
        }
        true
    }

    /// The chain is over: Muko's marks go.
    pub(super) fn sod_chain_over(&mut self) {
        self.sod.muko.clear();
    }

    // ------------------------------------------------------------ End Phase

    /// Greed: damage for the cards each player drew with card effects.
    pub(super) fn sod_end_phase(&mut self, ev: &mut Vec<Event>) {
        let per: i32 = self
            .statics()
            .iter()
            .filter_map(|(_, _, s)| match s {
                Static::DrawPenalty { damage } => Some(*damage),
                _ => None,
            })
            .max()
            .unwrap_or(0);
        for p in [self.turn_player, opponent(self.turn_player)] {
            let (turn, n) = self.sod.effect_draws[p];
            if turn == self.turn && n > 0 && per > 0 {
                self.change_lp(p, -per * n as i32, ev);
            }
            self.sod.effect_draws[p] = (0, 0);
        }
    }

    /// `p`'s hand size limit set by a lasting effect (Enervating Mist).
    pub(super) fn sod_hand_limit(&self, p: PlayerId) -> Option<usize> {
        self.statics()
            .iter()
            .filter_map(|(owner, _, s)| match s {
                Static::HandLimit { size, of } if players_for(*of, *owner).contains(&p) => Some(*size),
                _ => None,
            })
            .min()
    }

    // --------------------------------------------------------- declarations

    /// The Monster Zones `p` can declare of their opponent's (Ojama King),
    /// and "no more" once one has been.
    pub(super) fn their_zones(&self, p: PlayerId, declared: &[u32]) -> Vec<(u32, String)> {
        let q = opponent(p);
        let mut out: Vec<(u32, String)> = Vec::new();
        // Occupied zones can be declared too (the monster stays; the zone
        // can't be used once it leaves), but no more zones than are free.
        let free = self.players[q].free_monster_zones();
        if !declared.contains(&NO_ZONE) && declared.len() < free {
            out = (0..MONSTER_ZONES)
                .filter(|&z| !self.players[q].locked_zones.contains(&z))
                .map(|z| (q * MONSTER_ZONES + z) as u32)
                .filter(|v| !declared.contains(v))
                .map(|v| (v, self.declaration_label(&DeclareKind::TheirZone, v, p)))
                .collect();
        }
        if !declared.is_empty() || out.is_empty() {
            out.push((NO_ZONE, self.declaration_label(&DeclareKind::TheirZone, NO_ZONE, p)));
        }
        out
    }
}

/// Whether operations draw cards.
fn draws(ops: &[Operation]) -> bool {
    ops.iter().any(|op| match op {
        Operation::Draw { .. } => true,
        Operation::If { then, otherwise, .. }
        | Operation::IfDone { then, otherwise }
        | Operation::Coin { then, otherwise, .. }
        | Operation::Chance { then, otherwise, .. }
        | Operation::Call { then, otherwise, .. } => draws(then) || draws(otherwise),
        _ => false,
    })
}

