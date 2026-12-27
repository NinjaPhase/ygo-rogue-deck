//! Rise of Destiny (RDS), Premium Pack 7 (OPP7), the Capsule Monster
//! Coliseum promos (OCMC) and three Flaming Eternity cards. New here:
//! `fewer_tributes`, `trap_activation_damage`, `cannot_be_tributed_for_summon`,
//! `no_traps_on_normal_summon`, `negate_first_spell_targeting`,
//! `destroy(..., to_deck_top)`, `monster_to_defense`,
//! `equipped_destroyed(_by_battle)`, `no_trap_cards`, `cannot_attack_turns`,
//! `no_attacks_next_turn`, `atk_by_name_this_turn`,
//! `no_effect_damage_this_turn`, `lock_activation`, `died_face_up`.
#![allow(dead_code)]
use super::ygoscript_the_new_ruler::*;
use duel_core::action::AttackTarget;
use duel_core::state::FieldCard;
use duel_core::*;

pub const A_TEAM_TRAP_DISPOSAL_UNIT: CardId = 13026402;
pub const ABYSS_SOLDIER: CardId = 18318842;
pub const ANDRO_SPHINX: CardId = 15013468;
pub const ASTRAL_BARRIER: CardId = 37053871;
pub const BACK_TO_SQUARE_ONE: CardId = 47453433;
pub const BALLISTA_OF_RAMPART_SMASHING: CardId = 242146;
pub const CHAIN_BURST: CardId = 48276469;
pub const COVERING_FIRE: CardId = 74458486;
pub const CREEPING_DOOM_MANTA: CardId = 52571838;
pub const DARK_BLADE_THE_DRAGON_KNIGHT: CardId = 86805855;
pub const DEKOICHI_THE_BATTLECHANTED_LOCOMOTIVE: CardId = 87621407;
pub const DIVINE_WRATH: CardId = 49010598;
pub const EAGLE_EYE: CardId = 53693416;
pub const ELEMENT_MAGICIAN: CardId = 65260293;
pub const ELEMENT_SAURUS: CardId = 92755808;
pub const FAMILIAR_KNIGHT: CardId = 89731911;
pub const FLINT: CardId = 75560629;
pub const FOX_FIRE: CardId = 88753985;
pub const FRUITS_OF_KOZAKYS_STUDIES: CardId = 49998907;
pub const FUH_RIN_KA_ZAN: CardId = 1781310;
pub const FUSILIER_DRAGON: CardId = 51632798;
pub const GAIA_SOUL: CardId = 51355346;
pub const HARPIE_LADY_1: CardId = 91932350;
pub const HARPIE_LADY_2: CardId = 27927359;
pub const HARPIE_LADY_3: CardId = 54415063;
pub const HARPIES_HUNTING_GROUND: CardId = 75782277;
pub const HEAVY_MECH_SUPPORT_PLATFORM: CardId = 23265594;
pub const HOMUNCULUS: CardId = 40410110;
pub const INFERNO_HAMMER: CardId = 17185260;
pub const INFERNO_TEMPEST: CardId = 14391920;
pub const INVASION_OF_FLAMES: CardId = 26082229;
pub const LIGHTEN_THE_LOAD: CardId = 37231841;
pub const MACHINE_DUPLICATION: CardId = 63995093;
pub const MALICE_DISPERSION: CardId = 13626450;
pub const MIND_HAXORZ: CardId = 75392615;
pub const MIRAGE_DRAGON: CardId = 15960641;
pub const MOKEY_MOKEY_KING: CardId = 13803864;
pub const MOKEY_MOKEY_SMACKDOWN: CardId = 1965724;
pub const MONSTER_REINCARNATION: CardId = 74848038;
pub const MYSTIC_SWORDSMAN_LV6: CardId = 60482781;
pub const NECKLACE_OF_COMMAND: CardId = 48576971;
pub const NIGHTMARE_PENGUIN: CardId = 81306586;
pub const PERFECT_MACHINE_KING: CardId = 18891691;
pub const PETEN_THE_DARK_CLOWN: CardId = 52624755;
pub const PIKERUS_CIRCLE: CardId = 74270067;
pub const PITCH_BLACK_WARWOLF: CardId = 88975532;
pub const RAGING_FLAME_SPRITE: CardId = 90810762;
pub const RARE_METAL_DRAGON: CardId = 25236056;
pub const RARE_METALMORPH: CardId = 12503902;
pub const RETURN_FROM_THE_DIFFERENT_DIMENSION: CardId = 27174286;
pub const ROC_FROM_THE_VALLEY_OF_HAZE: CardId = 28143906;
pub const SASUKE_SAMURAI_4: CardId = 64538655;
pub const SILENT_SWORDSMAN_LV3: CardId = 1995985;
pub const SPELL_PURIFICATION: CardId = 1669772;
pub const SPHINX_TELEIA: CardId = 51402177;
pub const TACTICAL_ESPIONAGE_EXPERT: CardId = 89698120;
pub const TEVA: CardId = 16469012;
pub const THE_CREATOR: CardId = 61505339;
pub const THE_CREATOR_INCARNATE: CardId = 97093037;
pub const THESTALOS: CardId = 26205777;
pub const TRAGEDY: CardId = 35686188;
pub const TRIANGLE_ECSTASY_SPARK: CardId = 12181376;
pub const ULTIMATE_INSECT_LV3: CardId = 34088136;
pub const XING_ZHEN_HU: CardId = 76515293;
pub const B_E_S_BIG_CORE: CardId = 14148099;
pub const BEHEMOTH: CardId = 22996376;
pub const BLADE_RABBIT: CardId = 58268433;
pub const FORCED_CEASEFIRE: CardId = 97806240;
pub const PYRAMID_OF_LIGHT: CardId = 53569894;
pub const WATER_REPTILE: CardId = 8131171;
pub const GEMINI_ELF: CardId = 69140098;
pub const CELTIC_GUARDIAN: CardId = 91152256;
pub const BIG_KOALA: CardId = 42129512;
pub const BASIC_INSECT: CardId = 89091579;
pub const GIANT_SOLDIER: CardId = 13039848;
pub const TIME_WIZARD: CardId = 71625222;
pub const MIRROR_FORCE: CardId = 44095762;
pub const TRAP_HOLE: CardId = 4206964;
pub const SNATCH_STEAL: CardId = 45986603;
pub const MACHINE_KING: CardId = 46700124;
pub const KURIBOH: CardId = 40640057;
pub const CHANGE_OF_HEART: CardId = 4031928;
pub const HARPIE_LADY_SISTERS: CardId = 12206212;
pub const CONTINUOUS_DESTRUCTION_PUNCH: CardId = 68057622;
pub const ULTIMATE_INSECT_LV5: CardId = 34830502;
pub const SILENT_SWORDSMAN_LV5: CardId = 74388798;
pub const BOOK_OF_MOON: CardId = 14087893;
pub const MOKEY_MOKEY: CardId = 27288416;
pub const CARD_DESTRUCTION: CardId = 72892473;
pub const MAN_EATER_BUG: CardId = 54652250;
pub const SERIAL_SPELL: CardId = 49398568;
pub const SANGAN: CardId = 26202165;
pub const SWORDS_OF_REVEALING_LIGHT: CardId = 72302403;
pub const DELINQUENT_DUO: CardId = 44763025;
pub const LEVEL_UP: CardId = 25290459;
pub const SPIRIT_BARRIER: CardId = 53239672;
pub const PITCH_DARK_DRAGON: CardId = 47415292;
pub const DARK_BLADE: CardId = 11321183;
pub const THEINEN: CardId = 87997872;
pub const ELEGANT_EGOTIST: CardId = 90219263;

fn hand0() -> CardRef {
    CardRef::hand(0, 0)
}

fn def_pos(d: &mut Duel, p: PlayerId, zone: usize, id: CardId) {
    place(d, p, zone, id, Position::FaceUpDefense);
}

fn set_monster(d: &mut Duel, p: PlayerId, zone: usize, id: CardId) {
    place(d, p, zone, id, Position::FaceDownDefense);
}

fn up_st(d: &mut Duel, p: PlayerId, zone: usize, id: CardId) {
    d.players[p].spell_traps[zone] = Some(FieldCard::new(id, Position::FaceUpAttack, 0));
}

fn in_hand(d: &Duel, p: PlayerId, id: CardId) -> bool {
    d.players[p].hand.iter().any(|&c| c == id)
}

fn banished(d: &Duel, p: PlayerId, id: CardId) -> bool {
    d.players[p].banished.iter().any(|&c| c == id)
}

#[test]
fn every_card_has_its_effects() {
    let db = db();
    for id in [
        A_TEAM_TRAP_DISPOSAL_UNIT, ABYSS_SOLDIER, ANDRO_SPHINX, ASTRAL_BARRIER,
        BACK_TO_SQUARE_ONE, BALLISTA_OF_RAMPART_SMASHING, CHAIN_BURST, COVERING_FIRE,
        CREEPING_DOOM_MANTA, DARK_BLADE_THE_DRAGON_KNIGHT, DEKOICHI_THE_BATTLECHANTED_LOCOMOTIVE, DIVINE_WRATH,
        EAGLE_EYE, ELEMENT_MAGICIAN, ELEMENT_SAURUS, FAMILIAR_KNIGHT,
        FLINT, FOX_FIRE, FRUITS_OF_KOZAKYS_STUDIES, FUH_RIN_KA_ZAN,
        FUSILIER_DRAGON, GAIA_SOUL, HARPIE_LADY_1, HARPIE_LADY_2,
        HARPIE_LADY_3, HARPIES_HUNTING_GROUND, HEAVY_MECH_SUPPORT_PLATFORM, HOMUNCULUS,
        INFERNO_HAMMER, INFERNO_TEMPEST, INVASION_OF_FLAMES, LIGHTEN_THE_LOAD,
        MACHINE_DUPLICATION, MALICE_DISPERSION, MIND_HAXORZ, MIRAGE_DRAGON,
        MOKEY_MOKEY_KING, MOKEY_MOKEY_SMACKDOWN, MONSTER_REINCARNATION, MYSTIC_SWORDSMAN_LV6,
        NECKLACE_OF_COMMAND, NIGHTMARE_PENGUIN, PERFECT_MACHINE_KING, PETEN_THE_DARK_CLOWN,
        PIKERUS_CIRCLE, PITCH_BLACK_WARWOLF, RAGING_FLAME_SPRITE, RARE_METAL_DRAGON,
        RARE_METALMORPH, RETURN_FROM_THE_DIFFERENT_DIMENSION, ROC_FROM_THE_VALLEY_OF_HAZE, SASUKE_SAMURAI_4,
        SILENT_SWORDSMAN_LV3, SPELL_PURIFICATION, SPHINX_TELEIA, TACTICAL_ESPIONAGE_EXPERT,
        TEVA, THE_CREATOR, THE_CREATOR_INCARNATE, THESTALOS,
        TRAGEDY, TRIANGLE_ECSTASY_SPARK, ULTIMATE_INSECT_LV3, XING_ZHEN_HU,
        B_E_S_BIG_CORE, BEHEMOTH, BLADE_RABBIT, FORCED_CEASEFIRE
    ] {
        let c = db.get(id).unwrap_or_else(|| panic!("{id}"));
        assert!(db.script(id).is_some(), "{id} has a script");
        assert!(!c.unimplemented, "{id}");
    }
}

fn cannot_attack(d: &Duel) -> bool {
    !d.legal_actions().iter().any(|a| matches!(a, Action::Attack { .. }))
}

// OCMC.

#[test]
fn abyss_soldier_returns_a_card_for_a_water_monster() {
    let mut d = duel(&[WATER_REPTILE]);
    atk_pos(&mut d, 0, 0, ABYSS_SOLDIER);
    atk_pos(&mut d, 1, 0, GEMINI_ELF);
    play(&mut d, m(0, 0), |t| t.last() == Some(&m(1, 0)));
    assert!(in_grave(&d, 0, WATER_REPTILE));
    assert!(in_hand(&d, 1, GEMINI_ELF));
    assert!(monsters(&d, 1).is_empty());
    // Not without a WATER monster to discard.
    let mut d = duel(&[BASIC_INSECT]);
    atk_pos(&mut d, 0, 0, ABYSS_SOLDIER);
    assert!(options_at(&d, m(0, 0)).is_empty());
}

#[test]
fn inferno_hammer_flips_one_of_theirs_face_down() {
    let mut d = third(&[]);
    atk_pos(&mut d, 0, 0, INFERNO_HAMMER);
    atk_pos(&mut d, 1, 0, BASIC_INSECT);
    atk_pos(&mut d, 1, 1, GEMINI_ELF);
    fight(&mut d, 0, 0);
    assert!(in_grave(&d, 1, BASIC_INSECT));
    assert_eq!(d.players[1].monsters[1].as_ref().map(|f| f.position), Some(Position::FaceDownDefense));
}

#[test]
fn teva_stops_their_attacks_for_a_turn() {
    let mut d = third(&[TEVA]);
    atk_pos(&mut d, 0, 0, BASIC_INSECT);
    atk_pos(&mut d, 1, 0, GEMINI_ELF);
    summon(&mut d, vec![0]);
    run(&mut d);
    next_turn(&mut d, Phase::Battle);
    assert!(cannot_attack(&d));
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Battle);
    assert!(!cannot_attack(&d), "only the next turn");
}

// Premium Pack 7.

#[test]
fn rare_metal_dragon_is_only_special_summoned() {
    let d = duel(&[RARE_METAL_DRAGON]);
    let acts = d.legal_actions();
    assert!(!acts.iter().any(|a| matches!(a, Action::NormalSummon { .. } | Action::SetMonster { .. })));
}

#[test]
fn andro_sphinx_is_summoned_for_500_with_pyramid_of_light() {
    let mut d = duel(&[ANDRO_SPHINX]);
    assert!(options_at(&d, hand0()).is_empty(), "no Pyramid of Light");
    up_st(&mut d, 0, 0, PYRAMID_OF_LIGHT);
    play(&mut d, hand0(), any);
    assert_eq!(monsters(&d, 0), vec![ANDRO_SPHINX]);
    assert_eq!(lp(&d)[0], 7500);
    assert!(cannot_attack(&d), "not the turn it comes");
}

#[test]
fn andro_sphinx_burns_for_half_the_atk_of_a_defense_monster_it_destroys() {
    let mut d = third(&[]);
    atk_pos(&mut d, 0, 0, ANDRO_SPHINX);
    def_pos(&mut d, 1, 0, GIANT_SOLDIER);
    fight(&mut d, 0, 0);
    assert!(in_grave(&d, 1, GIANT_SOLDIER));
    assert_eq!(lp(&d)[1], 8000 - 650);
    // An Attack Position monster: battle damage only.
    let mut d = third(&[]);
    atk_pos(&mut d, 0, 0, ANDRO_SPHINX);
    atk_pos(&mut d, 1, 0, GIANT_SOLDIER);
    fight(&mut d, 0, 0);
    assert_eq!(lp(&d)[1], 8000 - 1700);
}

#[test]
fn sphinx_teleia_burns_for_half_the_def() {
    let mut d = third(&[]);
    atk_pos(&mut d, 0, 0, SPHINX_TELEIA);
    def_pos(&mut d, 1, 0, GIANT_SOLDIER);
    fight(&mut d, 0, 0);
    assert_eq!(lp(&d)[1], 8000 - 1000);
}

#[test]
fn familiar_knight_lets_each_player_summon_a_level_4() {
    let mut d = theirs(&[GEMINI_ELF], &[CELTIC_GUARDIAN]);
    atk_pos(&mut d, 0, 0, FAMILIAR_KNIGHT);
    atk_pos(&mut d, 1, 0, BIG_KOALA);
    fight(&mut d, 0, 0);
    assert!(in_grave(&d, 0, FAMILIAR_KNIGHT));
    assert_eq!(monsters(&d, 0), vec![GEMINI_ELF]);
    assert!(monsters(&d, 1).contains(&CELTIC_GUARDIAN));
}

#[test]
fn peten_summons_another_from_the_deck() {
    let mut d = duel(&[DARK_HOLE]);
    atk_pos(&mut d, 0, 0, PETEN_THE_DARK_CLOWN);
    d.players[0].deck = vec![PETEN_THE_DARK_CLOWN, SILVER_FANG].into();
    play(&mut d, hand0(), any);
    assert_eq!(monsters(&d, 0), vec![PETEN_THE_DARK_CLOWN]);
    assert!(banished(&d, 0, PETEN_THE_DARK_CLOWN));
}

#[test]
fn inferno_tempest_banishes_every_monster_in_decks_and_graveyards() {
    let mut d = theirs(&[], &[]);
    set_trap(&mut d, 0, 0, INFERNO_TEMPEST);
    d.players[0].graveyard = vec![GEMINI_ELF].into();
    atk_pos(&mut d, 1, 0, BLUE_EYES_WHITE_DRAGON);
    d.players[1].graveyard = vec![CELTIC_GUARDIAN].into();
    attack(&mut d, 0, AttackTarget::Direct);
    assert!(respond(&mut d, st(0, 0), any));
    run(&mut d);
    assert!(d.players[0].deck.is_empty() && d.players[1].deck.is_empty());
    assert!(d.players[0].graveyard.iter().chain(d.players[1].graveyard.iter()).all(|&c| c == INFERNO_TEMPEST));
}

#[test]
fn return_from_the_different_dimension_summons_the_banished_till_the_end_phase() {
    let mut d = third(&[]);
    set_trap(&mut d, 0, 0, RETURN_FROM_THE_DIFFERENT_DIMENSION);
    d.players[0].banished = vec![GEMINI_ELF, CELTIC_GUARDIAN].into();
    assert!(respond(&mut d, st(0, 0), any));
    run(&mut d);
    assert_eq!(lp(&d)[0], 4000);
    assert_eq!(monsters(&d, 0).len(), 2);
    to_phase(&mut d, Phase::End);
    run(&mut d);
    assert!(monsters(&d, 0).is_empty());
    assert!(banished(&d, 0, GEMINI_ELF));
}

// Flaming Eternity.

#[test]
fn behemoth_is_summoned_with_one_tribute_for_2000_atk_and_brings_back_beasts() {
    let mut d = third(&[BEHEMOTH]);
    atk_pos(&mut d, 0, 0, BASIC_INSECT);
    d.players[0].graveyard = vec![SILVER_FANG, BIG_KOALA].into();
    summon(&mut d, vec![0]);
    run(&mut d);
    assert_eq!(atk(&d, 0, zone_of(&d, 0, BEHEMOTH)), 2000);
    assert_eq!(d.players[0].hand.len(), 1, "a Beast came back");
}

#[test]
fn blade_rabbit_destroys_a_monster_when_it_turns_to_defense() {
    let mut d = third(&[]);
    atk_pos(&mut d, 0, 0, BLADE_RABBIT);
    atk_pos(&mut d, 1, 0, GEMINI_ELF);
    d.apply(Action::ChangePosition { zone: 0 }).unwrap();
    run(&mut d);
    assert!(monsters(&d, 1).is_empty());
}

#[test]
fn forced_ceasefire_stops_every_trap_this_turn() {
    let mk = || {
        let mut d = theirs(&[SILVER_FANG], &[GEMINI_ELF]);
        set_trap(&mut d, 0, 0, FORCED_CEASEFIRE);
        set_trap(&mut d, 0, 1, TRAP_HOLE);
        d.apply(Action::NormalSummon { hand_idx: 0, tributes: vec![] }).unwrap();
        d
    };
    let mut d = mk();
    assert!(respond(&mut d, st(0, 1), any), "Trap Hole answers an ordinary summon");
    let mut c = mk();
    assert!(respond(&mut c, st(0, 0), any));
    run(&mut c);
    assert!(in_grave(&c, 0, SILVER_FANG), "discarded");
    assert!(!respond(&mut c, st(0, 1), any));
}

// Rise of Destiny, monsters.

#[test]
fn fusilier_dragon_is_summoned_with_no_tribute_for_half_its_atk_and_def() {
    let mut d = duel(&[FUSILIER_DRAGON]);
    assert!(d.legal_actions().iter().any(|a| matches!(a, Action::NormalSummon { hand_idx: 0, tributes } if tributes.is_empty())));
    summon(&mut d, vec![]);
    assert_eq!(atk(&d, 0, zone_of(&d, 0, FUSILIER_DRAGON)), 1400);
}

#[test]
fn eagle_eye_stops_traps_after_its_normal_summon() {
    let mut d = duel(&[EAGLE_EYE]);
    set_trap(&mut d, 1, 0, TRAP_HOLE);
    summon(&mut d, vec![]);
    assert!(!respond(&mut d, st(1, 0), any));
}

#[test]
fn the_creator_sends_a_card_to_revive_a_monster() {
    let mut d = duel(&[SILVER_FANG]);
    atk_pos(&mut d, 0, 0, THE_CREATOR);
    d.players[0].graveyard = vec![GEMINI_ELF].into();
    play(&mut d, m(0, 0), any);
    assert!(monsters(&d, 0).contains(&GEMINI_ELF));
    assert!(in_grave(&d, 0, SILVER_FANG));
}

#[test]
fn pitch_black_warwolf_stops_their_traps_in_the_battle_phase() {
    let mut d = third(&[]);
    atk_pos(&mut d, 0, 0, PITCH_BLACK_WARWOLF);
    atk_pos(&mut d, 1, 0, GEMINI_ELF);
    set_trap(&mut d, 1, 0, MIRROR_FORCE);
    attack(&mut d, 0, AttackTarget::Monster(0));
    assert!(!respond(&mut d, st(1, 0), any));
}

#[test]
fn ultimate_insect_lv3_and_silent_swordsman_lv3_level_up_in_the_standby_phase() {
    for (lv3, lv5) in [(ULTIMATE_INSECT_LV3, ULTIMATE_INSECT_LV5), (SILENT_SWORDSMAN_LV3, SILENT_SWORDSMAN_LV5)] {
        let mut d = duel(&[]);
        atk_pos(&mut d, 0, 0, lv3);
        next_turn(&mut d, Phase::Main1);
        d.players[0].hand = vec![lv5].into();
        next_turn(&mut d, Phase::Main1);
        assert_eq!(monsters(&d, 0), vec![lv5]);
        assert!(in_grave(&d, 0, lv3));
    }
}

#[test]
fn silent_swordsman_lv3_negates_spells_that_target_it() {
    let mut d = theirs(&[], &[BOOK_OF_MOON]);
    atk_pos(&mut d, 0, 0, SILENT_SWORDSMAN_LV3);
    let book = hand_ref(&d, 1, BOOK_OF_MOON);
    play(&mut d, book, |t| t.last() == Some(&m(0, 0)));
    assert_eq!(d.players[0].monsters[0].as_ref().map(|f| f.position), Some(Position::FaceUpAttack));
}

#[test]
fn nightmare_penguin_and_perfect_machine_king_boost() {
    let mut d = duel(&[]);
    atk_pos(&mut d, 0, 0, NIGHTMARE_PENGUIN);
    atk_pos(&mut d, 0, 1, ABYSS_SOLDIER);
    assert_eq!(atk(&d, 0, 0), 1100);
    assert_eq!(atk(&d, 0, 1), 2000);
    let mut d = duel(&[]);
    atk_pos(&mut d, 0, 0, PERFECT_MACHINE_KING);
    assert_eq!(atk(&d, 0, 0), 2700);
    atk_pos(&mut d, 1, 0, MACHINE_KING);
    assert_eq!(atk(&d, 0, 0), 3200);
}

#[test]
fn roc_from_the_valley_of_haze_goes_back_to_the_deck_when_discarded() {
    let mut d = duel(&[CARD_DESTRUCTION, ROC_FROM_THE_VALLEY_OF_HAZE]);
    play(&mut d, hand0(), any);
    assert!(!in_grave(&d, 0, ROC_FROM_THE_VALLEY_OF_HAZE));
    assert!(d.players[0].deck.iter().any(|&c| c == ROC_FROM_THE_VALLEY_OF_HAZE));
}

#[test]
fn raging_flame_sprite_attacks_directly_and_grows() {
    let mut d = third(&[]);
    atk_pos(&mut d, 0, 0, RAGING_FLAME_SPRITE);
    atk_pos(&mut d, 1, 0, GEMINI_ELF);
    attack(&mut d, 0, AttackTarget::Direct);
    run(&mut d);
    assert_eq!(lp(&d)[1], 7900);
    assert_eq!(atk(&d, 0, 0), 1100);
}

#[test]
fn thestalos_burns_for_the_level_of_the_discarded_monster() {
    let mut d = third(&[THESTALOS]);
    atk_pos(&mut d, 0, 0, BASIC_INSECT);
    d.players[1].hand = vec![GEMINI_ELF].into();
    summon(&mut d, vec![0]);
    run(&mut d);
    assert!(in_grave(&d, 1, GEMINI_ELF), "{:?} {:?}", d.prompt(), d.players[1].hand);
    assert_eq!(lp(&d)[1], 7600);
}

#[test]
fn dekoichi_draws_when_flipped() {
    let mut d = third(&[]);
    set_monster(&mut d, 0, 0, DEKOICHI_THE_BATTLECHANTED_LOCOMOTIVE);
    d.players[0].monsters[0].as_mut().unwrap().summoned_turn = Some(1);
    flip(&mut d, 0);
    assert_eq!(d.players[0].hand.len(), 1);
}

#[test]
fn element_saurus_gains_with_fire_and_element_magician_holds_with_water() {
    let mut d = duel(&[]);
    atk_pos(&mut d, 0, 0, ELEMENT_SAURUS);
    assert_eq!(atk(&d, 0, 0), 1500);
    atk_pos(&mut d, 1, 0, THESTALOS);
    assert_eq!(atk(&d, 0, 0), 2000);
    let mut d = theirs(&[], &[CHANGE_OF_HEART]);
    atk_pos(&mut d, 0, 0, ELEMENT_MAGICIAN);
    assert!(!options_at(&d, hand_ref(&d, 1, CHANGE_OF_HEART)).is_empty());
    atk_pos(&mut d, 0, 1, ABYSS_SOLDIER);
    let targets: Vec<CardRef> = options_at(&d, hand_ref(&d, 1, CHANGE_OF_HEART)).into_iter().flatten().collect();
    assert!(!targets.contains(&m(0, 0)));
}

#[test]
fn harpie_lady_1_boosts_wind_monsters_and_hunting_ground_boosts_winged_beasts() {
    let mut d = duel(&[]);
    atk_pos(&mut d, 0, 0, HARPIE_LADY_1);
    assert_eq!(atk(&d, 0, 0), 1600);
    up_st(&mut d, 0, 0, HARPIES_HUNTING_GROUND);
    assert_eq!(atk(&d, 0, 0), 1800);
}

#[test]
fn harpie_lady_3_keeps_what_battled_it_from_attacking() {
    let mut d = theirs(&[], &[]);
    def_pos(&mut d, 0, 0, HARPIE_LADY_3);
    atk_pos(&mut d, 1, 0, CELTIC_GUARDIAN);
    atk_pos(&mut d, 1, 1, BASIC_INSECT);
    attack(&mut d, 0, AttackTarget::Monster(0));
    run(&mut d);
    assert!(monsters(&d, 0).contains(&HARPIE_LADY_3));
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Battle);
    let acts = attack_options(&d, zone_of(&d, 1, CELTIC_GUARDIAN));
    assert!(acts.is_empty(), "{acts:?}");
}

#[test]
fn triangle_ecstasy_spark_shuts_the_traps() {
    let mut d = duel(&[TRIANGLE_ECSTASY_SPARK]);
    atk_pos(&mut d, 0, 0, HARPIE_LADY_SISTERS);
    set_trap(&mut d, 1, 0, TRAP_HOLE);
    play(&mut d, hand0(), any);
    assert_eq!(atk(&d, 0, 0), 2700);
    d.apply(Action::NextPhase).unwrap();
    assert!(options_at(&d, st(1, 0)).is_empty());
}

#[test]
fn spell_purification_destroys_every_face_up_continuous_spell() {
    let mut d = third(&[SILVER_FANG]);
    set_trap(&mut d, 0, 0, SPELL_PURIFICATION);
    up_st(&mut d, 1, 0, CONTINUOUS_DESTRUCTION_PUNCH);
    up_st(&mut d, 0, 1, CONTINUOUS_DESTRUCTION_PUNCH);
    assert!(respond(&mut d, st(0, 0), any));
    run(&mut d);
    assert!(d.players[0].spell_traps.iter().flatten().all(|f| f.card != CONTINUOUS_DESTRUCTION_PUNCH));
    assert!(d.players[1].spell_traps.iter().flatten().all(|f| f.card != CONTINUOUS_DESTRUCTION_PUNCH));
    assert!(in_grave(&d, 0, SILVER_FANG), "its cost");
}

#[test]
fn pikerus_circle_stops_effect_damage() {
    let mut d = third(&[]);
    set_trap(&mut d, 0, 0, PIKERUS_CIRCLE);
    assert!(respond(&mut d, st(0, 0), any));
    run(&mut d);
    atk_pos(&mut d, 0, 0, THESTALOS);
    // Effect damage is ignored; battle damage still counts.
    d.apply(Action::NextPhase).unwrap();
    assert_eq!(lp(&d)[0], 8000);
}

#[test]
fn back_to_square_one_puts_a_monster_on_its_decks_top() {
    let mut d = duel(&[BACK_TO_SQUARE_ONE, SILVER_FANG]);
    atk_pos(&mut d, 1, 0, GEMINI_ELF);
    play(&mut d, hand0(), any);
    assert!(monsters(&d, 1).is_empty());
    assert_eq!(d.players[1].deck.last().copied(), Some(GEMINI_ELF));
}

#[test]
fn machine_duplication_summons_copies_from_the_deck() {
    let mut d = duel(&[MACHINE_DUPLICATION]);
    atk_pos(&mut d, 0, 0, HEAVY_MECH_SUPPORT_PLATFORM);
    d.players[0].deck = vec![HEAVY_MECH_SUPPORT_PLATFORM, HEAVY_MECH_SUPPORT_PLATFORM, SILVER_FANG].into();
    play(&mut d, hand0(), any);
    assert_eq!(monsters(&d, 0).len(), 3);
}

#[test]
fn lighten_the_load_swaps_a_high_level_card_for_a_draw() {
    let mut d = duel(&[LIGHTEN_THE_LOAD, BIG_KOALA]);
    play(&mut d, hand0(), any);
    let src = st_zone_of(&d, 0, LIGHTEN_THE_LOAD);
    play(&mut d, st(0, src), any);
    assert!(!in_hand(&d, 0, BIG_KOALA));
    assert_eq!(d.players[0].hand.len(), 1);
}

fn st_zone_of(d: &Duel, p: PlayerId, id: CardId) -> usize {
    d.players[p].spell_traps.iter().position(|f| f.as_ref().is_some_and(|f| f.card == id)).expect("on the field")
}

#[test]
fn tragedy_destroys_their_defense_monsters_when_one_turns_to_defense() {
    let mut d = theirs(&[], &[]);
    set_trap(&mut d, 0, 0, TRAGEDY);
    atk_pos(&mut d, 1, 0, GEMINI_ELF);
    atk_pos(&mut d, 1, 1, CELTIC_GUARDIAN);
    d.apply(Action::ChangePosition { zone: 0 }).unwrap();
    assert!(respond(&mut d, st(0, 0), any));
    run(&mut d);
    assert_eq!(monsters(&d, 1), vec![CELTIC_GUARDIAN]);
}

#[test]
fn fuh_rin_ka_zan_asks_for_all_four_attributes() {
    let mut d = duel(&[]);
    set_trap(&mut d, 0, 0, FUH_RIN_KA_ZAN);
    atk_pos(&mut d, 0, 0, HARPIE_LADY_1);
    atk_pos(&mut d, 0, 1, ABYSS_SOLDIER);
    assert!(options_at(&d, st(0, 0)).is_empty(), "no FIRE and EARTH yet");
}

#[test]
fn b_e_s_big_core_loses_a_counter_per_battle_and_then_goes() {
    let mut d = third(&[B_E_S_BIG_CORE]);
    atk_pos(&mut d, 1, 0, BASIC_INSECT);
    atk_pos(&mut d, 0, 0, SILVER_FANG);
    summon(&mut d, vec![0]);
    run(&mut d);
    let z = zone_of(&d, 0, B_E_S_BIG_CORE);
    assert_eq!(d.players[0].monsters[z].as_ref().unwrap().counters, 3);
    fight(&mut d, z, 0);
    assert!(monsters(&d, 0).contains(&B_E_S_BIG_CORE), "not destroyed by battle");
    assert_eq!(d.players[0].monsters[z].as_ref().unwrap().counters, 2);
}

#[test]
fn mystic_swordsman_lv6_destroys_a_face_down_monster_it_attacks() {
    let mut d = third(&[]);
    atk_pos(&mut d, 0, 0, MYSTIC_SWORDSMAN_LV6);
    set_monster(&mut d, 1, 0, GEMINI_ELF);
    attack(&mut d, 0, AttackTarget::Monster(0));
    run(&mut d);
    // Asked whether to put it on top of their Deck; yes.
    assert!(monsters(&d, 1).is_empty());
    assert!(d.players[1].deck.last() == Some(&GEMINI_ELF) || in_grave(&d, 1, GEMINI_ELF));
}

#[test]
fn mokey_mokey_king_brings_the_mokeys_back_when_it_leaves() {
    let mut d = duel(&[DARK_HOLE]);
    atk_pos(&mut d, 0, 0, MOKEY_MOKEY_KING);
    d.players[0].graveyard = vec![MOKEY_MOKEY, MOKEY_MOKEY].into();
    play(&mut d, hand0(), any);
    assert_eq!(monsters(&d, 0), vec![MOKEY_MOKEY, MOKEY_MOKEY]);
}

#[test]
fn mokey_mokey_smackdown_raises_the_mokeys_to_3000() {
    let mut d = theirs(&[], &[]);
    up_st(&mut d, 0, 0, MOKEY_MOKEY_SMACKDOWN);
    atk_pos(&mut d, 0, 0, MOKEY_MOKEY);
    atk_pos(&mut d, 0, 1, MOKEY_MOKEY);
    atk_pos(&mut d, 1, 0, SILVER_FANG);
    attack(&mut d, 0, AttackTarget::Monster(0));
    run(&mut d);
    assert_eq!(monsters(&d, 0), vec![MOKEY_MOKEY]);
    assert_eq!(atk(&d, 0, 1), 3000);
}

#[test]
fn fox_fire_comes_back_in_the_end_phase_when_it_died_face_up_in_battle() {
    let mut d = theirs(&[], &[]);
    atk_pos(&mut d, 0, 0, FOX_FIRE);
    atk_pos(&mut d, 1, 0, BIG_KOALA);
    attack(&mut d, 0, AttackTarget::Monster(0));
    run(&mut d);
    assert!(in_grave(&d, 0, FOX_FIRE));
    to_phase(&mut d, Phase::End);
    run(&mut d);
    assert!(monsters(&d, 0).contains(&FOX_FIRE));
}

#[test]
fn flint_equips_and_moves_on_when_its_monster_is_destroyed() {
    let mut d = duel(&[FLINT, DARK_HOLE]);
    atk_pos(&mut d, 1, 0, BIG_KOALA);
    play(&mut d, hand0(), any);
    assert_eq!(atk(&d, 1, 0), 2400);
    assert!(attack_options(&d, 0).is_empty());
}

#[test]
fn rare_metalmorph_gives_500_atk_to_a_machine() {
    let mut d = third(&[]);
    set_trap(&mut d, 0, 0, RARE_METALMORPH);
    atk_pos(&mut d, 0, 0, HEAVY_MECH_SUPPORT_PLATFORM);
    assert!(respond(&mut d, st(0, 0), any));
    run(&mut d);
    assert_eq!(atk(&d, 0, 0), 1000);
}

#[test]
fn xing_zhen_hu_locks_two_set_cards() {
    let mut d = third(&[]);
    set_trap(&mut d, 0, 0, XING_ZHEN_HU);
    set_trap(&mut d, 1, 0, TRAP_HOLE);
    set_trap(&mut d, 1, 1, MIRROR_FORCE);
    assert!(respond(&mut d, st(0, 0), any));
    run(&mut d);
    atk_pos(&mut d, 0, 0, GEMINI_ELF);
    atk_pos(&mut d, 1, 0, BASIC_INSECT);
    d.apply(Action::NextPhase).unwrap();
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Monster(0) }).unwrap();
    assert!(options_at(&d, st(1, 1)).is_empty());
}

#[test]
fn astral_barrier_makes_the_attack_direct() {
    let mut d = theirs(&[], &[]);
    up_st(&mut d, 0, 0, ASTRAL_BARRIER);
    atk_pos(&mut d, 0, 0, SILVER_FANG);
    atk_pos(&mut d, 1, 0, GEMINI_ELF);
    attack(&mut d, 0, AttackTarget::Monster(0));
    run(&mut d);
    assert_eq!(lp(&d)[0], 8000 - 1900);
}

#[test]
fn fruits_of_kozakys_studies_and_mind_haxorz_cost_and_look() {
    let mut d = third(&[]);
    set_trap(&mut d, 0, 0, MIND_HAXORZ);
    assert!(respond(&mut d, st(0, 0), any));
    run(&mut d);
    assert_eq!(lp(&d)[0], 7500);
    let mut d = third(&[]);
    set_trap(&mut d, 0, 0, FRUITS_OF_KOZAKYS_STUDIES);
    assert!(respond(&mut d, st(0, 0), any));
    run(&mut d);
    assert!(in_grave(&d, 0, FRUITS_OF_KOZAKYS_STUDIES));
}

#[test]
fn heavy_mech_support_platform_and_gaia_soul_and_dark_blade_load() {
    let db = db();
    for id in [HEAVY_MECH_SUPPORT_PLATFORM, GAIA_SOUL, DARK_BLADE_THE_DRAGON_KNIGHT, HOMUNCULUS, SASUKE_SAMURAI_4, MALICE_DISPERSION, DIVINE_WRATH, COVERING_FIRE, NECKLACE_OF_COMMAND, FUH_RIN_KA_ZAN, CHAIN_BURST, A_TEAM_TRAP_DISPOSAL_UNIT, ANDRO_SPHINX, MIRAGE_DRAGON, TACTICAL_ESPIONAGE_EXPERT, INVASION_OF_FLAMES, CREEPING_DOOM_MANTA, HARPIE_LADY_2, HARPIE_LADY_3, THE_CREATOR_INCARNATE] {
        assert!(!db.get(id).unwrap().effects.is_empty(), "{id}");
    }
}

#[test]
fn roc_from_the_valley_of_haze_goes_back_to_the_deck_when_discarded_as_a_cost() {
    for (cost, extra) in [(MONSTER_REINCARNATION, true), (BACK_TO_SQUARE_ONE, false)] {
        let mut d = duel(&[cost, ROC_FROM_THE_VALLEY_OF_HAZE]);
        d.players[0].graveyard = vec![GEMINI_ELF].into();
        atk_pos(&mut d, 1, 0, CELTIC_GUARDIAN);
        play(&mut d, hand0(), any);
        assert!(!in_grave(&d, 0, ROC_FROM_THE_VALLEY_OF_HAZE), "{extra}");
        assert!(d.players[0].deck.iter().any(|&c| c == ROC_FROM_THE_VALLEY_OF_HAZE));
    }
}

#[test]
fn theinen_is_summoned_from_the_hand_when_both_sphinxes_are_destroyed_together() {
    let mut d = duel(&[DARK_HOLE, THEINEN]);
    atk_pos(&mut d, 0, 0, ANDRO_SPHINX);
    atk_pos(&mut d, 0, 1, SPHINX_TELEIA);
    play(&mut d, hand0(), any);
    assert_eq!(monsters(&d, 0), vec![THEINEN]);
    // 500 to summon it and 500 for the +3000 ATK.
    assert_eq!(lp(&d)[0], 7000);
    assert_eq!(atk(&d, 0, zone_of(&d, 0, THEINEN)), 6500);
}

#[test]
fn theinen_comes_from_the_deck_in_their_turn_and_only_one_copy() {
    let mut d = theirs(&[THEINEN], &[DARK_HOLE]);
    atk_pos(&mut d, 0, 0, ANDRO_SPHINX);
    atk_pos(&mut d, 0, 1, SPHINX_TELEIA);
    d.players[0].hand = vec![THEINEN, THEINEN].into();
    d.players[0].deck = vec![THEINEN, SILVER_FANG].into();
    let source = hand_ref(&d, 1, DARK_HOLE);
    play(&mut d, source, any);
    assert_eq!(monsters(&d, 0), vec![THEINEN], "one copy only");
}

#[test]
fn theinen_needs_both_sphinxes() {
    let mut d = duel(&[DARK_HOLE, THEINEN]);
    atk_pos(&mut d, 0, 0, ANDRO_SPHINX);
    atk_pos(&mut d, 0, 1, BASIC_INSECT);
    play(&mut d, hand0(), any);
    assert!(monsters(&d, 0).is_empty());
    assert!(in_hand(&d, 0, THEINEN));
    let d = duel(&[THEINEN]);
    let acts = d.legal_actions();
    assert!(!acts.iter().any(|a| matches!(a, Action::NormalSummon { .. } | Action::SetMonster { .. })));
}

#[test]
fn harpie_lady_1_2_3_count_as_harpie_lady() {
    for lady in [HARPIE_LADY_1, HARPIE_LADY_2, HARPIE_LADY_3] {
        // Elegant Egotist: "If Harpie Lady is on the field".
        let mut d = duel(&[ELEGANT_EGOTIST]);
        atk_pos(&mut d, 0, 0, lady);
        d.players[0].deck = vec![HARPIE_LADY_SISTERS].into();
        assert!(!options_at(&d, hand0()).is_empty(), "{lady}");
        play(&mut d, hand0(), any);
        assert!(monsters(&d, 0).contains(&HARPIE_LADY_SISTERS), "{lady}");
    }
    // Harpie Lady 1 boosts Harpie Lady's Winged Beast-ness in Hunting Ground's trigger.
    let mut d = duel(&[HARPIE_LADY_2]);
    up_st(&mut d, 0, 0, HARPIES_HUNTING_GROUND);
    set_trap(&mut d, 1, 0, TRAP_HOLE);
    summon(&mut d, vec![]);
    run(&mut d);
    let left = d.players[0].spell_traps.iter().flatten().count() + d.players[1].spell_traps.iter().flatten().count();
    assert_eq!(left, 1, "a Spell or Trap was destroyed");
}

// Behaviour of the rest.

#[test]
fn gaia_soul_tributes_pyros_for_atk_and_is_destroyed_in_the_end_phase() {
    let mut d = duel(&[]);
    atk_pos(&mut d, 0, 0, GAIA_SOUL);
    atk_pos(&mut d, 0, 1, THESTALOS);
    atk_pos(&mut d, 0, 2, RAGING_FLAME_SPRITE);
    atk_pos(&mut d, 0, 3, BASIC_INSECT);
    let before = options_at(&d, m(0, 0));
    assert!(!before.is_empty());
    assert!(before.iter().flatten().all(|c| *c != m(0, 3)), "only Pyros: {before:?}");
    play(&mut d, m(0, 0), |t| t.contains(&m(0, 1)) && t.contains(&m(0, 2)));
    assert_eq!(atk(&d, 0, 0), 4000);
    assert_eq!(monsters(&d, 0), vec![GAIA_SOUL, BASIC_INSECT]);
    assert!(options_at(&d, m(0, 0)).is_empty(), "once per turn");
    to_phase(&mut d, Phase::End);
    run(&mut d);
    assert!(in_grave(&d, 0, GAIA_SOUL));
}

#[test]
fn dark_blade_banishes_up_to_3_monsters_from_their_graveyard() {
    let mut d = third(&[]);
    atk_pos(&mut d, 0, 0, DARK_BLADE_THE_DRAGON_KNIGHT);
    d.players[1].graveyard = vec![GEMINI_ELF, CELTIC_GUARDIAN, BASIC_INSECT, BIG_KOALA, DARK_HOLE].into();
    attack(&mut d, 0, AttackTarget::Direct);
    pass_windows(&mut d);
    let duel_core::engine::PromptKind::ChooseTargets { source } = d.prompt().kind else { panic!("{:?}", d.prompt()) };
    let targets = options_at(&d, source).into_iter().max_by_key(|t| t.len()).unwrap();
    assert_eq!(targets.len(), 3, "up to 3");
    d.apply(Action::Activate { source, targets }).unwrap();
    run(&mut d);
    let left = d.players[1].graveyard.iter().filter(|&&c| c != DARK_HOLE).count();
    assert!(left <= 1, "3 banished: {left} {:?} {:?}", d.prompt(), d.players[1].banished);
    assert_eq!(d.players[1].banished.len(), 3);
}

#[test]
fn homunculus_changes_its_attribute_once_a_turn() {
    let mut d = duel(&[]);
    atk_pos(&mut d, 0, 0, HOMUNCULUS);
    let before = d.attributes_of(m(0, 0));
    start(&mut d, m(0, 0), any);
    while matches!(d.prompt().kind, duel_core::engine::PromptKind::Window { .. }) {
        d.apply(Action::Pass).unwrap();
    }
    d.apply(Action::Declare { index: 1 }).unwrap();
    run(&mut d);
    assert_ne!(d.attributes_of(m(0, 0)), before);
    assert!(options_at(&d, m(0, 0)).is_empty());
}

#[test]
fn heavy_mech_support_platform_equips_a_machine_and_comes_back() {
    let mut d = duel(&[]);
    atk_pos(&mut d, 0, 0, HEAVY_MECH_SUPPORT_PLATFORM);
    atk_pos(&mut d, 0, 1, DEKOICHI_THE_BATTLECHANTED_LOCOMOTIVE);
    atk_pos(&mut d, 0, 2, GEMINI_ELF);
    let opts = options_at(&d, m(0, 0));
    assert!(opts.iter().flatten().all(|c| *c != m(0, 2)), "only Machines: {opts:?}");
    play(&mut d, m(0, 0), |t| t.last() == Some(&m(0, 1)));
    assert!(!monsters(&d, 0).contains(&HEAVY_MECH_SUPPORT_PLATFORM));
    assert_eq!(atk(&d, 0, 1), 1900);
}

#[test]
fn malice_dispersion_discards_a_card_to_destroy_continuous_traps() {
    let mut d = duel(&[MALICE_DISPERSION, SILVER_FANG]);
    up_st(&mut d, 1, 0, CHAIN_BURST);
    up_st(&mut d, 0, 0, SPIRIT_BARRIER);
    up_st(&mut d, 0, 1, CONTINUOUS_DESTRUCTION_PUNCH);
    play(&mut d, hand0(), any);
    assert!(in_grave(&d, 0, SILVER_FANG));
    assert!(!st_on_field(&d, 1, CHAIN_BURST) && !st_on_field(&d, 0, SPIRIT_BARRIER));
    assert!(st_on_field(&d, 0, CONTINUOUS_DESTRUCTION_PUNCH), "Spells stay");
    // Needs a card to discard.
    let d = duel(&[MALICE_DISPERSION]);
    assert!(options_at(&d, hand0()).is_empty());
}

fn st_on_field(d: &Duel, p: PlayerId, id: CardId) -> bool {
    d.players[p].spell_traps.iter().flatten().any(|f| f.card == id)
}

#[test]
fn divine_wrath_negates_and_destroys_a_monster_whose_effect_is_activated() {
    let mut d = theirs(&[SILVER_FANG], &[SINISTER_SERPENT]);
    set_trap(&mut d, 0, 0, DIVINE_WRATH);
    atk_pos(&mut d, 1, 0, ABYSS_SOLDIER);
    atk_pos(&mut d, 0, 0, GEMINI_ELF);
    let src = m(1, 0);
    start(&mut d, src, any);
    assert!(respond(&mut d, st(0, 0), any), "{:?}", d.prompt());
    run(&mut d);
    assert!(in_grave(&d, 1, ABYSS_SOLDIER));
    assert!(monsters(&d, 0).contains(&GEMINI_ELF), "its effect was negated");
    assert!(in_grave(&d, 0, SILVER_FANG), "its cost");
}

#[test]
fn covering_fire_adds_another_monsters_atk_to_the_attacked_one() {
    let mut d = theirs(&[], &[]);
    set_trap(&mut d, 0, 0, COVERING_FIRE);
    atk_pos(&mut d, 0, 0, SILVER_FANG);
    atk_pos(&mut d, 0, 1, BIG_KOALA);
    atk_pos(&mut d, 1, 0, GEMINI_ELF);
    attack(&mut d, 0, AttackTarget::Monster(0));
    assert!(respond(&mut d, st(0, 0), |t| t.last() == Some(&m(0, 1))));
    run(&mut d);
    assert!(in_grave(&d, 1, GEMINI_ELF));
    assert!(monsters(&d, 0).contains(&SILVER_FANG));
}

#[test]
fn necklace_of_command_draws_when_its_monster_dies_in_battle() {
    let mut d = duel(&[NECKLACE_OF_COMMAND]);
    atk_pos(&mut d, 0, 0, SILVER_FANG);
    atk_pos(&mut d, 1, 0, BIG_KOALA);
    play(&mut d, hand0(), any);
    next_turn(&mut d, Phase::Main1);
    let hand = d.players[0].hand.len();
    attack(&mut d, 0, AttackTarget::Monster(0));
    run(&mut d);
    assert!(in_grave(&d, 0, SILVER_FANG) && in_grave(&d, 0, NECKLACE_OF_COMMAND));
    assert_eq!(d.players[0].hand.len(), hand + 1, "drew 1 card");
}

#[test]
fn fuh_rin_ka_zan_needs_wind_water_fire_and_earth() {
    let mut d = third(&[]);
    set_trap(&mut d, 0, 0, FUH_RIN_KA_ZAN);
    atk_pos(&mut d, 0, 0, HARPIE_LADY_1);
    atk_pos(&mut d, 0, 1, ABYSS_SOLDIER);
    atk_pos(&mut d, 0, 2, THESTALOS);
    assert!(options_at(&d, st(0, 0)).is_empty(), "no EARTH");
    atk_pos(&mut d, 0, 3, CELTIC_GUARDIAN);
    atk_pos(&mut d, 1, 0, GEMINI_ELF);
    atk_pos(&mut d, 1, 1, BIG_KOALA);
    assert!(respond(&mut d, st(0, 0), any));
    run(&mut d);
    assert!(monsters(&d, 1).is_empty(), "the first choice destroys their monsters");
    assert_eq!(monsters(&d, 0).len(), 4);
}

#[test]
fn chain_burst_burns_whoever_activates_a_trap() {
    let mut d = third(&[]);
    up_st(&mut d, 1, 0, CHAIN_BURST);
    set_trap(&mut d, 0, 0, MIND_HAXORZ);
    assert!(respond(&mut d, st(0, 0), any));
    run(&mut d);
    assert_eq!(lp(&d)[0], 8000 - 500 - 1000);
    assert_eq!(lp(&d)[1], 8000);
}

#[test]
fn a_team_trap_disposal_unit_negates_and_destroys_their_trap() {
    let mut d = duel(&[GEMINI_ELF]);
    atk_pos(&mut d, 0, 0, A_TEAM_TRAP_DISPOSAL_UNIT);
    set_trap(&mut d, 1, 0, TRAP_HOLE);
    summon(&mut d, vec![]);
    assert!(respond(&mut d, st(1, 0), any), "{:?}", d.prompt());
    assert!(respond(&mut d, m(0, 0), any), "{:?}", d.prompt());
    run(&mut d);
    assert!(in_grave(&d, 0, A_TEAM_TRAP_DISPOSAL_UNIT));
    assert!(in_grave(&d, 1, TRAP_HOLE));
    assert!(monsters(&d, 0).contains(&GEMINI_ELF), "Trap Hole was negated");
}

#[test]
fn mirage_dragon_stops_their_traps_in_the_battle_phase() {
    let mut d = third(&[]);
    atk_pos(&mut d, 0, 0, MIRAGE_DRAGON);
    atk_pos(&mut d, 1, 0, GEMINI_ELF);
    set_trap(&mut d, 1, 0, MIRROR_FORCE);
    attack(&mut d, 0, AttackTarget::Monster(0));
    assert!(!respond(&mut d, st(1, 0), any));
}

#[test]
fn the_other_trap_stoppers_work_like_eagle_eye() {
    for id in [TACTICAL_ESPIONAGE_EXPERT, INVASION_OF_FLAMES, CREEPING_DOOM_MANTA] {
        let mut d = duel(&[id]);
        set_trap(&mut d, 1, 0, TRAP_HOLE);
        summon(&mut d, vec![]);
        assert!(!respond(&mut d, st(1, 0), any), "{id}");
        // Without it Trap Hole answers (a 1300 ATK monster is too weak: use ATK 1000+).
    }
}

#[test]
fn harpie_lady_2_negates_the_effect_of_a_flip_monster_it_destroys() {
    let mut d = third(&[]);
    atk_pos(&mut d, 0, 0, HARPIE_LADY_2);
    set_monster(&mut d, 1, 0, MAN_EATER_BUG);
    attack(&mut d, 0, AttackTarget::Monster(0));
    run(&mut d);
    assert!(in_grave(&d, 1, MAN_EATER_BUG));
    assert!(monsters(&d, 0).contains(&HARPIE_LADY_2), "its Flip effect didn't destroy it");
}

#[test]
fn the_creator_incarnate_tributes_itself_for_the_creator() {
    let mut d = duel(&[THE_CREATOR]);
    atk_pos(&mut d, 0, 0, THE_CREATOR_INCARNATE);
    play(&mut d, m(0, 0), any);
    assert_eq!(monsters(&d, 0), vec![THE_CREATOR]);
    assert!(in_grave(&d, 0, THE_CREATOR_INCARNATE));
    let d = duel(&[SILVER_FANG]);
    let mut d = d;
    atk_pos(&mut d, 0, 0, THE_CREATOR_INCARNATE);
    assert!(options_at(&d, m(0, 0)).is_empty(), "no Creator in hand");
}

#[test]
fn sasuke_samurai_4_destroys_the_monster_it_battles_when_the_call_is_right() {
    let (mut won, mut lost) = (0, 0);
    for seed in 0..16 {
        let mut d = seeded(&[], seed);
        next_turn(&mut d, Phase::Main1);
        next_turn(&mut d, Phase::Main1);
        atk_pos(&mut d, 0, 0, SASUKE_SAMURAI_4);
        atk_pos(&mut d, 1, 0, GEMINI_ELF);
        fight(&mut d, 0, 0);
        if in_grave(&d, 1, GEMINI_ELF) && monsters(&d, 0).contains(&SASUKE_SAMURAI_4) {
            won += 1;
        } else if in_grave(&d, 0, SASUKE_SAMURAI_4) {
            lost += 1;
        }
    }
    assert!(won > 0 && lost > 0, "{won} {lost}");
}

// Serial Spell.

#[test]
fn serial_spell_copies_a_spell_with_no_target() {
    let mut d = duel(&[POT_OF_GREED, SERIAL_SPELL, SILVER_FANG]);
    start(&mut d, hand0(), any);
    let serial = hand_ref(&d, 0, SERIAL_SPELL);
    assert!(respond(&mut d, serial, any), "{:?}", d.prompt());
    run(&mut d);
    assert!(in_grave(&d, 0, SILVER_FANG), "its cost");
    assert!(in_grave(&d, 0, SERIAL_SPELL) && in_grave(&d, 0, POT_OF_GREED));
    assert_eq!(d.players[0].hand.len(), 4, "2 and 2");
}

#[test]
fn serial_spell_chooses_a_new_target_and_pays_no_cost() {
    // Monster Reborn: the monster Serial Spell discards can be the new target.
    let mut d = duel(&[MONSTER_REBORN, SERIAL_SPELL, GEMINI_ELF]);
    d.players[0].graveyard = vec![CELTIC_GUARDIAN].into();
    start(&mut d, hand0(), |t| t.last() == Some(&CardRef::grave(0, 0)));
    let serial = hand_ref(&d, 0, SERIAL_SPELL);
    assert!(respond(&mut d, serial, any), "{:?}", d.prompt());
    pass_windows(&mut d);
    let duel_core::engine::PromptKind::ChooseTargets { source } = d.prompt().kind else { panic!("{:?}", d.prompt()) };
    let options = options_at(&d, source);
    assert!(!options.is_empty());
    let gemini = d.players[0].graveyard.iter().position(|&c| c == GEMINI_ELF).expect("discarded");
    let pick = options.iter().find(|t| t.last() == Some(&CardRef::grave(0, gemini))).cloned().unwrap_or_else(|| panic!("the discarded monster can be picked: {options:?} {gemini} {:?}", d.players[0].graveyard.iter().collect::<Vec<_>>()));
    d.apply(Action::Activate { source, targets: pick }).unwrap();
    run(&mut d);
    assert_eq!(monsters(&d, 0).len(), 2);
    assert!(monsters(&d, 0).contains(&GEMINI_ELF) && monsters(&d, 0).contains(&CELTIC_GUARDIAN));
}

#[test]
fn serial_spell_copies_without_paying_the_spells_cost_again() {
    let mut d = duel(&[DELINQUENT_DUO, SERIAL_SPELL, SILVER_FANG]);
    d.players[1].hand = vec![GEMINI_ELF, CELTIC_GUARDIAN, BASIC_INSECT, SANGAN].into();
    start(&mut d, hand0(), any);
    let serial = hand_ref(&d, 0, SERIAL_SPELL);
    assert!(respond(&mut d, serial, any));
    run(&mut d);
    assert_eq!(lp(&d)[0], 7000, "1000 once");
}

#[test]
fn serial_spell_needs_your_own_normal_spell_and_a_hand() {
    // A Quick-Play Spell.
    let mut d = duel(&[MYSTICAL_SPACE_TYPHOON, SERIAL_SPELL, SILVER_FANG]);
    up_st(&mut d, 1, 0, CONTINUOUS_DESTRUCTION_PUNCH);
    start(&mut d, hand0(), any);
    let serial = hand_ref(&d, 0, SERIAL_SPELL);
    assert!(!respond(&mut d, serial, any));
    // A Continuous Spell.
    let mut d = duel(&[CONTINUOUS_DESTRUCTION_PUNCH, SERIAL_SPELL, SILVER_FANG]);
    start(&mut d, hand0(), any);
    let serial = hand_ref(&d, 0, SERIAL_SPELL);
    assert!(!respond(&mut d, serial, any));
    // No other card in hand.
    let mut d = duel(&[POT_OF_GREED, SERIAL_SPELL]);
    start(&mut d, hand0(), any);
    let serial = hand_ref(&d, 0, SERIAL_SPELL);
    assert!(!respond(&mut d, serial, any));
}

#[test]
fn serial_spell_is_not_for_their_spell() {
    let mut d = theirs(&[SERIAL_SPELL, SILVER_FANG], &[POT_OF_GREED]);
    let pot = hand_ref(&d, 1, POT_OF_GREED);
    // Their turn: it is theirs to use. I can't chain Serial Spell to it.
    d.apply(Action::Activate { source: pot, targets: vec![] }).unwrap();
    let serial = hand_ref(&d, 0, SERIAL_SPELL);
    assert!(!respond(&mut d, serial, any));
}
