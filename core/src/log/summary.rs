//! What many duel logs add up to: results, and how the AI's rules fared.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::{Actor, Header, Line, ResultLine, SeatKind};

/// One duel, for a list.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DuelRow {
    pub duel_id: String,
    pub player_id: String,
    pub started_at: String,
    pub mode: String,
    pub seats: [String; 2],
    /// The seat of the human (`None`: AI against AI).
    pub human: Option<usize>,
    #[serde(default)]
    pub rogue_round: Option<u32>,
    pub winner: Option<usize>,
    /// `None` while the duel is unfinished.
    pub reason: Option<String>,
    pub turns: u32,
    pub steps: u32,
    /// Where to see it (a file next to the summary, or a server page).
    #[serde(default)]
    pub href: Option<String>,
}

impl DuelRow {
    /// The row for a log, if it has a header.
    pub fn of(lines: &[Line]) -> Option<Self> {
        let h: &Header = lines.iter().find_map(|l| if let Line::Header(h) = l { Some(h) } else { None })?;
        let result: Option<&ResultLine> =
            lines.iter().rev().find_map(|l| if let Line::Result(r) = l { Some(r) } else { None });
        let last_step = lines.iter().rev().find_map(|l| if let Line::Step(s) = l { Some(s) } else { None });
        Some(Self {
            duel_id: h.duel_id.clone(),
            player_id: h.player_id.clone(),
            started_at: h.started_at.clone(),
            mode: h.mode.clone(),
            seats: [h.seats[0].name.clone(), h.seats[1].name.clone()],
            human: h.seats.iter().position(|s| s.kind == SeatKind::Human),
            rogue_round: h.rogue.as_ref().map(|r| r.round),
            winner: result.and_then(|r| r.winner),
            reason: result.map(|r| r.reason.clone()),
            turns: result.map(|r| r.turns).or(last_step.map(|s| s.turn)).unwrap_or(0),
            steps: result.map(|r| r.steps).or(last_step.map(|s| s.n + 1)).unwrap_or(0),
            href: None,
        })
    }

    /// The opponent's name (the AI seat facing the human; seat 1 in
    /// self-play).
    pub fn opponent(&self) -> &str {
        &self.seats[match self.human {
            Some(h) => 1 - h,
            None => 1,
        }]
    }
}

/// How often one AI rule came up.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct RuleStat {
    /// Its place in the rule file (when first seen).
    pub index: usize,
    pub rule: String,
    /// Decisions where it had actions of its kind.
    pub considered: usize,
    /// Decisions it made.
    pub fired: usize,
    /// Condition -> how many actions it ruled out.
    pub rejected_by: BTreeMap<String, usize>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct OpponentStat {
    pub name: String,
    pub duels: usize,
    /// Duels the human won against it.
    pub human_wins: usize,
    pub avg_turns: f64,
}

/// Totals over a set of logs.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Summary {
    pub duels: usize,
    pub finished: usize,
    /// Wins by seat (0, 1).
    pub wins: [usize; 2],
    pub draws: usize,
    /// Duels the human won (of those with a human).
    pub human_wins: usize,
    pub human_duels: usize,
    pub reasons: BTreeMap<String, usize>,
    pub avg_turns: f64,
    /// AI decisions by path: `rules`, `fallback`, `pick`, ...
    pub ai_paths: BTreeMap<String, usize>,
    pub ai_steps: usize,
    pub rules: Vec<RuleStat>,
    /// In fallbacks: the kinds of action no rule took (`summon`, `set
    /// spell/trap`, `activate`, ...) and how often.
    #[serde(default)]
    pub unclaimed: BTreeMap<String, usize>,
    pub opponents: Vec<OpponentStat>,
    /// The duels, newest first.
    pub list: Vec<DuelRow>,
}

impl Summary {
    /// Add up `logs` (each the lines of one file, with where to see it).
    pub fn of<'a>(logs: impl IntoIterator<Item = (&'a [Line], Option<String>)>) -> Self {
        let mut s = Summary::default();
        let mut rules: BTreeMap<String, RuleStat> = BTreeMap::new();
        let mut opps: BTreeMap<String, (usize, usize, u64)> = BTreeMap::new();
        let mut turns_total = 0u64;
        for (lines, href) in logs {
            let Some(mut row) = DuelRow::of(lines) else { continue };
            row.href = href;
            s.duels += 1;
            if let Some(reason) = &row.reason {
                s.finished += 1;
                turns_total += u64::from(row.turns);
                *s.reasons.entry(reason.clone()).or_default() += 1;
                match row.winner {
                    Some(w) => s.wins[w] += 1,
                    None => s.draws += 1,
                }
                if let Some(h) = row.human {
                    s.human_duels += 1;
                    if row.winner == Some(h) {
                        s.human_wins += 1;
                    }
                }
                let o = opps.entry(row.opponent().to_string()).or_default();
                o.0 += 1;
                o.1 += usize::from(row.human.is_some() && row.winner == row.human);
                o.2 += u64::from(row.turns);
            }
            for l in lines {
                let Line::Step(step) = l else { continue };
                if step.actor != Actor::Ai {
                    continue;
                }
                s.ai_steps += 1;
                let Some(d) = &step.decision else { continue };
                *s.ai_paths.entry(d.path.clone()).or_default() += 1;
                for a in &d.unclaimed {
                    *s.unclaimed.entry(action_kind(a)).or_default() += 1;
                }
                for rt in &d.rules {
                    let r = rules
                        .entry(rt.rule.clone())
                        .or_insert_with(|| RuleStat { index: rt.index, rule: rt.rule.clone(), ..Default::default() });
                    r.considered += 1;
                    if d.chosen_rule == Some(rt.index) {
                        r.fired += 1;
                    }
                    for rej in &rt.rejected {
                        *r.rejected_by.entry(rej.cond.clone()).or_default() += 1;
                    }
                }
            }
            s.list.push(row);
        }
        if s.finished > 0 {
            s.avg_turns = turns_total as f64 / s.finished as f64;
        }
        s.rules = rules.into_values().collect();
        s.rules.sort_by_key(|r| r.index);
        s.opponents = opps
            .into_iter()
            .map(|(name, (duels, human_wins, turns))| OpponentStat {
                name,
                duels,
                human_wins,
                avg_turns: turns as f64 / duels.max(1) as f64,
            })
            .collect();
        s.opponents.sort_by(|a, b| b.duels.cmp(&a.duels).then_with(|| a.name.cmp(&b.name)));
        s.list.sort_by(|a, b| b.started_at.cmp(&a.started_at));
        s
    }
}

/// An action's kind: its readable text up to the card (`set spell/trap`,
/// `activate`, `attack`, ...).
fn action_kind(text: &str) -> String {
    for kind in ["set spell/trap", "change position", "flip summon", "summon", "set", "activate", "attack", "battle again"] {
        if text.starts_with(kind) {
            return kind.to_string();
        }
    }
    text.split_whitespace().next().unwrap_or("").to_string()
}
