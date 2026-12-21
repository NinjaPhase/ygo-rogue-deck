//! OCG Premium Pack 3 (`core/scripts/series2/premium_pack_3/premium_pack_3.ygo`)
//! and the Dark Duel Stories Tokyo Dome attendance cards
//! (`core/scripts/series1/dltd/dltd.ygo`): Gate Guardian's summon
//! procedure, Black Magic Ritual and Magician of Black Chaos, and two
//! Fusion Monsters.

use duel_core::engine::PromptKind;
use duel_core::state::FieldCard;
use duel_core::*;

const DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/data/cards");

const GATE_GUARDIAN: CardId = 25833572;
const MAGICIAN_OF_BLACK_CHAOS: CardId = 30208479;
const BLACK_MAGIC_RITUAL: CardId = 76792184;
const BLUE_EYES_ULTIMATE_DRAGON: CardId = 23995346;
const METEOR_BLACK_DRAGON: CardId = 90660762;

const SANGA: CardId = 25955164;
const KAZEJIN: CardId = 62340868;
const SUIJIN: CardId = 98434877;
const BLUE_EYES: CardId = 89631139;
const RED_EYES: CardId = 74677422;
const METEOR_DRAGON: CardId = 64271667;
const POLYMERIZATION: CardId = 24094653;
const SILVER_FANG: CardId = 90357090; // Level 3
const CELTIC_GUARDIAN: CardId = 91152256; // Level 4
const FERAL_IMP: CardId = 41392891; // Level 4

fn db() -> CardDb {
    let mut db = CardDb::load(format!("{DIR}/cards.db")).unwrap();
    db.load_scripts_from(DIR).unwrap();
    db
}

/// Player 0 in Main Phase 1 of turn 1 holding `hand`.
fn duel(hand: &[CardId]) -> Duel {
    let (mut d, _) = Duel::new(db(), [vec![SILVER_FANG; 40], vec![SILVER_FANG; 40]], DuelConfig::default()).unwrap();
    d.players[0].hand = hand.to_vec().into();
    d.players[1].hand.clear();
    while d.phase != Phase::Main1 {
        d.apply(Action::NextPhase).unwrap();
    }
    d
}

fn place(d: &mut Duel, zone: usize, id: CardId, pos: Position) {
    d.players[0].monsters[zone] = Some(FieldCard::new(id, pos, 0));
}

fn hand_ref(d: &Duel, id: CardId) -> CardRef {
    CardRef::hand(0, d.players[0].hand.iter().position(|&c| c == id).unwrap())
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

fn pass_windows(d: &mut Duel) {
    while matches!(d.prompt().kind, PromptKind::Window { .. }) {
        d.apply(Action::Pass).unwrap();
    }
}

fn monster(d: &Duel, z: usize) -> Option<CardId> {
    d.players[0].monsters[z].as_ref().map(|m| m.card)
}

#[test]
fn the_cards_load() {
    let db = db();
    for id in [GATE_GUARDIAN, MAGICIAN_OF_BLACK_CHAOS, BLACK_MAGIC_RITUAL, BLUE_EYES_ULTIMATE_DRAGON, METEOR_BLACK_DRAGON] {
        assert!(!db.get(id).unwrap().unimplemented, "{id}");
    }
    assert_eq!(db.get(GATE_GUARDIAN).unwrap().effects[0].trigger, effects::Trigger::Procedure);
    assert_eq!(db.script(MAGICIAN_OF_BLACK_CHAOS).unwrap().special_only, [BLACK_MAGIC_RITUAL]);
    assert_eq!(db.script(BLACK_MAGIC_RITUAL).unwrap().effects[0].ritual, Some(MAGICIAN_OF_BLACK_CHAOS));
    for code in ["PP3", "DLTD"] {
        assert!(!db.set(code).unwrap().incomplete, "{code}");
    }
    assert_eq!(db.set("PP3").unwrap().cards.len(), 10);
    assert_eq!(db.set("DLTD").unwrap().cards.len(), 2);
}

#[test]
fn gate_guardian_tributes_the_three_guardians_face_down_too() {
    let mut d = duel(&[GATE_GUARDIAN]);
    place(&mut d, 0, SANGA, Position::FaceUpAttack);
    place(&mut d, 1, KAZEJIN, Position::FaceDownDefense);
    let source = hand_ref(&d, GATE_GUARDIAN);
    // Two of the three: no.
    assert!(options_at(&d, source).is_empty());
    assert!(!d.legal_actions().iter().any(|a| matches!(a, Action::NormalSummon { .. } | Action::SetMonster { .. })));
    // Three of the same isn't it either.
    place(&mut d, 2, SANGA, Position::FaceUpAttack);
    assert!(options_at(&d, source).is_empty());
    place(&mut d, 2, SUIJIN, Position::FaceDownDefense);
    let options = options_at(&d, source);
    assert_eq!(options.len(), 1);
    let mut picked = options[0].clone();
    picked.sort_by_key(|r| r.idx);
    assert_eq!(picked, vec![CardRef::monster(0, 0), CardRef::monster(0, 1), CardRef::monster(0, 2)]);
    d.apply(Action::Activate { source, targets: options[0].clone() }).unwrap();
    if matches!(d.prompt().kind, PromptKind::ChoosePosition { .. }) {
        d.apply(Action::ChoosePosition { defense: false }).unwrap();
    }
    pass_windows(&mut d);
    let at = (0..5).find(|&z| monster(&d, z) == Some(GATE_GUARDIAN)).expect("summoned");
    assert!(d.players[0].monsters[at].as_ref().unwrap().proper);
    for id in [SANGA, KAZEJIN, SUIJIN] {
        assert!(d.players[0].graveyard.contains(&id), "{id}");
    }
}

#[test]
fn gate_guardian_cant_tribute_a_guardian_in_the_hand() {
    let mut d = duel(&[GATE_GUARDIAN, SUIJIN]);
    place(&mut d, 0, SANGA, Position::FaceUpAttack);
    place(&mut d, 1, KAZEJIN, Position::FaceUpAttack);
    assert!(options_at(&d, hand_ref(&d, GATE_GUARDIAN)).is_empty());
}

#[test]
fn black_magic_ritual_summons_magician_of_black_chaos() {
    // Level 8: one Level 4 isn't enough.
    let mut d = duel(&[BLACK_MAGIC_RITUAL, MAGICIAN_OF_BLACK_CHAOS, FERAL_IMP]);
    let ritual = hand_ref(&d, BLACK_MAGIC_RITUAL);
    assert!(options_at(&d, ritual).is_empty());
    place(&mut d, 0, CELTIC_GUARDIAN, Position::FaceUpAttack);
    assert_eq!(options_at(&d, ritual), vec![Vec::<CardRef>::new()]);
    d.apply(Action::Activate { source: ritual, targets: vec![] }).unwrap();
    pass_windows(&mut d);
    assert_eq!(d.pick_ritual(), Some(8));
    d.apply(Action::Pick { card: CardRef::monster(0, 0) }).unwrap();
    d.apply(Action::Pick { card: hand_ref(&d, FERAL_IMP) }).unwrap();
    d.apply(Action::Pass).unwrap();
    d.apply(Action::ChoosePosition { defense: false }).unwrap();
    pass_windows(&mut d);
    let at = (0..5).find(|&z| monster(&d, z) == Some(MAGICIAN_OF_BLACK_CHAOS)).expect("summoned");
    assert!(d.players[0].monsters[at].as_ref().unwrap().proper);
    assert!(d.players[0].graveyard.contains(&CELTIC_GUARDIAN) && d.players[0].graveyard.contains(&FERAL_IMP));
    // It can't be Normal Summoned.
    let d = duel(&[MAGICIAN_OF_BLACK_CHAOS]);
    assert!(!d.legal_actions().iter().any(|a| matches!(a, Action::NormalSummon { .. } | Action::SetMonster { .. })));
}

#[test]
fn the_fusion_monsters_need_all_their_materials() {
    for (fusion, materials) in [
        (BLUE_EYES_ULTIMATE_DRAGON, vec![BLUE_EYES, BLUE_EYES, BLUE_EYES]),
        (METEOR_BLACK_DRAGON, vec![RED_EYES, METEOR_DRAGON]),
    ] {
        let (last, first) = materials.split_last().unwrap();
        let mut hand = vec![POLYMERIZATION];
        hand.extend(first);
        let mut d = duel(&hand);
        d.players[0].extra = vec![fusion].into();
        assert!(options_at(&d, hand_ref(&d, POLYMERIZATION)).is_empty(), "{fusion}: one short");
        d.players[0].hand.push(duel_core::pile::Card::from(*last));
        let options = options_at(&d, hand_ref(&d, POLYMERIZATION));
        assert_eq!(options.len(), 1, "{fusion}");
        assert_eq!(options[0].len(), materials.len() + 1, "the Fusion Monster and its materials");
    }
}
