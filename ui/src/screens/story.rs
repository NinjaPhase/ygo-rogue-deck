//! Story Mode's own screens, after The Eternal Duelist Soul: the Initial
//! Deck's choice (Black, Red or Green) for a new save, and the character
//! select the hub's Duel opens. A won duel's card roulette is
//! `screens::rogue::spoils` on `Screen::StorySpoils`.

use std::sync::Arc;

use duel_core::story::{StoryData, StoryOpponent};
use gpui_kit::base::{h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::app::{AppView, Screen};
use crate::scale::px;
use crate::screens::rogue::ready::portrait_file;
use crate::theme;
use crate::widgets::cy::{self, Btn};
use crate::widgets::nav::{self, Target};
use crate::widgets::text::{menu_screen, screen_title, stat_fixed};

/// The character select.
pub(crate) struct SelectState {
    /// A problem to show (the duel could not start, the save could not be
    /// written).
    pub notice: Option<String>,
}

impl SelectState {
    pub fn new(notice: Option<String>) -> Self {
        Self { notice }
    }
}

/// A duelist's card on the select.
const CARD_W: f32 = 212.0;
const PORTRAIT_H: f32 = 250.0;
const CARD_H: f32 = PORTRAIT_H + 118.0;

/// The Initial Deck options.
const OPT_W: f32 = 760.0;
const OPT_H: f32 = 104.0;
/// The signature cards named under each.
const SIGNATURE: usize = 5;

fn colour_of(id: &str) -> Hsla {
    match id {
        "red" => theme::c(theme::RED),
        "green" => theme::c(theme::LIME),
        _ => theme::muted(),
    }
}

impl AppView {
    /// Story Mode's data, or why it could not be read.
    pub(crate) fn story_data(&self) -> Result<Arc<StoryData>, String> {
        self.story_data.clone()
    }

    /// The face crop of a portrait file, from the Rogue duelist who uses it.
    fn face_for(&self, file: &str) -> Option<[u16; 3]> {
        let data = self.rogue_data.as_ref().ok()?;
        data.opponents.iter().find(|o| o.portrait.as_deref() == Some(file)).and_then(|o| o.face)
    }

    /// The new Story save's choice of Initial Deck: `starter` is the one
    /// highlighted (an index into the starters).
    pub(crate) fn render_story_new_save(&self, slot: usize, starter: usize, cx: &mut Context<Self>) -> Div {
        let data = match self.story_data() {
            Ok(d) => d,
            Err(e) => return menu_screen().child(div().text_color(theme::c(theme::RED)).child(e)),
        };
        let mode = duel_core::Mode::Story;
        let mut options = v_flex().mt_2().gap_3();
        for (i, deck) in data.starters.decks.iter().enumerate() {
            let chosen = i == starter;
            let tint = colour_of(&deck.id);
            let names: Vec<String> = data.starters.signature(&deck.id).iter().take(SIGNATURE).map(|e| e.name.clone()).collect();
            let text = format!("{} cards, random from EDS's pools · leans on {}…", deck.size, names.join(", "));
            let content = h_flex()
                .size_full()
                .px_5()
                .gap_4()
                .items_center()
                .child(
                    div()
                        .flex_none()
                        .size(px(44.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .border_1()
                        .border_color(if chosen { theme::mg() } else { theme::cya(0.4) })
                        .bg(theme::ca(theme::DEEP, 0.8))
                        .child(cy::ico("style", 26.0).text_color(tint)),
                )
                .child(
                    v_flex()
                        .flex_1()
                        .min_w_0()
                        .gap_1()
                        .child(cy::title(&deck.name, 18.0))
                        .child(div().text_sm().text_color(theme::muted()).child(text)),
                )
                .child(
                    div()
                        .flex_none()
                        .size(px(24.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .border_1()
                        .border_color(if chosen { theme::mg() } else { theme::muted() })
                        .when(chosen, |d| d.bg(theme::mg()).child(cy::ico("check", 18.0).text_color(theme::c(theme::ON_LIT)))),
                );
            options = options.child(nav::item(
                Target::new(("starter", i)).primary_if(chosen),
                OPT_W,
                OPT_H,
                content,
                false,
                cx,
                move |this, _, _| this.screen = Screen::NewSave { mode, slot, start: duel_core::StartKind::Starter, starter: i },
            ));
        }
        menu_screen()
            .child(screen_title("add_circle", "New game", format!("{} · Slot {}", mode.name(), slot + 1)))
            .child(div().mt_2().child(cy::kicker(format!(
                "Choose your Initial Deck · {} coins to start",
                duel_core::StartKind::Starter.coins()
            ))))
            .child(options)
            .child(
                h_flex()
                    .mt_4()
                    .gap_3()
                    .child(nav::button(
                        Target::new("new-start"),
                        Btn::new("new-start").primary().icon("play_arrow").label("Start"),
                        false,
                        cx,
                        move |this, _, cx| this.create_story_save(slot, starter, cx),
                    ))
                    .child(nav::button(
                        Target::new("new-back"),
                        Btn::new("new-back").icon("arrow_back").label("Back"),
                        false,
                        cx,
                        move |this, _, cx| this.show_slots(mode, cx),
                    )),
            )
    }

    /// Start Story save `slot` with Initial Deck `starter` (an index).
    pub(crate) fn create_story_save(&mut self, slot: usize, starter: usize, cx: &mut Context<Self>) {
        let made = self.card_db().and_then(|db| {
            let data = self.story_data()?;
            let deck = data.starters.decks.get(starter).ok_or("no such Initial Deck")?;
            Ok(duel_core::SaveData::new_story(slot, &deck.id, &db, &data, super::super::app::now_seed()))
        });
        match made {
            Ok(save) => {
                self.save = Some(save);
                self.go_hub(cx);
            }
            Err(e) => {
                self.screen = Screen::Slots { mode: duel_core::Mode::Story, confirm_delete: None, error: Some(e) };
                cx.notify();
            }
        }
    }

    pub(crate) fn show_story_select(&mut self, notice: Option<String>, cx: &mut Context<Self>) {
        self.screen = Screen::StorySelect(SelectState::new(notice));
        cx.notify();
    }

    /// One duelist's card: portrait, name, stage, Deck and record.
    fn duelist_card(&self, i: usize, opp: &StoryOpponent, cx: &mut Context<Self>) -> Stateful<Div> {
        let db = self.db.as_deref();
        let size = db.map_or(0, |db| opp.deck_size(db));
        let pending: u32 = opp.deck.pending.iter().map(|e| e.count).sum();
        let (won, lost) = self.save.as_ref().and_then(|s| s.story.as_ref()).map_or((0, 0), |s| s.record(&opp.id));
        let face = opp.portrait.as_deref().and_then(|f| self.face_for(f));
        let content = v_flex()
            .size_full()
            .child(portrait_file(&self.paths, opp.portrait.as_deref(), face, CARD_W, PORTRAIT_H))
            .child(
                v_flex()
                    .px_3()
                    .pt_2()
                    .gap_1()
                    .child(cy::title(&opp.name, 17.0))
                    .child(cy::spaced(&format!("STAGE {} · {size} CARDS", opp.stage), 11.0, 0.12).text_color(theme::muted()))
                    .child(
                        h_flex()
                            .gap_3()
                            .child(stat_fixed("emoji_events", theme::c(theme::LIME), format!("{won}W"), 4))
                            .child(stat_fixed("close", theme::c(theme::RED), format!("{lost}L"), 4)),
                    )
                    .when(pending > 0, |d| {
                        d.child(div().text_xs().text_color(theme::c(theme::GOLD)).child(format!("{pending} card(s) not in the game yet")))
                    }),
            );
        let id = opp.id.clone();
        nav::item(Target::new(("story-duelist", i)).primary_if(i == 0), CARD_W, CARD_H, content, false, cx, move |this, _, cx| {
            this.start_story_duel(&id, cx)
        })
    }

    pub(crate) fn render_story_select(&self, state: &SelectState, cx: &mut Context<Self>) -> Div {
        let Some(save) = &self.save else { return div() };
        let data = match self.story_data() {
            Ok(d) => d,
            Err(e) => return menu_screen().child(div().text_color(theme::c(theme::RED)).child(e)),
        };
        let problem = self.db.as_deref().and_then(|db| save.deck_problem(db));
        let mut row = h_flex().mt_4().gap_4().items_start();
        for (i, opp) in data.opponents.iter().enumerate() {
            row = row.child(self.duelist_card(i, opp, cx));
        }
        let notice = state.notice.clone().or(problem);
        menu_screen()
            .child(screen_title("swords", "Choose your opponent", format!("{} · Slot {}", save.mode.name(), save.slot + 1)))
            .child(
                h_flex()
                    .gap_6()
                    .child(stat_fixed("monetization_on", theme::c(theme::GOLD), save.coins.to_string(), 5))
                    .child(stat_fixed("style", theme::cy(), format!("{}/{}", save.deck.len(), save.deck_min()), 5))
                    .child(stat_fixed("emoji_events", theme::c(theme::LIME), format!("{}W · {}L", save.wins, save.losses), 9)),
            )
            .child(row)
            .children(notice.map(|e| div().mt_2().text_color(theme::c(theme::RED)).child(e)))
            .child(div().mt_4().child(nav::button(
                Target::new("story-back"),
                Btn::new("story-back").icon("arrow_back").label("Back"),
                false,
                cx,
                |this, _, cx| {
                    this.go_hub(cx);
                    this.pending_focus = Some(ElementId::from("duel"));
                },
            )))
    }

    /// Duel Story duelist `id`: the VS screen, then the duel.
    pub(crate) fn start_story_duel(&mut self, id: &str, cx: &mut Context<Self>) {
        if let Some(save) = self.save.as_mut() {
            save.story_mut().opponent = Some(id.to_string());
        }
        match self.new_battle() {
            Ok(battle) => {
                self.screen = Screen::Versus(Box::new(self.versus(battle)));
                cx.notify();
            }
            Err(e) => {
                if let Some(save) = self.save.as_mut() {
                    save.story_mut().opponent = None;
                }
                self.show_story_select(Some(e), cx);
            }
        }
    }

    /// The Story duelist of the duel being played, if any.
    pub(crate) fn story_foe(&self) -> Option<StoryOpponent> {
        let save = self.save.as_ref().filter(|s| s.rogue.is_none())?;
        let id = save.story.as_ref()?.opponent.as_ref()?;
        self.story_data().ok()?.opponent(id).cloned()
    }

    /// After a Story duel's result: its card roulette if it was won, else
    /// back to the character select.
    pub(crate) fn after_story_reward(&mut self, cx: &mut Context<Self>) {
        self._ticker = None;
        self.reward = None;
        let notice = self.write_save();
        self.screen = if self.save.as_ref().is_some_and(|s| s.spoils().is_some()) {
            let mut s = crate::screens::rogue::spoils::StorySpoilsState::new();
            s.message = notice;
            Screen::StorySpoils(s)
        } else {
            Screen::StorySelect(SelectState::new(notice))
        };
        cx.notify();
    }
}
