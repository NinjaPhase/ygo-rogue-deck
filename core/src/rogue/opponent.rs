use rand::Rng;
use rand::seq::SliceRandom;
use serde::{Deserialize, Serialize};

use crate::card::{CardDb, CardId};

use super::data::{DeckEntry, OpponentDeck, RogueData};

/// A stall deck's chance to be offered, next to another deck's 1.
const STALL_WEIGHT: f64 = 0.5;

/// An opponent offered for the next duel, with the deck they'd play.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Offer {
    /// An [`OpponentDef`](super::OpponentDef) id.
    pub opponent: String,
    /// Index into their `decks`.
    pub deck: usize,
}

/// The opponents offered before round `round`'s duel: `count` of them (one
/// in a Shadow Duel, the round's boss) from those with a deck for the
/// round's tier, never the run's own duelist nor one beaten this run while
/// others are left, and never one in `avoid` (a boss reroll's last boss).
/// Stall decks come half as often.
pub fn roll_offers(
    data: &RogueData,
    round: u32,
    count: usize,
    character: Option<&str>,
    beaten: &[String],
    avoid: &[String],
    rng: &mut impl Rng,
) -> Vec<Offer> {
    let def = data.round(round);
    let count = if def.shadow { 1 } else { count.max(1) };
    let mut all = data.candidates(def.tier);
    all.retain(|&(o, _)| !avoid.contains(&data.opponents[o].id));
    let own = |o: usize| character == Some(data.opponents[o].id.as_str());
    let done = |o: usize| beaten.iter().any(|b| *b == data.opponents[o].id);
    let fresh: Vec<_> = all.iter().copied().filter(|&(o, _)| !own(o) && !done(o)).collect();
    let not_own: Vec<_> = all.iter().copied().filter(|&(o, _)| !own(o)).collect();
    let pool = if !fresh.is_empty() { fresh } else if !not_own.is_empty() { not_own } else { all };
    // One entry per opponent, whichever of their decks for the tier.
    let mut people: Vec<(usize, Vec<usize>)> = Vec::new();
    for (o, d) in pool {
        match people.iter_mut().find(|(x, _)| *x == o) {
            Some((_, decks)) => decks.push(d),
            None => people.push((o, vec![d])),
        }
    }
    let mut out = Vec::new();
    while out.len() < count && !people.is_empty() {
        let weight = |o: usize| if data.opponents[o].stalls(def.tier) { STALL_WEIGHT } else { 1.0 };
        let total: f64 = people.iter().map(|(o, _)| weight(*o)).sum();
        let mut roll = rng.gen_range(0.0..total);
        let mut at = people.len() - 1;
        for (i, (o, _)) in people.iter().enumerate() {
            if roll < weight(*o) {
                at = i;
                break;
            }
            roll -= weight(*o);
        }
        let (o, decks) = people.swap_remove(at);
        let deck = *decks.choose(rng).expect("an opponent with a deck");
        out.push(Offer { opponent: data.opponents[o].id.clone(), deck });
    }
    out
}

fn ids(entries: &[DeckEntry]) -> impl Iterator<Item = CardId> + '_ {
    entries.iter().flat_map(|e| std::iter::repeat_n(e.id, e.count as usize))
}

/// The opponent's Main Deck: the deck's cards that the database has
/// (pending cards are left out), Extra Deck monsters moved to the Extra Deck.
pub fn opponent_deck(db: &CardDb, deck: &OpponentDeck) -> Vec<CardId> {
    ids(&deck.main).filter(|&id| db.get(id).is_some_and(|c| !c.is_extra_deck())).collect()
}

/// The opponent's Extra Deck: the deck's Extra Deck monsters the database has.
pub fn opponent_extra(db: &CardDb, deck: &OpponentDeck) -> Vec<CardId> {
    ids(&deck.extra).chain(ids(&deck.main)).filter(|&id| db.get(id).is_some_and(|c| c.is_extra_deck())).collect()
}
