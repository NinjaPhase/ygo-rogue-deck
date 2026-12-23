//! The behaviours one AI has loaded for the duel it is playing.
//!
//! They come from its own Deck (Main and Extra) as the duel starts, and
//! from any other card the moment it can activate it: a Spell Graverobber
//! took, a monster it stole, a card a sigil added, a sigil. The opponent's Deck is
//! never looked at.

use std::collections::BTreeMap;

use crate::CardId;
use crate::action::Action;
use crate::engine::Duel;

use super::super::{cards, sigils};
use super::{Behaviour, Set};

#[derive(Debug, Clone, Default)]
pub struct Kit {
    sets: Vec<Set>,
    /// The Deck it was loaded for: another one starts afresh.
    deck: Vec<CardId>,
    /// The Duel's sigils: a sigil's card number means another in another.
    sigils: Vec<String>,
    /// By card, so that what is loaded first never matters.
    loaded: BTreeMap<CardId, &'static Behaviour>,
}

impl Kit {
    /// Have what the prompted player may need to choose among `legal`.
    pub fn prepare(&mut self, sets: &[Set], duel: &Duel, legal: &[Action]) {
        let deck = duel.deck_list(duel.prompt().player);
        if self.sets != sets || !deck.clone().eq(self.deck.iter().copied()) || !duel.sigil_list().eq(self.sigils.iter().map(String::as_str)) {
            *self = Self { sets: sets.to_vec(), deck: deck.collect(), sigils: duel.sigil_list().map(String::from).collect(), loaded: BTreeMap::new() };
            for id in self.deck.clone() {
                self.load(id);
            }
        }
        for a in legal {
            if let Action::Activate { source, .. } = a
                && let Some(id) = duel.card_at(*source)
            {
                match duel.sigil_name(id) {
                    Some(name) if self.sets.contains(&Set::Sigils) => {
                        self.loaded.insert(id, sigils::behaviour(name));
                    }
                    _ => self.load(id),
                }
            }
        }
    }

    fn load(&mut self, id: CardId) {
        if !self.loaded.contains_key(&id)
            && let Some(b) = cards::behaviour(id)
            && self.sets.contains(&b.set)
        {
            self.loaded.insert(id, b);
        }
    }

    pub fn get(&self, id: CardId) -> Option<&'static Behaviour> {
        self.loaded.get(&id).copied()
    }

    pub fn is_empty(&self) -> bool {
        self.loaded.is_empty()
    }

    /// The names of the behaviours loaded, by card.
    pub fn names(&self) -> impl Iterator<Item = (CardId, &'static str)> + '_ {
        self.loaded.iter().map(|(&id, b)| (id, b.name))
    }
}
