//! A deck's make-up at a glance: monsters / spells / traps as one split
//! bar with counts under it (the mockup's `.ratio`, on the trunk and the
//! round screen's deck card), and the monsters by level (`.curve`).

use gpui_kit::base::{h_flex, v_flex};
use gpui_kit::*;
use crate::scale::px;

use crate::theme;
use crate::widgets::cy;

/// Monster orange, spell green, trap pink.
pub const MONSTER: u32 = 0xff9a3b;
pub const SPELL: u32 = 0x1fd1a8;
pub const TRAP: u32 = 0xff4fd8;

/// The split bar (leaning segments, each as wide as its share) and
/// "22 MONSTERS · 12 SPELLS · 6 TRAPS" under it.
pub fn kind_ratio(mon: usize, spl: usize, trp: usize) -> Div {
    let kinds = [(mon, "Monsters", MONSTER), (spl, "Spells", SPELL), (trp, "Traps", TRAP)];
    let bar = h_flex().w_full().h(px(8.0)).gap(px(2.0)).children(kinds.iter().filter(|(n, ..)| *n > 0).map(|&(n, _, c)| {
        div()
            .relative()
            .h_full()
            .flex_basis(px(0.0))
            .flex_grow(n as f32)
            .child(cy::slant(3.0, cy::Paint { edge: theme::c(c).into(), body: theme::c(c).into() }))
    }));
    let labels = h_flex().w_full().justify_between().children(kinds.iter().map(|&(n, word, c)| {
        div()
            .font_family(theme::DISPLAY)
            .text_color(theme::c(c))
            .child(cy::spaced(&format!("{n} {}", word.to_uppercase()), 10.0, 0.08))
    }));
    v_flex().w_full().gap(px(6.0)).child(bar).child(labels)
}

/// Monsters by level, `counts` for levels 1 to 6 and 7+: striped cyan
/// bars `w` × `h` (counts over them), a rule, the levels under it.
pub fn level_curve(counts: &[usize; 7], w: f32, h: f32) -> Div {
    let peak = counts.iter().copied().max().unwrap_or(0).max(1) as f32;
    // Room for a bar: less its count (12) over it.
    let room = (h - 12.0).max(4.0);
    let bars = h_flex().w_full().h(px(h)).gap(px(4.0)).items_end().children(counts.iter().map(|&n| {
        let bar_h = (room * n as f32 / peak).max(2.0);
        // Stripes: 4px of bar, 2px gap, fading from cyan at the top.
        let stripes = (bar_h / 6.0).ceil().max(1.0) as usize;
        let bar = v_flex().w_full().h(px(bar_h)).gap(px(2.0)).overflow_hidden().children((0..stripes).map(|k| {
            let f = k as f32 / stripes as f32;
            div().flex_none().w_full().h(px(4.0)).bg(theme::mix(theme::cy(), theme::cya(0.25), f))
        }));
        v_flex()
            .flex_1()
            .items_center()
            .justify_end()
            .child(
                div()
                    .font_family(theme::DISPLAY)
                    .font_weight(FontWeight::BOLD)
                    .text_size(px(10.0))
                    .line_height(px(12.0))
                    .text_color(theme::fg())
                    .child(if n > 0 { n.to_string() } else { String::new() }),
            )
            .child(bar)
    }));
    let labels = h_flex().w_full().gap(px(4.0)).children((1..=7).map(|l| {
        div()
            .flex_1()
            .text_center()
            .font_family(theme::DISPLAY)
            .text_size(px(10.0))
            .text_color(theme::muted())
            .child(if l == 7 { "7+".to_string() } else { l.to_string() })
    }));
    v_flex()
        .flex_none()
        .w(px(w))
        .gap(px(2.0))
        .child(bars)
        .child(div().w_full().h(px(1.0)).bg(theme::cya(0.3)))
        .child(labels)
}
