//! Power of the Guardian (OCG, 2002-11-21) and the promos before it. New
//! here: tribute memory (`tributes_atk`, `tribute_materials()`),
//! `atk_becomes`, `attacks(equipped, n)`, `unaffected_by_other_spells`,
//! `lower_hand_levels_this_turn`, `highest_level_sent_to_graveyard`, the
//! events `equip_card_equipped`/`equip_card_left_field` and
//! `sent_to_graveyard(this, from = hand_or_deck, by = $opp)`, kept banishes
//! (`banish_kept`, `return_to_field`, `banish_until_end_phase`),
//! `summon_tokens(..., to_opponent = true)`, `battle_damage_becomes`,
//! `share_lp`, `set_def_this_turn` and Effect Monster Trap Monsters.
#![allow(dead_code)]
use crate::common::*;
use duel_core::action::AttackTarget;
use duel_core::*;

const MAJU_GARZETT: CardId = 8794435;
const TRYCE: CardId = 21900719;
const NON_SPELLCASTING_AREA: CardId = 20065549;
const COST_DOWN: CardId = 23265313;
const A_DEAL_WITH_DARK_RULER: CardId = 6850209;
const BERSERK_DRAGON: CardId = 85605684;
const MORALE_BOOST: CardId = 93671934;
const OJAMA_TRIO: CardId = 29843091;
const OJAMA_TOKEN: CardId = 29843092;
const THOUSAND_NEEDLES: CardId = 33977496; // 1000/1800
const DIFFERENT_DIMENSION_GATE: CardId = 56460688;
const MATTER_TRANSPORTER: CardId = 36261276;
const DESPAIR_FROM_THE_DARK: CardId = 71200730;
const ROD_OF_THE_MINDS_EYE: CardId = 94793422;
const FIENDS_SANCTUARY: CardId = 24874630;
const METAL_FIEND_TOKEN: CardId = 24874631;
const METAL_REFLECT_SLIME: CardId = 26905245;
const YU_JO_FRIENDSHIP: CardId = 81332143;
const UNITY: CardId = 14731897;
const DIFFERENT_DIMENSION_DRAGON: CardId = 50939127;
const GYAKU_GIRE_PANDA: CardId = 9817927;
const GUARDIAN_ELMA: CardId = 74367458; // 1300/1200
const BUTTERFLY_DAGGER_ELMA: CardId = 69243953;
const ARSENAL_ROBBER: CardId = 55348096;
const X_HEAD_CANNON: CardId = 62651957;
const Y_DRAGON_HEAD: CardId = 65622692;

const VORSE_RAIDER: CardId = 14898066; // 1900/1200
const LUSTER_DRAGON: CardId = 11091375; // 1900/1600
const GIANT_RAT: CardId = 97017120; // 1400/1450
const MYSTICAL_ELF: CardId = 15025844; // 800/2000
const SANGAN: CardId = 26202165;
const KURIBOH: CardId = 40640057; // 300/200
const SUMMONED_SKULL: CardId = 70781052; // L6
const BLUE_EYES: CardId = 89631139; // L8
const SILVER_FANG: CardId = 90357090;
const RAIGEKI: CardId = 12580477;
const DARK_HOLE: CardId = 53129443;
const FISSURE: CardId = 66788016;
const MST: CardId = 5318639;
const BLACK_PENDANT: CardId = 65169794;
const CONFISCATION: CardId = 17375316;

fn st_zone(d: &Duel, p: PlayerId, id: CardId) -> usize {
    d.players[p].spell_traps.iter().position(|s| s.as_ref().is_some_and(|s| s.card == id)).expect("on the field")
}

fn activate_set(d: &mut Duel, at: CardRef) {
    let targets = options_at(d, at).into_iter().next().expect("it can be activated");
    d.apply(Action::Activate { source: at, targets }).unwrap();
}

#[test]
fn maju_garzett_has_its_tributes_original_atk() {
    let mut d = duel(&[MAJU_GARZETT]);
    place(&mut d, 0, 0, VORSE_RAIDER, Position::FaceUpAttack);
    place(&mut d, 0, 1, LUSTER_DRAGON, Position::FaceUpAttack);
    d.apply(Action::NormalSummon { hand_idx: 0, tributes: vec![0, 1] }).unwrap();
    run(&mut d);
    let z = zone_of(&d, 0, MAJU_GARZETT);
    assert_eq!(atk(&d, 0, z), 3800);
}

#[test]
fn maju_garzett_not_tribute_summoned_has_0() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, MAJU_GARZETT, Position::FaceUpAttack);
    assert_eq!(atk(&d, 0, 0), 0);
}

#[test]
fn tryce_gives_a_second_attack() {
    let mut d = third_turn(&[TRYCE, SILVER_FANG]);
    place(&mut d, 0, 0, VORSE_RAIDER, Position::FaceUpAttack);
    activate(&mut d, TRYCE, vec![CardRef::monster(0, 0)]);
    run(&mut d);
    assert_eq!(atk(&d, 0, 0), 1400);
    to_phase(&mut d, Phase::Battle);
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Direct }).unwrap();
    run(&mut d);
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Direct }).unwrap();
    run(&mut d);
    assert_eq!(d.players[1].lp, 8000 - 2800);
    assert!(attack_options(&d, 0).is_empty());
}

#[test]
fn non_spellcasting_area_spares_non_effect_monsters() {
    let mut d = duel(&[RAIGEKI]);
    up(&mut d, 0, 0, NON_SPELLCASTING_AREA);
    place(&mut d, 1, 0, VORSE_RAIDER, Position::FaceUpAttack);
    place(&mut d, 1, 1, SANGAN, Position::FaceUpAttack);
    activate(&mut d, RAIGEKI, vec![]);
    run(&mut d);
    assert_eq!(monster(&d, 1, 0), Some(VORSE_RAIDER));
    assert!(in_grave(&d, 1, SANGAN));
}

#[test]
fn cost_down_lets_a_level_6_be_summoned_without_tributes() {
    let mut d = duel(&[COST_DOWN, SILVER_FANG, SUMMONED_SKULL]);
    activate(&mut d, COST_DOWN, vec![]);
    run(&mut d);
    assert!(in_grave(&d, 0, SILVER_FANG));
    let hand_idx = d.players[0].hand.iter().position(|&c| c == SUMMONED_SKULL).unwrap();
    d.apply(Action::NormalSummon { hand_idx, tributes: vec![] }).unwrap();
    run(&mut d);
    let z = zone_of(&d, 0, SUMMONED_SKULL);
    assert_eq!(d.level_of(CardRef::monster(0, z)), 4);
}

#[test]
fn a_deal_with_dark_ruler_needs_a_level_8_sent_this_turn() {
    let mut d = duel(&[DARK_HOLE, A_DEAL_WITH_DARK_RULER, BERSERK_DRAGON]);
    place(&mut d, 0, 0, BLUE_EYES, Position::FaceUpAttack);
    assert!(options_at(&d, hand_ref(&d, 0, A_DEAL_WITH_DARK_RULER)).is_empty());
    activate(&mut d, DARK_HOLE, vec![]);
    run(&mut d);
    activate(&mut d, A_DEAL_WITH_DARK_RULER, vec![]);
    run(&mut d);
    assert!(monsters(&d, 0).contains(&BERSERK_DRAGON));
}

#[test]
fn morale_boost_gains_on_equip_and_burns_on_leaving() {
    let mut d = duel(&[BLACK_PENDANT, MST]);
    up(&mut d, 0, 0, MORALE_BOOST);
    place(&mut d, 0, 0, VORSE_RAIDER, Position::FaceUpAttack);
    activate(&mut d, BLACK_PENDANT, vec![CardRef::monster(0, 0)]);
    run(&mut d);
    assert_eq!(d.players[0].lp, 9000);
    let z = st_zone(&d, 0, BLACK_PENDANT);
    activate(&mut d, MST, vec![CardRef::spell_trap(0, z)]);
    run(&mut d);
    assert!(in_grave(&d, 0, BLACK_PENDANT));
    assert_eq!(d.players[0].lp, 8000);
    // Black Pendant's own 500.
    assert_eq!(d.players[1].lp, 7500);
}

#[test]
fn ojama_trio_gives_the_opponent_3_tokens_that_burn_them() {
    let mut d = duel(&[FISSURE]);
    set_trap(&mut d, 0, 0, OJAMA_TRIO);
    activate_set(&mut d, CardRef::spell_trap(0, 0));
    run(&mut d);
    assert_eq!(monsters(&d, 1), vec![OJAMA_TOKEN; 3]);
    assert!(d.players[1].monsters.iter().flatten().all(|m| m.position == Position::FaceUpDefense));
    activate(&mut d, FISSURE, vec![]);
    run(&mut d);
    assert_eq!(monsters(&d, 1).len(), 2);
    assert_eq!(d.players[1].lp, 7700);
}

#[test]
fn thousand_needles_destroys_a_weaker_attacker() {
    let mut d = third_turn(&[]);
    place(&mut d, 0, 0, GIANT_RAT, Position::FaceUpAttack);
    place(&mut d, 1, 0, THOUSAND_NEEDLES, Position::FaceUpDefense);
    to_phase(&mut d, Phase::Battle);
    attack_monster(&mut d, 0, 0);
    run(&mut d);
    assert_eq!(monster(&d, 1, 0), Some(THOUSAND_NEEDLES));
    assert!(monster(&d, 0, 0) != Some(GIANT_RAT));
}

#[test]
fn different_dimension_gate_brings_its_monsters_back() {
    let mut d = duel(&[DIFFERENT_DIMENSION_GATE, MST]);
    place(&mut d, 0, 0, VORSE_RAIDER, Position::FaceUpAttack);
    place(&mut d, 1, 0, LUSTER_DRAGON, Position::FaceUpDefense);
    activate(&mut d, DIFFERENT_DIMENSION_GATE, vec![CardRef::monster(0, 0), CardRef::monster(1, 0)]);
    run(&mut d);
    assert!(monsters(&d, 0).is_empty());
    assert!(monsters(&d, 1).is_empty());
    let z = st_zone(&d, 0, DIFFERENT_DIMENSION_GATE);
    activate(&mut d, MST, vec![CardRef::spell_trap(0, z)]);
    run(&mut d);
    assert_eq!(monsters(&d, 0), vec![VORSE_RAIDER]);
    assert_eq!(monsters(&d, 1), vec![LUSTER_DRAGON]);
    let z = zone_of(&d, 1, LUSTER_DRAGON);
    assert_eq!(d.players[1].monsters[z].as_ref().unwrap().position, Position::FaceUpDefense);
}

#[test]
fn interdimensional_matter_transporter_returns_it_at_the_end_phase() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, VORSE_RAIDER, Position::FaceUpAttack);
    set_trap(&mut d, 0, 0, MATTER_TRANSPORTER);
    activate_set(&mut d, CardRef::spell_trap(0, 0));
    run(&mut d);
    assert!(monsters(&d, 0).is_empty());
    to_phase(&mut d, Phase::End);
    assert_eq!(monsters(&d, 0), vec![VORSE_RAIDER]);
}

#[test]
fn despair_from_the_dark_answers_a_discard_by_the_opponent() {
    let mut d = duel(&[CONFISCATION]);
    d.players[1].hand = vec![DESPAIR_FROM_THE_DARK].into();
    activate(&mut d, CONFISCATION, vec![]);
    run(&mut d);
    assert_eq!(monsters(&d, 1), vec![DESPAIR_FROM_THE_DARK]);
}

#[test]
fn rod_of_the_minds_eye_makes_battle_damage_1000() {
    let mut d = third_turn(&[ROD_OF_THE_MINDS_EYE]);
    place(&mut d, 0, 0, KURIBOH, Position::FaceUpAttack);
    activate(&mut d, ROD_OF_THE_MINDS_EYE, vec![CardRef::monster(0, 0)]);
    run(&mut d);
    to_phase(&mut d, Phase::Battle);
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Direct }).unwrap();
    run(&mut d);
    assert_eq!(d.players[1].lp, 7000);
}

#[test]
fn different_dimension_dragon_survives_raigeki() {
    let mut d = duel(&[RAIGEKI]);
    place(&mut d, 1, 0, DIFFERENT_DIMENSION_DRAGON, Position::FaceUpAttack);
    activate(&mut d, RAIGEKI, vec![]);
    run(&mut d);
    assert_eq!(monster(&d, 1, 0), Some(DIFFERENT_DIMENSION_DRAGON));
}

#[test]
fn fiends_sanctuary_token_costs_1000_each_standby() {
    let mut d = duel(&[FIENDS_SANCTUARY]);
    activate(&mut d, FIENDS_SANCTUARY, vec![]);
    run(&mut d);
    assert_eq!(monsters(&d, 0), vec![METAL_FIEND_TOKEN]);
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main1);
    assert_eq!(d.players[0].lp, 7000);
    assert_eq!(monsters(&d, 0), vec![METAL_FIEND_TOKEN]);
}

#[test]
fn metal_reflect_slime_is_an_effect_monster_in_defense() {
    let mut d = duel(&[]);
    set_trap(&mut d, 0, 0, METAL_REFLECT_SLIME);
    activate_set(&mut d, CardRef::spell_trap(0, 0));
    run(&mut d);
    let z = zone_of(&d, 0, METAL_REFLECT_SLIME);
    let m = d.players[0].monsters[z].as_ref().unwrap();
    assert_eq!(m.position, Position::FaceUpDefense);
    assert_eq!(d.def(CardRef::monster(0, z)), 3000);
    assert!(m.trap_monster.is_some_and(|t| t.effect && t.level == 10));
}

#[test]
fn yu_jo_friendship_shares_lp_if_accepted() {
    let mut d = duel(&[YU_JO_FRIENDSHIP]);
    d.players[1].lp = 2000;
    activate(&mut d, YU_JO_FRIENDSHIP, vec![]);
    run(&mut d);
    assert_eq!(d.players[0].lp, 5000);
    assert_eq!(d.players[1].lp, 5000);
}

#[test]
fn unity_sets_def_to_the_original_defs() {
    let mut d = duel(&[UNITY]);
    place(&mut d, 0, 0, MYSTICAL_ELF, Position::FaceUpAttack);
    place(&mut d, 0, 1, GIANT_RAT, Position::FaceUpAttack);
    activate(&mut d, UNITY, vec![CardRef::monster(0, 0)]);
    run(&mut d);
    assert_eq!(d.def(CardRef::monster(0, 0)), 3450);
}

#[test]
fn guardian_elma_equips_an_equip_spell_from_the_graveyard() {
    let mut d = duel(&[GUARDIAN_ELMA]);
    up(&mut d, 0, 0, BUTTERFLY_DAGGER_ELMA);
    d.players[0].graveyard.push(BLACK_PENDANT.into());
    d.apply(Action::NormalSummon { hand_idx: 0, tributes: vec![] }).unwrap();
    run(&mut d);
    let z = zone_of(&d, 0, GUARDIAN_ELMA);
    assert_eq!(atk(&d, 0, z), 1800);
    let s = st_zone(&d, 0, BLACK_PENDANT);
    assert_eq!(d.players[0].spell_traps[s].as_ref().unwrap().equipped_to.is_some(), true);
    assert!(!in_grave(&d, 0, BLACK_PENDANT));
}

#[test]
fn a_guardian_can_be_set_but_not_summoned_without_its_equip_spell() {
    let d = duel(&[GUARDIAN_ELMA]);
    let acts = d.legal_actions();
    assert!(acts.iter().any(|a| matches!(a, Action::SetMonster { hand_idx: 0, .. })));
    assert!(!acts.iter().any(|a| matches!(a, Action::NormalSummon { hand_idx: 0, .. })));
}

#[test]
fn arsenal_robber_needs_only_a_deck() {
    // Their Deck holds no Equip Spell: it can still be activated, and does nothing.
    let mut d = duel(&[]);
    set_trap(&mut d, 0, 0, ARSENAL_ROBBER);
    let deck = d.players[1].deck.len();
    activate_set(&mut d, CardRef::spell_trap(0, 0));
    run(&mut d);
    assert!(in_grave(&d, 0, ARSENAL_ROBBER));
    assert_eq!(d.players[1].deck.len(), deck);
    assert!(d.players[1].graveyard.is_empty());
}

#[test]
fn morale_boost_counts_a_union_monster() {
    let mut d = third_turn(&[]);
    up(&mut d, 0, 0, MORALE_BOOST);
    place(&mut d, 0, 0, X_HEAD_CANNON, Position::FaceUpAttack);
    place(&mut d, 0, 1, Y_DRAGON_HEAD, Position::FaceUpAttack);
    let targets = options_at(&d, CardRef::monster(0, 1)).into_iter().find(|t| t == &[CardRef::monster(0, 0)]).expect("it can equip");
    d.apply(Action::Activate { source: CardRef::monster(0, 1), targets }).unwrap();
    run(&mut d);
    assert!(d.players[0].spell_traps.iter().flatten().any(|f| f.card == Y_DRAGON_HEAD));
    assert_eq!(d.players[0].lp, 9000);
}
