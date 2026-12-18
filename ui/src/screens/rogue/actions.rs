//! What the Rogue screens' buttons do: picks, purchases, the duel and the
//! paths, each saved as it happens.

use duel_core::SaveData;
use gpui_kit::*;
use crate::scale::px;

use crate::app::{AppView, Screen, now_seed};
use crate::screens::pack_open::Opening;
use crate::screens::shop::{mark_new, set_names};
use crate::screens::sigil_fusion::FusionAnim;
use super::ShopItem;

/// Save, and show the error (if any) on the screen.
pub(crate) fn persist(this: &mut AppView) {
    let err = this.write_save();
    if let Some((state, _)) = this.rogue_mut() {
        state.message = err;
    }
}

pub(crate) fn choose_sigil(this: &mut AppView, sigil: &str) {
    let Ok(data) = this.rogue_data() else { return };
    if let Some((state, save)) = this.rogue_mut()
        && let Ok(Some(f)) = save.choose_sigil(&data, sigil)
    {
        state.fusion = Some(FusionAnim::new(f));
    }
    persist(this);
}

/// Take cursed sigil `id` (after a won Shadow Duel); the shop opens.
pub(crate) fn choose_cursed(this: &mut AppView, id: &str) {
    let (Some(db), Ok(data)) = (this.db.clone(), this.rogue_data()) else { return };
    let Some((state, save)) = this.rogue_mut() else { return };
    match save.choose_cursed(&db, &data, id) {
        Ok(f) => {
            // Champion Trophy's second pick: the highlight stays where it
            // is, so the box describes what it is on (the screen clamps it).
            if save.rogue.as_ref().is_none_or(|r| r.cursed_offer.is_none()) {
                state.cursed_focus = 0;
            }
            state.cursed_scroll.set_offset(gpui_kit::point(px(0.0), px(0.0)));
            state.message = None;
            state.fusion = f.map(FusionAnim::new);
        }
        Err(e) => state.message = Some(e.to_string()),
    }
    persist(this);
}

/// Leave the cursed sigil offer after a pick (Champion Trophy's second
/// one is optional); the shop opens.
pub(crate) fn skip_cursed(this: &mut AppView) {
    let (Some(db), Ok(data)) = (this.db.clone(), this.rogue_data()) else { return };
    let Some((state, save)) = this.rogue_mut() else { return };
    match save.skip_cursed(&db, &data) {
        Ok(()) => {
            state.cursed_focus = 0;
            state.message = None;
        }
        Err(e) => state.message = Some(e.to_string()),
    }
    persist(this);
}

/// Set It Up: take deck card `id` as its card; the shop opens.
pub(crate) fn choose_set_it_up(this: &mut AppView, id: duel_core::CardId) {
    let (Some(db), Ok(data)) = (this.db.clone(), this.rogue_data()) else { return };
    let Some((state, save)) = this.rogue_mut() else { return };
    match save.choose_set_it_up(&db, &data, id) {
        Ok(()) => {
            state.set_it_up_focus = None;
            state.message = None;
        }
        Err(e) => state.message = Some(e.to_string()),
    }
    persist(this);
}

/// Reroll the cursed sigils on offer (once).
pub(crate) fn reroll_cursed(this: &mut AppView) {
    let (Some(db), Ok(data)) = (this.db.clone(), this.rogue_data()) else { return };
    let Some((state, save)) = this.rogue_mut() else { return };
    if save.reroll_cursed(&db, &data, now_seed()).is_ok() {
        // The highlight stays on its slot: describe what is there now.
        state.cursed_scroll.set_offset(gpui_kit::point(px(0.0), px(0.0)));
        persist(this);
    }
}

/// Describe cursed sigil `i` of the offer.
pub(crate) fn focus_cursed(this: &mut AppView, i: usize) {
    if let Some((state, _)) = this.rogue_mut()
        && state.cursed_focus != i
    {
        state.cursed_focus = i;
        state.cursed_scroll.set_offset(gpui_kit::point(px(0.0), px(0.0)));
    }
}

/// Show duelist `i` on the Choose-a-duelist screen.
pub(crate) fn focus_duelist(this: &mut AppView, i: usize) {
    if let Some((state, _)) = this.rogue_mut() {
        if state.duelist != i {
            state.challenge = None;
            state.loadout = 0;
        }
        state.duelist = i;
    }
}

/// The Challenge level picked on the Choose-a-duelist screen, and the
/// highest the shown duelist may start at.
pub(crate) fn challenge_pick(this: &AppView) -> (u8, u8) {
    let Screen::Rogue(state) = &this.screen else { return (0, 0) };
    let Ok(data) = this.rogue_data() else { return (0, 0) };
    let Some(who) = data.characters.get(state.duelist) else { return (0, 0) };
    let unlocked = this.profile.unlocked(&who.id);
    (state.challenge.unwrap_or(unlocked).min(unlocked), unlocked)
}

/// LB / RB on the Choose-a-duelist screen: the Challenge level down or up,
/// within those unlocked. Returns whether it changed.
pub(crate) fn step_challenge(this: &mut AppView, d: i32) -> bool {
    let (level, unlocked) = challenge_pick(this);
    let next = (level as i32 + d).clamp(0, unlocked as i32) as u8;
    let Screen::Rogue(state) = &mut this.screen else { return false };
    state.challenge = Some(next);
    next != level
}

/// X on the Choose-a-duelist screen: show the shown duelist's next loadout
/// (a locked one too, to see it). Returns whether it changed.
pub(crate) fn next_loadout(this: &mut AppView) -> bool {
    let Ok(data) = this.rogue_data() else { return false };
    let profile = this.profile.clone();
    let Some((state, _)) = this.rogue_mut() else { return false };
    // A locked duelist's kit is hidden under its lock card.
    let n = data.characters.get(state.duelist).filter(|c| c.open(&profile)).map_or(0, |c| c.loadouts.len());
    if n < 2 {
        return false;
    }
    state.loadout = (state.loadout + 1) % n;
    true
}

/// Show loadout `i` of the shown duelist (a click on its tab).
pub(crate) fn pick_loadout(this: &mut AppView, i: usize) {
    if let Some((state, _)) = this.rogue_mut() {
        state.loadout = i;
    }
}

/// Start the run as duelist `id` with the loadout picked, at the Challenge
/// level picked.
pub(crate) fn choose_character(this: &mut AppView, id: &str, _window: &mut Window, _cx: &mut Context<AppView>) {
    let Ok(data) = this.rogue_data() else { return };
    let (level, _) = challenge_pick(this);
    let profile = this.profile.clone();
    let Some((state, save)) = this.rogue_mut() else { return };
    let loadout = state.loadout;
    if let Some(c) = data.character(id).filter(|c| c.open(&profile) && !c.loadout_open(loadout, &profile)) {
        state.message = Some(format!("Win a run as {} at Challenge Lv. {} to use this loadout.", c.name, duel_core::rogue::LOADOUT_II_LEVEL));
        return;
    }
    match save.choose_character_at(&data, &profile, id, loadout, level, now_seed()) {
        Ok(Some(f)) => state.fusion = Some(FusionAnim::new(f)),
        Ok(None) => {}
        Err(()) => {
            state.message = Some("That duelist can't be picked yet.".into());
            return;
        }
    }
    persist(this);
}

/// Show packs in the opening modal.
pub(crate) fn show_packs(this: &mut AppView, names: Vec<String>, packs: Vec<duel_core::save::OpenedPack>, before: &SaveData, window: &mut Window, cx: &mut Context<AppView>) {
    if let Some((state, _)) = this.rogue_mut() {
        state.opening = Some(Opening::new(names, mark_new(packs, |id| before.owned(id) > 0)));
        state.message = None;
        state.focus.focus(window, cx);
    }
}

/// Open the free starting packs. The run moves on right away, so quitting
/// during the reveal can't open them twice.
pub(crate) fn open_starter(this: &mut AppView, window: &mut Window, cx: &mut Context<AppView>) {
    let Some(db) = this.db.clone() else { return };
    let Ok(data) = this.rogue_data() else { return };
    let Some((state, save)) = this.rogue_mut() else { return };
    let before = save.clone();
    match save.open_starting_packs(&db, &data, now_seed()) {
        Ok(packs) => {
            if let Some(run) = &mut save.rogue {
                run.starter_packs_opened();
            }
            let names = set_names(&db, &packs);
            show_packs(this, names, packs, &before, window, cx);
            let err = this.write_save();
            if let Some((state, _)) = this.rogue_mut() {
                state.message = err;
            }
        }
        Err(e) => state.message = Some(e.to_string()),
    }
}

pub(crate) fn buy_card(this: &mut AppView, i: usize) {
    let Some(db) = this.db.clone() else { return };
    let Ok(data) = this.rogue_data() else { return };
    let Some((state, save)) = this.rogue_mut() else { return };
    let had = save.shop_offer().map_or(0, |o| o.sigil_cards.len());
    match save.buy_offer_card(&db, &data, i) {
        Ok(_) => {
            // Collector's Stamp's card, Carbon Copy's copy: name them.
            let got = sigil_cards_since(save, &db, had);
            state.message = (!got.is_empty()).then(|| format!("Added to your card pool: {}.", got.join(", ")));
            persist(this);
        }
        Err(e) => state.message = Some(e.to_string()),
    }
}

/// The names of the cards the sigils added to the card pool in this shop,
/// from the `had`th on.
fn sigil_cards_since(save: &SaveData, db: &duel_core::CardDb, had: usize) -> Vec<String> {
    save.shop_offer().map(|o| o.sigil_cards.iter().skip(had).filter_map(|id| db.get(*id).map(|c| c.name.clone())).collect()).unwrap_or_default()
}

pub(crate) fn buy_pack(this: &mut AppView, i: usize, window: &mut Window, cx: &mut Context<AppView>) {
    let Some(db) = this.db.clone() else { return };
    let Ok(data) = this.rogue_data() else { return };
    let Some((state, save)) = this.rogue_mut() else { return };
    let before = save.clone();
    match save.buy_offer_pack(&db, &data, i, now_seed()) {
        Ok(pack) => {
            let names = set_names(&db, std::slice::from_ref(&pack));
            show_packs(this, names, vec![pack], &before, window, cx);
            persist(this);
        }
        Err(e) => state.message = Some(e.to_string()),
    }
}

pub(crate) fn buy_sigil(this: &mut AppView, i: usize) {
    let Ok(data) = this.rogue_data() else { return };
    let db = this.db.clone();
    let Some((state, save)) = this.rogue_mut() else { return };
    let had = save.shop_offer().map_or(0, |o| o.sigil_cards.len());
    match save.buy_offer_sigil(&data, i) {
        Ok((_, fusion)) => {
            state.fusion = fusion.map(FusionAnim::new);
            // Booster Box: its pack is on sale at once.
            if let Some(db) = &db {
                save.top_up_shop(db, &data);
            }
            // A sigil that brings cards (Scorpion Emblem...): name them.
            let got: Vec<String> = db.as_ref().map(|db| sigil_cards_since(save, db, had)).unwrap_or_default();
            if !got.is_empty() {
                state.message = Some(format!("Added to your card pool: {}.", got.join(", ")));
            }
            persist(this);
        }
        Err(e) => state.message = Some(e.to_string()),
    }
}

/// Check the shop's pack `i`: a window of the cards it can hold.
pub(crate) fn open_pack_view(this: &mut AppView, i: usize) {
    if let Some((state, save)) = this.rogue_mut()
        && save.shop_offer().is_some_and(|o| i < o.packs.len())
    {
        state.pack_view = Some(i);
        state.pack_card = None;
        state.pack_sort_open = false;
        state.pack_scroll.set_offset(point(px(0.0), px(0.0)));
    }
}

/// Close the pack window, back on the pack.
pub(crate) fn close_pack_view(this: &mut AppView) {
    let Some((state, _)) = this.rogue_mut() else { return };
    let Some(i) = state.pack_view.take() else { return };
    state.pack_card = None;
    this.pending_focus = Some(ElementId::from(("shop-pack", i)));
}

/// The pack window's order: `by`, its list closed, the cards back at the
/// top.
pub(crate) fn set_pack_sort(this: &mut AppView, by: super::PackSort) {
    if let Some((state, _)) = this.rogue_mut() {
        state.pack_sort = by;
        state.pack_sort_open = false;
        state.pack_scroll.set_offset(point(px(0.0), px(0.0)));
    }
}

/// The pack window's info panel shows `card`.
pub(crate) fn show_pack_card(this: &mut AppView, card: (duel_core::CardId, duel_core::Rarity)) {
    if let Some((state, _)) = this.rogue_mut()
        && state.pack_card.map(|c| c.0) != Some(card.0)
    {
        state.pack_card = Some(card);
        state.pack_since = Some(std::time::Instant::now());
        state.pack_text.set_offset(point(px(0.0), px(0.0)));
        state.pack_name.set_offset(point(px(0.0), px(0.0)));
    }
}

/// Buy the shop's Starter or Structure Deck.
pub(crate) fn buy_deck(this: &mut AppView) {
    let Some(db) = this.db.clone() else { return };
    let Ok(data) = this.rogue_data() else { return };
    let Some((state, save)) = this.rogue_mut() else { return };
    match save.buy_offer_deck(&db, &data) {
        Ok(cards) => {
            state.message = Some(format!("{} cards added to your card pool.", cards.len()));
            persist(this);
        }
        Err(e) => state.message = Some(e.to_string()),
    }
}

pub(crate) fn enter_shop(this: &mut AppView) {
    if let Some((state, save)) = this.rogue_mut()
        && save.shop_offer().is_some()
    {
        state.in_shop = true;
        state.message = None;
    }
}

/// Duel pressed: choose the opponent (and the guidance their win brings)
/// first, unless there is nothing to choose.
pub(crate) fn press_duel(this: &mut AppView, cx: &mut Context<AppView>) {
    let (Some(db), Ok(data)) = (this.db.clone(), this.rogue_data()) else { return };
    let Some((state, save)) = this.rogue_mut() else { return };
    // A cursed sigil must be taken first.
    if save.rogue.as_ref().is_some_and(|r| r.choice_pending()) {
        return;
    }
    // Copycat Mirror: which sigil it copies this duel, asked first.
    if save.rogue.as_mut().is_some_and(|r| r.ask_copy(&data)) {
        state.message = None;
        persist(this);
        cx.notify();
        return;
    }
    let paths = save.offer_paths(&db, &data, now_seed());
    let Some(run) = &mut save.rogue else { return };
    // A Shadow Duel always shows its boss (to reroll them), even alone.
    if paths.len() < 2 && !run.is_shadow(&data) {
        if paths.len() == 1 {
            let _ = run.choose_path(&data, 0);
        }
        persist(this);
        return this.start_battle(cx);
    }
    state.guiding = true;
    state.message = None;
    persist(this);
    cx.notify();
}

/// Take path `i` (its opponent and guidance) and start the duel.
pub(crate) fn choose_path(this: &mut AppView, i: usize, cx: &mut Context<AppView>) {
    let Ok(data) = this.rogue_data() else { return };
    let Some((state, save)) = this.rogue_mut() else { return };
    state.guiding = false;
    state.path_info = None;
    state.deck_view = None;
    state.message = None;
    if let Some(run) = &mut save.rogue
        && run.choose_path(&data, i).is_ok()
    {
        persist(this);
        this.start_battle(cx);
    }
}

pub(crate) fn leave_shop(this: &mut AppView) {
    if let Some((state, _)) = this.rogue_mut() {
        state.leave_shop();
    }
    // Back on the Shop entry.
    this.pending_focus = Some(ElementId::from("rogue-shop"));
}

/// Reroll the shop: a new offer for a price that climbs each time.
pub(crate) fn reroll(this: &mut AppView) {
    let (Some(db), Ok(data)) = (this.db.clone(), this.rogue_data()) else { return };
    let Some((state, save)) = this.rogue_mut() else { return };
    match save.reroll_shop(&db, &data, now_seed()) {
        Ok(_) => {
            state.hovered = None;
            state.message = None;
            state.shop_scroll.set_offset(point(px(0.0), px(0.0)));
            persist(this);
        }
        Err(e) => state.message = Some(e.to_string()),
    }
}

/// Show `item` in the shop's info panel; true if that changed it.
pub(crate) fn hover(this: &mut AppView, item: ShopItem) -> bool {
    match this.rogue_mut() {
        Some((state, _)) if state.hovered.as_ref() != Some(&item) => {
            state.hovered = Some(item);
            state.shop_text.set_offset(point(px(0.0), px(0.0)));
            true
        }
        _ => false,
    }
}

/// Show `item` when the mouse is over `el` (not while the controller
/// drives the highlight).
pub(crate) fn hover_on(el: Stateful<Div>, item: ShopItem, cx: &mut Context<AppView>) -> Stateful<Div> {
    el.on_hover(cx.listener(move |this, hovered: &bool, _, cx| {
        if *hovered && !cx.global::<crate::widgets::nav::PadNav>().gamepad() && hover(this, item.clone()) {
            cx.notify();
        }
    }))
}

/// Describe sigil `id` under the grid (`None`: nothing); true if changed.
pub(crate) fn check(this: &mut AppView, id: Option<String>) -> bool {
    match this.rogue_mut() {
        Some((state, _)) if state.checked != id => {
            state.checked = id;
            true
        }
        _ => false,
    }
}

pub(crate) fn leave_guidance(this: &mut AppView) {
    if let Some((state, _)) = this.rogue_mut() {
        state.guiding = false;
        state.path_info = None;
        state.deck_view = None;
        state.message = None;
    }
}

/// Pay to draw another Shadow Duel boss (or say why not).
pub(crate) fn reroll_boss(this: &mut AppView) {
    let (Some(db), Ok(data)) = (this.db.clone(), this.rogue_data()) else { return };
    let Some((state, save)) = this.rogue_mut() else { return };
    match save.reroll_boss(&db, &data, now_seed()) {
        Ok(_) => {
            state.path_info = None;
            state.message = None;
            persist(this);
        }
        Err(duel_core::save::ShopError::SoldOut) => state.message = Some("No other duelist to draw".into()),
        Err(e) => state.message = Some(e.to_string()),
    }
}

/// Pay to reveal path `i`'s duelist (or say why not).
pub(crate) fn reveal_path(this: &mut AppView, i: usize) {
    let Ok(data) = this.rogue_data() else { return };
    let Some((state, save)) = this.rogue_mut() else { return };
    match save.reveal_path(&data, i) {
        Ok(()) => {
            state.message = None;
            persist(this);
        }
        // Already revealed: nothing to do.
        Err(duel_core::save::ShopError::SoldOut) => {}
        Err(e) => state.message = Some(e.to_string()),
    }
}

/// Describe path `i`'s boost sigil in the modal (if it brings one).
pub(crate) fn open_path_info(this: &mut AppView, i: usize) {
    let Ok(data) = this.rogue_data() else { return };
    let Some((state, save)) = this.rogue_mut() else { return };
    let has_sigil = save.rogue.as_ref().and_then(|r| r.paths(&data).get(i).cloned()).and_then(|p| p.guidance?.sigil).is_some();
    if has_sigil {
        state.path_info = Some(i);
        state.info_scroll.set_offset(point(px(0.0), px(0.0)));
    }
}

/// Show path `i`'s deck in the modal (Deck Spyglass).
pub(crate) fn open_deck_view(this: &mut AppView, i: usize) {
    let Ok(data) = this.rogue_data() else { return };
    let Some((state, save)) = this.rogue_mut() else { return };
    if save.rogue.as_ref().is_some_and(|r| r.sees_decks(&data) && i < r.paths(&data).len()) {
        state.deck_view = Some(i);
        state.info_scroll.set_offset(point(px(0.0), px(0.0)));
    }
}

/// Close the deck view, the highlight back on path `i`'s card.
pub(crate) fn close_deck_view(this: &mut AppView, i: usize) {
    if let Some((state, _)) = this.rogue_mut() {
        state.deck_view = None;
    }
    this.pending_focus = Some(super::path::path_key(i));
}

/// Close the sigil modal, the highlight back on path `i`'s card.
pub(crate) fn close_path_info(this: &mut AppView, i: usize) {
    if let Some((state, _)) = this.rogue_mut() {
        state.path_info = None;
    }
    this.pending_focus = Some(info_return_key(this, i));
}

/// Where the highlight goes when the sigil modal closes: path `i`'s card,
/// or on a Shadow Duel (one boss, no cards) its Duel button.
pub(crate) fn info_return_key(this: &AppView, i: usize) -> ElementId {
    if this.shadow_guiding() { ElementId::from(super::shadow::DUEL_KEY) } else { super::path::path_key(i) }
}

/// The sigil whose info is open on the Rogue screen now: the shop's
/// sigil, a path's sigil (its SIGIL INFO), or the one checked on the round
/// screen. Not under a modal or a sigil's choice.
pub(crate) fn info_sigil(this: &AppView) -> Option<String> {
    let Screen::Rogue(state) = &this.screen else { return None };
    let run = this.save.as_ref()?.rogue.as_ref()?;
    if state.opening.is_some() || state.fusion.is_some() || run.choice_pending() || super::spoils::pending(run) {
        return None;
    }
    let data = this.rogue_data().ok()?;
    if state.in_shop {
        return match &state.hovered {
            Some(ShopItem::Sigil(id)) => Some(id.clone()),
            _ => None,
        };
    }
    if state.guiding {
        let i = state.path_info?;
        return super::path::path_sigil(&data, run.paths(&data).get(i)?).map(|s| s.id.clone());
    }
    state.checked.clone()
}

/// RB: show the recipe of the next of the open sigil's fusions (then its
/// own text again). Whether there was one to show.
pub(crate) fn cycle_fusion(this: &mut AppView) -> bool {
    let Some(id) = info_sigil(this) else { return false };
    let Ok(data) = this.rogue_data() else { return false };
    let Some(sigil) = data.sigil(&id) else { return false };
    this.rogue_mut().is_some_and(|(state, _)| super::fusions::cycle(state, sigil, &data))
}
