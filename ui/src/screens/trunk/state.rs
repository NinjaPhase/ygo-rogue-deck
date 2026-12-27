//! The trunk screen's state, what it lists, and moving cards between
//! trunk and deck.

use std::collections::BTreeSet;

use duel_core::rogue::RogueData;
use duel_core::save::DeckError;
use duel_core::{CardDb, CardId, SaveData};
use gpui_kit::*;
use crate::scale::px;

use crate::app::AppView;
use crate::widgets::toast::ToastKind;
use super::{FilterKind, SortBy, TrunkFilter, sigil_bonus, sort_key_by};

/// A popup open on the trunk screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Popup {
    Filter(FilterKind),
    Sort(SortSide),
}

/// What a sort orders: the trunk (the left sort box) or the deck (the
/// right one, main and extra deck alike).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortSide {
    Trunk,
    Deck,
}

#[derive(Debug, Default)]
pub struct TrunkState {
    /// The card shown in the card panel (the last one hovered).
    pub selected: Option<CardId>,
    /// The art of the shown card (`None`: standard art).
    pub selected_art: Option<String>,
    /// The shown card is a deck copy (no Related cards from there: LB and
    /// RB go back to the trunk).
    pub selected_in_deck: bool,
    /// Why the last move was refused.
    pub message: Option<String>,
    pub trunk_scroll: ScrollHandle,
    /// The main deck's grid (it scrolls over the extra deck).
    pub deck_scroll: ScrollHandle,
    /// Measures the shown card's name (it slides when too long).
    pub name_scroll: ScrollHandle,
    /// When the shown card came up, for its name to start still.
    pub shown_since: Option<duel_core::plat::time::Instant>,
    /// The shown card's text (the right stick scrolls it).
    pub desc_scroll: ScrollHandle,
    /// The trunk's order.
    pub sort: SortBy,
    /// The deck's order (main and extra deck).
    pub deck_sort: SortBy,
    /// The filters in force (a pick takes effect at once).
    pub filter: TrunkFilter,
    /// The controller's highlight is on the filter buttons.
    pub filter_bar: bool,
    /// The filter button the controller was last on, to come back to it.
    pub bar_focus: usize,
    pub popup: Option<Popup>,
    pub sort_scroll: ScrollHandle,
    /// The deck section the highlight was last in ("deck" or "extra"), for
    /// RB to go back to; `None` is the main deck.
    pub deck_group: Option<&'static str>,
    /// The card detail open over the screen (Select, or a right-click).
    pub zoom: Option<Zoom>,
    /// The Related slideout (LB), over the trunk column.
    pub related: Option<super::related::Related>,
}

/// One card the detail steps through: its art (`None`: standard) and the
/// key of the tile it was opened from, for the highlight to go back to.
#[derive(Debug, Clone, PartialEq)]
pub struct ZoomCard {
    pub id: CardId,
    pub art: Option<String>,
    pub key: ElementId,
}

/// The card detail: the cards it steps through (the trunk's tiles as
/// shown, or one per card in a deck section) and the one shown.
#[derive(Debug)]
pub struct Zoom {
    pub cards: Vec<ZoomCard>,
    pub at: usize,
    pub text_scroll: ScrollHandle,
    pub sigil_scroll: ScrollHandle,
}

impl Zoom {
    pub fn new(cards: Vec<ZoomCard>, at: usize) -> Self {
        let at = at.min(cards.len().saturating_sub(1));
        Self { cards, at, text_scroll: ScrollHandle::new(), sigil_scroll: ScrollHandle::new() }
    }

    pub fn card(&self) -> Option<&ZoomCard> {
        self.cards.get(self.at)
    }

    /// To the previous (`d` < 0) or next card, round the list's ends.
    pub fn step(&mut self, d: i32) {
        let n = self.cards.len() as i64;
        if n == 0 {
            return;
        }
        self.at = (self.at as i64 + d as i64).rem_euclid(n) as usize;
        self.text_scroll.set_offset(point(px(0.0), px(0.0)));
        self.sigil_scroll.set_offset(point(px(0.0), px(0.0)));
    }
}

impl TrunkState {
    /// A trunk screen with the sorts and filters kept from the last visit.
    pub fn new(sort: SortBy, deck_sort: SortBy, filter: TrunkFilter) -> Self {
        Self { sort, deck_sort, filter, ..Self::default() }
    }

    /// The side Y sorts: the deck while the shown card is a deck copy (the
    /// highlight or the mouse is on the deck), else the trunk.
    pub fn sort_side(&self) -> SortSide {
        if self.selected_in_deck { SortSide::Deck } else { SortSide::Trunk }
    }

    pub fn sort_of(&self, side: SortSide) -> SortBy {
        match side {
            SortSide::Trunk => self.sort,
            SortSide::Deck => self.deck_sort,
        }
    }

    /// X: to the filter buttons, or back to the cards.
    pub fn toggle_filter_bar(&mut self) {
        self.filter_bar = !self.filter_bar;
        self.popup = None;
    }

    /// B on the filter buttons: back to the cards.
    pub fn leave_filter_bar(&mut self) {
        self.filter_bar = false;
        self.popup = None;
    }

    /// Order `side` by `sort`, back to its top.
    pub fn set_sort(&mut self, side: SortSide, sort: SortBy) {
        let (by, scroll) = match side {
            SortSide::Trunk => (&mut self.sort, &self.trunk_scroll),
            SortSide::Deck => (&mut self.deck_sort, &self.deck_scroll),
        };
        *by = sort;
        scroll.set_offset(point(px(0.0), px(0.0)));
    }

    pub(crate) fn toggle_popup(&mut self, p: Popup) {
        self.popup = if self.popup == Some(p) { None } else { Some(p) };
    }

    /// Change the filters, back to the top of the trunk.
    pub(crate) fn set_filter(&mut self, f: impl FnOnce(&mut TrunkFilter)) {
        f(&mut self.filter);
        self.trunk_scroll.set_offset(point(px(0.0), px(0.0)));
    }
}

/// One trunk tile: a card, its art (`None`: standard) and the copies of
/// that art in the trunk (0: every copy is in the deck; the tile keeps its
/// place as a ghost).
pub type TrunkEntry = (CardId, Option<String>, u32);

/// The trunk's tiles, unsorted: one per card, or one per art when copies
/// of a card have different art.
pub fn trunk_entries(save: &SaveData) -> Vec<TrunkEntry> {
    let ids: BTreeSet<CardId> = save.trunk.keys().chain(&save.deck).chain(&save.extra).copied().collect();
    let mut out = Vec::new();
    for id in ids {
        let trunk = save.trunk_arts(id);
        let mut arts: Vec<Option<String>> = trunk.iter().map(|(a, _)| a.clone()).collect();
        for (a, _) in save.deck_arts_of(id) {
            if !arts.contains(&a) {
                arts.push(a);
            }
        }
        arts.sort();
        for art in arts {
            let n = trunk.iter().find(|(a, _)| *a == art).map_or(0, |(_, n)| *n);
            out.push((id, art, n));
        }
    }
    out
}

/// Move one copy of `id` with art `art` into the deck, or say why not.
pub(crate) fn add(this: &mut AppView, id: CardId, art: Option<String>) {
    let Some(db) = this.db.clone() else { return };
    let mut text = None;
    if let Some((t, save)) = this.trunk_mut() {
        t.selected = Some(id);
        t.message = None;
        // Refused (the copy limit, a full deck): said in a toast.
        if let Err(e) = save.add_to_deck_as(&db, id, art.as_deref()) {
            text = Some(match e {
                DeckError::TooManyCopies => match (save.copy_limit(), db.get(db.name_key(id))) {
                    (Some(n), Some(c)) => format!("Your deck can hold only {n} {} named \"{}\".", if n == 1 { "card" } else { "cards" }, c.name),
                    _ => sentence(&e.to_string()),
                },
                e => sentence(&e.to_string()),
            });
        }
        t.selected_art = art;
    }
    if let Some(text) = text {
        this.toast(ToastKind::Warn, text);
    }
}

/// An error's text as a sentence: capital first, full stop at the end.
fn sentence(s: &str) -> String {
    let mut c = s.chars();
    let mut out: String = c.next().map(|f| f.to_uppercase().chain(c).collect()).unwrap_or_default();
    if !out.ends_with('.') {
        out.push('.');
    }
    out
}

/// Move one copy of `id` with art `art` back to the trunk.
pub(crate) fn remove(this: &mut AppView, id: CardId, art: Option<String>) {
    if let Some((t, save)) = this.trunk_mut() {
        t.selected = Some(id);
        t.message = save.remove_from_deck_as(id, art.as_deref()).err().map(|e| e.to_string());
        t.selected_art = art;
    }
}

/// Show `id` with art `art` in the card panel (on hover).
pub(crate) fn select(this: &mut AppView, id: CardId, art: Option<&str>) -> bool {
    match this.trunk_mut() {
        Some((t, _)) if t.selected != Some(id) || t.selected_art.as_deref() != art => {
            t.selected = Some(id);
            t.selected_art = art.map(str::to_string);
            t.message = None;
            t.shown_since = Some(duel_core::plat::time::Instant::now());
            t.desc_scroll.set_offset(point(px(0.0), px(0.0)));
            true
        }
        _ => false,
    }
}

/// [`select`] a card of the trunk grid (`in_deck`: false) or the deck.
pub(crate) fn select_in(this: &mut AppView, id: CardId, art: Option<&str>, in_deck: bool) -> bool {
    let moved = this.trunk_mut().is_some_and(|(t, _)| std::mem::replace(&mut t.selected_in_deck, in_deck) != in_deck);
    select(this, id, art) || moved
}

/// Change the trunk screen's state.
pub(crate) fn with_trunk(this: &mut AppView, f: impl FnOnce(&mut TrunkState)) {
    if let Some((t, _)) = this.trunk_mut() {
        f(t);
    }
}

/// Picking or unpicking `key` in `kind`.
pub(crate) fn toggle_pick(this: &mut AppView, kind: FilterKind, key: &str) {
    with_trunk(this, |t| {
        t.set_filter(|f| {
            let picks = &mut f.picks[kind.index()];
            if !picks.remove(key) {
                picks.insert(key.to_string());
            }
        })
    });
}

/// A card in the deck and its art (`None`: standard).
pub(crate) type DeckCopy = (CardId, Option<String>);

/// Every copy in `ids`, ordered by `by` (copies of a card together).
/// `rogue`: the Rogue data, so Attack and Defense count the open run's
/// sigils.
pub(crate) fn deck_copies(save: &SaveData, db: &CardDb, rogue: Option<&RogueData>, by: SortBy, ids: &[CardId]) -> Vec<DeckCopy> {
    deck_rows(save, db, rogue, by, ids).into_iter().flat_map(|(id, art, n)| std::iter::repeat_n((id, art), n)).collect()
}

/// `ids` by card and art, ordered by `by`, with the copies counted.
fn deck_rows(save: &SaveData, db: &CardDb, rogue: Option<&RogueData>, by: SortBy, ids: &[CardId]) -> Vec<(CardId, Option<String>, usize)> {
    let mut seen = BTreeSet::new();
    let mut out = Vec::new();
    for &id in ids {
        if !seen.insert(id) {
            continue;
        }
        let copies = ids.iter().filter(|&&c| c == id).count();
        let mut placed = 0;
        for (art, n) in save.deck_arts_of(id) {
            out.push((id, art, n));
            placed += n;
        }
        if copies > placed {
            out.push((id, None, copies - placed));
        }
    }
    out.sort_by_cached_key(|(id, art, _)| (sort_key_by(by, db, *id, save.acquired(*id), sigil_bonus(save, db, rogue, *id)), art.clone()));
    out
}

/// Open the card detail on `key`'s card, stepping through `group`'s cards
/// ("trunk", "deck" or "extra"). A deck lists each card once, so another
/// copy's tile finds its card by the shown card. Nothing if neither is
/// among them.
pub(crate) fn open_zoom(this: &mut AppView, group: &str, key: &ElementId) -> bool {
    let Some(db) = this.db.clone() else { return false };
    let data = this.rogue_data().ok();
    let Some((t, save)) = this.trunk_mut() else { return false };
    let cards = super::zoom::zoom_cards(t, save, &db, data.as_deref(), group);
    let (id, art) = (t.selected, t.selected_art.clone());
    let at = cards.iter().position(|c| &c.key == key).or_else(|| cards.iter().position(|c| Some(c.id) == id && c.art == art));
    let Some(at) = at else { return false };
    let card = cards[at].clone();
    t.popup = None;
    t.filter_bar = false;
    t.zoom = Some(Zoom::new(cards, at));
    select(this, card.id, card.art.as_deref());
    true
}

/// Open the card detail on the shown card (the info panel's), stepping
/// through the trunk's tiles.
pub(crate) fn open_zoom_on_selected(this: &mut AppView) -> bool {
    let Some(db) = this.db.clone() else { return false };
    let data = this.rogue_data().ok();
    let Some((t, save)) = this.trunk_mut() else { return false };
    let Some(id) = t.selected else { return false };
    let art = t.selected_art.clone();
    let cards = super::zoom::zoom_cards(t, save, &db, data.as_deref(), "trunk");
    let at = cards.iter().position(|c| c.id == id && c.art == art).or_else(|| cards.iter().position(|c| c.id == id));
    let Some(at) = at else { return false };
    t.popup = None;
    t.filter_bar = false;
    t.zoom = Some(Zoom::new(cards, at));
    true
}

/// Step the open card detail; the info panel follows.
pub(crate) fn step_zoom(this: &mut AppView, d: i32) {
    let Some((t, _)) = this.trunk_mut() else { return };
    let Some(z) = t.zoom.as_mut() else { return };
    z.step(d);
    if let Some(c) = z.card().cloned() {
        select(this, c.id, c.art.as_deref());
    }
}

/// LB: the Related slideout for the shown card, the highlight on its first
/// card (the owned list, or the other when you own none). Nothing for a
/// card with no relations.
pub(crate) fn open_related(this: &mut AppView, from: Option<ElementId>) -> bool {
    use super::related::{Related, first_key};
    let Some(db) = this.db.clone() else { return false };
    let Some((t, save)) = this.trunk_mut() else { return false };
    let Some(card) = t.selected else { return false };
    let first = first_key(&db, save, card, true).map(|k| (true, k)).or_else(|| first_key(&db, save, card, false).map(|k| (false, k)));
    let Some((owned, first)) = first else {
        t.message = Some("No related cards.".into());
        return false;
    };
    t.popup = None;
    t.filter_bar = false;
    t.related = Some(Related::new(card, from, owned));
    this.pending_focus = Some(first);
    true
}

/// B or LB: slide the Related panel away, the highlight back to the card
/// it was opened on (and that card shown).
pub(crate) fn close_related(this: &mut AppView) {
    let Some((t, _)) = this.trunk_mut() else { return };
    let Some(r) = t.related.as_mut().filter(|r| !r.is_closing()) else { return };
    r.closing = Some(duel_core::plat::time::Instant::now());
    let (card, from) = (r.card, r.from.clone());
    t.selected = Some(card);
    t.selected_art = None;
    t.message = None;
    this.pending_focus = from;
}

/// X: owned cards or the others, the highlight on the list's first.
pub(crate) fn flip_related(this: &mut AppView) {
    let Some(db) = this.db.clone() else { return };
    let Some((t, save)) = this.trunk_mut() else { return };
    let Some(r) = t.related.as_mut().filter(|r| !r.is_closing()) else { return };
    r.flip();
    let first = super::related::first_key(&db, save, r.card, r.owned);
    this.pending_focus = first;
}

/// Close the card detail, the highlight going to the card it was on.
pub(crate) fn close_zoom(this: &mut AppView) {
    let Some((t, _)) = this.trunk_mut() else { return };
    let Some(z) = t.zoom.take() else { return };
    if let Some(c) = z.card() {
        this.pending_focus = Some(c.key.clone());
    }
}
