//! A won duel's spoils: cards from the beaten opponent's Deck, one for each
//! slot of the reward roulette (upstream's reward slots, `reward_slots.py`).
//!
//! The cards are drawn, and put in the trunk, when the duel is recorded; the
//! roulette only shows them. A slot can be rerolled for
//! [`SPOILS_REROLL_PRICE`] until the spoils are accepted.
//!
//! Spirit Mode's Pot Luck and its sigils change it. All of that is settled
//! as the spoils are rolled and kept in them, so a reload changes nothing:
//! the free rerolls, the cards beside each slot's, and whether the roulette
//! spins a second time ([`Spoils::second`]).

use rand::Rng;
use rand::seq::SliceRandom;
use serde::{Deserialize, Serialize};

use crate::card::{CardDb, CardId, Subtype};

use super::data::{OpponentDeck, RogueData};
use super::run::RogueRun;
use super::sigil_run::{RunEffect, seeded};
use super::stats::DuelStats;

/// Cards from the beaten Deck after a won duel.
pub const SPOILS_CARDS: usize = 1;
/// ... after a won Shadow Duel.
pub const SPOILS_BOSS_CARDS: usize = 5;
/// Rerolling one slot (upstream's `reward_slots.PRICE`).
pub const SPOILS_REROLL_PRICE: u32 = 15;

/// The spoils on offer after a won duel, until accepted.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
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
    /// Rerolls left that cost nothing (Free Spin).
    #[serde(default, skip_serializing_if = "is_zero")]
    pub free_rerolls: u32,
    /// The cards at the left and right of each slot's, while one of them
    /// can still be taken instead (Pot Luck's Rank I); else empty.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub beside: Vec<[CardId; 2]>,
    /// It spins once more after this (Pot Luck's Rank III).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub again: bool,
    /// This is the second spin.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub second: bool,
    /// Its Normal Monsters bring a second copy (Scrapbook).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub normal_copies: bool,
}

fn is_zero(n: &u32) -> bool {
    *n == 0
}

/// `n` cards of `source`, each drawn from all of it.
fn draw(source: &[CardId], n: usize, rng: &mut impl Rng) -> Vec<CardId> {
    (0..n).map(|_| source[rng.gen_range(0..source.len())]).collect()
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

    /// What the next reroll costs, in coins.
    pub fn reroll_price(&self) -> u32 {
        if self.free_rerolls > 0 { 0 } else { SPOILS_REROLL_PRICE }
    }

    /// The cards that stop at the left and right of `card`, in slot `slot`,
    /// after the rerolls made so far: others than it, and than each other,
    /// where the source has any.
    fn sides(&self, slot: usize, card: CardId) -> [CardId; 2] {
        let mut rng = seeded(self.seed ^ 0x6265_7369_6465 ^ ((slot as u64) << 32) ^ u64::from(self.rerolls).wrapping_mul(0x9e37_79b9_7f4a_7c15));
        let mut side = |but: &[CardId]| {
            let left: Vec<CardId> = self.source.iter().copied().filter(|c| !but.contains(c)).collect();
            if left.is_empty() { None } else { Some(left[rng.gen_range(0..left.len())]) }
        };
        let a = side(&[card]).unwrap_or(card);
        [a, side(&[card, a]).unwrap_or(a)]
    }

    /// Roll the cards beside every slot's.
    fn roll_beside(&mut self) {
        self.beside = self.cards.iter().enumerate().map(|(i, &c)| self.sides(i, c)).collect();
    }

    /// Slot `slot` was rerolled and holds `card`.
    pub(crate) fn rerolled(&mut self, slot: usize, card: CardId) {
        self.cards[slot] = card;
        self.rerolls += 1;
        self.free_rerolls = self.free_rerolls.saturating_sub(1);
        if !self.beside.is_empty() {
            self.beside[slot] = self.sides(slot, card);
        }
    }

    /// The second spin, if there is one: as many slots, from the same cards,
    /// with the free rerolls and the move left over (rule
    /// `second-spin-is-the-same-roulette`).
    pub(crate) fn second_spin(&self) -> Option<Spoils> {
        if !self.again || self.source.is_empty() {
            return None;
        }
        let seed = self.seed ^ 0x7365_636f_6e64;
        let cards = draw(&self.source, self.cards.len(), &mut seeded(seed));
        let mut next = Spoils { cards, seed, rerolls: 0, again: false, second: true, ..self.clone() };
        if !next.beside.is_empty() {
            next.roll_beside();
        }
        Some(next)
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

/// `id` is a Normal Monster (what Scrapbook copies).
pub fn is_normal_monster(db: &CardDb, id: CardId) -> bool {
    db.get(id).is_some_and(|c| c.is_monster() && !c.is_token() && c.subtypes.contains(&Subtype::Normal))
}

impl RogueRun {
    /// How many cards a won duel against the current opponent gives:
    /// [`SPOILS_CARDS`], or [`SPOILS_BOSS_CARDS`] for a Shadow Duel, plus
    /// Travel Satchel's ([`RunEffect::OpponentCards`]) and Trophy Shelf's
    /// ([`RunEffect::KillWheel`]), for the duel of `stats`.
    pub fn spoils_count(&self, data: &RogueData, stats: &DuelStats) -> usize {
        let base = if data.round(self.round).shadow { SPOILS_BOSS_CARDS } else { SPOILS_CARDS };
        let extra: u32 = self
            .run_effects(data)
            .filter_map(|(_, e)| match e {
                RunEffect::OpponentCards { count } => Some(*count),
                RunEffect::KillWheel { kills } if stats.destroyed_battle >= *kills => Some(1),
                _ => None,
            })
            .sum();
        base + extra as usize
    }

    /// Draw the spoils of the won duel of `stats` from the opponent just
    /// beaten (call before the next round's opponents are rolled). `None`: the Deck has no
    /// card in the database.
    pub fn roll_spoils(&self, db: &CardDb, data: &RogueData, stats: &DuelStats, seed: u64) -> Option<Spoils> {
        let mut source = deck_copies(db, self.opponent_list(data));
        if source.is_empty() {
            return None;
        }
        let mut out = Spoils { seed, opponent: self.opponent(data).name.clone(), shadow: data.round(self.round).shadow, ..Spoils::default() };
        let mut nudge = false;
        let mut luck = seeded(seed ^ 0x706f_745f_6c75_636b);
        for (_, e) in self.run_effects(data) {
            match e {
                RunEffect::FreeRespins { count } => out.free_rerolls += count,
                RunEffect::Nudge => nudge = true,
                RunEffect::RareSpoils { count } => source.extend(super::rare_cards(db).choose_multiple(&mut luck, *count as usize)),
                RunEffect::SecondSpin { percent } => out.again |= luck.gen_range(0..100) < *percent,
                RunEffect::NormalCopies => out.normal_copies = true,
                _ => {}
            }
        }
        out.cards = draw(&source, self.spoils_count(data, stats), &mut seeded(seed ^ 0x5350_4f49_4c53_0001));
        out.source = source;
        if nudge {
            out.roll_beside();
        }
        Some(out)
    }
}
