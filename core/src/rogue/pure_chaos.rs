//! Pure Chaos (upstream's `pure_chaos.py`): a sigil whose effect is rolled
//! for the run's current Deck (Main and Extra), and rolled again after
//! every duel. Each effect touches at least one card really in the Deck (a
//! Type, Attribute, archetype, card kind, Level or one named card), and only
//! helps its owner. What it does in a Duel is YGOScript, written here as it
//! is rolled, kept in the run's save and in the Duel's config, and compiled
//! as the Duel starts (`CardDb::insert_sigil_source`).

use rand::Rng;
use serde::{Deserialize, Serialize};

use crate::card::{CardData, CardDb, CardId, CardKind, Subtype};

use crate::script::card_ident;

use super::sigil::{BoostPer, SigilDef, race_label};

/// Pure Chaos's rolled effect (upstream's `run['pure_chaos']`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ChaosEffect {
    /// The kind of effect (upstream's `TEMPLATES` key: `atk`, `open_named`...).
    pub template: String,
    /// Pure Chaos with this effect: its `script`, its text, and its stat
    /// boost for the trunk (the rest is the data's Pure Chaos).
    pub sigil: SigilDef,
    /// The Deck's cards it works with (ids, each once).
    pub touches: Vec<CardId>,
    /// The Attribute it is about, if it is about one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attribute: Option<String>,
}

impl ChaosEffect {
    /// Whether it still works with `deck` (a card it touches is in it).
    pub fn touches_deck(&self, deck: &[CardId]) -> bool {
        deck.iter().any(|id| self.touches.contains(id))
    }

    /// Whether the Deck's monsters still have the Attribute it is about,
    /// when Transplant sigils give them `attributes` (upstream's
    /// `_lost_attribute`).
    pub fn keeps_attribute(&self, attributes: &[String]) -> bool {
        attributes.is_empty() || self.attribute.as_ref().is_none_or(|a| attributes.iter().any(|b| b.eq_ignore_ascii_case(a)))
    }

    /// Whether it has a script that compiles: not one rolled before there
    /// were any, or by a version of the game that wrote them differently.
    pub fn compiles(&self, db: &CardDb) -> bool {
        self.sigil.script.as_ref().is_some_and(|s| db.check_sigil_source(s).is_ok())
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
/// only rarely (upstream: 0.15 of its weight). `attributes`: those the run's
/// Transplant sigils give every monster of the Deck, in place of its own.
pub fn generate(db: &CardDb, base: &SigilDef, deck: &[CardId], rng: &mut impl Rng, avoid: Option<&str>, attributes: &[String]) -> Option<ChaosEffect> {
    roll(db, base, deck, rng, avoid, None, attributes)
}

/// An effect of the template `key` for `deck`, if the Deck has something
/// it can use (for tests and tools: every kind can be tried).
pub fn generate_chaos_template(db: &CardDb, base: &SigilDef, deck: &[CardId], rng: &mut impl Rng, key: &str) -> Option<ChaosEffect> {
    roll(db, base, deck, rng, None, Some(key), &[])
}

fn roll(db: &CardDb, base: &SigilDef, deck: &[CardId], rng: &mut impl Rng, avoid: Option<&str>, only: Option<&str>, attributes: &[String]) -> Option<ChaosEffect> {
    // Cards the database doesn't know are left out.
    let deck: Vec<CardId> = deck.iter().copied().filter(|&id| db.get(id).is_some()).collect();
    if deck.is_empty() {
        return None;
    }
    let ctx = Ctx::new(db, &deck, attributes);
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
        let attribute = match pick {
            Pick::Subject(Subject { of: Of::Attribute(a), .. }) => Some(a.to_lowercase()),
            _ => None,
        };
        let e = ChaosEffect { template: key.to_string(), sigil, touches, attribute };
        // Another, should a script not compile (a card name scripts can't
        // write).
        if !e.touches.is_empty() && e.compiles(db) {
            return Some(e);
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
    fn new(db: &CardDb, of: Of, plural: String, single: String, deck: &[(CardId, &CardData)]) -> Subject {
        let mut s = Subject { of, plural, single, members: Vec::new() };
        s.members = deck.iter().filter(|(id, c)| s.matches(db, *id, c)).map(|(id, _)| *id).collect();
        s
    }

    fn kind(db: &CardDb, kind: Kind, deck: &[(CardId, &CardData)]) -> Subject {
        let (plural, single) = match kind {
            Kind::Normal => ("Normal Monsters", "a Normal Monster"),
            Kind::Effect => ("Effect Monsters", "an Effect Monster"),
            Kind::Fusion => ("Fusion Monsters", "a Fusion Monster"),
            Kind::Ritual => ("Ritual Monsters", "a Ritual Monster"),
            Kind::Low => ("Level 4 or lower monsters", "a Level 4 or lower monster"),
            Kind::High => ("Level 5 or higher monsters", "a Level 5 or higher monster"),
        };
        Subject::new(db, Of::Kind(kind), plural.into(), single.into(), deck)
    }

    fn matches(&self, db: &CardDb, id: CardId, c: &CardData) -> bool {
        c.is_monster()
            && match &self.of {
                Of::Race(r) => c.race.as_ref().is_some_and(|x| x.eq_ignore_ascii_case(r)),
                Of::Attribute(a) => c.attribute.as_ref().is_some_and(|x| x.eq_ignore_ascii_case(a)),
                // As scripts look for it.
                Of::Archetype(n) => db.is_archetype(id, n),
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

    /// A YGOScript filter for it.
    fn filter(&self) -> String {
        match &self.of {
            Of::Race(r) => format!("monster & race == {}", constant(r)),
            Of::Attribute(a) => format!("monster & attribute == {}", constant(a)),
            Of::Archetype(n) => format!("monster & archetype(\"{n}\")"),
            Of::Kind(Kind::Normal) => "monster & normal".into(),
            Of::Kind(Kind::Effect) => "monster & effect".into(),
            Of::Kind(Kind::Fusion) => "monster & fusion".into(),
            Of::Kind(Kind::Ritual) => "monster & ritual".into(),
            Of::Kind(Kind::Low) => "monster & level <= 4".into(),
            Of::Kind(Kind::High) => "monster & level >= 5".into(),
        }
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

/// A Type or Attribute as scripts write it: `BEAST_WARRIOR`.
fn constant(name: &str) -> String {
    name.to_uppercase().replace([' ', '-'], "_")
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
    let mut out = Vec::new();
    for &id in &ids {
        let Some(c) = db.get(id) else { continue };
        // Every other piece of the text between quotes is a quoted name.
        out.extend(c.text.split('"').skip(1).step_by(2).map(|s| s.trim().to_string()));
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
    fn new(db: &'a CardDb, deck: &'a [CardId], attributes: &[String]) -> Ctx<'a> {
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
            subjects.push(Subject::new(db, Of::Race(r), format!("{label} monsters"), with_article(&format!("{label} monster")), &monsters));
        }
        // Transplant sigils: every monster has theirs, none its own.
        if !attributes.is_empty() {
            attrs = attributes.to_vec();
            attrs.sort();
        }
        for a in attrs {
            let label = a.to_uppercase();
            let mut s = Subject::new(db, Of::Attribute(a), format!("{label} monsters"), with_article(&format!("{label} monster")), &monsters);
            if !attributes.is_empty() {
                s.members = monsters.iter().map(|(id, _)| *id).collect();
            }
            subjects.push(s);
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
                subjects.push(Subject::new(db, Of::Archetype(part.clone()), format!("{label}s"), with_article(&label), &monsters));
            }
        }
        for k in [Kind::Normal, Kind::Effect, Kind::Fusion, Kind::Ritual, Kind::Low, Kind::High] {
            subjects.push(Subject::kind(db, k, &monsters));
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
        let (plural, single, bare, f) = (s.plural.as_str(), s.single.as_str(), s.bare(), s.filter());
        let mut touches = s.members.clone();
        // A lasting effect.
        let lasting = |rule: String| format!("continuous: [ {rule} ];");
        // "If you control a face-up X".
        let have = format!("count(face_up & {f}, $user.monster_zone) > 0");
        // The monster Summoned is one of them.
        let came = format!("count(face_up & {f}, $event.cards) > 0");
        let these = format!("all(face_up & controlled & {f}, $event.cards)");
        let (body, text) = match key {
            // Stat boosts: worded as the other sigils', and kept as numbers
            // for the trunk.
            "atk" | "def" | "per_gy" => {
                s.stat(sigil);
                let mut per = "";
                match key {
                    "atk" => sigil.atk = self.amount(rng, s, &[500, 600, 700], &[300, 400], &[200, 300]),
                    "def" => sigil.def = self.amount(rng, s, &[600, 800, 1000], &[400, 500], &[300, 400]),
                    _ => {
                        sigil.atk = self.amount(rng, s, &[100], &[100, 50], &[50]);
                        sigil.per = Some(BoostPer::MonsterInGrave);
                        per = ", per = count(monster, $user.graveyard)";
                    }
                }
                let body = lasting(format!("boost({f} & controlled, {}, {}{per})", sigil.atk, sigil.def));
                sigil.script = Some(script(&sigil.text(), &body));
                return touches;
            }
            "pierce" => (
                lasting(format!("piercing(face_up & controlled & {f})")),
                format!("If {single} you control attacks a Defense Position monster, inflict piercing battle damage to your opponent."),
            ),
            "battle_proof" => (lasting(format!("cannot_be_destroyed_by_battle(controlled & {f})")), format!("{plural} you control cannot be destroyed by battle.")),
            "effect_proof" => (lasting(format!("cannot_be_destroyed_by_effects(controlled & {f})")), format!("{plural} you control cannot be destroyed by card effects.")),
            "untargetable" => (
                lasting(format!("opponent_cannot_target(controlled & {f})")),
                format!("{plural} you control cannot be targeted by your opponent's card effects."),
            ),
            "extra_summon" => {
                touches = s.cards(self.db, summonable);
                (
                    format!("limit: once_per_turn; continuous: [ additional_normal_summon(owned & {f}) ];"),
                    format!("You can Normal Summon 1 {bare} in addition to your Normal Summon/Set. (You can only gain this effect once per turn.)"),
                )
            }
            "second_attack" => (lasting(format!("second_attack(face_up & controlled & {f})")), format!("{plural} you control can make a second attack during each Battle Phase.")),
            "while_weaken" => {
                let n = self.amount(rng, s, &[400, 500], &[300, 400], &[200, 300]);
                (
                    lasting(format!("boost(monster & !controlled, -{n}, 0, while = {have})")),
                    format!("While you control a face-up {bare}, monsters your opponent controls lose {n} ATK."),
                )
            }
            "open_search" => {
                touches = s.cards(self.db, main_deck);
                (search(&f), format!("At the start of the Duel: Add 1 {bare} from your Deck to your hand."))
            }
            "standby_draw" => (
                format!("condition: [ during($user.standby_phase), {have} ]; resolve: [ draw($user, 1) ];"),
                format!("During your Standby Phase, if you control a face-up {bare}: Draw 1 card."),
            ),
            "summon_draw" => {
                touches = s.cards(self.db, summonable);
                (
                    format!("condition: [ when(summoned($user, NORMAL)), {came} ]; limit: once_per_turn; resolve: [ draw($user, 1) ];"),
                    format!("Once per turn, when {single} is Normal Summoned to your field: Draw 1 card."),
                )
            }
            "summon_atk" => {
                let n = self.amount(rng, s, &[600, 800], &[400, 500], &[300]);
                (
                    format!("condition: [ when(summoned($user, NORMAL | FLIP | SPECIAL)), {came} ]; resolve: [ boost({these}, {n}, 0, until = face_up) ];"),
                    format!("Each time {single} is Summoned to your field: That monster gains {n} ATK."),
                )
            }
            "summon_guard" => {
                let (gift, words) = if rng.r#gen::<f64>() < 0.5 {
                    ("piercing_while_face_up", "inflicts piercing battle damage to your opponent")
                } else {
                    ("battle_proof_while_face_up", "cannot be destroyed by battle")
                };
                (
                    format!("condition: [ when(summoned($user, NORMAL | FLIP | SPECIAL)), {came} ]; resolve: [ {gift}({these}) ];"),
                    format!("Each time {single} is Summoned to your field: That monster {words}."),
                )
            }
            "battle_burn" => {
                let n = self.amount(rng, s, &[500, 600], &[400], &[300]);
                (
                    format!("condition: [ when(destroys_by_battle($user.monster_zone)), count({f}, $event.by) > 0 ]; resolve: [ damage($opp, {n}) ];"),
                    format!("Each time {single} you control destroys an opponent's monster by battle: Inflict {n} damage to your opponent."),
                )
            }
            "battle_draw" => (
                format!("condition: [ when(destroys_by_battle($user.monster_zone)), count({f}, $event.by) > 0 ]; limit: once_per_turn; resolve: [ draw($user, 1) ];"),
                format!("Once per turn, if {single} you control destroys an opponent's monster by battle: Draw 1 card."),
            ),
            "fallen_draw" => (
                format!("condition: [ when(monster_destroyed($user, by = battle)), count({f}, $event.card) > 0 ]; limit: once_per_turn; resolve: [ draw($user, 1) ];"),
                format!("Once per turn, if {single} you control is destroyed by battle: Draw 1 card."),
            ),
            "revive" => {
                touches = s.cards(self.db, revivable);
                let ask = format!("Special Summon 1 {bare} from your GY?");
                (
                    format!(
                        "{} condition: [ during($user.main_phase_1_start), free_zones($user) > 0, count({f} & summonable, $user.graveyard) > 0 ]; limit: once_per_duel;
        resolve: [ special_summon(select({f} & summonable, 1, $user.graveyard, select = true)) ];",
                        you_can(&ask)
                    ),
                    format!("Once per Duel, at the start of your Main Phase 1, if {single} is in your GY: You can Special Summon 1 {bare} from your GY."),
                )
            }
            "deck_summon" => {
                touches = s.cards(self.db, low_summon);
                let ask = format!("Special Summon 1 random Level 4 or lower {bare} from your Deck?");
                (
                    format!(
                        "{} condition: [ during($user.standby_phase), free_zones($user) > 0, count({f} & level <= 4 & summonable, $user.deck) > 0 ]; limit: once_per_duel;
        resolve: [ special_summon(random({f} & level <= 4 & summonable, 1, $user.deck), position = attack), shuffle_deck($user) ];",
                        you_can(&ask)
                    ),
                    format!("Once per Duel, during your Standby Phase: You can Special Summon 1 random Level 4 or lower {bare} from your Deck."),
                )
            }
            "end_heal" => {
                let n = one_of(rng, &[300, 500, 700]);
                (
                    format!("condition: [ during($user.end_phase), {have} ]; resolve: [ gain_lp($user, {n}) ];"),
                    format!("During your End Phase, if you control a face-up {bare}: Gain {n} LP."),
                )
            }
            _ => return Vec::new(),
        };
        write(sigil, text, &body);
        touches
    }

    fn build_named(&self, key: &str, id: CardId, rng: &mut impl Rng, sigil: &mut SigilDef) -> Vec<CardId> {
        let name = format!("\"{}\"", self.card(id).name);
        let f = format!("name == {}", card_ident(&self.card(id).name));
        let (body, text) = match key {
            "while_card" => {
                let n = one_of(rng, &[300, 400, 500]);
                (
                    format!("continuous: [ boost(controlled, {n}, 0, while = count(face_up & {f}, $user.monster_zone) > 0) ];"),
                    format!("While you control a face-up {name}, monsters you control gain {n} ATK."),
                )
            }
            // Every copy is the same: there is nothing to choose.
            "open_named" => (
                format!(
                    "condition: [ when(duel_start()), count({f} & addable, $user.deck) > 0 ];
        resolve: [ add_to_hand(random({f} & addable, 1, $user.deck)), shuffle_deck($user) ];"
                ),
                format!("At the start of the Duel: Add 1 {name} from your Deck to your hand."),
            ),
            "gy_named" => (
                format!(
                    "{} condition: [ during($user.main_phase_1_start), count({f} & addable, $user.graveyard) > 0 ]; limit: once_per_duel;
        resolve: [ add_to_hand(random({f} & addable, 1, $user.graveyard)) ];",
                    you_can(&format!("Add 1 {name} from your GY to your hand?"))
                ),
                format!("Once per Duel, at the start of your Main Phase 1, if {name} is in your GY: You can add 1 {name} from your GY to your hand."),
            ),
            _ => return Vec::new(),
        };
        write(sigil, text, &body);
        vec![id]
    }
}

fn build_cards(key: &str, rng: &mut impl Rng, sigil: &mut SigilDef) {
    let (body, text) = match key {
        "open_spell" => (search("spell"), "At the start of the Duel: Add 1 Spell from your Deck to your hand.".to_string()),
        "open_trap" => (search("trap"), "At the start of the Duel: Add 1 Trap from your Deck to your hand.".to_string()),
        "open_set" => (
            "condition: [ when(duel_start()), free_spell_trap_zones($user) > 0, count((spell | trap) & !field, $user.deck) > 0 ];
        resolve: [ set_card(random((spell | trap) & !field, 1, $user.deck)), shuffle_deck($user) ];"
                .to_string(),
            "At the start of the Duel: Set 1 random Spell/Trap from your Deck, except a Field Spell.".to_string(),
        ),
        "tribute_draw" => (
            "condition: [ when(summoned($user, TRIBUTE)) ]; resolve: [ draw($user, 1) ];".to_string(),
            "Each time you Tribute Summon a monster: Draw 1 card.".to_string(),
        ),
        "tribute_atk" => {
            let n = one_of(rng, &[500, 700]);
            (
                format!("condition: [ when(summoned($user, TRIBUTE)) ]; resolve: [ boost($event.card, {n}, 0, until = face_up) ];"),
                format!("Each time you Tribute Summon a monster: That monster gains {n} ATK."),
            )
        }
        "flip_draw" => (
            "condition: [ when(monster_flipped($user)) ]; limit: once_per_turn; resolve: [ draw($user, 1) ];".to_string(),
            "Once per turn, if a monster you control is flipped face-up: Draw 1 card.".to_string(),
        ),
        "spell_recover" => (
            format!(
                "{} condition: [ during($user.end_phase), count(spell & addable, $user.graveyard) > 0 ]; limit: once_per_duel;
        resolve: [ add_to_hand(random(spell & addable, 1, $user.graveyard)) ];",
                you_can("Add 1 random Spell from your GY to your hand?")
            ),
            "Once per Duel, during your End Phase: You can add 1 random Spell from your GY to your hand.".to_string(),
        ),
        _ => return,
    };
    write(sigil, text, &body);
}

/// "Add 1 X from your Deck to your hand", its player choosing it.
fn search(filter: &str) -> String {
    format!(
        "condition: [ when(duel_start()), count({filter} & addable, $user.deck) > 0 ];
        resolve: [ add_to_hand(select({filter} & addable, 1, $user.deck, select = true)), shuffle_deck($user) ];"
    )
}

/// "You can": the question.
fn you_can(prompt: &str) -> String {
    format!("optional: true; prompt: {};", quoted(prompt))
}

/// Gives `sigil` its text, and the script that does it.
fn write(sigil: &mut SigilDef, text: String, body: &str) {
    sigil.script = Some(script(&text, body));
    sigil.effect_text = Some(text);
}

/// The YGOScript of a sigil whose one effect reads `text`.
fn script(text: &str, body: &str) -> String {
    format!("sigil pure_chaos {{\n    effect {{\n        label: {};\n        {body}\n    }}\n}}\n", quoted(text))
}

/// `text` as a YGOScript string.
fn quoted(text: &str) -> String {
    format!("\"{}\"", text.replace('\\', "\\\\").replace('"', "\\\""))
}
