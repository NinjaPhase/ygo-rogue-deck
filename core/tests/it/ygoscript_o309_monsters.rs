//! Pharaoh's Inheritance (OCG, 2004-05-01; O309): its monsters with effects.
//! New here: `sent_to_graveyard(this, from = hand[, by = $opp])`,
//! `event_destroyed_after_flip()`, `no_damage_from_battles_with`,
//! `shuffle_battle_destroyed` and `negate_graveyard_effects`.
#![allow(dead_code)]
use crate::common::*;
use duel_core::action::AttackTarget;
use duel_core::*;

const SPIRIT_OF_THE_PHARAOH: CardId = 25343280;
const THEBAN_NIGHTMARE: CardId = 51838385;
const ASWAN_APPARITION: CardId = 88236094;
const PROTECTOR_OF_THE_SANCTUARY: CardId = 24221739;
const NUBIAN_GUARD: CardId = 51616747;
const LEGACY_HUNTER: CardId = 87010442;
const DESERTAPIR: CardId = 13409151;
const SAND_GAMBLER: CardId = 50593156;
const LACOODA: CardId = 86988864;
const GHOST_KNIGHT_OF_JACKAL: CardId = 13386503;
const ABSORBING_KID: CardId = 49771608;
const ELEPHANT_BLESSING: CardId = 85166216;
const ELEPHANT_DISASTER: CardId = 12160911;
const SPIRIT_CALLER: CardId = 48659020;
const EMISSARY_OF_THE_AFTERLIFE: CardId = 75043725;
const GRAVE_PROTECTOR: CardId = 11448373;
const DOUBLE_COSTON: CardId = 44436472;
const REGENERATING_MUMMY: CardId = 70821187;
const NIGHT_ASSAILANT: CardId = 16226786;
const MAN_THRO_TRO: CardId = 43714890;
const KING_OF_THE_SWAMP: CardId = 79109599;
const EMISSARY_OF_THE_OASIS: CardId = 6103294;
const THE_END_OF_ANUBIS: CardId = 65403020;

const SILVER_FANG: CardId = 90357090; // Level 3 Normal, 1200/800
const SKULL_SERVANT: CardId = 32274490; // Level 1 Zombie Normal
const BLUE_EYES: CardId = 89631139; // Level 8 Normal, 3000
const DARK_MAGICIAN: CardId = 36996508; // Level 7 DARK Normal
const BATTLE_OX: CardId = 5053103; // Level 4 Normal, 1700
const MAN_EATER_BUG: CardId = 54652250; // FLIP
const CONFISCATION: CardId = 17375316;
const POLYMERIZATION: CardId = 24094653;
const GAIA_THE_FIERCE_KNIGHT: CardId = 6368038;
const GAIA_THE_DRAGON_CHAMPION: CardId = 66889139;
const RAIGEKI: CardId = 12580477;
const DARK_HOLE: CardId = 53129443;
const TRAP_HOLE: CardId = 4206964;
const CALL_OF_THE_HAUNTED: CardId = 97077563;
const LEVEL_LIMIT_AREA_B: CardId = 3136426; // Continuous Spell
const MONSTER_REBORN: CardId = 83764718;
const SANGAN: CardId = 26202165;

fn duel_with_extra(hand: &[CardId], extra: &[CardId]) -> Duel {
    let cfg = DuelConfig { extra: [extra.to_vec(), vec![]], ..Default::default() };
    let (mut d, _) = Duel::new(db(), [vec![SILVER_FANG; 40], vec![SILVER_FANG; 40]], cfg).unwrap();
    d.players[0].hand = hand.to_vec().into();
    d.players[1].hand.clear();
    while d.phase != Phase::Main1 {
        d.apply(Action::NextPhase).unwrap();
    }
    d
}

/// Player 0's turn 3 in the Battle Phase.
fn battle(hand: &[CardId]) -> Duel {
    let mut d = third_turn(hand);
    to_phase(&mut d, Phase::Battle);
    d
}

fn direct(d: &mut Duel, attacker: usize) {
    d.apply(Action::Attack { attacker, target: AttackTarget::Direct }).unwrap();
    run(d);
}

fn attack(d: &mut Duel, attacker: usize, z: usize) {
    attack_monster(d, attacker, z);
    run(d);
}

fn grave(d: &mut Duel, p: PlayerId, cards: &[CardId]) {
    d.players[p].graveyard = cards.to_vec().into();
}

fn count_in_grave(d: &Duel, p: PlayerId, id: CardId) -> usize {
    d.players[p].graveyard.iter().filter(|&&c| c == id).count()
}

#[test]
fn spirit_of_the_pharaoh_cannot_be_summoned_any_other_way() {
    let d = duel(&[SPIRIT_OF_THE_PHARAOH]);
    assert!(
        !d.legal_actions().iter().any(|a| matches!(a, Action::NormalSummon { .. } | Action::SetMonster { .. })),
        "not Normal Summoned or Set (it needs 2 Tributes anyway)"
    );
    let mut d = duel(&[MONSTER_REBORN]);
    grave(&mut d, 0, &[SPIRIT_OF_THE_PHARAOH]);
    let reborn = hand_ref(&d, 0, MONSTER_REBORN);
    assert!(options_at(&d, reborn).is_empty(), "only \"The First Sarcophagus\" summons it");
}

#[test]
fn theban_nightmare_gains_1500_with_no_hand_and_no_spell_trap() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, THEBAN_NIGHTMARE, Position::FaceUpAttack);
    assert_eq!(atk(&d, 0, 0), 3000);
    d.players[0].hand = vec![SILVER_FANG].into();
    assert_eq!(atk(&d, 0, 0), 1500, "a card in hand");
    d.players[0].hand.clear();
    set_trap(&mut d, 0, 0, TRAP_HOLE);
    assert_eq!(atk(&d, 0, 0), 1500, "a card in a Spell & Trap Zone");
    d.players[0].spell_traps[0] = None;
    assert_eq!(atk(&d, 0, 0), 3000);
    // The opponent's hand and Spells and Traps don't count.
    d.players[1].hand = vec![SILVER_FANG].into();
    set_trap(&mut d, 1, 0, TRAP_HOLE);
    assert_eq!(atk(&d, 0, 0), 3000);
}

#[test]
fn aswan_apparition_returns_a_trap_to_the_top_of_the_deck() {
    let mut d = battle(&[]);
    place(&mut d, 0, 0, ASWAN_APPARITION, Position::FaceUpAttack);
    grave(&mut d, 0, &[TRAP_HOLE, DARK_HOLE]);
    direct(&mut d, 0);
    assert_eq!(d.players[1].lp, 7500);
    assert_eq!(d.players[0].deck.last(), Some(&TRAP_HOLE));
    assert_eq!(count_in_grave(&d, 0, TRAP_HOLE), 0);
    assert_eq!(count_in_grave(&d, 0, DARK_HOLE), 1, "the Spell stays");
}

#[test]
fn nubian_guard_returns_a_continuous_spell_only() {
    let mut d = battle(&[]);
    place(&mut d, 0, 0, NUBIAN_GUARD, Position::FaceUpAttack);
    grave(&mut d, 0, &[CALL_OF_THE_HAUNTED, DARK_HOLE, LEVEL_LIMIT_AREA_B]);
    direct(&mut d, 0);
    assert_eq!(d.players[0].deck.last(), Some(&LEVEL_LIMIT_AREA_B));
    assert_eq!(d.players[0].graveyard.len(), 2);
    // No Continuous Spell there: nothing to return.
    let mut d = battle(&[]);
    place(&mut d, 0, 0, NUBIAN_GUARD, Position::FaceUpAttack);
    grave(&mut d, 0, &[CALL_OF_THE_HAUNTED, DARK_HOLE]);
    let top = d.players[0].deck.last().copied();
    direct(&mut d, 0);
    assert_eq!(d.players[1].lp, 7500);
    assert_eq!(d.players[0].deck.last().copied(), top);
    assert_eq!(d.players[0].graveyard.len(), 2);
}

#[test]
fn legacy_hunter_returns_a_random_card_when_it_destroys_a_face_down_monster() {
    let mut d = battle(&[]);
    place(&mut d, 0, 0, LEGACY_HUNTER, Position::FaceUpAttack);
    place(&mut d, 1, 0, SILVER_FANG, Position::FaceDownDefense);
    d.players[1].hand = vec![BLUE_EYES, SKULL_SERVANT].into();
    let deck = d.players[1].deck.len();
    attack(&mut d, 0, 0);
    assert!(in_grave(&d, 1, SILVER_FANG));
    assert_eq!(d.players[1].hand.len(), 1, "1 random card back");
    assert_eq!(d.players[1].deck.len(), deck + 1);
}

#[test]
fn legacy_hunter_ignores_a_face_up_monster() {
    let mut d = battle(&[]);
    place(&mut d, 0, 0, LEGACY_HUNTER, Position::FaceUpAttack);
    place(&mut d, 1, 0, SILVER_FANG, Position::FaceUpDefense);
    d.players[1].hand = vec![BLUE_EYES, SKULL_SERVANT].into();
    // 1000 ATK is more than 800 DEF.
    attack(&mut d, 0, 0);
    assert!(in_grave(&d, 1, SILVER_FANG));
    assert_eq!(d.players[1].hand.len(), 2);
}

#[test]
fn desertapir_turns_another_monster_face_down_never_a_desertapir() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, DESERTAPIR, Position::FaceDownDefense);
    place(&mut d, 0, 1, DESERTAPIR, Position::FaceUpAttack);
    place(&mut d, 1, 0, SILVER_FANG, Position::FaceUpAttack);
    d.apply(Action::FlipSummon { zone: 0 }).unwrap();
    run(&mut d);
    assert_eq!(d.players[1].monsters[0].as_ref().unwrap().position, Position::FaceDownDefense);
    assert_eq!(d.players[0].monsters[1].as_ref().unwrap().position, Position::FaceUpAttack);
}

#[test]
fn desertapir_does_not_activate_with_nothing_to_flip() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, DESERTAPIR, Position::FaceDownDefense);
    place(&mut d, 0, 1, DESERTAPIR, Position::FaceUpAttack);
    d.apply(Action::FlipSummon { zone: 0 }).unwrap();
    run(&mut d);
    assert_eq!(d.players[0].monsters[1].as_ref().unwrap().position, Position::FaceUpAttack);
}

#[test]
fn sand_gambler_destroys_one_side_on_three_equal_coins() {
    let (mut heads, mut tails, mut none) = (0, 0, 0);
    for seed in 0..120 {
        let mut d = seeded(&[], seed);
        place(&mut d, 0, 0, SAND_GAMBLER, Position::FaceUpAttack);
        place(&mut d, 0, 1, SILVER_FANG, Position::FaceUpAttack);
        place(&mut d, 1, 0, SILVER_FANG, Position::FaceUpAttack);
        let source = CardRef::monster(0, 0);
        let targets = options_at(&d, source).into_iter().next().expect("it can be used");
        d.apply(Action::Activate { source, targets }).unwrap();
        run(&mut d);
        let (mine, theirs) = (monsters(&d, 0).len(), monsters(&d, 1).len());
        match (mine, theirs) {
            (2, 0) => heads += 1,
            (0, 1) => tails += 1,
            (2, 1) => none += 1,
            other => panic!("seed {seed}: {other:?}"),
        }
        // Once per turn.
        if mine > 0 {
            assert!(options_at(&d, source).is_empty());
        }
    }
    assert!(heads > 0 && tails > 0 && none > 0, "{heads} {tails} {none}");
}

#[test]
fn three_hump_lacooda_tributes_two_of_three_to_draw_three() {
    let mut d = duel(&[]);
    for z in 0..3 {
        place(&mut d, 0, z, LACOODA, Position::FaceUpAttack);
    }
    let source = CardRef::monster(0, 0);
    let targets = options_at(&d, source).into_iter().next().expect("3 face-up copies");
    d.apply(Action::Activate { source, targets }).unwrap();
    run(&mut d);
    assert_eq!(d.players[0].hand.len(), 3);
    assert_eq!(monsters(&d, 0).len(), 1);
    assert_eq!(count_in_grave(&d, 0, LACOODA), 2);
    // With 2 it can't.
    let mut d = duel(&[]);
    for z in 0..2 {
        place(&mut d, 0, z, LACOODA, Position::FaceUpAttack);
    }
    assert!(options_at(&d, CardRef::monster(0, 0)).is_empty());
    // A face-down one doesn't count.
    let mut d = duel(&[]);
    place(&mut d, 0, 0, LACOODA, Position::FaceUpAttack);
    place(&mut d, 0, 1, LACOODA, Position::FaceUpAttack);
    place(&mut d, 0, 3, LACOODA, Position::FaceDownDefense);
    assert!(options_at(&d, CardRef::monster(0, 0)).is_empty());
}

#[test]
fn ghost_knight_of_jackal_takes_the_destroyed_monster_in_defense_position() {
    let mut d = battle(&[]);
    place(&mut d, 0, 0, GHOST_KNIGHT_OF_JACKAL, Position::FaceUpAttack);
    place(&mut d, 1, 0, SILVER_FANG, Position::FaceUpAttack);
    attack(&mut d, 0, 0);
    assert!(!in_grave(&d, 1, SILVER_FANG));
    let z = zone_of(&d, 0, SILVER_FANG);
    assert_eq!(d.players[0].monsters[z].as_ref().unwrap().position, Position::FaceUpDefense);
}

#[test]
fn absorbing_kid_gains_300_per_level_of_what_it_destroys() {
    let mut d = battle(&[]);
    place(&mut d, 0, 0, ABSORBING_KID, Position::FaceUpAttack);
    place(&mut d, 1, 0, SILVER_FANG, Position::FaceUpAttack);
    attack(&mut d, 0, 0);
    assert_eq!(d.players[0].lp, 8000 + 3 * 300);
}

#[test]
fn the_elephant_statues_answer_a_discard_by_the_opponents_effect() {
    // Blessing: its owner gains 2000 LP.
    let mut d = duel(&[CONFISCATION]);
    d.players[1].hand = vec![ELEPHANT_BLESSING].into();
    activate(&mut d, CONFISCATION, vec![]);
    run(&mut d);
    assert!(in_grave(&d, 1, ELEPHANT_BLESSING));
    assert_eq!(d.players[1].lp, 10000);
    // Disaster: 2000 damage to the opponent of its owner.
    let mut d = duel(&[CONFISCATION]);
    d.players[1].hand = vec![ELEPHANT_DISASTER].into();
    activate(&mut d, CONFISCATION, vec![]);
    run(&mut d);
    assert!(in_grave(&d, 1, ELEPHANT_DISASTER));
    assert_eq!(d.players[0].lp, 8000 - 1000 - 2000);
}

#[test]
fn an_elephant_statue_sent_to_the_graveyard_from_the_field_does_nothing() {
    let mut d = duel(&[RAIGEKI]);
    place(&mut d, 1, 0, ELEPHANT_BLESSING, Position::FaceUpAttack);
    activate(&mut d, RAIGEKI, vec![]);
    run(&mut d);
    assert!(in_grave(&d, 1, ELEPHANT_BLESSING));
    assert_eq!(d.players[1].lp, 8000);
}

#[test]
fn regenerating_mummy_returns_to_the_hand() {
    let mut d = duel(&[CONFISCATION]);
    d.players[1].hand = vec![REGENERATING_MUMMY].into();
    activate(&mut d, CONFISCATION, vec![]);
    run(&mut d);
    assert!(!in_grave(&d, 1, REGENERATING_MUMMY));
    assert_eq!(d.players[1].hand.iter().copied().collect::<Vec<_>>(), vec![REGENERATING_MUMMY]);
}

#[test]
fn spirit_caller_summons_a_level_3_or_lower_normal_monster_from_the_graveyard() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, SPIRIT_CALLER, Position::FaceDownDefense);
    grave(&mut d, 0, &[DARK_MAGICIAN, MAN_EATER_BUG, BATTLE_OX, SKULL_SERVANT]);
    d.apply(Action::FlipSummon { zone: 0 }).unwrap();
    run(&mut d);
    assert_eq!(monsters(&d, 0).len(), 2);
    assert!(monsters(&d, 0).contains(&SKULL_SERVANT), "the only Level 3 or lower Normal Monster");
    assert_eq!(d.players[0].graveyard.len(), 3);
}

#[test]
fn emissary_of_the_afterlife_gives_each_player_a_normal_monster() {
    let mut d = duel(&[RAIGEKI]);
    place(&mut d, 0, 0, EMISSARY_OF_THE_AFTERLIFE, Position::FaceUpAttack);
    d.players[0].deck = vec![BLUE_EYES, SKULL_SERVANT, SANGAN].into();
    d.players[1].deck = vec![BATTLE_OX, SILVER_FANG].into();
    // The Raigeki is the other player's; use Dark Hole to destroy the Emissary.
    d.players[0].hand = vec![DARK_HOLE].into();
    activate(&mut d, DARK_HOLE, vec![]);
    run(&mut d);
    assert!(in_grave(&d, 0, EMISSARY_OF_THE_AFTERLIFE));
    assert_eq!(d.players[0].hand.iter().copied().collect::<Vec<_>>(), vec![SKULL_SERVANT]);
    assert_eq!(d.players[1].hand.iter().copied().collect::<Vec<_>>(), vec![SILVER_FANG]);
}

#[test]
fn emissary_of_the_afterlife_still_helps_the_player_who_has_one() {
    let mut d = duel(&[DARK_HOLE]);
    place(&mut d, 0, 0, EMISSARY_OF_THE_AFTERLIFE, Position::FaceUpAttack);
    d.players[0].deck = vec![BLUE_EYES, SKULL_SERVANT].into();
    d.players[1].deck = vec![BATTLE_OX, BLUE_EYES].into();
    activate(&mut d, DARK_HOLE, vec![]);
    run(&mut d);
    assert_eq!(d.players[0].hand.iter().copied().collect::<Vec<_>>(), vec![SKULL_SERVANT]);
    assert!(d.players[1].hand.is_empty());
}

#[test]
fn grave_protector_shuffles_battle_destroyed_monsters_into_the_deck() {
    let mut d = battle(&[]);
    place(&mut d, 0, 0, BATTLE_OX, Position::FaceUpAttack);
    place(&mut d, 0, 1, GRAVE_PROTECTOR, Position::FaceUpDefense);
    place(&mut d, 1, 0, SILVER_FANG, Position::FaceUpAttack);
    let deck = d.players[1].deck.len();
    attack(&mut d, 0, 0);
    assert_eq!(monster(&d, 1, 0), None);
    assert!(!in_grave(&d, 1, SILVER_FANG), "not in the Graveyard");
    assert_eq!(d.players[1].deck.len(), deck + 1, "in the Deck");
}

#[test]
fn grave_protector_is_sent_to_the_graveyard_itself() {
    let mut d = battle(&[]);
    place(&mut d, 0, 0, GRAVE_PROTECTOR, Position::FaceUpAttack);
    place(&mut d, 1, 0, SILVER_FANG, Position::FaceUpAttack);
    let deck = d.players[0].deck.len();
    attack(&mut d, 0, 0);
    assert!(in_grave(&d, 0, GRAVE_PROTECTOR));
    assert_eq!(d.players[0].deck.len(), deck);
}

#[test]
fn grave_protector_keeps_monsters_destroyed_by_effects_going_to_the_graveyard() {
    let mut d = duel(&[RAIGEKI]);
    place(&mut d, 0, 0, GRAVE_PROTECTOR, Position::FaceUpAttack);
    place(&mut d, 1, 0, SILVER_FANG, Position::FaceUpAttack);
    activate(&mut d, RAIGEKI, vec![]);
    run(&mut d);
    assert!(in_grave(&d, 1, SILVER_FANG));
}

#[test]
fn double_coston_is_two_tributes_for_a_dark_monster_only() {
    let mut d = duel(&[DARK_MAGICIAN, BLUE_EYES]);
    place(&mut d, 0, 0, DOUBLE_COSTON, Position::FaceUpAttack);
    let summons: Vec<Action> = d
        .legal_actions()
        .into_iter()
        .filter(|a| matches!(a, Action::NormalSummon { hand_idx, tributes } if tributes.len() == 1 && *hand_idx == 0))
        .collect();
    assert_eq!(summons.len(), 1, "Dark Magician (DARK, Level 7) with Double Coston alone");
    let blue_eyes = d.players[0].hand.iter().position(|&c| c == BLUE_EYES).unwrap();
    assert!(!d.legal_actions().iter().any(|a| matches!(a, Action::NormalSummon { hand_idx, .. } if *hand_idx == blue_eyes)), "a LIGHT monster needs 2 other Tributes");
}

#[test]
fn night_assailant_destroys_a_monster_when_flipped() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, NIGHT_ASSAILANT, Position::FaceDownDefense);
    place(&mut d, 1, 0, SILVER_FANG, Position::FaceUpAttack);
    d.apply(Action::FlipSummon { zone: 0 }).unwrap();
    run(&mut d);
    assert!(in_grave(&d, 1, SILVER_FANG));
}

#[test]
fn night_assailant_returns_a_flip_monster_when_sent_from_the_hand() {
    let mut d = duel(&[CONFISCATION]);
    d.players[1].hand = vec![NIGHT_ASSAILANT].into();
    grave(&mut d, 1, &[MAN_EATER_BUG, SILVER_FANG, NIGHT_ASSAILANT]);
    activate(&mut d, CONFISCATION, vec![]);
    run(&mut d);
    assert!(d.players[1].hand.iter().any(|&c| c == MAN_EATER_BUG), "the Flip Effect Monster");
    // Not itself: the Night Assailant that was in the GY already could be
    // returned, not the one just sent; the first pick is the Man-Eater Bug.
    assert_eq!(count_in_grave(&d, 1, NIGHT_ASSAILANT), 2);
}

#[test]
fn night_assailant_does_not_answer_a_trip_from_the_field() {
    let mut d = duel(&[DARK_HOLE]);
    d.players[0].hand = vec![DARK_HOLE, NIGHT_ASSAILANT].into();
    grave(&mut d, 0, &[MAN_EATER_BUG]);
    // Normal Summoned, then destroyed on the field.
    d.apply(Action::NormalSummon { hand_idx: 1, tributes: vec![] }).unwrap();
    run(&mut d);
    activate(&mut d, DARK_HOLE, vec![]);
    run(&mut d);
    assert!(in_grave(&d, 0, NIGHT_ASSAILANT));
    assert!(d.players[0].hand.is_empty(), "nothing returned: it came from the field");
}

#[test]
fn man_thro_tro_tributes_a_normal_monster_for_800_damage() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, MAN_THRO_TRO, Position::FaceUpAttack);
    assert!(options_at(&d, CardRef::monster(0, 0)).is_empty(), "no other Normal Monster");
    place(&mut d, 0, 1, SILVER_FANG, Position::FaceUpAttack);
    let source = CardRef::monster(0, 0);
    let targets = options_at(&d, source).into_iter().next().expect("it can be used");
    assert_eq!(targets, vec![CardRef::monster(0, 1)]);
    d.apply(Action::Activate { source, targets }).unwrap();
    run(&mut d);
    assert_eq!(d.players[1].lp, 7200);
    assert!(in_grave(&d, 0, SILVER_FANG));
    // And again: no limit, but it needs another one.
    assert!(options_at(&d, source).is_empty());
}

#[test]
fn king_of_the_swamp_adds_polymerization_when_discarded() {
    let mut d = duel(&[KING_OF_THE_SWAMP]);
    d.players[0].deck = vec![SILVER_FANG, POLYMERIZATION, BLUE_EYES].into();
    let source = hand_ref(&d, 0, KING_OF_THE_SWAMP);
    let targets = options_at(&d, source).into_iter().next().expect("a Polymerization in the Deck");
    d.apply(Action::Activate { source, targets }).unwrap();
    run(&mut d);
    assert!(in_grave(&d, 0, KING_OF_THE_SWAMP));
    assert_eq!(d.players[0].hand.iter().copied().collect::<Vec<_>>(), vec![POLYMERIZATION]);
    // No Polymerization: it can't be activated.
    let mut d = duel(&[KING_OF_THE_SWAMP]);
    let source = hand_ref(&d, 0, KING_OF_THE_SWAMP);
    assert!(options_at(&d, source).is_empty());
}

#[test]
fn king_of_the_swamp_stands_in_for_a_fusion_material() {
    let d = duel_with_extra(&[POLYMERIZATION, GAIA_THE_FIERCE_KNIGHT, KING_OF_THE_SWAMP], &[GAIA_THE_DRAGON_CHAMPION]);
    let poly = hand_ref(&d, 0, POLYMERIZATION);
    assert!(!options_at(&d, poly).is_empty(), "King of the Swamp for Curse of Dragon");
    let d = duel_with_extra(&[POLYMERIZATION, SILVER_FANG, KING_OF_THE_SWAMP], &[GAIA_THE_DRAGON_CHAMPION]);
    let poly = hand_ref(&d, 0, POLYMERIZATION);
    assert!(options_at(&d, poly).is_empty(), "the other material must be correct");
}

#[test]
fn emissary_of_the_oasis_cannot_be_attacked_beside_a_low_normal_monster() {
    let mut d = battle(&[]);
    place(&mut d, 0, 0, BATTLE_OX, Position::FaceUpAttack);
    place(&mut d, 1, 0, EMISSARY_OF_THE_OASIS, Position::FaceUpAttack);
    assert!(attack_options(&d, 0).contains(&AttackTarget::Monster(0)));
    place(&mut d, 1, 1, SILVER_FANG, Position::FaceUpAttack);
    assert_eq!(attack_options(&d, 0), vec![AttackTarget::Monster(1)], "Silver Fang is a Level 3 Normal Monster");
    // A Level 4 one doesn't protect it.
    place(&mut d, 1, 1, BATTLE_OX, Position::FaceUpAttack);
    assert!(attack_options(&d, 0).contains(&AttackTarget::Monster(0)));
}

#[test]
fn emissary_of_the_oasis_cancels_battle_damage_from_a_low_normal_monster() {
    // Its controller takes none from a battle involving a Level 3 or lower
    // Normal Monster: the attacker's.
    let mut d = battle(&[]);
    place(&mut d, 0, 0, SILVER_FANG, Position::FaceUpAttack);
    place(&mut d, 1, 0, EMISSARY_OF_THE_OASIS, Position::FaceUpAttack);
    attack(&mut d, 0, 0);
    assert!(in_grave(&d, 1, EMISSARY_OF_THE_OASIS));
    assert_eq!(d.players[1].lp, 8000);
    // A Level 4 Normal Monster: damage as usual.
    let mut d = battle(&[]);
    place(&mut d, 0, 0, BATTLE_OX, Position::FaceUpAttack);
    place(&mut d, 1, 0, EMISSARY_OF_THE_OASIS, Position::FaceUpAttack);
    attack(&mut d, 0, 0);
    assert_eq!(d.players[1].lp, 8000 - (1700 - 600));
}

#[test]
fn the_end_of_anubis_negates_effects_that_activate_in_the_graveyard() {
    // Sangan, destroyed by Raigeki: it searches from the GY.
    for anubis in [false, true] {
        let mut d = duel(&[RAIGEKI]);
        place(&mut d, 1, 0, SANGAN, Position::FaceUpAttack);
        d.players[1].deck = vec![SILVER_FANG, BLUE_EYES].into();
        if anubis {
            place(&mut d, 0, 0, THE_END_OF_ANUBIS, Position::FaceUpAttack);
        }
        activate(&mut d, RAIGEKI, vec![]);
        run(&mut d);
        assert!(in_grave(&d, 1, SANGAN));
        assert_eq!(d.players[1].hand.len(), usize::from(!anubis), "Sangan's search only without The End of Anubis");
    }
}

#[test]
fn the_end_of_anubis_negates_effects_that_target_the_graveyard() {
    for anubis in [false, true] {
        let mut d = duel(&[MONSTER_REBORN]);
        grave(&mut d, 0, &[BLUE_EYES]);
        if anubis {
            place(&mut d, 1, 0, THE_END_OF_ANUBIS, Position::FaceUpAttack);
        }
        activate(&mut d, MONSTER_REBORN, vec![CardRef::grave(0, 0)]);
        run(&mut d);
        assert_eq!(monsters(&d, 0).contains(&BLUE_EYES), !anubis);
        assert!(in_grave(&d, 0, MONSTER_REBORN));
    }
}

#[test]
fn the_end_of_anubis_negates_aswan_apparition() {
    let mut d = battle(&[]);
    place(&mut d, 0, 0, ASWAN_APPARITION, Position::FaceUpAttack);
    place(&mut d, 0, 4, THE_END_OF_ANUBIS, Position::FaceUpAttack);
    grave(&mut d, 0, &[TRAP_HOLE]);
    let top = d.players[0].deck.last().copied();
    direct(&mut d, 0);
    assert_eq!(d.players[1].lp, 7500);
    assert_eq!(d.players[0].deck.last().copied(), top);
    assert_eq!(count_in_grave(&d, 0, TRAP_HOLE), 1);
}
