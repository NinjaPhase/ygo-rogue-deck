//! Duels as they are played: over real sockets, as the game and the dashboard
//! open them.

use std::net::TcpStream;

use duel_core::log::wire::{CLOSE_REFUSED, CLOSE_REPLACED, CLOSE_TOKEN, OK, ROUTE};
use tungstenite::stream::MaybeTlsStream;
use tungstenite::{Message, WebSocket};

use super::tests::{BOOT, P1, P2, READ, app_token_for, call, cfg, get, post, sample};
use super::*;

type Socket = WebSocket<MaybeTlsStream<TcpStream>>;

/// A server on a port of its own, its state, and its routes to call directly.
async fn serve() -> (String, Shared, Router) {
    let state = AppState::new(cfg(), db::open(":memory:").unwrap());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("ws://{}", listener.local_addr().unwrap());
    let router = app(state.clone());
    let served = router.clone();
    tokio::spawn(async move { axum::serve(listener, served).await.unwrap() });
    (url, state, router)
}

fn open(url: &str, route: &str, first: &str) -> Socket {
    let (mut s, _) = tungstenite::connect(format!("{url}{route}")).unwrap();
    let MaybeTlsStream::Plain(t) = s.get_ref() else { panic!() };
    t.set_read_timeout(Some(Duration::from_secs(10))).unwrap();
    s.send(Message::text(first)).unwrap();
    s
}

/// A game's socket, its token taken.
fn game(url: &str, token: &str) -> Socket {
    let mut s = open(url, ROUTE, token);
    assert_eq!(s.read().unwrap().to_text().unwrap(), OK);
    s
}

fn say<'a>(s: &mut Socket, lines: impl IntoIterator<Item = &'a str>) {
    for l in lines {
        s.send(Message::text(l)).unwrap();
    }
}

/// The code it was closed with.
fn code(s: &mut Socket) -> u16 {
    loop {
        match s.read() {
            Ok(Message::Close(f)) => return f.expect("a reason").code.into(),
            Ok(_) => {}
            Err(e) => panic!("not closed properly: {e}"),
        }
    }
}

/// The next message, as JSON.
fn told(s: &mut Socket) -> serde_json::Value {
    serde_json::from_str(s.read().unwrap().to_text().unwrap()).unwrap()
}

/// Wait for the server to have got as far as `ok`.
fn until(what: &str, ok: impl Fn() -> bool) {
    let since = Instant::now();
    while !ok() {
        assert!(since.elapsed() < Duration::from_secs(10), "never: {what}");
        std::thread::sleep(Duration::from_millis(5));
    }
}

fn turns(st: &Shared) -> Vec<(String, &'static str, u32)> {
    st.live.list().into_iter().map(|l| (l.duel_id, l.state, l.turn)).collect()
}

async fn stored(router: &Router, id: &str) -> Option<String> {
    let (s, text) = call(router, get(&format!("/v1/duels/{id}"), Some(READ))).await;
    (s == StatusCode::OK).then_some(text)
}

#[tokio::test(flavor = "multi_thread")]
async fn only_an_app_token_sends_and_only_the_read_token_watches() {
    let (url, st, router) = serve().await;
    let t = app_token_for(&router, P1).await;
    for bad in ["", "nonsense", BOOT, READ] {
        // (An empty message is no token: it is just closed on.)
        assert_eq!(code(&mut open(&url, ROUTE, if bad.is_empty() { "x" } else { bad })), CLOSE_TOKEN, "{bad:?}");
    }
    for bad in [BOOT, &t, "nonsense"] {
        assert_eq!(code(&mut open(&url, "/v1/live", &serde_json::json!({ "token": bad }).to_string())), CLOSE_TOKEN, "{bad:?}");
    }
    assert_eq!(code(&mut open(&url, "/v1/live", "not json")), CLOSE_TOKEN);
    // Another player's duel, no header first, and what is no log at all.
    let (_, theirs) = sample(2, P2, "Bandit");
    let (_, mine) = sample(3, P1, "Bandit");
    for bad in [theirs.lines().next().unwrap(), mine.lines().nth(1).unwrap(), "{}", "no"] {
        let mut s = game(&url, &t);
        say(&mut s, [bad]);
        assert_eq!(code(&mut s), CLOSE_REFUSED);
    }
    assert!(st.live.list().is_empty());
}

#[tokio::test(flavor = "multi_thread")]
async fn a_duel_is_watched_as_it_is_played_and_stored_as_it_ends() {
    let (url, st, router) = serve().await;
    let t = app_token_for(&router, P1).await;
    let (id, text) = sample(2, P1, "Bandit");
    let lines: Vec<&str> = text.lines().collect();
    let mut s = game(&url, &t);
    say(&mut s, lines[..5].iter().copied());
    until("five lines", || st.live.list().first().is_some_and(|l| !l.action.is_empty()));

    let mut all = open(&url, "/v1/live", &serde_json::json!({ "token": READ }).to_string());
    let list = told(&mut all);
    assert_eq!((&list["duels"][0]["duel_id"], &list["duels"][0]["state"], &list["duels"][0]["opponent"]), (&id.as_str().into(), &"playing".into(), &"Bandit".into()), "{list}");
    assert!(!list.to_string().contains(P1), "a player is only told apart");

    let mut one = open(&url, "/v1/live", &serde_json::json!({ "token": READ, "duel": id }).to_string());
    say(&mut s, lines[5..].iter().copied());
    let (mut seen, mut states) = (Vec::new(), Vec::new());
    while seen.len() < lines.len() || states.last().is_none_or(|s| s != "over") {
        let m = one.read().unwrap();
        let m = m.to_text().unwrap();
        match serde_json::from_str::<serde_json::Value>(m).unwrap()["live"].as_str() {
            Some("back") => seen.clear(),
            Some(s) => states.push(s.to_string()),
            None => seen.push(m.to_string()),
        }
    }
    assert_eq!(seen, lines);
    // Stored whole, with no POST. One that comes after changes nothing.
    for _ in 0..200 {
        if stored(&router, &id).await.is_some() {
            break;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    assert_eq!(stored(&router, &id).await.as_deref(), Some(text.as_str()));
    assert_eq!(call(&router, post(Some(&t), text.clone().into_bytes(), false)).await.0, StatusCode::OK);
    // It isn't unfinished when it is taken out.
    assert!(st.live.tidy(Duration::ZERO).is_empty());

    // None there: said, and closed.
    let mut none = open(&url, "/v1/live", &serde_json::json!({ "token": READ, "duel": "f".repeat(32) }).to_string());
    assert_eq!(told(&mut none)["live"], "gone");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_connection_made_again_carries_on() {
    let (url, st, router) = serve().await;
    let t = app_token_for(&router, P1).await;
    let (id, text) = sample(2, P1, "Bandit");
    let lines: Vec<&str> = text.lines().collect();
    let mut a = game(&url, &t);
    say(&mut a, lines[..6].iter().copied());
    let n = |st: &Shared| st.live.lines(&id);
    until("six lines", || n(&st) == 6);
    let mut one = open(&url, "/v1/live", &serde_json::json!({ "token": READ, "duel": id }).to_string());
    assert_eq!(told(&mut one), serde_json::json!({ "live": "back", "to": 0 }));
    for _ in 0..6 {
        assert!(told(&mut one)["type"].is_string());
    }
    // Again, while the first is still there: all of it, and more. Those
    // watching are told only of what is new.
    let mut b = game(&url, &t);
    say(&mut b, lines[..8].iter().copied());
    until("eight lines", || n(&st) == 8);
    let news: Vec<_> = std::iter::repeat_with(|| told(&mut one)).filter(|m| m["live"] != "playing").take(2).collect();
    assert!(news.iter().all(|m| m["type"] == "step"), "{news:?}");
    // The first is told off.
    say(&mut a, [""]);
    assert_eq!(code(&mut a), CLOSE_REPLACED);
    assert_eq!(turns(&st)[0].1, "playing");

    // A save loaded again goes another way from there.
    let mut c = game(&url, &t);
    let other = lines[4].replace("\"ms\":", "\"ms\":9");
    say(&mut c, lines[..4].iter().copied().chain([other.as_str()]));
    until("five lines", || n(&st) == 5);
    assert_eq!(std::iter::repeat_with(|| told(&mut one)).find(|m| m["live"] != "playing").unwrap(), serde_json::json!({ "live": "back", "to": 4 }));

    // Gone: away. Another duel of theirs is another line in the list.
    drop(c);
    until("away", || turns(&st)[0].1 == "away");
    let (_, second) = sample(3, P1, "Mage");
    let mut d = game(&url, &t);
    say(&mut d, second.lines().take(3));
    until("both", || turns(&st).len() == 2);
}

#[tokio::test(flavor = "multi_thread")]
async fn one_left_partway_is_kept_unfinished_and_counts_for_nothing() {
    let (url, st, router) = serve().await;
    let t = app_token_for(&router, P1).await;
    let (id, text) = sample(2, P1, "Bandit");
    let lines: Vec<&str> = text.lines().collect();
    let part = lines[..9].join("\n") + "\n";
    let mut s = game(&url, &t);
    say(&mut s, lines[..9].iter().copied());
    until("nine lines", || st.live.lines(&id) == 9);
    drop(s);
    assert!(st.live.tidy(Duration::from_secs(600)).is_empty(), "not yet");
    assert!(stored(&router, &id).await.is_none());
    live::close(&st).await;
    assert!(st.live.list().is_empty());
    assert_eq!(stored(&router, &id).await.as_deref(), Some(part.as_str()));
    let (_, open) = call(&router, get("/v1/duels?outcome=open", Some(READ))).await;
    assert!(open.contains(&id));
    let totals = |body: String| serde_json::from_str::<serde_json::Value>(&body).unwrap()["totals"]["duels"].clone();
    assert_eq!(totals(call(&router, get("/v1/analytics?mode=story", Some(READ))).await.1)["n"], 0);

    // Less of it, or another player's, never takes its place.
    live::store(&st, lines[..4].join("\n")).await;
    live::store(&st, text.replace(P1, P2)).await;
    assert_eq!(stored(&router, &id).await.as_deref(), Some(part.as_str()));
    // The finished one does, and stays whatever comes after.
    assert_eq!(call(&router, post(Some(&t), text.clone().into_bytes(), false)).await.0, StatusCode::OK);
    live::store(&st, part).await;
    assert_eq!(stored(&router, &id).await.as_deref(), Some(text.as_str()));
    assert_eq!(totals(call(&router, get("/v1/analytics?mode=story", Some(READ))).await.1)["n"], 1);
    // Only a header isn't a duel.
    let (other, text) = sample(3, P1, "Bandit");
    live::store(&st, text.lines().next().unwrap().to_string()).await;
    assert!(stored(&router, &other).await.is_none());
}

#[tokio::test(flavor = "multi_thread")]
async fn a_duel_can_only_grow_so_long_and_connections_come_so_fast() {
    let (url, st, router) = serve().await;
    let t = app_token_for(&router, P1).await;
    let (id, text) = sample(2, P1, "Bandit");
    let mut s = game(&url, &t);
    say(&mut s, text.lines().take(2));
    // Steps with 200 KB in them.
    let long = text.lines().nth(1).unwrap().replacen("\"events\":[", &format!("\"events\":[\"{}\",", "x".repeat(200_000)), 1);
    let long = if long.contains(",]") { long.replace(",]", "]") } else { long };
    for _ in 0..25 {
        if s.send(Message::text(long.as_str())).is_err() {
            break;
        }
    }
    until("full", || turns(&st)[0].1 == "away");
    assert!(st.live.lines(&id) < 24);

    let mut refused = false;
    for _ in 0..70 {
        refused |= tungstenite::connect(format!("{url}{ROUTE}")).is_err();
    }
    assert!(refused, "too many a minute");
}

/// The game's own sender (`duel_core::log::live`), from a settings file.
#[test]
fn the_game_sends_only_once_told_yes_and_never_waits() {
    let rt = tokio::runtime::Builder::new_multi_thread().enable_all().build().unwrap();
    let (url, st, router) = rt.block_on(serve());
    let t = rt.block_on(app_token_for(&router, P1));
    let dir = std::env::temp_dir().join(format!("duel-live-{}", log::new_id()));
    std::fs::create_dir_all(&dir).unwrap();
    // A file for each: the duel before is let go of, not waited for, and its
    // thread may only now be reading its settings.
    let settings = |name: &str, more: &str, url: &str| {
        let file = dir.join(format!("{name}.txt"));
        let url = url.replacen("ws", "http", 1);
        std::fs::write(&file, format!("player_id={P1}\ntelemetry_token={t}\ntelemetry_url={url}\n{more}")).unwrap();
        file
    };
    let (id, text) = sample(2, P1, "Bandit");
    let lines: Vec<String> = text.lines().map(str::to_string).collect();
    let play = |file: std::path::PathBuf| {
        let live = log::live::Live::start(file, &lines[..3]);
        let since = Instant::now();
        for l in &lines[3..] {
            live.line(l);
        }
        assert!(since.elapsed() < Duration::from_millis(200), "the game waited {:?}", since.elapsed());
        live
    };
    // Not asked yet (v0.3.0's settings), or no: nothing is sent.
    for (i, no) in ["", "send_logs=on\n", "send_logs=off\n", "send_logs=off\ntelemetry_consent=1\n"].into_iter().enumerate() {
        let live = play(settings(&format!("no{i}"), no, &url));
        std::thread::sleep(Duration::from_millis(300));
        assert!(st.live.list().is_empty(), "{no:?}");
        drop(live);
    }
    // No server there: the game goes on all the same.
    drop(play(settings("no_server", "telemetry_consent=1\n", "ws://127.0.0.1:9")));
    // Yes: all of it, even with the duel let go of at once.
    drop(play(settings("yes", "send_logs=on\ntelemetry_consent=1\n", &url)));
    until("the duel", || st.live.list().first().is_some_and(|l| l.state == "over"));
    assert_eq!(st.live.lines(&id), lines.len());
    let _ = std::fs::remove_dir_all(dir);
}
