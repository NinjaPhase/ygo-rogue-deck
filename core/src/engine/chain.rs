//! Activating cards, the chain and its windows, triggered effects, and
//! summoning.

use super::*;
use crate::script::op::rule;

impl Duel {
    /// Activate the effect of the card at `source` with these targets: a
    /// Spell from the hand goes face-up to the field first (a Field Spell
    /// to the Field Zone), a Set card is turned face-up. A new link goes on
    /// the chain and the opponent may respond.
    pub(super) fn activate(&mut self, source: CardRef, targets: &[CardRef], ev: &mut Vec<Event>) {
        // An effect granted for the turn (Last Will's summon): used now,
        // once, with no chain.
        if let Some(k) = self.grant_at(source) {
            let g = self.grants.remove(k);
            self.resolve_unchained(g.player, source, g.card, g.effect, Trigger::Granted, targets, false, ev);
            return;
        }
        let Some(id) = self.card_at(source) else { return };
        // Fusion Gate: the turn player's effect, whoever controls it.
        // (Ectoplasmer's End Phase effect is the turn player's too, but it
        // triggers: `phase_triggers`.)
        let either = is_field(source.loc) && self.card(id).is_some_and(|c| c.effects.iter().any(|e| e.either_player && e.during.is_none()));
        let both = is_field(source.loc) && self.card(id).is_some_and(|c| c.effects.iter().any(|e| e.both_players));
        let me = if both { self.acting_player() } else if either { self.turn_player } else { source.player };
        let Some((_, first)) = self.usable_effect(source, id) else { return };
        // Graverobber's card: using it costs 2000 damage.
        if first.trigger != Trigger::Procedure
            && let Some(uid) = self.tracked(source).map(|t| t.uid)
            && let Some(i) = self.borrowed.iter().position(|&(c, p)| c == uid && p == me)
        {
            self.borrowed.remove(i);
            let before = self.effect_player.replace(me);
            self.take_damage(me, 2000, false, ev);
            self.effect_player = before;
        }
        let several = self.ignition_choice(source, id);
        let only = several.as_ref().and_then(|e| e.first().copied()).and_then(|i| self.card(id)?.effects.get(i).map(|e| (i, e)));
        let Some((effect, eff)) = only.or_else(|| self.usable_effect(source, id)) else { return };
        // A Union Monster as an Equip Card: which effect, if it has more
        // than one to use.
        if eff.from_union || several.is_some() {
            let effects = several.unwrap_or_else(|| self.union_effects(source, id));
            if effects.len() > 1 {
                let labels = effects.iter().map(|&i| self.card(id).and_then(|c| c.effects[i].ask.clone()).unwrap_or_default()).collect();
                let values = (0..effects.len() as u16).collect();
                self.lasting.effect_choice = Some((source, effects));
                self.declaring = Some((me, id, DeclareKind::Option, labels, values));
                return;
            }
        }
        let once_as_union = eff.once_as_union;
        let trigger = eff.trigger;
        let field_effect = eff.field_effect;
        let once = eff.once_while_face_up;
        let per_copy = eff.once_per_turn;
        let eff_unchained = eff.maintenance;
        // Spelleater: the Spell Card's effect is what goes on the chain.
        if self.spits(source, eff) {
            return self.spit(source, effect, targets, ev);
        }
        // The card it answers: the summoned monster, the card activated.
        let answered = self.fits(eff, me, source, self.window.map(|w| w.cause)).flatten();
        let cost_picks = self.script_cost_picks(eff, id, targets.len());
        self.count_use(me, source, id, effect);
        // A summon procedure (Larvae Moth): no chain.
        if trigger == Trigger::Procedure {
            self.summon_procedure(source, id, effect, targets, ev);
            return;
        }
        // A sigil's Summon, performed as one of your own would be (rule
        // `sigils-without-a-chain`).
        if self.is_sigil(source) && eff_unchained {
            ev.push(Event::SigilApplied { player: me, card: id });
            self.resolve_unchained(me, source, id, effect, trigger, targets, true, ev);
            return;
        }
        let cause = self.window.take().map(|w| w.cause);
        if self.chain.is_empty() {
            self.chain_cause = cause;
        }
        let turn = self.turn;
        let field = self.card(id).is_some_and(|c| c.subtypes.contains(&Subtype::Field));
        let spell_trap = self.card(id).is_some_and(|c| matches!(c.kind, CardKind::Spell | CardKind::Trap));
        // An effect of a face-up Spell/Trap, not its activation (Type
        // Zero Magic Crusher's discard).
        let card_activation = spell_trap && trigger != Trigger::Ignition && !field_effect && source.loc != Location::Grave;
        // Temple of the Kings, Makyura the Destructor: the one Trap Card
        // they allow is used, even if it is negated.
        if card_activation && self.card(id).is_some_and(|c| c.kind == CardKind::Trap) {
            if source.loc == Location::Hand {
                if let Some(k) = self.hand_traps.iter().position(|&(p, t)| p == me && t == turn) {
                    self.hand_traps.remove(k);
                }
            } else if self.field_card(source).is_some_and(|f| f.placed_turn >= turn)
                && let Some(key) = self.same_turn_trap(me)
            {
                self.used_this_turn.push((me, key, SAME_TURN_TRAP));
            }
        }
        // The targets as they are before the card leaves the hand: a card
        // later in the same hand moves up one place.
        let targets: Vec<(CardRef, CardId, Tracked)> = targets
            .iter()
            .map(|&t| {
                let (_, id, is) = self.target_of(t);
                let moved = spell_trap && source.loc == Location::Hand && t.loc == Location::Hand && t.player == me && t.idx > source.idx;
                (if moved { CardRef::new(t.player, t.loc, t.idx - 1) } else { t }, id, is)
            })
            .collect();
        let at = match source.loc {
            Location::Hand if field => {
                let moved = self.players[me].hand.remove(source.idx);
                if self.players[me].field_zone.is_some() {
                    self.send_to_grave(CardRef::field_zone(me), ev);
                }
                let mut f = FieldCard::placed(moved, Position::FaceUpAttack, turn);
                f.owner = self.hand_owner(me, moved.uid);
                self.players[me].field_zone = Some(f);
                ev.push(Event::FieldActivated { player: me, card: id });
                CardRef::field_zone(me)
            }
            // A monster's effect from the hand: it stays there till it
            // resolves (Cocoon of Evolution).
            Location::Hand if !spell_trap => source,
            Location::Hand => {
                let Some(zone) = self.players[me].free_spell_trap_zone() else { return };
                let moved = self.players[me].hand.remove(source.idx);
                let mut f = FieldCard::placed(moved, Position::FaceUpAttack, turn);
                f.owner = self.hand_owner(me, moved.uid);
                self.players[me].spell_traps[zone] = Some(f);
                CardRef::spell_trap(me, zone)
            }
            Location::SpellTrap | Location::FieldZone if card_activation => {
                if let Some(f) = self.field_card_mut(source) {
                    f.position = Position::FaceUpAttack;
                }
                if source.loc == Location::FieldZone {
                    ev.push(Event::FieldActivated { player: me, card: id });
                }
                source
            }
            _ => source,
        };
        // `limit: once_while_face_up` (Sanga of the Thunder).
        if once && let Some(f) = self.field_card_mut(at) {
            f.used_once.push(effect as u16);
        }
        // `limit: once_per_turn` (Time Wizard): this copy, this turn.
        let turn = self.turn;
        if once_as_union && let Some(f) = self.field_card_mut(at) {
            f.union_used = Some(turn);
        }
        if per_copy && let Some(f) = self.field_card_mut(at) {
            f.used_turn.push((effect as u16, turn));
        }
        // A cost's picks (the card to discard) aren't targets.
        ev.push(Event::Activate { player: me, card: id, targets: targets[cost_picks..].iter().map(|(r, _, _)| *r).collect(), link: self.chain.len() + 1, from: Some(at) });
        // Answering an activation (Anti Raigeki) or a summon: that card;
        // else what the window is about (the attacker).
        let trigger_card = answered.or_else(|| self.answering_card(cause));
        let trigger_id = trigger_card.and_then(|r| self.tracked(r));
        let c = Pending { player: me, source: at, card: id, trigger, trigger_card, is: self.tracked(at), trigger_id, effect, news: News::default(), order: 0 };
        let face_up = self.face_up_for(id, card_activation);
        // Curse of Darkness counts it as it is activated.
        let curses = match self.card(id).map(|c| c.kind) {
            Some(kind @ (CardKind::Spell | CardKind::Trap)) if card_activation => self.curses(kind),
            _ => Vec::new(),
        };
        if self.chain.is_empty() {
            self.forget_links();
        }
        self.chain.push(Link { card_activation, face_up, curses, ..Link::of(&c, targets) });
        // Trap of Darkness: what its Normal Trap answers.
        if let Some(l) = self.chain.last().filter(|l| self.link_effect(l).is_some_and(|e| self.borrows(e)))
            && let Some(&(x, xid, _)) = l.targets.first()
            && let Some(k) = self.borrowable(xid)
            && let Some(xe) = self.card(xid).map(|c| c.effects[k].clone())
        {
            let answered = self.fits(&xe, me, x, cause).flatten();
            let id = answered.and_then(|r| self.tracked(r));
            if let Some(l) = self.chain.last_mut() {
                l.trigger_card = answered;
                l.trigger_id = id;
            }
        }
        self.lasting.activated.push((me, self.turn));
        self.after_activation(ev);
    }

    /// The last link was just activated: the opponent chooses their target
    /// (Soul Demolition), its player the LP to pay (Bark of Dark Ruler),
    /// then its cost is paid and the opponent may answer.
    pub(super) fn after_activation(&mut self, ev: &mut Vec<Event>) {
        let li = self.chain.len() - 1;
        self.note_face_up_targets();
        self.note_spell_watchers();
        self.note_coin_watchers();
        let (me, id) = (self.chain[li].player, self.chain[li].card);
        if let Some((options, count)) = self.opp_target_options(li) {
            let name = self.card(id).map(|c| c.name.clone()).unwrap_or_default();
            self.picking = Some(Picking::new(opponent(me), id, format!("Choose {count} for \"{name}\" to target"), options, count, count));
            self.opp_target_link = Some(li);
            return;
        }
        // Array of Revealing Light: the Type, declared as it is activated.
        if self.ask_cost_declare(li) {
            return;
        }
        if let Some(options) = self.lp_amount_options(li).filter(|o| !o.is_empty()) {
            self.lp_amount_link = Some(li);
            let labels = options.iter().map(|a| format!("{a} LP")).collect();
            self.declaring = Some((me, id, DeclareKind::Option, labels, options.iter().map(|&a| a as u16).collect()));
            return;
        }
        // Ley Line: how many of them come from the Duel Spirit.
        if self.ask_spirit_counter_cost(li) {
            return;
        }
        // Mega Ton Magical Cannon: which Spell Counters its cost removes.
        if self.ask_counter_cost(li) {
            return;
        }
        self.pay_and_offer(ev);
    }

    /// The player declares what the cost of the link at `li` asks for
    /// (Array of Revealing Light's Type, Don Zaloog's effect): whether they
    /// are asked.
    fn ask_cost_declare(&mut self, li: usize) -> bool {
        let Some((kind, labels, values)) = self.cost_declare_options(li, self.cost_declared.len()) else { return false };
        let (me, id) = (self.chain[li].player, self.chain[li].card);
        self.cost_declare_link = Some(li);
        // Mind Crush: a card name (Monster Cards' only, if it says so).
        if kind == DeclareKind::Name {
            self.lasting.declaring_name = Some(values.first() == Some(&1));
        }
        self.declaring = Some((me, id, kind, labels, values));
        true
    }

    /// The last link's cost is paid, then its player's opponent may answer.
    pub(super) fn pay_and_offer(&mut self, ev: &mut Vec<Event>) {
        let Some(me) = self.chain.last().map(|l| l.player) else { return };
        let before = self.left_atk.len();
        self.pay_last_link(ev);
        if let Some(n) = self.lp_amount_answer.take()
            && let Some(src) = self.chain.last().map(|l| l.source)
            && let Some(f) = self.field_card_mut(src)
        {
            f.paid_lp = n;
        }
        self.keep_cost_left(before);
        // The effect chosen targets something (Dark Scorpion - Gorg the
        // Strong): its player's pick, now they said which it is.
        let li = self.chain.len() - 1;
        if let Some((options, count)) = self.chosen_target_options(li) {
            let id = self.chain[li].card;
            let name = self.card(id).map(|c| c.name.clone()).unwrap_or_default();
            self.picking = Some(Picking::new(me, id, format!("Choose {count} for \"{name}\" to target"), options, count, count));
            self.opp_target_link = Some(li);
            self.targets_after_cost = true;
            return;
        }
        self.offer_answer(ev);
    }

    /// The last link's cost is paid and its targets chosen: its player's
    /// opponent may answer.
    pub(super) fn offer_answer(&mut self, ev: &mut Vec<Event>) {
        // Lucky Chance's effect is activated in chain to a monster effect
        // that tosses 1 coin; then that player's opponent may answer.
        if self.lucky_chances(ev).is_some() {
            return self.offer_answer(ev);
        }
        // A trigger, with others to go on the same chain (Don Zaloog).
        if self.building {
            if !self.lasting.sigils.answering && matches!(self.todo.front(), Some(Todo::Effect(_))) {
                return;
            }
            self.building = false;
        }
        self.offer_chain(ev);
    }

    /// A target as a link keeps it: where it is, its code, and the card
    /// itself (rule `targets-are-cards`).
    pub(super) fn target_of(&self, t: CardRef) -> (CardRef, CardId, Tracked) {
        (t, self.card_at(t).unwrap_or_default(), self.tracked(t).unwrap_or_default())
    }

    /// Whether the link's card is still at its `source`: the card itself.
    /// Freed the Matchless General, Tyrant Dragon: a Spell (Trap) effect
    /// that targets a card on the field one of their rules protects is
    /// negated as it resolves, and its card destroyed by the protecting
    /// card's effect (no chain: rule `negate-targeting-effects`).
    fn targeting_negated(&mut self, link: &Link, ev: &mut Vec<Event>) -> bool {
        // No card negates a sigil's (rule `only-sigils-negate-sigils`).
        if self.is_sigil(link.source) {
            return false;
        }
        // The End of Anubis: an effect that targets a card in a GY is
        // negated (rule `end-of-anubis`).
        if !self.live_rules(rule::NEGATE_GRAVE).is_empty() {
            let costs = self.link_cost_picks(link);
            if link.targets[costs.min(link.targets.len())..].iter().any(|&(at, _, _)| at.loc == Location::Grave) {
                ev.push(Event::Negated { player: link.player, card: link.card, by: None });
                return true;
            }
        }
        let kind = match self.card(link.card).map(|c| c.kind) {
            Some(CardKind::Spell) => rule::NEGATE_SPELLS_TARGETING,
            Some(CardKind::Trap) => rule::NEGATE_TRAPS_TARGETING,
            // Chaos Command Magician: a monster effect whose only target
            // is it (rule `negate-targeting-only`).
            Some(CardKind::Monster) => {
                let [(_, _, t)] = link.targets.as_slice() else { return false };
                return self.find(*t).filter(|r| is_field(r.loc)).is_some_and(|r| self.rule_on(rule::NEGATE_MONSTERS_TARGETING_ONE, r));
            }
            _ => return false,
        };
        // Rare Metalmorph: the first Spell effect that targets its monster.
        if kind == rule::NEGATE_SPELLS_TARGETING {
            let firsts = self.live_rules(rule::NEGATE_FIRST_SPELL_TARGETING);
            if !firsts.is_empty() {
                let costs = self.link_cost_picks(link);
                let found = link.targets[costs.min(link.targets.len())..].iter().filter_map(|&(_, _, t)| self.find(t)).filter(|r| is_field(r.loc)).find_map(|r| {
                    firsts
                        .iter()
                        .find(|&&(src, pred)| self.script_pred_on(src, pred, r) && self.tracked(src).is_some_and(|t| !self.lasting.first_negated.contains(&t)))
                        .map(|&(src, _)| src)
                });
                if let Some(src) = found {
                    self.lasting.first_negated.extend(self.tracked(src));
                    ev.push(Event::Negated { player: link.player, card: link.card, by: None });
                    return true;
                }
            }
        }
        // Gora Turtle of Illusion: the opponent's, the card not destroyed;
        // an Equip Spell is equipped all the same, its effects negated.
        let costs = self.link_cost_picks(link);
        let guarded = self.live_rules(rule::NEGATE_OPPONENTS_TARGETING);
        let hit = link.targets[costs..]
            .iter()
            .filter_map(|&(_, _, t)| self.find(t))
            .any(|r| is_field(r.loc) && guarded.iter().any(|&(src, pred)| src.player != link.player && self.script_pred_on(src, pred, r)));
        if hit && !self.card(link.card).is_some_and(|c| c.subtypes.contains(&Subtype::Equip)) {
            ev.push(Event::Negated { player: link.player, card: link.card, by: None });
            return true;
        }
        let rules = self.live_rules(kind);
        if rules.is_empty() {
            return false;
        }
        let Some(src) = link
            .targets
            .iter()
            .filter_map(|&(_, _, t)| self.find(t))
            .filter(|r| is_field(r.loc))
            .find_map(|r| rules.iter().find(|&&(src, pred)| self.script_pred_on(src, pred, r)).map(|&(src, _)| src))
        else {
            return false;
        };
        if is_field(link.source.loc) && self.link_in_place(link) {
            let before = self.effect_player.replace(src.player);
            self.destroy(link.source, false, ev);
            self.effect_player = before;
        }
        true
    }

    pub(super) fn link_in_place(&self, l: &Link) -> bool {
        match l.is {
            Some(t) => self.is(l.source, t),
            None => self.holds(l.source, l.card),
        }
    }

    /// The field cards the last link's cost just took away (from
    /// `left_atk[before..]`): kept with the link for its resolution.
    fn keep_cost_left(&mut self, before: usize) {
        let left: Vec<Left> = self.left_atk.get(before..).unwrap_or_default().to_vec();
        if let Some(l) = self.chain.last_mut() {
            l.left = left;
        }
    }

    /// Special Summon the card at `source` (in the hand) by its summon
    /// procedure: its cost (Tributing the monsters picked), then the
    /// summon. No chain, and nothing to answer but the summon.
    fn summon_procedure(&mut self, source: CardRef, id: CardId, effect: usize, targets: &[CardRef], ev: &mut Vec<Event>) {
        // From the Deck (Metalzoa), it is shuffled once the card is
        // summoned (`Op::SpecialSummon`): the summon may first wait for
        // the player's position.
        self.resolve_unchained(source.player, source, id, effect, Trigger::Procedure, targets, true, ev);
    }

    /// Use `me`'s effect `effect` of the card `id` at `source` at once,
    /// with no chain: a summon procedure (`procedure`: its summon can be
    /// negated, Larvae Moth), or an effect granted for the turn (Last
    /// Will).
    #[allow(clippy::too_many_arguments)]
    pub(super) fn resolve_unchained(&mut self, me: PlayerId, source: CardRef, id: CardId, effect: usize, trigger: Trigger, targets: &[CardRef], procedure: bool, ev: &mut Vec<Event>) {
        let c = Pending { player: me, source, card: id, trigger, trigger_card: None, is: self.tracked(source), trigger_id: None, effect, news: News::default(), order: 0 };
        self.resolve_pending(c, targets, procedure, ev);
    }

    /// [`Self::resolve_unchained`] of `c`, with what set it off.
    pub(super) fn resolve_pending(&mut self, c: Pending, targets: &[CardRef], procedure: bool, ev: &mut Vec<Event>) {
        let (me, source, id) = (c.player, c.source, c.card);
        let Some(eff) = self.card(id).and_then(|d| d.effects.get(c.effect)).cloned() else { return };
        // Shown, unless it turns out to do nothing. A summon procedure and a
        // card's upkeep aren't effects used; a sigil's says so itself
        // (`Event::SigilApplied`).
        let told = ev.len();
        if !procedure && c.trigger != Trigger::Procedure && !eff.maintenance && source.loc != Location::Sigil && let Some(at) = self.seen_at(Some(source), id, me) {
            ev.push(Event::Applies { player: me, card: id, at });
        }
        let does = ev.len();
        self.chain.push(Link::of(&c, targets.iter().map(|&t| self.target_of(t)).collect()));
        if !self.serial_copy {
            self.script_pay(self.chain.len() - 1, ev);
        }
        let link = self.chain.pop().expect("pushed");
        let mut ctx = Ctx::new(me, id, Some(source));
        // Its summon can be negated (Solemn Judgment), as a summon from a
        // card's effect can't.
        ctx.procedure = procedure;
        ctx.trigger_card = c.trigger_id.map_or(c.trigger_card, |t| self.find(t));
        ctx.news = c.news;
        // Waiting for the position, it goes back on the chain till
        // `resolve_chain` carries on.
        self.script_resolve(&link, &eff, &mut ctx, ev);
        // (Waiting for an answer, it has more to do.)
        if ev.len() == does && self.vm_suspended.is_none() {
            ev.truncate(told);
        }
    }

    /// The monster a window (or the chain started in it) is about: the one
    /// summoned, or the attacker.
    pub(super) fn answering_card(&self, cause: Option<WindowCause>) -> Option<CardRef> {
        match cause.or(self.chain_cause)? {
            WindowCause::Summon(r) | WindowCause::WouldSummon(r) => Some(r),
            WindowCause::Attack { attacker, .. } | WindowCause::DamageCalc { attacker, .. } => Some(attacker),
            _ => None,
        }
    }

    /// Open a window for `responder`; it passes at once if they have
    /// nothing to activate (and didn't ask to stop at every window).
    pub(super) fn offer(&mut self, responder: PlayerId, cause: WindowCause, other_passed: bool, ev: &mut Vec<Event>) {
        self.window = Some(Window { responder, cause, other_passed });
        if !self.wants_window(responder, cause) {
            self.pass(ev);
        }
    }

    /// The player in the window passes: with a chain, the other player
    /// gets to answer it, and once both pass in a row it resolves.
    pub(super) fn pass(&mut self, ev: &mut Vec<Event>) {
        let Some(w) = self.window.take() else { return };
        if self.chain.is_empty() {
            return;
        }
        if w.other_passed {
            self.resolve_chain(ev);
            return;
        }
        self.offer(opponent(w.responder), WindowCause::Chain, true, ev);
    }

    /// A triggered effect of the card at `r` (a FLIP effect) waits to be
    /// activated.
    pub(super) fn spawn_trigger(&mut self, r: CardRef, card: CardId, trigger: Trigger, trigger_card: Option<CardRef>) {
        self.spawn_trigger_for(r.player, r, card, trigger, trigger_card);
    }

    /// [`Self::spawn_trigger`], used by `player` (Ameba's owner, though
    /// the opponent controls it). Not once used already while face-up
    /// (`limit: once_while_face_up`).
    pub(super) fn spawn_trigger_for(&mut self, player: PlayerId, r: CardRef, card: CardId, trigger: Trigger, trigger_card: Option<CardRef>) {
        if matches!(r.loc, Location::SpellTrap | Location::FieldZone) && self.unresolved(r) {
            return;
        }
        let Some(c) = self.card(card) else { return };
        let mut found: Vec<usize> = (0..c.effects.len()).filter(|&i| c.effects[i].trigger == trigger).collect();
        // A ridden Dragon's own, and each of its riders'.
        if !crate::ridden::is_ridden(card) {
            found.truncate(1);
        }
        for effect in found {
            self.spawn_effect(player, r, card, effect, trigger_card);
        }
    }

    /// [`Self::spawn_trigger_for`] of the card's effect `effect` (Mirage of
    /// Nightmare has one for each player's Standby Phase).
    pub(super) fn spawn_effect(&mut self, player: PlayerId, r: CardRef, card: CardId, effect: usize, trigger_card: Option<CardRef>) {
        let Some(trigger) = self.card(card).and_then(|c| c.effects.get(effect)).map(|e| e.trigger) else { return };
        // A Trap Card that is a Normal Monster has no effects (Tiki
        // Peace's).
        if self.trap_monster_at(r).is_some_and(|t| !t.effect) {
            return;
        }
        // A face-up card whose effects are negated (Solemn Wishes under
        // Jinzo).
        if is_field(r.loc) && self.activation_negated_at(r) {
            return;
        }
        // Destroyed by battle with Dark Ruler Ha Des's Fiend, in the GY.
        if self.battle_negated_at(r) {
            return;
        }
        // Prohibition: its effects can't be used either.
        if !self.is_sigil(r) && self.prohibitions() && self.prohibited_at(r) || self.name_locked(player, r) {
            return;
        }
        let once = self.card(card).is_some_and(|c| c.effects[effect].once_while_face_up);
        if once && self.field_card(r).is_some_and(|f| f.used_once.contains(&(effect as u16))) {
            return;
        }
        self.spawned.push(Todo::Effect(Pending {
            player,
            source: r,
            card,
            trigger,
            trigger_card,
            is: self.tracked(r),
            trigger_id: trigger_card.and_then(|t| self.tracked(t)),
            effect,
            news: News::default(),
            order: 0,
        }));
    }

    /// Put the monster at `r` in position `to`, with what that triggers.
    /// Whether it wasn't in it already.
    pub(super) fn turn_to(&mut self, r: CardRef, to: Position, ev: &mut Vec<Event>) -> bool {
        let Some(m) = self.field_card_mut(r).filter(|m| m.position != to) else { return false };
        let from = std::mem::replace(&mut m.position, to);
        ev.push(Event::PositionChanged { player: r.player, zone: r.idx, position: to });
        self.position_triggers(r, from, to);
        true
    }

    /// A monster's battle position changed from `from` (Crass Clown's
    /// Defense to Attack, Dream Clown's Attack to face-up Defense).
    pub(super) fn position_triggers(&mut self, r: CardRef, from: Position, to: Position) {
        let Some(card) = self.card_at(r) else { return };
        if !from.is_attack() && to == Position::FaceUpAttack {
            self.spawn_trigger(r, card, Trigger::ChangedToAttack, None);
        } else if from.is_attack() && to == Position::FaceUpDefense {
            if from == Position::FaceUpAttack {
                self.happenings.push(Happening::ToDefense { at: r, card });
            }
            self.spawn_trigger(r, card, Trigger::ChangedToDefense, None);
        }
    }

    /// What was caused while resolving goes before what was waiting.
    pub(super) fn flush_spawned(&mut self) {
        self.sigils_left_field();
        for t in self.spawned.drain(..).rev() {
            self.todo.push_front(t);
        }
    }

    /// `c` goes on the chain with these picks: its cost's come first and
    /// aren't targets.
    fn push_link(&mut self, c: &Pending, targets: &[CardRef], card_activation: bool, ev: &mut Vec<Event>) {
        let eff = self.card(c.card).and_then(|d| d.effects.get(c.effect));
        let cost_picks = eff.map_or(0, |e| self.script_cost_picks(e, c.card, targets.len()));
        let from = c.is.and_then(|t| self.find(t)).unwrap_or(c.source);
        ev.push(Event::Activate { player: c.player, card: c.card, targets: targets[cost_picks..].to_vec(), link: self.chain.len() + 1, from: Some(from) });
        let targets = targets.iter().map(|&t| self.target_of(t)).collect();
        let face_up = self.face_up_for(c.card, card_activation);
        self.chain.push(Link { card_activation, face_up, ..Link::of(c, targets) });
        self.lasting.activated.push((c.player, self.turn));
        self.note_face_up_targets();
        self.note_spell_watchers();
        self.note_coin_watchers();
    }

    /// The last link is a Spell Card's activation: the cards that will gain
    /// a Spell Counter as it resolves are those face-up now.
    fn note_spell_watchers(&mut self) {
        let Some(l) = self.chain.last() else { return };
        if !l.card_activation || !l.spell_watchers.is_empty() || !self.card(l.card).is_some_and(|c| c.kind == CardKind::Spell) {
            return;
        }
        let w = self.spell_counter_watchers();
        if let Some(l) = self.chain.last_mut() {
            l.spell_watchers = w;
        }
    }

    /// Its limits by name (this turn, this Duel) and in this battle count
    /// `me`'s use of the effect `effect` of the card `id` at `source`.
    pub(super) fn count_use(&mut self, me: PlayerId, source: CardRef, id: CardId, effect: usize) {
        let Some(e) = self.card(id).and_then(|c| c.effects.get(effect)) else { return };
        let (turn, duel, battle) = (e.once_per_turn_by_name, e.once_per_duel_by_name, e.once_per_battle);
        self.use_sigil(source, effect);
        if turn {
            let key = self.name_key(id);
            self.used_this_turn.push((me, key, effect as u16));
        }
        if duel {
            let key = self.name_key(id);
            self.used_this_duel.push((me, key, effect as u16));
        }
        if battle && let Some(uid) = self.tracked(source).map(|t| t.uid) {
            self.used_this_battle.push((uid, effect as u16, self.battles));
        }
    }

    /// A triggered effect starts a chain (or goes on the one being built)
    /// with these targets.
    pub(super) fn start_pending(&mut self, mut c: Pending, targets: &[CardRef], ev: &mut Vec<Event>) {
        // Freed the Matchless General: activated, the normal draw is given
        // up. A sigil that acts before it doesn't replace it.
        if c.trigger == Trigger::NormalDraw && !self.is_sigil(c.source) {
            self.normal_draw_given_up = Some(self.turn);
        }
        // The card itself, wherever it is now (rule `targets-are-cards`).
        if let Some(now) = c.is.and_then(|t| self.find(t)) {
            c.source = now;
        }
        // A sigil's Summon with no chain, chosen among its effects.
        if c.trigger == Trigger::Ignition && self.is_sigil(c.source) && self.card(c.card).and_then(|d| d.effects.get(c.effect)).is_some_and(|e| e.maintenance) {
            self.count_use(c.player, c.source, c.card, c.effect);
            ev.push(Event::SigilApplied { player: c.player, card: c.card });
            self.resolve_pending(c, targets, true, ev);
            return;
        }
        // One that answers an activation with no chain: it resolves before
        // the chain goes on (Agents of Heaven).
        if self.lasting.sigils.answering && self.is_sigil(c.source) && self.card(c.card).and_then(|d| d.effects.get(c.effect)).is_some_and(|e| e.maintenance) {
            self.count_use(c.player, c.source, c.card, c.effect);
            ev.push(Event::SigilApplied { player: c.player, card: c.card });
            self.lasting.sigils.apart = Some(std::mem::take(&mut self.todo));
            self.resolve_pending(c, targets, false, ev);
            return;
        }
        // A trigger of a summon starts the chain that answers the summon:
        // the summon's own windows are this chain's (as ygopro).
        if self.chain.is_empty() {
            let summon = self.todo.iter().find_map(|t| match t {
                Todo::Window { cause: c @ WindowCause::Summon(_), .. } => Some(*c),
                _ => None,
            });
            if let Some(cause) = summon {
                self.chain_cause = Some(cause);
                self.todo.retain(|t| !matches!(t, Todo::Window { cause: c, .. } if *c == cause));
            }
        }
        let eff = self.card(c.card).and_then(|d| d.effects.get(c.effect)).cloned();
        self.count_use(c.player, c.source, c.card, c.effect);
        let turn = self.turn;
        if eff.as_ref().is_some_and(|e| e.once_per_turn)
            && let Some(f) = self.field_card_mut(c.source)
        {
            f.used_turn.push((c.effect as u16, turn));
        }
        if eff.as_ref().is_some_and(|e| e.once_as_union)
            && let Some(f) = self.field_card_mut(c.source)
        {
            f.union_used = Some(turn);
        }
        // `limit: once_while_face_up` (Ameba).
        if eff.as_ref().is_some_and(|e| e.once_while_face_up)
            && let Some(f) = self.field_card_mut(c.source)
        {
            f.used_once.push(c.effect as u16);
        }
        if self.chain.is_empty() {
            self.forget_links();
        }
        self.push_link(&c, targets, false, ev);
        // Don Zaloog: which effect, chosen as it is activated; then its cost
        // and what follows (`pay_and_offer`).
        if self.ask_cost_declare(self.chain.len() - 1) {
            self.building = true;
            return;
        }
        // Its cost (Blast Juggler Tributes itself).
        let before = self.left_atk.len();
        self.pay_last_link(ev);
        self.keep_cost_left(before);
        if !self.lasting.sigils.answering && matches!(self.todo.front(), Some(Todo::Effect(_))) {
            self.building = true;
            return;
        }
        self.building = false;
        self.offer_chain(ev);
    }

    /// Resolve the chain, last link first. A link that waits for a
    /// player's answer stops it (it carries on from `vm_suspended`).
    pub(super) fn resolve_chain(&mut self, ev: &mut Vec<Event>) {
        if let Some((st, mut ctx)) = self.vm_suspended.take() {
            let link = self.chain.pop().expect("a suspended link");
            let eff = self.link_effect(&link).cloned().expect("it was resolving");
            if !self.script_run(&link, &eff, st, &mut ctx, ev) {
                return;
            }
            // A sigil's with no chain, while one is being built: that one
            // goes on (`next_answer`).
            if self.lasting.sigils.apart.is_some() {
                return;
            }
            // Trap of Darkness's borrowed Trap done: its own resolution.
            let (link, eff) = match link.borrowed_by.clone() {
                Some(tod) => {
                    let Some(te) = self.link_effect(&tod).cloned() else { return };
                    self.borrow_done(&tod, &te, ev);
                    (*tod, te)
                }
                None => (link, eff),
            };
            self.spell_resolved(&link, ev);
            if !self.coin_aftermath(self.chain.len(), ev) {
                return;
            }
            self.after_resolving(&link, &eff, false, ev);
            self.answer_spell_resolved(&link);
            self.spell_curses(&link, ev);
            self.destroy_targeted(self.chain.len(), ev);
            if self.take_forced() || self.take_copied() {
                return;
            }
        } else if !std::mem::take(&mut self.lasting.shield.resuming) && self.lasting.rolling.is_none() {
            ev.push(Event::ChainResolving { links: self.chain.len() });
        }
        loop {
            // Dented Shield, for what the last link's effect took with it.
            if self.shield_next(super::sigil_shield::ShieldFrom::Chain, ev) {
                return;
            }
            // Ms. Judge, before the opponent's effect resolves.
            if self.judge_top(ev) && self.vm_suspended.is_some() {
                return;
            }
            let Some(mut link) = self.chain.pop() else { break };
            // The card itself, wherever it is now (rule `targets-are-cards`).
            if let Some(now) = link.is.and_then(|t| self.find(t)) {
                link.source = now;
            }
            if self.is_over() {
                self.chain.clear();
                break;
            }
            // Back from an "Archfiend" die that could be rolled again.
            if self.lasting.rolling.is_none() {
                ev.push(Event::ChainLink { player: link.player, card: link.card, link: self.chain.len() + 1, negated: link.negated });
            }
            let Some(eff) = self.link_effect(&link).cloned() else { continue };
            // Its card's effects are negated as it resolves (a Spell under
            // Imperial Order, a Continuous Spell after Mystic Probe).
            let negated = is_field(link.source.loc) && self.link_in_place(&link) && self.negated_at(link.source)
                // A monster effect already on the chain, wherever its card is
                // (Judgment of the Pharaoh).
                || self.lasting.negated_monsters.contains(&(link.player, self.turn)) && self.card(link.card).is_some_and(|c| c.is_monster());
            // Two Freeds: only the first to resolve replaces the draw.
            let draw_used = link.trigger == Trigger::NormalDraw && self.normal_draw_used.replace(self.turn) == Some(self.turn);
            // Told whatever else negates it too.
            let by_sigil = !link.negated && self.activations_negated(&link, ev);
            let mut stopped = link.negated || by_sigil || negated || draw_used || self.targeting_negated(&link, ev);
            if !stopped {
                match self.archfiend_roll(&link, ev) {
                    Some(hit) => stopped = hit,
                    None => {
                        self.chain.push(link);
                        return;
                    }
                }
            }
            self.lasting.resolving_event = link.trigger_id;
            if stopped {
                self.after_resolving(&link, &eff, true, ev);
                self.answer_spell_resolved(&link);
                self.spell_curses(&link, ev);
                self.destroy_targeted(self.chain.len(), ev);
                continue;
            }
            // Mystical Refpanel: to the other player, `$user` and `$opp`
            // swapped.
            let me = if self.to_other_player.contains(&self.chain.len()) { opponent(link.player) } else { link.player };
            let mut ctx = Ctx::new(me, link.card, Some(link.source));
            // The card that set it off, if it is still that card, wherever
            // it is now.
            ctx.trigger_card = match link.trigger_id {
                Some(t) => self.find(t),
                None => link.trigger_card,
            };
            ctx.news = link.news;
            ctx.link = Some(self.chain.len());
            if self.borrows(&eff) {
                if !self.resolve_borrowed(&link, &eff, &ctx, ev) {
                    return;
                }
            } else if !self.script_resolve(&link, &eff, &mut ctx, ev) {
                return;
            }
            self.spell_resolved(&link, ev);
            if !self.coin_aftermath(self.chain.len(), ev) {
                return;
            }
            self.after_resolving(&link, &eff, false, ev);
            self.answer_spell_resolved(&link);
            self.spell_curses(&link, ev);
            self.destroy_targeted(self.chain.len(), ev);
            // Bait Doll's Trap: its player chooses its targets now. Double
            // Spell's copied Spell: likewise.
            if self.take_forced() || self.take_copied() {
                return;
            }
        }
        self.chain_done(ev);
    }

    /// The chain has resolved: what lasted only while it did ends.
    fn chain_done(&mut self, ev: &mut Vec<Event>) {
        self.chain_cause = None;
        self.spared.clear();
        self.to_other_player.clear();
        self.lasting.draws_milled.clear();
        self.lasting.coin_log.clear();
        self.lasting.lucky.clear();
        self.lasting.all_heads.clear();
        self.lasting.judges.clear();
        self.lasting.coin_watch.clear();
        self.lasting.lucky_used.clear();
        self.lasting.own_chain = None;
        self.lasting.diverted.clear();
        self.lasting.unactivated.clear();
        self.lasting.face_up_targets.clear();
        // A Fake Trap with nothing to be destroyed for goes now.
        for d in std::mem::take(&mut self.decoys) {
            if self.is(d.at, d.is) {
                self.send_to_grave(d.at, ev);
            }
        }
    }

    /// A Spell Card resolved: the cards that count them. A Normal or
    /// Quick-Play one: Des Volstgalph gains its ATK, with no chain.
    fn spell_resolved(&mut self, link: &Link, ev: &mut Vec<Event>) {
        if link.card_activation {
            self.spell_counters_on_resolve(link);
            if let Some(t) = link.is {
                self.lasting.resolved_order.retain(|&u| u != t.uid);
                self.lasting.resolved_order.push(t.uid);
            }
        }
        if link.card_activation && self.card(link.card).is_some_and(|c| c.kind == CardKind::Spell) {
            self.count_spell(link);
        }
        let other = |s: &Subtype| matches!(s, Subtype::Continuous | Subtype::Equip | Subtype::Field | Subtype::Ritual);
        if !link.card_activation || !self.card(link.card).is_some_and(|c| c.kind == CardKind::Spell && !c.subtypes.iter().any(other)) {
            return;
        }
        let turn = self.turn;
        for (_, at, c) in self.continuous() {
            if let Continuous::GainsPerSpell { atk } = c
                && let Some(m) = self.field_card_mut(at)
            {
                m.boosts.push((atk, 0, turn));
                self.applies(at, ev);
            }
        }
    }

    /// Bait Doll's Trap, still Set where it was: its player activates it
    /// now (`choosing`, with no Pass).
    fn take_forced(&mut self) -> bool {
        let Some(c) = self.forced.take() else { return false };
        if !self.holds(c.source, c.card) || self.field_card(c.source).is_none_or(|f| f.position.is_face_up()) {
            return false;
        }
        self.choosing = Some(c);
        self.forcing = true;
        true
    }

    /// Trap of Darkness resolves (rule `trap-of-darkness`): if its Normal
    /// Trap is still in the GY, that Trap's effect with the targets after
    /// it, as Trap of Darkness's; then that Trap is banished. `false`: it
    /// waits for an answer (`borrow_done` finishes it).
    fn resolve_borrowed(&mut self, tod: &Link, eff: &EffectDecl, ctx: &Ctx, ev: &mut Vec<Event>) -> bool {
        let x = tod.targets.first().and_then(|&(_, _, t)| self.find(t)).filter(|r| r.loc == Location::Grave);
        let borrowed = x.and_then(|x| Some((x, self.card_at(x)?))).and_then(|(x, id)| Some((x, id, self.borrowable(id)?)));
        let Some((x, id, k)) = borrowed else { return true };
        // Necrovalley: it would banish a card from the GY.
        if self.grave_locked(x.player) {
            ev.push(Event::Negated { player: tod.player, card: tod.card, by: None });
            return true;
        }
        let Some(xe) = self.card(id).map(|c| c.effects[k].clone()) else { return true };
        // "This card" in that Trap's effect is Trap of Darkness (ygopro and
        // EDOPro run it as Trap of Darkness's effect).
        let modlink = Link {
            player: tod.player,
            source: tod.source,
            card: id,
            trigger: xe.trigger,
            is: tod.is,
            targets: tod.targets[1..].to_vec(),
            trigger_card: tod.trigger_card,
            trigger_id: tod.trigger_id,
            effect: k,
            borrowed_by: Some(Box::new(tod.clone())),
            ..tod.clone()
        };
        let mut xctx = Ctx::new(tod.player, id, Some(tod.source));
        xctx.link = ctx.link;
        xctx.trigger_card = ctx.trigger_card;
        if !self.script_resolve(&modlink, &xe, &mut xctx, ev) {
            return false;
        }
        self.borrow_done(tod, eff, ev);
        true
    }

    /// Trap of Darkness's borrowed Trap has resolved: that Trap, still in
    /// the GY, is banished.
    fn borrow_done(&mut self, tod: &Link, _eff: &EffectDecl, ev: &mut Vec<Event>) {
        let Some(x) = tod.targets.first().and_then(|&(_, _, t)| self.find(t)).filter(|r| r.loc == Location::Grave) else { return };
        if let Some((moved, _)) = self.take(x, ev) {
            self.put_in_banished(x.player, moved, x, tod.player, ev);
        }
    }

    /// The chain link just activated: the Ms. Judge and Proton Blast face-up
    /// now, to answer it (rules `ms-judge`, `proton-blast`).
    fn note_coin_watchers(&mut self) {
        let Some(li) = self.chain.len().checked_sub(1) else { return };
        let (p, coins) = (self.chain[li].player, self.link_coins(&self.chain[li]));
        for (q, r, c) in self.continuous() {
            let Some(t) = self.tracked(r) else { continue };
            match c {
                Continuous::JudgesOpponentEffects if q != p => self.lasting.judges.push((li, t)),
                Continuous::AfterCoinEffects if coins > 0 => self.lasting.coin_watch.push((li, t)),
                _ => {}
            }
        }
    }

    /// Each face-up Lucky Chance not used this chain activates its effect
    /// in chain to the monster effect that tosses 1 coin just activated
    /// (rule `lucky-chance`): the last one's player, if any.
    fn lucky_chances(&mut self, ev: &mut Vec<Event>) -> Option<PlayerId> {
        let l = self.chain.last()?;
        if l.card_activation || !self.card(l.card).is_some_and(|c| c.is_monster()) || self.link_coins(l) != 1 {
            return None;
        }
        let answered = l.source;
        let order = [self.turn_player, opponent(self.turn_player)];
        let mut luckies: Vec<(PlayerId, CardRef)> = self
            .continuous()
            .into_iter()
            .filter(|(_, _, c)| *c == Continuous::CallsOneCoinMonsterEffects)
            .map(|(q, r, _)| (q, r))
            .filter(|&(_, r)| self.tracked(r).is_some_and(|t| !self.lasting.lucky_used.contains(&t.uid)))
            .collect();
        luckies.sort_by_key(|&(q, _)| order.iter().position(|&o| o == q));
        let mut last = None;
        for (q, r) in luckies {
            let Some(id) = self.card_at(r) else { continue };
            let Some(effect) = self.card(id).and_then(|c| c.effects.iter().position(|e| e.trigger == Trigger::Later)) else { continue };
            let is = self.tracked(r);
            if let Some(t) = is {
                self.lasting.lucky_used.push(t.uid);
            }
            let c = Pending { player: q, source: r, card: id, trigger: Trigger::Later, trigger_card: Some(answered), is, trigger_id: self.tracked(answered), effect, news: News::default(), order: 0 };
            ev.push(Event::Activate { player: q, card: id, targets: Vec::new(), link: self.chain.len() + 1, from: Some(r) });
            self.chain.push(Link::of(&c, Vec::new()));
            self.lasting.activated.push((q, self.turn));
            self.note_coin_watchers();
            last = Some(q);
        }
        last
    }

    /// Before the top chain link resolves: a Ms. Judge face-up as the
    /// opponent's effect was activated, and still, resolves its effect
    /// first, once per turn (rule `ms-judge`). Whether one did.
    fn judge_top(&mut self, ev: &mut Vec<Event>) -> bool {
        let Some(k) = self.chain.len().checked_sub(1) else { return false };
        let l = &self.chain[k];
        if l.negated {
            return false;
        }
        let (p, source, turn) = (l.player, l.source, self.turn);
        let live = self.continuous();
        let judge = self.lasting.judges.iter().filter(|(li, _)| *li == k).find_map(|&(_, t)| {
            let r = self.find(t)?;
            live.iter().find(|(q, at, c)| *at == r && *q != p && *c == Continuous::JudgesOpponentEffects && !self.lasting.judged.contains(&(*q, turn))).map(|&(q, at, _)| (q, at))
        });
        let Some((q, r)) = judge else { return false };
        let Some(id) = self.card_at(r) else { return false };
        let Some(effect) = self.card(id).and_then(|c| c.effects.iter().position(|e| e.trigger == Trigger::Later)) else { return false };
        self.lasting.judged.push((q, turn));
        self.lasting.judged_card = Some(source);
        self.resolve_unchained(q, r, id, effect, Trigger::Later, &[], false, ev);
        true
    }

    /// The effect of chain link `k` resolved: a right Lucky Chance call
    /// draws 1; a face-up Proton Blast watching it, if it tossed coins,
    /// resolves its effect, once per turn (rules `lucky-chance`,
    /// `proton-blast`). `false`: one waits for an answer.
    fn coin_aftermath(&mut self, k: usize, ev: &mut Vec<Event>) -> bool {
        let tossed = self.lasting.coin_log.iter().find(|(l, _)| *l == k).map(|(_, r)| r.clone());
        // Each right call: its card's last `from: later;` effect (the
        // draw), wherever the card is now.
        let calls: Vec<(PlayerId, bool, Tracked)> = self.lasting.lucky.iter().filter(|(l, ..)| *l == k).map(|&(_, p, h, t)| (p, h, t)).collect();
        self.lasting.lucky.retain(|(l, ..)| *l != k);
        if let Some(first) = tossed.as_ref().and_then(|r| r.first().copied()) {
            for (p, heads, t) in calls {
                let Some(r) = self.find(t) else { continue };
                let Some(id) = self.card_at(r) else { continue };
                let Some(effect) = self.card(id).and_then(|c| c.effects.iter().rposition(|e| e.trigger == Trigger::Later)) else { continue };
                if heads == first {
                    self.resolve_unchained(p, r, id, effect, Trigger::Later, &[], false, ev);
                }
            }
        }
        let turn = self.turn;
        while let Some(i) = self.lasting.coin_watch.iter().position(|(l, _)| *l == k) {
            let (_, t) = self.lasting.coin_watch.remove(i);
            let Some(results) = tossed.as_ref().filter(|r| !r.is_empty()) else { continue };
            let Some(r) = self.find(t) else { continue };
            if self.lasting.coin_aftermath.contains(&(t.uid, turn)) || !self.continuous().iter().any(|(_, at, c)| *at == r && *c == Continuous::AfterCoinEffects) {
                continue;
            }
            let Some(id) = self.card_at(r) else { continue };
            let Some(effect) = self.card(id).and_then(|c| c.effects.iter().position(|e| e.trigger == Trigger::Later)) else { continue };
            self.lasting.coin_aftermath.push((t.uid, turn));
            self.lasting.coin_heads = results.iter().filter(|&&h| h).count() as i32;
            self.resolve_unchained(r.player, r, id, effect, Trigger::Later, &[], false, ev);
            if self.vm_suspended.is_some() {
                return false;
            }
        }
        true
    }

    /// Double Spell's copied Spell, where it was put: its user chooses its
    /// targets now (`choosing`, with no Pass).
    fn take_copied(&mut self) -> bool {
        let Some(c) = self.copied.take() else { return false };
        let Some(source) = c.is.and_then(|t| self.find(t)) else { return false };
        if !self.holds(source, c.card) {
            return false;
        }
        self.choosing = Some(Pending { source, ..c });
        self.copying = true;
        true
    }

    /// The copied Spell resolves, as Double Spell's resolution: its cost,
    /// then its effect with `targets`, with no chain (rule `double-spell`).
    /// Then the chain goes on.
    pub(super) fn resolve_copied(&mut self, c: Pending, targets: &[CardRef], ev: &mut Vec<Event>) {
        self.resolve_unchained(c.player, c.source, c.card, c.effect, c.trigger, targets, false, ev);
        self.serial_copy = false;
        // Waiting for an answer: the chain goes on once it is given.
        if self.vm_suspended.is_some() {
            return;
        }
        // An Equip Spell that equipped nothing goes to the GY.
        if let Some(at) = c.is.and_then(|t| self.find(t)).filter(|r| r.loc == Location::SpellTrap)
            && self.field_card(at).is_some_and(|f| f.equipped_to.is_none())
            && self.card(c.card).is_some_and(|d| d.subtypes.contains(&Subtype::Equip))
        {
            self.send_to_grave(at, ev);
        }
        self.chain_goes_on(ev);
    }

    /// The rest of the chain resolves, or it is done.
    pub(super) fn chain_goes_on(&mut self, ev: &mut Vec<Event>) {
        if self.chain.is_empty() {
            self.chain_done(ev);
        } else {
            self.resolve_chain(ev);
        }
    }

    /// The effect a Set Trap at `r` would be activated with now, were it
    /// free to: a free-chain activation, Set before this turn, not
    /// stopped, with targets to choose (Bait Doll).
    pub(super) fn forceable(&self, r: CardRef, id: CardId) -> Option<usize> {
        let p = r.player;
        let f = self.field_card(r)?;
        if f.placed_turn >= self.turn || self.activation_negated_at(r) || self.activation_banned(r) || self.activation_banned_for(p, r, false) || self.spell_traps_locked(p) {
            return None;
        }
        let card = self.card(id)?;
        let (i, _) = card.effects.iter().enumerate().find(|(_, e)| {
            e.trigger == Trigger::Quick && !e.field_effect && e.during.is_none_or(|d| self.during_holds(d, p))
        })?;
        let eff = card.effects[i].clone();
        if self.target_options(&eff, p, r, None).is_empty() {
            return None;
        }
        Some(i)
    }

    /// Bait Doll's Trap is activated: face-up, a new link, its cost paid,
    /// and on with the chain: no one may respond.
    pub(super) fn start_forced(&mut self, c: Pending, targets: &[CardRef], ev: &mut Vec<Event>) {
        if let Some(f) = self.field_card_mut(c.source) {
            f.position = Position::FaceUpAttack;
        }
        self.push_link(&c, targets, true, ev);
        let before = self.left_atk.len();
        self.pay_last_link(ev);
        self.keep_cost_left(before);
        self.resolve_chain(ev);
    }

    /// A card already face-up on the field is activated with no targets: a new
    /// link, its cost paid; both players may respond.
    pub(super) fn start_activation(&mut self, c: &Pending, ev: &mut Vec<Event>) {
        self.push_link(c, &[], true, ev);
        let before = self.left_atk.len();
        self.pay_last_link(ev);
        self.keep_cost_left(before);
        self.offer_chain(ev);
    }

    /// A resolved Spell/Trap leaves the field unless it lasts: a Normal
    /// Spell/Trap goes to the GY, an Equip Spell stays on its monster, a
    /// Continuous or Field Spell stays.
    fn after_resolving(&mut self, link: &Link, eff: &EffectDecl, stopped: bool, ev: &mut Vec<Event>) {
        self.trap_monster_next = None;
        self.token_next = None;
        if !link.card_activation || link.source.loc != Location::SpellTrap || !self.link_in_place(link) {
            return;
        }
        // Fake Trap waits for the link it answered.
        if self.decoys.iter().any(|d| link.is == Some(d.is)) {
            return;
        }
        let card = self.card(link.card);
        let continuous = card.is_some_and(|c| c.subtypes.contains(&Subtype::Continuous));
        if eff.is_equip() {
            if self.field_card(link.source).is_some_and(|f| f.equipped_to.is_none()) {
                self.send_to_grave(link.source, ev);
            }
            return;
        }
        if eff.is_lasting() || continuous {
            return;
        }
        // Spell Ambush: one negated, or its effect, doesn't resolve.
        if !stopped && self.back_after_resolving(link.player, link.source, ev) {
            return;
        }
        if !stopped && self.hold_for_dragon(link) {
            return;
        }
        self.send_to_grave(link.source, ev);
    }

    /// `player` Normal Summons (or Sets) the monster in their hand at
    /// `hand_idx`, Tributing the monsters in `tributes` (zones).
    pub(super) fn normal_summon(&mut self, tp: PlayerId, hand_idx: usize, tributes: &[usize], set: bool, counts: bool, ev: &mut Vec<Event>) {
        // From the GY, as if it were in the hand (Skull Servant).
        if hand_idx >= crate::action::GRAVE_HAND {
            if let Some((hand_idx, tributes)) = self.grave_to_hand(tp, hand_idx - crate::action::GRAVE_HAND, tributes, ev) {
                self.normal_summon(tp, hand_idx, &tributes, set, counts, ev);
            }
            return;
        }
        self.lasting.batch += 1;
        let by_spirit = if set { None } else { self.spirit_summon(tp, hand_idx, tributes) };
        let needed = self.tributes_for(CardRef::hand(tp, hand_idx));
        // The Tributed monsters, in the GY, and who controlled each (Zolga
        // under Soul Exchange), for the trigger once the monster is placed.
        let before = self.spawned.len();
        let mut tributed_own = Vec::new();
        let mut mats = Vec::new();
        // Illusionary Tribute, used by a Spell or Trap Tributed.
        if tributes.iter().any(|&z| (crate::action::SPELL_TRAP_TRIBUTE..crate::action::GRAVE_TRIBUTE).contains(&z)) {
            self.use_sigil_rule(rule::SPELL_TRAP_TRIBUTES, CardRef::hand(tp, hand_idx));
        }
        let atks: Vec<i32> = tributes.iter().map(|&z| self.original_atk_of(crate::action::tribute_ref(tp, z))).collect();
        self.lasting.growth_paid = tributes.iter().filter_map(|&z| self.field_card(crate::action::tribute_ref(tp, z))).flat_map(|m| m.grown_by.iter().copied()).collect();
        // Family Plot, used by a monster in the GY. They move up as others go.
        if tributes.iter().any(|&z| z >= crate::action::GRAVE_TRIBUTE) {
            self.use_sigil_rule(rule::GRAVE_TRIBUTES, CardRef::hand(tp, hand_idx));
        }
        let from_grave: Vec<(usize, Option<Tracked>)> = tributes.iter().filter(|&&z| z >= crate::action::GRAVE_TRIBUTE).map(|&z| (z, self.tracked(crate::action::tribute_ref(tp, z)))).collect();
        for &z in tributes {
            // Its own monster, or the opponent's (Soul Exchange).
            let mut r = crate::action::tribute_ref(tp, z);
            if let Some(&(_, is)) = from_grave.iter().find(|g| g.0 == z) {
                let Some(now) = is.and_then(|t| self.find(t)) else { continue };
                r = now;
            }
            let owner = self.owner_of(r);
            let id = self.card_at(r);
            let printed = id.and_then(|c| self.card(c)).map_or(0, |c| c.atk.max(0));
            if r.loc == Location::Grave {
                if let Some((moved, _)) = self.take(r, ev) {
                    self.put_in_banished(owner, moved, r, tp, ev);
                }
                mats.push((None, printed));
                continue;
            }
            let gone = !self.tribute_cards(&[r], ev).is_empty();
            let in_grave = gone && self.players[owner].graveyard.last().copied() == id;
            mats.push((self.players[owner].graveyard.cards().last().filter(|_| in_grave).map(|c| c.tracked()), printed));
            if in_grave {
                tributed_own.push((r.player, CardRef::grave(owner, self.players[owner].graveyard.len() - 1), id));
            }
        }
        // Spell Counters in place of the other Tributes: a Tribute Summon all
        // the same.
        let price = by_spirit.unwrap_or(0);
        self.remove_spirit_counters(tp, price);
        let count = if price > 0 { needed } else { tributes.len() };
        // A Tributed monster's trigger (Sangan) starts once the summon
        // has succeeded, in its window, or once it was negated.
        let tributed: Vec<Todo> = self.spawned.drain(before..).collect();
        self.summon_triggers.extend(tributed);
        let onto = tributes.iter().copied().find(|&z| z < MONSTER_ZONES);
        self.normal_summon_paid(tp, hand_idx, TributesPaid { by_spirit, count, onto, own: tributed_own, mats, atks }, set, counts, ev);
    }

    /// [`Self::normal_summon`], its Tributes gone already.
    pub(super) fn normal_summon_paid(&mut self, tp: PlayerId, hand_idx: usize, paid: TributesPaid, set: bool, counts: bool, ev: &mut Vec<Event>) {
        let TributesPaid { by_spirit, count, onto, own: tributed_own, mats, atks } = paid;
        // Court Audience: Jack's Knight without Tributing, and one of the
        // Knights in addition to the turn's Normal Summon (which is left).
        let in_hand = CardRef::hand(tp, hand_idx);
        if !set && count == 0 && self.tributes_for(in_hand) > 0 {
            self.use_sigil_rule(rule::NO_TRIBUTES_FOR, in_hand);
        }
        let counts = counts && (set || !self.use_sigil_rule(rule::ADDITIONAL_NORMAL_SUMMON, in_hand));
        // Fusilier Dragon, Behemoth the King of All Animals: with fewer
        // Tributes than its Level needs, its original stats change.
        let reduced = {
            let needed = self.tributes_for(CardRef::hand(tp, hand_idx));
            self.card_at(CardRef::hand(tp, hand_idx)).and_then(|id| self.card(id)).and_then(|c| {
                c.continuous().find_map(|k| match k {
                    Continuous::FewerTributes { n, atk } if by_spirit.is_none() && (*n as usize) < needed && count < needed => Some(if *atk > 0 { [*atk, c.def] } else { [(c.atk + 1) / 2, (c.def + 1) / 2] }),
                    _ => None,
                })
            })
        };
        // Normal Summoned (not Set) without the Tributes its Level needs
        // (Mist Archfiend, Swift Gaia the Fierce Knight).
        let untributed = !set && count == 0 && self.tributes_for(CardRef::hand(tp, hand_idx)) > 0;
        let moved = self.players[tp].hand.remove(hand_idx);
        let card = moved.id;
        // Light of Intervention: a Set is a Normal Summon in face-up
        // Defense Position.
        let face_up_set = set && self.no_sets();
        let set = set && !face_up_set;
        // Anime Rule #1.
        let in_defense = std::mem::take(&mut self.lasting.sigils.in_defense);
        let position = if set {
            Position::FaceDownDefense
        } else if face_up_set || in_defense {
            Position::FaceUpDefense
        } else {
            Position::FaceUpAttack
        };
        // Onto the first Tribute's zone (one of its own: Soul Exchange's is
        // the opponent's).
        let from_grave = self.lasting.summoned_from_grave.take().is_some_and(|u| u == moved.uid);
        let Some(zone) = self.place_monster_in(tp, moved, position, onto) else { return };
        if from_grave && let Some(m) = self.players[tp].monsters[zone].as_mut() {
            m.banish_leaving = true;
            m.clocked_in = (!set).then_some(tp);
        }
        if untributed && let Some(t) = self.tracked(CardRef::monster(tp, zone)) {
            self.lasting.untributed_summons.push(t);
        }
        if let Some(stats) = reduced
            && let Some(m) = self.players[tp].monsters[zone].as_mut()
        {
            m.base_stats = Some(stats);
        }
        // Tributed for this Tribute Summon or Set: their `tributed_for_summon`
        // effects, with the monster as the event's card (Skull Knight #2),
        // once the summon has succeeded, as the Tributes' other triggers.
        let before = self.spawned.len();
        self.lasting.tribute_summoned = if count == 0 { None } else { self.tracked(CardRef::monster(tp, zone)) };
        for (whose, at, id) in tributed_own {
            if let Some(id) = id {
                self.spawn_trigger_for(whose, at, id, Trigger::TributedForSummon, Some(CardRef::monster(tp, zone)));
            }
        }
        let tributed: Vec<Todo> = self.spawned.drain(before..).collect();
        self.summon_triggers.extend(tributed);
        if let Some(m) = self.players[tp].monsters[zone].as_mut() {
            m.tributes = count as u8;
            m.tributed = mats;
        }
        if by_spirit.is_some_and(|price| price > 0) {
            self.lasting.sigils.summoned_by_counters = self.tracked(CardRef::monster(tp, zone));
        }
        let growth = std::mem::take(&mut self.lasting.growth_paid);
        if !set
            && !growth.is_empty()
            && let Some(is) = self.tracked(CardRef::monster(tp, zone))
        {
            self.lasting.tributed_growth.retain(|g| g.0 != is.uid);
            self.lasting.tributed_growth.push((is.uid, growth));
        }
        // A Tribute Set isn't a Tribute Summon (Great Maju Garzett).
        if !set
            && !atks.is_empty()
            && let Some(is) = self.tracked(CardRef::monster(tp, zone))
        {
            self.lasting.tributed_atk.push((is, atks));
        }
        if !set && let Some(m) = self.players[tp].monsters[zone].as_mut() {
            m.summoned_normally = Some(self.turn);
            m.normal_turn = Some(self.turn);
        }
        // A summon an effect allows doesn't use it up (ygopro's
        // `Duel.Summon(tp, tc, true, nil)`).
        if counts {
            self.use_normal_summon(tp);
        }
        self.note_normal_summon(tp);
        // A Normal Summon (a Set isn't a Summon) counts for Dark Magic
        // Curtain.
        if !set || face_up_set {
            self.players[tp].summoned_this_turn = true;
        }
        ev.push(Event::Summon { player: tp, card, zone, set });
        if set {
            self.happenings.push(Happening::Set { at: CardRef::monster(tp, zone), card });
            self.sigils_hear(crate::script::op::event::SET, tp, 0, Some(CardRef::monster(tp, zone)), super::sigils::News::default());
            self.release_summon_triggers();
        } else {
            self.spawned.push(Todo::WouldSummon { r: CardRef::monster(tp, zone), card, kind: SummonKind::Normal });
        }
    }

    /// A monster is being summoned: each player, the turn player first,
    /// may negate it (Solemn Judgment) in a window that takes nothing
    /// else, then it succeeds.
    pub(super) fn would_summon(&mut self, r: CardRef, card: CardId, kind: SummonKind) {
        if !self.holds(r, card) {
            self.release_summon_triggers();
            return;
        }
        let tp = self.turn_player;
        // The Egyptian Gods: their Normal Summon can't be negated.
        let unnegatable = kind == SummonKind::Normal && self.summon_rule(card, crate::script::op::summon_rule::UNNEGATABLE_SUMMON).is_some();
        if !unnegatable {
            for p in [tp, opponent(tp)] {
                self.spawned.push(Todo::Window { responder: p, cause: WindowCause::WouldSummon(r) });
            }
        }
        self.spawned.push(Todo::SummonDone { r, card, kind });
    }

    /// The summon under way is over (it succeeded or was negated): the
    /// triggers of the monsters Tributed for it start.
    pub(super) fn release_summon_triggers(&mut self) {
        let t: Vec<Todo> = self.summon_triggers.drain(..).collect();
        self.spawned.extend(t);
    }

    /// A summon succeeded: both players may respond to it, and a Flip
    /// Summoned monster's FLIP effect starts. `group`: the monsters summoned
    /// at the same time (one, but for Multiply's Tokens or Valkyrion's
    /// three): one summon, one window, and a card watching summons
    /// (Card of Safe Return, Mysterious Puppeteer) triggers once for it.
    pub(super) fn summon_done(&mut self, group: Vec<(CardRef, CardId)>, kind: SummonKind) {
        // Summoned from a GY: whose, and whether its "when" missed.
        let mut from_grave = Vec::new();
        for &(r, _) in &group {
            let uid = self.field_card(r).map(|m| m.uid);
            if let Some(k) = self.from_grave.iter().position(|&(u, _, _)| Some(u) == uid) {
                let (_, gy, missed) = self.from_grave.remove(k);
                from_grave.push((r, gy, missed));
            }
        }
        // Those still there (a summon negated or gone stays out of it).
        let group: Vec<(CardRef, CardId)> = group.into_iter().filter(|&(r, card)| self.holds(r, card)).collect();
        let Some(&(first, _)) = group.first() else {
            self.release_summon_triggers();
            return;
        };
        self.note_summons(&group);
        // "When a monster is Special Summoned from your GY" (Card of Safe
        // Return): face-up cards, Spells and Traps too; once for the summon.
        let revived: Vec<(CardRef, PlayerId)> =
            from_grave.iter().filter(|&&(r, _, missed)| !missed && group.iter().any(|&(g, _)| g == r)).map(|&(r, gy, _)| (r, gy)).collect();
        if !revived.is_empty() {
            for p in 0..2 {
                let refs: Vec<CardRef> = (0..MONSTER_ZONES)
                    .map(|z| CardRef::monster(p, z))
                    .chain((0..SPELL_TRAP_ZONES).map(|z| CardRef::spell_trap(p, z)))
                    .chain(self.players[p].field_zone.iter().map(|_| CardRef::field_zone(p)))
                    .collect();
                for at in refs {
                    let Some(id) = self.field_card(at).filter(|f| f.position.is_face_up()).map(|f| f.card) else { continue };
                    let Some(e) = self.card(id).and_then(|c| c.effects.iter().find(|e| e.trigger == Trigger::SummonedFromGrave)) else { continue };
                    let whose = players_for(e.whose, p);
                    if let Some(&(r, _)) = revived.iter().find(|&&(_, gy)| whose.contains(&gy)) {
                        self.spawn_trigger(at, id, Trigger::SummonedFromGrave, Some(r));
                    }
                }
            }
        }
        // The Egyptian Gods: nothing answers their Normal Summon, the
        // Tributed monsters' effects included; Ra's own effect alone, and
        // nothing answers that (rule `egyptian-gods`).
        let unanswered = (kind == SummonKind::Normal && group.len() == 1)
            .then(|| self.summon_rule(group[0].1, crate::script::op::summon_rule::NO_ANSWERS_ON_SUMMON))
            .flatten();
        if let Some(own) = unanswered {
            self.summon_triggers.clear();
            self.sigils_hear_summon(&group, crate::script::op::summon::NORMAL, false);
            let (r, card) = group[0];
            self.lasting.own_chain = None;
            if own == 1 {
                let tributed = self.field_card(r).is_some_and(|m| m.tributes > 0);
                let bit = crate::script::op::summon::NORMAL | if tributed { crate::script::op::summon::TRIBUTE } else { 0 };
                if self.card(card).is_some_and(|c| c.effects.iter().any(|e| e.trigger == Trigger::Summoned && e.summon_kinds & bit != 0)) {
                    self.lasting.own_chain = self.tracked(r);
                    self.spawn_trigger(r, card, Trigger::Summoned, None);
                }
            }
            self.summon_group = Vec::new();
            self.lasting.summon_trap_lock = None;
            return;
        }
        // Their own triggers start before anyone answers the summon, with
        // those of the monsters Tributed for it.
        let bit = match kind {
            SummonKind::Normal => crate::script::op::summon::NORMAL,
            SummonKind::Flip => crate::script::op::summon::FLIP,
            SummonKind::Special => crate::script::op::summon::SPECIAL,
        };
        let tribute = |d: &Self, r| kind == SummonKind::Normal && d.lasting.tribute_summoned.is_some() && d.tracked(r) == d.lasting.tribute_summoned;
        for &(r, card) in &group {
            let bit = if tribute(self, r) { bit | crate::script::op::summon::TRIBUTE } else { bit };
            if kind == SummonKind::Flip {
                self.spawn_trigger(r, card, Trigger::Flip, None);
                self.spawn_trigger(r, card, Trigger::TurnedFaceUp, None);
                self.mark_flipped(r);
            }
            // A Tribute Summon is a Normal Summon too (Gilford the
            // Lightning).
            let tributed = kind == SummonKind::Normal && self.field_card(r).is_some_and(|m| m.tributes > 0);
            let bit = if tributed { bit | crate::script::op::summon::TRIBUTE } else { bit };
            // "When this card is Normal or Flip Summoned" (Senju): each
            // monster for itself.
            if self.card(card).is_some_and(|c| c.effects.iter().any(|e| e.trigger == Trigger::Summoned && e.summon_kinds & bit != 0)) {
                self.spawn_trigger(r, card, Trigger::Summoned, None);
            }
        }
        // A face-up monster's "each time a monster is summoned" (Mysterious
        // Puppeteer), the summoned ones' own included: once for the summon.
        // A Set Trap answers the summon in its window instead (Trap Hole).
        let special = kind == SummonKind::Special;
        // A face-up Spell/Trap's effect does as the monsters' (Stumbling).
        for p in 0..2 {
            let refs = (0..MONSTER_ZONES).map(|z| CardRef::monster(p, z)).chain((0..SPELL_TRAP_ZONES).map(|z| CardRef::spell_trap(p, z))).chain([CardRef::field_zone(p)]);
            for at in refs {
                let Some(m) = self.field_card(at).filter(|m| m.position.is_face_up()) else { continue };
                let id = m.card;
                let on_monster = at.loc == Location::Monster;
                let Some(c) = self.card(id) else { continue };
                let watching = c.effects.iter().enumerate().filter(|(_, e)| e.trigger == Trigger::MonsterSummoned && (on_monster || e.field_effect));
                // A ridden Dragon may have several riders' (Two-Seat Saddle).
                let most = if crate::ridden::is_ridden(id) { usize::MAX } else { 1 };
                let mut found = Vec::new();
                for (k, e) in watching.take(most) {
                    if e.special_summon.is_some_and(|s| s != special) || e.summon_kinds != 0 && e.summon_kinds & bit == 0 {
                        continue;
                    }
                    let whose = players_for(e.whose, p);
                    if let Some(&(r, _)) = group.iter().find(|(r, _)| whose.contains(&r.player)) {
                        found.push((k, r));
                    }
                }
                for (k, r) in found {
                    self.spawn_effect(at.player, at, id, k, Some(r));
                }
            }
        }
        self.sigils_hear_summon(&group, bit, true);
        self.summon_group = if group.len() > 1 { group.iter().map(|&(r, _)| r).collect() } else { Vec::new() };
        // Eagle Eye: no Trap Card answers a Normal Summon of it.
        self.lasting.summon_trap_lock = (kind == SummonKind::Normal)
            .then(|| self.tracked(first).map(|t| (first, t)))
            .flatten()
            .filter(|&(r, _)| self.own_rule(r, crate::script::op::rule::NO_TRAPS_ON_SUMMON) || self.sigil_rule(crate::script::op::rule::NO_TRAPS_ON_SUMMON, r));
        // Tactical Espionage: whatever becomes of the monster.
        self.lasting.sigil_trap_lock = self.lasting.summon_trap_lock.is_some_and(|(r, _)| self.sigil_rule(crate::script::op::rule::NO_TRAPS_ON_SUMMON, r));
        self.release_summon_triggers();
        let tp = self.turn_player;
        for p in [tp, opponent(tp)] {
            self.spawned.push(Todo::Window { responder: p, cause: WindowCause::Summon(first) });
        }
    }

    /// The monsters summoned with the one at `r`, it among them: itself
    /// alone unless they were summoned at the same time (`$event.cards`).
    pub(super) fn summoned_with(&self, r: CardRef) -> Vec<CardRef> {
        if self.summon_group.contains(&r) { self.summon_group.clone() } else { vec![r] }
    }

    /// `$event.cards`: the cards summoned with the one at `r`, or banished,
    /// drawn or destroyed with it.
    pub(super) fn happened_with(&self, r: CardRef) -> Vec<CardRef> {
        let group = self.tracked(r).map(|t| self.group_of(t)).unwrap_or_default();
        if group.is_empty() || r.loc == Location::Monster && self.summon_group.contains(&r) {
            return self.summoned_with(r);
        }
        group.iter().filter_map(|&t| self.find(t)).collect()
    }

    /// The `SummonDone`s spawned since `from` become one summon (monsters
    /// one action summoned at the same time: Multiply, Valkyrion).
    pub(super) fn group_summons(&mut self, from: usize) {
        let from = from.min(self.spawned.len());
        let done: Vec<usize> = (from..self.spawned.len()).filter(|&k| matches!(self.spawned[k], Todo::SummonDone { .. })).collect();
        if done.len() < 2 {
            return;
        }
        let mut group = [None; 10];
        let mut kind = SummonKind::Special;
        for (slot, &k) in done.iter().enumerate().take(group.len()) {
            if let Todo::SummonDone { r, card, kind: k2 } = self.spawned[k] {
                group[slot] = Some((r, card));
                kind = k2;
            }
        }
        for &k in done.iter().rev() {
            self.spawned.remove(k);
        }
        self.spawned.insert(done[0], Todo::SummonGroup { group, kind });
    }
}
