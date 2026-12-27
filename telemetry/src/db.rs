//! The database: one row per duel log, its body kept gzipped; what the
//! dashboard needs of each ([`crate::facts`]); and one row per run.

use std::io::{Read, Write};

use duel_core::log::{self, DuelRow, Line, RunRecord};
use rusqlite::{Connection, OptionalExtension, params};
use serde::Serialize;

use crate::facts::{self, Facts};

const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS duels (
    duel_id       TEXT PRIMARY KEY,
    player_id     TEXT NOT NULL,
    received_at   TEXT NOT NULL,
    started_at    TEXT NOT NULL,
    mode          TEXT NOT NULL,
    opponent      TEXT NOT NULL,
    opponent_kind TEXT NOT NULL,
    rogue_round   INTEGER,
    winner        INTEGER,
    reason        TEXT,
    human_seat    INTEGER,
    turns         INTEGER NOT NULL,
    steps         INTEGER NOT NULL,
    app_version   TEXT NOT NULL,
    deck_hash     TEXT NOT NULL,
    body          BLOB NOT NULL
);
CREATE INDEX IF NOT EXISTS duels_player ON duels(player_id);
CREATE INDEX IF NOT EXISTS duels_opponent ON duels(opponent);
CREATE INDEX IF NOT EXISTS duels_started ON duels(started_at);
CREATE TABLE IF NOT EXISTS facts (
    duel_id TEXT PRIMARY KEY,
    version INTEGER NOT NULL,
    body    TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS runs (
    run_id      TEXT PRIMARY KEY,
    player_id   TEXT NOT NULL,
    received_at TEXT NOT NULL,
    updated_at  TEXT NOT NULL,
    mode        TEXT NOT NULL,
    outcome     TEXT NOT NULL,
    body        TEXT NOT NULL
);
";

/// Gunzip, refusing more than `max` bytes out.
pub fn gunzip(data: &[u8], max: u64) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    flate2::read::GzDecoder::new(data)
        .take(max + 1)
        .read_to_end(&mut out)
        .map_err(|e| format!("bad gzip: {e}"))?;
    if out.len() as u64 > max {
        return Err("log too large".into());
    }
    Ok(out)
}

pub fn gzip(data: &[u8]) -> Vec<u8> {
    let mut enc = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
    let _ = enc.write_all(data);
    enc.finish().unwrap_or_default()
}

pub fn open(path: &str) -> rusqlite::Result<Connection> {
    let c = Connection::open(path)?;
    c.execute_batch("PRAGMA journal_mode = WAL; PRAGMA busy_timeout = 5000;")?;
    c.execute_batch(SCHEMA)?;
    Ok(c)
}

fn put_facts(c: &Connection, duel_id: &str, lines: &[Line], app_version: &str) -> rusqlite::Result<()> {
    let body = facts::of(lines, app_version).and_then(|f| serde_json::to_string(&f).ok()).unwrap_or_default();
    c.execute("INSERT OR REPLACE INTO facts (duel_id, version, body) VALUES (?1, ?2, ?3)", params![duel_id, facts::VERSION, body])?;
    Ok(())
}

/// Work out the facts of the duels that have none, or older ones. Returns
/// how many.
pub fn fill_facts(c: &Connection) -> rusqlite::Result<usize> {
    let mut st = c.prepare("SELECT duel_id FROM duels WHERE duel_id NOT IN (SELECT duel_id FROM facts WHERE version = ?1)")?;
    let ids: Vec<String> = st.query_map([facts::VERSION], |r| r.get(0))?.collect::<Result<_, _>>()?;
    for id in &ids {
        let (body, version): (Vec<u8>, String) =
            c.query_row("SELECT body, app_version FROM duels WHERE duel_id = ?1", [id], |r| Ok((r.get(0)?, r.get(1)?)))?;
        let text = gunzip(&body, crate::MAX_LOG).ok().and_then(|b| String::from_utf8(b).ok()).unwrap_or_default();
        put_facts(c, id, &log::parse(&text), &version)?;
    }
    Ok(ids.len())
}

/// Every duel's facts.
pub fn all_facts(c: &Connection) -> rusqlite::Result<Vec<Facts>> {
    let mut st = c.prepare("SELECT body FROM facts WHERE body != ''")?;
    let rows = st.query_map([], |r| r.get::<_, String>(0))?.collect::<Result<Vec<_>, _>>()?;
    Ok(rows.iter().filter_map(|b| serde_json::from_str(b).ok()).collect())
}

/// Store a run, over what was known of it (not over anything newer, nor
/// another player's). Returns whether it was stored.
pub fn put_run(c: &Connection, r: &RunRecord, received_at: &str) -> rusqlite::Result<bool> {
    let json = |e| rusqlite::Error::ToSqlConversionFailure(Box::new(e));
    let outcome = serde_json::to_value(r.outcome).map_err(json)?;
    let n = c.execute(
        "INSERT INTO runs (run_id, player_id, received_at, updated_at, mode, outcome, body) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
         ON CONFLICT(run_id) DO UPDATE SET received_at = excluded.received_at, updated_at = excluded.updated_at,
            mode = excluded.mode, outcome = excluded.outcome, body = excluded.body
         WHERE runs.player_id = excluded.player_id AND runs.updated_at <= excluded.updated_at",
        params![r.run_id, r.player_id, received_at, r.updated_at, r.mode, outcome.as_str(), serde_json::to_string(r).map_err(json)?],
    )?;
    Ok(n > 0)
}

/// Every run.
pub fn all_runs(c: &Connection) -> rusqlite::Result<Vec<RunRecord>> {
    let mut st = c.prepare("SELECT body FROM runs")?;
    let rows = st.query_map([], |r| r.get::<_, String>(0))?.collect::<Result<Vec<_>, _>>()?;
    Ok(rows.iter().filter_map(|b| serde_json::from_str(b).ok()).collect())
}

/// A received log, checked and with the fields the table indexes.
pub struct Ingest {
    pub row: DuelRow,
    pub opponent_kind: String,
    pub app_version: String,
    pub deck_hash: String,
    pub lines: Vec<Line>,
}

/// Check a log's text: a header with a proper duel id first, and every
/// non-blank line a log line.
pub fn check(text: &str) -> Result<Ingest, String> {
    let mut lines = Vec::new();
    for (i, l) in text.lines().enumerate().filter(|(_, l)| !l.trim().is_empty()) {
        let line: Line = serde_json::from_str(l).map_err(|e| format!("line {}: {e}", i + 1))?;
        lines.push(line);
    }
    let Some(Line::Header(h)) = lines.first() else { return Err("the first line is not a header".into()) };
    if h.duel_id.len() != 32 || !h.duel_id.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err("duel_id is not 32 hex digits".into());
    }
    if h.player_id.len() > 64 {
        return Err("player_id is too long".into());
    }
    let row = DuelRow::of(&lines).ok_or("no header")?;
    let human = row.human;
    let opp_seat = human.map_or(1, |h| 1 - h);
    let opponent_kind = format!("{:?}", h.seats[opp_seat].kind).to_lowercase();
    let deck = &h.decks[human.unwrap_or(0)];
    let mut ids: Vec<u32> = deck.main.iter().chain(&deck.extra).map(|c| c.id).collect();
    ids.sort_unstable();
    let deck_hash = log::short_hash(ids.iter().map(|i| i.to_string()).collect::<Vec<_>>().join(",").as_bytes());
    let app_version = match &h.app.commit {
        Some(c) => format!("{}@{c}", h.app.version),
        None => h.app.version.clone(),
    };
    Ok(Ingest { row, opponent_kind, app_version, deck_hash, lines })
}

/// Store (or replace) a duel. Returns whether it was new.
pub fn upsert(c: &Connection, i: &Ingest, text: &str, received_at: &str) -> rusqlite::Result<bool> {
    let r = &i.row;
    let existed: bool = c
        .query_row("SELECT 1 FROM duels WHERE duel_id = ?1", [&r.duel_id], |_| Ok(()))
        .optional()?
        .is_some();
    c.execute(
        "INSERT INTO duels (duel_id, player_id, received_at, started_at, mode, opponent, opponent_kind, rogue_round,
                            winner, reason, human_seat, turns, steps, app_version, deck_hash, body)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16)
         ON CONFLICT(duel_id) DO UPDATE SET
            player_id = excluded.player_id, received_at = excluded.received_at, started_at = excluded.started_at,
            mode = excluded.mode, opponent = excluded.opponent, opponent_kind = excluded.opponent_kind,
            rogue_round = excluded.rogue_round, winner = excluded.winner, reason = excluded.reason,
            human_seat = excluded.human_seat, turns = excluded.turns, steps = excluded.steps,
            app_version = excluded.app_version, deck_hash = excluded.deck_hash, body = excluded.body",
        params![
            r.duel_id,
            r.player_id,
            received_at,
            r.started_at,
            r.mode,
            r.opponent(),
            i.opponent_kind,
            r.rogue_round,
            r.winner.map(|w| w as i64),
            r.reason,
            r.human.map(|h| h as i64),
            r.turns,
            r.steps,
            i.app_version,
            i.deck_hash,
            gzip(text.as_bytes()),
        ],
    )?;
    put_facts(c, &r.duel_id, &i.lines, &i.app_version)?;
    Ok(!existed)
}

/// Store what came of a duel as it was played: over nothing, or over less of
/// the same player's. Never an unfinished one over a finished one. Returns
/// whether it was stored.
pub fn keep(c: &Connection, i: &Ingest, text: &str, received_at: &str) -> rusqlite::Result<bool> {
    let r = &i.row;
    if r.steps == 0 {
        return Ok(false);
    }
    let there: Option<(String, Option<String>, u32)> = c
        .query_row("SELECT player_id, reason, steps FROM duels WHERE duel_id = ?1", [&r.duel_id], |q| Ok((q.get(0)?, q.get(1)?, q.get(2)?)))
        .optional()?;
    if let Some((player, reason, steps)) = there
        && (!player.eq_ignore_ascii_case(&r.player_id) || reason.is_some() || (r.reason.is_none() && steps > r.steps as u32))
    {
        return Ok(false);
    }
    upsert(c, i, text, received_at)?;
    Ok(true)
}

/// What to list.
#[derive(Debug, Default, Clone, serde::Deserialize)]
pub struct Filter {
    pub player: Option<String>,
    pub opponent: Option<String>,
    pub mode: Option<String>,
    /// `win`, `loss` (for the human), `draw` or `open` (unfinished).
    pub outcome: Option<String>,
    /// Started on or after this (an RFC 3339 prefix, e.g. `2026-12-01`).
    pub since: Option<String>,
    pub limit: Option<u32>,
}

/// One duel in a list.
#[derive(Debug, Clone, Serialize)]
pub struct Listed {
    #[serde(flatten)]
    pub row: DuelRow,
    pub received_at: String,
    pub opponent_kind: String,
    pub app_version: String,
    pub deck_hash: String,
}

fn where_clause(f: &Filter) -> (String, Vec<String>) {
    let mut conds = Vec::new();
    let mut args: Vec<String> = Vec::new();
    let mut add = |sql: &str, v: &Option<String>| {
        if let Some(v) = v.as_ref().filter(|v| !v.is_empty()) {
            args.push(v.clone());
            conds.push(sql.replace('?', &format!("?{}", args.len())));
        }
    };
    add("player_id = ?", &f.player);
    add("opponent = ?", &f.opponent);
    add("mode = ?", &f.mode);
    add("started_at >= ?", &f.since);
    match f.outcome.as_deref() {
        Some("win") => conds.push("winner IS NOT NULL AND winner = human_seat".into()),
        Some("loss") => conds.push("winner IS NOT NULL AND human_seat IS NOT NULL AND winner != human_seat".into()),
        Some("draw") => conds.push("reason = 'Draw'".into()),
        Some("open") => conds.push("reason IS NULL".into()),
        _ => {}
    }
    let sql = if conds.is_empty() { String::new() } else { format!("WHERE {}", conds.join(" AND ")) };
    (sql, args)
}

const COLUMNS: &str = "duel_id, player_id, received_at, started_at, mode, opponent, opponent_kind, rogue_round,
                       winner, reason, human_seat, turns, steps, app_version, deck_hash";

fn listed(r: &rusqlite::Row) -> rusqlite::Result<Listed> {
    let human: Option<i64> = r.get(10)?;
    let opponent: String = r.get(5)?;
    // The seat names are not in the table: the opponent and "You".
    let seats = match human {
        Some(0) => ["You".to_string(), opponent],
        Some(_) => [opponent, "You".to_string()],
        None => ["Seat 0".to_string(), opponent],
    };
    let duel_id: String = r.get(0)?;
    Ok(Listed {
        row: DuelRow {
            href: Some(format!("/duel/{duel_id}")),
            duel_id,
            player_id: r.get(1)?,
            started_at: r.get(3)?,
            mode: r.get(4)?,
            seats,
            human: human.map(|h| h as usize),
            rogue_round: r.get(7)?,
            winner: r.get::<_, Option<i64>>(8)?.map(|w| w as usize),
            reason: r.get(9)?,
            turns: r.get(11)?,
            steps: r.get(12)?,
        },
        received_at: r.get(2)?,
        opponent_kind: r.get(6)?,
        app_version: r.get(13)?,
        deck_hash: r.get(14)?,
    })
}

pub fn list(c: &Connection, f: &Filter) -> rusqlite::Result<Vec<Listed>> {
    let (w, args) = where_clause(f);
    let limit = f.limit.unwrap_or(200).clamp(1, 5000);
    let sql = format!("SELECT {COLUMNS} FROM duels {w} ORDER BY started_at DESC LIMIT {limit}");
    let mut st = c.prepare(&sql)?;
    let rows = st.query_map(rusqlite::params_from_iter(args.iter()), listed)?;
    rows.collect()
}

/// The bodies (gzipped) of the duels a filter picks, newest first.
pub fn bodies(c: &Connection, f: &Filter) -> rusqlite::Result<Vec<(String, Vec<u8>)>> {
    let (w, args) = where_clause(f);
    let limit = f.limit.unwrap_or(500).clamp(1, 2000);
    let sql = format!("SELECT duel_id, body FROM duels {w} ORDER BY started_at DESC LIMIT {limit}");
    let mut st = c.prepare(&sql)?;
    let rows = st.query_map(rusqlite::params_from_iter(args.iter()), |r| Ok((r.get(0)?, r.get(1)?)))?;
    rows.collect()
}

pub fn body(c: &Connection, duel_id: &str) -> rusqlite::Result<Option<Vec<u8>>> {
    c.query_row("SELECT body FROM duels WHERE duel_id = ?1", [duel_id], |r| r.get(0)).optional()
}
