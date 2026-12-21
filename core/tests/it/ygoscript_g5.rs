//! Duel Monsters 5: Expert 1 promos (G5) as YGOScript:
//! `core/scripts/series2/g5/g5.ygo`. Beyond Thousand Eyes Bible:
//! `roll_die()` and `rolled()` (Skull Dice, Graceful Dice), a monster's
//! Quick Effect while face-down (Big Shield Gardna) and `to_other_hand`
//! (Exchange); Dark Sage is Time Wizard's.

use duel_core::engine::PromptKind;
use duel_core::script::{self, Idents};
use duel_core::state::FieldCard;
use duel_core::*;

const DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/data/cards");

const GRACEFUL_DICE: CardId = 74137509;
const SKULL_DICE: CardId = 126218;

const DARK_SAGE: CardId = 92377303;
const BIG_SHIELD_GARDNA: CardId = 65240384; // 100 ATK, 2600 DEF
const EXCHANGE: CardId = 5556668;

const TIME_WIZARD: CardId = 71625222;
const DARK_MAGICIAN: CardId = 46986414;
const DARK_MAGICIAN_LOB: CardId = 36996508;
const CHANGE_OF_HEART: CardId = 4031928;
const POT_OF_GREED: CardId = 55144522;
const MYSTICAL_ELF: CardId = 15025844;
const SILVER_FANG: CardId = 90357090; // 1200 ATK, 800 DEF
const BLUE_EYES: CardId = 89631139; // 3000 ATK, 2500 DEF
const CELTIC_GUARDIAN: CardId = 91152256; // 1400 ATK, 1200 DEF

fn db() -> CardDb {
    let mut db = CardDb::load(format!("{DIR}/cards.db")).unwrap();
    db.load_scripts_from(DIR).unwrap();
    db
}

/// Player 0 in Main Phase 1 of turn 1 holding `hand`, the duel seeded with
/// `seed`; both Decks are Silver Fangs; player 1's hand is empty.
fn duel(hand: &[CardId], seed: u64) -> Duel {
    duel_with(db(), hand, seed)
}

/// [`duel`] with the cards in `db`.
fn duel_with(db: CardDb, hand: &[CardId], seed: u64) -> Duel {
    let cfg = DuelConfig { seed, ..DuelConfig::default() };
    let (mut d, _) = Duel::new(db, [vec![SILVER_FANG; 40], vec![SILVER_FANG; 40]], cfg).unwrap();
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

fn set_st(d: &mut Duel, p: PlayerId, zone: usize, id: CardId) {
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

/// Activate the card at `source` with no targets and pass until the chain
/// has resolved; every event on the way.
fn use_card(d: &mut Duel, source: CardRef) -> Vec<Event> {
    let mut events = d.apply(Action::Activate { source, targets: vec![] }).unwrap();
    while matches!(d.prompt().kind, PromptKind::Window { .. }) {
        events.extend(d.apply(Action::Pass).unwrap());
    }
    events
}

fn rolls(events: &[Event]) -> Vec<(PlayerId, u8)> {
    events
        .iter()
        .filter_map(|e| match e {
            Event::DiceRolled { player, result } => Some((*player, *result)),
            _ => None,
        })
        .collect()
}

fn stats(d: &Duel, p: PlayerId, z: usize) -> (i32, i32) {
    let r = CardRef::monster(p, z);
    (d.atk(r), d.def(r))
}

/// On to the next turn's Main Phase 1.
fn next_turn(d: &mut Duel) {
    let turn = d.turn;
    while d.turn == turn {
        while matches!(d.prompt().kind, PromptKind::Window { .. }) {
            d.apply(Action::Pass).unwrap();
        }
        let a = if d.phase == Phase::End { Action::EndTurn } else { Action::NextPhase };
        d.apply(a).unwrap();
    }
    while d.phase != Phase::Main1 {
        d.apply(Action::NextPhase).unwrap();
    }
}

#[test]
fn g5_dice_load() {
    let db = db();
    for id in [GRACEFUL_DICE, SKULL_DICE] {
        assert_eq!(db.get(id).unwrap().effects.len(), 1, "{id}");
    }
}

#[test]
fn graceful_dice_needs_a_face_up_monster_of_yours() {
    let mut d = duel(&[GRACEFUL_DICE], 1);
    let dice = hand_ref(&d, 0, GRACEFUL_DICE);
    assert!(options_at(&d, dice).is_empty(), "no monsters");
    place(&mut d, 1, 2, BLUE_EYES, Position::FaceUpAttack);
    assert!(options_at(&d, dice).is_empty(), "only the opponent's");
    place(&mut d, 0, 2, SILVER_FANG, Position::FaceDownDefense);
    assert!(options_at(&d, dice).is_empty(), "a Set monster isn't face-up");
    place(&mut d, 0, 1, SILVER_FANG, Position::FaceUpAttack);
    assert_eq!(options_at(&d, dice), vec![Vec::<CardRef>::new()]);
}

#[test]
fn graceful_dice_rolls_and_boosts_only_your_monsters_until_the_end_of_the_turn() {
    let mut d = duel(&[GRACEFUL_DICE], 3);
    place(&mut d, 0, 2, SILVER_FANG, Position::FaceUpAttack);
    place(&mut d, 0, 1, BLUE_EYES, Position::FaceUpDefense);
    place(&mut d, 1, 2, SILVER_FANG, Position::FaceUpAttack);
    let dice = hand_ref(&d, 0, GRACEFUL_DICE);
    let events = use_card(&mut d, dice);
    let [(0, n)] = rolls(&events)[..] else { panic!("one roll by player 0: {events:?}") };
    assert!((1..=6).contains(&n));
    let n = n as i32 * 100;
    assert_eq!(stats(&d, 0, 2), (1200 + n, 800 + n));
    assert_eq!(stats(&d, 0, 1), (3000 + n, 2500 + n));
    assert_eq!(stats(&d, 1, 2), (1200, 800), "the opponent's are left alone");
    assert!(d.players[0].graveyard.contains(&GRACEFUL_DICE));
    next_turn(&mut d);
    assert_eq!(stats(&d, 0, 2), (1200, 800), "until the end of this turn");
    assert_eq!(stats(&d, 0, 1), (3000, 2500));
}

#[test]
fn skull_dice_lowers_only_the_opponents_monsters() {
    let mut d = duel(&[], 5);
    set_st(&mut d, 0, 0, SKULL_DICE);
    place(&mut d, 0, 2, SILVER_FANG, Position::FaceUpAttack);
    let trap = CardRef::spell_trap(0, 0);
    assert!(options_at(&d, trap).is_empty(), "no face-up monster of theirs");
    place(&mut d, 1, 2, BLUE_EYES, Position::FaceUpAttack);
    place(&mut d, 1, 1, SILVER_FANG, Position::FaceUpAttack);
    let events = use_card(&mut d, trap);
    let [(0, n)] = rolls(&events)[..] else { panic!("one roll by player 0: {events:?}") };
    let n = n as i32 * 100;
    assert_eq!(stats(&d, 1, 2), (3000 - n, 2500 - n));
    assert_eq!(stats(&d, 1, 1), (1200 - n, 800 - n));
    assert_eq!(stats(&d, 0, 2), (1200, 800), "yours are left alone");
    next_turn(&mut d);
    assert_eq!(stats(&d, 1, 2), (3000, 2500), "until the end of this turn");
}

#[test]
fn the_same_seed_rolls_the_same() {
    let roll = |seed: u64| {
        let mut d = duel(&[GRACEFUL_DICE], seed);
        place(&mut d, 0, 2, SILVER_FANG, Position::FaceUpAttack);
        let dice = hand_ref(&d, 0, GRACEFUL_DICE);
        let events = use_card(&mut d, dice);
        rolls(&events)[0].1
    };
    let first: Vec<u8> = (0..12).map(roll).collect();
    assert_eq!(first, (0..12).map(roll).collect::<Vec<_>>());
    assert!(first.iter().any(|&n| n != first[0]), "different seeds roll differently: {first:?}");
}

/// Player 0's monster in zone 2 attacks player 1's in zone 2, player 1
/// holding a Set `dice` from an earlier turn: what the basic AI does in the
/// window.
fn ai_answer(attacker: CardId, defender: CardId, dice: CardId) -> Action {
    let mut d = duel(&[], 11);
    next_turn(&mut d);
    next_turn(&mut d);
    place(&mut d, 0, 2, attacker, Position::FaceUpAttack);
    place(&mut d, 1, 2, defender, Position::FaceUpAttack);
    set_st(&mut d, 1, 0, dice);
    d.apply(Action::NextPhase).unwrap();
    while matches!(d.prompt().kind, PromptKind::Window { .. }) {
        d.apply(Action::Pass).unwrap();
    }
    d.apply(Action::Attack { attacker: 2, target: AttackTarget::Monster(2) }).unwrap();
    assert_eq!(d.prompt().player, 1, "{:?}", d.prompt());
    let legal = d.legal_actions();
    let mut ai = RuleAgent::load(format!("{DIR}/../ai/basic.json")).unwrap();
    ai.choose(&d, &legal)
}

#[test]
fn the_ai_rolls_when_the_average_roll_wins_the_battle() {
    // 1400 against 1200: +350 on average keeps their monster and destroys
    // ours; -350 on ours leaves 1050 against their 1200.
    let graceful = Action::Activate { source: CardRef::spell_trap(1, 0), targets: vec![] };
    assert_eq!(ai_answer(CELTIC_GUARDIAN, SILVER_FANG, GRACEFUL_DICE), graceful);
    assert_eq!(ai_answer(CELTIC_GUARDIAN, SILVER_FANG, SKULL_DICE), graceful);
}

#[test]
fn the_ai_keeps_the_dice_when_the_average_roll_changes_nothing() {
    assert_eq!(ai_answer(BLUE_EYES, SILVER_FANG, GRACEFUL_DICE), Action::Pass);
    assert_eq!(ai_answer(BLUE_EYES, SILVER_FANG, SKULL_DICE), Action::Pass);
}

#[test]
fn no_roll_when_the_monsters_are_gone_on_resolution() {
    let mut d = duel(&[GRACEFUL_DICE], 9);
    place(&mut d, 0, 2, SILVER_FANG, Position::FaceUpAttack);
    let dice = hand_ref(&d, 0, GRACEFUL_DICE);
    d.apply(Action::Activate { source: dice, targets: vec![] }).unwrap();
    d.players[0].monsters[2] = None;
    let mut events = Vec::new();
    while matches!(d.prompt().kind, PromptKind::Window { .. }) {
        events.extend(d.apply(Action::Pass).unwrap());
    }
    assert!(rolls(&events).is_empty(), "{events:?}");
}

/// Pass every window, use every trigger with its first targets, answer
/// yes, take the first pick, face-up Attack; stop at anything else.
fn run(d: &mut Duel) -> Vec<Event> {
    let mut events = Vec::new();
    for _ in 0..200 {
        let a = match d.prompt().kind {
            PromptKind::Window { .. } => Action::Pass,
            PromptKind::Ask { .. } => Action::Answer { yes: true },
            PromptKind::ChoosePosition { .. } => Action::ChoosePosition { defense: false },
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

fn monster(d: &Duel, p: PlayerId, z: usize) -> Option<CardId> {
    d.players[p].monsters[z].as_ref().map(|m| m.card)
}

/// Time Wizard and Dark Magician (`magician`: either art) on player 0's
/// side, Dark Sage and Pot of Greed at the bottom of their Deck, Blue-Eyes
/// on the other side; Time Wizard used and Heads called. Whether the call
/// was right.
fn time_wizard_with(magician: CardId, seed: u64) -> (Duel, bool) {
    let cfg = DuelConfig { seed, ..DuelConfig::default() };
    let mut deck = vec![DARK_SAGE, POT_OF_GREED];
    deck.extend(vec![SILVER_FANG; 38]);
    let (mut d, _) = Duel::new(db(), [deck, vec![SILVER_FANG; 40]], cfg).unwrap();
    d.players[1].hand.clear();
    while d.phase != Phase::Main1 {
        d.apply(Action::NextPhase).unwrap();
    }
    place(&mut d, 0, 0, TIME_WIZARD, Position::FaceUpAttack);
    place(&mut d, 0, 1, magician, Position::FaceUpAttack);
    place(&mut d, 1, 0, BLUE_EYES, Position::FaceUpAttack);
    d.apply(Action::Activate { source: CardRef::monster(0, 0), targets: vec![] }).unwrap();
    while matches!(d.prompt().kind, PromptKind::Window { .. }) {
        d.apply(Action::Pass).unwrap();
    }
    let events = d.apply(Action::CallCoin { heads: true }).unwrap();
    let heads = events.iter().find_map(|e| match e {
        Event::CoinToss { results, .. } => results.first().copied(),
        _ => None,
    });
    (d, heads.expect("the coin was tossed"))
}

#[test]
fn dark_sage_comes_from_dark_magician_after_a_right_call() {
    // Either art of Dark Magician: one card by name.
    for magician in [DARK_MAGICIAN, DARK_MAGICIAN_LOB] {
        let (mut d, _) = (0..16).map(|seed| time_wizard_with(magician, seed)).find(|(_, right)| *right).expect("a right call");
        assert!(matches!(d.prompt().kind, PromptKind::Ask { .. }), "{magician}: {:?}", d.prompt());
        run(&mut d);
        assert_eq!(monster(&d, 1, 0), None, "their monsters went first");
        assert!(d.players[0].graveyard.contains(&magician));
        let at = (0..5).find(|&z| monster(&d, 0, z) == Some(DARK_SAGE)).expect("Dark Sage summoned");
        assert_eq!(d.atk(CardRef::monster(0, at)), 2800);
        assert!(d.players[0].hand.contains(&POT_OF_GREED), "and it fetched a Spell");
    }
}

#[test]
fn no_dark_sage_after_a_wrong_call() {
    let (mut d, _) = (0..16).map(|seed| time_wizard_with(DARK_MAGICIAN, seed)).find(|(_, right)| !*right).expect("a wrong call");
    run(&mut d);
    assert!(!(0..5).any(|z| monster(&d, 0, z) == Some(DARK_SAGE)));
}

#[test]
fn dark_sage_cant_be_normal_summoned() {
    let mut d = duel(&[DARK_SAGE], 1);
    place(&mut d, 0, 0, SILVER_FANG, Position::FaceUpAttack);
    place(&mut d, 0, 1, SILVER_FANG, Position::FaceUpAttack);
    assert!(!d.legal_actions().iter().any(|a| matches!(a, Action::NormalSummon { .. } | Action::SetMonster { .. })));
}

#[test]
fn big_shield_gardna_flips_to_negate_a_spell_targeting_it() {
    let mut d = duel(&[CHANGE_OF_HEART], 1);
    place(&mut d, 1, 0, BIG_SHIELD_GARDNA, Position::FaceDownDefense);
    let heart = hand_ref(&d, 0, CHANGE_OF_HEART);
    d.apply(Action::Activate { source: heart, targets: vec![CardRef::monster(1, 0)] }).unwrap();
    assert_eq!(d.prompt().player, 1);
    let gardna = CardRef::monster(1, 0);
    assert_eq!(options_at(&d, gardna), vec![Vec::<CardRef>::new()]);
    d.apply(Action::Activate { source: gardna, targets: vec![] }).unwrap();
    run(&mut d);
    assert_eq!(monster(&d, 1, 0), Some(BIG_SHIELD_GARDNA), "still theirs");
    assert_eq!(d.players[1].monsters[0].as_ref().unwrap().position, Position::FaceUpDefense);
    assert!(d.players[0].graveyard.contains(&CHANGE_OF_HEART));
}

#[test]
fn big_shield_gardna_goes_to_attack_position_after_being_attacked() {
    let mut d = duel(&[], 1);
    place(&mut d, 0, 0, SILVER_FANG, Position::FaceUpAttack);
    place(&mut d, 1, 0, BIG_SHIELD_GARDNA, Position::FaceUpDefense);
    d.turn = 3;
    while d.phase != Phase::Battle {
        d.apply(Action::NextPhase).unwrap();
    }
    run(&mut d);
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Monster(0) }).unwrap();
    run(&mut d);
    assert_eq!(d.players[0].lp, 8000 - 1400);
    assert_eq!(d.players[1].monsters[0].as_ref().unwrap().position, Position::FaceUpAttack);
}

#[test]
fn exchange_swaps_a_card_from_each_hand() {
    let mut d = duel(&[EXCHANGE, SILVER_FANG], 1);
    let exchange = hand_ref(&d, 0, EXCHANGE);
    assert!(options_at(&d, exchange).is_empty(), "their hand is empty");
    d.players[1].hand = vec![BLUE_EYES, MYSTICAL_ELF].into();
    let mut events = d.apply(Action::Activate { source: exchange, targets: vec![] }).unwrap();
    events.extend(run(&mut d));
    for (player, card) in [(0, SILVER_FANG), (1, BLUE_EYES), (1, MYSTICAL_ELF)] {
        assert!(events.contains(&Event::Revealed { player, card }), "{events:?}");
    }
    assert_eq!(d.players[0].hand.to_vec(), vec![BLUE_EYES]);
    let mut theirs = d.players[1].hand.to_vec();
    theirs.sort_unstable();
    assert_eq!(theirs, {
        let mut v = vec![MYSTICAL_ELF, SILVER_FANG];
        v.sort_unstable();
        v
    });
}

#[test]
fn exchange_needs_another_card_in_your_hand() {
    let mut d = duel(&[EXCHANGE], 1);
    d.players[1].hand = vec![BLUE_EYES].into();
    assert!(options_at(&d, hand_ref(&d, 0, EXCHANGE)).is_empty());
}

/// The game's cards, with `src` compiled and loaded over them: the cards
/// it scripts are its.
fn db_with(src: &str) -> Result<CardDb, String> {
    let mut db = db();
    let (dat, idx) = script::compile_sources(&[("t.ygo".into(), src.into())], &Idents::from_db(&db)).map_err(|e| format!("{e:?}"))?;
    db.load_scripts(dat, idx)?;
    Ok(db)
}

const DARK_PALADIN: CardId = 98502113;
const BUSTER_BLADER: CardId = 78193831;
const POLYMERIZATION: CardId = 24094653;

#[test]
fn a_monster_answers_an_activation_face_down_only_with_from_face_down() {
    // Big Shield Gardna's effect without `from: face_down;`: face-up only.
    let db = db_with(
        "card big_shield_gardna { effect { label: \"x\"; condition: [ when(card_activated($user | $opp)), count(spell, $event.card) > 0 ]; resolve: [ flip(this), negate_activation($event.card) ]; } }",
    )
    .unwrap();
    let mut d = duel_with(db, &[CHANGE_OF_HEART], 1);
    place(&mut d, 1, 0, BIG_SHIELD_GARDNA, Position::FaceDownDefense);
    let heart = hand_ref(&d, 0, CHANGE_OF_HEART);
    d.apply(Action::Activate { source: heart, targets: vec![CardRef::monster(1, 0)] }).unwrap();
    assert!(options_at(&d, CardRef::monster(1, 0)).is_empty());
}

#[test]
fn a_spell_answering_what_happened_must_be_quick_play() {
    let spell = |speed: &str| format!("card pot_of_greed {{ effect {{ label: \"x\"; {speed} condition: [ when(took_damage($user)) ]; resolve: []; }} }}");
    let err = db_with(&spell("")).err().expect("refused");
    assert!(err.contains("speed: quick"), "{err}");
    assert!(db_with(&spell("speed: quick;")).is_ok());
}

#[test]
fn either_dark_magician_art_is_a_fusion_material() {
    let db = db_with("card dark_paladin { materials: [dark_magician, buster_blader]; }").unwrap();
    for magician in [DARK_MAGICIAN, DARK_MAGICIAN_LOB] {
        let mut d = duel_with(db.clone(), &[POLYMERIZATION, magician, BUSTER_BLADER], 1);
        d.players[0].extra = vec![DARK_PALADIN].into();
        let options = options_at(&d, hand_ref(&d, 0, POLYMERIZATION));
        assert_eq!(options.len(), 1, "{magician}");
        assert_eq!(options[0].len(), 3, "{magician}: the Fusion Monster and its 2 materials");
    }
}
