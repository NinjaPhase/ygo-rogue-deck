//! Every Lua scenario in `core/scenarios/`, run on the engine alone (no screen).
//! `cargo run -p duel_ui --features scenario -- scenario core/scenarios` runs the
//! same scripts on the duel screen, with screenshots and an HTML report.

use std::path::{Path, PathBuf};

use duel_core::CardDb;
use duel_core::scenario::{EngineHost, RunOptions, Status, find_scripts, run_file};

const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/..");

#[test]
fn every_scenario_holds() {
    let db = CardDb::load(format!("{ROOT}/assets/data/cards/cards.db")).unwrap();
    let opts = RunOptions { ai_path: Some(PathBuf::from(format!("{ROOT}/assets/data/ai/basic.json"))) };
    let root = Path::new(ROOT);
    let scripts = find_scripts(&root.join("core/scenarios")).unwrap();
    assert!(!scripts.is_empty(), "no scenarios found");
    let mut bad = Vec::new();
    for path in &scripts {
        let report = run_file(&db, path, &mut EngineHost::default(), &opts);
        let shown = path.strip_prefix(root).unwrap_or(path).display().to_string();
        let why = match (&report.failure, &report.meta.known_bug) {
            (Some(f), _) => format!(" ({})", f.message),
            (None, Some(bug)) => format!(" (known bug no longer happens: {bug})"),
            _ => String::new(),
        };
        println!("{:<5} {shown}{why}", report.status.label());
        if report.status.is_bad() {
            bad.push(format!("== {} {shown}\n{}", report.status.label(), report.timeline()));
        }
    }
    assert!(bad.is_empty(), "{} scenario(s) failed:\n\n{}", bad.len(), bad.join("\n"));
}

#[test]
fn scenario_errors_name_the_line_and_the_legal_actions() {
    let db = CardDb::load(format!("{ROOT}/assets/data/cards/cards.db")).unwrap();
    let dir = std::env::temp_dir().join(format!("scenario-test-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("bad.lua");
    std::fs::write(
        &path,
        "scenario { name = 'bad', p0 = { hand = { 'Celtic Guardian' } } }\n\nsummon 'Dark Hole'\n",
    )
    .unwrap();
    let r = run_file(&db, &path, &mut EngineHost::default(), &RunOptions::default());
    assert_eq!(r.status, Status::Fail);
    let f = r.failure.unwrap();
    assert_eq!(f.line, Some(3), "{f:?}");
    assert!(f.message.contains("summon(\"Dark Hole\") is not a legal action"), "{}", f.message);
    assert!(f.legal.iter().any(|l| l == "summon Celtic Guardian"), "{:?}", f.legal);

    // A known bug that doesn't happen is an XPASS.
    std::fs::write(&path, "scenario { name = 'x', known_bug = 'gone' }\nexpect(true)\n").unwrap();
    let r = run_file(&db, &path, &mut EngineHost::default(), &RunOptions::default());
    assert_eq!(r.status, Status::XPass);
    std::fs::write(&path, "scenario { name = 'x', known_bug = 'still' }\nexpect(false, 'nope')\n").unwrap();
    let r = run_file(&db, &path, &mut EngineHost::default(), &RunOptions::default());
    assert_eq!(r.status, Status::XFail);
    assert_eq!(r.failure.unwrap().line, Some(2));

    // Unknown names and bad setups fail at scenario{}.
    std::fs::write(&path, "scenario { p1 = { hand = { 'No Such Card' } } }\n").unwrap();
    let r = run_file(&db, &path, &mut EngineHost::default(), &RunOptions::default());
    assert!(r.failure.unwrap().message.contains("no card is named"));
    std::fs::write(&path, "scenario { p1 = { hand = { 'Dark Magician' } } }\n").unwrap();
    let r = run_file(&db, &path, &mut EngineHost::default(), &RunOptions::default());
    assert!(r.failure.unwrap().message.contains("2 cards are named"));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn setup_lands_on_the_asked_turn_and_phase() {
    use duel_core::Phase;
    use duel_core::scenario::{Setup, build};
    let db = CardDb::load(format!("{ROOT}/assets/data/cards/cards.db")).unwrap();
    for (turn, active, phase) in [(1, 0, Phase::Main1), (2, 0, Phase::Battle), (3, 1, Phase::Main2), (4, 1, Phase::End)] {
        let setup = Setup { turn, active, phase, ..Default::default() };
        let d = build(db.clone(), &setup).unwrap();
        assert_eq!((d.turn, d.turn_player, d.phase), (turn, active, phase));
        assert!(d.players.iter().all(|p| p.hand.is_empty() && p.deck.len() == 10));
    }
    assert!(build(db, &Setup { turn: 1, phase: Phase::Battle, ..Default::default() }).is_err());
}
