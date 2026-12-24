//! Shadow Duel curses: handicaps rolled with each boss and shown before the
//! duel. A port of ygo-rogue-duelist's curses (`content.py` `CURSES`,
//! `feedback_update.draw_curses`), amplified from Challenge level 2; see
//! `docs/rogue/CURSES.md` for every curse and how each is done here.

use std::borrow::Cow;

use rand::Rng;
use rand::SeedableRng;
use rand::seq::SliceRandom;
use rand_chacha::ChaCha8Rng;
use serde::{Deserialize, Serialize};

use crate::card::{CardDb, CardId, CardKind, Subtype};
use crate::engine::{DuelConfig, SigilCard};
use crate::script::file::amplified_key;
use crate::state::{PlayerId, STARTING_LP};

use super::data::{OpponentDeck, RogueData};
use super::run::RogueRun;
use super::sigil::SigilDef;

/// The most curses a boss has (upstream: `min(3, boss_number)`).
pub const MAX_CURSES: usize = 3;
/// A rare curse's chance to be drawn, next to another curse's 1
/// (`RARE_CURSE_WEIGHT`).
const RARE_WEIGHT: f64 = 0.5;

/// Withering Soul: LP lost per copy, and the least it leaves.
pub const DRAIN_LP: i32 = 1000;
pub const DRAIN_FLOOR: i32 = 2000;
/// Junk: cards shuffled into the Deck per copy.
pub const JUNK_CARDS: usize = 5;
/// The same, amplified (Challenge level 2 on; upstream's `scale = 2`).
pub const DRAIN_LP_AMPLIFIED: i32 = 2000;
pub const DRAIN_FLOOR_AMPLIFIED: i32 = 1000;
pub const JUNK_CARDS_AMPLIFIED: usize = 10;

/// Whose side a curse's card effects and stat changes are on.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CurseSeat {
    /// The player (the cursed duelist).
    #[default]
    You,
    /// The boss.
    Boss,
}

/// One curse (an entry of `curses.json`, in upstream's order: the draw
/// goes through them in file order).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CurseDef {
    /// Upstream's key (`frailty`, `tax`...): kept in saves.
    pub id: String,
    pub name: String,
    pub text: String,
    /// Drawn half as often (Relic Seal, Time Limit).
    #[serde(default)]
    pub rare: bool,
    /// Never drawn twice for one boss; other curses may be, and stack.
    #[serde(default)]
    pub unique: bool,
    /// Not drawn twice for one boss, though not unique otherwise (Dulled
    /// Edge: upstream's `per_encounter`).
    #[serde(default)]
    pub once_per_boss: bool,
    /// Curses never drawn with this one.
    #[serde(default)]
    pub clashes: Vec<String>,
    /// Whether this game does it yet: those that don't are never drawn.
    #[serde(default)]
    pub implemented: bool,
    /// Whose `atk`/`def` and `effects` they are.
    #[serde(default)]
    pub seat: CurseSeat,
    /// ATK/DEF every monster on `seat`'s side gains (negative: loses), per
    /// copy.
    #[serde(default)]
    pub atk: i32,
    #[serde(default)]
    pub def: i32,
    /// Its card effects, as the old JSON: kept as data, not run (duels run
    /// only YGOScript; curses have none yet).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub effects: Vec<serde_json::Value>,
    /// What its card did as the duel started, as old JSON: kept, not run.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub start: Vec<serde_json::Value>,
    /// What changes from Challenge level 2 (see [`CurseDef::at`]).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub amplified: Option<CurseAmp>,
}

impl CurseDef {
    /// Whether it needs a script (stat changes, card effects, what its card
    /// did as the duel started): duels run only YGOScript. Its LP and Junk
    /// changes are the run's.
    pub fn duel_half(&self) -> bool {
        self.atk != 0
            || self.def != 0
            || !self.effects.is_empty()
            || !self.start.is_empty()
            || self.changes_hand()
            || self.amplified.as_ref().is_some_and(|a| a.atk.is_some_and(|n| n != 0) || a.def.is_some_and(|n| n != 0))
    }

    /// Whether its amplified version does something else in a Duel, so
    /// needs a script of its own.
    pub fn amplified_duel_half(&self) -> bool {
        self.amplified.as_ref().is_some_and(|a| a.atk.is_some() || a.def.is_some() || a.effects.is_some() || a.start.is_some()) || self.changes_hand()
    }

    /// Thin Ranks, Hand Limiter: the opening hand or the hand size limit,
    /// which only their scripts say.
    fn changes_hand(&self) -> bool {
        matches!(self.id.as_str(), "short_handed" | "hand_limiter")
    }

    /// Whether what it does in a Duel is all there: nothing, or scripted
    /// (its amplified version too).
    pub fn works_in_duel(&self, db: &CardDb) -> bool {
        !self.duel_half() && !self.amplified_duel_half()
            || db.sigil_scripted(&self.id) && (!self.amplified_duel_half() || db.sigil_scripted(&amplified_key(&self.id)))
    }

    /// It in a Duel, amplified or not: `None` with no script for that.
    pub fn duel_card(&self, db: &CardDb, amplified: bool) -> Option<SigilCard> {
        let own = Some(amplified_key(&self.id)).filter(|k| amplified && db.sigil_scripted(k));
        let id = own.unwrap_or_else(|| self.id.clone());
        db.sigil_scripted(&id).then(|| SigilCard { id, name: self.name.clone(), choice: None, carried: 0, place: 0, script: None })
    }
}

/// An amplified curse: each field given replaces the curse's own.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CurseAmp {
    #[serde(default)]
    pub text: Option<String>,
    #[serde(default)]
    pub unique: Option<bool>,
    #[serde(default)]
    pub atk: Option<i32>,
    #[serde(default)]
    pub def: Option<i32>,
    #[serde(default)]
    pub effects: Option<Vec<serde_json::Value>>,
    #[serde(default)]
    pub start: Option<Vec<serde_json::Value>>,
}

impl CurseDef {
    /// The curse as it is at Challenge level `level`: amplified from
    /// level 2.
    pub fn at(&self, level: u8) -> Cow<'_, CurseDef> {
        match &self.amplified {
            Some(a) if level >= super::AMPLIFIED_LEVEL => {
                let mut d = self.clone();
                d.amplified = None;
                if let Some(t) = &a.text {
                    d.text = t.clone();
                }
                if let Some(u) = a.unique {
                    d.unique = u;
                }
                if let Some(n) = a.atk {
                    d.atk = n;
                }
                if let Some(n) = a.def {
                    d.def = n;
                }
                if let Some(e) = &a.effects {
                    d.effects = e.clone();
                }
                if let Some(e) = &a.start {
                    d.start = e.clone();
                }
                Cow::Owned(d)
            }
            _ => Cow::Borrowed(self),
        }
    }
}

/// Draw `count` curses from `defs` (implemented ones only), never one in
/// `excluded`: upstream's `draw_curses` with no curses already held. A
/// unique curse comes at most once; others may repeat (and stack). Curses
/// that clash are never drawn together. When only unique curses already
/// drawn are left, the rest are drawn again from the stackable ones.
pub fn draw_curses(defs: &[CurseDef], count: usize, excluded: &[String], rng: &mut impl Rng) -> Vec<String> {
    draw_curses_held(defs, count, &[], false, 0, excluded, rng)
}

/// [`draw_curses`] with curses already `held` (Challenge level 6's
/// persistent ones) and the Challenge `level` (uniqueness changes when
/// amplified): a unique curse held is not drawn again, nor one clashing
/// with a held one. `distinct`: nothing held is drawn again (level 6's
/// opening paths, one curse each).
pub fn draw_curses_held(
    defs: &[CurseDef],
    count: usize,
    held: &[String],
    distinct: bool,
    level: u8,
    excluded: &[String],
    rng: &mut impl Rng,
) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let defs: Vec<Cow<CurseDef>> = defs.iter().map(|d| d.at(level)).collect();
    let mut blocked: Vec<String> =
        held.iter().filter(|id| distinct || defs.iter().any(|d| &d.id == *id && d.unique)).cloned().collect();
    let usable = |d: &&Cow<CurseDef>| d.implemented && !excluded.contains(&d.id);
    let clash_free = |d: &CurseDef, out: &[String]| !d.clashes.iter().any(|c| out.contains(c) || held.contains(c));
    for _ in 0..count {
        let mut pool: Vec<&Cow<CurseDef>> = defs
            .iter()
            .filter(usable)
            .filter(|d| !((d.unique || d.once_per_boss || distinct) && blocked.contains(&d.id)))
            .filter(|d| clash_free(d, &out))
            .collect();
        if pool.is_empty() && !distinct {
            pool = defs.iter().filter(usable).filter(|d| !d.unique && clash_free(d, &out)).collect();
        }
        if pool.is_empty() {
            break;
        }
        let weight = |d: &CurseDef| if d.rare { RARE_WEIGHT } else { 1.0 };
        let total: f64 = pool.iter().map(|d| weight(d)).sum();
        let mut roll = rng.gen_range(0.0..total);
        let mut pick = pool[pool.len() - 1];
        for d in &pool {
            if roll < weight(d) {
                pick = d;
                break;
            }
            roll -= weight(d);
        }
        out.push(pick.id.clone());
        if pick.unique || pick.once_per_boss || distinct {
            blocked.push(pick.id.clone());
        }
    }
    out
}

/// Whether `deck` holds a Ritual Spell: its boss never draws No Specials
/// Allowed (upstream's `ritual_curse_block`, below LVL 2), which would stop
/// it Ritual Summoning.
pub fn holds_ritual_spell(db: &CardDb, deck: &OpponentDeck) -> bool {
    deck.main
        .iter()
        .any(|e| db.get(e.id).is_some_and(|c| c.kind == CardKind::Spell && c.subtypes.contains(&Subtype::Ritual)))
}

/// The curses as shown: each one once, with how many times it was drawn,
/// in the order first drawn.
pub fn tally<'a>(data: &'a RogueData, curses: &[String]) -> Vec<(&'a CurseDef, usize)> {
    let mut out: Vec<(&CurseDef, usize)> = Vec::new();
    for id in curses {
        let Some(def) = data.curse(id) else { continue };
        match out.iter_mut().find(|(d, _)| d.id == def.id) {
            Some((_, n)) => *n += 1,
            None => out.push((def, 1)),
        }
    }
    out
}

/// FNV-1a, 32 bits (upstream's `seal_pick` orders the relics by it).
fn fnv1a(text: &str) -> u32 {
    text.bytes().fold(0x811c_9dc5u32, |h, b| (h ^ b as u32).wrapping_mul(0x0100_0193))
}

/// Which of `n` owned sigils Relic Seal negates: half of them, rounded up,
/// in the order of a hash of the run's curse seed, the round and the
/// sigil's place.
pub fn sealed(n: usize, seed: u64, round: u32) -> Vec<usize> {
    let mut order: Vec<usize> = (0..n).collect();
    order.sort_by_key(|&i| (fnv1a(&format!("seal:{seed}:{round}:{i}")), i));
    order.truncate(n.div_ceil(2));
    order.sort_unstable();
    order
}

/// The cards Junk shuffles into the Deck: `count` from `pool` (those in
/// the database), without repeats while there are enough.
pub fn junk_cards(db: &CardDb, pool: &[CardId], count: usize, seed: u64, round: u32) -> Vec<CardId> {
    let pool: Vec<CardId> = pool.iter().copied().filter(|&id| db.get(id).is_some()).collect();
    if pool.is_empty() || count == 0 {
        return Vec::new();
    }
    let mut rng = ChaCha8Rng::seed_from_u64(seed ^ 0x6a75_6e6b ^ ((round as u64) << 32));
    if count <= pool.len() {
        pool.choose_multiple(&mut rng, count).copied().collect()
    } else {
        (0..count).map(|_| *pool.choose(&mut rng).expect("a junk card")).collect()
    }
}

/// Relic Mirror: how many of the player's sigils the boss gets copies of.
pub const MIRRORED: usize = 2;
pub const MIRRORED_AMPLIFIED: usize = 4;

/// Whether a sigil changes a duel (upstream's `acts_in_duel`): stat
/// boosts, duel effects, the hand size limit, starting LP or opening hand,
/// or a choice the duel reads (DNA Rewrite's Type, Weighted Coins).
pub fn acts_in_duel(run: &RogueRun, s: &SigilDef) -> bool {
    !s.boosts().is_empty()
        || s.has_effects()
        || s.hand_limit.is_some()
        || s.hand_limit_less > 0
        || s.start_lp.is_some()
        || s.start_lp_less != 0
        || s.enemy_lp != 0
        || s.opening_less > 0
        || (run.chosen.contains_key(&s.id) && super::choice::chooses(s).next().is_some())
}

/// The sigils Relic Mirror copies for the boss, of those in force (`kept`):
/// [`MIRRORED`] different ones that act in a duel, picked with the run's
/// curse seed; amplified, [`MIRRORED_AMPLIFIED`] of them, where a sigil held
/// twice may come twice (upstream's `mirror_relics`). Ring of Defense is
/// never copied (it only acts after the duel), nor, with Dulled Edge,
/// Defense Proficiency.
pub fn mirrored<'a>(run: &RogueRun, kept: &[&'a SigilDef], amplified: bool, dulled: bool, seed: u64, round: u32) -> Vec<&'a SigilDef> {
    let mut usable: Vec<&SigilDef> = kept
        .iter()
        .copied()
        .filter(|s| acts_in_duel(run, s))
        .filter(|s| s.id != "ring_of_defense" && !(dulled && s.id == "defense_proficiency"))
        .collect();
    if !amplified {
        let mut seen: Vec<&str> = Vec::new();
        usable.retain(|s| !seen.contains(&s.id.as_str()) && {
            seen.push(&s.id);
            true
        });
    }
    let count = if amplified { MIRRORED_AMPLIFIED } else { MIRRORED };
    let mut rng = ChaCha8Rng::seed_from_u64(seed ^ 0x6d69_7272_6f72_6564 ^ ((round as u64) << 24));
    usable.choose_multiple(&mut rng, count.min(usable.len())).copied().collect()
}

/// Relic Mirror: the `copied` sigils act for the boss (the other seat
/// from `you`) as they would for the player (upstream's `mirror_view`):
/// their scripts, with what was chosen for them; Broken Seal's and Loaded Purse's
/// copies change the player's starting LP (the purse's later: see [`purse_lp`]), Glass Shard's and Wounded
/// Merchant's the boss's.
pub fn mirror_onto(run: &RogueRun, copied: &[&SigilDef], db: &CardDb, you: PlayerId, cfg: &mut DuelConfig) {
    let boss = 1 - you;
    if copied.is_empty() {
        return;
    }
    cfg.sigils[boss].extend(copied.iter().filter_map(|s| run.duel_card(s, db)));
    let mut lp = cfg.starting_lp.unwrap_or([STARTING_LP; 2]);
    // Loaded Purse's (a negative `enemy_lp`) come after Withering Soul
    // (`apply_curses`).
    let seal: i32 = copied.iter().map(|s| s.enemy_lp.max(0)).sum();
    lp[you] = (lp[you] - seal).max(1);
    if let Some(glass) = copied.iter().find_map(|s| s.start_lp) {
        lp[boss] = glass;
    }
    let merchant: i32 = copied.iter().map(|s| s.start_lp_less).sum();
    lp[boss] = (lp[boss] - merchant).max(1);
    cfg.starting_lp = Some(lp);
}

/// The LP the boss's copies of Loaded Purse give the player.
fn purse_lp(copied: &[&SigilDef]) -> i32 {
    copied.iter().map(|s| (-s.enemy_lp).max(0)).sum()
}

/// The held sigils (by index) Relic Seal seals in the next duel, if it is
/// among its curses (amplified: every one).
pub fn sealed_now(run: &RogueRun, data: &RogueData) -> Vec<usize> {
    if !run.duel_curses(data).iter().any(|c| c == "relic_seal") {
        return Vec::new();
    }
    let n = run.held(data).count();
    if run.challenge >= super::AMPLIFIED_LEVEL { (0..n).collect() } else { sealed(n, run.curse_seed, run.round) }
}

/// Put the run's curses on a Shadow Duel about to start: `you` is the
/// player's seat, the other the boss's. `cfg` already holds both starting
/// LP, `decks` both Main Decks. The player's sigils in force go in the
/// Duel here too: Relic Seal and Relic Mirror act on them.
pub fn apply_curses(
    run: &RogueRun,
    data: &RogueData,
    db: &CardDb,
    you: PlayerId,
    cfg: &mut DuelConfig,
    decks: &mut [Vec<CardId>; 2],
) {
    let boss = 1 - you;
    let level = run.challenge;
    let amplified = level >= super::AMPLIFIED_LEVEL;
    // Less those Protection Charm lifts; amplified from Challenge level 2.
    let tally: Vec<(Cow<CurseDef>, usize)> =
        tally(data, &run.duel_curses(data)).into_iter().map(|(d, n)| (d.at(level), n)).collect();
    let copies = |id: &str| tally.iter().find(|(d, _)| d.id == id).map_or(0, |(_, n)| *n);

    // Relic Seal: the sealed sigils give nothing this duel (amplified:
    // every one).
    let sealed_now: Vec<usize> = if copies("relic_seal") > 0 {
        let n = run.held(data).count();
        if amplified { (0..n).collect() } else { sealed(n, run.curse_seed, run.round) }
    } else {
        Vec::new()
    };

    // The player's sigils in force: those with a script are in the Duel.
    cfg.sigils[you].extend(run.unsealed(data, &sealed_now).into_iter().filter_map(|s| run.duel_card(s, db)));

    // Spirit Mode: the Duel Spirit, its passive, the active groups and its
    // buffs.
    if let Some((spirit, cards)) = run.spirit_in_duel(data, db) {
        cfg.sigils[you].extend(cards);
        cfg.spirits[you] = Some(spirit);
    }

    // Relic Mirror: the boss gets copies of some of the player's sigils
    // in force (sealed ones have nothing to copy).
    let mut purse = 0;
    if copies("relic_mirror") > 0 {
        let kept: Vec<&SigilDef> = run.unsealed(data, &sealed_now);
        let dulled = copies("mercy") > 0;
        let copied = mirrored(run, &kept, amplified, dulled, run.curse_seed, run.round);
        mirror_onto(run, &copied, db, you, cfg);
        purse = purse_lp(&copied);
    }

    // The curses, after the sigils: each copy on its side.
    for (def, n) in &tally {
        let seat = if def.seat == CurseSeat::Boss { boss } else { you };
        cfg.sigils[seat].extend(def.duel_card(db, amplified).into_iter().cycle().take(*n));
    }
    data.place_sigils(cfg);

    // Withering Soul: never below the floor from it (LP already under the
    // floor stay as they are).
    let drain = copies("drain") as i32;
    if drain > 0 {
        let (per, floor) = if amplified { (DRAIN_LP_AMPLIFIED, DRAIN_FLOOR_AMPLIFIED) } else { (DRAIN_LP, DRAIN_FLOOR) };
        let mut lp = cfg.starting_lp.unwrap_or([STARTING_LP; 2]);
        lp[you] = (lp[you] - per * drain).max(lp[you].min(floor));
        cfg.starting_lp = Some(lp);
    }
    if purse > 0 {
        let mut lp = cfg.starting_lp.unwrap_or([STARTING_LP; 2]);
        lp[you] += purse;
        cfg.starting_lp = Some(lp);
    }
    let junk = copies("junk");
    if junk > 0 {
        let per = if amplified { JUNK_CARDS_AMPLIFIED } else { JUNK_CARDS };
        decks[you].extend(junk_cards(db, &data.junk, per * junk, run.curse_seed, run.round));
    }
}
