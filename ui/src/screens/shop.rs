//! The card shop: booster packs in a grid on the left, the basket on the
//! right. Buying opens the pack-opening modal (`pack_open`); Check (X on a
//! controller) opens a window on a pack's cards (`pack_view`).

use std::collections::HashSet;
use std::path::Path;

use duel_core::save::OpenedPack;
use duel_core::{CardDb, CardId, SaveData};
use gpui_kit::base::{h_flex, v_flex};
use crate::widgets::cy::Btn;
use gpui_kit::*;
use crate::scale::px;

use crate::app::{AppView, now_seed};
use crate::widgets::nav::{self, Target};
use crate::screens::pack_open::{self, Opening, PackCard};
use crate::widgets::card_detail::PACK_RATIO;
use crate::files::img;

const PACK_W: f32 = 120.0;
const BASKET_W: f32 = 300.0;

pub struct ShopState {
    /// (set code, quantity), in the order first added.
    pub basket: Vec<(String, u32)>,
    pub opening: Option<Opening>,
    /// Takes keyboard input for the opening modal.
    pub focus: FocusHandle,
    pub message: Option<String>,
    pub grid_scroll: ScrollHandle,
    pub basket_scroll: ScrollHandle,
    /// The pack highlighted (X checks it).
    pub hovered: Option<usize>,
    /// The pack `i` (of `CardDb::pack_sets`) opened to see its cards, and
    /// the window's state.
    pub pack_view: Option<usize>,
    pub pack: crate::screens::pack_view::PackView,
}

impl ShopState {
    pub fn new(cx: &mut App) -> Self {
        Self {
            basket: Vec::new(),
            opening: None,
            focus: cx.focus_handle(),
            message: None,
            grid_scroll: ScrollHandle::new(),
            basket_scroll: ScrollHandle::new(),
            hovered: None,
            pack_view: None,
            pack: Default::default(),
        }
    }

    fn total(&self, db: &CardDb) -> u32 {
        self.basket
            .iter()
            .map(|(code, n)| db.set(code).map_or(0, |s| s.price * n))
            .sum()
    }

    /// Whether one more pack of `code` keeps the basket within `coins`.
    fn can_add(&self, db: &CardDb, coins: u32, code: &str) -> bool {
        db.set(code).is_some_and(|s| self.total(db) + s.price <= coins)
    }
}

/// Check pack `i`: a window of the cards it can hold.
pub(crate) fn open_pack_view(this: &mut AppView, i: usize) {
    let packs = this.db.as_ref().map_or(0, |db| db.pack_sets().len());
    if let Some((state, _)) = this.shop_mut()
        && i < packs
        && state.opening.is_none()
    {
        state.pack_view = Some(i);
        state.pack.reset();
    }
}

/// Close the pack window, back on the pack.
pub(crate) fn close_pack_view(this: &mut AppView) {
    let Some((state, _)) = this.shop_mut() else { return };
    let Some(i) = state.pack_view.take() else { return };
    state.pack.card = None;
    this.pending_focus = Some(ElementId::from(("pack-tile", i)));
}

fn add_to_basket(this: &mut AppView, code: &str) {
    let Some(db) = this.db.clone() else { return };
    if let Some((shop, save)) = this.shop_mut() {
        if !shop.can_add(&db, save.coins, code) {
            return;
        }
        match shop.basket.iter_mut().find(|(c, _)| c == code) {
            Some((_, n)) => *n += 1,
            None => shop.basket.push((code.to_string(), 1)),
        }
        shop.message = None;
    }
}

/// Change a basket line by `delta`; it goes away at zero.
fn change_qty(this: &mut AppView, code: &str, delta: i32) {
    let Some(db) = this.db.clone() else { return };
    if let Some((shop, save)) = this.shop_mut() {
        if delta > 0 && !shop.can_add(&db, save.coins, code) {
            return;
        }
        if let Some((_, n)) = shop.basket.iter_mut().find(|(c, _)| c == code) {
            *n = (*n as i32 + delta).max(0) as u32;
        }
        shop.basket.retain(|(_, n)| *n > 0);
        shop.message = None;
    }
}

fn remove_line(this: &mut AppView, code: &str) {
    if let Some((shop, _)) = this.shop_mut() {
        shop.basket.retain(|(c, _)| c != code);
        shop.message = None;
    }
}

fn clear_basket(this: &mut AppView) {
    if let Some((shop, _)) = this.shop_mut() {
        shop.basket.clear();
        shop.message = None;
    }
}

/// Each opened pack's set name, for the reveal.
pub fn set_names(db: &CardDb, packs: &[OpenedPack]) -> Vec<String> {
    packs.iter().map(|p| db.set(&p.set).map_or_else(|| "Booster Pack".into(), |s| s.name.clone())).collect()
}

/// Mark each pulled card NEW if the player had none before, first copy only.
pub fn mark_new(packs: Vec<OpenedPack>, mut owned: impl FnMut(CardId) -> bool) -> Vec<Vec<PackCard>> {
    let mut seen = HashSet::new();
    packs
        .into_iter()
        .map(|p| {
            p.cards
                .into_iter()
                .map(|(id, rarity)| PackCard {
                    id,
                    rarity,
                    new: !owned(id) && seen.insert(id),
                })
                .collect()
        })
        .collect()
}

fn buy(this: &mut AppView, window: &mut Window, cx: &mut Context<AppView>) {
    let Some(db) = this.db.clone() else { return };
    let Some((shop, save)) = this.shop_mut() else { return };
    let order = shop.basket.clone();
    let before = save.clone();
    match save.buy_packs(&db, &order, now_seed()) {
        Ok(packs) => {
            let names = set_names(&db, &packs);
            let packs = mark_new(packs, |id| before.owned(id) > 0);
            shop.opening = Some(Opening::new(names, packs));
            shop.basket.clear();
            shop.message = None;
            shop.focus.focus(window, cx);
            if let Some(e) = this.write_save()
                && let Some((shop, _)) = this.shop_mut()
            {
                shop.message = Some(e);
            }
        }
        Err(e) => shop.message = Some(e.to_string()),
    }
}

#[allow(clippy::too_many_arguments)]
pub fn render(
    state: &ShopState,
    save: &SaveData,
    db: &CardDb,
    img_dir: &Path,
    pack_dir: &Path,
    glyphs: &Path,
    cover: &Path,
    window: &mut Window,
    cx: &mut Context<AppView>,
) -> Div {
    let muted = crate::theme::muted();

    // Pack grid (top left).
    // Booster packs only, oldest first (starter decks are never sold).
    let catalog = db.pack_sets();
    let tiles = catalog
        .iter()
        .copied()
        .enumerate()
        .map(|(i, set)| {
            let code = set.code.clone();
            let addable = state.can_add(db, save.coins, &code);
            let tile = v_flex()
                .id(("pack-tile", i))
                .w(px(PACK_W + 16.0))
                .flex_none()
                .p_2()
                .gap_1()
                .items_center();
            let tile = if addable {
                tile.cursor_pointer().hover(|s| s.bg(hsla(0.0, 0.0, 1.0, 0.08)))
            } else {
                // Can't afford another one on top of the basket.
                tile.opacity(0.4).cursor_not_allowed()
            };
            let tile = tile
                .child(
                    img(pack_dir.join(&set.pack_image))
                        .w(px(PACK_W))
                        .h(px(PACK_W * PACK_RATIO))
                        .object_fit(ObjectFit::Contain),
                )
                .child(div().h(px(32.0)).text_xs().text_center().child(set.name.clone()))
                .child(div().text_xs().text_color(muted).child(set.year().map(str::to_string).unwrap_or_default()))
                .child(div().text_sm().text_color(rgb(crate::theme::GOLD)).child(format!("{} coins", set.price)));
            let on: Option<nav::Action> =
                addable.then(|| Box::new(move |this: &mut AppView, _: &mut Window, _: &mut Context<AppView>| add_to_basket(this, &code)) as _);
            let target = Target::new(("pack-tile", i)).primary_if(i == 0).scroll(&state.grid_scroll).on_focus(move |this, _, _| {
                if let Some((s, _)) = this.shop_mut() {
                    s.hovered = Some(i);
                }
            });
            // Check: its cards (whether it can be afforded or not).
            let check = nav::button(
                Target::new(("pack-check", i)).scroll(&state.grid_scroll),
                Btn::new(("pack-check", i)).small().w_full().icon("visibility").label("Check"),
                false,
                cx,
                move |this, _, _| open_pack_view(this, i),
            );
            v_flex().flex_none().w(px(PACK_W + 16.0)).gap_1().child(nav::tile(target, tile, cx, on)).child(check)
        })
        .collect::<Vec<_>>();
    let grid = v_flex()
        .flex_1()
        .min_w_0()
        .h_full()
        .gap_2()
        .child(crate::widgets::cy::label("Booster packs"))
        .child(div().text_sm().text_color(muted).child("Click a pack to add it to your basket; Check shows its cards."))
        .child(
            div()
                .id("pack-grid")
                .flex_1()
                .min_h_0()
                .overflow_y_scroll()
                .track_scroll(&state.grid_scroll)
                .child(h_flex().flex_wrap().items_start().gap_2().children(tiles)),
        );

    // Basket (right).
    let total = state.total(db);
    let afford = save.coins >= total;
    let basket_scroll = state.basket_scroll.clone();
    let lines = state.basket.iter().enumerate().map(|(i, (code, n))| {
        let set = db.set(code);
        let name = set.map(|s| s.name.clone()).unwrap_or_else(|| code.clone());
        let price = set.map_or(0, |s| s.price);
        let (c1, c2, c3) = (code.clone(), code.clone(), code.clone());
        v_flex()
            .gap_1()
            .py_2()
            .border_b_1()
            .border_color(hsla(0.0, 0.0, 1.0, 0.1))
            .child(div().text_sm().child(name))
            .child(
                h_flex()
                    .gap_1()
                    .items_center()
                    .child(nav::button(
                        Target::new(("basket-minus", i)).scroll(&basket_scroll),
                        Btn::new(("basket-minus", i)).small().label("−"),
                        false,
                        cx,
                        move |this, _, _| change_qty(this, &c1, -1),
                    ))
                    .child(div().w(px(36.0)).text_center().child(format!("×{n}")))
                    .child(nav::button(
                        Target::new(("basket-plus", i)).scroll(&basket_scroll),
                        Btn::new(("basket-plus", i)).small().label("+"),
                        !state.can_add(db, save.coins, code),
                        cx,
                        move |this, _, _| change_qty(this, &c2, 1),
                    ))
                    .child(div().flex_1().text_right().text_sm().text_color(rgb(crate::theme::GOLD)).child(format!("{}", price * n)))
                    .child(nav::button(
                        Target::new(("basket-remove", i)).scroll(&basket_scroll),
                        Btn::new(("basket-remove", i)).small().danger().label("✕"),
                        false,
                        cx,
                        move |this, _, _| remove_line(this, &c3),
                    )),
            )
    })
    .collect::<Vec<_>>();
    let empty = state.basket.is_empty();
    let basket = crate::widgets::cy::panel(v_flex())
        .w(px(BASKET_W))
        .flex_none()
        .h_full()
        .gap_2()
        .child(crate::widgets::cy::label("Basket"))
        .child(
            div()
                .id("basket-lines")
                .flex_1()
                .min_h_0()
                .overflow_y_scroll()
                .track_scroll(&state.basket_scroll)
                .child(v_flex().children(lines))
                .children(empty.then(|| div().text_sm().text_color(muted).child("Your basket is empty."))),
        )
        .child(
            v_flex()
                .gap_1()
                .text_sm()
                .child(h_flex().justify_between().child("Total").child(div().text_color(rgb(crate::theme::GOLD)).child(format!("{total} coins"))))
                .child(h_flex().justify_between().child("Your coins").child(format!("{}", save.coins)))
                .child(
                    h_flex()
                        .justify_between()
                        .child("After purchase")
                        .child(div().text_color(if afford { white() } else { Hsla::from(rgb(crate::theme::RED)) }).child(if afford {
                            format!("{}", save.coins - total)
                        } else {
                            "not enough coins".into()
                        })),
                ),
        )
        .children(state.message.clone().map(|m| div().text_sm().text_color(rgb(crate::theme::RED)).child(m)))
        .child(
            h_flex()
                .gap_2()
                .child(
                    nav::button(Target::new("basket-clear"), Btn::new("basket-clear").w_full().label("Clear"), empty, cx, |this, _, _| {
                        clear_basket(this)
                    })
                    .flex_1(),
                )
                .child(
                    nav::button(
                        Target::new("basket-buy"),
                        Btn::new("basket-buy").w_full().primary().label("Buy"),
                        empty || !afford,
                        cx,
                        buy,
                    )
                    .flex_1(),
                ),
        );

    let modal = state
        .opening
        .as_ref()
        .map(|o| pack_open::render(o, &state.focus, db, img_dir, cover, window, cx));
    let pack_view = state
        .pack_view
        .and_then(|i| catalog.get(i).copied())
        .map(|set| crate::screens::pack_view::modal(&state.pack, set, db, img_dir, glyphs, cx));

    div()
        .relative()
        .size_full()
        .text_color(crate::theme::fg())
        .child(
            v_flex()
                .size_full()
                .px_6()
                .py_5()
                .gap_4()
                .child(
                    h_flex()
                        .justify_between()
                        .items_center()
                        .child(crate::widgets::text::screen_title("storefront", "Card shop", "Pick packs · open them here"))
                        .child(crate::widgets::text::stat_fixed("monetization_on", crate::theme::c(crate::theme::GOLD), save.coins.to_string(), 5))
                        .child(nav::button(
                            Target::new("shop-back"),
                            Btn::new("shop-back").icon("arrow_back").label("Back"),
                            state.opening.is_some() || state.pack_view.is_some(),
                            cx,
                            |this, _, cx| this.leave_shop(cx),
                        )),
                )
                .child(h_flex().flex_1().min_h_0().items_start().gap_4().child(grid).child(basket)),
        )
        .children(pack_view)
        .children(modal)
}
