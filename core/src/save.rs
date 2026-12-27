//! Save slots: a player's card collection (the trunk), their deck, coins
//! and record, per game mode, stored as signed binary files (`datfile`).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::card::{CardDb, CardId, CardSet, PackOdds, Rarity};
use crate::engine::DuelRecord;
use crate::rogue::{self, Fusion, RogueData, RogueRun};
use crate::story::{StoryData, StoryProgress};
use crate::{DuelError, datfile};

#[path = "save_systems.rs"]
mod systems;

/// Save slots per mode.
pub const SLOTS: usize = 4;
pub const DECK_MIN: usize = 40;
pub const DECK_MAX: usize = 60;
/// Most copies of one card a deck may hold (Main and Extra Deck together).
pub const MAX_COPIES: usize = 3;
/// Most cards the Extra Deck (Fusion Monsters) may hold.
pub const EXTRA_MAX: usize = 15;
/// The set starter decks are built from.
pub const STARTER_SET: &str = "vol1";
pub const WIN_REWARD: u32 = 500;
pub const LOSS_REWARD: u32 = 100;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    Story,
    Rogue,
    /// Rogue Mode's run, played as a Duel Spirit (`docs/spirit/SPIRIT_MODE.md`).
    Spirit,
}

impl Mode {
    pub const ALL: [Mode; 3] = [Mode::Story, Mode::Rogue, Mode::Spirit];

    /// Whether its saves hold a run (`SaveData::rogue`).
    pub fn is_run(self) -> bool {
        matches!(self, Mode::Rogue | Mode::Spirit)
    }

    pub fn name(self) -> &'static str {
        match self {
            Mode::Story => "Story Mode",
            Mode::Rogue => "Rogue Mode",
            Mode::Spirit => "Spirit Mode",
        }
    }

    /// Its save files' prefix (`rogue-1.dat`).
    fn key(self) -> &'static str {
        match self {
            Mode::Story => "story",
            Mode::Rogue => "rogue",
            Mode::Spirit => "spirit",
        }
    }
}

/// How a new save begins.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum StartKind {
    /// A random legal 40-card deck and a few coins.
    Starter,
    /// No cards; enough coins to buy a deck's worth of packs.
    Scratch,
}

impl StartKind {
    pub fn coins(self) -> u32 {
        match self {
            StartKind::Starter => 1000,
            StartKind::Scratch => 3000,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum DeckError {
    #[error("that card is not in your trunk")]
    NotInTrunk,
    #[error("a deck can hold at most {DECK_MAX} cards")]
    DeckFull,
    #[error("a deck can hold no more cards with that name")]
    TooManyCopies,
    #[error("that card is not in your deck")]
    NotInDeck,
    #[error("the Extra Deck can hold at most {EXTRA_MAX} cards")]
    ExtraDeckFull,
    #[error("that card is Under Construction: its effect isn't scripted yet")]
    UnderConstruction,
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ShopError {
    #[error("not enough coins ({have} of {need})")]
    NotEnoughCoins { have: u32, need: u32 },
    #[error("the set {0} has no cards")]
    EmptySet(String),
    #[error("the basket is empty")]
    NothingToBuy,
    #[error("that item is sold out")]
    SoldOut,
    #[error("the shop is closed")]
    NotInShop,
    /// Blood Toll: purchases cost 10 LP a coin, and 1 LP must be left.
    #[error("not enough LP ({have}: it costs {need} and 1 must be left)")]
    NotEnoughLp { have: i32, need: i32 },
    /// Cursed Restock: one item from each shop stock.
    #[error("Cursed Restock: one item from each stock (reroll for more)")]
    StockSpent,
    /// Copycat borrows the opponent's Deck: the shop sells them sigils only.
    #[error("Copycat borrows the opponent's Deck and can only buy sigils")]
    SigilsOnly,
}

/// The cards of one opened pack, in the order they are revealed (the
/// rare-slot card last).
#[derive(Debug, Clone, PartialEq)]
pub struct OpenedPack {
    pub set: String,
    pub cards: Vec<(CardId, Rarity)>,
}

/// Roll a rarity for one pack slot with a set's `odds`: a common slot
/// (Common, sometimes a Short Print) or the rare slot.
pub(crate) fn roll_rarity(rng: &mut impl rand::Rng, odds: &PackOdds, rare_slot: bool) -> Rarity {
    if !rare_slot {
        let sp = odds.short_print_chance.clamp(0.0, 1.0);
        return if rng.gen_bool(sp) { Rarity::ShortPrint } else { Rarity::Common };
    }
    let total: u32 = odds.rare_odds.iter().map(|(_, w)| w).sum();
    if total == 0 {
        return Rarity::Rare;
    }
    let roll = rng.gen_range(0..total);
    let mut acc = 0;
    odds.rare_odds
        .iter()
        .find(|(_, w)| {
            acc += w;
            roll < acc
        })
        .map_or(Rarity::Rare, |(r, _)| *r)
}

/// A random card of rarity `want` from `set`, or of the nearest rarity the
/// set has. `None` only for an empty set.
pub(crate) fn pick_card(set: &CardSet, want: Rarity, rng: &mut impl rand::Rng) -> Option<(CardId, Rarity)> {
    let mut order: Vec<Rarity> = Rarity::ALL.to_vec();
    order.sort_by_key(|r| (*r as i32 - want as i32).abs());
    for r in order {
        let pool: Vec<CardId> = set.of_rarity(r).collect();
        if pool.is_empty() {
            continue;
        }
        if set.weights.is_empty() {
            return Some((pool[rng.gen_range(0..pool.len())], r));
        }
        // Each card as often as its weight (1 unless the set says). A
        // fractional weight (1.5) counts in thousandths.
        let scale = if set.weights.iter().all(|(_, w)| w.fract() == 0.0) { 1.0 } else { 1000.0 };
        let pool: Vec<(CardId, u32)> =
            pool.into_iter().map(|id| (id, (set.weight(id) * scale).round() as u32)).filter(|(_, w)| *w > 0).collect();
        let total: u32 = pool.iter().map(|(_, w)| w).sum();
        if total > 0 {
            let mut roll = rng.gen_range(0..total);
            for (id, w) in pool {
                if roll < w {
                    return Some((id, r));
                }
                roll -= w;
            }
        }
    }
    None
}

/// Draw one pack from `set`: `pack_size - 1` common-slot cards (Commons,
/// sometimes a Short Print) then one rare-slot card. A slot whose rarity
/// the set lacks falls back to the nearest rarity it has.
pub fn open_pack(set: &CardSet, rng: &mut impl rand::Rng) -> Result<OpenedPack, ShopError> {
    if set.cards.is_empty() {
        return Err(ShopError::EmptySet(set.code.clone()));
    }
    let mut cards = Vec::with_capacity(set.pack_size);
    for i in 0..set.pack_size.max(1) {
        let rare_slot = i + 1 == set.pack_size.max(1);
        let want = roll_rarity(rng, set.odds(), rare_slot);
        cards.extend(pick_card(set, want, rng));
    }
    Ok(OpenedPack { set: set.code.clone(), cards })
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SaveData {
    pub mode: Mode,
    /// 0-based slot index.
    pub slot: usize,
    pub start: StartKind,
    /// Seconds since the Unix epoch.
    pub created_unix: u64,
    pub coins: u32,
    /// Owned cards that are not in the deck, with their counts.
    pub trunk: BTreeMap<CardId, u32>,
    /// When each card was last received, as a running count (higher is
    /// newer); a card received again moves up. Missing: before this was kept.
    #[serde(default)]
    pub acquired: BTreeMap<CardId, u64>,
    /// The next `acquired` stamp.
    #[serde(default)]
    pub next_acquired: u64,
    /// Owned copies (trunk and deck) printed with a variant art, by card and
    /// art key (e.g. `SDK`: `assets/img/cards_cropped/<id>_SDK.jpg`). Every other copy
    /// has the card's standard art.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub arts: BTreeMap<CardId, BTreeMap<String, u32>>,
    /// The share of `arts` that is in the deck (Main or Extra).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub deck_arts: BTreeMap<CardId, BTreeMap<String, u32>>,
    pub deck: Vec<CardId>,
    /// The Extra Deck: Fusion Monsters.
    #[serde(default)]
    pub extra: Vec<CardId>,
    pub wins: u32,
    pub losses: u32,
    /// The run in progress (Rogue Mode only).
    #[serde(default)]
    pub rogue: Option<RogueRun>,
    /// Story Mode's progress: the Initial Deck picked, the record against
    /// each duelist, a won duel's roulette.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub story: Option<StoryProgress>,
    /// The duel in progress (a quick-save), resumed when the save is opened.
    #[serde(default)]
    pub battle: Option<SavedBattle>,
}

/// A duel left mid-way: rebuilt by replaying its record.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SavedBattle {
    pub record: DuelRecord,
    pub opponent_name: String,
    /// Its duel log's id: a resumed duel goes on in the same log.
    #[serde(default)]
    pub duel_id: Option<String>,
}

impl SaveData {
    /// A new save. A Rogue save starts a run from `rogue` (a Rogue save
    /// without it has no run).
    pub fn new(mode: Mode, slot: usize, start: StartKind, db: &CardDb, rogue: Option<&RogueData>, seed: u64) -> Self {
        let rogue = rogue.filter(|_| mode.is_run()).map(|data| RogueRun::new(data, seed));
        // A run always starts from nothing (its packs come free).
        let start = if rogue.is_some() { StartKind::Scratch } else { start };
        let deck = match start {
            StartKind::Starter => {
                let pool = CardDb::from_cards(
                    db.ids_in_set(STARTER_SET).into_iter().filter_map(|id| db.get(id).cloned()),
                );
                let pool = if pool.is_empty() { db } else { &pool };
                let mut deck = pool.random_deck(DECK_MIN, MAX_COPIES, seed);
                deck.sort_unstable();
                deck
            }
            StartKind::Scratch => Vec::new(),
        };
        let created_unix = crate::plat::time::SystemTime::now()
            .duration_since(crate::plat::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let mut save = Self {
            mode,
            slot,
            start,
            created_unix,
            coins: if rogue.is_some() { 0 } else { start.coins() },
            trunk: BTreeMap::new(),
            acquired: BTreeMap::new(),
            next_acquired: 0,
            arts: BTreeMap::new(),
            deck_arts: BTreeMap::new(),
            deck,
            extra: Vec::new(),
            wins: 0,
            losses: 0,
            rogue,
            story: (mode == Mode::Story).then(StoryProgress::default),
            battle: None,
        };
        for id in save.deck.clone() {
            save.stamp(id);
        }
        save
    }

    /// A new Story save starting with the Initial Deck of colour `starter`
    /// (`black`, `red` or `green`), rolled from `data`'s pools, and the
    /// starter's coins.
    pub fn new_story(slot: usize, starter: &str, db: &CardDb, data: &StoryData, seed: u64) -> Self {
        let mut save = Self::new(Mode::Story, slot, StartKind::Scratch, db, None, seed);
        save.start = StartKind::Starter;
        save.coins = StartKind::Starter.coins();
        save.deck = data.starters.roll(starter, db, seed);
        for id in save.deck.clone() {
            save.stamp(id);
        }
        save.story = Some(StoryProgress { starter: Some(starter.to_string()), ..Default::default() });
        save
    }

    /// The Story progress, made if the save is from before it was kept.
    pub fn story_mut(&mut self) -> &mut StoryProgress {
        self.story.get_or_insert_with(StoryProgress::default)
    }

    /// Record a finished Story duel against `story.opponent`: coins (as
    /// [`SaveData::record_result`]), the record against them and, for a
    /// win, the card roulette's spoils, drawn from their Deck and put in the
    /// trunk now (the roulette only shows them). Returns the coins.
    pub fn record_story_result(&mut self, won: bool, db: &CardDb, data: &StoryData, seed: u64) -> u32 {
        let coins = self.record_result(won);
        let story = self.story_mut();
        let Some(id) = story.opponent.take() else { return coins };
        *(if won { &mut story.wins } else { &mut story.losses }).entry(id.clone()).or_insert(0) += 1;
        let Some(opp) = data.opponent(&id).filter(|_| won) else { return coins };
        let source = rogue::deck_copies(db, &opp.deck);
        if source.is_empty() {
            return coins;
        }
        use rand::{Rng, SeedableRng};
        let mut rng = rand_chacha::ChaCha8Rng::seed_from_u64(seed ^ 0x5354_4f52_5953_504c);
        let cards: Vec<CardId> =
            (0..crate::story::STORY_SPOILS_CARDS).map(|_| source[rng.gen_range(0..source.len())]).collect();
        for &c in &cards {
            self.receive(c, None);
        }
        self.story_mut().spoils =
            Some(rogue::Spoils { cards, source, seed, opponent: opp.name.clone(), ..Default::default() });
        coins
    }

    /// The won duel's roulette waiting to be accepted (a Rogue run's or
    /// a Story save's).
    pub fn spoils(&self) -> Option<&rogue::Spoils> {
        self.rogue.as_ref().and_then(|r| r.spoils.as_ref()).or_else(|| self.story.as_ref()?.spoils.as_ref())
    }

    fn spoils_mut(&mut self) -> Option<&mut rogue::Spoils> {
        match &mut self.rogue {
            Some(run) => run.spoils.as_mut(),
            None => self.story.as_mut()?.spoils.as_mut(),
        }
    }

    /// Mark `id` as just received.
    fn stamp(&mut self, id: CardId) {
        self.next_acquired += 1;
        self.acquired.insert(id, self.next_acquired);
    }

    /// Put a newly received copy of `id` in the trunk, printed with art
    /// `art` (`None`: the standard art).
    fn receive(&mut self, id: CardId, art: Option<&str>) {
        *self.trunk.entry(id).or_insert(0) += 1;
        if let Some(art) = art {
            add_art(&mut self.arts, id, art);
        }
        self.stamp(id);
    }

    /// Copies of `id` in the trunk with art `art` (`None`: standard art).
    pub fn in_trunk_as(&self, id: CardId, art: Option<&str>) -> u32 {
        let variant = |m: &BTreeMap<CardId, BTreeMap<String, u32>>, a: &str| {
            m.get(&id).and_then(|v| v.get(a)).copied().unwrap_or(0)
        };
        match art {
            Some(a) => variant(&self.arts, a).saturating_sub(variant(&self.deck_arts, a)),
            None => {
                let in_trunk_variants: u32 = self.trunk_arts(id).iter().filter_map(|(a, n)| a.as_ref().map(|_| n)).sum();
                self.in_trunk(id).saturating_sub(in_trunk_variants)
            }
        }
    }

    /// Copies of `id` in the deck with art `art` (`None`: standard art).
    pub fn in_deck_as(&self, id: CardId, art: Option<&str>) -> usize {
        let deck_variant = |a: &str| self.deck_arts.get(&id).and_then(|v| v.get(a)).copied().unwrap_or(0) as usize;
        match art {
            Some(a) => deck_variant(a),
            None => {
                let variants: usize = self.deck_arts.get(&id).map_or(0, |v| v.values().map(|&n| n as usize).sum());
                self.in_deck(id).saturating_sub(variants)
            }
        }
    }

    /// The arts of `id`'s copies in the trunk, with their counts: the
    /// standard art (`None`) first, then variants by key. Only arts with a
    /// copy in the trunk are listed.
    pub fn trunk_arts(&self, id: CardId) -> Vec<(Option<String>, u32)> {
        let variants: Vec<(Option<String>, u32)> = self
            .arts
            .get(&id)
            .into_iter()
            .flatten()
            .map(|(a, &n)| {
                let in_deck = self.deck_arts.get(&id).and_then(|d| d.get(a)).copied().unwrap_or(0);
                (Some(a.clone()), n.saturating_sub(in_deck))
            })
            .filter(|(_, n)| *n > 0)
            .collect();
        let standard = self.in_trunk(id).saturating_sub(variants.iter().map(|(_, n)| n).sum());
        (standard > 0).then_some((None, standard)).into_iter().chain(variants).collect()
    }

    /// The arts of `id`'s copies in the deck (Main and Extra), as
    /// [`trunk_arts`](Self::trunk_arts) lists them.
    pub fn deck_arts_of(&self, id: CardId) -> Vec<(Option<String>, usize)> {
        let standard = self.in_deck_as(id, None);
        let variants = self.deck_arts.get(&id).into_iter().flatten().filter(|(_, n)| **n > 0);
        (standard > 0)
            .then_some((None, standard))
            .into_iter()
            .chain(variants.map(|(a, &n)| (Some(a.clone()), n as usize)))
            .collect()
    }

    /// The art the deck's copies of `id` show (the standard art if it holds
    /// any standard copy).
    pub fn deck_art(&self, id: CardId) -> Option<&str> {
        if self.in_deck_as(id, None) > 0 {
            return None;
        }
        self.deck_arts.get(&id)?.iter().find(|(_, n)| **n > 0).map(|(a, _)| a.as_str())
    }

    /// When `id` was last received (higher is newer; 0: not known).
    pub fn acquired(&self, id: CardId) -> u64 {
        self.acquired.get(&id).copied().unwrap_or(0)
    }

    /// Copies of `id` in the deck (Main and Extra).
    pub fn in_deck(&self, id: CardId) -> usize {
        self.deck.iter().chain(&self.extra).filter(|&&c| c == id).count()
    }

    /// Cards in the deck (Main and Extra) that go by `id`'s name (see
    /// [`CardDb::name_key`]): what the copy limit counts.
    pub fn named_in_deck(&self, db: &CardDb, id: CardId) -> usize {
        let key = db.name_key(id);
        self.deck.iter().chain(&self.extra).filter(|&&c| db.name_key(c) == key).count()
    }

    /// Copies of `id` in the trunk.
    pub fn in_trunk(&self, id: CardId) -> u32 {
        self.trunk.get(&id).copied().unwrap_or(0)
    }

    /// Copies of `id` owned (trunk and deck).
    pub fn owned(&self, id: CardId) -> usize {
        self.in_trunk(id) as usize + self.in_deck(id)
    }

    pub fn can_add(&self, db: &CardDb, id: CardId) -> Result<(), DeckError> {
        if self.in_trunk(id) == 0 {
            Err(DeckError::NotInTrunk)
        } else if !db.is_ready(id) {
            Err(DeckError::UnderConstruction)
        } else if db.get(id).is_some_and(|c| c.is_extra_deck()) {
            if self.extra.len() >= EXTRA_MAX {
                Err(DeckError::ExtraDeckFull)
            } else if self.copy_limit().is_some_and(|n| self.named_in_deck(db, id) >= n) {
                Err(DeckError::TooManyCopies)
            } else {
                Ok(())
            }
        } else if self.deck.len() >= DECK_MAX {
            Err(DeckError::DeckFull)
        } else if self.copy_limit().is_some_and(|n| self.named_in_deck(db, id) >= n) {
            Err(DeckError::TooManyCopies)
        } else {
            Ok(())
        }
    }

    /// Move one copy of `id` from the trunk into the deck (a Fusion
    /// Monster into the Extra Deck): a standard-art copy if the trunk has
    /// one, else a variant.
    pub fn add_to_deck(&mut self, db: &CardDb, id: CardId) -> Result<(), DeckError> {
        let art = self.trunk_arts(id).into_iter().next().and_then(|(a, _)| a);
        self.add_to_deck_as(db, id, art.as_deref())
    }

    /// Move one copy of `id` with art `art` (`None`: standard art) from the
    /// trunk into the deck. Copy limits count every art together.
    pub fn add_to_deck_as(&mut self, db: &CardDb, id: CardId, art: Option<&str>) -> Result<(), DeckError> {
        self.can_add(db, id)?;
        if self.in_trunk_as(id, art) == 0 {
            return Err(DeckError::NotInTrunk);
        }
        if let Some(art) = art {
            add_art(&mut self.deck_arts, id, art);
        }
        take_one(&mut self.trunk, id);
        if db.get(id).is_some_and(|c| c.is_extra_deck()) {
            self.extra.push(id);
        } else {
            self.deck.push(id);
        }
        Ok(())
    }

    /// Move one copy of `id` from the deck (or Extra Deck) back into the
    /// trunk: a standard-art copy if the deck has one, else a variant.
    pub fn remove_from_deck(&mut self, id: CardId) -> Result<(), DeckError> {
        let art = self.deck_arts_of(id).into_iter().next().and_then(|(a, _)| a);
        self.remove_from_deck_as(id, art.as_deref())
    }

    /// Move one copy of `id` with art `art` (`None`: standard art) from the
    /// deck back into the trunk.
    pub fn remove_from_deck_as(&mut self, id: CardId, art: Option<&str>) -> Result<(), DeckError> {
        if self.in_deck_as(id, art) == 0 {
            return Err(DeckError::NotInDeck);
        }
        if let Some(art) = art {
            take_art(&mut self.deck_arts, id, art);
        }
        if let Some(i) = self.extra.iter().rposition(|&c| c == id) {
            self.extra.remove(i);
        } else {
            let i = self.deck.iter().rposition(|&c| c == id).ok_or(DeckError::NotInDeck)?;
            self.deck.remove(i);
        }
        *self.trunk.entry(id).or_insert(0) += 1;
        Ok(())
    }

    /// The smallest legal deck in this save's mode.
    pub fn deck_min(&self) -> usize {
        match self.mode {
            Mode::Rogue | Mode::Spirit => self.rogue.as_ref().map_or(rogue::ROGUE_DECK_MIN, RogueRun::deck_min),
            Mode::Story => DECK_MIN,
        }
    }

    /// Most copies of one card the deck may hold (`None`: no limit, a run
    /// with Broken Limiter; 1 with Singleton Pact).
    pub fn copy_limit(&self) -> Option<usize> {
        match &self.rogue {
            Some(run) if self.mode.is_run() => run.copy_limit(),
            _ => Some(MAX_COPIES),
        }
    }

    /// What the run's coin sigils read outside the duel: the coins held,
    /// the Main Deck's size and its Level 3 or lower monsters (Extra Deck
    /// included, as upstream counts them).
    pub fn holdings(&self, db: &CardDb) -> rogue::Holdings {
        let low_level = self
            .deck
            .iter()
            .chain(&self.extra)
            .filter_map(|id| db.get(*id))
            .filter(|c| c.is_monster() && c.level <= 3)
            .count() as u32;
        rogue::Holdings { coins: self.coins, main_deck: self.deck.len(), low_level }
    }

    /// Why the deck can't be used in a duel, if it can't.
    pub fn deck_problem(&self, db: &CardDb) -> Option<String> {
        if self.rogue.as_ref().is_some_and(|r| r.pending_choice().is_some()) {
            return Some("A sigil is waiting for your choice.".into());
        }
        // Copycat duels with the opponent's Deck, not this one.
        if self.rogue.as_ref().is_some_and(RogueRun::copies_deck) {
            return None;
        }
        let n = self.deck.len();
        let min = self.deck_min();
        if n < min {
            return Some(format!("Your deck needs at least {min} cards ({n} now)."));
        }
        if n > DECK_MAX {
            return Some(format!("Your deck can hold at most {DECK_MAX} cards ({n} now)."));
        }
        if self.extra.len() > EXTRA_MAX {
            return Some(format!("Your Extra Deck can hold at most {EXTRA_MAX} cards ({} now).", self.extra.len()));
        }
        if let Some(c) = self.under_construction_in_deck(db) {
            return Some(format!("\"{}\" is Under Construction: take it out of your deck.", c.name));
        }
        // Copies counted by name: Harpie Lady 1/2/3 count as Harpie Lady.
        let mut counts: BTreeMap<CardId, usize> = BTreeMap::new();
        for &id in self.deck.iter().chain(&self.extra) {
            *counts.entry(db.name_key(id)).or_insert(0) += 1;
        }
        if let Some(n) = self.copy_limit()
            && let Some((&key, _)) = counts.iter().find(|&(_, &c)| c > n)
        {
            let name = db.get(key).map_or_else(|| "a card".to_string(), |c| format!("\"{}\"", c.name));
            return Some(if n == 1 {
                format!("Singleton Pact: your deck can hold only 1 card named {name}.")
            } else {
                format!("Your deck has more than {n} cards named {name}.")
            });
        }
        None
    }

    /// What's wrong with the deck, as a short button label.
    pub fn deck_problem_short(&self, db: &CardDb) -> Option<String> {
        if self.rogue.as_ref().is_some_and(|r| r.pending_choice().is_some()) {
            return Some("Sigil choice waiting".into());
        }
        if self.rogue.as_ref().is_some_and(RogueRun::copies_deck) {
            return None;
        }
        let n = self.deck.len();
        let min = self.deck_min();
        if n < min {
            return Some(format!("Not enough cards ({min} req.)"));
        }
        if n > DECK_MAX {
            return Some(format!("Too many cards ({DECK_MAX} max)"));
        }
        if self.extra.len() > EXTRA_MAX {
            return Some(format!("Extra Deck too big ({EXTRA_MAX} max)"));
        }
        if self.under_construction_in_deck(db).is_some() {
            return Some("Under Construction card".into());
        }
        self.deck_problem(db).map(|_| format!("Too many copies ({} max)", self.copy_limit().unwrap_or(MAX_COPIES)))
    }

    /// A card in the deck or Extra Deck whose effect isn't scripted yet
    /// (one owned from before it was gated).
    pub fn under_construction_in_deck<'a>(&self, db: &'a CardDb) -> Option<&'a crate::card::CardData> {
        self.deck.iter().chain(&self.extra).find(|&&id| !db.is_ready(id)).and_then(|&id| db.get(id))
    }

    pub fn deck_ok(&self, db: &CardDb) -> bool {
        self.deck_problem(db).is_none()
    }

    /// Buy `qty` packs of each listed set, all or nothing: every card goes
    /// to the trunk. Returns the packs in purchase order.
    pub fn buy_packs(&mut self, db: &CardDb, order: &[(String, u32)], seed: u64) -> Result<Vec<OpenedPack>, ShopError> {
        let mut cost = 0u32;
        let mut sets = Vec::new();
        for (code, qty) in order {
            let set = db
                .set(code)
                .filter(|s| s.on_sale() && db.set_ready(s))
                .ok_or_else(|| ShopError::EmptySet(code.clone()))?;
            cost = cost.saturating_add(set.price.saturating_mul(*qty));
            sets.extend(std::iter::repeat_n(set, *qty as usize));
        }
        if sets.is_empty() {
            return Err(ShopError::NothingToBuy);
        }
        if self.coins < cost {
            return Err(ShopError::NotEnoughCoins { have: self.coins, need: cost });
        }
        let packs = self.open_into_trunk(&sets, seed, None)?;
        self.coins -= cost;
        Ok(packs)
    }

    /// Open packs and put every card in the trunk: by a run's pack rules
    /// (`rogue`), else by rarity slots.
    fn open_into_trunk(&mut self, sets: &[&CardSet], seed: u64, rogue: Option<(&CardDb, &RogueData)>) -> Result<Vec<OpenedPack>, ShopError> {
        use rand::SeedableRng;
        let mut rng = rand_chacha::ChaCha8Rng::seed_from_u64(seed);
        let packs = sets
            .iter()
            .map(|s| match rogue {
                Some((db, data)) => data.packs.open(db, &data.shop, s, &mut rng),
                None => open_pack(s, &mut rng),
            })
            .collect::<Result<Vec<_>, _>>()?;
        for pack in &packs {
            let set = sets.iter().find(|s| s.code == pack.set);
            for &(id, _) in &pack.cards {
                self.receive(id, set.and_then(|s| s.art(id)));
            }
        }
        Ok(packs)
    }

    /// Open `n` packs for free (a run's starting packs), each from a set
    /// picked at random among every set with cards.
    pub fn open_free_packs(&mut self, db: &CardDb, data: &RogueData, n: u32, seed: u64) -> Result<Vec<OpenedPack>, ShopError> {
        use rand::{Rng, SeedableRng};
        // (Not Stinkers or another pack only some shops sell.)
        let all: Vec<&CardSet> = rogue::pack_sets(db).into_iter().filter(|s| s.shop_chance.is_none()).collect();
        if all.is_empty() {
            return Err(ShopError::NothingToBuy);
        }
        let mut rng = rand_chacha::ChaCha8Rng::seed_from_u64(seed);
        let sets: Vec<&CardSet> = (0..n).map(|_| all[rng.gen_range(0..all.len())]).collect();
        self.open_into_trunk(&sets, rng.r#gen(), Some((db, data)))
    }

    /// Open one pack of each named set for free (a duelist's starting
    /// packs; a set may be named more than once). Character packs open
    /// here, though the shop never sells them.
    pub fn open_named_packs(&mut self, db: &CardDb, data: &RogueData, codes: &[String], seed: u64) -> Result<Vec<OpenedPack>, ShopError> {
        let sets = codes
            .iter()
            .map(|c| db.set(c).filter(|s| !s.cards.is_empty()).ok_or_else(|| ShopError::EmptySet(c.clone())))
            .collect::<Result<Vec<_>, _>>()?;
        if sets.is_empty() {
            return Err(ShopError::NothingToBuy);
        }
        self.open_into_trunk(&sets, seed, Some((db, data)))
    }

    /// Start the run as duelist `id` (their loadout `loadout`): the relic
    /// is the first sigil and the staple cards go to the trunk. `Err`: not
    /// choosing now, or no such playable duelist open on a new profile.
    #[allow(clippy::result_unit_err)]
    pub fn choose_character(&mut self, data: &RogueData, id: &str, loadout: usize) -> Result<Option<Fusion>, ()> {
        self.choose_character_at(data, &rogue::Profile::default(), id, loadout, 0, 0)
    }

    /// [`SaveData::choose_character`] with `profile`'s unlocks, at
    /// Challenge level `level` (already checked against the profile;
    /// `seed` rolls level 6's curses). `Err` also for a locked duelist.
    #[allow(clippy::result_unit_err)]
    pub fn choose_character_at(
        &mut self,
        data: &RogueData,
        profile: &rogue::Profile,
        id: &str,
        loadout: usize,
        level: u8,
        seed: u64,
    ) -> Result<Option<Fusion>, ()> {
        if !data.character(id).is_some_and(|c| c.unlocked(profile) && c.loadout_open(loadout, profile)) {
            return Err(());
        }
        let run = self.rogue.as_mut().ok_or(())?;
        if run.stage != rogue::Stage::ChooseCharacter {
            return Err(());
        }
        run.set_challenge(data, level, seed);
        let fusion = run.choose_character(data, id, loadout)?;
        let relic = run.loadout_of(data).map(|(_, l)| l.relic.clone());
        let staples = run.loadout_of(data).map(|(_, l)| l.staples.clone()).unwrap_or_default();
        for id in staples {
            self.receive(id, None);
        }
        if let Some(relic) = relic.filter(|r| !r.is_empty()) {
            self.sigil_gained(data, &relic, fusion.as_ref());
        }
        Ok(fusion)
    }

    /// Take one of the run's offered starting sigils (a run without a
    /// duelist). `Err`: not on offer now.
    #[allow(clippy::result_unit_err)]
    pub fn choose_sigil(&mut self, data: &RogueData, sigil: &str) -> Result<Option<Fusion>, ()> {
        let run = self.rogue.as_mut().ok_or(())?;
        let fusion = run.choose_sigil(data, sigil)?;
        self.sigil_gained(data, sigil, fusion.as_ref());
        Ok(fusion)
    }

    /// What a sigil does when gained, outside the run (`RunEffect::GainCards`:
    /// Final Hour's card). `fusion`: the fusion sigil it completed, whose
    /// own effects count too.
    fn sigil_gained(&mut self, data: &RogueData, id: &str, fusion: Option<&Fusion>) {
        let gained = std::iter::once(id).chain(fusion.map(|f| f.result.as_str()));
        let cards: Vec<CardId> = gained
            .filter_map(|id| data.sigil(id))
            .flat_map(|s| &s.run)
            .flat_map(|e| match e {
                rogue::RunEffect::GainCards { cards, missing_only } => {
                    cards.iter().copied().filter(|&id| !missing_only || self.owned(id) == 0).collect()
                }
                _ => Vec::new(),
            })
            .collect();
        for card in cards {
            self.receive(card, None);
        }
    }

    /// [`SaveData::sigil_gained`] for a sigil acquired during the run
    /// (bought, or picked from an offer; not a starting sigil): also its
    /// pool's card ([`rogue::RunEffect::ShopStock`]'s `on_buy`: Ninja
    /// Scroll and the like). Returns that.
    pub(crate) fn sigil_acquired(&mut self, data: &RogueData, id: &str, fusion: Option<&Fusion>) -> Vec<CardId> {
        let pool_cards = self.sigil_pool_cards(data, id);
        for &card in &pool_cards {
            self.receive(card, None);
        }
        self.sigil_gained(data, id, fusion);
        pool_cards
    }

    /// Open the run's free starting packs: the duelist's loadout packs, or
    /// [`rogue::START_PACKS`] random ones for a run without a duelist.
    pub fn open_starting_packs(&mut self, db: &CardDb, data: &RogueData, seed: u64) -> Result<Vec<OpenedPack>, ShopError> {
        let loadout = self.rogue.as_ref().and_then(|r| r.loadout_of(data)).map(|(_, l)| l.clone());
        match loadout {
            Some(l) if l.copies_deck => Ok(Vec::new()),
            // Fortune's Favorite: 4 of one booster, and a relic that fits it.
            Some(l) if l.one_booster() => {
                let (code, relic) = fortune_pick(db, data, &l.booster_relics, seed).ok_or_else(|| ShopError::EmptySet(l.name.clone()))?;
                let opened = self.open_named_packs(db, data, &vec![code; rogue::START_PACKS as usize], seed)?;
                let fusion = self.rogue.as_mut().and_then(|run| run.add_sigil(data, &relic));
                self.sigil_gained(data, &relic, fusion.as_ref());
                Ok(opened)
            }
            Some(l) if l.random_packs => {
                let codes = random_start_packs(db, rogue::START_PACKS as usize, seed);
                self.open_named_packs(db, data, &codes, seed.rotate_left(17))
            }
            Some(l) => {
                // A Duel Spirit's packs with any second half get one now.
                let codes = match db.halves() {
                    Some(h) => h.settle(&l.packs, &mut rogue::seeded(seed ^ 0x7365_7474_6c65)),
                    None => l.packs,
                };
                self.open_named_packs(db, data, &codes, seed)
            }
            None => self.open_free_packs(db, data, rogue::START_PACKS, seed),
        }
    }

    /// Whether `price` can be paid: in coins, or with Blood Toll in LP
    /// (10 a coin, leaving at least 1).
    pub fn can_pay(&self, price: u32) -> bool {
        match self.rogue.as_ref().filter(|r| r.pays_in_lp()) {
            Some(run) => price == 0 || run.lp - price as i32 * rogue::LP_PER_COIN >= 1,
            None => self.coins >= price,
        }
    }

    /// The error for not being able to pay `price`.
    fn short_of(&self, price: u32) -> ShopError {
        match self.rogue.as_ref().filter(|r| r.pays_in_lp()) {
            Some(run) => ShopError::NotEnoughLp { have: run.lp, need: price as i32 * rogue::LP_PER_COIN },
            None => ShopError::NotEnoughCoins { have: self.coins, need: price },
        }
    }

    /// `Err` if Cursed Restock's one item from this stock is bought.
    /// Cards, packs and Decks are not sold to Copycat.
    fn cards_on_sale(&self) -> Result<(), ShopError> {
        if self.rogue.as_ref().is_some_and(RogueRun::copies_deck) {
            return Err(ShopError::SigilsOnly);
        }
        Ok(())
    }

    fn stock_open(&self) -> Result<(), ShopError> {
        if self.rogue.as_ref().is_some_and(RogueRun::stock_locked) {
            return Err(ShopError::StockSpent);
        }
        Ok(())
    }

    /// Pay `price`, or fail without paying.
    fn pay(&mut self, price: u32) -> Result<(), ShopError> {
        if let Some(run) = self.rogue.as_mut().filter(|r| r.pays_in_lp()) {
            let need = price as i32 * rogue::LP_PER_COIN;
            if price > 0 && run.lp - need < 1 {
                return Err(ShopError::NotEnoughLp { have: run.lp, need });
            }
            run.lp -= need;
            return Ok(());
        }
        if self.coins < price {
            return Err(ShopError::NotEnoughCoins { have: self.coins, need: price });
        }
        self.coins -= price;
        Ok(())
    }

    /// Reveal path `i`'s duelist on the Choose-your-opponent screen for
    /// [`rogue::RogueRun::reveal_cost`] coins (that card only, even if
    /// another shows the same duelist; Cyber Jar's first each round is
    /// free). `Err(SoldOut)`: no such path, or already shown.
    pub fn reveal_path(&mut self, data: &RogueData, i: usize) -> Result<(), ShopError> {
        let Some(run) = self.rogue.as_ref() else { return Err(ShopError::NotInShop) };
        if i >= run.paths(data).len() || run.sees(data, i) {
            return Err(ShopError::SoldOut);
        }
        let price = run.reveal_cost(data);
        self.pay(price)?;
        if let Some(run) = self.rogue.as_mut() {
            run.revealed.push(i);
            if price == 0 {
                run.use_free("reveal");
            }
        }
        Ok(())
    }

    /// Reroll the Shadow Duel's boss (and its shop boost) for
    /// [`rogue::RogueRun::boss_reroll_cost`] coins. Returns the price paid.
    /// Cyber Jar's free reroll doesn't raise the next one's price.
    /// `Err(SoldOut)`: not before a Shadow Duel, or no other boss to draw.
    pub fn reroll_boss(&mut self, db: &CardDb, data: &RogueData, seed: u64) -> Result<u32, ShopError> {
        let Some(run) = self.rogue.as_ref() else { return Err(ShopError::NotInShop) };
        if !run.is_shadow(data) || run.choice_pending() {
            return Err(ShopError::NotInShop);
        }
        let price = run.boss_reroll_cost(data);
        if !self.can_pay(price) {
            return Err(self.short_of(price));
        }
        let aff = self.affinity(db, data).ok_or(ShopError::NotInShop)?;
        let run = self.rogue.as_mut().expect("checked");
        run.reroll_boss(db, data, &aff, seed).map_err(|()| ShopError::SoldOut)?;
        if price == 0 {
            run.boss_rerolls -= 1;
            run.use_free("boss");
        }
        self.pay(price)?;
        Ok(price)
    }

    /// The offer weighting for the run in progress (`None`: no run): its
    /// Deck, card pool, sigils, duelist, LP and coins.
    pub fn affinity<'a>(&self, db: &'a CardDb, data: &'a RogueData) -> Option<rogue::Affinity<'a>> {
        let run = self.rogue.as_ref()?;
        Some(rogue::Affinity::new(db, data, run, &self.deck, &self.extra, self.trunk.iter().map(|(&id, &n)| (id, n)), self.coins))
    }

    /// The run's choices before the next duel, rolling its guidance (by the
    /// offer weighting) the first time; see [`rogue::RogueRun::offer_paths`].
    pub fn offer_paths(&mut self, db: &CardDb, data: &RogueData, seed: u64) -> Vec<rogue::PathChoice> {
        let Some(aff) = self.affinity(db, data) else { return Vec::new() };
        self.rogue.as_mut().map(|run| run.offer_paths(db, data, &aff, seed)).unwrap_or_default()
    }

    /// The Rogue shop's offer, while it can be visited.
    pub fn shop_offer(&self) -> Option<&rogue::ShopOffer> {
        self.rogue.as_ref().filter(|r| r.shop_open()).and_then(|r| r.shop.as_ref())
    }

    /// Buy the Rogue shop's card `i` into the trunk (as the print the shop
    /// offered, with its art).
    /// Collector's Stamp's free card and Carbon Copy's copies come too
    /// (listed in the offer's `sigil_cards`).
    pub fn buy_offer_card(&mut self, db: &CardDb, data: &RogueData, i: usize) -> Result<CardId, ShopError> {
        self.cards_on_sale()?;
        let Some(offer) = self.shop_offer() else {
            return Err(ShopError::NotInShop);
        };
        let art = offer.card_art(db, i).map(str::to_string);
        let &(id, rarity, sold) = offer.cards.get(i).ok_or(ShopError::SoldOut)?;
        if sold {
            return Err(ShopError::SoldOut);
        }
        self.stock_open()?;
        let price = self.rogue.as_ref().map_or(rogue::card_price(rarity), |r| r.card_cost(data, rarity));
        self.pay(price)?;
        let mut bonus = Vec::new();
        if let Some(run) = self.rogue.as_mut()
            && let Some(offer) = run.shop.as_mut()
        {
            offer.cards[i].2 = true;
            offer.stock_bought = true;
            run.singles_bought += 1;
            let n = run.singles_bought;
            let mut rng = offer.buy_rng(0x7369_6e67 ^ ((i as u64) << 40) ^ n as u64);
            for (_, e) in run.run_effects(data) {
                if let rogue::RunEffect::SingleBonus { every } = e
                    && n % (*every).max(1) == 0
                {
                    bonus.extend(rogue::random_card(db, &mut rng));
                }
            }
            bonus = run.clone_cards(data, std::iter::once(id).chain(bonus).collect(), &mut rng).into_iter().skip(1).collect();
            if let Some(offer) = run.shop.as_mut() {
                offer.sigil_cards.extend(bonus.iter().copied());
            }
        }
        self.receive(id, art.as_deref());
        for &b in &bonus {
            self.receive(b, None);
        }
        Ok(id)
    }

    /// Buy and open the Rogue shop's pack `i`. Carbon Copy's copies join
    /// the pack's cards (after them); Golden Receipt pays its refund.
    pub fn buy_offer_pack(&mut self, db: &CardDb, data: &RogueData, i: usize, seed: u64) -> Result<OpenedPack, ShopError> {
        self.cards_on_sale()?;
        let Some(offer) = self.shop_offer() else {
            return Err(ShopError::NotInShop);
        };
        if offer.packs.get(i).is_none_or(|&sold| sold) {
            return Err(ShopError::SoldOut);
        }
        let code = offer.pack_set(i).to_string();
        // A duelist's own booster is sold in their shops only.
        let set = db
            .set(&code)
            // (A pack taken off sale since this shop was stocked still sells here.)
            .filter(|s| !s.cards.is_empty() && (s.on_sale() || s.kind == crate::card::SetKind::Character || s.shop == Some(false)))
            .ok_or(ShopError::EmptySet(code))?;
        self.stock_open()?;
        let price = self.rogue.as_ref().map_or(data.packs.price, |r| r.pack_cost(data));
        let refund = self.rogue.as_ref().map_or(0, |r| r.cursed_refund(price));
        // Paid in LP, Cursed Refund comes off the price; in coins, it is
        // paid back.
        let lp = self.rogue.as_ref().is_some_and(RogueRun::pays_in_lp);
        let due = if lp { price - refund } else { price };
        if !self.can_pay(due) {
            return Err(self.short_of(due));
        }
        let mut pack = self.open_into_trunk(&[set], seed, Some((db, data)))?.remove(0);
        self.pay(due)?;
        if !lp {
            self.coins += refund;
        }
        let mut copies = Vec::new();
        if let Some(run) = self.rogue.as_mut() {
            let mut rng = rogue::seeded(seed ^ 0x636c_6f6e_65);
            copies = run.clone_cards(data, pack.cards.iter().map(|c| c.0).collect(), &mut rng).split_off(pack.cards.len());
            self.coins += run.pack_refund(data, price);
            if let Some(offer) = run.shop.as_mut() {
                offer.bought_pack(i);
                offer.stock_bought = true;
            }
        }
        for &id in &copies {
            let r = pack.cards.iter().find(|c| c.0 == id).map_or(Rarity::Common, |c| c.1);
            self.receive(id, set.art(id));
            pack.cards.push((id, r));
        }
        Ok(pack)
    }

    /// Buy the Rogue shop's sigil `i`. Returns its id, and the fusion it
    /// completed (if any).
    pub fn buy_offer_sigil(&mut self, data: &RogueData, i: usize) -> Result<(String, Option<Fusion>), ShopError> {
        let Some(offer) = self.shop_offer() else { return Err(ShopError::NotInShop) };
        let Some(run) = self.rogue.as_ref() else { return Err(ShopError::NotInShop) };
        let (sigil, sold) = offer.sigils.get(i).cloned().ok_or(ShopError::SoldOut)?;
        let obtainable = data.sigil(&sigil).is_some_and(|s| data.obtainable(&run.all_sigils()).contains(&s.id));
        if sold || !obtainable {
            return Err(ShopError::SoldOut);
        }
        // Jar of Greed's free sigil isn't Cursed Restock's one purchase.
        let greed = offer.greed == Some(i);
        let price = run.offer_sigil_price(data, i);
        if !greed {
            self.stock_open()?;
        }
        self.pay(price)?;
        if let Some(run) = self.rogue.as_mut() {
            let round = run.round;
            if let Some(offer) = run.shop.as_mut() {
                if greed {
                    offer.greed = None;
                    run.greed_taken = Some(round);
                } else {
                    offer.stock_bought = true;
                }
            }
        }
        let mut fusion = None;
        if let Some(run) = self.rogue.as_mut() {
            fusion = run.add_sigil(data, &sigil);
            run.feats.sigils_bought += 1;
            if let Some(offer) = &mut run.shop {
                offer.bought_sigil(i);
            }
            // Jar of Greed fused (or gained) here: its free sigil at once.
            run.greed_free_sigil(data);
        }
        let cards = self.sigil_acquired(data, &sigil, fusion.as_ref());
        if let Some(offer) = self.rogue.as_mut().and_then(|r| r.shop.as_mut()) {
            offer.sigil_cards.extend(cards.iter().copied());
        }
        Ok((sigil, fusion))
    }

    /// The cards gaining sigil `sigil` adds to the card pool
    /// ([`rogue::RunEffect::ShopStock`]'s `on_buy`): drawn from its pool,
    /// the pieces the card pool lacks first, rarer cards less often (the
    /// shop singles' weights). None for Copycat, who doesn't build from the
    /// card pool.
    fn sigil_pool_cards(&self, data: &RogueData, sigil: &str) -> Vec<CardId> {
        use rand::SeedableRng;
        let Some(def) = data.sigil(sigil) else { return Vec::new() };
        let Some(run) = self.rogue.as_ref().filter(|r| !r.copies_deck()) else { return Vec::new() };
        let name = sigil.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ u64::from(b)).wrapping_mul(0x100_0000_01b3));
        let seed = run.shop.as_ref().map_or(run.curse_seed, |o| o.seed) ^ name ^ ((run.sigils.len() as u64) << 40) ^ (self.trunk.len() as u64);
        let mut rng = rand_chacha::ChaCha8Rng::seed_from_u64(seed);
        let mut out = Vec::new();
        for effect in &def.run {
            let rogue::RunEffect::ShopStock { on_buy, .. } = effect else { continue };
            for _ in 0..*on_buy {
                let pool = effect.stock_pool(|id| self.owned(id) > 0 || out.contains(&id), |_| true);
                if pool.is_empty() {
                    break;
                }
                out.push(rogue::weighted(&pool, |id| data.shop.card_weight(*id), &mut rng));
            }
        }
        out
    }

    /// Buy the Rogue shop's Starter or Structure Deck: every card of it
    /// into the trunk, for [`rogue::DECK_PRICE`] (less the discount).
    /// Returns the cards.
    pub fn buy_offer_deck(&mut self, db: &CardDb, data: &RogueData) -> Result<Vec<CardId>, ShopError> {
        self.cards_on_sale()?;
        let Some(offer) = self.shop_offer() else { return Err(ShopError::NotInShop) };
        let Some((code, false)) = offer.deck.clone() else { return Err(ShopError::SoldOut) };
        let set = db.set(&code).filter(|s| !s.cards.is_empty()).ok_or(ShopError::EmptySet(code.clone()))?;
        let price = self.rogue.as_ref().map_or(rogue::DECK_PRICE, |r| r.deck_cost(data));
        self.pay(price)?;
        let cards: Vec<CardId> = set.cards.iter().map(|(id, _)| *id).collect();
        for &id in &cards {
            self.receive(id, set.art(id));
        }
        if let Some(offer) = self.rogue.as_mut().and_then(|r| r.shop.as_mut())
            && let Some(deck) = &mut offer.deck
        {
            deck.1 = true;
        }
        Ok(cards)
    }

    /// Reroll the Rogue shop: pay its reroll price for a new offer (cards,
    /// packs and sigils), shaped by the same guidance less what was bought
    /// (see [`rogue::ShopOffer::roll_reroll`]). Dice Jar's free reroll
    /// doesn't raise the next one's price. Returns the price paid.
    pub fn reroll_shop(&mut self, db: &CardDb, data: &RogueData, seed: u64) -> Result<u32, ShopError> {
        let Some(offer) = self.shop_offer() else { return Err(ShopError::NotInShop) };
        let (rerolls, guidance) = (offer.rerolls, offer.guidance.clone());
        let Some(price) = self.rogue.as_ref().and_then(|r| r.reroll_cost(data)) else { return Err(ShopError::NotInShop) };
        // Cursed Restock's free rerolls come first.
        let free = self.rogue.as_ref().is_some_and(|r| r.free_rerolls() > 0);
        let used = offer.free_rerolls_used + u32::from(free);
        self.pay(price)?;
        let Some(aff) = self.affinity(db, data) else { return Ok(price) };
        let Some(run) = self.rogue.as_mut() else { return Ok(price) };
        // A reroll is a restock: unbought sigils weigh less, and the guided
        // card type no longer lifts its sigils.
        run.log_shop(true);
        let last = run.shop.take();
        run.note_skipped(last.as_ref());
        let aff = aff.at_shop(run.round, &run.sigil_skips);
        let mut next = rogue::ShopOffer::roll_reroll(db, data, guidance.as_ref(), &aff, seed);
        next.free_rerolls_used = used;
        if free {
            next.rerolls = rerolls;
        } else if price == 0 {
            next.rerolls = rerolls;
            run.use_free("shop");
        } else {
            next.rerolls = rerolls + 1;
        }
        run.shop = Some(next);
        run.greed_free_sigil(data);
        Ok(price)
    }

    /// Bring the open shop up to the packs the sigils now give (Booster
    /// Box, bought in it: [`rogue::RunEffect::ShopPacks`]). Call after
    /// buying a sigil.
    pub fn top_up_shop(&mut self, db: &CardDb, data: &RogueData) {
        if self.shop_offer().is_none() {
            return;
        }
        let Some(aff) = self.affinity(db, data) else { return };
        if let Some(offer) = self.rogue.as_mut().and_then(|r| r.shop.as_mut()) {
            offer.top_up_packs(db, data, &aff);
        }
    }

    /// Count a finished Rogue duel: coins from `score`, the record, and the
    /// run's next stage. Returns the coins earned.
    /// `stats`: the duel's, counted into the run's totals.
    #[allow(clippy::too_many_arguments)]
    pub fn record_rogue_result(
        &mut self,
        won: bool,
        score: &rogue::Scorecard,
        stats: &rogue::DuelStats,
        db: &CardDb,
        data: &RogueData,
        seed: u64,
    ) -> u32 {
        let reward = score.total;
        if won {
            self.wins += 1;
        } else {
            self.losses += 1;
        }
        // The last roulette, if it was never closed: its cards are won.
        while self.accept_spoils(db) {}
        // Paid during the Duel, won or lost (Treasury).
        self.coins = self.coins.saturating_sub(stats.coins_paid);
        let coins_held = self.coins;
        // The Main Deck this duel was played with (Copycat's was borrowed).
        let played = self.duel_decks(db, data).0;
        self.coins = self.coins.saturating_add(reward);
        let mut chalice = 0;
        let boss_round = self.rogue.as_ref().is_some_and(|run| data.round(run.round).shadow);
        let mut cards = Vec::new();
        if let Some(run) = &mut self.rogue {
            let boss = boss_round;
            run.note_fought();
            run.log_duel(won, stats, data, coins_held, played.len() as u32);
            run.record_duel(won, stats, data);
            // Before the next round's opponents are rolled: the beaten deck.
            // Copycat's spoils are the Decks it borrows: no cards.
            if won && !run.copies_deck() {
                cards = run.win_cards(db, data, seed);
                run.last_cards = cards.clone();
                // The spoils, when the run goes on: in the trunk now, shown
                // (and rerollable) on the card roulette.
                run.spoils = (run.round + 1 < data.rounds()).then(|| run.roll_spoils(db, data, stats, seed)).flatten();
                cards.extend(run.spoils.iter().flat_map(|s| s.cards.iter().copied()));
            }
            // Healed before the shop is rolled: it weighs by the LP after.
            if won {
                chalice = run.heal_after_win(data, boss, coins_held, stats);
                run.earned = run.earned.saturating_add(chalice);
            }
        }
        self.coins = self.coins.saturating_add(chalice);
        // Collector's Burden: cards from the beaten opponent's Deck, before
        // the run moves on from them.
        let loot = self.rogue.as_ref().filter(|r| won && r.has(rogue::COLLECTORS_BURDEN)).map(|r| {
            let deck = rogue::opponent_deck(db, r.foe(data).1);
            use rand::SeedableRng;
            use rand::seq::SliceRandom;
            let mut rng = rand_chacha::ChaCha8Rng::seed_from_u64(seed ^ 0x6c6f_6f74);
            deck.choose_multiple(&mut rng, rogue::BURDEN_CARDS).copied().collect::<Vec<CardId>>()
        });
        for &id in loot.iter().flatten() {
            self.receive(id, None);
        }
        if let Some(run) = &mut self.rogue {
            run.loot = loot.unwrap_or_default();
        }
        for id in cards {
            self.receive(id, None);
        }
        // Lucky Loot: the beaten Deck's cards, read before the run moves on.
        let loot_picks = self.rogue.as_ref().filter(|r| won && !r.loot_excluded()).map(|r| {
            let picks = r.run_effects(data).filter(|(_, e)| matches!(e, rogue::RunEffect::LootPick { .. })).map(|(s, _)| s.id.clone()).collect::<Vec<_>>();
            let mut deck = rogue::opponent_deck(db, r.foe(data).1);
            deck.sort_unstable();
            deck.dedup();
            (picks, deck)
        });
        if let Some(aff) = self.affinity(db, data)
            && let Some(run) = &mut self.rogue
        {
            run.finish_duel(won, reward, db, data, &aff, seed);
        }
        if let Some(run) = self.rogue.as_mut().filter(|r| !r.is_over())
            && let Some((picks, deck)) = loot_picks.filter(|(_, d)| !d.is_empty())
        {
            let options: Vec<String> = deck.iter().map(|id| id.to_string()).collect();
            for sigil in picks {
                run.pending.push(rogue::PendingChoice { sigil, kind: rogue::ChoiceKind::LootCard, options: options.clone(), count: 0, rerolls: 0 });
            }
        }
        // A won Shadow Duel the run goes on from: cursed sigils to choose.
        if won && boss_round && self.mode == Mode::Spirit {
            self.rogue.as_mut().expect("checked").offer_buffs(data, seed);
        } else if won && boss_round {
            let pool = self.card_pool();
            if let Some(aff) = self.affinity(db, data) {
                self.rogue.as_mut().expect("checked").offer_cursed(data, &aff, pool, seed);
            }
        }
        self.after_rogue_duel(stats, db, data, seed);
        self.note_feats(won, boss_round, &played, stats, db);
        reward + chalice
    }

    /// The decks the player duels with now: their own, or Copycat's
    /// borrowed one (the opponent's).
    pub fn duel_decks(&self, db: &CardDb, data: &RogueData) -> (Vec<CardId>, Vec<CardId>) {
        self.rogue
            .as_ref()
            .and_then(|r| r.copied_decks(db, data))
            .unwrap_or_else(|| (self.deck.clone(), self.extra.clone()))
    }

    /// A finished duel's progress toward the feats that unlock duelists
    /// (kept in the run until [`rogue::Profile::observe`] credits it).
    fn note_feats(&mut self, won: bool, boss: bool, played: &[CardId], stats: &rogue::DuelStats, db: &CardDb) {
        let coins = self.coins;
        let Some(run) = self.rogue.as_mut() else {
            return;
        };
        let feats = &mut run.feats;
        for f in rogue::duel_feats(won, boss, played, db, stats) {
            feats.raise(f, 1);
        }
        feats.count("dice_rolled", stats.dice_rolled);
        feats.count("coins_tossed", stats.coins_tossed);
        feats.counts.insert("singles_bought".into(), run.singles_bought);
        feats.raise("max_gold", coins);
        let held: std::collections::BTreeSet<&String> = run.sigils.iter().collect();
        feats.raise("relic_variety", held.len() as u32);
        if run.stage == rogue::Stage::Won && feats.sigils_bought == 0 {
            feats.raise("relicless_shop", 1);
        }
    }

    /// The player's Duel Spirit brings the save's coins to a Duel about to
    /// start (after `rogue::apply_curses`).
    pub fn bring_coins(&self, you: crate::PlayerId, cfg: &mut crate::engine::DuelConfig) {
        if let Some(s) = &mut cfg.spirits[you] {
            s.coins = self.coins;
        }
    }

    /// Reroll spoils slot `slot` for [`rogue::Spoils::reroll_price`]: its card
    /// leaves the trunk and a new one from the same Deck takes its place.
    /// Returns the new card. `Err(SoldOut)`: no spoils on offer, no such
    /// slot, or the card is no longer in the trunk.
    pub fn reroll_spoils(&mut self, slot: usize) -> Result<CardId, ShopError> {
        let spoils = self.spoils().ok_or(ShopError::SoldOut)?;
        let old = *spoils.cards.get(slot).ok_or(ShopError::SoldOut)?;
        let new = spoils.next_draw().ok_or(ShopError::SoldOut)?;
        if self.trunk.get(&old).copied().unwrap_or(0) == 0 {
            return Err(ShopError::SoldOut);
        }
        self.pay(spoils.reroll_price())?;
        take_one(&mut self.trunk, old);
        self.receive(new, None);
        self.spoils_mut().expect("checked").rerolled(slot, new);
        Ok(new)
    }

    /// Pot Luck: slot `slot` stops one card further `left` or right. The
    /// card there takes the place of its own, in the trunk too, and no other
    /// slot can be moved. Returns the new card. `Err(SoldOut)`: no move
    /// left, no such slot, or the card is no longer in the trunk.
    pub fn nudge_spoils(&mut self, slot: usize, left: bool) -> Result<CardId, ShopError> {
        let spoils = self.spoils().ok_or(ShopError::SoldOut)?;
        let new = spoils.beside.get(slot).ok_or(ShopError::SoldOut)?[usize::from(!left)];
        let old = *spoils.cards.get(slot).ok_or(ShopError::SoldOut)?;
        if self.trunk.get(&old).copied().unwrap_or(0) == 0 {
            return Err(ShopError::SoldOut);
        }
        take_one(&mut self.trunk, old);
        self.receive(new, None);
        let spoils = self.spoils_mut().expect("checked");
        spoils.cards[slot] = new;
        spoils.beside.clear();
        Ok(new)
    }

    /// Answer Lucky Loot's waiting choice: `card`, one of the beaten Deck's,
    /// joins the card pool as many times as the sigil says. `Err`: no such
    /// choice waits, or `card` isn't on it.
    pub fn pick_loot_card(&mut self, data: &RogueData, card: CardId) -> Result<(), ShopError> {
        let run = self.rogue.as_mut().ok_or(ShopError::NotInShop)?;
        let p = run.pending.first().filter(|p| p.kind == rogue::ChoiceKind::LootCard).ok_or(ShopError::SoldOut)?;
        if !p.options.iter().any(|o| o == &card.to_string()) {
            return Err(ShopError::SoldOut);
        }
        let copies = data
            .sigil(&p.sigil)
            .and_then(|s| s.run.iter().find_map(|e| if let rogue::RunEffect::LootPick { copies } = e { Some(*copies) } else { None }))
            .unwrap_or(3);
        run.pending.remove(0);
        for _ in 0..copies {
            self.receive(card, None);
        }
        Ok(())
    }

    /// Close the spoils: their cards stay in the trunk, and can no longer be
    /// rerolled. A Spirit run remembers them as won, Scrapbook's second
    /// copies come now, and so do the cards of a second spin (Pot Luck),
    /// whose spoils are then the ones on offer: whether there is one.
    pub fn accept_spoils(&mut self, db: &CardDb) -> bool {
        if let Some(run) = self.rogue.as_mut()
            && let Some(done) = run.spoils.take()
        {
            if let Some(spirit) = run.spirit.as_mut() {
                spirit.won.extend(&done.cards);
                spirit.won.sort_unstable();
                spirit.won.dedup();
            }
            run.spoils = done.second_spin();
            let mut gained = run.spoils.as_ref().map(|s| s.cards.clone()).unwrap_or_default();
            if done.normal_copies {
                gained.extend(done.cards.iter().filter(|id| rogue::is_normal_monster(db, **id)));
            }
            for id in gained {
                self.receive(id, None);
            }
            return self.rogue.as_ref().is_some_and(|r| r.spoils.is_some());
        }
        if let Some(story) = self.story.as_mut() {
            story.spoils = None;
        }
        false
    }

    /// The run's card pool (Deck, Extra Deck and trunk), for the cursed
    /// sigils that need one.
    pub fn card_pool(&self) -> rogue::CardPool {
        let mut ids: std::collections::BTreeSet<CardId> = self.trunk.keys().copied().collect();
        ids.extend(self.deck.iter().chain(&self.extra).copied());
        let copies = self.trunk.values().sum::<u32>() as usize + self.deck.len() + self.extra.len();
        rogue::CardPool { distinct: ids.len(), copies }
    }

    /// Take cursed sigil `id` from the run's offer; once the offer closes
    /// (no Champion Trophy pick left), its shop is rolled.
    pub fn choose_cursed(&mut self, db: &CardDb, data: &RogueData, id: &str) -> Result<Option<Fusion>, ShopError> {
        let run = self.rogue.as_mut().ok_or(ShopError::NotInShop)?;
        let fusion = run.choose_cursed(data, id).map_err(|()| ShopError::SoldOut)?;
        // Singleton Pact: the deck keeps 1 copy of each card.
        if id == rogue::SINGLETON_PACT {
            self.trim_to_copy_limit(db);
        }
        self.restock_after_cursed(db, data);
        Ok(fusion)
    }

    /// Leave the cursed sigil offer without another pick (Champion
    /// Trophy's extra picks); its shop is rolled.
    pub fn skip_cursed(&mut self, db: &CardDb, data: &RogueData) -> Result<(), ShopError> {
        let run = self.rogue.as_mut().ok_or(ShopError::NotInShop)?;
        run.skip_cursed().map_err(|()| ShopError::SoldOut)?;
        self.restock_after_cursed(db, data);
        Ok(())
    }

    /// The shop held back by the cursed sigil offer, once it has closed.
    fn restock_after_cursed(&mut self, db: &CardDb, data: &RogueData) {
        if self.rogue.as_ref().is_some_and(|r| r.cursed_offer.is_some()) {
            return;
        }
        if let Some(aff) = self.affinity(db, data) {
            self.rogue.as_mut().expect("checked").restock_shop(db, data, &aff);
        }
    }

    /// Set It Up: choose the card it adds as each duel starts (one in the
    /// deck), then the shop held back for it.
    pub fn choose_set_it_up(&mut self, db: &CardDb, data: &RogueData, card: CardId) -> Result<(), ShopError> {
        if self.in_deck(card) == 0 {
            return Err(ShopError::SoldOut);
        }
        let run = self.rogue.as_mut().ok_or(ShopError::NotInShop)?;
        run.choose_set_it_up(card).map_err(|()| ShopError::SoldOut)?;
        if let Some(aff) = self.affinity(db, data) {
            self.rogue.as_mut().expect("checked").restock_shop(db, data, &aff);
        }
        Ok(())
    }

    /// Send cards past the copy limit (counted by name, see
    /// [`CardDb::name_key`]) from the deck back to the trunk.
    pub fn trim_to_copy_limit(&mut self, db: &CardDb) {
        let Some(limit) = self.copy_limit() else { return };
        let mut seen: BTreeMap<CardId, usize> = BTreeMap::new();
        let mut extra: Vec<CardId> = Vec::new();
        for &id in self.deck.iter().chain(&self.extra) {
            let n = seen.entry(db.name_key(id)).or_insert(0);
            *n += 1;
            if *n > limit {
                extra.push(id);
            }
        }
        for id in extra {
            let _ = self.remove_from_deck(id);
        }
    }

    /// Bring the run up to date with `data` ([`RogueRun::normalize`]); what
    /// a Spirit run lost to a change of the game is made good.
    pub fn update_run(&mut self, data: &RogueData, seed: u64) {
        if let Some(run) = &mut self.rogue {
            run.normalize(Some(data));
            self.coins += run.retire(data, seed);
        }
    }

    /// Take buff `id` from a Spirit run's offer, then roll the shop held
    /// back for it.
    pub fn choose_buff(&mut self, db: &CardDb, data: &RogueData, id: &str) -> Result<(), ShopError> {
        self.rogue.as_mut().ok_or(ShopError::NotInShop)?.choose_buff(id).map_err(|()| ShopError::SoldOut)?;
        if let Some(aff) = self.affinity(db, data) {
            self.rogue.as_mut().expect("checked").restock_shop(db, data, &aff);
        }
        Ok(())
    }

    /// Reroll the run's cursed sigil offer (free, once).
    pub fn reroll_cursed(&mut self, db: &CardDb, data: &RogueData, seed: u64) -> Result<(), ShopError> {
        let pool = self.card_pool();
        let aff = self.affinity(db, data).ok_or(ShopError::NotInShop)?;
        let run = self.rogue.as_mut().ok_or(ShopError::NotInShop)?;
        run.reroll_cursed(data, &aff, pool, seed).map_err(|()| ShopError::SoldOut)
    }

    /// Count a finished duel; returns the coins earned.
    pub fn record_result(&mut self, won: bool) -> u32 {
        let reward = if won {
            self.wins += 1;
            WIN_REWARD
        } else {
            self.losses += 1;
            LOSS_REWARD
        };
        self.coins = self.coins.saturating_add(reward);
        reward
    }

    pub fn summary(&self) -> SaveSummary {
        SaveSummary {
            coins: self.coins,
            deck_size: self.deck.len(),
            owned: self.trunk.values().map(|&n| n as usize).sum::<usize>() + self.deck.len(),
            wins: self.wins,
            losses: self.losses,
            rogue: self.rogue.as_ref().map(|r| RogueSummary {
                round: r.round,
                sigils: r.sigils.len(),
                stage: r.stage_label(),
                over: r.is_over(),
                sigil_ids: r.sigils.clone(),
                character: r.character.clone(),
            }),
        }
    }
}

fn add_art(arts: &mut BTreeMap<CardId, BTreeMap<String, u32>>, id: CardId, art: &str) {
    *arts.entry(id).or_default().entry(art.to_string()).or_insert(0) += 1;
}

fn take_art(arts: &mut BTreeMap<CardId, BTreeMap<String, u32>>, id: CardId, art: &str) {
    if let Some(m) = arts.get_mut(&id) {
        if let Some(n) = m.get_mut(art) {
            *n -= 1;
            if *n == 0 {
                m.remove(art);
            }
        }
        if m.is_empty() {
            arts.remove(&id);
        }
    }
}

fn take_one(trunk: &mut BTreeMap<CardId, u32>, id: CardId) {
    if let Some(n) = trunk.get_mut(&id) {
        *n -= 1;
        if *n == 0 {
            trunk.remove(&id);
        }
    }
}

/// What a save slot shows before it is opened.
#[derive(Debug, Clone, PartialEq)]
pub struct SaveSummary {
    pub coins: u32,
    pub deck_size: usize,
    pub owned: usize,
    pub wins: u32,
    pub losses: u32,
    pub rogue: Option<RogueSummary>,
}

/// A Rogue run, as its save slot shows it.
#[derive(Debug, Clone, PartialEq)]
pub struct RogueSummary {
    /// Rounds won.
    pub round: u32,
    pub sigils: usize,
    pub stage: &'static str,
    pub over: bool,
    /// The owned sigils' ids (for their icons).
    pub sigil_ids: Vec<String>,
    /// The duelist the run is played as (a
    /// [`CharacterDef`](crate::rogue::CharacterDef) id).
    pub character: Option<String>,
}

/// A slot's state on disk.
#[derive(Debug, Clone, PartialEq)]
pub enum SlotInfo {
    Empty,
    Used(SaveSummary),
    /// The file exists but could not be read.
    Broken(String),
}

/// Save files under a folder: `<dir>/<mode>-<N>.dat` (N from 1) and
/// `<dir>/profile.dat`, binary and signed (see [`crate::datfile`]).
#[derive(Debug, Clone)]
pub struct SaveStore {
    dir: PathBuf,
}

impl SaveStore {
    pub fn new(dir: impl Into<PathBuf>) -> Self {
        Self { dir: dir.into() }
    }

    pub fn path(&self, mode: Mode, slot: usize) -> PathBuf {
        self.dir.join(format!("{}-{}.dat", mode.key(), slot + 1))
    }

    /// The save in a slot; `Ok(None)` when the slot is empty.
    pub fn load(&self, mode: Mode, slot: usize) -> Result<Option<SaveData>, DuelError> {
        let mut data: Option<SaveData> = datfile::read(&self.path(mode, slot), datfile::Kind::Save)?;
        if let Some(run) = data.as_mut().and_then(|d| d.rogue.as_mut()) {
            run.normalize(None);
        }
        Ok(data)
    }

    /// Write a save (to a temporary file first, so a crash keeps the old one).
    pub fn save(&self, data: &SaveData) -> Result<(), DuelError> {
        datfile::write(&self.path(data.mode, data.slot), datfile::Kind::Save, data)
    }

    /// The profile (each duelist's Challenge levels beaten, feats...),
    /// which outlives runs and slots; a default one if there is none yet.
    pub fn load_profile(&self) -> Result<rogue::Profile, DuelError> {
        Ok(datfile::read(&self.profile_path(), datfile::Kind::Profile)?.unwrap_or_default())
    }

    /// Write the profile (to a temporary file first).
    pub fn save_profile(&self, profile: &rogue::Profile) -> Result<(), DuelError> {
        datfile::write(&self.profile_path(), datfile::Kind::Profile, profile)
    }

    pub fn profile_path(&self) -> PathBuf {
        self.dir.join("profile.dat")
    }

    pub fn delete(&self, mode: Mode, slot: usize) -> Result<(), DuelError> {
        match crate::plat::fs::remove_file(self.path(mode, slot)) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e.into()),
            _ => Ok(()),
        }
    }

    pub fn list(&self, mode: Mode) -> [SlotInfo; SLOTS] {
        std::array::from_fn(|slot| match self.load(mode, slot) {
            Ok(None) => SlotInfo::Empty,
            Ok(Some(d)) => SlotInfo::Used(d.summary()),
            Err(e) => SlotInfo::Broken(e.to_string()),
        })
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }
}

/// `n` different sets for Ryou Bakura's start (upstream's `random_packs`):
/// any booster on sale, the duelists' boosters too, but not a pack only
/// some shops sell (Stinkers).
/// Fortune's Favorite: one of `boosters` that is a ready set here, and one
/// of its relics that works (`None`: none is).
fn fortune_pick(db: &CardDb, data: &RogueData, boosters: &std::collections::BTreeMap<String, Vec<String>>, seed: u64) -> Option<(String, String)> {
    use rand::SeedableRng;
    use rand::seq::SliceRandom;
    let works = |r: &String| data.sigil(r).is_some_and(|s| s.implemented);
    let pool: Vec<(&String, Vec<&String>)> = boosters
        .iter()
        .filter(|(code, _)| db.set(code).is_some_and(|s| db.set_ready(s)))
        .map(|(code, relics)| (code, relics.iter().filter(|r| works(r)).collect::<Vec<_>>()))
        .filter(|(_, relics)| !relics.is_empty())
        .collect();
    let mut rng = rand_chacha::ChaCha8Rng::seed_from_u64(seed.rotate_left(29));
    let (code, relics) = pool.choose(&mut rng)?;
    Some(((*code).clone(), (*relics.choose(&mut rng)?).clone()))
}

fn random_start_packs(db: &CardDb, n: usize, seed: u64) -> Vec<String> {
    use rand::SeedableRng;
    use rand::seq::SliceRandom;
    let pool: Vec<&CardSet> = db
        .ready_sets()
        .filter(|s| (s.on_sale() && s.shop_chance.is_none()) || (s.kind == crate::card::SetKind::Character && !s.cards.is_empty()))
        .collect();
    let mut rng = rand_chacha::ChaCha8Rng::seed_from_u64(seed);
    pool.choose_multiple(&mut rng, n).map(|s| s.code.clone()).collect()
}
