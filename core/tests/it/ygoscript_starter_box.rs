//! Starter Box: Theatrical Release as YGOScript:
//! `core/scripts/series1/starter_box/starter_box.ygo`. Beyond Vol.3: Polymerization
//! (`fusion_summon()`), Field Spells (`continuous: [ boost(...) ]`) and
//! Dragon Capture Jar (`lock_position`).

use duel_core::state::FieldCard;
use duel_core::*;

const DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/data/cards");

const POLYMERIZATION: CardId = 24094653;
const FOREST: CardId = 87430998;
const WASTELAND: CardId = 23424603;
const MOUNTAIN: CardId = 50913601;
const SOGEN: CardId = 86318356;
const UMI: CardId = 22702055;
const YAMI: CardId = 59197169;
const RAIGEKI: CardId = 12580477;
const MOOYAN_CURRY: CardId = 58074572;
const HINOTAMA: CardId = 46130346;
const REMOVE_TRAP: CardId = 51482758;
const DRAGON_CAPTURE_JAR: CardId = 50045299;
const TWO_PRONGED_ATTACK: CardId = 83887306;

const FLAME_MANIPULATOR: CardId = 34460851;
const MASAKI: CardId = 44287299;
const FLAME_SWORDSMAN: CardId = 45231177;
const BASIC_INSECT: CardId = 89091579; // insect 500
const SKULL_SERVANT: CardId = 32274490; // zombie 300
const BEWD: CardId = 89631139; // dragon 3000
const MASKED_CLOWN: CardId = 77581312; // warrior 500
const ROOT_WATER: CardId = 39004808; // fish 900
const HINOTAMA_SOUL: CardId = 96851799; // pyro 600
const MYSTERY_HAND: CardId = 62793020; // fiend 500
const KEY_MACE: CardId = 1929294; // fairy 400
const SERPENT_MARAUDER: CardId = 82742611; // reptile 700
const TRAP_HOLE: CardId = 4206964;
const SILVER_FANG: CardId = 90357090;

fn db() -> CardDb {
    let mut db = CardDb::load(format!("{DIR}/cards.db")).unwrap();
    db.load_scripts_from(DIR).unwrap();
    db
}

/// Player 0 in Main Phase 1 of turn 1 holding `hand`, `extra` in their
/// Extra Deck.
fn duel_with(hand: &[CardId], extra: &[CardId]) -> Duel {
    let cfg = DuelConfig { extra: [extra.to_vec(), vec![]], ..Default::default() };
    let (mut d, _) = Duel::new(db(), [vec![SILVER_FANG; 40], vec![SILVER_FANG; 40]], cfg).unwrap();
    d.players[0].hand = hand.to_vec().into();
    while d.phase != Phase::Main1 {
        d.apply(Action::NextPhase).unwrap();
    }
    d
}

fn duel(hand: &[CardId]) -> Duel {
    duel_with(hand, &[])
}

fn place(d: &mut Duel, p: PlayerId, zone: usize, id: CardId, pos: Position) {
    d.players[p].monsters[zone] = Some(FieldCard::new(id, pos, 0));
}

fn hand_ref(d: &Duel, id: CardId) -> CardRef {
    CardRef::hand(0, d.players[0].hand.iter().position(|&c| c == id).unwrap())
}

fn options(d: &Duel, source: CardRef) -> Vec<Vec<CardRef>> {
    d.legal_actions()
        .into_iter()
        .filter_map(|a| match a {
            Action::Activate { source: s, targets } if s == source => Some(targets),
            _ => None,
        })
        .collect()
}

#[test]
fn starter_boxs_cards_load_as_shells() {
    let db = db();
    for id in [
        POLYMERIZATION, FOREST, WASTELAND, MOUNTAIN, SOGEN, UMI, YAMI, RAIGEKI, MOOYAN_CURRY, HINOTAMA, REMOVE_TRAP, DRAGON_CAPTURE_JAR,
        TWO_PRONGED_ATTACK,
    ] {
        let c = db.get(id).unwrap();
        assert_eq!(c.effects.len(), 1, "{}", c.name);
        assert!(db.script(id).is_some(), "{}", c.name);
    }
    // The shells carry what the engine reads while the card is face-up.
    let lasting = |id| db.get(id).unwrap().effects[0].continuous.len();
    assert_eq!((lasting(FOREST), lasting(UMI), lasting(RAIGEKI), lasting(DRAGON_CAPTURE_JAR)), (1, 2, 0, 1));
    assert!(db.get(POLYMERIZATION).unwrap().effects[0].is_fusion());
    // The Fusion Monsters name their materials.
    assert_eq!(db.script(FLAME_SWORDSMAN).map(|s| s.materials.len()), Some(2));
}

#[test]
fn polymerization_fusion_summons_from_hand_and_field() {
    let mut d = duel_with(&[POLYMERIZATION, FLAME_MANIPULATOR], &[FLAME_SWORDSMAN]);
    let poly = hand_ref(&d, POLYMERIZATION);
    assert!(options(&d, poly).is_empty(), "no Masaki yet");
    place(&mut d, 0, 0, MASAKI, Position::FaceUpAttack);
    let fusion = vec![CardRef::extra(0, 0), CardRef::hand(0, 1), CardRef::monster(0, 0)];
    assert_eq!(options(&d, poly), vec![fusion.clone()]);
    let ev = d.apply(Action::Activate { source: poly, targets: fusion }).unwrap();
    assert!(ev.iter().any(|e| matches!(e, Event::FusionSummon { card: FLAME_SWORDSMAN, .. })));
    assert!(d.players[0].extra.is_empty());
    assert!(d.players[0].monsters.iter().flatten().any(|m| m.card == FLAME_SWORDSMAN && m.proper));
    for c in [FLAME_MANIPULATOR, MASAKI, POLYMERIZATION] {
        assert!(d.players[0].graveyard.contains(&c), "{c}");
    }
}

#[test]
fn each_field_spell_boosts_its_types_on_both_sides() {
    for (field, up, other) in [
        (FOREST, BASIC_INSECT, MASKED_CLOWN),
        (WASTELAND, SKULL_SERVANT, MASKED_CLOWN),
        (MOUNTAIN, BEWD, MASKED_CLOWN),
        (SOGEN, MASKED_CLOWN, BASIC_INSECT),
        (UMI, ROOT_WATER, MASKED_CLOWN),
        (YAMI, MYSTERY_HAND, MASKED_CLOWN),
    ] {
        let mut d = duel(&[field]);
        place(&mut d, 0, 0, up, Position::FaceUpAttack);
        place(&mut d, 1, 0, up, Position::FaceUpAttack);
        place(&mut d, 0, 1, other, Position::FaceUpAttack);
        let (a0, a1, o) = (d.atk(CardRef::monster(0, 0)), d.atk(CardRef::monster(1, 0)), d.atk(CardRef::monster(0, 1)));
        let src = hand_ref(&d, field);
        d.apply(Action::Activate { source: src, targets: vec![] }).unwrap();
        assert!(d.players[0].field_zone.is_some(), "{field} stays");
        assert_eq!(d.atk(CardRef::monster(0, 0)), a0 + 200, "{field}");
        assert_eq!(d.atk(CardRef::monster(1, 0)), a1 + 200, "{field}: theirs too");
        assert_eq!(d.atk(CardRef::monster(0, 1)), o, "{field}: not its Type");
    }
    // Umi and Yami also weaken.
    for (field, down) in [(UMI, HINOTAMA_SOUL), (YAMI, KEY_MACE)] {
        let mut d = duel(&[field]);
        place(&mut d, 0, 0, down, Position::FaceUpAttack);
        let (atk, def) = (d.atk(CardRef::monster(0, 0)), d.def(CardRef::monster(0, 0)));
        let src = hand_ref(&d, field);
        d.apply(Action::Activate { source: src, targets: vec![] }).unwrap();
        assert_eq!((d.atk(CardRef::monster(0, 0)), d.def(CardRef::monster(0, 0))), (atk - 200, def - 200), "{field}");
    }
}

#[test]
fn raigeki_mooyan_curry_and_hinotama() {
    let mut d = duel(&[RAIGEKI, HINOTAMA]);
    assert!(options(&d, hand_ref(&d, RAIGEKI)).is_empty(), "they have no monsters");
    place(&mut d, 0, 0, MASKED_CLOWN, Position::FaceUpAttack);
    place(&mut d, 1, 0, BEWD, Position::FaceUpAttack);
    place(&mut d, 1, 1, SKULL_SERVANT, Position::FaceDownDefense);
    let src = hand_ref(&d, RAIGEKI);
    d.apply(Action::Activate { source: src, targets: vec![] }).unwrap();
    assert!(d.players[1].monsters.iter().all(Option::is_none));
    assert!(d.players[0].monsters[0].is_some(), "only theirs");
    // Mooyan Curry asks who gains the LP: once them, once you.
    for (opponent, lp) in [(true, [8000, 8200]), (false, [8200, 8200])] {
        d.players[0].hand.push(duel_core::pile::Card::from(MOOYAN_CURRY));
        let src = hand_ref(&d, MOOYAN_CURRY);
        d.apply(Action::Activate { source: src, targets: vec![] }).unwrap();
        assert_eq!(d.prompt().kind, duel_core::engine::PromptKind::ChoosePlayer { card: MOOYAN_CURRY });
        assert_eq!(d.legal_actions().len(), 2);
        d.apply(Action::ChoosePlayer { opponent }).unwrap();
        assert_eq!([d.players[0].lp, d.players[1].lp], lp);
    }
    let src = hand_ref(&d, HINOTAMA);
    d.apply(Action::Activate { source: src, targets: vec![] }).unwrap();
    assert_eq!(d.players[1].lp, 7700);
}

#[test]
fn remove_trap_destroys_a_face_up_trap() {
    let mut d = duel(&[REMOVE_TRAP]);
    d.players[1].spell_traps[0] = Some(FieldCard::new(TRAP_HOLE, Position::FaceDownDefense, 0));
    assert!(options(&d, hand_ref(&d, REMOVE_TRAP)).is_empty(), "a Set Trap isn't face-up");
    d.players[1].spell_traps[1] = Some(FieldCard::new(DRAGON_CAPTURE_JAR, Position::FaceUpAttack, 0));
    let jar = CardRef::spell_trap(1, 1);
    assert_eq!(options(&d, hand_ref(&d, REMOVE_TRAP)), vec![vec![jar]]);
    let src = hand_ref(&d, REMOVE_TRAP);
    d.apply(Action::Activate { source: src, targets: vec![jar] }).unwrap();
    assert!(d.players[1].spell_traps[1].is_none() && d.players[1].graveyard.contains(&DRAGON_CAPTURE_JAR));
    assert!(d.players[1].spell_traps[0].is_some());
}

#[test]
fn dragon_capture_jar_holds_dragons_in_defense() {
    let mut d = duel(&[]);
    d.players[0].spell_traps[0] = Some(FieldCard::new(DRAGON_CAPTURE_JAR, Position::FaceDownDefense, 0));
    place(&mut d, 0, 0, MASKED_CLOWN, Position::FaceUpAttack);
    place(&mut d, 1, 0, BEWD, Position::FaceUpAttack);
    d.apply(Action::Activate { source: CardRef::spell_trap(0, 0), targets: vec![] }).unwrap();
    assert!(d.players[0].spell_traps[0].as_ref().is_some_and(|s| s.position.is_face_up()), "a Continuous Trap stays");
    assert_eq!(d.players[1].monsters[0].as_ref().unwrap().position, Position::FaceUpDefense);
    assert!(d.players[0].monsters[0].as_ref().unwrap().position.is_attack(), "not a Dragon");
}

#[test]
fn two_pronged_attack_destroys_2_of_yours_and_1_of_theirs() {
    let mut d = duel(&[]);
    d.players[0].spell_traps[0] = Some(FieldCard::new(TWO_PRONGED_ATTACK, Position::FaceDownDefense, 0));
    let trap = CardRef::spell_trap(0, 0);
    place(&mut d, 0, 0, MASKED_CLOWN, Position::FaceUpAttack);
    place(&mut d, 1, 0, BEWD, Position::FaceUpAttack);
    assert!(options(&d, trap).is_empty(), "only 1 of yours");
    place(&mut d, 0, 1, SERPENT_MARAUDER, Position::FaceUpAttack);
    let pick = vec![CardRef::monster(0, 0), CardRef::monster(0, 1), CardRef::monster(1, 0)];
    assert!(options(&d, trap).contains(&pick));
    d.apply(Action::Activate { source: trap, targets: pick }).unwrap();
    assert!(d.players[0].monsters.iter().all(Option::is_none));
    assert!(d.players[1].monsters[0].is_none() && d.players[1].graveyard.contains(&BEWD));
}
