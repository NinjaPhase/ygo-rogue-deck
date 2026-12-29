//! Starting characters: the duelist a run is played as. Each is a file in
//! `characters/` (ordered by file name); see `docs/rogue/CHARACTERS.md`.

use serde::{Deserialize, Serialize};

use crate::card::CardId;

/// Whether a duelist can be picked.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CharacterStatus {
    /// In the game: their loadout is complete.
    Playable,
    /// Shown on the duelist grid, not in the game yet.
    #[default]
    Soon,
}

/// What opens a duelist up (`unlock_by` in their file; see
/// `docs/rogue/CHARACTERS.md`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UnlockRule {
    /// A run won as this duelist (their id), at any Challenge level.
    WonAs(String),
    /// A feat's count reaching `target` in the profile (`metric` is one of
    /// [`super::FEATS`]: "Hold 300 coins at once" is `max_gold`, 300).
    Feat { metric: String, target: u32 },
    /// A run won at this Challenge level or above, as anyone.
    Level(u8),
}

impl UnlockRule {
    /// Whether `profile` has met the rule.
    pub fn met(&self, profile: &super::Profile) -> bool {
        match self {
            UnlockRule::WonAs(id) => profile.won_as(id),
            UnlockRule::Feat { metric, target } => profile.feat(metric) >= *target,
            UnlockRule::Level(level) => profile.character_levels.values().any(|l| l >= level),
        }
    }
}

/// The Challenge level a run must be won at, as a duelist, to open their
/// Loadout II (upstream's `unlock_level`).
pub const LOADOUT_II_LEVEL: u8 = 2;

/// What a duelist starts a run with.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Loadout {
    pub name: String,
    /// Set codes of the packs opened at the start (a code may repeat).
    pub packs: Vec<String>,
    /// Cards put in the trunk at the start.
    #[serde(default)]
    pub staples: Vec<CardId>,
    /// The starting relic: a sigil id, the run's first sigil. Empty with
    /// `booster_relics` (the relic comes with the packs).
    #[serde(default)]
    pub relic: String,
    /// Sigils that suit this loadout: they weigh at least ×2 in every offer
    /// (hidden, never shown; see `docs/rogue/OFFER_WEIGHTS.md`).
    #[serde(default)]
    pub favored: Vec<String>,
    /// The starting packs are [`super::START_PACKS`] random sets, the
    /// duelists' boosters among them (Ryou Bakura); `packs` is empty.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub random_packs: bool,
    /// Each duel is played with the opponent's Deck, plus one Copycat
    /// (Copycat): no starting packs, and the shop sells only sigils.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub copies_deck: bool,
    /// Ryou Bakura's Fortune's Favorite: the starting packs are 4 of one
    /// booster drawn from these, and the starting relic one of its sigils
    /// (upstream's `one_character_packs` and `pack_main_relics`: the
    /// archetype relics that fit the booster). `packs` is empty.
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub booster_relics: std::collections::BTreeMap<String, Vec<String>>,
    /// Its packs, staples and relic all work (cleared by
    /// [`super::RogueData::gate`]): one that doesn't is Under Construction.
    #[serde(skip, default = "super::data::ready_default")]
    pub ready: bool,
}

impl Loadout {
    /// Fortune's Favorite: one random booster, four times, and a relic for it.
    pub fn one_booster(&self) -> bool {
        !self.booster_relics.is_empty()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CharacterDef {
    pub id: String,
    pub name: String,
    /// A file in the duelist image folder (`assets/img/duelists`); a Duel
    /// Spirit's, in `assets/img/spirits` (empty: its card's art).
    pub portrait: String,
    #[serde(default)]
    pub status: CharacterStatus,
    /// What unlocks them, as the screen words it (`None`: open from the
    /// start).
    #[serde(default)]
    pub unlock: Option<String>,
    /// What the unlock screen says they did, where `unlock` is only a
    /// riddle.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unlocked: Option<String>,
    /// The rule behind `unlock`, checked against the profile (`None`: open
    /// from the start).
    #[serde(default)]
    pub unlock_by: Option<UnlockRule>,
    /// At least one for a playable duelist. The second (Loadout II) opens
    /// with a run won as them at [`LOADOUT_II_LEVEL`].
    #[serde(default)]
    pub loadouts: Vec<Loadout>,
    /// For a duelist not in the game yet: their booster in
    /// ygo-rogue-duelist's `data/packs.json` (e.g. `DRAFT-SETO-KAIBA`).
    #[serde(default)]
    pub source_pack: Option<String>,
    /// For a duelist not in the game yet: the relic the design gives them
    /// (it may not be a sigil yet).
    #[serde(default)]
    pub relic_hint: Option<String>,
    /// Spirit Mode: the Duel Spirit they are, not a duelist.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spirit: Option<SpiritDef>,
    /// Work left on this duelist (shown in `docs/ROADMAP.md`, not the game).
    #[serde(default)]
    pub todo: Vec<String>,
}

/// A Duel Spirit (Spirit Mode; `docs/spirit/SPIRIT_MODE.md`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SpiritDef {
    /// The monster it is.
    pub card: CardId,
    /// Its focus, in words: "Spellcaster monsters" (for one not in the game
    /// yet, a Type or a group).
    pub focus: String,
    /// The Types of its focus monsters.
    #[serde(default)]
    pub races: Vec<String>,
    /// Its focus monsters are those of this Level or lower.
    #[serde(default)]
    pub max_level: Option<u8>,
    /// The id of its passive.
    #[serde(default)]
    pub passive: String,
    /// Its passive places Spell Counters on it.
    #[serde(default)]
    pub holds_counters: bool,
}

impl CharacterDef {
    /// In the game: a loadout of theirs is complete and ready (they may
    /// still be locked).
    pub fn playable(&self) -> bool {
        self.status == CharacterStatus::Playable && self.loadouts.iter().any(|l| l.ready)
    }

    /// In the data, but no loadout of theirs works yet: their cards or
    /// relic aren't scripted (shown as Under Construction).
    pub fn under_construction(&self) -> bool {
        self.status == CharacterStatus::Playable && !self.loadouts.is_empty() && !self.playable()
    }

    /// Whether `profile` has met their unlock rule (true with none).
    pub fn unlocked(&self, profile: &super::Profile) -> bool {
        self.unlock_by.as_ref().is_none_or(|r| r.met(profile))
    }

    /// Whether a run can start as them now: playable and unlocked.
    pub fn open(&self, profile: &super::Profile) -> bool {
        self.playable() && self.unlocked(profile)
    }

    /// How to unlock them, as a locked one's screens say it: a riddle in
    /// quotation marks.
    pub fn how_to_unlock(&self) -> Option<String> {
        let u = self.unlock.as_deref()?.trim_end_matches('.');
        Some(if self.unlocked.is_some() { format!("\u{201c}{u}\u{201d}") } else { format!("{u}.") })
    }

    /// How they were unlocked, in words.
    pub fn how_unlocked(&self) -> &str {
        self.unlocked.as_deref().or(self.unlock.as_deref()).unwrap_or_default()
    }

    /// Loadout `i` (`None`: they have no such loadout).
    pub fn loadout(&self, i: usize) -> Option<&Loadout> {
        self.loadouts.get(i)
    }

    /// Whether `profile` may start a run with loadout `i`: the first
    /// always, the others once a run is won as them at
    /// [`LOADOUT_II_LEVEL`] or above (upstream's alternate loadout).
    /// Never one that isn't ready.
    pub fn loadout_open(&self, i: usize, profile: &super::Profile) -> bool {
        self.loadouts.get(i).is_some_and(|l| l.ready)
            && (i == 0 || profile.highest(&self.id).is_some_and(|l| l >= LOADOUT_II_LEVEL))
    }
}
