//! Why the AI chose what it did, for duel logs.

use serde::{Deserialize, Serialize};

use super::behaviour::referee::Opinion;

/// Why the AI chose what it did (`Agent::choose_traced`).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Decision {
    /// `behaviour` (a card's behaviour chose; `opinions` has them all),
    /// `rules` (a rule chose), `executor` (the file's executor chose;
    /// `note` says why), `declare`, `pick`, `battle_again`,
    /// `no_choice` (only moving on was legal), `pass` (no rule answered a
    /// response window) or `fallback` (there were other actions but no rule
    /// took one: it moved on).
    pub path: String,
    /// What each behaviour that could act said.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub opinions: Vec<Opinion>,
    /// How many rules were looked at (up to the one that chose).
    #[serde(default)]
    pub rules_checked: usize,
    /// The rules that had actions of their kind, in order.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub rules: Vec<RuleTrace>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chosen_rule: Option<usize>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    /// For `fallback`: the actions it could have taken that no rule took.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub unclaimed: Vec<String>,
    /// For `pick` and `declare`: the options and their values.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub options: Vec<Scored>,
}

/// One rule, as the AI tried it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RuleTrace {
    pub index: usize,
    /// The rule, as JSON.
    pub rule: String,
    /// Legal actions of the rule's kind (and effect/card filter).
    pub matched: usize,
    /// Those a `when` condition ruled out.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub rejected: Vec<Rejected>,
    /// Those left, with the rule's `pick` score (the highest wins).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub candidates: Vec<Scored>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Rejected {
    pub action: String,
    /// The first condition that failed.
    pub cond: String,
    /// The numbers behind it.
    pub why: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Scored {
    pub action: String,
    pub score: i64,
}
