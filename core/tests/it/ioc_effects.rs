//! Invasion of Chaos card effects, against the real card database.

use std::sync::OnceLock;

use duel_core::card::{CardKind, Rarity, Subtype};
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

const SILVER_FANG: CardId = 90357090; // EARTH beast normal L3 1200/800
const CELTIC: CardId = 91152256; // EARTH warrior normal L4 1400/1200
const BEWD: CardId = 89631139; // LIGHT dragon normal L8 3000/2500
const FERAL_IMP: CardId = 41392891; // DARK fiend normal L4 1300/1400
const KURIBOH: CardId = 40640057; // DARK fiend L1 300/200
const ELF: CardId = 15025844; // LIGHT spellcaster normal L4 800/2000
const POT: CardId = 55144522;
const DARK_HOLE: CardId = 53129443;
const REBORN: CardId = 83764718;
const MIRROR_FORCE: CardId = 44095762;
const UMI: CardId = 22702055;
const CHANGE_OF_HEART: CardId = 4031928;
const MST: CardId = 5318639;
const AXE: CardId = 40619825;
const DARK_MAGICIAN: CardId = 46986414;
const PETIT_MOTH: CardId = 58192742; // EARTH insect normal L1 300/200
const BASIC_INSECT: CardId = 89091579; // EARTH insect normal L2 500/700
const PERFORMANCE_OF_SWORD: CardId = 4849037; // EARTH ritual L6

/// Player 0 in Main Phase 1 of turn 1 holding `hand`; decks of Silver Fang.
fn duel(hand: &[CardId]) -> Duel {
    let cfg = DuelConfig { seed: 0, ..Default::default() };
    let (mut d, _) = Duel::new(db(), [vec![SILVER_FANG; 40], vec![SILVER_FANG; 40]], cfg).unwrap();
    d.players[0].hand = hand.to_vec();
    while d.phase != Phase::Main1 {
        d.apply(Action::NextPhase).unwrap();
    }
    d
}

/// Like `duel`, in turn 3 (monsters can attack, player 0's turn).
fn duel3(hand: &[CardId]) -> Duel {
    let mut d = duel(hand);
    d.turn = 3;
    d
}

fn place(d: &mut Duel, p: PlayerId, zone: usize, id: CardId, pos: Position) {
    d.players[p].monsters[zone] = Some(FieldCard::new(id, pos, 0));
}

fn up(d: &mut Duel, p: PlayerId, zone: usize, id: CardId) {
    place(d, p, zone, id, Position::FaceUpAttack);
}

/// A card set face-down in a Spell & Trap Zone before this turn.
fn set_card(d: &mut Duel, p: PlayerId, zone: usize, id: CardId) {
    d.players[p].spell_traps[zone] = Some(FieldCard::new(id, Position::FaceDownDefense, 0));
}

/// A face-up Continuous Spell/Trap.
fn face_up_st(d: &mut Duel, p: PlayerId, zone: usize, id: CardId) {
    d.players[p].spell_traps[zone] = Some(FieldCard::new(id, Position::FaceUpAttack, 0));
}

fn umi(d: &mut Duel, p: PlayerId) {
    d.players[p].field_zone = Some(FieldCard::new(UMI, Position::FaceUpAttack, 0));
}

fn card_at(d: &Duel, r: CardRef) -> Option<CardId> {
    d.card_at(r)
}

fn hand_ref(d: &Duel, p: PlayerId, id: CardId) -> CardRef {
    CardRef::hand(p, d.players[p].hand.iter().position(|&c| c == id).expect("in hand"))
}

fn grave_ref(d: &Duel, p: PlayerId, id: CardId) -> CardRef {
    CardRef::grave(p, d.players[p].graveyard.iter().position(|&c| c == id).expect("in the GY"))
}

fn activate(d: &mut Duel, id: CardId, targets: Vec<CardRef>) -> Vec<Event> {
    let source = hand_ref(d, 0, id);
    d.apply(Action::Activate { source, targets }).unwrap()
}

fn act(d: &mut Duel, source: CardRef, targets: Vec<CardRef>) -> Vec<Event> {
    d.apply(Action::Activate { source, targets }).unwrap()
}

fn has_activation(d: &Duel, source: CardRef) -> bool {
    d.legal_actions().iter().any(|a| matches!(a, Action::Activate { source: s, .. } if *s == source))
}

fn target_lists(d: &Duel, source: CardRef) -> Vec<Vec<CardRef>> {
    d.legal_actions()
        .into_iter()
        .filter_map(|a| match a {
            Action::Activate { source: s, targets } if s == source => Some(targets),
            _ => None,
        })
        .collect()
}

/// Play on (passing every window, declining what can be declined, ending
/// every turn) until `stop` holds.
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

fn idle(d: &mut Duel) -> Vec<Event> {
    play_until(d, |d| d.prompt().kind == PromptKind::Idle)
}

fn main1_of(turn: u32) -> impl Fn(&Duel) -> bool {
    move |d: &Duel| d.turn == turn && d.phase == Phase::Main1 && d.prompt().kind == PromptKind::Idle
}

/// Until `p` is asked to use (or not) the effect of the card at `source`.
fn until_choosing(d: &mut Duel, source: CardRef) {
    play_until(d, |d| d.prompt().kind == PromptKind::ChooseTargets { source });
}

fn to_battle(d: &mut Duel) {
    while d.phase != Phase::Battle {
        d.apply(Action::NextPhase).unwrap();
    }
}

fn attack(d: &mut Duel, attacker: usize, target: AttackTarget) -> Vec<Event> {
    d.apply(Action::Attack { attacker, target }).unwrap()
}

fn can_attack(d: &Duel, attacker: usize, target: AttackTarget) -> bool {
    d.legal_actions().contains(&Action::Attack { attacker, target })
}

fn monster(d: &Duel, p: PlayerId, z: usize) -> &FieldCard {
    d.players[p].monsters[z].as_ref().expect("a monster there")
}

fn summon(d: &mut Duel, id: CardId) -> Vec<Event> {
    let hand_idx = d.players[0].hand.iter().position(|&c| c == id).unwrap();
    d.apply(Action::NormalSummon { hand_idx, tributes: vec![] }).unwrap()
}

// ------------------------------------------------------------------ data

#[test]
fn every_invasion_of_chaos_effect_card_has_effects() {
    let db = db();
    let ioc = db.set("IOC").expect("IOC is in the database");
    assert_eq!(ioc.cards.len(), 112);
    let mut normals = 0;
    for (id, _) in &ioc.cards {
        let c = db.get(*id).unwrap();
        let normal = c.kind == CardKind::Monster && c.subtypes.contains(&Subtype::Normal);
        normals += usize::from(normal);
        assert!(normal || !c.effects.is_empty(), "{} has no effects", c.name);
    }
    assert_eq!(normals, 10);
    for token in [62543394, 60764582, 22493812] {
        assert!(db.get(token).expect("token").is_token());
        assert!(!db.ids().contains(&token));
    }
    // Yugipedia's rarities.
    let rarity = |n: CardId| ioc.cards.iter().find(|(c, _)| *c == n).unwrap().1;
    assert_eq!(rarity(id("Chaos Necromancer")), Rarity::ShortPrint);
    assert_eq!(rarity(id("Self-Destruct Button")), Rarity::Common);
    assert_eq!(rarity(id("Chaos Emperor Dragon - Envoy of the End")), Rarity::Secret);
}

// -------------------------------------------------------- Chaos monsters

#[test]
fn chaos_emperor_dragon_sends_everything_and_burns_for_the_opponents_cards() {
    let ced = id("Chaos Emperor Dragon - Envoy of the End");
    let mut d = duel(&[ced, POT]);
    d.players[0].graveyard = vec![ELF, FERAL_IMP];
    d.players[1].hand = vec![SILVER_FANG, SILVER_FANG];
    up(&mut d, 1, 0, CELTIC);
    set_card(&mut d, 1, 0, MIRROR_FORCE);
    // Not Normal Summoned: banish a LIGHT and a DARK monster.
    assert!(!d.legal_actions().iter().any(|a| matches!(a, Action::NormalSummon { hand_idx: 0, .. })));
    act(&mut d, CardRef::hand(0, 0), vec![CardRef::grave(0, 0), CardRef::grave(0, 1)]);
    idle(&mut d);
    assert_eq!(card_at(&d, CardRef::monster(0, 2)), Some(ced));
    assert_eq!(d.players[0].banished.len(), 2);
    act(&mut d, CardRef::monster(0, 2), vec![]);
    idle(&mut d);
    assert_eq!(d.players[0].lp, 7000);
    // 2 cards in hand, a monster and a Set card: 4 x 300.
    assert_eq!(d.players[1].lp, 8000 - 1200);
    assert!(d.players[1].hand.is_empty());
    assert_eq!(d.players[0].monster_count() + d.players[1].monster_count(), 0);
    assert!(d.players[0].graveyard.contains(&POT) && d.players[0].graveyard.contains(&ced));
}

#[test]
fn chaos_emperor_dragon_needs_a_turn_without_other_activations() {
    let ced = id("Chaos Emperor Dragon - Envoy of the End");
    let mut d = duel(&[POT, POT]);
    up(&mut d, 0, 0, ced);
    assert!(has_activation(&d, CardRef::monster(0, 0)));
    activate(&mut d, POT, vec![]);
    idle(&mut d);
    assert!(!has_activation(&d, CardRef::monster(0, 0)), "Pot of Greed was activated this turn");
    // And once it is used, nothing else can be activated.
    let mut d = duel(&[POT]);
    up(&mut d, 0, 0, ced);
    d.players[1].hand.clear();
    d.players[0].hand = vec![];
    act(&mut d, CardRef::monster(0, 0), vec![]);
    idle(&mut d);
    d.players[0].hand = vec![POT];
    assert!(!has_activation(&d, CardRef::hand(0, 0)));
}

#[test]
fn black_luster_soldier_banishes_or_attacks_twice() {
    let bls = id("Black Luster Soldier - Envoy of the Beginning");
    let mut d = duel3(&[bls]);
    d.players[0].graveyard = vec![ELF, FERAL_IMP];
    act(&mut d, CardRef::hand(0, 0), vec![CardRef::grave(0, 0), CardRef::grave(0, 1)]);
    idle(&mut d);
    // Banish a monster (even a face-down one); then it can't attack.
    place(&mut d, 1, 0, CELTIC, Position::FaceDownDefense);
    up(&mut d, 1, 1, KURIBOH);
    up(&mut d, 1, 2, FERAL_IMP);
    act(&mut d, CardRef::monster(0, 2), vec![CardRef::monster(1, 0)]);
    idle(&mut d);
    assert_eq!(d.players[1].banished, vec![CELTIC]);
    to_battle(&mut d);
    assert!(!can_attack(&d, 2, AttackTarget::Monster(1)));

    // Destroying a monster by battle: a second attack.
    let mut d = duel3(&[]);
    up(&mut d, 0, 0, bls);
    up(&mut d, 1, 1, KURIBOH);
    up(&mut d, 1, 2, FERAL_IMP);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(1));
    until_choosing(&mut d, CardRef::monster(0, 0));
    act(&mut d, CardRef::monster(0, 0), vec![]);
    idle(&mut d);
    assert!(can_attack(&d, 0, AttackTarget::Monster(2)));
    attack(&mut d, 0, AttackTarget::Monster(2));
    idle(&mut d);
    assert_eq!(d.players[1].lp, 8000 - 2700 - 1700);
    assert_eq!(d.players[1].monster_count(), 0);
}

#[test]
fn chaos_sorcerer_banishes_a_face_up_monster_instead_of_attacking() {
    let sorcerer = id("Chaos Sorcerer");
    let mut d = duel3(&[sorcerer]);
    d.players[0].graveyard = vec![ELF, KURIBOH];
    act(&mut d, CardRef::hand(0, 0), vec![CardRef::grave(0, 0), CardRef::grave(0, 1)]);
    idle(&mut d);
    up(&mut d, 1, 0, BEWD);
    place(&mut d, 1, 1, CELTIC, Position::FaceDownDefense);
    assert_eq!(target_lists(&d, CardRef::monster(0, 2)), vec![vec![CardRef::monster(1, 0)]]);
    act(&mut d, CardRef::monster(0, 2), vec![CardRef::monster(1, 0)]);
    idle(&mut d);
    assert_eq!(d.players[1].banished, vec![BEWD]);
    to_battle(&mut d);
    assert!(!can_attack(&d, 2, AttackTarget::Monster(1)));
}

#[test]
fn spirit_monsters_banish_their_attribute_to_be_summoned() {
    let inferno = id("Inferno");
    let inpachi = id("Blazing Inpachi");
    let mut d = duel3(&[inferno]);
    assert!(!has_activation(&d, CardRef::hand(0, 0)));
    d.players[0].graveyard = vec![inpachi];
    act(&mut d, CardRef::hand(0, 0), vec![CardRef::grave(0, 0)]);
    idle(&mut d);
    // Inferno: 1500 when it destroys a monster by battle.
    up(&mut d, 1, 1, KURIBOH);
    to_battle(&mut d);
    attack(&mut d, 2, AttackTarget::Monster(1));
    idle(&mut d);
    assert_eq!(d.players[1].lp, 8000 - 800 - 1500);

    let fenrir = id("Fenrir");
    let mut d = duel3(&[fenrir]);
    d.players[0].graveyard = vec![id("Giga Gagagigo"), id("Terrorking Salmon")];
    act(&mut d, CardRef::hand(0, 0), vec![CardRef::grave(0, 0), CardRef::grave(0, 1)]);
    idle(&mut d);
    up(&mut d, 1, 1, KURIBOH);
    to_battle(&mut d);
    attack(&mut d, 2, AttackTarget::Monster(1));
    idle(&mut d);
    let before = d.players[1].hand.len();
    play_until(&mut d, main1_of(4));
    assert_eq!(d.players[1].hand.len(), before, "the opponent skipped their Draw Phase");
}

#[test]
fn gigantes_and_silpheed_strike_back_when_destroyed_by_battle() {
    let gigantes = id("Gigantes");
    let mut d = duel3(&[]);
    up(&mut d, 0, 0, gigantes);
    up(&mut d, 1, 0, BEWD);
    set_card(&mut d, 0, 0, MIRROR_FORCE);
    set_card(&mut d, 1, 0, MIRROR_FORCE);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    idle(&mut d);
    assert!(d.players[0].spell_traps.iter().all(Option::is_none));
    assert!(d.players[1].spell_traps.iter().all(Option::is_none));

    let silpheed = id("Silpheed");
    let mut d = duel3(&[]);
    up(&mut d, 0, 0, silpheed);
    up(&mut d, 1, 0, BEWD);
    d.players[1].hand = vec![CELTIC, ELF];
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    idle(&mut d);
    assert_eq!(d.players[1].hand.len(), 1);
    assert_eq!(d.players[1].graveyard.len(), 1);
}

#[test]
fn chaos_necromancer_and_gren_maju_count_cards() {
    let necro = id("Chaos Necromancer");
    let gren = id("Gren Maju Da Eiza");
    let mut d = duel(&[]);
    up(&mut d, 0, 0, necro);
    up(&mut d, 0, 1, gren);
    assert_eq!(d.atk(CardRef::monster(0, 0)), 0);
    assert_eq!(d.atk(CardRef::monster(0, 1)), 0);
    d.players[0].graveyard = vec![CELTIC, ELF, POT];
    d.players[0].banished = vec![CELTIC, POT, KURIBOH];
    assert_eq!(d.atk(CardRef::monster(0, 0)), 600);
    assert_eq!(d.atk(CardRef::monster(0, 1)), 1200);
    assert_eq!(d.def(CardRef::monster(0, 1)), 1200);
}

#[test]
fn chaosrider_gustaph_banishes_spells_until_the_opponents_turn_ends() {
    let gustaph = id("Chaosrider Gustaph");
    let mut d = duel(&[]);
    up(&mut d, 0, 0, gustaph);
    d.players[0].graveyard = vec![POT, DARK_HOLE, CELTIC];
    let src = CardRef::monster(0, 0);
    assert!(target_lists(&d, src).iter().all(|t| !t.contains(&CardRef::grave(0, 2))));
    act(&mut d, src, vec![CardRef::grave(0, 0), CardRef::grave(0, 1)]);
    idle(&mut d);
    assert_eq!(d.atk(src), 2000);
    play_until(&mut d, |d| d.turn == 2 && d.phase == Phase::Main1);
    assert_eq!(d.atk(src), 2000);
    play_until(&mut d, main1_of(3));
    assert_eq!(d.atk(src), 1400);
}

// ------------------------------------------------------------ monsters

#[test]
fn des_kangaroo_destroys_a_weaker_attacker() {
    let kangaroo = id("Des Kangaroo");
    let mut d = duel3(&[]);
    up(&mut d, 0, 0, CELTIC);
    place(&mut d, 1, 0, kangaroo, Position::FaceUpDefense);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    idle(&mut d);
    assert!(d.players[0].graveyard.contains(&CELTIC));
    assert_eq!(d.players[0].lp, 7700);
    // A stronger one stays (and destroys it).
    let mut d = duel3(&[]);
    up(&mut d, 0, 0, BEWD);
    place(&mut d, 1, 0, kangaroo, Position::FaceUpDefense);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    idle(&mut d);
    assert_eq!(card_at(&d, CardRef::monster(0, 0)), Some(BEWD));
}

#[test]
fn crimson_ninja_destroys_a_trap_but_not_a_spell() {
    let ninja = id("Crimson Ninja");
    let mut d = duel(&[]);
    place(&mut d, 0, 0, ninja, Position::FaceDownDefense);
    set_card(&mut d, 1, 0, MIRROR_FORCE);
    set_card(&mut d, 1, 1, DARK_HOLE);
    d.apply(Action::FlipSummon { zone: 0 }).unwrap();
    until_choosing(&mut d, CardRef::monster(0, 0));
    act(&mut d, CardRef::monster(0, 0), vec![CardRef::spell_trap(1, 0)]);
    idle(&mut d);
    assert!(d.players[1].graveyard.contains(&MIRROR_FORCE));
    // A Set Spell is revealed and stays.
    let mut d = duel(&[]);
    place(&mut d, 0, 0, ninja, Position::FaceDownDefense);
    set_card(&mut d, 1, 1, DARK_HOLE);
    d.apply(Action::FlipSummon { zone: 0 }).unwrap();
    until_choosing(&mut d, CardRef::monster(0, 0));
    act(&mut d, CardRef::monster(0, 0), vec![CardRef::spell_trap(1, 1)]);
    idle(&mut d);
    assert_eq!(card_at(&d, CardRef::spell_trap(1, 1)), Some(DARK_HOLE));
}

#[test]
fn strike_ninja_dodges_until_the_end_phase() {
    let ninja = id("Strike Ninja");
    let mut d = duel(&[CELTIC]);
    up(&mut d, 0, 0, ninja);
    d.players[0].graveyard = vec![FERAL_IMP, KURIBOH];
    d.set_full_chain(0, true);
    summon(&mut d, CELTIC);
    play_until(&mut d, |d| has_activation(d, CardRef::monster(0, 0)));
    act(&mut d, CardRef::monster(0, 0), vec![CardRef::grave(0, 0), CardRef::grave(0, 1)]);
    d.set_full_chain(0, false);
    idle(&mut d);
    assert!(d.players[0].banished.contains(&ninja));
    assert!(d.players[0].banished.contains(&FERAL_IMP));
    play_until(&mut d, |d| d.turn == 2);
    assert!(d.players[0].monsters.iter().flatten().any(|m| m.card == ninja), "back in the End Phase");
}

#[test]
fn gale_lizard_returns_a_monster() {
    let lizard = id("Gale Lizard");
    let mut d = duel(&[]);
    place(&mut d, 0, 0, lizard, Position::FaceDownDefense);
    up(&mut d, 1, 0, BEWD);
    d.apply(Action::FlipSummon { zone: 0 }).unwrap();
    until_choosing(&mut d, CardRef::monster(0, 0));
    act(&mut d, CardRef::monster(0, 0), vec![CardRef::monster(1, 0)]);
    idle(&mut d);
    assert!(d.players[1].hand.contains(&BEWD));
}

#[test]
fn spirit_of_the_pot_of_greed_draws_one_more() {
    let spirit = id("Spirit of the Pot of Greed");
    let mut d = duel(&[POT]);
    up(&mut d, 0, 0, spirit);
    activate(&mut d, POT, vec![]);
    until_choosing(&mut d, CardRef::monster(0, 0));
    act(&mut d, CardRef::monster(0, 0), vec![]);
    idle(&mut d);
    assert_eq!(d.players[0].hand.len(), 3);
    // Not in Defense Position.
    let mut d = duel(&[POT]);
    place(&mut d, 0, 0, spirit, Position::FaceUpDefense);
    activate(&mut d, POT, vec![]);
    idle(&mut d);
    assert_eq!(d.players[0].hand.len(), 2);
}

#[test]
fn chopman_equips_an_equip_spell_from_the_gy_when_flip_summoned() {
    let chopman = id("Chopman the Desperate Outlaw");
    let mut d = duel(&[]);
    place(&mut d, 0, 0, chopman, Position::FaceDownDefense);
    d.players[0].graveyard = vec![AXE];
    d.apply(Action::FlipSummon { zone: 0 }).unwrap();
    until_choosing(&mut d, CardRef::monster(0, 0));
    act(&mut d, CardRef::monster(0, 0), vec![CardRef::grave(0, 0)]);
    idle(&mut d);
    assert_eq!(card_at(&d, CardRef::spell_trap(0, 2)), Some(AXE));
    assert_eq!(d.atk(CardRef::monster(0, 0)), 2100);
}

#[test]
fn sasuke_samurai_3_makes_the_opponent_draw_to_seven() {
    let sasuke = id("Sasuke Samurai #3");
    let mut d = duel3(&[]);
    up(&mut d, 0, 0, sasuke);
    d.players[1].hand = vec![CELTIC];
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Direct);
    idle(&mut d);
    assert_eq!(d.players[1].hand.len(), 7);
}

#[test]
fn witch_doctor_banishes_dd_scout_plane_which_comes_back() {
    let witch = id("Witch Doctor of Chaos");
    let plane = id("D.D. Scout Plane");
    let mut d = duel(&[]);
    place(&mut d, 0, 0, witch, Position::FaceDownDefense);
    d.players[0].graveyard = vec![plane];
    d.players[1].graveyard = vec![CELTIC];
    d.apply(Action::FlipSummon { zone: 0 }).unwrap();
    until_choosing(&mut d, CardRef::monster(0, 0));
    act(&mut d, CardRef::monster(0, 0), vec![CardRef::grave(0, 0)]);
    idle(&mut d);
    assert_eq!(d.players[0].banished, vec![plane]);
    play_until(&mut d, |d| d.turn == 2);
    let m = d.players[0].monsters.iter().flatten().find(|m| m.card == plane).expect("summoned in the End Phase");
    assert_eq!(m.position, Position::FaceUpAttack);
}

#[test]
fn berserk_gorilla_must_attack_and_dies_in_defense() {
    let gorilla = id("Berserk Gorilla");
    let mut d = duel3(&[]);
    up(&mut d, 0, 0, gorilla);
    up(&mut d, 1, 0, KURIBOH);
    to_battle(&mut d);
    let legal = d.legal_actions();
    assert!(!legal.contains(&Action::NextPhase) && !legal.contains(&Action::ToEndPhase));
    attack(&mut d, 0, AttackTarget::Monster(0));
    idle(&mut d);
    assert!(d.legal_actions().contains(&Action::NextPhase));
    // Changed to Defense Position: destroyed.
    let mut d = duel(&[]);
    up(&mut d, 0, 0, gorilla);
    d.apply(Action::ChangePosition { zone: 0 }).unwrap();
    idle(&mut d);
    assert!(d.players[0].graveyard.contains(&gorilla));
}

#[test]
fn freed_destroys_a_stronger_monster() {
    let freed = id("Freed the Brave Wanderer");
    let mut d = duel(&[]);
    up(&mut d, 0, 0, freed);
    up(&mut d, 1, 0, BEWD);
    up(&mut d, 1, 1, CELTIC);
    d.players[0].graveyard = vec![ELF, ELF];
    let lists = target_lists(&d, CardRef::monster(0, 0));
    assert!(lists.iter().all(|t| t[2] == CardRef::monster(1, 0)), "only monsters with more ATK");
    act(&mut d, CardRef::monster(0, 0), vec![CardRef::grave(0, 0), CardRef::grave(0, 1), CardRef::monster(1, 0)]);
    idle(&mut d);
    assert!(d.players[1].graveyard.contains(&BEWD));
    assert_eq!(d.players[0].banished.len(), 2);
}

#[test]
fn coach_goblin_trades_a_normal_monster_for_a_draw() {
    let goblin = id("Coach Goblin");
    let mut d = duel(&[CELTIC]);
    up(&mut d, 0, 0, goblin);
    until_choosing(&mut d, CardRef::monster(0, 0));
    act(&mut d, CardRef::monster(0, 0), vec![CardRef::hand(0, 0)]);
    play_until(&mut d, |d| d.turn == 2);
    assert_eq!(d.players[0].deck[0], CELTIC, "on the bottom");
    assert_eq!(d.players[0].hand, vec![SILVER_FANG]);
}

#[test]
fn lekunga_makes_tokens_and_soul_absorption_gains_for_the_banished() {
    let lekunga = id("Lekunga");
    let absorption = id("Soul Absorption");
    let mut d = duel(&[]);
    up(&mut d, 0, 0, lekunga);
    face_up_st(&mut d, 0, 0, absorption);
    d.players[0].graveyard = vec![id("Giga Gagagigo"), id("Terrorking Salmon")];
    act(&mut d, CardRef::monster(0, 0), vec![CardRef::grave(0, 0), CardRef::grave(0, 1)]);
    idle(&mut d);
    let token = monster(&d, 0, 2);
    assert_eq!(token.card, 62543394);
    assert_eq!(d.atk(CardRef::monster(0, 2)), 700);
    assert_eq!(d.players[0].lp, 9000);
}

#[test]
fn lord_poison_revives_another_plant() {
    let poison = id("Lord Poison");
    let lekunga = id("Lekunga");
    let mut d = duel3(&[]);
    up(&mut d, 0, 0, poison);
    up(&mut d, 1, 0, BEWD);
    d.players[0].graveyard = vec![poison, lekunga];
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    play_until(&mut d, |d| matches!(d.prompt().kind, PromptKind::ChooseTargets { .. }));
    let src = match d.prompt().kind {
        PromptKind::ChooseTargets { source } => source,
        _ => unreachable!(),
    };
    assert_eq!(target_lists(&d, src), vec![vec![CardRef::grave(0, 1)]]);
    act(&mut d, src, vec![CardRef::grave(0, 1)]);
    idle(&mut d);
    assert!(d.players[0].monsters.iter().flatten().any(|m| m.card == lekunga));
}

#[test]
fn bowganian_burns_each_standby_phase() {
    let bowganian = id("Bowganian");
    let mut d = duel(&[]);
    up(&mut d, 0, 0, bowganian);
    play_until(&mut d, main1_of(3));
    assert_eq!(d.players[1].lp, 7400);
}

#[test]
fn granadora_gains_on_summon_and_hurts_when_destroyed() {
    let granadora = id("Granadora");
    let mut d = duel(&[granadora, DARK_HOLE]);
    summon(&mut d, granadora);
    idle(&mut d);
    assert_eq!(d.players[0].lp, 9000);
    activate(&mut d, DARK_HOLE, vec![]);
    idle(&mut d);
    assert_eq!(d.players[0].lp, 7000);
}

#[test]
fn heart_of_the_underdog_draws_again_for_a_normal_monster() {
    let heart = id("Heart of the Underdog");
    let mut d = duel(&[]);
    face_up_st(&mut d, 0, 0, heart);
    play_until(&mut d, |d| d.turn == 3 && d.prompt().kind == PromptKind::ChooseTargets { source: CardRef::spell_trap(0, 0) });
    act(&mut d, CardRef::spell_trap(0, 0), vec![]);
    play_until(&mut d, main1_of(3));
    assert_eq!(d.players[0].hand.len(), 2);
}

#[test]
fn stumbling_turns_summoned_monsters_to_defense() {
    let stumbling = id("Stumbling");
    let mut d = duel(&[CELTIC, REBORN]);
    face_up_st(&mut d, 1, 0, stumbling);
    summon(&mut d, CELTIC);
    idle(&mut d);
    assert_eq!(monster(&d, 0, 2).position, Position::FaceUpDefense);
    d.players[0].graveyard = vec![BEWD];
    activate(&mut d, REBORN, vec![CardRef::grave(0, 0)]);
    idle(&mut d);
    assert_eq!(monster(&d, 0, 1).position, Position::FaceUpDefense);
}

#[test]
fn stealth_bird_sets_itself_and_burns_when_flip_summoned() {
    let bird = id("Stealth Bird");
    let mut d = duel(&[]);
    up(&mut d, 0, 0, bird);
    act(&mut d, CardRef::monster(0, 0), vec![]);
    idle(&mut d);
    assert_eq!(monster(&d, 0, 0).position, Position::FaceDownDefense);
    play_until(&mut d, main1_of(3));
    d.apply(Action::FlipSummon { zone: 0 }).unwrap();
    idle(&mut d);
    assert_eq!(d.players[1].lp, 7000);
}

#[test]
fn sacred_crane_and_molten_zombie_draw_when_revived() {
    let crane = id("Sacred Crane");
    let molten = id("Molten Zombie");
    let mut d = duel(&[REBORN, REBORN]);
    d.players[0].graveyard = vec![crane, molten];
    activate(&mut d, REBORN, vec![CardRef::grave(0, 0)]);
    idle(&mut d);
    assert_eq!(d.players[0].hand.len(), 2);
    activate(&mut d, REBORN, vec![CardRef::grave(0, 0)]);
    idle(&mut d);
    assert_eq!(d.players[0].hand.len(), 2);
    // Molten Zombie Normal Summoned: no draw.
    let mut d = duel(&[molten]);
    summon(&mut d, molten);
    idle(&mut d);
    assert!(d.players[0].hand.is_empty());
}

#[test]
fn piercing_monsters() {
    let ox = id("Enraged Battle Ox");
    let dino = id("Dark Driceratops");
    let mut d = duel3(&[]);
    up(&mut d, 0, 0, ox);
    up(&mut d, 0, 1, SILVER_FANG);
    up(&mut d, 0, 2, dino);
    place(&mut d, 1, 0, KURIBOH, Position::FaceUpDefense);
    place(&mut d, 1, 1, KURIBOH, Position::FaceUpDefense);
    to_battle(&mut d);
    attack(&mut d, 1, AttackTarget::Monster(0));
    idle(&mut d);
    assert_eq!(d.players[1].lp, 7000, "Silver Fang is a Beast");
    attack(&mut d, 2, AttackTarget::Monster(1));
    idle(&mut d);
    assert_eq!(d.players[1].lp, 7000 - 2200);
}

#[test]
fn don_turtle_brings_its_friends() {
    let turtle = id("Don Turtle");
    let mut d = duel(&[turtle, turtle, turtle]);
    summon(&mut d, turtle);
    until_choosing(&mut d, CardRef::monster(0, 2));
    act(&mut d, CardRef::monster(0, 2), vec![]);
    play_until(&mut d, |d| matches!(d.prompt().kind, PromptKind::Idle | PromptKind::Pick { .. }));
    while matches!(d.prompt().kind, PromptKind::Pick { .. }) {
        let first = d.pick_options()[0];
        d.apply(Action::Pick { card: first }).unwrap();
    }
    idle(&mut d);
    assert_eq!(d.players[0].monster_count(), 3);
}

#[test]
fn balloon_lizard_burns_for_its_counters() {
    let lizard = id("Balloon Lizard");
    let mut d = duel(&[]);
    up(&mut d, 0, 0, lizard);
    play_until(&mut d, main1_of(5));
    assert_eq!(monster(&d, 0, 0).counter, 2);
    d.players[0].hand = vec![DARK_HOLE];
    activate(&mut d, DARK_HOLE, vec![]);
    idle(&mut d);
    assert_eq!(d.players[1].lp, 7200);
}

#[test]
fn hyper_hammerhead_returns_what_survives_and_prickle_fairy_changes_its_position() {
    let hammer = id("Hyper Hammerhead");
    let mut d = duel3(&[]);
    up(&mut d, 0, 0, hammer);
    place(&mut d, 1, 0, ELF, Position::FaceUpDefense);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    idle(&mut d);
    assert!(d.players[1].hand.contains(&ELF));

    let prickle = id("Prickle Fairy");
    let mut d = duel3(&[]);
    up(&mut d, 0, 0, CELTIC);
    up(&mut d, 0, 1, KURIBOH);
    place(&mut d, 1, 0, prickle, Position::FaceUpDefense);
    up(&mut d, 1, 1, PETIT_MOTH);
    to_battle(&mut d);
    assert!(!can_attack(&d, 0, AttackTarget::Monster(1)), "a face-up Insect");
    attack(&mut d, 1, AttackTarget::Monster(0));
    idle(&mut d);
    assert_eq!(monster(&d, 0, 1).position, Position::FaceUpDefense);
}

#[test]
fn direct_attackers() {
    let drillago = id("Drillago");
    let tyranno = id("Black Tyranno");
    let bugroth = id("Amphibious Bugroth MK-3");
    let mut d = duel3(&[]);
    up(&mut d, 0, 0, drillago);
    up(&mut d, 0, 1, tyranno);
    up(&mut d, 0, 2, bugroth);
    up(&mut d, 1, 0, BEWD);
    to_battle(&mut d);
    assert!(can_attack(&d, 0, AttackTarget::Direct));
    assert!(!can_attack(&d, 1, AttackTarget::Direct));
    assert!(!can_attack(&d, 2, AttackTarget::Direct));
    // Only Defense Position monsters: Black Tyranno; with Umi: Bugroth.
    let mut d = duel3(&[]);
    up(&mut d, 0, 0, drillago);
    up(&mut d, 0, 1, tyranno);
    up(&mut d, 0, 2, bugroth);
    place(&mut d, 1, 0, KURIBOH, Position::FaceUpDefense);
    umi(&mut d, 1);
    to_battle(&mut d);
    assert!(!can_attack(&d, 0, AttackTarget::Direct));
    assert!(!can_attack(&d, 1, AttackTarget::Direct), "Umi is a card the opponent controls");
    assert!(can_attack(&d, 2, AttackTarget::Direct));
    d.players[1].field_zone = None;
    assert!(can_attack(&d, 1, AttackTarget::Direct));
}

#[test]
fn anti_aircraft_flower_and_multiplication_of_ants_tribute_insects() {
    let flower = id("Anti-Aircraft Flower");
    let ants = id("Multiplication of Ants");
    let mut d = duel(&[ants]);
    up(&mut d, 0, 0, flower);
    up(&mut d, 0, 1, PETIT_MOTH);
    up(&mut d, 0, 2, BASIC_INSECT);
    act(&mut d, CardRef::monster(0, 0), vec![CardRef::monster(0, 1)]);
    idle(&mut d);
    assert_eq!(d.players[1].lp, 7200);
    activate(&mut d, ants, vec![CardRef::monster(0, 2)]);
    idle(&mut d);
    let tokens: Vec<CardId> = d.players[0].monsters.iter().flatten().map(|m| m.card).filter(|&c| c == 22493812).collect();
    assert_eq!(tokens.len(), 2);
}

#[test]
fn pinch_hopper_and_the_thing_in_the_crater_summon_from_the_hand() {
    let hopper = id("Pinch Hopper");
    let thing = id("The Thing in the Crater");
    let inpachi = id("Blazing Inpachi");
    let mut d = duel(&[DARK_HOLE, BASIC_INSECT, inpachi]);
    up(&mut d, 0, 0, hopper);
    up(&mut d, 0, 1, thing);
    activate(&mut d, DARK_HOLE, vec![]);
    for _ in 0..2 {
        play_until(&mut d, |d| matches!(d.prompt().kind, PromptKind::ChooseTargets { .. }));
        let PromptKind::ChooseTargets { source } = d.prompt().kind else { unreachable!() };
        let targets = target_lists(&d, source).remove(0);
        act(&mut d, source, targets);
    }
    idle(&mut d);
    let on_field: Vec<CardId> = d.players[0].monsters.iter().flatten().map(|m| m.card).collect();
    assert!(on_field.contains(&BASIC_INSECT) && on_field.contains(&inpachi));
}

#[test]
fn burning_algae_and_skull_mark_ladybug_give_life_points() {
    let algae = id("Burning Algae");
    let ladybug = id("Skull-Mark Ladybug");
    let mut d = duel(&[DARK_HOLE]);
    up(&mut d, 0, 0, algae);
    up(&mut d, 0, 1, ladybug);
    activate(&mut d, DARK_HOLE, vec![]);
    idle(&mut d);
    assert_eq!(d.players[0].lp, 9000);
    assert_eq!(d.players[1].lp, 9000);
}

#[test]
fn insect_princess_keeps_insects_attacking_and_grows() {
    let princess = id("Insect Princess");
    let mut d = duel3(&[]);
    up(&mut d, 0, 0, princess);
    place(&mut d, 1, 0, BASIC_INSECT, Position::FaceUpDefense);
    to_battle(&mut d);
    assert_eq!(monster(&d, 1, 0).position, Position::FaceUpAttack);
    attack(&mut d, 0, AttackTarget::Monster(0));
    idle(&mut d);
    assert_eq!(d.atk(CardRef::monster(0, 0)), 2400);
}

#[test]
fn torpedo_fish_and_cannonball_ignore_spells_with_umi() {
    let torpedo = id("Torpedo Fish");
    let cannon = id("Cannonball Spear Shellfish");
    let mut d = duel(&[DARK_HOLE]);
    up(&mut d, 0, 0, torpedo);
    up(&mut d, 1, 0, cannon);
    up(&mut d, 1, 1, CELTIC);
    umi(&mut d, 0);
    activate(&mut d, DARK_HOLE, vec![]);
    idle(&mut d);
    assert_eq!(card_at(&d, CardRef::monster(0, 0)), Some(torpedo));
    assert_eq!(card_at(&d, CardRef::monster(1, 0)), Some(cannon));
    assert!(d.players[1].graveyard.contains(&CELTIC));
}

#[test]
fn levia_dragon_sends_umi_to_destroy_everything_else() {
    let levia = id("Levia-Dragon - Daedalus");
    let mut d = duel(&[]);
    up(&mut d, 0, 0, levia);
    up(&mut d, 0, 1, CELTIC);
    up(&mut d, 1, 0, BEWD);
    set_card(&mut d, 1, 0, MIRROR_FORCE);
    umi(&mut d, 0);
    act(&mut d, CardRef::monster(0, 0), vec![CardRef::field_zone(0)]);
    idle(&mut d);
    assert_eq!(card_at(&d, CardRef::monster(0, 0)), Some(levia));
    assert_eq!(d.players[0].monster_count() + d.players[1].monster_count(), 1);
    assert!(d.players[1].spell_traps.iter().all(Option::is_none));
    assert!(d.players[0].graveyard.contains(&UMI));
}

#[test]
fn orca_tributes_its_fish_to_destroy() {
    let orca = id("Orca Mega-Fortress of Darkness");
    let torpedo = id("Torpedo Fish");
    let cannon = id("Cannonball Spear Shellfish");
    let mut d = duel(&[]);
    up(&mut d, 0, 0, orca);
    up(&mut d, 0, 1, torpedo);
    up(&mut d, 0, 2, cannon);
    up(&mut d, 1, 0, BEWD);
    set_card(&mut d, 1, 0, MIRROR_FORCE);
    act(&mut d, CardRef::monster(0, 0), vec![]);
    play_until(&mut d, |d| matches!(d.prompt().kind, PromptKind::Declare { .. }));
    d.apply(Action::Declare { value: 0 }).unwrap();
    // Pick Torpedo Fish (the only one), then a monster.
    while matches!(d.prompt().kind, PromptKind::Pick { .. }) {
        let pick = if d.pick_options().contains(&CardRef::monster(1, 0)) { CardRef::monster(1, 0) } else { d.pick_options()[0] };
        d.apply(Action::Pick { card: pick }).unwrap();
    }
    idle(&mut d);
    assert!(d.players[0].graveyard.contains(&torpedo));
    assert!(d.players[1].graveyard.contains(&BEWD));
    // Not again with no Torpedo Fish: the Cannonball destroys a Spell/Trap.
    play_until(&mut d, main1_of(3));
    act(&mut d, CardRef::monster(0, 0), vec![]);
    play_until(&mut d, |d| matches!(d.prompt().kind, PromptKind::Declare { .. }));
    let values: Vec<u32> = d.declare_options().into_iter().map(|(v, _)| v).collect();
    assert_eq!(values, vec![1]);
    d.apply(Action::Declare { value: 1 }).unwrap();
    while matches!(d.prompt().kind, PromptKind::Pick { .. }) {
        let first = d.pick_options()[0];
        d.apply(Action::Pick { card: first }).unwrap();
    }
    idle(&mut d);
    assert!(d.players[1].graveyard.contains(&MIRROR_FORCE));
}

#[test]
fn mataza_attacks_twice_and_cant_be_taken() {
    let mataza = id("Mataza the Zapper");
    let mut d = duel3(&[]);
    up(&mut d, 0, 0, mataza);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Direct);
    idle(&mut d);
    attack(&mut d, 0, AttackTarget::Direct);
    idle(&mut d);
    assert_eq!(d.players[1].lp, 8000 - 2600);
    let mut d = duel(&[CHANGE_OF_HEART]);
    up(&mut d, 1, 0, mataza);
    activate(&mut d, CHANGE_OF_HEART, vec![CardRef::monster(1, 0)]);
    idle(&mut d);
    assert_eq!(card_at(&d, CardRef::monster(1, 0)), Some(mataza));
}

#[test]
fn guardian_angel_joan_gains_the_destroyed_monsters_atk() {
    let joan = id("Guardian Angel Joan");
    let mut d = duel3(&[]);
    up(&mut d, 0, 0, joan);
    up(&mut d, 1, 0, CELTIC);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    idle(&mut d);
    assert_eq!(d.players[0].lp, 9400);
}

#[test]
fn manju_adds_a_ritual_card_from_the_deck() {
    let manju = id("Manju of the Ten Thousand Hands");
    let mut d = duel(&[manju]);
    d.players[0].deck.insert(0, PERFORMANCE_OF_SWORD);
    summon(&mut d, manju);
    until_choosing(&mut d, CardRef::monster(0, 2));
    act(&mut d, CardRef::monster(0, 2), vec![]);
    play_until(&mut d, |d| matches!(d.prompt().kind, PromptKind::Idle | PromptKind::Pick { .. }));
    if matches!(d.prompt().kind, PromptKind::Pick { .. }) {
        let first = d.pick_options()[0];
        d.apply(Action::Pick { card: first }).unwrap();
    }
    idle(&mut d);
    assert!(d.players[0].hand.contains(&PERFORMANCE_OF_SWORD));
}

#[test]
fn getsu_fuhma_and_ryu_kokki_destroy_what_they_battle() {
    let getsu = id("Getsu Fuhma");
    let ryu = id("Ryu Kokki");
    let skull_servant = id("Skull Servant");
    // Attacked by a weaker Zombie (neither is destroyed by battle).
    let mut d = duel3(&[]);
    up(&mut d, 0, 0, skull_servant);
    up(&mut d, 0, 1, CELTIC);
    place(&mut d, 1, 0, getsu, Position::FaceUpDefense);
    place(&mut d, 1, 1, ryu, Position::FaceUpDefense);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    idle(&mut d);
    assert!(d.players[0].graveyard.contains(&skull_servant));
    attack(&mut d, 1, AttackTarget::Monster(1));
    idle(&mut d);
    assert!(d.players[0].graveyard.contains(&CELTIC), "a Warrior");
    // Not other Types.
    let mut d = duel3(&[]);
    up(&mut d, 0, 0, SILVER_FANG);
    place(&mut d, 1, 0, ryu, Position::FaceUpDefense);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    idle(&mut d);
    assert_eq!(card_at(&d, CardRef::monster(0, 0)), Some(SILVER_FANG));
}

#[test]
fn dark_magician_of_chaos_comes_with_dedication() {
    let dmoc = id("Dark Magician of Chaos");
    let dedication = id("Dedication through Light and Darkness");
    let mut d = duel3(&[dedication]);
    d.players[0].deck.insert(0, dmoc);
    up(&mut d, 0, 0, DARK_MAGICIAN);
    activate(&mut d, dedication, vec![CardRef::monster(0, 0)]);
    play_until(&mut d, |d| matches!(d.prompt().kind, PromptKind::Idle | PromptKind::Pick { .. }));
    if matches!(d.prompt().kind, PromptKind::Pick { .. }) {
        let first = d.pick_options()[0];
        d.apply(Action::Pick { card: first }).unwrap();
    }
    idle(&mut d);
    let z = d.players[0].monsters.iter().position(|m| m.as_ref().is_some_and(|m| m.card == dmoc)).expect("summoned");
    // It destroys by battle: the monster is banished.
    up(&mut d, 1, 0, CELTIC);
    to_battle(&mut d);
    attack(&mut d, z, AttackTarget::Monster(0));
    idle(&mut d);
    assert!(d.players[1].banished.contains(&CELTIC));
    // The End Phase: a Spell back from the GY.
    play_until(&mut d, |d| d.prompt().kind == PromptKind::ChooseTargets { source: CardRef::monster(0, z) });
    let g = grave_ref(&d, 0, dedication);
    act(&mut d, CardRef::monster(0, z), vec![g]);
    play_until(&mut d, main1_of(5));
    assert!(d.players[0].hand.contains(&dedication));
    // Leaving the field: banished.
    d.players[0].hand.push(DARK_HOLE);
    activate(&mut d, DARK_HOLE, vec![]);
    idle(&mut d);
    assert!(d.players[0].banished.contains(&dmoc));
    assert!(!d.players[0].graveyard.contains(&dmoc));
}

#[test]
fn gora_turtle_negates_spells_that_target_it() {
    let gora = id("Gora Turtle of Illusion");
    let mut d = duel(&[CHANGE_OF_HEART]);
    up(&mut d, 1, 0, gora);
    activate(&mut d, CHANGE_OF_HEART, vec![CardRef::monster(1, 0)]);
    idle(&mut d);
    assert_eq!(card_at(&d, CardRef::monster(1, 0)), Some(gora));
    // An opponent's Equip Spell on it is negated and destroyed; its
    // controller's own Spells still reach it.
    let mut d = duel(&[AXE]);
    up(&mut d, 1, 0, gora);
    activate(&mut d, AXE, vec![CardRef::monster(1, 0)]);
    idle(&mut d);
    assert!(d.players[0].spell_traps.iter().all(Option::is_none), "Axe destroyed");
    assert!(d.players[0].graveyard.contains(&AXE));
    let mut d = duel(&[AXE]);
    up(&mut d, 0, 0, gora);
    let base = d.atk(CardRef::monster(0, 0));
    activate(&mut d, AXE, vec![CardRef::monster(0, 0)]);
    idle(&mut d);
    assert_eq!(d.atk(CardRef::monster(0, 0)), base + 1000, "own Axe of Despair works");
}

#[test]
fn manticore_of_darkness_comes_back_in_the_end_phase() {
    let manticore = id("Manticore of Darkness");
    let mut d = duel(&[DARK_HOLE, SILVER_FANG]);
    up(&mut d, 0, 0, manticore);
    activate(&mut d, DARK_HOLE, vec![]);
    idle(&mut d);
    play_until(&mut d, |d| matches!(d.prompt().kind, PromptKind::ChooseTargets { .. }));
    let PromptKind::ChooseTargets { source } = d.prompt().kind else { unreachable!() };
    assert_eq!(source.loc, Location::Grave);
    let h = hand_ref(&d, 0, SILVER_FANG);
    act(&mut d, source, vec![h]);
    play_until(&mut d, |d| d.turn == 2);
    assert!(d.players[0].monsters.iter().flatten().any(|m| m.card == manticore));
}

#[test]
fn hand_traps_and_summoning_spells() {
    // Ultra Evolution Pill: a Reptile for a Dinosaur.
    let pill = id("Ultra Evolution Pill");
    let tyranno = id("Black Tyranno");
    let gagagigo = id("Giga Gagagigo");
    let mut d = duel(&[pill, tyranno]);
    up(&mut d, 0, 0, gagagigo);
    activate(&mut d, pill, vec![CardRef::monster(0, 0)]);
    play_until(&mut d, |d| matches!(d.prompt().kind, PromptKind::Idle | PromptKind::Pick { .. }));
    if matches!(d.prompt().kind, PromptKind::Pick { .. }) {
        let first = d.pick_options()[0];
        d.apply(Action::Pick { card: first }).unwrap();
    }
    idle(&mut d);
    assert!(d.players[0].monsters.iter().flatten().any(|m| m.card == tyranno));
    assert!(d.players[0].graveyard.contains(&gagagigo));
}

// ---------------------------------------------------------------- spells

#[test]
fn fuhma_shuriken_equips_ninjas_and_burns_when_it_leaves() {
    let shuriken = id("Fuhma Shuriken");
    let ninja = id("Strike Ninja");
    let mut d = duel(&[shuriken, DARK_HOLE]);
    up(&mut d, 0, 0, ninja);
    up(&mut d, 0, 1, CELTIC);
    assert_eq!(target_lists(&d, hand_ref(&d, 0, shuriken)), vec![vec![CardRef::monster(0, 0)]]);
    activate(&mut d, shuriken, vec![CardRef::monster(0, 0)]);
    idle(&mut d);
    assert_eq!(d.atk(CardRef::monster(0, 0)), 2400);
    activate(&mut d, DARK_HOLE, vec![]);
    idle(&mut d);
    assert_eq!(d.players[1].lp, 7300);
}

#[test]
fn wild_natures_release_adds_def_to_atk_then_destroys() {
    let wild = id("Wild Nature's Release");
    let mut d = duel(&[wild]);
    up(&mut d, 0, 0, SILVER_FANG);
    activate(&mut d, wild, vec![CardRef::monster(0, 0)]);
    idle(&mut d);
    assert_eq!(d.atk(CardRef::monster(0, 0)), 2000);
    play_until(&mut d, |d| d.turn == 2);
    assert!(d.players[0].graveyard.contains(&SILVER_FANG));
}

#[test]
fn ojama_delta_hurricane_needs_all_three_ojamas() {
    let hurricane = id("Ojama Delta Hurricane!!");
    let mut d = duel(&[hurricane]);
    up(&mut d, 0, 0, id("Ojama Yellow"));
    up(&mut d, 0, 1, id("Ojama Black"));
    up(&mut d, 1, 0, BEWD);
    assert!(!has_activation(&d, CardRef::hand(0, 0)), "Ojama Green is missing");
}

#[test]
fn chaos_end_and_chaos_greed_need_banished_cards() {
    let end = id("Chaos End");
    let greed = id("Chaos Greed");
    let mut d = duel(&[end, greed]);
    up(&mut d, 0, 0, CELTIC);
    up(&mut d, 1, 0, BEWD);
    d.players[0].banished = vec![SILVER_FANG; 6];
    assert!(!has_activation(&d, hand_ref(&d, 0, end)));
    d.players[0].banished.push(SILVER_FANG);
    activate(&mut d, end, vec![]);
    idle(&mut d);
    assert_eq!(d.players[0].monster_count() + d.players[1].monster_count(), 0);
    // Chaos Greed: no cards in the GY.
    assert!(!has_activation(&d, hand_ref(&d, 0, greed)));
    d.players[0].graveyard.clear();
    activate(&mut d, greed, vec![]);
    idle(&mut d);
    assert_eq!(d.players[0].hand.len(), 2);
}

#[test]
fn yellow_luster_shield_raises_your_def() {
    let shield = id("Yellow Luster Shield");
    let mut d = duel(&[]);
    face_up_st(&mut d, 0, 0, shield);
    up(&mut d, 0, 0, CELTIC);
    up(&mut d, 1, 0, CELTIC);
    assert_eq!(d.def(CardRef::monster(0, 0)), 1500);
    assert_eq!(d.def(CardRef::monster(1, 0)), 1200);
}

#[test]
fn dd_designator_banishes_the_declared_card_or_one_of_yours() {
    let designator = id("D.D. Designator");
    let mut d = duel(&[designator]);
    d.players[1].hand = vec![SILVER_FANG, CELTIC];
    activate(&mut d, designator, vec![]);
    play_until(&mut d, |d| matches!(d.prompt().kind, PromptKind::Declare { .. }));
    d.apply(Action::Declare { value: CELTIC }).unwrap();
    idle(&mut d);
    assert_eq!(d.players[1].banished, vec![CELTIC]);
    // A wrong guess: a random card of yours.
    let mut d = duel(&[designator, ELF]);
    d.players[1].hand = vec![SILVER_FANG];
    activate(&mut d, designator, vec![]);
    play_until(&mut d, |d| matches!(d.prompt().kind, PromptKind::Declare { .. }));
    d.apply(Action::Declare { value: CELTIC }).unwrap();
    idle(&mut d);
    assert_eq!(d.players[0].banished, vec![ELF]);
    assert_eq!(d.players[1].hand, vec![SILVER_FANG]);
}

#[test]
fn dd_borderline_stops_the_battle_phase_without_spells_in_the_gy() {
    let borderline = id("D.D. Borderline");
    let mut d = duel3(&[]);
    face_up_st(&mut d, 0, 0, borderline);
    up(&mut d, 0, 0, CELTIC);
    d.apply(Action::NextPhase).unwrap();
    assert_eq!(d.phase, Phase::End);
    let mut d = duel3(&[]);
    face_up_st(&mut d, 0, 0, borderline);
    d.players[0].graveyard = vec![POT];
    d.apply(Action::NextPhase).unwrap();
    assert_eq!(d.phase, Phase::Battle);
}

#[test]
fn recycle_returns_a_spell_to_the_bottom_of_the_deck() {
    let recycle = id("Recycle");
    let mut d = duel(&[]);
    face_up_st(&mut d, 0, 0, recycle);
    d.players[0].graveyard = vec![POT];
    play_until(&mut d, |d| d.turn == 3 && d.prompt().kind == PromptKind::ChooseTargets { source: CardRef::spell_trap(0, 0) });
    act(&mut d, CardRef::spell_trap(0, 0), vec![CardRef::grave(0, 0)]);
    play_until(&mut d, main1_of(3));
    assert_eq!(d.players[0].lp, 7700);
    assert_eq!(d.players[0].deck[0], POT);
}

#[test]
fn primal_seed_returns_two_banished_cards_with_an_envoy() {
    let seed = id("Primal Seed");
    let bls = id("Black Luster Soldier - Envoy of the Beginning");
    let mut d = duel(&[seed]);
    d.players[0].banished = vec![ELF, POT];
    assert!(!has_activation(&d, CardRef::hand(0, 0)));
    up(&mut d, 0, 0, bls);
    let b = |i| CardRef::new(0, Location::Banished, i);
    activate(&mut d, seed, vec![b(0), b(1)]);
    idle(&mut d);
    assert!(d.players[0].hand.contains(&ELF) && d.players[0].hand.contains(&POT));
}

#[test]
fn thunder_crash_and_gryphons_feather_duster_count_what_they_destroy() {
    let crash = id("Thunder Crash");
    let duster = id("Gryphon's Feather Duster");
    let mut d = duel(&[crash, duster]);
    up(&mut d, 0, 0, CELTIC);
    up(&mut d, 0, 1, ELF);
    up(&mut d, 1, 0, BEWD);
    set_card(&mut d, 0, 2, MIRROR_FORCE);
    face_up_st(&mut d, 0, 3, id("Stumbling"));
    activate(&mut d, crash, vec![]);
    idle(&mut d);
    assert_eq!(d.players[1].lp, 7400);
    assert_eq!(d.players[0].monster_count(), 0);
    activate(&mut d, duster, vec![]);
    idle(&mut d);
    assert_eq!(d.players[0].lp, 9000);
}

#[test]
fn dimension_distortion_and_dimension_fusion_summon_banished_monsters() {
    let distortion = id("Dimension Distortion");
    let mut d = duel(&[distortion]);
    d.players[1].banished = vec![BEWD];
    activate(&mut d, distortion, vec![CardRef::new(1, Location::Banished, 0)]);
    idle(&mut d);
    assert_eq!(card_at(&d, CardRef::monster(0, 2)), Some(BEWD));

    let fusion = id("Dimension Fusion");
    let mut d = duel(&[fusion]);
    d.players[0].banished = vec![CELTIC, ELF];
    d.players[1].banished = vec![BEWD];
    activate(&mut d, fusion, vec![]);
    idle(&mut d);
    assert_eq!(d.players[0].lp, 6000);
    assert_eq!(d.players[0].monster_count(), 2);
    assert_eq!(d.players[1].monster_count(), 1);
}

#[test]
fn reload_redraws_the_hand() {
    let reload = id("Reload");
    let mut d = duel(&[reload, CELTIC, ELF, BEWD]);
    activate(&mut d, reload, vec![]);
    idle(&mut d);
    assert_eq!(d.players[0].hand.len(), 3);
    assert_eq!(d.players[0].graveyard, vec![reload]);
}

#[test]
fn stray_lambs_summons_two_tokens_and_no_more() {
    let lambs = id("Stray Lambs");
    let mut d = duel(&[lambs, CELTIC]);
    activate(&mut d, lambs, vec![]);
    idle(&mut d);
    let tokens: Vec<&FieldCard> = d.players[0].monsters.iter().flatten().collect();
    assert_eq!(tokens.len(), 2);
    assert!(tokens.iter().all(|m| m.card == 60764582 && m.position == Position::FaceUpDefense));
    let legal = d.legal_actions();
    assert!(!legal.iter().any(|a| matches!(a, Action::NormalSummon { .. })));
    assert!(legal.iter().any(|a| matches!(a, Action::SetMonster { .. })));
    // Not after a summon.
    let mut d = duel(&[CELTIC, lambs]);
    summon(&mut d, CELTIC);
    idle(&mut d);
    assert!(!has_activation(&d, hand_ref(&d, 0, lambs)));
}

#[test]
fn smashing_ground_destroys_the_highest_def() {
    let smash = id("Smashing Ground");
    let mut d = duel(&[smash]);
    up(&mut d, 1, 0, CELTIC);
    up(&mut d, 1, 1, ELF);
    place(&mut d, 1, 2, BEWD, Position::FaceDownDefense);
    activate(&mut d, smash, vec![]);
    idle(&mut d);
    assert!(d.players[1].graveyard.contains(&ELF));
    assert_eq!(d.players[1].monster_count(), 2);
}

#[test]
fn salvage_returns_two_water_monsters() {
    let salvage = id("Salvage");
    let torpedo = id("Torpedo Fish");
    let lekunga = id("Lekunga");
    let mut d = duel(&[salvage]);
    d.players[0].graveyard = vec![torpedo, lekunga, id("Cannonball Spear Shellfish")];
    let lists = target_lists(&d, CardRef::hand(0, 0));
    assert!(lists.iter().all(|t| !t.contains(&CardRef::grave(0, 1))), "Lekunga has 1700 ATK");
    activate(&mut d, salvage, vec![CardRef::grave(0, 0), CardRef::grave(0, 2)]);
    idle(&mut d);
    assert_eq!(d.players[0].hand.len(), 2);
}

#[test]
fn earth_chant_needs_exact_levels() {
    let chant = id("Earth Chant");
    let mut d = duel(&[chant, PERFORMANCE_OF_SWORD, CELTIC, CELTIC]);
    let lists = target_lists(&d, CardRef::hand(0, 0));
    assert!(lists.is_empty(), "two Level 4s make 8, not 6");
    d.players[0].hand.push(BASIC_INSECT);
    let lists = target_lists(&d, CardRef::hand(0, 0));
    assert!(!lists.is_empty());
    let t = lists[0].clone();
    activate(&mut d, chant, t);
    idle(&mut d);
    assert!(d.players[0].monsters.iter().flatten().any(|m| m.card == PERFORMANCE_OF_SWORD));
}

#[test]
fn jade_insect_whistle_puts_an_insect_on_top() {
    let whistle = id("Jade Insect Whistle");
    let mut d = duel(&[whistle]);
    d.players[1].deck.insert(0, PETIT_MOTH);
    activate(&mut d, whistle, vec![]);
    play_until(&mut d, |d| matches!(d.prompt().kind, PromptKind::Idle | PromptKind::Pick { .. }));
    if matches!(d.prompt().kind, PromptKind::Pick { .. }) {
        assert_eq!(d.prompt().player, 1);
        let first = d.pick_options()[0];
        d.apply(Action::Pick { card: first }).unwrap();
    }
    idle(&mut d);
    assert_eq!(d.players[1].deck.last(), Some(&PETIT_MOTH));
}

// ----------------------------------------------------------------- traps

#[test]
fn big_burn_banishes_the_gy_monsters_a_spell_targets() {
    let burn = id("Big Burn");
    let mut d = duel(&[REBORN]);
    d.players[0].graveyard = vec![BEWD];
    d.players[1].graveyard = vec![CELTIC];
    set_card(&mut d, 1, 0, burn);
    activate(&mut d, REBORN, vec![CardRef::grave(0, 0)]);
    assert_eq!(d.prompt().player, 1);
    act(&mut d, CardRef::spell_trap(1, 0), vec![]);
    idle(&mut d);
    assert_eq!(d.players[0].monster_count(), 0);
    assert_eq!(d.players[0].banished, vec![BEWD]);
    assert_eq!(d.players[1].banished, vec![CELTIC]);
}

#[test]
fn blasting_the_ruins_needs_thirty_cards_in_the_gy() {
    let ruins = id("Blasting the Ruins");
    let mut d = duel(&[]);
    set_card(&mut d, 0, 0, ruins);
    d.players[0].graveyard = vec![SILVER_FANG; 29];
    assert!(!has_activation(&d, CardRef::spell_trap(0, 0)));
    d.players[0].graveyard.push(SILVER_FANG);
    act(&mut d, CardRef::spell_trap(0, 0), vec![]);
    idle(&mut d);
    assert_eq!(d.players[1].lp, 5000);
}

#[test]
fn cursed_seal_negates_a_spell_and_forbids_its_name() {
    let seal = id("Cursed Seal of the Forbidden Spell");
    let mut d = duel(&[DARK_HOLE, DARK_HOLE]);
    up(&mut d, 1, 0, BEWD);
    set_card(&mut d, 1, 0, seal);
    d.players[1].hand = vec![POT];
    activate(&mut d, DARK_HOLE, vec![]);
    assert_eq!(d.prompt().player, 1);
    act(&mut d, CardRef::spell_trap(1, 0), vec![CardRef::hand(1, 0)]);
    idle(&mut d);
    assert_eq!(card_at(&d, CardRef::monster(1, 0)), Some(BEWD));
    assert!(!has_activation(&d, hand_ref(&d, 0, DARK_HOLE)));
}

#[test]
fn tower_of_babel_burns_the_fourth_spell() {
    let babel = id("Tower of Babel");
    let mut d = duel(&[POT, POT, POT, POT]);
    face_up_st(&mut d, 1, 0, babel);
    for _ in 0..3 {
        activate(&mut d, POT, vec![]);
        idle(&mut d);
    }
    assert_eq!(d.players[1].spell_traps[0].as_ref().unwrap().counter, 3);
    assert_eq!(d.players[0].lp, 8000);
    activate(&mut d, POT, vec![]);
    idle(&mut d);
    assert_eq!(d.players[0].lp, 5000);
    assert!(d.players[1].graveyard.contains(&babel));
}

#[test]
fn curse_of_darkness_burns_whoever_activates_a_spell() {
    let curse = id("Curse of Darkness");
    let mut d = duel(&[POT]);
    face_up_st(&mut d, 1, 0, curse);
    activate(&mut d, POT, vec![]);
    idle(&mut d);
    assert_eq!(d.players[0].lp, 7000);
    assert_eq!(d.players[1].lp, 8000);
}

#[test]
fn spatial_collapse_caps_the_field_at_five_cards() {
    let collapse = id("Spatial Collapse");
    let mut d = duel(&[CELTIC, DARK_HOLE]);
    face_up_st(&mut d, 1, 0, collapse);
    for z in 0..4 {
        up(&mut d, 0, z, SILVER_FANG);
    }
    assert!(d.legal_actions().iter().any(|a| matches!(a, Action::NormalSummon { .. })));
    set_card(&mut d, 0, 0, MIRROR_FORCE);
    let legal = d.legal_actions();
    assert!(!legal.iter().any(|a| matches!(a, Action::NormalSummon { .. } | Action::SetSpellTrap { .. })));
    assert!(!has_activation(&d, hand_ref(&d, 0, DARK_HOLE)));
    // It can't be activated with more than 5.
    let mut d = duel(&[]);
    set_card(&mut d, 1, 0, collapse);
    for z in 0..5 {
        up(&mut d, 0, z, SILVER_FANG);
    }
    set_card(&mut d, 0, 0, MIRROR_FORCE);
    d.turn = 3;
    d.set_full_chain(1, true);
    d.apply(Action::NextPhase).unwrap();
    assert!(!has_activation(&d, CardRef::spell_trap(1, 0)));
}

#[test]
fn chain_disappearance_banishes_a_weak_summon_and_its_namesakes() {
    let chain = id("Chain Disappearance");
    let mut d = duel(&[KURIBOH, KURIBOH]);
    d.players[0].deck.push(KURIBOH);
    set_card(&mut d, 1, 0, chain);
    summon(&mut d, KURIBOH);
    play_until(&mut d, |d| has_activation(d, CardRef::spell_trap(1, 0)));
    act(&mut d, CardRef::spell_trap(1, 0), vec![]);
    idle(&mut d);
    assert_eq!(d.players[0].banished, vec![KURIBOH; 3]);
    assert!(!d.players[0].hand.contains(&KURIBOH));
}

#[test]
fn zero_gravity_switches_every_face_up_monster() {
    let zero = id("Zero Gravity");
    let mut d = duel(&[]);
    set_card(&mut d, 0, 0, zero);
    up(&mut d, 0, 0, CELTIC);
    place(&mut d, 1, 0, ELF, Position::FaceUpDefense);
    place(&mut d, 1, 1, BEWD, Position::FaceDownDefense);
    act(&mut d, CardRef::spell_trap(0, 0), vec![]);
    idle(&mut d);
    assert_eq!(monster(&d, 0, 0).position, Position::FaceUpDefense);
    assert_eq!(monster(&d, 1, 0).position, Position::FaceUpAttack);
    assert_eq!(monster(&d, 1, 1).position, Position::FaceDownDefense);
}

#[test]
fn dark_mirror_force_banishes_defense_position_monsters() {
    let dmf = id("Dark Mirror Force");
    let mut d = duel3(&[]);
    up(&mut d, 0, 0, CELTIC);
    place(&mut d, 0, 1, ELF, Position::FaceUpDefense);
    place(&mut d, 0, 2, BEWD, Position::FaceDownDefense);
    set_card(&mut d, 1, 0, dmf);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Direct);
    act(&mut d, CardRef::spell_trap(1, 0), vec![]);
    idle(&mut d);
    assert_eq!(d.players[0].banished.len(), 2);
    assert_eq!(card_at(&d, CardRef::monster(0, 0)), Some(CELTIC));
}

#[test]
fn energy_drain_counts_the_opponents_hand() {
    let drain = id("Energy Drain");
    let mut d = duel(&[]);
    set_card(&mut d, 0, 0, drain);
    up(&mut d, 0, 0, CELTIC);
    d.players[1].hand = vec![SILVER_FANG; 3];
    act(&mut d, CardRef::spell_trap(0, 0), vec![CardRef::monster(0, 0)]);
    idle(&mut d);
    assert_eq!(d.atk(CardRef::monster(0, 0)), 2000);
    assert_eq!(d.def(CardRef::monster(0, 0)), 1800);
}

#[test]
fn destruction_ring_hurts_both_players() {
    let ring = id("Destruction Ring");
    let mut d = duel(&[]);
    set_card(&mut d, 0, 0, ring);
    up(&mut d, 0, 0, CELTIC);
    act(&mut d, CardRef::spell_trap(0, 0), vec![CardRef::monster(0, 0)]);
    idle(&mut d);
    assert_eq!((d.players[0].lp, d.players[1].lp), (7000, 7000));
}

#[test]
fn fiends_hand_mirror_moves_a_spell_to_another_spell_trap() {
    let mirror = id("Fiend's Hand Mirror");
    let mut d = duel(&[MST]);
    set_card(&mut d, 1, 0, MIRROR_FORCE);
    set_card(&mut d, 1, 1, mirror);
    set_card(&mut d, 0, 0, DARK_HOLE);
    activate(&mut d, MST, vec![CardRef::spell_trap(1, 0)]);
    assert_eq!(d.prompt().player, 1);
    act(&mut d, CardRef::spell_trap(1, 1), vec![CardRef::spell_trap(0, 0)]);
    idle(&mut d);
    assert_eq!(card_at(&d, CardRef::spell_trap(1, 0)), Some(MIRROR_FORCE));
    assert!(d.players[0].graveyard.contains(&DARK_HOLE));
}

#[test]
fn compulsory_evacuation_device_returns_a_monster() {
    let device = id("Compulsory Evacuation Device");
    let mut d = duel(&[]);
    set_card(&mut d, 0, 0, device);
    up(&mut d, 1, 0, BEWD);
    act(&mut d, CardRef::spell_trap(0, 0), vec![CardRef::monster(1, 0)]);
    idle(&mut d);
    assert!(d.players[1].hand.contains(&BEWD));
}

#[test]
fn a_hero_emerges_summons_a_random_hand_monster() {
    let hero = id("A Hero Emerges");
    let mut d = duel3(&[]);
    up(&mut d, 0, 0, CELTIC);
    set_card(&mut d, 1, 0, hero);
    d.players[1].hand = vec![BEWD];
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Direct);
    act(&mut d, CardRef::spell_trap(1, 0), vec![]);
    idle(&mut d);
    assert!(d.players[1].monsters.iter().flatten().any(|m| m.card == BEWD));
    // A Spell goes to the GY.
    let mut d = duel3(&[]);
    up(&mut d, 0, 0, CELTIC);
    set_card(&mut d, 1, 0, hero);
    d.players[1].hand = vec![POT];
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Direct);
    act(&mut d, CardRef::spell_trap(1, 0), vec![]);
    idle(&mut d);
    assert!(d.players[1].graveyard.contains(&POT));
}

#[test]
fn self_destruct_button_ends_the_duel_in_a_draw() {
    let button = id("Self-Destruct Button");
    let mut d = duel(&[]);
    set_card(&mut d, 0, 0, button);
    d.players[0].lp = 1500;
    assert!(!has_activation(&d, CardRef::spell_trap(0, 0)));
    d.players[0].lp = 1000;
    act(&mut d, CardRef::spell_trap(0, 0), vec![]);
    play_until(&mut d, |d| d.result.is_some());
    assert_eq!(d.result, Some(DuelResult::Draw));
}

#[test]
fn begone_knave_and_robbin_zombie_answer_battle_damage() {
    let knave = id("Begone, Knave!");
    let robbin = id("Robbin' Zombie");
    let mut d = duel3(&[]);
    up(&mut d, 0, 0, CELTIC);
    face_up_st(&mut d, 0, 0, robbin);
    face_up_st(&mut d, 1, 0, knave);
    let deck = d.players[1].deck.len();
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Direct);
    idle(&mut d);
    assert!(d.players[0].hand.contains(&CELTIC));
    assert_eq!(d.players[1].deck.len(), deck - 1);
    assert_eq!(d.players[1].graveyard, vec![SILVER_FANG]);
}

#[test]
fn dna_transplant_changes_every_attribute() {
    let dna = id("DNA Transplant");
    let mut d = duel(&[]);
    set_card(&mut d, 0, 0, dna);
    up(&mut d, 0, 0, CELTIC);
    up(&mut d, 1, 0, BEWD);
    act(&mut d, CardRef::spell_trap(0, 0), vec![]);
    play_until(&mut d, |d| matches!(d.prompt().kind, PromptKind::Declare { .. }));
    // ATTRIBUTES: dark, earth, fire, light, water, wind.
    d.apply(Action::Declare { value: 4 }).unwrap();
    idle(&mut d);
    assert_eq!(d.attribute_of(CardRef::monster(0, 0)).as_deref(), Some("water"));
    assert_eq!(d.attribute_of(CardRef::monster(1, 0)).as_deref(), Some("water"));
}

#[test]
fn trap_jammer_negates_a_trap_in_the_battle_phase() {
    let jammer = id("Trap Jammer");
    let mut d = duel3(&[]);
    up(&mut d, 0, 0, CELTIC);
    set_card(&mut d, 0, 0, jammer);
    set_card(&mut d, 1, 0, MIRROR_FORCE);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Direct);
    act(&mut d, CardRef::spell_trap(1, 0), vec![]);
    assert_eq!(d.prompt().player, 0);
    act(&mut d, CardRef::spell_trap(0, 0), vec![]);
    idle(&mut d);
    assert_eq!(card_at(&d, CardRef::monster(0, 0)), Some(CELTIC));
    assert!(d.players[1].graveyard.contains(&MIRROR_FORCE));
    assert_eq!(d.players[1].lp, 6600);
}

#[test]
fn invader_of_darkness_stops_the_opponents_quick_play_spells() {
    let invader = id("Invader of Darkness");
    let mut d = duel(&[MST, POT]);
    set_card(&mut d, 1, 0, MIRROR_FORCE);
    assert!(has_activation(&d, hand_ref(&d, 0, MST)));
    up(&mut d, 1, 0, invader);
    assert!(!has_activation(&d, hand_ref(&d, 0, MST)));
    assert!(has_activation(&d, hand_ref(&d, 0, POT)));
    // Its controller's own still work.
    let mut d = duel(&[MST]);
    up(&mut d, 0, 0, invader);
    set_card(&mut d, 1, 0, MIRROR_FORCE);
    assert!(has_activation(&d, hand_ref(&d, 0, MST)));
}
