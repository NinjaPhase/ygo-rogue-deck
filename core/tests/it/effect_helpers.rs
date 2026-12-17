//! Helpers shared by the effect tests of the pre-TLM imports
//! (starter_effects, tp_effects, promo_effects): a duel against the real
//! card database, placing cards, activating, resolving.

#![allow(dead_code)]

use duel_core::action::AttackTarget;
use duel_core::engine::PromptKind;
use duel_core::state::FieldCard;
use duel_core::*;

pub const DB_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/data/cards/cards.db");
/// EARTH beast 1200/800, Level 3, Normal: the filler of every Deck.
pub const SILVER_FANG: CardId = 90357090;

pub fn db() -> CardDb {
    CardDb::load(DB_PATH).unwrap()
}

/// Player 0 in Main Phase 1 of turn 1 holding `hand`; decks of Silver Fang
/// with `deck` (player 0's) at the bottom.
pub fn duel_with(hand: &[CardId], deck: &[CardId]) -> Duel {
    let mut mine = deck.to_vec();
    mine.extend(vec![SILVER_FANG; 40 - deck.len()]);
    let (mut d, _) = Duel::new(db(), [mine, vec![SILVER_FANG; 40]], DuelConfig::default()).unwrap();
    d.players[0].hand = hand.to_vec();
    while d.phase != Phase::Main1 {
        d.apply(Action::NextPhase).unwrap();
    }
    d
}

pub fn duel(hand: &[CardId]) -> Duel {
    duel_with(hand, &[])
}

pub fn place(d: &mut Duel, p: PlayerId, zone: usize, id: CardId, pos: Position) {
    d.players[p].monsters[zone] = Some(FieldCard::new(id, pos, 0));
}

pub fn up(d: &mut Duel, p: PlayerId, zone: usize, id: CardId) {
    place(d, p, zone, id, Position::FaceUpAttack);
}

/// A card set face-down in a Spell & Trap Zone before this turn.
pub fn set_card(d: &mut Duel, p: PlayerId, zone: usize, id: CardId) {
    d.players[p].spell_traps[zone] = Some(FieldCard::new(id, Position::FaceDownDefense, 0));
}

/// A face-up card in a Spell & Trap Zone (activated before this turn).
pub fn face_up(d: &mut Duel, p: PlayerId, zone: usize, id: CardId) {
    d.players[p].spell_traps[zone] = Some(FieldCard::new(id, Position::FaceUpAttack, 0));
}

pub fn hand_ref(d: &Duel, p: PlayerId, id: CardId) -> CardRef {
    CardRef::hand(p, d.players[p].hand.iter().position(|&c| c == id).unwrap())
}

pub fn activate(d: &mut Duel, id: CardId, targets: Vec<CardRef>) -> Vec<Event> {
    let source = hand_ref(d, 0, id);
    d.apply(Action::Activate { source, targets }).unwrap()
}

pub fn activate_at(d: &mut Duel, source: CardRef, targets: Vec<CardRef>) -> Vec<Event> {
    d.apply(Action::Activate { source, targets }).unwrap()
}

pub fn has_activation(d: &Duel, source: CardRef) -> bool {
    d.legal_actions().iter().any(|a| matches!(a, Action::Activate { source: s, .. } if *s == source))
}

/// Use the first way offered to activate `source`.
pub fn use_at(d: &mut Duel, source: CardRef) -> Vec<Event> {
    let a = d
        .legal_actions()
        .into_iter()
        .find(|a| matches!(a, Action::Activate { source: s, .. } if *s == source))
        .unwrap_or_else(|| panic!("{source:?} can't be used: {:?}", d.legal_actions()));
    d.apply(a).unwrap()
}

/// The targets offered for activating `source`.
pub fn options(d: &Duel, source: CardRef) -> Vec<Vec<CardRef>> {
    d.legal_actions()
        .into_iter()
        .filter_map(|a| match a {
            Action::Activate { source: s, targets } if s == source => Some(targets),
            _ => None,
        })
        .collect()
}

pub fn idle(d: &Duel) -> bool {
    d.prompt().kind == PromptKind::Idle
}

pub fn choosing(d: &Duel) -> bool {
    matches!(d.prompt().kind, PromptKind::ChooseTargets { .. } | PromptKind::Pick { .. })
}

pub fn declaring(d: &Duel) -> bool {
    matches!(d.prompt().kind, PromptKind::Declare { .. })
}

/// The cards offered by the pick asked now.
pub fn picks(d: &Duel) -> Vec<CardRef> {
    d.legal_actions()
        .into_iter()
        .filter_map(|a| match a {
            Action::Pick { card } => Some(card),
            _ => None,
        })
        .collect()
}

/// Make the declaration that reads `label`.
pub fn declare(d: &mut Duel, label: &str) -> Vec<Event> {
    assert!(declaring(d), "not declaring: {:?}", d.prompt().kind);
    let opts = d.declare_options();
    let v = opts.iter().find(|(_, l)| l == label).unwrap_or_else(|| panic!("no {label} in {opts:?}")).0;
    d.apply(Action::Declare { value: v }).unwrap()
}

/// Pass every window (but not a pick, declaration or coin call) until
/// something else is asked.
pub fn settle(d: &mut Duel) {
    for _ in 0..100 {
        if choosing(d) || declaring(d) || idle(d) || matches!(d.prompt().kind, PromptKind::CallCoin { .. }) {
            return;
        }
        d.apply(Action::Pass).unwrap();
    }
    panic!("never settled");
}

/// Resolve what is going on: pass every window, take the first pick and
/// declaration offered, until the duel is idle.
pub fn resolve(d: &mut Duel) -> Vec<Event> {
    let mut ev = Vec::new();
    for _ in 0..100 {
        if idle(d) {
            return ev;
        }
        let a = match d.prompt().kind {
            PromptKind::Pick { .. } => Action::Pick { card: picks(d)[0] },
            PromptKind::Declare { .. } => d.legal_actions()[0].clone(),
            PromptKind::CallCoin { .. } => Action::CallCoin { heads: true },
            // A trigger's targets: the first offered.
            PromptKind::ChooseTargets { .. } => d.legal_actions().into_iter().find(|a| matches!(a, Action::Activate { .. })).unwrap_or(Action::Pass),
            _ => Action::Pass,
        };
        ev.extend(d.apply(a).unwrap());
    }
    panic!("never settled");
}

/// Play on (passing every window, ending every turn) until `stop` holds.
pub fn play_until(d: &mut Duel, stop: impl Fn(&Duel) -> bool) -> Vec<Event> {
    let mut ev = Vec::new();
    for _ in 0..500 {
        if stop(d) {
            return ev;
        }
        let legal = d.legal_actions();
        let a = [Action::Pass, Action::NextPhase, Action::EndTurn]
            .into_iter()
            .find(|a| legal.contains(a))
            .or_else(|| legal.first().cloned())
            .expect("something to do");
        ev.extend(d.apply(a).unwrap());
    }
    panic!("never got there");
}

/// Play on to `phase` of turn `turn`, with its turn player to act.
pub fn to(d: &mut Duel, turn: u32, phase: Phase) {
    play_until(d, |d| d.turn == turn && d.phase == phase && d.prompt().player == d.turn_player);
}

/// Player 0's Battle Phase on turn 3 (monsters placed before can attack).
pub fn to_battle(d: &mut Duel) {
    d.turn = 3;
    while d.phase != Phase::Battle {
        d.apply(Action::NextPhase).unwrap();
    }
}

pub fn attack(d: &mut Duel, attacker: usize, target: AttackTarget) {
    d.apply(Action::Attack { attacker, target }).unwrap();
}

pub fn can_attack(d: &Duel, zone: usize) -> bool {
    d.legal_actions().iter().any(|a| matches!(a, Action::Attack { attacker, .. } if *attacker == zone))
}

pub fn monsters(d: &Duel, p: PlayerId) -> Vec<CardId> {
    d.players[p].monsters.iter().flatten().map(|m| m.card).collect()
}

pub fn summon(d: &mut Duel, id: CardId, tributes: Vec<usize>) {
    let hand_idx = d.players[0].hand.iter().position(|&c| c == id).unwrap();
    d.apply(Action::NormalSummon { hand_idx, tributes }).unwrap();
}

pub fn can_summon(d: &Duel, id: CardId, tributes: Vec<usize>) -> bool {
    let hand_idx = d.players[0].hand.iter().position(|&c| c == id).unwrap();
    d.legal_actions().contains(&Action::NormalSummon { hand_idx, tributes })
}

pub fn spell_traps(d: &Duel, p: PlayerId) -> Vec<CardId> {
    d.players[p].spell_traps.iter().flatten().map(|s| s.card).collect()
}

pub const M0: fn(usize) -> CardRef = |z| CardRef::monster(0, z);
pub const M1: fn(usize) -> CardRef = |z| CardRef::monster(1, z);
pub const ST0: fn(usize) -> CardRef = |z| CardRef::spell_trap(0, z);
pub const ST1: fn(usize) -> CardRef = |z| CardRef::spell_trap(1, z);
/// Answer the current pick prompt with `targets`.
pub fn pick(d: &mut Duel, targets: Vec<CardRef>) {
    match d.prompt().kind {
        PromptKind::ChooseTargets { source } => {
            d.apply(Action::Activate { source, targets }).unwrap();
        }
        PromptKind::Pick { .. } => {
            for card in targets {
                d.apply(Action::Pick { card }).unwrap();
            }
        }
        _ => panic!("not choosing: {:?}", d.prompt()),
    }
}

/// A face-down Defense Position monster (Set before this turn).
pub fn set_monster(d: &mut Duel, p: PlayerId, zone: usize, id: CardId) {
    place(d, p, zone, id, Position::FaceDownDefense);
}

/// A face-up Defense Position monster.
pub fn up_def(d: &mut Duel, p: PlayerId, zone: usize, id: CardId) {
    place(d, p, zone, id, Position::FaceUpDefense);
}

pub fn grave(d: &Duel, p: PlayerId) -> Vec<CardId> {
    d.players[p].graveyard.clone()
}

pub fn banished(d: &Duel, p: PlayerId) -> Vec<CardId> {
    d.players[p].banished.clone()
}

pub fn hand(d: &Duel, p: PlayerId) -> Vec<CardId> {
    d.players[p].hand.clone()
}

/// Every card `id` has effects, for each card of `set_code` (but `normals`).
pub fn every_card_has_effects(set_code: &str, normals: &[CardId]) -> usize {
    let db = db();
    let mut n = 0;
    for c in db.ids().into_iter().filter_map(|id| db.get(id)).filter(|c| c.set_code == set_code) {
        n += 1;
        assert_eq!(c.effects.is_empty(), normals.contains(&c.id), "{}", c.name);
    }
    n
}
