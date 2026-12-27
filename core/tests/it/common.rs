//! What the tests of the cards' scripts share: `use crate::common::*;`. A
//! file that needs one of these to do something else defines its own, which
//! hides this one there.
#![allow(dead_code)]
use std::sync::OnceLock;

use duel_core::action::AttackTarget;
use duel_core::engine::PromptKind;
use duel_core::event::Event;
use duel_core::state::FieldCard;
use duel_core::*;

const DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/data/cards");
const SILVER_FANG: CardId = 90357090;

/// The real cards, with their scripts.
pub fn db() -> CardDb {
    static DB: OnceLock<CardDb> = OnceLock::new();
    DB.get_or_init(|| CardDb::load(format!("{DIR}/cards.db")).unwrap()).clone()
}

/// A monster put in `p`'s zone.
pub fn place(d: &mut Duel, p: PlayerId, zone: usize, id: CardId, pos: Position) {
    d.players[p].monsters[zone] = Some(FieldCard::new(id, pos, 0));
}

/// A Spell or Trap Set in `p`'s zone before this turn.
pub fn set_trap(d: &mut Duel, p: PlayerId, zone: usize, id: CardId) {
    d.players[p].spell_traps[zone] = Some(FieldCard::new(id, Position::FaceDownDefense, 0));
}

/// The monster in `p`'s zone `z`.
pub fn monster(d: &Duel, p: PlayerId, z: usize) -> Option<CardId> {
    d.players[p].monsters[z].as_ref().map(|m| m.card)
}

/// The first copy of the card in `p`'s hand.
pub fn hand_ref(d: &Duel, p: PlayerId, id: CardId) -> CardRef {
    CardRef::hand(p, d.players[p].hand.iter().position(|&c| c == id).unwrap())
}

/// The target lists the card at `source` can be activated with.
pub fn options_at(d: &Duel, source: CardRef) -> Vec<Vec<CardRef>> {
    d.legal_actions()
        .into_iter()
        .filter_map(|a| match a {
            Action::Activate { source: s, targets } if s == source => Some(targets),
            _ => None,
        })
        .collect()
}

/// Player 0 in Main Phase 1 of turn 1 holding `hand`; both Decks are
/// Silver Fangs; player 1's hand is empty.
pub fn duel(hand: &[CardId]) -> Duel {
    seeded(hand, DuelConfig::default().seed)
}

/// [`duel`], with that seed.
pub fn seeded(hand: &[CardId], seed: u64) -> Duel {
    let deck = vec![SILVER_FANG; 40];
    let (mut d, _) = Duel::new(db(), [deck.clone(), deck], DuelConfig { seed, ..DuelConfig::default() }).unwrap();
    d.players[0].hand = hand.to_vec().into();
    d.players[1].hand.clear();
    while d.phase != Phase::Main1 {
        d.apply(Action::NextPhase).unwrap();
    }
    d
}

/// Pass every open window; a pick takes its first card (none: it stops
/// there), a question is answered yes, a coin is Heads, a declaration is the
/// first on the list. Stops at anything else. The events.
pub fn pass_windows(d: &mut Duel) -> Vec<Event> {
    let mut ev = Vec::new();
    loop {
        match d.prompt().kind {
            PromptKind::Window { .. } => ev.extend(d.apply(Action::Pass).unwrap()),
            PromptKind::Pick { .. } => {
                let pick = d.legal_actions().into_iter().find(|a| matches!(a, Action::Pick { .. })).unwrap_or(Action::Pass);
                ev.extend(d.apply(pick).unwrap());
            }
            PromptKind::Ask { .. } => ev.extend(d.apply(Action::Answer { yes: true }).unwrap()),
            PromptKind::ChoosePosition { .. } => ev.extend(d.apply(Action::ChoosePosition { defense: false }).unwrap()),
            PromptKind::ChoosePlayer { .. } => ev.extend(d.apply(Action::ChoosePlayer { opponent: false }).unwrap()),
            PromptKind::CallCoin { .. } => ev.extend(d.apply(Action::CallCoin { heads: true }).unwrap()),
            PromptKind::Declare { .. } if d.declare_options().is_some_and(|(_, o)| !o.is_empty()) => ev.extend(d.apply(Action::Declare { index: 0 }).unwrap()),
            _ => return ev,
        }
    }
}

/// The trigger waiting, if any: activate it with its first choice.
pub fn use_trigger(d: &mut Duel) -> bool {
    let PromptKind::ChooseTargets { source } = d.prompt().kind else { return false };
    let targets = options_at(d, source).into_iter().next().unwrap_or_default();
    d.apply(Action::Activate { source, targets }).unwrap();
    pass_windows(d);
    true
}

/// Pass windows and use every trigger with its first choice. The events.
pub fn run(d: &mut Duel) -> Vec<Event> {
    let mut ev = pass_windows(d);
    while let PromptKind::ChooseTargets { source } = d.prompt().kind {
        let targets = options_at(d, source).into_iter().next().unwrap_or_default();
        ev.extend(d.apply(Action::Activate { source, targets }).unwrap());
        ev.extend(pass_windows(d));
    }
    ev
}

/// On to this turn's phase `to`, using every trigger on the way.
pub fn to_phase(d: &mut Duel, to: Phase) {
    while d.phase != to {
        run(d);
        d.apply(Action::NextPhase).unwrap();
    }
    run(d);
}

/// On to the next turn's phase `to`, using every trigger on the way.
pub fn next_turn(d: &mut Duel, to: Phase) {
    let turn = d.turn;
    while d.turn == turn {
        run(d);
        let a = if d.phase == Phase::End { Action::EndTurn } else { Action::NextPhase };
        d.apply(a).unwrap();
    }
    to_phase(d, to);
}

/// Player 0's turn 3, Main Phase 1 (so they can attack).
pub fn third_turn(hand: &[CardId]) -> Duel {
    let mut d = duel(&[]);
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main1);
    d.players[0].hand = hand.to_vec().into();
    d
}

/// Activate the card in hand with its first choice ending in `targets`.
pub fn activate(d: &mut Duel, id: CardId, targets: Vec<CardRef>) {
    let source = hand_ref(d, 0, id);
    let opts = options_at(d, source);
    let targets = opts.into_iter().find(|o| o.ends_with(&targets)).expect("it can be activated");
    d.apply(Action::Activate { source, targets }).unwrap();
}

/// Pass windows until `source` can be activated with targets `pick`
/// takes, then activate it. Whether it was.
pub fn respond(d: &mut Duel, source: CardRef, pick: impl Fn(&[CardRef]) -> bool) -> bool {
    for _ in 0..20 {
        if let Some(targets) = options_at(d, source).into_iter().find(|t| pick(t)) {
            d.apply(Action::Activate { source, targets }).unwrap();
            return true;
        }
        match d.prompt().kind {
            PromptKind::Window { .. } => {
                d.apply(Action::Pass).unwrap();
            }
            _ => return false,
        }
    }
    false
}

/// A face-up Spell or Trap in `p`'s zone.
pub fn up(d: &mut Duel, p: PlayerId, zone: usize, id: CardId) {
    d.players[p].spell_traps[zone] = Some(FieldCard::new(id, Position::FaceUpAttack, 0));
}

/// The monsters `p` controls.
pub fn monsters(d: &Duel, p: PlayerId) -> Vec<CardId> {
    d.players[p].monsters.iter().flatten().map(|m| m.card).collect()
}

/// The zone where `p` controls this monster.
pub fn zone_of(d: &Duel, p: PlayerId, id: CardId) -> usize {
    d.players[p].monsters.iter().position(|m| m.as_ref().is_some_and(|m| m.card == id)).expect("they control it")
}

/// The ATK of the monster in `p`'s zone `z`.
pub fn atk(d: &Duel, p: PlayerId, z: usize) -> i32 {
    d.atk(CardRef::monster(p, z))
}

/// A copy of the card is in `p`'s GY.
pub fn in_grave(d: &Duel, p: PlayerId, id: CardId) -> bool {
    d.players[p].graveyard.iter().any(|&c| c == id)
}

/// Declare an attack on the monster in the opponent's zone `z`.
pub fn attack_monster(d: &mut Duel, attacker: usize, z: usize) {
    d.apply(Action::Attack { attacker, target: AttackTarget::Monster(z) }).unwrap();
}

/// What the monster in the turn player's zone can attack now.
pub fn attack_options(d: &Duel, attacker: usize) -> Vec<AttackTarget> {
    d.legal_actions()
        .into_iter()
        .filter_map(|a| match a {
            Action::Attack { attacker: x, target } if x == attacker => Some(target),
            _ => None,
        })
        .collect()
}

/// The Rogue data.
pub fn rogue_data() -> duel_core::rogue::RogueData {
    use duel_core::rogue::RogueData;
    static DATA: OnceLock<RogueData> = OnceLock::new();
    DATA.get_or_init(|| RogueData::load(concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/data/rogue")).unwrap()).clone()
}

/// Spirit Mode's data.
pub fn spirit_data() -> duel_core::rogue::RogueData {
    use duel_core::rogue::RogueData;
    const DATA_DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/data");
    static DATA: OnceLock<RogueData> = OnceLock::new();
    DATA.get_or_init(|| RogueData::load_spirit(format!("{DATA_DIR}/rogue"), format!("{DATA_DIR}/spirit")).unwrap()).clone()
}

/// The ids scripts may name: both modes'.
pub fn script_ids() -> duel_core::script::SigilIds {
    rogue_data().script_ids_with(&spirit_data())
}

/// The sigils and curses `ids`, as a Duel takes them (`DuelConfig::sigils`),
/// in that order: `frailty+` for a curse's amplified version. One with no
/// script fails the test.
pub fn sigil_cards(ids: &[&str]) -> Vec<SigilCard> {
    let (data, db) = (rogue_data(), db());
    let card = |id: &str| match data.sigil(id) {
        Some(s) => s.duel_card(&db),
        None => {
            let plain = id.trim_end_matches('+');
            data.curse(plain).unwrap_or_else(|| panic!("no sigil or curse {id}")).duel_card(&db, plain != id)
        }
    };
    ids.iter().map(|id| card(id).unwrap_or_else(|| panic!("{id} has no script"))).collect()
}

/// [`duel`] in turn 3, each player with those sigils and curses (see
/// [`sigil_cards`]).
pub fn sigil_duel(mine: &[&str], theirs: &[&str]) -> Duel {
    sigil_duel_of([sigil_cards(mine), sigil_cards(theirs)])
}

pub fn sigil_duel_of(sigils: [Vec<SigilCard>; 2]) -> Duel {
    let deck = vec![SILVER_FANG; 40];
    let cfg = DuelConfig { sigils, ..Default::default() };
    let (mut d, _) = Duel::new(db(), [deck.clone(), deck], cfg).unwrap();
    to_phase(&mut d, Phase::Main1);
    d.turn = 3;
    d
}

/// The ATK and DEF of the monster in `p`'s zone.
pub fn stats(d: &Duel, p: PlayerId, zone: usize) -> (i32, i32) {
    let r = CardRef::monster(p, zone);
    (d.atk(r), d.def(r))
}
