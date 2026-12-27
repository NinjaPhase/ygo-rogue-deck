//! Cards picked from (or shown in) a list: a Graveyard, the banished
//! cards, the Extra Deck, in a card container. Viewing: the pile's title,
//! newest first, Close. Picking: the asking card over the cards (from both
//! players' piles: a title per side, one side showing, LB / RB the other),
//! the ones that can't be picked dimmed, the picks checked, Done / Cancel
//! under them.

use gpui_kit::*;
use crate::scale::px;
use gpui_kit::base::{h_flex, v_flex};

use duel_core::{CardRef, Location, PlayerId};

use crate::app::AppView;
use crate::battle::ListCard;
use crate::battle::SelKind;
use crate::theme;
use crate::gamepad::PadButton;
use crate::widgets::card_size;
use crate::widgets::card_container::{self, card_container};
use crate::widgets::tabs;
use crate::widgets::nav::{self, PadNav, Target};
use super::ask::{self, Ask, Strip, TileState};

/// The cards' size (the Trunk's), when looking through a pile and when
/// picking from one.
const TILE: f32 = card_size::MD;
/// Tiles to a row, and the list's width.
const COLS: f32 = 10.0;
const GAP: f32 = 10.0;
/// Rows of cards the list shows (more scroll).
const ROWS: usize = 2;
const ROW_GAP: f32 = 12.0;
/// (The card container's padding, border and scrollbar room on top, and a
/// few px of slack for rounding.)
const LIST_W: f32 = COLS * TILE + (COLS - 1.0) * GAP + card_container::OUTER_W + 4.0;

/// The list `title` of `cards` in a modal over the scene.
pub(super) fn card_list_layer(ask: &Ask, title: String, cards: Vec<ListCard>, scroll: &ScrollHandle, cx: &mut Context<AppView>) -> Div {
    let b = ask.b;
    let selecting = b.selection.is_some();
    let forced = b.selection.as_ref().is_some_and(|s| s.forced);
    // Choosing a card to activate: copies of a card in the same pile (three
    // XY-Dragon Cannons in the Extra Deck) fold into one, with a count.
    let fold = b.selection.as_ref().is_some_and(|s| s.kind == SelKind::Activation);
    let mut counts: Vec<usize> = vec![1; cards.len()];
    let cards: Vec<ListCard> = if fold {
        let mut kept: Vec<ListCard> = Vec::new();
        counts.clear();
        for c in cards {
            match kept.iter().position(|k| k.1 == c.1 && k.0.player == c.0.player && k.0.loc == c.0.loc && k.2 == c.2) {
                Some(i) => counts[i] += 1,
                None => {
                    kept.push(c);
                    counts.push(1);
                }
            }
        }
        kept
    } else {
        cards
    };
    let places = b.selection.as_ref().is_some_and(|s| matches!(s.kind, SelKind::Tributes(_)));
    let first = cards.iter().position(|c| c.2).unwrap_or(0);
    let tile = |i: usize, (r, id, can, picked): ListCard, cx: &mut Context<AppView>| {
        let state = if picked {
            TileState::Picked
        } else if can || !selecting {
            TileState::Can
        } else {
            TileState::Off
        };
        // The opponent's Set monster (a Tribute by Soul Exchange, beside the
        // GY's by Family Plot): its back, and nothing about it.
        let hidden = r.player == crate::battle::AI_SEAT && b.duel.field_card(r).is_some_and(|f| !f.position.is_face_up());
        let known = (!hidden).then_some(id);
        let count = counts.get(i).copied().unwrap_or(1);
        // Tributes from the field and the GY: which is which.
        let place = places.then_some(if r.loc == Location::Grave { "GY" } else { "FIELD" });
        let says = if count > 1 { Some(format!("×{count}")) } else { place.map(String::from) };
        let badge = says.map(|says| {
            let tag = div()
                .absolute()
                .px(px(6.0))
                .bg(theme::ca(theme::BG, 0.92))
                .border_1()
                .border_color(theme::cy())
                .font_family(theme::DISPLAY)
                .font_weight(FontWeight::EXTRA_BOLD)
                .text_size(px(12.0))
                .text_color(theme::fg())
                .child(says);
            // A place is clear of the pick's check.
            if count > 1 { tag.top(px(4.0)).right(px(4.0)) } else { tag.bottom(px(4.0)).left(px(4.0)) }
        });
        let body = match b.sigil_badge(id) {
            Some(s) => ask::sigil_tile(("pick-card", i), TILE, s, badge),
            None if hidden => ask::tile_body(("pick-card", i), TILE, ask.card_path(None), state, badge),
            None => ask::tile_body(("pick-card", i), TILE, ask.card_at(r, id), state, badge),
        };
        // Pointing at a card shows it in the info panel, as the highlight does.
        let target = Target::new(("pick-card", i)).layer(2).primary_if(i == first).scroll(scroll).focus_on_hover().on_focus(move |this, _, _| {
            if let Some(b) = this.battle_mut() {
                b.detail = known;
                b.detail_at = Some(r);
            }
        });
        let on: nav::Action = Box::new(move |this, _, _| {
            if let Some(b) = this.battle_mut() {
                if can {
                    b.click(Some(r));
                }
                b.detail = known;
                b.detail_at = Some(r);
            }
        });
        nav::tile(target, body, cx, Some(on))
    };
    // Picking from both players' piles (Monster Reborn): one side's cards
    // at a time, the side titles as tabs over them.
    let side = b.shown_side();
    let tiles: Vec<_> = cards.into_iter().enumerate().filter(|(_, c)| side.is_none_or(|p| c.0.player == p)).map(|(i, c)| tile(i, c, cx)).collect();
    // Rows of COLS laid out by hand (not wrapped), so a row is never a card
    // short however the widths round.
    let mut rows: Vec<AnyElement> = Vec::new();
    let mut tiles = tiles.into_iter().peekable();
    while tiles.peek().is_some() {
        rows.push(h_flex().flex_none().gap(px(GAP)).children(tiles.by_ref().take(COLS as usize)).into_any_element());
    }
    let body: Vec<AnyElement> = vec![v_flex().gap(px(ROW_GAP)).children(rows).into_any_element()];
    let list = card_container("pick-list", scroll, card_container::rows_h(ROWS, TILE, ROW_GAP), v_flex().children(body));

    // Up top: the asking card (picking), or the pile's title (looking
    // through it: "Your Extra Deck").
    let top = if selecting {
        let head = b.selection_head();
        let strip = match head {
            Some(h) => Strip::new(ask, h.source, h.what, h.head).count(h.count),
            None => Strip::new(ask, None, "", crate::battle::split_head("", &title)),
        };
        ask::modal_head(ask::strip(strip, 62.0, 18.0))
    } else {
        ask::modal_head(ask::strip(Strip::new(ask, None, "", crate::battle::split_head("", &title)), 62.0, 18.0))
    };
    let sides = side.map(|now| side_tabs(ask, now, cx));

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
    ask::modal(LIST_W + 48.0, v_flex().gap(px(14.0)).child(top).children(sides).child(list).children(ask::footer(buttons, false)))
}

/// Picking from both players' piles: a tab for each side ("Your
/// Graveyard", "Kaiba's Graveyard"), the one showing lit. A click (or LB /
/// RB) shows the other side.
fn side_tabs(ask: &Ask, now: PlayerId, cx: &mut Context<AppView>) -> Div {
    let b = ask.b;
    let pad = cx.global::<PadNav>();
    let (lb, rb) = (nav::glyph(ask.glyphs(), pad, PadButton::Lb), nav::glyph(ask.glyphs(), pad, PadButton::Rb));
    let opts: Vec<CardRef> = b.selection.as_ref().map(|s| b.selection_options(s)).unwrap_or_default();
    let tab = |p: PlayerId, cx: &mut Context<AppView>| {
        let loc = opts.iter().find(|r| r.player == p && crate::battle::off_field(**r)).map_or(Location::Grave, |r| r.loc);
        let icon = match loc {
            Location::Extra => "layers",
            Location::Banished => "close",
            Location::Deck => "style",
            _ => "delete",
        };
        tabs::tab(("side-tab", p), Some(icon), &b.pile_title(p, loc), None, p == now).on_click(cx.listener(move |this, _, _, cx| {
            if let Some(b) = this.battle_mut()
                && b.shown_side() != Some(p)
            {
                b.list_side = Some(p);
                b.version += 1;
                this.list_scroll.set_offset(point(px(0.0), px(0.0)));
            }
            cx.notify();
        }))
    };
    let row: Vec<_> = b.list_sides().into_iter().map(|p| tab(p, cx)).collect();
    tabs::tab_row(lb, row, rb)
}
