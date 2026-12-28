//! Pumpking the King of Ghosts in a Duel
//! (`docs/spirit/spirits/09_pumpking_the_king_of_ghosts.md`).

use super::*;

const PUMPKING: CardId = 29155212; // zombie L6 1800/2000
const CASTLE: CardId = 62121; // fiend L4 920/1930
const DANDYLION: CardId = 15341821; // plant L3 300/300
const POISON: CardId = 40320754; // Lord Poison, plant L4 1500/1000
const SERVANT: CardId = 32274490; // zombie L1 300/200
const CLOWN: CardId = 92667214; // zombie L2 1350/0
const LADY: CardId = 26495087; // zombie L4 1550/1550
const RYU: CardId = 57281778; // zombie L6 2400/2000
const DESPAIR: CardId = 71200730; // zombie L8
const TOKEN: CardId = 190000062;
const REBORN: CardId = 83764718;
const TRAP_HOLE: CardId = 4206964;
const PATCH: &str = "haunted_patch";

fn king(ids: &[&str], hand: &[CardId]) -> Duel {
    mid_duel_as(PUMPKING, &["zombie", "plant"], ids, hand)
}

fn fill(d: &mut Duel, ids: &[CardId]) {
    d.players[0].graveyard = ids.to_vec().into();
}

fn top(d: &mut Duel, id: CardId) {
    d.players[0].deck.push(duel_core::pile::Card::from(id));
}

#[test]
fn a_destroyed_plant_lets_out_a_zombie_up_to_3_levels_higher() {
    let mut d = king(&[PATCH], &[DARK_HOLE, DARK_HOLE]);
    place(&mut d, 0, 0, DANDYLION, ATT);
    fill(&mut d, &[DESPAIR, RYU, FANG]);
    activate(&mut d, DARK_HOLE, vec![]);
    playing_out(&mut d, true);
    assert!(monsters(&d, 0).contains(&RYU) && !monsters(&d, 0).contains(&DESPAIR), "{:?}", monsters(&d, 0));
    assert_eq!(monsters(&d, 0).len(), 3, "and its 2 Tokens");
    fill(&mut d, &[CLOWN]);
    activate(&mut d, DARK_HOLE, vec![]);
    playing_out(&mut d, true);
    assert!(monsters(&d, 0).is_empty(), "once per turn");
}

#[test]
fn a_token_counts_and_a_zombie_doesnt() {
    for (id, back) in [(TOKEN, true), (FANG, false), (CLOWN, false)] {
        let mut d = king(&[PATCH], &[DARK_HOLE]);
        place(&mut d, 0, 0, id, ATT);
        fill(&mut d, &[LADY]);
        activate(&mut d, DARK_HOLE, vec![]);
        playing_out(&mut d, true);
        assert_eq!(monsters(&d, 0) == [LADY], back, "{id}");
    }
    // The opponent's Plant.
    let mut d = king(&[PATCH], &[DARK_HOLE]);
    place(&mut d, 1, 0, POISON, ATT);
    fill(&mut d, &[LADY]);
    activate(&mut d, DARK_HOLE, vec![]);
    playing_out(&mut d, true);
    assert!(monsters(&d, 0).is_empty());
}

#[test]
fn a_tributed_plant_lets_one_out_beside_the_summoned_monster() {
    let mut d = king(&[PATCH], &[RYU]);
    place(&mut d, 0, 0, TOKEN, ATT);
    fill(&mut d, &[LADY]);
    d.apply(Action::NormalSummon { hand_idx: 0, tributes: vec![0] }).unwrap();
    playing_out(&mut d, true);
    let mut m = monsters(&d, 0);
    m.sort_unstable();
    assert_eq!(m, [LADY, RYU]);
}

#[test]
fn a_plant_lost_in_battle_counts_and_no_is_an_answer() {
    for yes in [true, false] {
        let mut d = king(&[PATCH], &[]);
        place(&mut d, 0, 0, POISON, ATT);
        place(&mut d, 1, 0, BLUE_EYES, ATT);
        fill(&mut d, &[LADY]);
        d.players[1].graveyard = vec![CLOWN].into();
        to_battle(&mut d);
        d.apply(Action::Attack { attacker: 0, target: AttackTarget::Monster(0) }).unwrap();
        pass_windows(&mut d);
        assert!(d.legal_actions().contains(&Action::Pass), "{:?}", d.prompt());
        if !yes {
            d.apply(Action::Pass).unwrap();
        }
        let ev = playing_out(&mut d, yes);
        assert_eq!(monsters(&d, 0).contains(&LADY), yes, "{ev:?}");
    }
}

// ------------------------------------------------------------------- Buffs

#[test]
fn plants_vs_zombies_gives_the_winner_the_losers_atk() {
    let mut d = king(&["plants_vs_zombies"], &[]);
    place(&mut d, 0, 0, POISON, ATT);
    assert!(options_at(&d, sigil(0)).is_empty(), "no Zombie");
    place(&mut d, 0, 1, LADY, ATT);
    use_sigil(&mut d, 0);
    run(&mut d);
    assert_eq!((monsters(&d, 0), atk(&d, 0, 1)), (vec![LADY], 1550 + 1500));
    next_turn(&mut d, Phase::Main1);
    assert_eq!(atk(&d, 0, 1), 1550);
    // The Zombie is weaker.
    let mut d = king(&["plants_vs_zombies"], &[]);
    place(&mut d, 0, 0, POISON, ATT);
    place(&mut d, 0, 1, CLOWN, ATT);
    use_sigil(&mut d, 0);
    run(&mut d);
    assert_eq!((monsters(&d, 0), atk(&d, 0, 0)), (vec![POISON], 1500 + 1350));
}

#[test]
fn plants_vs_zombies_asks_when_they_are_equal() {
    for (yes, left) in [(true, SERVANT), (false, DANDYLION)] {
        let mut d = king(&["plants_vs_zombies"], &[]);
        place(&mut d, 0, 0, DANDYLION, ATT);
        place(&mut d, 0, 1, SERVANT, ATT);
        use_sigil(&mut d, 0);
        playing_out(&mut d, yes);
        let z = zone_of(&d, 0, left);
        assert_eq!((atk(&d, 0, z), monsters(&d, 0).contains(&DANDYLION)), (600, !yes));
    }
}

#[test]
fn pumpkin_patch_leaves_a_token_that_grows() {
    let mut d = king(&["pumpkin_patch"], &[DARK_HOLE, DARK_HOLE]);
    place(&mut d, 0, 0, LADY, ATT);
    place(&mut d, 0, 1, CLOWN, ATT);
    cast(&mut d, DARK_HOLE);
    assert_eq!(monsters(&d, 0), [TOKEN]);
    let z = zone_of(&d, 0, TOKEN);
    assert_eq!(stats(&d, 0, z), (0, 200));
    fill(&mut d, &[CLOWN, CLOWN, CLOWN, FANG]);
    assert_eq!(stats(&d, 0, z), (0, 300));
    place(&mut d, 0, 0, LADY, ATT);
    cast(&mut d, DARK_HOLE);
    assert!(monsters(&d, 0).is_empty(), "once per turn");
}

#[test]
fn trick_or_treat_does_what_the_card_says() {
    let play = |id: CardId, yes: bool| {
        let mut d = king(&["trick_or_treat"], &[]);
        place(&mut d, 0, 0, FANG, ATT);
        place(&mut d, 1, 0, BLUE_EYES, ATT);
        top(&mut d, id);
        use_sigil(&mut d, 0);
        playing_out(&mut d, yes);
        assert!(options_at(&d, sigil(0)).is_empty(), "once per turn");
        d
    };
    for id in [LADY, DANDYLION] {
        assert!(monsters(&play(id, true), 0).contains(&id));
        let d = play(id, false);
        assert_eq!((monsters(&d, 0).contains(&id), d.players[0].graveyard.last().copied()), (false, Some(id)));
    }
    assert_eq!(atk(&play(SKILLED, true), 0, 0), 1400);
    let mut d = play(POT, true);
    assert_eq!((atk(&d, 0, 0), atk(&d, 1, 0)), (1200, 2800));
    next_turn(&mut d, Phase::Main1);
    assert_eq!(atk(&d, 1, 0), 3000);
    let turned = |yes| play(TRAP_HOLE, yes).players[1].monsters[0].as_ref().unwrap().position;
    assert_eq!((turned(true), turned(false)), (Position::FaceUpDefense, ATT));
}

#[test]
fn haunted_castle_is_set_as_the_duel_starts() {
    for (deck, want) in [(vec![CASTLE, CASTLE], vec![CASTLE]), (vec![], vec![])] {
        let mut d = duel_as(PUMPKING, &["zombie", "plant"], &["haunted_castle"], &deck);
        to_phase(&mut d, Phase::Main1);
        // One may have been drawn.
        assert_eq!(monsters(&d, 0), want);
        if !want.is_empty() {
            assert_eq!(d.players[0].monsters[zone_of(&d, 0, CASTLE)].as_ref().unwrap().position, SET);
            if d.turn_player == 0 {
                assert!(!d.legal_actions().iter().any(|a| matches!(a, Action::FlipSummon { .. })), "not the turn it was Set");
            }
        }
    }
}

// ------------------------------------------------------------ Achievements

#[test]
fn deed_pumpking_rises() {
    // By the passive, another Zombie by it, and Pumpking by a card.
    for (id, reborn, want) in [(PUMPKING, false, true), (LADY, false, false), (PUMPKING, true, false)] {
        let mut d = king(&[PATCH], &[if reborn { REBORN } else { DARK_HOLE }]);
        place(&mut d, 0, 0, POISON, ATT);
        fill(&mut d, &[id]);
        if reborn {
            activate(&mut d, REBORN, vec![CardRef::grave(0, 0)]);
        } else {
            activate(&mut d, DARK_HOLE, vec![]);
        }
        playing_out(&mut d, true);
        assert!(monsters(&d, 0).contains(&id));
        assert_eq!(d.spirit_deeds(0), if want { vec!["pumpking_rose"] } else { vec![] }, "{id} {reborn}");
    }
}

#[test]
fn deed_three_pumpkins() {
    let mut st = duel_core::rogue::DuelStats::new(8000);
    let mut d = king(&["pumpkin_patch"], &[]);
    (0..2).for_each(|z| place(&mut d, 0, z, TOKEN, ATT));
    place(&mut d, 0, 2, DANDYLION, ATT);
    place(&mut d, 1, 0, TOKEN, ATT);
    st.observe(&d, 0);
    assert_eq!(st.most_pumpkins, 2);
    place(&mut d, 0, 3, TOKEN, ATT);
    st.observe(&d, 0);
    d.players[0].monsters[3] = None;
    st.observe(&d, 0);
    assert_eq!(st.most_pumpkins, 3);
}

// ----------------------------------------------------- Hidden achievements

#[test]
fn deed_trick_or_treat_sends_all_three() {
    let mut d = king(&["trick_or_treat"], &[]);
    place(&mut d, 0, 0, FANG, ATT);
    for (n, id) in [SKILLED, FANG, POT, TRAP_HOLE].into_iter().enumerate() {
        assert!(d.spirit_deeds(0).is_empty(), "{n}: two Monsters are one of the three");
        top(&mut d, id);
        use_sigil(&mut d, 0);
        playing_out(&mut d, false);
        if n < 3 {
            next_turn(&mut d, Phase::Main1);
            next_turn(&mut d, Phase::Main1);
        }
    }
    assert_eq!((d.spirit_deeds(0), d.spirit_deeds(1).len()), (vec!["trick_and_treat"], 0));
}

#[test]
fn deed_the_plant_is_chosen() {
    // Equal, with either answer; and the Plant simply weaker.
    for (zombie, yes, want) in [(SERVANT, true, true), (SERVANT, false, false), (LADY, true, false)] {
        let mut d = king(&["plants_vs_zombies"], &[]);
        place(&mut d, 0, 0, DANDYLION, ATT);
        place(&mut d, 0, 1, zombie, ATT);
        use_sigil(&mut d, 0);
        playing_out(&mut d, yes);
        assert_eq!(d.spirit_deeds(0), if want { vec!["zombies_ate_the_plant"] } else { vec![] }, "{zombie} {yes}");
    }
}
