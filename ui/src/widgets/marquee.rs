//! A one-line text that, when it doesn't fit its box, waits at its start,
//! slides left and wraps round (a copy follows it in), then waits at its
//! start again. Text that fits just sits there.
//!
//! Widths come from the last frame's layout (a tracked `ScrollHandle`), so
//! the first frame of a new text is still; the screen must keep drawing
//! frames for it to move.

use duel_core::plat::time::Instant;

use gpui_kit::*;
use crate::scale::px;
use gpui_kit::base::h_flex;
use gpui_kit::prelude::FluentBuilder as _;

/// The wait at the start, seconds.
const HOLD: f32 = 2.0;
/// How fast it slides, px a second.
const SPEED: f32 = 40.0;
/// The space between the text and the copy following it.
const GAP: f32 = 40.0;

/// How far the text has slid `t` seconds in, for a text `w` wide: a wait
/// of `HOLD`, then a slide of `w + GAP` (the copy then sits where the
/// text began), over and over.
pub fn shift_at(t: f32, w: f32) -> f32 {
    let run = w + GAP;
    let cycle = HOLD + run / SPEED;
    let phase = t.max(0.0) % cycle;
    if phase < HOLD { 0.0 } else { ((phase - HOLD) * SPEED).min(run) }
}

/// Whether the text `handle` measures doesn't fit its box (as of the last
/// frame): it slides, so the screen should keep drawing frames.
pub fn overflows(handle: &ScrollHandle) -> bool {
    let view = crate::scale::design(handle.bounds().size.width);
    let w = handle.bounds_for_item(0).map_or(0.0, |b| crate::scale::design(b.size.width));
    view > 0.0 && w > view + 0.5
}

/// `make()` (the text, one line) in a box as wide as its parent gives it,
/// sliding as above when it doesn't fit. `handle` measures it, one per
/// marquee; `since`: when this text came up, so it starts with the wait.
pub fn marquee(id: impl Into<ElementId>, handle: &ScrollHandle, since: Option<Instant>, make: impl Fn() -> Div) -> Stateful<Div> {
    let w = handle.bounds_for_item(0).map_or(0.0, |b| crate::scale::design(b.size.width));
    let over = overflows(handle);
    let shift = if over { shift_at(since.map_or(0.0, |s| s.elapsed().as_secs_f32()), w) } else { 0.0 };
    h_flex()
        .id(id)
        .w_full()
        .min_w_0()
        .overflow_hidden()
        .track_scroll(handle)
        .child(make().flex_none().whitespace_nowrap().ml(px(-shift)))
        .when(over, |d| d.child(make().flex_none().whitespace_nowrap().ml(px(GAP))))
}

#[cfg(test)]
mod tests {
    use super::{GAP, HOLD, SPEED, shift_at};

    #[test]
    fn waits_then_slides_a_full_turn_then_waits_again() {
        let w = 160.0;
        assert_eq!(shift_at(0.0, w), 0.0);
        assert_eq!(shift_at(HOLD - 0.01, w), 0.0);
        assert!((shift_at(HOLD + 1.0, w) - SPEED).abs() < 1e-3);
        let cycle = HOLD + (w + GAP) / SPEED;
        assert!(shift_at(cycle - 0.001, w) > w);
        assert_eq!(shift_at(cycle + 0.5, w), 0.0);
    }
}
