//! The game updating itself on boot, from its GitHub releases (see
//! `duel_core::update`):
//! - [`boot`], before the window opens: deletes what the last update left
//!   and applies an update a past run staged but didn't finish;
//! - [`start`], as the window opens: checks for a newer version on a
//!   thread and, if there is one, downloads and applies it (the update
//!   screen shows how far it's got); then the game starts itself again.
//!
//! Only in builds with the `updater` feature, and never in debug builds
//! (unless `DUEL_UPDATE=1`), nor with `DUEL_NO_UPDATE` set, nor when the
//! game's folder has no `assets/` or can't be written to.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

/// The running game, as it was at start (an update moves it aside).
static EXE: OnceLock<Option<PathBuf>> = OnceLock::new();

fn exe() -> Option<PathBuf> {
    EXE.get_or_init(|| std::env::current_exe().ok()).clone()
}

/// The game's folder, when it may update.
pub fn root() -> Option<PathBuf> {
    if !cfg!(feature = "updater") || std::env::var_os("DUEL_NO_UPDATE").is_some() {
        return None;
    }
    if cfg!(debug_assertions) && std::env::var("DUEL_UPDATE").as_deref() != Ok("1") {
        return None;
    }
    let dir = exe()?.parent()?.to_path_buf();
    (dir.join("assets").is_dir() && writable(&dir)).then_some(dir)
}

fn writable(dir: &Path) -> bool {
    let probe = dir.join(".update-probe");
    let ok = std::fs::write(&probe, b"").is_ok();
    let _ = std::fs::remove_file(&probe);
    ok
}

/// The version this is: a release's tag (`v0.4.0`), else the commit.
pub fn version() -> String {
    duel_core::version::label().to_string()
}

/// Start the game again, with the same arguments.
pub fn relaunch() -> Result<(), String> {
    let exe = exe().ok_or("the game's own path is unknown")?;
    std::process::Command::new(&exe)
        .args(std::env::args_os().skip(1))
        .spawn()
        .map(|_| ())
        .map_err(|e| format!("starting {}: {e}", exe.display()))
}

/// Before the window opens: tidy up after the last update, and finish one
/// that was staged (then start the new version and exit).
pub fn boot() {
    let _ = exe();
    let Some(root) = root() else { return };
    #[cfg(feature = "updater")]
    {
        use duel_core::update;
        update::cleanup(&root);
        if update::is_staged(&root) {
            match update::apply(&root).and_then(|_| relaunch()) {
                Ok(()) => std::process::exit(0),
                Err(e) => eprintln!("[update] finishing the staged update: {e}"),
            }
        }
    }
    let _ = root;
}

/// How far the update has got (only ever Checking without the `updater`
/// feature).
#[cfg_attr(not(feature = "updater"), allow(dead_code))]
#[derive(Debug, Clone, PartialEq)]
pub enum Status {
    Checking,
    Downloading { version: String, done: u64, total: u64 },
    Installing { version: String },
    /// Applied: start the new version.
    Ready,
    /// No newer version, or it couldn't be checked (offline), or skipped.
    NoUpdate,
    Failed(String),
}

impl Status {
    /// Whether it can still be skipped (not once files are being moved).
    pub fn skippable(&self) -> bool {
        matches!(self, Status::Checking | Status::Downloading { .. })
    }
}

/// The update on its thread.
pub struct Job {
    status: Arc<Mutex<Status>>,
    cancel: Arc<AtomicBool>,
}

impl Job {
    pub fn status(&self) -> Status {
        self.status.lock().map(|s| s.clone()).unwrap_or(Status::NoUpdate)
    }

    /// Stop downloading (a part-download is deleted).
    pub fn skip(&self) {
        self.cancel.store(true, Ordering::Relaxed);
    }
}

/// Check for an update in `root` (pre-releases too with `allow_pre`) and
/// install it, on a thread.
pub fn start(root: PathBuf, allow_pre: bool) -> Job {
    let status = Arc::new(Mutex::new(Status::Checking));
    let cancel = Arc::new(AtomicBool::new(false));
    let (s, c) = (status.clone(), cancel.clone());
    let spawned = std::thread::Builder::new().name("update".into()).spawn(move || {
        let end = run(&root, allow_pre, &s, &c);
        if let Status::Failed(e) = &end {
            eprintln!("[update] {e}");
        }
        set(&s, end);
    });
    if spawned.is_err() {
        set(&status, Status::NoUpdate);
    }
    Job { status, cancel }
}

fn set(status: &Mutex<Status>, to: Status) {
    if let Ok(mut s) = status.lock() {
        *s = to;
    }
}

#[cfg(not(feature = "updater"))]
fn run(_: &Path, _: bool, _: &Mutex<Status>, _: &AtomicBool) -> Status {
    Status::NoUpdate
}

#[cfg(feature = "updater")]
fn run(root: &Path, allow_pre: bool, status: &Mutex<Status>, cancel: &AtomicBool) -> Status {
    use duel_core::update;
    let releases = match update::fetch_releases() {
        Ok(r) => r,
        // Offline, or GitHub unreachable: play on.
        Err(e) => {
            eprintln!("[update] {e}");
            return Status::NoUpdate;
        }
    };
    let Some(plan) = update::plan(&update::current(), &releases, allow_pre) else { return Status::NoUpdate };
    if cancel.load(Ordering::Relaxed) {
        return Status::NoUpdate;
    }
    let version = format!("v{}", plan.version);
    set(status, Status::Downloading { version: version.clone(), done: 0, total: plan.size() });
    let staged = update::stage(&plan, root, &update::Http, &mut |done, total| {
        set(status, Status::Downloading { version: version.clone(), done, total });
        !cancel.load(Ordering::Relaxed)
    });
    if let Err(e) = staged {
        update::discard(root);
        return if e == update::CANCELLED { Status::NoUpdate } else { Status::Failed(e) };
    }
    set(status, Status::Installing { version });
    match update::apply(root) {
        Ok(_) => Status::Ready,
        // Staged still: the next boot finishes it.
        Err(e) => Status::Failed(e),
    }
}
