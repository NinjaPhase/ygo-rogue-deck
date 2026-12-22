//! OCG Booster 1 as YGOScript: `core/scripts/series1/booster1/booster1.ygo`
//! (Blue Medicine and Raimei; the rest of the set is Normal Monsters or Vol.1).

use crate::common::*;
use duel_core::*;


const BLUE_MEDICINE: CardId = 20871001;
const RAIMEI: CardId = 56260110;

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
