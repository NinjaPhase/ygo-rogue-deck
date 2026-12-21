//! Duel Monsters 5: Expert 1 promos (G5) as YGOScript:
//! `core/scripts/series2/g5/g5.ygo`. Beyond Thousand Eyes Bible:
//! `roll_die()` and `rolled()` (Skull Dice, Graceful Dice).

use duel_core::engine::PromptKind;
use duel_core::state::FieldCard;
use duel_core::*;

const DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/data/cards");

const GRACEFUL_DICE: CardId = 74137509;
const SKULL_DICE: CardId = 126218;

const SILVER_FANG: CardId = 90357090; // 1200 ATK, 800 DEF
const BLUE_EYES: CardId = 89631139; // 3000 ATK, 2500 DEF
const CELTIC_GUARDIAN: CardId = 91152256; // 1400 ATK, 1200 DEF

fn db() -> CardDb {
    let mut db = CardDb::load(format!("{DIR}/cards.db")).unwrap();
    db.load_scripts_from(DIR).unwrap();
    db
}

/// Player 0 in Main Phase 1 of turn 1 holding `hand`, the duel seeded with
/// `seed`; both Decks are Silver Fangs; player 1's hand is empty.
fn duel(hand: &[CardId], seed: u64) -> Duel {
    let cfg = DuelConfig { seed, ..DuelConfig::default() };
    let (mut d, _) = Duel::new(db(), [vec![SILVER_FANG; 40], vec![SILVER_FANG; 40]], cfg).unwrap();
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

/// Activate the card at `source` with no targets and pass until the chain
/// has resolved; every event on the way.
fn use_card(d: &mut Duel, source: CardRef) -> Vec<Event> {
    let mut events = d.apply(Action::Activate { source, targets: vec![] }).unwrap();
    while matches!(d.prompt().kind, PromptKind::Window { .. }) {
        events.extend(d.apply(Action::Pass).unwrap());
    }
    events
}

fn rolls(events: &[Event]) -> Vec<(PlayerId, u8)> {
    events
        .iter()
        .filter_map(|e| match e {
            Event::DiceRolled { player, result } => Some((*player, *result)),
            _ => None,
        })
        .collect()
}

fn stats(d: &Duel, p: PlayerId, z: usize) -> (i32, i32) {
    let r = CardRef::monster(p, z);
    (d.atk(r), d.def(r))
}

/// On to the next turn's Main Phase 1.
fn next_turn(d: &mut Duel) {
    let turn = d.turn;
    while d.turn == turn {
        while matches!(d.prompt().kind, PromptKind::Window { .. }) {
            d.apply(Action::Pass).unwrap();
        }
        let a = if d.phase == Phase::End { Action::EndTurn } else { Action::NextPhase };
        d.apply(a).unwrap();
    }
    while d.phase != Phase::Main1 {
        d.apply(Action::NextPhase).unwrap();
    }
}

#[test]
fn g5_dice_load() {
    let db = db();
    for id in [GRACEFUL_DICE, SKULL_DICE] {
        assert_eq!(db.get(id).unwrap().effects.len(), 1, "{id}");
    }
}

#[test]
fn graceful_dice_needs_a_face_up_monster_of_yours() {
    let mut d = duel(&[GRACEFUL_DICE], 1);
    let dice = hand_ref(&d, 0, GRACEFUL_DICE);
    assert!(options_at(&d, dice).is_empty(), "no monsters");
    place(&mut d, 1, 2, BLUE_EYES, Position::FaceUpAttack);
    assert!(options_at(&d, dice).is_empty(), "only the opponent's");
    place(&mut d, 0, 2, SILVER_FANG, Position::FaceDownDefense);
    assert!(options_at(&d, dice).is_empty(), "a Set monster isn't face-up");
    place(&mut d, 0, 1, SILVER_FANG, Position::FaceUpAttack);
    assert_eq!(options_at(&d, dice), vec![Vec::<CardRef>::new()]);
}

#[test]
fn graceful_dice_rolls_and_boosts_only_your_monsters_until_the_end_of_the_turn() {
    let mut d = duel(&[GRACEFUL_DICE], 3);
    place(&mut d, 0, 2, SILVER_FANG, Position::FaceUpAttack);
    place(&mut d, 0, 1, BLUE_EYES, Position::FaceUpDefense);
    place(&mut d, 1, 2, SILVER_FANG, Position::FaceUpAttack);
    let dice = hand_ref(&d, 0, GRACEFUL_DICE);
    let events = use_card(&mut d, dice);
    let [(0, n)] = rolls(&events)[..] else { panic!("one roll by player 0: {events:?}") };
    assert!((1..=6).contains(&n));
    let n = n as i32 * 100;
    assert_eq!(stats(&d, 0, 2), (1200 + n, 800 + n));
    assert_eq!(stats(&d, 0, 1), (3000 + n, 2500 + n));
    assert_eq!(stats(&d, 1, 2), (1200, 800), "the opponent's are left alone");
    assert!(d.players[0].graveyard.contains(&GRACEFUL_DICE));
    next_turn(&mut d);
    assert_eq!(stats(&d, 0, 2), (1200, 800), "until the end of this turn");
    assert_eq!(stats(&d, 0, 1), (3000, 2500));
}

#[test]
fn skull_dice_lowers_only_the_opponents_monsters() {
    let mut d = duel(&[], 5);
    set_st(&mut d, 0, 0, SKULL_DICE);
    place(&mut d, 0, 2, SILVER_FANG, Position::FaceUpAttack);
    let trap = CardRef::spell_trap(0, 0);
    assert!(options_at(&d, trap).is_empty(), "no face-up monster of theirs");
    place(&mut d, 1, 2, BLUE_EYES, Position::FaceUpAttack);
    place(&mut d, 1, 1, SILVER_FANG, Position::FaceUpAttack);
    let events = use_card(&mut d, trap);
    let [(0, n)] = rolls(&events)[..] else { panic!("one roll by player 0: {events:?}") };
    let n = n as i32 * 100;
    assert_eq!(stats(&d, 1, 2), (3000 - n, 2500 - n));
    assert_eq!(stats(&d, 1, 1), (1200 - n, 800 - n));
    assert_eq!(stats(&d, 0, 2), (1200, 800), "yours are left alone");
    next_turn(&mut d);
    assert_eq!(stats(&d, 1, 2), (3000, 2500), "until the end of this turn");
}

#[test]
fn the_same_seed_rolls_the_same() {
    let roll = |seed: u64| {
        let mut d = duel(&[GRACEFUL_DICE], seed);
        place(&mut d, 0, 2, SILVER_FANG, Position::FaceUpAttack);
        let dice = hand_ref(&d, 0, GRACEFUL_DICE);
        let events = use_card(&mut d, dice);
        rolls(&events)[0].1
    };
    let first: Vec<u8> = (0..12).map(roll).collect();
    assert_eq!(first, (0..12).map(roll).collect::<Vec<_>>());
    assert!(first.iter().any(|&n| n != first[0]), "different seeds roll differently: {first:?}");
}

/// Player 0's monster in zone 2 attacks player 1's in zone 2, player 1
/// holding a Set `dice` from an earlier turn: what the basic AI does in the
/// window.
fn ai_answer(attacker: CardId, defender: CardId, dice: CardId) -> Action {
    let mut d = duel(&[], 11);
    next_turn(&mut d);
    next_turn(&mut d);
    place(&mut d, 0, 2, attacker, Position::FaceUpAttack);
    place(&mut d, 1, 2, defender, Position::FaceUpAttack);
    set_st(&mut d, 1, 0, dice);
    d.apply(Action::NextPhase).unwrap();
    while matches!(d.prompt().kind, PromptKind::Window { .. }) {
        d.apply(Action::Pass).unwrap();
    }
    d.apply(Action::Attack { attacker: 2, target: AttackTarget::Monster(2) }).unwrap();
    assert_eq!(d.prompt().player, 1, "{:?}", d.prompt());
    let legal = d.legal_actions();
    let mut ai = RuleAgent::load(format!("{DIR}/../ai/basic.json")).unwrap();
    ai.choose(&d, &legal)
}

#[test]
fn the_ai_rolls_when_the_average_roll_wins_the_battle() {
    // 1400 against 1200: +350 on average keeps their monster and destroys
    // ours; -350 on ours leaves 1050 against their 1200.
    let graceful = Action::Activate { source: CardRef::spell_trap(1, 0), targets: vec![] };
    assert_eq!(ai_answer(CELTIC_GUARDIAN, SILVER_FANG, GRACEFUL_DICE), graceful);
    assert_eq!(ai_answer(CELTIC_GUARDIAN, SILVER_FANG, SKULL_DICE), graceful);
}

#[test]
fn the_ai_keeps_the_dice_when_the_average_roll_changes_nothing() {
    assert_eq!(ai_answer(BLUE_EYES, SILVER_FANG, GRACEFUL_DICE), Action::Pass);
    assert_eq!(ai_answer(BLUE_EYES, SILVER_FANG, SKULL_DICE), Action::Pass);
}

#[test]
fn no_roll_when_the_monsters_are_gone_on_resolution() {
    let mut d = duel(&[GRACEFUL_DICE], 9);
    place(&mut d, 0, 2, SILVER_FANG, Position::FaceUpAttack);
    let dice = hand_ref(&d, 0, GRACEFUL_DICE);
    d.apply(Action::Activate { source: dice, targets: vec![] }).unwrap();
    d.players[0].monsters[2] = None;
    let mut events = Vec::new();
    while matches!(d.prompt().kind, PromptKind::Window { .. }) {
        events.extend(d.apply(Action::Pass).unwrap());
    }
    assert!(rolls(&events).is_empty(), "{events:?}");
}
