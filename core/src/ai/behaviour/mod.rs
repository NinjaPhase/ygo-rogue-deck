//! What the AI knows about single cards.
//!
//! A [`Behaviour`] decides when to activate one card (or several that play
//! alike). They live in [`super::cards`], a file per family; a duel only
//! loads those its AI's Deck needs ([`kit`]), and each says what it would
//! do as a [`Verdict`]. The [`referee`] takes the best.
//!
//! # Scores
//!
//! Every behaviour scores on one scale, Thronior's ygo-rogue-duelist's, so
//! two cards that could both be played now can be compared:
//!
//! | score | |
//! |---|---|
//! | 180+ | wins the Duel, or stops us losing it |
//! | 140-179 | a power card that found its moment |
//! | 100-139 | a good trade: removal with a target, free cards |
//! | 70-99 | useful now, and little is lost by waiting |
//! | 40-69 | better than nothing (a little LP) |
//!
//! Below that, [`Verdict::Hold`]: a held card stays unplayed, also by the
//! AI file's rules.

pub mod aim;
pub mod kit;
pub mod referee;

use serde::{Deserialize, Serialize};

use crate::CardId;
use crate::action::Action;

use super::view::View;

/// Where a behaviour comes from. An AI file lists the sets it plays with
/// (`behaviours`), so two can be compared by self-play.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Set {
    /// `Classic2004SmartExecutor`'s card handlers.
    Classic2004,
    /// The card rules of Thronior/ygo-rogue-duelist's `smart_policy.js`.
    RogueDuelist,
    /// Its own sigils' effects ([`super::sigils`]).
    Sigils,
}

/// When to activate a card.
pub struct Behaviour {
    /// The name in duel logs.
    pub name: &'static str,
    /// The cards it plays.
    pub cards: &'static [CardId],
    pub set: Set,
    pub activate: Activate,
}

/// Given the card's legal activations (never empty; one per choice of
/// targets), whether to make one.
pub type Activate = fn(&View, &[&Action]) -> Verdict;

impl std::fmt::Debug for Behaviour {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Behaviour({})", self.name)
    }
}

/// What a behaviour would do now, and why (for the duel log).
#[derive(Debug, Clone, PartialEq)]
pub enum Verdict {
    Play { action: Action, score: i32, why: String },
    Hold(String),
}

impl Verdict {
    pub fn play(action: Action, score: i32, why: impl Into<String>) -> Self {
        Verdict::Play { action, score, why: why.into() }
    }

    pub fn hold(why: impl Into<String>) -> Self {
        Verdict::Hold(why.into())
    }

    /// Activate it, whichever way comes first (cards with nothing to
    /// choose).
    pub fn first(acts: &[&Action], score: i32, why: impl Into<String>) -> Self {
        match acts.first() {
            Some(a) => Self::play((*a).clone(), score, why),
            None => Self::hold("not legal"),
        }
    }

    /// `first` if `ok`, else hold for `not`.
    pub fn when(ok: bool, acts: &[&Action], score: i32, why: impl Into<String>, not: &str) -> Self {
        if ok { Self::first(acts, score, why) } else { Self::hold(not) }
    }

    /// Activate `action` if there is one, else hold for `not`.
    pub fn some(action: Option<Action>, score: i32, why: impl Into<String>, not: &str) -> Self {
        action.map_or_else(|| Self::hold(not), |a| Self::play(a, score, why))
    }
}
