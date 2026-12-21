//! OCG Booster 7 as YGOScript: `core/scripts/series1/booster7/booster7.ygo`.
//! Beyond Booster 6: counters (`add_counter`, `counters`,
//! `keep_counters_while`, `boost(..., per = n)`), `position_changed`,
//! `attack_declared(this)`, `damage_step()`, `shuffle_deck`,
//! `to_deck_bottom` and `only_attacked(equipped)`.

use duel_core::engine::PromptKind;
use duel_core::state::FieldCard;
use duel_core::*;

const DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/data/cards");

const CASTLE: CardId = 62121; // Fiend, 920 ATK, 1930 DEF
const PUMPKING: CardId = 29155212; // Zombie, 1800 ATK, 2000 DEF
const CRASS_CLOWN: CardId = 93889755;
const DREAM_CLOWN: CardId = 13215230;
const TAINTED_WISDOM: CardId = 28725004;
const JIRAI_GUMO: CardId = 94773007; // 2200 ATK
const INSECT_SOLDIERS: CardId = 7019529; // 1000 ATK
const YADO_KARU: CardId = 29380133;
const HEAVY_STORM: CardId = 19613556;
const RING_OF_MAGNETISM: CardId = 20436034;
const STIM_PACK: CardId = 83225447;
const GRYPHON_WING: CardId = 55608151;

const SILVER_FANG: CardId = 90357090; // EARTH, 1200 ATK, 800 DEF
const ARMORED_ZOMBIE: CardId = 20277860; // Zombie, 1500 ATK, 0 DEF
const PRINCESS_OF_TSURUGI: CardId = 51371017; // WIND, 900 ATK
const MYSTICAL_ELF: CardId = 15025844; // 800 ATK, 2000 DEF
const CELTIC_GUARDIAN: CardId = 91152256;
const BLUE_EYES: CardId = 89631139;
const POT_OF_GREED: CardId = 55144522;
const TRAP_HOLE: CardId = 4206964;
const DARK_HOLE: CardId = 53129443;

fn db() -> CardDb {
    let mut db = CardDb::load(format!("{DIR}/cards.db")).unwrap();
    db.load_scripts_from(DIR).unwrap();
    db
}

/// Player 0 in Main Phase 1 of turn 1 holding `hand`, the duel seeded with
/// `seed`; both Decks are Silver Fangs; player 1's hand is empty.
fn seeded(hand: &[CardId], seed: u64) -> Duel {
    let cfg = DuelConfig { seed, ..DuelConfig::default() };
    let (mut d, _) = Duel::new(db(), [vec![SILVER_FANG; 40], vec![SILVER_FANG; 40]], cfg).unwrap();
    d.players[0].hand = hand.to_vec().into();
    d.players[1].hand.clear();
    while d.phase != Phase::Main1 {
        d.apply(Action::NextPhase).unwrap();
    }
    d
}

fn duel(hand: &[CardId]) -> Duel {
    seeded(hand, DuelConfig::default().seed)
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

fn stats(d: &Duel, p: PlayerId, z: usize) -> (i32, i32) {
    let r = CardRef::monster(p, z);
    (d.atk(r), d.def(r))
}

/// Pass every window, use every trigger with its first targets, answer
/// yes, take the first pick, call Heads; stop at anything else.
fn run(d: &mut Duel) -> Vec<Event> {
    let mut events = Vec::new();
    for _ in 0..200 {
        let a = match d.prompt().kind {
            PromptKind::Window { .. } => Action::Pass,
            PromptKind::Ask { .. } => Action::Answer { yes: true },
            PromptKind::CallCoin { .. } => Action::CallCoin { heads: true },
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

/// On to the next turn's Main Phase 1, using every trigger on the way.
fn next_turn(d: &mut Duel) {
    let turn = d.turn;
    loop {
        run(d);
        if d.turn != turn && d.phase == Phase::Main1 {
            return;
        }
        let a = if d.phase == Phase::End { Action::EndTurn } else { Action::NextPhase };
        d.apply(a).unwrap();
    }
}

/// Player 0's Battle Phase on turn 3 (monsters placed before can attack).
fn to_battle(d: &mut Duel) {
    d.turn = 3;
    while d.phase != Phase::Battle {
        d.apply(Action::NextPhase).unwrap();
    }
    run(d);
}

#[test]
fn booster7s_cards_load() {
    let db = db();
    for id in [CASTLE, PUMPKING, CRASS_CLOWN, DREAM_CLOWN, TAINTED_WISDOM, JIRAI_GUMO, INSECT_SOLDIERS, YADO_KARU, HEAVY_STORM, RING_OF_MAGNETISM, STIM_PACK, GRYPHON_WING] {
        assert!(!db.get(id).unwrap().effects.is_empty(), "{id}");
    }
}

#[test]
fn castle_of_dark_illusions_grows_zombies_for_four_standby_phases() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, CASTLE, Position::FaceDownDefense);
    place(&mut d, 0, 1, ARMORED_ZOMBIE, Position::FaceUpAttack);
    place(&mut d, 1, 0, SILVER_FANG, Position::FaceUpAttack);
    d.apply(Action::FlipSummon { zone: 0 }).unwrap();
    run(&mut d);
    assert_eq!(stats(&d, 0, 1), (1700, 200), "200 as it flips");
    assert_eq!(stats(&d, 0, 0), (920, 1930), "only Zombies");
    assert_eq!(stats(&d, 1, 0), (1200, 800));
    for (turns, gain) in [(1, 400), (2, 600), (3, 800), (4, 1000), (5, 1000)] {
        next_turn(&mut d);
        next_turn(&mut d);
        assert_eq!(stats(&d, 0, 1), (1500 + gain, gain), "after {turns} of your Standby Phases");
    }
    d.players[0].monsters[0] = None;
    assert_eq!(stats(&d, 0, 1), (1500, 0), "only while the Castle is face-up");
}

#[test]
fn pumpking_grows_with_the_castle_and_resets_without_it() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, CASTLE, Position::FaceUpDefense);
    place(&mut d, 0, 1, PUMPKING, Position::FaceUpAttack);
    assert_eq!(stats(&d, 0, 1), (1900, 2100), "100 while the Castle is there");
    for (turns, gain) in [(1, 200), (2, 300), (3, 400), (4, 500), (5, 500)] {
        next_turn(&mut d);
        next_turn(&mut d);
        assert_eq!(stats(&d, 0, 1), (1800 + gain, 2000 + gain), "after {turns} of your Standby Phases");
    }
    d.players[0].monsters[0] = None;
    d.apply(Action::NextPhase).unwrap();
    run(&mut d);
    assert_eq!(stats(&d, 0, 1), (1800, 2000), "the gain is gone with the Castle");
    place(&mut d, 0, 0, CASTLE, Position::FaceUpDefense);
    assert_eq!(stats(&d, 0, 1), (1900, 2100), "and the effect reset");
}

#[test]
fn pumpking_gains_nothing_in_a_standby_phase_without_the_castle() {
    let mut d = duel(&[]);
    place(&mut d, 0, 1, PUMPKING, Position::FaceUpAttack);
    next_turn(&mut d);
    next_turn(&mut d);
    assert_eq!(stats(&d, 0, 1), (1800, 2000));
    place(&mut d, 0, 0, CASTLE, Position::FaceUpDefense);
    assert_eq!(stats(&d, 0, 1), (1900, 2100));
}

#[test]
fn crass_clown_bounces_a_monster_when_changed_to_attack_position() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, CRASS_CLOWN, Position::FaceUpDefense);
    place(&mut d, 1, 0, SILVER_FANG, Position::FaceUpAttack);
    d.apply(Action::ChangePosition { zone: 0 }).unwrap();
    assert!(matches!(d.prompt().kind, PromptKind::ChooseTargets { .. }), "{:?}", d.prompt());
    run(&mut d);
    assert_eq!(monster(&d, 1, 0), None);
    assert_eq!(d.players[1].hand.to_vec(), vec![SILVER_FANG]);
}

#[test]
fn crass_clown_does_nothing_when_changed_to_defense_position() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, CRASS_CLOWN, Position::FaceUpAttack);
    place(&mut d, 1, 0, SILVER_FANG, Position::FaceUpAttack);
    d.apply(Action::ChangePosition { zone: 0 }).unwrap();
    run(&mut d);
    assert_eq!(monster(&d, 1, 0), Some(SILVER_FANG));
}

#[test]
fn dream_clown_destroys_a_monster_when_changed_to_defense_position() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, DREAM_CLOWN, Position::FaceUpAttack);
    place(&mut d, 1, 0, SILVER_FANG, Position::FaceUpAttack);
    d.apply(Action::ChangePosition { zone: 0 }).unwrap();
    run(&mut d);
    assert_eq!(monster(&d, 1, 0), None);
    assert!(d.players[1].graveyard.contains(&SILVER_FANG));
}

#[test]
fn tainted_wisdom_shuffles_your_deck() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, TAINTED_WISDOM, Position::FaceUpAttack);
    d.apply(Action::ChangePosition { zone: 0 }).unwrap();
    let events = run(&mut d);
    assert!(events.contains(&Event::DeckShuffled { player: 0 }), "{events:?}");
    assert_eq!(d.players[0].deck.len(), 35);
}

/// Jirai Gumo attacks directly, its controller at `lp`, Heads called; the
/// coin and the LP after the battle.
fn jirai_gumo_attacks(seed: u64, lp: i32) -> (bool, i32, i32) {
    let mut d = seeded(&[], seed);
    d.players[0].lp = lp;
    place(&mut d, 0, 0, JIRAI_GUMO, Position::FaceUpAttack);
    to_battle(&mut d);
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Direct }).unwrap();
    let events = run(&mut d);
    let heads = events
        .iter()
        .find_map(|e| match e {
            Event::CoinToss { results, .. } => results.first().copied(),
            _ => None,
        })
        .expect("the coin was tossed");
    (heads, d.players[0].lp, d.players[1].lp)
}

#[test]
fn jirai_gumo_halves_your_lp_on_a_wrong_call() {
    let outcomes: Vec<_> = (0..16).map(|seed| jirai_gumo_attacks(seed, 7001)).collect();
    assert!(outcomes.iter().any(|o| o.0) && outcomes.iter().any(|o| !o.0), "both sides came up: {outcomes:?}");
    for (heads, mine, theirs) in outcomes {
        // Half of 7001 lost, rounded down: 3501 kept.
        assert_eq!(mine, if heads { 7001 } else { 3501 });
        assert_eq!(theirs, 8000 - 2200, "the attack goes on");
    }
}

#[test]
fn insect_soldiers_gain_1000_attacking_a_wind_monster() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, INSECT_SOLDIERS, Position::FaceUpAttack);
    place(&mut d, 1, 0, PRINCESS_OF_TSURUGI, Position::FaceUpAttack);
    assert_eq!(stats(&d, 0, 0).0, 1000);
    to_battle(&mut d);
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Monster(0) }).unwrap();
    run(&mut d);
    assert_eq!(d.players[1].lp, 8000 - 1100, "2000 against 900");
    assert_eq!(monster(&d, 1, 0), None);
    assert_eq!(stats(&d, 0, 0).0, 1000, "during the Damage Step only");
}

#[test]
fn insect_soldiers_gain_nothing_against_other_attributes() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, INSECT_SOLDIERS, Position::FaceUpAttack);
    place(&mut d, 1, 0, SILVER_FANG, Position::FaceUpAttack);
    to_battle(&mut d);
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Monster(0) }).unwrap();
    run(&mut d);
    assert_eq!(d.players[0].lp, 8000 - 200);
    assert_eq!(monster(&d, 0, 0), None);
}

#[test]
fn yado_karu_puts_cards_from_your_hand_on_the_bottom_in_your_order() {
    let mut d = duel(&[CELTIC_GUARDIAN, BLUE_EYES, MYSTICAL_ELF]);
    place(&mut d, 0, 0, YADO_KARU, Position::FaceUpAttack);
    d.apply(Action::ChangePosition { zone: 0 }).unwrap();
    let PromptKind::ChooseTargets { source } = d.prompt().kind else { panic!("{:?}", d.prompt()) };
    assert!(d.legal_actions().contains(&Action::Pass), "it may");
    d.apply(Action::Activate { source, targets: vec![] }).unwrap();
    while matches!(d.prompt().kind, PromptKind::Window { .. }) {
        d.apply(Action::Pass).unwrap();
    }
    assert!(matches!(d.prompt().kind, PromptKind::Pick { .. }), "{:?}", d.prompt());
    let (blue_eyes, celtic) = (hand_ref(&d, 0, BLUE_EYES), hand_ref(&d, 0, CELTIC_GUARDIAN));
    d.apply(Action::Pick { card: blue_eyes }).unwrap();
    d.apply(Action::Pick { card: celtic }).unwrap();
    d.apply(Action::Pass).unwrap();
    run(&mut d);
    assert_eq!(d.players[0].hand.to_vec(), vec![MYSTICAL_ELF]);
    let bottom: Vec<CardId> = d.players[0].deck.iter().take(2).copied().collect();
    assert_eq!(bottom, vec![BLUE_EYES, CELTIC_GUARDIAN], "the first picked is the lowest");
}

#[test]
fn yado_karu_takes_any_number_of_cards() {
    // "Any number": a hand of 12 goes to the bottom whole.
    let mut d = duel(&[SILVER_FANG; 12]);
    place(&mut d, 0, 0, YADO_KARU, Position::FaceUpAttack);
    let deck = d.players[0].deck.len();
    d.apply(Action::ChangePosition { zone: 0 }).unwrap();
    let PromptKind::ChooseTargets { source } = d.prompt().kind else { panic!("{:?}", d.prompt()) };
    d.apply(Action::Activate { source, targets: vec![] }).unwrap();
    while matches!(d.prompt().kind, PromptKind::Window { .. }) {
        d.apply(Action::Pass).unwrap();
    }
    for i in 0..12 {
        assert!(matches!(d.prompt().kind, PromptKind::Pick { .. }), "pick {i}: {:?}", d.prompt());
        d.apply(Action::Pick { card: CardRef::hand(0, i) }).unwrap();
    }
    if matches!(d.prompt().kind, PromptKind::Pick { .. }) {
        d.apply(Action::Pass).unwrap();
    }
    run(&mut d);
    assert!(d.players[0].hand.is_empty());
    assert_eq!(d.players[0].deck.len(), deck + 12);
}

#[test]
fn heavy_storm_destroys_every_spell_and_trap() {
    let mut d = duel(&[HEAVY_STORM]);
    set_st(&mut d, 0, 0, POT_OF_GREED);
    set_st(&mut d, 1, 1, TRAP_HOLE);
    d.apply(Action::Activate { source: hand_ref(&d, 0, HEAVY_STORM), targets: vec![] }).unwrap();
    run(&mut d);
    assert!(d.players[0].spell_traps.iter().all(Option::is_none));
    assert!(d.players[1].spell_traps.iter().all(Option::is_none));
    assert!(d.players[0].graveyard.contains(&POT_OF_GREED) && d.players[0].graveyard.contains(&HEAVY_STORM));
    assert!(d.players[1].graveyard.contains(&TRAP_HOLE));
}

#[test]
fn ring_of_magnetism_draws_every_attack() {
    let mut d = duel(&[RING_OF_MAGNETISM]);
    place(&mut d, 0, 0, MYSTICAL_ELF, Position::FaceUpAttack);
    place(&mut d, 0, 1, SILVER_FANG, Position::FaceUpAttack);
    place(&mut d, 1, 0, SILVER_FANG, Position::FaceUpAttack);
    let ring = hand_ref(&d, 0, RING_OF_MAGNETISM);
    assert_eq!(options_at(&d, ring), vec![vec![CardRef::monster(0, 0)], vec![CardRef::monster(0, 1)]], "only yours");
    d.apply(Action::Activate { source: ring, targets: vec![CardRef::monster(0, 0)] }).unwrap();
    run(&mut d);
    assert_eq!(stats(&d, 0, 0), (300, 1500));
    next_turn(&mut d);
    place(&mut d, 1, 1, BLUE_EYES, Position::FaceUpAttack);
    while d.phase != Phase::Battle {
        d.apply(Action::NextPhase).unwrap();
    }
    run(&mut d);
    let targets: Vec<AttackTarget> = d
        .legal_actions()
        .into_iter()
        .filter_map(|a| match a {
            Action::Attack { attacker: 1, target } => Some(target),
            _ => None,
        })
        .collect();
    assert_eq!(targets, vec![AttackTarget::Monster(0)]);
}

#[test]
fn stim_pack_loses_200_each_of_your_standby_phases() {
    let mut d = duel(&[STIM_PACK]);
    place(&mut d, 0, 0, SILVER_FANG, Position::FaceUpAttack);
    d.apply(Action::Activate { source: hand_ref(&d, 0, STIM_PACK), targets: vec![CardRef::monster(0, 0)] }).unwrap();
    run(&mut d);
    assert_eq!(stats(&d, 0, 0).0, 1900);
    next_turn(&mut d);
    assert_eq!(stats(&d, 0, 0).0, 1900, "not in the opponent's");
    next_turn(&mut d);
    assert_eq!(stats(&d, 0, 0).0, 1700);
    next_turn(&mut d);
    next_turn(&mut d);
    assert_eq!(stats(&d, 0, 0).0, 1500);
}

#[test]
fn gryphon_wing_answers_only_harpies_feather_duster() {
    let mut d = duel(&[]);
    next_turn(&mut d);
    set_st(&mut d, 0, 0, GRYPHON_WING);
    place(&mut d, 0, 0, SILVER_FANG, Position::FaceUpAttack);
    d.players[1].hand = vec![DARK_HOLE].into();
    d.apply(Action::Activate { source: hand_ref(&d, 1, DARK_HOLE), targets: vec![] }).unwrap();
    // No window for player 0: they had nothing to answer with.
    assert_eq!(d.prompt().player, 1);
    assert_eq!(monster(&d, 0, 0), None, "Dark Hole resolved");
    assert_eq!(d.players[0].spell_traps[0].as_ref().map(|s| s.card), Some(GRYPHON_WING));
}
