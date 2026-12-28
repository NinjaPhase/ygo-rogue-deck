//! Rogue Mode: a run of duels against themed opponents, with a shop
//! between rounds and sigils (lasting boosts that exist only in this mode).
//!
//! Sigils, rounds and opponents are data, loaded from a directory (`assets/data/rogue/`
//! in the repo): `relics/*.json` (every relic, in file order), `rounds.json` (each round's
//! LP, Shadow Duel and deck tier, in order), `opponents/*.json` (one
//! duelist per file, with a fixed deck for each tier they duel in; before
//! each duel a few with a deck for the round's tier are offered, see
//! `docs/rogue/OPPONENTS.md`) and `categories.json` (shop categories the player
//! can steer the next shop towards; see [`Guidance`]) and `characters/*.json`
//! (the duelists a run is played as; see [`CharacterDef`]), `curses.json`
//! (Shadow Duel curses; see [`CurseDef`]), `junk.json` (the cards the
//! Junk curse draws from) and `weights.json` (offer weighting; see
//! [`Affinity`] and `docs/rogue/OFFER_WEIGHTS.md`).


mod achievements;
mod affinity;
mod called;
mod challenge;
mod character;
mod choice;
mod curse;
mod data;
mod feats;
mod journal;
mod opponent;
mod packs;
mod pure_chaos;
mod run;
mod score;
mod shop;
mod sigil;
mod sigil_run;
mod spirit;
mod spoils;
mod stats;
mod systems;

pub use achievements::*;
pub use affinity::*;
pub use called::*;
pub use challenge::*;
pub use character::*;
pub use choice::*;
pub use curse::*;
pub use feats::*;
pub use journal::*;
pub use sigil_run::*;
pub use spirit::*;
pub use spoils::*;
pub use data::*;
pub use opponent::*;
pub use packs::*;
pub use pure_chaos::*;
pub use run::*;
pub use score::*;
pub use shop::*;
pub use sigil::*;
pub use stats::*;
pub use systems::*;

use crate::card::Rarity;

/// A Rogue deck's minimum size, by bosses (Shadow Duels) beaten: 20, then
/// 30, then 40.
pub const ROGUE_DECK_MINS: [usize; 3] = [20, 30, 40];
/// A Rogue deck's minimum size at the start of a run.
pub const ROGUE_DECK_MIN: usize = ROGUE_DECK_MINS[0];

/// A Rogue deck's minimum size after `bosses` bosses were beaten.
pub fn rogue_deck_min(bosses: u32) -> usize {
    ROGUE_DECK_MINS[(bosses as usize).min(ROGUE_DECK_MINS.len() - 1)]
}
/// Free packs opened at the start of a run.
pub const START_PACKS: u32 = 4;
/// The set of a shop pack in saves from before pack sets were kept (the
/// starting packs, the shop and the opponents use every set in the
/// database).
pub const START_SET: &str = "LOB";
/// A shop pack's price when `packs.json` gives none.
pub const PACK_PRICE: u32 = 30;
/// A Starter or Structure Deck in the shop (upstream's
/// `preconstructed.json` price, before Merchant Sigil's discount).
pub const DECK_PRICE: u32 = 200;
/// A sigil's price when its data gives none.
pub const SIGIL_PRICE: u32 = 50;
/// Revealing a hidden duelist on the Choose-your-opponent screen.
pub const REVEAL_PRICE: u32 = 15;
/// Rerolling a Shadow Duel's boss: the first and second reroll of a run,
/// then [`BOSS_REROLL_BASE`] plus [`BOSS_REROLL_STEP`] for each after.
pub const BOSS_REROLL_PRICES: [u32; 2] = [30, 50];
pub const BOSS_REROLL_BASE: u32 = 100;
pub const BOSS_REROLL_STEP: u32 = 50;
pub const SHOP_CARDS: usize = 10;
pub const SHOP_PACKS: usize = 3;
pub const SHOP_SIGILS: usize = 3;
/// Sigils offered at the start of a run.
pub const START_SIGIL_CHOICES: usize = 3;
/// Guidance options offered before a duel.
pub const GUIDANCE_CHOICES: usize = 5;
/// Shop cards drawn from the guided category (its shelf).
pub const GUIDED_CARDS: usize = 5;

/// A shop card's price.
pub fn card_price(r: Rarity) -> u32 {
    match r {
        Rarity::Common => 5,
        Rarity::ShortPrint => 8,
        Rarity::Rare => 15,
        Rarity::Super => 25,
        Rarity::Ultra => 40,
        Rarity::Secret => 60,
    }
}
