//! Rogue: the rule sigils (ygo-rogue-duelist's relics that change the rules
//! for the whole duel), against the real card database and sigil data.

use std::sync::OnceLock;

use duel_core::effects::CardFilter;
use duel_core::engine::PromptKind;
use duel_core::rogue::*;
use duel_core::state::FieldCard;
use duel_core::*;

const DB_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/data/cards/cards.db");
const ROGUE_DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/data/rogue");

const SILVER_FANG: CardId = 90357090; // EARTH beast normal L3 1200/800
const CELTIC: CardId = 91152256; // EARTH warrior normal L4 1400/1200
const GIANT_SOLDIER: CardId = 13039848; // EARTH rock normal L3 1300/2000
const ASURA_PRIEST: CardId = 2134346; // LIGHT fairy Spirit L4
const MAN_EATER_BUG: CardId = 54652250; // FLIP: destroy 1 monster
const JUST_DESSERTS: CardId = 24068492; // Trap: 500 for each opponent's monster
const TRAP_HOLE: CardId = 4206964;
const ROYAL_DECREE: CardId = 51452091;
const OOKAZI: CardId = 19523799; // Spell: 800 damage
const SOGEN: CardId = 86318356; // Field Spell: Warriors +200/+200
const DARK_HOLE: CardId = 53129443;

fn db() -> CardDb {
    static DB: OnceLock<CardDb> = OnceLock::new();
    DB.get_or_init(|| CardDb::load(DB_PATH).unwrap()).clone()
}

fn data() -> RogueData {
    RogueData::load(ROGUE_DIR).unwrap()
}

/// A new duel (turn 1's Draw Phase), player 0 first, each side holding its
/// `sigils` (their boosts too).
fn start(sigils: [&[&str]; 2]) -> Duel {
    let data = data();
    let cards: [Vec<SigilCard>; 2] = sigils.map(|s| s.iter().filter_map(|id| data.sigil(id).unwrap().duel_card()).collect());
    let boosts: [Vec<StatBoost>; 2] = sigils.map(|s| s.iter().flat_map(|id| data.sigil(id).unwrap().boosts()).collect());
    let cfg = DuelConfig { seed: 0, first_player: 0, sigils: cards, boosts, ..Default::default() };
    Duel::new(db(), [vec![SILVER_FANG; 40], vec![CELTIC; 40]], cfg).unwrap().0
}

/// Main Phase 1 of turn 3, player 0's turn, both at 8,000 LP with empty
/// fields and GYs; player 0 with `hand`.
fn duel(sigils: [&[&str]; 2], hand: &[CardId]) -> Duel {
    let mut d = start(sigils);
    while d.phase != Phase::Main1 {
        d.apply(Action::NextPhase).unwrap();
    }
    settle(&mut d, false);
    d.turn = 3;
    for p in 0..2 {
        d.players[p].lp = 8000;
        d.players[p].monsters = Default::default();
        d.players[p].graveyard.clear();
        d.players[p].banished.clear();
    }
    d.players[0].hand = hand.to_vec();
    d
}

fn up(d: &mut Duel, p: PlayerId, zone: usize, id: CardId) {
    d.players[p].monsters[zone] = Some(FieldCard::new(id, Position::FaceUpAttack, 0));
}

fn down(d: &mut Duel, p: PlayerId, zone: usize, id: CardId) {
    d.players[p].monsters[zone] = Some(FieldCard::new(id, Position::FaceDownDefense, 0));
}

fn set_st(d: &mut Duel, p: PlayerId, zone: usize, id: CardId) {
    d.players[p].spell_traps[zone] = Some(FieldCard::new(id, Position::FaceDownDefense, 0));
}

/// The zone of player 0's `id`.
fn zone_of(d: &Duel, id: CardId) -> usize {
    d.players[0].monsters.iter().position(|m| m.as_ref().is_some_and(|m| m.card == id)).expect("on the field")
}

fn monsters(d: &Duel) -> usize {
    (0..2).map(|p| d.players[p].monsters.iter().flatten().count()).sum()
}

/// Play on until player 0 is idle: picks take the first offered, every
/// other window passes; sigils' optional effects are used when
/// `use_sigils`.
fn settle(d: &mut Duel, use_sigils: bool) -> Vec<Event> {
    let mut ev = Vec::new();
    for _ in 0..300 {
        let legal = d.legal_actions();
        if d.result.is_some() || (d.prompt().kind == PromptKind::Idle && legal.contains(&Action::NextPhase)) {
            return ev;
        }
        let sigil_use = legal
            .iter()
            .find(|a| use_sigils && matches!(a, Action::Activate { source, .. } if source.loc == Location::Sigil))
            .cloned();
        let a = sigil_use
            .or_else(|| legal.iter().find(|a| matches!(a, Action::Pick { .. })).cloned())
            .or_else(|| legal.contains(&Action::Pass).then_some(Action::Pass))
            .unwrap_or_else(|| legal[0].clone());
        ev.extend(d.apply(a).unwrap());
    }
    panic!("never settled");
}

/// Play on (passing) until Main Phase 1 of `turn`.
fn play_to_main1(d: &mut Duel, turn: u32) -> Vec<Event> {
    let mut ev = Vec::new();
    for _ in 0..100 {
        ev.extend(settle(d, true));
        if d.turn == turn && d.phase == Phase::Main1 {
            return ev;
        }
        ev.extend(d.apply(Action::NextPhase).unwrap());
    }
    panic!("never reached turn {turn}");
}

/// Player 0 activates `id` from their hand, then settles.
fn cast(d: &mut Duel, id: CardId) -> Vec<Event> {
    let idx = d.players[0].hand.iter().position(|&c| c == id).unwrap();
    let mut ev = d.apply(Action::Activate { source: CardRef::hand(0, idx), targets: vec![] }).unwrap();
    ev.extend(settle(d, false));
    ev
}

/// Player 0's Normal Summon of `id` (without Tributes) as `kind` picks it.
fn summon_action(d: &Duel, id: CardId, defense: bool) -> Option<Action> {
    let idx = d.players[0].hand.iter().position(|&c| c == id)?;
    d.legal_actions().into_iter().find(|a| match a {
        Action::NormalSummon { hand_idx, tributes } => !defense && *hand_idx == idx && tributes.is_empty(),
        Action::SummonDefense { hand_idx, tributes } => defense && *hand_idx == idx && tributes.is_empty(),
        _ => false,
    })
}

fn attribute(a: &str) -> CardFilter {
    CardFilter { attribute: Some(a.into()), ..Default::default() }
}

// ------------------------------------------------------------------ data

#[test]
fn the_rule_sigils_load_with_upstream_prices() {
    let data = data();
    for (id, price) in [
        ("traps_no_more", 300),
        ("spells_no_more", 300),
        ("solemn_relic", 150),
        ("tactical_espionage", 100),
        ("anime_rule_1", 55),
        ("deep_pockets", 70),
        ("disturbed_sleep", 80),
        ("dimensional_rift", 300),
        ("the_third_gate", 100),
        ("hot_deck", 100),
        ("restless_stone", 120),
        ("good_spirits", 80),
        ("mind_reader", 80),
        ("broke_mans_rulebook", 60),
        ("millennium_eye", 100),
        ("light_transplant", 90),
        ("dark_transplant", 90),
        ("fire_transplant", 90),
        ("water_transplant", 90),
        ("wind_transplant", 90),
        ("earth_transplant", 90),
    ] {
        let s = data.sigil(id).unwrap_or_else(|| panic!("no sigil {id}"));
        assert_eq!(s.price, price, "{id}");
        assert!(s.has_effects() && !s.has_boost(), "{id}");
    }
}

// ------------------------------------------------------------------ negation

/// Upstream: EFFECT_DISABLE on every Trap on the field and an
/// EVENT_CHAIN_SOLVING that negates every activated Trap effect, either
/// player's. Here: the same (`negate` and `negate_activated`); the
/// negated Trap still goes to the GY.
#[test]
fn traps_no_more_negates_every_trap() {
    let mut d = duel([&["traps_no_more"], &[]], &[]);
    up(&mut d, 1, 0, CELTIC);
    up(&mut d, 1, 1, CELTIC);
    set_st(&mut d, 0, 0, JUST_DESSERTS);
    d.apply(Action::Activate { source: CardRef::spell_trap(0, 0), targets: vec![] }).unwrap();
    settle(&mut d, false);
    assert_eq!(d.players[1].lp, 8000, "your own Trap is negated too");
    assert!(d.players[0].graveyard.contains(&JUST_DESSERTS));
    // A face-up Trap on the field: negated.
    d.players[1].spell_traps[0] = Some(FieldCard::new(ROYAL_DECREE, Position::FaceUpAttack, 0));
    assert!(d.negated_at(CardRef::spell_trap(1, 0)));
    // A Spell isn't.
    let mut d = duel([&["traps_no_more"], &[]], &[OOKAZI]);
    cast(&mut d, OOKAZI);
    assert_eq!(d.players[1].lp, 8000 - 800, "Spells still work");

    // Without it, Just Desserts deals 1000.
    let mut d = duel([&[], &[]], &[]);
    up(&mut d, 1, 0, CELTIC);
    up(&mut d, 1, 1, CELTIC);
    set_st(&mut d, 0, 0, JUST_DESSERTS);
    d.apply(Action::Activate { source: CardRef::spell_trap(0, 0), targets: vec![] }).unwrap();
    settle(&mut d, false);
    assert_eq!(d.players[1].lp, 7000);
}

/// Upstream: as Traps No More, for Spells. Here: the same; the sigils'
/// own effects (which the engine runs as Spell-like cards) are never
/// negated.
#[test]
fn spells_no_more_negates_every_spell_but_not_sigils() {
    let mut d = duel([&["spells_no_more", "eternal_flame"], &[]], &[OOKAZI]);
    cast(&mut d, OOKAZI);
    assert_eq!(d.players[1].lp, 8000);
    assert!(d.players[0].graveyard.contains(&OOKAZI));
    // A Field Spell on the field gives nothing.
    up(&mut d, 0, 0, CELTIC);
    d.players[0].field_zone = Some(FieldCard::new(SOGEN, Position::FaceUpAttack, 0));
    assert!(d.negated_at(CardRef::field_zone(0)));
    assert_eq!(d.atk(CardRef::monster(0, 0)), 1400);
    // Eternal Flame (a sigil) still burns in your End Phase.
    play_to_main1(&mut d, 4);
    assert_eq!(d.players[1].lp, 8000 - 200);

    let mut d = duel([&[], &[]], &[OOKAZI]);
    cast(&mut d, OOKAZI);
    assert_eq!(d.players[1].lp, 8000 - 800);
}

/// Upstream: at EVENT_CHAINING, the opponent's first negatable activation
/// (any card type) has its activation negated, once per Duel; copies spend
/// together. Here: the same; a negated Spell/Trap Card goes to the GY.
#[test]
fn solemn_relic_negates_the_opponents_first_activation_once() {
    // Player 1 holds it: player 0's first Ookazi is negated, not the second.
    let mut d = duel([&[], &["solemn_relic"]], &[OOKAZI, OOKAZI]);
    let ev = cast(&mut d, OOKAZI);
    let relic = d.players[1].sigils[0];
    assert!(
        ev.iter().any(|e| matches!(e, Event::Negated { card, by: Some(by), .. } if *card == OOKAZI && *by == relic)),
        "negated by the sigil: {ev:?}"
    );
    assert_eq!(d.players[1].lp, 8000);
    assert_eq!(d.players[0].graveyard, vec![OOKAZI]);
    assert!(d.players[0].spell_traps.iter().all(|s| s.is_none()));
    cast(&mut d, OOKAZI);
    assert_eq!(d.players[1].lp, 8000 - 800, "only once per Duel");

    // Your own activations aren't.
    let mut d = duel([&["solemn_relic"], &[]], &[OOKAZI]);
    cast(&mut d, OOKAZI);
    assert_eq!(d.players[1].lp, 8000 - 800);
}

// ------------------------------------------------------------------ summons

/// Whether player 1 gets to answer player 0's Normal Summon of a Celtic
/// Guardian with their Set Trap Hole.
fn trap_hole_offered(sigils: [&[&str]; 2]) -> bool {
    let mut d = duel(sigils, &[CELTIC]);
    set_st(&mut d, 1, 0, TRAP_HOLE);
    d.set_full_chain(1, true);
    let a = summon_action(&d, CELTIC, false).unwrap();
    d.apply(a).unwrap();
    let mut offered = false;
    for _ in 0..50 {
        let legal = d.legal_actions();
        if d.prompt().kind == PromptKind::Idle && legal.contains(&Action::NextPhase) {
            break;
        }
        if d.prompt().player == 1 && legal.iter().any(|a| matches!(a, Action::Activate { source, .. } if *source == CardRef::spell_trap(1, 0))) {
            offered = true;
        }
        let a = if legal.contains(&Action::Pass) { Action::Pass } else { legal[0].clone() };
        d.apply(a).unwrap();
    }
    offered
}

/// Upstream: Tactical Espionage Expert's chain limit (no Trap Card
/// activations until the chain ends) for every monster you Normal Summon.
/// Here: Eagle Eye's lock for each of them.
#[test]
fn tactical_espionage_stops_traps_answering_your_normal_summons() {
    assert!(trap_hole_offered([&[], &[]]));
    assert!(!trap_hole_offered([&["tactical_espionage"], &[]]));
    assert!(trap_hole_offered([&[], &["tactical_espionage"]]), "only the owner's summons");
}

/// Upstream: EFFECT_NORMAL_SUMMON_FACEUP_DEFENSE for the owner. Here: an
/// extra `SummonDefense` action beside each Normal Summon.
#[test]
fn anime_rule_1_normal_summons_in_face_up_defense() {
    let d = duel([&[], &[]], &[CELTIC]);
    assert!(summon_action(&d, CELTIC, true).is_none());

    let mut d = duel([&["anime_rule_1"], &[]], &[CELTIC, SILVER_FANG]);
    assert!(summon_action(&d, CELTIC, false).is_some(), "Attack Position still");
    let a = summon_action(&d, CELTIC, true).unwrap();
    d.apply(a).unwrap();
    settle(&mut d, false);
    let m = d.players[0].monsters[zone_of(&d, CELTIC)].as_ref().unwrap();
    assert_eq!((m.card, m.position, m.summoned_turn), (CELTIC, Position::FaceUpDefense, Some(3)));
    assert!(d.players[0].normal_summoned_this_turn);
    assert!(summon_action(&d, SILVER_FANG, true).is_none(), "it is the turn's Normal Summon");

    let d = duel([&[], &["anime_rule_1"]], &[CELTIC]);
    assert!(summon_action(&d, CELTIC, true).is_none(), "the opponent's sigil");
}

// ------------------------------------------------------------------ hands

/// Upstream: the hand size limit is 6 + 3 per copy. Here: the same.
#[test]
fn deep_pockets_raises_your_hand_size_limit_by_3() {
    let mut d = duel([&["deep_pockets"], &[]], &[CELTIC; 11]);
    play_to_main1(&mut d, 4);
    assert_eq!(d.players[0].hand.len(), 9);

    let mut d = duel([&[], &["deep_pockets"]], &[CELTIC; 11]);
    play_to_main1(&mut d, 4);
    assert_eq!(d.players[0].hand.len(), 6, "the opponent's sigil");
}

/// Upstream: the opening hand is 5 + 1. Here: the same.
#[test]
fn millennium_eye_adds_a_card_to_your_opening_hand() {
    let base = start([&[], &[]]);
    let d = start([&["millennium_eye"], &[]]);
    assert_eq!(d.players[0].hand.len(), base.players[0].hand.len() + 1);
    assert_eq!(d.players[1].hand.len(), base.players[1].hand.len());
}

/// Upstream: both players open with 1 card, whatever else adds to it
/// (Millennium Eye too). Here: the same.
#[test]
fn broke_mans_rulebook_opens_both_hands_with_1_card() {
    let base = start([&[], &[]]);
    let extra = base.players[0].hand.len() - 5;
    for sigils in [[&["broke_mans_rulebook"][..], &[][..]], [&["broke_mans_rulebook", "millennium_eye"][..], &[][..]]] {
        let d = start(sigils);
        assert_eq!(d.players[0].hand.len(), 1 + extra);
        assert_eq!(d.players[1].hand.len(), 1);
    }
    let d = start([&[], &["broke_mans_rulebook"]]);
    assert_eq!((d.players[0].hand.len(), d.players[1].hand.len()), (1 + extra, 1), "either side's");
}

/// Upstream: at the start of the owner's Standby Phase they pick 1 Set card
/// the opponent controls and Duel.ConfirmCards shows it to them. Here: the
/// pick, then the card is revealed (the duel screen shows it); it stays
/// Set.
#[test]
fn mind_reader_shows_you_a_set_card_in_your_standby_phase() {
    let mut d = duel([&["mind_reader"], &[]], &[]);
    set_st(&mut d, 1, 0, TRAP_HOLE);
    let revealed = |ev: &[Event]| ev.iter().any(|e| matches!(e, Event::Revealed { card, .. } if *card == TRAP_HOLE));
    let ev = play_to_main1(&mut d, 4);
    assert!(!revealed(&ev), "not in the opponent's Standby Phase");
    let ev = play_to_main1(&mut d, 5);
    assert!(revealed(&ev));
    let st = d.players[1].spell_traps[0].as_ref().unwrap();
    assert_eq!((st.card, st.position), (TRAP_HOLE, Position::FaceDownDefense), "it stays Set");

    // Nothing Set: nothing happens.
    let mut d = duel([&["mind_reader"], &[]], &[]);
    let ev = play_to_main1(&mut d, 5);
    assert!(!ev.iter().any(|e| matches!(e, Event::Revealed { .. })));
}

// ------------------------------------------------------------------ the field

/// Upstream: each End Phase, both players' face-down Defense monsters turn
/// face-up Attack, their FLIP effects activating. Here: the same.
#[test]
fn disturbed_sleep_flips_every_set_monster_in_each_end_phase() {
    let mut d = duel([&["disturbed_sleep"], &[]], &[]);
    down(&mut d, 0, 0, CELTIC);
    down(&mut d, 1, 0, CELTIC);
    play_to_main1(&mut d, 4);
    for p in 0..2 {
        assert_eq!(d.players[p].monsters[0].as_ref().unwrap().position, Position::FaceUpAttack);
    }
    // In the opponent's End Phase too, and FLIP effects activate.
    down(&mut d, 1, 1, MAN_EATER_BUG);
    let before = monsters(&d);
    play_to_main1(&mut d, 5);
    assert_eq!(monsters(&d), before - 1, "Man-Eater Bug's FLIP effect destroyed a monster");
    assert!(d.players[1].monsters.iter().flatten().all(|m| m.position == Position::FaceUpAttack));

    let mut d = duel([&[], &[]], &[]);
    down(&mut d, 0, 0, CELTIC);
    play_to_main1(&mut d, 4);
    assert_eq!(d.players[0].monsters[0].as_ref().unwrap().position, Position::FaceDownDefense);
}

/// Upstream: Macro Cosmos's EFFECT_TO_GRAVE_REDIRECT for both players.
/// Here: Banisher of the Light's `banish_instead_of_grave`.
#[test]
fn dimensional_rift_banishes_what_would_go_to_the_gy() {
    let mut d = duel([&["dimensional_rift"], &[]], &[OOKAZI, DARK_HOLE]);
    up(&mut d, 0, 0, CELTIC);
    up(&mut d, 1, 0, CELTIC);
    cast(&mut d, OOKAZI);
    cast(&mut d, DARK_HOLE);
    assert!(d.players[0].graveyard.is_empty() && d.players[1].graveyard.is_empty());
    let mut mine = d.players[0].banished.clone();
    mine.sort();
    let mut want = vec![OOKAZI, DARK_HOLE, CELTIC];
    want.sort();
    assert_eq!(mine, want);
    assert_eq!(d.players[1].banished, vec![CELTIC], "either player's");
}

/// Upstream: one count for the Duel of the non-Token cards that would go
/// to either GY; every third is banished. Here: the same.
#[test]
fn the_third_gate_banishes_every_third_card() {
    let mut d = duel([&["the_third_gate"], &[]], &[OOKAZI; 6]);
    for _ in 0..6 {
        cast(&mut d, OOKAZI);
    }
    assert_eq!(d.players[0].graveyard.len(), 4);
    assert_eq!(d.players[0].banished.len(), 2);

    // Either player's cards count: 2 Ookazi, then the opponent's monster.
    let mut d = duel([&["the_third_gate"], &[]], &[OOKAZI, OOKAZI, DARK_HOLE]);
    up(&mut d, 1, 0, CELTIC);
    cast(&mut d, OOKAZI);
    cast(&mut d, OOKAZI);
    cast(&mut d, DARK_HOLE);
    assert_eq!(d.players[1].banished, vec![CELTIC]);
    assert_eq!(d.players[0].graveyard, vec![OOKAZI, OOKAZI, DARK_HOLE]);

    let mut d = duel([&[], &[]], &[OOKAZI; 3]);
    for _ in 0..3 {
        cast(&mut d, OOKAZI);
    }
    assert_eq!(d.players[0].graveyard.len(), 3);
}

/// Upstream: each time the opponent draws (not during the opening hands),
/// they mill as many. Here: the same.
#[test]
fn hot_deck_mills_the_opponent_for_each_draw() {
    let mut d = duel([&["hot_deck"], &[]], &[]);
    let deck = d.players[1].deck.len();
    play_to_main1(&mut d, 4);
    assert_eq!(d.players[1].deck.len(), deck - 2, "the draw and 1 milled");
    assert_eq!(d.players[1].graveyard, vec![CELTIC]);
    // Your own draws aren't.
    let deck = d.players[0].deck.len();
    play_to_main1(&mut d, 5);
    assert_eq!(d.players[0].deck.len(), deck - 1);
    assert!(d.players[0].graveyard.is_empty());
}

/// Upstream: once per turn, a Rock monster the owner Summoned or Set this
/// turn may change position (or be Flip Summoned). Here: the same.
#[test]
fn restless_stone_lets_a_fresh_rock_change_position_once_per_turn() {
    let can_change = |d: &Duel, z: usize| {
        d.legal_actions().iter().any(|a| matches!(a, Action::ChangePosition { zone } | Action::FlipSummon { zone } if *zone == z))
    };
    let mut d = duel([&["restless_stone"], &[]], &[GIANT_SOLDIER]);
    let a = summon_action(&d, GIANT_SOLDIER, false).unwrap();
    d.apply(a).unwrap();
    settle(&mut d, false);
    let z = zone_of(&d, GIANT_SOLDIER);
    assert!(can_change(&d, z));
    d.apply(Action::ChangePosition { zone: z }).unwrap();
    settle(&mut d, false);
    assert_eq!(d.players[0].monsters[z].as_ref().unwrap().position, Position::FaceUpDefense);
    assert!(!can_change(&d, z), "once");

    // Once per turn: a second fresh Rock can't.
    let mut d = duel([&["restless_stone"], &[]], &[]);
    d.players[0].monsters[0] = Some(FieldCard::new(GIANT_SOLDIER, Position::FaceUpAttack, 3));
    d.players[0].monsters[1] = Some(FieldCard::new(GIANT_SOLDIER, Position::FaceDownDefense, 3));
    assert!(can_change(&d, 0) && can_change(&d, 1));
    d.apply(Action::FlipSummon { zone: 1 }).unwrap();
    settle(&mut d, false);
    assert!(!can_change(&d, 0));

    // Not other Types, and not without it.
    let mut d = duel([&["restless_stone"], &[]], &[]);
    d.players[0].monsters[0] = Some(FieldCard::new(CELTIC, Position::FaceUpAttack, 3));
    assert!(!can_change(&d, 0));
    let mut d = duel([&[], &["restless_stone"]], &[]);
    d.players[0].monsters[0] = Some(FieldCard::new(GIANT_SOLDIER, Position::FaceUpAttack, 3));
    assert!(!can_change(&d, 0));
}

/// Plays player 0's turn 3 to its end with a Normal Summoned Asura Priest;
/// Good Spirits' pick takes it when `send_back`, else passes.
fn asura_after_end_phase(sigils: [&[&str]; 2], send_back: bool) -> bool {
    let mut d = duel(sigils, &[ASURA_PRIEST]);
    let a = summon_action(&d, ASURA_PRIEST, false).unwrap();
    d.apply(a).unwrap();
    settle(&mut d, false);
    for _ in 0..200 {
        if d.turn == 4 && d.phase == Phase::Main1 {
            break;
        }
        let legal = d.legal_actions();
        let pick = legal.iter().find(|a| matches!(a, Action::Pick { .. })).cloned();
        let a = match pick {
            Some(p) if send_back => p,
            Some(_) => Action::Pass,
            None if legal.contains(&Action::Pass) => Action::Pass,
            None => legal.iter().find(|a| **a == Action::NextPhase).cloned().unwrap_or_else(|| legal[0].clone()),
        };
        d.apply(a).unwrap();
    }
    d.players[0].monsters.iter().flatten().any(|m| m.card == ASURA_PRIEST)
}

/// Upstream: EFFECT_SPIRIT_MAYNOT_RETURN, the core asking for each Spirit.
/// Here: the rule return is skipped for the owner's Spirits, and the sigil's
/// End Phase effect picks those that return.
#[test]
fn good_spirits_lets_you_keep_your_spirits() {
    assert!(asura_after_end_phase([&["good_spirits"], &[]], false), "kept");
    assert!(!asura_after_end_phase([&["good_spirits"], &[]], true), "returned by choice");
    assert!(!asura_after_end_phase([&[], &[]], false), "returns without it");
    assert!(!asura_after_end_phase([&[], &["good_spirits"]], false), "the opponent's sigil");
}

// ------------------------------------------------------------------ Attributes

/// Upstream: EFFECT_CHANGE_ATTRIBUTE on the owner's monsters in the hand,
/// Deck, GY and Monster Zone, to every owned Transplant's Attribute. Here:
/// `transplant_attribute`, read wherever Attributes are matched (filters,
/// sigil boosts); the Extra Deck and banished cards keep their own, as
/// upstream.
#[test]
fn a_transplant_makes_your_monsters_its_attribute_everywhere() {
    let mut d = duel([&["light_transplant", "light_orb"], &[]], &[CELTIC]);
    up(&mut d, 0, 0, CELTIC);
    up(&mut d, 1, 0, CELTIC);
    d.players[0].graveyard = vec![CELTIC];
    d.players[0].banished = vec![CELTIC];
    for r in [CardRef::hand(0, 0), CardRef::grave(0, 0), CardRef::new(0, Location::Deck, 0), CardRef::monster(0, 0)] {
        assert!(d.matches(&attribute("light"), 0, r, None), "{r:?}");
        assert!(!d.matches(&attribute("earth"), 0, r, None), "{r:?}: instead of its own");
    }
    assert!(d.matches(&attribute("earth"), 0, CardRef::new(0, Location::Banished, 0), None));
    assert!(d.matches(&attribute("earth"), 0, CardRef::monster(1, 0), None), "the opponent's keep theirs");
    // Light Orb now boosts the Celtic Guardian.
    assert_eq!(d.atk(CardRef::monster(0, 0)), 1400 + 200);
    assert_eq!(d.atk(CardRef::monster(1, 0)), 1400);
}

/// Upstream: with several Transplants the monsters have all of those
/// Attributes. Here: the same.
#[test]
fn several_transplants_give_every_attribute() {
    let mut d = duel([&["light_transplant", "dark_transplant"], &[]], &[]);
    up(&mut d, 0, 0, CELTIC);
    let r = CardRef::monster(0, 0);
    assert_eq!(d.attributes_of(r), vec!["light".to_string(), "dark".to_string()]);
    assert!(d.matches(&attribute("light"), 0, r, None) && d.matches(&attribute("dark"), 0, r, None));
    assert!(!d.matches(&attribute("earth"), 0, r, None));
}

/// A Transplant feeds the sigils that look for its Attribute: Funeral Pyre
/// burns for a "FIRE" Celtic Guardian destroyed and sent to the GY.
#[test]
fn fire_transplant_sets_off_funeral_pyre() {
    let mut d = duel([&["fire_transplant", "funeral_pyre"], &[]], &[DARK_HOLE]);
    up(&mut d, 0, 0, CELTIC);
    cast(&mut d, DARK_HOLE);
    assert_eq!(d.players[1].lp, 8000 - 600);

    let mut d = duel([&["funeral_pyre"], &[]], &[DARK_HOLE]);
    up(&mut d, 0, 0, CELTIC);
    cast(&mut d, DARK_HOLE);
    assert_eq!(d.players[1].lp, 8000);
}

/// Off the field (the Trunk's numbers), the Transplants count too: Light
/// Orb's boost shows on an EARTH Celtic Guardian.
#[test]
fn transplants_count_for_the_trunks_sigil_bonus() {
    let data = data();
    let db = db();
    let celtic = db.get(CELTIC).unwrap().clone();
    let mut run = RogueRun::new(&data, 1);
    run.sigils = vec!["light_orb".into()];
    assert_eq!(run.sigil_bonus(&data, &celtic), (0, 0));
    run.sigils.push("light_transplant".into());
    assert_eq!(run.sigil_bonus(&data, &celtic), (200, 200));
    assert_eq!(run.sigils_for(&data, &celtic).len(), 1);
}
