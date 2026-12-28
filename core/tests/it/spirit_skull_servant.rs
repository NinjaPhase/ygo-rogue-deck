//! Skull Servant in a Duel (`docs/spirit/spirits/05_skull_servant.md`).

use super::*;
use duel_core::action::{GRAVE_HAND, GRAVE_TRIBUTE};

const SERVANT: CardId = 32274490; // zombie L1 300/200
const CLOWN: CardId = 92667214; // zombie L2 1350/0
const RYU: CardId = 57281778; // zombie L6 2400/2000
const DESPAIR: CardId = 71200730; // zombie L8 2800/3000
const NECROVALLEY: CardId = 47355498;
const SECOND: &str = "second_hand";

fn servant(ids: &[&str], hand: &[CardId]) -> Duel {
    mid_duel_as(SERVANT, &["zombie"], ids, hand)
}

fn fill(d: &mut Duel, ids: &[CardId]) {
    d.players[0].graveyard = ids.to_vec().into();
}

/// The Normal Summons from the GY: which card, its Tributes.
fn from_grave(d: &Duel) -> Vec<(CardId, Vec<usize>)> {
    d.legal_actions()
        .into_iter()
        .filter_map(|a| match a {
            Action::NormalSummon { hand_idx, tributes } if hand_idx >= GRAVE_HAND => Some((d.players[0].graveyard[hand_idx - GRAVE_HAND], tributes)),
            _ => None,
        })
        .collect()
}

fn rise(d: &mut Duel, i: usize, tributes: &[usize]) {
    d.apply(Action::NormalSummon { hand_idx: GRAVE_HAND + i, tributes: tributes.to_vec() }).unwrap();
    run(d);
}

#[test]
fn zombies_in_the_gy_are_normal_summoned_then_banished() {
    let mut d = servant(&[SECOND], &[DARK_HOLE, FANG]);
    fill(&mut d, &[FANG, CLOWN, POT, RYU]);
    assert_eq!(from_grave(&d), [(CLOWN, vec![])], "no Beast, no Tribute");
    assert!(d.legal_actions().iter().all(|a| !matches!(a, Action::SetMonster { hand_idx, .. } if *hand_idx >= GRAVE_HAND)), "no Set");
    rise(&mut d, 1, &[]);
    assert_eq!((monsters(&d, 0), d.players[0].graveyard.to_vec()), (vec![CLOWN], vec![FANG, POT, RYU]));
    assert_eq!(d.players[0].hand.len(), 2, "the hand is as it was");
    assert!(d.legal_actions().iter().all(|a| !matches!(a, Action::NormalSummon { .. } | Action::SetMonster { .. })), "it was the Normal Summon");
    cast(&mut d, DARK_HOLE);
    assert_eq!(d.players[0].banished.to_vec(), [CLOWN]);
}

#[test]
fn their_tributes_still_count() {
    let mut d = servant(&[SECOND], &[]);
    fill(&mut d, &[RYU, DESPAIR]);
    place(&mut d, 0, 2, FANG, ATT);
    assert_eq!(from_grave(&d), [(RYU, vec![2])]);
    place(&mut d, 0, 3, FANG, ATT);
    assert_eq!(from_grave(&d).len(), 3);
    rise(&mut d, 1, &[2, 3]);
    assert_eq!((monsters(&d, 0), d.players[0].graveyard.to_vec()), (vec![DESPAIR], vec![RYU, FANG, FANG]));
}

#[test]
fn a_tributed_one_is_banished_and_one_from_the_hand_isnt() {
    let mut d = servant(&[SECOND], &[RYU]);
    fill(&mut d, &[CLOWN]);
    rise(&mut d, 0, &[]);
    let z = zone_of(&d, 0, CLOWN);
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main1);
    let hand_idx = d.players[0].hand.iter().position(|&c| c == RYU).unwrap();
    d.apply(Action::NormalSummon { hand_idx, tributes: vec![z] }).unwrap();
    run(&mut d);
    assert_eq!(d.players[0].banished.to_vec(), [CLOWN]);
    d.players[0].hand = vec![DARK_HOLE].into();
    cast(&mut d, DARK_HOLE);
    assert!(d.players[0].graveyard.contains(&RYU));
}

#[test]
fn family_plot_pays_for_one_from_the_same_gy() {
    let mut d = servant(&[SECOND, "family_plot"], &[]);
    fill(&mut d, &[CLOWN, RYU, POT, SERVANT]);
    let g = |i: usize| GRAVE_TRIBUTE + i;
    let mut ryu: Vec<_> = from_grave(&d).into_iter().filter(|x| x.0 == RYU).map(|x| x.1).collect();
    ryu.sort();
    assert_eq!(ryu, [[g(0)], [g(3)]]);
    rise(&mut d, 1, &[g(3)]);
    assert_eq!((monsters(&d, 0), d.players[0].banished.to_vec(), d.players[0].graveyard.to_vec()), (vec![RYU], vec![SERVANT], vec![CLOWN, POT]));
}

#[test]
fn necrovalley_keeps_them_in_the_gy() {
    let mut d = servant(&[SECOND], &[]);
    fill(&mut d, &[CLOWN]);
    d.players[1].field_zone = Some(state::FieldCard::new(NECROVALLEY, Position::FaceUpAttack, 0));
    assert!(from_grave(&d).is_empty());
    let mut d = servant(&[], &[]);
    fill(&mut d, &[CLOWN]);
    assert!(from_grave(&d).is_empty(), "the passive's only");
}

#[test]
fn servants_grow_with_those_in_the_gy() {
    for (ids, each) in [(vec![SECOND], 500), (vec![SECOND, "crown_of_bones"], 1100)] {
        let mut d = servant(&ids, &[]);
        place(&mut d, 0, 0, SERVANT, ATT);
        place(&mut d, 0, 1, CLOWN, ATT);
        place(&mut d, 1, 0, SERVANT, ATT);
        fill(&mut d, &[SERVANT, CLOWN, SERVANT]);
        d.players[1].graveyard = vec![SERVANT].into();
        assert_eq!((atk(&d, 0, 0), atk(&d, 0, 1), atk(&d, 1, 0)), (300 + 2 * each, 1350, 300));
    }
}

#[test]
fn an_empty_deck_is_refilled_once() {
    let mut d = servant(&[SECOND], &[POT, POT]);
    fill(&mut d, &[CLOWN, FANG]);
    d.players[0].banished = vec![RYU].into();
    d.players[0].deck.clear();
    cast(&mut d, POT);
    assert!(!d.is_over());
    let p = &d.players[0];
    // Pot of Greed was still on the field: it isn't shuffled in.
    assert_eq!((p.hand.len(), p.deck.len(), p.graveyard.to_vec(), p.banished.len()), (3, 1, vec![POT], 0));
    cast(&mut d, POT);
    assert!(matches!(d.result, Some(DuelResult::Win { winner: 1, reason: WinReason::DeckOut })), "{:?}", d.result);
}

#[test]
fn it_waits_for_a_draw_and_for_cards_to_shuffle_in() {
    let mut d = servant(&[SECOND], &[POT]);
    fill(&mut d, &[CLOWN]);
    d.players[0].deck.truncate(2);
    cast(&mut d, POT);
    assert_eq!((d.players[0].deck.len(), d.players[0].graveyard.len()), (0, 2), "not before it is needed");
    let mut d = servant(&[SECOND], &[POT]);
    d.players[0].deck.clear();
    cast(&mut d, POT);
    assert!(d.is_over(), "nothing to shuffle in");
}

#[test]
fn a_draw_of_two_refills_between_the_cards() {
    let mut d = servant(&[SECOND], &[POT]);
    fill(&mut d, &[CLOWN, RYU]);
    d.players[0].deck = vec![FANG].into();
    cast(&mut d, POT);
    let p = &d.players[0];
    assert_eq!((p.hand.len(), p.hand[0], p.deck.len(), d.is_over()), (2, FANG, 1, false));
}

// ------------------------------------------------------------------- Buffs

#[test]
fn skeleton_crew_trades_a_card_for_a_spell_in_the_gy() {
    let mut d = servant(&["skeleton_crew"], &[FANG]);
    fill(&mut d, &[CLOWN]);
    assert!(options_at(&d, sigil(0)).is_empty(), "no Spell");
    fill(&mut d, &[CLOWN, POT]);
    use_sigil(&mut d, 0);
    run(&mut d);
    assert_eq!((d.players[0].hand.to_vec(), d.players[0].graveyard.to_vec()), (vec![POT], vec![CLOWN, FANG]));
    d.players[0].graveyard.push(duel_core::pile::Card::from(POT));
    assert!(options_at(&d, sigil(0)).is_empty(), "once per turn");
}

#[test]
fn beneath_notice_hides_a_servant_behind_another_zombie() {
    let seen = |mine: &[CardId]| {
        let mut d = servant(&["beneath_notice"], &[]);
        for (z, &id) in mine.iter().enumerate() {
            place(&mut d, 0, z, id, ATT);
        }
        place(&mut d, 1, 0, BLUE_EYES, ATT);
        next_turn(&mut d, Phase::Battle);
        attack_options(&d, 0)
    };
    assert_eq!(seen(&[SERVANT]), [AttackTarget::Monster(0)]);
    assert_eq!(seen(&[SERVANT, FANG]), [AttackTarget::Monster(0), AttackTarget::Monster(1)]);
    assert_eq!(seen(&[SERVANT, CLOWN]), [AttackTarget::Monster(1)]);
    assert!(seen(&[SERVANT, SERVANT]).is_empty(), "each hides the other, and no direct attack");
}

#[test]
fn humble_beginnings_is_two_tributes_for_a_zombie() {
    let mut d = servant(&["humble_beginnings", SECOND], &[DESPAIR, BLUE_EYES]);
    place(&mut d, 0, 0, SERVANT, ATT);
    fill(&mut d, &[DESPAIR]);
    let ways: Vec<Action> = d.legal_actions().into_iter().filter(|a| matches!(a, Action::NormalSummon { .. })).collect();
    assert_eq!(ways, [Action::NormalSummon { hand_idx: 0, tributes: vec![0] }, Action::NormalSummon { hand_idx: GRAVE_HAND, tributes: vec![0] }]);
}

// ----------------------------------------------------- Hidden achievements

#[test]
fn deed_a_servant_fells_a_giant() {
    // Skull Servant against 3000, against 2400, and another monster.
    for (mine, theirs, want) in [(SERVANT, BLUE_EYES, true), (SERVANT, RYU, false), (CLOWN, BLUE_EYES, false)] {
        let mut d = servant(&[], &[]);
        place(&mut d, 0, 0, mine, ATT);
        d.players[0].monsters[0].as_mut().unwrap().base_stats = Some([4000, 0]);
        place(&mut d, 1, 0, theirs, ATT);
        to_battle(&mut d);
        super::attack(&mut d, 0, AttackTarget::Monster(0));
        assert!(monsters(&d, 1).is_empty());
        assert_eq!(d.spirit_deeds(0), if want { vec!["servant_felled_a_giant"] } else { vec![] }, "{mine} {theirs}");
    }
}

#[test]
fn deed_a_servant_from_the_gy_wins() {
    for (from_gy, id, want) in [(true, SERVANT, true), (false, SERVANT, false), (true, CLOWN, false)] {
        let mut d = servant(&[SECOND], &[]);
        if from_gy {
            fill(&mut d, &[id]);
            rise(&mut d, 0, &[]);
        } else {
            place(&mut d, 0, 2, id, ATT);
        }
        let z = zone_of(&d, 0, id);
        to_battle(&mut d);
        d.players[1].lp = 100;
        super::attack(&mut d, z, AttackTarget::Direct);
        assert!(d.is_over());
        assert_eq!(d.spirit_deeds(0).contains(&"servant_overtime"), want, "{from_gy} {id}");
        // Bone to Pick takes one from anywhere; both are Level 3 or lower.
        assert_eq!(d.spirit_deeds(0).contains(&"servant_won"), id == SERVANT);
        assert!(d.spirit_deeds(0).contains(&"small_one_won"));
    }
}

/// Battle damage from an attacked "Skull Servant" wins too; a win by an
/// effect is no battle's, nor is the opponent's win yours.
#[test]
fn deed_a_servant_wins_when_attacked() {
    let mut d = servant(&[], &[]);
    place(&mut d, 0, 0, SERVANT, ATT);
    place(&mut d, 1, 0, CLOWN, ATT);
    d.players[0].monsters[0].as_mut().unwrap().base_stats = Some([4000, 0]);
    next_turn(&mut d, Phase::Main1);
    to_battle(&mut d);
    d.players[1].lp = 100;
    super::attack(&mut d, 0, AttackTarget::Monster(0));
    assert!(d.is_over());
    assert_eq!((d.spirit_deeds(0), d.spirit_deeds(1).len()), (vec!["small_one_won", "servant_won"], 0));
}

#[test]
fn deed_the_deck_is_refilled() {
    let mut d = servant(&[SECOND], &[POT]);
    fill(&mut d, &[CLOWN, RYU]);
    d.players[0].deck = vec![FANG, FANG].into();
    cast(&mut d, POT);
    assert!(d.spirit_deeds(0).is_empty());
    let mut d = servant(&[SECOND], &[POT]);
    fill(&mut d, &[CLOWN, RYU]);
    d.players[0].deck = vec![FANG].into();
    cast(&mut d, POT);
    assert_eq!(d.spirit_deeds(0), ["deck_refilled"]);
}
