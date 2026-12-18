//! The trunk's filter buttons and their popups, and the sort boxes and
//! their lists (the mockup's `.td-filters`, `.popover` and `.sortbox`).

use std::collections::BTreeSet;

use duel_core::CardDb;
use gpui_kit::*;
use crate::scale::px;
use gpui_kit::base::{h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;

use crate::app::AppView;
use crate::gamepad::PadButton;
use crate::theme;
use crate::widgets::card_icons;
use crate::widgets::cy;
use crate::widgets::nav::{self, PadNav, Target};
use super::state::{toggle_pick, with_trunk};
use super::{FilterKind, GAP, Popup, SortBy, SortSide, TrunkState, TrunkView, glyph};

/// A filter button's height, least width and icon.
const TOGGLE_H: f32 = 32.0;
const TOGGLE_W: f32 = 38.0;
const TOGGLE_ICON: f32 = 20.0;
/// The space between filter buttons.
const FILTER_GAP: f32 = 6.0;
/// A filter popup's options: this many to a row, each this size.
const GRID_COLS: usize = 4;
const OPT_W: f32 = 52.0;
const OPT_ICON: f32 = 32.0;
/// A word-list filter's options (Level), and "None".
const WORD_W: f32 = 120.0;
const WORD_H: f32 = 34.0;
const NONE_H: f32 = 40.0;
/// A sort box's width (room for "Trunk Sort" and "Monster Type" side by
/// side); its list shows this many rows, then scrolls.
const SORT_W: f32 = 316.0;
const SORT_ITEM_H: f32 = 34.0;
const SORT_ROWS: f32 = 4.5;

/// A box drawn under the element it belongs to (whose wrapper must be
/// `relative`), lined up with its `right` or left edge (the left one moved
/// `shift` further left), above everything else.
fn drop_down(content: impl IntoElement, right: bool, shift: f32) -> impl IntoElement {
    let d = div().absolute().top(relative(1.0)).pt(px(6.0)).child(content);
    deferred(if right { d.right_0() } else { d.left(px(-shift)) }).with_priority(1)
}

/// The room inside the trunk column (its panel's padding either side).
const COLUMN_INNER_W: f32 = super::SIDE_W - 24.0;
/// A filter popup's width: its options and the box's padding.
fn popup_w(kind: FilterKind) -> f32 {
    match kind {
        FilterKind::Level => WORD_W + 24.0,
        _ => GRID_COLS as f32 * OPT_W + (GRID_COLS - 1) as f32 * GAP + 24.0,
    }
}
/// How far the popup of the `i`th filter button must move left to stay
/// inside the trunk column (the card panel is right beside it).
fn popup_shift(i: usize, kind: FilterKind) -> f32 {
    let button_x = i as f32 * (TOGGLE_W + FILTER_GAP);
    (button_x + popup_w(kind) - COLUMN_INNER_W).max(0.0)
}

/// A reachable popup option of `w` × `h`: its look (`option_plate`) behind
/// `content(t)`, where `t` is how far it is highlighted.
#[allow(clippy::too_many_arguments)]
fn option(
    key: ElementId,
    target: Target,
    w: Option<f32>,
    h: f32,
    picked: bool,
    content: impl FnOnce(f32) -> Div,
    cx: &mut Context<AppView>,
    on: impl Fn(&mut AppView, &mut Window, &mut Context<AppView>) + 'static,
) -> Stateful<Div> {
    let t = cx.global::<PadNav>().hot_t(&key);
    let el = div()
        .id(key)
        .relative()
        .flex_none()
        .h(px(h))
        .cursor_pointer()
        .when_some(w, |d, w| d.w(px(w)))
        .when(w.is_none(), |d| d.w_full())
        .text_color(theme::fg())
        .child(cy::option_plate(picked, t))
        .child(content(t).relative().size_full());
    nav::custom(target, true, el, cx, Some(Box::new(on)), None)
}

/// The filter buttons, icons only, with X (to reach them) at the right.
/// A button is lit while its filter has picks, showing the first one's
/// icon; its popup drops from it.
pub(crate) fn filter_row(view: TrunkView, cx: &mut Context<AppView>) -> Div {
    let state = view.state;
    let mut row = h_flex().relative().flex_none().gap(px(FILTER_GAP)).items_center();
    for (i, kind) in FilterKind::ALL.into_iter().enumerate() {
        let picks = &state.filter.picks[kind.index()];
        let on = !picks.is_empty();
        let open = state.popup == Some(Popup::Filter(kind));
        let icon = picks.iter().find_map(|k| kind.option_icon(k)).unwrap_or_else(|| kind.icon().into());
        let key: ElementId = ("filter", i).into();
        let t = cx.global::<PadNav>().hot_t(&key);
        let el = div()
            .id(key.clone())
            .relative()
            .flex_none()
            .h(px(TOGGLE_H))
            .min_w(px(TOGGLE_W))
            .px(px(8.0))
            .flex()
            .items_center()
            .justify_center()
            .cursor_pointer()
            .child(cy::toggle_plate(on, open, t))
            .children(card_icons::icon(&icon, TOGGLE_ICON).map(|i| div().relative().child(i)));
        let target = Target::new(key).layer(1).primary_if(i == state.bar_focus).on_focus(move |this, _, _| {
            with_trunk(this, |t| t.bar_focus = i);
        });
        let button = nav::custom(
            target,
            state.filter_bar,
            el,
            cx,
            Some(Box::new(move |this, _, _| with_trunk(this, |t| t.toggle_popup(Popup::Filter(kind))))),
            None,
        );
        let popup = open.then(|| drop_down(filter_popup(kind, state, view.db, cx), false, popup_shift(i, kind)));
        row = row.child(div().relative().child(button).children(popup));
    }
    row.child(div().flex_1()).child(glyph(view, PadButton::X, cx))
}

/// A filter's options, `GRID_COLS` to a row (Level: a list of words), with
/// "None" under them.
fn filter_popup(kind: FilterKind, state: &TrunkState, db: &CardDb, cx: &mut Context<AppView>) -> Div {
    let picks = &state.filter.picks[kind.index()];
    if kind == FilterKind::Level {
        return word_list_popup(kind, picks, db, cx);
    }
    let grid_w = GRID_COLS as f32 * OPT_W + (GRID_COLS - 1) as f32 * GAP;
    let options = kind.options(db);
    let grid = div().flex().flex_row().flex_wrap().gap(px(GAP)).w(px(grid_w)).children(options.into_iter().enumerate().map(|(i, key)| {
        let picked = picks.contains(&key);
        // Just the icon; its name only where there is none.
        let face = match kind.option_icon(&key).and_then(|r| card_icons::icon(&r, OPT_ICON)) {
            Some(icon) => icon.into_any_element(),
            None => div().text_xs().child(kind.option_label(&key)).into_any_element(),
        };
        let id: ElementId = ("filter-opt", i).into();
        let target = Target::new(id.clone()).layer(2).primary_if(i == 0);
        option(id, target, Some(OPT_W), OPT_W, picked, |_| h_flex().items_center().justify_center().child(face), cx, move |this, _, _| {
            toggle_pick(this, kind, &key)
        })
    }));
    cy::popover().w(px(grid_w + 24.0)).child(cy::popover_title(kind.label())).child(grid).child(none_item(kind, cx))
}

/// "None": drop `kind`'s picks and close its popup.
fn none_item(kind: FilterKind, cx: &mut Context<AppView>) -> Stateful<Div> {
    let id: ElementId = "filter-none".into();
    let target = Target::new(id.clone()).layer(2);
    let face = |_| {
        h_flex()
            .items_center()
            .justify_center()
            .font_family(theme::DISPLAY)
            .text_color(theme::muted())
            .child(cy::spaced("NONE", 12.0, 0.14))
    };
    option(id, target, None, NONE_H, false, face, cx, move |this, _, _| {
        with_trunk(this, |t| {
            t.set_filter(|f| f.picks[kind.index()].clear());
            t.popup = None;
        });
    })
}

/// A filter whose options are words (level bands): one column.
fn word_list_popup(kind: FilterKind, picks: &BTreeSet<String>, db: &CardDb, cx: &mut Context<AppView>) -> Div {
    let items = kind.options(db).into_iter().enumerate().map(|(i, key)| {
        let picked = picks.contains(&key);
        let label = kind.option_label(&key);
        let id: ElementId = ("filter-opt", i).into();
        let target = Target::new(id.clone()).layer(2).primary_if(i == 0);
        let face = move |_| {
            h_flex()
                .px_3()
                .items_center()
                .font_family(theme::DISPLAY)
                .text_size(px(13.0))
                .when(picked, |d| d.text_color(theme::c(theme::GOLD)).font_weight(FontWeight::EXTRA_BOLD))
                .child(label)
        };
        option(id, target, Some(WORD_W), WORD_H, picked, face, cx, move |this, _, _| toggle_pick(this, kind, &key))
    });
    cy::popover()
        .w(px(WORD_W + 24.0))
        .child(cy::popover_title(kind.label()))
        .child(v_flex().gap_1().children(items))
        .child(none_item(kind, cx))
}

/// The two sort boxes: Trunk Sort (left) and Deck Sort (right).
pub(crate) fn sort_boxes(view: TrunkView, cx: &mut Context<AppView>) -> Div {
    h_flex().flex_none().gap_3().child(sort_box(view, SortSide::Trunk, cx)).child(sort_box(view, SortSide::Deck, cx))
}

/// A sort box (clickable, never highlighted) and, open, the list of sorts
/// under it. Y shows at its end while Y sorts its side (the side the
/// highlight is on); the other keeps the room, so neither moves.
fn sort_box(view: TrunkView, side: SortSide, cx: &mut Context<AppView>) -> Div {
    let state = view.state;
    let open = state.popup == Some(Popup::Sort(side));
    let sort = state.sort_of(side);
    let button = if state.sort_side() == side { glyph(view, PadButton::Y, cx) } else { div().flex_none().size(px(20.0)).into_any_element() };
    let (id, label) = match side {
        SortSide::Trunk => ("sort-box-trunk", "Trunk Sort"),
        SortSide::Deck => ("sort-box-deck", "Deck Sort"),
    };
    let sort_box = cy::select_box(id, "swap_vert", label, sort.label(), button, open)
        .w(px(SORT_W))
        .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
            with_trunk(this, |t| t.toggle_popup(Popup::Sort(side)));
            cx.notify();
        }));
    let list = open.then(|| {
        let items: Vec<_> = SortBy::ALL
            .into_iter()
            .enumerate()
            .map(|(i, by)| {
                let current = by == sort;
                let id: ElementId = ("sort-opt", i).into();
                let target = Target::new(id.clone()).layer(2).scroll(&state.sort_scroll).primary_if(current);
                let face = move |_| {
                    // The tick's room is kept on every row, so the names line up.
                    let tick = div().flex_none().w(px(16.0)).flex().items_center().justify_center().children(current.then(|| cy::ico("check", 16.0)));
                    h_flex()
                        .px_3()
                        .gap_2()
                        .items_center()
                        .text_size(px(13.0))
                        .font_family(theme::DISPLAY)
                        .when(current, |d| d.text_color(theme::cy()).font_weight(FontWeight::EXTRA_BOLD))
                        .child(tick)
                        .child(by.label())
                };
                option(id, target, None, SORT_ITEM_H, false, face, cx, move |this, _, _| {
                    with_trunk(this, |t| {
                        t.set_sort(side, by);
                        t.popup = None;
                    });
                })
            })
            .collect();
        let list_h = SORT_ROWS * (SORT_ITEM_H + 4.0);
        let scroll = &state.sort_scroll;
        let max = crate::scale::design(scroll.max_offset().y);
        let (size, top) = if max > 1.0 { (list_h / (list_h + max), -crate::scale::design(scroll.offset().y) / (list_h + max)) } else { (1.0, 0.0) };
        drop_down(
            cy::popover().w(px(SORT_W)).p(px(8.0)).pr(px(6.0)).child(
                h_flex()
                    .relative()
                    .gap(px(6.0))
                    .child(div().id("sort-list").flex_1().h(px(list_h)).overflow_y_scroll().track_scroll(scroll).child(v_flex().gap_1().children(items)))
                    .child(
                        div().relative().flex_none().w(px(4.0)).h(px(list_h)).bg(theme::cya(0.1)).child(
                            div()
                                .absolute()
                                .left_0()
                                .right_0()
                                .top(relative(top.clamp(0.0, 1.0)))
                                .h(relative(size))
                                .bg(theme::cy())
                                .shadow(cy::halo(theme::cya(0.6), 6.0)),
                        ),
                    ),
            ),
            true,
            0.0,
        )
    });
    div().relative().flex_none().child(sort_box).children(list)
}
