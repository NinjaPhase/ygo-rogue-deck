//! The promos VB1 (`series1/vb1/vb1.ygo`), G3 (`series1/g3/g3.ygo`) and
//! G4J (`series2/g4j/g4j.ygo`) as YGOScript. Beyond G5: `attack_tribute`
//! (Panther Warrior), `direct_damage` and `last_battle_damage` (Sebek's
//! Blessing), `battled(equipped)` and `destroy_at_battle_end` (Sword of
//! Dragon's Soul), `negate_attack` (Negate Attack),
//! `take_control(..., until = battle_phase_end)` (Magical Arm Shield) and
//! `direct_attack_if` (Alligator's Sword Dragon).

use duel_core::engine::PromptKind;
use duel_core::state::FieldCard;
use duel_core::*;

const DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/data/cards");

const DOKURORIDER: CardId = 99721536; // Level 6
const REVIVAL_OF_DOKURORIDER: CardId = 31066283;
const PANTHER_WARRIOR: CardId = 42035044; // 2000 ATK
const SEBEKS_BLESSING: CardId = 22537443;
const SWORD_OF_DRAGONS_SOUL: CardId = 61405855;
const NEGATE_ATTACK: CardId = 14315573;
const MAGICAL_ARM_SHIELD: CardId = 96008713;
const ALLIGATORS_SWORD_DRAGON: CardId = 3366982;

const SILVER_FANG: CardId = 90357090; // EARTH, Level 3, 1200 ATK
const CELTIC_GUARDIAN: CardId = 91152256; // Warrior, 1400 ATK
const BLUE_EYES: CardId = 89631139; // Dragon, 3000 ATK, 2500 DEF
const MYSTICAL_ELF: CardId = 15025844; // LIGHT, 800 ATK, 2000 DEF

fn db() -> CardDb {
    let mut db = CardDb::load(format!("{DIR}/cards.db")).unwrap();
    db.load_scripts_from(DIR).unwrap();
    db
}

/// Player 0 in Main Phase 1 of turn 1 holding `hand`; both Decks are
/// Silver Fangs; player 1's hand is empty.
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

fn set_st(d: &mut Duel, p: PlayerId, zone: usize, id: CardId) {
    d.players[p].spell_traps[zone] = Some(FieldCard::new(id, Position::FaceDownDefense, 0));
}

fn monster(d: &Duel, p: PlayerId, z: usize) -> Option<CardId> {
    d.players[p].monsters[z].as_ref().map(|m| m.card)
}

fn monsters(d: &Duel, p: PlayerId) -> Vec<CardId> {
    d.players[p].monsters.iter().flatten().map(|m| m.card).collect()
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

fn attack_targets(d: &Duel, attacker: usize) -> Vec<AttackTarget> {
    d.legal_actions()
        .into_iter()
        .filter_map(|a| match a {
            Action::Attack { attacker: z, target } if z == attacker => Some(target),
            _ => None,
        })
        .collect()
}

/// Pass every window, use every trigger with its first targets, take the
/// first pick; stop at anything else.
fn run(d: &mut Duel) -> Vec<Event> {
    let mut events = Vec::new();
    for _ in 0..200 {
        let a = match d.prompt().kind {
            PromptKind::Window { .. } => Action::Pass,
            PromptKind::Pick { .. } => d.legal_actions().into_iter().find(|a| matches!(a, Action::Pick { .. })).unwrap_or(Action::Pass),
            PromptKind::ChooseTargets { source } => {
                Action::Activate { source, targets: options_at(d, source).into_iter().next().unwrap_or_default() }
            }
            _ => return events,
        };
        events.extend(d.apply(a).unwrap());
    }
    panic!("the duel never settled");
}

/// Player 0's Battle Phase on turn 3 (monsters placed before can attack).
fn to_battle(d: &mut Duel) {
    d.turn = 3;
    while d.phase != Phase::Battle {
        d.apply(Action::NextPhase).unwrap();
    }
    run(d);
}

/// Player 1's Battle Phase on turn 2, player 0's hand kept.
fn to_their_battle(d: &mut Duel) {
    let hand = d.players[0].hand.clone();
    while d.turn == 1 {
        run(d);
        let a = if d.phase == Phase::End { Action::EndTurn } else { Action::NextPhase };
        d.apply(a).unwrap();
    }
    while d.phase != Phase::Battle {
        run(d);
        d.apply(Action::NextPhase).unwrap();
    }
    run(d);
    d.players[0].hand = hand;
}

#[test]
fn the_promos_load() {
    let db = db();
    for id in [REVIVAL_OF_DOKURORIDER, PANTHER_WARRIOR, SEBEKS_BLESSING, SWORD_OF_DRAGONS_SOUL, NEGATE_ATTACK, MAGICAL_ARM_SHIELD, ALLIGATORS_SWORD_DRAGON] {
        assert!(!db.get(id).unwrap().effects.is_empty(), "{id}");
    }
    assert_eq!(db.script(DOKURORIDER).unwrap().special_only, [REVIVAL_OF_DOKURORIDER]);
    assert_eq!(db.script(REVIVAL_OF_DOKURORIDER).unwrap().effects[0].ritual, Some(DOKURORIDER));
}

#[test]
fn revival_of_dokurorider_ritual_summons_it() {
    let mut d = duel(&[REVIVAL_OF_DOKURORIDER, DOKURORIDER]);
    place(&mut d, 0, 0, SILVER_FANG, Position::FaceUpAttack);
    place(&mut d, 0, 1, SILVER_FANG, Position::FaceUpAttack);
    let rider = d.players[0].hand.iter().position(|&c| c == DOKURORIDER).unwrap();
    assert!(!d.legal_actions().contains(&Action::NormalSummon { hand_idx: rider, tributes: vec![0, 1] }), "only by its Ritual Spell");
    d.apply(Action::Activate { source: hand_ref(&d, 0, REVIVAL_OF_DOKURORIDER), targets: vec![] }).unwrap();
    while matches!(d.prompt().kind, PromptKind::Window { .. }) {
        d.apply(Action::Pass).unwrap();
    }
    assert_eq!(d.pick_ritual(), Some(6));
    d.apply(Action::Pick { card: CardRef::monster(0, 0) }).unwrap();
    d.apply(Action::Pick { card: CardRef::monster(0, 1) }).unwrap();
    d.apply(Action::Pass).unwrap();
    d.apply(Action::ChoosePosition { defense: false }).unwrap();
    run(&mut d);
    assert_eq!(monsters(&d, 0), vec![DOKURORIDER]);
    assert_eq!(d.players[0].graveyard.iter().filter(|&&c| c == SILVER_FANG).count(), 2);
}

#[test]
fn panther_warrior_tributes_a_monster_to_attack() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, PANTHER_WARRIOR, Position::FaceUpAttack);
    to_battle(&mut d);
    assert!(attack_targets(&d, 0).is_empty(), "nothing to Tribute");
    place(&mut d, 0, 1, SILVER_FANG, Position::FaceUpAttack);
    assert_eq!(attack_targets(&d, 0), vec![AttackTarget::Direct]);
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Direct }).unwrap();
    assert!(matches!(d.prompt().kind, PromptKind::Pick { card: PANTHER_WARRIOR }), "{:?}", d.prompt());
    assert_eq!(d.legal_actions(), vec![Action::Pick { card: CardRef::monster(0, 1) }], "the Tribute must be paid");
    let events = d.apply(Action::Pick { card: CardRef::monster(0, 1) }).unwrap();
    assert!(events.contains(&Event::Tribute { player: 0, card: SILVER_FANG }), "{events:?}");
    run(&mut d);
    assert_eq!(monster(&d, 0, 1), None);
    assert_eq!(d.players[1].lp, 8000 - 2000);
}

#[test]
fn sebeks_blessing_gains_the_direct_attacks_damage() {
    let mut d = duel(&[SEBEKS_BLESSING]);
    place(&mut d, 0, 0, SILVER_FANG, Position::FaceUpAttack);
    to_battle(&mut d);
    let blessing = hand_ref(&d, 0, SEBEKS_BLESSING);
    assert!(options_at(&d, blessing).is_empty(), "no damage yet");
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Direct }).unwrap();
    for _ in 0..20 {
        if !options_at(&d, blessing).is_empty() || !matches!(d.prompt().kind, PromptKind::Window { .. }) {
            break;
        }
        d.apply(Action::Pass).unwrap();
    }
    assert_eq!(d.players[1].lp, 8000 - 1200);
    d.apply(Action::Activate { source: blessing, targets: vec![] }).unwrap();
    run(&mut d);
    assert_eq!(d.players[0].lp, 8000 + 1200);
}

#[test]
fn sebeks_blessing_isnt_for_damage_through_a_monster() {
    let mut d = duel(&[SEBEKS_BLESSING]);
    place(&mut d, 0, 0, CELTIC_GUARDIAN, Position::FaceUpAttack);
    place(&mut d, 1, 0, SILVER_FANG, Position::FaceUpAttack);
    to_battle(&mut d);
    let blessing = hand_ref(&d, 0, SEBEKS_BLESSING);
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Monster(0) }).unwrap();
    for _ in 0..20 {
        assert!(options_at(&d, blessing).is_empty());
        if !matches!(d.prompt().kind, PromptKind::Window { .. }) {
            break;
        }
        d.apply(Action::Pass).unwrap();
    }
    assert_eq!(d.players[1].lp, 8000 - 200);
}

#[test]
fn sword_of_dragons_soul_destroys_a_dragon_it_battled_at_battle_phase_end() {
    let mut d = duel(&[SWORD_OF_DRAGONS_SOUL]);
    place(&mut d, 0, 0, CELTIC_GUARDIAN, Position::FaceUpAttack);
    place(&mut d, 0, 1, SILVER_FANG, Position::FaceUpAttack);
    place(&mut d, 1, 0, BLUE_EYES, Position::FaceUpDefense);
    let sword = hand_ref(&d, 0, SWORD_OF_DRAGONS_SOUL);
    assert_eq!(options_at(&d, sword), vec![vec![CardRef::monster(0, 0)]], "Warriors only");
    d.apply(Action::Activate { source: sword, targets: vec![CardRef::monster(0, 0)] }).unwrap();
    run(&mut d);
    assert_eq!(d.atk(CardRef::monster(0, 0)), 2100);
    to_battle(&mut d);
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Monster(0) }).unwrap();
    run(&mut d);
    assert_eq!(d.players[0].lp, 8000 - 400);
    assert_eq!(monster(&d, 1, 0), Some(BLUE_EYES), "till the Battle Phase ends");
    d.apply(Action::NextPhase).unwrap();
    run(&mut d);
    assert_eq!(monster(&d, 1, 0), None);
    assert!(d.players[1].graveyard.contains(&BLUE_EYES));
}

#[test]
fn negate_attack_stops_the_attack_and_the_battle_phase() {
    let mut d = duel(&[]);
    set_st(&mut d, 0, 0, NEGATE_ATTACK);
    place(&mut d, 1, 0, BLUE_EYES, Position::FaceUpAttack);
    to_their_battle(&mut d);
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Direct }).unwrap();
    assert_eq!(d.prompt().player, 0);
    let trap = CardRef::spell_trap(0, 0);
    let targets = options_at(&d, trap).into_iter().next().expect("Negate Attack can be used");
    assert_eq!(targets, vec![CardRef::monster(1, 0)]);
    let mut events = d.apply(Action::Activate { source: trap, targets }).unwrap();
    events.extend(run(&mut d));
    assert!(events.iter().any(|e| matches!(e, Event::AttackNegated { .. })), "{events:?}");
    assert_eq!(d.players[0].lp, 8000);
    assert_eq!(d.phase, Phase::Main2, "the Battle Phase is over");
}

#[test]
fn magical_arm_shield_takes_a_monster_to_be_attacked_instead() {
    let mut d = duel(&[]);
    set_st(&mut d, 0, 0, MAGICAL_ARM_SHIELD);
    place(&mut d, 0, 0, CELTIC_GUARDIAN, Position::FaceUpAttack);
    place(&mut d, 1, 0, SILVER_FANG, Position::FaceUpAttack);
    place(&mut d, 1, 1, MYSTICAL_ELF, Position::FaceUpDefense);
    to_their_battle(&mut d);
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Monster(0) }).unwrap();
    let trap = CardRef::spell_trap(0, 0);
    assert_eq!(options_at(&d, trap), vec![vec![CardRef::monster(1, 1)]], "not the attacker");
    d.apply(Action::Activate { source: trap, targets: vec![CardRef::monster(1, 1)] }).unwrap();
    run(&mut d);
    // Silver Fang (1200) hit the Elf's 2000 DEF.
    assert_eq!(d.players[1].lp, 8000 - 800);
    assert_eq!(d.players[0].lp, 8000);
    assert_eq!(monster(&d, 0, 0), Some(CELTIC_GUARDIAN));
    assert!(monsters(&d, 0).contains(&MYSTICAL_ELF), "ours for the Battle Phase");
    d.apply(Action::NextPhase).unwrap();
    run(&mut d);
    assert!(!monsters(&d, 0).contains(&MYSTICAL_ELF));
    assert!(monsters(&d, 1).contains(&MYSTICAL_ELF), "back at its end");
}

#[test]
fn alligators_sword_dragon_attacks_directly_past_earth_water_and_fire() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, ALLIGATORS_SWORD_DRAGON, Position::FaceUpAttack);
    place(&mut d, 1, 0, SILVER_FANG, Position::FaceUpAttack);
    place(&mut d, 1, 1, SILVER_FANG, Position::FaceDownDefense);
    to_battle(&mut d);
    assert!(attack_targets(&d, 0).contains(&AttackTarget::Direct), "only EARTH face-up");
    place(&mut d, 1, 2, MYSTICAL_ELF, Position::FaceUpAttack);
    assert!(!attack_targets(&d, 0).contains(&AttackTarget::Direct), "a LIGHT one too");
    d.players[1].monsters[0] = None;
    d.players[1].monsters[2] = None;
    assert!(!attack_targets(&d, 0).contains(&AttackTarget::Direct), "no face-up monster");
}
