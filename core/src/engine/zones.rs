//! Moving cards between zones, destroying them, and changing LP.

use super::*;

impl Duel {
    /// Take the card at `r` from wherever it is (a monster's equips go to
    /// the GY): its id, whether it was a properly summoned Fusion, and its
    /// owner.
    pub(super) fn take(&mut self, r: CardRef, ev: &mut Vec<Event>) -> Option<(CardId, bool, PlayerId)> {
        self.ast_on_take(r, ev);
        let p = r.player;
        match r.loc {
            Location::Monster => {
                let equips = self.equips_of(r);
                let m = self.players[p].monsters.get_mut(r.idx)?.take()?;
                self.ioc_left_field(p, &m);
                // Ojamagic's Tokens: their controller takes damage.
                if let Some(n) = m.leave_damage {
                    self.effect_damage(p, n, false, true, ev);
                }
                // Spear Cretin: it was flipped face-up before it left.
                if m.flipped {
                    self.flipped_out.push(m.card);
                }
                let (destroyed, battle) = (self.destroying || self.by_battle, self.by_battle);
                self.rds_equips_lost(p, &equips, destroyed, battle);
                for &(_, eq) in &equips {
                    self.send_spell_trap_to_grave(eq.player, eq.idx, ev);
                }
                self.sigf_equips_lost(p, &equips);
                self.keep_materials(p, &m);
                self.sod_left_field(p, &m);
                self.rds_left_field(p, &m);
                self.rds_monster_left(p, &m);
                Some((m.card, m.proper, m.owner.unwrap_or(p)))
            }
            Location::SpellTrap => {
                self.fet_spell_trap_leaving(r);
                // Call of the Haunted / Premature Burial: the monster goes too.
                let bound = self.field_card(r).filter(|f| f.position.is_face_up()).and_then(|f| {
                    let binds = self.card(f.card)?.effects.iter().any(|e| e.statics.contains(&Static::BindsMonster));
                    f.equipped_to.filter(|_| binds)
                });
                let bound = bound.filter(|_| !self.negated_at(r));
                self.equip_leaving(r);
                // Big Bang Shot: the monster is banished.
                let banished = self
                    .field_card(r)
                    .filter(|f| f.position.is_face_up() && !self.negated_at(r))
                    .filter(|f| {
                        // Re-Fusion: only when it is destroyed.
                        let destroying = self.destroying;
                        self.card(f.card).is_some_and(|c| {
                            c.effects.iter().any(|e| {
                                e.statics.contains(&Static::BanishesEquipped)
                                    || (destroying && e.statics.contains(&Static::BanishesEquippedIfDestroyed))
                            })
                        })
                    })
                    .and_then(|f| f.equipped_to)
                    .filter(|&m| self.card_at(m).is_some());
                let taken = self.players[p].spell_traps.get_mut(r.idx)?.take();
                // Pyramid of Light: its `left_field` effect.
                if let Some(s) = &taken {
                    self.rds_left_field(p, s);
                }
                let out = taken.map(|s| (s.card, false, s.owner.unwrap_or(p)));
                if let Some(m) = banished
                    && let Some((card, _, owner)) = self.take(m, ev)
                    && !self.card(card).is_some_and(|c| c.is_token())
                {
                    self.players[owner].banished.push(card);
                    ev.push(Event::Banished { player: m.player, card, by: p });
                }
                if let Some(m) = bound
                    && self.card_at(m).is_some()
                {
                    self.destroy(m, ev);
                }
                out
            }
            Location::FieldZone => self.players[p].field_zone.take().map(|s| (s.card, false, p)),
            // Sigils never leave.
            Location::Sigil => None,
            _ => {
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
                let mark = (r.loc == Location::Grave)
                    .then(|| mark_index(&pl.graveyard, &pl.grave_marks, r.idx, pl.graveyard[r.idx]))
                    .flatten();
                let pile = match r.loc {
                    Location::Hand => &mut pl.hand,
                    Location::Grave => &mut pl.graveyard,
                    Location::Deck => &mut pl.deck,
                    Location::Banished => &mut pl.banished,
                    _ => &mut pl.extra,
                };
                let card = pile.remove(r.idx);
                if r.loc == Location::Hand {
                    self.level_down_left_hand(p, card);
                }
                let pl = &mut self.players[p];
                // The opponent's card (a planted Parasite Paracide).
                let mut owner = p;
                if matches!(r.loc, Location::Hand | Location::Deck)
                    && let Some(i) = pl.foreign.iter().position(|&c| c == card)
                {
                    pl.foreign.remove(i);
                    owner = opponent(p);
                }
                let mut proper = false;
                if r.loc == Location::Grave {
                    if let Some(i) = pl.grave_proper.iter().position(|&c| c == card) {
                        pl.grave_proper.remove(i);
                        proper = true;
                    }
                    if let Some(i) = mark {
                        pl.grave_marks.remove(i);
                    }
                }
                Some((card, proper, owner))
            }
        }
    }

    /// `take` several cards (piles from the back, so indices stay valid).
    pub(super) fn take_all(&mut self, refs: &[CardRef], ev: &mut Vec<Event>) -> Vec<(CardRef, CardId, bool, PlayerId)> {
        let mut order = refs.to_vec();
        order.sort_by_key(|r| (is_field(r.loc), std::cmp::Reverse(r.idx)));
        let mut out = Vec::new();
        for r in order {
            if let Some((card, proper, owner)) = self.take(r, ev) {
                out.push((r, card, proper, owner));
            }
        }
        out
    }

    /// Put `card` in its owner's GY (it came from `from`); its "sent to the
    /// GY" effects wait to start.
    pub(super) fn put_in_grave(&mut self, owner: PlayerId, card: CardId, proper: bool, from: CardRef, ev: &mut Vec<Event>) {
        // Tokens vanish (their "destroyed by battle" effects still start:
        // Poisonous Snake Token).
        if self.card(card).is_some_and(|c| c.is_token()) {
            if self.by_battle && from.loc == Location::Monster {
                self.spawn_trigger(from, card, Trigger::DestroyedByBattle, self.battle_foe);
            }
            return;
        }
        if self.ast_to_deck_instead(owner, card, from, ev) {
            return;
        }
        let was_flipped = match self.flipped_out.iter().position(|&c| c == card) {
            Some(i) => {
                self.flipped_out.remove(i);
                true
            }
            None => false,
        };
        // Super Rejuvenation counts what its user Tributed or discarded.
        if self.tributing || (self.discarding && from.loc == Location::Hand) {
            let turn = self.turn;
            self.players[from.player].given_up.push((card, turn));
        }
        // Dark Magician of Chaos: banished instead.
        if self.ioc_banish_instead(owner, card, ev) {
            return;
        }
        // Banisher of the Light: banished instead (no GY effects); The Third
        // Gate: every third card.
        if self.banishing.unwrap_or_else(|| self.banisher_active()) || self.sigr_counted_banish() {
            self.players[owner].banished.push(card);
            ev.push(Event::Banished { player: owner, card, by: self.acting.unwrap_or(owner) });
            self.ioc_banished(owner, card);
            return;
        }
        if from.loc == Location::Monster && from.player == owner {
            self.to_grave_turn[owner] = Some(self.turn);
        }
        let battle = self.by_battle && from.loc == Location::Monster;
        let mark = GraveMark {
            card,
            turn: self.turn,
            battle,
            destroyed: self.destroying || battle,
            by_opponent: battle || self.acting == Some(opponent(owner)),
            from_monster_zone: from.loc == Location::Monster,
            fusion_material: self.fusion_mats,
            // Malice Doll of Demise.
            by_continuous_spell: from.loc == Location::Monster
                && !battle
                && self.sod.acting_card.and_then(|id| self.card(id)).is_some_and(|c| {
                    c.kind == CardKind::Spell && c.subtypes.contains(&Subtype::Continuous)
                }),
        };
        let pl = &mut self.players[owner];
        pl.graveyard.push(card);
        pl.grave_marks.push(mark);
        let idx = pl.graveyard.len() - 1;
        if proper && self.card(card).is_some_and(|c| c.needs_proper()) {
            self.players[owner].grave_proper.push(card);
        }
        let at = CardRef::grave(owner, idx);
        self.spawn_trigger(at, card, Trigger::SentToGrave, None);
        if is_field(from.loc) {
            self.spawn_trigger(at, card, Trigger::LeftFieldToGrave, None);
        }
        self.happen(EventKind::SentToGrave, owner, None);
        if from.loc == Location::Monster {
            self.happen(EventKind::MonsterToGrave, owner, None);
            self.happen(EventKind::FieldToGrave, owner, Some(at));
        }
        if self.card(card).is_some_and(|c| c.is_monster()) {
            self.happen(EventKind::MonsterSentToGrave, owner, None);
            self.happen(EventKind::MonsterCardToGrave, owner, Some(at));
        }
        if self.by_battle && from.loc == Location::Monster {
            self.spawn_trigger(at, card, Trigger::DestroyedByBattle, self.battle_foe);
            self.happen(EventKind::DestroyedByBattle, owner, Some(at));
        }
        if self.destroying && !battle && self.card(card).is_some_and(|c| c.is_monster()) {
            self.happen(EventKind::DestroyedByEffect, owner, Some(at));
        }
        // Who caused it (an effect of the opponent's card).
        let by_opponent = self.acting == Some(opponent(owner));
        if by_opponent && !battle && self.card(card).is_some_and(|c| c.is_monster()) {
            self.happen(EventKind::MonsterToGraveByOpponent, owner, Some(at));
        }
        if by_opponent && self.discarding && from.loc == Location::Hand {
            self.spawn_trigger(at, card, Trigger::DiscardedByOpponent, None);
        }
        if by_opponent && !self.discarding && from.loc == Location::Deck {
            self.spawn_trigger(at, card, Trigger::MilledByOpponent, None);
        }
        if was_flipped {
            self.spawn_trigger(at, card, Trigger::FlippedToGrave, None);
        }
        self.ast_on_grave(owner, card, from, at);
    }

    /// Whether a face-up Banisher of the Light sends cards away instead of
    /// to the GY.
    pub(super) fn banisher_active(&self) -> bool {
        self.statics().iter().any(|(_, _, s)| *s == Static::BanishInsteadOfGrave)
    }

    /// To the hand, or a Fusion Monster to the Extra Deck.
    pub(super) fn put_in_hand(&mut self, p: PlayerId, card: CardId, added: bool, ev: &mut Vec<Event>) {
        if self.card(card).is_some_and(|c| c.is_token()) {
            return;
        }
        if self.ioc_banish_instead(p, card, ev) {
            return;
        }
        if self.card(card).is_some_and(|c| c.is_extra_deck()) {
            self.players[p].extra.push(card);
            ev.push(Event::ReturnedToExtra { player: p, card });
            return;
        }
        self.players[p].hand.push(card);
        ev.push(if added { Event::AddedToHand { player: p, card } } else { Event::ReturnedToHand { player: p, card } });
        self.check_hand_wins(p, ev);
    }

    /// Apply destroy replacements waiting on chain link `link` to `picked`:
    /// the covered cards stay and the replacing card is destroyed instead.
    pub(super) fn replace_destroy(&mut self, link: Option<usize>, picked: &mut Vec<CardRef>, ev: &mut Vec<Event>) {
        let Some(link) = link else { return };
        let mut i = 0;
        while i < self.replacements.len() {
            let rep = &self.replacements[i];
            if rep.link != link || self.card_at(rep.by) != Some(rep.card) {
                i += 1;
                continue;
            }
            let covered =
                |d: &Self, r: &CardRef| rep.protects.iter().any(|&(p, card)| p == *r && d.card_at(*r) == Some(card));
            if !picked.iter().any(|r| covered(self, r)) {
                i += 1;
                continue;
            }
            let rep = self.replacements.remove(i);
            picked.retain(|r| !rep.protects.iter().any(|&(p, card)| p == *r && self.card_at(*r) == Some(card)));
            self.destroy(rep.by, ev);
        }
    }

    pub(super) fn destroy(&mut self, r: CardRef, ev: &mut Vec<Event>) {
        let before = std::mem::replace(&mut self.destroying, true);
        self.destroy_inner(r, ev);
        self.destroying = before;
    }

    pub(super) fn destroy_inner(&mut self, r: CardRef, ev: &mut Vec<Event>) {
        // Toon World: the Toons go with it.
        let face_up = self.field_card(r).filter(|f| f.position.is_face_up()).map(|f| f.card);
        if let Some(card) = face_up.filter(|_| r.loc != Location::Monster) {
            self.destroy_inner_at(r, ev);
            let doomed: Vec<CardRef> = (0..MONSTER_ZONES)
                .map(|z| CardRef::monster(r.player, z))
                .filter(|&m| {
                    self.own_statics(m).iter().any(|s| matches!(s, Static::DiesWith { ids } if ids.contains(&card)))
                })
                .collect();
            for m in doomed {
                self.destroy_monster(m.player, m.idx, ev);
            }
            return;
        }
        self.destroy_inner_at(r, ev);
    }

    pub(super) fn destroy_inner_at(&mut self, r: CardRef, ev: &mut Vec<Event>) {
        match r.loc {
            Location::Monster => self.destroy_monster(r.player, r.idx, ev),
            Location::SpellTrap => self.destroy_spell_trap(r.player, r.idx, ev),
            Location::Hand => self.fet_destroy_in_hand(r, ev),
            Location::FieldZone => {
                if let Some(f) = self.players[r.player].field_zone.take() {
                    self.put_in_grave(r.player, f.card, false, r, ev);
                    ev.push(Event::Destroyed { player: r.player, card: f.card, battle: false });
                }
            }
            _ => {}
        }
    }

    pub(super) fn destroy_monster(&mut self, player: PlayerId, zone: usize, ev: &mut Vec<Event>) {
        let r = CardRef::monster(player, zone);
        // Ojama Token: its controller takes damage.
        if let Some(n) = self.destroy_damage(r).filter(|_| self.field_card(r).is_some_and(|m| m.leave_damage.is_none())) {
            self.change_lp(player, -n, ev);
        }
        // Anime Rule #2: the opponent's monster destroyed by its holder's
        // card effect deals half its ATK (as it was on the field).
        let burn = (!self.by_battle && self.field_card(r).is_some())
            .then(|| self.effect_player)
            .flatten()
            .filter(|&by| by != player && self.statics().iter().any(|(o, _, s)| *o == by && *s == Static::EffectKillBurn))
            .map(|_| self.atk(r).max(0) / 2);
        // Eternal Garden: as it was on the field.
        self.sigf_destroying_face_up(r);
        let before = std::mem::replace(&mut self.destroying, true);
        // Sand Moth: destroyed while face-down.
        let set = self.field_card(r).is_some_and(|f| f.position == Position::FaceDownDefense);
        let trap_monster = self.trap_monster_at(r);
        if let Some((card, proper, owner)) = self.take(r, ev) {
            let grave_len = self.players[owner].graveyard.len();
            if let Some(n) = burn {
                self.effect_damage(player, n, true, true, ev);
            }
            ev.push(Event::Destroyed { player, card, battle: self.by_battle });
            // Tokens vanish (Rogue sigil Token Martyrs).
            if self.card(card).is_some_and(|c| c.is_token()) {
                self.happen(EventKind::TokenDestroyed, player, None);
            }
            if self.banish_destroyed {
                self.players[owner].banished.push(card);
                ev.push(Event::Banished { player, card, by: self.effect_player.unwrap_or(player) });
                self.ioc_banished(owner, card);
            } else if self.rds_destroyed_to_deck(owner, card, ev) {
                // On top of the Deck (Mystic Swordsman LV6).
            } else if trap_monster && self.tlm_set_instead(player, owner, card, ev) {
                // Set in the Spell & Trap Zone (Tiki Soul).
            } else {
                self.put_in_grave(owner, card, proper, r, ev);
                if set && self.players[owner].graveyard.len() == grave_len + 1 {
                    self.spawn_trigger(CardRef::grave(owner, grave_len), card, Trigger::DestroyedFaceDown, None);
                }
            }
        }
        self.destroying = before;
    }

    pub(super) fn destroy_spell_trap(&mut self, player: PlayerId, zone: usize, ev: &mut Vec<Event>) {
        // Destroying an equip card only removes it; the monster stays.
        let r = CardRef::spell_trap(player, zone);
        let set = self.field_card(r).is_some_and(|f| !f.position.is_face_up());
        // Timidity: Set cards can't be destroyed.
        if set && self.set_safe_until.is_some_and(|t| self.turn <= t) {
            return;
        }
        let before = std::mem::replace(&mut self.destroying, true);
        let kind = self.card_at(r).and_then(|id| self.card(id)).map(|c| c.kind);
        if let Some((card, _, owner)) = self.take(r, ev) {
            // Statue of the Wicked: destroyed while Set.
            let grave_len = self.players[owner].graveyard.len();
            ev.push(Event::Destroyed { player, card, battle: false });
            if self.banish_destroyed {
                self.players[owner].banished.push(card);
                ev.push(Event::Banished { player, card, by: self.effect_player.unwrap_or(player) });
                self.ioc_banished(owner, card);
            } else {
                self.put_in_grave(owner, card, false, r, ev);
                if set && self.players[owner].graveyard.len() == grave_len + 1 {
                    self.spawn_trigger(CardRef::grave(owner, grave_len), card, Trigger::DestroyedFaceDown, None);
                }
                // Gust, Driving Snow: destroyed by the opponent's card effect.
                if self.effect_player == Some(opponent(player)) && !self.by_battle {
                    match kind {
                        Some(CardKind::Spell) => self.happen(EventKind::SpellDestroyed, player, None),
                        Some(CardKind::Trap) => self.happen(EventKind::TrapDestroyed, player, None),
                        _ => {}
                    }
                }
            }
        }
        self.destroying = before;
    }

    pub(super) fn send_spell_trap_to_grave(&mut self, player: PlayerId, zone: usize, ev: &mut Vec<Event>) {
        let r = CardRef::spell_trap(player, zone);
        if let Some((card, _, owner)) = self.take(r, ev) {
            self.put_in_grave(owner, card, false, r, ev);
            ev.push(Event::SentToGrave { player, card });
        }
    }

    pub(super) fn change_lp(&mut self, player: PlayerId, delta: i32, ev: &mut Vec<Event>) {
        self.change_lp_by(player, delta, false, ev);
    }

    /// `change_lp`, saying whether it is battle damage.
    pub(super) fn change_lp_by(&mut self, player: PlayerId, delta: i32, battle: bool, ev: &mut Vec<Event>) {
        if delta == 0 {
            return;
        }
        // Rogue's Zombie's Bargain.
        if delta > 0 && self.statics().iter().any(|(o, _, s)| *o == player && *s == Static::NoLpGain) {
            return;
        }
        // Rogue's Undying Legion: halved.
        let delta = if delta > 0 && self.statics().iter().any(|(o, _, s)| *o == player && *s == Static::HalveLpGain) {
            delta / 2
        } else {
            delta
        };
        if delta == 0 {
            return;
        }
        // Effect damage dealt by the opponent's cards: Rogue's Burn
        // Proficiency changes it, and Damage Echo adds to it.
        let burn = delta < 0 && !battle && !self.paying && self.acting.or(self.effect_player) == Some(opponent(player));
        let delta = if burn { -self.sigb_effect_damage(opponent(player), -delta) } else { delta };
        // The Fireproof Vest curse, after the sigils (upstream registers
        // it after them).
        let delta = if delta < 0 && !battle && !self.paying && !self.losing { -self.curse_damage(player, -delta, false) } else { delta };
        if delta == 0 {
            return;
        }
        // Rogue's Phoenix Feather: once per duel, LP that would reach 0
        // become its amount instead.
        let mut delta = delta;
        let mut saved = false;
        if delta < 0 && self.players[player].lp + delta <= 0 && !self.players[player].survived {
            let survive = self.statics().into_iter().find_map(|(o, _, s)| match s {
                Static::SurviveAt { lp } if o == player => Some(lp),
                _ => None,
            });
            if let Some(to) = survive {
                self.players[player].survived = true;
                delta = to - self.players[player].lp;
                saved = true;
            }
        }
        // Lost to their own cards (Rogue's Ring of Defense).
        if delta < 0 && !battle && (self.paying || self.acting.or(self.effect_player) == Some(player)) {
            self.players[player].self_lp_lost += -delta;
        }
        let p = &mut self.players[player];
        let was = p.lp;
        p.lp = (p.lp + delta).max(0);
        let lp = p.lp;
        self.heartstrings(player, lp - was);
        if saved {
            ev.push(Event::LpChanged { player, delta, lp, battle });
            return;
        }
        ev.push(Event::LpChanged { player, delta, lp, battle });
        if delta < 0 && !self.paying {
            self.happen(EventKind::Damage, player, None);
            if !battle && !self.quiet_damage {
                self.happen(EventKind::EffectDamage, player, None);
            }
        }
        if lp == 0 {
            self.finish(DuelResult::Win { winner: opponent(player), reason: WinReason::LifePoints }, ev);
        }
        if burn {
            self.sigb_echo(player, ev);
        }
        // Fire Princess.
        if delta > 0 {
            for z in 0..MONSTER_ZONES {
                let r = CardRef::monster(player, z);
                if let Some(m) = self.field_card(r).filter(|m| m.position.is_face_up()) {
                    let card = m.card;
                    self.spawn_trigger(r, card, Trigger::GainLp, None);
                }
            }
        }
    }

    pub(super) fn finish(&mut self, result: DuelResult, ev: &mut Vec<Event>) {
        if self.result.is_none() {
            self.result = Some(result);
            self.window = None;
            self.choosing = None;
            self.chain.clear();
            self.todo.clear();
            self.spawned.clear();
            ev.push(Event::DuelEnd { result });
        }
    }

    /// Shuffle a player's Deck.
    pub fn shuffle_deck(&mut self, player: PlayerId) {
        self.players[player].deck.shuffle(&mut self.rng);
    }
}
