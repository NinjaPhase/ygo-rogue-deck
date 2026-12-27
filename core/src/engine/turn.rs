//! Turns and phases: drawing, the hand size limit, and lasting cards
//! counting their End Phases.

use super::*;
use crate::script::op::rule;

impl Duel {
    /// `player`'s turn starts, in its Draw Phase.
    pub(super) fn start_turn(&mut self, player: PlayerId, ev: &mut Vec<Event>) {
        self.turn += 1;
        self.turn_player = player;
        // "For the rest of this turn", "once per turn": a new turn.
        self.used_this_turn.clear();
        self.name_locks.clear();
        self.happenings.clear();
        self.happenings_open = 0;
        self.grave_log.clear();
        self.left_races.clear();
        let turn = self.turn;
        self.lasting.fell.clear();
        self.lasting.sigils.summons.clear();
        self.lasting.attacked.clear();
        self.lasting.end_seen.clear();
        self.lasting.unsummoned.clear();
        self.lasting.no_spells.retain(|&(_, until)| until >= turn);
        self.turn_grants.clear();
        self.hand_traps.clear();
        self.registered.clear();
        self.struggles.clear();
        self.struggle_marks.clear();
        self.lasting.new_turn(self.turn);
        for p in &mut self.players {
            p.normal_summoned_this_turn = false;
            p.summoned_this_turn = false;
            for m in p.monsters.iter_mut().flatten() {
                m.attacked_this_turn = false;
                m.attacks_this_turn = 0;
                m.attacked_targets.clear();
                m.position_changed_this_turn = false;
            }
        }
        ev.push(Event::TurnStart { turn: self.turn, player });
        self.enter_phase(Phase::Draw, ev);
    }

    /// The turn player enters `phase`.
    pub(super) fn enter_phase(&mut self, phase: Phase, ev: &mut Vec<Event>) {
        let tp = self.turn_player;
        if phase == Phase::Battle {
            self.bp_attacker = None;
            self.union_attack_totals();
        }
        if phase == Phase::End || phase == Phase::Main2 {
            let turn = self.turn;
            self.union_attacks.retain(|u| u.2 >= turn);
        }
        // Vampire Lord, Mucus Yolk: this Standby Phase was the one.
        if self.phase == Phase::Standby && phase != Phase::Standby {
            let turn = self.turn;
            self.avenged.retain(|a| a.owner != tp || a.in_standby == Some(turn));
            self.spell_sent.retain(|a| a.owner != tp || a.in_standby == Some(turn));
            self.effect_destroyed.retain(|a| a.owner != tp || a.in_standby == Some(turn));
            for m in self.players[tp].monsters.iter_mut().flatten() {
                m.dealt_damage = m.dealt_damage.filter(|&t| t >= turn);
                m.dealt_direct_damage = m.dealt_direct_damage.filter(|&t| t >= turn);
            }
        }
        // Penalty Game!: that Draw Phase is over.
        if self.phase == Phase::Draw && phase != Phase::Draw && self.draw_locks[tp].is_some_and(|t| t < self.turn) {
            self.draw_locks[tp] = None;
        }
        // Reckless Greed.
        if phase == Phase::Draw && self.skip_draws[tp] > 0 {
            self.skip_draws[tp] -= 1;
            if !self.skips.contains(&(tp, phase)) {
                self.skips.push((tp, phase));
            }
        }
        // Skipped (Time Seal, Solomon's Lawbook): on to the next.
        if let Some(i) = self.skips.iter().position(|&s| s == (tp, phase))
            && let Some(next) = phase.next()
        {
            self.skips.remove(i);
            // A skipped Draw Phase: what was due at its start isn't
            // applied (Maharaghi).
            if phase == Phase::Draw {
                let turn = self.turn;
                self.laters.retain(|l| !(l.draw && l.whose == tp && turn > l.turn));
            }
            ev.push(Event::PhaseSkipped { player: tp, phase });
            return self.enter_phase(next, ev);
        }
        // The Battle Phase ends (Vampire Baby, Goblin Attack Force).
        if self.phase == Phase::Battle && phase != Phase::Battle {
            self.leave_battle_phase(tp, ev);
        }
        self.phase = phase;
        self.phase_acted = false;
        ev.push(Event::PhaseChanged { player: tp, phase });
        self.entered_phase(tp, phase, ev);
    }

    /// The Battle Phase's End Step: what ends with it.
    pub(super) fn leave_battle_phase(&mut self, tp: PlayerId, ev: &mut Vec<Event>) {
        {
            // After the Struggle: the monsters that battled.
            let turn = self.turn;
            if let Some(&(_, by)) = self.struggles.iter().find(|&&(t, _)| t == turn) {
                let doomed: Vec<CardRef> = std::mem::take(&mut self.struggle_marks).into_iter().filter_map(|t| self.find(t)).filter(|r| r.loc == Location::Monster).collect();
                self.struggles.retain(|&(t, _)| t != turn);
                let was = self.effect_player.replace(by);
                for r in doomed {
                    self.destroy(r, false, ev);
                }
                self.effect_player = was;
            }
            self.phase_triggers(tp, Trigger::BattleEnd);
            // Fairy Box's ATK lasts till here, and Spirit Ryu's boost.
            self.battle_atk.clear();
            for p in &mut self.players {
                for m in p.monsters.iter_mut().flatten() {
                    m.boosts.retain(|&(_, _, t)| t != super::script::BATTLE_PHASE_BOOST);
                    m.by_sigils.retain(|&(_, t)| t != super::script::BATTLE_PHASE_BOOST);
                }
            }
            // Sword of Dragon's Soul's Dragons.
            for t in std::mem::take(&mut self.doomed_at_battle_end) {
                if let Some(r) = self.find(t).filter(|r| r.loc == Location::Monster) {
                    self.destroy(r, false, ev);
                }
            }
            // Magical Arm Shield's monster goes back.
            for t in std::mem::take(&mut self.control_back_at_battle_end) {
                if let Some(r) = self.find(t).filter(|r| r.loc == Location::Monster) {
                    self.return_control(r, ev);
                }
            }
            // Magical Hats' Spells and Traps go.
            for p in 0..2 {
                for z in 0..MONSTER_ZONES {
                    let r = CardRef::monster(p, z);
                    if self.field_card(r).is_some_and(|f| f.hat) {
                        self.destroy(r, false, ev);
                    }
                }
            }
        }
    }

    /// What starts with `phase`, entered.
    fn entered_phase(&mut self, tp: PlayerId, phase: Phase, ev: &mut Vec<Event>) {
        if phase == Phase::Draw {
            // Thousand-Hand Rite: those that came back to the Deck.
            let back = self.rituals_to_extra();
            ev.extend(back.into_iter().map(|(player, card)| Event::ReturnedToExtra { player, card }));
        }
        match phase {
            // The opening hands are dealt: the Duel starts.
            Phase::Draw if self.turn == 1 => self.sigils_start_duel(),
            // The first player skips their first draw.
            // Freed the Matchless General may replace it.
            Phase::Draw if self.turn > 1 => {
                // Effects scheduled for its start, before the draw
                // (Maharaghi), no chain.
                let turn = self.turn;
                let (due, rest): (Vec<Later>, Vec<Later>) = std::mem::take(&mut self.laters).into_iter().partition(|l| l.draw && l.whose == tp && turn > l.turn);
                self.laters = rest;
                let any = !due.is_empty();
                self.spawned.extend(due.into_iter().map(Todo::RunLater));
                // What happens as the Draw Phase starts (Cyber Archfiend).
                let before = self.spawned.len();
                self.phase_triggers(tp, Trigger::DrawPhase);
                let any = any || self.spawned.len() > before;
                if !self.normal_draw_triggers(tp) {
                    if any {
                        self.spawned.push(Todo::NormalDraw { player: tp });
                    } else {
                        self.normal_draw(tp, ev);
                    }
                }
            }
            Phase::Standby => {
                self.lasting.sigils.standbys[tp] += 1;
                for r in self.field_refs(tp).into_iter().collect::<Vec<_>>() {
                    if let Some(f) = self.field_card_mut(r).filter(|f| f.position.is_face_up()) {
                        f.own_standbys += 1;
                    }
                }
                self.timed_returns(tp, ev);
                self.count_standby_phase(tp);
                self.standby_destroys(tp, ev);
                self.phase_triggers(tp, Trigger::Standby);
            }
            Phase::End => {
                self.end_phase_banish_returns(ev);
                self.count_end_phase(tp, ev);
                // Interdimensional Matter Transporter, Magical Scientist.
                self.end_phase_returns(ev);
                // Effects scheduled for this End Phase (Sinister Serpent).
                let turn = self.turn;
                let (due, rest): (Vec<Later>, Vec<Later>) = std::mem::take(&mut self.laters).into_iter().partition(|l| !l.draw && if l.same_turn { l.turn == turn } else { l.whose == tp && turn > l.turn });
                let rest: Vec<Later> = rest.into_iter().filter(|l| !l.same_turn || l.turn > turn).collect();
                self.laters = rest;
                // A monster's effect about itself comes after the End Phase
                // triggers that were set off with it (Fiendish Engine Omega).
                let (own, due): (Vec<Later>, Vec<Later>) = due.into_iter().partition(|l| l.at.is_some());
                self.spawned.extend(due.into_iter().map(Todo::RunLater));
                self.phase_triggers(tp, Trigger::EndPhase);
                self.spawned.extend(own.into_iter().map(Todo::RunLater));
            }
            Phase::Battle => self.phase_triggers(tp, Trigger::BattleStart),
            Phase::Main1 => self.phase_triggers(tp, Trigger::MainStart),
            _ => {}
        }
        if matches!(phase, Phase::Draw | Phase::Standby | Phase::Battle | Phase::End) {
            self.spawned.push(Todo::Window { responder: opponent(tp), cause: WindowCause::Phase(phase) });
        }
    }

    /// `tp`'s face-up monsters whose effect may replace the normal draw
    /// (Freed the Matchless General) wait to be activated, and the draw
    /// after them: whether there were any.
    fn normal_draw_triggers(&mut self, tp: PlayerId) -> bool {
        let mut any = false;
        for z in 0..MONSTER_ZONES {
            let r = CardRef::monster(tp, z);
            let Some(card) = self.field_card(r).filter(|m| m.position.is_face_up()).map(|m| m.card) else { continue };
            if self.card(card).is_some_and(|c| c.effects.iter().any(|e| e.trigger == Trigger::NormalDraw)) {
                self.spawn_trigger(r, card, Trigger::NormalDraw, None);
                any = true;
            }
        }
        for i in 0..self.players[tp].sigils.len() {
            let r = CardRef::sigil(tp, i);
            let Some(card) = self.card_at(r) else { continue };
            let at: Vec<usize> = self.card(card).map(|c| (0..c.effects.len()).filter(|&k| c.effects[k].trigger == Trigger::NormalDraw).collect()).unwrap_or_default();
            for effect in at {
                self.spawn_effect(tp, r, card, effect, None);
                any = true;
            }
        }
        if any {
            self.spawned.push(Todo::NormalDraw { player: tp });
        }
        any
    }

    /// The Standby Phase (`Trigger::Standby`) or End Phase
    /// (`Trigger::EndPhase`) of `tp` starts: face-up monsters' effects for
    /// it trigger (`during(phase($user, standby_phase))`: Blast Juggler;
    /// `end_phase`: Mushroom Man #2).
    pub(super) fn phase_triggers(&mut self, tp: PlayerId, trigger: Trigger) {
        for p in [tp, opponent(tp)] {
            // Monsters, then face-up Spells and Traps (Minor Goblin
            // Official, Messenger of Peace).
            let refs: Vec<CardRef> = (0..MONSTER_ZONES)
                .map(|z| CardRef::monster(p, z))
                .chain((0..SPELL_TRAP_ZONES).map(|z| CardRef::spell_trap(p, z)))
                .chain(std::iter::once(CardRef::field_zone(p)))
                .chain((0..self.players[p].sigils.len()).map(|i| CardRef::sigil(p, i)))
                .collect();
            for r in refs {
                let there = if self.is_sigil(r) { self.card_at(r) } else { self.field_card(r).filter(|m| m.position.is_face_up()).map(|m| m.card) };
                let Some(card) = there else { continue };
                let fires = |e: &EffectDecl| e.trigger == trigger && !e.from_grave && !e.from_banished && e.during.is_some_and(|d| players_for(d.whose, p).contains(&tp));
                let Some(c) = self.card(card) else { continue };
                let due: Vec<(usize, bool, bool)> = c.effects.iter().enumerate().filter(|(_, e)| fires(e)).map(|(k, e)| (k, e.maintenance, e.either_player)).collect();
                for (effect, upkeep, turn_players) in due {
                    if trigger == Trigger::EndPhase && !self.end_effect_due(r, effect) {
                        continue;
                    }
                    // A card's upkeep (Spirit's Invitation's 500 LP): no
                    // chain.
                    if upkeep {
                        if self.is_sigil(r) || !self.activation_negated_at(r) {
                            let is = self.tracked(r);
                            self.spawned.push(Todo::Unchained(Pending { player: p, source: r, card, trigger, trigger_card: None, is, trigger_id: None, effect, news: News::default(), order: 0 }));
                        }
                        continue;
                    }
                    // Ectoplasmer: the turn player's effect, whoever controls
                    // the card (rule `turn-player-effects`).
                    self.spawn_effect(if turn_players { tp } else { p }, r, card, effect, None);
                }
            }
            // The GY's, for the cards that say so (Darklord Marie).
            for i in 0..self.players[p].graveyard.len() {
                let Some(card) = self.players[p].graveyard.card(i).map(|c| c.id) else { continue };
                let fires = self
                    .card(card)
                    .and_then(|c| c.effects.iter().find(|e| e.trigger == trigger && e.from_grave))
                    .and_then(|e| e.during)
                    .is_some_and(|d| players_for(d.whose, p).contains(&tp));
                if fires && (trigger != Trigger::EndPhase || self.end_effect_due(CardRef::grave(p, i), 0)) {
                    self.spawn_trigger(CardRef::grave(p, i), card, trigger, None);
                }
            }
            // The banished ones that say so (D.D. Scout Plane).
            for i in 0..self.players[p].banished.len() {
                let Some(card) = self.players[p].banished.card(i).map(|c| c.id) else { continue };
                let at = CardRef::new(p, Location::Banished, i);
                let Some((k, e)) = self.card(card).and_then(|c| c.effects.iter().cloned().enumerate().find(|(_, e)| e.trigger == trigger && e.from_banished)) else { continue };
                if e.during.is_some_and(|d| players_for(d.whose, p).contains(&tp))
                    && !self.banished_face_down(at)
                    && self.script_conditions_hold(&e, p, Some(at), None)
                    && (trigger != Trigger::EndPhase || self.end_effect_due(at, k))
                {
                    self.spawn_effect(p, at, card, k, None);
                }
            }
        }
    }

    /// The End Phase effect `effect` of the card at `r` hasn't had its
    /// chance this End Phase: it has now.
    fn end_effect_due(&mut self, r: CardRef, effect: usize) -> bool {
        let Some(t) = self.tracked(r) else { return false };
        if self.lasting.end_seen.contains(&(t, effect)) {
            return false;
        }
        self.lasting.end_seen.push((t, effect));
        true
    }

    /// What goes in `tp`'s Standby Phase with no chain: Viser Des' monster
    /// in the third, Bottomless Shifting Sand.
    fn standby_destroys(&mut self, tp: PlayerId, ev: &mut Vec<Event>) {
        for z in 0..MONSTER_ZONES {
            let at = CardRef::monster(tp, z);
            let Some(c) = self.field_card(at).and_then(|f| f.condemned).filter(|c| c.by == tp) else { continue };
            let target = self.find(c.target).filter(|r| r.loc == Location::Monster);
            let left = c.left.saturating_sub(1);
            if let Some(f) = self.field_card_mut(at) {
                f.condemned = (target.is_some() && left > 0).then_some(crate::state::Condemned { left, ..c });
            }
            if let Some(r) = target.filter(|_| left == 0) {
                let before = self.effect_player.replace(tp);
                self.applied_destroy(Some(at), r, ev);
                self.effect_player = before;
            }
        }
        let turn = self.turn;
        let (due, rest): (Vec<_>, Vec<_>) = std::mem::take(&mut self.lasting.doomed).into_iter().partition(|&(_, p, t)| p == tp && turn > t);
        self.lasting.doomed = rest;
        for (t, _, _) in due {
            if let Some(r) = self.find(t).filter(|r| r.loc == Location::Monster) {
                let before = self.effect_player.replace(tp);
                self.destroy(r, false, ev);
                self.effect_player = before;
            }
        }
        for (at, pred) in self.live_rules(rule::DESTROY_IN_STANDBY) {
            if at.player == tp && self.script_pred_on(at, pred, at) {
                let before = self.effect_player.replace(tp);
                self.destroy(at, false, ev);
                self.effect_player = before;
            }
        }
    }

    /// Equip cards count the Standby Phases of their monster's controller
    /// (Germ Infection's `standby_phases_equipped()`).
    fn count_standby_phase(&mut self, tp: PlayerId) {
        for p in 0..2 {
            for z in 0..SPELL_TRAP_ZONES {
                let r = CardRef::spell_trap(p, z);
                let Some(to) = self.field_card(r).filter(|f| f.position.is_face_up()).and_then(|_| self.equipped_monster(r)) else { continue };
                if to.player == tp
                    && let Some(f) = self.field_card_mut(r)
                {
                    f.standbys += 1;
                }
            }
        }
    }

    /// A lasting card (`lasts:`) counts the End Phases of the player it
    /// counts, and is destroyed once they are over. Equip cards count
    /// their controller's End Phases (Cocoon of Evolution), and monsters
    /// taken until the End Phase go back (Change of Heart).
    fn count_end_phase(&mut self, tp: PlayerId, ev: &mut Vec<Event>) {
        // Timidity ends as this End Phase starts.
        let now = self.turn;
        self.set_shields.retain(|s| s.until != tp || s.in_end == Some(now));
        // Each Equip Card counts its monster's controller's End Phases,
        // anew once the monster or its controller changes (Ekibyo
        // Drakmord).
        for p in 0..2 {
            for z in 0..SPELL_TRAP_ZONES {
                let at = CardRef::spell_trap(p, z);
                let Some(t) = self.field_card(at).filter(|f| f.position.is_face_up() && !f.tie.link).and_then(|f| f.equipped_to) else { continue };
                let Some(m) = self.find(t).filter(|m| m.loc == Location::Monster && m.player == tp) else { continue };
                if let Some(f) = self.field_card_mut(at) {
                    if f.host != Some((m.player, t)) {
                        f.host = Some((m.player, t));
                        f.host_turns = 0;
                    }
                    f.host_turns += 1;
                }
            }
        }
        for st in self.players[tp].spell_traps.iter_mut().flatten() {
            if st.equipped_to.is_some() && st.position.is_face_up() {
                st.equip_turns += 1;
            }
        }
        let turn = self.turn;
        for p in 0..2 {
            for z in 0..MONSTER_ZONES {
                let r = CardRef::monster(p, z);
                if self.field_card(r).is_some_and(|m| m.control_until.is_some_and(|t| t <= turn)) {
                    self.return_control(r, ev);
                }
            }
        }
        // Monsters doomed by `destroy_at` (Steel Scorpion).
        for p in 0..2 {
            for z in 0..MONSTER_ZONES {
                let r = CardRef::monster(p, z);
                let turn = self.turn;
                let Some(m) = self.field_card_mut(r) else { continue };
                let Some(d) = m.doom.as_mut().filter(|d| (d.any || d.whose == tp) && turn > d.since) else { continue };
                d.left = d.left.saturating_sub(1);
                if d.left == 0 {
                    self.destroy(r, false, ev);
                }
            }
        }
        for p in 0..2 {
            for z in 0..SPELL_TRAP_ZONES {
                let r = CardRef::spell_trap(p, z);
                let Some(f) = self.field_card(r).filter(|f| f.position.is_face_up()) else { continue };
                let Some(lasts) = self.card(f.card).and_then(|c| c.effects.iter().find_map(|e| e.lasts)) else { continue };
                if !players_for(lasts.of, p).contains(&tp) {
                    continue;
                }
                let n = f.counter + 1;
                if let Some(f) = self.field_card_mut(r) {
                    f.counter = n;
                }
                if n >= lasts.end_phases {
                    self.destroy(r, false, ev);
                }
            }
        }
    }

    /// `player` draws a card; with none left in their Deck, they lose.
    pub(super) fn draw(&mut self, player: PlayerId, ev: &mut Vec<Event>) {
        // Protector of the Sanctuary: no draw, so no Deck-out either.
        if self.draw_barred(player) {
            return;
        }
        if self.players[player].deck.is_empty() {
            self.refill_deck(player, ev);
        }
        match self.players[player].deck.pop() {
            Some(moved) => {
                let card = moved.id;
                self.players[player].hand.push(moved);
                // Pharaoh's Treasure.
                if let Some(k) = self.deck_face_up.iter().position(|&u| u == moved.uid) {
                    self.deck_face_up.remove(k);
                    self.drawn_face_up.push(moved.uid);
                }
                ev.push(Event::Draw { player, card });
                let last = CardRef::hand(player, self.players[player].hand.len() - 1);
                if let Some(t) = self.tracked(last) {
                    self.note_group(super::lasting::EventKind::Drawn, player, t);
                }
                // Its own effect on being drawn (Parasite Paracide).
                if self.card(card).is_some_and(|c| c.effects.iter().any(|e| e.trigger == Trigger::Drawn)) {
                    let at = CardRef::hand(player, self.players[player].hand.len() - 1);
                    self.spawn_trigger(at, card, Trigger::Drawn, None);
                }
                // Once for cards drawn together (Appropriate).
                let in_draw_phase = self.phase == Phase::Draw && self.chain.is_empty() && self.window.is_none();
                if !self.happenings[self.happenings_open..].iter().any(|h| *h == Happening::Drew { player, in_draw_phase }) {
                    self.happenings.push(Happening::Drew { player, in_draw_phase });
                }
                // The normal draw (Drop Off): the card drawn.
                if in_draw_phase && player == self.turn_player {
                    let at = CardRef::hand(player, self.players[player].hand.len() - 1);
                    self.happenings.push(Happening::NormalDraw { at, card });
                }
                self.drew(player);
                self.watched_draw(player, card, ev);
            }
            None => {
                self.deed(opponent(player), "won_by_deck_out");
                self.finish(DuelResult::Win { winner: opponent(player), reason: WinReason::DeckOut }, ev)
            }
        }
    }

    /// Deck Devastation Virus: the card `player` just drew is looked at, and
    /// destroyed if it is a monster with the ATK it names or less.
    fn watched_draw(&mut self, player: PlayerId, card: CardId, ev: &mut Vec<Event>) {
        let turn = self.turn;
        self.deck_viruses.retain(|v| v.3 >= turn);
        let watchers: Vec<(PlayerId, i32)> = self.deck_viruses.iter().filter(|v| v.0 == player).map(|v| (v.1, v.2)).collect();
        for (owner, atk) in watchers {
            let at = CardRef::hand(player, self.players[player].hand.len().saturating_sub(1));
            if !self.holds(at, card) {
                break;
            }
            ev.push(Event::Looked { viewer: owner, player, loc: Location::Hand, card });
            if self.card(card).is_some_and(|c| c.is_monster() && c.atk >= 0 && c.atk <= atk) {
                let before = self.effect_player.replace(owner);
                self.destroy(at, false, ev);
                self.effect_player = before;
            }
        }
    }

    /// `player` drew: face-up cards whose effect answers it (Solemn
    /// Wishes), once for cards drawn together.
    fn drew(&mut self, player: PlayerId) {
        let in_draw_phase = self.phase == Phase::Draw && self.chain.is_empty() && self.window.is_none();
        self.sigils_hear_draw(player, CardRef::hand(player, self.players[player].hand.len() - 1), in_draw_phase);
        for p in [self.turn_player, opponent(self.turn_player)] {
            let refs: Vec<CardRef> = (0..MONSTER_ZONES).map(|z| CardRef::monster(p, z)).chain((0..SPELL_TRAP_ZONES).map(|z| CardRef::spell_trap(p, z))).collect();
            for r in refs {
                let Some(card) = self.field_card(r).filter(|f| f.position.is_face_up()).map(|f| f.card) else { continue };
                // `outside = draw_phase` (Appropriate): not the Draw Phase's draw.
                let in_draw_phase = self.phase == Phase::Draw && self.chain.is_empty() && self.window.is_none();
                let fires = self
                    .card(card)
                    .and_then(|c| c.effects.iter().find(|e| e.trigger == Trigger::Drew))
                    .is_some_and(|e| players_for(e.whose, p).contains(&player) && !(e.from_field && in_draw_phase));
                let waiting = self.spawned.iter().any(|t| matches!(t, Todo::Effect(c) if c.source == r && c.trigger == Trigger::Drew));
                if fires && !waiting {
                    let at = CardRef::hand(player, self.players[player].hand.len() - 1);
                    self.spawn_trigger(r, card, Trigger::Drew, Some(at));
                }
            }
        }
    }

    /// `player`'s hand size limit: a card's, or 6, as their sigils and curses
    /// change it (rule `sigil-hand-size-limit`); none with Infinite Cards.
    pub fn hand_limit_of(&self, player: PlayerId) -> Option<usize> {
        // Infinite Cards: no limit for anyone. Enervating Mist: 5 for its
        // controller's opponent. Both: the last to resolve.
        let mut last: Option<(usize, Option<usize>)> = None;
        for (_, at, c) in self.continuous() {
            let limit = match c {
                Continuous::NoHandLimit => None,
                Continuous::OpponentHandLimit { n } if at.player != player => Some(n.max(0) as usize),
                _ => continue,
            };
            let order = self.field_card(at).and_then(|f| self.lasting.resolved_order.iter().position(|&u| u == f.uid)).map_or(0, |i| i + 1);
            if last.is_none_or(|(o, _)| order >= o) {
                last = Some((order, limit));
            }
        }
        if let Some((_, limit)) = last {
            return limit.map(|n| self.sigil_hand_limit(player, Some(n)));
        }
        Some(self.sigil_hand_limit(player, self.lasting.hand_limit[player]))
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
        self.picking = Some(Picking { hand_limit: true, ..Picking::new(player, 0, format!("Discard {cards} to end your turn"), (0..held).map(|i| CardRef::hand(player, i)).collect(), excess, excess) });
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
            let moved = self.players[player].hand.remove(r.idx);
            self.put_in_grave(player, moved, false);
            ev.push(Event::Discard { player, card: moved.id });
            self.note_discard(player, moved.id, None);
        }
        // Manticore of Darkness among them: the End Phase goes on.
        if self.late_end_effects() {
            return;
        }
        self.end_turn(player, ev);
    }

    /// The turn player's turn is over: the next one starts (or the turn
    /// limit ends the Duel).
    pub(super) fn end_turn(&mut self, tp: PlayerId, ev: &mut Vec<Event>) {
        // Graverobber's card not used: back to its owner's GY.
        for (uid, p) in std::mem::take(&mut self.borrowed) {
            let Some(i) = self.players[p].hand.find_uid(uid) else {
                // On the field (Set): still charged when it is activated.
                if self.players[p].spell_traps.iter().flatten().any(|f| f.uid == uid) {
                    self.borrowed.push((uid, p));
                }
                continue;
            };
            let owner = self.owner_of(CardRef::hand(p, i));
            let moved = self.players[p].hand.remove(i);
            let card = moved.id;
            if let Some(k) = self.foreign.iter().position(|&(c, o)| c == uid && o == owner) {
                self.foreign.remove(k);
            }
            self.put_in_grave(owner, moved, false);
            ev.push(Event::SentToGrave { player: p, card });
        }
        if self.countdowns_pass(ev) {
            return;
        }
        self.dragons_end_turn(tp);
        let next_turn = self.turn + 1;
        // The Agent of Wisdom - Mercury.
        let (them, turn) = (opponent(tp), self.turn);
        let empty = self.players[them].hand.is_empty();
        for m in self.players[them].monsters.iter_mut().flatten() {
            m.empty_hand_end = (empty && m.position.is_face_up()).then_some((turn, them));
        }
        if self.cfg.max_turns.is_some_and(|m| next_turn > m) {
            let result = match self.players[0].lp.cmp(&self.players[1].lp) {
                Ordering::Greater => DuelResult::Win { winner: 0, reason: WinReason::TurnLimit },
                Ordering::Less => DuelResult::Win { winner: 1, reason: WinReason::TurnLimit },
                Ordering::Equal => DuelResult::Draw,
            };
            self.finish(result, ev);
        } else if let Some(i) = self.skip_turns.iter().position(|&p| p == opponent(tp)) {
            // Gamble: their turn is skipped; this player's comes again.
            self.skip_turns.remove(i);
            self.turn += 1;
            ev.push(Event::TurnSkipped { player: opponent(tp) });
            self.start_turn(tp, ev);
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
