//! Response windows drawn as a modal over the field: the asking card's
//! strip over the choices, which are drawn as what they are: cards to
//! pick (as cards), Types and Attributes (icons), numbers (tiles), long
//! effect options (rows), card names (rows with the card's art), a coin
//! (Heads / Tails). Options with only a label (Done) are buttons under
//! them.

use gpui_kit::*;
use crate::scale::px;
use gpui_kit::base::{h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;

use duel_core::CardId;
use duel_core::card::CardKind;

use crate::app::AppView;
use crate::battle::{Face, Look, Then, WindowPrompt};
use crate::theme;
use crate::widgets::card_detail;
use crate::widgets::card_icons;
use crate::widgets::cy;
use crate::widgets::nav::{self, Target};
use super::ask::{self, Ask, Strip, TileState};
use super::prompt::option_buttons;

/// The modal's width for each look, and its padding.
fn modal_w(look: Look, n: usize) -> f32 {
    match look {
        Look::Cards | Look::Icons if n > 6 => 820.0,
        Look::Icons => 700.0,
        Look::Cards => 640.0f32.max((n as f32) * (ask::TILE_W + 10.0) + 48.0).min(820.0),
        _ => 640.0,
    }
}
const PAD_X: f32 = 24.0;
const GAP: f32 = 8.0;

/// What running option `i` does, as a click / A handler.
fn runs(then: Then) -> nav::Action {
    Box::new(move |this: &mut AppView, _: &mut Window, _: &mut Context<AppView>| {
        if let Some(b) = this.battle_mut() {
            b.run(then.clone());
        }
    })
}

/// Highlighting a card shows it in the card panel.
fn describe(id: Option<CardId>) -> impl Fn(&mut AppView, &mut Window, &mut Context<AppView>) + 'static {
    move |this, _, _| {
        if let (Some(b), Some(id)) = (this.battle_mut(), id) {
            b.detail = Some(id);
            b.detail_at = None;
        }
    }
}

pub(super) fn choice_modal(ask: &Ask, wp: WindowPrompt, scroll: &ScrollHandle, cx: &mut Context<AppView>) -> Div {
    let b = ask.b;
    let shown = wp.faces.iter().filter(|f| **f != Face::Text).count();
    let w = modal_w(wp.look, shown);
    let inner = w - 2.0 * PAD_X;
    let name = wp.source.map(|id| b.card_name(id)).unwrap_or_default();
    let strip = Strip::new(ask, wp.source, wp.what, wp.head(&name));
    let body = match wp.look {
        Look::Cards => cards(ask, &wp, scroll, cx),
        Look::Icons => icons(&wp, inner, cx),
        Look::Numbers => numbers(&wp, inner, cx),
        Look::Rows => rows(&wp, inner, cx),
        Look::CardRows => card_rows(ask, &wp, inner, scroll, cx),
        Look::Coin => coin(&wp, cx),
        Look::Buttons | Look::Banner => div(),
    };
    // A text option (Done) is a button under them, unless they are all text.
    let buttons = if shown == 0 { Vec::new() } else { option_buttons(ask, &wp, |f| *f == Face::Text, false, cx) };
    ask::modal(w,
        v_flex()
            .gap(px(14.0))
            .child(ask::modal_head(ask::strip(strip, 62.0, 18.0)))
            .child(body)
            .children(ask::footer(buttons, false)),
    )
}

/// Cards to pick: tiles in a grid that scrolls past three rows, where
/// each is (the Deck, the Graveyard, a zone) under it.
fn cards(ask: &Ask, wp: &WindowPrompt, scroll: &ScrollHandle, cx: &mut Context<AppView>) -> Div {
    // "Name (Deck)" -> "Deck": shown on the tiles only when the cards come
    // from more than one place.
    let place = |label: &str| label.rfind(" (").map(|k| label[k + 2..].trim_end_matches(')').to_string());
    let places: Vec<_> = wp.options.iter().zip(&wp.faces).filter(|(_, f)| matches!(f, Face::Card(_))).map(|((l, _), _)| place(l)).collect();
    let mixed = places.windows(2).any(|w| w[0] != w[1]);
    let tiles: Vec<Stateful<Div>> = wp
        .options
        .iter()
        .zip(&wp.faces)
        .enumerate()
        .filter_map(|(i, ((label, then), face))| {
            let Face::Card(id) = face else { return None };
            let id = *id;
            let badge = place(label).filter(|_| mixed).map(|p| {
                h_flex().absolute().bottom(px(-9.0)).left_0().right_0().justify_center().overflow_hidden().child(cy::tag(
                    &p,
                    theme::ca(0x020a10, 0.92),
                    theme::cy(),
                ))
            });
            let body = ask::tile_body(("ask-card", i), ask::TILE_W, ask.card_path(id), TileState::Can, badge);
            let target = Target::new(("ask-card", i)).layer(1).primary_if(i == wp.focus).scroll(scroll).on_focus(describe(id));
            Some(nav::tile(target, body, cx, Some(runs(then.clone()))))
        })
        .collect();
    let rows = tiles.len().div_ceil(7).min(3) as f32;
    div().relative().child(
        div()
            .id("ask-cards")
            .flex()
            .flex_wrap()
            .gap_x(px(10.0))
            .gap_y(px(18.0))
            .pt(px(4.0))
            .pb(px(12.0))
            .px(px(4.0))
            .max_h(px(rows * (ask::TILE_W * card_detail::CARD_RATIO + 18.0) + 16.0))
            .overflow_y_scroll()
            .track_scroll(scroll)
            .children(tiles),
    )
    .children(card_detail::scrollbar(scroll))
}

/// A Type or an Attribute: icons with their names, six to a row (the six
/// Attributes big).
fn icons(wp: &WindowPrompt, inner: f32, cx: &mut Context<AppView>) -> Div {
    let n = wp.options.len();
    let big = n <= 6;
    let cols = 6.0;
    let tile_w = ((inner - (cols - 1.0) * GAP) / cols).floor();
    let (tile_h, icon) = if big { (124.0, 64.0) } else { (74.0, 34.0) };
    let items = wp.options.iter().zip(&wp.faces).enumerate().filter_map(|(i, ((label, then), face))| {
        let Face::Icon(rel) = face else { return None };
        let then = then.clone();
        let content = v_flex()
            .size_full()
            .items_center()
            .justify_center()
            .gap(px(if big { 10.0 } else { 4.0 }))
            .children(card_icons::icon(rel, icon))
            .child(cy::bold(if big { 14.0 } else { 10.0 }).text_center().child(label.to_uppercase()));
        Some(nav::item(Target::new(("ask-icon", i)).layer(1).primary_if(i == wp.focus), tile_w, tile_h, content, false, cx, move |this, _, _| {
            if let Some(b) = this.battle_mut() {
                b.run(then.clone());
            }
        }))
    });
    h_flex().flex_wrap().gap(px(GAP)).children(items)
}

/// Numbers (a Level, an amount of LP): tiles, six to a row.
fn numbers(wp: &WindowPrompt, inner: f32, cx: &mut Context<AppView>) -> Div {
    let cols = 6.0;
    let tile_w = ((inner - (cols - 1.0) * GAP) / cols).floor();
    let items = wp.options.iter().zip(&wp.faces).enumerate().filter_map(|(i, ((label, then), face))| {
        let Face::Number(v) = face else { return None };
        let then = then.clone();
        let lp = label.ends_with("LP");
        let figure = if lp { card_detail::thousands(*v as i32) } else { v.to_string() };
        let size = if figure.len() > 4 { 18.0 } else { 26.0 };
        let content = v_flex()
            .size_full()
            .items_center()
            .justify_center()
            .gap(px(2.0))
            .child(cy::num(figure, size))
            .when(lp, |d| d.child(cy::bold(11.0).child("LP")));
        Some(nav::item(Target::new(("ask-num", i)).layer(1).primary_if(i == wp.focus), tile_w, 70.0, content, false, cx, move |this, _, _| {
            if let Some(b) = this.battle_mut() {
                b.run(then.clone());
            }
        }))
    });
    h_flex().flex_wrap().gap(px(GAP)).children(items)
}

/// Long effect options: full-width rows, numbered, the text left-aligned
/// and wrapping.
fn rows(wp: &WindowPrompt, inner: f32, cx: &mut Context<AppView>) -> Div {
    let items = wp.options.iter().enumerate().map(|(i, (label, then))| {
        let then = then.clone();
        let lines = (label.len() as f32 * 8.6 / (inner - 80.0)).ceil().max(1.0);
        let h = 30.0 + 20.0 * lines;
        let content = h_flex()
            .size_full()
            .pl(px(10.0))
            .pr(px(14.0))
            .gap(px(12.0))
            .items_center()
            .child(
                div()
                    .flex_none()
                    .size(px(30.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .border_1()
                    .border_color(theme::cya(0.4))
                    .bg(theme::cya(0.1))
                    .child(cy::num((i + 1).to_string(), 15.0)),
            )
            .child(div().flex_1().font_family(theme::MONO).text_size(px(16.0)).line_height(px(20.0)).child(label.clone()));
        nav::item(Target::new(("ask-row", i)).layer(1).primary_if(i == wp.focus), inner, h, content, false, cx, move |this, _, _| {
            if let Some(b) = this.battle_mut() {
                b.run(then.clone());
            }
        })
    });
    v_flex().gap(px(8.0)).children(items)
}

/// Card names: the ones seen this duel first, then every other, each a
/// row with the card's art, its name and its kind; the list scrolls.
fn card_rows(ask: &Ask, wp: &WindowPrompt, inner: f32, scroll: &ScrollHandle, cx: &mut Context<AppView>) -> Div {
    let b = ask.b;
    let heading = |icon: &str, text: &str| {
        h_flex()
            .gap(px(6.0))
            .pt(px(6.0))
            .pb(px(2.0))
            .items_center()
            .text_color(theme::cy())
            .child(cy::ico(icon, 16.0))
            .child(cy::bold(11.0).child(cy::spaced(&text.to_uppercase(), 11.0, 0.18)))
    };
    let mut list: Vec<AnyElement> = Vec::new();
    for (i, ((label, then), face)) in wp.options.iter().zip(&wp.faces).enumerate() {
        if i == 0 && wp.seen > 0 {
            list.push(heading("visibility", "Seen this duel").into_any_element());
        }
        if i == wp.seen {
            list.push(heading("menu_book", if wp.seen > 0 { "Every other card" } else { "Every card" }).into_any_element());
        }
        let Face::Card(id) = face else { continue };
        let id = *id;
        let then = then.clone();
        let kind = id.and_then(|id| b.duel.card(id)).map(|c| match c.kind {
            CardKind::Monster => "Monster",
            CardKind::Spell => "Spell",
            CardKind::Trap => "Trap",
            CardKind::Sigil => b.called().title,
        });
        let content = h_flex()
            .size_full()
            .pl(px(6.0))
            .pr(px(12.0))
            .gap(px(12.0))
            .items_center()
            .child(ask::thumb(ask, id, 30.0))
            .child(div().flex_1().min_w_0().truncate().child(cy::bold(13.0).child(label.to_uppercase())))
            .children(kind.map(|k| div().font_family(theme::MONO).text_size(px(12.0)).opacity(0.75).child(k)));
        let target = Target::new(("ask-name", i)).layer(1).primary_if(i == wp.focus).scroll(scroll).on_focus(describe(id));
        list.push(
            nav::item(target, inner - 16.0, 42.0, content, false, cx, move |this, _, _| {
                if let Some(b) = this.battle_mut() {
                    b.run(then.clone());
                }
            })
            .into_any_element(),
        );
    }
    div()
        .relative()
        .child(v_flex().id("ask-names").gap(px(4.0)).max_h(px(380.0)).overflow_y_scroll().track_scroll(scroll).pr(px(16.0)).pl(px(2.0)).children(list))
        .children(card_detail::scrollbar(scroll))
}

/// Heads / Tails, as two coins.
fn coin(wp: &WindowPrompt, cx: &mut Context<AppView>) -> Div {
    let coins = wp.options.iter().enumerate().map(|(i, (label, then))| {
        let then = then.clone();
        let icon = if i == 0 { "crown" } else { "star" };
        let content = v_flex()
            .size_full()
            .items_center()
            .justify_center()
            .gap(px(12.0))
            .child(
                div()
                    .size(px(110.0))
                    .rounded_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .bg(theme::c(theme::GOLD))
                    .border_4()
                    .border_color(hsla(0.11, 0.8, 0.32, 1.0))
                    .text_color(hsla(0.11, 0.9, 0.18, 0.8))
                    .child(cy::ico(icon, 52.0)),
            )
            .child(cy::bold(18.0).child(label.to_uppercase()));
        nav::item(Target::new(("ask-coin", i)).layer(1).primary_if(i == wp.focus), 180.0, 190.0, content, false, cx, move |this, _, _| {
            if let Some(b) = this.battle_mut() {
                b.run(then.clone());
            }
        })
    });
    h_flex().justify_center().gap(px(40.0)).py(px(6.0)).children(coins)
}
