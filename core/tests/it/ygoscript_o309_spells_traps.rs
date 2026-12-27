//! Pharaoh's Inheritance (OCG, 2003-11-20): its Spells and Traps (309-029 to
//! 309-055). New here: `to_defense_position`, `spell_economics`,
//! `pins_flipped_monsters`, `discarded_from_hand(..., by = $opp)`,
//! `dora_of_fate`, `boost_original_this_turn`, `original_def_this_turn`,
//! `low_normals_lost_in_battle`, and a card named by a number ("7").
#![allow(dead_code)]
use super::ygoscript_the_new_ruler::*;
use duel_core::action::AttackTarget;
use duel_core::engine::PromptKind;
use duel_core::state::FieldCard;
use duel_core::*;

pub const SPECIAL_HURRICANE: CardId = 42598242;
pub const ORDER_TO_CHARGE: CardId = 78986941;
pub const SWORD_OF_THE_SOUL_EATER: CardId = 5371656;
pub const DUST_BARRIER: CardId = 31476755;
pub const SOUL_REVERSAL: CardId = 78864369;
pub const SPELL_ECONOMICS: CardId = 4259068;
pub const BLESSINGS_OF_THE_NILE: CardId = 30653113;
pub const SEVEN: CardId = 67048711;
pub const LEVEL_LIMIT_AREA_B: CardId = 3136426;
pub const ENCHANTING_FITTING_ROOM: CardId = 30531525;
pub const THE_LAW_OF_THE_NORMAL: CardId = 66926224;
pub const DARK_MAGIC_ATTACK: CardId = 2314238;
pub const DELTA_ATTACKER: CardId = 39719977;
pub const THOUSAND_ENERGY: CardId = 5703682;
pub const TRIANGLE_POWER: CardId = 32298781;
pub const THE_THIRD_SARCOPHAGUS: CardId = 78697395;
pub const THE_SECOND_SARCOPHAGUS: CardId = 4081094;
pub const THE_FIRST_SARCOPHAGUS: CardId = 31076103;
pub const DORA_OF_FATE: CardId = 67464807;
pub const JUDGMENT_OF_THE_DESERT: CardId = 4869446;
pub const HUMAN_WAVE_TACTICS: CardId = 30353551;
pub const CURSE_OF_ANUBIS_TRAP: CardId = 66742250;
pub const DESERT_SUNLIGHT: CardId = 93747864;
pub const DES_COUNTERBLOW: CardId = 39131963;
pub const LABYRINTH_OF_NIGHTMARE_TRAP: CardId = 66526672;
pub const SOUL_RESURRECTION: CardId = 92924317;
pub const ORDER_TO_SMASH: CardId = 39019325;
pub const SPIRIT_OF_THE_PHARAOH: CardId = 25343280; // L6 effect
pub const MOKEY_MOKEY: CardId = 27288416; // L1 normal 300/100
pub const MUSHROOM_MAN: CardId = 14181608; // L2 normal 800/600
pub const MYSTIC_CLOWN: CardId = 47060154; // L4 normal 1500/1000
pub const DARK_MAGICIAN_CARD: CardId = 36996508;
pub const FISSURE_CARD: CardId = 66788016;
pub const DELINQUENT_DUO: CardId = 44763025;
pub const MORPHING_JAR: CardId = 33508719;
pub const HANE_HANE: CardId = 7089711; // L2 effect flip
pub const BOOK_OF_MOON_CARD: CardId = 14087893;
pub const SWORDS_OF_REVEALING_LIGHT: CardId = 72302403;

pub const RAIGEKI_CARD: CardId = 12580477;

fn set_monster(d: &mut Duel, p: PlayerId, zone: usize, id: CardId) {
    place(d, p, zone, id, Position::FaceDownDefense);
}

fn up_st(d: &mut Duel, p: PlayerId, zone: usize, id: CardId) {
    d.players[p].spell_traps[zone] = Some(FieldCard::new(id, Position::FaceUpAttack, 0));
}

fn hand0() -> CardRef {
    CardRef::hand(0, 0)
}

fn on_field0(d: &Duel, id: CardId) -> bool {
    d.players[0].spell_traps.iter().flatten().any(|f| f.card == id)
}

#[test]
fn every_card_has_its_effects() {
    let db = db();
    for id in [
        SPECIAL_HURRICANE, ORDER_TO_CHARGE, DUST_BARRIER, SOUL_REVERSAL, SPELL_ECONOMICS, BLESSINGS_OF_THE_NILE, SEVEN,
        LEVEL_LIMIT_AREA_B, ENCHANTING_FITTING_ROOM, THE_LAW_OF_THE_NORMAL, DARK_MAGIC_ATTACK, DELTA_ATTACKER, THOUSAND_ENERGY, TRIANGLE_POWER,
        THE_FIRST_SARCOPHAGUS, DORA_OF_FATE, JUDGMENT_OF_THE_DESERT, HUMAN_WAVE_TACTICS, CURSE_OF_ANUBIS_TRAP, DESERT_SUNLIGHT, DES_COUNTERBLOW,
        LABYRINTH_OF_NIGHTMARE_TRAP, SOUL_RESURRECTION, ORDER_TO_SMASH,
    ] {
        assert!(!db.get(id).unwrap().effects.is_empty(), "{id}");
    }
    // Placed by The First Sarcophagus only.
    assert!(db.script(THE_SECOND_SARCOPHAGUS).is_some_and(|s| !s.special_only.is_empty()));
    assert!(db.script(THE_THIRD_SARCOPHAGUS).is_some_and(|s| !s.special_only.is_empty()));
}

#[test]
fn special_hurricane_discards_a_card_and_destroys_special_summoned_monsters() {
    let mut d = duel(&[SPECIAL_HURRICANE, SILVER_FANG]);
    atk_pos(&mut d, 0, 0, SILVER_FANG);
    atk_pos(&mut d, 0, 1, SILVER_FANG);
    atk_pos(&mut d, 1, 0, SILVER_FANG);
    d.players[0].monsters[1].as_mut().unwrap().special = true;
    d.players[1].monsters[0].as_mut().unwrap().special = true;
    play(&mut d, hand0(), any);
    assert!(monster(&d, 0, 0).is_some());
    assert!(monster(&d, 0, 1).is_none() && monster(&d, 1, 0).is_none());
    assert!(in_grave(&d, 0, SILVER_FANG) && d.players[0].hand.is_empty());
    // Nothing to destroy: it is not offered.
    let mut d = duel(&[SPECIAL_HURRICANE, SILVER_FANG]);
    atk_pos(&mut d, 0, 0, SILVER_FANG);
    assert!(options_at(&d, hand0()).is_empty());
}

#[test]
fn order_to_charge_tributes_a_normal_monster_to_destroy_a_monster() {
    let mut d = duel(&[ORDER_TO_CHARGE]);
    atk_pos(&mut d, 0, 0, SILVER_FANG);
    atk_pos(&mut d, 0, 1, MAN_EATER_BUG);
    atk_pos(&mut d, 1, 0, MYSTIC_CLOWN);
    assert_eq!(options_at(&d, hand0()), vec![vec![m(0, 0)]], "only the Normal Monster");
    play(&mut d, hand0(), any);
    assert!(in_grave(&d, 0, SILVER_FANG));
    assert!(monster(&d, 1, 0).is_none());
    // No monster to destroy: not offered.
    let mut d = duel(&[ORDER_TO_CHARGE]);
    atk_pos(&mut d, 0, 0, SILVER_FANG);
    assert!(options_at(&d, hand0()).is_empty());
}

#[test]
fn dust_barrier_protects_normal_monsters_from_spells_and_ends_in_the_second_standby_phase() {
    let mut d = duel(&[DUST_BARRIER]);
    atk_pos(&mut d, 0, 0, SILVER_FANG);
    atk_pos(&mut d, 0, 1, MAN_EATER_BUG);
    play(&mut d, hand0(), any);
    assert!(on_field0(&d, DUST_BARRIER));
    next_turn(&mut d, Phase::Main1);
    d.players[1].hand = vec![RAIGEKI_CARD].into();
    play(&mut d, CardRef::hand(1, 0), any);
    assert_eq!(monster(&d, 0, 0), Some(SILVER_FANG), "unaffected by the opponent's Spell");
    assert!(monster(&d, 0, 1).is_none());
    next_turn(&mut d, Phase::Main1);
    assert!(on_field0(&d, DUST_BARRIER), "first Standby Phase");
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main1);
    assert!(!on_field0(&d, DUST_BARRIER), "second Standby Phase");
    assert!(in_grave(&d, 0, DUST_BARRIER));
}

#[test]
fn soul_reversal_returns_a_flip_effect_monster_to_the_top_of_the_deck() {
    let mut d = duel(&[SOUL_REVERSAL]);
    d.players[0].graveyard = vec![SILVER_FANG, MAN_EATER_BUG].into();
    play(&mut d, hand0(), any);
    assert_eq!(d.players[0].deck.last(), Some(&MAN_EATER_BUG));
    assert!(in_grave(&d, 0, SILVER_FANG) && !in_grave(&d, 0, MAN_EATER_BUG));
    let mut d = duel(&[SOUL_REVERSAL]);
    d.players[0].graveyard = vec![SILVER_FANG].into();
    assert!(options_at(&d, hand0()).is_empty());
}

#[test]
fn spell_economics_pays_no_life_points_for_spells() {
    let mut d = duel(&[ENCHANTING_FITTING_ROOM]);
    d.players[0].deck = vec![SILVER_FANG; 10].into();
    play(&mut d, hand0(), any);
    assert_eq!(lp(&d)[0], 7200);
    let mut d = duel(&[ENCHANTING_FITTING_ROOM]);
    d.players[0].deck = vec![SILVER_FANG; 10].into();
    up_st(&mut d, 0, 0, SPELL_ECONOMICS);
    play(&mut d, hand0(), any);
    assert_eq!(lp(&d)[0], 8000);
    // Only for its controller.
    let mut d = duel(&[ENCHANTING_FITTING_ROOM]);
    d.players[0].deck = vec![SILVER_FANG; 10].into();
    up_st(&mut d, 1, 0, SPELL_ECONOMICS);
    play(&mut d, hand0(), any);
    assert_eq!(lp(&d)[0], 7200);
    // With less than 800 LP it can be activated.
    let mut d = duel(&[ENCHANTING_FITTING_ROOM]);
    d.players[0].deck = vec![SILVER_FANG; 10].into();
    d.players[0].lp = 500;
    assert!(options_at(&d, hand0()).is_empty());
    up_st(&mut d, 0, 0, SPELL_ECONOMICS);
    assert!(!options_at(&d, hand0()).is_empty());
}

#[test]
fn blessings_of_the_nile_gains_lp_for_cards_the_opponent_makes_you_discard() {
    let mut d = theirs(&[SILVER_FANG, SILVER_FANG], &[DELINQUENT_DUO]);
    up_st(&mut d, 0, 0, BLESSINGS_OF_THE_NILE);
    play(&mut d, CardRef::hand(1, 0), any);
    assert!(in_grave(&d, 0, SILVER_FANG));
    assert_eq!(lp(&d)[0], 8000 + 1000);
    // Not for what you discard yourself.
    let mut d = duel(&[SPECIAL_HURRICANE, SILVER_FANG]);
    atk_pos(&mut d, 1, 0, SILVER_FANG);
    d.players[1].monsters[0].as_mut().unwrap().special = true;
    up_st(&mut d, 0, 0, BLESSINGS_OF_THE_NILE);
    play(&mut d, hand0(), any);
    assert_eq!(lp(&d)[0], 8000);
}

#[test]
fn seven_draws_3_when_the_third_is_activated_and_gains_700_each_time_one_goes() {
    let mut d = duel(&[SEVEN]);
    up_st(&mut d, 0, 0, SEVEN);
    up_st(&mut d, 0, 1, SEVEN);
    play(&mut d, hand0(), any);
    assert_eq!(d.players[0].hand.len(), 3);
    assert!(!on_field0(&d, SEVEN));
    assert_eq!(d.players[0].graveyard.iter().filter(|&&c| c == SEVEN).count(), 3);
    assert_eq!(lp(&d)[0], 8000 + 3 * 700);
    // With only 2, nothing is drawn.
    let mut d = duel(&[SEVEN]);
    up_st(&mut d, 0, 0, SEVEN);
    play(&mut d, hand0(), any);
    assert!(d.players[0].hand.is_empty());
    assert!(on_field0(&d, SEVEN));
    assert_eq!(lp(&d)[0], 8000);
}

#[test]
fn level_limit_area_b_puts_level_4_or_higher_monsters_in_defense_position() {
    let mut d = duel(&[LEVEL_LIMIT_AREA_B]);
    atk_pos(&mut d, 0, 0, MYSTIC_CLOWN);
    atk_pos(&mut d, 0, 1, SILVER_FANG);
    atk_pos(&mut d, 1, 0, MYSTIC_CLOWN);
    play(&mut d, hand0(), any);
    let pos = |d: &Duel, p: usize, z: usize| d.players[p].monsters[z].as_ref().unwrap().position;
    assert_eq!(pos(&d, 0, 0), Position::FaceUpDefense);
    assert_eq!(pos(&d, 1, 0), Position::FaceUpDefense);
    assert_eq!(pos(&d, 0, 1), Position::FaceUpAttack);
    // A newly summoned one is turned too.
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main1);
    d.players[0].hand = vec![MYSTIC_CLOWN].into();
    d.players[0].monsters[3] = None;
    summon(&mut d, vec![]);
    run(&mut d);
    let z = (0..5).find(|&z| z != 0 && z != 1 && monster(&d, 0, z) == Some(MYSTIC_CLOWN)).unwrap();
    assert_eq!(pos(&d, 0, z), Position::FaceUpDefense);
}

#[test]
fn enchanting_fitting_room_summons_the_excavated_low_level_normal_monsters() {
    // Top 4: 2 Level 3 or lower Normal Monsters, a Level 4 and a Spell.
    let mut d = duel(&[ENCHANTING_FITTING_ROOM]);
    d.players[0].deck = vec![SILVER_FANG, SILVER_FANG, POT_OF_GREED, MYSTIC_CLOWN, SILVER_FANG, MUSHROOM_MAN].into();
    play(&mut d, hand0(), any);
    assert_eq!(lp(&d)[0], 7200);
    assert_eq!(monsters(&d, 0).iter().filter(|&&c| c == MUSHROOM_MAN || c == SILVER_FANG).count(), 2);
    assert_eq!(d.players[0].deck.len(), 4, "the rest stay in the Deck, shuffled");
    assert!(d.players[0].deck.contains(&MYSTIC_CLOWN) && d.players[0].deck.contains(&POT_OF_GREED));
}

#[test]
fn enchanting_fitting_room_summons_what_the_zones_hold_and_the_rest_go_to_the_graveyard() {
    let mut d = duel(&[ENCHANTING_FITTING_ROOM]);
    d.players[0].deck = vec![SILVER_FANG, MOKEY_MOKEY, MUSHROOM_MAN, BABY_DRAGON_CARD].into();
    for z in 0..3 {
        atk_pos(&mut d, 0, z, MYSTIC_CLOWN);
    }
    play(&mut d, hand0(), any);
    assert_eq!(d.players[0].monsters.iter().flatten().count(), 5);
    assert_eq!(d.players[0].graveyard.len(), 3, "2 could not be summoned, and the Spell");
    assert!(d.players[0].deck.is_empty());
}

pub const BABY_DRAGON_CARD: CardId = 88819587;

#[test]
fn the_law_of_the_normal_needs_5_low_level_normal_monsters_and_clears_the_field() {
    let mut d = duel(&[THE_LAW_OF_THE_NORMAL, SILVER_FANG]);
    d.players[1].hand = vec![SILVER_FANG, SILVER_FANG].into();
    for z in 0..4 {
        atk_pos(&mut d, 0, z, MUSHROOM_MAN);
    }
    assert!(options_at(&d, hand0()).is_empty(), "only 4");
    atk_pos(&mut d, 0, 4, MOKEY_MOKEY);
    atk_pos(&mut d, 1, 0, MYSTIC_CLOWN);
    atk_pos(&mut d, 1, 1, MUSHROOM_MAN);
    up_st(&mut d, 1, 0, SPELL_ECONOMICS);
    play(&mut d, hand0(), any);
    assert_eq!(d.players[0].monsters.iter().flatten().count(), 5);
    assert!(d.players[0].hand.is_empty() && d.players[1].hand.is_empty());
    assert!(monster(&d, 1, 0).is_none(), "Level 4");
    assert_eq!(monster(&d, 1, 1), Some(MUSHROOM_MAN));
    assert!(d.players[1].spell_traps.iter().flatten().count() == 0);
    assert!(in_grave(&d, 1, SILVER_FANG));
}

#[test]
fn dark_magic_attack_destroys_the_opponents_spells_and_traps() {
    let mut d = duel(&[DARK_MAGIC_ATTACK]);
    assert!(options_at(&d, hand0()).is_empty());
    atk_pos(&mut d, 0, 0, DARK_MAGICIAN_CARD);
    up_st(&mut d, 1, 0, SPELL_ECONOMICS);
    set_trap(&mut d, 1, 1, TRAP_HOLE);
    up_st(&mut d, 0, 0, SPELL_ECONOMICS);
    play(&mut d, hand0(), any);
    assert_eq!(d.players[1].spell_traps.iter().flatten().count(), 0);
    assert_eq!(d.players[0].spell_traps.iter().flatten().count(), 1);
}

#[test]
fn delta_attacker_lets_3_normal_monsters_of_the_same_name_attack_directly() {
    let mut d = third(&[DELTA_ATTACKER]);
    atk_pos(&mut d, 0, 0, SILVER_FANG);
    atk_pos(&mut d, 0, 1, SILVER_FANG);
    atk_pos(&mut d, 0, 2, MUSHROOM_MAN);
    atk_pos(&mut d, 1, 0, MYSTIC_CLOWN);
    assert!(options_at(&d, hand0()).is_empty(), "only 2 Silver Fangs");
    atk_pos(&mut d, 0, 3, SILVER_FANG);
    play(&mut d, hand0(), any);
    to_phase(&mut d, Phase::Battle);
    assert!(attack_options(&d, 0).contains(&AttackTarget::Direct));
    assert!(attack_options(&d, 1).contains(&AttackTarget::Direct));
    assert!(!attack_options(&d, 2).contains(&AttackTarget::Direct), "not the other name");
    assert!(attack_options(&d, 3).contains(&AttackTarget::Direct));
}

#[test]
fn thousand_energy_and_triangle_power_raise_original_stats_and_destroy_in_the_end_phase() {
    let mut d = duel(&[THOUSAND_ENERGY]);
    atk_pos(&mut d, 0, 0, MUSHROOM_MAN);
    atk_pos(&mut d, 0, 1, MOKEY_MOKEY);
    atk_pos(&mut d, 0, 2, SILVER_FANG);
    play(&mut d, hand0(), any);
    assert_eq!(atk(&d, 0, 0), 1800);
    assert_eq!(atk(&d, 0, 1), 300);
    assert_eq!(atk(&d, 0, 2), 1200);
    to_phase(&mut d, Phase::End);
    run(&mut d);
    assert!(monster(&d, 0, 0).is_none(), "Level 2 destroyed in the End Phase");
    assert!(in_grave(&d, 0, MUSHROOM_MAN));
    assert_eq!(monster(&d, 0, 1), Some(MOKEY_MOKEY));
    assert_eq!(monster(&d, 0, 2), Some(SILVER_FANG));

    let mut d = duel(&[TRIANGLE_POWER]);
    atk_pos(&mut d, 0, 0, MOKEY_MOKEY);
    atk_pos(&mut d, 0, 1, MUSHROOM_MAN);
    play(&mut d, hand0(), any);
    assert_eq!(atk(&d, 0, 0), 2300);
    assert_eq!(d.players[0].monsters[0].as_ref().map(|_| d.def(CardRef::monster(0, 0))), Some(2100));
    to_phase(&mut d, Phase::End);
    run(&mut d);
    assert!(monster(&d, 0, 0).is_none());
    assert_eq!(monster(&d, 0, 1), Some(MUSHROOM_MAN));
}

#[test]
fn the_first_sarcophagus_places_the_others_and_summons_the_spirit_of_the_pharaoh() {
    let mut d = duel(&[]);
    d.players[0].hand = vec![THE_SECOND_SARCOPHAGUS].into();
    d.players[0].deck = vec![SILVER_FANG, THE_THIRD_SARCOPHAGUS, SPIRIT_OF_THE_PHARAOH].into();
    up_st(&mut d, 0, 0, THE_FIRST_SARCOPHAGUS);
    // Not by hand.
    assert!(options_at(&d, CardRef::hand(0, 0)).is_empty());
    next_turn(&mut d, Phase::Main1);
    // The opponent's End Phase: the Second.
    to_phase(&mut d, Phase::End);
    run(&mut d);
    assert!(on_field0(&d, THE_SECOND_SARCOPHAGUS));
    assert!(!on_field0(&d, THE_THIRD_SARCOPHAGUS));
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::End);
    run(&mut d);
    assert!(on_field0(&d, THE_THIRD_SARCOPHAGUS), "the Third");
    assert!(monsters(&d, 0).is_empty());
    // The next opponent's End Phase: all 3 go, the Spirit comes.
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::End);
    run(&mut d);
    assert_eq!(monsters(&d, 0), vec![SPIRIT_OF_THE_PHARAOH]);
    assert!(d.players[0].spell_traps.iter().flatten().count() == 0);
    assert!(in_grave(&d, 0, THE_FIRST_SARCOPHAGUS) && in_grave(&d, 0, THE_SECOND_SARCOPHAGUS) && in_grave(&d, 0, THE_THIRD_SARCOPHAGUS));
}

/// The Spirit, Special Summoned by The First Sarcophagus, brings back up
/// to 4 Level 2 or lower Zombie Normal Monsters from the GY.
#[test]
fn spirit_of_the_pharaoh_brings_back_zombie_normals() {
    const SKULL_SERVANT: CardId = 32274490;
    const DRAGON_ZOMBIE: CardId = 66672569;
    let mut d = duel(&[]);
    d.players[0].hand = vec![THE_SECOND_SARCOPHAGUS].into();
    d.players[0].deck = vec![SILVER_FANG, THE_THIRD_SARCOPHAGUS, SPIRIT_OF_THE_PHARAOH].into();
    d.players[0].graveyard = vec![SKULL_SERVANT, DRAGON_ZOMBIE, SKULL_SERVANT].into();
    up_st(&mut d, 0, 0, THE_FIRST_SARCOPHAGUS);
    for _ in 0..2 {
        next_turn(&mut d, Phase::Main1);
        to_phase(&mut d, Phase::End);
        run(&mut d);
        next_turn(&mut d, Phase::Main1);
    }
    next_turn(&mut d, Phase::Main1);
    while d.phase != Phase::End {
        run(&mut d);
        d.apply(Action::NextPhase).unwrap();
    }
    // The First Sarcophagus summons the Spirit; its trigger waits.
    assert!(use_trigger(&mut d));
    assert_eq!(monsters(&d, 0), [SPIRIT_OF_THE_PHARAOH]);
    let spirit = CardRef::monster(0, 2);
    assert_eq!(d.prompt().kind, PromptKind::ChooseTargets { source: spirit }, "{:?}", d.prompt());
    let opts = options_at(&d, spirit);
    // Level 2 or lower only: not Dragon Zombie (Level 3); up to both Skull Servants.
    let skulls = [CardRef::grave(0, 0), CardRef::grave(0, 2)];
    assert!(opts.iter().all(|o| !o.contains(&CardRef::grave(0, 1))), "{opts:?}");
    assert!(opts.iter().any(|o| o.len() == 2 && skulls.iter().all(|r| o.contains(r))), "{opts:?}");
    d.apply(Action::Activate { source: spirit, targets: skulls.to_vec() }).unwrap();
    run(&mut d);
    let mut on = monsters(&d, 0);
    on.sort();
    let mut want = vec![SPIRIT_OF_THE_PHARAOH, SKULL_SERVANT, SKULL_SERVANT];
    want.sort();
    assert_eq!(on, want);
}

#[test]
fn if_1_sarcophagus_leaves_they_all_go_to_the_graveyard() {
    let mut d = duel(&[]);
    up_st(&mut d, 0, 0, THE_FIRST_SARCOPHAGUS);
    up_st(&mut d, 0, 1, THE_SECOND_SARCOPHAGUS);
    next_turn(&mut d, Phase::Main1);
    d.players[1].hand = vec![MONSTER_REBORN].into();
    d.players[1].hand = vec![DARK_HOLE].into();
    // Destroy the Second with Mystical Space Typhoon.
    d.players[1].hand = vec![MYSTICAL_SPACE_TYPHOON_CARD].into();
    play(&mut d, CardRef::hand(1, 0), |t| t.contains(&st(0, 1)));
    assert_eq!(d.players[0].spell_traps.iter().flatten().count(), 0);
    assert!(in_grave(&d, 0, THE_FIRST_SARCOPHAGUS) && in_grave(&d, 0, THE_SECOND_SARCOPHAGUS));
}

pub const MYSTICAL_SPACE_TYPHOON_CARD: CardId = 5318639;

/// The opponent Normal Summons a Silver Fang, and Dora of Fate answers it
/// selecting the monster in their zone 0.
fn dora_selects(d: &mut Duel) {
    atk_pos(d, 1, 0, MYSTIC_CLOWN);
    atk_pos(d, 1, 1, MOKEY_MOKEY);
    d.players[1].hand = vec![SILVER_FANG].into();
    summon(d, vec![]);
    let opts = options_at(d, st(0, 0));
    assert!(opts.contains(&vec![m(1, 0)]), "{opts:?}");
    assert!(!opts.contains(&vec![m(1, 1)]), "not Level 1");
    assert!(respond(d, st(0, 0), |t| t == [m(1, 0)]));
    run(d);
}

#[test]
fn dora_of_fate_damages_when_a_monster_1_level_lower_is_normal_summoned() {
    let mut d = theirs(&[], &[]);
    set_trap(&mut d, 0, 0, DORA_OF_FATE);
    dora_selects(&mut d);
    next_turn(&mut d, Phase::Main1);
    d.players[0].hand = vec![MYSTIC_CLOWN, SILVER_FANG, SILVER_FANG].into();
    // Level 4: not 3.
    summon(&mut d, vec![]);
    run(&mut d);
    assert_eq!(lp(&d)[1], 8000);
    // Level 3: 4 x 500.
    d.players[0].hand = vec![SILVER_FANG].into();
    d.players[0].monsters[3] = None;
    d.players[0].monsters[2] = None;
    let ev = d.apply(Action::NormalSummon { hand_idx: 0, tributes: vec![] });
    assert!(ev.is_err(), "1 Normal Summon a turn");
}

#[test]
fn dora_of_fate_inflicts_damage_equal_to_the_level_times_500_once_in_the_next_turn() {
    let mut d = theirs(&[], &[]);
    set_trap(&mut d, 0, 0, DORA_OF_FATE);
    dora_selects(&mut d);
    next_turn(&mut d, Phase::Main1);
    d.players[0].hand = vec![SILVER_FANG, SILVER_FANG].into();
    summon(&mut d, vec![]);
    run(&mut d);
    assert_eq!(lp(&d)[1], 8000 - 2000);

    // Not the turn after.
    let mut d = theirs(&[], &[]);
    set_trap(&mut d, 0, 0, DORA_OF_FATE);
    dora_selects(&mut d);
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main1);
    d.players[0].hand = vec![SILVER_FANG].into();
    summon(&mut d, vec![]);
    run(&mut d);
    assert_eq!(lp(&d)[1], 8000);
}

#[test]
fn dora_of_fate_is_for_the_opponents_turn() {
    let mut d = duel(&[]);
    set_trap(&mut d, 0, 0, DORA_OF_FATE);
    atk_pos(&mut d, 1, 0, MYSTIC_CLOWN);
    assert!(options_at(&d, st(0, 0)).is_empty());
}

#[test]
fn judgment_of_the_desert_pins_monsters_flipped_face_up_after_it() {
    let mut d = duel(&[]);
    set_monster(&mut d, 1, 0, SILVER_FANG);
    set_monster(&mut d, 1, 1, SILVER_FANG);
    atk_pos(&mut d, 1, 2, SILVER_FANG);
    up_st(&mut d, 0, 0, JUDGMENT_OF_THE_DESERT);
    next_turn(&mut d, Phase::Main1);
    d.players[1].hand.clear();
    flip(&mut d, 0);
    let can_change = |d: &Duel, z: usize| d.legal_actions().iter().any(|a| matches!(a, Action::ChangePosition { zone } if *zone == z));
    d.players[1].monsters[0].as_mut().unwrap().position = Position::FaceUpAttack;
    // Flipped after activation: pinned. Never flipped: free.
    assert!(!can_change(&d, 0));
    assert!(can_change(&d, 2));
}

#[test]
fn human_wave_tactics_summons_as_many_as_low_normal_monsters_destroyed_by_battle() {
    let mut d = third(&[]);
    set_trap(&mut d, 0, 0, HUMAN_WAVE_TACTICS);
    d.players[0].spell_traps[0].as_mut().unwrap().position = Position::FaceUpAttack;
    atk_pos(&mut d, 0, 0, MOKEY_MOKEY);
    atk_pos(&mut d, 1, 0, SILVER_FANG);
    d.players[0].deck = vec![SILVER_FANG, MUSHROOM_MAN, MOKEY_MOKEY, MYSTIC_CLOWN].into();
    fight(&mut d, 0, 0);
    assert!(in_grave(&d, 0, MOKEY_MOKEY));
    to_phase(&mut d, Phase::End);
    run(&mut d);
    assert_eq!(monsters(&d, 0).len(), 1, "1 destroyed, 1 summoned");
    assert_eq!(d.players[0].deck.len(), 3);
}

#[test]
fn curse_of_anubis_changes_effect_monsters_to_defense_with_0_original_def() {
    let mut d = duel(&[]);
    set_trap(&mut d, 0, 0, CURSE_OF_ANUBIS_TRAP);
    atk_pos(&mut d, 1, 0, MAN_EATER_BUG);
    atk_pos(&mut d, 1, 1, SILVER_FANG);
    atk_pos(&mut d, 0, 0, HANE_HANE);
    let pos = |d: &Duel, p: usize, z: usize| d.players[p].monsters[z].as_ref().unwrap().position;
    play(&mut d, st(0, 0), any);
    assert_eq!(pos(&d, 1, 0), Position::FaceUpDefense);
    assert_eq!(pos(&d, 1, 1), Position::FaceUpAttack, "a Normal Monster");
    assert_eq!(pos(&d, 0, 0), Position::FaceUpDefense, "either side");
    assert_eq!(d.def(CardRef::monster(1, 0)), 0);
    assert!(!d.legal_actions().iter().any(|a| matches!(a, Action::ChangePosition { zone: 0 })));
}

#[test]
fn desert_sunlight_changes_your_monsters_to_face_up_defense_position() {
    let mut d = duel(&[]);
    set_trap(&mut d, 0, 0, DESERT_SUNLIGHT);
    atk_pos(&mut d, 0, 0, SILVER_FANG);
    set_monster(&mut d, 0, 1, MYSTIC_CLOWN);
    atk_pos(&mut d, 1, 0, SILVER_FANG);
    play(&mut d, st(0, 0), any);
    let pos = |d: &Duel, p: usize, z: usize| d.players[p].monsters[z].as_ref().unwrap().position;
    assert_eq!(pos(&d, 0, 0), Position::FaceUpDefense);
    assert_eq!(pos(&d, 0, 1), Position::FaceUpDefense);
    assert_eq!(pos(&d, 1, 0), Position::FaceUpAttack);
}

#[test]
fn des_counterblow_destroys_a_monster_that_inflicts_battle_damage_directly() {
    let mut d = third(&[]);
    set_trap(&mut d, 1, 0, DES_COUNTERBLOW);
    d.players[1].spell_traps[0].as_mut().unwrap().position = Position::FaceUpAttack;
    atk_pos(&mut d, 0, 0, SILVER_FANG);
    atk_pos(&mut d, 0, 1, SILVER_FANG);
    direct(&mut d, 0);
    assert_eq!(lp(&d)[1], 6800);
    assert!(monster(&d, 0, 0).is_none(), "destroyed");
    assert!(monster(&d, 0, 1).is_some());
    // Not for a monster that battles a monster.
    let mut d = third(&[]);
    set_trap(&mut d, 1, 0, DES_COUNTERBLOW);
    d.players[1].spell_traps[0].as_mut().unwrap().position = Position::FaceUpAttack;
    atk_pos(&mut d, 0, 0, MYSTIC_CLOWN);
    atk_pos(&mut d, 1, 0, SILVER_FANG);
    fight(&mut d, 0, 0);
    assert!(monster(&d, 0, 0).is_some());
}

#[test]
fn labyrinth_of_nightmare_changes_the_turn_players_monsters_each_end_phase() {
    let mut d = duel(&[]);
    set_trap(&mut d, 0, 0, LABYRINTH_OF_NIGHTMARE_TRAP);
    d.players[0].spell_traps[0].as_mut().unwrap().position = Position::FaceUpAttack;
    atk_pos(&mut d, 0, 0, SILVER_FANG);
    place(&mut d, 0, 1, SILVER_FANG, Position::FaceUpDefense);
    set_monster(&mut d, 0, 2, SILVER_FANG);
    atk_pos(&mut d, 1, 0, SILVER_FANG);
    let pos = |d: &Duel, p: usize, z: usize| d.players[p].monsters[z].as_ref().unwrap().position;
    to_phase(&mut d, Phase::End);
    run(&mut d);
    assert_eq!(pos(&d, 0, 0), Position::FaceUpDefense);
    assert_eq!(pos(&d, 0, 1), Position::FaceUpAttack);
    assert_eq!(pos(&d, 0, 2), Position::FaceDownDefense);
    assert_eq!(pos(&d, 1, 0), Position::FaceUpAttack, "not the opponent's");
    next_turn(&mut d, Phase::End);
    run(&mut d);
    assert_eq!(pos(&d, 1, 0), Position::FaceUpDefense, "the opponent's End Phase");
}

#[test]
fn soul_resurrection_summons_a_normal_monster_in_defense_and_is_tied_to_it() {
    let mut d = duel(&[]);
    set_trap(&mut d, 0, 0, SOUL_RESURRECTION);
    d.players[0].graveyard = vec![MAN_EATER_BUG, SILVER_FANG].into();
    let opts = options_at(&d, st(0, 0));
    assert_eq!(opts.len(), 1, "only the Normal Monster: {opts:?}");
    play(&mut d, st(0, 0), any);
    assert_eq!(monsters(&d, 0), vec![SILVER_FANG]);
    let z = zone_of(&d, 0, SILVER_FANG);
    assert_eq!(d.players[0].monsters[z].as_ref().unwrap().position, Position::FaceUpDefense);
    assert!(d.players[0].spell_traps[0].is_some());
    // When the monster is destroyed, so is the card.
    d.players[1].hand = vec![RAIGEKI_CARD].into();
    next_turn(&mut d, Phase::Main1);
    play(&mut d, CardRef::hand(1, 0), any);
    assert!(monsters(&d, 0).is_empty());
    assert!(d.players[0].spell_traps[0].is_none());
}

#[test]
fn order_to_smash_tributes_a_low_level_normal_monster_to_destroy_up_to_2_spells_and_traps() {
    let mut d = duel(&[]);
    set_trap(&mut d, 0, 0, ORDER_TO_SMASH);
    atk_pos(&mut d, 0, 0, SILVER_FANG);
    atk_pos(&mut d, 0, 1, MUSHROOM_MAN);
    up_st(&mut d, 1, 0, SPELL_ECONOMICS);
    set_trap(&mut d, 1, 1, TRAP_HOLE);
    set_trap(&mut d, 1, 2, TRAP_HOLE);
    let opts = options_at(&d, st(0, 0));
    assert_eq!(opts, vec![vec![m(0, 1)]], "Level 2 or lower only");
    play(&mut d, st(0, 0), any);
    assert!(in_grave(&d, 0, MUSHROOM_MAN));
    assert_eq!(d.players[1].spell_traps.iter().flatten().count(), 1, "2 destroyed");
}

const PROTECTOR_OF_THE_SANCTUARY: CardId = 24221739;
const BATTLE_OX: CardId = 5053103;
const SANGAN: CardId = 26202165;
const SKULL_SERV: CardId = 32274490;
const CARD_DESTRUCTION_SPELL: CardId = 72892473;

/// Your Main Phase with Skull Servant (Level 1), Battle Ox (Level 4) and
/// Silver Fang (Level 3) face-up, Sangan (an Effect Monster) and the Sword
/// in your hand.
fn soul_eater() -> Duel {
    let mut d = third(&[SWORD_OF_THE_SOUL_EATER]);
    atk_pos(&mut d, 0, 0, SKULL_SERV);
    atk_pos(&mut d, 0, 1, BATTLE_OX);
    atk_pos(&mut d, 0, 2, SILVER_FANG);
    atk_pos(&mut d, 0, 3, SANGAN);
    d
}

#[test]
fn sword_of_the_soul_eater_tributes_the_other_normal_monsters() {
    let mut d = soul_eater();
    // A Level 3 or lower Normal Monster: not Battle Ox, not Sangan.
    let opts = options_at(&d, hand0());
    assert_eq!(opts.len(), 2, "{opts:?}");
    assert!(opts.contains(&vec![m(0, 0)]) && opts.contains(&vec![m(0, 2)]));
    start(&mut d, hand0(), |t| t == [m(0, 0)]);
    // The Tribute is the cost: gone before it resolves.
    assert!(in_grave(&d, 0, BATTLE_OX) && in_grave(&d, 0, SILVER_FANG), "{:?}", monsters(&d, 0));
    assert!(monsters(&d, 0).contains(&SANGAN));
    run(&mut d);
    // Skull Servant: 300 + 2 x 1000.
    assert_eq!(atk(&d, 0, 0), 2300);
    assert!(d.players[0].spell_traps.iter().flatten().any(|f| f.card == SWORD_OF_THE_SOUL_EATER && f.equipped_to.is_some()));
}

#[test]
fn sword_of_the_soul_eater_needs_another_normal_monster() {
    let mut d = third(&[SWORD_OF_THE_SOUL_EATER]);
    atk_pos(&mut d, 0, 0, SKULL_SERV);
    atk_pos(&mut d, 0, 1, SANGAN);
    assert!(options_at(&d, hand0()).is_empty());
    // A Level 4 one is Tributed, though it can't be equipped; face-down too.
    set_monster(&mut d, 0, 2, BATTLE_OX);
    assert_eq!(options_at(&d, hand0()), vec![vec![m(0, 0)]]);
    play(&mut d, hand0(), any);
    assert_eq!(atk(&d, 0, 0), 1300);
    assert!(in_grave(&d, 0, BATTLE_OX));
}

/// Player 0's turn 3, the opponent's Protector of the Sanctuary face-up.
fn sanctuary(hand: &[CardId]) -> Duel {
    let mut d = third(hand);
    atk_pos(&mut d, 1, 0, PROTECTOR_OF_THE_SANCTUARY);
    d.players[0].deck = vec![SILVER_FANG; 10].into();
    d.players[1].deck = vec![SILVER_FANG; 10].into();
    d
}

#[test]
fn protector_of_the_sanctuary_stops_what_would_make_its_opponent_draw() {
    let d = sanctuary(&[POT_OF_GREED, CARD_DESTRUCTION_SPELL]);
    assert!(options_at(&d, CardRef::hand(0, 0)).is_empty(), "Pot of Greed");
    assert!(options_at(&d, CardRef::hand(0, 1)).is_empty(), "Card Destruction");
    // Its own controller draws as ever.
    let mut d = sanctuary(&[POT_OF_GREED]);
    d.players[1].monsters[0] = None;
    atk_pos(&mut d, 0, 0, PROTECTOR_OF_THE_SANCTUARY);
    play(&mut d, CardRef::hand(0, 0), any);
    assert_eq!(d.players[0].hand.len(), 2);
}

#[test]
fn protector_of_the_sanctuary_lets_the_draw_phase_draw() {
    let mut d = sanctuary(&[]);
    // Player 1's turn, then player 0's: player 0 draws in the Draw Phase.
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main1);
    assert_eq!(d.players[0].hand.len(), 1);
}

#[test]
fn protector_of_the_sanctuary_morphing_jar_still_flips() {
    let mut d = sanctuary(&[SILVER_FANG, SILVER_FANG]);
    place(&mut d, 0, 2, MORPHING_JAR, Position::FaceDownDefense);
    d.players[1].hand = vec![SILVER_FANG].into();
    flip(&mut d, 2);
    // Both discard; only the Protector's controller draws 5.
    assert_eq!(d.players[0].hand.len(), 0);
    assert_eq!(d.players[1].hand.len(), 5);
    assert_eq!(d.players[0].deck.len(), 10, "no draw, no Deck-out");
}
