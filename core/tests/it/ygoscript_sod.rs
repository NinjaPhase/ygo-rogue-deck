//! Soul of the Duelist (SOD) and Card of Sanctity (EP104). New here:
//! `sent_by_continuous_spell`, `chain_attackable`, `free_summonable`,
//! `listed_by`, `declare_second`, `any_attribute`/`any_race`,
//! `ignore_conditions`, `set_only`, `opponent_cannot_target`,
//! `no_battle_damage_while`, `counts_effect_draws`, `opponent_hand_limit`,
//! `attacks_face_up_defense`, `becomes_face_up`, `lock_zones(..., up_to)`,
//! Taunt, Absolute End, Gorgon's Eye, Hallowed Life Barrier, Greed, Muko.
#![allow(dead_code)]
use super::ygoscript_the_new_ruler::*;
use duel_core::action::AttackTarget;
use duel_core::engine::PromptKind;
use duel_core::state::FieldCard;
use duel_core::*;

pub const ULTIMATE_INSECT_LV1: CardId = 49441499;
pub const ULTIMATE_INSECT_LV3: CardId = 34088136;
pub const HORUS_LV4: CardId = 75830094;
pub const HORUS_LV6: CardId = 11224103;
pub const HORUS_LV8: CardId = 48229808;
pub const DARK_MIMIC_LV1: CardId = 74713516;
pub const DARK_MIMIC_LV3: CardId = 1102515;
pub const MYSTIC_SWORDSMAN_LV2: CardId = 47507260;
pub const MYSTIC_SWORDSMAN_LV4: CardId = 74591968;
pub const ARMED_DRAGON_LV3: CardId = 980973;
pub const ARMED_DRAGON_LV5: CardId = 46384672;
pub const ARMED_DRAGON_LV7: CardId = 73879377;
pub const HORUS_SERVANT: CardId = 9264485;
pub const BLACK_DRAGONS_CHICK: CardId = 36262024;
pub const MALICE_DOLL_OF_DEMISE: CardId = 72657739;
pub const NINJA_GRANDMASTER_SASUKE: CardId = 4041838;
pub const RAFFLESIA_SEDUCTION: CardId = 31440542;
pub const ULTIMATE_BASEBALL_KID: CardId = 67934141;
pub const MOBIUS_THE_FROST_MONARCH: CardId = 4929256;
pub const ELEMENT_DRAGON: CardId = 30314994;
pub const ELEMENT_SOLDIER: CardId = 66712593;
pub const HOWLING_INSECT: CardId = 93107608;
pub const MASKED_DRAGON: CardId = 39191307;
pub const MIND_ON_AIR: CardId = 66690411;
pub const UNSHAVEN_ANGLER: CardId = 92084010;
pub const THE_TROJAN_HORSE: CardId = 38479725;
pub const NOBLEMAN_EATER_BUG: CardId = 65878864;
pub const ENRAGED_MUKA_MUKA: CardId = 91862578;
pub const HADE_HANE: CardId = 28357177;
pub const PENUMBRAL_SOLDIER_LADY: CardId = 64751286;
pub const OJAMA_KING: CardId = 90140980;
pub const MASTER_OF_OZ: CardId = 27134689;
pub const SANWITCH: CardId = 53539634;
pub const DARK_FACTORY_OF_MASS_PRODUCTION: CardId = 90928333;
pub const HAMMER_SHOT: CardId = 26412047;
pub const MIND_WIPE: CardId = 52817046;
pub const ABYSSAL_DESIGNATOR: CardId = 89801755;
pub const LEVEL_UP: CardId = 25290459;
pub const INFERNO_FIRE_BLAST: CardId = 52684508;
pub const ECTOPLASMER: CardId = 97342942;
pub const THE_GRAVEYARD_IN_THE_FOURTH_DIMENSION: CardId = 88089103;
pub const TWO_MAN_CELL_BATTLE: CardId = 25578802;
pub const BIG_WAVE_SMALL_WAVE: CardId = 51562916;
pub const FUSION_WEAPON: CardId = 27967615;
pub const RITUAL_WEAPON: CardId = 54351224;
pub const TAUNT: CardId = 90740329;
pub const ABSOLUTE_END: CardId = 27744077;
pub const SPIRIT_BARRIER: CardId = 53239672;
pub const NINJITSU_ART_OF_DECOY: CardId = 89628781;
pub const ENERVATING_MIST: CardId = 26022485;
pub const HEAVY_SLUMP: CardId = 52417194;
pub const GREED: CardId = 89405199;
pub const MIND_CRUSH: CardId = 15800838;
pub const MUKO: CardId = 80863132;
pub const GORGONS_EYE: CardId = 52648457;
pub const CEMETARY_BOMB: CardId = 51394546;
pub const HALLOWED_LIFE_BARRIER: CardId = 88789641;
pub const CARD_OF_SANCTITY: CardId = 42664989;

pub const OJAMA_GREEN: CardId = 12482652;
pub const OJAMA_YELLOW: CardId = 42941100;
pub const OJAMA_BLACK: CardId = 79335209;
pub const RED_EYES_BLACK_DRAGON: CardId = 74677422; // dragon dark L7 2400/2000
pub const BOOK_OF_MOON: CardId = 14087893;
pub const CHANGE_OF_HEART: CardId = 4031928;
pub const MYSTICAL_ELF: CardId = 15025844; // spellcaster light L4 800/2000
pub const SANGAN: CardId = 26202165; // fiend dark L3
pub const BIG_KOALA: CardId = 42129512; // beast earth L7 2700/2000
pub const BASIC_INSECT: CardId = 89091579; // insect earth L2 500/700
pub const PETIT_DRAGON: CardId = 75356564; // dragon wind L2 600/700
pub const GEMINI_ELF: CardId = 69140098; // spellcaster earth L4 1900/900
pub const INFINITE_CARDS: CardId = 94163677;
pub const CONTINUOUS_DESTRUCTION_PUNCH: CardId = 68057622;
pub const HINOTAMA: CardId = 46130346;
pub const MYSTICAL_SPACE_TYPHOON_CARD: CardId = 5318639;
pub const RAIGEKI: CardId = 12580477;
pub const HEART_OF_CLEAR_WATER: CardId = 64801562;
pub const GOGIGA_GAGAGIGO: CardId = 39674352; // reptile water L8 normal

fn set_monster(d: &mut Duel, p: PlayerId, zone: usize, id: CardId) {
    place(d, p, zone, id, Position::FaceDownDefense);
}

fn def_pos(d: &mut Duel, p: PlayerId, zone: usize, id: CardId) {
    place(d, p, zone, id, Position::FaceUpDefense);
}

fn up_st(d: &mut Duel, p: PlayerId, zone: usize, id: CardId) {
    d.players[p].spell_traps[zone] = Some(FieldCard::new(id, Position::FaceUpAttack, 0));
}

fn hand0() -> CardRef {
    CardRef::hand(0, 0)
}

fn st_on_field(d: &Duel, p: PlayerId, id: CardId) -> bool {
    d.players[p].spell_traps.iter().flatten().any(|f| f.card == id)
}

fn deck(d: &mut Duel, p: PlayerId, ids: &[CardId]) {
    d.players[p].deck = ids.to_vec().into();
}

/// Pass windows until player `p`'s Set card in zone `z` can be activated,
/// and activate it with its first targets.
fn spring(d: &mut Duel, p: PlayerId, z: usize) {
    assert!(respond(d, st(p, z), any), "it can be activated: {:?}", d.prompt());
}

#[test]
fn every_card_has_its_effects() {
    let db = db();
    for id in [
        ULTIMATE_INSECT_LV1, HORUS_LV4, HORUS_LV6, HORUS_LV8, DARK_MIMIC_LV1, DARK_MIMIC_LV3, MYSTIC_SWORDSMAN_LV2, MYSTIC_SWORDSMAN_LV4,
        ARMED_DRAGON_LV3, ARMED_DRAGON_LV5, ARMED_DRAGON_LV7, HORUS_SERVANT, BLACK_DRAGONS_CHICK, MALICE_DOLL_OF_DEMISE, NINJA_GRANDMASTER_SASUKE,
        RAFFLESIA_SEDUCTION, ULTIMATE_BASEBALL_KID, MOBIUS_THE_FROST_MONARCH, ELEMENT_DRAGON, ELEMENT_SOLDIER, HOWLING_INSECT, MASKED_DRAGON,
        MIND_ON_AIR, UNSHAVEN_ANGLER, THE_TROJAN_HORSE, NOBLEMAN_EATER_BUG, ENRAGED_MUKA_MUKA, HADE_HANE, PENUMBRAL_SOLDIER_LADY, OJAMA_KING,
        DARK_FACTORY_OF_MASS_PRODUCTION, HAMMER_SHOT, MIND_WIPE, ABYSSAL_DESIGNATOR, LEVEL_UP, INFERNO_FIRE_BLAST, ECTOPLASMER,
        THE_GRAVEYARD_IN_THE_FOURTH_DIMENSION, TWO_MAN_CELL_BATTLE, BIG_WAVE_SMALL_WAVE, FUSION_WEAPON, RITUAL_WEAPON, TAUNT, ABSOLUTE_END,
        SPIRIT_BARRIER, NINJITSU_ART_OF_DECOY, ENERVATING_MIST, HEAVY_SLUMP, GREED, MIND_CRUSH, MUKO, GORGONS_EYE, CEMETARY_BOMB,
        HALLOWED_LIFE_BARRIER, CARD_OF_SANCTITY,
    ] {
        assert!(!db.get(id).unwrap().effects.is_empty(), "{id}");
    }
    for id in [OJAMA_KING, MASTER_OF_OZ, SANWITCH] {
        assert!(db.script(id).is_some(), "{id}");
    }
}

// Monsters.

#[test]
fn ultimate_insect_lv1_levels_up_in_the_standby_phase_and_ignores_spells() {
    let mut d = duel(&[ULTIMATE_INSECT_LV3, DARK_HOLE]);
    atk_pos(&mut d, 0, 0, ULTIMATE_INSECT_LV1);
    atk_pos(&mut d, 1, 0, SILVER_FANG);
    play(&mut d, CardRef::hand(0, 1), any);
    assert_eq!(monster(&d, 0, 0), Some(ULTIMATE_INSECT_LV1), "unaffected by Dark Hole");
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main1);
    assert_eq!(monsters(&d, 0), vec![ULTIMATE_INSECT_LV3]);
    assert!(in_grave(&d, 0, ULTIMATE_INSECT_LV1));
}

#[test]
fn ultimate_insect_lv1_does_not_level_up_the_turn_it_is_summoned() {
    // Special Summoned during the Standby Phase it can't send itself then.
    let mut d = duel(&[]);
    atk_pos(&mut d, 0, 0, ULTIMATE_INSECT_LV1);
    let f = d.players[0].monsters[0].as_mut().unwrap();
    f.special = true;
    f.summoned_turn = Some(3);
    d.players[0].hand = vec![ULTIMATE_INSECT_LV3].into();
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main1);
    assert_eq!(d.turn, 3);
    assert_eq!(monsters(&d, 0), vec![ULTIMATE_INSECT_LV1]);
}

#[test]
fn horus_lv4_levels_up_after_destroying_a_monster_and_cannot_change_control() {
    let mut d = third(&[HORUS_LV6]);
    atk_pos(&mut d, 0, 0, HORUS_LV4);
    atk_pos(&mut d, 1, 0, SILVER_FANG);
    fight(&mut d, 0, 0);
    assert!(in_grave(&d, 1, SILVER_FANG));
    to_phase(&mut d, Phase::End);
    assert_eq!(monsters(&d, 0), vec![HORUS_LV6]);
    assert!(in_grave(&d, 0, HORUS_LV4));
    // Change of Heart can't take it.
    let mut d = theirs(&[], &[CHANGE_OF_HEART]);
    atk_pos(&mut d, 0, 0, HORUS_LV4);
    assert!(options_at(&d, CardRef::hand(1, 0)).is_empty());
}

#[test]
fn horus_lv6_ignores_spells_and_lv8_negates_them() {
    let mut d = duel(&[DARK_HOLE]);
    atk_pos(&mut d, 0, 0, HORUS_LV6);
    atk_pos(&mut d, 1, 0, SILVER_FANG);
    play(&mut d, hand0(), any);
    assert_eq!(monster(&d, 0, 0), Some(HORUS_LV6));
    assert!(monster(&d, 1, 0).is_none());

    let mut d = duel(&[POT_OF_GREED]);
    atk_pos(&mut d, 1, 0, HORUS_LV8);
    start(&mut d, hand0(), any);
    assert!(respond(&mut d, m(1, 0), any));
    run(&mut d);
    assert!(in_grave(&d, 0, POT_OF_GREED));
    assert!(d.players[0].hand.is_empty(), "no draw");
    // Only Horus LV6 can Special Summon it.
    let mut d = duel(&[MONSTER_REBORN]);
    d.players[0].graveyard = vec![HORUS_LV8].into();
    assert!(options_at(&d, hand0()).is_empty());
}

#[test]
fn dark_mimic_lv3_draws_two_when_dark_mimic_lv1_summoned_it() {
    let mut d = duel(&[]);
    atk_pos(&mut d, 0, 0, DARK_MIMIC_LV1);
    next_turn(&mut d, Phase::Main1);
    deck(&mut d, 0, &[SILVER_FANG, SILVER_FANG, SILVER_FANG, DARK_MIMIC_LV3, SILVER_FANG, SILVER_FANG]);
    next_turn(&mut d, Phase::Main1);
    assert!(in_grave(&d, 0, DARK_MIMIC_LV1));
    let z = zone_of(&d, 0, DARK_MIMIC_LV3);
    next_turn(&mut d, Phase::Main1);
    atk_pos(&mut d, 1, 0, BLUE_EYES_WHITE_DRAGON);
    let hand = d.players[0].hand.len();
    fight(&mut d, 0, z);
    assert!(in_grave(&d, 0, DARK_MIMIC_LV3));
    assert_eq!(d.players[0].hand.len(), hand + 2);

    // Summoned another way: 1.
    let mut d = theirs(&[], &[]);
    atk_pos(&mut d, 0, 0, DARK_MIMIC_LV3);
    atk_pos(&mut d, 1, 0, BLUE_EYES_WHITE_DRAGON);
    fight(&mut d, 0, 0);
    assert_eq!(d.players[0].hand.len(), 1);
}

#[test]
fn mystic_swordsman_lv4_can_only_be_set() {
    let d = duel(&[MYSTIC_SWORDSMAN_LV4]);
    let acts = d.legal_actions();
    assert!(acts.iter().any(|a| matches!(a, Action::SetMonster { hand_idx: 0, .. })));
    assert!(!acts.iter().any(|a| matches!(a, Action::NormalSummon { hand_idx: 0, .. })));
}

#[test]
fn mystic_swordsman_lv2_levels_up_into_lv4() {
    let mut d = third(&[MYSTIC_SWORDSMAN_LV4]);
    atk_pos(&mut d, 0, 0, MYSTIC_SWORDSMAN_LV2);
    atk_pos(&mut d, 1, 0, BASIC_INSECT);
    fight(&mut d, 0, 0);
    assert!(in_grave(&d, 1, BASIC_INSECT));
    to_phase(&mut d, Phase::End);
    assert_eq!(monsters(&d, 0), vec![MYSTIC_SWORDSMAN_LV4]);
    // Destroyed by its effect, not by battle: no level-up.
    let mut d = third(&[MYSTIC_SWORDSMAN_LV4]);
    atk_pos(&mut d, 0, 0, MYSTIC_SWORDSMAN_LV2);
    set_monster(&mut d, 1, 0, SILVER_FANG);
    fight(&mut d, 0, 0);
    assert!(in_grave(&d, 1, SILVER_FANG));
    to_phase(&mut d, Phase::End);
    assert_eq!(monsters(&d, 0), vec![MYSTIC_SWORDSMAN_LV2]);
}

#[test]
fn armed_dragon_lv3_levels_up_in_the_standby_phase() {
    let mut d = duel(&[]);
    atk_pos(&mut d, 0, 0, ARMED_DRAGON_LV3);
    next_turn(&mut d, Phase::Main1);
    d.players[0].hand = vec![ARMED_DRAGON_LV5].into();
    next_turn(&mut d, Phase::Main1);
    assert_eq!(monsters(&d, 0), vec![ARMED_DRAGON_LV5]);
}

#[test]
fn armed_dragon_lv5_sends_a_monster_to_destroy_one_with_no_more_atk() {
    let mut d = duel(&[CELTIC_GUARDIAN]);
    atk_pos(&mut d, 0, 0, ARMED_DRAGON_LV5);
    atk_pos(&mut d, 1, 0, BLUE_EYES_WHITE_DRAGON);
    atk_pos(&mut d, 1, 1, SILVER_FANG);
    play(&mut d, m(0, 0), any);
    assert!(in_grave(&d, 0, CELTIC_GUARDIAN));
    assert_eq!(monsters(&d, 1), vec![BLUE_EYES_WHITE_DRAGON]);
    // Nothing in hand strong enough: not offered.
    let mut d = duel(&[BASIC_INSECT]);
    atk_pos(&mut d, 0, 0, ARMED_DRAGON_LV5);
    atk_pos(&mut d, 1, 0, SILVER_FANG);
    assert!(options_at(&d, m(0, 0)).is_empty());
}

#[test]
fn armed_dragon_lv7_destroys_every_monster_with_no_more_atk() {
    let mut d = duel(&[GEMINI_ELF]);
    atk_pos(&mut d, 0, 0, ARMED_DRAGON_LV7);
    atk_pos(&mut d, 1, 0, BLUE_EYES_WHITE_DRAGON);
    atk_pos(&mut d, 1, 1, SILVER_FANG);
    atk_pos(&mut d, 1, 2, CELTIC_GUARDIAN);
    play(&mut d, m(0, 0), any);
    assert_eq!(monsters(&d, 1), vec![BLUE_EYES_WHITE_DRAGON]);
}

#[test]
fn horus_servant_keeps_horus_from_the_opponents_targets() {
    let mut d = duel(&[BOOK_OF_MOON]);
    atk_pos(&mut d, 1, 0, HORUS_LV4);
    atk_pos(&mut d, 1, 1, HORUS_SERVANT);
    atk_pos(&mut d, 0, 0, HORUS_LV4);
    let targets: Vec<CardRef> = options_at(&d, hand0()).into_iter().flatten().collect();
    assert!(!targets.contains(&m(1, 0)));
    assert!(targets.contains(&m(1, 1)));
    assert!(targets.contains(&m(0, 0)), "its controller's own Horus is still a target for the other player");
}

#[test]
fn black_dragons_chick_summons_red_eyes_from_the_hand() {
    let mut d = duel(&[RED_EYES_BLACK_DRAGON]);
    atk_pos(&mut d, 0, 0, BLACK_DRAGONS_CHICK);
    play(&mut d, m(0, 0), any);
    assert_eq!(monsters(&d, 0), vec![RED_EYES_BLACK_DRAGON]);
    assert!(in_grave(&d, 0, BLACK_DRAGONS_CHICK));
}

#[test]
fn malice_doll_returns_after_a_continuous_spell_sends_it() {
    // Continuous Destruction Punch destroys it as it attacks.
    let mut d = third(&[]);
    atk_pos(&mut d, 0, 0, MALICE_DOLL_OF_DEMISE);
    def_pos(&mut d, 1, 0, GIANT_SOLDIER_OF_STONE);
    up_st(&mut d, 1, 0, CONTINUOUS_DESTRUCTION_PUNCH);
    fight(&mut d, 0, 0);
    assert!(in_grave(&d, 0, MALICE_DOLL_OF_DEMISE));
    next_turn(&mut d, Phase::Main1);
    assert!(in_grave(&d, 0, MALICE_DOLL_OF_DEMISE), "its owner's Standby Phase only");
    next_turn(&mut d, Phase::Main1);
    assert_eq!(monsters(&d, 0), vec![MALICE_DOLL_OF_DEMISE]);
    // Destroyed by battle: it stays.
    let mut d = third(&[]);
    atk_pos(&mut d, 0, 0, MALICE_DOLL_OF_DEMISE);
    atk_pos(&mut d, 1, 0, BLUE_EYES_WHITE_DRAGON);
    fight(&mut d, 0, 0);
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main1);
    assert!(in_grave(&d, 0, MALICE_DOLL_OF_DEMISE));
}

#[test]
fn ninja_grandmaster_sasuke_destroys_a_face_up_defense_monster_it_attacks() {
    let mut d = third(&[]);
    atk_pos(&mut d, 0, 0, NINJA_GRANDMASTER_SASUKE);
    def_pos(&mut d, 1, 0, GIANT_SOLDIER_OF_STONE);
    fight(&mut d, 0, 0);
    assert!(in_grave(&d, 1, GIANT_SOLDIER_OF_STONE));
    assert_eq!(lp(&d), [8000, 8000], "no damage calculation");
    // Face-down: not.
    let mut d = third(&[]);
    atk_pos(&mut d, 0, 0, NINJA_GRANDMASTER_SASUKE);
    set_monster(&mut d, 1, 0, GIANT_SOLDIER_OF_STONE);
    fight(&mut d, 0, 0);
    assert_eq!(monster(&d, 1, 0), Some(GIANT_SOLDIER_OF_STONE));
    assert_eq!(lp(&d), [7800, 8000]);
}

#[test]
fn ninjitsu_art_of_decoy_keeps_a_ninja_from_battle_destruction() {
    let mut d = theirs(&[], &[]);
    atk_pos(&mut d, 0, 0, NINJA_GRANDMASTER_SASUKE);
    set_trap(&mut d, 0, 0, NINJITSU_ART_OF_DECOY);
    atk_pos(&mut d, 1, 0, BLUE_EYES_WHITE_DRAGON);
    attack(&mut d, 0, AttackTarget::Monster(0));
    spring(&mut d, 0, 0);
    run(&mut d);
    assert_eq!(monster(&d, 0, 0), Some(NINJA_GRANDMASTER_SASUKE));
    assert_eq!(lp(&d)[0], 8000 - 1200);
}

#[test]
fn an_equip_cards_battle_protection_covers_its_monster() {
    // Heart of Clear Water: the same rule as Ninjitsu Art of Decoy's.
    let mut d = duel(&[HEART_OF_CLEAR_WATER]);
    atk_pos(&mut d, 0, 0, SILVER_FANG);
    play(&mut d, hand0(), any);
    next_turn(&mut d, Phase::Main1);
    atk_pos(&mut d, 1, 0, BLUE_EYES_WHITE_DRAGON);
    fight(&mut d, 0, 0);
    assert_eq!(monster(&d, 0, 0), Some(SILVER_FANG));
    assert_eq!(lp(&d)[0], 8000 - 1800);
}

#[test]
fn rafflesia_seduction_takes_a_face_up_monster_until_the_end_phase() {
    let mut d = duel(&[]);
    set_monster(&mut d, 0, 0, RAFFLESIA_SEDUCTION);
    atk_pos(&mut d, 1, 0, BLUE_EYES_WHITE_DRAGON);
    flip(&mut d, 0);
    assert!(monsters(&d, 0).contains(&BLUE_EYES_WHITE_DRAGON));
    next_turn(&mut d, Phase::Main1);
    assert_eq!(monsters(&d, 1), vec![BLUE_EYES_WHITE_DRAGON]);
}

#[test]
fn ultimate_baseball_kid_counts_fire_monsters_and_sends_one_for_damage() {
    let mut d = duel(&[]);
    atk_pos(&mut d, 0, 0, ULTIMATE_BASEBALL_KID);
    atk_pos(&mut d, 0, 1, HORUS_LV4);
    atk_pos(&mut d, 1, 0, FLAME_SWORDSMAN);
    assert_eq!(atk(&d, 0, 0), 2500);
    play(&mut d, m(0, 0), any);
    assert!(in_grave(&d, 0, HORUS_LV4));
    assert_eq!(lp(&d), [8000, 7500]);
    assert_eq!(atk(&d, 0, 0), 1500);
}

#[test]
fn mobius_destroys_up_to_two_spells_and_traps_when_tribute_summoned() {
    let mut d = duel(&[MOBIUS_THE_FROST_MONARCH]);
    atk_pos(&mut d, 0, 0, SILVER_FANG);
    set_trap(&mut d, 1, 0, TRAP_HOLE);
    set_trap(&mut d, 1, 1, TRAP_HOLE);
    set_trap(&mut d, 1, 2, TRAP_HOLE);
    summon(&mut d, vec![0]);
    pass_windows(&mut d);
    let PromptKind::ChooseTargets { source } = d.prompt().kind else { panic!("{:?}", d.prompt()) };
    play(&mut d, source, |t| t == [st(1, 0), st(1, 2)]);
    assert_eq!(d.players[1].spell_traps.iter().flatten().count(), 1);
    assert!(d.players[1].spell_traps[1].is_some());
}

#[test]
fn element_dragon_gains_atk_with_fire_and_attacks_again_with_wind() {
    let mut d = third(&[]);
    atk_pos(&mut d, 0, 0, ELEMENT_DRAGON);
    atk_pos(&mut d, 1, 0, SILVER_FANG);
    atk_pos(&mut d, 1, 1, SILVER_FANG);
    assert_eq!(atk(&d, 0, 0), 1500);
    atk_pos(&mut d, 0, 1, HORUS_LV4);
    assert_eq!(atk(&d, 0, 0), 2000);
    d.players[0].monsters[1] = None;
    atk_pos(&mut d, 0, 1, PETIT_DRAGON);
    fight(&mut d, 0, 0);
    assert!(!attack_options(&d, 0).is_empty(), "a second attack");
    fight(&mut d, 0, 1);
    assert!(monsters(&d, 1).is_empty());
    assert!(attack_options(&d, 0).is_empty(), "not a third");
}

#[test]
fn howling_insect_and_masked_dragon_summon_from_the_deck() {
    for (card, from_deck) in [(HOWLING_INSECT, BASIC_INSECT), (MASKED_DRAGON, PETIT_DRAGON)] {
        let mut d = theirs(&[], &[]);
        deck(&mut d, 0, &[SILVER_FANG, from_deck, SILVER_FANG]);
        atk_pos(&mut d, 0, 0, card);
        atk_pos(&mut d, 1, 0, BLUE_EYES_WHITE_DRAGON);
        fight(&mut d, 0, 0);
        assert!(in_grave(&d, 0, card));
        assert_eq!(monsters(&d, 0), vec![from_deck], "{card}");
    }
}

#[test]
fn mind_on_air_reveals_the_opponents_hand() {
    let mut d = duel(&[]);
    assert!(!d.hand_revealed(1));
    atk_pos(&mut d, 0, 0, MIND_ON_AIR);
    assert!(d.hand_revealed(1));
    assert!(!d.hand_revealed(0));
}

#[test]
fn unshaven_angler_and_the_trojan_horse_are_two_tributes_for_their_attribute() {
    let tribute1 = |d: &Duel| d.legal_actions().iter().any(|a| matches!(a, Action::NormalSummon { hand_idx: 0, tributes } if tributes == &vec![0]));
    let mut d = duel(&[BIG_KOALA]);
    atk_pos(&mut d, 0, 0, THE_TROJAN_HORSE);
    assert!(tribute1(&d), "EARTH");
    let mut d = duel(&[BLUE_EYES_WHITE_DRAGON]);
    atk_pos(&mut d, 0, 0, THE_TROJAN_HORSE);
    assert!(!tribute1(&d), "LIGHT");
    let mut d = duel(&[GOGIGA_GAGAGIGO]);
    atk_pos(&mut d, 0, 0, UNSHAVEN_ANGLER);
    assert!(tribute1(&d), "WATER");
}

#[test]
fn nobleman_eater_bug_destroys_two_monsters() {
    let mut d = duel(&[]);
    set_monster(&mut d, 0, 0, NOBLEMAN_EATER_BUG);
    atk_pos(&mut d, 1, 0, BLUE_EYES_WHITE_DRAGON);
    atk_pos(&mut d, 1, 1, SILVER_FANG);
    atk_pos(&mut d, 1, 2, CELTIC_GUARDIAN);
    d.apply(Action::FlipSummon { zone: 0 }).unwrap();
    pass_windows(&mut d);
    let PromptKind::ChooseTargets { source } = d.prompt().kind else { panic!("{:?}", d.prompt()) };
    assert!(options_at(&d, source).iter().all(|t| t.len() == 2), "exactly 2");
    play(&mut d, source, |t| t == [m(1, 0), m(1, 1)]);
    assert_eq!(monsters(&d, 1), vec![CELTIC_GUARDIAN]);
    assert_eq!(monster(&d, 0, 0), Some(NOBLEMAN_EATER_BUG));
}

#[test]
fn enraged_muka_muka_gains_for_each_card_in_hand() {
    let mut d = duel(&[SILVER_FANG, SILVER_FANG, SILVER_FANG]);
    atk_pos(&mut d, 0, 0, ENRAGED_MUKA_MUKA);
    assert_eq!(atk(&d, 0, 0), 1200 + 1200);
    assert_eq!(d.def(m(0, 0)), 600 + 1200);
}

#[test]
fn hade_hane_returns_up_to_three_monsters() {
    let mut d = duel(&[]);
    set_monster(&mut d, 0, 0, HADE_HANE);
    atk_pos(&mut d, 1, 0, BLUE_EYES_WHITE_DRAGON);
    atk_pos(&mut d, 1, 1, SILVER_FANG);
    atk_pos(&mut d, 1, 2, CELTIC_GUARDIAN);
    atk_pos(&mut d, 1, 3, GEMINI_ELF);
    d.apply(Action::FlipSummon { zone: 0 }).unwrap();
    pass_windows(&mut d);
    let PromptKind::ChooseTargets { source } = d.prompt().kind else { panic!("{:?}", d.prompt()) };
    play(&mut d, source, |t| t == [m(1, 0), m(1, 1)]);
    assert_eq!(monsters(&d, 1), vec![CELTIC_GUARDIAN, GEMINI_ELF]);
    assert_eq!(d.players[1].hand.len(), 2);
}

#[test]
fn penumbral_soldier_lady_gains_1000_atk_against_light_in_the_damage_step() {
    let mut d = third(&[]);
    atk_pos(&mut d, 0, 0, PENUMBRAL_SOLDIER_LADY);
    atk_pos(&mut d, 1, 0, MYSTICAL_ELF);
    assert_eq!(atk(&d, 0, 0), 2100);
    fight(&mut d, 0, 0);
    assert_eq!(lp(&d)[1], 8000 - (3100 - 800));
    assert_eq!(atk(&d, 0, 0), 2100);
}

#[test]
fn ojama_king_locks_up_to_three_of_the_opponents_unused_zones() {
    let mut d = duel(&[POLYMERIZATION, OJAMA_GREEN, OJAMA_YELLOW, OJAMA_BLACK]);
    d.players[0].extra = vec![OJAMA_KING].into();
    atk_pos(&mut d, 1, 2, SILVER_FANG);
    start(&mut d, hand0(), any);
    let mut declared = 0;
    loop {
        match d.prompt().kind {
            PromptKind::Declare { .. } => {
                let (_, opts) = d.declare_options().unwrap();
                assert!(opts.iter().all(|o| o.starts_with("Opponent's") || o == "Done"), "{opts:?}");
                assert!(!opts.iter().any(|o| o == "Opponent's Monster Zone 3"), "used");
                let i = if declared == 2 { opts.iter().position(|o| o == "Done").unwrap() } else { 0 };
                d.apply(Action::Declare { index: i as u8 }).unwrap();
                declared += 1;
            }
            PromptKind::Window { .. } => {
                d.apply(Action::Pass).unwrap();
            }
            PromptKind::Pick { .. } => {
                let pick = d.legal_actions().into_iter().find(|a| matches!(a, Action::Pick { .. })).unwrap();
                d.apply(pick).unwrap();
            }
            PromptKind::ChoosePosition { .. } => {
                d.apply(Action::ChoosePosition { defense: false }).unwrap();
            }
            _ => break,
        }
        if declared > 5 {
            break;
        }
    }
    assert_eq!(monsters(&d, 0), vec![OJAMA_KING]);
    assert_eq!(declared, 3, "two zones, then Done");
    assert_eq!(d.players[1].locked.count_ones(), 2);
    // Gone from the field, the zones are free.
    d.players[1].hand = vec![RAIGEKI].into();
    next_turn(&mut d, Phase::Main1);
    let raigeki = hand_ref(&d, 1, RAIGEKI);
    play(&mut d, raigeki, any);
    assert_eq!(d.players[1].locked, 0);
}

// Spells.

#[test]
fn dark_factory_adds_two_normal_monsters_from_the_graveyard() {
    let mut d = duel(&[DARK_FACTORY_OF_MASS_PRODUCTION]);
    d.players[0].graveyard = vec![SILVER_FANG, SANGAN, CELTIC_GUARDIAN].into();
    play(&mut d, hand0(), any);
    assert_eq!(d.players[0].hand.len(), 2);
    assert!(in_grave(&d, 0, SANGAN));
    let mut d = duel(&[DARK_FACTORY_OF_MASS_PRODUCTION]);
    d.players[0].graveyard = vec![SILVER_FANG, SANGAN].into();
    assert!(options_at(&d, hand0()).is_empty());
}

#[test]
fn hammer_shot_destroys_the_strongest_attack_position_monster() {
    let mut d = duel(&[HAMMER_SHOT]);
    atk_pos(&mut d, 0, 0, CELTIC_GUARDIAN);
    def_pos(&mut d, 1, 0, BLUE_EYES_WHITE_DRAGON);
    atk_pos(&mut d, 1, 1, SILVER_FANG);
    play(&mut d, hand0(), any);
    assert!(monster(&d, 0, 0).is_none());
    assert_eq!(monsters(&d, 1).len(), 2);
}

#[test]
fn mind_wipe_shuffles_the_opponents_hand_and_they_draw_as_many() {
    let mut d = duel(&[MIND_WIPE]);
    d.players[1].hand = vec![POT_OF_GREED, POT_OF_GREED, POT_OF_GREED].into();
    let decks = d.players[1].deck.len();
    play(&mut d, hand0(), any);
    assert_eq!(d.players[1].hand.len(), 3);
    assert_eq!(d.players[1].deck.len(), decks);
    let mut d = duel(&[MIND_WIPE]);
    d.players[1].hand = vec![POT_OF_GREED; 4].into();
    assert!(options_at(&d, hand0()).is_empty());
}

#[test]
fn abyssal_designator_declares_an_attribute_and_a_type() {
    let mut d = duel(&[ABYSSAL_DESIGNATOR]);
    d.players[1].hand = vec![SANGAN, SILVER_FANG].into();
    start(&mut d, hand0(), any);
    let (_, attrs) = d.declare_options().unwrap();
    assert!(attrs.iter().any(|a| a.eq_ignore_ascii_case("divine")));
    let dark = attrs.iter().position(|a| a.eq_ignore_ascii_case("dark")).unwrap();
    d.apply(Action::Declare { index: dark as u8 }).unwrap();
    let (_, races) = d.declare_options().unwrap();
    assert!(races.iter().any(|a| a.eq_ignore_ascii_case("divine-beast")));
    let fiend = races.iter().position(|a| a.eq_ignore_ascii_case("fiend")).unwrap();
    d.apply(Action::Declare { index: fiend as u8 }).unwrap();
    run(&mut d);
    assert!(in_grave(&d, 1, SANGAN));
    assert_eq!(d.players[1].hand.len(), 1);
    assert_eq!(lp(&d)[0], 7000);
}

#[test]
fn level_up_summons_the_listed_monster_ignoring_its_conditions() {
    let mut d = duel(&[LEVEL_UP]);
    atk_pos(&mut d, 0, 0, ARMED_DRAGON_LV5);
    deck(&mut d, 0, &[SILVER_FANG, ARMED_DRAGON_LV7, SILVER_FANG]);
    play(&mut d, hand0(), any);
    assert_eq!(monsters(&d, 0), vec![ARMED_DRAGON_LV7]);
    assert!(in_grave(&d, 0, ARMED_DRAGON_LV5));
    // Horus LV8 is then properly summoned: Monster Reborn can bring it back.
    let mut d = duel(&[LEVEL_UP]);
    atk_pos(&mut d, 0, 0, HORUS_LV6);
    deck(&mut d, 0, &[HORUS_LV8, SILVER_FANG]);
    play(&mut d, hand0(), any);
    assert_eq!(monsters(&d, 0), vec![HORUS_LV8]);
    // No listed monster to summon: not offered.
    let mut d = duel(&[LEVEL_UP]);
    atk_pos(&mut d, 0, 0, ARMED_DRAGON_LV5);
    assert!(options_at(&d, hand0()).is_empty());
}

#[test]
fn inferno_fire_blast_burns_for_red_eyes_and_it_cannot_attack() {
    let mut d = third(&[INFERNO_FIRE_BLAST]);
    atk_pos(&mut d, 0, 0, RED_EYES_BLACK_DRAGON);
    play(&mut d, hand0(), any);
    assert_eq!(lp(&d)[1], 8000 - 2400);
    to_phase(&mut d, Phase::Battle);
    assert!(attack_options(&d, 0).is_empty());
}

#[test]
fn ectoplasmer_makes_each_turn_player_tribute_a_monster() {
    let mut d = duel(&[]);
    up_st(&mut d, 0, 0, ECTOPLASMER);
    atk_pos(&mut d, 0, 0, SILVER_FANG);
    atk_pos(&mut d, 1, 0, BLUE_EYES_WHITE_DRAGON);
    next_turn(&mut d, Phase::Main1);
    assert!(in_grave(&d, 0, SILVER_FANG));
    assert_eq!(lp(&d)[1], 8000 - 600);
    next_turn(&mut d, Phase::Main1);
    assert!(in_grave(&d, 1, BLUE_EYES_WHITE_DRAGON), "the turn player's, on their turn");
    assert_eq!(lp(&d)[0], 8000 - 1500);
}

#[test]
fn the_graveyard_in_the_fourth_dimension_returns_two_lv_monsters() {
    let mut d = duel(&[THE_GRAVEYARD_IN_THE_FOURTH_DIMENSION]);
    d.players[0].graveyard = vec![HORUS_LV4, SILVER_FANG, ARMED_DRAGON_LV3].into();
    let decks = d.players[0].deck.len();
    play(&mut d, hand0(), any);
    assert_eq!(d.players[0].deck.len(), decks + 2);
    assert_eq!(d.players[0].graveyard.len(), 2, "it and Silver Fang");
}

#[test]
fn two_man_cell_battle_lets_each_turn_player_summon_a_level_4_normal_monster() {
    let mut d = duel(&[CELTIC_GUARDIAN]);
    up_st(&mut d, 0, 0, TWO_MAN_CELL_BATTLE);
    next_turn(&mut d, Phase::Main1);
    assert_eq!(monsters(&d, 0), vec![CELTIC_GUARDIAN]);
    d.players[1].hand = vec![GEMINI_ELF].into();
    next_turn(&mut d, Phase::Main1);
    assert_eq!(monsters(&d, 1), vec![GEMINI_ELF]);
}

#[test]
fn big_wave_small_wave_trades_water_monsters() {
    let mut d = duel(&[BIG_WAVE_SMALL_WAVE, UNSHAVEN_ANGLER, UNSHAVEN_ANGLER]);
    atk_pos(&mut d, 0, 0, SINISTER_SERPENT);
    atk_pos(&mut d, 0, 1, SILVER_FANG);
    play(&mut d, hand0(), any);
    assert!(in_grave(&d, 0, SINISTER_SERPENT));
    let mine = monsters(&d, 0);
    assert_eq!(mine.iter().filter(|&&c| c == UNSHAVEN_ANGLER).count(), 1, "one destroyed, one back: {mine:?}");
}

#[test]
fn fusion_weapon_equips_a_low_level_fusion_monster() {
    let mut d = duel(&[FUSION_WEAPON]);
    atk_pos(&mut d, 0, 0, FLAME_SWORDSMAN);
    atk_pos(&mut d, 0, 1, SILVER_FANG);
    assert_eq!(options_at(&d, hand0()), vec![vec![m(0, 0)]]);
    play(&mut d, hand0(), any);
    assert_eq!(atk(&d, 0, 0), 1800 + 1500);
    let d = duel(&[RITUAL_WEAPON]);
    assert!(options_at(&d, hand0()).is_empty());
}

// Traps.

#[test]
fn taunt_makes_the_opponent_attack_the_selected_monster() {
    let mut d = theirs(&[], &[]);
    atk_pos(&mut d, 0, 0, SILVER_FANG);
    atk_pos(&mut d, 0, 1, CELTIC_GUARDIAN);
    set_trap(&mut d, 0, 0, TAUNT);
    atk_pos(&mut d, 1, 0, BLUE_EYES_WHITE_DRAGON);
    d.players[1].hand = vec![GEMINI_ELF].into();
    // In their Main Phase 1, as they summon: Celtic Guardian.
    summon(&mut d, vec![]);
    assert!(respond(&mut d, st(0, 0), |t| t == [m(0, 1)]));
    run(&mut d);
    to_phase(&mut d, Phase::Battle);
    assert_eq!(attack_options(&d, 0), vec![AttackTarget::Monster(1)]);
}

#[test]
fn absolute_end_turns_attacks_into_direct_attacks() {
    let mut d = theirs(&[], &[]);
    atk_pos(&mut d, 0, 0, GIANT_SOLDIER_OF_STONE);
    set_trap(&mut d, 0, 0, ABSOLUTE_END);
    atk_pos(&mut d, 1, 0, BLUE_EYES_WHITE_DRAGON);
    atk_pos(&mut d, 1, 1, GEMINI_ELF);
    // As Blue-Eyes attacks: that attack becomes direct too.
    attack(&mut d, 0, AttackTarget::Monster(0));
    spring(&mut d, 0, 0);
    run(&mut d);
    assert_eq!(lp(&d)[0], 5000);
    assert_eq!(monster(&d, 0, 0), Some(GIANT_SOLDIER_OF_STONE));
    assert_eq!(attack_options(&d, 1), vec![AttackTarget::Direct]);
}

#[test]
fn spirit_barrier_spares_battle_damage_while_you_control_a_monster() {
    let mut d = theirs(&[], &[]);
    up_st(&mut d, 0, 0, SPIRIT_BARRIER);
    atk_pos(&mut d, 0, 0, SILVER_FANG);
    atk_pos(&mut d, 0, 1, CELTIC_GUARDIAN);
    atk_pos(&mut d, 1, 0, BLUE_EYES_WHITE_DRAGON);
    fight(&mut d, 0, 0);
    assert_eq!(lp(&d)[0], 8000);
    assert!(in_grave(&d, 0, SILVER_FANG));
    d.players[0].monsters[1] = None;
    // Gemini: no monster left, then.
    atk_pos(&mut d, 1, 1, GEMINI_ELF);
    direct(&mut d, 1);
    assert_eq!(lp(&d)[0], 8000 - 1900);
}

#[test]
fn enervating_mist_makes_the_opponents_hand_limit_five() {
    let mut d = duel(&[]);
    up_st(&mut d, 0, 0, ENERVATING_MIST);
    assert_eq!(d.hand_limit_of(1), Some(5));
    assert_eq!(d.hand_limit_of(0), Some(6));
    next_turn(&mut d, Phase::Main1);
    d.players[1].hand = vec![SILVER_FANG; 7].into();
    next_turn(&mut d, Phase::Main1);
    assert_eq!(d.players[1].hand.len(), 5);
}

#[test]
fn heavy_slump_shuffles_a_big_hand_back_and_they_draw_two() {
    let mut d = duel(&[]);
    set_trap(&mut d, 0, 0, HEAVY_SLUMP);
    d.players[1].hand = vec![SILVER_FANG; 7].into();
    assert!(options_at(&d, st(0, 0)).is_empty());
    d.players[1].hand = vec![SILVER_FANG; 8].into();
    activate_set_card(&mut d, st(0, 0));
    run(&mut d);
    assert_eq!(d.players[1].hand.len(), 2);
}

#[test]
fn greed_burns_for_cards_drawn_by_effects() {
    let mut d = duel(&[POT_OF_GREED]);
    up_st(&mut d, 0, 0, GREED);
    play(&mut d, hand0(), any);
    assert_eq!(d.players[0].hand.len(), 2);
    next_turn(&mut d, Phase::Main1);
    assert_eq!(lp(&d), [7000, 8000], "the draw of the Draw Phase doesn't count");
    next_turn(&mut d, Phase::Main1);
    assert_eq!(lp(&d), [7000, 8000], "once");
}

#[test]
fn mind_crush_discards_the_declared_card_or_one_of_yours() {
    let mut d = duel(&[SILVER_FANG]);
    d.players[1].hand = vec![POT_OF_GREED, POT_OF_GREED, CELTIC_GUARDIAN].into();
    set_trap(&mut d, 0, 0, MIND_CRUSH);
    activate_set_card(&mut d, st(0, 0));
    name(&mut d, POT_OF_GREED);
    run(&mut d);
    assert_eq!(d.players[1].hand.len(), 1);
    assert_eq!(d.players[0].hand.len(), 1);
    let mut d = duel(&[SILVER_FANG]);
    d.players[1].hand = vec![CELTIC_GUARDIAN].into();
    set_trap(&mut d, 0, 0, MIND_CRUSH);
    activate_set_card(&mut d, st(0, 0));
    name(&mut d, POT_OF_GREED);
    run(&mut d);
    assert_eq!(d.players[1].hand.len(), 1);
    assert!(d.players[0].hand.is_empty());
    assert!(in_grave(&d, 0, SILVER_FANG));
}

#[test]
fn muko_sends_the_drawn_cards_to_the_graveyard() {
    let mut d = theirs(&[], &[POT_OF_GREED]);
    set_trap(&mut d, 0, 0, MUKO);
    let grave = d.players[1].graveyard.len();
    start(&mut d, CardRef::hand(1, 0), any);
    spring(&mut d, 0, 0);
    run(&mut d);
    assert!(d.players[1].hand.is_empty());
    assert_eq!(d.players[1].graveyard.len(), grave + 3, "Pot and the 2 cards");
    // Not to an effect that does more than draw.
    let mut d = theirs(&[], &[GRACEFUL_CHARITY, SILVER_FANG, SILVER_FANG]);
    set_trap(&mut d, 0, 0, MUKO);
    start(&mut d, CardRef::hand(1, 0), any);
    assert!(!respond(&mut d, st(0, 0), any));
}

#[test]
fn gorgons_eye_negates_defense_position_monsters_this_turn() {
    let mut d = duel(&[]);
    def_pos(&mut d, 1, 0, ENRAGED_MUKA_MUKA);
    d.players[1].hand = vec![SILVER_FANG, SILVER_FANG].into();
    set_trap(&mut d, 0, 0, GORGONS_EYE);
    assert_eq!(d.def(m(1, 0)), 600 + 800);
    activate_set_card(&mut d, st(0, 0));
    run(&mut d);
    assert_eq!(d.def(m(1, 0)), 600);
    next_turn(&mut d, Phase::Main1);
    assert!(d.def(m(1, 0)) > 600, "this turn only");
}

fn activate_set_card(d: &mut Duel, at: CardRef) {
    let targets = options_at(d, at).into_iter().next().expect("it can be activated");
    d.apply(Action::Activate { source: at, targets }).unwrap();
}

#[test]
fn cemetary_bomb_burns_100_for_each_card_in_their_graveyard() {
    let mut d = duel(&[]);
    set_trap(&mut d, 0, 0, CEMETARY_BOMB);
    assert!(options_at(&d, st(0, 0)).is_empty());
    d.players[1].graveyard = vec![SILVER_FANG; 7].into();
    activate_set_card(&mut d, st(0, 0));
    run(&mut d);
    assert_eq!(lp(&d)[1], 7300);
}

#[test]
fn hallowed_life_barrier_stops_the_opponents_damage_and_battle_destruction() {
    let mut d = theirs(&[SILVER_FANG], &[HINOTAMA]);
    set_trap(&mut d, 0, 0, HALLOWED_LIFE_BARRIER);
    atk_pos(&mut d, 0, 0, CELTIC_GUARDIAN);
    atk_pos(&mut d, 1, 0, BLUE_EYES_WHITE_DRAGON);
    // In answer to Hinotama.
    start(&mut d, CardRef::hand(1, 0), any);
    spring(&mut d, 0, 0);
    run(&mut d);
    assert!(in_grave(&d, 0, SILVER_FANG), "discarded");
    assert_eq!(lp(&d)[0], 8000);
    fight(&mut d, 0, 0);
    assert_eq!(lp(&d)[0], 8000);
    assert_eq!(monster(&d, 0, 0), Some(CELTIC_GUARDIAN));
}

#[test]
fn card_of_sanctity_banishes_the_rest_and_draws_until_two() {
    let mut d = duel(&[CARD_OF_SANCTITY, SILVER_FANG, SILVER_FANG]);
    atk_pos(&mut d, 0, 0, CELTIC_GUARDIAN);
    up_st(&mut d, 0, 0, SPIRIT_BARRIER);
    play(&mut d, hand0(), any);
    assert!(monsters(&d, 0).is_empty());
    assert_eq!(d.players[0].banished.len(), 4);
    assert_eq!(d.players[0].hand.len(), 2);
    // Nothing on the field: not offered.
    let d = duel(&[CARD_OF_SANCTITY, SILVER_FANG]);
    assert!(options_at(&d, hand0()).is_empty());
}





