// A release opens no console window beside the game.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[cfg(target_family = "wasm")]
#[macro_use]
mod web;
mod app;
mod battle;
#[cfg(feature = "control")]
mod control;
mod faces;
mod files;
mod fx;
mod gamepad;
mod paths;
#[cfg(any(test, feature = "scenario"))]
#[cfg_attr(not(feature = "scenario"), allow(dead_code))]
mod runner;
mod scale;
mod scene;
mod screens;
#[cfg(feature = "seed")]
mod seed;
mod settings;
mod sound;
mod theme;
mod updater;
mod util;
mod widgets;
#[cfg(windows)]
mod wgi_probe;

use gpui_kit::*;

/// The window's title.
pub(crate) const TITLE: &str = "YGO Rogue - Deck Edition";

fn main() {
    // `duel_ui scenario ...`: run Lua scenario scripts (see `runner`).
    #[cfg(feature = "scenario")]
    {
        let args: Vec<String> = std::env::args().skip(1).collect();
        if args.first().is_some_and(|a| a == "scenario") {
            std::process::exit(runner::main(&args[1..]));
        }
    }
    // `duel_ui control ...`: the game driven by JSON (see `control`).
    #[cfg(feature = "control")]
    {
        let args: Vec<String> = std::env::args().skip(1).collect();
        if args.first().is_some_and(|a| a == "control") {
            std::process::exit(control::main(&args[1..]));
        }
    }
    // `YGO_PROFILE=1`: the profiler overlay on from the start (F3).
    widgets::profiler::from_env();
    // `duel_ui seed <file>`: straight into a seeded duel (see `seed`).
    #[cfg(feature = "seed")]
    {
        let args: Vec<String> = std::env::args().skip(1).collect();
        if args.first().is_some_and(|a| a == "seed") {
            std::process::exit(seed::main(&args[1..]));
        }
    }
    app::telemetry::note_troubles();
    // Finish an update a past run staged, before anything else.
    updater::boot();
    #[cfg(target_family = "wasm")]
    web::boot(|| run(web::application()));
    #[cfg(not(target_family = "wasm"))]
    run(gpui_kit::application());
}

fn run(app: Application) {
    #[cfg(not(target_family = "wasm"))]
    let app = app.with_assets(gpui_kit::assets::Assets);
    app.run(|cx| {
            gpui_kit::init(cx);
            theme::apply(cx);
            cx.set_global(widgets::nav::PadNav::default());
            let (w, h) = scale::window_size(cx.primary_display().map(|d| d.visible_bounds().size));
            let bounds = Bounds::centered(None, size(px(w), px(h)), cx);
            let window_bounds = if settings::Settings::load().fullscreen {
                WindowBounds::Fullscreen(bounds)
            } else {
                WindowBounds::Windowed(bounds)
            };
            let options = WindowOptions {
                window_bounds: Some(window_bounds),
                titlebar: Some(TitlebarOptions { title: Some(TITLE.into()), ..Default::default() }),
                // (In a browser the duel's field is seen through it.)
                #[cfg(target_family = "wasm")]
                window_background: WindowBackgroundAppearance::Transparent,
                ..Default::default()
            };
            let window = gpui_kit::open_window(options, cx, |_, cx| cx.new(|cx| {
                let mut view = app::AppView::new();
                // Logs a past session could not send. (Only the game itself
                // sends any: not `seed` or `control`.)
                view.send_logs();
                view.begin_update(cx);
                view
            }));
            #[cfg(not(target_family = "wasm"))]
            window.detach_and_log_err(cx);
            // GPUI Kit's own background would hide the duel's field too.
            #[cfg(target_family = "wasm")]
            cx.spawn(async move |cx| {
                let (window, _) = window.await?;
                window.update(cx, |root, _, cx| {
                    if let Ok(root) = root.downcast::<gpui_kit::base::Root>() {
                        root.update(cx, |root, cx| {
                            root.style().background = Some(transparent_black().into());
                            cx.notify();
                        });
                    }
                })
            })
            .detach_and_log_err(cx);
        });
}
