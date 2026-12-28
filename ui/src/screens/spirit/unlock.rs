//! A Duel Spirit unlocked: the picture and the kit of the unlock screen
//! (`screens::unlock`, which has the timing, the lock and the rest). The
//! mockup is `unlock-spirit` in `docs/design/ui-themes/unlock.js`.
//!
//! The Spirit stands blacked out in a summoning circle. The lock's burst
//! lights the circle, a pillar of light comes up, and the Spirit's colours
//! rise from its feet to its head.

use std::f32::consts::{FRAC_PI_2, TAU};

use duel_core::CardDb;
use duel_core::rogue::CharacterDef;

use super::cutout::white_shape;
use super::*;
use crate::screens::unlock::{BURST, WIPE_AT, WIPE_SECS, ease, kit_cards, lock, plate, span};
use crate::widgets::backdrop;

/// The Spirits' violet.
pub(crate) const LEAD: u32 = 0xb48cff;
/// The circle's middle on the screen, and the picture's side.
pub(crate) const MIDDLE: (f32, f32) = (300.0, 340.0);
const SIDE: f32 = 440.0;
const UNLIT: u32 = 0x54666f;

/// The Spirit in its circle, the lock over it and its name below.
pub(crate) fn unlock_stage(who: &CharacterDef, t: f32, dirs: &Paths) -> Div {
    let come = span(t, 0.0, 0.5);
    let shake = if (0.5..0.9).contains(&t) { ((t - 0.5) * 70.0).sin() * 5.0 * (1.0 - (t - 0.5) / 0.4) } else { 0.0 };
    let rise = ease(span(t, WIPE_AT, WIPE_SECS));
    let glare = (1.0 - span(t, WIPE_AT, 1.2)) * 0.8;
    // Once it is all there, it floats.
    let afloat = span(t, 2.4, 1.0) * -5.0 * (1.0 - ((t - 2.4) * TAU / 4.5).cos());
    let layer = || div().absolute().left_0().w(px(SIDE)).overflow_hidden();
    let figure = div()
        .absolute()
        .left(px(MIDDLE.0 - SIDE / 2.0 - 26.0 * (1.0 - ease(come)) + shake))
        .top(px(MIDDLE.1 - SIDE / 2.0 + afloat))
        .size(px(SIDE))
        .opacity(come)
        // Still black above the line, in colour below it.
        .when(rise < 1.0, |d| d.child(layer().top_0().h(px(SIDE * (1.0 - rise))).child(portrait(dirs, who, SIDE, SIDE, true))))
        .when(rise > 0.0, |d| {
            let lit = || div().absolute().left_0().bottom_0().size(px(SIDE));
            d.child(
                layer()
                    .bottom_0()
                    .h(px(SIDE * rise))
                    .child(lit().child(portrait(dirs, who, SIDE, SIDE, false)))
                    .when(glare > 0.0, |d| d.children(white_shape(dirs, who, SIDE, SIDE).map(|w| lit().opacity(glare).child(w)))),
            )
        })
        .when(rise > 0.0 && rise < 1.0, |d| {
            d.child(div().absolute().left(px(10.0)).bottom(px(SIDE * rise)).w(px(SIDE - 20.0)).h(px(3.0)).bg(white()).shadow(cy::halo(theme::c(LEAD), 18.0)))
        });
    div()
        .absolute()
        .inset_0()
        .child(circle(t))
        .child(pillar(t))
        .child(figure)
        .child(lock(t, MIDDLE, LEAD))
        .child(plate(&who.name, MIDDLE.0, 596.0, theme::mix(theme::c(LEAD), white(), 0.35), theme::c(LEAD), t))
}

/// The summoning circle: a ring with its ticks, a hexagon with its corners
/// and a star, turning slowly; grey until the burst.
fn circle(t: f32) -> impl IntoElement {
    let clock = backdrop::clock();
    let lit = span(t, BURST, 0.5);
    let show = span(t, 0.0, 0.5);
    let color = move |to: u32, a: f32| {
        let c = if lit < 0.3 { theme::mix(theme::c(UNLIT), white(), lit / 0.3) } else { theme::mix(white(), theme::c(to), (lit - 0.3) / 0.7) };
        c.opacity(a * show)
    };
    canvas(
        |_, _, _| {},
        move |b, _, window, _| {
            let (ox, oy) = (crate::scale::design(b.origin.x) + MIDDLE.0, crate::scale::design(b.origin.y) + MIDDLE.1);
            let at = |r: f32, a: f32| point(px(ox + r * a.cos()), px(oy + r * a.sin()));
            let shape = |mut p: PathBuilder, r: f32, n: usize, from: f32| {
                for i in 0..n {
                    let q = at(r, from + i as f32 * TAU / n as f32);
                    if i == 0 { p.move_to(q) } else { p.line_to(q) }
                }
                p.close();
                p.build().ok()
            };
            // A line, with a wide faint one under it once lit.
            let mut line = |r: f32, n: usize, from: f32, width: f32, to: u32, a: f32| {
                for (w, a) in [(width + 7.0, a * 0.12 * lit), (width + 3.0, a * 0.2 * lit), (width, a)] {
                    if let Some(p) = shape(PathBuilder::stroke(px(w)), r, n, from).filter(|_| a > 0.0) {
                        window.paint_path(p, color(to, a));
                    }
                }
            };
            let (slow, back) = (clock / 60.0 * TAU, -clock / 90.0 * TAU);
            line(214.0, 96, 0.0, 2.0, LEAD, 1.0);
            line(200.0, 96, 0.0, 1.0, LEAD, 0.6);
            line(79.0, 64, 0.0, 1.0, LEAD, 0.6);
            line(182.0, 6, back - FRAC_PI_2, 2.0, theme::CYAN, 1.0);
            line(158.0, 3, slow - FRAC_PI_2, 2.0, LEAD, 0.8);
            line(158.0, 3, slow + FRAC_PI_2, 2.0, LEAD, 0.8);
            let mut ticks = PathBuilder::stroke(px(1.0));
            for i in 0..72 {
                let a = slow + i as f32 * TAU / 72.0;
                ticks.move_to(at(202.0, a));
                ticks.line_to(at(if i % 6 == 0 { 212.0 } else { 207.0 }, a));
            }
            if let Ok(p) = ticks.build() {
                window.paint_path(p, color(LEAD, 0.6));
            }
            for i in 0..6 {
                let c = at(182.0, back - FRAC_PI_2 + i as f32 * TAU / 6.0);
                for (r, paint) in [(13.0, color(theme::CYAN, 1.0)), (11.0, theme::c(0x06141b).opacity(show))] {
                    let corner = |k: usize| {
                        let a = k as f32 * TAU / 6.0;
                        point(c.x + px(r * a.cos()), c.y + px(r * a.sin()))
                    };
                    let mut p = PathBuilder::fill();
                    p.move_to(corner(0));
                    (1..6).for_each(|k| p.line_to(corner(k)));
                    p.close();
                    if let Ok(p) = p.build() {
                        window.paint_path(p, paint);
                    }
                }
            }
        },
    )
    .absolute()
    .inset_0()
}

/// The pillar of light that comes up from the circle at the burst.
fn pillar(t: f32) -> impl IntoElement {
    const COLUMNS: usize = 30;
    let k = span(t, 1.0, 1.1);
    let show = if k < 0.25 { k / 0.25 } else if k < 0.6 { 1.0 - 0.15 * (k - 0.25) / 0.35 } else { 0.85 * (1.0 - (k - 0.6) / 0.4) };
    let width = 300.0 * if k < 0.25 { 0.1 + 0.9 * k / 0.25 } else { 1.0 - 0.45 * (k - 0.25) / 0.75 };
    let height = 590.0 * (0.3 + 0.7 * (k / 0.25).min(1.0));
    canvas(
        |_, _, _| {},
        move |b, _, window, _| {
            if k <= 0.0 || k >= 1.0 {
                return;
            }
            let foot = crate::scale::design(b.origin.y) + MIDDLE.1 + 230.0;
            let left = crate::scale::design(b.origin.x) + MIDDLE.0 - width / 2.0;
            let w = width / COLUMNS as f32;
            for i in 0..COLUMNS {
                // White in the middle, violet towards the sides.
                let off = ((i as f32 + 0.5) / COLUMNS as f32 - 0.5).abs() * 2.0;
                let core = (1.0 - off * 2.0).max(0.0);
                let color = theme::mix(theme::c(LEAD), white(), core);
                let a = show * if off < 0.5 { 0.35 + 0.4 * core } else { 0.7 * (1.0 - off) };
                // Fading out at the foot and towards the top.
                for (from, to, a0, a1) in [(0.0, 0.12, 0.0, a), (0.12, 0.55, a, a), (0.55, 1.0, a, 0.0)] {
                    let part = Bounds::new(point(px(left + i as f32 * w), px(foot - height * to)), size(px(w), px(height * (to - from))));
                    window.paint_quad(fill(part, linear_gradient(0.0, linear_color_stop(color.opacity(a0), 0.0), linear_color_stop(color.opacity(a1), 1.0))));
                }
            }
        },
    )
    .absolute()
    .inset_0()
}

/// The Spirit's focus and passive, its packs and staple cards, and its
/// starting sigil.
pub(crate) fn unlock_kit(who: &CharacterDef, db: &CardDb, data: &RogueData, dirs: &Paths) -> Option<Div> {
    let (spirit, l) = (who.spirit.as_ref()?, who.loadout(0)?);
    let passive = data.sigil(&spirit.passive).map(|p| p.text()).unwrap_or_default();
    // Room for the Continue button under a long passive.
    let long = passive.len() > 150;
    // A very long one: smaller, and no packs (the choice of Spirits has them).
    let longest = passive.len() > 400;
    let sigil = data.sigil(&l.relic).map(|s| {
        let head = h_flex()
            .justify_between()
            .items_center()
            .child(cy::bold(14.5).line_height(px(19.0)).text_color(theme::cy()).child(s.name.clone()))
            .child(div().font_family(theme::DISPLAY).text_color(theme::muted()).child(cy::spaced("STARTING SIGIL", 10.0, 0.24)));
        h_flex()
            .pt(px(if long { 7.0 } else { 10.0 }))
            .border_t_1()
            .border_color(theme::cya(0.3))
            .gap(px(12.0))
            .items_start()
            .child(sigil_icon(&dirs.sigils, s, 44.0))
            .child(v_flex().flex_1().min_w_0().gap(px(3.0)).child(head).child(div().text_size(px(13.5)).line_height(px(18.0)).child(s.text())))
    });
    Some(
        cy::panel(v_flex())
            .gap(px(if long { 7.0 } else { 10.0 }))
            .child(
                h_flex()
                    .pb(px(8.0))
                    .border_b_1()
                    .border_color(theme::cya(0.3))
                    .items_center()
                    .child(cy::section_head("target", "Focus"))
                    .child(div().flex_1())
                    .child(div().text_size(px(15.0)).text_color(white()).child(spirit.focus.clone())),
            )
            .child(cy::section_head("auto_awesome", "Passive"))
            .child(
                div()
                    .w_full()
                    .px(px(12.0))
                    .py(px(if long { 7.0 } else { 10.0 }))
                    .border_1()
                    .border_color(theme::cya(0.25))
                    .bg(theme::ca(0x020a10, 0.5))
                    .text_size(px(if longest { 12.0 } else { 13.5 }))
                    .line_height(px(if longest { 14.5 } else { 18.0 }))
                    .child(passive),
            )
            .children((!longest).then(|| kit_cards(l, if long { 0.6 } else if sigil.is_some() { 0.78 } else { 1.0 }, db, dirs).pl(px(12.0))))
            .children(sigil),
    )
}
