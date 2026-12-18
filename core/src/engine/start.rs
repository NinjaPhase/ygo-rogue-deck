//! The duel's start: Rogue sigils' [`StartOp`]s (cards to the starting
//! hand, onto the field, into the opponent's Deck) and the opening hand
//! size.

use super::*;

impl Duel {
    /// How many cards `p` draws for their opening hand (as sigils change
    /// it: Millennium Eye, Broke Man's Rulebook).
    pub(super) fn opening_hand_size(&self, p: PlayerId) -> usize {
        self.sigr_opening_hand(p, self.cfg.opening_hand[p].unwrap_or(OPENING_HAND))
    }

    /// Run the sigils' start ops: those before the opening hands
    /// (`after_hands` false) or after both (true). The first player's
    /// first.
    pub(super) fn run_start_ops(&mut self, after_hands: bool, ev: &mut Vec<Event>) {
        for p in [self.cfg.first_player, opponent(self.cfg.first_player)] {
            let ops: Vec<StartOp> = self.cfg.sigils[p]
                .iter()
                .flat_map(|s| s.start.iter().cloned())
                .filter(|op| op.after_opening_hands() == after_hands)
                .collect();
            for op in &ops {
                self.run_start_op(p, op, ev);
            }
        }
    }

    /// Up to `count` random cards of `p`'s Deck matching `filter`, taken
    /// out of the Deck (in the order picked).
    fn take_from_deck(&mut self, p: PlayerId, filter: &CardFilter, count: usize) -> Vec<CardId> {
        let f = CardFilter { zone: Vec::new(), ..filter.clone() };
        let mut found: Vec<usize> = (0..self.players[p].deck.len())
            .filter(|&i| self.matches(&f, p, CardRef::new(p, Location::Deck, i), None))
            .collect();
        let mut picked = Vec::new();
        while picked.len() < count && !found.is_empty() {
            let k = self.rng.gen_range(0..found.len());
            picked.push(found.swap_remove(k));
        }
        // Highest index first, so the others stay put.
        let mut order = picked.clone();
        order.sort_unstable_by(|a, b| b.cmp(a));
        let cards: Vec<(usize, CardId)> = order.iter().map(|&i| (i, self.players[p].deck.remove(i))).collect();
        picked.iter().map(|i| cards.iter().find(|(j, _)| j == i).expect("taken").1).collect()
    }

    /// The cards a `to_hand` / `place` op brings: from the Deck, else new
    /// ones from outside the Duel.
    fn start_cards(&mut self, p: PlayerId, filter: &Option<CardFilter>, count: usize, create: Option<CardId>) -> (Vec<CardId>, bool) {
        let from_deck = filter.as_ref().map(|f| self.take_from_deck(p, f, count)).unwrap_or_default();
        if !from_deck.is_empty() {
            return (from_deck, true);
        }
        (create.into_iter().collect(), false)
    }

    fn run_start_op(&mut self, p: PlayerId, op: &StartOp, ev: &mut Vec<Event>) {
        match op {
            StartOp::ToHand { filter, count, create } => {
                let (cards, from_deck) = self.start_cards(p, filter, *count, *create);
                for card in cards {
                    self.put_in_hand(p, card, true, ev);
                }
                if from_deck {
                    self.shuffle_deck(p);
                }
            }
            StartOp::Place { filter, create } => {
                // Nothing is taken when there's no room for it.
                let field_spell = |d: &Self, id: CardId| d.card(id).is_some_and(|c| c.subtypes.contains(&Subtype::Field));
                let room = self.players[p].free_spell_trap_zone().is_some();
                let filter = filter.as_ref().map(|f| {
                    // Without room in the Spell & Trap Zone, only a Field
                    // Spell can still go (to the Field Zone).
                    if room { f.clone() } else { CardFilter { subtype: Some(Subtype::Field), ..f.clone() } }
                });
                let create = create.filter(|&id| room || field_spell(self, id));
                let (cards, from_deck) = self.start_cards(p, &filter, 1, create);
                let Some(&card) = cards.first() else { return };
                let fc = FieldCard::new(card, Position::FaceUpAttack, self.turn);
                if field_spell(self, card) {
                    if let Some(old) = self.players[p].field_zone.take() {
                        self.put_in_grave(old.owner.unwrap_or(p), old.card, false, CardRef::field_zone(p), ev);
                        ev.push(Event::SentToGrave { player: p, card: old.card });
                    }
                    self.players[p].field_zone = Some(fc);
                } else {
                    let zone = self.players[p].free_spell_trap_zone().expect("checked");
                    self.players[p].spell_traps[zone] = Some(fc);
                }
                ev.push(Event::Placed { player: p, card });
                if from_deck {
                    self.shuffle_deck(p);
                }
            }
            StartOp::PlantInOpponentDeck { id } => {
                let foe = opponent(p);
                self.players[foe].deck.push(*id);
                self.players[foe].planted.push(*id);
                // Upstream: the sigil's holder owns it.
                self.players[foe].foreign.push(*id);
                // Face-up in the Deck: both players see it go in.
                ev.push(Event::Revealed { player: p, card: *id });
                self.shuffle_deck(foe);
                ev.push(Event::DeckShuffled { player: foe });
            }
            StartOp::Set { filter } => {
                let Some(zone) = self.players[p].free_spell_trap_zone() else { return };
                let Some(card) = self.take_from_deck(p, filter, 1).pop() else { return };
                self.players[p].spell_traps[zone] = Some(FieldCard::new(card, Position::FaceDownDefense, self.turn));
                ev.push(Event::SetSpellTrap { player: p, zone, card, field: false });
                self.shuffle_deck(p);
            }
            StartOp::ToHandPair { pairs } => {
                if pairs.is_empty() {
                    return;
                }
                let pair = pairs[self.rng.gen_range(0..pairs.len())].clone();
                let mut shuffle = false;
                for id in pair {
                    let f = CardFilter { ids: vec![id], ..Default::default() };
                    let (cards, from_deck) = self.start_cards(p, &Some(f), 1, Some(id));
                    shuffle |= from_deck;
                    for card in cards {
                        self.put_in_hand(p, card, true, ev);
                    }
                }
                if shuffle {
                    self.shuffle_deck(p);
                }
            }
            StartOp::Token { id, count, leave_damage } => {
                for _ in 0..*count {
                    if !self.may_summon(p, *id, true) {
                        break;
                    }
                    let Some(zone) = self.players[p].free_monster_zone() else { break };
                    let r = self.place_special(p, zone, *id, false, p, Position::FaceUpDefense, ev);
                    if let Some(m) = self.field_card_mut(r) {
                        m.leave_damage = *leave_damage;
                    }
                }
            }
        }
    }
}
