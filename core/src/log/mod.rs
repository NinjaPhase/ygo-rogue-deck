//! Duel logs: one JSON line per decision, for studying how the AI plays.
//!
//! A log file (`<duel_id>.jsonl`) is a [`Header`] line, then one
//! [`StepLine`] per action taken (by the AI, the human, the game moving
//! through empty phases, or a script), then a [`ResultLine`] once the duel
//! is over. Each step has what was asked, every legal action, what was
//! chosen and, for the AI, why ([`Decision`]), plus the board before and
//! after it and the events it caused.
//!
//! A duel that was saved and resumed appends to the same file: a second
//! header (with `segment` 1, 2, ...) marks where it picked up.
//!
//! [`Recorder`] writes logs; [`VIEWER_HTML`] shows them in a browser
//! (`cargo run -p duel_core --example duel_log -- <file> --open`).

pub mod describe;
#[cfg(feature = "upload")]
pub mod live;
mod recorder;
pub mod runs;
mod slowdowns;
mod snapshot;
mod summary;
mod telemetry;
mod trouble;
#[cfg(feature = "upload")]
pub mod upload;
pub mod wire;

use serde::{Deserialize, Serialize};

pub use crate::ai::Decision;
pub use recorder::{Pending, Recorder};
pub use runs::{RunOutcome, RunRecord};
pub use snapshot::{ChainSnap, FieldSnap, PlayerSnap, Snapshot};
pub use slowdowns::{Hotspot, SlowStep, Slowdowns, Thresholds};
pub use summary::{DuelRow, OpponentStat, RuleStat, Summary};
pub use trouble::{trouble, trouble_to};
pub use telemetry::{BUILT_IN_URL, CONSENT, Telemetry, is_uuid, new_uuid};

use std::path::{Path, PathBuf};

use crate::state::{PlayerId, STARTING_LP};
use crate::{Action, Agent, CardId, Duel};

/// The log format version.
pub const FORMAT: u32 = 1;

/// A page that shows a duel log (or a list of them).
///
/// It reads its data from a `<script id="data" type="application/json">`
/// element, or, with none, asks a telemetry server for it.
pub const VIEWER_HTML: &str = include_str!("viewer.html");

/// The viewer with `data` in it: `{"kind": "duel", "lines": [...]}` or
/// `{"kind": "summary", "summary": {...}}`.
pub fn viewer_page(data: &serde_json::Value) -> String {
    // `<` only ever appears inside JSON strings, where `\u003c` means the
    // same: nothing in the data can close the script element.
    let json = data.to_string().replace('<', "\\u003c");
    VIEWER_HTML.replacen("/*DATA*/", &json, 1)
}

/// One line of a log file.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
// A line lives only while it is written or read.
#[allow(clippy::large_enum_variant)]
pub enum Line {
    Header(Header),
    Step(Box<StepLine>),
    Result(ResultLine),
}

/// Who is in the duel and with what.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Header {
    pub format: u32,
    pub duel_id: String,
    /// The player's install (see `log::Telemetry`); empty for self-play.
    pub player_id: String,
    /// UTC, RFC 3339.
    pub started_at: String,
    pub app: AppInfo,
    /// `story`, `rogue`, `free`, `selfplay`.
    pub mode: String,
    /// 0 for a new duel; 1, 2, ... each time a save resumed it.
    #[serde(default)]
    pub segment: u32,
    pub seats: [Seat; 2],
    #[serde(default)]
    pub rogue: Option<RogueInfo>,
    pub decks: [DeckInfo; 2],
    /// Each seat's Rogue Mode sigils and curses in the duel, by script id
    /// (a curse's amplified version ends in `+`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sigils: Vec<Vec<String>>,
    pub seed: u64,
    pub first_player: PlayerId,
    pub starting_lp: [i32; 2],
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AppInfo {
    pub version: String,
    #[serde(default)]
    pub commit: Option<String>,
}

impl AppInfo {
    /// This build.
    pub fn current() -> Self {
        Self {
            version: env!("CARGO_PKG_VERSION").to_string(),
            commit: option_env!("DUEL_GIT_COMMIT").filter(|c| !c.is_empty()).map(str::to_string),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SeatKind {
    Human,
    Ai,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Seat {
    pub name: String,
    pub kind: SeatKind,
    /// The AI's rule file (its name) and a hash of its contents, so logs
    /// from different rule versions can be told apart.
    #[serde(default)]
    pub ai_rules: Option<String>,
    #[serde(default)]
    pub ai_rules_hash: Option<String>,
}

impl Seat {
    pub fn human(name: impl Into<String>) -> Self {
        Self { name: name.into(), kind: SeatKind::Human, ai_rules: None, ai_rules_hash: None }
    }
    /// An AI seat playing the rules in `rules_file` (whose text is `rules`).
    pub fn ai(name: impl Into<String>, rules_file: &str, rules: &str) -> Self {
        Self {
            name: name.into(),
            kind: SeatKind::Ai,
            ai_rules: Some(rules_file.to_string()),
            ai_rules_hash: Some(short_hash(rules.as_bytes())),
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct RogueInfo {
    pub round: u32,
    pub opponent: String,
    /// The human's sigils, described.
    #[serde(default)]
    pub boosts: Vec<String>,
    /// The run's id ([`RunRecord`]); empty in logs from before it was kept.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub run_id: String,
    /// The duelist or Duel Spirit it is played as.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub character: Option<String>,
    #[serde(default)]
    pub challenge: u32,
    #[serde(default)]
    pub shadow: bool,
    /// The sigils, spares, buffs and groups it is fought with.
    #[serde(default)]
    pub build: crate::rogue::Build,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct DeckInfo {
    pub main: Vec<CardEntry>,
    pub extra: Vec<CardEntry>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CardEntry {
    pub id: CardId,
    pub name: String,
}

impl Header {
    /// A header for `duel` as it starts (or resumes): decks, seed and LP
    /// come from the duel itself.
    pub fn new(duel: &Duel, duel_id: String, player_id: String, mode: &str, seats: [Seat; 2]) -> Self {
        let rec = duel.record();
        let entries = |ids: &[CardId]| {
            ids.iter().map(|&id| CardEntry { id, name: describe::name(duel, id) }).collect::<Vec<_>>()
        };
        let decks = [0, 1].map(|p| DeckInfo { main: entries(&rec.decks[p]), extra: entries(&rec.cfg.extra[p]) });
        Self {
            format: FORMAT,
            duel_id,
            player_id,
            started_at: utc_now(),
            app: AppInfo::current(),
            mode: mode.to_string(),
            segment: 0,
            seats,
            rogue: None,
            decks,
            sigils: if rec.cfg.sigils.iter().all(Vec::is_empty) {
                Vec::new()
            } else {
                rec.cfg.sigils.iter().map(|l| l.iter().map(|s| s.id.clone()).collect()).collect()
            },
            seed: rec.cfg.seed,
            first_player: rec.cfg.first_player,
            starting_lp: rec.cfg.starting_lp.unwrap_or([STARTING_LP; 2]),
        }
    }
}

/// Who chose a step's action.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Actor {
    Ai,
    Human,
    /// The game itself: moving through a phase with nothing to do, or
    /// passing a chain the human skips.
    Auto,
    /// A scenario script.
    Script,
}

/// One action and its consequences.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StepLine {
    /// 0, 1, 2, ... through the duel (across segments).
    pub n: u32,
    pub turn: u32,
    pub phase: String,
    /// The player who was asked.
    pub player: PlayerId,
    pub actor: Actor,
    /// What was asked: `Idle`, `Window (chain)`, ...
    pub prompt: String,
    /// Every legal action, readable; `chosen` indexes it.
    pub legal: Vec<String>,
    pub chosen: Option<usize>,
    /// The action, readable and as the engine takes it.
    pub action: String,
    pub raw: Action,
    /// Why the AI chose it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub decision: Option<Decision>,
    pub before: Snapshot,
    pub after: Snapshot,
    /// What happened, one line each.
    pub events: Vec<String>,
    /// Milliseconds since the previous step (thinking and animation time).
    pub ms: u64,
    /// When it was taken: UTC, RFC 3339 to the millisecond. Missing in logs
    /// from before it was recorded.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub at: Option<String>,
    /// Where the time went, for finding slowdowns (see [`Slowdowns`]).
    /// Missing in logs from before it was recorded.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timing: Option<StepTiming>,
}

/// How long the parts of a step took, in milliseconds. Unlike
/// [`StepLine::ms`], none of it is the player thinking or animations
/// playing: a big number is the game holding things up.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct StepTiming {
    /// The AI choosing the action (with its trace); none for a person.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub think_ms: Option<u64>,
    /// The engine applying it.
    pub apply_ms: u64,
    /// Writing it to the log.
    pub log_ms: u64,
    /// The longest the game's duel loop was held up since the previous step
    /// (its tick came this late): the screen was frozen that long, whatever
    /// froze it. None where nothing measures it (self-play).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stall_ms: Option<u64>,
}

/// How the duel ended.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ResultLine {
    /// `None`: a draw.
    pub winner: Option<PlayerId>,
    /// `LifePoints`, `DeckOut`, `Surrender`, ... (`Draw` for a draw).
    pub reason: String,
    pub turns: u32,
    pub steps: u32,
    pub lp: [i32; 2],
    /// Milliseconds from the first header to the end (this session only,
    /// for a resumed duel).
    pub duration_ms: u64,
}

/// Write `<log>.html` (the viewer with the log in it) next to a log file.
pub fn write_duel_page(log: &Path) -> std::io::Result<PathBuf> {
    let lines = parse(&std::fs::read_to_string(log)?);
    let page = html_path(log);
    std::fs::write(&page, viewer_page(&serde_json::json!({ "kind": "duel", "lines": lines })))?;
    Ok(page)
}

fn html_path(log: &Path) -> PathBuf {
    let name = log.file_name().and_then(|n| n.to_str()).unwrap_or("duel");
    let stem = name.strip_suffix(".jsonl").unwrap_or(name);
    log.with_file_name(format!("{stem}.html"))
}

/// The `.jsonl` logs in `dir` (sent or not), sorted.
pub fn log_files(dir: &Path) -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = std::fs::read_dir(dir)
        .map(|rd| rd.flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "jsonl")).collect())
        .unwrap_or_default();
    v.sort();
    v
}

/// A page for every log in `dir` and `dir/summary.html` linking them.
/// Returns the summary page and the totals.
pub fn write_folder_pages(dir: &Path) -> std::io::Result<(PathBuf, Summary)> {
    let mut logs = Vec::new();
    for f in log_files(dir) {
        let page = write_duel_page(&f)?;
        let href = page.file_name().and_then(|n| n.to_str()).map(str::to_string);
        logs.push((parse(&std::fs::read_to_string(&f)?), href));
    }
    let summary = Summary::of(logs.iter().map(|(l, h)| (l.as_slice(), h.clone())));
    let page = dir.join("summary.html");
    std::fs::write(&page, viewer_page(&serde_json::json!({ "kind": "summary", "summary": summary })))?;
    Ok((page, summary))
}

/// Play `duel` to the end (or `max_steps`), each seat choosing with its
/// agent, recording every step in `rec` (if any). Returns the steps taken.
pub fn play(duel: &mut Duel, agents: &mut [&mut dyn Agent; 2], mut rec: Option<&mut Recorder>, max_steps: usize) -> usize {
    let mut n = 0;
    while !duel.is_over() && n < max_steps {
        let legal = duel.legal_actions();
        if legal.is_empty() {
            break;
        }
        let seat = duel.prompt().player;
        let thinking = crate::plat::time::Instant::now();
        let (action, decision) = if rec.is_some() {
            agents[seat].choose_traced(duel, &legal)
        } else {
            (agents[seat].choose(duel, &legal), None)
        };
        let think = thinking.elapsed();
        let pending = rec.as_deref().map(|r| r.before(duel, &action, Actor::Ai, decision).thought(think));
        let Ok(events) = duel.apply(action) else { break };
        if let (Some(r), Some(p)) = (rec.as_deref_mut(), pending) {
            r.after(p, duel, &events);
        }
        n += 1;
    }
    if let Some(r) = rec {
        r.finish(duel);
    }
    n
}

/// Lines of a log file's text (blank and unreadable lines are skipped).
pub fn parse(text: &str) -> Vec<Line> {
    text.lines().filter(|l| !l.trim().is_empty()).filter_map(|l| serde_json::from_str(l).ok()).collect()
}

/// A new random duel id (32 hex digits).
pub fn new_id() -> String {
    format!("{:032x}", rand::random::<u128>())
}

/// A short stable hash (FNV-1a, 64 bit, hex) for telling rule files and
/// decks apart.
pub fn short_hash(bytes: &[u8]) -> String {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for &b in bytes {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    format!("{h:016x}")
}

/// Now, UTC, to the millisecond: `2026-12-15T10:42:07.318Z`.
pub fn utc_now_ms() -> String {
    let d = crate::plat::time::SystemTime::now().duration_since(crate::plat::time::UNIX_EPOCH).unwrap_or_default();
    let s = utc_from_unix(d.as_secs());
    format!("{}.{:03}Z", s.trim_end_matches('Z'), d.subsec_millis())
}

/// Now, UTC, as `2026-12-15T10:42:07Z`.
pub fn utc_now() -> String {
    let secs = crate::plat::time::SystemTime::now()
        .duration_since(crate::plat::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    utc_from_unix(secs)
}

/// A Unix time as an RFC 3339 UTC date and time.
pub fn utc_from_unix(secs: u64) -> String {
    let days = (secs / 86_400) as i64;
    let rem = secs % 86_400;
    // Howard Hinnant's civil_from_days.
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!("{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z", rem / 3600, rem / 60 % 60, rem % 60)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates_and_hashes() {
        assert_eq!(utc_from_unix(0), "1970-01-01T00:00:00Z");
        assert_eq!(utc_from_unix(1_798_000_000), "2026-12-23T04:26:40Z");
        assert_eq!(short_hash(b"abc"), short_hash(b"abc"));
        assert_ne!(short_hash(b"abc"), short_hash(b"abd"));
        assert_eq!(new_id().len(), 32);
    }
}
