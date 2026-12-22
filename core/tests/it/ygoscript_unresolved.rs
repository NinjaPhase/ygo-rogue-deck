//! A Continuous Spell or Trap does nothing before its activation resolves
//! (rule `continuous-from-resolution`).

use crate::ygoscript_the_new_ruler::*;
use duel_core::*;

const ROYAL_DECREE: CardId = 51452091;
const DUST_TORNADO: CardId = 60082869;
const DARK_HOLE: CardId = 53129443;

/// Player 0 activates the Set `card`, player 1 answers with `answer` on it.
fn answered(card: CardId, answer: CardId) -> Duel {
    let mut d = third(&[]);
    set_trap(&mut d, 0, 0, card);
    set_trap(&mut d, 1, 0, answer);
    start(&mut d, st(0, 0), any);
    assert!(respond(&mut d, st(1, 0), |t| t == [st(0, 0)]), "chained to it");
    run(&mut d);
    d
}

#[test]
fn imperial_order_does_not_negate_the_typhoon_chained_to_it() {
    let d = answered(IMPERIAL_ORDER, MYSTICAL_SPACE_TYPHOON);
    assert!(d.players[0].graveyard.contains(&IMPERIAL_ORDER));
}

#[test]
fn royal_decree_does_not_negate_the_trap_chained_to_it() {
    let d = answered(ROYAL_DECREE, DUST_TORNADO);
    assert!(d.players[0].graveyard.contains(&ROYAL_DECREE));
}

/// Chained, it resolves first, and negates what is under it.
#[test]
fn imperial_order_chained_to_a_spell_negates_it() {
    let mut d = theirs(&[], &[DARK_HOLE]);
    atk_pos(&mut d, 0, 0, SILVER_FANG);
    set_trap(&mut d, 0, 0, IMPERIAL_ORDER);
    start(&mut d, CardRef::hand(1, 0), any);
    assert!(respond(&mut d, st(0, 0), any));
    run(&mut d);
    assert_eq!(monsters(&d, 0), [SILVER_FANG]);
}

/// Resolved, it negates as ever.
#[test]
fn imperial_order_once_resolved_negates_spells() {
    let mut d = third(&[DARK_HOLE]);
    atk_pos(&mut d, 0, 0, SILVER_FANG);
    set_trap(&mut d, 0, 0, IMPERIAL_ORDER);
    play(&mut d, st(0, 0), any);
    play(&mut d, CardRef::hand(0, 0), any);
    assert_eq!(monsters(&d, 0), [SILVER_FANG]);
}

/// From the hand too: "Umi" gives nothing while the opponent may answer it.
#[test]
fn umi_boosts_once_it_resolves() {
    let mut d = third(&[UMI]);
    atk_pos(&mut d, 0, 0, SEVEN_COLORED_FISH);
    set_trap(&mut d, 1, 0, MYSTICAL_SPACE_TYPHOON);
    start(&mut d, CardRef::hand(0, 0), any);
    assert!(!d.chain().is_empty());
    assert_eq!(d.atk(m(0, 0)), 1800);
    let mut kept = d.clone();
    while !kept.chain().is_empty() {
        kept.apply(Action::Pass).unwrap();
    }
    assert_eq!(kept.atk(m(0, 0)), 2000);
}

/// Prohibition's name can still be used on the chain it is activated in.
#[test]
fn prohibition_bars_nothing_before_it_resolves() {
    let mut d = third(&[PROHIBITION]);
    set_trap(&mut d, 1, 0, DUST_TORNADO);
    let mut named = d.clone();
    start(&mut d, CardRef::hand(0, 0), any);
    assert!(respond(&mut d, st(1, 0), any), "nothing named yet");
    run(&mut d);
    assert!(d.players[0].graveyard.contains(&PROHIBITION));
    play(&mut named, CardRef::hand(0, 0), any);
    assert!(!named.players[0].graveyard.contains(&PROHIBITION));
}

const UMI: CardId = 22702055;
const SEVEN_COLORED_FISH: CardId = 23771716;
const PROHIBITION: CardId = 43711255;
