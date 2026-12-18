//! Rogue sigils' battle, damage and protection rules (Straw Doll, Battle
//! and Burn Proficiency, Damage Echo, Bedrock, Protect the Weak, Loyalty,
//! Boss Monster, Demonic Pact, Seal of the Sun ...), kept apart from the
//! rest of the engine, which calls these hooks.

use super::*;
use super::ops::OpFlow;

/// What these sigils keep track of during a duel.
#[derive(Debug, Clone, Default)]
pub(super) struct SigilBattleState {
    /// The turn each player's first battle damage was negated in (Straw
    /// Doll).
    battle_damage_negated: [Option<u32>; 2],
    /// Damage Echo's own damage is being dealt.
    echoing: bool,
    /// The card whose `damage` operation is dealing damage now: a sigil's
    /// `echo_effect_damage` doesn't echo its own (Scorched Hourglass).
    pub(super) dealing: Option<CardId>,
    /// Effect damage Retribution Ward took off, to deal to the other
    /// player: (who takes it, how much).
    pub(super) reflect: Vec<(PlayerId, i32)>,
    /// The card LP are being paid for now (Demonic Pact).
    pub(super) paying_for: Option<CardId>,
    /// The sigils whose negation is used, and the turn (Boss Monster: once
    /// per Duel; Overwhelming Power: once per turn).
    negated_once: Vec<(CardRef, u32)>,
    /// Monsters that can't be destroyed by card effects until the end of the
    /// Standby Phase of a turn: (where, which, that turn) (Seal of the Sun).
    effect_proof: Vec<(CardRef, CardId, u32)>,
}

/// The first fixed `pay_lp` in `ops` (inside `if`s too).
fn first_fixed_cost(ops: &[Operation]) -> Option<i32> {
    ops.iter().find_map(|op| match op {
        Operation::PayLp { amount: Amount::Fixed(n) } => Some(*n),
        Operation::If { then, otherwise, .. } => first_fixed_cost(then).or_else(|| first_fixed_cost(otherwise)),
        _ => None,
    })
}

impl Duel {
    // ------------------------------------------------------------ damage

    /// Battle Proficiency, Bedrock: the battle damage each player would
    /// take in the battle between `a` and `d`, as their opponent's
    /// `scale_opponent_battle_damage` statics change it.
    pub(super) fn sigb_scale_battle(&self, out: &mut BattleOutcome, a: CardRef, d: Option<CardRef>) {
        let statics = self.statics();
        for to in 0..2 {
            let Some((by, mut n)) = out.damage[to] else { continue };
            for (owner, src, s) in &statics {
                let Static::ScaleOpponentBattleDamage { percent, with } = s else { continue };
                if *owner == to {
                    continue;
                }
                let applies = match with {
                    None => true,
                    Some(f) => [Some(a), d].into_iter().flatten().any(|m| {
                        m.player == *owner && self.matches(&CardFilter { include_self: true, ..CardFilter::clone(&f) }, *owner, m, Some(*src))
                    }),
                };
                if applies {
                    n = n * percent / 100;
                }
            }
            out.damage[to] = (n > 0).then_some((by, n));
        }
    }

    /// Straw Doll: the battle damage `to` takes now is 0 if it is the first
    /// their `negate_first_battle_damage` stops this turn.
    pub(super) fn sigb_battle_damage(&mut self, to: PlayerId, n: i32) -> i32 {
        let turn = self.turn;
        if n <= 0 || self.sigb.battle_damage_negated[to] == Some(turn) {
            return n;
        }
        let stops = self.any_static(|owner, _, s| match s {
            Static::NegateFirstBattleDamage { opponents_turn } => owner == to && (!opponents_turn || self.turn_player != to),
            _ => false,
        });
        if !stops {
            return n;
        }
        self.sigb.battle_damage_negated[to] = Some(turn);
        0
    }

    /// Effect damage `n` the cards of `dealer` inflict on their opponent,
    /// as Burn Proficiency changes it.
    pub(super) fn sigb_effect_damage(&self, dealer: PlayerId, n: i32) -> i32 {
        self.statics().into_iter().fold(n, |n, (owner, _, s)| match s {
            Static::ScaleEffectDamage { percent } if owner == dealer => n * percent / 100,
            _ => n,
        })
    }

    /// Damage Echo: `player` just took effect damage from their opponent's
    /// cards; the opponent's `echo_effect_damage` sigils add theirs.
    pub(super) fn sigb_echo(&mut self, player: PlayerId, ev: &mut Vec<Event>) {
        if self.sigb.echoing || self.is_over() {
            return;
        }
        let dealer = opponent(player);
        let dealing = self.sigb.dealing;
        let more: i32 = self
            .statics()
            .into_iter()
            .filter_map(|(owner, src, s)| match s {
                Static::EchoEffectDamage { amount } if owner == dealer && (dealing.is_none() || self.card_at(src) != dealing) => {
                    Some(amount)
                }
                _ => None,
            })
            .sum();
        if more > 0 {
            self.sigb.echoing = true;
            self.change_lp(player, -more, ev);
            self.sigb.echoing = false;
        }
    }

    /// Retribution Ward: deal the effect damage its `reflect` shields took
    /// off to the shielded player's opponent (as a sigil's damage, which
    /// isn't reflected again).
    pub(super) fn sigb_reflect(&mut self, ev: &mut Vec<Event>) {
        for (p, n) in std::mem::take(&mut self.sigb.reflect) {
            if n > 0 && !self.is_over() {
                let n = self.shielded_effect_damage(p, n, true);
                self.change_lp(p, -n, ev);
            }
        }
    }

    /// Demonic Pact: `player` just paid `n` LP for the card being paid for;
    /// their `refund_lp_cost` statics give some back.
    pub(super) fn sigb_refund_lp(&mut self, player: PlayerId, n: i32, ev: &mut Vec<Event>) {
        let Some(card) = self.sigb.paying_for else { return };
        let Some(c) = self.card(card).cloned() else { return };
        let refunds: Vec<(CardRef, i32)> = self
            .statics()
            .into_iter()
            .filter_map(|(owner, src, s)| match s {
                Static::RefundLpCost { filter, percent } if owner == player => {
                    let named = filter.name_has.as_ref().is_none_or(|part| c.name.to_lowercase().contains(&part.to_lowercase()));
                    (named && self.card_matches(&filter, card)).then_some((src, n * percent / 100))
                }
                _ => None,
            })
            .collect();
        for (src, gain) in refunds {
            if gain <= 0 || self.is_over() {
                continue;
            }
            let before = self.players[player].lp;
            self.change_lp(player, gain, ev);
            let gained = self.players[player].lp - before;
            if gained > 0 {
                self.happened.push(Happening { kind: EventKind::LpGained, player, count: gained as usize, card: Some(src) });
            }
        }
    }

    // ------------------------------------------------------------ attacks and control

    /// Protect the Weak, Sacrifice the Weak: whether the monster at `r` is
    /// the one its controller's `guard_by_atk` shields from attacks.
    pub(super) fn sigb_guarded(&self, r: CardRef) -> bool {
        let p = r.player;
        if r.loc != Location::Monster || self.players[p].monster_count() < 2 {
            return false;
        }
        self.statics().into_iter().any(|(owner, _, s)| match s {
            Static::GuardByAtk { highest } if owner == p => {
                let mut best: Option<(CardRef, i32)> = None;
                for z in 0..MONSTER_ZONES {
                    let m = CardRef::monster(p, z);
                    if !self.field_card(m).is_some_and(|f| f.position.is_face_up()) {
                        continue;
                    }
                    let atk = self.atk(m);
                    let better = best.is_none_or(|(_, b)| if highest { atk > b } else { atk < b });
                    if better {
                        best = Some((m, atk));
                    }
                }
                best.is_some_and(|(m, _)| m == r)
            }
            _ => false,
        })
    }

    /// Loyalty: whether a `no_control_change_for` static keeps the monster
    /// at `r` where it is.
    pub(super) fn sigb_control_fixed(&self, r: CardRef) -> bool {
        self.statics().into_iter().any(|(owner, src, s)| match s {
            Static::NoControlChangeFor { filter } => self.matches(&filter, owner, r, Some(src)),
            _ => false,
        })
    }

    /// Boss Monster: whether `link` (resolving `eff`) is the opponent's and
    /// targets a monster a `negate_targeting_once` static protects, whose
    /// once is then used: `Some((destroy the card, the targets it protects,
    /// the ATK they gain, the sigil))`.
    pub(super) fn sigb_targeting_negated(
        &mut self,
        link: &Link,
        eff: &EffectDecl,
    ) -> Option<(bool, Vec<CardRef>, i32, Option<CardId>)> {
        let targets: Vec<(CardRef, CardId)> = eff
            .split(&link.targets)
            .into_iter()
            .filter(|(name, _)| *name != "cost")
            .flat_map(|(_, t)| t.iter().copied())
            .filter(|&(t, id)| t.loc == Location::Monster && self.card_at(t) == Some(id))
            .collect();
        if targets.is_empty() {
            return None;
        }
        let turn = self.turn;
        let (src, destroy, protected, atk) = self.statics().into_iter().find_map(|(owner, src, s)| match s {
            Static::NegateTargetingOnce { protects, destroy, per_turn, atk }
                if owner != link.player && !self.sigb.negated_once.iter().any(|&(r, t)| r == src && (!per_turn || t == turn)) =>
            {
                let f = CardFilter { include_self: true, ..CardFilter::clone(&protects) };
                let protected: Vec<CardRef> =
                    targets.iter().map(|&(t, _)| t).filter(|&t| self.matches(&f, owner, t, Some(src))).collect();
                (!protected.is_empty()).then_some((src, destroy, protected, atk))
            }
            _ => None,
        })?;
        self.sigb.negated_once.push((src, turn));
        Some((destroy, protected, atk, self.card_at(src)))
    }

    // ------------------------------------------------------------ destruction

    /// Seal of the Sun: whether the monster at `v` can't be destroyed by
    /// card effects now.
    pub(super) fn sigb_effect_proof(&self, v: CardRef) -> bool {
        let Some(id) = self.card_at(v) else { return false };
        self.sigb.effect_proof.iter().any(|&(r, card, until)| {
            r == v
                && card == id
                && (self.turn < until || (self.turn == until && matches!(self.phase, Phase::Draw | Phase::Standby)))
        })
    }

    pub(super) fn sigb_op(&mut self, op: &Operation, me: PlayerId, sigil: CardId, picked: Vec<CardRef>) -> OpFlow {
        let turn = self.turn;
        match op {
            Operation::Mark { .. } | Operation::UseSigilEffect { .. } => {
                let mut done = 0;
                for r in picked.into_iter().filter(|r| r.loc == Location::Monster) {
                    let Some(m) = self.field_card_mut(r) else { continue };
                    if matches!(op, Operation::Mark { .. }) {
                        if !m.sigil_marks.contains(&sigil) {
                            m.sigil_marks.push(sigil);
                        }
                    } else {
                        m.sigil_used.retain(|&(s, _)| s != sigil);
                        m.sigil_used.push((sigil, turn));
                    }
                    done += 1;
                }
                return OpFlow::Next(done);
            }
            Operation::EffectProofUntilStandby { .. } => {}
            _ => return OpFlow::Next(0),
        }
        // The end of the user's next Standby Phase: in their own turn, the
        // next one's (this one's, before it).
        let until = match (self.turn_player == me, self.phase) {
            (true, Phase::Draw) => self.turn,
            (true, _) => self.turn + 2,
            (false, _) => self.turn + 1,
        };
        self.sigb.effect_proof.retain(|e| e.2 >= turn);
        let mut done = 0;
        for r in picked {
            if let Some(id) = self.card_at(r).filter(|_| r.loc == Location::Monster) {
                self.sigb.effect_proof.push((r, id, until));
                done += 1;
            }
        }
        OpFlow::Next(done)
    }

    // ------------------------------------------------------------ filters, conditions, amounts

    /// The filter flags these sigils added (`equip_spells_min`, `lost_equip`).
    pub(super) fn sigb_matches(&self, f: &CardFilter, r: CardRef) -> bool {
        if let Some(n) = f.equip_spells_min {
            let spells = self
                .equips_of(r)
                .into_iter()
                .filter(|&(id, _)| self.card(id).is_some_and(|c| c.kind == CardKind::Spell && c.subtypes.contains(&Subtype::Equip)))
                .count();
            if r.loc != Location::Monster || spells < n {
                return false;
            }
        }
        if f.lost_equip {
            let Some(id) = self.card_at(r).filter(|_| r.loc == Location::Grave) else { return false };
            let turn = self.turn;
            let lost = self.rds.lost_equips.iter().any(|&(card, t, _, destroyed, mine, _)| card == id && t == turn && destroyed && mine);
            if !lost {
                return false;
            }
        }
        true
    }

    /// Riptide: whether the monster that set off the trigger destroyed, in
    /// its last battle, a monster matching `f` (seen from `me`).
    pub(super) fn sigb_trigger_killed(&self, f: &CardFilter, me: PlayerId, trigger_card: Option<CardRef>) -> bool {
        let Some(&(owner, id)) = trigger_card.and_then(|t| self.field_card(t)).and_then(|m| m.battle_kills.last()) else {
            return false;
        };
        players_for(f.controller, me).contains(&owner) && self.card_matches(f, id)
    }

    /// The monster that caused the trigger destroyed, in its last battle, a
    /// monster the sigil at `this` had marked (Apex Predator).
    pub(super) fn sigb_trigger_killed_marked(&self, this: Option<CardRef>, trigger_card: Option<CardRef>) -> bool {
        let Some(sigil) = this.and_then(|t| self.card_at(t)) else { return false };
        trigger_card.and_then(|t| self.field_card(t)).is_some_and(|m| m.last_kill_marks.contains(&sigil))
    }

    /// The amounts these sigils added (`percent`, `standby_cost`).
    pub(super) fn sigb_amount(&self, a: &Amount, ctx: &Ctx) -> i32 {
        match a {
            Amount::Percent { percent, of } => self.amount(of, ctx) * percent / 100,
            Amount::StandbyCost { standby_cost } => self
                .candidates(standby_cost, ctx.me, ctx.this)
                .into_iter()
                .filter(|&r| self.field_card(r).is_some_and(|m| m.position.is_face_up()))
                // Only those whose own Standby effect runs, so Pandemonium
                // waives a cost (upstream refunds the waived payments).
                .filter(|&r| !self.effects_negated(r))
                .filter_map(|r| self.card_at(r).and_then(|id| self.card(id)))
                .filter_map(|c| c.effects.iter().filter(|e| e.trigger == Trigger::Standby).find_map(|e| first_fixed_cost(&e.operation)))
                .sum(),
            _ => 0,
        }
    }
}
