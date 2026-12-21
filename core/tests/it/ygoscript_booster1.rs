//! OCG Booster 1 as YGOScript: `core/scripts/series1/booster1/booster1.ygo`
//! (Blue Medicine and Raimei; the rest of the set is Normal Monsters or Vol.1).

use duel_core::*;

const DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/data/cards");

const BLUE_MEDICINE: CardId = 20871001;
const RAIMEI: CardId = 56260110;
const SILVER_FANG: CardId = 90357090;

fn db() -> CardDb {
    let mut db = CardDb::load(format!("{DIR}/cards.db")).unwrap();
    db.load_scripts_from(DIR).unwrap();
    db
}

/// Player 0 in Main Phase 1 of turn 1 holding `hand`; both Decks are
/// Silver Fangs; player 1's hand is empty.
fn duel(hand: &[CardId]) -> Duel {
    let (mut d, _) = Duel::new(db(), [vec![SILVER_FANG; 40], vec![SILVER_FANG; 40]], DuelConfig::default()).unwrap();
    d.players[0].hand = hand.to_vec().into();
    d.players[1].hand.clear();
    while d.phase != Phase::Main1 {
        d.apply(Action::NextPhase).unwrap();
    }
    d
}

fn hand_ref(d: &Duel, p: PlayerId, id: CardId) -> CardRef {
    CardRef::hand(p, d.players[p].hand.iter().position(|&c| c == id).unwrap())
}

fn activate(d: &mut Duel, id: CardId, targets: Vec<CardRef>) {
    let source = hand_ref(d, 0, id);
    d.apply(Action::Activate { source, targets }).unwrap();
}

#[test]
fn blue_medicine_gains_400_lp() {
    let db = db();
    assert_eq!(db.get(BLUE_MEDICINE).unwrap().effects.len(), 1);
    let mut d = duel(&[BLUE_MEDICINE]);
    let (lp0, lp1) = (d.players[0].lp, d.players[1].lp);
    activate(&mut d, BLUE_MEDICINE, vec![]);
    assert_eq!(d.players[0].lp, lp0 + 400);
    assert_eq!(d.players[1].lp, lp1);
    assert!(d.players[0].graveyard.contains(&BLUE_MEDICINE));
}

#[test]
fn raimei_inflicts_300_damage_to_the_opponent() {
    let db = db();
    assert_eq!(db.get(RAIMEI).unwrap().effects.len(), 1);
    let mut d = duel(&[RAIMEI]);
    let (lp0, lp1) = (d.players[0].lp, d.players[1].lp);
    activate(&mut d, RAIMEI, vec![]);
    assert_eq!(d.players[1].lp, lp1 - 300);
    assert_eq!(d.players[0].lp, lp0);
    assert!(d.players[0].graveyard.contains(&RAIMEI));
}
