//! `duel_ui control`'s hooks into the app (see `crate::control`).

use gpui_kit::*;

use crate::battle::AI_SEAT;
use crate::gamepad::PadEvent;
use crate::scene::HUMAN;
use crate::sound::Audio;
use crate::theme;
use crate::widgets::nav::PadNav;
use super::{AppView, Screen};

impl AppView {
    /// For `duel_ui control`: no sound, no controller, and never sending
    /// duel logs.
    #[cfg(feature = "control")]
    pub(crate) fn for_control() -> Self {
        let mut view = Self::with_audio(Audio::silent());
        view._pad = Some(Task::ready(()));
        view.telemetry.enabled = false;
        view
    }

    /// `duel_ui control`: a controller input, as if from a pad already in
    /// use (no first press spent waking the highlight up).
    #[cfg(feature = "control")]
    pub(crate) fn control_pad(&mut self, ev: PadEvent, window: &mut Window, cx: &mut Context<Self>) {
        let nav = cx.global_mut::<PadNav>();
        nav.connected = true;
        nav.keyboard = false;
        nav.use_gamepad();
        match ev {
            PadEvent::Scroll(v) => self.scroll_reward(v),
            _ => self.pad_input(ev, window, cx),
        }
        cx.notify();
    }

    /// `duel_ui control`: put the highlight on the target called `id` (as
    /// `control_state` lists them).
    #[cfg(feature = "control")]
    pub(crate) fn control_focus(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) -> Result<(), String> {
        let nav = cx.global_mut::<PadNav>();
        nav.connected = true;
        nav.keyboard = false;
        nav.use_gamepad();
        let key = nav.entries().into_iter().find(|e| e.key.to_string() == id).map(|e| e.key);
        let Some(key) = key else { return Err(format!("no target {id:?} on screen")) };
        self.set_pad_focus(key, window, cx);
        Ok(())
    }

    /// `duel_ui control`: what the controller loop does after each poll
    /// (control mode has no controller loop): a pending highlight lands.
    #[cfg(feature = "control")]
    pub(crate) fn control_settle(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.settle_focus(window, cx);
    }

    /// `duel_ui control`: whether anything is still moving (an entrance, a
    /// page wipe, a highlight transition, a duel effect).
    #[cfg(feature = "control")]
    pub(crate) fn control_busy(&self, cx: &App) -> bool {
        let age = self.screen_at.elapsed().as_secs_f32();
        let related = matches!(&self.screen, Screen::Trunk(t) if t.related.as_ref().is_some_and(|r| r.moving()));
        self.scene_busy() || self.wipe_at.is_some() || age < theme::ENTRANCE_SECS || cx.global::<PadNav>().animating.get() || related
    }

    /// `duel_ui control`: end the duel on screen, won or lost by the player,
    /// as if by life points (its scorecard then shows as usual).
    #[cfg(feature = "control")]
    pub(crate) fn control_end_duel(&mut self, won: bool, cx: &mut Context<Self>) -> Result<(), String> {
        let Screen::Battle(b) = &mut self.screen else { return Err("no duel on screen".into()) };
        let winner = if won { HUMAN } else { AI_SEAT };
        b.duel.result = Some(duel_core::DuelResult::Win { winner, reason: duel_core::WinReason::LifePoints });
        b.forget_legal();
        cx.notify();
        Ok(())
    }

    /// `duel_ui control`: what is on screen, as JSON.
    #[cfg(feature = "control")]
    pub(crate) fn control_state(&self, cx: &App) -> serde_json::Value {
        use serde_json::json;
        let nav = cx.global::<PadNav>();
        let screen = match &self.screen {
            Screen::Update(job) => json!({ "name": "update", "status": format!("{:?}", job.status()) }),
            Screen::Title { .. } => json!({ "name": "title" }),
            Screen::Collection(s) => json!({
                "name": "collection", "tab": format!("{:?}", s.tab), "spirit": s.spirit, "buff": s.buff, "inside": s.inside, "groups_scroll": -crate::scale::design(s.groups_scroll.offset().y),
                "group": s.group, "sigil": s.sigil, "set": format!("{:?}", s.set), "at": s.at,
                "news": self.achievements().iter().filter(|a| self.profile.is_news(a)).map(|a| a.id.clone()).collect::<Vec<_>>(),
                "seen_sigils": self.profile.seen_sigils.len(),
            }),
            Screen::Settings(s) => json!({ "name": "settings", "section": format!("{s:?}") }),
            Screen::Slots { mode, confirm_delete, .. } => {
                json!({ "name": "slots", "mode": mode.name(), "confirm_delete": confirm_delete })
            }
            Screen::NewSave { mode, slot, .. } => json!({ "name": "new_save", "mode": mode.name(), "slot": slot }),
            Screen::Hub { .. } => json!({ "name": "hub" }),
            Screen::StorySelect(_) => json!({ "name": "story_select" }),
            Screen::StorySpoils(_) => json!({ "name": "story_spoils" }),
            Screen::Trunk(_) => json!({ "name": "trunk" }),
            Screen::Shop(_) => json!({ "name": "shop" }),
            Screen::Rogue(r) => json!({ "name": "rogue", "in_shop": r.in_shop, "guiding": r.guiding }),
            Screen::Versus(_) => json!({ "name": "versus" }),
            Screen::Unlock(u) => json!({ "name": "unlock", "duelist": u.ids.get(u.at), "at": u.at, "of": u.ids.len() }),
            Screen::Battle(b) => json!({
                "name": "battle",
                "turn": b.stats.turn,
                "over": b.duel.result.is_some(),
                "reward_shown": self.reward.is_some(),
                "log_view": b.log_view.map(|v| json!({ "tab": format!("{:?}", v.tab), "at": b.log_at() })),
                // The log's last steps: title, then each line.
                "log": b.log.steps().iter().rev().take(8).rev().filter_map(|&at| b.log.step(at)).map(|s| {
                    let mut lines = vec![b.log_text(&s.title)];
                    lines.extend(s.lines.iter().map(|l| format!("  {}", b.log_text(&l.segs))));
                    lines
                }).collect::<Vec<_>>(),
            }),
        };
        let targets: Vec<serde_json::Value> = nav
            .entries()
            .iter()
            .map(|e| {
                let b = e.bounds.get().map(|b| {
                    [f32::from(b.origin.x), f32::from(b.origin.y), f32::from(b.size.width), f32::from(b.size.height)]
                });
                json!({ "id": e.key.to_string(), "layer": e.layer, "bounds": b })
            })
            .collect();
        let save = self.save.as_ref().map(|s| {
            json!({
                "mode": s.mode.name(),
                "coins": s.coins,
                "rogue": s.rogue.as_ref().map(|r| json!({
                    "round": r.round,
                    "stage": format!("{:?}", r.stage),
                    "sigils": r.sigils,
                    "earned": r.earned,
                    "lp": r.lp,
                })),
            })
        });
        json!({
            "screen": screen,
            "shadow": self.shadow_screen(),
            "busy": self.control_busy(cx),
            "focused": nav.focused.as_ref().map(|k| k.to_string()),
            "targets": targets,
            "save": save,
        })
    }
}
