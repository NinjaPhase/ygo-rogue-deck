//! Rogue sigil Pure Chaos (upstream's `pure_chaos.py`): the effect rolled
//! for the run's Deck, and the duel rules it uses, against the real card
//! database and sigil data.

use std::sync::OnceLock;

use duel_core::engine::PromptKind;
use duel_core::rogue::*;
use duel_core::state::FieldCard;
use duel_core::*;
use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;

const DB_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/data/cards/cards.db");
const ROGUE_DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/data/rogue");

const CELTIC: CardId = 91152256; // EARTH warrior normal L4 1400/1200
const AXE_RAIDER: CardId = 48305365; // EARTH warrior normal L4 1700/1150
const HARPIE: CardId = 76812113; // WIND winged normal L4 1300/1400
const MAN_EATER: CardId = 54652250; // EARTH insect flip effect L2 450/600
const SKULL: CardId = 70781052; // DARK fiend normal L6 2500/1200
const DARK_MAGICIAN: CardId = 46986414;
const DMG: CardId = 38033121; // Dark Magician Girl
const DARK_PALADIN: CardId = 98502113; // Fusion
const BLS: CardId = 5405694; // Black Luster Soldier, Ritual
const MIRROR_FORCE: CardId = 44095762;
const TRAP_HOLE: CardId = 4206964;
const MAGIC_CYLINDER: CardId = 62279055;
const POT: CardId = 55144522;
const RAIGEKI: CardId = 12580477;
const REBORN: CardId = 83764718;
const SWORDS: CardId = 72302403;

fn db() -> CardDb {
    static DB: OnceLock<CardDb> = OnceLock::new();
    DB.get_or_init(|| CardDb::load(DB_PATH).unwrap()).clone()
}

fn base() -> SigilDef {
    RogueData::load(ROGUE_DIR).unwrap().sigil("pure_chaos").unwrap().clone()
}

fn rng(seed: u64) -> ChaCha8Rng {
    ChaCha8Rng::seed_from_u64(seed)
}

/// A Deck with something for every template.
fn rich_deck() -> Vec<CardId> {
    let mut d = vec![DARK_MAGICIAN, DARK_MAGICIAN, DMG, DMG, HARPIE, HARPIE, MAN_EATER, MAN_EATER, SKULL, SKULL, BLS];
    d.extend([CELTIC; 3]);
    d.extend([AXE_RAIDER; 3]);
    d.extend([MIRROR_FORCE, TRAP_HOLE, MAGIC_CYLINDER, POT, RAIGEKI, REBORN, SWORDS, DARK_PALADIN]);
    d
}

fn warriors() -> Vec<CardId> {
    vec![CELTIC, CELTIC, CELTIC, AXE_RAIDER, AXE_RAIDER, AXE_RAIDER]
}

/// Warriors, Harpie Ladies and Man-Eater Bugs: no subject covers more
/// than 60% of the monsters but EARTH.
fn mixed() -> Vec<CardId> {
    let mut d = warriors();
    d.extend([HARPIE, HARPIE, HARPIE, MAN_EATER, MAN_EATER, MAN_EATER]);
    d
}

/// A Summon guard that works on `id`, piercing or not.
fn guard_for(id: CardId, piercing: bool) -> ChaosEffect {
    (0..200)
        .map(|s| forced(&mixed(), "summon_guard", s))
        .find(|e| e.touches.contains(&id) && e.sigil.effect_text.as_deref().unwrap().contains("piercing") == piercing)
        .expect("a guard for it")
}

fn forced(deck: &[CardId], key: &str, seed: u64) -> ChaosEffect {
    generate_chaos_template(&db(), &base(), deck, &mut rng(seed), key).unwrap_or_else(|| panic!("{key} fits the Deck"))
}

/// A duel config with `chaos` as player 0's only sigil.
fn config(chaos: &ChaosEffect, seed: u64, extra: Vec<CardId>) -> DuelConfig {
    let mut sigils: [Vec<SigilCard>; 2] = Default::default();
    sigils[0] = chaos.sigil.duel_card().into_iter().collect();
    let mut boosts: [Vec<StatBoost>; 2] = Default::default();
    boosts[0] = chaos.sigil.boosts();
    let mut ex: [Vec<CardId>; 2] = Default::default();
    ex[0] = extra;
    DuelConfig { seed, first_player: 0, sigils, boosts, extra: ex, ..Default::default() }
}

/// Player 0, holding `chaos`, in Main Phase 1 of turn 3 with `hand` and
/// `deck`; Celtics for player 1, with an empty field.
fn duel(chaos: &ChaosEffect, hand: &[CardId], deck: &[CardId]) -> Duel {
    let (mut d, _) = Duel::new(db(), [vec![CELTIC; 40], vec![CELTIC; 40]], config(chaos, 0, Vec::new())).unwrap();
    while d.phase != Phase::Main1 {
        d.apply(Action::NextPhase).unwrap();
    }
    settle(&mut d);
    d.players[0].lp = 8000;
    d.turn = 3;
    d.players[0].hand = hand.to_vec();
    d.players[0].deck = deck.to_vec();
    d
}

/// Play on until idle in Main Phase (or Battle Phase): the first pick
/// (the opponent's cards first), sigil effects used, every other window
/// passed.
fn settle(d: &mut Duel) {
    for _ in 0..200 {
        let legal = d.legal_actions();
        if d.result.is_some() || (d.prompt().kind == PromptKind::Idle && legal.contains(&Action::NextPhase)) {
            return;
        }
        let a = legal
            .iter()
            .find(|a| matches!(a, Action::Activate { source, .. } if source.loc == Location::Sigil))
            .or_else(|| legal.iter().find(|a| matches!(a, Action::Pick { card } if card.player == 1)))
            .or_else(|| legal.iter().find(|a| matches!(a, Action::Pick { .. })))
            .cloned()
            .or_else(|| legal.contains(&Action::Pass).then_some(Action::Pass))
            .unwrap_or_else(|| legal[0].clone());
        d.apply(a).unwrap();
    }
    panic!("never settled");
}

fn summon_action(d: &Duel, id: CardId) -> Option<Action> {
    let idx = d.players[0].hand.iter().position(|&c| c == id)?;
    d.legal_actions().into_iter().find(|a| matches!(a, Action::NormalSummon { hand_idx, .. } if *hand_idx == idx))
}

fn summon(d: &mut Duel, id: CardId) {
    let a = summon_action(d, id).expect("it can be Normal Summoned");
    d.apply(a).unwrap();
    settle(d);
}

fn up(d: &mut Duel, p: PlayerId, zone: usize, id: CardId) {
    d.players[p].monsters[zone] = Some(FieldCard::new(id, Position::FaceUpAttack, 0));
}

// ------------------------------------------------------------- rolling

#[test]
fn an_empty_deck_has_no_effect() {
    assert_eq!(generate(&db(), &base(), &[], &mut rng(1), None), None);
    // Cards the database doesn't know are no Deck.
    assert_eq!(generate(&db(), &base(), &[1, 2, 3], &mut rng(1), None), None);
}

#[test]
fn every_effect_touches_the_deck_and_has_text() {
    let decks = [rich_deck(), warriors(), vec![HARPIE, HARPIE, HARPIE, POT, POT, POT], vec![DARK_MAGICIAN, DMG, MIRROR_FORCE]];
    let keys: Vec<&str> = CHAOS_TEMPLATES.iter().map(|t| t.0).collect();
    for deck in &decks {
        for seed in 0..60 {
            let e = generate(&db(), &base(), deck, &mut rng(seed), None).expect("an effect");
            assert!(keys.contains(&e.template.as_str()), "{}", e.template);
            assert!(!e.touches.is_empty());
            assert!(e.touches.iter().all(|id| deck.contains(id)), "{} touches {:?}", e.template, e.touches);
            assert!(e.touches_deck(deck));
            let text = e.sigil.text();
            assert!(text.ends_with('.') || text.ends_with(".)"), "{}: {text}", e.template);
            // The rolled text replaces the data's description.
            assert!(!text.contains("Randomly generates"), "{text}");
            assert_eq!(e.sigil.id, "pure_chaos");
            assert!(e.sigil.has_boost() || e.sigil.duel_card().is_some(), "{} does something", e.template);
        }
    }
}

#[test]
fn the_same_seed_rolls_the_same_effect() {
    let deck = rich_deck();
    for seed in 0..20 {
        let a = generate(&db(), &base(), &deck, &mut rng(seed), None);
        let b = generate(&db(), &base(), &deck, &mut rng(seed), None);
        assert_eq!(a, b);
    }
    // And different seeds roll different kinds of effect.
    let kinds: std::collections::BTreeSet<String> =
        (0..60).map(|s| generate(&db(), &base(), &deck, &mut rng(s), None).unwrap().template).collect();
    assert!(kinds.len() >= 10, "{kinds:?}");
}

#[test]
fn the_last_template_comes_up_less() {
    let deck = warriors();
    let count = |avoid: Option<&str>| {
        (0..300).filter(|&s| generate(&db(), &base(), &deck, &mut rng(s), avoid).unwrap().template == "atk").count()
    };
    let (usual, avoided) = (count(None), count(Some("atk")));
    assert!(usual > 20, "{usual}");
    assert!(avoided * 3 < usual, "atk {usual} times, {avoided} when avoided");
}

#[test]
fn subjects_and_text_follow_the_deck() {
    // Harpie Ladies are the only monsters narrow enough (60% or less).
    let mut deck = vec![HARPIE, HARPIE, HARPIE, CELTIC, CELTIC, CELTIC];
    deck.extend([AXE_RAIDER, AXE_RAIDER]);
    for seed in 0..10 {
        let e = forced(&deck, "battle_draw", seed);
        assert!(e.sigil.effect_text.as_deref().unwrap().starts_with("Once per turn, if a"), "{:?}", e.sigil.effect_text);
        assert_eq!(e.touches, vec![HARPIE]);
    }
    // A stat boost is the sigil's own boost, worded as the other sigils'.
    let deck = vec![HARPIE, HARPIE, HARPIE];
    let e = forced(&deck, "atk", 3);
    assert_eq!(e.sigil.effect_text, None);
    assert!(e.sigil.text().contains(" you control gain ") && e.sigil.text().ends_with(" ATK."), "{}", e.sigil.text());
    assert!(e.sigil.boosts()[0].matches(db().get(HARPIE).unwrap(), false));
    // Named cards are in the Deck.
    let e = forced(&deck, "open_named", 0);
    assert_eq!(e.sigil.effect_text.as_deref(), Some("At the start of the Duel: Add 1 \"Harpie Lady\" from your Deck to your hand."));
    // Templates the Deck can't use don't come.
    let empty = |key| generate_chaos_template(&db(), &base(), &deck, &mut rng(0), key);
    assert_eq!(empty("open_spell"), None);
    assert_eq!(empty("flip_draw"), None);
    assert_eq!(empty("tribute_draw"), None);
}

#[test]
fn archetypes_need_two_monsters_carrying_the_name() {
    let names = |deck: &[CardId]| -> Vec<String> {
        (0..80).filter_map(|s| forced(deck, "atk", s).sigil.names.first().cloned()).collect()
    };
    // Dark Magician and Dark Magician Girl: "Dark Magician" monsters.
    assert!(names(&[DARK_MAGICIAN, DMG]).iter().any(|n| n == "Dark Magician"));
    // One "Dark Magician" alone is no archetype.
    assert!(names(&[DARK_MAGICIAN, CELTIC]).is_empty());
}

#[test]
fn every_template_works_in_a_duel() {
    let deck = rich_deck();
    let extra: Vec<CardId> = deck.iter().copied().filter(|&id| id == DARK_PALADIN).collect();
    let mut main: Vec<CardId> = deck.iter().copied().filter(|&id| id != DARK_PALADIN).collect();
    while main.len() < 40 {
        main.push(CELTIC);
    }
    for &(key, _) in CHAOS_TEMPLATES.iter() {
        for seed in 0..3 {
            let e = forced(&deck, key, seed);
            assert_eq!(e.template, key);
            let (mut d, _) = Duel::new(db(), [main.clone(), main.clone()], config(&e, seed, extra.clone()))
                .unwrap_or_else(|err| panic!("{key}: {err:?}"));
            // Random legal play for a few turns.
            let mut r = rng(seed + 100);
            for _ in 0..1500 {
                if d.result.is_some() || d.turn > 6 {
                    break;
                }
                let legal = d.legal_actions();
                assert!(!legal.is_empty(), "{key}: no action");
                let sigil = legal.iter().find(|a| matches!(a, Action::Activate { source, .. } if source.loc == Location::Sigil));
                let a = match sigil {
                    Some(a) if r.gen_bool(0.7) => a.clone(),
                    _ => legal[r.gen_range(0..legal.len())].clone(),
                };
                d.apply(a).unwrap_or_else(|err| panic!("{key}: {err:?}"));
            }
        }
    }
}

// --------------------------------------------------------------- duels

#[test]
fn a_second_normal_summon_of_the_kind() {
    let e = forced(&warriors(), "extra_summon", 0);
    let mut d = duel(&e, &[CELTIC, AXE_RAIDER, CELTIC], &[CELTIC; 5]);
    // One of the kind takes the extra Normal Summon first (upstream's
    // EFFECT_EXTRA_SUMMON_COUNT: either order); the turn's own is free.
    summon(&mut d, CELTIC);
    let idx = d.players[0].hand.iter().position(|&c| c == AXE_RAIDER).unwrap();
    assert!(summon_action(&d, AXE_RAIDER).is_some(), "hand {idx}");
    summon(&mut d, AXE_RAIDER);
    // Both used: no third, and no Set.
    assert!(summon_action(&d, CELTIC).is_none());
    assert!(!d.legal_actions().iter().any(|a| matches!(a, Action::SetMonster { .. })), "no extra Set");
    assert_eq!(d.players[0].monsters.iter().flatten().count(), 2);
}

#[test]
fn the_extra_normal_summon_is_only_for_its_monsters() {
    // Harpie Ladies only: a Warrior can't use it.
    let e = forced(&[HARPIE, HARPIE, HARPIE], "extra_summon", 0);
    let mut d = duel(&e, &[HARPIE, CELTIC, HARPIE], &[CELTIC; 5]);
    summon(&mut d, CELTIC);
    assert!(summon_action(&d, HARPIE).is_some());
    // A Harpie first takes the extra one: the turn's own is still free.
    let mut d = duel(&e, &[HARPIE, CELTIC, CELTIC], &[CELTIC; 5]);
    summon(&mut d, HARPIE);
    assert!(summon_action(&d, CELTIC).is_some());
    summon(&mut d, CELTIC);
    assert!(summon_action(&d, CELTIC).is_none());
}

#[test]
fn a_second_attack() {
    // Harpie Ladies are a fifth of the monsters: narrow enough.
    let mut deck = vec![HARPIE, HARPIE];
    deck.extend([CELTIC; 8]);
    let e = forced(&deck, "second_attack", 0);
    assert_eq!(e.touches, vec![HARPIE]);
    let mut d = duel(&e, &[], &[CELTIC; 5]);
    up(&mut d, 0, 0, HARPIE);
    up(&mut d, 0, 1, CELTIC);
    while d.phase != Phase::Battle {
        d.apply(Action::NextPhase).unwrap();
    }
    for _ in 0..2 {
        d.apply(Action::Attack { attacker: 0, target: AttackTarget::Direct }).unwrap();
        settle(&mut d);
    }
    assert_eq!(d.players[1].lp, 8000 - 2600);
    assert!(!d.legal_actions().contains(&Action::Attack { attacker: 0, target: AttackTarget::Direct }));
    // The Celtic attacks once.
    d.apply(Action::Attack { attacker: 1, target: AttackTarget::Direct }).unwrap();
    settle(&mut d);
    assert!(!d.legal_actions().contains(&Action::Attack { attacker: 1, target: AttackTarget::Direct }));
}

#[test]
fn a_flip_draws_once_per_turn() {
    let e = forced(&[MAN_EATER, MAN_EATER, CELTIC], "flip_draw", 0);
    assert_eq!(e.touches, vec![MAN_EATER]);
    let mut d = duel(&e, &[], &[CELTIC; 5]);
    up(&mut d, 1, 0, CELTIC);
    d.players[0].monsters[0] = Some(FieldCard::new(MAN_EATER, Position::FaceDownDefense, 0));
    d.apply(Action::FlipSummon { zone: 0 }).unwrap();
    settle(&mut d);
    assert_eq!(d.players[0].hand.len(), 1);
    // Another one (whatever the first one's effect destroyed).
    up(&mut d, 1, 1, CELTIC);
    d.players[0].monsters[1] = Some(FieldCard::new(MAN_EATER, Position::FaceDownDefense, 0));
    d.apply(Action::FlipSummon { zone: 1 }).unwrap();
    settle(&mut d);
    assert_eq!(d.players[0].hand.len(), 1, "once per turn");
}

#[test]
fn a_summoned_monster_keeps_its_grant() {
    for piercing in [true, false] {
        let e = guard_for(CELTIC, piercing);
        let mut d = duel(&e, &[CELTIC], &[CELTIC; 5]);
        summon(&mut d, CELTIC);
        let m = d.players[0].monsters.iter().flatten().next().unwrap();
        assert_eq!((m.granted_piercing, m.granted_battle_proof), (piercing, !piercing));
    }
}

#[test]
fn piercing_from_a_grant() {
    let e = guard_for(AXE_RAIDER, true);
    let mut d = duel(&e, &[AXE_RAIDER], &[CELTIC; 5]);
    summon(&mut d, AXE_RAIDER);
    d.players[1].monsters[0] = Some(FieldCard::new(MAN_EATER, Position::FaceUpDefense, 0));
    while d.phase != Phase::Battle {
        d.apply(Action::NextPhase).unwrap();
    }
    let zone = (0..5).find(|&z| d.players[0].monsters[z].is_some()).unwrap();
    d.apply(Action::Attack { attacker: zone, target: AttackTarget::Monster(0) }).unwrap();
    settle(&mut d);
    assert_eq!(d.players[1].lp, 8000 - (1700 - 600));
}

#[test]
fn battle_proof_from_a_grant() {
    let e = guard_for(CELTIC, false);
    let mut d = duel(&e, &[CELTIC], &[CELTIC; 5]);
    summon(&mut d, CELTIC);
    let zone = (0..5).find(|&z| d.players[0].monsters[z].is_some()).unwrap();
    // The opponent's Summoned Skull attacks it.
    up(&mut d, 1, 0, SKULL);
    d.turn_player = 1;
    d.turn = 4;
    d.phase = Phase::Battle;
    settle(&mut d);
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Monster(zone) }).unwrap();
    settle(&mut d);
    assert_eq!(d.players[0].monsters[zone].as_ref().map(|m| m.card), Some(CELTIC));
    assert_eq!(d.players[0].lp, 8000 - 1100);
}

#[test]
fn a_spell_or_trap_is_set_at_the_start() {
    let mut deck = vec![MIRROR_FORCE, TRAP_HOLE, MAGIC_CYLINDER, POT];
    let e = forced(&deck, "open_set", 0);
    deck.extend([CELTIC; 36]);
    let (d, _) = Duel::new(db(), [deck, vec![CELTIC; 40]], config(&e, 0, Vec::new())).unwrap();
    let set: Vec<&FieldCard> = d.players[0].spell_traps.iter().flatten().collect();
    assert_eq!(set.len(), 1);
    assert_eq!(set[0].position, Position::FaceDownDefense);
    assert!([MIRROR_FORCE, TRAP_HOLE, MAGIC_CYLINDER, POT].contains(&set[0].card));
    assert_eq!(d.players[0].deck.len() + d.players[0].hand.len(), 39);
}

#[test]
fn opponents_lose_atk_while_you_control_the_kind() {
    let e = forced(&[HARPIE, HARPIE, HARPIE], "while_weaken", 0);
    let n: i32 = e.sigil.effect_text.as_deref().unwrap().split(" lose ").nth(1).unwrap().trim_end_matches(" ATK.").parse().unwrap();
    let mut d = duel(&e, &[], &[CELTIC; 5]);
    up(&mut d, 1, 0, SKULL);
    assert_eq!(d.atk(CardRef::monster(1, 0)), 2500);
    up(&mut d, 0, 0, HARPIE);
    assert_eq!(d.atk(CardRef::monster(1, 0)), 2500 - n);
}

#[test]
fn a_tribute_summon_draws() {
    let e = forced(&[SKULL, CELTIC], "tribute_draw", 0);
    let mut d = duel(&e, &[SKULL], &[CELTIC; 5]);
    up(&mut d, 0, 0, CELTIC);
    summon(&mut d, SKULL);
    assert_eq!(d.players[0].hand, vec![CELTIC]);
}

#[test]
fn a_monster_lost_in_battle_draws() {
    let e = forced(&[CELTIC, CELTIC], "fallen_draw", 0);
    let mut d = duel(&e, &[], &[CELTIC; 5]);
    up(&mut d, 0, 0, CELTIC);
    up(&mut d, 1, 0, SKULL);
    d.turn_player = 1;
    d.turn = 4;
    d.phase = Phase::Battle;
    settle(&mut d);
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Monster(0) }).unwrap();
    settle(&mut d);
    assert!(d.players[0].monsters[0].is_none());
    assert_eq!(d.players[0].hand, vec![CELTIC]);
}

#[test]
fn a_monster_comes_back_once_per_duel() {
    let e = forced(&[CELTIC, CELTIC], "revive", 0);
    let mut d = duel(&e, &[], &[CELTIC; 5]);
    let sigil_use = |d: &Duel| {
        d.legal_actions().into_iter().find(|a| matches!(a, Action::Activate { source, .. } if source.loc == Location::Sigil))
    };
    // Nothing in the GY yet.
    assert!(sigil_use(&d).is_none());
    d.players[0].graveyard = vec![CELTIC, CELTIC];
    d.apply(sigil_use(&d).expect("it can be used")).unwrap();
    settle(&mut d);
    assert_eq!(d.players[0].monsters.iter().flatten().map(|m| m.card).collect::<Vec<_>>(), vec![CELTIC]);
    assert!(sigil_use(&d).is_none(), "once per Duel");
}
