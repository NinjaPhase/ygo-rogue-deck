//! Tournament Pack: 1st Season card effects, against the real card database.

use duel_core::engine::PromptKind;
use duel_core::state::FieldCard;
use duel_core::*;

const DB_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/data/cards/cards.db");

// Cards from earlier sets.
const SILVER_FANG: CardId = 90357090; // EARTH beast 1200/800, Level 3, Normal
const CELTIC: CardId = 91152256; // EARTH warrior 1400/1200, Level 4, Normal
const BEWD: CardId = 89631139; // LIGHT dragon 3000/2500, Level 8, Normal
const SKULL_MARINER: CardId = 5265750; // WATER warrior 1600/900
const DARKFIRE_SOLDIER: CardId = 5388481; // FIRE pyro 1700/1150
const FLYING_KAMAKIRI_2: CardId = 3134241; // WIND insect 1500/800
const FIREGRASS: CardId = 53293545; // EARTH plant, Normal
const DARK_HOLE: CardId = 53129443;
const RAIGEKI: CardId = 12580477;
const POT: CardId = 55144522;
const MIRROR_FORCE: CardId = 44095762;
const POLYMERIZATION: CardId = 24094653;
const GAIA: CardId = 6368038; // Gaia The Fierce Knight
const GAIA_DRAGON: CardId = 66889139; // Gaia + Curse of Dragon

// Tournament Pack: 1st Season.
const PATROL_ROBO: CardId = 76775123;
const WHITE_HOLE: CardId = 43487744;
const ELFS_LIGHT: CardId = 39897277;
const STEEL_SHELL: CardId = 2370081;
const BLUE_MEDICINE: CardId = 20871001;
const RAIMEI: CardId = 56260110;
const BURNING_SPEAR: CardId = 18937875;
const GUST_FAN: CardId = 55321970;
const GODDESS_THIRD_EYE: CardId = 53493204;
const BEASTKING_SWAMPS: CardId = 99426834;
const VERSAGO: CardId = 50259460;
const WODAN: CardId = 42883273; // 900/1200
const COCKROACH_KNIGHT: CardId = 33413638;

fn db() -> CardDb {
    CardDb::load(DB_PATH).unwrap()
}

/// Player 0 in Main Phase 1 of turn 1 holding `hand`; decks of Silver Fang.
fn duel(hand: &[CardId]) -> Duel {
    let (mut d, _) = Duel::new(db(), [vec![SILVER_FANG; 40], vec![SILVER_FANG; 40]], DuelConfig::default()).unwrap();
    d.players[0].hand = hand.to_vec();
    while d.phase != Phase::Main1 {
        d.apply(Action::NextPhase).unwrap();
    }
    d
}

fn place(d: &mut Duel, p: PlayerId, zone: usize, id: CardId, pos: Position) {
    d.players[p].monsters[zone] = Some(FieldCard::new(id, pos, 0));
}

/// A card set face-down in a Spell & Trap Zone before this turn.
fn set_card(d: &mut Duel, p: PlayerId, zone: usize, id: CardId) {
    d.players[p].spell_traps[zone] = Some(FieldCard::new(id, Position::FaceDownDefense, 0));
}

fn hand_ref(d: &Duel, p: PlayerId, id: CardId) -> CardRef {
    CardRef::hand(p, d.players[p].hand.iter().position(|&c| c == id).unwrap())
}

fn activate(d: &mut Duel, id: CardId, targets: Vec<CardRef>) -> Vec<Event> {
    let source = hand_ref(d, 0, id);
    d.apply(Action::Activate { source, targets }).unwrap()
}

fn has_activation(d: &Duel, source: CardRef) -> bool {
    d.legal_actions().iter().any(|a| matches!(a, Action::Activate { source: s, .. } if *s == source))
}

/// The targets offered for activating `source`.
fn options(d: &Duel, source: CardRef) -> Vec<Vec<CardRef>> {
    d.legal_actions()
        .into_iter()
        .filter_map(|a| match a {
            Action::Activate { source: s, targets } if s == source => Some(targets),
            _ => None,
        })
        .collect()
}

fn choosing(d: &Duel) -> bool {
    matches!(d.prompt().kind, PromptKind::ChooseTargets { .. } | PromptKind::Pick { .. })
}

fn idle(d: &Duel) -> bool {
    d.prompt().kind == PromptKind::Idle
}

/// Pass every window (but not a pick) until something else is asked.
fn settle(d: &mut Duel) -> Vec<Event> {
    let mut ev = Vec::new();
    for _ in 0..100 {
        if choosing(d) || idle(d) {
            return ev;
        }
        ev.extend(d.apply(Action::Pass).unwrap());
    }
    panic!("never settled");
}

/// Play on (passing every window, ending every turn) until `stop` holds;
/// the events on the way.
fn play_until(d: &mut Duel, stop: impl Fn(&Duel) -> bool) -> Vec<Event> {
    let mut ev = Vec::new();
    for _ in 0..500 {
        if stop(d) {
            return ev;
        }
        let legal = d.legal_actions();
        let a = [Action::Pass, Action::EndTurn, Action::NextPhase]
            .into_iter()
            .find(|a| legal.contains(a))
            .or_else(|| legal.first().cloned())
            .expect("something to do");
        ev.extend(d.apply(a).unwrap());
    }
    panic!("never got there");
}

fn monsters(d: &Duel, p: PlayerId) -> Vec<CardId> {
    d.players[p].monsters.iter().flatten().map(|m| m.card).collect()
}

const M0: fn(usize) -> CardRef = |z| CardRef::monster(0, z);
const M1: fn(usize) -> CardRef = |z| CardRef::monster(1, z);

// ---------------------------------------------------------------- spells

#[test]
fn blue_medicine_gains_400() {
    let mut d = duel(&[BLUE_MEDICINE]);
    activate(&mut d, BLUE_MEDICINE, vec![]);
    settle(&mut d);
    assert_eq!(d.players[0].lp, 8400);
}

#[test]
fn raimei_inflicts_300() {
    let mut d = duel(&[RAIMEI]);
    activate(&mut d, RAIMEI, vec![]);
    settle(&mut d);
    assert_eq!(d.players[1].lp, 7700);
}

#[test]
fn attribute_equips_give_400_atk_and_take_200_def() {
    for (equip, monster, other) in [
        (ELFS_LIGHT, BEWD, CELTIC),
        (STEEL_SHELL, SKULL_MARINER, CELTIC),
        (BURNING_SPEAR, DARKFIRE_SOLDIER, CELTIC),
        (GUST_FAN, FLYING_KAMAKIRI_2, CELTIC),
    ] {
        let mut d = duel(&[equip]);
        place(&mut d, 0, 0, monster, Position::FaceUpAttack);
        place(&mut d, 1, 0, other, Position::FaceUpAttack);
        let src = hand_ref(&d, 0, equip);
        assert_eq!(options(&d, src), vec![vec![M0(0)]], "only the right Attribute");
        let (atk, def) = (d.atk(M0(0)), d.def(M0(0)));
        activate(&mut d, equip, vec![M0(0)]);
        settle(&mut d);
        assert_eq!((d.atk(M0(0)), d.def(M0(0))), (atk + 400, def - 200), "{equip}");
    }
    // Either player's monster.
    let mut d = duel(&[ELFS_LIGHT]);
    place(&mut d, 1, 0, BEWD, Position::FaceUpAttack);
    assert_eq!(options(&d, hand_ref(&d, 0, ELFS_LIGHT)), vec![vec![M1(0)]]);
}

// ---------------------------------------------------------------- White Hole

#[test]
fn white_hole_spares_your_monsters_from_dark_hole() {
    let mut d = duel(&[DARK_HOLE]);
    place(&mut d, 0, 0, CELTIC, Position::FaceUpAttack);
    place(&mut d, 1, 0, BEWD, Position::FaceUpAttack);
    place(&mut d, 1, 1, SILVER_FANG, Position::FaceDownDefense);
    set_card(&mut d, 1, 0, WHITE_HOLE);
    activate(&mut d, DARK_HOLE, vec![]);
    assert_eq!(d.prompt().player, 1);
    assert!(has_activation(&d, CardRef::spell_trap(1, 0)));
    d.apply(Action::Activate { source: CardRef::spell_trap(1, 0), targets: vec![] }).unwrap();
    settle(&mut d);
    assert_eq!(monsters(&d, 1), vec![BEWD, SILVER_FANG]);
    assert!(monsters(&d, 0).is_empty());
    assert!(d.players[1].graveyard.contains(&WHITE_HOLE));
}

#[test]
fn white_hole_only_answers_dark_hole() {
    let mut d = duel(&[POT]);
    place(&mut d, 1, 0, BEWD, Position::FaceUpAttack);
    set_card(&mut d, 1, 0, WHITE_HOLE);
    activate(&mut d, POT, vec![]);
    assert!(!has_activation(&d, CardRef::spell_trap(1, 0)));
}

#[test]
fn white_hole_protection_ends_with_the_chain() {
    // Spared from Dark Hole, then destroyed by a later Raigeki as usual.
    let mut d = duel(&[DARK_HOLE, RAIGEKI]);
    place(&mut d, 1, 0, BEWD, Position::FaceUpAttack);
    set_card(&mut d, 1, 0, WHITE_HOLE);
    activate(&mut d, DARK_HOLE, vec![]);
    d.apply(Action::Activate { source: CardRef::spell_trap(1, 0), targets: vec![] }).unwrap();
    settle(&mut d);
    assert_eq!(monsters(&d, 1), vec![BEWD]);
    activate(&mut d, RAIGEKI, vec![]);
    settle(&mut d);
    assert!(monsters(&d, 1).is_empty());
}

// ---------------------------------------------------------------- monsters

#[test]
fn fusion_substitutes_stand_in_for_a_material() {
    for sub in [GODDESS_THIRD_EYE, BEASTKING_SWAMPS, VERSAGO] {
        // Gaia the Dragon Champion from Gaia + the substitute.
        let mut d = duel(&[POLYMERIZATION, GAIA, sub]);
        d.players[0].extra = vec![GAIA_DRAGON];
        let fusion = vec![CardRef::extra(0, 0), CardRef::hand(0, 1), CardRef::hand(0, 2)];
        assert!(d.legal_actions().contains(&Action::Activate { source: CardRef::hand(0, 0), targets: fusion.clone() }));
        d.apply(Action::Activate { source: CardRef::hand(0, 0), targets: fusion }).unwrap();
        settle(&mut d);
        assert_eq!(monsters(&d, 0), vec![GAIA_DRAGON], "{sub}");
        // Not both materials.
        let mut d = duel(&[POLYMERIZATION, sub, VERSAGO]);
        d.players[0].extra = vec![GAIA_DRAGON];
        assert!(!has_activation(&d, CardRef::hand(0, 0)), "{sub}");
    }
}

#[test]
fn wodan_gains_100_per_face_up_plant() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, WODAN, Position::FaceUpAttack);
    assert_eq!((d.atk(M0(0)), d.def(M0(0))), (900, 1200));
    place(&mut d, 0, 1, FIREGRASS, Position::FaceUpAttack);
    place(&mut d, 1, 0, FIREGRASS, Position::FaceUpAttack);
    place(&mut d, 1, 1, FIREGRASS, Position::FaceDownDefense);
    assert_eq!((d.atk(M0(0)), d.def(M0(0))), (1100, 1400), "face-up Plants on either side");
}

#[test]
fn cockroach_knight_goes_back_on_top_of_the_deck() {
    let mut d = duel(&[RAIGEKI]);
    place(&mut d, 1, 0, COCKROACH_KNIGHT, Position::FaceUpAttack);
    let deck = d.players[1].deck.len();
    activate(&mut d, RAIGEKI, vec![]);
    settle(&mut d);
    assert!(!d.players[1].graveyard.contains(&COCKROACH_KNIGHT));
    assert_eq!(d.players[1].deck.len(), deck + 1);
    assert_eq!(d.players[1].deck.last(), Some(&COCKROACH_KNIGHT), "on top");
}

#[test]
fn patrol_robo_looks_at_a_set_card_each_standby() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, PATROL_ROBO, Position::FaceUpAttack);
    set_card(&mut d, 1, 0, MIRROR_FORCE);
    let mut ev = play_until(&mut d, |d| d.turn == 3 && (choosing(d) || has_activation(d, M0(0))));
    if !choosing(&d) {
        ev.extend(d.apply(Action::Activate { source: M0(0), targets: vec![] }).unwrap());
    }
    if choosing(&d) {
        let a = d.legal_actions()[0].clone();
        ev.extend(d.apply(a).unwrap());
    }
    ev.extend(settle(&mut d));
    assert!(ev.iter().any(|e| matches!(e, Event::Revealed { card, .. } if *card == MIRROR_FORCE)), "{ev:?}");
    assert!(!d.players[1].spell_traps[0].as_ref().unwrap().position.is_face_up());
}
