//! Later cards Rogue Mode uses (Series 3 to 5): the Lost Millennium, Cybernetic
//! Revolution, Elemental Energy and the other sets of `inv/D1`. Rule
//! `later-cards-rogue-uses`.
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
    assert_eq!(atk(&d, 1, 0), 2000);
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
