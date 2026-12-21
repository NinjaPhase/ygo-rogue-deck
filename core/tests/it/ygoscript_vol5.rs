//! OCG Vol.5 as YGOScript: `core/scripts/series1/vol5/vol5.ygo`. Beyond Vol.4:
//! `direct_attack(this)`, `when(battle_damage(this, $opp))`, `discard`,
//! `random`, `tribute`, `reorder_deck_top`, `during(phase(...))` with
//! `limit: once_while_face_up` and `set_atk(..., until =
//! damage_calculation)`, costs, `select(..., up_to = true)`,
//! `take_control(..., until = end_phase)`, `when(activated($opp))` with
//! `negate_effect` and `destroy_instead`, and the summon procedure
//! `summon { cost: ... }` with `turns_equipped`.

use duel_core::engine::PromptKind;
use duel_core::state::FieldCard;
use duel_core::*;

const DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/data/cards");

const LARVAE_MOTH: CardId = 87756343;
const PETIT_MOTH: CardId = 58192742;
const COCOON_OF_EVOLUTION: CardId = 40240595;
const WHITE_MAGICAL_HAT: CardId = 15150365;
const BIG_EYE: CardId = 16768387;
const MASKED_SORCERER: CardId = 10189126;
const SANGA: CardId = 25955164;
const MYSTIC_LAMP: CardId = 98049915;
const BLAST_JUGGLER: CardId = 70138455;
const TRIBUTE_TO_THE_DOOMED: CardId = 79759861;
const SOUL_RELEASE: CardId = 5758500;
const THE_CHEERFUL_COFFIN: CardId = 41142615;
const CHANGE_OF_HEART: CardId = 4031928;
const FAKE_TRAP: CardId = 3027001;
const ANTI_RAIGEKI: CardId = 42364257;
const RAIGEKI: CardId = 12580477;

const SILVER_FANG: CardId = 90357090; // 1200 ATK
const KAGEMUSHA: CardId = 15401633; // 800 ATK
const SUMMONED_SKULL: CardId = 70781052; // 2500 ATK
const TRAP_HOLE: CardId = 4206964;
const POT_OF_GREED: CardId = 55144522;
const REAPER_OF_THE_CARDS: CardId = 33066139;

fn db() -> CardDb {
    let mut db = CardDb::load(format!("{DIR}/cards.db")).unwrap();
    db.load_scripts_from(DIR).unwrap();
    db
}

/// Player 0 in Main Phase 1 of turn 1 holding `hand`; player 1's hand is
/// empty.
fn duel(hand: &[CardId]) -> Duel {
    let (mut d, _) = Duel::new(db(), [vec![SILVER_FANG; 40], vec![SILVER_FANG; 40]], DuelConfig::default()).unwrap();
    d.players[0].hand = hand.to_vec().into();
    d.players[1].hand.clear();
    while d.phase != Phase::Main1 {
        d.apply(Action::NextPhase).unwrap();
    }
    d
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

/// Pass every open window.
fn pass_windows(d: &mut Duel) {
    while matches!(d.prompt().kind, PromptKind::Window { .. }) {
        d.apply(Action::Pass).unwrap();
    }
}

/// Go on to the next turn's phase `to`.
fn next_turn(d: &mut Duel, to: Phase) {
    let turn = d.turn;
    while d.turn == turn {
        pass_windows(d);
        let a = if d.phase == Phase::End { Action::EndTurn } else { Action::NextPhase };
        d.apply(a).unwrap();
    }
    while d.phase != to {
        pass_windows(d);
        d.apply(Action::NextPhase).unwrap();
    }
    pass_windows(d);
}

/// The trigger waiting, if any: activate it with its only choice.
fn use_trigger(d: &mut Duel) -> bool {
    let PromptKind::ChooseTargets { source } = d.prompt().kind else { return false };
    let targets = options_at(d, source).into_iter().next().unwrap_or_default();
    d.apply(Action::Activate { source, targets }).unwrap();
    pass_windows(d);
    true
}

fn monster(d: &Duel, p: PlayerId, z: usize) -> Option<CardId> {
    d.players[p].monsters[z].as_ref().map(|m| m.card)
}

#[test]
fn vol5s_cards_load() {
    let db = db();
    for id in [LARVAE_MOTH, WHITE_MAGICAL_HAT, BIG_EYE, MASKED_SORCERER, SANGA, MYSTIC_LAMP, BLAST_JUGGLER, TRIBUTE_TO_THE_DOOMED, SOUL_RELEASE, THE_CHEERFUL_COFFIN, CHANGE_OF_HEART, FAKE_TRAP, ANTI_RAIGEKI] {
        assert_eq!(db.get(id).unwrap().effects.len(), 1, "{id}");
    }
    assert_eq!(db.get(MYSTIC_LAMP).unwrap().effects[0].trigger, effects::Trigger::Continuous);
    assert_eq!(db.get(LARVAE_MOTH).unwrap().effects[0].trigger, effects::Trigger::Procedure);
}

#[test]
fn mystic_lamp_attacks_directly_past_a_monster() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, MYSTIC_LAMP, Position::FaceUpAttack);
    place(&mut d, 1, 0, SUMMONED_SKULL, Position::FaceUpAttack);
    next_turn(&mut d, Phase::Battle);
    next_turn(&mut d, Phase::Battle);
    assert!(d.legal_actions().contains(&Action::Attack { attacker: 0, target: AttackTarget::Direct }));
    let lp = d.players[1].lp;
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Direct }).unwrap();
    pass_windows(&mut d);
    assert_eq!(d.players[1].lp, lp - 400);
}

#[test]
fn masked_sorcerer_draws_when_it_deals_battle_damage() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, MASKED_SORCERER, Position::FaceUpAttack);
    place(&mut d, 1, 0, KAGEMUSHA, Position::FaceUpAttack);
    next_turn(&mut d, Phase::Battle);
    next_turn(&mut d, Phase::Battle);
    let hand = d.players[0].hand.len();
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Monster(0) }).unwrap();
    pass_windows(&mut d);
    assert!(use_trigger(&mut d));
    assert_eq!(d.players[0].hand.len(), hand + 1);
}

#[test]
fn white_magical_hat_discards_at_random() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, WHITE_MAGICAL_HAT, Position::FaceUpAttack);
    next_turn(&mut d, Phase::Battle);
    next_turn(&mut d, Phase::Battle);
    d.players[1].hand = vec![SILVER_FANG, KAGEMUSHA].into();
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Direct }).unwrap();
    pass_windows(&mut d);
    assert!(use_trigger(&mut d));
    assert_eq!(d.players[1].hand.len(), 1);
}

#[test]
fn sanga_zeroes_its_attacker_in_damage_calculation_once() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, SANGA, Position::FaceUpAttack);
    place(&mut d, 1, 0, SUMMONED_SKULL, Position::FaceUpAttack);
    next_turn(&mut d, Phase::Battle);
    d.players[1].monsters[0].as_mut().unwrap().placed_turn = 0;
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Monster(0) }).unwrap();
    // The attack's windows, up to damage calculation: Sanga only there.
    let sanga = CardRef::monster(0, 0);
    let mut used = false;
    for _ in 0..8 {
        if !options_at(&d, sanga).is_empty() {
            let targets = options_at(&d, sanga).remove(0);
            d.apply(Action::Activate { source: sanga, targets }).unwrap();
            used = true;
            break;
        }
        if !matches!(d.prompt().kind, PromptKind::Window { .. }) {
            break;
        }
        d.apply(Action::Pass).unwrap();
    }
    assert!(used);
    pass_windows(&mut d);
    // 0 ATK against 2600: the Skull is destroyed, and Sanga's ATK is back.
    assert_eq!(monster(&d, 1, 0), None);
    assert_eq!(monster(&d, 0, 0), Some(SANGA));
}

#[test]
fn blast_juggler_tributes_itself_in_the_standby_phase() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, BLAST_JUGGLER, Position::FaceUpAttack);
    place(&mut d, 1, 0, KAGEMUSHA, Position::FaceUpAttack);
    place(&mut d, 1, 1, MYSTIC_LAMP, Position::FaceUpAttack);
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Standby);
    assert!(use_trigger(&mut d));
    assert_eq!(monster(&d, 0, 0), None);
    assert_eq!(monster(&d, 1, 0), None);
    assert_eq!(monster(&d, 1, 1), None);
}

#[test]
fn tribute_to_the_doomed_discards_as_its_cost() {
    let mut d = duel(&[TRIBUTE_TO_THE_DOOMED, POT_OF_GREED]);
    place(&mut d, 1, 0, SUMMONED_SKULL, Position::FaceUpAttack);
    let opts = options_at(&d, hand_ref(&d, 0, TRIBUTE_TO_THE_DOOMED));
    assert_eq!(opts, vec![vec![hand_ref(&d, 0, POT_OF_GREED), CardRef::monster(1, 0)]]);
    activate(&mut d, TRIBUTE_TO_THE_DOOMED, opts[0].clone());
    // Paid on activation.
    assert!(d.players[0].hand.is_empty());
    pass_windows(&mut d);
    assert_eq!(monster(&d, 1, 0), None);
    assert!(d.players[0].graveyard.contains(&POT_OF_GREED));
}

#[test]
fn the_cheerful_coffin_stops_when_you_pass() {
    let mut d = duel(&[THE_CHEERFUL_COFFIN, SILVER_FANG, KAGEMUSHA, SUMMONED_SKULL]);
    activate(&mut d, THE_CHEERFUL_COFFIN, vec![]);
    pass_windows(&mut d);
    assert!(matches!(d.prompt().kind, PromptKind::Pick { .. }));
    d.apply(Action::Pick { card: hand_ref(&d, 0, KAGEMUSHA) }).unwrap();
    d.apply(Action::Pass).unwrap();
    pass_windows(&mut d);
    assert_eq!(d.players[0].hand.len(), 2);
    assert!(d.players[0].graveyard.contains(&KAGEMUSHA));
}

#[test]
fn change_of_heart_gives_the_monster_back_in_the_end_phase() {
    let mut d = duel(&[CHANGE_OF_HEART]);
    place(&mut d, 1, 0, SUMMONED_SKULL, Position::FaceUpAttack);
    activate(&mut d, CHANGE_OF_HEART, vec![CardRef::monster(1, 0)]);
    pass_windows(&mut d);
    // Taken into its new controller's free zone (filled from the center).
    let held = |d: &Duel, p: PlayerId| (0..5).any(|z| monster(d, p, z) == Some(SUMMONED_SKULL));
    assert!(held(&d, 0) && !held(&d, 1));
    next_turn(&mut d, Phase::Main1);
    assert!(held(&d, 1) && !held(&d, 0));
}

#[test]
fn anti_raigeki_turns_raigeki_back() {
    let mut d = duel(&[]);
    set_trap(&mut d, 0, 0, ANTI_RAIGEKI);
    place(&mut d, 0, 0, SILVER_FANG, Position::FaceUpAttack);
    place(&mut d, 1, 0, SUMMONED_SKULL, Position::FaceUpAttack);
    next_turn(&mut d, Phase::Main1);
    d.players[1].hand = vec![RAIGEKI].into();
    d.apply(Action::Activate { source: CardRef::hand(1, 0), targets: vec![] }).unwrap();
    let trap = CardRef::spell_trap(0, 0);
    assert_eq!(options_at(&d, trap), vec![Vec::<CardRef>::new()]);
    d.apply(Action::Activate { source: trap, targets: vec![] }).unwrap();
    pass_windows(&mut d);
    assert_eq!(monster(&d, 0, 0), Some(SILVER_FANG));
    assert_eq!(monster(&d, 1, 0), None);
}

#[test]
fn fake_trap_is_destroyed_in_place_of_a_trap() {
    let mut d = duel(&[]);
    set_trap(&mut d, 0, 0, FAKE_TRAP);
    set_trap(&mut d, 0, 1, TRAP_HOLE);
    place(&mut d, 1, 0, REAPER_OF_THE_CARDS, Position::FaceDownDefense);
    next_turn(&mut d, Phase::Main1);
    // Their Reaper of the Cards flips and targets Trap Hole.
    d.apply(Action::FlipSummon { zone: 0 }).unwrap();
    pass_windows(&mut d);
    let PromptKind::ChooseTargets { source } = d.prompt().kind else { panic!("Reaper's FLIP effect") };
    d.apply(Action::Activate { source, targets: vec![CardRef::spell_trap(0, 1)] }).unwrap();
    let fake = CardRef::spell_trap(0, 0);
    assert_eq!(options_at(&d, fake), vec![Vec::<CardRef>::new()]);
    d.apply(Action::Activate { source: fake, targets: vec![] }).unwrap();
    pass_windows(&mut d);
    assert_eq!(d.players[0].spell_traps[1].as_ref().map(|f| f.card), Some(TRAP_HOLE));
    assert!(d.players[0].spell_traps[0].is_none());
    assert!(d.players[0].graveyard.contains(&FAKE_TRAP));
}

#[test]
fn larvae_moth_is_summoned_by_tributing_a_cocooned_petit_moth() {
    let mut d = duel(&[LARVAE_MOTH]);
    place(&mut d, 0, 0, PETIT_MOTH, Position::FaceUpAttack);
    d.players[0].spell_traps[0] = Some(FieldCard::new(COCOON_OF_EVOLUTION, Position::FaceUpAttack, 0));
    d.players[0].spell_traps[0].as_mut().unwrap().equipped_to = d.tracked(CardRef::monster(0, 0));
    let source = hand_ref(&d, 0, LARVAE_MOTH);
    // Not yet 2 turns.
    d.players[0].spell_traps[0].as_mut().unwrap().equip_turns = 1;
    assert!(options_at(&d, source).is_empty());
    d.players[0].spell_traps[0].as_mut().unwrap().equip_turns = 2;
    assert_eq!(options_at(&d, source), vec![vec![CardRef::monster(0, 0)]]);
    assert!(!d.legal_actions().iter().any(|a| matches!(a, Action::NormalSummon { .. })));
    d.apply(Action::Activate { source, targets: vec![CardRef::monster(0, 0)] }).unwrap();
    if matches!(d.prompt().kind, PromptKind::ChoosePosition { .. }) {
        d.apply(Action::ChoosePosition { defense: false }).unwrap();
    }
    pass_windows(&mut d);
    assert!((0..5).any(|z| monster(&d, 0, z) == Some(LARVAE_MOTH)));
    assert!(d.players[0].graveyard.contains(&PETIT_MOTH));
}
