//! The deck panel (right, filling the rest): the deck's count and make-up, every copy as a
//! grid with empty slots up to the most it may hold (it scrolls), and the
//! extra deck's two fixed rows at its foot, at the same card size.

use duel_core::card::CardKind;
use duel_core::save::{DECK_MAX, EXTRA_MAX};
use gpui_kit::*;
use crate::scale::px;
use gpui_kit::base::{h_flex, v_flex};

use crate::app::AppView;
use crate::paths::card_art_path;
use crate::theme;
use crate::widgets::card_detail::{CARD_RATIO, scroll_rail};
use crate::widgets::card_tile::{SlotKind, card_slot, deck_card};
use crate::widgets::cy;
use crate::widgets::deck_stats::{kind_ratio, level_curve};
use crate::widgets::nav::{self, PadNav, Target};
use super::state::{DeckCopy, deck_copies, open_zoom, remove, select_in, with_trunk};
use super::{DECK_CARD_W, DECK_COLS, TrunkView, panel_plate};

/// Between rows of cards.
const ROW_GAP: f32 = 10.0;
/// The scroll rail beside the main deck, and the room it takes.
const RAIL_ROOM: f32 = 20.0;

/// Rows of `DECK_COLS` from `cells`, spread across.
fn rows(cells: Vec<AnyElement>, gap: f32) -> Div {
    let mut out = v_flex().w_full().gap(px(gap));
    let mut it = cells.into_iter().peekable();
    while it.peek().is_some() {
        let row: Vec<_> = it.by_ref().take(DECK_COLS).collect();
        let pad = DECK_COLS - row.len();
        out = out.child(h_flex().w_full().justify_between().children(row).children((0..pad).map(|_| div().flex_none().w(px(DECK_CARD_W)))));
    }
    out
}

/// The marker on Golden Card Sleeve's card.
fn gold_star() -> Div {
    div()
        .absolute()
        .top(px(-5.0))
        .right(px(-5.0))
        .size(px(16.0))
        .flex()
        .items_center()
        .justify_center()
        .rounded_full()
        .bg(theme::c(theme::GOLD))
        .text_color(theme::c(theme::ON_LIT))
        .child(cy::ico("star", 12.0))
}

/// One copy in the deck, the controller reaching it in `group`; A (or a
/// click) puts it back in the trunk, a right-click shows its details.
fn copy_tile(view: TrunkView, group: &'static str, i: usize, copy: &DeckCopy, cx: &mut Context<AppView>) -> AnyElement {
    let (id, art) = (copy.0, copy.1.clone());
    let key: ElementId = (group, i).into();
    let t = cx.global::<PadNav>().hot_t(&key);
    let tile = deck_card(key.clone(), card_art_path(view.img_dir, id, art.as_deref()), DECK_CARD_W, t);
    // Golden Card Sleeve's card: a gold star in the corner.
    let golden = view.rogue.and_then(|(run, data)| run.marked_card(data)).is_some_and(|(_, c)| c == id);
    let tile = if golden { tile.border_1().border_color(theme::c(theme::GOLD)).child(gold_star()) } else { tile };
    let (a1, a2, a3, a4) = (art.clone(), art.clone(), art.clone(), art);
    let zoom_key = key.clone();
    let target = Target::new(key).group(group);
    let target = if group == "deck" { target.scroll(&view.state.deck_scroll) } else { target };
    let target = target.on_focus(move |this, _, _| {
        select_in(this, id, a2.as_deref(), true);
        with_trunk(this, |t| t.deck_group = Some(group));
    });
    let hover: nav::Action = Box::new(move |this, _, cx| {
        if !cx.global::<PadNav>().gamepad() {
            select_in(this, id, a1.as_deref(), true);
        }
    });
    nav::custom(target, true, tile, cx, Some(Box::new(move |this, _, _| remove(this, id, a3.clone()))), Some(hover))
        .on_mouse_down(
            MouseButton::Right,
            cx.listener(move |this, _: &MouseDownEvent, _, cx| {
                select_in(this, id, a4.as_deref(), true);
                with_trunk(this, |t| t.deck_group = Some(group));
                open_zoom(this, group, &zoom_key);
                cx.notify();
            }),
        )
        .into_any_element()
}

/// The deck panel, every copy a card the controller can reach.
pub(super) fn deck_panel(view: TrunkView, cx: &mut Context<AppView>) -> Div {
    let TrunkView { state, save, db, .. } = view;
    let muted = theme::muted();
    let n = save.deck.len();
    let deck_min = save.deck_min();
    let count_color: Hsla = if (deck_min..=DECK_MAX).contains(&n) { theme::c(theme::LIME) } else { theme::c(theme::RED) };
    let kinds = |k: CardKind| save.deck.iter().filter(|id| db.get(**id).is_some_and(|c| c.kind == k)).count();
    // Monsters by level: 1 to 6, then 7 and up.
    let mut levels = [0usize; 7];
    for c in save.deck.iter().filter_map(|id| db.get(*id)).filter(|c| c.kind == CardKind::Monster) {
        levels[(c.level.clamp(1, 7) - 1) as usize] += 1;
    }

    // Title, count and level curve; the make-up bar on a line under them.
    let head = h_flex()
        .flex_none()
        .flex_wrap()
        .gap(px(10.0))
        .items_center()
        .child(cy::section_head("style", "Main deck"))
        .child(
            h_flex()
                .items_end()
                .gap_1()
                // A soft halo (glow copies of a number that changes leave ghosts).
                .child(cy::num(n.to_string(), 34.0).text_color(count_color).rounded(px(16.0)).shadow(vec![BoxShadow {
                    color: count_color.opacity(0.18),
                    offset: point(px(0.0), px(0.0)),
                    blur_radius: px(18.0),
                    spread_radius: px(-4.0),
                    inset: false,
                }]))
                .child(div().pb(px(6.0)).font_family(theme::DISPLAY).text_size(px(13.0)).text_color(muted).child(format!("/{deck_min}–{DECK_MAX}"))),
        )
        .child(div().flex_1())
        .child(level_curve(&levels, 170.0, 34.0))
        .child(div().w_full().child(kind_ratio(kinds(CardKind::Monster), kinds(CardKind::Spell), kinds(CardKind::Trap))));

    let rogue = view.rogue.map(|(_, d)| d);
    let main = deck_copies(save, db, rogue, state.deck_sort, &save.deck);
    let mut cells: Vec<AnyElement> = main.iter().enumerate().map(|(i, c)| copy_tile(view, "deck", i, c, cx)).collect();
    cells.extend((main.len()..DECK_MAX).map(|_| card_slot(SlotKind::Main, DECK_CARD_W).into_any_element()));

    let extra = deck_copies(save, db, rogue, state.deck_sort, &save.extra);
    let extra_color = if save.extra.len() <= EXTRA_MAX { muted } else { theme::c(theme::RED) };
    let mut extra_cells: Vec<AnyElement> = extra.iter().enumerate().map(|(i, c)| copy_tile(view, "extra", i, c, cx)).collect();
    extra_cells.extend((extra.len()..EXTRA_MAX).map(|_| card_slot(SlotKind::Extra, DECK_CARD_W).into_any_element()));
    let extra_section = v_flex()
        .flex_none()
        .pt(px(8.0))
        .gap(px(6.0))
        .border_t_1()
        .border_dashed()
        .border_color(theme::cya(0.25))
        .child(
            h_flex()
                .items_center()
                .justify_between()
                .child(
                    h_flex()
                        .gap_2()
                        .items_center()
                        .text_color(theme::mg())
                        .child(cy::ico("layers", 18.0))
                        .child(div().font_family(theme::DISPLAY).font_weight(FontWeight::BOLD).child(cy::spaced("EXTRA DECK", 12.0, 0.14))),
                )
                .child(div().font_family(theme::DISPLAY).text_size(px(13.0)).text_color(extra_color).child(format!("{} / {EXTRA_MAX}", save.extra.len()))),
        )
        // Always room for two rows (the most it holds), and a few px more so
        // rounding never clips the bottom row's edge.
        .child(div().flex_none().mr(px(RAIL_ROOM)).h(px(2.0 * DECK_CARD_W * CARD_RATIO + ROW_GAP + 3.0)).overflow_hidden().child(rows(extra_cells, ROW_GAP)));

    // The main deck scrolls, fading out at its foot, its rail beside it.
    let (_, fade) = theme::fill();
    let main_grid = h_flex()
        .relative()
        .flex_1()
        .min_h_0()
        .gap(px(RAIL_ROOM - 14.0))
        .child(
            div()
                .relative()
                .flex_1()
                .min_w_0()
                .h_full()
                .child(div().id("deck-scroll").size_full().overflow_y_scroll().track_scroll(&state.deck_scroll).child(rows(cells, ROW_GAP).pt(px(2.0)).pb(px(16.0))))
                .child(
                    div()
                        .absolute()
                        .left_0()
                        .right_0()
                        .bottom_0()
                        .h(px(24.0))
                        .bg(linear_gradient(180.0, linear_color_stop(fade.opacity(0.0), 0.0), linear_color_stop(fade, 1.0))),
                ),
        )
        .child(scroll_rail(&state.deck_scroll));

    v_flex()
        .relative()
        .flex_1()
        .min_w_0()
        .h_full()
        .px(px(16.0))
        .py(px(14.0))
        .gap(px(12.0))
        .child(panel_plate(16.0))
        .child(head)
        .child(main_grid)
        .child(extra_section)
}
