//! Pharaonic Guardian card effects, against the real card database.

use std::sync::OnceLock;

use duel_core::card::{CardKind, Subtype};
use duel_core::engine::{PromptKind, WindowCause};
use duel_core::state::{FieldCard, TempBoost};
use duel_core::*;

const DB_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/data/cards/cards.db");

fn db() -> CardDb {
    static DB: OnceLock<CardDb> = OnceLock::new();
    DB.get_or_init(|| CardDb::load(DB_PATH).unwrap()).clone()
}

/// The id of the card with this name.
fn id(name: &str) -> CardId {
    let db = db();
    let mut ids: Vec<CardId> = db.ids().into_iter().filter(|&i| db.get(i).unwrap().name == name).collect();
    ids.sort();
    *ids.first().unwrap_or_else(|| panic!("no card named {name}"))
}

const SILVER_FANG: CardId = 90357090; // EARTH beast L3 1200/800
const CELTIC: CardId = 91152256; // EARTH warrior L4 1400/1200
const BEWD: CardId = 89631139; // LIGHT dragon L8 3000/2500
const ELF: CardId = 15025844; // LIGHT spellcaster L4 800/2000
const POT: CardId = 55144522;
const DARK_HOLE: CardId = 53129443;
const POLY: CardId = 24094653;
const REBORN: CardId = 83764718;
const HEAVY_STORM: CardId = 19613556;
const MST: CardId = 5318639;
const HINOTAMA: CardId = 46130346;
const CARD_DESTRUCTION: CardId = 72892473;
const SWORDS: CardId = 72302403;
const MIRROR_FORCE: CardId = 44095762;
const UMI: CardId = 22702055;
const HARPIE_LADY: CardId = 76812113;
const NECROVALLEY: CardId = 47355498;
const WICKED_TOKEN: CardId = 65810490;
const SNAKE_TOKEN: CardId = 86801872;

/// Player 0 in Main Phase 1 of turn 1 holding `hand`; decks of Silver Fang.
fn duel(hand: &[CardId]) -> Duel {
    duel_seeded(hand, 0)
}

fn duel_seeded(hand: &[CardId], seed: u64) -> Duel {
    let cfg = DuelConfig { seed, ..Default::default() };
    let (mut d, _) = Duel::new(db(), [vec![SILVER_FANG; 40], vec![SILVER_FANG; 40]], cfg).unwrap();
    d.players[0].hand = hand.to_vec();
    while d.phase != Phase::Main1 {
        d.apply(Action::NextPhase).unwrap();
    }
    d
}

fn place(d: &mut Duel, p: PlayerId, zone: usize, id: CardId, pos: Position) {
    d.players[p].monsters[zone] = Some(FieldCard::new(id, pos, 0));
}

fn up(d: &mut Duel, p: PlayerId, zone: usize, id: CardId) {
    place(d, p, zone, id, Position::FaceUpAttack);
}

fn down(d: &mut Duel, p: PlayerId, zone: usize, id: CardId) {
    place(d, p, zone, id, Position::FaceDownDefense);
}

/// A card set face-down in a Spell & Trap Zone before this turn.
fn set_card(d: &mut Duel, p: PlayerId, zone: usize, id: CardId) {
    d.players[p].spell_traps[zone] = Some(FieldCard::new(id, Position::FaceDownDefense, 0));
}

/// A face-up Continuous Spell/Trap.
fn face_up_st(d: &mut Duel, p: PlayerId, zone: usize, id: CardId) {
    d.players[p].spell_traps[zone] = Some(FieldCard::new(id, Position::FaceUpAttack, 0));
}

fn field_spell(d: &mut Duel, p: PlayerId, id: CardId) {
    d.players[p].field_zone = Some(FieldCard::new(id, Position::FaceUpAttack, 0));
}

fn card_at(d: &Duel, r: CardRef) -> Option<CardId> {
    d.card_at(r)
}

fn activate(d: &mut Duel, id: CardId, targets: Vec<CardRef>) -> Vec<Event> {
    let idx = d.players[0].hand.iter().position(|&c| c == id).unwrap();
    d.apply(Action::Activate { source: CardRef::hand(0, idx), targets }).unwrap()
}

fn act(d: &mut Duel, source: CardRef, targets: Vec<CardRef>) -> Vec<Event> {
    d.apply(Action::Activate { source, targets }).unwrap()
}

fn has_activation(d: &Duel, source: CardRef) -> bool {
    d.legal_actions().iter().any(|a| matches!(a, Action::Activate { source: s, .. } if *s == source))
}

/// Make the choices asked for by a trigger (`ChooseTargets`).
fn choose(d: &mut Duel, targets: Vec<CardRef>) -> Vec<Event> {
    let PromptKind::ChooseTargets { source } = d.prompt().kind else { panic!("not choosing: {:?}", d.prompt()) };
    d.apply(Action::Activate { source, targets }).unwrap()
}

fn choosing(d: &Duel) -> bool {
    matches!(d.prompt().kind, PromptKind::ChooseTargets { .. })
}

/// Make the declaration that reads `label`.
fn declare(d: &mut Duel, label: &str) -> Vec<Event> {
    assert!(matches!(d.prompt().kind, PromptKind::Declare { .. }), "not declaring: {:?}", d.prompt());
    let opts = d.declare_options();
    let v = opts.iter().find(|(_, l)| l == label).unwrap_or_else(|| panic!("no {label} in {opts:?}")).0;
    d.apply(Action::Declare { value: v }).unwrap()
}

/// Pick the card `id` for the resolving effect.
fn pick_card(d: &mut Duel, id: CardId) -> Vec<Event> {
    assert!(picking(d), "not picking: {:?}", d.prompt());
    let card = d.pick_options().into_iter().find(|&r| d.card_at(r) == Some(id)).expect("can pick it");
    d.apply(Action::Pick { card }).unwrap()
}

fn picking(d: &Duel) -> bool {
    matches!(d.prompt().kind, PromptKind::Pick { .. })
}

fn declaring(d: &Duel) -> bool {
    matches!(d.prompt().kind, PromptKind::Declare { .. })
}

fn idle(d: &Duel) -> bool {
    d.prompt().kind == PromptKind::Idle
}

/// Play on (passing every window, ending every turn) until `stop` holds;
/// the events on the way.
fn play_until(d: &mut Duel, stop: impl Fn(&Duel) -> bool) -> Vec<Event> {
    let mut ev = Vec::new();
    for _ in 0..800 {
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

fn settle(d: &mut Duel) -> Vec<Event> {
    play_until(d, idle)
}

fn main1_of(turn: u32) -> impl Fn(&Duel) -> bool {
    move |d: &Duel| d.turn == turn && d.phase == Phase::Main1 && idle(d)
}

/// Player 0's Battle Phase on turn 3 (monsters placed before can attack).
fn to_battle(d: &mut Duel) {
    d.turn = 3;
    while d.phase != Phase::Battle {
        d.apply(Action::NextPhase).unwrap();
    }
    pass_windows(d);
}

/// Pass the response windows open now (entering a phase), so the turn
/// player can act.
fn pass_windows(d: &mut Duel) {
    while matches!(d.prompt().kind, PromptKind::Window { .. }) {
        d.apply(Action::Pass).unwrap();
    }
}

/// Player 1's Battle Phase on turn 2, with `monster` ready to attack in
/// their zone 0.
fn opponent_battle(d: &mut Duel, monster: CardId) {
    play_until(d, main1_of(2));
    up(d, 1, 0, monster);
    d.apply(Action::NextPhase).unwrap();
    assert_eq!(d.phase, Phase::Battle);
    pass_windows(d);
}

fn attack(d: &mut Duel, attacker: usize, target: AttackTarget) -> Vec<Event> {
    d.apply(Action::Attack { attacker, target }).unwrap()
}

fn can_attack(d: &Duel, attacker: usize, target: AttackTarget) -> bool {
    d.legal_actions().contains(&Action::Attack { attacker, target })
}

fn deck_ref(d: &Duel, p: PlayerId, id: CardId) -> CardRef {
    CardRef::new(p, Location::Deck, d.players[p].deck.iter().position(|&c| c == id).expect("in the deck"))
}

fn grave_ref(d: &Duel, p: PlayerId, id: CardId) -> CardRef {
    CardRef::grave(p, d.players[p].graveyard.iter().position(|&c| c == id).expect("in the GY"))
}

fn flip_summon(d: &mut Duel, zone: usize) -> Vec<Event> {
    d.apply(Action::FlipSummon { zone }).unwrap()
}

fn summon(d: &mut Duel, hand_idx: usize, tributes: Vec<usize>) -> Vec<Event> {
    d.apply(Action::NormalSummon { hand_idx, tributes }).unwrap()
}

// ------------------------------------------------------------------ data

#[test]
fn every_pharaonic_guardian_effect_card_has_effects_and_a_test() {
    let db = db();
    let pgd = db.set("PGD").expect("PGD is in the database");
    assert_eq!(pgd.cards.len(), 108);
    assert_eq!(pgd.released.as_deref(), Some("2003-07-18"));
    let src = include_str!("pgd_effects.rs");
    let mut effect_cards = 0;
    for (id, _) in &pgd.cards {
        let c = db.get(*id).unwrap();
        let normal = c.kind == CardKind::Monster && c.subtypes.contains(&Subtype::Normal);
        assert!(normal || !c.effects.is_empty(), "{} has no effects", c.name);
        if !normal {
            effect_cards += 1;
            let tested = src.contains(&format!("fn {}_", snake(&c.name)));
            assert!(tested, "{} has no test (fn {}_...)", c.name, snake(&c.name));
        }
    }
    assert_eq!(effect_cards, 102);
    // The Tokens are cards, but never in a pack or a deck.
    for token in [WICKED_TOKEN, SNAKE_TOKEN] {
        assert!(db.get(token).unwrap().is_token());
        assert!(!db.ids().contains(&token));
    }
}

/// A card name as a test function name prefix.
fn snake(name: &str) -> String {
    let mut out = String::new();
    for ch in name.chars() {
        match ch {
            'a'..='z' | '0'..='9' => out.push(ch),
            'A'..='Z' => out.push(ch.to_ascii_lowercase()),
            '\'' | '.' => {}
            _ => {
                if !out.ends_with('_') && !out.is_empty() {
                    out.push('_');
                }
            }
        }
    }
    let out = out.trim_end_matches('_').to_string();
    // Function names can't start with a digit (8-Claws Scorpion).
    if out.starts_with(|c: char| c.is_ascii_digit()) { format!("_{out}") } else { out }
}

// ---------------------------------------------------------- Fusion monster

#[test]
fn reaper_on_the_nightmare_is_fused_from_spirit_reaper_and_nightmare_horse() {
    let reaper = id("Spirit Reaper");
    let horse = id("Nightmare Horse");
    let fusion = id("Reaper on the Nightmare");
    let rush = id("Rush Recklessly");
    let mut d = duel(&[POLY, reaper, horse, rush]);
    d.players[0].extra = vec![fusion];
    activate(&mut d, POLY, vec![CardRef::extra(0, 0), CardRef::hand(0, 1), CardRef::hand(0, 2)]);
    settle(&mut d);
    assert_eq!(card_at(&d, CardRef::monster(0, 2)), Some(fusion));
    // It attacks directly past a monster, and makes the opponent discard.
    up(&mut d, 1, 0, BEWD);
    to_battle(&mut d);
    d.players[0].monsters[2].as_mut().unwrap().placed_turn = 0;
    assert!(can_attack(&d, 2, AttackTarget::Direct));
    let before = d.players[1].hand.len();
    attack(&mut d, 2, AttackTarget::Direct);
    settle(&mut d);
    assert_eq!(d.players[1].lp, 8000 - 800);
    assert_eq!(d.players[1].hand.len(), before - 1);
    // Targeted by Rush Recklessly: destroyed once it resolves. (Book of
    // Moon wouldn't do it: face-down, its effect doesn't apply.)
    d.apply(Action::NextPhase).unwrap();
    activate(&mut d, rush, vec![CardRef::monster(0, 2)]);
    settle(&mut d);
    assert!(d.players[0].graveyard.contains(&fusion));
}

#[test]
fn spirit_reaper_survives_battle_but_not_being_targeted() {
    let reaper = id("Spirit Reaper");
    let rush = id("Rush Recklessly");
    let mut d = duel(&[rush]);
    up(&mut d, 0, 0, reaper);
    up(&mut d, 1, 0, BEWD);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    settle(&mut d);
    assert_eq!(card_at(&d, CardRef::monster(0, 0)), Some(reaper), "not destroyed by battle");
    assert_eq!(d.players[0].lp, 8000 - 2700);
    // A direct attack: a random discard.
    let mut d = duel(&[rush]);
    up(&mut d, 0, 0, reaper);
    to_battle(&mut d);
    let before = d.players[1].hand.len();
    attack(&mut d, 0, AttackTarget::Direct);
    settle(&mut d);
    assert_eq!(d.players[1].hand.len(), before - 1);
    // Rush Recklessly targets it: it resolves, then Spirit Reaper is
    // destroyed.
    d.apply(Action::NextPhase).unwrap();
    activate(&mut d, rush, vec![CardRef::monster(0, 0)]);
    settle(&mut d);
    assert!(d.players[0].graveyard.contains(&reaper));
    // Book of Moon sets it face-down first: its effect no longer applies.
    let moon = id("Book of Moon");
    let mut d = duel(&[moon]);
    up(&mut d, 0, 0, reaper);
    activate(&mut d, moon, vec![CardRef::monster(0, 0)]);
    settle(&mut d);
    assert_eq!(card_at(&d, CardRef::monster(0, 0)), Some(reaper));
}

#[test]
fn nightmare_horse_attacks_directly() {
    let horse = id("Nightmare Horse");
    let mut d = duel(&[]);
    up(&mut d, 0, 0, horse);
    up(&mut d, 1, 0, BEWD);
    to_battle(&mut d);
    assert!(can_attack(&d, 0, AttackTarget::Direct));
}

// ----------------------------------------------------- summoning limits

#[test]
fn fushioh_richie_is_summoned_by_great_dezard_and_revives_a_zombie() {
    let richie = id("Fushioh Richie");
    let mummy = id("Poison Mummy");
    let d = duel(&[richie]);
    assert!(!d.legal_actions().iter().any(|a| matches!(a, Action::NormalSummon { .. } | Action::SetMonster { .. })));
    // Flipped face-up: it may Special Summon a Zombie from the GY.
    let mut d = duel(&[]);
    down(&mut d, 0, 0, richie);
    d.players[0].graveyard.push(mummy);
    flip_summon(&mut d, 0);
    assert!(choosing(&d));
    choose(&mut d, vec![CardRef::grave(0, 0)]);
    settle(&mut d);
    assert!(d.players[0].monsters.iter().flatten().any(|m| m.card == mummy));
    // It negates and destroys Spells that target it.
    let moon = id("Book of Moon");
    d.players[0].hand = vec![moon];
    let z = (0..5).find(|&z| card_at(&d, CardRef::monster(0, z)) == Some(richie)).unwrap();
    activate(&mut d, moon, vec![CardRef::monster(0, z)]);
    settle(&mut d);
    assert!(d.players[0].monsters[z].as_ref().unwrap().position.is_face_up());
    assert!(d.players[0].graveyard.contains(&moon));
}

#[test]
fn great_dezard_negates_targeting_after_one_win_and_becomes_fushioh_after_two() {
    let dezard = id("Great Dezard");
    let richie = id("Fushioh Richie");
    let moon = id("Book of Moon");
    let mut d = duel(&[moon, moon]);
    up(&mut d, 0, 0, dezard);
    up(&mut d, 1, 0, CELTIC);
    up(&mut d, 1, 1, SILVER_FANG);
    d.players[0].deck.push(richie);
    // No wins yet: Book of Moon works.
    assert!(!has_activation(&d, CardRef::monster(0, 0)));
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    settle(&mut d);
    assert_eq!(d.players[0].monsters[0].as_ref().unwrap().total_kills, 1);
    d.apply(Action::NextPhase).unwrap();
    activate(&mut d, moon, vec![CardRef::monster(0, 0)]);
    settle(&mut d);
    assert!(d.players[0].monsters[0].as_ref().unwrap().position.is_face_up(), "Book of Moon negated");
    assert!(!has_activation(&d, CardRef::monster(0, 0)), "one win is not enough");
    // A second win: Tribute it for Fushioh Richie from the Deck.
    d.players[0].monsters[0].as_mut().unwrap().total_kills = 2;
    let deck = deck_ref(&d, 0, richie);
    act(&mut d, CardRef::monster(0, 0), vec![deck]);
    settle(&mut d);
    assert_eq!(card_at(&d, CardRef::monster(0, 2)), Some(richie));
    assert!(d.players[0].monsters[2].as_ref().unwrap().proper);
    assert!(d.players[0].graveyard.contains(&dezard));
}

#[test]
fn lava_golem_is_given_to_the_opponent_and_burns_its_controller() {
    let golem = id("Lava Golem");
    let mut d = duel(&[golem, CELTIC]);
    up(&mut d, 1, 0, CELTIC);
    up(&mut d, 1, 1, SILVER_FANG);
    assert!(!d.legal_actions().iter().any(|a| matches!(a, Action::NormalSummon { hand_idx: 0, .. })));
    act(&mut d, CardRef::hand(0, 0), vec![CardRef::monster(1, 0), CardRef::monster(1, 1)]);
    settle(&mut d);
    assert!(d.players[1].monsters.iter().flatten().any(|m| m.card == golem));
    assert_eq!(d.players[1].graveyard.len(), 2);
    // You can't Normal Summon this turn.
    assert!(!d.legal_actions().iter().any(|a| matches!(a, Action::NormalSummon { .. } | Action::SetMonster { .. })));
    // Its controller takes 1000 in their Standby Phase.
    play_until(&mut d, main1_of(2));
    assert_eq!(d.players[1].lp, 7000);
    assert_eq!(d.players[0].lp, 8000);
}

#[test]
fn dark_dust_spirit_clears_the_field_and_goes_back_to_the_hand() {
    let spirit = id("Dark Dust Spirit");
    let mut d = duel(&[spirit]);
    up(&mut d, 0, 0, SILVER_FANG);
    up(&mut d, 0, 1, CELTIC);
    up(&mut d, 1, 0, BEWD);
    down(&mut d, 1, 1, ELF);
    summon(&mut d, 0, vec![0]);
    settle(&mut d);
    assert!(d.players[0].graveyard.contains(&CELTIC));
    assert!(d.players[1].graveyard.contains(&BEWD));
    assert_eq!(card_at(&d, CardRef::monster(1, 1)), Some(ELF), "face-down monsters stay");
    // The End Phase: back to the hand.
    play_until(&mut d, |d| d.turn == 2);
    assert!(d.players[0].hand.contains(&spirit));
    // It can't be Special Summoned.
    let mut d = duel(&[REBORN]);
    d.players[0].graveyard.push(spirit);
    assert!(!has_activation(&d, CardRef::hand(0, 0)));
}

#[test]
fn helpoemer_makes_the_opponent_discard_after_their_battle_phase() {
    let helpoemer = id("Helpoemer");
    let mut d = duel(&[]);
    up(&mut d, 0, 0, BEWD);
    up(&mut d, 1, 0, helpoemer);
    d.players[0].hand = vec![POT, POT];
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    settle(&mut d);
    assert!(d.players[1].graveyard.contains(&helpoemer));
    assert_eq!(d.players[0].hand.len(), 2);
    d.apply(Action::NextPhase).unwrap();
    settle(&mut d);
    assert_eq!(d.players[0].hand.len(), 1, "a random discard");
    // It can't be Special Summoned from the GY.
    let mut d = duel(&[REBORN]);
    d.players[0].graveyard.push(helpoemer);
    assert!(!has_activation(&d, CardRef::hand(0, 0)));
}

// --------------------------------------------------- face-down monsters

#[test]
fn royal_keeper_turns_face_down_and_gains_when_flipped() {
    let keeper = id("Royal Keeper");
    let mut d = duel(&[]);
    up(&mut d, 0, 0, keeper);
    act(&mut d, CardRef::monster(0, 0), vec![]);
    settle(&mut d);
    assert_eq!(d.players[0].monsters[0].as_ref().unwrap().position, Position::FaceDownDefense);
    assert!(!has_activation(&d, CardRef::monster(0, 0)));
    let mut d = duel(&[]);
    down(&mut d, 0, 0, keeper);
    flip_summon(&mut d, 0);
    settle(&mut d);
    assert_eq!(d.atk(CardRef::monster(0, 0)), 1900);
    assert_eq!(d.def(CardRef::monster(0, 0)), 2000);
}

#[test]
fn wandering_mummy_shuffles_your_face_down_monsters() {
    let mummy = id("Wandering Mummy");
    let mut d = duel(&[]);
    up(&mut d, 0, 0, mummy);
    down(&mut d, 0, 1, CELTIC);
    down(&mut d, 0, 2, ELF);
    act(&mut d, CardRef::monster(0, 0), vec![]);
    settle(&mut d);
    let cards: Vec<CardId> = (0..3).map(|z| card_at(&d, CardRef::monster(0, z)).unwrap()).collect();
    assert!(cards.contains(&mummy) && cards.contains(&CELTIC) && cards.contains(&ELF));
    assert!((0..3).all(|z| d.players[0].monsters[z].as_ref().unwrap().position == Position::FaceDownDefense));
}

#[test]
fn swarm_of_scarabs_destroys_a_monster_when_flip_summoned() {
    let scarabs = id("Swarm of Scarabs");
    let mut d = duel(&[]);
    down(&mut d, 0, 0, scarabs);
    up(&mut d, 1, 0, BEWD);
    flip_summon(&mut d, 0);
    choose(&mut d, vec![CardRef::monster(1, 0)]);
    settle(&mut d);
    assert!(d.players[1].graveyard.contains(&BEWD));
    // Turned face-down by its own effect.
    act(&mut d, CardRef::monster(0, 0), vec![]);
    settle(&mut d);
    assert_eq!(d.players[0].monsters[0].as_ref().unwrap().position, Position::FaceDownDefense);
}

#[test]
fn swarm_of_locusts_destroys_a_spell_or_trap_when_flip_summoned() {
    let locusts = id("Swarm of Locusts");
    let mut d = duel(&[]);
    down(&mut d, 0, 0, locusts);
    set_card(&mut d, 1, 0, MIRROR_FORCE);
    flip_summon(&mut d, 0);
    choose(&mut d, vec![CardRef::spell_trap(1, 0)]);
    settle(&mut d);
    assert!(d.players[1].graveyard.contains(&MIRROR_FORCE));
    // Flipped by an attack instead: nothing happens.
    let mut d = duel(&[]);
    up(&mut d, 0, 0, BEWD);
    down(&mut d, 1, 0, locusts);
    set_card(&mut d, 0, 0, MIRROR_FORCE);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    settle(&mut d);
    assert!(d.players[0].spell_traps[0].is_some());
}

#[test]
fn giant_axe_mummy_destroys_a_weaker_attacker() {
    let axe = id("Giant Axe Mummy");
    let mut d = duel(&[]);
    up(&mut d, 0, 0, CELTIC);
    down(&mut d, 1, 0, axe);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    settle(&mut d);
    assert!(d.players[0].graveyard.contains(&CELTIC));
    assert_eq!(card_at(&d, CardRef::monster(1, 0)), Some(axe));
    // A stronger attacker wins.
    let mut d = duel(&[]);
    up(&mut d, 0, 0, BEWD);
    down(&mut d, 1, 0, axe);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    settle(&mut d);
    assert!(d.players[1].graveyard.contains(&axe));
    assert_eq!(card_at(&d, CardRef::monster(0, 0)), Some(BEWD));
}

#[test]
fn _8_claws_scorpion_hits_face_down_monsters_with_2400() {
    let claws = id("8-Claws Scorpion");
    let mut d = duel(&[]);
    up(&mut d, 0, 0, claws);
    down(&mut d, 1, 0, ELF);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    settle(&mut d);
    assert!(d.players[1].graveyard.contains(&ELF));
    assert_eq!(d.atk(CardRef::monster(0, 0)), 300);
    // Against a face-up monster it is just 300.
    let mut d = duel(&[]);
    up(&mut d, 0, 0, claws);
    place(&mut d, 1, 0, ELF, Position::FaceUpDefense);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    settle(&mut d);
    assert_eq!(d.players[0].lp, 8000 - 1700);
    // It turns itself face-down.
    let mut d = duel(&[]);
    up(&mut d, 0, 0, claws);
    act(&mut d, CardRef::monster(0, 0), vec![]);
    settle(&mut d);
    assert_eq!(d.players[0].monsters[0].as_ref().unwrap().position, Position::FaceDownDefense);
}

#[test]
fn guardian_sphinx_returns_the_opponents_monsters_when_flip_summoned() {
    let sphinx = id("Guardian Sphinx");
    let mut d = duel(&[]);
    down(&mut d, 0, 0, sphinx);
    up(&mut d, 1, 0, BEWD);
    down(&mut d, 1, 1, ELF);
    let before = d.players[1].hand.len();
    flip_summon(&mut d, 0);
    settle(&mut d);
    assert_eq!(d.players[1].monster_count(), 0);
    assert_eq!(d.players[1].hand.len(), before + 2);
}

#[test]
fn des_lacooda_draws_when_flip_summoned() {
    let lacooda = id("Des Lacooda");
    let mut d = duel(&[]);
    down(&mut d, 0, 0, lacooda);
    flip_summon(&mut d, 0);
    settle(&mut d);
    assert_eq!(d.players[0].hand.len(), 1);
}

#[test]
fn cobraman_sakuzy_looks_at_the_opponents_set_cards() {
    let cobraman = id("Cobraman Sakuzy");
    let mut d = duel(&[]);
    down(&mut d, 0, 0, cobraman);
    set_card(&mut d, 1, 0, MIRROR_FORCE);
    set_card(&mut d, 1, 1, POT);
    let ev = flip_summon(&mut d, 0);
    let mut ev = ev;
    ev.extend(settle(&mut d));
    let shown: Vec<CardId> = ev.iter().filter_map(|e| if let Event::Revealed { card, .. } = e { Some(*card) } else { None }).collect();
    assert!(shown.contains(&MIRROR_FORCE) && shown.contains(&POT), "{shown:?}");
    assert!(!d.players[1].spell_traps[0].as_ref().unwrap().position.is_face_up());
}

// --------------------------------------------------- other monsters

#[test]
fn king_tiger_wanghu_destroys_weak_monsters_that_are_summoned() {
    let wanghu = id("King Tiger Wanghu");
    let mut d = duel(&[CELTIC, BEWD]);
    up(&mut d, 1, 0, wanghu);
    summon(&mut d, 0, vec![]);
    settle(&mut d);
    assert!(d.players[0].graveyard.contains(&CELTIC));
    // A Set monster, or a stronger one, stays.
    let mut d = duel(&[ELF]);
    up(&mut d, 1, 0, wanghu);
    d.apply(Action::SetMonster { hand_idx: 0, tributes: vec![] }).unwrap();
    settle(&mut d);
    assert_eq!(card_at(&d, CardRef::monster(0, 2)), Some(ELF));
}

#[test]
fn birdface_searches_harpie_lady_when_destroyed_by_battle() {
    let birdface = id("Birdface");
    let mut d = duel(&[]);
    up(&mut d, 0, 0, BEWD);
    up(&mut d, 1, 0, birdface);
    d.players[1].deck.push(HARPIE_LADY);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    play_until(&mut d, |d| choosing(d) || idle(d));
    assert!(choosing(&d));
    let deck = deck_ref(&d, 1, HARPIE_LADY);
    choose(&mut d, vec![deck]);
    settle(&mut d);
    assert!(d.players[1].hand.contains(&HARPIE_LADY));
}

#[test]
fn kryuel_destroys_a_monster_on_a_right_call() {
    let kryuel = id("Kryuel");
    for seed in 0..20 {
        let mut d = duel_seeded(&[], seed);
        up(&mut d, 0, 0, BEWD);
        up(&mut d, 0, 1, CELTIC);
        up(&mut d, 1, 0, kryuel);
        to_battle(&mut d);
        attack(&mut d, 0, AttackTarget::Monster(0));
        play_until(&mut d, |d| matches!(d.prompt().kind, PromptKind::CallCoin { .. }));
        assert_eq!(d.prompt().player, 1);
        d.apply(Action::CallCoin { heads: true }).unwrap();
        if picking(&d) {
            pick_card(&mut d, BEWD);
            settle(&mut d);
            assert!(d.players[0].graveyard.contains(&BEWD));
            return;
        }
    }
    panic!("never called right");
}

#[test]
fn arsenal_bug_needs_another_insect() {
    let bug = id("Arsenal Bug");
    let mut d = duel(&[]);
    up(&mut d, 0, 0, bug);
    assert_eq!(d.atk(CardRef::monster(0, 0)), 1000);
    assert_eq!(d.def(CardRef::monster(0, 0)), 1000);
    up(&mut d, 0, 1, bug);
    assert_eq!(d.atk(CardRef::monster(0, 0)), 2000);
    assert_eq!(d.def(CardRef::monster(0, 1)), 2000);
}

#[test]
fn maiden_of_the_aqua_makes_the_field_umi() {
    let maiden = id("Maiden of the Aqua");
    let wall = id("Tornado Wall");
    let mut d = duel(&[]);
    set_card(&mut d, 0, 0, wall);
    assert!(!has_activation(&d, CardRef::spell_trap(0, 0)), "needs Umi");
    up(&mut d, 0, 0, maiden);
    assert!(has_activation(&d, CardRef::spell_trap(0, 0)));
    // Without Umi's ATK changes.
    assert_eq!(d.atk(CardRef::monster(0, 0)), 700);
    // Another Field Spell: not Umi any more.
    field_spell(&mut d, 1, NECROVALLEY);
    assert!(!has_activation(&d, CardRef::spell_trap(0, 0)));
}

#[test]
fn jowls_of_dark_demise_takes_a_monster_that_attacks_directly() {
    let jowls = id("Jowls of Dark Demise");
    let mut d = duel(&[]);
    d.turn = 3;
    down(&mut d, 0, 0, jowls);
    up(&mut d, 1, 0, BEWD);
    up(&mut d, 1, 1, CELTIC);
    flip_summon(&mut d, 0);
    choose(&mut d, vec![CardRef::monster(1, 0)]);
    settle(&mut d);
    let z = (0..5).find(|&z| card_at(&d, CardRef::monster(0, z)) == Some(BEWD)).expect("taken");
    d.apply(Action::NextPhase).unwrap();
    assert!(can_attack(&d, z, AttackTarget::Direct));
    // Back at the end of the turn.
    play_until(&mut d, |d| d.turn == 4);
    assert!(d.players[1].monsters.iter().flatten().any(|m| m.card == BEWD));
}

#[test]
fn timeater_makes_the_opponent_skip_main_phase_1() {
    let timeater = id("Timeater");
    let mut d = duel(&[]);
    up(&mut d, 0, 0, timeater);
    up(&mut d, 1, 0, CELTIC);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    settle(&mut d);
    play_until(&mut d, |d| d.turn == 4 && d.phase == Phase::Standby && idle(d));
    d.apply(Action::NextPhase).unwrap();
    assert_eq!(d.phase, Phase::Battle);
}

#[test]
fn mucus_yolk_attacks_directly_and_grows_after_dealing_damage() {
    let yolk = id("Mucus Yolk");
    let mut d = duel(&[]);
    up(&mut d, 0, 0, yolk);
    up(&mut d, 1, 0, BEWD);
    d.players[0].monsters[0].as_mut().unwrap().boosts.push(TempBoost { atk: 500, def: 0, until: None, battle: false, battle_phase: false, face_up: false });
    to_battle(&mut d);
    assert!(can_attack(&d, 0, AttackTarget::Direct));
    attack(&mut d, 0, AttackTarget::Direct);
    settle(&mut d);
    assert_eq!(d.players[1].lp, 7500);
    assert_eq!(d.atk(CardRef::monster(0, 0)), 500);
    play_until(&mut d, main1_of(5));
    assert_eq!(d.atk(CardRef::monster(0, 0)), 1500);
}

#[test]
fn servant_of_catabolism_attacks_directly() {
    let servant = id("Servant of Catabolism");
    let mut d = duel(&[]);
    up(&mut d, 0, 0, servant);
    up(&mut d, 1, 0, BEWD);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Direct);
    settle(&mut d);
    assert_eq!(d.players[1].lp, 7300);
}

#[test]
fn moisture_creature_tributing_three_destroys_the_opponents_spells_and_traps() {
    let moisture = id("Moisture Creature");
    let mut d = duel(&[moisture]);
    up(&mut d, 0, 0, CELTIC);
    up(&mut d, 0, 1, SILVER_FANG);
    up(&mut d, 0, 2, ELF);
    set_card(&mut d, 1, 0, MIRROR_FORCE);
    face_up_st(&mut d, 1, 1, SWORDS);
    let options: Vec<Vec<usize>> = d
        .legal_actions()
        .into_iter()
        .filter_map(|a| if let Action::NormalSummon { tributes, .. } = a { Some(tributes) } else { None })
        .collect();
    assert!(options.iter().any(|t| t.len() == 2) && options.iter().any(|t| t.len() == 3), "{options:?}");
    summon(&mut d, 0, vec![0, 1, 2]);
    settle(&mut d);
    assert!(d.players[1].spell_traps.iter().all(|s| s.is_none()));
    // With two Tributes, nothing happens.
    let mut d = duel(&[moisture]);
    up(&mut d, 0, 0, CELTIC);
    up(&mut d, 0, 1, SILVER_FANG);
    set_card(&mut d, 1, 0, MIRROR_FORCE);
    summon(&mut d, 0, vec![0, 1]);
    settle(&mut d);
    assert!(d.players[1].spell_traps[0].is_some());
}

#[test]
fn gora_turtle_stops_attacks_from_1900_or_more() {
    let gora = id("Gora Turtle");
    let mut d = duel(&[]);
    up(&mut d, 0, 0, BEWD);
    up(&mut d, 0, 1, CELTIC);
    up(&mut d, 1, 0, gora);
    to_battle(&mut d);
    assert!(!d.legal_actions().iter().any(|a| matches!(a, Action::Attack { attacker: 0, .. })));
    assert!(d.legal_actions().iter().any(|a| matches!(a, Action::Attack { attacker: 1, .. })));
}

#[test]
fn sasuke_samurai_destroys_a_face_down_target_first() {
    let sasuke = id("Sasuke Samurai");
    let mut d = duel(&[]);
    up(&mut d, 0, 0, sasuke);
    down(&mut d, 1, 0, ELF);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    settle(&mut d);
    assert!(d.players[1].graveyard.contains(&ELF));
    assert_eq!(d.players[0].lp, 8000);
    assert_eq!(card_at(&d, CardRef::monster(0, 0)), Some(sasuke));
}

#[test]
fn poison_mummy_burns_500_when_flipped() {
    let mummy = id("Poison Mummy");
    let mut d = duel(&[]);
    down(&mut d, 0, 0, mummy);
    flip_summon(&mut d, 0);
    settle(&mut d);
    assert_eq!(d.players[1].lp, 7500);
}

#[test]
fn pyramid_turtle_summons_a_zombie_from_the_deck() {
    let turtle = id("Pyramid Turtle");
    let mummy = id("Poison Mummy");
    let mut d = duel(&[]);
    up(&mut d, 0, 0, BEWD);
    up(&mut d, 1, 0, turtle);
    d.players[1].deck.push(mummy);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    play_until(&mut d, |d| choosing(d) || idle(d));
    let deck = deck_ref(&d, 1, mummy);
    choose(&mut d, vec![deck]);
    settle(&mut d);
    assert!(d.players[1].monsters.iter().flatten().any(|m| m.card == mummy));
}

#[test]
fn dice_jar_burns_the_lower_roller() {
    let jar = id("Dice Jar");
    for seed in 0..5 {
        let mut d = duel_seeded(&[], seed);
        down(&mut d, 0, 0, jar);
        let mut ev = flip_summon(&mut d, 0);
        ev.extend(settle(&mut d));
        let rolls: Vec<(PlayerId, u8)> =
            ev.iter().filter_map(|e| if let Event::DiceRolled { player, result } = e { Some((*player, *result)) } else { None }).collect();
        let (a, b) = (rolls[rolls.len() - 2].1, rolls[rolls.len() - 1].1);
        assert_ne!(a, b);
        let (loser, win) = if a < b { (0, b) } else { (1, a) };
        let damage = if win == 6 { 6000 } else { 500 * win as i32 };
        assert_eq!(d.players[loser].lp, 8000 - damage);
        assert_eq!(d.players[1 - loser].lp, 8000);
    }
}

#[test]
fn dark_scorpion_burglars_mills_a_spell_of_the_opponents_choice() {
    let burglars = id("Dark Scorpion Burglars");
    let mut d = duel(&[]);
    up(&mut d, 0, 0, burglars);
    d.players[1].deck.insert(3, POT);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Direct);
    play_until(&mut d, |d| picking(d) || idle(d));
    assert_eq!(d.prompt().player, 1);
    pick_card(&mut d, POT);
    settle(&mut d);
    assert!(d.players[1].graveyard.contains(&POT));
}

#[test]
fn don_zaloog_discards_or_mills() {
    let zaloog = id("Don Zaloog");
    let mut d = duel(&[]);
    up(&mut d, 0, 0, zaloog);
    to_battle(&mut d);
    let hand = d.players[1].hand.len();
    attack(&mut d, 0, AttackTarget::Direct);
    play_until(&mut d, |d| choosing(d) || declaring(d) || idle(d));
    if choosing(&d) {
        choose(&mut d, vec![]);
    }
    declare(&mut d, "Discard 1 random card from their hand");
    settle(&mut d);
    assert_eq!(d.players[1].hand.len(), hand - 1);
    // The other choice: the top 2 cards of their Deck.
    let mut d = duel(&[]);
    up(&mut d, 0, 0, zaloog);
    to_battle(&mut d);
    let deck = d.players[1].deck.len();
    attack(&mut d, 0, AttackTarget::Direct);
    play_until(&mut d, |d| choosing(d) || declaring(d) || idle(d));
    if choosing(&d) {
        choose(&mut d, vec![]);
    }
    declare(&mut d, "Send the top 2 cards of their Deck to the GY");
    settle(&mut d);
    assert_eq!(d.players[1].deck.len(), deck - 2);
    assert_eq!(d.players[1].graveyard.len(), 2);
}

#[test]
fn dark_jeroid_weakens_a_monster_when_summoned() {
    let jeroid = id("Dark Jeroid");
    let mut d = duel(&[jeroid]);
    up(&mut d, 1, 0, BEWD);
    summon(&mut d, 0, vec![]);
    choose(&mut d, vec![CardRef::monster(1, 0)]);
    settle(&mut d);
    assert_eq!(d.atk(CardRef::monster(1, 0)), 2200);
    play_until(&mut d, main1_of(2));
    assert_eq!(d.atk(CardRef::monster(1, 0)), 2200, "for good");
}

#[test]
fn newdoria_destroys_a_monster_when_destroyed_by_battle() {
    let newdoria = id("Newdoria");
    let mut d = duel(&[]);
    up(&mut d, 0, 0, BEWD);
    up(&mut d, 1, 0, newdoria);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    play_until(&mut d, |d| choosing(d) || idle(d));
    choose(&mut d, vec![CardRef::monster(0, 0)]);
    settle(&mut d);
    assert!(d.players[0].graveyard.contains(&BEWD));
}

#[test]
fn byser_shock_returns_every_set_card() {
    let byser = id("Byser Shock");
    let mut d = duel(&[byser]);
    up(&mut d, 0, 0, CELTIC);
    down(&mut d, 1, 0, ELF);
    set_card(&mut d, 1, 0, MIRROR_FORCE);
    set_card(&mut d, 0, 0, POT);
    let hand = d.players[1].hand.len();
    summon(&mut d, 0, vec![0]);
    settle(&mut d);
    assert_eq!(d.players[1].hand.len(), hand + 2);
    assert!(d.players[0].hand.contains(&POT));
}

#[test]
fn a_man_with_wdjat_looks_at_a_set_card() {
    let wdjat = id("A Man with Wdjat");
    let mut d = duel(&[wdjat]);
    set_card(&mut d, 1, 0, MIRROR_FORCE);
    summon(&mut d, 0, vec![]);
    let ev = choose(&mut d, vec![CardRef::spell_trap(1, 0)]);
    let mut ev = ev;
    ev.extend(settle(&mut d));
    assert!(ev.iter().any(|e| matches!(e, Event::Revealed { card, .. } if *card == MIRROR_FORCE)));
    // Again in each of your Standby Phases.
    play_until(&mut d, |d| d.turn == 3 && choosing(d));
    choose(&mut d, vec![CardRef::spell_trap(1, 0)]);
}

#[test]
fn mystical_knight_of_jackal_puts_its_victim_on_top_of_the_deck() {
    let jackal = id("Mystical Knight of Jackal");
    let mut d = duel(&[]);
    up(&mut d, 0, 0, jackal);
    up(&mut d, 1, 0, CELTIC);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    play_until(&mut d, |d| choosing(d) || idle(d));
    let g = grave_ref(&d, 1, CELTIC);
    choose(&mut d, vec![g]);
    settle(&mut d);
    assert_eq!(d.players[1].deck.last(), Some(&CELTIC));
}

#[test]
fn yomi_ship_destroys_the_monster_that_destroyed_it() {
    let yomi = id("Yomi Ship");
    let mut d = duel(&[]);
    up(&mut d, 0, 0, CELTIC);
    up(&mut d, 1, 0, yomi);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    settle(&mut d);
    assert!(d.players[1].graveyard.contains(&yomi));
    assert!(d.players[0].graveyard.contains(&CELTIC));
}

#[test]
fn winged_sage_falcos_returns_an_attack_position_victim_to_the_deck() {
    let falcos = id("Winged Sage Falcos");
    let mut d = duel(&[]);
    up(&mut d, 0, 0, falcos);
    up(&mut d, 1, 0, CELTIC);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    play_until(&mut d, |d| choosing(d) || idle(d));
    let g = grave_ref(&d, 1, CELTIC);
    choose(&mut d, vec![g]);
    settle(&mut d);
    assert_eq!(d.players[1].deck.last(), Some(&CELTIC));
    // A Defense Position victim stays in the GY.
    let mut d = duel(&[]);
    up(&mut d, 0, 0, falcos);
    place(&mut d, 1, 0, SILVER_FANG, Position::FaceUpDefense);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    play_until(&mut d, |d| choosing(d) || idle(d));
    assert!(idle(&d));
    assert!(d.players[1].graveyard.contains(&SILVER_FANG));
}

#[test]
fn a_cat_of_ill_omen_puts_a_trap_on_top_or_in_hand_with_necrovalley() {
    let cat = id("A Cat of Ill Omen");
    let mut d = duel(&[]);
    down(&mut d, 0, 0, cat);
    d.players[0].deck.insert(0, MIRROR_FORCE);
    flip_summon(&mut d, 0);
    let deck = deck_ref(&d, 0, MIRROR_FORCE);
    choose(&mut d, vec![deck]);
    settle(&mut d);
    assert_eq!(d.players[0].deck.last(), Some(&MIRROR_FORCE));
    let mut d = duel(&[]);
    down(&mut d, 0, 0, cat);
    field_spell(&mut d, 1, NECROVALLEY);
    d.players[0].deck.insert(0, MIRROR_FORCE);
    flip_summon(&mut d, 0);
    let deck = deck_ref(&d, 0, MIRROR_FORCE);
    choose(&mut d, vec![deck]);
    settle(&mut d);
    assert!(d.players[0].hand.contains(&MIRROR_FORCE));
}

#[test]
fn an_owl_of_luck_puts_a_field_spell_on_top_or_in_hand_with_necrovalley() {
    let owl = id("An Owl of Luck");
    let mut d = duel(&[]);
    down(&mut d, 0, 0, owl);
    d.players[0].deck.insert(0, UMI);
    flip_summon(&mut d, 0);
    let deck = deck_ref(&d, 0, UMI);
    choose(&mut d, vec![deck]);
    settle(&mut d);
    assert_eq!(d.players[0].deck.last(), Some(&UMI));
    let mut d = duel(&[]);
    down(&mut d, 0, 0, owl);
    field_spell(&mut d, 0, NECROVALLEY);
    d.players[0].deck.insert(0, UMI);
    flip_summon(&mut d, 0);
    let deck = deck_ref(&d, 0, UMI);
    choose(&mut d, vec![deck]);
    settle(&mut d);
    assert!(d.players[0].hand.contains(&UMI));
}

#[test]
fn cobra_jar_makes_a_snake_that_bites_when_destroyed_by_battle() {
    let jar = id("Cobra Jar");
    let mut d = duel(&[]);
    d.turn = 3;
    down(&mut d, 0, 0, jar);
    up(&mut d, 1, 0, BEWD);
    flip_summon(&mut d, 0);
    settle(&mut d);
    let z = (0..5).find(|&z| card_at(&d, CardRef::monster(0, z)) == Some(SNAKE_TOKEN)).expect("a Token");
    d.apply(Action::NextPhase).unwrap();
    attack(&mut d, z, AttackTarget::Monster(0));
    settle(&mut d);
    assert_eq!(d.players[0].lp, 8000 - 1800);
    assert_eq!(d.players[1].lp, 7500);
}

// ------------------------------------------------------- Gravekeeper's

#[test]
fn gravekeepers_spy_summons_a_gravekeeper_from_the_deck() {
    let spy = id("Gravekeeper's Spy");
    let curse = id("Gravekeeper's Curse");
    let mut d = duel(&[]);
    down(&mut d, 0, 0, spy);
    d.players[0].deck.insert(0, curse);
    flip_summon(&mut d, 0);
    let deck = deck_ref(&d, 0, curse);
    choose(&mut d, vec![deck]);
    settle(&mut d);
    assert!(d.players[0].monsters.iter().flatten().any(|m| m.card == curse));
    // Gravekeeper's Curse burns when Special Summoned too.
    assert_eq!(d.players[1].lp, 7500);
}

#[test]
fn gravekeepers_curse_burns_500_when_summoned() {
    let curse = id("Gravekeeper's Curse");
    let mut d = duel(&[curse]);
    summon(&mut d, 0, vec![]);
    settle(&mut d);
    assert_eq!(d.players[1].lp, 7500);
}

#[test]
fn gravekeepers_guard_returns_a_monster_when_flipped() {
    let guard = id("Gravekeeper's Guard");
    let mut d = duel(&[]);
    down(&mut d, 0, 0, guard);
    up(&mut d, 1, 0, BEWD);
    flip_summon(&mut d, 0);
    choose(&mut d, vec![CardRef::monster(1, 0)]);
    settle(&mut d);
    assert!(d.players[1].hand.contains(&BEWD));
}

#[test]
fn gravekeepers_spear_soldier_pierces() {
    let spear = id("Gravekeeper's Spear Soldier");
    let mut d = duel(&[]);
    up(&mut d, 0, 0, spear);
    place(&mut d, 1, 0, SILVER_FANG, Position::FaceUpDefense);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    settle(&mut d);
    assert_eq!(d.players[1].lp, 8000 - 700);
}

#[test]
fn gravekeepers_vassal_deals_effect_damage_in_battle() {
    let vassal = id("Gravekeeper's Vassal");
    let room = id("Dark Room of Nightmare");
    let mut d = duel(&[]);
    up(&mut d, 0, 0, vassal);
    face_up_st(&mut d, 0, 0, room);
    to_battle(&mut d);
    let mut ev = attack(&mut d, 0, AttackTarget::Direct);
    ev.extend(settle(&mut d));
    assert!(ev.iter().any(|e| matches!(e, Event::LpChanged { player: 1, delta: -700, battle: false, .. })), "{ev:?}");
    assert_eq!(d.players[1].lp, 8000 - 700 - 300, "Dark Room of Nightmare answers effect damage");
}

#[test]
fn gravekeepers_watcher_negates_a_discard_effect() {
    let watcher = id("Gravekeeper's Watcher");
    let mut d = duel(&[CARD_DESTRUCTION, CELTIC]);
    d.players[1].hand = vec![watcher, ELF];
    activate(&mut d, CARD_DESTRUCTION, vec![]);
    assert_eq!(d.prompt(), Prompt { player: 1, kind: PromptKind::Window { cause: WindowCause::Chain } });
    assert!(has_activation(&d, CardRef::hand(1, 0)));
    act(&mut d, CardRef::hand(1, 0), vec![]);
    settle(&mut d);
    assert_eq!(d.players[0].hand, vec![CELTIC]);
    assert_eq!(d.players[1].hand, vec![ELF]);
    assert!(d.players[1].graveyard.contains(&watcher));
    // Not against a card that doesn't discard.
    let mut d = duel(&[POT]);
    d.players[1].hand = vec![watcher];
    activate(&mut d, POT, vec![]);
    assert!(!has_activation(&d, CardRef::hand(1, 0)));
}

#[test]
fn gravekeepers_chief_is_unique_and_revives_a_gravekeeper() {
    let chief = id("Gravekeeper's Chief");
    let spy = id("Gravekeeper's Spy");
    let mut d = duel(&[chief]);
    up(&mut d, 0, 0, CELTIC);
    d.players[0].graveyard.push(spy);
    summon(&mut d, 0, vec![0]);
    assert!(choosing(&d));
    let g = grave_ref(&d, 0, spy);
    choose(&mut d, vec![g]);
    settle(&mut d);
    assert!(d.players[0].monsters.iter().flatten().any(|m| m.card == spy));
    // Only one face-up Chief.
    d.players[0].hand = vec![chief];
    d.players[0].normal_summoned_this_turn = false;
    assert!(!d.legal_actions().iter().any(|a| matches!(a, Action::NormalSummon { .. })));
    // A second one Set and flipped face-up by an effect is destroyed; the
    // first stays (SetUniqueOnField).
    let mut d = duel(&[]);
    up(&mut d, 0, 0, chief);
    down(&mut d, 0, 1, chief);
    set_card(&mut d, 0, 0, id("The Spell Absorbing Life"));
    act(&mut d, CardRef::spell_trap(0, 0), vec![]);
    settle(&mut d);
    assert_eq!(card_at(&d, CardRef::monster(0, 0)), Some(chief));
    assert!(card_at(&d, CardRef::monster(0, 1)).is_none());
    assert!(d.players[0].graveyard.contains(&chief));
    // Its controller's GY ignores Necrovalley.
    let mut d = duel(&[REBORN]);
    field_spell(&mut d, 1, NECROVALLEY);
    d.players[0].graveyard.push(CELTIC);
    assert!(!has_activation(&d, CardRef::hand(0, 0)));
    up(&mut d, 0, 0, chief);
    assert!(has_activation(&d, CardRef::hand(0, 0)));
}

#[test]
fn gravekeepers_cannonholder_tributes_another_gravekeeper_for_700() {
    let cannon = id("Gravekeeper's Cannonholder");
    let spy = id("Gravekeeper's Spy");
    let mut d = duel(&[]);
    up(&mut d, 0, 0, cannon);
    assert!(!has_activation(&d, CardRef::monster(0, 0)), "not itself");
    up(&mut d, 0, 1, spy);
    act(&mut d, CardRef::monster(0, 0), vec![CardRef::monster(0, 1)]);
    settle(&mut d);
    assert_eq!(d.players[1].lp, 7300);
    assert!(d.players[0].graveyard.contains(&spy));
}

#[test]
fn gravekeepers_assailant_changes_a_position_with_necrovalley() {
    let assailant = id("Gravekeeper's Assailant");
    let mut d = duel(&[]);
    up(&mut d, 0, 0, assailant);
    up(&mut d, 1, 0, CELTIC);
    up(&mut d, 1, 1, SILVER_FANG);
    field_spell(&mut d, 0, NECROVALLEY);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(1));
    play_until(&mut d, |d| choosing(d) || idle(d));
    choose(&mut d, vec![CardRef::monster(1, 0)]);
    settle(&mut d);
    assert_eq!(d.players[1].monsters[0].as_ref().unwrap().position, Position::FaceUpDefense);
}

#[test]
fn charm_of_shabti_saves_gravekeepers_from_battle() {
    let charm = id("Charm of Shabti");
    let spy = id("Gravekeeper's Spy");
    let mut d = duel(&[]);
    up(&mut d, 0, 0, BEWD);
    up(&mut d, 1, 0, spy);
    d.players[1].hand = vec![charm];
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    play_until(&mut d, |d| d.prompt().player == 1 && has_activation(d, CardRef::hand(1, 0)));
    act(&mut d, CardRef::hand(1, 0), vec![]);
    settle(&mut d);
    assert_eq!(card_at(&d, CardRef::monster(1, 0)), Some(spy));
    assert!(d.players[1].graveyard.contains(&charm));
    assert_eq!(d.players[1].lp, 8000 - 1800);
}

// ---------------------------------------------------------------- spells

#[test]
fn book_of_life_revives_a_zombie_and_banishes_a_monster() {
    let book = id("Book of Life");
    let mummy = id("Poison Mummy");
    let mut d = duel(&[book]);
    d.players[0].graveyard.push(mummy);
    d.players[1].graveyard.push(CELTIC);
    activate(&mut d, book, vec![CardRef::grave(0, 0), CardRef::grave(1, 0)]);
    settle(&mut d);
    assert_eq!(card_at(&d, CardRef::monster(0, 2)), Some(mummy));
    assert_eq!(d.players[1].banished, vec![CELTIC]);
}

#[test]
fn book_of_taiyou_flips_a_monster_into_attack_position() {
    let book = id("Book of Taiyou");
    let mut d = duel(&[book]);
    down(&mut d, 1, 0, ELF);
    activate(&mut d, book, vec![CardRef::monster(1, 0)]);
    settle(&mut d);
    assert_eq!(d.players[1].monsters[0].as_ref().unwrap().position, Position::FaceUpAttack);
}

#[test]
fn book_of_moon_sets_a_monster_face_down() {
    let book = id("Book of Moon");
    let mut d = duel(&[book]);
    up(&mut d, 1, 0, BEWD);
    activate(&mut d, book, vec![CardRef::monster(1, 0)]);
    settle(&mut d);
    assert_eq!(d.players[1].monsters[0].as_ref().unwrap().position, Position::FaceDownDefense);
}

#[test]
fn mirage_of_nightmare_draws_to_four_then_discards_as_many() {
    let mirage = id("Mirage of Nightmare");
    let mut d = duel(&[CELTIC]);
    face_up_st(&mut d, 0, 0, mirage);
    play_until(&mut d, main1_of(2));
    assert_eq!(d.players[0].hand.len(), 4);
    play_until(&mut d, main1_of(3));
    // Drew 1 in the Draw Phase, then discarded the 3 drawn by Mirage.
    assert_eq!(d.players[0].hand.len(), 2);
    // Gone from the field first: no discard.
    let mut d = duel(&[CELTIC]);
    face_up_st(&mut d, 0, 0, mirage);
    play_until(&mut d, main1_of(2));
    d.players[0].spell_traps[0] = None;
    play_until(&mut d, main1_of(3));
    assert_eq!(d.players[0].hand.len(), 5);
}

#[test]
fn secret_pass_to_the_treasures_lets_a_weak_monster_attack_directly() {
    let pass = id("Secret Pass to the Treasures");
    let mut d = duel(&[pass]);
    up(&mut d, 0, 0, ELF);
    up(&mut d, 0, 1, CELTIC);
    up(&mut d, 1, 0, BEWD);
    assert!(!d.legal_actions().contains(&Action::Activate { source: CardRef::hand(0, 0), targets: vec![CardRef::monster(0, 1)] }));
    d.turn = 3;
    activate(&mut d, pass, vec![CardRef::monster(0, 0)]);
    settle(&mut d);
    d.apply(Action::NextPhase).unwrap();
    assert!(can_attack(&d, 0, AttackTarget::Direct));
    assert!(!can_attack(&d, 1, AttackTarget::Direct));
}

#[test]
fn call_of_the_mummy_summons_a_zombie_when_you_have_no_monsters() {
    let call = id("Call of the Mummy");
    let mummy = id("Poison Mummy");
    let mut d = duel(&[mummy]);
    face_up_st(&mut d, 0, 0, call);
    act(&mut d, CardRef::spell_trap(0, 0), vec![CardRef::hand(0, 0)]);
    settle(&mut d);
    assert_eq!(card_at(&d, CardRef::monster(0, 2)), Some(mummy));
    assert!(!has_activation(&d, CardRef::spell_trap(0, 0)));
}

#[test]
fn timidity_protects_set_spells_and_traps() {
    let timidity = id("Timidity");
    let mut d = duel(&[timidity, HEAVY_STORM]);
    set_card(&mut d, 0, 1, MIRROR_FORCE);
    set_card(&mut d, 1, 0, MIRROR_FORCE);
    face_up_st(&mut d, 1, 1, SWORDS);
    activate(&mut d, timidity, vec![]);
    settle(&mut d);
    activate(&mut d, HEAVY_STORM, vec![]);
    settle(&mut d);
    assert!(d.players[0].spell_traps[1].is_some());
    assert!(d.players[1].spell_traps[0].is_some());
    assert!(d.players[1].spell_traps[1].is_none(), "face-up cards are not protected");
}

#[test]
fn pyramid_energy_boosts_attack_or_defense() {
    let energy = id("Pyramid Energy");
    let mut d = duel(&[energy, energy]);
    up(&mut d, 0, 0, CELTIC);
    activate(&mut d, energy, vec![]);
    // The second copy could be chained: pass.
    pass_windows(&mut d);
    declare(&mut d, "Your monsters gain 200 ATK");
    settle(&mut d);
    assert_eq!(d.atk(CardRef::monster(0, 0)), 1600);
    activate(&mut d, energy, vec![]);
    declare(&mut d, "Your monsters gain 500 DEF");
    settle(&mut d);
    assert_eq!(d.def(CardRef::monster(0, 0)), 1700);
}

#[test]
fn dark_designator_adds_the_declared_monster_to_the_opponents_hand() {
    let designator = id("Dark Designator");
    let mut d = duel(&[designator]);
    let hand = d.players[1].hand.len();
    activate(&mut d, designator, vec![]);
    declare(&mut d, "Silver Fang");
    settle(&mut d);
    assert_eq!(d.players[1].hand.len(), hand + 1);
    assert_eq!(d.players[1].hand.last(), Some(&SILVER_FANG));
}

#[test]
fn card_shuffle_shuffles_a_deck_for_300() {
    let shuffle = id("Card Shuffle");
    let mut d = duel(&[]);
    face_up_st(&mut d, 0, 0, shuffle);
    act(&mut d, CardRef::spell_trap(0, 0), vec![]);
    let mut ev = declare(&mut d, "Shuffle your opponent's Deck");
    ev.extend(settle(&mut d));
    assert!(ev.iter().any(|e| matches!(e, Event::DeckShuffled { player: 1 })));
    assert_eq!(d.players[0].lp, 7700);
    assert!(!has_activation(&d, CardRef::spell_trap(0, 0)), "once per turn");
}

#[test]
fn reasoning_summons_the_excavated_monster_unless_its_level_was_declared() {
    let reasoning = id("Reasoning");
    // The excavation finds Celtic Guardian (Level 4) under two Pots: it is
    // summoned unless the opponent declared 4.
    for (call, summoned) in [("3", true), ("4", false)] {
        let mut d = duel(&[reasoning]);
        d.players[0].deck.extend([CELTIC, POT, POT]);
        activate(&mut d, reasoning, vec![]);
        play_until(&mut d, declaring);
        assert_eq!(d.prompt().player, 1);
        declare(&mut d, call);
        settle(&mut d);
        let fang_on_field = card_at(&d, CardRef::monster(0, 2)) == Some(SILVER_FANG);
        let celtic_on_field = card_at(&d, CardRef::monster(0, 2)) == Some(CELTIC);
        assert!(!fang_on_field);
        assert_eq!(celtic_on_field, summoned, "declared {call}");
        assert!(d.players[0].graveyard.contains(&POT));
        if !summoned {
            assert!(d.players[0].graveyard.contains(&CELTIC));
        }
    }
}

#[test]
fn dark_room_of_nightmare_adds_300_to_effect_damage() {
    let room = id("Dark Room of Nightmare");
    let mut d = duel(&[HINOTAMA]);
    face_up_st(&mut d, 0, 0, room);
    face_up_st(&mut d, 0, 1, room);
    activate(&mut d, HINOTAMA, vec![]);
    settle(&mut d);
    // 500, then 300 from each Dark Room (not from each other).
    assert_eq!(d.players[1].lp, 8000 - 500 - 600);
}

#[test]
fn different_dimension_capsule_brings_a_card_back_two_standbys_later() {
    let capsule = id("Different Dimension Capsule");
    let mut d = duel(&[capsule]);
    d.players[0].deck.insert(0, POT);
    let deck = deck_ref(&d, 0, POT);
    activate(&mut d, capsule, vec![deck]);
    settle(&mut d);
    assert_eq!(d.players[0].banished, vec![POT]);
    play_until(&mut d, main1_of(3));
    assert!(!d.players[0].hand.contains(&POT));
    play_until(&mut d, main1_of(5));
    assert!(d.players[0].hand.contains(&POT));
}

#[test]
fn necrovalley_boosts_gravekeepers_and_locks_the_graveyards() {
    let spy = id("Gravekeeper's Spy");
    let book = id("Book of Life");
    let mut d = duel(&[REBORN, book]);
    up(&mut d, 0, 0, spy);
    field_spell(&mut d, 0, NECROVALLEY);
    assert_eq!(d.atk(CardRef::monster(0, 0)), 1700);
    assert_eq!(d.def(CardRef::monster(0, 0)), 2500);
    d.players[1].graveyard.push(CELTIC);
    d.players[0].graveyard.push(id("Poison Mummy"));
    assert!(!has_activation(&d, CardRef::hand(0, 0)), "nothing leaves a GY");
    assert!(!has_activation(&d, CardRef::hand(0, 1)));
}

#[test]
fn buster_rancher_boosts_against_strong_monsters() {
    let rancher = id("Buster Rancher");
    let mut d = duel(&[rancher]);
    up(&mut d, 0, 0, ELF);
    up(&mut d, 0, 1, CELTIC);
    up(&mut d, 1, 0, BEWD);
    assert!(!d.legal_actions().contains(&Action::Activate { source: CardRef::hand(0, 0), targets: vec![CardRef::monster(0, 1)] }));
    activate(&mut d, rancher, vec![CardRef::monster(0, 0)]);
    settle(&mut d);
    assert_eq!(d.atk(CardRef::monster(0, 0)), 800);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    settle(&mut d);
    assert!(d.players[1].graveyard.contains(&BEWD));
    assert_eq!(d.players[1].lp, 8000 - 300);
}

#[test]
fn hieroglyph_lithograph_raises_the_hand_limit_to_seven() {
    let litho = id("Hieroglyph Lithograph");
    let mut d = duel(&[litho, CELTIC, CELTIC, CELTIC, CELTIC, CELTIC, CELTIC, CELTIC]);
    activate(&mut d, litho, vec![]);
    settle(&mut d);
    assert_eq!(d.players[0].lp, 7000);
    play_until(&mut d, |d| d.turn == 2);
    assert_eq!(d.players[0].hand.len(), 7);
}

#[test]
fn dark_snake_syndrome_doubles_its_damage_each_standby() {
    let snake = id("Dark Snake Syndrome");
    let mut d = duel(&[]);
    face_up_st(&mut d, 0, 0, snake);
    play_until(&mut d, main1_of(3));
    assert_eq!((d.players[0].lp, d.players[1].lp), (7800, 7800));
    play_until(&mut d, main1_of(5));
    assert_eq!((d.players[0].lp, d.players[1].lp), (7400, 7400));
}

#[test]
fn terraforming_adds_a_field_spell() {
    let terraforming = id("Terraforming");
    let mut d = duel(&[terraforming]);
    d.players[0].deck.insert(0, UMI);
    let deck = deck_ref(&d, 0, UMI);
    activate(&mut d, terraforming, vec![deck]);
    settle(&mut d);
    assert!(d.players[0].hand.contains(&UMI));
}

#[test]
fn banner_of_courage_boosts_in_your_battle_phase() {
    let banner = id("Banner of Courage");
    let mut d = duel(&[]);
    up(&mut d, 0, 0, CELTIC);
    face_up_st(&mut d, 0, 0, banner);
    assert_eq!(d.atk(CardRef::monster(0, 0)), 1400);
    to_battle(&mut d);
    assert_eq!(d.atk(CardRef::monster(0, 0)), 1600);
}

#[test]
fn metamorphosis_turns_a_monster_into_a_fusion_of_its_level() {
    let meta = id("Metamorphosis");
    let karbonala = id("Karbonala Warrior"); // Level 4
    let swordsman = id("Flame Swordsman"); // Level 5
    let mut d = duel(&[meta]);
    up(&mut d, 0, 0, CELTIC);
    d.players[0].extra = vec![swordsman, karbonala];
    assert!(!d.legal_actions().contains(&Action::Activate {
        source: CardRef::hand(0, 0),
        targets: vec![CardRef::monster(0, 0), CardRef::extra(0, 0)]
    }));
    activate(&mut d, meta, vec![CardRef::monster(0, 0), CardRef::extra(0, 1)]);
    settle(&mut d);
    assert_eq!(card_at(&d, CardRef::monster(0, 2)), Some(karbonala));
    assert!(d.players[0].graveyard.contains(&CELTIC));
}

#[test]
fn royal_tribute_discards_every_monster_in_hand_with_necrovalley() {
    let tribute = id("Royal Tribute");
    let mut d = duel(&[tribute, CELTIC, POT]);
    d.players[1].hand = vec![BEWD, MIRROR_FORCE];
    assert!(!has_activation(&d, CardRef::hand(0, 0)));
    field_spell(&mut d, 0, NECROVALLEY);
    activate(&mut d, tribute, vec![]);
    settle(&mut d);
    assert_eq!(d.players[0].hand, vec![POT]);
    assert_eq!(d.players[1].hand, vec![MIRROR_FORCE]);
}

#[test]
fn reversal_quiz_swaps_life_points_on_a_right_call() {
    let quiz = id("Reversal Quiz");
    for (call, swap) in [("Monster", true), ("Spell", false)] {
        let mut d = duel(&[quiz, POT]);
        up(&mut d, 0, 0, CELTIC);
        d.players[0].lp = 1000;
        activate(&mut d, quiz, vec![]);
        declare(&mut d, call);
        settle(&mut d);
        assert!(d.players[0].graveyard.contains(&POT) && d.players[0].graveyard.contains(&CELTIC));
        assert_eq!(d.players[0].lp == 8000 && d.players[1].lp == 1000, swap, "{call}");
    }
}

#[test]
fn question_banishes_or_revives_the_bottom_monster() {
    let question = id("Question");
    for (call, summoned) in [("Celtic Guardian", false), ("Blue-Eyes White Dragon", true)] {
        let mut d = duel(&[question]);
        d.players[0].graveyard = vec![POT, CELTIC, BEWD];
        activate(&mut d, question, vec![]);
        play_until(&mut d, declaring);
        assert_eq!(d.prompt().player, 1);
        declare(&mut d, call);
        settle(&mut d);
        if summoned {
            assert_eq!(card_at(&d, CardRef::monster(0, 2)), Some(CELTIC));
        } else {
            assert_eq!(d.players[0].banished, vec![CELTIC]);
        }
    }
}

// ----------------------------------------------------------------- traps

#[test]
fn ring_of_destruction_burns_both_players() {
    let ring = id("Ring of Destruction");
    let mut d = duel(&[]);
    set_card(&mut d, 0, 0, ring);
    up(&mut d, 1, 1, CELTIC);
    assert!(!has_activation(&d, CardRef::spell_trap(0, 0)), "only in the opponent's turn");
    opponent_battle(&mut d, BEWD);
    attack(&mut d, 0, AttackTarget::Direct);
    play_until(&mut d, |d| d.prompt().player == 0 && has_activation(d, CardRef::spell_trap(0, 0)));
    act(&mut d, CardRef::spell_trap(0, 0), vec![CardRef::monster(1, 0)]);
    settle(&mut d);
    assert!(d.players[1].graveyard.contains(&BEWD));
    assert_eq!((d.players[0].lp, d.players[1].lp), (5000, 5000));
}

#[test]
fn tutan_mask_negates_a_spell_targeting_a_zombie() {
    let mask = id("Tutan Mask");
    let mummy = id("Poison Mummy");
    let moon = id("Book of Moon");
    let mut d = duel(&[moon]);
    up(&mut d, 1, 0, mummy);
    set_card(&mut d, 1, 0, mask);
    activate(&mut d, moon, vec![CardRef::monster(1, 0)]);
    assert!(has_activation(&d, CardRef::spell_trap(1, 0)));
    act(&mut d, CardRef::spell_trap(1, 0), vec![]);
    settle(&mut d);
    assert!(d.players[1].monsters[0].as_ref().unwrap().position.is_face_up());
    assert!(d.players[0].graveyard.contains(&moon));
}

#[test]
fn ordeal_of_a_traveler_returns_an_attacker_on_a_wrong_call() {
    let ordeal = id("Ordeal of a Traveler");
    for (call, back) in [("Monster", true), ("Spell", false)] {
        let mut d = duel(&[]);
        up(&mut d, 0, 0, BEWD);
        face_up_st(&mut d, 1, 0, ordeal);
        d.players[1].hand = vec![POT];
        to_battle(&mut d);
        attack(&mut d, 0, AttackTarget::Direct);
        play_until(&mut d, declaring);
        assert_eq!(d.prompt().player, 0);
        declare(&mut d, call);
        settle(&mut d);
        assert_eq!(d.players[0].hand.contains(&BEWD), back, "{call}");
    }
}

#[test]
fn bottomless_shifting_sand_destroys_the_strongest_and_needs_a_full_hand() {
    let sand = id("Bottomless Shifting Sand");
    let mut d = duel(&[]);
    face_up_st(&mut d, 1, 0, sand);
    up(&mut d, 0, 0, BEWD);
    up(&mut d, 0, 1, CELTIC);
    up(&mut d, 1, 0, BEWD);
    play_until(&mut d, |d| d.turn == 2);
    assert!(d.players[0].graveyard.contains(&BEWD));
    assert!(d.players[1].graveyard.contains(&BEWD));
    assert_eq!(card_at(&d, CardRef::monster(0, 1)), Some(CELTIC));
    // Their own Standby Phase with 4 or fewer cards: it goes.
    d.players[1].hand.clear();
    play_until(&mut d, main1_of(2));
    assert!(d.players[1].graveyard.contains(&sand));
}

#[test]
fn curse_of_royal_negates_a_card_that_destroys_a_spell_or_trap() {
    let curse = id("Curse of Royal");
    let mut d = duel(&[MST]);
    set_card(&mut d, 1, 0, curse);
    set_card(&mut d, 1, 1, MIRROR_FORCE);
    activate(&mut d, MST, vec![CardRef::spell_trap(1, 1)]);
    assert!(has_activation(&d, CardRef::spell_trap(1, 0)));
    act(&mut d, CardRef::spell_trap(1, 0), vec![]);
    settle(&mut d);
    assert!(d.players[1].spell_traps[1].is_some());
    assert!(d.players[0].graveyard.contains(&MST));
}

#[test]
fn needle_ceiling_destroys_face_up_monsters_when_there_are_four() {
    let ceiling = id("Needle Ceiling");
    let mut d = duel(&[]);
    set_card(&mut d, 0, 0, ceiling);
    up(&mut d, 0, 0, CELTIC);
    up(&mut d, 1, 0, BEWD);
    down(&mut d, 1, 1, ELF);
    assert!(!has_activation(&d, CardRef::spell_trap(0, 0)));
    up(&mut d, 1, 2, SILVER_FANG);
    act(&mut d, CardRef::spell_trap(0, 0), vec![]);
    settle(&mut d);
    assert_eq!(d.players[0].monster_count() + d.players[1].monster_count(), 1);
    assert_eq!(card_at(&d, CardRef::monster(1, 1)), Some(ELF));
}

#[test]
fn statue_of_the_wicked_leaves_a_token_when_destroyed_set() {
    let statue = id("Statue of the Wicked");
    let mut d = duel(&[HEAVY_STORM]);
    set_card(&mut d, 0, 0, statue);
    assert!(!has_activation(&d, CardRef::spell_trap(0, 0)), "it can't be activated");
    activate(&mut d, HEAVY_STORM, vec![]);
    settle(&mut d);
    assert_eq!(card_at(&d, CardRef::monster(0, 2)), Some(WICKED_TOKEN));
    assert_eq!(d.atk(CardRef::monster(0, 2)), 1000);
}

#[test]
fn dark_coffin_makes_the_opponent_discard_or_destroy() {
    let coffin = id("Dark Coffin");
    let mut d = duel(&[]);
    d.players[1].hand = vec![HEAVY_STORM, POT];
    set_card(&mut d, 0, 0, coffin);
    up(&mut d, 1, 0, BEWD);
    play_until(&mut d, main1_of(2));
    let idx = 0;
    d.players[1].hand.insert(idx, HEAVY_STORM);
    d.apply(Action::Activate { source: CardRef::hand(1, idx), targets: vec![] }).unwrap();
    play_until(&mut d, |d| declaring(d) || idle(d));
    assert_eq!(d.prompt().player, 1);
    declare(&mut d, "Destroy 1 of your monsters");
    play_until(&mut d, |d| picking(d) || idle(d));
    if picking(&d) {
        pick_card(&mut d, BEWD);
    }
    settle(&mut d);
    assert!(d.players[1].graveyard.contains(&BEWD));
}

#[test]
fn needle_wall_destroys_the_monster_in_the_zone_rolled() {
    let wall = id("Needle Wall");
    let mut d = duel(&[]);
    face_up_st(&mut d, 0, 0, wall);
    for z in 0..5 {
        up(&mut d, 1, z, CELTIC);
    }
    let ev = play_until(&mut d, main1_of(3));
    let roll = ev.iter().rev().find_map(|e| if let Event::DiceRolled { result, .. } = e { Some(*result) } else { None }).unwrap();
    assert!((1..=5).contains(&roll));
    assert_eq!(d.players[1].monster_count(), 4);
    assert!(d.players[1].monsters[roll as usize - 1].is_none());
}

#[test]
fn trap_dustshoot_returns_a_monster_from_a_full_hand() {
    let dustshoot = id("Trap Dustshoot");
    let mut d = duel(&[]);
    set_card(&mut d, 0, 0, dustshoot);
    d.players[1].hand = vec![POT, POT, BEWD];
    assert!(!has_activation(&d, CardRef::spell_trap(0, 0)));
    d.players[1].hand.push(POT);
    act(&mut d, CardRef::spell_trap(0, 0), vec![]);
    play_until(&mut d, |d| picking(d) || idle(d));
    pick_card(&mut d, BEWD);
    settle(&mut d);
    assert!(!d.players[1].hand.contains(&BEWD));
    assert!(d.players[1].deck.contains(&BEWD));
}

#[test]
fn pyro_clock_of_destiny_moves_the_turn_count_forward() {
    let clock = id("Pyro Clock of Destiny");
    let mut d = duel(&[]);
    set_card(&mut d, 0, 0, clock);
    face_up_st(&mut d, 0, 1, SWORDS);
    act(&mut d, CardRef::spell_trap(0, 0), vec![]);
    settle(&mut d);
    assert_eq!(d.players[0].spell_traps[1].as_ref().unwrap().counter, 1);
}

#[test]
fn reckless_greed_draws_two_and_skips_two_draws() {
    let greed = id("Reckless Greed");
    let mut d = duel(&[]);
    set_card(&mut d, 0, 0, greed);
    act(&mut d, CardRef::spell_trap(0, 0), vec![]);
    settle(&mut d);
    assert_eq!(d.players[0].hand.len(), 2);
    play_until(&mut d, main1_of(3));
    assert_eq!(d.players[0].hand.len(), 2);
    play_until(&mut d, main1_of(5));
    assert_eq!(d.players[0].hand.len(), 2);
    play_until(&mut d, main1_of(7));
    assert_eq!(d.players[0].hand.len(), 3);
}

#[test]
fn pharaohs_treasure_returns_a_card_from_the_graveyard_when_drawn() {
    let treasure = id("Pharaoh's Treasure");
    let mut d = duel(&[]);
    set_card(&mut d, 0, 0, treasure);
    d.players[0].graveyard.push(POT);
    act(&mut d, CardRef::spell_trap(0, 0), vec![]);
    settle(&mut d);
    assert!(d.players[0].deck.contains(&treasure));
    // Draw it: it goes to the GY, and Pot of Greed comes back.
    let i = d.players[0].deck.iter().position(|&c| c == treasure).unwrap();
    d.players[0].deck.remove(i);
    d.players[0].deck.push(treasure);
    play_until(&mut d, |d| d.turn == 3 && choosing(d));
    let g = grave_ref(&d, 0, POT);
    choose(&mut d, vec![g]);
    settle(&mut d);
    assert!(d.players[0].hand.contains(&POT));
    assert!(d.players[0].graveyard.contains(&treasure));
}

#[test]
fn coffin_seller_burns_for_each_batch_of_monsters_sent_to_the_gy() {
    let seller = id("Coffin Seller");
    let mut d = duel(&[DARK_HOLE]);
    face_up_st(&mut d, 0, 0, seller);
    up(&mut d, 1, 0, BEWD);
    up(&mut d, 1, 1, CELTIC);
    activate(&mut d, DARK_HOLE, vec![]);
    settle(&mut d);
    assert_eq!(d.players[1].lp, 7700);
    // Spells don't count.
    let mut d = duel(&[MST]);
    face_up_st(&mut d, 0, 0, seller);
    set_card(&mut d, 1, 0, MIRROR_FORCE);
    activate(&mut d, MST, vec![CardRef::spell_trap(1, 0)]);
    settle(&mut d);
    assert_eq!(d.players[1].lp, 8000);
}

#[test]
fn curse_of_aging_weakens_the_opponents_monsters() {
    let curse = id("Curse of Aging");
    let mut d = duel(&[POT]);
    set_card(&mut d, 0, 0, curse);
    up(&mut d, 1, 0, BEWD);
    act(&mut d, CardRef::spell_trap(0, 0), vec![CardRef::hand(0, 0)]);
    settle(&mut d);
    assert_eq!((d.atk(CardRef::monster(1, 0)), d.def(CardRef::monster(1, 0))), (2500, 2000));
    assert!(d.players[0].graveyard.contains(&POT));
}

#[test]
fn barrel_behind_the_door_sends_effect_damage_back() {
    let barrel = id("Barrel Behind the Door");
    let mut d = duel(&[HINOTAMA]);
    set_card(&mut d, 1, 0, barrel);
    activate(&mut d, HINOTAMA, vec![]);
    assert!(has_activation(&d, CardRef::spell_trap(1, 0)));
    act(&mut d, CardRef::spell_trap(1, 0), vec![]);
    settle(&mut d);
    assert_eq!((d.players[0].lp, d.players[1].lp), (7500, 8000));
    // Not against a card that deals no damage.
    let mut d = duel(&[POT]);
    set_card(&mut d, 1, 0, barrel);
    activate(&mut d, POT, vec![]);
    assert!(!has_activation(&d, CardRef::spell_trap(1, 0)));
}

#[test]
fn raigeki_break_discards_to_destroy_a_card() {
    let raigeki = id("Raigeki Break");
    let mut d = duel(&[POT]);
    set_card(&mut d, 0, 0, raigeki);
    up(&mut d, 1, 0, BEWD);
    act(&mut d, CardRef::spell_trap(0, 0), vec![CardRef::hand(0, 0), CardRef::monster(1, 0)]);
    settle(&mut d);
    assert!(d.players[1].graveyard.contains(&BEWD));
}

#[test]
fn narrow_pass_allows_only_two_more_normal_summons() {
    let pass = id("Narrow Pass");
    let mut d = duel(&[CELTIC, CELTIC, CELTIC]);
    set_card(&mut d, 0, 0, pass);
    up(&mut d, 1, 0, BEWD);
    up(&mut d, 1, 1, BEWD);
    up(&mut d, 1, 2, BEWD);
    assert!(!has_activation(&d, CardRef::spell_trap(0, 0)), "3 monsters");
    d.players[1].monsters[2] = None;
    act(&mut d, CardRef::spell_trap(0, 0), vec![]);
    settle(&mut d);
    for _ in 0..2 {
        assert!(d.legal_actions().iter().any(|a| matches!(a, Action::NormalSummon { .. })));
        summon(&mut d, 0, vec![]);
        settle(&mut d);
        d.players[0].normal_summoned_this_turn = false;
    }
    assert!(!d.legal_actions().iter().any(|a| matches!(a, Action::NormalSummon { .. } | Action::SetMonster { .. })));
}

#[test]
fn disturbance_strategy_reshuffles_the_opponents_hand() {
    let strategy = id("Disturbance Strategy");
    let mut d = duel(&[]);
    set_card(&mut d, 0, 0, strategy);
    d.players[1].hand = vec![BEWD, BEWD, BEWD];
    act(&mut d, CardRef::spell_trap(0, 0), vec![]);
    settle(&mut d);
    assert_eq!(d.players[1].hand.len(), 3);
    assert!(d.players[1].deck.iter().filter(|&&c| c == BEWD).count() + d.players[1].hand.iter().filter(|&&c| c == BEWD).count() == 3);
    assert_eq!(d.players[0].hand.len(), 0);
}

#[test]
fn trap_of_board_eraser_stops_effect_damage_and_makes_them_discard() {
    let eraser = id("Trap of Board Eraser");
    let mut d = duel(&[HINOTAMA, POT]);
    set_card(&mut d, 1, 0, eraser);
    activate(&mut d, HINOTAMA, vec![]);
    act(&mut d, CardRef::spell_trap(1, 0), vec![]);
    play_until(&mut d, |d| picking(d) || idle(d));
    assert_eq!(d.prompt().player, 0);
    pick_card(&mut d, POT);
    settle(&mut d);
    assert_eq!((d.players[0].lp, d.players[1].lp), (8000, 8000));
    assert!(d.players[0].graveyard.contains(&POT));
}

#[test]
fn rite_of_spirit_revives_a_gravekeeper_even_with_necrovalley() {
    let rite = id("Rite of Spirit");
    let spy = id("Gravekeeper's Spy");
    let mut d = duel(&[]);
    set_card(&mut d, 0, 0, rite);
    field_spell(&mut d, 1, NECROVALLEY);
    d.players[0].graveyard.push(CELTIC);
    assert!(!has_activation(&d, CardRef::spell_trap(0, 0)));
    d.players[0].graveyard.push(spy);
    act(&mut d, CardRef::spell_trap(0, 0), vec![CardRef::grave(0, 1)]);
    settle(&mut d);
    assert_eq!(card_at(&d, CardRef::monster(0, 2)), Some(spy));
}

#[test]
fn non_aggression_area_stops_the_opponents_summons_next_turn() {
    let area = id("Non Aggression Area");
    let mut d = duel(&[]);
    set_card(&mut d, 0, 0, area);
    assert!(!has_activation(&d, CardRef::spell_trap(0, 0)), "only in your Standby Phase");
    play_until(&mut d, |d| d.turn == 3 && d.phase == Phase::Standby && idle(d));
    d.players[0].hand = vec![POT];
    act(&mut d, CardRef::spell_trap(0, 0), vec![CardRef::hand(0, 0)]);
    settle(&mut d);
    play_until(&mut d, main1_of(4));
    d.players[1].hand = vec![CELTIC];
    d.players[1].normal_summoned_this_turn = false;
    assert!(!d.legal_actions().iter().any(|a| matches!(a, Action::NormalSummon { .. } | Action::SetMonster { .. })));
}

#[test]
fn d_tribe_makes_your_monsters_dragons_this_turn() {
    let tribe = id("D. Tribe");
    let mut d = duel(&[]);
    set_card(&mut d, 0, 0, tribe);
    up(&mut d, 0, 0, CELTIC);
    act(&mut d, CardRef::spell_trap(0, 0), vec![]);
    settle(&mut d);
    assert_eq!(d.race_of(CardRef::monster(0, 0)).as_deref(), Some("dragon"));
    play_until(&mut d, |d| d.turn == 2);
    assert_eq!(d.race_of(CardRef::monster(0, 0)).as_deref(), Some("warrior"));
}

#[test]
fn rope_of_life_revives_a_monster_destroyed_by_battle_stronger() {
    let rope = id("Rope of Life");
    let mut d = duel(&[POT, POT]);
    set_card(&mut d, 0, 0, rope);
    up(&mut d, 0, 0, CELTIC);
    up(&mut d, 1, 0, BEWD);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    play_until(&mut d, |d| d.prompt().player == 0 && has_activation(d, CardRef::spell_trap(0, 0)));
    let g = grave_ref(&d, 0, CELTIC);
    act(&mut d, CardRef::spell_trap(0, 0), vec![g]);
    settle(&mut d);
    assert!(d.players[0].hand.is_empty());
    let z = (0..5).find(|&z| card_at(&d, CardRef::monster(0, z)) == Some(CELTIC)).expect("revived");
    assert_eq!(d.atk(CardRef::monster(0, z)), 2200);
}

#[test]
fn nightmare_wheel_locks_a_monster_and_burns_each_standby() {
    let wheel = id("Nightmare Wheel");
    let mut d = duel(&[]);
    set_card(&mut d, 0, 0, wheel);
    up(&mut d, 1, 0, BEWD);
    act(&mut d, CardRef::spell_trap(0, 0), vec![CardRef::monster(1, 0)]);
    settle(&mut d);
    play_until(&mut d, |d| d.turn == 2 && d.phase == Phase::Battle && idle(d));
    assert!(!d.legal_actions().iter().any(|a| matches!(a, Action::Attack { .. })));
    play_until(&mut d, main1_of(3));
    assert_eq!(d.players[1].lp, 7500);
}
