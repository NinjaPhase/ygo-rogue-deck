//! Duel Monsters 4: Yugi Deck promos (G4) as YGOScript:
//! `core/scripts/series1/g4/g4.ygo`. Beyond Booster 6: `turn_of(...)`,
//! `no_position_changes(...)` and `set_spells_first()`.

use duel_core::engine::PromptKind;
use duel_core::state::FieldCard;
use duel_core::*;

const DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/data/cards");

const WINDSTORM_OF_ETAQUA: CardId = 59744639;
const ANTI_SPELL_FRAGRANCE: CardId = 58921041;
const MESMERIC_CONTROL: CardId = 48642904;
const RING_OF_DESTRUCTION: CardId = 83555666;

const SILVER_FANG: CardId = 90357090; // 1200 ATK
const BLUE_EYES: CardId = 89631139; // 3000 ATK
const MYSTICAL_ELF: CardId = 15025844; // 800 ATK
const POT_OF_GREED: CardId = 55144522; // a Normal Spell
const MYSTICAL_SPACE_TYPHOON: CardId = 5318639; // a Quick-Play Spell
const TRAP_HOLE: CardId = 4206964;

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

fn place(d: &mut Duel, p: PlayerId, zone: usize, id: CardId, pos: Position) {
    d.players[p].monsters[zone] = Some(FieldCard::new(id, pos, 0));
}

fn set_st(d: &mut Duel, p: PlayerId, zone: usize, id: CardId) {
    d.players[p].spell_traps[zone] = Some(FieldCard::new(id, Position::FaceDownDefense, 0));
}

fn face_up_st(d: &mut Duel, p: PlayerId, zone: usize, id: CardId) {
    d.players[p].spell_traps[zone] = Some(FieldCard::new(id, Position::FaceUpAttack, 0));
}

fn position(d: &Duel, p: PlayerId, z: usize) -> Position {
    d.players[p].monsters[z].as_ref().unwrap().position
}

fn hand_ref(d: &Duel, p: PlayerId, id: CardId) -> CardRef {
    CardRef::hand(p, d.players[p].hand.iter().position(|&c| c == id).unwrap())
}

fn options_at(d: &Duel, source: CardRef) -> Vec<Vec<CardRef>> {
    d.legal_actions()
        .into_iter()
        .filter_map(|a| match a {
            Action::Activate { source: s, targets } if s == source => Some(targets),
            _ => None,
        })
        .collect()
}

/// Pass every open window, answer yes to a question, take the first of a
/// pick; stop at anything else.
fn run(d: &mut Duel) {
    for _ in 0..200 {
        match d.prompt().kind {
            PromptKind::Window { .. } => {
                d.apply(Action::Pass).unwrap();
            }
            PromptKind::Ask { .. } => {
                d.apply(Action::Answer { yes: true }).unwrap();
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

/// On to the next turn's Main Phase 1.
fn next_turn(d: &mut Duel) {
    let turn = d.turn;
    while d.turn == turn {
        run(d);
        let a = if d.phase == Phase::End { Action::EndTurn } else { Action::NextPhase };
        d.apply(a).unwrap();
    }
    while d.phase != Phase::Main1 {
        run(d);
        d.apply(Action::NextPhase).unwrap();
    }
    run(d);
}

fn can_change_position(d: &Duel, zone: usize) -> bool {
    d.legal_actions().iter().any(|a| matches!(a, Action::ChangePosition { zone: z } | Action::FlipSummon { zone: z } if *z == zone))
}

#[test]
fn g4s_cards_load() {
    let db = db();
    for id in [WINDSTORM_OF_ETAQUA, ANTI_SPELL_FRAGRANCE, MESMERIC_CONTROL, RING_OF_DESTRUCTION] {
        assert_eq!(db.get(id).unwrap().effects.len(), 1, "{id}");
    }
}

#[test]
fn windstorm_of_etaqua_turns_every_face_up_monster_the_other_way() {
    let mut d = duel(&[]);
    set_st(&mut d, 0, 0, WINDSTORM_OF_ETAQUA);
    let windstorm = CardRef::spell_trap(0, 0);
    // Only a face-down monster: nothing to change.
    place(&mut d, 1, 2, SILVER_FANG, Position::FaceDownDefense);
    assert!(options_at(&d, windstorm).is_empty(), "it needs a face-up monster");
    place(&mut d, 1, 0, SILVER_FANG, Position::FaceUpAttack);
    place(&mut d, 1, 1, MYSTICAL_ELF, Position::FaceUpDefense);
    place(&mut d, 0, 0, SILVER_FANG, Position::FaceUpAttack);
    assert!(!options_at(&d, windstorm).is_empty());
    d.apply(Action::Activate { source: windstorm, targets: vec![] }).unwrap();
    run(&mut d);
    assert_eq!(position(&d, 1, 0), Position::FaceUpDefense);
    assert_eq!(position(&d, 1, 1), Position::FaceUpAttack);
    assert_eq!(position(&d, 1, 2), Position::FaceDownDefense, "a Set monster isn't face-up");
    assert_eq!(position(&d, 0, 0), Position::FaceUpAttack, "only the opponent's");
}

#[test]
fn mesmeric_control_stops_their_controller_changing_positions_for_their_next_turn() {
    let mut d = duel(&[MESMERIC_CONTROL]);
    place(&mut d, 1, 0, SILVER_FANG, Position::FaceUpAttack);
    place(&mut d, 1, 1, SILVER_FANG, Position::FaceDownDefense);
    set_st(&mut d, 0, 0, WINDSTORM_OF_ETAQUA);
    let id = MESMERIC_CONTROL;
    let source = hand_ref(&d, 0, id);
    d.apply(Action::Activate { source, targets: vec![] }).unwrap();
    run(&mut d);
    assert!(d.players[0].graveyard.contains(&id));

    // A card effect still changes them.
    d.apply(Action::Activate { source: CardRef::spell_trap(0, 0), targets: vec![] }).unwrap();
    run(&mut d);
    assert_eq!(position(&d, 1, 0), Position::FaceUpDefense);

    // Their next turn: no change of position or Flip Summon, for monsters
    // there before and monsters that came after.
    next_turn(&mut d);
    assert_eq!(d.turn_player, 1);
    place(&mut d, 1, 2, SILVER_FANG, Position::FaceUpAttack);
    assert!(!can_change_position(&d, 0), "face-up");
    assert!(!can_change_position(&d, 1), "no Flip Summon either");
    assert!(!can_change_position(&d, 2), "a monster there since after");

    // And not after.
    next_turn(&mut d);
    next_turn(&mut d);
    assert_eq!(d.turn_player, 1);
    assert!(can_change_position(&d, 0));
    assert!(can_change_position(&d, 1));
}

#[test]
fn without_mesmeric_control_they_change_position_freely() {
    let mut d = duel(&[]);
    place(&mut d, 1, 0, SILVER_FANG, Position::FaceUpAttack);
    next_turn(&mut d);
    assert!(can_change_position(&d, 0));
}

#[test]
fn anti_spell_fragrance_makes_spells_be_set_and_wait_for_their_next_turn() {
    let mut d = duel(&[POT_OF_GREED]);
    face_up_st(&mut d, 0, 0, ANTI_SPELL_FRAGRANCE);
    let hand = hand_ref(&d, 0, POT_OF_GREED);
    assert!(options_at(&d, hand).is_empty(), "not from the hand");
    let set = d.legal_actions().into_iter().find(|a| matches!(a, Action::SetSpellTrap { .. })).expect("it can be Set");
    d.apply(set).unwrap();
    run(&mut d);
    let zone = (0..5).find(|&z| d.players[0].spell_traps[z].as_ref().is_some_and(|f| f.card == POT_OF_GREED)).unwrap();
    let pot = CardRef::spell_trap(0, zone);
    assert!(options_at(&d, pot).is_empty(), "not the turn it was Set");
    // Their turn, then the next turn of its controller.
    next_turn(&mut d);
    next_turn(&mut d);
    assert_eq!(d.turn_player, 0);
    assert!(!options_at(&d, pot).is_empty(), "from their next turn");
}

#[test]
fn anti_spell_fragrance_holds_back_the_opponents_spells_too() {
    let mut d = duel(&[]);
    face_up_st(&mut d, 0, 0, ANTI_SPELL_FRAGRANCE);
    next_turn(&mut d);
    assert_eq!(d.turn_player, 1);
    d.players[1].hand = vec![POT_OF_GREED].into();
    assert!(options_at(&d, CardRef::hand(1, 0)).is_empty());
    // Without it, the same hand can.
    let mut d = duel(&[]);
    next_turn(&mut d);
    d.players[1].hand = vec![POT_OF_GREED].into();
    assert!(!options_at(&d, CardRef::hand(1, 0)).is_empty());
}

#[test]
fn anti_spell_fragrance_holds_a_quick_play_spell_till_its_controllers_next_turn() {
    // Set this turn: not in their turn either (its controller's next turn
    // hasn't come yet).
    let mut d = duel(&[]);
    face_up_st(&mut d, 0, 0, ANTI_SPELL_FRAGRANCE);
    d.players[0].spell_traps[1] = Some(FieldCard::new(MYSTICAL_SPACE_TYPHOON, Position::FaceDownDefense, d.turn));
    set_st(&mut d, 1, 0, TRAP_HOLE);
    assert!(options_at(&d, CardRef::spell_trap(0, 1)).is_empty(), "the turn it was Set");
    next_turn(&mut d);
    assert_eq!(d.turn_player, 1);
    d.apply(Action::NextPhase).unwrap();
    assert!(options_at(&d, CardRef::spell_trap(0, 1)).is_empty(), "their turn: its controller's next turn hasn't begun");
    // Set before this turn of its controller's: free, in their turn too.
    let mut d = duel(&[]);
    face_up_st(&mut d, 0, 0, ANTI_SPELL_FRAGRANCE);
    set_st(&mut d, 0, 1, MYSTICAL_SPACE_TYPHOON);
    set_st(&mut d, 1, 0, TRAP_HOLE);
    assert!(!options_at(&d, CardRef::spell_trap(0, 1)).is_empty(), "my turn, Set before it");
    next_turn(&mut d);
    d.apply(Action::NextPhase).unwrap();
    assert!(matches!(d.prompt().kind, PromptKind::Window { .. }));
    assert!(!options_at(&d, CardRef::spell_trap(0, 1)).is_empty(), "a Quick-Play Spell answers in their turn once it has waited");
}

/// Their turn, their Main Phase 1 left: my window.
fn into_their_turn(d: &mut Duel) {
    next_turn(d);
    assert_eq!(d.turn_player, 1);
}

#[test]
fn ring_of_destruction_is_for_their_turn_and_hurts_both() {
    let mut d = duel(&[]);
    set_st(&mut d, 0, 0, RING_OF_DESTRUCTION);
    place(&mut d, 1, 0, SILVER_FANG, Position::FaceUpAttack);
    assert!(options_at(&d, CardRef::spell_trap(0, 0)).is_empty(), "not in my turn");
    into_their_turn(&mut d);
    d.apply(Action::NextPhase).unwrap();
    assert!(matches!(d.prompt().kind, PromptKind::Window { .. }));
    let ring = CardRef::spell_trap(0, 0);
    assert_eq!(options_at(&d, ring), vec![vec![CardRef::monster(1, 0)]]);
    d.apply(Action::Activate { source: ring, targets: vec![CardRef::monster(1, 0)] }).unwrap();
    run(&mut d);
    assert!(d.players[1].monsters[0].is_none(), "destroyed");
    assert!(d.players[1].graveyard.contains(&SILVER_FANG));
    assert_eq!(d.players[0].lp, 8000 - 1200, "you take its original ATK");
    assert_eq!(d.players[1].lp, 8000 - 1200, "and so do they");
}

#[test]
fn ring_of_destruction_targets_only_what_their_lp_covers() {
    let mut d = duel(&[]);
    set_st(&mut d, 0, 0, RING_OF_DESTRUCTION);
    place(&mut d, 1, 0, BLUE_EYES, Position::FaceUpAttack);
    place(&mut d, 1, 1, SILVER_FANG, Position::FaceUpAttack);
    place(&mut d, 1, 2, MYSTICAL_ELF, Position::FaceDownDefense);
    d.players[1].lp = 2500;
    into_their_turn(&mut d);
    d.apply(Action::NextPhase).unwrap();
    let options = options_at(&d, CardRef::spell_trap(0, 0));
    assert_eq!(options, vec![vec![CardRef::monster(1, 1)]], "3000 ATK is over 2500 LP, and a Set monster isn't face-up");
}

#[test]
fn ring_of_destruction_that_ends_you_ends_the_duel_before_they_are_hurt() {
    let mut d = duel(&[]);
    set_st(&mut d, 0, 0, RING_OF_DESTRUCTION);
    place(&mut d, 1, 0, SILVER_FANG, Position::FaceUpAttack);
    d.players[0].lp = 1000;
    into_their_turn(&mut d);
    d.apply(Action::NextPhase).unwrap();
    d.apply(Action::Activate { source: CardRef::spell_trap(0, 0), targets: vec![CardRef::monster(1, 0)] }).unwrap();
    run(&mut d);
    assert!(d.is_over());
    assert_eq!(d.players[0].lp, 0);
    assert_eq!(d.players[1].lp, 8000, "no damage back: the duel was over");
}

#[test]
fn only_one_ring_of_destruction_a_turn() {
    let mut d = duel(&[]);
    set_st(&mut d, 0, 0, RING_OF_DESTRUCTION);
    set_st(&mut d, 0, 1, RING_OF_DESTRUCTION);
    place(&mut d, 1, 0, MYSTICAL_ELF, Position::FaceUpAttack);
    place(&mut d, 1, 1, MYSTICAL_ELF, Position::FaceUpAttack);
    into_their_turn(&mut d);
    d.apply(Action::NextPhase).unwrap();
    d.apply(Action::Activate { source: CardRef::spell_trap(0, 0), targets: vec![CardRef::monster(1, 0)] }).unwrap();
    run(&mut d);
    assert!(d.players[1].monsters[0].is_none());
    assert!(options_at(&d, CardRef::spell_trap(0, 1)).is_empty(), "the second copy waits for another turn");
}
