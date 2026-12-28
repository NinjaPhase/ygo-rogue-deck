//! The sigils raising a card, as its detail lists them (the mockup's
//! `.cz-sigils`): up to two, a full row each (icon, name, what it adds);
//! more, a total line then compact chips two to a row, scrolling past
//! three rows so the card's text keeps its room.

use std::path::{Path, PathBuf};

use duel_core::rogue::Called;
use gpui_kit::*;
use crate::scale::px;
use gpui_kit::base::{h_flex, v_flex};

use crate::theme;
use crate::widgets::card_detail::{scroll_rail, thousands};
use crate::widgets::cy;
use crate::files::img;

/// Up to this many sigils get a full row each.
const FULL_ROWS: usize = 2;
/// The chip grid shows this many rows before it scrolls.
const CHIP_ROWS: usize = 3;
const ROW_H: f32 = 34.0;
const CHIP_H: f32 = 28.0;
const CHIP_GAP: f32 = 4.0;

/// One sigil raising a card: its icon's path, its name and what it adds
/// ("+300 ATK").
#[derive(Debug, Clone)]
pub struct SigilBonus {
    pub icon: PathBuf,
    pub name: String,
    pub bonus: String,
}

/// What `atk` and `def` add, as a sigil row says it: "+300 ATK", "+100
/// DEF", "+200 ATK/DEF", or "+300 ATK · +100 DEF" when they differ.
pub fn bonus_text(atk: i32, def: i32) -> String {
    let n = |v: i32| format!("{}{}", if v < 0 { "-" } else { "+" }, thousands(v.abs()));
    match (atk, def) {
        (0, 0) => String::new(),
        (a, 0) => format!("{} ATK", n(a)),
        (0, d) => format!("{} DEF", n(d)),
        (a, d) if a == d => format!("{} ATK/DEF", n(a)),
        (a, d) => format!("{} ATK · {} DEF", n(a), n(d)),
    }
}

fn sigil_img(path: &Path, size: f32) -> Img {
    img(path.to_path_buf()).size(px(size)).flex_none().object_fit(ObjectFit::Contain)
}

/// A lime-edged strip, fading out to the right.
fn strip(alpha: f32) -> Div {
    h_flex()
        .items_center()
        .border_l_2()
        .border_color(theme::c(theme::LIME))
        .bg(linear_gradient(90.0, linear_color_stop(theme::ca(theme::LIME, alpha), 0.0), linear_color_stop(theme::ca(theme::LIME, 0.02), 1.0)))
}

/// The list of `sigils`; `total` is the sum line shown over the chips
/// ("+1,600 ATK · +400 DEF"); `scroll` scrolls the chips. `None` when
/// there are no sigils.
pub fn sigil_list(sigils: &[SigilBonus], called: &Called, total: &str, scroll: &ScrollHandle) -> Option<Div> {
    if sigils.is_empty() {
        return None;
    }
    // Rows space their names out; chips, short of room, cut theirs short.
    let name = |s: &SigilBonus, size: f32, spaced: bool| {
        let d = div()
            .flex_1()
            .min_w_0()
            .overflow_hidden()
            .whitespace_nowrap()
            .font_family(theme::DISPLAY)
            .font_weight(FontWeight::BOLD)
            .text_size(px(size))
            .text_color(theme::fg());
        if spaced { d.child(cy::spaced(&s.name.to_uppercase(), size, 0.08)) } else { d.text_ellipsis().child(s.name.to_uppercase()) }
    };
    let bonus = |s: &SigilBonus, size: f32| {
        div().flex_none().font_family(theme::DISPLAY).text_size(px(size)).text_color(theme::c(theme::LIME)).child(s.bonus.clone())
    };
    if sigils.len() <= FULL_ROWS {
        return Some(v_flex().w_full().gap(px(6.0)).children(sigils.iter().map(|s| {
            strip(0.12).w_full().h(px(ROW_H)).pl(px(6.0)).pr(px(12.0)).gap(px(10.0)).child(sigil_img(&s.icon, 26.0)).child(name(s, 13.0, true)).child(bonus(s, 13.0))
        })));
    }
    let chips = sigils.iter().map(|s| {
        strip(0.1).min_w_0().h(px(CHIP_H)).pl(px(4.0)).pr(px(8.0)).gap(px(6.0)).child(sigil_img(&s.icon, 20.0)).child(name(s, 11.0, false)).child(bonus(s, 11.0))
    });
    let mut rows = Vec::new();
    let mut it = chips.peekable();
    while it.peek().is_some() {
        let pair: Vec<_> = it.by_ref().take(2).collect();
        let pad = 2 - pair.len();
        rows.push(
            h_flex()
                .w_full()
                .flex_none()
                .gap(px(6.0))
                .children(pair.into_iter().map(|c| c.flex_1().w_0()))
                .children((0..pad).map(|_| div().flex_1())),
        );
    }
    let shown_rows = sigils.len().div_ceil(2).min(CHIP_ROWS);
    let over = sigils.len().div_ceil(2) > CHIP_ROWS;
    let grid_h = shown_rows as f32 * CHIP_H + (shown_rows - 1) as f32 * CHIP_GAP;
    let grid = div()
        .id("zoom-sigils")
        .flex_1()
        .min_w_0()
        .h_full()
        .overflow_y_scroll()
        .track_scroll(scroll)
        .child(v_flex().gap(px(CHIP_GAP)).children(rows));
    let head = h_flex()
        .w_full()
        .justify_between()
        .items_center()
        .font_family(theme::DISPLAY)
        .text_size(px(12.0))
        .child(
            h_flex()
                .gap(px(6.0))
                .items_center()
                .text_color(theme::fg())
                .child(cy::ico("auto_awesome", 16.0).text_color(theme::c(theme::LIME)))
                .child(cy::spaced(&format!("{} {}", sigils.len(), called.uppers), 12.0, 0.12)),
        )
        .child(div().text_color(theme::c(theme::LIME)).child(total.to_string()));
    Some(
        v_flex()
            .w_full()
            .gap(px(6.0))
            .child(head)
            .child(h_flex().w_full().h(px(grid_h)).gap(px(6.0)).child(grid).children(over.then(|| scroll_rail(scroll)))),
    )
}

#[cfg(test)]
mod tests {
    use super::bonus_text;

    #[test]
    fn bonus_lines() {
        assert_eq!(bonus_text(300, 0), "+300 ATK");
        assert_eq!(bonus_text(0, 100), "+100 DEF");
        assert_eq!(bonus_text(200, 200), "+200 ATK/DEF");
        assert_eq!(bonus_text(1600, 400), "+1,600 ATK · +400 DEF");
        assert_eq!(bonus_text(0, 0), "");
    }
}
