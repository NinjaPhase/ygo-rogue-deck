//! Legacy of Darkness card effects, against the real card database.

use std::sync::OnceLock;

use duel_core::card::{CardKind, Subtype};
use duel_core::engine::{Prompt, PromptKind};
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
fn every_legacy_of_darkness_effect_card_has_effects_and_a_test() {
    let db = db();
    let lod = db.set("LOD").expect("LOD is in the database");
    assert_eq!(lod.cards.len(), 101);
    assert_eq!(lod.released.as_deref(), Some("2003-06-06"));
    let src = include_str!("lod_effects.rs");
    let mut effect_cards = 0;
    for (id, _) in &lod.cards {
        let c = db.get(*id).unwrap();
        let normal = c.kind == CardKind::Monster && c.subtypes.contains(&Subtype::Normal);
        assert!(normal || !c.effects.is_empty(), "{} has no effects", c.name);
        if !normal {
            effect_cards += 1;
            let tested = src.contains(&format!("fn {}_", snake(&c.name)));
            assert!(tested, "{} has no test (fn {}_...)", c.name, snake(&c.name));
        }
    }
    assert_eq!(effect_cards, 91);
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

// ---------------------------------------------------------------- fiends

#[test]
fn yata_garasu_skips_the_opponents_draw_and_goes_back_to_the_hand() {
    let yata = id("Yata-Garasu");
    let mut d = duel(&[]);
    up(&mut d, 0, 0, yata);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Direct);
    settle(&mut d);
    assert_eq!(d.players[1].lp, 8000 - 200);
    let hand = d.players[1].hand.len();
    play_until(&mut d, |d| d.turn == 4 && d.phase == Phase::Main1 && idle(d));
    assert_eq!(d.players[1].hand.len(), hand, "no draw");
    // A Spirit: Normal Summoned, it goes back to the hand in the End Phase,
    // and it can't be Special Summoned.
    let mut d = duel(&[yata]);
    summon(&mut d, 0, vec![]);
    settle(&mut d);
    to_turn_2(&mut d);
    assert!(d.players[0].hand.contains(&yata));
    assert!(!on_field(&d, 0, yata));
    let mut d = duel(&[REBORN]);
    d.players[0].graveyard.push(yata);
    assert!(!has_activation(&d, CardRef::hand(0, 0)));
}

#[test]
fn dark_ruler_ha_des_negates_what_its_fiends_destroy() {
    let ha_des = id("Dark Ruler Ha Des");
    let troop = id("Troop Dragon");
    let mut d = duel(&[]);
    up(&mut d, 0, 0, ha_des);
    up(&mut d, 1, 0, troop);
    d.players[1].deck.push(troop);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    settle(&mut d);
    assert!(d.players[1].graveyard.contains(&troop));
    assert!(!on_field(&d, 1, troop), "Troop Dragon's effect is negated");
    // Not from the GY.
    let mut d = duel(&[REBORN]);
    d.players[0].graveyard.push(ha_des);
    assert!(!has_activation(&d, CardRef::hand(0, 0)));
}

#[test]
fn dark_balter_the_terrible_negates_a_normal_spell_for_1000() {
    let balter = id("Dark Balter the Terrible");
    let soul = id("Possessed Dark Soul");
    let wiseman = id("Frontier Wiseman");
    let mut d = duel(&[POLY, soul, wiseman]);
    d.players[0].extra = vec![balter];
    activate(&mut d, POLY, vec![CardRef::extra(0, 0), CardRef::hand(0, 1), CardRef::hand(0, 2)]);
    settle(&mut d);
    assert_eq!(card_at(&d, CardRef::monster(0, 2)), Some(balter));
    // The opponent's Pot of Greed: Balter pays 1000 to negate it.
    let mut d = duel(&[POT]);
    up(&mut d, 1, 0, balter);
    let hand = d.players[0].hand.len();
    activate(&mut d, POT, vec![]);
    play_until(&mut d, |d| d.prompt().player == 1 && has_activation(d, CardRef::monster(1, 0)));
    act(&mut d, CardRef::monster(1, 0), vec![]);
    settle(&mut d);
    assert_eq!(d.players[1].lp, 7000);
    assert_eq!(d.players[0].hand.len(), hand - 1, "Pot of Greed drew nothing");
    // What it destroys by battle has its effect negated.
    let troop = id("Troop Dragon");
    let mut d = duel(&[]);
    up(&mut d, 0, 0, balter);
    up(&mut d, 1, 0, troop);
    d.players[1].deck.push(troop);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    settle(&mut d);
    assert!(!on_field(&d, 1, troop));
}

#[test]
fn lesser_fiend_banishes_what_it_destroys_by_battle() {
    let fiend = id("Lesser Fiend");
    let mut d = duel(&[]);
    up(&mut d, 0, 0, fiend);
    up(&mut d, 1, 0, CELTIC);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    settle(&mut d);
    assert!(d.players[1].banished.contains(&CELTIC));
    assert!(!d.players[1].graveyard.contains(&CELTIC));
}

#[test]
fn possessed_dark_soul_takes_the_opponents_level_3_or_lower_monsters() {
    let soul = id("Possessed Dark Soul");
    let mut d = duel(&[]);
    up(&mut d, 0, 0, soul);
    up(&mut d, 1, 0, SILVER_FANG);
    up(&mut d, 1, 1, CELTIC);
    act(&mut d, CardRef::monster(0, 0), vec![]);
    settle(&mut d);
    assert!(d.players[0].graveyard.contains(&soul));
    assert!(on_field(&d, 0, SILVER_FANG));
    assert!(on_field(&d, 1, CELTIC), "Level 4 stays");
    // For good: still there next turn.
    to_turn_2(&mut d);
    assert!(on_field(&d, 0, SILVER_FANG));
}

#[test]
fn winged_minion_tributes_itself_to_power_up_a_fiend() {
    let minion = id("Winged Minion");
    let fiend = id("Lesser Fiend");
    let mut d = duel(&[]);
    up(&mut d, 0, 0, minion);
    up(&mut d, 1, 0, fiend);
    act(&mut d, CardRef::monster(0, 0), vec![CardRef::monster(1, 0)]);
    settle(&mut d);
    assert!(d.players[0].graveyard.contains(&minion));
    assert_eq!((d.atk(CardRef::monster(1, 0)), d.def(CardRef::monster(1, 0))), (2800, 1700));
    to_turn_2(&mut d);
    assert_eq!(d.atk(CardRef::monster(1, 0)), 2800, "for as long as it stays");
}

#[test]
fn skull_knight_2_summons_another_when_tributed_for_a_fiend() {
    let knight = id("Skull Knight #2");
    let ha_des = id("Dark Ruler Ha Des");
    let mut d = duel(&[ha_des]);
    up(&mut d, 0, 0, knight);
    d.players[0].deck.push(knight);
    summon(&mut d, 0, vec![0]);
    play_until(&mut d, |d| choosing(d) || idle(d));
    let deck = deck_ref(&d, 0, knight);
    choose(&mut d, vec![deck]);
    settle(&mut d);
    assert!(on_field(&d, 0, ha_des));
    assert!(on_field(&d, 0, knight));
    // Not for a non-Fiend.
    let mut d = duel(&[BEWD]);
    up(&mut d, 0, 0, knight);
    up(&mut d, 0, 1, CELTIC);
    d.players[0].deck.push(knight);
    summon(&mut d, 0, vec![0, 1]);
    settle(&mut d);
    assert!(!on_field(&d, 0, knight));
}

#[test]
fn ryu_kishin_clown_changes_a_monsters_position_when_summoned() {
    let clown = id("Ryu-Kishin Clown");
    let mut d = duel(&[clown]);
    up(&mut d, 1, 0, BEWD);
    summon(&mut d, 0, vec![]);
    play_until(&mut d, |d| choosing(d) || idle(d));
    choose(&mut d, vec![CardRef::monster(1, 0)]);
    settle(&mut d);
    assert_eq!(d.players[1].monsters[0].as_ref().unwrap().position, Position::FaceUpDefense);
}

#[test]
fn twin_headed_wolf_negates_flip_effects_it_destroys_with_another_fiend() {
    let wolf = id("Twin-Headed Wolf");
    let bug = id("Man-Eater Bug");
    let fiend = id("Lesser Fiend");
    let mut d = duel(&[]);
    up(&mut d, 0, 0, wolf);
    up(&mut d, 0, 1, fiend);
    down(&mut d, 1, 0, bug);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    settle(&mut d);
    assert!(d.players[1].graveyard.contains(&bug));
    assert!(on_field(&d, 0, fiend), "the flip effect is negated");
    // Alone, the flip effect goes ahead.
    let mut d = duel(&[]);
    up(&mut d, 0, 0, wolf);
    down(&mut d, 1, 0, bug);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    play_until(&mut d, |d| choosing(d) || idle(d));
    if choosing(&d) {
        choose(&mut d, vec![CardRef::monster(0, 0)]);
    }
    settle(&mut d);
    assert!(d.players[0].graveyard.contains(&wolf));
}

#[test]
fn bark_of_dark_ruler_pays_lp_to_weaken_the_opponents_monster() {
    let bark = id("Bark of Dark Ruler");
    let fiend = id("Lesser Fiend");
    let mut d = duel(&[]);
    up(&mut d, 0, 0, fiend);
    up(&mut d, 1, 0, BEWD);
    set_card(&mut d, 0, 0, bark);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    play_until(&mut d, |d| d.prompt().player == 0 && has_activation(d, CardRef::spell_trap(0, 0)));
    act(&mut d, CardRef::spell_trap(0, 0), vec![CardRef::monster(1, 0)]);
    play_until(&mut d, declaring);
    declare(&mut d, "10");
    settle(&mut d);
    assert_eq!(d.players[0].lp, 7000);
    assert!(d.players[1].banished.contains(&BEWD), "2000 ATK: Lesser Fiend wins");
}

#[test]
fn fatal_abacus_burns_owners_of_monsters_sent_to_the_gy() {
    let abacus = id("Fatal Abacus");
    let mut d = duel(&[DARK_HOLE]);
    face_up_st(&mut d, 0, 0, abacus);
    up(&mut d, 0, 0, CELTIC);
    up(&mut d, 1, 0, BEWD);
    up(&mut d, 1, 1, ELF);
    activate(&mut d, DARK_HOLE, vec![]);
    settle(&mut d);
    assert_eq!(d.players[0].lp, 7500);
    assert_eq!(d.players[1].lp, 7000);
}

#[test]
fn life_absorbing_machine_returns_half_the_lp_paid_last_turn() {
    let machine = id("Life Absorbing Machine");
    let burial = id("Premature Burial");
    let mut d = duel(&[burial]);
    face_up_st(&mut d, 0, 0, machine);
    d.players[0].graveyard.push(CELTIC);
    let g = grave_ref(&d, 0, CELTIC);
    activate(&mut d, burial, vec![g]);
    settle(&mut d);
    assert_eq!(d.players[0].lp, 7200);
    play_until(&mut d, main1_of(3));
    assert_eq!(d.players[0].lp, 7600);
}

#[test]
fn the_puppet_magic_of_dark_ruler_trades_levels_for_a_fiend_in_the_gy() {
    let puppet = id("The Puppet Magic of Dark Ruler");
    let fiend = id("Lesser Fiend");
    let wing = id("Gray Wing");
    let troop = id("Troop Dragon");
    let mut d = duel(&[puppet]);
    up(&mut d, 0, 0, wing);
    up(&mut d, 0, 1, troop);
    up(&mut d, 0, 2, CELTIC);
    d.players[0].graveyard.push(fiend);
    let g = grave_ref(&d, 0, fiend);
    activate(&mut d, puppet, vec![g, CardRef::monster(0, 0), CardRef::monster(0, 1)]);
    settle(&mut d);
    assert!(on_field(&d, 0, fiend));
    assert!(d.players[0].banished.contains(&wing) && d.players[0].banished.contains(&troop));
    assert!(on_field(&d, 0, CELTIC));
}

#[test]
fn soul_demolition_banishes_from_both_graveyards_for_500() {
    let demolition = id("Soul Demolition");
    let fiend = id("Lesser Fiend");
    let mut d = duel(&[]);
    face_up_st(&mut d, 0, 0, demolition);
    up(&mut d, 0, 0, fiend);
    d.players[0].graveyard.push(CELTIC);
    d.players[1].graveyard.push(BEWD);
    act(&mut d, CardRef::spell_trap(0, 0), vec![]);
    play_until(&mut d, |d| picking(d) || idle(d));
    pick_card(&mut d, BEWD);
    play_until(&mut d, |d| picking(d) || idle(d));
    pick_card(&mut d, CELTIC);
    settle(&mut d);
    assert_eq!(d.players[0].lp, 7500);
    assert_eq!(d.players[1].banished, vec![BEWD]);
    assert_eq!(d.players[0].banished, vec![CELTIC]);
    // Not without a Fiend.
    let mut d = duel(&[]);
    face_up_st(&mut d, 0, 0, demolition);
    d.players[0].graveyard.push(CELTIC);
    d.players[1].graveyard.push(BEWD);
    assert!(!has_activation(&d, CardRef::spell_trap(0, 0)));
}

#[test]
fn double_snare_destroys_a_monster_that_negates_traps() {
    let snare = id("Double Snare");
    let tyrant = id("Tyrant Dragon");
    let mut d = duel(&[snare]);
    up(&mut d, 1, 0, tyrant);
    up(&mut d, 1, 1, BEWD);
    assert!(has_activation(&d, CardRef::hand(0, 0)));
    activate(&mut d, snare, vec![CardRef::monster(1, 0)]);
    settle(&mut d);
    assert!(d.players[1].graveyard.contains(&tyrant));
    // Nothing to hit: can't be activated.
    let mut d = duel(&[snare]);
    up(&mut d, 1, 1, BEWD);
    assert!(!has_activation(&d, CardRef::hand(0, 0)));
}

// --------------------------------------------------------------- warriors

#[test]
fn freed_the_matchless_general_searches_instead_of_drawing() {
    let freed = id("Freed the Matchless General");
    let mut d = duel(&[]);
    up(&mut d, 0, 0, freed);
    d.players[0].deck.insert(0, CELTIC);
    // Turn 3's Draw Phase: Celtic Guardian instead of the draw.
    play_until(&mut d, |d| d.turn == 3 && (choosing(d) || d.phase == Phase::Main1));
    assert!(choosing(&d));
    let deck = deck_ref(&d, 0, CELTIC);
    let hand = d.players[0].hand.len();
    choose(&mut d, vec![deck]);
    play_until(&mut d, main1_of(3));
    assert_eq!(d.players[0].hand.len(), hand + 1, "one card: no normal draw");
    assert!(d.players[0].hand.contains(&CELTIC));
}

#[test]
fn freed_the_matchless_general_negates_spells_that_target_it() {
    let freed = id("Freed the Matchless General");
    let moon = id("Book of Moon");
    let mut d = duel(&[moon]);
    up(&mut d, 1, 0, freed);
    activate(&mut d, moon, vec![CardRef::monster(1, 0)]);
    settle(&mut d);
    assert_eq!(d.players[1].monsters[0].as_ref().unwrap().position, Position::FaceUpAttack);
    assert!(d.players[0].graveyard.contains(&moon));
}

#[test]
fn throwstone_unit_tributes_a_warrior_to_destroy_a_low_def_monster() {
    let unit = id("Throwstone Unit");
    let mut d = duel(&[]);
    up(&mut d, 0, 0, unit);
    up(&mut d, 0, 1, CELTIC);
    up(&mut d, 1, 0, SILVER_FANG);
    up(&mut d, 1, 1, ELF);
    // Elf's 2000 DEF is more than its 900 ATK.
    assert!(!d.legal_actions().iter().any(|a| matches!(a, Action::Activate { targets, .. } if targets.contains(&CardRef::monster(1, 1)))));
    act(&mut d, CardRef::monster(0, 0), vec![CardRef::monster(0, 1), CardRef::monster(1, 0)]);
    settle(&mut d);
    assert!(d.players[0].graveyard.contains(&CELTIC));
    assert!(d.players[1].graveyard.contains(&SILVER_FANG));
}

#[test]
fn marauding_captain_summons_from_the_hand_and_shields_warriors() {
    let captain = id("Marauding Captain");
    let mut d = duel(&[captain, CELTIC]);
    summon(&mut d, 0, vec![]);
    play_until(&mut d, |d| choosing(d) || idle(d));
    choose(&mut d, vec![CardRef::hand(0, 0)]);
    settle(&mut d);
    assert!(on_field(&d, 0, CELTIC));
    // The opponent can only attack the Captain.
    let mut d = duel(&[]);
    up(&mut d, 0, 0, captain);
    up(&mut d, 0, 1, CELTIC);
    opponent_battle(&mut d, BEWD);
    assert!(can_attack(&d, 0, AttackTarget::Monster(0)));
    assert!(!can_attack(&d, 0, AttackTarget::Monster(1)));
}

#[test]
fn ryu_senshi_negates_a_normal_trap_for_1000() {
    let senshi = id("Ryu Senshi");
    let grepher = id("Warrior Dai Grepher");
    let ryu = id("Spirit Ryu");
    let mut d = duel(&[POLY, grepher, ryu]);
    d.players[0].extra = vec![senshi];
    activate(&mut d, POLY, vec![CardRef::extra(0, 0), CardRef::hand(0, 1), CardRef::hand(0, 2)]);
    settle(&mut d);
    assert_eq!(card_at(&d, CardRef::monster(0, 2)), Some(senshi));
    // The opponent's Mirror Force: negated for 1000.
    let mut d = duel(&[]);
    up(&mut d, 0, 0, senshi);
    set_card(&mut d, 1, 0, MIRROR_FORCE);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Direct);
    play_until(&mut d, |d| d.prompt().player == 1 && has_activation(d, CardRef::spell_trap(1, 0)));
    act(&mut d, CardRef::spell_trap(1, 0), vec![]);
    play_until(&mut d, |d| d.prompt().player == 0 && has_activation(d, CardRef::monster(0, 0)));
    act(&mut d, CardRef::monster(0, 0), vec![]);
    settle(&mut d);
    assert_eq!(d.players[0].lp, 7000);
    assert!(on_field(&d, 0, senshi));
    assert_eq!(d.players[1].lp, 6000);
}

#[test]
fn mysterious_guard_returns_one_monster_to_the_deck_and_another_to_the_hand() {
    let guard = id("Mysterious Guard");
    let mut d = duel(&[]);
    down(&mut d, 0, 0, guard);
    up(&mut d, 0, 1, CELTIC);
    up(&mut d, 1, 0, BEWD);
    up(&mut d, 1, 1, ELF);
    flip_summon(&mut d, 0);
    play_until(&mut d, |d| choosing(d) || idle(d));
    choose(&mut d, vec![CardRef::monster(1, 0), CardRef::monster(1, 1)]);
    settle(&mut d);
    assert_eq!(d.players[1].deck.last(), Some(&BEWD), "on top of the Deck");
    assert!(d.players[1].hand.contains(&ELF));
}

#[test]
fn frontier_wiseman_negates_spells_that_target_your_warriors() {
    let wiseman = id("Frontier Wiseman");
    let moon = id("Book of Moon");
    let mut d = duel(&[moon]);
    up(&mut d, 1, 0, wiseman);
    up(&mut d, 1, 1, CELTIC);
    activate(&mut d, moon, vec![CardRef::monster(1, 1)]);
    settle(&mut d);
    assert_eq!(d.players[1].monsters[1].as_ref().unwrap().position, Position::FaceUpAttack);
    assert!(d.players[0].graveyard.contains(&moon));
    // Not a Warrior: Book of Moon resolves.
    let mut d = duel(&[moon]);
    up(&mut d, 1, 0, wiseman);
    up(&mut d, 1, 1, BEWD);
    activate(&mut d, moon, vec![CardRef::monster(1, 1)]);
    settle(&mut d);
    assert_eq!(d.players[1].monsters[1].as_ref().unwrap().position, Position::FaceDownDefense);
}

#[test]
fn exiled_force_tributes_itself_to_destroy_a_monster() {
    let force = id("Exiled Force");
    let mut d = duel(&[]);
    up(&mut d, 0, 0, force);
    up(&mut d, 1, 0, BEWD);
    act(&mut d, CardRef::monster(0, 0), vec![CardRef::monster(1, 0)]);
    settle(&mut d);
    assert!(d.players[0].graveyard.contains(&force));
    assert!(d.players[1].graveyard.contains(&BEWD));
}

#[test]
fn the_hunter_with_7_weapons_gains_1000_against_the_declared_type() {
    let hunter = id("The Hunter with 7 Weapons");
    let spear = id("Spear Dragon");
    let mut d = duel(&[hunter]);
    up(&mut d, 1, 0, spear);
    summon(&mut d, 0, vec![]);
    play_until(&mut d, |d| declaring(d) || idle(d));
    declare(&mut d, "Dragon");
    settle(&mut d);
    to_battle(&mut d);
    attack(&mut d, 2, AttackTarget::Monster(0));
    settle(&mut d);
    assert!(d.players[1].graveyard.contains(&spear), "2000 against 1900");
    assert_eq!(d.atk(CardRef::monster(0, 2)), 1000, "only in damage calculation");
}

#[test]
fn shadow_tamer_takes_a_fiend_until_the_end_phase() {
    let tamer = id("Shadow Tamer");
    let fiend = id("Lesser Fiend");
    let mut d = duel(&[]);
    down(&mut d, 0, 0, tamer);
    up(&mut d, 1, 0, fiend);
    flip_summon(&mut d, 0);
    play_until(&mut d, |d| choosing(d) || idle(d));
    choose(&mut d, vec![CardRef::monster(1, 0)]);
    settle(&mut d);
    assert!(on_field(&d, 0, fiend));
    to_turn_2(&mut d);
    assert!(on_field(&d, 1, fiend));
}

#[test]
fn dragon_manipulator_takes_a_dragon_until_the_end_phase() {
    let manipulator = id("Dragon Manipulator");
    let mut d = duel(&[]);
    down(&mut d, 0, 0, manipulator);
    up(&mut d, 1, 0, BEWD);
    flip_summon(&mut d, 0);
    play_until(&mut d, |d| choosing(d) || idle(d));
    choose(&mut d, vec![CardRef::monster(1, 0)]);
    settle(&mut d);
    assert!(on_field(&d, 0, BEWD));
    to_turn_2(&mut d);
    assert!(on_field(&d, 1, BEWD));
}

#[test]
fn the_a_forces_powers_warriors_for_each_warrior_and_spellcaster() {
    let forces = id("The A. Forces");
    let mut d = duel(&[forces]);
    up(&mut d, 0, 0, CELTIC);
    up(&mut d, 0, 1, ELF);
    up(&mut d, 0, 2, SILVER_FANG);
    activate(&mut d, forces, vec![]);
    settle(&mut d);
    assert_eq!(d.atk(CardRef::monster(0, 0)), 1400 + 400);
    assert_eq!(d.atk(CardRef::monster(0, 1)), 800, "Spellcasters count but don't gain");
}

#[test]
fn reinforcement_of_the_army_adds_a_level_4_warrior() {
    let reinforcement = id("Reinforcement of the Army");
    let mut d = duel(&[reinforcement]);
    d.players[0].deck.insert(0, CELTIC);
    let deck = deck_ref(&d, 0, CELTIC);
    activate(&mut d, reinforcement, vec![deck]);
    settle(&mut d);
    assert!(d.players[0].hand.contains(&CELTIC));
}

#[test]
fn array_of_revealing_light_stops_the_declared_type_attacking_when_summoned() {
    let array = id("Array of Revealing Light");
    let mut d = duel(&[array, CELTIC]);
    d.turn = 3;
    up(&mut d, 0, 1, id("Exiled Force"));
    activate(&mut d, array, vec![]);
    play_until(&mut d, |d| declaring(d) || idle(d));
    declare(&mut d, "Warrior");
    settle(&mut d);
    summon(&mut d, 0, vec![]);
    settle(&mut d);
    d.apply(Action::NextPhase).unwrap();
    pass_windows(&mut d);
    let zone = d.players[0].monsters.iter().position(|m| m.as_ref().is_some_and(|m| m.card == CELTIC)).unwrap();
    assert!(!can_attack(&d, zone, AttackTarget::Direct), "summoned this turn");
    assert!(can_attack(&d, 1, AttackTarget::Direct), "already there");
}

#[test]
fn the_warrior_returning_alive_adds_a_warrior_from_the_gy() {
    let returning = id("The Warrior Returning Alive");
    let mut d = duel(&[returning]);
    d.players[0].graveyard.push(CELTIC);
    let g = grave_ref(&d, 0, CELTIC);
    activate(&mut d, returning, vec![g]);
    settle(&mut d);
    assert!(d.players[0].hand.contains(&CELTIC));
}

#[test]
fn ready_for_intercepting_sets_a_warrior_or_spellcaster_face_down() {
    let ready = id("Ready for Intercepting");
    let mut d = duel(&[]);
    set_card(&mut d, 0, 0, ready);
    up(&mut d, 1, 0, CELTIC);
    up(&mut d, 1, 1, BEWD);
    assert!(!d.legal_actions().iter().any(|a| matches!(a, Action::Activate { targets, .. } if targets.contains(&CardRef::monster(1, 1)))));
    act(&mut d, CardRef::spell_trap(0, 0), vec![CardRef::monster(1, 0)]);
    settle(&mut d);
    assert_eq!(d.players[1].monsters[0].as_ref().unwrap().position, Position::FaceDownDefense);
}

#[test]
fn a_feint_plan_stops_attacks_on_face_down_monsters() {
    let feint = id("A Feint Plan");
    let mut d = duel(&[]);
    set_card(&mut d, 0, 0, feint);
    down(&mut d, 0, 0, CELTIC);
    to_turn_2(&mut d);
    up(&mut d, 1, 0, BEWD);
    d.apply(Action::NextPhase).unwrap();
    play_until(&mut d, |d| d.prompt().player == 0 && has_activation(d, CardRef::spell_trap(0, 0)));
    act(&mut d, CardRef::spell_trap(0, 0), vec![]);
    settle(&mut d);
    assert_eq!(d.phase, Phase::Battle);
    assert!(!can_attack(&d, 0, AttackTarget::Monster(0)));
    assert!(!can_attack(&d, 0, AttackTarget::Direct));
}

#[test]
fn emergency_provisions_sends_spells_and_traps_for_1000_each() {
    let provisions = id("Emergency Provisions");
    let mut d = duel(&[provisions]);
    set_card(&mut d, 0, 0, MST);
    set_card(&mut d, 0, 1, MIRROR_FORCE);
    activate(&mut d, provisions, vec![CardRef::spell_trap(0, 0), CardRef::spell_trap(0, 1)]);
    settle(&mut d);
    assert_eq!(d.players[0].lp, 10000);
    assert!(d.players[0].graveyard.contains(&MST) && d.players[0].graveyard.contains(&MIRROR_FORCE));
}

// ---------------------------------------------------------------- dragons

#[test]
fn tyrant_dragon_attacks_again_while_the_opponent_has_a_monster() {
    let tyrant = id("Tyrant Dragon");
    let mut d = duel(&[]);
    up(&mut d, 0, 0, tyrant);
    up(&mut d, 1, 0, SILVER_FANG);
    up(&mut d, 1, 1, CELTIC);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    settle(&mut d);
    assert!(can_attack(&d, 0, AttackTarget::Monster(1)));
    attack(&mut d, 0, AttackTarget::Monster(1));
    settle(&mut d);
    assert!(d.players[1].graveyard.contains(&CELTIC));
    assert!(!can_attack(&d, 0, AttackTarget::Direct), "no third attack");
}

#[test]
fn tyrant_dragon_negates_traps_that_target_it() {
    let tyrant = id("Tyrant Dragon");
    let circle = id("Spellbinding Circle");
    let mut d = duel(&[]);
    set_card(&mut d, 0, 0, circle);
    up(&mut d, 1, 0, tyrant);
    act(&mut d, CardRef::spell_trap(0, 0), vec![CardRef::monster(1, 0)]);
    settle(&mut d);
    assert!(d.players[0].graveyard.contains(&circle), "negated and destroyed");
    assert!(d.players[1].monsters[0].as_ref().unwrap().equipped_to.is_none());
}

#[test]
fn spear_dragon_pierces_then_turns_to_defense() {
    let spear = id("Spear Dragon");
    let mut d = duel(&[]);
    up(&mut d, 0, 0, spear);
    place(&mut d, 1, 0, SILVER_FANG, Position::FaceUpDefense);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    settle(&mut d);
    assert_eq!(d.players[1].lp, 8000 - (1900 - 800));
    assert_eq!(d.players[0].monsters[0].as_ref().unwrap().position, Position::FaceUpDefense);
}

#[test]
fn spirit_ryu_discards_a_dragon_to_gain_1000_in_battle() {
    let ryu = id("Spirit Ryu");
    let mut d = duel(&[BEWD]);
    up(&mut d, 0, 0, ryu);
    up(&mut d, 1, 0, CELTIC);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    play_until(&mut d, |d| d.prompt().player == 0 && has_activation(d, CardRef::monster(0, 0)));
    act(&mut d, CardRef::monster(0, 0), vec![CardRef::hand(0, 0)]);
    settle(&mut d);
    assert!(d.players[0].graveyard.contains(&BEWD));
    assert!(d.players[1].graveyard.contains(&CELTIC), "2000 against 1400");
}

#[test]
fn fiend_skull_dragon_negates_flip_effects() {
    let skull = id("Fiend Skull Dragon");
    let cave = id("Cave Dragon");
    let fiend = id("Lesser Fiend");
    let bug = id("Man-Eater Bug");
    let mut d = duel(&[POLY, cave, fiend]);
    d.players[0].extra = vec![skull];
    activate(&mut d, POLY, vec![CardRef::extra(0, 0), CardRef::hand(0, 1), CardRef::hand(0, 2)]);
    settle(&mut d);
    assert_eq!(card_at(&d, CardRef::monster(0, 2)), Some(skull));
    let mut d = duel(&[]);
    up(&mut d, 0, 0, skull);
    down(&mut d, 1, 0, bug);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    settle(&mut d);
    assert!(on_field(&d, 0, skull), "Man-Eater Bug's flip effect is negated");
    // A Trap that targets it is negated, but not destroyed (its script
    // only calls NegateEffect).
    let circle = id("Spellbinding Circle");
    let mut d = duel(&[]);
    set_card(&mut d, 0, 0, circle);
    up(&mut d, 1, 0, skull);
    let mut ev = act(&mut d, CardRef::spell_trap(0, 0), vec![CardRef::monster(1, 0)]);
    ev.extend(settle(&mut d));
    assert!(ev.iter().any(|e| matches!(e, Event::Negated { card, .. } if *card == circle)));
    assert!(!ev.iter().any(|e| matches!(e, Event::Destroyed { card, .. } if *card == circle)));
    // A Continuous Trap stays, with no effect.
    assert_eq!(card_at(&d, CardRef::spell_trap(0, 0)), Some(circle));
}

#[test]
fn cave_dragon_needs_an_empty_field_to_summon_and_a_dragon_to_attack() {
    let cave = id("Cave Dragon");
    let mut d = duel(&[cave]);
    up(&mut d, 0, 0, CELTIC);
    assert!(!d.legal_actions().iter().any(|a| matches!(a, Action::NormalSummon { .. })));
    d.players[0].monsters[0] = None;
    assert!(d.legal_actions().iter().any(|a| matches!(a, Action::NormalSummon { .. })));
    let mut d = duel(&[]);
    up(&mut d, 0, 0, cave);
    to_battle(&mut d);
    assert!(!can_attack(&d, 0, AttackTarget::Direct));
    let mut d = duel(&[]);
    up(&mut d, 0, 0, cave);
    up(&mut d, 0, 1, BEWD);
    to_battle(&mut d);
    assert!(can_attack(&d, 0, AttackTarget::Direct));
}

#[test]
fn gray_wing_discards_to_attack_twice() {
    let wing = id("Gray Wing");
    let mut d = duel(&[POT]);
    d.turn = 3;
    up(&mut d, 0, 0, wing);
    act(&mut d, CardRef::monster(0, 0), vec![CardRef::hand(0, 0)]);
    settle(&mut d);
    assert!(d.players[0].graveyard.contains(&POT));
    d.apply(Action::NextPhase).unwrap();
    pass_windows(&mut d);
    attack(&mut d, 0, AttackTarget::Direct);
    settle(&mut d);
    attack(&mut d, 0, AttackTarget::Direct);
    settle(&mut d);
    assert_eq!(d.players[1].lp, 8000 - 2600);
    assert!(!can_attack(&d, 0, AttackTarget::Direct), "twice, not three times");
}

#[test]
fn troop_dragon_summons_another_when_destroyed_by_battle() {
    let troop = id("Troop Dragon");
    let mut d = duel(&[]);
    up(&mut d, 0, 0, BEWD);
    up(&mut d, 1, 0, troop);
    d.players[1].deck.push(troop);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    play_until(&mut d, |d| choosing(d) || idle(d));
    let deck = deck_ref(&d, 1, troop);
    choose(&mut d, vec![deck]);
    settle(&mut d);
    assert!(on_field(&d, 1, troop));
}

#[test]
fn the_dragons_bead_discards_to_negate_a_trap_targeting_a_dragon() {
    let bead = id("The Dragon's Bead");
    let circle = id("Spellbinding Circle");
    let mut d = duel(&[]);
    set_card(&mut d, 0, 0, circle);
    up(&mut d, 1, 0, BEWD);
    face_up_st(&mut d, 1, 0, bead);
    d.players[1].hand = vec![POT];
    act(&mut d, CardRef::spell_trap(0, 0), vec![CardRef::monster(1, 0)]);
    play_until(&mut d, |d| d.prompt().player == 1 && has_activation(d, CardRef::spell_trap(1, 0)));
    act(&mut d, CardRef::spell_trap(1, 0), vec![CardRef::hand(1, 0)]);
    settle(&mut d);
    assert!(d.players[1].graveyard.contains(&POT));
    assert!(d.players[0].graveyard.contains(&circle), "negated");
}

#[test]
fn a_wingbeat_of_giant_dragon_bounces_a_dragon_to_destroy_spells_and_traps() {
    let wingbeat = id("A Wingbeat of Giant Dragon");
    let mut d = duel(&[wingbeat]);
    up(&mut d, 0, 0, BEWD);
    set_card(&mut d, 0, 0, MST);
    set_card(&mut d, 1, 0, MIRROR_FORCE);
    activate(&mut d, wingbeat, vec![CardRef::monster(0, 0)]);
    settle(&mut d);
    assert!(d.players[0].hand.contains(&BEWD));
    assert!(d.players[0].graveyard.contains(&MST));
    assert!(d.players[1].graveyard.contains(&MIRROR_FORCE));
}

#[test]
fn dragons_gunfire_burns_800_or_destroys_a_low_def_monster() {
    let gunfire = id("Dragon's Gunfire");
    let mut d = duel(&[gunfire]);
    up(&mut d, 0, 0, BEWD);
    activate(&mut d, gunfire, vec![]);
    play_until(&mut d, |d| declaring(d) || idle(d));
    declare(&mut d, "Inflict 800 damage to your opponent");
    settle(&mut d);
    assert_eq!(d.players[1].lp, 7200);
    let mut d = duel(&[gunfire]);
    up(&mut d, 0, 0, BEWD);
    up(&mut d, 1, 0, SILVER_FANG);
    activate(&mut d, gunfire, vec![]);
    play_until(&mut d, |d| declaring(d) || idle(d));
    declare(&mut d, "Destroy a face-up monster with 800 or less DEF");
    play_until(&mut d, |d| picking(d) || idle(d));
    pick_card(&mut d, SILVER_FANG);
    settle(&mut d);
    assert!(d.players[1].graveyard.contains(&SILVER_FANG));
    // Without a Dragon: no.
    let d = duel(&[gunfire]);
    assert!(!has_activation(&d, CardRef::hand(0, 0)));
}

#[test]
fn stamping_destruction_destroys_a_spell_or_trap_and_burns_500() {
    let stamping = id("Stamping Destruction");
    let mut d = duel(&[stamping]);
    up(&mut d, 0, 0, BEWD);
    set_card(&mut d, 1, 0, MIRROR_FORCE);
    activate(&mut d, stamping, vec![CardRef::spell_trap(1, 0)]);
    settle(&mut d);
    assert!(d.players[1].graveyard.contains(&MIRROR_FORCE));
    assert_eq!(d.players[1].lp, 7500);
}

#[test]
fn super_rejuvenation_draws_for_each_dragon_discarded_or_tributed() {
    let rejuvenation = id("Super Rejuvenation");
    let wing = id("Gray Wing");
    let mut d = duel(&[BEWD, rejuvenation]);
    d.turn = 3;
    up(&mut d, 0, 0, wing);
    act(&mut d, CardRef::monster(0, 0), vec![CardRef::hand(0, 0)]);
    settle(&mut d);
    assert!(!has_activation(&d, CardRef::hand(0, 0)), "only in the End Phase");
    d.apply(Action::ToEndPhase).unwrap();
    play_until(&mut d, |d| d.prompt().player == 0 && has_activation(d, CardRef::hand(0, 0)));
    let hand = d.players[0].hand.len();
    act(&mut d, CardRef::hand(0, 0), vec![]);
    settle(&mut d);
    assert_eq!(d.players[0].hand.len(), hand - 1 + 1, "drew 1 for Blue-Eyes");
}

#[test]
fn dragons_rage_gives_dragons_piercing_damage() {
    let rage = id("Dragon's Rage");
    let mut d = duel(&[]);
    face_up_st(&mut d, 0, 0, rage);
    up(&mut d, 0, 0, BEWD);
    place(&mut d, 1, 0, SILVER_FANG, Position::FaceUpDefense);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    settle(&mut d);
    assert_eq!(d.players[1].lp, 8000 - 2200);
}

#[test]
fn burst_breath_tributes_a_dragon_to_destroy_monsters_with_less_def() {
    let breath = id("Burst Breath");
    let tyrant = id("Tyrant Dragon");
    let mut d = duel(&[]);
    set_card(&mut d, 0, 0, breath);
    up(&mut d, 0, 0, BEWD);
    up(&mut d, 1, 0, CELTIC);
    up(&mut d, 1, 1, ELF);
    up(&mut d, 1, 2, tyrant);
    act(&mut d, CardRef::spell_trap(0, 0), vec![CardRef::monster(0, 0)]);
    settle(&mut d);
    assert!(d.players[0].graveyard.contains(&BEWD));
    assert!(d.players[1].graveyard.contains(&CELTIC) && d.players[1].graveyard.contains(&ELF));
    assert!(d.players[1].graveyard.contains(&tyrant), "2500 DEF, not more than 3000");
}

// ------------------------------------------------------------ the rest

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

#[test]
fn fiber_jar_resets_both_players_to_5_cards() {
    let jar = id("Fiber Jar");
    let mut d = duel(&[POT]);
    down(&mut d, 0, 0, jar);
    up(&mut d, 0, 1, CELTIC);
    up(&mut d, 1, 0, BEWD);
    d.players[0].graveyard.push(ELF);
    flip_summon(&mut d, 0);
    settle(&mut d);
    for p in 0..2 {
        assert_eq!(d.players[p].hand.len(), 5);
        assert!(d.players[p].monsters.iter().all(Option::is_none));
        assert!(d.players[p].graveyard.is_empty());
    }
    assert!(d.players[0].deck.contains(&jar) && d.players[0].deck.contains(&ELF) || d.players[0].hand.contains(&ELF));
}

#[test]
fn serpentine_princess_summons_from_the_deck_when_returned_there() {
    let princess = id("Serpentine Princess");
    let guard = id("Mysterious Guard");
    let mut d = duel(&[]);
    down(&mut d, 0, 0, guard);
    up(&mut d, 1, 0, princess);
    up(&mut d, 1, 1, ELF);
    flip_summon(&mut d, 0);
    play_until(&mut d, |d| choosing(d) || idle(d));
    choose(&mut d, vec![CardRef::monster(1, 0), CardRef::monster(1, 1)]);
    play_until(&mut d, |d| (choosing(d) && d.prompt().player == 1) || idle(d));
    assert!(choosing(&d), "Serpentine Princess's trigger");
    let deck = deck_ref(&d, 1, SILVER_FANG);
    choose(&mut d, vec![deck]);
    settle(&mut d);
    assert!(on_field(&d, 1, SILVER_FANG));
}

#[test]
fn patrician_of_darkness_chooses_what_the_opponent_attacks() {
    let patrician = id("Patrician of Darkness");
    let mut d = duel(&[]);
    up(&mut d, 0, 0, patrician);
    up(&mut d, 0, 1, ELF);
    opponent_battle(&mut d, BEWD);
    // The opponent declares an attack on a monster; player 0 chooses which.
    attack(&mut d, 0, AttackTarget::Monster(0));
    assert_eq!(d.prompt(), Prompt { player: 0, kind: PromptKind::AttackTarget { attacker: 0 } });
    let mut options = d.legal_actions();
    options.sort_by_key(|a| format!("{a:?}"));
    assert_eq!(
        options,
        vec![
            Action::Attack { attacker: 0, target: AttackTarget::Monster(0) },
            Action::Attack { attacker: 0, target: AttackTarget::Monster(1) },
        ]
    );
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Monster(1) }).unwrap();
    settle(&mut d);
    assert!(d.players[0].graveyard.contains(&ELF));
    assert!(on_field(&d, 0, patrician));
    // A direct attack is still the attacking player's call.
    let inaba = id("Inaba White Rabbit");
    let mut d = duel(&[]);
    up(&mut d, 0, 0, patrician);
    up(&mut d, 0, 1, ELF);
    opponent_battle(&mut d, inaba);
    attack(&mut d, 0, AttackTarget::Direct);
    assert_ne!(d.prompt().kind, PromptKind::AttackTarget { attacker: 0 });
    settle(&mut d);
    assert_eq!(d.players[0].lp, 8000 - 700);
}

#[test]
fn thunder_nyan_nyan_is_destroyed_beside_a_non_light_monster() {
    let nyan = id("Thunder Nyan Nyan");
    let mut d = duel(&[CELTIC]);
    up(&mut d, 0, 0, nyan);
    up(&mut d, 0, 1, ELF);
    summon(&mut d, 0, vec![]);
    settle(&mut d);
    assert!(d.players[0].graveyard.contains(&nyan));
}

#[test]
fn gradius_option_copies_gradius() {
    let option = id("Gradius' Option");
    let gradius = id("Gradius");
    let mut d = duel(&[option]);
    assert!(!d.legal_actions().iter().any(|a| matches!(a, Action::NormalSummon { .. })), "can't be Normal Summoned");
    up(&mut d, 0, 0, gradius);
    act(&mut d, CardRef::hand(0, 0), vec![CardRef::monster(0, 0)]);
    settle(&mut d);
    let z = d.players[0].monsters.iter().position(|m| m.as_ref().is_some_and(|m| m.card == option)).unwrap();
    assert_eq!((d.atk(CardRef::monster(0, z)), d.def(CardRef::monster(0, z))), (1200, 800));
}

#[test]
fn woodland_sprite_sends_an_equip_to_burn_500() {
    let sprite = id("Woodland Sprite");
    let axe = id("Axe of Despair");
    let mut d = duel(&[axe]);
    up(&mut d, 0, 0, sprite);
    activate(&mut d, axe, vec![CardRef::monster(0, 0)]);
    settle(&mut d);
    act(&mut d, CardRef::monster(0, 0), vec![CardRef::spell_trap(0, 2)]);
    settle(&mut d);
    assert!(d.players[0].graveyard.contains(&axe));
    assert_eq!(d.players[1].lp, 7500);
}

#[test]
fn airknight_parshath_pierces_and_draws() {
    let parshath = id("Airknight Parshath");
    let mut d = duel(&[]);
    up(&mut d, 0, 0, parshath);
    place(&mut d, 1, 0, SILVER_FANG, Position::FaceUpDefense);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    settle(&mut d);
    assert_eq!(d.players[1].lp, 8000 - (1900 - 800));
    assert_eq!(d.players[0].hand.len(), 1);
}

#[test]
fn twin_headed_behemoth_comes_back_once_weaker() {
    let behemoth = id("Twin-Headed Behemoth");
    let mut d = duel(&[]);
    up(&mut d, 0, 0, behemoth);
    up(&mut d, 1, 0, BEWD);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    settle(&mut d);
    assert!(d.players[0].graveyard.contains(&behemoth));
    d.apply(Action::NextPhase).unwrap();
    d.apply(Action::NextPhase).unwrap();
    accept(&mut d, behemoth);
    settle(&mut d);
    let z = d.players[0].monsters.iter().position(|m| m.as_ref().is_some_and(|m| m.card == behemoth)).unwrap();
    assert_eq!((d.atk(CardRef::monster(0, z)), d.def(CardRef::monster(0, z))), (1000, 1000));
}

#[test]
fn maharaghi_lets_you_put_your_next_draw_on_the_bottom() {
    let maharaghi = id("Maharaghi");
    let mut d = duel(&[maharaghi]);
    d.players[0].deck.push(BEWD);
    summon(&mut d, 0, vec![]);
    settle(&mut d);
    to_turn_2(&mut d);
    assert!(d.players[0].hand.contains(&maharaghi), "a Spirit");
    play_until(&mut d, |d| (d.turn == 3 && choosing(d)) || main1_of(3)(d));
    assert!(choosing(&d));
    let top = CardRef::new(0, Location::Deck, d.players[0].deck.len() - 1);
    assert_eq!(d.card_at(top), Some(BEWD));
    choose(&mut d, vec![top]);
    play_until(&mut d, main1_of(3));
    assert_eq!(d.players[0].deck[0], BEWD);
    assert!(!d.players[0].hand.contains(&BEWD));
}

#[test]
fn inaba_white_rabbit_attacks_directly() {
    let rabbit = id("Inaba White Rabbit");
    let mut d = duel(&[]);
    up(&mut d, 0, 0, rabbit);
    up(&mut d, 1, 0, CELTIC);
    to_battle(&mut d);
    assert!(can_attack(&d, 0, AttackTarget::Direct));
}

#[test]
fn susa_soldier_deals_half_battle_damage() {
    let susa = id("Susa Soldier");
    let mut d = duel(&[]);
    up(&mut d, 0, 0, susa);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Direct);
    settle(&mut d);
    assert_eq!(d.players[1].lp, 8000 - 1000);
}

#[test]
fn yamata_dragon_draws_up_to_5() {
    let yamata = id("Yamata Dragon");
    let mut d = duel(&[POT]);
    up(&mut d, 0, 0, yamata);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Direct);
    settle(&mut d);
    assert_eq!(d.players[0].hand.len(), 5);
}

#[test]
fn great_long_nose_skips_the_opponents_next_battle_phase() {
    let nose = id("Great Long Nose");
    let mut d = duel(&[]);
    up(&mut d, 0, 0, nose);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Direct);
    settle(&mut d);
    play_until(&mut d, main1_of(4));
    up(&mut d, 1, 0, BEWD);
    d.apply(Action::NextPhase).unwrap();
    assert_ne!(d.phase, Phase::Battle);
}

#[test]
fn otohime_changes_an_opponents_monsters_position_when_summoned() {
    let otohime = id("Otohime");
    let mut d = duel(&[otohime]);
    up(&mut d, 1, 0, BEWD);
    summon(&mut d, 0, vec![]);
    play_until(&mut d, |d| choosing(d) || idle(d));
    choose(&mut d, vec![CardRef::monster(1, 0)]);
    settle(&mut d);
    assert_eq!(d.players[1].monsters[0].as_ref().unwrap().position, Position::FaceUpDefense);
}

#[test]
fn hino_kagu_tsuchi_discards_the_opponents_hand_after_their_draw() {
    let hino = id("Hino-Kagu-Tsuchi");
    let mut d = duel(&[]);
    up(&mut d, 0, 0, hino);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Direct);
    settle(&mut d);
    play_until(&mut d, main1_of(4));
    assert!(d.players[1].hand.is_empty());
}

#[test]
fn asura_priest_attacks_every_monster() {
    let priest = id("Asura Priest");
    let mut d = duel(&[]);
    up(&mut d, 0, 0, priest);
    up(&mut d, 1, 0, SILVER_FANG);
    up(&mut d, 1, 1, ELF);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    settle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(1));
    settle(&mut d);
    assert!(d.players[1].graveyard.contains(&SILVER_FANG) && d.players[1].graveyard.contains(&ELF));
}

#[test]
fn fushi_no_tori_recovers_the_battle_damage_it_deals() {
    let tori = id("Fushi No Tori");
    let mut d = duel(&[]);
    d.players[0].lp = 5000;
    up(&mut d, 0, 0, tori);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Direct);
    settle(&mut d);
    assert_eq!(d.players[0].lp, 5000 + 1200);
}

#[test]
fn super_robolady_gains_1000_attacking_directly_and_swaps_with_roboyarou() {
    let lady = id("Super Robolady");
    let yarou = id("Super Roboyarou");
    let mut d = duel(&[]);
    up(&mut d, 0, 0, lady);
    d.players[0].extra = vec![yarou];
    let atk = d.atk(CardRef::monster(0, 0));
    act(&mut d, CardRef::monster(0, 0), vec![]);
    play_until(&mut d, |d| picking(d) || idle(d));
    pick_card(&mut d, yarou);
    settle(&mut d);
    assert!(on_field(&d, 0, yarou));
    assert_eq!(d.players[0].extra, vec![lady]);
    let mut d = duel(&[]);
    up(&mut d, 0, 0, lady);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Direct);
    settle(&mut d);
    assert_eq!(d.players[1].lp, 8000 - atk - 1000);
}

#[test]
fn super_roboyarou_gains_1000_battling_a_monster() {
    let yarou = id("Super Roboyarou");
    let fiend = id("Lesser Fiend");
    let mut d = duel(&[]);
    up(&mut d, 0, 0, yarou);
    up(&mut d, 1, 0, fiend);
    let atk = d.atk(CardRef::monster(0, 0));
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    settle(&mut d);
    assert!(d.players[1].banished.contains(&fiend) || d.players[1].graveyard.contains(&fiend));
    assert_eq!(d.players[1].lp, 8000 - (atk + 1000 - 2100));
}

#[test]
fn fengsheng_mirror_discards_a_spirit_from_the_opponents_hand() {
    let mirror = id("Fengsheng Mirror");
    let yata = id("Yata-Garasu");
    let mut d = duel(&[mirror]);
    d.players[1].hand = vec![CELTIC, yata];
    activate(&mut d, mirror, vec![]);
    play_until(&mut d, |d| picking(d) || idle(d));
    pick_card(&mut d, yata);
    settle(&mut d);
    assert_eq!(d.players[1].hand, vec![CELTIC]);
    assert!(d.players[1].graveyard.contains(&yata));
}

#[test]
fn spring_of_rebirth_gives_500_when_a_monster_returns_to_the_hand() {
    let spring = id("Spring of Rebirth");
    let guard = id("Mysterious Guard");
    let mut d = duel(&[]);
    face_up_st(&mut d, 0, 1, spring);
    down(&mut d, 0, 0, guard);
    up(&mut d, 0, 1, CELTIC); // for Mysterious Guard's second return
    up(&mut d, 1, 0, BEWD);
    up(&mut d, 1, 1, ELF);
    flip_summon(&mut d, 0);
    play_until(&mut d, |d| choosing(d) || idle(d));
    choose(&mut d, vec![CardRef::monster(1, 0), CardRef::monster(1, 1)]);
    settle(&mut d);
    assert!(d.players[1].hand.contains(&ELF));
    assert_eq!(d.players[0].lp, 8500, "either player's monster counts");
}

#[test]
fn heart_of_clear_water_protects_a_weak_monster() {
    let heart = id("Heart of Clear Water");
    let mut d = duel(&[heart]);
    up(&mut d, 0, 0, BEWD);
    up(&mut d, 1, 0, SILVER_FANG);
    activate(&mut d, heart, vec![CardRef::monster(1, 0)]);
    settle(&mut d);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    settle(&mut d);
    assert!(on_field(&d, 1, SILVER_FANG), "not destroyed by battle");
    assert_eq!(d.players[1].lp, 8000 - 1800);
    // Over 1300 ATK, it is destroyed.
    let axe = id("Axe of Despair");
    let mut d = duel(&[heart, axe]);
    up(&mut d, 0, 0, SILVER_FANG);
    activate(&mut d, heart, vec![CardRef::monster(0, 0)]);
    settle(&mut d);
    activate(&mut d, axe, vec![CardRef::monster(0, 0)]);
    settle(&mut d);
    assert!(d.players[0].graveyard.contains(&heart));
}

#[test]
fn a_legendary_ocean_is_umi_and_lowers_water_levels() {
    let ocean = id("A Legendary Ocean");
    let fisherman = id("The Legendary Fisherman");
    let misairuzame = id("Misairuzame"); // WATER L5 1400/1600
    let mut d = duel(&[ocean, misairuzame]);
    activate(&mut d, ocean, vec![]);
    settle(&mut d);
    assert_eq!(d.level_of(CardRef::hand(0, 0)), 4);
    summon(&mut d, 0, vec![]);
    settle(&mut d);
    assert_eq!(d.atk(CardRef::monster(0, 2)), 1400 + 200, "summoned without a Tribute");
    // The Legendary Fisherman with Umi can't be attacked.
    let mut d = duel(&[]);
    field_spell(&mut d, 1, ocean);
    up(&mut d, 0, 0, BEWD);
    up(&mut d, 1, 0, fisherman);
    to_battle(&mut d);
    assert!(!can_attack(&d, 0, AttackTarget::Monster(0)));
}

#[test]
fn fusion_sword_murasame_blade_powers_a_warrior_and_survives_effects() {
    let blade = id("Fusion Sword Murasame Blade");
    let mut d = duel(&[blade, MST]);
    up(&mut d, 0, 0, CELTIC);
    activate(&mut d, blade, vec![CardRef::monster(0, 0)]);
    settle(&mut d);
    assert_eq!(d.atk(CardRef::monster(0, 0)), 2200);
    activate(&mut d, MST, vec![CardRef::spell_trap(0, 2)]);
    settle(&mut d);
    assert_eq!(card_at(&d, CardRef::spell_trap(0, 2)), Some(blade));
}

#[test]
fn smoke_grenade_of_the_thief_discards_from_the_opponents_hand_when_destroyed() {
    let grenade = id("Smoke Grenade of the Thief");
    let mut d = duel(&[grenade, MST]);
    up(&mut d, 0, 0, CELTIC);
    d.players[1].hand = vec![BEWD, ELF];
    activate(&mut d, grenade, vec![CardRef::monster(0, 0)]);
    settle(&mut d);
    activate(&mut d, MST, vec![CardRef::spell_trap(0, 2)]);
    play_until(&mut d, |d| picking(d) || idle(d));
    pick_card(&mut d, BEWD);
    settle(&mut d);
    assert_eq!(d.players[1].hand, vec![ELF]);
}

#[test]
fn creature_swap_trades_monsters() {
    let swap = id("Creature Swap");
    let mut d = duel(&[swap]);
    up(&mut d, 0, 0, CELTIC);
    up(&mut d, 1, 0, BEWD);
    activate(&mut d, swap, vec![]);
    play_until(&mut d, |d| picking(d) || idle(d));
    pick_card(&mut d, CELTIC);
    play_until(&mut d, |d| picking(d) || idle(d));
    pick_card(&mut d, BEWD);
    settle(&mut d);
    assert!(on_field(&d, 0, BEWD) && on_field(&d, 1, CELTIC));
}

#[test]
fn spiritual_energy_settle_machine_keeps_spirits_on_the_field() {
    let machine = id("Spiritual Energy Settle Machine");
    let yata = id("Yata-Garasu");
    let mut d = duel(&[yata, POT]);
    d.turn = 3;
    face_up_st(&mut d, 0, 0, machine);
    summon(&mut d, 0, vec![]);
    settle(&mut d);
    d.apply(Action::ToEndPhase).unwrap();
    play_until(&mut d, |d| choosing(d) || d.turn == 2);
    assert!(choosing(&d), "pay for the Machine");
    choose(&mut d, vec![CardRef::hand(0, 0)]);
    play_until(&mut d, main1_of(4));
    assert!(on_field(&d, 0, yata));
    assert!(d.players[0].graveyard.contains(&POT));
    assert_eq!(card_at(&d, CardRef::spell_trap(0, 0)), Some(machine));
}

#[test]
fn second_coin_toss_tosses_a_lost_coin_again() {
    let toss = id("Second Coin Toss");
    let comedian = id("Fiend Comedian");
    let mut redone = false;
    for seed in 0..16 {
        let mut d = duel_seeded(&[], seed);
        set_card(&mut d, 0, 0, comedian);
        face_up_st(&mut d, 0, 1, toss);
        d.players[1].graveyard.push(BEWD);
        let mut ev = act(&mut d, CardRef::spell_trap(0, 0), vec![]);
        ev.extend(play_until(&mut d, |d| matches!(d.prompt().kind, PromptKind::CallCoin { .. }) || idle(d)));
        if matches!(d.prompt().kind, PromptKind::CallCoin { .. }) {
            ev.extend(d.apply(Action::CallCoin { heads: true }).unwrap());
        }
        ev.extend(settle(&mut d));
        let tosses: Vec<&Vec<bool>> = ev
            .iter()
            .filter_map(|e| match e {
                Event::CoinToss { results, .. } => Some(results),
                _ => None,
            })
            .collect();
        assert!(!tosses.is_empty());
        if !tosses[0][0] {
            assert_eq!(tosses.len(), 2, "tossed again");
            redone = true;
        } else {
            assert_eq!(tosses.len(), 1);
        }
    }
    assert!(redone);
}

#[test]
fn convulsion_of_nature_turns_the_decks_upside_down() {
    let convulsion = id("Convulsion of Nature");
    let mut d = duel(&[convulsion, MST]);
    d.players[0].deck.insert(0, BEWD);
    activate(&mut d, convulsion, vec![]);
    settle(&mut d);
    assert_eq!(d.players[0].deck.last(), Some(&BEWD));
    activate(&mut d, MST, vec![CardRef::spell_trap(0, 2)]);
    settle(&mut d);
    assert_eq!(d.players[0].deck[0], BEWD, "back again once it leaves");
}

#[test]
fn the_secret_of_the_bandit_discards_at_random_on_battle_damage() {
    let bandit = id("The Secret of the Bandit");
    let mut d = duel(&[bandit]);
    d.turn = 3;
    up(&mut d, 0, 0, CELTIC);
    let hand = d.players[1].hand.len();
    activate(&mut d, bandit, vec![CardRef::monster(0, 0)]);
    settle(&mut d);
    d.apply(Action::NextPhase).unwrap();
    pass_windows(&mut d);
    attack(&mut d, 0, AttackTarget::Direct);
    settle(&mut d);
    assert_eq!(d.players[1].hand.len(), hand - 1);
}

#[test]
fn after_the_struggle_destroys_every_monster_that_battled() {
    let struggle = id("After the Struggle");
    let mut d = duel(&[struggle]);
    d.turn = 3;
    up(&mut d, 0, 0, SILVER_FANG);
    up(&mut d, 0, 1, CELTIC);
    place(&mut d, 1, 0, ELF, Position::FaceUpDefense);
    activate(&mut d, struggle, vec![]);
    settle(&mut d);
    d.apply(Action::NextPhase).unwrap();
    pass_windows(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    settle(&mut d);
    play_until(&mut d, |d| d.phase == Phase::Main2 && idle(d));
    assert!(d.players[0].graveyard.contains(&SILVER_FANG));
    assert!(d.players[1].graveyard.contains(&ELF));
    assert!(on_field(&d, 0, CELTIC));
}

#[test]
fn magic_reflector_shields_a_spell_from_destruction_once() {
    let reflector = id("Magic Reflector");
    let spring = id("Spring of Rebirth");
    let mut d = duel(&[reflector, MST]);
    face_up_st(&mut d, 0, 1, spring);
    activate(&mut d, reflector, vec![CardRef::spell_trap(0, 1)]);
    settle(&mut d);
    activate(&mut d, MST, vec![CardRef::spell_trap(0, 1)]);
    settle(&mut d);
    assert_eq!(card_at(&d, CardRef::spell_trap(0, 1)), Some(spring));
}

#[test]
fn blast_with_chain_powers_up_and_destroys_a_card_when_destroyed() {
    let chain = id("Blast with Chain");
    let mut d = duel(&[MST]);
    set_card(&mut d, 0, 0, chain);
    up(&mut d, 0, 0, CELTIC);
    set_card(&mut d, 1, 0, MIRROR_FORCE);
    act(&mut d, CardRef::spell_trap(0, 0), vec![CardRef::monster(0, 0)]);
    settle(&mut d);
    assert_eq!(d.atk(CardRef::monster(0, 0)), 1900);
    activate(&mut d, MST, vec![CardRef::spell_trap(0, 0)]);
    play_until(&mut d, |d| choosing(d) || idle(d));
    choose(&mut d, vec![CardRef::spell_trap(1, 0)]);
    settle(&mut d);
    assert!(d.players[1].graveyard.contains(&MIRROR_FORCE));
}

#[test]
fn disappear_banishes_a_card_from_the_opponents_gy() {
    let disappear = id("Disappear");
    let mut d = duel(&[]);
    set_card(&mut d, 0, 0, disappear);
    d.players[1].graveyard.push(BEWD);
    let g = grave_ref(&d, 1, BEWD);
    act(&mut d, CardRef::spell_trap(0, 0), vec![g]);
    settle(&mut d);
    assert_eq!(d.players[1].banished, vec![BEWD]);
}

#[test]
fn bubble_crash_cuts_a_player_down_to_5_cards() {
    let crash = id("Bubble Crash");
    let mut d = duel(&[]);
    set_card(&mut d, 0, 0, crash);
    d.players[1].hand = vec![SILVER_FANG; 5];
    up(&mut d, 1, 0, BEWD);
    act(&mut d, CardRef::spell_trap(0, 0), vec![]);
    play_until(&mut d, |d| picking(d) || idle(d));
    pick_card(&mut d, BEWD);
    settle(&mut d);
    assert!(d.players[1].graveyard.contains(&BEWD));
    assert_eq!(d.players[1].hand.len(), 5);
}

#[test]
fn royal_oppression_negates_special_summons_for_800() {
    let oppression = id("Royal Oppression");
    let mut d = duel(&[REBORN]);
    face_up_st(&mut d, 1, 0, oppression);
    d.players[0].graveyard.push(BEWD);
    let g = grave_ref(&d, 0, BEWD);
    activate(&mut d, REBORN, vec![g]);
    play_until(&mut d, |d| d.prompt().player == 1 && has_activation(d, CardRef::spell_trap(1, 0)));
    act(&mut d, CardRef::spell_trap(1, 0), vec![]);
    settle(&mut d);
    assert_eq!(d.players[1].lp, 7200);
    assert!(!on_field(&d, 0, BEWD));
}

#[test]
fn bottomless_trap_hole_banishes_a_summoned_monster_with_1500_or_more_atk() {
    let hole = id("Bottomless Trap Hole");
    let spear = id("Spear Dragon");
    let mut d = duel(&[spear]);
    set_card(&mut d, 1, 0, hole);
    summon(&mut d, 0, vec![]);
    play_until(&mut d, |d| d.prompt().player == 1 && has_activation(d, CardRef::spell_trap(1, 0)));
    act(&mut d, CardRef::spell_trap(1, 0), vec![]);
    settle(&mut d);
    assert_eq!(d.players[0].banished, vec![spear]);
    // Not for a weaker one.
    let mut d = duel(&[SILVER_FANG]);
    set_card(&mut d, 1, 0, hole);
    summon(&mut d, 0, vec![]);
    let windows = play_until(&mut d, |d| (d.prompt().player == 1 && has_activation(d, CardRef::spell_trap(1, 0))) || idle(d));
    let _ = windows;
    assert!(idle(&d));
}

#[test]
fn bad_reaction_to_simochi_turns_the_opponents_recovery_into_damage() {
    let simochi = id("Bad Reaction to Simochi");
    let dian = id("Dian Keto the Cure Master");
    let mut d = duel(&[]);
    face_up_st(&mut d, 0, 0, simochi);
    to_turn_2(&mut d);
    d.players[1].hand.push(dian);
    let idx = d.players[1].hand.len() - 1;
    d.apply(Action::Activate { source: CardRef::hand(1, idx), targets: vec![] }).unwrap();
    settle(&mut d);
    assert_eq!(d.players[1].lp, 8000 - 1000);
}

#[test]
fn ominous_fortunetelling_burns_700_for_a_right_guess() {
    let fortune = id("Ominous Fortunetelling");
    let mut d = duel(&[]);
    face_up_st(&mut d, 0, 0, fortune);
    d.players[1].hand = vec![CELTIC];
    play_until(&mut d, |d| d.turn == 3 && d.phase == Phase::Standby);
    accept(&mut d, fortune);
    play_until(&mut d, |d| declaring(d) || idle(d));
    declare(&mut d, "Monster");
    settle(&mut d);
    assert_eq!(d.players[1].lp, 7300);
}

#[test]
fn spirits_invitation_bounces_an_opponents_monster_when_a_spirit_returns() {
    let invitation = id("Spirit's Invitation");
    let yata = id("Yata-Garasu");
    let mut d = duel(&[yata]);
    face_up_st(&mut d, 0, 0, invitation);
    up(&mut d, 1, 0, CELTIC);
    summon(&mut d, 0, vec![]);
    settle(&mut d);
    play_until(&mut d, |d| picking(d) || d.turn == 2);
    pick_card(&mut d, CELTIC);
    to_turn_2(&mut d);
    assert!(d.players[1].hand.contains(&CELTIC));
}

#[test]
fn nutrient_z_gains_4000_before_big_battle_damage() {
    let nutrient = id("Nutrient Z");
    let mut d = duel(&[]);
    set_card(&mut d, 0, 0, nutrient);
    opponent_battle(&mut d, BEWD);
    attack(&mut d, 0, AttackTarget::Direct);
    play_until(&mut d, |d| d.prompt().player == 0 && has_activation(d, CardRef::spell_trap(0, 0)));
    act(&mut d, CardRef::spell_trap(0, 0), vec![]);
    settle(&mut d);
    assert_eq!(d.players[0].lp, 8000 + 4000 - 3000);
}

#[test]
fn drop_off_discards_the_card_the_opponent_draws() {
    let drop = id("Drop Off");
    let mut d = duel(&[]);
    set_card(&mut d, 0, 0, drop);
    let hand = d.players[1].hand.len();
    play_until(&mut d, |d| d.turn == 2 && d.prompt().player == 0 && has_activation(d, CardRef::spell_trap(0, 0)));
    act(&mut d, CardRef::spell_trap(0, 0), vec![]);
    play_until(&mut d, main1_of(2));
    assert_eq!(d.players[1].hand.len(), hand);
    assert_eq!(d.players[1].graveyard, vec![SILVER_FANG]);
}

#[test]
fn fiend_comedian_banishes_the_opponents_gy_or_mills_you() {
    let comedian = id("Fiend Comedian");
    let mut seen = (false, false);
    for seed in 0..12 {
        let mut d = duel_seeded(&[], seed);
        set_card(&mut d, 0, 0, comedian);
        d.players[1].graveyard = vec![BEWD, ELF];
        let deck = d.players[0].deck.len();
        act(&mut d, CardRef::spell_trap(0, 0), vec![]);
        play_until(&mut d, |d| matches!(d.prompt().kind, PromptKind::CallCoin { .. }) || idle(d));
        d.apply(Action::CallCoin { heads: true }).unwrap();
        settle(&mut d);
        if d.players[1].graveyard.is_empty() {
            assert_eq!(d.players[1].banished.len(), 2);
            seen.0 = true;
        } else {
            assert_eq!(d.players[0].deck.len(), deck - 2);
            seen.1 = true;
        }
    }
    assert_eq!(seen, (true, true));
}

#[test]
fn last_turn_settles_the_duel_in_one_battle() {
    let last = id("Last Turn");
    let mut d = duel(&[]);
    d.players[0].lp = 1000;
    set_card(&mut d, 0, 0, last);
    up(&mut d, 0, 0, CELTIC);
    to_turn_2(&mut d);
    up(&mut d, 1, 0, BEWD);
    d.apply(Action::NextPhase).unwrap();
    play_until(&mut d, |d| d.prompt().player == 0 && has_activation(d, CardRef::spell_trap(0, 0)));
    act(&mut d, CardRef::spell_trap(0, 0), vec![CardRef::monster(0, 0)]);
    play_until(&mut d, |d| picking(d) || d.result.is_some() || idle(d));
    if picking(&d) {
        pick_card(&mut d, SILVER_FANG);
    }
    play_until(&mut d, |d| d.result.is_some());
    assert_eq!(d.result, Some(DuelResult::Win { winner: 0, reason: WinReason::CardEffect }));
}

#[test]
fn injection_fairy_lily_pays_2000_for_3000_atk_in_battle() {
    let lily = id("Injection Fairy Lily");
    let mut d = duel(&[]);
    up(&mut d, 0, 0, lily);
    up(&mut d, 1, 0, BEWD);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    play_until(&mut d, |d| d.prompt().player == 0 && has_activation(d, CardRef::monster(0, 0)));
    act(&mut d, CardRef::monster(0, 0), vec![]);
    settle(&mut d);
    assert_eq!(d.players[0].lp, 6000);
    assert!(d.players[1].graveyard.contains(&BEWD));
    assert_eq!(d.players[1].lp, 8000 - 400);
}
