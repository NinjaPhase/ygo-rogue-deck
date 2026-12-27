//! The card container: a dimmed black box holding a set of cards (a pile's
//! cards, cards to pick from), scrolling on its own when they don't fit,
//! with a thin bar at its right then.

use gpui_kit::*;
use crate::scale::px;
use gpui_kit::base::v_flex;

use crate::theme;
use crate::widgets::card_detail;

/// Room inside the box around the cards: a highlighted card stands out
/// past its tile (see `nav::tile`), so this keeps it from being cut off.
const PAD: f32 = 10.0;
/// Room for the scrollbar at the right, inside the box.
const BAR_W: f32 = 12.0;
/// The box's width over its cards': its padding, border and scrollbar room.
pub const OUTER_W: f32 = 2.0 * PAD + BAR_W + 2.0;

/// The box's height for `rows` rows of cards `card_w` wide, `gap` apart:
/// always that tall, however many cards it holds.
pub fn rows_h(rows: usize, card_w: f32, gap: f32) -> f32 {
    let card_h = card_w * card_detail::CARD_RATIO;
    rows as f32 * card_h + rows.saturating_sub(1) as f32 * gap + 2.0 * PAD
}

/// `content` (the cards) in the box, `h` tall (see [`rows_h`]), scrolled
/// by `handle` (the mouse wheel, the right stick, a highlighted card).
pub fn card_container(id: impl Into<ElementId>, handle: &ScrollHandle, h: f32, content: impl IntoElement) -> Div {
    div()
        .relative()
        .w_full()
        .bg(theme::ca(0x000000, 0.55))
        .border_1()
        .border_color(theme::cya(0.14))
        .child(
            // The scrollbar hangs 8px right of this, inside the box.
            div()
                .relative()
                .mr(px(BAR_W))
                .child(
                    v_flex()
                        .id(id)
                        .h(px(h))
                        .overflow_y_scroll()
                        .track_scroll(handle)
                        .p(px(PAD))
                        .child(content),
                )
                .children(card_detail::scrollbar(handle)),
        )
}
