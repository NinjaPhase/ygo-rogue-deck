//! Controller of Chaos's scripts: the "Chaos" monsters, the cards that
//! banish and count what is banished, and the rest of the set.
use duel_core::action::AttackTarget;
use duel_core::engine::PromptKind;
use duel_core::*;

use crate::common::*;

//CONSTS
const BERSERK_GORILLA: CardId = 39168895;
const BIG_BURN: CardId = 95472621;
const BLACK_LUSTER_SOLDIER_ENVOY_OF_THE_BEGINNING: CardId = 72989439;
const BLASTING_THE_RUINS: CardId = 21466326;
const BLUE_EYES_WHITE_DRAGON: CardId = 89631139;
const BOOK_OF_MOON: CardId = 14087893;
const BOWGANIAN: CardId = 52090844;
const CHAIN_DISAPPEARANCE: CardId = 57139487;
const CHAOSRIDER_GUSTAPH: CardId = 47829960;
const CHAOS_EMPEROR_DRAGON_ENVOY_OF_THE_END: CardId = 82301904;
const CHAOS_END: CardId = 61044390;
const CHAOS_GREED: CardId = 97439308;
const CHAOS_NECROMANCER: CardId = 1434352;
const CHAOS_SORCERER: CardId = 9596126;
const CHOPMAN_THE_DESPERATE_OUTLAW: CardId = 40884383;
const COACH_GOBLIN: CardId = 42541548;
const CRIMSON_NINJA: CardId = 14618326;
const CURSED_SEAL_OF_THE_FORBIDDEN_SPELL: CardId = 58851034;
const DARK_MIRROR_FORCE: CardId = 20522190;
const DARK_SCORPION_CHICK_THE_YELLOW: CardId = 61587183;
const DARK_SCORPION_GORG_THE_STRONG: CardId = 48768179;
const DES_KANGAROO: CardId = 78613627;
const DIAN_KETO_THE_CURE_MASTER: CardId = 84257639;
const DIMENSION_DISTORTION: CardId = 95194279;
const DON_ZALOOG: CardId = 76922029;
const DRILLAGO: CardId = 99050989;
const D_D_BORDERLINE: CardId = 60912752;
const D_D_DESIGNATOR: CardId = 33423043;
const D_D_SCOUT_PLANE: CardId = 3773196;
const ENERGY_DRAIN: CardId = 56916805;
const FENRIR: CardId = 218704;
const FREED_THE_BRAVE_WANDERER: CardId = 16556849;
const FUHMA_SHURIKEN: CardId = 9373534;
const GALE_LIZARD: CardId = 77491079;
const GIGANTES: CardId = 47606319;
const GRANADORA: CardId = 13944422;
const GREN_MAJU_DA_EIZA: CardId = 36584821;
const HEART_OF_THE_UNDERDOG: CardId = 35762283;
const HEAVY_STORM: CardId = 19613556;
const INFERNO: CardId = 74823665;
const JOWGEN_THE_SPIRITUALIST: CardId = 41855169;
const KURIBOH: CardId = 40640057;
const LEGENDARY_SWORD: CardId = 61854111;
const LEKUNGA: CardId = 62543393;
const LORD_POISON: CardId = 40320754;
const MONSTER_REBORN: CardId = 83764718;
const MUSTERING_OF_THE_DARK_SCORPIONS: CardId = 68191243;
const OJAMA_BLACK: CardId = 79335209;
const OJAMA_DELTA_HURRICANE: CardId = 8251996;
const OJAMA_GREEN: CardId = 12482652;
const OJAMA_YELLOW: CardId = 42941100;
const POT_OF_GREED: CardId = 55144522;
const PRIMAL_SEED: CardId = 23701465;
const RAIGEKI: CardId = 12580477;
const RECYCLE: CardId = 96316857;
const RELOAD: CardId = 22589918;
const SASUKE_SAMURAI_3: CardId = 77379481;
const SHINING_ANGEL: CardId = 95956346;
const SILPHEED: CardId = 73001017;
const SILVER_FANG: CardId = 90357090;
const SOUL_ABSORPTION: CardId = 68073522;
const SOUL_RELEASE: CardId = 5758500;
const SPATIAL_COLLAPSE: CardId = 20644748;
const SPIRIT_OF_THE_POT_OF_GREED: CardId = 4896788;
const STRIKE_NINJA: CardId = 41006930;
const STUMBLING: CardId = 34646691;
const SUMMONED_SKULL: CardId = 70781052;
const SWORD_OF_DARK_DESTRUCTION: CardId = 37120512;
const THUNDER_CRASH: CardId = 69196160;
const TOWER_OF_BABEL: CardId = 94256039;
const TRAP_HOLE: CardId = 4206964;
const VAMPIRIC_ORCHIS: CardId = 46571052;
const WILD_NATURES_RELEASE: CardId = 61166988;
const WITCH_DOCTOR_OF_CHAOS: CardId = 75946257;
const YELLOW_LUSTER_SHIELD: CardId = 4542651;
const ZERO_GRAVITY: CardId = 83133491;

const ATK: Position = Position::FaceUpAttack;
const DEF: Position = Position::FaceUpDefense;
const DOWN: Position = Position::FaceDownDefense;

/// Pass the windows open now, and nothing else.
fn pass_only(d: &mut Duel) {
    while matches!(d.prompt().kind, PromptKind::Window { .. }) {
        d.apply(Action::Pass).unwrap();
    }
}

/// Special Summon the monster in hand by its own way, taking the first
/// cards offered.
fn chaos_summon(d: &mut Duel, id: CardId) {
    let source = hand_ref(d, 0, id);
    let targets = options_at(d, source).into_iter().next().expect("it can be summoned");
    d.apply(Action::Activate { source, targets }).unwrap();
    pass_windows(d);
}

fn can_chaos_summon(d: &Duel) -> bool {
    !options_at(d, CardRef::hand(0, 0)).is_empty()
}

fn ignite(d: &mut Duel, source: CardRef, targets: &[CardRef]) {
    let targets = options_at(d, source).into_iter().find(|t| t.ends_with(targets)).expect("it can be used");
    d.apply(Action::Activate { source, targets }).unwrap();
}

/// Flip Summon the face-down monster in player 0's zone 2.
fn flip(d: &mut Duel) {
    d.apply(Action::FlipSummon { zone: 2 }).unwrap();
}

#[test]
fn chaos_monsters_banish_light_and_dark() {
    let mut d = duel(&[CHAOS_SORCERER]);
    assert!(!can_chaos_summon(&d));
    d.players[0].graveyard = vec![BLUE_EYES_WHITE_DRAGON].into();
    assert!(!can_chaos_summon(&d));
    d.players[0].graveyard = vec![BLUE_EYES_WHITE_DRAGON, SUMMONED_SKULL].into();
    assert!(!d.legal_actions().iter().any(|a| matches!(a, Action::NormalSummon { .. } | Action::SetMonster { .. })));
    chaos_summon(&mut d, CHAOS_SORCERER);
    assert_eq!(monsters(&d, 0), [CHAOS_SORCERER]);
    assert!(d.players[0].graveyard.is_empty());
    assert_eq!(d.players[0].banished.len(), 2);
}

#[test]
fn chaos_sorcerer_banishes_and_cannot_attack() {
    let mut d = third_turn(&[]);
    place(&mut d, 0, 2, CHAOS_SORCERER, ATK);
    place(&mut d, 1, 2, BLUE_EYES_WHITE_DRAGON, ATK);
    place(&mut d, 1, 1, SILVER_FANG, DOWN);
    let source = CardRef::monster(0, 2);
    assert_eq!(options_at(&d, source).len(), 2, "the face-up ones");
    ignite(&mut d, source, &[CardRef::monster(1, 2)]);
    pass_windows(&mut d);
    assert_eq!(d.players[1].banished.len(), 1);
    assert!(options_at(&d, source).is_empty());
    d.players[1].monsters[1] = None;
    to_phase(&mut d, Phase::Battle);
    assert!(attack_options(&d, 2).is_empty());
}

#[test]
fn black_luster_soldier_attacks_twice_or_banishes() {
    let mut d = third_turn(&[]);
    place(&mut d, 0, 2, BLACK_LUSTER_SOLDIER_ENVOY_OF_THE_BEGINNING, ATK);
    place(&mut d, 1, 2, SILVER_FANG, ATK);
    to_phase(&mut d, Phase::Battle);
    attack_monster(&mut d, 2, 2);
    run(&mut d);
    assert_eq!(attack_options(&d, 2), [AttackTarget::Direct]);
    let lp = d.players[1].lp;
    d.apply(Action::Attack { attacker: 2, target: AttackTarget::Direct }).unwrap();
    run(&mut d);
    assert_eq!(d.players[1].lp, lp - 3000);
    // Neither effect is left this turn.
    to_phase(&mut d, Phase::Main2);
    place(&mut d, 1, 2, SILVER_FANG, ATK);
    assert!(options_at(&d, CardRef::monster(0, 2)).is_empty());
    // Banishing first: a face-down one too, and no attack.
    let mut d = third_turn(&[]);
    place(&mut d, 0, 2, BLACK_LUSTER_SOLDIER_ENVOY_OF_THE_BEGINNING, ATK);
    place(&mut d, 1, 2, SILVER_FANG, DOWN);
    ignite(&mut d, CardRef::monster(0, 2), &[CardRef::monster(1, 2)]);
    pass_windows(&mut d);
    assert_eq!(d.players[1].banished.len(), 1);
    to_phase(&mut d, Phase::Battle);
    assert!(attack_options(&d, 2).is_empty());
}

#[test]
fn chaos_emperor_dragon_sends_everything() {
    let mut d = duel(&[RAIGEKI, POT_OF_GREED]);
    place(&mut d, 0, 2, CHAOS_EMPEROR_DRAGON_ENVOY_OF_THE_END, ATK);
    place(&mut d, 1, 2, SILVER_FANG, ATK);
    set_trap(&mut d, 1, 1, TRAP_HOLE);
    d.players[1].hand = vec![KURIBOH, RAIGEKI].into();
    d.players[1].graveyard = vec![KURIBOH].into();
    ignite(&mut d, CardRef::monster(0, 2), &[]);
    pass_windows(&mut d);
    assert_eq!([d.players[0].lp, d.players[1].lp], [7000, 8000 - 4 * 300]);
    assert!(d.players.iter().all(|p| p.hand.is_empty()));
    assert!(monsters(&d, 0).is_empty() && monsters(&d, 1).is_empty());
    // Nothing else that turn.
    d.players[0].hand = vec![POT_OF_GREED].into();
    assert!(options_at(&d, CardRef::hand(0, 0)).is_empty());
    // Nor after something else.
    let mut d = duel(&[POT_OF_GREED]);
    place(&mut d, 0, 2, CHAOS_EMPEROR_DRAGON_ENVOY_OF_THE_END, ATK);
    activate(&mut d, POT_OF_GREED, vec![]);
    pass_windows(&mut d);
    assert!(options_at(&d, CardRef::monster(0, 2)).is_empty());
    // Never revived.
    let mut d = duel(&[MONSTER_REBORN]);
    d.players[0].graveyard = vec![CHAOS_EMPEROR_DRAGON_ENVOY_OF_THE_END].into();
    assert!(options_at(&d, hand_ref(&d, 0, MONSTER_REBORN)).is_empty());
    d.players[0].graveyard = vec![SILVER_FANG].into();
    assert!(!options_at(&d, hand_ref(&d, 0, MONSTER_REBORN)).is_empty());
}

#[test]
fn fenrir_skips_the_draw() {
    let mut d = third_turn(&[]);
    place(&mut d, 0, 2, FENRIR, ATK);
    place(&mut d, 1, 2, SILVER_FANG, ATK);
    d.players[1].hand.clear();
    to_phase(&mut d, Phase::Battle);
    attack_monster(&mut d, 2, 2);
    run(&mut d);
    next_turn(&mut d, Phase::Main1);
    assert!(d.players[1].hand.is_empty());
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main1);
    assert_eq!(d.players[1].hand.len(), 1, "that one only");
}

#[test]
fn des_kangaroo_destroys_a_weaker_attacker() {
    let mut d = third_turn(&[]);
    place(&mut d, 0, 2, SILVER_FANG, ATK);
    place(&mut d, 1, 2, DES_KANGAROO, DEF);
    to_phase(&mut d, Phase::Battle);
    attack_monster(&mut d, 2, 2);
    run(&mut d);
    assert!(in_grave(&d, 0, SILVER_FANG));
    assert_eq!(d.players[0].lp, 8000 - 500, "1700 DEF against 1200");
    // In Attack Position it doesn't.
    let mut d = third_turn(&[]);
    place(&mut d, 0, 2, BLUE_EYES_WHITE_DRAGON, ATK);
    place(&mut d, 1, 2, DES_KANGAROO, DEF);
    to_phase(&mut d, Phase::Battle);
    attack_monster(&mut d, 2, 2);
    run(&mut d);
    assert_eq!(monsters(&d, 0), [BLUE_EYES_WHITE_DRAGON]);
}

#[test]
fn flip_monsters_of_the_set() {
    let mut d = third_turn(&[]);
    place(&mut d, 0, 2, GALE_LIZARD, DOWN);
    place(&mut d, 1, 2, SILVER_FANG, ATK);
    d.players[1].hand.clear();
    flip(&mut d);
    run(&mut d);
    assert_eq!(d.players[1].hand.to_vec(), [SILVER_FANG]);
    // Crimson Ninja: a Set Trap is destroyed, a Set Spell goes back.
    for (id, gone) in [(TRAP_HOLE, true), (RAIGEKI, false)] {
        let mut d = third_turn(&[]);
        place(&mut d, 0, 2, CRIMSON_NINJA, DOWN);
        set_trap(&mut d, 1, 1, id);
        flip(&mut d);
        run(&mut d);
        assert_eq!(d.players[1].spell_traps[1].is_none(), gone);
    }
    let mut d = third_turn(&[]);
    place(&mut d, 0, 2, WITCH_DOCTOR_OF_CHAOS, DOWN);
    d.players[1].graveyard = vec![RAIGEKI, SILVER_FANG].into();
    flip(&mut d);
    run(&mut d);
    assert_eq!(d.players[1].graveyard.to_vec(), [RAIGEKI]);
}

#[test]
fn strike_ninja_comes_back_in_the_end_phase() {
    let mut d = duel(&[]);
    place(&mut d, 0, 2, STRIKE_NINJA, ATK);
    d.players[0].graveyard = vec![SUMMONED_SKULL, KURIBOH].into();
    ignite(&mut d, CardRef::monster(0, 2), &[]);
    pass_windows(&mut d);
    assert!(monsters(&d, 0).is_empty());
    assert_eq!(d.players[0].banished.len(), 3);
    to_phase(&mut d, Phase::End);
    assert_eq!(monsters(&d, 0), [STRIKE_NINJA]);
    assert_eq!(d.players[0].banished.len(), 2);
}

#[test]
fn d_d_scout_plane_returns_in_the_end_phase() {
    let mut d = duel(&[SOUL_RELEASE]);
    d.players[0].graveyard = vec![D_D_SCOUT_PLANE].into();
    activate(&mut d, SOUL_RELEASE, vec![CardRef::grave(0, 0)]);
    pass_windows(&mut d);
    assert_eq!(d.players[0].banished.len(), 1);
    to_phase(&mut d, Phase::End);
    assert_eq!(monsters(&d, 0), [D_D_SCOUT_PLANE]);
    // With no zone, it goes to the GY.
    let mut d = duel(&[SOUL_RELEASE]);
    d.players[0].graveyard = vec![D_D_SCOUT_PLANE].into();
    for z in 0..5 {
        place(&mut d, 0, z, SILVER_FANG, ATK);
    }
    activate(&mut d, SOUL_RELEASE, vec![CardRef::grave(0, 0)]);
    pass_windows(&mut d);
    to_phase(&mut d, Phase::End);
    assert!(in_grave(&d, 0, D_D_SCOUT_PLANE));
}

#[test]
fn spirit_of_the_pot_of_greed_adds_a_draw() {
    let hand_after = |pos: Position, whose: PlayerId| {
        let mut d = duel(&[POT_OF_GREED]);
        place(&mut d, whose, 2, SPIRIT_OF_THE_POT_OF_GREED, pos);
        activate(&mut d, POT_OF_GREED, vec![]);
        pass_only(&mut d);
        if let PromptKind::ChooseTargets { .. } = d.prompt().kind {
            assert_eq!(d.prompt().player, 0, "whoever drew decides");
        }
        run(&mut d);
        [d.players[0].hand.len(), d.players[1].hand.len()]
    };
    assert_eq!(hand_after(ATK, 0), [3, 0]);
    assert_eq!(hand_after(ATK, 1), [3, 0]);
    assert_eq!(hand_after(DEF, 0), [2, 0]);
    assert_eq!(hand_after(DOWN, 0), [2, 0]);
}

#[test]
fn chopman_equips_from_the_graveyard() {
    let mut d = third_turn(&[]);
    place(&mut d, 0, 2, CHOPMAN_THE_DESPERATE_OUTLAW, DOWN);
    // Legendary Sword is for a Warrior; Chopman is a Zombie.
    d.players[0].graveyard = vec![LEGENDARY_SWORD, SWORD_OF_DARK_DESTRUCTION].into();
    flip(&mut d);
    pass_only(&mut d);
    let PromptKind::ChooseTargets { source } = d.prompt().kind else { panic!("{:?}", d.prompt()) };
    assert_eq!(options_at(&d, source), [vec![CardRef::grave(0, 1)]]);
    run(&mut d);
    assert_eq!(atk(&d, 0, 2), 1100 + 400);
}

#[test]
fn sasuke_samurai_3_fills_their_hand() {
    let mut d = third_turn(&[]);
    place(&mut d, 0, 2, SASUKE_SAMURAI_3, ATK);
    d.players[1].hand = vec![KURIBOH].into();
    to_phase(&mut d, Phase::Battle);
    d.apply(Action::Attack { attacker: 2, target: AttackTarget::Direct }).unwrap();
    run(&mut d);
    assert_eq!(d.players[1].hand.len(), 7);
}

#[test]
fn berserk_gorilla_must_attack() {
    let mut d = third_turn(&[BOOK_OF_MOON]);
    place(&mut d, 0, 2, BERSERK_GORILLA, ATK);
    place(&mut d, 1, 2, BLUE_EYES_WHITE_DRAGON, ATK);
    let next = |d: &Duel| d.legal_actions().contains(&Action::NextPhase);
    assert!(next(&d), "to the Battle Phase");
    assert!(!d.legal_actions().contains(&Action::EndTurn));
    to_phase(&mut d, Phase::Battle);
    assert!(!next(&d), "it hasn't attacked");
    attack_monster(&mut d, 2, 2);
    run(&mut d);
    assert!(next(&d));
    // In face-up Defense Position it is destroyed.
    let mut d = third_turn(&[]);
    place(&mut d, 0, 2, BERSERK_GORILLA, ATK);
    d.apply(Action::ChangePosition { zone: 2 }).unwrap();
    run(&mut d);
    assert!(in_grave(&d, 0, BERSERK_GORILLA));
}

#[test]
fn freed_the_brave_wanderer_destroys_a_stronger_one() {
    let mut d = duel(&[]);
    place(&mut d, 0, 2, FREED_THE_BRAVE_WANDERER, ATK);
    place(&mut d, 1, 2, SILVER_FANG, ATK);
    place(&mut d, 1, 1, SUMMONED_SKULL, ATK);
    let source = CardRef::monster(0, 2);
    assert!(options_at(&d, source).is_empty());
    d.players[0].graveyard = vec![BLUE_EYES_WHITE_DRAGON, SHINING_ANGEL].into();
    assert!(options_at(&d, source).iter().all(|t| t.ends_with(&[CardRef::monster(1, 1)])));
    ignite(&mut d, source, &[CardRef::monster(1, 1)]);
    pass_windows(&mut d);
    assert_eq!(monsters(&d, 1), [SILVER_FANG]);
    assert_eq!(d.players[0].banished.len(), 2);
}

#[test]
fn coach_goblin_trades_a_normal_monster() {
    let mut d = duel(&[]);
    place(&mut d, 0, 2, COACH_GOBLIN, ATK);
    d.players[0].hand = vec![BLUE_EYES_WHITE_DRAGON].into();
    to_phase(&mut d, Phase::End);
    assert_eq!(d.players[0].hand.to_vec(), [SILVER_FANG]);
    assert_eq!(d.players[0].deck.iter().next(), Some(&BLUE_EYES_WHITE_DRAGON), "the bottom");
}

#[test]
fn atk_from_the_graveyard_and_the_banished() {
    let mut d = duel(&[]);
    place(&mut d, 0, 2, CHAOS_NECROMANCER, ATK);
    place(&mut d, 0, 1, GREN_MAJU_DA_EIZA, ATK);
    place(&mut d, 0, 3, CHAOSRIDER_GUSTAPH, ATK);
    d.players[0].graveyard = vec![SILVER_FANG, KURIBOH, RAIGEKI, POT_OF_GREED].into();
    assert_eq!([atk(&d, 0, 2), atk(&d, 0, 1)], [600, 0]);
    let base = atk(&d, 0, 3);
    ignite(&mut d, CardRef::monster(0, 3), &[]);
    // Both Spells.
    while !matches!(d.prompt().kind, PromptKind::Idle) {
        let a = d.legal_actions().into_iter().find(|a| matches!(a, Action::Pick { .. })).unwrap_or(Action::Pass);
        d.apply(a).unwrap();
    }
    assert_eq!([atk(&d, 0, 1), atk(&d, 0, 3)], [800, base + 600]);
    next_turn(&mut d, Phase::Main1);
    assert_eq!(atk(&d, 0, 3), base + 600);
    next_turn(&mut d, Phase::Main1);
    assert_eq!(atk(&d, 0, 3), base);
}

#[test]
fn drillago_attacks_past_strong_monsters() {
    let mut d = third_turn(&[]);
    place(&mut d, 0, 2, DRILLAGO, ATK);
    place(&mut d, 1, 2, SUMMONED_SKULL, ATK);
    to_phase(&mut d, Phase::Battle);
    assert!(attack_options(&d, 2).contains(&AttackTarget::Direct));
    set_trap(&mut d, 1, 1, TRAP_HOLE);
    assert!(!attack_options(&d, 2).contains(&AttackTarget::Direct));
    d.players[1].spell_traps[1] = None;
    place(&mut d, 1, 1, SILVER_FANG, ATK);
    assert!(!attack_options(&d, 2).contains(&AttackTarget::Direct));
}

#[test]
fn floaters_and_burners() {
    let mut d = duel(&[]);
    place(&mut d, 0, 2, LEKUNGA, ATK);
    d.players[0].graveyard = vec![FENRIR, FENRIR].into();
    ignite(&mut d, CardRef::monster(0, 2), &[]);
    pass_windows(&mut d);
    assert_eq!(monsters(&d, 0).len(), 2);
    let mut d = duel(&[GRANADORA]);
    d.apply(Action::NormalSummon { hand_idx: 0, tributes: vec![] }).unwrap();
    run(&mut d);
    assert_eq!(d.players[0].lp, 9000);
    next_turn(&mut d, Phase::Main1);
    d.players[1].hand = vec![RAIGEKI].into();
    d.apply(Action::Activate { source: CardRef::hand(1, 0), targets: vec![] }).unwrap();
    run(&mut d);
    assert_eq!(d.players[0].lp, 7000);
    let mut d = duel(&[]);
    place(&mut d, 0, 2, BOWGANIAN, ATK);
    next_turn(&mut d, Phase::Main1);
    assert_eq!(d.players[1].lp, 8000);
    next_turn(&mut d, Phase::Main1);
    assert_eq!(d.players[1].lp, 7400);
}

#[test]
fn heart_of_the_underdog_draws_on() {
    let mut d = duel(&[]);
    up(&mut d, 0, 1, HEART_OF_THE_UNDERDOG);
    next_turn(&mut d, Phase::End);
    // The top of the Deck is its last card.
    d.players[0].deck = vec![SILVER_FANG, SILVER_FANG, KURIBOH, SILVER_FANG, SILVER_FANG].into();
    d.players[0].hand.clear();
    d.apply(Action::EndTurn).unwrap();
    to_phase(&mut d, Phase::Main1);
    assert_eq!(d.players[0].hand.to_vec(), [SILVER_FANG, SILVER_FANG, KURIBOH], "until it isn't a Normal Monster");
}

#[test]
fn wild_natures_release_and_fuhma_shuriken() {
    let mut d = duel(&[WILD_NATURES_RELEASE]);
    place(&mut d, 0, 2, SILVER_FANG, ATK);
    activate(&mut d, WILD_NATURES_RELEASE, vec![CardRef::monster(0, 2)]);
    pass_windows(&mut d);
    assert_eq!(atk(&d, 0, 2), 2000);
    to_phase(&mut d, Phase::End);
    d.apply(Action::EndTurn).unwrap();
    assert!(in_grave(&d, 0, SILVER_FANG));
    let mut d = duel(&[FUHMA_SHURIKEN, HEAVY_STORM]);
    place(&mut d, 0, 2, STRIKE_NINJA, ATK);
    place(&mut d, 0, 1, SILVER_FANG, ATK);
    assert_eq!(options_at(&d, hand_ref(&d, 0, FUHMA_SHURIKEN)).len(), 1);
    activate(&mut d, FUHMA_SHURIKEN, vec![CardRef::monster(0, 2)]);
    pass_windows(&mut d);
    assert_eq!(atk(&d, 0, 2), 1700 + 700);
    activate(&mut d, HEAVY_STORM, vec![]);
    run(&mut d);
    assert_eq!(d.players[1].lp, 7300);
}

#[test]
fn ojama_delta_hurricane_needs_all_three() {
    let mut d = duel(&[OJAMA_DELTA_HURRICANE]);
    place(&mut d, 1, 2, SILVER_FANG, ATK);
    set_trap(&mut d, 1, 1, TRAP_HOLE);
    place(&mut d, 0, 0, OJAMA_GREEN, ATK);
    place(&mut d, 0, 1, OJAMA_YELLOW, ATK);
    assert!(options_at(&d, CardRef::hand(0, 0)).is_empty());
    place(&mut d, 0, 2, OJAMA_BLACK, ATK);
    activate(&mut d, OJAMA_DELTA_HURRICANE, vec![]);
    pass_windows(&mut d);
    assert!(monsters(&d, 1).is_empty() && d.players[1].spell_traps[1].is_none());
    assert_eq!(monsters(&d, 0).len(), 3);
}

#[test]
fn stumbling_turns_summoned_monsters() {
    let mut d = duel(&[SILVER_FANG]);
    up(&mut d, 1, 1, STUMBLING);
    d.apply(Action::NormalSummon { hand_idx: 0, tributes: vec![] }).unwrap();
    run(&mut d);
    let z = zone_of(&d, 0, SILVER_FANG);
    assert_eq!(d.players[0].monsters[z].as_ref().unwrap().position, DEF);
}

#[test]
fn chaos_spells_count_the_banished() {
    let seven = vec![SILVER_FANG; 7];
    let mut d = duel(&[CHAOS_END, CHAOS_GREED]);
    place(&mut d, 1, 2, SILVER_FANG, ATK);
    d.players[0].banished = seven[..3].to_vec().into();
    assert!(options_at(&d, hand_ref(&d, 0, CHAOS_GREED)).is_empty());
    d.players[0].banished = seven[..4].to_vec().into();
    assert!(!options_at(&d, hand_ref(&d, 0, CHAOS_GREED)).is_empty());
    assert!(options_at(&d, hand_ref(&d, 0, CHAOS_END)).is_empty());
    d.players[0].banished = seven.into();
    activate(&mut d, CHAOS_END, vec![]);
    pass_windows(&mut d);
    assert!(monsters(&d, 1).is_empty());
    assert!(options_at(&d, hand_ref(&d, 0, CHAOS_GREED)).is_empty(), "Chaos End is in the GY");
}

#[test]
fn d_d_designator_banishes_from_a_hand() {
    let play = |theirs: CardId| {
        let mut d = duel(&[D_D_DESIGNATOR, KURIBOH]);
        d.players[1].hand = vec![theirs].into();
        activate(&mut d, D_D_DESIGNATOR, vec![]);
        pass_only(&mut d);
        assert!(matches!(d.prompt().kind, PromptKind::Declare { .. }), "{:?}", d.prompt());
        d.apply(Action::DeclareName { card: RAIGEKI }).unwrap();
        pass_windows(&mut d);
        [d.players[0].banished.len(), d.players[1].banished.len()]
    };
    assert_eq!(play(RAIGEKI), [0, 1]);
    assert_eq!(play(SILVER_FANG), [1, 0]);
}

#[test]
fn d_d_borderline_stops_battle_phases() {
    let mut d = third_turn(&[]);
    place(&mut d, 0, 2, SILVER_FANG, ATK);
    up(&mut d, 0, 1, D_D_BORDERLINE);
    d.players[0].graveyard.clear();
    d.apply(Action::NextPhase).unwrap();
    pass_windows(&mut d);
    assert_ne!(d.phase, Phase::Battle);
    let mut d = third_turn(&[]);
    up(&mut d, 0, 1, D_D_BORDERLINE);
    d.players[0].graveyard = vec![RAIGEKI].into();
    d.apply(Action::NextPhase).unwrap();
    pass_windows(&mut d);
    assert_eq!(d.phase, Phase::Battle);
}

#[test]
fn recycle_primal_seed_and_dimension_distortion() {
    let mut d = duel(&[]);
    up(&mut d, 0, 1, RECYCLE);
    d.players[0].graveyard = vec![RAIGEKI].into();
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main1);
    assert_eq!(d.players[0].lp, 7700);
    assert_eq!(d.players[0].deck.iter().next(), Some(&RAIGEKI));
    let mut d = duel(&[PRIMAL_SEED]);
    d.players[0].banished = vec![RAIGEKI, KURIBOH].into();
    assert!(options_at(&d, CardRef::hand(0, 0)).is_empty());
    place(&mut d, 1, 2, BLACK_LUSTER_SOLDIER_ENVOY_OF_THE_BEGINNING, ATK);
    let source = CardRef::hand(0, 0);
    let targets = options_at(&d, source).into_iter().next().unwrap();
    d.apply(Action::Activate { source, targets }).unwrap();
    pass_windows(&mut d);
    assert_eq!(d.players[0].hand.len(), 2);
    let mut d = duel(&[DIMENSION_DISTORTION]);
    d.players[0].banished = vec![SUMMONED_SKULL].into();
    d.players[0].graveyard = vec![KURIBOH].into();
    assert!(options_at(&d, CardRef::hand(0, 0)).is_empty());
    d.players[0].graveyard.clear();
    let targets = options_at(&d, CardRef::hand(0, 0)).into_iter().next().unwrap();
    d.apply(Action::Activate { source: CardRef::hand(0, 0), targets }).unwrap();
    pass_windows(&mut d);
    assert_eq!(monsters(&d, 0), [SUMMONED_SKULL]);
}

#[test]
fn thunder_crash_reload_and_yellow_luster_shield() {
    let mut d = duel(&[THUNDER_CRASH]);
    place(&mut d, 0, 2, SILVER_FANG, ATK);
    place(&mut d, 0, 1, SILVER_FANG, DOWN);
    activate(&mut d, THUNDER_CRASH, vec![]);
    pass_windows(&mut d);
    assert_eq!(d.players[1].lp, 7400);
    let mut d = duel(&[RELOAD]);
    assert!(options_at(&d, CardRef::hand(0, 0)).is_empty());
    d.players[0].hand = vec![RELOAD, KURIBOH, RAIGEKI].into();
    let deck = d.players[0].deck.len();
    activate(&mut d, RELOAD, vec![]);
    pass_windows(&mut d);
    assert_eq!([d.players[0].hand.len(), d.players[0].deck.len()], [2, deck]);
    let mut d = duel(&[]);
    place(&mut d, 0, 2, SILVER_FANG, ATK);
    up(&mut d, 0, 1, YELLOW_LUSTER_SHIELD);
    assert_eq!(d.def(CardRef::monster(0, 2)), 1100);
}

#[test]
fn soul_absorption_counts_the_batch() {
    let mut d = duel(&[CHAOS_SORCERER]);
    up(&mut d, 0, 1, SOUL_ABSORPTION);
    d.players[0].graveyard = vec![BLUE_EYES_WHITE_DRAGON, SUMMONED_SKULL].into();
    chaos_summon(&mut d, CHAOS_SORCERER);
    run(&mut d);
    assert_eq!(d.players[0].lp, 9000);
}

#[test]
fn big_burn_answers_monster_reborn() {
    let mut d = third_turn(&[MONSTER_REBORN]);
    set_trap(&mut d, 1, 1, BIG_BURN);
    d.players[0].graveyard = vec![SILVER_FANG, RAIGEKI].into();
    d.players[1].graveyard = vec![KURIBOH].into();
    activate(&mut d, MONSTER_REBORN, vec![CardRef::grave(0, 0)]);
    assert!(respond(&mut d, CardRef::spell_trap(1, 1), |_| true));
    pass_windows(&mut d);
    assert!(monsters(&d, 0).is_empty());
    assert_eq!([d.players[0].banished.len(), d.players[1].banished.len()], [1, 1]);
}

#[test]
fn cursed_seal_forbids_the_spell_for_the_duel() {
    let mut d = third_turn(&[POT_OF_GREED, POT_OF_GREED, DIAN_KETO_THE_CURE_MASTER]);
    set_trap(&mut d, 1, 1, CURSED_SEAL_OF_THE_FORBIDDEN_SPELL);
    d.players[1].hand = vec![RAIGEKI].into();
    activate(&mut d, POT_OF_GREED, vec![]);
    assert!(respond(&mut d, CardRef::spell_trap(1, 1), |_| true));
    pass_windows(&mut d);
    assert_eq!(d.players[0].hand.len(), 2, "negated");
    assert!(options_at(&d, hand_ref(&d, 0, POT_OF_GREED)).is_empty());
    assert!(!options_at(&d, hand_ref(&d, 0, DIAN_KETO_THE_CURE_MASTER)).is_empty());
    for _ in 0..4 {
        next_turn(&mut d, Phase::Main1);
    }
    assert!(options_at(&d, hand_ref(&d, 0, POT_OF_GREED)).is_empty());
}

#[test]
fn tower_of_babel_burns_the_fourth_spell() {
    let mut d = duel(&[POT_OF_GREED; 4]);
    up(&mut d, 1, 1, TOWER_OF_BABEL);
    for n in 1..=4 {
        activate(&mut d, POT_OF_GREED, vec![]);
        run(&mut d);
        if n < 4 {
            assert_eq!(d.players[1].spell_traps[1].as_ref().unwrap().spell_counters, n);
            assert_eq!(d.marks(CardRef::spell_trap(1, 1)).spell, Some((n, None)));
        }
    }
    assert!(in_grave(&d, 1, TOWER_OF_BABEL));
    assert_eq!([d.players[0].lp, d.players[1].lp], [5000, 8000]);
}

#[test]
fn spatial_collapse_holds_five_cards() {
    let mut d = third_turn(&[SILVER_FANG, RAIGEKI]);
    up(&mut d, 1, 1, SPATIAL_COLLAPSE);
    for z in 0..5 {
        place(&mut d, 0, z, SILVER_FANG, ATK);
    }
    d.players[0].monsters[4] = None;
    set_trap(&mut d, 0, 1, TRAP_HOLE);
    let adds = |d: &Duel| d.legal_actions().iter().any(|a| matches!(a, Action::NormalSummon { .. } | Action::SetMonster { .. } | Action::SetSpellTrap { .. }));
    assert!(!adds(&d));
    d.players[0].spell_traps[1] = None;
    assert!(adds(&d));
}

#[test]
fn chain_disappearance_takes_every_copy() {
    let mut d = third_turn(&[KURIBOH, KURIBOH]);
    set_trap(&mut d, 1, 1, CHAIN_DISAPPEARANCE);
    d.players[0].deck = vec![SILVER_FANG, KURIBOH].into();
    d.players[1].hand = vec![KURIBOH].into();
    d.apply(Action::NormalSummon { hand_idx: 0, tributes: vec![] }).unwrap();
    assert!(respond(&mut d, CardRef::spell_trap(1, 1), |_| true));
    pass_windows(&mut d);
    assert_eq!(d.players[0].banished.to_vec(), [KURIBOH; 3]);
    assert_eq!(d.players[1].hand.to_vec(), [KURIBOH]);
}

#[test]
fn traps_of_the_set() {
    let mut d = third_turn(&[]);
    place(&mut d, 0, 2, SILVER_FANG, ATK);
    place(&mut d, 0, 1, SILVER_FANG, DEF);
    set_trap(&mut d, 1, 1, DARK_MIRROR_FORCE);
    to_phase(&mut d, Phase::Battle);
    d.apply(Action::Attack { attacker: 2, target: AttackTarget::Direct }).unwrap();
    assert!(respond(&mut d, CardRef::spell_trap(1, 1), |_| true));
    pass_windows(&mut d);
    assert_eq!(d.players[0].banished.len(), 1);
    let mut d = third_turn(&[]);
    place(&mut d, 0, 2, SILVER_FANG, ATK);
    d.players[1].hand = vec![KURIBOH; 3].into();
    set_trap(&mut d, 0, 1, ENERGY_DRAIN);
    set_trap(&mut d, 0, 2, ZERO_GRAVITY);
    set_trap(&mut d, 0, 3, BLASTING_THE_RUINS);
    ignite(&mut d, CardRef::spell_trap(0, 1), &[CardRef::monster(0, 2)]);
    pass_windows(&mut d);
    assert_eq!(atk(&d, 0, 2), 1800);
    ignite(&mut d, CardRef::spell_trap(0, 2), &[]);
    pass_windows(&mut d);
    assert_eq!(d.players[0].monsters[2].as_ref().unwrap().position, DEF);
    assert!(options_at(&d, CardRef::spell_trap(0, 3)).is_empty());
    d.players[0].graveyard = vec![SILVER_FANG; 30].into();
    ignite(&mut d, CardRef::spell_trap(0, 3), &[]);
    pass_windows(&mut d);
    assert_eq!(d.players[1].lp, 5000);
}

#[test]
fn spatial_collapse_sends_what_is_over_five() {
    let mut d = third_turn(&[SPATIAL_COLLAPSE]);
    for z in 0..4 {
        place(&mut d, 0, z, SILVER_FANG, ATK);
    }
    // The fifth card is the Trap itself: 5 each, nothing goes.
    d.players[0].hand.clear();
    set_trap(&mut d, 0, 1, SPATIAL_COLLAPSE);
    ignite(&mut d, CardRef::spell_trap(0, 1), &[]);
    pass_windows(&mut d);
    assert_eq!(monsters(&d, 0).len(), 4);
    // A sixth: that player says which goes.
    place(&mut d, 0, 4, KURIBOH, ATK);
    d.players[0].hand = vec![DIAN_KETO_THE_CURE_MASTER].into();
    assert!(options_at(&d, CardRef::hand(0, 0)).is_empty(), "no room for the Spell");
}

#[test]
fn dimension_and_plant_monsters() {
    // Lord Poison brings back another Plant.
    let mut d = third_turn(&[]);
    place(&mut d, 0, 2, BLUE_EYES_WHITE_DRAGON, ATK);
    place(&mut d, 1, 2, LORD_POISON, ATK);
    d.players[1].graveyard = vec![LORD_POISON, GRANADORA, VAMPIRIC_ORCHIS].into();
    to_phase(&mut d, Phase::Battle);
    attack_monster(&mut d, 2, 2);
    run(&mut d);
    assert_eq!(monsters(&d, 1), [VAMPIRIC_ORCHIS]);
    // Gigantes and Silpheed as they are destroyed, Inferno as it destroys.
    let mut d = third_turn(&[]);
    place(&mut d, 0, 2, BLUE_EYES_WHITE_DRAGON, ATK);
    place(&mut d, 1, 2, GIGANTES, ATK);
    set_trap(&mut d, 0, 1, TRAP_HOLE);
    to_phase(&mut d, Phase::Battle);
    attack_monster(&mut d, 2, 2);
    run(&mut d);
    assert!(d.players[0].spell_traps[1].is_none());
    let mut d = third_turn(&[KURIBOH]);
    place(&mut d, 0, 2, BLUE_EYES_WHITE_DRAGON, ATK);
    place(&mut d, 1, 2, SILPHEED, ATK);
    to_phase(&mut d, Phase::Battle);
    attack_monster(&mut d, 2, 2);
    run(&mut d);
    assert!(d.players[0].hand.is_empty());
    let mut d = third_turn(&[]);
    place(&mut d, 0, 2, INFERNO, ATK);
    place(&mut d, 1, 2, KURIBOH, DEF);
    to_phase(&mut d, Phase::Battle);
    attack_monster(&mut d, 2, 2);
    run(&mut d);
    assert_eq!(d.players[1].lp, 6500);
}

#[test]
fn tower_of_babel_counts_only_spells_activated_while_it_is_face_up() {
    let mut d = third_turn(&[POT_OF_GREED, POT_OF_GREED]);
    set_trap(&mut d, 1, 1, TOWER_OF_BABEL);
    d.set_full_chain(1, true);
    activate(&mut d, POT_OF_GREED, vec![]);
    let source = CardRef::spell_trap(1, 1);
    d.apply(Action::Activate { source, targets: vec![] }).unwrap();
    d.set_full_chain(1, false);
    run(&mut d);
    let counters = |d: &Duel| d.players[1].spell_traps[1].as_ref().unwrap().spell_counters;
    assert!(d.players[1].spell_traps[1].as_ref().unwrap().position.is_face_up());
    assert_eq!(counters(&d), 0, "chained to it");
    activate(&mut d, POT_OF_GREED, vec![]);
    run(&mut d);
    assert_eq!(counters(&d), 1);
}

#[test]
fn d_d_scout_plane_stays_banished_if_it_cannot_be_summoned() {
    let mut d = duel(&[SOUL_RELEASE]);
    d.players[0].graveyard = vec![D_D_SCOUT_PLANE].into();
    place(&mut d, 1, 2, JOWGEN_THE_SPIRITUALIST, ATK);
    activate(&mut d, SOUL_RELEASE, vec![CardRef::grave(0, 0)]);
    pass_windows(&mut d);
    to_phase(&mut d, Phase::End);
    run(&mut d);
    assert_eq!(d.players[0].banished.len(), 1);
    assert!(!in_grave(&d, 0, D_D_SCOUT_PLANE));
}

#[test]
fn chain_disappearance_answers_a_mixed_group() {
    // Gorg's 1800 ATK first, Chick's 1000 second.
    let mut d = third_turn(&[MUSTERING_OF_THE_DARK_SCORPIONS, DARK_SCORPION_GORG_THE_STRONG, DARK_SCORPION_CHICK_THE_YELLOW]);
    place(&mut d, 0, 2, DON_ZALOOG, ATK);
    set_trap(&mut d, 1, 1, CHAIN_DISAPPEARANCE);
    activate(&mut d, MUSTERING_OF_THE_DARK_SCORPIONS, vec![]);
    while matches!(d.prompt().kind, PromptKind::Window { .. }) {
        d.apply(Action::Pass).unwrap();
    }
    for id in [DARK_SCORPION_GORG_THE_STRONG, DARK_SCORPION_CHICK_THE_YELLOW] {
        let card = hand_ref(&d, 0, id);
        d.apply(Action::Pick { card }).unwrap();
    }
    while matches!(d.prompt().kind, PromptKind::ChoosePosition { .. }) {
        d.apply(Action::ChoosePosition { defense: false }).unwrap();
    }
    assert!(respond(&mut d, CardRef::spell_trap(1, 1), |_| true));
    run(&mut d);
    assert_eq!(d.players[0].banished.to_vec(), [DARK_SCORPION_CHICK_THE_YELLOW]);
    assert_eq!(monsters(&d, 0).len(), 2);
}
