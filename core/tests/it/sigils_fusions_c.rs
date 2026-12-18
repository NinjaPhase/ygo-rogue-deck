//! Rogue: the fused relics left after batches A and B, first part: Gadget
//! Gadget, Toon Kingdom, Gaia Plate, Harpie Lady Sisters' Nest, Tyrant's
//! Throne, Grimoire of Greed, Level Up Chain, Ultimate Gate Combination,
//! Final Message and Living Traps. Against the real card database and sigil
//! data.

use std::sync::OnceLock;

use duel_core::engine::PromptKind;
use duel_core::rogue::*;
use duel_core::save::*;
use duel_core::state::FieldCard;
use duel_core::*;

const DB_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/data/cards/cards.db");
const ROGUE_DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/data/rogue");

const SILVER_FANG: CardId = 90357090; // EARTH beast normal L3 1200/800
const CELTIC: CardId = 91152256; // EARTH warrior normal L4 1400/1200
const BEWD: CardId = 89631139; // LIGHT dragon normal L8 3000/2500
const RED_GADGET: CardId = 86445415; // L4 1300/1500, searches Yellow
const YELLOW_GADGET: CardId = 13839120; // searches Green
const GREEN_GADGET: CardId = 41172955; // searches Red
const STRONGHOLD: CardId = 13955608; // Stronghold the Moving Fortress (Trap Monster)
const APOPHIS: CardId = 28649820; // Embodiment of Apophis (Trap Monster)
const METAL_SLIME: CardId = 26905245; // Metal Reflect Slime (Trap Monster)
const TOON_WORLD: CardId = 15259703;
const TOON_MERMAID: CardId = 65458948; // L4 1400/1500
const HARPIE_LADY: CardId = 76812113; // L4 1300/1400
const PET_DRAGON: CardId = 52040216; // Harpie's Pet Dragon
const INSECT_LV3: CardId = 34088136; // Ultimate Insect LV3, 1400/900
const INSECT_LV1: CardId = 49441499;
const LEVEL_UP: CardId = 25290459;
const HANE_HANE: CardId = 7089711; // FLIP: return a monster to the hand
const SANGA: CardId = 25955164;
const KAZEJIN: CardId = 62340868;
const SUIJIN: CardId = 98434877;
const GATE_GUARDIAN: CardId = 25833572;
const DESTINY_BOARD: CardId = 94212438;
const MESSAGE_I: CardId = 31893528;
const MESSAGE_N: CardId = 67287533;
const MESSAGE_A: CardId = 94772232;
const MESSAGE_L: CardId = 30170981;
const DARK_HOLE: CardId = 53129443;
const MST: CardId = 5318639;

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
        d.apply(Action::NextPhase).unwrap();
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

// ------------------------------------------------------------------ data

#[test]
fn the_fusions_fuse_from_their_pieces() {
    let data = data();
    let recipes: [(&str, u32, &[&str]); 10] = [
        ("gadget_gadget", 160, &["gadget_call", "gadget_stronghold"]),
        ("toon_kingdom", 175, &["toon_world", "toon_premiere"]),
        ("gaia_plate", 60, &["brittle_armor", "millennium_shield"]),
        ("harpie_lady_sisters_nest", 265, &["harpie_feather", "harpies_of_a_feather", "harpies_call"]),
        ("tyrants_throne", 180, &["solitary_tyrant", "lone_champion", "demonic_sword"]),
        ("grimoire_of_greed", 100, &["millennium_eye", "mulligans_offer"]),
        ("level_up_chain", 265, &["level_one", "level_up", "level_bonus"]),
        ("ultimate_gate_combination", 140, &["jin_trio", "gate_calling"]),
        ("final_message", 140, &["destiny_hourglass", "sealed_fate"]),
        ("living_traps", 80, &["trapbound_idol", "trap_weaver"]),
    ];
    for (id, price, pieces) in recipes {
        let s = data.sigil(id).unwrap_or_else(|| panic!("no sigil {id}"));
        assert_eq!(s.price, price, "{id}");
        assert!(s.is_fusion(), "{id}");
        assert_eq!(s.fusion, pieces.iter().map(|p| p.to_string()).collect::<Vec<_>>(), "{id}");
    }
}

// ------------------------------------------------------------------ Gadget Gadget

/// Upstream: Gadget Stronghold's start, Gadgets +500 ATK, and on a Gadget's
/// Normal Summon up to 2 Gadgets with different names from the Deck (as many
/// as there are free zones), then a Stronghold from the Deck. Here: the
/// same.
#[test]
fn gadget_gadget_calls_two_gadgets_and_the_stronghold() {
    let mut d = duel([&["gadget_gadget"], &[]], &[RED_GADGET], &[YELLOW_GADGET, YELLOW_GADGET, GREEN_GADGET, STRONGHOLD, CELTIC]);
    summon(&mut d, RED_GADGET);
    let mut field = on_field(&d, 0);
    field.sort_unstable();
    assert_eq!(field, vec![YELLOW_GADGET, GREEN_GADGET, RED_GADGET], "two Gadgets with different names");
    assert!(d.players[0].hand.contains(&STRONGHOLD));
    assert_eq!(count(&d.players[0].deck, YELLOW_GADGET), 1, "not the second Yellow");
    // Gadgets gain 500 ATK.
    let red = d.players[0].monsters.iter().position(|m| m.as_ref().is_some_and(|m| m.card == RED_GADGET)).unwrap();
    assert_eq!(d.atk(m(0, red)), 1300 + 500);

    // A Normal Summon of another monster calls nothing.
    let mut d = duel([&["gadget_gadget"], &[]], &[CELTIC], &[YELLOW_GADGET, GREEN_GADGET, STRONGHOLD]);
    summon(&mut d, CELTIC);
    assert_eq!(on_field(&d, 0), vec![CELTIC]);
    assert_eq!(d.players[0].deck.len(), 3);
}

#[test]
fn gadget_gadget_starts_with_a_stronghold() {
    let d = fresh([&["gadget_gadget"], &[]], deck(&[]));
    assert!(d.players[0].hand.contains(&STRONGHOLD), "a new one: the Deck has none");
}

// ------------------------------------------------------------------ Toon Kingdom

/// Upstream: Toon Premiere's start, Toon World can't be destroyed by card
/// effects, Toons +500 ATK and their own lock on attacking the turn they
/// are Summoned is lifted. Here: the same (the Toons' data writes that lock
/// two ways, `no_attack_summon_turn` and `no_attack_when_summoned`: both
/// are lifted).
#[test]
fn toon_kingdom_places_toon_world_and_lets_toons_attack_at_once() {
    let d = fresh([&["toon_kingdom"], &[]], deck(&[TOON_WORLD]));
    assert!(d.players[0].spell_traps.iter().flatten().any(|s| s.card == TOON_WORLD && s.position.is_face_up()));

    for (sigils, attacks) in [(&["toon_kingdom"][..], true), (&[][..], false)] {
        let mut d = duel([sigils, &[]], &[], &[SILVER_FANG; 5]);
        d.players[0].spell_traps[0] = Some(FieldCard::new(TOON_WORLD, Position::FaceUpAttack, 0));
        let mut mermaid = FieldCard::new(TOON_MERMAID, Position::FaceUpAttack, d.turn);
        mermaid.special = true;
        d.players[0].monsters[0] = Some(mermaid);
        assert_eq!(d.atk(m(0, 0)), if attacks { 1900 } else { 1400 });
        to_battle(&mut d);
        assert_eq!(can_attack(&d, 0), attacks, "with the sigil: {attacks}");
    }
}

#[test]
fn toon_kingdom_keeps_toon_world_from_card_effects() {
    let mut d = duel([&["toon_kingdom"], &[]], &[MST], &[SILVER_FANG; 5]);
    d.players[0].spell_traps[0] = Some(FieldCard::new(TOON_WORLD, Position::FaceUpAttack, 0));
    play(&mut d, 0, MST, vec![CardRef::spell_trap(0, 0)]);
    assert!(d.players[0].spell_traps[0].as_ref().is_some_and(|s| s.card == TOON_WORLD));
}

// ------------------------------------------------------------------ Gaia Plate

/// Upstream: +1,500 DEF, and EFFECT_INDESTRUCTABLE_COUNT (once per turn) on
/// Defense Position monsters against battle. Here: the same.
#[test]
fn gaia_plate_saves_a_defense_position_monster_once_per_turn() {
    let mut d = duel([&["gaia_plate"], &[]], &[], &[SILVER_FANG; 5]);
    play_to_main1(&mut d, 4);
    for z in 0..2 {
        d.players[0].monsters[z] = Some(FieldCard::new(SILVER_FANG, Position::FaceUpDefense, 0));
        up(&mut d, 1, z, BEWD);
    }
    assert_eq!(d.def(m(0, 0)), 800 + 1500);
    attack(&mut d, 0, Some(0));
    assert_eq!(on_field(&d, 0).len(), 2, "the first one survives");
    attack(&mut d, 1, Some(1));
    assert_eq!(on_field(&d, 0).len(), 1, "once per turn");
}

// ------------------------------------------------------------------ Harpies

/// Upstream: Harpie's Call's start, then a Harpie's Pet Dragon from the
/// Deck; Harpies +800 ATK; once per turn every Harpie about to be destroyed
/// together (battle or card effect) survives. Here: the same.
#[test]
fn harpie_nest_starts_with_harpies_and_the_pet_dragon() {
    let d = fresh([&["harpie_lady_sisters_nest"], &[]], deck(&[HARPIE_LADY, HARPIE_LADY, PET_DRAGON]));
    let mut d = d;
    settle(&mut d, true);
    assert_eq!(count(&d.players[0].hand, HARPIE_LADY), 2);
    assert_eq!(on_field(&d, 0), vec![PET_DRAGON]);
    let z = d.players[0].monsters.iter().position(Option::is_some).unwrap();
    assert_eq!(d.atk(m(0, z)), 2000 + 800);
}

#[test]
fn harpie_nest_saves_its_harpies_from_one_destruction_a_turn() {
    let mut d = duel([&["harpie_lady_sisters_nest"], &[]], &[DARK_HOLE, DARK_HOLE], &[SILVER_FANG; 5]);
    up(&mut d, 0, 0, HARPIE_LADY);
    up(&mut d, 0, 1, HARPIE_LADY);
    up(&mut d, 0, 2, SILVER_FANG);
    up(&mut d, 1, 0, CELTIC);
    play(&mut d, 0, DARK_HOLE, vec![]);
    assert_eq!(on_field(&d, 0), vec![HARPIE_LADY, HARPIE_LADY], "both Harpies survive, not the Silver Fang");
    assert!(on_field(&d, 1).is_empty());
    play(&mut d, 0, DARK_HOLE, vec![]);
    assert!(on_field(&d, 0).is_empty(), "once per turn");
}

// ------------------------------------------------------------------ Tyrant's Throne

/// Upstream: while you control exactly 1 monster, +1,200 ATK, a second
/// attack, and immunity to the opponent's Spells. Here: the same.
#[test]
fn tyrants_throne_empowers_a_lone_monster() {
    let mut d = duel([&["tyrants_throne"], &[]], &[], &[SILVER_FANG; 5]);
    up(&mut d, 0, 0, CELTIC);
    assert_eq!(d.atk(m(0, 0)), 1400 + 1200);
    attack(&mut d, 0, None);
    assert!(can_attack(&d, 0), "a second attack");
    attack(&mut d, 0, None);
    assert_eq!(d.players[1].lp, 8000 - 2 * 2600);

    // Two monsters: none of it.
    let mut d = duel([&["tyrants_throne"], &[]], &[], &[SILVER_FANG; 5]);
    up(&mut d, 0, 0, CELTIC);
    up(&mut d, 0, 1, CELTIC);
    assert_eq!(d.atk(m(0, 0)), 1400);
    attack(&mut d, 0, None);
    assert!(!can_attack(&d, 0));
}

#[test]
fn tyrants_throne_shields_a_lone_monster_from_the_opponents_spells() {
    let mut d = duel([&["tyrants_throne"], &[]], &[], &[SILVER_FANG; 5]);
    play_to_main1(&mut d, 4);
    up(&mut d, 0, 0, CELTIC);
    up(&mut d, 1, 0, CELTIC);
    d.players[1].hand.push(DARK_HOLE);
    play(&mut d, 1, DARK_HOLE, vec![]);
    assert_eq!(on_field(&d, 0), vec![CELTIC], "unaffected");
    assert!(on_field(&d, 1).is_empty());
}

// ------------------------------------------------------------------ Grimoire of Greed

/// Upstream: at the first Draw Phase of the Duel (its first moment with
/// prompts), draw 6 then discard 5. Here: the same, with `duel_start`, at
/// that moment.
#[test]
fn grimoire_of_greed_draws_six_and_discards_five() {
    let mut d = fresh([&["grimoire_of_greed"], &[]], deck(&[]));
    let opening = fresh([&[], &[]], deck(&[])).players[0].hand.len();
    settle(&mut d, true);
    assert_eq!(d.players[0].hand.len(), opening + 1);
    assert_eq!(d.players[0].graveyard.len(), 5);
    assert_eq!(d.players[0].deck.len(), 40 - opening - 6);
}

// ------------------------------------------------------------------ Level Up Chain

/// Upstream: Level One's and LEVEL UP's start, LV monsters +500 ATK and
/// immune to the opponent's monster effects. Here: the same; the immunity
/// stops what the effects do to them and their continuous ATK/DEF changes.
#[test]
fn level_up_chain_starts_with_an_lv_monster_and_level_up() {
    let d = fresh([&["level_up_chain"], &[]], deck(&[INSECT_LV1]));
    assert!(d.players[0].hand.contains(&INSECT_LV1));
    assert!(d.players[0].hand.contains(&LEVEL_UP));
}

#[test]
fn level_up_chain_shields_lv_monsters_from_the_opponents_monster_effects() {
    for (sigils, stays) in [(&["level_up_chain"][..], true), (&[][..], false)] {
        let mut d = duel([sigils, &[]], &[], &[SILVER_FANG; 5]);
        play_to_main1(&mut d, 4);
        up(&mut d, 0, 0, INSECT_LV3);
        d.players[1].monsters[0] = Some(FieldCard::new(HANE_HANE, Position::FaceDownDefense, 0));
        if stays {
            assert_eq!(d.atk(m(0, 0)), 1400 + 500);
        }
        d.apply(Action::FlipSummon { zone: 0 }).unwrap();
        settle(&mut d, true);
        assert_eq!(on_field(&d, 0) == vec![INSECT_LV3], stays, "with the sigil: {stays}");
    }
}

// ------------------------------------------------------------------ Gate

/// Upstream: the trio from the Deck at the start (not those already in the
/// hand), and Jin Trio's three effects on the trio and Gate Guardian,
/// whatever else you control: the negation once per turn for each of them,
/// the Gate Guardian summon once per turn in all. Here: the same.
#[test]
fn ultimate_gate_combination_brings_the_trio_and_calls_gate_guardian() {
    let d = fresh([&["ultimate_gate_combination"], &[]], deck(&[SANGA, KAZEJIN, SUIJIN]));
    for c in [SANGA, KAZEJIN, SUIJIN] {
        assert!(d.players[0].hand.contains(&c));
    }

    let mut d = duel([&["ultimate_gate_combination"], &[]], &[], &[GATE_GUARDIAN, SILVER_FANG]);
    up(&mut d, 0, 0, SANGA);
    let use_it = d
        .legal_actions()
        .into_iter()
        .find(|a| matches!(a, Action::Activate { source, .. } if source.loc == Location::Sigil))
        .expect("the Gate Guardian summon is offered");
    d.apply(use_it).unwrap();
    settle(&mut d, true);
    assert!(on_field(&d, 0).contains(&GATE_GUARDIAN), "one of the trio is enough");
    // Gate Guardian's attack zeroes the attacked monster.
    let gate = d.players[0].monsters.iter().position(|m| m.as_ref().is_some_and(|m| m.card == GATE_GUARDIAN)).unwrap();
    d.players[0].monsters[gate].as_mut().unwrap().placed_turn = 0;
    up(&mut d, 1, 0, BEWD);
    attack(&mut d, gate, Some(0));
    assert_eq!(d.players[1].lp, 8000 - 3750);
}

// ------------------------------------------------------------------ Final Message

/// Upstream: the Destiny Board pieces the card pool lacks join it when the
/// relic is made; Destiny Board from the Deck at the start; the pieces can't
/// be targeted. Here: the same (upstream also leaves out decks not built
/// from the card pool).
#[test]
fn final_message_completes_the_destiny_board_set() {
    let db = db();
    let data = data();
    let mut s = SaveData::new(Mode::Rogue, 0, StartKind::Starter, &db, Some(&data), 5);
    let mut run = RogueRun::new(&data, 1);
    run.stage = Stage::Ready;
    run.round = 2;
    run.sigils = vec!["destiny_hourglass".into()];
    run.shop = Some(ShopOffer { sigils: vec![("sealed_fate".into(), false)], ..Default::default() });
    s.rogue = Some(run);
    s.coins = 1000;
    *s.trunk.entry(MESSAGE_I).or_insert(0) += 1;
    let held = |s: &SaveData, id| s.owned(id);
    let before: Vec<usize> = [DESTINY_BOARD, MESSAGE_N, MESSAGE_A, MESSAGE_L].iter().map(|&id| held(&s, id)).collect();
    s.buy_offer_sigil(&data, 0).unwrap();
    assert!(s.rogue.as_ref().unwrap().sigils.contains(&"final_message".to_string()));
    assert_eq!(held(&s, MESSAGE_I), 1, "already held");
    for (i, id) in [DESTINY_BOARD, MESSAGE_N, MESSAGE_A, MESSAGE_L].into_iter().enumerate() {
        assert_eq!(held(&s, id), before[i].max(1), "{id}");
    }

    let d = fresh([&["final_message"], &[]], deck(&[DESTINY_BOARD]));
    assert!(d.players[0].hand.contains(&DESTINY_BOARD));
}

// ------------------------------------------------------------------ Living Traps

/// Upstream: a random Trap Monster card from the Deck at the start; Trap
/// Monsters +600 ATK/DEF, safe from the opponent's Spell/Trap effects; the
/// first time each Duel a Trap Monster is Special Summoned, you may Set a
/// different one from the Deck (or none: the chance is spent either way).
/// Here: the same.
#[test]
fn living_traps_sets_another_trap_monster() {
    let d = fresh([&["living_traps"], &[]], deck(&[APOPHIS]));
    assert!(d.players[0].hand.contains(&APOPHIS));

    let mut d = duel([&["living_traps"], &[]], &[], &[APOPHIS, METAL_SLIME, SILVER_FANG]);
    d.players[0].spell_traps[0] = Some(FieldCard::new(APOPHIS, Position::FaceDownDefense, 0));
    d.apply(Action::Activate { source: CardRef::spell_trap(0, 0), targets: vec![] }).unwrap();
    settle(&mut d, true);
    let apophis = d.players[0].monsters.iter().position(|m| m.as_ref().is_some_and(|m| m.card == APOPHIS)).unwrap();
    assert_eq!(d.atk(m(0, apophis)), 1600 + 600);
    let set: Vec<CardId> = d.players[0].spell_traps.iter().flatten().filter(|s| !s.position.is_face_up()).map(|s| s.card).collect();
    assert_eq!(set, vec![METAL_SLIME], "a different one");
    assert_eq!(count(&d.players[0].deck, APOPHIS), 1);
}

// ------------------------------------------------------------------ the fixes

#[test]
fn gadget_gadget_calls_only_as_many_as_fit() {
    let mut d = duel([&["gadget_gadget"], &[]], &[RED_GADGET], &[YELLOW_GADGET, GREEN_GADGET, STRONGHOLD]);
    for z in 0..3 {
        up(&mut d, 0, z, CELTIC);
    }
    summon(&mut d, RED_GADGET);
    let gadgets = on_field(&d, 0).into_iter().filter(|&c| c != CELTIC).count();
    assert_eq!(gadgets, 2, "Red and one more: one free zone");
    assert!(d.players[0].hand.contains(&STRONGHOLD));

    // No free zone: no Gadget, but the Stronghold still.
    let mut d = duel([&["gadget_gadget"], &[]], &[RED_GADGET], &[YELLOW_GADGET, STRONGHOLD]);
    for z in 0..4 {
        up(&mut d, 0, z, CELTIC);
    }
    summon(&mut d, RED_GADGET);
    assert_eq!(count(&d.players[0].deck, YELLOW_GADGET), 1);
    assert!(d.players[0].hand.contains(&STRONGHOLD));
}

#[test]
fn ultimate_gate_combination_negates_once_per_turn_for_each_holder() {
    // Each of the opponent's Dark Holes is negated and goes back to their
    // hand, once by each holder; the third resolves.
    for (holders, negated) in [(&[SANGA][..], 1), (&[SANGA, KAZEJIN][..], 2)] {
        let mut d = duel([&["ultimate_gate_combination"], &[]], &[], &[SILVER_FANG; 10]);
        play_to_main1(&mut d, 4);
        for (z, &h) in holders.iter().enumerate() {
            up(&mut d, 0, z, h);
        }
        d.players[1].hand.push(DARK_HOLE);
        let mut times = 0;
        while on_field(&d, 0).len() == holders.len() && d.players[1].hand.contains(&DARK_HOLE) {
            play(&mut d, 1, DARK_HOLE, vec![]);
            times += 1;
            assert!(times <= 3);
        }
        assert_eq!(times, negated + 1, "{holders:?}");
        assert!(on_field(&d, 0).is_empty());
    }
}

#[test]
fn ultimate_gate_combination_and_maelstrom_count_apart() {
    // Suijin is WATER: Maelstrom's use doesn't spend the Gate negation.
    let mut d = duel([&["ultimate_gate_combination", "maelstrom"], &[]], &[], &[SILVER_FANG; 10]);
    for z in 0..3 {
        up(&mut d, 0, z, SUIJIN);
    }
    up(&mut d, 1, 0, CELTIC);
    let maelstrom = d
        .legal_actions()
        .into_iter()
        .find(|a| matches!(a, Action::Activate { source, targets } if source.loc == Location::Sigil && targets.contains(&m(0, 0)) && targets.contains(&m(1, 0))))
        .expect("Maelstrom, used by the first Suijin");
    d.apply(maelstrom).unwrap();
    settle(&mut d, false);
    assert!(d.players[1].hand.contains(&CELTIC));
    // The opponent's turn: only the first Suijin, Maelstrom's user, is left.
    play_to_main1(&mut d, 4);
    d.players[0].monsters[1] = None;
    d.players[0].monsters[2] = None;
    d.players[1].hand.push(DARK_HOLE);
    play(&mut d, 1, DARK_HOLE, vec![]);
    assert_eq!(on_field(&d, 0), vec![SUIJIN], "negated");
}

#[test]
fn living_traps_spends_its_chance_with_nothing_to_set() {
    let mut d = duel([&["living_traps"], &[]], &[], &[SILVER_FANG, SILVER_FANG]);
    d.players[0].spell_traps[0] = Some(FieldCard::new(APOPHIS, Position::FaceDownDefense, 0));
    d.players[0].spell_traps[1] = Some(FieldCard::new(APOPHIS, Position::FaceDownDefense, 0));
    d.apply(Action::Activate { source: CardRef::spell_trap(0, 0), targets: vec![] }).unwrap();
    settle(&mut d, true);
    // A Trap Monster reaches the Deck: the chance is gone.
    d.players[0].deck.push(METAL_SLIME);
    d.apply(Action::Activate { source: CardRef::spell_trap(0, 1), targets: vec![] }).unwrap();
    settle(&mut d, true);
    assert_eq!(count(&d.players[0].deck, METAL_SLIME), 1);
}
