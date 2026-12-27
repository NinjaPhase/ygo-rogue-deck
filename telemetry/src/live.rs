//! Duels as they are played. Each is held in memory while it goes on:
//!
//! - the game sends one ([`send`], `duel_core::log::live`): its app token, then
//!   the log's lines, one a message. A connection made again sends them all
//!   again; what is here already is skipped.
//! - the dashboard watches them ([`watch`]): `{"token": "..."}` for the list
//!   of them, with `"duel": "<id>"` for that one's lines.
//!
//! One that is over is stored at once (its whole log comes by `POST` too, and
//! may not: a page can be closed). One that goes quiet is stored as far as it
//! got, as unfinished.

use std::collections::HashMap;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering::Relaxed};
use std::time::{Duration, Instant};

use axum::extract::State;
use axum::extract::ws::{CloseFrame, Message, Utf8Bytes, WebSocket, WebSocketUpgrade};
use axum::http::StatusCode;
use axum::response::Response;
use duel_core::log::wire::{CLOSE_BUSY, CLOSE_REFUSED, CLOSE_REPLACED, CLOSE_TOKEN, OK};
use duel_core::log::{self, Header, Line, SeatKind};
use serde::Serialize;
use tokio::sync::broadcast;
use tokio::time::timeout;

use crate::{Caller, Limiter, Shared, db, error, unix_now, valid_id, who};

/// The most duels at once, bytes of one, and bytes of all.
const DUELS: usize = 100;
const DUEL_BYTES: usize = 4 * 1024 * 1024;
const ALL_BYTES: usize = 64 * 1024 * 1024;
/// The most one message may be. A line is 2 KB; a header, with both decks, 10.
const MESSAGE: usize = 256 * 1024;
/// Connections taken from games a minute, and people watching at once.
const CONNECTS: u32 = 60;
const WATCHERS: usize = 20;
/// How long the token may take to come.
const HELLO: Duration = Duration::from_secs(5);
/// A game sends something every 20 seconds: with nothing for this long, the
/// player is away.
const AWAY: Duration = Duration::from_secs(60);
/// Away for this long, the duel is stored unfinished.
const QUIET: Duration = Duration::from_secs(600);
/// One that is over is shown for this long.
const SHOWN: Duration = Duration::from_secs(60);

struct Room {
    header: Header,
    lines: Vec<Utf8Bytes>,
    bytes: usize,
    turn: u32,
    lp: [i32; 2],
    action: String,
    /// The connection sending it.
    from: Option<u64>,
    /// When anything last came, and a line (Unix seconds).
    heard: Instant,
    played_at: u64,
    over: bool,
    news: broadcast::Sender<News>,
}

/// What those watching a duel are told.
#[derive(Debug, Clone)]
enum News {
    Line(Utf8Bytes),
    /// It went another way after this many lines (a save loaded again).
    Back(usize),
}

pub struct Live {
    rooms: Mutex<HashMap<String, Room>>,
    connects: Limiter,
    next: AtomicU64,
    watchers: AtomicUsize,
}

impl Default for Live {
    fn default() -> Self {
        Self { rooms: Mutex::default(), connects: Limiter::new(CONNECTS), next: AtomicU64::new(1), watchers: AtomicUsize::new(0) }
    }
}

/// One duel in the list.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Listed {
    pub duel_id: String,
    pub player: String,
    pub mode: String,
    pub character: Option<String>,
    pub opponent: String,
    pub round: Option<u32>,
    pub shadow: bool,
    pub version: String,
    pub started_at: String,
    /// The human's seat; LP are by seat.
    pub seat: usize,
    pub turn: u32,
    pub lp: [i32; 2],
    pub action: String,
    /// When the last line came (Unix seconds).
    pub played_at: u64,
    pub state: &'static str,
}

impl Room {
    fn new(header: Header) -> Self {
        Self {
            lp: header.starting_lp,
            header,
            lines: Vec::new(),
            bytes: 0,
            turn: 0,
            action: String::new(),
            from: None,
            heard: Instant::now(),
            played_at: unix_now(),
            over: false,
            news: broadcast::channel(256).0,
        }
    }

    fn state(&self) -> &'static str {
        match () {
            _ if self.over => "over",
            _ if self.from.is_none() || self.heard.elapsed() > AWAY => "away",
            _ => "playing",
        }
    }

    fn listed(&self) -> Listed {
        let h = &self.header;
        let seat = h.seats.iter().position(|s| s.kind == SeatKind::Human).unwrap_or(0);
        Listed {
            duel_id: h.duel_id.clone(),
            player: h.player_id.chars().take(8).collect(),
            mode: h.mode.clone(),
            character: h.rogue.as_ref().and_then(|r| r.character.clone()),
            opponent: h.seats[1 - seat].name.clone(),
            round: h.rogue.as_ref().map(|r| r.round),
            shadow: h.rogue.as_ref().is_some_and(|r| r.shadow),
            version: h.app.version.clone(),
            started_at: h.started_at.clone(),
            seat,
            turn: self.turn,
            lp: self.lp,
            action: self.action.clone(),
            played_at: self.played_at,
            state: self.state(),
        }
    }

    /// Line `at` is `text`. Whether it was new.
    fn put(&mut self, at: usize, text: Utf8Bytes, line: &Line) -> bool {
        self.heard = Instant::now();
        if self.lines.get(at) == Some(&text) {
            return false;
        }
        if at < self.lines.len() {
            self.bytes -= self.lines.drain(at..).map(|l| l.len()).sum::<usize>();
            self.over = false;
            let _ = self.news.send(News::Back(at));
        }
        match line {
            Line::Header(_) => {}
            Line::Step(s) => {
                (self.turn, self.action) = (s.turn, s.action.clone());
                self.lp = [0, 1].map(|p| s.after.players[p].lp);
            }
            Line::Result(r) => (self.over, self.lp) = (true, r.lp),
        }
        self.bytes += text.len();
        self.played_at = unix_now();
        self.lines.push(text.clone());
        let _ = self.news.send(News::Line(text));
        true
    }

    fn text(&self) -> String {
        self.lines.iter().flat_map(|l| [l.as_str(), "\n"]).collect()
    }
}

/// Why a line isn't taken: the code to close with, and what to say.
type No = (u16, &'static str);

impl Live {
    fn rooms(&self) -> std::sync::MutexGuard<'_, HashMap<String, Room>> {
        self.rooms.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// The duels being played, the latest begun first.
    pub fn list(&self) -> Vec<Listed> {
        let mut v: Vec<_> = self.rooms().values().map(Room::listed).collect();
        v.sort_by(|a, b| b.started_at.cmp(&a.started_at).then_with(|| a.duel_id.cmp(&b.duel_id)));
        v
    }

    /// Connection `me` begins `header`'s duel, or comes back to it. It is
    /// the only one that player sends.
    fn enter(&self, me: u64, header: Header) -> Result<(), No> {
        let mut rooms = self.rooms();
        if let Some(r) = rooms.get(&header.duel_id) {
            if !r.header.player_id.eq_ignore_ascii_case(&header.player_id) {
                return Err((CLOSE_REFUSED, "another player's duel"));
            }
        } else if rooms.len() >= DUELS {
            return Err((CLOSE_BUSY, "too many duels"));
        }
        for r in rooms.values_mut().filter(|r| r.header.player_id.eq_ignore_ascii_case(&header.player_id)) {
            r.from = None;
        }
        let r = rooms.entry(header.duel_id.clone()).or_insert_with(|| Room::new(header));
        (r.from, r.heard) = (Some(me), Instant::now());
        Ok(())
    }

    /// Line `at` of `duel`, from connection `me`. The whole log, if that was
    /// its end.
    fn line(&self, me: u64, duel: &str, at: usize, text: Utf8Bytes, line: &Line) -> Result<Option<String>, No> {
        let mut rooms = self.rooms();
        let all: usize = rooms.values().map(|r| r.bytes).sum();
        let r = rooms.get_mut(duel).filter(|r| r.from == Some(me)).ok_or((CLOSE_REPLACED, "sent from elsewhere"))?;
        if r.bytes + text.len() > DUEL_BYTES {
            return Err((CLOSE_REFUSED, "too long"));
        }
        if all + text.len() > ALL_BYTES {
            return Err((CLOSE_BUSY, "too much at once"));
        }
        Ok((r.put(at, text, line) && r.over).then(|| r.text()))
    }

    /// Connection `me` still lives. Whether it is still the one sending.
    fn beat(&self, me: u64, duel: &str) -> bool {
        match self.rooms().get_mut(duel).filter(|r| r.from == Some(me)) {
            Some(r) => {
                r.heard = Instant::now();
                true
            }
            None => false,
        }
    }

    fn leave(&self, me: u64, duel: &str) {
        if let Some(r) = self.rooms().get_mut(duel).filter(|r| r.from == Some(me)) {
            r.from = None;
        }
    }

    /// `player`'s `duel` came whole.
    pub fn finished(&self, duel: &str, player: &str) {
        if let Some(r) = self.rooms().get_mut(duel).filter(|r| r.header.player_id.eq_ignore_ascii_case(player)) {
            r.over = true;
        }
    }

    /// Take out the duels that are over or have been quiet for `quiet`.
    /// Returns the logs of those that never finished.
    pub fn tidy(&self, quiet: Duration) -> Vec<String> {
        let mut left = Vec::new();
        self.rooms().retain(|_, r| {
            let age = r.heard.elapsed();
            if r.over {
                return age < SHOWN;
            }
            if age >= quiet {
                left.push(r.text());
            }
            age < quiet
        });
        left
    }

    /// How many lines of `duel` there are.
    #[cfg(test)]
    pub(crate) fn lines(&self, duel: &str) -> usize {
        self.rooms().get(duel).map_or(0, |r| r.lines.len())
    }

    fn known(&self, duel: &str) -> Option<(Vec<Utf8Bytes>, broadcast::Receiver<News>)> {
        self.rooms().get(duel).map(|r| (r.lines.clone(), r.news.subscribe()))
    }

    fn state_of(&self, duel: &str) -> Option<&'static str> {
        self.rooms().get(duel).map(Room::state)
    }
}

/// Store the log `text` (see [`db::keep`]).
pub async fn store(st: &Shared, text: String) {
    let st = st.clone();
    let done = tokio::task::spawn_blocking(move || {
        let i = db::check(&text)?;
        db::keep(&st.db.lock().expect("db"), &i, &text, &log::utc_now()).map_err(|e| e.to_string())
    });
    match done.await {
        Ok(Ok(_)) => {}
        Ok(Err(e)) => eprintln!("duel_telemetry: storing a live duel: {e}"),
        Err(e) => eprintln!("duel_telemetry: storing a live duel: {e}"),
    }
}

/// Take out what is over or gone quiet, for as long as the server runs.
pub async fn sweep(st: Shared) {
    loop {
        tokio::time::sleep(Duration::from_secs(15)).await;
        for text in st.live.tidy(QUIET) {
            store(&st, text).await;
        }
    }
}

/// The server is stopping: store all there is.
pub async fn close(st: &Shared) {
    for text in st.live.tidy(Duration::ZERO) {
        store(st, text).await;
    }
}

async fn bye(mut ws: WebSocket, (code, reason): No) {
    let _ = ws.send(Message::Close(Some(CloseFrame { code, reason: reason.into() }))).await;
    // Until it has read that: closing first could lose it.
    let _ = timeout(HELLO, async { while let Some(Ok(_)) = ws.recv().await {} }).await;
}

/// The next message with text in it; `None`: closed, or nothing in `wait`.
async fn next(ws: &mut WebSocket, wait: Duration) -> Option<Utf8Bytes> {
    timeout(wait, async {
        loop {
            match ws.recv().await?.ok()? {
                Message::Text(t) => return Some(t),
                Message::Close(_) => return None,
                _ => {}
            }
        }
    })
    .await
    .ok()
    .flatten()
}

/// `GET /v1/live/send`: a game sending a duel.
pub async fn send(State(st): State<Shared>, up: WebSocketUpgrade) -> Response {
    if !st.live.connects.take() {
        return error(StatusCode::TOO_MANY_REQUESTS, "too many connections this minute");
    }
    up.max_message_size(MESSAGE).max_frame_size(MESSAGE).on_upgrade(move |mut ws| async move {
        let Some(token) = next(&mut ws, HELLO).await else { return };
        let Some(Caller::App(player)) = who(&st, token.trim()) else {
            return bye(ws, (CLOSE_TOKEN, "not an app token")).await;
        };
        if ws.send(Message::Text(OK.into())).await.is_err() {
            return;
        }
        let me = st.live.next.fetch_add(1, Relaxed);
        let mut duel = None;
        let end = take(&st, &mut ws, me, &player, &mut duel).await;
        if let Some(duel) = &duel {
            st.live.leave(me, duel);
        }
        if let Err(no) = end {
            bye(ws, no).await;
        }
    })
}

/// Take what connection `me` sends of `player`'s duel, until it ends.
async fn take(st: &Shared, ws: &mut WebSocket, me: u64, player: &str, duel: &mut Option<String>) -> Result<(), No> {
    let mut at = 0;
    while let Some(text) = next(ws, AWAY).await {
        if text.is_empty() {
            if duel.as_ref().is_some_and(|d| !st.live.beat(me, d)) {
                return Err((CLOSE_REPLACED, "sent from elsewhere"));
            }
            continue;
        }
        let line: Line = serde_json::from_str(&text).map_err(|_| (CLOSE_REFUSED, "not a log line"))?;
        if let Line::Header(h) = &line {
            if !valid_id(&h.duel_id) || duel.as_ref().is_some_and(|d| *d != h.duel_id) {
                return Err((CLOSE_REFUSED, "not this duel's log"));
            }
            if !h.player_id.eq_ignore_ascii_case(player) {
                return Err((CLOSE_REFUSED, "another player's duel"));
            }
            if duel.is_none() {
                st.live.enter(me, h.clone())?;
                *duel = Some(h.duel_id.clone());
            }
        }
        let Some(id) = duel.as_ref() else { return Err((CLOSE_REFUSED, "the first line is not a header")) };
        if let Some(whole) = st.live.line(me, id, at, text, &line)? {
            store(st, whole).await;
        }
        at += 1;
    }
    Ok(())
}

#[derive(serde::Deserialize)]
struct Ask {
    token: String,
    #[serde(default)]
    duel: Option<String>,
}

/// Counted while it is held.
struct Watching(Shared);

impl Drop for Watching {
    fn drop(&mut self) {
        self.0.live.watchers.fetch_sub(1, Relaxed);
    }
}

/// `GET /v1/live`: someone watching.
pub async fn watch(State(st): State<Shared>, up: WebSocketUpgrade) -> Response {
    if st.live.watchers.fetch_add(1, Relaxed) >= WATCHERS {
        st.live.watchers.fetch_sub(1, Relaxed);
        return error(StatusCode::TOO_MANY_REQUESTS, "too many are watching");
    }
    let counted = Watching(st.clone());
    up.max_message_size(4096).on_upgrade(move |mut ws| async move {
        let _counted = counted;
        let ask = next(&mut ws, HELLO).await.and_then(|t| serde_json::from_str::<Ask>(&t).ok());
        let Some(ask) = ask.filter(|a| who(&st, a.token.trim()) == Some(Caller::Read)) else {
            return bye(ws, (CLOSE_TOKEN, "not the read token")).await;
        };
        match ask.duel {
            Some(duel) => watch_one(&st, ws, &duel).await,
            None => watch_all(&st, ws).await,
        }
    })
}

/// How often those watching are told of what isn't a new line.
const LOOK: Duration = Duration::from_secs(1);
/// As an idle connection may be dropped on the way.
const BEAT: Duration = Duration::from_secs(20);

/// The list, whenever it changes.
async fn watch_all(st: &Shared, mut ws: WebSocket) {
    let (mut told, mut at) = (String::new(), Instant::now());
    let mut look = tokio::time::interval(LOOK);
    loop {
        tokio::select! {
            _ = look.tick() => {
                let now = serde_json::to_string(&serde_json::json!({ "duels": st.live.list() })).unwrap_or_default();
                if now == told && at.elapsed() < BEAT {
                    continue;
                }
                (told, at) = (now.clone(), Instant::now());
                if ws.send(Message::Text(now.into())).await.is_err() {
                    return;
                }
            }
            m = ws.recv() => if !matches!(m, Some(Ok(Message::Text(_) | Message::Ping(_) | Message::Pong(_)))) { return },
        }
    }
}

/// One duel: its lines as they are in the log, and between them
/// `{"live": "back", "to": n}` and `{"live": "playing" | "away" | "over" | "gone"}`.
async fn watch_one(st: &Shared, mut ws: WebSocket, duel: &str) {
    let say = |state: &str| Message::Text(format!("{{\"live\":\"{state}\"}}").into());
    let back = |to: usize| Message::Text(format!("{{\"live\":\"back\",\"to\":{to}}}").into());
    let mut look = tokio::time::interval(LOOK);
    let mut told = "";
    let mut at = Instant::now();
    'all: loop {
        let Some((lines, mut news)) = st.live.known(duel) else {
            let _ = ws.send(say("gone")).await;
            return;
        };
        if ws.send(back(0)).await.is_err() {
            return;
        }
        for l in lines {
            if ws.send(Message::Text(l)).await.is_err() {
                return;
            }
        }
        loop {
            let m = tokio::select! {
                n = news.recv() => match n {
                    Ok(News::Line(l)) => Message::Text(l),
                    Ok(News::Back(to)) => back(to),
                    // Too slow for it: all of it again.
                    Err(broadcast::error::RecvError::Lagged(_)) => continue 'all,
                    Err(broadcast::error::RecvError::Closed) => {
                        let _ = ws.send(say("gone")).await;
                        return;
                    }
                },
                _ = look.tick() => {
                    let now = st.live.state_of(duel).unwrap_or("gone");
                    if now == told && at.elapsed() < BEAT {
                        continue;
                    }
                    (told, at) = (now, Instant::now());
                    say(now)
                }
                m = ws.recv() => match m {
                    Some(Ok(Message::Text(_) | Message::Ping(_) | Message::Pong(_))) => continue,
                    _ => return,
                },
            };
            if ws.send(m).await.is_err() {
                return;
            }
        }
    }
}
