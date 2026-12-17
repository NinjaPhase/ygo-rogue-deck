//! Card features the weighting reads (ygo-rogue-duelist's
//! `relic_affinity.card_tags` and `card_weight_tags`), and how much a
//! feature can lift a shop single (its ceiling, from how common it is).

use std::collections::HashMap;
use std::sync::OnceLock;

use regex::Regex;

use crate::card::{CardData, CardDb, CardKind, Subtype};

/// Tags of monster features (counted among monsters for shares).
pub(crate) const MONSTER_TAGS: [&str; 7] = ["race:", "attr:", "level:", "normal", "spirit", "union", "flip"];

/// Tags a shop single never gains weight from: Levels and Normal cover a
/// third of all cards, the rest are too loose ("CARD_TAG_SKIP").
const CARD_TAG_SKIP: [&str; 9] =
    ["level:", "normal", "continuous", "wall", "high_def", "graveyard", "gate_trio", "guardian", "chaos"];

/// Ceilings: 30% of cards with a feature gives ×2, every halving adds 1,
/// within 2..8; archetypes (set codes) 7.5 ("CEILING_*", "ARCHETYPE_CEILING").
pub(crate) const CEILING_MIN: f64 = 2.0;
pub(crate) const CEILING_MAX: f64 = 8.0;
const CEILING_BASE_SHARE: f64 = 0.30;
const CEILING_SLOPE: f64 = 1.0;
pub(crate) const ARCHETYPE_CEILING: f64 = 7.5;

const CHAOS_NAMES: [&str; 3] = [
    "Chaos Sorcerer",
    "Black Luster Soldier - Envoy of the Beginning",
    "Chaos Emperor Dragon - Envoy of the End",
];
const GUARDIAN_NAMES: [&str; 6] =
    ["Guardian Baou", "Guardian Ceal", "Guardian Elma", "Guardian Grarl", "Guardian Kay'est", "Guardian Tryce"];
const GATE_TRIO: [&str; 3] = ["Sanga of the Thunder", "Kazejin", "Suijin"];

struct Patterns {
    graveyard: Regex,
    trap_monster: Regex,
    burn: Regex,
    heal: Regex,
    lp_cost: Regex,
    banish: Regex,
    token: Regex,
    coin: Regex,
    dice: Regex,
}

fn patterns() -> &'static Patterns {
    static P: OnceLock<Patterns> = OnceLock::new();
    P.get_or_init(|| {
        let re = |s: &str| Regex::new(s).expect("valid pattern");
        Patterns {
            graveyard: re(r"\bGraveyard\b|\bGY\b"),
            trap_monster: re(r"this card[^.]{0,60}\bas an? [^.]{0,20}Monster"),
            burn: re(r"(?i)\b(?:inflict|deal)s?\b[^.]{0,60}\bdamage\b"),
            heal: re(r"\b(?:gain|increase|recover)s?\b[^.]{0,40}\b(?:LP|Life Points)\b"),
            lp_cost: re(r"(?i)\bpay(?:ing)? \d[\d,]* (?:LP|Life Points)\b"),
            banish: re(r"(?i)\bbanish|\bremoved? [^.]{0,30}from play\b"),
            token: re(r"\bTokens?\b"),
            coin: re(r"(?i)\bcoin\b"),
            dice: re(r"(?i)\bsix-sided\b|\bdice\b|\ba die\b"),
        }
    })
}

/// Every feature a sigil's rule can ask for (`race:dragon`, `attr:dark`,
/// `level:high`, `normal`, `fusion`, `wall`, `burn`, ...).
pub fn card_tags(c: &CardData) -> Vec<String> {
    let has = |s: Subtype| c.subtypes.contains(&s);
    let mut tags: Vec<String> = Vec::new();
    let mut add = |t: &str| {
        if !tags.iter().any(|x| x == t) {
            tags.push(t.to_string());
        }
    };
    let monster = c.kind == CardKind::Monster;
    let normal_monster = monster && has(Subtype::Normal);
    if monster {
        add(&format!("race:{}", c.race.as_deref().unwrap_or("").to_lowercase()));
        add(&format!("attr:{}", c.attribute.as_deref().unwrap_or("").to_lowercase()));
        let level = c.level;
        if level <= 3 {
            add("level:low");
        }
        if level == 4 {
            add("level:4");
        }
        if level >= 5 {
            add("level:high");
        }
        if level >= 7 {
            add("level:7+");
            if c.race.as_deref().is_some_and(|r| r.eq_ignore_ascii_case("dragon")) {
                add("level:7+dragon");
            }
        }
        if normal_monster {
            add("normal");
            if level <= 3 {
                add("normal:small");
            }
        }
        if has(Subtype::Spirit) {
            add("spirit");
        }
        if has(Subtype::Union) {
            add("union");
        }
        if has(Subtype::Flip) {
            add("flip");
        }
    }
    if (monster && has(Subtype::Fusion)) || c.name == "Polymerization" {
        add("fusion");
    }
    if has(Subtype::Ritual) {
        add("ritual");
    }
    if c.name.contains("Gadget") || c.name == "Stronghold the Moving Fortress" {
        add("gadget");
    }
    if GUARDIAN_NAMES.contains(&c.name.as_str()) {
        add("guardian");
    }
    if GATE_TRIO.contains(&c.name.as_str()) {
        add("gate_trio");
    }
    if CHAOS_NAMES.contains(&c.name.as_str()) {
        add("chaos");
    }
    if has(Subtype::Toon) || c.name == "Toon World" {
        add("toon");
    }
    if c.name == "Destiny Board" || c.name.starts_with("Spirit Message \"") {
        add("destiny");
    }
    // Walls: built to defend (DEF 1500+ and above their ATK).
    if monster && c.def >= 1500 && c.def > c.atk {
        add("wall");
    }
    // High DEF: 2000+ at Level 4 or lower, 2500+ at Level 5 or higher.
    if monster && !has(Subtype::Token) && ((c.level <= 4 && c.def >= 2000) || (c.level >= 5 && c.def >= 2500)) {
        add("high_def");
    }
    let p = patterns();
    let text = c.text.as_str();
    if !normal_monster && p.graveyard.is_match(text) {
        add("graveyard");
    }
    if has(Subtype::Equip) {
        add("equip");
    }
    if has(Subtype::Field) {
        add("field");
    }
    if has(Subtype::Continuous) {
        add("continuous");
    }
    if c.kind == CardKind::Trap && p.trap_monster.is_match(text) {
        add("trap_monster");
    }
    // A Normal Monster's flavor text is not an effect.
    if !normal_monster {
        if p.burn.is_match(text) {
            add("burn");
        }
        if p.heal.is_match(text) {
            add("heal");
        }
        if p.lp_cost.is_match(text) {
            add("lp_cost");
        }
        if p.banish.is_match(text) {
            add("banish");
        }
        if text.contains("Spell Counter") {
            add("spell_counter");
        }
        if p.token.is_match(text) {
            add("token");
        }
        if p.coin.is_match(text) {
            add("coin");
        }
        if p.dice.is_match(text) {
            add("dice");
        }
    }
    tags
}

/// Whether `tag` is a monster feature (its share is counted among monsters).
pub(crate) fn monster_tag(tag: &str) -> bool {
    MONSTER_TAGS.iter().any(|p| tag.starts_with(p))
}

/// The tags a shop single gains weight from: [`card_tags`] less
/// [`CARD_TAG_SKIP`], plus its archetypes (`set:<code>`).
pub(crate) fn weight_tags(tags: &[String], sets: &[u32]) -> Vec<String> {
    let mut out: Vec<String> = tags.iter().filter(|t| !CARD_TAG_SKIP.iter().any(|p| t.starts_with(p))).cloned().collect();
    for s in sets {
        let t = format!("set:{s}");
        if !out.contains(&t) {
            out.push(t);
        }
    }
    out
}

/// A feature's ceiling from `share`, the part of the cards that have it.
pub(crate) fn ceiling(share: f64) -> f64 {
    (2.0 + CEILING_SLOPE * (CEILING_BASE_SHARE / share.max(1e-4)).log2()).clamp(CEILING_MIN, CEILING_MAX)
}

/// Every card's tags and archetypes, worked out once.
#[derive(Debug, Default)]
pub(crate) struct TagIndex {
    pub tags: HashMap<crate::card::CardId, Vec<String>>,
    /// [`weight_tags`] per card.
    pub weight: HashMap<crate::card::CardId, Vec<String>>,
    /// Ceiling per weight tag.
    pub ceilings: HashMap<String, f64>,
}

impl TagIndex {
    pub fn build(db: &CardDb, card_sets: &HashMap<crate::card::CardId, Vec<u32>>) -> Self {
        let mut idx = TagIndex::default();
        let ids = db.ids();
        let mut monsters = 0usize;
        let mut counts: HashMap<String, usize> = HashMap::new();
        for id in &ids {
            let Some(c) = db.get(*id) else { continue };
            let tags = card_tags(c);
            let sets = card_sets.get(id).map_or(&[][..], Vec::as_slice);
            let w = weight_tags(&tags, sets);
            if c.is_monster() {
                monsters += 1;
            }
            for t in &w {
                *counts.entry(t.clone()).or_default() += 1;
            }
            idx.tags.insert(*id, tags);
            idx.weight.insert(*id, w);
        }
        let all = ids.len().max(1);
        for (t, n) in counts {
            let c = if t.starts_with("set:") {
                ARCHETYPE_CEILING
            } else {
                let base = if t.starts_with("race:") || t.starts_with("attr:") || ["spirit", "union", "flip"].contains(&t.as_str()) {
                    monsters.max(1)
                } else {
                    all
                };
                ceiling(n as f64 / base as f64)
            };
            idx.ceilings.insert(t, (c * 1000.0).round() / 1000.0);
        }
        idx
    }
}
