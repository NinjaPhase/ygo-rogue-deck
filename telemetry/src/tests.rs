use axum::body::Body;
use axum::http::Request;
use duel_core::log::{Header, Recorder, Seat};
use duel_core::{Agent, CardDb, Duel, DuelConfig, RuleAgent};
use http_body_util::BodyExt;
use tower::ServiceExt;

use super::*;

const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/..");
const BOOT: &str = "bootstrap-key-0123456789abcdef";
const READ: &str = "read-token-0123456789abcdefgh";
const SECRET: &[u8] = b"jwt-secret-0123456789abcdef0123456789";
const P1: &str = "11111111-1111-4111-8111-111111111111";
const P2: &str = "22222222-2222-4222-8222-222222222222";

fn cfg() -> Config {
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
async fn app_token_for(app: &Router, player: &str) -> String {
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
fn sample(seed: u64, player: &str, opponent: &str) -> (String, String) {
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

async fn call(app: &Router, req: Request<Body>) -> (StatusCode, String) {
    let res = app.clone().oneshot(req).await.unwrap();
    let status = res.status();
    let body = res.into_body().collect().await.unwrap().to_bytes();
    (status, String::from_utf8_lossy(&body).into_owned())
}

fn post(token: Option<&str>, body: Vec<u8>, gz: bool) -> Request<Body> {
    let mut r = Request::post("/v1/duels").header("content-type", "application/x-ndjson");
    if let Some(t) = token {
        r = r.header("authorization", format!("Bearer {t}"));
    }
    if gz {
        r = r.header("content-encoding", "gzip");
    }
    r.body(Body::from(body)).unwrap()
}

fn get(path: &str, token: Option<&str>) -> Request<Body> {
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
    let (s, page) = call(&app, get("/", None)).await;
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
