//! Spirit Mode's own packs (`assets/data/spirit/packs.json`, made by
//! `tools/spirit/make_packs.py`; the design is `docs/spirit/PACKS.md`).
//!
//! A pack is a **half**, or one with the share of a second. There are
//! thousands of pairs, so they are not among [`CardDb::sets`]:
//! [`CardDb::set`] builds the one a code names when it is first asked for.
//! `spirit:armory` is Armory alone, `spirit:armory+veto` Armory with Veto's
//! share, and `spirit:armory+?` Armory with any second half, which only a
//! Duel Spirit's starting packs name ([`Halves::settle`] picks it).

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::Path;
use std::sync::OnceLock;

use rand::Rng;
use serde::Deserialize;

use crate::card::{CardData, CardDb, CardId, CardKind, CardSet, Rarity, SetKind, Subtype};
use crate::DuelError;

/// What a pack's code starts with.
const PREFIX: &str = "spirit:";
/// The second half of a starting pack that is picked as it is opened.
const ANY: &str = "?";
/// How many of a hundred packs are pure.
const PURE: u32 = 10;
/// Cards drawn at least this often are why their pack is bought.
const CHASE: f64 = 10.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum HalfKind {
    Type,
    Archetype,
    Spell,
    Trap,
    /// A Duel Spirit's: never a second half.
    Spirit,
}

/// A card of a half.
#[derive(Debug, Clone, Deserialize)]
struct Row {
    id: CardId,
    name: String,
    rarity: Rarity,
    #[serde(default = "one")]
    weight: f64,
    /// It comes with the half when that is second.
    #[serde(default)]
    share: bool,
    /// Its picture's art key, if not the usual one.
    #[serde(default)]
    art: Option<String>,
    #[serde(default)]
    plain: bool,
    #[serde(default)]
    staple: bool,
    #[serde(default)]
    extra: bool,
}

fn one() -> f64 {
    1.0
}

impl Row {
    /// One of the half's 60, not put with them.
    fn themed(&self) -> bool {
        !(self.plain || self.staple || self.extra)
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct Half {
    pub id: String,
    pub name: String,
    pub kind: HalfKind,
    /// A Duel Spirit's that isn't in the game yet: in no shop.
    #[serde(default)]
    pub draft: bool,
    /// What a Deck card says about wanting this half, by tag ([`tags`]).
    #[serde(default)]
    fits: HashMap<String, f64>,
    cards: Vec<Row>,
}

/// How the shop's second pack follows the Deck.
#[derive(Debug, Clone, Deserialize)]
struct ShopRule {
    /// The chance that it does, in percent, after Duel 1, 2, ...
    follow: Vec<u32>,
    power: f64,
    /// No half's chance is over this, in percent.
    most: f64,
    own: f64,
}

#[derive(Debug, Deserialize)]
struct File {
    shop: ShopRule,
    halves: Vec<Half>,
}

/// Every half, and the packs made of them so far.
#[derive(Debug)]
pub struct Halves {
    rule: ShopRule,
    halves: Vec<Half>,
    /// By first half, then second: none, any, or a half.
    sets: Vec<OnceLock<CardSet>>,
}

/// What a shop is rolled for ([`Halves::shop`]).
pub struct ShopFor<'a> {
    /// The player's Duel Spirit.
    pub spirit: &'a str,
    /// Copies of each card in the Deck.
    pub deck: &'a BTreeMap<CardId, u32>,
    /// The Duel just won, from 1; `None` for a reroll, which follows nothing.
    pub duel: Option<u32>,
    /// The third pack is the Spirit's.
    pub own: bool,
    /// The first pack, if a path promised one.
    pub first: Option<&'a str>,
    pub count: usize,
}

impl Halves {
    /// Read `packs.json`. Every card must be in `db`.
    pub fn load(path: &Path, db: &CardDb) -> Result<Self, DuelError> {
        let bad = |msg: String| DuelError::CustomPack(format!("{}: {msg}", path.display()));
        let file: File = serde_json::from_str(&crate::plat::fs::read_to_string(path)?).map_err(|e| bad(e.to_string()))?;
        if file.shop.follow.is_empty() {
            return Err(bad("shop: no `follow`".into()));
        }
        let mut ids = HashSet::new();
        for h in &file.halves {
            if !ids.insert(h.id.as_str()) {
                return Err(bad(format!("{} is there twice", h.id)));
            }
            if let Some(c) = h.cards.iter().find(|c| db.get(c.id).is_none()) {
                return Err(bad(format!("{}: {} ({}) is not in the card database", h.id, c.name, c.id)));
            }
        }
        let n = file.halves.len();
        Ok(Self { rule: file.shop, sets: (0..n * (n + 2)).map(|_| OnceLock::new()).collect(), halves: file.halves })
    }

    pub fn halves(&self) -> &[Half] {
        &self.halves
    }

    fn at(&self, id: &str) -> Option<usize> {
        self.halves.iter().position(|h| h.id == id)
    }

    /// The pack `code` names, if it is one of these.
    pub fn set(&self, code: &str) -> Option<&CardSet> {
        let (first, second) = parts(code)?;
        let a = self.at(first)?;
        let slot = match second {
            None => 0,
            Some(ANY) => 1,
            Some(b) => self.at(b).filter(|&b| b != a && self.halves[b].kind != HalfKind::Spirit)? + 2,
        };
        Some(self.sets[a * (self.halves.len() + 2) + slot].get_or_init(|| self.build(code, a, slot)))
    }

    fn build(&self, code: &str, a: usize, slot: usize) -> CardSet {
        let first = &self.halves[a];
        let second = slot.checked_sub(2).map(|b| &self.halves[b]);
        let mut rows: Vec<&Row> = first.cards.iter().collect();
        if let Some(b) = second {
            let have: HashSet<CardId> = rows.iter().map(|c| c.id).collect();
            rows.extend(b.cards.iter().filter(|c| c.share && !have.contains(&c.id)));
        }
        let name = match (slot, second) {
            (1, _) => format!("{} + Random", first.name),
            (_, Some(b)) => format!("{} + {}", first.name, b.name),
            _ => first.name.clone(),
        };
        CardSet {
            code: code.to_string(),
            name,
            kind: SetKind::Pack,
            pack_image: format!("spirit/{}_{}.webp", first.id, if slot == 0 { "pure" } else { "first" }),
            pack_over: second.map(|b| format!("spirit/{}_second.webp", b.id)),
            pack_size: 9,
            cards: rows.iter().map(|c| (c.id, c.rarity)).collect(),
            // A set's weights are in hundredths (`PackRules::weight`).
            weights: rows.iter().map(|c| (c.id, c.weight * 100.0)).collect(),
            arts: rows.iter().filter_map(|c| Some((c.id, c.art.clone()?))).collect(),
            shop: Some(true),
            ..CardSet::default()
        }
    }

    /// The halves a pack may be made of first.
    fn firsts(&self) -> impl Iterator<Item = &Half> {
        self.halves.iter().filter(|h| !h.draft)
    }

    /// Those that may come second.
    fn seconds(&self) -> impl Iterator<Item = &Half> {
        self.firsts().filter(|h| h.kind != HalfKind::Spirit)
    }

    /// A second half for `first`, none of `not`.
    fn second(&self, first: &str, not: &[&str], rng: &mut impl Rng) -> Option<&Half> {
        let pool: Vec<&Half> = self.seconds().filter(|h| h.id != first && !not.contains(&h.id.as_str())).collect();
        (!pool.is_empty()).then(|| pool[rng.gen_range(0..pool.len())])
    }

    /// A pack with this first half: pure one time in ten, else with any
    /// second.
    fn pack(&self, first: &str, rng: &mut impl Rng) -> String {
        let second = if rng.gen_range(0..100) < PURE { None } else { self.second(first, &[], rng) };
        second.map_or_else(|| format!("{PREFIX}{first}"), |b| format!("{PREFIX}{first}+{}", b.id))
    }

    /// Any pack, its first half none of `not`.
    fn any(&self, not: &[String], rng: &mut impl Rng) -> Option<String> {
        let pool: Vec<&Half> = self.firsts().filter(|h| !not.contains(&h.id)).collect();
        if pool.is_empty() {
            return None;
        }
        let first = &pool[rng.gen_range(0..pool.len())].id;
        Some(self.pack(first, rng))
    }

    /// `n` random packs, no first half twice nor one of `on_sale`'s.
    pub fn random<'a>(&self, n: usize, on_sale: impl IntoIterator<Item = &'a str>, rng: &mut impl Rng) -> Vec<String> {
        let mut used: Vec<String> = on_sale.into_iter().filter_map(first_of).collect();
        let mut out = Vec::new();
        while out.len() < n {
            let Some(code) = self.any(&used, rng) else { break };
            used.extend(first_of(&code));
            out.push(code);
        }
        out
    }

    /// `n` packs for the paths to promise: any but Spirit `spirit`'s own,
    /// which the shop has anyway.
    pub fn promised(&self, spirit: &str, n: usize, rng: &mut impl Rng) -> Vec<String> {
        self.random(n, [format!("{PREFIX}{spirit}").as_str()], rng)
    }

    /// The packs a shop sells (`docs/spirit/PACKS.md`, "In the shop"): the
    /// first any at all, the second sometimes one that suits the Deck, the
    /// third the Spirit's own. A reroll's are all any at all.
    pub fn shop(&self, db: &CardDb, of: &ShopFor, rng: &mut impl Rng) -> Vec<String> {
        let own = of.own && self.at(of.spirit).is_some();
        let mut used: Vec<String> = Vec::new();
        if own {
            used.push(of.spirit.to_string());
        }
        let mut out: Vec<String> = Vec::new();
        for n in 0..of.count {
            let promised = of.first.filter(|_| n == 0).map(str::to_string);
            let code = match (n, promised) {
                (0, Some(code)) => Some(code),
                (1, _) => self.following(db, of, &used, rng).map(|h| self.pack(&h, rng)).or_else(|| self.any(&used, rng)),
                (2, _) if own => Some(self.pack(of.spirit, rng)),
                _ => self.any(&used, rng),
            };
            let Some(code) = code else { break };
            used.extend(first_of(&code));
            out.push(code);
        }
        out
    }

    /// The second pack's first half, when it follows the Deck this time.
    fn following(&self, db: &CardDb, of: &ShopFor, used: &[String], rng: &mut impl Rng) -> Option<String> {
        let duel = of.duel?;
        let at = (duel.max(1) as usize - 1).min(self.rule.follow.len() - 1);
        if rng.gen_range(0..100) >= self.rule.follow[at] {
            return None;
        }
        let pool: Vec<(&str, f64)> = self.follow(db, of.deck).into_iter().filter(|(h, w)| *w > 0.0 && !used.iter().any(|u| u == h)).collect();
        let mut roll = rng.r#gen::<f64>() * pool.iter().map(|(_, w)| w).sum::<f64>();
        for (h, w) in &pool {
            if roll < *w {
                return Some(h.to_string());
            }
            roll -= w;
        }
        pool.last().map(|(h, _)| h.to_string())
    }

    /// The chance of each half to be the second pack's first when it
    /// follows `deck` (`follow` in `make_packs.py`).
    pub fn follow(&self, db: &CardDb, deck: &BTreeMap<CardId, u32>) -> Vec<(&str, f64)> {
        let halves: Vec<&Half> = self.seconds().collect();
        let bodies: Vec<HashSet<CardId>> = halves.iter().map(|h| h.cards.iter().filter(|c| c.themed()).map(|c| c.id).collect()).collect();
        let cards: Vec<(CardId, Vec<String>, f64)> = deck.iter().filter_map(|(&id, &n)| Some((id, tags(db.get(id)?), f64::from(n)))).collect();
        let mut w: Vec<f64> = halves
            .iter()
            .zip(&bodies)
            .map(|(h, body)| {
                let points = cards.iter().map(|(id, tags, n)| {
                    let fits: f64 = tags.iter().filter_map(|t| h.fits.get(t)).sum();
                    // Shared out among the halves that hold it.
                    let own = if body.contains(id) { self.rule.own / bodies.iter().filter(|b| b.contains(id)).count() as f64 } else { 0.0 };
                    n * (fits + own)
                });
                points.sum::<f64>().powf(self.rule.power)
            })
            .collect();
        let total: f64 = w.iter().sum();
        if total <= 0.0 {
            w.fill(1.0 / halves.len().max(1) as f64);
        } else {
            w.iter_mut().for_each(|x| *x /= total);
            cap(&mut w, self.rule.most / 100.0);
        }
        halves.iter().map(|h| h.id.as_str()).zip(w).collect()
    }

    /// Starting packs `codes` with every `?` made a half: no two of them the
    /// same.
    pub fn settle(&self, codes: &[String], rng: &mut impl Rng) -> Vec<String> {
        let mut used: Vec<&str> = codes.iter().filter_map(|c| parts(c)?.1).collect();
        let mut out = Vec::new();
        for code in codes {
            let code = match parts(code) {
                Some((first, Some(ANY))) => match self.second(first, &used, rng) {
                    Some(b) => {
                        used.push(&b.id);
                        format!("{PREFIX}{first}+{}", b.id)
                    }
                    None => format!("{PREFIX}{first}"),
                },
                _ => code.clone(),
            };
            out.push(code);
        }
        out
    }
}

/// A pack code's halves, the second if it has one.
fn parts(code: &str) -> Option<(&str, Option<&str>)> {
    let halves = code.strip_prefix(PREFIX)?;
    Some(halves.split_once('+').map_or((halves, None), |(a, b)| (a, Some(b))))
}

fn first_of(code: &str) -> Option<String> {
    parts(code).map(|(a, _)| a.to_string())
}

/// What is over `most` goes to the rest, by their shares.
fn cap(w: &mut [f64], most: f64) {
    let mut top = vec![false; w.len()];
    while w.iter().any(|&x| x > most + 1e-9) {
        for (t, &x) in top.iter_mut().zip(w.iter()) {
            *t |= x > most + 1e-9;
        }
        let rest: f64 = w.iter().zip(&top).filter(|(_, t)| !**t).map(|(x, _)| x).sum();
        if rest <= 0.0 {
            return;
        }
        let left = 1.0 - most * top.iter().filter(|t| **t).count() as f64;
        for (x, &t) in w.iter_mut().zip(&top) {
            *x = if t { most } else { *x * left / rest };
        }
    }
}

/// What a card says about the Deck it is in (`tags` in `make_packs.py`).
fn tags(c: &CardData) -> Vec<String> {
    let sub = |s: Subtype| match s {
        Subtype::Normal => "normal",
        Subtype::Effect => "effect",
        Subtype::Fusion => "fusion",
        Subtype::Ritual => "ritual",
        Subtype::Continuous => "continuous",
        Subtype::Equip => "equip",
        Subtype::Field => "field",
        Subtype::QuickPlay => "quickplay",
        Subtype::Counter => "counter",
        Subtype::Flip => "flip",
        Subtype::Token => "token",
        Subtype::Toon => "toon",
        Subtype::Union => "union",
        Subtype::Spirit => "spirit",
    };
    if !c.is_monster() {
        let kind = if c.kind == CardKind::Trap { "trap" } else { "spell" };
        return std::iter::once(format!("kind:{kind}")).chain(c.subtypes.iter().map(|&s| format!("sub:{} {kind}", sub(s)))).collect();
    }
    let race = match c.race.as_deref() {
        Some("sea serpent") => "fish",
        Some("divine-beast") | None => "None",
        Some(r) => r,
    };
    let mut out = vec![format!("race:{race}"), format!("attr:{}", c.attribute.as_deref().unwrap_or("None"))];
    let says = |s: &&Subtype| matches!(s, Subtype::Flip | Subtype::Union | Subtype::Spirit | Subtype::Normal | Subtype::Ritual | Subtype::Fusion);
    out.extend(c.subtypes.iter().filter(says).map(|&s| format!("sub:{}", sub(s))));
    if c.name.rsplit_once(" LV").is_some_and(|(_, n)| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit())) {
        out.push("lv".into());
    }
    if c.subtypes.contains(&Subtype::Toon) {
        out.push("toon".into());
    }
    out
}

impl CardSet {
    /// One of Spirit Mode's own packs.
    pub fn is_spirit(&self) -> bool {
        self.code.starts_with(PREFIX)
    }

    /// Two halves, not one.
    pub fn is_hybrid(&self) -> bool {
        self.is_spirit() && self.code.contains('+')
    }

    /// Its pictures in the packs folder, the lowest first.
    pub fn pack_images(&self) -> impl Iterator<Item = &str> {
        std::iter::once(self.pack_image.as_str()).chain(self.pack_over.as_deref())
    }

    /// The cards to buy it for: its rarest, a Duel Spirit's own cards
    /// before them.
    pub fn chase(&self, n: usize) -> Vec<CardId> {
        let own = |id| self.is_spirit() && self.weight(id) >= CHASE * 100.0;
        let mut cards: Vec<(bool, Rarity, CardId)> = self.cards.iter().map(|&(id, r)| (own(id), r, id)).collect();
        cards.sort_by_key(|&(own, r, _)| std::cmp::Reverse((own, r)));
        cards.into_iter().take(n).map(|c| c.2).collect()
    }
}
