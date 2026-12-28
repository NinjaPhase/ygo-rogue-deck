//! What a mode calls the things a run gathers: relics in Rogue Mode, sigils in
//! Spirit Mode. The code says `sigil` for both (`docs/rogue/RELICS.md`); what
//! the player reads must say the right one.

use super::RogueRun;
use crate::Mode;

/// The word, in each form a screen needs.
#[derive(Debug, PartialEq, Eq)]
pub struct Called {
    pub one: &'static str,
    pub many: &'static str,
    /// As a title or label starts.
    pub title: &'static str,
    pub titles: &'static str,
    pub upper: &'static str,
    pub uppers: &'static str,
    /// The controller's hints.
    pub info: &'static str,
    pub using: &'static str,
}

pub static RELICS: Called = Called {
    one: "relic",
    many: "relics",
    title: "Relic",
    titles: "Relics",
    upper: "RELIC",
    uppers: "RELICS",
    info: "Relic info",
    using: "Use relic",
};

pub static SIGILS: Called = Called {
    one: "sigil",
    many: "sigils",
    title: "Sigil",
    titles: "Sigils",
    upper: "SIGIL",
    uppers: "SIGILS",
    info: "Sigil info",
    using: "Use sigil",
};

impl Mode {
    /// What this mode calls them.
    pub fn called(self) -> &'static Called {
        if self == Mode::Spirit { &SIGILS } else { &RELICS }
    }
}

impl RogueRun {
    /// What this run's mode calls them.
    pub fn called(&self) -> &'static Called {
        if self.spirit.is_some() { &SIGILS } else { &RELICS }
    }
}
