//! Fills a new database with made-up runs, to look at the dashboard with
//! something in it. The Duels are real (AI against AI, seat 0 passed off as
//! a person); who plays, the builds and the shops are random.
//!
//!   cargo run --release -p duel_telemetry --example demo -- target/demo.db [runs]
//!
//! Never send any of it to a real server.

use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use duel_core::log::{self, Header, Recorder, RogueInfo, RunOutcome, RunRecord, Seat};
use duel_core::rogue::{Build, Offered, RogueData, RunDuel, RunEvent, RunStats, SigilKind};
use duel_core::{Agent, CardDb, Duel, DuelConfig, RuleAgent};
use duel_telemetry::db;

const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/..");

/// A small random number generator: made-up data needs no better.
struct Rng(u64);
impl Rng {
    fn below(&mut self, n: usize) -> usize {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((self.0 >> 33) as usize) % n.max(1)
    }
    fn some<T: Clone>(&mut self, from: &[T], n: usize) -> Vec<T> {
        let mut left = from.to_vec();
        (0..n.min(left.len())).map(|_| left.swap_remove(self.below(left.len()))).collect()
    }
}

/// `h` hours ago, as logs write it.
fn ago(h: usize) -> String {
    let t = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs() as i64 - h as i64 * 3600;
    // Days to a date (Howard Hinnant's `civil_from_days`).
    let (z, s) = (t.div_euclid(86400) + 719468, t.rem_euclid(86400));
    let era = z.div_euclid(146097);
    let doe = z.rem_euclid(146097);
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let (d, m) = (doy - (153 * mp + 2) / 5 + 1, if mp < 10 { mp + 3 } else { mp - 9 });
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!("{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z", s / 3600, s / 60 % 60, s % 60)
}

fn main() {
    let mut args = std::env::args().skip(1);
    let path = args.next().expect("a path for the new database");
    let runs: usize = args.next().map_or(60, |n| n.parse().expect("how many runs"));
    assert!(!std::path::Path::new(&path).exists(), "{path} is already there: this only fills a new database");
    let out = Mutex::new(db::open(&path).expect("database"));

    let cards = CardDb::load(format!("{ROOT}/assets/data/cards/cards.db")).expect("cards.db");
    let data = [
        RogueData::load_spirit(format!("{ROOT}/assets/data/rogue"), format!("{ROOT}/assets/data/spirit")).expect("spirit data"),
        RogueData::load(format!("{ROOT}/assets/data/rogue")).expect("rogue data"),
    ];
    let rules = format!("{ROOT}/assets/data/ai/basic.json");
    let players: Vec<String> = (0..4).map(|_| log::new_uuid()).collect();
    let next = AtomicUsize::new(0);
    std::thread::scope(|s| {
        for _ in 0..4 {
            s.spawn(|| {
                loop {
                    let i = next.fetch_add(1, Ordering::Relaxed);
                    if i >= runs {
                        break;
                    }
                    let mut rng = Rng((i as u64 + 1).wrapping_mul(0x9e3779b97f4a7c15));
                    // One in four is a Rogue run.
                    let spirit = i % 4 != 3;
                    let data = &data[usize::from(!spirit)];
                    one_run(&mut rng, spirit, data, &cards, &rules, &players[i % 4], (runs - i) * 9, &out);
                }
            });
        }
    });
    println!("{runs} made-up runs in {path}");
}

#[allow(clippy::too_many_arguments)]
fn one_run(rng: &mut Rng, spirit: bool, data: &RogueData, cards: &CardDb, rules: &str, player: &str, hours: usize, out: &Mutex<rusqlite::Connection>) {
    let mode = if spirit { "spirit" } else { "rogue" };
    let id = log::new_uuid();
    let who = data.characters[rng.below(if spirit { 2 } else { data.characters.len() })].id.clone();
    let pool: Vec<String> = data.sigils.iter().filter(|s| s.kind == SigilKind::Sigil).map(|s| s.id.clone()).collect();
    let buffs: Vec<String> = data.sigils.iter().filter(|s| s.kind == SigilKind::Buff).map(|s| s.id.clone()).collect();
    let mut build = Build { slots: spirit.then_some(3), sigils: rng.some(&pool, 1), ..Default::default() };
    let challenge = if spirit { 0 } else { rng.below(4) as u32 };
    let (mut lp, mut cleared, mut events) = (8000, 0, Vec::new());
    let mut outcome = RunOutcome::Won;
    let text = std::fs::read_to_string(rules).unwrap();
    for round in 0..data.rounds() {
        if rng.below(30) == 0 {
            outcome = if rng.below(2) == 0 { RunOutcome::Abandoned } else { RunOutcome::Open };
            break;
        }
        let def = data.round(round);
        let ranks = if spirit { data.group_ranks(&build.sigils) } else { Vec::new() };
        build.groups = ranks.iter().filter(|g| g.rank > 0).map(|g| (g.group.id.clone(), g.rank)).collect();
        // The tier's opponents; the player has one of their Decks, and the
        // weaker opponent the more they have built.
        let decks: Vec<_> = data.opponents.iter().flat_map(|o| o.decks.iter().filter(|d| d.tier == def.tier).map(move |d| (o, d))).collect();
        let (foe, theirs) = decks[rng.below(decks.len().min(12))];
        let (_, mine) = decks[(who.len() * 5 + rng.below(3)) % decks.len()];
        let foe_lp = (3000 - 300 * build.sigils.len() as i32 - 250 * build.groups.len() as i32).max(1000);
        let seed = rng.below(usize::MAX) as u64;
        let cfg = DuelConfig { seed, max_turns: Some(60), first_player: rng.below(2), starting_lp: Some([lp, foe_lp]), ..Default::default() };
        let Ok((mut duel, _)) = Duel::new(cards.clone(), [mine, theirs].map(|d| duel_core::rogue::opponent_deck(cards, d)), cfg) else { continue };
        let started = ago(hours + 8 - round.min(8) as usize);
        let duel_id = log::new_id();
        let mut header = Header::new(&duel, duel_id.clone(), player.to_string(), mode, [Seat::human("You"), Seat::ai(&foe.name, "basic.json", &text)]);
        header.started_at = started.clone();
        header.rogue = Some(RogueInfo {
            round, opponent: foe.name.clone(), run_id: id.clone(), character: Some(who.clone()), challenge, shadow: def.shadow, build: build.clone(), ..Default::default()
        });
        let mut rec = Recorder::in_memory(header);
        let (mut a, mut b) = (RuleAgent::load(rules).unwrap(), RuleAgent::load(rules).unwrap());
        let mut agents: [&mut dyn Agent; 2] = [&mut a, &mut b];
        log::play(&mut duel, &mut agents, Some(&mut rec), 20_000);
        let body = rec.lines().join("\n") + "\n";
        let Ok(log) = db::check(&body) else { continue };
        let won = log.row.winner == Some(0);
        db::upsert(&out.lock().unwrap(), &log, &body, &started).unwrap();
        events.push(RunEvent::Duel(Box::new(RunDuel {
            round, duel_id, opponent: foe.name.clone(), shadow: def.shadow, won, turns: duel.turn, lp: [lp, duel.players[0].lp.max(0)],
            opponent_lp: [foe_lp, duel.players[1].lp.max(0)], coins: 20, deck: 40, build: build.clone(), final_blow: None,
        })));
        if !won {
            outcome = RunOutcome::Lost;
            break;
        }
        cleared += 1;
        lp = (duel.players[0].lp + 3500).min(8000);
        // The shop after it, and a buff after a Shadow Duel.
        let stock = rng.some(&pool, 3);
        let taken = rng.below(4);
        for s in stock.get(taken).filter(|s| !build.sigils.contains(s) && !build.spares.contains(s)) {
            if spirit && build.sigils.len() as u32 >= build.slots.unwrap_or(3) { build.spares.push(s.clone()) } else { build.sigils.push(s.clone()) }
        }
        let offered = |list: Vec<String>, at: usize| list.into_iter().enumerate().map(|(i, id)| Offered { id, taken: i == at }).collect();
        events.push(RunEvent::Shop { round: round + 1, cards: vec![], packs: vec![], sigils: offered(stock, taken), deck: None, rerolled: false });
        if spirit && def.shadow {
            let left: Vec<String> = buffs.iter().filter(|b| !build.buffs.contains(b)).cloned().collect();
            let three = rng.some(&left, 3);
            build.buffs.extend(three.first().cloned());
            build.slots = build.slots.map(|n| (n + 1).min(6));
            events.push(RunEvent::Buffs { round: round + 1, options: offered(three, 0) });
        }
    }
    let run = RunRecord {
        format: 1, run_id: id, player_id: player.to_string(), app: log::AppInfo::current(), mode: mode.into(), started_at: ago(hours + 9), updated_at: ago(hours),
        outcome, partial: false, character: Some(who), loadout: 0, challenge, cleared, rounds: data.rounds(), in_duel: false, lp, coins: 40, build, stats: RunStats::default(), events,
    };
    db::put_run(&out.lock().unwrap(), &run, &ago(hours)).unwrap();
}
