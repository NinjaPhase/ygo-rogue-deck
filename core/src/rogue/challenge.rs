//! Challenge levels: harder runs, unlocked one at a time per duelist. A
//! port of ygo-rogue-duelist's `challenge_levels.py`; see
//! `docs/rogue/CHALLENGE_LEVELS.md`. Each level keeps the ones below it.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

/// Each level's modifier, as upstream words it (`DESCRIPTIONS`).
pub const CHALLENGE_LEVELS: [&str; 7] = [
    "No modifiers",
    "All enemies start with 8000 LP",
    "Amplified Boss Curses",
    "Duel coin rewards reduced by 25%",
    "Start with 4000 LP; between-duel healing capped at 4000 LP",
    "Opponents receive a thematic combat relic",
    "Start with a chosen curse. Curses persist through every duel; each boss adds one.",
];
/// The highest level.
pub const CHALLENGE_TOP: u8 = CHALLENGE_LEVELS.len() as u8 - 1;
/// Once this many duelists have beaten a level, every duelist can start the
/// next one ...
pub const SHARED_CHARACTERS: usize = 3;
/// ... up to this level (the top level is never shared).
pub const SHARED_CAP: u8 = 5;

/// Level 1: the opponents' LP.
pub const CHALLENGE_ENEMY_LP: i32 = 8000;
/// Level 4: your starting LP, and the after-duel healing limit.
pub const CHALLENGE_LP: i32 = 4000;
/// Level 3: the share of a duel's coins kept, in quarters.
pub const COIN_QUARTERS: u32 = 3;

/// The levels from which each modifier applies.
pub const ENEMY_LP_LEVEL: u8 = 1;
pub const AMPLIFIED_LEVEL: u8 = 2;
pub const COIN_LEVEL: u8 = 3;
pub const LOW_LP_LEVEL: u8 = 4;
pub const OPPONENT_SIGIL_LEVEL: u8 = 5;
pub const PERSISTENT_LEVEL: u8 = 6;

/// What outlives a run: each duelist's highest level beaten, sigils seen,
/// feats. Kept in `profile.dat`, beside the save slots.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Profile {
    /// Duelist id → the highest level they have won a run at.
    #[serde(default)]
    pub character_levels: BTreeMap<String, u8>,
    /// The Duel Spirits a run has been won as (their ids). Apart from the
    /// duelists' levels, so a Spirit run opens nothing of Rogue Mode's.
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub spirits_won: BTreeSet<String>,
    /// The sigils whose picture has been shown, in any run and any save
    /// slot (their ids). A fusion's tile on a sigil's info is in colour only
    /// once it is here, a black silhouette before.
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub seen_sigils: BTreeSet<String>,
    /// Each feat's count, across runs (see `feats.rs`): what a duelist's
    /// `unlock_by: {"feat": ...}` checks. Counters too (dice rolled...).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub feats: BTreeMap<String, u32>,
    /// Spirit Mode: the best Rank each group had in a Duel.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub spirit_ranks: BTreeMap<String, u32>,
    /// The buffs offered, and those taken, in any Spirit run.
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub buffs_offered: BTreeSet<String>,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub buffs_taken: BTreeSet<String>,
    /// The sigils that were in slots, and the groups that were active, in a
    /// won Duel of any Spirit run.
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub sigils_won: BTreeSet<String>,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub groups_won: BTreeSet<String>,
    /// The earned achievements looked at in the Collection (the others are
    /// NEW). `None`: a profile from before it (see
    /// [`Profile::settle_looked`]).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub achievements_looked: Option<BTreeSet<String>>,
}

/// A finished Duel of a Spirit run.
pub struct SpiritDuel<'a> {
    pub won: bool,
    /// A Shadow Duel.
    pub boss: bool,
    /// `Duel::spirit_deeds`.
    pub deeds: &'a [&'a str],
    pub stats: &'a super::DuelStats,
    /// The coins held after it.
    pub coins: u32,
}

impl Profile {
    /// Feat `metric`'s count (0: never met).
    pub fn feat(&self, metric: &str) -> u32 {
        self.feats.get(metric).copied().unwrap_or(0)
    }

    /// Credit a run's feat progress: its feats met and watermarks (the
    /// highest kept), and what its counters gained since last time (each
    /// once). Call it as often as wanted.
    pub fn observe(&mut self, run: &mut super::FeatProgress) {
        for (metric, &v) in &run.met {
            let have = self.feats.entry(metric.clone()).or_default();
            *have = (*have).max(v);
        }
        for &counter in super::feats::COUNTERS {
            let now = run.counts.get(counter).copied().unwrap_or(0);
            let done = run.credited.entry(counter.to_string()).or_default();
            if now > *done {
                *self.feats.entry(counter.to_string()).or_default() += now - *done;
                *done = now;
            }
        }
        let dice_and_coins = self.feat("dice_rolled").min(self.feat("coins_tossed"));
        if dice_and_coins > 0 {
            self.feats.insert("dice_and_coins".into(), dice_and_coins);
        }
    }

    /// A Duel of a Spirit run is over: note what was done in it.
    pub fn note_deeds(&mut self, won: bool, done: &[&str]) {
        for &(deed, needs_win) in super::feats::DEEDS {
            if done.contains(&deed) && (won || !needs_win) {
                self.feats.insert(deed.to_string(), 1);
            }
        }
    }

    /// A Duel of a Spirit run is over, and recorded in `run`: what it counts
    /// toward the achievements (`achievements.rs`).
    pub fn note_spirit_duel(&mut self, run: &super::RogueRun, d: &SpiritDuel) {
        self.note_deeds(d.won, d.deeds);
        self.note_buffs(run);
        let who = run.character.as_deref();
        for &(deed, spirit) in super::feats::HIDDEN {
            let done = d.deeds.contains(&deed) || deed == "magicians_together" && d.stats.magicians;
            if done && spirit.is_none_or(|s| Some(s) == who) {
                self.feats.insert(deed.to_string(), 1);
            }
        }
        for (group, &rank) in &d.stats.group_ranks {
            let best = self.spirit_ranks.entry(group.clone()).or_default();
            *best = (*best).max(rank);
        }
        let won_run = run.stage == super::Stage::Won;
        for &(spirit, deed, needs) in super::feats::MASTERY {
            let done = d.deeds.contains(&deed) || deed == "three_pumpkins" && d.stats.most_pumpkins >= 3;
            if done && Some(spirit) == who && (needs == super::Needs::Nothing || won_run) {
                self.feats.insert(super::mastery_feat(deed), 1);
            }
        }
        let slots: &[String] = run.spirit.as_ref().map_or(&[], |s| &s.fought);
        if d.won {
            if let Some(who) = who.filter(|_| d.stats.own_spirit) {
                self.feats.insert(super::in_person_feat(who), 1);
            }
            self.sigils_won.extend(slots.iter().cloned());
            self.groups_won.extend(d.stats.group_ranks.iter().filter(|g| *g.1 > 0).map(|g| g.0.clone()));
        }
        let fought = slots.len();
        for (feat, met) in [
            ("spirit_no_spares", won_run && run.spares().is_empty()),
            ("spirit_two_top_groups", d.stats.most_top_groups >= 2),
            ("spirit_five_groups", d.stats.most_groups >= 5),
            ("spirit_six_sigils", d.won && fought >= 6),
            ("spirit_one_sigil", d.won && d.boss && fought == 1),
            ("spirit_overkill", d.stats.largest_hit >= 5000),
            ("spirit_untouched", d.won && d.boss && d.stats.lp_losses == 0),
            ("spirit_back_to_work", d.deeds.contains(&"raised_five")),
            ("spirit_cemetery", d.stats.most_grave_monsters >= 20),
        ] {
            if met {
                self.feats.insert(feat.to_string(), 1);
            }
        }
        let most = self.feats.entry("spirit_max_coins".into()).or_default();
        *most = (*most).max(d.coins);
    }

    /// The buffs `run` has and is offered. Returns whether any is new.
    pub fn note_buffs(&mut self, run: &super::RogueRun) -> bool {
        let Some(s) = &run.spirit else { return false };
        let had = (self.buffs_offered.len(), self.buffs_taken.len());
        self.buffs_offered.extend(s.buffs.iter().chain(s.offer.iter().flat_map(|o| &o.options)).cloned());
        self.buffs_taken.extend(s.buffs.iter().cloned());
        had != (self.buffs_offered.len(), self.buffs_taken.len())
    }

    /// Whether sigil `id`'s picture has been shown before.
    pub fn has_seen(&self, id: &str) -> bool {
        self.seen_sigils.contains(id)
    }

    /// Sigil `id`'s picture was shown. Returns whether that is new.
    pub fn see(&mut self, id: &str) -> bool {
        !self.seen_sigils.contains(id) && self.seen_sigils.insert(id.to_string())
    }

    /// Whether a run has been won as `id`, a duelist or a Duel Spirit.
    pub fn won_as(&self, id: &str) -> bool {
        self.highest(id).is_some() || self.spirits_won.contains(id)
    }

    /// The highest level `character` has beaten (`None`: no run won).
    pub fn highest(&self, character: &str) -> Option<u8> {
        self.character_levels.get(character).map(|&l| l.min(CHALLENGE_TOP))
    }

    /// The level every duelist may start: one above the highest level that
    /// [`SHARED_CHARACTERS`] duelists have beaten, up to [`SHARED_CAP`].
    pub fn shared_start(&self) -> u8 {
        (0..=SHARED_CAP)
            .filter(|&x| self.character_levels.values().filter(|&&l| l >= x).count() >= SHARED_CHARACTERS)
            .map(|x| x + 1)
            .max()
            .unwrap_or(0)
            .min(SHARED_CAP)
    }

    /// The highest level `character` may start a run at.
    pub fn unlocked(&self, character: &str) -> u8 {
        let own = self.highest(character).map_or(0, |l| l + 1);
        own.max(self.shared_start()).min(CHALLENGE_TOP)
    }

    /// A run won as `character` at `level`. Returns the level this unlocks
    /// for them, if it is new.
    pub fn award(&mut self, character: &str, level: u8) -> Option<u8> {
        let before = self.unlocked(character);
        let level = level.min(CHALLENGE_TOP);
        let best = self.highest(character).map_or(level, |b| b.max(level));
        self.character_levels.insert(character.to_string(), best);
        let after = self.unlocked(character);
        (after > before).then_some(after)
    }
}

/// The modifiers in force at `level`: each level's text from 1 up (level 0:
/// none), with its level.
pub fn challenge_modifiers(level: u8) -> Vec<(u8, &'static str)> {
    (1..=level.min(CHALLENGE_TOP)).map(|l| (l, CHALLENGE_LEVELS[l as usize])).collect()
}

/// Level 5: the combat sigil each monster Type brings the opponent
/// (upstream's `opponent_relic` mapping, with this game's sigil ids).
const TYPE_SIGILS: &[(&str, &str)] = &[
    ("warrior", "warrior_blade"),
    ("beast-warrior", "warrior_blade"),
    ("spellcaster", "magician_staff"),
    ("dragon", "dragon_crest"),
    ("winged", "wind_plume"),
    ("machine", "ancient_gear"),
    ("aqua", "shell_spikes"),
    ("fish", "shell_spikes"),
    ("sea serpent", "shell_spikes"),
    ("dinosaur", "scales_and_claws"),
    ("reptile", "scales_and_claws"),
    ("insect", "wildwood_charm"),
    ("plant", "wildwood_charm"),
    ("zombie", "zombie_crystal"),
    ("fairy", "silver_halo"),
    ("beast", "beast_fang"),
    ("fiend", "fiend_horn"),
    ("pyro", "lightning_fire"),
    ("thunder", "lightning_fire"),
    ("divine-beast", "divine_might"),
];
/// Any other Type, or no monsters.
const DEFAULT_SIGIL: &str = "demonic_sword";

/// Level 5: the sigil the opponent of `deck` gets: the one for the most
/// common Type among its monsters (each copy counts, Extra Deck too; a tie
/// goes to the first seen).
pub fn opponent_sigil<'a>(db: &crate::card::CardDb, data: &'a super::RogueData, deck: &super::OpponentDeck) -> Option<&'a super::SigilDef> {
    let mut counts: Vec<(String, u32)> = Vec::new();
    for e in deck.main.iter().chain(&deck.extra) {
        let Some(race) = db.get(e.id).filter(|c| c.is_monster()).and_then(|c| c.race.as_ref()).map(|r| r.to_lowercase()) else { continue };
        match counts.iter_mut().find(|(r, _)| *r == race) {
            Some((_, n)) => *n += e.count,
            None => counts.push((race, e.count)),
        }
    }
    let most = counts.iter().map(|(_, n)| *n).max().unwrap_or(0);
    let race = counts.iter().find(|(_, n)| *n == most && most > 0).map(|(r, _)| r.as_str());
    let id = race.and_then(|r| TYPE_SIGILS.iter().find(|(t, _)| *t == r)).map_or(DEFAULT_SIGIL, |(_, s)| *s);
    data.sigil(id)
}

/// The sigils that give an opponent another ATK than the player (upstream's
/// `opponent_script` reads the relic's `amount`).
const OPPONENT_ATK: &[(&str, i32)] = &[("dragon_crest", 300), ("demonic_sword", 200)];

/// `sigil` as an opponent has it: ATK for monsters of its Types, and nothing
/// else it does for the player (upstream's `opponent_script`). Its script is
/// the sigil's `opponents` version, or its own when that is the same.
pub fn opponent_version(sigil: &super::SigilDef) -> super::SigilDef {
    super::SigilDef {
        atk: OPPONENT_ATK.iter().find(|(id, _)| *id == sigil.id).map_or(sigil.atk, |&(_, n)| n),
        def: 0,
        names: Vec::new(),
        extra: Vec::new(),
        ..sigil.clone()
    }
}

/// The run's Challenge level on a duel about to start (after the curses):
/// level 5's sigil for the opponent (seat `1 - you`).
pub fn apply_challenge(run: &super::RogueRun, data: &super::RogueData, db: &crate::card::CardDb, you: crate::state::PlayerId, cfg: &mut crate::engine::DuelConfig) {
    if run.challenge < OPPONENT_SIGIL_LEVEL {
        return;
    }
    let Some(sigil) = opponent_sigil(db, data, run.foe(data).1) else { return };
    let own = crate::script::file::opponents_key(&sigil.id);
    let id = if db.sigil_scripted(&own) { own } else { sigil.id.clone() };
    if db.sigil_scripted(&id) {
        cfg.sigils[1 - you].push(crate::engine::SigilCard { id, name: sigil.name.clone(), choice: None, carried: 0, place: 0, script: None });
        data.place_sigils(cfg);
    }
}
