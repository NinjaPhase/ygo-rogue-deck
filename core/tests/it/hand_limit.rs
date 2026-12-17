//! The hand size limit: when a turn ends with more cards in hand than the
//! limit, its player chooses which cards to discard down to it.

use duel_core::engine::PromptKind;
use duel_core::state::HAND_LIMIT;
use duel_core::*;

use crate::effect_helpers::*;

const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/..");
const CELTIC: CardId = 91152256;
const MYSTICAL_ELF: CardId = 15025844;
const FERAL_IMP: CardId = 41392891;
const KURIBOH: CardId = 40640057;
const DARK_HOLE: CardId = 53129443;
const RAIGEKI: CardId = 12580477;
const BABY_DRAGON: CardId = 88819587;

const EIGHT: [CardId; 8] = [CELTIC, SILVER_FANG, MYSTICAL_ELF, FERAL_IMP, BABY_DRAGON, KURIBOH, DARK_HOLE, RAIGEKI];

fn to_end(d: &mut Duel) {
    while d.phase != Phase::End {
        d.apply(Action::NextPhase).unwrap();
    }
}

fn picking(d: &Duel) -> bool {
    matches!(d.prompt().kind, PromptKind::Pick { .. })
}

#[test]
fn ending_the_turn_over_the_limit_asks_which_cards_to_discard() {
    let mut d = duel(&EIGHT);
    to_end(&mut d);
    // Entering the End Phase discards nothing: the limit is checked as the
    // turn ends.
    assert_eq!(d.players[0].hand.len(), 8);
    d.apply(Action::EndTurn).unwrap();
    assert!(picking(&d), "the discard is asked: {:?}", d.prompt().kind);
    assert_eq!(d.prompt().player, 0);
    assert_eq!(d.turn, 1, "the turn waits for the discard");
    assert_eq!(picks(&d).len(), 8, "any card in the hand");
    let progress = d.pick_progress().unwrap();
    assert_eq!((progress.min, progress.max), (2, 2));
    assert_eq!(d.pick_prompt(), Some(("Discard 2 cards to end your turn", false)));
    assert_eq!(d.hand_limit_discard(), Some((HAND_LIMIT, 8)));

    // Mystical Elf, then Dark Hole: the hand stays whole between picks.
    d.apply(Action::Pick { card: CardRef::hand(0, 2) }).unwrap();
    assert_eq!(d.players[0].hand.len(), 8);
    assert!(!picks(&d).contains(&CardRef::hand(0, 2)), "a card is picked once");
    assert_eq!(d.hand_limit_discard(), Some((HAND_LIMIT, 8)));
    let ev = d.apply(Action::Pick { card: CardRef::hand(0, 6) }).unwrap();

    let mut gone = grave(&d, 0);
    gone.sort();
    let mut want = vec![MYSTICAL_ELF, DARK_HOLE];
    want.sort();
    assert_eq!(gone, want, "the cards picked, not the oldest");
    assert_eq!(d.players[0].hand, vec![CELTIC, SILVER_FANG, FERAL_IMP, BABY_DRAGON, KURIBOH, RAIGEKI]);
    assert_eq!(ev.iter().filter(|e| matches!(e, Event::Discard { player: 0, .. })).count(), 2);
    assert_eq!((d.turn, d.turn_player), (2, 1), "then the turn ends");
}

#[test]
fn one_card_over_asks_for_one() {
    let mut d = duel(&EIGHT[..7]);
    to_end(&mut d);
    d.apply(Action::EndTurn).unwrap();
    assert_eq!(d.pick_prompt(), Some(("Discard 1 card to end your turn", false)));
    d.apply(Action::Pick { card: CardRef::hand(0, 0) }).unwrap();
    assert_eq!(grave(&d, 0), vec![CELTIC]);
    assert_eq!(d.turn, 2);
}

#[test]
fn at_the_limit_the_turn_just_ends() {
    let mut d = duel(&EIGHT[..HAND_LIMIT]);
    to_end(&mut d);
    d.apply(Action::EndTurn).unwrap();
    assert!(!picking(&d));
    assert_eq!(d.turn, 2);
    assert!(grave(&d, 0).is_empty());
}

#[test]
fn cards_added_in_the_end_phase_count() {
    let mut d = duel(&EIGHT[..HAND_LIMIT]);
    to_end(&mut d);
    // Added once the End Phase has begun (as an End Phase effect would).
    d.players[0].hand.push(KURIBOH);
    d.apply(Action::EndTurn).unwrap();
    assert!(picking(&d), "7 cards when the turn ends");
    assert_eq!(d.pick_progress().map(|p| p.max), Some(1));
}

#[test]
fn a_raised_limit_is_respected() {
    let mut d = duel(&EIGHT);
    d.players[0].hand_limit = Some(8);
    to_end(&mut d);
    d.apply(Action::EndTurn).unwrap();
    assert!(!picking(&d));
    assert_eq!(d.players[0].hand.len(), 8);
}

#[test]
fn the_ai_discards_its_own_cards() {
    let mut d = duel(&[]);
    let mut ai = RuleAgent::load(format!("{ROOT}/assets/data/ai/basic.json")).unwrap();
    // Turn 1 passes; player 1 holds 8 at the end of turn 2.
    to_end(&mut d);
    d.apply(Action::EndTurn).unwrap();
    d.players[1].hand = EIGHT.to_vec();
    let mut picked = 0;
    for _ in 0..200 {
        if d.turn == 3 {
            break;
        }
        let legal = d.legal_actions();
        if picking(&d) {
            assert_eq!(d.prompt().player, 1);
            picked += 1;
            let a = ai.choose(&d, &legal);
            d.apply(a).unwrap();
            continue;
        }
        let a = [Action::Pass, Action::NextPhase, Action::EndTurn].into_iter().find(|a| legal.contains(a)).unwrap();
        d.apply(a).unwrap();
    }
    assert_eq!(d.turn, 3);
    assert!(picked >= 2, "the AI picked its discards");
    // 8 cards (given after their draw), down to 6.
    assert_eq!(d.players[1].hand.len(), HAND_LIMIT);
}
