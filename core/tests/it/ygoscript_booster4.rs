//! OCG Booster 4 as YGOScript: `core/scripts/series1/booster4/booster4.ygo`
//! (The Wicked Worm Beast, Cockroach Knight, Graceful Charity and Call of
//! the Grave; White Hole is left unimplemented: it needs protection from
//! destruction).

use duel_core::engine::PromptKind;
use duel_core::state::FieldCard;
use duel_core::*;

const DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/data/cards");

const THE_WICKED_WORM_BEAST: CardId = 6285791;
const COCKROACH_KNIGHT: CardId = 33413638;
const GRACEFUL_CHARITY: CardId = 79571449;
const WHITE_HOLE: CardId = 43487744;
const CALL_OF_THE_GRAVE: CardId = 16970158;

const SILVER_FANG: CardId = 90357090; // beast, 1200/800
const SUMMONED_SKULL: CardId = 70781052;
const MONSTER_REBORN: CardId = 83764718;
const DARK_HOLE: CardId = 53129443;

fn db() -> CardDb {
    let mut db = CardDb::load(format!("{DIR}/cards.db")).unwrap();
    db.load_scripts_from(DIR).unwrap();
    db
}

/// Player 0 in Main Phase 1 of turn 1 holding `hand`; player 1's hand is empty.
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

fn set_trap(d: &mut Duel, p: PlayerId, zone: usize, id: CardId) {
    d.players[p].spell_traps[zone] = Some(FieldCard::new(id, Position::FaceDownDefense, 0));
}

fn monster(d: &Duel, p: PlayerId, z: usize) -> Option<CardId> {
    d.players[p].monsters[z].as_ref().map(|m| m.card)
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

/// Pass every open window; a pick takes its first card.
fn pass_windows(d: &mut Duel) {
    loop {
        match d.prompt().kind {
            PromptKind::Window { .. } => {
                d.apply(Action::Pass).unwrap();
            }
            PromptKind::Pick { .. } => {
                let pick = d.legal_actions().into_iter().find(|a| matches!(a, Action::Pick { .. })).unwrap();
                d.apply(pick).unwrap();
            }
            _ => return,
        }
    }
}

/// The trigger waiting, if any: activate it with its first choice.
fn use_trigger(d: &mut Duel) -> bool {
    let PromptKind::ChooseTargets { source } = d.prompt().kind else { return false };
    let targets = options_at(d, source).into_iter().next().unwrap_or_default();
    d.apply(Action::Activate { source, targets }).unwrap();
    pass_windows(d);
    true
}

/// On to the End Phase of this turn, using every trigger on the way.
fn to_end_phase(d: &mut Duel) {
    while d.phase != Phase::End {
        pass_windows(d);
        while use_trigger(d) {}
        d.apply(Action::NextPhase).unwrap();
    }
    pass_windows(d);
}

/// Over to the next turn's Main Phase 1.
fn next_turn(d: &mut Duel) {
    let turn = d.turn;
    while d.turn == turn {
        pass_windows(d);
        while use_trigger(d) {}
        let a = if d.phase == Phase::End { Action::EndTurn } else { Action::NextPhase };
        d.apply(a).unwrap();
    }
    while d.phase != Phase::Main1 {
        pass_windows(d);
        while use_trigger(d) {}
        d.apply(Action::NextPhase).unwrap();
    }
}

#[test]
fn booster4s_cards_load() {
    let db = db();
    for id in [THE_WICKED_WORM_BEAST, COCKROACH_KNIGHT, GRACEFUL_CHARITY, CALL_OF_THE_GRAVE] {
        assert_eq!(db.get(id).unwrap().effects.len(), 1, "{id}");
    }
    assert!(db.get(WHITE_HOLE).unwrap().unimplemented);
}

#[test]
fn the_wicked_worm_beast_returns_to_its_owners_hand_in_its_controllers_end_phase() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, THE_WICKED_WORM_BEAST, Position::FaceUpAttack);
    to_end_phase(&mut d);
    assert!(use_trigger(&mut d), "its mandatory trigger");
    assert_eq!(monster(&d, 0, 0), None);
    assert_eq!(d.players[0].hand.iter().filter(|&&c| c == THE_WICKED_WORM_BEAST).count(), 1);
}

#[test]
fn the_wicked_worm_beast_stays_through_the_opponents_end_phase() {
    let mut d = duel(&[]);
    place(&mut d, 1, 0, THE_WICKED_WORM_BEAST, Position::FaceUpAttack);
    // Their copy isn't returned in my End Phase.
    to_end_phase(&mut d);
    assert_eq!(monster(&d, 1, 0), Some(THE_WICKED_WORM_BEAST));
    next_turn(&mut d);
    // It is in theirs.
    to_end_phase(&mut d);
    assert!(use_trigger(&mut d));
    assert_eq!(monster(&d, 1, 0), None);
    assert!(d.players[1].hand.contains(&THE_WICKED_WORM_BEAST));
}

#[test]
fn the_wicked_worm_beast_set_face_down_is_not_returned() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, THE_WICKED_WORM_BEAST, Position::FaceDownDefense);
    to_end_phase(&mut d);
    while use_trigger(&mut d) {}
    assert_eq!(monster(&d, 0, 0), Some(THE_WICKED_WORM_BEAST));
}

#[test]
fn cockroach_knight_returns_to_the_top_of_the_deck_when_sent_to_the_graveyard() {
    // Graceful Charity draws 3, then discards 2: the first pick is the Knight.
    let mut d = duel(&[GRACEFUL_CHARITY, COCKROACH_KNIGHT]);
    d.apply(Action::Activate { source: CardRef::hand(0, 0), targets: vec![] }).unwrap();
    pass_windows(&mut d);
    while use_trigger(&mut d) {}
    assert!(!d.players[0].graveyard.contains(&COCKROACH_KNIGHT));
    assert_eq!(d.players[0].deck.last(), Some(&COCKROACH_KNIGHT));
    assert!(d.players[0].graveyard.contains(&GRACEFUL_CHARITY));
}

#[test]
fn cockroach_knight_destroyed_on_the_field_returns_to_the_top_of_the_deck() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, COCKROACH_KNIGHT, Position::FaceUpAttack);
    d.players[0].hand = vec![DARK_HOLE].into();
    d.apply(Action::Activate { source: CardRef::hand(0, 0), targets: vec![] }).unwrap();
    pass_windows(&mut d);
    while use_trigger(&mut d) {}
    assert_eq!(monster(&d, 0, 0), None);
    assert_eq!(d.players[0].deck.last(), Some(&COCKROACH_KNIGHT));
    assert!(!d.players[0].graveyard.contains(&COCKROACH_KNIGHT));
}

#[test]
fn graceful_charity_draws_3_then_discards_2() {
    let mut d = duel(&[GRACEFUL_CHARITY, SUMMONED_SKULL]);
    let deck = d.players[0].deck.len();
    d.apply(Action::Activate { source: CardRef::hand(0, 0), targets: vec![] }).unwrap();
    pass_windows(&mut d);
    assert_eq!(d.players[0].deck.len(), deck - 3);
    // Hand: Summoned Skull + 3 drawn, minus the 2 discarded.
    assert_eq!(d.players[0].hand.len(), 2);
    assert_eq!(d.players[0].graveyard.len(), 3, "Graceful Charity and 2 discards");
}

#[test]
fn call_of_the_grave_negates_their_monster_reborn() {
    let mut d = duel(&[]);
    set_trap(&mut d, 0, 0, CALL_OF_THE_GRAVE);
    d.players[1].graveyard.push(SUMMONED_SKULL.into());
    next_turn(&mut d);
    d.players[1].hand = vec![MONSTER_REBORN].into();
    let trap = CardRef::spell_trap(0, 0);
    assert!(options_at(&d, trap).is_empty(), "nothing to answer yet");
    d.apply(Action::Activate { source: CardRef::hand(1, 0), targets: vec![CardRef::grave(1, 0)] }).unwrap();
    assert_eq!(options_at(&d, trap), vec![Vec::<CardRef>::new()]);
    d.apply(Action::Activate { source: trap, targets: vec![] }).unwrap();
    pass_windows(&mut d);
    assert!((0..5).all(|z| monster(&d, 1, z).is_none()), "Monster Reborn did nothing");
    assert!(d.players[1].graveyard.contains(&SUMMONED_SKULL));
    assert!(d.players[1].graveyard.contains(&MONSTER_REBORN));
}

#[test]
fn call_of_the_grave_answers_only_monster_reborn() {
    let mut d = duel(&[]);
    set_trap(&mut d, 0, 0, CALL_OF_THE_GRAVE);
    place(&mut d, 0, 0, SILVER_FANG, Position::FaceUpAttack);
    next_turn(&mut d);
    d.players[1].hand = vec![DARK_HOLE].into();
    d.apply(Action::Activate { source: CardRef::hand(1, 0), targets: vec![] }).unwrap();
    assert!(options_at(&d, CardRef::spell_trap(0, 0)).is_empty());
}
