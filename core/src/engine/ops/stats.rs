//! Operations that change ATK/DEF, Types and counters.

use super::*;

impl Duel {
    pub(super) fn stats_op(&mut self, op: &Operation, ctx: &mut Ctx, me: PlayerId, picked: Vec<CardRef>, mut done: usize, ev: &mut Vec<Event>) -> OpFlow {
        match op {
            Operation::DoubleBaseAtk { .. } => {
                for r in picked {
                    if let Some(m) = self.field_card_mut(r).filter(|_| r.loc == Location::Monster) {
                        m.doubled = true;
                    }
                }
            }
            // Continuous: applied in `stat` while the card is face-up.
            Operation::FieldBoost { .. } => {}
            Operation::BoostUntilEnd { atk, def, per, per_chosen, per_declared, lasts, double, half, per_done, times, while_face_up, .. } => {
                let mut n = 1;
                if let Some(a) = times {
                    n = self.amount(a, ctx);
                }
                // Gandora the Dragon of Destruction: for each card destroyed.
                if *per_done {
                    n = ctx.done as i32;
                }
                if let Some(f) = per {
                    n = self.candidates(f, me, ctx.this).len() as i32;
                }
                if let Some(name) = per_chosen {
                    n = ctx.chosen.iter().filter(|(c, _)| c == name).map(|(_, v)| v.len()).sum::<usize>() as i32;
                }
                if let Some(i) = per_declared {
                    n = ctx.declared.get(*i).map_or(0, |&v| v as i32);
                }
                let until = match lasts {
                    Duration::Turn | Duration::Battle | Duration::BattlePhase => Some(self.turn),
                    Duration::NextTurn => Some(self.turn + 1),
                    Duration::Forever => None,
                };
                let (battle, battle_phase) = (*lasts == Duration::Battle, *lasts == Duration::BattlePhase);
                for r in picked {
                    let now = self.atk(r);
                    if let Some(m) = self.field_card_mut(r).filter(|_| r.loc == Location::Monster) {
                        m.boosts.push(TempBoost {
                            atk: atk * n + if *double { now } else { 0 } - if *half { now - now / 2 } else { 0 },
                            def: def * n,
                            until,
                            battle,
                            battle_phase,
                            face_up: *while_face_up,
                        });
                    }
                }
            }
            Operation::SwapAtkDef { .. } => {
                for r in picked {
                    if let Some(m) = self.field_card_mut(r).filter(|_| r.loc == Location::Monster) {
                        m.swapped = !m.swapped;
                    }
                }
            }
            Operation::ReverseBoosts => self.reverse_turn = Some(self.turn),
            Operation::Halve { .. } => {
                let Some(src) = ctx.zone_ref else {
                    ctx.done = 0;
                    return OpFlow::Skip;
                };
                for r in picked {
                    if let Some(m) = self.field_card_mut(r).filter(|_| r.loc == Location::Monster) {
                        m.halved_by = Some((src, ctx.card));
                    }
                }
            }
            Operation::RemoveCounters { count, per_target_atk, .. } => {
                let mut left = match per_target_atk {
                    Some(each) => self.fet_counters_for(ctx, *each),
                    None => count.unwrap_or(u32::MAX),
                };
                done = 0;
                let mut emptied = Vec::new();
                for r in picked {
                    let Some(f) = self.field_card_mut(r) else { continue };
                    let n = f.spell_counters.min(left);
                    if n == 0 {
                        continue;
                    }
                    f.spell_counters -= n;
                    left -= n;
                    done += n as usize;
                    if f.spell_counters == 0 {
                        emptied.push(r);
                    }
                }
                // Pitch-Black Power Stone: gone with its last one.
                for r in emptied {
                    if self.own_statics(r).iter().any(|s| matches!(s, Static::SpellCounter { destroy_at_zero: true, .. })) {
                        self.destroy(r, ev);
                    }
                }
            }
            Operation::HalveBaseAtk { until_end, .. } => {
                done = 0;
                let turn = self.turn;
                for r in picked {
                    // Shrink: half its original ATK as it is now, this turn.
                    let half = self.base_atk(r) / 2;
                    if let Some(m) = self.field_card_mut(r).filter(|m| r.loc == Location::Monster && m.position.is_face_up()) {
                        if *until_end {
                            m.base_atk_set = Some((half, turn));
                        } else {
                            m.base_halved = true;
                        }
                        done += 1;
                    }
                }
            }
            Operation::SwapBaseAtk => {
                done = 0;
                let both: Vec<CardRef> = self
                    .select(&Selector::Targets, ctx)
                    .into_iter()
                    .filter(|&r| r.loc == Location::Monster && self.field_card(r).is_some_and(|m| m.position.is_face_up()))
                    .collect();
                if let [a, b] = both[..] {
                    let (va, vb) = (self.base_atk(a), self.base_atk(b));
                    let turn = self.turn;
                    if let Some(m) = self.field_card_mut(a) {
                        m.base_atk_set = Some((vb, turn));
                    }
                    if let Some(m) = self.field_card_mut(b) {
                        m.base_atk_set = Some((va, turn));
                    }
                    done = 2;
                }
            }
            Operation::CompareLevels { first, second, damage } => {
                done = 0;
                let get = |name: &String| ctx.chosen.iter().find(|(n, _)| n == name).and_then(|(_, v)| v.first().copied());
                let (Some(a), Some(b)) = (get(first), get(second)) else { return OpFlow::Skip };
                let level = |d: &Self, r: CardRef| {
                    d.card_at(r).and_then(|id| d.card(id)).filter(|c| c.is_monster()).map_or(0, |c| c.level)
                };
                for r in [a, b] {
                    if let Some(card) = self.card_at(r) {
                        ev.push(Event::Revealed { player: r.player, card });
                    }
                }
                let lower = match level(self, a).cmp(&level(self, b)) {
                    Ordering::Less => a,
                    Ordering::Greater => b,
                    Ordering::Equal => return OpFlow::Skip,
                };
                if let Some((card, _, owner)) = self.take(lower, ev) {
                    self.put_in_grave(owner, card, false, lower, ev);
                    ev.push(Event::SentToGrave { player: lower.player, card });
                    self.change_lp(lower.player, -damage, ev);
                    done = 1;
                }
            }
            Operation::SetRaceUntilEnd { race, .. } => {
                let turn = self.turn;
                for r in picked {
                    if let Some(m) = self.field_card_mut(r).filter(|_| r.loc == Location::Monster) {
                        m.race_until = Some((race.clone(), turn));
                    }
                }
            }
            _ => unreachable!("not a stats operation"),
        }
        OpFlow::Next(done)
    }
}
