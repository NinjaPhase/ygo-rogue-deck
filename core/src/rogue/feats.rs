//! Feats that unlock duelists (`unlock_by: {"feat": ...}`): a port of
//! ygo-rogue-duelist's `character_progression.py`. A run keeps its own
//! progress ([`FeatProgress`]); after each duel the profile is credited with
//! it ([`super::Profile::observe`]). See `docs/rogue/CHARACTERS.md`.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::DuelStats;
use crate::card::{CardDb, CardId};

/// Every feat an `unlock_by` may name.
pub const FEATS: &[&str] = &[
    // Duke Devlin: dice rolled and coins tossed across all duels (the
    // smaller of the two).
    "dice_and_coins",
    // Solomon Muto: singles bought across runs.
    "singles_bought",
    // Mokuba Kaiba: the most coins held at once.
    "max_gold",
    // Dartz: the most different sigils held at once.
    "relic_variety",
    // Rafael: a run won without buying a sigil.
    "relicless_shop",
    // Won duels (Marik's two Rituals count in a lost one too): see
    // `duel_feats`.
    "six_attributes",
    "tribute_roster",
    "ten_thousand_lp",
    "singleton_win",
    "clutch_boss",
    "two_rituals",
    "five_banished",
    "fusion_win",
    "sixty_win",
    "normal_win",
    // Spirit Mode's (`DEEDS`).
    "warrior_rode_dragon",
    "dragon_swallowed_spell",
    "won_by_deck_out",
    "zombie_rose_thrice",
];

/// What a player does in a Duel of a Spirit run that opens a Duel Spirit
/// (`Duel::spirit_deeds`), and whether only a won Duel counts. A Spirit run
/// notes no other feat.
pub const DEEDS: &[(&str, bool)] = &[
    // Gaia the Dragon Champion: won or lost.
    ("warrior_rode_dragon", false),
    // Curse of Dragon.
    ("dragon_swallowed_spell", true),
    // Vampire Lord: the opponent couldn't draw.
    ("won_by_deck_out", true),
    // Pumpking the King of Ghosts: won or lost.
    ("zombie_rose_thrice", false),
];

/// Spirit Mode's hidden achievements: what was done in a Duel, won or lost
/// (`Duel::spirit_deeds`, `DuelStats::magicians`), and the Duel Spirit it
/// takes (`None`: any). Kept in [`super::Profile::feats`] by the same name.
pub const HIDDEN: &[(&str, Option<&str>)] = &[
    ("captain_called_knight", Some("command_knight")),
    ("thousand_dragon_fused", Some("baby_dragon")),
    ("magicians_together", Some("dark_magician")),
    ("toon_dragon_summoned", Some("blue_eyes_white_dragon")),
    ("red_eyes_reunion", Some("red_eyes_black_dragon")),
    ("gaia_rode_curse", None),
    ("curse_ate_polymerization", Some("curse_of_dragon")),
    // Only ever the winner's. It unlocks Vampire Lord, so it is hidden.
    ("won_by_deck_out", None),
    ("vampire_genesis_summoned", Some("vampire_lord")),
    ("won_with_theirs", Some("vampire_lord")),
    ("vampire_baby_took", Some("vampire_lord")),
    ("servant_felled_a_giant", Some("skull_servant")),
    ("servant_overtime", Some("skull_servant")),
    ("trick_and_treat", Some("pumpking_the_king_of_ghosts")),
    ("zombies_ate_the_plant", Some("pumpking_the_king_of_ghosts")),
];

/// Each Duel Spirit's own achievements: the Spirit, what was done in a Duel
/// as it (`Duel::spirit_deeds`; `three_pumpkins` is `DuelStats`'s), and what
/// must be won for it to count. Kept in [`super::Profile::feats`] by
/// [`mastery_feat`].
pub const MASTERY: &[(&str, &str, Needs)] = &[
    ("command_knight", "five_warriors_won", Needs::Nothing),
    ("baby_dragon", "small_one_won", Needs::Run),
    ("dark_magician", "six_counters", Needs::Nothing),
    ("red_eyes_black_dragon", "chick_grew_up", Needs::Nothing),
    ("blue_eyes_white_dragon", "three_blue_eyes_won", Needs::Nothing),
    ("skull_servant", "servant_won", Needs::Nothing),
    ("skull_servant", "deck_refilled", Needs::Nothing),
    ("gaia_the_dragon_champion", "champion_entered", Needs::Nothing),
    ("gaia_the_dragon_champion", "ridden_dragon_won", Needs::Nothing),
    ("curse_of_dragon", "swallowed_spell_won", Needs::Nothing),
    ("curse_of_dragon", "swallowed_fusion", Needs::Nothing),
    ("vampire_lord", "won_by_deck_out", Needs::Nothing),
    ("vampire_lord", "theirs_won", Needs::Nothing),
    ("pumpking_the_king_of_ghosts", "pumpking_rose", Needs::Nothing),
    ("pumpking_the_king_of_ghosts", "three_pumpkins", Needs::Nothing),
];

/// What must be won for one of [`MASTERY`] to count. (A deed that is a won
/// Duel is only ever noted for its winner.)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Needs {
    Nothing,
    /// The run, with that Duel.
    Run,
}

/// The name of one of [`MASTERY`] in [`super::Profile::feats`]: a hidden
/// achievement may be for the same deed.
pub fn mastery_feat(deed: &str) -> String {
    format!("mastery:{deed}")
}

/// ... and of a Duel won as `spirit` with its own monster on the field.
pub fn in_person_feat(spirit: &str) -> String {
    format!("in_person:{spirit}")
}

/// Counts that add up across runs: credited to the profile once each.
pub(super) const COUNTERS: &[&str] = &["dice_rolled", "coins_tossed", "singles_bought"];

/// A run's progress toward the feats.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct FeatProgress {
    /// The feats met this run (1), and its highest watermarks (`max_gold`,
    /// `relic_variety`).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub met: BTreeMap<String, u32>,
    /// This run's [`COUNTERS`] (singles bought are the run's own count).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub counts: BTreeMap<String, u32>,
    /// How much of each counter the profile has been credited with.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub credited: BTreeMap<String, u32>,
    /// Sigils bought in the shop this run (Rafael's feat needs none).
    #[serde(default)]
    pub sigils_bought: u32,
}

impl FeatProgress {
    /// `metric` reached `value` (kept if higher).
    pub fn raise(&mut self, metric: &str, value: u32) {
        let v = self.met.entry(metric.to_string()).or_default();
        *v = (*v).max(value);
    }

    /// `n` more of counter `counter`.
    pub fn count(&mut self, counter: &str, n: u32) {
        *self.counts.entry(counter.to_string()).or_default() += n;
    }
}

/// The one-duel feats a duel met (upstream's `_conditions`): `deck` is the
/// Main Deck played, `boss` a Shadow Duel. All need a win but
/// `two_rituals`.
pub fn duel_feats(won: bool, boss: bool, deck: &[CardId], db: &CardDb, stats: &DuelStats) -> Vec<&'static str> {
    let cards: Vec<_> = deck.iter().filter_map(|id| db.get(*id)).filter(|c| !c.is_extra_deck()).collect();
    let monsters = || cards.iter().filter(|c| c.is_monster());
    let lp = stats.my_lp.unwrap_or(0);
    let mut out = Vec::new();
    if won {
        let attributes: std::collections::BTreeSet<&str> =
            monsters().filter_map(|c| c.attribute.as_deref()).map(|a| a.trim()).collect();
        let six = ["light", "dark", "fire", "water", "wind", "earth"];
        if six.iter().all(|a| attributes.iter().any(|x| x.eq_ignore_ascii_case(a))) {
            out.push("six_attributes");
        }
        if monsters().filter(|c| c.level >= 5).count() >= 6 {
            out.push("tribute_roster");
        }
        if lp >= 10_000 {
            out.push("ten_thousand_lp");
        }
        let unique: std::collections::BTreeSet<CardId> = cards.iter().map(|c| c.id).collect();
        if !cards.is_empty() && unique.len() == cards.len() {
            out.push("singleton_win");
        }
        if boss && lp > 0 && lp <= 500 {
            out.push("clutch_boss");
        }
        if stats.banished >= 5 {
            out.push("five_banished");
        }
        if stats.fusion_summons > 0 {
            out.push("fusion_win");
        }
        if cards.len() == 60 {
            out.push("sixty_win");
        }
        if !cards.is_empty() && cards.iter().all(|c| c.is_monster()) {
            out.push("normal_win");
        }
    }
    if stats.rituals >= 2 {
        out.push("two_rituals");
    }
    out
}
