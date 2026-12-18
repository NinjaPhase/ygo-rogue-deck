//! Turns and phases: Draw, Standby, Battle and End Phase upkeep.

use super::*;

impl Duel {
    pub(super) fn start_turn(&mut self, player: PlayerId, ev: &mut Vec<Event>) {
        // Final Countdown: the turns have passed.
        if self.countdown_over(ev) {
            return;
        }
        let mut player = player;
        // Gamble: the turn is skipped (it still counts).
        if std::mem::take(&mut self.players[player].skip_turn) {
            self.turn += 1;
            ev.push(Event::TurnSkipped { player });
            player = opponent(player);
        }
        self.turn += 1;
        self.turn_player = player;
        self.end_battle = false;
        // Life Absorbing Machine: what was paid in the player's last turn.
        let paid = std::mem::take(&mut self.players[player].lp_paid);
        self.players[player].lp_paid_last = paid;
        let turn = self.turn;
        self.battle_negated.retain(|&(.., t)| t == turn);
        self.battle_watches.retain(|w| w.0 == turn);
        // Great Long Nose: a skipped Battle Phase is not conducted.
        if let Some(i) = self.players[player].skip_phases.iter().position(|&p| p == Phase::Battle) {
            self.players[player].skip_phases.remove(i);
            self.no_bp_turn[player] = Some(turn);
        }
        self.attack_shields.retain(|&(t, ..)| t == turn);
        for p in &mut self.players {
            p.normal_summoned_this_turn = false;
            p.extra_normal_used = false;
            p.locked_names.clear();
            p.battle_phases = 0;
            p.attacks_declared = 0;
            p.hand_shown = false;
            p.used_names.clear();
            p.given_up.clear();
            let turn = self.turn;
            for m in p.monsters.iter_mut().flatten() {
                m.doubled = false;
                m.attacked_this_turn = false;
                m.attacks = 0;
                m.battle_kills.clear();
                m.attacked_cards.clear();
                m.attack_kills.clear();
                m.position_changed_this_turn = false;
                m.boosts.retain(|b| b.until.is_none_or(|u| u >= turn));
                m.swapped = false;
            }
        }
        ev.push(Event::TurnStart { turn: self.turn, player });
        self.enter_phase(Phase::Draw, ev);
    }

    pub(super) fn enter_phase(&mut self, phase: Phase, ev: &mut Vec<Event>) {
        let left_battle = self.phase == Phase::Battle && phase != Phase::Battle;
        self.phase = phase;
        // Fairy Box's ATK 0 lasts until the end of the Battle Phase.
        if phase != Phase::Battle {
            for m in self.players.iter_mut().flat_map(|p| p.monsters.iter_mut().flatten()) {
                m.zero_atk_bp = false;
            }
        }
        self.phase_actions = 0;
        let tp = self.turn_player;
        ev.push(Event::PhaseChanged { player: tp, phase });
        // Rogue sigil Thousand-Hand Rite: Ritual Monsters back in a Deck.
        if phase == Phase::Draw {
            self.ss_rituals_to_extra();
        }
        if left_battle {
            self.end_of_battle(ev);
        }
        // Time Seal, Solomon's Lawbook.
        let skipped = match self.players[tp].skip_phases.iter().position(|&p| p == phase) {
            Some(i) => {
                self.players[tp].skip_phases.remove(i);
                true
            }
            None => false,
        };
        // Timeater: a skipped Main Phase 1 goes on to the Battle Phase.
        if skipped && phase == Phase::Main1 {
            let next = if self.turn == 1 || self.no_battle_phase(tp) { Phase::End } else { Phase::Battle };
            return self.enter_phase(next, ev);
        }
        match phase {
            _ if skipped => {}
            // The player going first skips their first draw.
            Phase::Draw if self.turn > 1 => self.draw_phase(tp, ev),
            Phase::Standby => self.standby(tp, ev),
            Phase::Battle => {
                // A second Battle Phase (Weather Report): monsters can
                // attack again, as ygopro resets their attack counts.
                let p = &mut self.players[tp];
                p.battle_phases += 1;
                if p.battle_phases > 1 {
                    for m in p.monsters.iter_mut().flatten() {
                        m.attacked_this_turn = false;
                        m.attacks = 0;
                    }
                }
                // Sigils at the start of their owner's opponent's Battle
                // Phase (Gaia's Bulwark).
                for (r, card) in self.sigil_cards(opponent(tp)) {
                    self.spawn_trigger(r, card, Trigger::OpponentBattleStart, None);
                }
            }
            Phase::End => {
                self.count_end_phase(tp, ev);
                self.end_phase_effects(ev);
                self.run_later(LaterAt::EndPhase, tp, ev);
                self.run_later(LaterAt::OpponentsNextEnd, tp, ev);
                self.run_later(LaterAt::NextEnd, tp, ev);
                self.run_later(LaterAt::OwnEnd, tp, ev);
                self.spawn_end_phase();
                self.sod_end_phase(ev);
            }
            _ => {}
        }
        // The opponent may answer in each phase but the Main Phases, as in
        // ygopro (Thunder of Ruler in the Standby Phase; in the Draw Phase,
        // after the draw). The window is only shown if they have something.
        if matches!(phase, Phase::Draw | Phase::Standby | Phase::Battle | Phase::End) {
            self.spawned.push(Todo::Window { responder: opponent(tp), cause: WindowCause::Phase(phase) });
        }
    }

    /// The Battle Phase ended: Magical Hats' cards go, and end-of-battle
    /// effects wait to start.
    pub(super) fn end_of_battle(&mut self, ev: &mut Vec<Event>) {
        for m in self.players.iter_mut().flat_map(|p| p.monsters.iter_mut().flatten()) {
            m.boosts.retain(|b| !b.battle_phase);
        }
        let tp = self.turn_player;
        self.run_later(LaterAt::EndBattlePhase, tp, ev);
        for p in 0..2 {
            for z in 0..MONSTER_ZONES {
                if self.players[p].monsters[z].as_ref().is_some_and(|m| m.doom_battle) {
                    self.destroy_monster(p, z, ev);
                }
            }
        }
        for p in [tp, opponent(tp)] {
            for z in 0..MONSTER_ZONES {
                let r = CardRef::monster(p, z);
                if let Some(m) = self.field_card(r).filter(|m| m.position.is_face_up()) {
                    let card = m.card;
                    self.spawn_trigger(r, card, Trigger::EndOfBattle, None);
                }
            }
            // Used from the GY (Helpoemer).
            for i in 0..self.players[p].graveyard.len() {
                let card = self.players[p].graveyard[i];
                if self.effect(card, Trigger::EndOfBattle).is_some_and(|e| e.from == Some(Zone::Grave)) {
                    self.spawn_trigger(CardRef::grave(p, i), card, Trigger::EndOfBattle, None);
                }
            }
        }
    }

    /// The turn player's Standby Phase: cards count it, and their Standby
    /// effects wait to start.
    pub(super) fn standby(&mut self, tp: PlayerId, ev: &mut Vec<Event>) {
        self.run_later(LaterAt::NextStandby, tp, ev);
        self.fet_count_standby(tp, ev);
        // Cards banished for a while come back.
        let mut back = Vec::new();
        self.returns.retain_mut(|r| {
            if r.of != tp {
                return true;
            }
            r.left = r.left.saturating_sub(1);
            if r.left == 0 {
                back.push(*r);
                false
            } else {
                true
            }
        });
        self.refresh_locks();
        for r in back {
            let pile = &mut self.players[r.owner].banished;
            let Some(i) = pile.iter().rposition(|&c| c == r.card) else { continue };
            pile.remove(i);
            match r.zone {
                Some((q, z, position)) if self.players[q].monsters[z].is_none() => {
                    let mut fc = FieldCard::new(r.card, position, self.turn);
                    fc.owner = (q != r.owner).then_some(r.owner);
                    self.players[q].monsters[z] = Some(fc);
                    ev.push(Event::SpecialSummon { player: q, card: r.card, zone: z });
                }
                Some(_) => {
                    self.put_in_grave(r.owner, r.card, false, CardRef::new(r.owner, Location::Banished, i), ev);
                    ev.push(Event::SentToGrave { player: r.owner, card: r.card });
                }
                None => self.put_in_hand(r.owner, r.card, true, ev),
            }
        }
        // Effects of face-up cards in either player's Standby Phase.
        for p in [tp, opponent(tp)] {
            let zones: Vec<CardRef> = (0..MONSTER_ZONES)
                .map(|z| CardRef::monster(p, z))
                .chain((0..SPELL_TRAP_ZONES).map(|z| CardRef::spell_trap(p, z)))
                .collect();
            for r in zones {
                if let Some(f) = self.field_card(r).filter(|f| f.position.is_face_up()) {
                    let card = f.card;
                    self.spawn_trigger(r, card, Trigger::AnyStandby, None);
                }
            }
        }
        for z in 0..MONSTER_ZONES {
            let r = CardRef::monster(tp, z);
            let Some(m) = self.field_card(r).filter(|m| m.position.is_face_up()) else { continue };
            let card = m.card;
            // Boosts that grow each Standby Phase.
            let mut count = None;
            for s in self.own_statics(r) {
                if let Static::Boost { needs, grows, grow_max, after_flip, .. } = s
                    && grows != 0
                {
                    let ok = needs.as_ref().is_none_or(|f| !self.candidates(f, tp, Some(r)).is_empty())
                        && (!after_flip || m.flipped);
                    count = Some(if ok { (m.counter + 1).min(grow_max) } else if needs.is_some() { 0 } else { m.counter });
                }
            }
            if let Some(n) = count {
                self.players[tp].monsters[z].as_mut().expect("checked").counter = n;
            }
            self.spawn_trigger(r, card, Trigger::Standby, None);
        }
        for z in 0..SPELL_TRAP_ZONES {
            let r = CardRef::spell_trap(tp, z);
            let counts = self.own_statics(r).contains(&Static::CountsStandbys);
            let Some(st) = self.players[tp].spell_traps[z].as_mut() else { continue };
            if !st.position.is_face_up() {
                continue;
            }
            // Equip cards count their controller's Standby Phases.
            if st.equipped_to.is_some() || counts {
                st.counter += 1;
            }
            let card = st.card;
            self.spawn_trigger(r, card, Trigger::Standby, None);
        }
        // Sigils: their owner's Standby Phase, the opponent's, and either.
        for (r, card) in self.sigil_cards(tp) {
            self.spawn_trigger(r, card, Trigger::Standby, None);
        }
        for p in [tp, opponent(tp)] {
            for (r, card) in self.sigil_cards(p) {
                self.spawn_trigger(r, card, Trigger::AnyStandby, None);
            }
        }
        for (r, card) in self.sigil_cards(opponent(tp)) {
            self.spawn_trigger(r, card, Trigger::OpponentStandby, None);
        }
        // Effects used from the GY (Darklord Marie).
        for i in 0..self.players[tp].graveyard.len() {
            let card = self.players[tp].graveyard[i];
            if self.effect(card, Trigger::Standby).is_some_and(|e| e.from == Some(Zone::Grave)) {
                self.spawn_trigger(CardRef::grave(tp, i), card, Trigger::Standby, None);
            }
        }
        // The opponent's face-up cards (Aqua Spirit, Snatch Steal).
        let op = opponent(tp);
        let zones = (0..MONSTER_ZONES)
            .map(|z| CardRef::monster(op, z))
            .chain((0..SPELL_TRAP_ZONES).map(|z| CardRef::spell_trap(op, z)));
        for r in zones {
            if let Some(m) = self.field_card(r).filter(|m| m.position.is_face_up()) {
                let card = m.card;
                self.spawn_trigger(r, card, Trigger::OpponentStandby, None);
            }
        }
    }

    /// End Phase effects of face-up cards (turn player's first) and of cards
    /// in the GY used from there.
    pub(super) fn spawn_end_phase(&mut self) {
        for p in [self.turn_player, opponent(self.turn_player)] {
            let field = (0..MONSTER_ZONES)
                .map(|z| CardRef::monster(p, z))
                .chain((0..SPELL_TRAP_ZONES).map(|z| CardRef::spell_trap(p, z)))
                .chain(std::iter::once(CardRef::field_zone(p)));
            for r in field.collect::<Vec<_>>() {
                if let Some(fc) = self.field_card(r).filter(|f| f.position.is_face_up()) {
                    let card = fc.card;
                    if self.effect(card, Trigger::EndPhase).is_some_and(|e| e.from != Some(Zone::Grave)) {
                        self.spawn_trigger(r, card, Trigger::EndPhase, None);
                    }
                }
            }
            for (r, card) in self.sigil_cards(p) {
                self.spawn_trigger(r, card, Trigger::EndPhase, None);
            }
            for i in 0..self.players[p].graveyard.len() {
                let card = self.players[p].graveyard[i];
                if self.effect(card, Trigger::EndPhase).is_some_and(|e| e.from == Some(Zone::Grave)) {
                    self.spawn_trigger(CardRef::grave(p, i), card, Trigger::EndPhase, None);
                }
            }
        }
    }

    /// The first `Operation::Watch` of this turn whose conditions hold runs
    /// (once); the others of past turns are dropped.
    pub(super) fn run_watch(&mut self, ev: &mut Vec<Event>) -> bool {
        let turn = self.turn;
        self.watches.retain(|w| w.turn == turn);
        let ready = self.watches.iter().position(|w| {
            let this = w.source.and_then(|r| self.relocate(r, w.card));
            w.cond.iter().all(|c| self.condition_holds(c, w.player, this, None, &[]))
        });
        let Some(i) = ready else { return false };
        let w = self.watches.remove(i);
        let this = w.source.and_then(|r| self.relocate(r, w.card));
        let mut ctx = Ctx::new(w.player, w.card, this);
        self.run_ops(&w.then, &mut ctx, ev);
        true
    }

    /// Delayed operations due now: `at` the End Phase of this turn, or the
    /// Standby Phase of `tp` after the turn they were set up.
    pub(super) fn run_later(&mut self, at: LaterAt, tp: PlayerId, ev: &mut Vec<Event>) {
        let turn = self.turn;
        let due = |l: &LaterOp| {
            l.at == at
                && match at {
                    LaterAt::EndPhase | LaterAt::EndBattlePhase => l.turn == turn,
                    LaterAt::NextStandby | LaterAt::NextDraw | LaterAt::NextEnd => l.player == tp && l.turn < turn,
                    LaterAt::OpponentsNextDraw | LaterAt::OpponentsNextEnd => l.player != tp && l.turn < turn,
                    // Set up during this End Phase, after it ran: waits a turn.
                    LaterAt::OwnEnd => l.player == tp && l.turn <= turn,
                }
        };
        let (now, keep): (Vec<LaterOp>, Vec<LaterOp>) = std::mem::take(&mut self.later).into_iter().partition(due);
        self.later = keep;
        for l in now {
            let chosen = l
                .chosen
                .iter()
                .map(|(n, v)| (n.clone(), v.iter().filter_map(|&(r, id)| self.relocate(r, id)).collect()))
                .collect();
            let this = l.this.and_then(|r| self.relocate(r, l.card));
            let mut ctx = Ctx { chosen, last_ids: l.last.clone(), ..Ctx::new(l.player, l.card, this) };
            self.run_ops(&l.ops, &mut ctx, ev);
        }
    }

    /// Where `id`, last seen at `r`, is now: there, or elsewhere in the same
    /// hand, GY or banished pile.
    pub(super) fn relocate(&self, r: CardRef, id: CardId) -> Option<CardRef> {
        if self.card_at(r) == Some(id) {
            return Some(r);
        }
        let pl = &self.players[r.player];
        let pile = match r.loc {
            Location::Hand => &pl.hand,
            Location::Grave => &pl.graveyard,
            Location::Banished => &pl.banished,
            Location::Deck => &pl.deck,
            _ => return None,
        };
        pile.iter().rposition(|&c| c == id).map(|i| CardRef::new(r.player, r.loc, i))
    }

    /// Lasting cards count `tp`'s End Phase; those whose time is up go.
    pub(super) fn count_end_phase(&mut self, tp: PlayerId, ev: &mut Vec<Event>) {
        for p in 0..2 {
            for z in 0..SPELL_TRAP_ZONES {
                let Some(st) = &self.players[p].spell_traps[z] else { continue };
                let Some(lasts) = self.card(st.card).and_then(|c| c.effects.iter().find_map(|e| e.lasts)) else {
                    continue;
                };
                if lasts.standby || !st.position.is_face_up() || !players_for(lasts.of, p).contains(&tp) {
                    continue;
                }
                let st = self.players[p].spell_traps[z].as_mut().expect("checked");
                st.counter += 1;
                if st.counter >= lasts.end_phases {
                    self.destroy_spell_trap(p, z, ev);
                }
            }
        }
    }

    /// Monsters doomed for this End Phase are destroyed; borrowed monsters
    /// go back to their owners.
    pub(super) fn end_phase_effects(&mut self, ev: &mut Vec<Event>) {
        // Infinite Dismissal.
        let dismiss: Vec<(PlayerId, CardRef, CardFilter)> = self
            .statics()
            .into_iter()
            .filter_map(|(owner, src, s)| match s {
                Static::EndPhaseDestroy { filter } => Some((owner, src, *filter)),
                _ => None,
            })
            .collect();
        for p in 0..2 {
            for z in 0..MONSTER_ZONES {
                let r = CardRef::monster(p, z);
                let Some(m) = self.field_card(r) else { continue };
                let dismissed = m.summoned_turn == Some(self.turn)
                    && m.position.is_face_up()
                    && dismiss.iter().any(|(owner, src, f)| self.matches(f, *owner, r, Some(*src)));
                if m.doom_turn != Some(self.turn) && !dismissed {
                    continue;
                }
                // Ekibyo Drakmord goes back to its owner's hand.
                if let Some(eq_id) = m.doom_equip
                    && let Some((_, er)) = self.equips_of(r).into_iter().find(|&(id, _)| id == eq_id)
                    && let Some(st) = self.players[er.player].spell_traps[er.idx].take()
                {
                    self.put_in_hand(er.player, st.card, false, ev);
                }
                self.destroy_monster(p, z, ev);
            }
        }
        // Magical Scientist: monsters that go back at the end of the turn.
        for p in 0..2 {
            for z in 0..MONSTER_ZONES {
                let r = CardRef::monster(p, z);
                if self.field_card(r).is_some_and(|m| m.return_turn == Some(self.turn))
                    && let Some((card, _, owner)) = self.take(r, ev)
                {
                    self.put_in_hand(owner, card, false, ev);
                }
            }
        }
        // Graverobber: borrowed cards still in hand go to their owner's GY.
        for p in 0..2 {
            for card in std::mem::take(&mut self.players[p].borrowed) {
                if let Some(i) = self.players[p].hand.iter().rposition(|&c| c == card) {
                    self.players[p].hand.remove(i);
                    self.put_in_grave(opponent(p), card, false, CardRef::hand(p, i), ev);
                    ev.push(Event::SentToGrave { player: opponent(p), card });
                }
            }
        }
        for p in 0..2 {
            for z in 0..MONSTER_ZONES {
                let Some(m) = self.players[p].monsters[z].as_ref() else { continue };
                if !m.borrowed {
                    continue;
                }
                let owner = m.owner.unwrap_or(p);
                if self.players[owner].free_monster_zone().is_some() {
                    self.move_control(CardRef::monster(p, z), owner, false, ev);
                } else {
                    self.destroy_monster(p, z, ev);
                }
            }
        }
        // Spirit monsters Normal Summoned or flipped face-up this turn
        // return to the hand (unless Spiritual Energy Settle Machine; an
        // Equip Spell with it, Mirror of Yata, keeps only the one it equips).
        let is_equip = |r: CardRef| self.card_at(r).and_then(|id| self.card(id)).is_some_and(|c| c.subtypes.contains(&Subtype::Equip));
        let all_stay = self.any_static(|_, r, s| *s == Static::SpiritsStay && !is_equip(r));
        if !all_stay {
            let turn = self.turn;
            for p in 0..2 {
                for z in 0..MONSTER_ZONES {
                    let r = CardRef::monster(p, z);
                    let Some(m) = self.field_card(r) else { continue };
                    let spirit = self.card(m.card).is_some_and(|c| c.subtypes.contains(&Subtype::Spirit));
                    let this_turn = m.summoned_turn == Some(turn) || m.flipped_turn == Some(turn);
                    // Good Spirits: its own effect asks which return.
                    let mirrored = self.equips_of(r).into_iter().any(|(_, er)| self.own_statics(er).contains(&Static::SpiritsStay));
                    let stays = mirrored || self.sigr_spirits_may_stay(p);
                    if spirit && this_turn && m.position.is_face_up() && !self.effects_negated(r) && !stays {
                        self.bounce(r, ev);
                    }
                }
            }
        }
    }

    /// The Draw Phase: what happens before the draw (Maharaghi, Freed), then
    /// the normal draw.
    pub(super) fn draw_phase(&mut self, tp: PlayerId, ev: &mut Vec<Event>) {
        self.skip_draw = false;
        self.run_later(LaterAt::NextDraw, tp, ev);
        let zones: Vec<CardRef> = (0..MONSTER_ZONES)
            .map(|z| CardRef::monster(tp, z))
            .chain((0..SPELL_TRAP_ZONES).map(|z| CardRef::spell_trap(tp, z)))
            .collect();
        for r in zones {
            if let Some(f) = self.field_card(r).filter(|f| f.position.is_face_up()) {
                let card = f.card;
                self.spawn_trigger(r, card, Trigger::BeforeDraw, None);
            }
        }
        for (r, card) in self.sigil_cards(tp) {
            self.spawn_trigger(r, card, Trigger::BeforeDraw, None);
        }
        self.spawned.push(Todo::NormalDraw { player: tp });
    }

    pub(super) fn draw(&mut self, player: PlayerId, ev: &mut Vec<Event>) {
        self.draw_by(player, false, ev);
    }

    /// Draw a card: `rule`, the Draw Phase's normal draw (or the opening
    /// hand), else by a card effect.
    pub(super) fn draw_by(&mut self, player: PlayerId, rule: bool, ev: &mut Vec<Event>) {
        // Ashen Droll, amplified: only the normal draw.
        let only_normal = !rule && self.holds(player, |s| *s == Static::OnlyNormalDraw);
        if (!rule && self.ast_draw_blocked(player)) || self.fet_draw_blocked(player) || only_normal {
            return;
        }
        match self.players[player].deck.pop() {
            Some(card) => {
                self.players[player].hand.push(card);
                ev.push(Event::Draw { player, card });
                if self.turn > 0 {
                    self.happen(EventKind::Draw, player, None);
                    let at = CardRef::hand(player, self.players[player].hand.len() - 1);
                    self.happen(EventKind::DrewCard, player, Some(at));
                    if !rule {
                        self.sod_effect_draw(player);
                        self.happen(EventKind::DrawOutside, player, None);
                    } else {
                        let at = CardRef::hand(player, self.players[player].hand.len() - 1);
                        self.happen(EventKind::NormalDraw, player, Some(at));
                    }
                }
                // A card put face-up into the Deck (Parasite Paracide).
                if let Some(i) = self.players[player].planted.iter().position(|&c| c == card) {
                    self.players[player].planted.remove(i);
                    let at = CardRef::hand(player, self.players[player].hand.len() - 1);
                    self.spawn_trigger(at, card, Trigger::Drawn, None);
                }
                let at = CardRef::hand(player, self.players[player].hand.len() - 1);
                self.fet_drew(player, at, ev);
                self.check_hand_wins(player, ev);
            }
            None => self.finish(DuelResult::Win { winner: opponent(player), reason: WinReason::DeckOut }, ev),
        }
    }

    /// `player`'s hand size limit now, if they have one (Infinite Cards
    /// lifts it; Hieroglyph Lithograph, Deep Pockets, Hand Limiter and
    /// Enervating Mist move it).
    pub fn hand_limit_of(&self, player: PlayerId) -> Option<usize> {
        if self.any_static(|_, _, s| *s == Static::NoHandLimit) {
            return None;
        }
        let limit = self.players[player].hand_limit.unwrap_or(HAND_LIMIT) + self.sigr_hand_limit_up(player);
        Some(self.sod_hand_limit(player).map_or(limit, |l| l.min(limit)))
    }

    /// The turn is ending: a player over their hand size limit chooses the
    /// cards to discard down to it. Whether they must (the pick is asked).
    pub(super) fn start_hand_limit_discard(&mut self, player: PlayerId) -> bool {
        let Some(limit) = self.hand_limit_of(player) else { return false };
        let held = self.players[player].hand.len();
        if held <= limit {
            return false;
        }
        let excess = held - limit;
        let cards = if excess == 1 { "1 card".to_string() } else { format!("{excess} cards") };
        self.picking = Some(Picking {
            player,
            card: 0,
            name: String::new(),
            prompt: format!("Discard {cards} to end your turn"),
            good: false,
            options: (0..held).map(|i| CardRef::hand(player, i)).collect(),
            up_to: false,
            min: excess,
            max: excess,
            hand_limit: true,
            picked: Vec::new(),
        });
        true
    }

    /// A card was picked for the hand size limit discard: once all are,
    /// they go to the GY together and the turn ends.
    pub(super) fn hand_limit_pick(&mut self, mut p: Picking, card: CardRef, ev: &mut Vec<Event>) {
        p.options.retain(|&r| r != card);
        p.picked.push(card);
        p.min = p.min.saturating_sub(1);
        p.max = p.max.saturating_sub(1);
        if p.max > 0 && !p.options.is_empty() {
            self.picking = Some(p);
            return;
        }
        let player = p.player;
        let mut picked = p.picked;
        // Highest index first: the ones still to go keep theirs.
        picked.sort_by_key(|r| std::cmp::Reverse(r.idx));
        for r in picked {
            if r.idx >= self.players[player].hand.len() {
                continue;
            }
            let card = self.players[player].hand.remove(r.idx);
            self.put_in_grave(player, card, false, r, ev);
            ev.push(Event::Discard { player, card });
            self.happen(EventKind::Discard, player, None);
        }
        self.end_turn(player, ev);
    }

    /// The turn player's turn is over: the next one starts (or the turn
    /// limit ends the Duel).
    pub(super) fn end_turn(&mut self, tp: PlayerId, ev: &mut Vec<Event>) {
        let next_turn = self.turn + 1;
        if self.cfg.max_turns.is_some_and(|m| next_turn > m) {
            let result = match self.players[0].lp.cmp(&self.players[1].lp) {
                Ordering::Greater => DuelResult::Win { winner: 0, reason: WinReason::TurnLimit },
                Ordering::Less => DuelResult::Win { winner: 1, reason: WinReason::TurnLimit },
                Ordering::Equal => DuelResult::Draw,
            };
            self.finish(result, ev);
        } else {
            self.start_turn(opponent(tp), ev);
        }
    }

    /// The hand size limit discard being asked: (the limit, cards held).
    pub fn hand_limit_discard(&self) -> Option<(usize, usize)> {
        let p = self.picking.as_ref().filter(|p| p.hand_limit)?;
        let held = self.players[p.player].hand.len();
        Some((held - p.picked.len() - p.max, held))
    }
}
