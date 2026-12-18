//! Operations that branch, roll dice, toss coins, wait for later, pick cards or negate.

use super::*;

impl Duel {
    #[allow(clippy::too_many_arguments)]
    pub(super) fn flow_op(&mut self, op: &Operation, ops: &[Operation], i: usize, ctx: &mut Ctx, me: PlayerId, picked: Vec<CardRef>, mut done: usize, ev: &mut Vec<Event>) -> OpFlow {
        match op {
            Operation::Coin { times, by, call, need, then, otherwise } => {
                // Who tosses: the user, or their opponent.
                let me = if *by == Controller::Opponent { opponent(me) } else { me };
                // Duel.TossCoin: every result in one message.
                let n = if *call { 1 } else { (*times).clamp(1, MAX_COIN_COUNT) };
                // Let's Go Gambling may ask first: the operation runs
                // again once answered.
                let (call, called, need) = (*call, ctx.call, *need);
                let wins = move |results: &[bool]| {
                    let heads = results.iter().filter(|&&h| h).count() as u32;
                    match (call, called) {
                        (true, Some(c)) => results[0] == c,
                        // Never called (a follow-up): heads counts as right.
                        (true, None) => results[0],
                        (false, _) => heads >= need,
                    }
                };
                let Some(results) = self.toss_coins(me, n, Some(&wins), ctx, ev) else { return OpFlow::Skip };
                let mut won = wins(&results);
                // Second Coin Toss: once per turn, toss again.
                if !won && let Some(src) = self.redo_coin(me) {
                    let turn = self.turn;
                    if let Some(f) = self.field_card_mut(src) {
                        f.used_turn = Some(turn);
                    }
                    let results = self.tlm_toss(me, n, ctx.link, true, ev);
                    won = wins(&results);
                    ev.push(Event::CoinToss { player: me, results });
                }
                let branch = if won { then } else { otherwise };
                self.run_ops(branch, ctx, ev);
                return OpFlow::Skip;
            }
            Operation::IfDone { then, otherwise } => {
                self.run_ops(if ctx.done > 0 { then } else { otherwise }, ctx, ev);
                return OpFlow::Skip;
            }
            Operation::If { cond, then, otherwise } => {
                let this = ctx.zone_ref.or(ctx.this);
                let holds = cond.iter().all(|c| match c {
                    Condition::LastIs { filter } => ctx.last_ids.iter().any(|&(_, id)| self.card_matches(filter, id)),
                    c => self.condition_holds(c, me, this, ctx.trigger_card, &ctx.declared),
                });
                self.run_ops(if holds { then } else { otherwise }, ctx, ev);
                return OpFlow::Skip;
            }
            Operation::Negate => {
                done = 0;
                let unstoppable =
                    |d: &Self, i: usize| d.chain.get(i).and_then(|l| d.link_effect(l)).is_some_and(|e| e.no_negate);
                match ctx.answers {
                    Some(i) if i < self.chain.len() && unstoppable(self, i) => {}
                    Some(i) if i < self.chain.len() => {
                        self.chain[i].negated = true;
                        let l = self.chain[i].clone();
                        ev.push(Event::Negated { player: l.player, card: l.card, by: Some(ctx.card) });
                        if is_field(l.source.loc) && self.card_at(l.source) == Some(l.card) {
                            self.destroy(l.source, ev);
                        }
                        // Van'Dalgyon the Dark Dragon Lord.
                        self.tlm_counter_negated(me, ctx.card, &l);
                        done = 1;
                    }
                    Some(_) => {}
                    None => {
                        if let Some(t) = ctx.trigger_card
                            && let Some(card) = self.card_at(t)
                        {
                            // A negated summon never happened: the monster
                            // wasn't properly summoned.
                            if ctx.negating_summon
                                && let Some(m) = self.field_card_mut(t)
                            {
                                m.proper = false;
                            }
                            ev.push(Event::Negated { player: t.player, card, by: Some(ctx.card) });
                            self.destroy(t, ev);
                            done = 1;
                        }
                    }
                }
            }
            Operation::Watch { cond, then } => {
                let source = self.locate_this(ctx);
                self.watches.push(Watch {
                    player: me,
                    card: ctx.card,
                    source,
                    turn: self.turn,
                    cond: cond.clone(),
                    then: then.clone(),
                });
            }
            Operation::FollowUp { player } => {
                for p in players_for(*player, me) {
                    let source = ctx.this.unwrap_or(CardRef::hand(me, 0));
                    self.spawned.push(Todo::Effect(Pending {
                        player: p,
                        source,
                        card: ctx.card,
                        trigger: Trigger::FollowUp,
                        trigger_card: None,
                        trigger_id: None,
                        event_count: 0,
                    }));
                }
            }
            Operation::Chance { one_in, then, otherwise } => {
                let hit = self.rng.gen_range(0..(*one_in).max(1)) == 0;
                self.run_ops(if hit { then } else { otherwise }, ctx, ev);
                return OpFlow::Skip;
            }
            Operation::RaiseEvent { event } => {
                let trigger = Trigger::Raised { event: *event };
                let p = &self.players[me];
                let cards: Vec<(CardRef, CardId)> = p
                    .hand
                    .iter()
                    .enumerate()
                    .map(|(i, &c)| (CardRef::hand(me, i), c))
                    .chain(p.deck.iter().enumerate().map(|(i, &c)| (CardRef::new(me, Location::Deck, i), c)))
                    .collect();
                let by = self.locate_this(ctx);
                for (r, c) in cards {
                    if self.effect(c, trigger).is_some() {
                        self.spawn_trigger(r, c, trigger, by);
                    }
                }
            }
            Operation::Later { at, then } => {
                let mut chosen: Vec<(String, Vec<(CardRef, CardId)>)> = ctx
                    .chosen
                    .iter()
                    .map(|(n, v)| (n.clone(), v.iter().filter_map(|&r| Some((r, self.card_at(r)?))).collect()))
                    .collect();
                // What this effect summoned (Return from the Different
                // Dimension) and the card that set it off (Sword of
                // Dragon's Soul), for `chosen` `summoned` / `trigger`.
                let summoned = ctx.summoned.iter().filter_map(|&r| Some((r, self.card_at(r)?))).collect::<Vec<_>>();
                if !summoned.is_empty() {
                    chosen.push(("summoned".into(), summoned));
                }
                if let Some(t) = ctx.trigger_card.and_then(|r| Some((r, self.card_at(r)?))) {
                    chosen.push(("trigger".into(), vec![t]));
                }
                let this = self.locate_this(ctx).or_else(|| self.ioc_banished_this(ctx));
                self.later.push(LaterOp {
                    at: *at,
                    turn: self.turn,
                    player: me,
                    card: ctx.card,
                    this,
                    chosen,
                    ops: then.clone(),
                    last: ctx.last_ids.clone(),
                });
            }
            Operation::Bind => {
                done = 0;
                let first = ctx.chosen.iter().flat_map(|(_, v)| v.iter().copied()).next();
                // A monster binds itself (Gradius' Option, just summoned).
                let holder = ctx.zone_ref.or_else(|| ctx.summoned.first().copied());
                if let (Some(t), Some(zr)) = (first, holder)
                    && let Some(tid) = self.card_at(t).filter(|_| is_field(t.loc))
                    && let Some(st) = self.field_card_mut(zr)
                {
                    st.target = Some((t, tid));
                    ctx.stays = true;
                    done = 1;
                }
            }
            Operation::DieDestroyLevel => {
                let Some(dice) = self.roll_dice_for(me, 1, true, ctx, ev) else { return OpFlow::Skip };
                let roll = dice[0];
                let mut hit = Vec::new();
                for p in 0..2 {
                    for z in 0..MONSTER_ZONES {
                        let r = CardRef::monster(p, z);
                        let Some(level) = self.card_at(r).and_then(|id| self.card(id)).map(|c| c.level) else {
                            continue;
                        };
                        if level == roll || (roll == 6 && level >= 6) {
                            hit.push(r);
                        }
                    }
                }
                done = hit.len();
                for r in hit {
                    self.destroy(r, ev);
                }
            }
            // Bait Doll (edopro c7165085): a Set Trap whose activation is
            // a free-chain one that could be activated now is activated
            // and resolved at once (its controller chose its targets);
            // any other Trap is destroyed; anything else stays Set.
            Operation::ForceActivate { .. } => {
                done = 0;
                for r in picked.into_iter().filter(|r| r.loc == Location::SpellTrap) {
                    let Some(st) = self.field_card(r).filter(|f| !f.position.is_face_up()) else { continue };
                    let card = st.card;
                    ev.push(Event::Revealed { player: r.player, card });
                    if !self.card(card).is_some_and(|c| c.kind == CardKind::Trap) {
                        continue;
                    }
                    done += 1;
                    let eff = self.forced_effect(r);
                    self.field_card_mut(r).expect("checked").position = Position::FaceUpAttack;
                    let Some(eff) = eff else {
                        self.destroy(r, ev);
                        continue;
                    };
                    let targets = if eff.choose.is_empty() { Vec::new() } else { ctx.forced.clone().unwrap_or_default() };
                    ev.push(Event::Activate { player: r.player, card, targets: targets.clone(), link: 0 });
                    let chosen = eff.split(&targets).into_iter().map(|(n, v)| (n.to_string(), v.to_vec())).collect();
                    let mut c2 = Ctx { zone_ref: Some(r), chosen, ..Ctx::new(r.player, card, Some(r)) };
                    c2.paying = true;
                    self.run_ops(&eff.cost, &mut c2, ev);
                    c2.paying = false;
                    self.run_ops(&eff.operation, &mut c2, ev);
                    let continuous = self.card(card).is_some_and(|c| c.subtypes.contains(&Subtype::Continuous));
                    if !(c2.stays || eff.is_lasting() || continuous) && self.card_at(r) == Some(card) {
                        self.send_spell_trap_to_grave(r.player, r.idx, ev);
                    }
                }
            }
            Operation::NegateUntilEnd { filter } => self.negations.push((filter.clone(), self.turn)),
            Operation::Pick { name, by, filter, count, good, prompt, up_to, among, all_if_fit, at_least } => {
                let have: Vec<CardRef> = ctx.chosen.iter().filter(|(n, _)| n == name).flat_map(|(_, v)| v.iter().copied()).collect();
                let mut options: Vec<CardRef> =
                    self.candidates(filter, me, ctx.this).into_iter().filter(|r| !have.contains(r)).collect();
                if filter.rolled_level {
                    options.retain(|&r| ctx.dice.contains(&self.level_of(r)));
                }
                // Roulette Spider: another monster than the attacker.
                if filter.exclude_trigger {
                    options.retain(|&r| Some(r) != ctx.trigger_card);
                }
                // Level Up!: a monster the sent "LV" monster lists.
                // Machine Duplication: the target's name.
                if filter.same_name_as_target {
                    let Some(&id) = ctx.target_ids.first() else { return OpFlow::Skip };
                    options.retain(|&r| self.card_at(r) == Some(id));
                }
                // Beast Soul Swap: the Level the target had.
                if filter.same_level_as_target {
                    let Some(level) = ctx.target_ids.first().and_then(|&id| self.card(id)).map(|c| c.level) else {
                        return OpFlow::Skip;
                    };
                    options.retain(|&r| self.card_at(r).and_then(|id| self.card(id)).is_some_and(|c| c.level == level));
                }
                // Toon Mask: Level at most the target's now.
                if filter.level_max_target {
                    let Some(level) = ctx.chosen.iter().find(|(n, _)| n != "cost").and_then(|(_, v)| v.first()).map(|&t| self.level_of(t)) else {
                        return OpFlow::Skip;
                    };
                    options.retain(|&r| self.level_of(r) <= level);
                }
                if filter.listed_by_chosen {
                    let listed = self.levels_up_to(&ctx.target_ids);
                    options.retain(|&r| self.card_at(r).is_some_and(|id| listed.contains(&id)));
                }
                // Dragon Blood Fusion: a Fusion Monster listing the target.
                if filter.lists_target_as_material {
                    let Some(&id) = ctx.target_ids.first() else { return OpFlow::Skip };
                    options.retain(|&r| self.card_at(r).is_some_and(|f| self.lists_material(f, id)));
                }
                // Field of Attraction, Substitution Jutsu: another name.
                self.arc_pick(filter, ctx, &mut options);
                // Legacy of the Sword: what the trigger card can equip.
                self.sigf_pick(filter, ctx, &mut options);
                // Gadget Gadget: names not picked yet.
                if filter.other_name_than_picked {
                    let names: Vec<CardId> = have.iter().filter_map(|&r| self.card_at(r)).collect();
                    options.retain(|&r| self.card_at(r).is_some_and(|id| !names.contains(&id)));
                }
                // Hammer Shot: the highest ATK (a tie is the picker's).
                if filter.highest_atk {
                    options.retain(|&r| self.field_card(r).is_some_and(|m| m.position.is_face_up()));
                    let best = options.iter().map(|&r| self.atk(r)).max();
                    options.retain(|&r| Some(self.atk(r)) == best);
                }
                // Amazoness Village: Level at most the destroyed monster's.
                if filter.level_max_trigger {
                    let Some(level) = ctx.trigger_card.and_then(|t| self.card_at(t)).and_then(|id| self.card(id)).map(|c| c.level)
                    else {
                        return OpFlow::Skip;
                    };
                    options.retain(|&r| self.card_at(r).and_then(|id| self.card(id)).is_some_and(|c| c.level <= level));
                }
                if let Some(among) = among {
                    let pool: Vec<CardRef> =
                        ctx.chosen.iter().filter(|(n, _)| n == among).flat_map(|(_, v)| v.iter().copied()).collect();
                    options.retain(|r| pool.contains(r));
                }
                let want = self.amount(count, ctx).max(0) as usize;
                // Everything fits: nothing to ask (ygopro selects only
                // when there are more).
                if *all_if_fit && have.len() + options.len() <= want {
                    let all: Vec<CardRef> = have.iter().copied().chain(options).collect();
                    done = all.len();
                    ctx.chosen.retain(|(n, _)| n != name);
                    ctx.chosen.push((name.clone(), all));
                    ctx.done = done;
                    return OpFlow::Skip;
                }
                if have.len() < want && !options.is_empty() && !ctx.stopped.contains(name) {
                    let left = want - have.len();
                    let min = if *up_to { at_least.saturating_sub(have.len()) } else { left };
                    self.picking = Some(Picking {
                        min: min.min(options.len()),
                        max: left.min(options.len()),
                        player: players_for(*by, me)[0],
                        card: ctx.card,
                        name: name.clone(),
                        prompt: prompt.clone(),
                        good: *good,
                        options,
                        up_to: *up_to && have.len() >= *at_least,
                        hand_limit: false,
                        picked: Vec::new(),
                    });
                    self.suspended = Some((ops[i..].to_vec(), ctx.clone()));
                    return OpFlow::Stop;
                }
                if have.is_empty() {
                    ctx.chosen.push((name.clone(), Vec::new()));
                }
                done = have.len();
            }
            Operation::RollDie { cases } => {
                let Some(dice) = self.roll_dice_for(me, 1, true, ctx, ev) else { return OpFlow::Skip };
                let roll = dice[0];
                if let Some(case) = cases.iter().find(|c| c.on.contains(&roll)) {
                    self.run_ops(&case.then, ctx, ev);
                }
                return OpFlow::Skip;
            }
            Operation::RollDice { count } => {
                let Some(dice) = self.roll_dice_for(me, *count as usize, false, ctx, ev) else { return OpFlow::Skip };
                ctx.dice.extend(dice);
                done = *count as usize;
            }
            Operation::ReturnAtEnd { .. } => {
                    let turn = self.turn;
                for r in picked {
                    if let Some(m) = self.field_card_mut(r).filter(|_| r.loc == Location::Monster) {
                        m.return_turn = Some(turn);
                    }
                }
            }
            Operation::UseSpell { .. } => {
                let Some(&from) = picked.first().filter(|r| r.loc == Location::Grave) else { return OpFlow::Skip };
                let Some(spell) = self.card_at(from).and_then(|id| self.card(id)).cloned() else { return OpFlow::Skip };
                let field = spell.subtypes.contains(&Subtype::Field);
                if !field && self.players[me].free_spell_trap_zone().is_none() {
                    return OpFlow::Skip;
                }
                let Some((card, _, owner)) = self.take(from, ev) else { return OpFlow::Skip };
                let mut fc = FieldCard::new(card, Position::FaceUpAttack, self.turn);
                fc.owner = (owner != me).then_some(owner);
                let zr = if field {
                    if let Some(old) = self.players[me].field_zone.take() {
                        self.put_in_grave(old.owner.unwrap_or(me), old.card, false, CardRef::field_zone(me), ev);
                        ev.push(Event::SentToGrave { player: me, card: old.card });
                    }
                    self.players[me].field_zone = Some(fc);
                    ev.push(Event::FieldActivated { player: me, card });
                    CardRef::field_zone(me)
                } else {
                    let z = self.players[me].free_spell_trap_zone().expect("checked");
                    self.players[me].spell_traps[z] = Some(fc);
                    CardRef::spell_trap(me, z)
                };
                ev.push(Event::Activate { player: me, card, targets: Vec::new(), link: 0 });
                done = 1;
                // Its activation's effect, its choices made as it
                // resolves; then it goes to the GY unless it stays.
                let eff = spell.effects.iter().find(|e| e.trigger == Trigger::Activate || e.trigger == Trigger::Quick).cloned();
                let usable = eff.as_ref().is_some_and(|e| {
                    e.declare.is_empty()
                        && !e.operation.iter().any(|o| matches!(o, Operation::FusionSummon { .. } | Operation::RitualSummon))
                });
                let mut sub: Vec<Operation> = Vec::new();
                if let Some(e) = eff.filter(|_| usable) {
                    for ch in &e.choose {
                        sub.push(Operation::Pick {
                            name: ch.name.clone(),
                            by: Controller::You,
                            filter: ch.filter.clone(),
                            count: Amount::Fixed(ch.min.max(1) as i32),
                            good: true,
                            prompt: ch.prompt.clone(),
                            up_to: false,
                            among: None,
                            all_if_fit: false,
                            at_least: 0,
                        });
                    }
                    sub.extend(e.operation.iter().cloned());
                }
                let stays = spell.subtypes.iter().any(|t| matches!(t, Subtype::Continuous | Subtype::Field | Subtype::Equip));
                if !stays {
                    sub.push(Operation::SendToGrave { what: Selector::This });
                }
                let mut inner = Ctx { zone_ref: Some(zr), ..Ctx::new(me, card, Some(zr)) };
                self.run_ops_inner(&sub, &mut inner, ev);
                if self.link_waiting() {
                    // A pick: the rest resumes with the spell's own ctx.
                    if let Some((rest, _)) = self.suspended.as_mut() {
                        rest.extend_from_slice(&ops[i + 1..]);
                    }
                    return OpFlow::Stop;
                }
            }
            Operation::DiceDuel => {
                let op = opponent(me);
                // Divine Gambler: each holder's own die is chosen (the user
                // asked first, then the opponent).
                let mine = match self.sigf_choose_face(me, true, 6, ctx) {
                    None => return OpFlow::Skip,
                    Some(v) => v,
                };
                let theirs = match self.sigf_choose_face(op, true, 6, ctx) {
                    None => {
                        if let Some(v) = mine {
                            ctx.faces.push((me, true, v));
                        }
                        return OpFlow::Skip;
                    }
                    Some(v) => v,
                };
                let (a, b) = loop {
                    // Each player's own luck; no retry (the duel rolls
                    // until the dice differ).
                    let a: u8 = mine.unwrap_or_else(|| self.roll_d6(me));
                    ev.push(Event::DiceRolled { player: me, result: a });
                    let b: u8 = theirs.unwrap_or_else(|| self.roll_d6(op));
                    ev.push(Event::DiceRolled { player: op, result: b });
                    if a != b {
                        break (a, b);
                    }
                    // Both chosen alike: the user's rolls again.
                    if mine.is_some() && theirs.is_some() {
                        let a = loop {
                            let a = self.roll_d6(me);
                            if a != b {
                                break a;
                            }
                        };
                        ev.push(Event::DiceRolled { player: me, result: a });
                        break (a, b);
                    }
                };
                let (loser, roll) = if a < b { (me, b) } else { (op, a) };
                let n = if roll == 6 { 6000 } else { 500 * roll as i32 };
                self.change_lp(loser, -n, ev);
            }
            Operation::Call { decision, name, then, otherwise, .. } => {
                let Some(&r) = picked.first() else {
                    ctx.done = 0;
                    return OpFlow::Skip;
                };
                let Some(card) = self.card_at(r) else { return OpFlow::Skip };
                ev.push(Event::Revealed { player: r.player, card });
                let called = ctx.declared.get(*decision).copied();
                let kind = self.card(card).map(|c| match c.kind {
                    CardKind::Monster => 0,
                    CardKind::Spell => 1,
                    CardKind::Trap => 2,
                });
                let right = if *name { called == Some(card) } else { called.is_some() && called == kind };
                ctx.chosen.retain(|(n, _)| n != "called");
                ctx.chosen.push(("called".to_string(), vec![r]));
                self.run_ops(if right { then } else { otherwise }, ctx, ev);
                return OpFlow::Skip;
            }
            Operation::DieDestroyZone => {
                // Divine Gambler: the zone of an opponent's monster, if any.
                let best = (0..5u8).find(|&z| self.card_at(CardRef::monster(opponent(me), z as usize)).is_some()).map_or(1, |z| z + 1);
                let chosen = match self.sigf_choose_face(me, true, best, ctx) {
                    None => return OpFlow::Skip,
                    Some(v) => v.filter(|&n| n != 6),
                };
                // Rolled until it isn't 6: weighted, but never retried.
                let roll = loop {
                    let roll: u8 = chosen.unwrap_or_else(|| self.roll_d6(me));
                    ev.push(Event::DiceRolled { player: me, result: roll });
                    if roll != 6 {
                        break roll;
                    }
                };
                let r = CardRef::monster(opponent(me), roll as usize - 1);
                done = 0;
                if self.card_at(r).is_some() {
                    self.destroy(r, ev);
                    done = 1;
                }
            }
            _ => unreachable!("not a flow operation"),
        }
        OpFlow::Next(done)
    }
}
