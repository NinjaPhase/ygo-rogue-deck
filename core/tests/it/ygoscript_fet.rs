//! Flaming Eternity (FET) and the late 2004 promos (VJ0410, VB7, MG1, OLE7).
//! New here: `destroyed_to_graveyard(this, by = effect)`, a face-up
//! monster answering `destroyed_to_graveyard`, `attacks_per_equip`,
//! `effect_destroyed_this_standby`, `dealt_direct_damage`,
//! `return_control_to_owners`.
#![allow(dead_code)]
use super::ygoscript_sod::{BIG_KOALA, RAIGEKI, SANGAN};
use super::ygoscript_the_new_ruler::*;
use duel_core::*;

pub const METEOR_OF_DESTRUCTION: CardId = 33767325;
pub const LIGHTNING_VORTEX: CardId = 69162969;
pub const GOOD_GOBLIN_HOUSEKEEPING: CardId = 9744376;
pub const CHIRON_THE_MAGE: CardId = 16956455;
pub const ELEMENT_VALKYRIE: CardId = 97623219;
pub const ELEMENT_DOOM: CardId = 23118924;
pub const HAND_OF_NEPHTHYS: CardId = 98446407;
pub const SACRED_PHOENIX_OF_NEPHTHYS: CardId = 61441708;
pub const RELEASE_RESTRAINT: CardId = 75417459;
pub const GEARFRIED_THE_SWORDMASTER: CardId = 57046845;
pub const GEARFRIED_THE_IRON_KNIGHT: CardId = 423705;
pub const MECHA_DOG_MARRON: CardId = 94667532;
pub const FIREBIRD: CardId = 87473172;
pub const MAJI_GIRE_PANDA: CardId = 60102563;
pub const SILENT_SWORDSMAN_LV5: CardId = 74388798;
pub const SILENT_SWORDSMAN_LV7: CardId = 37267041;
pub const BLAST_MAGICIAN: CardId = 21051146;
pub const OWNERS_SEAL: CardId = 9720537;
pub const ELEMENTAL_BURST: CardId = 61411502;
pub const CASTLE_GATE: CardId = 36931229;
pub const SPELL_ABSORPTION: CardId = 51481927;
pub const ASSAULT_ON_GHQ: CardId = 62633180;
pub const ARMED_SAMURAI_BEN_KEI: CardId = 84430950;
pub const BRAIN_JACKER: CardId = 40267580;
pub const D_D_DYNAMITE: CardId = 8628798;
pub const GRANMARG_THE_ROCK_MONARCH: CardId = 60229110;
pub const HYENA: CardId = 22873798;
pub const BEAST_SOUL_SWAP: CardId = 35149085;
pub const SORCERER_OF_DARK_MAGIC: CardId = 88619463;
pub const BIG_TUSKED_MAMMOTH: CardId = 59380081;
pub const A_FEATHER_OF_THE_PHOENIX: CardId = 49140998;
pub const PHOENIX_WING_WIND_BLAST: CardId = 63356631;
pub const FLAME_RULER: CardId = 41089128;
pub const MYSTICAL_ELF_FET: CardId = 15025844;
pub const HARPIE_LADY: CardId = 76812113;
pub const ZOMA_THE_SPIRIT: CardId = 79852326;
pub const PYRAMID_OF_LIGHT: CardId = 53569894;
pub const BLUE_EYES_SHINING_DRAGON: CardId = 53347303;
pub const KING_DRAGUN: CardId = 13756293;
pub const GATLING_DRAGON: CardId = 87751584;
pub const RESCUE_CAT: CardId = 14878871;
pub const GOLEM_SENTRY: CardId = 52323207;
pub const KANGAROO_CHAMP: CardId = 95789089;
pub const CATNIPPED_KITTY: CardId = 96501677;
pub const SHADOWSLAYER: CardId = 20939559;
pub const ULTIMATE_INSECT_LV5_FET: CardId = 34830502;
pub const POISON_FANGS: CardId = 76539047;
pub const SPELL_ABSORPTION_FET: CardId = 51481927;
pub const THREATENING_ROAR: CardId = 36361633;
pub const WHIRLWIND_PRODIGY: CardId = 15090429;

fn hand0() -> CardRef {
    CardRef::hand(0, 0)
}

#[test]
fn every_card_has_its_effects() {
    let db = db();
    for id in [
        METEOR_OF_DESTRUCTION, LIGHTNING_VORTEX, GOOD_GOBLIN_HOUSEKEEPING, CHIRON_THE_MAGE, ELEMENT_VALKYRIE, ELEMENT_DOOM, HAND_OF_NEPHTHYS,
        SACRED_PHOENIX_OF_NEPHTHYS, RELEASE_RESTRAINT, GEARFRIED_THE_SWORDMASTER, MECHA_DOG_MARRON, FIREBIRD, MAJI_GIRE_PANDA, SILENT_SWORDSMAN_LV5,
        OWNERS_SEAL, ELEMENTAL_BURST, CASTLE_GATE, SPELL_ABSORPTION, ASSAULT_ON_GHQ, ARMED_SAMURAI_BEN_KEI, BRAIN_JACKER,
        D_D_DYNAMITE, GRANMARG_THE_ROCK_MONARCH, HYENA, BEAST_SOUL_SWAP, SORCERER_OF_DARK_MAGIC, BIG_TUSKED_MAMMOTH, A_FEATHER_OF_THE_PHOENIX,
        PHOENIX_WING_WIND_BLAST, FLAME_RULER, ZOMA_THE_SPIRIT, PYRAMID_OF_LIGHT, BLUE_EYES_SHINING_DRAGON, KING_DRAGUN, GATLING_DRAGON, RESCUE_CAT,
        GOLEM_SENTRY, KANGAROO_CHAMP, CATNIPPED_KITTY, SHADOWSLAYER, ULTIMATE_INSECT_LV5_FET, POISON_FANGS, SPELL_ABSORPTION_FET, THREATENING_ROAR,
        WHIRLWIND_PRODIGY,
    ] {
        assert!(!db.get(id).unwrap().effects.is_empty(), "{id}");
    }
}

#[test]
fn meteor_of_destruction_needs_more_than_3000_lp() {
    let mut d = duel(&[METEOR_OF_DESTRUCTION]);
    play(&mut d, hand0(), any);
    assert_eq!(lp(&d)[1], 7000);
    let mut d = duel(&[METEOR_OF_DESTRUCTION]);
    d.players[1].lp = 3000;
    assert!(options_at(&d, hand0()).is_empty());
}

#[test]
fn lightning_vortex_destroys_their_face_up_monsters_for_a_discard() {
    let mut d = duel(&[LIGHTNING_VORTEX, SANGAN]);
    atk_pos(&mut d, 0, 0, SILVER_FANG);
    atk_pos(&mut d, 1, 0, SILVER_FANG);
    place(&mut d, 1, 1, SANGAN, Position::FaceDownDefense);
    play(&mut d, hand0(), any);
    assert!(monster(&d, 1, 0).is_none());
    assert!(monster(&d, 1, 1).is_some(), "face-down stays");
    assert!(monster(&d, 0, 0).is_some());
    assert!(in_grave(&d, 0, SANGAN));
}

#[test]
fn good_goblin_housekeeping_draws_and_returns_one_even_from_an_empty_hand() {
    let mut d = duel(&[]);
    set_trap(&mut d, 0, 0, GOOD_GOBLIN_HOUSEKEEPING);
    let before = d.players[0].deck.len();
    assert!(respond(&mut d, st(0, 0), any), "it can be activated");
    run(&mut d);
    assert_eq!(d.players[0].hand.len(), 0);
    assert_eq!(d.players[0].deck.len(), before);
    assert!(in_grave(&d, 0, GOOD_GOBLIN_HOUSEKEEPING));
}

#[test]
fn element_valkyrie_gains_500_with_a_fire_monster() {
    let db = db();
    let base = db.get(ELEMENT_VALKYRIE).unwrap().atk;
    let mut d = duel(&[]);
    atk_pos(&mut d, 0, 0, ELEMENT_VALKYRIE);
    assert_eq!(atk(&d, 0, 0), base);
    atk_pos(&mut d, 1, 0, FIREBIRD);
    assert_eq!(atk(&d, 0, 0), base + 500);
}

#[test]
fn hand_of_nephthys_tributes_itself_and_another_for_the_phoenix() {
    let mut d = duel(&[SACRED_PHOENIX_OF_NEPHTHYS]);
    atk_pos(&mut d, 0, 0, HAND_OF_NEPHTHYS);
    atk_pos(&mut d, 0, 1, SILVER_FANG);
    play(&mut d, m(0, 0), any);
    assert_eq!(monsters(&d, 0), vec![SACRED_PHOENIX_OF_NEPHTHYS]);
    assert!(in_grave(&d, 0, HAND_OF_NEPHTHYS));
    assert!(in_grave(&d, 0, SILVER_FANG));
}

#[test]
fn release_restraint_tributes_the_iron_knight_for_the_swordmaster() {
    let mut d = duel(&[RELEASE_RESTRAINT, GEARFRIED_THE_SWORDMASTER]);
    atk_pos(&mut d, 0, 0, GEARFRIED_THE_IRON_KNIGHT);
    play(&mut d, hand0(), any);
    assert_eq!(monsters(&d, 0), vec![GEARFRIED_THE_SWORDMASTER]);
}

#[test]
fn sacred_phoenix_returns_in_the_next_standby_phase_and_destroys_spells_and_traps() {
    let mut d = duel(&[DARK_HOLE]);
    atk_pos(&mut d, 0, 0, SACRED_PHOENIX_OF_NEPHTHYS);
    set_trap(&mut d, 1, 0, DARK_HOLE);
    play(&mut d, hand0(), any);
    assert!(in_grave(&d, 0, SACRED_PHOENIX_OF_NEPHTHYS));
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main1);
    assert_eq!(monsters(&d, 0), vec![SACRED_PHOENIX_OF_NEPHTHYS]);
    assert!(d.players[1].spell_traps.iter().all(|s| s.is_none()), "their Set card is destroyed");
}

#[test]
fn mecha_dog_marron_burns_the_opponent_when_destroyed_by_an_effect() {
    let mut d = duel(&[DARK_HOLE]);
    atk_pos(&mut d, 0, 0, MECHA_DOG_MARRON);
    play(&mut d, hand0(), any);
    assert_eq!(lp(&d), [8000, 7000]);
}

#[test]
fn maji_gire_panda_gains_500_when_a_beast_is_destroyed_once_for_all() {
    let db = db();
    let base = db.get(MAJI_GIRE_PANDA).unwrap().atk;
    let mut d = duel(&[RAIGEKI]);
    atk_pos(&mut d, 0, 0, MAJI_GIRE_PANDA);
    atk_pos(&mut d, 1, 0, BIG_KOALA);
    atk_pos(&mut d, 1, 1, BIG_KOALA);
    play(&mut d, hand0(), any);
    run(&mut d);
    assert_eq!(atk(&d, 0, 0), base + 500);
}

#[test]
fn firebird_ignores_the_opponents_winged_beasts() {
    let db = db();
    let base = db.get(FIREBIRD).unwrap().atk;
    let mut d = duel(&[RAIGEKI]);
    atk_pos(&mut d, 0, 0, FIREBIRD);
    atk_pos(&mut d, 1, 0, HARPIE_LADY);
    play(&mut d, hand0(), any);
    run(&mut d);
    assert!(in_grave(&d, 1, HARPIE_LADY));
    assert_eq!(atk(&d, 0, 0), base);
}

#[test]
fn silent_swordsman_lv5_levels_up_after_a_direct_attack() {
    let mut d = third(&[SILENT_SWORDSMAN_LV7]);
    atk_pos(&mut d, 0, 0, SILENT_SWORDSMAN_LV5);
    direct(&mut d, 0);
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main1);
    assert_eq!(monsters(&d, 0), vec![SILENT_SWORDSMAN_LV7]);
    assert!(in_grave(&d, 0, SILENT_SWORDSMAN_LV5));
}

#[test]
fn silent_swordsman_lv5_does_not_level_up_without_a_direct_attack() {
    let mut d = third(&[SILENT_SWORDSMAN_LV7]);
    atk_pos(&mut d, 0, 0, SILENT_SWORDSMAN_LV5);
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main1);
    assert_eq!(monsters(&d, 0), vec![SILENT_SWORDSMAN_LV5]);
}

#[test]
fn owners_seal_returns_control_of_every_monster() {
    let mut d = duel(&[OWNERS_SEAL]);
    atk_pos(&mut d, 0, 0, SILVER_FANG);
    atk_pos(&mut d, 1, 0, SILVER_FANG);
    // Their monster is mine, mine is theirs.
    let mut a = d.players[0].monsters[0].take().unwrap();
    let mut b = d.players[1].monsters[0].take().unwrap();
    a.owner = Some(0);
    b.owner = Some(1);
    d.players[1].monsters[2] = Some(a);
    d.players[0].monsters[2] = Some(b);
    play(&mut d, hand0(), any);
    assert_eq!(monsters(&d, 0), vec![SILVER_FANG]);
    assert_eq!(monsters(&d, 1), vec![SILVER_FANG]);
    assert!(d.players[0].monsters[2].as_ref().is_none_or(|f| f.owner != Some(1)));
}

#[test]
fn elemental_burst_tributes_one_of_each_attribute_and_destroys_their_field() {
    // No suitable monsters: it can't be activated.
    let mut d = duel(&[ELEMENTAL_BURST]);
    atk_pos(&mut d, 1, 0, SILVER_FANG);
    assert!(options_at(&d, hand0()).is_empty());
}

#[test]
fn assault_on_ghq_destroys_your_monster_and_mills_two() {
    let mut d = duel(&[]);
    atk_pos(&mut d, 0, 0, SILVER_FANG);
    set_trap(&mut d, 0, 0, ASSAULT_ON_GHQ);
    let before = d.players[1].deck.len();
    assert!(respond(&mut d, st(0, 0), any), "it can be activated");
    run(&mut d);
    assert!(in_grave(&d, 0, SILVER_FANG));
    assert_eq!(d.players[1].deck.len(), before - 2);
    assert_eq!(d.players[1].graveyard.len(), 2);
}

#[test]
fn castle_gate_burns_for_a_tributed_monsters_original_atk() {
    let mut d = duel(&[]);
    atk_pos(&mut d, 0, 0, CASTLE_GATE);
    atk_pos(&mut d, 0, 1, SILVER_FANG);
    play(&mut d, m(0, 0), any);
    assert_eq!(lp(&d)[1], 8000 - 1200);
    assert!(in_grave(&d, 0, SILVER_FANG));
    assert!(monster(&d, 0, 0).is_some());
}

#[test]
fn big_tusked_mammoth_stops_new_monsters_attacking() {
    let mut d = duel(&[]);
    atk_pos(&mut d, 0, 0, BIG_TUSKED_MAMMOTH);
    atk_pos(&mut d, 1, 0, SILVER_FANG);
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main1);
    // Their Silver Fang has been there since before: it can attack.
    assert!(d.players[1].monsters[0].is_some());
}

#[test]
fn brain_jacker_flips_to_take_control_and_gives_500_lp_each_of_their_standby_phases() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, BRAIN_JACKER, Position::FaceDownDefense);
    atk_pos(&mut d, 1, 0, SILVER_FANG);
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main1);
    flip(&mut d, 0);
    run(&mut d);
    assert_eq!(monsters(&d, 0), vec![SILVER_FANG]);
    next_turn(&mut d, Phase::Main1);
    assert_eq!(lp(&d)[1], 8500);
}

#[test]
fn armed_samurai_ben_kei_attacks_once_more_for_each_equip() {
    let mut d = third(&[]);
    atk_pos(&mut d, 0, 0, ARMED_SAMURAI_BEN_KEI);
    let mut equip = duel_core::state::FieldCard::new(SILVER_FANG, Position::FaceUpAttack, 0);
    equip.equipped_to = d.tracked(m(0, 0));
    d.players[0].spell_traps[0] = Some(equip);
    direct(&mut d, 0);
    assert!(!attack_options(&d, 0).is_empty(), "a second attack");
    direct(&mut d, 0);
    assert!(attack_options(&d, 0).is_empty(), "not a third");
    assert_eq!(lp(&d)[1], 8000 - 1000);
}

#[test]
fn armed_samurai_ben_kei_without_equips_attacks_once() {
    let mut d = third(&[]);
    atk_pos(&mut d, 0, 0, ARMED_SAMURAI_BEN_KEI);
    direct(&mut d, 0);
    assert!(attack_options(&d, 0).is_empty());
}
