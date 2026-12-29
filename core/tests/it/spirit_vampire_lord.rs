//! Vampire Lord in a Duel (`docs/spirit/spirits/08_vampire_lord.md`).

use super::*;
use duel_core::action::THEIR_GRAVE_TRIBUTE;

const LORD: CardId = 53839837; // zombie L5 2000/1500
const LADY: CardId = 26495087; // zombie L4 1550/1550
const CLOWN: CardId = 92667214; // zombie L2 1350/0
const RYU: CardId = 57281778; // zombie L6 2400/2000
const KYCOO: CardId = 88240808;
const NECROVALLEY: CardId = 47355498;
const TORRENTIAL: CardId = 53582587;
const OOKAZI: CardId = 19523799;
const FEEDS: &str = "feeding_ground";

fn lord(ids: &[&str], hand: &[CardId]) -> Duel {
    mid_duel_as(LORD, &["zombie"], ids, hand)
}

fn grave(d: &Duel, p: usize) -> usize {
    d.players[p].graveyard.len()
}

fn fill(d: &mut Duel, p: usize, ids: &[CardId]) {
    d.players[p].graveyard = ids.to_vec().into();
}

#[test]
fn the_opponent_mills_in_each_of_your_standby_phases() {
    let mut d = duel_as(LORD, &["zombie"], &[FEEDS], &[]);
    to_phase(&mut d, Phase::Main1);
    let first = usize::from(d.turn_player == 0);
    assert_eq!((grave(&d, 0), grave(&d, 1)), (0, first));
    for n in 1..4usize {
        next_turn(&mut d, Phase::Main1);
        assert_eq!(grave(&d, 1), if first == 1 { 1 + n / 2 } else { n.div_ceil(2) });
    }
    assert_eq!(grave(&d, 0), 0);
}

#[test]
fn monsters_in_their_gy_are_zombies_too() {
    let mut d = lord(&[FEEDS], &[]);
    fill(&mut d, 1, &[BLUE_EYES, POT, CLOWN]);
    fill(&mut d, 0, &[BLUE_EYES]);
    let races = |p, i| d.races_of(CardRef::grave(p, i));
    assert_eq!(races(1, 0), ["dragon", "zombie"]);
    assert!(races(1, 1).is_empty(), "a Spell");
    assert_eq!((races(1, 2), races(0, 0)), (vec!["zombie".to_string()], vec!["dragon".to_string()]));
}

#[test]
fn graverise_raises_from_their_gy_and_it_stays_a_zombie() {
    let mut d = lord(&[FEEDS, "graverise:1"], &[DARK_HOLE]);
    fill(&mut d, 0, &[LADY]);
    assert!(options_at(&d, sigil(1)).is_empty(), "not from yours");
    fill(&mut d, 1, &[BLUE_EYES, FANG]);
    use_sigil(&mut d, 1);
    run(&mut d);
    assert_eq!(monsters(&d, 0), [FANG], "Level 4 or lower");
    assert_eq!(d.races_of(CardRef::monster(0, zone_of(&d, 0, FANG))), ["beast", "zombie"]);
    cast(&mut d, DARK_HOLE);
    assert_eq!((grave(&d, 1), d.players[1].banished.len()), (1, 1), "banished when it leaves, theirs");
}

#[test]
fn what_you_play_yourself_uses_the_gy_it_names() {
    // Without the passive, and for a card's own effect.
    let mut d = lord(&["graverise:1"], &[]);
    fill(&mut d, 1, &[LADY]);
    assert!(options_at(&d, sigil(0)).is_empty());
}

#[test]
fn counts_and_boosts_look_at_their_gy() {
    let mut d = lord(&[FEEDS, "burial_ground:3", "quarantine_sign"], &[DARK_HOLE]);
    place(&mut d, 0, 0, LADY, ATT);
    fill(&mut d, 0, &[FANG; 12]);
    assert_eq!(atk(&d, 0, 0), 1550);
    fill(&mut d, 1, &[FANG; 5]);
    assert_eq!(atk(&d, 0, 0), 1550 + 400 + 500);
    fill(&mut d, 1, &[FANG; 10]);
    cast(&mut d, DARK_HOLE);
    assert_eq!(monsters(&d, 0), [LADY]);
}

#[test]
fn other_groups_use_their_gy_too() {
    let mut d = lord(&[FEEDS, "little_army:3"], &[]);
    fill(&mut d, 0, &[CLOWN]);
    assert!(d.legal_actions().iter().all(|a| !matches!(a, Action::Activate { source, .. } if source.loc == Location::Sigil)));
    let mut d = lord(&[FEEDS, "storybook:3", "black_ribbon"], &[]);
    place(&mut d, 0, 0, LADY, ATT);
    fill(&mut d, 1, &[FANG, BLUE_EYES]);
    assert_eq!(atk(&d, 0, 0), 1550 + 200 + 200);
    // Shuffling into your Deck stays with yours; Rank III raises theirs.
    use_sigil(&mut d, 1);
    run(&mut d);
    assert_eq!((monsters(&d, 0).len(), grave(&d, 1)), (2, 1));
}

#[test]
fn what_would_mill_you_mills_them() {
    let mut d = duel_as(LORD, &["zombie"], &[FEEDS, "coffin_nail", "burial_ground:1"], &[LADY, CLOWN]);
    let mine = d.players[0].deck.len();
    to_phase(&mut d, Phase::Main1);
    // 2 as the Duel starts, then in your Standby Phase 1 and 2.
    if d.turn_player == 1 {
        next_turn(&mut d, Phase::Main1);
    }
    assert_eq!((grave(&d, 0), grave(&d, 1)), (0, 5));
    assert!(d.players[0].deck.len() + 1 >= mine);

    let mut d = lord(&[FEEDS, "shovel", "bookmark"], &[POT]);
    for i in [1, 2] {
        use_sigil(&mut d, i);
        run(&mut d);
        assert_eq!((grave(&d, 0), grave(&d, 1), d.players[0].hand.len()), (0, i, 1), "nothing is paid");
        assert!(options_at(&d, sigil(i)).is_empty(), "once per turn");
    }

    let mut d = lord(&[FEEDS, "funeral_procession"], &[DARK_HOLE]);
    place(&mut d, 0, 0, LADY, ATT);
    cast(&mut d, DARK_HOLE);
    assert_eq!((grave(&d, 0), grave(&d, 1)), (2, 1));
}

#[test]
fn possession_banishes_from_their_gy_which_their_sigils_answer() {
    let mut d = lord(&[FEEDS, "possession:2", "spirit_board", "pawn_ticket"], &[]);
    place(&mut d, 0, 0, LADY, ATT);
    place(&mut d, 1, 0, SKILLED, ATT);
    fill(&mut d, 0, &[BLUE_EYES]);
    fill(&mut d, 1, &[FANG]);
    to_battle(&mut d);
    let lp = d.players[1].lp;
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Monster(0) }).unwrap();
    playing_out(&mut d, true);
    assert_eq!((d.players[1].banished.to_vec(), d.players[0].banished.len()), (vec![FANG], 0));
    assert_eq!(lp - d.players[1].lp, 1550 + 1200 - 1900);
    assert_eq!(d.players[0].hand.len(), 1, "Spirit Board");
}

#[test]
fn banishing_from_their_gy_needs_one_that_can_be() {
    let mut d = lord(&[FEEDS, "possession:2"], &[]);
    place(&mut d, 0, 0, LADY, ATT);
    place(&mut d, 1, 0, KYCOO, ATT);
    fill(&mut d, 1, &[FANG]);
    to_battle(&mut d);
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Monster(0) }).unwrap();
    playing_out(&mut d, true);
    assert!(d.players[1].banished.is_empty());
    let mut d = lord(&[FEEDS, "family_plot"], &[RYU]);
    fill(&mut d, 1, &[FANG]);
    assert!(can_tribute_theirs(&d));
    d.players[1].field_zone = Some(state::FieldCard::new(NECROVALLEY, Position::FaceUpAttack, 0));
    assert!(!can_tribute_theirs(&d));
}

fn can_tribute_theirs(d: &Duel) -> bool {
    d.legal_actions().iter().any(|a| matches!(a, Action::NormalSummon { tributes, .. } if tributes.iter().any(|&z| z >= THEIR_GRAVE_TRIBUTE)))
}

#[test]
fn family_plot_takes_tributes_from_their_gy() {
    let mut d = lord(&[FEEDS, "family_plot", "cold_spot"], &[RYU]);
    fill(&mut d, 0, &[CLOWN]);
    assert!(d.legal_actions().iter().all(|a| !matches!(a, Action::NormalSummon { .. })), "not yours");
    fill(&mut d, 1, &[POT, FANG]);
    place(&mut d, 1, 0, SKILLED, ATT);
    d.apply(Action::NormalSummon { hand_idx: 0, tributes: vec![THEIR_GRAVE_TRIBUTE + 1] }).unwrap();
    run(&mut d);
    assert_eq!((monsters(&d, 0), d.players[1].banished.to_vec(), grave(&d, 1)), (vec![RYU], vec![FANG], 1));
    assert_eq!((grave(&d, 0), atk(&d, 1, 0)), (1, 1700), "Cold Spot");
}

#[test]
fn bedtime_story_hears_their_gy() {
    let mut d = lord(&[FEEDS, "bedtime_story"], &[DARK_HOLE]);
    place(&mut d, 0, 0, FANG, ATT);
    place(&mut d, 1, 0, FANG, ATT);
    place(&mut d, 1, 1, FANG, ATT);
    let lp = d.players[0].lp;
    cast(&mut d, DARK_HOLE);
    assert_eq!(d.players[0].lp - lp, 600);
}

#[test]
fn will_o_the_wisp_guards_what_rises_from_their_gy() {
    for passive in [true, false] {
        let mut ids = vec!["graverise:1", "will_o_the_wisp"];
        if passive {
            ids.push(FEEDS);
        }
        let mut d = lord(&ids, &[]);
        fill(&mut d, usize::from(passive), &[LADY]);
        set_trap(&mut d, 1, 0, TORRENTIAL);
        use_sigil(&mut d, 0);
        while !matches!(d.prompt().kind, PromptKind::Idle) {
            let act = options_at(&d, CardRef::spell_trap(1, 0));
            let a = match d.prompt().kind {
                PromptKind::Window { .. } if d.prompt().player == 1 && !act.is_empty() => Action::Activate { source: CardRef::spell_trap(1, 0), targets: act[0].clone() },
                PromptKind::Window { .. } => Action::Pass,
                PromptKind::Ask { .. } => Action::Answer { yes: true },
                _ => d.legal_actions().remove(0),
            };
            d.apply(a).unwrap();
        }
        assert_eq!(monsters(&d, 0), [LADY], "{passive}");
        assert!(d.players[1].spell_traps[0].is_none());
    }
}

// ------------------------------------------------------------------- Buffs

#[test]
fn blood_drain_gains_half_the_battle_damage_of_zombies() {
    for (id, gain) in [(LADY, 775), (SKILLED, 0)] {
        let mut d = lord(&["blood_drain"], &[]);
        place(&mut d, 0, 0, id, ATT);
        let lp = d.players[0].lp;
        to_battle(&mut d);
        super::attack(&mut d, 0, AttackTarget::Direct);
        assert_eq!(d.players[0].lp - lp, gain);
    }
}

#[test]
fn drain_the_man_answers_any_damage_you_inflict() {
    let mut d = lord(&["drain_the_man"], &[OOKAZI]);
    cast(&mut d, OOKAZI);
    assert_eq!(grave(&d, 1), 1);
    place(&mut d, 0, 0, SKILLED, ATT);
    place(&mut d, 1, 0, BLUE_EYES, ATT);
    to_battle(&mut d);
    super::attack(&mut d, 0, AttackTarget::Monster(0));
    assert_eq!((grave(&d, 1), grave(&d, 0)), (1, 2), "damage to you doesn't count");
    place(&mut d, 0, 1, FANG, ATT);
    d.players[1].monsters[0] = None;
    super::attack(&mut d, 1, AttackTarget::Direct);
    assert_eq!(grave(&d, 1), 2);
}

#[test]
fn drain_the_monster_counts_each_one_you_destroy() {
    let mut d = lord(&["drain_the_monster"], &[RAIGEKI]);
    for z in 0..3 {
        place(&mut d, 1, z, FANG, ATT);
    }
    cast(&mut d, RAIGEKI);
    assert_eq!(grave(&d, 1), 6);
    // By battle, and not one of yours.
    let mut d = lord(&["drain_the_monster"], &[]);
    place(&mut d, 0, 0, SKILLED, ATT);
    place(&mut d, 0, 1, FANG, ATT);
    place(&mut d, 1, 0, FANG, ATT);
    place(&mut d, 1, 1, BLUE_EYES, ATT);
    to_battle(&mut d);
    super::attack(&mut d, 0, AttackTarget::Monster(0));
    assert_eq!(grave(&d, 1), 2);
    super::attack(&mut d, 1, AttackTarget::Monster(1));
    assert_eq!((grave(&d, 1), grave(&d, 0)), (2, 1));
}

#[test]
fn rise_my_child_raises_one_no_stronger_than_the_damage() {
    let mut d = lord(&["rise_my_child"], &[]);
    fill(&mut d, 1, &[SKILLED, FANG, BLUE_EYES]);
    place(&mut d, 0, 0, CLOWN, ATT);
    place(&mut d, 0, 1, CLOWN, ATT);
    to_battle(&mut d);
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Direct }).unwrap();
    playing_out(&mut d, true);
    assert_eq!(monsters(&d, 0).into_iter().filter(|&c| c == FANG).count(), 1);
    assert_eq!(grave(&d, 1), 2);
    d.players[1].graveyard.push(duel_core::pile::Card::from(FANG));
    d.apply(Action::Attack { attacker: 1, target: AttackTarget::Direct }).unwrap();
    playing_out(&mut d, true);
    assert_eq!(grave(&d, 1), 3, "once per turn");
}

// ----------------------------------------------------- Hidden achievements

const GENESIS: CardId = 22056710;
const VAMPIRE_BABY: CardId = 56387350; // zombie L3 700/1000

#[test]
fn deed_vampire_genesis_is_summoned() {
    let mut d = lord(&[], &[GENESIS]);
    place(&mut d, 0, 0, LORD, ATT);
    assert!(d.spirit_deeds(0).is_empty());
    let a = d.legal_actions().into_iter().find(|a| matches!(a, Action::Activate { source, .. } if d.card_at(*source) == Some(GENESIS))).expect("from the hand");
    d.apply(a).unwrap();
    run(&mut d);
    assert_eq!((monsters(&d, 0), d.spirit_deeds(0)), (vec![GENESIS], vec!["vampire_genesis_summoned"]));
}

/// The last LP go to a direct attack by a monster from their GY.
#[test]
fn deed_won_with_one_of_theirs() {
    // From their GY, from yours, and against a monster.
    for (theirs, direct, want) in [(true, true, true), (false, true, false), (true, false, false)] {
        let ids: &[&str] = if theirs { &[FEEDS, "graverise:1"] } else { &["graverise:1"] };
        let mut d = lord(ids, &[]);
        fill(&mut d, usize::from(theirs), &[if theirs { FANG } else { CLOWN }]);
        use_sigil(&mut d, ids.len() - 1);
        run(&mut d);
        let raised = monsters(&d, 0)[0];
        let z = zone_of(&d, 0, raised);
        if !direct {
            place(&mut d, 1, 0, CLOWN, ATT);
            d.players[1].monsters[0].as_mut().unwrap().base_stats = Some([300, 200]);
        }
        to_battle(&mut d);
        d.players[1].lp = 100;
        assert!(d.spirit_deeds(0).is_empty());
        super::attack(&mut d, z, if direct { AttackTarget::Direct } else { AttackTarget::Monster(0) });
        assert!(d.is_over());
        assert_eq!(d.spirit_deeds(0).contains(&"won_with_theirs"), want, "{theirs} {direct}");
        assert_eq!(d.spirit_deeds(0).contains(&"theirs_won"), theirs, "{direct}: against a monster too");
    }
    // Without winning, it doesn't count.
    let mut d = lord(&[FEEDS, "graverise:1"], &[]);
    fill(&mut d, 1, &[FANG]);
    use_sigil(&mut d, 1);
    run(&mut d);
    let z = zone_of(&d, 0, FANG);
    to_battle(&mut d);
    super::attack(&mut d, z, AttackTarget::Direct);
    assert!(!d.is_over() && d.spirit_deeds(0).is_empty());
}

#[test]
fn deed_vampire_baby_takes_a_big_one() {
    // 1550 original ATK, 1200, and a yes or no.
    for (id, yes, want) in [(LADY, true, true), (FANG, true, false), (LADY, false, false)] {
        let mut d = lord(&[], &[]);
        place(&mut d, 0, 0, VAMPIRE_BABY, ATT);
        d.players[0].monsters[0].as_mut().unwrap().base_stats = Some([3000, 1000]);
        place(&mut d, 1, 0, id, ATT);
        to_battle(&mut d);
        d.apply(Action::Attack { attacker: 0, target: AttackTarget::Monster(0) }).unwrap();
        playing_out(&mut d, yes);
        d.apply(Action::NextPhase).unwrap();
        if !yes {
            d.apply(Action::Pass).unwrap();
        }
        playing_out(&mut d, yes);
        assert_eq!(monsters(&d, 0).contains(&id), yes, "{id}");
        assert_eq!(d.spirit_deeds(0), if want { vec!["vampire_baby_took"] } else { vec![] }, "{id} {yes}");
    }
}

#[test]
fn deed_five_monsters_are_raised() {
    let mut d = lord(&["graverise:3"], &[]);
    for n in 0..5 {
        assert!(d.spirit_deeds(0).is_empty(), "{n}");
        fill(&mut d, 0, &[CLOWN]);
        d.players[0].monsters = Default::default();
        use_sigil(&mut d, 0);
        run(&mut d);
        if n < 4 {
            next_turn(&mut d, Phase::Main1);
            next_turn(&mut d, Phase::Main1);
        }
    }
    assert_eq!((d.spirit_deeds(0), d.spirit_deeds(1).len()), (vec!["raised_five"], 0));
}

/// Pumpking's unlock: the same Zombie from your GY 3 times, not 3 copies, nor
/// one from your opponent's GY.
#[test]
fn deed_the_same_zombie_comes_back_three_times() {
    const REBORN: CardId = 83764718;
    for (who, card, copies, want) in [(0, CLOWN, false, true), (0, CLOWN, true, false), (0, FANG, false, false), (1, CLOWN, false, false)] {
        let mut d = mid_duel_as(LORD, &["zombie"], &[], &[REBORN, REBORN, REBORN]);
        d.players[who].graveyard = vec![card].into();
        for n in 0..3 {
            assert!(d.spirit_deeds(0).is_empty(), "{n}");
            if copies {
                d.players[who].graveyard = vec![card].into();
            }
            cast(&mut d, REBORN);
            run(&mut d);
            let z = zone_of(&d, 0, card);
            let back = d.players[0].monsters[z].take().unwrap().as_card();
            d.players[who].graveyard = Default::default();
            d.players[who].graveyard.push(back.moved());
        }
        assert_eq!(d.spirit_deeds(0), if want { vec!["zombie_rose_thrice"] } else { vec![] }, "{who} {card} {copies}");
    }
}
