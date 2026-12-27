//! A run's record for the telemetry server: who it was played as, its
//! journal, and how it stands. Written after each Duel and as the run ends
//! (or its save is deleted) to `<dir>/<run id>.json`, the newest replacing
//! the last; `upload` sends it and renames it `<run id>.sent.json`.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use super::{AppInfo, utc_now};
use crate::plat::fs;
use crate::rogue::{Build, RogueData, RogueRun, RunEvent, RunStats, Stage};
use crate::save::SaveData;

pub const RUN_FORMAT: u32 = 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RunOutcome {
    /// Still going.
    Open,
    Won,
    Lost,
    /// Its save was deleted before it ended.
    Abandoned,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RunRecord {
    pub format: u32,
    pub run_id: String,
    pub player_id: String,
    pub app: AppInfo,
    /// `rogue` or `spirit`.
    pub mode: String,
    pub started_at: String,
    pub updated_at: String,
    pub outcome: RunOutcome,
    /// Its first rounds aren't in `events`.
    #[serde(default)]
    pub partial: bool,
    /// The duelist or Duel Spirit it is played as.
    pub character: Option<String>,
    pub loadout: u32,
    pub challenge: u32,
    /// Rounds won, of `rounds`.
    pub cleared: u32,
    pub rounds: u32,
    /// Left in the middle of a Duel.
    #[serde(default)]
    pub in_duel: bool,
    pub lp: i32,
    pub coins: u32,
    pub build: Build,
    pub stats: RunStats,
    pub events: Vec<RunEvent>,
}

impl RunRecord {
    /// `save`'s run (`None`: it has none, or it was never named). `gone`:
    /// the save is being deleted.
    pub fn of(save: &SaveData, data: &RogueData, player_id: &str, gone: bool) -> Option<Self> {
        let run: &RogueRun = save.rogue.as_ref().filter(|r| !r.log.id.is_empty())?;
        Some(Self {
            format: RUN_FORMAT,
            run_id: run.log.id.clone(),
            player_id: player_id.to_string(),
            app: AppInfo::current(),
            mode: if run.spirit.is_some() { "spirit" } else { "rogue" }.to_string(),
            started_at: run.log.started_at.clone(),
            updated_at: utc_now(),
            outcome: match run.stage {
                Stage::Won => RunOutcome::Won,
                Stage::Lost => RunOutcome::Lost,
                _ if gone => RunOutcome::Abandoned,
                _ => RunOutcome::Open,
            },
            partial: run.log.partial,
            character: run.character.clone(),
            loadout: run.loadout as u32,
            challenge: run.challenge as u32,
            cleared: run.round,
            rounds: data.rounds(),
            in_duel: run.in_duel,
            lp: run.lp,
            coins: save.coins,
            build: run.build(data),
            stats: run.stats.clone(),
            events: run.log.events.clone(),
        })
    }

    /// Write it for `upload` to send.
    pub fn write(&self, dir: &Path) -> std::io::Result<PathBuf> {
        fs::create_dir_all(dir)?;
        let path = dir.join(format!("{}.json", self.run_id));
        let part = path.with_extension("part");
        fs::write(&part, serde_json::to_string(self)?)?;
        fs::rename(&part, &path)?;
        Ok(path)
    }
}

/// The run records in `dir` not sent as they are now.
pub fn pending(dir: &Path) -> Vec<PathBuf> {
    let Ok(rd) = fs::read_dir(dir) else { return Vec::new() };
    let mut v: Vec<PathBuf> = rd
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.file_name().and_then(|n| n.to_str()).is_some_and(|n| n.ends_with(".json") && !n.ends_with(".sent.json")))
        .collect();
    v.sort();
    v
}
