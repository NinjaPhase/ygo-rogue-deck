//! Pure Chaos (upstream's `pure_chaos.py`): a sigil whose effect is rolled
//! for the run's current Deck (Main and Extra), and rolled again after
//! every duel. Each effect is built from what existing sigils do (stat
//! boosts, `effects`, `start`), touches at least one card really in the
//! Deck (a Type, Attribute, archetype, card kind, Level or one named card),
//! and only helps its owner.

use rand::Rng;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

use crate::card::{CardData, CardDb, CardId, CardKind, Subtype};
use crate::effects::{EffectDecl, Trigger};
use crate::engine::StartOp;

use super::sigil::{BoostPer, SigilDef, race_label};

/// Pure Chaos's rolled effect (upstream's `run['pure_chaos']`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ChaosEffect {
    /// The kind of effect (upstream's `TEMPLATES` key: `atk`, `open_named`...).
    pub template: String,
    /// Pure Chaos with this effect: its stat boost, `effects`, `start` and
    /// `effect_text` (the rest is the data's Pure Chaos).
    pub sigil: SigilDef,
    /// The Deck's cards it works with (ids, each once).
    pub touches: Vec<CardId>,
}

impl ChaosEffect {
    /// Whether it still works with `deck` (a card it touches is in it).
    pub fn touches_deck(&self, deck: &[CardId]) -> bool {
        deck.iter().any(|id| self.touches.contains(id))
    }
}

/// The kinds of effect and their weights (upstream's `TEMPLATES`, in its
/// order).
pub const CHAOS_TEMPLATES: [(&str, f64); 31] = [
    ("atk", 6.0),
    ("def", 2.0),
    ("pierce", 2.0),
    ("battle_proof", 2.0),
    ("effect_proof", 2.0),
    ("untargetable", 2.0),
    ("extra_summon", 2.0),
    ("second_attack", 1.0),
    ("while_card", 2.0),
    ("while_weaken", 2.0),
    ("per_gy", 2.0),
    ("open_search", 3.0),
    ("open_named", 3.0),
    ("open_spell", 2.0),
    ("open_trap", 2.0),
    ("open_set", 1.0),
    ("standby_draw", 2.0),
    ("summon_draw", 3.0),
    ("summon_atk", 3.0),
    ("summon_guard", 2.0),
    ("battle_burn", 2.0),
    ("battle_draw", 2.0),
    ("fallen_draw", 2.0),
    ("revive", 2.0),
    ("deck_summon", 2.0),
    ("tribute_draw", 2.0),
    ("tribute_atk", 1.0),
    ("flip_draw", 2.0),
    ("gy_named", 2.0),
    ("spell_recover", 1.0),
    ("end_heal", 1.0),
];

/// A new effect for `deck` (card ids, one per copy; Main and Extra Deck),
/// made from `base` (the data's Pure Chaos). `None` for a Deck with
/// nothing to build on. `avoid`: the last effect's template, rolled again
/// only rarely (upstream: 0.15 of its weight).
pub fn generate(db: &CardDb, base: &SigilDef, deck: &[CardId], rng: &mut impl Rng, avoid: Option<&str>) -> Option<ChaosEffect> {
    roll(db, base, deck, rng, avoid, None)
}

/// An effect of the template `key` for `deck`, if the Deck has something
/// it can use (for tests and tools: every kind can be tried).
pub fn generate_chaos_template(db: &CardDb, base: &SigilDef, deck: &[CardId], rng: &mut impl Rng, key: &str) -> Option<ChaosEffect> {
    roll(db, base, deck, rng, None, Some(key))
}

fn roll(db: &CardDb, base: &SigilDef, deck: &[CardId], rng: &mut impl Rng, avoid: Option<&str>, only: Option<&str>) -> Option<ChaosEffect> {
    // Cards the database doesn't know are left out.
    let deck: Vec<CardId> = deck.iter().copied().filter(|&id| db.get(id).is_some()).collect();
    if deck.is_empty() {
        return None;
    }
    let ctx = Ctx::new(db, &deck);
    let mut options: Vec<(&str, f64, Vec<Pick>)> = CHAOS_TEMPLATES
        .iter()
        .filter(|(key, _)| only.is_none_or(|k| k == *key))
        .filter_map(|&(key, weight)| {
            let picks = ctx.worthwhile(ctx.needs(key));
            let weight = weight * if Some(key) == avoid { 0.15 } else { 1.0 };
            (!picks.is_empty()).then_some((key, weight, picks))
        })
        .collect();
    while !options.is_empty() {
        let i = choose(rng, &options.iter().map(|o| o.1).collect::<Vec<_>>());
        let (key, _, picks) = options.remove(i);
        let weights: Vec<f64> = picks.iter().map(|p| ctx.weight(p)).collect();
        let pick = &picks[choose(rng, &weights)];
        let mut sigil = base.clone();
        sigil.effect_text = None;
        let mut touches = ctx.build(key, pick, rng, &mut sigil);
        touches.sort_unstable();
        touches.dedup();
        if !touches.is_empty() {
            return Some(ChaosEffect { template: key.to_string(), sigil, touches });
        }
    }
    None
}

/// An index into `weights`, each that likely (upstream's `_choose`).
fn choose(rng: &mut impl Rng, weights: &[f64]) -> usize {
    let mut x = rng.r#gen::<f64>() * weights.iter().sum::<f64>();
    for (i, w) in weights.iter().enumerate() {
        x -= w;
        if x < 0.0 {
            return i;
        }
    }
    weights.len() - 1
}

/// One of `items`, at random.
fn one_of<T: Copy>(rng: &mut impl Rng, items: &[T]) -> T {
    items[rng.gen_range(0..items.len())]
}

// ---- Subjects: what part of the Deck an effect is about -------------------

/// A card kind subject (upstream's `KINDS`).
#[derive(Debug, Clone, Copy, PartialEq)]
enum Kind {
    Normal,
    Effect,
    Fusion,
    Ritual,
    /// Level 4 or lower.
    Low,
    /// Level 5 or higher.
    High,
}

#[derive(Debug, Clone, PartialEq)]
enum Of {
    Race(String),
    Attribute(String),
    /// Monsters whose name contains this (upstream: a set code).
    Archetype(String),
    Kind(Kind),
}

/// The monsters an effect is about, and the Deck's monsters (copies) it
/// covers.
#[derive(Debug, Clone)]
struct Subject {
    of: Of,
    /// "Warrior monsters".
    plural: String,
    /// "a Warrior monster".
    single: String,
    members: Vec<CardId>,
}

/// "a Warrior monster", "an EARTH monster", "an \"Ancient Gear\" monster".
fn with_article(word: &str) -> String {
    let first = word.trim_start_matches('"').chars().next().unwrap_or('x').to_ascii_uppercase();
    format!("{} {word}", if "AEIOU".contains(first) { "an" } else { "a" })
}

impl Subject {
    fn new(of: Of, plural: String, single: String, deck: &[(CardId, &CardData)]) -> Subject {
        let mut s = Subject { of, plural, single, members: Vec::new() };
        s.members = deck.iter().filter(|(_, c)| s.matches(c)).map(|(id, _)| *id).collect();
        s
    }

    fn kind(kind: Kind, deck: &[(CardId, &CardData)]) -> Subject {
        let (plural, single) = match kind {
            Kind::Normal => ("Normal Monsters", "a Normal Monster"),
            Kind::Effect => ("Effect Monsters", "an Effect Monster"),
            Kind::Fusion => ("Fusion Monsters", "a Fusion Monster"),
            Kind::Ritual => ("Ritual Monsters", "a Ritual Monster"),
            Kind::Low => ("Level 4 or lower monsters", "a Level 4 or lower monster"),
            Kind::High => ("Level 5 or higher monsters", "a Level 5 or higher monster"),
        };
        Subject::new(Of::Kind(kind), plural.into(), single.into(), deck)
    }

    fn matches(&self, c: &CardData) -> bool {
        c.is_monster()
            && match &self.of {
                Of::Race(r) => c.race.as_ref().is_some_and(|x| x.eq_ignore_ascii_case(r)),
                Of::Attribute(a) => c.attribute.as_ref().is_some_and(|x| x.eq_ignore_ascii_case(a)),
                // As a sigil's `names` match (case and all).
                Of::Archetype(n) => c.name.contains(n.as_str()),
                Of::Kind(Kind::Normal) => c.subtypes.contains(&Subtype::Normal),
                Of::Kind(Kind::Effect) => c.subtypes.contains(&Subtype::Effect),
                Of::Kind(Kind::Fusion) => c.subtypes.contains(&Subtype::Fusion),
                Of::Kind(Kind::Ritual) => c.subtypes.contains(&Subtype::Ritual),
                Of::Kind(Kind::Low) => (1..=4).contains(&c.level),
                Of::Kind(Kind::High) => c.level >= 5,
            }
    }

    /// "Warrior monster" (no article).
    fn bare(&self) -> &str {
        self.single.split_once(' ').map_or(self.single.as_str(), |(_, rest)| rest)
    }

    /// Its members that also match `filter`.
    fn cards(&self, db: &CardDb, filter: fn(&CardData) -> bool) -> Vec<CardId> {
        self.members.iter().copied().filter(|&id| db.get(id).is_some_and(filter)).collect()
    }

    /// A card filter for it (a monster, and its Type, Attribute ...), with
    /// `more` on top.
    fn filter(&self, more: Value) -> Value {
        let mut m: Map<String, Value> = match more {
            Value::Object(m) => m,
            _ => Map::new(),
        };
        m.insert("kind".into(), json!("monster"));
        let mut put = |k: &str, v: Value| {
            m.insert(k.into(), v);
        };
        match &self.of {
            Of::Race(r) => put("race", json!(r)),
            Of::Attribute(a) => put("attribute", json!(a)),
            Of::Archetype(n) => put("name_has", json!(n)),
            Of::Kind(Kind::Normal) => put("subtype", json!("normal")),
            Of::Kind(Kind::Effect) => put("subtype", json!("effect")),
            Of::Kind(Kind::Fusion) => put("subtype", json!("fusion")),
            Of::Kind(Kind::Ritual) => put("subtype", json!("ritual")),
            Of::Kind(Kind::Low) => {
                put("level_min", json!(1));
                put("level_max", json!(4));
            }
            Of::Kind(Kind::High) => put("level_min", json!(5)),
        }
        Value::Object(m)
    }

    /// Its face-up monsters on its owner's field.
    fn yours(&self) -> Value {
        self.filter(json!({"zone": ["monster"], "controller": "you", "face_up": true}))
    }

    /// Makes `s`'s main stat boost about these monsters.
    fn stat(&self, s: &mut SigilDef) {
        match &self.of {
            Of::Race(r) => s.races = vec![r.clone()],
            Of::Attribute(a) => s.attributes = vec![a.clone()],
            Of::Archetype(n) => s.names = vec![n.clone()],
            Of::Kind(Kind::Normal) => s.normal = true,
            Of::Kind(Kind::Effect) => s.subtypes = vec![Subtype::Effect],
            Of::Kind(Kind::Fusion) => s.subtypes = vec![Subtype::Fusion],
            Of::Kind(Kind::Ritual) => s.subtypes = vec![Subtype::Ritual],
            Of::Kind(Kind::Low) => s.level_max = Some(4),
            Of::Kind(Kind::High) => s.level_min = Some(5),
        }
    }

    fn is_kind(&self, kinds: &[Kind]) -> bool {
        matches!(self.of, Of::Kind(k) if kinds.contains(&k))
    }
}

/// What a template is built on.
#[derive(Debug, Clone)]
enum Pick {
    Subject(Subject),
    /// One card of the Deck.
    Named(CardId),
    /// Cards of the Deck (copies) of a kind: Spells, Flip monsters...
    Cards(Vec<CardId>),
}

// Upstream's card tests.
fn main_deck(c: &CardData) -> bool {
    !c.is_extra_deck()
}

/// Can't be Normal Summoned or Set (upstream's `_nomi`).
fn nomi(c: &CardData) -> bool {
    !c.can_normal_summon() || c.subtypes.contains(&Subtype::Ritual) || c.text.contains("Cannot be Normal Summoned")
}

fn summonable(c: &CardData) -> bool {
    main_deck(c) && !nomi(c)
}

fn low_summon(c: &CardData) -> bool {
    summonable(c)
        && (1..=4).contains(&c.level)
        && !c.text.contains("Cannot be Special Summoned")
        && !c.effects.iter().any(|e| e.trigger == Trigger::NoSpecial)
}

fn revivable(c: &CardData) -> bool {
    !nomi(c) || (c.subtypes.contains(&Subtype::Fusion) && !c.text.contains("must first be Fusion Summoned"))
}

fn strong(c: &CardData) -> bool {
    c.atk >= 1000
}

fn any_card(_: &CardData) -> bool {
    true
}

/// The name parts cards look for: those their effects look for
/// (`name_has`, `name_contains`) and those their texts quote ("a \"Harpie
/// Lady\" monster"). Upstream uses set codes, which the card data doesn't
/// have; Name Changer offers the parts effects and sigils look for
/// (`choice::archetypes`; Pure Chaos has no sigil data here, and card
/// effects mostly name cards by id, so the texts count too). Worked out
/// once for each database.
fn archetype_parts(db: &CardDb) -> Vec<String> {
    use std::sync::Mutex;
    static PARTS: Mutex<Option<(usize, Vec<String>)>> = Mutex::new(None);
    let ids = db.ids();
    let mut cache = PARTS.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((n, parts)) = cache.as_ref()
        && *n == ids.len()
    {
        return parts.clone();
    }
    fn walk(v: &Value, out: &mut Vec<String>) {
        match v {
            Value::Object(m) => {
                for (k, x) in m {
                    if let ("name_contains" | "name_has", Value::String(s)) = (k.as_str(), x) {
                        out.push(s.trim().to_string());
                    }
                    walk(x, out);
                }
            }
            Value::Array(a) => a.iter().for_each(|x| walk(x, out)),
            _ => {}
        }
    }
    let mut out = Vec::new();
    for &id in &ids {
        let Some(c) = db.get(id) else { continue };
        // Every other piece of the text between quotes is a quoted name.
        out.extend(c.text.split('"').skip(1).step_by(2).map(|s| s.trim().to_string()));
        if !c.effects.is_empty()
            && let Ok(v) = serde_json::to_value(&c.effects)
        {
            walk(&v, &mut out);
        }
    }
    out.retain(|s| s.chars().filter(|c| c.is_alphanumeric()).count() >= 3);
    out.sort();
    out.dedup();
    *cache = Some((ids.len(), out.clone()));
    out
}

/// The Deck and its subjects.
struct Ctx<'a> {
    db: &'a CardDb,
    deck: &'a [CardId],
    subjects: Vec<Subject>,
    /// The Deck's monster cards (copies).
    monsters: usize,
}

impl<'a> Ctx<'a> {
    fn new(db: &'a CardDb, deck: &'a [CardId]) -> Ctx<'a> {
        let cards: Vec<(CardId, &CardData)> = deck.iter().filter_map(|&id| db.get(id).map(|c| (id, c))).collect();
        let monsters: Vec<(CardId, &CardData)> = cards.iter().copied().filter(|(_, c)| c.is_monster()).collect();
        let mut races: Vec<String> = monsters
            .iter()
            .filter_map(|(_, c)| c.race.clone())
            .filter(|r| crate::effects::RACES.contains(&r.to_lowercase().as_str()))
            .collect();
        races.sort();
        races.dedup();
        let mut attrs: Vec<String> = monsters
            .iter()
            .filter_map(|(_, c)| c.attribute.clone())
            .filter(|a| crate::effects::ATTRIBUTES.contains(&a.to_lowercase().as_str()))
            .collect();
        attrs.sort();
        attrs.dedup();
        let mut subjects = Vec::new();
        for r in races {
            let label = race_label(&r);
            subjects.push(Subject::new(Of::Race(r), format!("{label} monsters"), with_article(&format!("{label} monster")), &monsters));
        }
        for a in attrs {
            let label = a.to_uppercase();
            subjects.push(Subject::new(Of::Attribute(a), format!("{label} monsters"), with_article(&format!("{label} monster")), &monsters));
        }
        // An archetype only where at least 2 different monsters of the Deck
        // carry its name (copies of one card are no archetype). Upstream:
        // any Deck card of the set code whose name carries the archetype's
        // name (then `_worthwhile` prefers 2 cards).
        let mut names: Vec<&str> = monsters.iter().map(|(_, c)| c.name.as_str()).collect();
        names.sort_unstable();
        names.dedup();
        if names.len() >= 2 {
            for part in archetype_parts(db) {
                if names.iter().filter(|n| n.contains(part.as_str())).count() < 2 {
                    continue;
                }
                let label = format!("\"{part}\" monster");
                subjects.push(Subject::new(Of::Archetype(part.clone()), format!("{label}s"), with_article(&label), &monsters));
            }
        }
        for k in [Kind::Normal, Kind::Effect, Kind::Fusion, Kind::Ritual, Kind::Low, Kind::High] {
            subjects.push(Subject::kind(k, &monsters));
        }
        subjects.retain(|s| !s.members.is_empty());
        Ctx { db, deck, subjects, monsters: monsters.len() }
    }

    fn card(&self, id: CardId) -> &CardData {
        self.db.get(id).expect("Deck cards are in the database")
    }

    /// How much of the Deck's monsters the subject covers: 0..1.
    fn share(&self, s: &Subject) -> f64 {
        if self.monsters == 0 { 0.0 } else { s.members.len() as f64 / self.monsters as f64 }
    }

    /// A number for a narrow (30% of the monsters or less), middling or
    /// broad subject: the narrower, the stronger.
    fn amount(&self, rng: &mut impl Rng, s: &Subject, narrow: &[i32], mid: &[i32], broad: &[i32]) -> i32 {
        let share = self.share(s);
        one_of(rng, if share <= 0.3 { narrow } else if share <= 0.6 { mid } else { broad })
    }

    /// Subjects with a member matching `filter`, covering at most `most` of
    /// the Deck's monsters, not of the kinds in `exclude`.
    fn subjects(&self, filter: fn(&CardData) -> bool, most: f64, exclude: &[Kind]) -> Vec<Pick> {
        self.subjects
            .iter()
            .filter(|s| !s.cards(self.db, filter).is_empty() && self.share(s) <= most && !s.is_kind(exclude))
            .cloned()
            .map(Pick::Subject)
            .collect()
    }

    /// Each card of the Deck matching `filter`, once.
    fn named(&self, filter: fn(&CardData) -> bool) -> Vec<Pick> {
        let mut seen = Vec::new();
        for &id in self.deck {
            if !seen.contains(&id) && filter(self.card(id)) {
                seen.push(id);
            }
        }
        seen.into_iter().map(Pick::Named).collect()
    }

    /// The Deck's cards matching `filter`, if there are at least `least`.
    fn count(&self, filter: impl Fn(&CardData) -> bool, least: usize) -> Vec<Pick> {
        let cards: Vec<CardId> = self.deck.iter().copied().filter(|&id| filter(self.card(id))).collect();
        if cards.len() >= least { vec![Pick::Cards(cards)] } else { Vec::new() }
    }

    /// What the template `key` can be built on.
    fn needs(&self, key: &str) -> Vec<Pick> {
        const MADE: &[Kind] = &[Kind::Fusion, Kind::Ritual];
        match key {
            "atk" | "def" | "while_weaken" | "per_gy" | "summon_atk" | "battle_burn" | "fallen_draw" | "end_heal" => {
                self.subjects(any_card, 1.0, &[])
            }
            "pierce" => self.subjects(strong, 1.0, &[]),
            "battle_proof" | "effect_proof" | "untargetable" | "standby_draw" | "summon_guard" | "battle_draw" => {
                self.subjects(any_card, 0.6, &[])
            }
            "extra_summon" | "summon_draw" => self.subjects(summonable, 1.0, MADE),
            "second_attack" => self.subjects(any_card, 0.3, &[]),
            "while_card" => self.named(CardData::is_monster),
            "open_search" => self.subjects(main_deck, 0.8, &[]),
            "open_named" | "gy_named" => self.named(main_deck),
            "open_spell" => self.count(|c| c.kind == CardKind::Spell, 3),
            "open_trap" => self.count(|c| c.kind == CardKind::Trap, 3),
            "open_set" => self.count(|c| !c.is_monster() && !c.subtypes.contains(&Subtype::Field), 4),
            "revive" => self.subjects(revivable, 1.0, &[]),
            "deck_summon" => self.subjects(low_summon, 0.8, &[Kind::Low, Kind::High, Kind::Fusion, Kind::Ritual]),
            "tribute_draw" | "tribute_atk" => self.count(|c| c.is_monster() && summonable(c) && c.level >= 5, 1),
            "flip_draw" => self.count(|c| c.subtypes.contains(&Subtype::Flip), 1),
            "spell_recover" => self.count(|c| c.kind == CardKind::Spell, 4),
            _ => Vec::new(),
        }
    }

    /// Subjects with 2 or more Deck cards when there are any (upstream's
    /// `_worthwhile`); named cards and card lists stay.
    fn worthwhile(&self, picks: Vec<Pick>) -> Vec<Pick> {
        let groups = picks.iter().filter(|p| matches!(p, Pick::Subject(_))).count();
        if groups == 0 {
            return picks;
        }
        let strong: Vec<Pick> = picks.iter().filter(|p| matches!(p, Pick::Subject(s) if s.members.len() >= 2)).cloned().collect();
        if strong.is_empty() { picks } else { strong }
    }

    /// A pick's chance: more copies, more often (a square root); archetypes
    /// most, card kinds least (upstream's `_weight`).
    fn weight(&self, pick: &Pick) -> f64 {
        match pick {
            Pick::Subject(s) => {
                let kind = match s.of {
                    Of::Archetype(_) => 2.5,
                    Of::Kind(_) => 0.6,
                    _ => 1.0,
                };
                kind * (s.members.len() as f64).sqrt()
            }
            Pick::Cards(_) => 1.0,
            Pick::Named(id) => (self.deck.iter().filter(|&&c| c == *id).count() as f64).sqrt(),
        }
    }

    /// Makes `sigil` the template `key` built on `pick`; the Deck cards it
    /// touches.
    fn build(&self, key: &str, pick: &Pick, rng: &mut impl Rng, sigil: &mut SigilDef) -> Vec<CardId> {
        match pick {
            Pick::Subject(s) => self.build_subject(key, s, rng, sigil),
            Pick::Named(id) => self.build_named(key, *id, rng, sigil),
            Pick::Cards(cards) => {
                build_cards(key, rng, sigil);
                cards.clone()
            }
        }
    }

    fn build_subject(&self, key: &str, s: &Subject, rng: &mut impl Rng, sigil: &mut SigilDef) -> Vec<CardId> {
        let (plural, single, bare) = (s.plural.as_str(), s.single.as_str(), s.bare());
        // The monster that caused the trigger is one of them, its owner's.
        let caused = s.filter(json!({"controller": "you"}));
        let mut touches = s.members.clone();
        let (effects, text) = match key {
            "atk" => {
                s.stat(sigil);
                sigil.atk = self.amount(rng, s, &[500, 600, 700], &[300, 400], &[200, 300]);
                return touches;
            }
            "def" => {
                s.stat(sigil);
                sigil.def = self.amount(rng, s, &[600, 800, 1000], &[400, 500], &[300, 400]);
                return touches;
            }
            "per_gy" => {
                s.stat(sigil);
                sigil.atk = self.amount(rng, s, &[100], &[100, 50], &[50]);
                sigil.per = Some(BoostPer::MonsterInGrave);
                return touches;
            }
            "pierce" => (
                json!([{"trigger": {"on": "passive"}, "statics": [{"static": "piercing_for", "filter": s.filter(json!({"controller": "you"}))}]}]),
                format!("If {single} you control attacks a Defense Position monster, inflict piercing battle damage to your opponent."),
            ),
            "battle_proof" => (
                json!([{"trigger": {"on": "passive"}, "statics": [{"static": "indestructible", "filter": s.filter(json!({"zone": ["monster"], "controller": "you"})), "battle": true}]}]),
                format!("{plural} you control cannot be destroyed by battle."),
            ),
            "effect_proof" => (
                json!([{"trigger": {"on": "passive"}, "statics": [{"static": "indestructible", "filter": s.filter(json!({"zone": ["monster"], "controller": "you"})), "effect": true}]}]),
                format!("{plural} you control cannot be destroyed by card effects."),
            ),
            "untargetable" => (
                json!([{"trigger": {"on": "passive"}, "statics": [{"static": "no_target", "filter": s.filter(json!({"zone": ["monster"], "controller": "you"})), "by": "opponent"}]}]),
                format!("{plural} you control cannot be targeted by your opponent's card effects."),
            ),
            "extra_summon" => {
                touches = s.cards(self.db, summonable);
                (
                    json!([{"trigger": {"on": "passive"}, "statics": [{"static": "extra_normal_summon_of", "filter": s.filter(json!({"controller": "you"}))}]}]),
                    format!("You can Normal Summon 1 {bare} in addition to your Normal Summon/Set. (You can only gain this effect once per turn.)"),
                )
            }
            "second_attack" => (
                json!([{"trigger": {"on": "passive"}, "statics": [{"static": "extra_attack_for", "filter": s.filter(json!({"zone": ["monster"], "controller": "you"}))}]}]),
                format!("{plural} you control can make a second attack during each Battle Phase."),
            ),
            "while_weaken" => {
                let n = self.amount(rng, s, &[400, 500], &[300, 400], &[200, 300]);
                (
                    json!([{"trigger": {"on": "passive"}, "statics": [{"static": "boost", "filter": {"zone": ["monster"], "controller": "opponent"}, "atk": -n, "needs": s.yours()}]}]),
                    format!("While you control a face-up {bare}, monsters your opponent controls lose {n} ATK."),
                )
            }
            "open_search" => {
                touches = s.cards(self.db, main_deck);
                sigil.start = vec![start(json!({"op": "to_hand", "filter": s.filter(json!({}))}))];
                // Upstream: the player chooses the card; here (as every
                // start sigil's) a random one.
                sigil.effect_text = Some(format!("At the start of the Duel: Add 1 random {bare} from your Deck to your hand."));
                return touches;
            }
            "standby_draw" => (
                json!([{"trigger": {"on": "standby"}, "condition": [{"if": "count", "filter": s.yours(), "min": 1}], "operation": [{"op": "draw", "count": 1}]}]),
                format!("During your Standby Phase, if you control a face-up {bare}: Draw 1 card."),
            ),
            "summon_draw" => {
                touches = s.cards(self.db, summonable);
                (
                    json!([{"trigger": {"on": "monster_normal_summoned"}, "once_per_turn_by_name": true, "condition": [{"if": "trigger_card", "filter": caused}], "operation": [{"op": "draw", "count": 1}]}]),
                    format!("Once per turn, when {single} is Normal Summoned to your field: Draw 1 card."),
                )
            }
            "summon_atk" => {
                let n = self.amount(rng, s, &[600, 800], &[400, 500], &[300]);
                (
                    json!([{"trigger": {"on": "any_monster_summoned"}, "condition": [{"if": "trigger_card", "filter": s.yours()}], "operation": [{"op": "boost_until_end", "what": {"select": "trigger_card"}, "atk": n, "lasts": "forever"}]}]),
                    format!("Each time {single} is Summoned to your field: That monster gains {n} ATK."),
                )
            }
            "summon_guard" => {
                let pierce = rng.r#gen::<f64>() < 0.5;
                let words = if pierce { "inflicts piercing battle damage to your opponent" } else { "cannot be destroyed by battle" };
                (
                    json!([{"trigger": {"on": "any_monster_summoned"}, "condition": [{"if": "trigger_card", "filter": s.yours()}], "operation": [{"op": "grant", "what": {"select": "trigger_card"}, "piercing": pierce, "battle_proof": !pierce}]}]),
                    format!("Each time {single} is Summoned to your field: That monster {words}."),
                )
            }
            "battle_burn" => {
                let n = self.amount(rng, s, &[500, 600], &[400], &[300]);
                (
                    json!([{"trigger": {"on": "monster_destroys_by_battle"}, "condition": [{"if": "trigger_card", "filter": caused}], "operation": [{"op": "damage", "to": "opponent", "amount": n}]}]),
                    format!("Each time {single} you control destroys an opponent's monster by battle: Inflict {n} damage to your opponent."),
                )
            }
            "battle_draw" => (
                json!([{"trigger": {"on": "monster_destroys_by_battle"}, "once_per_turn_by_name": true, "condition": [{"if": "trigger_card", "filter": caused}], "operation": [{"op": "draw", "count": 1}]}]),
                format!("Once per turn, if {single} you control destroys an opponent's monster by battle: Draw 1 card."),
            ),
            "fallen_draw" => (
                // Upstream: any monster destroyed by battle; here one sent to
                // the GY (a Token never gets there; it isn't in the Deck).
                json!([{"trigger": {"on": "whenever", "event": "monster_destroyed", "who": "you"}, "once_per_turn_by_name": true, "condition": [{"if": "trigger_card", "filter": s.filter(json!({"zone": ["grave"], "controller": "you", "grave": {"battle": true}}))}], "operation": [{"op": "draw", "count": 1}]}]),
                format!("Once per turn, if {single} you control is destroyed by battle: Draw 1 card."),
            ),
            "revive" => {
                touches = s.cards(self.db, revivable);
                let gy = s.filter(json!({"zone": ["grave"], "controller": "you", "summonable": true}));
                (
                    // Upstream: at the start of Main Phase 1, asked; here an
                    // effect used in Main Phase 1, once per Duel.
                    json!([{"trigger": {"on": "ignition"}, "once_per_duel": true, "phases": ["main1"], "condition": [{"if": "free_zones", "min": 1}, {"if": "count", "filter": gy, "min": 1}], "operation": [{"op": "pick", "name": "m", "filter": gy, "prompt": format!("Choose {single} in your GY to Special Summon"), "good": true}, {"op": "special_summon", "what": {"select": "chosen", "name": "m"}}]}]),
                    format!("Once per Duel, during your Main Phase 1, if {single} is in your GY: You can Special Summon 1 {bare} from your GY."),
                )
            }
            "deck_summon" => {
                touches = s.cards(self.db, low_summon);
                let deck = s.filter(json!({"zone": ["deck"], "controller": "you", "level_max": 4, "summonable": true}));
                (
                    json!([{"trigger": {"on": "standby"}, "optional": true, "once_per_duel": true, "condition": [{"if": "free_zones", "min": 1}, {"if": "count", "filter": deck, "min": 1}], "operation": [{"op": "special_summon", "what": {"select": "random", "filter": deck}}]}]),
                    format!("Once per Duel, during your Standby Phase: You can Special Summon 1 random Level 4 or lower {bare} from your Deck."),
                )
            }
            "end_heal" => {
                let n = one_of(rng, &[300, 500, 700]);
                (
                    json!([{"trigger": {"on": "end_phase"}, "condition": [{"if": "your_turn"}, {"if": "count", "filter": s.yours(), "min": 1}], "operation": [{"op": "recover", "to": "you", "amount": n}]}]),
                    format!("During your End Phase, if you control a face-up {bare}: Gain {n} LP."),
                )
            }
            _ => return Vec::new(),
        };
        sigil.effects = decls(effects);
        sigil.effect_text = Some(text);
        touches
    }

    fn build_named(&self, key: &str, id: CardId, rng: &mut impl Rng, sigil: &mut SigilDef) -> Vec<CardId> {
        let name = format!("\"{}\"", self.card(id).name);
        let (effects, text) = match key {
            "while_card" => {
                let n = one_of(rng, &[300, 400, 500]);
                (
                    json!([{"trigger": {"on": "passive"}, "statics": [{"static": "boost", "filter": {"zone": ["monster"], "controller": "you"}, "atk": n, "needs": {"zone": ["monster"], "controller": "you", "face_up": true, "ids": [id]}}]}]),
                    format!("While you control a face-up {name}, monsters you control gain {n} ATK."),
                )
            }
            "open_named" => {
                sigil.start = vec![start(json!({"op": "to_hand", "filter": {"ids": [id]}}))];
                sigil.effect_text = Some(format!("At the start of the Duel: Add 1 {name} from your Deck to your hand."));
                return vec![id];
            }
            "gy_named" => {
                let gy = json!({"zone": ["grave"], "controller": "you", "ids": [id]});
                (
                    // Upstream: at the start of Main Phase 1, asked; here an
                    // effect used in Main Phase 1, once per Duel.
                    json!([{"trigger": {"on": "ignition"}, "once_per_duel": true, "phases": ["main1"], "condition": [{"if": "count", "filter": gy, "min": 1}], "operation": [{"op": "pick", "name": "c", "filter": gy, "prompt": format!("Choose {name} in your GY to add to your hand"), "good": true}, {"op": "add_to_hand", "what": {"select": "chosen", "name": "c"}}]}]),
                    format!("Once per Duel, during your Main Phase 1, if {name} is in your GY: You can add 1 {name} from your GY to your hand."),
                )
            }
            _ => return Vec::new(),
        };
        sigil.effects = decls(effects);
        sigil.effect_text = Some(text);
        vec![id]
    }
}

fn build_cards(key: &str, rng: &mut impl Rng, sigil: &mut SigilDef) {
    let (effects, text) = match key {
        "open_spell" | "open_trap" => {
            let kind = if key == "open_spell" { "Spell" } else { "Trap" };
            sigil.start = vec![start(json!({"op": "to_hand", "filter": {"kind": kind.to_lowercase()}}))];
            sigil.effect_text = Some(format!("At the start of the Duel: Add 1 random {kind} from your Deck to your hand."));
            return;
        }
        "open_set" => {
            sigil.start = vec![start(json!({"op": "set", "filter": {"kind_not": "monster", "subtype_not": "field"}}))];
            sigil.effect_text = Some("At the start of the Duel: Set 1 random Spell/Trap from your Deck, except a Field Spell.".into());
            return;
        }
        "tribute_draw" => (
            json!([{"trigger": {"on": "monster_normal_summoned"}, "condition": [{"if": "trigger_card", "filter": {"controller": "you", "tributes_min": 1}}], "operation": [{"op": "draw", "count": 1}]}]),
            "Each time you Tribute Summon a monster: Draw 1 card.".to_string(),
        ),
        "tribute_atk" => {
            let n = one_of(rng, &[500, 700]);
            (
                json!([{"trigger": {"on": "monster_normal_summoned"}, "condition": [{"if": "trigger_card", "filter": {"controller": "you", "tributes_min": 1}}], "operation": [{"op": "boost_until_end", "what": {"select": "trigger_card"}, "atk": n, "lasts": "forever"}]}]),
                format!("Each time you Tribute Summon a monster: That monster gains {n} ATK."),
            )
        }
        "flip_draw" => (
            json!([{"trigger": {"on": "whenever", "event": "monster_flipped", "who": "you"}, "once_per_turn_by_name": true, "operation": [{"op": "draw", "count": 1}]}]),
            "Once per turn, if a monster you control is flipped face-up: Draw 1 card.".to_string(),
        ),
        "spell_recover" => {
            let gy = json!({"zone": ["grave"], "controller": "you", "kind": "spell"});
            (
                json!([{"trigger": {"on": "end_phase"}, "optional": true, "once_per_duel": true, "condition": [{"if": "your_turn"}, {"if": "count", "filter": gy, "min": 1}], "operation": [{"op": "add_to_hand", "what": {"select": "random", "filter": gy}}]}]),
                "Once per Duel, during your End Phase: You can add 1 random Spell from your GY to your hand.".to_string(),
            )
        }
        _ => return,
    };
    sigil.effects = decls(effects);
    sigil.effect_text = Some(text);
}

/// Effects written as sigil data (the same JSON as the sigil files).
fn decls(v: Value) -> Vec<EffectDecl> {
    serde_json::from_value(v).expect("Pure Chaos's effects are valid")
}

fn start(v: Value) -> StartOp {
    serde_json::from_value(v).expect("Pure Chaos's start op is valid")
}
