//! The menu backdrop, as the Cyberse mockup's `.bgfx` layers draw it
//! (docs/design/ui-themes/themes/cyberse.css).
//!
//! The still layers (glows, circuit traces, vignette, fine lines) are baked
//! into `bg.png` / `bg_shadow.png` by docs/design/ui-themes/make_bg.py. The moving
//! ones are drawn live over them: the hex grid drifting one tile every 40s,
//! faded out from a fixed spot left of centre, and a scan line sweeping down
//! every 6s. Both run on one clock, so they don't jump between screens.
//! Shadow Duels add the mockup's "corruption": thin red and magenta bands
//! that jerk about, and the hazard-striped BOSS PROTOCOL marquee.

use std::path::PathBuf;
use std::sync::OnceLock;
use duel_core::plat::time::Instant;

use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use crate::scale::px;

use crate::theme;
use crate::files::img;

/// The mockup's screen, which every position here is given in.
const MW: f32 = 1280.0;
const MH: f32 = 800.0;
/// The hex grid's tile: a hexagon and the stem down to the next row.
const TILE_W: f32 = 56.0;
const TILE_H: f32 = 97.0;
const DRIFT_SECS: f32 = 40.0;
const SCAN_SECS: f32 = 6.0;
/// The scan line's band: transparent, then the lead colour at 7% by 48%,
/// 18% at 50%, gone by 52%.
const SCAN_H: f32 = 300.0;
/// The grid's opacity bands (paths per frame).
const BANDS: usize = 8;

/// Seconds since the first backdrop was drawn.
pub fn clock() -> f32 {
    clock_at(Instant::now())
}

/// [`clock`] as of `now` (a scenario's clock).
pub fn clock_at(now: Instant) -> f32 {
    static START: OnceLock<Instant> = OnceLock::new();
    now.saturating_duration_since(*START.get_or_init(Instant::now)).as_secs_f32()
}

/// The full-screen backdrop: `bg` (the baked still layers) under the moving
/// ones, in cyan, or in Shadow Duel red when `shadow`.
pub fn backdrop(bg: PathBuf, shadow: bool) -> Div {
    let lead = if shadow { theme::BLOOD } else { theme::CYAN };
    let t = clock();
    div()
        .absolute()
        .inset_0()
        .size_full()
        .overflow_hidden()
        .child(img(bg).absolute().inset_0().size_full().object_fit(ObjectFit::Cover))
        .child(hex_grid(t, lead))
        .child(scan_line(t, lead))
        .when(shadow, |d| d.child(tear_bands(t)))
}

/// The hex grid, drifting down and right one tile every `DRIFT_SECS`. The
/// fade (`radial-gradient(900px 600px at 60% 45%, #000 20%, transparent
/// 80%)`) stays put; each hexagon takes its strength from where its centre
/// is, rounded to one of `BANDS` steps so a frame is a few paths.
fn hex_grid(t: f32, lead: u32) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            let (sx, sy) = (crate::scale::design(bounds.size.width) / MW, crate::scale::design(bounds.size.height) / MH);
            let o = bounds.origin;
            let pt = |x: f32, y: f32| point(o.x + px(x * sx), o.y + px(y * sy));
            let drift = (t / DRIFT_SECS).fract();
            let (dx, dy) = (drift * TILE_W, drift * TILE_H);
            let mut bands: Vec<PathBuilder> = (0..BANDS).map(|_| PathBuilder::stroke(px(1.0))).collect();
            let mut used = [false; BANDS];
            for ty in -1..=(MH / TILE_H) as i32 + 1 {
                for tx in -1..=(MW / TILE_W) as i32 + 1 {
                    let (ox, oy) = (tx as f32 * TILE_W + dx, ty as f32 * TILE_H + dy);
                    let d = (((ox + 28.0 - MW * 0.6) / 900.0).powi(2) + ((oy + 32.0 - MH * 0.45) / 600.0).powi(2)).sqrt();
                    let a = ((0.8 - d) / 0.6).clamp(0.0, 1.0);
                    let band = (a * BANDS as f32).round() as usize;
                    if band == 0 {
                        continue;
                    }
                    let b = &mut bands[band - 1];
                    used[band - 1] = true;
                    let hex = [(28.0, 0.0), (56.0, 16.0), (56.0, 48.0), (28.0, 64.0), (0.0, 48.0), (0.0, 16.0)];
                    b.move_to(pt(ox + hex[0].0, oy + hex[0].1));
                    for &(x, y) in &hex[1..] {
                        b.line_to(pt(ox + x, oy + y));
                    }
                    b.close();
                    b.move_to(pt(ox + 28.0, oy + 64.0));
                    b.line_to(pt(ox + 28.0, oy + 97.0));
                }
            }
            for (i, b) in bands.into_iter().enumerate() {
                if !used[i] {
                    continue;
                }
                if let Ok(p) = b.build() {
                    // The mockup's stroke is 10% opaque where the fade is full.
                    window.paint_path(p, theme::ca(lead, 0.10 * (i + 1) as f32 / BANDS as f32));
                }
            }
        },
    )
    .absolute()
    .inset_0()
    .size_full()
}

/// The scan line, from above the top to past the bottom every `SCAN_SECS`.
fn scan_line(t: f32, lead: u32) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            let sy = crate::scale::design(bounds.size.height) / MH;
            let top = -SCAN_H + (t / SCAN_SECS).fract() * (MH + SCAN_H);
            let c = |a: f32| theme::ca(lead, a);
            for (from, to, a0, a1) in [(0.0, 0.48, 0.0, 0.07), (0.48, 0.50, 0.07, 0.18), (0.50, 0.52, 0.18, 0.0)] {
                let y0 = (top + from * SCAN_H) * sy;
                let y1 = (top + to * SCAN_H) * sy;
                let b = Bounds::from_corners(
                    point(bounds.origin.x, bounds.origin.y + px(y0)),
                    point(bounds.origin.x + bounds.size.width, bounds.origin.y + px(y1)),
                );
                window.paint_quad(fill(b, linear_gradient(180.0, linear_color_stop(c(a0), 0.0), linear_color_stop(c(a1), 1.0))));
            }
        },
    )
    .absolute()
    .inset_0()
    .size_full()
}

/// The Shadow Duel tearing bands (`.is-shadow .bgfx .l4`): every 92px, a
/// 2px red band 37px up and a 1px magenta one at the top, all jerking
/// between four spots every 2.4s (`cyTear`, each move in four steps).
fn tear_bands(t: f32) -> impl IntoElement {
    const PERIOD: f32 = 92.0;
    const SECS: f32 = 2.4;
    const KEYS: [(f32, f32); 5] = [(0.0, 0.0), (6.0, -14.0), (-4.0, 22.0), (3.0, 6.0), (0.0, 0.0)];
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            let (sx, sy) = (crate::scale::design(bounds.size.width) / MW, crate::scale::design(bounds.size.height) / MH);
            let p = (t / SECS).fract() * 4.0;
            let seg = (p as usize).min(3);
            let step = (p.fract() * 4.0).floor() / 4.0;
            let (a, b) = (KEYS[seg], KEYS[seg + 1]);
            let (dx, dy) = (a.0 + (b.0 - a.0) * step, a.1 + (b.1 - a.1) * step);
            let o = bounds.origin;
            // The gradient runs up from the bottom; bands as (from, to) px
            // up each period.
            for (from, to, color) in [(37.0, 39.0, theme::ca(0xff1e50, 0.10)), (91.0, 92.0, theme::ca(theme::MAGENTA, 0.08))] {
                let mut k = -1.0;
                while k * PERIOD < MH + PERIOD {
                    let y1 = MH - (k * PERIOD + from) + dy;
                    let y0 = MH - (k * PERIOD + to) + dy;
                    let r = Bounds::from_corners(point(o.x + px(dx * sx), o.y + px(y0 * sy)), point(o.x + bounds.size.width + px(dx * sx), o.y + px(y1 * sy)));
                    window.paint_quad(fill(r, color));
                    k += 1.0;
                }
            }
        },
    )
    .absolute()
    .inset_0()
    .size_full()
}

/// The CRT overlay over the whole window, as the mockup's `.overlay`
/// (`repeating-linear-gradient(0deg, rgba(0,0,0,.16) 0 1px, transparent 1px
/// 3px), radial-gradient(ellipse at center, transparent 55%, rgba(0,0,0,.55))`):
/// a dark line every 3px and a vignette, both in mockup pixels. A setting
/// (`Settings::crt`). It draws over everything and takes no input.
pub fn crt_overlay() -> impl IntoElement {
    /// Vignette rings from 55% of the way to the corners out to them, and
    /// segments round each.
    const RINGS: usize = 14;
    const SEGS: usize = 72;
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            let (w, h) = (crate::scale::design(bounds.size.width), crate::scale::design(bounds.size.height));
            let sy = h / MH;
            let o = bounds.origin;
            // The fine lines, the first at the top.
            let pitch = 3.0 * sy;
            let mut lines = PathBuilder::fill();
            let mut y = 0.0;
            while y < h {
                let (y0, y1) = (o.y + px(y), o.y + px((y + sy).min(h)));
                lines.move_to(point(o.x, y0));
                lines.line_to(point(o.x + px(w), y0));
                lines.line_to(point(o.x + px(w), y1));
                lines.line_to(point(o.x, y1));
                lines.close();
                y += pitch;
            }
            if let Ok(p) = lines.build() {
                window.paint_path(p, theme::ca(0x000000, 0.16));
            }
            // The vignette: an ellipse whose edge meets the corners (the
            // gradient's farthest-corner), clear inside 55% of it and 55%
            // black at it, in rings shaded by their middle.
            let (cx, cy) = (crate::scale::design(o.x) + w / 2.0, crate::scale::design(o.y) + h / 2.0);
            let (rx, ry) = (w / 2.0 * std::f32::consts::SQRT_2, h / 2.0 * std::f32::consts::SQRT_2);
            let at = |f: f32, a: f32| point(px(cx + rx * f * a.cos()), px(cy + ry * f * a.sin()));
            for ring in 0..RINGS {
                let f0 = 0.55 + 0.45 * ring as f32 / RINGS as f32;
                let f1 = 0.55 + 0.45 * (ring + 1) as f32 / RINGS as f32;
                let mut p = PathBuilder::fill();
                for s in 0..SEGS {
                    let a0 = s as f32 * std::f32::consts::TAU / SEGS as f32;
                    let a1 = (s + 1) as f32 * std::f32::consts::TAU / SEGS as f32;
                    p.move_to(at(f0, a0));
                    p.line_to(at(f1, a0));
                    p.line_to(at(f1, a1));
                    p.line_to(at(f0, a1));
                    p.close();
                }
                if let Ok(path) = p.build() {
                    window.paint_path(path, theme::ca(0x000000, 0.55 * (ring as f32 + 0.5) / RINGS as f32));
                }
            }
        },
    )
    .absolute()
    .inset_0()
    .size_full()
}

/// The marquee's text, repeated end to end.
const MARQUEE: &str = "BOSS PROTOCOL // SHADOW DUEL // ";
/// One character's cell: Share Tech Mono's 11px advance plus the mockup's
/// .3em letter spacing (GPUI has none), so a repeat's width is known.
const MARQUEE_CELL: f32 = 9.0;
const MARQUEE_H: f32 = 18.0;
/// The mockup scrolls 600px every 8s.
pub const MARQUEE_SPEED: f32 = 75.0;

/// The Shadow Duel hazard marquee (`.scr.is-shadow::after`): red and amber
/// diagonal stripes with BOSS PROTOCOL // SHADOW DUEL scrolling left over
/// them, its bottom `bottom` px up (on top of the controls ribbon).
pub fn shadow_marquee(bottom: f32) -> Div {
    let t = clock();
    let unit = MARQUEE.chars().count() as f32 * MARQUEE_CELL;
    let shift = (t * MARQUEE_SPEED) % unit;
    let stripes = canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            // repeating-linear-gradient(135deg, red 0 14px, amber 14px 28px):
            // stripes 14px across at 45 degrees, so 14 * sqrt 2 along a row.
            let run = 14.0 * std::f32::consts::SQRT_2;
            let h = crate::scale::design(bounds.size.height);
            let o = bounds.origin;
            let mut x = -run * 2.0;
            let mut i = 0;
            while x < crate::scale::design(bounds.size.width) + h + run {
                let mut b = PathBuilder::fill();
                // Leaning left going down ("/"): across a 135deg gradient.
                b.move_to(point(o.x + px(x), o.y));
                b.line_to(point(o.x + px(x + run), o.y));
                b.line_to(point(o.x + px(x + run - h), o.y + px(h)));
                b.line_to(point(o.x + px(x - h), o.y + px(h)));
                b.close();
                if let Ok(p) = b.build() {
                    window.paint_path(p, theme::c(if i % 2 == 0 { theme::BLOOD } else { theme::AMBER }));
                }
                x += run;
                i += 1;
            }
        },
    )
    .absolute()
    .inset_0()
    .size_full();
    // Enough repeats for a wide window, each character in its own cell.
    let text = div().absolute().top_0().left(px(-shift)).h_full().flex().items_center().children((0..12).flat_map(|_| {
        MARQUEE.chars().map(|ch| {
            div().w(px(MARQUEE_CELL)).flex_none().flex().justify_center().child(ch.to_string())
        })
    }));
    div()
        .absolute()
        .left_0()
        .right_0()
        .bottom(px(bottom))
        .h(px(MARQUEE_H))
        .overflow_hidden()
        .font_family(theme::MONO)
        .text_size(px(11.0))
        .text_color(theme::c(0x1a0006))
        .child(stripes)
        .child(text)
}

/// The victory screen's light: a soft glow and rays turning slowly (once a
/// minute) round a point `at` (fractions of the parent), fading out by
/// `reach` (a fraction of the distance to the farthest corner), as the
/// mockup's `.vic-rays` with its radial mask.
pub fn rays(at: (f32, f32), reach: f32, lead: u32) -> impl IntoElement {
    let t = clock();
    canvas(
        |_, _, _| {},
        move |b, _, window, _| {
            let (w, h) = (crate::scale::design(b.size.width), crate::scale::design(b.size.height));
            let (ox, oy) = (crate::scale::design(b.origin.x) + at.0 * w, crate::scale::design(b.origin.y) + at.1 * h);
            let far = [(0.0, 0.0), (w, 0.0), (0.0, h), (w, h)]
                .iter()
                .map(|(x, y)| ((x - at.0 * w).powi(2) + (y - at.1 * h).powi(2)).sqrt())
                .fold(0.0, f32::max);
            let r_max = far * reach;
            let pt = |a: f32, r: f32| point(px(ox + r * a.cos()), px(oy + r * a.sin()));
            // The glow: stacked faint discs (800 x 500 in the mockup).
            for k in 0..20 {
                let f = 1.0 - k as f32 / 20.0;
                let mut p = PathBuilder::fill();
                for i in 0..48 {
                    let a = i as f32 * std::f32::consts::TAU / 48.0;
                    let q = point(px(ox + 0.7 * r_max * f * a.cos()), px(oy + 0.45 * r_max * f * a.sin()));
                    if i == 0 { p.move_to(q) } else { p.line_to(q) }
                }
                p.close();
                if let Ok(path) = p.build() {
                    window.paint_path(path, theme::ca(lead, 0.011));
                }
            }
            // Rays: 4 degrees lit in every 12, in rings fading outwards.
            const RINGS: usize = 7;
            let spin = (t / 60.0).fract() * std::f32::consts::TAU;
            for ring in 0..RINGS {
                let (r0, r1) = (r_max * ring as f32 / RINGS as f32, r_max * (ring + 1) as f32 / RINGS as f32);
                let alpha = 0.07 * (1.0 - (ring as f32 + 0.5) / RINGS as f32);
                let mut p = PathBuilder::fill();
                for k in 0..30 {
                    let a0 = spin + (k as f32 * 12.0).to_radians();
                    let a1 = a0 + 4f32.to_radians();
                    p.move_to(pt(a0, r0));
                    p.line_to(pt(a0, r1));
                    p.line_to(pt(a1, r1));
                    p.line_to(pt(a1, r0));
                    p.close();
                }
                if let Ok(path) = p.build() {
                    window.paint_path(path, theme::ca(lead, alpha));
                }
            }
        },
    )
    .absolute()
    .inset_0()
}
