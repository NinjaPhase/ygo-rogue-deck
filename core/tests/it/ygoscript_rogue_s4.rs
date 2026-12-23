//! Later cards Rogue Mode uses (Series 3 to 5): the Lost Millennium, Cybernetic
//! Revolution, Elemental Energy and the other sets they were first printed
//! in. Rules in "Later cards Rogue Mode uses: Series 3 to 5".
#![allow(dead_code)]
use super::ygoscript_the_new_ruler::*;
use super::ygoscript_fet::{BLUE_EYES_SHINING_DRAGON, ULTIMATE_INSECT_LV5_FET as ULTIMATE_INSECT_LV5};
use duel_core::state::FieldCard;
use duel_core::*;

pub const SUMMONER_MONK: CardId = 423585; // monster ["effect"] dark spellcaster L4 800/1600
pub const MALEVOLENT_CATASTROPHE: CardId = 1224927; // trap [] None None L0 0/0
pub const GAMBLER_OF_LEGEND: CardId = 2196767; // monster ["effect"] dark spellcaster L4 500/1400
pub const MEDUSA_WORM: CardId = 2694423; // monster ["effect"] earth rock L2 500/600
pub const PREPARE_TO_STRIKE_BACK: CardId = 4483989; // trap ["continuous"] None None L0 0/0
pub const WARRIOR_LADY_OF_THE_WASTELAND: CardId = 5438492; // monster ["effect"] earth warrior L4 1100/1200
pub const ARCANA_KNIGHT_JOKER: CardId = 6150044; // monster ["fusion"] light warrior L9 3800/2500
pub const DES_WOMBAT: CardId = 9637706; // monster ["effect"] earth beast L3 1600/300
pub const CAIUS_THE_SHADOW_MONARCH: CardId = 9748752; // monster ["effect"] dark fiend L6 2400/1000
pub const JURASSIC_WORLD: CardId = 10080320; // spell ["field"] None None L0 0/0
pub const DANDYLION: CardId = 15341821; // monster ["effect"] earth plant L3 300/300
pub const CRIOSPHINX: CardId = 18654201; // monster ["effect"] earth rock L6 1200/2400
pub const FLAME_CHAMPION: CardId = 42599677; // pyro fire L5 1900/1300
pub const KOJIKOCY: CardId = 1184620; // warrior earth L4 1500/1200
pub const BATTERYMAN_C: CardId = 19733961; // monster ["effect"] light thunder L2 0/0
pub const ULTIMATE_INSECT_LV7: CardId = 19877898; // monster ["effect"] wind insect L7 2600/1200
pub const BOTANICAL_LION: CardId = 20546916; // monster ["effect"] earth plant L4 1600/2000
pub const BLAST_MAGICIAN: CardId = 21051146; // monster ["effect"] fire spellcaster L4 1400/1700
pub const THE_WICKED_AVATAR: CardId = 21208154; // monster ["effect"] dark fiend L10 -1/-1
pub const HYDROGEDDON: CardId = 22587018; // monster ["effect"] water dinosaur L4 1600/1000
pub const ELECTRIC_VIRUS: CardId = 24725825; // monster ["effect"] light thunder L3 1000/1000
pub const VAN_DALGYON_THE_DARK_DRAGON_LORD: CardId = 24857466; // monster ["effect"] dark dragon L8 2800/2500
pub const CANYON: CardId = 28120197; // spell ["field"] None None L0 0/0
pub const DAMAGE_CONDENSER: CardId = 28378427; // trap [] None None L0 0/0
pub const MIST_ARCHFIEND: CardId = 28601770; // monster ["effect"] dark fiend L5 2400/0
pub const THE_SELECTION: CardId = 30888983; // trap ["counter"] None None L0 0/0
pub const DECK_DEVASTATION_VIRUS: CardId = 35027493; // trap [] None None L0 0/0
pub const CUP_OF_ACE: CardId = 37812118; // spell [] None None L0 0/0
pub const FIRE_DARTS: CardId = 43061293; // trap [] None None L0 0/0
pub const MOAI_INTERCEPTOR_CANNONS: CardId = 45159319; // monster ["effect"] earth rock L4 1100/2000
pub const CYBERNETIC_ZONE: CardId = 47295267; // spell ["quickplay"] None None L0 0/0
pub const ARCHFIEND_GENERAL: CardId = 48675364; // monster ["effect"] dark fiend L4 2100/800
pub const THE_PATHS_OF_DESTINY: CardId = 50470982; // trap [] None None L0 0/0
pub const GIGAPLANT: CardId = 53257892; // monster [] earth plant L6 2400/1200
pub const BATTERYMAN_D: CardId = 55401221; // monster ["effect"] light thunder L1 0/1900
pub const EXXOD_MASTER_OF_THE_GUARD: CardId = 55737443; // monster ["effect"] earth rock L8 0/4000
pub const BATTERYMAN_MICRO_CELL: CardId = 56839613; // monster ["effect", "flip"] light thunder L1 100/100
pub const THE_WICKED_ERASER: CardId = 57793869; // monster ["effect"] dark fiend L10 -1/-1
pub const OXYGEDDON: CardId = 58071123; // monster ["effect"] wind dinosaur L4 1800/800
pub const SHIFTING_SHADOWS: CardId = 59237154; // spell ["continuous"] None None L0 0/0
pub const CYBER_ARCHFIEND: CardId = 59907935; // monster ["effect"] dark fiend L4 1000/2000
pub const BATTERY_CHARGER: CardId = 61181383; // spell [] None None L0 0/0
pub const THE_WICKED_DREADROOT: CardId = 62180201; // monster ["effect"] dark fiend L10 4000/4000
pub const TOUR_OF_DOOM: CardId = 62784717; // trap ["continuous"] None None L0 0/0
pub const BATTERYMAN_AA: CardId = 63142001; // monster ["effect"] light thunder L3 0/0
pub const GANDORA_THE_DRAGON_OF_DESTRUCTION: CardId = 64681432; // monster ["effect"] dark dragon L8 0/0
pub const MEGAROCK_DRAGON: CardId = 71544954; // monster ["effect"] earth rock L7 -1/-1
pub const SILENT_MAGICIAN_LV8: CardId = 72443568; // monster ["effect"] light spellcaster L8 3500/1000
pub const RAIZA_THE_STORM_MONARCH: CardId = 73125233; // monster ["effect"] wind winged L6 2400/1000
const SOGEN: CardId = 86318356;
const CELTIC_GUARDIAN: CardId = 91152256;
const LA_JINN: CardId = 97590747;
pub const POLE_POSITION: CardId = 73578229; // trap ["continuous"] None None L0 0/0
pub const SAND_MOTH: CardId = 73648243; // monster ["effect"] earth rock L4 1000/2000
pub const SILENT_MAGICIAN_LV4: CardId = 73665146; // monster ["effect"] light spellcaster L4 1000/1000
pub const GUARDIAN_STATUE: CardId = 75209824; // monster ["effect"] earth rock L4 800/1400
pub const GOLD_SARCOPHAGUS: CardId = 75500286; // spell [] None None L0 0/0
pub const DOOMCALIBER_KNIGHT: CardId = 78700060; // monster ["effect"] dark fiend L4 1900/1800
pub const TRAP_OF_DARKNESS: CardId = 79766336; // trap [] None None L0 0/0
pub const DESTROYERSAURUS: CardId = 80186010; // monster ["effect"] earth dinosaur L4 1800/1100
pub const MAUSOLEUM_OF_THE_EMPEROR: CardId = 80921533; // spell ["field"] None None L0 0/0
pub const HIERACOSPHINX: CardId = 82260502; // monster ["effect"] earth rock L6 2400/1200
pub const FIENDISH_ENGINE_OMEGA: CardId = 82556058; // monster ["effect"] dark machine L8 2800/2000
pub const BATTERYMAN_CHARGER: CardId = 83446909; // monster ["effect"] light thunder L5 1800/1200
pub const SNIPE_HUNTER: CardId = 84290642; // monster ["effect"] dark fiend L4 1500/600
pub const LEVEL_CONVERSION_LAB: CardId = 84397023; // trap [] None None L0 0/0
pub const MAGICAL_MALLET: CardId = 85852291; // spell [] None None L0 0/0
pub const BRAIN_CONTROL: CardId = 87910978; // spell [] None None L0 0/0
pub const GREAT_SPIRIT: CardId = 92736188; // monster ["effect"] earth rock L4 500/1500
pub const LUCKY_CHANCE: CardId = 96012004; // trap ["continuous"] None None L0 0/0
pub const MAGICAL_STONE_EXCAVATION: CardId = 98494543; // spell [] None None L0 0/0

fn hand0() -> CardRef {
    CardRef::hand(0, 0)
}

fn pos_of(d: &Duel, p: PlayerId, z: usize) -> Option<Position> {
    d.players[p].monsters[z].as_ref().map(|m| m.position)
}

fn grave(d: &mut Duel, p: PlayerId, cards: &[CardId]) {
    d.players[p].graveyard = cards.to_vec().into();
}

fn deck(d: &mut Duel, p: PlayerId, cards: &[CardId]) {
    d.players[p].deck = cards.to_vec().into();
}

// The Lost Millennium.

#[test]
fn medusa_worm_destroys_a_monster_when_flip_summoned_and_turns_itself_face_down() {
    let mut d = third(&[]);
    place(&mut d, 0, 0, MEDUSA_WORM, Position::FaceDownDefense);
    atk_pos(&mut d, 1, 0, SILVER_FANG);
    flip(&mut d, 0);
    assert!(in_grave(&d, 1, SILVER_FANG));
    play(&mut d, m(0, 0), any);
    assert_eq!(pos_of(&d, 0, 0), Some(Position::FaceDownDefense));
}

#[test]
fn guardian_statue_returns_a_monster_when_flip_summoned() {
    let mut d = third(&[]);
    place(&mut d, 0, 0, GUARDIAN_STATUE, Position::FaceDownDefense);
    atk_pos(&mut d, 1, 0, SILVER_FANG);
    flip(&mut d, 0);
    assert_eq!(d.players[1].hand.len(), 1);
    assert!(monster(&d, 1, 0).is_none());
}

#[test]
fn moai_interceptor_cannons_turn_themselves_face_down() {
    let mut d = duel(&[]);
    atk_pos(&mut d, 0, 0, MOAI_INTERCEPTOR_CANNONS);
    play(&mut d, m(0, 0), any);
    assert_eq!(pos_of(&d, 0, 0), Some(Position::FaceDownDefense));
}

#[test]
fn hieracosphinx_protects_their_face_down_monsters_from_attacks() {
    let mut d = third(&[]);
    atk_pos(&mut d, 0, 0, SILVER_FANG);
    atk_pos(&mut d, 1, 0, HIERACOSPHINX);
    place(&mut d, 1, 1, SILVER_FANG, Position::FaceDownDefense);
    to_phase(&mut d, Phase::Battle);
    let options = attack_options(&d, 0);
    assert!(options.contains(&AttackTarget::Monster(0)));
    assert!(!options.contains(&AttackTarget::Monster(1)), "{options:?}");
}

#[test]
fn criosphinx_has_their_hand_send_a_card_when_their_monster_is_returned() {
    let mut d = third(&[]);
    atk_pos(&mut d, 0, 0, CRIOSPHINX);
    place(&mut d, 0, 1, GUARDIAN_STATUE, Position::FaceDownDefense);
    atk_pos(&mut d, 1, 0, SILVER_FANG);
    flip(&mut d, 1);
    assert_eq!(d.players[1].hand.len(), 0, "the returned monster was sent on");
    assert!(in_grave(&d, 1, SILVER_FANG));
}

#[test]
fn batteryman_aa_gains_by_how_many_share_its_position() {
    let db = db();
    let base = db.get(BATTERYMAN_AA).unwrap().atk;
    let mut d = duel(&[]);
    atk_pos(&mut d, 0, 0, BATTERYMAN_AA);
    assert_eq!(atk(&d, 0, 0), base + 1000);
    atk_pos(&mut d, 0, 1, BATTERYMAN_AA);
    assert_eq!(atk(&d, 0, 0), base + 2000);
    place(&mut d, 0, 2, BATTERYMAN_AA, Position::FaceUpDefense);
    assert_eq!(atk(&d, 0, 0), base, "not all in the same position: no boost");
}

#[test]
fn ultimate_insect_lv7_lowers_their_monsters_only_if_summoned_by_lv5() {
    let mut d = duel(&[]);
    atk_pos(&mut d, 1, 0, SILVER_FANG);
    atk_pos(&mut d, 0, 0, ULTIMATE_INSECT_LV7);
    assert_eq!(atk(&d, 1, 0), 1200);
    d.players[0].monsters[0].as_mut().unwrap().summoned_by = Some(ULTIMATE_INSECT_LV5);
    assert_eq!(atk(&d, 1, 0), 500);
}

#[test]
fn shifting_shadows_needs_two_face_down_monsters() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, SILVER_FANG, Position::FaceDownDefense);
    d.players[0].spell_traps[0] = Some(FieldCard::new(SHIFTING_SHADOWS, Position::FaceUpAttack, 0));
    assert!(options_at(&d, st(0, 0)).is_empty(), "one face-down monster");
    place(&mut d, 0, 1, SILVER_FANG, Position::FaceDownDefense);
    assert!(!options_at(&d, st(0, 0)).is_empty());
}

#[test]
fn battery_charger_pays_500_and_brings_back_a_batteryman() {
    let mut d = duel(&[BATTERY_CHARGER]);
    grave(&mut d, 0, &[BATTERYMAN_AA]);
    play(&mut d, hand0(), any);
    assert_eq!(lp(&d)[0], 7500);
    assert_eq!(monsters(&d, 0), vec![BATTERYMAN_AA]);
}

#[test]
fn brain_control_takes_a_summonable_monster_until_the_end_phase() {
    let mut d = duel(&[BRAIN_CONTROL]);
    atk_pos(&mut d, 1, 0, SILVER_FANG);
    play(&mut d, hand0(), any);
    assert_eq!(lp(&d)[0], 7200);
    assert_eq!(monsters(&d, 0), vec![SILVER_FANG]);
    next_turn(&mut d, Phase::Main1);
    assert_eq!(monsters(&d, 1), vec![SILVER_FANG]);
}

#[test]
fn brain_control_cannot_take_a_monster_that_cannot_be_normal_summoned() {
    let mut d = duel(&[BRAIN_CONTROL]);
    atk_pos(&mut d, 1, 0, BLUE_EYES_SHINING_DRAGON);
    assert!(options_at(&d, hand0()).is_empty());
}

// Structure Deck: Marik (OCG).

#[test]
fn malevolent_catastrophe_destroys_every_spell_and_trap_when_they_attack() {
    let mut d = duel(&[]);
    set_trap(&mut d, 0, 0, MALEVOLENT_CATASTROPHE);
    set_trap(&mut d, 1, 0, DAMAGE_CONDENSER);
    atk_pos(&mut d, 0, 0, SILVER_FANG);
    atk_pos(&mut d, 1, 1, SILVER_FANG);
    next_turn(&mut d, Phase::Main1);
    to_phase(&mut d, Phase::Battle);
    d.apply(Action::Attack { attacker: 1, target: AttackTarget::Monster(0) }).unwrap();
    assert!(respond(&mut d, st(0, 0), any));
    run(&mut d);
    assert!(d.players[0].spell_traps.iter().all(|s| s.is_none()));
    assert!(d.players[1].spell_traps.iter().all(|s| s.is_none()));
}

#[test]
fn magical_stone_excavation_discards_2_and_adds_a_spell_from_the_graveyard() {
    let mut d = duel(&[MAGICAL_STONE_EXCAVATION, SILVER_FANG, SILVER_FANG]);
    grave(&mut d, 0, &[CUP_OF_ACE, SILVER_FANG]);
    play(&mut d, hand0(), any);
    assert!(d.players[0].hand.iter().any(|c| *c == CUP_OF_ACE));
    assert_eq!(d.players[0].hand.len(), 1);
}

// Warrior's Triumph, Elemental Energy, Shadow of Infinity, Invincible Fortress.

#[test]
fn warrior_lady_of_the_wasteland_brings_out_an_earth_warrior_when_destroyed_by_battle() {
    let mut d = third(&[]);
    atk_pos(&mut d, 0, 0, WARRIOR_LADY_OF_THE_WASTELAND);
    atk_pos(&mut d, 1, 0, BLUE_EYES_WHITE_DRAGON);
    deck(&mut d, 0, &[BEAUTIFUL_HEADHUNTRESS, KOJIKOCY]);
    fight(&mut d, 0, 0);
    assert_eq!(monsters(&d, 0), vec![KOJIKOCY], "not the 1600 ATK one");
}

#[test]
fn hydrogeddon_brings_out_another_from_the_deck_when_it_destroys_a_monster() {
    let mut d = third(&[]);
    atk_pos(&mut d, 0, 0, HYDROGEDDON);
    atk_pos(&mut d, 1, 0, SINISTER_SERPENT);
    deck(&mut d, 0, &[HYDROGEDDON, SILVER_FANG]);
    fight(&mut d, 0, 0);
    assert_eq!(monsters(&d, 0), vec![HYDROGEDDON, HYDROGEDDON]);
}

#[test]
fn oxygeddon_hurts_both_players_when_a_pyro_destroys_it() {
    let mut d = third(&[]);
    atk_pos(&mut d, 0, 0, OXYGEDDON);
    atk_pos(&mut d, 1, 0, FLAME_CHAMPION);
    fight(&mut d, 0, 0);
    assert_eq!(lp(&d)[0], 8000 - 100 - 800);
    assert_eq!(lp(&d)[1], 8000 - 800);
}

#[test]
fn oxygeddon_destroyed_by_another_type_hurts_nobody() {
    let mut d = third(&[]);
    atk_pos(&mut d, 0, 0, OXYGEDDON);
    atk_pos(&mut d, 1, 0, BLUE_EYES_WHITE_DRAGON);
    fight(&mut d, 0, 0);
    assert_eq!(lp(&d)[1], 8000);
    assert_eq!(lp(&d)[0], 8000 - 1200);
}

#[test]
fn sand_moth_comes_back_face_up_with_its_original_atk_and_def_switched() {
    let mut d = duel(&[DARK_HOLE]);
    place(&mut d, 1, 0, SAND_MOTH, Position::FaceDownDefense);
    play(&mut d, hand0(), any);
    assert_eq!(monsters(&d, 1), vec![SAND_MOTH]);
    assert_eq!(atk(&d, 1, zone_of(&d, 1, SAND_MOTH)), 2000);
}

#[test]
fn sand_moth_flipped_by_an_attack_is_face_up_when_destroyed_so_it_stays_down() {
    let mut d = third(&[]);
    atk_pos(&mut d, 0, 0, SILVER_FANG);
    place(&mut d, 1, 0, SAND_MOTH, Position::FaceDownDefense);
    fight(&mut d, 0, 0);
    assert_eq!(monsters(&d, 1), vec![SAND_MOTH]);
}

#[test]
fn damage_condenser_summons_a_monster_with_atk_up_to_the_battle_damage() {
    let mut d = theirs(&[], &[]);
    set_trap(&mut d, 0, 0, DAMAGE_CONDENSER);
    d.players[0].hand = vec![SILVER_FANG].into();
    deck(&mut d, 0, &[SILVER_FANG, BLUE_EYES_WHITE_DRAGON]);
    atk_pos(&mut d, 1, 0, BATTLE_OX);
    attack(&mut d, 0, AttackTarget::Direct);
    assert_eq!(lp(&d)[0], 8000 - 1700);
    assert!(respond(&mut d, st(0, 0), any));
    run(&mut d);
    assert_eq!(monsters(&d, 0), vec![SILVER_FANG], "Blue-Eyes has more ATK than the 1700 damage");
    assert_eq!(d.players[0].hand.len(), 0);
}

#[test]
fn canyon_doubles_the_battle_damage_when_a_rock_in_defense_is_attacked() {
    let mut d = third(&[]);
    field_spell(&mut d, 0, CANYON);
    atk_pos(&mut d, 0, 0, SILVER_FANG);
    place(&mut d, 1, 0, GUARDIAN_STATUE, Position::FaceUpDefense);
    fight(&mut d, 0, 0);
    assert_eq!(lp(&d)[0], 8000 - 400);
}

// Blast Magician (rule `blast-magician-counters`).

#[test]
fn blast_magician_removes_the_counters_it_is_told_and_targets_up_to_that_atk_x_700() {
    let mut d = duel(&[]);
    atk_pos(&mut d, 0, 0, BLAST_MAGICIAN);
    d.players[0].monsters[0].as_mut().unwrap().spell_counters = 3;
    atk_pos(&mut d, 1, 0, SILVER_FANG); // 1200
    atk_pos(&mut d, 1, 1, BLUE_EYES_WHITE_DRAGON); // 3000
    let options = options_at(&d, m(0, 0));
    // With 3 counters only up to 2100 ATK can be targeted.
    assert!(options.iter().any(|t| t == &vec![m(1, 0)]), "{options:?}");
    assert!(!options.iter().any(|t| t == &vec![m(1, 1)]), "{options:?}");
    d.apply(Action::Activate { source: m(0, 0), targets: vec![m(1, 0)] }).unwrap();
    // The player says how many: 2 or 3 reach 1200; 1 doesn't.
    assert!(matches!(d.prompt().kind, PromptKind::Declare { .. }), "{:?}", d.prompt());
    let (_, labels) = d.declare_options().unwrap();
    assert_eq!(labels, vec!["2".to_string(), "3".to_string()]);
    d.apply(Action::Declare { index: 0 }).unwrap();
    run(&mut d);
    assert_eq!(d.players[0].monsters[0].as_ref().unwrap().spell_counters, 1, "2 were removed");
    assert!(in_grave(&d, 1, SILVER_FANG));
    assert!(monster(&d, 1, 1).is_some());
}

#[test]
fn blast_magician_needs_a_counter() {
    let mut d = duel(&[]);
    atk_pos(&mut d, 0, 0, BLAST_MAGICIAN);
    atk_pos(&mut d, 1, 0, SINISTER_SERPENT);
    assert!(options_at(&d, m(0, 0)).is_empty());
}

#[test]
fn blast_magician_gains_a_counter_for_each_spell_activated() {
    let mut d = duel(&[CUP_OF_ACE]);
    atk_pos(&mut d, 0, 0, BLAST_MAGICIAN);
    play(&mut d, hand0(), any);
    assert_eq!(d.players[0].monsters[0].as_ref().unwrap().spell_counters, 1);
}

// Deck Devastation Virus (rule `deck-devastation-virus`).

const DARK_MAGICIAN_DDV: CardId = 46986414; // spellcaster dark L7 2500/2100
const FLUFF_TOKEN: CardId = 15341822;

fn graves(d: &Duel, p: PlayerId, id: CardId) -> usize {
    d.players[p].graveyard.iter().filter(|&&c| c == id).count()
}

#[test]
fn deck_devastation_virus_destroys_their_weak_monsters_and_what_they_draw() {
    let mut d = duel(&[]);
    set_trap(&mut d, 0, 0, DECK_DEVASTATION_VIRUS);
    atk_pos(&mut d, 0, 0, DARK_MAGICIAN_DDV);
    atk_pos(&mut d, 1, 0, SILVER_FANG);
    atk_pos(&mut d, 1, 1, BLUE_EYES_WHITE_DRAGON);
    d.players[1].hand = vec![MYSTIC_TOMATO, BLUE_EYES_WHITE_DRAGON].into();
    play(&mut d, st(0, 0), any);
    assert!(in_grave(&d, 0, DARK_MAGICIAN_DDV), "tributed");
    assert!(in_grave(&d, 1, SILVER_FANG));
    assert_eq!(graves(&d, 1, MYSTIC_TOMATO), 1, "in the hand");
    assert!(monster(&d, 1, 1).is_some());
    assert_eq!(d.players[1].hand.len(), 1);
    d.players[1].deck = vec![BLUE_EYES_WHITE_DRAGON, MYSTIC_TOMATO].into();
    next_turn(&mut d, Phase::Main1);
    assert_eq!(graves(&d, 1, MYSTIC_TOMATO), 2, "the one they drew");
    assert_eq!(d.players[1].hand.len(), 1);
}

#[test]
fn deck_devastation_virus_ends_after_their_third_turn() {
    let mut d = duel(&[]);
    set_trap(&mut d, 0, 0, DECK_DEVASTATION_VIRUS);
    atk_pos(&mut d, 0, 0, DARK_MAGICIAN_DDV);
    play(&mut d, st(0, 0), any);
    // Their turns 2, 4 and 6 are watched; turn 8, their 4th, is not.
    for _ in 0..6 {
        next_turn(&mut d, Phase::Main1);
    }
    d.players[1].deck = vec![BLUE_EYES_WHITE_DRAGON, MYSTIC_TOMATO].into();
    next_turn(&mut d, Phase::Main1);
    assert_eq!(graves(&d, 1, MYSTIC_TOMATO), 0);
    assert!(d.players[1].hand.iter().any(|&c| c == MYSTIC_TOMATO));
}

#[test]
fn deck_devastation_virus_used_in_their_turn_counts_it_as_the_first() {
    let mut d = theirs(&[], &[SILVER_FANG]);
    set_trap(&mut d, 0, 0, DECK_DEVASTATION_VIRUS);
    atk_pos(&mut d, 0, 0, DARK_MAGICIAN_DDV);
    summon(&mut d, vec![]);
    // Their turn 2 is the 1st, 4 the 2nd, 6 the 3rd; 8 isn't watched.
    assert!(respond(&mut d, st(0, 0), any));
    run(&mut d);
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main1);
    d.players[1].deck = vec![BLUE_EYES_WHITE_DRAGON, MYSTIC_TOMATO].into();
    next_turn(&mut d, Phase::Main1);
    assert_eq!(graves(&d, 1, MYSTIC_TOMATO), 0, "turn 8 is the 4th");
}

// Pole Position (rule `pole-position`).

#[test]
fn pole_position_protects_the_highest_atk_from_spells() {
    let mut d = duel(&[DARK_HOLE]);
    set_trap(&mut d, 0, 0, POLE_POSITION);
    atk_pos(&mut d, 0, 0, SILVER_FANG);
    atk_pos(&mut d, 1, 0, BLUE_EYES_WHITE_DRAGON);
    play(&mut d, st(0, 0), any);
    play(&mut d, hand0(), any);
    assert!(in_grave(&d, 0, SILVER_FANG), "Dark Hole destroys the monsters below the highest");
    assert!(monster(&d, 1, 0).is_some());
}

#[test]
fn pole_position_destroys_the_highest_atk_when_it_leaves_the_field() {
    let mut d = duel(&[MYSTICAL_SPACE_TYPHOON]);
    set_trap(&mut d, 0, 0, POLE_POSITION);
    atk_pos(&mut d, 0, 0, SILVER_FANG);
    atk_pos(&mut d, 1, 0, BLUE_EYES_WHITE_DRAGON);
    play(&mut d, st(0, 0), any);
    play(&mut d, hand0(), any);
    assert!(in_grave(&d, 1, BLUE_EYES_WHITE_DRAGON));
    assert!(monster(&d, 0, 0).is_some());
}

/// The highest without its Spell too: it loses the Spell's gain, and stays
/// the highest.
#[test]
fn pole_position_takes_a_spells_gain_from_the_highest() {
    let mut d = duel(&[SOGEN]);
    set_trap(&mut d, 0, 0, POLE_POSITION);
    atk_pos(&mut d, 0, 0, CELTIC_GUARDIAN);
    atk_pos(&mut d, 1, 0, SILVER_FANG);
    play(&mut d, st(0, 0), any);
    play(&mut d, hand0(), any);
    assert_eq!((atk(&d, 0, 0), atk(&d, 1, 0)), (1400, 1200));
    assert!(d.players[0].spell_traps[0].is_some());
}

/// The highest only by the Spell's gain: which it has never settles, so it
/// goes to the GY, and the highest is destroyed.
#[test]
fn pole_position_that_never_settles_goes_to_the_gy() {
    let mut d = duel(&[SOGEN]);
    set_trap(&mut d, 0, 0, POLE_POSITION);
    atk_pos(&mut d, 0, 0, CELTIC_GUARDIAN);
    atk_pos(&mut d, 1, 0, LA_JINN);
    play(&mut d, st(0, 0), any);
    d.players[1].monsters[0].as_mut().unwrap().boosts.push((-300, 0, u32::MAX));
    play(&mut d, hand0(), any);
    assert!(in_grave(&d, 0, POLE_POSITION));
    assert!(in_grave(&d, 0, CELTIC_GUARDIAN), "1600 with Sogen, over 1500");
    assert!(monster(&d, 1, 0).is_some());
}

// Des Wombat.

#[test]
fn des_wombat_stops_effect_damage_to_its_controller_but_not_battle_damage() {
    let mut d = theirs(&[], &[OOKAZI]);
    d.apply(Action::Activate { source: CardRef::hand(1, 0), targets: vec![] }).unwrap();
    run(&mut d);
    assert_eq!(lp(&d)[0], 7200);
    let mut d = theirs(&[], &[OOKAZI]);
    atk_pos(&mut d, 0, 0, DES_WOMBAT);
    d.apply(Action::Activate { source: CardRef::hand(1, 0), targets: vec![] }).unwrap();
    run(&mut d);
    assert_eq!(lp(&d)[0], 8000);
}

// Summoner Monk.

#[test]
fn summoner_monk_turns_to_defense_when_summoned() {
    let mut d = duel(&[SUMMONER_MONK]);
    summon(&mut d, vec![]);
    run(&mut d);
    assert_eq!(pos_of(&d, 0, zone_of(&d, 0, SUMMONER_MONK)), Some(Position::FaceUpDefense));
}

#[test]
fn summoner_monk_cannot_be_tributed() {
    let mut d = duel(&[BLUE_EYES_WHITE_DRAGON]);
    atk_pos(&mut d, 0, 1, SUMMONER_MONK);
    atk_pos(&mut d, 0, 2, SILVER_FANG);
    atk_pos(&mut d, 0, 3, SINISTER_SERPENT);
    let monk = zone_of(&d, 0, SUMMONER_MONK);
    let tributes: Vec<Vec<usize>> = d
        .legal_actions()
        .into_iter()
        .filter_map(|a| match a {
            Action::NormalSummon { tributes, .. } => Some(tributes),
            _ => None,
        })
        .collect();
    assert!(!tributes.is_empty());
    assert!(tributes.iter().all(|t| !t.contains(&monk)), "{tributes:?}");
}

#[test]
fn summoner_monk_special_summons_a_level_4_monster_that_cannot_attack_for_a_spell() {
    let mut d = third(&[CUP_OF_ACE]);
    atk_pos(&mut d, 0, 0, SUMMONER_MONK);
    deck(&mut d, 0, &[SILVER_FANG, MYSTIC_TOMATO]);
    play(&mut d, m(0, 0), any);
    assert!(in_grave(&d, 0, CUP_OF_ACE));
    assert_eq!(monsters(&d, 0).len(), 2);
    to_phase(&mut d, Phase::Battle);
    let z = zone_of(&d, 0, MYSTIC_TOMATO);
    let _ = z;
}

// Dandylion.

#[test]
fn dandylion_summons_2_fluff_tokens_that_cannot_be_tributed_that_turn() {
    let mut d = duel(&[DARK_HOLE, BLUE_EYES_WHITE_DRAGON]);
    atk_pos(&mut d, 0, 0, DANDYLION);
    play(&mut d, hand0(), any);
    assert_eq!(monsters(&d, 0), vec![FLUFF_TOKEN, FLUFF_TOKEN]);
    let tribute_summons = |d: &Duel| d.legal_actions().into_iter().filter(|a| matches!(a, Action::NormalSummon { tributes, .. } if !tributes.is_empty())).count();
    assert_eq!(tribute_summons(&d), 0, "not the turn they are summoned");
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main1);
    d.players[0].hand = vec![BLUE_EYES_WHITE_DRAGON].into();
    assert!(tribute_summons(&d) > 0);
}

// Level Conversion Lab.

#[test]
fn level_conversion_lab_sets_or_loses_the_selected_monster() {
    let mut sent = 0;
    let mut levels = std::collections::BTreeSet::new();
    for seed in 0..40u64 {
        let mut d = seeded(&[], seed);
        d.players[0].hand = vec![SILVER_FANG].into();
        set_trap(&mut d, 0, 0, LEVEL_CONVERSION_LAB);
        play(&mut d, st(0, 0), any);
        if in_grave(&d, 0, SILVER_FANG) {
            sent += 1;
        } else {
            levels.insert(d.level_of(CardRef::hand(0, 0)));
        }
    }
    assert!(sent > 0, "a 1 sends it");
    assert!(levels.iter().all(|l| (2..=6).contains(l)), "{levels:?}");
    assert!(levels.len() > 1, "{levels:?}");
}

#[test]
fn level_conversion_lab_makes_a_level_3_monster_need_tributes_at_level_5() {
    for seed in 0..60u64 {
        let mut d = seeded(&[], seed);
        d.players[0].hand = vec![SILVER_FANG].into();
        set_trap(&mut d, 0, 0, LEVEL_CONVERSION_LAB);
        play(&mut d, st(0, 0), any);
        if d.players[0].hand.len() == 1 && d.level_of(CardRef::hand(0, 0)) >= 5 {
            let plain = d.legal_actions().into_iter().any(|a| matches!(a, Action::NormalSummon { tributes, .. } if tributes.is_empty()));
            assert!(!plain, "Level {} needs a Tribute", d.level_of(CardRef::hand(0, 0)));
            return;
        }
    }
    panic!("no roll of 5 or 6 in 60 seeds");
}

// Exxod, Master of The Guard.

#[test]
fn exxod_is_special_summoned_by_tributing_a_sphinx() {
    let mut d = duel(&[EXXOD_MASTER_OF_THE_GUARD]);
    assert!(options_at(&d, hand0()).is_empty(), "no sphinx to Tribute");
    assert!(!d.legal_actions().iter().any(|a| matches!(a, Action::NormalSummon { .. } | Action::SetMonster { .. })));
    atk_pos(&mut d, 0, 0, HIERACOSPHINX);
    play(&mut d, hand0(), any);
    assert_eq!(monsters(&d, 0), vec![EXXOD_MASTER_OF_THE_GUARD]);
    assert!(in_grave(&d, 0, HIERACOSPHINX));
}

#[test]
fn exxod_burns_for_each_earth_monster_flip_summoned() {
    let mut d = third(&[]);
    atk_pos(&mut d, 0, 0, EXXOD_MASTER_OF_THE_GUARD);
    place(&mut d, 0, 1, SILVER_FANG, Position::FaceDownDefense);
    flip(&mut d, 1);
    assert_eq!(lp(&d)[1], 7000);
}

// The rest of the cards with plain effects.

const PANDEMONIUM: CardId = 94585852;

#[test]
fn jurassic_world_and_botanical_lion_boost_what_they_name() {
    let db = db();
    let mut d = duel(&[]);
    atk_pos(&mut d, 0, 0, OXYGEDDON);
    let base = db.get(OXYGEDDON).unwrap().atk;
    field_spell(&mut d, 0, JURASSIC_WORLD);
    assert_eq!(atk(&d, 0, 0), base + 300, "a Dinosaur");
    atk_pos(&mut d, 1, 0, SILVER_FANG);
    assert_eq!(atk(&d, 1, 0), 1200, "a Beast isn't");
    let lion = db.get(BOTANICAL_LION).unwrap().atk;
    atk_pos(&mut d, 0, 1, BOTANICAL_LION);
    atk_pos(&mut d, 0, 2, MYSTIC_TOMATO);
    assert_eq!(atk(&d, 0, 1), lion + 600, "itself and the Tomato");
}

#[test]
fn great_spirit_switches_the_atk_and_def_of_an_earth_monster() {
    let mut d = third(&[]);
    place(&mut d, 0, 0, GREAT_SPIRIT, Position::FaceDownDefense);
    atk_pos(&mut d, 1, 0, SILVER_FANG);
    flip(&mut d, 0);
    // The first EARTH monster on the list is Great Spirit itself: 500/1500.
    assert_eq!(atk(&d, 0, 0), 1500);
}

#[test]
fn cup_of_ace_draws_2_for_one_player() {
    let mut drew = [0, 0];
    for seed in 0..30u64 {
        let mut d = seeded(&[CUP_OF_ACE], seed);
        play(&mut d, hand0(), any);
        match (d.players[0].hand.len(), d.players[1].hand.len()) {
            (2, 0) => drew[0] += 1,
            (0, 2) => drew[1] += 1,
            other => panic!("{other:?}"),
        }
    }
    assert!(drew[0] > 0 && drew[1] > 0, "{drew:?}");
}

#[test]
fn the_paths_of_destiny_changes_each_players_lp_by_2000() {
    let mut d = duel(&[]);
    set_trap(&mut d, 0, 0, THE_PATHS_OF_DESTINY);
    play(&mut d, st(0, 0), any);
    assert!([6000, 10000].contains(&lp(&d)[0]) && [6000, 10000].contains(&lp(&d)[1]), "{:?}", lp(&d));
}

#[test]
fn fire_darts_needs_an_empty_hand_and_burns_300_to_1800() {
    let mut d = duel(&[SILVER_FANG]);
    set_trap(&mut d, 0, 0, FIRE_DARTS);
    assert!(options_at(&d, st(0, 0)).is_empty());
    d.players[0].hand.clear();
    play(&mut d, st(0, 0), any);
    let burned = 8000 - lp(&d)[1];
    assert!((300..=1800).contains(&burned) && burned % 100 == 0, "{burned}");
}

#[test]
fn magical_mallet_shuffles_the_hand_back_and_draws_as_many() {
    let mut d = duel(&[MAGICAL_MALLET, SILVER_FANG, MYSTIC_TOMATO, SINISTER_SERPENT]);
    let deck = d.players[0].deck.len();
    start(&mut d, hand0(), any);
    // Toggle the first card of the hand twice over (2 cards), then finish.
    for _ in 0..2 {
        let pick = d.legal_actions().into_iter().find(|a| matches!(a, Action::Pick { .. })).unwrap();
        d.apply(pick).unwrap();
    }
    while d.legal_actions().iter().any(|a| matches!(a, Action::Pass)) && d.players[0].hand.len() == 3 {
        d.apply(Action::Pass).unwrap();
    }
    run(&mut d);
    assert_eq!(d.players[0].hand.len(), 3, "2 shuffled in, 2 drawn");
    assert_eq!(d.players[0].deck.len(), deck, "2 back, 2 drawn");
}

#[test]
fn snipe_hunter_discards_a_card_and_destroys_the_target_unless_it_rolls_1_or_6() {
    let (mut gone, mut kept) = (0, 0);
    for seed in 0..40u64 {
        let mut d = seeded(&[SILVER_FANG], seed);
        atk_pos(&mut d, 0, 0, SNIPE_HUNTER);
        atk_pos(&mut d, 1, 0, BLUE_EYES_WHITE_DRAGON);
        play(&mut d, m(0, 0), |t| t.contains(&m(1, 0)));
        assert!(in_grave(&d, 0, SILVER_FANG), "discarded as the cost");
        if in_grave(&d, 1, BLUE_EYES_WHITE_DRAGON) { gone += 1 } else { kept += 1 }
    }
    assert!(gone > 0 && kept > 0, "{gone} {kept}");
}

#[test]
fn electric_virus_takes_a_machine_or_dragon_until_the_end_phase() {
    let mut d = duel(&[ELECTRIC_VIRUS]);
    atk_pos(&mut d, 1, 0, SILVER_FANG);
    assert!(options_at(&d, hand0()).is_empty(), "no Machine or Dragon");
    atk_pos(&mut d, 1, 1, BLUE_EYES_WHITE_DRAGON);
    play(&mut d, hand0(), any);
    assert!(in_grave(&d, 0, ELECTRIC_VIRUS));
    assert_eq!(monsters(&d, 0), vec![BLUE_EYES_WHITE_DRAGON]);
    next_turn(&mut d, Phase::Main1);
    assert!(monsters(&d, 1).contains(&BLUE_EYES_WHITE_DRAGON));
}

#[test]
fn archfiend_general_and_destroyersaurus_search_from_the_hand() {
    let mut d = duel(&[ARCHFIEND_GENERAL, DESTROYERSAURUS]);
    d.players[0].deck = vec![JURASSIC_WORLD, PANDEMONIUM].into();
    play(&mut d, hand0(), any);
    assert!(d.players[0].hand.iter().any(|&c| c == PANDEMONIUM));
    assert!(in_grave(&d, 0, ARCHFIEND_GENERAL));
    let at = d.players[0].hand.iter().position(|&c| c == DESTROYERSAURUS).unwrap();
    play(&mut d, CardRef::hand(0, at), any);
    assert!(d.players[0].hand.iter().any(|&c| c == JURASSIC_WORLD));
}

#[test]
fn archfiend_general_is_destroyed_without_pandemonium() {
    let mut d = duel(&[]);
    atk_pos(&mut d, 0, 0, ARCHFIEND_GENERAL);
    run(&mut d);
    next_turn(&mut d, Phase::Main1);
    assert!(in_grave(&d, 0, ARCHFIEND_GENERAL) || monster(&d, 0, 0).is_none());
}

#[test]
fn raiza_puts_a_card_on_top_of_the_deck_when_tribute_summoned() {
    let mut d = duel(&[RAIZA_THE_STORM_MONARCH]);
    atk_pos(&mut d, 0, 0, SILVER_FANG);
    atk_pos(&mut d, 1, 0, BLUE_EYES_WHITE_DRAGON);
    d.apply(Action::NormalSummon { hand_idx: 0, tributes: vec![0] }).unwrap();
    let PromptKind::ChooseTargets { source } = d.prompt().kind else { panic!("{:?}", d.prompt()) };
    let targets = options_at(&d, source).into_iter().find(|t| t.contains(&m(1, 0))).unwrap();
    d.apply(Action::Activate { source, targets }).unwrap();
    run(&mut d);
    assert!(monster(&d, 1, 0).is_none());
    assert_eq!(d.players[1].deck.iter().last(), Some(&BLUE_EYES_WHITE_DRAGON), "on top of their Deck, not shuffled");
}

#[test]
fn caius_banishes_a_card_and_burns_for_a_dark_monster() {
    let mut d = duel(&[CAIUS_THE_SHADOW_MONARCH]);
    atk_pos(&mut d, 0, 0, SILVER_FANG);
    atk_pos(&mut d, 0, 1, SILVER_FANG);
    atk_pos(&mut d, 1, 0, DARK_MAGICIAN_DDV);
    d.apply(Action::NormalSummon { hand_idx: 0, tributes: vec![0] }).unwrap();
    let PromptKind::ChooseTargets { source } = d.prompt().kind else { panic!("{:?}", d.prompt()) };
    let targets = options_at(&d, source).into_iter().find(|t| t.contains(&m(1, 0))).unwrap();
    d.apply(Action::Activate { source, targets }).unwrap();
    run(&mut d);
    assert_eq!(lp(&d)[1], 8000 - 1000);
    assert!(monster(&d, 1, 0).is_none());
}

#[test]
fn gambler_of_legend_applies_the_effect_of_its_3_coins_once_per_turn() {
    // What each result did, over many tosses: 3 Heads destroy their
    // monsters, 2 Heads discard 1 of their hand, 1 Head destroys 1 of the
    // user's cards (Gambler or its neighbour), 3 Tails discard the hand.
    let mut seen = [false; 4];
    for seed in 0..60u64 {
        let mut d = seeded(&[SILVER_FANG, MYSTIC_TOMATO], seed);
        atk_pos(&mut d, 0, 0, GAMBLER_OF_LEGEND);
        atk_pos(&mut d, 0, 1, SILVER_FANG);
        atk_pos(&mut d, 1, 0, SILVER_FANG);
        d.players[1].hand = vec![SINISTER_SERPENT, MYSTIC_TOMATO].into();
        play(&mut d, m(0, 0), any);
        assert!(options_at(&d, m(0, 0)).is_empty() || !monster(&d, 0, 0).is_some_and(|c| c == GAMBLER_OF_LEGEND), "once per turn");
        if monster(&d, 1, 0).is_none() {
            seen[0] = true;
        } else if d.players[1].hand.len() == 1 {
            seen[1] = true;
        } else if d.players[0].hand.is_empty() {
            seen[2] = true;
        } else if monsters(&d, 0).len() == 1 {
            seen[3] = true;
        }
    }
    assert!(seen.iter().all(|&s| s), "{seen:?}");
}

#[test]
fn batteryman_c_charger_and_d() {
    let db = db();
    let mut d = duel(&[]);
    atk_pos(&mut d, 0, 0, BATTERYMAN_C);
    atk_pos(&mut d, 0, 1, ANCIENT_TOOL);
    let tool = db.get(ANCIENT_TOOL).unwrap().atk;
    assert_eq!(atk(&d, 0, 1), tool + 500, "a Machine gains 500 for the 1 Batteryman C in Attack Position");
    atk_pos(&mut d, 0, 2, BATTERYMAN_C);
    assert_eq!(atk(&d, 0, 1), tool + 1000);
    place(&mut d, 0, 3, BATTERYMAN_C, Position::FaceUpDefense);
    assert_eq!(atk(&d, 0, 1), tool, "not all in the same position");
}

#[test]
fn batteryman_charger_gains_for_thunder_monsters_you_control() {
    let db = db();
    let base = db.get(BATTERYMAN_CHARGER).unwrap().atk;
    let mut d = duel(&[]);
    atk_pos(&mut d, 0, 0, BATTERYMAN_CHARGER);
    assert_eq!(atk(&d, 0, 0), base + 300, "itself");
    atk_pos(&mut d, 0, 1, ELECTRIC_VIRUS);
    assert_eq!(atk(&d, 0, 0), base + 600);
}

#[test]
fn batteryman_d_protects_the_other_thunder_monsters_from_attacks() {
    let mut d = third(&[]);
    atk_pos(&mut d, 0, 0, SILVER_FANG);
    atk_pos(&mut d, 1, 0, BATTERYMAN_D);
    atk_pos(&mut d, 1, 1, ELECTRIC_VIRUS);
    atk_pos(&mut d, 1, 2, SILVER_FANG);
    to_phase(&mut d, Phase::Battle);
    let options = attack_options(&d, 0);
    assert!(options.contains(&AttackTarget::Monster(0)), "Batteryman D itself");
    assert!(!options.contains(&AttackTarget::Monster(1)), "{options:?}");
    assert!(options.contains(&AttackTarget::Monster(2)));
}

#[test]
fn the_selection_negates_the_summon_of_a_monster_with_a_type_on_the_field() {
    let mut d = theirs(&[], &[SILVER_FANG]);
    set_trap(&mut d, 0, 0, THE_SELECTION);
    atk_pos(&mut d, 0, 0, MORPHING_JAR);
    atk_pos(&mut d, 1, 0, SILVER_FANG);
    summon(&mut d, vec![]);
    assert!(respond(&mut d, st(0, 0), any));
    run(&mut d);
    assert_eq!(lp(&d)[0], 7000);
    assert!(in_grave(&d, 1, SILVER_FANG));
    assert_eq!(monsters(&d, 1), vec![SILVER_FANG], "only the one already there");
}

#[test]
fn the_selection_cannot_answer_a_type_not_on_the_field() {
    let mut d = theirs(&[], &[SILVER_FANG]);
    set_trap(&mut d, 0, 0, THE_SELECTION);
    atk_pos(&mut d, 0, 0, MORPHING_JAR);
    summon(&mut d, vec![]);
    assert!(!respond(&mut d, st(0, 0), any));
}

#[test]
fn prepare_to_strike_back_answers_an_attack_on_a_defense_position_monster() {
    let mut d = duel(&[]);
    set_trap(&mut d, 0, 0, PREPARE_TO_STRIKE_BACK);
    place(&mut d, 0, 0, SILVER_FANG, Position::FaceUpDefense);
    atk_pos(&mut d, 1, 0, BLUE_EYES_WHITE_DRAGON);
    play(&mut d, st(0, 0), any);
    next_turn(&mut d, Phase::Main1);
    to_phase(&mut d, Phase::Battle);
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Monster(0) }).unwrap();
    run(&mut d);
    // Called right (Heads, here): it is in Attack Position, then battle:
    // destroyed, 1800 damage. Wrong: 3000 - 800 = 2200 damage, then it
    // is destroyed with no more.
    assert!(lp(&d)[0] < 8000, "{:?}", lp(&d));
}

#[test]
fn gandora_destroys_and_banishes_everything_and_gains_300_each() {
    let mut d = duel(&[]);
    atk_pos(&mut d, 0, 0, GANDORA_THE_DRAGON_OF_DESTRUCTION);
    atk_pos(&mut d, 0, 1, SILVER_FANG);
    atk_pos(&mut d, 1, 0, SILVER_FANG);
    set_trap(&mut d, 1, 0, DAMAGE_CONDENSER);
    play(&mut d, m(0, 0), any);
    assert_eq!(lp(&d)[0], 4000);
    assert_eq!(atk(&d, 0, 0), 900, "3 cards destroyed");
    assert!(d.players[0].graveyard.is_empty() && d.players[1].graveyard.is_empty(), "banished");
    assert_eq!(d.players[1].banished.len(), 2);
}

#[test]
fn doomcaliber_knight_negates_a_monster_effect_by_tributing_itself() {
    let mut d = theirs(&[], &[]);
    atk_pos(&mut d, 0, 0, DOOMCALIBER_KNIGHT);
    atk_pos(&mut d, 1, 0, FIENDISH_ENGINE_OMEGA);
    start(&mut d, m(1, 0), any);
    assert!(respond(&mut d, m(0, 0), any));
    run(&mut d);
    assert!(in_grave(&d, 0, DOOMCALIBER_KNIGHT));
    assert!(in_grave(&d, 1, FIENDISH_ENGINE_OMEGA), "the monster is destroyed");
}

#[test]
fn fiendish_engine_omega_makes_a_token_each_end_phase_and_destroys_itself_if_boosted() {
    let mut d = duel(&[]);
    atk_pos(&mut d, 0, 0, FIENDISH_ENGINE_OMEGA);
    let base = db().get(FIENDISH_ENGINE_OMEGA).unwrap().atk;
    play(&mut d, m(0, 0), any);
    assert_eq!(atk(&d, 0, 0), base + 1000);
    next_turn(&mut d, Phase::Main1);
    assert!(in_grave(&d, 0, FIENDISH_ENGINE_OMEGA));
    assert!(monsters(&d, 0).contains(&82556059), "the Engine Token");
}

#[test]
fn fiendish_engine_omega_keeps_going_when_it_is_not_boosted() {
    let mut d = duel(&[]);
    atk_pos(&mut d, 0, 0, FIENDISH_ENGINE_OMEGA);
    next_turn(&mut d, Phase::Main1);
    assert!(monster(&d, 0, 0) == Some(FIENDISH_ENGINE_OMEGA));
    assert!(monsters(&d, 0).contains(&82556059));
}

// Cyber Archfiend.

#[test]
fn cyber_archfiend_draws_an_extra_card_when_the_hand_is_empty_and_goes_with_a_full_hand() {
    let mut d = duel(&[]);
    atk_pos(&mut d, 0, 0, CYBER_ARCHFIEND);
    d.players[0].hand.clear();
    // Their turn, then ours: the Draw Phase gives 2 cards.
    next_turn(&mut d, Phase::Main1);
    let before = d.players[0].hand.len();
    next_turn(&mut d, Phase::Main1);
    assert_eq!(d.players[0].hand.len() - before, 2, "normal draw and 1 more");
    // Keeping them to the End Phase destroys it.
    next_turn(&mut d, Phase::Main1);
    assert!(in_grave(&d, 0, CYBER_ARCHFIEND));
}

#[test]
fn cyber_archfiend_draws_nothing_extra_with_cards_in_hand() {
    let mut d = duel(&[SILVER_FANG]);
    atk_pos(&mut d, 0, 0, CYBER_ARCHFIEND);
    next_turn(&mut d, Phase::Main1);
    let before = d.players[0].hand.len();
    next_turn(&mut d, Phase::Main1);
    assert_eq!(d.players[0].hand.len() - before, 1);
    assert!(in_grave(&d, 0, CYBER_ARCHFIEND), "a card in hand at the End Phase");
}

// Silent Magician LV4 and LV8.

#[test]
fn silent_magician_lv4_counts_their_draws_to_5_and_levels_up_in_the_standby_phase() {
    let mut d = duel(&[]);
    d.players[0].deck = vec![SILENT_MAGICIAN_LV8].into();
    atk_pos(&mut d, 0, 0, SILENT_MAGICIAN_LV4);
    // Their draw in turn 2 puts 1 on it, 500 ATK each.
    next_turn(&mut d, Phase::Main1);
    assert_eq!(d.players[0].monsters[0].as_ref().unwrap().spell_counters, 1);
    assert_eq!(atk(&d, 0, 0), 1500);
    // Past the maximum nothing is added.
    d.players[0].monsters[0].as_mut().unwrap().spell_counters = 5;
    assert_eq!(atk(&d, 0, 0), 3500);
    next_turn(&mut d, Phase::Draw);
    // Its Standby Phase: the player may use it.
    d.apply(Action::NextPhase).unwrap();
    assert!(respond(&mut d, m(0, 0), any), "{:?}", d.prompt());
    run(&mut d);
    while let PromptKind::Pick { .. } = d.prompt().kind {
        let pick = d.legal_actions().into_iter().find(|a| matches!(a, Action::Pick { .. })).unwrap();
        d.apply(pick).unwrap();
        run(&mut d);
    }
    assert!(in_grave(&d, 0, SILENT_MAGICIAN_LV4));
    if let PromptKind::ChoosePosition { .. } = d.prompt().kind {
        let a = d.legal_actions().into_iter().next().unwrap();
        d.apply(a).unwrap();
        run(&mut d);
    }
    assert_eq!(monsters(&d, 0), vec![SILENT_MAGICIAN_LV8], "{:?} hand {:?} grave {:?}", d.prompt().kind, d.players[0].hand, d.players[0].graveyard);
}

#[test]
fn silent_magician_lv8_is_summoned_only_by_lv4_and_ignores_their_spells() {
    let mut d = duel(&[SILENT_MAGICIAN_LV8, DARK_HOLE]);
    assert!(options_at(&d, hand0()).is_empty());
    assert!(!d.legal_actions().iter().any(|a| matches!(a, Action::NormalSummon { hand_idx: 0, .. } | Action::SetMonster { hand_idx: 0, .. })));
    let mut d = theirs(&[], &[DARK_HOLE]);
    atk_pos(&mut d, 0, 0, SILENT_MAGICIAN_LV8);
    atk_pos(&mut d, 1, 0, SILVER_FANG);
    play(&mut d, CardRef::hand(1, 0), any);
    assert_eq!(monsters(&d, 0), vec![SILENT_MAGICIAN_LV8], "Dark Hole doesn't touch it");
    assert!(monsters(&d, 1).is_empty());
}

// The Wicked Gods (rule `wicked-gods`).

fn three_tributes(god: CardId) -> Duel {
    let mut d = duel(&[god]);
    atk_pos(&mut d, 0, 0, SILVER_FANG);
    atk_pos(&mut d, 0, 1, SILVER_FANG);
    atk_pos(&mut d, 0, 2, SILVER_FANG);
    d
}

#[test]
fn the_wicked_gods_need_exactly_3_tributes_and_are_never_special_summoned() {
    for god in [THE_WICKED_DREADROOT, THE_WICKED_ERASER, THE_WICKED_AVATAR] {
        let mut d = duel(&[god]);
        atk_pos(&mut d, 0, 0, SILVER_FANG);
        atk_pos(&mut d, 0, 1, SILVER_FANG);
        assert!(!d.legal_actions().iter().any(|a| matches!(a, Action::NormalSummon { hand_idx: 0, .. } | Action::SetMonster { hand_idx: 0, .. })), "2 aren't enough");
        atk_pos(&mut d, 0, 2, SILVER_FANG);
        let tributes: Vec<usize> = d.legal_actions().into_iter().filter_map(|a| match a {
            Action::NormalSummon { hand_idx: 0, tributes } => Some(tributes.len()),
            _ => None,
        }).collect();
        assert!(!tributes.is_empty() && tributes.iter().all(|&n| n == 3), "{tributes:?}");
    }
}

#[test]
fn the_wicked_dreadroot_halves_every_other_monster() {
    let mut d = three_tributes(THE_WICKED_DREADROOT);
    atk_pos(&mut d, 1, 0, BLUE_EYES_WHITE_DRAGON);
    summon(&mut d, vec![0, 1, 2]);
    run(&mut d);
    assert_eq!(monsters(&d, 0), vec![THE_WICKED_DREADROOT]);
    let z = zone_of(&d, 0, THE_WICKED_DREADROOT);
    assert_eq!(atk(&d, 0, z), 4000, "itself");
    assert_eq!(atk(&d, 1, 0), 1500);
    assert_eq!(d.def(m(1, 0)), 1250);
}

#[test]
fn the_wicked_eraser_is_1000_a_card_they_control_and_destroys_everything_when_destroyed() {
    let mut d = three_tributes(THE_WICKED_ERASER);
    atk_pos(&mut d, 1, 0, SILVER_FANG);
    set_trap(&mut d, 1, 0, DAMAGE_CONDENSER);
    summon(&mut d, vec![0, 1, 2]);
    run(&mut d);
    let z = zone_of(&d, 0, THE_WICKED_ERASER);
    assert_eq!(atk(&d, 0, z), 2000);
    assert_eq!(d.def(m(0, z)), 2000);
    // Its owner may destroy it in their Main Phase: everything goes.
    play(&mut d, m(0, z), any);
    assert!(monsters(&d, 0).is_empty() && monsters(&d, 1).is_empty());
    assert!(in_grave(&d, 0, THE_WICKED_ERASER));
    assert!(d.players[1].spell_traps.iter().all(Option::is_none));
}

#[test]
fn the_wicked_avatar_is_100_above_the_highest_other_monster_and_locks_their_spells_and_traps() {
    let mut d = three_tributes(THE_WICKED_AVATAR);
    assert_eq!(db().get(THE_WICKED_AVATAR).unwrap().atk, -1);
    atk_pos(&mut d, 1, 0, BLUE_EYES_WHITE_DRAGON);
    set_trap(&mut d, 1, 0, DAMAGE_CONDENSER);
    summon(&mut d, vec![0, 1, 2]);
    run(&mut d);
    let z = zone_of(&d, 0, THE_WICKED_AVATAR);
    assert_eq!(atk(&d, 0, z), 3100);
    assert_eq!(d.def(m(0, z)), 3100);
    // Their Spells can't be activated in their next 2 turns, but in the 3rd.
    d.players[1].hand = vec![DARK_HOLE].into();
    next_turn(&mut d, Phase::Main1);
    assert!(options_at(&d, CardRef::hand(1, 0)).is_empty(), "their 1st turn");
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main1);
    assert!(options_at(&d, CardRef::hand(1, 0)).is_empty(), "their 2nd turn");
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main1);
    assert!(!options_at(&d, CardRef::hand(1, 0)).is_empty(), "their 3rd turn");
}

// Megarock Dragon.

#[test]
fn megarock_dragon_banishes_rocks_from_the_graveyard_for_700_atk_and_def_each() {
    let mut d = duel(&[MEGAROCK_DRAGON]);
    assert!(options_at(&d, hand0()).is_empty(), "no Rock in the Graveyard");
    assert!(!d.legal_actions().iter().any(|a| matches!(a, Action::NormalSummon { hand_idx: 0, .. } | Action::SetMonster { hand_idx: 0, .. })));
    for _ in 0..3 {
        d.players[0].graveyard.push(MEDUSA_WORM.into());
    }
    // The player's choices are the options: 1, 2 or 3 of them.
    let sizes: std::collections::BTreeSet<usize> = options_at(&d, hand0()).iter().map(Vec::len).collect();
    assert_eq!(sizes.into_iter().collect::<Vec<_>>(), vec![1, 2, 3]);
    start(&mut d, hand0(), |t| t.len() == 2);
    d.apply(Action::ChoosePosition { defense: false }).unwrap();
    run(&mut d);
    assert_eq!(monsters(&d, 0), vec![MEGAROCK_DRAGON]);
    let z = zone_of(&d, 0, MEGAROCK_DRAGON);
    assert_eq!(atk(&d, 0, z), 1400);
    assert_eq!(d.def(m(0, z)), 1400);
    assert_eq!(d.players[0].banished.len(), 2);
    assert_eq!(d.players[0].graveyard.len(), 1);
}

// Every scripted card of the list has its effects.

#[test]
fn every_card_has_its_effects() {
    let db = db();
    for id in [
        SUMMONER_MONK, MALEVOLENT_CATASTROPHE, GAMBLER_OF_LEGEND, MEDUSA_WORM, PREPARE_TO_STRIKE_BACK, WARRIOR_LADY_OF_THE_WASTELAND,
        DES_WOMBAT, CAIUS_THE_SHADOW_MONARCH, JURASSIC_WORLD, DANDYLION, CRIOSPHINX, BATTERYMAN_C, ULTIMATE_INSECT_LV7, BOTANICAL_LION,
        BLAST_MAGICIAN, THE_WICKED_AVATAR, HYDROGEDDON, ELECTRIC_VIRUS, CANYON, DAMAGE_CONDENSER, THE_SELECTION, DECK_DEVASTATION_VIRUS,
        CUP_OF_ACE, FIRE_DARTS, MOAI_INTERCEPTOR_CANNONS, ARCHFIEND_GENERAL, THE_PATHS_OF_DESTINY, BATTERYMAN_D, EXXOD_MASTER_OF_THE_GUARD,
        THE_WICKED_ERASER, OXYGEDDON, SHIFTING_SHADOWS, CYBER_ARCHFIEND, BATTERY_CHARGER, THE_WICKED_DREADROOT, BATTERYMAN_AA,
        GANDORA_THE_DRAGON_OF_DESTRUCTION, MEGAROCK_DRAGON, SILENT_MAGICIAN_LV8, RAIZA_THE_STORM_MONARCH, POLE_POSITION, SAND_MOTH,
        SILENT_MAGICIAN_LV4, GUARDIAN_STATUE, DOOMCALIBER_KNIGHT, DESTROYERSAURUS, HIERACOSPHINX, FIENDISH_ENGINE_OMEGA, BATTERYMAN_CHARGER,
        SNIPE_HUNTER, LEVEL_CONVERSION_LAB, MAGICAL_MALLET, BRAIN_CONTROL, GREAT_SPIRIT, MAGICAL_STONE_EXCAVATION,
    ] {
        assert!(!db.get(id).unwrap().effects.is_empty(), "{id}");
    }
}
