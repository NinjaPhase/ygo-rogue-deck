//! Operations that change control, battle position and equips.

use super::*;

impl Duel {
    pub(super) fn control_op(&mut self, op: &Operation, ctx: &mut Ctx, me: PlayerId, picked: Vec<CardRef>, mut done: usize, ev: &mut Vec<Event>) -> OpFlow {
        match op {
            Operation::ChangePosition { .. } | Operation::SwapPosition { .. } => {
                let (to, no_flip_effect, lock) = match op {
                    Operation::ChangePosition { to, no_flip_effect, lock, .. } => (Some(*to), *no_flip_effect, *lock),
                    _ => (None, false, false),
                };
                let turn = self.turn;
                for t in picked {
                    let Some(m) = self.players[t.player].monsters.get_mut(t.idx).and_then(Option::as_mut) else {
                        continue;
                    };
                    let position = match to {
                        Some(BattlePosition::Attack) => Position::FaceUpAttack,
                        Some(BattlePosition::Defense) => Position::FaceUpDefense,
                        // Curse of Fiend: Attack to Defense, Defense
                        // (also face-down) to face-up Attack.
                        None if m.position.is_attack() => Position::FaceUpDefense,
                        None => Position::FaceUpAttack,
                    };
                    if lock {
                        m.position_locked_until = Some(turn);
                    }
                    let from = m.position;
                    let flipped = !m.position.is_face_up();
                    if m.position != position {
                        m.position = position;
                        if flipped {
                            m.flipped = true;
                            m.flipped_turn = Some(turn);
                        }
                        let card = m.card;
                        if flipped {
                            ev.push(Event::Flip { player: t.player, zone: t.idx, card });
                        }
                        ev.push(Event::PositionChanged { player: t.player, zone: t.idx, position });
                        if flipped && !no_flip_effect {
                            self.spawn_flip(t, card);
                        }
                        self.spawn_position_trigger(t, card, from, position);
                    }
                }
            }
            Operation::LockAllPositions => self.positions_locked_turn = Some(self.turn),
            Operation::SwapControl { .. } => {
                done = 0;
                let this = self.locate_this(ctx).filter(|r| r.loc == Location::Monster && r.player == me);
                let t = picked.into_iter().find(|r| r.loc == Location::Monster && r.player != me);
                if let (Some(a), Some(b)) = (this, t) {
                    self.swap_control(a, b, ev);
                    done = 1;
                }
            }
            Operation::MoveEquip => {
                done = 0;
                let refs: Vec<CardRef> = ctx.chosen.iter().flat_map(|(_, v)| v.iter().copied()).collect();
                let (Some(&er), Some(&t)) = (refs.first(), refs.get(1)) else { return OpFlow::Skip };
                let Some(card) = self.field_card(er).filter(|f| f.equipped_to.is_some()).map(|f| f.card) else {
                    return OpFlow::Skip;
                };
                // The monster it moves to must be one it could equip.
                let filter = self
                    .card(card)
                    .and_then(|c| c.effects.iter().find(|e| e.is_equip()))
                    .and_then(|e| e.choose.first())
                    .map(|c| c.filter.clone());
                let ok = self.field_card(t).is_some_and(|m| m.position.is_face_up())
                    && filter.is_none_or(|f| self.matches(&f, er.player, t, Some(er)));
                if ok {
                    self.field_card_mut(er).expect("checked").equipped_to = Some(t);
                    ev.push(Event::Equip { player: er.player, card, to: t });
                    // Snatch Steal: the old monster goes back (check_state)
                    // and the new one is taken while it stays equipped.
                    let takes = self.card(card).is_some_and(|c| {
                        c.effects.iter().flat_map(|e| &e.operation).any(|o| {
                            matches!(o, Operation::TakeControl { while_equipped: true, .. })
                        })
                    });
                    if takes
                        && t.player != er.player
                        && let Some(nr) = self.move_control(t, er.player, false, ev)
                    {
                        self.field_card_mut(nr).expect("moved").held_by = Some((er, card));
                    }
                    done = 1;
                }
            }
            Operation::Flip { no_flip_effect, .. } => {
                let turn = self.turn;
                for t in picked {
                    let Some(m) = self.players[t.player].monsters.get_mut(t.idx).and_then(Option::as_mut) else {
                        continue;
                    };
                    if m.position.is_face_up() {
                        continue;
                    }
                    m.position = Position::FaceUpDefense;
                    m.flipped = true;
                    m.flipped_turn = Some(turn);
                    let card = m.card;
                    ev.push(Event::Flip { player: t.player, zone: t.idx, card });
                    if !no_flip_effect {
                        self.spawn_flip(t, card);
                    }
                }
            }
            Operation::TogglePosition { .. } => {
                for t in picked {
                    let Some(m) = self.players[t.player].monsters.get_mut(t.idx).and_then(Option::as_mut) else {
                        continue;
                    };
                    if !m.position.is_face_up() {
                        continue;
                    }
                    let from = m.position;
                    m.position = if from.is_attack() { Position::FaceUpDefense } else { Position::FaceUpAttack };
                    let (card, position) = (m.card, m.position);
                    ev.push(Event::PositionChanged { player: t.player, zone: t.idx, position });
                    self.spawn_position_trigger(t, card, from, position);
                }
            }
            Operation::Equip { to, .. } => {
                done = 0;
                let first = match to {
                    Some(sel) => self.select(sel, ctx).into_iter().next(),
                    None => ctx.chosen.iter().flat_map(|(_, v)| v.iter().copied()).next(),
                };
                let Some(t) = first.filter(|&t| self.field_card(t).is_some()) else { return OpFlow::Skip };
                // Spell effects don't reach it (The Legendary Fisherman).
                if self.card(ctx.card).is_some_and(|c| c.kind == CardKind::Spell) && self.unaffected_by_spells(t, Some(me)) {
                    return OpFlow::Skip;
                }
                let zr = match ctx.zone_ref.filter(|z| z.loc == Location::SpellTrap) {
                    Some(z) => Some(z),
                    // A monster card equipped from the hand (Cocoon) or
                    // the GY (Dark Necrofear).
                    None => match self.locate_this(ctx).filter(|r| matches!(r.loc, Location::Hand | Location::Grave)) {
                        Some(h) => match self.players[me].free_spell_trap_zone() {
                            Some(z) => {
                                let (card, ..) = self.take(h, ev).expect("located");
                                self.players[me].spell_traps[z] = Some(FieldCard::new(card, Position::FaceUpAttack, self.turn));
                                Some(CardRef::spell_trap(me, z))
                            }
                            None => None,
                        },
                        None => None,
                    },
                };
                if let Some(zr) = zr {
                    let card = self.card_at(zr).expect("placed");
                    let st = self.players[me].spell_traps[zr.idx].as_mut().expect("placed above");
                    st.equipped_to = Some(t);
                    st.counter = 0;
                    ctx.stays = true;
                    ctx.equip_ref = Some(zr);
                    done = 1;
                    ev.push(Event::Equip { player: me, card, to: t });
                    self.equipped(zr, t, ev);
                }
            }
            Operation::TakeControl { until_end, while_equipped, .. } => {
                for r in picked.into_iter().filter(|r| r.loc == Location::Monster && r.player != me) {
                    let moved = self.move_control(r, me, *until_end, ev);
                    // The later operations find it where it is now (Magical
                    // Arm Shield's attack goes to it).
                    if let Some(nr) = moved {
                        for (_, refs) in ctx.chosen.iter_mut() {
                            refs.iter_mut().filter(|c| **c == r).for_each(|c| *c = nr);
                        }
                    }
                    if let Some(nr) = moved
                        && *while_equipped
                        && let Some(er) = ctx.equip_ref
                    {
                        let eid = self.card_at(er).unwrap_or_default();
                        self.field_card_mut(nr).expect("moved").held_by = Some((er, eid));
                    }
                }
            }
            Operation::GiveControl { .. } => {
                for r in picked.into_iter().filter(|r| r.loc == Location::Monster) {
                    self.move_control(r, opponent(r.player), false, ev);
                }
            }
            Operation::SwitchPosition { .. } => {
                done = 0;
                for t in picked.into_iter().filter(|r| r.loc == Location::Monster) {
                    let Some(m) = self.field_card_mut(t).filter(|m| m.position.is_face_up()) else { continue };
                    let from = m.position;
                    m.position = if from.is_attack() { Position::FaceUpDefense } else { Position::FaceUpAttack };
                    m.position_changed_this_turn = true;
                    let (card, position) = (m.card, m.position);
                    ev.push(Event::PositionChanged { player: t.player, zone: t.idx, position });
                    self.spawn_position_trigger(t, card, from, position);
                    done += 1;
                }
            }
            Operation::MoveEquips { .. } => {
                done = 0;
                let Some(&t) = picked.first().filter(|r| r.loc == Location::Monster) else { return OpFlow::Skip };
                for p in 0..2 {
                    for z in 0..SPELL_TRAP_ZONES {
                        let er = CardRef::spell_trap(p, z);
                        let Some(st) = self.field_card(er) else { continue };
                        if st.equipped_to.is_none() || st.equipped_to == Some(t) {
                            continue;
                        }
                        let card = st.card;
                        self.field_card_mut(er).expect("checked").equipped_to = Some(t);
                        ev.push(Event::Equip { player: p, card, to: t });
                        done += 1;
                        if !self.can_equip(card, p, t) {
                            self.destroy(er, ev);
                        }
                    }
                }
            }
            Operation::BecomeEquip { to, atk, def, union, .. } => {
                done = 0;
                let Some(target) = self.select(to, ctx).into_iter().find(|t| t.loc == Location::Monster) else {
                    ctx.done = 0;
                    return OpFlow::Skip;
                };
                let target_card = self.card_at(target);
                let mut cards: Vec<CardRef> = picked.into_iter().filter(|&r| r != target).collect();
                // A Union equipped by another card (Formation Union): only
                // to a monster its own Union effect could equip, with the
                // ATK/DEF that effect gives.
                let mut bonus = [*atk, *def];
                if *union
                    && let Some(&u) = cards.first()
                    && let Some(id) = self.card_at(u).filter(|&id| id != ctx.card)
                {
                    let own = self.card(id).and_then(|c| {
                        c.effects.iter().find_map(|e| {
                            e.operation.iter().find_map(|o| match o {
                                Operation::BecomeEquip { union: true, atk, def, .. } => {
                                    Some((e.choose.first().map(|c| c.filter.clone()), [*atk, *def]))
                                }
                                _ => None,
                            })
                        })
                    });
                    match own {
                        Some((f, b)) if f.as_ref().is_none_or(|f| self.matches(f, me, target, Some(u))) => bonus = b,
                        _ => cards.clear(),
                    }
                }
                for (_, card, _, owner) in self.take_all(&cards, ev) {
                    // The target may have left (it was among the cards).
                    if self.card_at(target) != target_card {
                        self.put_in_grave(owner, card, false, CardRef::new(owner, Location::Banished, 0), ev);
                        continue;
                    }
                    let Some(zone) = self.players[me].free_spell_trap_zone() else {
                        self.put_in_grave(owner, card, false, CardRef::new(owner, Location::Banished, 0), ev);
                        ev.push(Event::SentToGrave { player: owner, card });
                        continue;
                    };
                    let mut fc = FieldCard::new(card, Position::FaceUpAttack, self.turn);
                    fc.equipped_to = Some(target);
                    fc.equip_bonus = bonus;
                    fc.owner = (owner != me).then_some(owner);
                    fc.union = *union;
                    // A Union's once-per-turn effect was just used.
                    if *union && card == ctx.card {
                        fc.used_turn = Some(self.turn);
                    }
                    self.players[me].spell_traps[zone] = Some(fc);
                    ev.push(Event::Equip { player: me, card, to: target });
                    self.equipped(CardRef::spell_trap(me, zone), target, ev);
                    done += 1;
                }
            }
            Operation::LockPosition { .. } => {
                let until = self.turn + 2;
                for r in picked {
                    if let Some(m) = self.field_card_mut(r).filter(|_| r.loc == Location::Monster) {
                        m.position_locked_until = Some(until);
                    }
                }
            }
            Operation::ReshuffleMonsters => self.reshuffle_monsters(ev),
            Operation::MagicalHats => {
                let chosen = ctx.chosen.clone();
                self.magical_hats(me, &chosen, ev);
            }
            Operation::ShuffleSetMonsters => {
                let zones: Vec<usize> = (0..MONSTER_ZONES)
                    .filter(|&z| self.players[me].monsters[z].as_ref().is_some_and(|m| m.position == Position::FaceDownDefense))
                    .collect();
                let mut cards: Vec<Option<FieldCard>> = zones.iter().map(|&z| self.players[me].monsters[z].take()).collect();
                cards.shuffle(&mut self.rng);
                for (&z, fc) in zones.iter().zip(cards) {
                    self.players[me].monsters[z] = fc;
                }
                done = zones.len();
            }
            Operation::ExchangeControl { what, with, lock_position } => {
                done = 0;
                let a = self.select(what, ctx).into_iter().find(|r| r.loc == Location::Monster);
                let b = self.select(with, ctx).into_iter().find(|r| r.loc == Location::Monster);
                if let (Some(a), Some(b)) = (a, b)
                    && a.player != b.player
                {
                    let ids = (self.card_at(a), self.card_at(b));
                    self.swap_control(a, b, ev);
                    if *lock_position {
                        let turn = self.turn;
                        for (p, id) in [(a.player, ids.1), (b.player, ids.0)] {
                            for m in self.players[p].monsters.iter_mut().flatten() {
                                if Some(m.card) == id {
                                    m.position_locked_until = Some(turn);
                                }
                            }
                        }
                    }
                    done = 1;
                }
            }
            _ => unreachable!("not a control operation"),
        }
        OpFlow::Next(done)
    }
}
