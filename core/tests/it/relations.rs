//! Related cards (the trunk's Related list), from `card_relations`.

use duel_core::card::Link;
use duel_core::*;

const DB_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/data/cards/cards.db");

const DARK_MAGICIAN: CardId = 46986414;
const UMI: CardId = 22702055;
const DESTINY_BOARD: CardId = 94212438;

fn link_of(db: &CardDb, of: CardId, name: &str) -> Option<Link> {
    let id = db.find_by_name(name).unwrap();
    db.related(of).iter().find(|r| r.id == id).map(|r| r.link)
}

#[test]
fn dark_magician_relations_go_most_specific_first() {
    let db = CardDb::load(DB_PATH).unwrap();
    let rel = db.related(DARK_MAGICIAN);
    assert!(!rel.is_empty());
    assert!(rel.windows(2).all(|w| w[0].link <= w[1].link), "in link order");
    assert_eq!(rel[0].link, Link::Name);
    assert_eq!(link_of(&db, DARK_MAGICIAN, "Dark Magic Attack"), Some(Link::Name));
    assert_eq!(link_of(&db, DARK_MAGICIAN, "Yami"), Some(Link::Race));
    assert_eq!(link_of(&db, DARK_MAGICIAN, "Mystic Plasma Zone"), Some(Link::Attribute));
    assert_eq!(link_of(&db, DARK_MAGICIAN, "Axe of Despair"), Some(Link::AnyMonster));
    // Removal and weakening aren't support.
    for name in ["Raigeki", "Demotion", "Gravity Bind", "Fissure"] {
        assert_eq!(link_of(&db, DARK_MAGICIAN, name), None, "{name}");
    }
    let attack = rel.iter().find(|r| r.link == Link::Name).unwrap();
    assert!(attack.matched.iter().any(|w| w.contains("Dark Magician")));
}

#[test]
fn field_and_trap_relations() {
    let db = CardDb::load(DB_PATH).unwrap();
    assert_eq!(link_of(&db, UMI, "Tornado Wall"), Some(Link::Name));
    assert_eq!(link_of(&db, UMI, "Terraforming"), Some(Link::Kind));
    assert_eq!(link_of(&db, UMI, "Magician of Faith"), Some(Link::AnySpell));
    assert_eq!(link_of(&db, DESTINY_BOARD, "Spirit Message \"I\""), Some(Link::Name));
    assert_eq!(link_of(&db, DESTINY_BOARD, "Mask of Darkness"), Some(Link::AnyTrap));
}
