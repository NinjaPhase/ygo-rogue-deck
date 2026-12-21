//! Each card in a duel is its own card (rule `targets-are-cards`): two
//! Blue-Eyes White Dragons are two cards. A [`Card`] is a card code with
//! its identity (`uid`, for good) and how many times it has moved
//! (`life`). What points at a card (a target, an equip, a link, a slot)
//! holds a [`Tracked`]: the same card, still where it was found.
//!
//! The piles (hand, Deck, GY, banished, Extra Deck) are [`Pile`]s: they
//! read as a list of card codes (`hand.contains(&id)`, `hand[0]`,
//! `hand.len()`), and change only through methods that carry each card's
//! identity with it.

use std::ops::Deref;
use std::sync::atomic::{AtomicU32, Ordering};

use rand::seq::SliceRandom;
use rand::Rng;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::card::CardId;
use crate::state::PlayerId;

/// A card's identity in a duel. A card dealt from a Deck is its owner and
/// its place in the decklist as given (`Card::dealt`); any other card (a
/// Token, a card a test or seed puts somewhere) takes the next number of
/// a counter, with the top bit set, so the two never meet.
pub type Uid = u32;

static NEXT: AtomicU32 = AtomicU32::new(1);

/// One card: what it is, which card it is, and how many times it has
/// moved. `life` goes up whenever it changes location (into a pile, onto
/// the field) or is turned face-down: a new card to whatever pointed at
/// it. Moving within the field (a control change, a zone shuffle) keeps
/// it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Card {
    pub id: CardId,
    pub uid: Uid,
    #[serde(default)]
    pub life: u32,
}

/// What points at one card: it is that card while its `uid` and `life`
/// match.
/// `Default`: no card (uid 0 is never dealt), found nowhere.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Tracked {
    pub uid: Uid,
    pub life: u32,
}

impl Card {
    /// The card dealt from `owner`'s decklist at `serial` (Main Deck first,
    /// then the Extra Deck).
    pub fn dealt(owner: PlayerId, serial: usize, id: CardId) -> Self {
        Self { id, uid: ((owner as u32 + 1) << 24) | serial as u32, life: 0 }
    }

    /// A card that wasn't dealt from a decklist.
    pub fn fresh(id: CardId) -> Self {
        Self { id, uid: fresh_uid(), life: 0 }
    }

    pub fn tracked(self) -> Tracked {
        Tracked { uid: self.uid, life: self.life }
    }

    /// The owner, for a card dealt from a decklist.
    pub fn dealt_to(self) -> Option<PlayerId> {
        let o = self.uid >> 24;
        (self.uid & 0x8000_0000 == 0 && o > 0).then(|| o as PlayerId - 1)
    }

    /// The same card, moved somewhere new.
    pub fn moved(self) -> Self {
        Self { life: self.life + 1, ..self }
    }
}

/// A new identity for a card that wasn't dealt from a decklist.
pub fn fresh_uid() -> Uid {
    0x8000_0000 | NEXT.fetch_add(1, Ordering::Relaxed)
}

impl From<CardId> for Card {
    fn from(id: CardId) -> Self {
        Card::fresh(id)
    }
}

/// A hand, Deck, GY, banished pile or Extra Deck. Reads as `[CardId]`;
/// `cards()` gives the cards themselves.
#[derive(Debug, Clone, Default)]
pub struct Pile {
    ids: Vec<CardId>,
    cards: Vec<Card>,
}

impl Pile {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn from_cards(cards: Vec<Card>) -> Self {
        Self { ids: cards.iter().map(|c| c.id).collect(), cards }
    }

    /// The cards, in order.
    pub fn cards(&self) -> &[Card] {
        &self.cards
    }

    pub fn card(&self, i: usize) -> Option<Card> {
        self.cards.get(i).copied()
    }

    /// Where the card with this identity is, if it is here.
    pub fn find_uid(&self, uid: Uid) -> Option<usize> {
        self.cards.iter().position(|c| c.uid == uid)
    }

    /// Where the card `t` points at is, if it is here as it was.
    pub fn find(&self, t: Tracked) -> Option<usize> {
        self.cards.iter().position(|c| c.tracked() == t)
    }

    /// `card` arrives here, at the end. It has moved: a new card to what
    /// pointed at it.
    pub fn push(&mut self, card: Card) {
        let card = card.moved();
        self.ids.push(card.id);
        self.cards.push(card);
    }

    /// `card` arrives here at `i`.
    pub fn insert(&mut self, i: usize, card: Card) {
        let card = card.moved();
        self.ids.insert(i, card.id);
        self.cards.insert(i, card);
    }

    /// Put back a card taken from this pile, where it was, as it was (an
    /// undo: it hasn't moved).
    pub fn put_back(&mut self, i: usize, card: Card) {
        self.ids.insert(i, card.id);
        self.cards.insert(i, card);
    }

    pub fn remove(&mut self, i: usize) -> Card {
        self.ids.remove(i);
        self.cards.remove(i)
    }

    pub fn pop(&mut self) -> Option<Card> {
        self.ids.pop();
        self.cards.pop()
    }

    pub fn clear(&mut self) {
        self.ids.clear();
        self.cards.clear();
    }

    pub fn truncate(&mut self, n: usize) {
        self.ids.truncate(n);
        self.cards.truncate(n);
    }

    /// Keep the cards whose code passes `keep`.
    pub fn retain(&mut self, mut keep: impl FnMut(&CardId) -> bool) {
        self.cards.retain(|c| keep(&c.id));
        self.ids = self.cards.iter().map(|c| c.id).collect();
    }

    /// Take the cards in `range` out.
    pub fn drain(&mut self, range: std::ops::Range<usize>) -> Vec<Card> {
        self.ids.drain(range.clone());
        self.cards.drain(range).collect()
    }

    /// Cards arrive here, at the end, in order.
    pub fn extend(&mut self, cards: impl IntoIterator<Item = Card>) {
        for c in cards {
            self.push(c);
        }
    }

    pub fn swap(&mut self, a: usize, b: usize) {
        self.ids.swap(a, b);
        self.cards.swap(a, b);
    }

    pub fn reverse(&mut self) {
        self.ids.reverse();
        self.cards.reverse();
    }

    /// Shuffle in place. Uses the RNG exactly as shuffling a `Vec<CardId>`
    /// of the same length would, so seeded duels keep their order.
    pub fn shuffle<R: Rng + ?Sized>(&mut self, rng: &mut R) {
        self.cards.shuffle(rng);
        self.ids = self.cards.iter().map(|c| c.id).collect();
    }

    /// Reorder by a key on the cards (no card moves location).
    pub fn sort_by_key<K: Ord>(&mut self, f: impl FnMut(&Card) -> K) {
        self.cards.sort_by_key(f);
        self.ids = self.cards.iter().map(|c| c.id).collect();
    }
}

impl Deref for Pile {
    type Target = [CardId];
    fn deref(&self) -> &[CardId] {
        &self.ids
    }
}

impl<'a> IntoIterator for &'a Pile {
    type Item = &'a CardId;
    type IntoIter = std::slice::Iter<'a, CardId>;
    fn into_iter(self) -> Self::IntoIter {
        self.ids.iter()
    }
}

/// New cards (tests, seeds): each its own card.
impl From<Vec<CardId>> for Pile {
    fn from(ids: Vec<CardId>) -> Self {
        Self::from_cards(ids.into_iter().map(Card::fresh).collect())
    }
}

impl<const N: usize> From<[CardId; N]> for Pile {
    fn from(ids: [CardId; N]) -> Self {
        Self::from(ids.to_vec())
    }
}

impl From<Vec<Card>> for Pile {
    fn from(cards: Vec<Card>) -> Self {
        Self::from_cards(cards)
    }
}

impl FromIterator<Card> for Pile {
    fn from_iter<I: IntoIterator<Item = Card>>(iter: I) -> Self {
        Self::from_cards(iter.into_iter().collect())
    }
}

impl PartialEq for Pile {
    fn eq(&self, other: &Self) -> bool {
        self.cards == other.cards
    }
}

impl PartialEq<Vec<CardId>> for Pile {
    fn eq(&self, other: &Vec<CardId>) -> bool {
        &self.ids == other
    }
}

impl PartialEq<[CardId]> for Pile {
    fn eq(&self, other: &[CardId]) -> bool {
        self.ids == other
    }
}

impl<const N: usize> PartialEq<[CardId; N]> for Pile {
    fn eq(&self, other: &[CardId; N]) -> bool {
        self.ids == other
    }
}

impl PartialEq<Pile> for Vec<CardId> {
    fn eq(&self, other: &Pile) -> bool {
        self == &other.ids
    }
}

impl Serialize for Pile {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        self.cards.serialize(s)
    }
}

/// A pile saved before cards had identities is a list of codes: each gets
/// a new identity.
impl<'de> Deserialize<'de> for Pile {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(untagged)]
        enum Saved {
            Cards(Vec<Card>),
            Ids(Vec<CardId>),
        }
        Ok(match Saved::deserialize(d)? {
            Saved::Cards(c) => Pile::from_cards(c),
            Saved::Ids(ids) => Pile::from(ids),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_copies_are_two_cards() {
        let p = Pile::from(vec![89631139, 89631139]);
        assert_eq!(p, vec![89631139, 89631139]);
        assert_ne!(p.card(0).unwrap().uid, p.card(1).unwrap().uid);
    }

    #[test]
    fn a_card_that_moves_is_a_new_card_to_what_pointed_at_it() {
        let mut a = Pile::from(vec![1, 2]);
        let t = a.card(1).unwrap().tracked();
        assert_eq!(a.find(t), Some(1));
        let c = a.remove(1);
        let mut b = Pile::new();
        b.push(c);
        assert_eq!(b.find(t), None);
        assert_eq!(b.find_uid(t.uid), Some(0));
    }

    #[test]
    fn old_saves_load() {
        let p: Pile = serde_json::from_str("[1, 2]").unwrap();
        assert_eq!(p, vec![1, 2]);
        let q: Pile = serde_json::from_str(&serde_json::to_string(&p).unwrap()).unwrap();
        assert_eq!(p, q);
    }
}
