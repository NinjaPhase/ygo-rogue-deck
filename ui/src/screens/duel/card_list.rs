//! Cards picked from (or shown in) a list: a Graveyard, the banished
//! cards, the Extra Deck. Viewing: a tab per pile (LB / RB change pile),
//! newest first, Close. Picking: the asking card over the cards, a section
//! per player when both have some, the ones that can't be picked dimmed,
//! the picks checked, Done / Cancel under them.

use gpui_kit::*;
use crate::scale::px;
use gpui_kit::base::{h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;

use duel_core::{CardRef, Location};

use crate::app::AppView;
use crate::battle::ListCard;
use crate::gamepad::PadButton;
use crate::scene::HUMAN;
use crate::theme;
use crate::widgets::card_detail;
use crate::widgets::cy;
use crate::widgets::nav::{self, PadNav, Target};
use super::ask::{self, Ask, Strip, TileState};

/// Tiles to a row, and the list's width.
const COLS: f32 = 8.0;
const GAP: f32 = 10.0;
const LIST_W: f32 = COLS * ask::TILE_W + (COLS - 1.0) * GAP + 16.0;

/// The list `title` of `cards` in a modal over the scene.
pub(super) fn card_list_layer(ask: &Ask, title: String, cards: Vec<ListCard>, scroll: &ScrollHandle, cx: &mut Context<AppView>) -> Div {
    let b = ask.b;
    let selecting = b.selection.is_some();
    let forced = b.selection.as_ref().is_some_and(|s| s.forced);
    let first = cards.iter().position(|c| c.2).unwrap_or(0);
    let both = cards.iter().any(|c| c.0.player == HUMAN) && cards.iter().any(|c| c.0.player != HUMAN);
    let tile = |i: usize, (r, id, can, picked): ListCard, newest: bool, cx: &mut Context<AppView>| {
        let state = if picked {
            TileState::Picked
        } else if can || !selecting {
            TileState::Can
        } else {
            TileState::Off
        };
        let badge = newest.then(|| ask::top_tag("Newest"));
        let body = ask::tile_body(("pick-card", i), ask.card_path(Some(id)), state, badge);
        let target = Target::new(("pick-card", i)).layer(2).primary_if(i == first).scroll(scroll).on_focus(move |this, _, _| {
            if let Some(b) = this.battle_mut() {
                b.detail = Some(id);
                b.detail_at = Some(r);
            }
        });
        let on: nav::Action = Box::new(move |this, _, _| {
            if let Some(b) = this.battle_mut() {
                if can {
                    b.click(Some(r));
                }
                b.detail = Some(id);
                b.detail_at = Some(r);
            }
        });
        nav::tile(target, body, cx, Some(on))
    };
    // The cards, a section per player when picking from both.
    let mut body: Vec<AnyElement> = Vec::new();
    if selecting && both {
        for mine in [true, false] {
            let section: Vec<(usize, ListCard)> = cards.iter().copied().enumerate().filter(|(_, c)| (c.0.player == HUMAN) == mine).collect();
            if section.is_empty() {
                continue;
            }
            let n = section.iter().filter(|(_, c)| c.2).count();
            let whose = if mine { "Your".to_string() } else { format!("{}'s", b.opponent_name) };
            let place = place_name(section[0].1.0);
            let tiles: Vec<_> = section.into_iter().map(|(i, c)| tile(i, c, false, cx)).collect();
            body.push(
                v_flex()
                    .gap(px(10.0))
                    .child(
                        h_flex()
                            .items_baseline()
                            .gap_2()
                            .pb(px(6.0))
                            .border_b_1()
                            .border_color(theme::cya(0.15))
                            .child(cy::label(format!("{whose} {place}")))
                            .child(div().flex_1())
                            .child(div().font_family(theme::MONO).text_size(px(12.0)).text_color(theme::muted()).child(format!("{n} can be chosen"))),
                    )
                    .child(h_flex().flex_wrap().gap(px(GAP)).children(tiles))
                    .into_any_element(),
            );
        }
    } else {
        let viewing = !selecting;
        let tiles: Vec<_> = cards.into_iter().enumerate().map(|(i, c)| tile(i, c, viewing && i == 0, cx)).collect();
        body.push(h_flex().flex_wrap().gap_x(px(GAP)).gap_y(px(12.0)).pt(px(10.0)).children(tiles).into_any_element());
    }
    let h = ask.h;
    let list = div()
        .relative()
        .child(
            v_flex()
                .id("pick-list")
                .gap(px(16.0))
                .max_h(px((h * 0.55).max(220.0)))
                .overflow_y_scroll()
                .track_scroll(scroll)
                .pr(px(16.0))
                .children(body),
        )
        .children(card_detail::scrollbar(scroll));

    // Up top: the asking card (picking) or the pile's tabs (viewing).
    let top = if selecting {
        let head = b.selection_head();
        let strip = match head {
            Some(h) => Strip::new(ask, h.source, h.what, h.head).count(h.count),
            None => Strip::new(ask, None, "", crate::battle::split_head("", &title)),
        };
        ask::modal_head(ask::strip(strip, 62.0, 18.0))
    } else {
        tabs(ask, cx)
    };

    let mut buttons = Vec::new();
    if b.can_finish() {
        buttons.push(ask::button(ask, "list-done", "Done", true, None, Some(150.0), |t| t.layer(2), cx, |this, _, _| {
            if let Some(b) = this.battle_mut() {
                b.finish();
            }
        }));
    }
    if !forced {
        let label = if selecting { "Cancel" } else { "Close" };
        buttons.push(ask::button(ask, "list-close", label, false, Some(PadButton::B), Some(180.0), |t| t.layer(2).priority(2), cx, |this, _, _| {
            if let Some(b) = this.battle_mut() {
                b.cancel();
            }
        }));
    }
    ask::modal(LIST_W + 48.0, v_flex().gap(px(14.0)).child(top).child(list).children(ask::footer(buttons, false)))
}

/// "GY", "banished", "Extra Deck".
fn place_name(r: CardRef) -> &'static str {
    match r.loc {
        Location::Extra => "Extra Deck",
        Location::Banished => "banished cards",
        Location::Deck => "Deck",
        _ => "Graveyard",
    }
}

/// The viewer's tabs: a pile each with its count, the open one lit, LB /
/// RB at the ends. A click opens a pile.
fn tabs(ask: &Ask, cx: &mut Context<AppView>) -> Div {
    let b = ask.b;
    let open = b.viewer;
    let pad = cx.global::<PadNav>();
    let (lb, rb) = (nav::glyph(ask.glyphs(), pad, PadButton::Lb), nav::glyph(ask.glyphs(), pad, PadButton::Rb));
    let piles = b.viewer_piles();
    let tab = |r: CardRef, cx: &mut Context<AppView>| {
        let on = open == Some(r);
        let icon = match r.loc {
            Location::Extra => "layers",
            Location::Banished => "close",
            _ => "delete",
        };
        let n = b.pile(r).len();
        let (fg, bg, edge) = if on {
            (theme::c(theme::ON_LIT), theme::cy(), white())
        } else {
            (theme::muted(), theme::ca(0x041c28, 0.6), theme::cya(0.18))
        };
        h_flex()
            .id(("pile-tab", r.player * 10 + r.loc as usize))
            .flex_none()
            .h(px(38.0))
            .px(px(14.0))
            .gap(px(8.0))
            .items_center()
            .bg(bg)
            .border_1()
            .border_color(edge)
            .text_color(fg)
            .cursor_pointer()
            .when(on, |d| d.shadow(cy::halo(theme::cya(0.5), 14.0)))
            .child(cy::ico(icon, 18.0))
            .child(cy::bold(12.0).child(cy::spaced(&b.pile_label(r).to_uppercase(), 12.0, 0.1)))
            .child(div().px(px(6.0)).bg(if on { theme::c(theme::ON_LIT).opacity(0.15) } else { theme::cya(0.12) }).font_family(theme::MONO).text_size(px(13.0)).child(n.to_string()))
            .on_click(cx.listener(move |this, _, _, cx| {
                if let Some(b) = this.battle_mut() {
                    b.viewer = Some(r);
                    b.version += 1;
                }
                cx.notify();
            }))
    };
    let tabs: Vec<_> = piles.into_iter().map(|r| tab(r, cx)).collect();
    h_flex().gap(px(6.0)).items_center().child(lb).children(tabs).child(rb)
}
