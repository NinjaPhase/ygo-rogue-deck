#![allow(clippy::needless_range_loop)]
//! Headless duel engine.

pub mod action;
pub mod ai;
pub mod card;
pub mod datfile;
pub mod effects;
pub mod engine;
pub mod event;
pub mod halves;
pub mod log;
#[cfg(all(any(feature = "upload", feature = "update"), not(target_family = "wasm")))]
pub mod net;
pub mod phase;
pub mod pile;
pub mod plat;
pub mod prof;
pub mod ridden;
pub mod rogue;
#[cfg(feature = "scenario")]
pub mod scenario;
pub mod script;
pub mod save;
pub mod story;
pub mod settings_file;
pub mod state;
pub mod version;
#[cfg(feature = "update")]
pub mod update;

pub use action::{Action, AttackTarget};
pub use ai::{Agent, Decision, ExecutorKind, PassAgent, RuleAgent};
pub use card::{CardData, CardDb, CardId, CardSet, DeckFile, DeckList, Link, PackOdds, Rarity, Region, Relation};
pub use engine::{Duel, DuelConfig, DuelSpirit, SigilCard, Marks, Timer, PickProgress, Prompt, PromptKind, SIGIL_ID_BASE, SigilManner, SigilStats, SigilUse};
pub use event::Event;
pub use phase::Phase;
pub use save::{Mode, SaveData, SaveStore, SlotInfo, StartKind};
pub use state::{CardRef, DuelResult, Location, PlayerId, Position, WinReason};

#[derive(Debug, thiserror::Error)]
pub enum DuelError {
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
    #[error("json error: {0}")]
    Json(#[from] serde_json::Error),
    #[cfg(not(target_family = "wasm"))]
    #[error("card database error: {0}")]
    Sqlite(#[from] rusqlite::Error),
    #[error("card scripts: {0}")]
    Scripts(String),
    #[error("unknown card id {0}")]
    UnknownCard(CardId),
    #[error("relic, sigil or curse {0:?} has no script")]
    UnknownSigil(String),
    #[error("illegal action {0:?}")]
    IllegalAction(Action),
    #[error("the duel is already over")]
    DuelOver,
    #[error("rogue data: {0}")]
    RogueData(String),
    #[error("story data: {0}")]
    StoryData(String),
    #[error("custom pack {0}")]
    CustomPack(String),
    #[error("save file: {0}")]
    SaveFile(String),
}
