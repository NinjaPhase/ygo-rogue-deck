//! The UI's scale. Every screen is laid out for the Steam Deck's 1280 x 800
//! (`DESIGN`); a bigger or smaller window draws all of it `k()` times the
//! size, k = min(width / 1280, height / 800). A 16:9 screen is a little
//! wider than that: layouts that stretch (full-width rows, backgrounds, the
//! duel board) use the extra width, fixed-width panels stay centred.
//!
//! `px` here is gpui's `px` times k: modules that lay out screens import it
//! over `gpui_kit::*`'s, so their sizes are in design pixels. Real window
//! pixels (the viewport, an element's bounds, the mouse, scroll offsets)
//! are not scaled: `design` turns them into design pixels. The rem (gpui's `gap_2`, `text_sm` and the like) is scaled too.

use std::sync::atomic::{AtomicU32, Ordering};

use gpui_kit::{Pixels, Size, Window};

/// The size every screen is laid out for.
pub const DESIGN: (f32, f32) = (1280.0, 800.0);

/// gpui's rem at k = 1 (the theme's font size).
const REM: f32 = 16.0;

/// k, as f32 bits (1.0 until the first frame).
static K: AtomicU32 = AtomicU32::new(0x3f80_0000);

/// How many window pixels a design pixel is.
pub fn k() -> f32 {
    f32::from_bits(K.load(Ordering::Relaxed))
}

/// k for a window of `w` x `h` (logical pixels).
pub fn k_for(w: f32, h: f32) -> f32 {
    (w / DESIGN.0).min(h / DESIGN.1).clamp(0.5, 4.0)
}

/// Each frame, before anything is laid out: k from the window's size, and
/// the rem to match.
pub fn update(window: &mut Window) {
    let vs = window.viewport_size();
    let k = k_for(f32::from(vs.width), f32::from(vs.height));
    K.store(k.to_bits(), Ordering::Relaxed);
    window.set_rem_size(gpui_kit::px(REM * k));
}

/// The window to open on a display whose free area is `display`: the
/// largest 16:10 that fits in 85% of it, never under the Deck's 1280 x 800
/// (all of it on a Deck).
pub fn window_size(display: Option<Size<Pixels>>) -> (f32, f32) {
    let Some(d) = display else { return DESIGN };
    let (dw, dh) = (f32::from(d.width), f32::from(d.height));
    if dw <= DESIGN.0 + 1.0 || dh <= DESIGN.1 + 1.0 {
        return DESIGN;
    }
    let k = ((dw * 0.85) / DESIGN.0).min((dh * 0.85) / DESIGN.1).max(1.0);
    ((DESIGN.0 * k).round(), (DESIGN.1 * k).round())
}

/// `v` design pixels.
pub fn px(v: f32) -> Pixels {
    gpui_kit::px(v * k())
}


/// Window pixels in design pixels.
pub fn design(p: Pixels) -> f32 {
    f32::from(p) / k()
}

/// The window's size in design pixels: 1280 x 800 on the Deck, wider on a
/// 16:9 screen.
pub fn viewport(window: &Window) -> (f32, f32) {
    let vs: Size<Pixels> = window.viewport_size();
    (design(vs.width), design(vs.height))
}

#[cfg(test)]
mod tests {
    use super::k_for;

    #[test]
    fn k_follows_the_tighter_side() {
        assert_eq!(k_for(1280.0, 800.0), 1.0);
        assert_eq!(k_for(1920.0, 1080.0), 1.35);
        assert_eq!(k_for(2560.0, 1440.0), 1.8);
        assert_eq!(k_for(2560.0, 1600.0), 2.0);
        assert_eq!(k_for(3840.0, 2160.0), 2.7);
    }

    #[test]
    fn window_fits_the_display() {
        use gpui_kit::{px, size};
        assert_eq!(super::window_size(None), (1280.0, 800.0));
        assert_eq!(super::window_size(Some(size(px(1280.0), px(800.0)))), (1280.0, 800.0));
        // 1080p less a taskbar: 85% of the height.
        assert_eq!(super::window_size(Some(size(px(1920.0), px(1040.0)))), (1414.0, 884.0));
        assert_eq!(super::window_size(Some(size(px(2560.0), px(1400.0)))), (1904.0, 1190.0));
    }
}
