//! Operations about attacks and battles.

use super::*;

impl Duel {
    pub(super) fn battle_op(&mut self, op: &Operation, ctx: &mut Ctx, me: PlayerId, picked: Vec<CardRef>, mut done: usize, ev: &mut Vec<Event>) -> OpFlow {
        match op {
            Operation::ExtraBattlePhase => {
                // Before the user's Battle Phase: this turn; otherwise
                // their next turn.
                let now = self.turn_player == me && matches!(self.phase, Phase::Draw | Phase::Standby | Phase::Main1);
                let turn = if now {
                    self.turn
                } else if self.turn_player == me {
                    self.turn + 2
                } else {
                    self.turn + 1
                };
                self.players[me].bp_twice_turn = Some(turn);
            }
            Operation::EndBattlePhase => {
                if self.phase == Phase::Battle {
                    self.end_battle = true;
                }
            }
            Operation::NoAttackNextTurn { .. } => {
                let at = self.turn + 2;
                for r in picked {
                    if let Some(m) = self.field_card_mut(r).filter(|_| r.loc == Location::Monster) {
                        m.no_attack_turn = Some(at);
                    }
                }
            }
            Operation::ZeroAtkThisBattle { battle_phase: false, .. } => self.zero_atk.extend(picked),
            Operation::ZeroAtkThisBattle { battle_phase: true, .. } => {
                for r in picked {
                    if let Some(m) = self.field_card_mut(r).filter(|_| r.loc == Location::Monster) {
                        m.zero_atk_bp = true;
                    }
                }
            }
            Operation::NoBattleDamage { to, this_turn } => {
                for p in players_for(*to, me) {
                    if *this_turn {
                        self.no_damage_turn[p] = Some(self.turn);
                    } else {
                        self.no_damage[p] = true;
                    }
                }
            }
            Operation::NoBattleDestruction { to } => {
                for p in players_for(*to, me) {
                    self.battle_safe_turn[p] = Some(self.turn);
                }
            }
            Operation::NoBattlePhase { to } => {
                for p in players_for(*to, me) {
                    self.no_bp_turn[p] = Some(self.turn);
                }
            }
            Operation::ChangeAttacker { .. } => {
                done = 0;
                if let (Some((attacker, target)), Some(&n)) = (self.attack, picked.first())
                    && n.loc == Location::Monster
                    && n.player == attacker.player
                    && n != attacker
                {
                    ev.push(Event::AttackNegated { player: attacker.player });
                    let m = self.field_card_mut(n).expect("chosen");
                    m.attacked_this_turn = true;
                    if !m.position.is_attack() {
                        m.position = Position::FaceUpAttack;
                        ev.push(Event::PositionChanged { player: n.player, zone: n.idx, position: Position::FaceUpAttack });
                    }
                    self.change_attack(n, target, ev);
                    done = 1;
                }
            }
            Operation::NegateAttack => {
                done = 0;
                if let Some((attacker, _)) = self.attack {
                    self.todo.retain(|t| !matches!(t, Todo::DamageStart { .. } | Todo::DamageCalc { .. }));
                    self.spawned.retain(|t| !matches!(t, Todo::DamageStart { .. } | Todo::DamageCalc { .. }));
                    ev.push(Event::AttackNegated { player: attacker.player });
                    done = 1;
                }
            }
            Operation::DestroyAttackerAfterBattle => self.punch = self.attack.is_some(),
            Operation::NoAttackWhile { lock_position, .. } => {
                let Some(src) = ctx.zone_ref.or_else(|| self.locate_this(ctx)) else {
                    ctx.done = 0;
                    return OpFlow::Skip;
                };
                for r in picked {
                    if let Some(m) = self.field_card_mut(r).filter(|_| r.loc == Location::Monster) {
                        m.bound_by = Some((src, ctx.card));
                        if *lock_position {
                            m.pos_bound_by = Some((src, ctx.card));
                        }
                    }
                }
            }
            Operation::Retarget => {
                done = 0;
                let new = ctx.chosen.iter().flat_map(|(_, v)| v.iter().copied()).next();
                if let (Some(i), Some(t)) = (ctx.answers, new)
                    && i < self.chain.len()
                {
                    let l = &self.chain[i];
                    let fits = self
                        .effect(l.card, l.trigger)
                        .and_then(|e| e.choose.first())
                        .is_some_and(|c| self.matches(&c.filter, l.player, t, Some(l.source)));
                    if fits && let Some(id) = self.card_at(t) && !self.chain[i].targets.is_empty() {
                        self.chain[i].targets[0] = (t, id);
                        done = 1;
                    }
                }
            }
            Operation::RedirectAttack => {
                done = 0;
                let new = ctx.chosen.iter().flat_map(|(_, v)| v.iter().copied()).next();
                if let (Some((a, _)), Some(t)) = (self.attack, new)
                    && t.loc == Location::Monster
                    && t.player == opponent(a.player)
                    && self.attackable(t)
                {
                    self.change_attack(a, AttackTarget::Monster(t.idx), ev);
                    // Its new target is the field it attacks into: no replay
                    // (Magical Arm Shield's taken monster).
                    self.attack_field = self.opponent_monsters();
                    done = 1;
                }
            }
            Operation::AttackDirectly => {
                done = 0;
                if let Some((a, _)) = self.attack.filter(|(a, _)| a.loc == Location::Monster) {
                    self.change_attack(a, AttackTarget::Direct, ev);
                    done = 1;
                }
            }
            Operation::MustAttack { .. } => {
                    let turn = self.turn;
                for r in picked {
                    if let Some(m) = self.field_card_mut(r).filter(|_| r.loc == Location::Monster) {
                        m.must_attack_turn = Some(turn);
                    }
                }
            }
            Operation::PiercingUntilEnd { .. } => {
                let turn = self.turn;
                for r in picked {
                    if let Some(m) = self.field_card_mut(r).filter(|_| r.loc == Location::Monster) {
                        m.piercing_turn = Some(turn);
                    }
                }
            }
            Operation::FusionBanishThisTurn { fusion } => {
                self.players[me].fusion_banish = Some((self.turn, fusion.clone()));
            }
            Operation::ShieldUntilEnd { .. } => {
                let turn = self.turn;
                for r in picked {
                    if let Some(m) = self.field_card_mut(r).filter(|_| r.loc == Location::Monster) {
                        m.shielded_turn = Some(turn);
                    }
                }
            }
            Operation::PiercingThisTurn { to } => {
                for p in players_for(*to, me) {
                    self.piercing_turn[p] = Some(self.turn);
                }
            }
            Operation::NoDirectAttack { .. } => {
                for r in picked {
                    if let Some(m) = self.field_card_mut(r).filter(|_| r.loc == Location::Monster) {
                        m.no_direct = true;
                    }
                }
            }
            Operation::AttackAll { .. } => {
                done = 0;
                let turn = self.turn;
                if let Some(&r) = picked.first().filter(|r| r.loc == Location::Monster) {
                    for z in 0..MONSTER_ZONES {
                        let o = CardRef::monster(r.player, z);
                        if let Some(m) = self.field_card_mut(o) {
                            if o == r {
                                m.attack_all_turn = Some(turn);
                            } else {
                                m.no_attack_turn = Some(turn);
                            }
                        }
                    }
                    done = 1;
                }
            }
            Operation::SkipToEndPhase => self.skip_to_end = Some(self.turn),
            Operation::ChangeDamage { reflect } => {
                done = 0;
                if let Some(i) = ctx.answers.filter(|&i| i < self.chain.len()) {
                    self.damage_changes.push((i, me, *reflect));
                    done = 1;
                }
            }
            Operation::ExtraAttackThisTurn { again, .. } => {
                let turn = self.turn;
                for r in picked {
                    if let Some(m) = self.field_card_mut(r).filter(|_| r.loc == Location::Monster) {
                        // Combination Attack: as many more as it has
                        // declared; Gray Wing: one more. The largest
                        // counts.
                        let value = if *again { m.attacks } else { 1 };
                        let n = m.extra_attack.filter(|&(t, _)| t == turn).map_or(0, |(_, n)| n);
                        m.extra_attack = Some((turn, n.max(value)));
                    }
                }
            }
            Operation::ProtectFromAttacks { filter } => self.attack_shields.push((self.turn, me, filter.clone())),
            Operation::OnBattleDamage { then, .. } => {
                let turn = self.turn;
                for r in picked.into_iter().filter(|r| r.loc == Location::Monster) {
                    if let Some(id) = self.card_at(r) {
                        self.battle_watches.push((turn, me, r, id, ctx.card, then.clone()));
                    }
                }
            }
            Operation::Battle { attacker, target, damage } => {
                let a = self.select(attacker, ctx).into_iter().find(|r| r.loc == Location::Monster);
                let t = self.select(target, ctx).into_iter().find(|r| r.loc == Location::Monster && Some(*r) != a);
                if let (Some(a), Some(t)) = (a, t) {
                    self.battle_now(a, t, *damage, ev);
                }
            }
            _ => unreachable!("not a battle operation"),
        }
        OpFlow::Next(done)
    }
}
