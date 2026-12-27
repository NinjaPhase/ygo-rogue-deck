//! A booster pack's cards in a window over the shop (Check): every card the
//! pack can hold, one of each, the card pointed at shown in an info panel
//! at the left (as the Trunk's). Rogue Mode's shop and Story Mode's card
//! shop both open it; each keeps a [`PackView`] and says which set it
//! shows. B (or a click outside) closes it.

use std::path::Path;

use duel_core::card::CardSet;
use duel_core::{CardDb, CardId, Rarity};
use gpui_kit::*;
use gpui_kit::base::{h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use crate::scale::px;

use crate::app::{AppView, Screen};
use crate::gamepad::PadButton;
use crate::paths::card_art_path;
use crate::screens::trunk::{SortBy, sort_key_by};
use crate::theme;
use crate::widgets::card_container::{self, card_container};
use crate::widgets::card_detail;
use crate::widgets::card_info::stats_beside;
use crate::widgets::card_size;
use crate::widgets::cy::{self, Btn};
use crate::widgets::marquee::marquee;
use crate::widgets::modal::modal_shell;
use crate::widgets::nav::{self, Target};

const PACK_COLS: usize = 8;
const PACK_ROWS: usize = 4;
const PACK_TILE: f32 = card_size::MD;
const PACK_GRID_GAP: f32 = 10.0;
const PACK_ROW_GAP: f32 = 12.0;
/// The info panel (left): the card pointed at.
const PACK_INFO_W: f32 = 300.0;
const CARD_ART_W: f32 = 104.0;
const SORT_BOX_H: f32 = 36.0;
const PACK_SORT_W: f32 = 230.0;

/// The pack window's order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PackSort {
    Rarity,
    Trunk(SortBy),
}

impl PackSort {
    /// Rarity, then the Trunk's sorts (but Newest: a pack's cards weren't
    /// received).
    pub fn all() -> Vec<PackSort> {
        std::iter::once(PackSort::Rarity).chain(SortBy::ALL.into_iter().filter(|&s| s != SortBy::Newest).map(PackSort::Trunk)).collect()
    }

    pub fn label(self) -> &'static str {
        match self {
            PackSort::Rarity => "Rarity",
            PackSort::Trunk(s) => s.label(),
        }
    }

    /// The next sort, round in a circle (Y on a controller).
    pub fn next(self) -> Self {
        let all = Self::all();
        let i = all.iter().position(|&s| s == self).unwrap_or(0);
        all[(i + 1) % all.len()]
    }
}

/// The pack window's state: the card shown in its info panel (and since
/// when, for its name's marquee), the list's, the text's and the name's
/// scrolls, and its order (Rarity first; Y steps on) with whether its list
/// of sorts is open.
pub struct PackView {
    pub card: Option<(CardId, Rarity)>,
    pub since: Option<duel_core::plat::time::Instant>,
    pub scroll: ScrollHandle,
    pub text: ScrollHandle,
    pub name: ScrollHandle,
    pub sort: PackSort,
    pub sort_open: bool,
}

impl Default for PackView {
    fn default() -> Self {
        Self {
            card: None,
            since: None,
            scroll: ScrollHandle::new(),
            text: ScrollHandle::new(),
            name: ScrollHandle::new(),
            sort: PackSort::Rarity,
            sort_open: false,
        }
    }
}

impl PackView {
    /// Opening it on a pack: no card shown yet, the list at its top (the
    /// sort is kept).
    pub fn reset(&mut self) {
        self.card = None;
        self.sort_open = false;
        self.scroll.set_offset(point(px(0.0), px(0.0)));
    }

    /// The order `by`, its list closed, the cards back at the top.
    pub fn set_sort(&mut self, by: PackSort) {
        self.sort = by;
        self.sort_open = false;
        self.scroll.set_offset(point(px(0.0), px(0.0)));
    }

    /// The info panel shows `card`.
    pub fn show(&mut self, card: (CardId, Rarity)) {
        if self.card.map(|c| c.0) != Some(card.0) {
            self.card = Some(card);
            self.since = Some(duel_core::plat::time::Instant::now());
            self.text.set_offset(point(px(0.0), px(0.0)));
            self.name.set_offset(point(px(0.0), px(0.0)));
        }
    }
}

/// The pack window open on the screen shown, if any: Rogue Mode's shop's
/// or the card shop's.
pub fn open_mut(this: &mut AppView) -> Option<&mut PackView> {
    match &mut this.screen {
        Screen::Rogue(r) if r.in_shop && r.pack_view.is_some() => Some(&mut r.pack),
        Screen::Shop(s) if s.pack_view.is_some() => Some(&mut s.pack),
        _ => None,
    }
}

/// Close the pack window open, back on its pack.
pub fn close(this: &mut AppView) {
    match &this.screen {
        Screen::Rogue(_) => crate::screens::rogue::actions::close_pack_view(this),
        Screen::Shop(_) => crate::screens::shop::close_pack_view(this),
        _ => {}
    }
}

/// The open pack window's order: `by`.
pub fn set_sort(this: &mut AppView, by: PackSort) {
    if let Some(v) = open_mut(this) {
        v.set_sort(by);
    }
}

fn show_card(this: &mut AppView, card: (CardId, Rarity)) {
    if let Some(v) = open_mut(this) {
        v.show(card);
    }
}

/// The sort box (as the Trunk's): the order shown, Y at its end; a click
/// opens the list of sorts under it.
fn sort_box(view: &PackView, glyphs: &Path, cx: &mut Context<AppView>) -> Div {
    let open = view.sort_open;
    let y = nav::glyph(glyphs, cx.global::<nav::PadNav>(), PadButton::Y).into_any_element();
    let select = cy::select_box("pack-sort", "swap_vert", "Sort", view.sort.label(), y, open)
        .w(px(PACK_SORT_W))
        .h(px(SORT_BOX_H))
        .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
            if let Some(v) = open_mut(this) {
                v.sort_open = !v.sort_open;
            }
            cx.notify();
        }));
    let list = open.then(|| {
        let items: Vec<_> = PackSort::all()
            .into_iter()
            .enumerate()
            .map(|(i, by)| {
                let current = by == view.sort;
                let id: ElementId = ("pack-sort-opt", i).into();
                let row = h_flex()
                    .id(id.clone())
                    .h(px(28.0))
                    .px_3()
                    .gap_2()
                    .items_center()
                    .cursor_pointer()
                    .text_size(px(13.0))
                    .font_family(theme::DISPLAY)
                    .when(current, |d| d.text_color(theme::cy()).font_weight(FontWeight::EXTRA_BOLD))
                    .child(div().flex_none().w(px(16.0)).flex().items_center().justify_center().children(current.then(|| cy::ico("check", 16.0))))
                    .child(by.label());
                nav::tile(Target::new(id).layer(2).primary_if(current), row, cx, Some(Box::new(move |this, _, _| set_sort(this, by))))
            })
            .collect();
        // Drawn over the card list (deferred), as the Trunk's sort list.
        deferred(div().absolute().top(px(SORT_BOX_H + 4.0)).right_0().child(cy::popover().w(px(PACK_SORT_W)).p(px(8.0)).occlude().child(v_flex().gap_1().children(items)))).with_priority(1)
    });
    div().relative().flex_none().child(select).children(list)
}

/// The window on `set`'s cards, the rarest first by default.
pub fn modal(view: &PackView, set: &CardSet, db: &CardDb, img_dir: &Path, glyphs: &Path, cx: &mut Context<AppView>) -> Stateful<Div> {
    let mut cards: Vec<(CardId, Rarity)> = set.cards.clone();
    // One of each card (its rarest print).
    cards.sort_by_key(|&(id, r)| (id, std::cmp::Reverse(r)));
    cards.dedup_by_key(|c| c.0);
    // The order picked in the sort box: the rarest first (then the Trunk's
    // Card Type order), or one of the Trunk's sorts.
    match view.sort {
        PackSort::Rarity => cards.sort_by_key(|&(id, r)| (std::cmp::Reverse(r), sort_key_by(SortBy::CardType, db, id, 0, (0, 0)))),
        PackSort::Trunk(by) => cards.sort_by_key(|&(id, _)| sort_key_by(by, db, id, 0, (0, 0))),
    }
    let shown = view.card.or_else(|| cards.first().copied());

    // The left: the card pointed at, as the Trunk's card panel.
    let info = shown.and_then(|(id, rarity)| Some((id, rarity, db.get(id)?))).map(|(id, rarity, c)| {
        let name = c.name.clone();
        v_flex()
            .w(px(PACK_INFO_W))
            .flex_none()
            .h_full()
            .gap(px(10.0))
            .child(div().w_full().min_w_0().flex_none().child(marquee("pack-card-name", &view.name, view.since, move || cy::title(&name, 18.0))))
            .child(h_flex().flex_none().gap(px(14.0)).items_start().child(card_detail::framed(card_art_path(img_dir, id, set.art(id)), CARD_ART_W)).child(stats_beside(c, None)))
            .child(div().flex_none().child(card_detail::rarity_tag(rarity, true).w_full()))
            .child(card_detail::text_box("pack-card-text", c.text.clone(), theme::fg(), 13.0, &view.text))
    });

    // The right: the cards. Only the rows in view (and one each side) show
    // their faces, so those are drawn first (a face is drawn the first
    // time it is shown: ~100 ms on the Deck); the rest as they scroll in.
    let stride = PACK_TILE * card_detail::CARD_RATIO + PACK_ROW_GAP;
    let top_row = (-crate::scale::design(view.scroll.offset().y) / stride).floor().max(0.0) as usize;
    let near = top_row.saturating_sub(1)..=top_row + PACK_ROWS + 1;
    let tiles: Vec<AnyElement> = cards
        .iter()
        .enumerate()
        .map(|(k, &(id, rarity))| {
            let key = ElementId::from(("pack-card", k));
            let lit = shown.is_some_and(|s| s.0 == id);
            let face = near.contains(&(k / PACK_COLS)).then(|| card_detail::card_image(card_art_path(img_dir, id, set.art(id)), PACK_TILE - 2.0));
            let pic = div()
                .id(key.clone())
                .relative()
                .flex_none()
                .w(px(PACK_TILE))
                .h(px(PACK_TILE * card_detail::CARD_RATIO))
                .border_1()
                .border_color(if lit { theme::cy() } else { theme::cya(0.25) })
                .children(face)
                // Its rarity's badge off the top-right corner, as the pack
                // opening's ("SR"); none for a Common.
                .children(crate::screens::pack_fx::badge(rarity).map(|text| crate::screens::pack_open::badge(text, rarity, 0.8).absolute().top(px(-7.0)).right(px(-7.0))));
            let target = Target::new(key).layer(1).primary_if(k == 0).scroll(&view.scroll).focus_on_hover().on_focus(move |this, _, _| {
                show_card(this, (id, rarity));
            });
            nav::tile(target, pic, cx, None).into_any_element()
        })
        .collect();
    let mut rows: Vec<AnyElement> = Vec::new();
    let mut it = tiles.into_iter().peekable();
    while it.peek().is_some() {
        rows.push(h_flex().flex_none().gap(px(PACK_GRID_GAP)).children(it.by_ref().take(PACK_COLS)).into_any_element());
    }
    let grid_w = PACK_COLS as f32 * PACK_TILE + (PACK_COLS - 1) as f32 * PACK_GRID_GAP + card_container::OUTER_W + 4.0;
    let list_h = card_container::rows_h(PACK_ROWS, PACK_TILE, PACK_ROW_GAP);
    let list = card_container("pack-list", &view.scroll, list_h, v_flex().gap(px(PACK_ROW_GAP)).children(rows));
    let sort = sort_box(view, glyphs, cx);

    let pad = cx.global::<nav::PadNav>();
    let close_glyph = nav::glyph(glyphs, pad, PadButton::B);
    // Close (B on a controller, which closes it anyway: the button is the
    // mouse's, never highlighted).
    let close_btn = nav::button(
        Target::new("pack-close").layer(1).mouse_only(),
        Btn::new("pack-close").icon("close").label("Close").child(h_flex().ml(px(8.0)).child(close_glyph)),
        false,
        cx,
        |this, _, _| close(this),
    );
    let head = h_flex()
        .gap_2()
        .items_center()
        .child(cy::ico("inventory_2", 18.0).text_color(theme::cy()))
        .child(cy::label("Booster pack"))
        .child(div().min_w_0().font_weight(FontWeight::BOLD).text_color(theme::fg()).truncate().child(format!("{} · {} cards", set.name, cards.len())))
        .child(div().flex_1())
        .child(close_btn);
    let right = v_flex().w(px(grid_w)).flex_none().gap(px(12.0)).child(head).child(h_flex().justify_end().child(sort)).child(list);
    let body = h_flex().size_full().px(px(26.0)).py(px(22.0)).gap(px(24.0)).items_start().children(info).child(right);
    let w = 26.0 * 2.0 + PACK_INFO_W + 24.0 + grid_w;
    let h = 22.0 * 2.0 + 28.0 + 12.0 + SORT_BOX_H + 12.0 + list_h;
    modal_shell("pack-view", w, h, 22.0, body, cx, |this, _, _| close(this))
}
