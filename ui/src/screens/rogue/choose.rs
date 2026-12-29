//! A new run's first screens (after the duelist, see `character.rs`):
//! pick a starting sigil (runs from before duelists), then open the
//! starting packs.

use std::path::Path;

use duel_core::rogue::{self, RogueData, RogueRun, SigilDef};
use duel_core::CardDb;
use gpui_kit::*;
use crate::scale::px;
use gpui_kit::base::{h_flex, v_flex};

use crate::app::AppView;
use crate::theme;
use crate::widgets::cy;
use crate::widgets::nav::{self, Target};
use super::actions::{choose_cursed, choose_set_it_up, choose_sigil, focus_cursed, open_starter, skip_cursed};
use super::sigils::{cursed_parts, sigil_icon, skull_mark};
use super::{fusions, RogueState};
use crate::widgets::card_detail::text_box_with;

/// A starting sigil to choose, as a card.
const SIGIL_W: f32 = 300.0;
const SIGIL_H: f32 = 300.0;
const PICK_ICON: f32 = 56.0;

pub(crate) fn choose_sigil_screen(offers: &[String], run: &RogueRun, data: &RogueData, dir: &Path, cx: &mut Context<AppView>) -> Div {
    let offers: Vec<&SigilDef> = offers.iter().filter_map(|id| data.sigil(id)).collect();
    let owned: Vec<String> = run.held(data).map(|s| s.id.clone()).collect();
    v_flex()
        .flex_1()
        .min_h_0()
        .w_full()
        .pt(px(70.0))
        .items_center()
        .gap_2()
        .child(cy::kicker("New run · it lasts the whole run"))
        .child(cy::title("Choose a sigil", 34.0))
        .child(h_flex().mt_10().gap_6().children(offers.into_iter().enumerate().map(|(i, sigil)| {
            let content = v_flex()
                .size_full()
                .p_5()
                .gap_3()
                .items_center()
                .child(
                    div()
                        .mt_4()
                        .size(px(PICK_ICON + 40.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .border_1()
                        .border_color(theme::cya(0.35))
                        .bg(theme::cya(0.06))
                        .child(sigil_icon(dir, sigil, PICK_ICON + 20.0)),
                )
                .child(cy::bold(17.0).mt_2().text_center().child(sigil.name.to_uppercase()))
                .child(div().text_sm().text_center().text_color(rgb(theme::LIME)).child(sigil.text()))
                .child(div().flex_1())
                .children(fusions::tiles(None, sigil, data, dir, &owned, Some(&sigil.id), None, fusions::TILE_SMALL, false, cx));
            let id = sigil.id.clone();
            nav::item(
                Target::new(("sigil-pick", i)).primary_if(i == 0),
                SIGIL_W,
                SIGIL_H,
                content,
                false,
                cx,
                move |this, _, _| choose_sigil(this, &id),
            )
        }).collect::<Vec<_>>()))
}

/// A cursed sigil to choose, as a card, and the box under the three.
const CURSED_W: f32 = 232.0;
const CURSED_H: f32 = 230.0;
const CURSED_ICON: f32 = 96.0;
const CURSED_SAY_W: f32 = 752.0;
const CURSED_SAY_H: f32 = 150.0;

/// After a won Shadow Duel: choose 1 of the cursed sigils on offer (no
/// skip; Y rerolls them once). The highlighted one's boon and curse show
/// in the box under the three.
pub(crate) fn choose_cursed_screen(state: &RogueState, run: &RogueRun, data: &RogueData, dir: &Path, cx: &mut Context<AppView>) -> Div {
    let Some(offer) = &run.cursed_offer else { return div() };
    let offers: Vec<&SigilDef> = offer.options.iter().filter_map(|id| data.sigil(id)).collect();
    let focus = state.cursed_focus.min(offers.len().saturating_sub(1));
    let blood = theme::c(theme::BLOOD);
    let owned: Vec<String> = run.held(data).map(|s| s.id.clone()).collect();
    let cards = offers.iter().enumerate().map(|(i, sigil)| {
        // Its fusions, opposite the skull (lime: taking it fuses them).
        let tiles = fusions::tiles(None, sigil, data, dir, &owned, Some(&sigil.id), None, fusions::TILE_SMALL, true, cx);
        let content = v_flex()
            .relative()
            .size_full()
            .p_5()
            .gap_2()
            .items_center()
            .justify_center()
            .child(div().absolute().top(px(12.0)).right(px(14.0)).child(skull_mark(30.0)))
            .children(tiles.map(|t| div().absolute().top(px(10.0)).left(px(10.0)).child(t)))
            .child(sigil_icon(dir, sigil, CURSED_ICON))
            .child(cy::bold(16.0).mt_2().text_center().child(sigil.name.to_uppercase()))
            .child(cy::spaced("CURSED", 11.0, 0.3).text_color(theme::ca(0xff8a9e, 1.0)));
        let id = sigil.id.clone();
        nav::item(
            Target::new(("cursed-pick", i))
                .primary_if(i == focus)
                .on_focus(move |this, _, _| focus_cursed(this, i))
                .focus_on_hover(),
            CURSED_W,
            CURSED_H,
            content,
            false,
            cx,
            move |this, _, _| choose_cursed(this, &id),
        )
    }).collect::<Vec<_>>();
    let say = offers.get(focus).and_then(|s| s.parts().map(|p| (s.name.clone(), p)));
    let say = say.map(|(name, (boon, curse))| {
        text_box_with(
            "cursed-say",
            v_flex()
                .w_full()
                .gap_1()
                .child(cy::bold(14.0).text_color(theme::ca(0xffd6dd, 1.0)).child(name.to_uppercase()))
                .child(cursed_parts(boon, curse, 14.0)),
            theme::muted(),
            14.0,
            &state.cursed_scroll,
        )
    });
    // Champion Trophy: one taken, another may be.
    let again = offer.skippable();
    let (title, sub) = if again {
        ("Choose another cursed sigil", "Champion Trophy: take one more, or skip it.")
    } else {
        ("Choose a cursed sigil", "Power at a price. You must take one.")
    };
    let skip = again.then(|| div().mt_4().child(nav::menu_item(Target::new("cursed-skip"), "Skip", false, cx, |this, _, _| skip_cursed(this))));
    v_flex()
        .flex_1()
        .min_h_0()
        .w_full()
        .pt(px(70.0))
        .items_center()
        .gap_2()
        .child(cy::kicker("Shadow Duel won \u{b7} it lasts the whole run"))
        .child(cy::title(title, 46.0))
        .child(div().text_sm().text_color(theme::muted()).child(sub))
        .child(h_flex().mt_10().gap_6().children(cards))
        .child(v_flex().mt_8().w(px(CURSED_SAY_W)).h(px(CURSED_SAY_H)).overflow_hidden().border_color(blood.opacity(0.3)).children(say))
        .children(skip)
}

/// A Set It Up card's width, and the gap and room around them.
const SET_CARD_W: f32 = 84.0;
const SET_GAP: f32 = 14.0;
const SET_W: f32 = 1000.0;

/// Set It Up was taken: choose the card from the deck it adds to the hand
/// as each duel starts (no skip).
pub(crate) fn set_it_up_screen(state: &RogueState, save: &duel_core::SaveData, db: &CardDb, img_dir: &Path, cx: &mut Context<AppView>) -> Div {
    let scroll = &state.set_it_up_scroll;
    let mut cards: Vec<duel_core::CardId> = save.deck.clone();
    cards.sort_by_key(|&id| db.get(id).map(|c| c.name.clone()).unwrap_or_default());
    cards.dedup();
    let focus = state.set_it_up_focus.filter(|id| cards.contains(id)).or(cards.first().copied());
    let tiles = cards.iter().enumerate().map(|(i, &id)| {
        let path = crate::paths::card_art_path(img_dir, id, None);
        let tile = crate::widgets::card_tile::card_tile(("set-it-up", i), path, SET_CARD_W, None, focus == Some(id), false);
        let target = Target::new(("set-it-up", i))
            .primary_if(focus == Some(id))
            .scroll(scroll)
            .on_focus(move |this, _, _| {
                if let Some((state, _)) = this.rogue_mut() {
                    state.set_it_up_focus = Some(id);
                }
            })
            .focus_on_hover();
        let on: Option<nav::Action> = Some(Box::new(move |this: &mut AppView, _: &mut Window, _: &mut Context<AppView>| choose_set_it_up(this, id)));
        nav::tile_lit(target, tile, cx, on, theme::c(theme::BLOOD))
    });
    let name = focus.and_then(|id| db.get(id)).map(|c| c.name.to_uppercase()).unwrap_or_default();
    v_flex()
        .flex_1()
        .min_h_0()
        .w_full()
        .pt(px(50.0))
        .items_center()
        .gap_2()
        .child(cy::kicker("Set It Up \u{b7} it lasts the whole run"))
        .child(cy::title("Choose a card", 40.0))
        .child(div().text_sm().text_color(theme::muted()).child("It goes from your Deck to your hand as each duel starts (if it is in your Deck)."))
        .child(cy::bold(16.0).mt_4().text_color(theme::ca(0xffd6dd, 1.0)).child(name))
        .child(
            div()
                .id("set-it-up-cards")
                .mt_2()
                // Clear of the Shadow Duel ribbon.
                .mb(px(64.0))
                .w(px(SET_W))
                .flex_1()
                .min_h_0()
                .overflow_y_scroll()
                .track_scroll(scroll)
                .child(h_flex().flex_wrap().justify_center().gap(px(SET_GAP)).p(px(8.0)).children(tiles.collect::<Vec<_>>())),
        )
}

pub(crate) fn starter_screen(run: &RogueRun, db: &CardDb, data: &RogueData, cx: &mut Context<AppView>) -> Div {
    // A duelist's packs are named ("2× Yami Yugi · MFC · LOB": a duelist's
    // own booster by name, others by code); a run without one opens random packs.
    let packs: Option<&[String]> = run.loadout_of(data).map(|(_, l)| l.packs.as_slice());
    let n = packs.map_or(rogue::START_PACKS as usize, <[String]>::len);
    let sub = match packs {
        Some(codes) => {
            let mut seen: Vec<(&str, usize)> = Vec::new();
            // A Duel Spirit's packs by their first half, its own as "yours":
            // the second is picked as they open.
            let me = run.loadout_of(data).map(|(c, _)| format!("spirit:{}", c.id)).unwrap_or_default();
            let firsts: Vec<&str> = codes.iter().map(|c| c.split_once('+').map_or(c.as_str(), |(first, _)| first)).collect();
            for c in firsts {
                match seen.iter_mut().find(|(x, _)| *x == c) {
                    Some((_, k)) => *k += 1,
                    None => seen.push((c, 1)),
                }
            }
            seen.iter()
                .map(|(c, k)| {
                    if *c == me {
                        return format!("{k}× your own");
                    }
                    let name = db.set(c).filter(|s| s.kind == duel_core::card::SetKind::Character || s.is_spirit()).map_or(c.to_string(), |s| s.name.clone());
                    if *k > 1 { format!("{k}× {name}") } else { name }
                })
                .collect::<Vec<_>>()
                .join(" · ")
        }
        None => "Cards go straight to your trunk".into(),
    };
    v_flex()
        .flex_1()
        .min_h_0()
        .w_full()
        .pt(px(150.0))
        .items_center()
        .gap_3()
        .child(cy::kicker("Your starting packs"))
        .child(cy::title(format!("{n} free packs"), 40.0))
        .child(div().text_color(theme::muted()).child(format!("Open them, then build a deck of at least {} cards.", rogue::ROGUE_DECK_MIN)))
        .child(div().mt_8().child(nav::menu_entry(
            Target::new("open-starter").primary(),
            "inventory_2",
            format!("Open {n} packs"),
            sub,
            false,
            cx,
            open_starter,
        )))
}
