//! `duel_ui seed <file.json>`: the game, opened straight into the Rogue duel
//! a seed file sets up, for you to play (the AI plays the opponent). A dev
//! tool (the `seed` feature); the file format is in `docs/SEEDS.md`.
//!
//! ```text
//! duel_ui seed <file.json> [--saves DIR] [--logs DIR]
//! ```
//!
//! It plays in a sandbox: saves in `--saves` (default `target/seed/saves`,
//! emptied each time, with your `saves/settings.txt` copied in) and duel
//! logs in `--logs` (default `target/seed/logs`), never sent anywhere. After
//! the duel the run carries on as a run would (rewards, the shop...).

use std::path::PathBuf;

use gpui_kit::*;

use crate::app::AppView;

pub const USAGE: &str = "usage: duel_ui seed <file.json> [--saves DIR] [--logs DIR]";

/// The `seed` command; returns the exit code.
pub fn main(args: &[String]) -> i32 {
    let (seed, path) = match setup(args) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("duel_ui seed: {e}\n{USAGE}");
            return 2;
        }
    };
    gpui_kit::application().with_assets(gpui_kit::assets::Assets).run(move |cx| {
        gpui_kit::init(cx);
        crate::theme::apply(cx);
        cx.set_global(crate::widgets::nav::PadNav::default());
        let (w, h) = crate::scale::window_size(cx.primary_display().map(|d| d.visible_bounds().size));
        let bounds = Bounds::centered(None, size(px(w), px(h)), cx);
        let window_bounds = if crate::settings::Settings::load().fullscreen {
            WindowBounds::Fullscreen(bounds)
        } else {
            WindowBounds::Windowed(bounds)
        };
        let options = WindowOptions {
            window_bounds: Some(window_bounds),
            titlebar: Some(TitlebarOptions { title: Some(crate::TITLE.into()), ..Default::default() }),
            ..Default::default()
        };
        let opening = gpui_kit::open_window(options, cx, |_, cx| {
            cx.new(|_| {
                let mut view = AppView::new();
                view.telemetry.enabled = false;
                view
            })
        });
        cx.on_window_closed(|cx, _| cx.quit()).detach();
        cx.spawn(async move |cx| match opening.await {
            Ok((_, view)) => {
                let _ = view.update(cx, |v, cx| {
                    v.seed_path = Some(path);
                    v.start_seed(&seed, cx)
                });
            }
            Err(e) => {
                eprintln!("duel_ui seed: can't open the window: {e:#}");
                cx.update(|cx| cx.quit());
            }
        })
        .detach();
    });
    0
}

/// Read the seed file (and keep its path) and point the game at the
/// sandbox.
fn setup(args: &[String]) -> Result<(serde_json::Value, PathBuf), String> {
    let mut file = None;
    let mut saves = PathBuf::from("target/seed/saves");
    let mut logs = PathBuf::from("target/seed/logs");
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let mut value = || it.next().map(PathBuf::from).ok_or(format!("{a} needs a value"));
        match a.as_str() {
            "--saves" => saves = value()?,
            "--logs" => logs = value()?,
            s if s.starts_with("--") => return Err(format!("unknown option {s}")),
            _ if file.is_some() => return Err("one seed file at a time".into()),
            _ => file = Some(PathBuf::from(a)),
        }
    }
    let file = file.ok_or("which seed file?")?;
    let text = std::fs::read_to_string(&file).map_err(|e| format!("{}: {e}", file.display()))?;
    let seed = serde_json::from_str(&text).map_err(|e| format!("{}: {e}", file.display()))?;
    // Your settings (fullscreen, speeds...), from before the sandbox.
    let settings = crate::paths::saves_dir().join("settings.txt");
    if saves.exists() {
        std::fs::remove_dir_all(&saves).map_err(|e| format!("{}: {e}", saves.display()))?;
    }
    std::fs::create_dir_all(&saves).map_err(|e| format!("{}: {e}", saves.display()))?;
    if settings.is_file() {
        let _ = std::fs::copy(&settings, saves.join("settings.txt"));
    }
    std::fs::create_dir_all(&logs).map_err(|e| format!("{}: {e}", logs.display()))?;
    // SAFETY: still one thread; nothing has read the environment yet.
    unsafe {
        std::env::set_var("DUEL_SAVES", &saves);
        std::env::set_var("DUEL_LOGS", &logs);
    }
    Ok((seed, file))
}
