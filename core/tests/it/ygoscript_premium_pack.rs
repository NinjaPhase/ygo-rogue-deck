//! OCG Premium Pack and Premium Pack 2 as YGOScript:
//! `core/scripts/series1/premium_pack/premium_pack.ygo`. Beyond Vol.6:
//! `call_coin()` and `if(<condition>, [ ... ], [ ... ])`, `*` and `/`,
//! `sum(atk, $out.1)` of destroyed monsters, `limit: once_per_turn` (each
//! copy), `set_atk(..., until = end_of_turn)`, `win(...)` in the hand
//! (Exodia), and `ritual_summon(...)` (Ritual Spells).

use duel_core::engine::PromptKind;
use duel_core::state::FieldCard;
use duel_core::*;

const DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/data/cards");

const TIME_WIZARD: CardId = 71625222;
const GODDESS_OF_WHIM: CardId = 67959180;
const EXODIA: CardId = 33396948;
const LEFT_ARM: CardId = 7902349;
const RIGHT_LEG: CardId = 8124921;
const LEFT_LEG: CardId = 44519536;
const RIGHT_ARM: CardId = 70903634;
const BLACK_LUSTER_SOLDIER: CardId = 5405694;
const BLACK_LUSTER_RITUAL: CardId = 55761792;
const ZERA_RITUAL: CardId = 81756897;
const THOUSAND_DRAGON: CardId = 41462083;
const BABY_DRAGON: CardId = 88819587;
const POLYMERIZATION: CardId = 24094653;

const SILVER_FANG: CardId = 90357090; // Level 3, 1200 ATK
const CELTIC_GUARDIAN: CardId = 91152256; // Level 4, 1400 ATK
const FERAL_IMP: CardId = 41392891; // Level 4, 1300 ATK
const BLUE_EYES: CardId = 89631139; // Level 8, 3000 ATK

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

fn place(d: &mut Duel, p: PlayerId, zone: usize, id: CardId) {
    d.players[p].monsters[zone] = Some(FieldCard::new(id, Position::FaceUpAttack, 0));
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

fn pass_windows(d: &mut Duel) {
    while matches!(d.prompt().kind, PromptKind::Window { .. }) {
        d.apply(Action::Pass).unwrap();
    }
}

fn monster(d: &Duel, p: PlayerId, z: usize) -> Option<CardId> {
    d.players[p].monsters[z].as_ref().map(|m| m.card)
}

/// Call Heads for the effect waiting on it; whether the coin came up
/// Heads (the call was right).
fn call_heads(d: &mut Duel) -> bool {
    assert!(matches!(d.prompt().kind, PromptKind::CallCoin { .. }), "{:?}", d.prompt());
    let events = d.apply(Action::CallCoin { heads: true }).unwrap();
    let toss = events.iter().find_map(|e| match e {
        Event::CoinToss { results, .. } => results.first().copied(),
        _ => None,
    });
    assert!(events.iter().any(|e| matches!(e, Event::CoinCalled { heads: true, .. })));
    toss.expect("the coin was tossed")
}

#[test]
fn premium_packs_cards_load() {
    let db = db();
    for id in [TIME_WIZARD, GODDESS_OF_WHIM, EXODIA, BLACK_LUSTER_RITUAL, ZERA_RITUAL] {
        assert_eq!(db.get(id).unwrap().effects.len(), 1, "{id}");
    }
    let wizard = &db.get(TIME_WIZARD).unwrap().effects[0];
    assert_eq!(wizard.trigger, effects::Trigger::Ignition);
    assert!(wizard.once_per_turn && !wizard.once_per_turn_by_name);
    assert_eq!(db.script(BLACK_LUSTER_SOLDIER).unwrap().special_only, [BLACK_LUSTER_RITUAL]);
    assert_eq!(db.script(BLACK_LUSTER_RITUAL).unwrap().effects[0].ritual, Some(BLACK_LUSTER_SOLDIER));
    assert!(db.script(EXODIA).unwrap().effects[0].win.is_some());
}

#[test]
fn time_wizard_destroys_their_side_or_yours_by_the_call() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, TIME_WIZARD);
    place(&mut d, 0, 1, CELTIC_GUARDIAN);
    place(&mut d, 1, 0, BLUE_EYES);
    let wizard = CardRef::monster(0, 0);
    assert_eq!(options_at(&d, wizard), vec![Vec::<CardRef>::new()]);
    d.apply(Action::Activate { source: wizard, targets: vec![] }).unwrap();
    pass_windows(&mut d);
    if call_heads(&mut d) {
        assert_eq!(monster(&d, 1, 0), None);
        assert_eq!(monster(&d, 0, 0), Some(TIME_WIZARD));
        assert_eq!(d.players[0].lp, 8000);
    } else {
        assert_eq!(monster(&d, 1, 0), Some(BLUE_EYES));
        assert_eq!((monster(&d, 0, 0), monster(&d, 0, 1)), (None, None));
        // Half of 500 + 1400, as they were face-up on the field.
        assert_eq!(d.players[0].lp, 8000 - 950);
    }
}

#[test]
fn time_wizard_is_once_per_turn_for_each_copy() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, TIME_WIZARD);
    place(&mut d, 0, 1, TIME_WIZARD);
    place(&mut d, 1, 0, SILVER_FANG);
    // Their monsters are safe this way whatever the call: a Set one is
    // still a monster, and stays face-down.
    d.apply(Action::Activate { source: CardRef::monster(0, 0), targets: vec![] }).unwrap();
    pass_windows(&mut d);
    let right = call_heads(&mut d);
    pass_windows(&mut d);
    if right {
        // The first copy is spent this turn; the other isn't.
        assert!(options_at(&d, CardRef::monster(0, 0)).is_empty());
        assert_eq!(options_at(&d, CardRef::monster(0, 1)), vec![Vec::<CardRef>::new()]);
    }
}

#[test]
fn goddess_of_whim_doubles_or_halves_its_atk_this_turn() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, GODDESS_OF_WHIM);
    let goddess = CardRef::monster(0, 0);
    d.apply(Action::Activate { source: goddess, targets: vec![] }).unwrap();
    pass_windows(&mut d);
    let right = call_heads(&mut d);
    pass_windows(&mut d);
    assert_eq!(d.atk(goddess), if right { 1900 } else { 475 });
    assert!(options_at(&d, goddess).is_empty(), "once per turn");
    // Their turn: back to 950.
    while d.turn == 1 {
        pass_windows(&mut d);
        let a = if d.phase == Phase::End { Action::EndTurn } else { Action::NextPhase };
        d.apply(a).unwrap();
    }
    assert_eq!(d.atk(goddess), 950);
}

#[test]
fn exodias_five_pieces_in_hand_win() {
    let mut d = duel(&[EXODIA, RIGHT_LEG, LEFT_LEG, RIGHT_ARM]);
    d.apply(Action::NextPhase).unwrap();
    assert!(!d.is_over(), "four pieces aren't enough");
    // The fifth piece comes in; checked after anything happens.
    d.players[0].hand.push(duel_core::pile::Card::from(LEFT_ARM));
    // The first turn has no Battle Phase: Main Phase 1 goes on to the End Phase.
    let a = if d.phase == Phase::End { Action::EndTurn } else { Action::NextPhase };
    d.apply(a).unwrap();
    assert_eq!(d.result, Some(DuelResult::Win { winner: 0, reason: WinReason::CardEffect }));
}

#[test]
fn a_ritual_spell_needs_its_monster_and_the_levels() {
    // Black Luster Soldier is Level 8: one Level 4 isn't enough.
    let mut d = duel(&[BLACK_LUSTER_RITUAL, BLACK_LUSTER_SOLDIER]);
    place(&mut d, 0, 0, CELTIC_GUARDIAN);
    assert!(options_at(&d, hand_ref(&d, 0, BLACK_LUSTER_RITUAL)).is_empty());
    // Two are (one from the hand).
    d.players[0].hand.push(duel_core::pile::Card::from(FERAL_IMP));
    assert_eq!(options_at(&d, hand_ref(&d, 0, BLACK_LUSTER_RITUAL)), vec![Vec::<CardRef>::new()]);
    // Without the Ritual Monster: nothing.
    d.players[0].hand.retain(|&c| c != BLACK_LUSTER_SOLDIER);
    assert!(options_at(&d, hand_ref(&d, 0, BLACK_LUSTER_RITUAL)).is_empty());
    // It can't be Normal Summoned.
    let d = duel(&[BLACK_LUSTER_SOLDIER]);
    assert!(!d.legal_actions().iter().any(|a| matches!(a, Action::NormalSummon { .. } | Action::SetMonster { .. })));
}

fn picks(d: &Duel) -> Vec<CardRef> {
    let mut out: Vec<CardRef> = d
        .legal_actions()
        .into_iter()
        .filter_map(|a| match a {
            Action::Pick { card } => Some(card),
            _ => None,
        })
        .collect();
    out.sort_by_key(|r| (r.loc == Location::Hand, r.idx));
    out
}

#[test]
fn black_luster_ritual_tributes_from_hand_and_field() {
    let mut d = duel(&[BLACK_LUSTER_RITUAL, BLACK_LUSTER_SOLDIER, FERAL_IMP]);
    place(&mut d, 0, 0, CELTIC_GUARDIAN);
    place(&mut d, 0, 1, SILVER_FANG);
    d.apply(Action::Activate { source: hand_ref(&d, 0, BLACK_LUSTER_RITUAL), targets: vec![] }).unwrap();
    pass_windows(&mut d);
    assert_eq!(d.pick_ritual(), Some(8));
    // Celtic Guardian + Feral Imp make 8 (4 + 4). Silver Fang (3) is in
    // no way to make 8: with both of them, it would be more than needed.
    let imp = hand_ref(&d, 0, FERAL_IMP);
    assert_eq!(picks(&d), vec![CardRef::monster(0, 0), imp]);
    assert!(!d.legal_actions().contains(&Action::Pass), "not done yet");
    // The UI's picks, before they are sent: taking one back is just not
    // sending it.
    assert_eq!(d.pick_allowed(&[CardRef::monster(0, 0)]), vec![imp]);
    assert!(d.pick_complete(&[CardRef::monster(0, 0), imp]));
    assert!(!d.pick_complete(&[CardRef::monster(0, 0)]));
    d.apply(Action::Pick { card: CardRef::monster(0, 0) }).unwrap();
    d.apply(Action::Pick { card: imp }).unwrap();
    // The Levels are made: it waits for Done.
    assert!(picks(&d).is_empty());
    assert_eq!(d.legal_actions(), vec![Action::Pass]);
    d.apply(Action::Pass).unwrap();
    // Then its position: nothing is Tributed till it's chosen.
    assert!(matches!(d.prompt().kind, PromptKind::ChoosePosition { monster: BLACK_LUSTER_SOLDIER, .. }), "{:?}", d.prompt());
    assert_eq!(monster(&d, 0, 0), Some(CELTIC_GUARDIAN));
    d.apply(Action::ChoosePosition { defense: true }).unwrap();
    pass_windows(&mut d);
    let at = (0..5).find(|&z| monster(&d, 0, z) == Some(BLACK_LUSTER_SOLDIER)).expect("summoned");
    let m = d.players[0].monsters[at].as_ref().unwrap();
    assert!(m.proper, "properly");
    assert_eq!(m.position, Position::FaceUpDefense);
    assert_eq!(monster(&d, 0, 1), Some(SILVER_FANG));
    assert!(d.players[0].graveyard.contains(&CELTIC_GUARDIAN) && d.players[0].graveyard.contains(&FERAL_IMP));
    assert!(d.players[0].hand.is_empty());
}

#[test]
fn a_ritual_takes_no_more_tributes_than_needed() {
    // Blue-Eyes (Level 8) alone makes 8: Celtic Guardian with it would be
    // more than needed, and alone it is short. Blue-Eyes is the only pick,
    // and still waits for Done.
    let mut d = duel(&[BLACK_LUSTER_RITUAL, BLACK_LUSTER_SOLDIER]);
    place(&mut d, 0, 0, CELTIC_GUARDIAN);
    place(&mut d, 0, 1, BLUE_EYES);
    d.apply(Action::Activate { source: hand_ref(&d, 0, BLACK_LUSTER_RITUAL), targets: vec![] }).unwrap();
    pass_windows(&mut d);
    assert_eq!(picks(&d), vec![CardRef::monster(0, 1)]);
    assert!(!d.pick_complete(&[CardRef::monster(0, 0), CardRef::monster(0, 1)]));
    d.apply(Action::Pick { card: CardRef::monster(0, 1) }).unwrap();
    assert!(matches!(d.prompt().kind, PromptKind::Pick { .. }));
    d.apply(Action::Pass).unwrap();
    d.apply(Action::ChoosePosition { defense: false }).unwrap();
    pass_windows(&mut d);
    assert_eq!(monster(&d, 0, 0), Some(CELTIC_GUARDIAN));
    assert!(d.players[0].graveyard.contains(&BLUE_EYES));
    let at = (0..5).find(|&z| monster(&d, 0, z) == Some(BLACK_LUSTER_SOLDIER)).expect("summoned");
    assert_eq!(d.players[0].monsters[at].as_ref().unwrap().position, Position::FaceUpAttack);
}

#[test]
fn a_ritual_spell_cant_be_used_with_the_monster_zones_full() {
    let mut d = duel(&[BLACK_LUSTER_RITUAL, BLACK_LUSTER_SOLDIER]);
    for z in 0..5 {
        place(&mut d, 0, z, CELTIC_GUARDIAN);
    }
    assert!(options_at(&d, hand_ref(&d, 0, BLACK_LUSTER_RITUAL)).is_empty());
    d.players[0].monsters[4] = None;
    assert_eq!(options_at(&d, hand_ref(&d, 0, BLACK_LUSTER_RITUAL)), vec![Vec::<CardRef>::new()]);
}

#[test]
fn thousand_dragon_fuses_now_time_wizard_is_scripted() {
    let mut d = duel(&[POLYMERIZATION, TIME_WIZARD, BABY_DRAGON]);
    d.players[0].extra = vec![THOUSAND_DRAGON].into();
    let poly = hand_ref(&d, 0, POLYMERIZATION);
    assert!(!options_at(&d, poly).is_empty());
}
