//! Duel logs: where they go and sending them.

use std::path::PathBuf;

use duel_core::log;
use duel_core::{Mode, RuleAgent, SaveData};

use crate::battle::{AI_SEAT, Battle};
use crate::paths;
use super::AppView;

/// Where duel logs go: `DUEL_LOGS`, else `logs/duels/` beside the saves
/// folder (the repo's `logs/duels/` when run from the repo). Following the
/// saves keeps an installed copy (the Deck) logging, and so sending its
/// telemetry, even when its launcher doesn't set `DUEL_LOGS`.
fn logs_dir() -> PathBuf {
    if let Ok(dir) = std::env::var("DUEL_LOGS") {
        return PathBuf::from(dir);
    }
    let saves = paths::saves_dir();
    saves.parent().unwrap_or(&saves).join("logs/duels")
}

/// Where run records go: `runs/` beside the duel logs' folder.
fn runs_dir() -> PathBuf {
    let duels = logs_dir();
    duels.parent().unwrap_or(&duels).join("runs")
}

/// Telemetry's keys live in `settings.txt` with the game's settings.
pub(crate) fn telemetry_file() -> PathBuf {
    crate::settings::Settings::file()
}

impl AppView {
    /// Duels are logged unless `DUEL_LOG=0`. In a browser, only to be sent:
    /// there is nowhere to keep them.
    fn logging_on(&self) -> bool {
        if cfg!(target_family = "wasm") {
            return cfg!(feature = "telemetry") && self.telemetry.enabled;
        }
        std::env::var("DUEL_LOG").map_or(true, |v| v != "0")
    }

    /// Send finished duel logs to the telemetry server, in the background
    /// (when on and there is a token). Unsent ones are tried again later.
    pub(crate) fn send_logs(&self) {
        #[cfg(feature = "telemetry")]
        if self.telemetry.enabled {
            log::upload::send_pending_in_background(telemetry_file(), logs_dir(), runs_dir());
        }
    }

    /// Turn sending duel logs on or off (kept in `settings.txt`).
    pub(crate) fn set_send_logs(&mut self, on: bool) {
        // Re-read: an upload may have saved a new app token there.
        self.telemetry = log::Telemetry::load_or_create(&telemetry_file());
        self.telemetry.enabled = on;
        self.telemetry.save(&telemetry_file());
        if on {
            self.send_logs();
        }
    }

    /// Start `battle`'s duel log (or carry on `duel_id`'s). `ai_path` is
    /// the AI's rule file.
    pub(crate) fn start_log(&mut self, battle: &mut Battle, duel_id: Option<String>, ai_path: &std::path::Path) {
        if !self.logging_on() {
            return;
        }
        // A run under way is named with its first logged Duel. Not one made
        // from a seed, to look at: it isn't anyone's run.
        if let Some(run) = self.save.as_mut().and_then(|s| s.rogue.as_mut()).filter(|_| !self.seeded) {
            run.log.begin(log::new_id(), log::utc_now(), run.round);
        }
        let save = self.save.as_ref();
        let mode = match save.map(|s| s.mode) {
            Some(Mode::Rogue) => "rogue",
            Some(Mode::Spirit) => "spirit",
            Some(Mode::Story) => "story",
            None => "free",
        };
        // The rules with their `_extends` merged in, so the hash changes
        // when a parent file does.
        let rules = RuleAgent::load(ai_path).map(|a| a.resolved_json()).unwrap_or_default();
        let rules_name = ai_path.file_name().and_then(|n| n.to_str()).unwrap_or("rules");
        let mut seats = [log::Seat::human("You"), log::Seat::human("You")];
        seats[AI_SEAT] = log::Seat::ai(battle.opponent_name.clone(), rules_name, &rules);
        let mut header = log::Header::new(
            &battle.duel,
            duel_id.unwrap_or_else(log::new_id),
            self.telemetry.player_id.clone(),
            mode,
            seats,
        );
        if let (Some(run), Ok(data)) = (save.and_then(|s| s.rogue.as_ref()), &self.rogue_data()) {
            header.rogue = Some(log::RogueInfo {
                round: run.round,
                opponent: run.opponent(data).name.clone(),
                boosts: run.boosts(data).iter().map(|b| b.sentence("")).collect(),
                run_id: run.log.id.clone(),
                character: run.character.clone(),
                challenge: run.challenge as u32,
                shadow: run.is_shadow(data),
                build: run.build(data),
            });
        }
        match log::Recorder::to_dir(header, &logs_dir()) {
            Ok(r) => battle.start_log(r),
            Err(e) => eprintln!("[duel log] {}: {e}", logs_dir().display()),
        }
    }

    /// Write the open save's run record (after a Duel).
    pub(crate) fn write_run_log(&self) {
        if let Some(save) = &self.save {
            self.write_run_log_of(save, false);
        }
    }

    /// Write `save`'s run record; `gone`: the save is being deleted.
    pub(crate) fn write_run_log_of(&self, save: &SaveData, gone: bool) {
        if !self.logging_on() || self.seeded {
            return;
        }
        let Ok(data) = self.data_for(save.mode) else { return };
        let Some(run) = log::RunRecord::of(save, &data, &self.telemetry.player_id, gone) else { return };
        if let Err(e) = run.write(&runs_dir()) {
            eprintln!("[run log] {}: {e}", runs_dir().display());
        }
    }
}
