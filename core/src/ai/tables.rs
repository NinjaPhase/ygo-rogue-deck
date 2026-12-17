//! The numbers an executor plays by, read from an AI file's `tables`.
//!
//! The logic of an executor (`windbot`, `classic2004`) is Rust; how much a
//! card is worth and every threshold it compares against live here, so
//! they can be tuned from self-play without a rebuild.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::CardId;

/// A situation a per-card bonus depends on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BonusIf {
    /// The summoned card's ATK doesn't beat the opponent's best ATK or DEF.
    Behind,
    /// The opponent has a Spell/Trap Card on the field.
    OpponentHasSpells,
    /// The opponent controls a monster.
    OpponentHasMonsters,
    /// The opponent controls a monster in Defense Position.
    OpponentHasDefender,
    /// The opponent's GY isn't empty.
    OpponentGyNotEmpty,
    /// We control a face-up copy of `card`.
    OwnFaceUp { card: CardId },
}

/// `yes` when the condition holds, `no` otherwise.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Bonus {
    #[serde(rename = "if")]
    pub cond: BonusIf,
    #[serde(default)]
    pub yes: i32,
    #[serde(default)]
    pub no: i32,
}

/// An AI file's numbers. Every map is keyed by card id (passcode).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct AiTables {
    /// Card names, for people reading the file (JSON has no comments).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub names: BTreeMap<CardId, String>,
    /// How much a card is worth on its own (Classic2004's `CardPriority`).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub priority: BTreeMap<CardId, i32>,
    /// Added to a card's sacrifice score (lower is spent first).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub sacrifice: BTreeMap<CardId, i32>,
    /// Added to the sacrifice score while the card is face-up.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub sacrifice_face_up: BTreeMap<CardId, i32>,
    /// Added when choosing which monster to Normal Summon.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub summon_bonus: BTreeMap<CardId, Vec<Bonus>>,
    /// Replaces a tribute monster's value when choosing which to summon.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub tribute_score: BTreeMap<CardId, Bonus>,
    /// Added to how much we want to strip a card from the opponent's hand.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub hand_threat: BTreeMap<CardId, i32>,
    /// Added to how much we want to banish a card from the opponent's GY.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub grave_threat: BTreeMap<CardId, i32>,
    /// Always Set, never Normal Summon face-up (Magician of Faith).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub always_set: Vec<CardId>,
    /// Set when every opponent monster beats its ATK (Sangan, Witch).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub set_when_outclassed: Vec<CardId>,
    /// Never Normal Summoned (Black Luster Soldier - Envoy of the Beginning).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub never_summon: Vec<CardId>,
    /// Named numbers the executor compares against (`solemn_lp`, ...).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub thresholds: BTreeMap<String, i32>,
}

impl AiTables {
    pub fn priority(&self, id: CardId) -> i32 {
        self.priority.get(&id).copied().unwrap_or(0)
    }

    /// A named threshold, or `default` when the file doesn't set it.
    pub fn n(&self, name: &str, default: i32) -> i32 {
        self.thresholds.get(name).copied().unwrap_or(default)
    }

    /// `self` on top of `base`: our entries win; lists are joined.
    pub fn over(mut self, base: &AiTables) -> AiTables {
        fn map<K: Ord + Clone, V: Clone>(mine: &mut BTreeMap<K, V>, base: &BTreeMap<K, V>) {
            for (k, v) in base {
                mine.entry(k.clone()).or_insert_with(|| v.clone());
            }
        }
        fn list(mine: &mut Vec<CardId>, base: &[CardId]) {
            for id in base {
                if !mine.contains(id) {
                    mine.push(*id);
                }
            }
        }
        map(&mut self.names, &base.names);
        map(&mut self.priority, &base.priority);
        map(&mut self.sacrifice, &base.sacrifice);
        map(&mut self.sacrifice_face_up, &base.sacrifice_face_up);
        map(&mut self.summon_bonus, &base.summon_bonus);
        map(&mut self.tribute_score, &base.tribute_score);
        map(&mut self.hand_threat, &base.hand_threat);
        map(&mut self.grave_threat, &base.grave_threat);
        map(&mut self.thresholds, &base.thresholds);
        list(&mut self.always_set, &base.always_set);
        list(&mut self.set_when_outclassed, &base.set_when_outclassed);
        list(&mut self.never_summon, &base.never_summon);
        self
    }
}
