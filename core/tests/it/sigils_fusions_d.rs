//! Rogue: fused relics, second part: Spell Counter Engine, Dimensional
//! Sovereign, Legacy of the Sword, Cyclone Crown, Heavenly Court, Labyrinth
//! Bastion, Undying Legion and Destiny Draw. Against the real card database
//! and sigil data.
#![allow(dead_code)]

use std::sync::OnceLock;

use duel_core::engine::PromptKind;
use duel_core::rogue::*;
use duel_core::state::FieldCard;
use duel_core::*;

const DB_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/data/cards/cards.db");
const ROGUE_DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/data/rogue");

const SILVER_FANG: CardId = 90357090; // EARTH beast normal L3 1200/800
const CELTIC: CardId = 91152256; // EARTH warrior normal L4 1400/1200
const BEWD: CardId = 89631139; // LIGHT dragon normal L8 3000/2500
const LIBRARY: CardId = 70791313; // Royal Magical Library, 0/2000, holds 3 Spell Counters
const ARMORED_ZOMBIE: CardId = 20277860; // Zombie L3 1500/0
const SKULL_SERVANT: CardId = 32274490; // Zombie L1 300/200
const HARPIE_LADY: CardId = 76812113; // WIND L4 1300/1400
const SHINING_ANGEL: CardId = 95956346; // Fairy L4 1400/800
const WINGWEAVER: CardId = 31447217; // Fairy L7 2750/2400
const SANCTUARY: CardId = 56433456; // The Sanctuary in the Sky
const DIAN_KETO: CardId = 84257639; // gain 1,000 LP
const AXE: CardId = 40619825; // Axe of Despair, +1,000 ATK
const DARK_HOLE: CardId = 53129443;
const SUMMONED_SKULL: CardId = 70781052; // L6 2500/1200
const LEGENDARY_SWORD: CardId = 61854111; // Warriors only, +300

fn db() -> CardDb {
    static DB: OnceLock<CardDb> = OnceLock::new();
    DB.get_or_init(|| CardDb::load(DB_PATH).unwrap()).clone()
}

fn data() -> RogueData {
    RogueData::load(ROGUE_DIR).unwrap()
}

/// A new duel, player 0 first and playing `deck`, each side holding its
/// `sigils` (their stat boosts and start effects); Celtics for player 1.
fn fresh(sigils: [&[&str]; 2], deck: Vec<CardId>) -> Duel {
    let data = data();
    let cards: [Vec<SigilCard>; 2] = sigils.map(|s| s.iter().filter_map(|id| data.sigil(id).unwrap().duel_card()).collect());
    let boosts: [Vec<StatBoost>; 2] = sigils.map(|s| s.iter().flat_map(|id| data.sigil(id).unwrap().boosts()).collect());
    let cfg = DuelConfig { seed: 0, first_player: 0, sigils: cards, boosts, ..Default::default() };
    Duel::new(db(), [deck, vec![CELTIC; 40]], cfg).unwrap().0
}

/// A 40-card Deck: `cards`, then Silver Fangs.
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

/// `p` activates the card `id` in their hand with `targets`, then play
/// settles.
fn play(d: &mut Duel, p: PlayerId, id: CardId, targets: Vec<CardRef>) -> Vec<Event> {
    let idx = d.players[p].hand.iter().position(|&c| c == id).unwrap();
    let mut ev = d.apply(Action::Activate { source: CardRef::hand(p, idx), targets }).unwrap();
    ev.extend(settle(d, true));
    ev
}

fn to_battle(d: &mut Duel) {
    while d.phase != Phase::Battle {
        d.apply(Action::NextPhase).unwrap();
    }
}

/// The turn player's monster in zone `from` attacks the other player's in
/// zone `to` (or directly), then play settles.
fn attack(d: &mut Duel, from: usize, to: Option<usize>) -> Vec<Event> {
    to_battle(d);
    let target = to.map_or(AttackTarget::Direct, AttackTarget::Monster);
    let mut ev = d.apply(Action::Attack { attacker: from, target }).unwrap();
    ev.extend(settle(d, true));
    ev
}

fn can_attack(d: &Duel, from: usize) -> bool {
    d.legal_actions().iter().any(|a| matches!(a, Action::Attack { attacker, .. } if *attacker == from))
}

/// Normal Summon `id` from player 0's hand (with the Tributes the first
/// such action offers), then settle.
fn summon(d: &mut Duel, id: CardId) -> Vec<Event> {
    let idx = d.players[0].hand.iter().position(|&c| c == id).unwrap();
    let a = d
        .legal_actions()
        .into_iter()
        .find(|a| matches!(a, Action::NormalSummon { hand_idx, .. } if *hand_idx == idx))
        .expect("it can be Normal Summoned");
    let mut ev = d.apply(a).unwrap();
    ev.extend(settle(d, true));
    ev
}

/// Plays on (passing, and using sigil effects) until Main Phase 1 of `turn`.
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

fn count(cards: &[CardId], id: CardId) -> usize {
    cards.iter().filter(|&&c| c == id).count()
}

fn zone_of(d: &Duel, p: PlayerId, id: CardId) -> usize {
    d.players[p].monsters.iter().position(|m| m.as_ref().is_some_and(|m| m.card == id)).unwrap()
}

// ------------------------------------------------------------------ data

#[test]
fn the_fusions_fuse_from_their_pieces() {
    let data = data();
    let recipes: [(&str, u32, &[&str]); 8] = [
        ("spell_counter_engine", 280, &["spell_provider", "counterweight", "arcane_resonance"]),
        ("dimensional_sovereign", 260, &["exile_standard", "omni_banishment", "ghost_destruction"]),
        ("legacy_of_the_sword", 280, &["armory_aid", "ultimate_armory", "inherited_blade"]),
        ("cyclone_crown", 155, &["gale_orb", "tailwind"]),
        ("heavenly_court", 260, &["silver_halo", "sanctuary_hymn", "herald_of_heaven"]),
        ("labyrinth_bastion", 145, &["shield_bash", "patient_guardian", "anime_rule_1"]),
        ("undying_legion", 170, &["zombies_bargain", "zombie_crystal", "restless_dead"]),
        ("destiny_draw", 100, &["set_it_up", "millennium_eye"]),
    ];
    for (id, price, pieces) in recipes {
        let s = data.sigil(id).unwrap_or_else(|| panic!("no sigil {id}"));
        assert_eq!(s.price, price, "{id}");
        assert!(s.is_fusion(), "{id}");
        assert_eq!(s.fusion, pieces.iter().map(|p| p.to_string()).collect::<Vec<_>>(), "{id}");
    }
}

// ------------------------------------------------------------------ Spell Counter Engine

/// Upstream: up to 2 Spell Counters in your Standby Phase (one card that
/// can hold them gets them without a prompt), +200 ATK each. Here: the same.
#[test]
fn spell_counter_engine_places_two_counters_a_standby() {
    let mut d = duel([&["spell_counter_engine"], &[]], &[], &[SILVER_FANG; 10]);
    up(&mut d, 0, 0, LIBRARY);
    up(&mut d, 0, 1, CELTIC);
    play_to_main1(&mut d, 5);
    assert_eq!(d.players[0].monsters[0].as_ref().unwrap().spell_counters, 2);
    assert_eq!(d.atk(m(0, 1)), 1400 + 2 * 200);
}

// ------------------------------------------------------------------ Dimensional Sovereign

/// Upstream: +100 ATK per banished card (either player's, any kind); a Deck
/// banish in your Standby Phase; a GY banish on battle damage; one of your
/// banished monsters back in your End Phase. Here: the same.
#[test]
fn dimensional_sovereign_counts_every_banished_card() {
    let mut d = duel([&["dimensional_sovereign"], &[]], &[], &[SILVER_FANG; 10]);
    up(&mut d, 0, 0, CELTIC);
    d.players[0].banished = vec![DARK_HOLE, SILVER_FANG];
    d.players[1].banished = vec![AXE];
    assert_eq!(d.atk(m(0, 0)), 1400 + 300);
}

#[test]
fn dimensional_sovereign_brings_a_banished_monster_back_in_the_end_phase() {
    let mut d = duel([&["dimensional_sovereign"], &[]], &[], &[SILVER_FANG; 10]);
    d.players[0].banished = vec![BEWD];
    play_to_main1(&mut d, 4);
    assert_eq!(on_field(&d, 0), vec![BEWD]);
    assert!(d.players[0].banished.is_empty());
}

#[test]
fn dimensional_sovereign_banishes_from_the_deck_and_the_grave() {
    let mut d = duel([&["dimensional_sovereign"], &[]], &[], &[SILVER_FANG; 10]);
    play_to_main1(&mut d, 5);
    assert_eq!(d.players[0].banished.len(), 1, "one from the Deck in the Standby Phase");
    up(&mut d, 0, 0, CELTIC);
    d.players[1].graveyard.push(DARK_HOLE);
    attack(&mut d, 0, None);
    assert!(d.players[1].banished.contains(&DARK_HOLE), "a card, not only a monster");
}

// ------------------------------------------------------------------ Legacy of the Sword

/// Upstream: Armory Aid's start; each Equip Spell of a monster that leaves
/// the field may move to another monster it can equip; 2 or more Equip
/// Spells give a second attack and effect immunity. Here: the same.
#[test]
fn legacy_of_the_sword_empowers_a_twice_equipped_monster() {
    let d = fresh([&["legacy_of_the_sword"], &[]], deck(&[AXE]));
    assert!(d.players[0].hand.contains(&AXE));

    let mut d = duel([&["legacy_of_the_sword"], &[]], &[AXE, AXE, DARK_HOLE], &[SILVER_FANG; 10]);
    up(&mut d, 0, 0, CELTIC);
    up(&mut d, 1, 0, CELTIC);
    play(&mut d, 0, AXE, vec![m(0, 0)]);
    play(&mut d, 0, AXE, vec![m(0, 0)]);
    play(&mut d, 0, DARK_HOLE, vec![]);
    assert_eq!(on_field(&d, 0), vec![CELTIC], "not destroyed by card effects");
    assert!(on_field(&d, 1).is_empty());
    attack(&mut d, 0, None);
    assert!(can_attack(&d, 0), "a second attack");
}

#[test]
fn legacy_of_the_sword_moves_the_equip_spells_on() {
    let mut d = duel([&["legacy_of_the_sword"], &[]], &[AXE], &[SILVER_FANG; 10]);
    up(&mut d, 0, 0, CELTIC);
    up(&mut d, 0, 1, SILVER_FANG);
    play(&mut d, 0, AXE, vec![m(0, 0)]);
    play_to_main1(&mut d, 4);
    up(&mut d, 1, 0, BEWD);
    attack(&mut d, 0, Some(0));
    assert_eq!(on_field(&d, 0), vec![SILVER_FANG]);
    assert_eq!(d.atk(m(0, 1)), 1200 + 1000, "the Axe went on");
}

// ------------------------------------------------------------------ Cyclone Crown

/// Upstream: WIND +400 ATK; on a WIND Normal or Flip Summon, return any card
/// the opponent controls to the hand; an attack on your only monster, a
/// WIND one, may become a direct attack. Here: the same.
#[test]
fn cyclone_crown_bounces_on_a_wind_summon() {
    let mut d = duel([&["cyclone_crown"], &[]], &[HARPIE_LADY], &[SILVER_FANG; 10]);
    up(&mut d, 1, 0, BEWD);
    summon(&mut d, HARPIE_LADY);
    assert!(on_field(&d, 1).is_empty());
    assert!(d.players[1].hand.contains(&BEWD));
    assert_eq!(d.atk(m(0, zone_of(&d, 0, HARPIE_LADY))), 1300 + 400);
}

#[test]
fn cyclone_crown_turns_an_attack_on_a_lone_wind_monster_direct() {
    let mut d = duel([&["cyclone_crown"], &[]], &[], &[SILVER_FANG; 10]);
    up(&mut d, 0, 0, HARPIE_LADY);
    play_to_main1(&mut d, 4);
    up(&mut d, 1, 0, BEWD);
    attack(&mut d, 0, Some(0));
    assert_eq!(on_field(&d, 0), vec![HARPIE_LADY], "it wasn't attacked");
    assert_eq!(d.players[0].lp, 8000 - 3000);
}

// ------------------------------------------------------------------ Heavenly Court

/// Upstream: the Sanctuary placed at the start; each LP gain burns the
/// opponent as much and gives your Fairies as much ATK this turn; Herald of
/// Heaven once per turn. Here: the same.
#[test]
fn heavenly_court_places_the_sanctuary() {
    let d = fresh([&["heavenly_court"], &[]], deck(&[SANCTUARY]));
    assert_eq!(d.players[0].field_zone.as_ref().map(|f| f.card), Some(SANCTUARY));
}

#[test]
fn heavenly_court_turns_lp_gains_into_damage_and_atk() {
    let mut d = duel([&["heavenly_court"], &[]], &[DIAN_KETO], &[SILVER_FANG; 10]);
    up(&mut d, 0, 0, SHINING_ANGEL);
    play(&mut d, 0, DIAN_KETO, vec![]);
    assert_eq!(d.players[0].lp, 9000);
    assert_eq!(d.players[1].lp, 7000);
    assert_eq!(d.atk(m(0, 0)), 1400 + 1000);
    play_to_main1(&mut d, 4);
    assert_eq!(d.atk(m(0, 0)), 1400, "until the end of the turn");
}

#[test]
fn heavenly_court_calls_a_high_level_fairy_each_turn() {
    let mut d = duel([&["heavenly_court"], &[]], &[], &[WINGWEAVER, WINGWEAVER, SILVER_FANG]);
    d.players[0].field_zone = Some(FieldCard::new(SANCTUARY, Position::FaceUpAttack, 0));
    up(&mut d, 0, 0, SHINING_ANGEL);
    up(&mut d, 0, 1, SHINING_ANGEL);
    let use_it = |d: &mut Duel| {
        let a = d.legal_actions().into_iter().find(|a| matches!(a, Action::Activate { source, .. } if source.loc == Location::Sigil));
        a.map(|a| {
            d.apply(a).unwrap();
            settle(d, true);
        })
    };
    assert!(use_it(&mut d).is_some());
    assert_eq!(count(&on_field(&d, 0), WINGWEAVER), 1);
    assert!(use_it(&mut d).is_none(), "once per turn");
}

// ------------------------------------------------------------------ Labyrinth Bastion

/// Upstream: Defense Position monsters attack with their DEF; Normal
/// Summons in face-up Defense Position; +600 DEF; half the battle damage
/// dealt this turn healed in your End Phase. Here: the same.
#[test]
fn labyrinth_bastion_attacks_from_defense_and_heals_half() {
    let mut d = duel([&["labyrinth_bastion"], &[]], &[], &[SILVER_FANG; 10]);
    d.players[0].monsters[0] = Some(FieldCard::new(CELTIC, Position::FaceUpDefense, 0));
    assert_eq!(d.def(m(0, 0)), 1200 + 600);
    to_battle(&mut d);
    assert!(can_attack(&d, 0));
    attack(&mut d, 0, None);
    assert_eq!(d.players[1].lp, 8000 - 1800);
    play_to_main1(&mut d, 4);
    assert_eq!(d.players[0].lp, 8000 + 900);
}

// ------------------------------------------------------------------ Undying Legion

/// Upstream: Zombies +1,200 ATK; a random Zombie from the GY in your Standby
/// Phase (any field, Attack Position); once per turn a Zombie destroyed by
/// battle comes back at the end of the Battle Phase; LP gains halved. Here:
/// the same.
#[test]
fn undying_legion_revives_zombies() {
    let mut d = duel([&["undying_legion"], &[]], &[DIAN_KETO], &[SILVER_FANG; 10]);
    up(&mut d, 0, 0, ARMORED_ZOMBIE);
    assert_eq!(d.atk(m(0, 0)), 1500 + 1200);
    play(&mut d, 0, DIAN_KETO, vec![]);
    assert_eq!(d.players[0].lp, 8500, "halved");

    play_to_main1(&mut d, 4);
    up(&mut d, 1, 0, BEWD);
    up(&mut d, 1, 1, BEWD);
    d.players[1].monsters[1].as_mut().unwrap().placed_turn = 0;
    attack(&mut d, 0, Some(0));
    assert!(on_field(&d, 0).is_empty(), "destroyed");
    while d.phase == Phase::Battle {
        d.apply(Action::NextPhase).unwrap();
        settle(&mut d, true);
    }
    assert_eq!(on_field(&d, 0), vec![ARMORED_ZOMBIE], "back at the end of the Battle Phase");

    d.players[0].graveyard.push(SKULL_SERVANT);
    play_to_main1(&mut d, 5);
    assert!(on_field(&d, 0).contains(&SKULL_SERVANT), "from the GY in the Standby Phase");
}

// ------------------------------------------------------------------ Destiny Draw

/// Upstream: 2 more cards in the opening hand; once per Duel, a card of
/// your choice instead of the normal draw. Here: the same.
#[test]
fn destiny_draw_widens_the_opening_hand() {
    let plain = fresh([&[], &[]], deck(&[])).players[0].hand.len();
    assert_eq!(fresh([&["destiny_draw"], &[]], deck(&[])).players[0].hand.len(), plain + 2);
}

/// Plays on, using no sigil, until the Draw Phase of `turn` (its effects
/// not yet started).
fn to_draw_phase(d: &mut Duel, turn: u32) {
    for _ in 0..500 {
        if d.turn == turn && d.phase == Phase::Draw {
            return;
        }
        let legal = d.legal_actions();
        let a = legal
            .iter()
            .find(|a| matches!(a, Action::Pick { .. }))
            .cloned()
            .or_else(|| legal.contains(&Action::Pass).then_some(Action::Pass))
            .or_else(|| legal.contains(&Action::NextPhase).then_some(Action::NextPhase))
            .unwrap_or_else(|| legal[0].clone());
        d.apply(a).unwrap();
    }
    panic!("never reached turn {turn}");
}

#[test]
fn destiny_draw_picks_the_draw_once() {
    let mut d = duel([&["destiny_draw"], &[]], &[], &[BEWD, CELTIC, CELTIC, CELTIC, CELTIC]);
    to_draw_phase(&mut d, 5);
    let offered = |d: &Duel| d.legal_actions().into_iter().find(|a| matches!(a, Action::Activate { source, .. } if source.loc == Location::Sigil));
    d.apply(offered(&d).expect("offered")).unwrap();
    let bewd = d
        .legal_actions()
        .into_iter()
        .find(|a| matches!(a, Action::Pick { card } if d.card_at(*card) == Some(BEWD)))
        .expect("any card of the Deck");
    d.apply(bewd).unwrap();
    settle(&mut d, false);
    assert_eq!(d.players[0].hand, vec![BEWD], "instead of the draw");
    assert_eq!(d.players[0].deck.len(), 4);
    // Turn 7: once per Duel.
    to_draw_phase(&mut d, 7);
    assert!(offered(&d).is_none());
}

#[test]
fn legacy_of_the_sword_moves_each_equip_spell_when_its_monster_leaves() {
    // Celtic, with an Axe and a Legendary Sword, is Tributed (not
    // destroyed): the Axe can go to the Silver Fang, the Sword (Warriors
    // only) nowhere.
    let mut d = duel([&["legacy_of_the_sword"], &[]], &[AXE, LEGENDARY_SWORD, SUMMONED_SKULL], &[SILVER_FANG; 10]);
    up(&mut d, 0, 0, CELTIC);
    up(&mut d, 0, 1, SILVER_FANG);
    play(&mut d, 0, AXE, vec![m(0, 0)]);
    play(&mut d, 0, LEGENDARY_SWORD, vec![m(0, 0)]);
    let idx = d.players[0].hand.iter().position(|&c| c == SUMMONED_SKULL).unwrap();
    let tribute = d
        .legal_actions()
        .into_iter()
        .find(|a| matches!(a, Action::NormalSummon { hand_idx, tributes } if *hand_idx == idx && tributes == &vec![0]))
        .expect("Celtic as the Tribute");
    d.apply(tribute).unwrap();
    settle(&mut d, true);
    assert_eq!(d.atk(m(0, 1)), 1200 + 1000, "the Axe went on");
    assert!(d.players[0].graveyard.contains(&LEGENDARY_SWORD), "no Warrior to take the Sword");
}

#[test]
fn legacy_of_the_sword_lets_each_equip_spell_choose_its_monster() {
    // Two Axes, two monsters to take them: one each.
    let mut d = duel([&["legacy_of_the_sword"], &[]], &[AXE, AXE, SUMMONED_SKULL], &[SILVER_FANG; 10]);
    up(&mut d, 0, 0, CELTIC);
    up(&mut d, 0, 1, SILVER_FANG);
    up(&mut d, 0, 2, SILVER_FANG);
    play(&mut d, 0, AXE, vec![m(0, 0)]);
    play(&mut d, 0, AXE, vec![m(0, 0)]);
    let idx = d.players[0].hand.iter().position(|&c| c == SUMMONED_SKULL).unwrap();
    let tribute = d
        .legal_actions()
        .into_iter()
        .find(|a| matches!(a, Action::NormalSummon { hand_idx, tributes } if *hand_idx == idx && tributes == &vec![0]))
        .unwrap();
    d.apply(tribute).unwrap();
    // Each Axe asks on its own: the first to zone 1, the second to zone 2.
    for target in [1, 2] {
        for _ in 0..20 {
            let legal = d.legal_actions();
            if let Some(a) = legal.iter().find(|a| matches!(a, Action::Pick { card } if *card == m(0, target))) {
                d.apply(a.clone()).unwrap();
                break;
            }
            let a = legal
                .iter()
                .find(|a| matches!(a, Action::Activate { source, .. } if source.loc == Location::Sigil))
                .cloned()
                .unwrap_or(Action::Pass);
            d.apply(a).unwrap();
        }
    }
    settle(&mut d, true);
    assert_eq!((d.atk(m(0, 1)), d.atk(m(0, 2))), (2200, 2200));
}
