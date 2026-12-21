//! EX Starter Box's own cards as YGOScript:
//! `core/scripts/series1/ex_starter_box/`. Beyond Spell of Mask:
//! `cannot_be_targeted(<filter>)` (Lord of D.), `grant_this_turn()` and
//! `from: granted;` with `monster_sent_to_graveyard(...)` (Last Will),
//! `no_battle_damage(..., until = end_of_turn)` and
//! `cannot_be_destroyed_by_battle(..., until = end_of_turn)` (Waboku), and
//! the `on_field` and `battle_destroyed` tests (Wall of Illusion).
use duel_core::action::AttackTarget;
use duel_core::engine::PromptKind;
use duel_core::event::Event;
use duel_core::state::FieldCard;
use duel_core::*;

const DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/data/cards");

const SILVER_FANG: CardId = 90357090; // 1200/800
const SUMMONED_SKULL: CardId = 70781052; // 2500/1200
const BLUE_EYES: CardId = 89631139; // 3000/2500 Dragon
const KURIBOH: CardId = 40640057; // 300/200
const CHANGE_OF_HEART: CardId = 4031928;

const LORD_OF_D: CardId = 17985575;
const FLUTE: CardId = 43973174;
const WALL_OF_ILLUSION: CardId = 13945283; // 1000/1850
const STERN_MYSTIC: CardId = 87557188;
const WABOKU: CardId = 12607053;
const LAST_WILL: CardId = 85602018;
const DIAN_KETO: CardId = 84257639;

fn db() -> CardDb {
    let mut db = CardDb::load(format!("{DIR}/cards.db")).unwrap();
    db.load_scripts_from(DIR).unwrap();
    db
}

/// Player 0 in Main Phase 1 of turn 1 holding `hand`; player 1's hand is
/// empty.
fn duel(hand: &[CardId]) -> Duel {
    seeded(hand, DuelConfig::default().seed)
}

fn seeded(hand: &[CardId], seed: u64) -> Duel {
    let deck = vec![SILVER_FANG; 40];
    let (mut d, _) = Duel::new(db(), [deck.clone(), deck], DuelConfig { seed, ..DuelConfig::default() }).unwrap();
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

/// Activate the card in hand with its first choice ending in `targets`.
fn activate(d: &mut Duel, id: CardId, targets: Vec<CardRef>) {
    let source = hand_ref(d, 0, id);
    let opts = options_at(d, source);
    let targets = opts.into_iter().find(|o| o.ends_with(&targets)).expect("it can be activated");
    d.apply(Action::Activate { source, targets }).unwrap();
}

/// Pass every open window; a pick takes its first card, a question is
/// answered yes. The events.
fn pass_windows(d: &mut Duel) -> Vec<Event> {
    let mut ev = Vec::new();
    loop {
        match d.prompt().kind {
            PromptKind::Window { .. } => ev.extend(d.apply(Action::Pass).unwrap()),
            PromptKind::Pick { .. } => {
                let pick = d.legal_actions().into_iter().find(|a| matches!(a, Action::Pick { .. })).unwrap();
                ev.extend(d.apply(pick).unwrap());
            }
            PromptKind::Ask { .. } => ev.extend(d.apply(Action::Answer { yes: true }).unwrap()),
            PromptKind::ChoosePosition { .. } => ev.extend(d.apply(Action::ChoosePosition { defense: false }).unwrap()),
            PromptKind::CallCoin { .. } => ev.extend(d.apply(Action::CallCoin { heads: true }).unwrap()),
            _ => return ev,
        }
    }
}

/// Pass windows and use every trigger with its first choice.
fn run(d: &mut Duel) {
    pass_windows(d);
    while let PromptKind::ChooseTargets { source } = d.prompt().kind {
        let targets = options_at(d, source).into_iter().next().unwrap_or_default();
        d.apply(Action::Activate { source, targets }).unwrap();
        pass_windows(d);
    }
}

fn to_phase(d: &mut Duel, to: Phase) {
    while d.phase != to {
        run(d);
        d.apply(Action::NextPhase).unwrap();
    }
    run(d);
}

/// On to the next turn's phase `to`, using every trigger on the way.
fn next_turn(d: &mut Duel, to: Phase) {
    let turn = d.turn;
    while d.turn == turn {
        run(d);
        let a = if d.phase == Phase::End { Action::EndTurn } else { Action::NextPhase };
        d.apply(a).unwrap();
    }
    to_phase(d, to);
}

fn monster(d: &Duel, p: PlayerId, z: usize) -> Option<CardId> {
    d.players[p].monsters[z].as_ref().map(|m| m.card)
}

/// Player 0's turn 3, Main Phase 1 (so they can attack).
fn third_turn(hand: &[CardId]) -> Duel {
    let mut d = duel(&[]);
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main1);
    d.players[0].hand = hand.to_vec().into();
    d
}

#[test]
fn lord_of_d_keeps_dragons_on_the_field_from_being_targeted() {
    let mut d = duel(&[CHANGE_OF_HEART]);
    place(&mut d, 1, 0, BLUE_EYES, Position::FaceUpAttack);
    place(&mut d, 1, 1, SILVER_FANG, Position::FaceUpAttack);
    let targets = |d: &Duel| options_at(d, hand_ref(d, 0, CHANGE_OF_HEART)).into_iter().flatten().collect::<Vec<_>>();
    assert!(targets(&d).contains(&CardRef::monster(1, 0)));
    place(&mut d, 1, 2, LORD_OF_D, Position::FaceUpAttack);
    let now = targets(&d);
    assert!(!now.contains(&CardRef::monster(1, 0)), "the Dragon can't be targeted");
    assert!(now.contains(&CardRef::monster(1, 1)));
    // Face-down, Lord of D. does nothing.
    place(&mut d, 1, 2, LORD_OF_D, Position::FaceDownDefense);
    assert!(targets(&d).contains(&CardRef::monster(1, 0)));
}

#[test]
fn the_flute_needs_lord_of_d_and_summons_up_to_2_dragons() {
    let mut d = duel(&[FLUTE, BLUE_EYES, BLUE_EYES]);
    assert!(options_at(&d, hand_ref(&d, 0, FLUTE)).is_empty(), "no Lord of D.");
    place(&mut d, 1, 0, LORD_OF_D, Position::FaceUpAttack);
    activate(&mut d, FLUTE, vec![]);
    pass_windows(&mut d);
    assert_eq!(d.players[0].monsters.iter().flatten().filter(|m| m.card == BLUE_EYES).count(), 2);
}

#[test]
fn wall_of_illusion_returns_a_surviving_attacker_only() {
    // Its DEF holds: the attacker goes back to the hand.
    let mut d = third_turn(&[]);
    place(&mut d, 0, 0, SILVER_FANG, Position::FaceUpAttack);
    place(&mut d, 1, 0, WALL_OF_ILLUSION, Position::FaceUpDefense);
    to_phase(&mut d, Phase::Battle);
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Monster(0) }).unwrap();
    run(&mut d);
    assert_eq!(monster(&d, 0, 0), None);
    assert!(d.players[0].hand.contains(&SILVER_FANG));
    // In Attack Position it destroys a weaker attacker: that one is
    // destroyed, not returned.
    let mut d = third_turn(&[]);
    place(&mut d, 0, 0, KURIBOH, Position::FaceUpAttack);
    place(&mut d, 1, 0, WALL_OF_ILLUSION, Position::FaceUpAttack);
    to_phase(&mut d, Phase::Battle);
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Monster(0) }).unwrap();
    run(&mut d);
    assert!(d.players[0].graveyard.iter().any(|c| c == &KURIBOH));
    assert!(!d.players[0].hand.contains(&KURIBOH));
    // Destroyed itself, it still returns the attacker.
    let mut d = third_turn(&[]);
    place(&mut d, 0, 0, SUMMONED_SKULL, Position::FaceUpAttack);
    place(&mut d, 1, 0, WALL_OF_ILLUSION, Position::FaceUpAttack);
    to_phase(&mut d, Phase::Battle);
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Monster(0) }).unwrap();
    run(&mut d);
    assert!(d.players[1].graveyard.iter().any(|c| c == &WALL_OF_ILLUSION));
    assert!(d.players[0].hand.contains(&SUMMONED_SKULL));
}

#[test]
fn the_stern_mystic_reveals_every_face_down_card() {
    let mut d = third_turn(&[]);
    place(&mut d, 0, 0, STERN_MYSTIC, Position::FaceDownDefense);
    place(&mut d, 1, 0, SILVER_FANG, Position::FaceDownDefense);
    set_trap(&mut d, 1, 0, WABOKU);
    d.apply(Action::FlipSummon { zone: 0 }).unwrap();
    let mut ev = pass_windows(&mut d);
    while let PromptKind::ChooseTargets { source } = d.prompt().kind {
        let targets = options_at(&d, source).into_iter().next().unwrap_or_default();
        ev.extend(d.apply(Action::Activate { source, targets }).unwrap());
        ev.extend(pass_windows(&mut d));
    }
    assert!(ev.contains(&Event::Revealed { player: 1, card: SILVER_FANG }));
    assert!(ev.contains(&Event::Revealed { player: 1, card: WABOKU }));
    // Still face-down.
    assert!(d.players[1].monsters[0].as_ref().is_some_and(|m| !m.position.is_face_up()));
}

#[test]
fn dian_keto_gains_1000_lp() {
    let mut d = duel(&[DIAN_KETO]);
    let lp = d.players[0].lp;
    activate(&mut d, DIAN_KETO, vec![]);
    pass_windows(&mut d);
    assert_eq!(d.players[0].lp, lp + 1000);
}

#[test]
fn waboku_spares_its_player_and_their_monsters_for_the_turn() {
    let mut d = third_turn(&[]);
    place(&mut d, 0, 0, SILVER_FANG, Position::FaceUpAttack);
    place(&mut d, 0, 1, KURIBOH, Position::FaceUpAttack);
    place(&mut d, 1, 0, SILVER_FANG, Position::FaceUpAttack);
    place(&mut d, 1, 1, SUMMONED_SKULL, Position::FaceUpAttack);
    set_trap(&mut d, 0, 0, WABOKU);
    let source = CardRef::spell_trap(0, 0);
    let targets = options_at(&d, source).into_iter().next().expect("Waboku");
    d.apply(Action::Activate { source, targets }).unwrap();
    pass_windows(&mut d);
    let lp = d.players[0].lp;
    to_phase(&mut d, Phase::Battle);
    // Equal ATK: only the opponent's is destroyed.
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Monster(0) }).unwrap();
    run(&mut d);
    assert_eq!(monster(&d, 0, 0), Some(SILVER_FANG));
    assert_eq!(monster(&d, 1, 0), None);
    // Into a stronger monster: no damage, not destroyed.
    d.apply(Action::Attack { attacker: 1, target: AttackTarget::Monster(1) }).unwrap();
    run(&mut d);
    assert_eq!(monster(&d, 0, 1), Some(KURIBOH));
    assert_eq!(d.players[0].lp, lp);
}

/// The Activate actions for Last Will's granted summon (its card in the GY).
fn last_will_uses(d: &Duel) -> Vec<Vec<CardRef>> {
    let Some(k) = d.players[0].graveyard.iter().position(|c| c == &LAST_WILL) else { return Vec::new() };
    options_at(d, CardRef::grave(0, k))
}

#[test]
fn last_will_summons_once_after_a_monster_of_yours_goes_to_the_gy() {
    let mut d = duel(&[LAST_WILL, SUMMONED_SKULL]);
    place(&mut d, 0, 0, SILVER_FANG, Position::FaceUpAttack);
    activate(&mut d, LAST_WILL, vec![]);
    pass_windows(&mut d);
    // Nothing has gone to the GY yet.
    assert!(last_will_uses(&d).is_empty());
    // Silver Fang Tributed for Summoned Skull.
    let k = hand_ref(&d, 0, SUMMONED_SKULL).idx;
    d.apply(Action::NormalSummon { hand_idx: k, tributes: vec![0] }).unwrap();
    pass_windows(&mut d);
    let uses = last_will_uses(&d);
    assert_eq!(uses.len(), 1);
    let source = CardRef::grave(0, d.players[0].graveyard.iter().position(|c| c == &LAST_WILL).unwrap());
    let monsters = d.players[0].monsters.iter().flatten().count();
    let mut ev = d.apply(Action::Activate { source, targets: uses[0].clone() }).unwrap();
    ev.extend(pass_windows(&mut d));
    assert_eq!(d.players[0].monsters.iter().flatten().count(), monsters + 1);
    assert!(ev.contains(&Event::DeckShuffled { player: 0 }));
    // Once.
    assert!(last_will_uses(&d).is_empty());
}
