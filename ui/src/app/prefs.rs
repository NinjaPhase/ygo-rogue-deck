//! Settings in effect and saved, the pause menu, and quitting.

use gpui_kit::*;

use crate::gamepad;
use crate::screens::settings::{PausePane, Section};
use crate::settings::{Settings, Slider};
use crate::sound::Sfx;
use crate::widgets::nav::PadNav;
use super::{AppView, Screen};

impl AppView {
    /// Put `s` into effect: volumes and animation speed.
    pub(crate) fn apply_settings(&mut self, s: Settings) {
        self.settings = s;
        self.audio.set_music_level(s.music);
        self.audio.set_sound_level(s.sound);
        s.apply_speed();
    }

    /// Move a slider setting by `delta`, in effect at once. On the Settings
    /// screen it is saved too; the pause pane saves with its Save button.
    pub(crate) fn change_setting(&mut self, slider: Slider, delta: i8) {
        let mut s = self.settings;
        if !slider.step(&mut s, delta) {
            return;
        }
        // (Music turned back on starts again with the next frame.)
        self.apply_settings(s);
        self.audio.play(Sfx::Button);
        if matches!(self.screen, Screen::Settings(_)) {
            self.save_settings();
        }
    }

    pub(crate) fn save_settings(&mut self) {
        self.settings.save();
        self.saved_settings = self.settings;
    }

    /// Undo changes since the last save.
    pub(crate) fn revert_settings(&mut self) {
        self.apply_settings(self.saved_settings);
    }

    /// Left / Right on a slider row changes it. Returns whether it did.
    pub(crate) fn adjust_focused(&mut self, dir: gamepad::Dir, cx: &mut Context<Self>) -> bool {
        let delta = match dir {
            gamepad::Dir::Left => -1,
            gamepad::Dir::Right => 1,
            _ => return false,
        };
        let focused = cx.global::<PadNav>().focused.as_ref().map(|k| k.to_string());
        let Some(slider) = focused.as_deref().and_then(Slider::from_key) else { return false };
        // Only while its row is on screen (the pause pane, or the section).
        let on_screen = match &self.screen {
            Screen::Battle(b) => b.pause == Some(PausePane::Settings),
            Screen::Settings(_) => true,
            _ => false,
        };
        if on_screen {
            self.change_setting(slider, delta);
        }
        on_screen
    }

    /// Open (`Some`) or close the duel's pause menu.
    pub(crate) fn set_pause(&mut self, pane: Option<PausePane>, cx: &mut Context<Self>) {
        if let Some(b) = self.battle_mut() {
            b.pause = pane;
            b.version += 1;
        }
        cx.notify();
    }

    /// Leave the duel (it stays quick-saved) for the title screen.
    pub(crate) fn quit_to_title(&mut self, cx: &mut Context<Self>) {
        self.autosave_battle();
        self.revert_settings();
        self._ticker = None;
        self.reward = None;
        self.save = None;
        self.screen = Screen::Title { error: None };
        cx.notify();
    }

    /// Close the game (the duel stays quick-saved).
    pub(crate) fn quit_to_desktop(&mut self, cx: &mut Context<Self>) {
        self.autosave_battle();
        self._ticker = None;
        cx.quit();
    }

    /// Show a Settings section and highlight its first setting.
    pub(crate) fn open_section(&mut self, section: Section, window: &mut Window, cx: &mut Context<Self>) {
        self.screen = Screen::Settings(section);
        if cx.global::<PadNav>().gamepad() {
            self.pending_focus = Some(ElementId::from(section.first()));
        }
        let _ = window;
        cx.notify();
    }

    pub(crate) fn close_settings(&mut self, cx: &mut Context<Self>) {
        self.screen = Screen::Title { error: None };
        cx.notify();
    }
}
