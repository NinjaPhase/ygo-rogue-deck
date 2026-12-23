//! Challenge levels (docs/rogue/CHALLENGE_LEVELS.md): the profile's unlocks and
//! each level's modifiers.

use std::sync::OnceLock;

use duel_core::rogue::*;
use duel_core::state::STARTING_LP;
use duel_core::*;

const DB_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/data/cards/cards.db");
const ROGUE_DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/data/rogue");

const SILVER_FANG: CardId = 90357090; // beast normal
const CELTIC: CardId = 91152256; // warrior normal
const BLUE_EYES: CardId = 89631139; // dragon normal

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

/// A run between duels at `round` and Challenge `level`, holding `sigils`.
fn run_at(data: &RogueData, round: u32, level: u8, sigils: &[&str]) -> RogueRun {
    let mut run = RogueRun::new(data, 3);
    run.stage = Stage::Ready;
    run.round = round;
    run.challenge = level;
    run.sigils = ids(sigils);
    run.offers.clear();
    run.normalize(Some(data));
    run
}

fn first_playable(data: &RogueData) -> String {
    data.characters.iter().find(|c| c.playable()).expect("a playable duelist").id.clone()
}

// --- Profile -----------------------------------------------------------

#[test]
fn each_duelist_unlocks_the_level_above_their_best() {
    let mut p = Profile::default();
    assert_eq!(p.highest("yugi"), None);
    assert_eq!(p.unlocked("yugi"), 0);
    assert_eq!(p.award("yugi", 0), Some(1));
    assert_eq!(p.unlocked("yugi"), 1);
    assert_eq!(p.unlocked("kaiba"), 0, "others are unchanged");
    assert_eq!(p.award("yugi", 0), None, "nothing new");
    assert_eq!(p.award("yugi", 3), Some(4));
    assert_eq!(p.highest("yugi"), Some(3));
    // A lower level never lowers the best.
    assert_eq!(p.award("yugi", 1), None);
    assert_eq!(p.highest("yugi"), Some(3));
    p.award("yugi", CHALLENGE_TOP);
    assert_eq!(p.unlocked("yugi"), CHALLENGE_TOP, "no level past the top");
}

#[test]
fn three_duelists_beating_a_level_unlock_the_next_for_everyone() {
    let mut p = Profile::default();
    p.award("a", 2);
    p.award("b", 2);
    assert_eq!(p.shared_start(), 0);
    assert_eq!(p.unlocked("d"), 0);
    p.award("c", 3);
    assert_eq!(p.shared_start(), 3, "3 duelists have beaten Lv. 2");
    assert_eq!(p.unlocked("d"), 3);
    assert_eq!(p.unlocked("c"), 4, "their own is higher");
    // Never past Lv. 5.
    for who in ["a", "b", "c"] {
        p.award(who, CHALLENGE_TOP);
    }
    assert_eq!(p.shared_start(), SHARED_CAP);
    assert_eq!(p.unlocked("d"), 5);
}

#[test]
fn the_profile_round_trips_and_defaults() {
    let p: Profile = serde_json::from_str("{}").unwrap();
    assert_eq!(p, Profile::default());
    let mut p = Profile::default();
    p.award("yugi", 2);
    let back: Profile = serde_json::from_str(&serde_json::to_string(&p).unwrap()).unwrap();
    assert_eq!(back, p);
}

#[test]
fn the_profile_is_kept_beside_the_saves() {
    let dir = std::env::temp_dir().join(format!("duel_challenge_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let store = SaveStore::new(&dir);
    assert_eq!(store.load_profile().unwrap(), Profile::default());
    let mut p = Profile::default();
    p.award("yugi", 1);
    store.save_profile(&p).unwrap();
    assert_eq!(store.load_profile().unwrap(), p);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn modifiers_add_up_by_level() {
    assert!(challenge_modifiers(0).is_empty());
    let m = challenge_modifiers(3);
    assert_eq!(m.iter().map(|(l, _)| *l).collect::<Vec<_>>(), [1, 2, 3]);
    assert_eq!(m[0].1, "All enemies start with 8000 LP");
    assert_eq!(challenge_modifiers(99).len(), 6);
}

#[test]
fn an_old_run_is_level_0() {
    let data = data();
    let run = RogueRun::new(&data, 1);
    let mut json = serde_json::to_value(&run).unwrap();
    let obj = json.as_object_mut().unwrap();
    obj.remove("challenge");
    obj.remove("persistent_curses");
    obj.remove("path_curses");
    let back: RogueRun = serde_json::from_value(json).unwrap();
    assert_eq!(back.challenge, 0);
    assert!(back.persistent_curses.is_empty() && back.path_curses.is_empty());
}

// --- Levels 1, 3 and 4 -------------------------------------------------

#[test]
fn level_1_opponents_start_with_8000_lp() {
    let data = data();
    let low = run_at(&data, 0, 0, &[]);
    assert_eq!(low.duel_lp(&data)[1], data.round(0).lp);
    let run = run_at(&data, 0, 1, &[]);
    assert_eq!(run.enemy_lp(&data), 8000);
    assert_eq!(run.duel_lp(&data)[1], 8000);
    // Broken Seal still takes its share.
    let run = run_at(&data, 0, 1, &["broken_seal"]);
    assert!(run.duel_lp(&data)[1] < 8000);
}

#[test]
fn level_3_takes_a_quarter_of_the_coins_last() {
    let data = data();
    let mut st = DuelStats::default();
    st.turn = 5;
    st.my_lp = Some(8000);
    let total = |level: u8, sigils: &[&str]| {
        let run = run_at(&data, 1, level, sigils);
        let mut score = scorecard(true, false, &st);
        run.sigil_coins_with(&data, true, &st, &Holdings::default(), &mut score);
        score
    };
    let base = total(2, &[]).total;
    assert!(base > 0);
    let cut = total(3, &[]);
    assert_eq!(cut.total, base * 3 / 4);
    let line = cut.lines.last().unwrap();
    assert_eq!(line.label, "Challenge level penalty");
    assert_eq!(line.coins, (base * 3 / 4) as i32 - base as i32);
    // After Glass Shard's tripling.
    let shard = total(2, &["glass_shard"]).total;
    assert_eq!(total(3, &["glass_shard"]).total, shard * 3 / 4);
    // A loss pays nothing to cut.
    let run = run_at(&data, 1, 3, &[]);
    let mut score = scorecard(false, false, &st);
    run.sigil_coins_with(&data, false, &st, &Holdings::default(), &mut score);
    assert!(score.lines.iter().all(|l| l.label != "Challenge level penalty"));
}

#[test]
fn level_4_starts_at_4000_lp_and_heals_no_higher() {
    let data = data();
    let mut run = RogueRun::new(&data, 1);
    run.set_challenge(&data, 4, 1);
    assert_eq!(run.lp, 4000);
    let mut run = RogueRun::new(&data, 1);
    run.set_challenge(&data, 3, 1);
    assert_eq!(run.lp, STARTING_LP);

    let mut run = run_at(&data, 1, 4, &[]);
    run.lp = 3500;
    assert_eq!(run.heal_cap(&data), 4000);
    run.heal_after_win(&data, true, 0, &DuelStats::default());
    assert_eq!(run.lp, 4000, "the boss's 2000, up to 4000");
    let run = run_at(&data, 1, 4, &["diamond_ankh"]);
    assert!(run.heal_cap(&data) > 4000, "Diamond Ankh still raises it");
}

#[test]
fn the_level_is_set_with_the_duelist() {
    let data = data();
    let mut save = SaveData::new(Mode::Rogue, 0, StartKind::Scratch, &db(), Some(&data), 1);
    let who = first_playable(&data);
    save.choose_character_at(&data, &Profile::default(), &who, 0, 4, 9).unwrap();
    let run = save.rogue.as_ref().unwrap();
    assert_eq!(run.challenge, 4);
    assert_eq!(run.lp, 4000);
    assert!(save.choose_character_at(&data, &Profile::default(), &who, 0, 2, 9).is_err(), "only while choosing");
}

// --- Level 2: amplified curses -------------------------------------------

#[test]
fn level_2_curse_texts_and_uniqueness() {
    let data = data();
    let tax = data.curse("tax").unwrap();
    assert!(tax.at(1).text.contains("200"));
    assert!(tax.at(2).text.contains("500"));
    assert!(!data.curse("no_recovery").unwrap().at(0).unique);
    assert!(data.curse("no_recovery").unwrap().at(2).unique);
}

// --- Level 5 -------------------------------------------------------------

fn deck_of(id: CardId) -> OpponentDeck {
    OpponentDeck {
        tier: 0,
        name: None,
        main: vec![DeckEntry { id, count: 20, name: String::new() }, DeckEntry { id: CELTIC, count: 3, name: String::new() }],
        extra: Vec::new(),
        pending: Vec::new(),
        ready: true,
    }
}

#[test]
fn level_5_opponents_get_their_types_sigil() {
    let data = data();
    let db = db();
    let s = opponent_sigil(&db, &data, &deck_of(BLUE_EYES)).unwrap();
    assert_eq!(s.id, "dragon_crest");
    assert_eq!(opponent_sigil(&db, &data, &deck_of(SILVER_FANG)).unwrap().id, "beast_fang");
    let empty = OpponentDeck { main: Vec::new(), ..deck_of(BLUE_EYES) };
    assert_eq!(opponent_sigil(&db, &data, &empty).unwrap().id, "demonic_sword");
    let b = opponent_version(s);
    assert_eq!((b.races.clone(), b.atk, b.def), (vec!["dragon".to_string()], 300, 0), "300 ATK only, not 400/400");
}

/// The opponent's side of a level's duel against `deck` of the monster `id`.
fn against(id: CardId, level: u8) -> Vec<duel_core::engine::SigilCard> {
    let mut data = data();
    let db = db();
    let mut run = RogueRun::new(&data, 3);
    run.stage = Stage::Ready;
    run.offers.clear();
    run.normalize(Some(&data));
    run.challenge = level;
    let foe = run.opponent(&data).id.clone();
    for d in &mut data.opponents.iter_mut().find(|o| o.id == foe).unwrap().decks {
        d.main = deck_of(id).main;
        d.extra.clear();
    }
    let mut cfg = DuelConfig::default();
    apply_challenge(&run, &data, &db, 0, &mut cfg);
    assert!(cfg.sigils[0].is_empty());
    cfg.sigils[1].clone()
}

#[test]
fn the_level_5_sigil_is_in_the_duel_on_the_opponents_side() {
    assert!(against(BLUE_EYES, 4).is_empty(), "from level 5");
    // Each sigil an opponent can have, on a monster of its Type: the ATK
    // shown on the path, no DEF.
    let (db, data) = (db(), data());
    let db = &db;
    for (monster, sigil) in [(BLUE_EYES, "dragon_crest"), (SILVER_FANG, "beast_fang"), (CELTIC, "warrior_blade"), (46986414, "magician_staff")] {
        let theirs = against(monster, 5);
        assert_eq!(theirs.len(), 1, "{sigil}");
        assert_eq!(theirs[0].name, data.sigil(sigil).unwrap().name);
        let cfg = DuelConfig { sigils: [Vec::new(), theirs], ..Default::default() };
        let deck = vec![SILVER_FANG; 40];
        let (mut d, _) = Duel::new(db.clone(), [deck.clone(), deck], cfg).unwrap();
        crate::common::place(&mut d, 0, 0, monster, Position::FaceUpAttack);
        crate::common::place(&mut d, 1, 0, monster, Position::FaceUpAttack);
        let c = db.get(monster).unwrap();
        let atk = opponent_version(data.sigil(sigil).unwrap()).atk;
        assert_eq!(atk, 300);
        assert_eq!(crate::common::stats(&d, 1, 0), (c.atk + atk, c.def), "{sigil}");
        assert_eq!(crate::common::stats(&d, 0, 0), (c.atk, c.def), "{sigil}");
    }
}

#[test]
fn every_opponents_sigil_gives_what_the_path_says() {
    let (db, data) = (db(), data());
    // Each Type's, from a deck of monsters of that Type.
    let mut seen = std::collections::HashSet::new();
    for id in db.ids() {
        let Some(c) = db.get(id).filter(|c| c.is_monster() && !c.unimplemented) else { continue };
        if !seen.insert(c.race.clone()) {
            continue;
        }
        let s = opponent_sigil(&db, &data, &OpponentDeck { main: vec![DeckEntry { id, count: 3, name: String::new() }], ..deck_of(id) }).unwrap();
        let key = duel_core::script::file::opponents_key(&s.id);
        let own = if db.sigil_scripted(&key) { key } else { s.id.clone() };
        assert!(db.sigil_scripted(&own), "{own}");
        let card = duel_core::engine::SigilCard { id: own.clone(), name: s.name.clone(), choice: None, carried: 0, place: 0, script: None };
        let cfg = DuelConfig { sigils: [Vec::new(), vec![card]], ..Default::default() };
        let deck = vec![SILVER_FANG; 40];
        let (mut d, _) = Duel::new(db.clone(), [deck.clone(), deck], cfg).unwrap();
        crate::common::place(&mut d, 1, 0, SILVER_FANG, Position::FaceUpAttack);
        crate::common::place(&mut d, 1, 1, id, Position::FaceUpAttack);
        let (a, b) = (crate::common::stats(&d, 1, 1), opponent_version(s));
        let mut plain = d.clone();
        plain.players[1].sigils.clear();
        let base = crate::common::stats(&plain, 1, 1);
        assert_eq!((a.0 - base.0, a.1 - base.1), (b.atk, 0), "{own} on {}", c.name);
    }
    assert!(seen.len() > 15);
}

// --- Level 6 -------------------------------------------------------------

#[test]
fn level_6_curses_persist_and_each_boss_adds_one() {
    let data = data();
    let db = db();
    let aff = Affinity::none(&data);
    let mut save = SaveData::new(Mode::Rogue, 0, StartKind::Scratch, &db, Some(&data), 5);
    save.choose_character_at(&data, &Profile::default(), &first_playable(&data), 0, 6, 11).unwrap();
    let mut run = save.rogue.unwrap();
    run.stage = Stage::Ready;

    // The opening opponents bring one distinct curse each.
    assert_eq!(run.path_curses.len(), run.offers.len());
    assert!(run.path_curses.iter().all(|c| c.len() == 1));
    let mut all: Vec<&String> = run.path_curses.iter().flatten().collect();
    all.sort();
    all.dedup();
    assert_eq!(all.len(), run.offers.len(), "distinct: {:?}", run.path_curses);

    // The one fought is kept.
    run.offer_guidance(&db, &data, &aff, 4);
    let paths = run.paths(&data);
    let i = paths.len() - 1;
    run.choose_path(&data, i).unwrap();
    let chosen = run.path_curses[paths[i].opponent].clone();
    assert_eq!(run.curses, chosen);
    run.finish_duel(true, 0, &db, &data, &aff, 1);
    assert_eq!(run.persistent_curses, chosen);
    assert!(run.path_curses.is_empty());
    assert!(!data.round(run.round).shadow);
    assert_eq!(run.curses, chosen, "an ordinary duel has them too");
    assert_eq!(run.duel_curses(&data), chosen, "the kept curse acts in an ordinary duel");

    // Until the first Shadow Duel, which adds one.
    while !data.round(run.round).shadow {
        run.finish_duel(true, 0, &db, &data, &aff, run.round as u64 + 2);
    }
    assert_eq!(run.curses.len(), 2);
    assert_eq!(run.curses[..1], chosen[..]);
    assert_eq!(run.new_curses().len(), 1);

    // A boss reroll redraws only the new one.
    let old = run.new_curses().to_vec();
    run.reroll_boss(&db, &data, &aff, 77).unwrap();
    assert_eq!(run.curses[..1], chosen[..]);
    assert_eq!(run.curses.len(), 2);
    assert_ne!(run.new_curses(), &old[..]);

    // Beating the boss keeps it.
    let both = run.curses.clone();
    run.finish_duel(true, 0, &db, &data, &aff, 99);
    assert_eq!(run.persistent_curses, both);
    assert_eq!(run.curses[..2], both[..]);
}

#[test]
fn below_level_6_ordinary_duels_have_no_curses() {
    let data = data();
    let run = run_at(&data, 1, 5, &[]);
    assert!(!data.round(1).shadow);
    assert!(run.curses.is_empty() && run.path_curses.is_empty());
}

#[test]
fn the_profile_remembers_the_sigils_seen() {
    let mut p = Profile::default();
    assert!(!p.has_seen("ember_orb"));
    assert!(p.see("ember_orb"));
    assert!(!p.see("ember_orb"), "seen twice is not new");
    assert!(p.has_seen("ember_orb"));
    let back: Profile = serde_json::from_str(&serde_json::to_string(&p).unwrap()).unwrap();
    assert_eq!(back, p);
    // An empty set isn't written, so old profiles stay as they were.
    assert!(!serde_json::to_string(&Profile::default()).unwrap().contains("seen_sigils"));
}
