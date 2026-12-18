use duel_core::card::{CardKind, CardSet, Rarity, Subtype};
use duel_core::save::*;
use duel_core::*;

const DB_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/data/cards/cards.db");

fn card(id: CardId) -> CardData {
    CardData {
        id,
        name: format!("Test {id}"),
        kind: CardKind::Monster,
        subtypes: vec![Subtype::Normal],
        attribute: None,
        race: None,
        level: 4,
        atk: 1000,
        def: 1000,
        text: String::new(),
        effects: vec![],
        set_code: "vol1".into(),
    }
}

fn db() -> CardDb {
    CardDb::from_cards((1..=30).map(card))
}

fn scratch() -> SaveData {
    SaveData::new(Mode::Story, 0, StartKind::Scratch, &db(), None, 1)
}

#[test]
fn starter_save_has_a_legal_deck() {
    let s = SaveData::new(Mode::Story, 0, StartKind::Starter, &db(), None, 7);
    assert_eq!(s.deck.len(), DECK_MIN);
    assert!(s.deck_ok(&db()), "{:?}", s.deck_problem(&db()));
    assert_eq!(s.coins, StartKind::Starter.coins());
    assert!(s.trunk.is_empty());
}

#[test]
fn starter_from_real_db_is_legal() {
    let db = CardDb::load(DB_PATH).unwrap();
    assert!(!db.ids_in_set(STARTER_SET).is_empty());
    let s = SaveData::new(Mode::Story, 3, StartKind::Starter, &db, None, 42);
    assert!(s.deck_ok(&db), "{:?}", s.deck_problem(&db));
}

#[test]
fn scratch_save_is_empty_and_cannot_duel() {
    let s = scratch();
    assert!(s.deck.is_empty() && s.trunk.is_empty());
    assert_eq!(s.coins, StartKind::Scratch.coins());
    assert!(!s.deck_ok(&db()));
}

#[test]
fn deck_rules() {
    let mut s = scratch();
    assert_eq!(s.add_to_deck(&db(), 1), Err(DeckError::NotInTrunk));
    s.trunk.insert(1, 4);
    for _ in 0..3 {
        s.add_to_deck(&db(), 1).unwrap();
    }
    assert_eq!(s.add_to_deck(&db(), 1), Err(DeckError::TooManyCopies));
    assert_eq!(s.in_trunk(1), 1);
    assert_eq!(s.in_deck(1), 3);

    // Fill to the maximum with other cards.
    for id in 2..=30 {
        s.trunk.insert(id, 3);
    }
    let mut id = 2;
    while s.deck.len() < DECK_MAX {
        if s.add_to_deck(&db(), id).is_err() {
            id += 1;
        }
    }
    assert!(s.deck_ok(&db()));
    assert_eq!(s.add_to_deck(&db(), 30), Err(DeckError::DeckFull));
}

#[test]
fn removing_returns_card_to_trunk() {
    let mut s = scratch();
    s.trunk.insert(5, 1);
    s.add_to_deck(&db(), 5).unwrap();
    assert!(!s.trunk.contains_key(&5), "empty entries are dropped");
    s.remove_from_deck(5).unwrap();
    assert_eq!(s.in_trunk(5), 1);
    assert!(s.deck.is_empty());
    assert_eq!(s.remove_from_deck(5), Err(DeckError::NotInDeck));
}

/// A test set: cards 1..=20 common, 21..=24 short print, 25..=28 rare,
/// 29 super, 30 ultra.
fn set_db() -> CardDb {
    let rarity = |id: CardId| match id {
        1..=20 => Rarity::Common,
        21..=24 => Rarity::ShortPrint,
        25..=28 => Rarity::Rare,
        29 => Rarity::Super,
        _ => Rarity::Ultra,
    };
    db().with_set(CardSet {
        code: "TST".into(),
        name: "Test Set".into(),
        pack_image: "tst.png".into(),
        price: 300,
        pack_size: 9,
        cards: (1..=30).map(|id| (id, rarity(id))).collect(),
        ..Default::default()
    })
}

#[test]
fn buying_packs() {
    let db = set_db();
    let mut s = scratch();
    s.coins = 300 * 3 + 10;
    let packs = s.buy_packs(&db, &[("TST".into(), 2)], 3).unwrap();
    assert_eq!(packs.len(), 2);
    assert_eq!(s.coins, 300 + 10);
    for p in &packs {
        assert_eq!(p.cards.len(), 9);
        // Rare slot last, common slots before it.
        assert!(p.cards[8].1.is_rare_slot());
        assert!(p.cards[..8].iter().all(|(_, r)| !r.is_rare_slot()));
        assert!(p.cards.iter().all(|&(id, _)| (1..=30).contains(&id)));
    }
    assert_eq!(s.trunk.values().sum::<u32>(), 18);

    // All or nothing: two packs cost more than we have.
    let before = s.clone();
    assert!(matches!(
        s.buy_packs(&db, &[("TST".into(), 2)], 4),
        Err(ShopError::NotEnoughCoins { have: 310, need: 600 })
    ));
    assert_eq!(s, before);
    assert!(matches!(s.buy_packs(&db, &[("nope".into(), 1)], 1), Err(ShopError::EmptySet(_))));
    assert!(matches!(s.buy_packs(&db, &[], 1), Err(ShopError::NothingToBuy)));
}

#[test]
fn rare_slot_odds_look_right() {
    let db = set_db();
    let set = db.set("TST").unwrap();
    let mut rng = <rand_chacha::ChaCha8Rng as rand::SeedableRng>::seed_from_u64(1);
    let mut rares = std::collections::HashMap::new();
    let mut short_prints = 0;
    for _ in 0..2000 {
        let p = open_pack(set, &mut rng).unwrap();
        *rares.entry(p.cards[8].1).or_insert(0) += 1;
        short_prints += p.cards.iter().filter(|(_, r)| *r == Rarity::ShortPrint).count();
    }
    // The set has no Secret Rares: those slots fall back to Ultra.
    assert!(rares[&Rarity::Rare] > 1300 && rares[&Rarity::Rare] < 1700, "{rares:?}");
    assert!(rares[&Rarity::Super] > 200, "{rares:?}");
    assert!(rares[&Rarity::Ultra] > 100, "{rares:?}");
    assert!(short_prints > 2000 && short_prints < 3400, "{short_prints}");
}

#[test]
fn fusion_monsters_go_to_the_extra_deck() {
    let fusions = (100..120).map(|id| {
        let mut c = card(id);
        c.subtypes = vec![Subtype::Fusion];
        c
    });
    let db = CardDb::from_cards((1..=30).map(card).chain(fusions));
    let mut s = scratch();
    s.trunk.insert(100, 4);
    for _ in 0..3 {
        s.add_to_deck(&db, 100).unwrap();
    }
    assert_eq!((s.deck.len(), s.extra.clone()), (0, vec![100, 100, 100]));
    assert_eq!(s.add_to_deck(&db, 100), Err(DeckError::TooManyCopies));
    for id in 101..113 {
        s.trunk.insert(id, 1);
        s.add_to_deck(&db, id).unwrap();
    }
    s.trunk.insert(113, 1);
    assert_eq!(s.extra.len(), 15);
    assert_eq!(s.add_to_deck(&db, 113), Err(DeckError::ExtraDeckFull));
    s.remove_from_deck(100).unwrap();
    assert_eq!((s.extra.len(), s.in_trunk(100)), (14, 2));
    assert!(!db.random_deck(60, 3, 1).iter().any(|&id| id >= 100));
}

#[test]
fn real_db_has_lob() {
    let db = CardDb::load(DB_PATH).unwrap();
    let lob = db.set("LOB").expect("LOB imported");
    assert_eq!(lob.cards.len(), 126);
    assert_eq!(lob.pack_size, 9);
    assert!(lob.cards.iter().all(|(id, _)| db.get(*id).is_some()));
    let count = |r| lob.of_rarity(r).count();
    assert_eq!(
        Rarity::ALL.map(count),
        [68, 14, 22, 10, 10, 2],
        "common, short print, rare, super, ultra, secret"
    );
}

#[test]
fn pack_odds_come_from_the_set() {
    let db = CardDb::load(DB_PATH).unwrap();
    let lob = db.set("LOB").unwrap();
    assert!((lob.odds.short_print_chance - 1.0 / 6.0).abs() < 1e-9);
    assert!(lob.odds.rare_odds.contains(&(Rarity::Rare, 75)));
    // A set with its own odds: no Short Prints, every rare slot Super.
    let mut set = set_db().set("TST").unwrap().clone();
    set.odds = PackOdds { short_print_chance: 0.0, rare_odds: vec![(Rarity::Super, 1)] };
    let mut rng = <rand_chacha::ChaCha8Rng as rand::SeedableRng>::seed_from_u64(3);
    for _ in 0..200 {
        let p = open_pack(&set, &mut rng).unwrap();
        assert!(p.cards.iter().all(|(_, r)| *r != Rarity::ShortPrint));
        assert_eq!(p.cards.last().unwrap().1, Rarity::Super);
    }
    // Defaults when a set gives none.
    assert_eq!(PackOdds::default().rare_odds.iter().map(|(_, w)| w).sum::<u32>(), 100);
}

#[test]
fn duel_rewards() {
    let mut s = scratch();
    let c = s.coins;
    assert_eq!(s.record_result(true), WIN_REWARD);
    assert_eq!(s.record_result(false), LOSS_REWARD);
    assert_eq!((s.wins, s.losses), (1, 1));
    assert_eq!(s.coins, c + WIN_REWARD + LOSS_REWARD);
}

#[test]
fn store_round_trip() {
    let dir = std::env::temp_dir().join(format!("duel_saves_test_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let store = SaveStore::new(&dir);
    assert!(store.list(Mode::Story).iter().all(|s| *s == SlotInfo::Empty));

    let mut s = SaveData::new(Mode::Story, 1, StartKind::Starter, &db(), None, 9);
    s.trunk.insert(3, 2);
    store.save(&s).unwrap();
    assert!(store.path(Mode::Story, 1).ends_with("story-2.dat"));
    assert_eq!(store.load(Mode::Story, 1).unwrap(), Some(s.clone()));
    // Modes are independent.
    assert_eq!(store.load(Mode::Rogue, 1).unwrap(), None);
    assert!(matches!(store.list(Mode::Story)[1], SlotInfo::Used(_)));

    store.delete(Mode::Story, 1).unwrap();
    assert_eq!(store.load(Mode::Story, 1).unwrap(), None);
    store.delete(Mode::Story, 1).unwrap(); // deleting twice is fine
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn received_cards_are_stamped_newest_last() {
    let db = set_db();
    let mut s = scratch();
    s.coins = 300 * 2;
    let first = s.buy_packs(&db, &[("TST".into(), 1)], 3).unwrap().remove(0);
    let last_of_first = first.cards.last().unwrap().0;
    let stamp = s.acquired(last_of_first);
    assert!(first.cards.iter().all(|&(id, _)| s.acquired(id) >= 1));

    // A copy received again moves up past everything else.
    let second = s.buy_packs(&db, &[("TST".into(), 1)], 4).unwrap().remove(0);
    let newest = second.cards.last().unwrap().0;
    assert!(s.trunk.keys().all(|&id| s.acquired(id) <= s.acquired(newest)));
    assert!(s.acquired(newest) > stamp);

    // Moving a card to the deck and back is not receiving it.
    let id = *s.trunk.keys().next().unwrap();
    let before = s.acquired(id);
    s.add_to_deck(&db, id).unwrap();
    s.remove_from_deck(id).unwrap();
    assert_eq!(s.acquired(id), before);
}

#[test]
fn old_save_without_stamps_loads() {
    let s = scratch();
    let mut json: serde_json::Value = serde_json::to_value(&s).unwrap();
    let obj = json.as_object_mut().unwrap();
    obj.remove("acquired");
    obj.remove("next_acquired");
    let back: SaveData = serde_json::from_value(json).unwrap();
    assert_eq!(back.acquired(1), 0);
}

#[test]
fn sets_are_dated_and_listed_oldest_first() {
    let db = CardDb::load(DB_PATH).unwrap();
    assert!(!db.sets().is_empty());
    for s in db.sets() {
        let d = s.released.as_deref().unwrap_or_else(|| panic!("{} has no release date", s.code));
        assert!(d.len() == 10 && d.as_bytes()[4] == b'-' && d.as_bytes()[7] == b'-', "{}: {d}", s.code);
    }
    let dates: Vec<&str> = db.sets().iter().map(|s| s.released.as_deref().unwrap()).collect();
    assert!(dates.is_sorted(), "{dates:?}");
    // The OCG sets (1999 on) come first; the TCG starts with LOB.
    assert_eq!(db.sets()[0].code, "VOL1");
    assert_eq!(db.sets().iter().find(|s| !s.is_ocg()).unwrap().code, "LOB");
    assert_eq!(db.set("LOB").unwrap().year(), Some("2002"));
    // Packs only, still oldest first.
    let packs: Vec<&str> = db.pack_sets().iter().map(|s| s.code.as_str()).collect();
    assert_eq!(
        packs,
        ["LOB", "MRD", "TP1", "MRL", "TP2", "PSV", "LON", "TP3", "LOD", "PGD", "TP4", "MFC", "DCR", "IOC", "AST", "SOD", "TP5", "RDS", "FET"]
    );
}

/// A promo set (a game's promo cards) is listed with the sets but never
/// sold as packs, and keeps its cards' own print numbers.
#[test]
fn promo_sets_are_listed_but_never_sold() {
    let db = db()
        .with_set(CardSet { code: "PAK".into(), name: "Pack".into(), cards: vec![(1, Rarity::Common)], ..Default::default() })
        .with_set(CardSet {
            code: "PRO".into(),
            name: "Promo".into(),
            kind: duel_core::card::SetKind::Promo,
            cards: vec![(2, Rarity::Secret)],
            numbers: vec![(2, "PRO-005".into())],
            ..Default::default()
        });
    assert_eq!(db.sets().len(), 2);
    let packs: Vec<&str> = db.pack_sets().iter().map(|s| s.code.as_str()).collect();
    assert_eq!(packs, ["PAK"]);
    assert_eq!(db.set("PRO").unwrap().number(2), Some("PRO-005"));
    // A card only printed as a promo is priced at its promo rarity.
    assert_eq!(duel_core::rogue::card_rarity(&db, 2), Rarity::Secret);
}

/// A database where card 1 has its own art in set "ALT".
fn art_db() -> CardDb {
    let set = |code: &str, kind, arts: Vec<(CardId, String)>| CardSet {
        code: code.into(),
        name: code.into(),
        kind,
        pack_size: 9,
        price: 300,
        cards: (1..=30).map(|id| (id, if id > 28 { Rarity::Rare } else { Rarity::Common })).collect(),
        arts,
        ..Default::default()
    };
    db().with_set(set("STD", duel_core::card::SetKind::Pack, vec![]))
        .with_set(set("ALT", duel_core::card::SetKind::Pack, vec![(1, "ALT".into())]))
}

#[test]
fn variant_art_copies_move_between_trunk_and_deck() {
    let db = art_db();
    assert_eq!(db.art("ALT", 1), Some("ALT"));
    assert_eq!(db.art("STD", 1), None);
    let mut s = scratch();
    s.coins = 100_000;
    // Open packs until card 1 came in both arts.
    let mut seed = 0;
    while s.trunk_arts(1).len() < 2 || s.in_trunk(1) < 4 {
        s.buy_packs(&db, &[("STD".into(), 1), ("ALT".into(), 1)], seed).unwrap();
        seed += 1;
        assert!(seed < 500, "card 1 never came in both arts");
    }
    let total = s.in_trunk(1);
    let alt = s.in_trunk_as(1, Some("ALT"));
    assert!(alt >= 1 && total > alt);
    assert_eq!(s.in_trunk_as(1, None), total - alt);

    s.add_to_deck_as(&db, 1, Some("ALT")).unwrap();
    assert_eq!(s.in_trunk_as(1, Some("ALT")), alt - 1);
    assert_eq!(s.in_deck_as(1, Some("ALT")), 1);
    assert_eq!(s.deck_art(1), Some("ALT"));
    s.add_to_deck_as(&db, 1, None).unwrap();
    assert_eq!(s.deck_art(1), None, "the standard art shows while the deck has a standard copy");
    assert_eq!(s.in_deck(1), 2);
    assert_eq!(s.deck_arts_of(1), vec![(None, 1), (Some("ALT".into()), 1)]);
    // The copy limit counts every art together.
    s.add_to_deck(&db, 1).unwrap();
    assert_eq!(s.add_to_deck_as(&db, 1, Some("ALT")), Err(DeckError::TooManyCopies));
    // Removing a variant puts that copy back.
    s.remove_from_deck_as(1, Some("ALT")).unwrap();
    assert_eq!(s.in_trunk_as(1, Some("ALT")), alt);
    assert_eq!(s.remove_from_deck_as(1, Some("ALT")), Err(DeckError::NotInDeck));
    assert_eq!(s.in_trunk(1) as usize + s.in_deck(1), total as usize);

    // Saved and loaded intact.
    let back: SaveData = serde_json::from_str(&serde_json::to_string(&s).unwrap()).unwrap();
    assert_eq!(back.arts, s.arts);
    assert_eq!(back.deck_arts, s.deck_arts);
}

#[test]
fn a_save_without_arts_loads_with_standard_art() {
    let mut s = scratch();
    s.trunk.insert(1, 2);
    let mut json: serde_json::Value = serde_json::to_value(&s).unwrap();
    let obj = json.as_object_mut().unwrap();
    obj.remove("arts");
    obj.remove("deck_arts");
    let back: SaveData = serde_json::from_value(json).unwrap();
    assert!(back.arts.is_empty() && back.deck_arts.is_empty());
    assert_eq!(back.trunk_arts(1), vec![(None, 2)]);
}

#[test]
fn tournament_pack_1_opens_three_cards_for_100() {
    let db = CardDb::load(DB_PATH).unwrap();
    let set = db.set("TP1").unwrap();
    assert!(set.is_pack());
    assert_eq!((set.price, set.pack_size, set.cards.len()), (100, 3, 30));
    let count = |r| set.of_rarity(r).count();
    assert_eq!([Rarity::Common, Rarity::Rare, Rarity::Super, Rarity::Ultra].map(count), [15, 10, 4, 1]);
    // Between Metal Raiders and Spell Ruler.
    let codes: Vec<&str> = db.sets().iter().map(|s| s.code.as_str()).collect();
    let at = |c| codes.iter().position(|&x| x == c).unwrap();
    assert!(at("MRD") < at("TP1") && at("TP1") < at("MRL"), "{codes:?}");
    let mut rng = <rand_chacha::ChaCha8Rng as rand::SeedableRng>::seed_from_u64(1);
    for _ in 0..200 {
        let p = open_pack(set, &mut rng).unwrap();
        assert_eq!(p.cards.len(), 3);
        assert!(p.cards[..2].iter().all(|(_, r)| *r == Rarity::Common), "{p:?}");
        assert!(p.cards[2].1 != Rarity::Common, "{p:?}");
    }
}

#[test]
fn soul_of_the_duelist_opens_nine_cards_for_300() {
    let db = CardDb::load(DB_PATH).unwrap();
    let set = db.set("SOD").unwrap();
    assert!(set.is_pack());
    assert_eq!((set.price, set.pack_size, set.cards.len()), (300, 9, 60));
    // After Ancient Sanctuary.
    let codes: Vec<&str> = db.sets().iter().map(|s| s.code.as_str()).collect();
    let at = |c| codes.iter().position(|&x| x == c).unwrap();
    assert!(at("AST") < at("SOD"), "{codes:?}");
    let mut rng = <rand_chacha::ChaCha8Rng as rand::SeedableRng>::seed_from_u64(1);
    for _ in 0..100 {
        assert_eq!(open_pack(set, &mut rng).unwrap().cards.len(), 9);
    }
}

/// Harpie Lady, and the cards always treated as it.
const HARPIE_LADY: CardId = 76812113;
const HARPIE_LADY_1: CardId = 91932350;
const HARPIE_LADY_2: CardId = 27927359;
const HARPIE_LADY_3: CardId = 54415063;
const CYBER_HARPIE_LADY: CardId = 80316585;

#[test]
fn cards_treated_as_harpie_lady_share_its_copy_limit() {
    let db = CardDb::load(DB_PATH).unwrap();
    for id in [HARPIE_LADY_1, HARPIE_LADY_2, HARPIE_LADY_3, CYBER_HARPIE_LADY] {
        assert_eq!(db.name_key(id), HARPIE_LADY, "{id} goes by Harpie Lady's name");
    }
    assert_eq!(db.name_key(HARPIE_LADY), HARPIE_LADY);

    let mut s = SaveData::new(Mode::Story, 0, StartKind::Scratch, &db, None, 1);
    for id in [HARPIE_LADY, HARPIE_LADY_1, HARPIE_LADY_2, HARPIE_LADY_3, CYBER_HARPIE_LADY] {
        s.trunk.insert(id, 3);
    }
    s.add_to_deck(&db, HARPIE_LADY_1).unwrap();
    s.add_to_deck(&db, HARPIE_LADY_2).unwrap();
    s.add_to_deck(&db, HARPIE_LADY_3).unwrap();
    assert_eq!(s.named_in_deck(&db, HARPIE_LADY), 3);
    assert_eq!(s.add_to_deck(&db, HARPIE_LADY), Err(DeckError::TooManyCopies), "a 4th Harpie Lady");
    assert_eq!(s.add_to_deck(&db, CYBER_HARPIE_LADY), Err(DeckError::TooManyCopies));
    assert_eq!(s.add_to_deck(&db, HARPIE_LADY_1), Err(DeckError::TooManyCopies));
}

#[test]
fn a_deck_over_the_limit_by_name_is_refused_and_trimmed() {
    let db = CardDb::load(DB_PATH).unwrap();
    let mut s = SaveData::new(Mode::Story, 0, StartKind::Scratch, &db, None, 1);
    let filler: Vec<CardId> = db.ids_in_set("lob").into_iter().filter(|&id| db.name_key(id) != HARPIE_LADY && !db.get(id).unwrap().is_extra_deck()).take(36).collect();
    s.deck = filler;
    s.deck.extend([HARPIE_LADY, HARPIE_LADY_1, HARPIE_LADY_2, HARPIE_LADY_3]);
    let problem = s.deck_problem(&db).expect("4 cards named Harpie Lady");
    assert!(problem.contains("\"Harpie Lady\""), "{problem}");

    s.trim_to_copy_limit(&db);
    assert_eq!(s.named_in_deck(&db, HARPIE_LADY), 3);
    assert_eq!(s.in_trunk(HARPIE_LADY_3), 1, "the last one back to the trunk");
    assert!(s.deck_problem(&db).is_none() || !s.deck_problem(&db).unwrap().contains("Harpie"));
}
