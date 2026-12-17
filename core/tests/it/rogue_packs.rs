//! Rogue Mode's pack rules (`packs.json`): ygo-rogue-duelist's pack
//! opening in a run, rarity slots in Story Mode.

use std::collections::BTreeSet;

use duel_core::card::{Rarity, SetKind};
use duel_core::rogue::*;
use duel_core::save::*;
use duel_core::*;
use rand::SeedableRng;
use rand_chacha::ChaCha8Rng;

const DB_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/data/cards/cards.db");
const PACK_DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/data/cards/packs");
const ROGUE_DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/data/rogue");
const BATTLE_OX: CardId = 5053103;

/// The card database with the shop's own packs.
fn db() -> CardDb {
    let mut db = CardDb::load(DB_PATH).unwrap();
    db.load_custom_packs(PACK_DIR).unwrap();
    db
}

fn data() -> RogueData {
    RogueData::load(ROGUE_DIR).unwrap()
}

fn rare(r: Rarity) -> bool {
    !matches!(r, Rarity::Common | Rarity::ShortPrint)
}

#[test]
fn packs_json_sets_upstreams_opening_and_price() {
    let data = data();
    assert_eq!(data.packs.opening, PackOpening::PremiumStarters);
    assert_eq!((data.packs.price, data.packs.size, data.packs.starters), (35, 9, 3));
    // Without the file: free play's slots and the old price.
    let plain = PackRules::default();
    assert_eq!((plain.opening, plain.price), (PackOpening::Slots, PACK_PRICE));
}

#[test]
fn a_run_pack_has_a_premium_card_starters_and_no_repeats() {
    let (db, data) = (db(), data());
    let mut rng = ChaCha8Rng::seed_from_u64(1);
    for set in pack_sets(&db).into_iter().chain(db.sets().iter().filter(|s| s.kind == SetKind::Character && !s.cards.is_empty())) {
        let starters_in_set = set.cards.iter().filter(|c| is_starter(&db, c.0)).count();
        for _ in 0..30 {
            let pack = data.packs.open(&db, &data.shop, set, &mut rng).unwrap();
            let names: BTreeSet<&str> = pack.cards.iter().map(|c| db.get(c.0).unwrap().name.as_str()).collect();
            assert_eq!(names.len(), pack.cards.len(), "{}: a card twice in {:?}", set.code, pack.cards);
            if set.cards.len() >= 9 {
                assert_eq!(pack.cards.len(), 9, "{}", set.code);
            }
            // The premium card last, from the rare list if the set has one.
            let &(last, r) = pack.cards.last().unwrap();
            assert!(set.cards.iter().any(|c| c.0 == last));
            assert!(rare(r) || !set.cards.iter().any(|c| rare(c.1)), "{}: premium {r:?}", set.code);
            if set.kind != SetKind::Character {
                let starters = pack.cards.iter().filter(|c| is_starter(&db, c.0)).count();
                assert!(starters >= starters_in_set.min(3), "{}: {starters} starters in {:?}", set.code, pack.cards);
            }
        }
    }
}

#[test]
fn premium_pack_7_can_give_its_starter_support() {
    let (db, data) = (db(), data());
    let set = db.set("PP7").unwrap();
    assert!(!set.cards.iter().any(|c| c.0 == BATTLE_OX));
    let mut rng = ChaCha8Rng::seed_from_u64(2);
    let got = (0..300).any(|_| data.packs.open(&db, &data.shop, set, &mut rng).unwrap().cards.iter().any(|c| c.0 == BATTLE_OX));
    assert!(got, "Battle Ox never came");
}

#[test]
fn free_play_and_slot_rules_open_by_rarity_slots() {
    let db = db();
    let data = data();
    let set = db.set("LOB").unwrap();
    let slots = PackRules::default();
    let a = slots.open(&db, &data.shop, set, &mut ChaCha8Rng::seed_from_u64(3)).unwrap();
    let b = open_pack(set, &mut ChaCha8Rng::seed_from_u64(3)).unwrap();
    assert_eq!(a, b);
    // Story Mode's shop keeps the slots.
    let mut s = SaveData::new(Mode::Story, 0, StartKind::Scratch, &db, None, 5);
    s.coins = 10_000;
    let pack = s.buy_packs(&db, &[("LOB".to_string(), 1)], 4).unwrap().remove(0);
    assert_eq!(pack, open_pack(set, &mut ChaCha8Rng::seed_from_u64(4)).unwrap());
}

#[test]
fn the_rare_slot_odds_follow_the_premium_draw() {
    let (db, data) = (db(), data());
    let set = db.set("LOB").unwrap();
    let odds = data.packs.rare_odds(&db, set, &data.shop);
    assert!(!odds.is_empty() && odds.iter().all(|(r, _)| rare(*r)), "{odds:?}");
    assert_eq!(PackRules::default().rare_odds(&db, set, &data.shop), set.odds().rare_odds);
}

#[test]
fn dark_crisis_holds_upstreams_three_extra_commons_in_a_run_only() {
    let (db, data) = (db(), data());
    let extra = [28601770, 48675364, 59907935]; // Mist Archfiend, Archfiend General, Cyber Archfiend
    let set = db.set("DCR").unwrap();
    // The database keeps the real list.
    assert!(extra.iter().all(|id| !set.cards.iter().any(|c| c.0 == *id)));
    let run_set = data.packs.run_set(&db, set);
    assert_eq!(run_set.cards.len(), set.cards.len() + 3);
    assert!(extra.iter().all(|id| run_set.cards.contains(&(*id, Rarity::Common))));
    let mut rng = ChaCha8Rng::seed_from_u64(5);
    let mut seen = BTreeSet::new();
    for _ in 0..600 {
        for (id, r) in data.packs.open(&db, &data.shop, set, &mut rng).unwrap().cards {
            if extra.contains(&id) {
                assert_eq!(r, Rarity::Common);
                seen.insert(id);
            }
        }
    }
    assert_eq!(seen.len(), 3, "{seen:?}");
    // Story Mode's packs never hold them.
    let mut rng = ChaCha8Rng::seed_from_u64(5);
    assert!((0..300).all(|_| open_pack(set, &mut rng).unwrap().cards.iter().all(|c| !extra.contains(&c.0))));
}
