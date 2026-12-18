//! Duel logs: the AI's trace never changes its choice, and the recorder
//! writes what happened.

use duel_core::log::{self, Actor, Header, Line, Recorder, Seat};
use duel_core::{Agent, CardDb, Duel, DuelConfig, RuleAgent};

const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/..");

fn db() -> CardDb {
    CardDb::load(format!("{ROOT}/assets/data/cards/cards.db")).unwrap()
}

fn rules() -> (RuleAgent, String) {
    let text = std::fs::read_to_string(format!("{ROOT}/assets/data/ai/basic.json")).unwrap();
    (RuleAgent::from_json_str(&text).unwrap(), text)
}

fn duel(db: &CardDb, seed: u64) -> Duel {
    let decks = [db.random_deck(40, 3, seed), db.random_deck(40, 3, seed + 1)];
    let extra = [db.extra_deck_from(db.ids()), db.extra_deck_from(db.ids())];
    let cfg = DuelConfig { seed, first_player: (seed % 2) as usize, max_turns: Some(60), extra, ..Default::default() };
    Duel::new(db.clone(), decks, cfg).unwrap().0
}

/// Play `seed`'s duel with both seats on the basic rules, logged in memory.
fn logged(db: &CardDb, seed: u64) -> (Duel, Vec<Line>) {
    let (a, text) = rules();
    logged_with(db, seed, a, &text)
}

fn logged_with(db: &CardDb, seed: u64, mut a: RuleAgent, text: &str) -> (Duel, Vec<Line>) {
    let mut b = a.clone();
    let mut d = duel(db, seed);
    let seats = [Seat::ai("A", "basic.json", text), Seat::ai("B", "basic.json", text)];
    let mut rec = Recorder::in_memory(Header::new(&d, log::new_id(), "test".into(), "selfplay", seats));
    let mut agents: [&mut dyn Agent; 2] = [&mut a, &mut b];
    log::play(&mut d, &mut agents, Some(&mut rec), 20_000);
    let lines = rec.lines().iter().map(|l| serde_json::from_str(l).unwrap()).collect();
    (d, lines)
}

#[test]
fn tracing_never_changes_the_choice() {
    let db = db();
    let (agent, _) = rules();
    let mut decisions = 0;
    for seed in 0..40 {
        let mut d = duel(&db, seed);
        let mut steps = 0;
        while !d.is_over() && steps < 20_000 {
            let legal = d.legal_actions();
            let plain = agent.decide(&d, &legal, None);
            let mut trace = log::Decision::default();
            let traced = agent.decide(&d, &legal, Some(&mut trace));
            assert_eq!(plain, traced, "seed {seed} step {steps}: the trace changed the choice");
            assert!(!trace.path.is_empty());
            d.apply(plain).unwrap();
            steps += 1;
            decisions += 1;
        }
    }
    assert!(decisions > 1000, "only {decisions} decisions");
}

#[test]
fn a_log_has_header_steps_and_result() {
    let db = db();
    let (d, lines) = logged(&db, 7);
    assert!(d.is_over());
    let Line::Header(h) = &lines[0] else { panic!("first line is not the header") };
    assert_eq!(h.mode, "selfplay");
    assert_eq!(h.decks[0].main.len(), 40);
    let Line::Result(r) = lines.last().unwrap() else { panic!("last line is not the result") };
    let steps: Vec<_> = lines.iter().filter_map(|l| if let Line::Step(s) = l { Some(s) } else { None }).collect();
    assert_eq!(r.steps as usize, steps.len());
    assert_eq!(r.lp, [d.players[0].lp, d.players[1].lp]);
    for (i, s) in steps.iter().enumerate() {
        assert_eq!(s.n as usize, i);
        assert_eq!(s.actor, Actor::Ai);
        assert!(s.decision.is_some(), "step {i} has no decision");
        assert_eq!(s.legal.get(s.chosen.unwrap()), Some(&s.action), "step {i}: chosen is not the action");
        // Each step starts where the previous one ended.
        if i > 0 {
            assert_eq!(steps[i - 1].after, s.before, "step {i} does not start where {} ended", i - 1);
        }
    }
    // Round trip.
    for l in &lines {
        let again: Line = serde_json::from_str(&serde_json::to_string(l).unwrap()).unwrap();
        assert_eq!(&again, l);
    }
}

#[test]
fn snapshots_show_summons_and_damage() {
    let db = db();
    let mut summoned = false;
    let mut damaged = false;
    for seed in 0..10 {
        let (_, lines) = logged(&db, seed);
        for l in &lines {
            let Line::Step(s) = l else { continue };
            let p = s.player;
            if s.action.starts_with("summon ") && s.events.iter().any(|e| e.starts_with("Summon")) {
                let name = s.action.trim_start_matches("summon ").split(" tributing").next().unwrap();
                if s.action.matches(name).count() > 1 {
                    continue; // a copy of it was tributed
                }
                // On the field, or already in the GY (Nuvia the Wicked
                // destroys itself when Normal Summoned).
                let placed = |snap: &log::Snapshot| {
                    let pl = &snap.players[p];
                    pl.monsters.iter().flatten().filter(|m| m.card == name).count()
                        + pl.grave.iter().filter(|g| *g == name).count()
                };
                assert_eq!(placed(&s.after), placed(&s.before) + 1, "{}: no new {name} on the field", s.action);
                assert!(s.before.players[p].hand.iter().any(|h| h == name));
                summoned = true;
            }
            for q in 0..2 {
                let lost = s.before.players[q].lp - s.after.players[q].lp;
                if lost > 0 {
                    assert!(s.events.iter().any(|e| e.starts_with("LpChanged") || e.starts_with("Damage")), "{}: LP fell with no event", s.action);
                    damaged = true;
                }
            }
        }
    }
    assert!(summoned && damaged);
}

#[test]
fn traces_name_the_condition_that_ruled_an_action_out() {
    let db = db();
    // A rule-only AI (no executor), so its summon rule is what decides.
    let text = r#"{"rules":[
        {"action":"normal_summon","when":["beats_opponent_strongest"],"pick":"highest_atk"},
        {"action":"attack","when":["wins_battle"],"pick":"best_attack"}]}"#;
    let mut seen = None;
    for seed in 0..10 {
        let (_, lines) = logged_with(&db, seed, RuleAgent::from_json_str(text).unwrap(), text);
        for l in &lines {
            let Line::Step(s) = l else { continue };
            let Some(d) = &s.decision else { continue };
            for r in &d.rules {
                if let Some(rej) = r.rejected.iter().find(|x| x.cond == "beats_opponent_strongest") {
                    seen = Some(rej.clone());
                }
            }
        }
    }
    let rej = seen.expect("no summon was ruled out by beats_opponent_strongest");
    assert!(rej.why.starts_with("ATK ") && rej.why.contains("their strongest"), "{rej:?}");
}

#[test]
fn a_resumed_duel_appends_to_its_file() {
    let db = db();
    let dir = std::env::temp_dir().join(format!("duel-log-test-{}", log::new_id()));
    let d = duel(&db, 3);
    let id = log::new_id();
    let header = || Header::new(&d, id.clone(), "p".into(), "free", [Seat::human("You"), Seat::ai("AI", "basic.json", "{}")]);
    let path = {
        let mut rec = Recorder::to_dir(header(), &dir).unwrap();
        let mut d2 = d.clone();
        let a = d2.legal_actions()[0].clone();
        let p = rec.before(&d2, &a, Actor::Human, None);
        let ev = d2.apply(a).unwrap();
        rec.after(p, &d2, &ev);
        rec.path().unwrap().to_path_buf()
    };
    let rec = Recorder::to_dir(header(), &dir).unwrap();
    drop(rec);
    let lines = log::parse(&std::fs::read_to_string(&path).unwrap());
    let headers: Vec<_> = lines.iter().filter_map(|l| if let Line::Header(h) = l { Some(h.segment) } else { None }).collect();
    assert_eq!(headers, [0, 1]);
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn executor_decisions_say_why() {
    let db = db();
    let (_, lines) = logged(&db, 3);
    let notes: Vec<String> = lines
        .iter()
        .filter_map(|l| if let Line::Step(s) = l { s.decision.clone() } else { None })
        .filter(|d| d.path == "executor")
        .map(|d| d.note.expect("an executor decision has a note"))
        .collect();
    assert!(notes.iter().any(|n| n.starts_with("summon") || n.starts_with("set")), "{notes:?}");
    assert!(notes.iter().any(|n| n.contains("ATK") || n.contains("direct")), "{notes:?}");
}

/// Great Phantom Thief's card name to declare: thousands of options. The
/// AI's trace and the log describe them all from one list of labels
/// (listing the labels per option took seconds a declaration on the Deck).
#[test]
fn a_card_name_declaration_is_described_from_one_list() {
    use crate::effect_helpers::{declaring, duel as duel_holding, to_battle, up};
    use duel_core::log::describe::{describe_action, describe_actions};
    use duel_core::{Action, AttackTarget};
    const GREAT_PHANTOM_THIEF: duel_core::CardId = 10809984;
    let mut d = duel_holding(&[]);
    up(&mut d, 0, 0, GREAT_PHANTOM_THIEF);
    to_battle(&mut d);
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Direct }).unwrap();
    while !declaring(&d) {
        d.apply(Action::Pass).unwrap();
    }
    let legal = d.legal_actions();
    assert!(legal.len() > 1000, "every card name: {}", legal.len());
    let all = describe_actions(&d, &legal);
    let one_by_one: Vec<String> = legal.iter().take(20).map(|a| describe_action(&d, a)).collect();
    assert_eq!(all[..20], one_by_one[..]);
    assert!(all.iter().any(|s| s == "declare Dark Magician"), "{:?}", &all[..5]);
    let (mut ai, _) = rules();
    let start = std::time::Instant::now();
    let (_, why) = ai.choose_traced(&d, &legal);
    assert_eq!(why.unwrap().options.len(), legal.len());
    assert!(start.elapsed() < std::time::Duration::from_secs(1), "{:?}", start.elapsed());
}
