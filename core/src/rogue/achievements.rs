//! The Collection's achievements (`docs/spirit/COLLECTION.md`): what a
//! profile has earned in both modes. Nothing is kept for them but what
//! [`Profile`] counts and which were looked at; [`achievements`] makes the
//! list anew from it and from the data, so a new Duel Spirit, group or
//! duelist has its own at once.

use std::collections::BTreeSet;

use super::{CHALLENGE_LEVELS, CharacterDef, CharacterStatus, Profile, RogueData, SigilDef, SigilKind, UnlockRule};
use crate::Mode;
use crate::engine::TOP_RANK;

/// A page of achievements.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum AchievementSet {
    Spirits,
    InPerson,
    Mastery,
    Groups,
    SpiritFeats,
    Discoveries,
    Hidden,
    Duelists,
    Feats,
    Challenge,
    Sigils,
}

impl AchievementSet {
    pub const SPIRIT: [Self; 7] = [Self::Spirits, Self::InPerson, Self::Mastery, Self::Groups, Self::SpiritFeats, Self::Discoveries, Self::Hidden];
    pub const ROGUE: [Self; 4] = [Self::Duelists, Self::Feats, Self::Challenge, Self::Sigils];

    pub fn mode(self) -> Mode {
        if Self::SPIRIT.contains(&self) { Mode::Spirit } else { Mode::Rogue }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Spirits => "Spirits",
            Self::InPerson => "In Person",
            Self::Mastery => "Mastery",
            Self::Groups => "Groups",
            Self::SpiritFeats | Self::Feats => "Feats",
            Self::Discoveries => "Discoveries",
            Self::Hidden => "Hidden",
            Self::Duelists => "Duelists",
            Self::Challenge => "Challenge",
            Self::Sigils => "Relics",
        }
    }

    pub fn icon(self) -> &'static str {
        match self {
            Self::Spirits => "auto_awesome",
            Self::InPerson => "person",
            Self::Mastery => "star",
            Self::Groups => "layers",
            Self::SpiritFeats | Self::Feats => "military_tech",
            Self::Discoveries => "visibility",
            Self::Hidden => "help",
            Self::Duelists => "group",
            Self::Challenge => "shield",
            Self::Sigils => "flare",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Achievement {
    /// Stable: kept in [`Profile::achievements_looked`].
    pub id: String,
    pub set: AchievementSet,
    pub name: String,
    /// The icon font's name for its medal.
    pub icon: String,
    /// What to do, without the full stop.
    pub text: String,
    pub have: u32,
    pub need: u32,
    /// Hidden and not earned: `name`, `icon` and `text` give nothing away.
    pub veiled: bool,
    /// The Duel Spirit, duelist or group it is about (its id).
    pub about: Option<String>,
    /// The Duel Spirits or duelists it unlocks (their ids).
    pub reward: Vec<String>,
}

impl Achievement {
    pub fn earned(&self) -> bool {
        self.have >= self.need
    }

    fn new(set: AchievementSet, id: impl Into<String>, name: &str, icon: &str, text: impl Into<String>, have: u32, need: u32) -> Self {
        Self { id: id.into(), set, name: name.into(), icon: icon.into(), text: text.into(), have: have.min(need), need, veiled: false, about: None, reward: Vec::new() }
    }
}

/// Spirit Mode's feats: the profile's count, name, icon, target, text.
const SPIRIT_FEATS: &[(&str, &str, &str, u32, &str)] = &[
    ("spirit_no_spares", "Nothing Spare", "inventory_2", 1, "Win a run with no spare sigils at the end"),
    ("spirit_two_top_groups", "Double Circuit", "sync", 1, "Have 2 groups at Rank III at the same time"),
    ("spirit_five_groups", "Spread Thin", "category", 1, "Have 5 active groups at the same time"),
    ("spirit_six_sigils", "Full Circuit", "diamond", 1, "Win a Duel with 6 sigils in slots"),
    ("spirit_one_sigil", "Less Is More", "remove_circle", 1, "Win a Shadow Duel with only 1 sigil in a slot"),
    ("spirit_overkill", "Overkill", "bolt", 1, "Inflict 5000 or more damage at once"),
    ("spirit_untouched", "Untouched", "shield", 1, "Win a Shadow Duel without losing LP"),
    ("spirit_back_to_work", "Back to Work", "replay", 1, "Special Summon 5 monsters from a GY in the same Duel"),
    ("spirit_cemetery", "Crowded Cemetery", "deceased", 1, "Have 20 monsters in your GY at the same time"),
    ("spirit_max_coins", "Hoarder's Luck", "monetization_on", 300, "Hold 300 coins at once"),
];

/// Each Spirit's own ([`super::MASTERY`]): the deed, name, icon, text.
const MASTERY_NAMES: &[(&str, &str, &str, &str)] = &[
    ("five_warriors_won", "Full Formation", "group", "Win a Duel while you control 5 Warrior monsters"),
    ("small_one_won", "Small but Mighty", "trending_up", "Win a run whose last damage is battle damage from your Level 3 or lower monster"),
    ("six_counters", "Counter Spell", "auto_awesome", "Remove 6 Spell Counters in the same Duel"),
    ("chick_grew_up", "They Grow Up So Fast", "favorite", "Summon \"Red-Eyes Black Dragon\" with the effect of \"Black Dragon's Chick\""),
    ("three_blue_eyes_won", "Three of a Kind", "stacks", "Win a Duel while you control 3 \"Blue-Eyes White Dragon\""),
    ("servant_won", "Bone to Pick", "skull", "Win a Duel by battle damage from your \"Skull Servant\""),
    ("deck_refilled", "From the Top", "refresh", "Have cards shuffled into your empty Deck by your Duel Spirit's passive effect"),
    (
        "champion_entered",
        "Champion's Entrance",
        "crown",
        "Fusion Summon \"Gaia the Dragon Champion\" by sending \"Curse of Dragon\" and the \"Gaia The Fierce Knight\" equipped to it to the GY",
    ),
    ("ridden_dragon_won", "Dragonback", "swords", "Win a Duel by battle damage from your Dragon monster equipped with a Warrior monster"),
    ("swallowed_spell_won", "Heartburn", "local_fire_department", "Win a Duel by the damage of a Spell Card applied by Spelleater"),
    ("swallowed_fusion", "You Are What You Eat", "sync", "Fusion Summon \"Gaia the Dragon Champion\" with a \"Polymerization\" applied by Spelleater"),
    ("won_by_deck_out", "Bled Dry", "style", "Win a Duel because your opponent cannot draw a card"),
    ("theirs_won", "Family Feud", "back_hand", "Win a Duel by battle damage from a monster you Special Summoned from your opponent's GY"),
    ("pumpking_rose", "Long Live the King", "crown", "Special Summon \"Pumpking the King of Ghosts\" from your GY with your Duel Spirit's passive effect"),
    ("three_pumpkins", "Big Agriculture", "category", "Control 3 \"Pumpkin Tokens\" at the same time"),
];

/// A Duel won as each Spirit with its own monster on the field.
const IN_PERSON_NAMES: &[(&str, &str)] = &[
    ("command_knight", "Leading from the Front"),
    ("baby_dragon", "Bring Your Child to Work"),
    ("dark_magician", "The Man Behind the Magic"),
    ("red_eyes_black_dragon", "Seeing Red"),
    ("blue_eyes_white_dragon", "Blue Sky Thinking"),
    ("skull_servant", "Skeleton Staff"),
    ("gaia_the_dragon_champion", "Reigning Champion"),
    ("curse_of_dragon", "Blessing in Disguise"),
    ("vampire_lord", "Lord of the Manor"),
    ("pumpking_the_king_of_ghosts", "Head of the Patch"),
];

/// The hidden ones ([`super::HIDDEN`]), shown only once earned.
const HIDDEN_NAMES: &[(&str, &str, &str, &str)] = &[
    ("captain_called_knight", "Captain's Commander", "flag", "Summon \"Command Knight\" with the effect of \"Marauding Captain\""),
    ("thousand_dragon_fused", "Not so Baby Dragon", "trending_up", "Fuse \"Baby Dragon\" and \"Time Wizard\" into \"Thousand Dragon\""),
    ("magicians_together", "Master and Apprentice", "auto_awesome", "Control \"Dark Magician\" and \"Dark Magician Girl\" at the same time"),
    ("toon_dragon_summoned", "Cartoon Violence", "star", "Summon \"Blue-Eyes Toon Dragon\""),
    (
        "red_eyes_reunion",
        "Red-Eyes Family Reunion",
        "group",
        "Summon \"Red-Eyes Black Dragon\", \"Red-Eyes Black Metal Dragon\" and \"Red-Eyes Darkness Dragon\" in the same Duel",
    ),
    ("gaia_rode_curse", "The Proper Champion", "crown", "Equip \"Gaia The Fierce Knight\" to \"Curse of Dragon\""),
    ("curse_ate_polymerization", "Gaia the Rejected Knight", "heart_broken", "Equip \"Polymerization\" to \"Curse of Dragon\""),
    ("won_by_deck_out", "Out of Cards", "style", "Win a Duel because your opponent cannot draw a card"),
    ("vampire_genesis_summoned", "Grandfather Clause", "crown", "Banish \"Vampire Lord\" to Summon \"Vampire Genesis\""),
    ("won_with_theirs", "That Was Yours?", "back_hand", "Win a Duel by attacking directly with a monster you Special Summoned from your opponent's GY"),
    ("vampire_baby_took", "Baby's First Word Was \"Mine\"", "favorite", "Take a monster with 1500 or more original ATK with the effect of \"Vampire Baby\""),
    ("servant_felled_a_giant", "Employee of the Month", "workspace_premium", "Destroy a monster with 3000 or more original ATK by battle with \"Skull Servant\""),
    ("servant_overtime", "Overtime", "schedule", "Win a Duel by attacking with a \"Skull Servant\" you Normal Summoned from the GY"),
    ("trick_and_treat", "Trick and Treat", "category", "Send a Monster, a Spell and a Trap Card to the GY with Trick or Treat in the same Duel"),
    ("zombies_ate_the_plant", "The Zombies Ate Your Brains", "skull", "With Plants vs. Zombies, choose the Plant monster to be destroyed when their ATK is equal"),
];

/// Rogue Mode's feats, as [`SPIRIT_FEATS`], in the unlocks' words.
const ROGUE_FEATS: &[(&str, &str, &str, u32, &str)] = &[
    ("dice_and_coins", "Games of Chance", "casino", 10, "Roll 10 dice and toss 10 coins"),
    ("six_attributes", "Full Spectrum", "category", 1, "Win a duel with all six monster Attributes represented in your Main Deck"),
    ("tribute_roster", "Heavy Hitters", "crown", 1, "Win a duel with 6 or 7 Level 5+ monsters in your Main Deck"),
    ("ten_thousand_lp", "Overflowing", "favorite", 1, "Win a duel with 10,000 or more LP"),
    ("singles_bought", "Regular Customer", "shopping_bag", 50, "Buy 50 single cards across runs"),
    ("max_gold", "Deep Pockets", "monetization_on", 300, "Hold 300 coins at once"),
    ("singleton_win", "One of Each", "star", 1, "Win a duel with no duplicate cards in your Main Deck"),
    ("clutch_boss", "Last Stand", "heart_broken", 1, "Beat a boss with 500 LP or less remaining before healing"),
    ("two_rituals", "Double Rite", "auto_awesome", 1, "Summon 2 or more Ritual Monsters in one duel"),
    ("five_banished", "Into the Void", "remove_circle", 1, "Win a duel with 5 or more banished cards"),
    ("fusion_win", "Fused Victory", "sync", 1, "Win a duel after summoning a Fusion Monster"),
    ("sixty_win", "Sixty-Card Wall", "stacks", 1, "Win a duel with a 60-card Main Deck"),
    ("relic_variety", "Hoarder", "diamond", 6, "Own six different relics at once"),
    ("relicless_shop", "Window Shopper", "sell", 1, "Beat a run without buying any relics"),
    ("normal_win", "Pure Beatdown", "swords", 1, "Win a duel with only monsters in your Main Deck (no Spells or Traps)"),
];

/// The groups of Spirit Mode, and its buffs.
fn of_kind(data: &RogueData, kind: SigilKind) -> impl Iterator<Item = &SigilDef> {
    data.sigils.iter().filter(move |s| s.kind == kind && s.implemented)
}

/// The sigils of `data` themselves.
pub fn real_sigils(data: &RogueData) -> impl Iterator<Item = &SigilDef> {
    of_kind(data, SigilKind::Sigil)
}

/// The Duel Spirits or duelists in the game.
pub fn in_game(data: &RogueData) -> impl Iterator<Item = &CharacterDef> {
    data.characters.iter().filter(|c| c.status == CharacterStatus::Playable && !c.loadouts.is_empty())
}

impl Profile {
    /// Whether a group is known: one of its sigils has been seen, or it has
    /// reached a Rank.
    pub fn knows_group(&self, data: &RogueData, group: &str) -> bool {
        self.spirit_ranks.get(group).is_some_and(|&r| r > 0) || real_sigils(data).any(|s| s.groups.iter().any(|g| g == group) && self.has_seen(&s.id))
    }

    /// A profile from before the Collection: what it has earned is no news.
    pub fn settle_looked(&mut self, all: &[Achievement]) -> bool {
        if self.achievements_looked.is_some() {
            return false;
        }
        self.achievements_looked = Some(earned_ids(all));
        true
    }

    /// Whether `a` was earned and not looked at since.
    pub fn is_news(&self, a: &Achievement) -> bool {
        a.earned() && self.achievements_looked.as_ref().is_some_and(|l| !l.contains(&a.id))
    }

    /// Achievement `id` was looked at. Returns whether it was NEW.
    pub fn look_at(&mut self, a: &Achievement) -> bool {
        self.is_news(a) && self.achievements_looked.get_or_insert_default().insert(a.id.clone())
    }
}

/// The ids of those earned.
pub fn earned_ids(all: &[Achievement]) -> BTreeSet<String> {
    all.iter().filter(|a| a.earned()).map(|a| a.id.clone()).collect()
}

/// Every achievement, in the order shown, as `p` has them.
pub fn achievements(p: &Profile, rogue: &RogueData, spirit: &RogueData) -> Vec<Achievement> {
    let mut out = spirit_mode(p, spirit);
    out.extend(rogue_mode(p, rogue));
    out
}

fn yes(b: bool) -> u32 {
    u32::from(b)
}

fn feats(p: &Profile, set: AchievementSet, prefix: &str, rows: &[(&str, &str, &str, u32, &str)]) -> Vec<Achievement> {
    rows.iter().map(|&(feat, name, icon, need, text)| Achievement::new(set, format!("{prefix}:{feat}"), name, icon, text, p.feat(feat), need)).collect()
}

/// Who `rule` opens in `data`.
fn opens(data: &RogueData, rule: impl Fn(&UnlockRule) -> bool) -> Vec<String> {
    in_game(data).filter(|c| c.unlock_by.as_ref().is_some_and(&rule)).map(|c| c.id.clone()).collect()
}

fn won_as(data: &RogueData, id: &str) -> Vec<String> {
    opens(data, |r| matches!(r, UnlockRule::WonAs(who) if who == id))
}

fn spirit_mode(p: &Profile, data: &RogueData) -> Vec<Achievement> {
    use AchievementSet::*;
    let mut out = Vec::new();
    for c in in_game(data) {
        let (name, icon, text) = if c.unlocked(p) {
            (c.name.as_str(), "auto_awesome", format!("Win a run with {}", c.name))
        } else {
            ("???", "lock", "Win a run with a Spirit you haven't unlocked".to_string())
        };
        let a = Achievement::new(Spirits, format!("spirit:{}", c.id), name, icon, text, yes(p.spirits_won.contains(&c.id)), 1);
        out.push(Achievement { about: Some(c.id.clone()), reward: won_as(data, &c.id), ..a });
    }
    for c in in_game(data) {
        let have = p.feat(&super::in_person_feat(&c.id));
        // A Spirit with no name here still has its achievement.
        let named = IN_PERSON_NAMES.iter().find(|n| n.0 == c.id).map_or(c.name.as_str(), |n| n.1);
        let (name, icon, text) = if c.unlocked(p) || have > 0 {
            (named, "person", format!("Win a Duel with {} as your Duel Spirit while you control its monster", c.name))
        } else {
            ("???", "lock", "Win a Duel with a Spirit you haven't unlocked while you control its monster".to_string())
        };
        out.push(Achievement { about: Some(c.id.clone()), ..Achievement::new(InPerson, format!("in_person:{}", c.id), name, icon, text, have, 1) });
    }
    for c in in_game(data) {
        for &(_, deed, _) in super::MASTERY.iter().filter(|m| m.0 == c.id) {
            let Some(&(_, name, icon, text)) = MASTERY_NAMES.iter().find(|n| n.0 == deed) else { continue };
            let mut have = p.feat(&super::mastery_feat(deed));
            if deed == "deck_refilled" {
                // Second Wind, which this one took the place of.
                have = have.max(p.feat("spirit_second_wind"));
            }
            // It may tell what a riddle asks.
            let (name, icon, text) = if c.unlocked(p) || have > 0 { (name, icon, text) } else { ("???", "lock", "Something only a Spirit you haven't unlocked can do") };
            out.push(Achievement { about: Some(c.id.clone()), ..Achievement::new(Mastery, format!("mastery:{deed}"), name, icon, text, have, 1) });
        }
    }
    for g in of_kind(data, SigilKind::Group) {
        let (name, icon, text) = if p.knows_group(data, &g.id) {
            (g.name.as_str(), g.glyph.as_str(), format!("Reach Rank III in {}", g.name))
        } else {
            ("???", "help", "Reach Rank III in a group you haven't seen".to_string())
        };
        let a = Achievement::new(Groups, format!("rank:{}", g.id), name, icon, text, p.spirit_ranks.get(&g.id).copied().unwrap_or(0), TOP_RANK);
        out.push(Achievement { about: Some(g.id.clone()), ..a });
    }
    for (a, f) in feats(p, SpiritFeats, "sf", SPIRIT_FEATS).into_iter().zip(SPIRIT_FEATS) {
        out.push(Achievement { reward: opens(data, |r| matches!(r, UnlockRule::Feat { metric, .. } if metric == f.0)), ..a });
    }
    let sigils = real_sigils(data).count() as u32;
    let seen = real_sigils(data).filter(|s| p.has_seen(&s.id)).count() as u32;
    let groups: Vec<_> = of_kind(data, SigilKind::Group).collect();
    let known = groups.iter().filter(|g| p.knows_group(data, &g.id)).count() as u32;
    let top = groups.iter().filter(|g| p.spirit_ranks.get(&g.id).is_some_and(|&r| r >= TOP_RANK)).count() as u32;
    let taken = of_kind(data, SigilKind::Buff).filter(|b| p.buffs_taken.contains(&b.id)).count() as u32;
    let third = (sigils as f32 / 3.0).round() as u32;
    let used = real_sigils(data).filter(|s| p.sigils_won.contains(&s.id)).count() as u32;
    let all_groups = groups.len() as u32;
    let won_with = groups.iter().filter(|g| p.groups_won.contains(&g.id)).count() as u32;
    let some_groups = (all_groups as f32 / 3.0).round() as u32;
    for (id, name, icon, text, have, need) in [
        ("third", "Curious", "visibility", format!("See {third} different sigils"), seen, third),
        ("two_thirds", "Collector", "visibility", format!("See {} different sigils", third * 2), seen, third * 2),
        ("sigils", "Every Sigil", "workspace_premium", "See every sigil".into(), seen, sigils),
        ("used_third", "Apprentice", "swords", format!("Win Duels with {third} different sigils in your slots"), used, third),
        ("used_two_thirds", "Practitioner", "swords", format!("Win Duels with {} different sigils in your slots", third * 2), used, third * 2),
        ("used_sigils", "Master of Sigils", "military_tech", "Win Duels with every sigil in your slots".into(), used, sigils),
        ("groups_third", "Good Company", "group", format!("Win Duels with {some_groups} different groups active"), won_with, some_groups),
        ("groups_two_thirds", "Well Connected", "group", format!("Win Duels with {} different groups active", some_groups * 2), won_with, some_groups * 2),
        ("groups_won", "Friends in Every Circle", "trophy", "Win Duels with every group active".into(), won_with, all_groups),
        ("groups", "Every Group", "layers", "See a sigil of every group".into(), known, groups.len() as u32),
        ("buffs", "Every Buff", "add_circle", "Take every buff".into(), taken, of_kind(data, SigilKind::Buff).count() as u32),
        ("ranks", "Every Rank", "trophy", "Reach Rank III in every group".into(), top, groups.len() as u32),
    ] {
        out.push(Achievement::new(Discoveries, format!("find:{id}"), name, icon, text, have, need));
    }
    for &(deed, who) in super::HIDDEN {
        let Some(&(_, name, icon, text)) = HIDDEN_NAMES.iter().find(|h| h.0 == deed) else { continue };
        let id = format!("hidden:{deed}");
        out.push(if p.feat(deed) > 0 {
            let who = who.and_then(|w| data.character(w)).map(|c| format!(", with {} as your Duel Spirit", c.name)).unwrap_or_default();
            let reward = opens(data, |r| matches!(r, UnlockRule::Feat { metric, .. } if metric == deed));
            Achievement { reward, ..Achievement::new(Hidden, id, name, icon, format!("{text}{who}"), 1, 1) }
        } else {
            Achievement { veiled: true, ..Achievement::new(Hidden, id, "???", "help", "A hidden achievement. It is shown once you earn it", 0, 1) }
        });
    }
    out
}

fn rogue_mode(p: &Profile, data: &RogueData) -> Vec<Achievement> {
    use AchievementSet::*;
    let mut out = Vec::new();
    for c in in_game(data) {
        let a = Achievement::new(Duelists, format!("duel:{}", c.id), &c.name, "person", format!("Win a run as {}", c.name), yes(p.highest(&c.id).is_some()), 1);
        out.push(Achievement { about: Some(c.id.clone()), reward: won_as(data, &c.id), ..a });
    }
    for (a, f) in feats(p, Feats, "feat", ROGUE_FEATS).into_iter().zip(ROGUE_FEATS) {
        out.push(Achievement { reward: opens(data, |r| matches!(r, UnlockRule::Feat { metric, .. } if metric == f.0)), ..a });
    }
    let best = p.character_levels.values().max();
    for (level, text) in CHALLENGE_LEVELS.iter().enumerate() {
        let level = level as u8;
        let text = if level == 0 { "Win a run" } else { text.trim_end_matches('.') };
        let a = Achievement::new(Challenge, format!("level:{level}"), &format!("Challenge Lv. {level}"), "shield", text, yes(best.is_some_and(|&b| b >= level)), 1);
        out.push(Achievement { reward: opens(data, |r| *r == UnlockRule::Level(level)), ..a });
    }
    let count = |pick: &dyn Fn(&SigilDef) -> bool| {
        let all: Vec<_> = real_sigils(data).filter(|s| pick(s)).collect();
        (all.iter().filter(|s| p.has_seen(&s.id)).count() as u32, all.len() as u32)
    };
    let (every, fusions, cursed) = (count(&|_| true), count(&|s| s.is_fusion()), count(&|s| s.cursed));
    for (id, name, icon, text, have, need) in [
        ("50", "Relic Spotter", "visibility", "See 50 different relics", every.0, 50),
        ("150", "Relic Scholar", "visibility", "See 150 different relics", every.0, 150),
        ("300", "Relic Archivist", "menu_book", "See 300 different relics", every.0, 300),
        ("all", "The Whole Archive", "workspace_premium", "See every relic", every.0, every.1),
        ("fusions", "Fusion Theorist", "science", "See every fusion relic", fusions.0, fusions.1),
        ("cursed", "Cursed Knowledge", "skull", "See every cursed relic", cursed.0, cursed.1),
    ] {
        out.push(Achievement::new(Sigils, format!("sigils:{id}"), name, icon, text, have, need));
    }
    out
}
