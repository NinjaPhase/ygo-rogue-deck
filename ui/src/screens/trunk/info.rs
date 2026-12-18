//! The shown card (its own panel, beside the trunk): its name (sliding
//! round when too long for the line), then its
//! picture with its level, Attribute and Type icons and ATK/DEF beside it,
//! its text in a big box, and the copies in the deck and trunk.

use gpui_kit::*;
use crate::scale::px;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::base::{h_flex, v_flex};

use duel_core::rogue::{RogueData, RogueRun};
use duel_core::{CardId, SaveData};

use crate::app::AppView;
use crate::paths::card_art_path;
use crate::theme;
use crate::widgets::card_detail;
use crate::widgets::card_info::stats_beside;
use crate::widgets::cy;
use crate::widgets::marquee::marquee;
use super::state::with_trunk;
use super::{CARD_PANEL_W, TrunkView, in_deck, panel_plate, sigil_view};

/// The picture's width.
const ART_W: f32 = 104.0;
/// A copy count: its label over the figure.
fn count(label: &str, n: String, color: Hsla) -> Div {
    v_flex()
        .gap(px(2.0))
        .child(div().font_family(theme::DISPLAY).text_color(theme::muted()).whitespace_nowrap().child(cy::spaced(&label.to_uppercase(), 11.0, 0.16)))
        .child(cy::num(n, 22.0).text_color(color))
}

/// Whether card `id` can be marked for Golden Card Sleeve now: a sleeve
/// held with no card marked, and the card in the Deck.
pub(super) fn can_mark_golden(save: &SaveData, rogue: Option<(&RogueRun, &RogueData)>, id: CardId) -> bool {
    rogue.is_some_and(|(run, data)| run.unmarked_sleeve(data).is_some()) && in_deck(save, id) > 0
}

/// X on the open card detail: mark its card for Golden Card Sleeve, if
/// it can be.
pub(crate) fn mark_zoomed_golden(this: &mut AppView) -> bool {
    let Ok(data) = this.rogue_data() else { return false };
    let Some((t, save)) = this.trunk_mut() else { return false };
    let Some(id) = t.zoom.as_ref().and_then(|z| z.card()).map(|c| c.id) else { return false };
    let run = save.rogue.as_ref().map(|r| (r, &*data));
    if !can_mark_golden(save, run, id) {
        return false;
    }
    mark_golden(this, id);
    true
}

/// Mark card `id` for Golden Card Sleeve (for good), and save.
pub(super) fn mark_golden(this: &mut AppView, id: CardId) {
    let Ok(data) = this.rogue_data() else { return };
    let Some(save) = this.save.as_mut() else { return };
    let msg = match save.mark_golden_card(&data, id) {
        Ok(()) => this.write_save(),
        Err(()) => Some("Only a card in your Deck can be marked.".into()),
    };
    with_trunk(this, |t| t.message = msg);
}

/// The gold line under a card Golden Card Sleeve marked.
pub(super) fn golden_line(sleeve: &str) -> Div {
    let gold = theme::c(theme::GOLD);
    h_flex()
        .w_full()
        .flex_none()
        .gap(px(8.0))
        .items_center()
        .px_2()
        .py_1()
        .border_1()
        .border_color(gold.opacity(0.6))
        .bg(gold.opacity(0.1))
        .text_color(gold)
        .child(cy::ico("star", 18.0))
        .child(div().font_family(theme::DISPLAY).font_weight(FontWeight::BOLD).child(cy::spaced("GOLDEN CARD", 12.0, 0.14)))
        .child(div().flex_1())
        .child(div().text_xs().child(sleeve.to_string()))
}

/// The card panel: the card the highlight or pointer is on. Why the last
/// move was refused shows in red in place of its text.
pub(super) fn info_panel(view: TrunkView, cx: &mut Context<AppView>) -> Div {
    let TrunkView { state, save, db, img_dir, rogue, sigil_dir, .. } = view;
    let muted = theme::muted();
    // With a mouse, the Related panel opens (and closes) from here: a
    // trunk card's only (a deck card's LB goes back to the trunk).
    let open = state.related.as_ref().is_some_and(|r| !r.is_closing());
    let has_related = !state.selected_in_deck && state.selected.is_some_and(|id| !db.related(id).is_empty());
    let related_btn = (has_related || open).then(|| {
        div()
            .id("info-related")
            .flex_none()
            .size(px(26.0))
            .flex()
            .items_center()
            .justify_center()
            .cursor_pointer()
            .border_1()
            .border_color(if open { theme::cy() } else { theme::cya(0.3) })
            .bg(if open { theme::cya(0.18) } else { theme::ca(0x000a10, 0.4) })
            .text_color(theme::cy())
            .hover(|d| d.border_color(theme::cy()))
            .child(cy::ico("stacks", 18.0))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, _: &MouseDownEvent, _, cx| {
                    if open {
                        super::close_related(this);
                    } else {
                        super::open_related(this, None);
                    }
                    cx.notify();
                }),
            )
    });
    let info = state.selected.and_then(|id| Some((id, db.get(id)?))).map(|(id, c)| {
        let (stats, _) = sigil_view(c, rogue, sigil_dir);
        let refused = state.message.clone().or_else(|| save.can_add(db, id).err().filter(|_| save.in_trunk(id) > 0).map(|e| e.to_string()));
        let refused_now = refused.is_some();
        let (text, color) = match refused {
            Some(m) => (m, theme::c(theme::RED)),
            None => (c.text.clone(), theme::fg()),
        };
        // Listed in the Related panel: the words that relate it lit up;
        // and not owned, said so in place of the counts.
        let related = state.related.as_ref().filter(|r| !r.is_closing() && r.card != id);
        let words = related.and_then(|r| super::related::matched(db, r, id)).filter(|_| !refused_now);
        let unowned = related.is_some() && save.owned(id) == 0;
        let text_el = match words {
            Some(w) => {
                let mark = if unowned { theme::mg() } else { theme::cy() };
                let marks = super::related::marks(&text, w);
                card_detail::text_box_marked("card-text", text, marks, mark, color, 18.0, &state.desc_scroll)
            }
            None => card_detail::text_box("card-text", text, color, 18.0, &state.desc_scroll),
        };
        let not_owned = h_flex()
            .w_full()
            .flex_none()
            .gap(px(8.0))
            .items_center()
            .pt(px(8.0))
            .border_t_1()
            .border_dashed()
            .border_color(theme::mg().opacity(0.4))
            .text_color(theme::mg())
            .child(cy::ico("lock", 18.0))
            .child(div().font_family(theme::DISPLAY).font_weight(FontWeight::BOLD).child(cy::spaced("NOT OWNED", 13.0, 0.16)));
        let counts = h_flex()
            .w_full()
            .flex_none()
            .justify_between()
            .pt(px(8.0))
            .border_t_1()
            .border_dashed()
            .border_color(theme::cya(0.25))
            .child(count("In deck", in_deck(save, id).to_string(), theme::c(theme::LIME)))
            .child(count("In trunk", save.in_trunk(id).to_string(), theme::fg()))
            .child(count("Owned", save.owned(id).to_string(), theme::fg()));
        // Golden Card Sleeve: the card it marked (marked from the card
        // detail, Select).
        let golden = rogue.and_then(|(run, data)| run.marked_card(data)).filter(|(_, c)| *c == id).map(|(s, _)| golden_line(&s.name));
        v_flex()
            .relative()
            .size_full()
            .gap(px(10.0))
            // Too long for one line, the name slides round.
            .child(
                h_flex()
                    .flex_none()
                    .w_full()
                    .gap(px(8.0))
                    .items_center()
                    .child(div().flex_1().min_w_0().child(marquee("card-name", &state.name_scroll, state.shown_since, || cy::title(&c.name, 18.0))))
                    .children(related_btn),
            )
            .child(
                h_flex()
                    .flex_none()
                    .gap(px(14.0))
                    .items_start()
                    .child(card_detail::framed(card_art_path(img_dir, id, state.selected_art.as_deref()), ART_W))
                    .child(stats_beside(c, stats)),
            )
            .children(golden)
            .child(text_el)
            .map(|d| if unowned { d.child(not_owned) } else { d.child(counts) })
    });
    div()
        .relative()
        .flex_none()
        .w(px(CARD_PANEL_W))
        .h_full()
        .p(px(12.0))
        .child(panel_plate(16.0))
        .children(info)
        .children(state.selected.is_none().then(|| {
            div()
                .relative()
                .font_family(theme::MONO)
                .text_size(px(15.0))
                .line_height(px(22.0))
                .text_color(muted)
                .child("Point at a card to see it here. A (or a click) moves it between trunk and deck; SELECT (or a right-click) shows its details.")
        }))
}
