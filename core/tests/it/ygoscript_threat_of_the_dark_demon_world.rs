//! Threat of the Dark Demon World's scripts: the "Archfiend" monsters and
//! "Pandemonium", the "Dark Scorpion"s and the rest of the set.
use duel_core::action::AttackTarget;
use duel_core::engine::PromptKind;
use duel_core::event::Event;
use duel_core::*;

use crate::common::*;

//CONSTS
const AGIDO: CardId = 16135253;
const ALTAR_FOR_TRIBUTE: CardId = 21070956;
const ARCHFIENDS_OATH: CardId = 22796548;
const ARCHFIENDS_ROAR: CardId = 56246017;
const BATTLE_SCARRED: CardId = 94463200;
const BLAST_HELD_BY_A_TRIBUTE: CardId = 89041555;
const BLUE_EYES_WHITE_DRAGON: CardId = 89631139;
const BOOK_OF_MOON: CardId = 14087893;
const CELTIC_GUARDIAN: CardId = 91152256;
const CESTUS_OF_DAGLA: CardId = 28106077;
const CHANGE_OF_HEART: CardId = 4031928;
const CHECKMATE: CardId = 69313735;
const CONTRACT_WITH_THE_ABYSS: CardId = 69035382;
const DARKBISHOP_ARCHFIEND: CardId = 35798491;
const DARK_HOLE: CardId = 53129443;
const DARK_MASTER_ZORC: CardId = 97642679;
const DARK_SCORPION_CHICK_THE_YELLOW: CardId = 61587183;
const DARK_SCORPION_CLIFF_THE_TRAP_REMOVER: CardId = 6967870;
const DARK_SCORPION_COMBINATION: CardId = 20858318;
const DARK_SCORPION_GORG_THE_STRONG: CardId = 48768179;
const DARK_SCORPION_MEANAE_THE_THORN: CardId = 74153887;
const DESROOK_ARCHFIEND: CardId = 72192100;
const DIAN_KETO_THE_CURE_MASTER: CardId = 84257639;
const DICE_RE_ROLL: CardId = 83241722;
const DON_ZALOOG: CardId = 76922029;
const DRAGGED_DOWN_INTO_THE_GRAVE: CardId = 16435215;
const FALLING_DOWN: CardId = 32919136;
const FINAL_COUNTDOWN: CardId = 95308449;
const FROZEN_SOUL: CardId = 57069605;
const GOBLIN_OF_GREED: CardId = 425934;
const GREAT_MAJU_GARZETT: CardId = 47942531;
const HEAVY_STORM: CardId = 19613556;
const INFERNALQUEEN_ARCHFIEND: CardId = 8581705;
const IRON_BLACKSMITH_KOTETSU: CardId = 73431236;
const JUDGMENT_OF_ANUBIS: CardId = 55256016;
const KELBEK: CardId = 54878498;
const KELDO: CardId = 80441106;
const KURIBOH: CardId = 40640057;
const LEGENDARY_FLAME_LORD: CardId = 60258960;
const LEGENDARY_SWORD: CardId = 61854111;
const MEFIST_THE_INFERNAL_GENERAL: CardId = 46820049;
const METALLIZING_PARASITE_LUNATITE: CardId = 7369217;
const MONSTER_REBORN: CardId = 83764718;
const MUDORA: CardId = 82108372;
const MUSTERING_OF_THE_DARK_SCORPIONS: CardId = 68191243;
const MYSTICAL_SPACE_TYPHOON: CardId = 5318639;
const OUTSTANDING_DOG_MARRON: CardId = 11548522;
const PANDEMONIUM: CardId = 94585852;
const PANDEMONIUM_WATCHBEAR: CardId = 75375465;
const POT_OF_GREED: CardId = 55144522;
const PYRO_CLOCK_OF_DESTINY: CardId = 1082946;
const RAIGEKI: CardId = 12580477;
const RAY_OF_HOPE: CardId = 82529174;
const SAKURETSU_ARMOR: CardId = 56120475;
const SASUKE_SAMURAI_2: CardId = 11760174;
const SHADOWKNIGHT_ARCHFIEND: CardId = 9603356;
const SHINING_ANGEL: CardId = 95956346;
const SILVER_FANG: CardId = 90357090;
const SKULL_ARCHFIEND_OF_LIGHTNING: CardId = 61370518;
const SNATCH_STEAL: CardId = 45986603;
const SOUL_EXCHANGE: CardId = 68005187;
const SOUL_TAKER: CardId = 81510157;
const SPELL_REPRODUCTION: CardId = 29228529;
const SPELL_VANISHING: CardId = 29735721;
const SUMMONED_SKULL: CardId = 70781052;
const SWORD_OF_DARK_DESTRUCTION: CardId = 37120512;
const TERRORKING_ARCHFIEND: CardId = 35975813;
const TRIBUTE_TO_THE_DOOMED: CardId = 79759861;
const TSUKUYOMI: CardId = 34853266;
const UNITED_WE_STAND: CardId = 56747793;
const VILEPAWN_ARCHFIEND: CardId = 73219648;
const ZOLGA: CardId = 16268841;

const ATK: Position = Position::FaceUpAttack;
const DEF: Position = Position::FaceUpDefense;
const DOWN: Position = Position::FaceDownDefense;

/// `p` activates the Set card in their zone `z`, with targets ending in
/// `targets`, in the first window that lets them.
fn answer(d: &mut Duel, p: PlayerId, z: usize, targets: &[CardRef]) -> bool {
    respond(d, CardRef::spell_trap(p, z), |t| t.ends_with(targets))
}

/// Player 0 activates the Spell on that target: everything that happened.
fn cast(d: &mut Duel, id: CardId, target: CardRef) -> Vec<Event> {
    let source = hand_ref(d, 0, id);
    let targets = options_at(d, source).into_iter().find(|t| t.ends_with(&[target])).expect("it can be activated");
    let mut ev = d.apply(Action::Activate { source, targets }).unwrap();
    ev.extend(pass_windows(d));
    ev
}

/// Answer the question asked.
fn say(d: &mut Duel, yes: bool) {
    assert!(matches!(d.prompt().kind, PromptKind::Ask { .. }), "{:?}", d.prompt());
    d.apply(Action::Answer { yes }).unwrap();
}

/// Activate the effect of the monster in player 0's zone `z`.
fn ignite(d: &mut Duel, z: usize) {
    let source = CardRef::monster(0, z);
    let targets = options_at(d, source).into_iter().next().expect("it can be used");
    d.apply(Action::Activate { source, targets }).unwrap();
}

#[test]
fn an_archfiend_costs_lp_each_standby_phase() {
    let mut d = duel(&[]);
    place(&mut d, 0, 2, VILEPAWN_ARCHFIEND, ATK);
    next_turn(&mut d, Phase::Main1);
    assert_eq!(d.players[0].lp, 8000, "not in the opponent's");
    next_turn(&mut d, Phase::Main1);
    assert_eq!(d.players[0].lp, 7500);
    d.players[0].lp = 400;
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main1);
    assert_eq!(d.players[0].lp, 400);
    assert!(in_grave(&d, 0, VILEPAWN_ARCHFIEND), "it couldn't be paid");
}

#[test]
fn under_pandemonium_the_upkeep_is_a_choice() {
    let mut d = duel(&[]);
    place(&mut d, 0, 2, TERRORKING_ARCHFIEND, ATK);
    d.players[1].field_zone = Some(duel_core::state::FieldCard::new(PANDEMONIUM, ATK, 0));
    next_turn(&mut d, Phase::End);
    d.apply(Action::EndTurn).unwrap();
    while d.phase != Phase::Standby {
        pass_windows(&mut d);
        d.apply(Action::NextPhase).unwrap();
    }
    say(&mut d, false);
    pass_windows(&mut d);
    assert_eq!(d.players[0].lp, 8000);
    assert_eq!(monster(&d, 0, 2), Some(TERRORKING_ARCHFIEND));
}

#[test]
fn battle_scarred_makes_the_opponent_pay_too() {
    let mut d = duel(&[]);
    place(&mut d, 0, 2, SHADOWKNIGHT_ARCHFIEND, ATK);
    set_trap(&mut d, 0, 1, BATTLE_SCARRED);
    next_turn(&mut d, Phase::Standby);
    let target = CardRef::monster(0, 2);
    d.apply(Action::NextPhase).unwrap();
    d.set_full_chain(0, true);
    d.apply(Action::NextPhase).unwrap();
    assert!(answer(&mut d, 0, 1, &[target]), "{:?}", d.prompt());
    d.set_full_chain(0, false);
    run(&mut d);
    next_turn(&mut d, Phase::Main1);
    assert_eq!([d.players[0].lp, d.players[1].lp], [7100, 7100]);
    // The monster gone, so is the Trap.
    d.players[0].hand = vec![RAIGEKI].into();
    place(&mut d, 0, 0, SILVER_FANG, ATK);
    d.players[0].hand = vec![TRIBUTE_TO_THE_DOOMED, SILVER_FANG].into();
    let source = hand_ref(&d, 0, TRIBUTE_TO_THE_DOOMED);
    let targets = options_at(&d, source).into_iter().find(|t| t.ends_with(&[target])).unwrap();
    d.apply(Action::Activate { source, targets }).unwrap();
    run(&mut d);
    assert!(in_grave(&d, 0, SHADOWKNIGHT_ARCHFIEND));
    assert!(in_grave(&d, 0, BATTLE_SCARRED));
}

#[test]
fn an_archfiend_rolls_against_what_targets_it() {
    let (mut hit, mut missed) = (0, 0);
    for seed in 0..12 {
        let mut d = seeded(&[SOUL_TAKER], seed);
        place(&mut d, 1, 2, SKULL_ARCHFIEND_OF_LIGHTNING, ATK);
        let ev = cast(&mut d, SOUL_TAKER, CardRef::monster(1, 2));
        let roll = ev.iter().find_map(|e| if let Event::DiceRolled { result, .. } = e { Some(*result) } else { None }).expect("a die");
        assert!(in_grave(&d, 0, SOUL_TAKER));
        if [1, 3, 6].contains(&roll) {
            hit += 1;
            assert!(monster(&d, 1, 2).is_some(), "negated");
            assert_eq!(d.players[1].lp, 8000);
        } else {
            missed += 1;
            assert!(monster(&d, 1, 2).is_none());
        }
    }
    assert!(hit > 0 && missed > 0);
    // Its controller's own effects don't roll.
    let mut d = duel(&[SWORD_OF_DARK_DESTRUCTION]);
    place(&mut d, 0, 2, SKULL_ARCHFIEND_OF_LIGHTNING, ATK);
    let ev = cast(&mut d, SWORD_OF_DARK_DESTRUCTION, CardRef::monster(0, 2));
    assert!(!ev.iter().any(|e| matches!(e, Event::DiceRolled { .. })));
}

#[test]
fn darkbishop_rolls_for_every_archfiend() {
    let mut stopped = 0;
    for seed in 0..10 {
        let mut d = seeded(&[SOUL_TAKER], seed);
        place(&mut d, 1, 2, VILEPAWN_ARCHFIEND, ATK);
        place(&mut d, 1, 0, DARKBISHOP_ARCHFIEND, ATK);
        let ev = cast(&mut d, SOUL_TAKER, CardRef::monster(1, 2));
        let rolls = ev.iter().filter(|e| matches!(e, Event::DiceRolled { .. })).count();
        assert!((1..=2).contains(&rolls), "{rolls}");
        stopped += usize::from(monster(&d, 1, 2).is_some());
    }
    assert!((1..10).contains(&stopped));
}

#[test]
fn dice_re_roll_rolls_the_archfiends_die_again() {
    let mut again = 0;
    for seed in 0..6 {
        let mut d = seeded(&[SOUL_TAKER], seed);
        next_turn(&mut d, Phase::Main1);
        next_turn(&mut d, Phase::Main1);
        d.players[0].hand = vec![SOUL_TAKER].into();
        set_trap(&mut d, 0, 1, DICE_RE_ROLL);
        place(&mut d, 1, 2, SKULL_ARCHFIEND_OF_LIGHTNING, ATK);
        d.apply(Action::Activate { source: CardRef::spell_trap(0, 1), targets: vec![] }).unwrap();
        pass_windows(&mut d);
        activate(&mut d, SOUL_TAKER, vec![CardRef::monster(1, 2)]);
        while matches!(d.prompt().kind, PromptKind::Window { .. }) {
            d.apply(Action::Pass).unwrap();
        }
        assert_eq!(d.prompt().player, 0);
        assert!(matches!(d.prompt().kind, PromptKind::Ask { .. }));
        let ev = d.apply(Action::Answer { yes: true }).unwrap();
        assert_eq!(ev.iter().filter(|e| matches!(e, Event::DiceRolled { .. })).count(), 1);
        again += 1;
        // Once only: it isn't asked again.
        assert!(!matches!(d.prompt().kind, PromptKind::Ask { .. }));
        pass_windows(&mut d);
        assert!(in_grave(&d, 0, SOUL_TAKER));
    }
    assert_eq!(again, 6);
}

#[test]
fn dice_re_roll_works_on_an_effects_own_die() {
    let mut d = third_turn(&[]);
    set_trap(&mut d, 0, 1, DICE_RE_ROLL);
    place(&mut d, 0, 2, DARK_MASTER_ZORC, ATK);
    place(&mut d, 1, 2, SILVER_FANG, ATK);
    d.apply(Action::Activate { source: CardRef::spell_trap(0, 1), targets: vec![] }).unwrap();
    pass_windows(&mut d);
    ignite(&mut d, 2);
    while matches!(d.prompt().kind, PromptKind::Window { .. }) {
        d.apply(Action::Pass).unwrap();
    }
    say(&mut d, true);
    pass_windows(&mut d);
    // Any result destroys one side or the other here.
    assert!(monster(&d, 1, 2).is_none() != monster(&d, 0, 2).is_none());
}

#[test]
fn terrorking_needs_an_archfiend_to_be_summoned() {
    let mut d = duel(&[TERRORKING_ARCHFIEND]);
    let summons = |d: &Duel| d.legal_actions().iter().filter(|a| matches!(a, Action::NormalSummon { .. })).count();
    let sets = |d: &Duel| d.legal_actions().iter().filter(|a| matches!(a, Action::SetMonster { .. })).count();
    assert_eq!((summons(&d), sets(&d)), (0, 1));
    place(&mut d, 0, 2, VILEPAWN_ARCHFIEND, DOWN);
    assert_eq!(summons(&d), 0, "a face-up one");
    place(&mut d, 0, 2, VILEPAWN_ARCHFIEND, ATK);
    assert_eq!(summons(&d), 1);
    // Flip Summoned: as well.
    let mut d = third_turn(&[]);
    place(&mut d, 0, 2, TERRORKING_ARCHFIEND, DOWN);
    let flips = |d: &Duel| d.legal_actions().iter().any(|a| matches!(a, Action::FlipSummon { .. }));
    assert!(!flips(&d));
    place(&mut d, 0, 1, VILEPAWN_ARCHFIEND, ATK);
    assert!(flips(&d));
}

#[test]
fn desrook_brings_terrorking_back() {
    // Destroyed by an effect.
    let mut d = duel(&[RAIGEKI]);
    place(&mut d, 1, 2, TERRORKING_ARCHFIEND, ATK);
    d.players[1].hand = vec![DESROOK_ARCHFIEND].into();
    activate(&mut d, RAIGEKI, vec![]);
    assert!(respond(&mut d, CardRef::hand(1, 0), |_| true), "{:?}", d.prompt());
    pass_windows(&mut d);
    assert_eq!(monsters(&d, 1), [TERRORKING_ARCHFIEND]);
    assert!(in_grave(&d, 1, DESROOK_ARCHFIEND));
    // By battle.
    let mut d = third_turn(&[]);
    place(&mut d, 0, 2, BLUE_EYES_WHITE_DRAGON, ATK);
    place(&mut d, 1, 2, TERRORKING_ARCHFIEND, ATK);
    d.players[1].hand = vec![DESROOK_ARCHFIEND].into();
    to_phase(&mut d, Phase::Battle);
    attack_monster(&mut d, 2, 2);
    assert!(respond(&mut d, CardRef::hand(1, 0), |_| true), "{:?}", d.prompt());
    pass_windows(&mut d);
    assert_eq!(monsters(&d, 1), [TERRORKING_ARCHFIEND]);
    // Not for another monster.
    let mut d = duel(&[RAIGEKI]);
    place(&mut d, 1, 2, SILVER_FANG, ATK);
    d.players[1].hand = vec![DESROOK_ARCHFIEND].into();
    activate(&mut d, RAIGEKI, vec![]);
    assert!(!respond(&mut d, CardRef::hand(1, 0), |_| true));
}

#[test]
fn pandemonium_searches_a_lower_level_archfiend() {
    let mut d = duel(&[RAIGEKI]);
    place(&mut d, 1, 2, TERRORKING_ARCHFIEND, ATK);
    place(&mut d, 1, 1, VILEPAWN_ARCHFIEND, ATK);
    d.players[0].field_zone = Some(duel_core::state::FieldCard::new(PANDEMONIUM, ATK, 0));
    d.players[1].deck = vec![SILVER_FANG, DESROOK_ARCHFIEND, SKULL_ARCHFIEND_OF_LIGHTNING].into();
    activate(&mut d, RAIGEKI, vec![]);
    while matches!(d.prompt().kind, PromptKind::Window { .. }) {
        d.apply(Action::Pass).unwrap();
    }
    assert_eq!(d.prompt().player, 1, "its monsters' player uses it");
    assert!(use_trigger(&mut d));
    assert_eq!(d.players[1].hand.to_vec(), [DESROOK_ARCHFIEND]);
    assert!(!use_trigger(&mut d), "once for those destroyed together");
    // Not by battle.
    let mut d = third_turn(&[]);
    place(&mut d, 0, 2, BLUE_EYES_WHITE_DRAGON, ATK);
    place(&mut d, 1, 2, TERRORKING_ARCHFIEND, ATK);
    d.players[0].field_zone = Some(duel_core::state::FieldCard::new(PANDEMONIUM, ATK, 0));
    d.players[1].deck = vec![SILVER_FANG, DESROOK_ARCHFIEND].into();
    d.players[1].hand.clear();
    to_phase(&mut d, Phase::Battle);
    attack_monster(&mut d, 2, 2);
    run(&mut d);
    assert!(d.players[1].hand.is_empty());
}

#[test]
fn pandemonium_watchbear_keeps_pandemonium() {
    let mut d = duel(&[MYSTICAL_SPACE_TYPHOON]);
    d.players[1].field_zone = Some(duel_core::state::FieldCard::new(PANDEMONIUM, ATK, 0));
    place(&mut d, 1, 2, PANDEMONIUM_WATCHBEAR, ATK);
    activate(&mut d, MYSTICAL_SPACE_TYPHOON, vec![CardRef::field_zone(1)]);
    pass_windows(&mut d);
    assert!(d.players[1].field_zone.is_some());
    // The same without it, face-up.
    let mut d = duel(&[MYSTICAL_SPACE_TYPHOON]);
    d.players[1].field_zone = Some(duel_core::state::FieldCard::new(PANDEMONIUM, ATK, 0));
    place(&mut d, 1, 2, PANDEMONIUM_WATCHBEAR, DOWN);
    activate(&mut d, MYSTICAL_SPACE_TYPHOON, vec![CardRef::field_zone(1)]);
    pass_windows(&mut d);
    assert!(d.players[1].field_zone.is_none());
}

#[test]
fn sasuke_samurai_2_stops_spells_and_traps() {
    let mut d = third_turn(&[POT_OF_GREED]);
    place(&mut d, 0, 2, SASUKE_SAMURAI_2, ATK);
    set_trap(&mut d, 1, 1, SAKURETSU_ARMOR);
    ignite(&mut d, 2);
    pass_windows(&mut d);
    assert_eq!(d.players[0].lp, 7200);
    let pot = hand_ref(&d, 0, POT_OF_GREED);
    assert!(options_at(&d, pot).is_empty());
    assert!(d.legal_actions().iter().any(|a| matches!(a, Action::SetSpellTrap { .. })), "Set still");
    to_phase(&mut d, Phase::Battle);
    d.apply(Action::Attack { attacker: 2, target: AttackTarget::Direct }).unwrap();
    assert!(!answer(&mut d, 1, 1, &[]));
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main1);
    let pot = hand_ref(&d, 0, POT_OF_GREED);
    assert!(!options_at(&d, pot).is_empty(), "this turn only");
}

#[test]
fn gorg_and_meanae_offer_two_effects() {
    let hit = |id: CardId, index: u8| {
        let mut d = third_turn(&[]);
        d.players[1].hand.clear();
        place(&mut d, 0, 2, id, ATK);
        d.players[0].deck = vec![SILVER_FANG, DON_ZALOOG, DARK_SCORPION_CHICK_THE_YELLOW].into();
        d.players[0].graveyard = vec![DARK_SCORPION_CLIFF_THE_TRAP_REMOVER].into();
        place(&mut d, 1, 2, KURIBOH, ATK);
        place(&mut d, 1, 3, BLUE_EYES_WHITE_DRAGON, ATK);
        to_phase(&mut d, Phase::Battle);
        attack_monster(&mut d, 2, 2);
        while matches!(d.prompt().kind, PromptKind::Window { .. }) {
            d.apply(Action::Pass).unwrap();
        }
        let PromptKind::ChooseTargets { source } = d.prompt().kind else { panic!("{:?}", d.prompt()) };
        let targets = options_at(&d, source).into_iter().next().unwrap();
        d.apply(Action::Activate { source, targets }).unwrap();
        let n = d.legal_actions().iter().filter(|a| matches!(a, Action::Declare { .. })).count();
        if n > usize::from(index) {
            d.apply(Action::Declare { index }).unwrap();
        }
        if id == DARK_SCORPION_GORG_THE_STRONG && index == 0 {
            assert!(matches!(d.prompt().kind, PromptKind::Pick { .. }), "its target");
            d.apply(Action::Pick { card: CardRef::monster(1, 3) }).unwrap();
        }
        run(&mut d);
        d
    };
    let d = hit(DARK_SCORPION_GORG_THE_STRONG, 0);
    assert_eq!(d.players[1].deck.iter().last(), Some(&BLUE_EYES_WHITE_DRAGON));
    let d = hit(DARK_SCORPION_GORG_THE_STRONG, 1);
    assert_eq!(d.players[1].graveyard.len(), 2, "Kuriboh and the top card");
    let d = hit(DARK_SCORPION_MEANAE_THE_THORN, 0);
    assert_eq!(d.players[0].hand.to_vec(), [DARK_SCORPION_CHICK_THE_YELLOW]);
    let d = hit(DARK_SCORPION_MEANAE_THE_THORN, 1);
    assert_eq!(d.players[0].hand.to_vec(), [DARK_SCORPION_CLIFF_THE_TRAP_REMOVER]);
}

#[test]
fn marron_goes_back_to_the_deck() {
    let mut d = duel(&[RAIGEKI]);
    place(&mut d, 1, 2, OUTSTANDING_DOG_MARRON, ATK);
    let before = d.players[1].deck.len();
    activate(&mut d, RAIGEKI, vec![]);
    run(&mut d);
    assert_eq!(d.players[1].deck.len(), before + 1);
    assert!(d.players[1].graveyard.is_empty());
}

#[test]
fn great_maju_garzett_doubles_its_tribute() {
    let mut d = duel(&[GREAT_MAJU_GARZETT]);
    place(&mut d, 0, 2, SKULL_ARCHFIEND_OF_LIGHTNING, DOWN);
    d.apply(Action::NormalSummon { hand_idx: 0, tributes: vec![2] }).unwrap();
    pass_windows(&mut d);
    let z = zone_of(&d, 0, GREAT_MAJU_GARZETT);
    assert_eq!(atk(&d, 0, z), 5000);
    // Special Summoned: 0.
    let mut d = duel(&[MONSTER_REBORN]);
    d.players[0].graveyard = vec![GREAT_MAJU_GARZETT].into();
    activate(&mut d, MONSTER_REBORN, vec![CardRef::grave(0, 0)]);
    pass_windows(&mut d);
    let z = zone_of(&d, 0, GREAT_MAJU_GARZETT);
    assert_eq!(atk(&d, 0, z), 0);
}

#[test]
fn goblin_of_greed_stops_discard_costs() {
    let mut d = duel(&[TRIBUTE_TO_THE_DOOMED, SILVER_FANG, SPELL_REPRODUCTION, RAIGEKI, RAIGEKI]);
    d.players[0].graveyard = vec![RAIGEKI].into();
    place(&mut d, 1, 2, GOBLIN_OF_GREED, ATK);
    let (tribute, spell) = (hand_ref(&d, 0, TRIBUTE_TO_THE_DOOMED), hand_ref(&d, 0, SPELL_REPRODUCTION));
    assert!(options_at(&d, tribute).is_empty());
    assert!(!options_at(&d, spell).is_empty(), "sent to the GY, not discarded");
    place(&mut d, 1, 2, GOBLIN_OF_GREED, DOWN);
    assert!(!options_at(&d, tribute).is_empty());
}

#[test]
fn lunatite_shields_from_the_opponents_spells() {
    let mut d = duel(&[METALLIZING_PARASITE_LUNATITE]);
    place(&mut d, 0, 2, SILVER_FANG, ATK);
    place(&mut d, 0, 1, METALLIZING_PARASITE_LUNATITE, ATK);
    d.apply(Action::Activate { source: CardRef::monster(0, 1), targets: vec![CardRef::monster(0, 2)] }).unwrap();
    pass_windows(&mut d);
    assert!(monster(&d, 0, 1).is_none());
    place(&mut d, 0, 3, CELTIC_GUARDIAN, ATK);
    next_turn(&mut d, Phase::Main1);
    d.players[1].hand = vec![RAIGEKI].into();
    d.apply(Action::Activate { source: CardRef::hand(1, 0), targets: vec![] }).unwrap();
    pass_windows(&mut d);
    assert_eq!(monsters(&d, 0), [SILVER_FANG], "Celtic Guardian is destroyed");
    // Its controller's own still work.
    next_turn(&mut d, Phase::Main1);
    d.players[0].hand = vec![SWORD_OF_DARK_DESTRUCTION, UNITED_WE_STAND].into();
    activate(&mut d, UNITED_WE_STAND, vec![CardRef::monster(0, 2)]);
    pass_windows(&mut d);
    assert_eq!(atk(&d, 0, 2), 1200 + 800);
}

#[test]
fn tsukuyomi_sets_a_monster_and_goes_back() {
    let mut d = duel(&[TSUKUYOMI]);
    place(&mut d, 1, 2, BLUE_EYES_WHITE_DRAGON, ATK);
    d.apply(Action::NormalSummon { hand_idx: 0, tributes: vec![] }).unwrap();
    while matches!(d.prompt().kind, PromptKind::Window { .. }) {
        d.apply(Action::Pass).unwrap();
    }
    let PromptKind::ChooseTargets { source } = d.prompt().kind else { panic!() };
    assert_eq!(options_at(&d, source).len(), 2, "itself too");
    d.apply(Action::Activate { source, targets: vec![CardRef::monster(1, 2)] }).unwrap();
    pass_windows(&mut d);
    assert_eq!(d.players[1].monsters[2].as_ref().unwrap().position, DOWN);
    to_phase(&mut d, Phase::End);
    assert_eq!(d.players[0].hand.to_vec(), [TSUKUYOMI]);
}

#[test]
fn the_earth_fairies() {
    // Mudora counts the Fairies in the GY; Zolga pays for its Tribute.
    let mut d = duel(&[MUDORA, BLUE_EYES_WHITE_DRAGON, SUMMONED_SKULL]);
    place(&mut d, 0, 2, ZOLGA, ATK);
    place(&mut d, 0, 1, MUDORA, ATK);
    assert_eq!(atk(&d, 0, 1), 1500);
    let skull = hand_ref(&d, 0, SUMMONED_SKULL);
    d.apply(Action::NormalSummon { hand_idx: skull.idx, tributes: vec![2] }).unwrap();
    run(&mut d);
    assert_eq!(atk(&d, 0, 1), 1700);
    assert_eq!(d.players[0].lp, 10000);
    // Kelbek sends back its attacker.
    let mut d = third_turn(&[]);
    place(&mut d, 0, 2, SILVER_FANG, ATK);
    place(&mut d, 1, 2, KELBEK, DEF);
    to_phase(&mut d, Phase::Battle);
    attack_monster(&mut d, 2, 2);
    run(&mut d);
    assert_eq!(d.players[0].hand.to_vec(), [SILVER_FANG]);
    assert_eq!(monster(&d, 1, 2), Some(KELBEK));
    // Keldo shuffles 2 cards back.
    let mut d = third_turn(&[]);
    place(&mut d, 0, 2, BLUE_EYES_WHITE_DRAGON, ATK);
    place(&mut d, 1, 2, KELDO, ATK);
    d.players[0].graveyard = vec![RAIGEKI, SILVER_FANG].into();
    to_phase(&mut d, Phase::Battle);
    attack_monster(&mut d, 2, 2);
    run(&mut d);
    assert!(d.players[0].graveyard.is_empty());
}

#[test]
fn agido_rolls_for_a_fairy() {
    let mut back = 0;
    for seed in 0..12 {
        let mut d = seeded(&[], seed);
        next_turn(&mut d, Phase::Main1);
        next_turn(&mut d, Phase::Main1);
        place(&mut d, 0, 2, BLUE_EYES_WHITE_DRAGON, ATK);
        place(&mut d, 1, 2, AGIDO, ATK);
        // Mudora is Level 4, Shining Angel too.
        d.players[1].graveyard = vec![MUDORA].into();
        to_phase(&mut d, Phase::Battle);
        attack_monster(&mut d, 2, 2);
        let ev = run(&mut d);
        let roll = ev.iter().find_map(|e| if let Event::DiceRolled { result, .. } = e { Some(*result) } else { None }).expect("a die");
        assert_eq!(monsters(&d, 1).contains(&MUDORA) || monsters(&d, 1).contains(&AGIDO), roll == 4, "rolled {roll}");
        back += usize::from(roll == 4);
    }
    assert!(back > 0);
}

#[test]
fn legendary_flame_lord_counts_spells() {
    let mut d = duel(&[POT_OF_GREED, POT_OF_GREED, DIAN_KETO_THE_CURE_MASTER, POT_OF_GREED]);
    place(&mut d, 0, 2, LEGENDARY_FLAME_LORD, ATK);
    place(&mut d, 0, 1, SILVER_FANG, ATK);
    place(&mut d, 1, 2, SILVER_FANG, ATK);
    for n in 1..=3 {
        assert!(options_at(&d, CardRef::monster(0, 2)).is_empty(), "{n}");
        let id = if n == 3 { DIAN_KETO_THE_CURE_MASTER } else { POT_OF_GREED };
        activate(&mut d, id, vec![]);
        pass_windows(&mut d);
        assert_eq!(d.players[0].monsters[2].as_ref().unwrap().spell_counters, n);
    }
    ignite(&mut d, 2);
    pass_windows(&mut d);
    assert_eq!(monsters(&d, 0), [LEGENDARY_FLAME_LORD]);
    assert!(monsters(&d, 1).is_empty());
    assert_eq!(d.players[0].monsters[2].as_ref().unwrap().spell_counters, 0);
}

#[test]
fn contract_with_the_abyss_takes_exact_levels() {
    // Silver Fang (3) and Kuriboh (1): Black Luster Soldier isn't DARK;
    // Dark Master - Zorc is DARK, Level 8.
    let mut d = duel(&[CONTRACT_WITH_THE_ABYSS, DARK_MASTER_ZORC, BLUE_EYES_WHITE_DRAGON, SUMMONED_SKULL]);
    let spell = hand_ref(&d, 0, CONTRACT_WITH_THE_ABYSS);
    assert!(!options_at(&d, spell).is_empty());
    activate(&mut d, CONTRACT_WITH_THE_ABYSS, vec![]);
    while matches!(d.prompt().kind, PromptKind::Window { .. }) {
        d.apply(Action::Pass).unwrap();
    }
    // The Ritual Monster, then the Tribute: only Blue-Eyes makes 8.
    let zorc = hand_ref(&d, 0, DARK_MASTER_ZORC);
    d.apply(Action::Pick { card: zorc }).unwrap();
    let blue = hand_ref(&d, 0, BLUE_EYES_WHITE_DRAGON);
    assert_eq!(d.legal_actions(), [Action::Pick { card: blue }]);
    d.apply(Action::Pick { card: blue }).unwrap();
    d.apply(Action::Pass).unwrap();
    pass_windows(&mut d);
    assert_eq!(monsters(&d, 0), [DARK_MASTER_ZORC]);
    // Not with more than the Level.
    let d = duel(&[CONTRACT_WITH_THE_ABYSS, DARK_MASTER_ZORC, SUMMONED_SKULL, SILVER_FANG]);
    assert!(options_at(&d, hand_ref(&d, 0, CONTRACT_WITH_THE_ABYSS)).is_empty());
}

#[test]
fn dragged_down_into_the_grave() {
    let mut d = duel(&[DRAGGED_DOWN_INTO_THE_GRAVE, SILVER_FANG]);
    d.players[1].hand = vec![RAIGEKI, KURIBOH].into();
    activate(&mut d, DRAGGED_DOWN_INTO_THE_GRAVE, vec![]);
    while matches!(d.prompt().kind, PromptKind::Window { .. }) {
        d.apply(Action::Pass).unwrap();
    }
    assert_eq!(d.prompt().player, 0, "the turn player first");
    let raigeki = hand_ref(&d, 1, RAIGEKI);
    d.apply(Action::Pick { card: raigeki }).unwrap();
    assert_eq!(d.prompt().player, 1);
    pass_windows(&mut d);
    assert!(in_grave(&d, 1, RAIGEKI) && in_grave(&d, 0, SILVER_FANG));
    assert_eq!([d.players[0].hand.len(), d.players[1].hand.len()], [1, 2]);
}

#[test]
fn falling_down_needs_an_archfiend() {
    let mut d = duel(&[FALLING_DOWN]);
    place(&mut d, 1, 2, SILVER_FANG, ATK);
    place(&mut d, 0, 2, VILEPAWN_ARCHFIEND, ATK);
    activate(&mut d, FALLING_DOWN, vec![CardRef::monster(1, 2)]);
    pass_windows(&mut d);
    assert!(monsters(&d, 0).contains(&SILVER_FANG));
    next_turn(&mut d, Phase::Main1);
    assert_eq!(d.players[0].lp, 7200, "800 in the opponent's Standby Phase");
    d.players[1].hand = vec![SOUL_TAKER, RAIGEKI].into();
    d.apply(Action::Activate { source: CardRef::hand(1, 1), targets: vec![] }).unwrap();
    pass_windows(&mut d);
    assert!(in_grave(&d, 0, FALLING_DOWN));
    // Without one, it is gone as it resolves.
    let mut d = duel(&[FALLING_DOWN]);
    place(&mut d, 1, 2, SILVER_FANG, ATK);
    activate(&mut d, FALLING_DOWN, vec![CardRef::monster(1, 2)]);
    pass_windows(&mut d);
    assert_eq!(monsters(&d, 1), [SILVER_FANG]);
    assert!(in_grave(&d, 0, FALLING_DOWN));
}

#[test]
fn checkmate_and_cestus() {
    let mut d = third_turn(&[CHECKMATE]);
    place(&mut d, 0, 2, TERRORKING_ARCHFIEND, ATK);
    place(&mut d, 1, 2, SILVER_FANG, ATK);
    assert!(options_at(&d, hand_ref(&d, 0, CHECKMATE)).is_empty(), "the Terrorking itself isn't Tributed");
    place(&mut d, 0, 1, VILEPAWN_ARCHFIEND, ATK);
    activate(&mut d, CHECKMATE, vec![CardRef::monster(0, 2)]);
    pass_windows(&mut d);
    to_phase(&mut d, Phase::Battle);
    assert!(attack_options(&d, 2).contains(&AttackTarget::Direct));
    let mut d = third_turn(&[CESTUS_OF_DAGLA]);
    d.players[1].hand.clear();
    place(&mut d, 0, 2, MUDORA, ATK);
    activate(&mut d, CESTUS_OF_DAGLA, vec![CardRef::monster(0, 2)]);
    pass_windows(&mut d);
    to_phase(&mut d, Phase::Battle);
    d.apply(Action::Attack { attacker: 2, target: AttackTarget::Direct }).unwrap();
    run(&mut d);
    assert_eq!([d.players[0].lp, d.players[1].lp], [10000, 6000]);
}

#[test]
fn final_countdown_wins_after_twenty_turns() {
    let mut d = duel(&[FINAL_COUNTDOWN]);
    activate(&mut d, FINAL_COUNTDOWN, vec![]);
    pass_windows(&mut d);
    assert_eq!(d.players[0].lp, 6000);
    assert_eq!(d.countdowns(), [(0, 1, 20)]);
    while d.turn < 20 {
        d.players[d.turn_player].hand.clear();
        next_turn(&mut d, Phase::Main1);
    }
    assert_eq!(d.countdowns(), [(0, 20, 20)]);
    assert!(d.result.is_none());
    d.players[d.turn_player].hand.clear();
    to_phase(&mut d, Phase::End);
    d.apply(Action::EndTurn).unwrap();
    assert_eq!(d.result, Some(DuelResult::Win { winner: 0, reason: WinReason::FinalCountdown }));
}

#[test]
fn pyro_clock_advances_the_countdown() {
    let mut d = third_turn(&[FINAL_COUNTDOWN]);
    activate(&mut d, FINAL_COUNTDOWN, vec![]);
    pass_windows(&mut d);
    set_trap(&mut d, 0, 1, PYRO_CLOCK_OF_DESTINY);
    let source = CardRef::spell_trap(0, 1);
    let targets = options_at(&d, source).into_iter().next().expect("it counts turns");
    d.apply(Action::Activate { source, targets }).unwrap();
    pass_windows(&mut d);
    assert_eq!(d.countdowns(), [(0, 2, 20)]);
}

#[test]
fn mustering_takes_different_names() {
    let mut d = duel(&[
        MUSTERING_OF_THE_DARK_SCORPIONS,
        DARK_SCORPION_CHICK_THE_YELLOW,
        DARK_SCORPION_CHICK_THE_YELLOW,
        DARK_SCORPION_GORG_THE_STRONG,
    ]);
    place(&mut d, 0, 2, DON_ZALOOG, ATK);
    activate(&mut d, MUSTERING_OF_THE_DARK_SCORPIONS, vec![]);
    while matches!(d.prompt().kind, PromptKind::Window { .. }) {
        d.apply(Action::Pass).unwrap();
    }
    let chick = hand_ref(&d, 0, DARK_SCORPION_CHICK_THE_YELLOW);
    d.apply(Action::Pick { card: chick }).unwrap();
    let gorg = hand_ref(&d, 0, DARK_SCORPION_GORG_THE_STRONG);
    assert_eq!(d.pick_options(), [gorg], "not the other Chick");
    d.apply(Action::Pick { card: gorg }).unwrap();
    pass_windows(&mut d);
    assert_eq!(monsters(&d, 0).len(), 3);
}

#[test]
fn dark_scorpion_combination_deals_400_each() {
    let mut d = third_turn(&[]);
    let five = [DON_ZALOOG, DARK_SCORPION_CLIFF_THE_TRAP_REMOVER, DARK_SCORPION_CHICK_THE_YELLOW, DARK_SCORPION_GORG_THE_STRONG, DARK_SCORPION_MEANAE_THE_THORN];
    for (z, id) in five.into_iter().enumerate() {
        place(&mut d, 0, z, id, ATK);
    }
    place(&mut d, 1, 2, BLUE_EYES_WHITE_DRAGON, ATK);
    set_trap(&mut d, 0, 1, DARK_SCORPION_COMBINATION);
    d.apply(Action::Activate { source: CardRef::spell_trap(0, 1), targets: vec![] }).unwrap();
    pass_windows(&mut d);
    to_phase(&mut d, Phase::Battle);
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Direct }).unwrap();
    pass_windows(&mut d);
    assert_eq!(d.players[1].lp, 7600);
}

#[test]
fn archfiends_roar_monster_cant_be_tributed() {
    let mut d = third_turn(&[SUMMONED_SKULL]);
    d.players[0].graveyard = vec![DESROOK_ARCHFIEND].into();
    set_trap(&mut d, 0, 1, ARCHFIENDS_ROAR);
    d.apply(Action::Activate { source: CardRef::spell_trap(0, 1), targets: vec![CardRef::grave(0, 0)] }).unwrap();
    pass_windows(&mut d);
    assert_eq!(d.players[0].lp, 7500);
    assert_eq!(monsters(&d, 0), [DESROOK_ARCHFIEND]);
    assert!(!d.legal_actions().iter().any(|a| matches!(a, Action::NormalSummon { .. } | Action::SetMonster { .. })));
    to_phase(&mut d, Phase::End);
    assert!(monsters(&d, 0).is_empty(), "destroyed in the End Phase");
}

#[test]
fn altar_for_tribute_and_frozen_soul() {
    let mut d = third_turn(&[]);
    place(&mut d, 0, 2, BLUE_EYES_WHITE_DRAGON, DOWN);
    set_trap(&mut d, 0, 1, ALTAR_FOR_TRIBUTE);
    d.apply(Action::Activate { source: CardRef::spell_trap(0, 1), targets: vec![CardRef::monster(0, 2)] }).unwrap();
    pass_windows(&mut d);
    assert_eq!(d.players[0].lp, 11000);
    let mut d = third_turn(&[]);
    set_trap(&mut d, 0, 1, FROZEN_SOUL);
    assert!(options_at(&d, CardRef::spell_trap(0, 1)).is_empty());
    d.players[0].lp = 6000;
    d.apply(Action::Activate { source: CardRef::spell_trap(0, 1), targets: vec![] }).unwrap();
    pass_windows(&mut d);
    next_turn(&mut d, Phase::Main1);
    d.apply(Action::NextPhase).unwrap();
    pass_windows(&mut d);
    assert_eq!(d.phase, Phase::Main2, "their Battle Phase is skipped");
}

/// Player 0 activates the Spell; player 1 answers with the Set Trap.
fn countered(trap: CardId, spell: CardId, their_hand: &[CardId], setup: impl Fn(&mut Duel)) -> Duel {
    let mut d = third_turn(&[spell]);
    d.players[1].hand = their_hand.to_vec().into();
    set_trap(&mut d, 1, 1, trap);
    setup(&mut d);
    let source = hand_ref(&d, 0, spell);
    let targets = options_at(&d, source).into_iter().next().unwrap();
    d.apply(Action::Activate { source, targets }).unwrap();
    assert!(answer(&mut d, 1, 1, &[]), "{:?}", d.prompt());
    d
}

#[test]
fn spell_vanishing_takes_every_copy() {
    let mut d = countered(SPELL_VANISHING, RAIGEKI, &[SILVER_FANG, SILVER_FANG], |d| {
        d.players[0].hand = vec![RAIGEKI, RAIGEKI].into();
        d.players[0].deck = vec![SILVER_FANG, RAIGEKI, SILVER_FANG].into();
        place(d, 1, 2, SILVER_FANG, ATK);
    });
    pass_windows(&mut d);
    assert_eq!(d.players[0].graveyard.iter().filter(|&&c| c == RAIGEKI).count(), 3);
    assert!(d.players[0].hand.is_empty());
    assert_eq!(d.players[0].deck.len(), 2);
}

#[test]
fn judgment_of_anubis_burns() {
    let mut d = countered(JUDGMENT_OF_ANUBIS, HEAVY_STORM, &[SILVER_FANG], |d| place(d, 0, 2, BLUE_EYES_WHITE_DRAGON, ATK));
    pass_windows(&mut d);
    assert!(in_grave(&d, 0, HEAVY_STORM) && in_grave(&d, 0, BLUE_EYES_WHITE_DRAGON));
    assert_eq!(d.players[0].lp, 5000);
}

#[test]
fn blast_held_by_a_tribute() {
    let mut d = third_turn(&[]);
    place(&mut d, 0, 2, SUMMONED_SKULL, ATK);
    place(&mut d, 0, 1, SILVER_FANG, ATK);
    set_trap(&mut d, 1, 1, BLAST_HELD_BY_A_TRIBUTE);
    to_phase(&mut d, Phase::Battle);
    d.apply(Action::Attack { attacker: 2, target: AttackTarget::Direct }).unwrap();
    assert!(!answer(&mut d, 1, 1, &[]), "it wasn't Tribute Summoned");
    let mut d = third_turn(&[SUMMONED_SKULL]);
    place(&mut d, 0, 1, SILVER_FANG, ATK);
    d.apply(Action::NormalSummon { hand_idx: 0, tributes: vec![1] }).unwrap();
    pass_windows(&mut d);
    place(&mut d, 0, 0, SILVER_FANG, ATK);
    set_trap(&mut d, 1, 1, BLAST_HELD_BY_A_TRIBUTE);
    to_phase(&mut d, Phase::Battle);
    let z = zone_of(&d, 0, SUMMONED_SKULL);
    d.apply(Action::Attack { attacker: z, target: AttackTarget::Direct }).unwrap();
    assert!(answer(&mut d, 1, 1, &[]));
    pass_windows(&mut d);
    assert!(monsters(&d, 0).is_empty());
    assert_eq!(d.players[0].lp, 7000);
}

#[test]
fn the_other_archfiends() {
    // Infernalqueen: +1000 for the turn in either Standby Phase.
    let mut d = duel(&[]);
    place(&mut d, 0, 2, INFERNALQUEEN_ARCHFIEND, ATK);
    let base = atk(&d, 0, 2);
    next_turn(&mut d, Phase::Main1);
    assert_eq!(atk(&d, 0, 2), base + 1000);
    // Vilepawn guards the others.
    let mut d = third_turn(&[]);
    place(&mut d, 0, 2, BLUE_EYES_WHITE_DRAGON, ATK);
    place(&mut d, 1, 2, VILEPAWN_ARCHFIEND, ATK);
    place(&mut d, 1, 1, SKULL_ARCHFIEND_OF_LIGHTNING, ATK);
    to_phase(&mut d, Phase::Battle);
    assert_eq!(attack_options(&d, 2), [AttackTarget::Monster(2)]);
    // Shadowknight deals half.
    let mut d = third_turn(&[]);
    place(&mut d, 0, 2, SHADOWKNIGHT_ARCHFIEND, ATK);
    to_phase(&mut d, Phase::Battle);
    d.apply(Action::Attack { attacker: 2, target: AttackTarget::Direct }).unwrap();
    run(&mut d);
    assert_eq!(d.players[1].lp, 8000 - atk(&d, 0, 2) / 2);
}

#[test]
fn archfiends_oath_names_the_top_card() {
    for (named, hand) in [(RAIGEKI, true), (KURIBOH, false)] {
        let mut d = duel(&[]);
        up(&mut d, 0, 1, ARCHFIENDS_OATH);
        d.players[0].deck = vec![SILVER_FANG, RAIGEKI].into();
        let source = CardRef::spell_trap(0, 1);
        d.apply(Action::Activate { source, targets: vec![] }).unwrap();
        while matches!(d.prompt().kind, PromptKind::Window { .. }) {
            d.apply(Action::Pass).unwrap();
        }
        d.apply(Action::DeclareName { card: named }).unwrap();
        pass_windows(&mut d);
        assert_eq!(d.players[0].hand.iter().any(|&c| c == RAIGEKI), hand);
        assert_eq!(in_grave(&d, 0, RAIGEKI), !hand);
        assert!(options_at(&d, source).is_empty(), "once per turn");
    }
}

#[test]
fn mefist_kotetsu_and_ray_of_hope() {
    let mut d = third_turn(&[]);
    place(&mut d, 0, 2, MEFIST_THE_INFERNAL_GENERAL, ATK);
    place(&mut d, 1, 2, KURIBOH, DEF);
    d.players[1].hand = vec![RAIGEKI].into();
    to_phase(&mut d, Phase::Battle);
    attack_monster(&mut d, 2, 2);
    run(&mut d);
    assert!(d.players[1].lp < 8000 && d.players[1].hand.is_empty());
    let mut d = third_turn(&[]);
    place(&mut d, 0, 2, IRON_BLACKSMITH_KOTETSU, DOWN);
    d.players[0].deck = vec![SILVER_FANG, LEGENDARY_SWORD, RAIGEKI].into();
    d.apply(Action::FlipSummon { zone: 2 }).unwrap();
    run(&mut d);
    assert_eq!(d.players[0].hand.to_vec(), [LEGENDARY_SWORD]);
    let mut d = third_turn(&[]);
    set_trap(&mut d, 0, 1, RAY_OF_HOPE);
    d.players[0].graveyard = vec![MUDORA, BLUE_EYES_WHITE_DRAGON, SHINING_ANGEL].into();
    let source = CardRef::spell_trap(0, 1);
    let targets = options_at(&d, source).into_iter().next().expect("two LIGHT monsters");
    d.apply(Action::Activate { source, targets }).unwrap();
    pass_windows(&mut d);
    assert_eq!(d.players[0].graveyard.len(), 1 + 1, "one monster and the Trap");
}

#[test]
fn zolga_pays_whoever_controlled_it() {
    // Tributed by the opponent with Soul Exchange: its controller's LP.
    let mut d = third_turn(&[SOUL_EXCHANGE, SUMMONED_SKULL]);
    place(&mut d, 1, 2, ZOLGA, ATK);
    activate(&mut d, SOUL_EXCHANGE, vec![CardRef::monster(1, 2)]);
    pass_windows(&mut d);
    let skull = hand_ref(&d, 0, SUMMONED_SKULL);
    d.apply(Action::NormalSummon { hand_idx: skull.idx, tributes: vec![2 + 5] }).unwrap();
    run(&mut d);
    assert_eq!([d.players[0].lp, d.players[1].lp], [8000, 10000]);
    // A Tribute Set isn't a Tribute Summon.
    let mut d = duel(&[SUMMONED_SKULL]);
    place(&mut d, 0, 2, ZOLGA, ATK);
    d.apply(Action::SetMonster { hand_idx: 0, tributes: vec![2] }).unwrap();
    run(&mut d);
    assert!(in_grave(&d, 0, ZOLGA));
    assert_eq!(d.players[0].lp, 8000);
}

#[test]
fn great_maju_garzett_forgets_its_tribute() {
    let summoned = |hand: &[CardId]| {
        let mut d = duel(&[&[GREAT_MAJU_GARZETT], hand].concat());
        place(&mut d, 0, 2, SKULL_ARCHFIEND_OF_LIGHTNING, ATK);
        d.apply(Action::NormalSummon { hand_idx: 0, tributes: vec![2] }).unwrap();
        run(&mut d);
        let z = zone_of(&d, 0, GREAT_MAJU_GARZETT);
        assert_eq!(atk(&d, 0, z), 5000);
        (d, z)
    };
    // Destroyed and revived.
    let (mut d, _) = summoned(&[DARK_HOLE, MONSTER_REBORN]);
    activate(&mut d, DARK_HOLE, vec![]);
    run(&mut d);
    let i = d.players[0].graveyard.iter().position(|&c| c == GREAT_MAJU_GARZETT).unwrap();
    activate(&mut d, MONSTER_REBORN, vec![CardRef::grave(0, i)]);
    run(&mut d);
    let z = zone_of(&d, 0, GREAT_MAJU_GARZETT);
    assert_eq!(atk(&d, 0, z), 0);
    // Turned face-down and up again.
    let (mut d, z) = summoned(&[BOOK_OF_MOON]);
    cast(&mut d, BOOK_OF_MOON, CardRef::monster(0, z));
    let m = d.players[0].monsters[z].as_mut().unwrap();
    assert_eq!(m.position, DOWN);
    m.position = ATK;
    assert_eq!(atk(&d, 0, z), 0);
    // Tribute Set.
    let mut d = duel(&[GREAT_MAJU_GARZETT]);
    place(&mut d, 0, 2, SKULL_ARCHFIEND_OF_LIGHTNING, ATK);
    d.apply(Action::SetMonster { hand_idx: 0, tributes: vec![2] }).unwrap();
    run(&mut d);
    let z = zone_of(&d, 0, GREAT_MAJU_GARZETT);
    d.players[0].monsters[z].as_mut().unwrap().position = ATK;
    assert_eq!(atk(&d, 0, z), 0);
}

#[test]
fn pandemonium_is_for_the_owner_of_the_archfiend() {
    let mut d = duel(&[CHANGE_OF_HEART, DARK_HOLE]);
    place(&mut d, 1, 2, TERRORKING_ARCHFIEND, ATK);
    d.players[0].field_zone = Some(duel_core::state::FieldCard::new(PANDEMONIUM, ATK, 0));
    for p in 0..2 {
        d.players[p].deck = vec![SILVER_FANG, VILEPAWN_ARCHFIEND].into();
    }
    d.players[1].hand.clear();
    cast(&mut d, CHANGE_OF_HEART, CardRef::monster(1, 2));
    assert!(monster(&d, 1, 2).is_none(), "taken");
    activate(&mut d, DARK_HOLE, vec![]);
    while matches!(d.prompt().kind, PromptKind::Window { .. }) {
        d.apply(Action::Pass).unwrap();
    }
    assert_eq!(d.prompt().player, 1);
    assert!(use_trigger(&mut d));
    assert_eq!(d.players[1].hand.to_vec(), [VILEPAWN_ARCHFIEND]);
}

#[test]
fn battle_scarred_makes_a_thief_pay_twice() {
    let mut d = duel(&[]);
    place(&mut d, 0, 2, SHADOWKNIGHT_ARCHFIEND, ATK);
    set_trap(&mut d, 0, 1, BATTLE_SCARRED);
    next_turn(&mut d, Phase::Standby);
    d.apply(Action::NextPhase).unwrap();
    d.set_full_chain(0, true);
    d.apply(Action::NextPhase).unwrap();
    assert!(answer(&mut d, 0, 1, &[CardRef::monster(0, 2)]));
    d.set_full_chain(0, false);
    run(&mut d);
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main1);
    assert_eq!([d.players[0].lp, d.players[1].lp], [7100, 7100]);
    d.players[1].hand = vec![SNATCH_STEAL].into();
    let source = hand_ref(&d, 1, SNATCH_STEAL);
    d.apply(Action::Activate { source, targets: vec![CardRef::monster(0, 2)] }).unwrap();
    run(&mut d);
    assert!(monster(&d, 0, 2).is_none(), "taken");
    next_turn(&mut d, Phase::Main1);
    let before = d.players[0].lp;
    next_turn(&mut d, Phase::Main1);
    assert_eq!([d.players[0].lp, d.players[1].lp], [before, 5300]);
}
