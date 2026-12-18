//! Tabs: a row of them sharing the width, the open one lit (filled in the
//! lead colour), LB / RB glyphs at the ends. One look for every tab row
//! (the duel information screen, the pick grid, a card list's sides).

use gpui_kit::*;
use crate::scale::px;
use gpui_kit::base::h_flex;
use gpui_kit::prelude::FluentBuilder as _;

use crate::theme;
use crate::widgets::cy;

/// A tab's height.
pub const TAB_H: f32 = 40.0;

/// One tab: `icon` (if any), `label`, and `count` (how many it holds, if
/// shown); lit when `on`. Sizes itself to share its row's width.
pub fn tab(id: impl Into<ElementId>, icon: Option<&str>, label: &str, count: Option<usize>, on: bool) -> Stateful<Div> {
    let (fg, bg, edge) = if on {
        (theme::c(theme::ON_LIT), theme::cy(), white())
    } else {
        (theme::muted(), theme::ca(0x041c28, 0.6), theme::cya(0.18))
    };
    h_flex()
        .id(id)
        .flex_1()
        .min_w_0()
        .h(px(TAB_H))
        .px(px(12.0))
        .gap(px(8.0))
        .items_center()
        .justify_center()
        .bg(bg)
        .border_1()
        .border_color(edge)
        .text_color(fg)
        .cursor_pointer()
        .when(on, |d| d.shadow(cy::halo(theme::cya(0.5), 14.0)))
        .children(icon.map(|i| cy::ico(i, 18.0)))
        .child(cy::bold(13.0).truncate().child(cy::spaced(&label.to_uppercase(), 13.0, 0.12)))
        .children(count.map(|n| {
            div()
                .flex_none()
                .px(px(6.0))
                .bg(if on { theme::c(theme::ON_LIT).opacity(0.15) } else { theme::cya(0.12) })
                .font_family(theme::MONO)
                .text_size(px(13.0))
                .child(n.to_string())
        }))
}

/// The row: `lb`, the tabs, `rb` (the controller's glyphs for the tab
/// before / after).
pub fn tab_row(lb: impl IntoElement, tabs: Vec<Stateful<Div>>, rb: impl IntoElement) -> Div {
    h_flex().flex_none().w_full().gap(px(8.0)).items_center().child(lb).children(tabs).child(rb)
}
