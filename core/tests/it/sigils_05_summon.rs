//! Rogue: the summoning-procedure sigils (ygo-rogue-duelist's relics),
//! against the real card database and sigil data.

use std::sync::OnceLock;

use duel_core::action::SPELL_TRAP_TRIBUTE;
use duel_core::engine::PromptKind;
use duel_core::rogue::*;
use duel_core::state::FieldCard;
use duel_core::*;

const DB_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/data/cards/cards.db");
const ROGUE_DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/data/rogue");

const SILVER_FANG: CardId = 90357090; // EARTH beast normal L3 1200/800
const CELTIC: CardId = 91152256; // EARTH warrior normal L4 1400/1200
const MYSTICAL_ELF: CardId = 15025844; // LIGHT spellcaster normal L4 800/2000
const GAIA: CardId = 6368038; // Gaia The Fierce Knight, L7 2300/2100
const SKULL: CardId = 70781052; // Summoned Skull, L6 2500/1200
const REBD: CardId = 74677422; // Red-Eyes B. Dragon, L7
const BLACK_SKULL: CardId = 11901678; // Fusion: Summoned Skull + Red-Eyes B. Dragon
const MANIPULATOR: CardId = 34460851; // Flame Manipulator, L3
const MASAKI: CardId = 44287299; // Masaki the Legendary Swordsman, L4
const FLAME_SWORDSMAN: CardId = 45231177; // Fusion: Flame Manipulator + Masaki
const POLY: CardId = 24094653;
const YAMATA: CardId = 76862289; // Yamata Dragon: Spirit L7
const LONG_NOSE: CardId = 2356994; // Great Long Nose: Spirit L5
const BLS: CardId = 5405694; // Black Luster Soldier: Ritual L8
const BL_RITUAL: CardId = 55761792; // Black Luster Ritual
const MECHALEON: CardId = 94412545; // Reptile L2 800/600
const POT: CardId = 55144522; // Pot of Greed
const SWORDS: CardId = 72302403; // Swords of Revealing Light

fn db() -> CardDb {
    static DB: OnceLock<CardDb> = OnceLock::new();
    DB.get_or_init(|| CardDb::load(DB_PATH).unwrap()).clone()
}

fn data() -> RogueData {
    RogueData::load(ROGUE_DIR).unwrap()
}

/// Player 0, holding `sigils`, in Main Phase 1 of turn 3 with `hand`,
/// `deck` and `extra`, an empty field and GY; Celtics for player 1.
fn duel(sigils: &[&str], hand: &[CardId], deck: &[CardId], extra: &[CardId]) -> Duel {
    let data = data();
    let mut cards: [Vec<SigilCard>; 2] = Default::default();
    cards[0] = sigils.iter().filter_map(|s| data.sigil(s).unwrap().duel_card()).collect();
    let mut ex: [Vec<CardId>; 2] = Default::default();
    ex[0] = extra.to_vec();
    let cfg = DuelConfig { seed: 0, first_player: 0, sigils: cards, extra: ex, ..Default::default() };
    let mut d = Duel::new(db(), [vec![SILVER_FANG; 40], vec![CELTIC; 40]], cfg).unwrap().0;
    for _ in 0..100 {
        if d.phase == Phase::Main1 && d.prompt().kind == PromptKind::Idle {
            break;
        }
        let legal = d.legal_actions();
        let a = if legal.contains(&Action::Pass) { Action::Pass } else { legal[0].clone() };
        d.apply(a).unwrap();
    }
    assert_eq!(d.phase, Phase::Main1);
    d.turn = 3;
    d.players[0].hand = hand.to_vec();
    d.players[0].deck = if deck.is_empty() { vec![SILVER_FANG; 10] } else { deck.to_vec() };
    d.players[0].monsters = Default::default();
    d.players[0].graveyard.clear();
    d.players[0].banished.clear();
    d
}

fn up(d: &mut Duel, zone: usize, id: CardId) {
    d.players[0].monsters[zone] = Some(FieldCard::new(id, Position::FaceUpAttack, 0));
}

fn set_st(d: &mut Duel, zone: usize, id: CardId) {
    d.players[0].spell_traps[zone] = Some(FieldCard::new(id, Position::FaceDownDefense, 0));
}

fn on_field(d: &Duel) -> Vec<CardId> {
    d.players[0].monsters.iter().flatten().map(|m| m.card).collect()
}

fn mref(d: &Duel, id: CardId) -> CardRef {
    let z = d.players[0].monsters.iter().position(|m| m.as_ref().is_some_and(|m| m.card == id)).expect("on the field");
    CardRef::monster(0, z)
}

fn hand(d: &Duel, id: CardId) -> usize {
    d.players[0].hand.iter().position(|&c| c == id).expect("in the hand")
}

fn grave(i: usize) -> CardRef {
    CardRef::new(0, Location::Grave, i)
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

/// The tribute lists of the Normal Summons of the hand card `idx`.
fn summons(d: &Duel, idx: usize) -> Vec<Vec<usize>> {
    d.legal_actions()
        .into_iter()
        .filter_map(|a| match a {
            Action::NormalSummon { hand_idx, tributes } if hand_idx == idx => Some(tributes),
            _ => None,
        })
        .collect()
}

/// Pass (and take the first pick) until player 0 is idle again.
fn settle(d: &mut Duel) -> Vec<Event> {
    let mut ev = Vec::new();
    for _ in 0..200 {
        let legal = d.legal_actions();
        if d.prompt().kind == PromptKind::Idle && legal.contains(&Action::NextPhase) {
            return ev;
        }
        let a = legal
            .iter()
            .find(|a| matches!(a, Action::Pick { .. }))
            .cloned()
            .or_else(|| legal.contains(&Action::Pass).then_some(Action::Pass))
            .unwrap_or_else(|| legal[0].clone());
        ev.extend(d.apply(a).unwrap());
    }
    panic!("never settled");
}

/// Use the sigil at sigil zone 0 with exactly these targets.
fn use_sigil(d: &mut Duel, targets: Vec<CardRef>) -> Vec<Event> {
    let a = Action::Activate { source: CardRef::sigil(0, 0), targets };
    assert!(d.legal_actions().contains(&a), "{a:?} is legal: {:?}", sigil_actions(d));
    let mut ev = d.apply(a).unwrap();
    ev.extend(settle(d));
    ev
}

// ------------------------------------------------------------------ data

#[test]
fn the_summon_sigils_load_with_upstream_prices() {
    let data = data();
    for (id, price) in [
        ("illusionary_tribute", 150),
        ("tribute_free", 110),
        ("fusion_time", 120),
        ("spiritual_retribution", 70),
        ("corpse_ritual", 80),
        ("silent_rite", 100),
        ("ritual_archive", 90),
        ("soul_fusion", 120),
        ("tainted_goddess_blessing", 120),
        ("mimicry", 90),
        ("ritual_incense", 90),
    ] {
        let s = data.sigil(id).unwrap_or_else(|| panic!("no sigil {id}"));
        assert_eq!(s.price, price, "{id}");
        assert!(s.has_effects() && !s.has_boost(), "{id}");
    }
}

// ------------------------------------------------------------- Tributes

#[test]
fn tribute_free_needs_one_fewer_tribute_from_level_7() {
    // Upstream: EFFECT_DECREASE_TRIBUTE(_SET) 1 on Level 7+ monsters in the
    // hand (and the Gods' 3-Tribute procedure made 2). Here: the same, the
    // Tribute count lowered where it is worked out (hand Levels already
    // lowered by Waning Star count).
    let mut d = duel(&["tribute_free"], &[GAIA, SKULL], &[], &[]);
    up(&mut d, 0, CELTIC);
    let gaia = hand(&d, GAIA);
    assert_eq!(summons(&d, gaia), vec![vec![0]], "Level 7: 1 Tribute");
    let skull = hand(&d, SKULL);
    assert_eq!(summons(&d, skull), vec![vec![0]], "Level 6 still needs its 1 Tribute");
    let set = d.legal_actions().contains(&Action::SetMonster { hand_idx: gaia, tributes: vec![0] });
    assert!(set, "Sets too");
    d.apply(Action::NormalSummon { hand_idx: gaia, tributes: vec![0] }).unwrap();
    settle(&mut d);
    assert_eq!(on_field(&d), vec![GAIA]);

    // Without it, Level 7 needs 2.
    let mut d = duel(&[], &[GAIA], &[], &[]);
    up(&mut d, 0, CELTIC);
    assert!(summons(&d, 0).is_empty());
    up(&mut d, 1, CELTIC);
    assert_eq!(summons(&d, 0), vec![vec![0, 1]]);

    // A God's 3 Tributes become 2.
    const OBELISK: CardId = 10000000;
    for (sigils, two) in [(&["tribute_free"][..], true), (&[][..], false)] {
        let mut d = duel(sigils, &[OBELISK], &[], &[]);
        up(&mut d, 0, CELTIC);
        up(&mut d, 1, CELTIC);
        assert_eq!(!summons(&d, 0).is_empty(), two, "{sigils:?}");
        up(&mut d, 2, CELTIC);
        assert!(summons(&d, 0).iter().all(|t| t.len() == if two { 2 } else { 3 }));
    }
}

#[test]
fn illusionary_tribute_tributes_spells_and_traps_once_per_duel() {
    // Upstream: EFFECT_ADD_EXTRA_TRIBUTE from LOCATION_SZONE on the owner's
    // monsters, switched off once a Tribute Summon or Set used a Spell/Trap.
    let mut d = duel(&["illusionary_tribute"], &[SKULL, GAIA], &[], &[]);
    set_st(&mut d, 0, SWORDS);
    let skull = hand(&d, SKULL);
    assert_eq!(summons(&d, skull), vec![vec![SPELL_TRAP_TRIBUTE]]);
    // Mixed with a monster, for Level 7.
    up(&mut d, 2, CELTIC);
    let gaia = hand(&d, GAIA);
    assert_eq!(summons(&d, gaia), vec![vec![2, SPELL_TRAP_TRIBUTE]]);
    d.apply(Action::NormalSummon { hand_idx: skull, tributes: vec![SPELL_TRAP_TRIBUTE] }).unwrap();
    settle(&mut d);
    assert!(on_field(&d).contains(&SKULL));
    assert!(d.players[0].spell_traps[0].is_none());
    assert!(d.players[0].graveyard.contains(&SWORDS));

    // Used up: another turn, another Set card, only monsters.
    d.players[0].normal_summoned_this_turn = false;
    d.turn = 5;
    set_st(&mut d, 1, POT);
    let gaia = hand(&d, GAIA);
    assert!(summons(&d, gaia).iter().all(|t| t.iter().all(|&z| z < SPELL_TRAP_TRIBUTE)));
    assert_eq!(summons(&d, gaia).len(), 1, "Skull and Celtic");

    // Without the sigil, Spells/Traps can't be Tributed.
    let mut d = duel(&[], &[SKULL], &[], &[]);
    set_st(&mut d, 0, SWORDS);
    assert!(summons(&d, 0).is_empty());
}

#[test]
fn spiritual_retribution_tribute_summons_a_spirit_banishing_from_the_gy() {
    // Upstream: an EFFECT_SUMMON_PROC on Spirits in the hand, once per Duel.
    // Here: a sigil effect that resolves at once (no chain), as the turn's
    // Normal Summon.
    let mut d = duel(&["spiritual_retribution"], &[YAMATA, GAIA], &[], &[]);
    d.players[0].graveyard = vec![CELTIC, SKULL, SILVER_FANG];
    let options = sigil_actions(&d);
    let yamata = CardRef::hand(0, hand(&d, YAMATA));
    // Yamata Dragon (Level 7) needs 2: any 2 of the 3; Gaia isn't a Spirit.
    assert_eq!(options.len(), 3, "{options:?}");
    assert!(options.iter().all(|a| matches!(a, Action::Activate { targets, .. } if targets[0] == yamata && targets.len() == 3)));
    let ev = use_sigil(&mut d, vec![yamata, grave(0), grave(1)]);
    assert_eq!(on_field(&d), vec![YAMATA]);
    assert_eq!(d.players[0].graveyard, vec![SILVER_FANG]);
    assert_eq!(d.players[0].banished.len(), 2);
    assert!(ev.iter().any(|e| matches!(e, Event::Summon { card: YAMATA, .. })));
    assert!(d.players[0].normal_summoned_this_turn, "it was the turn's Normal Summon");
    assert!(summons(&d, hand(&d, GAIA)).is_empty());
    let r = mref(&d, YAMATA);
    assert_eq!(d.field_card(r).unwrap().tributes, 2);

    // Once per Duel.
    d.turn = 5;
    d.players[0].normal_summoned_this_turn = false;
    d.players[0].hand.push(LONG_NOSE);
    d.players[0].graveyard = vec![CELTIC, SKULL];
    assert!(sigil_actions(&d).is_empty());

    // Not with no Tributes to banish, nor after the Normal Summon.
    let mut d = duel(&["spiritual_retribution"], &[LONG_NOSE], &[], &[]);
    assert!(sigil_actions(&d).is_empty());
    d.players[0].graveyard = vec![CELTIC];
    assert_eq!(sigil_actions(&d).len(), 1);
    d.players[0].normal_summoned_this_turn = true;
    assert!(sigil_actions(&d).is_empty());
}

// --------------------------------------------------------------- Fusions

#[test]
fn fusion_time_fuses_monsters_on_the_field_without_polymerization() {
    // Upstream: an EFFECT_SPSUMMON_PROC on each Fusion Monster in the Extra
    // Deck (no limit). Here: a sigil effect resolving at once (no chain).
    let mut d = duel(&["fusion_time"], &[MASAKI], &[], &[FLAME_SWORDSMAN]);
    up(&mut d, 0, MANIPULATOR);
    assert!(sigil_actions(&d).is_empty(), "materials in the hand don't count");
    up(&mut d, 1, MASAKI);
    use_sigil(&mut d, vec![CardRef::extra(0, 0), CardRef::monster(0, 0), CardRef::monster(0, 1)]);
    assert_eq!(on_field(&d), vec![FLAME_SWORDSMAN]);
    assert!(d.players[0].graveyard.contains(&MANIPULATOR) && d.players[0].graveyard.contains(&MASAKI));
    assert!(d.players[0].hand.contains(&MASAKI));
    let r = mref(&d, FLAME_SWORDSMAN);
    assert!(d.field_card(r).unwrap().proper, "properly Fusion Summoned");
}

#[test]
fn soul_fusion_banishes_gy_materials_once_per_duel() {
    // Upstream: Fusion Time's procedure with GY materials banished, once
    // per Duel; the monster can't attack that turn.
    let mut d = duel(&["soul_fusion"], &[], &[], &[FLAME_SWORDSMAN, FLAME_SWORDSMAN]);
    up(&mut d, 0, MANIPULATOR);
    d.players[0].graveyard = vec![MASAKI];
    assert!(sigil_actions(&d).is_empty(), "field materials don't count");
    d.players[0].graveyard = vec![MASAKI, MANIPULATOR, CELTIC];
    use_sigil(&mut d, vec![CardRef::extra(0, 0), grave(1), grave(0)]);
    assert!(on_field(&d).contains(&FLAME_SWORDSMAN));
    assert_eq!(d.players[0].graveyard, vec![CELTIC]);
    assert_eq!(d.players[0].banished.len(), 2);
    // It can't attack this turn.
    d.apply(Action::NextPhase).unwrap();
    settle(&mut d);
    let r = mref(&d, FLAME_SWORDSMAN);
    assert!(!d.legal_actions().iter().any(|a| matches!(a, Action::Attack { attacker, .. } if *attacker == r.idx)));

    // Once per Duel.
    let mut d2 = d.clone();
    d2.turn = 5;
    d2.phase = Phase::Main1;
    d2.players[0].graveyard = vec![MASAKI, MANIPULATOR];
    assert!(sigil_actions(&d2).is_empty());
}

#[test]
fn tainted_goddess_blessing_makes_two_monsters_a_fusions_materials() {
    // Upstream: an Ignition Effect on each face-up monster you control,
    // once per turn between them; only Fusions naming exactly 2 materials
    // can be revealed. Here: the sigil's own effect.
    let mut d = duel(&["tainted_goddess_blessing"], &[POLY], &[], &[FLAME_SWORDSMAN]);
    up(&mut d, 0, CELTIC);
    up(&mut d, 1, MYSTICAL_ELF);
    let poly = CardRef::hand(0, 0);
    assert!(activations(&d, poly).is_empty(), "no materials yet");
    let ev = use_sigil(&mut d, vec![CardRef::extra(0, 0), CardRef::monster(0, 0), CardRef::monster(0, 1)]);
    assert!(ev.iter().any(|e| matches!(e, Event::Revealed { card: FLAME_SWORDSMAN, .. })));
    let fuse = activations(&d, poly);
    assert!(
        fuse.contains(&vec![CardRef::extra(0, 0), CardRef::monster(0, 0), CardRef::monster(0, 1)]),
        "Celtic is Flame Manipulator, Mystical Elf Masaki: {fuse:?}"
    );
    assert!(sigil_actions(&d).is_empty(), "once per turn");
    d.apply(Action::Activate { source: poly, targets: vec![CardRef::extra(0, 0), CardRef::monster(0, 0), CardRef::monster(0, 1)] })
        .unwrap();
    settle(&mut d);
    assert_eq!(on_field(&d), vec![FLAME_SWORDSMAN]);

    // Until the end of the turn only.
    let mut d = duel(&["tainted_goddess_blessing"], &[POLY], &[], &[FLAME_SWORDSMAN]);
    up(&mut d, 0, CELTIC);
    up(&mut d, 1, MYSTICAL_ELF);
    use_sigil(&mut d, vec![CardRef::extra(0, 0), CardRef::monster(0, 0), CardRef::monster(0, 1)]);
    d.turn = 5;
    assert!(activations(&d, CardRef::hand(0, 0)).is_empty());

    // A Fusion with 2 named materials is needed (and 2 face-up monsters).
    let mut d = duel(&["tainted_goddess_blessing"], &[], &[], &[FLAME_SWORDSMAN]);
    up(&mut d, 0, CELTIC);
    assert!(sigil_actions(&d).is_empty());
}

#[test]
fn mimicry_copies_a_gy_monsters_name_and_original_stats_until_end_of_turn() {
    // Upstream: an Ignition Effect on every face-up Reptile you control,
    // once per turn between them. Here: the sigil's own effect, targeting
    // the Reptile.
    let mut d = duel(&["mimicry"], &[REBD, POLY], &[], &[BLACK_SKULL]);
    up(&mut d, 0, MECHALEON);
    up(&mut d, 1, CELTIC);
    d.players[1].graveyard = vec![SKULL];
    let options = sigil_actions(&d);
    assert_eq!(options.len(), 1, "only the Reptile, only the GY monster: {options:?}");
    let r = CardRef::monster(0, 0);
    use_sigil(&mut d, vec![r, CardRef::new(1, Location::Grave, 0)]);
    assert_eq!((d.atk(r), d.def(r)), (2500, 1200));
    // It is "Summoned Skull" now: a material for Black Skull Dragon.
    let poly = CardRef::hand(0, hand(&d, POLY));
    let rebd = CardRef::hand(0, hand(&d, REBD));
    assert!(activations(&d, poly).contains(&vec![CardRef::extra(0, 0), r, rebd]));
    assert!(sigil_actions(&d).is_empty(), "once per turn");
    d.turn = 5;
    assert_eq!((d.atk(r), d.def(r)), (800, 600));
    assert!(activations(&d, poly).is_empty());

    // No Reptile, no effect.
    let mut d = duel(&["mimicry"], &[], &[], &[]);
    up(&mut d, 0, CELTIC);
    d.players[1].graveyard = vec![SKULL];
    assert!(sigil_actions(&d).is_empty());
}

// --------------------------------------------------------------- Rituals

#[test]
fn corpse_ritual_banishes_gy_monsters_as_ritual_material() {
    // Upstream: EFFECT_EXTRA_RITUAL_MATERIAL on the owner's GY monsters
    // (proc_ritual banishes them). Same here, for every Ritual Summon.
    let mut d = duel(&["corpse_ritual"], &[BLS, BL_RITUAL], &[], &[]);
    d.players[0].graveyard = vec![GAIA, CELTIC, SILVER_FANG];
    let spell = CardRef::hand(0, hand(&d, BL_RITUAL));
    let bls = CardRef::hand(0, hand(&d, BLS));
    let options = activations(&d, spell);
    assert!(options.contains(&vec![bls, grave(0), grave(1)]), "{options:?}");
    assert!(!options.contains(&vec![bls, grave(0), grave(1), grave(2)]), "none spare");
    d.apply(Action::Activate { source: spell, targets: vec![bls, grave(0), grave(1)] }).unwrap();
    settle(&mut d);
    assert_eq!(on_field(&d), vec![BLS]);
    assert_eq!(d.players[0].banished.len(), 2);
    assert_eq!(d.players[0].graveyard, vec![SILVER_FANG, BL_RITUAL]);

    // Without it, the GY can't pay.
    let mut d = duel(&[], &[BLS, BL_RITUAL], &[], &[]);
    d.players[0].graveyard = vec![GAIA, CELTIC];
    assert!(activations(&d, CardRef::hand(0, 1)).is_empty());
}

#[test]
fn silent_rite_ritual_summons_without_a_ritual_spell_once_per_turn() {
    // Upstream: an EFFECT_SPSUMMON_PROC on Ritual Monsters in the hand, once
    // per turn. Here: a sigil effect resolving at once (no chain).
    let mut d = duel(&["silent_rite"], &[BLS, BLS, GAIA], &[], &[]);
    up(&mut d, 0, CELTIC);
    up(&mut d, 1, MYSTICAL_ELF);
    let options = sigil_actions(&d);
    assert!(!options.is_empty());
    use_sigil(&mut d, vec![CardRef::hand(0, 0), CardRef::monster(0, 0), CardRef::monster(0, 1)]);
    assert_eq!(on_field(&d), vec![BLS]);
    assert!(d.field_card(mref(&d, BLS)).unwrap().proper);
    assert!(!d.players[0].normal_summoned_this_turn);
    // Once per turn: Gaia + the other could pay, but not now.
    up(&mut d, 4, SKULL);
    assert!(sigil_actions(&d).is_empty());
    // A new turn (its start clears the once-per-turn uses).
    d.turn = 5;
    d.players[0].used_names.clear();
    assert!(!sigil_actions(&d).is_empty());
}

#[test]
fn ritual_archive_lets_ritual_spells_summon_from_the_deck() {
    // Upstream: proc_ritual's hand-only lookups widened to the Deck for the
    // owner's Ritual Spells. Same here; Silent Rite isn't a Ritual Spell.
    let mut d = duel(&["ritual_archive", "silent_rite"], &[BL_RITUAL], &[SILVER_FANG, BLS, SILVER_FANG], &[]);
    up(&mut d, 0, CELTIC);
    up(&mut d, 1, MYSTICAL_ELF);
    let spell = CardRef::hand(0, 0);
    let deck_bls = CardRef::new(0, Location::Deck, 1);
    assert!(activations(&d, spell).contains(&vec![deck_bls, CardRef::monster(0, 0), CardRef::monster(0, 1)]));
    assert!(sigil_actions(&d).is_empty(), "Silent Rite: the hand only");
    let ev = d.apply(Action::Activate { source: spell, targets: vec![deck_bls, CardRef::monster(0, 0), CardRef::monster(0, 1)] })
        .unwrap();
    let mut ev = ev;
    ev.extend(settle(&mut d));
    assert_eq!(on_field(&d), vec![BLS]);
    assert_eq!(d.players[0].deck.len(), 2);
    assert!(ev.iter().any(|e| matches!(e, Event::DeckShuffled { player: 0 })));

    // Without it, the Deck's copy can't be summoned.
    let mut d = duel(&[], &[BL_RITUAL], &[BLS], &[]);
    up(&mut d, 0, CELTIC);
    up(&mut d, 1, MYSTICAL_ELF);
    assert!(activations(&d, CardRef::hand(0, 0)).is_empty());
}

#[test]
fn ritual_incense_draws_for_each_ritual_summon() {
    // Upstream: EVENT_SPSUMMON_SUCCESS of the owner's Ritual Summons: draw 1.
    let mut d = duel(&["ritual_incense", "silent_rite"], &[BL_RITUAL, BLS, BLS], &[POT, POT, POT], &[]);
    up(&mut d, 0, CELTIC);
    up(&mut d, 1, MYSTICAL_ELF);
    up(&mut d, 2, GAIA);
    up(&mut d, 3, SKULL);
    let spell = CardRef::hand(0, 0);
    d.apply(Action::Activate { source: spell, targets: vec![CardRef::hand(0, 1), CardRef::monster(0, 0), CardRef::monster(0, 1)] })
        .unwrap();
    settle(&mut d);
    assert_eq!(d.players[0].deck.len(), 2, "drew 1");
    assert_eq!(d.players[0].hand, vec![BLS, POT]);
    // Silent Rite's Ritual Summon too.
    let a = Action::Activate { source: CardRef::sigil(0, 1), targets: vec![CardRef::hand(0, 0), CardRef::monster(0, 2), CardRef::monster(0, 3)] };
    assert!(d.legal_actions().contains(&a));
    d.apply(a).unwrap();
    settle(&mut d);
    assert_eq!(d.players[0].deck.len(), 1);
    assert_eq!(d.players[0].hand, vec![POT, POT]);

    // A Normal Summon draws nothing.
    let mut d = duel(&["ritual_incense"], &[CELTIC], &[POT], &[]);
    d.apply(Action::NormalSummon { hand_idx: 0, tributes: vec![] }).unwrap();
    settle(&mut d);
    assert_eq!(d.players[0].deck.len(), 1);
}
