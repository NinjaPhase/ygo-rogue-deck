use rand::seq::SliceRandom;
use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;
use serde::{Deserialize, Serialize};

use crate::card::{CardDb, CardId, CardSet, Rarity, Region, SetKind};
use crate::halves::ShopFor;

use super::affinity::{Affinity, CATEGORY_RELIC_BOOST, CATEGORY_WEIGHTED_SLOTS, Tiers};
use super::data::{CategoryDef, Guarantee, GuaranteeSlot, Guidance, RogueData};
use super::sigil_run::{RunEffect, discount, discount_of, owns_fusion_material};
use super::{DECK_PRICE, GUIDANCE_CHOICES, GUIDED_CARDS, SHOP_CARDS, SHOP_PACKS, SHOP_SIGILS, START_SET};

/// The sigils' stock draws from its own stream (`seed` xor this).
const SIGIL_STOCK_STREAM: u64 = 0x7369_6769_6c73_746b;

/// Spirit Mode's packs too, in the shop, on the paths and on a top-up.
const SPIRIT_PACK_STREAM: u64 = 0x7370_6972_6974_7061;

/// What the shop sells after a round. Kept in the save so it is not
/// rerolled on reload; bought items stay listed as sold.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShopOffer {
    pub cards: Vec<(CardId, Rarity, bool)>,
    /// The set each card is printed in, by index (`None`: any print with
    /// the standard art; missing in saves from before this was kept).
    #[serde(default)]
    pub card_sets: Vec<Option<String>>,
    /// One `sold` flag per pack.
    pub packs: Vec<bool>,
    /// Sigil ids, with a `sold` flag.
    pub sigils: Vec<(String, bool)>,
    /// Each pack's set code (saves from before this was kept: `START_SET`).
    #[serde(default)]
    pub pack_sets: Vec<String>,
    /// The guidance that shaped this shop, kept for rerolls (a guided pack
    /// or sigil, once bought, is dropped from it).
    #[serde(default)]
    pub guidance: Option<Guidance>,
    /// Times this shop was rerolled.
    #[serde(default)]
    pub rerolls: u32,
    /// Cursed Restock's free rerolls used in this shop.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub free_rerolls_used: u32,
    /// Something was bought from this stock (Cursed Restock allows one).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub stock_bought: bool,
    /// The sigil that put each card in stock, by index (`None`: the
    /// shop's own stock, which comes first). See [`ShopOffer::stock_len`].
    #[serde(default)]
    pub card_from: Vec<Option<String>>,
    /// A Starter or Structure Deck for sale (its set code) and its `sold`
    /// flag (Structured Approach).
    #[serde(default)]
    pub deck: Option<(String, bool)>,
    /// The roll's seed, for what buying from it draws (a sigil's cards).
    #[serde(default)]
    pub seed: u64,
    /// Cards the sigils bought here added to the card pool, in order.
    #[serde(default)]
    pub sigil_cards: Vec<CardId>,
    /// Rolled as general stock (a reroll without Resupply): no themed row,
    /// whatever the guidance.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub general: bool,
    /// The sigil (by index) that costs 0 coins here (Jar of Greed; see
    /// `RogueRun::greed_free_sigil`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub greed: Option<usize>,
}

fn is_zero(n: &u32) -> bool {
    *n == 0
}

/// The price of a shop's next reroll after `rerolls` of them: 10, then
/// 20, 40, 60, 80, ... (20 more each time).
pub fn reroll_price(rerolls: u32) -> u32 {
    match rerolls {
        0 => 10,
        n => 20 * n,
    }
}

impl ShopOffer {
    pub fn roll(db: &CardDb, data: &RogueData, owned: &[String], seed: u64) -> Self {
        Self::roll_guided(db, data, None, &Affinity::neutral(data, owned), false, seed)
    }

    /// The guided category and how many of the first cards are of it (the
    /// shop's themed row): none without guidance.
    pub fn guided<'a>(&self, data: &'a RogueData) -> Option<(&'a CategoryDef, usize)> {
        if self.general {
            return None;
        }
        let category = data.category(self.guidance.as_ref()?.category.as_deref()?)?;
        let n = self.cards.iter().take(GUIDED_CARDS).take_while(|(id, _, _)| category.holds(*id)).count();
        (n > 0).then_some((category, n))
    }

    /// A shop shaped by `guidance` and weighed by `aff` (see
    /// `docs/rogue/OFFER_WEIGHTS.md`): its first [`GUIDED_CARDS`] cards are the
    /// guided category's shelf ([`category_shelf`]), its first pack is the
    /// guided set and its first sigil the guided one (each only if it can
    /// be); its third pack is the duelist's own booster. `favor`: the
    /// guided category's sigils weigh more (the shop right after the duel,
    /// not a reroll).
    pub fn roll_guided(
        db: &CardDb,
        data: &RogueData,
        guidance: Option<&Guidance>,
        aff: &Affinity,
        favor: bool,
        seed: u64,
    ) -> Self {
        Self::roll_with(db, data, guidance, aff, favor, true, true, seed)
    }

    /// A reroll of a shop shaped by `guidance` (upstream's general stock):
    /// its singles lose the guided category unless a sigil keeps it
    /// (Resupply, [`RunEffect::KeepBoostOnReroll`]), and the duelist's own
    /// booster isn't restocked unless one does (Morphing Jar #2,
    /// [`RunEffect::RerollCharacterPack`]). The guided pack stays
    /// guaranteed until bought; the guided sigil only with Resupply
    /// (upstream: "Rerolls don't keep it").
    pub fn roll_reroll(db: &CardDb, data: &RogueData, guidance: Option<&Guidance>, aff: &Affinity, seed: u64) -> Self {
        let owns = |pred: fn(&RunEffect) -> bool| aff.stocking.iter().filter_map(|id| data.sigil(id)).any(|s| s.run.iter().any(pred));
        let boost = owns(|e| *e == RunEffect::KeepBoostOnReroll);
        let character = owns(|e| *e == RunEffect::RerollCharacterPack);
        Self::roll_with(db, data, guidance, aff, false, boost, character, seed)
    }

    /// [`ShopOffer::roll_guided`]; without `boost` the singles ignore the
    /// guided category and the guided sigil isn't guaranteed, without `character` the duelist's booster isn't
    /// in the last pack slot.
    #[allow(clippy::too_many_arguments)]
    fn roll_with(
        db: &CardDb,
        data: &RogueData,
        guidance: Option<&Guidance>,
        aff: &Affinity,
        favor: bool,
        boost: bool,
        character: bool,
        seed: u64,
    ) -> Self {
        let mut rng = ChaCha8Rng::seed_from_u64(seed);
        let sets = pack_sets(db);
        let category = guidance.and_then(|g| data.category(g.category.as_deref()?));
        let guided = category.filter(|_| boost);
        let owned_effects: Vec<&RunEffect> = aff.stocking.iter().filter_map(|id| data.sigil(id)).flat_map(|s| &s.run).collect();
        let extra_packs: u32 = owned_effects.iter().filter_map(|e| if let RunEffect::ShopPacks { count } = e { Some(*count) } else { None }).sum();
        let extra_sigils: u32 = owned_effects.iter().filter_map(|e| if let RunEffect::ShopSigils { count } = e { Some(*count) } else { None }).sum();
        let pack_pool = random_pack_pool(db, data, aff, &mut rng);
        // Upstream's singles (`restock`): any card in the game, less those
        // the card pool holds at the copy limit (unless that leaves none),
        // no repeats. One is Spell and Trap removal (the last), the first
        // GUIDED_CARDS the guided category's shelf or else weighed by the
        // Deck, the rest weighed by the Deck.
        let all = db.acquirable_ids();
        let open: Vec<CardId> = all.iter().copied().filter(|&id| !aff.maxed(id)).collect();
        let mut eligible = if open.is_empty() { all } else { open };
        let removal = {
            let known = |id: &CardId| db.get(*id).is_some();
            let pool: Vec<CardId> = data.shop.removal.iter().copied().filter(|id| known(id) && eligible.contains(id)).collect();
            let pool = if pool.is_empty() { data.shop.removal.iter().copied().filter(known).collect() } else { pool };
            (!pool.is_empty()).then(|| weighted(&pool, |id| data.shop.card_weight(*id), &mut rng))
        };
        eligible.retain(|id| Some(*id) != removal);
        let guided_pool: Vec<CardId> = guided
            .map(|c| c.cards.iter().copied().filter(|id| eligible.binary_search(id).is_ok()).collect())
            .unwrap_or_default();
        let mult = stock_multipliers(db, data, aff, &eligible);
        // A fusion-heavy Deck: Polymerization x3 in every single slot.
        let poly = aff.fusion_deck();
        let base = |id: CardId| {
            let w = data.shop.card_weight(id);
            if poly && id == crate::rogue::affinity::POLYMERIZATION { w * crate::rogue::affinity::POLY_BOOST } else { w }
        };
        let weight = |id: CardId| base(id) * mult.get(&id).copied().unwrap_or(1.0);
        let general = guided.is_none() || guided_pool.is_empty();
        let mut top = match guided {
            Some(c) if !general => category_shelf(db, c, &guided_pool, &eligible, weight, base, &mut rng),
            _ => sample(&eligible, GUIDED_CARDS, weight, &mut rng),
        };
        // General stock under an Exodia category still shows a piece
        // among its first cards (upstream's `guarantee_exodia`).
        if general && let Some(g) = category.and_then(|c| c.guarantee.as_ref()).filter(|g| g.slot == GuaranteeSlot::First) {
            guarantee(db, g, &mut top, &mut rng);
        }
        let left: Vec<CardId> = eligible.iter().copied().filter(|id| !top.contains(id)).collect();
        let rest = SHOP_CARDS.saturating_sub(top.len() + usize::from(removal.is_some()));
        let rest = sample(&left, rest, weight, &mut rng);
        let cards: Vec<(CardId, Rarity, bool)> =
            top.into_iter().chain(rest).chain(removal).map(|id| (id, card_rarity(db, id), false)).collect();
        let card_sets: Vec<Option<String>> = vec![None; cards.len()];
        // Random packs, no repeats while there are enough sets.
        let mut left: Vec<&CardSet> = Vec::new();
        let mut pack_sets: Vec<String> = (0..SHOP_PACKS + extra_packs as usize)
            .map(|_| {
                if left.is_empty() {
                    left = pack_pool.clone();
                }
                match left.len() {
                    0 => START_SET.to_string(),
                    n => left.remove(rng.gen_range(0..n)).code.clone(),
                }
            })
            .collect();
        if let Some(code) = guidance.and_then(|g| g.pack.as_deref())
            && sets.iter().any(|s| s.code == code)
            && let Some(first) = pack_sets.first_mut()
        {
            *first = code.to_string();
        }
        // The duelist's own booster takes the third slot (the last of
        // three); a Booster Box's packs after it never repeat one on sale.
        if let Some(code) = aff.character_pack.as_ref().filter(|_| character)
            && pack_sets.len() > 1
        {
            let at = (SHOP_PACKS - 1).min(pack_sets.len() - 1);
            pack_sets[at] = code.clone();
            for n in at + 1..pack_sets.len() {
                if pack_sets[..n].contains(&pack_sets[n]) {
                    let spare: Vec<&str> = pack_pool.iter().map(|s| s.code.as_str()).filter(|c| !pack_sets.iter().any(|p| p == c)).collect();
                    if !spare.is_empty() {
                        pack_sets[n] = spare[rng.gen_range(0..spare.len())].to_string();
                    }
                }
            }
        }
        // Spirit Mode's own packs instead: a path's promise is kept once.
        if let Some((halves, spirit)) = db.halves().zip(aff.spirit.as_deref()) {
            let of = ShopFor {
                spirit,
                deck: aff.deck(),
                duel: favor.then(|| aff.round()),
                own: character,
                first: guidance.filter(|_| favor).and_then(|g| g.pack.as_deref()).filter(|code| db.set(code).is_some()),
                count: pack_sets.len(),
            };
            pack_sets = halves.shop(db, &of, &mut ChaCha8Rng::seed_from_u64(seed ^ SPIRIT_PACK_STREAM));
        }
        let mut options = aff.offerable();
        let mut sigils: Vec<String> = Vec::new();
        if let Some(want) = guidance
            .filter(|_| boost)
            .and_then(|g| g.sigil.as_deref())
            .and_then(|id| data.sigil(id))
            && let Some(pos) = options.iter().position(|s| *s == want.id)
        {
            sigils.push(options.remove(pos));
        }
        let tiers = match (favor, guided) {
            (true, Some(b)) => b.sigils.map(),
            _ => Tiers::new(),
        };
        // Rusted Compass: 2 more.
        let compass = if aff.stocking.iter().any(|s| s == super::RUSTED_COMPASS) { super::COMPASS_SIGILS } else { 0 };
        let more = (SHOP_SIGILS + extra_sigils as usize + compass).saturating_sub(sigils.len());
        let taken = sigils.len();
        sigils.extend(aff.shop_sample(&options, more, &mut rng, &tiers, CATEGORY_RELIC_BOOST, taken));
        let mut offer = Self {
            cards,
            card_sets,
            packs: vec![false; pack_sets.len()],
            sigils: sigils.into_iter().map(|s| (s, false)).collect(),
            pack_sets,
            guidance: guidance.cloned(),
            rerolls: 0,
            free_rerolls_used: 0,
            stock_bought: false,
            card_from: Vec::new(),
            deck: None,
            seed,
            sigil_cards: Vec::new(),
            general: guidance.is_some_and(|g| g.category.is_some()) && !boost,
            greed: None,
        };
        // Its own stream, so the rolls above stay as they were.
        offer.sigil_stock(db, data, aff, &sets, &mut ChaCha8Rng::seed_from_u64(seed ^ SIGIL_STOCK_STREAM));
        offer
    }

    /// The owned sigils' additions to a new stock ([`RunEffect::ShopStock`],
    /// [`RunEffect::ShopUltra`], [`RunEffect::ShopDeck`]), after the
    /// shop's own cards.
    fn sigil_stock(&mut self, db: &CardDb, data: &RogueData, aff: &Affinity, sets: &[&CardSet], rng: &mut impl Rng) {
        let effects: Vec<(&str, &RunEffect)> = aff
            .stocking
            .iter()
            .filter_map(|id| data.sigil(id))
            .flat_map(|s| s.run.iter().map(move |e| (s.id.as_str(), e)))
            .collect();
        let mut deck_chance = 0u32;
        for (sigil, effect) in effects {
            match effect {
                RunEffect::ShopStock { .. } => {
                    let pool: Vec<CardId> = effect
                        .stock_pool(|id| aff.in_pool(id), |id| owns_fusion_material(db, id, aff.pool()))
                        .into_iter()
                        // Not one owned at the copy limit, as upstream.
                        .filter(|&id| db.get(id).is_some() && !aff.maxed(id))
                        .collect();
                    if !pool.is_empty() {
                        let id = pool[rng.gen_range(0..pool.len())];
                        self.add_stock(id, card_rarity(db, id), None, sigil);
                    }
                }
                RunEffect::ShopUltra { count } => {
                    // Ultra Rare prints in the packs on sale, not in stock yet.
                    let mut ultras: Vec<(CardId, &str)> = Vec::new();
                    for set in sets {
                        for &(id, r) in &set.cards {
                            if r == Rarity::Ultra && !ultras.iter().any(|(u, _)| *u == id) {
                                ultras.push((id, set.code.as_str()));
                            }
                        }
                    }
                    for _ in 0..*count {
                        let fresh: Vec<(CardId, &str)> = ultras.iter().copied().filter(|(id, _)| !self.cards.iter().any(|c| c.0 == *id)).collect();
                        let pick = if fresh.is_empty() { &ultras } else { &fresh };
                        if pick.is_empty() {
                            break;
                        }
                        let (id, set) = pick[rng.gen_range(0..pick.len())];
                        self.add_stock(id, Rarity::Ultra, Some(set.to_string()), sigil);
                    }
                }
                RunEffect::ShopDeck { percent } => deck_chance = deck_chance.max(*percent),
                _ => {}
            }
        }
        // Structured Approach raises the coins' chance to its own.
        let chance = aff.deck_chance().max(f64::from(deck_chance) / 100.0);
        if chance > 0.0 {
            let decks: Vec<&CardSet> = db.ready_sets().filter(|s| s.kind == SetKind::Deck && s.region == Region::Tcg && !s.cards.is_empty()).collect();
            // Rolled even when the deck can't be paid for, so the odds
            // after it stay; one the player can't afford isn't offered.
            if !decks.is_empty() && rng.r#gen::<f64>() < chance {
                let deck = decks[rng.gen_range(0..decks.len())];
                if aff.is_neutral() || aff.coins() >= discount(DECK_PRICE, discount_of(data, &aff.stocking)) {
                    self.deck = Some((deck.code.clone(), false));
                }
            }
        }
    }

    /// Card `id` put in stock by `sigil`.
    fn add_stock(&mut self, id: CardId, rarity: Rarity, set: Option<String>, sigil: &str) {
        self.card_sets.resize(self.cards.len(), None);
        self.card_from.resize(self.cards.len(), None);
        self.cards.push((id, rarity, false));
        self.card_sets.push(set);
        self.card_from.push(Some(sigil.to_string()));
    }

    /// Add packs until the shop has as many as the owned sigils give
    /// ([`RunEffect::ShopPacks`]; Booster Box bought here), none already on
    /// sale.
    pub fn top_up_packs(&mut self, db: &CardDb, data: &RogueData, aff: &Affinity) {
        let extra: u32 = aff.stocking.iter().filter_map(|id| data.sigil(id)).flat_map(|s| &s.run).filter_map(|e| if let RunEffect::ShopPacks { count } = e { Some(*count) } else { None }).sum();
        let want = SHOP_PACKS + extra as usize;
        if let Some(halves) = db.halves().filter(|_| aff.spirit.is_some()) {
            let more = want.saturating_sub(self.packs.len());
            let mut rng = self.buy_rng(SPIRIT_PACK_STREAM ^ self.packs.len() as u64);
            let new = halves.random(more, self.pack_sets.iter().map(String::as_str), &mut rng);
            self.pack_sets.resize(self.packs.len(), START_SET.to_string());
            self.packs.resize(self.packs.len() + new.len(), false);
            self.pack_sets.extend(new);
            return;
        }
        let mut rng = self.buy_rng(0x7061_636b ^ self.packs.len() as u64);
        let pool = random_pack_pool(db, data, aff, &mut rng);
        while self.packs.len() < want {
            let spare: Vec<&str> = pool.iter().map(|s| s.code.as_str()).filter(|c| !self.pack_sets.iter().any(|p| p == c)).collect();
            if spare.is_empty() {
                break;
            }
            self.pack_sets.resize(self.packs.len(), START_SET.to_string());
            self.pack_sets.push(spare[rng.gen_range(0..spare.len())].to_string());
            self.packs.push(false);
        }
    }

    /// A random generator for what buying from this shop draws, from its
    /// seed and `stream`.
    pub fn buy_rng(&self, stream: u64) -> ChaCha8Rng {
        ChaCha8Rng::seed_from_u64(self.seed ^ stream.rotate_left(17))
    }

    /// Cards in the shop's own stock; the sigils' cards come after.
    pub fn stock_len(&self) -> usize {
        self.card_from.iter().position(Option::is_some).unwrap_or(self.cards.len()).min(self.cards.len())
    }

    /// The sigil that put card `i` in stock (`None`: the shop's own).
    pub fn card_sigil(&self, i: usize) -> Option<&str> {
        self.card_from.get(i)?.as_deref()
    }

    /// The set card `i` is printed in, if known.
    pub fn card_set(&self, i: usize) -> Option<&str> {
        self.card_sets.get(i)?.as_deref()
    }

    /// The art key of card `i` (`None`: standard art).
    pub fn card_art<'a>(&self, db: &'a CardDb, i: usize) -> Option<&'a str> {
        let &(id, _, _) = self.cards.get(i)?;
        db.art(self.card_set(i)?, id)
    }

    /// What the next reroll costs.
    pub fn reroll_price(&self) -> u32 {
        reroll_price(self.rerolls)
    }

    /// Pack `i` was bought. The guided pack (the first) isn't guaranteed
    /// again by a reroll.
    pub fn bought_pack(&mut self, i: usize) {
        if let Some(sold) = self.packs.get_mut(i) {
            *sold = true;
        }
        let first = self.pack_set(0).to_string();
        if i == 0
            && let Some(g) = &mut self.guidance
            && g.pack.as_deref() == Some(first.as_str())
        {
            g.pack = None;
        }
    }

    /// Sigil `i` was bought. The guided sigil isn't guaranteed again by a
    /// reroll.
    pub fn bought_sigil(&mut self, i: usize) {
        let Some((id, sold)) = self.sigils.get_mut(i) else {
            return;
        };
        *sold = true;
        if let Some(g) = &mut self.guidance
            && g.sigil.as_deref() == Some(id.as_str())
        {
            g.sigil = None;
        }
    }

    /// The set code of pack `i`.
    pub fn pack_set(&self, i: usize) -> &str {
        self.pack_sets.get(i).map_or(START_SET, String::as_str)
    }
}

/// A card's rarity for the shop: the lowest it has in any pack set; for a
/// card in no pack, the lowest in any deck (Common if it is in none).
pub fn card_rarity(db: &CardDb, id: CardId) -> Rarity {
    let lowest = |sets: Vec<&CardSet>| {
        sets.into_iter()
            .flat_map(|s| s.cards.iter())
            .filter(|(c, _)| *c == id)
            .map(|(_, r)| *r)
            .min()
    };
    lowest(pack_sets(db))
        .or_else(|| lowest(db.sets().iter().collect()))
        .unwrap_or(Rarity::Common)
}

/// Every card the packs hold whose [`card_rarity`] is Super Rare or higher,
/// and that is ready.
pub fn rare_cards(db: &CardDb) -> Vec<CardId> {
    let mut lowest = std::collections::BTreeMap::new();
    for (id, r) in pack_sets(db).into_iter().flat_map(|s| s.cards.iter()) {
        let kept = lowest.entry(*id).or_insert(*r);
        *kept = (*kept).min(*r);
    }
    lowest.into_iter().filter(|&(id, r)| r >= Rarity::Super && db.is_ready(id)).map(|(id, _)| id).collect()
}

/// A category's shelf, upstream's featured stock (`restock`): up to
/// [`GUIDED_CARDS`] of its cards (`own`), each weighed by its focus and
/// its card weight (`base`), the first [`CategoryDef::deck_slots`] of them
/// also by the Deck (`weight`), no repeats; a category with too few cards
/// fills the shelf from the rest of the stock (`stock`), by card weight. Exodia's shelf always shows a
/// piece, a Spirit or Union shelf a monster of its kind.
#[allow(clippy::too_many_arguments)]
fn category_shelf(
    db: &CardDb,
    c: &CategoryDef,
    own: &[CardId],
    stock: &[CardId],
    weight: impl Fn(CardId) -> f64,
    base: impl Fn(CardId) -> f64,
    rng: &mut impl Rng,
) -> Vec<CardId> {
    let count = GUIDED_CARDS.min(own.len());
    let deck = c.deck_slots(count);
    let mut top = sample(own, deck, |id| c.focus(id) * weight(id), rng);
    let left: Vec<CardId> = own.iter().copied().filter(|id| !top.contains(id)).collect();
    top.extend(sample(&left, count - top.len(), |id| c.focus(id) * base(id), rng));
    let left: Vec<CardId> = stock.iter().copied().filter(|id| !top.contains(id)).collect();
    top.extend(sample(&left, GUIDED_CARDS - top.len(), &base, rng));
    if let Some(g) = &c.guarantee {
        guarantee(db, g, &mut top, rng);
    }
    top
}

/// Put one of `g`'s cards in `top` (its first or last slot) unless one is
/// there ("guarantee_exodia", "guarantee_type").
fn guarantee(db: &CardDb, g: &Guarantee, top: &mut [CardId], rng: &mut impl Rng) {
    if top.is_empty() || top.iter().any(|id| g.cards.contains(id)) {
        return;
    }
    let known: Vec<CardId> = g.cards.iter().copied().filter(|id| db.get(*id).is_some()).collect();
    let fresh: Vec<CardId> = known.iter().copied().filter(|id| !top.contains(id)).collect();
    let pick = match (g.slot, fresh.is_empty()) {
        (GuaranteeSlot::First, true) if !known.is_empty() => known[rng.gen_range(0..known.len())],
        (_, false) => fresh[rng.gen_range(0..fresh.len())],
        _ => return,
    };
    let at = match g.slot {
        GuaranteeSlot::First => 0,
        GuaranteeSlot::Last => top.len() - 1,
    };
    top[at] = pick;
}

/// `k` of `items` without repeats, each as likely as its weight (upstream
/// sorts by `random() ** (1 / weight)`).
fn sample(items: &[CardId], k: usize, weight: impl Fn(CardId) -> f64, rng: &mut impl Rng) -> Vec<CardId> {
    if k == 0 {
        return Vec::new();
    }
    let mut keyed: Vec<(f64, CardId)> = items
        .iter()
        .map(|&id| {
            let w = weight(id);
            let u: f64 = rng.r#gen();
            (if w > 0.0 { u.powf(1.0 / w) } else { 0.0 }, id)
        })
        .collect();
    keyed.sort_by(|a, b| b.0.total_cmp(&a.0));
    keyed.into_iter().take(k).map(|(_, id)| id).collect()
}

/// [`GUIDANCE_CHOICES`] guidance options, weighed by `aff`: a category
/// each (by its weight, no repeats while there are enough; the first
/// [`CATEGORY_WEIGHTED_SLOTS`] also by the Deck), a sigil each (those
/// options' by the Deck and their category's tiers, the others' by rarity
/// alone; none once they run out), and a pack each (by the Deck's cards in
/// it, no repeats while there are enough).
pub fn roll_guidance(db: &CardDb, data: &RogueData, aff: &Affinity, seed: u64) -> Vec<Guidance> {
    let mut rng = ChaCha8Rng::seed_from_u64(seed);
    let cat = aff.category_multipliers();
    let mut keys: Vec<&CategoryDef> = Vec::new();
    let mut categories: Vec<Option<String>> = Vec::new();
    for slot in 0..GUIDANCE_CHOICES {
        if data.categories.is_empty() {
            categories.push(None);
            continue;
        }
        if keys.is_empty() {
            keys = data.categories.iter().collect();
        }
        let w = |c: &&CategoryDef| c.weight * if slot < CATEGORY_WEIGHTED_SLOTS { cat.get(&c.id).copied().unwrap_or(1.0) } else { 1.0 };
        let i = weighted_index(&keys, w, &mut rng);
        categories.push(Some(keys.remove(i).id.clone()));
    }
    let mut left = aff.offerable();
    let mut picks: Vec<(Option<String>, Option<String>)> = Vec::new();
    for (slot, category) in categories.into_iter().enumerate() {
        let sigil = if left.is_empty() {
            None
        } else if !aff.is_neutral() && slot < CATEGORY_WEIGHTED_SLOTS {
            let tiers = category.as_deref().and_then(|c| data.category(c)).map(|c| c.sigils.map()).unwrap_or_default();
            aff.shop_sample(&left, 1, &mut rng, &tiers, CATEGORY_RELIC_BOOST, 0).pop()
        } else {
            aff.plain_pick(&left, &mut rng)
        };
        if let Some(s) = &sigil {
            left.retain(|x| x != s);
        }
        picks.push((category, sigil));
    }
    // The Deck-weighted options land on random paths.
    if !aff.is_neutral() {
        picks.shuffle(&mut rng);
    }
    // (Not a pack in only some shops, Stinkers: upstream's `reward_keys`.)
    let sets: Vec<&CardSet> = pack_sets(db).into_iter().filter(|s| s.shop_chance.is_none()).collect();
    let mut pool: Vec<&CardSet> = Vec::new();
    // Spirit Mode's paths promise any of its own packs, whatever the Deck.
    let spirit = db.halves().zip(aff.spirit.as_deref());
    let mut promised = spirit.map(|(h, me)| h.promised(me, picks.len(), &mut ChaCha8Rng::seed_from_u64(seed ^ SPIRIT_PACK_STREAM)).into_iter());
    picks
        .into_iter()
        .map(|(category, sigil)| {
            if let Some(packs) = &mut promised {
                return Guidance { category, pack: packs.next(), sigil };
            }
            if pool.is_empty() {
                pool = sets.clone();
            }
            let pack = (!pool.is_empty()).then(|| {
                let i = weighted_index(&pool, |s| aff.pack_weight(s), &mut rng);
                pool.remove(i).code.clone()
            });
            Guidance { category, pack, sigil }
        })
        .collect()
}

/// An index into `items`, each as likely as its weight (all of them alike
/// when none weighs anything). `items` must not be empty.
fn weighted_index<T>(items: &[T], weight: impl Fn(&T) -> f64, rng: &mut impl Rng) -> usize {
    let w: Vec<f64> = items.iter().map(|x| weight(x).max(0.0)).collect();
    let total: f64 = w.iter().sum();
    if total <= 0.0 {
        return rng.gen_range(0..items.len());
    }
    let mut roll = rng.r#gen::<f64>() * total;
    for (i, x) in w.iter().enumerate() {
        if roll < *x {
            return i;
        }
        roll -= x;
    }
    items.len() - 1
}

/// One of `items`, each as likely as its weight.
pub fn weighted<T: Copy>(items: &[T], weight: impl Fn(&T) -> f64, rng: &mut impl Rng) -> T {
    items[weighted_index(items, weight, rng)]
}

/// The sets the shop's random pack slots draw from: every booster set (one
/// with a [`CardSet::shop_chance`] only that often), and with Duelist's
/// Catalogue ([`RunEffect::CharacterPacks`]) the character packs too.
fn random_pack_pool<'a>(db: &'a CardDb, data: &RogueData, aff: &Affinity, rng: &mut impl Rng) -> Vec<&'a CardSet> {
    let mut sets: Vec<&CardSet> = pack_sets(db).into_iter().filter(|s| s.shop_chance.is_none_or(|p| rng.gen_bool(p.clamp(0.0, 1.0)))).collect();
    let catalogue = aff.stocking.iter().filter_map(|id| data.sigil(id)).any(|s| s.run.contains(&RunEffect::CharacterPacks));
    if catalogue {
        sets.extend(db.ready_sets().filter(|s| s.kind == SetKind::Character && !s.cards.is_empty()));
    }
    sets
}

/// Every booster set with cards to sell, oldest first (decks are never
/// sold as packs).
pub fn pack_sets(db: &CardDb) -> Vec<&CardSet> {
    db.pack_sets()
}

/// How much more likely each of `eligible` is to be stocked as a single:
/// the Deck's multipliers ([`Affinity::card_multipliers`]), then ×4 (at
/// most 30) for the pools of stock sigils that owned fusions took in
/// ([`RunEffect::FusedStock`], upstream's FUSED_STOCK).
pub fn stock_multipliers(db: &CardDb, data: &RogueData, aff: &Affinity, eligible: &[CardId]) -> std::collections::HashMap<CardId, f64> {
    let mut mult = aff.card_multipliers(eligible);
    let fused = fused_stock_pool(db, data, aff);
    for id in eligible.iter().filter(|id| fused.contains(id)) {
        let m = mult.entry(*id).or_insert(1.0);
        *m = (*m * super::sigil_run::FUSED_STOCK_BOOST).min(super::sigil_run::FUSED_STOCK_CAP);
    }
    mult
}

/// The cards [`RunEffect::FusedStock`] weighs up: every card of the pools
/// of the stock sigils the owned fusions took in (upstream's
/// `fused_stock_test`; Fusion Chamber's Fusion Monsters only with a Fusion
/// Material in the card pool).
fn fused_stock_pool(db: &CardDb, data: &RogueData, aff: &Affinity) -> std::collections::HashSet<CardId> {
    let mut out = std::collections::HashSet::new();
    for s in aff.stocking.iter().filter_map(|id| data.sigil(id)) {
        for e in &s.run {
            let RunEffect::FusedStock { of } = e else { continue };
            for stock in data.sigil(of).into_iter().flat_map(|p| &p.run) {
                let RunEffect::ShopStock { cards, missing_first, owned_materials, .. } = stock else { continue };
                out.extend(
                    cards
                        .iter()
                        .chain(missing_first)
                        .copied()
                        .filter(|&id| !owned_materials || owns_fusion_material(db, id, aff.pool())),
                );
            }
        }
    }
    out
}
