//! Champion of Black Magic (OCG, 2002-08-08) and the promos before it. New
//! here: Spell Counters (`spell_counters(...)`, `add_spell_counters`,
//! `remove_spell_counters`, `remove_field_spell_counters`), Skill Drain's
//! `negate_effects`, `excavate_spell_trap`, `battlers_original_atk_200`,
//! `destroy_weaker_attackers`, `fusion_summon_only`, the forced attacks of
//! Diffusion Wave-Motion and `to_extra_deck_at_end_phase`.
#![allow(dead_code)]
use crate::common::*;
use duel_core::action::AttackTarget;
use duel_core::*;

const SKILL_DRAIN: CardId = 82732705;
const ROYAL_MAGICAL_LIBRARY: CardId = 70791313;
const PITCH_BLACK_POWER_STONE: CardId = 34029630;
const MAGICAL_MERCHANT: CardId = 32362575;
const CONTINUOUS_DESTRUCTION_PUNCH: CardId = 68057622;
const MY_BODY_AS_A_SHIELD: CardId = 69279219;
const DARK_PALADIN: CardId = 98502113; // 2900/2400
const CATS_EAR_TRIBE: CardId = 95841282; // 200/100
const ARMOR_EXE: CardId = 7180418;
const DIFFUSION_WAVE_MOTION: CardId = 87880531;
const MAGICAL_SCIENTIST: CardId = 34206604;
const DOUBLE_SPELL: CardId = 24096228;
const BLACK_PENDANT: CardId = 65169794;

const GYAKU_GIRE_PANDA: CardId = 9817927; // 800/1600
const POT_OF_GREED: CardId = 55144522;
const DARK_HOLE: CardId = 53129443;
const MST: CardId = 5318639;
const SUMMONED_SKULL: CardId = 70781052; // 2500/1200
const VORSE_RAIDER: CardId = 14898066; // 1900/1200
const MYSTICAL_ELF: CardId = 15025844; // 800/2000
const DARK_MAGICIAN: CardId = 36996508; // Spellcaster L7 2500/2100
const BLUE_EYES: CardId = 89631139;
const FLAME_SWORDSMAN: CardId = 45231177; // Fusion L5 1800/1600

fn st(d: &Duel, p: PlayerId, z: usize) -> Option<CardId> {
    d.players[p].spell_traps[z].as_ref().map(|m| m.card)
}

fn st_zone(d: &Duel, p: PlayerId, id: CardId) -> usize {
    d.players[p].spell_traps.iter().position(|s| s.as_ref().is_some_and(|s| s.card == id)).expect("on the field")
}

#[test]
fn the_cards_load() {
    let db = db();
    for id in [SKILL_DRAIN, ROYAL_MAGICAL_LIBRARY, PITCH_BLACK_POWER_STONE, MAGICAL_MERCHANT, CONTINUOUS_DESTRUCTION_PUNCH, MY_BODY_AS_A_SHIELD, DARK_PALADIN, CATS_EAR_TRIBE, ARMOR_EXE, DIFFUSION_WAVE_MOTION, MAGICAL_SCIENTIST] {
        assert!(!db.get(id).unwrap().effects.is_empty(), "{id}");
    }
}

#[test]
fn skill_drain_negates_face_up_monsters() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, GYAKU_GIRE_PANDA, Position::FaceUpAttack);
    place(&mut d, 1, 0, VORSE_RAIDER, Position::FaceUpAttack);
    place(&mut d, 1, 1, MYSTICAL_ELF, Position::FaceUpAttack);
    assert_eq!(atk(&d, 0, 0), 1800);
    up(&mut d, 1, 0, SKILL_DRAIN);
    assert_eq!(atk(&d, 0, 0), 800);
}

#[test]
fn royal_magical_library_counts_spells_and_draws() {
    let mut d = duel(&[POT_OF_GREED]);
    place(&mut d, 0, 0, ROYAL_MAGICAL_LIBRARY, Position::FaceUpAttack);
    activate(&mut d, POT_OF_GREED, vec![]);
    run(&mut d);
    assert_eq!(d.players[0].monsters[0].as_ref().unwrap().spell_counters, 1);
    // Not yet 3.
    assert!(options_at(&d, CardRef::monster(0, 0)).is_empty());
    d.players[0].monsters[0].as_mut().unwrap().spell_counters = 3;
    let hand = d.players[0].hand.len();
    let targets = options_at(&d, CardRef::monster(0, 0)).into_iter().next().expect("it can be used");
    d.apply(Action::Activate { source: CardRef::monster(0, 0), targets }).unwrap();
    run(&mut d);
    assert_eq!(d.players[0].hand.len(), hand + 1);
    assert_eq!(d.players[0].monsters[0].as_ref().unwrap().spell_counters, 0);
}

#[test]
fn pitch_black_power_stone_is_activated_with_3_counters() {
    let mut d = duel(&[]);
    set_trap(&mut d, 0, 0, PITCH_BLACK_POWER_STONE);
    let targets = options_at(&d, CardRef::spell_trap(0, 0)).into_iter().next().expect("it can be activated");
    d.apply(Action::Activate { source: CardRef::spell_trap(0, 0), targets }).unwrap();
    run(&mut d);
    assert_eq!(st(&d, 0, 0), Some(PITCH_BLACK_POWER_STONE));
    assert_eq!(d.players[0].spell_traps[0].as_ref().unwrap().spell_counters, 3);
}

#[test]
fn magical_merchant_excavates_until_a_spell() {
    let mut d = duel(&[]);
    // The top of the Deck is its end.
    d.players[0].deck = vec![VORSE_RAIDER, VORSE_RAIDER, MST, SUMMONED_SKULL, VORSE_RAIDER].into();
    place(&mut d, 0, 0, MAGICAL_MERCHANT, Position::FaceDownDefense);
    d.apply(Action::FlipSummon { zone: 0 }).unwrap();
    run(&mut d);
    assert!(d.players[0].hand.iter().any(|&c| c == MST));
    assert!(in_grave(&d, 0, SUMMONED_SKULL));
    assert_eq!(d.players[0].deck.len(), 2);
}

#[test]
fn cats_ear_tribe_makes_its_attacker_200() {
    let mut d = third_turn(&[]);
    place(&mut d, 0, 0, SUMMONED_SKULL, Position::FaceUpAttack);
    place(&mut d, 1, 0, CATS_EAR_TRIBE, Position::FaceUpAttack);
    to_phase(&mut d, Phase::Battle);
    attack_monster(&mut d, 0, 0);
    run(&mut d);
    // 200 against 200: both destroyed.
    assert!(in_grave(&d, 0, SUMMONED_SKULL));
    assert!(in_grave(&d, 1, CATS_EAR_TRIBE));
}

#[test]
fn continuous_destruction_punch_destroys_a_weaker_attacker() {
    let mut d = third_turn(&[]);
    place(&mut d, 0, 0, VORSE_RAIDER, Position::FaceUpAttack);
    place(&mut d, 1, 0, MYSTICAL_ELF, Position::FaceUpDefense);
    up(&mut d, 1, 0, CONTINUOUS_DESTRUCTION_PUNCH);
    to_phase(&mut d, Phase::Battle);
    attack_monster(&mut d, 0, 0);
    run(&mut d);
    assert!(in_grave(&d, 0, VORSE_RAIDER));
    assert_eq!(monster(&d, 1, 0), Some(MYSTICAL_ELF));
    assert_eq!(d.players[0].lp, 7900);
}

#[test]
fn my_body_as_a_shield_negates_dark_hole() {
    let mut d = duel(&[DARK_HOLE]);
    place(&mut d, 0, 0, VORSE_RAIDER, Position::FaceUpAttack);
    place(&mut d, 1, 0, MYSTICAL_ELF, Position::FaceUpAttack);
    set_trap(&mut d, 1, 0, MY_BODY_AS_A_SHIELD);
    activate(&mut d, DARK_HOLE, vec![]);
    assert!(respond(&mut d, CardRef::spell_trap(1, 0), |_| true));
    run(&mut d);
    assert_eq!(monster(&d, 0, 0), Some(VORSE_RAIDER));
    assert_eq!(monster(&d, 1, 0), Some(MYSTICAL_ELF));
    assert_eq!(d.players[1].lp, 6500);
    assert!(in_grave(&d, 0, DARK_HOLE));
}

#[test]
fn dark_paladin_gains_500_for_each_dragon() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, DARK_PALADIN, Position::FaceUpAttack);
    d.players[1].graveyard = vec![BLUE_EYES].into();
    assert_eq!(atk(&d, 0, 0), 3400);
}

#[test]
fn armor_exe_is_destroyed_with_no_spell_counter() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, ARMOR_EXE, Position::FaceUpAttack);
    next_turn(&mut d, Phase::Main1);
    assert!(in_grave(&d, 0, ARMOR_EXE));
}

#[test]
fn diffusion_wave_motion_lets_only_its_target_attack() {
    let mut d = third_turn(&[DIFFUSION_WAVE_MOTION]);
    place(&mut d, 0, 0, DARK_MAGICIAN, Position::FaceUpAttack);
    place(&mut d, 0, 1, VORSE_RAIDER, Position::FaceUpAttack);
    place(&mut d, 1, 0, MYSTICAL_ELF, Position::FaceUpAttack);
    place(&mut d, 1, 1, MYSTICAL_ELF, Position::FaceUpAttack);
    activate(&mut d, DIFFUSION_WAVE_MOTION, vec![CardRef::monster(0, 0)]);
    run(&mut d);
    assert_eq!(d.players[0].lp, 7000);
    to_phase(&mut d, Phase::Battle);
    assert!(attack_options(&d, 1).is_empty());
    attack_monster(&mut d, 0, 0);
    run(&mut d);
    // It attacks every monster once each.
    assert_eq!(attack_options(&d, 0), vec![AttackTarget::Monster(1)]);
}

#[test]
fn magical_scientist_summons_a_fusion_that_goes_back_at_the_end_phase() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, MAGICAL_SCIENTIST, Position::FaceUpAttack);
    d.players[0].extra = vec![FLAME_SWORDSMAN].into();
    let targets = options_at(&d, CardRef::monster(0, 0)).into_iter().next().expect("it can be used");
    d.apply(Action::Activate { source: CardRef::monster(0, 0), targets }).unwrap();
    run(&mut d);
    assert!(monsters(&d, 0).contains(&FLAME_SWORDSMAN));
    assert_eq!(d.players[0].lp, 7000);
    to_phase(&mut d, Phase::End);
    assert!(!monsters(&d, 0).contains(&FLAME_SWORDSMAN));
    assert!(d.players[0].extra.iter().any(|&c| c == FLAME_SWORDSMAN));
}

#[test]
fn double_spell_uses_dark_hole_from_the_opponents_graveyard() {
    let mut d = duel(&[DOUBLE_SPELL, POT_OF_GREED]);
    place(&mut d, 0, 0, VORSE_RAIDER, Position::FaceUpAttack);
    place(&mut d, 1, 0, MYSTICAL_ELF, Position::FaceUpAttack);
    d.players[1].graveyard.push(DARK_HOLE.into());
    activate(&mut d, DOUBLE_SPELL, vec![CardRef::new(1, Location::Grave, 0)]);
    run(&mut d);
    assert!(in_grave(&d, 0, POT_OF_GREED));
    assert!(in_grave(&d, 0, DOUBLE_SPELL));
    assert_eq!(monster(&d, 0, 0), None);
    assert_eq!(monster(&d, 1, 0), None);
    // Dark Hole stays in its owner's GY.
    assert!(in_grave(&d, 1, DARK_HOLE));
    assert!(!in_grave(&d, 0, DARK_HOLE));
}

#[test]
fn double_spell_puts_an_equip_spell_on_its_users_field() {
    let mut d = duel(&[DOUBLE_SPELL, POT_OF_GREED]);
    place(&mut d, 0, 0, VORSE_RAIDER, Position::FaceUpAttack);
    d.players[1].graveyard.push(BLACK_PENDANT.into());
    activate(&mut d, DOUBLE_SPELL, vec![CardRef::new(1, Location::Grave, 0)]);
    run(&mut d);
    let z = st_zone(&d, 0, BLACK_PENDANT);
    assert_eq!(d.players[0].spell_traps[z].as_ref().unwrap().owner, Some(1));
    assert_eq!(atk(&d, 0, 0), 2400);
    assert!(!in_grave(&d, 1, BLACK_PENDANT));
}

#[test]
fn double_spell_needs_a_spell_it_could_use() {
    // No monster to equip, no Double Spell to copy, no Spell to discard.
    let mut d = duel(&[DOUBLE_SPELL, POT_OF_GREED]);
    d.players[1].graveyard.push(BLACK_PENDANT.into());
    d.players[1].graveyard.push(DOUBLE_SPELL.into());
    assert!(options_at(&d, hand_ref(&d, 0, DOUBLE_SPELL)).is_empty());
    place(&mut d, 0, 0, VORSE_RAIDER, Position::FaceUpAttack);
    assert!(!options_at(&d, hand_ref(&d, 0, DOUBLE_SPELL)).is_empty());
    let mut d = duel(&[DOUBLE_SPELL]);
    place(&mut d, 0, 0, VORSE_RAIDER, Position::FaceUpAttack);
    d.players[1].graveyard.push(BLACK_PENDANT.into());
    assert!(options_at(&d, hand_ref(&d, 0, DOUBLE_SPELL)).is_empty());
}
