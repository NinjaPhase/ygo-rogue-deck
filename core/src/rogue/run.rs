use std::collections::BTreeMap;

use rand::SeedableRng;
use rand::seq::SliceRandom;
use rand_chacha::ChaCha8Rng;
use serde::{Deserialize, Serialize};

use crate::card::{CardData, CardDb, CardId};

use super::affinity::{Affinity, SKIP_VISITS};
use super::curse::{MAX_CURSES, draw_curses, draw_curses_held, holds_ritual_spell};
use super::data::{Fusion, Guidance, OpponentDeck, OpponentDef, RogueData};
use super::opponent::{Offer, roll_offers};

/// Copycat (the card): the one card Copycat's borrowed Deck adds.
pub const COPYCAT: CardId = 26376390;

fn is_default_feats(f: &super::FeatProgress) -> bool {
    *f == super::FeatProgress::default()
}
use super::shop::{ShopOffer, roll_guidance};
use super::sigil::{SigilDef, StatBoost};
use super::stats::{DuelStats, Fate, RunStats};
use super::{BOSS_REROLL_BASE, BOSS_REROLL_PRICES, BOSS_REROLL_STEP, START_SIGIL_CHOICES, rogue_deck_min};

/// One way into the next duel: an opponent on offer (an index into
/// [`RogueRun::offers`]) and the guidance that comes with them (`None` in
/// the last round, which no shop follows).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PathChoice {
    pub opponent: usize,
    pub guidance: Option<Guidance>,
}

/// LP healed after a won Shadow Duel.
pub const BOSS_HEAL: i32 = 2000;
/// After-duel healing takes LP up to this (plus Diamond Ankh's), never
/// past it; LP already above it are kept.
pub const HEAL_CAP: i32 = crate::state::STARTING_LP;

fn is_zero(n: &u32) -> bool {
    *n == 0
}

fn is_zero_u8(n: &u8) -> bool {
    *n == 0
}

fn full_lp() -> i32 {
    crate::state::STARTING_LP
}

/// The healing after a won duel, for the reward screen.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Heal {
    /// LP at the end of the duel.
    pub before: i32,
    /// LP afterwards.
    pub after: i32,
    /// What healed, and how much each gave (before the limit).
    pub sources: Vec<(String, i32)>,
    /// Coins from healing past the limit (Silver Chalice).
    pub coins: u32,
}

/// How many opponents to choose between before a duel (a Shadow Duel has
/// one: the boss).
pub const PATH_CHOICES: usize = 5;
/// Speed Duelist: a win by this turn doubles the coins, one after
/// `SPEED_SLOW` halves them.
pub const SPEED_FAST: u32 = 8;
pub const SPEED_SLOW: u32 = 12;

/// What a shop price is for (see [`RogueRun::price`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PriceKind {
    Card,
    Pack,
    Sigil,
}

/// Cursed sigils whose rules live in the run and the shop, by id (as
/// upstream keys them).
pub const RUSTED_COMPASS: &str = "rusted_compass";
pub const CURSED_REFUND: &str = "cursed_refund";
pub const CURSED_RESTOCK: &str = "cursed_restock";
pub const BLOOD_TOLL: &str = "blood_toll";
pub const COLLECTORS_BURDEN: &str = "collectors_burden";
pub const SINGLETON_PACT: &str = "singleton_pact";
pub const SET_IT_UP: &str = "set_it_up";
/// Rusted Compass's extra shop sigils.
pub const COMPASS_SIGILS: usize = 2;
/// Cursed Refund's coins back on a pack (at most its price less 1).
pub const PACK_REFUND: u32 = 20;
/// Cursed Restock's free rerolls in each shop.
pub const RESTOCK_FREE_REROLLS: u32 = 2;
/// Blood Toll: LP paid for each coin.
pub const LP_PER_COIN: i32 = 10;
/// Collector's Burden: cards from the beaten opponent's Deck after a win.
pub const BURDEN_CARDS: usize = 2;

/// Ominous Clock's id: the run counts the turns it is owned for.
pub const OMINOUS_CLOCK: &str = "ominous_clock";
/// Ritual Scar's id: the run counts Ritual Summons made while it is owned.
pub const RITUAL_SCAR: &str = "ritual_scar";
/// Grand Ritual Altar: its boost counts on Ritual Scar's tally.
pub const GRAND_RITUAL_ALTAR: &str = "grand_ritual_altar";
/// Glass Shard multiplies a won duel's coins by this.
pub const GLASS_SHARD_COINS: u32 = 3;
/// Cursed sigils offered after a won Shadow Duel.
pub const CURSED_CHOICES: usize = 3;
/// With fewer cursed sigils than this left to offer, there is no offer.
pub const CURSED_MIN_POOL: usize = 6;
/// Rerolls of a cursed sigil offer.
pub const CURSED_REROLLS: u32 = 1;
/// Collector's Burden raises the Deck minimum by this.
pub const COLLECTORS_BURDEN_MIN: usize = 10;
/// Singleton Pact's Deck minimum.
pub const SINGLETON_DECK_MIN: usize = 20;
/// Cursed sigils that are never offered while the other is owned.
const CURSED_EXCLUSIVE: [(&str, &str); 2] = [("blind_fortune", "premature_triumph"), ("zombies_bargain", "reversed_remedy")];

/// The cursed sigils on offer after a won Shadow Duel: one must be taken
/// before the shop or the next duel.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CursedOffer {
    pub options: Vec<String>,
    pub rerolls_left: u32,
    /// Taken from this offer so far. Champion Trophy: with picks left, the
    /// offer stays open after the first (the rest are optional).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub picked: Vec<String>,
    /// Optional picks still to come (Champion Trophy).
    #[serde(default, skip_serializing_if = "is_zero")]
    pub extra_picks: u32,
}

impl CursedOffer {
    /// Whether the offer can be left without taking another (a pick has
    /// been made: Champion Trophy's are optional).
    pub fn skippable(&self) -> bool {
        !self.picked.is_empty()
    }
}

/// The shop a won duel rolls, kept while a cursed sigil offer holds it
/// back: it is rolled once the sigil is taken, so the sigil counts.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Restock {
    pub guidance: Option<Guidance>,
    pub seed: u64,
}

/// The run's card pool, for the cursed sigils that need one: different
/// cards, and copies in all (Deck and trunk).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CardPool {
    pub distinct: usize,
    pub copies: usize,
}

/// Where a run is.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Stage {
    /// Pick the duelist the run is played as (their loadout gives the
    /// first sigil, starting packs and staple cards).
    ChooseCharacter,
    /// Pick the first sigil (ids): runs without duelists, and saves from
    /// before them.
    ChooseSigil {
        offers: Vec<String>,
    },
    /// Open the free starting packs.
    StarterPacks,
    /// Between duels: build the deck, visit the shop, start the next duel.
    Ready,
    /// Old saves only (the shop is now `RogueRun::shop`); see
    /// [`RogueRun::normalize`].
    Shop(ShopOffer),
    Won,
    Lost,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RogueRun {
    /// Rounds won so far (the next duel is round `round + 1`).
    pub round: u32,
    /// Owned sigil ids.
    pub sigils: Vec<String>,
    pub stage: Stage,
    /// A duel was started and not yet recorded (quitting mid-duel loses).
    #[serde(default)]
    pub in_duel: bool,
    /// Coins earned from duels this run.
    #[serde(default)]
    pub earned: u32,
    /// What the shop sells until the next duel (rolled after each win).
    #[serde(default)]
    pub shop: Option<ShopOffer>,
    /// Guidance on offer for the next duel (kept so it isn't rerolled).
    #[serde(default)]
    pub guidance_offers: Vec<Guidance>,
    /// The guidance picked for the duel being played; shapes the next shop.
    #[serde(default)]
    pub guidance: Option<Guidance>,
    /// Bosses (Shadow Duels) won this run; raises the deck minimum.
    #[serde(default)]
    pub bosses_beaten: u32,
    /// The opponents on offer for the next duel (rolled when the round
    /// begins; see [`roll_offers`]).
    #[serde(default)]
    pub offers: Vec<Offer>,
    /// Which of `offers` the next duel is against.
    #[serde(default)]
    pub opponent_pick: usize,
    /// The paths (cards on the Choose-your-opponent screen, see
    /// [`RogueRun::paths`]) paid to see: each card is revealed on its own,
    /// even when another shows the same duelist. Cleared each round.
    #[serde(default)]
    pub revealed: Vec<usize>,
    /// Shadow Duel bosses rerolled this run (each costs more).
    #[serde(default)]
    pub boss_rerolls: u32,
    /// The opponents beaten this run (ids), not offered again while others
    /// are left.
    #[serde(default)]
    pub beaten: Vec<String>,
    /// Totals over the run's duels.
    #[serde(default)]
    pub stats: RunStats,
    /// How the run was lost (`None`: not lost, or lost before this was kept).
    #[serde(default)]
    pub fate: Option<Fate>,
    /// The duelist the run is played as (a [`CharacterDef`](super::CharacterDef)
    /// id; `None`: picked a sigil instead, or not picked yet).
    #[serde(default)]
    pub character: Option<String>,
    /// Which of their loadouts.
    #[serde(default)]
    pub loadout: usize,
    /// The next Shadow Duel's curses ([`CurseDef`](super::CurseDef) ids; one
    /// drawn more than once stacks), rolled with its boss. Empty before
    /// other duels, except at Challenge level 6 (the kept curses, then any
    /// new one: see [`RogueRun::new_curses`]).
    #[serde(default)]
    pub curses: Vec<String>,
    /// Picks the curses make in the duel (which sigils Relic Seal negates,
    /// Junk's cards), rolled with them.
    #[serde(default)]
    pub curse_seed: u64,
    /// Life Points, carried from duel to duel (each starts at these).
    #[serde(default = "full_lp")]
    pub lp: i32,
    /// The healing after the last won duel.
    #[serde(default)]
    pub last_heal: Option<Heal>,
    /// Sigils used up in the last duel (Phoenix Feather), by name.
    #[serde(default)]
    pub spent_sigils: Vec<String>,
    /// Sigils a shop offered and nobody bought, and for how many more
    /// restocks they weigh less (see [`RogueRun::note_skipped`]).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub sigil_skips: BTreeMap<String, u32>,
    /// Choices the gained sigils wait for, oldest first (see `choice.rs`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub pending: Vec<super::PendingChoice>,
    /// Each choice sigil's answer, by sigil id.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub chosen: BTreeMap<String, super::Chosen>,
    /// The sigil Magic Mirror copies until the next duel starts.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mirror_copy: Option<String>,
    /// The sigil Copycat Mirror was told to copy in the next duel (cleared
    /// after it; see `RogueRun::ask_copy`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub copy_choice: Option<String>,
    /// The round whose shop's free sigil (Jar of Greed) was bought.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub greed_taken: Option<u32>,
    /// Pure Chaos's effect for now (rolled for every run, owned or not, so
    /// an offer shows it).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chaos: Option<super::ChaosEffect>,
    /// Bounty List's objective for the next duel.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bounty: Option<super::Bounty>,
    /// The last duel's bounty, and whether it was met.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_bounty: Option<(super::Bounty, bool)>,
    /// What Blank Relic became after the last duel (a sigil id).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub blank_became: Option<String>,
    /// The fusion Blank Relic's Orb completed after the last duel, for the
    /// run screen to show once (not saved).
    #[serde(skip)]
    pub fused_after_duel: Option<super::Fusion>,
    /// Turns played in duels while owning Ominous Clock, which counts down
    /// by them.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub clock_turns: u32,
    /// Ritual Summons made in duels while owning Ritual Scar.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub ritual_scar: u32,
    /// The cards Collector's Burden took from the last beaten opponent's
    /// Deck (for the reward screen).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub loot: Vec<CardId>,
    /// The card Set It Up puts in your hand as each duel starts (chosen
    /// when it was taken).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub set_it_up: Option<CardId>,
    /// Cursed sigils to choose from (after a won Shadow Duel).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cursed_offer: Option<CursedOffer>,
    /// The shop held back while `cursed_offer` is open.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub restock: Option<Restock>,
    /// The round each free use was last spent in, by kind (`shop`,
    /// `reveal`, `boss`: Dice Jar's and Cyber Jar's; see
    /// [`RogueRun::free_use`]).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub free_uses: BTreeMap<String, u32>,
    /// How much lower the Deck minimum is (Deck Thinning; see
    /// [`RogueRun::refresh_deck_rules`]).
    #[serde(default, skip_serializing_if = "is_zero")]
    pub deck_cut: u32,
    /// No limit on copies of a card in the Deck (Broken Limiter).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub no_copy_limit: bool,
    /// The coins held on leaving the last shop (as the next duel starts):
    /// each one raises the chance of a deck for sale (`Affinity::deck_chance`;
    /// "gold_leaving_shop").
    #[serde(default, skip_serializing_if = "is_zero")]
    pub coins_left_shop: u32,
    /// Cards the sigils added to the card pool after the last won duel
    /// (Absolute Random), for the reward screen.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub last_cards: Vec<crate::card::CardId>,
    /// The last won duel's spoils, until accepted (the card roulette).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spoils: Option<super::Spoils>,
    /// Singles bought this run (Collector's Stamp counts them).
    #[serde(default, skip_serializing_if = "is_zero")]
    pub singles_bought: u32,
    /// Progress toward the feats that unlock duelists, credited to the
    /// profile after each duel (see `feats.rs`).
    #[serde(default, skip_serializing_if = "is_default_feats")]
    pub feats: super::FeatProgress,
    /// Copycat's run (its loadout's `copies_deck`): each duel is played
    /// with the opponent's Deck.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub copies_deck: bool,
    /// The run's Challenge level (see `challenge.rs`).
    #[serde(default, skip_serializing_if = "is_zero_u8")]
    pub challenge: u8,
    /// Level 6: the curses kept for the rest of the run (the one chosen
    /// with the first opponent, then one from each boss beaten).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub persistent_curses: Vec<String>,
    /// Level 6, first round: the curse each of `offers` brings (by place).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub path_curses: Vec<Vec<String>>,
}

impl RogueRun {
    pub fn new(data: &RogueData, seed: u64) -> Self {
        let mut rng = ChaCha8Rng::seed_from_u64(seed);
        let mut offers = data.obtainable(&[]);
        offers.shuffle(&mut rng);
        offers.truncate(START_SIGIL_CHOICES);
        let stage = if data.has_characters() { Stage::ChooseCharacter } else { Stage::ChooseSigil { offers } };
        let mut run = Self {
            round: 0,
            sigils: Vec::new(),
            stage,
            in_duel: false,
            earned: 0,
            shop: None,
            guidance_offers: Vec::new(),
            guidance: None,
            bosses_beaten: 0,
            offers: Vec::new(),
            opponent_pick: 0,
            revealed: Vec::new(),
            boss_rerolls: 0,
            beaten: Vec::new(),
            stats: RunStats::default(),
            fate: None,
            character: None,
            loadout: 0,
            curses: Vec::new(),
            curse_seed: 0,
            lp: full_lp(),
            last_heal: None,
            spent_sigils: Vec::new(),
            sigil_skips: BTreeMap::new(),
            pending: Vec::new(),
            chosen: BTreeMap::new(),
            mirror_copy: None,
            copy_choice: None,
            greed_taken: None,
            chaos: None,
            bounty: None,
            last_bounty: None,
            blank_became: None,
            fused_after_duel: None,
            clock_turns: 0,
            ritual_scar: 0,
            loot: Vec::new(),
            set_it_up: None,
            cursed_offer: None,
            restock: None,
            free_uses: BTreeMap::new(),
            deck_cut: 0,
            no_copy_limit: false,
            coins_left_shop: 0,
            last_cards: Vec::new(),
            spoils: None,
            singles_bought: 0,
            feats: Default::default(),
            copies_deck: false,
            challenge: 0,
            persistent_curses: Vec::new(),
            path_curses: Vec::new(),
        };
        run.roll_offers(None, data, &mut rng);
        run
    }

    /// Roll the opponents on offer for the next duel, and a Shadow Duel's
    /// curses.
    fn roll_offers(&mut self, db: Option<&CardDb>, data: &RogueData, rng: &mut impl rand::Rng) {
        self.offers = roll_offers(data, self.round, PATH_CHOICES, self.character.as_deref(), &self.beaten, &[], rng);
        self.opponent_pick = 0;
        self.revealed.clear();
        self.roll_curses(db, data, &[], rng);
    }

    /// Roll the curses of this round's Shadow Duel (none for another duel):
    /// one for the first boss, two for the second, then three; never one
    /// in `avoid` (the last roll's, on a boss reroll), nor No Specials
    /// Allowed against a deck with a Ritual Spell (`db` given).
    fn roll_curses(&mut self, db: Option<&CardDb>, data: &RogueData, avoid: &[String], rng: &mut impl rand::Rng) {
        self.curses.clear();
        self.curse_seed = 0;
        self.path_curses.clear();
        if self.challenge >= super::PERSISTENT_LEVEL {
            return self.roll_persistent_curses(data, avoid, rng);
        }
        if !data.round(self.round).shadow {
            return;
        }
        let boss = (0..=self.round).filter(|&r| data.round(r).shadow).count();
        let mut excluded = avoid.to_vec();
        // Amplified, No Specials Allowed stops only you.
        if self.challenge < super::AMPLIFIED_LEVEL && db.is_some_and(|db| holds_ritual_spell(db, self.foe(data).1)) {
            excluded.push("no_specials".into());
        }
        self.curses = draw_curses(&data.curses, boss.min(MAX_CURSES), &excluded, rng);
        self.curse_seed = rng.r#gen();
    }

    /// Challenge level 6: the curses held stay for every duel. In the first
    /// round each opponent on offer brings a curse of its own (the one
    /// fought is kept); each Shadow Duel adds one more (none in `avoid`).
    fn roll_persistent_curses(&mut self, data: &RogueData, avoid: &[String], rng: &mut impl rand::Rng) {
        let level = self.challenge;
        let held = self.persistent_curses.clone();
        if self.round == 0 && held.is_empty() {
            let mut taken: Vec<String> = Vec::new();
            for _ in 0..self.offers.len() {
                let c = draw_curses_held(&data.curses, 1, &taken, true, level, avoid, rng);
                taken.extend(c.iter().cloned());
                self.path_curses.push(c);
            }
            self.curses = self.path_curses.get(self.opponent_pick).cloned().unwrap_or_default();
        } else {
            self.curses = held.clone();
            if data.round(self.round).shadow {
                self.curses.extend(draw_curses_held(&data.curses, 1, &held, false, level, avoid, rng));
            }
        }
        self.curse_seed = rng.r#gen();
    }

    /// The curses new this duel (Challenge level 6: the chosen one, or the
    /// boss's), which a boss reroll redraws.
    pub fn new_curses(&self) -> &[String] {
        if self.challenge >= super::PERSISTENT_LEVEL {
            &self.curses[self.persistent_curses.len().min(self.curses.len())..]
        } else {
            &self.curses
        }
    }

    /// Start the run at Challenge level `level` (before the duelist is
    /// chosen): level 4 starts at 4000 LP, level 6 rolls the opening
    /// opponents' curses.
    pub fn set_challenge(&mut self, data: &RogueData, level: u8, seed: u64) {
        self.challenge = level.min(super::CHALLENGE_TOP);
        self.lp = if self.challenge >= super::LOW_LP_LEVEL { super::CHALLENGE_LP } else { full_lp() };
        let mut rng = ChaCha8Rng::seed_from_u64(seed ^ 0x6368_616c);
        self.roll_curses(None, data, &[], &mut rng);
    }

    /// Whether the next duel is a Shadow Duel (between rounds).
    pub fn is_shadow(&self, data: &RogueData) -> bool {
        self.stage == Stage::Ready && data.round(self.round).shadow
    }

    /// What rerolling the Shadow Duel's boss costs now: it rises with each
    /// reroll of the run.
    pub fn boss_reroll_price(&self) -> u32 {
        let n = self.boss_rerolls as usize;
        BOSS_REROLL_PRICES.get(n).copied().unwrap_or_else(|| {
            BOSS_REROLL_BASE + BOSS_REROLL_STEP * (n - BOSS_REROLL_PRICES.len()) as u32
        })
    }

    /// Draw another boss for the Shadow Duel (never the one on offer), with
    /// a new shop boost. Unpaid: see [`crate::save::SaveData::reroll_boss`].
    /// `Err`: not before a Shadow Duel, or no one else to draw.
    #[allow(clippy::result_unit_err)]
    pub fn reroll_boss(&mut self, db: &CardDb, data: &RogueData, aff: &Affinity, seed: u64) -> Result<(), ()> {
        if !self.is_shadow(data) {
            return Err(());
        }
        let avoid: Vec<String> = self.offers.iter().map(|o| o.opponent.clone()).collect();
        let mut rng = ChaCha8Rng::seed_from_u64(seed ^ 0x626f_7373);
        let offers = roll_offers(data, self.round, PATH_CHOICES, self.character.as_deref(), &self.beaten, &avoid, &mut rng);
        if offers.is_empty() {
            return Err(());
        }
        self.offers = offers;
        self.opponent_pick = 0;
        self.revealed.clear();
        // New curses too, none of the last ones: a reroll is how a player
        // gets away from a curse bad for their deck.
        let last = self.new_curses().to_vec();
        self.roll_curses(Some(db), data, &last, &mut rng);
        self.guidance_offers.clear();
        if self.needs_guidance(data) {
            self.offer_guidance(db, data, aff, seed);
        }
        self.boss_rerolls += 1;
        Ok(())
    }

    /// Whether path `i`'s duelist has been revealed.
    pub fn is_revealed(&self, i: usize) -> bool {
        self.revealed.contains(&i)
    }

    /// Play the run as duelist `id` with their loadout `loadout`: its relic
    /// is the first sigil, then the starting packs are opened (the staple
    /// cards are given by [`crate::save::SaveData::choose_character`]).
    /// `Err`: not choosing now, or no such playable duelist or loadout.
    #[allow(clippy::result_unit_err)]
    pub fn choose_character(&mut self, data: &RogueData, id: &str, loadout: usize) -> Result<Option<Fusion>, ()> {
        if self.stage != Stage::ChooseCharacter {
            return Err(());
        }
        let c = data.character(id).filter(|c| c.playable()).ok_or(())?;
        let l = c.loadout(loadout).ok_or(())?;
        // Fortune's Favorite: its relic comes with the packs.
        let fusion = if l.relic.is_empty() { None } else { self.add_sigil(data, &l.relic) };
        self.character = Some(c.id.clone());
        self.loadout = loadout;
        self.copies_deck = l.copies_deck;
        // Copycat opens no packs: its Decks are borrowed.
        self.stage = if l.copies_deck { Stage::Ready } else { Stage::StarterPacks };
        // Never against themselves.
        if self.offers.iter().any(|o| o.opponent == c.id) {
            let seed = c.id.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100_0000_01b3));
            self.roll_offers(None, data, &mut ChaCha8Rng::seed_from_u64(seed));
        }
        Ok(fusion)
    }

    /// The run's duelist and loadout (`None`: none picked).
    pub fn loadout_of<'a>(&self, data: &'a RogueData) -> Option<(&'a super::CharacterDef, &'a super::Loadout)> {
        let c = data.character(self.character.as_deref()?)?;
        Some((c, c.loadout(self.loadout)?))
    }

    /// Copycat's run: each duel is played with the opponent's Deck.
    pub fn copies_deck(&self) -> bool {
        self.copies_deck
    }

    /// Copycat's Main and Extra Deck for this round's duel: the opponent's,
    /// plus one Copycat (one of three replaced, as upstream's `copy_deck`).
    /// `None`: the run plays its own Deck.
    pub fn copied_decks(&self, db: &CardDb, data: &RogueData) -> Option<(Vec<CardId>, Vec<CardId>)> {
        if !self.copies_deck {
            return None;
        }
        let (_, list) = self.foe(data);
        let mut main = super::opponent_deck(db, list);
        let extra = super::opponent_extra(db, list);
        if db.get(COPYCAT).is_some() {
            if main.iter().filter(|&&c| c == COPYCAT).count() >= 3
                && let Some(i) = main.iter().position(|&c| c == COPYCAT)
            {
                main.remove(i);
            }
            main.push(COPYCAT);
        }
        Some((main, extra))
    }

    /// Count a finished duel's `stats` into the run's totals; a lost duel
    /// also says how the run ended. Call before [`RogueRun::finish_duel`].
    pub fn record_duel(&mut self, won: bool, stats: &DuelStats, data: &RogueData) {
        self.stats.add(stats);
        if self.owned(data).any(|s| s.id == OMINOUS_CLOCK) {
            self.clock_turns += stats.turn;
        }
        // Grand Ritual Altar counts on Ritual Scar's tally (upstream's
        // ritual_scar_count).
        if self.has(RITUAL_SCAR) || self.has(GRAND_RITUAL_ALTAR) {
            self.ritual_scar += stats.rituals;
        }
        // The LP the duel ended with carry to the next.
        self.lp = stats.my_lp.unwrap_or(self.lp).max(0);
        self.last_heal = None;
        self.spent_sigils.clear();
        // Copycat Mirror chooses again before the next duel.
        self.copy_choice = None;
        if stats.phoenix_used {
            let spent: Vec<(String, String)> =
                self.owned(data).filter(|s| s.consumed_on_save).map(|s| (s.id.clone(), s.name.clone())).collect();
            self.spent_sigils = spent.iter().map(|(_, name)| name.clone()).collect();
            let ids: Vec<String> = spent.into_iter().map(|(id, _)| id).collect();
            self.sigils.retain(|id| data.sigil(id).is_none_or(|s| !ids.contains(&s.id)));
            self.refresh_deck_rules(data);
        }
        self.last_cards.clear();
        // Spoils not accepted by now are kept as they are.
        self.spoils = None;
        if !won {
            self.fate = Some(Fate {
                opponent: self.opponent(data).name.clone(),
                round: self.round,
                shadow: data.round(self.round).shadow,
                final_blow: stats.final_blow,
                opponent_lp_left: stats.opponent_lp,
            });
        }
    }

    /// The run's grade, once it is over: a won run by its pace (turns per
    /// duel: S up to 7, A up to 10, else B), a lost one by how far it got
    /// (A from 7 rounds cleared, B from 5, C from 3, else D).
    pub fn grade(&self) -> Option<char> {
        match self.stage {
            Stage::Won => {
                let avg = self.stats.turns as f32 / self.stats.duels.max(1) as f32;
                Some(if avg <= 7.0 {
                    'S'
                } else if avg <= 10.0 {
                    'A'
                } else {
                    'B'
                })
            }
            Stage::Lost => Some(match self.round {
                7.. => 'A',
                5..=6 => 'B',
                3..=4 => 'C',
                _ => 'D',
            }),
            _ => None,
        }
    }

    /// Whether the run holds sigil `id` (a cursed one: they have no old
    /// ids).
    pub fn has(&self, id: &str) -> bool {
        self.sigils.iter().any(|s| s == id)
    }

    /// The smallest legal deck now: it grows with each boss beaten, less
    /// Deck Thinning's cut (never under the first minimum), 10 more with
    /// Collector's Burden; always 20 with Singleton Pact.
    pub fn deck_min(&self) -> usize {
        if self.has(SINGLETON_PACT) {
            return super::ROGUE_DECK_MIN;
        }
        rogue_deck_min(self.bosses_beaten).saturating_sub(self.deck_cut as usize).max(super::ROGUE_DECK_MIN)
            + if self.has(COLLECTORS_BURDEN) { COLLECTORS_BURDEN_MIN } else { 0 }
    }

    /// Copies of a card the deck may hold: 1 with Singleton Pact, no limit
    /// (`None`) with Broken Limiter.
    pub fn copy_limit(&self) -> Option<usize> {
        if self.has(SINGLETON_PACT) {
            Some(1)
        } else if self.no_copy_limit {
            None
        } else {
            Some(crate::save::MAX_COPIES)
        }
    }

    /// Whether purchases are paid in LP (Blood Toll).
    pub fn pays_in_lp(&self) -> bool {
        self.has(BLOOD_TOLL)
    }

    /// Coins back on a pack costing `price` (Cursed Refund).
    pub fn cursed_refund(&self, price: u32) -> u32 {
        if self.has(CURSED_REFUND) { PACK_REFUND.min(price.saturating_sub(1)) } else { 0 }
    }

    /// Free rerolls left in the shop (Cursed Restock).
    pub fn free_rerolls(&self) -> u32 {
        let used = self.shop.as_ref().map_or(0, |s| s.free_rerolls_used);
        if self.has(CURSED_RESTOCK) { RESTOCK_FREE_REROLLS.saturating_sub(used) } else { 0 }
    }

    /// Whether this shop stock is spent: with Cursed Restock, one item per
    /// stock.
    pub fn stock_locked(&self) -> bool {
        self.has(CURSED_RESTOCK) && self.shop.as_ref().is_some_and(|s| s.stock_bought)
    }

    /// Whether the next duel is guided: between rounds, and not the last
    /// round (no shop follows it).
    pub fn needs_guidance(&self, data: &RogueData) -> bool {
        self.stage == Stage::Ready && self.round + 1 < data.rounds()
    }

    /// The guidance options for the next duel, rolled the first time.
    pub fn offer_guidance(&mut self, db: &CardDb, data: &RogueData, aff: &Affinity, seed: u64) -> &[Guidance] {
        if self.guidance_offers.is_empty() {
            self.guidance_offers = roll_guidance(db, data, aff, seed);
        }
        &self.guidance_offers
    }

    /// Pick guidance option `i` for the next duel (`Err`: none such).
    #[allow(clippy::result_unit_err)]
    pub fn choose_guidance(&mut self, i: usize) -> Result<(), ()> {
        if self.stage != Stage::Ready {
            return Err(());
        }
        let g = self.guidance_offers.get(i).cloned().ok_or(())?;
        self.guidance = Some(g);
        self.guidance_offers.clear();
        Ok(())
    }

    /// The choices before the next duel, as they stand (nothing rolled).
    /// Choice `i` is against offer `i` (going round the offers, so a round
    /// with one opponent offers that duelist with different rewards) with
    /// guidance offer `i`. Without guidance (the last round) there is one
    /// choice per opponent.
    pub fn paths(&self, data: &RogueData) -> Vec<PathChoice> {
        if self.stage != Stage::Ready {
            return Vec::new();
        }
        let n = self.offers.len().max(1);
        if self.needs_guidance(data) {
            // A Shadow Duel's boss brings one boost.
            let take = if data.round(self.round).shadow { 1 } else { PATH_CHOICES };
            self.guidance_offers
                .iter()
                .take(take)
                .enumerate()
                .map(|(i, g)| PathChoice {
                    opponent: i % n,
                    guidance: Some(g.clone()),
                })
                .collect()
        } else {
            (0..n)
                .map(|i| PathChoice {
                    opponent: i,
                    guidance: None,
                })
                .collect()
        }
    }

    /// The choices before the next duel, rolling the guidance the first
    /// time (it is kept, so they stay put). Fewer than two: nothing to
    /// choose, the duel can start.
    pub fn offer_paths(&mut self, db: &CardDb, data: &RogueData, aff: &Affinity, seed: u64) -> Vec<PathChoice> {
        if self.stage == Stage::Ready && self.needs_guidance(data) {
            self.offer_guidance(db, data, aff, seed);
        }
        self.paths(data)
    }

    /// Take path `i`: its opponent is the next duel's, its guidance shapes
    /// the next shop (`Err`: no such choice).
    #[allow(clippy::result_unit_err)]
    pub fn choose_path(&mut self, data: &RogueData, i: usize) -> Result<(), ()> {
        let path = self.paths(data).get(i).cloned().ok_or(())?;
        if path.guidance.is_some() {
            self.choose_guidance(i)?;
        }
        self.opponent_pick = path.opponent;
        // Challenge level 6: the opponent's curse comes with them.
        if let Some(c) = self.path_curses.get(path.opponent) {
            self.curses = c.clone();
        }
        Ok(())
    }

    /// Bring a run from an older save up to date: a run saved in the shop
    /// is now Ready, with the offer kept; a run from before opponents were
    /// offered by id (or whose offers name opponents no longer in `data`)
    /// gets new offers.
    pub fn normalize(&mut self, data: Option<&RogueData>) {
        if let Stage::Shop(offer) = &self.stage {
            self.shop = Some(offer.clone());
            self.stage = Stage::Ready;
        }
        if let Some(data) = data {
            self.refresh_deck_rules(data);
            let stale = self.offers.is_empty()
                || self.offers.iter().any(|o| data.opponent_by_id(&o.opponent).is_none_or(|d| o.deck >= d.decks.len()));
            if stale && !self.is_over() {
                let mut rng = ChaCha8Rng::seed_from_u64(0x6f66_6665_7273 ^ self.round as u64 ^ self.stats.duels as u64);
                self.roll_offers(None, data, &mut rng);
            }
            // A Shadow Duel saved before curses gets them.
            if self.stage == Stage::Ready && self.curses.is_empty() && data.round(self.round).shadow {
                let mut rng = ChaCha8Rng::seed_from_u64(0x6375_7273_6573 ^ self.round as u64 ^ self.stats.duels as u64);
                self.roll_curses(None, data, &[], &mut rng);
            }
        }
    }

    /// The shop can be visited: between rounds, from the second round on.
    pub fn shop_open(&self) -> bool {
        self.round > 0 && self.stage == Stage::Ready && self.shop.is_some()
    }

    pub fn is_over(&self) -> bool {
        matches!(self.stage, Stage::Won | Stage::Lost)
    }

    /// The sigils in force: those held (Pure Chaos as its rolled effect),
    /// then Magic Mirror's copy (see `systems.rs`).
    pub fn owned<'a>(&'a self, data: &'a RogueData) -> impl Iterator<Item = &'a SigilDef> + 'a {
        self.held(data).map(move |s| self.as_rolled(s)).chain(self.mirrored(data))
    }

    /// The owned sigils as data defines them (unknown ids left out; old
    /// ids resolved): no copy, Pure Chaos with its own text.
    pub fn held<'a>(&'a self, data: &'a RogueData) -> impl Iterator<Item = &'a SigilDef> + 'a {
        self.sigils.iter().filter_map(|id| data.sigil(id))
    }

    /// Gain sigil `id`. If that completes a fusion, its materials are given
    /// up for the fusion sigil, which is returned.
    pub fn add_sigil(&mut self, data: &RogueData, id: &str) -> Option<Fusion> {
        let id = data
            .sigil(id)
            .map_or_else(|| id.to_string(), |s| s.id.clone());
        // Relic Picker, Card Picker: used up by their choice, never kept.
        if let Some(s) = data.sigil(&id).filter(|s| super::consumed_by_choice(s)) {
            self.queue_choices(s);
            return None;
        }
        let new = !self.sigils.contains(&id);
        if new {
            // Diamond Ankh: LP when gained.
            if let Some(s) = data.sigil(&id)
                && !self.owned(data).any(|o| o.no_lp_gain)
            {
                self.lp += s.gain_lp;
            }
            self.sigils.push(id.clone());
        }
        self.refresh_deck_rules(data);
        let fusion = self.fuse(data);
        // A choice sigil that fused straight away has nothing left to choose.
        if let Some(s) = data.sigil(&id).filter(|_| new && self.sigils.contains(&id)) {
            self.queue_choices(s);
        }
        fusion
    }

    /// Fuse the owned sigils that complete a fusion: their pieces are given
    /// up for it. Every fusion completed is made, in upstream's order (those
    /// with required pieces first, then as the data lists them), so one
    /// gain can make a fusion of fusions too (Genetic Override); the first
    /// is returned, the rest chained to it. A piece gained after its partial
    /// fusion (Attribute Mutation) is owned joins it quietly.
    pub(super) fn fuse(&mut self, data: &RogueData) -> Option<Fusion> {
        let mut order: Vec<&SigilDef> = data.sigils.iter().filter(|f| f.is_fusion()).collect();
        order.sort_by_key(|f| f.fusion_required.is_empty());
        let mut made: Vec<Fusion> = Vec::new();
        for f in order {
            // Old ids count as their sigil.
            let owned: Vec<String> = self.held(data).map(|s| s.id.clone()).collect();
            let refs: Vec<&str> = owned.iter().map(String::as_str).collect();
            let held = |p: &String| refs.contains(&p.as_str());
            let mut pieces: Vec<String> = f.fusion.iter().filter(|p| held(p)).cloned().collect();
            if !f.fusion_required.is_empty() {
                if data.have(&refs, &f.id) || !f.fusion_required.iter().all(held) {
                    continue;
                }
                let others = pieces.iter().filter(|p| !f.fusion_required.contains(p)).cloned();
                pieces = f.fusion_required.iter().cloned().chain(others.take(f.pieces_needed() - f.fusion_required.len())).collect();
            }
            if data.have(&refs, &f.id) {
                if f.fusion_needed.is_some() && !pieces.is_empty() {
                    self.sigils.retain(|s| data.sigil(s).is_none_or(|d| !pieces.contains(&d.id)));
                }
                continue;
            }
            if pieces.len() < f.pieces_needed() {
                continue;
            }
            self.sigils.retain(|s| data.sigil(s).is_none_or(|d| !pieces.contains(&d.id)));
            self.sigils.push(f.id.clone());
            // A mirror copying a piece copies nothing now.
            if self.mirror_copy.as_ref().is_some_and(|c| data.sigil(c).is_some_and(|d| pieces.contains(&d.id))) {
                self.mirror_copy = None;
            }
            self.queue_choices(f);
            made.push(Fusion {
                materials: pieces,
                result: f.id.clone(),
                then: None,
            });
        }
        if made.is_empty() {
            return None;
        }
        self.refresh_deck_rules(data);
        made.into_iter().rev().reduce(|next, f| Fusion { then: Some(Box::new(next)), ..f })
    }

    /// Take one of the offered starting sigils (`Err`: not on offer now).
    #[allow(clippy::result_unit_err)]
    pub fn choose_sigil(&mut self, data: &RogueData, sigil: &str) -> Result<Option<Fusion>, ()> {
        match &self.stage {
            Stage::ChooseSigil { offers } if offers.iter().any(|o| o == sigil) => {
                let fusion = self.add_sigil(data, sigil);
                self.stage = Stage::StarterPacks;
                Ok(fusion)
            }
            _ => Err(()),
        }
    }

    /// The starting packs were opened.
    pub fn starter_packs_opened(&mut self) {
        if self.stage == Stage::StarterPacks {
            self.stage = Stage::Ready;
        }
    }

    /// Count a finished duel: a win moves on (to the shop, weighed by
    /// `aff`, or ends the run after the last round); a loss ends the run.
    pub fn finish_duel(
        &mut self,
        won: bool,
        reward: u32,
        db: &CardDb,
        data: &RogueData,
        aff: &Affinity,
        seed: u64,
    ) {
        self.in_duel = false;
        self.earned = self.earned.saturating_add(reward);
        self.guidance_offers.clear();
        let guidance = self.guidance.take();
        if !won {
            self.stage = Stage::Lost;
            return;
        }
        if let Some(o) = self.offers.get(self.opponent_pick) {
            self.beaten.push(o.opponent.clone());
        }
        // Challenge level 6: this duel's curses stay.
        if self.challenge >= super::PERSISTENT_LEVEL {
            self.persistent_curses = self.curses.clone();
        }
        self.round += 1;
        // Counted from the data, so older saves catch up.
        self.bosses_beaten = (0..self.round).filter(|&r| data.round(r).shadow).count() as u32;
        if self.round >= data.rounds() {
            self.stage = Stage::Won;
            self.shop = None;
        } else {
            self.stage = Stage::Ready;
            let last = self.shop.take();
            self.note_skipped(last.as_ref());
            let aff = aff.at_shop(self.round, &self.sigil_skips);
            self.shop = Some(ShopOffer::roll_guided(db, data, guidance.as_ref(), &aff, true, seed));
            self.restock = Some(Restock { guidance, seed });
            self.greed_free_sigil(data);
            // Its own stream, so the shop's rolls stay as they were.
            let mut rng = ChaCha8Rng::seed_from_u64(seed ^ 0x6f70_706f_6e65_6e74);
            self.roll_offers(Some(db), data, &mut rng);
        }
    }

    /// The cursed sigils that can be offered now: implemented, not owned,
    /// not excluded by an owned one, and fitting the run's `pool`
    /// ("approved_relics.eligible").
    pub fn cursed_choices(&self, data: &RogueData, pool: CardPool) -> Vec<String> {
        let owned: Vec<&str> = self.owned(data).map(|s| s.id.as_str()).collect();
        let has = |id: &str| owned.contains(&id);
        data.cursed_obtainable(&self.sigils)
            .into_iter()
            .filter(|id| {
                if CURSED_EXCLUSIVE.iter().any(|(a, b)| (id == a && has(b)) || (id == b && has(a))) {
                    return false;
                }
                match id.as_str() {
                    // From the 2nd boss on, and only if the pool can meet
                    // the raised Deck minimum.
                    "collectors_burden" => {
                        self.bosses_beaten >= 2
                            && !has("singleton_pact")
                            && pool.copies >= self.deck_min() + COLLECTORS_BURDEN_MIN
                    }
                    "singleton_pact" => {
                        !has("collectors_burden") && !has("broken_limiter") && pool.distinct >= SINGLETON_DECK_MIN
                    }
                    _ => true,
                }
            })
            .collect()
    }

    /// After a won Shadow Duel the run goes on from: offer
    /// [`CURSED_CHOICES`] cursed sigils, weighed by `aff`, and hold the
    /// shop back until one is taken. No offer with fewer than
    /// [`CURSED_MIN_POOL`] to choose from.
    pub fn offer_cursed(&mut self, data: &RogueData, aff: &Affinity, pool: CardPool, seed: u64) {
        let choices = self.cursed_choices(data, pool);
        if choices.len() < CURSED_MIN_POOL || self.stage != Stage::Ready {
            return;
        }
        let mut rng = ChaCha8Rng::seed_from_u64(seed ^ 0x6375_7273_6564);
        let options = aff.sample(&choices, CURSED_CHOICES, &mut rng, &Default::default(), 1.0);
        // Dice Jar: one more reroll.
        let rerolls_left = CURSED_REROLLS + u32::from(self.has_run_effect(data, |e| *e == super::RunEffect::CursedReroll));
        self.cursed_offer = Some(CursedOffer { options, rerolls_left, picked: Vec::new(), extra_picks: 0 });
        self.shop = None;
    }

    /// Reroll the cursed sigil offer: [`CURSED_CHOICES`] new ones, none of
    /// those on offer now, also on a Champion Trophy pick that shows fewer
    /// (`Err`: no offer, or no rerolls left).
    #[allow(clippy::result_unit_err)]
    pub fn reroll_cursed(&mut self, data: &RogueData, aff: &Affinity, pool: CardPool, seed: u64) -> Result<(), ()> {
        let offer = self.cursed_offer.as_ref().filter(|o| o.rerolls_left > 0).ok_or(())?;
        let last = offer.options.clone();
        let choices: Vec<String> = self.cursed_choices(data, pool).into_iter().filter(|id| !last.contains(id)).collect();
        if choices.is_empty() {
            return Err(());
        }
        let mut rng = ChaCha8Rng::seed_from_u64(seed ^ 0x7265_726f_6c6c);
        let options = aff.sample(&choices, CURSED_CHOICES, &mut rng, &Default::default(), 1.0);
        let offer = self.cursed_offer.as_mut().ok_or(())?;
        offer.options = options;
        offer.rerolls_left -= 1;
        Ok(())
    }

    /// Take cursed sigil `id` from the offer. The offer closes, unless
    /// Champion Trophy leaves a pick: then the rest stay on offer, and may
    /// be skipped ([`RogueRun::skip_cursed`]). Once it closes, the held-back
    /// shop is rolled, weighed by an affinity built after the sigil is
    /// taken: see [`crate::save::SaveData::choose_cursed`]. `Err`: not on
    /// offer.
    #[allow(clippy::result_unit_err)]
    pub fn choose_cursed(&mut self, data: &RogueData, id: &str) -> Result<Option<Fusion>, ()> {
        let offer = self.cursed_offer.as_ref().filter(|o| o.options.iter().any(|x| x == id)).ok_or(())?;
        // Counted at the first pick, before it can fuse the trophy away
        // (Bottomless Purse): it still gives this offer's extra pick.
        let extra = if offer.picked.is_empty() {
            u32::from(self.has_run_effect(data, |e| *e == super::RunEffect::CursedPick))
        } else {
            offer.extra_picks.saturating_sub(1)
        };
        let fusion = self.add_sigil(data, id);
        // What is left, less any the pick made ineligible (never together).
        let owned: Vec<String> = self.owned(data).map(|s| s.id.clone()).collect();
        let has = |x: &str| owned.iter().any(|o| o == x);
        let ok = |x: &str| x != id && !has(x) && !CURSED_EXCLUSIVE.iter().any(|(a, b)| (x == *a && has(b)) || (x == *b && has(a)));
        let offer = self.cursed_offer.as_mut().expect("checked");
        let rest: Vec<String> = offer.options.iter().filter(|x| ok(x)).cloned().collect();
        offer.picked.push(id.to_string());
        if extra > 0 && !rest.is_empty() {
            offer.options = rest;
            offer.extra_picks = extra;
        } else {
            self.cursed_offer = None;
        }
        Ok(fusion)
    }

    /// Leave the cursed sigil offer without another pick: only once one
    /// has been taken (Champion Trophy's extra picks are optional).
    #[allow(clippy::result_unit_err)]
    pub fn skip_cursed(&mut self) -> Result<(), ()> {
        if !self.cursed_offer.as_ref().is_some_and(CursedOffer::skippable) {
            return Err(());
        }
        self.cursed_offer = None;
        Ok(())
    }

    /// Whether Set It Up's card is still to be chosen.
    pub fn set_it_up_pending(&self) -> bool {
        self.has(SET_IT_UP) && self.set_it_up.is_none()
    }

    /// Whether a cursed sigil choice holds the run (the offer, or Set It
    /// Up's card): no duel or shop until it is made.
    pub fn choice_pending(&self) -> bool {
        self.stage == Stage::Ready && (self.cursed_offer.is_some() || self.set_it_up_pending())
    }

    /// Set It Up: the card it adds (one in the deck, not already chosen).
    pub fn choose_set_it_up(&mut self, card: CardId) -> Result<(), ()> {
        if !self.set_it_up_pending() {
            return Err(());
        }
        self.set_it_up = Some(card);
        Ok(())
    }

    /// Roll the shop held back by a cursed sigil offer, weighed by `aff`.
    pub fn restock_shop(&mut self, db: &CardDb, data: &RogueData, aff: &Affinity) {
        if self.choice_pending() || self.shop.is_some() || self.stage != Stage::Ready {
            return;
        }
        if let Some(r) = self.restock.clone() {
            let aff = aff.at_shop(self.round, &self.sigil_skips);
            self.shop = Some(ShopOffer::roll_guided(db, data, r.guidance.as_ref(), &aff, true, r.seed));
            self.greed_free_sigil(data);
        }
    }

    /// Jar of Greed ([`super::RunEffect::FreeShopSigil`]): make 1 random
    /// unsold sigil of the shop free, unless one is already or this shop's
    /// free one was bought (upstream's `greed_free_relic`). Call after each
    /// restock and each sigil gained in the shop.
    pub fn greed_free_sigil(&mut self, data: &RogueData) {
        if !self.has_run_effect(data, |e| *e == super::RunEffect::FreeShopSigil) || self.greed_taken == Some(self.round) {
            return;
        }
        let obtainable = data.obtainable(&self.sigils);
        let Some(shop) = self.shop.as_mut() else { return };
        let stock: Vec<usize> = shop
            .sigils
            .iter()
            .enumerate()
            .filter(|(_, (id, sold))| !sold && data.sigil(id).is_some_and(|s| obtainable.contains(&s.id)))
            .map(|(i, _)| i)
            .collect();
        if stock.is_empty() || shop.greed.is_some_and(|g| stock.contains(&g)) {
            return;
        }
        let mut rng = ChaCha8Rng::seed_from_u64(shop.seed ^ 0x67_7265_6564 ^ ((shop.rerolls as u64) << 32));
        shop.greed = stock.choose(&mut rng).copied();
    }

    /// What the shop's sigil `i` costs: 0 for Jar of Greed's free one,
    /// else [`RogueRun::sigil_price`].
    pub fn offer_sigil_price(&self, data: &RogueData, i: usize) -> u32 {
        let Some(shop) = &self.shop else { return 0 };
        if shop.greed == Some(i) {
            return 0;
        }
        shop.sigils.get(i).map_or(0, |(id, _)| self.sigil_price(data, id))
    }

    /// A restock: sigils `last` offered and nobody bought weigh less for
    /// the next [`SKIP_VISITS`] restocks ("note_skipped").
    pub fn note_skipped(&mut self, last: Option<&ShopOffer>) {
        self.sigil_skips = std::mem::take(&mut self.sigil_skips).into_iter().filter(|(_, n)| *n > 1).map(|(k, n)| (k, n - 1)).collect();
        for (id, sold) in last.map(|o| o.sigils.as_slice()).unwrap_or_default() {
            if !sold {
                self.sigil_skips.insert(id.clone(), SKIP_VISITS);
            }
        }
    }

    /// Each side's LP at the start of the next duel: the run's own (or
    /// Glass Shard's), and the round's less Broken Seal's.
    pub fn duel_lp(&self, data: &RogueData) -> [i32; 2] {
        let mine = self.owned(data).find_map(|s| s.start_lp).unwrap_or(self.lp);
        let less: i32 = self.owned(data).map(|s| s.start_lp_less).sum();
        // Broken Seal's fewer, Loaded Purse's more (a negative `enemy_lp`).
        let seal: i32 = self.owned(data).map(|s| s.enemy_lp).sum();
        // Sudden Death: exactly its LP, both sides, whatever else says.
        if let Some(lp) = self.owned(data).find_map(|s| s.both_lp) {
            return [lp, lp];
        }
        [(mine.max(1) - less).max(1), (self.enemy_lp(data) - seal).max(1)]
    }

    /// The opponent's LP in the next round, before the sigils: the
    /// round's, or 8000 from Challenge level 1.
    pub fn enemy_lp(&self, data: &RogueData) -> i32 {
        if self.challenge >= super::ENEMY_LP_LEVEL { super::CHALLENGE_ENEMY_LP } else { data.round(self.round).lp }
    }

    /// Whether you go first (`None`: the coin decides; Premature Triumph,
    /// Blind Fortune).
    pub fn goes_first(&self, data: &RogueData) -> Option<bool> {
        self.owned(data).find_map(|s| s.go_first)
    }

    /// Set the duel's turn order and your opening hand as the sigils say
    /// (Premature Triumph, Blind Fortune), after the curses (`you`: your
    /// seat).
    pub fn apply_sigil_rules(&self, data: &RogueData, you: usize, cfg: &mut crate::engine::DuelConfig) {
        if let Some(first) = self.goes_first(data) {
            cfg.first_player = if first { you } else { 1 - you };
        }
        let less: usize = self.owned(data).map(|s| s.opening_less).sum();
        if less > 0 {
            let hand = cfg.opening_hand[you].unwrap_or(crate::state::OPENING_HAND);
            cfg.opening_hand[you] = Some(hand.saturating_sub(less));
        }
        // The hand size limit: the sigils' (Starving Library's 3, or 6,
        // less Empty-Hand Pact's 2 and Crowded Crypt's 4), then Hand
        // Limiter's cut from that (upstream's relic_hand_limit).
        let base = self.owned(data).filter_map(|s| s.hand_limit).min();
        let less: usize = self.owned(data).map(|s| s.hand_limit_less).sum();
        if base.is_some() || less > 0 {
            let full = crate::state::HAND_LIMIT;
            let curse = full - cfg.hand_limit[you].unwrap_or(full).min(full);
            cfg.hand_limit[you] = Some(base.unwrap_or(full).saturating_sub(less).saturating_sub(curse));
        }
        // Set It Up: its card in the opening hand.
        if let Some(card) = self.set_it_up.filter(|_| self.has(SET_IT_UP)) {
            cfg.in_hand[you].push(card);
        }
        // Sudden Death, last (after the curses' drain): both players' LP
        // are exactly its, unless Relic Seal seals it (upstream's duel_run).
        let sealed = super::curse::sealed_now(self, data);
        if let Some(lp) = self.unsealed(data, &sealed).into_iter().find_map(|s| s.both_lp) {
            cfg.starting_lp = Some([lp, lp]);
        } else if self.owned(data).any(|s| s.both_lp.is_some()) {
            // Sealed: the LP the run would have had without it (the curses'
            // change to them kept).
            let fixed = self.owned(data).find_map(|s| s.both_lp).unwrap_or_default();
            let mut lp = cfg.starting_lp.unwrap_or([fixed; 2]);
            let me = self.owned(data).filter(|s| s.both_lp.is_none()).find_map(|s| s.start_lp).unwrap_or(self.lp);
            let less: i32 = self.owned(data).map(|s| s.start_lp_less).sum();
            let seal: i32 = self.owned(data).map(|s| s.enemy_lp).sum();
            lp[you] = (lp[you] - fixed + (me.max(1) - less).max(1)).max(1);
            lp[1 - you] = (lp[1 - you] - fixed + (self.enemy_lp(data) - seal).max(1)).max(1);
            cfg.starting_lp = Some(lp);
        }
    }

    /// Whether LP can be healed between duels (not with Zombie's Bargain or
    /// Glass Treasury).
    pub fn can_heal_between(&self, data: &RogueData) -> bool {
        !self.owned(data).any(|s| s.no_lp_gain || s.no_heal_between)
    }

    /// A shop price, as the sigils make it: `base` times each one's
    /// percentages (all prices, then a card's or a pack's), rounded as
    /// upstream rounds (half to even), at least 1.
    pub fn price(&self, data: &RogueData, kind: PriceKind, base: u32) -> u32 {
        let mut mult = 1.0f64;
        for s in self.owned(data) {
            let pct = |p: Option<u32>| p.map_or(1.0, |p| p as f64 / 100.0);
            mult *= pct(s.price_pct);
            mult *= match kind {
                PriceKind::Card => pct(s.card_price_pct),
                PriceKind::Pack => pct(s.pack_price_pct),
                PriceKind::Sigil => 1.0,
            };
        }
        ((base as f64 * mult).round_ties_even() as u32).max(1)
    }

    /// The after-duel healing limit: 8,000 (4,000 from Challenge level 4),
    /// plus Diamond Ankh's; with Glass
    /// Shard and Silver Chalice, no more than Glass Shard's LP (more would
    /// never reach a duel, so the Chalice pays coins for it).
    pub fn heal_cap(&self, data: &RogueData) -> i32 {
        let base = if self.challenge >= super::LOW_LP_LEVEL { super::CHALLENGE_LP } else { HEAL_CAP };
        let cap = base + self.owned(data).map(|s| s.cap_up).sum::<i32>();
        let fixed = self.owned(data).find_map(|s| s.both_lp.or(s.start_lp));
        match fixed {
            Some(f) if self.owned(data).any(|s| s.overflow_coins) => cap.min(f),
            _ => cap,
        }
    }

    /// Heal after a won duel (`boss`: a Shadow Duel; `coins_held`: before
    /// its payout; `stats`: the duel's): the boss's 2,000 and the sigils',
    /// up to the limit. Returns the coins healing past it gives (Silver
    /// Chalice: 3 per 100 LP).
    pub fn heal_after_win(&mut self, data: &RogueData, boss: bool, coins_held: u32, stats: &DuelStats) -> u32 {
        let mut sources: Vec<(String, i32)> = Vec::new();
        if boss {
            sources.push(("Shadow Duel".into(), BOSS_HEAL));
        }
        for s in self.owned(data) {
            let mut n = s.heal + s.coin_heal * (coins_held / 10) as i32;
            if s.refund_self_loss {
                n += stats.self_lp_lost.max(0);
            }
            if n > 0 {
                sources.push((s.name.clone(), n));
            }
        }
        if !self.can_heal_between(data) {
            self.last_heal = None;
            return 0;
        }
        let cap = self.heal_cap(data);
        let heal: i32 = sources.iter().map(|(_, n)| n).sum();
        let before = self.lp;
        let after = before.max((before + heal).min(cap));
        let overflow = (before + heal - after).max(0);
        let coins = if self.owned(data).any(|s| s.overflow_coins) { 3 * (overflow / 100) as u32 } else { 0 };
        self.lp = after;
        self.last_heal = (!sources.is_empty()).then_some(Heal { before, after, sources, coins });
        coins
    }

    /// The sigils' coin lines after a won duel: Phoenix IOU, Sacred Phoenix,
    /// No Pain No Gain, Golden Grave, then Glass Shard tripling the total.
    pub fn sigil_coins(&self, data: &RogueData, won: bool, stats: &DuelStats, score: &mut super::Scorecard) {
        if !won {
            return;
        }
        let line = |label: &str, detail: String, coins: i32| super::ScoreLine {
            section: super::Section::Sigils,
            label: label.to_string(),
            detail,
            value: String::new(),
            tiers: None,
            coins,
        };
        let lp = stats.my_lp.unwrap_or(self.lp);
        for (s, e) in self.run_effects(data) {
            if let super::RunEffect::WinCoins { coins } = e {
                score.lines.push(line(&s.name, String::new(), *coins as i32));
                score.total += coins;
            }
        }
        for s in self.owned(data) {
            if s.clutch_coins > 0 && lp < 2000 {
                score.lines.push(line(&s.name, format!("won at {lp} LP"), s.clutch_coins as i32));
                score.total += s.clutch_coins;
            }
            if s.saved_coins > 0 && stats.phoenix_used {
                score.lines.push(line(&s.name, "saved you".into(), s.saved_coins as i32));
                score.total += s.saved_coins;
            }
            if s.coins_per_loss > 0 && stats.lp_losses > 0 {
                let n = s.coins_per_loss * stats.lp_losses;
                score.lines.push(line(&s.name, format!("lost LP {} times", stats.lp_losses), n as i32));
                score.total += n;
            }
            if s.win_coins > 0 {
                score.lines.push(line(&s.name, "victory".into(), s.win_coins as i32));
                score.total += s.win_coins;
            }
            if s.boss_win_coins > 0 && data.round(self.round).shadow {
                score.lines.push(line(&s.name, "boss victory".into(), s.boss_win_coins as i32));
                score.total += s.boss_win_coins;
            }
            if s.coins_per_grave_monster > 0 && stats.grave_monsters > 0 {
                let n = s.coins_per_grave_monster * stats.grave_monsters;
                score.lines.push(line(&s.name, format!("{} monsters in your GY", stats.grave_monsters), n as i32));
                score.total += n;
            }
        }
        self.system_coins(data, stats, |label, detail, coins| {
            score.lines.push(line(label, detail, coins as i32));
            score.total += coins;
        });
        for s in self.owned(data) {
            if s.start_lp.is_some() && score.total > 0 {
                let n = score.total * (GLASS_SHARD_COINS - 1);
                score.lines.push(line(&s.name, "coins tripled".into(), n as i32));
                score.total += n;
            }
        }
        // Then Glass Treasury, then Speed Duelist (upstream's order).
        for s in self.owned(data) {
            if s.coins_pct > 0 && score.total > 0 {
                let n = score.total * s.coins_pct / 100;
                score.lines.push(line(&s.name, format!("+{}%", s.coins_pct), n as i32));
                score.total += n;
            }
        }
        for s in self.owned(data).filter(|s| s.speed_coins) {
            let late = u32::from(stats.went_second);
            if score.total > 0 && stats.turn > 0 && stats.turn <= SPEED_FAST + late {
                let n = score.total;
                score.lines.push(line(&s.name, format!("won by turn {}", SPEED_FAST + late), n as i32));
                score.total += n;
            } else if score.total > 0 && stats.turn > SPEED_SLOW + late {
                let n = score.total - score.total / 2;
                score.lines.push(line(&s.name, format!("won after turn {}", SPEED_SLOW + late), -(n as i32)));
                score.total -= n;
            }
        }
        // Then Sudden Death: each copy multiplies again.
        for s in self.owned(data) {
            let Some([times, fast, by]) = s.coins_times else { continue };
            let late = u32::from(stats.went_second);
            let quick = stats.turn > 0 && stats.turn <= by + late;
            let times = if quick { fast } else { times };
            if score.total > 0 && times > 1 {
                let n = score.total * (times - 1);
                let why = if quick { format!("x{times}, won by turn {}", by + late) } else { format!("x{times}") };
                score.lines.push(line(&s.name, why, n as i32));
                score.total += n;
            }
        }
    }

    pub fn boosts(&self, data: &RogueData) -> Vec<StatBoost> {
        let mut out: Vec<StatBoost> = self.owned(data).flat_map(SigilDef::boosts).collect();
        // Ritual Scar counts on from earlier duels.
        for b in &mut out {
            if b.per == Some(super::sigil::BoostPer::RitualSummon) {
                b.count_base = self.ritual_scar;
            }
        }
        out
    }

    /// The owned sigils' duel effects, for the duel's sigil zone.
    pub fn duel_sigils(&self, data: &RogueData) -> Vec<crate::engine::SigilCard> {
        let mut cards: Vec<crate::engine::SigilCard> = self.owned(data).filter_map(SigilDef::duel_card).collect();
        // Ominous Clock counts on from the turns of earlier duels.
        for op in cards.iter_mut().flat_map(|c| c.effects.iter_mut()).flat_map(|e| e.operation.iter_mut()) {
            if let crate::effects::Operation::Damage { amount: crate::effects::Amount::Countdown { base, .. }, .. } = op {
                *base = self.clock_turns;
            }
        }
        cards
    }

    /// The owned sigils that boost `card` off the field (in the Trunk or
    /// the hand: no Equip Cards).
    pub fn sigils_for<'a>(&'a self, data: &'a RogueData, card: &CardData) -> Vec<&'a SigilDef> {
        let attributes = self.transplants(data);
        let attributes = (!attributes.is_empty()).then_some(attributes.as_slice());
        self.owned(data)
            .filter(|s| s.boosts().iter().any(|b| b.matches_as(card, false, attributes)))
            .collect()
    }

    /// The ATK and DEF the owned sigils add to `card` off the field.
    pub fn sigil_bonus(&self, data: &RogueData, card: &CardData) -> (i32, i32) {
        let attributes = self.transplants(data);
        let attributes = (!attributes.is_empty()).then_some(attributes.as_slice());
        self.boosts(data)
            .iter()
            .filter(|b| b.is_fixed() && b.matches_as(card, false, attributes))
            .fold((0, 0), |(a, d), b| (a + b.atk, d + b.def))
    }

    /// The Attributes the owned Transplant sigils give every monster in the
    /// Deck (none without one).
    pub fn transplants(&self, data: &RogueData) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        for s in self.owned(data).flat_map(|s| &s.effects).flat_map(|e| &e.statics) {
            if let crate::effects::Static::TransplantAttribute { attribute } = s {
                let a = attribute.to_lowercase();
                if !out.contains(&a) {
                    out.push(a);
                }
            }
        }
        out
    }

    /// Offer `i`: the opponent and the deck they'd play (`None`: no such
    /// offer, or it names an opponent not in `data`).
    pub fn offered<'a>(&self, data: &'a RogueData, i: usize) -> Option<(&'a OpponentDef, &'a OpponentDeck)> {
        let o = self.offers.get(i)?;
        let opp = data.opponent_by_id(&o.opponent)?;
        Some((opp, opp.decks.get(o.deck)?))
    }

    /// The next opponent (or the one being duelled) and their deck. Without
    /// offers (an old save not normalized), the first with a deck for the
    /// round's tier.
    pub fn foe<'a>(&self, data: &'a RogueData) -> (&'a OpponentDef, &'a OpponentDeck) {
        self.offered(data, self.opponent_pick).or_else(|| self.offered(data, 0)).unwrap_or_else(|| {
            let (o, d) = data.candidates(data.round(self.round).tier)[0];
            (&data.opponents[o], &data.opponents[o].decks[d])
        })
    }

    /// The next opponent (or the one being duelled).
    pub fn opponent<'a>(&self, data: &'a RogueData) -> &'a OpponentDef {
        self.foe(data).0
    }

    /// The deck the next opponent plays.
    pub fn opponent_list<'a>(&self, data: &'a RogueData) -> &'a OpponentDeck {
        self.foe(data).1
    }

    pub fn stage_label(&self) -> &'static str {
        match self.stage {
            Stage::ChooseCharacter => "Choosing a duelist",
            Stage::ChooseSigil { .. } => "Choosing a sigil",
            Stage::StarterPacks => "Opening packs",
            Stage::Ready | Stage::Shop(_) => "Ready to duel",
            Stage::Won => "Run won",
            Stage::Lost => "Run over",
        }
    }
}

