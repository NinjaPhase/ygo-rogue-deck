//! Rogue: fused relics, the last batch, first part (monster Types, Fusion
//! and Ritual): Scapegoat Pasture, Insect Swarm, Eternal Garden, Machine
//! King's Coating, Living Monolith, Perfect Adaptation, Gaia's Bulwark,
//! Fusion Gate, Oblivion Fusion Destruction, Unbound Rite, Thousand-Hand
//! Rite, Grand Ritual Altar, Union Buster and Guardian's Armory. Against the
//! real card database and sigil data.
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
const SHEEP: CardId = 73915052; // Sheep Token
const SUMMONED_SKULL: CardId = 70781052; // DARK Fiend L6 2500/1200
// Upstream's custom Tokens (assets/data/rogue/tokens.json).
const MOTH_TOKEN: CardId = 190000057; // EARTH Insect L3 1000/1000
const DANDELION_TOKEN: CardId = 190000058; // EARTH Plant L3 1000/1000
const CLONE_TOKEN: CardId = 86871615; // Clone Token
const PETIT_MOTH: CardId = 58192742; // Insect L1 300/200
const KATTAPILLAR: CardId = 81179446; // Insect L1 250/300
const MUSHROOM_MAN: CardId = 14181608; // Plant L2 800/600
const X_HEAD: CardId = 62651957; // LIGHT Machine L4 1800/1500
const Y_DRAGON: CardId = 65622692; // Union for X-Head Cannon
const METALZOA: CardId = 50705071;
const METALMORPH: CardId = 68540058;
const GIANT_SOLDIER: CardId = 13039848; // Rock L3 1300/2000
const LIZARD: CardId = 43230671; // Ancient Lizard Warrior, Reptile L4 1400/1100
const FLAME_SWORDSMAN: CardId = 45231177; // Fusion: Flame Manipulator + Masaki
const MANIPULATOR: CardId = 34460851;
const MASAKI: CardId = 44287299;
const POLY: CardId = 24094653;
const BLS: CardId = 5405694; // Black Luster Soldier, Ritual L8
const BL_RITUAL: CardId = 55761792; // Black Luster Ritual
const BAOU: CardId = 73544866; // Guardian Baou
const BAOU_SWORD: CardId = 68427465; // Wicked-Breaking Flamberge - Baou
const DARK_HOLE: CardId = 53129443;
const POT: CardId = 55144522;

fn db() -> CardDb {
    static DB: OnceLock<CardDb> = OnceLock::new();
    DB.get_or_init(|| CardDb::load(DB_PATH).unwrap()).clone()
}

fn data() -> RogueData {
    RogueData::load(ROGUE_DIR).unwrap()
}

/// A new duel, player 0 first and playing `deck` and `extra`, each side
/// holding its `sigils` (their stat boosts and start effects); Celtics for
/// player 1.
fn fresh_with(sigils: [&[&str]; 2], deck: Vec<CardId>, extra: &[CardId]) -> Duel {
    let data = data();
    let cards: [Vec<SigilCard>; 2] = sigils.map(|s| s.iter().filter_map(|id| data.sigil(id).unwrap().duel_card()).collect());
    let boosts: [Vec<StatBoost>; 2] = sigils.map(|s| s.iter().flat_map(|id| data.sigil(id).unwrap().boosts()).collect());
    let ex: [Vec<CardId>; 2] = [extra.to_vec(), Vec::new()];
    let cfg = DuelConfig { seed: 0, first_player: 0, sigils: cards, boosts, extra: ex, ..Default::default() };
    Duel::new(db(), [deck, vec![CELTIC; 40]], cfg).unwrap().0
}

fn fresh(sigils: [&[&str]; 2], deck: Vec<CardId>) -> Duel {
    fresh_with(sigils, deck, &[])
}

/// A 40-card Deck: `cards`, then Silver Fangs.
fn deck(cards: &[CardId]) -> Vec<CardId> {
    let mut d = cards.to_vec();
    d.resize(40, SILVER_FANG);
    d
}

/// Main Phase 1 of turn 3, player 0's turn, both at 8,000 LP with empty
/// fields; player 0 with `hand`, `deck` and `extra`.
fn duel_with(sigils: [&[&str]; 2], hand: &[CardId], deck: &[CardId], extra: &[CardId]) -> Duel {
    let mut d = fresh_with(sigils, vec![SILVER_FANG; 40], extra);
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
        d.players[p].banished.clear();
    }
    d.turn = 3;
    d.players[0].hand = hand.to_vec();
    d.players[0].deck = deck.to_vec();
    d.players[0].extra = extra.to_vec();
    d
}

fn duel(sigils: [&[&str]; 2], hand: &[CardId], deck: &[CardId]) -> Duel {
    duel_with(sigils, hand, deck, &[])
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

fn grave(p: PlayerId, i: usize) -> CardRef {
    CardRef::new(p, Location::Grave, i)
}

fn zone_of(d: &Duel, p: PlayerId, id: CardId) -> usize {
    d.players[p].monsters.iter().position(|m| m.as_ref().is_some_and(|m| m.card == id)).unwrap()
}

/// Play on until the player to act is idle: picks take the first offered
/// that `prefer` likes (else the first), every other window passes;
/// sigils' optional effects are used when `use_sigils`.
fn settle_with(d: &mut Duel, use_sigils: bool, prefer: &dyn Fn(CardRef) -> bool) -> Vec<Event> {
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
            .or_else(|| legal.iter().find(|a| matches!(a, Action::Pick { card } if prefer(*card))).cloned())
            .or_else(|| legal.iter().find(|a| matches!(a, Action::Pick { .. })).cloned())
            .or_else(|| legal.contains(&Action::Pass).then_some(Action::Pass))
            .unwrap_or_else(|| legal[0].clone());
        ev.extend(d.apply(a).unwrap());
    }
    panic!("never settled");
}

fn settle(d: &mut Duel, use_sigils: bool) -> Vec<Event> {
    settle_with(d, use_sigils, &|_| false)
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
fn play_to_main1_with(d: &mut Duel, turn: u32, prefer: &dyn Fn(CardRef) -> bool) {
    for _ in 0..100 {
        settle_with(d, true, prefer);
        if d.turn == turn && d.phase == Phase::Main1 {
            return;
        }
        d.apply(Action::NextPhase).unwrap();
    }
    panic!("never reached turn {turn}");
}

fn play_to_main1(d: &mut Duel, turn: u32) {
    play_to_main1_with(d, turn, &|_| false);
}

fn sigil_actions(d: &Duel) -> Vec<Action> {
    d.legal_actions().into_iter().filter(|a| matches!(a, Action::Activate { source, .. } if source.loc == Location::Sigil)).collect()
}

/// The Activate actions of the card at `source`.
fn activations(d: &Duel, source: CardRef) -> Vec<Vec<CardRef>> {
    d.legal_actions()
        .into_iter()
        .filter_map(|a| match a {
            Action::Activate { source: s, targets } if s == source => Some(targets),
            _ => None,
        })
        .collect()
}

/// Use the sigil at player 0's sigil zone 0 with exactly these targets.
fn use_sigil(d: &mut Duel, targets: Vec<CardRef>) -> Vec<Event> {
    let a = Action::Activate { source: CardRef::sigil(0, 0), targets };
    assert!(d.legal_actions().contains(&a), "{a:?} is legal: {:?}", sigil_actions(d));
    let mut ev = d.apply(a).unwrap();
    ev.extend(settle(d, false));
    ev
}

// ------------------------------------------------------------------ Scapegoat Pasture

/// Upstream: a Sheep Token in Defense Position in the opponent's Standby
/// Phase, with none of Scapegoat's restrictions (it can be Tributed for a
/// Tribute Summon). Here: the same.
#[test]
fn scapegoat_pasture_summons_a_sheep_in_the_opponents_standby() {
    let mut d = duel([&["scapegoat_pasture"], &[]], &[], &[SILVER_FANG; 10]);
    play_to_main1(&mut d, 4);
    assert_eq!(on_field(&d, 0), vec![SHEEP]);
    let z = zone_of(&d, 0, SHEEP);
    let sheep = d.players[0].monsters[z].as_ref().unwrap();
    assert_eq!(sheep.position, Position::FaceUpDefense);
    assert!(sheep.plain, "none of the Sheep Token's own effects");
}

#[test]
fn scapegoat_pasture_sheep_can_be_tributed() {
    let mut d = duel([&["scapegoat_pasture"], &[]], &[SUMMONED_SKULL], &[SILVER_FANG; 10]);
    let summon = Action::NormalSummon { hand_idx: 0, tributes: vec![0] };
    // A Sheep Token as Scapegoat makes it can't be Tributed...
    up(&mut d, 0, 0, SHEEP);
    assert!(!d.legal_actions().contains(&summon));
    // ...but the pasture's can.
    d.players[0].monsters[0].as_mut().unwrap().plain = true;
    assert!(d.legal_actions().contains(&summon), "{:?}", d.legal_actions());
    d.apply(summon).unwrap();
    settle(&mut d, false);
    assert_eq!(on_field(&d, 0), vec![SUMMONED_SKULL]);
}

/// Upstream: in your Standby Phase, every face-up Token you control takes
/// the chosen monster's Type, Level, Attribute, name and original ATK/DEF
/// until the End Phase. Here: the same.
#[test]
fn scapegoat_pasture_tokens_copy_a_monster_until_the_end_phase() {
    let mut d = duel([&["scapegoat_pasture"], &[]], &[], &[SILVER_FANG; 10]);
    up(&mut d, 0, 0, SHEEP);
    up(&mut d, 1, 0, BEWD);
    play_to_main1_with(&mut d, 5, &|r| r == m(1, 0));
    let sheep: Vec<usize> = (0..5).filter(|&z| d.players[0].monsters[z].as_ref().is_some_and(|f| f.card == SHEEP)).collect();
    assert_eq!(sheep.len(), 2, "the first and the one from turn 4");
    for z in sheep {
        assert_eq!(d.atk(m(0, z)), 3000);
        assert_eq!(d.level_of(m(0, z)), 8);
        assert_eq!(d.race_of(m(0, z)).as_deref(), Some("dragon"));
        assert_eq!(d.attribute_of(m(0, z)).as_deref(), Some("light"));
        assert_eq!(d.field_card(m(0, z)).unwrap().copied.as_ref().unwrap().name, BEWD);
    }
    // Until the End Phase only.
    play_to_main1(&mut d, 6);
    assert_eq!(d.atk(m(0, 0)), 0);
    assert_eq!(d.level_of(m(0, 0)), 1);
}

#[test]
fn scapegoat_pasture_needs_a_token_to_copy() {
    let mut d = duel([&["scapegoat_pasture"], &[]], &[], &[SILVER_FANG; 10]);
    up(&mut d, 0, 0, CELTIC);
    up(&mut d, 1, 0, BEWD);
    // The token pieces' effects are gone: no Token in our own End Phase.
    play_to_main1(&mut d, 5);
    assert_eq!(d.atk(m(0, 0)), 1400, "not a Token: untouched");
}

// ------------------------------------------------------------------ Insect Swarm

/// Upstream: Insects +800 ATK/DEF; in your Standby Phase a Moth Token whose
/// ATK/DEF are the face-up Insects' totals (Level 3, Insect, EARTH). Here:
/// the same.
#[test]
fn insect_swarm_summons_a_moth_of_the_combined_stats() {
    let mut d = duel([&["insect_swarm"], &[]], &[], &[SILVER_FANG; 10]);
    up(&mut d, 0, 0, PETIT_MOTH);
    up(&mut d, 0, 1, KATTAPILLAR);
    assert_eq!(d.atk(m(0, 0)), 300 + 800);
    assert_eq!(d.def(m(0, 0)), 200 + 800);
    play_to_main1(&mut d, 5);
    let z = zone_of(&d, 0, MOTH_TOKEN);
    // (1,100 + 1,050) and (1,000 + 1,100), then its own +800.
    assert_eq!(d.atk(m(0, z)), 2150 + 800);
    assert_eq!(d.def(m(0, z)), 2100 + 800);
    assert_eq!(d.level_of(m(0, z)), 3);
    assert_eq!(d.attribute_of(m(0, z)).as_deref(), Some("earth"));
    assert_eq!(d.card(MOTH_TOKEN).unwrap().name, "Moth Token");
}

#[test]
fn insect_swarm_needs_a_face_up_insect() {
    let mut d = duel([&["insect_swarm"], &[]], &[], &[SILVER_FANG; 10]);
    up(&mut d, 0, 0, CELTIC);
    play_to_main1(&mut d, 5);
    assert_eq!(on_field(&d, 0), vec![CELTIC]);
}

// ------------------------------------------------------------------ Eternal Garden

/// Upstream: Plants +800 ATK; each destroyed face-up Plant gives LP equal
/// to its ATK on the field, then a Dandelion Token (Plant/EARTH/Level 3/
/// 1000/1000). Here: the same.
#[test]
fn eternal_garden_heals_and_replants() {
    let mut d = duel([&["eternal_garden"], &[]], &[DARK_HOLE], &[SILVER_FANG; 10]);
    up(&mut d, 0, 0, MUSHROOM_MAN);
    up(&mut d, 0, 1, CELTIC);
    assert_eq!(d.atk(m(0, 0)), 800 + 800);
    play(&mut d, 0, DARK_HOLE, vec![]);
    assert_eq!(d.players[0].lp, 8000 + 1600);
    assert_eq!(on_field(&d, 0), vec![DANDELION_TOKEN], "one for the Plant, none for the Warrior");
    let z = zone_of(&d, 0, DANDELION_TOKEN);
    assert_eq!(d.card(DANDELION_TOKEN).unwrap().name, "Dandelion Token");
    assert_eq!(d.atk(m(0, z)), 1000 + 800);
    assert_eq!(d.def(m(0, z)), 1000);
    assert_eq!(d.level_of(m(0, z)), 3);
}

// ------------------------------------------------------------------ Machine King's Coating

/// Upstream: Metal Coating's Metalmorph in the starting hand; Machines
/// +600; Machine Duplication's token at full size (original ATK/DEF, Level,
/// Attribute, a Machine); a Metalmorph monster when a Machine destroys by
/// battle. Here: the same, the Token the card database's Clone Token
/// (upstream's is a custom DARK Machine Clone Token; the copy overrides
/// all but its name).
#[test]
fn machine_kings_coating_starts_with_metalmorph() {
    let d = fresh([&["machine_kings_coating"], &[]], deck(&[]));
    assert!(d.players[0].hand.contains(&METALMORPH));
}

#[test]
fn machine_kings_coating_clones_a_machine_at_full_size() {
    let mut d = duel([&["machine_kings_coating"], &[]], &[], &[SILVER_FANG; 10]);
    up(&mut d, 0, 0, X_HEAD);
    assert_eq!(d.atk(m(0, 0)), 1800 + 600);
    play_to_main1(&mut d, 4);
    let z = zone_of(&d, 0, CLONE_TOKEN);
    assert_eq!(d.atk(m(0, z)), 1800 + 600);
    assert_eq!(d.def(m(0, z)), 1500);
    assert_eq!(d.level_of(m(0, z)), 4);
    assert_eq!(d.race_of(m(0, z)).as_deref(), Some("machine"));
    assert_eq!(d.attribute_of(m(0, z)).as_deref(), Some("light"));
    assert_eq!(d.players[0].monsters[z].as_ref().unwrap().position, Position::FaceUpAttack);
}

#[test]
fn machine_kings_coating_calls_a_metalmorph_monster_on_a_battle_win() {
    let mut d = duel([&["machine_kings_coating"], &[]], &[], &[SILVER_FANG, METALZOA, SILVER_FANG]);
    up(&mut d, 0, 0, X_HEAD);
    up(&mut d, 1, 0, CELTIC);
    attack(&mut d, 0, Some(0));
    assert!(on_field(&d, 0).contains(&METALZOA), "ignoring its Summoning conditions");
    assert!(!d.players[0].deck.contains(&METALZOA));
}

// ------------------------------------------------------------------ Living Monolith

/// Upstream: Rocks +600/+600; Restless Stone's position change for every
/// Rock with no limit; Jar of Echoes as an Ignition Effect of each of your
/// monsters, twice per turn in all. Here: the same, as a sigil effect.
#[test]
fn living_monolith_turns_monsters_face_down_twice_a_turn() {
    let mut d = duel([&["living_monolith"], &[]], &[], &[SILVER_FANG; 10]);
    up(&mut d, 0, 0, GIANT_SOLDIER);
    up(&mut d, 0, 1, CELTIC);
    up(&mut d, 0, 2, SILVER_FANG);
    assert_eq!(d.atk(m(0, 0)), 1300 + 600);
    assert_eq!(d.def(m(0, 0)), 2000 + 600);
    for _ in 0..2 {
        let a = sigil_actions(&d).into_iter().next().expect("a use left");
        d.apply(a).unwrap();
        settle(&mut d, false);
    }
    let down = d.players[0].monsters.iter().flatten().filter(|f| f.position == Position::FaceDownDefense).count();
    assert_eq!(down, 2);
    assert!(sigil_actions(&d).is_empty(), "twice per turn");
}

#[test]
fn living_monolith_rocks_change_position_the_turn_they_are_summoned() {
    let mut d = duel([&["living_monolith"], &[]], &[GIANT_SOLDIER], &[SILVER_FANG; 10]);
    summon(&mut d, GIANT_SOLDIER);
    let z = zone_of(&d, 0, GIANT_SOLDIER);
    assert!(d.legal_actions().contains(&Action::ChangePosition { zone: z }));
}

// ------------------------------------------------------------------ Perfect Adaptation

/// Upstream: Reptiles +600 ATK and every Type and Attribute; once per turn,
/// every face-up Reptile takes a GY monster's name, Level and original
/// ATK/DEF while it stays face-up. Here: the same.
#[test]
fn perfect_adaptation_gives_reptiles_every_type_and_attribute() {
    let mut d = duel([&["perfect_adaptation"], &[]], &[], &[SILVER_FANG; 10]);
    up(&mut d, 0, 0, LIZARD);
    up(&mut d, 0, 1, CELTIC);
    assert_eq!(d.atk(m(0, 0)), 1400 + 600);
    let races = d.races_of(m(0, 0));
    assert!(races.iter().any(|r| r == "dragon") && races.iter().any(|r| r == "divine-beast"), "{races:?}");
    assert_eq!(d.attributes_of(m(0, 0)).len(), 7);
    assert!(d.attributes_of(m(0, 0)).iter().any(|a| a == "divine"));
    assert_eq!(d.races_of(m(0, 1)), vec!["warrior".to_string()], "only the Reptiles");
}

#[test]
fn perfect_adaptation_copies_a_gy_monster_onto_every_reptile() {
    let mut d = duel([&["perfect_adaptation"], &[]], &[], &[SILVER_FANG; 10]);
    up(&mut d, 0, 0, LIZARD);
    up(&mut d, 0, 1, LIZARD);
    d.players[1].graveyard = vec![BEWD];
    use_sigil(&mut d, vec![grave(1, 0)]);
    for z in 0..2 {
        assert_eq!(d.atk(m(0, z)), 3000 + 600);
        assert_eq!(d.level_of(m(0, z)), 8);
        assert_eq!(d.field_card(m(0, z)).unwrap().copied.as_ref().unwrap().name, BEWD);
    }
    assert!(sigil_actions(&d).is_empty(), "once per turn");
    // While they stay face-up, not only this turn.
    play_to_main1(&mut d, 5);
    assert_eq!(d.atk(m(0, 0)), 3000 + 600);
}

// ------------------------------------------------------------------ Gaia's Bulwark

/// Upstream: EARTH +400/+400; Bedrock's doubled damage; only the
/// opponent's Attack Position monsters must attack; once per turn, at the
/// start of their Battle Phase, 1 of their Defense Position monsters may go
/// to face-up Attack Position. Here: the same.
#[test]
fn gaias_bulwark_boosts_earth_and_flips_a_defender_up() {
    let mut d = duel([&["gaias_bulwark"], &[]], &[], &[SILVER_FANG; 10]);
    up(&mut d, 0, 0, CELTIC);
    assert_eq!(d.atk(m(0, 0)), 1400 + 400);
    assert_eq!(d.def(m(0, 0)), 1200 + 400);
    play_to_main1(&mut d, 4);
    d.players[1].monsters[0] = Some(FieldCard::new(BEWD, Position::FaceDownDefense, 0));
    d.apply(Action::NextPhase).unwrap();
    settle(&mut d, true);
    assert_eq!(d.phase, Phase::Battle);
    assert_eq!(d.players[1].monsters[0].as_ref().unwrap().position, Position::FaceUpAttack);
}

#[test]
fn gaias_bulwark_makes_only_the_opponents_monsters_attack() {
    let mut d = duel([&["gaias_bulwark"], &[]], &[], &[SILVER_FANG; 10]);
    up(&mut d, 0, 0, CELTIC);
    to_battle(&mut d);
    settle(&mut d, false);
    assert!(d.legal_actions().contains(&Action::NextPhase), "your own monsters needn't attack");
    play_to_main1(&mut d, 4);
    up(&mut d, 1, 0, BEWD);
    to_battle(&mut d);
    let moves = d.legal_actions();
    assert!(!moves.contains(&Action::NextPhase), "theirs must attack: {moves:?}");
    assert!(moves.iter().any(|a| matches!(a, Action::Attack { .. })));
}

// ------------------------------------------------------------------ Fusion Gate

/// Upstream: Fusion Monsters +500; any monster as any Fusion Material;
/// with no monsters in your Standby Phase, a Fusion Monster Special
/// Summoned as a Fusion Summon (no procedure-only monsters). Here: the
/// same.
#[test]
fn fusion_gate_fuses_any_monsters() {
    let d = duel_with([&["fusion_gate"], &[]], &[POLY, CELTIC, SILVER_FANG], &[SILVER_FANG; 10], &[FLAME_SWORDSMAN]);
    assert!(!activations(&d, CardRef::hand(0, 0)).is_empty(), "a Celtic and a Silver Fang make Flame Swordsman");
    let d = duel_with([&[], &[]], &[POLY, CELTIC, SILVER_FANG], &[SILVER_FANG; 10], &[FLAME_SWORDSMAN]);
    assert!(activations(&d, CardRef::hand(0, 0)).is_empty(), "not without it");
}

#[test]
fn fusion_gate_summons_a_fusion_monster_to_an_empty_field() {
    let mut d = duel_with([&["fusion_gate"], &[]], &[], &[SILVER_FANG; 10], &[FLAME_SWORDSMAN]);
    play_to_main1(&mut d, 5);
    let z = zone_of(&d, 0, FLAME_SWORDSMAN);
    let f = d.field_card(m(0, z)).unwrap();
    assert!(f.proper && f.fusion_summoned, "a Fusion Summon");
    assert_eq!(d.atk(m(0, z)), 1800 + 500);
}

#[test]
fn fusion_gate_waits_while_you_control_a_monster() {
    let mut d = duel_with([&["fusion_gate"], &[]], &[], &[SILVER_FANG; 10], &[FLAME_SWORDSMAN]);
    up(&mut d, 0, 0, CELTIC);
    play_to_main1(&mut d, 5);
    assert_eq!(on_field(&d, 0), vec![CELTIC]);
}

// ------------------------------------------------------------------ Oblivion Fusion Destruction

/// Upstream: Soul Fusion's procedure from the Deck once and from the GY
/// once, the materials banished; a Fusion Summoned monster that leaves the
/// field brings its materials back from the GY or banishment. Here: the
/// same, as one sigil effect that uses each zone once.
#[test]
fn oblivion_fusion_destruction_fuses_from_the_deck_then_the_grave() {
    let mut d = duel_with(
        [&["oblivion_fusion_destruction"], &[]],
        &[],
        &[MANIPULATOR, MASAKI, SILVER_FANG, SILVER_FANG],
        &[FLAME_SWORDSMAN, FLAME_SWORDSMAN],
    );
    let a = sigil_actions(&d).into_iter().next().expect("from the Deck");
    d.apply(a).unwrap();
    settle(&mut d, false);
    assert_eq!(on_field(&d, 0), vec![FLAME_SWORDSMAN]);
    assert_eq!(d.players[0].banished.len(), 2);
    assert_eq!(d.players[0].deck.len(), 2);
    assert!(sigil_actions(&d).is_empty(), "the Deck is used, and the GY holds nothing");
    d.players[0].graveyard = vec![MANIPULATOR, MASAKI];
    d.players[0].banished.clear();
    let a = sigil_actions(&d).into_iter().next().expect("from the GY");
    d.apply(a).unwrap();
    settle(&mut d, false);
    assert_eq!(on_field(&d, 0), vec![FLAME_SWORDSMAN, FLAME_SWORDSMAN]);
    d.players[0].graveyard = vec![MANIPULATOR, MASAKI];
    d.players[0].deck = vec![MANIPULATOR, MASAKI];
    assert!(sigil_actions(&d).is_empty(), "each zone once per Duel");
}

#[test]
fn oblivion_fusion_destruction_brings_the_materials_back() {
    let mut d = duel_with(
        [&["oblivion_fusion_destruction"], &[]],
        &[DARK_HOLE],
        &[MANIPULATOR, MASAKI, SILVER_FANG, SILVER_FANG],
        &[FLAME_SWORDSMAN],
    );
    let a = sigil_actions(&d).into_iter().next().unwrap();
    d.apply(a).unwrap();
    settle(&mut d, false);
    play(&mut d, 0, DARK_HOLE, vec![]);
    let mut field = on_field(&d, 0);
    field.sort_unstable();
    let mut want = vec![MANIPULATOR, MASAKI];
    want.sort_unstable();
    assert_eq!(field, want, "from banishment");
    assert!(d.players[0].banished.is_empty());
}

// ------------------------------------------------------------------ Unbound Rite

/// Upstream: Silent Rite's procedure with no once-per-turn (from the hand,
/// or the Extra Deck with Thousand-Hand Rite); Ritual Spells summon any
/// Ritual Monster from the hand, Deck or Extra Deck, Tributing nothing.
/// Here: the same.
#[test]
fn unbound_rite_ritual_summons_without_a_spell_with_no_limit() {
    let mut d = duel([&["unbound_rite"], &[]], &[BLS, BLS], &[SILVER_FANG; 10]);
    up(&mut d, 0, 0, BEWD);
    up(&mut d, 0, 1, BEWD);
    use_sigil(&mut d, vec![CardRef::hand(0, 0), m(0, 0)]);
    assert!(on_field(&d, 0).contains(&BLS));
    assert!(d.field_card(m(0, zone_of(&d, 0, BLS))).unwrap().proper);
    let z = (0..5).find(|&z| d.players[0].monsters[z].as_ref().is_some_and(|f| f.card == BEWD)).unwrap();
    use_sigil(&mut d, vec![CardRef::hand(0, 0), m(0, z)]);
    assert_eq!(on_field(&d, 0), vec![BLS, BLS], "no once-per-turn");
}

#[test]
fn unbound_rite_ritual_spells_summon_from_the_deck_for_free() {
    let mut d = duel([&["unbound_rite"], &[]], &[BL_RITUAL], &[SILVER_FANG, BLS, SILVER_FANG]);
    up(&mut d, 0, 0, CELTIC);
    let deck_bls = CardRef::new(0, Location::Deck, 1);
    assert!(activations(&d, CardRef::hand(0, 0)).contains(&vec![deck_bls]), "nothing to Tribute");
    d.apply(Action::Activate { source: CardRef::hand(0, 0), targets: vec![deck_bls] }).unwrap();
    settle(&mut d, false);
    let mut field = on_field(&d, 0);
    field.sort_unstable();
    assert_eq!(field, vec![BLS, CELTIC]);
}

// ------------------------------------------------------------------ Thousand-Hand Rite

/// Upstream: the Deck's Ritual Monsters wait in the Extra Deck; one is
/// summoned at the start, ignoring its conditions; Ritual Spells in the
/// hand reach them, banishing hand and GY material; draw 2 when a Ritual
/// Monster is Special Summoned to your field (the start's summon, made
/// after the opening hands, too). Here: the same.
#[test]
fn thousand_hand_rite_moves_rituals_to_the_extra_deck_and_summons_one() {
    let mut d = fresh([&["thousand_hand_rite"], &[]], deck(&[BLS, BLS]));
    settle(&mut d, false);
    assert_eq!(on_field(&d, 0), vec![BLS]);
    assert_eq!(d.players[0].extra, vec![BLS]);
    assert!(!d.players[0].deck.contains(&BLS) && !d.players[0].hand.contains(&BLS));
    assert_eq!(d.players[0].hand.len(), 5 + 2, "the opening hand, then drew 2 for the summon");
}

#[test]
fn thousand_hand_rite_ritual_spells_reach_the_extra_deck() {
    let mut d = duel_with([&["thousand_hand_rite"], &[]], &[BL_RITUAL, BEWD], &[POT, POT, POT], &[BLS]);
    let targets = vec![CardRef::extra(0, 0), CardRef::hand(0, 1)];
    assert!(activations(&d, CardRef::hand(0, 0)).contains(&targets), "{:?}", activations(&d, CardRef::hand(0, 0)));
    d.apply(Action::Activate { source: CardRef::hand(0, 0), targets }).unwrap();
    settle(&mut d, false);
    assert_eq!(on_field(&d, 0), vec![BLS]);
    assert_eq!(d.players[0].banished, vec![BEWD], "banished, not sent to the GY");
    assert_eq!(d.players[0].deck.len(), 1, "drew 2");
}

// ------------------------------------------------------------------ Grand Ritual Altar

/// Upstream: +200 ATK for each Ritual Summon this run (Ritual Scar's
/// count), and draw 1 for each Ritual Summon. Here: the same.
#[test]
fn grand_ritual_altar_draws_and_grows() {
    let data = data();
    let mut run = RogueRun::new(&data, 1);
    run.stage = Stage::Ready;
    run.sigils = vec!["grand_ritual_altar".into()];
    let mut st = DuelStats::default();
    st.rituals = 2;
    run.record_duel(true, &st, &data);
    assert_eq!(run.ritual_scar, 2);
    let b = run.boosts(&data).into_iter().find(|b| b.per == Some(BoostPer::RitualSummon)).unwrap();
    assert_eq!((b.atk, b.count_base), (200, 2));

    let mut d = duel([&["grand_ritual_altar"], &[]], &[BL_RITUAL, BLS], &[POT, POT, POT]);
    up(&mut d, 0, 0, BEWD);
    d.apply(Action::Activate { source: CardRef::hand(0, 0), targets: vec![CardRef::hand(0, 1), m(0, 0)] }).unwrap();
    settle(&mut d, false);
    assert_eq!(on_field(&d, 0), vec![BLS]);
    assert_eq!(d.players[0].deck.len(), 2, "drew 1");
    assert_eq!(d.atk(m(0, zone_of(&d, 0, BLS))), 3000 + 200);
}

// ------------------------------------------------------------------ Union Buster

/// Upstream: +400 ATK for each monster card equipped; a Normal Summon equips
/// a Union from the hand or Deck that lists it, as a Union. Here: the same.
#[test]
fn union_buster_equips_a_union_on_a_normal_summon() {
    let mut d = duel([&["union_buster"], &[]], &[X_HEAD], &[SILVER_FANG, Y_DRAGON, SILVER_FANG]);
    summon(&mut d, X_HEAD);
    let z = zone_of(&d, 0, X_HEAD);
    let st = d.players[0].spell_traps.iter().flatten().find(|f| f.card == Y_DRAGON).expect("equipped");
    assert_eq!(st.equipped_to, Some(m(0, z)));
    assert!(st.union, "as a Union");
    assert!(!d.players[0].deck.contains(&Y_DRAGON));
    // Y-Dragon Head's own +400, then 400 for 1 monster equipped.
    assert_eq!(d.atk(m(0, z)), 1800 + 400 + 400);
}

/// Upstream: the Deck is shuffled only if the Union came from it. Here: the
/// same.
#[test]
fn union_buster_from_the_hand_leaves_the_deck_alone() {
    let deck = [SILVER_FANG, CELTIC, POT, BEWD, DARK_HOLE, MUSHROOM_MAN, GIANT_SOLDIER, LIZARD];
    let mut d = duel([&["union_buster"], &[]], &[X_HEAD, Y_DRAGON], &deck);
    summon(&mut d, X_HEAD);
    assert!(d.players[0].spell_traps.iter().flatten().any(|f| f.card == Y_DRAGON && f.union));
    assert!(d.players[0].hand.is_empty(), "the Union from the hand");
    assert_eq!(d.players[0].deck, deck.to_vec(), "not shuffled");
}

#[test]
fn union_buster_needs_a_union_that_lists_it() {
    let mut d = duel([&["union_buster"], &[]], &[CELTIC], &[SILVER_FANG, Y_DRAGON, SILVER_FANG]);
    summon(&mut d, CELTIC);
    assert!(d.players[0].spell_traps.iter().flatten().next().is_none());
    assert!(d.players[0].deck.contains(&Y_DRAGON));
}

// ------------------------------------------------------------------ Guardian's Armory

const GUARDIAN_PAIRS: [(CardId, CardId); 6] = [
    (73544866, 68427465),
    (10755153, 95638658),
    (74367458, 69243953),
    (47150851, 32022366),
    (9633505, 95515060),
    (46037213, 21900719),
];

/// Upstream: a random Guardian and its Equip Spell in the starting hand
/// (from the Deck, or new); equipped monsters +500 ATK; a Guardian whose
/// own Equip Spell is face-up can't be targeted or destroyed by the
/// opponent's card effects. Here: the same.
#[test]
fn guardians_armory_starts_with_a_guardian_and_its_weapon() {
    let d = fresh([&["guardians_armory"], &[]], deck(&[]));
    let hand = &d.players[0].hand;
    assert!(GUARDIAN_PAIRS.iter().any(|(g, s)| hand.contains(g) && hand.contains(s)), "{hand:?}");
}

#[test]
fn guardians_armory_shields_a_guardian_with_its_weapon() {
    let mut d = duel([&["guardians_armory"], &[]], &[], &[SILVER_FANG; 10]);
    play_to_main1(&mut d, 4);
    up(&mut d, 0, 0, BAOU);
    up(&mut d, 0, 1, CELTIC);
    let mut sword = FieldCard::new(BAOU_SWORD, Position::FaceUpAttack, 0);
    sword.equipped_to = Some(m(0, 0));
    d.players[0].spell_traps[0] = Some(sword);
    assert!(d.atk(m(0, 0)) >= 800 + 500, "equipped: +500");
    d.players[1].hand = vec![DARK_HOLE];
    play(&mut d, 1, DARK_HOLE, vec![]);
    assert_eq!(on_field(&d, 0), vec![BAOU], "not destroyed by the opponent's card effects");
}

#[test]
fn guardians_armory_needs_the_guardians_own_weapon() {
    let mut d = duel([&["guardians_armory"], &[]], &[], &[SILVER_FANG; 10]);
    play_to_main1(&mut d, 4);
    up(&mut d, 0, 0, BAOU);
    d.players[1].hand = vec![DARK_HOLE];
    play(&mut d, 1, DARK_HOLE, vec![]);
    assert!(on_field(&d, 0).is_empty());
}
