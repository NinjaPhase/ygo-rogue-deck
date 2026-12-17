//! Operations on LP, the turn, locks, protection and reveals.

use super::*;

impl Duel {
    pub(super) fn duel_op(&mut self, op: &Operation, ctx: &mut Ctx, me: PlayerId, picked: Vec<CardRef>, mut done: usize, ev: &mut Vec<Event>) -> OpFlow {
        match op {
            Operation::PayLp { amount } => {
                let n = self.amount(amount, ctx);
                let n = if self.ast_free_cost(ctx) { 0 } else { n };
                let before = self.sigb.paying_for.replace(ctx.card);
                self.pay_lp(me, n, ev);
                self.sigb.paying_for = before;
            }
            Operation::RevealHand { of } => {
                for p in players_for(*of, me) {
                    self.players[p].hand_shown = true;
                    ev.push(Event::HandRevealed { player: p, cards: self.players[p].hand.clone() });
                }
            }
            Operation::Reveal { .. } => {
                for r in picked {
                    if let Some(card) = self.card_at(r) {
                        ev.push(Event::Revealed { player: r.player, card });
                    }
                }
            }
            Operation::RevealTop { count } => {
                let tp = self.turn_player;
                done = 0;
                for p in [tp, opponent(tp)] {
                    let len = self.players[p].deck.len();
                    for idx in (len.saturating_sub(*count)..len).rev() {
                        ev.push(Event::Revealed { player: p, card: self.players[p].deck[idx] });
                        done += 1;
                    }
                }
            }
            Operation::Damage { to, amount } => {
                let n = self.amount(amount, ctx);
                // Dark Room of Nightmare's own damage doesn't set it off.
                let quiet = self.card(ctx.card).is_some_and(|c| {
                    c.effects.iter().any(|e| matches!(e.trigger, Trigger::Whenever { event: EventKind::EffectDamage, .. }))
                });
                let before = std::mem::replace(&mut self.quiet_damage, quiet);
                // Scorched Hourglass: a sigil's echo isn't set off by its own
                // damage.
                let dealing = self.sigb.dealing.replace(ctx.card);
                for p in players_for(*to, me) {
                    // Hallowed Life Barrier.
                    if self.sod_damage_blocked(p, me) || self.rds_effect_damage_blocked(p) {
                        continue;
                    }
                    // Barrel Behind the Door, Trap of Board Eraser.
                    let change = ctx.link.and_then(|l| self.damage_changes.iter().find(|&&(cl, cp, _)| cl == l && cp == p).copied());
                    let from_sigil = ctx.this.or(ctx.zone_ref).is_some_and(|r| r.loc == Location::Sigil);
                    match change {
                        Some((_, _, true)) => {
                            let n = self.shielded_effect_damage(opponent(p), n, from_sigil);
                            self.change_lp(opponent(p), -n, ev);
                            self.sigb_reflect(ev);
                        }
                        Some((_, _, false)) => {}
                        None => self.effect_damage(p, n, from_sigil, true, ev),
                    }
                }
                self.sigb.dealing = dealing;
                self.quiet_damage = before;
            }
            Operation::Recover { to, amount } => {
                let n = self.amount(amount, ctx);
                for p in players_for(*to, me) {
                    // Bad Reaction to Simochi: damage instead.
                    // Reversed Remedy: either player's.
                    // Effect Reverser: either way, as it says.
                    let reversed = self.recover_reversed(p);
                    let before = self.players[p].lp;
                    // Withered Hope scales what is gained.
                    self.change_lp(p, if reversed { -n } else { self.scaled_recover(p, n) }, ev);
                    // Rogue sigils answer LP gained by an effect.
                    let gained = self.players[p].lp - before;
                    if !reversed && gained > 0 {
                        // The card whose effect it was, wherever it is now (a
                        // monster that Tributed itself: in the GY).
                        let card = self
                            .locate_this(ctx)
                            .or_else(|| {
                                let p = ctx.this?.player;
                                let i = self.players[p].graveyard.iter().rposition(|&c| c == ctx.card)?;
                                Some(CardRef::grave(p, i))
                            })
                            .or(ctx.zone_ref);
                        self.happened.push(Happening { kind: EventKind::LpGained, player: p, count: gained as usize, card });
                    }
                }
            }
            Operation::Jester { heads } => self.players[me].jester = Some(*heads),
            Operation::LoseLp { amount } => {
                let n = self.amount(amount, ctx).max(0);
                self.lose_lp(me, n, ev);
            }
            Operation::Win => self.finish(DuelResult::Win { winner: me, reason: WinReason::Exodia }, ev),
            Operation::ProtectTraps => {
                // Only while this card is still on the field; it stays
                // there until the chain ends.
                if let (Some(by), Some(link)) = (ctx.zone_ref, ctx.answers.filter(|&i| i < self.chain.len())) {
                    self.replacements.push(DestroyReplace { by, card: ctx.card, link, protects: ctx.protects.clone() });
                    self.leave_at_chain_end.push((by, ctx.card));
                    ctx.stays = true;
                }
            }
            Operation::Doom { turns, equip_to_hand, every_turn, .. } => {
                let (turn, tp, card) = (self.turn, self.turn_player, ctx.card);
                for r in picked {
                    // The End Phase of its controller's `turns`th turn.
                    let at = match *turns {
                        0 => turn,
                        n if *every_turn => turn + n - 1,
                        n if r.player == tp => turn + 2 * n,
                        n => turn + 2 * n - 1,
                    };
                    if let Some(m) = self.field_card_mut(r).filter(|_| r.loc == Location::Monster) {
                        m.doom_turn = Some(at);
                        m.doom_turns = (*turns).max(1);
                        m.doom_every = *every_turn || *turns == 0;
                        if *equip_to_hand {
                            m.doom_equip = Some(card);
                        }
                    }
                }
            }
            Operation::DamageController { amount, .. } => {
                let n = self.amount(amount, ctx);
                for r in picked {
                    if !self.rds_effect_damage_blocked(r.player) {
                        self.change_lp(r.player, -n, ev);
                    }
                }
            }
            Operation::WinIfControls { ids } => {
                let pl = &self.players[me];
                let all = ids.iter().all(|id| pl.spell_traps.iter().flatten().any(|st| st.card == *id && st.position.is_face_up()));
                if all {
                    self.finish(DuelResult::Win { winner: me, reason: WinReason::DestinyBoard }, ev);
                }
            }
            Operation::ShieldGrave => self.players[me].grave_shield_turn = Some(self.turn),
            Operation::HandTrap => self.players[me].hand_trap_turn = Some(self.turn),
            Operation::SkipPhase { to, phase } => {
                for p in players_for(*to, me) {
                    self.players[p].skip_phases.push(*phase);
                }
            }
            Operation::SkipTurn { to } => {
                for p in players_for(*to, me) {
                    self.players[p].skip_turn = true;
                }
            }
            Operation::SpellTrapLock => {
                // Until the user's next turn.
                let until = self.turn + if self.turn_player == me { 2 } else { 1 };
                self.spell_trap_lock = Some(self.spell_trap_lock.map_or(until, |t| t.max(until)));
            }
            Operation::RevealRandom { controller } => {
                done = 0;
                for p in players_for(*controller, me) {
                    let n = self.players[p].hand.len();
                    if n > 0 {
                        let card = self.players[p].hand[self.rng.gen_range(0..n)];
                        ev.push(Event::Revealed { player: p, card });
                        done += 1;
                    }
                }
            }
            Operation::SpareMonsters => {
                if let Some(link) = ctx.answers.filter(|&i| i < self.chain.len()) {
                    self.spared.push((link, me));
                }
            }
            Operation::ProtectSetCards => {
                let until = if self.turn_player == me { self.turn + 1 } else { self.turn + 2 };
                self.set_safe_until = Some(self.set_safe_until.map_or(until, |t| t.max(until)));
            }
            Operation::SwapLp => {
                let op = opponent(me);
                let (a, b) = (self.players[me].lp, self.players[op].lp);
                for (p, from, to) in [(me, a, b), (op, b, a)] {
                    self.players[p].lp = to;
                    ev.push(Event::LpChanged { player: p, delta: to - from, lp: to, battle: false });
                }
            }
            Operation::AdvanceTurnCount => {
                for p in 0..2 {
                    for z in 0..SPELL_TRAP_ZONES {
                        let Some(st) = &self.players[p].spell_traps[z] else { continue };
                        let Some(lasts) = self.card(st.card).and_then(|c| c.effects.iter().find_map(|e| e.lasts)) else {
                            continue;
                        };
                        if !st.position.is_face_up() {
                            continue;
                        }
                        let st = self.players[p].spell_traps[z].as_mut().expect("checked");
                        st.counter += 1;
                        if st.counter >= lasts.end_phases {
                            self.destroy_spell_trap(p, z, ev);
                        }
                    }
                }
                for r in &mut self.returns {
                    r.left = r.left.saturating_sub(1);
                }
            }
            Operation::HandLimit { size } => self.players[me].hand_limit = Some(*size),
            Operation::NoSummonNextTurn { to } => {
                for p in players_for(*to, me) {
                    // Their next turn: the next one if it is not theirs now.
                    let next = if self.turn_player == p { self.turn + 2 } else { self.turn + 1 };
                    self.players[p].no_summon_turn = Some(next);
                }
            }
            Operation::NoNormalOrFlipSummon { to, next_turn } => {
                for p in players_for(*to, me) {
                    let turn = match (*next_turn, self.turn_player == p) {
                        (false, _) => self.turn,
                        (true, true) => self.turn + 2,
                        (true, false) => self.turn + 1,
                    };
                    self.players[p].no_normal_summon_turn = Some(turn);
                }
            }
            Operation::CountUp => {
                if let Some(f) = self.locate_this(ctx).and_then(|r| self.field_card_mut(r)) {
                    f.counter += 1;
                }
            }
            Operation::BattleSafeUntilEnd { filter, effect } => {
                self.battle_safe_filters.push((me, filter.clone(), self.turn));
                if *effect {
                    self.tlm_effect_safe(me, filter.clone());
                }
            }
            Operation::SkipDraw => self.skip_draw = true,
            Operation::DestroyShield { .. } => {
                for r in picked {
                    if let Some(m) = self.field_card_mut(r) {
                        m.shield += 1;
                    }
                }
            }
            Operation::Lose { who } => {
                if let Some(&p) = players_for(*who, me).first() {
                    self.finish(DuelResult::Win { winner: opponent(p), reason: WinReason::CardEffect }, ev);
                }
            }
            Operation::DrawDuel => self.finish(DuelResult::Draw, ev),
            _ => unreachable!("not a duel operation"),
        }
        OpFlow::Next(done)
    }
}
