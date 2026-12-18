//! The run's shop: cards, packs and sigils for coins.

use std::path::PathBuf;

use duel_core::rogue::{self, RogueData, RogueRun, ShopOffer, SigilDef};
use duel_core::{CardDb, SaveData};
use gpui_kit::*;
use crate::scale::px;
use gpui_kit::base::{h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;

use crate::app::AppView;
use crate::gamepad::PadButton;
use crate::paths::{Paths, card_art_path};
use crate::widgets::card_tile::card_tile;
use crate::theme;
use crate::widgets::card_detail::{self, PACK_RATIO};
use crate::widgets::cy::{self, Btn};
use crate::widgets::card_info::{stat_line, stats_beside};
use crate::widgets::card_container::{self, card_container};
use crate::widgets::card_size;
use crate::widgets::marquee::marquee;
use crate::widgets::modal::modal_shell;
use crate::widgets::nav::{self, Action, Target};
use super::actions::reroll;
use super::actions::{buy_card, buy_deck, buy_pack, buy_sigil, close_pack_view, hover, hover_on, leave_shop, open_pack_view, set_pack_sort, show_pack_card};
use super::sigils::sigil_icon;
use super::{fusions, PackSort, RogueState, ShopItem};
use crate::screens::trunk::{SortBy, sort_key_by};

/// A card for sale's width (the mockup's `--cw`), and the gap between.
const SHOP_CARD_W: f32 = 84.0;
const CARD_GAP: f32 = 22.0;
/// Room in each card row: the shop shows 5, a sigil can add one more.
const CARD_SLOTS: usize = 6;
/// A pack for sale, and the gap between.
const PACK_W: f32 = 62.0;
const PACK_H: f32 = 114.0;
const PACK_GAP: f32 = 14.0;
/// Room for packs and for sigils: 3 shown, a sigil can add one more.
const PACK_SLOTS: usize = 4;
const SIGIL_SLOTS: usize = 4;
/// A sigil tile (icon and name), its icon, and the gap between.
const SIGIL_TILE_W: f32 = 92.0;
const SIGIL_TILE_H: f32 = 118.0;
const SIGIL_TILE_ICON: f32 = 54.0;
const SIGIL_GAP: f32 = 10.0;
/// The info panel at the right.
const INFO_W: f32 = 340.0;
/// The info panel's picture: a card's width, and the pack / sigil hero.
const INFO_CARD_W: f32 = crate::widgets::card_size::XL;
/// A card's picture beside its stats (the Trunk's card panel's size).
const CARD_ART_W: f32 = 104.0;
const HERO_H: f32 = 220.0;
/// The rare-slot rarities' colours, as the odds bar draws them.
const SECRET: u32 = 0xfff38a;
const ULTRA: u32 = 0xff8af0;
const RARE: u32 = 0x3156d6;

/// A row of `slots` wares `w` wide, `gap` apart: its width.
fn row_w(slots: usize, w: f32, gap: f32) -> f32 {
    slots as f32 * w + (slots - 1) as f32 * gap
}

/// What the shop's parts draw from.
struct Shop<'a> {
    state: &'a RogueState,
    save: &'a SaveData,
    db: &'a CardDb,
    data: &'a RogueData,
    dirs: &'a Paths,
    run: &'a RogueRun,
    offer: &'a ShopOffer,
    /// A pack opening or a sigil fusion is playing: no buying.
    busy: bool,
    /// The controller's button pictures, and whether to show keys instead.
    glyph_dir: PathBuf,
    keyboard: bool,
}

impl Shop<'_> {
    /// A price, gold if affordable, red if not, struck through once sold.
    fn price_line(&self, price: u32, sold: bool) -> Div {
        let color: Hsla = if sold { theme::muted() } else if self.save.can_pay(price) { rgb(theme::GOLD).into() } else { rgb(theme::RED).into() };
        let (icon, amount) = self.cost(price);
        h_flex()
            .gap_1()
            .items_center()
            .justify_center()
            .text_color(color)
            .child(cy::ico(icon, 17.0))
            .child(
                div()
                    .font_family(theme::DISPLAY)
                    .font_weight(FontWeight::BOLD)
                    .text_size(px(15.0))
                    .when(sold, |d| d.line_through())
                    .child(amount),
            )
    }

    /// A price's icon and amount: coins, or LP with Blood Toll (the heart
    /// says LP, as on the status bar).
    fn cost(&self, price: u32) -> (&'static str, String) {
        if self.run.pays_in_lp() {
            ("favorite", (price as i32 * rogue::LP_PER_COIN).to_string())
        } else {
            ("monetization_on", price.to_string())
        }
    }

    /// Whether an item costing `price` can be bought now (Cursed Restock:
    /// one from each stock).
    fn can_buy(&self, price: u32) -> bool {
        self.save.can_pay(price) && !self.run.stock_locked()
    }

    /// A controller button's picture, sized for a button's price.
    fn glyph(&self, b: PadButton) -> Div {
        div().size(px(18.0)).flex_none().child(nav::button_glyph(&self.glyph_dir, self.keyboard, b))
    }
}

pub(crate) fn shop_screen(state: &RogueState, save: &SaveData, db: &CardDb, data: &RogueData, dirs: &Paths, cx: &mut Context<AppView>) -> Div {
    let Some(run) = &save.rogue else { return div() };
    let Some(offer) = save.shop_offer() else { return div() };
    let (sony, keyboard) = {
        let n = cx.global::<nav::PadNav>();
        (n.sony, !n.glyphs())
    };
    let shop = Shop {
        state,
        save,
        db,
        data,
        dirs,
        run,
        offer,
        busy: state.opening.is_some() || state.fusion.is_some(),
        glyph_dir: dirs.glyphs.join(if sony { "ps" } else { "xbox" }),
        keyboard,
    };
    let scroll = &state.shop_scroll;
    // The guided category's row first (the mockup's themed row), then the
    // rest; with no guidance, the cards split into two rows.
    let guided = offer.guided(data);
    let own = offer.stock_len();
    let split = guided.map_or(CARD_SLOTS - 1, |(_, n)| n).min(own);
    let first_title = guided.map_or("Cards".to_string(), |(b, _)| b.name.clone());
    let second_title = if guided.is_some() { "Cards" } else { "More cards" };
    let first = card_row(&shop, 0..split, cx);
    let second = card_row(&shop, split..own, cx);
    // The sigils' cards (Toon World, Prospector's Lens...), rows of
    // [`CARD_SLOTS`].
    let extra: Vec<Div> = (own..offer.cards.len())
        .step_by(CARD_SLOTS)
        .map(|at| card_row(&shop, at..(at + CARD_SLOTS).min(offer.cards.len()), cx))
        .collect();
    let extra = (!extra.is_empty()).then(|| v_flex().gap(px(14.0)).children(extra));
    let packs = pack_shelf(&shop, cx);
    let sigils = sigil_shelf(&shop, cx);
    let info_panel = info_panel(&shop, cx);
    let header = header(&shop, cx);
    let shelf = |head: Div, row: Div| v_flex().gap(px(10.0)).child(head).child(row);

    v_flex()
        .flex_1()
        .min_h_0()
        .w_full()
        .px(px(40.0))
        .pt_3()
        .pb_3()
        .gap_3()
        .child(header)
        .child(
            h_flex()
                .flex_1()
                .min_h_0()
                .w_full()
                .items_start()
                .gap(px(28.0))
                .child(
                    v_flex()
                        .id("shop-main")
                        .flex_1()
                        .min_w_0()
                        .h_full()
                        .gap(px(14.0))
                        .overflow_y_scroll()
                        .track_scroll(scroll)
                        .child(shelf(themed_head(guided.is_some(), &first_title), first))
                        .child(shelf(cy::section_head("style", second_title), second))
                        .children(extra.map(|rows| shelf(cy::section_head("auto_awesome", "Sigil stock"), rows)))
                        .child(
                            h_flex()
                                .items_start()
                                .gap(px(40.0))
                                .child(shelf(cy::section_head("inventory_2", "Packs"), packs))
                                .child(shelf(cy::section_head("auto_awesome", "Sigils"), sigils)),
                        ),
                )
                .child(info_panel),
        )
}

/// The first row's heading: the guided category in magenta with a star,
/// as the mockup's themed row; else a plain one.
fn themed_head(guided: bool, title: &str) -> Div {
    if guided {
        cy::section_head("star", title).text_color(theme::mg())
    } else {
        cy::section_head("style", title)
    }
}

/// Cards `range` of the offer in a row with room for [`CARD_SLOTS`], each
/// with its rarity and price.
fn card_row(shop: &Shop, range: std::ops::Range<usize>, cx: &mut Context<AppView>) -> Div {
    let Shop { state, db, offer, run, data, .. } = *shop;
    let scroll = &state.shop_scroll;
    let img_dir = &shop.dirs.img;
    let wares = offer.cards.iter().enumerate().skip(range.start).take(range.len().min(CARD_SLOTS)).map(|(i, &(id, rarity, sold))| {
        let price = run.card_cost(data, rarity);
        let can = !sold && shop.can_buy(price);
        let shown = state.hovered == Some(ShopItem::Card(i));
        let path = card_art_path(img_dir, id, offer.card_art(db, i));
        // The sigil that stocked it, as a badge in the corner.
        let badge = offer.card_sigil(i).and_then(|s| shop.data.sigil(s)).map(|s| {
            div()
                .absolute()
                .top(px(-8.0))
                .right(px(-8.0))
                .size(px(26.0))
                .flex()
                .items_center()
                .justify_center()
                .bg(theme::ca(theme::DEEP, 0.9))
                .border_1()
                .border_color(theme::cya(0.6))
                .rounded_full()
                .child(sigil_icon(&shop.dirs.sigils, s, 20.0))
        });
        let tile = hover_on(card_tile(("shop-card", i), path, SHOP_CARD_W, None, shown, false), ShopItem::Card(i), cx)
            .when(shown, |d| d.shadow(cy::halo(theme::cya(0.6), 18.0)))
            .when(sold, |d| {
                // Greyed right down, stamped SOLD.
                d.child(div().absolute().inset_0().bg(hsla(0.0, 0.0, 0.0, 0.65)))
                    .child(div().absolute().inset_0().flex().items_center().justify_center().child(sold_stamp()))
            });
        let tile = if can { tile } else { tile.cursor_not_allowed() };
        let target = Target::new(("shop-card", i)).primary_if(i == 0).scroll(scroll).on_focus(move |this, _, _| {
            hover(this, ShopItem::Card(i));
        });
        let on: Option<Action> = can.then(|| Box::new(move |this: &mut AppView, _: &mut Window, _: &mut Context<AppView>| buy_card(this, i)) as _);
        let tile = nav::tile(target, tile, cx, on);
        v_flex()
            .w(px(SHOP_CARD_W))
            .flex_none()
            .gap(px(5.0))
            .items_center()
            .child(div().relative().child(tile).children(badge))
            .child(card_detail::rarity_tag(rarity, false))
            .child(shop.price_line(price, sold))
    });
    h_flex().w(px(row_w(CARD_SLOTS, SHOP_CARD_W, CARD_GAP))).flex_none().gap(px(CARD_GAP)).children(wares.collect::<Vec<_>>())
}

/// The packs for sale (and the deck), with room for [`PACK_SLOTS`] or as
/// many as there are.
fn pack_shelf(shop: &Shop, cx: &mut Context<AppView>) -> Div {
    let Shop { state, db, offer, busy, run, data, .. } = *shop;
    let scroll = &state.shop_scroll;
    let pack_dir = &shop.dirs.packs;
    let price = run.pack_cost(data);
    let slots = PACK_SLOTS.max(offer.packs.len() + offer.deck.is_some() as usize);
    let wares = offer.packs.iter().enumerate().map(|(i, &sold)| {
        let code = offer.pack_set(i);
        let pack_img = db.set(code).map(|s| pack_dir.join(&s.pack_image));
        let can = !sold && shop.can_buy(price) && !busy;
        let shown = state.hovered == Some(ShopItem::Pack(i));
        let pic = div()
            .id(("shop-pack", i))
            .relative()
            .w(px(PACK_W))
            .h(px(PACK_H))
            .children(pack_img.map(|p| img(p).size_full().object_fit(ObjectFit::Contain).when(sold, |d| d.opacity(0.3))))
            .when(shown, |d| d.child(cy::ticks(theme::cy(), 12.0, [-6.0, -6.0, -6.0, -6.0])))
            .when(sold, |d| d.child(div().absolute().inset_0().flex().items_center().justify_center().child(sold_stamp_sized(10.0))));
        let pic = if can { pic.cursor_pointer() } else { pic.cursor_not_allowed() };
        let pic = hover_on(pic, ShopItem::Pack(i), cx);
        let on: Option<Action> = can.then(|| Box::new(move |this: &mut AppView, w: &mut Window, cx: &mut Context<AppView>| buy_pack(this, i, w, cx)) as _);
        let target = Target::new(("shop-pack", i)).scroll(scroll).on_focus(move |this, _, _| {
            hover(this, ShopItem::Pack(i));
        });
        v_flex().w(px(PACK_W)).flex_none().gap(px(8.0)).items_center().child(nav::tile(target, pic, cx, on)).child(shop.price_line(price, sold))
    });
    h_flex()
        .w(px(row_w(slots, PACK_W, PACK_GAP)))
        .flex_none()
        .gap(px(PACK_GAP))
        .children(wares.collect::<Vec<_>>())
        .children(deck_ware(shop, cx))
}

/// A Starter or Structure Deck's cover: its rarest card.
fn deck_cover(set: &duel_core::card::CardSet) -> Option<duel_core::CardId> {
    set.cards.iter().max_by_key(|&&(_, r)| r).map(|&(id, _)| id)
}

/// The Starter or Structure Deck for sale (Structured Approach), after
/// the packs: its cover card, tagged DECK.
fn deck_ware(shop: &Shop, cx: &mut Context<AppView>) -> Option<Div> {
    let Shop { state, db, offer, busy, run, data, .. } = *shop;
    let (code, sold) = offer.deck.clone()?;
    let set = db.set(&code)?;
    let cover = deck_cover(set)?;
    let price = run.deck_cost(data);
    let can = !sold && !busy && shop.can_buy(price);
    let shown = state.hovered == Some(ShopItem::Deck);
    let pic = div()
        .id("shop-deck")
        .relative()
        .w(px(PACK_W))
        .h(px(PACK_H))
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(4.0))
        .child(card_detail::card_image(card_art_path(&shop.dirs.img, cover, set.art(cover)), PACK_W).when(sold, |d| d.opacity(0.3)))
        .child(kind_bar("Deck", theme::c(theme::LIME)))
        .when(shown, |d| d.child(cy::ticks(theme::cy(), 12.0, [-6.0, -6.0, -6.0, -6.0])))
        .when(sold, |d| d.child(div().absolute().inset_0().flex().items_center().justify_center().child(sold_stamp_sized(10.0))));
    let pic = if can { pic.cursor_pointer() } else { pic.cursor_not_allowed() };
    let pic = hover_on(pic, ShopItem::Deck, cx);
    let on: Option<Action> = can.then(|| Box::new(move |this: &mut AppView, _: &mut Window, _: &mut Context<AppView>| buy_deck(this)) as _);
    let target = Target::new("shop-deck").scroll(&state.shop_scroll).on_focus(move |this, _, _| {
        hover(this, ShopItem::Deck);
    });
    Some(v_flex().w(px(PACK_W)).flex_none().gap(px(8.0)).items_center().child(nav::tile(target, pic, cx, on)).child(shop.price_line(price, sold)))
}

/// The sigils for sale, with room for [`SIGIL_SLOTS`]; one the run can't
/// take (owned, or given up to a fusion) shows as sold.
fn sigil_shelf(shop: &Shop, cx: &mut Context<AppView>) -> Div {
    let Shop { state, data, dirs, run, offer, busy, .. } = *shop;
    let scroll = &state.shop_scroll;
    let obtainable = data.obtainable(&run.sigils);
    let offered: Vec<(usize, &SigilDef, bool)> = offer
        .sigils
        .iter()
        .enumerate()
        .filter_map(|(i, (id, sold))| Some((i, data.sigil(id)?, *sold)))
        .collect();
    let row = h_flex().w(px(row_w(SIGIL_SLOTS.max(offered.len()), SIGIL_TILE_W, SIGIL_GAP))).flex_none().gap(px(SIGIL_GAP));
    if offered.is_empty() {
        return row.text_sm().text_color(theme::muted()).child("No sigils for sale.");
    }
    row.children(offered.into_iter().map(|(i, sigil, sold)| {
        // Bought already, or given up to a fusion: sold.
        let sold = sold || !obtainable.contains(&sigil.id);
        // Jar of Greed: one of them is free.
        let price = run.offer_sigil_price(data, i);
        let can = !sold && !busy && shop.can_buy(price);
        let item = ShopItem::Sigil(sigil.id.clone());
        let hot = state.hovered.as_ref() == Some(&item);
        // A chamfered tile, as the mockup's sigil wares: the icon and name.
        let tile = v_flex()
            .id(("shop-sigil", i))
            .relative()
            .w(px(SIGIL_TILE_W))
            .h(px(SIGIL_TILE_H))
            .px_2()
            .py_3()
            .gap(px(6.0))
            .items_center()
            .justify_center()
            .child(cy::plate(12.0, cy::look(cy::Kind::Normal, if hot { 1.0 } else { 0.0 }, false, false).0))
            .child(div().when(sold, |d| d.opacity(0.3)).child(sigil_icon(&dirs.sigils, sigil, SIGIL_TILE_ICON)))
            .child(cy::bold(12.0).w_full().text_center().text_color(if hot { theme::cy() } else { theme::fg() }).child(sigil.name.clone()))
            .when(hot, |d| d.child(cy::ticks(theme::cy(), 12.0, [-6.0, -6.0, -6.0, -6.0])))
            .when(sold, |d| d.child(div().absolute().inset_0().flex().items_center().justify_center().child(sold_stamp())));
        let tile = if can { tile.cursor_pointer() } else { tile.cursor_not_allowed() };
        let tile = hover_on(tile, item.clone(), cx);
        let on: Option<Action> = can.then(|| Box::new(move |this: &mut AppView, _: &mut Window, _: &mut Context<AppView>| buy_sigil(this, i)) as _);
        let target = Target::new(("shop-sigil", i)).scroll(scroll).on_focus(move |this, _, _| {
            hover(this, item.clone());
        });
        v_flex()
            .w(px(SIGIL_TILE_W))
            .flex_none()
            .gap(px(6.0))
            .items_center()
            .child(nav::tile(target, tile, cx, on))
            .child(shop.price_line(price, sold))
    }).collect::<Vec<_>>())
}

/// A full-width label bar over the info panel's name ("BOOSTER PACK",
/// "SIGIL"), as the rarity tag over a card's.
fn kind_bar(text: &str, bg: Hsla) -> Div {
    div()
        .w_full()
        .flex()
        .items_center()
        .px(px(6.0))
        .h(px(15.0))
        .bg(bg)
        .text_color(theme::c(theme::ON_LIT))
        .font_family(theme::DISPLAY)
        .font_weight(FontWeight::BOLD)
        .child(cy::spaced(&text.to_uppercase(), 9.0, 0.14))
}

/// A small spaced label ("RARE SLOT").
fn info_label(text: &str) -> Div {
    div().pt(px(6.0)).font_family(theme::DISPLAY).font_weight(FontWeight::BOLD).text_color(theme::cy()).child(cy::spaced(&text.to_uppercase(), 11.0, 0.14))
}

/// A rarity's colour in the rare-slot odds.
fn rarity_color(r: duel_core::Rarity) -> Hsla {
    match r {
        duel_core::Rarity::Secret => theme::c(SECRET),
        duel_core::Rarity::Ultra => theme::c(ULTRA),
        duel_core::Rarity::Super => theme::cy(),
        duel_core::Rarity::Rare => theme::c(RARE),
        _ => theme::muted(),
    }
}

/// What is hovered or highlighted: a card, a pack or a sigil, as the
/// mockup's inspector, with the Buy button at the bottom.
/// An item's name in the info panel: one line, sliding when it is too
/// long to fit (the marquee of the Trunk's and the duel's info panels).
fn name_line(state: &RogueState, name: &str) -> Div {
    let name = name.to_string();
    div().w_full().min_w_0().flex_none().child(marquee("shop-name", &state.name_scroll, state.name_since, move || cy::title(&name, 18.0)))
}

fn info_panel(shop: &Shop, cx: &mut Context<AppView>) -> Stateful<Div> {
    let Shop { state, save, db, data, dirs, run, offer, busy, .. } = *shop;
    let scroll = &state.shop_scroll;
    let (img_dir, pack_dir) = (&dirs.img, &dirs.packs);
    let obtainable = data.obtainable(&run.sigils);
    // A sigil's fusion tiles (made here: `buy` holds `cx` below).
    let owned: Vec<String> = run.held(data).map(|s| s.id.clone()).collect();
    let mut tiles = match &state.hovered {
        Some(ShopItem::Sigil(id)) => data.sigil(id).and_then(|s| {
            let focus = fusions::focused(state, s, data).map(|f| f.0);
            fusions::tiles(Some("shop-fusion"), s, data, &dirs.sigils, &owned, Some(&s.id), focus, fusions::TILE, true, cx)
        }),
        _ => None,
    };
    // A pack's Check: the cards it can hold (X on a controller). Made
    // here: `buy` holds `cx` below.
    let mut check = match &state.hovered {
        Some(ShopItem::Pack(i)) => {
            let i = *i;
            Some(div().w_full().flex_none().child(nav::button(
                Target::new("shop-check").scroll(scroll),
                Btn::new("shop-check").w_full().icon("visibility").label("Check").child(h_flex().ml_auto().child(shop.glyph(PadButton::X))),
                false,
                cx,
                move |this, _, _| open_pack_view(this, i),
            )))
        }
        _ => None,
    };
    let mut buy = |price: u32, can: bool, sold: bool, on: Box<dyn Fn(&mut AppView, &mut Window, &mut Context<AppView>)>| {
        let label = if sold { "Sold" } else { "Buy" };
        let price_color: Hsla = if save.can_pay(price) { rgb(theme::GOLD).into() } else { rgb(theme::RED).into() };
        let (icon, amount) = shop.cost(price);
        div().w_full().flex_none().child(nav::button(
            Target::new("shop-buy").scroll(scroll),
            Btn::new("shop-buy")
                .primary()
                .w_full()
                .icon("shopping_bag")
                .label(label)
                .child(
                    h_flex()
                        .ml_auto()
                        .gap_1()
                        .items_center()
                        .text_color(price_color)
                        .when(!sold, |d| {
                            d.child(cy::ico(icon, 16.0))
                                .child(cy::bold(14.0).child(amount))
                                .child(shop.glyph(PadButton::A).ml_1())
                        }),
                ),
            !can,
            cx,
            move |this, w, cx| on(this, w, cx),
        ))
    };
    let text = |id: &'static str, t: String| card_detail::text_box(id, t, theme::fg(), 13.0, &state.shop_text);
    let info: Option<Div> = match &state.hovered {
        Some(ShopItem::Card(i)) => {
            let i = *i;
            offer.cards.get(i).and_then(|&(id, _, _)| db.get(id).map(|c| (id, c))).map(|(id, c)| {
                let (_, rarity, sold) = offer.cards[i];
                let price = run.card_cost(data, rarity);
                let art = card_art_path(img_dir, id, offer.card_art(db, i));
                v_flex()
                    .size_full()
                    .gap(px(8.0))
                    // As the Trunk's card panel: the name, then the picture
                    // with its Level, Attribute, Type, ATK and DEF beside it.
                    .child(name_line(state, &c.name))
                    .child(h_flex().flex_none().gap(px(14.0)).items_start().child(card_detail::framed(art, CARD_ART_W)).child(stats_beside(c, None)))
                    .child(div().pt_1().flex_none().child(card_detail::rarity_tag(rarity, true).w_full()))
                    .child(text("shop-text", c.text.clone()))
                    .children(offer.card_sigil(i).and_then(|s| data.sigil(s)).map(|s| {
                        h_flex()
                            .flex_none()
                            .gap(px(6.0))
                            .items_center()
                            .text_xs()
                            .text_color(theme::cy())
                            .child(sigil_icon(&dirs.sigils, s, 18.0))
                            .child(format!("Stocked by {}", s.name))
                    }))
                    .child(div().flex_none().text_xs().text_color(theme::muted()).child(format!("You own ×{}", save.owned(id))))
                    .child(buy(price, !sold && shop.can_buy(price), sold, Box::new(move |this, _, _| buy_card(this, i))))
            })
        }
        Some(ShopItem::Pack(i)) => offer.packs.get(*i).map(|&sold| {
            let i = *i;
            let code = offer.pack_set(i);
            // As the run's packs of it are (with `packs.json`'s extra cards).
            let run_set = db.set(code).map(|s| data.packs.run_set(db, s));
            let set = run_set.as_deref();
            // As a card's (the Trunk's card panel): the name, then the pack
            // with three lines beside it, its set code and year, cards a
            // pack and cards in the set.
            let fact = |first: bool, icon: &str, what: String, n: String| {
                stat_line(first)
                    .child(cy::ico(icon, 22.0).text_color(theme::cy()))
                    .child(div().min_w_0().truncate().font_family(theme::MONO).text_size(px(12.0)).text_color(theme::muted()).child(what))
                    .child(div().flex_1())
                    .child(cy::tab_num(n, 22.0).text_color(theme::fg()))
            };
            let facts = set.map(|s| {
                v_flex()
                    .flex_1()
                    .min_w_0()
                    .gap(px(10.0))
                    .pt(px(2.0))
                    .child(fact(true, "schedule", code.to_uppercase(), s.year().map_or(String::new(), |y| y.to_string())))
                    .child(fact(false, "style", "Cards a pack".into(), data.packs.pack_size(s).to_string()))
                    .child(fact(false, "stacks", "In the set".into(), s.cards.len().to_string()))
            });
            v_flex()
                .size_full()
                .gap(px(8.0))
                .child(name_line(state, set.map_or(code, |s| s.name.as_str())))
                .child(
                    h_flex()
                        .flex_none()
                        .gap(px(14.0))
                        .items_start()
                        .children(set.map(|s| img(pack_dir.join(&s.pack_image)).flex_none().w(px(CARD_ART_W)).h(px(CARD_ART_W * PACK_RATIO)).object_fit(ObjectFit::Contain)))
                        .children(facts),
                )
                .child(div().pt_1().flex_none().child(kind_bar("Booster pack", theme::c(theme::GOLD))))
                .children(set.map(|s| {
                    // The rare slot's odds (the run's pack rules): a bar of
                    // the rarities' shares, commonest first, and their
                    // percentages.
                    let mut odds = data.packs.rare_odds(db, s, &data.shop);
                    odds.sort_by(|a, b| b.1.cmp(&a.1));
                    let total: u32 = odds.iter().map(|o| o.1).sum::<u32>().max(1);
                    let bar = h_flex().w_full().h(px(8.0)).gap(px(2.0)).children(odds.iter().map(|&(r, n)| div().h_full().flex_grow(n as f32).flex_basis(px(0.0)).bg(rarity_color(r))));
                    let labels = h_flex().w_full().justify_between().font_family(theme::DISPLAY).text_size(px(11.0)).children(odds.iter().map(|&(r, n)| {
                        h_flex()
                            .gap_1()
                            .text_color(rarity_color(r))
                            .child(r.label().split(' ').next().unwrap_or("").to_uppercase())
                            .child(cy::bold(11.0).text_color(theme::fg()).child(format!("{}%", (n as f32 * 100.0 / total as f32).round() as u32)))
                    }));
                    v_flex().gap(px(6.0)).child(info_label("Rare slot")).child(bar).child(labels)
                }))
                .children(set.map(|s| {
                    // The chase cards: the set's three rarest.
                    let mut rare: Vec<(duel_core::CardId, duel_core::Rarity)> = s.cards.clone();
                    rare.sort_by_key(|&(_, r)| std::cmp::Reverse(r));
                    v_flex().gap(px(6.0)).child(info_label("Chase cards")).child(
                        h_flex().gap(px(10.0)).children(rare.into_iter().take(3).map(|(id, _)| {
                            card_detail::card_image(card_art_path(img_dir, id, s.art(id)), 58.0)
                        })),
                    )
                }))
                .child(div().flex_1())
                .children(check.take())
                .child(buy(run.pack_cost(data), !sold && !busy && shop.can_buy(run.pack_cost(data)), sold, Box::new(move |this, w, cx| buy_pack(this, i, w, cx))))
        }),
        Some(ShopItem::Sigil(id)) => data.sigil(id).map(|sigil| {
            let at = offer.sigils.iter().position(|(s, _)| s == &sigil.id);
            let sold = offer.sigils.iter().any(|(s, sold)| s == &sigil.id && *sold) || !obtainable.contains(&sigil.id);
            let hex = div()
                .relative()
                .size(px(150.0))
                .flex()
                .items_center()
                .justify_center()
                .child(cy::hex(theme::cya(0.5).into(), theme::ca(theme::DEEP, 0.9).into(), 1.5))
                .child(sigil_icon(&dirs.sigils, sigil, 110.0));
            // The fusions it is a material of: tiles stacked in the top
            // right, beside the hero; one pointed at (or RB) shows its
            // recipe in place of the text. Lime: buying it fuses them.
            let focus = fusions::focused(state, sigil, data);
            let body = match focus {
                Some((_, f)) => {
                    let what = run.sigil_text(data, Some(db), f);
                    card_detail::text_box_with("shop-text", fusions::recipe(&dirs.sigils, data, f, &owned, Some(&sigil.id), what), theme::fg(), 13.0, &state.shop_text)
                }
                None => text("shop-text", run.as_rolled(sigil).text()),
            };
            v_flex()
                .size_full()
                .gap(px(8.0))
                .child(div().relative().h(px(HERO_H)).flex_none().flex().items_center().justify_center().child(hex).children(tiles.take().map(|t| div().absolute().top(px(10.0)).right(px(0.0)).child(t))))
                .child(div().pt_1().flex_none().child(kind_bar("Sigil", theme::c(theme::LIME))))
                .child(name_line(state, &sigil.name))
                .child(body)
                .children(at.map(|i| buy(run.offer_sigil_price(data, i), !sold && !busy && shop.can_buy(run.offer_sigil_price(data, i)), sold, Box::new(move |this, _, _| buy_sigil(this, i)))))
        }),
        Some(ShopItem::Deck) => offer.deck.clone().and_then(|(code, sold)| {
            let set = db.set(&code)?;
            let cover = deck_cover(set)?;
            let monsters = set.cards.iter().filter(|(id, _)| db.get(*id).is_some_and(|c| c.is_monster())).count();
            let fact = |icon: &str, n: usize, what: &str| {
                h_flex().gap(px(6.0)).items_center().child(cy::ico(icon, 15.0).text_color(theme::cy())).child(cy::bold(13.0).child(n.to_string())).child(what.to_string())
            };
            Some(
                v_flex()
                    .size_full()
                    .gap(px(8.0))
                    .child(div().h(px(HERO_H)).flex_none().flex().items_center().justify_center().child(card_detail::framed(card_art_path(img_dir, cover, set.art(cover)), INFO_CARD_W)))
                    .child(div().pt_1().flex_none().child(kind_bar("Starter / Structure Deck", theme::c(theme::LIME))))
                    .child(name_line(state, &set.name))
                    .child(
                        h_flex()
                            .flex_none()
                            .gap(px(18.0))
                            .font_family(theme::MONO)
                            .text_size(px(13.0))
                            .text_color(theme::muted())
                            .child(fact("style", set.cards.len(), "cards"))
                            .child(fact("pets", monsters, "monsters")),
                    )
                    .child(text("shop-text", "Every card of this deck is added to your card pool.".to_string()))
                    .child(buy(run.deck_cost(data), !sold && !busy && shop.can_buy(run.deck_cost(data)), sold, Box::new(|this, _, _| buy_deck(this)))),
            )
        }),
        None => None,
    };
    v_flex()
        .id("shop-info")
        .relative()
        .w(px(INFO_W))
        .flex_none()
        .h_full()
        .p(px(20.0))
        .child(cy::plate(cy::CUT * 1.4, cy::Paint::panel()))
        .children(info.is_none().then(|| {
            div().font_family(theme::MONO).text_sm().text_color(theme::muted()).child("Point at a card, pack or sigil to see it here.")
        }))
        .children(info)
}

/// The title, Reroll and Back, over a line.
fn header(shop: &Shop, cx: &mut Context<AppView>) -> Div {
    let Shop { state, save, offer, busy, run, data, .. } = *shop;
    let scroll = &state.shop_scroll;
    let reroll_price = run.reroll_cost(data).unwrap_or_else(|| offer.reroll_price());
    let free = run.free_rerolls();
    let (icon, amount) = if free > 0 { ("auto_awesome", format!("Free ({free})")) } else { shop.cost(reroll_price) };
    h_flex()
        .w_full()
        .flex_none()
        .gap(px(18.0))
        .items_center()
        .pb(px(6.0))
        .border_b_1()
        .border_color(theme::cya(0.38))
        .child(cy::ico("storefront", 32.0).text_color(theme::cy()))
        .child(cy::glow(|| cy::title("Shop", 30.0), theme::cy().opacity(0.6)))
        .child(cy::kicker("Buy cards, packs and sigils"))
        .child(div().flex_1())
        .child(nav::button(
            Target::new("shop-reroll").scroll(scroll),
            Btn::new("shop-reroll").icon("refresh").label("Reroll").child(
                h_flex()
                    .ml_2()
                    .gap_1()
                    .items_center()
                    .text_color(if save.can_pay(reroll_price) { theme::c(theme::GOLD) } else { theme::c(theme::RED) })
                    .child(cy::ico(icon, 16.0))
                    .child(cy::bold(14.0).child(amount))
                    .child(shop.glyph(PadButton::Y).ml_1()),
            ),
            busy || !save.can_pay(reroll_price),
            cx,
            |this, _, _| reroll(this),
        ))
        .child(nav::button(
            Target::new("shop-back").scroll(scroll),
            Btn::new("shop-back").icon("arrow_back").label("Back"),
            busy,
            cx,
            |this, _, _| leave_shop(this),
        ))
}

/// A red "SOLD" stamp.
pub(crate) fn sold_stamp() -> Div {
    sold_stamp_sized(15.0)
}

/// [`sold_stamp`] with `size` px letters (small over a pack).
fn sold_stamp_sized(size: f32) -> Div {
    div()
        .px(px(size * 0.66))
        .py(px(size * 0.2))
        .border_2()
        .border_color(theme::c(theme::BLOOD))
        .bg(theme::ca(0x1e0008, 0.75))
        .font_family(theme::DISPLAY)
        .font_weight(FontWeight::BLACK)
        .text_color(theme::c(theme::BLOOD))
        .child(cy::spaced("SOLD", size, 0.2))
}

/// The pack window: cards to a row, and rows shown (more scroll).
const PACK_COLS: usize = 8;
const PACK_ROWS: usize = 4;
const PACK_TILE: f32 = card_size::MD;
const PACK_GRID_GAP: f32 = 10.0;
const PACK_ROW_GAP: f32 = 12.0;
/// Its card info panel's width, at its left.
const PACK_INFO_W: f32 = 300.0;
/// The sort box.
const SORT_BOX_H: f32 = 36.0;
const PACK_SORT_W: f32 = 230.0;

/// The pack window's sort box (as the Trunk's): the order shown, Y at its
/// end; a click opens the list of sorts under it.
fn pack_sort_box(state: &RogueState, glyphs: &std::path::Path, cx: &mut Context<AppView>) -> Div {
    let open = state.pack_sort_open;
    let y = nav::glyph(glyphs, cx.global::<nav::PadNav>(), PadButton::Y).into_any_element();
    let select = cy::select_box("pack-sort", "swap_vert", "Sort", state.pack_sort.label(), y, open)
        .w(px(PACK_SORT_W))
        .h(px(SORT_BOX_H))
        .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
            if let Some((s, _)) = this.rogue_mut() {
                s.pack_sort_open = !s.pack_sort_open;
            }
            cx.notify();
        }));
    let list = open.then(|| {
        let items: Vec<_> = PackSort::all()
            .into_iter()
            .enumerate()
            .map(|(i, by)| {
                let current = by == state.pack_sort;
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
                nav::tile(Target::new(id).layer(2).primary_if(current), row, cx, Some(Box::new(move |this, _, _| set_pack_sort(this, by))))
            })
            .collect();
        // Drawn over the card list (deferred), as the Trunk's sort list.
        deferred(div().absolute().top(px(SORT_BOX_H + 4.0)).right_0().child(cy::popover().w(px(PACK_SORT_W)).p(px(8.0)).occlude().child(v_flex().gap_1().children(items)))).with_priority(1)
    });
    div().relative().flex_none().child(select).children(list)
}

/// Check on pack `i`: every card the run's packs of it can hold, the
/// rarest first, in a card container; the card pointed at shown in an info
/// panel at the left (as the Trunk's). B (or a click outside) closes it.
pub(crate) fn pack_modal(state: &RogueState, offer: &ShopOffer, db: &CardDb, data: &RogueData, dirs: &Paths, cx: &mut Context<AppView>) -> Option<Stateful<Div>> {
    let i = state.pack_view?;
    let code = offer.packs.get(i).map(|_| offer.pack_set(i))?;
    let set = data.packs.run_set(db, db.set(code)?);
    let mut cards: Vec<(duel_core::CardId, duel_core::Rarity)> = set.cards.clone();
    // One of each card (its rarest print).
    cards.sort_by_key(|&(id, r)| (id, std::cmp::Reverse(r)));
    cards.dedup_by_key(|c| c.0);
    // The order picked in the sort box: the rarest first (then the Trunk's
    // Card Type order), or one of the Trunk's sorts.
    match state.pack_sort {
        PackSort::Rarity => cards.sort_by_key(|&(id, r)| (std::cmp::Reverse(r), sort_key_by(SortBy::CardType, db, id, 0, (0, 0)))),
        PackSort::Trunk(by) => cards.sort_by_key(|&(id, _)| sort_key_by(by, db, id, 0, (0, 0))),
    }
    let shown = state.pack_card.or_else(|| cards.first().copied());

    // The left: the card pointed at, as the Trunk's card panel.
    let info = shown.and_then(|(id, rarity)| Some((id, rarity, db.get(id)?))).map(|(id, rarity, c)| {
        let name = c.name.clone();
        v_flex()
            .w(px(PACK_INFO_W))
            .flex_none()
            .h_full()
            .gap(px(10.0))
            .child(div().w_full().min_w_0().flex_none().child(marquee("pack-card-name", &state.pack_name, state.pack_since, move || cy::title(&name, 18.0))))
            .child(h_flex().flex_none().gap(px(14.0)).items_start().child(card_detail::framed(card_art_path(&dirs.img, id, set.art(id)), CARD_ART_W)).child(stats_beside(c, None)))
            .child(div().flex_none().child(card_detail::rarity_tag(rarity, true).w_full()))
            .child(card_detail::text_box("pack-card-text", c.text.clone(), theme::fg(), 13.0, &state.pack_text))
    });

    // The right: the cards.
    let tiles: Vec<AnyElement> = cards
        .iter()
        .enumerate()
        .map(|(k, &(id, rarity))| {
            let key = ElementId::from(("pack-card", k));
            let lit = shown.is_some_and(|s| s.0 == id);
            let pic = div()
                .id(key.clone())
                .relative()
                .flex_none()
                .w(px(PACK_TILE))
                .h(px(PACK_TILE * card_detail::CARD_RATIO))
                .border_1()
                .border_color(if lit { theme::cy() } else { theme::cya(0.25) })
                .child(card_detail::card_image(card_art_path(&dirs.img, id, set.art(id)), PACK_TILE - 2.0))
                // Its rarity's badge off the top-right corner, as the pack
                // opening's ("SR"); none for a Common.
                .children(crate::screens::pack_fx::badge(rarity).map(|text| crate::screens::pack_open::badge(text, rarity, 0.8).absolute().top(px(-7.0)).right(px(-7.0))));
            let target = Target::new(key).layer(1).primary_if(k == 0).scroll(&state.pack_scroll).focus_on_hover().on_focus(move |this, _, _| {
                show_pack_card(this, (id, rarity));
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
    let list = card_container("pack-list", &state.pack_scroll, list_h, v_flex().gap(px(PACK_ROW_GAP)).children(rows));
    let sort = pack_sort_box(state, &dirs.glyphs, cx);

    let pad = cx.global::<nav::PadNav>();
    let close_glyph = nav::glyph(&dirs.glyphs, pad, PadButton::B);
    // Close (B on a controller, which closes it anyway: the button is the
    // mouse's, never highlighted).
    let close = nav::button(
        Target::new("pack-close").layer(1).mouse_only(),
        Btn::new("pack-close").icon("close").label("Close").child(h_flex().ml(px(8.0)).child(close_glyph)),
        false,
        cx,
        |this, _, _| close_pack_view(this),
    );
    let head = h_flex()
        .gap_2()
        .items_center()
        .child(cy::ico("inventory_2", 18.0).text_color(theme::cy()))
        .child(cy::label("Booster pack"))
        .child(div().min_w_0().font_weight(FontWeight::BOLD).text_color(theme::fg()).truncate().child(format!("{} · {} cards", set.name, cards.len())))
        .child(div().flex_1())
        .child(close);
    let right = v_flex().w(px(grid_w)).flex_none().gap(px(12.0)).child(head).child(h_flex().justify_end().child(sort)).child(list);
    let body = h_flex().size_full().px(px(26.0)).py(px(22.0)).gap(px(24.0)).items_start().children(info).child(right);
    let w = 26.0 * 2.0 + PACK_INFO_W + 24.0 + grid_w;
    let h = 22.0 * 2.0 + 28.0 + 12.0 + SORT_BOX_H + 12.0 + list_h;
    Some(modal_shell("pack-view", w, h, 22.0, body, cx, |this, _, _| close_pack_view(this)))
}
