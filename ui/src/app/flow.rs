//! Moving between the menus: save slots, the hub, the trunk, a run's end.

use duel_core::rogue;
use duel_core::{Mode, SaveData, StartKind};
use gpui_kit::*;

use crate::screens::rogue::RogueState;
use crate::screens::trunk::TrunkState;
use crate::screens::unlock::{AfterUnlock, UnlockState};
use super::{AppView, Screen, now_seed};

impl AppView {
    /// Write the open save; returns the error text if that failed.
    pub(crate) fn write_save(&mut self) -> Option<String> {
        // The run's sigil systems follow what changed (a sigil gained, a
        // Deck edit): Relic Picker's offer, Bounty List, Pure Chaos.
        let data = self.rogue_data();
        if let (Some(save), Some(db), Ok(data)) = (self.save.as_mut(), self.db.as_ref(), data) {
            save.prepare_run(db, &data);
        }
        let save = self.save.as_ref()?;
        self.store.save(save).err().map(|e| {
            let e = format!("could not save ({}): {e}", self.store.path(save.mode, save.slot).display());
            eprintln!("{e}");
            e
        })
    }

    pub(crate) fn show_slots(&mut self, mode: Mode, cx: &mut Context<Self>) {
        self.screen = Screen::Slots { mode, confirm_delete: None, error: None };
        cx.notify();
    }

    pub(crate) fn open_slot(&mut self, mode: Mode, slot: usize, cx: &mut Context<Self>) {
        let loaded = self.card_db().and_then(|_| self.store.load(mode, slot).map_err(|e| e.to_string()));
        match loaded {
            Ok(Some(mut save)) => {
                // A Rogue save from before runs existed starts a fresh run.
                if mode.is_run() {
                    let data = match self.data_for(mode) {
                        Ok(d) => d,
                        Err(e) => {
                            self.screen = Screen::Slots { mode, confirm_delete: None, error: Some(e) };
                            return cx.notify();
                        }
                    };
                    if save.rogue.is_none()
                        && let Some(db) = self.db.clone()
                    {
                        save = SaveData::new(mode, slot, StartKind::Scratch, &db, Some(&data), now_seed());
                    }
                    // Opponents on offer, for runs from before they were; and
                    // what an update took out of the game.
                    save.update_run(&data, now_seed());
                    // A run quit during a duel (from before quick-saves) lost
                    // that duel.
                    if let Some(run) = &save.rogue
                        && run.in_duel
                        && save.battle.is_none()
                        && let Some(db) = self.db.clone()
                    {
                        save.record_rogue_result(false, &rogue::Scorecard::default(), &rogue::DuelStats::default(), &db, &data, now_seed());
                    }
                }
                // A Story duel quit before it was quick-saved isn't counted.
                if let Some(story) = save.story.as_mut().filter(|_| save.battle.is_none()) {
                    story.opponent = None;
                }
                let resume = save.battle.clone();
                let spoils = save.rogue.is_none() && save.spoils().is_some();
                self.save = Some(save);
                self.note_buffs();
                // A duel left mid-way carries on.
                if let Some(saved) = resume {
                    match self.resume_battle(&saved) {
                        Ok(battle) => return self.begin_battle(battle, cx),
                        Err(e) => {
                            if let Some(s) = &mut self.save {
                                s.battle = None;
                            }
                            let notice = self.write_save();
                            return self.show_hub(Some(notice.unwrap_or(format!("The saved duel could not be resumed: {e}"))), cx);
                        }
                    }
                }
                // A won Story duel's roulette, left before it was taken.
                if spoils {
                    self.screen = Screen::StorySpoils(crate::screens::rogue::spoils::StorySpoilsState::new());
                    return cx.notify();
                }
                return self.go_hub(cx);
            }
            // A run has no start options.
            Ok(None) if mode.is_run() => return self.create_save(mode, slot, StartKind::Scratch, cx),
            Ok(None) => self.screen = Screen::NewSave { mode, slot, start: StartKind::Starter, starter: 0 },
            Err(e) => self.screen = Screen::Slots { mode, confirm_delete: None, error: Some(e) },
        }
        cx.notify();
    }

    pub(crate) fn create_save(&mut self, mode: Mode, slot: usize, start: StartKind, cx: &mut Context<Self>) {
        // The cards first: they gate the run data.
        if let Err(e) = self.card_db() {
            self.screen = Screen::Slots { mode, confirm_delete: None, error: Some(e) };
            return cx.notify();
        }
        let data = if mode.is_run() { self.data_for(mode).map(Some) } else { Ok(None) };
        match self.card_db().and_then(|db| Ok((db, data?))) {
            Ok((db, data)) => {
                self.save = Some(SaveData::new(mode, slot, start, &db, data.as_deref(), now_seed()));
                return self.go_hub(cx);
            }
            Err(e) => self.screen = Screen::Slots { mode, confirm_delete: None, error: Some(e) },
        }
        cx.notify();
    }

    pub(crate) fn delete_slot(&mut self, mode: Mode, slot: usize, cx: &mut Context<Self>) {
        // How far a run given up got.
        if mode.is_run()
            && self.card_db().is_ok()
            && let Ok(Some(save)) = self.store.load(mode, slot)
        {
            self.write_run_log_of(&save, true);
            self.send_logs();
        }
        let error = self.store.delete(mode, slot).err().map(|e| e.to_string());
        self.screen = Screen::Slots { mode, confirm_delete: None, error };
        cx.notify();
    }

    /// Back to the open save's hub, saving it.
    pub(crate) fn go_hub(&mut self, cx: &mut Context<Self>) {
        self._ticker = None;
        self.reward = None;
        let notice = self.write_save();
        self.show_hub(notice, cx);
    }

    /// The open save's hub: the Rogue run's screen, or the Story menu.
    pub(crate) fn show_hub(&mut self, notice: Option<String>, cx: &mut Context<Self>) {
        self.screen = if self.save.as_ref().is_some_and(|s| s.rogue.is_some()) {
            let mut state = RogueState::new(cx);
            state.message = notice;
            // Blank Relic's Orb completed a fusion after the duel.
            if let Some(f) = self.save.as_mut().and_then(|s| s.rogue.as_mut()).and_then(|r| r.fused_after_duel.take()) {
                state.fusion = Some(crate::screens::sigil_fusion::FusionAnim::new(f));
            }
            Screen::Rogue(state)
        } else {
            Screen::Hub { notice }
        };
        cx.notify();
    }

    pub(crate) fn show_trunk(&mut self, cx: &mut Context<Self>) {
        let (sort, deck_sort, filter) = self.trunk_prefs.clone();
        self.screen = Screen::Trunk(TrunkState::new(sort, deck_sort, filter));
        cx.notify();
    }

    /// Back from the trunk to the hub, keeping its sorts and filters.
    pub(crate) fn leave_trunk(&mut self, cx: &mut Context<Self>) {
        if let Screen::Trunk(t) = &self.screen {
            self.trunk_prefs = (t.sort, t.deck_sort, t.filter.clone());
        }
        self.go_hub(cx);
        // Back on the menu entry that opened it.
        let rogue = self.save.as_ref().is_some_and(|s| s.rogue.is_some());
        self.pending_focus = Some(ElementId::from(if rogue { "rogue-trunk" } else { "trunk" }));
    }

    /// Back from the Story shop to the hub, on its Shop entry.
    pub(crate) fn leave_shop(&mut self, cx: &mut Context<Self>) {
        self.go_hub(cx);
        self.pending_focus = Some(ElementId::from("shop"));
    }

    /// End a finished run: clear its slot and go back to the slots.
    pub(crate) fn finish_run(&mut self, cx: &mut Context<Self>) {
        let Some(save) = self.save.take() else { return };
        let error = self.store.delete(save.mode, save.slot).err().map(|e| e.to_string());
        // The duelists the run opened, before the saves.
        self.screen = if self.pending_unlocks.is_empty() {
            Screen::Slots { mode: save.mode, confirm_delete: None, error }
        } else {
            let ids = std::mem::take(&mut self.pending_unlocks);
            Screen::Unlock(Box::new(UnlockState::new(save.mode, ids, AfterUnlock::Slots { mode: save.mode, error })))
        };
        cx.notify();
    }

    /// Continue from a duel's result: the duelists it opened first (a run
    /// still going; a finished run shows them after Finish run), then the
    /// hub.
    pub(crate) fn after_reward(&mut self, cx: &mut Context<Self>) {
        if self.save.as_ref().is_some_and(|s| s.rogue.is_none() && s.story.is_some()) {
            return self.after_story_reward(cx);
        }
        let run_on = self.save.as_ref().and_then(|s| s.rogue.as_ref()).is_some_and(|r| !r.is_over());
        if !run_on || self.pending_unlocks.is_empty() {
            return self.go_hub(cx);
        }
        self._ticker = None;
        self.reward = None;
        let _ = self.write_save();
        let ids = std::mem::take(&mut self.pending_unlocks);
        let mode = self.save.as_ref().map_or(duel_core::Mode::Rogue, |s| s.mode);
        self.screen = Screen::Unlock(Box::new(UnlockState::new(mode, ids, AfterUnlock::Hub)));
        cx.notify();
    }

    /// Continue on an unlock screen: the reveal skipped to its end, else
    /// the next unlock, else where the unlocks lead.
    pub(crate) fn unlock_continue(&mut self, cx: &mut Context<Self>) {
        let Screen::Unlock(u) = &mut self.screen else { return };
        if u.skip() || u.next() {
            return cx.notify();
        }
        let then = std::mem::replace(&mut u.then, AfterUnlock::Hub);
        match then {
            AfterUnlock::Hub => self.go_hub(cx),
            AfterUnlock::Slots { mode, error } => {
                self.screen = Screen::Slots { mode, confirm_delete: None, error };
                cx.notify();
            }
        }
    }

    pub(crate) fn save_and_quit(&mut self, cx: &mut Context<Self>) {
        let error = self.write_save();
        let mode = self.save.take().map(|s| s.mode).unwrap_or(crate::screens::title::MODES[0]);
        self.screen = Screen::Slots { mode, confirm_delete: None, error };
        cx.notify();
    }
}
