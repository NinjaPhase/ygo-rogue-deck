use axum::body::Body;
use axum::http::Request;
use duel_core::log::{Header, Recorder, Seat};
use duel_core::rogue::RunStats;
use duel_core::{Agent, CardDb, Duel, DuelConfig, RuleAgent};
use http_body_util::BodyExt;
use tower::ServiceExt;

use super::*;

const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/..");
pub(super) const BOOT: &str = "bootstrap-key-0123456789abcdef";
pub(super) const READ: &str = "read-token-0123456789abcdefgh";
const SECRET: &[u8] = b"jwt-secret-0123456789abcdef0123456789";
pub(super) const P1: &str = "11111111-1111-4111-8111-111111111111";
pub(super) const P2: &str = "22222222-2222-4222-8222-222222222222";

pub(super) fn cfg() -> Config {
    Config {
        bootstrap_token: BOOT.into(),
        read_token: READ.into(),
        jwt_secret: SECRET.to_vec(),
        token_ttl: 3600,
        ingest_per_minute: 1000,
        tokens_per_minute: 1000,
    }
}

fn server_with(cfg: Config) -> Router {
    app(AppState::new(cfg, db::open(":memory:").unwrap()))
}

fn server() -> Router {
    server_with(cfg())
}

/// Get `player`'s app token with the bootstrap key.
pub(super) async fn app_token_for(app: &Router, player: &str) -> String {
    let (s, body) = call(app, token_req(Some(BOOT), player)).await;
    assert_eq!(s, StatusCode::OK, "{body}");
    let v: serde_json::Value = serde_json::from_str(&body).unwrap();
    assert_eq!(v["token_type"], "Bearer");
    v["token"].as_str().unwrap().to_string()
}

fn token_req(bearer: Option<&str>, player: &str) -> Request<Body> {
    let mut r = Request::post("/v1/token").header("content-type", "application/json");
    if let Some(t) = bearer {
        r = r.header("authorization", format!("Bearer {t}"));
    }
    r.body(Body::from(serde_json::json!({ "player_id": player }).to_string())).unwrap()
}

/// A finished duel's log (the human in seat 0 against the AI), as text.
pub(super) fn sample(seed: u64, player: &str, opponent: &str) -> (String, String) {
    let db = CardDb::load(format!("{ROOT}/assets/data/cards/cards.db")).unwrap();
    let text = std::fs::read_to_string(format!("{ROOT}/assets/data/ai/basic.json")).unwrap();
    let mut a = RuleAgent::from_json_str(&text).unwrap();
    let mut b = a.clone();
    // Cards that work: scripted ones, and Normal Monsters.
    let pool: Vec<_> = db
        .ids()
        .into_iter()
        .filter(|&id| db.get(id).is_some_and(|c| !c.is_extra_deck() && !c.unimplemented))
        .collect();
    // Every other card a scripted one, so the AI's rules (which pick among
    // effects) see some whatever sets are scripted.
    let scripted: Vec<_> = pool.iter().copied().filter(|&id| db.script(id).is_some()).collect();
    let deck = |seed: u64| -> Vec<_> {
        (0..40)
            .map(|i| {
                let from = if i % 2 == 0 { &scripted } else { &pool };
                from[(seed as usize * 7 + i * 13) % from.len()]
            })
            .collect()
    };
    let decks = [deck(seed), deck(seed + 1)];
    let cfg = DuelConfig { seed, max_turns: Some(60), ..Default::default() };
    let (mut duel, _) = Duel::new(db, decks, cfg).unwrap();
    let id = log::new_id();
    let seats = [Seat::human("You"), Seat::ai(opponent, "basic.json", &text)];
    let mut rec = Recorder::in_memory(Header::new(&duel, id.clone(), player.into(), "story", seats));
    let mut agents: [&mut dyn Agent; 2] = [&mut a, &mut b];
    log::play(&mut duel, &mut agents, Some(&mut rec), 20_000);
    (id, rec.lines().join("\n") + "\n")
}

pub(super) async fn call(app: &Router, req: Request<Body>) -> (StatusCode, String) {
    let res = app.clone().oneshot(req).await.unwrap();
    let status = res.status();
    let body = res.into_body().collect().await.unwrap().to_bytes();
    (status, String::from_utf8_lossy(&body).into_owned())
}

pub(super) fn post(token: Option<&str>, body: Vec<u8>, gz: bool) -> Request<Body> {
    let mut r = Request::post("/v1/duels").header("content-type", "application/x-ndjson");
    if let Some(t) = token {
        r = r.header("authorization", format!("Bearer {t}"));
    }
    if gz {
        r = r.header("content-encoding", "gzip");
    }
    r.body(Body::from(body)).unwrap()
}

pub(super) fn get(path: &str, token: Option<&str>) -> Request<Body> {
    let mut r = Request::get(path);
    if let Some(t) = token {
        r = r.header("authorization", format!("Bearer {t}"));
    }
    r.body(Body::empty()).unwrap()
}

#[tokio::test]
async fn the_bootstrap_key_only_gets_app_tokens() {
    let app = server();
    let (_, text) = sample(1, P1, "Bandit");
    // No key, a wrong key, or not a UUID: no token.
    assert_eq!(call(&app, token_req(None, P1)).await.0, StatusCode::UNAUTHORIZED);
    assert_eq!(call(&app, token_req(Some("wrong-key-0123456789abcdefgh"), P1)).await.0, StatusCode::UNAUTHORIZED);
    assert_eq!(call(&app, token_req(Some(BOOT), "not-a-uuid")).await.0, StatusCode::BAD_REQUEST);
    // The key itself can't send or read.
    assert_eq!(call(&app, post(Some(BOOT), text.clone().into_bytes(), false)).await.0, StatusCode::FORBIDDEN);
    assert_eq!(call(&app, get("/v1/duels", Some(BOOT))).await.0, StatusCode::FORBIDDEN);
    // Its app token can send, not read, and not get more tokens.
    let t = app_token_for(&app, P1).await;
    assert_eq!(call(&app, post(None, text.clone().into_bytes(), false)).await.0, StatusCode::UNAUTHORIZED);
    assert_eq!(call(&app, post(Some(&t), text.into_bytes(), false)).await.0, StatusCode::CREATED);
    assert_eq!(call(&app, get("/v1/duels", Some(&t))).await.0, StatusCode::FORBIDDEN);
    assert_eq!(call(&app, token_req(Some(&t), P2)).await.0, StatusCode::FORBIDDEN);
    assert_eq!(call(&app, get("/v1/duels", Some(READ))).await.0, StatusCode::OK);
    // Health and the (empty) viewer need nothing.
    assert_eq!(call(&app, get("/healthz", None)).await.0, StatusCode::OK);
    let (s, page) = call(&app, get("/logs", None)).await;
    assert_eq!(s, StatusCode::OK);
    assert!(page.contains("/*DATA*/"), "the viewer page has no data in it");
}

#[tokio::test]
async fn an_app_token_sends_only_its_own_players_logs() {
    let app = server();
    let t1 = app_token_for(&app, P1).await;
    let (_, theirs) = sample(2, P2, "Bandit");
    assert_eq!(call(&app, post(Some(&t1), theirs.into_bytes(), false)).await.0, StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn forged_expired_or_foreign_tokens_are_refused() {
    let app = server();
    let (_, text) = sample(3, P1, "Bandit");
    let now = unix_now();
    let claims = |exp: u64| jwt::Claims {
        sub: P1.into(),
        scope: jwt::SCOPE_INGEST.into(),
        iss: jwt::ISSUER.into(),
        iat: now - 10,
        exp,
    };
    let expired = jwt::sign(SECRET, &claims(now - 1));
    let other_key = jwt::sign(b"another-secret-0123456789abcdef0123", &claims(now + 600));
    let other_scope = jwt::sign(SECRET, &jwt::Claims { scope: "read".into(), ..claims(now + 600) });
    for t in [expired, other_key, other_scope] {
        assert_eq!(call(&app, post(Some(&t), text.clone().into_bytes(), false)).await.0, StatusCode::UNAUTHORIZED);
    }
    // A new JWT_SECRET ends every app token (the game gets a new one).
    let t = app_token_for(&app, P1).await;
    let rotated = server_with(Config { jwt_secret: b"rotated-secret-0123456789abcdef01234".to_vec(), ..cfg() });
    assert_eq!(call(&rotated, post(Some(&t), text.into_bytes(), false)).await.0, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn a_sent_log_comes_back_the_same() {
    let app = server();
    let t = app_token_for(&app, P1).await;
    let (id, text) = sample(2, P1, "Bandit");
    let (s, body) = call(&app, post(Some(&t), db::gzip(text.as_bytes()), true)).await;
    assert_eq!(s, StatusCode::CREATED, "{body}");
    let (s, back) = call(&app, get(&format!("/v1/duels/{id}"), Some(READ))).await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(back, text);
    // Sending it again replaces it.
    let (s, body) = call(&app, post(Some(&t), text.clone().into_bytes(), false)).await;
    assert_eq!(s, StatusCode::OK, "{body}");
    assert!(body.contains("\"new\":false"));
    let (_, list) = call(&app, get("/v1/duels", Some(READ))).await;
    let rows: Vec<serde_json::Value> = serde_json::from_str(&list).unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["opponent_kind"], "ai");
    assert_eq!(call(&app, get("/v1/duels/0123456789abcdef0123456789abcdef", Some(READ))).await.0, StatusCode::NOT_FOUND);
    assert_eq!(call(&app, get("/v1/duels/..%2f..", Some(READ))).await.0, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn bad_logs_are_refused() {
    let app = server();
    let t = app_token_for(&app, P1).await;
    for body in ["", "not json\n", "{\"type\":\"result\",\"winner\":0,\"reason\":\"x\",\"turns\":1,\"steps\":1,\"lp\":[0,0],\"duration_ms\":1}\n"] {
        assert_eq!(call(&app, post(Some(&t), body.as_bytes().to_vec(), false)).await.0, StatusCode::BAD_REQUEST, "{body:?}");
    }
    assert_eq!(call(&app, post(Some(&t), b"\x1f\x8bnot gzip".to_vec(), true)).await.0, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn lists_filter_and_stats_add_up() {
    let app = server();
    for (seed, player, opp) in [(3, P1, "Bandit"), (4, P1, "Mage"), (5, P2, "Bandit")] {
        let t = app_token_for(&app, player).await;
        let (_, text) = sample(seed, player, opp);
        assert_eq!(call(&app, post(Some(&t), text.into_bytes(), false)).await.0, StatusCode::CREATED);
    }
    let count = |body: String| serde_json::from_str::<Vec<serde_json::Value>>(&body).unwrap().len();
    assert_eq!(count(call(&app, get(&format!("/v1/duels?player={P1}"), Some(READ))).await.1), 2);
    assert_eq!(count(call(&app, get("/v1/duels?opponent=Bandit", Some(READ))).await.1), 2);
    assert_eq!(count(call(&app, get(&format!("/v1/duels?player={P2}&opponent=Mage"), Some(READ))).await.1), 0);
    assert_eq!(count(call(&app, get("/v1/duels?since=2999-01-01", Some(READ))).await.1), 0);
    let (s, p) = call(&app, get(&format!("/v1/players/{P1}"), Some(READ))).await;
    assert_eq!(s, StatusCode::OK);
    let p: serde_json::Value = serde_json::from_str(&p).unwrap();
    assert_eq!(p["duels"], 2);
    let (s, stats) = call(&app, get("/v1/stats", Some(READ))).await;
    assert_eq!(s, StatusCode::OK);
    let stats: Summary = serde_json::from_str(&stats).unwrap();
    assert_eq!(stats.duels, 3);
    assert_eq!(stats.human_duels, stats.finished);
    assert!(stats.ai_steps > 0 && !stats.rules.is_empty());
    assert!(stats.list.iter().all(|r| r.href.as_deref().is_some_and(|h| h.starts_with("/duel/"))));
}

#[tokio::test]
async fn sending_and_tokens_are_rate_limited() {
    let app = server_with(Config { ingest_per_minute: 1, tokens_per_minute: 1, ..cfg() });
    let t = app_token_for(&app, P1).await;
    assert_eq!(call(&app, token_req(Some(BOOT), P1)).await.0, StatusCode::TOO_MANY_REQUESTS);
    let (_, text) = sample(6, P1, "Bandit");
    assert_eq!(call(&app, post(Some(&t), text.clone().into_bytes(), false)).await.0, StatusCode::CREATED);
    assert_eq!(call(&app, post(Some(&t), text.into_bytes(), false)).await.0, StatusCode::TOO_MANY_REQUESTS);
}

#[tokio::test]
async fn slowdowns_are_reported_without_whose_duels() {
    let app = server();
    let (id, text) = sample(7, P1, "Rex Raptor");
    let (s, body) = call(&app, post(Some(READ), text.into_bytes(), false)).await;
    assert_eq!(s, StatusCode::CREATED, "{body}");
    let app_token = app_token_for(&app, P1).await;
    let (s, _) = call(&app, get("/v1/slowdowns", Some(&app_token))).await;
    assert_eq!(s, StatusCode::FORBIDDEN);
    // Every step counts as slow at 0 ms.
    let (s, body) = call(&app, get("/v1/slowdowns?think_ms=0&apply_ms=0&log_ms=0&limit=5", Some(READ))).await;
    assert_eq!(s, StatusCode::OK, "{body}");
    let v: serde_json::Value = serde_json::from_str(&body).unwrap();
    assert_eq!(v["duels"], 1);
    assert!(v["timed_steps"].as_u64().unwrap() > 0, "{body}");
    assert_eq!(v["timed_steps"], v["steps"]);
    assert_eq!(v["slowest"].as_array().unwrap().len(), 5);
    assert!(!v["hotspots"].as_array().unwrap().is_empty());
    let step = &v["slowest"][0];
    assert_eq!(step["opponent"], "Rex Raptor");
    assert!(step["hour"].as_str().unwrap().ends_with('Z'), "{step}");
    assert!(!body.contains(P1) && !body.contains(&id), "the report names no player or duel");
    // At the default thresholds a quick self-play duel has none.
    let (_, body) = call(&app, get("/v1/slowdowns", Some(READ))).await;
    let v: serde_json::Value = serde_json::from_str(&body).unwrap();
    assert!(v["slowest"].as_array().unwrap().iter().all(|s| s["kind"] != "wall"), "{body}");
}

fn run_record(id: &str, player: &str, outcome: &str) -> serde_json::Value {
    let duel = |round: u32, won: bool| {
        serde_json::json!({
            "event": "duel", "round": round, "duel_id": format!("{id}-{round}"), "opponent": "Rex Raptor", "shadow": round == 2, "won": won,
            "turns": 9, "lp": [8000, if won { 5000 } else { 0 }], "opponent_lp": [4000, 0], "coins": 10, "deck": 40,
            "build": { "slots": 3, "sigils": ["roll_call"], "groups": [["round_table", 1]] },
        })
    };
    let won = outcome == "won";
    serde_json::json!({
        "format": 1, "run_id": id, "player_id": player, "app": { "version": "9.9.9" }, "mode": "spirit",
        "started_at": "2026-12-20T10:00:00Z", "updated_at": "2026-12-20T12:00:00Z", "outcome": outcome,
        "character": "command_knight", "loadout": 0, "challenge": 0, "cleared": if won { 4 } else { 3 }, "rounds": 9, "lp": 5000, "coins": 10,
        "build": { "slots": 3, "sigils": ["roll_call"] }, "stats": RunStats::default(),
        "events": [
            duel(0, true),
            { "event": "shop", "round": 1, "cards": [], "packs": [], "sigils": [{ "id": "bookmark", "taken": won }, { "id": "straw_hat" }] },
            duel(1, true), duel(2, true), duel(3, won),
        ],
    })
}

fn post_run(token: Option<&str>, run: &serde_json::Value) -> Request<Body> {
    let mut r = Request::post("/v1/runs").header("content-type", "application/json");
    if let Some(t) = token {
        r = r.header("authorization", format!("Bearer {t}"));
    }
    r.body(Body::from(run.to_string())).unwrap()
}

#[tokio::test]
async fn runs_are_kept_and_counted() {
    let app = server();
    let token = app_token_for(&app, P1).await;
    let open = run_record(&"a".repeat(32), P1, "open");
    assert_eq!(call(&app, post_run(None, &open)).await.0, StatusCode::UNAUTHORIZED);
    assert_eq!(call(&app, post_run(Some(BOOT), &open)).await.0, StatusCode::FORBIDDEN);
    let (s, why) = call(&app, post_run(Some(&token), &run_record(&"b".repeat(32), P2, "won"))).await;
    assert_eq!(s, StatusCode::FORBIDDEN, "{why}");
    assert_eq!(call(&app, post_run(Some(&token), &serde_json::json!({ "run_id": "x" }))).await.0, StatusCode::BAD_REQUEST);
    // Sent again as it goes on: the same run. Never an older one over a newer.
    let mut old = open.clone();
    old["updated_at"] = "2026-12-20T11:00:00Z".into();
    for (run, stored) in [(&open, true), (&run_record(&"a".repeat(32), P1, "won"), true), (&old, false), (&run_record(&"c".repeat(32), P1, "lost"), true)] {
        let (s, body) = call(&app, post_run(Some(&token), run)).await;
        assert_eq!(s, StatusCode::OK);
        assert_eq!(serde_json::from_str::<serde_json::Value>(&body).unwrap()["stored"], stored, "{body}");
    }

    assert_eq!(call(&app, get("/v1/analytics", Some(&token))).await.0, StatusCode::FORBIDDEN);
    let (s, body) = call(&app, get("/v1/analytics", Some(READ))).await;
    assert_eq!(s, StatusCode::OK, "{body}");
    let v: serde_json::Value = serde_json::from_str(&body).unwrap();
    let t = &v["totals"];
    assert_eq!((&t["runs"], &t["won"], &t["lost"], &t["open"]), (&2.into(), &1.into(), &1.into(), &0.into()), "{t}");
    let sigil = |id: &str| v["sigils"].as_array().unwrap().iter().find(|s| s["id"] == id).unwrap().clone();
    let b = sigil("bookmark");
    assert_eq!((&b["offered"], &b["taken"]), (&2.into(), &1.into()));
    assert_eq!((&b["took"]["n"], &b["took"]["won"], &b["passed"]["n"], &b["passed"]["won"]), (&1.into(), &1.into(), &1.into(), &0.into()));
    // Another mode's page has none of it.
    let (_, body) = call(&app, get("/v1/analytics?mode=rogue", Some(READ))).await;
    let v: serde_json::Value = serde_json::from_str(&body).unwrap();
    assert_eq!(v["totals"]["runs"], 0);
}

#[tokio::test]
async fn duels_are_worked_out_as_they_come_in() {
    let app = server();
    let mut n = 0;
    for seed in 1..=6 {
        let (_, text) = sample(seed, P1, "Rex Raptor");
        n += i32::from(call(&app, post(Some(READ), text.into_bytes(), false)).await.0 == StatusCode::CREATED);
    }
    let (_, body) = call(&app, get("/v1/analytics?mode=story", Some(READ))).await;
    let v: serde_json::Value = serde_json::from_str(&body).unwrap();
    assert_eq!(v["totals"]["duels"]["n"], n);
    // Won and expected are the same in all, whatever the rounds.
    let d = &v["totals"]["duels"];
    assert!((d["won"].as_f64().unwrap() - d["exp"].as_f64().unwrap()).abs() < 1e-6, "{d}");
    let foe = &v["opponents"][0];
    assert_eq!((&foe["name"], &foe["duels"]["n"]), (&"Rex Raptor".into(), &n.into()));
    for c in v["cards"].as_array().unwrap() {
        assert!(c["played"].as_i64() <= c["seen"].as_i64().max(c["played"].as_i64()) && c["opening"]["n"].as_i64() <= c["seen"].as_i64(), "{c}");
    }
    for l in v["endings"].as_array().unwrap() {
        assert!(l["reason"] != "LifePoints" || l["blow"]["damage"].as_i64().unwrap() > 0, "{l}");
    }
}

#[tokio::test]
async fn the_dashboard_answers_for_its_own_pages_only() {
    let app = server();
    for page in ["/", "/groups", "/cards?mode=rogue"] {
        let res = app.clone().oneshot(get(page, None)).await.unwrap();
        assert_eq!(res.status(), StatusCode::OK, "{page}");
        let h = res.headers();
        assert!(h["content-type"].to_str().unwrap().starts_with("text/html"));
        assert_eq!(h["cache-control"], "no-cache");
        assert!(h["content-security-policy"].to_str().unwrap().contains("script-src 'self';"));
    }
    for none in ["/v1/nothing", "/assets/nothing.js"] {
        assert_eq!(call(&app, get(none, None)).await.0, StatusCode::NOT_FOUND, "{none}");
    }
    assert_eq!(call(&app, get("/v1/catalog", None)).await.0, StatusCode::UNAUTHORIZED);
    let (_, body) = call(&app, get("/v1/catalog", Some(READ))).await;
    let v: serde_json::Value = serde_json::from_str(&body).unwrap();
    assert_eq!(v["spirit"]["groups"]["arcana"]["name"], "Arcana");
    assert_eq!(v["spirit"]["groups"]["arcana"]["ranks"].as_array().unwrap().len(), 3);
}
