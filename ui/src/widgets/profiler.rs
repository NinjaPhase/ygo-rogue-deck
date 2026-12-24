//! The profiler overlay (F3): where each frame's time goes, from
//! `duel_core::prof`'s spans. F4 saves the full report (every span, and
//! the slowest frames with what took their time) beside the duel logs.
//! `YGO_PROFILE=1` starts the game with it on.

use std::path::PathBuf;

use gpui_kit::*;
use crate::scale::px;

use crate::theme;

/// Spans shown in the overlay (the report has them all).
const ROWS: usize = 14;

/// Turn profiling on at start if `YGO_PROFILE` asks.
pub fn from_env() {
    if std::env::var("YGO_PROFILE").is_ok_and(|v| v != "0" && !v.is_empty()) {
        duel_core::prof::set_enabled(true);
    }
}

/// F3: profiling (and its overlay) on or off.
pub fn toggle() {
    duel_core::prof::set_enabled(!duel_core::prof::enabled());
}

/// F4: write the report; where it went, or why not.
pub fn save() -> Result<PathBuf, String> {
    if !duel_core::prof::enabled() {
        return Err("The profiler is off (F3 turns it on)".into());
    }
    let saves = crate::paths::saves_dir();
    let dir = saves.parent().unwrap_or(&saves).join("logs/profiles");
    duel_core::plat::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let stamp = duel_core::plat::time::SystemTime::now().duration_since(duel_core::plat::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
    let path = dir.join(format!("profile-{stamp}.txt"));
    duel_core::plat::fs::write(&path, duel_core::prof::summary().report()).map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(path)
}

/// The overlay, while profiling: the last frames' summary, top left.
pub fn overlay() -> Option<Div> {
    if !duel_core::prof::enabled() {
        return None;
    }
    let text = duel_core::prof::summary().text(ROWS);
    let lines = text.lines().map(|l| div().whitespace_nowrap().child(l.to_string())).collect::<Vec<_>>();
    Some(
        div()
            .absolute()
            .top(px(8.0))
            .left(px(8.0))
            .p(px(8.0))
            .bg(theme::ca(0x000000, 0.78))
            .border_1()
            .border_color(theme::cy())
            .font_family(theme::MONO)
            .text_size(px(11.0))
            .text_color(theme::fg())
            .child(div().text_color(theme::cy()).child("PROFILER  F3 off · F4 save report"))
            .children(lines),
    )
}
