//! The dashboard's numbers: every page's, for one set of filters, in one
//! answer, so a filter changes the whole page at once.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use duel_core::log::{RunOutcome, RunRecord};
use duel_core::rogue::{Build, RunEvent};
use serde::{Deserialize, Serialize};

use crate::facts::{Blow, Facts, Sign};

/// The rows a list has at most.
const LIST: usize = 300;
/// "Early" is as this round's Duel begins (0-based): the first after a
/// Shadow Duel.
const EARLY: u32 = 3;

#[derive(Debug, Default, Clone, Deserialize)]
pub struct Query {
    /// `spirit` (the default), `rogue`, `story`, `free`.
    pub mode: Option<String>,
    pub version: Option<String>,
    pub character: Option<String>,
    pub challenge: Option<u32>,
    pub since: Option<String>,
    /// `human` (the default) or `ai`: Duels of AI against AI.
    pub who: Option<String>,
}

/// Duels (or runs), how many were won, and how many would have been if each
/// had gone as the average Duel of its round: what is met late isn't blamed
/// for being met late.
#[derive(Debug, Default, Clone, Copy, PartialEq, Serialize)]
pub struct Tally {
    pub n: u32,
    pub won: u32,
    pub exp: f64,
}

impl Tally {
    fn add(&mut self, won: bool, exp: f64) {
        self.n += 1;
        self.won += u32::from(won);
        self.exp += exp;
    }
}

#[derive(Debug, Default, Serialize)]
pub struct Options {
    pub versions: Vec<String>,
    pub characters: Vec<String>,
    pub challenges: Vec<u32>,
}

#[derive(Debug, Default, Serialize)]
pub struct Totals {
    pub runs: u32,
    pub won: u32,
    pub lost: u32,
    pub abandoned: u32,
    pub open: u32,
    pub players: usize,
    pub duels: Tally,
    pub first: Tally,
    pub second: Tally,
    pub turns: f64,
    pub minutes: f64,
    /// Lost Duels, those counted unfair, and how many show each sign.
    pub losses: u32,
    pub unfair: u32,
    pub signs: BTreeMap<Sign, u32>,
    /// Lost Duels by how they were lost (`LifePoints`, `DeckOut`, ...).
    pub reasons: BTreeMap<String, u32>,
}

#[derive(Debug, Default, Serialize)]
pub struct Round {
    pub round: u32,
    /// Runs that got to it, and how those that ended there did.
    pub reached: u32,
    pub cleared: u32,
    pub lost: u32,
    pub abandoned: u32,
    pub duels: Tally,
    /// Averages, as its Duels began and ended.
    pub lp: [f64; 2],
}

#[derive(Debug, Serialize)]
pub struct Ending {
    pub duel_id: String,
    pub run_id: String,
    pub started_at: String,
    pub character: Option<String>,
    pub opponent: String,
    pub round: Option<u32>,
    pub shadow: bool,
    pub turns: u32,
    pub lp: i32,
    pub reason: String,
    pub blow: Option<Blow>,
    pub signs: BTreeSet<Sign>,
    pub unfair: bool,
}

#[derive(Debug, Default, Serialize)]
pub struct Killer {
    pub card: String,
    pub ended: u32,
    pub damage: i64,
}

#[derive(Debug, Default, Serialize)]
pub struct Character {
    pub id: String,
    pub runs: u32,
    pub won: u32,
    pub lost: u32,
    pub abandoned: u32,
    /// Rounds cleared by the runs that ended, on average.
    pub cleared: f64,
    pub duels: Tally,
}

#[derive(Debug, Default, Serialize)]
pub struct Group {
    pub id: String,
    /// Duels at Rank I, II and III.
    pub ranks: [Tally; 3],
    pub any: Tally,
}

#[derive(Debug, Default, Serialize)]
pub struct Pair {
    pub a: String,
    pub b: String,
    pub duels: Tally,
}

/// A sigil or buff.
#[derive(Debug, Default, Serialize)]
pub struct Piece {
    pub id: String,
    /// Times on offer, and taken.
    pub offered: u32,
    pub taken: u32,
    /// Duels with it in force, and with it owned but only a spare.
    pub active: Tally,
    pub spare: Tally,
    /// Finished runs offered it: those that took it, and those that never
    /// did.
    pub took: Tally,
    pub passed: Tally,
}

/// Runs that got to the fourth Duel, with and without something in force
/// as it began.
#[derive(Debug, Default, Serialize)]
pub struct Early {
    pub kind: &'static str,
    pub id: String,
    pub with: Tally,
    pub without: Tally,
}

#[derive(Debug, Default, Serialize)]
pub struct Card {
    pub name: String,
    /// Duels with it in the Deck: in the opening hand, or not.
    pub opening: Tally,
    pub rest: Tally,
    pub seen: u32,
    pub played: u32,
    pub stuck: u32,
    pub damage: i64,
}

#[derive(Debug, Default, Serialize)]
pub struct Opponent {
    pub name: String,
    pub shadow: u32,
    pub duels: Tally,
    pub first: Tally,
    pub second: Tally,
    pub turns: f64,
    /// LP it takes, on average, won or lost.
    pub taken: f64,
    pub unfair: u32,
    pub signs: BTreeMap<Sign, u32>,
    pub rounds: BTreeMap<u32, Tally>,
    /// What does the damage, the most first.
    pub killers: Vec<(String, i64)>,
}

#[derive(Debug, Serialize)]
pub struct RunRow {
    pub run_id: String,
    pub player: String,
    pub started_at: String,
    pub updated_at: String,
    pub version: String,
    pub character: Option<String>,
    pub challenge: u32,
    pub outcome: RunOutcome,
    pub partial: bool,
    pub cleared: u32,
    pub rounds: u32,
    pub lp: i32,
    pub coins: u32,
    pub build: Build,
    pub duels: Vec<RunStep>,
}

#[derive(Debug, Serialize)]
pub struct RunStep {
    pub round: u32,
    pub duel_id: String,
    pub opponent: String,
    pub shadow: bool,
    pub won: bool,
    pub turns: u32,
    pub lp: [i32; 2],
    pub build: Build,
}

#[derive(Debug, Serialize)]
pub struct DuelLine {
    pub duel_id: String,
    pub started_at: String,
    pub player: String,
    pub character: Option<String>,
    pub opponent: String,
    pub round: Option<u32>,
    pub shadow: bool,
    pub won: Option<bool>,
    pub reason: String,
    pub turns: u32,
    pub first: bool,
    pub lp: [i32; 2],
    pub opponent_lp: [i32; 2],
    pub unfair: bool,
    pub signs: BTreeSet<Sign>,
    pub build: Build,
}

#[derive(Debug, Default, Serialize)]
pub struct Report {
    pub mode: String,
    pub options: Options,
    pub totals: Totals,
    pub rounds: Vec<Round>,
    pub endings: Vec<Ending>,
    pub killers: Vec<Killer>,
    pub characters: Vec<Character>,
    pub groups: Vec<Group>,
    pub pairs: Vec<Pair>,
    pub sigils: Vec<Piece>,
    pub buffs: Vec<Piece>,
    pub early: Vec<Early>,
    pub cards: Vec<Card>,
    pub opponents: Vec<Opponent>,
    pub runs: Vec<RunRow>,
    pub duels: Vec<DuelLine>,
}

/// Enough of a player's id to tell two apart.
fn short(player: &str) -> String {
    player.chars().take(8).collect()
}

fn version(app: &duel_core::log::AppInfo) -> &str {
    &app.version
}

/// A version without its commit: `0.1.0@1230461` is `0.1.0`.
fn release(v: &str) -> &str {
    v.split('@').next().unwrap_or(v)
}

fn mean(sum: f64, n: u32) -> f64 {
    if n == 0 { 0.0 } else { sum / f64::from(n) }
}

fn named<T: Default>(m: BTreeMap<String, T>, name: impl Fn(&mut T, String)) -> Vec<T> {
    m.into_iter()
        .map(|(k, mut v)| {
            name(&mut v, k);
            v
        })
        .collect()
}

pub fn report(duels: Vec<Facts>, runs: Vec<RunRecord>, q: &Query) -> Report {
    let mode = q.mode.clone().filter(|m| !m.is_empty()).unwrap_or_else(|| "spirit".into());
    let human = q.who.as_deref() != Some("ai");
    let mut out = Report { mode: mode.clone(), ..Default::default() };

    // What the filters can be set to: everything the mode has.
    let (mut versions, mut characters, mut challenges) = (BTreeSet::new(), BTreeSet::new(), BTreeSet::new());
    let duels: Vec<Facts> = duels.into_iter().filter(|d| d.human == human && (d.mode == mode || !human)).collect();
    let runs: Vec<RunRecord> = runs.into_iter().filter(|r| human && r.mode == mode).collect();
    for (v, c, l) in duels
        .iter()
        .map(|d| (release(&d.version), &d.character, d.challenge))
        .chain(runs.iter().map(|r| (version(&r.app), &r.character, r.challenge)))
    {
        versions.insert(v.to_string());
        characters.extend(c.clone());
        challenges.insert(l);
    }
    out.options = Options { versions: versions.into_iter().rev().collect(), characters: characters.into_iter().collect(), challenges: challenges.into_iter().collect() };

    let set = |s: &Option<String>| s.clone().filter(|s| !s.is_empty());
    let (want_version, want_character, since) = (set(&q.version), set(&q.character), set(&q.since));
    let keep = |v: &str, c: &Option<String>, l: u32, at: &str| {
        want_version.as_deref().is_none_or(|w| w == v)
            && want_character.as_ref().is_none_or(|w| Some(w) == c.as_ref())
            && q.challenge.is_none_or(|w| w == l)
            && since.as_deref().is_none_or(|s| at >= s)
    };
    let mut duels: Vec<Facts> = duels.into_iter().filter(|d| keep(release(&d.version), &d.character, d.challenge, &d.started_at)).collect();
    let mut runs: Vec<RunRecord> = runs.into_iter().filter(|r| keep(version(&r.app), &r.character, r.challenge, &r.started_at)).collect();
    duels.sort_by(|a, b| b.started_at.cmp(&a.started_at));
    runs.sort_by(|a, b| b.updated_at.cmp(&a.updated_at));

    of_duels(&mut out, &duels);
    of_runs(&mut out, &runs);
    let players: BTreeSet<&str> = duels.iter().map(|d| d.player_id.as_str()).chain(runs.iter().map(|r| r.player_id.as_str())).collect();
    out.totals.players = players.len();
    out
}

fn of_duels(out: &mut Report, duels: &[Facts]) {
    // The average Duel of each round.
    let mut base: HashMap<Option<u32>, Tally> = HashMap::new();
    for d in duels {
        if let Some(won) = d.won {
            base.entry(d.round).or_default().add(won, 0.0);
        }
    }
    let t = &mut out.totals;
    let mut rounds: BTreeMap<u32, (Tally, [f64; 2])> = BTreeMap::new();
    let mut characters: BTreeMap<String, Character> = BTreeMap::new();
    let mut groups: BTreeMap<String, Group> = BTreeMap::new();
    let mut pairs: BTreeMap<(String, String), Tally> = BTreeMap::new();
    let mut sigils: BTreeMap<String, Piece> = BTreeMap::new();
    let mut buffs: BTreeMap<String, Piece> = BTreeMap::new();
    let mut cards: BTreeMap<String, Card> = BTreeMap::new();
    let mut opponents: BTreeMap<String, (Opponent, BTreeMap<String, i64>)> = BTreeMap::new();
    let mut killers: BTreeMap<String, Killer> = BTreeMap::new();
    let (mut turns, mut took) = (0.0, 0.0);

    for d in duels {
        if out.duels.len() < LIST {
            out.duels.push(DuelLine {
                duel_id: d.duel_id.clone(),
                started_at: d.started_at.clone(),
                player: short(&d.player_id),
                character: d.character.clone(),
                opponent: d.opponent.clone(),
                round: d.round,
                shadow: d.shadow,
                won: d.won,
                reason: d.reason.clone(),
                turns: d.turns,
                first: d.first,
                lp: d.lp,
                opponent_lp: d.opponent_lp,
                unfair: d.unfair(),
                signs: d.signs.clone(),
                build: d.build.clone(),
            });
        }
        let Some(won) = d.won else { continue };
        let exp = base.get(&d.round).map_or(0.0, |b| f64::from(b.won) / f64::from(b.n));
        t.duels.add(won, exp);
        if d.first { &mut t.first } else { &mut t.second }.add(won, exp);
        turns += f64::from(d.turns);
        took += d.took as f64 / 60_000.0;
        if let Some(r) = d.round {
            let (tally, lp) = rounds.entry(r).or_default();
            tally.add(won, exp);
            lp[0] += f64::from(d.lp[0]);
            lp[1] += f64::from(d.lp[1]);
        }
        if let Some(c) = &d.character {
            characters.entry(c.clone()).or_default().duels.add(won, exp);
        }
        for (id, rank) in &d.build.groups {
            let g = groups.entry(id.clone()).or_default();
            g.any.add(won, exp);
            g.ranks[(*rank as usize).clamp(1, 3) - 1].add(won, exp);
            for (other, _) in d.build.groups.iter().filter(|(o, _)| o > id) {
                pairs.entry((id.clone(), other.clone())).or_default().add(won, exp);
            }
        }
        let once = |ids: &[String]| ids.iter().cloned().collect::<BTreeSet<String>>();
        let active = once(&d.build.sigils);
        for id in once(&d.build.spares).difference(&active) {
            sigils.entry(id.clone()).or_default().spare.add(won, exp);
        }
        for id in active {
            sigils.entry(id).or_default().active.add(won, exp);
        }
        for id in once(&d.build.buffs) {
            buffs.entry(id).or_default().active.add(won, exp);
        }
        for name in &d.deck {
            let c = cards.entry(name.clone()).or_default();
            if d.opening.contains(name) { &mut c.opening } else { &mut c.rest }.add(won, exp);
            c.seen += u32::from(d.seen.contains(name));
            c.played += u32::from(d.played.contains(name));
            c.stuck += u32::from(d.stuck.contains(name));
            c.damage += i64::from(d.dealt.get(name).copied().unwrap_or(0));
        }
        let (o, by) = opponents.entry(d.opponent.clone()).or_default();
        o.duels.add(won, exp);
        if d.first { &mut o.first } else { &mut o.second }.add(won, exp);
        o.shadow += u32::from(d.shadow);
        o.turns += f64::from(d.turns);
        o.taken += f64::from((d.lp[0] - d.lp[1].max(0)).max(0));
        if let Some(r) = d.round {
            o.rounds.entry(r).or_default().add(won, exp);
        }
        for (card, n) in &d.taken {
            *by.entry(card.clone()).or_default() += i64::from(*n);
            killers.entry(card.clone()).or_default().damage += i64::from(*n);
        }
        if won {
            continue;
        }
        t.losses += 1;
        t.unfair += u32::from(d.unfair());
        o.unfair += u32::from(d.unfair());
        *t.reasons.entry(d.reason.clone()).or_default() += 1;
        for s in &d.signs {
            *t.signs.entry(*s).or_default() += 1;
            *o.signs.entry(*s).or_default() += 1;
        }
        if let Some(b) = &d.blow {
            killers.entry(b.card.clone()).or_default().ended += 1;
        }
        if out.endings.len() < LIST {
            out.endings.push(Ending {
                duel_id: d.duel_id.clone(),
                run_id: d.run_id.clone(),
                started_at: d.started_at.clone(),
                character: d.character.clone(),
                opponent: d.opponent.clone(),
                round: d.round,
                shadow: d.shadow,
                turns: d.turns,
                lp: d.lp[0],
                reason: d.reason.clone(),
                blow: d.blow.clone(),
                signs: d.signs.clone(),
                unfair: d.unfair(),
            });
        }
    }
    t.turns = mean(turns, t.duels.n);
    t.minutes = mean(took, t.duels.n);
    out.rounds = rounds
        .into_iter()
        .map(|(round, (duels, lp))| Round { round, duels, lp: lp.map(|x| mean(x, duels.n)), ..Default::default() })
        .collect();
    out.characters = named(characters, |c, id| c.id = id);
    out.groups = named(groups, |g, id| g.id = id);
    out.pairs = pairs.into_iter().map(|((a, b), duels)| Pair { a, b, duels }).collect();
    out.sigils = named(sigils, |s, id| s.id = id);
    out.buffs = named(buffs, |s, id| s.id = id);
    out.cards = named(cards, |c, name| c.name = name);
    out.killers = named(killers, |k, card| k.card = card);
    out.killers.sort_by_key(|k| std::cmp::Reverse((k.ended, k.damage)));
    out.killers.truncate(LIST);
    out.opponents = opponents
        .into_iter()
        .map(|(name, (mut o, by))| {
            o.turns = mean(o.turns, o.duels.n);
            o.taken = mean(o.taken, o.duels.n);
            o.killers = by.into_iter().collect();
            o.killers.sort_by_key(|k| std::cmp::Reverse(k.1));
            o.killers.truncate(5);
            Opponent { name, ..o }
        })
        .collect();
}

/// The entry of `id` in `list`, made if there is none.
fn piece<'a>(list: &'a mut Vec<Piece>, id: &str) -> &'a mut Piece {
    let i = list.iter().position(|p| p.id == id).unwrap_or_else(|| {
        list.push(Piece { id: id.to_string(), ..Default::default() });
        list.len() - 1
    });
    &mut list[i]
}

fn of_runs(out: &mut Report, runs: &[RunRecord]) {
    // Something's runs, by its id: whether it was ever taken, of those
    // offered it.
    let mut early: BTreeMap<(&'static str, String), Tally> = BTreeMap::new();
    let mut reached_early = Tally::default();
    let mut cleared: BTreeMap<String, (f64, u32)> = BTreeMap::new();
    for r in runs {
        let t = &mut out.totals;
        t.runs += 1;
        match r.outcome {
            RunOutcome::Won => t.won += 1,
            RunOutcome::Lost => t.lost += 1,
            RunOutcome::Abandoned => t.abandoned += 1,
            RunOutcome::Open => t.open += 1,
        }
        if let Some(id) = &r.character {
            let i = out.characters.iter().position(|c| c.id == *id).unwrap_or_else(|| {
                out.characters.push(Character { id: id.clone(), ..Default::default() });
                out.characters.len() - 1
            });
            let c = &mut out.characters[i];
            c.runs += 1;
            c.won += u32::from(r.outcome == RunOutcome::Won);
            c.lost += u32::from(r.outcome == RunOutcome::Lost);
            c.abandoned += u32::from(r.outcome == RunOutcome::Abandoned);
            if r.outcome != RunOutcome::Open {
                let e = cleared.entry(id.clone()).or_default();
                e.0 += f64::from(r.cleared);
                e.1 += 1;
            }
        }
        // Rounds: got to, cleared, and where it stopped.
        for round in 0..r.rounds.min(r.cleared + 1) {
            let i = out.rounds.iter().position(|x| x.round == round).unwrap_or_else(|| {
                out.rounds.push(Round { round, ..Default::default() });
                out.rounds.len() - 1
            });
            let x = &mut out.rounds[i];
            x.reached += 1;
            if round < r.cleared {
                x.cleared += 1;
            } else {
                x.lost += u32::from(r.outcome == RunOutcome::Lost);
                x.abandoned += u32::from(r.outcome == RunOutcome::Abandoned);
            }
        }
        let ended = matches!(r.outcome, RunOutcome::Won | RunOutcome::Lost).then_some(r.outcome == RunOutcome::Won);

        let mut on_offer: BTreeMap<(&'static str, &str), bool> = BTreeMap::new();
        for e in &r.events {
            let (kind, options) = match e {
                RunEvent::Shop { sigils, .. } => ("sigil", sigils),
                RunEvent::Cursed { options, .. } => ("sigil", options),
                RunEvent::Buffs { options, .. } => ("buff", options),
                RunEvent::Duel(_) => continue,
            };
            for o in options {
                let p = piece(if kind == "sigil" { &mut out.sigils } else { &mut out.buffs }, &o.id);
                p.offered += 1;
                p.taken += u32::from(o.taken);
                *on_offer.entry((kind, &o.id)).or_default() |= o.taken;
            }
        }
        if let Some(won) = ended {
            for ((kind, id), taken) in on_offer {
                let p = piece(if kind == "sigil" { &mut out.sigils } else { &mut out.buffs }, id);
                if taken { &mut p.took } else { &mut p.passed }.add(won, 0.0);
            }
            let at = r.events.iter().find_map(|e| match e {
                RunEvent::Duel(d) if d.round == EARLY => Some(&d.build),
                _ => None,
            });
            if let Some(b) = at {
                reached_early.add(won, 0.0);
                let has: BTreeSet<(&'static str, String)> = (b.sigils.iter().map(|s| ("sigil", s.clone())))
                    .chain(b.buffs.iter().map(|s| ("buff", s.clone())))
                    .chain(b.groups.iter().map(|(g, _)| ("group", g.clone())))
                    .collect();
                for k in has {
                    early.entry(k).or_default().add(won, 0.0);
                }
            }
        }
        if out.runs.len() < LIST {
            out.runs.push(RunRow {
                run_id: r.run_id.clone(),
                player: short(&r.player_id),
                started_at: r.started_at.clone(),
                updated_at: r.updated_at.clone(),
                version: version(&r.app).to_string(),
                character: r.character.clone(),
                challenge: r.challenge,
                outcome: r.outcome,
                partial: r.partial,
                cleared: r.cleared,
                rounds: r.rounds,
                lp: r.lp,
                coins: r.coins,
                build: r.build.clone(),
                duels: r
                    .events
                    .iter()
                    .filter_map(|e| if let RunEvent::Duel(d) = e { Some(d) } else { None })
                    .map(|d| RunStep {
                        round: d.round,
                        duel_id: d.duel_id.clone(),
                        opponent: d.opponent.clone(),
                        shadow: d.shadow,
                        won: d.won,
                        turns: d.turns,
                        lp: d.lp,
                        build: d.build.clone(),
                    })
                    .collect(),
            });
        }
    }
    for c in &mut out.characters {
        c.cleared = cleared.get(&c.id).map_or(0.0, |(sum, n)| mean(*sum, *n));
    }
    out.rounds.sort_by_key(|r| r.round);
    out.early = early
        .into_iter()
        .map(|((kind, id), with)| Early {
            kind,
            id,
            with,
            without: Tally { n: reached_early.n - with.n, won: reached_early.won - with.won, exp: 0.0 },
        })
        .collect();
}
