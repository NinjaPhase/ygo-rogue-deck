//! Effects of the promotional and video-game cards the opponents use (set
//! kind `promo`), against the real card database.

use duel_core::action::AttackTarget;
use duel_core::*;

use super::effect_helpers::*;

const CELTIC: CardId = 91152256; // EARTH warrior 1400/1200, Level 4
const BEWD: CardId = 89631139; // LIGHT dragon 3000/2500, Level 8
const SUMMONED_SKULL: CardId = 70781052; // DARK fiend 2500/1200, Level 6
const MYSTICAL_ELF: CardId = 15025844; // LIGHT spellcaster 800/2000
const DARK_MAGICIAN: CardId = 46986414; // DARK spellcaster 2500/2100, Level 7
const DARK_MAGICIAN_GIRL: CardId = 38033121;
const LABYRINTH_WALL: CardId = 67284908; // 0/3000
const MECHANICALCHASER: CardId = 7359741; // machine 1850/800
const MAN_EATER_BUG: CardId = 54652250; // Flip: destroy a monster
const SEVEN_COLORED_FISH: CardId = 23771716; // WATER 1800/800
const GAIA_DRAGON: CardId = 66889139; // Fusion 2600/2100
const FIREGRASS: CardId = 53293545; // plant 700/600
const HARPIE_LADY: CardId = 76812113; // 1300/1400
const MONSTER_REBORN: CardId = 83764718;
const MST: CardId = 5318639;
const DARK_HOLE: CardId = 53129443;
const POT_OF_GREED: CardId = 55144522;
const TRAP_HOLE: CardId = 4206964;
const MIRROR_FORCE: CardId = 44095762;
const TOON_WORLD: CardId = 15259703;
const SILENT_SWORDSMAN_LV5: CardId = 74388798;
const GRYPHON_WING: CardId = 55608151;

const HARPIES_FEATHER_DUSTER: CardId = 18144506;
const THOUSAND_KNIVES: CardId = 63391643;
const SAGES_STONE: CardId = 13604200;
const KNIGHTS_TITLE: CardId = 87210505;
const DARK_MAGICIAN_KNIGHT: CardId = 50725996;
const RIRYOKU: CardId = 34016756;
const MIND_CONTROL: CardId = 37520316;
const GRACEFUL_DICE: CardId = 74137509;
const SKULL_DICE: CardId = 126218;
const SEBEKS_BLESSING: CardId = 22537443;
const ACID_TRAP_HOLE: CardId = 41356845;
const WINDSTORM_OF_ETAQUA: CardId = 59744639;
const NEGATE_ATTACK: CardId = 14315573;
const WIDESPREAD_RUIN: CardId = 77754944;
const METALMORPH: CardId = 68540058;
const KAIBAMAN: CardId = 34627841;
const GREENKAPPA: CardId = 61831093;
const ABYSS_SOLDIER: CardId = 18318842;
const MACHINE_KING: CardId = 46700124; // 2200
const HARPIES_PET_DRAGON: CardId = 52040216; // 2000/2500
const CYBER_HARPIE_LADY: CardId = 80316585;
const FAIRY_KING_TRUESDALE: CardId = 45425051;
const COMMAND_KNIGHT: CardId = 10375182; // 1200/1900
const BLADE_KNIGHT: CardId = 39507162; // 1600/1000
const OBNOXIOUS_CELTIC_GUARD: CardId = 52077741;
const SLATE_WARRIOR: CardId = 78636495; // 1900/400
const CIPHER_SOLDIER: CardId = 79853073; // 1350/1800
const DD_ASSAILANT: CardId = 70074904; // 1700/1600
const TOON_GEMINI_ELF: CardId = 42386471; // 1900/900
const TOON_GOBLIN_ATTACK_FORCE: CardId = 15270885;
const GODDESS_OF_WHIM: CardId = 67959180; // 950
const CYBER_STEIN: CardId = 69015963;
const VALKYRION: CardId = 75347539;
const ALPHA: CardId = 99785935;
const BETA: CardId = 39256679;
const GAMMA: CardId = 11549357;
const PETEN: CardId = 52624755;
const SILENT_SWORDSMAN_LV7: CardId = 37267041;
const SORCERER_OF_DARK_MAGIC: CardId = 88619463;
const SINISTER_SERPENT: CardId = 8131171;
const ARCHFIEND_OF_GILFER: CardId = 50287060;
const AMAZONESS_CHAIN_MASTER: CardId = 29654737; // 1500/1300

// ------------------------------------------------------------------ Spells

#[test]
fn harpies_feather_duster_destroys_only_the_opponents_spells_and_traps() {
    let mut d = duel(&[HARPIES_FEATHER_DUSTER]);
    set_card(&mut d, 0, 0, TRAP_HOLE);
    set_card(&mut d, 1, 0, TRAP_HOLE);
    set_card(&mut d, 1, 1, MIRROR_FORCE);
    activate(&mut d, HARPIES_FEATHER_DUSTER, vec![]);
    resolve(&mut d);
    assert!(spell_traps(&d, 1).is_empty());
    assert_eq!(spell_traps(&d, 0), vec![TRAP_HOLE]);
}

/// A Set Gryphon Wing answers Harpie's Feather Duster (from the hand it
/// can't: it isn't a Quick-Play Spell).
#[test]
fn gryphon_wing_turns_harpies_feather_duster_back() {
    let mut d = duel(&[HARPIES_FEATHER_DUSTER]);
    set_card(&mut d, 0, 0, TRAP_HOLE);
    set_card(&mut d, 1, 0, GRYPHON_WING);
    set_card(&mut d, 1, 1, MIRROR_FORCE);
    d.players[1].hand.push(GRYPHON_WING);
    activate(&mut d, HARPIES_FEATHER_DUSTER, vec![]);
    assert!(!has_activation(&d, hand_ref(&d, 1, GRYPHON_WING)));
    activate_at(&mut d, ST1(0), vec![]);
    resolve(&mut d);
    assert_eq!(spell_traps(&d, 1), vec![MIRROR_FORCE]);
    assert!(spell_traps(&d, 0).is_empty());
}

#[test]
fn thousand_knives_needs_dark_magician() {
    let mut d = duel(&[THOUSAND_KNIVES]);
    up(&mut d, 1, 0, SUMMONED_SKULL);
    assert!(!has_activation(&d, hand_ref(&d, 0, THOUSAND_KNIVES)));
    up(&mut d, 0, 0, DARK_MAGICIAN);
    activate(&mut d, THOUSAND_KNIVES, vec![M1(0)]);
    resolve(&mut d);
    assert!(monsters(&d, 1).is_empty());
}

#[test]
fn sages_stone_summons_dark_magician_from_the_deck() {
    let mut d = duel_with(&[SAGES_STONE], &[DARK_MAGICIAN]);
    assert!(!has_activation(&d, hand_ref(&d, 0, SAGES_STONE)), "needs Dark Magician Girl");
    up(&mut d, 0, 0, DARK_MAGICIAN_GIRL);
    activate(&mut d, SAGES_STONE, vec![]);
    resolve(&mut d);
    assert_eq!(monsters(&d, 0), vec![DARK_MAGICIAN_GIRL, DARK_MAGICIAN]);
    assert!(!d.players[0].deck.contains(&DARK_MAGICIAN));
}

#[test]
fn knights_title_turns_dark_magician_into_dark_magician_knight() {
    let mut d = duel_with(&[KNIGHTS_TITLE], &[DARK_MAGICIAN_KNIGHT]);
    up(&mut d, 0, 0, DARK_MAGICIAN);
    set_card(&mut d, 1, 0, MIRROR_FORCE);
    activate(&mut d, KNIGHTS_TITLE, vec![M0(0)]);
    resolve(&mut d);
    assert_eq!(monsters(&d, 0), vec![DARK_MAGICIAN_KNIGHT]);
    assert!(grave(&d, 0).contains(&DARK_MAGICIAN));
    // Its summon destroyed a card (the first offered).
    assert!(spell_traps(&d, 1).is_empty());
}

#[test]
fn dark_magician_knight_comes_only_from_knights_title() {
    // Not by Monster Reborn, even once properly summoned.
    let mut d = duel(&[MONSTER_REBORN]);
    d.players[0].graveyard.push(DARK_MAGICIAN_KNIGHT);
    d.players[0].grave_proper.push(DARK_MAGICIAN_KNIGHT);
    assert!(!has_activation(&d, hand_ref(&d, 0, MONSTER_REBORN)));
    // Knight's Title can bring it back from the GY.
    let mut d = duel(&[KNIGHTS_TITLE]);
    up(&mut d, 0, 0, DARK_MAGICIAN);
    d.players[0].graveyard.push(DARK_MAGICIAN_KNIGHT);
    activate(&mut d, KNIGHTS_TITLE, vec![M0(0)]);
    resolve(&mut d);
    assert_eq!(monsters(&d, 0), vec![DARK_MAGICIAN_KNIGHT]);
}

#[test]
fn riryoku_moves_half_of_one_monsters_atk_to_another() {
    let mut d = duel(&[RIRYOKU]);
    up(&mut d, 0, 0, CELTIC);
    up(&mut d, 1, 0, SUMMONED_SKULL);
    activate(&mut d, RIRYOKU, vec![M1(0), M0(0)]);
    resolve(&mut d);
    assert_eq!((d.atk(M1(0)), d.atk(M0(0))), (1250, 2650));
    to(&mut d, 2, Phase::Main1);
    assert_eq!((d.atk(M1(0)), d.atk(M0(0))), (2500, 1400), "until the end of the turn");
}

#[test]
fn mind_control_borrows_a_monster_that_cant_attack_or_be_tributed() {
    let mut d = duel(&[MIND_CONTROL, SUMMONED_SKULL]);
    d.turn = 3;
    up(&mut d, 1, 0, CELTIC);
    activate(&mut d, MIND_CONTROL, vec![M1(0)]);
    resolve(&mut d);
    assert_eq!(monsters(&d, 0), vec![CELTIC]);
    let z = d.players[0].monsters.iter().position(Option::is_some).unwrap();
    assert!(!can_summon(&d, SUMMONED_SKULL, vec![z]), "can't be Tributed");
    d.apply(Action::NextPhase).unwrap();
    settle(&mut d);
    assert_eq!(d.phase, Phase::Battle);
    assert!(!can_attack(&d, z));
    to(&mut d, 4, Phase::Main1);
    assert_eq!(monsters(&d, 1), vec![CELTIC], "back in the End Phase");
}

#[test]
fn graceful_and_skull_dice_roll_for_a_turns_boost() {
    let mut d = duel(&[GRACEFUL_DICE]);
    up(&mut d, 0, 0, CELTIC);
    activate(&mut d, GRACEFUL_DICE, vec![]);
    resolve(&mut d);
    let gain = d.atk(M0(0)) - 1400;
    assert!((100..=600).contains(&gain) && gain % 100 == 0, "{gain}");
    assert_eq!(d.def(M0(0)) - 1200, gain);

    let mut d = duel(&[]);
    up(&mut d, 1, 0, SUMMONED_SKULL);
    set_card(&mut d, 0, 0, SKULL_DICE);
    activate_at(&mut d, ST0(0), vec![]);
    resolve(&mut d);
    let loss = 2500 - d.atk(M1(0));
    assert!((100..=600).contains(&loss) && loss % 100 == 0, "{loss}");
}

#[test]
fn sebeks_blessing_gains_the_damage_of_a_direct_attack() {
    let mut d = duel(&[SEBEKS_BLESSING]);
    up(&mut d, 0, 0, CELTIC);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Direct);
    play_until(&mut d, |d| d.prompt().player == 0 && has_activation(d, hand_ref(d, 0, SEBEKS_BLESSING)));
    assert_eq!(d.players[1].lp, 8000 - 1400);
    let src = hand_ref(&d, 0, SEBEKS_BLESSING);
    activate_at(&mut d, src, vec![]);
    resolve(&mut d);
    assert_eq!(d.players[0].lp, 8000 + 1400);
}

// ------------------------------------------------------------------- Traps

#[test]
fn acid_trap_hole_destroys_a_weak_set_monster_and_sets_a_sturdy_one_again() {
    let mut d = duel(&[]);
    set_monster(&mut d, 1, 0, MYSTICAL_ELF);
    set_card(&mut d, 0, 0, ACID_TRAP_HOLE);
    activate_at(&mut d, ST0(0), vec![M1(0)]);
    resolve(&mut d);
    assert!(monsters(&d, 1).is_empty(), "2000 DEF is destroyed");

    let mut d = duel(&[]);
    set_monster(&mut d, 1, 0, LABYRINTH_WALL);
    set_card(&mut d, 0, 0, ACID_TRAP_HOLE);
    activate_at(&mut d, ST0(0), vec![M1(0)]);
    resolve(&mut d);
    assert_eq!(monsters(&d, 1), vec![LABYRINTH_WALL]);
    assert_eq!(d.players[1].monsters[0].as_ref().unwrap().position, Position::FaceDownDefense);
}

#[test]
fn windstorm_of_etaqua_changes_the_opponents_face_up_monsters_positions() {
    let mut d = duel(&[]);
    up(&mut d, 1, 0, CELTIC);
    up_def(&mut d, 1, 1, MYSTICAL_ELF);
    set_monster(&mut d, 1, 2, SUMMONED_SKULL);
    set_card(&mut d, 0, 0, WINDSTORM_OF_ETAQUA);
    activate_at(&mut d, ST0(0), vec![]);
    resolve(&mut d);
    let pos = |z: usize| d.players[1].monsters[z].as_ref().unwrap().position;
    assert_eq!((pos(0), pos(1), pos(2)), (Position::FaceUpDefense, Position::FaceUpAttack, Position::FaceDownDefense));
}

#[test]
fn negate_attack_stops_the_attack_and_ends_the_battle_phase() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, CELTIC);
    up(&mut d, 0, 1, SUMMONED_SKULL);
    set_card(&mut d, 1, 0, NEGATE_ATTACK);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Direct);
    activate_at(&mut d, ST1(0), vec![]);
    resolve(&mut d);
    assert_eq!(d.players[1].lp, 8000);
    assert_ne!(d.phase, Phase::Battle);
}

#[test]
fn widespread_ruin_destroys_the_strongest_attack_position_monster() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, CELTIC);
    up(&mut d, 0, 1, SUMMONED_SKULL);
    up_def(&mut d, 0, 2, BEWD);
    set_card(&mut d, 1, 0, WIDESPREAD_RUIN);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Direct);
    activate_at(&mut d, ST1(0), vec![]);
    resolve(&mut d);
    assert_eq!(monsters(&d, 0), vec![CELTIC, BEWD]);
}

#[test]
fn widespread_ruin_destroys_only_the_one_picked_on_a_tie() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, CELTIC);
    up(&mut d, 0, 1, SUMMONED_SKULL);
    up(&mut d, 0, 2, DARK_MAGICIAN);
    set_card(&mut d, 1, 0, WIDESPREAD_RUIN);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Direct);
    activate_at(&mut d, ST1(0), vec![]);
    while !matches!(d.prompt().kind, PromptKind::Pick { .. }) {
        d.apply(Action::Pass).unwrap();
    }
    // Both 2500s are offered; Widespread Ruin's controller picks one.
    assert_eq!(d.prompt().player, 1);
    pick(&mut d, vec![M0(2)]);
    resolve(&mut d);
    assert_eq!(monsters(&d, 0), vec![CELTIC, SUMMONED_SKULL]);
}

#[test]
fn metalmorph_adds_300_and_half_the_targets_atk_when_attacking() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, CELTIC);
    up(&mut d, 1, 0, SUMMONED_SKULL);
    set_card(&mut d, 0, 0, METALMORPH);
    activate_at(&mut d, ST0(0), vec![M0(0)]);
    resolve(&mut d);
    assert_eq!((d.atk(M0(0)), d.def(M0(0))), (1700, 1500));
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    resolve(&mut d);
    // 1700 + 1250 beats 2500.
    assert!(monsters(&d, 1).is_empty());
    assert_eq!(d.players[1].lp, 8000 - 450);
}

// ---------------------------------------------------------------- Monsters

#[test]
fn kaibaman_tributes_itself_for_blue_eyes() {
    let mut d = duel(&[BEWD]);
    up(&mut d, 0, 0, KAIBAMAN);
    use_at(&mut d, M0(0));
    resolve(&mut d);
    assert_eq!(monsters(&d, 0), vec![BEWD]);
    assert!(grave(&d, 0).contains(&KAIBAMAN));
}

#[test]
fn greenkappa_destroys_two_set_spells_and_traps() {
    let mut d = duel(&[]);
    set_monster(&mut d, 0, 0, GREENKAPPA);
    set_card(&mut d, 1, 0, TRAP_HOLE);
    set_card(&mut d, 1, 1, MIRROR_FORCE);
    d.apply(Action::FlipSummon { zone: 0 }).unwrap();
    resolve(&mut d);
    assert!(spell_traps(&d, 1).is_empty());
}

#[test]
fn abyss_soldier_discards_a_water_monster_to_bounce_a_card() {
    let mut d = duel(&[SEVEN_COLORED_FISH, CELTIC]);
    up(&mut d, 0, 0, ABYSS_SOLDIER);
    up(&mut d, 1, 0, SUMMONED_SKULL);
    let fish = hand_ref(&d, 0, SEVEN_COLORED_FISH);
    assert!(options(&d, M0(0)).iter().all(|o| o[0] == fish), "only WATER monsters");
    activate_at(&mut d, M0(0), vec![fish, M1(0)]);
    resolve(&mut d);
    assert!(monsters(&d, 1).is_empty());
    assert!(hand(&d, 1).contains(&SUMMONED_SKULL));
    assert!(!has_activation(&d, M0(0)), "once per turn");
}

#[test]
fn machine_king_and_harpies_pet_dragon_count_their_kind() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, MACHINE_KING);
    up(&mut d, 1, 0, MECHANICALCHASER);
    assert_eq!(d.atk(M0(0)), 2400, "both Machines, itself included");

    let mut d = duel(&[]);
    up(&mut d, 0, 0, HARPIES_PET_DRAGON);
    up(&mut d, 0, 1, HARPIE_LADY);
    up(&mut d, 1, 0, CYBER_HARPIE_LADY);
    assert_eq!((d.atk(M0(0)), d.def(M0(0))), (2600, 3100), "Cyber Harpie Lady is a Harpie Lady");
}

#[test]
fn fairy_king_truesdale_boosts_plants_in_defense_position() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, FAIRY_KING_TRUESDALE);
    up(&mut d, 0, 1, FIREGRASS);
    assert_eq!(d.atk(M0(1)), 700);
    let mut d = duel(&[]);
    up_def(&mut d, 0, 0, FAIRY_KING_TRUESDALE);
    up(&mut d, 0, 1, FIREGRASS);
    assert_eq!((d.atk(M0(1)), d.def(M0(1))), (1200, 1100));
    assert_eq!(d.atk(M0(0)), 2700, "itself a Plant");
}

#[test]
fn command_knight_boosts_warriors_and_hides_behind_another_monster() {
    let mut d = duel(&[]);
    up(&mut d, 1, 0, COMMAND_KNIGHT);
    up(&mut d, 0, 0, SUMMONED_SKULL);
    assert_eq!(d.atk(M1(0)), 1600);
    to_battle(&mut d);
    assert!(d.legal_actions().contains(&Action::Attack { attacker: 0, target: AttackTarget::Monster(0) }));
    up(&mut d, 1, 1, CELTIC);
    assert_eq!(d.atk(M1(1)), 1800);
    assert!(!d.legal_actions().contains(&Action::Attack { attacker: 0, target: AttackTarget::Monster(0) }));
}

#[test]
fn blade_knight_gains_400_with_one_card_or_fewer_in_hand() {
    let mut d = duel(&[CELTIC, CELTIC]);
    up(&mut d, 0, 0, BLADE_KNIGHT);
    assert_eq!(d.atk(M0(0)), 1600);
    d.players[0].hand.pop();
    assert_eq!(d.atk(M0(0)), 2000);
}

#[test]
fn blade_knight_alone_negates_the_flip_monsters_it_destroys() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, BLADE_KNIGHT);
    up(&mut d, 0, 1, CELTIC);
    set_monster(&mut d, 1, 0, MAN_EATER_BUG);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    resolve(&mut d);
    assert_eq!(monsters(&d, 0).len(), 1, "with another monster, Man-Eater Bug's effect works");

    let mut d = duel(&[]);
    up(&mut d, 0, 0, BLADE_KNIGHT);
    set_monster(&mut d, 1, 0, MAN_EATER_BUG);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    resolve(&mut d);
    assert_eq!(monsters(&d, 0), vec![BLADE_KNIGHT]);
}

#[test]
fn obnoxious_celtic_guard_survives_monsters_of_1900_atk_or_more() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, SUMMONED_SKULL);
    up(&mut d, 1, 0, OBNOXIOUS_CELTIC_GUARD);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    resolve(&mut d);
    assert_eq!(monsters(&d, 1), vec![OBNOXIOUS_CELTIC_GUARD]);
    assert_eq!(d.players[1].lp, 8000 - 1100);
}

#[test]
fn slate_warrior_grows_when_flipped_and_weakens_its_destroyer() {
    let mut d = duel(&[]);
    set_monster(&mut d, 0, 0, SLATE_WARRIOR);
    d.apply(Action::FlipSummon { zone: 0 }).unwrap();
    resolve(&mut d);
    assert_eq!((d.atk(M0(0)), d.def(M0(0))), (2400, 900));

    let mut d = duel(&[]);
    up(&mut d, 0, 0, BEWD);
    up(&mut d, 1, 0, SLATE_WARRIOR);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    resolve(&mut d);
    assert_eq!((d.atk(M0(0)), d.def(M0(0))), (2500, 2000));
}

#[test]
fn cipher_soldier_gains_2000_battling_a_warrior() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, CELTIC);
    up_def(&mut d, 1, 0, CIPHER_SOLDIER);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    resolve(&mut d);
    assert_eq!(monsters(&d, 1), vec![CIPHER_SOLDIER]);
    assert_eq!(d.players[0].lp, 8000 - 2400, "3800 DEF against 1400");

    let mut d = duel(&[]);
    up(&mut d, 0, 0, CIPHER_SOLDIER);
    up(&mut d, 1, 0, CELTIC);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    resolve(&mut d);
    assert!(monsters(&d, 1).is_empty());
}

#[test]
fn dd_assailant_banishes_its_destroyer_and_itself() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, SUMMONED_SKULL);
    up(&mut d, 1, 0, DD_ASSAILANT);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    resolve(&mut d);
    assert!(monsters(&d, 0).is_empty());
    assert_eq!(banished(&d, 0), vec![SUMMONED_SKULL]);
    assert_eq!(banished(&d, 1), vec![DD_ASSAILANT]);
}

#[test]
fn toon_gemini_elf_is_normal_summoned_and_attacks_directly_with_toon_world() {
    let mut d = duel(&[TOON_GEMINI_ELF]);
    assert!(can_summon(&d, TOON_GEMINI_ELF, vec![]));
    summon(&mut d, TOON_GEMINI_ELF, vec![]);
    resolve(&mut d);
    d.players[1].hand = vec![CELTIC, CELTIC];
    up(&mut d, 1, 0, MYSTICAL_ELF);
    d.apply(Action::NextPhase).unwrap();
    settle(&mut d);
    assert!(!can_attack(&d, 2), "not the turn it is Summoned");
    // Next turn, with Toon World, it goes over Mystical Elf.
    let mut d = duel(&[]);
    up(&mut d, 0, 0, TOON_GEMINI_ELF);
    face_up(&mut d, 0, 0, TOON_WORLD);
    up(&mut d, 1, 0, MYSTICAL_ELF);
    d.players[1].hand = vec![CELTIC, CELTIC];
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Direct);
    resolve(&mut d);
    assert_eq!(d.players[1].lp, 8000 - 1900);
    assert_eq!(hand(&d, 1).len(), 1, "a random discard");
    // Without Toon World, no direct attack.
    let mut d = duel(&[]);
    up(&mut d, 0, 0, TOON_GOBLIN_ATTACK_FORCE);
    up(&mut d, 1, 0, MYSTICAL_ELF);
    to_battle(&mut d);
    assert!(!d.legal_actions().contains(&Action::Attack { attacker: 0, target: AttackTarget::Direct }));
}

#[test]
fn toon_goblin_attack_force_rests_after_attacking() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, TOON_GOBLIN_ATTACK_FORCE);
    face_up(&mut d, 0, 0, TOON_WORLD);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Direct);
    resolve(&mut d);
    assert_eq!(d.players[1].lp, 8000 - 2300);
    d.apply(Action::NextPhase).unwrap();
    resolve(&mut d);
    assert_eq!(d.players[0].monsters[0].as_ref().unwrap().position, Position::FaceUpDefense);
}

#[test]
fn toon_world_leaving_takes_the_toons_with_it() {
    let mut d = duel(&[MST]);
    up(&mut d, 1, 0, TOON_GEMINI_ELF);
    face_up(&mut d, 1, 0, TOON_WORLD);
    activate(&mut d, MST, vec![ST1(0)]);
    resolve(&mut d);
    assert!(monsters(&d, 1).is_empty());
}

#[test]
fn goddess_of_whim_doubles_or_halves_on_a_coin_call() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, GODDESS_OF_WHIM);
    use_at(&mut d, M0(0));
    resolve(&mut d);
    let atk = d.atk(M0(0));
    assert!(atk == 1900 || atk == 475, "{atk}");
    assert!(!has_activation(&d, M0(0)), "once per turn");
    to(&mut d, 2, Phase::Main1);
    assert_eq!(d.atk(M0(0)), 950);
}

#[test]
fn cyber_stein_pays_5000_for_a_fusion_monster() {
    let mut d = duel(&[]);
    d.players[0].extra = vec![GAIA_DRAGON];
    up(&mut d, 0, 0, CYBER_STEIN);
    use_at(&mut d, M0(0));
    resolve(&mut d);
    assert_eq!(d.players[0].lp, 3000);
    assert_eq!(monsters(&d, 0), vec![CYBER_STEIN, GAIA_DRAGON]);
    let gaia = d.players[0].monsters.iter().flatten().find(|m| m.card == GAIA_DRAGON).unwrap();
    assert_eq!(gaia.position, Position::FaceUpAttack);
    d.players[0].lp = 4000;
    d.players[0].extra = vec![GAIA_DRAGON];
    assert!(!has_activation(&d, M0(0)), "not without 5000 LP");
}

#[test]
fn valkyrion_is_made_of_and_splits_into_the_magnet_warriors() {
    let mut d = duel(&[VALKYRION, ALPHA, BETA]);
    up(&mut d, 0, 0, GAMMA);
    assert!(!can_summon(&d, VALKYRION, vec![]));
    let src = hand_ref(&d, 0, VALKYRION);
    let parts = vec![hand_ref(&d, 0, ALPHA), hand_ref(&d, 0, BETA), M0(0)];
    activate_at(&mut d, src, parts);
    resolve(&mut d);
    assert_eq!(monsters(&d, 0), vec![VALKYRION]);
    let mut g = grave(&d, 0);
    g.sort();
    assert_eq!(g, {
        let mut v = vec![ALPHA, BETA, GAMMA];
        v.sort();
        v
    });
    // Tribute it for the three again.
    let z = d.players[0].monsters.iter().position(Option::is_some).unwrap();
    use_at(&mut d, M0(z));
    resolve(&mut d);
    let mut m = monsters(&d, 0);
    m.sort();
    let mut want = vec![ALPHA, BETA, GAMMA];
    want.sort();
    assert_eq!(m, want);
}

#[test]
fn peten_calls_another_peten_when_sent_to_the_gy() {
    let mut d = duel_with(&[DARK_HOLE], &[PETEN]);
    up(&mut d, 0, 0, PETEN);
    activate(&mut d, DARK_HOLE, vec![]);
    resolve(&mut d);
    assert_eq!(monsters(&d, 0), vec![PETEN]);
    assert_eq!(banished(&d, 0), vec![PETEN]);
}

#[test]
fn silent_swordsman_lv7_comes_from_lv5_and_negates_spells() {
    let mut d = duel(&[MONSTER_REBORN]);
    d.players[0].graveyard.push(SILENT_SWORDSMAN_LV7);
    assert!(!has_activation(&d, hand_ref(&d, 0, MONSTER_REBORN)));
    // Silent Swordsman LV5 levels up after a direct hit.
    let mut d = duel_with(&[], &[SILENT_SWORDSMAN_LV7]);
    up(&mut d, 0, 0, SILENT_SWORDSMAN_LV5);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Direct);
    resolve(&mut d);
    to(&mut d, 5, Phase::Standby);
    play_until(&mut d, |d| has_activation(d, M0(0)) || monsters(d, 0).contains(&SILENT_SWORDSMAN_LV7));
    if has_activation(&d, M0(0)) {
        activate_at(&mut d, M0(0), vec![]);
    }
    resolve(&mut d);
    assert_eq!(monsters(&d, 0), vec![SILENT_SWORDSMAN_LV7]);
    // Spells do nothing.
    d.players[0].hand.push(POT_OF_GREED);
    to(&mut d, 5, Phase::Main1);
    let n = hand(&d, 0).len();
    activate(&mut d, POT_OF_GREED, vec![]);
    resolve(&mut d);
    assert_eq!(hand(&d, 0).len(), n - 1);
}

#[test]
fn sorcerer_of_dark_magic_needs_two_high_spellcasters_and_negates_traps() {
    let mut d = duel(&[SORCERER_OF_DARK_MAGIC]);
    up(&mut d, 0, 0, DARK_MAGICIAN);
    let src = hand_ref(&d, 0, SORCERER_OF_DARK_MAGIC);
    assert!(!has_activation(&d, src), "two Level 6+ Spellcasters");
    up(&mut d, 0, 1, DARK_MAGICIAN);
    activate_at(&mut d, src, vec![M0(0), M0(1)]);
    resolve(&mut d);
    assert_eq!(monsters(&d, 0), vec![SORCERER_OF_DARK_MAGIC]);
    // The opponent's Mirror Force is negated.
    set_card(&mut d, 1, 0, MIRROR_FORCE);
    let z = d.players[0].monsters.iter().position(Option::is_some).unwrap();
    to_battle(&mut d);
    attack(&mut d, z, AttackTarget::Direct);
    activate_at(&mut d, ST1(0), vec![]);
    play_until(&mut d, |d| d.prompt().player == 0 && has_activation(d, M0(z)));
    activate_at(&mut d, M0(z), vec![]);
    resolve(&mut d);
    assert_eq!(monsters(&d, 0), vec![SORCERER_OF_DARK_MAGIC]);
    assert_eq!(d.players[1].lp, 8000 - 3200);
}

#[test]
fn sinister_serpent_returns_to_the_hand_each_standby_phase() {
    let mut d = duel(&[]);
    d.players[0].graveyard.push(SINISTER_SERPENT);
    to(&mut d, 3, Phase::Standby);
    play_until(&mut d, |d| has_activation(d, CardRef::grave(0, 0)) || d.phase == Phase::Main1);
    if has_activation(&d, CardRef::grave(0, 0)) {
        activate_at(&mut d, CardRef::grave(0, 0), vec![]);
    }
    resolve(&mut d);
    assert!(hand(&d, 0).contains(&SINISTER_SERPENT));
}

#[test]
fn sinister_serpent_is_once_per_turn_by_name_and_banishes_a_copy_later() {
    let mut d = duel(&[]);
    d.players[0].graveyard = vec![SINISTER_SERPENT, SINISTER_SERPENT];
    to(&mut d, 3, Phase::Standby);
    play_until(&mut d, |d| has_activation(d, CardRef::grave(0, 0)) || has_activation(d, CardRef::grave(0, 1)));
    let src = if has_activation(&d, CardRef::grave(0, 0)) { CardRef::grave(0, 0) } else { CardRef::grave(0, 1) };
    activate_at(&mut d, src, vec![]);
    resolve(&mut d);
    play_until(&mut d, |d| d.phase == Phase::Main1 || has_activation(d, CardRef::grave(0, 0)));
    assert!(!has_activation(&d, CardRef::grave(0, 0)), "once per turn, by name");
    assert_eq!(hand(&d, 0).iter().filter(|&&c| c == SINISTER_SERPENT).count(), 1);
    // Not in your own End Phase: the opponent's next one.
    to(&mut d, 4, Phase::Main1);
    assert_eq!(grave(&d, 0), vec![SINISTER_SERPENT]);
    to(&mut d, 5, Phase::Draw);
    assert_eq!(banished(&d, 0), vec![SINISTER_SERPENT], "the copy in the GY");
    assert!(grave(&d, 0).is_empty());
    assert!(hand(&d, 0).contains(&SINISTER_SERPENT));
}

#[test]
fn archfiend_of_gilfer_equips_from_the_gy_for_minus_500() {
    let mut d = duel(&[]);
    up(&mut d, 1, 0, SUMMONED_SKULL);
    up(&mut d, 0, 0, ARCHFIEND_OF_GILFER);
    up(&mut d, 1, 1, BEWD);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(1));
    settle(&mut d);
    if choosing(&d) {
        pick(&mut d, vec![M1(0)]);
    }
    resolve(&mut d);
    assert_eq!(d.atk(M1(0)), 2000);
    assert_eq!(spell_traps(&d, 0), vec![ARCHFIEND_OF_GILFER]);
}

#[test]
fn amazoness_chain_master_takes_a_monster_from_the_opponents_hand() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, SUMMONED_SKULL);
    up(&mut d, 1, 0, AMAZONESS_CHAIN_MASTER);
    d.players[0].hand = vec![DARK_HOLE, BEWD];
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    play_until(&mut d, |d| d.prompt().player == 1 && !idle(d) && (choosing(d) || has_activation(d, CardRef::grave(1, 0))));
    if has_activation(&d, CardRef::grave(1, 0)) {
        activate_at(&mut d, CardRef::grave(1, 0), vec![]);
    }
    resolve(&mut d);
    assert_eq!(d.players[1].lp, 8000 - 1000 - 1500);
    assert_eq!(hand(&d, 0), vec![DARK_HOLE]);
    assert!(hand(&d, 1).contains(&BEWD));
}

// ------------------------------------------------- Harder ones (batch two)

const DARK_DESIGNATOR: CardId = 78053598;
const CHANGE_OF_HEART: CardId = 4031928;
const SHADOW_SPELL: CardId = 29267084;
const TIME_WIZARD: CardId = 71625222;
const BOOK_OF_TAIYOU: CardId = 38699854;
const WATAPON: CardId = 87774234;
const RETURN_FROM_DD: CardId = 27174286;
const PYRAMID_OF_LIGHT: CardId = 53569894;
const ANDRO_SPHINX: CardId = 15013468; // 3000/2500
const SPHINX_TELEIA: CardId = 51402177; // 2500/3000
const THEINEN: CardId = 87997872; // 3500
const INSECT_QUEEN: CardId = 91512835; // 2200
const INSECT_TOKEN: CardId = 91512836;
const BASIC_INSECT: CardId = 89091579;
const DARK_SAGE: CardId = 92377303;
const BLUE_EYES_SHINING: CardId = 53347303; // 3000
const BIG_SHIELD_GARDNA: CardId = 65240384; // 100/2600
const AQUA_CHORUS: CardId = 95132338;
const SWORD_OF_DRAGONS_SOUL: CardId = 61405855;
const ANTI_SPELL_FRAGRANCE: CardId = 58921041;

#[test]
fn every_promo_card_has_effects() {
    let db = db();
    // Up to the TLM Sneak Peek (promos.json); the later promos
    // (partial_sets.json) are checked with their era's effects.
    let promo: Vec<_> = db.sets().iter().filter(|s| s.kind == duel_core::card::SetKind::Promo && s.released.as_deref().is_some_and(|d| d < "2005-06")).flat_map(|s| s.cards.iter().map(|&(id, _)| id).collect::<Vec<_>>()).collect();
    assert!(promo.len() >= 60, "{}", promo.len());
    for id in promo {
        let c = db.get(id).unwrap();
        let plain = c.subtypes.contains(&duel_core::card::Subtype::Normal) || c.subtypes.contains(&duel_core::card::Subtype::Ritual);
        assert_eq!(c.effects.is_empty(), plain, "{}", c.name);
    }
}

/// Watapon added from the Deck to the hand by an effect summons itself.
/// (Sangan's search can't: it locks the name for the turn.) Dark
/// Designator adds it to the opponent's hand.
#[test]
fn watapon_summons_itself_when_added_from_the_deck() {
    let mut d = duel(&[DARK_DESIGNATOR]);
    d.players[1].deck.insert(0, WATAPON);
    activate(&mut d, DARK_DESIGNATOR, vec![]);
    play_until(&mut d, |d| declaring(d));
    declare(&mut d, "Watapon");
    play_until(&mut d, |d| idle(d) || (d.prompt().player == 1 && has_activation(d, watapon_in_hand(d))));
    let w = watapon_in_hand(&d);
    activate_at(&mut d, w, vec![]);
    resolve(&mut d);
    assert_eq!(monsters(&d, 1), vec![WATAPON]);
}

fn watapon_in_hand(d: &Duel) -> CardRef {
    d.players[1].hand.iter().position(|&c| c == WATAPON).map_or(CardRef::hand(1, 99), |i| CardRef::hand(1, i))
}

#[test]
fn return_from_the_different_dimension_brings_back_the_banished_until_the_end_phase() {
    let mut d = duel(&[]);
    d.players[0].banished = vec![CELTIC, SUMMONED_SKULL, POT_OF_GREED];
    set_card(&mut d, 0, 0, RETURN_FROM_DD);
    activate_at(&mut d, ST0(0), vec![]);
    resolve(&mut d);
    assert_eq!(d.players[0].lp, 4000);
    let mut m = monsters(&d, 0);
    m.sort();
    assert_eq!(m, {
        let mut v = vec![CELTIC, SUMMONED_SKULL];
        v.sort();
        v
    });
    to(&mut d, 2, Phase::Main1);
    assert!(monsters(&d, 0).is_empty());
    assert_eq!(banished(&d, 0).len(), 3);
}

#[test]
fn the_sphinxes_come_with_pyramid_of_light_and_go_with_it() {
    let mut d = duel(&[ANDRO_SPHINX, MST]);
    assert!(!has_activation(&d, hand_ref(&d, 0, ANDRO_SPHINX)));
    face_up(&mut d, 0, 0, PYRAMID_OF_LIGHT);
    let src = hand_ref(&d, 0, ANDRO_SPHINX);
    use_at(&mut d, src);
    resolve(&mut d);
    assert_eq!(monsters(&d, 0), vec![ANDRO_SPHINX]);
    assert_eq!(d.players[0].lp, 7500);
    activate(&mut d, MST, vec![ST0(0)]);
    resolve(&mut d);
    assert!(monsters(&d, 0).is_empty());
    assert_eq!(banished(&d, 0), vec![ANDRO_SPHINX]);
}

#[test]
fn sphinxes_burn_for_defense_position_monsters_they_destroy() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, ANDRO_SPHINX);
    up_def(&mut d, 1, 0, CELTIC);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    resolve(&mut d);
    assert_eq!(d.players[1].lp, 8000 - 700, "half Celtic Guardian's 1400 ATK");

    let mut d = duel(&[]);
    up(&mut d, 0, 0, SPHINX_TELEIA);
    up_def(&mut d, 1, 0, MYSTICAL_ELF);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    resolve(&mut d);
    assert_eq!(d.players[1].lp, 8000 - 1000, "half Mystical Elf's 2000 DEF");
}

#[test]
fn theinen_rises_from_the_hand_when_both_sphinxes_are_destroyed_together() {
    let mut d = duel(&[DARK_HOLE, THEINEN]);
    up(&mut d, 0, 0, ANDRO_SPHINX);
    up(&mut d, 0, 1, SPHINX_TELEIA);
    activate(&mut d, DARK_HOLE, vec![]);
    play_until(&mut d, |d| idle(d) || has_activation(d, CardRef::hand(0, 0)));
    activate_at(&mut d, CardRef::hand(0, 0), vec![]);
    play_until(&mut d, |d| idle(d) || d.players[0].monsters.iter().flatten().any(|m| m.card == THEINEN) && has_activation(d, M0(2)));
    let z = d.players[0].monsters.iter().position(|m| m.as_ref().is_some_and(|m| m.card == THEINEN)).unwrap();
    if has_activation(&d, M0(z)) {
        activate_at(&mut d, M0(z), vec![]);
    }
    resolve(&mut d);
    assert_eq!(monsters(&d, 0), vec![THEINEN]);
    assert_eq!(d.atk(M0(z)), 6500);
    assert_eq!(d.players[0].lp, 7000);
}

#[test]
fn theinen_rises_from_the_deck_when_pyramid_of_light_takes_the_sphinxes() {
    let mut d = duel(&[MST]);
    face_up(&mut d, 0, 0, PYRAMID_OF_LIGHT);
    up(&mut d, 0, 0, ANDRO_SPHINX);
    up(&mut d, 0, 1, SPHINX_TELEIA);
    d.players[0].deck.insert(0, THEINEN);
    let deck = CardRef::new(0, Location::Deck, 0);
    activate(&mut d, MST, vec![ST0(0)]);
    play_until(&mut d, |d| idle(d) || has_activation(d, deck));
    assert_eq!(banished(&d, 0).len(), 2, "both Sphinxes destroyed and banished");
    activate_at(&mut d, deck, vec![]);
    play_until(&mut d, |d| idle(d) || d.players[0].monsters.iter().flatten().any(|m| m.card == THEINEN));
    assert!(monsters(&d, 0).contains(&THEINEN));
    assert!(!d.players[0].deck.contains(&THEINEN));
}

#[test]
fn theinen_needs_both_sphinxes_and_its_own_effect() {
    // Only one of them destroyed: nothing.
    let mut d = duel(&[DARK_HOLE, THEINEN]);
    up(&mut d, 0, 0, ANDRO_SPHINX);
    up(&mut d, 0, 1, CELTIC);
    activate(&mut d, DARK_HOLE, vec![]);
    play_until(&mut d, |d| idle(d) || has_activation(d, CardRef::hand(0, 0)));
    assert!(idle(&d));
    // Monster Reborn can't bring it back.
    let mut d = duel(&[MONSTER_REBORN]);
    d.players[0].graveyard = vec![THEINEN];
    assert!(options(&d, hand_ref(&d, 0, MONSTER_REBORN)).iter().all(|o| o.is_empty() || o[0].loc != Location::Grave || o[0].player != 0));
}

#[test]
fn insect_queen_tributes_to_attack_and_lays_an_egg() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, INSECT_QUEEN);
    up(&mut d, 1, 0, CELTIC);
    to_battle(&mut d);
    assert!(!can_attack(&d, 0), "nothing to Tribute");
    let mut d = duel(&[]);
    up(&mut d, 0, 0, INSECT_QUEEN);
    up(&mut d, 0, 1, BASIC_INSECT);
    up(&mut d, 1, 0, CELTIC);
    assert_eq!(d.atk(M0(0)), 2600);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    settle(&mut d);
    // The Tribute is the attack's cost: chosen at once, not a chain link.
    assert!(choosing(&d), "pick the Tribute");
    assert!(d.chain().is_empty());
    pick(&mut d, vec![M0(1)]);
    assert!(grave(&d, 0).contains(&BASIC_INSECT));
    assert!(d.chain().is_empty());
    resolve(&mut d);
    assert!(grave(&d, 0).contains(&BASIC_INSECT));
    assert!(monsters(&d, 1).is_empty());
    to(&mut d, 4, Phase::Main1);
    assert!(monsters(&d, 0).contains(&INSECT_TOKEN));
}

#[test]
fn time_wizard_calls_dark_sage_after_a_right_call() {
    for seed in 0..40 {
        let mut deck = vec![DARK_SAGE, POT_OF_GREED];
        deck.extend(vec![SILVER_FANG; 38]);
        let (mut d, _) = Duel::new(db(), [deck, vec![SILVER_FANG; 40]], DuelConfig { seed, ..DuelConfig::default() }).unwrap();
        d.players[0].hand.clear();
        while d.phase != Phase::Main1 {
            d.apply(Action::NextPhase).unwrap();
        }
        up(&mut d, 0, 0, TIME_WIZARD);
        up(&mut d, 0, 1, DARK_MAGICIAN);
        up(&mut d, 1, 0, CELTIC);
        use_at(&mut d, M0(0));
        let sage = |d: &Duel| CardRef::new(0, Location::Deck, d.players[0].deck.iter().position(|&c| c == DARK_SAGE).unwrap());
        play_until(&mut d, |d| idle(d) || has_activation(d, sage(d)));
        if !monsters(&d, 1).is_empty() {
            continue;
        }
        // Dark Sage's own effect, from the Deck: Tribute Dark Magician.
        let src = sage(&d);
        assert!(has_activation(&d, src), "seed {seed}");
        activate_at(&mut d, src, vec![M0(1)]);
        resolve(&mut d);
        assert!(monsters(&d, 0).contains(&DARK_SAGE), "seed {seed}");
        assert!(grave(&d, 0).contains(&DARK_MAGICIAN));
        assert!(hand(&d, 0).contains(&POT_OF_GREED), "a Spell from the Deck");
        return;
    }
    panic!("never called it right");
}

#[test]
fn dark_sage_needs_time_wizard_and_dark_magician() {
    // Time Wizard's call is the event; Dark Sage can't be summoned otherwise.
    let mut d = duel(&[MONSTER_REBORN]);
    d.players[0].graveyard = vec![DARK_SAGE];
    assert!(options(&d, hand_ref(&d, 0, MONSTER_REBORN)).iter().all(|o| !o.contains(&CardRef::grave(0, 0))));
    // A right call without Dark Magician: nothing to Tribute.
    for seed in 0..40 {
        let mut deck = vec![DARK_SAGE];
        deck.extend(vec![SILVER_FANG; 39]);
        let (mut d, _) = Duel::new(db(), [deck, vec![SILVER_FANG; 40]], DuelConfig { seed, ..DuelConfig::default() }).unwrap();
        d.players[0].hand.clear();
        while d.phase != Phase::Main1 {
            d.apply(Action::NextPhase).unwrap();
        }
        up(&mut d, 0, 0, TIME_WIZARD);
        up(&mut d, 1, 0, CELTIC);
        use_at(&mut d, M0(0));
        resolve(&mut d);
        if !monsters(&d, 1).is_empty() {
            continue;
        }
        assert!(idle(&d), "seed {seed}");
        assert!(d.players[0].deck.contains(&DARK_SAGE));
        return;
    }
    panic!("never called it right");
}

#[test]
fn blue_eyes_shining_dragon_counts_dragons_and_negates_targeting() {
    let d = duel(&[BLUE_EYES_SHINING]);
    assert!(!has_activation(&d, hand_ref(&d, 0, BLUE_EYES_SHINING)), "needs Blue-Eyes Ultimate Dragon");
    let mut d = duel(&[CELTIC]);
    up(&mut d, 0, 0, BLUE_EYES_SHINING);
    d.players[0].graveyard = vec![BEWD, GAIA_DRAGON, CELTIC];
    assert_eq!(d.atk(M0(0)), 3600);
    set_card(&mut d, 1, 0, SHADOW_SPELL);
    summon(&mut d, CELTIC, vec![]);
    play_until(&mut d, |d| d.prompt().player == 1 && has_activation(d, ST1(0)));
    activate_at(&mut d, ST1(0), vec![M0(0)]);
    play_until(&mut d, |d| d.prompt().player == 0 && has_activation(d, M0(0)));
    activate_at(&mut d, M0(0), vec![]);
    resolve(&mut d);
    assert_eq!(d.atk(M0(0)), 3600, "Shadow Spell negated");
}

#[test]
fn big_shield_gardna_stops_a_spell_aimed_at_it_face_down() {
    let mut d = duel(&[CHANGE_OF_HEART]);
    set_monster(&mut d, 1, 0, BIG_SHIELD_GARDNA);
    let ev = activate(&mut d, CHANGE_OF_HEART, vec![M1(0)]);
    // Mandatory: it goes on the chain at once, before anyone answers.
    assert!(ev.iter().any(|e| matches!(e, Event::Activate { player: 1, card: BIG_SHIELD_GARDNA, .. })));
    resolve(&mut d);
    assert_eq!(monsters(&d, 1), vec![BIG_SHIELD_GARDNA]);
    assert_eq!(d.players[1].monsters[0].as_ref().unwrap().position, Position::FaceUpDefense);
    // Face-up, it doesn't.
    let mut d = duel(&[CHANGE_OF_HEART]);
    up_def(&mut d, 1, 0, BIG_SHIELD_GARDNA);
    activate(&mut d, CHANGE_OF_HEART, vec![M1(0)]);
    resolve(&mut d);
    assert_eq!(monsters(&d, 0), vec![BIG_SHIELD_GARDNA]);
}

#[test]
fn big_shield_gardna_also_stops_its_controllers_own_spell() {
    let mut d = duel(&[BOOK_OF_TAIYOU]);
    set_monster(&mut d, 0, 0, BIG_SHIELD_GARDNA);
    let ev = activate(&mut d, BOOK_OF_TAIYOU, vec![M0(0)]);
    assert!(ev.iter().any(|e| matches!(e, Event::Activate { player: 0, card: BIG_SHIELD_GARDNA, .. })), "any Spell that targets only it");
    resolve(&mut d);
    assert_eq!(d.players[0].monsters[0].as_ref().unwrap().position, Position::FaceUpDefense);
}

#[test]
fn big_shield_gardna_turns_to_attack_position_after_being_attacked() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, CELTIC);
    up_def(&mut d, 1, 0, BIG_SHIELD_GARDNA);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    resolve(&mut d);
    assert_eq!(d.players[0].lp, 8000 - 1200);
    assert_eq!(d.players[1].monsters[0].as_ref().unwrap().position, Position::FaceUpAttack);
}

#[test]
fn aqua_chorus_boosts_monsters_that_share_a_name_on_the_field() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, CELTIC);
    up(&mut d, 1, 0, CELTIC);
    up(&mut d, 1, 1, SUMMONED_SKULL);
    set_card(&mut d, 0, 0, AQUA_CHORUS);
    activate_at(&mut d, ST0(0), vec![]);
    resolve(&mut d);
    assert_eq!((d.atk(M0(0)), d.def(M1(0))), (1900, 1700));
    assert_eq!(d.atk(M1(1)), 2500);
}

#[test]
fn sword_of_dragons_soul_destroys_a_dragon_it_battled_at_the_end_of_the_battle_phase() {
    let mut d = duel(&[SWORD_OF_DRAGONS_SOUL]);
    up(&mut d, 0, 0, CELTIC);
    up(&mut d, 0, 1, SUMMONED_SKULL);
    up_def(&mut d, 1, 0, GAIA_DRAGON);
    assert!(!options(&d, hand_ref(&d, 0, SWORD_OF_DRAGONS_SOUL)).contains(&vec![M0(1)]), "Warriors only");
    activate(&mut d, SWORD_OF_DRAGONS_SOUL, vec![M0(0)]);
    resolve(&mut d);
    assert_eq!(d.atk(M0(0)), 2100);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    resolve(&mut d);
    assert_eq!(monsters(&d, 1), vec![GAIA_DRAGON], "2100 against 2100 DEF");
    d.apply(Action::NextPhase).unwrap();
    resolve(&mut d);
    assert!(monsters(&d, 1).is_empty());
}

#[test]
fn anti_spell_fragrance_makes_spells_wait_a_turn_set() {
    let mut d = duel(&[POT_OF_GREED]);
    face_up(&mut d, 1, 0, ANTI_SPELL_FRAGRANCE);
    assert!(!has_activation(&d, hand_ref(&d, 0, POT_OF_GREED)), "not from the hand");
    d.apply(Action::SetSpellTrap { hand_idx: 0 }).unwrap();
    let z = d.players[0].spell_traps.iter().position(Option::is_some).unwrap();
    assert!(!has_activation(&d, ST0(z)), "not the turn it is Set");
    // Set before this turn: fine.
    set_card(&mut d, 0, 4, POT_OF_GREED);
    assert!(has_activation(&d, ST0(4)));
}

const MAKYURA: CardId = 21593977; // DARK warrior 1600/1200
const WABOKU: CardId = 12607053;
const SOLOMONS_LAWBOOK: CardId = 23471572;

/// Play on until `card`'s effect is offered, then use it.
fn accept_effect(d: &mut Duel, card: CardId) {
    let find = |d: &Duel| {
        d.legal_actions().into_iter().find(|a| matches!(a, Action::Activate { source, .. } if d.card_at(*source) == Some(card)))
    };
    play_until(d, |d| find(d).is_some());
    let a = find(d).unwrap();
    d.apply(a).unwrap();
}

#[test]
fn makyura_lets_its_controller_activate_one_trap_from_the_hand_this_turn() {
    let mut d = duel(&[DARK_HOLE, WABOKU, SOLOMONS_LAWBOOK]);
    up(&mut d, 0, 0, MAKYURA);
    assert!(!has_activation(&d, hand_ref(&d, 0, WABOKU)), "not before Makyura goes");
    activate(&mut d, DARK_HOLE, vec![]);
    accept_effect(&mut d, MAKYURA);
    resolve(&mut d);
    assert!(grave(&d, 0).contains(&MAKYURA));
    assert!(has_activation(&d, hand_ref(&d, 0, WABOKU)));
    assert!(has_activation(&d, hand_ref(&d, 0, SOLOMONS_LAWBOOK)));
    activate(&mut d, WABOKU, vec![]);
    resolve(&mut d);
    assert!(grave(&d, 0).contains(&WABOKU));
    assert!(!has_activation(&d, hand_ref(&d, 0, SOLOMONS_LAWBOOK)), "only 1 Trap Card");
}

#[test]
fn makyuras_allowance_ends_with_the_turn() {
    let mut d = duel(&[DARK_HOLE, WABOKU]);
    up(&mut d, 0, 0, MAKYURA);
    activate(&mut d, DARK_HOLE, vec![]);
    accept_effect(&mut d, MAKYURA);
    resolve(&mut d);
    assert!(d.hand_trap_allowed(0));
    play_until(&mut d, |d| d.turn == 2);
    assert!(!d.hand_trap_allowed(0));
}

#[test]
fn makyura_destroyed_in_battle_lets_a_trap_answer_on_the_opponents_turn() {
    let mut d = duel(&[WABOKU]);
    up(&mut d, 0, 0, MAKYURA);
    up(&mut d, 1, 0, BEWD);
    play_until(&mut d, |d| d.turn == 2 && d.phase == Phase::Battle && d.prompt().player == 1 && can_attack(d, 0));
    attack(&mut d, 0, AttackTarget::Monster(0));
    accept_effect(&mut d, MAKYURA);
    assert!(d.hand_trap_allowed(0));
    let waboku = |d: &Duel| d.players[0].hand.contains(&WABOKU) && d.prompt().player == 0 && has_activation(d, hand_ref(d, 0, WABOKU));
    play_until(&mut d, |d| waboku(d) || d.turn == 3);
    assert!(waboku(&d), "offered in a window of turn 2");
    assert_eq!(d.turn, 2);
}

#[test]
fn makyura_is_in_dark_beginning_1() {
    let db = db();
    assert!(db.set("DB1").unwrap().cards.iter().any(|(c, _)| *c == MAKYURA));
}
