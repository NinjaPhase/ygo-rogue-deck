//! Later cards Rogue Mode uses, scripted after the two batches: Gold
//! Sarcophagus, Batteryman Micro-Cell, Mist Archfiend, Tour of Doom and
//! Cybernetic Zone.
use super::ygoscript_rogue_s4::*;
use super::ygoscript_the_new_ruler::*;
use duel_core::state::FieldCard;
use duel_core::*;

const METAL_DRAGON: CardId = 9293977; // machine fusion 1850

fn hand0() -> CardRef {
    CardRef::hand(0, 0)
}

fn banished(d: &Duel, p: PlayerId) -> Vec<CardId> {
    d.players[p].banished.iter().copied().collect()
}

#[test]
fn gold_sarcophagus_returns_the_card_in_the_second_standby_phase() {
    let mut d = duel(&[GOLD_SARCOPHAGUS]);
    d.players[0].deck = std::iter::once(BLUE_EYES_WHITE_DRAGON).chain(std::iter::repeat_n(SILVER_FANG, 10)).collect::<Vec<_>>().into();
    play(&mut d, hand0(), |_| true);
    let gone = banished(&d, 0);
    assert_eq!(gone.len(), 1);
    let card = gone[0];
    assert!(in_grave(&d, 0, GOLD_SARCOPHAGUS));
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main1);
    assert_eq!(banished(&d, 0), vec![card], "the 1st Standby Phase");
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main1);
    assert!(d.players[0].hand.contains(&card), "the 2nd Standby Phase");
    assert!(banished(&d, 0).is_empty());
}

#[test]
fn batteryman_micro_cell_summons_a_batteryman_when_flipped() {
    let mut d = duel(&[]);
    d.players[0].deck = vec![BATTERYMAN_MICRO_CELL, BATTERYMAN_C, BATTERYMAN_CHARGER].into();
    place(&mut d, 0, 0, BATTERYMAN_MICRO_CELL, Position::FaceDownDefense);
    d.players[0].monsters[0].as_mut().unwrap().placed_turn = 0;
    flip(&mut d, 0);
    // Level 4 or lower, not itself: only Batteryman C.
    assert!(monsters(&d, 0).contains(&BATTERYMAN_C), "{:?}", monsters(&d, 0));
    assert!(!monsters(&d, 0).contains(&BATTERYMAN_CHARGER));
}

#[test]
fn batteryman_micro_cell_draws_only_once_it_has_been_flipped() {
    for flipped in [false, true] {
        let mut d = third(&[]);
        atk_pos(&mut d, 0, 0, BLUE_EYES_WHITE_DRAGON);
        atk_pos(&mut d, 1, 0, BATTERYMAN_MICRO_CELL);
        if flipped {
            d.players[1].monsters[0].as_mut().unwrap().flipped_turn = Some(1);
        }
        let hand = d.players[1].hand.len();
        fight(&mut d, 0, 0);
        assert!(in_grave(&d, 1, BATTERYMAN_MICRO_CELL));
        assert_eq!(d.players[1].hand.len(), hand + flipped as usize, "flipped: {flipped}");
    }
}

#[test]
fn mist_archfiend_is_summoned_without_tributes_and_destroys_itself() {
    let mut d = duel(&[MIST_ARCHFIEND]);
    let actions = d.legal_actions();
    assert!(actions.contains(&Action::NormalSummon { hand_idx: 0, tributes: vec![] }));
    assert!(!actions.contains(&Action::SetMonster { hand_idx: 0, tributes: vec![] }), "not Set without Tributes");
    summon(&mut d, vec![]);
    run(&mut d);
    to_phase(&mut d, Phase::End);
    run(&mut d);
    assert!(in_grave(&d, 0, MIST_ARCHFIEND));
    assert_eq!(lp(&d)[0], 7000);
}

#[test]
fn mist_archfiend_tribute_summoned_stays() {
    let mut d = duel(&[MIST_ARCHFIEND]);
    atk_pos(&mut d, 0, 0, SILVER_FANG);
    summon(&mut d, vec![0]);
    run(&mut d);
    to_phase(&mut d, Phase::End);
    run(&mut d);
    assert!(monsters(&d, 0).contains(&MIST_ARCHFIEND));
    assert_eq!(lp(&d)[0], 8000);
}

#[test]
fn tour_of_doom_locks_the_opponents_or_its_users_normal_summons() {
    let mut seen = [false, false];
    for seed in 0..40 {
        let mut d = seeded(&[], seed);
        d.players[0].spell_traps[0] = Some(FieldCard::new(TOUR_OF_DOOM, Position::FaceUpAttack, 0));
        // Player 1's turn: the coin is tossed in their Standby Phase.
        next_turn(&mut d, Phase::Main1);
        d.players[1].hand = vec![SILVER_FANG].into();
        let actions = d.legal_actions();
        let heads = !actions.iter().any(|a| matches!(a, Action::NormalSummon { .. }));
        if heads {
            assert!(actions.iter().any(|a| matches!(a, Action::SetMonster { .. })), "a Set is still allowed");
            seen[0] = true;
        } else {
            // Tails: its user can't Normal Summon in their next turn.
            next_turn(&mut d, Phase::Main1);
            d.players[0].hand = vec![SILVER_FANG].into();
            let mine = d.legal_actions();
            assert!(!mine.iter().any(|a| matches!(a, Action::NormalSummon { .. })));
            assert!(mine.iter().any(|a| matches!(a, Action::SetMonster { .. })));
            seen[1] = true;
        }
    }
    assert_eq!(seen, [true, true], "both faces of the coin");
}

#[test]
fn cybernetic_zone_returns_the_fusion_doubled_then_destroys_it() {
    let mut d = duel(&[CYBERNETIC_ZONE]);
    atk_pos(&mut d, 0, 0, METAL_DRAGON);
    let base = atk(&d, 0, 0);
    play(&mut d, hand0(), any);
    assert_eq!(banished(&d, 0), vec![METAL_DRAGON]);
    to_phase(&mut d, Phase::End);
    run(&mut d);
    let z = (0..5).find(|&z| monster(&d, 0, z) == Some(METAL_DRAGON)).expect("back on the field");
    assert_eq!(atk(&d, 0, z), base * 2);
    next_turn(&mut d, Phase::Main1);
    assert_eq!(monster(&d, 0, z), Some(METAL_DRAGON), "the opponent's Standby Phase doesn't count");
    next_turn(&mut d, Phase::Main1);
    assert!(in_grave(&d, 0, METAL_DRAGON), "destroyed in its controller's next Standby Phase");
}

#[test]
fn cybernetic_zone_needs_a_machine_fusion() {
    let mut d = duel(&[CYBERNETIC_ZONE]);
    atk_pos(&mut d, 0, 0, SILVER_FANG);
    assert!(options_at(&d, hand0()).is_empty());
}
