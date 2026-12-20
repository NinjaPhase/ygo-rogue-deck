//! Moving cards between zones, LP, and the duel's end.

use super::*;

impl Duel {
    /// Take the card at `r` off where it is: (the card, properly summoned).
    /// A monster leaving the field takes its equip cards to the GY with it.
    pub(super) fn take(&mut self, r: CardRef, ev: &mut Vec<Event>) -> Option<(CardId, bool)> {
        let p = r.player;
        match r.loc {
            Location::Monster => {
                let equips = self.equips_of(r);
                // The ATK it had there (Time Wizard's damage, Catapult
                // Turtle's): face-up, or its ATK if Set.
                let face_up = self.field_card(r).is_some_and(|m| m.position.is_face_up());
                let atk = if face_up { self.atk(r) } else { self.base_atk(r) };
                let m = self.players[p].monsters.get_mut(r.idx)?.take()?;
                self.left_atk.push(Left { at: r, card: m.card, atk, face_up, marked: m.marked });
                if m.marked {
                    self.marked_left.push(m.card);
                }
                self.leaving_field.push(m.card);
                for (_, eq) in equips {
                    self.send_spell_trap_to_grave(eq, ev);
                }
                Some((m.card, m.proper))
            }
            Location::SpellTrap | Location::FieldZone => {
                let s = if r.loc == Location::SpellTrap { self.players[p].spell_traps.get_mut(r.idx)?.take() } else { self.players[p].field_zone.take() }?;
                self.left_atk.push(Left { at: r, card: s.card, atk: 0, face_up: s.position.is_face_up(), marked: s.marked });
                Some((s.card, false))
            }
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
                let card = pile.remove(r.idx);
                let mut proper = false;
                if r.loc == Location::Grave
                    && let Some(i) = pl.grave_proper.iter().position(|&c| c == card)
                {
                    pl.grave_proper.remove(i);
                    proper = true;
                }
                Some((card, proper))
            }
        }
    }

    /// Take several cards at once: a pile's last first, so the others keep
    /// their places. (where it was, the card, properly summoned, its
    /// owner).
    pub(super) fn take_all(&mut self, refs: &[CardRef], ev: &mut Vec<Event>) -> Vec<(CardRef, CardId, bool, PlayerId)> {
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
    pub(super) fn put_in_grave(&mut self, owner: PlayerId, card: CardId, proper: bool) {
        let from_field = self.leaving_field.iter().position(|&c| c == card).map(|i| self.leaving_field.remove(i)).is_some();
        if self.card(card).is_some_and(|c| c.is_token()) {
            return;
        }
        self.players[owner].graveyard.push(card);
        if proper {
            self.players[owner].grave_proper.push(card);
        }
        // Sent to the GY (Sword of Deep-Seated), or from the field
        // (Sangan): its effect starts there.
        let at = CardRef::new(owner, Location::Grave, self.players[owner].graveyard.len() - 1);
        if from_field {
            self.spawn_trigger(at, card, Trigger::LeftFieldToGrave, None);
        }
        self.spawn_trigger(at, card, Trigger::SentToGrave, None);
    }

    /// A card taken off the field went somewhere other than the GY (the
    /// hand, banished).
    pub(super) fn not_to_grave(&mut self, card: CardId) {
        if let Some(i) = self.leaving_field.iter().position(|&c| c == card) {
            self.leaving_field.remove(i);
        }
    }

    /// Put `card` in its owner's hand (an Extra Deck monster goes back to
    /// the Extra Deck, a Token is gone).
    pub(super) fn put_in_hand(&mut self, owner: PlayerId, card: CardId, ev: &mut Vec<Event>) {
        self.not_to_grave(card);
        match self.card(card) {
            Some(c) if c.is_token() => {}
            Some(c) if c.is_extra_deck() => {
                self.players[owner].extra.push(card);
                ev.push(Event::ReturnedToExtra { player: owner, card });
            }
            _ => self.players[owner].hand.push(card),
        }
    }

    /// Destroy the card at `r` (by battle or by an effect): to its
    /// owner's GY.
    pub(super) fn destroy(&mut self, r: CardRef, battle: bool, ev: &mut Vec<Event>) -> bool {
        let owner = self.owner_of(r);
        let Some((card, proper)) = self.take(r, ev) else { return false };
        self.put_in_grave(owner, card, proper);
        ev.push(Event::Destroyed { player: r.player, card, battle });
        // Destroyed by battle, in the GY (The Unhappy Maiden).
        if battle && self.players[owner].graveyard.last() == Some(&card) {
            let at = CardRef::grave(owner, self.players[owner].graveyard.len() - 1);
            self.spawn_trigger(at, card, Trigger::DestroyedByBattle, None);
        }
        true
    }

    /// Send the Spell/Trap at `r` to the GY (a resolved Normal Spell, an
    /// equip whose monster left).
    pub(super) fn send_spell_trap_to_grave(&mut self, r: CardRef, ev: &mut Vec<Event>) {
        if let Some((card, _)) = self.take(r, ev) {
            self.put_in_grave(r.player, card, false);
            ev.push(Event::SentToGrave { player: r.player, card });
        }
    }

    /// Change `p`'s LP by `delta`; at 0 they lose.
    pub(super) fn change_lp(&mut self, p: PlayerId, delta: i32, battle: bool, ev: &mut Vec<Event>) {
        if delta == 0 || self.is_over() {
            return;
        }
        let lp = (self.players[p].lp + delta).max(0);
        self.players[p].lp = lp;
        ev.push(Event::LpChanged { player: p, delta, lp, battle });
        if lp == 0 {
            self.finish(DuelResult::Win { winner: opponent(p), reason: WinReason::LifePoints }, ev);
        }
    }

    /// The duel ends.
    pub(super) fn finish(&mut self, result: DuelResult, ev: &mut Vec<Event>) {
        if self.result.is_some() {
            return;
        }
        self.result = Some(result);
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
        if r.loc != Location::Monster || r.player == p {
            return None;
        }
        let zone = self.players[p].free_monster_zone()?;
        let mut m = self.players[r.player].monsters[r.idx].take()?;
        let owner = m.owner.unwrap_or(r.player);
        m.owner = (owner != p).then_some(owner);
        m.control_until = until.filter(|_| owner != p);
        let card = m.card;
        self.players[p].monsters[zone] = Some(m);
        let to = CardRef::monster(p, zone);
        // Its equips stay on it.
        for q in 0..2 {
            for st in self.players[q].spell_traps.iter_mut().flatten() {
                if st.equipped_to == Some(r) {
                    st.equipped_to = Some(to);
                }
            }
        }
        ev.push(Event::ControlChanged { player: p, card, zone });
        Some(to)
    }

    /// Place `card` in `p`'s free Monster Zone, face-up in `position`: a
    /// summon. The zone, or `None` when there is none.
    pub(super) fn place_monster(&mut self, p: PlayerId, card: CardId, position: Position) -> Option<usize> {
        let zone = self.players[p].free_monster_zone()?;
        let mut m = FieldCard::new(card, position, self.turn);
        m.summoned_turn = Some(self.turn);
        // A new card on the field: no mark from before.
        self.marked_left.retain(|&c| c != card);
        self.players[p].monsters[zone] = Some(m);
        Some(zone)
    }
}
