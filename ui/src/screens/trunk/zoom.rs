//! SELECT (or a right-click) on a trunk or deck card: its details over the
//! trunk, big enough to read (the `trunk-detail` screen in
//! docs/design/ui-themes). Left / right step through the cards of
//! where it was opened (the trunk's tiles as shown, or the deck section's
//! cards) in place; B, SELECT, Back or a click outside close it.

use duel_core::card::{CardData, Rarity};
use duel_core::rogue::RogueData;
use duel_core::{CardDb, SaveData};
use gpui_kit::*;
use crate::scale::px;

use crate::app::AppView;
use crate::gamepad::PadButton;
use crate::paths::card_art_path;
use crate::widgets::cy::Btn;
use crate::widgets::nav::{self, PadNav, Target};
use crate::widgets::card_zoom::{CardZoom, Copies, ZOOM_CUT, ZOOM_H, ZOOM_W, card_zoom, set_text};
use crate::widgets::modal::modal_shell;
use crate::widgets::sigil_list::{SigilBonus, bonus_text};
use super::state::{TrunkState, ZoomCard, close_zoom, deck_copies, step_zoom};
use super::info::{can_mark_golden, golden_line, mark_golden};
use super::{TrunkView, grid, in_deck, sigil_view, tile_key};

/// The cards the detail steps through, opened in `group`: "trunk" (its
/// tiles as shown, ghosts too), "deck" or "extra" (each card and art once,
/// keyed by its first copy's tile).
pub(crate) fn zoom_cards(state: &TrunkState, save: &SaveData, db: &CardDb, rogue: Option<&RogueData>, group: &str) -> Vec<ZoomCard> {
    let section = match group {
        "deck" => Some(("deck", &save.deck)),
        "extra" => Some(("extra", &save.extra)),
        _ => None,
    };
    match section {
        None => grid::shown_entries(state, save, db, rogue)
            .0
            .into_iter()
            .map(|(id, art, _)| {
                let key = ("trunk", tile_key(id, art.as_deref())).into();
                ZoomCard { id, art, key }
            })
            .collect(),
        Some((g, ids)) => {
            let mut out: Vec<ZoomCard> = Vec::new();
            for (i, (id, art)) in deck_copies(save, db, rogue, state.deck_sort, ids).into_iter().enumerate() {
                if !out.iter().any(|c| c.id == id && c.art == art) {
                    out.push(ZoomCard { id, art, key: (g, i).into() });
                }
            }
            out
        }
    }
}

/// The print the detail names: the set with this art (else the card's
/// own set, else any pack, else any set holding it; TCG sets before OCG
/// ones), its rarity there and "LOB-007 · Legend of Blue Eyes White Dragon"
/// ("VOL2-012 · Vol.2 (OCG)" for an OCG print).
pub(crate) fn card_print(db: &CardDb, c: &CardData, art: Option<&str>) -> (Rarity, Option<String>) {
    let holding: Vec<_> = db.sets().iter().filter(|s| s.cards.iter().any(|(id, _)| *id == c.id)).collect();
    let tcg: Vec<_> = holding.iter().copied().filter(|s| !s.is_ocg()).collect();
    fn pick<'a>(sets: &[&'a duel_core::CardSet], own: &str) -> Option<&'a duel_core::CardSet> {
        sets.iter()
            .find(|s| s.code.eq_ignore_ascii_case(own))
            .or_else(|| sets.iter().find(|s| s.is_pack()))
            .or_else(|| sets.first())
            .copied()
    }
    let set = art
        .and_then(|a| holding.iter().find(|s| s.art(c.id) == Some(a)).copied())
        .or_else(|| pick(&tcg, &c.set_code))
        .or_else(|| pick(&holding, &c.set_code));
    match set {
        Some(s) => {
            let at = s.cards.iter().position(|(id, _)| *id == c.id).unwrap_or(0);
            let text = match s.number(c.id) {
                Some(number) => format!("{number} · {}", s.name),
                None => set_text(&s.code, Some(at + 1), Some(&s.name)),
            };
            let text = if s.is_ocg() { format!("{text} (OCG)") } else { text };
            (s.cards[at].1, Some(text))
        }
        None => (duel_core::rogue::card_rarity(db, c.id), (!c.set_code.is_empty()).then(|| set_text(&c.set_code, None, None))),
    }
}

/// The detail over the screen, if open.
pub(super) fn zoom_modal(view: TrunkView, cx: &mut Context<AppView>) -> Option<Stateful<Div>> {
    let TrunkView { state, save, db, img_dir, rogue, sigil_dir, glyph_dir } = view;
    let z = state.zoom.as_ref()?;
    let shown = z.card()?;
    let c = db.get(shown.id)?;
    let (rarity, set) = card_print(db, c, shown.art.as_deref());
    let (stats, _) = sigil_view(c, rogue, sigil_dir);
    let (sigils, sigil_total) = match rogue.filter(|_| c.is_monster()) {
        Some((run, data)) => {
            let list = run
                .sigils_for(data, c)
                .into_iter()
                .map(|s| {
                    let (a, d) = s.bonus_for(c);
                    SigilBonus { icon: sigil_dir.join(&s.icon), name: s.name.clone(), bonus: bonus_text(a, d) }
                })
                .collect();
            let (a, d) = run.sigil_bonus(data, c);
            (list, bonus_text(a, d))
        }
        None => (Vec::new(), String::new()),
    };
    let zoom = CardZoom {
        card: c,
        art: card_art_path(img_dir, shown.id, shown.art.as_deref()),
        rarity: Some(rarity),
        set,
        stats,
        sigils,
        called: save.mode.called(),
        sigil_total,
        copies: Some(Copies { in_deck: in_deck(save, shown.id), in_trunk: save.in_trunk(shown.id), owned: save.owned(shown.id) }),
        step: (z.cards.len() > 1).then(|| (z.at + 1, z.cards.len())),
        text_scroll: &z.text_scroll,
        sigil_scroll: &z.sigil_scroll,
        glyph_dir,
    };
    // Golden Card Sleeve: the card it marked says so; while none is, a
    // Deck card's detail marks it (X).
    let id = shown.id;
    let marked = rogue.and_then(|(run, data)| run.marked_card(data)).filter(|(_, c)| *c == id).map(|(s, _)| golden_line(&s.name).w_auto().into_any_element());
    let mark = can_mark_golden(save, rogue, id).then(|| {
        let x = div().flex_none().size(px(20.0)).flex().items_center().justify_center().ml_1().child(nav::glyph(glyph_dir, cx.global::<PadNav>(), PadButton::X));
        nav::button(
            Target::new("zoom-golden").layer(1),
            Btn::new("zoom-golden").icon("star").label("Mark as golden card").small().child(x),
            false,
            cx,
            move |this, _, _| mark_golden(this, id),
        )
        .into_any_element()
    });
    let body = card_zoom(&zoom, marked.or(mark), cx, |this, _, _| close_zoom(this), |this, d, _, _| step_zoom(this, d));
    Some(modal_shell("trunk-zoom", ZOOM_W, ZOOM_H, ZOOM_CUT, body, cx, |this, _, _| close_zoom(this)))
}
