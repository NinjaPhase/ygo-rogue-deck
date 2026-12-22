//! General play, for any deck: summons, Sets, battle positions, attacks
//! and picks. An AI file's `executor` names the one it uses.
//!
//! - [`windbot`]: WindBot's `DefaultExecutor`
//! - [`classic`]: `Classic2004SmartExecutor`'s summons and picks on top
//! - [`pick`]: picks without an executor's opinion

pub mod classic;
pub mod pick;
pub mod windbot;

use crate::action::Action;

use super::behaviour::aim::Choice;
use super::config::ExecutorKind;
use super::view::View;

impl ExecutorKind {
    /// Summon, Set, reposition and attack, after every activation.
    pub fn main(self, v: &View, legal: &[Action]) -> Choice {
        match self {
            ExecutorKind::Windbot => windbot::decide(v, legal),
            ExecutorKind::Classic2004 => classic::decide(v, legal),
        }
    }

    pub fn pick(self, v: &View, legal: &[Action]) -> Choice {
        match self {
            ExecutorKind::Windbot => None,
            ExecutorKind::Classic2004 => classic::pick(v, legal),
        }
    }

    /// Actions only the executor takes, which the rule list must skip.
    pub fn claims(self, a: &Action) -> bool {
        matches!(
            a,
            Action::NormalSummon { .. }
                | Action::SetMonster { .. }
                | Action::FlipSummon { .. }
                | Action::ChangePosition { .. }
                | Action::SetSpellTrap { .. }
                | Action::Attack { .. }
        )
    }
}
