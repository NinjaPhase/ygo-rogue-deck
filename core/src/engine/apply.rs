//! Applying the prompted player's action, and running the duel on until
//! someone must decide again.

use super::*;
use crate::script::op::rule;

impl Duel {
    /// Apply one of [`Duel::legal_actions`]: the events it caused.
    pub fn apply(&mut self, action: Action) -> Result<Vec<Event>, DuelError> {
        let _s = crate::prof::span("duel.apply");
        if self.is_over() {
            return Err(DuelError::DuelOver);
        }
        let legal = self.legal_actions();
        if !legal.contains(&action) && !legal.contains(&crate::action::with_sorted_tributes(&action)) {
            return Err(DuelError::IllegalAction(action));
        }
        self.steps.push(Step::Act(action.clone()));
        let mut ev = Vec::new();
        if self.lasting.unmarked.asked.is_some() {
            self.apply_action(action, &mut ev);
        } else {
            self.act(action, &mut ev);
        }
        self.settle(&mut ev);
        Ok(ev)
    }

    /// The Normal Summon `summon` goes on, its position chosen.
    fn apply_positioned(&mut self, summon: Action, ev: &mut Vec<Event>) {
        // Set still, so it isn't asked again; the prompt below it is what it
        // was as the Summon was picked.
        let kept = self.lasting.sigils.positioned.take();
        self.lasting.sigils.position_chosen = true;
        debug_assert!(kept.is_some());
        self.apply_action(summon, ev);
    }

    pub(super) fn apply_action(&mut self, action: Action, ev: &mut Vec<Event>) {
        let tp = self.turn_player;
        // Anime Rule #1: the position first, then the Summon goes on.
        if self.asks_summon_position(&action, self.prompt().player) {
            return;
        }
        if let Action::ChoosePosition { defense } = action
            && let Some(summon) = self.lasting.sigils.positioned.clone()
        {
            self.choosing_position = None;
            self.lasting.sigils.in_defense = defense;
            self.apply_positioned(summon, ev);
            self.lasting.sigils.in_defense = false;
            return;
        }
        // Something done in this phase (Cold Wave needs its start).
        if self.prompt().kind == PromptKind::Idle && !matches!(action, Action::NextPhase | Action::ToEndPhase | Action::EndTurn) {
            self.phase_acted = true;
        }
        // Chain Energy: LP for a card played from the hand.
        let cost = self.hand_cost();
        if cost > 0 {
            let p = self.prompt().player;
            if self.costs_hand_lp(p, &action) {
                self.pay_lp_cost(p, cost, None, ev);
            }
        }
        match action {
            // Last Turn's Battle Phase ends: back to the phase it
            // interrupted.
            Action::NextPhase if self.in_last_turn_battle() => self.last_turn_battle_end(ev),
            // Weather Report: the Battle Phase again.
            Action::NextPhase if self.phase == Phase::Battle && self.second_battle == Some((tp, self.turn)) => {
                self.second_battle = None;
                for m in self.players[tp].monsters.iter_mut().flatten() {
                    m.attacked_this_turn = false;
                    m.attacks_this_turn = 0;
                }
                self.enter_phase(Phase::Battle, ev);
            }
            Action::NextPhase => {
                let next = match self.phase {
                    // No Battle Phase on the first turn, or under Soul
                    // Exchange's oath.
                    Phase::Main1 if self.turn == 1 || self.battle_phase_banned(tp) => Phase::End,
                    p => p.next().expect("NextPhase is illegal in the End Phase"),
                };
                if self.phase == Phase::Battle {
                    ev.push(Event::BattlePhaseEnded { player: tp });
                }
                self.enter_phase(next, ev);
            }
            Action::ToEndPhase => self.enter_phase(Phase::End, ev),
            Action::EndTurn => {
                if !self.start_hand_limit_discard(tp) {
                    self.end_turn(tp, ev);
                }
            }
            // A summon an effect allows (Ultimate Offering): by the player it
            // asked, whoever's turn it is, not using up the turn's Normal Summon.
            Action::NormalSummon { hand_idx, ref tributes } | Action::SetMonster { hand_idx, ref tributes } => {
                let set = matches!(action, Action::SetMonster { .. });
                let untributed = std::mem::take(&mut self.choosing_untributed);
                match self.choosing_summon.take() {
                    // Mausoleum of the Emperor: the turn's Normal Summon/Set.
                    Some((p, _)) if untributed > 0 => self.normal_summon(p, hand_idx, &[], set, true, ev),
                    Some((p, _)) => self.normal_summon(p, hand_idx, tributes, set, false, ev),
                    // Legion the Fiend Jester: a Tribute Summon it allows
                    // is that one, keeping the Normal Summon (rule
                    // `extra-tribute-summon`).
                    None if !set && self.extra_summon_fits(tp, hand_idx, tributes) => {
                        let turn = self.turn;
                        self.lasting.extra_summoned.push((tp, turn));
                        self.normal_summon(tp, hand_idx, tributes, set, false, ev)
                    }
                    None => self.normal_summon(tp, hand_idx, tributes, set, true, ev),
                }
            }
            Action::FlipSummon { zone } => {
                let turn = self.turn;
                self.moves_at_once(tp, zone);
                let m = self.players[tp].monsters[zone].as_mut().expect("legal");
                m.position = Position::FaceUpAttack;
                m.position_changed_this_turn = true;
                m.summoned_turn = Some(turn);
                m.summoned_normally = Some(turn);
                m.flip_summoned = Some(turn);
                let card = m.card;
                self.players[tp].summoned_this_turn = true;
                ev.push(Event::FlipSummon { player: tp, card, zone });
                self.spawned.push(Todo::WouldSummon { r: CardRef::monster(tp, zone), card, kind: SummonKind::Flip });
            }
            Action::ChangePosition { zone } => {
                self.moves_at_once(tp, zone);
                let m = self.players[tp].monsters[zone].as_mut().expect("legal");
                let from = m.position;
                m.position = if m.position.is_attack() { Position::FaceUpDefense } else { Position::FaceUpAttack };
                m.position_changed_this_turn = true;
                let to = m.position;
                ev.push(Event::PositionChanged { player: tp, zone, position: to });
                self.position_triggers(CardRef::monster(tp, zone), from, to);
            }
            Action::SetSpellTrap { hand_idx } => {
                self.set_spell_trap(tp, hand_idx, ev);
            }
            Action::Activate { source: _, targets } if self.choosing.is_some() && self.copying => {
                let c = self.choosing.take().expect("checked");
                self.copying = false;
                self.resolve_copied(c, &targets, ev);
            }
            Action::Pass if self.choosing.is_some() && self.copying => {
                self.choosing = None;
                self.copying = false;
                self.serial_copy = false;
                self.chain_goes_on(ev);
            }
            Action::Activate { source: _, targets } if self.choosing.is_some() => {
                let c = self.choosing.take().expect("checked");
                // Bait Doll's Trap.
                if std::mem::take(&mut self.forcing) {
                    self.start_forced(c, &targets, ev);
                } else {
                    self.start_pending(c, &targets, ev);
                }
            }
            Action::Activate { source, targets } => self.activate(source, &targets, ev),
            Action::Pass if self.choosing.is_some() => {
                self.choosing = None;
                // Bait Doll's Trap had nothing to choose: on with the chain.
                if std::mem::take(&mut self.forcing) {
                    self.resolve_chain(ev);
                }
            }
            // Unmarked Grave: the monster that isn't banished, or none.
            Action::Pick { card } if self.lasting.unmarked.asked.is_some() => self.grave_answered(Some(card), ev),
            Action::Pass if self.lasting.unmarked.asked.is_some() => self.grave_answered(None, ev),
            // Dented Shield: the Equip Card sent instead, or none.
            Action::Pick { card } if self.lasting.shield.asked.is_some() => self.shield_answered(Some(card), ev),
            Action::Pass if self.lasting.shield.asked.is_some() => self.shield_answered(None, ev),
            // Last Turn's monster from the Deck.
            Action::Pick { card } if self.last_turn_picking() => self.last_turn_picked(card, ev),
            // Patrician of Darkness: a direct attack, or the monster picked.
            Action::Pass if self.picking.is_some() && self.choosing_attack_target.is_some() => {
                self.picking = None;
                let a = self.choosing_attack_target.take().expect("checked");
                self.attack_target_picked(a, None, ev);
            }
            Action::Pick { card } if self.picking.is_some() && self.choosing_attack_target.is_some() => {
                self.picking = None;
                let a = self.choosing_attack_target.take().expect("checked");
                self.attack_target_picked(a, Some(card), ev);
            }
            // Rivalry of Warlords: the Type to keep.
            Action::Pick { card } if self.lasting.choosing_type.is_some() => {
                self.picking = None;
                if let Some(p) = self.lasting.choosing_type.take() {
                    self.type_picked(p, card, ev);
                }
            }
            // Spatial Collapse: the cards over its limit.
            Action::Pick { card } if self.lasting.choosing_excess => self.excess_picked(card, ev),
            // An "up to" pick stops here (The Cheerful Coffin).
            Action::Pass if self.picking.is_some() => {
                self.picking = None;
                if let Some((_, ctx)) = self.vm_suspended.as_mut() {
                    ctx.pick_done = true;
                }
                self.resolve_chain(ev);
            }
            Action::Pass if self.replaying.is_some() => {
                self.replaying = None;
                self.end_battle_step();
            }
            Action::Pass => self.pass(ev),
            Action::Pick { card } if self.picking.as_ref().is_some_and(|p| p.hand_limit) => {
                let p = self.picking.take().expect("checked");
                self.hand_limit_pick(p, card, ev);
            }
            Action::Pick { card } if self.picking.as_ref().is_some_and(|p| p.attack.is_some()) => {
                let (attacker, target) = self.picking.take().and_then(|p| p.attack).expect("checked");
                self.attack_tribute_pick(attacker, target, card, ev);
            }
            // Mega Ton Magical Cannon: a card to remove a Spell Counter
            // from, for its cost.
            Action::Pick { card } if self.counter_cost_link.is_some() => {
                self.picking = None;
                self.counter_cost_link = None;
                self.counter_picks.push(card);
                self.after_activation(ev);
            }
            // Soul Demolition: the opponent's target, chosen as it is
            // activated.
            Action::Pick { card } if self.opp_target_link.is_some() => {
                let mut p = self.picking.take().expect("legal");
                let li = self.opp_target_link.expect("checked");
                let t = self.target_of(card);
                if let Some(l) = self.chain.get_mut(li) {
                    l.targets.push(t);
                }
                if p.take(card) {
                    self.picking = Some(p);
                    return;
                }
                self.opp_target_link = None;
                if std::mem::take(&mut self.targets_after_cost) {
                    self.note_face_up_targets();
                    self.offer_answer(ev);
                    return;
                }
                self.after_activation(ev);
            }
            Action::Pick { card } => {
                let mut p = self.picking.take().expect("legal");
                if let Some((_, ctx)) = self.vm_suspended.as_mut() {
                    if p.aside { ctx.aside.push(card) } else { ctx.picked.push(card) }
                }
                // A Ritual Summon's Tributes: more till Done (`Pass`).
                if p.ritual.is_some() {
                    p.picked.push(card);
                    self.picking = Some(p);
                    return;
                }
                // Not another of that name.
                if p.distinct {
                    let name = self.card_at(card).map(|id| self.name_key(id));
                    p.options.retain(|&r| r == card || self.card_at(r).map(|id| self.name_key(id)) != name);
                }
                // The next Fusion Material: one the others can go with.
                if let Some(id) = p.fusion {
                    p.picked.push(card);
                    let pool = p.options.clone();
                    p.options.retain(|&r| r == card || self.fusion_completes(p.player, id, &pool, &[&p.picked[..], &[r]].concat()));
                }
                // More to pick: ask again.
                if p.take(card) {
                    self.picking = Some(p);
                    return;
                }
                self.resolve_chain(ev);
            }
            Action::Attack { attacker, target } => {
                self.replaying = None;
                self.declare_attack(attacker, target, ev);
            }
            Action::ChoosePlayer { opponent } => {
                if let Some((p, _)) = self.choosing_player.take()
                    && let Some((_, ctx)) = self.vm_suspended.as_mut()
                {
                    ctx.players_chosen.push(if opponent { 1 - p } else { p });
                }
                self.resolve_chain(ev);
            }
            // Bark of Dark Ruler's LP, declared as it is activated: its cost
            // is paid now.
            // The effect of a Union Monster that is an Equip Card: its
            // player said which, and chooses its targets if it has any.
            // Which of their effects goes on the chain next.
            // Divine Gambler.
            Action::Declare { index } if self.lasting.rolling.is_some() => {
                if let Some((player, card, _, options, values)) = self.declaring.take() {
                    let label = options.get(index as usize).cloned().unwrap_or_default();
                    ev.push(Event::Declared { player, card, label });
                    if let Some(roll) = self.lasting.rolling.as_mut() {
                        roll.chosen[player] = values.get(index as usize).map(|&v| v as u8);
                    }
                }
                self.resolve_chain(ev);
            }
            Action::Declare { index } if self.lasting.sigils.ordering.is_some() => {
                let options = self.lasting.sigils.ordering.take().unwrap_or_default();
                self.ordered(options, index as usize);
            }
            Action::Declare { index } if self.lasting.sigils.spitting.is_some() => {
                let said = self.declaring.take().and_then(|(_, _, _, _, values)| values.get(index as usize).copied());
                self.spit_on(said, ev);
            }
            Action::Declare { index } if self.lasting.effect_choice.is_some() => {
                let (Some((player, card, _, _, _)), Some((source, effects))) = (self.declaring.take(), self.lasting.effect_choice.take()) else { return };
                let effect = effects.get(index as usize).copied().unwrap_or_default();
                let Some(eff) = self.card(card).and_then(|c| c.effects.get(effect)).cloned() else { return };
                let pending = Pending { player, source, card, trigger: eff.trigger, trigger_card: None, is: self.tracked(source), trigger_id: None, effect, news: News::default(), order: 0 };
                let options = self.target_options(&eff, player, source, None);
                if options.iter().all(Vec::is_empty) {
                    self.start_pending(pending, &[], ev);
                } else {
                    self.choosing = Some(pending);
                }
            }
            Action::Declare { index } if self.cost_declare_link.is_some() => {
                self.cost_declare_link = None;
                if let Some((player, card, _, options, values)) = self.declaring.take() {
                    let label = options.get(index as usize).cloned().unwrap_or_default();
                    ev.push(Event::Declared { player, card, label });
                    self.cost_declared.extend(values.get(index as usize).copied());
                }
                self.after_activation(ev);
            }
            Action::Declare { index } if self.lasting.sigils.from_spirit_link.is_some() => {
                self.lasting.sigils.from_spirit_link = None;
                if let Some((player, card, _, options, values)) = self.declaring.take() {
                    let label = options.get(index as usize).cloned().unwrap_or_default();
                    ev.push(Event::Declared { player, card, label });
                    self.lasting.sigils.from_spirit = values.get(index as usize).map(|&k| u32::from(k));
                }
                self.after_activation(ev);
            }
            Action::Declare { index } if self.lp_amount_link.is_some() => {
                self.lp_amount_link = None;
                if let Some((player, card, _, options, values)) = self.declaring.take() {
                    let label = options.get(index as usize).cloned().unwrap_or_default();
                    ev.push(Event::Declared { player, card, label });
                    self.lp_amount_answer = values.get(index as usize).map(|&v| v as i32);
                }
                self.pay_and_offer(ev);
            }
            Action::Declare { index } => {
                if let Some((player, card, _, options, values)) = self.declaring.take() {
                    let label = options.get(index as usize).cloned().unwrap_or_default();
                    ev.push(Event::Declared { player, card, label });
                    if let Some((_, ctx)) = self.vm_suspended.as_mut() {
                        ctx.declared.push(values.get(index as usize).copied().unwrap_or(index as u16));
                    }
                }
                self.resolve_chain(ev);
            }
            // Prohibition: this card keeps the name; the cards with it on
            // the field now can still be used.
            // Mind Crush: the name declared as it is activated.
            Action::DeclareName { card: named } if self.cost_declare_link.is_some() => {
                let li = self.cost_declare_link.take().unwrap_or_default();
                self.lasting.declaring_name = None;
                if let Some((player, card, _, _, _)) = self.declaring.take() {
                    let label = self.card(named).map(|c| c.name.clone()).unwrap_or_default();
                    ev.push(Event::Declared { player, card, label });
                }
                if let Some(l) = self.chain.get_mut(li) {
                    l.declared_name = Some(named);
                }
                self.after_activation(ev);
            }
            Action::DeclareName { card: named } => {
                if let Some((player, card, _, _, _)) = self.declaring.take() {
                    let label = self.card(named).map(|c| c.name.clone()).unwrap_or_default();
                    ev.push(Event::Declared { player, card, label });
                    // `declare_name` only keeps the name (Dark Designator).
                    if self.lasting.declaring_name.take().is_some() {
                        self.lasting.declared_name = Some(named);
                        if let Some((_, ctx)) = self.vm_suspended.as_mut() {
                            ctx.declared.push(0);
                        }
                        self.resolve_chain(ev);
                        return;
                    }
                    let key = self.name_key(named);
                    for p in 0..2 {
                        for r in self.field_refs(p) {
                            if let Some(id) = self.card_at(r)
                                && self.name_key(id) == key
                                && let Some(f) = self.field_card_mut(r)
                            {
                                f.unprohibited = true;
                            }
                        }
                    }
                    if let Some((_, ctx)) = self.vm_suspended.as_mut() {
                        ctx.declared.push(0);
                        if let Some(t) = ctx.this {
                            if let Some(f) = self.field_card_mut(t) {
                                f.named = Some(named);
                            }
                        }
                    }
                }
                self.resolve_chain(ev);
            }
            // Tiki Soul, for monsters destroyed by battle.
            Action::Answer { yes } if self.lasting.tiki_asked => {
                self.asking = None;
                self.lasting.tiki_asked = false;
                self.lasting.tiki_answer = Some(yes);
            }
            Action::Answer { yes } => {
                if self.asking.take().is_some()
                    && let Some((_, ctx)) = self.vm_suspended.as_mut()
                {
                    ctx.answers.push(yes);
                }
                // Coins or dice tossed again.
                if let Some(roll) = self.lasting.rolling.as_mut() {
                    if let Some((_, ctx)) = self.vm_suspended.as_mut() {
                        ctx.answers.pop();
                    }
                    roll.answer = Some(yes);
                }
                self.resolve_chain(ev);
            }
            Action::CallCoin { heads } => {
                if let Some((p, _)) = self.calling_coin.take() {
                    ev.push(Event::CoinCalled { player: p, heads });
                    if let Some((_, ctx)) = self.vm_suspended.as_mut() {
                        ctx.coin_calls.push(heads);
                    }
                }
                self.resolve_chain(ev);
            }
            Action::ChoosePosition { defense } => {
                self.choosing_position = None;
                self.choosing_set = false;
                if let Some((_, ctx)) = self.vm_suspended.as_mut() {
                    ctx.positions.push(defense);
                }
                self.resolve_chain(ev);
            }
        }
    }

    /// Run on until someone must decide: what was spawned, then what waits.
    pub(super) fn settle(&mut self, ev: &mut Vec<Event>) {
        self.check_state_asking(ev);
        self.flush_spawned();
        self.advance(ev);
        self.check_state_asking(ev);
        // Kotodama destroyed a newcomer: what that starts goes on.
        while self.lasting.shield.waiting.is_empty()
            && !self.grave_asks(super::graves::GraveFrom::Open, false, |d| {
                d.rule_destroys(&mut Vec::new());
            })
            && self.rule_destroys(ev)
        {
            self.flush_spawned();
            self.advance(ev);
            self.check_state_asking(ev);
        }
        self.lasting.unmarked.settled();
        self.leaving_field.clear();
        self.leaving_monsters.clear();
        self.leaving_same_type.clear();
        self.lost_equips.clear();
        self.lasting.banish_leaving.clear();
        self.lasting.taken_proper.clear();
        self.left_atk.clear();
        self.check_win(ev);
    }

    /// [`Self::check_state`], once no player must say what becomes of a
    /// monster it would banish.
    fn check_state_asking(&mut self, ev: &mut Vec<Event>) {
        if !self.grave_asks(super::graves::GraveFrom::Open, false, |d| d.check_state(&mut Vec::new())) {
            self.check_state(ev);
        }
    }

    /// Pole Position has the monsters with the highest ATK now. Having them
    /// changes their ATK (a Spell no longer affects them), so it looks
    /// again; one that changes a 4th time never settles and goes to the GY
    /// by the game's rules (rule `pole-position`).
    fn check_strongest(&mut self, ev: &mut Vec<Event>) {
        for r in self.live_rules(rule::UNAFFECTED_BY_OTHER_SPELLS).into_iter().map(|(at, _)| at).filter(|r| is_field(r.loc)).collect::<Vec<_>>() {
            for changes in 1.. {
                let up: Vec<CardRef> = (0..2)
                    .flat_map(|p| (0..MONSTER_ZONES).map(move |z| CardRef::monster(p, z)))
                    .filter(|&m| self.field_card(m).is_some_and(|f| f.position.is_face_up()))
                    .collect();
                let top = up.iter().map(|&m| self.atk(m)).max();
                let now: Vec<_> = up.into_iter().filter(|&m| Some(self.atk(m)) == top).filter_map(|m| self.tracked(m)).collect();
                if self.field_card(r).is_none_or(|f| f.strongest == now) {
                    break;
                }
                if changes > 3 {
                    self.send_to_grave(r, ev);
                    break;
                }
                if let Some(f) = self.field_card_mut(r) {
                    f.strongest = now;
                }
            }
        }
    }

    /// The rules that hold whatever happens: monsters locked in a position
    /// (Dragon Capture Jar) are in it.
    fn check_state(&mut self, ev: &mut Vec<Event>) {
        self.sync_riders();
        self.became_face_up();
        self.sync_locks();
        self.check_monster_rules(ev);
        self.check_field_limit();
        self.check_lasting(ev);
        self.check_strongest(ev);
        // The Winged Dragon of Ra's gain: gone once its effects are negated.
        for p in 0..2 {
            for z in 0..5 {
                let r = CardRef::monster(p, z);
                let kept = self.field_card(r).is_some_and(|m| m.boosts.iter().any(|&(_, _, t)| t == super::script::UNTIL_NEGATED_BOOST));
                if kept && self.negated_at(r) {
                    if let Some(m) = self.field_card_mut(r) {
                        m.boosts.retain(|&(_, _, t)| t != super::script::UNTIL_NEGATED_BOOST);
                    }
                }
            }
        }
        ev.append(&mut self.counted);
        // Banished instead of sent to the GY (Banisher of the Light).
        for (player, card) in std::mem::take(&mut self.banished_instead) {
            ev.push(Event::Banished { player, card, by: player });
        }
        for (player, card) in std::mem::take(&mut self.lasting.unmarked.told) {
            ev.push(Event::SentToGrave { player, card });
        }
        for (player, n, by, at) in std::mem::take(&mut self.grave_damage) {
            let at = at.and_then(|t| self.find(t)).filter(|r| self.field_card(*r).is_some());
            self.applied_damage(at, by, player, n, ev);
        }
        // Freed the Matchless General, Tyrant Dragon: a face-up Spell/Trap
        // that keeps targeting the monster (Spellbinding Circle, Call of
        // the Haunted, Premature Burial) is destroyed (rule
        // `negate-targeting-effects`).
        let mut doomed = Vec::new();
        for p in 0..2 {
            for z in 0..SPELL_TRAP_ZONES {
                let s = CardRef::spell_trap(p, z);
                let Some(f) = self.field_card(s).filter(|f| f.position.is_face_up() && (f.tie.link || f.tie.bound_leaves || f.tie.bound_destroyed)) else { continue };
                let Some(m) = f.equipped_to.and_then(|t| self.find(t)).filter(|m| m.loc == Location::Monster) else { continue };
                let kind = match self.card(f.card).map(|c| c.kind) {
                    Some(CardKind::Spell) => rule::NEGATE_SPELLS_TARGETING,
                    Some(CardKind::Trap) => rule::NEGATE_TRAPS_TARGETING,
                    _ => continue,
                };
                if let Some(&(src, _)) = self.live_rules(kind).iter().find(|&&(src, pred)| self.script_pred_on(src, pred, m)) {
                    doomed.push((s, src.player));
                }
            }
        }
        for (s, by) in doomed {
            let before = self.effect_player.replace(by);
            self.destroy(s, false, ev);
            self.effect_player = before;
        }
        for p in 0..2 {
            for zone in 0..MONSTER_ZONES {
                let r = CardRef::monster(p, zone);
                let Some(defense) = self.locked(r) else { continue };
                let Some(m) = self.field_card_mut(r) else { continue };
                let to = if defense { Position::FaceUpDefense } else { Position::FaceUpAttack };
                if m.position != to {
                    let from = m.position;
                    m.position = to;
                    ev.push(Event::PositionChanged { player: p, zone, position: to });
                    self.position_triggers(r, from, to);
                }
            }
        }
    }

    /// Take what waits, in order, until a player must decide.
    fn advance(&mut self, ev: &mut Vec<Event>) {
        loop {
            if self.lasting.unmarked.step_over() {
                return;
            }
            if self.is_over() {
                self.todo.clear();
                return;
            }
            if self.window.is_some()
                || self.choosing.is_some()
                || self.picking.is_some()
                || self.replaying.is_some()
                || self.choosing_position.is_some()
                || self.choosing_player.is_some()
                || self.choosing_summon.is_some()
                || self.calling_coin.is_some()
                || self.asking.is_some()
                || self.declaring.is_some()
            {
                return;
            }
            // Dented Shield, for monsters no effect's `destroy` took.
            if self.shield_next(super::sigil_shield::ShieldFrom::Open, ev) {
                return;
            }
            // Sigils' effects answering an activation go on the chain first.
            if self.lasting.sigils.answering {
                self.next_answer(ev);
                self.flush_spawned();
                continue;
            }
            // The chain is done: what came of an effect that used none
            // while it was being built.
            if self.chain.is_empty() {
                for t in std::mem::take(&mut self.lasting.sigils.after_chain).into_iter().rev() {
                    self.todo.push_front(t);
                }
            }
            if self.building && !matches!(self.todo.front(), Some(Todo::Effect(_))) {
                self.building = false;
                if !self.chain.is_empty() {
                    self.offer_chain(ev);
                    self.flush_spawned();
                    continue;
                }
            }
            // What just happened, once the duel is open again: each player
            // may answer it (Numinous Healer, Michizure), the turn player
            // first.
            if self.todo.is_empty() && self.chain.is_empty() && self.happenings_open < self.happenings.len() {
                let cause = WindowCause::Happened { from: self.happenings_open as u16, to: self.happenings.len() as u16 };
                self.happenings_open = self.happenings.len();
                let tp = self.turn_player;
                self.todo.push_back(Todo::Window { responder: tp, cause });
                self.todo.push_back(Todo::Window { responder: opponent(tp), cause });
                continue;
            }
            if self.skip_to_end_phase(ev) {
                continue;
            }
            // A chain starts with what triggered at the same time.
            if self.chain.is_empty() && self.order_effects() {
                return;
            }
            // Unmarked Grave: a battle's end may banish any monster (Rift
            // Blade), another step one that leaving banishes.
            let risky = match self.todo.front() {
                Some(Todo::DamageEnd { .. }) => true,
                None | Some(Todo::Window { .. }) => false,
                _ => self.leaving_banishes_one(),
            };
            if risky && self.grave_asks(super::graves::GraveFrom::Open, true, |d| d.advance(&mut Vec::new())) {
                return;
            }
            let Some(t) = self.todo.pop_front() else {
                if self.chain.is_empty() && self.release_held(ev) {
                    self.flush_spawned();
                    continue;
                }
                // The Damage Step is over, with all that answered it.
                if self.chain.is_empty() {
                    self.lasting.fought_levels = None;
                }
                // Last Turn's next step, the duel open.
                if self.chain.is_empty() && self.attack.is_none() {
                    // Its Battle Phase ended by an effect: back to where it was.
                    if self.in_last_turn_battle() && self.battle_ended == Some(self.turn) {
                        self.last_turn_battle_end(ev);
                        self.flush_spawned();
                        continue;
                    }
                    if self.last_turn_step(ev) {
                        self.flush_spawned();
                        continue;
                    }
                }
                // The Battle Phase ended by an effect (The Unhappy Maiden):
                // on to Main Phase 2 once the chain is done.
                if self.phase == Phase::Battle && self.battle_ended == Some(self.turn) && self.chain.is_empty() && self.attack.is_none() {
                    ev.push(Event::BattlePhaseEnded { player: self.turn_player });
                    self.enter_phase(Phase::Main2, ev);
                    self.flush_spawned();
                    continue;
                }
                // A card that came during this End Phase (Manticore of
                // Darkness): its effect for it.
                if self.chain.is_empty() && self.late_end_effects() {
                    self.flush_spawned();
                    continue;
                }
                return;
            };
            match t {
                // A summon under way stops only a player who can negate it,
                // whatever they asked for.
                Todo::Window { responder, cause: cause @ WindowCause::WouldSummon(_) } => {
                    if !self.responses(responder, cause).is_empty() {
                        self.window = Some(Window { responder, cause, other_passed: false });
                    }
                }
                Todo::Window { responder, cause } => {
                    if self.wants_window(responder, cause) {
                        self.window = Some(Window { responder, cause, other_passed: false });
                    }
                }
                Todo::Effect(mut c) => {
                    // The card must still be where it was; in a GY it may have
                    // moved up when a card before it left (Roc from the Valley
                    // of Haze, discarded as a cost).
                    if !self.holds(c.source, c.card) {
                        match c.is.and_then(|t| self.find(t)).filter(|r| r.loc == Location::Grave && c.source.loc == Location::Grave && r.player == c.source.player) {
                            Some(r) => c.source = r,
                            None => continue,
                        }
                    }
                    // Its player activates it (even with nothing to choose: the
                    // duel screen shows the step), or passes if they may.
                    self.choose_if_usable(c);
                    if self.choosing.is_none() {
                        continue;
                    }
                }
                Todo::DamageStart { attacker, card, target, defender } => self.start_damage_step(attacker, card, target, defender, ev),
                Todo::DamageFlip { attacker, card, target, defender, flipped } => {
                    if self.attack_stands(attacker, card, target, defender) {
                        self.open_damage_calc(attacker, card, target, defender, flipped);
                    } else {
                        // Blast Sphere left for the attacker: no damage
                        // calculation.
                        self.end_battle_step();
                    }
                }
                Todo::DamageFaceDown { attacker, card, target, defender } => {
                    if self.attack_stands(attacker, card, target, defender) {
                        self.flip_attacked(attacker, card, target, defender, ev);
                    } else {
                        // Sasuke Samurai destroyed it: no damage calculation.
                        self.end_battle_step();
                    }
                }
                Todo::DamageCalc { attacker, card, target, defender, flipped } => {
                    self.calculate_damage(attacker, card, target, defender, flipped, ev)
                }
                Todo::WouldSummon { r, card, kind } => self.would_summon(r, card, kind),
                // Nothing to Normal Summon or Set any more: nothing happens.
                Todo::EffectSummon { player, card, untributed } => {
                    self.choosing_summon = Some((player, card));
                    self.choosing_untributed = untributed;
                    if self.legal_actions().is_empty() {
                        self.choosing_summon = None;
                        self.choosing_untributed = 0;
                    }
                }
                Todo::SummonDone { r, card, kind } => {
                    self.flip_summon_fans(&[(r, card)], kind, ev);
                    self.dora_summoned(&[(r, card)], kind, ev);
                    self.summon_done(vec![(r, card)], kind)
                }
                Todo::CardActivation(c) => self.activate_placed(c, ev),
                Todo::NormalDraw { player } => {
                    if self.normal_draw_given_up != Some(self.turn) {
                        self.normal_draw(player, ev);
                    }
                }
                Todo::Unchained(p) => {
                    let source = p.is.and_then(|t| self.find(t)).unwrap_or(p.source);
                    if self.is_sigil(source) {
                        // Its own chance: its limit and, for a phase, its
                        // conditions.
                        let Some(eff) = self.card(p.card).and_then(|c| c.effects.get(p.effect)).cloned() else { continue };
                        if self.sigil_used(source, p.effect) || p.trigger != Trigger::Event && !self.script_conditions_hold(&eff, p.player, Some(source), None) {
                            continue;
                        }
                        self.count_use(p.player, source, p.card, p.effect);
                        ev.push(Event::SigilApplied { player: p.player, card: p.card });
                    }
                    self.resolve_pending(Pending { source, ..p }, &[], false, ev);
                }
                Todo::RunLater(l) => {
                    let source = l.at.filter(|&r| self.holds(r, l.card)).unwrap_or_else(|| CardRef::grave(l.owner, self.players[l.owner].graveyard.len().saturating_sub(1)));
                    self.resolve_unchained(l.player, source, l.card, l.effect, Trigger::Later, &[], false, ev);
                }
                Todo::SummonGroup { group, kind } => self.summon_done(group.into_iter().flatten().collect(), kind),
                Todo::DamageEnd { mut destroyed, by, attacker, defender } => {
                    // Dented Shield: an Equip Card goes instead.
                    let dying: Vec<CardRef> = destroyed.iter().flatten().filter(|&&(r, c)| self.holds(r, c)).map(|&(r, _)| r).collect();
                    if self.shield_battle(&dying) {
                        self.todo.push_front(Todo::DamageEnd { destroyed, by, attacker, defender });
                        continue;
                    }
                    let saved = self.shield_done();
                    for d in destroyed.iter_mut() {
                        if d.is_some_and(|(r, _)| saved.contains(&r)) {
                            *d = None;
                        }
                    }
                    // Tiki Soul: its player says first whether their Trap
                    // Monsters are Set instead (rule `tiki-soul`).
                    let dying: Vec<CardRef> = destroyed.iter().flatten().filter(|&&(r, c)| self.holds(r, c)).map(|&(r, _)| r).collect();
                    let killer = |r: CardRef| (0..2).find(|&k| destroyed[k].is_some_and(|(d, _)| d == r)).and_then(|k| by[k]).map(|(at, _)| at.player);
                    let tiki = dying.iter().find_map(|&r| self.tiki_savable(&[r], killer(r)).map(|(p, soul, _)| (p, soul))).map(|(p, soul)| {
                        let saved: Vec<CardRef> = dying.iter().copied().filter(|&r| self.tiki_savable(&[r], killer(r)).is_some_and(|(q, _, _)| q == p)).collect();
                        (p, soul, saved)
                    });
                    if let Some((p, soul, saved)) = tiki.filter(|(p, _, saved)| saved.len() <= self.players[*p].free_spell_trap_zones()) {
                        match self.lasting.tiki_answer.take() {
                            None => {
                                self.lasting.tiki_asked = true;
                                self.asking = Some((p, soul, "Set the Trap Monsters in the Spell & Trap Zone instead?".into()));
                                self.todo.push_front(Todo::DamageEnd { destroyed, by, attacker, defender });
                                continue;
                            }
                            Some(true) => {
                                for d in destroyed.iter_mut() {
                                    if d.is_some_and(|(r, _)| saved.contains(&r)) {
                                        *d = None;
                                    }
                                }
                                let mut saved = saved;
                                saved.sort_by_key(|r| std::cmp::Reverse(r.idx));
                                for r in saved {
                                    self.tiki_set(r, ev);
                                }
                            }
                            Some(false) => {}
                        }
                    }
                    self.lasting.batch += 1;
                    // Time Machine answers only one monster destroyed.
                    let alone = destroyed.iter().flatten().count() == 1;
                    // Lesser Fiend: banished instead, decided for both
                    // before either goes (each destroyed by the other).
                    self.lasting.dying = destroyed.iter().flatten().copied().collect();
                    let banishers = self.live_rules(rule::BANISH_BATTLE_DESTROYED);
                    let bottomers = self.live_rules(rule::BOTTOM_BATTLE_DESTROYED);
                    let banish: [bool; 2] = std::array::from_fn(|k| {
                        by[k].is_some_and(|(at, killer)| self.holds(at, killer) && banishers.iter().any(|&(src, pred)| self.script_pred_on(src, pred, at)))
                    });
                    // Who destroyed what, wherever each goes (Timeater).
                    let killers: [Option<(Tracked, CardId, PlayerId)>; 2] =
                        std::array::from_fn(|k| by[k].filter(|&(at, id)| self.holds(at, id)).and_then(|(at, id)| Some((self.tracked(at)?, id, self.owner_of(at)))));
                    let mut wins: [Vec<Todo>; 2] = std::array::from_fn(|k| match (destroyed[k], killers[k], by[k]) {
                        (Some((r, _)), Some((killer, _, _)), Some((at, _))) => self.sigils_answering(crate::script::op::event::BATTLE_DESTROYING, at.player, 0, Some(r), News { by: Some(killer), amount: self.original_atk_of(r), ..News::default() }),
                        _ => Vec::new(),
                    });
                    for k in 0..2 {
                        if let (Some((r, _)), Some(_), Some((at, _))) = (destroyed[k], killers[k], by[k]) {
                            wins[k].extend(self.battle_burnt(at, r));
                        }
                    }
                    let mut defeats = Vec::new();
                    self.lasting.dying.clear();
                    for (k, (r, card)) in destroyed.into_iter().enumerate().filter_map(|(k, d)| d.map(|d| (k, d))) {
                        if !self.holds(r, card) {
                            continue;
                        }
                        let card = crate::ridden::plain(card);
                        // Relinquished: the monster equipped to it instead.
                        if let Some(eq) = self.battle_substitute(r) {
                            self.destroy(eq, false, ev);
                            continue;
                        }
                        // Mirror of Yata: the Equip Card instead.
                        if let Some(src) = self.live_rules(rule::EQUIP_DESTROYED_INSTEAD).into_iter().find(|&(src, pred)| self.script_pred_on(src, pred, r)).map(|(src, _)| src) {
                            self.destroy(src, false, ev);
                            continue;
                        }
                        // Its Union Monster (Pitch-Dark Dragon).
                        if let Some(union) = self.union_shield(r, true) {
                            self.destroy(union, false, ev);
                            continue;
                        }
                        if self.card(card).is_some_and(|c| c.is_monster() && c.subtypes.contains(&Subtype::Normal) && c.level <= 2) {
                            self.lasting.low_losses.push((r.player, self.turn));
                        }
                        let owner = self.owner_of(r);
                        // The monster that destroyed it (Insect Queen).
                        if let Some((at, killer)) = by[k]
                            && self.holds(at, killer)
                        {
                            let turn = self.turn;
                            if let Some(f) = self.field_card_mut(at) {
                                f.battle_win_turn = Some(turn);
                                f.defeated += 1;
                            }
                        }
                        let was = self.field_card(r).map(|f| f.position);
                        let controller = r.player;
                        let negated = self.tracked(r).is_some_and(|t| self.battle_negated.contains(&t));
                        // Its `destroyed_by_battle` effect sees the monster
                        // that destroyed it (Slate Warrior).
                        self.battle_killer = by[k].map(|(at, _)| at);
                        let uid = self.field_card(r).map(|f| f.uid);
                        // Grave Protector: shuffled into its owner's Deck, unless
                        // banished (or a Banisher is out) instead.
                        // Sigils that answer it, as both were on the field.
                        let heard = std::mem::take(&mut wins[k]);
                        self.battle_shuffle = !banish[k] && self.banisher().is_none() && self.rule_on(rule::SHUFFLE_BATTLE_DESTROYED, r);
                        // Amazoness Trainee: the bottom of its owner's Deck.
                        self.battle_bottom = !banish[k]
                            && self.banisher().is_none()
                            && by[k].is_some_and(|(at, killer)| self.holds(at, killer) && bottomers.iter().any(|&(src, pred)| self.script_pred_on(src, pred, at)));
                        if self.destroy_as(r, true, banish[k], ev) {
                            let at = uid.and_then(|u| self.gone_to(u));
                            self.sigils_trigger_at(heard, at);
                        }
                        self.battle_shuffle = false;
                        self.battle_bottom = false;
                        self.battle_killer = None;
                        if let (Some(killer), Some(uid)) = (killers[k], uid) {
                            defeats.push((killer, owner, uid));
                        }
                        // Still negated in the GY (Dark Ruler Ha Des).
                        if negated
                            && self.players[owner].graveyard.last() == Some(&card)
                            && let Some(t) = self.tracked(CardRef::grave(owner, self.players[owner].graveyard.len() - 1))
                        {
                            self.battle_negated.push(t);
                            // What it set off on the way there (Sangan) too.
                            let at = CardRef::grave(owner, self.players[owner].graveyard.len() - 1);
                            self.spawned.retain(|t| !matches!(t, Todo::Effect(p) if p.source == at));
                        }
                        if self.players[owner].graveyard.last() == Some(&card)
                            && let Some(position) = was
                        {
                            self.battle_graves.push((owner, card, controller, position));
                            if alone {
                                let at = CardRef::grave(owner, self.players[owner].graveyard.len() - 1);
                                self.happenings.push(Happening::BattleDestroyed { at, card, controller });
                            }
                        }
                        // Whose monster destroyed it, even one destroyed too
                        // (Dark Necrofear).
                        if self.players[owner].graveyard.last() == Some(&card)
                            && let Some((at, _)) = by[k]
                        {
                            let uid = self.players[owner].graveyard.cards().last().map(|c| c.uid);
                            if let Some(l) = self.grave_log.iter_mut().rev().find(|l| Some(l.card.uid) == uid) {
                                l.destroyed_by = Some(at.player);
                            }
                        }
                        // In the GY: the monster that destroyed it remembers
                        // it (Vampire Baby, Sword Hunter).
                        if self.players[owner].graveyard.last() == Some(&card)
                            && let Some((at, killer)) = by[k]
                            && self.holds(at, killer)
                        {
                            let turn = self.turn;
                            if let Some(f) = self.field_card_mut(at) {
                                f.battle_kills.push((turn, owner, card));
                            }
                            // The monster that destroyed it, still on the
                            // field (Zombyra the Dark).
                            let gy = CardRef::grave(owner, self.players[owner].graveyard.len() - 1);
                            self.spawn_trigger(at, killer, Trigger::BattleDestroying, Some(gy));
                            self.equip_triggers(at, Trigger::EquippedDestroys, Some(gy));
                        }
                    }
                    // "If this card destroys a monster by battle", banished or
                    // not, itself destroyed or not.
                    for ((killer, id, whose), owner, uid) in defeats {
                        let at = self.find(killer).or_else(|| self.players[whose].graveyard.find_uid(killer.uid).map(|i| CardRef::grave(whose, i)));
                        let pl = &self.players[owner];
                        let gone = pl
                            .graveyard
                            .find_uid(uid)
                            .map(|i| CardRef::grave(owner, i))
                            .or_else(|| pl.banished.find_uid(uid).map(|i| CardRef::new(owner, Location::Banished, i)));
                        if let Some(at) = at {
                            self.spawn_trigger(at, id, Trigger::Defeats, gone);
                        }
                    }
                    // Destruction Punch's attacker.
                    let punched = std::mem::take(&mut self.punched);
                    for t in std::mem::take(&mut self.doomed_at_damage_end) {
                        if let Some(r) = self.find(t).filter(|r| r.loc == Location::Monster) {
                            // Continuous Destruction Punch's: by its effect.
                            let by = punched.iter().find(|p| p.0 == t).map(|&(_, id, p)| (id, p));
                            let (card, player) = (self.lasting.effect_card, self.effect_player);
                            if let Some((id, p)) = by {
                                self.lasting.effect_card = Some(id);
                                self.effect_player = Some(p);
                            }
                            let at = by.and_then(|(id, p)| self.seen_at(None, id, p));
                            self.applied_destroy(at, r, ev);
                            self.lasting.effect_card = card;
                            self.effect_player = player;
                        }
                    }
                    // The attacker, still on the field (Spear Dragon).
                    if let Some((r, t)) = attacker
                        && self.is(r, t)
                        && let Some(card) = self.card_at(r)
                    {
                        self.spawn_trigger(r, card, Trigger::DamageStepEnd, None);
                        self.sigils_hear(crate::script::op::event::FINISHED_ATTACK, r.player, 0, Some(r), News::default());
                    }
                    // The monster it attacked, still there (Des Kangaroo).
                    if let Some((a, t)) = attacker
                        && let Some(d) = self.lasting.defended.and_then(|t| self.find(t)).filter(|d| d.loc == Location::Monster)
                        && let Some(card) = self.card_at(d)
                    {
                        self.spawn_trigger(d, card, Trigger::DamageStepEndAttacked, Some(a).filter(|&a| self.is(a, t)));
                    }
                    // The monster it attacked face-down, still there (Giant
                    // Axe Mummy).
                    if let Some((a, _)) = attacker
                        && let Some(d) = self.attack_flipped.and_then(|t| self.find(t)).filter(|d| d.loc == Location::Monster)
                        && let Some(card) = self.card_at(d)
                    {
                        self.spawn_trigger(d, card, Trigger::DamageStepEndFlipped, Some(a));
                    }
                    // Each monster that battled, wherever it is now, with
                    // the other, still on the field (Hyper Hammerhead).
                    if let (Some(a), Some(d)) = (attacker, defender) {
                        for ((from, me), (_, other)) in [(a, d), (d, a)] {
                            let Some(other) = self.find(other).filter(|r| r.loc == Location::Monster) else { continue };
                            let gone = || {
                                (0..2).find_map(|p| {
                                    let pl = &self.players[p];
                                    let gy = pl.graveyard.find_uid(me.uid).map(|i| CardRef::grave(p, i));
                                    gy.or_else(|| pl.banished.find_uid(me.uid).map(|i| CardRef::new(p, Location::Banished, i)))
                                })
                            };
                            let Some(at) = self.find(me).filter(|r| r.loc == Location::Monster).or_else(gone) else { continue };
                            let player = if at.loc == Location::Monster { at.player } else { from.player };
                            if let Some(id) = self.card_at(at) {
                                self.spawn_trigger_for(player, at, id, Trigger::DamageStepEndBattled, Some(other));
                            }
                            // A Trap Card that is a monster: the face-up
                            // monsters beside it answer (Tiki Curse).
                            if at.loc == Location::Monster && self.trap_monster_at(at).is_some() {
                                self.trap_monster_battled(at, other);
                            }
                        }
                    }
                }
            }
            self.check_state(ev);
            self.flush_spawned();
        }
    }

    /// The Main Monster Zones that can't be used: a banished monster's
    /// till it is back (Dimensionhole), a face-up Ground Collapse's.
    pub(super) fn sync_locks(&mut self) {
        let mut locked = [0u8; 2];
        for t in &self.returns {
            if let Some((p, z, _)) = t.zone {
                locked[p] |= 1 << z;
            }
        }
        for p in 0..2 {
            for f in self.players[p].spell_traps.iter().flatten().filter(|f| f.position.is_face_up()) {
                for &(q, z) in &f.locks {
                    locked[q] |= 1 << z;
                }
            }
            // Ojama King's, while it is face-up and its effect applies.
            for z in 0..MONSTER_ZONES {
                let r = CardRef::monster(p, z);
                let Some(f) = self.field_card(r).filter(|f| f.position.is_face_up() && !f.locks.is_empty()) else { continue };
                if self.negated_at(r) {
                    continue;
                }
                for &(q, z) in &f.locks {
                    locked[q] |= 1 << z;
                }
            }
        }
        // Narrow Gate: the first and the last, both players'.
        let closed: u8 = if (0..2).any(|p| self.has_players_rule(p, crate::script::op::players_rule::OUTER_ZONES_CLOSED)) { 1 | 1 << (MONSTER_ZONES - 1) } else { 0 };
        self.lasting.sigils.gate = closed;
        for p in 0..2 {
            let [monsters, spell_traps] = self.closed_zones(p);
            self.players[p].locked = locked[p] | closed | monsters;
            self.players[p].spell_traps_locked = closed | spell_traps;
            self.players[p].fills_behind = self.has_players_rule(opponent(p), crate::script::op::players_rule::OPPONENT_FILLS_BEHIND);
        }
    }

    /// The rules that destroy cards (Toons with Toon World, Kotodama):
    /// whether any was. Counters kept only while something holds go first.
    fn rule_destroys(&mut self, ev: &mut Vec<Event>) -> bool {
        self.rule_drops_counters();
        self.drop_spell_counters();
        let toons = self.toon_destroys(ev);
        let names = self.kotodama(ev);
        let sent = self.rule_sends(ev);
        let unheld = self.rule_unheld(ev);
        let together = self.leave_together(ev);
        self.rule_positions_and_control(ev);
        toons || names || sent || unheld || together
    }

    /// Final Attack Orders: face-up monsters it holds for change to Attack
    /// Position. Remove Brainwashing: monsters it holds for go back to
    /// their owners. Not a chain (rule `rules-applied-at-once`).
    fn rule_positions_and_control(&mut self, ev: &mut Vec<Event>) {
        let monsters = |d: &Self| -> Vec<CardRef> { (0..2).flat_map(|p| (0..MONSTER_ZONES).map(move |z| CardRef::monster(p, z))).filter(|&r| d.field_card(r).is_some()).collect() };
        for r in monsters(self) {
            if self.field_card(r).is_some_and(|f| f.position == Position::FaceUpDefense) && self.rule_on(rule::TO_ATTACK_POSITION, r) {
                self.turn_to(r, Position::FaceUpAttack, ev);
            }
        }
        for r in monsters(self) {
            if self.field_card(r).is_some_and(|f| f.position == Position::FaceUpAttack) && self.rule_on(rule::TO_DEFENSE_POSITION, r) {
                self.turn_to(r, Position::FaceUpDefense, ev);
            }
        }
        for r in monsters(self) {
            if let Some(owner) = self.field_card(r).and_then(|f| f.owner).filter(|&o| o != r.player)
                && self.rule_on(rule::CONTROL_TO_OWNER, r)
            {
                self.move_control(r, owner, None, ev);
            }
        }
    }

    /// `leave_together(<filter>)` (Destiny Board): each face-up card with
    /// it gathers its group; a group one of whose cards left its player's
    /// field sends the rest to the GY. Not while the card with the rule
    /// is on the field with its effects negated.
    fn leave_together(&mut self, ev: &mut Vec<Event>) -> bool {
        for (at, pred) in self.rules(rule::LEAVE_TOGETHER) {
            if self.negated_at(at) {
                continue;
            }
            let Some(lead) = self.tracked(at) else { continue };
            let p = at.player;
            let members: Vec<Tracked> = (0..SPELL_TRAP_ZONES)
                .map(|z| CardRef::spell_trap(p, z))
                .chain((0..MONSTER_ZONES).map(|z| CardRef::monster(p, z)))
                .chain(self.players[p].field_zone.iter().map(|_| CardRef::field_zone(p)))
                .filter(|&r| r != at && self.field_card(r).is_some_and(|f| f.position.is_face_up()) && self.script_pred_on(at, pred, r))
                .filter_map(|r| self.tracked(r))
                .collect();
            match self.together.iter_mut().find(|(q, g)| *q == p && g.first() == Some(&lead)) {
                Some((_, g)) => {
                    for m in members {
                        if !g.contains(&m) {
                            g.push(m);
                        }
                    }
                }
                None => self.together.push((p, std::iter::once(lead).chain(members).collect())),
            }
        }
        let mut any = false;
        for (p, g) in std::mem::take(&mut self.together) {
            let on_field = |d: &Self, t: Tracked| d.find(t).filter(|r| is_field(r.loc) && r.player == p);
            let lead_negated = g.first().and_then(|&t| on_field(self, t)).is_some_and(|r| self.negated_at(r));
            if lead_negated || g.iter().all(|&t| on_field(self, t).is_some()) {
                self.together.push((p, g));
                continue;
            }
            let rest: Vec<CardRef> = g.iter().filter_map(|&t| on_field(self, t)).collect();
            for (r, moved, proper, owner) in self.take_all(&rest, ev) {
                let card = moved.id;
                self.put_in_grave(owner, moved, proper);
                ev.push(Event::SentToGrave { player: r.player, card });
                any = true;
            }
        }
        any
    }

    /// Goblin Fan: a monster `destroy_flip_summoned(<filter>)` holds for is
    /// destroyed as its Flip Summon succeeds, by that card's controller,
    /// before its own effects can start (no chain).
    fn flip_summon_fans(&mut self, group: &[(CardRef, CardId)], kind: SummonKind, ev: &mut Vec<Event>) {
        if kind != SummonKind::Flip {
            return;
        }
        let fans = self.rules(rule::DESTROY_FLIP_SUMMONED);
        let doomed: Vec<(CardRef, CardRef)> = group
            .iter()
            .filter(|&&(r, card)| self.holds(r, card))
            .filter_map(|&(r, _)| fans.iter().find(|&&(at, pred)| !self.negated_at(at) && self.script_pred_on(at, pred, r)).map(|&(at, _)| (r, at)))
            .collect();
        for (r, by) in doomed {
            let was = self.effect_player.replace(by.player);
            self.applied_destroy(Some(by), r, ev);
            self.effect_player = was;
        }
    }

    /// A face-up card's `destroy_unless(<condition>)` that doesn't hold
    /// (Tornado Wall without "Umi"): it is destroyed. Whether any was.
    fn rule_unheld(&mut self, ev: &mut Vec<Event>) -> bool {
        let doomed: Vec<CardRef> = self
            .rules(rule::DESTROY_UNLESS)
            .into_iter()
            .filter(|&(at, pred)| !self.negated_at(at) && !self.script_pred_on(at, pred, at))
            .map(|(at, _)| at)
            .collect();
        let any = !doomed.is_empty();
        for r in doomed {
            self.destroy(r, false, ev);
        }
        any
    }

    /// A face-up card's `keep_counters_while(<condition>)` (Pumpking without
    /// "Castle of Dark Illusions"): its counters go when it doesn't hold.
    fn rule_drops_counters(&mut self) {
        let dropped: Vec<CardRef> = self
            .rules(rule::KEEP_COUNTERS)
            .into_iter()
            .filter(|&(at, pred)| !self.negated_at(at) && !self.script_pred_on(at, pred, at))
            .map(|(at, _)| at)
            .collect();
        for r in dropped {
            if let Some(f) = self.field_card_mut(r) {
                f.counters = 0;
            }
        }
    }

    /// A face-up card's `send_to_graveyard(<filter>)` (Call of Darkness):
    /// the monsters it holds for go to the GY. Whether any did.
    fn rule_sends(&mut self, ev: &mut Vec<Event>) -> bool {
        let rules: Vec<(CardRef, u16)> = self.rules(rule::SEND_TO_GRAVE).into_iter().filter(|&(at, _)| !self.negated_at(at)).collect();
        if rules.is_empty() {
            return false;
        }
        let doomed: Vec<CardRef> = (0..2)
            .flat_map(|p| (0..MONSTER_ZONES).map(move |z| CardRef::monster(p, z)))
            .filter(|&r| self.field_card(r).is_some() && rules.iter().any(|&(at, pred)| self.script_pred_on(at, pred, r)))
            .collect();
        let any = !doomed.is_empty();
        for r in doomed {
            self.send_to_grave(r, ev);
        }
        any
    }

    /// Toons whose Toon World was destroyed face-up on the field.
    fn toon_destroys(&mut self, ev: &mut Vec<Event>) -> bool {
        let gone = std::mem::take(&mut self.destroyed_up);
        if gone.is_empty() {
            return false;
        }
        let doomed: Vec<CardRef> = (0..2)
            .flat_map(|p| (0..MONSTER_ZONES).map(move |z| CardRef::monster(p, z)))
            .filter(|&r| self.toon_world_of(r).is_some_and(|w| gone.contains(&w)) || self.goes_with(r).is_some_and(|w| gone.contains(&w)))
            .collect();
        let any = !doomed.is_empty();
        for r in doomed {
            self.destroy_as(r, false, false, ev);
        }
        self.destroyed_up.clear();
        any
    }

    /// Kotodama: monsters with the same name can't be on the field
    /// together. Newcomers with an old one's name are destroyed; else all
    /// of them are (arrived together, or there as Kotodama came). Whether
    /// it destroyed any.
    pub(super) fn kotodama(&mut self, ev: &mut Vec<Event>) -> bool {
        let up: Vec<(CardRef, CardId)> = (0..2)
            .flat_map(|p| (0..MONSTER_ZONES).map(move |z| CardRef::monster(p, z)))
            .filter_map(|r| self.field_card(r).filter(|m| m.position.is_face_up()).map(|m| (r, m.card)))
            .collect();
        let on = self.continuous().into_iter().any(|(_, _, c)| c == Continuous::UniqueNames);
        let mut doomed = Vec::new();
        if on {
            let mut names: Vec<String> = Vec::new();
            for &(_, id) in &up {
                let k = self.name_key(id);
                if !names.contains(&k) {
                    names.push(k);
                }
            }
            for name in names {
                let same: Vec<CardRef> = up.iter().filter(|(_, id)| self.name_key(*id) == name).map(|(r, _)| *r).collect();
                if same.len() < 2 {
                    continue;
                }
                let (old, new): (Vec<CardRef>, Vec<CardRef>) =
                    same.into_iter().partition(|&r| self.tracked(r).is_some_and(|t| self.kotodama_seen.contains(&t)));
                if old.is_empty() || new.is_empty() {
                    doomed.extend(old);
                }
                doomed.extend(new);
            }
        }
        let any = !doomed.is_empty();
        for r in doomed {
            self.destroy_as(r, false, false, ev);
        }
        self.kotodama_seen = up.into_iter().filter_map(|(r, _)| self.tracked(r)).collect();
        any
    }
}
