//! The trunk panel (left, top): the filter buttons, then the player's
//! cards as small tiles, filtered and sorted, with a scroll rail.

use duel_core::rogue::RogueData;
use duel_core::{CardDb, CardId, SaveData};
use gpui_kit::*;
use crate::scale::px;
use gpui_kit::base::{h_flex, v_flex};

use crate::app::AppView;
use crate::paths::card_art_path;
use crate::theme;
use crate::widgets::card_detail;
use crate::widgets::card_tile::mini_card;
use crate::widgets::nav::{self, PadNav, Target};
use super::filters::filter_row;
use super::state::{add, open_zoom, select_in};
use super::{MINI_COLS, MINI_W, TrunkEntry, TrunkState, TrunkView, in_deck, panel_plate, sort_key_by, tile_key, trunk_entries};

/// The trunk's cards as shown (filtered and sorted), and the count line
/// ("12 cards", "3 of 12 cards").
/// Ghosts (×0): cards whose every copy is in the deck keep their slot, so
/// moving the last copy doesn't shift the tiles after it.
/// `rogue`: the Rogue data, so Attack and Defense count the open run's
/// sigils.
pub(super) fn shown_entries(state: &TrunkState, save: &SaveData, db: &CardDb, rogue: Option<&RogueData>) -> (Vec<TrunkEntry>, String) {
    let all = trunk_entries(save);
    let all_total: u32 = all.iter().map(|(_, _, n)| n).sum();
    let mut trunk: Vec<TrunkEntry> = all
        .into_iter()
        .filter(|(id, _, _)| state.filter.is_empty() || db.get(*id).is_some_and(|c| state.filter.matches(c)))
        .collect();
    let run = save.rogue.as_ref().zip(rogue);
    let bonus = |id: CardId| match (run, db.get(id)) {
        (Some((run, data)), Some(c)) if c.is_monster() => run.sigil_bonus(data, c),
        _ => (0, 0),
    };
    trunk.sort_by_cached_key(|(id, _, _)| sort_key_by(state.sort, db, *id, save.acquired(*id), bonus(*id)));
    let trunk_total: u32 = trunk.iter().map(|(_, _, n)| n).sum();
    let plural = |n: u32| if n == 1 { "card" } else { "cards" };
    let count_text = if state.filter.is_empty() {
        format!("{all_total} {}", plural(all_total))
    } else {
        format!("{trunk_total} of {all_total} {}", plural(all_total))
    };
    (trunk, count_text)
}

/// The panel: the filter buttons over the grid of `trunk` tiles.
pub(super) fn trunk_panel(view: TrunkView, trunk: &[TrunkEntry], cx: &mut Context<AppView>) -> Div {
    let TrunkView { state, save, db, img_dir, .. } = view;
    let muted = theme::muted();
    let tiles: Vec<_> = trunk
        .iter()
        .map(|(id, art, n)| {
            let (id, n, art) = (*id, *n, art.clone());
            let ghost = n == 0;
            let can = save.can_add(db, id).is_ok();
            let key: ElementId = ("trunk", tile_key(id, art.as_deref())).into();
            let t = cx.global::<PadNav>().hot_t(&key);
            let path = card_art_path(img_dir, id, art.as_deref());
            let tile = mini_card(key.clone(), path, MINI_W, n, in_deck(save, id), !can, t);
            let key_for_zoom = key.clone();
            let (a1, a2, a3, a4) = (art.clone(), art.clone(), art.clone(), art);
            let target = Target::new(key).group("trunk").scroll(&state.trunk_scroll).on_focus(move |this, _, _| {
                select_in(this, id, a2.as_deref(), false);
            });
            let activate: Option<nav::Action> = (!ghost).then(|| -> nav::Action { Box::new(move |this, _, _| add(this, id, a3.clone())) });
            let hover: nav::Action = Box::new(move |this, _, cx| {
                if !cx.global::<PadNav>().gamepad() {
                    select_in(this, id, a1.as_deref(), false);
                }
            });
            let zoom_key = key_for_zoom.clone();
            nav::custom(target, true, tile, cx, activate, Some(hover)).on_mouse_down(
                MouseButton::Right,
                cx.listener(move |this, _: &MouseDownEvent, _, cx| {
                    select_in(this, id, a4.as_deref(), false);
                    open_zoom(this, "trunk", &zoom_key);
                    cx.notify();
                }),
            )
        })
        .collect();
    // Rows of `MINI_COLS`, spread across; the last row's gaps kept even.
    let mut rows = Vec::new();
    let mut it = tiles.into_iter().peekable();
    while it.peek().is_some() {
        let row: Vec<_> = it.by_ref().take(MINI_COLS).collect();
        let pad = MINI_COLS - row.len();
        rows.push(
            h_flex()
                .w_full()
                .justify_between()
                .children(row)
                .children((0..pad).map(|_| div().flex_none().w(px(MINI_W)))),
        );
    }
    let empty_text = if save.trunk.is_empty() {
        "Your trunk is empty. Buy packs in the Shop."
    } else {
        "No cards match the filters."
    };
    let (_, fade) = theme::fill();
    let grid = div()
        .relative()
        .flex_1()
        .min_w_0()
        .h_full()
        .child(
            div()
                .id("trunk-scroll")
                .size_full()
                .overflow_y_scroll()
                .track_scroll(&state.trunk_scroll)
                .child(v_flex().px(px(8.0)).pt(px(12.0)).pb(px(24.0)).gap(px(12.0)).children(rows))
                .children(trunk.iter().all(|(_, _, n)| *n == 0).then(|| div().px_2().text_sm().text_color(muted).child(empty_text))),
        )
        // The grid fades out at its foot.
        .child(
            div()
                .absolute()
                .left_0()
                .right_0()
                .bottom_0()
                .h(px(28.0))
                .bg(linear_gradient(180.0, linear_color_stop(fade.opacity(0.0), 0.0), linear_color_stop(fade, 1.0))),
        );
    v_flex()
        .relative()
        .flex_1()
        .min_h_0()
        .w_full()
        .p(px(12.0))
        .gap(px(10.0))
        .child(panel_plate(16.0))
        .child(filter_row(view, cx))
        .child(h_flex().relative().flex_1().min_h_0().gap(px(6.0)).child(grid).child(card_detail::scroll_rail(&state.trunk_scroll)))
}
