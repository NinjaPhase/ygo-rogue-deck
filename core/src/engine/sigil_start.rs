//! What sigils and curses change as the Duel starts and for its whole
//! length: the opening hand, the hand size limit and the normal draw; and
//! the cards they bring in, from the Deck or from outside the Duel (rules
//! `order-of-the-start-of-the-duel`, `sigil-hand-size-limit`).

use super::*;
use crate::card::Subtype;
use crate::script::op::{players_rule, rule, summon_rule};

impl Duel {
    /// The numbers `p`'s sigils and curses give for `kind`
    /// (`op::players_rule`).
    pub(super) fn players_rules(&self, p: PlayerId, kind: i32) -> Vec<i32> {
        self.sigil_effects(p)
            .filter_map(|(_, c)| match *c {
                Continuous::PlayersRule { kind: k, n } if k == kind => Some(n),
                _ => None,
            })
            .collect()
    }

    /// How many cards `p` is dealt before the Duel: 5, and what their sigils
    /// and curses add or take away, never less than 0.
    pub(super) fn opening_hand(&self, p: PlayerId) -> usize {
        // Broke Man's Rulebook, either player's: that many, whatever else.
        if let Some(n) = (0..2).flat_map(|q| self.players_rules(q, players_rule::OPENING_HANDS_ARE)).min() {
            return n.max(0) as usize;
        }
        let change: i32 = self.players_rules(p, players_rule::OPENING_HAND).into_iter().sum();
        (crate::state::OPENING_HAND as i32 + change).max(0) as usize
    }

    /// `p`'s hand size limit as their sigils and curses make it. `card`: the
    /// limit a card gives them, in place of a sigil's "is 3" or "is 8";
    /// what raises or lowers it applies to either.
    pub(super) fn sigil_hand_limit(&self, p: PlayerId, card: Option<usize>) -> usize {
        let usual = HAND_LIMIT as i32;
        let base = card.map_or_else(
            || {
                let fixed = self.players_rules(p, players_rule::HAND_LIMIT);
                // The lowest one below 6, then each one above adds what it
                // is above 6 (Starving Library with Divine Archive: 5).
                let low = fixed.iter().copied().min().unwrap_or(usual).min(usual);
                low + fixed.iter().map(|n| (n - usual).max(0)).sum::<i32>()
            },
            |n| n as i32,
        );
        let change: i32 = self.players_rules(p, players_rule::HAND_LIMIT_CHANGE).into_iter().sum();
        (base + change).max(0) as usize
    }

    /// `p`'s normal draw: 1 card, and the most any of their sigils adds.
    pub(super) fn normal_draw(&mut self, p: PlayerId, ev: &mut Vec<Event>) {
        let more = self.players_rules(p, players_rule::EXTRA_NORMAL_DRAW).into_iter().max().unwrap_or(0);
        // Ashen Droll, amplified: 1 card, whatever says more.
        let more = if self.only_normal_draws(p) { 0 } else { more };
        self.lasting.normal_draw = true;
        for _ in 0..1 + more {
            if self.is_over() {
                break;
            }
            self.draw(p, ev);
        }
        self.lasting.normal_draw = false;
    }

    /// `p` draws only their normal draw and adds nothing to their hand
    /// (Ashen Droll, amplified). What sigils do as the Duel starts, in the
    /// first turn's Draw Phase, came before it.
    pub(super) fn only_normal_draws(&self, p: PlayerId) -> bool {
        self.duel_started() && self.has_players_rule(p, players_rule::ONLY_NORMAL_DRAWS)
    }

    /// What the sigils do as the Duel starts, in the first turn's Draw
    /// Phase, is over.
    fn duel_started(&self) -> bool {
        self.turn > 1 || self.phase != Phase::Draw
    }

    /// The card at `r`, in a pile, can't be added to its owner's hand.
    pub(super) fn cannot_add(&self, r: CardRef) -> bool {
        r.loc == Location::Deck && self.only_draws(r.player) || self.only_normal_draws(r.player)
    }

    pub(super) fn has_players_rule(&self, p: PlayerId, kind: i32) -> bool {
        !self.players_rules(p, kind).is_empty()
    }

    /// How many more Tributes each of `p`'s Tribute Summons and Tribute Sets
    /// takes (Tribute Payment, each copy).
    pub(super) fn more_tributes(&self, p: PlayerId) -> usize {
        self.players_rules(p, players_rule::MORE_TRIBUTES).into_iter().sum::<i32>().max(0) as usize
    }

    /// Cards of `p`'s Deck go to their hand only by being drawn (Mulligan's
    /// Offer; Ashen Droll, once the Duel has started).
    pub(super) fn only_draws(&self, p: PlayerId) -> bool {
        self.has_players_rule(p, players_rule::ONLY_DRAWS) || self.duel_started() && self.has_players_rule(p, players_rule::NO_ADDING_FROM_DECK)
    }

    /// `p` can't Tribute monsters to Normal Summon or Set (Fusion Fever;
    /// Tribute Payment, amplified).
    pub(super) fn no_tributing(&self, p: PlayerId) -> bool {
        self.no_tribute_summons(p) || self.has_players_rule(p, players_rule::NO_TRIBUTING)
    }

    /// `p` can't Tribute Summon or Tribute Set (Fusion Fever).
    pub(super) fn no_tribute_summons(&self, p: PlayerId) -> bool {
        !self.players_rules(p, players_rule::NO_TRIBUTE_SUMMONS).is_empty()
    }

    /// The Field Spell at `r` goes face-up to `p`'s Field Zone, the one there
    /// to the GY. Not activated.
    pub(super) fn place_field_spell(&mut self, p: PlayerId, r: CardRef, ev: &mut Vec<Event>) -> Option<CardRef> {
        let t = self.tracked(r)?;
        if self.players[p].field_zone.is_some() {
            self.send_to_grave(CardRef::field_zone(p), ev);
        }
        let r = self.find(t)?;
        let (moved, _) = self.take(r, ev)?;
        let card = moved.id;
        self.players[p].field_zone = Some(FieldCard::placed(moved, Position::FaceUpAttack, self.turn));
        ev.push(Event::Placed { player: p, card });
        Some(CardRef::field_zone(p))
    }

    /// `p` activates the Field Spell at `r` from their Deck: it goes to the
    /// Field Zone now, and its activation is a chain of its own after this
    /// one. If it can't be activated, it is only placed (rule
    /// `activated-from-the-deck`).
    pub(super) fn activate_field_spell(&mut self, p: PlayerId, r: CardRef, ev: &mut Vec<Event>) {
        let Some(source) = self.place_field_spell(p, r, ev) else { return };
        let Some(card) = self.card_at(source) else { return };
        let Some(effect) = self.activation_effect(card) else { return };
        if !self.affords_card(p, card) || self.spell_traps_locked(p) || self.activation_banned(source) || self.activation_negated_at(source) || self.activation_banned_for(p, source, true) {
            return;
        }
        let trigger = self.card(card).and_then(|c| c.effects.get(effect)).map_or(Trigger::Activate, |e| e.trigger);
        self.spawned.push(Todo::CardActivation(Pending { player: p, source, card, trigger, trigger_card: None, is: self.tracked(source), trigger_id: None, effect, news: News::default(), order: 0 }));
    }

    /// That Field Spell's activation starts its chain, if the card is still
    /// there.
    pub(super) fn activate_placed(&mut self, c: Pending, ev: &mut Vec<Event>) {
        if self.tracked(c.source) != c.is || !self.chain.is_empty() || !self.affords_card(c.player, c.card) {
            return;
        }
        self.chain_cause = None;
        self.forget_links();
        self.count_use(c.player, c.source, c.card, c.effect);
        ev.push(Event::FieldActivated { player: c.player, card: c.card });
        self.start_activation(&c, ev);
    }

    /// 1 `card` from outside the Duel, `owner`'s, is shuffled into `p`'s Deck.
    pub(super) fn shuffle_in_from_outside(&mut self, card: CardId, p: PlayerId, owner: PlayerId, ev: &mut Vec<Event>) {
        let new = Card::fresh(card);
        self.players[p].deck.push(new);
        if owner != p {
            self.foreign.push((new.uid, owner));
        }
        ev.push(Event::ReturnedToDeck { player: p, card, bottom: false });
        self.shuffle_deck(p);
    }

    /// The "Guardian" monsters that need a card face-up to be Summoned, each
    /// with that card, by the monster's number.
    fn guardians(&self) -> Vec<(CardId, CardId)> {
        let mut out: Vec<(CardId, CardId)> = self
            .db
            .all_ids()
            .into_iter()
            .filter(|&id| self.db.alt_art(id) == id && self.db.is_archetype(id, "Guardian"))
            .filter_map(|id| Some((id, self.summon_rule(id, summon_rule::CONTROL_FACE_UP)?)))
            .filter(|&(_, needs)| self.card(needs).is_some_and(|c| c.subtypes.contains(&Subtype::Equip)))
            .collect();
        out.sort_unstable();
        out
    }

    /// A random "Guardian" monster and its Equip Spell go to `p`'s hand:
    /// each from the Deck, or from outside the Duel if the Deck has none,
    /// unless one is in the hand already.
    pub(super) fn add_guardian_and_its_card(&mut self, p: PlayerId, ev: &mut Vec<Event>) {
        let all = self.guardians();
        if all.is_empty() {
            return;
        }
        let (monster, needs) = all[rand::Rng::gen_range(&mut self.rng, 0..all.len())];
        let mut searched = false;
        for card in [monster, needs] {
            let name = self.name_key(card);
            if (0..self.players[p].hand.len()).any(|i| self.card_at(CardRef::hand(p, i)).is_some_and(|id| self.name_key(id) == name)) {
                continue;
            }
            let at = (0..self.players[p].deck.len()).map(|i| CardRef::new(p, Location::Deck, i)).find(|&r| self.card_at(r).is_some_and(|id| self.name_key(id) == name));
            let moved = match at {
                Some(_) if self.only_draws(p) => continue,
                Some(r) => {
                    searched = true;
                    let Some((moved, _)) = self.take(r, ev) else { continue };
                    moved
                }
                None => Card::fresh(card),
            };
            let id = moved.id;
            if self.put_in_hand(p, moved, ev) {
                ev.push(Event::AddedToHand { player: p, card: id });
            }
        }
        if searched {
            self.shuffle_deck(p);
        }
    }

    /// The monster at `r` can attack the turn it is Summoned, whatever its
    /// own effect says (Toon Kingdom).
    pub(super) fn attacks_when_summoned(&self, r: CardRef) -> bool {
        self.sigil_rule(rule::ATTACKS_WHEN_SUMMONED, r)
    }
}
