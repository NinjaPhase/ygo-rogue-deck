//! Runs Lua scenario scripts (`core/scenarios/`) on the duel screen and takes
//! screenshots where they say, then writes an HTML report.
//!
//! ```text
//! duel_ui scenario <file|dir> [--headed] [--out DIR] [--step-ms N] [--hold] [--open]
//! ```
//!
//! Headless (the default) needs no window: the board is drawn offscreen
//! with a clock that jumps ahead, so a run takes seconds. `--headed` opens
//! the game window and plays each script at a watchable pace (see
//! `headed.rs`). Only built with the `scenario` feature.

#[cfg(feature = "scenario")]
pub mod headed;
pub mod report;

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use duel_core::scenario::{self, Host, Meta, Report, RunOptions, ShotAt};
use duel_core::{Action, CardId, Duel, Event};

use crate::screens::duel::hud_view::{build_hud, fx_view};
use crate::paths::{self, Paths, load_ai, load_db, path_from};
use crate::battle::Battle;
use crate::scene::{Renderer, View};

/// The size pictures are taken at (the Steam Deck's screen).
pub const SIZE: (usize, usize) = (1280, 800);
/// How far the clock jumps per step while effects play out.
const FRAME: Duration = Duration::from_millis(50);

/// What the command line asked for.
#[derive(Debug, Clone, PartialEq)]
pub struct Options {
    pub path: PathBuf,
    pub out: PathBuf,
    pub headed: bool,
    /// Headed: the pause after each step.
    pub step_ms: u64,
    /// Headed: keep the window open at the end.
    pub hold: bool,
    /// Open the report in a browser at the end.
    pub open: bool,
}

pub const USAGE: &str = "usage: duel_ui scenario <file|dir> [--headed] [--out DIR] [--step-ms N] [--hold] [--open]";

/// Parse the arguments after `scenario`.
pub fn parse_args(args: &[String]) -> Result<Options, String> {
    let mut path = None;
    let mut o = Options {
        path: PathBuf::new(),
        out: path_from("DUEL_SCENARIO_OUT", "target/scenario-shots"),
        headed: false,
        step_ms: 600,
        hold: false,
        open: false,
    };
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--headed" => o.headed = true,
            "--hold" => o.hold = true,
            "--open" => o.open = true,
            "--out" => o.out = it.next().ok_or("--out needs a directory")?.into(),
            "--step-ms" => {
                let v = it.next().ok_or("--step-ms needs a number")?;
                o.step_ms = v.parse().map_err(|_| format!("--step-ms: {v:?} is not a number"))?;
            }
            flag if flag.starts_with("--") => return Err(format!("unknown option {flag}")),
            p if path.is_none() => path = Some(PathBuf::from(p)),
            extra => return Err(format!("unexpected argument {extra:?}")),
        }
    }
    o.path = path.ok_or("which scenario file or folder?")?;
    Ok(o)
}

pub(crate) fn run_options() -> RunOptions {
    RunOptions { ai_path: Some(paths::ai_file()) }
}

pub(crate) fn new_renderer() -> Result<Renderer, String> {
    let paths = Paths::from_env();
    Renderer::new(&paths.skin, &paths.img)
}

/// A folder name for a script: its path under `root`, `/` as `-`.
pub fn scenario_slug(root: &Path, file: &Path) -> String {
    let rel = file.strip_prefix(root).unwrap_or(file).with_extension("");
    let s = rel.to_string_lossy().replace(['/', '\\'], "-");
    if s.is_empty() { slug(&file.file_stem().unwrap_or_default().to_string_lossy()) } else { s }
}

/// `"Before the attack!"` -> `before-the-attack`.
pub fn slug(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c.to_ascii_lowercase());
        } else if !out.ends_with('-') && !out.is_empty() {
            out.push('-');
        }
    }
    out.trim_end_matches('-').to_string()
}

/// Every card id anywhere in `duel` (for loading their art).
pub(crate) fn all_cards(duel: &Duel) -> Vec<CardId> {
    let mut ids = Vec::new();
    for p in &duel.players {
        ids.extend(p.hand.iter().chain(&p.deck).chain(&p.graveyard).chain(&p.banished).chain(&p.extra));
        ids.extend(p.monsters.iter().chain(&p.spell_traps).chain(std::iter::once(&p.field_zone)).flatten().map(|f| f.card));
    }
    ids.sort_unstable();
    ids.dedup();
    ids
}

/// Save a BGRA canvas as a PNG.
pub(crate) fn save_bgra(w: usize, h: usize, mut px: Vec<u8>, path: &Path) -> Result<(), String> {
    for p in px.as_chunks_mut::<4>().0 {
        p.swap(0, 2);
    }
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    image::RgbaImage::from_raw(w as u32, h as u32, px)
        .ok_or("bad canvas size")?
        .save(path)
        .map_err(|e| format!("{}: {e}", path.display()))
}

/// Runs scripts on the duel screen without a window.
pub struct HeadlessHost {
    renderer: Renderer,
    battle: Option<Battle>,
    /// The scenario's clock: jumps ahead instead of waiting.
    now: Instant,
    pictures: Pictures,
}

/// What becomes of the pictures a script takes.
enum Pictures {
    /// Saved in this folder (the scenario's own).
    Saved(PathBuf),
    /// Checked and dropped, nothing written: what was wrong with them.
    #[cfg(test)]
    Checked(Vec<String>),
}

impl HeadlessHost {
    fn new(renderer: Renderer, pictures: Pictures) -> Self {
        Self { renderer, battle: None, now: Instant::now(), pictures }
    }

    fn battle(&mut self) -> &mut Battle {
        self.battle.as_mut().expect("scenario{} has set up the duel")
    }

    /// Start effects and card flights that are due now.
    fn pump(&mut self) {
        let now = self.now;
        let Some(b) = self.battle.as_mut() else { return };
        for play in b.plays.drain(..) {
            self.renderer.play_at(&play, now);
        }
        b.fx.update(now);
        for g in b.fx.take_moves() {
            self.renderer.send_to_pile_at(&g, now);
        }
        for d in b.fx.take_draws() {
            self.renderer.draw_card_at(&d, now);
        }
        b.fx.take_sounds();
        b.fx.take_mixed();
    }

    /// Play every queued effect to its end.
    fn settle_fx(&mut self) {
        for _ in 0..20_000 {
            self.pump();
            if !self.battle().fx.busy() {
                return;
            }
            self.now += FRAME;
        }
    }

    fn render(&mut self) -> Result<(Vec<u8>, bool), String> {
        let now = self.now;
        let b = self.battle.as_ref().expect("scenario{} has set up the duel");
        let selectable = b.selectable();
        let mut frame = self.renderer.render_at(SIZE.0, SIZE.1, &View {
            duel: &b.duel,
            hover: b.hover,
            selectable: &selectable,
            selected: &[],
            hand_pick: false,
            hand_flash: false,
            attackers: &[],
            pad_focus: None,
            target_pulse: None,
            fx: fx_view(b, now),
            hud: Some(build_hud(b, now)),
            scale: 1.0,
        }, now)?;
        if let Some(over) = &frame.over {
            frame.field.lay(over);
        }
        Ok((frame.field.px, frame.moving))
    }
}

impl Host for HeadlessHost {
    fn begin(&mut self, duel: Duel, meta: &Meta) -> Result<(), String> {
        // The HUD reads Shadow Duel mode from the theme.
        crate::theme::set_shadow(meta.shadow);
        self.renderer.preload(all_cards(&duel));
        let mut b = Battle::new(duel, Vec::new(), load_ai()?, "Opponent".into());
        b.scripted = true;
        self.battle = Some(b);
        Ok(())
    }

    fn duel(&self) -> &Duel {
        &self.battle.as_ref().expect("scenario{} has set up the duel").duel
    }

    fn set_full_chain(&mut self, player: duel_core::PlayerId, on: bool) {
        self.battle().duel.set_full_chain(player, on);
    }

    fn apply(&mut self, a: Action) -> Result<Vec<Event>, String> {
        // What the last step started plays out first, as on screen.
        self.settle_fx();
        self.battle().apply_events(a)
    }

    fn settle(&mut self) {
        self.settle_fx();
    }

    fn hover(&mut self, r: Option<duel_core::CardRef>) {
        self.battle().hover = r;
    }

    fn screenshot(&mut self, n: usize, name: &str, at: ShotAt) -> Result<Option<PathBuf>, String> {
        if let ShotAt::After(d) = at {
            let end = self.now + d;
            while self.now < end {
                self.now += FRAME.min(end - self.now);
                self.pump();
                self.render()?;
            }
        } else {
            self.settle_fx();
            // Then let cards finish flying.
            for _ in 0..200 {
                let (_, moving) = self.render()?;
                if !moving {
                    break;
                }
                self.now += FRAME;
                self.pump();
            }
        }
        let (px, _) = self.render()?;
        match &mut self.pictures {
            Pictures::Saved(dir) => {
                let path = dir.join(format!("{n:02}-{}.png", slug(name)));
                save_bgra(SIZE.0, SIZE.1, px, &path)?;
                Ok(Some(path))
            }
            #[cfg(test)]
            Pictures::Checked(wrong) => {
                // Kept apart from the script's own failure: one with a
                // `known_bug` is expected to fail, but not to draw nothing.
                wrong.extend(picture_fault(&px).map(|w| format!("picture {n} ({name}) {w}")));
                Ok(None)
            }
        }
    }
}

/// What is wrong with a BGRA picture of the duel screen, if anything.
#[cfg(test)]
fn picture_fault(px: &[u8]) -> Option<String> {
    let (all, rest) = px.as_chunks::<4>();
    if !rest.is_empty() || all.len() != SIZE.0 * SIZE.1 {
        return Some(format!("is {} bytes, not {}x{}", px.len(), SIZE.0, SIZE.1));
    }
    if all.iter().any(|p| p[3] != 255) {
        return Some("isn't opaque".into());
    }
    all.iter().all(|p| *p == all[0]).then(|| "is blank".into())
}

/// Run every script under `opts.path` headless, saving pictures under
/// `opts.out`.
pub fn run_headless(opts: &Options) -> Result<Vec<Report>, String> {
    let db = load_db()?;
    let scripts = scenario::find_scripts(&opts.path).map_err(|e| format!("{}: {e}", opts.path.display()))?;
    if scripts.is_empty() {
        return Err(format!("no .lua scenarios in {}", opts.path.display()));
    }
    let root = if opts.path.is_file() { opts.path.parent().unwrap_or(Path::new("")) } else { &opts.path };
    let mut host = HeadlessHost::new(new_renderer()?, Pictures::Saved(PathBuf::new()));
    let mut reports = Vec::new();
    for file in &scripts {
        let dir = opts.out.join(scenario_slug(root, file));
        // Old pictures of this scenario would mix with the new ones.
        let _ = std::fs::remove_dir_all(&dir);
        host.pictures = Pictures::Saved(dir);
        let report = scenario::run_file(&db, file, &mut host, &run_options());
        print_line(&report);
        reports.push(report);
    }
    Ok(reports)
}

pub(crate) fn print_line(r: &Report) {
    let why = match (&r.failure, &r.meta.known_bug) {
        (Some(f), _) => format!(" ({}{})", f.line.map(|l| format!("line {l}: ")).unwrap_or_default(), f.message),
        (None, Some(bug)) => format!(" (known bug no longer happens: {bug})"),
        _ => String::new(),
    };
    println!("{:<5} {}{why}", r.status.label(), r.file.display());
}

/// The `scenario` command: run, report, and the process exit code.
pub fn main(args: &[String]) -> i32 {
    let opts = match parse_args(args) {
        Ok(o) => o,
        Err(e) => {
            eprintln!("{e}\n{USAGE}");
            return 2;
        }
    };
    let started = report::now_utc();
    let reports = if opts.headed {
        #[cfg(feature = "scenario")]
        {
            headed::run(&opts)
        }
        #[cfg(not(feature = "scenario"))]
        {
            Err("headed runs need the scenario feature".to_string())
        }
    } else {
        run_headless(&opts)
    };
    let reports = match reports {
        Ok(r) => r,
        Err(e) => {
            eprintln!("scenario run failed: {e}");
            return 1;
        }
    };
    let info = report::RunInfo {
        mode: if opts.headed { "headed" } else { "headless" }.into(),
        started,
        commit: report::git_commit(),
    };
    let page = match report::write(&opts.out, &reports, &info) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("can't write the report: {e}");
            return 1;
        }
    };
    let bad = reports.iter().filter(|r| r.status.is_bad()).count();
    println!("{} scenario(s), {bad} bad. Report: {}", reports.len(), page.display());
    if opts.open {
        report::open_in_browser(&page);
    }
    i32::from(bad > 0)
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;
    use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

    use super::*;
    use duel_core::scenario::Status;

    use crate::paths::ROOT;

    #[test]
    fn parses_the_command_line() {
        let args: Vec<String> = ["scenarios/edge", "--headed", "--out", "x", "--step-ms", "200", "--hold", "--open"]
            .map(String::from)
            .to_vec();
        let o = parse_args(&args).unwrap();
        assert_eq!(o.path, PathBuf::from("scenarios/edge"));
        assert_eq!(o.out, PathBuf::from("x"));
        assert!(o.headed && o.hold && o.open);
        assert_eq!(o.step_ms, 200);
        assert!(parse_args(&[]).is_err());
        assert!(parse_args(&["a".into(), "--nope".into()]).is_err());
    }

    #[test]
    fn slugs_are_file_friendly() {
        assert_eq!(slug("Before the attack!"), "before-the-attack");
        assert_eq!(slug("  Man-Eater picks  "), "man-eater-picks");
        assert_eq!(scenario_slug(Path::new("scenarios"), Path::new("scenarios/edge/x.lua")), "edge-x");
    }

    #[test]
    fn a_bad_picture_is_noticed() {
        let blank = [1, 2, 3, 255].repeat(SIZE.0 * SIZE.1);
        assert_eq!(picture_fault(&blank).as_deref(), Some("is blank"));
        let mut px = blank.clone();
        px[0] = 9;
        assert_eq!(picture_fault(&px), None);
        px[7] = 254;
        assert_eq!(picture_fault(&px).as_deref(), Some("isn't opaque"));
        assert!(picture_fault(&blank[4..]).is_some(), "too small");
    }

    /// A renderer with the art, or, where there is none (it's supplied
    /// separately), with plain pictures standing in for the field's.
    fn any_renderer() -> Renderer {
        let paths = Paths::from_env();
        if paths.skin.is_dir() {
            return new_renderer().unwrap();
        }
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let skin = std::env::temp_dir().join(format!("duel-skin-{}-{}", std::process::id(), NEXT.fetch_add(1, Relaxed)));
        std::fs::create_dir_all(&skin).unwrap();
        for (i, name) in ["cover", "bg", "field", "attack", "act", "unknown"].iter().enumerate() {
            let grey = image::Rgba([40 + 30 * i as u8, 60, 90, 255]);
            image::RgbaImage::from_pixel(8, 8, grey).save(skin.join(format!("{name}.png"))).unwrap();
        }
        let r = Renderer::new(&skin, &paths.img);
        let _ = std::fs::remove_dir_all(&skin);
        r.unwrap()
    }

    /// Every scenario on the duel screen, headless (needs a GPU, or a driver
    /// that does without one). Its pictures are checked as they are drawn
    /// and nothing is written; to look at them, run the `scenario` command
    /// (see `core/scenarios/README.md`).
    #[test]
    fn every_scenario_runs_on_the_duel_screen() {
        /// Scripts at once, each thread with its own renderer.
        const THREADS: usize = 4;
        let db = load_db().unwrap();
        let scripts = scenario::find_scripts(Path::new(&format!("{ROOT}/core/scenarios"))).unwrap();
        assert!(!scripts.is_empty(), "no scenarios found");
        let next = AtomicUsize::new(0);
        let (passed, bad) = (AtomicUsize::new(0), Mutex::new(Vec::new()));
        std::thread::scope(|s| {
            for _ in 0..THREADS {
                s.spawn(|| {
                    let mut host = HeadlessHost::new(any_renderer(), Pictures::Checked(Vec::new()));
                    while let Some(file) = scripts.get(next.fetch_add(1, Relaxed)) {
                        host.pictures = Pictures::Checked(Vec::new());
                        let r = scenario::run_file(&db, file, &mut host, &run_options());
                        if r.status == Status::Pass {
                            passed.fetch_add(1, Relaxed);
                        }
                        let mut bad = bad.lock().unwrap();
                        if r.status.is_bad() {
                            bad.push(format!("{} {}\n{}", r.status.label(), file.display(), r.timeline()));
                        }
                        if let Pictures::Checked(wrong) = &host.pictures {
                            bad.extend(wrong.iter().map(|w| format!("{}: {w}", file.display())));
                        }
                    }
                });
            }
        });
        let bad = bad.into_inner().unwrap();
        assert!(bad.is_empty(), "{}", bad.join("\n"));
        assert!(passed.into_inner() > 0);
    }
}
