//! The late 2004 Structure Decks (Dragon's Roar, Zombie Madness, Blaze of
//! Destruction, Fury from the Deep), the Duel Monsters International 2
//! promos and Overpowering Eye (Premium Pack 8). New here: `lower_of`,
//! `cannot_be_tributed_this_turn`, a Summon Tributing or banishing a card by
//! name, `direct_attack_this_turn` without a limit.
#![allow(dead_code)]
use super::ygoscript_sod::RAIGEKI;
use super::ygoscript_the_new_ruler::*;
use duel_core::action::AttackTarget;
use duel_core::engine::PromptKind;
use duel_core::*;

pub const RED_EYES_DARKNESS_DRAGON: CardId = 96561011; // dragon dark L9 2400/2000
pub const RED_EYES_BLACK_DRAGON: CardId = 74677422; // dragon dark L7 2400/2000
pub const VAMPIRE_GENESIS: CardId = 22056710; // zombie dark L8 3000/2100
pub const VAMPIRE_LORD: CardId = 53839837; // zombie dark L5 2000/1500
pub const SKULL_SERVANT: CardId = 32274490; // zombie dark L1 300/200
pub const BONE_MOUSE: CardId = 21239280; // zombie dark L1 400/300
pub const ARMORED_ZOMBIE: CardId = 20277860; // zombie dark L3 1500/0
pub const PYRAMID_TURTLE: CardId = 77044671; // zombie earth L4 1200/1400
pub const OVERPOWERING_EYE: CardId = 60577362;
pub const KAIBAMAN: CardId = 34627841; // warrior light L3 200/700
pub const MIND_CONTROL: CardId = 37520316;
pub const SILENT_SWORDSMAN_LV5_LATE: CardId = 74388798;
pub const SILENT_SWORDSMAN_LV7_LATE: CardId = 37267041;
pub const INFERNAL_FLAME_EMPEROR: CardId = 19847532; // pyro fire L9 2700/1600
pub const DARKFIRE_SOLDIER_1: CardId = 5388481; // pyro fire L4
pub const NEO_DAEDALUS: CardId = 10485110; // sea serpent water L8 2900/1600
pub const LEVIA_DRAGON_DAEDALUS: CardId = 37721209; // sea serpent water L7 2600/1500
pub const UMI_LATE: CardId = 22702055;
pub const SANGAN_LATE: CardId = 26202165; // fiend dark L3

fn hand0() -> CardRef {
    CardRef::hand(0, 0)
}

fn face_up_st(d: &mut Duel, p: PlayerId, zone: usize, id: CardId) {
    d.players[p].spell_traps[zone] = Some(state::FieldCard::new(id, Position::FaceUpAttack, 0));
}

fn can_summon(d: &Duel, hand_idx: usize) -> bool {
    d.legal_actions().iter().any(|a| matches!(a, Action::NormalSummon { hand_idx: h, .. } | Action::SetMonster { hand_idx: h, .. } if *h == hand_idx))
}

/// The cost-and-target lists a trigger waiting offers.
fn trigger_options(d: &Duel) -> Vec<Vec<CardRef>> {
    let PromptKind::ChooseTargets { source } = d.prompt().kind else { return Vec::new() };
    options_at(d, source)
}

#[test]
fn every_card_has_its_effects() {
    let db = db();
    for id in [
        RED_EYES_DARKNESS_DRAGON, VAMPIRE_GENESIS, OVERPOWERING_EYE, KAIBAMAN, MIND_CONTROL, SILENT_SWORDSMAN_LV7_LATE, INFERNAL_FLAME_EMPEROR,
        NEO_DAEDALUS,
    ] {
        assert!(!db.get(id).unwrap().effects.is_empty(), "{id}");
    }
}

// Red-Eyes Darkness Dragon.

#[test]
fn red_eyes_darkness_dragon_is_summoned_only_by_tributing_a_red_eyes_black_dragon() {
    let mut d = duel(&[RED_EYES_DARKNESS_DRAGON]);
    assert!(options_at(&d, hand0()).is_empty(), "no Red-Eyes Black Dragon");
    atk_pos(&mut d, 0, 0, SILVER_FANG);
    atk_pos(&mut d, 0, 1, SILVER_FANG);
    assert!(options_at(&d, hand0()).is_empty(), "no other monster will do");
    assert!(!can_summon(&d, 0), "it can be neither Normal Summoned nor Set, Tributes or not");
    atk_pos(&mut d, 0, 2, RED_EYES_BLACK_DRAGON);
    assert!(!can_summon(&d, 0));
    play(&mut d, hand0(), any);
    assert!(in_grave(&d, 0, RED_EYES_BLACK_DRAGON));
    assert!(!in_grave(&d, 0, SILVER_FANG));
    assert_eq!(monsters(&d, 0), vec![SILVER_FANG, SILVER_FANG, RED_EYES_DARKNESS_DRAGON]);
    // The Tribute is in the Graveyard: a Dragon.
    assert_eq!(atk(&d, 0, 2), 2400 + 300);
}

#[test]
fn red_eyes_darkness_dragon_may_tribute_a_face_down_red_eyes_black_dragon() {
    let mut d = duel(&[RED_EYES_DARKNESS_DRAGON]);
    place(&mut d, 0, 0, RED_EYES_BLACK_DRAGON, Position::FaceDownDefense);
    assert!(!options_at(&d, hand0()).is_empty());
    play(&mut d, hand0(), any);
    assert_eq!(monsters(&d, 0), vec![RED_EYES_DARKNESS_DRAGON]);
}

#[test]
fn red_eyes_darkness_dragon_gains_300_for_each_dragon_in_the_graveyard() {
    let mut d = duel(&[]);
    atk_pos(&mut d, 0, 0, RED_EYES_DARKNESS_DRAGON);
    assert_eq!(atk(&d, 0, 0), 2400);
    d.players[0].graveyard = vec![BLUE_EYES_WHITE_DRAGON, RED_EYES_BLACK_DRAGON, SILVER_FANG].into();
    assert_eq!(atk(&d, 0, 0), 3000);
    d.players[1].graveyard = vec![BLUE_EYES_WHITE_DRAGON].into();
    assert_eq!(atk(&d, 0, 0), 3000, "only its controller's Graveyard");
}

#[test]
fn red_eyes_darkness_dragon_cannot_be_special_summoned_by_other_ways() {
    let mut d = duel(&[MONSTER_REBORN]);
    d.players[0].graveyard = vec![RED_EYES_DARKNESS_DRAGON].into();
    assert!(options_at(&d, hand0()).is_empty(), "not from the Graveyard");
    d.players[0].grave_proper.push(RED_EYES_DARKNESS_DRAGON);
    assert!(options_at(&d, hand0()).is_empty(), "not even once properly summoned");
}

// Vampire Genesis.

#[test]
fn vampire_genesis_is_summoned_by_banishing_a_vampire_lord_you_control() {
    let mut d = duel(&[VAMPIRE_GENESIS]);
    assert!(options_at(&d, hand0()).is_empty());
    atk_pos(&mut d, 0, 0, SILVER_FANG);
    assert!(options_at(&d, hand0()).is_empty());
    atk_pos(&mut d, 1, 0, VAMPIRE_LORD);
    assert!(options_at(&d, hand0()).is_empty(), "the opponent's does not count");
    atk_pos(&mut d, 0, 1, VAMPIRE_LORD);
    assert!(!can_summon(&d, 0));
    play(&mut d, hand0(), any);
    assert_eq!(monsters(&d, 0), vec![SILVER_FANG, VAMPIRE_GENESIS]);
    assert_eq!(d.players[0].banished.to_vec(), vec![VAMPIRE_LORD]);
    assert!(!in_grave(&d, 0, VAMPIRE_LORD));
}

#[test]
fn vampire_genesis_may_banish_a_face_down_vampire_lord() {
    let mut d = duel(&[VAMPIRE_GENESIS]);
    place(&mut d, 0, 0, VAMPIRE_LORD, Position::FaceDownDefense);
    assert!(!options_at(&d, hand0()).is_empty());
}

#[test]
fn vampire_genesis_is_never_special_summoned_by_other_ways() {
    let mut d = duel(&[MONSTER_REBORN]);
    d.players[0].graveyard = vec![VAMPIRE_GENESIS].into();
    d.players[0].grave_proper.push(VAMPIRE_GENESIS);
    assert!(options_at(&d, hand0()).is_empty());
}

#[test]
fn vampire_genesis_discards_a_zombie_to_summon_a_lower_level_zombie() {
    let mut d = duel(&[ARMORED_ZOMBIE, SILVER_FANG, SKULL_SERVANT]);
    atk_pos(&mut d, 0, 0, VAMPIRE_GENESIS);
    d.players[0].graveyard = vec![SKULL_SERVANT, BONE_MOUSE, PYRAMID_TURTLE, SILVER_FANG].into();
    let source = m(0, 0);
    let opts = options_at(&d, source);
    assert!(!opts.is_empty());
    // The Level 1 Zombie in the hand has nothing lower to bring back, the
    // Beast is no Zombie.
    let hand = CardRef::hand(0, 0);
    assert_eq!(opts.len(), 2, "discard the Level 3, bring back either Level 1 Zombie");
    assert!(opts.iter().all(|t| t.len() == 2 && t[0] == hand));
    let targets: Vec<usize> = opts.iter().map(|t| t[1].idx).collect();
    assert_eq!(targets, vec![0, 1]);
    d.apply(Action::Activate { source, targets: opts[1].clone() }).unwrap();
    run(&mut d);
    assert!(in_grave(&d, 0, ARMORED_ZOMBIE));
    assert_eq!(monsters(&d, 0), vec![VAMPIRE_GENESIS, BONE_MOUSE]);
    assert_eq!(d.players[0].hand.len(), 2);
    assert!(!in_grave(&d, 0, BONE_MOUSE));
    assert!(in_grave(&d, 0, SKULL_SERVANT) && in_grave(&d, 0, PYRAMID_TURTLE));
    // Once per turn.
    assert!(options_at(&d, source).is_empty());
}

#[test]
fn vampire_genesis_needs_a_lower_level_zombie_to_bring_back_and_a_free_zone() {
    // Only Zombies of its own Level or higher in the Graveyard: no.
    let mut d = duel(&[ARMORED_ZOMBIE]);
    atk_pos(&mut d, 0, 0, VAMPIRE_GENESIS);
    d.players[0].graveyard = vec![ARMORED_ZOMBIE, PYRAMID_TURTLE, SILVER_FANG].into();
    assert!(options_at(&d, m(0, 0)).is_empty());
    // A Zombie to bring back, but none to discard.
    let mut d = duel(&[SILVER_FANG]);
    atk_pos(&mut d, 0, 0, VAMPIRE_GENESIS);
    d.players[0].graveyard = vec![SKULL_SERVANT].into();
    assert!(options_at(&d, m(0, 0)).is_empty());
    // A full field.
    let mut d = duel(&[ARMORED_ZOMBIE]);
    atk_pos(&mut d, 0, 0, VAMPIRE_GENESIS);
    for z in 1..5 {
        atk_pos(&mut d, 0, z, SILVER_FANG);
    }
    d.players[0].graveyard = vec![SKULL_SERVANT].into();
    assert!(options_at(&d, m(0, 0)).is_empty());
}

#[test]
fn vampire_genesis_discards_a_higher_level_zombie_to_reach_a_higher_one() {
    let mut d = duel(&[VAMPIRE_LORD, ARMORED_ZOMBIE]);
    atk_pos(&mut d, 0, 0, VAMPIRE_GENESIS);
    d.players[0].graveyard = vec![PYRAMID_TURTLE, SKULL_SERVANT].into();
    // The Level 5 can bring back either; the Level 3 only the Level 1.
    let opts = options_at(&d, m(0, 0));
    assert_eq!(opts.len(), 3);
    assert!(opts.contains(&vec![CardRef::hand(0, 0), CardRef::grave(0, 0)]));
    assert!(opts.contains(&vec![CardRef::hand(0, 0), CardRef::grave(0, 1)]));
    assert!(opts.contains(&vec![CardRef::hand(0, 1), CardRef::grave(0, 1)]));
}

// Overpowering Eye.

#[test]
fn overpowering_eye_lets_a_small_zombie_attack_directly() {
    let mut d = third(&[OVERPOWERING_EYE]);
    atk_pos(&mut d, 0, 0, VAMPIRE_LORD);
    atk_pos(&mut d, 0, 1, VAMPIRE_GENESIS);
    atk_pos(&mut d, 0, 2, SILVER_FANG);
    place(&mut d, 0, 3, PYRAMID_TURTLE, Position::FaceDownDefense);
    atk_pos(&mut d, 1, 0, SILVER_FANG);
    // 2000 or less ATK, a Zombie, face-up: Vampire Lord alone.
    assert_eq!(options_at(&d, hand0()), vec![vec![m(0, 0)]]);
    play(&mut d, hand0(), any);
    to_phase(&mut d, Phase::Battle);
    assert!(attack_options(&d, 0).contains(&AttackTarget::Direct));
    assert!(!attack_options(&d, 1).contains(&AttackTarget::Direct));
    assert!(!attack_options(&d, 2).contains(&AttackTarget::Direct));
    direct(&mut d, 0);
    assert_eq!(lp(&d)[1], 8000 - 2000);
}

#[test]
fn overpowering_eye_lasts_this_turn_only() {
    let mut d = third(&[OVERPOWERING_EYE]);
    atk_pos(&mut d, 0, 0, VAMPIRE_LORD);
    atk_pos(&mut d, 1, 0, SILVER_FANG);
    play(&mut d, hand0(), any);
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Battle);
    assert!(!attack_options(&d, 0).contains(&AttackTarget::Direct));
}

#[test]
fn overpowering_eye_needs_a_battle_phase_and_a_zombie() {
    // Turn 1 has no Battle Phase.
    let mut d = duel(&[OVERPOWERING_EYE]);
    atk_pos(&mut d, 0, 0, VAMPIRE_LORD);
    assert!(options_at(&d, hand0()).is_empty());
    let mut d = third(&[OVERPOWERING_EYE]);
    atk_pos(&mut d, 0, 0, SILVER_FANG);
    atk_pos(&mut d, 0, 1, VAMPIRE_GENESIS);
    assert!(options_at(&d, hand0()).is_empty());
}

// Kaibaman.

#[test]
fn kaibaman_is_tributed_for_a_blue_eyes_white_dragon_from_the_hand() {
    let mut d = duel(&[BLUE_EYES_WHITE_DRAGON]);
    assert!(options_at(&d, m(0, 0)).is_empty());
    atk_pos(&mut d, 0, 0, KAIBAMAN);
    assert!(!options_at(&d, m(0, 0)).is_empty());
    play(&mut d, m(0, 0), any);
    assert!(in_grave(&d, 0, KAIBAMAN));
    assert_eq!(monsters(&d, 0), vec![BLUE_EYES_WHITE_DRAGON]);
    assert!(d.players[0].hand.is_empty());
}

#[test]
fn kaibaman_needs_a_blue_eyes_white_dragon_in_the_hand_and_a_face_up_card() {
    let mut d = duel(&[SILVER_FANG]);
    atk_pos(&mut d, 0, 0, KAIBAMAN);
    assert!(options_at(&d, m(0, 0)).is_empty());
    d.players[0].deck = vec![BLUE_EYES_WHITE_DRAGON].into();
    assert!(options_at(&d, m(0, 0)).is_empty(), "not from the Deck");
    let mut d = duel(&[BLUE_EYES_WHITE_DRAGON]);
    place(&mut d, 0, 0, KAIBAMAN, Position::FaceDownDefense);
    assert!(options_at(&d, m(0, 0)).is_empty(), "not while face-down");
}

// Silent Swordsman LV7.

#[test]
fn silent_swordsman_lv7_negates_every_spell_effect_on_the_field() {
    let mut d = duel(&[RAIGEKI]);
    atk_pos(&mut d, 0, 0, SILENT_SWORDSMAN_LV7_LATE);
    atk_pos(&mut d, 1, 0, SILVER_FANG);
    play(&mut d, hand0(), any);
    assert!(in_grave(&d, 0, RAIGEKI));
    assert_eq!(monsters(&d, 1), vec![SILVER_FANG], "Raigeki did nothing");
    // Not a Trap's, and not once it is gone.
    let mut d = duel(&[RAIGEKI]);
    atk_pos(&mut d, 1, 0, SILVER_FANG);
    play(&mut d, hand0(), any);
    assert!(monsters(&d, 1).is_empty());
}

#[test]
fn silent_swordsman_lv7_negates_the_opponents_spells_too() {
    let mut d = theirs(&[], &[RAIGEKI]);
    atk_pos(&mut d, 1, 0, SILVER_FANG);
    atk_pos(&mut d, 0, 0, SILENT_SWORDSMAN_LV7_LATE);
    atk_pos(&mut d, 0, 1, SILVER_FANG);
    let source = CardRef::hand(1, 0);
    let targets = options_at(&d, source).into_iter().next().expect("they can activate it");
    d.apply(Action::Activate { source, targets }).unwrap();
    run(&mut d);
    assert_eq!(monsters(&d, 0).len(), 2);
    assert_eq!(monsters(&d, 1).len(), 1);
}

#[test]
fn silent_swordsman_lv7_is_summoned_only_by_silent_swordsman_lv5() {
    // Not Normal Summoned or Set, with any Tributes.
    let mut d = duel(&[SILENT_SWORDSMAN_LV7_LATE]);
    atk_pos(&mut d, 0, 0, SILVER_FANG);
    atk_pos(&mut d, 0, 1, SILVER_FANG);
    assert!(!can_summon(&d, 0));
    // Not by Monster Reborn from the Graveyard, never properly summoned.
    let mut d = duel(&[MONSTER_REBORN]);
    d.players[0].graveyard = vec![SILENT_SWORDSMAN_LV7_LATE].into();
    assert!(options_at(&d, hand0()).is_empty());
    // Nor after a proper Summon (as ygopro and EDOPro).
    d.players[0].grave_proper.push(SILENT_SWORDSMAN_LV7_LATE);
    assert!(options_at(&d, hand0()).is_empty());
}

#[test]
fn silent_swordsman_lv5_brings_silent_swordsman_lv7_that_negates_spells() {
    let mut d = third(&[SILENT_SWORDSMAN_LV7_LATE]);
    atk_pos(&mut d, 0, 0, SILENT_SWORDSMAN_LV5_LATE);
    direct(&mut d, 0);
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main1);
    assert_eq!(monsters(&d, 0), vec![SILENT_SWORDSMAN_LV7_LATE]);
    d.players[0].hand = vec![RAIGEKI].into();
    atk_pos(&mut d, 1, 0, SILVER_FANG);
    play(&mut d, hand0(), any);
    assert_eq!(monsters(&d, 1), vec![SILVER_FANG]);
}

// Mind Control.

#[test]
fn mind_control_takes_any_monster_of_theirs_until_the_end_phase() {
    let mut d = third(&[MIND_CONTROL]);
    atk_pos(&mut d, 1, 0, SILVER_FANG);
    place(&mut d, 1, 1, SANGAN_LATE, Position::FaceDownDefense);
    let opts = options_at(&d, hand0());
    assert_eq!(opts.len(), 2, "the face-down one too");
    play(&mut d, hand0(), |t| t == [m(1, 0)]);
    assert_eq!(monsters(&d, 0), vec![SILVER_FANG]);
    assert_eq!(monsters(&d, 1), vec![SANGAN_LATE]);
    assert!(in_grave(&d, 0, MIND_CONTROL));
    // End of the turn: back to its owner.
    next_turn(&mut d, Phase::Main1);
    assert!(monsters(&d, 0).is_empty());
    assert_eq!(monsters(&d, 1).len(), 2);
}

#[test]
fn mind_control_cannot_be_activated_without_a_target_or_a_free_zone() {
    let mut d = duel(&[MIND_CONTROL]);
    assert!(options_at(&d, hand0()).is_empty());
    atk_pos(&mut d, 1, 0, SILVER_FANG);
    for z in 0..5 {
        atk_pos(&mut d, 0, z, SILVER_FANG);
    }
    assert!(options_at(&d, hand0()).is_empty());
}

#[test]
fn mind_control_stops_the_monster_attacking_and_being_tributed_for_this_turn() {
    let mut d = third(&[MIND_CONTROL, VAMPIRE_LORD]);
    atk_pos(&mut d, 1, 0, SILVER_FANG);
    play(&mut d, hand0(), any);
    assert_eq!(monsters(&d, 0), vec![SILVER_FANG]);
    // Level 5: it needs 1 Tribute, and the only monster is the one taken.
    assert!(!can_summon(&d, 0));
    to_phase(&mut d, Phase::Battle);
    assert!(attack_options(&d, 0).is_empty(), "it cannot declare an attack");
}

#[test]
fn mind_control_ban_on_tributing_lifts_when_the_monster_goes_home() {
    let mut d = third(&[MIND_CONTROL]);
    atk_pos(&mut d, 1, 0, SILVER_FANG);
    play(&mut d, hand0(), any);
    next_turn(&mut d, Phase::Main1);
    d.players[1].hand = vec![VAMPIRE_LORD].into();
    assert!(can_summon(&d, 0), "Tributed by its owner again");
}

// Infernal Flame Emperor.

/// A duel where Infernal Flame Emperor is about to be Tribute Summoned from
/// the hand with its 2 Tributes, with `fire` FIRE monsters in the Graveyard
/// and `traps` Set Traps on the field (alternating sides).
fn emperor_duel(fire: usize, traps: usize) -> Duel {
    let mut d = duel(&[INFERNAL_FLAME_EMPEROR]);
    atk_pos(&mut d, 0, 0, SILVER_FANG);
    atk_pos(&mut d, 0, 1, SILVER_FANG);
    d.players[0].graveyard = vec![DARKFIRE_SOLDIER_1; fire].into();
    for k in 0..traps {
        set_trap(&mut d, k % 2, k / 2, TRAP_HOLE);
    }
    d
}

#[test]
fn infernal_flame_emperor_cannot_be_special_summoned() {
    let mut d = duel(&[MONSTER_REBORN]);
    d.players[0].graveyard = vec![INFERNAL_FLAME_EMPEROR].into();
    d.players[0].grave_proper.push(INFERNAL_FLAME_EMPEROR);
    assert!(options_at(&d, hand0()).is_empty());
}

#[test]
fn infernal_flame_emperor_banishes_up_to_the_spell_traps_and_destroys_that_many() {
    let mut d = emperor_duel(6, 3);
    summon(&mut d, vec![0, 1]);
    let opts = trigger_options(&d);
    assert!(!opts.is_empty(), "its trigger is offered");
    // 1 to 3 FIRE monsters (the Spell/Trap Cards on the field), never 0 and
    // never 4 or more.
    let sizes: Vec<usize> = opts.iter().map(|t| t.len()).collect();
    assert_eq!(sizes.iter().min(), Some(&1));
    assert_eq!(sizes.iter().max(), Some(&3));
    let two = opts.into_iter().find(|t| t.len() == 2).unwrap();
    let PromptKind::ChooseTargets { source } = d.prompt().kind else { panic!("a trigger") };
    d.apply(Action::Activate { source, targets: two }).unwrap();
    run(&mut d);
    assert_eq!(d.players[0].banished.to_vec(), vec![DARKFIRE_SOLDIER_1; 2]);
    assert_eq!(d.players[0].graveyard.iter().filter(|&&c| c == DARKFIRE_SOLDIER_1).count(), 4);
    let left = (0..2).map(|p| d.players[p].spell_traps.iter().flatten().count()).sum::<usize>();
    assert_eq!(left, 1, "2 of the 3 destroyed");
}

#[test]
fn infernal_flame_emperor_banishes_no_more_than_5() {
    let mut d = emperor_duel(7, 8);
    summon(&mut d, vec![0, 1]);
    let opts = trigger_options(&d);
    assert_eq!(opts.iter().map(|t| t.len()).max(), Some(5));
    let five = opts.into_iter().find(|t| t.len() == 5).unwrap();
    let PromptKind::ChooseTargets { source } = d.prompt().kind else { panic!("a trigger") };
    d.apply(Action::Activate { source, targets: five }).unwrap();
    run(&mut d);
    assert_eq!(d.players[0].banished.len(), 5);
    let left = (0..2).map(|p| d.players[p].spell_traps.iter().flatten().count()).sum::<usize>();
    assert_eq!(left, 3);
}

#[test]
fn infernal_flame_emperor_needs_a_fire_monster_and_a_spell_trap() {
    let mut d = emperor_duel(0, 3);
    summon(&mut d, vec![0, 1]);
    assert!(trigger_options(&d).is_empty(), "no FIRE monster in the Graveyard");
    let mut d = emperor_duel(3, 0);
    summon(&mut d, vec![0, 1]);
    assert!(trigger_options(&d).is_empty(), "no Spell/Trap on the field");
    assert_eq!(d.players[0].banished.len(), 0);
}

#[test]
fn infernal_flame_emperor_does_nothing_when_set_or_flip_summoned() {
    // Set, then Flip Summoned: not a Tribute Summon.
    let mut d = emperor_duel(3, 3);
    d.apply(Action::SetMonster { hand_idx: 0, tributes: vec![0, 1] }).unwrap();
    let zone = zone_of(&d, 0, INFERNAL_FLAME_EMPEROR);
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main1);
    d.apply(Action::FlipSummon { zone }).unwrap();
    assert!(trigger_options(&d).is_empty());
}

// Ocean Dragon Lord - Neo-Daedalus.

#[test]
fn neo_daedalus_is_summoned_only_by_tributing_levia_dragon_daedalus() {
    let mut d = duel(&[NEO_DAEDALUS]);
    atk_pos(&mut d, 0, 0, SILVER_FANG);
    atk_pos(&mut d, 0, 1, SILVER_FANG);
    assert!(options_at(&d, hand0()).is_empty());
    assert!(!can_summon(&d, 0), "no Tribute Summon or Set either");
    atk_pos(&mut d, 0, 2, LEVIA_DRAGON_DAEDALUS);
    assert!(!can_summon(&d, 0));
    play(&mut d, hand0(), any);
    assert!(in_grave(&d, 0, LEVIA_DRAGON_DAEDALUS));
    assert_eq!(monsters(&d, 0), vec![SILVER_FANG, SILVER_FANG, NEO_DAEDALUS]);
}

#[test]
fn neo_daedalus_may_tribute_a_face_down_levia_dragon_daedalus() {
    let mut d = duel(&[NEO_DAEDALUS]);
    place(&mut d, 0, 0, LEVIA_DRAGON_DAEDALUS, Position::FaceDownDefense);
    assert!(!options_at(&d, hand0()).is_empty());
    play(&mut d, hand0(), any);
    assert_eq!(monsters(&d, 0), vec![NEO_DAEDALUS]);
}

#[test]
fn neo_daedalus_is_not_special_summoned_by_other_ways() {
    let mut d = duel(&[MONSTER_REBORN]);
    d.players[0].graveyard = vec![NEO_DAEDALUS].into();
    d.players[0].grave_proper.push(NEO_DAEDALUS);
    assert!(options_at(&d, hand0()).is_empty());
}

#[test]
fn neo_daedalus_sends_everything_in_both_hands_and_on_the_field_to_the_graveyard() {
    let mut d = duel(&[SILVER_FANG, TRAP_HOLE]);
    d.players[1].hand = vec![SILVER_FANG, SKULL_SERVANT].into();
    atk_pos(&mut d, 0, 0, NEO_DAEDALUS);
    atk_pos(&mut d, 0, 1, SILVER_FANG);
    set_trap(&mut d, 0, 0, TRAP_HOLE);
    atk_pos(&mut d, 1, 0, SILVER_FANG);
    place(&mut d, 1, 1, SKULL_SERVANT, Position::FaceDownDefense);
    set_trap(&mut d, 1, 0, TRAP_HOLE);
    field_spell(&mut d, 1, UMI_LATE);
    field_spell(&mut d, 0, UMI_LATE);
    play(&mut d, m(0, 0), any);
    assert_eq!(monsters(&d, 0), vec![NEO_DAEDALUS]);
    assert!(monsters(&d, 1).is_empty());
    assert!(d.players[0].hand.is_empty() && d.players[1].hand.is_empty());
    assert!(d.players[0].spell_traps.iter().flatten().next().is_none());
    assert!(d.players[1].spell_traps.iter().flatten().next().is_none());
    assert!(d.players[0].field_zone.is_none() && d.players[1].field_zone.is_none());
    assert_eq!(d.players[0].graveyard.len(), 2 + 1 + 1 + 1, "Umi (cost), hand 2, monster 1, Trap 1");
    assert_eq!(d.players[1].graveyard.len(), 2 + 2 + 1 + 1, "hand 2, monsters 2, Trap, Umi");
}

#[test]
fn neo_daedalus_needs_your_umi_and_something_more_to_send() {
    let mut d = duel(&[SILVER_FANG]);
    atk_pos(&mut d, 0, 0, NEO_DAEDALUS);
    assert!(options_at(&d, m(0, 0)).is_empty(), "no Umi");
    field_spell(&mut d, 1, UMI_LATE);
    assert!(options_at(&d, m(0, 0)).is_empty(), "the opponent's Umi is no cost for you");
    field_spell(&mut d, 0, UMI_LATE);
    assert!(!options_at(&d, m(0, 0)).is_empty());
    d.players[0].hand.clear();
    // Only this card and the Umi that is the cost, and the opponent's.
    d.players[1].field_zone = None;
    assert!(options_at(&d, m(0, 0)).is_empty(), "nothing else to send");
}

#[test]
fn neo_daedalus_takes_a_legendary_ocean_as_its_umi() {
    let mut d = duel(&[SILVER_FANG]);
    atk_pos(&mut d, 0, 0, NEO_DAEDALUS);
    field_spell(&mut d, 0, 295517); // A Legendary Ocean
    play(&mut d, m(0, 0), any);
    assert!(d.players[0].field_zone.is_none());
    assert!(d.players[0].hand.is_empty());
    assert_eq!(monsters(&d, 0), vec![NEO_DAEDALUS]);
}
