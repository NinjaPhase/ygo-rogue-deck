//! Chooses between the behaviours that could act now.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::CardId;
use crate::action::Action;

use super::super::view::View;
use super::Verdict;
use super::kit::Kit;

/// What one behaviour said, for a duel log.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Opinion {
    pub card: String,
    /// `None`: it holds the card.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub score: Option<i32>,
    pub why: String,
}

/// The best activation any loaded behaviour wants (the highest score; the
/// lowest card id of a tie, so the same position always gets the same
/// answer), and what each of them said.
pub fn judge(kit: &Kit, view: &View, legal: &[Action]) -> (Option<(Action, String)>, Vec<Opinion>) {
    let mut by_card: BTreeMap<CardId, Vec<&Action>> = BTreeMap::new();
    for a in legal {
        if let Some(id) = view.source_id(a)
            && kit.get(id).is_some()
        {
            by_card.entry(id).or_default().push(a);
        }
    }
    let mut best: Option<(i32, Action, String)> = None;
    let mut opinions = Vec::new();
    for (id, acts) in by_card {
        let Some(b) = kit.get(id) else { continue };
        let (score, why) = match (b.activate)(view, &acts) {
            Verdict::Play { action, score, why } => {
                if best.as_ref().is_none_or(|(s, ..)| score > *s) {
                    best = Some((score, action, format!("{}: {why}", b.name)));
                }
                (Some(score), why)
            }
            Verdict::Hold(why) => (None, why),
        };
        opinions.push(Opinion { card: b.name.into(), score, why });
    }
    (best.map(|(_, a, why)| (a, why)), opinions)
}
