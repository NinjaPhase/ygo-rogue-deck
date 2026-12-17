//! Rogue: fused relics, the last batch, second part (rules and the run):
//! Unstable DNA, Genetic Override, Duelist Kingdom Rules, Agents of Heaven,
//! Royal Guard, Spell Ambush, Doomsday Clock, Jar of Greed, Divine Gambler,
//! XxOverkillstreak420xX, Lucky Loot, Sudden Death and Copycat Mirror; and
//! the run's fusion rules (partial recipes, fusions of fusions, pieces on
//! offer). Against the real card database and sigil data.
#![allow(dead_code)]

use std::sync::OnceLock;

use duel_core::engine::PromptKind;
use duel_core::rogue::*;
use duel_core::state::FieldCard;
use duel_core::*;

const DB_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/data/cards/cards.db");
const ROGUE_DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/data/rogue");

const SILVER_FANG: CardId = 90357090; // EARTH Beast L3 1200/800
const CELTIC: CardId = 91152256; // EARTH Warrior L4 1400/1200
const BEWD: CardId = 89631139; // LIGHT Dragon L8 3000/2500
const MOUNTAIN: CardId = 50913601;
const SANCTUARY: CardId = 56433456; // The Sanctuary in the Sky
const VENUS: CardId = 64734921; // The Agent of Creation - Venus
const DARK_HOLE: CardId = 53129443;
const OOKAZI: CardId = 19523799; // 800 damage
const CHANGE_OF_HEART: CardId = 4031928;
const MST: CardId = 5318639;
const GRACEFUL_DICE: CardId = 74137509; // +100 ATK x the die roll
const TIME_WIZARD: CardId = 71625222;
const VILEPAWN: CardId = 73219648; // Vilepawn Archfiend: a 3 negates what targets it

fn db() -> CardDb {
    static DB: OnceLock<CardDb> = OnceLock::new();
    DB.get_or_init(|| CardDb::load(DB_PATH).unwrap()).clone()
}

fn data() -> RogueData {
    RogueData::load(ROGUE_DIR).unwrap()
}

fn ids(s: &[&str]) -> Vec<String> {
    s.iter().map(|s| s.to_string()).collect()
}

fn run_with(data: &RogueData, sigils: &[&str]) -> RogueRun {
    let mut run = RogueRun::new(data, 1);
    run.stage = Stage::Ready;
    run.round = 1;
    run.sigils = ids(sigils);
    run
}

/// A new duel, player 0 first and playing `deck`, each side holding its
/// `sigils`; Celtics for player 1.
fn fresh(sigils: [&[&str]; 2], deck: Vec<CardId>) -> Duel {
    let data = data();
    let cards: [Vec<SigilCard>; 2] = sigils.map(|s| s.iter().filter_map(|id| data.sigil(id).unwrap().duel_card()).collect());
    let boosts: [Vec<StatBoost>; 2] = sigils.map(|s| s.iter().flat_map(|id| data.sigil(id).unwrap().boosts()).collect());
    let cfg = DuelConfig { seed: 0, first_player: 0, sigils: cards, boosts, ..Default::default() };
    Duel::new(db(), [deck, vec![CELTIC; 40]], cfg).unwrap().0
}

fn deck(cards: &[CardId]) -> Vec<CardId> {
    let mut d = cards.to_vec();
    d.resize(40, SILVER_FANG);
    d
}

/// Main Phase 1 of turn 3, player 0's turn, both at 8,000 LP with empty
/// fields; player 0 with `hand` and `deck`.
fn duel(sigils: [&[&str]; 2], hand: &[CardId], deck: &[CardId]) -> Duel {
    let mut d = fresh(sigils, vec![SILVER_FANG; 40]);
    while d.phase != Phase::Main1 {
        settle(&mut d, false);
        if d.phase != Phase::Main1 {
            d.apply(Action::NextPhase).unwrap();
        }
    }
    settle(&mut d, false);
    for p in 0..2 {
        d.players[p].lp = 8000;
        d.players[p].monsters = Default::default();
        d.players[p].spell_traps = Default::default();
        d.players[p].graveyard.clear();
    }
    d.turn = 3;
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

/// The legal uses of player 0's sigils.
fn sigil_actions(d: &Duel) -> Vec<Action> {
    d.legal_actions().into_iter().filter(|a| matches!(a, Action::Activate { source, .. } if source.loc == Location::Sigil)).collect()
}

fn m(p: PlayerId, z: usize) -> CardRef {
    CardRef::monster(p, z)
}

/// Play on until the player to act is idle: picks take the first offered,
/// every other window passes; sigils' optional effects are used when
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

fn play(d: &mut Duel, p: PlayerId, id: CardId, targets: Vec<CardRef>) -> Vec<Event> {
    let idx = d.players[p].hand.iter().position(|&c| c == id).unwrap();
    let mut ev = d.apply(Action::Activate { source: CardRef::hand(p, idx), targets }).unwrap();
    ev.extend(settle(d, true));
    ev
}

fn play_to_main1(d: &mut Duel, turn: u32) {
    for _ in 0..100 {
        settle(d, true);
        if d.turn == turn && d.phase == Phase::Main1 {
            return;
        }
        d.apply(Action::NextPhase).unwrap();
    }
    panic!("never reached turn {turn}");
}

fn activations(d: &Duel, source: CardRef) -> Vec<Vec<CardRef>> {
    d.legal_actions()
        .into_iter()
        .filter_map(|a| match a {
            Action::Activate { source: s, targets } if s == source => Some(targets),
            _ => None,
        })
        .collect()
}

/// Play to Main Phase 1 of turn 1, answering the duel-start declarations
/// with `answers` (labels, any case), in order.
fn start_declaring(d: &mut Duel, answers: &[&str]) {
    let mut left = answers.iter();
    for _ in 0..300 {
        if matches!(d.prompt().kind, PromptKind::Declare { .. }) {
            let want = left.next().expect("an answer for each declaration").to_lowercase();
            let (v, _) = d
                .declare_options()
                .into_iter()
                .find(|(_, l)| l.to_lowercase() == want)
                .unwrap_or_else(|| panic!("{want} among {:?}", d.declare_options()));
            d.apply(Action::Declare { value: v }).unwrap();
            continue;
        }
        let legal = d.legal_actions();
        if d.phase == Phase::Main1 && d.prompt().kind == PromptKind::Idle && legal.contains(&Action::NextPhase) {
            assert!(left.next().is_none(), "every declaration made");
            return;
        }
        let a = if legal.contains(&Action::Pass) {
            Action::Pass
        } else if legal.contains(&Action::NextPhase) {
            Action::NextPhase
        } else {
            legal[0].clone()
        };
        d.apply(a).unwrap();
    }
    panic!("never reached Main Phase 1");
}

/// Answer every coin call and toss choice with `face` (1: heads), passing
/// the rest, until player 0 is idle.
fn choosing(d: &mut Duel, face: u8) -> Vec<Event> {
    let mut ev = Vec::new();
    let mut asked = 0;
    for _ in 0..100 {
        let a = match d.prompt().kind {
            PromptKind::ChooseToss { .. } => {
                asked += 1;
                Action::ChooseToss { face }
            }
            PromptKind::CallCoin { .. } => Action::CallCoin { heads: face == 1 },
            _ => {
                let legal = d.legal_actions();
                if d.prompt().kind == PromptKind::Idle && legal.contains(&Action::NextPhase) {
                    assert!(asked > 0, "the toss was chosen");
                    return ev;
                }
                if legal.contains(&Action::Pass) { Action::Pass } else { legal[0].clone() }
            }
        };
        ev.extend(d.apply(a).unwrap());
    }
    panic!("never settled");
}

// ------------------------------------------------------------------ Unstable DNA

/// Upstream: a Type and an Attribute (not DIVINE) asked at the first Draw
/// Phase; every monster of both players, everywhere, becomes them; +100
/// ATK for each face-up monster on the field with both. Here: asked as the
/// Duel starts, the same otherwise.
#[test]
fn unstable_dna_rewrites_every_monster() {
    let mut d = fresh([&["unstable_dna"], &[]], deck(&[]));
    start_declaring(&mut d, &["dragon", "dark"]);
    up(&mut d, 0, 0, CELTIC);
    up(&mut d, 1, 0, SILVER_FANG);
    for r in [m(0, 0), m(1, 0), CardRef::hand(0, 0), CardRef::hand(1, 0)] {
        assert_eq!(d.race_of(r).as_deref(), Some("dragon"), "{r:?}");
        assert_eq!(d.attribute_of(r).as_deref(), Some("dark"), "{r:?}");
    }
    assert_eq!(d.atk(m(0, 0)), 1400 + 2 * 100);
    assert_eq!(d.atk(m(1, 0)), 1200, "the boost is yours only");
}

#[test]
fn unstable_dna_offers_no_divine() {
    let mut d = fresh([&["unstable_dna"], &[]], deck(&[]));
    for _ in 0..300 {
        if matches!(d.prompt().kind, PromptKind::Declare { .. }) {
            let opts = d.declare_options();
            if opts.iter().any(|(_, l)| l.to_lowercase() == "dark") {
                assert!(!opts.iter().any(|(_, l)| l.to_lowercase() == "divine"), "{opts:?}");
                return;
            }
            d.apply(Action::Declare { value: opts[0].0 }).unwrap();
            continue;
        }
        let legal = d.legal_actions();
        let a = if legal.contains(&Action::Pass) { Action::Pass } else { legal[0].clone() };
        d.apply(a).unwrap();
    }
    panic!("no Attribute asked");
}

// ------------------------------------------------------------------ Genetic Override

/// Upstream: your monsters everywhere have every Type and Attribute; the
/// opponent's become a declared Type and Attribute (DIVINE offered); +300
/// ATK for each monster on the field, face-down ones too. Here: the same.
#[test]
fn genetic_override_gives_you_everything_and_them_one() {
    let mut d = fresh([&["genetic_override"], &[]], deck(&[]));
    start_declaring(&mut d, &["fiend", "divine"]);
    assert_eq!(d.attributes_of(CardRef::hand(0, 0)).len(), 7);
    assert!(d.races_of(CardRef::hand(0, 0)).iter().any(|r| r == "divine-beast"));
    up(&mut d, 0, 0, CELTIC);
    up(&mut d, 1, 0, CELTIC);
    d.players[1].monsters[1] = Some(FieldCard::new(SILVER_FANG, Position::FaceDownDefense, 0));
    assert_eq!(d.race_of(m(1, 0)).as_deref(), Some("fiend"));
    assert_eq!(d.attribute_of(m(1, 0)).as_deref(), Some("divine"));
    assert_eq!(d.atk(m(0, 0)), 1400 + 3 * 300);
}

// ------------------------------------------------------------------ Duelist Kingdom Rules

/// Upstream: Terraforming's Field Spell in the starting hand; +30% of the
/// original ATK/DEF while you control a face-up Field Spell; Level 5 or
/// higher monsters need no Tributes. Anime Rule #3's loss is gone. Here:
/// the same.
#[test]
fn duelist_kingdom_rules_boosts_with_your_field_spell() {
    let d = fresh([&["duelist_kingdom_rules"], &[]], deck(&[MOUNTAIN]));
    assert!(d.players[0].hand.contains(&MOUNTAIN));

    let mut d = duel([&["duelist_kingdom_rules"], &[]], &[BEWD], &[SILVER_FANG; 10]);
    up(&mut d, 0, 0, CELTIC);
    assert_eq!(d.atk(m(0, 0)), 1400, "no loss without a Field Spell");
    d.players[1].field_zone = Some(FieldCard::new(MOUNTAIN, Position::FaceUpAttack, 0));
    assert_eq!(d.atk(m(0, 0)), 1400, "not the opponent's");
    d.players[1].field_zone = None;
    d.players[0].field_zone = Some(FieldCard::new(MOUNTAIN, Position::FaceUpAttack, 0));
    assert_eq!(d.atk(m(0, 0)), 1400 + 420);
    assert_eq!(d.def(m(0, 0)), 1200 + 360);
    assert!(d.legal_actions().contains(&Action::NormalSummon { hand_idx: 0, tributes: vec![] }), "no Tributes");
}

// ------------------------------------------------------------------ Agents of Heaven

/// Upstream: once per turn, activating a Field Spell may Special Summon up
/// to 3 Agents from the Deck (at chaining); a Normal Summoned Agent fetches
/// the Sanctuary; Agents are unaffected by the opponent's Spells and Traps
/// while the Sanctuary is face-up. Here: the same.
#[test]
fn agents_of_heaven_calls_agents_with_a_field_spell() {
    let mut d = duel([&["agents_of_heaven"], &[]], &[SANCTUARY], &[VENUS, VENUS, VENUS, VENUS, SILVER_FANG]);
    d.players[1].spell_traps[0] = Some(FieldCard::new(MST, Position::FaceDownDefense, 0));
    d.apply(Action::Activate { source: CardRef::hand(0, 0), targets: vec![] }).unwrap();
    // At chaining: asked before the opponent can answer the Field Spell.
    assert_eq!(d.prompt().player, 0);
    assert_eq!(d.chain().len(), 1);
    let calls: Vec<Vec<CardRef>> = sigil_actions(&d)
        .into_iter()
        .filter_map(|a| match a {
            Action::Activate { targets, .. } => Some(targets),
            _ => None,
        })
        .collect();
    assert!(calls.iter().all(|t| (1..=3).contains(&t.len())), "1 to 3 Agents");
    let three = calls.into_iter().find(|t| t.len() == 3).expect("3 Agents");
    d.apply(Action::Activate { source: CardRef::sigil(0, 0), targets: three }).unwrap();
    // No chain link of its own: the Agents are there before anything resolves.
    assert_eq!(d.chain().len(), 1);
    assert_eq!(on_field(&d, 0), vec![VENUS, VENUS, VENUS]);
    // Then the opponent may answer the Field Spell.
    assert_eq!(d.prompt().player, 1);
    settle(&mut d, false);
    assert!(d.players[0].field_zone.is_some());
}

/// Upstream: declining doesn't use the once-per-turn. Here: the same.
#[test]
fn agents_of_heaven_can_be_declined() {
    let mut d = duel([&["agents_of_heaven"], &[]], &[SANCTUARY, SANCTUARY], &[VENUS, VENUS, SILVER_FANG]);
    d.apply(Action::Activate { source: CardRef::hand(0, 0), targets: vec![] }).unwrap();
    assert!(!sigil_actions(&d).is_empty());
    settle(&mut d, false);
    assert!(on_field(&d, 0).is_empty(), "declined");
    // A second Field Spell this turn: asked again.
    d.apply(Action::Activate { source: CardRef::hand(0, 0), targets: vec![] }).unwrap();
    assert!(!sigil_actions(&d).is_empty(), "still unused");
    settle(&mut d, true);
    assert!(on_field(&d, 0).contains(&VENUS));
    // Used: not a third time.
    d.players[0].hand = vec![SANCTUARY];
    d.apply(Action::Activate { source: CardRef::hand(0, 0), targets: vec![] }).unwrap();
    assert!(sigil_actions(&d).is_empty(), "once per turn");
}

#[test]
fn agents_of_heaven_fetches_the_sanctuary() {
    let mut d = duel([&["agents_of_heaven"], &[]], &[VENUS], &[SILVER_FANG, SANCTUARY, SILVER_FANG]);
    let a = d
        .legal_actions()
        .into_iter()
        .find(|a| matches!(a, Action::NormalSummon { hand_idx: 0, .. }))
        .unwrap();
    d.apply(a).unwrap();
    settle(&mut d, true);
    assert!(d.players[0].hand.contains(&SANCTUARY));
}

#[test]
fn agents_of_heaven_shields_agents_from_the_opponent_only() {
    let mut d = duel([&["agents_of_heaven"], &[]], &[DARK_HOLE], &[SILVER_FANG; 10]);
    up(&mut d, 0, 0, VENUS);
    d.players[0].field_zone = Some(FieldCard::new(SANCTUARY, Position::FaceUpAttack, 0));
    let mut mine = d.clone();
    play(&mut mine, 0, DARK_HOLE, vec![]);
    assert!(on_field(&mine, 0).is_empty(), "your own Spells still apply");
    d.players[0].hand.clear();
    play_to_main1(&mut d, 4);
    d.players[1].hand = vec![DARK_HOLE];
    play(&mut d, 1, DARK_HOLE, vec![]);
    assert_eq!(on_field(&d, 0), vec![VENUS]);
}

// ------------------------------------------------------------------ Royal Guard

/// Upstream: Loyalty's control lock; Solemn Relic's first negation, and
/// that card's names can't be activated by the opponent for the rest of
/// the Duel; Protection Charm's ward, 2 curses. Here: the same.
#[test]
fn royal_guard_negates_and_locks_the_name() {
    let mut d = duel([&["royal_guard"], &[]], &[], &[SILVER_FANG; 10]);
    up(&mut d, 0, 0, CELTIC);
    play_to_main1(&mut d, 4);
    d.players[1].hand = vec![OOKAZI, OOKAZI, CHANGE_OF_HEART];
    play(&mut d, 1, OOKAZI, vec![]);
    assert_eq!(d.players[0].lp, 8000, "negated");
    let ookazi = d.players[1].hand.iter().position(|&c| c == OOKAZI).unwrap();
    assert!(activations(&d, CardRef::hand(1, ookazi)).is_empty(), "its name is locked");
    // Loyalty's lock: the Spell may resolve, but control doesn't change.
    let coh = d.players[1].hand.iter().position(|&c| c == CHANGE_OF_HEART).unwrap();
    let act = Action::Activate { source: CardRef::hand(1, coh), targets: vec![m(0, 0)] };
    if d.legal_actions().contains(&act) {
        d.apply(act).unwrap();
        settle(&mut d, false);
    }
    assert_eq!(on_field(&d, 0), vec![CELTIC], "no control change");
    assert!(on_field(&d, 1).is_empty());
}

#[test]
fn royal_guard_wards_two_curses() {
    let data = data();
    let mut run = run_with(&data, &["royal_guard"]);
    run.curses = vec!["frailty".into(), "tax".into(), "frailty".into()];
    run.curse_seed = 42;
    assert_eq!(run.warded_curses(&data).len(), 2);
    assert_eq!(run.duel_curses(&data).len(), 1);
    run.curses.push("relic_seal".into());
    assert!(run.warded_curses(&data).is_empty());
}

// ------------------------------------------------------------------ Spell Ambush

/// Upstream: Set Spells can be activated in the opponent's turn, even the
/// turn they were Set; once per turn one so activated returns to the hand
/// instead of the GY; at the start of your Standby Phase, 1 of the
/// opponent's Spells/Traps may return to the hand. Here: the same.
#[test]
fn spell_ambush_springs_a_set_spell_and_keeps_it() {
    let mut d = duel([&["spell_ambush"], &[]], &[OOKAZI], &[SILVER_FANG; 10]);
    d.apply(Action::SetSpellTrap { hand_idx: 0 }).unwrap();
    settle(&mut d, false);
    let z = d.players[0].spell_traps.iter().position(|f| f.as_ref().is_some_and(|f| f.card == OOKAZI)).unwrap();
    let set = CardRef::spell_trap(0, z);
    let mut fired = false;
    for _ in 0..200 {
        let spring = Action::Activate { source: set, targets: vec![] };
        let legal = d.legal_actions();
        if d.turn_player == 1 && d.prompt().player == 0 && legal.contains(&spring) {
            d.apply(spring).unwrap();
            settle(&mut d, false);
            fired = true;
            break;
        }
        let a = [Action::Pass, Action::NextPhase, Action::EndTurn]
            .into_iter()
            .find(|a| legal.contains(a))
            .unwrap_or_else(|| legal[0].clone());
        d.apply(a).unwrap();
    }
    assert!(fired, "activated in the opponent's turn");
    assert_eq!(d.players[1].lp, 8000 - 800);
    assert!(d.players[0].hand.contains(&OOKAZI), "back to the hand");
    assert!(!d.players[0].graveyard.contains(&OOKAZI));
}

#[test]
fn spell_ambush_returns_an_opponents_spell_trap() {
    let mut d = duel([&["spell_ambush"], &[]], &[], &[SILVER_FANG; 10]);
    play_to_main1(&mut d, 4);
    d.players[1].spell_traps[0] = Some(FieldCard::new(MST, Position::FaceDownDefense, 0));
    play_to_main1(&mut d, 5);
    assert!(d.players[1].spell_traps[0].is_none());
    assert!(d.players[1].hand.contains(&MST));
}

// ------------------------------------------------------------------ Doomsday Clock

/// Upstream: 300 damage at the start of the opponent's Standby Phase, 100
/// more after each strike that hurt; once per turn your first effect damage
/// is blocked and added to the next strike. Here: the same.
#[test]
fn doomsday_clock_strikes_harder_and_stores_blocked_damage() {
    let mut d = duel([&["doomsday_clock"], &[]], &[], &[SILVER_FANG; 10]);
    play_to_main1(&mut d, 4);
    assert_eq!(d.players[1].lp, 8000 - 300);
    d.players[1].hand = vec![OOKAZI, OOKAZI];
    play(&mut d, 1, OOKAZI, vec![]);
    assert_eq!(d.players[0].lp, 8000, "the first is blocked");
    play(&mut d, 1, OOKAZI, vec![]);
    assert_eq!(d.players[0].lp, 8000 - 800, "once per turn");
    play_to_main1(&mut d, 6);
    assert_eq!(d.players[1].lp, 8000 - 300 - (400 + 800));
}

// ------------------------------------------------------------------ Jar of Greed

/// Upstream: the three jars' run effects (it is the one fusion that keeps
/// its pieces'), a free sigil in each shop, and 1 more card in your first
/// Standby Phase. Here: the same.
#[test]
fn jar_of_greed_draws_once_and_keeps_the_jars() {
    let mut d = fresh([&["jar_of_greed"], &[]], deck(&[]));
    play_to_main1(&mut d, 1);
    assert_eq!(d.players[0].hand.len(), 6);
    play_to_main1(&mut d, 3);
    assert_eq!(d.players[0].hand.len(), 7, "once per Duel");

    let data = data();
    let jar = data.sigil("jar_of_greed").unwrap();
    for piece in ["dice_jar", "cyber_jar", "morphing_jar_2"] {
        for e in &data.sigil(piece).unwrap().run {
            assert!(jar.run.contains(e), "{piece}: {e:?}");
        }
    }
    let mut run = run_with(&data, &["jar_of_greed"]);
    run.shop = Some(ShopOffer { sigils: vec![("dragon_crest".into(), false)], ..Default::default() });
    run.greed_free_sigil(&data);
    assert_eq!(run.offer_sigil_price(&data, 0), 0);
    let mut run = run_with(&data, &[]);
    run.shop = Some(ShopOffer { sigils: vec![("dragon_crest".into(), false)], ..Default::default() });
    run.greed_free_sigil(&data);
    assert!(run.offer_sigil_price(&data, 0) > 0);
}

// ------------------------------------------------------------------ Divine Gambler

/// Upstream: you choose every coin toss and die roll of yours. Here: the
/// same, asked as each toss is made.
#[test]
fn divine_gambler_chooses_the_die() {
    let mut d = duel([&["divine_gambler"], &[]], &[GRACEFUL_DICE], &[SILVER_FANG; 10]);
    up(&mut d, 0, 0, CELTIC);
    d.apply(Action::Activate { source: CardRef::hand(0, 0), targets: vec![] }).unwrap();
    choosing(&mut d, 6);
    assert_eq!(d.atk(m(0, 0)), 1400 + 600);
}

/// Upstream: an Archfiend's die is chosen too. Here: the same, asked
/// before the link it answers resolves.
#[test]
fn divine_gambler_chooses_an_archfiends_die() {
    let mut d = duel([&["divine_gambler"], &[]], &[], &[SILVER_FANG; 10]);
    up(&mut d, 0, 0, VILEPAWN);
    play_to_main1(&mut d, 4);
    d.players[1].hand = vec![CHANGE_OF_HEART];
    d.apply(Action::Activate { source: CardRef::hand(1, 0), targets: vec![m(0, 0)] }).unwrap();
    let mut asked = false;
    for _ in 0..50 {
        if let PromptKind::ChooseToss { die, .. } = d.prompt().kind {
            assert!(die && d.prompt().player == 0);
            assert_eq!(d.chain().len(), 1, "the link waits");
            asked = true;
            d.apply(Action::ChooseToss { face: 3 }).unwrap();
            continue;
        }
        let legal = d.legal_actions();
        if d.prompt().kind == PromptKind::Idle && legal.contains(&Action::NextPhase) {
            break;
        }
        d.apply(if legal.contains(&Action::Pass) { Action::Pass } else { legal[0].clone() }).unwrap();
    }
    assert!(asked);
    assert_eq!(on_field(&d, 0), vec![VILEPAWN], "a 3: Change of Heart negated");
}

#[test]
fn divine_gambler_chooses_the_coin() {
    let mut d = duel([&["divine_gambler"], &[]], &[], &[SILVER_FANG; 10]);
    up(&mut d, 0, 0, TIME_WIZARD);
    up(&mut d, 1, 0, BEWD);
    let targets = activations(&d, m(0, 0)).into_iter().next().expect("Time Wizard's effect");
    d.apply(Action::Activate { source: m(0, 0), targets }).unwrap();
    choosing(&mut d, 1);
    assert!(on_field(&d, 1).is_empty(), "heads");
}

// ------------------------------------------------------------------ XxOverkillstreak420xX

/// Upstream: a random 20-100 coins for each full 1,000 overkill. Here: the
/// same, each 1,000 its own roll.
#[test]
fn overkill_streak_pays_a_random_bounty_per_thousand() {
    let data = data();
    let run = run_with(&data, &["overkill_streak"]);
    let mut st = DuelStats::default();
    st.overkill = 3000;
    let mut score = Scorecard::default();
    run.sigil_coins_with(&data, true, &st, &Holdings::default(), &mut score);
    let line = score.lines.iter().find(|l| l.label == "XxOverkillstreak420xX").expect("its line");
    assert!((60..=300).contains(&line.coins), "{}", line.coins);
    let mut score = Scorecard::default();
    run.sigil_coins_with(&data, false, &st, &Holdings::default(), &mut score);
    assert!(score.lines.is_empty(), "a win only");
}

// ------------------------------------------------------------------ Lucky Loot

/// Upstream: after a win, 3 copies of a card chosen from the beaten Deck;
/// not for the Copycat and Dueling Engine duelists. Here: the same.
#[test]
fn lucky_loot_adds_three_copies_of_the_chosen_card() {
    let data = data();
    let mut save = SaveData::new(Mode::Rogue, 0, StartKind::Scratch, &db(), Some(&data), 7);
    let mut run = run_with(&data, &["lucky_loot"]);
    run.pending.push(PendingChoice {
        sigil: "lucky_loot".into(),
        kind: ChoiceKind::LootCard,
        options: vec![CELTIC.to_string()],
        count: 0,
        rerolls: 0,
    });
    save.rogue = Some(run);
    assert!(save.pick_loot_card(&data, BEWD).is_err(), "not on offer");
    let before = save.owned(CELTIC);
    save.pick_loot_card(&data, CELTIC).unwrap();
    assert_eq!(save.owned(CELTIC), before + 3);
    assert!(save.rogue.as_ref().unwrap().pending.is_empty());
}

// ------------------------------------------------------------------ Sudden Death

/// Upstream: both players at exactly 2,000 LP; victory coins x3, x6 when
/// won by turn 6 (a turn later going second). Here: the same.
#[test]
fn sudden_death_sets_both_lp_and_multiplies_the_coins() {
    let data = data();
    let run = run_with(&data, &["sudden_death"]);
    assert_eq!(run.duel_lp(&data), [2000, 2000]);
    let mut cfg = DuelConfig::default();
    run.apply_sigil_rules(&data, 0, &mut cfg);
    assert_eq!(cfg.starting_lp, Some([2000, 2000]));
    for (turn, second, total) in [(5, false, 600), (7, true, 600), (7, false, 300)] {
        let mut st = DuelStats::default();
        st.turn = turn;
        st.went_second = second;
        let mut score = Scorecard::default();
        score.total = 100;
        run.sigil_coins(&data, true, &st, &mut score);
        assert_eq!(score.total, total, "turn {turn}");
    }
}

// ------------------------------------------------------------------ Copycat Mirror

/// Upstream: before each Duel, choose 1 other owned relic (in the order
/// gained, no mirrors, Blank Relic, Deck Thinning, Singleton Pact or choice
/// relics) to copy; once per turn, a copy of a monster the opponent Normal
/// or Special Summons. Here: the same.
#[test]
fn copycat_mirror_asks_which_sigil_to_copy() {
    let data = data();
    let mut run = run_with(&data, &["copycat_mirror", "dragon_crest", "blank_relic", "warrior_blade", "deck_thinning"]);
    assert_eq!(run.copy_options(&data), ids(&["dragon_crest", "warrior_blade"]));
    assert!(run.ask_copy(&data));
    assert_eq!(run.pending_choice().unwrap().kind, ChoiceKind::CopySigil);
    assert!(run.answer_copy("blank_relic").is_err());
    run.answer_copy("warrior_blade").unwrap();
    assert!(!run.ask_copy(&data), "answered");
    run.begin_duel(&data, 3);
    assert_eq!(run.mirror_copy.as_deref(), Some("warrior_blade"));

    let mut run = run_with(&data, &["copycat_mirror", "dragon_crest"]);
    assert!(!run.ask_copy(&data), "one option needs no question");
    run.begin_duel(&data, 3);
    assert_eq!(run.mirror_copy.as_deref(), Some("dragon_crest"));
}

#[test]
fn copycat_mirror_copies_a_summoned_monster() {
    let mut d = duel([&["copycat_mirror"], &[]], &[], &[SILVER_FANG; 10]);
    play_to_main1(&mut d, 4);
    d.players[1].hand = vec![CELTIC, CELTIC];
    let a = d.legal_actions().into_iter().find(|a| matches!(a, Action::NormalSummon { hand_idx: 0, .. })).unwrap();
    d.apply(a).unwrap();
    settle(&mut d, true);
    assert_eq!(on_field(&d, 0), vec![CELTIC]);
    let f = d.players[0].monsters.iter().flatten().next().unwrap();
    assert!(!f.proper, "ignoring its Summoning conditions");
}

#[test]
fn magic_mirror_skips_deck_thinning_and_singleton_pact() {
    let data = data();
    let mut run = run_with(&data, &["magic_mirror", "deck_thinning", "singleton_pact"]);
    run.begin_duel(&data, 3);
    assert_eq!(run.mirror_copy, None);
}

// ------------------------------------------------------------------ The run's fusions

/// The last 27: each fuses from its pieces (Unstable DNA from its two
/// required ones and 1 Surgery), at upstream's price.
#[test]
fn the_last_fusions_fuse_from_their_pieces() {
    let data = data();
    let prices = [
        ("fusion_gate", 290),
        ("jar_of_greed", 300),
        ("divine_gambler", 285),
        ("scapegoat_pasture", 370),
        ("union_buster", 255),
        ("unstable_dna", 485),
        ("genetic_override", 755),
        ("grand_ritual_altar", 175),
        ("guardians_armory", 215),
        ("insect_swarm", 245),
        ("eternal_garden", 260),
        ("machine_kings_coating", 270),
        ("living_monolith", 280),
        ("overkill_streak", 140),
        ("duelist_kingdom_rules", 210),
        ("perfect_adaptation", 180),
        ("gaias_bulwark", 150),
        ("oblivion_fusion_destruction", 320),
        ("unbound_rite", 190),
        ("lucky_loot", 155),
        ("agents_of_heaven", 250),
        ("doomsday_clock", 110),
        ("royal_guard", 370),
        ("copycat_mirror", 210),
        ("spell_ambush", 300),
        ("thousand_hand_rite", 340),
        ("sudden_death", 160),
    ];
    for (id, price) in prices {
        let s = data.sigil(id).unwrap_or_else(|| panic!("no sigil {id}"));
        assert_eq!(s.price, price, "{id}");
        assert!(s.is_fusion(), "{id}");
        if id == "genetic_override" {
            continue;
        }
        let mut pieces: Vec<String> = s.fusion_required.clone();
        pieces.extend(s.fusion.iter().filter(|p| !s.fusion_required.contains(p)).cloned());
        pieces.truncate(s.pieces_needed());
        let mut run = RogueRun::new(&data, 1);
        let (last, rest) = pieces.split_last().unwrap();
        for p in rest {
            assert!(run.add_sigil(&data, p).is_none(), "{id}: {p} alone");
        }
        let f = run.add_sigil(&data, last).expect(id);
        assert_eq!(f.result, id);
        assert_eq!(f.materials.len(), pieces.len(), "{id}");
        assert_eq!(run.sigils, ids(&[id]), "{id}");
    }
}

/// Upstream: 3 of the 6 Surgeries make Attribute Mutation; one gained after
/// is taken in quietly.
#[test]
fn attribute_mutation_takes_any_three_surgeries() {
    let data = data();
    let mut run = RogueRun::new(&data, 1);
    assert!(run.add_sigil(&data, "water_transplant").is_none());
    assert!(run.add_sigil(&data, "dark_transplant").is_none());
    let f = run.add_sigil(&data, "wind_transplant").expect("3 of 6");
    assert_eq!(f.result, "attribute_mutation");
    assert_eq!(f.materials, ids(&["dark_transplant", "water_transplant", "wind_transplant"]));
    assert!(run.add_sigil(&data, "fire_transplant").is_none());
    assert_eq!(run.sigils, ids(&["attribute_mutation"]), "taken in quietly");
}

/// Upstream: Unstable DNA (DNA Rewrite, Kindred Bond and a Surgery) fuses
/// first, then Genetic Override from it and Attribute Mutation, in the same
/// gain; once owned, none of their pieces is offered again.
#[test]
fn genetic_override_fuses_from_two_fusions_in_one_gain() {
    let data = data();
    let mut run = RogueRun::new(&data, 1);
    for s in ["light_transplant", "dark_transplant", "fire_transplant", "dna_rewrite"] {
        run.add_sigil(&data, s);
    }
    assert_eq!(run.sigils, ids(&["attribute_mutation", "dna_rewrite"]));
    let offer = data.obtainable(&run.sigils);
    assert!(offer.contains(&"kindred_bond".to_string()));
    assert!(!offer.contains(&"water_transplant".to_string()), "Unstable DNA isn't open yet");
    assert!(run.add_sigil(&data, "kindred_bond").is_none());
    let offer = data.obtainable(&run.sigils);
    assert!(offer.contains(&"water_transplant".to_string()), "Unstable DNA is open");
    let f = run.add_sigil(&data, "water_transplant").expect("Unstable DNA");
    assert_eq!(f.result, "unstable_dna");
    assert_eq!(f.materials, ids(&["dna_rewrite", "kindred_bond", "water_transplant"]));
    let next = f.then.as_deref().expect("Genetic Override, at once");
    assert_eq!(next.result, "genetic_override");
    assert_eq!(f.all().len(), 2);
    assert_eq!(run.sigils, ids(&["genetic_override"]));
    let offer = data.obtainable(&run.sigils);
    for s in ["light_transplant", "earth_transplant", "dna_rewrite", "kindred_bond", "attribute_mutation", "unstable_dna"] {
        assert!(!offer.contains(&s.to_string()), "{s}");
    }
}

/// Upstream: a piece shared by several fusions stays on offer until every
/// fusion that uses it is owned.
#[test]
fn shared_pieces_stay_on_offer() {
    let data = data();
    let offer = data.obtainable(&ids(&["fusion_gate"]));
    assert!(offer.contains(&"fusion_time".to_string()) && offer.contains(&"fusion_chamber".to_string()), "Oblivion needs them");
    assert!(!offer.contains(&"fusion_dividend".to_string()));
    let offer = data.obtainable(&ids(&["fusion_gate", "oblivion_fusion_destruction"]));
    assert!(!offer.contains(&"fusion_time".to_string()) && !offer.contains(&"fusion_chamber".to_string()));
    let offer = data.obtainable(&ids(&["grand_ritual_altar"]));
    assert!(offer.contains(&"ritual_incense".to_string()), "Thousand-Hand Rite needs it");
}

// ------------------------------------------------------------------ Fused stock

/// Upstream: a fused sigil that took in a stock sigil weighs that pool's
/// cards ×4 among the shop's singles (at most 30, after the Deck's own
/// multipliers; FUSED_STOCK). Here: the same.
#[test]
fn fused_stock_weighs_the_absorbed_pool_up() {
    let db = db();
    let data = data();
    let RunEffect::ShopStock { cards, .. } = data.sigil("harpie_feather").unwrap().run.iter().find(|e| matches!(e, RunEffect::ShopStock { .. })).unwrap().clone() else {
        unreachable!()
    };
    let eligible = vec![cards[0], SILVER_FANG];
    let weight = |owned: &[&str]| {
        let owned: Vec<String> = owned.iter().map(|s| s.to_string()).collect();
        let aff = Affinity::neutral(&data, &owned);
        let m = stock_multipliers(&db, &data, &aff, &eligible);
        (m.get(&cards[0]).copied().unwrap_or(1.0), m.get(&SILVER_FANG).copied().unwrap_or(1.0))
    };
    assert_eq!(weight(&["harpie_lady_sisters_nest"]), (4.0, 1.0), "the Harpie pool, nothing else");
    assert_eq!(weight(&[]), (1.0, 1.0));
    // Not the piece itself: it stocks its cards (a slot) instead.
    assert_eq!(weight(&["harpie_feather"]), (1.0, 1.0));
    // Oblivion keeps Fusion Chamber's slot as well as the weight.
    let oblivion = data.sigil("oblivion_fusion_destruction").unwrap();
    assert!(oblivion.run.iter().any(|e| matches!(e, RunEffect::ShopStock { .. })));
    assert!(oblivion.run.contains(&RunEffect::FusedStock { of: "fusion_chamber".into() }));
}

// ------------------------------------------------------------------ Tokens

/// Every Token a sigil summons is a card: in the card database, or one of
/// upstream's custom Tokens in tokens.json (never in cards.db).
#[test]
fn every_sigil_token_is_a_card() {
    let db = db();
    let data = data();
    let custom: Vec<CardData> =
        serde_json::from_str(&std::fs::read_to_string(format!("{ROGUE_DIR}/tokens.json")).unwrap()).unwrap();
    // The art is supplied separately: checked when it's there.
    let art = std::path::Path::new(&format!("{}/../assets/img/cards_cropped", env!("CARGO_MANIFEST_DIR"))).is_dir();
    for t in &custom {
        assert!(db.get(t.id).is_none(), "{}: a custom Token, not in cards.db", t.name);
        let pic = std::path::Path::new(&format!("{}/../assets/img/cards_cropped/{}.jpg", env!("CARGO_MANIFEST_DIR"), t.id)).exists();
        assert!(!art || pic, "{}: art", t.name);
    }
    for s in &data.sigils {
        for id in token_ids(&serde_json::to_value(&s.effects).unwrap()) {
            let known = db.get(id).is_some() || s.tokens.iter().any(|t| t.id == id);
            assert!(known, "{}: Token {id}", s.id);
        }
    }
}
