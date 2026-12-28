//! Sigil offer weights ("offer_weights") and the samplers built on them:
//! [`Affinity::sample`] for plain offers and [`Affinity::shop_sample`] for
//! the shop's sigil slots ("sample", "shop_sample", "themed_picks").

use std::collections::{HashMap, HashSet};

use rand::Rng;

use super::{Affinity, Tier, Tiers};

/// A sigil whose cards the Deck lacks ("DEAD_RELIC").
pub const DEAD: f64 = 0.4;
/// The most a sigil's boost reaches ("BOOST_CAP").
pub const BOOST_CAP: f64 = 10.0;
/// A loadout's hidden favourites weigh at least this, whatever the Deck
/// holds ("LOADOUT_MIN").
pub const LOADOUT_MIN: f64 = 2.0;
/// A sigil whose named cards the card pool lacks ("NOT_OWNED").
pub const NOT_OWNED: f64 = 0.3;
/// LP recovery weighs 1 + this × the share of the healing limit missing
/// (×1 at full LP, ×3 at 0; "LOW_LP_SLOPE").
pub const LOW_LP_SLOPE: f64 = 2.0;
/// Coin sigils in the first [`ECONOMY_SHOPS`] shops ("ECONOMY_BOOST").
pub const ECONOMY_BOOST: f64 = 3.0;
pub const ECONOMY_SHOPS: u32 = 3;
/// A missing piece of a sigil fusion the run has started
/// ("FUSION_PIECE_BOOST").
pub const FUSION_PIECE_BOOST: f64 = 2.0;
/// A cursed sigil that is the only piece a fusion still lacks, on top of
/// [`FUSION_PIECE_BOOST`] ("LAST_PIECE_BOOST"): cursed sigils come only
/// from boss offers, 3 at a time, so without it the last piece rarely
/// shows up. Normal sigils aren't lifted: the shop restocks them.
pub const LAST_PIECE_BOOST: f64 = 10.0;
/// A sigil offered and not bought, for the next [`SKIP_VISITS`] restocks
/// ("SKIPPED").
pub const SKIPPED: f64 = 0.5;
pub const SKIP_VISITS: u32 = 2;
/// In the first [`EARLY_SHOPS`] shops, a sigil costing more than the coins
/// held plus [`EARLY_SLACK`] ("PRICEY").
pub const PRICEY: f64 = 0.5;
pub const EARLY_SHOPS: u32 = 3;
pub const EARLY_SLACK: u32 = 50;
/// The shop's first sigil slots use the full weighting; the rest are
/// random, where a sigil the weighting boosts counts a little less
/// ("WEIGHTED_SHOP_SLOTS", "RANDOM_SLOT_BOOSTED").
pub const WEIGHTED_SHOP_SLOTS: usize = 2;
pub const RANDOM_SLOT_BOOSTED: f64 = 0.8;
/// A shop sigil's weight in every offer (`WeightsDef::shop`;
/// "SHOP_RELIC_WEIGHT"): nothing else about the run changes it.
pub const SHOP_RELIC_WEIGHT: f64 = 2.0;
/// A family sigil's weight: [`FAMILY_BASE`] plus [`FAMILY_PER_CARD`] per
/// matching Deck card, up to [`FAMILY_CAP`] ("family_weight").
pub const FAMILY_BASE: f64 = 0.25;
pub const FAMILY_PER_CARD: f64 = 1.0;
pub const FAMILY_CAP: f64 = 10.0;
/// Broken Limiter: likelier the more copies of one card the run owns, from
/// [`COPIES_FROM`] copies (copies − 2, up to [`BOOST_CAP`]; "copies_factor").
pub const BROKEN_LIMITER: &str = "broken_limiter";
pub const COPIES_FROM: u32 = 4;

/// A sigil that needs groups (`SigilDef::needs`): so much as others, or
/// [`NEEDS_MET`] if all were active in the last Duel.
pub const NEEDS_UNMET: f64 = 0.25;
pub const NEEDS_MET: f64 = 4.0;

fn family_weight(matches: u32) -> f64 {
    (FAMILY_BASE + FAMILY_PER_CARD * f64::from(matches)).min(FAMILY_CAP)
}

/// One sigil's weight: `base` (rarity, named cards, LP, economy,
/// hold-backs) times `boost` (the Deck, the guidance, the loadout);
/// `giver`: the Deck or a guidance can lift it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OfferWeight {
    pub base: f64,
    pub boost: f64,
    pub giver: bool,
}

impl OfferWeight {
    pub fn total(&self) -> f64 {
        self.base * self.boost
    }
}

/// A weighted pick from `items` (`None`: empty). Zero or negative weights
/// count as tiny, as upstream's `rng.choices` with 1e-9 floors.
fn choose<'s, R: Rng>(items: &'s [String], weight: impl Fn(&str) -> f64, rng: &mut R) -> Option<&'s String> {
    if items.is_empty() {
        return None;
    }
    let w: Vec<f64> = items.iter().map(|k| weight(k).max(1e-9)).collect();
    let total: f64 = w.iter().sum();
    let mut roll = rng.r#gen::<f64>() * total;
    for (k, x) in items.iter().zip(&w) {
        if roll < *x {
            return Some(k);
        }
        roll -= x;
    }
    items.last()
}

/// Put `picks` at random places in `result` ("_place").
fn place<R: Rng>(picks: Vec<String>, mut result: Vec<String>, rng: &mut R) -> Vec<String> {
    for k in picks {
        let at = rng.gen_range(0..=result.len());
        result.insert(at, k);
    }
    result
}

impl Affinity<'_> {
    /// Per sigil: whether the Deck can matter to it at all, and how many
    /// Deck cards match its best group ("details").
    pub fn details(&self, key: &str) -> (bool, u32) {
        let idx = &self.data.weight_index;
        let Some(tags) = self.tags() else { return (idx.rules.contains_key(key) || idx.lists.contains_key(key), 0) };
        let empty = Vec::new();
        let mut counts: Vec<u32> = Vec::new();
        if let Some(ids) = idx.lists.get(key) {
            counts.push(self.deck.iter().filter(|(id, _)| ids.contains(id)).map(|(_, n)| n).sum());
        }
        for r in idx.rules.get(key).into_iter().flatten() {
            counts.push(
                self.deck
                    .iter()
                    .filter(|(id, _)| tags.tags.get(id).unwrap_or(&empty).iter().any(|t| r.tags.contains(t)))
                    .map(|(_, n)| n)
                    .sum(),
            );
        }
        (!counts.is_empty(), counts.into_iter().max().unwrap_or(0))
    }

    /// Whether the card pool holds the cards a sigil names ("owns_named_cards").
    fn owns_named_cards(&self, key: &str) -> bool {
        let Some(need) = self.data.weights.needs.get(key) else { return true };
        let Some(db) = self.db else { return true };
        let owned: HashSet<&str> = self.pool.iter().filter_map(|id| db.get(*id)).map(|c| c.name.as_str()).collect();
        need.names.iter().filter(|n| owned.contains(n.as_str())).count() >= need.count
    }

    /// Broken Limiter's factor from the most copies of one owned card
    /// ("copies_factor").
    fn copies_factor(&self, key: &str) -> f64 {
        if key != BROKEN_LIMITER || self.most_copies < COPIES_FROM {
            return 1.0;
        }
        f64::from(self.most_copies - 2).min(BOOST_CAP)
    }

    /// LP recovery's factor at the run's LP ("low_lp_factor").
    fn low_lp_factor(&self, key: &str) -> f64 {
        let w = &self.data.weights;
        let between = w.heal_between.iter().any(|k| k == key);
        if !between && !w.heal_in_duel.iter().any(|k| k == key) && !w.last_stand.iter().any(|k| k == key) {
            return 1.0;
        }
        // Healing between duels does nothing at a fixed starting LP.
        if between && self.fixed_lp {
            return 1.0;
        }
        let Some(lp) = self.lp else { return 1.0 };
        let limit = self.heal_cap.max(1) as f64;
        1.0 + LOW_LP_SLOPE * ((limit - lp as f64) / limit).clamp(0.0, 1.0)
    }

    /// Coin sigils weigh [`ECONOMY_BOOST`] in the first shops ("economy_factor").
    fn economy_factor(&self, key: &str, shop: bool) -> f64 {
        if shop && (1..=ECONOMY_SHOPS).contains(&self.round) && self.data.weights.economy.iter().any(|k| k == key) {
            ECONOMY_BOOST
        } else {
            1.0
        }
    }

    /// The missing pieces of sigil fusions the run owns a piece of and has
    /// not made ("wanted_pieces").
    fn wanted_pieces(&self) -> HashSet<String> {
        let owned: Vec<String> = self.owned.iter().filter_map(|id| self.data.sigil(id)).map(|s| s.id.clone()).collect();
        let mut out = HashSet::new();
        for f in self.data.sigils.iter().filter(|s| s.is_fusion() && !owned.contains(&s.id)) {
            if f.fusion.iter().any(|p| owned.contains(p)) {
                out.extend(f.fusion.iter().filter(|p| !owned.contains(p)).cloned());
            }
        }
        out
    }

    /// Whether cursed sigil `key` is the only piece still missing from a
    /// fusion the run has not made ("last_piece").
    fn last_piece(&self, key: &str) -> bool {
        if !self.data.sigil(key).is_some_and(|s| s.cursed) {
            return false;
        }
        let owned: Vec<String> = self.owned.iter().filter_map(|id| self.data.sigil(id)).map(|s| s.id.clone()).collect();
        if owned.iter().any(|o| o == key) {
            return false;
        }
        self.data.sigils.iter().filter(|f| f.is_fusion() && !owned.contains(&f.id)).any(|f| {
            f.fusion.iter().any(|p| p == key) && f.fusion.iter().filter(|p| *p != key).all(|p| owned.contains(p))
        })
    }

    /// Each option's weight ("offer_weights"): `tiers` are the picked
    /// guidance's sigils, lifted up to `favor`; `shop`: a shop stock (the
    /// hold-backs and early economy apply).
    pub fn offer_weights(&self, options: &[String], tiers: &Tiers, favor: f64, shop: bool) -> HashMap<String, OfferWeight> {
        if self.neutral {
            return options.iter().map(|k| (k.clone(), OfferWeight { base: 1.0, boost: 1.0, giver: false })).collect();
        }
        let mapped = &self.data.weight_index.mapped;
        let wanted = self.wanted_pieces();
        let early = shop && self.round < EARLY_SHOPS;
        let mut out = HashMap::new();
        let w = &self.data.weights;
        // The groups active in the last Duel.
        let counted: Vec<String> = self.stocking.iter().chain(&self.passive).cloned().collect();
        let active: Vec<&str> = self.data.group_ranks(&counted).into_iter().filter(|g| g.rank > 0).map(|g| g.group.id.as_str()).collect();
        for key in options {
            if w.shop.contains(key) {
                let base = SHOP_RELIC_WEIGHT * self.economy_factor(key, shop);
                out.insert(key.clone(), OfferWeight { base, boost: 1.0, giver: false });
                continue;
            }
            let family = w.family.contains(key);
            let (rule, matches) = self.details(key);
            let cat = tiers.get(key).map_or(1.0, |t| 1.0 + (favor - 1.0) * t.share());
            let mut giver = false;
            let boost = if self.favored.iter().any(|f| f == key) {
                giver = true;
                (LOADOUT_MIN * cat).min(BOOST_CAP)
            } else {
                let mut value = cat;
                // Family sigils weigh their Deck cards in the base.
                if rule && matches == 0 && !family {
                    value *= DEAD;
                }
                if rule || mapped.contains(key) {
                    giver = true;
                }
                value.min(BOOST_CAP)
            };
            let mut base = w.rarity.get(key).copied().unwrap_or(1.0);
            if family {
                base *= family_weight(matches);
            }
            if !self.owns_named_cards(key) {
                base *= NOT_OWNED;
            }
            base *= self.copies_factor(key);
            base *= self.low_lp_factor(key);
            if shop && self.skips.get(key).is_some_and(|n| *n > 0) {
                base *= SKIPPED;
            }
            let price = self.data.sigil(key).map_or(super::super::SIGIL_PRICE, |s| s.price);
            if early && price > self.coins + EARLY_SLACK {
                base *= PRICEY;
            }
            if self.last_piece(key) {
                base *= LAST_PIECE_BOOST;
            }
            base *= self.economy_factor(key, shop);
            if let Some(s) = self.data.sigil(key).filter(|s| !s.needs.is_empty()) {
                base *= if s.needs.iter().all(|g| active.contains(&g.as_str())) { NEEDS_MET } else { NEEDS_UNMET };
            }
            if wanted.contains(key) && !family && !rule && !(giver && boost > 1.0) {
                base *= FUSION_PIECE_BOOST;
            }
            out.insert(key.clone(), OfferWeight { base, boost: if giver { boost } else { 1.0 }, giver });
        }
        out
    }

    /// Each theme the Deck fits rolls its chance that one of its sigils is
    /// offered, less the chance the stock gives it unaided; a theme sharing
    /// a strong (medium) sigil with `tiers` rises to [`super::themes::THEME_CATEGORY`]
    /// ([`super::themes::THEME_CATEGORY_MEDIUM`]). Picks leave `remaining`.
    fn themed_picks<R: Rng>(
        &self,
        remaining: &mut Vec<String>,
        count: usize,
        rng: &mut R,
        w: &HashMap<String, OfferWeight>,
        tiers: &Tiers,
    ) -> Vec<String> {
        let mut chances = self.theme_chances();
        chances.sort_by(|a, b| {
            a.rank.cmp(&b.rank).then(b.chance.total_cmp(&a.chance)).then_with(|| a.members.cmp(&b.members))
        });
        let n = count.min(remaining.len());
        let mut picks: Vec<String> = Vec::new();
        for t in chances {
            if picks.len() >= n {
                break;
            }
            let candidates: Vec<String> = t.members.iter().filter(|k| remaining.contains(k)).cloned().collect();
            if candidates.is_empty() {
                continue;
            }
            let mut p = t.chance;
            let lift = t
                .members
                .iter()
                .filter_map(|k| tiers.get(k))
                .map(|tier| match tier {
                    Tier::Strong => super::themes::THEME_CATEGORY,
                    Tier::Medium => super::themes::THEME_CATEGORY_MEDIUM,
                    Tier::Light => 0.0,
                })
                .fold(0.0, f64::max);
            if lift > 0.0 {
                p = p.max(lift * t.strength.min(1.0));
            }
            // How often the stock offers the theme unaided, counted at 60%.
            let sum = |ks: &[String]| ks.iter().map(|k| w[k].total()).sum::<f64>();
            let share = sum(&candidates) / sum(remaining).max(1e-9);
            let natural = 0.6 * (1.0 - (1.0 - share.min(1.0)).powi((n - picks.len()) as i32));
            let q = if natural < 1.0 { (p - natural) / (1.0 - natural) } else { 0.0 };
            if q > 0.0 && rng.r#gen::<f64>() < q {
                let pick = choose(&candidates, |k| w[k].base, rng).expect("candidates").clone();
                remaining.retain(|k| *k != pick);
                picks.push(pick);
            }
        }
        picks
    }

    /// `count` sigils from `options`, by the full weighting ("sample").
    pub fn sample<R: Rng>(&self, options: &[String], count: usize, rng: &mut R, tiers: &Tiers, favor: f64) -> Vec<String> {
        let mut remaining = options.to_vec();
        let w = self.offer_weights(&remaining, tiers, favor, false);
        let picks = self.themed_picks(&mut remaining, count, rng, &w, tiers);
        let mut result = Vec::new();
        for _ in 0..count.saturating_sub(picks.len()).min(remaining.len()) {
            let k = choose(&remaining, |k| w[k].total(), rng).expect("remaining").clone();
            remaining.retain(|x| *x != k);
            result.push(k);
        }
        place(picks, result, rng)
    }

    /// `count` shop sigils from `options`: themed picks, then the first
    /// [`WEIGHTED_SHOP_SLOTS`] slots (less `weighted_taken`, those filled
    /// already) by the full weighting and the rest random ("shop_sample").
    pub fn shop_sample<R: Rng>(
        &self,
        options: &[String],
        count: usize,
        rng: &mut R,
        tiers: &Tiers,
        favor: f64,
        weighted_taken: usize,
    ) -> Vec<String> {
        let mut remaining = options.to_vec();
        let w = self.offer_weights(&remaining, tiers, favor, true);
        let picks = self.themed_picks(&mut remaining, count, rng, &w, tiers);
        let random_slot = |k: &str| {
            let x = w[k];
            x.base * if !x.giver { 1.0 } else if x.boost > 1.0 { RANDOM_SLOT_BOOSTED } else { x.boost.min(1.0) }
        };
        let mut result = Vec::new();
        let slots = count.saturating_sub(picks.len()).min(remaining.len());
        for slot in picks.len()..picks.len() + slots {
            let k = if slot + weighted_taken < WEIGHTED_SHOP_SLOTS {
                choose(&remaining, |k| w[k].total(), rng)
            } else {
                choose(&remaining, random_slot, rng)
            }
            .expect("remaining")
            .clone();
            remaining.retain(|x| *x != k);
            result.push(k);
        }
        place(picks, result, rng)
    }

    /// One sigil from `options` by its base weight alone (rarity and
    /// hold-backs; a guidance option that doesn't follow the Deck).
    pub fn plain_pick<R: Rng>(&self, options: &[String], rng: &mut R) -> Option<String> {
        let w = self.offer_weights(options, &Tiers::new(), 1.0, true);
        choose(options, |k| w[k].base, rng).cloned()
    }
}
