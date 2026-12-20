//! The actions a player may take now, and the effects they may activate.

use super::*;

impl Duel {
    /// All actions the prompted player may take right now.
    pub fn legal_actions(&self) -> Vec<Action> {
        self.steady(|| self.legal_actions_now())
    }

    fn legal_actions_now(&self) -> Vec<Action> {
        if self.is_over() {
            return Vec::new();
        }
        if self.choosing_player.is_some() {
            return vec![Action::ChoosePlayer { opponent: false }, Action::ChoosePlayer { opponent: true }];
        }
        if self.choosing_position.is_some() {
            return vec![Action::ChoosePosition { defense: false }, Action::ChoosePosition { defense: true }];
        }
        if self.calling.is_some() {
            return vec![Action::CallCoin { heads: true }, Action::CallCoin { heads: false }];
        }
        if self.declaring.is_some() {
            return self.declare_options().into_iter().map(|(value, _)| Action::Declare { value }).collect();
        }
        if let Some(die) = self.choosing_toss() {
            let faces: Vec<u8> = if die { (1..=6).collect() } else { vec![1, 0] };
            return faces.into_iter().map(|face| Action::ChooseToss { face }).collect();
        }
        if self.gambling.is_some() {
            return vec![Action::Retry { again: true }, Action::Retry { again: false }];
        }
        if let Some(p) = &self.picking {
            let mut out: Vec<Action> = self.pick_options().into_iter().map(|card| Action::Pick { card }).collect();
            if p.up_to {
                out.push(Action::Pass);
            }
            return out;
        }
        if let Some(attacker) = self.attack_picker {
            return self
                .attack_targets(attacker)
                .into_iter()
                .filter(|t| matches!(t, AttackTarget::Monster(_)))
                .map(|target| Action::Attack { attacker, target })
                .collect();
        }
        if let Some(attacker) = self.replaying {
            let mut out = vec![Action::Pass];
            out.extend(self.attack_targets(attacker).into_iter().map(|target| Action::Attack { attacker, target }));
            return out;
        }
        if let Some((p, r)) = self.forcing {
            let Some(eff) = self.forced_effect(r) else { return Vec::new() };
            return self
                .target_options(&eff, p, r, None)
                .into_iter()
                .map(|targets| Action::Activate { source: r, targets })
                .collect();
        }
        if let Some(c) = self.choosing {
            let Some(eff) = self.effect(c.card, c.trigger) else { return Vec::new() };
            let mut out: Vec<Action> = self
                .target_options(eff, c.player, c.source, self.pending_trigger_card(&c))
                .into_iter()
                .map(|targets| Action::Activate { source: c.source, targets })
                .collect();
            // An optional effect ("you can") may be declined.
            if eff.optional {
                out.push(Action::Pass);
            }
            return out;
        }
        // Ultimate Offering: summon now, or not (`Pass`).
        if let Some(p) = self.extra_summoner() {
            let mut out = vec![Action::Pass];
            self.summon_actions(p, &mut out);
            return out;
        }
        if let Some(w) = self.window {
            let mut out = vec![Action::Pass];
            out.extend(self.responses(w.responder, w.cause));
            return out;
        }

        let tp = self.turn_player;
        let me = &self.players[tp];
        let mut out = Vec::new();
        match self.phase {
            Phase::Draw => {
                out.push(Action::NextPhase);
                self.push_quick(tp, &mut out);
            }
            Phase::Standby => {
                out.push(Action::NextPhase);
                self.push_ignitions(tp, &mut out);
                // Spells activated in the Standby Phase (Curse of Fiend).
                if me.free_spell_trap_zone().is_some() {
                    for (hand_idx, &id) in me.hand.iter().enumerate() {
                        let standby = self.card(id).is_some_and(|c| {
                            c.kind == CardKind::Spell
                                && c.effects.iter().any(|e| e.trigger == Trigger::Activate && e.phases.contains(&Phase::Standby))
                        });
                        if standby && !self.prohibited(id) {
                            self.push_activations(CardRef::hand(tp, hand_idx), id, &[Trigger::Activate], &mut out);
                        }
                    }
                }
                // Set Traps (Non Aggression Area) and other quick effects.
                self.push_quick(tp, &mut out);
            }
            Phase::Main1 | Phase::Main2 => {
                out.push(Action::NextPhase);
                if self.phase == Phase::Main1 && self.turn > 1 {
                    out.push(Action::ToEndPhase);
                }
                if self.phase == Phase::Main2 && self.can_battle_again(tp) {
                    out.push(Action::BattleAgain);
                }
                // Conscription Drum: one more.
                if !me.normal_summoned_this_turn
                    || (!me.extra_normal_used && self.holds(tp, |s| *s == Static::ExtraNormalSummon))
                {
                    self.summon_actions(tp, &mut out);
                } else {
                    // Rogue sigil Pure Chaos.
                    self.sigc_extra_summons(tp, &mut out);
                }
                for (zone, m) in me.monsters.iter().enumerate() {
                    let Some(m) = m else { continue };
                    let r = CardRef::monster(tp, zone);
                    // Restless Stone: once per turn, one placed this turn.
                    let fresh = m.placed_turn >= self.turn;
                    if (fresh && !self.sigr_fresh_change(r)) || m.position_changed_this_turn {
                        continue;
                    }
                    if self.locked(r).is_some() || self.position_fixed(r) {
                        continue;
                    }
                    if m.position == Position::FaceDownDefense {
                        if self.may_summon(tp, m.card, false) {
                            out.push(Action::FlipSummon { zone });
                        }
                    } else if !m.attacked_this_turn {
                        out.push(Action::ChangePosition { zone });
                    }
                }
                let free_st = me.free_spell_trap_zone().is_some();
                let st_locked = self.spell_trap_lock.is_some_and(|t| self.turn < t);
                for (hand_idx, &id) in me.hand.iter().enumerate() {
                    let Some(card) = self.card(id) else { continue };
                    if card.is_monster() || st_locked || self.prohibited(id) {
                        continue;
                    }
                    // Field Spells go to the field zone, so they need no
                    // free S/T zone; Set there too.
                    if card.subtypes.contains(&Subtype::Field) {
                        if self.hand_cost_payable(tp) && !card.effects.iter().any(|e| e.trigger == Trigger::SpecialOnly) {
                            out.push(Action::SetSpellTrap { hand_idx });
                        }
                        self.push_activations(CardRef::hand(tp, hand_idx), id, &[Trigger::Activate], &mut out);
                        continue;
                    }
                    if !free_st {
                        continue;
                    }
                    // Cards only placed by another card's effect (Spirit
                    // Message) can't be Set or activated.
                    if card.effects.iter().any(|e| e.trigger == Trigger::SpecialOnly) {
                        continue;
                    }
                    if self.hand_cost_payable(tp) {
                        out.push(Action::SetSpellTrap { hand_idx });
                    }
                    if card.kind == CardKind::Spell {
                        self.push_activations(CardRef::hand(tp, hand_idx), id, &[Trigger::Activate, Trigger::Quick], &mut out);
                    }
                    // Makyura the Destructor: a Trap from the hand.
                    if card.kind == CardKind::Trap && self.hand_trap_allowed(tp) {
                        self.push_activations(CardRef::hand(tp, hand_idx), id, &[Trigger::Quick], &mut out);
                    }
                }
                for (z, st) in me.spell_traps.iter().enumerate() {
                    let Some(st) = st else { continue };
                    if st.position.is_face_up() {
                        continue;
                    }
                    let source = CardRef::spell_trap(tp, z);
                    match self.card(st.card).map(|c| c.kind) {
                        // A set Quick-Play Spell: not in the turn it was set.
                        Some(CardKind::Spell) if st.placed_turn < self.turn => {
                            self.push_activations(source, st.card, &[Trigger::Activate, Trigger::Quick], &mut out)
                        }
                        Some(CardKind::Spell) => self.push_activations(source, st.card, &[Trigger::Activate], &mut out),
                        // Set traps: from the turn after they were set.
                        Some(CardKind::Trap) if st.placed_turn < self.turn || self.tlm_traps_the_turn_set(tp) => {
                            self.push_activations(source, st.card, &[Trigger::Quick], &mut out)
                        }
                        _ => {}
                    }
                }
                // A Set Field Spell.
                if let Some(f) = me.field_zone.as_ref().filter(|f| !f.position.is_face_up()) {
                    self.push_activations(CardRef::field_zone(tp), f.card, &[Trigger::Activate], &mut out);
                }
                self.push_ignitions(tp, &mut out);
                self.push_on_field(tp, &[Trigger::Quick], &mut out);
            }
            Phase::Battle => {
                // Amazoness Archers: monsters that must attack, if able.
                if !(0..MONSTER_ZONES).any(|z| self.must_attack(CardRef::monster(tp, z))) {
                    out.push(Action::NextPhase);
                    out.push(Action::ToEndPhase);
                }
                for (z, m) in me.monsters.iter().enumerate() {
                    let Some(m) = m else { continue };
                    let r = CardRef::monster(tp, z);
                    if !self.attack_position(r) || m.attacks >= self.max_attacks(r) || !self.may_attack(r) {
                        continue;
                    }
                    out.extend(self.attack_targets(z).into_iter().map(|target| Action::Attack { attacker: z, target }));
                }
                self.push_quick(tp, &mut out);
            }
            Phase::End => {
                out.push(Action::EndTurn);
                self.push_ignitions(tp, &mut out);
                // Super Rejuvenation.
                self.push_quick(tp, &mut out);
            }
        }
        self.ioc_filter_actions(&mut out);
        self.sigil_filter_actions(&mut out);
        out
    }

    /// The Rogue sigils' rules on the turn player's actions: Berserker's
    /// Pact's Battle Phase and no Sets.
    fn sigil_filter_actions(&self, out: &mut Vec<Action>) {
        let tp = self.turn_player;
        if self.holds(tp, |s| *s == Static::NoMonsterSet) {
            out.retain(|a| !matches!(a, Action::SetMonster { .. } | Action::LpSummon { set: true, .. }));
        }
        if self.phase == Phase::Main1
            && self.prompt().kind == PromptKind::Idle
            && self.holds(tp, |s| *s == Static::MustBattle)
            && self.must_battle_now(tp)
        {
            out.retain(|a| !matches!(a, Action::ToEndPhase));
        }
    }

    /// What the turn player can use outside the Main Phase, as in ygopro:
    /// Set Traps and Quick-Play Spells (set before this turn), Quick-Play
    /// Spells from the hand, and quick effects of cards on the field.
    pub(super) fn push_quick(&self, tp: PlayerId, out: &mut Vec<Action>) {
        let me = &self.players[tp];
        for (z, st) in me.spell_traps.iter().enumerate() {
            let Some(st) = st else { continue };
            let trap = self.card(st.card).is_some_and(|c| c.kind == CardKind::Trap);
            if !st.position.is_face_up() && (st.placed_turn < self.turn || (trap && self.tlm_traps_the_turn_set(tp))) {
                let source = CardRef::spell_trap(tp, z);
                let triggers = self.sanctuary_triggers(source, &[Trigger::Quick]);
                self.push_activations(source, st.card, &triggers, out);
            }
        }
        if me.free_spell_trap_zone().is_some() {
            for (i, &id) in me.hand.iter().enumerate() {
                if self.card(id).is_some_and(|c| c.kind == CardKind::Spell) {
                    self.push_activations(CardRef::hand(tp, i), id, &[Trigger::Quick], out);
                }
            }
        }
        self.push_hand_traps(tp, &[Trigger::Quick], None, false, out);
        self.push_on_field(tp, &[Trigger::Quick], out);
    }

    /// What the turn player's monster in zone `z` could attack: the
    /// opponent's monsters that can be attacked (not The Legendary Fisherman
    /// with Umi, only the one Ring of Magnetism equips), or directly with
    /// none (or a direct attacker).
    pub(super) fn attack_targets(&self, z: usize) -> Vec<AttackTarget> {
        let tp = self.turn_player;
        let opp = &self.players[opponent(tp)];
        let forced: Option<usize> = self.statics().into_iter().find_map(|(owner, src, s)| {
            (owner == opponent(tp) && s == Static::MustAttackThis)
                .then(|| self.field_card(src).and_then(|f| f.equipped_to))
                .flatten()
                .filter(|t| t.player == opponent(tp) && t.loc == Location::Monster)
                .map(|t| t.idx)
        });
        let mut targets: Vec<usize> = (0..MONSTER_ZONES)
            .filter(|&oz| opp.monsters[oz].is_some() && self.attackable(CardRef::monster(opponent(tp), oz)))
            .collect();
        let mut out = Vec::new();
        let statics = self.own_statics(CardRef::monster(tp, z));
        // Shielded monsters can't be attacked, but still stop direct attacks.
        let any_target = !targets.is_empty();
        targets.retain(|&oz| !self.attack_shielded(CardRef::monster(opponent(tp), oz)));
        // Asura Priest: each monster once, and directly only as its first
        // attack.
        if statics.contains(&Static::AttackAll) {
            let me = self.players[tp].monsters[z].as_ref();
            let attacked = me.map(|m| m.attacked_cards.clone()).unwrap_or_default();
            targets.retain(|&oz| opp.monsters[oz].as_ref().is_some_and(|m| !attacked.contains(&m.card)));
            if me.is_some_and(|m| m.attacks > 0) && !any_target {
                return Vec::new();
            }
            if me.is_some_and(|m| m.attacks > 0) {
                return targets.into_iter().map(AttackTarget::Monster).collect();
            }
        }
        // A Toon attacks directly unless the opponent controls a face-up
        // Toon; then it can only attack those.
        let is_toon = |oz: usize| {
            let t = CardRef::monster(opponent(tp), oz);
            self.field_card(t).is_some_and(|m| m.position.is_face_up())
                && self.card_at(t).and_then(|id| self.card(id)).is_some_and(|c| c.subtypes.contains(&Subtype::Toon))
        };
        let toon = statics.contains(&Static::ToonAttack);
        let toon_blocked = toon && (0..MONSTER_ZONES).any(is_toon);
        let me = self.field_card(CardRef::monster(tp, z));
        // Diffusion Wave-Motion: each of the opponent's monsters once, never
        // directly.
        let all_turn = me.is_some_and(|m| m.attack_all_turn == Some(self.turn));
        let targets: Vec<usize> = if all_turn {
            let done = me.map(|m| m.attacked_cards.clone()).unwrap_or_default();
            targets.into_iter().filter(|&oz| opp.monsters[oz].as_ref().is_some_and(|m| !done.contains(&m.card))).collect()
        } else {
            targets
        };
        let direct = statics.contains(&Static::DirectAttack)
            || (toon && !toon_blocked)
            || me.is_some_and(|m| m.direct_turn == Some(self.turn))
            || self.may_attack_directly(CardRef::monster(tp, z));
        let no_direct = statics.contains(&Static::NoDirectAttack)
            || me.is_some_and(|m| m.no_direct)
            || all_turn
            || self.statics().into_iter().any(|(owner, src, s)| match s {
                Static::NoDirectAttackFor { filter } => self.matches(&filter, owner, CardRef::monster(tp, z), Some(src)),
                _ => false,
            });
        if (!any_target || direct) && !toon_blocked && !no_direct {
            out.push(AttackTarget::Direct);
        }
        out.extend(
            targets
                .into_iter()
                .filter(|&oz| forced.is_none_or(|f| f == oz) && (!toon_blocked || is_toon(oz)))
                .map(AttackTarget::Monster),
        );
        self.limit_attack_targets(CardRef::monster(tp, z), &mut out);
        out
    }

    /// The opponent's monsters (sorted), to see whether they changed
    /// during an attack.
    pub(super) fn opponent_monsters(&self) -> Vec<CardId> {
        let mut v: Vec<CardId> = self.players[opponent(self.turn_player)].monsters.iter().flatten().map(|m| m.card).collect();
        v.sort_unstable();
        v
    }

    /// Ignition effects `tp` can start now: face-up monsters' and those
    /// used from the hand, and those of face-up Spells/Traps.
    pub(super) fn push_ignitions(&self, tp: PlayerId, out: &mut Vec<Action>) {
        let me = &self.players[tp];
        for (z, m) in me.monsters.iter().enumerate() {
            if let Some(m) = m {
                self.push_activations(CardRef::monster(tp, z), m.card, &[Trigger::Ignition], out);
            }
        }
        // Face-up Spells/Traps with effects used from the field (Type Zero
        // Magic Crusher).
        for (z, st) in me.spell_traps.iter().enumerate() {
            if let Some(st) = st.as_ref().filter(|s| s.position.is_face_up()) {
                let r = CardRef::spell_trap(tp, z);
                if !self.negated_at(r) {
                    self.push_activations(r, st.card, &[Trigger::Ignition], out);
                }
            }
        }
        for (i, &id) in me.hand.iter().enumerate() {
            if self.card(id).is_some_and(|c| c.is_monster()) {
                self.push_activations(CardRef::hand(tp, i), id, &[Trigger::Ignition], out);
            }
        }
        // Summoning procedures from the Extra Deck (XYZ-Dragon Cannon) and
        // the Deck (Red-Eyes Black Metal Dragon).
        for (i, &id) in me.extra.iter().enumerate() {
            if self.card(id).is_some_and(|c| c.effects.iter().any(|e| e.from == Some(Zone::Extra))) {
                self.push_activations(CardRef::extra(tp, i), id, &[Trigger::Ignition], out);
            }
        }
        let mut seen = Vec::new();
        for (i, &id) in me.deck.iter().enumerate() {
            if !seen.contains(&id) && self.card(id).is_some_and(|c| c.effects.iter().any(|e| e.from == Some(Zone::Deck) && e.trigger == Trigger::Ignition)) {
                seen.push(id);
                self.push_activations(CardRef::new(tp, Location::Deck, i), id, &[Trigger::Ignition], out);
            }
        }
        self.push_on_field(tp, &[Trigger::Ignition], out);
        for (r, id) in self.sigil_cards(tp) {
            self.push_activations(r, id, &[Trigger::Ignition], out);
        }
        // The opponent's cards usable from either side (Fusion Gate).
        let op = opponent(tp);
        let zones = (0..SPELL_TRAP_ZONES).map(|z| CardRef::spell_trap(op, z)).chain(std::iter::once(CardRef::field_zone(op)));
        for r in zones {
            let Some(fc) = self.field_card(r).filter(|f| f.position.is_face_up()) else { continue };
            let Some(card) = self.card(fc.card) else { continue };
            if self.effects_negated(r) {
                continue;
            }
            for eff in card.effects.iter().filter(|e| e.both_sides && e.trigger == Trigger::Ignition) {
                if !self.usable(eff, card, r) {
                    continue;
                }
                for targets in self.target_options(eff, tp, r, None) {
                    let a = Action::Activate { source: r, targets };
                    if !out.contains(&a) {
                        out.push(a);
                    }
                }
            }
        }
    }

    /// Effects of `p`'s face-up Spells/Traps (`on_field`) with one of
    /// `triggers`.
    pub(super) fn push_on_field(&self, p: PlayerId, triggers: &[Trigger], out: &mut Vec<Action>) {
        self.push_on_field_with(p, triggers, None, out);
    }

    pub(super) fn push_on_field_with(&self, p: PlayerId, triggers: &[Trigger], tc: Option<CardRef>, out: &mut Vec<Action>) {
        let zones = (0..SPELL_TRAP_ZONES).map(|z| CardRef::spell_trap(p, z)).chain(std::iter::once(CardRef::field_zone(p)));
        for r in zones {
            let Some(fc) = self.field_card(r).filter(|f| f.position.is_face_up()) else { continue };
            // Only effects used once face-up (`on_field`); the others were
            // its activation.
            if self.negated_at(r) || !self.card(fc.card).is_some_and(|c| c.effects.iter().any(|e| e.on_field)) {
                continue;
            }
            self.push_activations_with(r, fc.card, triggers, tc, out);
        }
    }

    /// The triggers a card can use in a window opened by `cause`, for `p`.
    /// Chaining, also those answering what the chain's first link answered:
    /// Bottomless Trap Hole chained to Trap Hole, Attack and Receive to
    /// Numinous Healer.
    /// Spell Sanctuary: a Set Spell of its holder's answers where Quick
    /// effects do, with its activation too.
    pub(super) fn sanctuary_triggers(&self, source: CardRef, triggers: &[Trigger]) -> Vec<Trigger> {
        let mut out = triggers.to_vec();
        let set_spell = source.loc == Location::SpellTrap
            && self
                .field_card(source)
                .is_some_and(|f| !f.position.is_face_up() && self.card(f.card).is_some_and(|c| c.kind == CardKind::Spell));
        let answers = self.holds(source.player, |s| *s == Static::SpellSanctuary) || self.sigf_ambush(source.player);
        if set_spell && out.contains(&Trigger::Quick) && answers && !out.contains(&Trigger::Activate) {
            out.push(Trigger::Activate);
        }
        out
    }

    pub(super) fn window_triggers(&self, p: PlayerId, cause: WindowCause) -> Vec<Trigger> {
        let mut triggers = self.cause_triggers(p, cause);
        if cause == WindowCause::Chain
            && let Some(first) = self.chain_cause
        {
            for t in self.cause_triggers(p, first) {
                if !triggers.contains(&t) {
                    triggers.push(t);
                }
            }
        }
        triggers
    }

    pub(super) fn cause_triggers(&self, p: PlayerId, cause: WindowCause) -> Vec<Trigger> {
        // Your own summon: only what answers any summon (Chain Destruction),
        // unless you stop at every window (full chain).
        if let WindowCause::Summon(r) = cause
            && r.player == p
            && !self.stop_always[p]
        {
            return vec![Trigger::AnySummon];
        }
        if let WindowCause::Summoning(_) = cause {
            return vec![Trigger::Summoning];
        }
        if let WindowCause::Event(h) = cause {
            let who = if h.player == p { Controller::You } else { Controller::Opponent };
            return vec![
                Trigger::When { event: h.kind, who },
                Trigger::When { event: h.kind, who: Controller::Any },
            ];
        }
        // At damage calculation only its own effects, also when chaining.
        if self.in_damage_calc {
            return match cause {
                WindowCause::DamageCalc { .. } | WindowCause::Chain => vec![Trigger::DamageCalc],
                _ => Vec::new(),
            };
        }
        let mut triggers = vec![Trigger::Quick];
        // Answering a link of either player's: chaining to your own card
        // only in full chain (held A), as smart chain skips it.
        if cause == WindowCause::Chain
            && self.chain.last().is_some_and(|l| l.player != p || self.stop_always[p])
        {
            triggers.push(Trigger::Chaining);
        }
        if cause == WindowCause::Chain && self.chain.last().is_some_and(|l| l.player == p) {
            triggers.push(Trigger::ChainingOwn);
        }
        match cause {
            WindowCause::Summon(r) => {
                if r.player != p {
                    triggers.push(Trigger::OpponentSummon);
                }
                triggers.push(Trigger::AnySummon);
            }
            // A replayed attack wasn't declared again.
            WindowCause::Attack { attacker, .. } if !self.replayed => {
                if attacker.player != p {
                    triggers.push(Trigger::OpponentAttack);
                }
                triggers.push(Trigger::AnyAttack);
            }
            WindowCause::Chain if self.chain.last().is_some_and(|l| l.player != p) => {
                triggers.push(Trigger::OpponentActivates)
            }
            _ => {}
        }
        triggers
    }

    /// What `p` can activate in a window opened by `cause`: their set traps
    /// (set before this turn) whose trigger fits, and monster effects used
    /// from the hand or field. Only Counter Traps answer a Counter Trap.
    pub(super) fn responses(&self, p: PlayerId, cause: WindowCause) -> Vec<Action> {
        self.steady(|| self.responses_now(p, cause))
    }

    fn responses_now(&self, p: PlayerId, cause: WindowCause) -> Vec<Action> {
        let mut out = Vec::new();
        let triggers = self.window_triggers(p, cause);
        let tc = self.window_trigger_card(cause);
        let counter_only = cause == WindowCause::Chain
            && self
                .chain
                .last()
                .and_then(|l| self.card(l.card))
                .is_some_and(|c| c.subtypes.contains(&Subtype::Counter));
        for (z, st) in self.players[p].spell_traps.iter().enumerate() {
            let Some(st) = st else { continue };
            let trap = self.card(st.card).is_some_and(|c| c.kind == CardKind::Trap);
            // Spell Ambush: Set Spells the turn they were Set too.
            let ambush = !trap && self.sigf_ambush(p);
            if st.position.is_face_up() || (st.placed_turn >= self.turn && !(trap && self.tlm_traps_the_turn_set(p)) && !ambush) {
                continue;
            }
            // Set Traps, and set Quick-Play Spells (their trigger is `quick`).
            let Some(c) = self.card(st.card) else { continue };
            if c.kind == CardKind::Monster {
                continue;
            }
            if counter_only && !c.subtypes.contains(&Subtype::Counter) {
                continue;
            }
            let source = CardRef::spell_trap(p, z);
            let triggers = self.sanctuary_triggers(source, &triggers);
            self.push_activations_with(source, st.card, &triggers, tc, &mut out);
        }
        self.push_hand_traps(p, &triggers, tc, counter_only, &mut out);
        if !counter_only {
            let pl = &self.players[p];
            let own_turn = p == self.turn_player && pl.free_spell_trap_zone().is_some();
            for (i, &id) in pl.hand.iter().enumerate() {
                let Some(c) = self.card(id) else { continue };
                // Quick-Play Spells from the hand only in your own turn.
                if c.is_monster() || (own_turn && c.subtypes.contains(&Subtype::QuickPlay)) {
                    self.push_activations_with(CardRef::hand(p, i), id, &triggers, tc, &mut out);
                }
            }
            self.push_on_field_with(p, &triggers, tc, &mut out);
            for (z, m) in pl.monsters.iter().enumerate() {
                if let Some(m) = m {
                    self.push_activations_with(CardRef::monster(p, z), m.card, &triggers, tc, &mut out);
                }
            }
            // Sigils' Quick Effects (Jin Trio, Substitution Jutsu).
            for (r, id) in self.sigil_cards(p) {
                self.push_activations_with(r, id, &triggers, tc, &mut out);
            }
        }
        out
    }

    /// The monster a window is about (for `trigger_card` conditions): at
    /// damage calculation, also when chaining, the attacker.
    pub(super) fn window_trigger_card(&self, cause: WindowCause) -> Option<CardRef> {
        match cause {
            WindowCause::Summoning(r) | WindowCause::Summon(r) => Some(r),
            WindowCause::Attack { attacker, .. } | WindowCause::DamageCalc { attacker, .. } => Some(attacker),
            WindowCause::Chain if self.in_damage_calc => self.attack.map(|(a, _)| a),
            WindowCause::Chain => self.chain_cause.filter(|&c| c != WindowCause::Chain).and_then(|c| self.window_trigger_card(c)),
            WindowCause::Event(h) => h.card,
            WindowCause::Phase(_) => None,
        }
    }

    /// Whether `p` has anything to do in a window (or stops at all of them).
    /// The damage-calculation window only opens for a player who can use
    /// something in it, so FULL CHAIN doesn't stop twice in every battle.
    pub(super) fn wants_window(&self, p: PlayerId, cause: WindowCause) -> bool {
        let always = self.stop_always[p] && !matches!(cause, WindowCause::DamageCalc { .. } | WindowCause::Event(_));
        always || !self.responses(p, cause).is_empty()
    }

    /// Push one `Activate` per valid target choice of `id`'s effects with
    /// one of `triggers`.
    /// Makyura the Destructor: Trap Cards in `p`'s hand, activated as if
    /// Set, while they still may this turn (with `counter_only`, only
    /// Counter Traps).
    fn push_hand_traps(&self, p: PlayerId, triggers: &[Trigger], tc: Option<CardRef>, counter_only: bool, out: &mut Vec<Action>) {
        let pl = &self.players[p];
        if !self.hand_trap_allowed(p) || pl.free_spell_trap_zone().is_none() || self.spell_trap_lock.is_some_and(|t| self.turn < t) {
            return;
        }
        for (i, &id) in pl.hand.iter().enumerate() {
            let Some(c) = self.card(id) else { continue };
            if c.kind != CardKind::Trap || self.prohibited(id) || (counter_only && !c.subtypes.contains(&Subtype::Counter)) {
                continue;
            }
            self.push_activations_with(CardRef::hand(p, i), id, triggers, tc, out);
        }
    }

    pub(super) fn push_activations(&self, source: CardRef, id: CardId, triggers: &[Trigger], out: &mut Vec<Action>) {
        self.push_activations_with(source, id, triggers, None, out);
    }

    pub(super) fn push_activations_with(
        &self,
        source: CardRef,
        id: CardId,
        triggers: &[Trigger],
        trigger_card: Option<CardRef>,
        out: &mut Vec<Action>,
    ) {
        let Some(card) = self.card(id) else { return };
        if self.players[source.player].locked_names.contains(&id) || self.players[source.player].duel_locked_names.contains(&id) {
            return;
        }
        // Chain Energy: activating from the hand costs LP.
        if source.loc == Location::Hand && !self.hand_cost_payable(source.player) {
            return;
        }
        // Cards activated (not monster effects, nor effects of cards already
        // face-up on the field).
        let activating = !card.is_monster() && !(is_field(source.loc) && self.field_card(source).is_some_and(|f| f.position.is_face_up()));
        // Trapbound Idol, the Jammer curses: activating costs LP.
        if !self.activation_affordable(source.player, id, source) {
            return;
        }
        if activating && self.activation_blocked(id) && !self.ast_activation_allowed(source.player, id) {
            return;
        }
        if self.ioc_cant_activate(source.player, id, activating) || self.rds_cant_activate(source, id, activating) {
            return;
        }
        if activating && card.kind == CardKind::Spell && !self.spell_set_long_enough(source) {
            return;
        }
        for eff in card.effects.iter().filter(|e| triggers.contains(&e.trigger)) {
            if self.name_blocked(source.player, id, eff)
                || !self.usable(eff, card, source)
                || self.defense_summon_effect_barred(source.player, id, eff)
            {
                continue;
            }
            for targets in self.target_options(eff, source.player, source, trigger_card) {
                let a = Action::Activate { source, targets };
                if !out.contains(&a) {
                    out.push(a);
                }
            }
        }
    }

    /// `player` can't use `eff` of `id` this turn: a card of that name was
    /// added by Sangan, or its once-per-turn-by-name effect was used.
    pub(super) fn name_blocked(&self, player: PlayerId, id: CardId, eff: &EffectDecl) -> bool {
        let p = &self.players[player];
        p.locked_names.contains(&id)
            || p.duel_locked_names.contains(&id)
            || (eff.once_per_turn_by_name && p.used_names.contains(&id))
            || eff.times_per_turn.is_some_and(|n| p.used_names.iter().filter(|&&u| u == id).count() as u32 >= n)
            || eff
                .times_per_turn_per
                .as_ref()
                .is_some_and(|f| p.used_names.iter().filter(|&&u| u == id).count() >= self.candidates(f, player, None).len())
            || (eff.once_per_duel && p.used_duel.contains(&id))
    }

    /// Mark the effect of `id` with `trigger` used by `player` this turn.
    pub(super) fn mark_used(&mut self, player: PlayerId, id: CardId, trigger: Trigger) {
        let i = self.card(id).and_then(|c| c.effects.iter().position(|e| e.trigger == trigger));
        if let Some(i) = i {
            self.mark_effect_used(player, id, i);
        }
    }

    /// Mark effect `i` of `id` used by `player` (of two with the same
    /// trigger, the one used: Tiki Peace's).
    pub(super) fn mark_effect_used(&mut self, player: PlayerId, id: CardId, i: usize) {
        let Some(e) = self.card(id).and_then(|c| c.effects.get(i)) else { return };
        let by_name = e.once_per_turn_by_name || e.times_per_turn.is_some() || e.times_per_turn_per.is_some();
        let by_duel = e.once_per_duel;
        if by_name {
            self.players[player].used_names.push(id);
        }
        if by_duel {
            self.players[player].used_duel.push(id);
        }
    }

    /// Whether `eff` of `card` is used from where `source` is.
    pub(super) fn source_ok(&self, eff: &EffectDecl, card: &CardData, source: CardRef) -> bool {
        // A sigil's effects are used from its sigil zone, and only there.
        if card.id >= SIGIL_ID_BASE || source.loc == Location::Sigil {
            return card.id >= SIGIL_ID_BASE && source.loc == Location::Sigil;
        }
        match eff.from {
            Some(z) => zone_of(source.loc) == z || eff.also_from == Some(zone_of(source.loc)),
            None if card.is_monster() => source.loc == Location::Monster,
            None => true,
        }
    }

    /// Where, when and how often `eff` can be used from `source`.
    pub(super) fn usable(&self, eff: &EffectDecl, card: &CardData, source: CardRef) -> bool {
        if !self.source_ok(eff, card, source) {
            return false;
        }
        // Spells activated only in some phases (Curse of Fiend).
        if eff.trigger == Trigger::Activate && !eff.phases.is_empty() && !eff.phases.contains(&self.phase) {
            return false;
        }
        // A Spell/Trap with effects of its own once face-up on the field
        // (`on_field`) uses those there; in the hand or set, it is activated.
        if !card.is_monster() && card.effects.iter().any(|e| e.on_field) {
            let face_up = is_field(source.loc) && self.field_card(source).is_some_and(|f| f.position.is_face_up());
            if eff.on_field != face_up {
                return false;
            }
        }
        if card.is_monster() && source.loc == Location::Monster && self.negated_at(source) {
            return false;
        }
        if source.loc == Location::SpellTrap
            && eff.trigger == Trigger::Ignition
            && !self.field_card(source).is_some_and(|f| f.position.is_face_up())
        {
            return false;
        }
        // Once per turn for face-up Spells/Traps (and Union monsters equipped
        // as Equip Cards) too; a Union's effects apply only while it equips
        // by its own effect.
        if matches!(source.loc, Location::SpellTrap | Location::FieldZone)
            && let Some(f) = self.field_card(source)
        {
            if eff.once_per_turn && f.used_turn == Some(self.turn) {
                return false;
            }
            if card.is_monster() && (!f.union || self.negated_at(source)) {
                return false;
            }
        }
        if source.loc == Location::Monster {
            let Some(m) = self.field_card(source) else { return false };
            // A Spell/Trap hidden among Magical Hats does nothing there; a
            // Trap Monster uses its effects used from there (Tiki Peace).
            if !card.is_monster() && !(eff.from == Some(Zone::Monster) && self.trap_monster_at(source)) {
                return false;
            }
            if (!m.position.is_face_up() && !eff.face_down)
                || (eff.once_per_turn && m.used_turn == Some(self.turn))
                || (eff.once_while_face_up && m.used_once)
            {
                return false;
            }
        }
        // A sigil's once-per-turn effects (Jin Trio).
        if source.loc == Location::Sigil && eff.once_per_turn && self.arc_used(source, eff.trigger) {
            return false;
        }
        if eff.trigger == Trigger::Ignition {
            let phases: &[Phase] = if eff.phases.is_empty() { &[Phase::Main1, Phase::Main2] } else { &eff.phases };
            if (source.player != self.turn_player && !eff.both_sides) || !phases.contains(&self.phase) {
                return false;
            }
        }
        true
    }
}
