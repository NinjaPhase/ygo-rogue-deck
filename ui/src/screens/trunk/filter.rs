//! The trunk's filters: each kind's options, and which cards they let
//! through (any option within a kind, every kind).

use std::collections::BTreeSet;

use duel_core::card::{CardKind, Subtype};
use duel_core::{CardData, CardDb};

use crate::widgets::card_icons::{self, st_icon, type_icon};

/// One of the filter ribbon's filters.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FilterKind {
    Kind,
    Attribute,
    MonsterType,
    /// A monster's level, in bands (words, in a list rather than a grid).
    Level,
    SpellTrap,
}

/// The level bands the Level filter offers.
pub(crate) const LEVEL_BANDS: [&str; 3] = ["1-4", "5-6", "7+"];

/// The spell/trap kinds the filter offers, in order.
pub(crate) const ST_KINDS: [Subtype; 7] = [
    Subtype::Normal,
    Subtype::Continuous,
    Subtype::Equip,
    Subtype::Field,
    Subtype::QuickPlay,
    Subtype::Counter,
    Subtype::Ritual,
];

impl FilterKind {
    pub const ALL: [FilterKind; 5] =
        [FilterKind::Kind, FilterKind::Attribute, FilterKind::MonsterType, FilterKind::Level, FilterKind::SpellTrap];

    pub(crate) fn index(self) -> usize {
        self as usize
    }

    pub(crate) fn label(self) -> &'static str {
        match self {
            FilterKind::Kind => "Card Kind",
            FilterKind::Attribute => "Attribute",
            FilterKind::MonsterType => "Monster Type",
            FilterKind::Level => "Level",
            FilterKind::SpellTrap => "Spell/Trap",
        }
    }

    /// The ribbon button's icon (under `ygo/`).
    pub(crate) fn icon(self) -> &'static str {
        match self {
            FilterKind::Kind => "attributes/att_spell.png",
            FilterKind::Attribute => "attributes/att_light.png",
            FilterKind::MonsterType => "monster_types/type_dragon.png",
            FilterKind::Level => "stats/stat_level.png",
            FilterKind::SpellTrap => "st_types/st_quickplay.png",
        }
    }

    /// What this filter looks at on `c`, as an option key; `None` if it
    /// doesn't apply (a spell's attribute), so the card never matches a pick.
    pub(crate) fn value(self, c: &CardData) -> Option<String> {
        let monster = c.kind == CardKind::Monster;
        match self {
            FilterKind::Kind => Some(kind_key(c.kind).to_string()),
            FilterKind::Attribute => c.attribute.as_ref().filter(|_| monster).map(|a| a.to_uppercase()),
            FilterKind::MonsterType => c.race.as_ref().filter(|_| monster).map(|r| r.to_lowercase()),
            FilterKind::Level => monster.then(|| {
                let band = match c.level {
                    0..=4 => 0,
                    5..=6 => 1,
                    _ => 2,
                };
                LEVEL_BANDS[band].to_string()
            }),
            FilterKind::SpellTrap => (!monster).then(|| {
                // As the card panel names it: the first subtype with an icon.
                let sub = c.subtypes.first().copied().filter(|s| st_icon(*s).is_some()).unwrap_or(Subtype::Normal);
                st_key(sub)
            }),
        }
    }

    /// Every option, from the card database.
    pub(crate) fn options(self, db: &CardDb) -> Vec<String> {
        match self {
            FilterKind::Kind => ["monster", "spell", "trap"].map(String::from).to_vec(),
            FilterKind::SpellTrap => ST_KINDS.iter().map(|&s| st_key(s)).collect(),
            FilterKind::Level => LEVEL_BANDS.map(String::from).to_vec(),
            FilterKind::Attribute | FilterKind::MonsterType => {
                let set: BTreeSet<String> = db.ids().into_iter().filter_map(|id| self.value(db.get(id)?)).collect();
                set.into_iter().collect()
            }
        }
    }

    /// An option's icon (under `ygo/`).
    pub(crate) fn option_icon(self, key: &str) -> Option<String> {
        match self {
            FilterKind::Kind => Some(
                match key {
                    "spell" => "attributes/att_spell.png",
                    "trap" => "attributes/att_trap.png",
                    _ => "stats/stat_level.png",
                }
                .into(),
            ),
            FilterKind::Attribute => Some(format!("attributes/att_{}.png", key.to_lowercase())),
            FilterKind::MonsterType => Some(type_icon(key)),
            FilterKind::Level => None,
            FilterKind::SpellTrap => ST_KINDS.iter().find(|&&s| st_key(s) == key).and_then(|&s| st_icon(s)).map(String::from),
        }
    }

    pub(crate) fn option_label(self, key: &str) -> String {
        match self {
            FilterKind::Attribute => key.to_uppercase(),
            FilterKind::Level => format!("Level {key}"),
            FilterKind::SpellTrap if key == "quickplay" => "Quick-Play".into(),
            _ => card_icons::title(key),
        }
    }
}

pub(crate) fn kind_key(k: CardKind) -> &'static str {
    match k {
        CardKind::Monster => "monster",
        CardKind::Spell => "spell",
        CardKind::Trap => "trap",
        // Never in the trunk.
        CardKind::Sigil => "sigil",
    }
}

pub(crate) fn st_key(s: Subtype) -> String {
    format!("{s:?}").to_lowercase()
}

/// Which trunk cards to show: within a filter any pick matches, across
/// filters all must; an empty filter lets everything through.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TrunkFilter {
    /// Picks per `FilterKind` (by its index), as option keys.
    pub picks: [BTreeSet<String>; 5],
}

impl TrunkFilter {
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }

    pub fn matches(&self, c: &CardData) -> bool {
        FilterKind::ALL.iter().all(|k| {
            let picks = &self.picks[k.index()];
            picks.is_empty() || k.value(c).is_some_and(|v| picks.contains(&v))
        })
    }
}
