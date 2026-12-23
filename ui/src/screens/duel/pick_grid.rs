//! The pick grid: a card to pick while an effect resolves (a sigil's
//! "Special Summon 1 "Dark Magician" monster from your Deck"), the cards in
//! a grid over the dimmed field. Copies in one place share a cell (x2);
//! cards from more than one place are tagged DECK / HAND / GY / EXTRA, and a
//! long list gets a tab for each place (LB / RB). Two rows show and a third
//! peeks in under a fade; past that the grid scrolls, with a bar at its
//! right and "n / total" in the head.

use duel_core::{Action, Location};
use gpui_kit::*;
use crate::scale::px;
use gpui_kit::base::{h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;

use crate::app::AppView;
use crate::battle::{PickGrid, Then, place_tag, split_head};
use crate::gamepad::PadButton;
use crate::theme;
use crate::widgets::tabs;
use crate::widgets::card_detail;
use crate::widgets::cy;
use crate::widgets::nav::{self, PadNav, Target};
use super::ask::{self, Ask, Strip};

/// Cells in a row.
const COLS: usize = 6;
/// Rows that show before the grid scrolls.
const ROWS: f32 = 2.0;
/// How much of the next row peeks in under the fade.
const PEEK: f32 = 60.0;
/// The gap between cells.
const GAP: f32 = 18.0;

/// A place's tag colours (background, text).
/// A place's icon on its tab (`None`: All).
fn place_icon(l: Option<Location>) -> &'static str {
    match l {
        None => "category",
        Some(Location::Hand) => "back_hand",
        Some(Location::Deck) => "style",
        Some(Location::Extra) => "layers",
        Some(Location::Banished) => "close",
        Some(_) => "delete",
    }
}

fn tag_colors(l: Location) -> (Hsla, Hsla) {
    let dark = theme::ca(0x001418, 1.0);
    match l {
        Location::Hand => (rgb(theme::LIME).into(), dark),
        Location::Extra => (rgb(theme::GOLD).into(), dark),
        Location::Grave => (theme::mg(), theme::fg()),
        Location::Banished => (theme::ca(0xc9b6ff, 1.0), dark),
        _ => (theme::cy(), dark),
    }
}

/// The cell key of the `i`th card shown.
fn cell_key(i: usize) -> ElementId {
    ElementId::from(("pick-cell", i))
}

/// The grid layer (`scroll`: the grid's scroll), a modal as the duel's
/// other picks: the asking card's strip (a sigil's icon), then the cards.
pub(super) fn pick_grid_layer(ask: &Ask, grid: PickGrid, scroll: &ScrollHandle, cx: &mut Context<AppView>) -> Div {
    let (h, glyphs, renderer) = (ask.h, ask.glyphs(), ask.renderer);
    // As the mockup at 800 px high, larger or smaller with the window.
    let card_w = crate::widgets::card_size::flex(h, 128.0 / 800.0, 96.0, 168.0);
    let card_h = card_w * card_detail::CARD_RATIO;
    let shown = grid.shown();
    let n = shown.len();
    let cols = n.clamp(1, COLS);
    let rows = n.div_ceil(COLS);
    let over = rows as f32 > ROWS;
    let tagged = grid.tagged();
    let nav_state = cx.global::<PadNav>();
    let focused = (0..n).find(|&i| nav_state.is_focused(&cell_key(i)));
    let (lb, rb) = (nav::glyph(glyphs, nav_state, PadButton::Lb), nav::glyph(glyphs, nav_state, PadButton::Rb));
    let (ordered, marks, order, needed) = (grid.ordered, grid.ordered || grid.held, grid.order.clone(), grid.needed);

    let cells = shown
        .iter()
        .enumerate()
        .map(|(i, c)| {
            let (r, id, count) = (c.card, c.id, c.count);
            let path = ask.card_at(r, id);
            let count_badge = (count > 1).then(|| {
                div()
                    .absolute()
                    .top(px(6.0))
                    .right(px(-6.0))
                    .px(px(7.0))
                    .py(px(1.0))
                    .bg(theme::ca(theme::BG, 0.92))
                    .border_1()
                    .border_color(theme::cy())
                    .font_family(theme::DISPLAY)
                    .font_weight(FontWeight::EXTRA_BOLD)
                    .text_size(px(13.0))
                    .text_color(theme::fg())
                    .child(format!("×{count}"))
            });
            let place = tagged.then(|| {
                let (bg, fg) = tag_colors(r.loc);
                cy::tag(place_tag(r.loc), bg, fg).absolute().right(px(-6.0)).bottom(px(8.0)).shadow(cy::halo(bg.opacity(0.6), 8.0))
            });
            // An ordered pick: its number, 1 the first clicked.
            let nth = order.iter().position(|&o| o == r).map(|k| k + 1);
            // A lit plate leaning as the UI's tags and counts do, with a
            // dark rim so it reads over any art, and a frame round the
            // card.
            // (One marked for Done: a check.)
            let number = nth.map(|k| {
                div()
                    .absolute()
                    .top(px(-10.0))
                    .left(px(-14.0))
                    .h(px(30.0))
                    .min_w(px(48.0))
                    .px(px(14.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(cy::slant(9.0, cy::Paint { edge: theme::ca(theme::BG, 1.0).into(), body: theme::cy().into() }))
                    .child(
                        div()
                            .relative()
                            .font_family(theme::DISPLAY)
                            .font_weight(FontWeight::BLACK)
                            .text_size(px(19.0))
                            .line_height(px(30.0))
                            .text_color(theme::c(theme::ON_LIT))
                            .child(if ordered { format!("{k}").into_any_element() } else { cy::ico("check", 22.0).into_any_element() }),
                    )
            });
            let frame = nth.map(|_| div().absolute().inset_0().border_2().border_color(theme::cy()));
            let el = div()
                .id(("pick-cell", i))
                .relative()
                .flex_none()
                .cursor_pointer()
                .children(path.map(|p| card_detail::card_image(p, card_w)))
                .when(marks && nth.is_none() && order.len() == needed, |d| d.opacity(0.55))
                .children(frame)
                .children(count_badge)
                .children(place)
                .children(number);
            let target = Target::new(("pick-cell", i)).layer(2).primary_if(i == 0).scroll(scroll).on_focus(move |this, _, _| {
                if let Some(b) = this.battle_mut() {
                    b.detail = Some(id);
                    b.detail_at = Some(r);
                }
            });
            let on: nav::Action = Box::new(move |this, _, cx| {
                // Marked: on to Done (a controller's highlight).
                if marks && !ordered && nth.is_none() && cx.global::<PadNav>().gamepad() {
                    this.pending_focus = Some("pick-done".into());
                }
                if let Some(b) = this.battle_mut() {
                    if marks {
                        b.toggle_pick_order(r);
                    } else {
                        b.run(Then::Apply(Action::Pick { card: r }));
                    }
                }
            });
            nav::tile(target, el, cx, Some(on))
        })
        .collect::<Vec<_>>();

    // The head: the asking card's strip (a sigil's icon), where from, and
    // which card of how many is highlighted.
    let count = (over || grid.tabs()).then(|| {
        h_flex()
            .flex_none()
            .items_end()
            .gap_1()
            .font_family(theme::DISPLAY)
            .text_color(theme::muted())
            .child(div().text_size(px(22.0)).font_weight(FontWeight::BLACK).text_color(theme::fg()).child(format!("{}", focused.map_or(1, |i| i + 1))))
            .child(div().text_size(px(13.0)).pb(px(3.0)).child(format!("/ {n}")))
    });
    let from = div()
        .font_family(theme::DISPLAY)
        .text_size(px(12.0))
        .text_color(theme::muted())
        .child(
            if ordered {
                format!("{} · click in order, again to take back · {} / {needed}", grid.from, order.len())
            } else {
                match grid.tab {
                    Some(l) => PickGrid::place_from(shown.first().map_or(crate::scene::HUMAN, |c| c.card.player), &[l]),
                    None => grid.from.clone(),
                }
            }
            .to_uppercase(),
        );
    let name = ask.b.card_name(grid.source);
    let strip = ask::strip(Strip::new(ask, Some(grid.source), "Choose", split_head(&name, &grid.title)), 62.0, 18.0);
    let head = ask::modal_head(
        v_flex()
            .gap(px(6.0))
            .child(h_flex().gap_4().items_center().child(div().flex_1().min_w_0().child(strip)).children(count))
            .child(from),
    );

    // The tabs: All, then each place, with how many cells each holds.
    let tabs = grid.tabs().then(|| {
        let title = grid.title.clone();
        let row: Vec<_> = grid
            .tab_list()
            .into_iter()
            .map(|(t, k)| {
                let title = title.clone();
                let id = SharedString::from(format!("pick-tab-{}", t.map_or("all", place_tag)));
                tabs::tab(id, Some(place_icon(t)), t.map_or("All", place_tag), Some(k), t == grid.tab).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    if let Some(b) = this.battle_mut() {
                        b.set_pick_tab(&title, t);
                    }
                    this.pick_scroll.set_offset(point(px(0.0), px(0.0)));
                    cx.notify();
                }))
            })
            .collect();
        tabs::tab_row(lb, row, rb)
    });

    // The grid: two rows, the third peeking in under a fade, then it
    // scrolls (the controller brings the highlighted card into view).
    let grid_w = cols as f32 * card_w + (cols - 1) as f32 * GAP;
    let view_h = ROWS * card_h + GAP + PEEK + 16.0;
    let offset = -crate::scale::design(scroll.offset().y);
    let max = crate::scale::design(scroll.max_offset().y);
    let fade = |top: bool| {
        let (_, body) = theme::fill();
        let (from, to) = if top { (body, body.opacity(0.0)) } else { (body.opacity(0.0), body) };
        let d = div().absolute().left_0().right_0().h(px(PEEK + 10.0)).bg(linear_gradient(
            180.0,
            linear_color_stop(from, 0.0),
            linear_color_stop(to, 1.0),
        ));
        if top { d.top_0() } else { d.bottom_0() }
    };
    let body = div()
        .id("pick-grid")
        .w(px(grid_w + 12.0))
        .when(over, |d| d.h(px(view_h)))
        .overflow_y_scroll()
        .track_scroll(scroll)
        .child(
            div()
                .flex()
                .flex_wrap()
                .gap(px(GAP))
                .pt(px(12.0))
                .pb(px(6.0))
                .px(px(6.0))
                .w(px(grid_w + 12.0))
                .children(cells),
        );
    let window = div()
        .relative()
        .child(body)
        .when(over && offset > 1.0, |d| d.child(fade(true)))
        .when(over && offset < max - 1.0, |d| d.child(fade(false)))
        .children(over.then(|| card_detail::scrollbar(scroll)).flatten());

    let done = if marks {
        // Every card numbered (or the one marked) first; then Done sends
        // them.
        let ready = order.len() == needed;
        Some(
            ask::button(ask, "pick-done", "Done", ready, None, Some(150.0), |t| t.layer(2), cx, |this, _, _| {
                if let Some(b) = this.battle_mut() {
                    b.finish_pick_order();
                }
            })
            .when(!ready, |d| d.opacity(0.4)),
        )
    } else {
        grid.can_pass.then(|| {
            ask::button(ask, "pick-done", "Done", false, None, Some(150.0), |t| t.layer(2), cx, |this, _, _| {
                if let Some(b) = this.battle_mut() {
                    b.run(Then::Apply(Action::Pass));
                }
            })
        })
    };

    ask::modal(
        (grid_w + 12.0 + 48.0).max(560.0),
        v_flex()
            .gap(px(14.0))
            .child(head)
            .children(tabs)
            .child(h_flex().justify_center().child(window))
            .children(ask::footer(done.into_iter().collect(), true)),
    )
}
