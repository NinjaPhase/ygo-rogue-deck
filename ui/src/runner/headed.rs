//! `duel_ui scenario --headed`: the scripts play in the game window at a
//! pace you can watch.
//!
//! The Lua scripts run on their own thread with a [`RemoteHost`]. Each
//! request goes to a task on the UI thread, which waits for the screen to be
//! still, applies it through the duel screen (as a click would), and answers
//! with a copy of the duel. Lua never blocks the UI.
//!
//! It is silent: no music, no sound effects, no controller.
//!
//! Screenshots are of the whole window, overlays included, through GPUI's
//! offscreen readback: build with `--features capture`. Without it the run
//! still plays, but takes no pictures.

use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, Sender, TryRecvError, channel};
use std::time::{Duration, Instant};

use duel_core::scenario::{self, Host, Meta, Report, ShotAt};
use duel_core::{Action, Duel, Event, PlayerId};
use gpui_kit::*;

use super::{Options, print_line, run_options, scenario_slug, slug};
use crate::paths::{load_ai, load_db};
use crate::app::AppView;
use crate::battle::Battle;

/// How long to wait for the screen to be still before going on anyway.
const IDLE_CAP: Duration = Duration::from_secs(20);
const POLL: Duration = Duration::from_millis(16);

enum Req {
    /// The duel, and whether it is shown as a Shadow Duel.
    Begin(Box<Duel>, bool),
    Apply(Action),
    FullChain(PlayerId, bool),
    /// Point at a card (its info opens).
    Hover(Option<duel_core::CardRef>),
    Settle,
    Shot { path: PathBuf, at: ShotAt },
    /// Every script has run.
    Finished,
}

enum Resp {
    Duel(Box<Duel>),
    Applied(Result<Vec<Event>, String>, Box<Duel>),
    Shot(Result<Option<PathBuf>, String>),
    Ok,
    Failed(String),
}

/// The script thread's side: a copy of the duel, kept in step with the
/// one on screen.
struct RemoteHost {
    tx: Sender<Req>,
    rx: Receiver<Resp>,
    duel: Option<Duel>,
    dir: PathBuf,
}

const CLOSED: &str = "the window was closed";

impl RemoteHost {
    fn ask(&self, req: Req) -> Result<Resp, String> {
        self.tx.send(req).map_err(|_| CLOSED.to_string())?;
        self.rx.recv().map_err(|_| CLOSED.to_string())
    }
}

impl Host for RemoteHost {
    fn begin(&mut self, duel: Duel, meta: &Meta) -> Result<(), String> {
        match self.ask(Req::Begin(Box::new(duel), meta.shadow))? {
            Resp::Duel(d) => {
                self.duel = Some(*d);
                Ok(())
            }
            Resp::Failed(e) => Err(e),
            _ => Err("unexpected answer from the window".into()),
        }
    }

    fn duel(&self) -> &Duel {
        self.duel.as_ref().expect("scenario{} has set up the duel")
    }

    fn set_full_chain(&mut self, player: PlayerId, on: bool) {
        if let Ok(Resp::Duel(d)) = self.ask(Req::FullChain(player, on)) {
            self.duel = Some(*d);
        }
    }

    fn hover(&mut self, r: Option<duel_core::CardRef>) {
        let _ = self.ask(Req::Hover(r));
    }

    fn apply(&mut self, a: Action) -> Result<Vec<Event>, String> {
        match self.ask(Req::Apply(a))? {
            Resp::Applied(r, d) => {
                self.duel = Some(*d);
                r
            }
            Resp::Failed(e) => Err(e),
            _ => Err("unexpected answer from the window".into()),
        }
    }

    fn settle(&mut self) {
        let _ = self.ask(Req::Settle);
    }

    fn screenshot(&mut self, n: usize, name: &str, at: ShotAt) -> Result<Option<PathBuf>, String> {
        let path = self.dir.join(format!("{n:02}-{}.png", slug(name)));
        match self.ask(Req::Shot { path, at })? {
            Resp::Shot(r) => r,
            Resp::Failed(e) => Err(e),
            _ => Err("unexpected answer from the window".into()),
        }
    }
}

/// Run the scripts in the game window; returns once it closes.
pub fn run(opts: &Options) -> Result<Vec<Report>, String> {
    let db = load_db()?;
    let scripts = scenario::find_scripts(&opts.path).map_err(|e| format!("{}: {e}", opts.path.display()))?;
    if scripts.is_empty() {
        return Err(format!("no .lua scenarios in {}", opts.path.display()));
    }
    let root = if opts.path.is_file() { opts.path.parent().unwrap_or(Path::new("")).to_path_buf() } else { opts.path.clone() };
    let out = opts.out.clone();
    let (req_tx, req_rx) = channel();
    let (resp_tx, resp_rx) = channel();
    let worker = std::thread::spawn(move || {
        let mut host = RemoteHost { tx: req_tx, rx: resp_rx, duel: None, dir: PathBuf::new() };
        let mut reports = Vec::new();
        for file in &scripts {
            host.dir = out.join(scenario_slug(&root, file));
            let _ = std::fs::remove_dir_all(&host.dir);
            host.duel = None;
            let report = scenario::run_file(&db, file, &mut host, &run_options());
            print_line(&report);
            let closed = report.failure.as_ref().is_some_and(|f| f.message.contains(CLOSED));
            reports.push(report);
            if closed {
                break;
            }
        }
        let _ = host.tx.send(Req::Finished);
        reports
    });

    let pace = Duration::from_millis(opts.step_ms);
    let hold = opts.hold;
    gpui_kit::application().with_assets(gpui_kit::assets::Assets).run(move |cx| {
        gpui_kit::init(cx);
        crate::theme::apply(cx);
        cx.set_global(crate::widgets::nav::PadNav::default());
        let bounds = Bounds::centered(None, size(px(1280.), px(800.)), cx);
        let options = WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), ..Default::default() };
        let opening = gpui_kit::open_window(options, cx, |_, cx| cx.new(|_| AppView::for_scenarios()));
        cx.on_window_closed(|cx, _| cx.quit()).detach();
        cx.spawn(async move |cx| {
            match opening.await {
                Ok((window, view)) => drive(window, view, req_rx, resp_tx, pace, hold, cx).await,
                Err(e) => {
                    eprintln!("can't open the window: {e:#}");
                    cx.update(|cx| cx.quit());
                }
            }
        })
        .detach();
    });
    worker.join().map_err(|_| "the script thread panicked".to_string())
}

async fn sleep(cx: &mut AsyncApp, d: Duration) {
    cx.background_executor().timer(d).await;
}

/// Wait until no effect plays and no card moves on screen.
async fn wait_idle(view: &Entity<AppView>, cx: &mut AsyncApp) {
    // The step just applied draws its first frame before `animating` says so.
    sleep(cx, Duration::from_millis(60)).await;
    let start = Instant::now();
    while start.elapsed() < IDLE_CAP && view.update(cx, |v, _| v.scene_busy()) {
        sleep(cx, POLL).await;
    }
}

async fn drive(
    window: AnyWindowHandle,
    view: Entity<AppView>,
    rx: Receiver<Req>,
    tx: Sender<Resp>,
    pace: Duration,
    hold: bool,
    cx: &mut AsyncApp,
) {
    let mut last = Instant::now();
    loop {
        let req = match rx.try_recv() {
            Ok(r) => r,
            Err(TryRecvError::Empty) => {
                sleep(cx, POLL).await;
                continue;
            }
            Err(TryRecvError::Disconnected) => break,
        };
        let resp = match req {
            Req::Begin(duel, shadow) => {
                // Between scenarios, a moment to see the last one end.
                sleep(cx, pace).await;
                let shown = match load_ai() {
                    Ok(ai) => view.update(cx, |v, cx| {
                        v.scenario_shadow = shadow;
                        let r = v.show_scenario(Battle::new(*duel, Vec::new(), ai, "Opponent".into()), cx);
                        cx.notify();
                        r.map(|()| v.scenario_battle().map(|b| b.duel.clone()))
                    }),
                    Err(e) => Err(e),
                };
                wait_idle(&view, cx).await;
                last = Instant::now();
                match shown {
                    Ok(Some(d)) => Resp::Duel(Box::new(d)),
                    Ok(None) => Resp::Failed("the duel isn't on screen".into()),
                    Err(e) => Resp::Failed(e),
                }
            }
            Req::Apply(a) => {
                wait_idle(&view, cx).await;
                // A watchable pace: at least `pace` between steps.
                if let Some(rest) = pace.checked_sub(last.elapsed()) {
                    sleep(cx, rest).await;
                }
                let r = view.update(cx, |v, cx| {
                    let r = v.scenario_battle().map(|b| (b.apply_events(a), b.duel.clone()));
                    cx.notify();
                    r
                });
                last = Instant::now();
                match r {
                    Some((r, d)) => Resp::Applied(r, Box::new(d)),
                    None => Resp::Failed("the duel isn't on screen".into()),
                }
            }
            Req::Hover(r) => {
                view.update(cx, |v, cx| {
                    if let Some(b) = v.scenario_battle() {
                        b.set_hover(r);
                        cx.notify();
                    }
                });
                Resp::Ok
            }
            Req::FullChain(p, on) => {
                let d = view.update(cx, |v, _| {
                    v.scenario_battle().map(|b| {
                        b.duel.set_full_chain(p, on);
                        b.duel.clone()
                    })
                });
                match d {
                    Some(d) => Resp::Duel(Box::new(d)),
                    None => Resp::Failed("the duel isn't on screen".into()),
                }
            }
            Req::Settle => {
                wait_idle(&view, cx).await;
                Resp::Ok
            }
            Req::Shot { path, at } => {
                match at {
                    ShotAt::Settled => wait_idle(&view, cx).await,
                    ShotAt::After(d) => sleep(cx, d).await,
                }
                Resp::Shot(capture(window, &path, cx).await)
            }
            Req::Finished => {
                if !hold {
                    cx.update(|cx| cx.quit());
                }
                break;
            }
        };
        if tx.send(resp).is_err() {
            break;
        }
    }
}

/// The whole window as a PNG at `path`.
#[cfg(feature = "capture")]
async fn capture(window: AnyWindowHandle, path: &Path, cx: &mut AsyncApp) -> Result<Option<PathBuf>, String> {
    // Draw a fresh frame first.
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
    Ok(Some(path.to_path_buf()))
}

#[cfg(not(feature = "capture"))]
async fn capture(_window: AnyWindowHandle, _path: &Path, _cx: &mut AsyncApp) -> Result<Option<PathBuf>, String> {
    use std::sync::atomic::{AtomicBool, Ordering};
    static WARNED: AtomicBool = AtomicBool::new(false);
    if !WARNED.swap(true, Ordering::Relaxed) {
        eprintln!("headed screenshots need `--features capture`; this run takes none");
    }
    Ok(None)
}
