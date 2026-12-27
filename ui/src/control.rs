//! `duel_ui control`: the game, driven by JSON. A dev tool (the `control`
//! feature), for checking screens without a person at the controls.
//!
//! The normal game opens (1280x800, silent, no controller, never sending
//! duel logs) on a sandbox of saves. Commands arrive on stdin, one JSON
//! object a line; each gets one JSON line back on stdout (everything else the
//! game says goes to stderr). An `id` in a command comes back in its answer.
//!
//! ```text
//! {"cmd":"state"}                         what's on screen (see below)
//! {"cmd":"press","button":"a"}            a, b, x, y, start, select, lb, rb
//!                                         ("hold_ms":600: held that long;
//!                                         "settle":false: answers right away,
//!                                         for shots of what follows)
//! {"cmd":"nav","dir":"down","times":2}    up, down, left, right
//! {"cmd":"focus","target":"Rogue Mode"}   highlight a target by its id
//!                                         ("press":"a" also presses it)
//! {"cmd":"scroll","amount":-1,"times":5}  the right stick (up is positive)
//! {"cmd":"idle","timeout_ms":5000}        wait for the screen to be still
//! {"cmd":"wait","ms":300}
//! {"cmd":"shot","path":"out/x.png"}       a PNG of the window, once still
//!                                         ("settle":false: right away)
//! {"cmd":"end_duel","won":true}           end the duel on screen
//! {"cmd":"seed","path":"seeds/x.json"}   open a seed's duel (docs/SEEDS.md;
//!                                         with the `seed` feature too)
//! {"cmd":"quit"}
//! ```
//!
//! Inputs answer once the screen is still, with the state. The state is
//! `{"screen":{"name":..},"shadow","busy","focused","targets":[{"id",
//! "layer","bounds":[x,y,w,h]}],"save":{..}}`: `focused` is the controller
//! highlight, `targets` everything it can reach this frame.
//!
//!     duel_ui control [--saves DIR] [--from DIR] [--deck-up] [--logs DIR] [--size WxH] [--listen ADDR]
//!
//! `--listen` (e.g. `127.0.0.1:7878`) keeps the game up for any number of
//! clients, one after another or at once: each TCP connection is the same
//! two-way stream as stdin/stdout (JSON lines in, one answer line per
//! command out, to that connection only), opened with a
//! `{"connected":true,..,"state":..}` line. The game then runs until a
//! `quit` command or its window closes; stdin ending doesn't stop it.
//! `tools/dev/control.py` starts it in the background and passes commands
//! and answers through.
//!
//! `--saves` (default `target/control/saves`) is where the game reads and
//! writes saves; `--from` first replaces it with a copy of DIR (e.g. your
//! real `saves/`, which is never touched). `--deck-up` then moves each
//! Rogue run's trunk into its deck (as far as the deck rules allow), so the
//! round screen's Duel opens. Duel logs go to `--logs` (default
//! `target/control/logs`). `--size` is the window's (default 1280x800, the
//! Steam Deck's), to see the UI at another resolution.

use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, Sender, TryRecvError, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use gpui_kit::*;
use serde_json::{Value, json};

use crate::app::AppView;
use crate::gamepad::{Dir, PadButton, PadEvent};

const POLL: Duration = Duration::from_millis(16);
const IDLE_DEFAULT: Duration = Duration::from_secs(10);

/// Where a command's answer goes: stdout, or the connection it came on.
type Sink = Arc<dyn Fn(&Value) + Send + Sync>;

/// A command and where to answer it.
type Cmd = (Value, Sink);

/// Parse one line as a command (a `bad` one when it isn't JSON).
fn parse(line: &str) -> Value {
    serde_json::from_str(line).unwrap_or_else(|e| json!({ "cmd": "bad", "error": e.to_string() }))
}

/// Feed `lines` into the game as commands answered by `sink`, until they
/// end or the game stops.
fn pump(lines: impl Iterator<Item = std::io::Result<String>>, sink: &Sink, tx: &Sender<Cmd>) {
    for line in lines {
        let Ok(line) = line else { break };
        if line.trim().is_empty() {
            continue;
        }
        if tx.send((parse(&line), sink.clone())).is_err() {
            break;
        }
    }
}

/// Accept clients on `listener`, each its own stream of commands.
fn listen(listener: TcpListener, tx: Sender<Cmd>) {
    for stream in listener.incoming() {
        let Ok(stream) = stream else { continue };
        let Ok(read) = stream.try_clone() else { continue };
        let tx = tx.clone();
        std::thread::spawn(move || {
            let out = Mutex::new(stream);
            let sink: Sink = Arc::new(move |v: &Value| {
                if let Ok(mut s) = out.lock() {
                    let _ = writeln!(s, "{v}");
                    let _ = s.flush();
                }
            });
            // The greeting: the screen as it is.
            if tx.send((json!({ "cmd": "state", "connected": true }), sink.clone())).is_err() {
                return;
            }
            pump(BufReader::new(read).lines(), &sink, &tx);
        });
    }
}

/// The `control` command; returns the exit code.
pub fn main(args: &[String]) -> i32 {
    let (listen_at, (win_w, win_h)) = match setup(args) {
        Ok(l) => l,
        Err(e) => {
            eprintln!("duel_ui control: {e}");
            return 2;
        }
    };
    let (tx, rx) = channel::<Cmd>();
    let listening = listen_at.is_some();
    if let Some(addr) = listen_at {
        match TcpListener::bind(&addr) {
            Ok(l) => {
                eprintln!("duel_ui control: listening on {}", l.local_addr().map_or(addr.clone(), |a| a.to_string()));
                let tx = tx.clone();
                std::thread::spawn(move || listen(l, tx));
            }
            Err(e) => {
                eprintln!("duel_ui control: can't listen on {addr}: {e}");
                return 2;
            }
        }
    }
    let stdout: Sink = Arc::new(|v: &Value| reply(v.clone()));
    std::thread::spawn(move || {
        pump(std::io::stdin().lock().lines(), &stdout, &tx);
        // Stdin closed: stop, unless clients come over the network (the
        // listener keeps the channel open).
        if !listening {
            let _ = tx.send((json!({ "cmd": "quit" }), stdout));
        }
    });
    gpui_kit::application().with_assets(gpui_kit::assets::Assets).run(move |cx| {
        gpui_kit::init(cx);
        crate::theme::apply(cx);
        cx.set_global(crate::widgets::nav::PadNav::default());
        let bounds = Bounds::centered(None, size(gpui_kit::px(win_w), gpui_kit::px(win_h)), cx);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            titlebar: Some(TitlebarOptions { title: Some(crate::TITLE.into()), ..Default::default() }),
            ..Default::default()
        };
        let opening = gpui_kit::open_window(options, cx, |_, cx| cx.new(|_| AppView::for_control()));
        cx.on_window_closed(|cx, _| cx.quit()).detach();
        cx.spawn(async move |cx| match opening.await {
            Ok((window, view)) => serve(window, view, rx, cx).await,
            Err(e) => {
                reply(json!({ "ok": false, "error": format!("can't open the window: {e:#}") }));
                cx.update(|cx| cx.quit());
            }
        })
        .detach();
    });
    0
}

/// Point the game at the sandbox, from the command line; the address to
/// listen on, if any, and the window's size.
fn setup(args: &[String]) -> Result<(Option<String>, (f32, f32)), String> {
    let mut saves = PathBuf::from("target/control/saves");
    let mut logs = PathBuf::from("target/control/logs");
    let mut from = None;
    let mut deck_up = false;
    let mut listen = None;
    let mut win = crate::scale::DESIGN;
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let mut value = || it.next().map(PathBuf::from).ok_or(format!("{a} needs a value"));
        match a.as_str() {
            "--saves" => saves = value()?,
            "--logs" => logs = value()?,
            "--from" => from = Some(value()?),
            "--deck-up" => deck_up = true,
            "--listen" => listen = Some(value()?.to_string_lossy().into_owned()),
            "--size" => {
                let v = value()?.to_string_lossy().into_owned();
                win = v
                    .split_once('x')
                    .and_then(|(w, h)| Some((w.parse().ok()?, h.parse().ok()?)))
                    .ok_or(format!("--size {v}: expected WxH, e.g. 1920x1080"))?;
            }
            _ => return Err(format!("unknown option {a}")),
        }
    }
    if let Some(from) = from {
        if saves.exists() {
            std::fs::remove_dir_all(&saves).map_err(|e| format!("{}: {e}", saves.display()))?;
        }
        copy_dir(&from, &saves)?;
    }
    std::fs::create_dir_all(&saves).map_err(|e| format!("{}: {e}", saves.display()))?;
    if deck_up {
        deck_up_runs(&saves)?;
    }
    std::fs::create_dir_all(&logs).map_err(|e| format!("{}: {e}", logs.display()))?;
    // SAFETY: still one thread; nothing has read the environment yet.
    unsafe {
        std::env::set_var("DUEL_SAVES", &saves);
        std::env::set_var("DUEL_LOGS", &logs);
    }
    Ok((listen, win))
}

/// `--deck-up`: every card in each Rogue run's trunk goes into its deck
/// (Extra Deck monsters into the Extra Deck), as far as copy limits and
/// deck sizes allow.
fn deck_up_runs(saves: &Path) -> Result<(), String> {
    use duel_core::{Mode, SaveStore};
    let db = crate::paths::load_db()?;
    let store = SaveStore::new(saves);
    for slot in 0..duel_core::save::SLOTS {
        for mode in Mode::ALL.into_iter().filter(|m| m.is_run()) {
            let Some(mut save) = store.load(mode, slot).map_err(|e| e.to_string())? else { continue };
            let trunk: Vec<_> = save.trunk.iter().flat_map(|(&id, &n)| std::iter::repeat_n(id, n as usize)).collect();
            let moved = trunk.into_iter().filter(|&id| save.add_to_deck(&db, id).is_ok()).count();
            store.save(&save).map_err(|e| e.to_string())?;
            eprintln!("{} slot {}: {moved} cards into the deck ({} main, {} extra)", mode.name(), slot + 1, save.deck.len(), save.extra.len());
        }
    }
    Ok(())
}

fn copy_dir(from: &Path, to: &Path) -> Result<(), String> {
    std::fs::create_dir_all(to).map_err(|e| format!("{}: {e}", to.display()))?;
    for entry in std::fs::read_dir(from).map_err(|e| format!("{}: {e}", from.display()))? {
        let entry = entry.map_err(|e| e.to_string())?;
        let (src, dst) = (entry.path(), to.join(entry.file_name()));
        if src.is_dir() {
            copy_dir(&src, &dst)?;
        } else {
            std::fs::copy(&src, &dst).map_err(|e| format!("{}: {e}", src.display()))?;
        }
    }
    Ok(())
}

/// One JSON line on stdout.
fn reply(v: Value) {
    let mut out = std::io::stdout().lock();
    let _ = writeln!(out, "{v}");
    let _ = out.flush();
}

async fn sleep(cx: &mut AsyncApp, d: Duration) {
    cx.background_executor().timer(d).await;
}

/// What the controller loop does each poll: a pending highlight lands
/// once its target is on screen.
fn settle(window: AnyWindowHandle, view: &Entity<AppView>, cx: &mut AsyncApp) {
    let _ = cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.control_settle(w, cx)));
}

/// Wait (up to `cap`) for nothing to move; whether it got still.
async fn idle(window: AnyWindowHandle, view: &Entity<AppView>, cap: Duration, cx: &mut AsyncApp) -> bool {
    // An input draws its first frame before anything says it's moving.
    sleep(cx, Duration::from_millis(60)).await;
    settle(window, view, cx);
    let start = Instant::now();
    while start.elapsed() < cap {
        settle(window, view, cx);
        if !view.update(cx, |v, cx| v.control_busy(cx)) {
            return true;
        }
        sleep(cx, POLL).await;
    }
    false
}

fn state(view: &Entity<AppView>, cx: &mut AsyncApp) -> Value {
    view.update(cx, |v, cx| v.control_state(cx))
}

fn button(name: &str) -> Option<PadButton> {
    Some(match name {
        "a" => PadButton::A,
        "b" => PadButton::B,
        "x" => PadButton::X,
        "y" => PadButton::Y,
        "start" => PadButton::Start,
        "select" => PadButton::Select,
        "lb" => PadButton::Lb,
        "rb" => PadButton::Rb,
        "lt" => PadButton::Lt,
        "rt" => PadButton::Rt,
        _ => return None,
    })
}

fn dir(name: &str) -> Option<Dir> {
    Some(match name {
        "up" => Dir::Up,
        "down" => Dir::Down,
        "left" => Dir::Left,
        "right" => Dir::Right,
        _ => return None,
    })
}

/// Send `events` to the game, then wait for it to be still.
async fn input(window: AnyWindowHandle, view: &Entity<AppView>, events: Vec<PadEvent>, cx: &mut AsyncApp) -> Result<Value, String> {
    for ev in events {
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.control_pad(ev, w, cx))).map_err(|e| e.to_string())?;
        sleep(cx, Duration::from_millis(30)).await;
        settle(window, view, cx);
    }
    let still = idle(window, view, IDLE_DEFAULT, cx).await;
    Ok(json!({ "still": still, "state": state(view, cx) }))
}

async fn serve(window: AnyWindowHandle, view: Entity<AppView>, rx: Receiver<Cmd>, cx: &mut AsyncApp) {
    idle(window, &view, IDLE_DEFAULT, cx).await;
    reply(json!({ "ready": true, "state": state(&view, cx) }));
    loop {
        let (cmd, sink) = match rx.try_recv() {
            Ok(c) => c,
            Err(TryRecvError::Empty) => {
                sleep(cx, POLL).await;
                continue;
            }
            Err(TryRecvError::Disconnected) => break,
        };
        let id = cmd.get("id").cloned();
        let name = cmd.get("cmd").and_then(Value::as_str).unwrap_or("").to_string();
        let times = cmd.get("times").and_then(Value::as_u64).unwrap_or(1).clamp(1, 200) as usize;
        let s = |k: &str| cmd.get(k).and_then(Value::as_str).map(str::to_string);
        let result: Result<Value, String> = match name.as_str() {
            "state" => Ok(state(&view, cx)),
            "press" => match s("button").as_deref().and_then(button) {
                Some(b) => match cmd.get("hold_ms").and_then(Value::as_u64) {
                    // Held down that long before it is let go (once).
                    Some(ms) => {
                        let _ = input(window, &view, vec![PadEvent::Press(b)], cx).await;
                        sleep(cx, Duration::from_millis(ms)).await;
                        input(window, &view, vec![PadEvent::Release(b)], cx).await
                    }
                    None if cmd.get("settle").and_then(Value::as_bool) == Some(false) => {
                        let pressed = [PadEvent::Press(b), PadEvent::Release(b)]
                            .into_iter()
                            .try_for_each(|ev| cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.control_pad(ev, w, cx))));
                        pressed.map(|()| json!({ "state": state(&view, cx) })).map_err(|e| e.to_string())
                    }
                    None => {
                        let evs = (0..times).flat_map(|_| [PadEvent::Press(b), PadEvent::Release(b)]).collect();
                        input(window, &view, evs, cx).await
                    }
                },
                None => Err("press needs \"button\": a, b, x, y, start, select, lb or rb".into()),
            },
            "nav" => match s("dir").as_deref().and_then(dir) {
                Some(d) => input(window, &view, vec![PadEvent::Nav(d); times], cx).await,
                None => Err("nav needs \"dir\": up, down, left or right".into()),
            },
            "focus" => match s("target") {
                Some(target) => {
                    let r = cx
                        .update_window(window, |_, w, cx| view.update(cx, |v, cx| v.control_focus(&target, w, cx)))
                        .map_err(|e| e.to_string())
                        .and_then(|r| r);
                    match (r, s("press").as_deref().map(button)) {
                        (Err(e), _) => Err(e),
                        (Ok(()), Some(None)) => Err("unknown \"press\" button".into()),
                        (Ok(()), Some(Some(b))) => input(window, &view, vec![PadEvent::Press(b), PadEvent::Release(b)], cx).await,
                        (Ok(()), None) => input(window, &view, vec![], cx).await,
                    }
                }
                None => Err("focus needs \"target\" (an id from the state's targets)".into()),
            },
            "scroll" => {
                let amount = cmd.get("amount").and_then(Value::as_f64).unwrap_or(-1.0) as f32;
                input(window, &view, vec![PadEvent::Scroll(amount); times], cx).await
            }
            "idle" => {
                let cap = cmd.get("timeout_ms").and_then(Value::as_u64).map_or(IDLE_DEFAULT, Duration::from_millis);
                let still = idle(window, &view, cap, cx).await;
                Ok(json!({ "still": still, "state": state(&view, cx) }))
            }
            "wait" => {
                sleep(cx, Duration::from_millis(cmd.get("ms").and_then(Value::as_u64).unwrap_or(100))).await;
                Ok(json!({}))
            }
            "shot" => match s("path") {
                Some(path) => {
                    if cmd.get("settle").and_then(Value::as_bool) != Some(false) {
                        idle(window, &view, IDLE_DEFAULT, cx).await;
                    }
                    capture(window, Path::new(&path), cx).await.map(|p| json!({ "path": p.display().to_string() }))
                }
                None => Err("shot needs \"path\"".into()),
            },
            "end_duel" => {
                let won = cmd.get("won").and_then(Value::as_bool).unwrap_or(true);
                match view.update(cx, |v, cx| v.control_end_duel(won, cx)) {
                    Ok(()) => {
                        let still = idle(window, &view, IDLE_DEFAULT, cx).await;
                        Ok(json!({ "still": still, "state": state(&view, cx) }))
                    }
                    Err(e) => Err(e),
                }
            }
            #[cfg(feature = "seed")]
            "seed" => {
                let path = PathBuf::from(cmd.get("path").and_then(Value::as_str).unwrap_or_default());
                let read = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()));
                match read.and_then(|t| serde_json::from_str::<Value>(&t).map_err(|e| e.to_string())) {
                    Ok(seed) => {
                        view.update(cx, |v, cx| {
                            v.seed_path = Some(path);
                            v.start_seed(&seed, cx)
                        });
                        let still = idle(window, &view, IDLE_DEFAULT, cx).await;
                        Ok(json!({ "still": still, "state": state(&view, cx) }))
                    }
                    Err(e) => Err(e),
                }
            }
            "quit" => {
                sink(&json!({ "id": id, "ok": true }));
                cx.update(|cx| cx.quit());
                break;
            }
            "bad" => Err(format!("not JSON: {}", s("error").unwrap_or_default())),
            other => Err(format!("unknown cmd {other:?}")),
        };
        let mut out = match result {
            Ok(Value::Object(m)) => Value::Object(m),
            Ok(v) => json!({ "result": v }),
            Err(e) => json!({ "error": e }),
        };
        let ok = out.get("error").is_none();
        out["ok"] = json!(ok);
        if let Some(id) = id {
            out["id"] = id;
        }
        if cmd.get("connected").is_some() {
            out["connected"] = json!(true);
        }
        sink(&out);
    }
}

/// The whole window as a PNG at `path`, through GPUI's offscreen readback.
async fn capture(window: AnyWindowHandle, path: &Path, cx: &mut AsyncApp) -> Result<PathBuf, String> {
    cx.update_window(window, |_, w, _| w.refresh()).map_err(|e| e.to_string())?;
    sleep(cx, Duration::from_millis(50)).await;
    let img = cx
        .update_window(window, |_, w, _| w.render_to_image())
        .map_err(|e| e.to_string())?
        .map_err(|e| format!("screenshot failed: {e:#}"))?;
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    img.save(path).map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(path.to_path_buf())
}
