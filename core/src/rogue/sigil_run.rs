//! What sigils do outside the duel: coins, the shop, the card pool, the
//! Deck's rules. A sigil lists these in its `run` field. The duel half of a
//! sigil is its `effects` (card effects from the sigil zone).
//!
//! Each variant is read at one hook in `RogueRun` / `ShopOffer` /
//! `SaveData` (named in its doc). A new variant goes with its hook, and with
//! a test in `core/tests/it/`.

use std::collections::BTreeMap;

use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;
use serde::{Deserialize, Serialize};

use crate::card::{CardData, CardDb, CardId};

use super::sigil::SigilDef;
use super::{RogueData, RogueRun};

/// One out-of-duel effect of a sigil.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "do", rename_all = "snake_case")]
pub enum RunEffect {
    /// Coins after each won duel (Merchant Urn). Hook: `RogueRun::sigil_coins`.
    WinCoins { coins: u32 },
    /// When gained, these cards are added to the card pool (the trunk;
    /// Final Hour); with `missing_only`, only those it holds no copy of
    /// (Final Message). Hook: `SaveData::sigil_gained`.
    GainCards {
        cards: Vec<crate::card::CardId>,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        missing_only: bool,
    },
    /// One more single in every shop and reroll, drawn from `cards`
    /// (Archfiend Contract, Toon World, Amazoness Standard and the other
    /// archetype stock sigils). Hook: `ShopOffer::roll_guided`
    /// (`sigil_stock`); `on_buy`: `SaveData::buy_offer_sigil`.
    ShopStock {
        cards: Vec<CardId>,
        /// While the card pool lacks any of these, the slot offers one of
        /// them instead of `cards` (Legendary Shackles' Exodia pieces,
        /// Destiny Hourglass's Destiny Board pieces).
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        missing_first: Vec<CardId>,
        /// A Fusion Monster in `cards` is offered only while the card pool
        /// holds one of its Fusion Materials (Fusion Chamber).
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        owned_materials: bool,
        /// Cards from the pool added to the card pool when the sigil is
        /// bought in the shop (Scorpion Emblem, Ninja Scroll...).
        #[serde(default, skip_serializing_if = "is_zero")]
        on_buy: u32,
    },
    /// `count` more singles in every shop and reroll, each a card printed
    /// as an Ultra Rare in a pack on sale (Prospector's Lens). Hook:
    /// `ShopOffer::roll_guided` (`sigil_stock`).
    ShopUltra { count: u32 },
    /// A fused sigil that took in the archetype stock sigil `of`: no extra
    /// single, but in the shop's Deck-weighted stock the cards of `of`'s
    /// pool weigh [`FUSED_STOCK_BOOST`] times more, at most
    /// [`FUSED_STOCK_CAP`] with the Deck weighting (upstream's
    /// `FUSED_STOCK`: Harpie Lady Sisters' Nest, Fusion Gate...). Hook:
    /// `ShopOffer::roll_guided`.
    FusedStock { of: String },
    /// Every shop has at least a `percent`% chance to offer a Starter or
    /// Structure Deck (Structured Approach). Hook: `ShopOffer::roll_guided`
    /// (`sigil_stock`); bought with `SaveData::buy_offer_deck`.
    ShopDeck { percent: u32 },
    /// When gained, the player makes a choice before play goes on (Relic
    /// Picker, Card Picker, Name Changer, DNA Rewrite, Weighted Coins,
    /// Weighted Dice, Golden Card Sleeve). Hook: `RogueRun::add_sigil`
    /// queues it in `RogueRun::pending`; the answer is kept in
    /// `RogueRun::chosen` (see `choice.rs`). With `consumed` the sigil is
    /// used up by the choice (never kept). `options` and `rerolls`: the
    /// sigils offered at once and the rerolls (Relic Picker); `weight`: how
    /// many plain faces a chosen coin face or die number counts as in a
    /// duel (`RogueRun::duel_rules`).
    Choose {
        pick: super::ChoiceKind,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        consumed: bool,
        #[serde(default, skip_serializing_if = "is_zero")]
        options: u32,
        #[serde(default, skip_serializing_if = "is_zero")]
        rerolls: u32,
        #[serde(default, skip_serializing_if = "is_zero")]
        weight: u32,
    },
    /// At the start of each duel, copy a random other owned sigil (not one
    /// listed in `except`, nor one with a `choose` effect) until the next
    /// duel starts (Magic Mirror). Hook: `RogueRun::begin_duel` rolls it;
    /// `RogueRun::owned` adds the copy.
    MirrorSigil {
        #[serde(default)]
        except: Vec<String>,
        /// The player chooses the copy before each duel, from the sigils
        /// held in the order gained (Copycat Mirror): see
        /// `RogueRun::copy_options`.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        choose: bool,
    },
    /// After the next duel, this sigil becomes the Orb of the most common
    /// Attribute among the Deck's monsters (`orbs`: Attribute to sigil id),
    /// or `default` (Blank Relic). Hook: `SaveData::record_rogue_result`
    /// (`RogueRun::become_orb`).
    BecomeOrb {
        orbs: BTreeMap<String, String>,
        default: String,
    },
    /// Coins after a win for each time a card with the chosen card's name
    /// (`Choose` a `deck_card`) was Summoned, Set or activated (Golden
    /// Card Sleeve). Hook: `RogueRun::sigil_coins`.
    UseCoins { coins: u32 },
    /// A random objective each duel; meeting it pays `min` to `max` coins,
    /// rolled with it (Bounty List). Hooks: `SaveData::prepare_run` rolls
    /// it, `RogueRun::sigil_coins` pays it.
    Bounty { min: u32, max: u32 },
    /// A random effect that works with the Deck, rolled again after every
    /// duel (Pure Chaos; see `pure_chaos.rs`). Hooks: `SaveData::prepare_run`
    /// and `SaveData::record_rogue_result` roll it, `RogueRun::owned` uses it.
    PureChaos,
    /// In a Shadow Duel, `count` random curses are lifted for that duel,
    /// unless Relic Seal is among them (Protection Charm). Hook:
    /// `RogueRun::duel_curses`.
    WardCurses { count: u32 },
    /// Shop prices `percent`% lower (rounded, at least 1 coin): singles,
    /// packs, decks and sigils (Merchant Sigil). Discounts add up. Hook:
    /// `RogueRun::discounted` (`sigil_price`, `card_cost`, `pack_cost`,
    /// `deck_cost`).
    Discount { percent: u32 },
    /// After each won duel, `percent`% of the coins held before its payout,
    /// rounded down (Golden Scale). Hook: `RogueRun::sigil_coins_with`.
    Interest { percent: u32 },
    /// `count` more sigils in every shop and reroll (Treasure Map). Hook:
    /// `ShopOffer::roll_guided`.
    ShopSigils { count: u32 },
    /// After buying a pack, `coins` back, at most the price paid less 1
    /// (Golden Receipt). Hook: `SaveData::buy_offer_pack`.
    PackRefund { coins: u32 },
    /// `coins` after a won duel whose Main Deck is exactly the run's
    /// minimum (Razor Ledger). Hook: `RogueRun::sigil_coins_with`.
    LeanCoins { coins: u32 },
    /// Every `every` singles bought, a random card for free (Collector's
    /// Stamp). Hook: `SaveData::buy_offer_card`.
    SingleBonus { every: u32 },
    /// Each card a pack or a single brings has a `percent`% chance of a
    /// second copy (Carbon Copy). Hook: `SaveData::buy_offer_card` /
    /// `buy_offer_pack`.
    CloneChance { percent: u32 },
    /// One more card on the card roulette after a duel won in which the
    /// player's monsters destroyed `kills` or more by battle (Trophy
    /// Shelf). Hook: `RogueRun::spoils_count`.
    KillWheel { kills: u32 },
    /// The first `count` rerolls of each card roulette are free (Free
    /// Spin). Hook: `Spoils::reroll_price`.
    FreeRespins { count: u32 },
    /// Once per card roulette, a card on it can be changed for the one at
    /// its left or right (Pot Luck). Hook: `SaveData::nudge_spoils`.
    Nudge,
    /// `count` random Super Rare or rarer cards join the beaten Deck's on
    /// the card roulette (Pot Luck). Hook: `RogueRun::roll_spoils`.
    RareSpoils { count: u32 },
    /// A `percent`% chance that the card roulette spins a second time (Pot
    /// Luck). Hook: `RogueRun::roll_spoils`, `SaveData::accept_spoils`.
    SecondSpin { percent: u32 },
    /// Each Normal Monster won from the card roulette brings a second copy
    /// (Scrapbook). Hook: `SaveData::accept_spoils`.
    NormalCopies,
    /// After each won duel, `coins` for each Level 3 or lower monster in the
    /// Deck (The Underdog Clause). Hook: `RogueRun::sigil_coins_with`.
    LowLevelCoins { coins: u32 },
    /// The first shop reroll of each shop is free (Dice Jar). Hook:
    /// `RogueRun::reroll_cost`.
    FreeReroll,
    /// Shop rerolls restock the duelist's own booster (Morphing Jar #2).
    /// Hook: `ShopOffer::roll_reroll`.
    RerollCharacterPack,
    /// One more reroll on each cursed sigil offer (Dice Jar). Hook:
    /// `RogueRun::offer_cursed`.
    CursedReroll,
    /// One more, optional, pick from each cursed sigil offer (Champion
    /// Trophy). Hook: `RogueRun::choose_cursed`.
    CursedPick,
    /// The first reveal on each Choose-your-opponent screen is free (Cyber
    /// Jar). Hook: `RogueRun::reveal_cost`.
    FreeReveal,
    /// The first boss reroll before each Shadow Duel is free (Cyber Jar).
    /// Hook: `RogueRun::boss_reroll_cost`.
    FreeBossReroll,
    /// Character packs can come up in the shop's random pack slots
    /// (Duelist's Catalogue). Hook: `ShopOffer::roll_guided`.
    CharacterPacks,
    /// `count` more packs in every shop and reroll, and at once when bought
    /// (Booster Box). Hook: `ShopOffer::roll_guided`, `SaveData::top_up_shop`.
    ShopPacks { count: u32 },
    /// If the duel is won, `coins` for each full 1,000 damage the final
    /// blow dealt past the opponent's LP (Overkill Bounty); with `max`, a
    /// random `coins` to `max` for each (XxOverkillstreak420xX). Hook:
    /// `RogueRun::sigil_coins_with`.
    OverkillCoins {
        coins: u32,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        max: Option<u32>,
    },
    /// One sigil in each shop costs 0 coins until it is bought; a reroll
    /// moves it to the new stock (Jar of Greed). Hook:
    /// `RogueRun::greed_free_sigil`, `RogueRun::offer_sigil_price`.
    FreeShopSigil,
    /// After each won duel, choose 1 card of the beaten opponent's Deck and
    /// add `copies` of it to the card pool; not for the Copycat and Dueling
    /// Engine duelists (Lucky Loot). Hook: `SaveData::record_rogue_result`
    /// queues the choice; `SaveData::pick_loot_card` answers it.
    LootPick { copies: u32 },
    /// `coins` for each Tribute (or Fusion) Summon of the duel, if won;
    /// with `even_lost`, won or lost, and after the coin multipliers
    /// (Tribute Dividend, Fusion Dividend). Hook: `RogueRun::sigil_coins_with`.
    SummonCoins {
        summon: SummonKind,
        coins: u32,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        even_lost: bool,
    },
    /// A shop reroll keeps the guided category's singles (Resupply). Hook:
    /// `ShopOffer::roll_reroll`.
    KeepBoostOnReroll,
    /// After each won duel, `count` random cards of the beaten opponent's
    /// decklist join the card pool (Travel Satchel). Hook:
    /// `SaveData::record_rogue_result`.
    OpponentCards { count: u32 },
    /// After each won duel, a free pack of `cards` cards drawn from every
    /// booster set (Absolute Random). Hook: `SaveData::record_rogue_result`.
    RandomPack { cards: u32 },
    /// The Deck minimum is `cards` lower, never under 20 (Deck Thinning).
    /// Hook: `RogueRun::deck_min` (`refresh_deck_rules`).
    DeckMinCut { cards: u32 },
    /// No limit on copies of a card in the Deck (Broken Limiter). Hook:
    /// `SaveData::copy_limit` (`RogueRun::refresh_deck_rules`).
    NoCopyLimit,
    /// Every duelist on the Choose-your-opponent screen is shown, and their
    /// decks can be looked at (Deck Spyglass). Hook: `RogueRun::sees`.
    SeeOpponents,
}

/// What [`RunEffect::SummonCoins`] counts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SummonKind {
    Tribute,
    Fusion,
}

/// What the coin sigils read outside the duel ([`RogueRun::sigil_coins_with`]):
/// see [`crate::SaveData::holdings`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Holdings {
    /// Coins held before the duel's payout.
    pub coins: u32,
    /// Cards in the Main Deck.
    pub main_deck: usize,
    /// Level 3 or lower monsters in the Deck (Main and Extra).
    pub low_level: u32,
}

/// `price` less `percent`%, rounded half to even like upstream's Python
/// `round`, at least 1 (a free item stays free).
pub fn discount(price: u32, percent: u32) -> u32 {
    if price == 0 || percent == 0 {
        return price;
    }
    let n = price as u64 * 100u64.saturating_sub(percent as u64);
    let (q, r) = (n / 100, n % 100);
    let q = if r > 50 || (r == 50 && q % 2 == 1) { q + 1 } else { q };
    (q as u32).max(1)
}

/// [`RunEffect::FusedStock`]'s multiplier, and the most a card's weight
/// reaches with it ("FUSED_STOCK_BOOST", "FUSED_STOCK_CAP").
pub const FUSED_STOCK_BOOST: f64 = 4.0;
pub const FUSED_STOCK_CAP: f64 = 30.0;

fn is_zero(n: &u32) -> bool {
    *n == 0
}

impl RunEffect {
    /// What a [`RunEffect::ShopStock`] slot draws from now: its
    /// `missing_first` cards the card pool lacks (`owns`), or else its
    /// `cards` (Fusion Monsters only if `has_material` when
    /// `owned_materials`). Empty for every other effect.
    pub fn stock_pool(&self, owns: impl Fn(CardId) -> bool, has_material: impl Fn(CardId) -> bool) -> Vec<CardId> {
        let RunEffect::ShopStock { cards, missing_first, owned_materials, .. } = self else {
            return Vec::new();
        };
        let missing: Vec<CardId> = missing_first.iter().copied().filter(|&id| !owns(id)).collect();
        if !missing.is_empty() {
            return missing;
        }
        cards.iter().copied().filter(|&id| !owned_materials || has_material(id)).collect()
    }
}

/// Whether the card pool (`owned`) holds a Fusion Material of `card`: a
/// monster named in quotes on its first text line, or for a line like "2
/// Dragon-Type monsters" a monster of that Type (upstream's
/// `fusion_offerable`). Anything but a Fusion Monster: true.
pub fn has_fusion_material<'a>(card: &CardData, owned: impl IntoIterator<Item = &'a CardData>) -> bool {
    if !card.is_extra_deck() {
        return true;
    }
    let line = card.text.lines().next().unwrap_or("");
    let mut names: Vec<&str> = Vec::new();
    let mut rest = String::new();
    for (i, part) in line.split('"').enumerate() {
        if i % 2 == 1 {
            names.push(part);
        } else {
            rest.push_str(part);
            rest.push(' ');
        }
    }
    // "<Type>(-Type) monster(s)": the word before "monster".
    let words: Vec<&str> = rest.split_whitespace().collect();
    let races: Vec<String> = words
        .windows(2)
        .filter(|w| w[1].trim_end_matches(|c: char| !c.is_alphabetic()).starts_with("monster"))
        .map(|w| w[0].trim_end_matches("-Type"))
        .filter(|w| w.chars().next().is_some_and(char::is_uppercase))
        .map(str::to_lowercase)
        .collect();
    owned.into_iter().any(|o| {
        names.contains(&o.name.as_str())
            || (o.is_monster() && o.race.as_deref().is_some_and(|r| races.iter().any(|t| r == t || r.starts_with(&format!("{t} ")))))
    })
}

/// [`has_fusion_material`] for card id `id` and the owned card ids.
pub fn owns_fusion_material(db: &CardDb, id: CardId, owned: impl IntoIterator<Item = CardId>) -> bool {
    let Some(card) = db.get(id) else { return false };
    let owned: Vec<&CardData> = owned.into_iter().filter_map(|o| db.get(o)).collect();
    has_fusion_material(card, owned)
}

impl RogueRun {
    /// Every out-of-duel effect of the owned sigils, with its sigil, then
    /// those of the active groups (Spirit Mode), up to their Ranks.
    pub fn run_effects<'a>(&'a self, data: &'a RogueData) -> impl Iterator<Item = (&'a SigilDef, &'a RunEffect)> + 'a {
        let groups = self.spirit.as_ref().map(|_| self.group_ranks(data)).unwrap_or_default();
        self.owned(data)
            .flat_map(|s| s.run.iter().map(move |e| (s, e)))
            .chain(groups.into_iter().flat_map(|g| g.group.rank_run.iter().take(g.rank as usize).flatten().map(move |e| (g.group, e))))
    }

    /// What sigil `id` costs this run in the shop: its price, after the
    /// owned sigils' discounts.
    pub fn sigil_price(&self, data: &RogueData, id: &str) -> u32 {
        self.price(data, super::PriceKind::Sigil, self.discounted(data, data.sigil(id).map_or(super::SIGIL_PRICE, |s| s.price)))
    }

    /// Whether an owned sigil has the out-of-duel effect `pred` picks.
    pub fn has_run_effect(&self, data: &RogueData, pred: impl Fn(&RunEffect) -> bool) -> bool {
        self.run_effects(data).any(|(_, e)| pred(e))
    }

    /// The sigils' shop discount, in percent ([`RunEffect::Discount`]), of
    /// [`RogueRun::shop_sigils`].
    pub fn discount_percent(&self, data: &RogueData) -> u32 {
        discount_of(data, self.shop_sigils())
    }

    /// `price` after the owned sigils' shop discount.
    pub fn discounted(&self, data: &RogueData, price: u32) -> u32 {
        discount(price, self.discount_percent(data))
    }

    /// What a shop single of rarity `r` costs this run.
    pub fn card_cost(&self, data: &RogueData, r: crate::card::Rarity) -> u32 {
        self.price(data, super::PriceKind::Card, self.discounted(data, super::card_price(r)))
    }

    /// What a shop pack costs this run.
    pub fn pack_cost(&self, data: &RogueData) -> u32 {
        self.price(data, super::PriceKind::Pack, self.discounted(data, data.packs.price))
    }

    /// What the shop's Starter or Structure Deck costs this run.
    pub fn deck_cost(&self, data: &RogueData) -> u32 {
        self.price(data, super::PriceKind::Sigil, self.discounted(data, super::DECK_PRICE))
    }

    /// Coins back after buying a pack for `paid` ([`RunEffect::PackRefund`]):
    /// at most `paid` less 1.
    pub fn pack_refund(&self, data: &RogueData, paid: u32) -> u32 {
        let n: u32 = self.run_effects(data).filter_map(|(_, e)| if let RunEffect::PackRefund { coins } = e { Some(*coins) } else { None }).sum();
        n.min(paid.saturating_sub(1))
    }

    /// Whether this round's free use `kind` (`shop`, `reveal`, `boss`) is
    /// still there: a sigil gives it and it wasn't used this round.
    pub fn free_use(&self, data: &RogueData, kind: &str, pred: impl Fn(&RunEffect) -> bool) -> bool {
        self.has_run_effect(data, pred) && self.free_uses.get(kind) != Some(&self.round)
    }

    /// Spend this round's free use `kind`.
    pub fn use_free(&mut self, kind: &str) {
        self.free_uses.insert(kind.to_string(), self.round);
    }

    /// What the shop's next reroll costs: its price, or nothing for Dice
    /// Jar's free one ([`RunEffect::FreeReroll`]). `None`: no shop.
    pub fn reroll_cost(&self, data: &RogueData) -> Option<u32> {
        let shop = self.shop.as_ref()?;
        // Cursed Restock's free rerolls, then Dice Jar's.
        Some(if self.free_rerolls() > 0 || self.free_use(data, "shop", |e| *e == RunEffect::FreeReroll) { 0 } else { shop.reroll_price() })
    }

    /// What revealing a duelist costs now: [`super::REVEAL_PRICE`], or
    /// nothing for Cyber Jar's free one ([`RunEffect::FreeReveal`]).
    pub fn reveal_cost(&self, data: &RogueData) -> u32 {
        if self.free_use(data, "reveal", |e| *e == RunEffect::FreeReveal) { 0 } else { super::REVEAL_PRICE }
    }

    /// What rerolling the Shadow Duel's boss costs now: its price, or
    /// nothing for Cyber Jar's free one ([`RunEffect::FreeBossReroll`]).
    pub fn boss_reroll_cost(&self, data: &RogueData) -> u32 {
        if self.free_use(data, "boss", |e| *e == RunEffect::FreeBossReroll) { 0 } else { self.boss_reroll_price() }
    }

    /// Whether path `i`'s duelist is shown: revealed, or every one with
    /// Deck Spyglass ([`RunEffect::SeeOpponents`]), which also shows their
    /// decks.
    pub fn sees(&self, data: &RogueData, i: usize) -> bool {
        self.is_revealed(i) || self.sees_decks(data)
    }

    /// Whether the opponents' decks can be looked at before choosing
    /// ([`RunEffect::SeeOpponents`]).
    pub fn sees_decks(&self, data: &RogueData) -> bool {
        self.has_run_effect(data, |e| *e == RunEffect::SeeOpponents)
    }

    /// Work out the Deck rules the owned sigils change (Deck Thinning's
    /// minimum, Broken Limiter's copies), kept on the run so the deck
    /// editor reads them without the Rogue data. Called whenever the
    /// sigils change.
    pub fn refresh_deck_rules(&mut self, data: &RogueData) {
        let mut cut = 0;
        let mut unlimited = false;
        for (_, e) in self.run_effects(data) {
            match e {
                RunEffect::DeckMinCut { cards } => cut += *cards,
                RunEffect::NoCopyLimit => unlimited = true,
                _ => {}
            }
        }
        self.deck_cut = cut;
        self.no_copy_limit = unlimited;
    }

    /// The sigils' coin lines after a duel, as [`RogueRun::sigil_coins`],
    /// with what they read outside it (`held`): Golden Scale, Razor Ledger,
    /// The Underdog Clause, Overkill Bounty and Tribute Dividend before the
    /// doubling; Fusion Dividend after it, won or lost.
    pub fn sigil_coins_with(&self, data: &RogueData, won: bool, stats: &super::DuelStats, held: &Holdings, score: &mut super::Scorecard) {
        let line = |label: &str, detail: String, coins: u32| super::ScoreLine {
            section: super::Section::Sigils,
            label: label.to_string(),
            detail,
            value: String::new(),
            tiers: None,
            coins: coins as i32,
        };
        let mut lines: Vec<super::ScoreLine> = Vec::new();
        let mut after: Vec<super::ScoreLine> = Vec::new();
        for (s, e) in self.run_effects(data) {
            match *e {
                RunEffect::Interest { percent } if won => {
                    let n = (held.coins as u64 * percent as u64 / 100) as u32;
                    lines.push(line(&s.name, format!("{percent}% of {} coins", held.coins), n));
                }
                RunEffect::LeanCoins { coins } if won && held.main_deck == self.deck_min() => {
                    lines.push(line(&s.name, format!("{}-card Deck", held.main_deck), coins));
                }
                RunEffect::LowLevelCoins { coins } if won => {
                    lines.push(line(&s.name, format!("{} Level 3 or lower monsters", held.low_level), coins * held.low_level));
                }
                RunEffect::OverkillCoins { coins, max } if won => {
                    let n = stats.overkill / 1000;
                    let total = match max {
                        // Each 1,000 is its own roll (upstream's randint(20, 100) per step).
                        Some(max) => {
                            let mut rng = seeded(self.between_seed(0x6f76_6572_6b69_6c6c, stats.overkill as u64));
                            (0..n).map(|_| rng.gen_range(coins.min(max)..=max.max(coins))).sum()
                        }
                        None => coins * n,
                    };
                    lines.push(line(&s.name, format!("{} overkill", stats.overkill), total));
                }
                RunEffect::SummonCoins { summon, coins, even_lost } if won || even_lost => {
                    let (n, what) = match summon {
                        SummonKind::Tribute => (stats.tribute_summons, "Tribute"),
                        SummonKind::Fusion => (stats.fusion_summons, "Fusion"),
                    };
                    let l = line(&s.name, format!("{n} {what} Summons"), coins * n);
                    if even_lost { after.push(l) } else { lines.push(l) }
                }
                _ => {}
            }
        }
        for l in lines.into_iter().filter(|l| l.coins > 0) {
            score.total += l.coins as u32;
            score.lines.push(l);
        }
        self.sigil_coins(data, won, stats, score);
        for l in after.into_iter().filter(|l| l.coins > 0) {
            score.total += l.coins as u32;
            score.lines.push(l);
        }
        // Challenge level 3: a quarter less, after everything else.
        if self.challenge >= super::COIN_LEVEL && score.total > 0 {
            let kept = score.total * super::COIN_QUARTERS / 4;
            score.lines.push(super::ScoreLine {
                section: super::Section::Sigils,
                label: "Challenge level penalty".into(),
                detail: "\u{2212}25%".into(),
                value: String::new(),
                tiers: None,
                coins: kept as i32 - score.total as i32,
            });
            score.total = kept;
        }
    }
}

impl RogueRun {
    /// `cards` just obtained from a pack or a single, then Carbon Copy's
    /// extra copies ([`RunEffect::CloneChance`]): each card has its chance.
    pub fn clone_cards(&self, data: &RogueData, cards: Vec<CardId>, rng: &mut impl Rng) -> Vec<CardId> {
        let chances: Vec<u32> = self.run_effects(data).filter_map(|(_, e)| if let RunEffect::CloneChance { percent } = e { Some(*percent) } else { None }).collect();
        let mut out = cards.clone();
        for percent in chances {
            out.extend(cards.iter().copied().filter(|_| rng.gen_range(0..100) < percent));
        }
        out
    }

    /// The cards the sigils add to the card pool after a won duel, besides
    /// the spoils (Travel Satchel's card is one of those, see
    /// [`RogueRun::spoils_count`]): Absolute Random's free pack
    /// ([`RunEffect::RandomPack`]).
    pub fn win_cards(&self, db: &CardDb, data: &RogueData, seed: u64) -> Vec<CardId> {
        let mut rng = seeded(seed ^ 0x7361_7463_6865_6c);
        let mut out = Vec::new();
        for (_, e) in self.run_effects(data) {
            if let RunEffect::RandomPack { cards } = e {
                out.extend((0..*cards).filter_map(|_| random_card(db, &mut rng)));
            }
        }
        out
    }
}

/// A random generator for `seed`.
pub fn seeded(seed: u64) -> ChaCha8Rng {
    ChaCha8Rng::seed_from_u64(seed)
}

/// A random card the shop could sell: any card of any booster set, each
/// as likely (Collector's Stamp, Absolute Random). `None`: no sets.
pub fn random_card(db: &CardDb, rng: &mut impl Rng) -> Option<CardId> {
    let mut ids: Vec<CardId> =
        db.pack_sets().iter().filter(|s| s.shop_chance.is_none()).flat_map(|s| s.cards.iter().map(|c| c.0)).collect();
    ids.sort_unstable();
    ids.dedup();
    (!ids.is_empty()).then(|| ids[rng.gen_range(0..ids.len())])
}

/// The shop discount, in percent, of sigils `owned` ([`RunEffect::Discount`];
/// at most 100).
pub fn discount_of(data: &RogueData, owned: &[String]) -> u32 {
    let n: u32 = owned
        .iter()
        .filter_map(|id| data.sigil(id))
        .flat_map(|s| &s.run)
        .filter_map(|e| if let RunEffect::Discount { percent } = e { Some(*percent) } else { None })
        .sum();
    n.min(100)
}
