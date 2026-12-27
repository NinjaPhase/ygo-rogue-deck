//! The duel screen: the scene with the panels, prompts and menus over it.

use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use crate::scale::px;

use crate::app::{AppView, Screen};
use crate::screens;
use crate::widgets::nav;

mod ask;
mod card_list;
mod log_screen;
mod choices;
pub mod hud_view;
mod menus;
mod panels;
mod phases;
mod pick_grid;
mod prompt;
pub(crate) mod scene;
pub(crate) mod seed_search;
mod victory;

/// Width of the card detail panel down the left.
pub(crate) const DETAIL_W: f32 = 270.0;

impl AppView {
    pub(crate) fn render_battle(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Div {
        self.sync_log_scroll();
        let pad = self.pad_focus(cx);
        let scene = self.scene_image(pad, window);
        let (w, h) = self.view_size;
        let Screen::Battle(b) = &self.screen else {
            return div();
        };
        self.register_scene_targets(b, cx);
        // Bottom-right controls sit above the controls ribbon.
        let bottom = nav::RIBBON_H + 12.0;
        // Built in the order the controller's targets should register.
        // An attack shakes the field as it hits.
        let (sx, sy) = b.fx.shake(duel_core::plat::time::Instant::now());
        let scene_layer = scene::scene_layer(scene, cx).left(px(sx)).top(px(sy));
        // In a browser the field is under the game, not in it.
        let on_page = crate::scene::on_page();
        crate::scene::place(Some((f32::from(px(sx)), f32::from(px(sy)))));
        let detail = self.detail_panel(b, cx);
        let drawer = self.sigil_drawer(b, cx);
        let card_list = b.card_list();
        // A new pick (or another tab of it) starts at the top.
        // (It waits for the effects before it: they would play behind it.)
        let grid = b.pick_grid().filter(|_| !b.fx.busy());
        let shown = grid.as_ref().map(|g| format!("{}|{:?}", g.title, g.tab));
        if shown != self.pick_shown {
            self.pick_scroll.set_offset(point(px(0.0), px(0.0)));
            self.pick_shown = shown;
        }
        let ask = ask::Ask { b, renderer: self.renderer.as_ref(), paths: &self.paths, w, h };
        let pick_grid = grid.map(|g| pick_grid::pick_grid_layer(&ask, g, &self.pick_scroll, cx));
        let prompt = prompt::prompt_layer(&ask, card_list.is_some(), &self.prompt_scroll, cx);
        let list = card_list.map(|(title, cards)| card_list::card_list_layer(&ask, title, cards, &self.list_scroll, cx));
        let chain_badge = prompt::chain_badge(b, w);
        let menu = menus::command_menu(b, w, h, &self.paths.glyphs, cx);
        let menu_button = menus::menu_button(bottom, cx);
        let sigils_button = menus::sigils_button(b, bottom, &self.paths.glyphs, cx);
        #[cfg(feature = "seed")]
        let seeds = (b.pause == Some(screens::settings::PausePane::Seeds)).then(|| self.seed_list_pane(cx));
        #[cfg(not(feature = "seed"))]
        let seeds = None;
        let pause = b.pause.map(|pane| screens::settings::pause_modal(pane, &self.settings, self.can_restart(), seeds, cx));
        let log = self.log_screen(b, cx);
        let result = self.result_layer(b, window, cx);
        let phases = phases::phase_overlay(b, w, h, &self.paths.glyphs, cx);
        let surrender = menus::surrender_modal(b, cx);
        let seed_search = match (b.card_search(), &self.db) {
            (Some(s), Some(db)) => Some(seed_search::seed_search_modal(&s, db, &self.paths, cx)),
            _ => None,
        };
        let pick_modal = prompt::pick_modal(&ask, cx).or_else(|| prompt::optional_modal(&ask, cx));
        // A modal dims the whole screen but the card info panel, drawn over
        // the dim (it shows the card pointed at in the modal).
        let choice_open = b.selection.is_none()
            && b.window_prompt().is_some_and(|wp| !matches!(wp.look, crate::battle::Look::Buttons | crate::battle::Look::Banner));
        let modal_open = list.is_some() || pick_grid.is_some() || pick_modal.is_some() || choice_open || seed_search.is_some();
        let (detail, detail_over) = if modal_open { (None, detail) } else { (detail, None) };
        div()
            .size_full()
            .relative()
            .when(!on_page, |d| d.bg(black()))
            .child(scene_layer)
            .children(detail)
            .children(drawer)
            .children(panels::opponent_portrait(b, w))
            .children(panels::player_portrait(b, h))
            .children(prompt)
            .children(chain_badge)
            .children(menu)
            .children(b.result_text().is_none().then_some(menu_button))
            .children(sigils_button)
            .children(scene::over_layer(self.over_frame.clone()))
            .children(list)
            .children(pick_grid)
            .children(result)
            .children(phases)
            .children(pick_modal)
            .children(detail_over)
            .children(surrender)
            .children(seed_search)
            .children(log)
            .children(pause)
    }
}
