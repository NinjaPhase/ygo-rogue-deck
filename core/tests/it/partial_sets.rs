//! The partial sets (`tools/cards/partial_sets.json`, imported with
//! `tools/cards/import_promos.py --list`): the products the Rogue opponents'
//! later cards were first printed in, holding only those cards.

use duel_core::card::{CardDb, SetKind};

const DB_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/data/cards/cards.db");

#[test]
fn a_partial_booster_is_listed_but_never_sold() {
    let db = CardDb::load(DB_PATH).unwrap();
    let tlm = db.set("TLM").expect("The Lost Millennium is missing");
    assert_eq!(tlm.kind, SetKind::Pack);
    assert!(tlm.incomplete);
    assert!(!tlm.on_sale(), "a partial set is for sale");
    assert!(tlm.cards.iter().any(|&(id, _)| id == 87910978), "TLM lacks Brain Control");
    assert!(db.pack_sets().iter().all(|s| !s.incomplete));
    assert!(db.sets().iter().filter(|s| s.incomplete).all(|s| !s.on_sale()));
}

#[test]
fn a_product_imported_whole_is_complete() {
    let db = CardDb::load(DB_PATH).unwrap();
    let sjc = db.set("SJC").expect("the SJC 2006 prize card is missing");
    assert_eq!(sjc.kind, SetKind::Promo);
    assert!(!sjc.incomplete);
    assert_eq!(sjc.cards.iter().map(|&(id, _)| id).collect::<Vec<_>>(), [55713623]); // Shrink
}
