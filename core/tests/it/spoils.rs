//! Rogue: a won duel's spoils (the card roulette): cards from the beaten
//! Deck, rerollable until accepted (upstream's reward slots).

use duel_core::rogue::*;
use duel_core::save::*;
use duel_core::*;

const DB_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/data/cards/cards.db");
const ROGUE_DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/data/rogue");

fn db() -> CardDb {
    let mut db = CardDb::load(DB_PATH).unwrap();
    db.load_custom_packs(concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/data/cards/packs")).unwrap();
    db
}

fn data() -> RogueData {
    RogueData::load(ROGUE_DIR).unwrap()
}

/// The first Shadow Duel round the run goes on from.
fn boss_round(data: &RogueData) -> u32 {
    (0..data.rounds()).find(|&r| data.round(r).shadow && r + 1 < data.rounds()).expect("a Shadow Duel before the last round")
}

/// A save about to record a duel in `round`, holding `sigils` and `coins`.
fn before_duel(db: &CardDb, data: &RogueData, round: u32, sigils: &[&str], coins: u32) -> SaveData {
    let mut s = SaveData::new(Mode::Rogue, 0, StartKind::Starter, db, Some(data), 5);
    s.coins = coins;
    let run = s.rogue.as_mut().unwrap();
    run.round = round;
    run.stage = Stage::Ready;
    run.sigils = sigils.iter().map(|x| x.to_string()).collect();
    run.refresh_deck_rules(data);
    s
}

/// `s` after winning its duel (seed `seed`).
fn win(s: &mut SaveData, db: &CardDb, data: &RogueData, seed: u64) {
    let st = DuelStats::default();
    let boss = data.round(s.rogue.as_ref().unwrap().round).shadow;
    s.record_rogue_result(true, &scorecard(true, boss, &st), &st, db, data, seed);
}

fn spoils(s: &SaveData) -> &Spoils {
    s.rogue.as_ref().unwrap().spoils.as_ref().expect("spoils on offer")
}

#[test]
fn a_duel_gives_1_card_a_shadow_duel_5_and_travel_satchel_one_more() {
    let db = db();
    let data = data();
    let boss = boss_round(&data);
    for (round, sigils, want) in [
        (0, &[][..], 1),
        (0, &["travel_satchel"][..], 2),
        (boss, &[][..], 5),
        (boss, &["travel_satchel"][..], 6),
    ] {
        let mut s = before_duel(&db, &data, round, sigils, 0);
        let deck = deck_copies(&db, s.rogue.as_ref().unwrap().opponent_list(&data));
        let before: u32 = s.trunk.values().sum();
        win(&mut s, &db, &data, 11);
        let got = spoils(&s);
        assert_eq!(got.cards.len(), want, "round {round} with {sigils:?}");
        assert!(got.cards.iter().all(|c| deck.contains(c)), "from the beaten Deck");
        assert_eq!(got.source, deck);
        // Already in the trunk: quitting on the roulette loses nothing.
        assert_eq!(s.trunk.values().sum::<u32>(), before + want as u32);
    }
}

#[test]
fn no_spoils_after_a_loss_or_the_last_duel() {
    let db = db();
    let data = data();
    let st = DuelStats::default();
    let mut s = before_duel(&db, &data, 0, &[], 0);
    s.record_rogue_result(false, &scorecard(false, false, &st), &st, &db, &data, 3);
    assert!(s.rogue.as_ref().unwrap().spoils.is_none());
    let mut s = before_duel(&db, &data, data.rounds() - 1, &[], 0);
    win(&mut s, &db, &data, 3);
    assert!(s.rogue.as_ref().unwrap().spoils.is_none());
}

#[test]
fn a_reroll_pays_15_and_swaps_the_trunk_copy() {
    let db = db();
    let data = data();
    let mut s = before_duel(&db, &data, boss_round(&data), &[], 0);
    win(&mut s, &db, &data, 5);
    s.coins = 100;
    let old = spoils(&s).cards[2];
    let held = |s: &SaveData, id| s.trunk.get(&id).copied().unwrap_or(0);
    let (old_before, total) = (held(&s, old), s.trunk.values().sum::<u32>());
    // The same draw whenever it is made: reloading the save can't fish.
    let mut again = s.clone();
    let new = s.reroll_spoils(2).unwrap();
    assert_eq!(again.reroll_spoils(2).unwrap(), new);
    assert_eq!(s.coins, 100 - SPOILS_REROLL_PRICE);
    assert_eq!(spoils(&s).cards[2], new);
    assert_eq!(spoils(&s).rerolls, 1);
    assert!(spoils(&s).source.contains(&new));
    assert_eq!(s.trunk.values().sum::<u32>(), total);
    if new != old {
        assert_eq!(held(&s, old), old_before - 1);
    }
    // The next reroll draws on.
    s.reroll_spoils(2).unwrap();
    assert_eq!(spoils(&s).rerolls, 2);
}

#[test]
fn a_reroll_needs_the_price_and_an_open_offer() {
    let db = db();
    let data = data();
    let mut s = before_duel(&db, &data, 0, &[], 0);
    win(&mut s, &db, &data, 5);
    s.coins = SPOILS_REROLL_PRICE - 1;
    let kept = s.clone();
    assert!(matches!(s.reroll_spoils(0), Err(ShopError::NotEnoughCoins { .. })));
    assert_eq!(s, kept, "nothing changes");
    s.coins = 50;
    assert!(matches!(s.reroll_spoils(1), Err(ShopError::SoldOut)), "no such slot");
    s.accept_spoils(&db);
    assert!(s.rogue.as_ref().unwrap().spoils.is_none());
    assert!(matches!(s.reroll_spoils(0), Err(ShopError::SoldOut)));
    assert_eq!(s.coins, 50);
}

#[test]
fn blood_toll_pays_a_reroll_in_lp() {
    let db = db();
    let data = data();
    let mut s = before_duel(&db, &data, 0, &["blood_toll"], 0);
    win(&mut s, &db, &data, 5);
    s.rogue.as_mut().unwrap().lp = 1000;
    s.reroll_spoils(0).unwrap();
    assert_eq!(s.rogue.as_ref().unwrap().lp, 1000 - SPOILS_REROLL_PRICE as i32 * LP_PER_COIN);
    s.rogue.as_mut().unwrap().lp = 150;
    assert!(matches!(s.reroll_spoils(0), Err(ShopError::NotEnoughLp { .. })), "1 LP must be left");
}

#[test]
fn spoils_are_saved_and_older_saves_have_none() {
    let db = db();
    let data = data();
    let mut s = before_duel(&db, &data, 0, &[], 0);
    win(&mut s, &db, &data, 5);
    let back: SaveData = serde_json::from_str(&serde_json::to_string(&s).unwrap()).unwrap();
    assert_eq!(back.rogue.as_ref().unwrap().spoils, s.rogue.as_ref().unwrap().spoils);
    // Saved without spoils: no field at all, as in older saves.
    s.accept_spoils(&db);
    let json = serde_json::to_string(&s).unwrap();
    assert!(!json.contains("spoils"));
    let back: SaveData = serde_json::from_str(&json).unwrap();
    assert!(back.rogue.as_ref().unwrap().spoils.is_none());
}

#[test]
fn the_next_duel_clears_spoils_left_open() {
    let db = db();
    let data = data();
    let mut s = before_duel(&db, &data, 0, &[], 0);
    win(&mut s, &db, &data, 5);
    let cards = spoils(&s).cards.clone();
    s.rogue.as_mut().unwrap().record_duel(false, &DuelStats::default(), &data);
    assert!(s.rogue.as_ref().unwrap().spoils.is_none());
    assert!(cards.iter().all(|c| s.trunk.contains_key(c)), "the cards stay");
}
