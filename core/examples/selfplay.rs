//! AI against AI: bulk data for tuning the AI files (`assets/data/ai/2004.json`).
//!
//! ```text
//! cargo run -p duel_core --release --features upload --example selfplay -- \
//!     [--games 100] [--rules assets/data/ai/2004.json] [--vs assets/data/ai/basic.json] \
//!     [--decks random|rogue|staples] [--seed N] [--out logs/selfplay/<time>] \
//!     [--threads N] [--swap] [--no-log] [--only G] [--no-html] [--upload] [--opponent ID] \
//!     [--sigils ID,ID,...] [--cards ID,ID]
//! ```
//!
//! Seat 0 plays `--rules`, seat 1 `--vs` (the same rules by default); with
//! `--swap` every other duel they change seats, and wins are counted per AI
//! file. With `--decks rogue` seat 1 gets a Rogue Mode opponent's deck
//! (round by round) and seat 0 a random one; `--decks staples` is a random
//! deck with power cards (those `--rules` has a priority for) mixed in.
//! `--opponent ID` (implies `--decks rogue`) plays only that Rogue opponent's
//! decks, each of its tiers in turn, at the LP of a round of that tier.
//! `--sigils` gives both seats those sigils and curses (ids of
//! `sigils.dat`: `dark_orb,frailty,frailty+`).
//! `--cards` puts 3 copies of each of those cards in both Decks: with
//! `--swap`, how much an AI file's way of playing them is worth.
//! Duels run on `--threads` (all cores by default); `--no-log` writes no
//! logs, for speed, and only prints the totals. Each duel is a log in `--out`; at the end it
//! prints totals and writes `summary.html` (and a page per duel). With
//! `--upload` (needs the `upload` feature and the telemetry key, built in or
//! in `DUEL_TELEMETRY_KEY`, and a server in `DUEL_TELEMETRY_URL`) the logs
//! are sent to the telemetry server, as one player made up for the run.

use std::path::{Path, PathBuf};

use duel_core::log::{self, Header, Recorder, Seat};
use duel_core::rogue::{self, RogueData};
use duel_core::{Agent, CardDb, CardId, Duel, DuelConfig, DuelResult, RuleAgent, WinReason};

const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/..");

struct Opts {
    games: usize,
    rules: PathBuf,
    vs: Option<PathBuf>,
    decks: Decks,
    seed: u64,
    out: Option<PathBuf>,
    html: bool,
    upload: bool,
    threads: usize,
    swap: bool,
    log: bool,
    /// Play only this duel of the run (to replay one).
    only: Option<usize>,
    opponent: Option<String>,
    /// Both seats' sigils and curses, by their ids in `sigils.dat`.
    sigils: Vec<String>,
    /// 3 copies of each go in both Decks.
    cards: Vec<CardId>,
}

#[derive(Clone, Copy, PartialEq)]
enum Decks {
    Random,
    Rogue,
    Staples,
}

fn parse() -> Result<Opts, String> {
    let mut o = Opts {
        games: 100,
        rules: PathBuf::from(format!("{ROOT}/assets/data/ai/2004.json")),
        vs: None,
        decks: Decks::Random,
        seed: rand_seed(),
        out: None,
        html: true,
        upload: false,
        threads: std::thread::available_parallelism().map_or(1, |n| n.get()),
        swap: false,
        log: true,
        only: None,
        opponent: None,
        sigils: Vec::new(),
        cards: Vec::new(),
    };
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        let mut val = || args.next().ok_or(format!("{a} needs a value"));
        match a.as_str() {
            "--games" => o.games = val()?.parse().map_err(|e| format!("--games: {e}"))?,
            "--rules" => o.rules = val()?.into(),
            "--vs" => o.vs = Some(val()?.into()),
            "--decks" => {
                o.decks = match val()?.as_str() {
                    "rogue" => Decks::Rogue,
                    "random" => Decks::Random,
                    "staples" => Decks::Staples,
                    other => return Err(format!("--decks: random, rogue or staples, not {other}")),
                }
            }
            "--seed" => o.seed = val()?.parse().map_err(|e| format!("--seed: {e}"))?,
            "--out" => o.out = Some(val()?.into()),
            "--no-html" => o.html = false,
            "--upload" => o.upload = true,
            "--threads" => o.threads = val()?.parse::<usize>().map_err(|e| format!("--threads: {e}"))?.max(1),
            "--swap" => o.swap = true,
            "--no-log" => o.log = false,
            "--opponent" => {
                o.opponent = Some(val()?);
                o.decks = Decks::Rogue;
            }
            "--sigils" => o.sigils = val()?.split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect(),
            "--cards" => {
                o.cards = val()?.split(',').map(|c| c.trim().parse()).collect::<Result<_, _>>().map_err(|e| format!("--cards: {e}"))?;
            }
            "--only" => o.only = Some(val()?.parse().map_err(|e| format!("--only: {e}"))?),
            "-h" | "--help" => return Err(String::new()),
            other => return Err(format!("unknown option {other}")),
        }
    }
    Ok(o)
}

fn rand_seed() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos() as u64).unwrap_or(1)
}

/// An AI file (with its `_extends`), its file name and its merged rules.
fn load_rules(path: &Path) -> Result<(RuleAgent, String, String), String> {
    let agent = RuleAgent::load(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("rules").to_string();
    let text = agent.resolved_json();
    Ok((agent, name, text))
}

fn main() {
    let o = match parse() {
        Ok(o) => o,
        Err(e) => {
            if !e.is_empty() {
                eprintln!("{e}");
            }
            eprintln!("{}", include_str!("selfplay.rs").lines().skip(2).take(10).map(|l| l.trim_start_matches("//! ")).collect::<Vec<_>>().join("\n"));
            std::process::exit(2);
        }
    };
    if let Err(e) = run(o) {
        eprintln!("{e}");
        std::process::exit(1);
    }
}

/// How one duel ended, for the AI that played seat 0 of `--rules`' view.
#[derive(Clone, Copy)]
struct Outcome {
    /// Which AI file won: 0 `--rules`, 1 `--vs`; `None` for a draw.
    winner: Option<usize>,
    turns: u32,
    turn_limit: bool,
}

struct Shared<'a> {
    o: &'a Opts,
    db: &'a CardDb,
    agents: [&'a (RuleAgent, String, String); 2],
    rogue: Option<&'a RogueData>,
    staples: &'a [duel_core::CardId],
    out: &'a Path,
    player_id: &'a str,
}

fn run(o: Opts) -> Result<(), String> {
    let db = CardDb::load(std::env::var("DUEL_CARDS").unwrap_or(format!("{ROOT}/assets/data/cards/cards.db"))).map_err(|e| e.to_string())?;
    let a0 = load_rules(&o.rules)?;
    let a1 = load_rules(o.vs.as_deref().unwrap_or(&o.rules))?;
    let rogue_data =
        if o.decks == Decks::Rogue { Some(RogueData::load(format!("{ROOT}/assets/data/rogue")).map_err(|e| e.to_string())?) } else { None };
    // Power cards: those the AI file has a priority for, in the database.
    let staples: Vec<_> = a0.0.rules.tables.priority.keys().copied().filter(|id| db.get(*id).is_some_and(|c| !c.is_extra_deck())).collect();
    let out = o.out.clone().unwrap_or_else(|| {
        PathBuf::from(format!("{ROOT}/logs/selfplay/{}", log::utc_now().replace([':', '-'], "").replace('T', "-").trim_end_matches('Z')))
    });
    if o.log {
        std::fs::create_dir_all(&out).map_err(|e| format!("{}: {e}", out.display()))?;
        println!("{} games on {} thread(s) -> {}", o.games, o.threads, out.display());
    } else {
        println!("{} games on {} thread(s), no logs", o.games, o.threads);
    }
    // One made-up player for the whole run (the server ties logs to it).
    let player_id = log::new_uuid();
    let shared = Shared { o: &o, db: &db, agents: [&a0, &a1], rogue: rogue_data.as_ref(), staples: &staples, out: &out, player_id: &player_id };

    let started = std::time::Instant::now();
    let next = std::sync::atomic::AtomicUsize::new(0);
    let done = std::sync::atomic::AtomicUsize::new(0);
    let results: Vec<(usize, Outcome)> = std::thread::scope(|s| {
        let workers: Vec<_> = (0..o.threads.min(o.games.max(1)))
            .map(|_| {
                s.spawn(|| {
                    let mut agents = [shared.agents[0].0.clone(), shared.agents[1].0.clone()];
                    let mut mine = Vec::new();
                    loop {
                        let g = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                        if g >= o.games {
                            break;
                        }
                        if o.only.is_some_and(|only| only != g) {
                            continue;
                        }
                        // An engine panic loses only that duel (and says how
                        // to replay it: --seed S --only G).
                        let res = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| play_one(&shared, &mut agents, g)));
                        match res {
                            Ok(Ok(r)) => mine.push((g, r)),
                            Ok(Err(e)) => eprintln!("game {g}: {e}"),
                            Err(_) => {
                                eprintln!("game {g} panicked (replay: --seed {} --only {g})", o.seed);
                                agents = [shared.agents[0].0.clone(), shared.agents[1].0.clone()];
                            }
                        }
                        let n = done.fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1;
                        if o.only.is_none() && (n.is_multiple_of(50) || n == o.games) {
                            println!("  {n}/{} ({:.1}s)", o.games, started.elapsed().as_secs_f64());
                        }
                    }
                    mine
                })
            })
            .collect();
        workers.into_iter().flat_map(|w| w.join().unwrap_or_default()).collect()
    });
    print_tally(&o, [&a0.1, &a1.1], &results, started.elapsed().as_secs_f64());

    if o.log {
        let summary = if o.html {
            let (page, s) = log::write_folder_pages(&out).map_err(|e| e.to_string())?;
            println!("Summary: {}", page.display());
            s
        } else {
            let logs: Vec<_> = log::log_files(&out)
                .iter()
                .map(|f| log::parse(&std::fs::read_to_string(f).unwrap_or_default()))
                .collect();
            log::Summary::of(logs.iter().map(|l| (l.as_slice(), None)))
        };
        print_summary(&summary);
    }

    if o.upload {
        if !o.log {
            return Err("--upload needs logs: drop --no-log".into());
        }
        upload(&out, &player_id)?;
    }
    Ok(())
}

/// A random deck with up to `n` power cards (one each) in place of the
/// first cards.
fn staples_deck(db: &CardDb, staples: &[duel_core::CardId], n: usize, seed: u64) -> Vec<duel_core::CardId> {
    use rand::SeedableRng;
    use rand::seq::SliceRandom;
    let mut rng = rand_chacha::ChaCha8Rng::seed_from_u64(seed ^ 0x5eed);
    let mut picks = staples.to_vec();
    picks.shuffle(&mut rng);
    picks.truncate(n);
    let mut deck: Vec<_> = db.random_deck(40, 3, seed).into_iter().filter(|id| !picks.contains(id)).collect();
    deck.truncate(40 - picks.len());
    deck.extend(picks);
    deck.shuffle(&mut rng);
    deck
}

fn play_one(sh: &Shared, agents: &mut [RuleAgent; 2], g: usize) -> Result<Outcome, String> {
    let (o, db) = (sh.o, sh.db);
    // With --swap, duels come in pairs: the same decks, the AIs in
    // swapped seats.
    let k = if o.swap { g / 2 } else { g };
    let seed = o.seed.wrapping_add(k as u64 * 7919);
    // Which AI file sits in seat 0.
    let flip = o.swap && g % 2 == 1;
    let seat_ai = if flip { [1, 0] } else { [0, 1] };
    let mut decks = match o.decks {
        Decks::Staples => [staples_deck(db, sh.staples, 12, seed), staples_deck(db, sh.staples, 12, seed.wrapping_add(1))],
        _ => [db.random_deck(40, 3, seed), db.random_deck(40, 3, seed.wrapping_add(1))],
    };
    let mut extra = [db.extra_deck_from(db.ids()), db.extra_deck_from(db.ids())];
    let names = [&sh.agents[seat_ai[0]].1, &sh.agents[seat_ai[1]].1];
    let mut seat1 = format!("Seat 1 ({})", names[1]);
    let mut starting_lp = None;
    let mut rogue_info = None;
    if let Some(data) = sh.rogue {
        let rounds = data.rounds.len();
        let (round, o, d) = match &sh.o.opponent {
            // One opponent: each of its decks in turn, in a round of its tier.
            Some(id) => {
                let o = data.opponents.iter().position(|x| &x.id == id).ok_or(format!("no Rogue opponent {id}"))?;
                let d = k % data.opponents[o].decks.len();
                let tier = data.opponents[o].decks[d].tier;
                let round = (0..rounds as u32).find(|&r| data.round(r).tier == tier).unwrap_or(0) + 1;
                (round, o, d)
            }
            None => {
                let round = (k % rounds) as u32 + 1;
                // Each of the decks for the round's tier in turn.
                let pool = data.candidates(data.round(round - 1).tier);
                let (o, d) = pool[(k / rounds) % pool.len()];
                (round, o, d)
            }
        };
        let opp = &data.opponents[o];
        decks[1] = rogue::opponent_deck(db, &opp.decks[d]);
        extra[1] = rogue::opponent_extra(db, &opp.decks[d]);
        starting_lp = Some([duel_core::state::STARTING_LP, data.round(round - 1).lp]);
        seat1 = opp.name.clone();
        rogue_info = Some(log::RogueInfo { round, opponent: opp.name.clone(), ..Default::default() });
    }
    for d in &mut decks {
        let n = d.len().saturating_sub(3 * o.cards.len());
        d.truncate(n);
        d.extend(o.cards.iter().flat_map(|&c| [c; 3]));
    }
    let sigils = [0, 1].map(|_| o.sigils.iter().map(|id| duel_core::SigilCard { id: id.clone(), name: id.clone(), choice: None, carried: 0, place: 0, script: None }).collect::<Vec<_>>());
    let cfg = DuelConfig { seed, first_player: (seed % 2) as usize, max_turns: Some(80), starting_lp, extra, sigils, ..Default::default() };
    let (mut duel, _) = Duel::new(db.clone(), decks, cfg).map_err(|e| e.to_string())?;
    let [x, y] = agents;
    let mut seated: [&mut dyn Agent; 2] = if flip { [y, x] } else { [x, y] };
    if o.log {
        let (t0, t1) = (&sh.agents[seat_ai[0]].2, &sh.agents[seat_ai[1]].2);
        let seats = [Seat::ai(format!("Seat 0 ({})", names[0]), names[0], t0), Seat::ai(seat1, names[1], t1)];
        let mut header = Header::new(&duel, log::new_id(), sh.player_id.to_string(), "selfplay", seats);
        header.rogue = rogue_info;
        let mut rec = Recorder::to_dir(header, sh.out).map_err(|e| e.to_string())?;
        log::play(&mut duel, &mut seated, Some(&mut rec), 20_000);
    } else {
        log::play(&mut duel, &mut seated, None, 20_000);
    }
    let (winner, turn_limit) = match duel.result {
        Some(DuelResult::Win { winner, reason }) => (Some(seat_ai[winner]), reason == WinReason::TurnLimit),
        _ => (None, false),
    };
    Ok(Outcome { winner, turns: duel.turn, turn_limit })
}

/// Wins per AI file, with a 95% interval on the first file's win rate.
fn print_tally(o: &Opts, names: [&String; 2], results: &[(usize, Outcome)], secs: f64) {
    let n = results.len();
    let wins = |i| results.iter().filter(|(_, r)| r.winner == Some(i)).count();
    let (w0, w1) = (wins(0), wins(1));
    let draws = n - w0 - w1;
    let limit = results.iter().filter(|(_, r)| r.turn_limit).count();
    let turns = results.iter().map(|(_, r)| r.turns as f64).sum::<f64>() / n.max(1) as f64;
    let decided = (w0 + w1).max(1) as f64;
    let p = w0 as f64 / decided;
    let half = 1.96 * (p * (1.0 - p) / decided).sqrt();
    let decks = match o.decks {
        Decks::Random => "random",
        Decks::Rogue => "rogue",
        Decks::Staples => "staples",
    };
    let label0 = if names[0] == names[1] { format!("{} (A)", names[0]) } else { names[0].clone() };
    let label1 = if names[0] == names[1] { format!("{} (B)", names[1]) } else { names[1].clone() };
    println!(
        "{label0} vs {label1}, {decks} decks{}: {n} duels in {secs:.1}s\n  {label0} won {w0}, {label1} won {w1}, {draws} draws ({limit} by turn limit), {turns:.1} turns on average\n  {label0} wins {:.1}% of decided duels (95%: {:.1}-{:.1}%)",
        if o.swap { ", seats swapped" } else { "" },
        p * 100.0,
        ((p - half) * 100.0).max(0.0),
        ((p + half) * 100.0).min(100.0),
    );
}

fn print_summary(s: &log::Summary) {
    println!(
        "{} duels: seat 0 won {}, seat 1 won {}, {} draws, {:.1} turns on average",
        s.duels, s.wins[0], s.wins[1], s.draws, s.avg_turns
    );
    let reasons: Vec<_> = s.reasons.iter().map(|(k, v)| format!("{k} {v}")).collect();
    println!("ended by: {}", reasons.join(", "));
    let paths: Vec<_> = s.ai_paths.iter().map(|(k, v)| format!("{k} {v}")).collect();
    println!("{} AI decisions: {}", s.ai_steps, paths.join(", "));
    println!("rules (fired / had actions):");
    for r in &s.rules {
        println!("  #{:<3} {:>6} / {:<6} {}", r.index, r.fired, r.considered, r.rule);
    }
}

#[cfg(feature = "upload")]
fn upload(dir: &Path, player_id: &str) -> Result<(), String> {
    if log::Telemetry::key().is_none() {
        return Err("--upload: no telemetry key (telemetry/keys/telemetry.key when built, or DUEL_TELEMETRY_KEY)".into());
    }
    let mut t = log::Telemetry { player_id: player_id.to_string(), consent: log::CONSENT, ..log::Telemetry::new() };
    let url = t.url().ok_or("--upload: no telemetry server (DUEL_TELEMETRY_URL)")?;
    let (sent, err) = log::upload::Sender { t: &mut t, save_to: None }.send_pending(dir);
    if let Some(e) = err {
        return Err(format!("upload to {url} stopped after {sent}: {e}"));
    }
    println!("uploaded {sent} log(s) to {url} as player {player_id}");
    Ok(())
}

#[cfg(not(feature = "upload"))]
fn upload(_: &Path, _: &str) -> Result<(), String> {
    Err("--upload needs the upload feature: cargo run -p duel_core --features upload --example selfplay".into())
}
