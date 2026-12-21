//! Rule `targets-are-cards`: what points at a card points at that card,
//! not at its zone and not at its card code. Two copies are two cards; a
//! card that moves within the field is still itself; one that leaves (or
//! is turned face-down) is a new card.

use duel_core::engine::PromptKind;
use duel_core::state::FieldCard;
use duel_core::*;

const DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/data/cards");

const RING_OF_DESTRUCTION: CardId = 83555666;
const MONSTER_REBORN: CardId = 83764718;
const SILVER_FANG: CardId = 90357090; // 1200 ATK
const BLUE_EYES: CardId = 89631139; // 3000 ATK
const MYSTICAL_SPACE_TYPHOON: CardId = 5318639;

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

/// Player 1 can answer: a window opens before a link resolves (the moves
/// made by hand go there).
fn answerable(d: &mut Duel) {
    d.players[1].spell_traps[4] = Some(FieldCard::new(MYSTICAL_SPACE_TYPHOON, Position::FaceDownDefense, 0));
}

fn place(d: &mut Duel, p: PlayerId, zone: usize, id: CardId, pos: Position) {
    d.players[p].monsters[zone] = Some(FieldCard::new(id, pos, 0));
}

/// Pass every open window, answer yes to a question, summon in Attack
/// Position, take the first of a pick; stop at anything else.
fn run(d: &mut Duel) {
    for _ in 0..200 {
        match d.prompt().kind {
            PromptKind::Window { .. } => {
                d.apply(Action::Pass).unwrap();
            }
            PromptKind::Ask { .. } => {
                d.apply(Action::Answer { yes: true }).unwrap();
            }
            PromptKind::ChoosePosition { .. } => {
                d.apply(Action::ChoosePosition { defense: false }).unwrap();
            }
            PromptKind::Pick { .. } => {
                let pick = d.legal_actions().into_iter().find(|a| matches!(a, Action::Pick { .. })).unwrap();
                d.apply(pick).unwrap();
            }
            _ => return,
        }
    }
    panic!("the duel never settled");
}

/// Player 0's Ring of Destruction activated on player 1's Silver Fang in
/// their Main Phase 1 (on the chain, not yet resolved).
fn ring_on_silver_fang() -> Duel {
    let mut d = duel(&[]);
    d.players[0].spell_traps[0] = Some(FieldCard::new(RING_OF_DESTRUCTION, Position::FaceDownDefense, 0));
    place(&mut d, 1, 0, SILVER_FANG, Position::FaceUpAttack);
    answerable(&mut d);
    let turn = d.turn;
    while d.turn == turn {
        run(&mut d);
        let a = if d.phase == Phase::End { Action::EndTurn } else { Action::NextPhase };
        d.apply(a).unwrap();
    }
    while d.phase != Phase::Main1 {
        run(&mut d);
        d.apply(Action::NextPhase).unwrap();
    }
    run(&mut d);
    d.apply(Action::NextPhase).unwrap();
    d.apply(Action::Activate { source: CardRef::spell_trap(0, 0), targets: vec![CardRef::monster(1, 0)] }).unwrap();
    assert!(matches!(d.prompt().kind, PromptKind::Window { .. }), "not resolved yet");
    d
}

#[test]
fn a_target_taken_over_before_resolution_is_still_the_target() {
    let mut d = ring_on_silver_fang();
    // Enemy Controller in answer (done by hand): the target goes to
    // player 0's side, the same card.
    let mut fang = d.players[1].monsters[0].take().unwrap();
    fang.owner = Some(1);
    d.players[0].monsters[3] = Some(fang);
    run(&mut d);
    assert!(d.players[0].monsters[3].is_none(), "destroyed where it is now");
    assert!(d.players[1].graveyard.contains(&SILVER_FANG), "to its owner's GY");
    assert_eq!(d.players[0].lp, 8000 - 1200, "you take its original ATK");
    assert_eq!(d.players[1].lp, 8000 - 1200, "and so does your opponent");
}

#[test]
fn another_copy_in_the_targets_zone_is_not_the_target() {
    let mut d = ring_on_silver_fang();
    // The target leaves, and another Silver Fang takes its zone.
    d.players[1].monsters[0] = None;
    place(&mut d, 1, 0, SILVER_FANG, Position::FaceUpAttack);
    run(&mut d);
    assert_eq!(d.players[1].monsters[0].as_ref().map(|m| m.card), Some(SILVER_FANG), "the other copy stays");
    assert_eq!((d.players[0].lp, d.players[1].lp), (8000, 8000), "nothing destroyed, no damage");
}

#[test]
fn a_target_in_a_pile_is_found_after_the_cards_before_it_move() {
    let mut d = duel(&[MONSTER_REBORN]);
    d.players[1].graveyard.push(BLUE_EYES.into());
    d.players[1].graveyard.push(BLUE_EYES.into());
    answerable(&mut d);
    let reborn = CardRef::hand(0, 0);
    d.apply(Action::Activate { source: reborn, targets: vec![CardRef::grave(1, 1)] }).unwrap();
    assert!(matches!(d.prompt().kind, PromptKind::Window { .. }), "not resolved yet");
    // The first Blue-Eyes leaves the GY before it resolves: the target is
    // now at index 0, and is still the one targeted.
    let target = d.players[1].graveyard.card(1).unwrap();
    d.players[1].graveyard.remove(0);
    run(&mut d);
    assert_eq!(d.players[0].monsters.iter().flatten().filter(|m| m.card == BLUE_EYES).count(), 1, "summoned");
    assert!(d.players[1].graveyard.is_empty());
    let summoned = d.players[0].monsters.iter().flatten().find(|m| m.card == BLUE_EYES).unwrap();
    assert_eq!(summoned.uid, target.uid, "the card targeted, not the other copy");
}

#[test]
fn an_equip_stays_on_its_monster_when_it_changes_control() {
    let mut d = duel(&[]);
    place(&mut d, 1, 0, SILVER_FANG, Position::FaceUpAttack);
    // Any card as the equip: only what it points at is tested.
    let mut equip = FieldCard::new(SILVER_FANG, Position::FaceUpAttack, 0);
    equip.equipped_to = d.tracked(CardRef::monster(1, 0));
    d.players[1].spell_traps[0] = Some(equip);
    assert_eq!(d.equipped_monster(CardRef::spell_trap(1, 0)), Some(CardRef::monster(1, 0)));
    let fang = d.players[1].monsters[0].take();
    d.players[0].monsters[2] = fang;
    assert_eq!(d.equipped_monster(CardRef::spell_trap(1, 0)), Some(CardRef::monster(0, 2)), "followed");
    // Another copy where it was isn't it.
    place(&mut d, 1, 0, SILVER_FANG, Position::FaceUpAttack);
    assert!(!d.is_equipped_to(CardRef::spell_trap(1, 0), CardRef::monster(1, 0)));
}
