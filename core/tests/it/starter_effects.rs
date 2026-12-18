//! Effects of the cards the starter and structure decks before The Lost
//! Millennium brought (Joey, Pegasus, Kaiba Evolution, Yugi Evolution,
//! Zombie Madness, Blaze of Destruction), against the real card database.

use duel_core::*;

use super::effect_helpers::*;

const CELTIC: CardId = 91152256; // EARTH warrior 1400/1200, Level 4, Normal
const BEWD: CardId = 89631139; // LIGHT dragon, Level 8
const REBD: CardId = 74677422; // DARK dragon, Level 7
const SUMMONED_SKULL: CardId = 70781052; // DARK fiend, Level 6
const MYSTICAL_ELF: CardId = 15025844; // LIGHT spellcaster 800/2000, Level 4
const TRAP_HOLE: CardId = 4206964;
const DARK_HOLE: CardId = 53129443;
const MST: CardId = 5318639;
const VAMPIRE_LORD: CardId = 53839837; // Zombie, Level 5
const SKULL_SERVANT: CardId = 32274490; // Zombie, Level 1
const ARMORED_ZOMBIE: CardId = 20277860; // Zombie, Level 3
const CHARCOAL_INPACHI: CardId = 13179332; // FIRE, Level 1
const FLAME_DANCER: CardId = 12883044; // FIRE, Level 2

const SCAPEGOAT: CardId = 73915051;
const SHEEP_TOKEN: CardId = 73915052;
const PENGUIN_SOLDIER: CardId = 93920745;
const GRACEFUL_CHARITY: CardId = 79571449;
const TOON_ALLIGATOR: CardId = 59383041;
const KAISER_SEA_HORSE: CardId = 17444133;
const SHADOW_SPELL: CardId = 29267084;
const BLACK_LUSTER_RITUAL: CardId = 55761792;
const BLACK_LUSTER_SOLDIER: CardId = 5405694;
const VAMPIRE_GENESIS: CardId = 22056710;
const INFERNAL_FLAME_EMPEROR: CardId = 19847532;

#[test]
fn every_new_starter_deck_card_has_effects() {
    assert_eq!(every_card_has_effects("sdj", &[]), 2);
    assert_eq!(every_card_has_effects("sdp", &[TOON_ALLIGATOR]), 3);
    assert_eq!(every_card_has_effects("ske", &[]), 2);
    assert_eq!(every_card_has_effects("sye", &[BLACK_LUSTER_SOLDIER]), 2);
    assert_eq!(every_card_has_effects("sd2", &[]), 1);
    assert_eq!(every_card_has_effects("sd3", &[]), 1);
}

// ---------------------------------------------------------- Starter Deck: Joey

#[test]
fn scapegoat_summons_four_sheep_and_no_other_monster_that_turn() {
    let mut d = duel(&[SCAPEGOAT, CELTIC]);
    activate(&mut d, SCAPEGOAT, vec![]);
    resolve(&mut d);
    assert_eq!(monsters(&d, 0), vec![SHEEP_TOKEN; 4]);
    assert!(d.players[0].monsters.iter().flatten().all(|m| m.position == Position::FaceUpDefense));
    // Each Sheep knows it's one of Scapegoat's first to fourth (its
    // artwork), whichever zone it landed in.
    let mut from: Vec<_> = d.players[0].monsters.iter().flatten().map(|m| m.token_from).collect();
    from.sort();
    assert_eq!(from, (0..4).map(|n| Some((SCAPEGOAT, n))).collect::<Vec<_>>());
    assert!(!can_summon(&d, CELTIC, vec![]), "no Summon the turn it is used");
    // Sheep can't be Tributed for a Tribute Summon.
    d.players[0].hand.push(SUMMONED_SKULL);
    assert!(!can_summon(&d, SUMMONED_SKULL, vec![2]));
}

#[test]
fn scapegoat_needs_four_free_zones_and_no_summon_yet() {
    let mut d = duel(&[SCAPEGOAT]);
    up(&mut d, 0, 0, CELTIC);
    up(&mut d, 0, 1, CELTIC);
    assert!(!has_activation(&d, hand_ref(&d, 0, SCAPEGOAT)));

    let mut d = duel(&[SCAPEGOAT, CELTIC]);
    summon(&mut d, CELTIC, vec![]);
    settle(&mut d);
    assert!(!has_activation(&d, hand_ref(&d, 0, SCAPEGOAT)));
}

#[test]
fn a_second_scapegoat_cant_chain_to_the_first() {
    // Upstream its "no Summons this turn" is a cost: once one is activated,
    // another can't be, even chained to it with the zones still free.
    let mut d = duel(&[SCAPEGOAT, SCAPEGOAT]);
    activate(&mut d, SCAPEGOAT, vec![]);
    // (With nothing it could chain, player 0 isn't even asked.)
    for _ in 0..20 {
        if idle(&d) {
            break;
        }
        if d.prompt().player == 0 {
            assert!(!has_activation(&d, hand_ref(&d, 0, SCAPEGOAT)), "chained a second Scapegoat");
        }
        d.apply(Action::Pass).unwrap();
    }
    assert_eq!(monsters(&d, 0), vec![SHEEP_TOKEN; 4]);
    assert_eq!(hand(&d, 0).iter().filter(|&&c| c == SCAPEGOAT).count(), 1, "the second stays in the hand");
}

#[test]
fn penguin_soldier_returns_up_to_two_monsters_when_flipped() {
    let mut d = duel(&[]);
    set_monster(&mut d, 0, 0, PENGUIN_SOLDIER);
    up(&mut d, 1, 0, CELTIC);
    up(&mut d, 1, 1, SUMMONED_SKULL);
    d.apply(Action::FlipSummon { zone: 0 }).unwrap();
    settle(&mut d);
    assert!(choosing(&d), "{:?}", d.prompt());
    pick(&mut d, vec![M1(0), M1(1)]);
    resolve(&mut d);
    assert!(monsters(&d, 1).is_empty());
    assert_eq!(hand(&d, 1).iter().filter(|&&c| c == CELTIC || c == SUMMONED_SKULL).count(), 2);
}

// ------------------------------------------------------- Starter Deck: Pegasus

#[test]
fn graceful_charity_draws_three_then_discards_two() {
    let mut d = duel_with(&[GRACEFUL_CHARITY], &[CELTIC, MYSTICAL_ELF, REBD]);
    let before = hand(&d, 0).len() - 1;
    activate(&mut d, GRACEFUL_CHARITY, vec![]);
    settle(&mut d);
    let offered = picks(&d);
    assert_eq!(offered.len(), before + 3, "any card in the hand can go");
    assert_eq!(d.pick_progress(), Some(PickProgress { min: 2, max: 2 }));
    pick(&mut d, offered[..2].to_vec());
    resolve(&mut d);
    assert_eq!(hand(&d, 0).len(), before + 1);
    assert_eq!(grave(&d, 0).len(), 3, "the 2 discards and Graceful Charity");
}

// ------------------------------------------------- Starter Deck: Kaiba Evolution

#[test]
fn kaiser_sea_horse_is_two_tributes_for_a_light_monster() {
    let mut d = duel(&[BEWD, REBD]);
    up(&mut d, 0, 0, KAISER_SEA_HORSE);
    assert!(can_summon(&d, BEWD, vec![0]), "Blue-Eyes is LIGHT");
    assert!(!can_summon(&d, REBD, vec![0]), "Red-Eyes is DARK");
    summon(&mut d, BEWD, vec![0]);
    resolve(&mut d);
    assert_eq!(monsters(&d, 0), vec![BEWD]);
}

#[test]
fn shadow_spell_weakens_and_binds_a_monster_and_goes_with_it() {
    let mut d = duel(&[DARK_HOLE]);
    set_card(&mut d, 0, 0, SHADOW_SPELL);
    up(&mut d, 1, 0, SUMMONED_SKULL);
    activate_at(&mut d, ST0(0), vec![M1(0)]);
    resolve(&mut d);
    assert_eq!(d.atk(M1(0)), 1800);
    // It can't attack or change its position.
    to(&mut d, 2, Phase::Main1);
    assert!(!d.legal_actions().contains(&Action::ChangePosition { zone: 0 }));
    d.apply(Action::NextPhase).unwrap();
    settle(&mut d);
    assert!(!can_attack(&d, 0));
    // Gone with the monster.
    let mut d = duel(&[DARK_HOLE]);
    set_card(&mut d, 0, 0, SHADOW_SPELL);
    up(&mut d, 1, 0, SUMMONED_SKULL);
    activate_at(&mut d, ST0(0), vec![M1(0)]);
    resolve(&mut d);
    activate(&mut d, DARK_HOLE, vec![]);
    resolve(&mut d);
    assert!(spell_traps(&d, 0).is_empty());
    assert!(grave(&d, 0).contains(&SHADOW_SPELL));
}

// -------------------------------------------------- Starter Deck: Yugi Evolution

#[test]
fn black_luster_ritual_summons_black_luster_soldier() {
    let mut d = duel(&[BLACK_LUSTER_RITUAL, BLACK_LUSTER_SOLDIER]);
    assert!(!can_summon(&d, BLACK_LUSTER_SOLDIER, vec![]));
    up(&mut d, 0, 0, REBD);
    up(&mut d, 0, 1, CELTIC);
    let source = hand_ref(&d, 0, BLACK_LUSTER_RITUAL);
    let opts = options(&d, source);
    let soldier = hand_ref(&d, 0, BLACK_LUSTER_SOLDIER);
    assert!(opts.contains(&vec![soldier, M0(0), M0(1)]), "Levels 7 + 4 make 8 or more: {opts:?}");
    assert!(!opts.contains(&vec![soldier, M0(1)]), "Level 4 alone is too little");
    activate_at(&mut d, source, vec![soldier, M0(0), M0(1)]);
    resolve(&mut d);
    assert_eq!(monsters(&d, 0), vec![BLACK_LUSTER_SOLDIER]);
}

// ------------------------------------------------ Structure Deck: Zombie Madness

#[test]
fn vampire_genesis_is_summoned_by_banishing_vampire_lord() {
    let mut d = duel(&[VAMPIRE_GENESIS]);
    assert!(!can_summon(&d, VAMPIRE_GENESIS, vec![]), "not Normal Summoned");
    let src = hand_ref(&d, 0, VAMPIRE_GENESIS);
    assert!(!has_activation(&d, src), "it needs a Vampire Lord");
    up(&mut d, 0, 0, VAMPIRE_LORD);
    let src = hand_ref(&d, 0, VAMPIRE_GENESIS);
    use_at(&mut d, src);
    resolve(&mut d);
    assert_eq!(monsters(&d, 0), vec![VAMPIRE_GENESIS]);
    assert_eq!(banished(&d, 0), vec![VAMPIRE_LORD]);
}

#[test]
fn vampire_genesis_cannot_be_special_summoned_by_other_cards() {
    // Monster Reborn can't revive it (it was never summoned by its procedure
    // either, but even a properly summoned one can't come back).
    let reborn: CardId = 83764718;
    let mut d = duel(&[reborn]);
    d.players[0].graveyard.push(VAMPIRE_GENESIS);
    d.players[0].grave_proper.push(VAMPIRE_GENESIS);
    assert!(!has_activation(&d, hand_ref(&d, 0, reborn)));
}

#[test]
fn vampire_genesis_discards_a_zombie_to_revive_a_lower_level_one() {
    let mut d = duel(&[ARMORED_ZOMBIE, CELTIC]);
    up(&mut d, 0, 0, VAMPIRE_GENESIS);
    d.players[0].graveyard = vec![SKULL_SERVANT, VAMPIRE_LORD];
    let opts = options(&d, M0(0));
    let zombie = hand_ref(&d, 0, ARMORED_ZOMBIE);
    // Only Skull Servant (Level 1) is below Armored Zombie (Level 3).
    assert_eq!(opts, vec![vec![zombie, CardRef::grave(0, 0)]]);
    activate_at(&mut d, M0(0), opts[0].clone());
    resolve(&mut d);
    assert!(monsters(&d, 0).contains(&SKULL_SERVANT));
    assert!(grave(&d, 0).contains(&ARMORED_ZOMBIE));
    assert!(!has_activation(&d, M0(0)), "once per turn");
}

// ------------------------------------------- Structure Deck: Blaze of Destruction

#[test]
fn infernal_flame_emperor_banishes_fire_monsters_to_destroy_spells_and_traps() {
    let mut d = duel(&[INFERNAL_FLAME_EMPEROR]);
    up(&mut d, 0, 0, CELTIC);
    up(&mut d, 0, 1, MYSTICAL_ELF);
    d.players[0].graveyard = vec![CHARCOAL_INPACHI, FLAME_DANCER, CELTIC];
    set_card(&mut d, 1, 0, TRAP_HOLE);
    set_card(&mut d, 1, 1, MST);
    face_up(&mut d, 0, 0, SHADOW_SPELL);
    summon(&mut d, INFERNAL_FLAME_EMPEROR, vec![0, 1]);
    settle(&mut d);
    let src = M0(2);
    let opts = options(&d, src);
    assert!(opts.iter().all(|o| o.iter().all(|r| *r != CardRef::grave(0, 2))), "FIRE monsters only");
    pick(&mut d, vec![CardRef::grave(0, 0), CardRef::grave(0, 1)]);
    settle(&mut d);
    pick(&mut d, vec![ST1(0), ST1(1)]);
    resolve(&mut d);
    assert!(spell_traps(&d, 1).is_empty());
    assert_eq!(spell_traps(&d, 0), vec![SHADOW_SPELL]);
    assert_eq!(banished(&d, 0).len(), 2);
}

#[test]
fn infernal_flame_emperor_banishes_no_more_than_the_spells_and_traps_on_the_field() {
    let mut d = duel(&[INFERNAL_FLAME_EMPEROR]);
    up(&mut d, 0, 0, CELTIC);
    up(&mut d, 0, 1, MYSTICAL_ELF);
    d.players[0].graveyard = vec![CHARCOAL_INPACHI, FLAME_DANCER, CHARCOAL_INPACHI];
    set_card(&mut d, 1, 0, TRAP_HOLE);
    summon(&mut d, INFERNAL_FLAME_EMPEROR, vec![0, 1]);
    settle(&mut d);
    let opts = options(&d, M0(2));
    assert!(!opts.is_empty());
    assert!(opts.iter().all(|o| o.len() == 1), "one Spell/Trap on the field: one FIRE monster");
    // None on the field: it can't be used.
    let mut d = duel(&[INFERNAL_FLAME_EMPEROR]);
    up(&mut d, 0, 0, CELTIC);
    up(&mut d, 0, 1, MYSTICAL_ELF);
    d.players[0].graveyard = vec![CHARCOAL_INPACHI];
    summon(&mut d, INFERNAL_FLAME_EMPEROR, vec![0, 1]);
    settle(&mut d);
    assert!(!choosing(&d));
}

#[test]
fn infernal_flame_emperor_cannot_be_special_summoned() {
    let reborn: CardId = 83764718;
    let mut d = duel(&[reborn]);
    d.players[0].graveyard.push(INFERNAL_FLAME_EMPEROR);
    assert!(!has_activation(&d, hand_ref(&d, 0, reborn)));
}
