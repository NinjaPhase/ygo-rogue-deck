//! LOB card effects, against the real card database.

use duel_core::engine::PromptKind;
use duel_core::state::{FieldCard, Location};
use duel_core::*;

const DB_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/data/cards/cards.db");

const BEWD: CardId = 89631139; // Blue-Eyes White Dragon, dragon 3000/2500
const CELTIC: CardId = 91152256; // Celtic Guardian, warrior 1400/1200
const SILVER_FANG: CardId = 90357090; // beast 1200/800
const MAN_EATER: CardId = 54652250;
const HANE_HANE: CardId = 7089711;
const RAIGEKI: CardId = 12580477;
const POT: CardId = 55144522;
const SOGEN: CardId = 86318356;
const YAMI: CardId = 59197169;
const REBORN: CardId = 83764718;
const STOP_DEFENSE: CardId = 63102017;
const REMOVE_TRAP: CardId = 51482758;
const TRAP_HOLE: CardId = 4206964;
const GHOUL: CardId = 82542267;
const EXODIA: [CardId; 5] = [33396948, 8124921, 44519536, 70903634, 7902349];

/// Player 0 in Main Phase 1 of turn 1 holding `hand`; decks of Silver Fang.
fn duel(hand: &[CardId]) -> Duel {
    let db = CardDb::load(DB_PATH).unwrap();
    let (mut d, _) = Duel::new(db, [vec![SILVER_FANG; 40], vec![SILVER_FANG; 40]], DuelConfig::default()).unwrap();
    d.players[0].hand = hand.to_vec();
    while d.phase != Phase::Main1 {
        d.apply(Action::NextPhase).unwrap();
    }
    d
}

fn place(d: &mut Duel, p: PlayerId, zone: usize, id: CardId, pos: Position) {
    d.players[p].monsters[zone] = Some(FieldCard::new(id, pos, 0));
}

fn activate(d: &mut Duel, id: CardId, targets: Vec<CardRef>) -> Vec<Event> {
    let idx = d.players[0].hand.iter().position(|&c| c == id).unwrap();
    d.apply(Action::Activate { source: CardRef::hand(0, idx), targets }).unwrap()
}

#[test]
fn raigeki_destroys_only_opponent_monsters() {
    let mut d = duel(&[RAIGEKI]);
    place(&mut d, 0, 0, CELTIC, Position::FaceUpAttack);
    place(&mut d, 1, 0, BEWD, Position::FaceUpAttack);
    place(&mut d, 1, 1, SILVER_FANG, Position::FaceDownDefense);
    activate(&mut d, RAIGEKI, vec![]);
    assert_eq!(d.players[1].monster_count(), 0);
    assert_eq!(d.players[0].monster_count(), 1);
}

#[test]
fn pot_of_greed_draws_two() {
    let mut d = duel(&[POT]);
    let deck = d.players[0].deck.len();
    activate(&mut d, POT, vec![]);
    assert_eq!(d.players[0].hand.len(), 2);
    assert_eq!(d.players[0].deck.len(), deck - 2);
    assert!(d.players[0].graveyard.contains(&POT));
}

#[test]
fn field_spells_boost_and_replace() {
    let mut d = duel(&[SOGEN, YAMI]);
    place(&mut d, 0, 0, CELTIC, Position::FaceUpAttack);
    place(&mut d, 1, 0, SILVER_FANG, Position::FaceUpAttack);
    let celtic = CardRef::monster(0, 0);
    activate(&mut d, SOGEN, vec![]);
    assert_eq!(d.atk(celtic), 1600);
    assert_eq!(d.atk(CardRef::monster(1, 0)), 1200, "beasts are not boosted by Sogen");
    assert_eq!(d.card_at(CardRef::field_zone(0)), Some(SOGEN));
    // A new Field Spell replaces the old one.
    activate(&mut d, YAMI, vec![]);
    assert_eq!(d.card_at(CardRef::field_zone(0)), Some(YAMI));
    assert!(d.players[0].graveyard.contains(&SOGEN));
    assert_eq!(d.atk(celtic), 1400);
}

#[test]
fn man_eater_bug_flip_destroys_a_target() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, MAN_EATER, Position::FaceDownDefense);
    place(&mut d, 1, 0, BEWD, Position::FaceUpAttack);
    d.apply(Action::FlipSummon { zone: 0 }).unwrap();
    assert_eq!(d.prompt().kind, PromptKind::ChooseTargets { source: CardRef::monster(0, 0) });
    let target = CardRef::monster(1, 0);
    let act = d
        .legal_actions()
        .into_iter()
        .find(|a| matches!(a, Action::Activate { targets, .. } if targets == &vec![target]))
        .expect("Blue-Eyes is a legal target");
    d.apply(act).unwrap();
    assert!(d.players[1].monsters[0].is_none());
    assert!(d.players[1].graveyard.contains(&BEWD));
    assert_eq!(d.prompt().kind, PromptKind::Idle);
}

#[test]
fn hane_hane_flipped_by_attack_bounces() {
    let mut d = duel(&[]);
    // Player 1's set Hane-Hane is attacked on player 0's turn 3.
    place(&mut d, 0, 0, BEWD, Position::FaceUpAttack);
    place(&mut d, 1, 0, HANE_HANE, Position::FaceDownDefense);
    d.turn = 3;
    while d.phase != Phase::Battle {
        d.apply(Action::NextPhase).unwrap();
    }
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Monster(0) }).unwrap();
    // Hane-Hane was destroyed, but its flip effect still resolves.
    assert_eq!(d.prompt().player, 1);
    let act = d
        .legal_actions()
        .into_iter()
        .find(|a| matches!(a, Action::Activate { targets, .. } if targets == &vec![CardRef::monster(0, 0)]))
        .unwrap();
    d.apply(act).unwrap();
    assert!(d.players[0].hand.contains(&BEWD));
    assert!(d.players[0].monsters[0].is_none());
}

#[test]
fn monster_reborn_revives_from_either_grave() {
    let mut d = duel(&[REBORN]);
    d.players[1].graveyard = vec![SILVER_FANG, BEWD];
    let target = CardRef::new(1, Location::Grave, 1);
    let ok = d.legal_actions().iter().any(|a| matches!(a, Action::Activate { targets, .. } if targets == &vec![target]));
    assert!(ok);
    activate(&mut d, REBORN, vec![target]);
    assert_eq!(d.players[0].monsters[2].as_ref().map(|m| m.card), Some(BEWD));
    assert_eq!(d.players[1].graveyard, vec![SILVER_FANG]);
}

#[test]
fn stop_defense_and_remove_trap() {
    let mut d = duel(&[STOP_DEFENSE, REMOVE_TRAP]);
    place(&mut d, 1, 0, BEWD, Position::FaceUpDefense);
    activate(&mut d, STOP_DEFENSE, vec![CardRef::monster(1, 0)]);
    assert_eq!(d.players[1].monsters[0].as_ref().unwrap().position, Position::FaceUpAttack);

    d.players[1].spell_traps[0] = Some(FieldCard::new(TRAP_HOLE, Position::FaceUpAttack, 0));
    activate(&mut d, REMOVE_TRAP, vec![CardRef::spell_trap(1, 0)]);
    assert!(d.players[1].spell_traps[0].is_none());
    assert!(d.players[1].graveyard.contains(&TRAP_HOLE));
}

#[test]
fn gravedigger_ghoul_banishes_the_chosen_one_or_two() {
    let mut d = duel(&[GHOUL, GHOUL]);
    d.players[1].graveyard = vec![SILVER_FANG, BEWD, CELTIC, POT];
    let g = |i| CardRef::grave(1, i);
    let legal = d.legal_actions();
    // Monsters only, one or two of them.
    assert!(legal.iter().any(|a| matches!(a, Action::Activate { targets, .. } if targets == &vec![g(1)])));
    assert!(!legal.iter().any(|a| matches!(a, Action::Activate { targets, .. } if targets.contains(&g(3)))));
    assert!(!legal.iter().any(|a| matches!(a, Action::Activate { targets, .. } if targets.len() > 2)));
    activate(&mut d, GHOUL, vec![g(0), g(2)]);
    assert_eq!(d.players[1].banished, vec![CELTIC, SILVER_FANG]);
    assert_eq!(d.players[1].graveyard, vec![BEWD, POT]);
    activate(&mut d, GHOUL, vec![g(0)]);
    assert_eq!(d.players[1].graveyard, vec![POT]);
}

#[test]
fn exodia_wins_on_draw() {
    let mut d = duel(&EXODIA[..4]);
    d.players[0].deck.push(EXODIA[4]);
    // End turn 1, pass player 1's turn, and draw the last piece on turn 3.
    for _ in 0..2 {
        d.apply(Action::ToEndPhase).ok();
        while d.phase != Phase::End {
            d.apply(Action::NextPhase).unwrap();
        }
        d.apply(Action::EndTurn).unwrap();
    }
    assert_eq!(
        d.result,
        Some(DuelResult::Win { winner: 0, reason: WinReason::Exodia })
    );
}
