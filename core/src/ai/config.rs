//! AI files (`assets/data/ai/*.json`): what an AI plays with, and how one
//! file builds on another.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::DuelError;

use super::behaviour::Set;
use super::rules::Rule;
use super::tables;

/// The general play an AI file names: summons, Sets, positions, attacks and
/// picks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExecutorKind {
    /// WindBot's `DefaultExecutor`.
    Windbot,
    /// `Classic2004SmartExecutor` on top of WindBot's.
    Classic2004,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RuleSet {
    /// The AI file this one builds on (resolved by `RuleAgent::load`).
    #[serde(rename = "_extends", default, skip_serializing_if = "Option::is_none")]
    pub extends: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub executor: Option<ExecutorKind>,
    /// The behaviours its cards are played by; without it, those that
    /// came with its executor (as in AI files and duel logs from before
    /// behaviours).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub behaviours: Option<Vec<Set>>,
    #[serde(default, skip_serializing_if = "is_default_tables")]
    pub tables: tables::AiTables,
    #[serde(default)]
    pub rules: Vec<Rule>,
}

fn is_default_tables(t: &tables::AiTables) -> bool {
    *t == tables::AiTables::default()
}

impl RuleSet {
    /// `self` on top of `base`: our rules first, our executor and table
    /// entries win.
    fn over(self, base: RuleSet) -> RuleSet {
        let mut rules = self.rules;
        rules.extend(base.rules);
        RuleSet {
            extends: None,
            executor: self.executor.or(base.executor),
            behaviours: self.behaviours.or(base.behaviours),
            tables: self.tables.over(&base.tables),
            rules,
        }
    }

    pub fn behaviour_sets(&self) -> &[Set] {
        match (&self.behaviours, self.executor) {
            (Some(sets), _) => sets,
            (None, Some(ExecutorKind::Classic2004)) => &[Set::Classic2004],
            _ => &[],
        }
    }
}

impl RuleSet {
    /// An AI file's text. One with `_extends` needs `from_json_str_in`.
    pub fn from_json_str(s: &str) -> Result<Self, DuelError> {
        let rules: RuleSet = serde_json::from_str(s)?;
        if let Some(e) = &rules.extends {
            return Err(ai_error(format!("_extends {e:?} needs a folder: load the file, or use from_json_str_in")));
        }
        Ok(rules)
    }

    /// An AI file's text, its `_extends` read from `dir`.
    pub fn from_json_str_in(s: &str, dir: impl AsRef<Path>) -> Result<Self, DuelError> {
        resolve(serde_json::from_str(s)?, dir.as_ref(), &mut Vec::new())
    }

    pub fn load(path: impl AsRef<Path>) -> Result<Self, DuelError> {
        let path = path.as_ref();
        let mut seen = vec![canonical(path)];
        let set: RuleSet = serde_json::from_str(&crate::plat::fs::read_to_string(path)?)?;
        resolve(set, path.parent().unwrap_or(Path::new(".")), &mut seen)
    }

    /// The rules with every `_extends` merged in, as JSON (what a duel log
    /// records, so the AI can be rebuilt from it).
    pub fn resolved_json(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }
}

fn ai_error(msg: String) -> DuelError {
    DuelError::Io(std::io::Error::new(std::io::ErrorKind::InvalidData, msg))
}

fn canonical(p: &Path) -> PathBuf {
    p.canonicalize().unwrap_or_else(|_| p.to_path_buf())
}

fn resolve(set: RuleSet, dir: &Path, seen: &mut Vec<PathBuf>) -> Result<RuleSet, DuelError> {
    let Some(parent) = set.extends.clone() else { return Ok(set) };
    let path = dir.join(&parent);
    let key = canonical(&path);
    if seen.contains(&key) {
        return Err(ai_error(format!("_extends cycle at {}", path.display())));
    }
    seen.push(key);
    let text = crate::plat::fs::read_to_string(&path).map_err(|e| ai_error(format!("_extends {}: {e}", path.display())))?;
    let base: RuleSet = serde_json::from_str(&text)?;
    let base = resolve(base, path.parent().unwrap_or(dir), seen)?;
    Ok(set.over(base))
}
