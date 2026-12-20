//! Summoning, activating cards, and resolving the chain.

use super::*;

impl Duel {
    /// Return the card at `r` to its owner's hand.
    pub(super) fn bounce(&mut self, r: CardRef, ev: &mut Vec<Event>) {
        let before = std::mem::replace(&mut self.rds.to_hand, true);
        let taken = self.take(r, ev);
        self.rds.to_hand = before;
        if let Some((card, _, owner)) = taken {
            self.put_in_hand(owner, card, false, ev);
            if r.loc == Location::Monster {
                self.monster_to_hand(owner, card);
            }
        }
    }

    /// A monster went from the field to its owner's hand (Spring of
    /// Rebirth).
    pub(super) fn monster_to_hand(&mut self, owner: PlayerId, card: CardId) {
        if let Some(i) = self.players[owner].hand.iter().rposition(|&c| c == card) {
            self.happen(EventKind::MonsterToHand, owner, Some(CardRef::hand(owner, i)));
        }
    }

    /// Whether a static negates the effects of the monster at `victim`
    /// destroyed by battle with the one at `by` (Dark Ruler Ha Des,
    /// Ultimate Obedient Fiend, Diffusion Wave-Motion's attacker).
    pub(super) fn kill_negated(&self, by: CardRef, victim: CardRef) -> bool {
        if self.field_card(by).is_some_and(|m| m.attack_all_turn == Some(self.turn)) {
            return true;
        }
        self.statics().into_iter().any(|(owner, src, s)| match s {
            Static::NegateBattleKills { killer, victim: vf, needs } => {
                let killer_ok = match killer {
                    None => src == by,
                    Some(f) => self.matches(&CardFilter { include_self: true, ..*f }, owner, by, Some(src)),
                };
                killer_ok
                    && vf.is_none_or(|f| self.matches(&f, owner, victim, Some(src)))
                    && needs.is_none_or(|f| !self.candidates(&f, owner, Some(src)).is_empty())
            }
            _ => false,
        })
    }

    /// Whether a link targeting a monster with `NegateTargeting` is
    /// negated: `Some(destroy the card, the negating card if it negates only
    /// once, the negating card)`.
    pub(super) fn targeting_negated(&self, link: &Link) -> Option<(bool, Option<CardRef>, CardRef)> {
        let kind = self.card(link.card)?.kind;
        let single = link.targets.len() == 1;
        // Silent Swordsman LV3: only the opponent's; Rare Metalmorph: once.
        let applies = |owner: PlayerId, src: CardRef, opponent: bool, once: bool| {
            (!opponent || link.player != owner) && (!once || self.field_card(src).is_some_and(|f| !f.used_once))
        };
        link.targets.iter().find_map(|&(t, id)| {
            if t.loc != Location::Monster || self.card_at(t) != Some(id) {
                return None;
            }
            self.statics()
                .into_iter()
                .find_map(|(owner, src, s)| match s {
                    Static::NegateTargeting { kind: k, only, destroy, protects: None, opponent, once }
                        if src == t && k == kind && (single || !only) && applies(owner, src, opponent, once) =>
                    {
                        Some((destroy, once.then_some(src), src))
                    }
                    _ => None,
                })
                .or_else(|| {
                    // Frontier Wiseman: a card shielding other monsters.
                    self.statics().into_iter().find_map(|(owner, src, s)| match s {
                        Static::NegateTargeting { kind: k, only, destroy, protects: Some(f), opponent, once }
                            if k == kind
                                && (single || !only)
                                && applies(owner, src, opponent, once)
                                && self.matches(&f, owner, t, Some(src)) =>
                        {
                            Some((destroy, once.then_some(src), src))
                        }
                        _ => None,
                    })
                })
        })
    }

    /// `tp` Normal Summons or Sets the monster at `hand_idx` of their hand,
    /// tributing the monsters in `tributes` (see `tribute_options`); with
    /// `counts`, it is their Normal Summon for the turn. Returns the zone the
    /// monster went to.
    pub(super) fn summon(
        &mut self,
        tp: PlayerId,
        hand_idx: usize,
        tributes: &[usize],
        position: Position,
        counts: bool,
        ev: &mut Vec<Event>,
    ) -> usize {
        let turn = self.turn;
        self.pay_hand_cost(tp, ev);
        let refs: Vec<CardRef> = tributes.iter().map(|&z| crate::action::tribute_ref(tp, z)).collect();
        // Illusionary Tribute: Spells/Traps among them use it up.
        self.ss_spell_trap_tributed(tp, &refs);
        let mut tributed = Vec::new();
        self.tributed_for.clear();
        self.tributing = true;
        for r in refs {
            if let Some((card, proper, owner)) = self.take(r, ev) {
                self.put_in_grave(owner, card, proper, r, ev);
                ev.push(Event::Tribute { player: r.player, card });
                tributed.push(card);
                self.tributed_for.push((owner, card));
            }
        }
        self.tributing = false;
        // Court Audience: a Knight takes the extra Normal Summon first, so
        // the turn's own is still free (upstream: either order).
        let counts = counts && (position == Position::FaceDownDefense || !self.sigc_extra_first(tp, hand_idx));
        if counts {
            self.sigc_note_normal_summon(tp);
        }
        let card = self.players[tp].hand[hand_idx];
        self.level_down_left_hand(tp, card);
        let p = &mut self.players[tp];
        let card = p.hand.remove(hand_idx);
        let zone = p.free_monster_zone().expect("checked by legal_actions");
        let set = position == Position::FaceDownDefense;
        let mut fc = FieldCard::new(card, position, turn);
        if !set {
            fc.summoned_turn = Some(turn);
            fc.normal_summon_turn = Some(turn);
        }
        // What was Tributed for it (Maju Garzett, Guardian Tryce).
        fc.materials = tributed;
        fc.tributes = tributes.len() as u32;
        p.monsters[zone] = Some(fc);
        if counts {
            // Conscription Drum: the second is its extra one.
            if p.normal_summoned_this_turn {
                p.extra_normal_used = true;
            }
            p.normal_summoned_this_turn = true;
        }
        self.rds_summoned_from_hand(tp, zone, tributes.len());
        self.fet_summoned_from_hand(tp, zone, tributes.len());
        ev.push(Event::Summon { player: tp, card, zone, set });
        // Narrow Pass counts each player's Normal Summons and Sets.
        let limits: Vec<CardRef> = self
            .statics()
            .into_iter()
            .filter(|(_, _, s)| matches!(s, Static::SummonLimit { .. }))
            .map(|(_, src, _)| src)
            .collect();
        for src in limits {
            if let Some(f) = self.field_card_mut(src) {
                f.summons[tp] += 1;
            }
        }
        zone
    }

    /// A Normal Summon by `tp`, or an extra one (Ultimate Offering), which
    /// doesn't use up the Normal Summon; made as a link resolves, it can't
    /// be answered by summon negation, and the chain goes on.
    pub(super) fn normal_summon(&mut self, tp: PlayerId, hand_idx: usize, tributes: &[usize], position: Position, ev: &mut Vec<Event>) {
        let extra = self.extra_summon.take();
        let p = extra.unwrap_or(tp);
        self.ss_note_normal_summon(p, hand_idx, tributes);
        let zone = self.summon(p, hand_idx, tributes, position, extra.is_none(), ev);
        let r = CardRef::monster(p, zone);
        let card = self.card_at(r).expect("just summoned");
        if extra.is_some() {
            self.spawned.push(Todo::SummonDone { r, card, kind: SummonKind::Normal });
            // Chain Energy's cost can end the duel (and the chain) first.
            if self.is_over() {
                return;
            }
            self.resolve_chain(ev);
        } else {
            self.spawn_summoning(r, card, SummonKind::Normal);
        }
    }

    /// Activate a card from the hand, a Spell & Trap Zone, or a monster's
    /// effect: put a spell/trap face-up, pay the costs, add it to the chain
    /// and let the opponent respond.
    pub(super) fn activate(&mut self, source: CardRef, targets: &[CardRef], ev: &mut Vec<Event>) {
        // Usually the card's controller; the other player for an effect
        // usable from either side (Fusion Gate).
        let me = if is_field(source.loc) { self.prompt().player } else { source.player };
        let turn = self.turn;
        let id = self.card_at(source).expect("checked by legal_actions");
        let opened_by = self.window.map(|w| w.cause).filter(|_| self.chain.is_empty());
        let ((effect_idx, trigger), trigger_card) = match self.window {
            Some(w) => {
                let triggers = self.sanctuary_triggers(source, &self.window_triggers(me, w.cause));
                let tc = self.window_trigger_card(w.cause);
                (self.matching_trigger(me, source, id, targets, &triggers, tc), tc)
            }
            None => (
                self.matching_trigger(me, source, id, targets, &[Trigger::Activate, Trigger::Quick, Trigger::Ignition], None),
                None,
            ),
        };
        // Chain Energy: activating from the hand costs LP (after the
        // effect is matched, which counts that cost as still to pay).
        if source.loc == Location::Hand {
            self.pay_hand_cost(me, ev);
            // Makyura the Destructor allows 1 Trap Card from the hand.
            if self.card(id).is_some_and(|c| c.kind == CardKind::Trap) {
                self.players[me].hand_trap_turn = None;
            }
        }
        // Trapbound Idol, the Jammer curses: activating costs LP.
        let lp = self.activation_lp_cost(me, id, source);
        if lp > 0 {
            self.pay_lp(me, lp, ev);
        }
        let eff = self.card(id).expect("checked").effects[effect_idx].clone();
        // Serial Spell: the answered Spell's choices are its own.
        let eff = self.rds_copied(&eff, self.chain.len().checked_sub(1)).unwrap_or(eff);
        self.mark_effect_used(me, id, effect_idx);
        if !eff.no_chain {
            self.ioc_note_activation(me);
        }
        let event_count = match (self.window.map(|w| w.cause), self.chain_cause) {
            (Some(WindowCause::Event(h)), _) => h.count,
            (Some(WindowCause::Chain), Some(WindowCause::Event(h))) if matches!(trigger, Trigger::When { .. }) => h.count,
            _ => 0,
        };
        // The first link: what it answers stays open for the chain, and the
        // other player's turn to answer it is this chain.
        if let Some(c) = opened_by
            && !matches!(c, WindowCause::Chain | WindowCause::Summoning(_))
        {
            self.chain_cause = Some(c);
            self.todo.retain(|t| !matches!(t, Todo::Window { cause, .. } if *cause == c));
        }
        let answers =
            matches!(trigger, Trigger::OpponentActivates | Trigger::Chaining | Trigger::ChainingOwn).then(|| self.chain.len() - 1);
        // Negating a summon ends the chance to negate it.
        if trigger == Trigger::Summoning {
            self.summoning = None;
        }
        // Who the targets are, before moving the card shifts hand indices.
        let mut chosen: Vec<(CardRef, CardId)> = targets.iter().map(|&t| (t, self.card_at(t).unwrap_or_default())).collect();
        let data = self.card(id).expect("checked");
        // A Trap Monster's effect too (Tiki Peace).
        let is_monster = data.is_monster() || (source.loc == Location::Monster && self.trap_monster_at(source));
        let is_field = data.subtypes.contains(&Subtype::Field);
        // Spells activated from hand are placed face-up first: Field Spells in
        // the field zone (replacing the old one), others in a S/T zone. A
        // monster's effect leaves the monster where it is.
        // A card activation (from the hand or a Set card), not the effect of
        // a card already face-up on the field.
        let set_field = source.loc == Location::FieldZone
            && self.players[me].field_zone.as_ref().is_some_and(|s| !s.position.is_face_up());
        let card_activation = !is_monster
            && !eff.on_field
            && (source.loc == Location::Hand
                || set_field
                || (source.loc == Location::SpellTrap
                    && self.players[me].spell_traps[source.idx].as_ref().is_some_and(|s| !s.position.is_face_up())));
        // A face-up card's once-per-turn effect (a Continuous Spell, or a
        // Union monster equipped as an Equip Card).
        if eff.once_per_turn
            && !card_activation
            && matches!(source.loc, Location::SpellTrap | Location::FieldZone)
            && let Some(f) = self.field_card_mut(source)
        {
            f.used_turn = Some(turn);
        }
        let zone_ref = if is_monster {
            if source.loc == Location::Monster {
                let m = self.players[me].monsters[source.idx].as_mut().expect("checked");
                if eff.once_per_turn {
                    m.used_turn = Some(turn);
                }
                if eff.once_while_face_up {
                    m.used_once = true;
                }
            }
            source
        } else if set_field {
            // A Set Field Spell, turned face-up.
            if let Some(f) = self.players[me].field_zone.as_mut() {
                f.position = Position::FaceUpAttack;
            }
            ev.push(Event::FieldActivated { player: me, card: id });
            source
        } else if matches!(source.loc, Location::FieldZone | Location::Sigil) {
            // A face-up Field Spell's own effect, or a sigil's.
            if source.loc == Location::Sigil && eff.once_per_turn {
                self.arc_mark_used(source, trigger);
            }
            source
        } else if is_field {
            self.players[me].hand.remove(source.idx);
            if let Some(old) = self.players[me].field_zone.take() {
                self.put_in_grave(me, old.card, false, CardRef::field_zone(me), ev);
                ev.push(Event::SentToGrave { player: me, card: old.card });
            }
            self.players[me].field_zone = Some(FieldCard::new(id, Position::FaceUpAttack, turn));
            ev.push(Event::FieldActivated { player: me, card: id });
            CardRef::field_zone(me)
        } else if source.loc == Location::Hand {
            let p = &mut self.players[me];
            let card = p.hand.remove(source.idx);
            let zone = p.free_spell_trap_zone().expect("checked by legal_actions");
            let mut fc = FieldCard::new(card, Position::FaceUpAttack, turn);
            // Graverobber: using the opponent's card costs 2000 LP.
            let borrowed = p.borrowed.iter().position(|&c| c == card);
            if let Some(i) = borrowed {
                p.borrowed.remove(i);
                fc.owner = Some(opponent(me));
            }
            p.spell_traps[zone] = Some(fc);
            if borrowed.is_some() {
                self.change_lp(me, -2000, ev);
            }
            CardRef::spell_trap(me, zone)
        } else {
            let st = self.players[me].spell_traps[source.idx].as_mut().expect("checked by legal_actions");
            st.position = Position::FaceUpAttack;
            source
        };
        if source.loc == Location::Hand && !is_monster {
            for (t, _) in &mut chosen {
                if t.player == me && t.loc == Location::Hand && t.idx > source.idx {
                    t.idx -= 1;
                }
            }
        }
        self.window = None;
        ev.push(Event::Activate { player: me, card: id, targets: targets.to_vec(), link: self.chain.len() + 1 });
        if card_activation && self.card(id).is_some_and(|c| c.kind == CardKind::Spell) {
            self.spell_activated(me, zone_ref);
        }
        let refs: Vec<CardRef> = chosen.iter().map(|(r, _)| *r).collect();
        // A Fusion Summon's picks have no choices of their own (they come
        // from `fusion_options`): one list, as when a link resolves.
        let named = if eff.choose.is_empty() && !refs.is_empty() {
            vec![(String::new(), refs.clone())]
        } else {
            eff.split(&refs).into_iter().map(|(n, v)| (n.to_string(), v.to_vec())).collect()
        };
        let mut ctx = Ctx {
            zone_ref: (!is_monster).then_some(zone_ref),
            chosen: named,
            trigger_card,
            answers,
            procedure: eff.no_chain,
            event_count,
            ..Ctx::new(me, id, Some(zone_ref))
        };
        let before = self.effect_player.replace(me);
        ctx.paying = true;
        self.run_ops(&eff.cost, &mut ctx, ev);
        ctx.paying = false;
        if eff.no_chain {
            self.run_ops(&eff.operation, &mut ctx, ev);
            self.effect_player = before;
            // A sigil's effect at chaining: then the opponent may answer
            // the chain, as they could have.
            if trigger == Trigger::ChainingOwn && source.loc == Location::Sigil && !self.chain.is_empty() {
                self.offer(opponent(me), WindowCause::Chain, false, ev);
            }
            return;
        }
        self.effect_player = before;
        // Fake Trap: show the set cards the answered link would destroy and
        // flag the Traps it would destroy (other than this card).
        let mut protects = Vec::new();
        if let Some(i) = answers
            && eff.operation.iter().any(|o| matches!(o, Operation::ProtectTraps))
        {
            for r in self.link_destroys(&self.chain[i]) {
                if r.player != me || r == zone_ref || protects.iter().any(|&(p, _)| p == r) {
                    continue;
                }
                let Some(fc) = self.field_card(r) else { continue };
                let card = fc.card;
                if !fc.position.is_face_up() {
                    ev.push(Event::Revealed { player: me, card });
                }
                let is_trap = self.card(card).is_some_and(|c| c.kind == CardKind::Trap);
                if r.loc == Location::SpellTrap && is_trap {
                    protects.push((r, card));
                }
            }
        }
        self.chain.push(Link {
            player: me,
            source: zone_ref,
            card: id,
            trigger,
            targets: chosen,
            trigger_card,
            trigger_id: trigger_card.and_then(|r| self.card_at(r)),
            answers,
            negated: false,
            protects,
            cost_atk: ctx.cost_atk,
            card_activation,
            call: None,
            declared: Vec::new(),
            event_count,
            forced: None,
            effect: effect_idx,
        });
        // Great Dezard, Fushioh Richie: a Spell/Trap that targets them is
        // negated and destroyed.
        let dezard = self.chain.last().and_then(|l| l.targets.iter().find(|&&(t, _)| self.negates_targeting(t)).map(|&(_, by)| by));
        if card_activation && let Some(by) = dezard {
            let i = self.chain.len() - 1;
            self.chain[i].negated = true;
            ev.push(Event::Negated { player: me, card: id, by: Some(by) });
            if self.card_at(zone_ref) == Some(id) {
                self.destroy(zone_ref, ev);
            }
        }
        // Rogue sigil Solemn Relic.
        self.sigr_chained(ev);
        // Big Shield Gardna: a Spell that targets only it is answered at
        // once (a mandatory Quick Effect, EVENT_CHAINING).
        if card_activation
            && self.card(id).is_some_and(|c| c.kind == CardKind::Spell)
            && let Some(&[(t, tid)]) = self.chain.last().map(|l| l.targets.as_slice())
            && t.loc == Location::Monster
            && self.card_at(t) == Some(tid)
            && let Some(eff) = self.effect(tid, Trigger::TargetedBySpell)
            && !self.negated_at(t)
            && !self.target_options(eff, t.player, t, Some(zone_ref)).is_empty()
        {
            self.todo.push_front(Todo::Effect(Pending {
                player: t.player,
                source: t,
                card: tid,
                trigger: Trigger::TargetedBySpell,
                trigger_card: Some(zone_ref),
                trigger_id: self.card_at(zone_ref),
                event_count: 0,
            }));
            return self.advance(ev);
        }
        // Rogue sigil Agents of Heaven: its holder's effect "at chaining"
        // (EVENT_CHAINING) comes before anyone can answer.
        if self.sigf_at_chaining(me) {
            return self.offer(me, WindowCause::Chain, false, ev);
        }
        self.offer(opponent(me), WindowCause::Chain, false, ev);
    }

    /// Whether the face-up monster at `r` negates Spells/Traps that target
    /// it (Great Dezard, once it has destroyed enough monsters by battle).
    pub(super) fn negates_targeting(&self, r: CardRef) -> bool {
        r.loc == Location::Monster
            && self.field_card(r).is_some_and(|m| {
                m.position.is_face_up()
                    && self.own_statics(r).into_iter().any(|s| {
                        matches!(s, Static::NegateTargetingSpellTraps { kills_min } if m.total_kills >= kills_min)
                    })
            })
    }

    /// The trigger (of `triggers`) of the effect of `id` that allows
    /// `targets` from `source`.
    pub(super) fn matching_trigger(
        &self,
        me: PlayerId,
        source: CardRef,
        id: CardId,
        targets: &[CardRef],
        triggers: &[Trigger],
        trigger_card: Option<CardRef>,
    ) -> (usize, Trigger) {
        self.find_trigger(me, source, id, targets, triggers, trigger_card).expect("checked by legal_actions")
    }

    /// [`Self::matching_trigger`], `None` if no effect allows it.
    fn find_trigger(
        &self,
        me: PlayerId,
        source: CardRef,
        id: CardId,
        targets: &[CardRef],
        triggers: &[Trigger],
        trigger_card: Option<CardRef>,
    ) -> Option<(usize, Trigger)> {
        let card = self.card(id)?;
        card.effects
            .iter()
            .enumerate()
            .filter(|(_, e)| triggers.contains(&e.trigger) && self.usable(e, card, source))
            .filter(|(_, e)| me == source.player || e.both_sides || e.event_player)
            .find(|(_, e)| self.target_options(e, me, source, trigger_card).iter().any(|t| t == targets))
            .map(|(i, e)| (i, e.trigger))
    }

    /// The effect `Action::Activate { source, targets }` would use if taken
    /// now: what a prompt asks before it is used (its `ask`).
    pub fn activation_effect(&self, source: CardRef, targets: &[CardRef]) -> Option<&EffectDecl> {
        // An effect waiting on its user (a "you can" trigger, a flip).
        if let Some(c) = self.choosing.filter(|c| c.source == source) {
            return self.effect(c.card, c.trigger);
        }
        let id = self.card_at(source)?;
        let me = if is_field(source.loc) { self.prompt().player } else { source.player };
        let (i, _) = match self.window {
            Some(w) => {
                let triggers = self.sanctuary_triggers(source, &self.window_triggers(me, w.cause));
                self.find_trigger(me, source, id, targets, &triggers, self.window_trigger_card(w.cause))
            }
            None => self.find_trigger(me, source, id, targets, &[Trigger::Activate, Trigger::Quick, Trigger::Ignition], None),
        }?;
        self.card(id)?.effects.get(i)
    }

    /// Resolve the chain, last link first.
    pub(super) fn resolve_chain(&mut self, ev: &mut Vec<Event>) {
        // Resuming after a coin call: the chain was announced already.
        if self.suspended.is_none()
            && self.vm_suspended.is_none()
            && self.sigf.archfiend_die.is_none()
            && !self.tlm_calling()
            && self.chain.last().is_none_or(|l| l.call.is_none() && l.declared.is_empty())
        {
            ev.push(Event::ChainResolving { links: self.chain.len() });
            self.announced_link = None;
        }
        // Resuming a scripted link after a pick.
        if let Some((st, mut ctx)) = self.vm_suspended.take() {
            let link = self.chain.pop().expect("a suspended link");
            let eff = self.link_effect(&link).cloned().expect("it was resolving");
            if !self.script_resume(&link, &eff, st, &mut ctx, ev) {
                return;
            }
        }
        // Resuming after a pick: the rest of that link's operations.
        if let Some((ops, mut ctx)) = self.suspended.take() {
            let link = self.chain.pop().expect("a suspended link");
            let eff = self.link_effect(&link).cloned().expect("it was resolving");
            let eff = self.rds_copied(&eff, link.answers).unwrap_or(eff);
            if !self.run_link(&link, &eff, &ops, &mut ctx, ev) {
                return;
            }
        }
        while let Some(link) = self.chain.pop() {
            if self.is_over() {
                self.chain.clear();
                break;
            }
            let link_idx = self.chain.len();
            // Announce the link once (it may come back here after a coin
            // call or a chosen die).
            if self.announced_link != Some((link_idx + 1, link.card)) {
                self.announced_link = Some((link_idx + 1, link.card));
                ev.push(Event::ChainLink { player: link.player, card: link.card, link: link_idx + 1, negated: link.negated });
            }
            if link.negated {
                continue;
            }
            let Some(eff) = self.link_effect(&link).cloned() else { continue };
            // Serial Spell: the effect of the Spell it answered.
            let eff = self.rds_copied(&eff, link.answers).unwrap_or(eff);
            // A Spell/Trap negated on the field (Jinzo, Imperial Order)
            // resolves without effect.
            let here = matches!(link.source.loc, Location::SpellTrap | Location::FieldZone)
                && self.card_at(link.source) == Some(link.card);
            if here && self.negated_at(link.source) {
                self.after_resolving(&link, &eff, false, ev);
                continue;
            }
            // Iron Silence: its holder's monster effects, wherever they were
            // activated.
            if link.source.loc != Location::Sigil
                && self.card(link.card).is_some_and(|c| c.is_monster())
                && let Some(by) = self
                    .raw_statics()
                    .iter()
                    .find(|(o, _, s)| *o == link.player && *s == Static::SilenceOwnMonsters)
                    .map(|(_, src, _)| self.card_at(*src))
            {
                ev.push(Event::Negated { player: link.player, card: link.card, by });
                self.after_resolving(&link, &eff, false, ev);
                continue;
            }
            // Rogue sigils Traps No More, Spells No More: wherever it is.
            if let Some(by) = self.sigr_activation_negated(&link) {
                ev.push(Event::Negated { player: link.player, card: link.card, by });
                self.after_resolving(&link, &eff, false, ev);
                continue;
            }
            // The Archfiends' dice, Gora Turtle of Illusion, Rod of Silence -
            // Kay'est.
            let dice = link.declared.is_empty() && link.call.is_none();
            if self.protected_from(&link, dice, ev) {
                self.after_resolving(&link, &eff, false, ev);
                continue;
            }
            // Divine Gambler: an Archfiend's die is being chosen.
            if self.gambling.is_some() {
                self.chain.push(link);
                return;
            }
            // The End of Anubis: effects in or on a GY do nothing.
            // Freed the Matchless General, Tyrant Dragon, Chaos Command
            // Magician: an effect targeting them is negated (and the card
            // destroyed).
            if link.declared.is_empty()
                && let Some((destroy, once, src)) = self.targeting_negated(&link)
            {
                if let Some(m) = once.and_then(|r| self.field_card_mut(r)) {
                    m.used_once = true;
                }
                ev.push(Event::Negated { player: link.player, card: link.card, by: self.card_at(src) });
                if destroy && is_field(link.source.loc) && self.card_at(link.source) == Some(link.card) {
                    self.destroy(link.source, ev);
                }
                self.after_resolving(&link, &eff, false, ev);
                continue;
            }
            // Rogue sigil Boss Monster: once per Duel, the opponent's effect
            // targeting a monster it protects (and the card).
            if link.declared.is_empty()
                && let Some((destroy, protected, atk, by)) = self.sigb_targeting_negated(&link, &eff)
            {
                ev.push(Event::Negated { player: link.player, card: link.card, by });
                if destroy && is_field(link.source.loc) && self.card_at(link.source) == Some(link.card) {
                    self.destroy(link.source, ev);
                }
                // Overwhelming Power: then the targeted monsters gain ATK.
                for r in protected.into_iter().filter(|_| atk != 0) {
                    if let Some(m) = self.field_card_mut(r) {
                        m.boosts.push(TempBoost { atk, def: 0, until: None, battle: false, battle_phase: false, face_up: false });
                    }
                }
                self.after_resolving(&link, &eff, false, ev);
                continue;
            }
            if self.ast_link_negated(&link, &eff) {
                self.after_resolving(&link, &eff, false, ev);
                continue;
            }
            // Declarations (Duel.AnnounceRace ...): stop until each is made.
            if let Some(d) = eff.declare.get(link.declared.len()) {
                let who = players_for(d.by, link.player)[0];
                self.declaring = Some(who);
                self.chain.push(link);
                if !self.declare_options().is_empty() {
                    return;
                }
                // Nothing can be declared: the effect does nothing.
                self.declaring = None;
                let link = self.chain.pop().expect("just pushed");
                self.after_resolving(&link, &eff, false, ev);
                continue;
            }
            // A coin to call (Duel.AnnounceCoin): stop until it is called.
            if link.call.is_none() && calls_coin(&eff.operation) {
                self.calling = Some(link.player);
                self.chain.push(link);
                return;
            }
            // Lucky Chance: its controller calls the toss too.
            if self.tlm_lucky_call(&link, &eff, link_idx) {
                self.chain.push(link);
                return;
            }
            // Bait Doll: a forced trap with something to choose; its
            // controller chooses before it resolves.
            if link.forced.is_none()
                && eff.operation.iter().any(|o| matches!(o, Operation::ForceActivate { .. }))
                && let Some(&(r, id)) = link.targets.first()
                && self.card_at(r) == Some(id)
                && self.field_card(r).is_some_and(|f| !f.position.is_face_up())
                && self.forced_effect(r).is_some_and(|e| !e.choose.is_empty())
            {
                self.forcing = Some((r.player, r));
                self.chain.push(link);
                return;
            }
            // A card chosen in the Deck that moved within it (another search
            // on the chain shuffled it: Sangan and Witch of the Black Forest
            // on one chain): the same card, where it is now. ygopro picks a
            // search's card as it resolves.
            let mut targets: Vec<(CardRef, CardId)> = Vec::with_capacity(link.targets.len());
            for &(r, id) in &link.targets {
                let r = if r.loc == Location::Deck && self.card_at(r) != Some(id) {
                    let deck = &self.players[r.player].deck;
                    (0..deck.len())
                        .rev()
                        .map(|i| CardRef::new(r.player, Location::Deck, i))
                        .find(|t| deck[t.idx] == id && !targets.iter().any(|(u, _)| u == t))
                        .unwrap_or(r)
                } else {
                    r
                };
                targets.push((r, id));
            }
            // Targets that are still there; each choice's part on its own.
            let refs: Vec<CardRef> = targets.iter().map(|(r, _)| *r).collect();
            let valid = |d: &Self, r: &CardRef| targets.iter().any(|(t, id)| t == r && d.card_at(*r) == Some(*id));
            // The Hex-Sealed Fusions' materials were Tributed as the cost.
            let whole = eff.all_targets
                || eff.operation.iter().any(|o| {
                    matches!(o, Operation::FusionSummon { tribute: false, .. } | Operation::RitualSummon | Operation::RitualSummonExact)
                });
            let chosen: Vec<(String, Vec<CardRef>)> = if whole {
                // A fusion or ritual needs every one of its cards.
                if refs.iter().all(|r| valid(self, r)) { vec![(String::new(), refs)] } else { vec![] }
            } else {
                eff.split(&refs)
                    .into_iter()
                    // Cards paid as a cost ("cost") are gone but still count.
                    .map(|(n, part)| (n.to_string(), part.iter().copied().filter(|r| n == "cost" || valid(self, r)).collect()))
                    .collect()
            };
            if whole && chosen.is_empty() {
                self.after_resolving(&link, &eff, false, ev);
                continue;
            }
            let on_field = matches!(link.source.loc, Location::SpellTrap | Location::FieldZone);
            let zone_ref = (on_field && self.card_at(link.source) == Some(link.card)).then_some(link.source);
            let mut ctx = Ctx {
                zone_ref,
                chosen,
                trigger_card: link.trigger_card.map(|r| match link.trigger_id {
                    Some(id) if self.card_at(r) != Some(id) => self.relocate(r, id).unwrap_or(r),
                    _ => r,
                }),
                answers: link.answers,
                link: Some(link_idx),
                protects: link.protects.clone(),
                cost_atk: link.cost_atk,
                negating_summon: link.trigger == Trigger::Summoning,
                call: link.call,
                declared: link.declared.clone(),
                event_count: link.event_count,
                forced: link.forced.clone(),
                target_ids: targets.iter().map(|&(_, id)| id).collect(),
                ..Ctx::new(link.player, link.card, Some(link.source))
            };
            // Mystical Refpanel: the Spell's effect is applied to the other
            // player.
            if self.tlm_reflected(link_idx) {
                ctx.me = opponent(ctx.me);
            }
            // A card that stays keeps its declarations (DNA Surgery), and so
            // does a monster whose effect declares for its own lasting
            // effect (The Hunter with 7 Weapons).
            if !link.declared.is_empty()
                && link.card_activation
                && let Some(f) = zone_ref.and_then(|z| self.field_card_mut(z))
            {
                f.declared = link.declared.clone();
            } else if !link.declared.is_empty()
                && !eff.statics.is_empty()
                && link.source.loc == Location::Monster
                && self.card_at(link.source) == Some(link.card)
                && let Some(f) = self.field_card_mut(link.source)
            {
                f.declared = link.declared.clone();
            }
            // A sigil keeps what it declared for its lasting effect
            // (Unstable DNA's Type and Attribute).
            if !link.declared.is_empty() && !eff.statics.is_empty() && link.source.loc == Location::Sigil {
                self.sigf_keep_declared(link.source, link.declared.clone());
            }
            // YGOScript: the VM resolves it.
            if eff.script.is_some() {
                if !self.script_resolve(&link, &eff, &targets, &mut ctx, ev) {
                    return;
                }
                continue;
            }
            let ops = bind(&eff.operation, &link.declared);
            if !self.run_link(&link, &eff, &ops, &mut ctx, ev) {
                return;
            }
        }
        self.chain_cause = None;
        self.damage_changes.clear();
        self.tlm_chain_resolved();
        // Cards kept on the field for the chain leave now.
        self.replacements.clear();
        self.spared.clear();
        self.sod_chain_over();
        self.rds_chain_over();
        for (r, card) in std::mem::take(&mut self.leave_at_chain_end) {
            if self.card_at(r) == Some(card) {
                self.send_spell_trap_to_grave(r.player, r.idx, ev);
            }
        }
        self.flush_spawned();
    }

    /// Run a link's operations; `false`: they stopped for a pick (the link
    /// goes back on the chain until it is made).
    pub(super) fn run_link(&mut self, link: &Link, eff: &EffectDecl, ops: &[Operation], ctx: &mut Ctx, ev: &mut Vec<Event>) -> bool {
        let before = self.effect_player.replace(link.player);
        self.run_ops(ops, ctx, ev);
        self.effect_player = before;
        if self.link_waiting() {
            self.chain.push(link.clone());
            return false;
        }
        // Spirit Reaper: destroyed once an effect that targeted it resolved.
        let refs: Vec<CardRef> = link.targets.iter().map(|(r, _)| *r).collect();
        let targeted: Vec<CardRef> = eff
            .split(&refs)
            .into_iter()
            .filter(|(n, _)| *n != "cost")
            .flat_map(|(_, v)| v.iter().copied())
            .filter(|&r| {
                link.targets.iter().any(|&(t, id)| t == r && self.card_at(r) == Some(id))
                    && r.loc == Location::Monster
                    && self.field_card(r).is_some_and(|m| m.position.is_face_up())
                    && self.own_statics(r).contains(&Static::DiesWhenTargeted)
            })
            .collect();
        for r in targeted {
            self.destroy(r, ev);
        }
        self.refresh_locks();
        // A Spell Card's activation resolved: Spell Counters for the cards
        // that collect them.
        if link.card_activation && self.card(link.card).is_some_and(|c| c.kind == CardKind::Spell) {
            self.spell_resolved();
        }
        // (Double Spell's borrowed Spell staying doesn't keep Double Spell.)
        self.after_resolving(link, eff, ctx.stays && ctx.card == link.card, ev);
        self.ioc_link_resolved(link);
        self.tlm_link_resolved(ctx.link, ev);
        true
    }

    /// Place a Spell Counter on each face-up card that gets one when a
    /// Spell resolves.
    pub(super) fn spell_resolved(&mut self) {
        for p in 0..2 {
            let refs: Vec<CardRef> = (0..MONSTER_ZONES)
                .map(|z| CardRef::monster(p, z))
                .chain((0..SPELL_TRAP_ZONES).map(|z| CardRef::spell_trap(p, z)))
                .chain(std::iter::once(CardRef::field_zone(p)))
                .collect();
            for r in refs {
                let gets = self.own_statics(r).iter().any(|s| matches!(s, Static::SpellCounter { from_spells: true, .. }));
                if gets
                    && self.counter_room(r) > 0
                    && let Some(f) = self.field_card_mut(r)
                {
                    f.spell_counters += 1;
                }
            }
        }
    }

    /// A resolved spell/trap goes to the GY unless it stays on the field.
    pub(super) fn after_resolving(&mut self, link: &Link, eff: &EffectDecl, stays: bool, ev: &mut Vec<Event>) {
        if !link.card_activation || link.source.loc != Location::SpellTrap || self.card_at(link.source) != Some(link.card) {
            return;
        }
        let continuous = self.card(link.card).is_some_and(|c| c.subtypes.contains(&Subtype::Continuous));
        if stays || eff.is_lasting() || continuous {
            return;
        }
        if eff.shuffle_into_deck {
            let (p, z) = (link.source.player, link.source.idx);
            if let Some(st) = self.players[p].spell_traps[z].take() {
                self.players[p].deck.push(st.card);
                ev.push(Event::ReturnedToDeck { player: p, card: st.card, bottom: false });
                self.shuffle_deck(p);
                ev.push(Event::DeckShuffled { player: p });
            }
            return;
        }
        // Rogue sigil Spell Ambush: to the hand instead.
        if self.sigf_ambush_return(link, ev) {
            return;
        }
        self.send_spell_trap_to_grave(link.source.player, link.source.idx, ev);
    }
}
