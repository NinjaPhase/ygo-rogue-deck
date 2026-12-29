//! Offer weighting: what the shop, the guidance options and the sigils on
//! offer lean towards, from the run's Deck and duelist. A port of
//! ygo-rogue-duelist's (`relic_affinity.py`, `archetype_relics.py`,
//! `shop_rewards.py`); its constants keep their names in the comments. See
//! `docs/rogue/OFFER_WEIGHTS.md`.
//!
//! The tables come from `weights.json` (written by
//! `tools/rogue/import_weights.py`): each sigil's Deck rules, archetype
//! card lists, rarity, named cards, LP-recovery and economy flags; the
//! shop categories' sigil tiers are in `categories.json`, each loadout's
//! hidden favourites in `characters/*.json`.

mod cards;
mod offer;
mod tags;
mod themes;

use std::cell::OnceCell;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::rc::Rc;

use serde::{Deserialize, Serialize};

use crate::card::{CardDb, CardId, SetKind};

use super::data::RogueData;
use super::run::RogueRun;

pub use cards::{
    CARD_BOOST_CAP, CATEGORY_WEIGHTED_SLOTS, DEAD_CARD, NEUTRAL_CARD_CAP, POLY_BOOST, POLY_MIN_CARDS, POLY_MIN_FUSIONS, POLYMERIZATION,
    RELATED_BOOST,
};
pub use offer::{
    BOOST_CAP, DEAD, EARLY_SLACK, ECONOMY_BOOST, ECONOMY_SHOPS, FUSION_PIECE_BOOST, LAST_PIECE_BOOST, LOADOUT_MIN, LOW_LP_SLOPE,
    BROKEN_LIMITER, COPIES_FROM, FAMILY_BASE, FAMILY_CAP, FAMILY_PER_CARD, NOT_OWNED, OfferWeight, PRICEY, RANDOM_SLOT_BOOSTED,
    SHOP_RELIC_WEIGHT, SKIP_VISITS, SKIPPED, WEIGHTED_SHOP_SLOTS,
};
pub use themes::{THEME_CATEGORY, THEME_CATEGORY_MEDIUM, THEME_START, THEME_TOP, ThemeChance, theme_chance};
pub use tags::card_tags;
pub use themes::{ThemeGroup, ThemeKind};

pub(crate) use tags::TagIndex;

/// How much of the Deck a feature must fill for the full gain: Attributes
/// and Types ("BROAD"), Levels, walls and the like ("COMMON"), or a count of
/// cards ("NARROW", see [`Affinity::narrow_progress`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Share {
    Broad,
    Common,
    Narrow,
}

impl Share {
    /// The Deck share that earns the full gain (lowered 30% upstream on
    /// 2026-11-13, so each matching card adds more).
    pub fn full(self) -> f64 {
        match self {
            Share::Broad => 0.245,
            Share::Common => 0.175,
            Share::Narrow => 0.07,
        }
    }
}

/// One way a Deck can suit a sigil: cards with any of `tags`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WeightRule {
    pub tags: Vec<String>,
    pub share: Share,
}

/// Cards a sigil does nothing without: `count` of the `names` in the card
/// pool ("SPECIFIC_CARDS").
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NamedCards {
    pub names: Vec<String>,
    pub count: usize,
}

/// `weights.json`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct WeightsDef {
    /// Per sigil: the Deck features it suits, strongest group counts
    /// ("RULES" then "EXTRA_RULES").
    #[serde(default)]
    pub rules: BTreeMap<String, Vec<WeightRule>>,
    /// Per archetype sigil: the cards of its archetype. It is offered only
    /// while the card pool holds one ("has_member").
    #[serde(default)]
    pub themes: BTreeMap<String, Vec<CardId>>,
    /// Sigils offered less often by design ("RARITY").
    #[serde(default)]
    pub rarity: BTreeMap<String, f64>,
    #[serde(default)]
    pub needs: BTreeMap<String, NamedCards>,
    /// LP recovery: between duels, in the duel, and the last stand
    /// ("HEAL_BETWEEN", "HEAL_IN_DUEL", "LAST_STAND").
    #[serde(default)]
    pub heal_between: Vec<String>,
    #[serde(default)]
    pub heal_in_duel: Vec<String>,
    #[serde(default)]
    pub last_stand: Vec<String>,
    /// Sigils whose main job is coins ("ECONOMY_RELICS").
    #[serde(default)]
    pub economy: Vec<String>,
    /// Themes almost every Deck fits gain less: tag (several joined with
    /// `+`, sorted) and factor ("THEME_DAMPEN").
    #[serde(default)]
    pub dampen: BTreeMap<String, f64>,
    /// Archetype (set code, low 12 bits) → its cards.
    #[serde(default)]
    pub card_sets: BTreeMap<String, Vec<CardId>>,
    /// Sigils that work on the shop itself and the two pickers: a flat
    /// weight in every offer, whatever the run ("SHOP_RELICS").
    #[serde(default)]
    pub shop: Vec<String>,
    /// Archetype sigils weighed by their matching Deck cards ("FAMILY").
    #[serde(default)]
    pub family: Vec<String>,
}

/// What weighting needs that the data alone gives, worked out at load.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct WeightIndex {
    /// Per sigil: its rules (imported, or made from its boost fields).
    pub rules: HashMap<String, Vec<WeightRule>>,
    /// Per archetype sigil: the cards of its archetype family (lists that
    /// share half their cards merge).
    pub lists: HashMap<String, HashSet<CardId>>,
    /// Theme groups, in a fixed order.
    pub themes: Vec<ThemeGroup>,
    /// Every sigil a shop category lists ("CATEGORY_RELICS").
    pub mapped: HashSet<String>,
    /// Each card's archetypes.
    pub card_sets: HashMap<CardId, Vec<u32>>,
}

impl WeightIndex {
    pub fn build(data: &RogueData) -> Self {
        let w = &data.weights;
        let mut rules: HashMap<String, Vec<WeightRule>> = HashMap::new();
        for s in &data.sigils {
            if let Some(r) = w.rules.get(&s.id) {
                rules.insert(s.id.clone(), r.clone());
            } else if !w.themes.contains_key(&s.id) && !w.rules.is_empty() {
                // Imported data covers this sigil: no rule means none.
                continue;
            } else if let Some(r) = derived_rules(s) {
                rules.insert(s.id.clone(), r);
            }
        }
        let lists = themes::family_lists(&w.themes);
        let themes = themes::groups(data, &rules, &lists);
        let mapped = data.categories.iter().flat_map(|c| c.sigils.all()).map(str::to_string).collect();
        let mut card_sets: HashMap<CardId, Vec<u32>> = HashMap::new();
        for (code, ids) in &w.card_sets {
            let Ok(code) = code.parse::<u32>() else { continue };
            for id in ids {
                card_sets.entry(*id).or_default().push(code);
            }
        }
        Self { rules, lists, themes, mapped, card_sets }
    }
}

/// A rule from a sigil's own boost (races, attributes, Levels, Normal),
/// for sigils `weights.json` doesn't list (with no imported data at all).
fn derived_rules(s: &super::SigilDef) -> Option<Vec<WeightRule>> {
    if s.is_fusion() || !s.has_boost() {
        return None;
    }
    let mut out = Vec::new();
    if !s.races.is_empty() {
        out.push(WeightRule { tags: s.races.iter().map(|r| format!("race:{}", r.to_lowercase())).collect(), share: Share::Broad });
    }
    if !s.attributes.is_empty() {
        out.push(WeightRule { tags: s.attributes.iter().map(|a| format!("attr:{}", a.to_lowercase())).collect(), share: Share::Broad });
    }
    if s.normal {
        out.push(WeightRule { tags: vec!["normal".into()], share: Share::Common });
    }
    match (s.level_min, s.level_max) {
        (Some(4), Some(4)) => out.push(WeightRule { tags: vec!["level:4".into()], share: Share::Broad }),
        (Some(7..), _) => out.push(WeightRule { tags: vec!["level:7+".into()], share: Share::Narrow }),
        (Some(5..), _) => out.push(WeightRule { tags: vec!["level:high".into()], share: Share::Common }),
        (_, Some(..=3)) => out.push(WeightRule { tags: vec!["level:low".into()], share: Share::Common }),
        _ => {}
    }
    (!out.is_empty()).then_some(out)
}

/// A shop category's sigils, by how closely they fit it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SigilTiers {
    #[serde(default)]
    pub strong: Vec<String>,
    #[serde(default)]
    pub medium: Vec<String>,
    #[serde(default)]
    pub light: Vec<String>,
}

impl SigilTiers {
    pub fn all(&self) -> impl Iterator<Item = &str> {
        self.strong.iter().chain(&self.medium).chain(&self.light).map(String::as_str)
    }

    /// `{sigil: tier}`; a sigil in several takes its strongest.
    pub fn map(&self) -> Tiers {
        let mut out = Tiers::new();
        for (tier, list) in [(Tier::Light, &self.light), (Tier::Medium, &self.medium), (Tier::Strong, &self.strong)] {
            for s in list {
                out.insert(s.clone(), tier);
            }
        }
        out
    }
}

/// How closely a sigil fits a shop category: strong takes the whole
/// [`CATEGORY_RELIC_BOOST`], medium and light that share of its gain
/// ("CATEGORY_TIERS_SHARE": ×5, ×3, ×2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Tier {
    Light,
    Medium,
    Strong,
}

impl Tier {
    pub fn share(self) -> f64 {
        match self {
            Tier::Strong => 1.0,
            Tier::Medium => 0.5,
            Tier::Light => 0.25,
        }
    }
}

pub type Tiers = BTreeMap<String, Tier>;

/// The picked guidance's sigils weigh up to this much more in the shop
/// after the duel ("CATEGORY_RELIC_BOOST").
pub const CATEGORY_RELIC_BOOST: f64 = 5.0;
/// See [`Affinity::deck_chance`].
pub const DECK_BASE_CHANCE: f64 = 0.02;
pub const DECK_CHANCE_PER_COIN: f64 = 0.0001;
pub const DECK_MAX_CHANCE: f64 = 0.2;

/// The weighting's view of a run: its Deck, card pool, sigils, duelist and
/// LP. [`Affinity::none`] weighs nothing (every offer as likely).
#[derive(Debug, Clone)]
pub struct Affinity<'a> {
    pub(crate) data: &'a RogueData,
    db: Option<&'a CardDb>,
    /// Everything weighs 1 (no run to weigh by).
    neutral: bool,
    /// Copies of each card in the Deck (Main and Extra).
    deck: BTreeMap<CardId, u32>,
    /// Every owned card (Deck and trunk).
    pool: HashSet<CardId>,
    /// Names (`CardDb::name_key`) owned at the run's copy limit (Deck and
    /// trunk together; Harpie Lady 1/2/3 count as Harpie Lady): the shop
    /// sells no more singles of them.
    maxed: HashSet<CardId>,
    /// The most copies of any one owned card (Broken Limiter's weight).
    most_copies: u32,
    /// Coins held on leaving the last shop, and whether the run buys cards
    /// at all (not Copycat): the shop's deck offer.
    coins_left_shop: u32,
    buys_cards: bool,
    /// Owned sigil ids.
    pub(crate) owned: Vec<String>,
    /// Those whose effects on the shop hold ([`RogueRun::shop_sigils`]).
    pub(crate) stocking: Vec<String>,
    /// The Duel Spirit's passive, which may count for a group.
    pub(crate) passive: Option<String>,
    favored: Vec<String>,
    deck_min: usize,
    /// Shops so far this run (the shop after round `n`'s win is `n`).
    round: u32,
    coins: u32,
    lp: Option<i32>,
    heal_cap: i32,
    /// Glass Shard: every duel starts at a fixed LP, so healing between
    /// duels does nothing.
    fixed_lp: bool,
    /// Sigils offered and not bought, and for how many more restocks.
    skips: BTreeMap<String, u32>,
    /// The duelist's own booster (sold in every shop's third pack slot).
    pub(crate) character_pack: Option<String>,
    /// Spirit Mode: the player's Duel Spirit, where its own packs are sold
    /// ([`crate::halves`]).
    pub(crate) spirit: Option<String>,
    /// Shared by copies ([`Affinity::at_shop`]): worked out once.
    tags: Rc<OnceCell<TagIndex>>,
}

/// Spirit Mode: the sigils of a group that has one in a slot, which weigh
/// as a loadout's favored ones do.
fn of_your_groups(data: &RogueData, run: &RogueRun) -> Vec<String> {
    let groups: Vec<&str> = run.group_ranks(data).iter().map(|g| g.group.id.as_str()).collect();
    data.sigils.iter().filter(|s| s.groups.iter().any(|g| groups.contains(&g.as_str()))).map(|s| s.id.clone()).collect()
}

impl<'a> Affinity<'a> {
    /// No weighting: every offer as likely (owning `owned`).
    pub fn none(data: &'a RogueData) -> Self {
        Self {
            data,
            db: None,
            neutral: true,
            deck: BTreeMap::new(),
            pool: HashSet::new(),
            maxed: HashSet::new(),
            most_copies: 0,
            coins_left_shop: 0,
            buys_cards: true,
            owned: Vec::new(),
            stocking: Vec::new(),
            passive: None,
            favored: Vec::new(),
            deck_min: super::ROGUE_DECK_MIN,
            round: 0,
            coins: 0,
            lp: None,
            heal_cap: super::HEAL_CAP,
            fixed_lp: false,
            skips: BTreeMap::new(),
            character_pack: None,
            spirit: None,
            tags: Rc::default(),
        }
    }

    /// [`Affinity::none`], owning `owned`.
    pub fn neutral(data: &'a RogueData, owned: &[String]) -> Self {
        Self { owned: owned.to_vec(), stocking: owned.to_vec(), ..Self::none(data) }
    }

    /// The weighting for `run`, whose Deck is `deck` and `extra` and whose
    /// other owned cards are `trunk` (card and copies), holding `coins`.
    pub fn new(
        db: &'a CardDb,
        data: &'a RogueData,
        run: &RogueRun,
        deck: &[CardId],
        extra: &[CardId],
        trunk: impl IntoIterator<Item = (CardId, u32)>,
        coins: u32,
    ) -> Self {
        let mut copies = BTreeMap::new();
        for id in deck.iter().chain(extra) {
            if db.get(*id).is_some() {
                *copies.entry(*id).or_insert(0) += 1;
            }
        }
        let mut pool: HashSet<CardId> = copies.keys().copied().collect();
        let mut owned: BTreeMap<CardId, u32> = copies.clone();
        for (id, n) in trunk {
            pool.insert(id);
            *owned.entry(id).or_insert(0) += n;
        }
        let most_copies = owned.values().copied().max().unwrap_or(0);
        let maxed = match run.copy_limit() {
            Some(limit) => {
                let mut named: BTreeMap<CardId, u32> = BTreeMap::new();
                for (id, n) in owned {
                    *named.entry(db.name_key(id)).or_insert(0) += n;
                }
                named.into_iter().filter(|&(_, n)| n as usize >= limit).map(|(key, _)| key).collect()
            }
            None => HashSet::new(),
        };
        let loadout = run.loadout_of(data);
        let character_pack = loadout.and_then(|(_, l)| {
            l.packs.iter().find(|code| db.set(code).is_some_and(|s| s.kind == SetKind::Character && !s.cards.is_empty())).cloned()
        });
        Self {
            data,
            db: Some(db),
            neutral: false,
            deck: copies,
            pool,
            maxed,
            most_copies,
            coins_left_shop: run.coins_left_shop,
            buys_cards: !run.copies_deck(),
            owned: run.all_sigils(),
            stocking: run.shop_sigils().to_vec(),
            passive: run.duel_spirit(data).map(|(_, s)| s.passive.clone()),
            favored: if run.spirit.is_some() { of_your_groups(data, run) } else { loadout.map(|(_, l)| l.favored.clone()).unwrap_or_default() },
            deck_min: run.deck_min(),
            round: run.round,
            coins,
            lp: Some(run.lp),
            heal_cap: run.heal_cap(data),
            fixed_lp: run.owned(data).any(|s| s.start_lp.is_some()),
            skips: run.sigil_skips.clone(),
            character_pack,
            spirit: loadout.filter(|_| run.spirit.is_some() && db.halves().is_some()).map(|(c, _)| c.id.clone()),
            tags: Rc::default(),
        }
    }

    /// This weighting for the shop after round `round`'s win, with the
    /// restock's `skips`.
    pub fn at_shop(&self, round: u32, skips: &BTreeMap<String, u32>) -> Self {
        Self { round, skips: skips.clone(), ..self.clone() }
    }

    /// The same, holding `coins`.
    pub fn with_coins(&self, coins: u32) -> Self {
        Self { coins, ..self.clone() }
    }

    /// Copies of each card in the Deck.
    pub(crate) fn deck(&self) -> &BTreeMap<CardId, u32> {
        &self.deck
    }

    /// Shops so far this run, the one being rolled counted.
    pub(crate) fn round(&self) -> u32 {
        self.round
    }

    pub fn is_neutral(&self) -> bool {
        self.neutral
    }

    fn tags(&self) -> Option<&TagIndex> {
        let db = self.db?;
        Some(self.tags.get_or_init(|| TagIndex::build(db, &self.data.weight_index.card_sets)))
    }

    /// Cards in the Deck.
    fn deck_total(&self) -> u32 {
        self.deck.values().sum()
    }

    /// How far a narrow theme of `count` cards is: 2 cards half the boost,
    /// 5 the full boost in a 20-card Deck, scaled with the Deck minimum
    /// ("narrow_progress").
    pub(crate) fn narrow_progress(&self, count: u32) -> f64 {
        const HALF: f64 = 2.0;
        const FULL: f64 = 5.0;
        const BASE_DECK: f64 = 20.0;
        let x = count as f64 * BASE_DECK / self.deck_min.max(1) as f64;
        if x <= HALF {
            0.5 * x / HALF
        } else {
            (0.5 + 0.5 * (x - HALF) / (FULL - HALF)).min(1.0)
        }
    }

    /// Whether `id` is owned (Deck or trunk).
    pub(crate) fn in_pool(&self, id: CardId) -> bool {
        self.pool.contains(&id)
    }

    /// Whether the card pool holds `id`'s name at the copy limit.
    pub(crate) fn maxed(&self, id: CardId) -> bool {
        self.maxed.contains(&self.db.map_or(id, |db| db.name_key(id)))
    }

    /// Every owned card (Deck and trunk).
    pub(crate) fn pool(&self) -> impl Iterator<Item = CardId> + '_ {
        self.pool.iter().copied()
    }

    /// The coins held.
    pub(crate) fn coins(&self) -> u32 {
        self.coins
    }

    /// The chance a new shop offers a Starter or Structure Deck, before
    /// sigils raise it: [`DECK_BASE_CHANCE`] plus [`DECK_CHANCE_PER_COIN`]
    /// per coin held on leaving the last shop, up to [`DECK_MAX_CHANCE`]
    /// ("base_chance", "chance_per_gold", "max_chance"). None without a run
    /// or for a run that can't buy cards.
    pub fn deck_chance(&self) -> f64 {
        if self.neutral || !self.buys_cards {
            return 0.0;
        }
        (DECK_BASE_CHANCE + DECK_CHANCE_PER_COIN * f64::from(self.coins_left_shop)).min(DECK_MAX_CHANCE)
    }

    /// The sigils that can be offered now: obtainable, and an archetype
    /// sigil only once the card pool holds one of its cards ("has_member").
    /// A shop stock sigil `weights.json` has no list for yet counts its
    /// stock's cards ([`super::RunEffect::ShopStock`]).
    pub fn offerable(&self) -> Vec<String> {
        let all = self.data.obtainable(&self.owned);
        if self.neutral {
            return all;
        }
        all.into_iter()
            .filter(|s| match self.data.weight_index.lists.get(s) {
                Some(ids) => ids.iter().any(|id| self.in_pool(*id)),
                None => self.data.sigil(s).is_none_or(|d| {
                    let stock: Vec<CardId> = d
                        .run
                        .iter()
                        .filter_map(|e| match e {
                            super::RunEffect::ShopStock { cards, missing_first, .. } => Some(cards.iter().chain(missing_first)),
                            _ => None,
                        })
                        .flatten()
                        .copied()
                        .collect();
                    stock.is_empty() || stock.iter().any(|id| self.in_pool(*id))
                }),
            })
            .collect()
    }
}
