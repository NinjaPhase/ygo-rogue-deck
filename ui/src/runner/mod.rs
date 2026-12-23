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
    /// Where this scenario's pictures go.
    pub dir: PathBuf,
}

impl HeadlessHost {
    pub fn new() -> Result<Self, String> {
        Ok(Self { renderer: new_renderer()?, battle: None, now: Instant::now(), dir: PathBuf::new() })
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
        let path = self.dir.join(format!("{n:02}-{}.png", slug(name)));
        save_bgra(SIZE.0, SIZE.1, px, &path)?;
        Ok(Some(path))
    }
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
    let mut host = HeadlessHost::new()?;
    let mut reports = Vec::new();
    for file in &scripts {
        host.dir = opts.out.join(scenario_slug(root, file));
        // Old pictures of this scenario would mix with the new ones.
        let _ = std::fs::remove_dir_all(&host.dir);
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

    /// Every scenario on the duel screen, headless, with real pictures
    /// (needs a GPU, like the scene's render tests). Pictures and the report
    /// go to `target/scenario-shots`.
    #[test]
    fn every_scenario_runs_headless_with_pictures() {
        // The field is drawn with the art, supplied separately.
        if !Path::new(&format!("{ROOT}/assets/textures/linkevo/Textures")).is_dir() {
            return;
        }
        let out = PathBuf::from(format!("{ROOT}/target/scenario-shots"));
        let opts = Options {
            path: PathBuf::from(format!("{ROOT}/core/scenarios")),
            out: out.clone(),
            headed: false,
            step_ms: 0,
            hold: false,
            open: false,
        };
        let reports = run_headless(&opts).unwrap();
        let info = report::RunInfo { mode: "headless".into(), started: report::now_utc(), commit: None };
        let page = report::write(&out, &reports, &info).unwrap();
        let html = std::fs::read_to_string(&page).unwrap();
        let mut bad = Vec::new();
        for r in &reports {
            if r.status.is_bad() {
                bad.push(format!("{} {}\n{}", r.status.label(), r.file.display(), r.timeline()));
            }
            assert!(html.contains(&report::escape(&r.meta.name)), "report lists {}", r.meta.name);
            for shot in r.steps.iter().filter_map(|s| s.shot.as_ref()) {
                let img = image::open(shot).unwrap().to_rgba8();
                assert_eq!((img.width() as usize, img.height() as usize), SIZE);
                let px: Vec<_> = img.pixels().collect();
                assert!(px.iter().all(|p| p[3] == 255), "{} is opaque", shot.display());
                assert!(px.iter().any(|p| *p != px[0]), "{} is not blank", shot.display());
                let rel = shot.strip_prefix(&out).unwrap().to_string_lossy().replace('\\', "/");
                assert!(html.contains(&format!("src=\"{rel}\"")), "report shows {rel}");
            }
        }
        assert!(reports.iter().any(|r| r.status == Status::Pass));
        assert!(bad.is_empty(), "{}", bad.join("\n"));
    }
}
