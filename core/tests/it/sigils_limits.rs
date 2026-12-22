//! Sigils' limits (shared between copies, and on lasting rules) and what
//! they have their player declare as the Duel starts.

use duel_core::*;

use crate::common::*;
use crate::sigils_triggered::scripted;

const SILVER_FANG: CardId = 90357090; // EARTH beast 1200/800
const GIANT_SOLDIER: CardId = 13039848; // EARTH rock 1300/2000
const BEWD: CardId = 89631139; // LIGHT dragon L8 3000/2500
const QUEEN: CardId = 25652259; // L4
const KING: CardId = 64788463; // L4
const JACK: CardId = 90876561; // L5
const SKULL: CardId = 70781052; // L6
const POT_OF_GREED: CardId = 55144522;
const BOOK_OF_MOON: CardId = 14087893;
const JAR_OF_GREED: CardId = 83968380;
const MAN_EATER_BUG: CardId = 54652250;

const ATT: Position = Position::FaceUpAttack;
const DEF: Position = Position::FaceUpDefense;

fn duel_with(mine: &[&str], theirs: &[&str], hand: &[CardId]) -> Duel {
    let mut d = sigil_duel(mine, theirs);
    d.players[0].hand = hand.to_vec().into();
    d.players[1].hand.clear();
    d
}

/// How many Tributes each way to Normal Summon (or Set) it takes.
fn ways(d: &Duel, id: CardId, set: bool) -> Vec<usize> {
    let mut out: Vec<usize> = d
        .legal_actions()
        .iter()
        .filter_map(|a| match a {
            Action::NormalSummon { hand_idx, tributes } if !set && d.players[0].hand[*hand_idx] == id => Some(tributes.len()),
            Action::SetMonster { hand_idx, tributes } if set && d.players[0].hand[*hand_idx] == id => Some(tributes.len()),
            _ => None,
        })
        .collect();
    out.sort_unstable();
    out.dedup();
    out
}

fn summon(d: &mut Duel, id: CardId) {
    let hand_idx = hand_ref(d, 0, id).idx;
    d.apply(Action::NormalSummon { hand_idx, tributes: Vec::new() }).unwrap();
    pass_windows(d);
}

fn can_move(d: &Duel, zone: usize) -> bool {
    d.legal_actions().contains(&Action::ChangePosition { zone })
}

// --------------------------------------------------- limits on a rule

#[test]
fn restless_stone_moves_one_new_rock_a_turn_however_many_copies() {
    for sigils in [&["restless_stone"][..], &["restless_stone", "restless_stone"]] {
        let mut d = duel_with(sigils, &[], &[]);
        for z in 0..2 {
            place(&mut d, 0, z, GIANT_SOLDIER, ATT);
            d.players[0].monsters[z].as_mut().unwrap().placed_turn = d.turn;
        }
        place(&mut d, 0, 2, GIANT_SOLDIER, ATT);
        place(&mut d, 0, 3, SILVER_FANG, ATT);
        d.players[0].monsters[3].as_mut().unwrap().placed_turn = d.turn;
        assert!(!can_move(&d, 3), "not a Rock");
        // One that was there before uses nothing.
        d.apply(Action::ChangePosition { zone: 2 }).unwrap();
        assert!(can_move(&d, 0) && can_move(&d, 1));
        d.apply(Action::ChangePosition { zone: 0 }).unwrap();
        assert!(!can_move(&d, 0) && !can_move(&d, 1), "once per turn");
    }
    // The next turn it can be used again.
    let mut d = duel_with(&["restless_stone"], &[], &[GIANT_SOLDIER, GIANT_SOLDIER]);
    summon(&mut d, GIANT_SOLDIER);
    let z = zone_of(&d, 0, GIANT_SOLDIER);
    d.apply(Action::ChangePosition { zone: z }).unwrap();
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main1);
    let was: Vec<usize> = (0..5).filter(|&z| d.players[0].monsters[z].is_some()).collect();
    summon(&mut d, GIANT_SOLDIER);
    let new = (0..5).find(|z| d.players[0].monsters[*z].is_some() && !was.contains(z)).unwrap();
    assert!(can_move(&d, new));
}

#[test]
fn the_unlimited_rule_is_used_before_the_limited_one() {
    let mut d = duel_with(&["restless_stone", "living_monolith"], &[], &[]);
    for z in 0..3 {
        place(&mut d, 0, z, GIANT_SOLDIER, ATT);
        d.players[0].monsters[z].as_mut().unwrap().placed_turn = d.turn;
    }
    for zone in 0..3 {
        d.apply(Action::ChangePosition { zone }).unwrap();
    }
}

/// Which of player 0's Defense Position monsters in zones 0 to 2 are left
/// after a Blue-Eyes attacks each.
fn after_attacks(sigils: &[&str], pos: Position) -> Vec<usize> {
    let mut d = duel_with(sigils, &[], &[]);
    next_turn(&mut d, Phase::Main1);
    for z in 0..3 {
        place(&mut d, 0, z, SILVER_FANG, pos);
        place(&mut d, 1, z, BEWD, ATT);
    }
    to_phase(&mut d, Phase::Battle);
    for z in 0..3 {
        attack_monster(&mut d, z, z);
        run(&mut d);
    }
    (0..3).filter(|&z| d.players[0].monsters[z].is_some()).collect()
}

#[test]
fn gaia_plate_saves_the_first_defense_position_monster_each_turn() {
    assert_eq!(after_attacks(&["gaia_plate"], DEF), [0]);
    assert_eq!(after_attacks(&["gaia_plate"], ATT), [] as [usize; 0]);
    let mut d = duel_with(&["gaia_plate"], &[], &[]);
    place(&mut d, 0, 0, SILVER_FANG, DEF);
    assert_eq!(stats(&d, 0, 0), (1200, 2300));
    // Again the opponent's next turn; an attack that wouldn't destroy it
    // uses nothing.
    next_turn(&mut d, Phase::Main1);
    place(&mut d, 1, 0, BEWD, ATT);
    place(&mut d, 1, 1, SILVER_FANG, ATT);
    place(&mut d, 1, 2, BEWD, ATT);
    to_phase(&mut d, Phase::Battle);
    for (z, left) in [(1, true), (0, true), (2, false)] {
        attack_monster(&mut d, z, 0);
        run(&mut d);
        assert_eq!(d.players[0].monsters[0].is_some(), left, "after zone {z}");
    }
}

#[test]
fn gaia_plate_copies_save_one_each_and_again_next_turn() {
    // 800 + 3000 DEF with two copies: attackers with more.
    let mut d = duel_with(&["gaia_plate", "gaia_plate"], &[], &[]);
    next_turn(&mut d, Phase::Main1);
    for turn in 0..2 {
        for z in 0..3 {
            place(&mut d, 0, z, SILVER_FANG, DEF);
            place(&mut d, 1, z, BEWD, ATT);
            d.players[1].monsters[z].as_mut().unwrap().boosts.push((2000, 0, u32::MAX));
        }
        to_phase(&mut d, Phase::Battle);
        for z in 0..3 {
            attack_monster(&mut d, z, z);
            run(&mut d);
        }
        assert_eq!((0..3).filter(|&z| d.players[0].monsters[z].is_some()).count(), 2, "turn {turn}");
        next_turn(&mut d, Phase::Main1);
        next_turn(&mut d, Phase::Main1);
    }
}

#[test]
fn court_audience_adds_one_knight_a_turn_before_or_after_the_normal_summon() {
    for sigils in [&["court_audience"][..], &["court_audience", "court_audience"]] {
        // The Knight first.
        let mut d = duel_with(sigils, &[], &[QUEEN, KING, SILVER_FANG]);
        summon(&mut d, QUEEN);
        assert_eq!((ways(&d, KING, false), ways(&d, SILVER_FANG, false)), (vec![0], vec![0]), "the Normal Summon is left");
        summon(&mut d, SILVER_FANG);
        assert_eq!((ways(&d, KING, false), ways(&d, KING, true)), (vec![], vec![]), "once per turn");
        // The Normal Summon first.
        let mut d = duel_with(sigils, &[], &[QUEEN, SILVER_FANG, SILVER_FANG]);
        summon(&mut d, SILVER_FANG);
        assert_eq!((ways(&d, QUEEN, false), ways(&d, QUEEN, true), ways(&d, SILVER_FANG, false)), (vec![0], vec![], vec![]), "a Summon of a Knight, not a Set");
        summon(&mut d, QUEEN);
        next_turn(&mut d, Phase::Main1);
        next_turn(&mut d, Phase::Main1);
        d.players[0].hand = vec![QUEEN, SILVER_FANG].into();
        summon(&mut d, SILVER_FANG);
        assert_eq!(ways(&d, QUEEN, false), [0], "each turn");
    }
    // Only for its own player.
    let mut d = duel_with(&[], &["court_audience"], &[QUEEN, JACK]);
    assert_eq!(ways(&d, JACK, false), [] as [usize; 0]);
    summon(&mut d, QUEEN);
    d.players[0].hand = vec![QUEEN].into();
    assert_eq!(ways(&d, QUEEN, false), [] as [usize; 0]);
}

#[test]
fn court_audience_summons_one_jack_a_turn_without_tributing() {
    let mut d = duel_with(&["court_audience"], &[], &[JACK, JACK, SKULL]);
    assert_eq!((ways(&d, JACK, false), ways(&d, JACK, true), ways(&d, SKULL, false)), (vec![0], vec![], vec![]));
    summon(&mut d, JACK);
    // The other needs its Tribute, with the turn's own Normal Summon.
    assert_eq!((ways(&d, JACK, false), ways(&d, SKULL, false)), (vec![1], vec![1]));

    // Tributing for the first keeps the other effect.
    let mut d = duel_with(&["court_audience"], &[], &[JACK, JACK]);
    place(&mut d, 0, 0, SILVER_FANG, ATT);
    assert_eq!(ways(&d, JACK, false), [0, 1]);
    let hand_idx = hand_ref(&d, 0, JACK).idx;
    d.apply(Action::NormalSummon { hand_idx, tributes: vec![0] }).unwrap();
    pass_windows(&mut d);
    assert_eq!(ways(&d, JACK, false), [0, 1]);
}

// -------------------------------------------------- shared by the copies

/// The opponent plays Pot of Greed twice in their turn: the cards drawn.
fn pots(sigils: &[&str]) -> usize {
    let mut d = duel_with(sigils, &[], &[]);
    next_turn(&mut d, Phase::Main1);
    d.players[1].hand = vec![POT_OF_GREED, POT_OF_GREED].into();
    for _ in 0..2 {
        let source = hand_ref(&d, 1, POT_OF_GREED);
        d.apply(Action::Activate { source, targets: Vec::new() }).unwrap();
        run(&mut d);
    }
    d.players[1].hand.len()
}

#[test]
fn solemn_relic_negates_the_first_activation_and_copies_go_together() {
    assert_eq!(pots(&[]), 4);
    assert_eq!(pots(&["solemn_relic"]), 2);
    assert_eq!(pots(&["solemn_relic", "solemn_relic"]), 2);

    // A monster effect and a Trap; mine aren't touched.
    let mut d = duel_with(&["solemn_relic"], &[], &[POT_OF_GREED]);
    activate(&mut d, POT_OF_GREED, Vec::new());
    run(&mut d);
    assert_eq!(d.players[0].hand.len(), 2);
    set_trap(&mut d, 1, 0, JAR_OF_GREED);
    set_trap(&mut d, 1, 1, JAR_OF_GREED);
    next_turn(&mut d, Phase::Main1);
    d.players[1].hand.clear();
    for want in [0, 1] {
        assert!(respond(&mut d, CardRef::spell_trap(1, want), |_| true));
        run(&mut d);
        assert_eq!(d.players[1].hand.len(), want);
        assert!(in_grave(&d, 1, JAR_OF_GREED));
    }

    let mut d = duel_with(&["solemn_relic"], &[], &[]);
    place(&mut d, 0, 0, SILVER_FANG, ATT);
    place(&mut d, 1, 0, MAN_EATER_BUG, Position::FaceDownDefense);
    to_phase(&mut d, Phase::Battle);
    attack_monster(&mut d, 0, 0);
    run(&mut d);
    assert!(d.players[0].monsters[0].is_some(), "its effect was negated");
}

#[test]
fn boss_monster_answers_what_targets_a_level_7_monster_once_a_duel() {
    let mut d = duel_with(&["boss_monster"], &[], &[]);
    next_turn(&mut d, Phase::Main1);
    place(&mut d, 0, 0, SILVER_FANG, ATT);
    place(&mut d, 0, 1, BEWD, ATT);
    let shoot = |d: &mut Duel, z: usize| {
        d.players[1].hand = vec![BOOK_OF_MOON].into();
        let source = hand_ref(d, 1, BOOK_OF_MOON);
        let targets = options_at(d, source).into_iter().find(|t| t.contains(&CardRef::monster(0, z))).expect("it can target it");
        d.apply(Action::Activate { source, targets }).unwrap();
        run(d);
    };
    // A lower Level isn't answered.
    shoot(&mut d, 0);
    assert_eq!(d.players[0].monsters[0].as_ref().unwrap().position, Position::FaceDownDefense);
    shoot(&mut d, 1);
    assert_eq!(d.players[0].monsters[1].as_ref().unwrap().position, ATT, "negated");
    assert!(in_grave(&d, 1, BOOK_OF_MOON));
    shoot(&mut d, 1);
    assert_eq!(d.players[0].monsters[1].as_ref().unwrap().position, Position::FaceDownDefense, "once per Duel");
}


// ------------------------------------------------ declared at the start

/// Declares a Type and an Attribute, and counts with both.
const DECLARES: &str = r#"
sigil dark_orb {
    effect {
        label: "At the start of the Duel, declare 1 Type and 1 Attribute.";
        maintenance: true;
        condition: [ when(duel_start()) ];
        resolve: [ declare(race), declare_second(any_attribute) ];
    }
    effect {
        label: "Monsters of that Type gain 100 ATK, those of that Attribute 10 DEF.";
        continuous: [ boost(race == declared() & controlled, 100, 0), boost(attribute == declared_second() & controlled, 0, 10) ];
    }
}"#;

/// The declaration waiting is `who`'s; they say `label`.
fn declare(d: &mut Duel, who: PlayerId, label: &str) {
    assert!(matches!(d.prompt().kind, PromptKind::Declare { .. }), "{:?}", d.prompt());
    assert_eq!(d.prompt().player, who);
    let index = d.declare_options().unwrap().1.iter().position(|o| o.eq_ignore_ascii_case(label)).unwrap_or_else(|| panic!("no {label}: {:?}", d.declare_options()));
    d.apply(Action::Declare { index: index as u8 }).unwrap();
}

#[test]
fn a_sigil_keeps_what_was_declared_as_the_duel_started() {
    let mut d = scripted(&["dark_orb", "dark_orb"], &["dark_orb"], DECLARES);
    assert_eq!((d.turn, d.phase), (1, Phase::Draw));
    // Each copy its own, the first player's first; DIVINE can be declared.
    declare(&mut d, 0, "Beast");
    declare(&mut d, 0, "Earth");
    declare(&mut d, 0, "Beast");
    declare(&mut d, 0, "Divine");
    declare(&mut d, 1, "Rock");
    declare(&mut d, 1, "Dark");
    pass_windows(&mut d);
    for p in 0..2 {
        place(&mut d, p, 0, SILVER_FANG, ATT);
        place(&mut d, p, 1, GIANT_SOLDIER, ATT);
    }
    let all = |d: &Duel| [stats(d, 0, 0), stats(d, 0, 1), stats(d, 1, 0), stats(d, 1, 1)];
    let want = [(1400, 810), (1300, 2010), (1200, 800), (1400, 2000)];
    assert_eq!(all(&d), want);
    // For the whole Duel, and asked only once.
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main1);
    assert_eq!(all(&d), want);
}

#[test]
fn a_limit_goes_only_on_rules_that_are_used() {
    use duel_core::script::{self, Idents};
    let compiles = |effect: &str| {
        let src = format!("sigil dark_orb {{ effect {{ label: \"a\"; {effect} }} }}");
        script::compile_all(&[("s.ygo".to_string(), src)], &Idents::from_db(&db()), &rogue_data().script_ids()).is_ok()
    };
    assert!(compiles("limit: once_per_turn; continuous: [ cannot_be_destroyed_by_battle(controlled) ];"));
    assert!(!compiles("limit: once_per_turn; continuous: [ boost(controlled, 100, 0) ];"));
    assert!(!compiles("limit: once_per_chain; continuous: [ cannot_be_destroyed_by_battle(controlled) ];"));
}
