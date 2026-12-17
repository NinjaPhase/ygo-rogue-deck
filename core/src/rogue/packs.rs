//! How Rogue Mode opens and prices booster packs (`packs.json`).
//!
//! Free play always opens packs by rarity slots ([`crate::save::open_pack`]).
//! A run opens them as `packs.json` says: by the same slots, or as
//! ygo-rogue-duelist does (`campaign_expansion.open_pack`): one premium
//! card from the rare list, a few monsters a new Deck can Normal Summon,
//! then commons, never the same card twice in a pack.

use std::borrow::Cow;
use std::collections::{BTreeMap, HashMap, HashSet};

use rand::Rng;
use serde::Deserialize;

use super::ShopDef;
use crate::card::{CardDb, CardId, CardSet, Rarity, SetKind, Subtype};
use crate::save::{open_pack, OpenedPack, ShopError};

/// How a run opens its packs.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PackOpening {
    /// By rarity slots, as in free play: Commons (sometimes a Short Print)
    /// and one rare-slot card, `pack_size` in all.
    #[default]
    Slots,
    /// ygo-rogue-duelist's: a premium card from the rare list, up to
    /// [`PackRules::starters`] starter monsters, then commons up to
    /// [`PackRules::size`], each card at most once.
    PremiumStarters,
}

/// Rogue Mode's pack rules (`packs.json`). Without the file a run opens
/// packs like free play and pays [`super::PACK_PRICE`] for them.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(default)]
pub struct PackRules {
    pub opening: PackOpening,
    /// A shop pack's price before discounts and sigils.
    pub price: u32,
    /// Cards in a pack ([`PackOpening::PremiumStarters`]; the slots use
    /// each set's own size).
    pub size: usize,
    /// Starter monsters a pack holds at most, the premium card counted
    /// ([`PackOpening::PremiumStarters`]).
    pub starters: usize,
    /// Starter monsters a pack may give that aren't in its set, by set code
    /// (upstream's `starter_support`: Premium Pack 7's Battle Ox, …).
    pub starter_support: HashMap<String, Vec<CardId>>,
    /// Cards a run's packs of a set hold beyond the set's own list, with
    /// their rarity, by set code (upstream's Dark Crisis adds Mist
    /// Archfiend, Archfiend General and Cyber Archfiend). The card database
    /// keeps each set's real list.
    pub extra_cards: HashMap<String, BTreeMap<CardId, Rarity>>,
}

impl Default for PackRules {
    fn default() -> Self {
        Self { opening: PackOpening::Slots, price: super::PACK_PRICE, size: 9, starters: 3, starter_support: HashMap::new(), extra_cards: HashMap::new() }
    }
}

/// A monster a new Deck can open with (upstream's `normal_starter`): a
/// Main Deck monster of Level 1 to 4, not a Ritual Monster, that can be
/// Normal Summoned.
pub fn is_starter(db: &CardDb, id: CardId) -> bool {
    db.get(id).is_some_and(|c| {
        c.is_monster()
            && !c.is_token()
            && !c.subtypes.iter().any(|s| matches!(s, Subtype::Fusion | Subtype::Ritual))
            && (1..=4).contains(&c.level)
            && !c.text.to_lowercase().contains("cannot be normal summoned")
    })
}

/// The premium (rare-list) card's rarity.
fn premium_rarity(r: Rarity) -> bool {
    !matches!(r, Rarity::Common | Rarity::ShortPrint)
}

impl PackRules {
    /// How often `id` is drawn from `set` against the set's other cards:
    /// the set's own weights (the pack's, upstream card weight included),
    /// else the shop's card weight.
    pub fn weight(set: &CardSet, shop: &ShopDef, id: CardId) -> f64 {
        if set.weights.is_empty() { shop.card_weight(id) } else { set.weight(id) / 100.0 }
    }

    /// `set` as a run's packs of it are: with its [`Self::extra_cards`]
    /// (those the database has, not already in the set) after its own.
    pub fn run_set<'a>(&self, db: &CardDb, set: &'a CardSet) -> Cow<'a, CardSet> {
        let extra: Vec<(CardId, Rarity)> = self
            .extra_cards
            .get(&set.code)
            .into_iter()
            .flatten()
            .map(|(&id, &r)| (id, r))
            .filter(|&(id, _)| db.get(id).is_some() && !set.cards.iter().any(|c| c.0 == id))
            .collect();
        if extra.is_empty() {
            return Cow::Borrowed(set);
        }
        let mut set = set.clone();
        set.cards.extend(extra);
        Cow::Owned(set)
    }

    /// Cards a pack of `set` holds.
    pub fn pack_size(&self, set: &CardSet) -> usize {
        match self.opening {
            PackOpening::Slots => set.pack_size,
            PackOpening::PremiumStarters => self.size,
        }
    }

    /// The rare (premium) slot's odds by rarity, as shares of their sum.
    pub fn rare_odds(&self, db: &CardDb, set: &CardSet, shop: &ShopDef) -> Vec<(Rarity, u32)> {
        let set = &*self.run_set(db, set);
        if self.opening == PackOpening::Slots {
            return set.odds().rare_odds.clone();
        }
        let mut odds: Vec<(Rarity, u32)> = Vec::new();
        let rare: Vec<&(CardId, Rarity)> = set.cards.iter().filter(|(_, r)| premium_rarity(*r)).collect();
        let pool = if rare.is_empty() { set.cards.iter().collect() } else { rare };
        let mut seen = HashSet::new();
        for &(id, r) in pool.into_iter().filter(|(id, _)| seen.insert(*id)) {
            let w = (Self::weight(set, shop, id) * 100.0).round() as u32;
            match odds.iter_mut().find(|o| o.0 == r) {
                Some(o) => o.1 += w,
                None => odds.push((r, w)),
            }
        }
        odds
    }

    /// Open one pack of `set` (with its extra cards) under these rules.
    pub fn open(&self, db: &CardDb, shop: &ShopDef, set: &CardSet, rng: &mut impl Rng) -> Result<OpenedPack, ShopError> {
        let set = &*self.run_set(db, set);
        if self.opening == PackOpening::Slots {
            return open_pack(set, rng);
        }
        if set.cards.is_empty() {
            return Err(ShopError::EmptySet(set.code.clone()));
        }
        let name = |id: CardId| db.get(id).map_or_else(|| id.to_string(), |c| c.name.to_lowercase());
        let rarity = |id: CardId| set.cards.iter().find(|c| c.0 == id).map_or(Rarity::Common, |c| c.1);
        let weight = |id: CardId| Self::weight(set, shop, id);
        let ids = |rare: bool| set.cards.iter().filter(move |(_, r)| premium_rarity(*r) == rare).map(|(id, _)| *id);
        let common: Vec<CardId> = unique(ids(false), name);
        let rare: Vec<CardId> = unique(ids(true), name);
        // A character pack's starters come from its commons (upstream's
        // draft packs); any other pack's from every card it has.
        let support = self.starter_support.get(&set.code).into_iter().flatten().copied().filter(|&id| db.get(id).is_some());
        let basic: Vec<CardId> = match set.kind {
            SetKind::Character => common.clone(),
            _ => unique(common.iter().chain(&rare).copied().chain(support), name),
        }
        .into_iter()
        .filter(|&id| is_starter(db, id))
        .collect();
        let premium = choose(if rare.is_empty() { &common } else { &rare }, &weight, rng).ok_or_else(|| ShopError::EmptySet(set.code.clone()))?;
        let mut used: HashSet<String> = HashSet::from([name(premium)]);
        let starters: Vec<CardId> = basic.iter().copied().filter(|&id| !used.contains(&name(id))).collect();
        let count = self.starters.min(basic.len()).saturating_sub(usize::from(is_starter(db, premium)));
        let mut pulls = Vec::new();
        let mut left = starters;
        while pulls.len() < count {
            let Some(id) = choose(&left, &weight, rng) else { break };
            left.retain(|&c| c != id);
            used.insert(name(id));
            pulls.push(id);
        }
        let all: Vec<CardId> = common.iter().chain(&rare).chain(&basic).copied().collect();
        while pulls.len() + 1 < self.size {
            let fresh = |pool: &[CardId]| -> Vec<CardId> { pool.iter().copied().filter(|&id| !used.contains(&name(id))).collect() };
            let mut available = fresh(&common);
            if available.is_empty() {
                available = fresh(&all);
            }
            let Some(id) = choose(&available, &weight, rng) else { break };
            used.insert(name(id));
            pulls.push(id);
        }
        pulls.push(premium);
        Ok(OpenedPack { set: set.code.clone(), cards: pulls.into_iter().map(|id| (id, rarity(id))).collect() })
    }
}

/// `ids` without a second print of a card (upstream's `print_identity`:
/// alternate artworks share a name).
fn unique(ids: impl Iterator<Item = CardId>, name: impl Fn(CardId) -> String) -> Vec<CardId> {
    let mut seen = HashSet::new();
    ids.filter(|&id| seen.insert(name(id))).collect()
}

/// One of `pool`, as likely as its weight (all equally likely if no
/// weight is above 0).
fn choose(pool: &[CardId], weight: &impl Fn(CardId) -> f64, rng: &mut impl Rng) -> Option<CardId> {
    if pool.is_empty() {
        return None;
    }
    let weights: Vec<f64> = pool.iter().map(|&id| weight(id).max(0.0)).collect();
    let total: f64 = weights.iter().sum();
    if total <= 0.0 {
        return Some(pool[rng.gen_range(0..pool.len())]);
    }
    let mut roll = rng.gen_range(0.0..total);
    for (&id, w) in pool.iter().zip(&weights) {
        if roll < *w {
            return Some(id);
        }
        roll -= w;
    }
    pool.last().copied()
}
