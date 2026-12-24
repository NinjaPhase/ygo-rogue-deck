//! The duel log server: the game sends finished duels' logs here; the
//! viewer reads them back.
//!
//! Every `/v1` route needs `Authorization: Bearer <token>`, one of:
//! - the **bootstrap** key (built into the game): only `POST /v1/token`,
//!   which trades a player id (a UUID) for an app token;
//! - an **app token**: a JWT the server signed (see [`jwt`]), bound to that
//!   player id, that may only `POST /v1/duels` and `/v1/runs` with logs and
//!   runs of that player.
//!   Nothing is stored for it: changing `JWT_SECRET` ends them all (the
//!   game then asks for a new one);
//! - the **read** token: everything.
//!
//! Duels being played come in over a WebSocket, and are watched over another:
//! see [`live`]. Its token is the first message.
//!
//! The dashboard (every other address, from `web/`) and the viewer's pages (`/logs`,
//! `/duel/{id}`) hold no data: they ask for the read token once (kept in the
//! browser) and fetch from `/v1`.

pub mod analytics;
pub mod db;
pub mod facts;
pub mod jwt;
pub mod live;

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use axum::body::Bytes;
use axum::extract::{DefaultBodyLimit, Path, Query, State};
use axum::http::{HeaderMap, HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use duel_core::log::{self, Summary};
use rusqlite::Connection;
use serde::Serialize;

/// The most a request body may be (gzipped or not).
pub const MAX_BODY: usize = 8 * 1024 * 1024;
/// The most a log may be once unzipped.
pub const MAX_LOG: u64 = 64 * 1024 * 1024;

pub struct Config {
    /// Built into the game: may only get app tokens.
    pub bootstrap_token: String,
    pub read_token: String,
    /// Signs app tokens.
    pub jwt_secret: Vec<u8>,
    /// How long an app token lasts, in seconds.
    pub token_ttl: u64,
    /// Logs accepted per minute (all senders together).
    pub ingest_per_minute: u32,
    /// App tokens handed out per minute.
    pub tokens_per_minute: u32,
}

/// At most `per_minute` things a minute.
struct Limiter {
    per_minute: u32,
    /// Start of the current minute and the things taken in it.
    window: Mutex<(Instant, u32)>,
}

impl Limiter {
    fn new(per_minute: u32) -> Self {
        Self { per_minute, window: Mutex::new((Instant::now(), 0)) }
    }

    fn take(&self) -> bool {
        let mut w = self.window.lock().expect("rate window");
        if w.0.elapsed() >= Duration::from_secs(60) {
            *w = (Instant::now(), 0);
        }
        if w.1 >= self.per_minute {
            return false;
        }
        w.1 += 1;
        true
    }
}

pub struct AppState {
    cfg: Config,
    db: Mutex<Connection>,
    ingests: Limiter,
    tokens: Limiter,
    pub live: live::Live,
}

pub type Shared = Arc<AppState>;

impl AppState {
    pub fn new(cfg: Config, db: Connection) -> Shared {
        let (ingests, tokens) = (Limiter::new(cfg.ingest_per_minute), Limiter::new(cfg.tokens_per_minute));
        Arc::new(Self { cfg, db: Mutex::new(db), ingests, tokens, live: live::Live::default() })
    }
}

/// Who the bearer token says the caller is.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Caller {
    Read,
    Bootstrap,
    /// An app token's player.
    App(String),
}

fn unix_now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

/// `8-4-4-4-12` hex digits.
pub fn is_uuid(s: &str) -> bool {
    s.len() == 36
        && s.bytes().enumerate().all(|(i, b)| if matches!(i, 8 | 13 | 18 | 23) { b == b'-' } else { b.is_ascii_hexdigit() })
}

/// Equal, taking the same time wherever they differ.
fn same(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    a.iter().zip(b).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

/// Who the request's bearer token says it is, if anyone.
fn caller(state: &AppState, headers: &HeaderMap) -> Option<Caller> {
    let value = headers.get(header::AUTHORIZATION)?.to_str().ok()?;
    who(state, value.strip_prefix("Bearer ").or_else(|| value.strip_prefix("bearer "))?.trim())
}

/// Whose token this is, if anyone's.
fn who(state: &AppState, token: &str) -> Option<Caller> {
    if token.is_empty() {
        return None;
    }
    if same(token.as_bytes(), state.cfg.read_token.as_bytes()) {
        return Some(Caller::Read);
    }
    if same(token.as_bytes(), state.cfg.bootstrap_token.as_bytes()) {
        return Some(Caller::Bootstrap);
    }
    let claims = jwt::verify(&state.cfg.jwt_secret, token, unix_now()).ok()?;
    (claims.scope == jwt::SCOPE_INGEST && is_uuid(&claims.sub)).then_some(Caller::App(claims.sub))
}

fn error(status: StatusCode, msg: impl Into<String>) -> Response {
    #[derive(Serialize)]
    struct E {
        error: String,
    }
    let mut r = (status, Json(E { error: msg.into() })).into_response();
    if status == StatusCode::UNAUTHORIZED {
        r.headers_mut().insert(header::WWW_AUTHENTICATE, HeaderValue::from_static("Bearer"));
    }
    r
}

/// The caller, if it is one of `allowed`.
#[allow(clippy::result_large_err)]
fn allow(state: &AppState, headers: &HeaderMap, allowed: &[fn(&Caller) -> bool]) -> Result<Caller, Response> {
    match caller(state, headers) {
        Some(c) if allowed.iter().any(|f| f(&c)) => Ok(c),
        Some(_) => Err(error(StatusCode::FORBIDDEN, "this token can't do that")),
        None => Err(error(StatusCode::UNAUTHORIZED, "a valid bearer token is needed")),
    }
}

fn reader(c: &Caller) -> bool {
    *c == Caller::Read
}
fn bootstrap(c: &Caller) -> bool {
    *c == Caller::Bootstrap
}
fn app_token(c: &Caller) -> bool {
    matches!(c, Caller::App(_))
}

pub fn app(state: Shared) -> Router {
    Router::new()
        .route("/healthz", get(|| async { "ok" }))
        .route("/logs", get(viewer))
        .route("/duel/{id}", get(viewer))
        .route("/v1/token", post(token))
        .route("/v1/duels", post(ingest).get(list))
        .route("/v1/duels/{id}", get(one))
        .route("/v1/runs", post(run))
        .route("/v1/live", get(live::watch))
        .route(log::wire::ROUTE, get(live::send))
        .route("/v1/analytics", get(numbers))
        .route("/v1/catalog", get(catalog))
        .route("/v1/players/{id}", get(player))
        .route("/v1/stats", get(stats))
        .route("/v1/slowdowns", get(slowdowns))
        .fallback(get(dashboard))
        .layer(DefaultBodyLimit::max(MAX_BODY))
        .with_state(state)
}

include!(concat!(env!("OUT_DIR"), "/web.rs"));

/// The dashboard: its built files (`web/dist`), and its page for every other
/// address, as it has pages of its own (`/groups`, `/cards`).
async fn dashboard(uri: axum::http::Uri) -> Response {
    let path = uri.path().trim_start_matches('/');
    let (kind, body, cache) = match WEB.iter().find(|f| f.0 == path && path != "index.html") {
        // Their names change with what is in them.
        Some((_, kind, body)) => (*kind, *body, "public, max-age=31536000, immutable"),
        None if path.starts_with("v1/") || path.starts_with("assets/") => return error(StatusCode::NOT_FOUND, "no such address"),
        None => {
            let page = WEB.iter().find(|f| f.0 == "index.html").map_or(NO_WEB.as_bytes(), |f| f.2);
            ("text/html; charset=utf-8", page, "no-cache")
        }
    };
    let headers = [
        (header::CONTENT_TYPE, kind),
        (header::CACHE_CONTROL, cache),
        (
            header::CONTENT_SECURITY_POLICY,
            "default-src 'none'; script-src 'self'; style-src 'self' 'unsafe-inline'; font-src 'self'; connect-src 'self'; img-src 'self' data:; form-action 'self'; base-uri 'none'; frame-ancestors 'none'",
        ),
        (header::REFERRER_POLICY, "no-referrer"),
        (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
    ];
    (headers, body).into_response()
}

/// Shown when the server was built without the dashboard.
const NO_WEB: &str = "<!DOCTYPE html><title>YGO dashboard</title><p>This server was built without its dashboard: run <code>npm ci && npm run build</code> in telemetry/web, then build it again. The logs are at <a href=/logs>/logs</a>.";

async fn viewer() -> Response {
    let mut r = axum::response::Html(log::VIEWER_HTML).into_response();
    let h = r.headers_mut();
    h.insert(
        header::CONTENT_SECURITY_POLICY,
        HeaderValue::from_static(
            "default-src 'none'; script-src 'unsafe-inline'; style-src 'unsafe-inline'; connect-src 'self'; img-src 'self'; form-action 'self'; base-uri 'none'; frame-ancestors 'none'",
        ),
    );
    h.insert(header::REFERRER_POLICY, HeaderValue::from_static("no-referrer"));
    h.insert(header::X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff"));
    r
}

#[derive(serde::Deserialize)]
struct TokenRequest {
    player_id: String,
}

#[derive(Serialize)]
struct TokenResponse {
    token: String,
    token_type: &'static str,
    /// Unix seconds.
    expires_at: u64,
}

/// Trade the bootstrap key and a player id for an app token.
async fn token(State(st): State<Shared>, headers: HeaderMap, body: Bytes) -> Response {
    if let Err(r) = allow(&st, &headers, &[bootstrap, reader]) {
        return r;
    }
    let Ok(req) = serde_json::from_slice::<TokenRequest>(&body) else {
        return error(StatusCode::BAD_REQUEST, "expected {\"player_id\": \"<uuid>\"}");
    };
    if !is_uuid(&req.player_id) {
        return error(StatusCode::BAD_REQUEST, "player_id is not a UUID");
    }
    if !st.tokens.take() {
        return error(StatusCode::TOO_MANY_REQUESTS, "too many tokens this minute");
    }
    let now = unix_now();
    let claims = jwt::Claims {
        sub: req.player_id.to_ascii_lowercase(),
        scope: jwt::SCOPE_INGEST.into(),
        iss: jwt::ISSUER.into(),
        iat: now,
        exp: now + st.cfg.token_ttl,
    };
    Json(TokenResponse { token: jwt::sign(&st.cfg.jwt_secret, &claims), token_type: "Bearer", expires_at: claims.exp })
        .into_response()
}

#[derive(Serialize)]
struct Stored {
    duel_id: String,
    new: bool,
}

/// A request's body as text, unzipped.
#[allow(clippy::result_large_err)]
fn text_of(headers: &HeaderMap, body: &Bytes) -> Result<String, Response> {
    let gz = headers
        .get(header::CONTENT_ENCODING)
        .and_then(|v| v.to_str().ok())
        .is_some_and(|v| v.eq_ignore_ascii_case("gzip"))
        || body.starts_with(&[0x1f, 0x8b]);
    let raw = if gz { db::gunzip(body, MAX_LOG).map_err(|e| error(StatusCode::BAD_REQUEST, e))? } else { body.to_vec() };
    String::from_utf8(raw).map_err(|_| error(StatusCode::BAD_REQUEST, "the log is not UTF-8"))
}

/// Store a run's record (see `duel_core::log::RunRecord`).
async fn run(State(st): State<Shared>, headers: HeaderMap, body: Bytes) -> Response {
    let who = match allow(&st, &headers, &[app_token, reader]) {
        Ok(c) => c,
        Err(r) => return r,
    };
    if !st.ingests.take() {
        return error(StatusCode::TOO_MANY_REQUESTS, "too many logs this minute");
    }
    let text = match text_of(&headers, &body) {
        Ok(t) => t,
        Err(r) => return r,
    };
    let r: log::RunRecord = match serde_json::from_str(&text) {
        Ok(r) => r,
        Err(e) => return error(StatusCode::BAD_REQUEST, format!("not a run: {e}")),
    };
    if !valid_id(&r.run_id) || r.player_id.len() > 64 || r.rounds > 100 {
        return error(StatusCode::BAD_REQUEST, "not a run: its ids or rounds are wrong");
    }
    if let Caller::App(player) = &who
        && !r.player_id.eq_ignore_ascii_case(player)
    {
        return error(StatusCode::FORBIDDEN, "this run is another player's");
    }
    let res = db::put_run(&st.db.lock().expect("db"), &r, &log::utc_now());
    match res {
        Ok(stored) => Json(serde_json::json!({ "run_id": r.run_id, "stored": stored })).into_response(),
        Err(e) => error(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    }
}

/// The dashboard's numbers.
async fn numbers(State(st): State<Shared>, headers: HeaderMap, Query(q): Query<analytics::Query>) -> Response {
    if let Err(r) = allow(&st, &headers, &[reader]) {
        return r;
    }
    let st2 = st.clone();
    let res = tokio::task::spawn_blocking(move || {
        let (duels, runs) = {
            let c = st2.db.lock().expect("db");
            (db::all_facts(&c)?, db::all_runs(&c)?)
        };
        Ok::<_, rusqlite::Error>(analytics::report(duels, runs, &q))
    })
    .await;
    match res {
        Ok(Ok(r)) => Json(r).into_response(),
        Ok(Err(e)) => error(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
        Err(e) => error(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    }
}

/// The game's names, texts and colours (see `build.rs`).
async fn catalog(State(st): State<Shared>, headers: HeaderMap) -> Response {
    if let Err(r) = allow(&st, &headers, &[reader]) {
        return r;
    }
    ([(header::CONTENT_TYPE, "application/json")], include_str!(concat!(env!("OUT_DIR"), "/catalog.json"))).into_response()
}

async fn ingest(State(st): State<Shared>, headers: HeaderMap, body: Bytes) -> Response {
    let who = match allow(&st, &headers, &[app_token, reader]) {
        Ok(c) => c,
        Err(r) => return r,
    };
    if !st.ingests.take() {
        return error(StatusCode::TOO_MANY_REQUESTS, "too many logs this minute");
    }
    let text = match text_of(&headers, &body) {
        Ok(t) => t,
        Err(r) => return r,
    };
    let checked = match db::check(&text) {
        Ok(c) => c,
        Err(e) => return error(StatusCode::BAD_REQUEST, e),
    };
    // An app token sends only its own player's duels.
    if let Caller::App(player) = &who
        && !checked.row.player_id.eq_ignore_ascii_case(player)
    {
        return error(StatusCode::FORBIDDEN, "this log is another player's");
    }
    let duel_id = checked.row.duel_id.clone();
    st.live.finished(&duel_id, &checked.row.player_id);
    let res = {
        let c = st.db.lock().expect("db");
        db::upsert(&c, &checked, &text, &log::utc_now())
    };
    match res {
        Ok(new) => (if new { StatusCode::CREATED } else { StatusCode::OK }, Json(Stored { duel_id, new })).into_response(),
        Err(e) => error(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    }
}

async fn list(State(st): State<Shared>, headers: HeaderMap, Query(f): Query<db::Filter>) -> Response {
    if let Err(r) = allow(&st, &headers, &[reader]) {
        return r;
    }
    let res = db::list(&st.db.lock().expect("db"), &f);
    match res {
        Ok(rows) => Json(rows).into_response(),
        Err(e) => error(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    }
}

fn valid_id(id: &str) -> bool {
    id.len() == 32 && id.bytes().all(|b| b.is_ascii_hexdigit())
}

async fn one(State(st): State<Shared>, headers: HeaderMap, Path(id): Path<String>) -> Response {
    if let Err(r) = allow(&st, &headers, &[reader]) {
        return r;
    }
    if !valid_id(&id) {
        return error(StatusCode::NOT_FOUND, "no such duel");
    }
    let res = db::body(&st.db.lock().expect("db"), &id);
    match res {
        Ok(Some(gz)) => match db::gunzip(&gz, MAX_LOG) {
            Ok(text) => ([(header::CONTENT_TYPE, "application/x-ndjson; charset=utf-8")], text).into_response(),
            Err(e) => error(StatusCode::INTERNAL_SERVER_ERROR, e),
        },
        Ok(None) => error(StatusCode::NOT_FOUND, "no such duel"),
        Err(e) => error(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    }
}

#[derive(Serialize)]
struct PlayerInfo {
    player_id: String,
    duels: usize,
    finished: usize,
    wins: usize,
    losses: usize,
    recent: Vec<db::Listed>,
}

async fn player(State(st): State<Shared>, headers: HeaderMap, Path(id): Path<String>) -> Response {
    if let Err(r) = allow(&st, &headers, &[reader]) {
        return r;
    }
    let f = db::Filter { player: Some(id.clone()), limit: Some(5000), ..Default::default() };
    let res = db::list(&st.db.lock().expect("db"), &f);
    match res {
        Ok(rows) => {
            let finished = rows.iter().filter(|r| r.row.reason.is_some()).count();
            let wins = rows.iter().filter(|r| r.row.reason.is_some() && r.row.winner.is_some() && r.row.winner == r.row.human).count();
            let losses = rows
                .iter()
                .filter(|r| r.row.human.is_some() && r.row.winner.is_some() && r.row.winner != r.row.human)
                .count();
            Json(PlayerInfo {
                player_id: id,
                duels: rows.len(),
                finished,
                wins,
                losses,
                recent: rows.into_iter().take(50).collect(),
            })
            .into_response()
        }
        Err(e) => error(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    }
}

async fn stats(State(st): State<Shared>, headers: HeaderMap, Query(f): Query<db::Filter>) -> Response {
    if let Err(r) = allow(&st, &headers, &[reader]) {
        return r;
    }
    let st2 = st.clone();
    // Unzipping and adding up many logs: off the async threads.
    let res = tokio::task::spawn_blocking(move || -> Result<Summary, String> {
        let bodies = db::bodies(&st2.db.lock().expect("db"), &f).map_err(|e| e.to_string())?;
        let logs: Vec<(Vec<log::Line>, String)> = bodies
            .into_iter()
            .filter_map(|(id, gz)| {
                let text = String::from_utf8(db::gunzip(&gz, MAX_LOG).ok()?).ok()?;
                Some((log::parse(&text), format!("/duel/{id}")))
            })
            .collect();
        Ok(Summary::of(logs.iter().map(|(l, href)| (l.as_slice(), Some(href.clone())))))
    })
    .await;
    match res {
        Ok(Ok(s)) => Json(s).into_response(),
        Ok(Err(e)) => error(StatusCode::INTERNAL_SERVER_ERROR, e),
        Err(e) => error(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    }
}

/// What `/v1/slowdowns` looks at. No player: the report is about the
/// game, never about whose duels.
#[derive(Debug, Default, serde::Deserialize)]
struct SlowQuery {
    opponent: Option<String>,
    mode: Option<String>,
    since: Option<String>,
    /// Duels to look through, newest first (default 500, at most 2000).
    duels: Option<u32>,
    /// Slow steps to list (default 50, at most 500).
    limit: Option<usize>,
    /// Thresholds in milliseconds (see `log::Thresholds`).
    think_ms: Option<u64>,
    apply_ms: Option<u64>,
    log_ms: Option<u64>,
    stall_ms: Option<u64>,
    wall_ms: Option<u64>,
}

/// Slow steps across the duels, with no player or duel ids: see
/// `duel_core::log::Slowdowns`.
async fn slowdowns(State(st): State<Shared>, headers: HeaderMap, Query(q): Query<SlowQuery>) -> Response {
    if let Err(r) = allow(&st, &headers, &[reader]) {
        return r;
    }
    let f = db::Filter { opponent: q.opponent, mode: q.mode, since: q.since, limit: q.duels, ..Default::default() };
    let d = log::Thresholds::default();
    let t = log::Thresholds {
        think: q.think_ms.unwrap_or(d.think),
        apply: q.apply_ms.unwrap_or(d.apply),
        log: q.log_ms.unwrap_or(d.log),
        stall: q.stall_ms.unwrap_or(d.stall),
        wall: q.wall_ms.unwrap_or(d.wall),
    };
    let limit = q.limit.unwrap_or(50).min(500);
    let st2 = st.clone();
    let res = tokio::task::spawn_blocking(move || -> Result<log::Slowdowns, String> {
        let bodies = db::bodies(&st2.db.lock().expect("db"), &f).map_err(|e| e.to_string())?;
        // Reading a log takes far longer than adding it up: a few at a time.
        let read = |(_, gz): &(String, Vec<u8>)| Some(log::parse(&String::from_utf8(db::gunzip(gz, MAX_LOG).ok()?).ok()?));
        let threads = std::thread::available_parallelism().map_or(1, |n| n.get().min(4));
        let logs: Vec<Vec<log::Line>> = std::thread::scope(|s| {
            let parts: Vec<_> = bodies
                .chunks(bodies.len().div_ceil(threads).max(1))
                .map(|part| s.spawn(move || part.iter().filter_map(read).collect::<Vec<_>>()))
                .collect();
            parts.into_iter().flat_map(|p| p.join().unwrap_or_default()).collect()
        });
        Ok(log::Slowdowns::of(logs.iter().map(Vec::as_slice), t, limit))
    })
    .await;
    match res {
        Ok(Ok(s)) => Json(s).into_response(),
        Ok(Err(e)) => error(StatusCode::INTERNAL_SERVER_ERROR, e),
        Err(e) => error(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    }
}

#[cfg(test)]
mod live_tests;
#[cfg(test)]
mod tests;
