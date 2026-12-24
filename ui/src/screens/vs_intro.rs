//! The VS screen before a Rogue duel, as the Cyberse mockup's (the `vs`,
//! `vs-normal`, `vs-card` and `vs-long` screens in
//! docs/design/ui-themes): the player's side (cyan, their
//! run's duelist, or with the VS Screen setting on Card their best
//! monster's art in a glowing frame) slides in from the left, the
//! opponent's (magenta, their portrait) from the right, the two meeting at
//! a thin bright seam; red both sides in a Shadow Duel. A chrome "VS"
//! punches in with a burst of light, then a banner rises across the bottom:
//! each side's name and LP, the round in a diamond on the seam. Everything
//! idles for a moment and then fades to black as the duel begins. A,
//! Start, B or a click skips it.

use std::f32::consts::TAU;
use std::path::PathBuf;
use duel_core::plat::time::Instant;

use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use crate::scale::px;

use crate::app::AppView;
use crate::battle::Battle;
use crate::widgets::nav::{self, Target};
use crate::theme;
use crate::util::{ease_out_back, ease_out_cubic, progress};
use crate::files::img;

// Timeline, in seconds from the start.
/// The two sides slide in.
const SLIDE_END: f32 = 0.5;
/// "VS" hits: the flash, the shake and the sound.
const PUNCH: f32 = 0.8;
const PUNCH_IN: f32 = 0.2;
const FLASH: f32 = 0.45;
const SHAKE: f32 = 0.5;
const SHAKE_PX: f32 = 14.0;
const SHAKE_HZ: f32 = 15.0;
/// The banner of names and LP rises in.
const NAMES_START: f32 = 1.0;
const NAMES_END: f32 = 1.5;
/// Everything fades to black, then the duel starts.
const OUT_START: f32 = 3.4;
const END: f32 = 3.9;
/// Skipping works after this (so the press that started the duel doesn't).
const SKIP_AFTER: f32 = 0.3;

/// What the VS screen shows of the two duelists.
pub struct VsInfo {
    pub opponent: String,
    pub portrait: Option<PathBuf>,
    /// The run's duelist: their name ("You" without one) and picture.
    pub player: String,
    pub player_portrait: Option<PathBuf>,
    /// With the VS Screen setting on Card: the art of the player's best
    /// monster, shown in place of their duelist.
    pub player_card: Option<ImageSource>,
    pub player_lp: i32,
    pub opponent_lp: i32,
    /// The round (from 1) and how many there are (0: a Story duel, `round`
    /// its number against this duelist).
    pub round: u32,
    pub rounds: u32,
    pub shadow: bool,
}

/// The VS screen in progress, holding the duel it leads into.
pub struct VsIntro {
    /// Already built and quick-saved: quitting now resumes the duel.
    pub battle: Box<Battle>,
    pub info: VsInfo,
    start: Instant,
    punched: bool,
}

impl VsIntro {
    pub fn new(battle: Battle, info: VsInfo) -> Self {
        Self { battle: Box::new(battle), info, start: Instant::now(), punched: false }
    }

    fn t(&self) -> f32 {
        self.start.elapsed().as_secs_f32()
    }

    /// The animation has played out.
    pub fn done(&self) -> bool {
        self.t() >= END
    }

    pub fn can_skip(&self) -> bool {
        self.t() >= SKIP_AFTER
    }

    /// `true` once, on the first frame after "VS" hits (for its sound).
    pub fn take_punch(&mut self) -> bool {
        if !self.punched && self.t() >= PUNCH {
            self.punched = true;
            return true;
        }
        false
    }
}

/// `x` from 0 at `a` to 1 at `b`, clamped.
fn color(c: u32, a: f32) -> Hsla {
    let mut h: Hsla = rgb(c).into();
    h.a = a;
    h
}

/// Initials in a ring, for a duelist with no picture.
fn monogram(name: &str, size: f32, c: u32) -> Div {
    let initials: String = name.split_whitespace().filter_map(|w| w.chars().next()).take(2).collect();
    div()
        .size(px(size))
        .rounded_full()
        .border_4()
        .border_color(color(c, 0.9))
        .bg(hsla(0.0, 0.0, 0.0, 0.45))
        .flex()
        .items_center()
        .justify_center()
        .text_size(px(size * 0.38))
        .font_family(crate::theme::DISPLAY)
        .font_weight(FontWeight::BLACK)
        .text_color(white())
        .child(initials.to_uppercase())
}

/// The colours of a side: its base, and its glow, stripes and banner.
struct Side {
    base: u32,
    lead: u32,
}

fn sides(shadow: bool) -> (Side, Side) {
    if shadow {
        (Side { base: 0x0c0306, lead: 0xff3b5c }, Side { base: 0x2a0610, lead: 0xff3b5c })
    } else {
        (Side { base: 0x02161f, lead: theme::CYAN }, Side { base: 0x1a0418, lead: theme::MAGENTA })
    }
}

/// The seam's lean: it runs from (mid + s, 0) to (mid - s, h) (15.5°).
fn lean(h: f32) -> f32 {
    h / 2.0 * 15.5f32.to_radians().tan()
}

/// The two halves (each its colour, a glow, fine vertical stripes) meeting
/// at a thin bright seam, as the mockup's `.vs-bg` and `.vs-seam`.
fn backdrop(t: f32, w: f32, h: f32, shadow: bool) -> impl IntoElement {
    let slide = ease_out_cubic(progress(t, 0.0, SLIDE_END));
    let (you, opp) = sides(shadow);
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            let o = bounds.origin;
            let pt = |x: f32, y: f32| point(o.x + px(x), o.y + px(y));
            let poly = |pts: &[(f32, f32)]| {
                let mut b = PathBuilder::fill();
                b.move_to(pt(pts[0].0, pts[0].1));
                for &(x, y) in &pts[1..] {
                    b.line_to(pt(x, y));
                }
                b.close();
                b.build().ok()
            };
            let (mid, s) = (w / 2.0, lean(h));
            let off = (1.0 - slide) * (w * 0.6 + s);
            // Where the seam is at height y, for each side (slid apart).
            let seam = |y: f32, dx: f32| mid + s - 2.0 * s * y / h + dx;
            for (side, left) in [(&you, true), (&opp, false)] {
                let dx = if left { -off } else { off };
                let shape: Vec<(f32, f32)> = if left {
                    vec![(dx, 0.0), (seam(0.0, dx), 0.0), (seam(h, dx), h), (dx, h)]
                } else {
                    vec![(seam(0.0, dx), 0.0), (w + dx, 0.0), (w + dx, h), (seam(h, dx), h)]
                };
                if let Some(p) = poly(&shape) {
                    window.paint_path(p, rgb(side.base));
                }
                // The glow: stacked faint ellipses, kept to this side.
                let (gx, gy) = (if left { w * 0.2 } else { w * 0.8 } + dx, h * 0.4);
                for k in 0..36 {
                    let f = 1.0 - k as f32 / 36.0;
                    let (rx, ry) = (w * 0.34 * f, h * 0.62 * f);
                    let pts: Vec<(f32, f32)> = (0..40)
                        .map(|i| {
                            let a = i as f32 * TAU / 40.0;
                            let (x, y) = (gx + rx * a.cos(), (gy + ry * a.sin()).clamp(0.0, h));
                            let edge = seam(y, dx);
                            (if left { x.min(edge) } else { x.max(edge) }, y)
                        })
                        .collect();
                    if let Some(p) = poly(&pts) {
                        window.paint_path(p, color(side.lead, 0.015));
                    }
                }
                // Stripes: 2px every 14px, each cut at the seam.
                let mut b = PathBuilder::fill();
                let mut x = if left { dx } else { mid - s + dx };
                let end = if left { mid + s + dx } else { w + dx };
                while x < end {
                    // The seam crosses this x at height y_cross.
                    let y_cross = ((mid + s + dx - x) * h / (2.0 * s)).clamp(0.0, h);
                    let (y0, y1) = if left { (0.0, y_cross) } else { (y_cross, h) };
                    if y1 > y0 {
                        b.move_to(pt(x, y0));
                        b.line_to(pt(x + 2.0, y0));
                        b.line_to(pt(x + 2.0, y1));
                        b.line_to(pt(x, y1));
                        b.close();
                    }
                    x += 14.0;
                }
                if let Ok(p) = b.build() {
                    window.paint_path(p, color(side.lead, 0.08));
                }
            }
            // The seam, once both sides have met: a glow, cyan, a white core.
            let lit = progress(t, SLIDE_END, SLIDE_END + 0.3);
            if lit > 0.0 {
                let core = if shadow { 0xff8a9e } else { theme::CYAN };
                for (half, c, a) in [(9.0, core, 0.12), (4.0, core, 0.3), (1.5, core, 1.0), (0.6, 0xffffff, 1.0)] {
                    if let Some(p) = poly(&[(seam(0.0, 0.0) - half, 0.0), (seam(0.0, 0.0) + half, 0.0), (seam(h, 0.0) + half, h), (seam(h, 0.0) - half, h)]) {
                        window.paint_path(p, color(c, a * lit));
                    }
                }
            }
        },
    )
    .absolute()
    .inset_0()
}

/// A card's picture cropped to its art, `size` square: the art window of a
/// card image is about 12.8–87.2% across and 18.6–69.7% down.
fn card_art(path: ImageSource, size: f32) -> Div {
    let w = size / 0.744;
    let h = w * crate::widgets::card_detail::CARD_RATIO;
    div()
        .relative()
        .size(px(size))
        .overflow_hidden()
        .child(img(path).absolute().left(px(-0.128 * w)).top(px(-0.186 * h)).w(px(w)).h(px(h)))
}

/// A side's LP fill up to this; LP above it (carried between rounds) is a
/// second, gold bar over the full one.
const LP_FULL: i32 = 8000;

/// `a` to `b` by `f`.
fn mix(a: u32, b: u32, f: f32) -> u32 {
    let ch = |c: u32, s: u32| ((c >> s) & 0xff) as f32;
    [16, 8, 0].iter().fold(0, |acc, &sh| acc | (((ch(a, sh) + (ch(b, sh) - ch(a, sh)) * f).round() as u32) << sh))
}

/// The LP bar, `w` x `h`: segments 9 on 2 off, dark to the side's colour
/// to white at the full end, on a faint track whose outer bottom corner is
/// cut. `right`: it fills from the right (the opponent's, mirrored).
fn lp_bar(lp: i32, full: i32, lead: u32, w: f32, h: f32, k: f32, right: bool) -> impl IntoElement {
    let fill = (lp.min(full).max(0) as f32 / full.max(1) as f32).clamp(0.0, 1.0);
    let over = ((lp - full).max(0) as f32 / full.max(1) as f32).clamp(0.0, 1.0);
    canvas(
        |_, _, _| {},
        move |b, _, window, _| {
            let o = b.origin;
            // x measured from the bar's start (its left, or its right when mirrored).
            let at = |x: f32, y: f32| point(o.x + px(if right { w - x } else { x }), o.y + px(y));
            let quad = |x0: f32, x1: f32, y0: f32, y1: f32| {
                let mut p = PathBuilder::fill();
                p.move_to(at(x0, y0));
                p.line_to(at(x1, y0));
                p.line_to(at(x1, y1));
                p.line_to(at(x0, y1));
                p.close();
                p.build().ok()
            };
            let cut = 8.0 * k;
            let mut track = PathBuilder::fill();
            track.move_to(at(0.0, 0.0));
            track.line_to(at(w, 0.0));
            track.line_to(at(w - cut, h));
            track.line_to(at(0.0, h));
            track.close();
            if let Ok(p) = track.build() {
                window.paint_path(p, color(lead, 0.1));
            }
            let (seg, gap) = (9.0 * k, 2.0 * k);
            let segments = |upto: f32, y0: f32, y1: f32, tint: &dyn Fn(f32) -> Hsla, window: &mut Window| {
                let mut x = 0.0;
                while x < upto {
                    // The track's cut corner trims the last segments.
                    let x1 = (x + seg).min(upto).min(w - cut * (y1 / h));
                    if x1 > x
                        && let Some(p) = quad(x, x1, y0, y1)
                    {
                        window.paint_path(p, tint(x / w));
                    }
                    x += seg + gap;
                }
            };
            let dim = if over > 0.0 { 0.75 } else { 1.0 };
            let base = move |f: f32| {
                let c = if f < 0.7 { mix(mix(lead, 0x000000, 0.45), lead, f / 0.7) } else { mix(lead, 0xffffff, (f - 0.7) / 0.3 * 0.85) };
                color(mix(0x000000, c, dim), 1.0)
            };
            segments(fill * w, 0.0, h, &base, window);
            if over > 0.0 {
                let gold = |f: f32| color(if f < 0.7 { mix(0xb8860b, theme::GOLD, f / 0.7) } else { mix(theme::GOLD, 0xfff6c8, (f - 0.7) / 0.3) }, 1.0);
                segments(over * w, k, h - k, &gold, window);
            }
        },
    )
    .w(px(w))
    .h(px(h))
}

/// One half of the banner's text: the name, and under it "LP" beside the
/// number (monospace, boxed to 5 digits so it doesn't shift) over the bar.
fn banner_text(name: &str, lp: i32, full: i32, lead: u32, k: f32, right: bool) -> Div {
    let size = if name.chars().count() > 14 { 30.0 } else { 34.0 } * k;
    let num = 22.0 * k;
    let label = div().font_family(theme::DISPLAY).font_weight(FontWeight::BOLD).text_color(color(lead, 1.0)).child(crate::widgets::cy::spaced("LP", 12.0 * k, 0.14));
    let digits = div()
        .w(px(num * 0.55 * 6.0))
        .flex()
        .justify_end()
        .font_family(theme::MONO)
        .text_size(px(num))
        .line_height(px(num * 1.1))
        .text_color(hsla(0.52, 1.0, 0.95, 1.0))
        .child(crate::util::grouped(lp));
    let row = div().flex().items_center().gap(px(8.0 * k)).when(right, |d| d.flex_row_reverse()).child(label).child(digits);
    div()
        .flex()
        .flex_col()
        .gap(px(8.0 * k))
        .when(right, |d| d.items_end())
        .child(
            div()
                .text_size(px(size))
                .line_height(px(size * 1.15))
                .font_family(theme::DISPLAY)
                .font_weight(FontWeight::BLACK)
                .whitespace_nowrap()
                .text_color(color(lead, 1.0))
                .child(name.to_uppercase()),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(3.0 * k))
                .when(right, |d| d.items_end())
                .child(row)
                .child(lp_bar(lp, full, lead, 130.0 * k, 12.0 * k, k, right)),
        )
}

/// The banner's two halves (a dark plate tinted toward the seam, a bright
/// top edge, a faint bottom one, the inner ends slanted) and the round's
/// diamond between them, `bw` wide and `bh` tall.
fn banner_plates(bw: f32, bh: f32, k: f32, you: u32, opp: u32) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        move |b, _, window, _| {
            let o = b.origin;
            let pt = |x: f32, y: f32| point(o.x + px(x), o.y + px(y));
            let poly = |pts: &[(f32, f32)]| {
                let mut p = PathBuilder::fill();
                p.move_to(pt(pts[0].0, pts[0].1));
                for &(x, y) in &pts[1..] {
                    p.line_to(pt(x, y));
                }
                p.close();
                p.build().ok()
            };
            let (mid, slant) = (130.0 * k, 34.0 * k);
            let half = (bw - mid) / 2.0 + slant;
            let dark = hsla(0.55, 0.78, 0.035, 0.94);
            for (left, c) in [(true, you), (false, opp)] {
                // x across the half from its outer edge, mirrored for the right.
                let x = |d: f32| if left { d } else { bw - d };
                let shape = [(x(0.0), 0.0), (x(half), 0.0), (x(half - slant), bh), (x(0.0), bh)];
                if let Some(p) = poly(&shape) {
                    let tint = color(c, 0.28);
                    let (from, to) = if left { (dark, tint) } else { (tint, dark) };
                    // Across the half's own width: dark for its outer 40%.
                    let (a, z) = if left { (0.4, 1.0) } else { (0.0, 0.6) };
                    window.paint_path(p, linear_gradient(90.0, linear_color_stop(from, a), linear_color_stop(to, z)));
                }
                for (y0, y1, a) in [(0.0, 2.0 * k, 1.0), (bh - k, bh, 0.5)] {
                    let w_top = half - slant * (y0 / bh);
                    if let Some(p) = poly(&[(x(0.0), y0), (x(w_top), y0), (x(w_top - slant * ((y1 - y0) / bh)), y1), (x(0.0), y1)]) {
                        window.paint_path(p, color(c, a));
                    }
                }
            }
            // The diamond: a soft glow of both colours, a dark ring, a white
            // edge, a dark face.
            let (cx, cy) = (bw / 2.0, bh / 2.0);
            let dia = |r: f32| poly(&[(cx, cy - r), (cx + r, cy), (cx, cy + r), (cx - r, cy)]);
            let r = 80.0 * k * std::f32::consts::FRAC_1_SQRT_2;
            for (g, a) in [(22.0, 0.05), (16.0, 0.08), (10.0, 0.12)] {
                if let Some(p) = dia(r + g * k) {
                    window.paint_path(p, linear_gradient(90.0, linear_color_stop(color(you, a), 0.3), linear_color_stop(color(opp, a), 0.7)));
                }
            }
            for (rr, c) in [(r + 6.0 * k, rgb(0x02070d).into()), (r + 1.5 * k, hsla(0.0, 0.0, 1.0, 1.0)), (r - 1.0 * k, rgb(0x02070d).into())] {
                if let Some(p) = dia(rr) {
                    window.paint_path(p, c);
                }
            }
        },
    )
    .absolute()
    .inset_0()
}

/// The banner: [`banner_plates`], each side's [`banner_text`] and the round
/// in the diamond. `w` wide, its top at `y`.
fn banner(v: &VsInfo, w: f32, k: f32, you: &Side, opp: &Side) -> Div {
    let bh = 118.0 * k;
    let small = |t: &str| div().text_color(hsla(0.52, 0.6, 0.8, 0.62)).child(crate::widgets::cy::spaced(&t.to_uppercase(), 10.0 * k, 0.2));
    let round = div()
        .absolute()
        .left(px(w / 2.0 - 54.0 * k))
        .top(px(bh / 2.0 - 54.0 * k))
        .size(px(108.0 * k))
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .font_family(theme::MONO)
        .child(small(if v.rounds == 0 { "Duel" } else { "Round" }))
        .child(div().font_family(theme::DISPLAY).font_weight(FontWeight::BLACK).text_size(px(34.0 * k)).line_height(px(34.0 * k)).text_color(white()).child(v.round.to_string()))
        .children((v.rounds > 0).then(|| small(&format!("of {}", v.rounds))));
    let side = |right: bool| {
        let half = (w - 130.0 * k) / 2.0;
        div()
            .absolute()
            .top_0()
            .h(px(bh))
            .w(px(half - 40.0 * k - 56.0 * k))
            .when(!right, |d| d.left(px(56.0 * k)))
            .when(right, |d| d.right(px(56.0 * k)))
            .flex()
            .flex_col()
            .justify_center()
            .when(right, |d| d.items_end())
            .overflow_hidden()
    };
    div()
        .relative()
        .w(px(w))
        .h(px(bh))
        .child(banner_plates(w, bh, k, you.lead, opp.lead))
        .child(side(false).child(banner_text(&v.player, v.player_lp, LP_FULL, you.lead, k, false)))
        .child(side(true).child(banner_text(&v.opponent, v.opponent_lp, v.opponent_lp.max(1), opp.lead, k, true)))
        .child(round)
}

pub fn render(intro: &VsIntro, window: &mut Window, cx: &mut Context<AppView>) -> Stateful<Div> {
    let t = intro.t();
    let v = &intro.info;
    window.request_animation_frame();
    let vs = window.viewport_size();
    let (w, h) = crate::scale::viewport(window);
    let h = h - nav::RIBBON_H;
    // The mockup's screen is 1280 x 800 (720 above the ribbon): sizes scale
    // with the height.
    let k = h / 720.0;
    // The controller's A lands here and skips.
    let whole = Bounds::new(point(px(0.0), px(0.0)), vs);
    nav::spot(Target::new("vs-skip").primary(), whole, cx, |this, _, cx| this.skip_versus(cx));
    let (you_c, opp_c) = sides(v.shadow);

    // A short shake as "VS" lands.
    let (dx, dy) = if t >= PUNCH {
        let p = progress(t, PUNCH, PUNCH + SHAKE);
        let amp = SHAKE_PX * 0.6 * (1.0 - p) * (1.0 - p);
        let wv = TAU * SHAKE_HZ * (t - PUNCH);
        (amp * wv.sin(), amp * 0.6 * (wv * 1.3).cos())
    } else {
        (0.0, 0.0)
    };
    let mut stage = div().absolute().left(px(dx)).top(px(dy)).w(px(w)).h(px(h)).overflow_hidden().child(backdrop(t, w, h, v.shadow));

    // The sides slide in from their edges.
    let slide = 1.0 - ease_out_cubic(progress(t, 0.0, SLIDE_END));

    // The opponent: their portrait, standing on the bottom edge, right.
    let ph = h * 0.95;
    let pw = w * 0.46;
    let opp_x = w * 0.5 + (w * 0.46 - pw) / 2.0 + w * 0.04 + slide * w * 0.6;
    let opp = match &v.portrait {
        Some(p) => div().size_full().flex().justify_center().items_end().child(img(p.clone()).h(px(ph)).w(px(pw)).object_fit(ObjectFit::Contain)),
        None => div().size_full().flex().justify_center().items_center().child(monogram(&v.opponent, h * 0.36, opp_c.lead)),
    };
    stage = stage.child(div().absolute().left(px(opp_x)).top(px(h - ph + 10.0 * k)).w(px(pw)).h(px(ph)).child(opp));

    // The player: with the Card setting, their best monster's art, square,
    // in a chamfered frame with a cyan glow; otherwise their duelist,
    // standing on the bottom edge at the left as the opponent does at the
    // right (a little further out, clear of the seam).
    if let Some(card) = &v.player_card {
        let art = (h * 0.72).min(w * 0.42);
        let (art_x, art_y) = (30.0 * k - slide * w * 0.6, 50.0 * k);
        let cut = 30.0 * k;
        let you = div()
                .relative()
                .size(px(art))
                .shadow(vec![BoxShadow {
                    color: color(you_c.lead, 0.4),
                    offset: point(px(0.0), px(0.0)),
                    blur_radius: px(60.0),
                    spread_radius: px(0.0),
                    inset: false,
                }])
                .child(card_art(card.clone(), art))
                // The chamfered corners: cut away in the backdrop's colour,
                // then the frame's edge.
                .child(
                    canvas(
                        |_, _, _| {},
                        move |b, _, window, _| {
                            let (x0, y0) = (b.origin.x, b.origin.y);
                            let (x1, y1) = (x0 + b.size.width, y0 + b.size.height);
                            let c = px(cut);
                            for tri in [[(x0, y0), (x0 + c, y0), (x0, y0 + c)], [(x1, y1), (x1 - c, y1), (x1, y1 - c)]] {
                                let mut p = PathBuilder::fill();
                                p.move_to(point(tri[0].0, tri[0].1));
                                p.line_to(point(tri[1].0, tri[1].1));
                                p.line_to(point(tri[2].0, tri[2].1));
                                p.close();
                                if let Ok(p) = p.build() {
                                    window.paint_path(p, rgb(you_c.base));
                                }
                            }
                            let mut p = PathBuilder::stroke(px(2.0));
                            p.move_to(point(x0 + c, y0));
                            p.line_to(point(x1, y0));
                            p.line_to(point(x1, y1 - c));
                            p.line_to(point(x1 - c, y1));
                            p.line_to(point(x0, y1));
                            p.line_to(point(x0, y0 + c));
                            p.close();
                            if let Ok(p) = p.build() {
                                window.paint_path(p, color(you_c.lead, 1.0));
                            }
                        },
                    )
                    .absolute()
                    .inset_0(),
                );
        stage = stage.child(div().absolute().left(px(art_x)).top(px(art_y)).child(you));
    } else {
        let you_x = -w * 0.01 - slide * w * 0.6;
        let you = match &v.player_portrait {
            Some(p) => div().size_full().flex().justify_center().items_end().child(img(p.clone()).h(px(ph)).w(px(pw)).object_fit(ObjectFit::Contain)),
            None => div().size_full().flex().justify_center().items_center().child(monogram(&v.player, h * 0.36, you_c.lead)),
        };
        stage = stage.child(div().absolute().left(px(you_x)).top(px(h - ph + 10.0 * k)).w(px(pw)).h(px(ph)).child(you));
    }

    // The banner rises in across the bottom, just above the ribbon.
    let rise = ease_out_cubic(progress(t, NAMES_START, NAMES_END));
    if rise > 0.0 {
        let y = h - 14.0 * k - 118.0 * k + (1.0 - rise) * 30.0 * k;
        stage = stage.child(div().absolute().left_0().top(px(y)).opacity(rise).child(banner(v, w, k, &you_c, &opp_c)));
    }

    // The Shadow Duel tag, at the top by the seam.
    if v.shadow {
        let p = ease_out_cubic(progress(t, 1.3, 1.7));
        if p > 0.0 {
            stage = stage.child(
                div()
                    .absolute()
                    .left(px(w / 2.0 - 100.0 * k))
                    .top(px(40.0 * k + (1.0 - p) * 30.0))
                    .opacity(p)
                    .child(crate::widgets::cy::shadow_tag().text_size(px(15.0 * k)).px_4().py_1()),
            );
        }
    }

    // "VS": punched in from huge, chrome (white → cyan → magenta), with
    // magenta and cyan copies either side.
    if t >= PUNCH - PUNCH_IN {
        let p = progress(t, PUNCH - PUNCH_IN, PUNCH);
        let scale = 3.5 - 2.5 * ease_out_back(p).min(1.2);
        let size = 170.0 * k * scale;
        let (cx_, cy) = (w / 2.0 + 20.0 * k, h * 0.44);
        let (top, mid_c, low) = if v.shadow { (0xffffff, 0xff8a9e, theme::CYAN) } else { (0xffffff, theme::CYAN, theme::MAGENTA) };
        stage = stage
            .child(vs_text(size, cx_ + 5.0 * k, cy, color(theme::MAGENTA, 0.8 * p), None))
            .child(vs_text(size, cx_ - 5.0 * k, cy, color(theme::CYAN, 0.8 * p), None))
            .child(vs_text(size, cx_, cy, color(mid_c, p), None))
            .child(vs_text(size, cx_, cy, color(top, p), Some((0.0, 0.5))))
            .child(vs_text(size, cx_, cy, color(low, p), Some((0.72, 1.0))));
        // The flash, a burst of light from the centre.
        let f = progress(t, PUNCH, PUNCH + FLASH);
        if f < 1.0 {
            let a = if f < 0.2 { f / 0.2 } else { 1.0 - (f - 0.2) / 0.8 };
            let r = h * 0.7;
            stage = stage.child(
                div()
                    .absolute()
                    .left(px(cx_ - r))
                    .top(px(cy - r))
                    .size(px(r * 2.0))
                    .rounded_full()
                    .bg(hsla(0.0, 0.0, 1.0, 0.0))
                    .shadow(vec![BoxShadow {
                        color: hsla(0.52, 1.0, 0.85, 0.8 * a),
                        offset: point(px(0.0), px(0.0)),
                        blur_radius: px(r),
                        spread_radius: px(-r * 0.5),
                        inset: false,
                    }]),
            );
        }
    }

    let out = progress(t, OUT_START, END);
    let out = (out > 0.0).then(|| div().absolute().inset_0().bg(hsla(0.0, 0.0, 0.0, out)));

    div()
        .id("vs-intro")
        .absolute()
        .inset_0()
        .overflow_hidden()
        .bg(rgb(0x000000))
        .occlude()
        .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| this.skip_versus(cx)))
        .child(stage)
        .children(out)
}

/// "VS" centred on (`x`, `y`), italic. `band`: only this part of its height
/// (fractions, top to bottom), for its chrome fill.
fn vs_text(size: f32, x: f32, y: f32, c: Hsla, band: Option<(f32, f32)>) -> Div {
    let box_w = size * 2.2;
    let line = size * 1.1;
    let text = div()
        .absolute()
        .left_0()
        .w(px(box_w))
        .h(px(line))
        .flex()
        .justify_center()
        .text_size(px(size))
        .line_height(px(line))
        .font_family(crate::theme::DISPLAY)
        .font_weight(FontWeight::BLACK)
        .italic()
        .text_color(c)
        .child("VS");
    let (a, b) = band.unwrap_or((0.0, 1.0));
    div()
        .absolute()
        .left(px(x - box_w / 2.0))
        .top(px(y - line / 2.0 + a * line))
        .w(px(box_w))
        .h(px((b - a) * line))
        .overflow_hidden()
        .child(text.top(px(-a * line)))
}
