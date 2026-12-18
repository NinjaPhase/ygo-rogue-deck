//! The queue of things to do: happenings, response windows, pending effects and triggers.

use super::*;

impl Duel {
    pub(super) fn happen(&mut self, kind: EventKind, player: PlayerId, card: Option<CardRef>) {
        self.happened.push(Happening { kind, player, count: 1, card });
    }

    /// What happened since the last chain: `whenever` effects of face-up
    /// cards wait to start, then each player (turn player first) may answer
    /// with `when` traps.
    pub(super) fn process_happenings(&mut self) {
        self.rds_monsters_landed();
        let mut merged: Vec<Happening> = Vec::new();
        for h in std::mem::take(&mut self.happened) {
            // Each LP payment is its own (upstream's EVENT_PAY_LPCOST: Sun's
            // Judgment halves each).
            let merges = h.kind != EventKind::LpPaid;
            match merged.iter_mut().find(|m| merges && m.kind == h.kind && m.player == h.player && m.card.is_none() && h.card.is_none()) {
                Some(m) => m.count += h.count,
                None => merged.push(h),
            }
        }
        for h in merged {
            for p in 0..2 {
                let zones = (0..MONSTER_ZONES)
                    .map(|z| CardRef::monster(p, z))
                    .chain((0..SPELL_TRAP_ZONES).map(|z| CardRef::spell_trap(p, z)))
                    .chain(std::iter::once(CardRef::field_zone(p)))
                    .chain(self.sigil_cards(p).into_iter().map(|(r, _)| r))
                    .collect::<Vec<_>>();
                for r in zones {
                    let card = match r.loc {
                        Location::Sigil => self.card_at(r),
                        _ => self.field_card(r).filter(|f| f.position.is_face_up()).map(|f| f.card),
                    };
                    let Some(card) = card else { continue };
                    if self.negated_at(r) {
                        continue;
                    }
                    let triggers: Vec<(Trigger, bool)> = self
                        .card(card)
                        .map(|c| c.effects.iter().map(|e| (e.trigger, e.event_player)).collect())
                        .unwrap_or_default();
                    for (t, event_player) in triggers {
                        if let Trigger::Whenever { event, who } = t
                            && event == h.kind
                            && players_for(who, p).contains(&h.player)
                        {
                            // Centrifugal Field: the player whose card it was.
                            let player = h.card.filter(|_| event_player).map_or(p, |c| c.player);
                            self.spawned.push(Todo::Effect(Pending {
                                player,
                                source: r,
                                card,
                                trigger: t,
                                trigger_card: h.card,
                                trigger_id: h.card.and_then(|r| self.card_at(r)),
                                event_count: h.count,
                            }));
                        }
                    }
                }
            }
            // Rogue sigils' LP, Token and other own events open no response
            // window (no card answers them with a "when" effect).
            if matches!(
                h.kind,
                EventKind::LpGained
                    | EventKind::LpPaid
                    | EventKind::TokenDestroyed
                    | EventKind::MonsterFlipped
                    | EventKind::MonsterLeftField
                    | EventKind::EquipLostMonster
                    | EventKind::MonsterDestroyedFaceUp
                    | EventKind::FusionMonsterLeft
                    | EventKind::MonsterCardToGrave
            ) {
                continue;
            }
            let tp = self.turn_player;
            for p in [tp, opponent(tp)] {
                self.spawned.push(Todo::Window { responder: p, cause: WindowCause::Event(h) });
            }
        }
    }

    /// Put what was just caused ahead of what was already waiting.
    pub(super) fn flush_spawned(&mut self) {
        self.rds_left_field_landed();
        // Mid-chain: what resolved links caused waits for the whole chain.
        if self.calling.is_some() || self.declaring.is_some() || self.link_waiting() || self.forcing.is_some() {
            return;
        }
        // A summon's triggers start before anyone answers the summon: the
        // first to start a chain takes its response window, so Torrential
        // Tribute chains to it (`take_summon_window`).
        self.segoc_order();
        let mut i = 1;
        while i < self.spawned.len() {
            if matches!(self.spawned[i - 1], Todo::Window { cause: WindowCause::Summon(_), .. })
                && matches!(self.spawned[i], Todo::Effect(_))
            {
                self.spawned.swap(i - 1, i);
                i = i.saturating_sub(1).max(1);
            } else {
                i += 1;
            }
        }
        for t in self.spawned.drain(..).rev() {
            self.todo.push_front(t);
        }
    }

    /// Triggers that happened together go on the chain as ygopro's
    /// PointEvent puts them: the turn player's mandatory ones, the
    /// opponent's, then the turn player's optional ones and the opponent's
    /// (each run of triggers waiting together; otherwise in the order they
    /// happened). Follow-ups and continuous effects, which start no chain,
    /// come first.
    fn segoc_order(&mut self) {
        let tp = self.turn_player;
        let keys: Vec<Option<u8>> = self
            .spawned
            .iter()
            .map(|t| match t {
                Todo::Effect(c) => Some(match self.effect(c.card, c.trigger) {
                    Some(e) if c.trigger != Trigger::FollowUp && !e.no_chain => {
                        1 + if e.optional { 2 } else { 0 } + u8::from(c.player != tp)
                    }
                    _ => 0,
                }),
                _ => None,
            })
            .collect();
        let mut start = 0;
        while start < keys.len() {
            if keys[start].is_none() {
                start += 1;
                continue;
            }
            let end = (start..keys.len()).find(|&i| keys[i].is_none()).unwrap_or(keys.len());
            let mut run: Vec<(u8, Todo)> = keys[start..end].iter().map(|k| k.unwrap()).zip(self.spawned.drain(start..end)).collect();
            run.sort_by_key(|(k, _)| *k);
            for (i, (_, t)) in run.into_iter().enumerate() {
                self.spawned.insert(start + i, t);
            }
            start = end;
        }
    }

    /// A trigger starting a chain while a summon's response windows still
    /// wait behind the summon's other triggers: the chain answers that
    /// summon, as Simultaneous Effects Go On Chain builds it (King's Knight,
    /// Gravekeeper's Spy: Torrential Tribute is Chain Link 2). Its windows
    /// close; once the chain resolves the summon can't be answered.
    fn take_summon_window(&mut self) {
        if !self.chain.is_empty() {
            return;
        }
        let waiting = self.todo.iter().find_map(|t| match t {
            Todo::Effect(_) => None,
            Todo::Window { cause: c @ WindowCause::Summon(_), .. } => Some(Some(*c)),
            _ => Some(None),
        });
        if let Some(Some(c)) = waiting {
            self.chain_cause = Some(c);
            self.todo.retain(|t| !matches!(t, Todo::Window { cause, .. } if *cause == c));
        }
    }

    pub(super) fn advance(&mut self, ev: &mut Vec<Event>) {
        loop {
            if self.is_over() {
                self.todo.clear();
                return;
            }
            if self.window.is_some()
                || self.choosing.is_some()
                || self.calling.is_some()
                || self.declaring.is_some()
                || self.picking.is_some()
                || self.gambling.is_some()
                || self.replaying.is_some()
                || self.attack_picker.is_some()
                || self.forcing.is_some()
                || self.extra_summoner().is_some()
            {
                return;
            }
            // The last trigger that happened together is on the chain: the
            // opponent of its player answers first (ygopro's PointEvent).
            if self.building && !matches!(self.todo.front(), Some(Todo::Effect(_))) {
                self.building = false;
                if let Some(p) = self.chain.last().map(|l| l.player) {
                    self.offer(opponent(p), WindowCause::Chain, false, ev);
                    continue;
                }
            }
            let Some(t) = self.todo.pop_front() else {
                if self.chain.is_empty() && !self.happened.is_empty() {
                    self.process_happenings();
                    self.flush_spawned();
                    continue;
                }
                // An effect ended the Battle Phase (The Unhappy Maiden).
                if self.end_battle && self.chain.is_empty() {
                    self.end_battle = false;
                    if self.phase == Phase::Battle {
                        ev.push(Event::BattlePhaseEnded { player: self.turn_player });
                        self.enter_phase(Phase::Main2, ev);
                        self.flush_spawned();
                        continue;
                    }
                }
                // Neko Mane King: it becomes the End Phase.
                if self.skip_to_end == Some(self.turn) && self.chain.is_empty() {
                    self.skip_to_end = None;
                    if self.phase != Phase::End {
                        if self.phase == Phase::Battle {
                            self.end_battle_step();
                            ev.push(Event::BattlePhaseEnded { player: self.turn_player });
                        }
                        self.enter_phase(Phase::End, ev);
                        self.flush_spawned();
                        continue;
                    }
                }
                // Nothing going on: a watching effect whose time has come.
                if self.chain.is_empty() && self.summoning.is_none() && self.run_watch(ev) {
                    self.flush_spawned();
                    continue;
                }
                return;
            };
            match t {
                // Summon negation is offered only while the summon is still
                // pending, and only to a player who can negate it.
                Todo::Window { responder, cause: cause @ WindowCause::Summoning(_) } => {
                    if self.summoning.is_some() && !self.responses(responder, cause).is_empty() {
                        self.window = Some(Window { responder, cause, other_passed: false });
                    }
                }
                Todo::Window { responder, cause } => {
                    if self.wants_window(responder, cause) {
                        self.window = Some(Window { responder, cause, other_passed: false });
                    }
                }
                Todo::Effect(mut c) => {
                    // The trigger card moved within its pile (another
                    // effect took a card from before it in the GY).
                    if let (Some(r), Some(id)) = (c.trigger_card, c.trigger_id)
                        && self.card_at(r) != Some(id)
                    {
                        c.trigger_card = Some(self.relocate(r, id).unwrap_or(r));
                    }
                    // A card in the hand or Deck (Theinen the Great Sphinx):
                    // where it is now, if it's still there.
                    if matches!(c.trigger, Trigger::BothDestroyed { .. } | Trigger::Raised { .. } | Trigger::CounterNegated)
                        && self.card_at(c.source) != Some(c.card)
                    {
                        match self.relocate(c.source, c.card) {
                            Some(r) => c.source = r,
                            None => continue,
                        }
                    }
                    // A flip monster's effects under Royal Command, or an
                    // equip card's under The Emperor's Holiday.
                    if is_field(c.source.loc) && self.card_at(c.source) == Some(c.card) && self.effects_negated(c.source) {
                        continue;
                    }
                    let Some(eff) = self.effect(c.card, c.trigger) else { continue };
                    // Shield Breaker, amplified: the listed cards' summons.
                    if self.name_blocked(c.player, c.card, eff) || self.defense_summon_effect_barred(c.player, c.card, eff) {
                        continue;
                    }
                    // Monster Jammer: a monster's effect costs LP to activate.
                    let monster = self.card(c.card).is_some_and(|m| m.is_monster());
                    if monster && c.trigger != Trigger::FollowUp && !eff.no_chain && !self.activation_affordable(c.player, c.card, c.source) {
                        continue;
                    }
                    let opts = self.target_options(eff, c.player, c.source, self.pending_trigger_card(&c));
                    if opts.is_empty() {
                        // It can't be used: what happens instead ("or destroy
                        // this card").
                        self.decline(c, ev);
                        continue;
                    }
                    // No choice to make: activate it at once.
                    if opts.len() == 1 && opts[0].is_empty() && !eff.optional {
                        self.start_pending(c, &[], ev);
                        if c.trigger == Trigger::FollowUp {
                            self.flush_spawned();
                        }
                    } else {
                        self.choosing = Some(c);
                    }
                }
                Todo::DamageStart { attacker, card, target, defender } => {
                    self.start_damage_step(attacker, card, target, defender, ev);
                    self.flush_spawned();
                }
                Todo::DamageCalc { attacker, card, target, defender, flipped } => {
                    self.calculate_damage(attacker, card, target, defender, flipped, ev);
                    self.flush_spawned();
                }
                Todo::NormalDraw { player } => {
                    if !std::mem::take(&mut self.skip_draw) {
                        // Starving Library: more for the normal draw.
                        let more: usize = self
                            .statics()
                            .iter()
                            .map(|(o, _, s)| match s {
                                Static::ExtraDraw { count } if *o == player => *count,
                                _ => 0,
                            })
                            .sum();
                        // Ashen Droll, amplified: 1, whatever adds to it.
                        let more = if self.statics().iter().any(|(o, _, s)| *o == player && *s == Static::OnlyNormalDraw) { 0 } else { more };
                        for _ in 0..1 + more {
                            if self.result.is_none() {
                                self.draw_by(player, true, ev);
                            }
                        }
                    }
                    // Hino-Kagu-Tsuchi: after the draw.
                    self.run_later(LaterAt::OpponentsNextDraw, player, ev);
                    self.flush_spawned();
                }
                Todo::SummonDone { r, card, kind } => {
                    self.summoning = None;
                    // Skull Knight #2: the monsters Tributed for it.
                    for (p, t) in std::mem::take(&mut self.tributed_for) {
                        if kind == SummonKind::Normal
                            && self.card_at(r) == Some(card)
                            && let Some(i) = self.players[p].graveyard.iter().rposition(|&c| c == t)
                        {
                            self.spawn_trigger(CardRef::grave(p, i), t, Trigger::TributedForSummon, Some(r));
                        }
                    }
                    // Goblin Fan: destroyed before anything activates.
                    if kind == SummonKind::Flip
                        && self.card_at(r) == Some(card)
                        && self.statics().into_iter().any(|(o, src, s)| match s {
                            Static::DestroyFlipSummoned { filter } => self.matches(&filter, o, r, Some(src)),
                            _ => false,
                        })
                    {
                        self.destroy(r, ev);
                    }
                    if self.card_at(r) == Some(card) {
                        self.spawn_summon_window(r);
                        match kind {
                            SummonKind::Flip => {
                                self.spawn_trigger(r, card, Trigger::FlipSummoned, None);
                                self.spawn_flip(r, card);
                                self.spawn_position_trigger(r, card, Position::FaceDownDefense, Position::FaceUpAttack);
                            }
                            SummonKind::Normal => self.spawn_trigger(r, card, Trigger::NormalSummoned, None),
                            SummonKind::Special => self.spawn_trigger(r, card, Trigger::SpecialSummoned, None),
                        }
                        if self.field_card(r).is_some_and(|m| m.summoned_turn == Some(self.turn)) {
                            self.spawn_trigger(r, card, Trigger::Summoned, None);
                        }
                        if kind != SummonKind::Special {
                            self.spawn_summon_watchers(r);
                        }
                        if kind == SummonKind::Normal {
                            self.ast_on_normal_summon(r, card, ev);
                            self.spawn_watchers(Trigger::MonsterNormalSummoned, r);
                        }
                        if kind == SummonKind::Flip {
                            self.spawn_watchers(Trigger::MonsterFlipSummoned, r);
                        }
                        self.flush_spawned();
                    }
                }
            }
        }
    }

    /// A mandatory effect with its targets picked: it starts a chain (a
    /// follow-up resolves at once).
    pub(super) fn start_pending(&mut self, c: Pending, targets: &[CardRef], ev: &mut Vec<Event>) {
        let Some(eff) = self.effect(c.card, c.trigger).cloned() else { return };
        if c.trigger == Trigger::FollowUp {
            let chosen = eff.split(targets).into_iter().map(|(n, v)| (n.to_string(), v.to_vec())).collect();
            let mut ctx = Ctx { chosen, ..Ctx::new(c.player, c.card, Some(c.source)) };
            let before = self.effect_player.replace(c.player);
            // A cost paid at once (Insect Queen's Tribute to attack).
            ctx.paying = true;
            self.run_ops(&eff.cost, &mut ctx, ev);
            ctx.paying = false;
            self.run_ops(&eff.operation, &mut ctx, ev);
            self.effect_player = before;
            return;
        }
        // A continuous effect (EFFECT_TYPE_CONTINUOUS: a maintenance cost)
        // happens at once, with no chain.
        if eff.no_chain {
            let chosen = eff.split(targets).into_iter().map(|(n, v)| (n.to_string(), v.to_vec())).collect();
            let mut ctx = Ctx {
                chosen,
                trigger_card: c.trigger_card,
                event_count: c.event_count,
                ..Ctx::new(c.player, c.card, Some(c.source))
            };
            ctx.paying = true;
            self.run_ops(&eff.cost, &mut ctx, ev);
            ctx.paying = false;
            self.run_ops(&eff.operation, &mut ctx, ev);
            return;
        }
        self.take_summon_window();
        self.mark_used(c.player, c.card, c.trigger);
        self.ioc_note_activation(c.player);
        ev.push(Event::Activate { player: c.player, card: c.card, targets: targets.to_vec(), link: self.chain.len() + 1 });
        // Monster Jammer: a monster's effect costs LP to activate.
        let monster = self.card(c.card).is_some_and(|m| m.is_monster());
        let lp = if monster { self.activation_lp_cost(c.player, c.card, c.source) } else { 0 };
        if lp > 0 {
            self.pay_lp(c.player, lp, ev);
        }
        // "Once while face-up" triggers (Ameba, Griggle).
        if eff.once_while_face_up
            && c.source.loc == Location::Monster
            && let Some(m) = self.field_card_mut(c.source).filter(|m| m.card == c.card)
        {
            m.used_once = true;
        }
        // Who the targets are, before a cost moves anything.
        let targets: Vec<(CardRef, CardId)> = targets.iter().map(|&t| (t, self.card_at(t).unwrap_or_default())).collect();
        // Big Shield Gardna: it answers the Spell that targets it.
        let answers = (c.trigger == Trigger::TargetedBySpell).then(|| self.chain.len().checked_sub(1)).flatten();
        let mut cost_atk = 0;
        if !eff.cost.is_empty() {
            let refs: Vec<CardRef> = targets.iter().map(|(r, _)| *r).collect();
            let chosen = eff.split(&refs).into_iter().map(|(n, v)| (n.to_string(), v.to_vec())).collect();
            let mut ctx = Ctx { chosen, trigger_card: c.trigger_card, ..Ctx::new(c.player, c.card, Some(c.source)) };
            ctx.paying = true;
            self.run_ops(&eff.cost, &mut ctx, ev);
            ctx.paying = false;
            cost_atk = ctx.cost_atk;
        }
        self.chain.push(Link {
            player: c.player,
            source: c.source,
            card: c.card,
            trigger: c.trigger,
            targets,
            trigger_card: c.trigger_card,
            trigger_id: c.trigger_id,
            answers,
            negated: false,
            protects: Vec::new(),
            cost_atk,
            card_activation: false,
            call: None,
            declared: Vec::new(),
            event_count: c.event_count,
            forced: None,
            effect: self.effect_idx(c.card, c.trigger),
        });
        // Rogue sigil Solemn Relic.
        self.sigr_chained(ev);
        // Other triggers that happened with it go on the same chain first.
        if matches!(self.todo.front(), Some(Todo::Effect(_))) {
            self.building = true;
            return;
        }
        self.building = false;
        self.offer(opponent(c.player), WindowCause::Chain, false, ev);
    }

    /// The card `c`'s conditions are checked against. A trigger that
    /// happened still activates once its monster has left the field before
    /// it starts (Immortal Dark Magic's Normal Summon trigger, answered by
    /// Torrential Tribute): it is checked where the monster went. Its
    /// operations still see the empty zone, so they don't follow the card.
    pub(super) fn pending_trigger_card(&self, c: &Pending) -> Option<CardRef> {
        let (Some(r), Some(id)) = (c.trigger_card, c.trigger_id) else { return c.trigger_card };
        if !is_field(r.loc) || self.card_at(r) == Some(id) {
            return Some(r);
        }
        let went = [r.player, opponent(r.player)].into_iter().find_map(|p| {
            let pl = &self.players[p];
            [(Location::Grave, &pl.graveyard), (Location::Banished, &pl.banished), (Location::Hand, &pl.hand)]
                .into_iter()
                .find_map(|(loc, pile)| pile.iter().rposition(|&x| x == id).map(|i| CardRef::new(p, loc, i)))
        });
        Some(went.unwrap_or(r))
    }

    /// A triggered effect that wasn't used: its `if_declined` operations.
    pub(super) fn decline(&mut self, c: Pending, ev: &mut Vec<Event>) {
        let Some(eff) = self.effect(c.card, c.trigger).cloned() else { return };
        if eff.if_declined.is_empty() || (is_field(c.source.loc) && self.card_at(c.source) != Some(c.card)) {
            return;
        }
        let mut ctx = Ctx { trigger_card: c.trigger_card, ..Ctx::new(c.player, c.card, Some(c.source)) };
        self.run_ops(&eff.if_declined, &mut ctx, ev);
    }

    /// Give `responder` a window (or pass for them if they have nothing).
    pub(super) fn offer(&mut self, responder: PlayerId, cause: WindowCause, other_passed: bool, ev: &mut Vec<Event>) {
        self.rds_window(cause);
        self.window = Some(Window { responder, cause, other_passed });
        if !self.wants_window(responder, cause) {
            self.pass(ev);
        }
    }

    pub(super) fn pass(&mut self, ev: &mut Vec<Event>) {
        let Some(w) = self.window.take() else { return };
        if self.chain.is_empty() {
            return self.advance(ev);
        }
        if w.other_passed {
            self.resolve_chain(ev);
            return self.advance(ev);
        }
        self.offer(opponent(w.responder), WindowCause::Chain, true, ev);
    }

    /// A monster was summoned: each player may answer, turn player first.
    pub(super) fn spawn_summon_window(&mut self, r: CardRef) {
        self.ioc_on_summoned(r);
        self.tlm_on_summoned(r);
        self.rds_summon_window(r);
        let tp = self.turn_player;
        for p in [tp, opponent(tp)] {
            self.spawned.push(Todo::Window { responder: p, cause: WindowCause::Summon(r) });
        }
        // Normal or Special Summoned, not Flip Summoned (King Tiger Wanghu).
        if self.field_card(r).is_some_and(|m| m.special || !m.flipped) {
            // Face-up cards and sigils (Harpies' Hunting Ground too).
            for (w, card) in self.ioc_face_up_cards() {
                self.spawn_trigger(w, card, Trigger::NormalOrSpecialSummoned, Some(r));
            }
        }
    }

    /// `card` at `r` would be summoned: the summoning player, then their
    /// opponent, may negate it; if neither does, it succeeds.
    pub(super) fn spawn_summoning(&mut self, r: CardRef, card: CardId, kind: SummonKind) {
        self.summoning = Some((r, card));
        let cause = WindowCause::Summoning(r);
        self.spawned.push(Todo::Window { responder: r.player, cause });
        self.spawned.push(Todo::Window { responder: opponent(r.player), cause });
        self.spawned.push(Todo::SummonDone { r, card, kind });
    }

    /// A monster was Normal or Flip Summoned: the effects of face-up cards
    /// that answer it (Mysterious Puppeteer) wait to start, the turn
    /// player's first.
    /// `trigger` for every face-up card and sigil watching for it, turn
    /// player's first (`trigger_card`: the monster involved).
    pub(super) fn spawn_watchers(&mut self, trigger: Trigger, trigger_card: CardRef) {
        let tp = self.turn_player;
        for p in [tp, opponent(tp)] {
            let mut cards: Vec<(CardRef, CardId)> = (0..MONSTER_ZONES)
                .map(|z| CardRef::monster(p, z))
                .chain((0..SPELL_TRAP_ZONES).map(|z| CardRef::spell_trap(p, z)))
                .chain(std::iter::once(CardRef::field_zone(p)))
                .filter_map(|r| self.field_card(r).filter(|f| f.position.is_face_up()).map(|f| (r, f.card)))
                .collect();
            cards.extend(self.sigil_cards(p));
            for (r, card) in cards {
                if self.effect(card, trigger).is_some() {
                    self.spawn_trigger(r, card, trigger, Some(trigger_card));
                }
            }
        }
    }

    pub(super) fn spawn_summon_watchers(&mut self, summoned: CardRef) {
        let tp = self.turn_player;
        for p in [tp, opponent(tp)] {
            let zones: Vec<CardRef> = (0..MONSTER_ZONES)
                .map(|z| CardRef::monster(p, z))
                .chain((0..SPELL_TRAP_ZONES).map(|z| CardRef::spell_trap(p, z)))
                .chain(std::iter::once(CardRef::field_zone(p)))
                .collect();
            for r in zones {
                if let Some(f) = self.field_card(r).filter(|f| f.position.is_face_up()) {
                    let card = f.card;
                    self.spawn_trigger(r, card, Trigger::MonsterSummoned, Some(summoned));
                }
            }
            for (r, card) in self.sigil_cards(p) {
                self.spawn_trigger(r, card, Trigger::MonsterSummoned, Some(summoned));
            }
        }
    }

    /// Patrician of Darkness: an attack on a monster, with more than one to
    /// choose from, waits for the opponent to choose which (like ygopro,
    /// where the turn player chooses the attacker and whether to attack
    /// directly, and the Patrician's controller the monster).
    pub(super) fn pick_attack_target(&mut self, attacker: usize, target: AttackTarget) -> bool {
        let tp = self.turn_player;
        let chooses = self.any_static(|owner, _, s| *s == Static::ChoosesAttackTargets && owner != tp);
        let monsters = self.attack_targets(attacker).into_iter().filter(|t| matches!(t, AttackTarget::Monster(_))).count();
        if chooses && matches!(target, AttackTarget::Monster(_)) && monsters > 1 {
            self.attack_picker = Some(attacker);
            return true;
        }
        false
    }

    /// The flipped monster's flip effect, if it has one (none while flip
    /// effects are negated: Fiend Skull Dragon, even once it left the
    /// field).
    pub(super) fn spawn_flip(&mut self, r: CardRef, card: CardId) {
        self.ast_on_flip(r, card);
        self.sigc_flipped(r);
        if self.raw_statics().iter().any(|(_, _, s)| *s == Static::NegateFlipEffects) {
            return;
        }
        self.spawn_trigger(r, card, Trigger::Flip, None);
    }

    /// `card`'s effect with `trigger`, if it has one, waits to start.
    pub(super) fn spawn_trigger(&mut self, r: CardRef, card: CardId, trigger: Trigger, trigger_card: Option<CardRef>) {
        // Guardian Baou: a monster it destroyed by battle has no effects.
        if self.dcr.silencing && r.loc == Location::Grave {
            return;
        }
        let from_ok = self.effect(card, trigger).is_some_and(|e| e.from.is_none_or(|z| zone_of(r.loc) == z || e.also_from == Some(zone_of(r.loc))));
        // Dark Ruler Ha Des: a monster destroyed by battle with its effects
        // negated.
        let killed = matches!(
            trigger,
            Trigger::Flip
                | Trigger::SentToGrave
                | Trigger::LeftFieldToGrave
                | Trigger::Destroyed
                | Trigger::DestroyedByBattle
                | Trigger::FlippedToGrave
        ) && self.battle_negated.iter().any(|&(p, c, t)| p == r.player && c == card && t == self.turn);
        if from_ok && !killed && !self.negated_at(r) {
            let event_player = self.effect(card, trigger).is_some_and(|e| e.event_player);
            let player = trigger_card.filter(|_| event_player).map_or(r.player, |t| t.player);
            self.spawned.push(Todo::Effect(Pending {
                player,
                source: r,
                card,
                trigger,
                trigger_card,
                trigger_id: trigger_card.and_then(|r| self.card_at(r)),
                event_count: 0,
            }));
        }
    }

    /// A monster changed control (Ameba, Griggle): its effect, unless it
    /// was already used while face-up.
    pub(super) fn spawn_control_changed(&mut self, r: CardRef, card: CardId) {
        let once = self.effect(card, Trigger::ControlChanged).is_some_and(|e| e.once_while_face_up);
        let up = self.field_card(r).is_some_and(|m| m.position.is_face_up());
        if up && !(once && self.field_card(r).is_some_and(|m| m.used_once)) {
            self.spawn_trigger(r, card, Trigger::ControlChanged, None);
        }
    }

    /// Effects of a monster changing from Defense to Attack Position, or
    /// from Attack to face-up Defense Position.
    pub(super) fn spawn_position_trigger(&mut self, r: CardRef, card: CardId, from: Position, to: Position) {
        self.rds_position_changed(r, from, to);
        if !from.is_attack() && to.is_attack() {
            self.spawn_trigger(r, card, Trigger::ToAttack, None);
        } else if from.is_attack() && to == Position::FaceUpDefense {
            self.spawn_trigger(r, card, Trigger::ToDefense, None);
        }
    }
}
