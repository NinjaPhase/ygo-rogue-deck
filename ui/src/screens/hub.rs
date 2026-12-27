//! The open save's menu.

use gpui_kit::*;
use gpui_kit::base::{h_flex, v_flex};

use crate::app::{AppView, Screen};
use crate::screens::shop::ShopState;
use crate::theme;
use crate::widgets::nav::{self, Target};
use crate::widgets::text::{menu_screen, screen_title, stat_fixed};

impl AppView {
    pub(crate) fn render_hub(&self, notice: Option<&String>, cx: &mut Context<Self>) -> Div {
        let Some(save) = &self.save else { return div() };
        let problem = self.db.as_deref().and_then(|db| save.deck_problem(db));
        let story = self.story_data.is_ok();
        let duel_sub = problem.clone().unwrap_or_else(|| {
            if story { "Choose an opponent · win coins and a card".into() } else { "Random opponent · win coins".into() }
        });
        menu_screen()
            .child(screen_title("menu_book", save.mode.name(), format!("Slot {}", save.slot + 1)))
            .child(
                h_flex()
                    .gap_6()
                    .child(stat_fixed("monetization_on", theme::c(theme::GOLD), save.coins.to_string(), 5))
                    .child(stat_fixed("style", theme::cy(), format!("{}/{}", save.deck.len(), save.deck_min()), 5))
                    .child(stat_fixed("emoji_events", theme::c(theme::LIME), format!("{}W · {}L", save.wins, save.losses), 9)),
            )
            .child(
                v_flex()
                    .mt_4()
                    .gap_2()
                    .child(nav::menu_entry(Target::new("duel").primary(), "swords", "Duel", duel_sub, problem.is_some(), cx, move |this, _, cx| {
                        if story { this.show_story_select(None, cx) } else { this.start_battle(cx) }
                    }))
                    .child(nav::menu_entry(
                        Target::new("trunk").priority(if problem.is_some() { 2 } else { 0 }),
                        "inventory_2",
                        "Trunk",
                        format!("{} in deck", save.deck.len()),
                        false,
                        cx,
                        |this, _, cx| this.show_trunk(cx),
                    ))
                    .child(nav::menu_entry(Target::new("shop"), "storefront", "Shop", "Booster packs", false, cx, |this, _, cx| {
                        this.screen = Screen::Shop(ShopState::new(cx));
                    }))
                    .child(nav::menu_entry(Target::new("quit"), "logout", "Save & Quit", "Back to the title", false, cx, |this, _, cx| {
                        this.save_and_quit(cx)
                    })),
            )
            .children(notice.map(|e| div().text_color(theme::c(theme::RED)).child(e.clone())))
    }
}
