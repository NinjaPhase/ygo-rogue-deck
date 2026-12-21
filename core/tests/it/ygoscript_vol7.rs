//! OCG Vol.7 as YGOScript: `core/scripts/series1/vol7/vol7.ygo`, the last
//! set of Series 1. Beyond Vol.6: a Quick Effect from the hand in damage
//! calculation (`no_battle_damage`, `takes_battle_damage`), a cost's
//! Tributed monster read at resolution (`tribute(..., 1)` then `sum(atk,
//! $out.1)`), `battled`, `destroyed_by_battle`, `attack_declared`,
//! `battle_damage($user.monster_zone, $opp)`, End Phase triggers,
//! `attack_cost`, `cannot_attack(equipped)`, `boost(equipped, ..., per =
//! standby_phases_equipped())`, `toss_coins`, `lose_lp`, `mark`/`marked`,
//! `give_control`, `swap_atk_def`, `to_deck_top`, `end_battle_phase`, and
//! `sent_to_graveyard(this)` from anywhere.

use duel_core::engine::{PromptKind, WindowCause};
use duel_core::event::Event;
use duel_core::state::FieldCard;
use duel_core::*;

const DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/data/cards");

const SWAMP_BATTLEGUARD: CardId = 40453765; // 1800
const LAVA_BATTLEGUARD: CardId = 20394040; // 1550
const KURIBOH: CardId = 40640057;
const CATAPULT_TURTLE: CardId = 95727991;
const D_D_WARRIOR: CardId = 37043180;
const PRINCESS_OF_TSURUGI: CardId = 51371017;
const THUNDER_DRAGON: CardId = 31786629;
const IMMORTAL_OF_THUNDER: CardId = 84926738;
const DARK_ELF: CardId = 21417692; // 2000
const MUSHROOM_MAN_2: CardId = 93900406;
const TWIN_HEADED_THUNDER_DRAGON: CardId = 54752875;
const BARREL_DRAGON: CardId = 81480460;
const UNHAPPY_MAIDEN: CardId = 51275027;
const TREMENDOUS_FIRE: CardId = 46918794;
const SHIELD_SWORD: CardId = 52097679;
const SWORD_OF_DEEP_SEATED: CardId = 98495314;
const BLOCK_ATTACK: CardId = 25880422;
const GERM_INFECTION: CardId = 24668830;
const ROBBIN_GOBLIN: CardId = 88279736;
const MIRROR_FORCE: CardId = 44095762;
const PARALYZING_POTION: CardId = 50152549;

const SILVER_FANG: CardId = 90357090; // 1200/800
const SUMMONED_SKULL: CardId = 70781052; // 2500/1200
const POLYMERIZATION: CardId = 24094653;
const DARK_HOLE: CardId = 53129443;
const POT_OF_GREED: CardId = 55144522;

fn db() -> CardDb {
    let mut db = CardDb::load(format!("{DIR}/cards.db")).unwrap();
    db.load_scripts_from(DIR).unwrap();
    db
}

/// Player 0 in Main Phase 1 of turn 1 holding `hand`, with `deck` (top
/// last) for both; player 1's hand is empty.
fn duel_with(hand: &[CardId], deck: Vec<CardId>) -> Duel {
    let (mut d, _) = Duel::new(db(), [deck.clone(), deck], DuelConfig::default()).unwrap();
    d.players[0].hand = hand.to_vec().into();
    d.players[1].hand.clear();
    while d.phase != Phase::Main1 {
        d.apply(Action::NextPhase).unwrap();
    }
    d
}

fn duel(hand: &[CardId]) -> Duel {
    duel_with(hand, vec![SILVER_FANG; 40])
}

fn place(d: &mut Duel, p: PlayerId, zone: usize, id: CardId, pos: Position) {
    d.players[p].monsters[zone] = Some(FieldCard::new(id, pos, 0));
}

fn set_trap(d: &mut Duel, p: PlayerId, zone: usize, id: CardId) {
    d.players[p].spell_traps[zone] = Some(FieldCard::new(id, Position::FaceDownDefense, 0));
}

fn hand_ref(d: &Duel, p: PlayerId, id: CardId) -> CardRef {
    CardRef::hand(p, d.players[p].hand.iter().position(|&c| c == id).unwrap())
}

fn options_at(d: &Duel, source: CardRef) -> Vec<Vec<CardRef>> {
    d.legal_actions()
        .into_iter()
        .filter_map(|a| match a {
            Action::Activate { source: s, targets } if s == source => Some(targets),
            _ => None,
        })
        .collect()
}

fn activate(d: &mut Duel, id: CardId, targets: Vec<CardRef>) {
    let source = hand_ref(d, 0, id);
    d.apply(Action::Activate { source, targets }).unwrap();
}

/// Pass every open window; a pick takes its first card. The events.
fn pass_windows(d: &mut Duel) -> Vec<Event> {
    let mut ev = Vec::new();
    loop {
        match d.prompt().kind {
            PromptKind::Window { .. } => ev.extend(d.apply(Action::Pass).unwrap()),
            PromptKind::Pick { .. } => {
                let pick = d.legal_actions().into_iter().find(|a| matches!(a, Action::Pick { .. })).unwrap();
                ev.extend(d.apply(pick).unwrap());
            }
            _ => return ev,
        }
    }
}

/// The trigger waiting, if any: activate it with its first choice.
fn use_trigger(d: &mut Duel) -> bool {
    let PromptKind::ChooseTargets { source } = d.prompt().kind else { return false };
    let targets = options_at(d, source).into_iter().next().unwrap_or_default();
    d.apply(Action::Activate { source, targets }).unwrap();
    pass_windows(d);
    true
}

/// Pass windows and use every trigger.
fn run(d: &mut Duel) {
    pass_windows(d);
    while use_trigger(d) {}
}

/// On to `to` in this turn.
fn to_phase(d: &mut Duel, to: Phase) {
    while d.phase != to {
        run(d);
        d.apply(Action::NextPhase).unwrap();
    }
    run(d);
}

/// Go on to the next turn's phase `to`, using every trigger on the way.
fn next_turn(d: &mut Duel, to: Phase) {
    let turn = d.turn;
    while d.turn == turn {
        run(d);
        let a = if d.phase == Phase::End { Action::EndTurn } else { Action::NextPhase };
        d.apply(a).unwrap();
    }
    to_phase(d, to);
}

/// As `next_turn`, turning down every optional trigger (a mandatory one
/// still resolves).
fn next_turn_declining(d: &mut Duel, to: Phase) {
    let turn = d.turn;
    loop {
        pass_windows(d);
        if let PromptKind::ChooseTargets { source } = d.prompt().kind {
            if d.legal_actions().contains(&Action::Pass) {
                d.apply(Action::Pass).unwrap();
            } else {
                let targets = options_at(d, source).into_iter().next().unwrap_or_default();
                d.apply(Action::Activate { source, targets }).unwrap();
            }
            continue;
        }
        if d.turn != turn && d.phase == to {
            break;
        }
        let a = if d.phase == Phase::End { Action::EndTurn } else { Action::NextPhase };
        d.apply(a).unwrap();
    }
}

fn monster(d: &Duel, p: PlayerId, z: usize) -> Option<CardId> {
    d.players[p].monsters[z].as_ref().map(|m| m.card)
}

#[test]
fn vol7s_cards_load() {
    let db = db();
    for id in [SWAMP_BATTLEGUARD, LAVA_BATTLEGUARD, KURIBOH, CATAPULT_TURTLE, D_D_WARRIOR, PRINCESS_OF_TSURUGI, THUNDER_DRAGON, DARK_ELF] {
        assert_eq!(db.get(id).unwrap().effects.len(), 1, "{id}");
    }
    for id in [IMMORTAL_OF_THUNDER, MUSHROOM_MAN_2, SWORD_OF_DEEP_SEATED, ROBBIN_GOBLIN] {
        assert_eq!(db.get(id).unwrap().effects.len(), 2, "{id}");
    }
    for id in [BARREL_DRAGON, UNHAPPY_MAIDEN, TREMENDOUS_FIRE, SHIELD_SWORD, BLOCK_ATTACK, GERM_INFECTION, MIRROR_FORCE, PARALYZING_POTION] {
        assert!(!db.get(id).unwrap().effects.is_empty(), "{id}");
    }
    assert_eq!(db.script(TWIN_HEADED_THUNDER_DRAGON).unwrap().materials, vec![THUNDER_DRAGON, THUNDER_DRAGON]);
}

#[test]
fn the_battleguards_gain_500_for_each_other() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, SWAMP_BATTLEGUARD, Position::FaceUpAttack);
    assert_eq!(d.atk(CardRef::monster(0, 0)), 1800);
    place(&mut d, 0, 1, LAVA_BATTLEGUARD, Position::FaceUpAttack);
    place(&mut d, 0, 2, LAVA_BATTLEGUARD, Position::FaceUpAttack);
    assert_eq!(d.atk(CardRef::monster(0, 0)), 2800, "two Lava");
    assert_eq!(d.atk(CardRef::monster(0, 1)), 2050);
    // The opponent's don't count.
    place(&mut d, 1, 0, SWAMP_BATTLEGUARD, Position::FaceUpAttack);
    assert_eq!(d.atk(CardRef::monster(1, 0)), 1800);
}

#[test]
fn kuriboh_is_discarded_in_damage_calculation_for_no_battle_damage() {
    let mut d = duel(&[KURIBOH]);
    place(&mut d, 1, 0, SUMMONED_SKULL, Position::FaceUpAttack);
    next_turn(&mut d, Phase::Battle);
    // Not before damage calculation.
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Direct }).unwrap();
    let mut used = false;
    for _ in 0..8 {
        let kuriboh = hand_ref(&d, 0, KURIBOH);
        if !options_at(&d, kuriboh).is_empty() {
            assert!(matches!(d.prompt().kind, PromptKind::Window { cause: WindowCause::DamageCalc { .. } }), "only at damage calculation");
            d.apply(Action::Activate { source: kuriboh, targets: vec![] }).unwrap();
            used = true;
            break;
        }
        if !matches!(d.prompt().kind, PromptKind::Window { .. }) {
            break;
        }
        d.apply(Action::Pass).unwrap();
    }
    assert!(used, "Kuriboh was offered");
    pass_windows(&mut d);
    assert_eq!(d.players[0].lp, 8000);
    assert_eq!(d.players[0].graveyard, vec![KURIBOH]);
}

#[test]
fn kuriboh_is_not_offered_in_your_own_turn() {
    let mut d = duel(&[KURIBOH]);
    place(&mut d, 0, 0, SILVER_FANG, Position::FaceUpAttack);
    place(&mut d, 1, 0, SUMMONED_SKULL, Position::FaceUpAttack);
    next_turn(&mut d, Phase::Battle);
    next_turn(&mut d, Phase::Battle);
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Monster(0) }).unwrap();
    for _ in 0..8 {
        assert!(options_at(&d, hand_ref(&d, 0, KURIBOH)).is_empty());
        if !matches!(d.prompt().kind, PromptKind::Window { .. }) {
            break;
        }
        d.apply(Action::Pass).unwrap();
    }
    assert_eq!(d.players[0].lp, 8000 - 1300);
}

#[test]
fn catapult_turtle_tributes_for_half_the_atk() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, CATAPULT_TURTLE, Position::FaceUpAttack);
    place(&mut d, 0, 1, SUMMONED_SKULL, Position::FaceUpAttack);
    let turtle = CardRef::monster(0, 0);
    assert_eq!(options_at(&d, turtle).len(), 2, "either monster, itself too");
    d.apply(Action::Activate { source: turtle, targets: vec![CardRef::monster(0, 1)] }).unwrap();
    pass_windows(&mut d);
    assert_eq!(d.players[1].lp, 8000 - 1250);
    assert!(d.players[0].graveyard.contains(&SUMMONED_SKULL));
    assert!(options_at(&d, turtle).is_empty(), "once per turn");
}

#[test]
fn d_d_warrior_banishes_the_monster_it_battled_and_itself() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, D_D_WARRIOR, Position::FaceUpAttack);
    place(&mut d, 1, 0, SUMMONED_SKULL, Position::FaceUpAttack);
    next_turn(&mut d, Phase::Battle);
    next_turn(&mut d, Phase::Battle);
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Monster(0) }).unwrap();
    run(&mut d);
    assert_eq!(d.players[0].lp, 8000 - 1300, "the battle damage stands");
    assert_eq!(d.players[0].banished, vec![D_D_WARRIOR]);
    assert_eq!(d.players[1].banished, vec![SUMMONED_SKULL]);
    assert!(d.players[0].graveyard.is_empty() && d.players[1].graveyard.is_empty());
}

#[test]
fn princess_of_tsurugi_burns_for_the_opponents_spells_and_traps() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, PRINCESS_OF_TSURUGI, Position::FaceDownDefense);
    set_trap(&mut d, 1, 0, MIRROR_FORCE);
    set_trap(&mut d, 1, 1, MIRROR_FORCE);
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main1);
    d.apply(Action::FlipSummon { zone: 0 }).unwrap();
    run(&mut d);
    assert_eq!(d.players[1].lp, 8000 - 1000);
}

#[test]
fn thunder_dragon_discards_to_add_up_to_two() {
    let mut deck = vec![SILVER_FANG; 36];
    deck.extend([THUNDER_DRAGON; 2]);
    let mut d = duel_with(&[THUNDER_DRAGON], deck);
    let td = hand_ref(&d, 0, THUNDER_DRAGON);
    assert_eq!(options_at(&d, td), vec![Vec::<CardRef>::new()]);
    d.apply(Action::Activate { source: td, targets: vec![] }).unwrap();
    pass_windows(&mut d);
    assert_eq!(d.players[0].graveyard, vec![THUNDER_DRAGON]);
    assert_eq!(d.players[0].hand.iter().filter(|&&c| c == THUNDER_DRAGON).count(), 2);
}

#[test]
fn thunder_dragon_needs_one_in_the_deck() {
    let d = duel(&[THUNDER_DRAGON]);
    assert!(options_at(&d, hand_ref(&d, 0, THUNDER_DRAGON)).is_empty());
}

#[test]
fn the_immortal_of_thunder_loses_5000_once_its_flip_resolved() {
    let mut d = duel(&[DARK_HOLE]);
    place(&mut d, 0, 0, IMMORTAL_OF_THUNDER, Position::FaceDownDefense);
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main1);
    d.apply(Action::FlipSummon { zone: 0 }).unwrap();
    run(&mut d);
    assert_eq!(d.players[0].lp, 11000);
    activate(&mut d, DARK_HOLE, vec![]);
    run(&mut d);
    assert_eq!(d.players[0].lp, 6000);
}

#[test]
fn an_unflipped_immortal_of_thunder_loses_nothing() {
    let mut d = duel(&[DARK_HOLE]);
    place(&mut d, 0, 0, IMMORTAL_OF_THUNDER, Position::FaceUpAttack);
    activate(&mut d, DARK_HOLE, vec![]);
    run(&mut d);
    assert_eq!(d.players[0].lp, 8000);
}

#[test]
fn dark_elf_pays_1000_lp_to_attack() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, DARK_ELF, Position::FaceUpAttack);
    next_turn(&mut d, Phase::Battle);
    next_turn(&mut d, Phase::Battle);
    d.players[0].lp = 999;
    assert!(!d.legal_actions().iter().any(|a| matches!(a, Action::Attack { .. })), "not enough LP");
    d.players[0].lp = 8000;
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Direct }).unwrap();
    run(&mut d);
    assert_eq!(d.players[0].lp, 7000);
    assert_eq!(d.players[1].lp, 6000);
}

#[test]
fn mushroom_man_2_burns_its_controller_and_can_be_handed_over() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, MUSHROOM_MAN_2, Position::FaceUpAttack);
    // Its End Phase handover is optional: kept till asked for below.
    next_turn_declining(&mut d, Phase::Main1);
    assert_eq!(d.players[0].lp, 8000, "not in the opponent's Standby Phase");
    next_turn_declining(&mut d, Phase::Main1);
    assert_eq!(d.players[0].lp, 7700);
    // End Phase: pay 500 to give it away (optional).
    while d.phase != Phase::End {
        d.apply(Action::NextPhase).unwrap();
    }
    pass_windows(&mut d);
    assert!(use_trigger(&mut d));
    assert_eq!(d.players[0].lp, 7200);
    assert_eq!(monster(&d, 0, 0), None);
    // Into the opponent's free zone (filled from the center).
    assert!((0..5).any(|z| monster(&d, 1, z) == Some(MUSHROOM_MAN_2)));
    next_turn(&mut d, Phase::Main1);
    assert_eq!(d.players[1].lp, 7700, "its new controller's Standby Phase");
}

#[test]
fn twin_headed_thunder_dragon_needs_two_thunder_dragons() {
    let mut d = duel(&[POLYMERIZATION, THUNDER_DRAGON]);
    d.players[0].extra = vec![TWIN_HEADED_THUNDER_DRAGON].into();
    assert!(options_at(&d, hand_ref(&d, 0, POLYMERIZATION)).is_empty(), "one is not two");
    d.players[0].hand.push(duel_core::pile::Card::from(THUNDER_DRAGON));
    let options = options_at(&d, hand_ref(&d, 0, POLYMERIZATION));
    assert_eq!(options.len(), 1);
    assert_eq!(options[0].len(), 3);
    assert_ne!(options[0][1], options[0][2]);
}

#[test]
fn barrel_dragon_destroys_on_two_heads_of_three() {
    for _ in 0..6 {
        let mut d = duel(&[]);
        place(&mut d, 0, 0, BARREL_DRAGON, Position::FaceUpAttack);
        place(&mut d, 1, 0, SUMMONED_SKULL, Position::FaceUpAttack);
        let barrel = CardRef::monster(0, 0);
        assert_eq!(options_at(&d, barrel), vec![vec![CardRef::monster(1, 0)]]);
        let mut ev = d.apply(Action::Activate { source: barrel, targets: vec![CardRef::monster(1, 0)] }).unwrap();
        ev.extend(pass_windows(&mut d));
        let tosses: Vec<&Vec<bool>> = ev
            .iter()
            .filter_map(|e| match e {
                Event::CoinToss { results, .. } => Some(results),
                _ => None,
            })
            .collect();
        assert_eq!(tosses.len(), 1);
        assert_eq!(tosses[0].len(), 3);
        let heads = tosses[0].iter().filter(|&&h| h).count();
        assert_eq!(monster(&d, 1, 0).is_none(), heads >= 2);
        assert!(options_at(&d, barrel).is_empty(), "once per turn");
    }
}

#[test]
fn the_unhappy_maiden_ends_the_battle_phase() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, SILVER_FANG, Position::FaceUpAttack);
    place(&mut d, 0, 1, SUMMONED_SKULL, Position::FaceUpAttack);
    place(&mut d, 1, 0, UNHAPPY_MAIDEN, Position::FaceUpAttack);
    next_turn(&mut d, Phase::Battle);
    next_turn(&mut d, Phase::Battle);
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Monster(0) }).unwrap();
    run(&mut d);
    assert_eq!(d.players[1].graveyard, vec![UNHAPPY_MAIDEN]);
    assert_eq!(d.phase, Phase::Main2);
    assert!(!d.legal_actions().iter().any(|a| matches!(a, Action::Attack { .. })));
}

#[test]
fn tremendous_fire_burns_both() {
    let mut d = duel(&[TREMENDOUS_FIRE]);
    activate(&mut d, TREMENDOUS_FIRE, vec![]);
    pass_windows(&mut d);
    assert_eq!(d.players[1].lp, 7000);
    assert_eq!(d.players[0].lp, 7500);
}

#[test]
fn shield_and_sword_switches_original_atk_and_def_this_turn() {
    let mut d = duel(&[SHIELD_SWORD]);
    place(&mut d, 0, 0, SILVER_FANG, Position::FaceUpAttack);
    place(&mut d, 1, 0, SUMMONED_SKULL, Position::FaceUpAttack);
    place(&mut d, 1, 1, SILVER_FANG, Position::FaceDownDefense);
    activate(&mut d, SHIELD_SWORD, vec![]);
    pass_windows(&mut d);
    assert_eq!((d.atk(CardRef::monster(0, 0)), d.def(CardRef::monster(0, 0))), (800, 1200));
    assert_eq!((d.atk(CardRef::monster(1, 0)), d.def(CardRef::monster(1, 0))), (1200, 2500));
    next_turn(&mut d, Phase::Main1);
    assert_eq!(d.atk(CardRef::monster(1, 0)), 2500, "till the end of the turn");
    d.players[1].monsters[1].as_mut().unwrap().position = Position::FaceUpAttack;
    assert_eq!(d.atk(CardRef::monster(1, 1)), 1200, "the Set one was not there face-up");
}

#[test]
fn sword_of_deep_seated_goes_back_on_top_of_the_deck() {
    let mut d = duel(&[SWORD_OF_DEEP_SEATED, DARK_HOLE]);
    place(&mut d, 0, 0, SILVER_FANG, Position::FaceUpAttack);
    activate(&mut d, SWORD_OF_DEEP_SEATED, vec![CardRef::monster(0, 0)]);
    pass_windows(&mut d);
    assert_eq!((d.atk(CardRef::monster(0, 0)), d.def(CardRef::monster(0, 0))), (1700, 1300));
    activate(&mut d, DARK_HOLE, vec![]);
    run(&mut d);
    assert!(!d.players[0].graveyard.contains(&SWORD_OF_DEEP_SEATED));
    assert_eq!(d.players[0].deck.last(), Some(&SWORD_OF_DEEP_SEATED));
}

#[test]
fn block_attack_changes_an_attack_position_monster_to_defense() {
    let mut d = duel(&[BLOCK_ATTACK]);
    place(&mut d, 1, 0, SUMMONED_SKULL, Position::FaceUpAttack);
    place(&mut d, 1, 1, SILVER_FANG, Position::FaceUpDefense);
    let block = hand_ref(&d, 0, BLOCK_ATTACK);
    assert_eq!(options_at(&d, block), vec![vec![CardRef::monster(1, 0)]]);
    activate(&mut d, BLOCK_ATTACK, vec![CardRef::monster(1, 0)]);
    pass_windows(&mut d);
    assert_eq!(d.players[1].monsters[0].as_ref().unwrap().position, Position::FaceUpDefense);
}

#[test]
fn germ_infection_takes_300_at_each_of_its_controllers_standby_phases() {
    let mut d = duel(&[GERM_INFECTION]);
    place(&mut d, 0, 0, SILVER_FANG, Position::FaceUpAttack);
    activate(&mut d, GERM_INFECTION, vec![CardRef::monster(0, 0)]);
    pass_windows(&mut d);
    assert_eq!(d.atk(CardRef::monster(0, 0)), 1200);
    next_turn(&mut d, Phase::Main1);
    assert_eq!(d.atk(CardRef::monster(0, 0)), 1200, "not the opponent's Standby Phase");
    next_turn(&mut d, Phase::Main1);
    assert_eq!(d.atk(CardRef::monster(0, 0)), 900);
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main1);
    assert_eq!(d.atk(CardRef::monster(0, 0)), 600);
}

#[test]
fn germ_infection_and_paralyzing_potion_skip_machines() {
    let mut d = duel(&[GERM_INFECTION]);
    let mut d2 = duel(&[PARALYZING_POTION]);
    place(&mut d, 0, 0, BARREL_DRAGON, Position::FaceUpAttack);
    place(&mut d2, 0, 0, BARREL_DRAGON, Position::FaceUpAttack);
    assert!(options_at(&d, hand_ref(&d, 0, GERM_INFECTION)).is_empty());
    assert!(options_at(&d2, hand_ref(&d2, 0, PARALYZING_POTION)).is_empty());
}

#[test]
fn paralyzing_potion_stops_its_monster_attacking() {
    let mut d = duel(&[PARALYZING_POTION]);
    place(&mut d, 0, 0, SUMMONED_SKULL, Position::FaceUpAttack);
    place(&mut d, 0, 1, SILVER_FANG, Position::FaceUpAttack);
    activate(&mut d, PARALYZING_POTION, vec![CardRef::monster(0, 0)]);
    pass_windows(&mut d);
    next_turn(&mut d, Phase::Battle);
    next_turn(&mut d, Phase::Battle);
    let attackers: Vec<usize> = d
        .legal_actions()
        .into_iter()
        .filter_map(|a| match a {
            Action::Attack { attacker, .. } => Some(attacker),
            _ => None,
        })
        .collect();
    assert!(!attackers.contains(&0));
    assert!(attackers.contains(&1));
}

#[test]
fn mirror_force_destroys_the_opponents_attack_position_monsters() {
    let mut d = duel(&[]);
    set_trap(&mut d, 0, 0, MIRROR_FORCE);
    place(&mut d, 1, 0, SUMMONED_SKULL, Position::FaceUpAttack);
    place(&mut d, 1, 1, SILVER_FANG, Position::FaceUpAttack);
    place(&mut d, 1, 2, SILVER_FANG, Position::FaceUpDefense);
    next_turn(&mut d, Phase::Battle);
    let mirror = CardRef::spell_trap(0, 0);
    assert!(options_at(&d, mirror).is_empty(), "only when an attack is declared");
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Direct }).unwrap();
    assert!(!options_at(&d, mirror).is_empty());
    let targets = options_at(&d, mirror).remove(0);
    d.apply(Action::Activate { source: mirror, targets }).unwrap();
    run(&mut d);
    assert_eq!(monster(&d, 1, 0), None);
    assert_eq!(monster(&d, 1, 1), None);
    assert_eq!(monster(&d, 1, 2), Some(SILVER_FANG));
    assert_eq!(d.players[0].lp, 8000);
}

#[test]
fn robbin_goblin_discards_at_random_on_battle_damage() {
    let mut d = duel(&[]);
    d.players[0].spell_traps[0] = Some(FieldCard::new(ROBBIN_GOBLIN, Position::FaceUpAttack, 0));
    place(&mut d, 0, 0, SILVER_FANG, Position::FaceUpAttack);
    next_turn(&mut d, Phase::Battle);
    next_turn(&mut d, Phase::Battle);
    d.players[1].hand = vec![SUMMONED_SKULL, POT_OF_GREED].into();
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Direct }).unwrap();
    run(&mut d);
    assert_eq!(d.players[1].lp, 8000 - 1200);
    assert_eq!(d.players[1].hand.len(), 1);
    assert_eq!(d.players[1].graveyard.len(), 1);
}
