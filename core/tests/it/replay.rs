//! Quick-save: a duel rebuilt from its record matches the original.

use duel_core::ai::Agent;
use duel_core::engine::{DuelRecord, Step};
use duel_core::*;

const DB_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/data/cards/cards.db");
const AI_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/data/ai/basic.json");

/// What a player could see and do.
fn snapshot(d: &Duel) -> String {
    serde_json::to_string(&(&d.players, d.turn, d.turn_player, d.phase, d.result, d.legal_actions())).unwrap()
        + &format!("{:?}", d.prompt())
}

/// Let two AIs play `steps` actions (fewer if the duel ends).
fn play(d: &mut Duel, ai: &mut [RuleAgent; 2], steps: usize) {
    for _ in 0..steps {
        if d.is_over() {
            break;
        }
        let legal = d.legal_actions();
        let a = ai[d.prompt().player].choose(d, &legal);
        d.apply(a).unwrap();
    }
}

#[test]
fn replayed_duels_match_and_continue_alike() {
    let db = CardDb::load(DB_PATH).unwrap();
    for seed in [1u64, 7, 42] {
        let decks = [db.random_deck(40, 3, seed), db.random_deck(40, 3, seed + 100)];
        let cfg = DuelConfig { seed, first_player: (seed % 2) as usize, ..Default::default() };
        let (mut d, _) = Duel::new(db.clone(), decks, cfg).unwrap();
        let mut ai = [RuleAgent::load(AI_PATH).unwrap(), RuleAgent::load(AI_PATH).unwrap()];
        play(&mut d, &mut ai, 40);
        d.set_full_chain(0, true);
        play(&mut d, &mut ai, 40);
        d.set_full_chain(0, false);
        play(&mut d, &mut ai, 20);

        // Through JSON, as in a save file.
        let rec: DuelRecord = serde_json::from_str(&serde_json::to_string(&d.record()).unwrap()).unwrap();
        assert_eq!(rec.steps.iter().filter(|s| matches!(s, Step::FullChain { .. })).count(), 2);
        let (mut r, events) = Duel::replay(db.clone(), &rec).unwrap();
        assert!(matches!(events.first(), Some(Event::DuelStart { .. })));
        assert_eq!(snapshot(&r), snapshot(&d), "seed {seed}");
        assert_eq!(r.record(), d.record());

        // Both go on the same way.
        let mut ai2 = [RuleAgent::load(AI_PATH).unwrap(), RuleAgent::load(AI_PATH).unwrap()];
        for _ in 0..200 {
            if d.is_over() {
                break;
            }
            let legal = d.legal_actions();
            let a = ai[d.prompt().player].choose(&d, &legal);
            let b = ai2[r.prompt().player].choose(&r, &r.legal_actions());
            assert_eq!(a, b);
            assert_eq!(d.apply(a).unwrap(), r.apply(b).unwrap());
        }
        assert_eq!(snapshot(&r), snapshot(&d));
    }
}

#[test]
fn surrender_is_replayed() {
    let db = CardDb::load(DB_PATH).unwrap();
    let decks = [db.random_deck(40, 3, 1), db.random_deck(40, 3, 2)];
    let (mut d, _) = Duel::new(db.clone(), decks, DuelConfig::default()).unwrap();
    d.surrender(0);
    let (r, _) = Duel::replay(db, &d.record()).unwrap();
    assert_eq!(r.result, d.result);
}
