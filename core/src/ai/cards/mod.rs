//! The cards the AI knows how to play, a file per family.
//!
//! Each file lists its behaviours in `ALL`; [`behaviour`] finds a card's. To
//! teach the AI a card, add its passcode to [`ids`] and a [`Behaviour`] to
//! the family it fits (see `docs/AI.md`).
//!
//! Two sets live here (`Behaviour::set`), both CC0 from
//! <https://github.com/Thronior/ygo-rogue-duelist>:
//! `Classic2004SmartExecutor`'s handlers, and rules after its
//! `smart_policy.js`, fitted to this engine and simplified where they lean
//! on things it doesn't have.

pub mod ids;

mod attack_traps;
mod backrow;
mod burn;
mod control;
mod draw;
mod hand;
mod healing;
mod monsters;
mod negation;
mod removal;
mod revival;
mod search;
mod stall;
mod summon_traps;

use std::collections::HashMap;
use std::sync::OnceLock;

use crate::CardId;

use super::behaviour::Behaviour;

const FAMILIES: &[&[Behaviour]] = &[
    attack_traps::ALL,
    backrow::ALL,
    burn::ALL,
    control::ALL,
    draw::ALL,
    hand::ALL,
    healing::ALL,
    monsters::ALL,
    negation::ALL,
    removal::ALL,
    revival::ALL,
    search::ALL,
    stall::ALL,
    summon_traps::ALL,
];

/// Every behaviour there is.
pub fn all() -> impl Iterator<Item = &'static Behaviour> {
    FAMILIES.iter().flat_map(|f| f.iter())
}

/// How to play the card `id`, if the AI knows.
pub fn behaviour(id: CardId) -> Option<&'static Behaviour> {
    static BY_CARD: OnceLock<HashMap<CardId, &'static Behaviour>> = OnceLock::new();
    BY_CARD.get_or_init(|| all().flat_map(|b| b.cards.iter().map(move |&id| (id, b))).collect()).get(&id).copied()
}
