//! ygo-rogue-duelist's shop boosters (`assets/data/cards/packs/*.json`, kind
//! `pack`, `tools/rogue/import_shop_packs.py`) and the shop's singles, as
//! theirs: any card, none at the copy limit, one of them removal.

use std::collections::BTreeSet;

use duel_core::card::{Region, SetKind};
use duel_core::rogue::*;
use duel_core::save::*;
use duel_core::*;

const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/..");

fn db() -> CardDb {
    let mut db = CardDb::load(format!("{ROOT}/assets/data/cards/cards.db")).unwrap();
    db.load_custom_packs(format!("{ROOT}/assets/data/cards/packs")).unwrap();
    db
}

fn data() -> RogueData {
    RogueData::load(format!("{ROOT}/assets/data/rogue")).unwrap()
}

#[test]
fn the_shop_sells_their_boosters() {
    let db = db();
    let sold: BTreeSet<&str> = pack_sets(&db).iter().map(|s| s.code.as_str()).collect();
    for code in ["LOB", "FET", "TPC", "SM", "309", "BC", "DL1", "DL2", "DL5", "PP7", "WC4-23", "DR1", "DB1", "BE2", "EE2", "LEC", "NIGHTMARE-LEGION", "STINKERS"] {
        assert!(sold.contains(code), "{code} is not sold");
    }
    // The Tournament Pack Collection stands in for TP1-TP5, still listed.
    for code in ["TP1", "TP2", "TP3", "TP4", "TP5"] {
        assert!(!sold.contains(code) && db.set(code).is_some(), "{code}");
    }
    // Their Japanese boosters are sold, ours (Vol.1, Booster 1...) aren't.
    assert_eq!(db.set("SM").unwrap().region, Region::Ocg);
    assert!(!sold.contains("VOL1") && !sold.contains("B1"));
    // DB1 was a promo listing of two cards: now the whole pack, its prints'
    // numbers kept.
    let db1 = db.set("DB1").unwrap();
    assert!(db1.kind == SetKind::Pack && db1.cards.len() > 200 && !db1.numbers.is_empty());
    assert!(sold.len() >= 50, "{}", sold.len());
    // The art is supplied separately: checked when it's there.
    let art = std::path::Path::new(ROOT).join("assets/img/packs").is_dir();
    for s in pack_sets(&db).into_iter().filter(|_| art) {
        assert!(std::path::Path::new(&format!("{ROOT}/assets/img/packs/{}", s.pack_image)).is_file(), "{}: no art", s.code);
    }
}

#[test]
fn their_packs_open_nine_cards_with_one_from_the_rare_list() {
    let db = db();
    let set = db.set("SM").unwrap();
    let mut rng = rogue::seeded(3);
    for _ in 0..50 {
        let pack = open_pack(set, &mut rng).unwrap();
        assert_eq!(pack.cards.len(), 9);
        assert!(pack.cards[..8].iter().all(|(_, r)| *r == card::Rarity::Common));
        assert!(pack.cards[8].1 != card::Rarity::Common);
    }
}

#[test]
fn stinkers_is_in_some_shops_only() {
    let db = db();
    let data = data();
    let with = (0..200).filter(|&seed| ShopOffer::roll(&db, &data, &[], seed).pack_sets.iter().any(|c| c == "STINKERS")).count();
    // A quarter of the shops' rotations, then one pack slot of three in a
    // pool of 50-odd: a few percent.
    assert!((1..30).contains(&with), "{with}");
    for seed in 0..60 {
        for g in roll_guidance(&db, &data, &Affinity::neutral(&data, &[]), seed) {
            assert_ne!(g.pack.as_deref(), Some("STINKERS"));
        }
    }
}

#[test]
fn singles_are_any_card_one_of_them_removal() {
    let db = db();
    let data = data();
    assert!(!data.shop.removal.is_empty());
    let mut seen = BTreeSet::new();
    for seed in 0..60 {
        let offer = ShopOffer::roll(&db, &data, &[], seed);
        assert_eq!(offer.cards.len(), SHOP_CARDS);
        let ids: BTreeSet<CardId> = offer.cards.iter().map(|c| c.0).collect();
        assert_eq!(ids.len(), SHOP_CARDS, "seed {seed}: a repeat");
        assert!(data.shop.removal.contains(&offer.cards[SHOP_CARDS - 1].0), "seed {seed}: no removal last");
        seen.extend(ids);
    }
    // Not the same few hundred cards over and over.
    assert!(seen.len() > 450, "{}", seen.len());
}

#[test]
fn singles_skip_cards_held_at_the_copy_limit() {
    let db = db();
    let data = data();
    let mut s = SaveData::new(Mode::Rogue, 0, StartKind::Starter, &db, Some(&data), 5);
    let all = db.ids();
    let removal: BTreeSet<CardId> = data.shop.removal.iter().copied().collect();
    // Everything but 30 cards (removal among them) held three times over.
    let free: Vec<CardId> = all.iter().copied().filter(|id| !removal.contains(id)).take(25).chain(removal.iter().copied().take(5)).collect();
    for id in &all {
        if !free.contains(id) {
            s.trunk.insert(*id, 3);
        }
    }
    let aff = s.affinity(&db, &data).unwrap();
    for seed in 0..20 {
        let offer = ShopOffer::roll_guided(&db, &data, None, &aff, false, seed);
        assert!(offer.cards.iter().all(|c| free.contains(&c.0)), "seed {seed}: a card at its limit");
    }
}
