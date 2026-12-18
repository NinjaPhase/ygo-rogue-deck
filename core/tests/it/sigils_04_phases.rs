//! Rogue: the phase, token and summoning sigils (ygo-rogue-duelist's
//! relics), against the real card database and sigil data.

use std::sync::OnceLock;

use duel_core::engine::PromptKind;
use duel_core::rogue::*;
use duel_core::state::FieldCard;
use duel_core::*;

const DB_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/data/cards/cards.db");
const ROGUE_DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/data/rogue");

const SILVER_FANG: CardId = 90357090; // EARTH beast normal L3 1200/800
const CELTIC: CardId = 91152256; // EARTH warrior normal L4 1400/1200
const AXE_RAIDER: CardId = 48305365; // EARTH warrior normal L4 1700/1150
const FERAL_IMP: CardId = 41392891; // DARK fiend normal L4 1300/1400
const BEAN_SOLDIER: CardId = 84990171; // EARTH plant normal L4 1400/1300
const LARVAE_MOTH: CardId = 87756343; // EARTH insect L2 500/400
const PETIT_MOTH: CardId = 58192742; // EARTH insect L1 300/200
const ORION: CardId = 2971090; // LIGHT fairy normal L5 1800/1500
const MECHANICALCHASER: CardId = 7359741; // DARK machine normal L4 1850/800
const WOOD_REMAINS: CardId = 17733394; // DARK zombie normal L3 1000/900
const LUSTER_DRAGON: CardId = 11091375; // WIND dragon normal L4 1900/1600
const BEWD: CardId = 89631139; // LIGHT dragon normal L8 3000/2500
const REBD: CardId = 74677422; // DARK dragon normal L7 2400/2000
const SHINING: CardId = 53347303; // Blue-Eyes Shining Dragon
const BLACK_SKULL: CardId = 11901678; // Fusion: Summoned Skull + Red-Eyes B. Dragon
const DARK_PALADIN: CardId = 98502113; // Fusion: Dark Magician + Buster Blader
const HOSHININGEN: CardId = 67629977; // LIGHT fairy L2
const WINGWEAVER: CardId = 31447217; // LIGHT fairy normal L7
const SANCTUARY: CardId = 56433456;
const ROYAL_LIBRARY: CardId = 70791313; // Royal Magical Library (Spell Counters)
const DARK_HOLE: CardId = 53129443;
const POT: CardId = 55144522; // Pot of Greed
const MOTH_TOKEN: CardId = 190000057; // upstream's custom "Moth Token" (assets/data/rogue/tokens.json)
const LAMB_TOKEN: CardId = 60764582;
const CLONE_TOKEN: CardId = 86871615; // "Clone Token"

fn db() -> CardDb {
    static DB: OnceLock<CardDb> = OnceLock::new();
    DB.get_or_init(|| CardDb::load(DB_PATH).unwrap()).clone()
}

fn data() -> RogueData {
    RogueData::load(ROGUE_DIR).unwrap()
}

/// A new duel (turn 1's Draw Phase) where player 0 holds `sigils`, with
/// `deck` and `extra`; Celtics for player 1.
fn fresh(sigils: &[&str], deck: Vec<CardId>, extra: &[CardId], first_player: PlayerId) -> Duel {
    let data = data();
    let mut cards: [Vec<SigilCard>; 2] = Default::default();
    cards[0] = sigils.iter().filter_map(|s| data.sigil(s).unwrap().duel_card()).collect();
    let mut boosts: [Vec<StatBoost>; 2] = Default::default();
    boosts[0] = sigils.iter().flat_map(|s| data.sigil(s).unwrap().boosts()).collect();
    let mut ex: [Vec<CardId>; 2] = Default::default();
    ex[0] = extra.to_vec();
    let cfg = DuelConfig { seed: 0, first_player, sigils: cards, boosts, extra: ex, ..Default::default() };
    Duel::new(db(), [deck, vec![CELTIC; 40]], cfg).unwrap().0
}

/// Player 0, holding `sigils`, in Main Phase 1 of turn 3 with `hand` and
/// `deck` (the deck's last card is drawn first); Celtics for player 1.
fn duel(sigils: &[&str], hand: &[CardId], deck: &[CardId]) -> Duel {
    duel_extra(sigils, hand, deck, &[])
}

fn duel_extra(sigils: &[&str], hand: &[CardId], deck: &[CardId], extra: &[CardId]) -> Duel {
    let mut d = fresh(sigils, vec![SILVER_FANG; 40], extra, 0);
    play_to(&mut d, 1, false, &[]);
    d.players[0].lp = 8000;
    d.turn = 3;
    d.players[0].hand = hand.to_vec();
    d.players[0].deck = deck.to_vec();
    d.players[0].monsters = Default::default();
    d.players[0].graveyard.clear();
    d.players[0].banished.clear();
    d
}

fn up(d: &mut Duel, p: PlayerId, zone: usize, id: CardId) {
    d.players[p].monsters[zone] = Some(FieldCard::new(id, Position::FaceUpAttack, 0));
}

fn set_st(d: &mut Duel, p: PlayerId, zone: usize, id: CardId) {
    d.players[p].spell_traps[zone] = Some(FieldCard::new(id, Position::FaceDownDefense, 0));
}

fn sigil(i: usize) -> CardRef {
    CardRef::sigil(0, i)
}

fn on_field(d: &Duel, p: PlayerId) -> Vec<CardId> {
    d.players[p].monsters.iter().flatten().map(|m| m.card).collect()
}

fn mref(d: &Duel, p: PlayerId, id: CardId) -> CardRef {
    let z = d.players[p].monsters.iter().position(|m| m.as_ref().is_some_and(|m| m.card == id)).expect("on the field");
    CardRef::monster(p, z)
}

fn sigil_actions(d: &Duel) -> Vec<Action> {
    d.legal_actions().into_iter().filter(|a| matches!(a, Action::Activate { source, .. } if source.loc == Location::Sigil)).collect()
}

/// Play on until idle in a Main Phase: picks take the first card whose id
/// is in `prefer` (else the first offered), every other window passes; the
/// sigils' optional effects are used when `use_sigils`.
fn settle(d: &mut Duel, use_sigils: bool, prefer: &[CardId]) -> Vec<Event> {
    let mut ev = Vec::new();
    for _ in 0..300 {
        let legal = d.legal_actions();
        if d.prompt().kind == PromptKind::Idle && legal.contains(&Action::NextPhase) {
            return ev;
        }
        let sigil_use = legal
            .iter()
            .find(|a| use_sigils && matches!(a, Action::Activate { source, .. } if source.loc == Location::Sigil))
            .cloned();
        let picks: Vec<&Action> = legal.iter().filter(|a| matches!(a, Action::Pick { .. })).collect();
        let pick = picks
            .iter()
            .find(|a| matches!(a, Action::Pick { card } if d.card_at(*card).is_some_and(|c| prefer.contains(&c))))
            .or(picks.first())
            .map(|a| (*a).clone());
        let a = sigil_use
            .or(pick)
            .or_else(|| legal.contains(&Action::Pass).then_some(Action::Pass))
            .unwrap_or_else(|| legal[0].clone());
        ev.extend(d.apply(a).unwrap());
    }
    panic!("never settled");
}

/// Plays on (passing) until Main Phase 1 of `turn`.
fn play_to(d: &mut Duel, turn: u32, use_sigils: bool, prefer: &[CardId]) -> Vec<Event> {
    let mut ev = Vec::new();
    for _ in 0..100 {
        ev.extend(settle(d, use_sigils, prefer));
        if d.turn == turn && d.phase == Phase::Main1 {
            return ev;
        }
        ev.extend(d.apply(Action::NextPhase).unwrap());
    }
    panic!("never reached turn {turn}");
}

/// Normal Summon `id` from player `p`'s hand without Tributes.
fn summon(d: &mut Duel, p: PlayerId, id: CardId) {
    let idx = d.players[p].hand.iter().position(|&c| c == id).unwrap();
    let a = d
        .legal_actions()
        .into_iter()
        .find(|a| matches!(a, Action::NormalSummon { hand_idx, .. } if *hand_idx == idx))
        .expect("it can be Normal Summoned");
    d.apply(a).unwrap();
}

/// `p` activates the spell `id` in their hand.
fn cast(d: &mut Duel, p: PlayerId, id: CardId) {
    let idx = d.players[p].hand.iter().position(|&c| c == id).unwrap();
    d.apply(Action::Activate { source: CardRef::hand(p, idx), targets: vec![] }).unwrap();
}

// ------------------------------------------------------------------ data

#[test]
fn the_phase_sigils_load_with_upstream_prices() {
    let data = data();
    for (id, price) in [
        ("moth_brood", 90),
        ("pollinator", 85),
        ("jar_of_echoes", 90),
        ("waning_star", 95),
        ("returning_tide", 300),
        ("omni_banishment", 80),
        ("spell_provider", 60),
        ("typhoon", 135),
        ("machine_duplication", 110),
        ("stars_aligned", 100),
        ("token_defender", 90),
        ("the_creator", 300),
        ("restless_dead", 100),
        ("parting_gift", 80),
        ("echo_glass", 100),
        ("herald_of_heaven", 100),
        ("dark_lotus", 500),
        ("twin_eyes", 150),
        ("dragon_lords_decree", 90),
        ("blue_eyes_radiance", 85),
        ("dragon_blood_fusion", 100),
    ] {
        let s = data.sigil(id).unwrap_or_else(|| panic!("no sigil {id}"));
        assert_eq!(s.price, price, "{id}");
        assert!(s.has_effects() && !s.has_boost(), "{id}");
        assert!(s.text().starts_with("Once per") || id == "token_defender", "{id}: {}", s.text());
    }
}

// ------------------------------------------------------------------ tokens

/// Upstream: the Insect with the highest ATK is picked without a prompt;
/// the halves round up; the "Moth Token" is EARTH. Here: the same.
#[test]
fn moth_brood_summons_a_half_copy_of_the_strongest_insect() {
    let mut d = duel(&["moth_brood"], &[], &[SILVER_FANG; 10]);
    up(&mut d, 0, 0, PETIT_MOTH);
    up(&mut d, 0, 1, LARVAE_MOTH);
    play_to(&mut d, 4, false, &[]);
    assert!(!on_field(&d, 0).contains(&MOTH_TOKEN), "not in the opponent's Standby Phase");
    play_to(&mut d, 5, false, &[]);
    let t = mref(&d, 0, MOTH_TOKEN);
    assert_eq!((d.atk(t), d.def(t), d.level_of(t)), (250, 200, 2));
    assert_eq!(d.race_of(t).as_deref(), Some("insect"));
    assert_eq!(d.players[0].monsters.iter().flatten().filter(|m| m.card == MOTH_TOKEN).count(), 1);

    // No Insect: no Token.
    let mut d = duel(&["moth_brood"], &[], &[SILVER_FANG; 10]);
    up(&mut d, 0, 0, CELTIC);
    play_to(&mut d, 5, false, &[]);
    assert_eq!(on_field(&d, 0), vec![CELTIC]);
}

/// Upstream: a Level 1 300/300 Insect "Moth Token" in Defense Position.
/// Here: the same.
#[test]
fn pollinator_summons_a_moth_token_in_your_end_phase() {
    let mut d = duel(&["pollinator"], &[], &[SILVER_FANG; 10]);
    up(&mut d, 0, 0, BEAN_SOLDIER);
    play_to(&mut d, 5, false, &[]);
    let tokens: Vec<_> = d.players[0].monsters.iter().flatten().filter(|m| m.card == MOTH_TOKEN).collect();
    assert_eq!(tokens.len(), 1, "your End Phase only, not your opponent's");
    assert_eq!(tokens[0].position, Position::FaceUpDefense);
    let t = mref(&d, 0, MOTH_TOKEN);
    assert_eq!((d.atk(t), d.def(t), d.level_of(t)), (300, 300, 1));

    let mut d = duel(&["pollinator"], &[], &[SILVER_FANG; 10]);
    up(&mut d, 0, 0, CELTIC);
    play_to(&mut d, 5, false, &[]);
    assert_eq!(on_field(&d, 0), vec![CELTIC]);
}

/// Upstream: the Clone Token is a custom DARK Machine card. Here: the
/// card database's "Clone Token", a Machine with the target's Level and
/// Attribute and half its ATK/DEF (as upstream's copy).
#[test]
fn machine_duplication_clones_a_machine_at_half_strength() {
    let mut d = duel(&["machine_duplication"], &[], &[SILVER_FANG; 10]);
    up(&mut d, 0, 0, MECHANICALCHASER);
    play_to(&mut d, 4, true, &[]);
    let t = mref(&d, 0, CLONE_TOKEN);
    assert_eq!((d.atk(t), d.def(t), d.level_of(t)), (925, 400, 4));
    assert_eq!(d.race_of(t).as_deref(), Some("machine"));
    assert_eq!(d.attribute_of(t).as_deref(), Some("dark"));
    assert_eq!(d.field_card(t).unwrap().position, Position::FaceUpAttack);
    // Only in your End Phase: none came in the opponent's.
    play_to(&mut d, 5, true, &[]);
    assert_eq!(d.players[0].monsters.iter().flatten().filter(|m| m.card == CLONE_TOKEN).count(), 1);

    // Declined: nothing.
    let mut d = duel(&["machine_duplication"], &[], &[SILVER_FANG; 10]);
    up(&mut d, 0, 0, MECHANICALCHASER);
    play_to(&mut d, 4, false, &[]);
    assert_eq!(on_field(&d, 0), vec![MECHANICALCHASER]);

    // No Machine: nothing.
    let mut d = duel(&["machine_duplication"], &[], &[SILVER_FANG; 10]);
    up(&mut d, 0, 0, CELTIC);
    play_to(&mut d, 4, true, &[]);
    assert_eq!(on_field(&d, 0), vec![CELTIC]);
}

#[test]
fn token_defender_guards_an_empty_field() {
    let mut d = duel(&["token_defender"], &[], &[SILVER_FANG; 10]);
    play_to(&mut d, 4, false, &[]);
    assert_eq!(on_field(&d, 0), vec![LAMB_TOKEN]);
    assert_eq!(d.field_card(mref(&d, 0, LAMB_TOKEN)).unwrap().position, Position::FaceUpDefense);
    // You control a monster now: no second Lamb.
    play_to(&mut d, 6, false, &[]);
    assert_eq!(on_field(&d, 0), vec![LAMB_TOKEN]);

    let mut d = duel(&["token_defender"], &[], &[SILVER_FANG; 10]);
    up(&mut d, 0, 0, CELTIC);
    play_to(&mut d, 4, false, &[]);
    assert_eq!(on_field(&d, 0), vec![CELTIC]);
}

// ------------------------------------------------------------------ Standby Phase

#[test]
fn jar_of_echoes_sets_a_face_up_monster_in_your_standby_phase() {
    let mut d = duel(&["jar_of_echoes"], &[], &[SILVER_FANG; 10]);
    up(&mut d, 0, 0, CELTIC);
    up(&mut d, 0, 1, AXE_RAIDER);
    play_to(&mut d, 4, false, &[]);
    assert!(d.players[0].monsters.iter().flatten().all(|m| m.position == Position::FaceUpAttack), "not on their turn");
    play_to(&mut d, 5, false, &[]);
    let down = d.players[0].monsters.iter().flatten().filter(|m| m.position == Position::FaceDownDefense).count();
    assert_eq!(down, 1, "just 1 monster");

    // A Token can't be Set.
    let mut d = duel(&["jar_of_echoes"], &[], &[SILVER_FANG; 10]);
    up(&mut d, 0, 0, LAMB_TOKEN);
    play_to(&mut d, 5, false, &[]);
    assert_eq!(d.players[0].monsters[0].as_ref().unwrap().position, Position::FaceUpAttack);
}

/// Upstream: the monster keeps its lower Level on the field until the end
/// of the turn. Here: the same (`moved_level_down`).
#[test]
fn waning_star_lowers_a_random_monster_in_hand_for_the_turn() {
    let mut d = duel(&["waning_star"], &[ORION], &[PETIT_MOTH; 10]);
    let orion = |d: &Duel| CardRef::hand(0, d.players[0].hand.iter().position(|&c| c == ORION).unwrap());
    play_to(&mut d, 4, false, &[]);
    assert_eq!(d.level_of(orion(&d)), 5, "not in the opponent's Standby Phase");
    play_to(&mut d, 5, false, &[]);
    // Orion is the only Level 2 or higher monster in the hand.
    assert_eq!(d.level_of(orion(&d)), 4);
    let idx = orion(&d).idx;
    assert!(d.legal_actions().contains(&Action::NormalSummon { hand_idx: idx, tributes: vec![] }), "no Tribute now");
    // The next turn it is Level 5 again (no Level 2+ monster was drawn).
    d.players[0].hand.retain(|&c| c == ORION);
    play_to(&mut d, 6, false, &[]);
    assert_eq!(d.level_of(orion(&d)), 5);
}

#[test]
fn returning_tide_bounces_a_spell_trap_from_either_field() {
    let mut d = duel(&["returning_tide"], &[], &[SILVER_FANG; 10]);
    set_st(&mut d, 1, 0, POT);
    set_st(&mut d, 0, 0, DARK_HOLE);
    play_to(&mut d, 4, false, &[]);
    assert!(d.players[1].spell_traps[0].is_some(), "not in the opponent's Standby Phase");
    play_to(&mut d, 5, false, &[POT]);
    assert!(d.players[1].spell_traps[0].is_none());
    assert!(d.players[1].hand.contains(&POT));
    assert!(d.players[0].spell_traps[0].is_some(), "just 1 card");
}

/// Upstream: a Yes/No, then the card, and the Deck is shuffled.
#[test]
fn omni_banishment_may_banish_a_card_from_your_deck() {
    let mut d = duel(&["omni_banishment"], &[], &[SILVER_FANG, CELTIC, FERAL_IMP, SILVER_FANG, SILVER_FANG]);
    play_to(&mut d, 5, true, &[FERAL_IMP]);
    assert_eq!(d.players[0].banished, vec![FERAL_IMP], "once, in your own Standby Phase");

    let mut d = duel(&["omni_banishment"], &[], &[SILVER_FANG; 5]);
    play_to(&mut d, 5, false, &[]);
    assert!(d.players[0].banished.is_empty(), "it can be declined");
}

/// Upstream: with one card that can hold a Spell Counter it gets it at
/// once; with more, the player picks one or none.
#[test]
fn spell_provider_places_a_spell_counter() {
    let mut d = duel(&["spell_provider"], &[], &[SILVER_FANG; 10]);
    up(&mut d, 0, 0, ROYAL_LIBRARY);
    play_to(&mut d, 4, false, &[]);
    assert_eq!(d.players[0].monsters[0].as_ref().unwrap().spell_counters, 0, "not in the opponent's Standby Phase");
    play_to(&mut d, 5, false, &[]);
    assert_eq!(d.players[0].monsters[0].as_ref().unwrap().spell_counters, 1);

    // Nothing that can hold one: nothing.
    let mut d = duel(&["spell_provider"], &[], &[SILVER_FANG; 10]);
    up(&mut d, 0, 0, CELTIC);
    play_to(&mut d, 5, false, &[]);
    assert_eq!(d.players[0].monsters[0].as_ref().unwrap().spell_counters, 0);
}

#[test]
fn the_creator_revives_a_monster_each_standby_phase() {
    let mut d = duel(&["the_creator"], &[], &[SILVER_FANG; 10]);
    d.players[0].graveyard = vec![CELTIC, BEWD];
    play_to(&mut d, 4, false, &[]);
    assert_eq!(d.players[0].graveyard.len(), 2, "not in the opponent's Standby Phase");
    play_to(&mut d, 5, false, &[BEWD]);
    assert_eq!(on_field(&d, 0), vec![BEWD]);
    assert_eq!(d.players[0].graveyard, vec![CELTIC]);
    play_to(&mut d, 7, false, &[]);
    assert_eq!(on_field(&d, 0).len(), 2);
    assert!(d.players[0].graveyard.is_empty());
}

/// Upstream: the opponent's Standby Phase, a random Zombie, in Defense.
#[test]
fn restless_dead_raises_a_zombie_on_the_opponents_standby_phase() {
    let mut d = duel(&["restless_dead"], &[], &[SILVER_FANG; 10]);
    d.players[0].graveyard = vec![CELTIC, WOOD_REMAINS];
    play_to(&mut d, 4, false, &[]);
    assert_eq!(on_field(&d, 0), vec![WOOD_REMAINS]);
    assert_eq!(d.field_card(mref(&d, 0, WOOD_REMAINS)).unwrap().position, Position::FaceUpDefense);

    // You control a monster: nothing.
    let mut d = duel(&["restless_dead"], &[], &[SILVER_FANG; 10]);
    d.players[0].graveyard = vec![WOOD_REMAINS];
    up(&mut d, 0, 0, CELTIC);
    play_to(&mut d, 6, false, &[]);
    assert_eq!(on_field(&d, 0), vec![CELTIC]);
}

// ------------------------------------------------------------------ End Phase

#[test]
fn typhoon_trades_spell_traps_in_the_opponents_end_phase() {
    let mut d = duel(&["typhoon"], &[], &[SILVER_FANG; 10]);
    set_st(&mut d, 0, 0, DARK_HOLE);
    set_st(&mut d, 1, 0, POT);
    play_to(&mut d, 4, true, &[]);
    assert!(d.players[0].spell_traps[0].is_some() && d.players[1].spell_traps[0].is_some(), "not in your End Phase");
    play_to(&mut d, 5, true, &[]);
    assert!(d.players[0].spell_traps[0].is_none() && d.players[1].spell_traps[0].is_none());
    assert_eq!(d.players[0].graveyard, vec![DARK_HOLE]);
    assert_eq!(d.players[1].graveyard, vec![POT]);

    // Nothing of yours to destroy: nothing.
    let mut d = duel(&["typhoon"], &[], &[SILVER_FANG; 10]);
    set_st(&mut d, 1, 0, POT);
    play_to(&mut d, 5, true, &[]);
    assert!(d.players[1].spell_traps[0].is_some());
}

#[test]
fn stars_aligned_summons_a_matching_level_from_hand() {
    let mut d = duel(&["stars_aligned"], &[AXE_RAIDER, SILVER_FANG], &[SILVER_FANG; 10]);
    up(&mut d, 0, 0, CELTIC);
    d.players[0].graveyard = vec![FERAL_IMP];
    play_to(&mut d, 4, true, &[]);
    assert_eq!(on_field(&d, 0), vec![CELTIC, AXE_RAIDER]);
    assert_eq!(d.players[0].hand, vec![SILVER_FANG]);

    // A Level 3 in the GY: the Levels differ.
    let mut d = duel(&["stars_aligned"], &[AXE_RAIDER], &[SILVER_FANG; 10]);
    up(&mut d, 0, 0, CELTIC);
    d.players[0].graveyard = vec![FERAL_IMP, SILVER_FANG];
    play_to(&mut d, 4, true, &[]);
    assert_eq!(on_field(&d, 0), vec![CELTIC]);

    // An empty GY doesn't count.
    let mut d = duel(&["stars_aligned"], &[AXE_RAIDER], &[SILVER_FANG; 10]);
    up(&mut d, 0, 0, CELTIC);
    play_to(&mut d, 4, true, &[]);
    assert_eq!(on_field(&d, 0), vec![CELTIC]);
}

// ------------------------------------------------------------------ events

/// Upstream: any monster card of yours sent to your GY by the opponent's
/// card effect (not battle), once per turn.
#[test]
fn parting_gift_draws_when_the_opponent_sends_your_monster_to_the_gy() {
    let mut d = duel(&["parting_gift"], &[], &[SILVER_FANG; 10]);
    up(&mut d, 0, 0, CELTIC);
    up(&mut d, 0, 1, AXE_RAIDER);
    play_to(&mut d, 4, false, &[]);
    let hand = d.players[0].hand.len();
    d.players[1].hand.push(DARK_HOLE);
    cast(&mut d, 1, DARK_HOLE);
    settle(&mut d, false, &[]);
    assert!(on_field(&d, 0).is_empty());
    assert_eq!(d.players[0].hand.len(), hand + 1, "1 card for 2 monsters: once per turn");

    // Your own Dark Hole: no draw.
    let mut d = duel(&["parting_gift"], &[DARK_HOLE], &[SILVER_FANG; 10]);
    up(&mut d, 0, 0, CELTIC);
    cast(&mut d, 0, DARK_HOLE);
    settle(&mut d, false, &[]);
    assert!(d.players[0].hand.is_empty());
}

/// Upstream: Tokens are skipped; the relic waits for a real monster.
#[test]
fn echo_glass_copies_the_opponents_first_small_monster() {
    let mut d = duel(&["echo_glass"], &[CELTIC], &[SILVER_FANG; 10]);
    // Your own summon doesn't count.
    summon(&mut d, 0, CELTIC);
    settle(&mut d, false, &[]);
    assert!(d.players[0].hand.is_empty());
    play_to(&mut d, 4, false, &[]);
    let hand = d.players[0].hand.clone();
    d.players[1].hand.push(FERAL_IMP);
    summon(&mut d, 1, FERAL_IMP);
    settle(&mut d, false, &[]);
    assert_eq!(d.players[0].hand.len(), hand.len() + 1);
    assert_eq!(d.players[0].hand.last(), Some(&FERAL_IMP));
    assert_eq!(on_field(&d, 1), vec![FERAL_IMP], "a copy: theirs stays");
    // Once per Duel.
    d.players[1].normal_summoned_this_turn = false;
    d.players[1].hand.push(AXE_RAIDER);
    summon(&mut d, 1, AXE_RAIDER);
    settle(&mut d, false, &[]);
    assert_eq!(d.players[0].hand.len(), hand.len() + 1);
}

// ------------------------------------------------------------------ first Standby Phase

/// Upstream: only the first Standby Phase counts, even if nothing could be
/// summoned then.
#[test]
fn twin_eyes_calls_a_blue_eyes_or_red_eyes_in_your_first_standby_phase() {
    let mut deck = vec![SILVER_FANG; 38];
    deck.insert(0, BEWD);
    deck.insert(0, REBD);
    let mut d = fresh(&["twin_eyes"], deck, &[], 0);
    play_to(&mut d, 1, false, &[]);
    let field = on_field(&d, 0);
    assert_eq!(field.len(), 1);
    assert!(field[0] == BEWD || field[0] == REBD);
    assert_eq!(d.players[0].monsters.iter().flatten().next().unwrap().position, Position::FaceUpAttack);
    play_to(&mut d, 3, false, &[]);
    assert_eq!(on_field(&d, 0).len(), 1, "once per Duel");

    // Going second: your first Standby Phase is turn 2's.
    let mut deck = vec![SILVER_FANG; 39];
    deck.insert(0, BEWD);
    let mut d = fresh(&["twin_eyes"], deck, &[], 1);
    play_to(&mut d, 1, false, &[]);
    assert!(on_field(&d, 0).is_empty());
    play_to(&mut d, 2, false, &[]);
    assert_eq!(on_field(&d, 0), vec![BEWD]);

    // Nothing to summon the first time: never later.
    let mut d = fresh(&["twin_eyes"], vec![SILVER_FANG; 40], &[], 0);
    play_to(&mut d, 1, false, &[]);
    d.players[0].hand.push(BEWD);
    play_to(&mut d, 3, false, &[]);
    assert!(on_field(&d, 0).is_empty());
}

/// Upstream: once per Duel, at the start of your first Standby Phase.
#[test]
fn dark_lotus_summons_from_the_deck_or_extra_deck_on_your_first_standby() {
    let mut d = fresh(&["dark_lotus"], vec![SILVER_FANG; 40], &[BLACK_SKULL], 0);
    play_to(&mut d, 1, true, &[BLACK_SKULL]);
    assert_eq!(on_field(&d, 0), vec![BLACK_SKULL]);
    assert!(d.players[0].extra.is_empty());
    play_to(&mut d, 3, true, &[]);
    assert_eq!(on_field(&d, 0), vec![BLACK_SKULL], "once per Duel");

    // Declined: it doesn't come back.
    let mut d = fresh(&["dark_lotus"], vec![SILVER_FANG; 40], &[BLACK_SKULL], 0);
    play_to(&mut d, 1, false, &[]);
    play_to(&mut d, 3, true, &[]);
    assert!(on_field(&d, 0).is_empty());
}

// ------------------------------------------------------------------ ignition

/// Upstream: a summon procedure on each Level 7+ Fairy; either player's
/// Sanctuary counts. Here: an ignition effect of the sigil.
#[test]
fn herald_of_heaven_tributes_a_fairy_under_the_sanctuary() {
    let mut d = duel(&["herald_of_heaven"], &[], &[SILVER_FANG, WINGWEAVER]);
    up(&mut d, 0, 0, HOSHININGEN);
    assert!(sigil_actions(&d).is_empty(), "no Sanctuary");
    d.players[1].field_zone = Some(FieldCard::new(SANCTUARY, Position::FaceUpAttack, 0));
    let act = Action::Activate { source: sigil(0), targets: vec![CardRef::monster(0, 0)] };
    assert_eq!(sigil_actions(&d), vec![act.clone()]);
    d.apply(act).unwrap();
    settle(&mut d, false, &[]);
    assert_eq!(on_field(&d, 0), vec![WINGWEAVER]);
    assert_eq!(d.players[0].graveyard, vec![HOSHININGEN]);
    up(&mut d, 0, 1, HOSHININGEN);
    d.players[0].deck.push(WINGWEAVER);
    assert!(sigil_actions(&d).is_empty(), "once per Duel");
}

/// Upstream: the Dragon's own Summoning conditions still apply; it is a
/// summon procedure on the Dragon. Here: an ignition effect of the sigil,
/// and the Dragon to summon is chosen with the 2 to discard.
#[test]
fn dragon_lords_decree_discards_two_dragons_for_a_big_one() {
    let mut d = duel(&["dragon_lords_decree"], &[LUSTER_DRAGON, REBD, LUSTER_DRAGON, SHINING], &[]);
    // Blue-Eyes Shining Dragon can't be Special Summoned from the hand.
    let acts = sigil_actions(&d);
    assert!(acts.iter().all(|a| matches!(a, Action::Activate { targets, .. } if targets[0] == CardRef::hand(0, 1))));
    let act = acts
        .into_iter()
        .find(|a| matches!(a, Action::Activate { targets, .. } if targets[1..] == [CardRef::hand(0, 0), CardRef::hand(0, 2)]))
        .unwrap();
    d.apply(act).unwrap();
    settle(&mut d, false, &[]);
    assert_eq!(on_field(&d, 0), vec![REBD]);
    assert_eq!(d.players[0].graveyard, vec![LUSTER_DRAGON, LUSTER_DRAGON]);
    d.players[0].hand.extend([LUSTER_DRAGON, LUSTER_DRAGON, BEWD]);
    assert!(sigil_actions(&d).is_empty(), "once per Duel");

    // Only 2 Dragons: nothing to discard.
    let d = duel(&["dragon_lords_decree"], &[LUSTER_DRAGON, REBD], &[]);
    assert!(sigil_actions(&d).is_empty());
}

/// Upstream: unaffected by other card effects (relics and curses still
/// apply). Here: the same; other cards' effects don't reach it as they
/// resolve, nor do their continuous ATK/DEF changes (Field Spells, equips,
/// boosts from face-up cards).
#[test]
fn blue_eyes_radiance_calls_an_unaffected_shining_dragon() {
    let mut d = duel(&["blue_eyes_radiance"], &[BEWD, DARK_HOLE, BEWD], &[SILVER_FANG, SHINING]);
    up(&mut d, 0, 0, BEWD);
    let act = Action::Activate {
        source: sigil(0),
        targets: vec![CardRef::hand(0, 0), CardRef::hand(0, 2), CardRef::monster(0, 0)],
    };
    assert!(sigil_actions(&d).contains(&act));
    d.apply(act).unwrap();
    settle(&mut d, false, &[]);
    assert_eq!(on_field(&d, 0), vec![SHINING]);
    assert_eq!(d.players[0].graveyard, vec![BEWD; 3]);
    // Once per turn.
    d.players[0].hand.extend([BEWD, BEWD, BEWD]);
    d.players[0].deck.push(SHINING);
    assert!(sigil_actions(&d).is_empty());
    d.players[0].hand.retain(|&c| c != BEWD);
    // Dark Hole doesn't reach it, through the opponent's next turn.
    up(&mut d, 1, 0, CELTIC);
    cast(&mut d, 0, DARK_HOLE);
    settle(&mut d, false, &[]);
    assert_eq!(on_field(&d, 0), vec![SHINING]);
    assert!(on_field(&d, 1).is_empty());
    play_to(&mut d, 4, false, &[]);
    d.players[1].hand.push(DARK_HOLE);
    cast(&mut d, 1, DARK_HOLE);
    settle(&mut d, false, &[]);
    assert_eq!(on_field(&d, 0), vec![SHINING]);
    // In your next turn it is affected again.
    play_to(&mut d, 5, false, &[]);
    d.players[0].hand.push(DARK_HOLE);
    cast(&mut d, 0, DARK_HOLE);
    settle(&mut d, false, &[]);
    assert!(on_field(&d, 0).is_empty());
}

/// Upstream: a summon procedure on the Fusion Monster, not properly
/// summoned (it can't be revived). Here: an ignition effect of the sigil,
/// not properly summoned either.
#[test]
fn dragon_blood_fusion_trades_an_eyes_monster_for_its_fusion() {
    let mut d = duel_extra(&["dragon_blood_fusion"], &[], &[], &[DARK_PALADIN, BLACK_SKULL]);
    up(&mut d, 0, 0, CELTIC);
    assert!(sigil_actions(&d).is_empty(), "no Blue-Eyes or Red-Eyes");
    up(&mut d, 0, 1, REBD);
    let act = Action::Activate { source: sigil(0), targets: vec![CardRef::monster(0, 1)] };
    assert_eq!(sigil_actions(&d), vec![act.clone()]);
    d.apply(act).unwrap();
    settle(&mut d, false, &[]);
    assert_eq!(on_field(&d, 0), vec![CELTIC, BLACK_SKULL]);
    assert_eq!(d.players[0].banished, vec![REBD]);
    assert_eq!(d.players[0].extra, vec![DARK_PALADIN]);
    // Once per turn.
    up(&mut d, 0, 2, REBD);
    d.players[0].extra.push(BLACK_SKULL);
    assert!(sigil_actions(&d).is_empty());

    // No Fusion that lists it: nothing.
    let mut d = duel_extra(&["dragon_blood_fusion"], &[], &[], &[DARK_PALADIN]);
    up(&mut d, 0, 0, BEWD);
    assert!(sigil_actions(&d).is_empty());
}
