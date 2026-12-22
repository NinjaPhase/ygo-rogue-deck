//! Search every card by name: in a seed, to add one to a player's hand
//! (a Deck's "Add a Card…"); in any duel, to declare a card name
//! (Prohibition). Typed letters go into the search; a click adds or
//! declares the card.

use duel_core::{CardDb, CardId};
use gpui_kit::*;
use crate::scale::px;
use gpui_kit::base::{h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;

use crate::app::{AppView, Screen};
use crate::battle::SeedSearch;
use crate::paths::{Paths, card_path};
use crate::scene::HUMAN;
use crate::theme;
use crate::widgets::card_tile::card_tile;
use crate::widgets::cy;
use crate::widgets::nav::{self, Action, Target};

/// The most cards a search shows.
const MAX: usize = 60;
const CARD_W: f32 = 76.0;
const COLS: usize = 8;
const GAP: f32 = 8.0;

/// The set list's width.
const SETS_W: f32 = 260.0;

/// Whether the adder offers `id`: a card that plays as printed (not a
/// Token, nor a card whose effect isn't scripted yet, nor a locked GX card).
fn offered(db: &CardDb, id: CardId) -> bool {
    db.get(id).is_some_and(|c| !c.is_token() && !c.unimplemented) && !db.is_gx(id)
}

/// The cards of set `code`, in set order, each once (only those offered).
fn set_cards(db: &CardDb, code: &str) -> Vec<CardId> {
    let mut out: Vec<CardId> = Vec::new();
    for &(id, _) in db.sets().iter().find(|s| s.code == code).map(|s| s.cards.as_slice()).unwrap_or_default() {
        if !out.contains(&id) && offered(db, id) {
            out.push(id);
        }
    }
    out
}

/// The cards whose names hold `query` (every card offered, but sigils), by
/// name; none until something is typed.
fn found(db: &CardDb, query: &str) -> Vec<CardId> {
    let q = query.trim().to_lowercase();
    if q.is_empty() {
        return Vec::new();
    }
    let mut out: Vec<(&str, CardId)> = db
        .ids()
        .into_iter()
        .filter(|&id| id < duel_core::SIGIL_ID_BASE)
        .filter(|&id| offered(db, id))
        .filter_map(|id| db.get(id).filter(|c| c.name.to_lowercase().contains(&q)).map(|c| (c.name.as_str(), id)))
        .collect();
    out.sort_unstable();
    out.dedup_by_key(|(n, _)| *n);
    out.into_iter().take(MAX).map(|(_, id)| id).collect()
}

/// The search over the duel, if it is open.
pub(super) fn seed_search_modal(s: &SeedSearch, db: &CardDb, paths: &Paths, cx: &mut Context<AppView>) -> Stateful<Div> {
    // Typed letters search every card; else the set picked on the left.
    let typed = !s.query.is_empty();
    let cards = match (&s.set, typed) {
        (Some(code), false) => set_cards(db, code),
        _ => found(db, &s.query),
    };
    let n = cards.len();
    let tiles: Vec<_> = cards
        .into_iter()
        .enumerate()
        .map(|(i, id)| {
            let tile = card_tile(("seed-card", i), card_path(&paths.img, id), CARD_W, None, false, false);
            let on: Action = Box::new(move |this: &mut AppView, _: &mut Window, _: &mut Context<AppView>| {
                // Its picture: the scene loaded only the duel's cards.
                if let Some(r) = this.renderer.as_mut() {
                    r.preload([id]);
                }
                if let Screen::Battle(b) = &mut this.screen {
                    b.card_search_pick(id);
                }
            });
            nav::tile(Target::new(("seed-card", i)).layer(3).primary_if(i == 0).focus_on_hover(), tile, cx, Some(on))
        })
        .collect();
    let whose = if s.player == HUMAN { "your hand" } else { "your opponent's hand" };
    let title = if s.declare { "Declare 1 card name".to_string() } else { format!("Add a card to {whose}") };
    let line = h_flex()
        .h(px(36.0))
        .px_3()
        .gap_2()
        .items_center()
        .border_1()
        .border_color(if typed { theme::cy() } else { theme::cya(0.3) })
        .bg(theme::cya(0.05))
        .child(cy::ico("search", 18.0).text_color(theme::cy()))
        .child(if typed {
            div().font_family(theme::MONO).child(format!("{}\u{258f}", s.query))
        } else {
            div().text_sm().text_color(theme::muted()).child("Type a card's name, or pick a set")
        })
        .when(typed, |d| d.child(div().flex_1()).child(div().text_xs().text_color(theme::muted()).child(if s.declare { "Backspace" } else { "Backspace \u{b7} Esc closes" })));
    let grid_w = COLS as f32 * (CARD_W + GAP);
    let body = v_flex()
        .size_full()
        .p(px(20.0))
        .gap(px(12.0))
        .child(cy::title(title, 20.0))
        .child(line)
        .child(
            div()
                .id("seed-cards")
                .flex_1()
                .min_h_0()
                .overflow_y_scroll()
                .child(h_flex().w(px(grid_w)).p(px(4.0)).flex_wrap().gap(px(GAP)).children(tiles))
                .when(typed && n == 0, |d| d.child(div().text_sm().text_color(theme::muted()).child("No card matches."))),
        );

    // The sets, newest last, as the Card Picker lists them, only those
    // whose every card is scripted (Tokens aside); a click shows its cards
    // (and clears the search).
    let rows: Vec<_> = db
        .sets()
        .iter()
        .filter(|set| {
            let cards = || set.cards.iter().filter_map(|(id, _)| db.get(*id)).filter(|c| !c.is_token());
            cards().next().is_some() && cards().all(|c| !c.unimplemented && !db.is_gx(c.id))
        })
        .enumerate()
        .map(|(i, set)| {
            let on = !typed && s.set.as_deref() == Some(set.code.as_str());
            let row = h_flex()
                .id(("seed-set", i))
                .w_full()
                .h(px(30.0))
                .px_3()
                .gap_2()
                .items_center()
                .cursor_pointer()
                .border_l_2()
                .border_color(if on { theme::cy() } else { transparent_black() })
                .when(on, |d| d.bg(theme::cya(0.16)))
                .hover(|d| d.border_color(theme::cy()))
                .child(div().flex_none().w(px(54.0)).font_family(theme::MONO).text_xs().text_color(theme::muted()).child(set.code.clone()))
                .child(div().flex_1().min_w_0().text_sm().truncate().text_color(if on { theme::cy() } else { theme::fg() }).child(set.name.clone()));
            let code = set.code.clone();
            let on: Action = Box::new(move |this: &mut AppView, _: &mut Window, _: &mut Context<AppView>| {
                if let Screen::Battle(b) = &mut this.screen
                    && let Some(s) = b.card_search_mut()
                {
                    s.set = Some(code.clone());
                    s.query.clear();
                    b.version += 1;
                }
            });
            nav::tile(Target::new(("seed-set", i)).layer(3), row, cx, Some(on))
        })
        .collect();
    let sets = v_flex()
        .size_full()
        .p(px(16.0))
        .gap(px(10.0))
        .child(cy::title("Sets", 20.0))
        .child(
            div()
                .id("seed-sets")
                .flex_1()
                .min_h_0()
                .overflow_y_scroll()
                .bg(theme::ca(0x000000, 0.45))
                .border_1()
                .border_color(theme::cya(0.14))
                .child(v_flex().children(rows)),
        );
    let panels = vec![(SETS_W, 560.0, sets.into_any_element()), (grid_w + 48.0, 560.0, body.into_any_element())];
    // A declaration can't be put off: closing does nothing then.
    crate::widgets::modal::modal_panels("seed-search", panels, 18.0, cx, |this, _, _| {
        if let Screen::Battle(b) = &mut this.screen
            && !b.declaring_name()
        {
            b.seed_search = None;
            b.version += 1;
        }
    })
}

/// A key typed while the search is open: letters and the like go in,
/// Backspace takes one off, Escape closes it. Returns whether it was used.
pub(crate) fn type_key(this: &mut AppView, key: &str) -> bool {
    let Screen::Battle(b) = &mut this.screen else { return false };
    let declaring = b.declaring_name();
    let Some(s) = b.card_search_mut() else { return false };
    match key {
        "backspace" => {
            s.query.pop();
        }
        "escape" if declaring => {}
        "escape" => b.seed_search = None,
        "space" => s.query.push(' '),
        k if k.chars().count() == 1 && k.chars().all(|c| !c.is_control()) => s.query.push_str(k),
        _ => return false,
    }
    b.version += 1;
    true
}
