//! The promotional cards between Pharaonic Guardian and Controller of
//! Chaos: Volume 31, Duel Monsters 8 and its guides, Limited Edition 5.
use duel_core::action::AttackTarget;
use duel_core::engine::PromptKind;
use duel_core::*;

use crate::common::*;

//CONSTS
const BLUE_EYES_WHITE_DRAGON: CardId = 89631139;
const CANNON_SOLDIER: CardId = 11384280;
const CHOPMAN_THE_DESPERATE_OUTLAW: CardId = 40884383;
const CLONING: CardId = 86871614;
const DARK_HOLE: CardId = 53129443;
const DARK_MAGICIAN: CardId = 36996508;
const DARK_MAGICIAN_GIRL: CardId = 38033121;
const DARK_MAGICIAN_KNIGHT: CardId = 50725996;
const DARK_PALADIN: CardId = 98502113;
const GALE_LIZARD: CardId = 77491079;
const GERNIA: CardId = 77936940;
const GOBLIN_ZOMBIE: CardId = 63665875;
const HANNIBAL_NECROMANCER: CardId = 5640330;
const HEAVY_STORM: CardId = 19613556;
const JUDGMENT_OF_THE_PHARAOH: CardId = 55948544;
const KNIGHTS_TITLE: CardId = 87210505;
const KURIBOH: CardId = 40640057;
const MAGICIANS_VALKYRIA: CardId = 80304126;
const MAGIC_FORMULA: CardId = 67227834;
const MONSTER_REBORN: CardId = 83764718;
const POT_OF_GREED: CardId = 55144522;
const RAIGEKI: CardId = 12580477;
const SAGES_STONE: CardId = 13604200;
const SAKURETSU_ARMOR: CardId = 56120475;
const SATELLITE_CANNON: CardId = 50400231;
const SILENT_DOOM: CardId = 42534368;
const SILVER_FANG: CardId = 90357090;
const SOUL_TAKER: CardId = 81510157;
const SPATIAL_COLLAPSE: CardId = 20644748;
const SUMMONED_SKULL: CardId = 70781052;
const UNITY: CardId = 14731897;
const VICTORY_DRAGON: CardId = 44910027;
const YU_JO_FRIENDSHIP: CardId = 81332143;

const ATK: Position = Position::FaceUpAttack;
const DEF: Position = Position::FaceUpDefense;

fn ignite(d: &mut Duel, source: CardRef, targets: &[CardRef]) {
    let targets = options_at(d, source).into_iter().find(|t| t.ends_with(targets)).expect("it can be used");
    d.apply(Action::Activate { source, targets }).unwrap();
}

#[test]
fn judgment_of_the_pharaoh_has_two_effects() {
    let play = |friend: CardId| {
        let mut d = third_turn(&[]);
        set_trap(&mut d, 0, 1, JUDGMENT_OF_THE_PHARAOH);
        d.players[0].graveyard = vec![friend].into();
        ignite(&mut d, CardRef::spell_trap(0, 1), &[]);
        pass_windows(&mut d);
        assert_eq!(d.players[0].lp, 4000);
        d
    };
    // Unity: their Set Trap can't be used.
    let mut d = play(UNITY);
    set_trap(&mut d, 1, 1, SAKURETSU_ARMOR);
    place(&mut d, 0, 2, SILVER_FANG, ATK);
    to_phase(&mut d, Phase::Battle);
    d.apply(Action::Attack { attacker: 2, target: AttackTarget::Direct }).unwrap();
    assert!(!respond(&mut d, CardRef::spell_trap(1, 1), |_| true));
    // Yu-Jo Friendship: it can.
    let mut d = play(YU_JO_FRIENDSHIP);
    set_trap(&mut d, 1, 1, SAKURETSU_ARMOR);
    place(&mut d, 0, 2, SILVER_FANG, ATK);
    to_phase(&mut d, Phase::Battle);
    d.apply(Action::Attack { attacker: 2, target: AttackTarget::Direct }).unwrap();
    assert!(respond(&mut d, CardRef::spell_trap(1, 1), |_| true));
    // Neither: no activation.
    let mut d = third_turn(&[]);
    set_trap(&mut d, 0, 1, JUDGMENT_OF_THE_PHARAOH);
    assert!(options_at(&d, CardRef::spell_trap(0, 1)).is_empty());
}

#[test]
fn knights_title_brings_the_dark_magician_knight() {
    let mut d = duel(&[KNIGHTS_TITLE, DARK_MAGICIAN_KNIGHT]);
    assert!(options_at(&d, hand_ref(&d, 0, DARK_MAGICIAN_KNIGHT)).is_empty());
    assert!(options_at(&d, hand_ref(&d, 0, KNIGHTS_TITLE)).is_empty());
    place(&mut d, 0, 2, DARK_MAGICIAN, ATK);
    place(&mut d, 1, 2, BLUE_EYES_WHITE_DRAGON, ATK);
    ignite(&mut d, CardRef::hand(0, 0), &[]);
    while matches!(d.prompt().kind, PromptKind::Window { .. } | PromptKind::Pick { .. } | PromptKind::ChoosePosition { .. }) {
        let a = d.legal_actions().into_iter().find(|a| matches!(a, Action::Pick { .. } | Action::ChoosePosition { .. })).unwrap_or(Action::Pass);
        d.apply(a).unwrap();
    }
    let PromptKind::ChooseTargets { source } = d.prompt().kind else { panic!("{:?}", d.prompt()) };
    ignite(&mut d, source, &[CardRef::monster(1, 2)]);
    pass_windows(&mut d);
    assert_eq!(monsters(&d, 0), [DARK_MAGICIAN_KNIGHT]);
    assert!(monsters(&d, 1).is_empty());
    // Never from the GY by another card.
    let mut d = duel(&[MONSTER_REBORN]);
    d.players[0].graveyard = vec![DARK_MAGICIAN_KNIGHT].into();
    assert!(options_at(&d, CardRef::hand(0, 0)).is_empty());
}

#[test]
fn sages_stone_needs_dark_magician_girl() {
    let mut d = duel(&[SAGES_STONE, DARK_MAGICIAN]);
    assert!(options_at(&d, CardRef::hand(0, 0)).is_empty());
    place(&mut d, 0, 2, DARK_MAGICIAN_GIRL, ATK);
    activate(&mut d, SAGES_STONE, vec![]);
    pass_windows(&mut d);
    assert!(monsters(&d, 0).contains(&DARK_MAGICIAN));
}

#[test]
fn satellite_cannon_charges_and_fires() {
    let mut d = duel(&[]);
    place(&mut d, 0, 2, SATELLITE_CANNON, ATK);
    next_turn(&mut d, Phase::Main1);
    assert_eq!(atk(&d, 0, 2), 1000);
    next_turn(&mut d, Phase::Main1);
    assert_eq!(atk(&d, 0, 2), 1000, "its controller's End Phases only");
    place(&mut d, 1, 2, SUMMONED_SKULL, ATK);
    d.players[1].monsters[1] = None;
    to_phase(&mut d, Phase::Battle);
    // Not destroyed by a Level 7 or lower monster.
    attack_monster(&mut d, 2, 2);
    run(&mut d);
    assert_eq!(monster(&d, 0, 2), Some(SATELLITE_CANNON));
    assert_eq!(d.players[0].lp, 6500);
    assert_eq!(atk(&d, 0, 2), 0);
}

#[test]
fn gernia_comes_back() {
    let mut d = duel(&[]);
    place(&mut d, 0, 2, GERNIA, ATK);
    next_turn(&mut d, Phase::Main1);
    d.players[1].hand = vec![RAIGEKI].into();
    d.apply(Action::Activate { source: CardRef::hand(1, 0), targets: vec![] }).unwrap();
    pass_windows(&mut d);
    assert!(in_grave(&d, 0, GERNIA));
    next_turn(&mut d, Phase::Main1);
    assert_eq!(monsters(&d, 0), [GERNIA]);
    // Its own controller's effect: it stays.
    let mut d = duel(&[DARK_HOLE]);
    place(&mut d, 0, 2, GERNIA, ATK);
    activate(&mut d, DARK_HOLE, vec![]);
    pass_windows(&mut d);
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main1);
    assert!(monsters(&d, 0).is_empty());
}

#[test]
fn goblin_zombie_mills_and_searches() {
    let mut d = third_turn(&[]);
    place(&mut d, 0, 2, GOBLIN_ZOMBIE, ATK);
    let deck = d.players[1].deck.len();
    to_phase(&mut d, Phase::Battle);
    d.apply(Action::Attack { attacker: 2, target: AttackTarget::Direct }).unwrap();
    run(&mut d);
    assert_eq!(d.players[1].deck.len(), deck - 1);
    let mut d = duel(&[DARK_HOLE]);
    place(&mut d, 0, 2, GOBLIN_ZOMBIE, ATK);
    d.players[0].deck = vec![SILVER_FANG, CHOPMAN_THE_DESPERATE_OUTLAW].into();
    activate(&mut d, DARK_HOLE, vec![]);
    run(&mut d);
    assert_eq!(d.players[0].hand.to_vec(), [CHOPMAN_THE_DESPERATE_OUTLAW]);
}

#[test]
fn hannibal_necromancer_uses_its_counter() {
    let mut d = duel(&[HANNIBAL_NECROMANCER]);
    place(&mut d, 0, 2, SILVER_FANG, ATK);
    d.apply(Action::NormalSummon { hand_idx: 0, tributes: vec![] }).unwrap();
    run(&mut d);
    let z = zone_of(&d, 0, HANNIBAL_NECROMANCER);
    assert_eq!(d.players[0].monsters[z].as_ref().unwrap().spell_counters, 1);
    assert!(options_at(&d, CardRef::monster(0, z)).is_empty(), "no face-up Trap");
    up(&mut d, 1, 1, SPATIAL_COLLAPSE);
    ignite(&mut d, CardRef::monster(0, z), &[CardRef::spell_trap(1, 1)]);
    pass_windows(&mut d);
    assert!(in_grave(&d, 1, SPATIAL_COLLAPSE));
    up(&mut d, 1, 1, SPATIAL_COLLAPSE);
    assert!(options_at(&d, CardRef::monster(0, z)).is_empty(), "its counter is gone");
}

#[test]
fn dark_paladin_negates_a_spell() {
    let mut d = third_turn(&[POT_OF_GREED]);
    place(&mut d, 1, 2, DARK_PALADIN, ATK);
    d.players[1].hand = vec![SILVER_FANG].into();
    d.players[0].graveyard = vec![BLUE_EYES_WHITE_DRAGON].into();
    assert_eq!(atk(&d, 1, 2), 2900 + 500);
    activate(&mut d, POT_OF_GREED, vec![]);
    assert!(respond(&mut d, CardRef::monster(1, 2), |_| true));
    pass_windows(&mut d);
    assert!(d.players[0].hand.is_empty() && d.players[1].hand.is_empty());
}

#[test]
fn soul_taker_and_magic_formula() {
    let mut d = duel(&[SOUL_TAKER, MAGIC_FORMULA, HEAVY_STORM]);
    place(&mut d, 1, 2, SILVER_FANG, ATK);
    place(&mut d, 0, 2, DARK_MAGICIAN, ATK);
    activate(&mut d, SOUL_TAKER, vec![CardRef::monster(1, 2)]);
    pass_windows(&mut d);
    assert_eq!(d.players[1].lp, 9000);
    activate(&mut d, MAGIC_FORMULA, vec![CardRef::monster(0, 2)]);
    pass_windows(&mut d);
    assert_eq!(atk(&d, 0, 2), 3200);
    activate(&mut d, HEAVY_STORM, vec![]);
    run(&mut d);
    assert_eq!(d.players[0].lp, 9000);
}

#[test]
fn magicians_valkyria_guards_spellcasters() {
    let mut d = third_turn(&[]);
    place(&mut d, 0, 2, BLUE_EYES_WHITE_DRAGON, ATK);
    place(&mut d, 1, 2, MAGICIANS_VALKYRIA, ATK);
    place(&mut d, 1, 1, DARK_MAGICIAN, ATK);
    to_phase(&mut d, Phase::Battle);
    assert_eq!(attack_options(&d, 2), [AttackTarget::Monster(2)]);
    // Two guard each other.
    place(&mut d, 1, 1, MAGICIANS_VALKYRIA, ATK);
    assert!(attack_options(&d, 2).is_empty());
}

#[test]
fn cloning_ties_its_token() {
    let mut d = third_turn(&[SILVER_FANG, SOUL_TAKER, DARK_HOLE]);
    set_trap(&mut d, 1, 1, CLONING);
    d.apply(Action::NormalSummon { hand_idx: 0, tributes: vec![] }).unwrap();
    assert!(respond(&mut d, CardRef::spell_trap(1, 1), |_| true));
    pass_windows(&mut d);
    let token = d.players[1].monsters.iter().position(|m| m.is_some()).expect("the Token");
    assert_eq!(atk(&d, 1, token), 1200);
    // The monster destroyed: the Token as well.
    next_turn(&mut d, Phase::Main1);
    let z = zone_of(&d, 0, SILVER_FANG);
    d.players[1].hand = vec![SOUL_TAKER].into();
    d.apply(Action::Activate { source: CardRef::hand(1, 0), targets: vec![CardRef::monster(0, z)] }).unwrap();
    run(&mut d);
    assert!(monsters(&d, 0).is_empty() && monsters(&d, 1).is_empty());
}

#[test]
fn silent_doom_revives_without_attacks() {
    let mut d = third_turn(&[SILENT_DOOM]);
    d.players[0].graveyard = vec![KURIBOH, SUMMONED_SKULL].into();
    assert_eq!(options_at(&d, CardRef::hand(0, 0)).len(), 1, "Normal Monsters only");
    activate(&mut d, SILENT_DOOM, vec![CardRef::grave(0, 1)]);
    pass_windows(&mut d);
    let z = zone_of(&d, 0, SUMMONED_SKULL);
    assert_eq!(d.players[0].monsters[z].as_ref().unwrap().position, DEF);
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main1);
    d.apply(Action::ChangePosition { zone: z }).unwrap();
    to_phase(&mut d, Phase::Battle);
    assert!(attack_options(&d, z).is_empty());
}

#[test]
fn victory_dragon_wins_the_match() {
    let mut d = third_turn(&[VICTORY_DRAGON]);
    let tribute = |d: &Duel| d.legal_actions().iter().any(|a| matches!(a, Action::NormalSummon { .. }));
    for z in 0..3 {
        place(&mut d, 0, z, SILVER_FANG, ATK);
    }
    assert!(!tribute(&d));
    for z in 0..3 {
        place(&mut d, 0, z, BLUE_EYES_WHITE_DRAGON, ATK);
    }
    assert!(tribute(&d));
    d.players[0].monsters[0] = None;
    d.players[0].monsters[1] = None;
    place(&mut d, 0, 2, VICTORY_DRAGON, ATK);
    d.players[1].lp = 2400;
    to_phase(&mut d, Phase::Battle);
    d.apply(Action::Attack { attacker: 2, target: AttackTarget::Direct }).unwrap();
    run(&mut d);
    assert!(matches!(d.result, Some(DuelResult::Win { winner: 0, .. })));
    let mut d = duel(&[MONSTER_REBORN]);
    d.players[0].graveyard = vec![VICTORY_DRAGON].into();
    assert!(options_at(&d, CardRef::hand(0, 0)).is_empty());
}

#[test]
fn a_clone_stays_when_its_monster_only_leaves() {
    let mut d = third_turn(&[SILVER_FANG]);
    set_trap(&mut d, 1, 1, CLONING);
    d.apply(Action::NormalSummon { hand_idx: 0, tributes: vec![] }).unwrap();
    assert!(respond(&mut d, CardRef::spell_trap(1, 1), |_| true));
    pass_windows(&mut d);
    // Returned to the hand, not destroyed.
    next_turn(&mut d, Phase::Main1);
    place(&mut d, 1, 4, GALE_LIZARD, Position::FaceDownDefense);
    d.apply(Action::FlipSummon { zone: 4 }).unwrap();
    run(&mut d);
    assert!(monsters(&d, 0).is_empty());
    assert_eq!(monsters(&d, 1).len(), 2, "the Token and Gale Lizard");
}

/// As EDOPro has it; the card's text doesn't say so (rule
/// `judgment-of-the-pharaoh`).
#[test]
fn judgment_of_the_pharaoh_negates_their_monsters() {
    let mut d = third_turn(&[]);
    set_trap(&mut d, 0, 1, JUDGMENT_OF_THE_PHARAOH);
    d.players[0].graveyard = vec![YU_JO_FRIENDSHIP].into();
    place(&mut d, 0, 2, CANNON_SOLDIER, ATK);
    place(&mut d, 1, 2, CANNON_SOLDIER, ATK);
    ignite(&mut d, CardRef::spell_trap(0, 1), &[]);
    pass_windows(&mut d);
    assert!(d.negated_at(CardRef::monster(1, 2)));
    assert!(!d.negated_at(CardRef::monster(0, 2)));
    next_turn(&mut d, Phase::Main1);
    assert!(!d.negated_at(CardRef::monster(1, 2)), "this turn only");
    // Chained to Cannon Soldier's effect, itself Tributed for it.
    let burned = |friend: CardId| {
        let mut d = duel(&[]);
        next_turn(&mut d, Phase::Main1);
        set_trap(&mut d, 0, 1, JUDGMENT_OF_THE_PHARAOH);
        d.players[0].graveyard = vec![friend].into();
        place(&mut d, 1, 2, CANNON_SOLDIER, ATK);
        ignite(&mut d, CardRef::monster(1, 2), &[]);
        assert!(respond(&mut d, CardRef::spell_trap(0, 1), |_| true));
        pass_windows(&mut d);
        d.players[0].lp
    };
    assert_eq!(burned(YU_JO_FRIENDSHIP), 4000);
    assert_eq!(burned(UNITY), 3500);
}
