//! Slowdowns across many duel logs, with nothing that says whose: where the
//! game held things up (the AI thinking, the engine, writing the log, the
//! screen freezing), grouped into hotspots.
//!
//! Steps logged with a [`StepTiming`] are judged by it. Older steps only
//! have [`StepLine::ms`], which includes the player thinking and the
//! animations: there only the AI's and the game's own steps count, and only
//! when far slower than animations take (`wall`).
//!
//! Nothing here names a player or a duel: no player id, duel id, deck or
//! hand; a person as the opponent is "a person"; times are to the hour.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use super::{Actor, Line, SeatKind, StepLine, StepTiming};

/// How slow (milliseconds) counts as a slowdown, by what was slow.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Thresholds {
    pub think: u64,
    pub apply: u64,
    pub log: u64,
    pub stall: u64,
    /// An AI or automatic step of an older log, from the step before it.
    pub wall: u64,
}

impl Default for Thresholds {
    fn default() -> Self {
        Self { think: 1000, apply: 250, log: 250, stall: 1000, wall: 5000 }
    }
}

/// One slow step.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SlowStep {
    /// `think`, `apply`, `log`, `stall` or `wall`.
    pub kind: String,
    pub ms: u64,
    /// The hotspot it belongs to.
    pub what: String,
    /// The hour it happened (UTC, `2026-12-18T10Z`); none in older logs.
    pub hour: Option<String>,
    pub app_version: String,
    pub mode: String,
    /// The opponent: a Rogue duelist's or the AI's name, or "a person".
    pub opponent: String,
    pub actor: Actor,
    pub turn: u32,
    pub phase: String,
    pub prompt: String,
    pub action: String,
    /// How many actions were legal (a declaration of a card name: thousands).
    pub legal: usize,
    pub timing: Option<StepTiming>,
}

/// Slow steps that look alike: the same kind of slowness at the same kind
/// of prompt and action.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Hotspot {
    pub what: String,
    pub kind: String,
    pub count: usize,
    /// In how many duels.
    pub duels: usize,
    pub max_ms: u64,
    pub median_ms: u64,
    pub total_ms: u64,
    pub app_versions: Vec<String>,
    pub first_hour: Option<String>,
    pub last_hour: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Slowdowns {
    pub duels: usize,
    pub steps: usize,
    /// Steps with a [`StepTiming`] (the rest are judged by `wall` only).
    pub timed_steps: usize,
    pub thresholds: Thresholds,
    /// Worst first (by the time they cost altogether).
    pub hotspots: Vec<Hotspot>,
    /// The slowest steps, slowest first (at most `limit`).
    pub slowest: Vec<SlowStep>,
}

impl Slowdowns {
    /// The slowdowns in `logs` (each a log's lines), keeping the `limit`
    /// slowest steps.
    pub fn of<'a>(logs: impl IntoIterator<Item = &'a [Line]>, t: Thresholds, limit: usize) -> Self {
        let mut out = Slowdowns { thresholds: t, ..Default::default() };
        let mut found: Vec<(usize, SlowStep)> = Vec::new();
        for (duel, lines) in logs.into_iter().enumerate() {
            let Some(Line::Header(h)) = lines.first() else { continue };
            out.duels += 1;
            let human = h.seats.iter().position(|s| s.kind == SeatKind::Human);
            let opp = &h.seats[human.map_or(1, |p| 1 - p)];
            let opponent = if opp.kind == SeatKind::Human { "a person".to_string() } else { opp.name.clone() };
            let app_version = match &h.app.commit {
                Some(c) => format!("{}@{c}", h.app.version),
                None => h.app.version.clone(),
            };
            for line in lines {
                let Line::Step(s) = line else { continue };
                out.steps += 1;
                if s.timing.is_some() {
                    out.timed_steps += 1;
                }
                for (kind, ms) in slow_parts(s, &t) {
                    let what = format!("{kind} · {} · {}", prompt_kind(&s.prompt), action_kind(&s.action));
                    found.push((
                        duel,
                        SlowStep {
                            kind: kind.into(),
                            ms,
                            what,
                            hour: s.at.as_deref().and_then(hour),
                            app_version: app_version.clone(),
                            mode: h.mode.clone(),
                            opponent: opponent.clone(),
                            actor: s.actor,
                            turn: s.turn,
                            phase: s.phase.clone(),
                            prompt: plain(&s.prompt),
                            action: plain(&s.action),
                            legal: s.legal.len(),
                            timing: s.timing,
                        },
                    ));
                }
            }
        }
        let mut groups: BTreeMap<&str, Vec<&(usize, SlowStep)>> = BTreeMap::new();
        for f in &found {
            groups.entry(f.1.what.as_str()).or_default().push(f);
        }
        out.hotspots = groups
            .into_iter()
            .map(|(what, steps)| {
                let mut ms: Vec<u64> = steps.iter().map(|(_, s)| s.ms).collect();
                ms.sort_unstable();
                let hours: BTreeSet<&String> = steps.iter().filter_map(|(_, s)| s.hour.as_ref()).collect();
                Hotspot {
                    what: what.to_string(),
                    kind: steps[0].1.kind.clone(),
                    count: steps.len(),
                    duels: steps.iter().map(|(d, _)| d).collect::<BTreeSet<_>>().len(),
                    max_ms: ms[ms.len() - 1],
                    median_ms: ms[ms.len() / 2],
                    total_ms: ms.iter().sum(),
                    app_versions: steps.iter().map(|(_, s)| s.app_version.clone()).collect::<BTreeSet<_>>().into_iter().collect(),
                    first_hour: hours.first().map(|h| (*h).clone()),
                    last_hour: hours.last().map(|h| (*h).clone()),
                }
            })
            .collect();
        out.hotspots.sort_by(|a, b| b.total_ms.cmp(&a.total_ms).then_with(|| a.what.cmp(&b.what)));
        found.sort_by(|a, b| b.1.ms.cmp(&a.1.ms));
        out.slowest = found.into_iter().take(limit).map(|(_, s)| s).collect();
        out
    }
}

/// What about step `s` was slow, and how slow.
fn slow_parts(s: &StepLine, t: &Thresholds) -> Vec<(&'static str, u64)> {
    let Some(tm) = &s.timing else {
        // An older log: only the step's wall time, which for the human is
        // mostly their thinking.
        return if s.actor != Actor::Human && s.ms >= t.wall { vec![("wall", s.ms)] } else { Vec::new() };
    };
    let parts = [
        ("think", tm.think_ms.unwrap_or(0), t.think),
        ("apply", tm.apply_ms, t.apply),
        ("log", tm.log_ms, t.log),
        ("stall", tm.stall_ms.unwrap_or(0), t.stall),
    ];
    parts.into_iter().filter(|&(_, ms, min)| ms >= min).map(|(k, ms, _)| (k, ms)).collect()
}

/// `2026-12-18T10:42:07.318Z` -> `2026-12-18T10Z`.
fn hour(at: &str) -> Option<String> {
    (at.len() >= 13).then(|| format!("{}Z", &at[..13]))
}

/// Text with card references made plain: `attack p0 monster 2 (Neo the
/// Magic Swordsman) -> directly` -> `attack Neo the Magic Swordsman ->
/// directly`.
fn plain(text: &str) -> String {
    const PLACES: [&str; 10] = ["hand", "monster", "spell/trap", "GY", "deck", "field", "zone", "banished", "extra", "sigil"];
    let tokens: Vec<&str> = text.split(' ').collect();
    let mut out: Vec<String> = Vec::new();
    let mut i = 0;
    while i < tokens.len() {
        let t = tokens[i].trim_start_matches('(');
        // `p0 monster 2`, `p1 field zone 0`.
        if matches!(t, "p0" | "p1") && tokens.get(i + 1).is_some_and(|n| PLACES.contains(n)) {
            i += 1;
            while i < tokens.len() && PLACES.contains(&tokens[i]) {
                i += 1;
            }
            if i < tokens.len() && tokens[i].trim_end_matches(')').chars().all(|c| c.is_ascii_digit()) {
                i += 1;
            }
            continue;
        }
        out.push(tokens[i].replace(['(', ')'], ""));
        i += 1;
    }
    out.into_iter().filter(|t| !t.is_empty()).collect::<Vec<_>>().join(" ")
}

/// A prompt, alike for alike: `Declare Great Phantom Thief #0` ->
/// `Declare Great Phantom Thief`; a response window by what opened it.
fn prompt_kind(prompt: &str) -> String {
    let p = plain(prompt);
    if let Some(cause) = p.strip_prefix("Window ") {
        // `Window attack X -> directly`: what kind of thing opened it.
        let first = cause.split(' ').next().unwrap_or("");
        return format!("Window {first}").trim().to_string();
    }
    match p.rsplit_once(" #") {
        Some((head, n)) if n.chars().all(|c| c.is_ascii_digit()) => head.to_string(),
        _ => p,
    }
}

/// An action, alike for alike: what is done and to which card, not the
/// value declared or the target.
fn action_kind(action: &str) -> String {
    let a = plain(action);
    for kind in ["declare", "pick", "call", "choose", "toss again", "keep the toss"] {
        if a.starts_with(kind) {
            return kind.to_string();
        }
    }
    // `attack Neo the Magic Swordsman -> directly` -> `attack`.
    if a.starts_with("attack") {
        return "attack".into();
    }
    a.split(" -> ").next().unwrap_or(&a).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn card_references_are_made_plain() {
        assert_eq!(plain("attack p0 monster 2 (Neo the Magic Swordsman) -> directly"), "attack Neo the Magic Swordsman -> directly");
        assert_eq!(plain("activate p1 spell/trap 0 (Robbin' Goblin)"), "activate Robbin' Goblin");
        assert_eq!(prompt_kind("Declare Great Phantom Thief #0"), "Declare Great Phantom Thief");
        assert_eq!(prompt_kind("Window (attack p0 monster 1 (Obnoxious Celtic Guard) -> p1 monster 3 (Great Phantom Thief))"), "Window attack");
        assert_eq!(action_kind("declare Sand Stone"), "declare");
        assert_eq!(action_kind("activate Dark Hole (p0 hand 1)"), "activate Dark Hole");
        assert_eq!(hour("2026-12-18T10:42:07.318Z").as_deref(), Some("2026-12-18T10Z"));
    }
}
