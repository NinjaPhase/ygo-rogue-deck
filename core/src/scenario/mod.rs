//! Lua scenario scripts: set up a board, play scripted actions, check what
//! happened and take screenshots on the way (with a host that can).
//!
//! Only built with the `scenario` feature (tests and the scenario runner),
//! never into the game itself. The script API is documented in
//! `core/scenarios/README.md`.

mod lua;
pub mod setup;

use std::path::{Path, PathBuf};

pub use crate::log::describe::{describe_action, describe_event, event_table};
pub use lua::run_file;
pub use setup::{PlacedMonster, PlacedSpell, Setup, Side, build, build_with};

use crate::{Action, CardRef, Duel, Event, PlayerId};

/// What a scenario says about itself.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Meta {
    pub name: String,
    pub desc: String,
    /// The engine is known to get this wrong: the scenario is expected to
    /// fail until the bug is fixed.
    pub known_bug: Option<String>,
    /// Shown as a Shadow Duel (the duel screen's red look).
    pub shadow: bool,
}

/// What runs the duel for a script: the engine alone, or the duel screen.
/// When a picture is taken.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShotAt {
    /// Once effects and moving cards have stopped.
    Settled,
    /// This long after the last step, mid-effect.
    After(std::time::Duration),
}

impl ShotAt {
    /// `settle = false` with no `ms`: this far into the effects.
    pub const MID_EFFECT: ShotAt = ShotAt::After(std::time::Duration::from_millis(300));
}

pub trait Host {
    /// A scenario's board is ready: take over `duel`.
    fn begin(&mut self, duel: Duel, meta: &Meta) -> Result<(), String>;
    fn duel(&self) -> &Duel;
    /// Stop at every response window for `player` (or not).
    fn set_full_chain(&mut self, player: PlayerId, on: bool);
    /// Do `a` (it was checked against the legal actions).
    fn apply(&mut self, a: Action) -> Result<Vec<Event>, String>;
    /// Let animations and effects on screen finish.
    fn settle(&mut self) {}
    /// Point at the card at `r`, for the next picture.
    fn hover(&mut self, _r: Option<CardRef>) {}
    /// Save a picture called `name` (the `n`th of the scenario), taken
    /// `at`. Returns where it went; `None` if this host takes no pictures.
    fn screenshot(&mut self, _n: usize, _name: &str, _at: ShotAt) -> Result<Option<PathBuf>, String> {
        Ok(None)
    }
}

/// The engine alone: no screen, no pictures.
#[derive(Default)]
pub struct EngineHost {
    duel: Option<Duel>,
}

impl Host for EngineHost {
    fn begin(&mut self, duel: Duel, _meta: &Meta) -> Result<(), String> {
        self.duel = Some(duel);
        Ok(())
    }
    fn duel(&self) -> &Duel {
        self.duel.as_ref().expect("scenario{} has set up the duel")
    }
    fn set_full_chain(&mut self, player: PlayerId, on: bool) {
        self.duel.as_mut().expect("scenario{} has set up the duel").set_full_chain(player, on);
    }
    fn apply(&mut self, a: Action) -> Result<Vec<Event>, String> {
        self.duel.as_mut().expect("scenario{} has set up the duel").apply(a).map_err(|e| e.to_string())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Pass,
    Fail,
    /// Failed, as its `known_bug` says it will.
    XFail,
    /// Passed although it has a `known_bug`: the mark should go.
    XPass,
}

impl Status {
    pub fn label(self) -> &'static str {
        match self {
            Status::Pass => "PASS",
            Status::Fail => "FAIL",
            Status::XFail => "XFAIL",
            Status::XPass => "XPASS",
        }
    }
    /// Whether the run should count as broken.
    pub fn is_bad(self) -> bool {
        matches!(self, Status::Fail | Status::XPass)
    }
}

/// Why a scenario stopped early.
#[derive(Debug, Clone, PartialEq)]
pub struct Failure {
    /// Line in the script, when known.
    pub line: Option<u32>,
    pub message: String,
    /// The legal actions when it failed, readable.
    pub legal: Vec<String>,
    /// Picture taken at the failure.
    pub shot: Option<PathBuf>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StepKind {
    Setup,
    Act,
    Expect,
    Shot,
    Note,
}

impl StepKind {
    pub fn label(self) -> &'static str {
        match self {
            StepKind::Setup => "setup",
            StepKind::Act => "act",
            StepKind::Expect => "expect",
            StepKind::Shot => "shot",
            StepKind::Note => "note",
        }
    }
}

/// One thing the script did, for the report.
#[derive(Debug, Clone, PartialEq)]
pub struct StepLog {
    pub line: Option<u32>,
    pub kind: StepKind,
    pub text: String,
    /// What happened, readable.
    pub events: Vec<String>,
    /// LP afterwards.
    pub lp: [i32; 2],
    pub shot: Option<PathBuf>,
}

/// How one scenario went.
#[derive(Debug, Clone, PartialEq)]
pub struct Report {
    pub file: PathBuf,
    pub meta: Meta,
    pub status: Status,
    pub failure: Option<Failure>,
    pub steps: Vec<StepLog>,
}

impl Report {
    /// The steps and failure as plain text (for test output).
    pub fn timeline(&self) -> String {
        let mut out = String::new();
        for s in &self.steps {
            let line = s.line.map(|l| format!("{l:>4}")).unwrap_or_else(|| "    ".into());
            out += &format!("{line} {:<6} {}  [LP {} / {}]\n", s.kind.label(), s.text, s.lp[0], s.lp[1]);
            for e in &s.events {
                out += &format!("            - {e}\n");
            }
        }
        if let Some(f) = &self.failure {
            let at = f.line.map(|l| format!(":{l}")).unwrap_or_default();
            out += &format!("FAILED at {}{at}: {}\n", self.file.display(), f.message);
            if !f.legal.is_empty() {
                out += "  legal actions:\n";
                for l in &f.legal {
                    out += &format!("    {l}\n");
                }
            }
        }
        out
    }
}

/// Every `.lua` file under `path` (or `path` itself), sorted.
pub fn find_scripts(path: &Path) -> std::io::Result<Vec<PathBuf>> {
    let mut out = Vec::new();
    if path.is_file() {
        out.push(path.to_path_buf());
        return Ok(out);
    }
    let mut dirs = vec![path.to_path_buf()];
    while let Some(dir) = dirs.pop() {
        for entry in std::fs::read_dir(&dir)? {
            let p = entry?.path();
            if p.is_dir() {
                dirs.push(p);
            } else if p.extension().is_some_and(|e| e == "lua") {
                out.push(p);
            }
        }
    }
    out.sort();
    Ok(out)
}

/// Options for running scripts.
#[derive(Debug, Clone, Default)]
pub struct RunOptions {
    /// The rule AI used by `ai_until` (`assets/data/ai/2004.json`).
    pub ai_path: Option<PathBuf>,
}
