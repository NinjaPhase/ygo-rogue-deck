//! Text pieces most screens use: headings, a screen's title row, stats, and
//! the menu column's layout.

use gpui_kit::*;
use crate::scale::px;
use gpui_kit::base::{h_flex, v_flex};

use crate::theme::{self, MENU_LEFT, MENU_TOP};
use crate::widgets::cy;

/// A menu screen's layout: a column on the left, `MENU_TOP` from the top.
pub(crate) fn menu_screen() -> Div {
    v_flex()
        .size_full()
        .pt(px(MENU_TOP))
        .px(px(MENU_LEFT))
        .pb_6()
        .gap_2()
        .items_start()
        .text_color(white())
}

pub(crate) fn heading(text: impl Into<SharedString>) -> Div {
    let text: SharedString = text.into();
    cy::title(text, 30.0)
}

pub(crate) fn subheading(text: impl Into<SharedString>) -> Div {
    cy::kicker(text.into())
}

/// A screen's title row: an icon, the name and a muted "// what to do".
pub(crate) fn screen_title(icon: &str, name: impl AsRef<str>, hint: impl AsRef<str>) -> Div {
    h_flex()
        .gap_4()
        .items_center()
        .child(cy::ico(icon, 34.0).text_color(theme::cy()))
        .child(cy::title(name, 34.0))
        .child(cy::kicker(hint))
}

/// An icon and a number, side by side.
pub(crate) fn stat(icon: &str, color: Hsla, value: impl Into<SharedString>) -> Div {
    h_flex()
        .gap_1()
        .items_center()
        .child(cy::ico(icon, 18.0).text_color(color))
        .child(cy::bold(16.0).child(value.into()))
}

/// A `stat` `chars` characters wide whatever its value, so the stats beside
/// it don't move as numbers grow.
pub(crate) fn stat_fixed(icon: &str, color: Hsla, value: impl Into<SharedString>, chars: usize) -> Div {
    // The icon, the gap, then Orbitron Bold 16px digits (about 13px each).
    stat(icon, color, value).flex_none().w(px(24.0 + 13.0 * chars as f32))
}
