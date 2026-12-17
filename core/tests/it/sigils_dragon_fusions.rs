//! Rogue: the dragon fusion sigils (ygo-rogue-duelist's fused relics My
//! Pride and Soul and Overwhelming Power), against the real card database
//! and sigil data.

use std::sync::OnceLock;

use duel_core::action::AttackTarget;
use duel_core::engine::PromptKind;
use duel_core::rogue::*;
use duel_core::state::FieldCard;
use duel_core::*;

const DB_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/data/cards/cards.db");
const ROGUE_DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/data/rogue");

const SILVER_FANG: CardId = 90357090; // EARTH beast normal L3 1200/800
const CELTIC: CardId = 91152256; // EARTH warrior normal L4 1400/1200
const BEWD: CardId = 89631139; // LIGHT dragon normal L8 3000/2500
const REBD: CardId = 74677422; // DARK dragon normal L7 2400/2000
const SHINING: CardId = 53347303; // Blue-Eyes Shining Dragon: LIGHT, Special Summon only
const BURST_STREAM: CardId = 17655904; // mentions "Blue-Eyes White Dragon"
const DARK_HOLE: CardId = 53129443;
const CHANGE_OF_HEART: CardId = 4031928;
const NEGATE_ATTACK: CardId = 14315573;

fn db() -> CardDb {
    static DB: OnceLock<CardDb> = OnceLock::new();
    DB.get_or_init(|| CardDb::load(DB_PATH).unwrap()).clone()
}

fn data() -> RogueData {
    RogueData::load(ROGUE_DIR).unwrap()
}

/// A new duel, each side holding its `sigils` (and their stat boosts);
/// player 0's `deck` (its last card drawn first), Celtics for player 1.
fn fresh(sigils: [&[&str]; 2], deck: Vec<CardId>, first_player: PlayerId) -> Duel {
    let data = data();
    let cards: [Vec<SigilCard>; 2] = sigils.map(|s| s.iter().filter_map(|id| data.sigil(id).unwrap().duel_card()).collect());
    let boosts: [Vec<StatBoost>; 2] = sigils.map(|s| s.iter().flat_map(|id| data.sigil(id).unwrap().boosts()).collect());
    let cfg = DuelConfig { seed: 0, first_player, sigils: cards, boosts, ..Default::default() };
    Duel::new(db(), [deck, vec![CELTIC; 40]], cfg).unwrap().0
}

/// Main Phase 1 of turn 3, player 0's turn, both at 8,000 LP with empty
/// fields; player 0 with `hand` and `deck`.
fn duel(sigils: [&[&str]; 2], hand: &[CardId], deck: &[CardId]) -> Duel {
    let mut d = fresh(sigils, vec![SILVER_FANG; 40], 0);
    to_main1(&mut d, &[]);
    d.turn = 3;
    for p in 0..2 {
        d.players[p].lp = 8000;
        d.players[p].monsters = Default::default();
    }
    d.players[0].hand = hand.to_vec();
    d.players[0].deck = deck.to_vec();
    d
}

fn up(d: &mut Duel, p: PlayerId, zone: usize, id: CardId) {
    d.players[p].monsters[zone] = Some(FieldCard::new(id, Position::FaceUpAttack, 0));
}

fn on_field(d: &Duel, p: PlayerId) -> Vec<CardId> {
    d.players[p].monsters.iter().flatten().map(|m| m.card).collect()
}

fn mref(d: &Duel, p: PlayerId, id: CardId) -> CardRef {
    let z = d.players[p].monsters.iter().position(|m| m.as_ref().is_some_and(|m| m.card == id)).expect("on the field");
    CardRef::monster(p, z)
}

/// Play on until a player is idle: sigils' optional effects are used,
/// picks take the first card whose id is in `prefer` (else the first
/// offered), every other window passes.
fn settle(d: &mut Duel, prefer: &[CardId]) {
    for _ in 0..300 {
        let legal = d.legal_actions();
        if d.result.is_some() || (d.prompt().kind == PromptKind::Idle && legal.contains(&Action::NextPhase)) {
            return;
        }
        let sigil_use = legal.iter().find(|a| matches!(a, Action::Activate { source, .. } if source.loc == Location::Sigil)).cloned();
        let picks: Vec<&Action> = legal.iter().filter(|a| matches!(a, Action::Pick { .. })).collect();
        let pick = picks
            .iter()
            .find(|a| matches!(a, Action::Pick { card } if d.card_at(*card).is_some_and(|c| prefer.contains(&c))))
            .or(picks.first())
            .map(|a| (*a).clone());
        let a = sigil_use
            .or(pick)
            .or_else(|| legal.contains(&Action::Pass).then_some(Action::Pass))
            .unwrap_or_else(|| legal[0].clone());
        d.apply(a).unwrap();
    }
    panic!("never settled");
}

/// Play on to Main Phase 1 of the turn now.
fn to_main1(d: &mut Duel, prefer: &[CardId]) {
    for _ in 0..10 {
        settle(d, prefer);
        if d.phase == Phase::Main1 {
            return;
        }
        d.apply(Action::NextPhase).unwrap();
    }
    panic!("never got to Main Phase 1");
}

/// Activate `id` from player 0's hand with `targets`, then settle.
fn play(d: &mut Duel, id: CardId, targets: Vec<CardRef>, prefer: &[CardId]) {
    let idx = d.players[0].hand.iter().position(|&c| c == id).unwrap();
    d.apply(Action::Activate { source: CardRef::hand(0, idx), targets }).unwrap();
    settle(d, prefer);
}

fn ids(s: &[&str]) -> Vec<String> {
    s.iter().map(|s| s.to_string()).collect()
}

#[test]
fn the_dragon_sigils_fuse() {
    let data = data();
    let mut run = RogueRun::new(&data, 1);
    for s in ["dragon_crest", "blue_eyes_radiance", "twin_eyes"] {
        assert!(run.add_sigil(&data, s).is_none());
    }
    let f = run.add_sigil(&data, "dragons_claws").expect("fusion");
    assert_eq!(f.result, "my_pride_and_soul");
    assert_eq!(run.sigils, ids(&["my_pride_and_soul"]));

    let mut run = RogueRun::new(&data, 1);
    for s in ["titans_charge", "boss_monster"] {
        assert!(run.add_sigil(&data, s).is_none());
    }
    let f = run.add_sigil(&data, "dragon_lords_decree").expect("fusion");
    assert_eq!(f.result, "overwhelming_power");
    assert_eq!(run.sigils, ids(&["overwhelming_power"]));

    assert_eq!(data.sigil("my_pride_and_soul").unwrap().price, 395);
    assert_eq!(data.sigil("overwhelming_power").unwrap().price, 290);
}

/// Upstream: `my_pride_and_soul`, EVENT_STARTUP: a "Blue-Eyes" monster from
/// the Deck in Attack Position, then a card that mentions "Blue-Eyes White
/// Dragon" to the hand. Dragons gain 800 ATK/DEF.
#[test]
fn my_pride_and_soul_starts_the_duel_with_a_blue_eyes_and_a_search() {
    let mut deck = vec![BEWD, BURST_STREAM];
    deck.extend([SILVER_FANG; 38]);
    let mut d = fresh([&["my_pride_and_soul"], &[]], deck, 0);
    to_main1(&mut d, &[]);
    assert_eq!(on_field(&d, 0), vec![BEWD]);
    let bewd = mref(&d, 0, BEWD);
    assert_eq!(d.field_card(bewd).unwrap().position, Position::FaceUpAttack);
    assert_eq!((d.atk(bewd), d.def(bewd)), (3800, 3300));
    assert!(d.players[0].hand.contains(&BURST_STREAM));
    assert!(!d.players[0].deck.contains(&BURST_STREAM));
}

#[test]
fn my_pride_and_soul_starts_the_duel_going_second_too() {
    let mut deck = vec![BEWD];
    deck.extend([SILVER_FANG; 39]);
    let mut d = fresh([&["my_pride_and_soul"], &[]], deck, 1);
    settle(&mut d, &[]);
    assert_eq!(d.turn_player, 1);
    assert_eq!(on_field(&d, 0), vec![BEWD]);
}

#[test]
fn my_pride_and_soul_with_no_blue_eyes_only_searches() {
    let mut deck = vec![BURST_STREAM];
    deck.extend([SILVER_FANG; 39]);
    let mut d = fresh([&["my_pride_and_soul"], &[]], deck, 0);
    to_main1(&mut d, &[]);
    assert!(on_field(&d, 0).is_empty());
    assert!(d.players[0].hand.contains(&BURST_STREAM));
}

/// Whether player 1 is offered their Set Negate Attack when player 0's
/// monster attacks directly.
fn negate_attack_offered(sigil: &str) -> bool {
    let mut d = duel([&[sigil], &[]], &[], &[]);
    up(&mut d, 0, 0, BEWD);
    d.players[1].spell_traps[0] = Some(FieldCard::new(NEGATE_ATTACK, Position::FaceDownDefense, 0));
    while d.phase != Phase::Battle {
        d.apply(Action::NextPhase).unwrap();
    }
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Direct }).unwrap();
    let trap = CardRef::spell_trap(1, 0);
    for _ in 0..20 {
        let legal = d.legal_actions();
        if legal.iter().any(|a| matches!(a, Action::Activate { source, .. } if *source == trap)) {
            return true;
        }
        if !legal.contains(&Action::Pass) {
            return false;
        }
        d.apply(Action::Pass).unwrap();
    }
    false
}

#[test]
fn my_pride_and_soul_shuts_the_opponents_traps_in_your_battle_phase() {
    assert!(negate_attack_offered("dragon_crest"), "without it");
    assert!(!negate_attack_offered("my_pride_and_soul"));
}

/// Upstream: once per turn, a "Blue-Eyes" monster you control destroyed:
/// any LIGHT Dragon from the hand, Deck or Extra Deck, ignoring its
/// Summoning conditions. Here: when it is destroyed and sent to the GY
/// (the `monster_destroyed` event), not when it is banished.
#[test]
fn my_pride_and_soul_calls_a_light_dragon_once_per_turn() {
    let mut d = duel([&["my_pride_and_soul"], &[]], &[DARK_HOLE, DARK_HOLE], &[REBD, SHINING, BEWD]);
    up(&mut d, 0, 0, BEWD);
    play(&mut d, DARK_HOLE, vec![], &[SHINING]);
    assert_eq!(on_field(&d, 0), vec![SHINING], "Special Summon only: its conditions are ignored");
    // Once per turn: Blue-Eyes Shining Dragon destroyed calls nothing.
    play(&mut d, DARK_HOLE, vec![], &[BEWD]);
    assert!(on_field(&d, 0).is_empty());
}

#[test]
fn my_pride_and_soul_calls_no_dark_dragon() {
    let mut d = duel([&["my_pride_and_soul"], &[]], &[DARK_HOLE], &[REBD]);
    up(&mut d, 0, 0, BEWD);
    play(&mut d, DARK_HOLE, vec![], &[]);
    assert!(on_field(&d, 0).is_empty());
}

/// Upstream: `overwhelming_power`, your first Standby Phase: a Level 7 or
/// higher monster from the Deck (its own Summoning conditions apply).
#[test]
fn overwhelming_power_calls_a_level_7_in_your_first_standby_phase() {
    let mut deck = vec![SHINING, BEWD];
    deck.extend([SILVER_FANG; 38]);
    let mut d = fresh([&["overwhelming_power"], &[]], deck, 0);
    to_main1(&mut d, &[]);
    assert_eq!(on_field(&d, 0), vec![BEWD]);
}

/// Upstream: Boss Monster's negation, once per turn, then the targeted
/// monsters gain 500 ATK. Here, as Boss Monster: when the effect resolves.
#[test]
fn overwhelming_power_negates_targeting_once_per_turn_and_boosts() {
    let mut d = duel([&[], &["overwhelming_power"]], &[CHANGE_OF_HEART, CHANGE_OF_HEART], &[]);
    up(&mut d, 1, 0, BEWD);
    play(&mut d, CHANGE_OF_HEART, vec![CardRef::monster(1, 0)], &[]);
    assert_eq!(on_field(&d, 1), vec![BEWD]);
    assert_eq!(d.atk(CardRef::monster(1, 0)), 3500);
    assert_eq!(d.players[0].graveyard, vec![CHANGE_OF_HEART]);
    // Once per turn.
    play(&mut d, CHANGE_OF_HEART, vec![CardRef::monster(1, 0)], &[]);
    assert_eq!(on_field(&d, 0), vec![BEWD]);
}

#[test]
fn overwhelming_power_burns_the_destroyed_monsters_original_atk() {
    let mut d = duel([&["overwhelming_power"], &[]], &[], &[]);
    up(&mut d, 0, 0, BEWD);
    up(&mut d, 0, 1, REBD);
    up(&mut d, 1, 0, CELTIC);
    while d.phase != Phase::Battle {
        d.apply(Action::NextPhase).unwrap();
    }
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Monster(0) }).unwrap();
    settle(&mut d, &[]);
    assert_eq!(d.players[1].lp, 8000 - 1600 - 1400);
    assert_eq!(d.atk(CardRef::monster(0, 0)), 3500);
    assert_eq!(d.atk(CardRef::monster(0, 1)), 2900, "every Level 7 or higher");
}

#[test]
fn overwhelming_power_ignores_small_attackers() {
    let mut d = duel([&["overwhelming_power"], &[]], &[], &[]);
    up(&mut d, 0, 0, CELTIC);
    up(&mut d, 0, 1, BEWD);
    up(&mut d, 1, 0, SILVER_FANG);
    while d.phase != Phase::Battle {
        d.apply(Action::NextPhase).unwrap();
    }
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Monster(0) }).unwrap();
    settle(&mut d, &[]);
    assert_eq!(d.players[1].lp, 8000 - 200);
    assert_eq!(d.atk(CardRef::monster(0, 1)), 3000);
}
