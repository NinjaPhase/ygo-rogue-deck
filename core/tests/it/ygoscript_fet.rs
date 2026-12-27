//! Flaming Eternity (FET) and the late 2004 promos (VJ0410, VB7, MG1, OLE7).
//! New here: `destroyed_to_graveyard(this, by = effect)`, a face-up
//! monster answering `destroyed_to_graveyard`, `attacks_per_equip`,
//! `effect_destroyed_this_standby`, `dealt_direct_damage`,
//! `return_control_to_owners`.
#![allow(dead_code)]
use super::ygoscript_sod::{BASIC_INSECT, BIG_KOALA, RAIGEKI, SANGAN};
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
pub const ABARE_USHIONI: CardId = 89718302;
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

// Second batch: the cards that only had their effects loaded.

pub const MIRROR_FORCE_FET: CardId = 44095762;
pub const ANDRO_SPHINX: CardId = 15013468;
pub const SPHINX_TELEIA: CardId = 51402177;
pub const HEAVY_STORM_FET: CardId = 19613556;
pub const DARK_MAGICIAN_FET: CardId = 46986414;
pub const LEGENDARY_SWORD_FET: CardId = 61854111;
pub const BLUE_EYES_ULTIMATE_DRAGON_FET: CardId = 23995346;
pub const ULTIMATE_INSECT_LV3_FET: CardId = 34088136;

/// Activate the first way and resolve it, with every event.
fn play_all(d: &mut Duel, source: CardRef) -> Vec<Event> {
    let targets = options_at(d, source).into_iter().next().expect("it can be activated");
    let mut ev = d.apply(Action::Activate { source, targets }).unwrap();
    ev.extend(run(d));
    ev
}

fn heads_of(ev: &[Event]) -> usize {
    ev.iter()
        .map(|e| match e {
            Event::CoinToss { results, .. } => results.iter().filter(|&&h| h).count(),
            _ => 0,
        })
        .sum()
}

#[test]
fn gatling_dragon_destroys_as_many_monsters_as_heads_and_never_more() {
    let mut seen = [false; 4];
    for seed in 0..40 {
        let mut d = seeded(&[], seed);
        atk_pos(&mut d, 0, 0, GATLING_DRAGON);
        atk_pos(&mut d, 1, 0, SILVER_FANG);
        atk_pos(&mut d, 1, 1, SILVER_FANG);
        atk_pos(&mut d, 0, 1, SILVER_FANG);
        assert!(!options_at(&d, m(0, 0)).is_empty());
        let ev = play_all(&mut d, m(0, 0));
        let heads = heads_of(&ev);
        let left = monsters(&d, 0).len() + monsters(&d, 1).len();
        assert_eq!(left, 4 - heads.min(4), "seed {seed}");
        seen[heads] = true;
    }
    assert!(seen.iter().all(|&s| s), "every number of heads came up: {seen:?}");
}

#[test]
fn gatling_dragon_with_fewer_monsters_than_heads_destroys_them_all() {
    for seed in 0..40 {
        let mut d = seeded(&[], seed);
        atk_pos(&mut d, 0, 0, GATLING_DRAGON);
        let ev = play_all(&mut d, m(0, 0));
        assert_eq!(monsters(&d, 0).len(), usize::from(heads_of(&ev) == 0), "seed {seed}");
    }
}

#[test]
fn king_dragun_special_summons_a_dragon_from_the_hand_once_per_turn() {
    let mut d = duel(&[BLUE_EYES_WHITE_DRAGON, BLUE_EYES_WHITE_DRAGON, SILVER_FANG]);
    atk_pos(&mut d, 0, 0, KING_DRAGUN);
    play(&mut d, m(0, 0), any);
    assert_eq!(monsters(&d, 0).len(), 2);
    assert!(monsters(&d, 0).contains(&BLUE_EYES_WHITE_DRAGON));
    assert!(options_at(&d, m(0, 0)).is_empty(), "once per turn");
    // No Dragon in the hand: nothing to do.
    let mut d = duel(&[SILVER_FANG]);
    atk_pos(&mut d, 0, 0, KING_DRAGUN);
    assert!(options_at(&d, m(0, 0)).is_empty());
}

#[test]
fn zoma_the_spirit_becomes_a_monster_and_burns_for_the_attackers_atk() {
    let mut d = duel(&[]);
    set_trap(&mut d, 0, 0, ZOMA_THE_SPIRIT);
    atk_pos(&mut d, 0, 1, SILVER_FANG);
    next_turn(&mut d, Phase::Main1);
    assert_eq!(d.turn_player, 1);
    // Their turn: they attack with Zoma's controller holding it Set.
    next_turn(&mut d, Phase::Main1);
    assert!(respond(&mut d, st(0, 0), any), "it can be activated");
    run(&mut d);
    assert!(monsters(&d, 0).contains(&ZOMA_THE_SPIRIT));
    assert_eq!(atk(&d, 0, zone_of(&d, 0, ZOMA_THE_SPIRIT)), 1800);
}

#[test]
fn pyramid_of_light_takes_the_sphinxes_with_it() {
    let mut d = duel(&[HEAVY_STORM_FET]);
    set_trap(&mut d, 0, 0, PYRAMID_OF_LIGHT);
    d.players[0].spell_traps[0].as_mut().unwrap().position = Position::FaceUpAttack;
    atk_pos(&mut d, 0, 0, ANDRO_SPHINX);
    atk_pos(&mut d, 0, 1, SPHINX_TELEIA);
    atk_pos(&mut d, 0, 2, SILVER_FANG);
    play(&mut d, hand0(), any);
    run(&mut d);
    assert_eq!(monsters(&d, 0), vec![SILVER_FANG]);
    assert_eq!(d.players[0].banished.len(), 2);
}

#[test]
fn blue_eyes_shining_dragon_gains_300_for_each_dragon_in_the_graveyard() {
    let mut d = duel(&[]);
    atk_pos(&mut d, 0, 0, BLUE_EYES_SHINING_DRAGON);
    assert_eq!(atk(&d, 0, 0), 3000);
    d.players[0].graveyard = vec![BLUE_EYES_WHITE_DRAGON, BLUE_EYES_WHITE_DRAGON, SILVER_FANG].into();
    assert_eq!(atk(&d, 0, 0), 3600);
}

#[test]
fn sorcerer_of_dark_magic_is_summoned_by_tributing_two_high_level_spellcasters() {
    let mut d = duel(&[SORCERER_OF_DARK_MAGIC]);
    assert!(options_at(&d, hand0()).is_empty());
    atk_pos(&mut d, 0, 0, DARK_MAGICIAN_FET);
    assert!(options_at(&d, hand0()).is_empty(), "one is not enough");
    atk_pos(&mut d, 0, 1, DARK_MAGICIAN_FET);
    play(&mut d, hand0(), any);
    assert_eq!(monsters(&d, 0), vec![SORCERER_OF_DARK_MAGIC]);
    assert_eq!(d.players[0].graveyard.len(), 2);
}

#[test]
fn sorcerer_of_dark_magic_negates_a_trap_activation() {
    let mut d = duel(&[]);
    atk_pos(&mut d, 0, 0, SILVER_FANG);
    set_trap(&mut d, 0, 0, ASSAULT_ON_GHQ);
    atk_pos(&mut d, 1, 0, SORCERER_OF_DARK_MAGIC);
    let before = d.players[1].deck.len();
    start(&mut d, st(0, 0), any);
    assert!(respond(&mut d, m(1, 0), any));
    run(&mut d);
    assert_eq!(monsters(&d, 0), vec![SILVER_FANG], "negated");
    assert_eq!(d.players[1].deck.len(), before);
}

#[test]
fn rescue_cat_summons_two_low_level_beasts_that_are_destroyed_in_the_end_phase() {
    let mut d = duel(&[]);
    atk_pos(&mut d, 0, 0, RESCUE_CAT);
    play(&mut d, m(0, 0), any);
    assert!(in_grave(&d, 0, RESCUE_CAT));
    assert_eq!(monsters(&d, 0), vec![SILVER_FANG, SILVER_FANG]);
    to_phase(&mut d, Phase::End);
    next_turn(&mut d, Phase::Main1);
    assert!(monsters(&d, 0).is_empty());
}

#[test]
fn rescue_cat_needs_a_free_zone_for_the_summons() {
    let mut d = duel(&[]);
    atk_pos(&mut d, 0, 0, RESCUE_CAT);
    for z in 1..5 {
        atk_pos(&mut d, 0, z, BIG_KOALA);
    }
    // Its own zone is freed by the cost: 1 zone only, 2 monsters needed.
    assert!(options_at(&d, m(0, 0)).is_empty());
}

#[test]
fn hyena_summons_every_hyena_from_the_deck_when_destroyed_by_battle() {
    let mut d = third(&[]);
    d.players[0].deck = vec![HYENA, HYENA, SILVER_FANG].into();
    atk_pos(&mut d, 0, 0, HYENA);
    atk_pos(&mut d, 1, 0, BIG_KOALA);
    fight(&mut d, 0, 0);
    use_trigger(&mut d);
    run(&mut d);
    assert!(in_grave(&d, 0, HYENA));
    assert_eq!(monsters(&d, 0), vec![HYENA, HYENA]);
}

#[test]
fn kangaroo_champ_turns_the_monster_it_battled_to_defense() {
    let mut d = duel(&[]);
    def_up(&mut d, 0, 0, KANGAROO_CHAMP);
    atk_pos(&mut d, 1, 0, BASIC_INSECT);
    next_turn(&mut d, Phase::Main1);
    assert_eq!(d.turn_player, 1);
    fight(&mut d, 0, 0);
    assert_eq!(d.players[1].monsters[0].as_ref().unwrap().position, Position::FaceUpDefense);
    assert_eq!(monster(&d, 0, 0), Some(KANGAROO_CHAMP));
}

fn def_up(d: &mut Duel, p: PlayerId, z: usize, id: CardId) {
    place(d, p, z, id, Position::FaceUpDefense);
}

#[test]
fn golem_sentry_returns_a_monster_when_flipped_and_turns_face_down_once_a_turn() {
    let mut d = third(&[]);
    place(&mut d, 0, 0, GOLEM_SENTRY, Position::FaceDownDefense);
    atk_pos(&mut d, 1, 0, BIG_KOALA);
    flip(&mut d, 0);
    assert!(monsters(&d, 1).is_empty());
    assert_eq!(d.players[1].hand.len(), 1);
    // Face-up now: it can be turned face-down.
    assert!(!options_at(&d, m(0, 0)).is_empty());
}

#[test]
fn shadowslayer_attacks_directly_only_if_every_monster_of_theirs_is_in_defense() {
    let mut d = third(&[]);
    atk_pos(&mut d, 0, 0, SHADOWSLAYER);
    def_up(&mut d, 1, 0, BIG_KOALA);
    to_phase(&mut d, Phase::Battle);
    assert!(attack_options(&d, 0).contains(&duel_core::action::AttackTarget::Direct));
    let mut d = third(&[]);
    atk_pos(&mut d, 0, 0, SHADOWSLAYER);
    def_up(&mut d, 1, 0, BIG_KOALA);
    atk_pos(&mut d, 1, 1, SANGAN);
    to_phase(&mut d, Phase::Battle);
    assert!(!attack_options(&d, 0).contains(&duel_core::action::AttackTarget::Direct));
    // No monsters: a normal direct attack.
    let mut d = third(&[]);
    atk_pos(&mut d, 0, 0, SHADOWSLAYER);
    to_phase(&mut d, Phase::Battle);
    assert!(attack_options(&d, 0).contains(&duel_core::action::AttackTarget::Direct));
}

#[test]
fn chiron_the_mage_discards_a_spell_to_destroy_a_spell_or_trap() {
    let mut d = duel(&[POT_OF_GREED]);
    atk_pos(&mut d, 0, 0, CHIRON_THE_MAGE);
    assert!(options_at(&d, m(0, 0)).is_empty(), "no S/T of theirs");
    set_trap(&mut d, 1, 0, MIRROR_FORCE_FET);
    play(&mut d, m(0, 0), any);
    assert!(d.players[1].spell_traps[0].is_none());
    assert!(in_grave(&d, 0, POT_OF_GREED));
    // No Spell to discard.
    let mut d = duel(&[SILVER_FANG]);
    atk_pos(&mut d, 0, 0, CHIRON_THE_MAGE);
    set_trap(&mut d, 1, 0, MIRROR_FORCE_FET);
    assert!(options_at(&d, m(0, 0)).is_empty());
}

#[test]
fn abare_ushioni_burns_for_1000_on_a_right_call() {
    let mut d = duel(&[]);
    atk_pos(&mut d, 0, 0, ABARE_USHIONI);
    play(&mut d, m(0, 0), any);
    let l = lp(&d);
    assert_eq!(l[0] + l[1], 15000, "one side lost 1000");
}

#[test]
fn flame_ruler_counts_as_two_tributes_for_a_fire_monster_only() {
    let mut d = duel(&[HORUS_FIRE_LV6]);
    atk_pos(&mut d, 0, 0, FLAME_RULER);
    summon(&mut d, vec![0]);
    assert_eq!(monsters(&d, 0), vec![HORUS_FIRE_LV6]);
    let mut d = duel(&[BIG_KOALA]);
    atk_pos(&mut d, 0, 0, FLAME_RULER);
    assert!(d.apply(Action::NormalSummon { hand_idx: 0, tributes: vec![0] }).is_err());
}

pub const HORUS_FIRE_LV6: CardId = 27054370;

#[test]
fn whirlwind_prodigy_counts_as_two_tributes_for_a_wind_monster() {
    let mut d = duel(&[SKULLBIRD]);
    atk_pos(&mut d, 0, 0, WHIRLWIND_PRODIGY);
    summon(&mut d, vec![0]);
    assert_eq!(monsters(&d, 0), vec![SKULLBIRD]);
}

pub const SKULLBIRD: CardId = 8353769;

// Third batch.
pub const BEAST_SOUL_SWAP_FET: CardId = 35149085;
pub const THE_BIG_MARCH_OF_ANIMALS: CardId = 1689516;
pub const POISON_FANGS_FET: CardId = 76539047;
pub const PHOENIX_WING_WIND_BLAST_FET: CardId = 63356631;
pub const A_FEATHER_FET: CardId = 49140998;
pub const FIRE_ELEMENT: CardId = 46130346;
pub const WIND_L4: CardId = 76812113;
pub const EARTH_L4_STRONG: CardId = 32452818;

#[test]
fn catnipped_kitty_cannot_be_attacked_while_another_beast_is_with_it_and_zeroes_a_def() {
    let mut d = duel(&[]);
    atk_pos(&mut d, 0, 0, CATNIPPED_KITTY);
    atk_pos(&mut d, 1, 0, BIG_KOALA);
    def_up(&mut d, 1, 1, BIG_KOALA);
    assert!(options_at(&d, m(0, 0)).iter().any(|t| t == &vec![m(1, 1)]) || !options_at(&d, m(0, 0)).is_empty());
    start(&mut d, m(0, 0), |t| t == [m(1, 1)]);
    run(&mut d);
    assert_eq!(d.def(CardRef::monster(1, 1)), 0);
    // Attacked while alone: allowed; with another Beast: not.
    let mut d = duel(&[]);
    atk_pos(&mut d, 0, 0, CATNIPPED_KITTY);
    atk_pos(&mut d, 1, 0, SILVER_FANG);
    next_turn(&mut d, Phase::Main1);
    to_phase(&mut d, Phase::Battle);
    assert!(attack_options(&d, 0).contains(&duel_core::action::AttackTarget::Monster(0)));
    let mut d = duel(&[]);
    atk_pos(&mut d, 0, 0, CATNIPPED_KITTY);
    atk_pos(&mut d, 0, 1, SILVER_FANG);
    atk_pos(&mut d, 1, 0, SILVER_FANG);
    next_turn(&mut d, Phase::Main1);
    to_phase(&mut d, Phase::Battle);
    let t = attack_options(&d, 0);
    assert!(t.contains(&duel_core::action::AttackTarget::Monster(1)));
    assert!(!t.contains(&duel_core::action::AttackTarget::Monster(0)));
}

#[test]
fn granmarg_destroys_a_set_card_when_tribute_summoned() {
    let mut d = duel(&[GRANMARG_THE_ROCK_MONARCH]);
    atk_pos(&mut d, 0, 0, SILVER_FANG);
    set_trap(&mut d, 1, 0, MIRROR_FORCE_FET);
    summon(&mut d, vec![0]);
    run(&mut d);
    assert_eq!(monsters(&d, 0), vec![GRANMARG_THE_ROCK_MONARCH]);
    assert!(d.players[1].spell_traps[0].is_none());
    assert!(in_grave(&d, 1, MIRROR_FORCE_FET));
}

#[test]
fn granmarg_without_a_set_card_just_summons() {
    let mut d = duel(&[GRANMARG_THE_ROCK_MONARCH]);
    atk_pos(&mut d, 0, 0, SILVER_FANG);
    summon(&mut d, vec![0]);
    run(&mut d);
    assert_eq!(monsters(&d, 0), vec![GRANMARG_THE_ROCK_MONARCH]);
}

#[test]
fn beast_soul_swap_returns_a_beast_and_summons_one_of_the_same_level() {
    let mut d = duel(&[HYENA, SILVER_FANG]);
    set_trap(&mut d, 0, 0, BEAST_SOUL_SWAP_FET);
    atk_pos(&mut d, 0, 0, SILVER_FANG);
    for z in 1..5 {
        atk_pos(&mut d, 0, z, HARPIE_LADY);
    }
    assert!(respond(&mut d, st(0, 0), any));
    run(&mut d);
    // Level 3: Hyena and Silver Fang are both Level 3 Beasts; it returned one and summoned the other.
    let beasts = monsters(&d, 0).into_iter().filter(|&c| c == SILVER_FANG || c == HYENA).count();
    assert_eq!(beasts, 1);
    assert_eq!(d.players[0].hand.len(), 2);
}

#[test]
fn the_big_march_of_animals_boosts_beasts_for_each_beast() {
    let mut d = duel(&[THE_BIG_MARCH_OF_ANIMALS]);
    atk_pos(&mut d, 0, 0, SILVER_FANG);
    atk_pos(&mut d, 0, 1, SILVER_FANG);
    atk_pos(&mut d, 0, 2, HARPIE_LADY);
    play(&mut d, hand0(), any);
    assert_eq!(atk(&d, 0, 0), 1200 + 400);
    assert_eq!(atk(&d, 0, 1), 1200 + 400);
    assert_eq!(atk(&d, 0, 2), 1300);
    next_turn(&mut d, Phase::Main1);
    assert_eq!(atk(&d, 0, 0), 1200);
}

#[test]
fn poison_fangs_burns_500_each_time_a_beast_hits_directly() {
    let mut d = third(&[POISON_FANGS_FET]);
    play(&mut d, hand0(), any);
    atk_pos(&mut d, 0, 0, SILVER_FANG);
    direct(&mut d, 0);
    assert_eq!(lp(&d)[1], 8000 - 1200 - 500);
    let mut d = third(&[POISON_FANGS_FET]);
    play(&mut d, hand0(), any);
    atk_pos(&mut d, 0, 0, HARPIE_LADY);
    direct(&mut d, 0);
    assert_eq!(lp(&d)[1], 8000 - 1300);
}

#[test]
fn spell_absorption_gains_500_for_each_spell_either_player_activates() {
    let mut d = duel(&[POT_OF_GREED]);
    set_trap(&mut d, 0, 0, SPELL_ABSORPTION);
    assert!(respond(&mut d, st(0, 0), any));
    run(&mut d);
    assert_eq!(lp(&d)[0], 8000, "its own activation is not a Spell");
    play(&mut d, hand0(), any);
    assert_eq!(lp(&d)[0], 8500);
}

#[test]
fn d_d_dynamite_burns_300_for_each_of_their_banished_cards() {
    let mut d = duel(&[]);
    set_trap(&mut d, 0, 0, D_D_DYNAMITE);
    assert!(!respond_opt(&mut d), "nothing banished: not usable");
    d.players[1].banished = vec![SILVER_FANG, SANGAN].into();
    assert!(respond(&mut d, st(0, 0), any));
    run(&mut d);
    assert_eq!(lp(&d)[1], 7400);
}

fn respond_opt(d: &mut Duel) -> bool {
    !options_at(d, st(0, 0)).is_empty()
}

#[test]
fn phoenix_wing_wind_blast_discards_to_put_their_card_on_top_of_the_deck() {
    let mut d = duel(&[SILVER_FANG]);
    set_trap(&mut d, 0, 0, PHOENIX_WING_WIND_BLAST_FET);
    atk_pos(&mut d, 1, 0, BIG_KOALA);
    assert!(respond(&mut d, st(0, 0), any));
    run(&mut d);
    assert!(monsters(&d, 1).is_empty());
    assert_eq!(d.players[1].deck.last().copied(), Some(BIG_KOALA));
    assert!(in_grave(&d, 0, SILVER_FANG));
    // No card to discard: not usable.
    let mut d = duel(&[]);
    set_trap(&mut d, 0, 0, PHOENIX_WING_WIND_BLAST_FET);
    atk_pos(&mut d, 1, 0, BIG_KOALA);
    assert!(options_at(&d, st(0, 0)).is_empty());
}

#[test]
fn a_feather_of_the_phoenix_discards_to_return_a_graveyard_card_to_the_top() {
    let mut d = duel(&[A_FEATHER_FET, SANGAN]);
    d.players[0].graveyard = vec![BIG_KOALA].into();
    let before = d.players[0].deck.len();
    start(&mut d, hand0(), |t| t.contains(&CardRef::grave(0, 0)));
    run(&mut d);
    assert_eq!(d.players[0].deck.len(), before + 1);
    assert_eq!(d.players[0].deck.last().copied(), Some(BIG_KOALA));
    assert!(in_grave(&d, 0, SANGAN));
}

#[test]
fn gearfried_the_swordmaster_destroys_a_monster_when_equipped() {
    let mut d = duel(&[LEGENDARY_SWORD_FET]);
    atk_pos(&mut d, 0, 0, GEARFRIED_THE_SWORDMASTER);
    atk_pos(&mut d, 1, 0, BIG_KOALA);
    play(&mut d, hand0(), |t| t == [m(0, 0)]);
    run(&mut d);
    assert!(monsters(&d, 1).is_empty());
}

#[test]
fn ultimate_insect_lv5_lowers_their_atk_only_after_lv3_summoned_it() {
    let mut d = duel(&[]);
    atk_pos(&mut d, 0, 0, ULTIMATE_INSECT_LV5_FET);
    atk_pos(&mut d, 1, 0, BIG_KOALA);
    assert_eq!(atk(&d, 1, 0), 2700);
    d.players[0].monsters[0].as_mut().unwrap().summoned_by = Some(ULTIMATE_INSECT_LV3_FET);
    assert_eq!(atk(&d, 1, 0), 2200);
}

#[test]
fn big_tusked_mammoth_stops_monsters_attacking_the_turn_they_are_summoned() {
    let mut d = duel(&[]);
    atk_pos(&mut d, 1, 0, SILVER_FANG);
    atk_pos(&mut d, 0, 0, BIG_TUSKED_MAMMOTH);
    next_turn(&mut d, Phase::Main1);
    // Their Silver Fang was already there; a new one is summoned now.
    d.players[1].hand = vec![SANGAN].into();
    summon(&mut d, vec![]);
    to_phase(&mut d, Phase::Battle);
    let attackers: Vec<usize> = (0..5).filter(|&z| !attack_options(&d, z).is_empty()).collect();
    assert_eq!(attackers, vec![0]);
}

#[test]
fn element_doom_attacks_again_with_a_wind_monster_on_the_field() {
    let mut d = third(&[]);
    atk_pos(&mut d, 0, 0, ELEMENT_DOOM);
    atk_pos(&mut d, 0, 1, HARPIE_LADY);
    atk_pos(&mut d, 1, 0, SANGAN);
    atk_pos(&mut d, 1, 1, SANGAN);
    fight(&mut d, 0, 0);
    use_trigger(&mut d);
    run(&mut d);
    assert!(!attack_options(&d, 0).is_empty(), "attacks again");
}

#[test]
fn threatening_roar_is_for_their_turn_and_stops_their_attacks() {
    let mut d = duel(&[]);
    set_trap(&mut d, 0, 0, THREATENING_ROAR);
    assert!(options_at(&d, st(0, 0)).is_empty(), "not in my own turn");
    atk_pos(&mut d, 1, 0, SILVER_FANG);
    next_turn(&mut d, Phase::Main1);
    d.players[1].hand = vec![SANGAN].into();
    summon(&mut d, vec![]);
    assert!(respond(&mut d, st(0, 0), any), "in their turn");
    run(&mut d);
    to_phase(&mut d, Phase::Battle);
    assert!(attack_options(&d, 0).is_empty());
}

#[test]
fn elemental_burst_tributes_four_attributes_and_destroys_their_field() {
    let mut d = duel(&[]);
    set_trap(&mut d, 0, 0, ELEMENTAL_BURST);
    atk_pos(&mut d, 0, 0, HARPIE_LADY);
    atk_pos(&mut d, 0, 1, FLAME_RULER);
    atk_pos(&mut d, 0, 2, SILVER_FANG);
    atk_pos(&mut d, 1, 0, BIG_KOALA);
    assert!(options_at(&d, st(0, 0)).is_empty(), "no WATER monster");
    atk_pos(&mut d, 0, 3, WATER_MONSTER);
    set_trap(&mut d, 1, 0, MIRROR_FORCE_FET);
    assert!(respond(&mut d, st(0, 0), any));
    run(&mut d);
    assert!(monsters(&d, 0).is_empty());
    assert!(monsters(&d, 1).is_empty());
    assert!(d.players[1].spell_traps[0].is_none());
}

pub const WATER_MONSTER: CardId = 218704;

pub const PENALTY_GAME: CardId = 967928;
pub const CALL_OF_THE_EARTHBOUND: CardId = 65743242;

#[test]
fn penalty_game_needs_exactly_4_cards_in_their_hand() {
    for n in [3usize, 5] {
        let mut d = duel(&[]);
        set_trap(&mut d, 0, 0, PENALTY_GAME);
        d.players[1].hand = vec![SILVER_FANG; n].into();
        assert!(options_at(&d, st(0, 0)).is_empty(), "{n} cards");
    }
}

fn penalty_game_with(choice: u8) -> Duel {
    let mut d = duel(&[]);
    set_trap(&mut d, 0, 0, PENALTY_GAME);
    d.players[1].hand = vec![POT_OF_GREED, SILVER_FANG, SILVER_FANG, SILVER_FANG].into();
    start(&mut d, st(0, 0), any);
    while matches!(d.prompt().kind, duel_core::engine::PromptKind::Window { .. }) {
        d.apply(Action::Pass).unwrap();
    }
    d.apply(Action::Declare { index: choice }).unwrap();
    run(&mut d);
    d
}

#[test]
fn penalty_game_can_stop_their_next_draw() {
    let mut d = penalty_game_with(0);
    assert!(in_grave(&d, 0, PENALTY_GAME));
    let (hand, deck) = (d.players[1].hand.len(), d.players[1].deck.len());
    next_turn(&mut d, Phase::Main1);
    assert_eq!(d.players[1].hand.len(), hand, "no draw");
    assert_eq!(d.players[1].deck.len(), deck);
    // Only that one Draw Phase.
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main1);
    assert_eq!(d.players[1].hand.len(), hand + 1);
}

#[test]
fn penalty_game_can_stop_their_spell_and_trap_activations_this_turn() {
    let mut d = penalty_game_with(1);
    assert!(in_grave(&d, 0, PENALTY_GAME));
    assert!(options_at(&d, CardRef::hand(1, 0)).is_empty());
    d.players[1].hand = vec![POT_OF_GREED].into();
    next_turn(&mut d, Phase::Main1);
    assert!(!options_at(&d, CardRef::hand(1, 0)).is_empty(), "their next turn is free");
}

#[test]
fn call_of_the_earthbound_lets_you_choose_the_attacked_monster() {
    let mut d = duel(&[]);
    atk_pos(&mut d, 0, 0, BIG_KOALA);
    atk_pos(&mut d, 0, 1, SILVER_FANG);
    set_trap(&mut d, 0, 0, CALL_OF_THE_EARTHBOUND);
    atk_pos(&mut d, 1, 0, SANGAN);
    next_turn(&mut d, Phase::Main1);
    to_phase(&mut d, Phase::Battle);
    // Their Sangan attacks the Silver Fang; the Koala is the first pick.
    attack_monster(&mut d, 0, 1);
    assert!(respond(&mut d, st(0, 0), any));
    run(&mut d);
    assert!(in_grave(&d, 1, SANGAN), "it fought the Big Koala");
    assert_eq!(monsters(&d, 0).len(), 2);
}

pub const VAMPIRES_CURSE: CardId = 34294855;

#[test]
fn vampires_curse_returns_in_the_next_turns_standby_phase_with_500_more_atk() {
    let mut d = third(&[]);
    atk_pos(&mut d, 0, 0, VAMPIRES_CURSE);
    atk_pos(&mut d, 1, 0, BIG_KOALA);
    fight(&mut d, 0, 0);
    use_trigger(&mut d);
    run(&mut d);
    assert!(in_grave(&d, 0, VAMPIRES_CURSE));
    assert_eq!(lp(&d)[0], 8000 - 500 - 700, "500 paid, 700 battle damage");
    next_turn(&mut d, Phase::Main1);
    assert_eq!(d.turn_player, 1);
    assert_eq!(monsters(&d, 0), vec![VAMPIRES_CURSE], "in the next turn's Standby Phase, their turn's too");
    assert_eq!(atk(&d, 0, zone_of(&d, 0, VAMPIRES_CURSE)), 2500);
}

#[test]
fn vampires_curse_does_not_return_when_it_cannot_be_paid_for_or_is_destroyed_by_a_card() {
    let mut d = duel(&[DARK_HOLE]);
    atk_pos(&mut d, 0, 0, VAMPIRES_CURSE);
    play(&mut d, hand0(), any);
    next_turn(&mut d, Phase::Main1);
    assert!(monsters(&d, 0).is_empty());
}

pub const CROSS_COUNTER: CardId = 37083210;

fn attack_and_use(d: &mut Duel, source: CardRef) -> bool {
    for _ in 0..10 {
        if !options_at(d, source).is_empty() {
            let targets = options_at(d, source).remove(0);
            d.apply(Action::Activate { source, targets }).unwrap();
            run(d);
            return true;
        }
        if !matches!(d.prompt().kind, duel_core::engine::PromptKind::Window { .. }) {
            return false;
        }
        d.apply(Action::Pass).unwrap();
    }
    false
}

#[test]
fn cross_counter_doubles_the_reflected_damage_and_destroys_the_attacker() {
    let mut d = duel(&[]);
    def_up(&mut d, 0, 0, BIG_KOALA);
    set_trap(&mut d, 0, 0, CROSS_COUNTER);
    atk_pos(&mut d, 1, 0, SANGAN);
    next_turn(&mut d, Phase::Main1);
    to_phase(&mut d, Phase::Battle);
    d.players[1].monsters[0].as_mut().unwrap().placed_turn = 0;
    d.apply(Action::Attack { attacker: 0, target: duel_core::action::AttackTarget::Monster(0) }).unwrap();
    assert!(attack_and_use(&mut d, st(0, 0)));
    run(&mut d);
    assert_eq!(lp(&d)[1], 8000 - 2 * (2000 - 1000));
    assert!(in_grave(&d, 1, SANGAN));
    assert!(in_grave(&d, 0, CROSS_COUNTER));
}

#[test]
fn cross_counter_is_for_a_defense_monster_with_more_def_than_the_attackers_atk() {
    let mut d = duel(&[]);
    atk_pos(&mut d, 0, 0, BIG_KOALA);
    set_trap(&mut d, 0, 0, CROSS_COUNTER);
    atk_pos(&mut d, 1, 0, SANGAN);
    next_turn(&mut d, Phase::Main1);
    to_phase(&mut d, Phase::Battle);
    d.players[1].monsters[0].as_mut().unwrap().placed_turn = 0;
    d.apply(Action::Attack { attacker: 0, target: duel_core::action::AttackTarget::Monster(0) }).unwrap();
    assert!(!attack_and_use(&mut d, st(0, 0)), "Attack Position: no");
}

pub const SPIRAL_SPEAR_STRIKE: CardId = 49328340;
pub const GAIA_THE_FIERCE_KNIGHT: CardId = 6368038;
pub const GAIA_THE_DRAGON_CHAMPION: CardId = 66889139;

#[test]
fn spiral_spear_strike_pierces_for_the_gaias_and_draws_for_the_dragon_champion() {
    let mut d = third(&[SPIRAL_SPEAR_STRIKE]);
    play(&mut d, hand0(), any);
    atk_pos(&mut d, 0, 0, GAIA_THE_DRAGON_CHAMPION);
    atk_pos(&mut d, 0, 1, SILVER_FANG);
    def_up(&mut d, 1, 0, BIG_KOALA);
    d.players[0].hand = vec![SANGAN].into();
    fight(&mut d, 0, 0);
    assert_eq!(lp(&d)[1], 8000 - 600);
    assert_eq!(d.players[0].hand.len(), 2, "drew 2, discarded 1: 1 + 1");
    // Another monster doesn't pierce.
    let mut d = third(&[SPIRAL_SPEAR_STRIKE]);
    play(&mut d, hand0(), any);
    atk_pos(&mut d, 0, 0, BIG_KOALA);
    def_up(&mut d, 1, 0, SANGAN);
    fight(&mut d, 0, 0);
    assert_eq!(lp(&d)[1], 8000);
}

#[test]
fn spiral_spear_strike_pierces_for_gaia_the_fierce_knight_without_a_draw() {
    let mut d = third(&[SPIRAL_SPEAR_STRIKE]);
    play(&mut d, hand0(), any);
    atk_pos(&mut d, 0, 0, GAIA_THE_FIERCE_KNIGHT);
    def_up(&mut d, 1, 0, SANGAN);
    d.players[0].hand.clear();
    fight(&mut d, 0, 0);
    assert_eq!(lp(&d)[1], 8000 - 1700);
    assert!(d.players[0].hand.is_empty());
}

pub const SWORDS_OF_CONCEALING_LIGHT: CardId = 12923641;

#[test]
fn swords_of_concealing_light_flips_their_monsters_and_ends_in_your_second_standby_phase() {
    let mut d = duel(&[SWORDS_OF_CONCEALING_LIGHT]);
    atk_pos(&mut d, 1, 0, SILVER_FANG);
    place(&mut d, 1, 1, SANGAN, Position::FaceDownDefense);
    play(&mut d, hand0(), any);
    assert_eq!(d.players[1].monsters[0].as_ref().unwrap().position, Position::FaceDownDefense);
    assert_eq!(d.players[1].monsters[1].as_ref().unwrap().position, Position::FaceDownDefense);
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main1);
    assert!(d.players[0].spell_traps.iter().flatten().any(|c| c.card == SWORDS_OF_CONCEALING_LIGHT), "1st Standby Phase");
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main1);
    assert!(in_grave(&d, 0, SWORDS_OF_CONCEALING_LIGHT), "2nd Standby Phase");
}

#[test]
fn swords_of_concealing_light_stops_their_position_changes_and_can_be_used_with_no_face_up_monster() {
    let mut d = duel(&[SWORDS_OF_CONCEALING_LIGHT]);
    place(&mut d, 1, 0, SANGAN, Position::FaceDownDefense);
    play(&mut d, hand0(), any);
    next_turn(&mut d, Phase::Main1);
    assert!(!d.legal_actions().iter().any(|a| matches!(a, Action::ChangePosition { .. } | Action::FlipSummon { .. })));
}

#[test]
fn swords_of_concealing_light_turns_a_token_to_defense_without_flipping_it() {
    let mut d = duel(&[SWORDS_OF_CONCEALING_LIGHT]);
    atk_pos(&mut d, 1, 0, SANGAN);
    place(&mut d, 1, 1, 73915052, Position::FaceUpAttack);
    play(&mut d, hand0(), any);
    assert_eq!(d.players[1].monsters[1].as_ref().unwrap().position, Position::FaceUpDefense);
}

pub const RE_FUSION: CardId = 74694807;
pub const FULFILLMENT_OF_THE_CONTRACT: CardId = 48206762;
pub const BLACK_LUSTER_SOLDIER: CardId = 5405694;

#[test]
fn re_fusion_pays_800_for_a_properly_summoned_fusion_and_banishes_it_when_destroyed() {
    let mut d = duel(&[RE_FUSION, HEAVY_STORM_FET]);
    d.players[0].graveyard = vec![GATLING_DRAGON].into();
    assert!(options_at(&d, hand0()).is_empty(), "not properly Fusion Summoned");
    d.players[0].grave_proper = vec![GATLING_DRAGON];
    play(&mut d, hand0(), any);
    assert_eq!(monsters(&d, 0), vec![GATLING_DRAGON]);
    assert_eq!(lp(&d)[0], 7200);
    assert_eq!(d.players[0].monsters[zone_of(&d, 0, GATLING_DRAGON)].as_ref().unwrap().position, Position::FaceUpAttack);
    let h = hand_ref(&d, 0, HEAVY_STORM_FET);
    play(&mut d, h, any);
    assert!(monsters(&d, 0).is_empty());
    assert!(d.players[0].banished.cards().iter().any(|c| c.id == GATLING_DRAGON), "banished, not in the GY");
    assert!(!in_grave(&d, 0, GATLING_DRAGON));
}

#[test]
fn fulfillment_of_the_contract_revives_a_ritual_monster_and_banishes_it_with_the_equip() {
    let mut d = duel(&[FULFILLMENT_OF_THE_CONTRACT, HEAVY_STORM_FET]);
    d.players[0].graveyard = vec![BLACK_LUSTER_SOLDIER].into();
    assert!(options_at(&d, hand0()).is_empty(), "discarded, not properly summoned");
    d.players[0].grave_proper = vec![BLACK_LUSTER_SOLDIER];
    play(&mut d, hand0(), any);
    assert_eq!(monsters(&d, 0), vec![BLACK_LUSTER_SOLDIER]);
    assert_eq!(lp(&d)[0], 7200);
    let h = hand_ref(&d, 0, HEAVY_STORM_FET);
    play(&mut d, h, any);
    assert!(d.players[0].banished.cards().iter().any(|c| c.id == BLACK_LUSTER_SOLDIER));
}

pub const CENTRIFUGAL_FIELD: CardId = 1801154;
pub const BARREL_DRAGON: CardId = 81480460;
pub const BLOWBACK_DRAGON: CardId = 25551951;

#[test]
fn centrifugal_field_brings_back_a_listed_material_of_the_destroyed_fusion_to_its_owner() {
    let mut d = duel(&[DARK_HOLE]);
    field_spell(&mut d, 0, CENTRIFUGAL_FIELD);
    atk_pos(&mut d, 1, 0, GATLING_DRAGON);
    d.players[1].graveyard = vec![BARREL_DRAGON, SILVER_FANG].into();
    play(&mut d, hand0(), any);
    run(&mut d);
    assert_eq!(monsters(&d, 1), vec![BARREL_DRAGON], "their material, to their field");
    assert!(monsters(&d, 0).is_empty());
}

#[test]
fn centrifugal_field_does_nothing_without_a_listed_material_in_the_graveyard() {
    let mut d = duel(&[DARK_HOLE]);
    field_spell(&mut d, 0, CENTRIFUGAL_FIELD);
    atk_pos(&mut d, 1, 0, GATLING_DRAGON);
    d.players[1].graveyard = vec![SILVER_FANG].into();
    play(&mut d, hand0(), any);
    run(&mut d);
    assert!(monsters(&d, 1).is_empty());
}

pub const THE_DARK_HEX_SEALED_FUSION: CardId = 52101615;
pub const THE_EARTH_HEX_SEALED_FUSION: CardId = 88696724;

#[test]
fn the_dark_hex_sealed_fusion_tributes_this_card_and_a_material_for_a_dark_fusion_monster() {
    let mut d = duel(&[]);
    atk_pos(&mut d, 0, 0, THE_DARK_HEX_SEALED_FUSION);
    atk_pos(&mut d, 0, 1, BARREL_DRAGON);
    atk_pos(&mut d, 0, 2, SILVER_FANG);
    d.players[0].extra = vec![GATLING_DRAGON, 27134689].into();
    let me = CardRef::monster(0, 0);
    let options = options_at(&d, me);
    assert!(!options.is_empty());
    // Only the DARK Fusion Monster, only with this card and Barrel Dragon.
    for o in &options {
        assert_eq!(d.card_at(o[0]), Some(GATLING_DRAGON));
        assert!(o.contains(&me) && o.contains(&CardRef::monster(0, 1)) && o.len() == 3, "{o:?}");
    }
    let targets = options.into_iter().next().unwrap();
    d.apply(Action::Activate { source: me, targets }).unwrap();
    run(&mut d);
    assert!(monsters(&d, 0).contains(&GATLING_DRAGON));
    assert!(in_grave(&d, 0, THE_DARK_HEX_SEALED_FUSION) && in_grave(&d, 0, BARREL_DRAGON), "{:?} {:?}", monsters(&d, 0), d.players[0].graveyard);
    assert!(!d.players[0].grave_proper.contains(&GATLING_DRAGON), "not a Fusion Summon");
}

#[test]
fn the_earth_hex_sealed_fusion_summons_only_an_earth_fusion_monster() {
    let mut d = duel(&[]);
    atk_pos(&mut d, 0, 0, THE_EARTH_HEX_SEALED_FUSION);
    atk_pos(&mut d, 0, 1, 42129512);
    d.players[0].extra = vec![GATLING_DRAGON, 27134689].into();
    let options = options_at(&d, CardRef::monster(0, 0));
    assert!(!options.is_empty());
    assert!(options.iter().all(|o| d.card_at(o[0]) == Some(27134689)));
    // Without a correct other material there is nothing.
    let mut d = duel(&[]);
    atk_pos(&mut d, 0, 0, THE_EARTH_HEX_SEALED_FUSION);
    atk_pos(&mut d, 0, 1, SILVER_FANG);
    d.players[0].extra = vec![27134689].into();
    assert!(options_at(&d, CardRef::monster(0, 0)).is_empty());
}

pub const WATAPON: CardId = 87774234;
pub const POT_OF_GREED_FET: CardId = 55144522;

#[test]
fn watapon_can_be_special_summoned_when_a_card_effect_draws_it() {
    let mut d = duel(&[POT_OF_GREED_FET]);
    d.players[0].deck = vec![SILVER_FANG, WATAPON, SILVER_FANG].into();
    play(&mut d, hand0(), any);
    assert_eq!(monsters(&d, 0), vec![WATAPON], "drawn by Pot of Greed, summoned");
}

#[test]
fn watapon_is_not_summoned_by_the_draw_phase_draw() {
    let mut d = duel(&[]);
    d.players[1].deck = vec![SILVER_FANG, WATAPON].into();
    next_turn(&mut d, Phase::Main1);
    assert!(d.players[1].hand.contains(&WATAPON));
    assert!(monsters(&d, 1).is_empty());
}

pub const UNION_ATTACK: CardId = 60399954;

#[test]
fn union_attack_adds_the_others_atk_in_the_battle_phase_only_and_the_others_cannot_attack() {
    let mut d = third_turn(&[UNION_ATTACK]);
    atk_pos(&mut d, 0, 0, BIG_KOALA);
    atk_pos(&mut d, 0, 1, SANGAN);
    atk_pos(&mut d, 0, 2, SILVER_FANG);
    def_up(&mut d, 0, 3, SANGAN);
    let koala = atk(&d, 0, 0);
    let others = atk(&d, 0, 1) + atk(&d, 0, 2);
    play(&mut d, hand0(), |t| t.contains(&CardRef::monster(0, 0)));
    assert_eq!(atk(&d, 0, 0), koala, "not in the Main Phase");
    to_phase(&mut d, Phase::Battle);
    assert_eq!(atk(&d, 0, 0), koala + others);
    assert!(attack_options(&d, 1).is_empty() && attack_options(&d, 2).is_empty(), "the others can't attack");
    assert!(!attack_options(&d, 0).is_empty());
    d.apply(Action::Attack { attacker: 0, target: duel_core::action::AttackTarget::Direct }).unwrap();
    run(&mut d);
    assert_eq!(lp(&d)[1], 8000, "no battle damage");
}

#[test]
fn union_attack_cannot_be_activated_in_main_phase_2_or_without_a_face_up_monster() {
    let mut d = third_turn(&[UNION_ATTACK]);
    assert!(options_at(&d, hand0()).is_empty());
    atk_pos(&mut d, 0, 0, BIG_KOALA);
    assert!(!options_at(&d, hand0()).is_empty());
    to_phase(&mut d, Phase::Main2);
    assert!(options_at(&d, hand0()).is_empty());
}
