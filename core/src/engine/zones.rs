//! Moving cards between zones, LP, and the duel's end.

use super::*;
use crate::script::op::rule;

impl Duel {
    /// Take the card at `r` off where it is: (the card, properly summoned).
    /// A monster leaving the field takes its equip cards to the GY with it.
    /// The cards linked to the card at `r` that are destroyed when it
    /// leaves the field (Mask of Dispel).
    fn ended_with(&self, r: CardRef) -> Vec<CardRef> {
        let Some(t) = self.tracked(r) else { return Vec::new() };
        (0..2)
            .flat_map(|p| (0..SPELL_TRAP_ZONES).map(move |z| CardRef::spell_trap(p, z)))
            .filter(|&at| self.field_card(at).is_some_and(|f| f.tie.ends_with && f.equipped_to == Some(t)))
            .collect()
    }

    /// The card at `r` isn't destroyed by the effect resolving: Heart of
    /// Clear Water's monster by an effect that targets it, Fusion Sword
    /// Murasame Blade by any card effect, a card with Magic Reflector's
    /// counter by another card's (the counter goes instead).
    fn spared_destruction(&mut self, r: CardRef, ev: &mut Vec<Event>) -> bool {
        // No protection from a sigil (rule `sigils-are-not-cards`).
        if self.sigil_resolving() {
            return false;
        }
        let Some(me) = self.tracked(r) else { return false };
        let (source, targets) = self.effect_link.clone().unwrap_or_default();
        // Aegis of the Ocean Dragon Lord: for the rest of the turn.
        let turn_rule = self.turn_rule(rule::EFFECT_DESTROY_PROOF, r);
        if turn_rule || !self.lasting.exposed.contains(&me.uid) && self.rule_on(rule::EFFECT_DESTROY_PROOF, r) || self.sealed(r) {
            let rules = self.live_rules(rule::EFFECT_DESTROY_PROOF).into_iter().filter(|&(at, pred)| !self.unaffected_by(r, at) && self.script_pred_on(at, pred, r)).map(|x| x.0);
            let by = Self::only_sigil(rules.chain(self.sealed_by(r))).filter(|_| !turn_rule);
            if let Some(by) = by {
                self.tell_saved(r, by, false, ev);
            }
            return true;
        }
        if targets.contains(&me) && self.rule_on(rule::TARGETED_DESTROY_PROOF, r) {
            return true;
        }
        // Exodia Necross: no Spell/Trap effect; Different Dimension Dragon:
        // none that doesn't target it.
        let spell_trap = self.lasting.effect_card.and_then(|id| self.card(id)).is_some_and(|c| matches!(c.kind, CardKind::Spell | CardKind::Trap));
        if spell_trap && (self.rule_on(rule::SPELL_TRAP_DESTROY_PROOF, r) || !targets.contains(&me) && self.rule_on(rule::UNTARGETED_SPELL_TRAP_DESTROY_PROOF, r)) {
            return true;
        }
        // Pandemonium Watchbear.
        if let Some(p) = self.effect_player {
            let holds = |kind: u16| -> Vec<CardRef> { self.live_rules(kind).into_iter().filter(|&(at, pred)| at.player != p && self.script_pred_on(at, pred, r)).map(|x| x.0).collect() };
            let mut by = holds(rule::OPPONENT_EFFECT_PROOF);
            // Invincible.
            if by.is_empty() && spell_trap {
                by = holds(rule::OPPONENT_SPELL_TRAP_PROOF);
                by.retain(|at| at.loc == Location::Sigil);
            }
            if !by.is_empty() {
                if let Some(by) = Self::only_sigil(by.into_iter()) {
                    self.tell_saved(r, by, false, ev);
                }
                return true;
            }
        }
        if source != Some(me)
            && let Some(f) = self.field_card_mut(r).filter(|f| f.shields > 0)
        {
            f.shields -= 1;
            return true;
        }
        // The Seal of Orichalcos: the first time a card effect would destroy
        // it each turn, it isn't.
        let turn = self.turn;
        if let Some(f) = self.field_card(r).filter(|f| f.position.is_face_up())
            && self.card(f.card).is_some_and(|c| c.continuous().any(|k| *k == Continuous::IndestructibleOncePerTurn))
            && !self.negated_at(r)
            && !self.lasting.spared_once.contains(&(me.uid, turn))
        {
            self.lasting.spared_once.push((me.uid, turn));
            return true;
        }
        let spared = self.spared_by_limited(r);
        if spared && let Some((_, by, _)) = self.lasting.sigils.spared {
            self.tell_saved(r, by, false, ev);
        }
        spared
    }

    /// The card at `r` is saved by the sigil at `by`.
    pub(super) fn tell_saved(&self, r: CardRef, by: CardRef, battle: bool, ev: &mut Vec<Event>) {
        if let (Some(card), Some(by)) = (self.card_at(r), self.card_at(by)) {
            ev.push(Event::Saved { player: r.player, card, at: r, battle, by });
        }
    }

    /// A face-up card left the field from `r`: its `left_field(this)`
    /// effect applies, with no chain (Spiritual Energy Settle Machine).
    fn left_field_effect(&mut self, r: CardRef, card: CardId, is: Tracked) {
        let Some(effect) = self.card(card).and_then(|c| c.effects.iter().position(|e| e.trigger == Trigger::LeftField)) else { return };
        if self.negated_at(r) {
            return;
        }
        self.spawned.push(Todo::Unchained(Pending { player: r.player, source: r, card, trigger: Trigger::LeftField, trigger_card: None, is: Some(is), trigger_id: None, effect, news: News::default(), order: 0 }));
    }

    pub(super) fn take(&mut self, r: CardRef, ev: &mut Vec<Event>) -> Option<(Card, bool)> {
        let taken = self.take_from(r, ev);
        // An Equip Card on its way somewhere: only this step's.
        if let Some((moved, _)) = &taken {
            self.lasting.sigils.leaving_equips.retain(|&(u, _)| u != moved.uid || is_field(r.loc));
        }
        // Night Assailant: a card taken from a hand, on its way to the GY.
        if let Some((moved, _)) = &taken {
            self.lasting.from_hand.retain(|&u| u != moved.uid);
            if r.loc == Location::Hand {
                self.lasting.from_hand.push(moved.uid);
            }
        }
        taken
    }

    fn take_from(&mut self, r: CardRef, ev: &mut Vec<Event>) -> Option<(Card, bool)> {
        let p = r.player;
        match r.loc {
            Location::Monster => {
                let equips = self.equips_of(r);
                let links = self.links_of(r);
                // The ATK it had there (Time Wizard's damage, Catapult
                // Turtle's): face-up, or its ATK if Set.
                let face_up = self.field_card(r).is_some_and(|m| m.position.is_face_up());
                let atk = if face_up { self.atk(r) } else { self.base_atk(r) };
                let level = self.level_of(r);
                let ended = self.ended_with(r);
                let def = if face_up { self.def(r) } else { self.base_def(r) };
                self.sigils_hear_leaving(r);
                self.counters_leaving(r);
                let hiccup = self.swallower_leaving(r);
                let field_races = if face_up { self.races_of(r) } else { Vec::new() };
                let same_type = face_up && field_races == self.card_at(r).and_then(|id| self.card(id)).and_then(|c| c.race.clone()).into_iter().collect::<Vec<_>>();
                let mut m = self.players[p].monsters.get_mut(r.idx)?.take()?;
                // Without its riders, whose effects it had till now.
                let with_riders = m.card;
                m.card = crate::ridden::plain(m.card);
                let destroyed = self.lasting.sigils.mount_destroyed;
                if same_type {
                    self.leaving_same_type.push(m.card);
                }
                if face_up {
                    self.left_races.retain(|(c, _)| *c != m.card);
                    self.left_races.push((m.card, field_races));
                }
                if face_up {
                    self.left_field_effect(r, with_riders, m.tracked());
                    if !self.lasting.unsummoned.contains(&m.tracked()) {
                        self.note_banished_leaving(m.card, m.uid);
                        // Graverise.
                        if m.banish_leaving && !self.lasting.banish_leaving.contains(&m.uid) {
                            self.lasting.banish_leaving.push(m.uid);
                        }
                    }
                }
                // The Level given to it this turn (Stepladder) was that
                // monster's, on the field.
                self.lasting.level_set.retain(|s| s.0 != m.uid);
                if m.proper {
                    self.lasting.taken_proper.push(m.uid);
                }
                self.left_atk.push(Left { host: m.equipped_to, level, standbys: m.own_standbys, at: r, card: m.card, atk, def, face_up, marked: m.marked });
                if m.marked {
                    self.marked_left.push(m.uid);
                }
                // Ojamagic's Token.
                if m.leave_damage > 0 {
                    self.grave_damage.push((p, m.leave_damage, p, None));
                }
                self.leaving_field.push(m.card);
                self.leaving_monsters.push((m.card, p));
                // Guardian Tryce, in the GY: its Tributes.
                if !m.tributed.is_empty() {
                    let gone = crate::pile::Tracked { uid: m.uid, life: m.life + 1 };
                    self.lasting.tribute_mats.retain(|(t, _)| t.uid != m.uid);
                    self.lasting.tribute_mats.push((gone, m.tributed.clone()));
                }
                for (eq_card, eq) in equips {
                    self.lasting.sigils.mount_destroyed = destroyed;
                    if self.dismounts(eq) {
                        continue;
                    }
                    self.lasting.sigils.mount_destroyed = false;
                    // Orb of Yasaka: it follows its monster to the hand.
                    if face_up && eq.player == p && self.card(eq_card).is_some_and(|c| c.effects.iter().any(|e| e.trigger == Trigger::EquippedReturned)) {
                        self.lost_equips.push((m.uid, eq_card, self.owner_of(eq)));
                    }
                    self.send_to_grave(eq, ev);
                }
                for (uid, found) in hiccup {
                    let at = self.gone_to(uid);
                    self.sigils_trigger_at(found, at);
                }
                // Cards linked to it stay, linked to nothing (`destroy`
                // destroys them when it is destroyed).
                for l in links {
                    if let Some(f) = self.field_card_mut(l) {
                        f.equipped_to = None;
                    }
                }
                for l in ended {
                    self.destroy(l, false, ev);
                }
                Some((m.as_card(), m.proper))
            }
            Location::SpellTrap | Location::FieldZone => {
                let ended = self.ended_with(r);
                self.counters_leaving(r);
                let s = if r.loc == Location::SpellTrap { self.players[p].spell_traps.get_mut(r.idx)?.take() } else { self.players[p].field_zone.take() }?;
                if s.position.is_face_up() {
                    self.left_field_effect(r, s.card, s.tracked());
                    self.note_banished_leaving(s.card, s.uid);
                    if s.banish_leaving {
                        self.lasting.banish_leaving.push(s.uid);
                    }
                }
                self.left_atk.push(Left { host: s.equipped_to, level: 0, standbys: s.own_standbys, at: r, card: s.card, atk: 0, def: 0, face_up: s.position.is_face_up(), marked: s.marked });
                if s.marked {
                    self.marked_left.push(s.uid);
                }
                // Sent from the field to the GY (Black Pendant, Gust).
                self.leaving_field.push(s.card);
                // An Equip Card that was equipped (Morale Boost); not a
                // link (Call of the Haunted).
                if s.equipped_to.is_some() && !s.tie.link && s.position.is_face_up() {
                    self.equip_news(p, s.card, true);
                    if !self.no_sigils() {
                        self.lasting.sigils.leaving_equips.retain(|&(u, _)| u != s.uid);
                        self.lasting.sigils.leaving_equips.push((s.uid, p));
                    }
                }
                if s.rider {
                    self.sync_riders();
                }
                if let Some(m) = s.equipped_to.and_then(|t| self.find(t)) {
                    if s.tie.ends_with && !s.tie.bound_leaves {
                        // Mask of Dispel leaving lets its Spell be.
                    } else {
                        self.let_go(m, s.tie, true, ev);
                    }
                }
                for l in ended {
                    self.destroy(l, false, ev);
                }
                Some((s.as_card(), false))
            }
            _ => {
                self.pile_taken.push(r);
                let pl = &mut self.players[p];
                let pile = match r.loc {
                    Location::Hand => &mut pl.hand,
                    Location::Grave => &mut pl.graveyard,
                    Location::Deck => &mut pl.deck,
                    Location::Banished => &mut pl.banished,
                    _ => &mut pl.extra,
                };
                if r.idx >= pile.len() {
                    return None;
                }
                let card = pile.remove(r.idx);
                self.deck_face_up.retain(|&u| u != card.uid);
                self.drawn_face_up.retain(|&u| u != card.uid);
                // A mark kept in the GY ends once the card leaves it.
                if r.loc == Location::Grave {
                    self.marked_left.retain(|&u| u != card.uid);
                }
                // Penguin Knight: from its owner's Deck by the opponent's
                // effect.
                if r.loc == Location::Hand && self.effect_player.is_some_and(|e| e != p) {
                    self.lasting.opp_from_hand.push(card.id);
                }
                if r.loc == Location::Deck && self.effect_player.is_some_and(|e| e != p) {
                    self.opp_milled.push(card.id);
                }
                let pl = &mut self.players[p];
                let mut proper = false;
                if r.loc == Location::Grave
                    && let Some(i) = pl.grave_proper.iter().position(|&c| c == card.id)
                {
                    pl.grave_proper.remove(i);
                    proper = true;
                }
                if r.loc == Location::Banished
                    && let Some(i) = self.lasting.banished_proper.iter().position(|&u| u == card.uid)
                {
                    self.lasting.banished_proper.remove(i);
                    proper = true;
                }
                if proper {
                    self.lasting.taken_proper.push(card.uid);
                }
                Some((card, proper))
            }
        }
    }

    /// Take several cards at once: a pile's last first, so the others keep
    /// their places. (where it was, the card, properly summoned, its
    /// owner).
    pub(super) fn take_all(&mut self, refs: &[CardRef], ev: &mut Vec<Event>) -> Vec<(CardRef, Card, bool, PlayerId)> {
        let mut refs = refs.to_vec();
        refs.sort_by_key(|r| std::cmp::Reverse(r.idx));
        refs.dedup();
        refs.into_iter()
            .filter_map(|r| {
                let owner = self.owner_of(r);
                self.take(r, ev).map(|(card, proper)| (r, card, proper, owner))
            })
            .collect()
    }

    /// Put `card` in its owner's GY (a Token is gone instead).
    pub(super) fn put_in_grave(&mut self, owner: PlayerId, moved: Card, proper: bool) {
        let card = moved.id;
        let from_field = self.leaving_field.iter().position(|&c| c == card).map(|i| self.leaving_field.remove(i)).is_some();
        if self.card(card).is_some_and(|c| c.is_token()) {
            return;
        }
        // Unmarked Grave: here after all.
        if self.lasting.banish_leaving.contains(&moved.uid) && self.grave_instead(owner, moved) {
            self.stays_unbanished(moved);
        }
        // Banisher of the Light: banished instead.
        if self.banished_leaving(owner, moved) {
            return;
        }
        if self.banisher().is_some() || self.banished_by_count(owner, card) {
            self.keep_banished(owner, moved);
            self.banished_instead.push((owner, card));
            self.note_banished(CardRef::new(owner, Location::Banished, self.players[owner].banished.len() - 1));
            return;
        }
        self.players[owner].graveyard.push(moved);
        // A monster from a Monster Zone (Last Will's "a monster on your side
        // of the field").
        let from_monsters_of = from_field
            .then(|| self.leaving_monsters.iter().position(|&(c, _)| c == card))
            .flatten()
            .map(|i| self.leaving_monsters.remove(i).1);
        // The card as the GY holds it (a pile renews what it takes).
        let card_now = self.players[owner].graveyard.cards().last().map_or(moved.tracked(), |c| c.tracked());
        // Malice Doll of Demise: from the field by a Continuous Spell
        // Card's effect (not a cost: rule `malice-doll-of-demise`).
        if from_monsters_of.is_some()
            && self.lasting.effect_card.and_then(|id| self.card(id)).is_some_and(|c| c.kind == CardKind::Spell && c.subtypes.contains(&crate::card::Subtype::Continuous))
        {
            let in_standby = (self.phase == Phase::Standby && self.turn_player == owner).then_some(self.turn);
            self.spell_sent.push(Avenged { is: card_now, owner, in_standby, face_up: true });
        }
        self.grave_log.push(GraveLog { turn: self.turn, owner, card: card_now, battle: false, by: self.effect_player, from_monsters_of, destroyed_by: None });
        // Skull Invitation, Fatal Abacus (a Monster Card from a Monster
        // Zone): its owner takes damage (dealt once the step is done), from
        // each such card.
        let is_monster = self.card(card).is_some_and(|c| c.is_monster());
        for (by, at, c) in self.continuous() {
            if let Continuous::GraveDamage { n, monsters } = c
                && (!monsters || is_monster && from_monsters_of.is_some())
            {
                self.grave_damage.push((owner, n, by, self.tracked(at)));
            }
        }
        if proper {
            self.players[owner].grave_proper.push(card);
        }
        // Sent to the GY (Sword of Deep-Seated), or from the field
        // (Sangan): its effect starts there.
        let at = CardRef::new(owner, Location::Grave, self.players[owner].graveyard.len() - 1);
        if from_field {
            self.spawn_trigger(at, card, Trigger::LeftFieldToGrave, None);
        }
        if from_monsters_of.is_some() {
            self.spawn_trigger(at, card, Trigger::MonsterZoneToGrave, None);
        }
        self.spawn_trigger(at, card, Trigger::SentToGrave, None);
        if let Some(i) = self.lasting.from_hand.iter().position(|&u| u == moved.uid) {
            self.lasting.from_hand.remove(i);
            self.spawn_trigger(at, card, Trigger::HandToGrave, None);
        }
        if let Some(i) = self.opp_milled.iter().position(|&c| c == card) {
            self.opp_milled.remove(i);
            self.spawn_trigger(at, card, Trigger::MilledByOpp, None);
            self.spawn_trigger(at, card, Trigger::HandOrDeckByOpp, None);
        } else if let Some(i) = self.lasting.opp_from_hand.iter().position(|&c| c == card) {
            self.lasting.opp_from_hand.remove(i);
            self.spawn_trigger(at, card, Trigger::HandOrDeckByOpp, None);
            self.spawn_trigger(at, card, Trigger::HandByOpp, None);
        }
        // For the Traps that answer it (Michizure, Gust).
        let destroyed_by = self.destroying.flatten().filter(|_| from_field);
        self.happenings.push(Happening::ToGrave { at, card, from_field, destroyed_by });
        if is_monster {
            self.monster_to_grave(owner, at);
            // 1: from the field; 2: by an effect of the opponent's card, not
            // a cost.
            let by_opp = self.effect_player == Some(opponent(owner)) && !self.lasting.sigils.paying && !self.sigil_resolving();
            self.sigils_hear(crate::script::op::event::TO_GRAVEYARD, owner, u16::from(from_field) | u16::from(by_opp) << 1, Some(at), News::default());
            // Whoever controlled it, whosever GY it is.
            if let Some(p) = from_monsters_of {
                self.sigils_hear(crate::script::op::event::FIELD_MONSTER_TO_GRAVEYARD, p, 0, Some(at), News::default());
            }
        }
        if let Some(i) = self.lasting.sigils.leaving_equips.iter().position(|&(u, _)| u == moved.uid) {
            let (_, p) = self.lasting.sigils.leaving_equips.remove(i);
            self.sigils_hear(crate::script::op::event::EQUIP_CARD_TO_GRAVEYARD, p, 0, Some(at), News::default());
        }
        if from_monsters_of.is_some()
            && let Some(i) = self.leaving_same_type.iter().position(|&c| c == card)
        {
            self.leaving_same_type.remove(i);
            self.monster_left_field(owner, at);
        }
    }

    /// A face-up card left the field: `banished_when_it_leaves(this_card)`
    /// banishes it wherever it would go, its effects negated or not (Dark
    /// Magician of Chaos).
    fn note_banished_leaving(&mut self, card: CardId, uid: Uid) {
        if self.card(card).is_some_and(|c| c.continuous().any(|c| matches!(c, Continuous::Rule { kind: rule::BANISHED_LEAVING, .. }))) {
            self.lasting.banish_leaving.push(uid);
        }
    }

    /// `moved`, on its way somewhere from the field, is banished instead
    /// (Dark Magician of Chaos): whether it was.
    pub(super) fn banished_leaving(&mut self, owner: PlayerId, moved: Card) -> bool {
        if !self.lasting.banish_leaving.contains(&moved.uid) {
            return false;
        }
        // Unmarked Grave: to the GY, wherever it was going.
        if self.grave_instead(owner, moved) {
            self.send_instead(owner, moved);
            self.lasting.unmarked.told.push((owner, moved.id));
            return true;
        }
        let Some(i) = self.lasting.banish_leaving.iter().position(|&u| u == moved.uid) else { return false };
        self.lasting.banish_leaving.remove(i);
        self.not_to_grave(moved.id);
        if let Some(i) = self.leaving_monsters.iter().position(|&(c, _)| c == moved.id) {
            self.leaving_monsters.remove(i);
        }
        self.keep_banished(owner, moved);
        self.banished_instead.push((owner, moved.id));
        true
    }

    /// `moved` goes to its owner's banished cards; one that was properly
    /// summoned still counts as that there (Dimension Fusion).
    fn keep_banished(&mut self, owner: PlayerId, moved: Card) {
        if self.lasting.taken_proper.contains(&moved.uid) {
            self.lasting.banished_proper.push(moved.uid);
        }
        self.players[owner].banished.push(moved);
    }

    /// `p` takes `n` damage (battle or effect): Traps answer it (Numinous
    /// Healer).
    pub(super) fn take_damage(&mut self, p: PlayerId, n: i32, battle: bool, ev: &mut Vec<Event>) {
        if !battle {
            return self.effect_damage(p, n, ev);
        }
        if n <= 0 || self.is_over() || self.damage_spared(p) {
            return;
        }
        // Hallowed Life Barrier: none from the opponent's cards (a battle's
        // is always from the opponent's monster).
        if self.opponent_damage_spared(p) {
            return;
        }
        self.change_lp(p, -n, LpCause::Battle, ev);
        self.last_battle_damage[p] = n;
        let turn = self.turn;
        let sum = &mut self.lasting.sigils.battle_damage[p];
        *sum = (turn, n + if sum.0 == turn { sum.1 } else { 0 });
        let direct = self.attacking().is_some_and(|(_, t)| t == AttackTarget::Direct);
        self.happenings.push(Happening::Damage { player: p, direct });
        self.lp_lost(p, n);
    }

    /// A card keeps `p` from taking effect damage now, by the effect
    /// resolving.
    pub(super) fn effect_damage_spared(&self, p: PlayerId) -> bool {
        self.damage_spared(p)
            // Pikeru's Circle of Enchantment.
            || self.lasting.no_effect_damage.contains(&(p, self.turn))
            // Des Wombat: while it is face-up on its controller's field.
            || self.live_rules(rule::NO_EFFECT_DAMAGE_WHILE).iter().any(|&(at, _)| at.player == p)
            // Hallowed Life Barrier: none from the opponent's cards.
            || self.effect_player == Some(opponent(p)) && self.opponent_damage_spared(p)
    }

    /// `p` takes no damage at all now (Crush Card Virus).
    pub(super) fn damage_spared(&self, p: PlayerId) -> bool {
        self.no_damage_until.iter().any(|&(q, t)| q == p && self.turn <= t)
    }

    /// A card taken off the field went somewhere other than the GY (the
    /// hand, banished).
    pub(super) fn not_to_grave(&mut self, card: CardId) {
        if let Some(i) = self.leaving_field.iter().position(|&c| c == card) {
            self.leaving_field.remove(i);
        }
    }

    /// Put `card` in its owner's hand (an Extra Deck monster goes back to
    /// the Extra Deck, a Token is gone). `false`: it is banished instead
    /// (Dark Magician of Chaos).
    pub(super) fn put_in_hand(&mut self, owner: PlayerId, moved: Card, ev: &mut Vec<Event>) -> bool {
        let card = moved.id;
        if self.banished_leaving(owner, moved) {
            return false;
        }
        self.not_to_grave(card);
        match self.card(card) {
            Some(c) if c.is_token() => {}
            Some(c) if c.is_extra_deck() => {
                self.players[owner].extra.push(moved);
                ev.push(Event::ReturnedToExtra { player: owner, card });
            }
            _ => self.players[owner].hand.push(moved),
        }
        // Orb of Yasaka: the Equip Card sent to the GY with it answers.
        let (mine, rest): (Vec<_>, Vec<_>) = std::mem::take(&mut self.lost_equips).into_iter().partition(|&(uid, _, _)| uid == moved.uid);
        self.lost_equips = rest;
        for (_, eq_card, eq_owner) in mine {
            if let Some(i) = self.players[eq_owner].graveyard.cards().iter().rposition(|c| c.id == eq_card) {
                self.spawn_trigger_for(eq_owner, CardRef::grave(eq_owner, i), eq_card, Trigger::EquippedReturned, None);
            }
        }
        true
    }

    /// Banish `moved`, that was at `from`, by `by`'s effect. A Token is gone
    /// instead: whether it was banished.
    pub(super) fn put_in_banished(&mut self, owner: PlayerId, moved: Card, from: CardRef, by: PlayerId, ev: &mut Vec<Event>) -> bool {
        let card = moved.id;
        // Unmarked Grave: not when banishing it is a cost.
        if from.loc == Location::Monster && !self.lasting.sigils.paying && self.grave_instead(owner, moved) {
            self.send_instead(owner, moved);
            ev.push(Event::SentToGrave { player: owner, card });
            return false;
        }
        self.not_to_grave(card);
        if self.card(card).is_some_and(|c| c.is_token()) {
            return false;
        }
        self.lasting.banish_leaving.retain(|&u| u != moved.uid);
        self.keep_banished(owner, moved);
        ev.push(Event::Banished { player: from.player, card, by });
        let at = CardRef::new(owner, Location::Banished, self.players[owner].banished.len() - 1);
        self.note_banished(at);
        // 1: by its own player (Pawn Ticket).
        if from.loc == Location::Grave {
            self.sigils_hear(crate::script::op::event::BANISHED_FROM_GRAVEYARD, from.player, u16::from(by == from.player), Some(at), News::default());
        }
        true
    }

    /// Of the cards at `what`, an opponent's (`by`) card about to destroy
    /// and send them to the GY, the Trap Monsters a Tiki Soul lets their
    /// player Set instead, for the first player who has any: that player,
    /// the Tiki Soul, and the cards (rule `tiki-soul`).
    pub(super) fn tiki_savable(&self, what: &[CardRef], by: Option<PlayerId>) -> Option<(PlayerId, CardId, Vec<CardRef>)> {
        let live = self.continuous();
        for p in [self.turn_player, opponent(self.turn_player)] {
            if by.is_none_or(|b| b == p) {
                continue;
            }
            let souls: Vec<CardRef> = live.iter().filter(|(q, r, c)| *q == p && *c == Continuous::SetsDestroyedTrapMonsters && self.trap_monster_at(*r).is_some()).map(|&(_, r, _)| r).collect();
            let Some(&soul) = souls.first() else { continue };
            let saved: Vec<CardRef> = what
                .iter()
                .copied()
                .filter(|&r| {
                    r.loc == Location::Monster
                        && r.player == p
                        && self.owner_of(r) == p
                        && (souls.len() > 1 || r != soul)
                        && self.field_card(r).is_some_and(|f| f.position.is_face_up())
                        && self.trap_monster_at(r).is_some_and(|t| !t.not_trap)
                        && self.card_at(r).and_then(|id| self.card(id)).is_some_and(|c| c.kind == CardKind::Trap)
                })
                .collect();
            let free = self.players[p].free_spell_trap_zones();
            if !saved.is_empty() && saved.len() <= free {
                return Some((p, self.card_at(soul).unwrap_or_default(), saved));
            }
        }
        None
    }

    /// Tiki Soul: the Trap Monster at `r` is Set in its controller's Spell
    /// & Trap Zone instead of being destroyed.
    pub(super) fn tiki_set(&mut self, r: CardRef, ev: &mut Vec<Event>) {
        let p = r.player;
        let Some(zone) = self.players[p].free_spell_trap_zone() else { return };
        let Some((moved, _)) = self.take(r, ev) else { return };
        let card = moved.id;
        self.players[p].spell_traps[zone] = Some(FieldCard::placed(moved, Position::FaceDownDefense, self.turn));
        ev.push(Event::SetSpellTrap { player: p, zone, card, field: false });
    }

    /// Destroy the card at `r` (by battle or by an effect): to its
    /// owner's GY.
    pub(super) fn destroy(&mut self, r: CardRef, battle: bool, ev: &mut Vec<Event>) -> bool {
        self.destroy_as(r, battle, false, ev)
    }

    /// [`Self::destroy`]; `banish`: banished instead of going to the GY
    /// (Nobleman of Crossout). From the hand or Deck too (Chain
    /// Destruction).
    pub(super) fn destroy_as(&mut self, r: CardRef, battle: bool, banish: bool, ev: &mut Vec<Event>) -> bool {
        if !battle && self.spared_destruction(r, ev) {
            return false;
        }
        // Unmarked Grave.
        let banish = banish && !self.chosen_for_grave(r);
        let shuffle = std::mem::take(&mut self.battle_shuffle) && battle && !banish;
        let bottom = std::mem::take(&mut self.battle_bottom) && battle && !banish && !shuffle;
        // Mystic Swordsman LV6: a monster its destroyer doesn't own goes on top
        // of its owner's Deck.
        let to_top = std::mem::take(&mut self.destroy_to_top) && !banish && !battle && self.effect_player.is_some_and(|p| p != self.owner_of(r));
        // An Equip Card destroyed while equipped (Smoke Grenade of the
        // Thief): its trigger in the GY.
        let equipped = !battle && r.loc == Location::SpellTrap && self.field_card(r).is_some_and(|f| f.equipped_to.is_some() && !f.tie.link);
        let owner = self.owner_of(r);
        let me = self.tracked(r);
        // Its Union Monster is destroyed instead (Y-Dragon Head).
        if !battle
            && r.loc == Location::Monster
            && let Some(union) = self.union_shield(r, false)
        {
            self.destroy_as(union, false, banish, ev);
            return false;
        }
        // Dented Shield: its player is asked first.
        if !battle && self.shield_waits(r, banish) {
            return false;
        }
        let set_card = matches!(r.loc, Location::SpellTrap | Location::FieldZone) && self.field_card(r).is_some_and(|f| !f.position.is_face_up());
        // A face-down monster too, for `destroyed_while_set` (Sand Moth).
        let face_down_card = set_card || (r.loc == Location::Monster && self.field_card(r).is_some_and(|f| !f.position.is_face_up()));
        // Timidity.
        if set_card && !self.set_shields.is_empty() && !self.sigil_resolving() {
            return false;
        }
        // A monster's linked Spells/Traps (Spellbinding Circle) and an
        // equip's bound monster (Premature Burial) are destroyed with it.
        let linked: Vec<CardRef> = if r.loc == Location::Monster { self.links_of(r).into_iter().filter(|l| l.loc != Location::Monster).collect() } else { Vec::new() };
        let bound = self.field_card(r).filter(|f| f.tie.bound_destroyed || f.tie.banish_bound).and_then(|_| self.equipped_monster(r));
        // Banished instead (Fulfillment of the Contract, Re-Fusion).
        let banish_bound = self.field_card(r).is_some_and(|f| f.tie.banish_bound);
        let face_up = self.field_card(r).is_some_and(|f| f.position.is_face_up());
        let attack_position = self.field_card(r).is_some_and(|f| f.position == Position::FaceUpAttack);
        // It had been flipped face-up since it came to the field, by any
        // means (Batteryman Micro-Cell).
        let was_flipped = self.field_card(r).is_some_and(|f| f.flipped_turn.is_some());
        // Whose card effect destroyed it (Dark Necrofear); by battle, the
        // Damage Step's end records the monster's controller.
        let destroyed_by = if battle { None } else { self.effect_player };
        let fell = self.field_card(r).filter(|_| r.loc == Location::Monster).map(|f| lasting::Fell {
            uid: f.uid,
            turn: self.turn,
            batch: self.lasting.batch,
            controller: r.player,
            face_up,
            counters: f.counters,
            by: if battle { self.battle_killer.map(|k| k.player) } else { self.effect_player },
            flipped: battle && self.attack_flipped == Some(f.tracked()),
            summoned_by: f.summoned_by,
        });
        // What sigils answer, as the monster was on the field.
        let mut lost = Vec::new();
        let (heard, heard_grave) = if r.loc == Location::Monster {
            use crate::script::op::event;
            let news = News { batch: self.lasting.batch, amount: self.atk(r).max(0), def: self.def(r).max(0), ..News::by(self.battle_killer.filter(|_| battle).and_then(|k| self.tracked(k))) };
            self.note_destroyed_names(r);
            if battle {
                self.note_felled(r);
            }
            lost = self.lost_to(r);
            let grave = if owner == r.player { self.sigils_answering(event::DESTROYED_TO_GRAVEYARD, r.player, u16::from(!battle), Some(r), news) } else { Vec::new() };
            (self.sigils_answering(event::MONSTER_DESTROYED, r.player, if battle { 1 } else { 2 | u16::from(self.effect_player == Some(opponent(r.player))) << 2 }, Some(r), news), grave)
        } else {
            Default::default()
        };
        // Necklace of Command: its Equip Cards go to the GY with it.
        let equips: Vec<CardId> = if r.loc == Location::Monster { self.equips_of(r).into_iter().map(|(id, _)| id).collect() } else { Vec::new() };
        self.lasting.sigils.mount_destroyed = r.loc == Location::Monster;
        let taken = self.take(r, ev);
        self.lasting.sigils.mount_destroyed = false;
        let Some((moved, proper)) = taken else { return false };
        for id in equips {
            let found = (0..2).find_map(|p| (0..self.players[p].graveyard.len()).rev().find(|&i| self.players[p].graveyard.card(i).is_some_and(|c| c.id == id)).map(|i| (p, i)));
            if let Some((p, i)) = found {
                if battle {
                    self.spawn_trigger_for(r.player, CardRef::grave(p, i), id, Trigger::EquippedDiedByBattle, None);
                }
                self.spawn_trigger_for(r.player, CardRef::grave(p, i), id, Trigger::EquippedDied, None);
            }
        }
        self.lasting.fell.extend(fell);
        let card = moved.id;
        if face_up && is_field(r.loc) {
            self.destroyed_up.push(card);
        }
        // By whose effect (Gust): the effect resolving, unless by battle.
        let by = if battle { None } else { self.effect_player };
        let destroying = self.destroying.replace(by);
        if banish {
            ev.push(Event::Destroyed { player: r.player, card, battle });
            self.put_in_banished(owner, moved, r, r.player, ev);
        } else if shuffle || to_top || bottom {
            // Grave Protector: shuffled into the Deck (an Extra Deck monster
            // goes back to the Extra Deck, a Token is gone), not sent to the GY.
            // Amazoness Trainee: on the bottom of it.
            ev.push(Event::Destroyed { player: r.player, card, battle });
            if !self.banished_leaving(owner, moved) {
                self.not_to_grave(card);
                if let Some(i) = self.leaving_monsters.iter().position(|&(c, _)| c == card) {
                    self.leaving_monsters.remove(i);
                }
                if self.card(card).is_some_and(|c| c.is_extra_deck()) {
                    self.players[owner].extra.push(moved);
                    ev.push(Event::ReturnedToExtra { player: owner, card });
                } else if !self.card(card).is_some_and(|c| c.is_token()) {
                    let is = moved.tracked();
                    if bottom {
                        self.players[owner].deck.insert(0, moved);
                    } else {
                        self.players[owner].deck.push(moved);
                    }
                    ev.push(Event::ReturnedToDeck { player: owner, card, bottom });
                    if shuffle {
                        self.shuffle_deck(owner);
                    }
                    self.returned_to_deck(r, card, is);
                }
            }
        } else {
            self.put_in_grave(owner, moved, proper);
            if equipped && let Some(i) = self.players[owner].graveyard.len().checked_sub(1).filter(|&i| self.players[owner].graveyard.card(i).is_some_and(|c| c.id == card)) {
                self.spawn_trigger_for(r.player, CardRef::grave(owner, i), card, Trigger::DestroyedWhileEquipped, None);
            }
            // Destroyed by battle: not by anyone's effect.
            if let Some(l) = self.grave_log.last_mut().filter(|l| l.card.uid == moved.uid) {
                l.destroyed_by = destroyed_by;
                if battle {
                    l.battle = true;
                    l.by = None;
                }
            }
            ev.push(Event::Destroyed { player: r.player, card, battle });
        }
        self.destroying = destroying;
        for l in linked {
            self.destroy(l, false, ev);
        }
        if let Some(m) = bound {
            if banish_bound {
                // Not a card effect: no chain, no "destroyed".
                let (owner, by) = (self.owner_of(m), self.effect_player.unwrap_or(m.player));
                if let Some((moved, _)) = self.take(m, ev) {
                    self.put_in_banished(owner, moved, m, by, ev);
                }
            } else {
                self.destroy(m, false, ev);
            }
        }
        // A Token destroyed by battle: it goes nowhere, so its effect is
        // done at once, for the player who summoned it (Poisonous Snake
        // Token).
        if battle
            && let Some(effect) = self.card(card).filter(|c| c.is_token()).and_then(|c| c.effects.iter().position(|e| e.trigger == Trigger::DestroyedByBattle))
        {
            self.spawned.push(Todo::RunLater(Later { player: owner, turn: self.turn, whose: self.turn_player, card, owner, effect, same_turn: true, draw: false, at: None }));
        }
        // A Token destroyed by anything (Ojama Token): the same, for the
        // player who controlled it.
        if let Some(effect) = self.card(card).filter(|c| c.is_token()).and_then(|c| c.effects.iter().position(|e| e.trigger == Trigger::Destroyed)) {
            self.spawned.push(Todo::RunLater(Later { player: r.player, turn: self.turn, whose: self.turn_player, card, owner, effect, same_turn: true, draw: false, at: None }));
        }
        // Destroyed by battle, in the GY (The Unhappy Maiden).
        if battle && self.players[owner].graveyard.last() == Some(&card) {
            let at = CardRef::grave(owner, self.players[owner].graveyard.len() - 1);
            let is = self.tracked(at);
            self.lasting.died_in_battle.extend(is.map(|t| (t, attack_position)));
            if face_up && !self.attack_flipped.is_some_and(|f| Some(f) == me) {
                self.lasting.died_face_up.extend(is);
            }
            if was_flipped {
                self.lasting.died_flipped.extend(is);
            }
            let killer = self.battle_killer;
            self.spawn_trigger(at, card, Trigger::DestroyedByBattle, killer);
        }
        let in_grave = self.players[owner].graveyard.cards().last().copied().filter(|c| c.uid == moved.uid);
        // Statue of the Wicked: destroyed face-down on the field.
        if face_down_card && in_grave.is_some() {
            let at = CardRef::grave(owner, self.players[owner].graveyard.len() - 1);
            self.spawn_trigger(at, card, Trigger::DestroyedWhileSet, None);
        }
        // Vampire Lord: while its owner had it, by the opponent's effect.
        if let Some(c) = in_grave
            && !battle
            && r.player == owner
            && destroyed_by == Some(opponent(owner))
            && self.card(card).is_some_and(|c| c.is_monster())
        {
            let in_standby = (self.phase == Phase::Standby && self.turn_player == owner).then_some(self.turn);
            self.avenged.push(Avenged { is: c.tracked(), owner, in_standby, face_up: face_up && r.loc == Location::Monster });
        }
        // Sacred Phoenix of Nephthys: destroyed by a card effect, from
        // anywhere (its owner's Standby Phase after this).
        if let Some(c) = in_grave
            && !battle
            && self.card(card).is_some_and(|c| c.is_monster())
        {
            let in_standby = (self.phase == Phase::Standby && self.turn_player == owner).then_some(self.turn);
            self.effect_destroyed.push(Avenged { is: c.tracked(), owner, in_standby, face_up });
        }
        // Destroyed from anywhere (Granadora), and a monster on the field
        // (Desrook Archfiend, Pandemonium, Cloning).
        if let Some(c) = in_grave {
            let at = CardRef::grave(owner, self.players[owner].graveyard.len() - 1);
            self.spawn_trigger(at, card, Trigger::DestroyedToGrave, None);
            if !battle && r.loc == Location::Monster {
                self.spawn_trigger(at, card, Trigger::DestroyedToGraveByEffect, None);
            }
            if r.loc == Location::Monster {
                self.note_monster_destroyed(at, r.player, battle);
                if let Some(was) = me {
                    self.destroy_tied(was, ev);
                }
            }
            debug_assert_eq!(self.tracked(at).map(|t| t.uid), Some(c.uid));
            self.sigils_trigger_at(heard_grave, Some(at));
        }
        let now = self.gone_to(moved.uid);
        self.sigils_trigger_at(heard, now);
        self.sigils_trigger_at(lost, now);
        // Destroyed by anything on the field (Chimera the Flying Mythical
        // Beast): its effect starts in the GY, or where it was banished.
        if is_field(r.loc) {
            let at = if self.players[owner].graveyard.last() == Some(&card) {
                Some(CardRef::grave(owner, self.players[owner].graveyard.len() - 1))
            } else if self.players[owner].banished.last() == Some(&card) {
                Some(CardRef::new(owner, Location::Banished, self.players[owner].banished.len() - 1))
            } else {
                None
            };
            if let Some(at) = at {
                self.spawn_trigger(at, card, Trigger::Destroyed, None);
            }
        }
        true
    }

    /// `p` pays `n` LP as a cost: remembered by turn, each payment on its
    /// own (Life Absorbing Machine). `card`: the card they pay it for.
    pub(super) fn pay_lp_cost(&mut self, p: PlayerId, n: i32, card: Option<CardRef>, ev: &mut Vec<Event>) {
        if n > 0 && self.cost_turned_around(p, n, ev) {
            return;
        }
        self.change_lp(p, -n, LpCause::Other, ev);
        self.lp_paid[p].push((self.turn, n));
        if n > 0 {
            self.sigils_hear(crate::script::op::event::LP_PAID, p, 0, card, News::amount(n));
            self.lp_lost(p, n);
        }
    }

    /// Tribute the cards at `from` (from the hand or field) to their
    /// owners' GYs: the ones Tributed. Each Tributed monster's Types are
    /// remembered for the turn (Super Rejuvenation).
    pub(super) fn tribute_cards(&mut self, from: &[CardRef], ev: &mut Vec<Event>) -> Vec<CardRef> {
        let races: Vec<(CardRef, Vec<String>)> = from.iter().map(|&r| (r, self.races_of(r))).collect();
        let mut done = Vec::new();
        let mut heard: Vec<(CardRef, Vec<Todo>)> = from.iter().filter(|r| r.loc == Location::Monster).map(|&r| (r, self.lost_to(r))).collect();
        for (r, moved, proper, owner) in self.take_all(from, ev) {
            let card = moved.id;
            self.put_in_grave(owner, moved, proper);
            ev.push(Event::Tribute { player: r.player, card });
            if let Some(i) = heard.iter().position(|h| h.0 == r) {
                let at = self.gone_to(moved.uid);
                let found = heard.swap_remove(i).1;
                self.sigils_trigger_at(found, at);
            }
            if self.card(card).is_some_and(|c| c.is_monster()) {
                let rs = races.iter().find(|(x, _)| *x == r).map(|(_, rs)| rs.clone()).unwrap_or_default();
                self.discarded_tributed.push((self.turn, r.player, rs));
            }
            done.push(r);
        }
        done
    }

    /// Send the card at `r` to the GY, not destroyed (a resolved Normal
    /// Spell, an equip whose monster left, the top of a Deck).
    pub(super) fn send_to_grave(&mut self, r: CardRef, ev: &mut Vec<Event>) {
        // Its owner's GY (Graverobber's card goes back to the opponent's).
        let owner = self.owner_of(r);
        if let Some((moved, _)) = self.take(r, ev) {
            self.put_in_grave(owner, moved, false);
            ev.push(Event::SentToGrave { player: owner, card: moved.id });
        }
    }

    /// Tell that the effect of the card at `at` applies now, with no chain.
    pub(super) fn applies(&self, at: CardRef, ev: &mut Vec<Event>) {
        if let Some(card) = self.card_at(at).filter(|_| at.loc != Location::Sigil) {
            ev.push(Event::Applies { player: at.player, card, at });
        }
    }

    /// Where `p`'s `card` can be seen: at `at` if it is still there, else on
    /// their field, else in a GY.
    pub(super) fn seen_at(&self, at: Option<CardRef>, card: CardId, p: PlayerId) -> Option<CardRef> {
        let field = (0..MONSTER_ZONES).map(|z| CardRef::monster(p, z)).chain((0..SPELL_TRAP_ZONES).map(|z| CardRef::spell_trap(p, z))).chain([CardRef::field_zone(p)]);
        let up = |r: &CardRef| self.field_card(*r).is_some_and(|f| f.card == card && f.position.is_face_up());
        let grave = |q: PlayerId| self.players[q].graveyard.iter().rposition(|&c| c == card).map(|i| CardRef::grave(q, i));
        at.filter(|&r| self.holds(r, card))
            .or_else(|| field.into_iter().find(up))
            .or_else(|| grave(p))
            .or_else(|| grave(opponent(p)))
    }

    /// `p` takes `n` effect damage from the card at `at`, `by`'s
    /// effect, with no chain.
    pub(super) fn applied_damage(&mut self, at: Option<CardRef>, by: PlayerId, p: PlayerId, n: i32, ev: &mut Vec<Event>) {
        self.lasting.applying = at;
        let before = self.effect_player.replace(by);
        self.take_damage(p, n, false, ev);
        self.effect_player = before;
        self.lasting.applying = None;
    }

    /// The card at `by` destroys the one at `r`, with no chain.
    pub(super) fn applied_destroy(&mut self, by: Option<CardRef>, r: CardRef, ev: &mut Vec<Event>) {
        let told = ev.len();
        if let Some(by) = by {
            self.applies(by, ev);
        }
        let does = ev.len();
        self.destroy(r, false, ev);
        if ev.len() == does {
            ev.truncate(told);
        }
    }

    /// Change `p`'s LP by `delta`; at 0 they lose.
    pub(super) fn change_lp(&mut self, p: PlayerId, delta: i32, cause: LpCause, ev: &mut Vec<Event>) {
        let applying = self.lasting.applying.take();
        if delta == 0 || self.is_over() {
            return;
        }
        let lp = (self.players[p].lp + delta).max(0);
        self.players[p].lp = lp;
        if let Some(at) = applying {
            self.applies(at, ev);
        }
        ev.push(Event::LpChanged { player: p, delta, lp, battle: cause == LpCause::Battle, burn: cause == LpCause::Burn });
        if lp == 0 && !self.saved_at_zero(p, ev) {
            self.finish(DuelResult::Win { winner: opponent(p), reason: WinReason::LifePoints }, ev);
        }
        // Fire Princess: each gain (at once, no chain) deals the opponent
        // damage, for each of them face-up.
        if delta > 0 {
            self.sigils_hear(crate::script::op::event::LP_GAINED, p, 0, self.lasting.sigils.lp_from, News::amount(delta));
            // LP gained from such damage (Reversed Remedy) start none, or two
            // of them would go on forever.
            if std::mem::replace(&mut self.lasting.burning, true) {
                return;
            }
            let burns: Vec<(CardRef, i32)> = self
                .continuous()
                .into_iter()
                .filter_map(|(q, at, c)| match c {
                    Continuous::GainDamage { n } if q == p => Some((at, n)),
                    _ => None,
                })
                .collect();
            for (at, n) in burns {
                let card = self.card_at(at);
                let was = std::mem::replace(&mut self.lasting.effect_card, card);
                self.applied_damage(Some(at), p, opponent(p), n, ev);
                self.lasting.effect_card = was;
            }
            self.lasting.burning = false;
        }
    }

    /// The duel ends.
    pub(super) fn finish(&mut self, result: DuelResult, ev: &mut Vec<Event>) {
        if self.result.is_some() {
            return;
        }
        self.result = Some(result);
        if let DuelResult::Win { winner, .. } = result {
            self.note_winning_field(winner);
        }
        ev.push(Event::DuelEnd { result });
    }

    /// Shuffle `player`'s Deck.
    pub fn shuffle_deck(&mut self, player: PlayerId) {
        self.players[player].deck.shuffle(&mut self.rng);
    }

    /// Take control of the monster at `r` for `p` (Change of Heart), into
    /// their free Monster Zone: its new place. `until`: the turn in whose
    /// End Phase it goes back (`None`: it is going back now).
    pub(super) fn move_control(&mut self, r: CardRef, p: PlayerId, until: Option<u32>, ev: &mut Vec<Event>) -> Option<CardRef> {
        // Spatial Collapse: no room to take it (going back, there is).
        if r.loc != Location::Monster || r.player == p || until.is_some() && self.field_room(p) == 0 {
            return None;
        }
        // Blindly Loyal Goblin, Mataza the Zapper.
        if self.control_locked(r) {
            return None;
        }
        let zone = self.players[p].free_monster_zone()?;
        let mut m = self.players[r.player].monsters[r.idx].take()?;
        let owner = m.owner.unwrap_or(r.player);
        m.owner = (owner != p).then_some(owner);
        m.control_until = until.filter(|_| owner != p);
        let card = m.card;
        self.players[p].monsters[zone] = Some(m);
        // Its equips and links stay on it: they point at the card, not
        // the zone (rule `targets-are-cards`).
        let to = CardRef::monster(p, zone);
        ev.push(Event::ControlChanged { player: p, card, zone });
        // Ameba, Griggle: to its owner's opponent, face-up; its owner uses
        // the effect, once while it is face-up.
        let up = self.field_card(to).is_some_and(|m| m.position.is_face_up());
        if owner != p && up {
            self.spawn_trigger_for(owner, to, card, Trigger::ControlChanged, None);
        }
        Some(to)
    }

    /// Monsters `a` and `b` of different players change places: each goes
    /// to the other's zone, under that player's control (Invader of the
    /// Throne). Equips and links stay on them.
    pub(super) fn switch_control(&mut self, a: CardRef, b: CardRef, ev: &mut Vec<Event>) {
        if a.loc != Location::Monster || b.loc != Location::Monster || a.player == b.player || self.control_locked(a) || self.control_locked(b) {
            return;
        }
        let (Some(mut ma), Some(mut mb)) = (self.players[a.player].monsters[a.idx].take(), self.players[b.player].monsters[b.idx].take()) else {
            // Put back whichever was there.
            return;
        };
        let mut owners = [0; 2];
        for (k, (m, from, to)) in [(&mut ma, a.player, b.player), (&mut mb, b.player, a.player)].into_iter().enumerate() {
            let owner = m.owner.unwrap_or(from);
            m.owner = (owner != to).then_some(owner);
            m.control_until = None;
            owners[k] = owner;
        }
        let (ca, cb) = (ma.card, mb.card);
        let (up_a, up_b) = (ma.position.is_face_up(), mb.position.is_face_up());
        self.players[b.player].monsters[b.idx] = Some(ma);
        self.players[a.player].monsters[a.idx] = Some(mb);
        ev.push(Event::ControlChanged { player: b.player, card: ca, zone: b.idx });
        ev.push(Event::ControlChanged { player: a.player, card: cb, zone: a.idx });
        if owners[0] != b.player && up_a {
            self.spawn_trigger_for(owners[0], b, ca, Trigger::ControlChanged, None);
        }
        if owners[1] != a.player && up_b {
            self.spawn_trigger_for(owners[1], a, cb, Trigger::ControlChanged, None);
        }
    }

    /// `p` Sets the Spell/Trap in their hand at `hand_idx` (a Field Spell
    /// in the Field Zone, replacing one there): whether it was Set.
    pub(super) fn set_spell_trap(&mut self, p: PlayerId, hand_idx: usize, ev: &mut Vec<Event>) -> bool {
        let Some(&card) = self.players[p].hand.get(hand_idx) else { return false };
        let field = self.card(card).is_some_and(|c| c.subtypes.contains(&Subtype::Field));
        let zone = if field { Some(0) } else { self.players[p].free_spell_trap_zone() };
        let Some(zone) = zone else { return false };
        let moved = self.players[p].hand.remove(hand_idx);
        let mut set = FieldCard::placed(moved, Position::FaceDownDefense, self.turn);
        set.owner = self.hand_owner(p, moved.uid);
        if field {
            if self.players[p].field_zone.is_some() {
                self.send_to_grave(CardRef::field_zone(p), ev);
            }
            self.players[p].field_zone = Some(set);
        } else {
            self.players[p].spell_traps[zone] = Some(set);
        }
        ev.push(Event::SetSpellTrap { player: p, zone, card, field });
        true
    }

    /// A card lets go of the monster at `m` it was tied to (`tie`);
    /// `leaving`: because the card leaves the field. Call of the Haunted's
    /// monster goes with it then; Snatch Steal's goes back to its owner
    /// either way.
    fn let_go(&mut self, m: CardRef, tie: crate::state::Tie, leaving: bool, ev: &mut Vec<Event>) {
        if leaving && tie.bound_leaves {
            self.destroy(m, false, ev);
        }
        if tie.control && self.field_card(m).is_some() {
            self.return_control(m, ev);
        }
    }

    /// The card at `at` stays where it is, tied to nothing.
    pub(super) fn untie(&mut self, at: CardRef, ev: &mut Vec<Event>) {
        let Some(f) = self.field_card_mut(at) else { return };
        let Some(t) = f.equipped_to.take() else { return };
        let tie = std::mem::take(&mut f.tie);
        if let Some(m) = self.find(t) {
            self.let_go(m, tie, false, ev);
        }
    }

    /// The monster at `r` was turned face-down: a new card to whatever
    /// was tied to it, and it to whatever it was tied to. Its Equip Cards
    /// let go of it, then are destroyed (Snatch Steal gives it back;
    /// Premature Burial doesn't take it); cards linked to it stay, linked
    /// to nothing (Call of the Haunted leaving later doesn't take it).
    pub(super) fn turned_face_down(&mut self, r: CardRef, ev: &mut Vec<Event>) {
        let me = self.tracked(r);
        let equips: Vec<CardRef> = self.equips_of(r).into_iter().map(|(_, at)| at).collect();
        // Its own tie first: Snatch Steal letting go moves it.
        for at in [r].into_iter().chain(self.links_of(r)).chain(equips.iter().copied()) {
            self.untie(at, ev);
        }
        for at in equips {
            self.destroy(at, false, ev);
        }
        // Now a new card (rule `targets-are-cards`), where it is now
        // (Snatch Steal letting go moved it).
        if let Some(was) = me
            && let Some(now) = self.find(was)
            && let Some(f) = self.field_card_mut(now)
        {
            f.renew();
            self.lasting.level_set.retain(|s| s.0 != was.uid);
            let Some(f) = self.field_card(now) else { return };
            // Attacked, it still is: the same monster, face-down now (Book
            // of Moon; no replay).
            let is = f.tracked();
            for t in self.attack_field.iter_mut().filter(|t| **t == was) {
                *t = is;
            }
            for t in self.todo.iter_mut().chain(self.spawned.iter_mut()) {
                if let Todo::DamageStart { defender, .. } = t
                    && *defender == Some(was)
                {
                    *defender = Some(is);
                }
            }
        }
    }

    /// The monster at `r` goes back to its owner (Change of Heart's End
    /// Phase, Snatch Steal leaving); with no zone for it, it is destroyed.
    pub(super) fn return_control(&mut self, r: CardRef, ev: &mut Vec<Event>) {
        let owner = self.owner_of(r);
        // Mataza the Zapper stays where it is.
        if self.control_locked(r) {
            return;
        }
        if owner != r.player && self.move_control(r, owner, None, ev).is_none() && self.card_at(r).is_some() {
            // It can't stay: nothing goes instead (Dented Shield).
            let passed = self.tracked(r);
            self.lasting.shield.passing(passed);
            self.destroy(r, false, ev);
            self.lasting.shield.passed_by(passed);
        }
    }

    /// Place `card` in `p`'s free Monster Zone, face-up in `position`: a
    /// summon. The zone, or `None` when there is none.
    pub(super) fn place_monster(&mut self, p: PlayerId, moved: Card, position: Position) -> Option<usize> {
        self.place_monster_in(p, moved, position, None)
    }

    /// As [`Self::place_monster`], in zone `want` if it is free.
    pub(super) fn place_monster_in(&mut self, p: PlayerId, moved: Card, position: Position, want: Option<usize>) -> Option<usize> {
        let pl = &self.players[p];
        let zone = want.filter(|&z| pl.monster_zone_free(z)).or_else(|| pl.free_monster_zone())?;
        let mut m = FieldCard::placed(moved, position, self.turn);
        m.summoned_turn = Some(self.turn);
        // A new card on the field: no mark from before.
        self.marked_left.retain(|&c| c != moved.uid);
        self.players[p].monsters[zone] = Some(m);
        Some(zone)
    }

    /// `p`'s Standby Phase: banished cards whose time has come are back
    /// (Dimensionhole to its zone, Lightforce Sword's to the hand).
    pub(super) fn timed_returns(&mut self, p: PlayerId, ev: &mut Vec<Event>) {
        // From a GY (Revival Jam), if it is still the same card there.
        let due: Vec<TimedSummon> = self.timed_summons.iter().filter(|t| t.standby_of == p).copied().collect();
        self.timed_summons.retain(|t| t.standby_of != p);
        // Those due together come back together: one summon.
        let spawned_from = self.spawned.len();
        for t in due {
            if let Some(i) = self.players[t.owner].graveyard.find(t.is).filter(|_| !self.grave_locked(t.owner)) {
                self.vm_special_summon(t.owner, CardRef::grave(t.owner, i), t.position, false, t.card, false, ev);
            }
        }
        self.group_summons(spawned_from);
        let mut due = Vec::new();
        self.returns.retain_mut(|t| {
            if t.standby_of != p || t.left == END_PHASE_RETURN {
                return true;
            }
            t.left = t.left.saturating_sub(1);
            if t.left > 0 {
                return true;
            }
            due.push(*t);
            false
        });
        self.give_back(due, ev);
    }

    /// The End Phase: the cards banished until it come back (Strike Ninja).
    pub(super) fn end_phase_banish_returns(&mut self, ev: &mut Vec<Event>) {
        let (due, rest): (Vec<_>, Vec<_>) = std::mem::take(&mut self.returns).into_iter().partition(|t| t.left == END_PHASE_RETURN);
        self.returns = rest;
        self.give_back(due, ev);
    }

    /// The banished cards of `due` come back: their time is up.
    pub(super) fn give_back(&mut self, due: Vec<TimedReturn>, ev: &mut Vec<Event>) {
        for t in due {
            if let Some((q, z, _)) = t.zone {
                self.players[q].locked &= !(1 << z);
            }
            // Still banished (another card's effect may have moved it).
            let Some(i) = self.players[t.owner].banished.find(t.is) else { continue };
            match t.zone {
                Some((q, z, position)) if self.players[q].monsters[z].is_none() => {
                    let moved = self.players[t.owner].banished.remove(i);
                    let mut m = FieldCard::placed(moved, position, self.turn);
                    if q != t.owner {
                        m.owner = Some(t.owner);
                    }
                    self.marked_left.retain(|&c| c != m.uid);
                    self.players[q].monsters[z] = Some(m);
                    ev.push(Event::SpecialSummon { player: q, card: t.card, zone: z });
                }
                Some(_) => {}
                // Ashen Droll, amplified: it stays banished.
                None if self.only_normal_draws(t.owner) => {}
                None => {
                    let moved = self.players[t.owner].banished.remove(i);
                    if self.put_in_hand(t.owner, moved, ev) {
                        ev.push(Event::ReturnedToHand { player: t.owner, card: t.card });
                    }
                }
            }
        }
    }
}
