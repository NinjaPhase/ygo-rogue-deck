//! The early OCG sets (`tools/cards/import_ocg.py`): listed, never sold,
//! and so far holding only their Normal Monsters beyond cards we already had.

use duel_core::card::{CardDb, Region, Subtype};

const DB_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/data/cards/cards.db");

const OCG: [&str; 16] = [
    "VOL1", "VOL2", "VOL3", "VOL4", "VOL5", "VOL6", "VOL7", "B1", "B2", "B3", "B4", "B5", "B6", "B7", "SB", "SBTR",
];

#[test]
fn ocg_sets_are_listed_but_never_sold() {
    let db = CardDb::load(DB_PATH).unwrap();
    for code in OCG {
        let set = db.set(code).unwrap_or_else(|| panic!("{code} is missing"));
        assert_eq!(set.region, Region::Ocg, "{code}");
        assert!(!set.on_sale(), "{code} is for sale");
        assert!(!set.cards.is_empty(), "{code} has no cards");
    }
    assert!(db.pack_sets().iter().all(|s| s.region == Region::Tcg));
    assert!(db.set("LOB").is_some_and(|s| s.region == Region::Tcg && !s.incomplete));
}

#[test]
fn vol1_is_complete_and_holds_the_starter_cards() {
    let db = CardDb::load(DB_PATH).unwrap();
    let vol1 = db.set("VOL1").unwrap();
    assert!(!vol1.incomplete);
    let mut ids: Vec<_> = vol1.cards.iter().map(|(id, _)| *id).collect();
    ids.sort_unstable();
    assert_eq!(ids, db.ids_in_set("vol1"));
}

#[test]
fn ocg_only_cards_are_told_apart() {
    let db = CardDb::load(DB_PATH).unwrap();
    let holograh = db.get(10859908).unwrap();
    assert_eq!(holograh.name, "Holograh");
    assert!(holograh.subtypes.contains(&Subtype::Normal));
    assert!(db.is_ocg_only(10859908));
    // Gaia was in Vol.1 and in Legend of Blue Eyes.
    assert!(!db.is_ocg_only(6368038));
}

/// What an OCG set adds is Normal Monsters only (Vol.1's cards came
/// earlier); its other cards are linked from where cards.db has them, so
/// every set is complete (Vol.2-5's Fusion Monsters were the last gaps).
#[test]
fn ocg_sets_add_only_normal_monsters() {
    let db = CardDb::load(DB_PATH).unwrap();
    for code in OCG.into_iter().filter(|c| *c != "VOL1") {
        let own = db.ids_in_set(&code.to_lowercase());
        for id in own {
            let c = db.get(id).unwrap();
            assert!(c.is_monster() && c.subtypes.contains(&Subtype::Normal), "{code}: {} isn't a Normal Monster", c.name);
        }
    }
    for code in OCG {
        assert!(!db.set(code).unwrap().incomplete, "{code} is incomplete");
    }
}
