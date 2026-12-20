//! Shadow Duel curses: how they are drawn, rolled with a run's bosses, and
//! what each implemented one does in a duel (see docs/rogue/CURSES.md).

use std::sync::OnceLock;

use duel_core::rogue::*;
use duel_core::state::STARTING_LP;
use duel_core::*;
use rand::SeedableRng;
use rand_chacha::ChaCha8Rng;

const DB_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/data/cards/cards.db");
const ROGUE_DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/data/rogue");

const SILVER_FANG: CardId = 90357090; // beast normal L3 1200/800
const CELTIC: CardId = 91152256; // warrior normal L4 1400/1200

fn db() -> CardDb {
    static DB: OnceLock<CardDb> = OnceLock::new();
    DB.get_or_init(|| CardDb::load(DB_PATH).unwrap()).clone()
}

fn data() -> RogueData {
    RogueData::load(ROGUE_DIR).unwrap()
}

fn ids(v: &[&str]) -> Vec<String> {
    v.iter().map(|s| s.to_string()).collect()
}

/// A run between duels at `round` (offers and curses rolled), holding
/// `sigils`.
fn run_at(data: &RogueData, round: u32, sigils: &[&str]) -> RogueRun {
    let mut run = RogueRun::new(data, 3);
    run.stage = Stage::Ready;
    run.round = round;
    run.sigils = ids(sigils);
    run.offers.clear();
    run.normalize(Some(data));
    run
}

/// A Shadow Duel with `curses` on player 0, who goes first; the boss
/// (player 1) starts on `boss_lp`.
fn cursed(curses: &[&str], sigils: &[&str], first: PlayerId) -> (Duel, DuelConfig, [Vec<CardId>; 2]) {
    cursed_at(curses, sigils, first, 0)
}

/// [`cursed`] at Challenge level `level` (amplified from 2).
fn cursed_at(curses: &[&str], sigils: &[&str], first: PlayerId, level: u8) -> (Duel, DuelConfig, [Vec<CardId>; 2]) {
    let data = data();
    let db = db();
    let mut run = run_at(&data, 2, sigils);
    run.challenge = level;
    run.curses = ids(curses);
    run.curse_seed = 42;
    let mut cfg = DuelConfig {
        seed: 1,
        first_player: first,
        starting_lp: Some([STARTING_LP, data.round(2).lp]),
        ..Default::default()
    };
    let mut decks = [vec![SILVER_FANG; 40], vec![CELTIC; 40]];
    apply_curses(&run, &data, &db, 0, &mut cfg, &mut decks);
    let (d, _) = Duel::new(db, decks.clone(), cfg.clone()).unwrap();
    (d, cfg, decks)
}

// --- Drawing ----------------------------------------------------------

#[test]
fn the_data_holds_all_28_curses_in_upstream_order() {
    let data = data();
    let keys: Vec<&str> = data.curses.iter().map(|c| c.id.as_str()).collect();
    assert_eq!(keys.len(), 28);
    assert_eq!(&keys[..3], ["relic_seal", "frailty", "tax"]);
    assert_eq!(keys[27], "ojamagic");
    let not_done: Vec<&str> = data.curses.iter().filter(|c| !c.implemented).map(|c| c.id.as_str()).collect();
    assert!(not_done.is_empty(), "{not_done:?}");
    assert!(data.curse("relic_seal").unwrap().rare && data.curse("time_limit").unwrap().rare);
    assert_eq!(data.junk.len(), 373, "every Stinkers card");
}

#[test]
fn draws_follow_upstreams_rules() {
    let data = data();
    let mut seen = std::collections::BTreeSet::new();
    for seed in 0..2000 {
        let mut rng = ChaCha8Rng::seed_from_u64(seed);
        let out = draw_curses(&data.curses, 3, &[], &mut rng);
        assert_eq!(out.len(), 3);
        for (i, id) in out.iter().enumerate() {
            let def = data.curse(id).unwrap();
            assert!(def.implemented, "{id} is not done yet");
            if def.unique {
                assert!(!out[i + 1..].contains(id), "{id} twice in {out:?}");
            }
            assert!(!def.clashes.iter().any(|c| out.contains(c)), "{id} clashes in {out:?}");
            seen.insert(id.clone());
        }
    }
    assert_eq!(seen.len(), 28, "every curse comes up");

    // Excluded curses never come; the same seed draws the same.
    let all_but_two: Vec<String> =
        data.curses.iter().map(|c| c.id.clone()).filter(|c| c != "frailty" && c != "miller").collect();
    for seed in 0..50 {
        let out = draw_curses(&data.curses, 3, &all_but_two, &mut ChaCha8Rng::seed_from_u64(seed));
        // Miller is unique: once, then Cracked Blade (stackable) fills in.
        assert!(out.iter().filter(|c| *c == "miller").count() <= 1, "{out:?}");
        assert!(out.iter().all(|c| c == "frailty" || c == "miller"));
        assert_eq!(out, draw_curses(&data.curses, 3, &all_but_two, &mut ChaCha8Rng::seed_from_u64(seed)));
    }
    // Only unique curses left, all drawn: nothing more comes.
    let only_miller: Vec<String> = data.curses.iter().map(|c| c.id.clone()).filter(|c| c != "miller").collect();
    assert_eq!(draw_curses(&data.curses, 3, &only_miller, &mut ChaCha8Rng::seed_from_u64(1)), ids(&["miller"]));
}

#[test]
fn rare_curses_come_half_as_often() {
    let data = data();
    let (mut rare, mut common) = (0, 0);
    for seed in 0..20000 {
        match draw_curses(&data.curses, 1, &[], &mut ChaCha8Rng::seed_from_u64(seed))[0].as_str() {
            "time_limit" => rare += 1,
            "frailty" => common += 1,
            _ => {}
        }
    }
    let ratio = rare as f64 / common as f64;
    assert!((0.4..0.6).contains(&ratio), "{rare} vs {common}");
}

#[test]
fn ritual_decks_are_never_dealt_no_specials() {
    let db = db();
    let data = data();
    let ritual: Vec<&OpponentDef> =
        data.opponents.iter().filter(|o| o.decks.iter().any(|d| holds_ritual_spell(&db, d))).collect();
    assert!(!ritual.is_empty(), "some boss decks hold a Ritual Spell");
    // Every roll against a Ritual deck, over many rerolls.
    let mut run = run_at(&data, 8, &[]);
    let mut met = 0;
    for seed in 0..300 {
        run.boss_rerolls = 0;
        run.reroll_boss(&db, &data, &Affinity::none(&data), seed).unwrap();
        if holds_ritual_spell(&db, run.opponent_list(&data)) {
            met += 1;
            assert!(!run.curses.contains(&"no_specials".to_string()), "{:?}", run.curses);
        }
    }
    assert!(met > 0, "met a Ritual deck");
}

// --- The run ----------------------------------------------------------

#[test]
fn bosses_get_one_two_then_three_curses() {
    let db = db();
    let data = data();
    let shadow: Vec<u32> = (0..data.rounds()).filter(|&r| data.round(r).shadow).collect();
    assert_eq!(shadow, [2, 5, 8]);
    let mut run = run_at(&data, 0, &[]);
    for round in 0..data.rounds() - 1 {
        assert_eq!(run.round, round);
        let want = shadow.iter().position(|&r| r == round).map_or(0, |i| i + 1);
        assert_eq!(run.curses.len(), want, "round {round}: {:?}", run.curses);
        assert_eq!(run.curse_seed != 0, want > 0);
        run.finish_duel(true, 0, &db, &data, &Affinity::none(&data), round as u64 + 11);
    }
    // Saved and loaded: the same curses.
    let json = serde_json::to_string(&run).unwrap();
    let back: RogueRun = serde_json::from_str(&json).unwrap();
    assert_eq!(back.curses, run.curses);
}

#[test]
fn a_boss_reroll_draws_new_curses_none_of_the_last() {
    let db = db();
    let data = data();
    for round in [2, 5] {
        let mut run = run_at(&data, round, &[]);
        for seed in 0..40 {
            let old = run.curses.clone();
            run.reroll_boss(&db, &data, &Affinity::none(&data), seed).unwrap();
            assert_eq!(run.curses.len(), old.len());
            assert!(run.curses.iter().all(|c| !old.contains(c)), "{old:?} then {:?}", run.curses);
        }
    }
}

#[test]
fn old_saves_get_curses_and_other_duels_have_none() {
    let data = data();
    // A save from before curses, on a Shadow Duel: rolled on load.
    let mut run = run_at(&data, 5, &[]);
    run.curses.clear();
    let mut json: serde_json::Value = serde_json::to_value(&run).unwrap();
    json.as_object_mut().unwrap().remove("curses");
    json.as_object_mut().unwrap().remove("curse_seed");
    let mut old: RogueRun = serde_json::from_value(json).unwrap();
    assert!(old.curses.is_empty());
    old.normalize(Some(&data));
    assert_eq!(old.curses.len(), 2);
    // Not a Shadow Duel.
    assert!(run_at(&data, 3, &[]).curses.is_empty());
}

// --- In the duel -----------------------------------------------------

#[test]
fn withering_soul_takes_lp_down_to_2000() {
    let (d, _, _) = cursed(&["drain"], &[], 0);
    assert_eq!(d.players[0].lp, 7000);
    assert_eq!(d.players[1].lp, 4500, "the boss keeps theirs");
    let (d, _, _) = cursed(&["drain", "drain", "drain", "drain", "drain", "drain", "drain"], &[], 0);
    assert_eq!(d.players[0].lp, 2000);
    // LP already below the floor stay.
    let data = data();
    let mut run = run_at(&data, 2, &[]);
    run.curses = ids(&["drain"]);
    let mut cfg = DuelConfig { starting_lp: Some([1500, 4500]), ..Default::default() };
    apply_curses(&run, &data, &db(), 0, &mut cfg, &mut Default::default());
    assert_eq!(cfg.starting_lp, Some([1500, 4500]));
}

#[test]
fn junk_shuffles_stinkers_into_your_deck_for_the_duel() {
    let data = data();
    let (d, _, decks) = cursed(&["junk"], &[], 0);
    assert_eq!(decks[0].len(), 45);
    let junk: Vec<CardId> = decks[0][40..].to_vec();
    assert!(junk.iter().all(|c| data.junk.contains(c)));
    let mut uniq = junk.clone();
    uniq.sort();
    uniq.dedup();
    assert_eq!(uniq.len(), 5, "no repeats");
    let held = d.players[0].deck.len() + d.players[0].hand.len();
    assert_eq!(held, 45);
    assert_eq!(decks[1].len(), 40);
    // Two copies: 10.
    let (_, _, decks) = cursed(&["junk", "junk"], &[], 0);
    assert_eq!(decks[0].len(), 50);
}

// --- The rest (ported Dec 2026) -----------------------------------------


