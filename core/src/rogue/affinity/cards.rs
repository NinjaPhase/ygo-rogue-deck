//! Card, category and pack weights: shop singles by the Deck's features
//! ("card_multipliers"), guidance categories ("category_multipliers") and
//! packs by the Deck's cards in them ("_tied_pack").

use std::collections::{HashMap, HashSet};

use crate::card::{CardId, CardSet, Link};

use super::tags::ARCHETYPE_CEILING;
use super::{Affinity, Share};

/// A single none of whose features the Deck has ("DEAD_CARD").
pub const DEAD_CARD: f64 = 0.4;
/// The most a single's multiplier reaches ("CARD_BOOST_CAP").
pub const CARD_BOOST_CAP: f64 = 10.0;
/// Cards with no feature (plain Spells and Traps) take the boosted cards'
/// average, each counted at most this ("NEUTRAL_CARD_CAP").
pub const NEUTRAL_CARD_CAP: f64 = 2.0;
/// Polymerization, which a fusion-heavy Deck ([`Affinity::fusion_deck`])
/// finds [`POLY_BOOST`] times as often among the shop's singles
/// ("POLY_BOOST", "POLY_MIN_FUSIONS", "POLY_MIN_CARDS").
pub const POLYMERIZATION: CardId = 24094653;
pub const POLY_BOOST: f64 = 3.0;
pub const POLY_MIN_FUSIONS: u32 = 2;
pub const POLY_MIN_CARDS: u32 = 5;
/// A single whose text names a Deck card, or that a Deck card names
/// ("RELATED_BOOST").
pub const RELATED_BOOST: f64 = 2.0;
/// The guidance options whose category follows the Deck; the rest are
/// random ("CATEGORY_WEIGHTED_SLOTS").
pub const CATEGORY_WEIGHTED_SLOTS: usize = 3;
/// The removal categories weigh this on the Deck-weighted guidance
/// options, whatever the Deck ("REMOVAL_KEYS", "REMOVAL_WEIGHT").
pub const REMOVAL_KEYS: [&str; 2] = ["monster_removal", "spelltrap_removal"];
pub const REMOVAL_WEIGHT: f64 = 2.0;

impl Affinity<'_> {
    /// How a weight tag of `n` Deck cards (of `total`) lifts a single.
    fn tag_gain(&self, tag: &str, n: u32, total: u32, ceilings: &HashMap<String, f64>) -> f64 {
        let ceiling = ceilings.get(tag).copied().unwrap_or(super::tags::CEILING_MIN);
        let progress = if tag.starts_with("race:") || tag.starts_with("attr:") {
            (n as f64 / total as f64 / Share::Broad.full()).min(1.0)
        } else {
            self.narrow_progress(n)
        };
        1.0 + (ceiling - 1.0) * progress
    }

    /// The cards the Deck's cards name or are named by ("related_ids").
    fn related(&self) -> HashSet<CardId> {
        let Some(db) = self.db else { return HashSet::new() };
        self.deck.keys().flat_map(|id| db.related(*id)).filter(|r| r.link == Link::Name).map(|r| r.id).collect()
    }
    /// The Deck holds [`POLY_MIN_FUSIONS`] Fusion Monsters and
    /// [`POLY_MIN_CARDS`] fusion cards in all: Fusion Monsters, and other
    /// cards whose name or text says Fusion or Polymerization (not
    /// Polymerization itself; "fusion_deck").
    pub fn fusion_deck(&self) -> bool {
        let Some(db) = self.db else { return false };
        let (mut fusions, mut cards) = (0, 0);
        for (&id, &n) in &self.deck {
            let Some(c) = db.get(id) else { continue };
            if c.kind == crate::card::CardKind::Monster && c.subtypes.contains(&crate::card::Subtype::Fusion) {
                fusions += n;
                cards += n;
            } else if id != POLYMERIZATION {
                let says = |t: &str| {
                    let t = t.to_lowercase();
                    t.contains("fusion") || t.contains("polymerization")
                };
                if says(&c.name) || says(&c.text) {
                    cards += n;
                }
            }
        }
        fusions >= POLY_MIN_FUSIONS && cards >= POLY_MIN_CARDS
    }


    /// Each of `cards`' offer multiplier as a shop single.
    pub fn card_multipliers(&self, cards: &[CardId]) -> HashMap<CardId, f64> {
        let total = self.deck_total();
        let flat = || cards.iter().map(|id| (*id, 1.0)).collect();
        if self.neutral || total == 0 {
            return flat();
        }
        let Some(idx) = self.tags() else { return flat() };
        let mut have: HashMap<&str, u32> = HashMap::new();
        for (id, n) in &self.deck {
            for t in idx.weight.get(id).into_iter().flatten() {
                *have.entry(t.as_str()).or_default() += n;
            }
        }
        let gain: HashMap<&str, f64> =
            have.iter().map(|(t, n)| (*t, self.tag_gain(t, *n, total, &idx.ceilings))).collect();
        let mut raw: Vec<(CardId, Option<f64>)> = Vec::with_capacity(cards.len());
        for id in cards {
            let tags = idx.weight.get(id).map_or(&[][..], Vec::as_slice);
            if tags.is_empty() {
                raw.push((*id, None));
                continue;
            }
            let best = tags.iter().filter_map(|t| gain.get(t.as_str()).copied()).fold(None, |a: Option<f64>, g| Some(a.map_or(g, |a| a.max(g))));
            let v = match best {
                None => DEAD_CARD,
                Some(g) => g.max(1.0),
            };
            raw.push((*id, Some(v.min(CARD_BOOST_CAP))));
        }
        let boosted: Vec<f64> = raw.iter().filter_map(|(_, v)| *v).collect();
        let average = if boosted.is_empty() {
            1.0
        } else {
            boosted.iter().map(|v| v.min(NEUTRAL_CARD_CAP)).sum::<f64>() / boosted.len() as f64
        };
        let related = self.related();
        raw.into_iter()
            .map(|(id, v)| {
                let mut v = v.unwrap_or(average);
                if related.contains(&id) {
                    v = (v * RELATED_BOOST).min(CARD_BOOST_CAP);
                }
                (id, v)
            })
            .collect()
    }

    /// Each shop category's multiplier for the guidance options: up to its
    /// ceiling (from how many of the game's cards it has: of the monsters
    /// for a Type or Attribute; [`ARCHETYPE_CEILING`] for an archetype) as
    /// the Deck fills it, [`DEAD_CARD`] for one the Deck lacks; the removal
    /// categories a flat [`REMOVAL_WEIGHT`] ("category_multipliers",
    /// "category_weights").
    pub fn category_multipliers(&self) -> HashMap<String, f64> {
        let categories = &self.data.categories;
        let total = self.deck_total();
        let Some(db) = self.db.filter(|_| !self.neutral && total > 0) else {
            return categories.iter().map(|c| (c.id.clone(), 1.0)).collect();
        };
        let ids = db.ids();
        let monsters: Vec<CardId> = ids.iter().copied().filter(|id| db.get(*id).is_some_and(|c| c.is_monster())).collect();
        categories
            .iter()
            .map(|c| {
                if REMOVAL_KEYS.contains(&c.id.as_str()) {
                    return (c.id.clone(), REMOVAL_WEIGHT);
                }
                let n: u32 = self.deck.iter().filter(|(id, _)| c.holds(**id)).map(|(_, n)| n).sum();
                if n == 0 {
                    return (c.id.clone(), DEAD_CARD);
                }
                let ceiling = if c.archetype {
                    ARCHETYPE_CEILING
                } else {
                    let base: &[CardId] = if c.broad { &monsters } else { &ids };
                    let of = base.iter().filter(|id| c.holds(**id)).count();
                    super::tags::ceiling(of as f64 / base.len().max(1) as f64)
                };
                let progress = if c.broad { (n as f64 / total as f64 / Share::Broad.full()).min(1.0) } else { self.narrow_progress(n) };
                (c.id.clone(), 1.0 + (ceiling - 1.0) * progress)
            })
            .collect()
    }

    /// A pack's weight by the Deck's cards in it: coverage and
    /// concentration, so broad packs don't win only by size ("_tied_pack").
    pub fn pack_weight(&self, set: &CardSet) -> f64 {
        let total = self.deck_total();
        if self.neutral || total == 0 {
            return 1.0;
        }
        let ids: HashSet<CardId> = set.cards.iter().map(|(id, _)| *id).collect();
        let hits: u32 = self.deck.iter().filter(|(id, _)| ids.contains(id)).map(|(_, n)| n).sum();
        (hits as f64 / total as f64).powi(2) * (100.0 / (100.0 + ids.len() as f64)).powf(0.75)
    }
}
