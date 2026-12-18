//! Rogue: the archetype sigils (ygo-rogue-duelist's relics: Magnet
//! Warriors, Guardians, the Gate trio, Sphinxes, Agents, Ninjas), against
//! the real card database and sigil data.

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
const ALPHA: CardId = 99785935; // Alpha The Magnet Warrior
const BETA: CardId = 39256679; // Beta The Magnet Warrior
const GAMMA: CardId = 11549357; // Gamma the Magnet Warrior
const VALKYRION: CardId = 75347539;
const GUARDIAN_CEAL: CardId = 10755153;
const STAR_BOW: CardId = 95638658; // Shooting Star Bow - Ceal
const GUARDIAN_GRARL: CardId = 47150851;
const GUARDIAN_SPHINX: CardId = 40659562; // Sphinx L5
const SANGA: CardId = 25955164;
const KAZEJIN: CardId = 62340868;
const SUIJIN: CardId = 98434877;
const GATE_GUARDIAN: CardId = 25833572;
const SPHINX_TELEIA: CardId = 51402177;
const PYRAMID: CardId = 53569894; // Pyramid of Light: mentions "Andro Sphinx"
const MERCURY: CardId = 38730226; // The Agent of Wisdom - Mercury
const VENUS: CardId = 64734921; // The Agent of Creation - Venus
const MARS: CardId = 91123920; // The Agent of Force - Mars
const SANCTUARY: CardId = 56433456;
const STRIKE_NINJA: CardId = 41006930;
const ARMED_NINJA: CardId = 9076207;
const DARK_HOLE: CardId = 53129443;
const MONSTER_REBORN: CardId = 83764718;
const CHANGE_OF_HEART: CardId = 4031928;
const MIRROR_FORCE: CardId = 44095762;
const AXE_OF_DESPAIR: CardId = 40619825;
const QUEENS_KNIGHT: CardId = 25652259; // L4
const KINGS_KNIGHT: CardId = 64788463; // L4
const JACKS_KNIGHT: CardId = 90876561; // L5
const RED_GADGET: CardId = 86445415; // searches Yellow
const YELLOW_GADGET: CardId = 13839120; // searches Green
const GREEN_GADGET: CardId = 41172955; // searches Red

fn db() -> CardDb {
    static DB: OnceLock<CardDb> = OnceLock::new();
    DB.get_or_init(|| CardDb::load(DB_PATH).unwrap()).clone()
}

fn data() -> RogueData {
    RogueData::load(ROGUE_DIR).unwrap()
}

/// Player 0, holding `sigils`, in Main Phase 1 of turn 3 with `hand` and
/// `deck` (the deck's last card is drawn first); Celtics for player 1.
fn duel(sigils: &[&str], hand: &[CardId], deck: &[CardId]) -> Duel {
    let data = data();
    let mut cards: [Vec<SigilCard>; 2] = Default::default();
    cards[0] = sigils.iter().filter_map(|s| data.sigil(s).unwrap().duel_card()).collect();
    let cfg = DuelConfig { seed: 0, first_player: 0, sigils: cards, ..Default::default() };
    let mut d = Duel::new(db(), [vec![SILVER_FANG; 40], vec![CELTIC; 40]], cfg).unwrap().0;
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

fn sigil(i: usize) -> CardRef {
    CardRef::sigil(0, i)
}

fn on_field(d: &Duel, p: PlayerId) -> Vec<CardId> {
    d.players[p].monsters.iter().flatten().map(|m| m.card).collect()
}

fn sigil_actions(d: &Duel) -> Vec<Action> {
    d.legal_actions().into_iter().filter(|a| matches!(a, Action::Activate { source, .. } if source.loc == Location::Sigil)).collect()
}

/// The cards offered by the pick being made now.
fn picks(d: &Duel) -> Vec<CardId> {
    d.legal_actions()
        .into_iter()
        .filter_map(|a| match a {
            Action::Pick { card } => d.card_at(card),
            _ => None,
        })
        .collect()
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
        ev.extend(d.apply(a.clone()).unwrap_or_else(|e| panic!("{a:?}: {e:?}")));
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

/// Player 0 Normal Summons `id` from the hand, Tributing the monsters in
/// these zones.
fn summon(d: &mut Duel, id: CardId, with: &[usize]) {
    let idx = d.players[0].hand.iter().position(|&c| c == id).unwrap();
    let a = d
        .legal_actions()
        .into_iter()
        .find(|a| matches!(a, Action::NormalSummon { hand_idx, tributes } if *hand_idx == idx && tributes == with))
        .expect("it can be Normal Summoned");
    d.apply(a).unwrap();
}

/// `p` activates the card `id` in their hand with these targets.
fn cast(d: &mut Duel, p: PlayerId, id: CardId, targets: Vec<CardRef>) {
    let idx = d.players[p].hand.iter().position(|&c| c == id).unwrap();
    d.apply(Action::Activate { source: CardRef::hand(p, idx), targets }).unwrap();
}

fn to_battle(d: &mut Duel) {
    while d.phase != Phase::Battle {
        d.apply(Action::NextPhase).unwrap();
    }
}

// ------------------------------------------------------------------ data

#[test]
fn the_archetype_sigils_load_with_upstream_prices() {
    let data = data();
    for (id, price) in [
        ("field_of_attraction", 90),
        ("guardians_call", 70),
        ("gate_calling", 80),
        ("jin_trio", 60),
        ("bond_of_egypt", 80),
        ("shadow_of_anubis", 90),
        ("the_divine_knowledge_from_agents", 150),
        ("blessing_of_mars", 100),
        ("substitution_jutsu", 95),
        ("court_audience", 90),
        ("gadget_call", 90),
    ] {
        let s = data.sigil(id).unwrap_or_else(|| panic!("no sigil {id}"));
        assert_eq!(s.price, price, "{id}");
        assert!(s.has_effects() && !s.has_boost() && !s.is_fusion(), "{id}");
    }
}

// ------------------------------------------------------------------ Magnet Warriors

/// Upstream: each Normal Summon of a "Magnet Warrior" adds one with a
/// different name, or Valkyrion; not once per turn. Here: the same.
#[test]
fn field_of_attraction_searches_another_magnet_warrior() {
    let mut d = duel(&["field_of_attraction"], &[ALPHA], &[ALPHA, BETA, VALKYRION, CELTIC]);
    summon(&mut d, ALPHA, &[]);
    let mut offered = Vec::new();
    for _ in 0..20 {
        offered = picks(&d);
        if !offered.is_empty() {
            break;
        }
        d.apply(Action::Pass).unwrap();
    }
    offered.sort_unstable();
    assert_eq!(offered, vec![BETA, VALKYRION], "not Alpha again, nor the Celtic");
    settle(&mut d, false, &[VALKYRION]);
    assert_eq!(d.players[0].hand, vec![VALKYRION]);

    // A Normal Summon of another monster adds nothing.
    let mut d = duel(&["field_of_attraction"], &[CELTIC], &[BETA, GAMMA]);
    summon(&mut d, CELTIC, &[]);
    settle(&mut d, false, &[]);
    assert!(d.players[0].hand.is_empty());
    assert_eq!(d.players[0].deck.len(), 2);
}

// ------------------------------------------------------------------ Guardians

/// Upstream: a summon procedure on each Guardian in the hand, once per
/// turn. Here: an ignition effect of the sigil that resolves at once (no
/// chain); the Guardian is properly summoned.
#[test]
fn guardians_call_summons_a_guardian_whose_equip_is_face_up() {
    let mut d = duel(&["guardians_call"], &[GUARDIAN_CEAL, GUARDIAN_GRARL, GUARDIAN_SPHINX, GUARDIAN_CEAL], &[SILVER_FANG; 5]);
    assert!(sigil_actions(&d).is_empty(), "no Equip Spell");
    d.players[0].spell_traps[0] = Some(FieldCard::new(STAR_BOW, Position::FaceUpAttack, 0));
    // Only Guardian Ceal: Grarl's Gravity Axe isn't there, and Guardian
    // Sphinx has no Equip Spell.
    let acts = sigil_actions(&d);
    assert_eq!(
        acts,
        vec![
            Action::Activate { source: sigil(0), targets: vec![CardRef::hand(0, 0)] },
            Action::Activate { source: sigil(0), targets: vec![CardRef::hand(0, 3)] },
        ]
    );
    d.apply(acts[0].clone()).unwrap();
    settle(&mut d, false, &[]);
    assert_eq!(on_field(&d, 0), vec![GUARDIAN_CEAL]);
    assert!(sigil_actions(&d).is_empty(), "once per turn");
    play_to(&mut d, 5, false, &[]);
    assert!(!sigil_actions(&d).is_empty(), "again next turn");
}

// ------------------------------------------------------------------ the Gate trio

/// Upstream: a Tribute or Special Summon of one of the trio Special Summons
/// another from the hand, once per turn (the relic's own summon is that
/// use). Here: the same.
#[test]
fn gate_calling_calls_another_of_the_trio_from_the_hand() {
    let mut d = duel(&["gate_calling"], &[SANGA, KAZEJIN, SUIJIN], &[]);
    up(&mut d, 0, 0, CELTIC);
    up(&mut d, 0, 1, CELTIC);
    summon(&mut d, SANGA, &[0, 1]);
    let mut offered = Vec::new();
    for _ in 0..20 {
        if !sigil_actions(&d).is_empty() {
            d.apply(sigil_actions(&d)[0].clone()).unwrap();
        }
        offered = picks(&d);
        if !offered.is_empty() {
            break;
        }
        d.apply(Action::Pass).unwrap();
    }
    offered.sort_unstable();
    assert_eq!(offered, vec![KAZEJIN, SUIJIN], "not Sanga again");
    settle(&mut d, true, &[KAZEJIN]);
    assert_eq!(on_field(&d, 0), vec![KAZEJIN, SANGA]);
    assert_eq!(d.players[0].hand, vec![SUIJIN], "once per turn: Kazejin's summon calls no one");
}

/// Upstream: the trio's effects depend on how many of them you control.
/// 1: the monster one attacks has 0 ATK from the start of the Damage Step to
/// the End Phase. Here: the same.
#[test]
fn jin_trio_zeroes_the_attacked_monster() {
    let mut d = duel(&["jin_trio"], &[], &[]);
    up(&mut d, 0, 0, SANGA);
    up(&mut d, 1, 0, BEWD);
    to_battle(&mut d);
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Monster(0) }).unwrap();
    settle(&mut d, false, &[]);
    assert_eq!(on_field(&d, 0), vec![SANGA], "Sanga (2600) beats a 0 ATK Blue-Eyes");
    assert!(on_field(&d, 1).is_empty());
    assert_eq!(d.players[1].lp, 8000 - 2600);

    // Without the sigil Sanga loses.
    let mut d = duel(&[], &[], &[]);
    up(&mut d, 0, 0, SANGA);
    up(&mut d, 1, 0, BEWD);
    to_battle(&mut d);
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Monster(0) }).unwrap();
    settle(&mut d, false, &[]);
    assert!(on_field(&d, 0).is_empty());
}

/// Upstream: 2 or more: a Quick Effect of each trio monster, once per turn
/// each, in the opponent's turn: negate a monster effect or Spell they
/// activate, then return that card to the hand. Here: a Quick Effect of the
/// sigil, used once per turn for each trio monster you control
/// (`times_per_turn_per`); the card ends negated and in the hand, as
/// upstream.
#[test]
fn jin_trio_bounces_the_opponents_spell_with_two_of_the_trio() {
    let mut d = duel(&["jin_trio"], &[], &[]);
    up(&mut d, 0, 0, SANGA);
    play_to(&mut d, 4, false, &[]);
    d.players[1].hand.extend([DARK_HOLE, DARK_HOLE]);
    cast(&mut d, 1, DARK_HOLE, vec![]);
    assert!(sigil_actions(&d).is_empty(), "only 1 of the trio");
    settle(&mut d, false, &[]);
    assert!(on_field(&d, 0).is_empty());

    let mut d = duel(&["jin_trio"], &[], &[]);
    up(&mut d, 0, 0, SANGA);
    up(&mut d, 0, 1, KAZEJIN);
    assert!(sigil_actions(&d).is_empty(), "nothing to answer in your own turn");
    play_to(&mut d, 4, false, &[]);
    let hand = d.players[1].hand.len();
    d.players[1].hand.extend([DARK_HOLE, DARK_HOLE]);
    cast(&mut d, 1, DARK_HOLE, vec![]);
    let acts = sigil_actions(&d);
    assert_eq!(acts.len(), 1);
    d.apply(acts[0].clone()).unwrap();
    settle(&mut d, false, &[]);
    assert_eq!(on_field(&d, 0), vec![SANGA, KAZEJIN], "Dark Hole is negated");
    assert_eq!(d.players[1].hand.iter().filter(|&&c| c == DARK_HOLE).count(), 2, "and back in the hand");
    assert_eq!(d.players[1].hand.len(), hand + 2);
    assert!(!d.players[1].graveyard.contains(&DARK_HOLE));
    // Once per turn for each of the 2.
    cast(&mut d, 1, DARK_HOLE, vec![]);
    let acts = sigil_actions(&d);
    assert_eq!(acts.len(), 1, "the second of the trio's use");
    d.apply(acts[0].clone()).unwrap();
    settle(&mut d, false, &[]);
    assert_eq!(on_field(&d, 0), vec![SANGA, KAZEJIN]);
    cast(&mut d, 1, DARK_HOLE, vec![]);
    assert!(sigil_actions(&d).is_empty(), "both used");
    settle(&mut d, false, &[]);
    assert!(on_field(&d, 0).is_empty());
}

/// Upstream: 3: once per turn, Special Summon Gate Guardian from the Deck,
/// ignoring its Summoning conditions (properly summoned). Here: the same,
/// as an ignition effect of the sigil; it has its own once per turn, apart
/// from the Quick Effect's.
#[test]
fn jin_trio_calls_gate_guardian_with_all_three() {
    let mut d = duel(&["jin_trio"], &[], &[GATE_GUARDIAN, GATE_GUARDIAN]);
    up(&mut d, 0, 0, SANGA);
    up(&mut d, 0, 1, KAZEJIN);
    up(&mut d, 0, 2, KAZEJIN);
    assert!(sigil_actions(&d).is_empty(), "two Kazejin are 2 names");
    up(&mut d, 0, 2, SUIJIN);
    let acts = sigil_actions(&d);
    assert_eq!(acts, vec![Action::Activate { source: sigil(0), targets: vec![] }]);
    d.apply(acts[0].clone()).unwrap();
    settle(&mut d, false, &[]);
    assert_eq!(on_field(&d, 0), vec![SANGA, KAZEJIN, SUIJIN, GATE_GUARDIAN]);
    assert!(d.players[0].monsters[3].as_ref().unwrap().proper);
    assert!(sigil_actions(&d).is_empty(), "once per turn");
    // The Quick Effect is still there in the opponent's turn.
    play_to(&mut d, 4, false, &[]);
    d.players[1].hand.push(DARK_HOLE);
    cast(&mut d, 1, DARK_HOLE, vec![]);
    assert_eq!(sigil_actions(&d).len(), 1);
}

// ------------------------------------------------------------------ Sphinxes

/// Upstream: a Normal or Tribute Summon (not a Set) of a "Sphinx" monster
/// adds a "Sphinx" card or a card that mentions one; not once per turn.
/// Here: the same; "mentions" is a quoted name ending in Sphinx (Pyramid of
/// Light's "Andro Sphinx").
#[test]
fn bond_of_egypt_searches_on_a_sphinx_summon() {
    let mut d = duel(&["bond_of_egypt"], &[GUARDIAN_SPHINX], &[PYRAMID, CELTIC]);
    up(&mut d, 0, 0, CELTIC);
    summon(&mut d, GUARDIAN_SPHINX, &[0]);
    settle(&mut d, false, &[]);
    assert_eq!(d.players[0].hand, vec![PYRAMID]);

    // A Set is no Summon.
    let mut d = duel(&["bond_of_egypt"], &[GUARDIAN_SPHINX], &[PYRAMID, CELTIC]);
    up(&mut d, 0, 0, CELTIC);
    let a = d.legal_actions().into_iter().find(|a| matches!(a, Action::SetMonster { .. })).unwrap();
    d.apply(a).unwrap();
    settle(&mut d, false, &[]);
    assert!(d.players[0].hand.is_empty());
}

/// Upstream: "Sphinx" monsters in the hand are Level 4 while you control a
/// face-up Andro Sphinx or Sphinx Teleia. Here: the same.
#[test]
fn shadow_of_anubis_makes_hand_sphinxes_level_4() {
    let tributeless = |d: &Duel| {
        d.legal_actions().into_iter().any(|a| matches!(a, Action::NormalSummon { hand_idx: 0, tributes } if tributes.is_empty()))
    };
    let mut d = duel(&["shadow_of_anubis"], &[GUARDIAN_SPHINX], &[]);
    up(&mut d, 0, 0, CELTIC);
    assert!(!tributeless(&d), "no Andro Sphinx or Sphinx Teleia");
    up(&mut d, 0, 1, SPHINX_TELEIA);
    assert!(tributeless(&d));
    // The opponent's Sphinx Teleia doesn't count.
    let mut d = duel(&["shadow_of_anubis"], &[GUARDIAN_SPHINX], &[]);
    up(&mut d, 1, 1, SPHINX_TELEIA);
    assert!(!tributeless(&d));
    // Without the sigil, Guardian Sphinx needs a Tribute.
    let mut d = duel(&[], &[GUARDIAN_SPHINX], &[]);
    up(&mut d, 0, 1, SPHINX_TELEIA);
    assert!(!tributeless(&d));
}

// ------------------------------------------------------------------ Agents

/// Upstream: once per turn, a Normal or Special Summon of an "Agent" may add
/// The Sanctuary in the Sky or an "Agent" with a different name. Here: the
/// same.
#[test]
fn the_divine_knowledge_from_agents_searches_once_per_turn() {
    let mut d = duel(&["the_divine_knowledge_from_agents"], &[MERCURY, MONSTER_REBORN], &[MERCURY, VENUS, SANCTUARY, CELTIC]);
    summon(&mut d, MERCURY, &[]);
    let mut offered = Vec::new();
    for _ in 0..20 {
        if !sigil_actions(&d).is_empty() {
            d.apply(sigil_actions(&d)[0].clone()).unwrap();
        }
        offered = picks(&d);
        if !offered.is_empty() {
            break;
        }
        d.apply(Action::Pass).unwrap();
    }
    offered.sort_unstable();
    assert_eq!(offered, vec![SANCTUARY, VENUS]);
    settle(&mut d, false, &[SANCTUARY]);
    assert_eq!(d.players[0].hand, vec![MONSTER_REBORN, SANCTUARY]);
    // Once per turn: Monster Reborn on an Agent calls nothing.
    d.players[0].graveyard.push(MARS);
    cast(&mut d, 0, MONSTER_REBORN, vec![CardRef::grave(0, 0)]);
    settle(&mut d, true, &[]);
    assert_eq!(on_field(&d, 0), vec![MARS, MERCURY]);
    assert_eq!(d.players[0].deck.len(), 3);
}

/// Upstream: while The Sanctuary in the Sky is face-up, "Agent" monsters
/// are unaffected by Spell and Trap Cards other than it (yours too). Here:
/// the same; an Equip Spell's ATK doesn't reach them either.
#[test]
fn blessing_of_mars_shields_agents_under_the_sanctuary() {
    let mut d = duel(&["blessing_of_mars"], &[DARK_HOLE, AXE_OF_DESPAIR], &[]);
    up(&mut d, 0, 0, MERCURY);
    up(&mut d, 0, 1, CELTIC);
    up(&mut d, 1, 0, CELTIC);
    d.players[1].field_zone = Some(FieldCard::new(SANCTUARY, Position::FaceUpAttack, 0));
    let base = d.atk(CardRef::monster(0, 0));
    cast(&mut d, 0, AXE_OF_DESPAIR, vec![CardRef::monster(0, 0)]);
    settle(&mut d, false, &[]);
    assert_eq!(d.atk(CardRef::monster(0, 0)), base, "Axe of Despair doesn't reach Mars");
    cast(&mut d, 0, DARK_HOLE, vec![]);
    settle(&mut d, false, &[]);
    assert_eq!(on_field(&d, 0), vec![MERCURY], "Dark Hole destroys the rest");
    assert!(on_field(&d, 1).is_empty());

    // A Trap: Mirror Force.
    d.players[1].spell_traps[0] = Some(FieldCard::new(MIRROR_FORCE, Position::FaceDownDefense, 0));
    to_battle(&mut d);
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Direct }).unwrap();
    for _ in 0..20 {
        let opp = d.legal_actions().into_iter().find(|a| matches!(a, Action::Activate { source, .. } if source.player == 1));
        if let Some(a) = opp {
            d.apply(a).unwrap();
            break;
        }
        d.apply(Action::Pass).unwrap();
    }
    settle(&mut d, false, &[]);
    assert!(d.players[1].graveyard.contains(&MIRROR_FORCE));
    assert!(on_field(&d, 0).contains(&MERCURY), "Mirror Force doesn't reach Mars");

    // Without the Sanctuary, Dark Hole destroys Mars.
    let mut d = duel(&["blessing_of_mars"], &[DARK_HOLE], &[]);
    up(&mut d, 0, 0, MERCURY);
    cast(&mut d, 0, DARK_HOLE, vec![]);
    settle(&mut d, false, &[]);
    assert!(on_field(&d, 0).is_empty());
}

// ------------------------------------------------------------------ Ninjas

/// Upstream: once per turn, when the opponent's card or effect targets a
/// "Ninja" you control, it may go back to the hand (before that effect
/// resolves), then a "Ninja" with another name from the hand or Deck is
/// Special Summoned face-down. Here: a Quick Effect of the sigil answering
/// that activation, so the opponent's effect loses its target the same way.
#[test]
fn substitution_jutsu_swaps_a_targeted_ninja() {
    let mut d = duel(&["substitution_jutsu"], &[], &[STRIKE_NINJA, ARMED_NINJA]);
    up(&mut d, 0, 0, STRIKE_NINJA);
    play_to(&mut d, 4, false, &[]);
    d.players[1].hand.extend([CHANGE_OF_HEART, DARK_HOLE]);
    cast(&mut d, 1, CHANGE_OF_HEART, vec![CardRef::monster(0, 0)]);
    let acts = sigil_actions(&d);
    assert_eq!(acts, vec![Action::Activate { source: sigil(0), targets: vec![CardRef::monster(0, 0)] }]);
    d.apply(acts[0].clone()).unwrap();
    let mut offered = Vec::new();
    for _ in 0..20 {
        offered = picks(&d);
        if !offered.is_empty() {
            break;
        }
        d.apply(Action::Pass).unwrap();
    }
    assert_eq!(offered, vec![ARMED_NINJA], "not Strike Ninja again");
    settle(&mut d, false, &[]);
    assert_eq!(d.players[0].hand, vec![STRIKE_NINJA]);
    assert_eq!(on_field(&d, 0), vec![ARMED_NINJA]);
    assert!(d.players[0].monsters.iter().flatten().all(|m| m.position == Position::FaceDownDefense));
    assert!(on_field(&d, 1).is_empty(), "Change of Heart took nothing");
    // A card that doesn't target isn't answered.
    up(&mut d, 0, 1, STRIKE_NINJA);
    cast(&mut d, 1, DARK_HOLE, vec![]);
    assert!(sigil_actions(&d).is_empty());
}

/// Once per turn, and only for the opponent's cards.
#[test]
fn substitution_jutsu_is_once_per_turn() {
    let mut d = duel(&["substitution_jutsu"], &[CHANGE_OF_HEART], &[ARMED_NINJA, ARMED_NINJA]);
    up(&mut d, 0, 0, STRIKE_NINJA);
    up(&mut d, 1, 0, STRIKE_NINJA);
    // Your own Change of Heart on the opponent's Ninja: nothing.
    cast(&mut d, 0, CHANGE_OF_HEART, vec![CardRef::monster(1, 0)]);
    assert!(sigil_actions(&d).is_empty());
    settle(&mut d, false, &[]);
    play_to(&mut d, 4, false, &[]);
    d.players[1].hand.extend([CHANGE_OF_HEART, CHANGE_OF_HEART]);
    let mine = d.players[0].monsters.iter().position(|m| m.as_ref().is_some_and(|m| m.card == STRIKE_NINJA)).unwrap();
    cast(&mut d, 1, CHANGE_OF_HEART, vec![CardRef::monster(0, mine)]);
    let acts = sigil_actions(&d);
    assert_eq!(acts.len(), 1);
    d.apply(acts[0].clone()).unwrap();
    settle(&mut d, false, &[]);
    // Armed Ninja, flipped face-up and targeted in the same turn: used up.
    let z = d.players[0].monsters.iter().position(|m| m.is_some()).unwrap();
    d.players[0].monsters[z].as_mut().unwrap().position = Position::FaceUpAttack;
    cast(&mut d, 1, CHANGE_OF_HEART, vec![CardRef::monster(0, z)]);
    assert!(sigil_actions(&d).is_empty(), "once per turn");
}

// ------------------------------------------------------------------ Knights

fn can_summon(d: &Duel, id: CardId, with: &[usize]) -> bool {
    let Some(idx) = d.players[0].hand.iter().position(|&c| c == id) else { return false };
    d.legal_actions()
        .iter()
        .any(|a| matches!(a, Action::NormalSummon { hand_idx, tributes } if *hand_idx == idx && tributes == with))
}

/// Upstream: EFFECT_EXTRA_SUMMON_COUNT for the three Knights, and a
/// no-Tribute summon procedure on Jack's Knight once per turn (flag
/// 0x7f34c1), before or after the turn's own Normal Summon. Here: the same;
/// a Knight Normal Summoned first takes the extra one, so the turn's own is
/// still free (`extra_normal_summon_of`).
#[test]
fn court_audience_gives_a_knight_an_extra_normal_summon() {
    let mut d = duel(&["court_audience"], &[CELTIC, QUEENS_KNIGHT, SILVER_FANG], &[SILVER_FANG; 5]);
    summon(&mut d, CELTIC, &[]);
    settle(&mut d, false, &[]);
    assert!(can_summon(&d, QUEENS_KNIGHT, &[]), "a Knight: an extra Normal Summon");
    d.players[0].hand.push(KINGS_KNIGHT);
    assert!(can_summon(&d, KINGS_KNIGHT, &[]));
    d.players[0].hand.pop();
    assert!(!can_summon(&d, SILVER_FANG, &[]), "not another monster");
    summon(&mut d, QUEENS_KNIGHT, &[]);
    settle(&mut d, false, &[]);
    assert_eq!(on_field(&d, 0).len(), 2);

    // A Knight first: the turn's own Normal Summon is still free.
    let mut d = duel(&["court_audience"], &[QUEENS_KNIGHT, SILVER_FANG], &[SILVER_FANG; 5]);
    summon(&mut d, QUEENS_KNIGHT, &[]);
    settle(&mut d, false, &[]);
    assert!(can_summon(&d, SILVER_FANG, &[]), "the Knight took the extra one");

    // Without the sigil, no extra summon.
    let mut d = duel(&[], &[CELTIC, QUEENS_KNIGHT], &[SILVER_FANG; 5]);
    summon(&mut d, CELTIC, &[]);
    settle(&mut d, false, &[]);
    assert!(!can_summon(&d, QUEENS_KNIGHT, &[]));
}

#[test]
fn court_audience_summons_jacks_knight_without_tributing_once_per_turn() {
    let mut d = duel(&["court_audience"], &[JACKS_KNIGHT, JACKS_KNIGHT], &[SILVER_FANG; 5]);
    assert!(can_summon(&d, JACKS_KNIGHT, &[]), "no Tribute needed");
    // It can't be Set that way.
    assert!(!d.legal_actions().iter().any(|a| matches!(a, Action::SetMonster { tributes, .. } if tributes.is_empty())));
    summon(&mut d, JACKS_KNIGHT, &[]);
    settle(&mut d, false, &[]);
    assert_eq!(on_field(&d, 0), vec![JACKS_KNIGHT]);
    // The second, with the extra Normal Summon: now it needs a Tribute.
    assert!(!can_summon(&d, JACKS_KNIGHT, &[]), "once per turn");
    let zone = d.players[0].monsters.iter().position(Option::is_some).unwrap();
    assert!(can_summon(&d, JACKS_KNIGHT, &[zone]));

    // Without the sigil, it needs one.
    let d = duel(&[], &[JACKS_KNIGHT], &[SILVER_FANG; 5]);
    assert!(!can_summon(&d, JACKS_KNIGHT, &[]));
}

// ------------------------------------------------------------------ Gadgets

/// Play on until idle, using every effect offered (the Gadgets' searches
/// are optional) and taking the first pick.
fn take_everything(d: &mut Duel) {
    for _ in 0..50 {
        let legal = d.legal_actions();
        if let Some(a) = legal.iter().find(|a| matches!(a, Action::Activate { .. } | Action::Pick { .. })).cloned() {
            d.apply(a).unwrap();
            continue;
        }
        if d.prompt().kind == PromptKind::Idle && legal.contains(&Action::NextPhase) {
            return;
        }
        d.apply(if legal.contains(&Action::Pass) { Action::Pass } else { legal[0].clone() }).unwrap();
    }
    panic!("never settled");
}

/// Upstream: Duel.SendtoHand is wrapped: a Gadget monster's effect adding
/// exactly 1 other Gadget monster Special Summons it in face-up Position
/// instead (once per turn; no zone: it goes to the hand). Its own search can
/// then activate. Here: the same, in face-up Attack Position.
#[test]
fn gadget_call_summons_the_searched_gadget_instead() {
    let mut d = duel(&["gadget_call"], &[RED_GADGET], &[GREEN_GADGET, YELLOW_GADGET, SILVER_FANG]);
    summon(&mut d, RED_GADGET, &[]);
    take_everything(&mut d);
    let mut field = on_field(&d, 0);
    field.sort_unstable();
    assert_eq!(field, vec![YELLOW_GADGET, RED_GADGET], "Yellow came to the field");
    let yellow = d.players[0].monsters.iter().flatten().find(|m| m.card == YELLOW_GADGET).unwrap();
    assert_eq!(yellow.position, Position::FaceUpAttack);
    // Yellow's own search adds Green to the hand: the sigil is used up.
    assert_eq!(d.players[0].hand, vec![GREEN_GADGET]);
    assert_eq!(d.players[0].deck, vec![SILVER_FANG]);
}

#[test]
fn gadget_call_adds_to_the_hand_with_no_free_zone() {
    let mut d = duel(&["gadget_call"], &[RED_GADGET], &[YELLOW_GADGET, SILVER_FANG]);
    for z in 0..4 {
        up(&mut d, 0, z, SILVER_FANG);
    }
    summon(&mut d, RED_GADGET, &[]);
    take_everything(&mut d);
    assert_eq!(d.players[0].hand, vec![YELLOW_GADGET]);
    assert_eq!(on_field(&d, 0).len(), 5);
}
