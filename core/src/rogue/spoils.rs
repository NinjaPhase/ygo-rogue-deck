//! A won duel's spoils: cards from the beaten opponent's Deck, one for each
//! slot of the reward roulette (upstream's reward slots, `reward_slots.py`).
//!
//! The cards are drawn, and put in the trunk, when the duel is recorded; the
//! roulette only shows them. A slot can be rerolled for
//! [`SPOILS_REROLL_PRICE`] until the spoils are accepted.

use rand::Rng;
use serde::{Deserialize, Serialize};

use crate::card::{CardDb, CardId};

use super::data::{OpponentDeck, RogueData};
use super::run::RogueRun;
use super::sigil_run::{RunEffect, seeded};

/// Cards from the beaten Deck after a won duel.
pub const SPOILS_CARDS: usize = 1;
/// ... after a won Shadow Duel.
pub const SPOILS_BOSS_CARDS: usize = 5;
/// Rerolling one slot (upstream's `reward_slots.PRICE`).
pub const SPOILS_REROLL_PRICE: u32 = 15;

/// The spoils on offer after a won duel, until accepted.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Spoils {
    /// The card of each slot, in order.
    pub cards: Vec<CardId>,
    /// The beaten Deck, each copy once: what rerolls draw from, and what the
    /// roulette's reels show.
    pub source: Vec<CardId>,
    /// The duel's seed: rerolls are drawn from it, so reloading the save
    /// draws the same cards.
    pub seed: u64,
    /// Rerolls made so far.
    #[serde(default)]
    pub rerolls: u32,
    /// The beaten opponent's name, and whether it was a Shadow Duel (the
    /// roulette's heading).
    #[serde(default)]
    pub opponent: String,
    #[serde(default)]
    pub shadow: bool,
}

impl Spoils {
    /// The card a reroll draws now (the `rerolls`th of these spoils).
    pub fn next_draw(&self) -> Option<CardId> {
        if self.source.is_empty() {
            return None;
        }
        let mut rng = seeded(self.seed ^ 0x7370_6f69_6c73 ^ u64::from(self.rerolls + 1).wrapping_mul(0x9e37_79b9_7f4a_7c15));
        Some(self.source[rng.gen_range(0..self.source.len())])
    }
}

/// `deck`'s cards (Main and Extra Deck) that are in the database and ready (see
/// [`CardDb::is_ready`]), each
/// copy once.
pub fn deck_copies(db: &CardDb, deck: &OpponentDeck) -> Vec<CardId> {
    deck.main
        .iter()
        .chain(&deck.extra)
        .filter(|e| db.is_ready(e.id))
        .flat_map(|e| std::iter::repeat_n(e.id, e.count as usize))
        .collect()
}

impl RogueRun {
    /// How many cards a won duel against the current opponent gives:
    /// [`SPOILS_CARDS`], or [`SPOILS_BOSS_CARDS`] for a Shadow Duel, plus
    /// Travel Satchel's ([`RunEffect::OpponentCards`]).
    pub fn spoils_count(&self, data: &RogueData) -> usize {
        let base = if data.round(self.round).shadow { SPOILS_BOSS_CARDS } else { SPOILS_CARDS };
        let extra: u32 = self
            .run_effects(data)
            .filter_map(|(_, e)| match e {
                RunEffect::OpponentCards { count } => Some(*count),
                _ => None,
            })
            .sum();
        base + extra as usize
    }

    /// Draw a won duel's spoils from the opponent just beaten (call before
    /// the next round's opponents are rolled). `None`: the Deck has no
    /// card in the database.
    pub fn roll_spoils(&self, db: &CardDb, data: &RogueData, seed: u64) -> Option<Spoils> {
        let source = deck_copies(db, self.opponent_list(data));
        if source.is_empty() {
            return None;
        }
        let mut rng = seeded(seed ^ 0x5350_4f49_4c53_0001);
        let cards = (0..self.spoils_count(data)).map(|_| source[rng.gen_range(0..source.len())]).collect();
        let shadow = data.round(self.round).shadow;
        Some(Spoils { cards, source, seed, rerolls: 0, opponent: self.opponent(data).name.clone(), shadow })
    }
}
