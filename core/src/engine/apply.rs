//! Applying an action, and the state checks that follow.

use super::*;

impl Duel {
    /// Apply the prompted player's action.
    pub fn apply(&mut self, action: Action) -> Result<Vec<Event>, DuelError> {
        let ev = self.apply_action(action.clone())?;
        self.steps.push(Step::Act(action));
        Ok(ev)
    }

    pub(super) fn apply_action(&mut self, action: Action) -> Result<Vec<Event>, DuelError> {
        if self.is_over() {
            return Err(DuelError::DuelOver);
        }
        if !self.legal_actions().contains(&action) {
            return Err(DuelError::IllegalAction(action));
        }
        let mut ev = Vec::new();
        let tp = self.turn_player;
        let idle = (self.prompt().kind == PromptKind::Idle).then_some(self.phase);
        match action {
            Action::NextPhase => {
                let next = match self.phase {
                    // The first turn has no Battle Phase.
                    Phase::Main1 if self.turn == 1 || self.no_battle_phase(tp) => Phase::End,
                    p => p.next().expect("NextPhase is illegal in End"),
                };
                self.enter_phase(next, &mut ev);
            }
            Action::ToEndPhase => self.enter_phase(Phase::End, &mut ev),
            Action::BattleAgain => self.enter_phase(Phase::Battle, &mut ev),
            // Over the hand size limit: the discard is picked first.
            Action::EndTurn => {
                if !self.start_hand_limit_discard(tp) {
                    self.end_turn(tp, &mut ev);
                }
            }
            Action::NormalSummon { hand_idx, tributes } => {
                self.normal_summon(tp, hand_idx, &tributes, Position::FaceUpAttack, &mut ev);
            }
            // Rogue sigil Anime Rule #1.
            Action::SummonDefense { hand_idx, tributes } => {
                self.normal_summon(tp, hand_idx, &tributes, Position::FaceUpDefense, &mut ev);
            }
            // Mausoleum of the Emperor.
            Action::LpSummon { hand_idx, set } => self.tlm_lp_summon(hand_idx, set, &mut ev),
            // Light of Intervention: a Set is a Normal Summon in face-up
            // Defense Position.
            Action::SetMonster { hand_idx, tributes } if self.no_set() => {
                self.normal_summon(tp, hand_idx, &tributes, Position::FaceUpDefense, &mut ev);
            }
            Action::SetMonster { hand_idx, tributes } => {
                let extra = self.extra_summon.take();
                let p = extra.unwrap_or(tp);
                let zone = self.summon(p, hand_idx, &tributes, Position::FaceDownDefense, extra.is_none(), &mut ev);
                self.happen(EventKind::MonsterSet, p, Some(CardRef::monster(p, zone)));
                if extra.is_some() && !self.is_over() {
                    self.resolve_chain(&mut ev);
                }
            }
            Action::FlipSummon { zone } => {
                let turn = self.turn;
                // Restless Stone: Set this turn.
                if self.players[tp].monsters[zone].as_ref().is_some_and(|m| m.placed_turn >= turn) {
                    self.sigr_fresh_change_used(tp);
                }
                let m = self.players[tp].monsters[zone].as_mut().expect("legal");
                m.position = Position::FaceUpAttack;
                m.position_changed_this_turn = true;
                m.flipped = true;
                m.flipped_turn = Some(turn);
                m.summoned_turn = Some(turn);
                let card = m.card;
                ev.push(Event::FlipSummon { player: tp, card, zone });
                // It can be negated; once it succeeds, the summon is answered
                // before the flip effect.
                self.spawn_summoning(CardRef::monster(tp, zone), card, SummonKind::Flip);
            }
            Action::ChangePosition { zone } => {
                // Restless Stone: placed this turn.
                if self.players[tp].monsters[zone].as_ref().is_some_and(|m| m.placed_turn >= self.turn) {
                    self.sigr_fresh_change_used(tp);
                }
                let m = self.players[tp].monsters[zone].as_mut().expect("legal");
                let from = m.position;
                m.position = if m.position.is_attack() { Position::FaceUpDefense } else { Position::FaceUpAttack };
                m.position_changed_this_turn = true;
                let (card, to) = (m.card, m.position);
                ev.push(Event::PositionChanged { player: tp, zone, position: to });
                self.spawn_position_trigger(CardRef::monster(tp, zone), card, from, to);
            }
            Action::SetSpellTrap { hand_idx } => {
                self.pay_hand_cost(tp, &mut ev);
                let turn = self.turn;
                let card = self.players[tp].hand[hand_idx];
                // A Field Spell is Set in the field zone, sending the one
                // there to the GY.
                if self.card(card).is_some_and(|c| c.subtypes.contains(&Subtype::Field)) {
                    self.players[tp].hand.remove(hand_idx);
                    if let Some(old) = self.players[tp].field_zone.take() {
                        self.put_in_grave(tp, old.card, false, CardRef::field_zone(tp), &mut ev);
                        ev.push(Event::SentToGrave { player: tp, card: old.card });
                    }
                    self.players[tp].field_zone = Some(FieldCard::new(card, Position::FaceDownDefense, turn));
                    ev.push(Event::SetSpellTrap { player: tp, zone: 0, card, field: true });
                } else {
                    let p = &mut self.players[tp];
                    p.hand.remove(hand_idx);
                    let zone = p.free_spell_trap_zone().expect("legal");
                    p.spell_traps[zone] = Some(FieldCard::new(card, Position::FaceDownDefense, turn));
                    ev.push(Event::SetSpellTrap { player: tp, zone, card, field: false });
                }
            }
            Action::Activate { source: _, targets } if self.forcing.is_some() => {
                self.forcing = None;
                if let Some(l) = self.chain.last_mut() {
                    l.forced = Some(targets);
                }
                self.resolve_chain(&mut ev);
            }
            Action::Activate { source: _, targets } if self.choosing.is_some() => {
                let c = self.choosing.take().expect("checked");
                self.start_pending(c, &targets, &mut ev);
            }
            Action::Activate { source, targets } => self.activate(source, &targets, &mut ev),
            // Declining an optional effect.
            Action::Pass if self.choosing.is_some() => {
                let c = self.choosing.take().expect("checked");
                self.decline(c, &mut ev);
            }
            Action::Pass if self.replaying.is_some() => {
                // Not replaying the attack: it ends (the monster attacked).
                self.replaying = None;
                self.end_battle_step();
            }
            Action::Pass if self.picking.is_some() => {
                // Stopping an "any number of" pick.
                let p = self.picking.take().expect("legal");
                if let Some(ctx) = self.suspended.as_mut().map(|s| &mut s.1).or(self.vm_suspended.as_mut().map(|s| &mut s.1)) {
                    ctx.stopped.push(p.name);
                }
                self.resolve_chain(&mut ev);
            }
            // Not using an extra summon (Ultimate Offering).
            Action::Pass if self.extra_summoner().is_some() => {
                self.extra_summon = None;
                self.resolve_chain(&mut ev);
            }
            Action::Pass => self.pass(&mut ev),
            Action::Pick { card } if self.picking.as_ref().is_some_and(|p| p.hand_limit) => {
                let p = self.picking.take().expect("checked");
                self.hand_limit_pick(p, card, &mut ev);
            }
            Action::Pick { card } => {
                let p = self.picking.take().expect("legal");
                if let Some(ctx) = self.suspended.as_mut().map(|s| &mut s.1).or(self.vm_suspended.as_mut().map(|s| &mut s.1)) {
                    match ctx.chosen.iter_mut().find(|(n, _)| *n == p.name) {
                        Some((_, v)) => v.push(card),
                        None => ctx.chosen.push((p.name.clone(), vec![card])),
                    }
                }
                self.resolve_chain(&mut ev);
            }
            Action::Attack { attacker, target } if self.attack_picker.is_some() => {
                self.attack_picker = None;
                let card = self.card_at(CardRef::monster(tp, attacker)).expect("checked by legal_actions");
                self.attack_on(attacker, card, target, &mut ev);
            }
            Action::Attack { attacker, target } if self.replaying.is_some() => {
                self.replaying = None;
                self.replayed = true;
                let card = self.card_at(CardRef::monster(tp, attacker)).expect("checked by legal_actions");
                if !self.pick_attack_target(attacker, target) {
                    self.attack_on(attacker, card, target, &mut ev);
                }
            }
            Action::Retry { again } => {
                self.gambling = None;
                if let Some((_, ctx)) = self.suspended.as_mut()
                    && let Some(g) = ctx.gamble.as_mut()
                {
                    g.again = Some(again);
                }
                self.resolve_chain(&mut ev);
            }
            Action::ChoosePlayer { opponent } => {
                if let Some((p, _)) = self.choosing_player.take()
                    && let Some((_, ctx)) = self.vm_suspended.as_mut()
                {
                    ctx.players_chosen.push(if opponent { 1 - p } else { p });
                }
                self.resolve_chain(&mut ev);
            }
            Action::ChoosePosition { defense } => {
                self.choosing_position = None;
                if let Some((_, ctx)) = self.vm_suspended.as_mut() {
                    ctx.positions.push(defense);
                }
                self.resolve_chain(&mut ev);
            }
            Action::ChooseToss { face } => {
                self.sigf_chose_face(face);
                self.resolve_chain(&mut ev);
            }
            Action::CallCoin { heads } => {
                let player = self.calling.take().expect("legal");
                if !self.tlm_lucky_called(heads)
                    && let Some(l) = self.chain.last_mut()
                {
                    l.call = Some(heads);
                }
                ev.push(Event::CoinCalled { player, heads });
                self.resolve_chain(&mut ev);
            }
            Action::Declare { value } => {
                let player = self.declaring.expect("legal");
                let label = self.declare_options().into_iter().find(|(v, _)| *v == value).map(|(_, l)| l).unwrap_or_default();
                self.declaring = None;
                let card = match self.chain.last_mut() {
                    Some(l) => {
                        l.declared.push(value);
                        l.card
                    }
                    None => 0,
                };
                ev.push(Event::Declared { player, card, label });
                self.resolve_chain(&mut ev);
            }
            Action::Attack { attacker, target } => {
                let r = CardRef::monster(tp, attacker);
                let (lp, mill) = self.attack_costs(r);
                if lp > 0 {
                    let before = self.sigb.paying_for.replace(self.card_at(r).unwrap_or_default());
                    self.pay_lp(tp, lp, &mut ev);
                    self.sigb.paying_for = before;
                }
                // Gravekeeper's Servant: the top of the Deck, as a cost.
                for _ in 0..mill {
                    let Some(card) = self.players[tp].deck.pop() else { break };
                    let from = CardRef::new(tp, Location::Deck, self.players[tp].deck.len());
                    self.put_in_grave(tp, card, false, from, &mut ev);
                    ev.push(Event::SentToGrave { player: tp, card });
                }
                // Mirror Wall halves the ATK of monsters that attack.
                let halver = self.statics().into_iter().find_map(|(owner, src, s)| {
                    (owner != tp && s == Static::HalveAttackers).then(|| (src, self.card_at(src).unwrap_or_default()))
                });
                // Insect Queen: Tributing a monster is what declaring the
                // attack costs (EFFECT_ATTACK_COST), paid at once.
                let tribute_cost = self.own_statics(r).iter().any(|s| matches!(s, Static::AttackCost { tribute: true, .. }));
                let m = self.players[tp].monsters[attacker].as_mut().expect("checked by legal_actions");
                m.attacked_this_turn = true;
                m.attacks += 1;
                if halver.is_some() && m.halved_by.is_none() {
                    m.halved_by = halver;
                }
                let card = m.card;
                self.players[tp].attacks_declared += 1;
                self.replayed = false;
                if tribute_cost && self.effect(card, Trigger::FollowUp).is_some() {
                    self.spawned.push(Todo::Effect(Pending {
                        player: tp,
                        source: r,
                        card,
                        trigger: Trigger::FollowUp,
                        trigger_card: None,
                        trigger_id: None,
                        event_count: 0,
                    }));
                }
                if self.effect(card, Trigger::AttackDeclared).is_some() {
                    self.spawned.push(Todo::Effect(Pending {
                        player: tp,
                        source: r,
                        card,
                        trigger: Trigger::AttackDeclared,
                        trigger_card: None,
                        trigger_id: None,
                        event_count: 0,
                    }));
                }
                if !self.pick_attack_target(attacker, target) {
                    self.attack_on(attacker, card, target, &mut ev);
                }
            }
        }
        if idle.is_some_and(|ph| ph == self.phase) {
            self.phase_actions += 1;
        }
        self.settle(&mut ev);
        Ok(ev)
    }

    /// Run whatever is waiting until a player has to decide.
    pub(super) fn settle(&mut self, ev: &mut Vec<Event>) {
        for _ in 0..16 {
            self.refresh_locks();
            self.flush_spawned();
            self.advance(ev);
            self.enforce_statics(ev);
            self.refresh_locks();
            // The effect that looked at a hand is done with it.
            if self.chain.is_empty() && self.picking.is_none() && self.gambling.is_none() && self.suspended.is_none() && self.vm_suspended.is_none() && self.window.is_none() {
                for p in &mut self.players {
                    p.hand_shown = false;
                }
            }
            if !self.check_state(ev) {
                break;
            }
        }
    }

    /// Cards that leave as others do (bound cards, Destiny Board, Tornado
    /// Wall without Umi) and monsters that go back to their owners once the
    /// card controlling them is gone. Whether anything happened.
    pub(super) fn check_state(&mut self, ev: &mut Vec<Event>) -> bool {
        if self.is_over() {
            return false;
        }
        let mut changed = self.ioc_check_state(ev);
        changed |= self.fet_check_state(ev);
        changed |= self.monsters_needing_cards(ev);
        // Monsters held by an equip card that is gone.
        for p in 0..2 {
            for z in 0..MONSTER_ZONES {
                let r = CardRef::monster(p, z);
                let Some(m) = self.field_card(r) else { continue };
                let Some((er, eid)) = m.held_by else { continue };
                let held = self.card_at(er) == Some(eid) && self.field_card(er).is_some_and(|f| f.equipped_to == Some(r));
                if !held {
                    let owner = m.owner.unwrap_or(p);
                    self.field_card_mut(r).expect("checked").held_by = None;
                    if owner != p {
                        if self.players[owner].free_monster_zone().is_some() {
                            self.move_control(r, owner, false, ev);
                        } else {
                            self.destroy_monster(p, z, ev);
                        }
                    }
                    changed = true;
                }
            }
        }
        for p in 0..2 {
            for z in 0..SPELL_TRAP_ZONES {
                let r = CardRef::spell_trap(p, z);
                let Some(st) = self.field_card(r) else { continue };
                // Bound to a card that left the field.
                if let Some((t, tid)) = st.target
                    && self.card_at(t) != Some(tid)
                {
                    // Destiny Board's group is sent to the GY together;
                    // other bound cards (Mask of Dispel) are destroyed.
                    let group = self.card(tid).is_some_and(|c| {
                        c.effects.iter().any(|e| e.statics.iter().any(|s| matches!(s, Static::KeepsGroup)))
                    });
                    if group {
                        self.send_spell_trap_to_grave(p, z, ev);
                    } else {
                        self.destroy_spell_trap(p, z, ev);
                    }
                    changed = true;
                    continue;
                }
                if !st.position.is_face_up() {
                    continue;
                }
                let (card, counter) = (st.card, st.counter);
                for s in self.own_statics(r) {
                    match s {
                        Static::NeedsCard { filter } if self.candidates(&filter, p, Some(r)).is_empty() => {
                            self.destroy_spell_trap(p, z, ev);
                            changed = true;
                        }
                        Static::KeepsGroup => {
                            let bound = (0..SPELL_TRAP_ZONES)
                                .filter(|&i| {
                                    self.players[p].spell_traps[i].as_ref().is_some_and(|f| f.target == Some((r, card)))
                                })
                                .count() as u32;
                            if bound < counter {
                                for i in 0..SPELL_TRAP_ZONES {
                                    if self.players[p].spell_traps[i].as_ref().is_some_and(|f| f.target == Some((r, card))) {
                                        self.send_spell_trap_to_grave(p, i, ev);
                                    }
                                }
                                self.send_spell_trap_to_grave(p, z, ev);
                                changed = true;
                            }
                        }
                        _ => {}
                    }
                    if self.card_at(r) != Some(card) {
                        break;
                    }
                }
            }
        }
        // Equip limits (EFFECT_EQUIP_LIMIT of aux.AddEquipProcedure): an
        // Equip Spell whose monster no longer has the Type, Attribute or name
        // its target filter asks for (DNA Surgery) is destroyed.
        for p in 0..2 {
            for z in 0..SPELL_TRAP_ZONES {
                let r = CardRef::spell_trap(p, z);
                let Some(st) = self.field_card(r).filter(|st| st.position.is_face_up()) else { continue };
                let Some(t) = st.equipped_to.filter(|&t| self.field_card(t).is_some_and(|m| m.position.is_face_up())) else {
                    continue;
                };
                let Some(c) = self.card(st.card).filter(|c| !c.is_monster()) else { continue };
                // An equip that changes the Type or Attribute itself keeps
                // the monster it is on (Dragonic Attack's eqlimit).
                let changes = c.effects.iter().flat_map(|e| e.operation.iter()).any(|o| {
                    matches!(o, Operation::Equip { race, announced_attribute, .. } if race.is_some() || *announced_attribute)
                });
                if changes {
                    continue;
                }
                let Some(f) = c.effects.iter().find(|e| e.is_equip()).and_then(|e| e.choose.first()).map(|ch| &ch.filter) else {
                    continue;
                };
                let limit = CardFilter {
                    race: f.race.clone(),
                    race_not: f.race_not.clone(),
                    attribute: f.attribute.clone(),
                    ids: f.ids.clone(),
                    ..CardFilter::default()
                };
                if !self.matches(&limit, p, t, None) {
                    self.destroy_spell_trap(p, z, ev);
                    changed = true;
                }
            }
        }
        // Thunder Nyan Nyan, Heart of the Clear Water: destroyed while a
        // card matches; Gradius' Option: when its Gradius is gone.
        if !self.any_own_static(|s| matches!(s, Static::DestroyedIf { .. } | Static::CopyTargetStats)) {
            return changed;
        }
        for p in 0..2 {
            let zones: Vec<CardRef> = (0..MONSTER_ZONES)
                .map(|z| CardRef::monster(p, z))
                .chain((0..SPELL_TRAP_ZONES).map(|z| CardRef::spell_trap(p, z)))
                .collect();
            for r in zones {
                let Some(f) = self.field_card(r).filter(|f| f.position.is_face_up()) else { continue };
                let target = f.target;
                let doomed = self.own_statics(r).into_iter().any(|s| match s {
                    Static::DestroyedIf { needs, unless } => self.candidates(&needs, p, Some(r)).is_empty() == unless,
                    Static::CopyTargetStats => target.is_none_or(|(t, id)| {
                        self.card_at(t) != Some(id) || !self.field_card(t).is_some_and(|m| m.position.is_face_up())
                    }),
                    _ => false,
                });
                if doomed {
                    self.destroy(r, ev);
                    changed = true;
                }
            }
        }
        changed
    }

    /// Where `p`'s face-up Second Coin Toss is, if it can redo a toss this
    /// turn.
    pub(super) fn redo_coin(&self, p: PlayerId) -> Option<CardRef> {
        self.statics().into_iter().find_map(|(owner, src, s)| {
            (s == Static::RedoCoin && owner == p && self.field_card(src).is_some_and(|f| f.used_turn != Some(self.turn)))
                .then_some(src)
        })
    }

    /// The monster at `a` battles the one at `t` at once: the weaker is
    /// destroyed by battle, and no one takes damage (Last Turn).
    /// `a` battles `t` at once, as in damage calculation (the `battle`
    /// operation); with `damage`, the loser's controller takes battle
    /// damage, as an attack would deal it.
    pub(super) fn battle_now(&mut self, a: CardRef, t: CardRef, damage: bool, ev: &mut Vec<Event>) {
        let Some(tm) = self.field_card(t) else { return };
        if self.card_at(a).is_none() {
            return;
        }
        if !tm.position.is_face_up() {
            let tm = self.field_card_mut(t).expect("checked");
            tm.position = Position::FaceUpDefense;
            tm.flipped = true;
            let card = tm.card;
            ev.push(Event::Flip { player: t.player, zone: t.idx, card });
        }
        let attack = self.field_card(t).is_some_and(|m| m.position.is_attack());
        let (atk, other) = (self.atk(a), if attack { self.atk(t) } else { self.def(t) });
        let (kill_a, kill_t) = match atk.cmp(&other) {
            Ordering::Greater => (false, true),
            Ordering::Less => (attack, false),
            Ordering::Equal => (attack, attack),
        };
        if damage {
            let (a_card, t_card) = (self.card_at(a).unwrap_or_default(), self.card_at(t).unwrap_or_default());
            match atk.cmp(&other) {
                Ordering::Greater if attack => self.battle_damage(a, a_card, t.player, atk - other, ev),
                Ordering::Less => self.battle_damage(t, t_card, a.player, other - atk, ev),
                _ => {}
            }
        }
        self.by_battle = true;
        if kill_t && !self.battle_safe(t) {
            self.destroy_monster(t.player, t.idx, ev);
        }
        if kill_a && !self.battle_safe(a) {
            self.destroy_monster(a.player, a.idx, ev);
        }
        self.by_battle = false;
    }

    /// Whether monsters can't be Set now (Light of Intervention).
    pub(super) fn no_set(&self) -> bool {
        self.statics().into_iter().any(|(_, _, s)| s == Static::NoSet)
    }

    /// Recompute the Main Monster Zones that can't be used (Ground
    /// Collapse's declared zones, zones of monsters banished for a while).
    pub(super) fn refresh_locks(&mut self) {
        let mut locked: [Vec<usize>; 2] = [Vec::new(), Vec::new()];
        for (_, src, s) in self.statics() {
            if s == Static::LockZones
                && let Some(f) = self.field_card(src)
            {
                for &v in &f.declared {
                    let (q, z) = (v as usize / MONSTER_ZONES, v as usize % MONSTER_ZONES);
                    if q < 2 {
                        locked[q].push(z);
                    }
                }
            }
        }
        for r in &self.returns {
            if let Some((q, z, _)) = r.zone {
                locked[q].push(z);
            }
        }
        // Narrow Gate: the first and last zones of both players.
        let narrow = self.any_static(|_, _, s| *s == Static::NarrowGate);
        for (q, l) in locked.iter_mut().enumerate() {
            if narrow {
                l.extend([0, MONSTER_ZONES - 1]);
            }
            self.players[q].locked_st_zones = if narrow { vec![0, SPELL_TRAP_ZONES - 1] } else { Vec::new() };
        }
        let [a, b] = locked;
        self.players[0].locked_zones = a;
        self.players[1].locked_zones = b;
    }

    /// Note that `kind` happened to `player`, for `when`/`whenever` effects.
    /// The turn player's monster in zone `attacker` attacks `target` (its
    /// declaration, or a replay): the opponent may answer, then the damage
    /// step starts.
    pub(super) fn attack_on(&mut self, attacker: usize, card: CardId, target: AttackTarget, ev: &mut Vec<Event>) {
        let tp = self.turn_player;
        let r = CardRef::monster(tp, attacker);
        // Absolute End: every attack is a direct attack.
        let target = if self.sod_attacks_direct(tp) { AttackTarget::Direct } else { target };
        ev.push(Event::Attack { player: tp, attacker, target });
        let defender = match target {
            AttackTarget::Monster(z) => self.players[opponent(tp)].monsters[z].as_ref().map(|m| m.card),
            AttackTarget::Direct => None,
        };
        self.attack = Some((r, target));
        self.attack_field = self.opponent_monsters();
        self.note_attack(r, card, defender);
        if let Some(d) = defender
            && let Some(m) = self.field_card_mut(r)
        {
            m.attacked_cards.push(d);
        }
        // Kiseitai: attacked while face-down.
        if let AttackTarget::Monster(z) = target {
            let d = CardRef::monster(opponent(tp), z);
            if let Some(f) = self.field_card(d).filter(|f| f.position == Position::FaceDownDefense) {
                let d_card = f.card;
                self.spawn_trigger(d, d_card, Trigger::AttackedFaceDown, Some(r));
            }
            // A face-up monster chosen as the target (Dreamsprite).
            if let Some(m) = self.field_card(d).filter(|m| m.position.is_face_up()) {
                let d_card = m.card;
                self.spawn_trigger(d, d_card, Trigger::Targeted, Some(r));
            }
        }
        // The defending player's face-up Spells/Traps (Fairy Box).
        for z in 0..SPELL_TRAP_ZONES {
            let st = CardRef::spell_trap(opponent(tp), z);
            if let Some(f) = self.field_card(st).filter(|f| f.position.is_face_up()) {
                let st_card = f.card;
                self.spawn_trigger(st, st_card, Trigger::AttackAnnounced, Some(r));
            }
        }
        // And their sigils (Cyclone Crown).
        for (s, s_card) in self.sigil_cards(opponent(tp)) {
            self.spawn_trigger(s, s_card, Trigger::AttackAnnounced, Some(r));
        }
        self.spawned.push(Todo::Window { responder: opponent(tp), cause: WindowCause::Attack { attacker: r, target } });
        self.spawned.push(Todo::DamageStart { attacker, card, target, defender });
    }
}
