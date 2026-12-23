//! Computer players.
//!
//! [`RuleAgent`] plays by an AI file (`assets/data/ai/*.json`, see
//! [`config`]). For each decision it asks, in order:
//!
//! 1. **Behaviours** ([`behaviour`], [`cards`]): what the AI knows about
//!    single cards. Only those for the cards in its Deck are loaded, and
//!    the one that scores highest is played.
//! 2. **Rules** ([`rules`]): the AI file's list, for the cards no behaviour
//!    plays, by what their effects do.
//! 3. **General play** ([`general`]): summon, Set, reposition, attack.
//!
//! With nothing left worth doing it passes, or moves to the next phase.
//!
//! Behaviours and general play see the duel through a [`view::View`]: public
//! information and the AI's own cards. Their numbers come from the AI file's
//! [`tables`], so they can be tuned without a rebuild. Every decision can
//! say why it was made ([`trace`]).
//!
//! `docs/AI.md` says how to add a behaviour.

mod agent;
pub mod behaviour;
pub mod cards;
pub mod config;
pub mod general;
pub mod rules;
pub mod sigils;
pub mod tables;
pub mod trace;
pub mod view;

pub use agent::RuleAgent;
pub use config::{ExecutorKind, RuleSet};
pub use trace::Decision;

use crate::action::Action;
use crate::engine::{Duel, PromptKind, WindowCause};
use crate::state::PlayerId;

/// Something that picks an action for the prompted player.
pub trait Agent: Send {
    fn choose(&mut self, duel: &Duel, legal: &[Action]) -> Action;

    /// The same choice, and why (for duel logs). By default, no reason.
    fn choose_traced(&mut self, duel: &Duel, legal: &[Action]) -> (Action, Option<Decision>) {
        (self.choose(duel, legal), None)
    }
}

/// Placeholder AI: never does anything, just moves through the phases.
#[derive(Debug, Default, Clone, Copy)]
pub struct PassAgent;

impl Agent for PassAgent {
    fn choose(&mut self, _duel: &Duel, legal: &[Action]) -> Action {
        fallback(legal)
    }
}

fn fallback(legal: &[Action]) -> Action {
    [Action::Pass, Action::NextPhase, Action::EndTurn]
        .into_iter()
        .find(|a| legal.contains(a))
        .unwrap_or_else(|| legal[0].clone())
}

/// Whether `me` may answer the window open now: not our own chain link,
/// not our own summon.
fn respond_ok(duel: &Duel, me: PlayerId) -> bool {
    match duel.prompt().kind {
        PromptKind::Window { cause: WindowCause::Chain } => duel.chain().last().is_some_and(|l| l.player != me),
        PromptKind::Window { cause: WindowCause::Summon(r) | WindowCause::WouldSummon(r) } => r.player != me,
        PromptKind::Window { .. } => true,
        _ => false,
    }
}
