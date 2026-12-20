//! What the player prompted may do: the legal actions, the effects they
//! can activate now, and those effects' targets.

use super::*;

impl Duel {
    /// Every action the prompted player may take now.
    pub fn legal_actions(&self) -> Vec<Action> {
        if self.is_over() {
            return Vec::new();
        }
        if let Some(p) = &self.picking {
            return p.options.iter().map(|&card| Action::Pick { card }).collect();
        }
        if self.choosing_player.is_some() {
            return vec![Action::ChoosePlayer { opponent: false }, Action::ChoosePlayer { opponent: true }];
        }
        if self.choosing_position.is_some() {
            return vec![Action::ChoosePosition { defense: false }, Action::ChoosePosition { defense: true }];
        }
        if let Some(attacker) = self.replaying {
            let mut out = vec![Action::Pass];
            out.extend(self.attack_targets(attacker).into_iter().map(|target| Action::Attack { attacker, target }));
            return out;
        }
        if let Some(c) = self.choosing {
            let Some(eff) = self.card(c.card).and_then(|d| d.effects.get(c.effect)) else { return vec![Action::Pass] };
            let mut out: Vec<Action> = self
                .target_options(eff, c.player, c.source, c.trigger_card)
                .into_iter()
                .map(|targets| Action::Activate { source: c.source, targets })
                .collect();
            if eff.optional || out.is_empty() {
                out.push(Action::Pass);
            }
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
            Phase::Draw | Phase::Standby => out.push(Action::NextPhase),
            Phase::Main1 | Phase::Main2 => {
                out.push(Action::NextPhase);
                if self.phase == Phase::Main1 && self.turn > 1 {
                    out.push(Action::ToEndPhase);
                }
                if !me.normal_summoned_this_turn {
                    self.summon_actions(tp, &mut out);
                }
                for (zone, m) in me.monsters.iter().enumerate() {
                    let Some(m) = m else { continue };
                    let r = CardRef::monster(tp, zone);
                    if m.placed_turn >= self.turn || m.position_changed_this_turn || self.locked(r).is_some() {
                        continue;
                    }
                    if m.position == Position::FaceDownDefense {
                        out.push(Action::FlipSummon { zone });
                    } else if !m.attacked_this_turn {
                        out.push(Action::ChangePosition { zone });
                    }
                }
                for (hand_idx, &id) in me.hand.iter().enumerate() {
                    let Some(card) = self.card(id) else { continue };
                    if card.is_monster() {
                        continue;
                    }
                    if card.subtypes.contains(&Subtype::Field) || me.free_spell_trap_zone().is_some() {
                        out.push(Action::SetSpellTrap { hand_idx });
                    }
                }
            }
            Phase::Battle => {
                out.push(Action::NextPhase);
                for zone in 0..MONSTER_ZONES {
                    if self.may_attack(CardRef::monster(tp, zone)) {
                        out.extend(self.attack_targets(zone).into_iter().map(|target| Action::Attack { attacker: zone, target }));
                    }
                }
            }
            Phase::End => out.push(Action::EndTurn),
        }
        out.extend(self.activations(tp, None));
        out
    }

    /// `p`'s Normal Summons and Sets of the monsters in their hand, with
    /// each way to Tribute for them.
    fn summon_actions(&self, p: PlayerId, out: &mut Vec<Action>) {
        for (hand_idx, &id) in self.players[p].hand.iter().enumerate() {
            let Some(card) = self.card(id) else { continue };
            if !card.can_normal_summon() || self.special_only(id) {
                continue;
            }
            for tributes in self.tribute_options(p, card.tributes_required()) {
                out.push(Action::NormalSummon { hand_idx, tributes: tributes.clone() });
                out.push(Action::SetMonster { hand_idx, tributes });
            }
        }
    }

    /// Whether `id` can only be Special Summoned (`summon_condition:
    /// special_only(by = ...)`: Harpie Lady Sisters).
    pub(super) fn special_only(&self, id: CardId) -> bool {
        self.db.script(id).is_some_and(|s| !s.special_only.is_empty())
    }

    /// Every way for `p` to Tribute `n` of their monsters (zones), leaving
    /// a zone to summon to.
    pub(super) fn tribute_options(&self, p: PlayerId, n: usize) -> Vec<Vec<usize>> {
        let me = &self.players[p];
        let occupied: Vec<usize> = (0..MONSTER_ZONES).filter(|&z| me.monsters[z].is_some()).collect();
        match n {
            0 if me.free_monster_zone().is_some() => vec![vec![]],
            0 => vec![],
            _ => combinations(&occupied, n),
        }
    }

    /// The effect of the card `id` at `source` its controller could use
    /// now (whatever its targets), with its index: a Spell's activation, a
    /// Set Trap's, a monster's ignition or quick effect.
    pub(super) fn usable_effect(&self, source: CardRef, id: CardId) -> Option<(usize, &EffectDecl)> {
        let card = self.card(id)?;
        let p = source.player;
        let open = self.window.is_none() && self.chain.is_empty() && self.picking.is_none();
        let own_main = open && p == self.turn_player && matches!(self.phase, Phase::Main1 | Phase::Main2);
        let face_down = self.field_card(source).is_some_and(|f| !f.position.is_face_up());
        let set_before = self.field_card(source).is_some_and(|f| f.placed_turn < self.turn);
        card.effects.iter().enumerate().find(|(_, e)| match (card.kind, source.loc, e.trigger) {
            // A Spell from the hand or Set: Normal ones in your Main Phase,
            // Quick-Play ones in your turn (Set: in either, from the next turn).
            (CardKind::Spell, Location::Hand, Trigger::Activate) => own_main,
            (CardKind::Spell, Location::Hand, Trigger::Quick) => p == self.turn_player,
            (CardKind::Spell, Location::SpellTrap | Location::FieldZone, Trigger::Activate) => own_main && face_down,
            (CardKind::Spell, Location::SpellTrap, Trigger::Quick) => face_down && (set_before || p == self.turn_player),
            // A Trap: Set, from the turn after.
            (CardKind::Trap, Location::SpellTrap, Trigger::Quick | Trigger::OpponentSummon) => face_down && set_before,
            (CardKind::Monster, Location::Monster, Trigger::Ignition) => own_main && !face_down && !e.from_hand,
            // `from: hand;` (Cocoon of Evolution).
            (CardKind::Monster, Location::Hand, Trigger::Ignition) => own_main && e.from_hand,
            (CardKind::Monster, Location::Monster, Trigger::Quick) => !face_down,
            _ => false,
        })
    }

    /// The `Activate` actions `p` has now; `cause`: the window they answer
    /// (`None`: they act freely).
    fn activations(&self, p: PlayerId, cause: Option<WindowCause>) -> Vec<Action> {
        let pl = &self.players[p];
        let mut sources: Vec<CardRef> = (0..pl.hand.len()).map(|i| CardRef::hand(p, i)).collect();
        sources.extend((0..SPELL_TRAP_ZONES).filter(|&z| pl.spell_traps[z].is_some()).map(|z| CardRef::spell_trap(p, z)));
        sources.extend(pl.field_zone.iter().map(|_| CardRef::field_zone(p)));
        sources.extend((0..MONSTER_ZONES).filter(|&z| pl.monsters[z].is_some()).map(|z| CardRef::monster(p, z)));
        let mut out = Vec::new();
        for source in sources {
            let Some(id) = self.card_at(source) else { continue };
            let Some((_, eff)) = self.usable_effect(source, id) else { continue };
            // A window takes only Spell Speed 2 (and, after a summon, the
            // traps that answer it).
            let summoned = match cause {
                None => None,
                Some(c) => match (c, eff.trigger) {
                    (_, Trigger::Quick) => None,
                    (WindowCause::Summon(r), Trigger::OpponentSummon) => Some(r),
                    (WindowCause::Chain, Trigger::OpponentSummon) => match self.chain_cause {
                        Some(WindowCause::Summon(r)) => Some(r),
                        _ => continue,
                    },
                    _ => continue,
                },
            };
            if cause.is_none() && eff.trigger == Trigger::OpponentSummon {
                continue;
            }
            if let Some(r) = summoned {
                let special = self.field_card(r).is_some_and(|m| m.special);
                if r.player == p || eff.special_summon.is_some_and(|s| s != special) {
                    continue;
                }
            }
            // A Spell from the hand needs a zone to go to.
            let field = self.card(id).is_some_and(|c| c.subtypes.contains(&Subtype::Field));
            if source.loc == Location::Hand && !field && pl.free_spell_trap_zone().is_none() {
                continue;
            }
            for targets in self.target_options(eff, p, source, summoned) {
                out.push(Action::Activate { source, targets });
            }
        }
        out
    }

    /// What `p` can activate in a window opened for `cause`.
    pub(super) fn responses(&self, p: PlayerId, cause: WindowCause) -> Vec<Action> {
        if matches!(cause, WindowCause::DamageCalc { .. }) {
            return Vec::new();
        }
        self.activations(p, Some(cause))
    }

    /// Whether `p` stops at a window opened for `cause`.
    pub(super) fn wants_window(&self, p: PlayerId, cause: WindowCause) -> bool {
        self.stop_always[p] || !self.responses(p, cause).is_empty()
    }

    /// Every target list `eff` (of the card at `source`) can be activated
    /// with; empty when it can't be.
    pub(super) fn target_options(&self, eff: &EffectDecl, me: PlayerId, source: CardRef, trigger_card: Option<CardRef>) -> Vec<Vec<CardRef>> {
        if !self.script_conditions_hold(eff, me, Some(source), trigger_card) {
            return Vec::new();
        }
        if eff.is_fusion() {
            return self.fusion_options(me);
        }
        self.script_target_options(eff, me, source, trigger_card)
    }

    /// Polymerization's choices: a Fusion Monster in `p`'s Extra Deck, then
    /// its Fusion Materials (one card for each it names) from their hand
    /// or field.
    pub(super) fn fusion_options(&self, p: PlayerId) -> Vec<Vec<CardRef>> {
        let pl = &self.players[p];
        let pool: Vec<CardRef> = (0..pl.hand.len())
            .map(|i| CardRef::hand(p, i))
            .chain((0..MONSTER_ZONES).filter(|&z| pl.monsters[z].is_some()).map(|z| CardRef::monster(p, z)))
            .collect();
        let mut out = Vec::new();
        for (i, &fusion) in pl.extra.iter().enumerate() {
            let Some(materials) = self.db.script(fusion).map(|s| s.materials.clone()).filter(|m| !m.is_empty()) else { continue };
            let mut sets: Vec<Vec<CardRef>> = vec![Vec::new()];
            for want in materials {
                sets = sets
                    .into_iter()
                    .flat_map(|picked| {
                        let free: Vec<CardRef> =
                            pool.iter().copied().filter(|r| !picked.contains(r) && self.card_at(*r) == Some(want)).collect();
                        free.into_iter()
                            .map(|r| {
                                let mut next = picked.clone();
                                next.push(r);
                                next
                            })
                            .collect::<Vec<_>>()
                    })
                    .collect();
            }
            for mut set in sets {
                // Each set of cards once, in any order.
                set.sort_by_key(|r| (r.loc as u8, r.idx));
                // The Fusion Monster needs a zone: a material on the field
                // frees one.
                if pl.free_monster_zone().is_none() && !set.iter().any(|r| r.loc == Location::Monster) {
                    continue;
                }
                let mut targets = vec![CardRef::extra(p, i)];
                targets.extend(set);
                if !out.contains(&targets) {
                    out.push(targets);
                }
                if out.len() >= MAX_OPTIONS {
                    return out;
                }
            }
        }
        out
    }
}
