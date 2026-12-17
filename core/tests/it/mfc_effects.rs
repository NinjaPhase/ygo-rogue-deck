//! Magician's Force card effects, against the real card database.

use std::sync::OnceLock;

use duel_core::card::{CardKind, Subtype};
use duel_core::engine::PromptKind;
use duel_core::state::FieldCard;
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
const MST: CardId = 5318639;
const MIRROR_FORCE: CardId = 44095762;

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
fn every_magicians_force_effect_card_has_effects_and_a_test() {
    let db = db();
    let mfc = db.set("MFC").expect("MFC is in the database");
    assert_eq!(mfc.cards.len(), 108);
    assert_eq!(mfc.released.as_deref(), Some("2003-10-10"));
    let src = include_str!("mfc_effects.rs");
    let mut effect_cards = 0;
    for (id, _) in &mfc.cards {
        let c = db.get(*id).unwrap();
        let normal = c.kind == CardKind::Monster && c.subtypes.contains(&Subtype::Normal);
        assert!(normal || !c.effects.is_empty(), "{} has no effects", c.name);
        if !normal {
            effect_cards += 1;
            let tested = src.contains(&format!("fn {}_", snake(&c.name)));
            assert!(tested, "{} has no test (fn {}_...)", c.name, snake(&c.name));
        }
    }
    assert_eq!(effect_cards, 99);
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

/// Run to the opponent's next turn (turn 2), Main Phase 1.
fn to_turn_2(d: &mut Duel) {
    play_until(d, main1_of(2));
}

fn on_field(d: &Duel, p: PlayerId, id: CardId) -> bool {
    d.players[p].monsters.iter().flatten().any(|m| m.card == id)
}

fn zone_of(d: &Duel, p: PlayerId, id: CardId) -> usize {
    d.players[p].monsters.iter().position(|m| m.as_ref().is_some_and(|m| m.card == id)).expect("on the field")
}

/// Play on until `card` has an effect to use, then use it (an optional
/// trigger, or one on the field).
fn accept(d: &mut Duel, card: CardId) -> Vec<Event> {
    let find = |d: &Duel| {
        d.legal_actions()
            .into_iter()
            .find(|a| matches!(a, Action::Activate { source, .. } if d.card_at(*source) == Some(card)))
    };
    play_until(d, |d| find(d).is_some());
    let a = find(d).unwrap();
    d.apply(a).unwrap()
}

const DM: CardId = 46986414; // Dark Magician, L7 2500/2100
const X_HEAD: CardId = 62651957; // X-Head Cannon, L4 1800/1500
const DARK_BLADE: CardId = 11321183; // L4 1800/1500
const BUSTER: CardId = 78193831; // Buster Blader, L7 2600/2300

// ------------------------------------------------------------------ unions

#[test]
fn dark_magician_girl_gains_300_for_each_dark_magician_in_the_gys() {
    let girl = id("Dark Magician Girl");
    let mut d = duel(&[]);
    up(&mut d, 0, 0, girl);
    d.players[0].graveyard.push(DM);
    d.players[1].graveyard.push(DM);
    assert_eq!(d.atk(CardRef::monster(0, 0)), 2000 + 600);
}

#[test]
fn y_dragon_head_equips_to_x_head_cannon_and_dies_in_its_place() {
    let y = id("Y-Dragon Head");
    let mut d = duel(&[DARK_HOLE]);
    up(&mut d, 0, 0, X_HEAD);
    up(&mut d, 0, 1, y);
    act(&mut d, CardRef::monster(0, 1), vec![CardRef::monster(0, 0)]);
    settle(&mut d);
    assert_eq!(card_at(&d, CardRef::spell_trap(0, 2)), Some(y));
    assert_eq!(d.atk(CardRef::monster(0, 0)), 1800 + 400);
    activate(&mut d, DARK_HOLE, vec![]);
    settle(&mut d);
    assert!(on_field(&d, 0, X_HEAD), "Y-Dragon Head was destroyed instead");
    assert!(d.players[0].graveyard.contains(&y));
    // Unequipped again, it is a monster.
    let mut d = duel(&[]);
    up(&mut d, 0, 0, X_HEAD);
    up(&mut d, 0, 1, y);
    act(&mut d, CardRef::monster(0, 1), vec![CardRef::monster(0, 0)]);
    settle(&mut d);
    play_until(&mut d, main1_of(3));
    act(&mut d, CardRef::spell_trap(0, 2), vec![]);
    settle(&mut d);
    assert!(on_field(&d, 0, y));
}

#[test]
fn z_metal_tank_equips_to_x_or_y_for_600() {
    let y = id("Y-Dragon Head");
    let z = id("Z-Metal Tank");
    let mut d = duel(&[]);
    up(&mut d, 0, 0, y);
    up(&mut d, 0, 1, z);
    act(&mut d, CardRef::monster(0, 1), vec![CardRef::monster(0, 0)]);
    settle(&mut d);
    assert_eq!(d.atk(CardRef::monster(0, 0)), 1500 + 600);
}

#[test]
fn pitch_dark_dragon_gives_dark_blade_400_and_piercing() {
    let pitch = id("Pitch-Dark Dragon");
    let mut d = duel(&[]);
    up(&mut d, 0, 0, DARK_BLADE);
    up(&mut d, 0, 1, pitch);
    act(&mut d, CardRef::monster(0, 1), vec![CardRef::monster(0, 0)]);
    settle(&mut d);
    place(&mut d, 1, 0, SILVER_FANG, Position::FaceUpDefense);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    settle(&mut d);
    assert_eq!(d.players[1].lp, 8000 - (2200 - 800));
}

#[test]
fn kiryu_powers_dark_blade_and_lets_it_attack_directly() {
    let kiryu = id("Kiryu");
    let mut d = duel(&[]);
    d.turn = 3;
    up(&mut d, 0, 0, DARK_BLADE);
    up(&mut d, 0, 1, kiryu);
    up(&mut d, 1, 0, BEWD);
    act(&mut d, CardRef::monster(0, 1), vec![CardRef::monster(0, 0)]);
    settle(&mut d);
    assert_eq!(d.atk(CardRef::monster(0, 0)), 1800 + 900);
    act(&mut d, CardRef::spell_trap(0, 2), vec![CardRef::monster(0, 0)]);
    settle(&mut d);
    assert!(d.players[0].graveyard.contains(&kiryu));
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Direct);
    settle(&mut d);
    assert_eq!(d.players[1].lp, 8000 - 1800);
}

#[test]
fn decayed_commander_summons_zombie_tiger_and_discards_on_a_direct_hit() {
    let commander = id("Decayed Commander");
    let tiger = id("Zombie Tiger");
    let mut d = duel(&[commander, tiger]);
    summon(&mut d, 0, vec![]);
    play_until(&mut d, |d| choosing(d) || idle(d));
    choose(&mut d, vec![CardRef::hand(0, 0)]);
    settle(&mut d);
    assert!(on_field(&d, 0, tiger));
    let mut d = duel(&[]);
    up(&mut d, 0, 0, commander);
    let hand = d.players[1].hand.len();
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Direct);
    settle(&mut d);
    assert_eq!(d.players[1].hand.len(), hand - 1);
}

#[test]
fn zombie_tiger_powers_decayed_commander_and_discards_when_it_kills() {
    let commander = id("Decayed Commander");
    let tiger = id("Zombie Tiger");
    let mut d = duel(&[]);
    up(&mut d, 0, 0, commander);
    up(&mut d, 0, 1, tiger);
    up(&mut d, 1, 0, CELTIC);
    act(&mut d, CardRef::monster(0, 1), vec![CardRef::monster(0, 0)]);
    settle(&mut d);
    assert_eq!(d.atk(CardRef::monster(0, 0)), 1500);
    let hand = d.players[1].hand.len();
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    settle(&mut d);
    assert!(d.players[1].graveyard.contains(&CELTIC));
    assert_eq!(d.players[1].hand.len(), hand - 1);
}

#[test]
fn giant_orc_goes_to_defense_after_attacking() {
    let orc = id("Giant Orc");
    let mut d = duel(&[]);
    up(&mut d, 0, 0, orc);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Direct);
    settle(&mut d);
    play_until(&mut d, |d| d.phase == Phase::Main2 && idle(d));
    assert_eq!(d.players[0].monsters[0].as_ref().unwrap().position, Position::FaceUpDefense);
    assert!(!d.legal_actions().contains(&Action::ChangePosition { zone: 0 }));
}

#[test]
fn second_goblin_lets_giant_orc_change_position() {
    let orc = id("Giant Orc");
    let goblin = id("Second Goblin");
    let mut d = duel(&[]);
    up(&mut d, 0, 0, orc);
    up(&mut d, 0, 1, goblin);
    act(&mut d, CardRef::monster(0, 1), vec![CardRef::monster(0, 0)]);
    settle(&mut d);
    act(&mut d, CardRef::spell_trap(0, 2), vec![]);
    settle(&mut d);
    assert_eq!(d.players[0].monsters[0].as_ref().unwrap().position, Position::FaceUpDefense);
}

#[test]
fn vampiric_orchis_summons_des_dendle() {
    let orchis = id("Vampiric Orchis");
    let dendle = id("Des Dendle");
    let mut d = duel(&[orchis, dendle]);
    summon(&mut d, 0, vec![]);
    play_until(&mut d, |d| choosing(d) || idle(d));
    choose(&mut d, vec![CardRef::hand(0, 0)]);
    settle(&mut d);
    assert!(on_field(&d, 0, dendle));
}

#[test]
fn des_dendle_makes_a_token_when_vampiric_orchis_kills() {
    let orchis = id("Vampiric Orchis");
    let dendle = id("Des Dendle");
    let mut d = duel(&[]);
    up(&mut d, 0, 0, orchis);
    up(&mut d, 0, 1, dendle);
    up(&mut d, 1, 0, CELTIC);
    act(&mut d, CardRef::monster(0, 1), vec![CardRef::monster(0, 0)]);
    settle(&mut d);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    settle(&mut d);
    assert!(d.players[1].graveyard.contains(&CELTIC));
    assert!(on_field(&d, 0, 12965762), "Wicked Plant Token");
}

#[test]
fn burning_beast_destroys_a_face_up_spell_or_trap_on_battle_damage() {
    let burning = id("Burning Beast");
    let freezing = id("Freezing Beast");
    let spring = id("Spring of Rebirth");
    let mut d = duel(&[]);
    up(&mut d, 0, 0, freezing);
    up(&mut d, 0, 1, burning);
    face_up_st(&mut d, 1, 0, spring);
    act(&mut d, CardRef::monster(0, 1), vec![CardRef::monster(0, 0)]);
    settle(&mut d);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Direct);
    play_until(&mut d, |d| choosing(d) || idle(d));
    choose(&mut d, vec![CardRef::spell_trap(1, 0)]);
    settle(&mut d);
    assert!(d.players[1].graveyard.contains(&spring));
}

#[test]
fn freezing_beast_destroys_a_face_down_spell_or_trap_on_battle_damage() {
    let burning = id("Burning Beast");
    let freezing = id("Freezing Beast");
    let mut d = duel(&[]);
    up(&mut d, 0, 0, burning);
    up(&mut d, 0, 1, freezing);
    set_card(&mut d, 1, 0, MST);
    act(&mut d, CardRef::monster(0, 1), vec![CardRef::monster(0, 0)]);
    settle(&mut d);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Direct);
    play_until(&mut d, |d| choosing(d) || idle(d));
    choose(&mut d, vec![CardRef::spell_trap(1, 0)]);
    settle(&mut d);
    assert!(d.players[1].graveyard.contains(&MST));
}

#[test]
fn union_rider_takes_an_opponents_union_monster_as_an_equip() {
    let rider = id("Union Rider");
    let y = id("Y-Dragon Head");
    let mut d = duel(&[]);
    up(&mut d, 0, 0, rider);
    up(&mut d, 1, 0, y);
    act(&mut d, CardRef::monster(0, 0), vec![CardRef::monster(1, 0)]);
    settle(&mut d);
    assert_eq!(card_at(&d, CardRef::spell_trap(0, 2)), Some(y));
    assert_eq!(d.players[0].spell_traps[2].as_ref().unwrap().equipped_to, Some(CardRef::monster(0, 0)));
    assert!(!on_field(&d, 1, y));
}

#[test]
fn dd_crazy_beast_banishes_what_it_destroys() {
    let beast = id("D.D. Crazy Beast");
    let mut d = duel(&[]);
    up(&mut d, 0, 0, beast);
    up(&mut d, 1, 0, SILVER_FANG);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    settle(&mut d);
    assert_eq!(d.players[1].banished, vec![SILVER_FANG]);
}

#[test]
fn spell_canceller_stops_spells_being_activated() {
    let canceller = id("Spell Canceller");
    let mut d = duel(&[POT]);
    up(&mut d, 1, 0, canceller);
    assert!(!has_activation(&d, CardRef::hand(0, 0)));
}

#[test]
fn neko_mane_king_ends_the_opponents_turn_when_their_effect_sends_it_to_the_gy() {
    let neko = id("Neko Mane King");
    let mut d = duel(&[]);
    up(&mut d, 0, 0, neko);
    to_turn_2(&mut d);
    d.players[1].hand.push(DARK_HOLE);
    let idx = d.players[1].hand.len() - 1;
    d.apply(Action::Activate { source: CardRef::hand(1, idx), targets: vec![] }).unwrap();
    settle(&mut d);
    assert!(d.players[0].graveyard.contains(&neko));
    assert!(d.phase == Phase::End || d.turn == 3, "the turn ends: {:?} {}", d.phase, d.turn);
}

#[test]
fn helping_robo_for_combat_draws_and_puts_a_card_on_the_bottom() {
    let robo = id("Helping Robo for Combat");
    let mut d = duel(&[POT]);
    up(&mut d, 0, 0, robo);
    up(&mut d, 1, 0, CELTIC);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    play_until(&mut d, |d| picking(d) || idle(d));
    pick_card(&mut d, POT);
    settle(&mut d);
    assert_eq!(d.players[0].deck[0], POT);
    assert_eq!(d.players[0].hand, vec![SILVER_FANG]);
}

#[test]
fn dimension_jar_banishes_up_to_3_monsters_from_each_gy() {
    let jar = id("Dimension Jar");
    let mut d = duel(&[]);
    down(&mut d, 0, 0, jar);
    d.players[0].graveyard = vec![CELTIC];
    d.players[1].graveyard = vec![BEWD, ELF, POT];
    flip_summon(&mut d, 0);
    play_until(&mut d, |d| picking(d) || idle(d));
    assert!(!d.pick_options().iter().any(|&r| d.card_at(r) == Some(POT)), "monsters only");
    pick_card(&mut d, BEWD);
    pick_card(&mut d, ELF);
    // Then the opponent banishes from your GY.
    play_until(&mut d, |d| picking(d) || idle(d));
    assert_eq!(d.prompt().player, 1);
    pick_card(&mut d, CELTIC);
    settle(&mut d);
    let mut banished = d.players[1].banished.clone();
    banished.sort();
    assert_eq!(banished, vec![ELF, BEWD]);
    assert_eq!(d.players[0].banished, vec![CELTIC]);
}

#[test]
fn great_phantom_thief_discards_the_declared_card() {
    let thief = id("Great Phantom Thief");
    let mut d = duel(&[]);
    up(&mut d, 0, 0, thief);
    d.players[1].hand = vec![BEWD, CELTIC, BEWD];
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Direct);
    play_until(&mut d, |d| declaring(d) || idle(d));
    declare(&mut d, "Blue-Eyes White Dragon");
    settle(&mut d);
    assert_eq!(d.players[1].hand, vec![CELTIC]);
}

#[test]
fn roulette_barrel_destroys_a_monster_of_a_rolled_level() {
    let barrel = id("Roulette Barrel");
    let mut destroyed = false;
    for seed in 0..20 {
        let mut d = duel_seeded(&[], seed);
        up(&mut d, 0, 0, barrel);
        up(&mut d, 1, 0, SILVER_FANG); // 3
        up(&mut d, 1, 1, CELTIC); // 4
        up(&mut d, 1, 2, id("Lesser Fiend")); // 5
        up(&mut d, 1, 3, id("Gray Wing")); // 6
        let ev = act(&mut d, CardRef::monster(0, 0), vec![]);
        let mut ev2 = ev.clone();
        ev2.extend(play_until(&mut d, |d| picking(d) || idle(d)));
        let rolls: Vec<u8> =
            ev2.iter().filter_map(|e| if let Event::DiceRolled { result, .. } = e { Some(*result) } else { None }).collect();
        assert_eq!(rolls.len(), 2);
        if picking(&d) {
            for &r in &d.pick_options() {
                assert!(rolls.contains(&d.level_of(r)));
            }
            let r = d.pick_options()[0];
            let card = d.card_at(r).unwrap();
            d.apply(Action::Pick { card: r }).unwrap();
            settle(&mut d);
            assert!(d.players[r.player].graveyard.contains(&card));
            destroyed = true;
        }
    }
    assert!(destroyed);
}

#[test]
fn paladin_of_white_dragon_destroys_face_down_monsters_it_attacks() {
    let paladin = id("Paladin of White Dragon");
    let mut d = duel(&[]);
    up(&mut d, 0, 0, paladin);
    down(&mut d, 1, 0, id("Man-Eater Bug"));
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    settle(&mut d);
    assert!(d.players[1].graveyard.contains(&id("Man-Eater Bug")));
    assert!(on_field(&d, 0, paladin), "destroyed before it flipped");
}

#[test]
fn paladin_of_white_dragon_tributes_itself_for_blue_eyes() {
    let paladin = id("Paladin of White Dragon");
    let mut d = duel(&[]);
    d.turn = 3;
    up(&mut d, 0, 0, paladin);
    d.players[0].deck.push(BEWD);
    let deck = deck_ref(&d, 0, BEWD);
    act(&mut d, CardRef::monster(0, 0), vec![deck]);
    settle(&mut d);
    assert!(on_field(&d, 0, BEWD));
    d.apply(Action::NextPhase).unwrap();
    pass_windows(&mut d);
    assert!(!can_attack(&d, zone_of(&d, 0, BEWD), AttackTarget::Direct));
}

#[test]
fn white_dragon_ritual_summons_paladin_of_white_dragon() {
    let ritual = id("White Dragon Ritual");
    let paladin = id("Paladin of White Dragon");
    let mut d = duel(&[ritual, paladin, CELTIC]);
    activate(&mut d, ritual, vec![CardRef::hand(0, 1), CardRef::hand(0, 2)]);
    settle(&mut d);
    assert!(on_field(&d, 0, paladin));
    assert!(d.players[0].graveyard.contains(&CELTIC));
}

#[test]
fn frontline_base_summons_a_union_from_the_hand() {
    let base = id("Frontline Base");
    let y = id("Y-Dragon Head");
    let mut d = duel(&[y]);
    face_up_st(&mut d, 0, 0, base);
    act(&mut d, CardRef::spell_trap(0, 0), vec![CardRef::hand(0, 0)]);
    settle(&mut d);
    assert!(on_field(&d, 0, y));
}

#[test]
fn demotion_lowers_the_equipped_monsters_level_by_2() {
    let demotion = id("Demotion");
    let mut d = duel(&[demotion]);
    up(&mut d, 0, 0, BEWD);
    activate(&mut d, demotion, vec![CardRef::monster(0, 0)]);
    settle(&mut d);
    assert_eq!(d.level_of(CardRef::monster(0, 0)), 6);
}

#[test]
fn combination_attack_splits_a_union_off_for_another_attack() {
    let combo = id("Combination Attack");
    let y = id("Y-Dragon Head");
    let mut d = duel(&[combo]);
    d.turn = 3;
    up(&mut d, 0, 0, X_HEAD);
    up(&mut d, 0, 1, y);
    act(&mut d, CardRef::monster(0, 1), vec![CardRef::monster(0, 0)]);
    settle(&mut d);
    d.apply(Action::NextPhase).unwrap();
    pass_windows(&mut d);
    attack(&mut d, 0, AttackTarget::Direct);
    settle(&mut d);
    assert_eq!(d.players[1].lp, 8000 - 2200);
    activate(&mut d, combo, vec![CardRef::monster(0, 0)]);
    settle(&mut d);
    assert!(on_field(&d, 0, y));
    attack(&mut d, 0, AttackTarget::Direct);
    settle(&mut d);
    assert_eq!(d.players[1].lp, 8000 - 2200 - 1800);
    // One more attack for the one it had made.
    assert!(!can_attack(&d, 0, AttackTarget::Direct));
}

#[test]
fn extra_attacks_take_the_largest_not_the_sum() {
    // Hayabusa Knight attacks twice; one more extra attack this turn (Gray
    // Wing's, value 1) still leaves it at two, as EFFECT_EXTRA_ATTACK.
    let hayabusa = id("Hayabusa Knight");
    let mut d = duel(&[]);
    up(&mut d, 0, 0, hayabusa);
    to_battle(&mut d);
    let turn = d.turn;
    d.players[0].monsters[0].as_mut().unwrap().extra_attack = Some((turn, 1));
    for _ in 0..2 {
        attack(&mut d, 0, AttackTarget::Direct);
        settle(&mut d);
    }
    assert_eq!(d.players[1].lp, 8000 - 2 * 1000);
    assert!(!can_attack(&d, 0, AttackTarget::Direct));
}

#[test]
fn kaiser_colosseum_caps_the_opponents_monsters_at_yours() {
    let colosseum = id("Kaiser Colosseum");
    let mut d = duel(&[]);
    face_up_st(&mut d, 0, 0, colosseum);
    up(&mut d, 0, 0, CELTIC);
    to_turn_2(&mut d);
    up(&mut d, 1, 0, ELF);
    assert!(!d.legal_actions().iter().any(|a| matches!(a, Action::NormalSummon { .. } | Action::SetMonster { .. })));
    // A Tribute Summon keeps the count, so it is allowed; so is a Flip
    // Summon.
    let fiend = id("Lesser Fiend");
    d.players[1].hand = vec![fiend, SILVER_FANG];
    let legal = d.legal_actions();
    assert!(legal.contains(&Action::NormalSummon { hand_idx: 0, tributes: vec![0] }));
    assert!(!legal.contains(&Action::NormalSummon { hand_idx: 1, tributes: vec![] }));
    d.players[1].monsters[0].as_mut().unwrap().position = Position::FaceDownDefense;
    assert!(d.legal_actions().contains(&Action::FlipSummon { zone: 0 }));
    // Monster Reborn: a Special Summon is capped too.
    d.players[1].hand = vec![REBORN];
    d.players[1].graveyard = vec![BEWD];
    assert!(!d.legal_actions().iter().any(|a| matches!(a, Action::Activate { .. })));
}

#[test]
fn autonomous_action_unit_summons_from_the_opponents_gy() {
    let unit = id("Autonomous Action Unit");
    let mut d = duel(&[unit]);
    d.players[1].graveyard.push(BEWD);
    let g = grave_ref(&d, 1, BEWD);
    activate(&mut d, unit, vec![g]);
    settle(&mut d);
    assert!(on_field(&d, 0, BEWD));
    assert_eq!(d.players[0].lp, 6500);
    assert_eq!(card_at(&d, CardRef::spell_trap(0, 2)), Some(unit));
}

#[test]
fn poison_of_the_old_man_gains_1200_or_burns_800() {
    let poison = id("Poison of the Old Man");
    let mut d = duel(&[poison]);
    activate(&mut d, poison, vec![]);
    play_until(&mut d, |d| declaring(d) || idle(d));
    declare(&mut d, "Gain 1200 LP");
    settle(&mut d);
    assert_eq!(d.players[0].lp, 9200);
    let mut d = duel(&[poison]);
    activate(&mut d, poison, vec![]);
    play_until(&mut d, |d| declaring(d) || idle(d));
    declare(&mut d, "Inflict 800 damage");
    settle(&mut d);
    assert_eq!(d.players[1].lp, 7200);
}

#[test]
fn ante_burns_whoever_reveals_the_lower_level() {
    let ante = id("Ante");
    let mut d = duel(&[ante, BEWD]);
    d.players[1].hand = vec![CELTIC];
    activate(&mut d, ante, vec![]);
    play_until(&mut d, |d| picking(d) || idle(d));
    pick_card(&mut d, BEWD);
    play_until(&mut d, |d| picking(d) || idle(d));
    pick_card(&mut d, CELTIC);
    settle(&mut d);
    assert_eq!(d.players[1].lp, 7000);
    assert_eq!(d.players[0].lp, 8000);
}

#[test]
fn dark_core_discards_to_banish_a_face_up_monster() {
    let core = id("Dark Core");
    let mut d = duel(&[core, POT]);
    up(&mut d, 1, 0, BEWD);
    activate(&mut d, core, vec![CardRef::hand(0, 1), CardRef::monster(1, 0)]);
    settle(&mut d);
    assert_eq!(d.players[1].banished, vec![BEWD]);
    assert!(d.players[0].graveyard.contains(&POT));
}

#[test]
fn raregold_armor_draws_every_attack_to_the_equipped_monster() {
    let armor = id("Raregold Armor");
    let mut d = duel(&[armor]);
    up(&mut d, 0, 0, ELF);
    up(&mut d, 0, 1, CELTIC);
    activate(&mut d, armor, vec![CardRef::monster(0, 1)]);
    settle(&mut d);
    opponent_battle(&mut d, BEWD);
    assert!(can_attack(&d, 0, AttackTarget::Monster(1)));
    assert!(!can_attack(&d, 0, AttackTarget::Monster(0)));
}

#[test]
fn metalsilver_armor_stops_the_opponent_targeting_your_other_monsters() {
    let armor = id("Metalsilver Armor");
    let moon = id("Book of Moon");
    let mut d = duel(&[moon]);
    up(&mut d, 1, 0, CELTIC);
    up(&mut d, 1, 1, ELF);
    d.players[1].spell_traps[0] = Some({
        let mut f = FieldCard::new(armor, Position::FaceUpAttack, 0);
        f.equipped_to = Some(CardRef::monster(1, 0));
        f
    });
    let targets: Vec<Vec<CardRef>> = d
        .legal_actions()
        .into_iter()
        .filter_map(|a| match a {
            Action::Activate { targets, .. } => Some(targets),
            _ => None,
        })
        .collect();
    assert!(targets.contains(&vec![CardRef::monster(1, 0)]));
    assert!(!targets.contains(&vec![CardRef::monster(1, 1)]));
}

#[test]
fn kishido_spirit_keeps_your_monsters_alive_in_a_tie() {
    let kishido = id("Kishido Spirit");
    let mut d = duel(&[]);
    face_up_st(&mut d, 0, 0, kishido);
    up(&mut d, 0, 0, CELTIC);
    up(&mut d, 1, 0, CELTIC);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    settle(&mut d);
    assert!(on_field(&d, 0, CELTIC));
    assert!(!on_field(&d, 1, CELTIC));
}

#[test]
fn tribute_doll_summons_a_level_7_that_cant_attack() {
    let doll = id("Tribute Doll");
    let mut d = duel(&[doll, DM]);
    d.turn = 3;
    up(&mut d, 0, 0, CELTIC);
    activate(&mut d, doll, vec![CardRef::monster(0, 0), CardRef::hand(0, 1)]);
    settle(&mut d);
    assert!(on_field(&d, 0, DM));
    assert!(d.players[0].graveyard.contains(&CELTIC));
    d.apply(Action::NextPhase).unwrap();
    pass_windows(&mut d);
    assert!(!can_attack(&d, zone_of(&d, 0, DM), AttackTarget::Direct));
}

// ------------------------------------------------------------ spells/traps

#[test]
fn wave_motion_cannon_burns_1000_for_each_of_your_standby_phases() {
    let cannon = id("Wave-Motion Cannon");
    let mut d = duel(&[cannon]);
    activate(&mut d, cannon, vec![]);
    settle(&mut d);
    play_until(&mut d, main1_of(5));
    act(&mut d, CardRef::spell_trap(0, 2), vec![]);
    settle(&mut d);
    assert_eq!(d.players[1].lp, 8000 - 2000);
    assert!(d.players[0].graveyard.contains(&cannon));
}

#[test]
fn huge_revolution_wipes_the_opponent_out_with_the_three_people() {
    let revolution = id("Huge Revolution");
    let mut d = duel(&[]);
    up(&mut d, 0, 0, 12143771);
    up(&mut d, 0, 1, 58538870);
    up(&mut d, 0, 2, 85936485);
    set_card(&mut d, 0, 0, revolution);
    up(&mut d, 1, 0, BEWD);
    set_card(&mut d, 1, 0, MIRROR_FORCE);
    act(&mut d, CardRef::spell_trap(0, 0), vec![]);
    settle(&mut d);
    assert!(d.players[1].hand.is_empty());
    assert!(d.players[1].monsters.iter().all(Option::is_none));
    assert!(d.players[1].spell_traps.iter().all(Option::is_none));
    // Not without all three.
    let mut d = duel(&[]);
    up(&mut d, 0, 0, 12143771);
    up(&mut d, 0, 1, 58538870);
    set_card(&mut d, 0, 0, revolution);
    assert!(!has_activation(&d, CardRef::spell_trap(0, 0)));
}

#[test]
fn thunder_of_ruler_stops_the_opponents_battle_phase() {
    let thunder = id("Thunder of Ruler");
    let mut d = duel(&[]);
    set_card(&mut d, 0, 0, thunder);
    play_until(&mut d, |d| d.turn == 2 && d.prompt().player == 0 && has_activation(d, CardRef::spell_trap(0, 0)));
    assert_eq!(d.phase, Phase::Standby);
    act(&mut d, CardRef::spell_trap(0, 0), vec![]);
    play_until(&mut d, main1_of(2));
    up(&mut d, 1, 0, BEWD);
    d.apply(Action::NextPhase).unwrap();
    assert_ne!(d.phase, Phase::Battle);
}

#[test]
fn spell_shield_type_8_negates_a_spell_that_targets_one_monster() {
    let shield = id("Spell Shield Type-8");
    let moon = id("Book of Moon");
    let mut d = duel(&[moon]);
    set_card(&mut d, 1, 0, shield);
    up(&mut d, 1, 0, BEWD);
    activate(&mut d, moon, vec![CardRef::monster(1, 0)]);
    play_until(&mut d, |d| d.prompt().player == 1 && has_activation(d, CardRef::spell_trap(1, 0)));
    act(&mut d, CardRef::spell_trap(1, 0), vec![]);
    settle(&mut d);
    assert_eq!(d.players[1].monsters[0].as_ref().unwrap().position, Position::FaceUpAttack);
    // Or any Spell, by sending a Spell from the hand.
    let mut d = duel(&[POT]);
    set_card(&mut d, 1, 0, shield);
    d.players[1].hand = vec![MST];
    let hand = d.players[0].hand.len();
    activate(&mut d, POT, vec![]);
    play_until(&mut d, |d| d.prompt().player == 1 && has_activation(d, CardRef::spell_trap(1, 0)));
    act(&mut d, CardRef::spell_trap(1, 0), vec![CardRef::hand(1, 0)]);
    settle(&mut d);
    assert!(d.players[1].graveyard.contains(&MST));
    assert_eq!(d.players[0].hand.len(), hand - 1, "Pot of Greed drew nothing");
}

#[test]
fn meteorain_gives_your_monsters_piercing_damage() {
    let meteorain = id("Meteorain");
    let mut d = duel(&[]);
    d.turn = 3;
    set_card(&mut d, 0, 0, meteorain);
    up(&mut d, 0, 0, BEWD);
    place(&mut d, 1, 0, ELF, Position::FaceUpDefense);
    act(&mut d, CardRef::spell_trap(0, 0), vec![]);
    settle(&mut d);
    d.apply(Action::NextPhase).unwrap();
    pass_windows(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    settle(&mut d);
    assert_eq!(d.players[1].lp, 8000 - 1000);
}

#[test]
fn pineapple_blast_makes_the_opponent_destroy_down_to_your_count() {
    let blast = id("Pineapple Blast");
    let mut d = duel(&[CELTIC]);
    set_card(&mut d, 0, 0, blast);
    up(&mut d, 1, 0, BEWD);
    up(&mut d, 1, 1, ELF);
    up(&mut d, 1, 2, SILVER_FANG);
    summon(&mut d, 0, vec![]);
    play_until(&mut d, |d| d.prompt().player == 0 && has_activation(d, CardRef::spell_trap(0, 0)));
    act(&mut d, CardRef::spell_trap(0, 0), vec![]);
    play_until(&mut d, |d| picking(d) || idle(d));
    assert_eq!(d.prompt().player, 1);
    pick_card(&mut d, SILVER_FANG);
    pick_card(&mut d, ELF);
    settle(&mut d);
    assert_eq!(d.players[1].monster_count(), 1);
    assert!(on_field(&d, 1, BEWD));
}

#[test]
fn secret_barrel_burns_200_per_opponents_card_in_hand_and_on_the_field() {
    let barrel = id("Secret Barrel");
    let mut d = duel(&[]);
    set_card(&mut d, 0, 0, barrel);
    d.players[1].hand = vec![BEWD, ELF];
    up(&mut d, 1, 0, CELTIC);
    set_card(&mut d, 1, 0, MST);
    act(&mut d, CardRef::spell_trap(0, 0), vec![]);
    settle(&mut d);
    assert_eq!(d.players[1].lp, 8000 - 800);
}

#[test]
fn physical_double_copies_an_opponents_monster_until_the_end_phase() {
    let double = id("Physical Double");
    let mut d = duel(&[]);
    set_card(&mut d, 0, 0, double);
    to_turn_2(&mut d);
    up(&mut d, 1, 0, BEWD);
    d.apply(Action::NextPhase).unwrap();
    play_until(&mut d, |d| d.prompt().player == 0 && has_activation(d, CardRef::spell_trap(0, 0)));
    act(&mut d, CardRef::spell_trap(0, 0), vec![CardRef::monster(1, 0)]);
    settle(&mut d);
    let z = zone_of(&d, 0, 63442605);
    assert_eq!(d.atk(CardRef::monster(0, z)), 3000);
    play_until(&mut d, main1_of(3));
    assert!(!on_field(&d, 0, 63442605));
}

#[test]
fn rivalry_of_warlords_keeps_each_player_to_one_type() {
    let rivalry = id("Rivalry of Warlords");
    let mut d = duel(&[SILVER_FANG, ELF]);
    face_up_st(&mut d, 0, 0, rivalry);
    up(&mut d, 0, 0, CELTIC);
    assert!(!d.legal_actions().iter().any(|a| matches!(a, Action::NormalSummon { .. })));
    let mut d = duel(&[CELTIC]);
    face_up_st(&mut d, 0, 0, rivalry);
    up(&mut d, 0, 0, CELTIC);
    assert!(d.legal_actions().iter().any(|a| matches!(a, Action::NormalSummon { .. })));
}

#[test]
fn formation_union_equips_a_union_or_frees_it() {
    let formation = id("Formation Union");
    let y = id("Y-Dragon Head");
    let mut d = duel(&[]);
    set_card(&mut d, 0, 0, formation);
    up(&mut d, 0, 0, X_HEAD);
    up(&mut d, 0, 1, y);
    act(&mut d, CardRef::spell_trap(0, 0), vec![CardRef::monster(0, 1), CardRef::monster(0, 0)]);
    settle(&mut d);
    assert_eq!(d.atk(CardRef::monster(0, 0)), 2200);
    assert!(!on_field(&d, 0, y));
    let union_zone = d.players[0].spell_traps.iter().position(|s| s.as_ref().is_some_and(|s| s.card == y)).unwrap();
    set_card(&mut d, 0, 4, formation);
    act(&mut d, CardRef::spell_trap(0, 4), vec![CardRef::monster(0, 0)]);
    settle(&mut d);
    assert!(on_field(&d, 0, y));
    assert!(card_at(&d, CardRef::spell_trap(0, union_zone)).is_none());
}

#[test]
fn adhesion_trap_hole_halves_a_summoned_monsters_original_atk() {
    let hole = id("Adhesion Trap Hole");
    let mut d = duel(&[CELTIC]);
    set_card(&mut d, 1, 0, hole);
    summon(&mut d, 0, vec![]);
    play_until(&mut d, |d| d.prompt().player == 1 && has_activation(d, CardRef::spell_trap(1, 0)));
    act(&mut d, CardRef::spell_trap(1, 0), vec![]);
    settle(&mut d);
    assert_eq!(d.atk(CardRef::monster(0, 2)), 700);
}

// --------------------------------------------------------------- cannons

#[test]
fn xy_dragon_cannon_is_summoned_by_banishing_x_and_y() {
    let xy = id("XY-Dragon Cannon");
    let y = id("Y-Dragon Head");
    let mut d = duel(&[POT]);
    d.players[0].extra = vec![xy];
    up(&mut d, 0, 0, X_HEAD);
    up(&mut d, 0, 1, y);
    act(&mut d, CardRef::extra(0, 0), vec![CardRef::monster(0, 0), CardRef::monster(0, 1)]);
    settle(&mut d);
    assert!(on_field(&d, 0, xy));
    assert_eq!(d.players[0].banished.len(), 2);
    // It discards to destroy a face-up Spell/Trap.
    let spring = id("Spring of Rebirth");
    face_up_st(&mut d, 1, 0, spring);
    let z = zone_of(&d, 0, xy);
    act(&mut d, CardRef::monster(0, z), vec![CardRef::hand(0, 0), CardRef::spell_trap(1, 0)]);
    settle(&mut d);
    assert!(d.players[1].graveyard.contains(&spring));
    // Not from the GY.
    let mut d = duel(&[REBORN]);
    d.players[0].graveyard.push(xy);
    assert!(!has_activation(&d, CardRef::hand(0, 0)));
}

#[test]
fn xyz_dragon_cannon_is_summoned_by_banishing_x_y_and_z() {
    let xyz = id("XYZ-Dragon Cannon");
    let y = id("Y-Dragon Head");
    let z = id("Z-Metal Tank");
    let mut d = duel(&[POT]);
    d.players[0].extra = vec![xyz];
    up(&mut d, 0, 0, X_HEAD);
    up(&mut d, 0, 1, y);
    up(&mut d, 0, 2, z);
    up(&mut d, 1, 0, BEWD);
    act(&mut d, CardRef::extra(0, 0), vec![CardRef::monster(0, 0), CardRef::monster(0, 1), CardRef::monster(0, 2)]);
    settle(&mut d);
    let at = zone_of(&d, 0, xyz);
    act(&mut d, CardRef::monster(0, at), vec![CardRef::hand(0, 0), CardRef::monster(1, 0)]);
    settle(&mut d);
    assert!(d.players[1].graveyard.contains(&BEWD));
}

#[test]
fn xz_tank_cannon_is_summoned_by_banishing_x_and_z() {
    let xz = id("XZ-Tank Cannon");
    let z = id("Z-Metal Tank");
    let mut d = duel(&[POT]);
    d.players[0].extra = vec![xz];
    up(&mut d, 0, 0, X_HEAD);
    up(&mut d, 0, 1, z);
    set_card(&mut d, 1, 0, MIRROR_FORCE);
    act(&mut d, CardRef::extra(0, 0), vec![CardRef::monster(0, 0), CardRef::monster(0, 1)]);
    settle(&mut d);
    let at = zone_of(&d, 0, xz);
    act(&mut d, CardRef::monster(0, at), vec![CardRef::hand(0, 0), CardRef::spell_trap(1, 0)]);
    settle(&mut d);
    assert!(d.players[1].graveyard.contains(&MIRROR_FORCE), "a face-down card");
}

#[test]
fn yz_tank_dragon_is_summoned_by_banishing_y_and_z() {
    let yz = id("YZ-Tank Dragon");
    let y = id("Y-Dragon Head");
    let z = id("Z-Metal Tank");
    let mut d = duel(&[POT]);
    d.players[0].extra = vec![yz];
    up(&mut d, 0, 0, y);
    up(&mut d, 0, 1, z);
    down(&mut d, 1, 0, CELTIC);
    act(&mut d, CardRef::extra(0, 0), vec![CardRef::monster(0, 0), CardRef::monster(0, 1)]);
    settle(&mut d);
    let at = zone_of(&d, 0, yz);
    act(&mut d, CardRef::monster(0, at), vec![CardRef::hand(0, 0), CardRef::monster(1, 0)]);
    settle(&mut d);
    assert!(d.players[1].graveyard.contains(&CELTIC), "a face-down monster");
}

// -------------------------------------------------------------- amazoness

#[test]
fn amazoness_paladin_gains_100_for_each_amazoness() {
    let paladin = id("Amazoness Paladin");
    let fighter = id("Amazoness Fighter");
    let mut d = duel(&[]);
    up(&mut d, 0, 0, paladin);
    up(&mut d, 0, 1, fighter);
    assert_eq!(d.atk(CardRef::monster(0, 0)), 1700 + 200);
}

#[test]
fn amazoness_fighter_takes_no_battle_damage() {
    let fighter = id("Amazoness Fighter");
    let mut d = duel(&[]);
    up(&mut d, 0, 0, fighter);
    up(&mut d, 1, 0, BEWD);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    settle(&mut d);
    assert_eq!(d.players[0].lp, 8000);
}

#[test]
fn amazoness_swords_woman_turns_its_battle_damage_on_the_opponent() {
    let swords = id("Amazoness Swords Woman");
    let mut d = duel(&[]);
    up(&mut d, 0, 0, swords);
    up(&mut d, 1, 0, BEWD);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    settle(&mut d);
    assert_eq!(d.players[0].lp, 8000);
    assert_eq!(d.players[1].lp, 8000 - 1500);
}

#[test]
fn amazoness_blowpiper_weakens_a_monster_each_standby() {
    let blowpiper = id("Amazoness Blowpiper");
    let mut d = duel(&[]);
    up(&mut d, 0, 0, blowpiper);
    up(&mut d, 1, 0, BEWD);
    play_until(&mut d, |d| (d.turn == 3 && choosing(d)) || main1_of(3)(d));
    choose(&mut d, vec![CardRef::monster(1, 0)]);
    play_until(&mut d, main1_of(3));
    assert_eq!(d.atk(CardRef::monster(1, 0)), 2500);
}

#[test]
fn amazoness_tiger_shields_the_other_amazoness() {
    let tiger = id("Amazoness Tiger");
    let paladin = id("Amazoness Paladin");
    let mut d = duel(&[tiger]);
    up(&mut d, 0, 0, tiger);
    up(&mut d, 0, 1, paladin);
    assert_eq!(d.atk(CardRef::monster(0, 0)), 1100 + 800);
    assert!(!d.legal_actions().iter().any(|a| matches!(a, Action::NormalSummon { .. })), "only one");
    opponent_battle(&mut d, BEWD);
    assert!(can_attack(&d, 0, AttackTarget::Monster(0)));
    assert!(!can_attack(&d, 0, AttackTarget::Monster(1)));
}

#[test]
fn amazoness_tiger_is_unique_on_your_field() {
    let tiger = id("Amazoness Tiger");
    let absorbing = id("The Spell Absorbing Life");
    // A second one can be Set, but not Flip Summoned.
    let mut d = duel(&[tiger]);
    d.turn = 3;
    up(&mut d, 0, 0, tiger);
    assert!(d.legal_actions().contains(&Action::SetMonster { hand_idx: 0, tributes: vec![] }));
    down(&mut d, 0, 1, tiger);
    assert!(!d.legal_actions().contains(&Action::FlipSummon { zone: 1 }));
    // Flipped face-up by a card effect, the newer one is destroyed.
    set_card(&mut d, 0, 0, absorbing);
    act(&mut d, CardRef::spell_trap(0, 0), vec![]);
    settle(&mut d);
    assert_eq!(card_at(&d, CardRef::monster(0, 0)), Some(tiger));
    assert!(card_at(&d, CardRef::monster(0, 1)).is_none());
    assert!(d.players[0].graveyard.contains(&tiger));
}

// -------------------------------------------------------- spell counters

fn with_counters(d: &mut Duel, r: CardRef, n: u32) {
    assert_eq!(r.loc, Location::Monster);
    d.players[r.player].monsters[r.idx].as_mut().unwrap().spell_counters = n;
}

#[test]
fn skilled_white_magician_takes_counters_and_becomes_buster_blader() {
    let white = id("Skilled White Magician");
    let mut d = duel(&[POT]);
    up(&mut d, 0, 0, white);
    activate(&mut d, POT, vec![]);
    settle(&mut d);
    assert_eq!(d.players[0].monsters[0].as_ref().unwrap().spell_counters, 1);
    with_counters(&mut d, CardRef::monster(0, 0), 3);
    d.players[0].deck.push(BUSTER);
    let deck = deck_ref(&d, 0, BUSTER);
    act(&mut d, CardRef::monster(0, 0), vec![deck]);
    settle(&mut d);
    assert!(on_field(&d, 0, BUSTER));
}

#[test]
fn skilled_dark_magician_takes_counters_and_becomes_dark_magician() {
    let dark = id("Skilled Dark Magician");
    let mut d = duel(&[]);
    up(&mut d, 0, 0, dark);
    assert!(!has_activation(&d, CardRef::monster(0, 0)));
    with_counters(&mut d, CardRef::monster(0, 0), 3);
    d.players[0].graveyard.push(DM);
    let g = grave_ref(&d, 0, DM);
    act(&mut d, CardRef::monster(0, 0), vec![g]);
    settle(&mut d);
    assert!(on_field(&d, 0, DM));
}

#[test]
fn apprentice_magician_places_a_counter_and_brings_a_spellcaster_when_destroyed() {
    let apprentice = id("Apprentice Magician");
    let white = id("Skilled White Magician");
    let mut d = duel(&[apprentice]);
    up(&mut d, 0, 0, white);
    summon(&mut d, 0, vec![]);
    play_until(&mut d, |d| choosing(d) || idle(d));
    choose(&mut d, vec![CardRef::monster(0, 0)]);
    settle(&mut d);
    assert_eq!(d.players[0].monsters[0].as_ref().unwrap().spell_counters, 1);
    let mut d = duel(&[]);
    up(&mut d, 0, 0, apprentice);
    up(&mut d, 1, 0, BEWD);
    d.players[0].deck.push(apprentice);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    play_until(&mut d, |d| choosing(d) || idle(d));
    let deck = deck_ref(&d, 0, apprentice);
    choose(&mut d, vec![deck]);
    settle(&mut d);
    let z = zone_of(&d, 0, apprentice);
    assert_eq!(d.players[0].monsters[z].as_ref().unwrap().position, Position::FaceDownDefense);
}

#[test]
fn old_vindictive_magician_destroys_a_monster_when_flipped() {
    let old = id("Old Vindictive Magician");
    let mut d = duel(&[]);
    down(&mut d, 0, 0, old);
    up(&mut d, 1, 0, BEWD);
    flip_summon(&mut d, 0);
    play_until(&mut d, |d| choosing(d) || idle(d));
    choose(&mut d, vec![CardRef::monster(1, 0)]);
    settle(&mut d);
    assert!(d.players[1].graveyard.contains(&BEWD));
}

#[test]
fn chaos_command_magician_negates_monster_effects_that_target_it() {
    let chaos = id("Chaos Command Magician");
    let force = id("Exiled Force");
    let mut d = duel(&[]);
    up(&mut d, 0, 0, force);
    up(&mut d, 1, 0, chaos);
    act(&mut d, CardRef::monster(0, 0), vec![CardRef::monster(1, 0)]);
    settle(&mut d);
    assert!(d.players[0].graveyard.contains(&force));
    assert!(on_field(&d, 1, chaos));
}

#[test]
fn magical_marionette_grows_with_counters_and_spends_2_to_destroy() {
    let marionette = id("Magical Marionette");
    let mut d = duel(&[]);
    up(&mut d, 0, 0, marionette);
    up(&mut d, 1, 0, BEWD);
    with_counters(&mut d, CardRef::monster(0, 0), 2);
    assert_eq!(d.atk(CardRef::monster(0, 0)), 2400);
    act(&mut d, CardRef::monster(0, 0), vec![CardRef::monster(1, 0)]);
    settle(&mut d);
    assert!(d.players[1].graveyard.contains(&BEWD));
    assert_eq!(d.atk(CardRef::monster(0, 0)), 2000);
}

#[test]
fn pixie_knight_puts_a_spell_from_the_gy_on_top_of_the_deck() {
    let pixie = id("Pixie Knight");
    let mut d = duel(&[]);
    up(&mut d, 0, 0, pixie);
    up(&mut d, 1, 0, BEWD);
    d.players[0].graveyard = vec![POT, DARK_HOLE];
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    play_until(&mut d, |d| picking(d) || idle(d));
    assert_eq!(d.prompt().player, 1, "the opponent chooses");
    pick_card(&mut d, POT);
    settle(&mut d);
    assert_eq!(d.players[0].deck.last(), Some(&POT));
}

#[test]
fn breaker_the_magical_warrior_spends_its_counter_to_destroy_a_spell_or_trap() {
    let breaker = id("Breaker the Magical Warrior");
    let mut d = duel(&[breaker]);
    set_card(&mut d, 1, 0, MIRROR_FORCE);
    summon(&mut d, 0, vec![]);
    settle(&mut d);
    assert_eq!(d.atk(CardRef::monster(0, 2)), 1900);
    act(&mut d, CardRef::monster(0, 2), vec![CardRef::spell_trap(1, 0)]);
    settle(&mut d);
    assert!(d.players[1].graveyard.contains(&MIRROR_FORCE));
    assert_eq!(d.atk(CardRef::monster(0, 2)), 1600);
}

#[test]
fn magical_plant_mandragola_puts_a_counter_on_every_card_that_can_take_one() {
    let mandragola = id("Magical Plant Mandragola");
    let white = id("Skilled White Magician");
    let library = id("Royal Magical Library");
    let mut d = duel(&[]);
    down(&mut d, 0, 0, mandragola);
    up(&mut d, 0, 1, white);
    up(&mut d, 1, 0, library);
    flip_summon(&mut d, 0);
    settle(&mut d);
    assert_eq!(d.players[0].monsters[1].as_ref().unwrap().spell_counters, 1);
    assert_eq!(d.players[1].monsters[0].as_ref().unwrap().spell_counters, 1);
}

#[test]
fn magical_scientist_pays_1000_to_borrow_a_fusion_monster() {
    let scientist = id("Magical Scientist");
    let flame = id("Flame Swordsman");
    let mut d = duel(&[]);
    up(&mut d, 0, 0, scientist);
    d.players[0].extra = vec![flame];
    act(&mut d, CardRef::monster(0, 0), vec![CardRef::extra(0, 0)]);
    settle(&mut d);
    assert_eq!(d.players[0].lp, 7000);
    assert!(on_field(&d, 0, flame));
    to_turn_2(&mut d);
    assert_eq!(d.players[0].extra, vec![flame], "back at the End Phase");
}

#[test]
fn royal_magical_library_draws_for_3_counters() {
    let library = id("Royal Magical Library");
    let mut d = duel(&[]);
    up(&mut d, 0, 0, library);
    assert!(!has_activation(&d, CardRef::monster(0, 0)));
    with_counters(&mut d, CardRef::monster(0, 0), 3);
    act(&mut d, CardRef::monster(0, 0), vec![]);
    settle(&mut d);
    assert_eq!(d.players[0].hand.len(), 1);
}

#[test]
fn armor_exe_needs_a_counter_each_standby_phase() {
    let exe = id("Armor Exe");
    let mut d = duel(&[]);
    up(&mut d, 0, 0, exe);
    to_turn_2(&mut d);
    assert!(d.players[0].graveyard.contains(&exe));
    let white = id("Skilled White Magician");
    let mut d = duel(&[]);
    up(&mut d, 0, 0, exe);
    up(&mut d, 0, 1, white);
    with_counters(&mut d, CardRef::monster(0, 1), 1);
    to_turn_2(&mut d);
    assert!(on_field(&d, 0, exe));
    assert_eq!(d.players[0].monsters[1].as_ref().unwrap().spell_counters, 0);
}

#[test]
fn tribe_infecting_virus_destroys_every_face_up_monster_of_a_type() {
    let virus = id("Tribe-Infecting Virus");
    let mut d = duel(&[POT]);
    up(&mut d, 0, 0, virus);
    up(&mut d, 0, 1, CELTIC);
    up(&mut d, 1, 0, CELTIC);
    up(&mut d, 1, 1, BEWD);
    act(&mut d, CardRef::monster(0, 0), vec![CardRef::hand(0, 0)]);
    play_until(&mut d, |d| declaring(d) || idle(d));
    declare(&mut d, "Warrior");
    settle(&mut d);
    assert!(!on_field(&d, 0, CELTIC) && !on_field(&d, 1, CELTIC));
    assert!(on_field(&d, 1, BEWD));
}

#[test]
fn des_koala_burns_400_per_card_in_the_opponents_hand() {
    let koala = id("Des Koala");
    let mut d = duel(&[]);
    down(&mut d, 0, 0, koala);
    d.players[1].hand = vec![BEWD, ELF, POT];
    flip_summon(&mut d, 0);
    settle(&mut d);
    assert_eq!(d.players[1].lp, 8000 - 1200);
}

#[test]
fn dark_scorpion_cliff_the_trap_remover_mills_or_destroys_on_battle_damage() {
    let cliff = id("Dark Scorpion - Cliff the Trap Remover");
    let mut d = duel(&[]);
    up(&mut d, 0, 0, cliff);
    let deck = d.players[1].deck.len();
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Direct);
    accept(&mut d, cliff);
    play_until(&mut d, |d| declaring(d) || idle(d));
    declare(&mut d, "Send the top 2 cards of their Deck to the GY");
    settle(&mut d);
    assert_eq!(d.players[1].deck.len(), deck - 2);
    let mut d = duel(&[]);
    up(&mut d, 0, 0, cliff);
    set_card(&mut d, 1, 0, MST);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Direct);
    accept(&mut d, cliff);
    play_until(&mut d, |d| declaring(d) || idle(d));
    declare(&mut d, "Destroy a Spell/Trap Card");
    play_until(&mut d, |d| choosing(d) || idle(d));
    choose(&mut d, vec![CardRef::spell_trap(1, 0)]);
    settle(&mut d);
    assert!(d.players[1].graveyard.contains(&MST));
}

// ------------------------------------------------------------ the rest

#[test]
fn magical_merchant_digs_for_a_spell_or_trap() {
    let merchant = id("Magical Merchant");
    let mut d = duel(&[]);
    down(&mut d, 0, 0, merchant);
    d.players[0].deck.push(MST);
    d.players[0].deck.push(CELTIC);
    d.players[0].deck.push(ELF);
    flip_summon(&mut d, 0);
    settle(&mut d);
    assert_eq!(d.players[0].hand, vec![MST]);
    assert!(d.players[0].graveyard.contains(&CELTIC) && d.players[0].graveyard.contains(&ELF));
}

#[test]
fn koitsu_gives_aitsu_3000_and_piercing() {
    let koitsu = id("Koitsu");
    let aitsu = id("Aitsu");
    let mut d = duel(&[]);
    up(&mut d, 0, 0, aitsu);
    up(&mut d, 0, 1, koitsu);
    act(&mut d, CardRef::monster(0, 1), vec![CardRef::monster(0, 0)]);
    settle(&mut d);
    assert_eq!(d.atk(CardRef::monster(0, 0)), 3100);
    place(&mut d, 1, 0, ELF, Position::FaceUpDefense);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    settle(&mut d);
    assert_eq!(d.players[1].lp, 8000 - 1100);
}

#[test]
fn cats_ear_tribe_makes_its_opponents_200_atk_in_battle() {
    let cat = id("Cat's Ear Tribe");
    let mut d = duel(&[]);
    up(&mut d, 0, 0, cat);
    opponent_battle(&mut d, BEWD);
    attack(&mut d, 0, AttackTarget::Monster(0));
    settle(&mut d);
    assert!(d.players[1].graveyard.contains(&BEWD), "200 against 200");
    assert_eq!(d.players[0].lp, 8000);
}

#[test]
fn ultimate_obedient_fiend_attacks_only_as_your_last_card() {
    let fiend = id("Ultimate Obedient Fiend");
    let mut d = duel(&[POT]);
    up(&mut d, 0, 0, fiend);
    to_battle(&mut d);
    assert!(!can_attack(&d, 0, AttackTarget::Direct));
    let mut d = duel(&[]);
    up(&mut d, 0, 0, fiend);
    let troop = id("Troop Dragon");
    up(&mut d, 1, 0, troop);
    d.players[1].deck.push(troop);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    settle(&mut d);
    assert!(!on_field(&d, 1, troop), "what it destroys has its effects negated");
}

#[test]
fn dark_cat_with_white_tail_bounces_two_of_theirs_and_one_of_yours() {
    let cat = id("Dark Cat with White Tail");
    let mut d = duel(&[]);
    down(&mut d, 0, 0, cat);
    up(&mut d, 0, 1, CELTIC);
    up(&mut d, 1, 0, BEWD);
    up(&mut d, 1, 1, ELF);
    flip_summon(&mut d, 0);
    play_until(&mut d, |d| choosing(d) || idle(d));
    choose(&mut d, vec![CardRef::monster(1, 0), CardRef::monster(1, 1), CardRef::monster(0, 1)]);
    settle(&mut d);
    assert!(d.players[1].hand.contains(&BEWD) && d.players[1].hand.contains(&ELF));
    assert!(d.players[0].hand.contains(&CELTIC));
}

#[test]
fn amazoness_spellcaster_swaps_original_atk() {
    let spellcaster = id("Amazoness Spellcaster");
    let paladin = id("Amazoness Paladin");
    let mut d = duel(&[spellcaster]);
    up(&mut d, 0, 0, paladin);
    up(&mut d, 1, 0, BEWD);
    activate(&mut d, spellcaster, vec![CardRef::monster(0, 0), CardRef::monster(1, 0)]);
    settle(&mut d);
    assert_eq!(d.atk(CardRef::monster(0, 0)), 3000 + 100);
    assert_eq!(d.atk(CardRef::monster(1, 0)), 1700);
    to_turn_2(&mut d);
    assert_eq!(d.atk(CardRef::monster(1, 0)), 3000, "until the End Phase");
}

#[test]
fn continuous_destruction_punch_destroys_an_attacker_weaker_than_the_def() {
    let punch = id("Continuous Destruction Punch");
    let mut d = duel(&[]);
    face_up_st(&mut d, 0, 0, punch);
    place(&mut d, 0, 0, ELF, Position::FaceUpDefense);
    opponent_battle(&mut d, SILVER_FANG);
    // Nothing to activate: it just happens at the end of the Damage Step.
    let mut ev = attack(&mut d, 0, AttackTarget::Monster(0));
    loop {
        assert!(!has_activation(&d, CardRef::spell_trap(0, 0)));
        if idle(&d) {
            break;
        }
        ev.extend(d.apply(Action::Pass).unwrap());
    }
    assert!(d.players[1].graveyard.contains(&SILVER_FANG));
    assert!(on_field(&d, 0, ELF));
    assert!(!ev.iter().any(|e| matches!(e, Event::Activate { .. })));
    // Not against a stronger attacker, nor on your own turn.
    let mut d = duel(&[]);
    face_up_st(&mut d, 0, 0, punch);
    place(&mut d, 0, 0, ELF, Position::FaceUpDefense);
    opponent_battle(&mut d, CELTIC);
    d.players[1].monsters[0].as_mut().unwrap().card = BEWD;
    attack(&mut d, 0, AttackTarget::Monster(0));
    settle(&mut d);
    assert!(on_field(&d, 1, BEWD));
    let mut d = duel(&[]);
    face_up_st(&mut d, 0, 0, punch);
    up(&mut d, 0, 0, SILVER_FANG);
    place(&mut d, 1, 0, ELF, Position::FaceUpDefense);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    settle(&mut d);
    assert!(on_field(&d, 0, SILVER_FANG));
}

#[test]
fn big_bang_shot_pierces_and_banishes_when_it_leaves() {
    let shot = id("Big Bang Shot");
    let mut d = duel(&[shot, MST]);
    up(&mut d, 0, 0, CELTIC);
    activate(&mut d, shot, vec![CardRef::monster(0, 0)]);
    settle(&mut d);
    assert_eq!(d.atk(CardRef::monster(0, 0)), 1800);
    activate(&mut d, MST, vec![CardRef::spell_trap(0, 2)]);
    settle(&mut d);
    assert_eq!(d.players[0].banished, vec![CELTIC]);
    let mut d = duel(&[shot]);
    up(&mut d, 0, 0, CELTIC);
    place(&mut d, 1, 0, SILVER_FANG, Position::FaceUpDefense);
    activate(&mut d, shot, vec![CardRef::monster(0, 0)]);
    settle(&mut d);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    settle(&mut d);
    assert_eq!(d.players[1].lp, 8000 - 1000);
}

#[test]
fn gather_your_mind_adds_another_once_a_turn() {
    let gather = id("Gather Your Mind");
    let mut d = duel(&[gather]);
    d.players[0].deck.insert(0, gather);
    let deck = deck_ref(&d, 0, gather);
    activate(&mut d, gather, vec![deck]);
    settle(&mut d);
    assert_eq!(d.players[0].hand, vec![gather]);
    assert!(!has_activation(&d, CardRef::hand(0, 0)), "once a turn");
}

#[test]
fn mass_driver_tributes_a_monster_for_400_damage() {
    let driver = id("Mass Driver");
    let mut d = duel(&[]);
    face_up_st(&mut d, 0, 0, driver);
    up(&mut d, 0, 0, CELTIC);
    act(&mut d, CardRef::spell_trap(0, 0), vec![CardRef::monster(0, 0)]);
    settle(&mut d);
    assert_eq!(d.players[1].lp, 7600);
    assert!(d.players[0].graveyard.contains(&CELTIC));
}

#[test]
fn senri_eye_pays_100_to_look_at_the_opponents_top_card() {
    let eye = id("Senri Eye");
    let mut d = duel(&[]);
    face_up_st(&mut d, 0, 0, eye);
    play_until(&mut d, |d| d.turn == 3 && d.phase == Phase::Standby);
    let ev = accept(&mut d, eye);
    let mut ev2 = ev;
    ev2.extend(settle(&mut d));
    assert_eq!(d.players[0].lp, 7900);
    assert!(ev2.iter().any(|e| matches!(e, Event::Revealed { .. })), "{ev2:?}");
}

#[test]
fn emblem_of_dragon_destroyer_adds_buster_blader() {
    let emblem = id("Emblem of Dragon Destroyer");
    let mut d = duel(&[emblem]);
    d.players[0].graveyard.push(BUSTER);
    let g = grave_ref(&d, 0, BUSTER);
    activate(&mut d, emblem, vec![g]);
    settle(&mut d);
    assert_eq!(d.players[0].hand, vec![BUSTER]);
}

#[test]
fn jar_robber_negates_pot_of_greed_and_draws() {
    let robber = id("Jar Robber");
    let mut d = duel(&[POT]);
    set_card(&mut d, 1, 0, robber);
    let theirs = d.players[1].hand.len();
    activate(&mut d, POT, vec![]);
    play_until(&mut d, |d| d.prompt().player == 1 && has_activation(d, CardRef::spell_trap(1, 0)));
    act(&mut d, CardRef::spell_trap(1, 0), vec![]);
    settle(&mut d);
    assert!(d.players[0].hand.is_empty());
    assert_eq!(d.players[1].hand.len(), theirs + 1);
}

#[test]
fn my_body_as_a_shield_pays_1500_to_save_monsters_from_destruction() {
    let shield = id("My Body as a Shield");
    let mut d = duel(&[DARK_HOLE]);
    set_card(&mut d, 1, 0, shield);
    up(&mut d, 1, 0, BEWD);
    activate(&mut d, DARK_HOLE, vec![]);
    play_until(&mut d, |d| d.prompt().player == 1 && has_activation(d, CardRef::spell_trap(1, 0)));
    act(&mut d, CardRef::spell_trap(1, 0), vec![]);
    settle(&mut d);
    assert!(on_field(&d, 1, BEWD));
    assert_eq!(d.players[1].lp, 6500);
}

#[test]
fn spellbook_organization_reorders_the_top_3_cards() {
    let organization = id("Spellbook Organization");
    let mut d = duel(&[organization]);
    d.players[0].deck.push(BEWD);
    d.players[0].deck.push(ELF);
    d.players[0].deck.push(CELTIC);
    let n = d.players[0].deck.len();
    let at = |i: usize| CardRef::new(0, Location::Deck, i);
    activate(&mut d, organization, vec![at(n - 3), at(n - 2), at(n - 1)]);
    settle(&mut d);
    assert_eq!(&d.players[0].deck[n - 3..], &[CELTIC, ELF, BEWD], "Blue-Eyes on top");
}

#[test]
fn mega_ton_magical_cannon_spends_10_counters_to_clear_the_opponents_field() {
    let cannon = id("Mega Ton Magical Cannon");
    let marionette = id("Magical Marionette");
    let mut d = duel(&[cannon]);
    up(&mut d, 0, 0, marionette);
    with_counters(&mut d, CardRef::monster(0, 0), 10);
    up(&mut d, 1, 0, BEWD);
    set_card(&mut d, 1, 0, MIRROR_FORCE);
    activate(&mut d, cannon, vec![]);
    settle(&mut d);
    assert!(d.players[1].monsters.iter().all(Option::is_none));
    assert!(d.players[1].spell_traps.iter().all(Option::is_none));
    assert_eq!(d.players[0].monsters[0].as_ref().unwrap().spell_counters, 1, "the 10 spent, then 1 for this Spell");
}

#[test]
fn pitch_black_power_stone_moves_its_counters_to_other_cards() {
    let stone = id("Pitch-Black Power Stone");
    let white = id("Skilled White Magician");
    let mut d = duel(&[]);
    set_card(&mut d, 0, 0, stone);
    up(&mut d, 0, 0, white);
    act(&mut d, CardRef::spell_trap(0, 0), vec![]);
    settle(&mut d);
    assert_eq!(d.players[0].spell_traps[0].as_ref().unwrap().spell_counters, 3);
    act(&mut d, CardRef::spell_trap(0, 0), vec![CardRef::monster(0, 0)]);
    settle(&mut d);
    assert_eq!(d.players[0].spell_traps[0].as_ref().unwrap().spell_counters, 2);
    assert_eq!(d.players[0].monsters[0].as_ref().unwrap().spell_counters, 1);
}

#[test]
fn amazoness_archers_weakens_the_attackers_and_makes_them_attack() {
    let archers = id("Amazoness Archers");
    let paladin = id("Amazoness Paladin");
    let mut d = duel(&[]);
    set_card(&mut d, 0, 0, archers);
    up(&mut d, 0, 0, paladin);
    opponent_battle(&mut d, BEWD);
    up(&mut d, 1, 1, ELF);
    d.players[1].monsters[1].as_mut().unwrap().position = Position::FaceUpDefense;
    attack(&mut d, 0, AttackTarget::Monster(0));
    play_until(&mut d, |d| d.prompt().player == 0 && has_activation(d, CardRef::spell_trap(0, 0)));
    act(&mut d, CardRef::spell_trap(0, 0), vec![]);
    play_until(&mut d, |d| d.prompt().player == 1 && idle(d));
    assert_eq!(d.atk(CardRef::monster(1, 1)), 800 - 500);
    assert_eq!(d.players[1].monsters[1].as_ref().unwrap().position, Position::FaceUpAttack);
}

#[test]
fn dramatic_rescue_saves_a_targeted_amazoness_and_summons_from_the_hand() {
    let rescue = id("Dramatic Rescue");
    let paladin = id("Amazoness Paladin");
    let moon = id("Book of Moon");
    let mut d = duel(&[BEWD]);
    set_card(&mut d, 0, 0, rescue);
    up(&mut d, 0, 0, paladin);
    to_turn_2(&mut d);
    d.players[1].hand.push(moon);
    let idx = d.players[1].hand.len() - 1;
    d.apply(Action::Activate { source: CardRef::hand(1, idx), targets: vec![CardRef::monster(0, 0)] }).unwrap();
    play_until(&mut d, |d| d.prompt().player == 0 && has_activation(d, CardRef::spell_trap(0, 0)));
    act(&mut d, CardRef::spell_trap(0, 0), vec![CardRef::monster(0, 0)]);
    play_until(&mut d, |d| picking(d) || idle(d));
    pick_card(&mut d, BEWD);
    settle(&mut d);
    assert!(d.players[0].hand.contains(&paladin));
    assert!(on_field(&d, 0, BEWD));
}

#[test]
fn exhausting_spell_removes_every_spell_counter() {
    let exhausting = id("Exhausting Spell");
    let white = id("Skilled White Magician");
    let mut d = duel(&[]);
    set_card(&mut d, 0, 0, exhausting);
    up(&mut d, 1, 0, white);
    with_counters(&mut d, CardRef::monster(1, 0), 3);
    act(&mut d, CardRef::spell_trap(0, 0), vec![]);
    settle(&mut d);
    assert_eq!(d.players[1].monsters[0].as_ref().unwrap().spell_counters, 0);
}

#[test]
fn hidden_spellbook_shuffles_2_spells_from_the_gy_into_the_deck() {
    let spellbook = id("Hidden Spellbook");
    let mut d = duel(&[]);
    set_card(&mut d, 0, 0, spellbook);
    d.players[0].graveyard = vec![POT, DARK_HOLE];
    let deck = d.players[0].deck.len();
    act(&mut d, CardRef::spell_trap(0, 0), vec![CardRef::grave(0, 0), CardRef::grave(0, 1)]);
    settle(&mut d);
    assert_eq!(d.players[0].deck.len(), deck + 2);
    assert_eq!(d.players[0].graveyard, vec![spellbook]);
}

#[test]
fn miracle_restoring_spends_2_counters_to_revive_dark_magician() {
    let restoring = id("Miracle Restoring");
    let white = id("Skilled White Magician");
    let mut d = duel(&[]);
    set_card(&mut d, 0, 0, restoring);
    up(&mut d, 0, 0, white);
    with_counters(&mut d, CardRef::monster(0, 0), 2);
    d.players[0].graveyard.push(DM);
    let g = grave_ref(&d, 0, DM);
    act(&mut d, CardRef::spell_trap(0, 0), vec![g]);
    settle(&mut d);
    assert!(on_field(&d, 0, DM));
    assert_eq!(d.players[0].monsters[0].as_ref().unwrap().spell_counters, 0);
}

#[test]
fn remove_brainwashing_returns_monsters_to_their_owners() {
    let remove = id("Remove Brainwashing");
    let soul = id("Possessed Dark Soul");
    let mut d = duel(&[]);
    up(&mut d, 0, 0, soul);
    up(&mut d, 1, 0, SILVER_FANG);
    act(&mut d, CardRef::monster(0, 0), vec![]);
    settle(&mut d);
    assert!(on_field(&d, 0, SILVER_FANG));
    set_card(&mut d, 0, 0, remove);
    act(&mut d, CardRef::spell_trap(0, 0), vec![]);
    settle(&mut d);
    assert!(on_field(&d, 1, SILVER_FANG));
}

#[test]
fn disarmament_destroys_every_equip_card() {
    let disarmament = id("Disarmament");
    let axe = id("Axe of Despair");
    let mut d = duel(&[axe]);
    up(&mut d, 0, 0, CELTIC);
    set_card(&mut d, 0, 4, disarmament);
    activate(&mut d, axe, vec![CardRef::monster(0, 0)]);
    settle(&mut d);
    act(&mut d, CardRef::spell_trap(0, 4), vec![]);
    settle(&mut d);
    assert!(d.players[0].graveyard.contains(&axe));
    assert_eq!(d.atk(CardRef::monster(0, 0)), 1400);
}

#[test]
fn anti_spell_spends_2_counters_to_negate_a_spell() {
    let anti = id("Anti-Spell");
    let white = id("Skilled White Magician");
    let mut d = duel(&[POT]);
    set_card(&mut d, 1, 0, anti);
    up(&mut d, 1, 0, white);
    with_counters(&mut d, CardRef::monster(1, 0), 2);
    activate(&mut d, POT, vec![]);
    play_until(&mut d, |d| d.prompt().player == 1 && has_activation(d, CardRef::spell_trap(1, 0)));
    act(&mut d, CardRef::spell_trap(1, 0), vec![]);
    settle(&mut d);
    assert!(d.players[0].hand.is_empty());
    assert_eq!(d.players[1].monsters[0].as_ref().unwrap().spell_counters, 0);
}

#[test]
fn the_spell_absorbing_life_flips_every_monster_and_gains_400_per_effect_monster() {
    let absorbing = id("The Spell Absorbing Life");
    let bug = id("Man-Eater Bug");
    let mut d = duel(&[]);
    set_card(&mut d, 0, 0, absorbing);
    up(&mut d, 0, 0, id("Skilled White Magician"));
    down(&mut d, 1, 0, bug);
    down(&mut d, 1, 1, CELTIC);
    act(&mut d, CardRef::spell_trap(0, 0), vec![]);
    settle(&mut d);
    assert!(d.players[1].monsters[0].as_ref().unwrap().position.is_face_up());
    assert!(on_field(&d, 0, id("Skilled White Magician")), "no flip effects");
    assert_eq!(d.players[0].lp, 8000 + 800);
}

#[test]
fn dark_paladin_gains_500_per_dragon_and_discards_to_negate_a_spell() {
    let paladin = id("Dark Paladin");
    let mut d = duel(&[POLY, DM, BUSTER]);
    d.players[0].extra = vec![paladin];
    activate(&mut d, POLY, vec![CardRef::extra(0, 0), CardRef::hand(0, 1), CardRef::hand(0, 2)]);
    settle(&mut d);
    assert!(on_field(&d, 0, paladin));
    let mut d = duel(&[POT]);
    up(&mut d, 1, 0, paladin);
    up(&mut d, 0, 0, BEWD);
    d.players[1].graveyard.push(BEWD);
    assert_eq!(d.atk(CardRef::monster(1, 0)), 2900 + 1000);
    d.players[1].hand = vec![CELTIC];
    activate(&mut d, POT, vec![]);
    play_until(&mut d, |d| d.prompt().player == 1 && has_activation(d, CardRef::monster(1, 0)));
    act(&mut d, CardRef::monster(1, 0), vec![CardRef::hand(1, 0)]);
    settle(&mut d);
    assert!(d.players[0].hand.is_empty(), "Pot of Greed negated");
}

#[test]
fn double_spell_uses_a_spell_from_the_opponents_gy() {
    let double = id("Double Spell");
    let mut d = duel(&[double, MST]);
    d.players[1].graveyard.push(POT);
    let g = grave_ref(&d, 1, POT);
    activate(&mut d, double, vec![CardRef::hand(0, 1), g]);
    settle(&mut d);
    assert_eq!(d.players[0].hand.len(), 2);
    assert!(d.players[0].graveyard.contains(&MST));
}

#[test]
fn diffusion_wave_motion_lets_a_spellcaster_attack_every_monster() {
    let wave = id("Diffusion Wave-Motion");
    let mut d = duel(&[wave]);
    d.turn = 3;
    up(&mut d, 0, 0, DM);
    up(&mut d, 0, 1, CELTIC);
    up(&mut d, 1, 0, SILVER_FANG);
    up(&mut d, 1, 1, ELF);
    activate(&mut d, wave, vec![CardRef::monster(0, 0)]);
    settle(&mut d);
    assert_eq!(d.players[0].lp, 7000);
    d.apply(Action::NextPhase).unwrap();
    pass_windows(&mut d);
    assert!(!can_attack(&d, 1, AttackTarget::Monster(0)), "only the Spellcaster");
    attack(&mut d, 0, AttackTarget::Monster(0));
    settle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(1));
    settle(&mut d);
    assert!(d.players[1].monsters.iter().all(Option::is_none));
}

#[test]
fn either_player_can_answer_in_the_draw_and_standby_phases() {
    // The opponent: in the Draw Phase after the draw, and in the Standby
    // Phase.
    let mut d = duel(&[]);
    set_card(&mut d, 0, 0, MST);
    set_card(&mut d, 1, 0, MIRROR_FORCE);
    let hand = d.players[1].hand.len();
    play_until(&mut d, |d| d.turn == 2 && d.prompt().player == 0 && has_activation(d, CardRef::spell_trap(0, 0)));
    assert_eq!(d.phase, Phase::Draw);
    assert_eq!(d.players[1].hand.len(), hand + 1, "after the draw");
    d.apply(Action::Pass).unwrap();
    play_until(&mut d, |d| d.prompt().player == 0 && has_activation(d, CardRef::spell_trap(0, 0)));
    assert_eq!(d.phase, Phase::Standby);
    // The turn player, in their own Draw Phase.
    play_until(&mut d, |d| d.turn == 3 && d.phase == Phase::Draw);
    assert!(has_activation(&d, CardRef::spell_trap(0, 0)));
    act(&mut d, CardRef::spell_trap(0, 0), vec![CardRef::spell_trap(1, 0)]);
    settle(&mut d);
    assert!(d.players[1].graveyard.contains(&MIRROR_FORCE));
}
