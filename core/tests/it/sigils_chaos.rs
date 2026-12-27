//! Pure Chaos (upstream's `pure_chaos.py`): the effect rolled for the run's
//! Deck, the YGOScript written for it, and what each of them does in a Duel
//! (rule `pure-chaos`). Ported from the old engine's tests.

use std::sync::OnceLock;

use duel_core::engine::{DuelRecord, PromptKind};
use duel_core::rogue::*;
use duel_core::state::FieldCard;
use duel_core::*;
use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;

use crate::common::*;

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

/// One database for every roll: cloning it for each is slow.
fn cards() -> &'static CardDb {
    static DB: OnceLock<CardDb> = OnceLock::new();
    DB.get_or_init(db)
}

fn base() -> &'static SigilDef {
    static BASE: OnceLock<SigilDef> = OnceLock::new();
    BASE.get_or_init(|| rogue_data().sigil("pure_chaos").unwrap().clone())
}

/// A face-up monster in `p`'s zone.
fn put(d: &mut Duel, p: PlayerId, zone: usize, id: CardId) {
    place(d, p, zone, id, Position::FaceUpAttack);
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
    generate_chaos_template(cards(), base(), deck, &mut rng(seed), key).unwrap_or_else(|| panic!("{key} fits the Deck"))
}

/// A duel config with `chaos` as player 0's only sigil.
fn config(chaos: &ChaosEffect, seed: u64, extra: Vec<CardId>) -> DuelConfig {
    let sigils = [chaos.sigil.duel_card(cards()).into_iter().collect::<Vec<_>>(), Vec::new()];
    assert_eq!(sigils[0].len(), 1, "{} has a script", chaos.template);
    DuelConfig { seed, first_player: 0, sigils, extra: [extra, Vec::new()], ..Default::default() }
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
    d.players[0].hand = hand.to_vec().into();
    d.players[0].deck = deck.to_vec().into();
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

// ------------------------------------------------------------- rolling

#[test]
fn an_empty_deck_has_no_effect() {
    assert_eq!(generate(cards(), base(), &[], &mut rng(1), None, &[]), None);
    // Cards the database doesn't know are no Deck.
    assert_eq!(generate(cards(), base(), &[1, 2, 3], &mut rng(1), None, &[]), None);
}

#[test]
fn every_effect_touches_the_deck_and_has_text() {
    let decks = [rich_deck(), warriors(), vec![HARPIE, HARPIE, HARPIE, POT, POT, POT], vec![DARK_MAGICIAN, DMG, MIRROR_FORCE]];
    let keys: Vec<&str> = CHAOS_TEMPLATES.iter().map(|t| t.0).collect();
    for deck in &decks {
        for seed in 0..60 {
            let e = generate(cards(), base(), deck, &mut rng(seed), None, &[]).expect("an effect");
            assert!(keys.contains(&e.template.as_str()), "{}", e.template);
            assert!(!e.touches.is_empty());
            assert!(e.touches.iter().all(|id| deck.contains(id)), "{} touches {:?}", e.template, e.touches);
            assert!(e.touches_deck(deck));
            assert!(e.compiles(cards()), "{}: {:?}", e.template, e.sigil.script);
            let text = e.sigil.text();
            assert!(text.ends_with('.') || text.ends_with(".)"), "{}: {text}", e.template);
            // The rolled text replaces the data's description.
            assert!(!text.contains("Randomly generates"), "{text}");
            assert_eq!(e.sigil.id, "pure_chaos");
            assert!(e.sigil.duel_card(cards()).is_some(), "{} does something", e.template);
        }
    }
}

#[test]
fn the_same_seed_rolls_the_same_effect() {
    let deck = rich_deck();
    for seed in 0..20 {
        let a = generate(cards(), base(), &deck, &mut rng(seed), None, &[]);
        let b = generate(cards(), base(), &deck, &mut rng(seed), None, &[]);
        assert_eq!(a, b);
    }
    // And different seeds roll different kinds of effect.
    let kinds: std::collections::BTreeSet<String> =
        (0..60).map(|s| generate(cards(), base(), &deck, &mut rng(s), None, &[]).unwrap().template).collect();
    assert!(kinds.len() >= 10, "{kinds:?}");
}

#[test]
fn the_last_template_comes_up_less() {
    let deck = warriors();
    let count = |avoid: Option<&str>| {
        (0..300).filter(|&s| generate(cards(), base(), &deck, &mut rng(s), avoid, &[]).unwrap().template == "atk").count()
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
    let empty = |key| generate_chaos_template(cards(), base(), &deck, &mut rng(0), key);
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
    put(&mut d, 0, 0, HARPIE);
    put(&mut d, 0, 1, CELTIC);
    to_phase(&mut d, Phase::Battle);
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
    put(&mut d, 1, 0, CELTIC);
    d.players[0].monsters[0] = Some(FieldCard::new(MAN_EATER, Position::FaceDownDefense, 0));
    d.apply(Action::FlipSummon { zone: 0 }).unwrap();
    settle(&mut d);
    assert_eq!(d.players[0].hand.len(), 1);
    // Another one (whatever the first one's effect destroyed).
    put(&mut d, 1, 1, CELTIC);
    d.players[0].monsters[1] = Some(FieldCard::new(MAN_EATER, Position::FaceDownDefense, 0));
    d.apply(Action::FlipSummon { zone: 1 }).unwrap();
    settle(&mut d);
    assert_eq!(d.players[0].hand.len(), 1, "once per turn");
}

#[test]
fn piercing_from_a_grant() {
    let e = guard_for(AXE_RAIDER, true);
    let mut d = duel(&e, &[AXE_RAIDER], &[CELTIC; 5]);
    summon(&mut d, AXE_RAIDER);
    d.players[1].monsters[0] = Some(FieldCard::new(MAN_EATER, Position::FaceUpDefense, 0));
    to_phase(&mut d, Phase::Battle);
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
    put(&mut d, 1, 0, SKULL);
    next_turn(&mut d, Phase::Battle);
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
    let (mut d, _) = Duel::new(db(), [deck, vec![CELTIC; 40]], config(&e, 0, Vec::new())).unwrap();
    settle(&mut d);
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
    put(&mut d, 1, 0, SKULL);
    assert_eq!(d.atk(CardRef::monster(1, 0)), 2500);
    put(&mut d, 0, 0, HARPIE);
    assert_eq!(d.atk(CardRef::monster(1, 0)), 2500 - n);
}

#[test]
fn a_tribute_summon_draws() {
    let e = forced(&[SKULL, CELTIC], "tribute_draw", 0);
    let mut d = duel(&e, &[SKULL], &[CELTIC; 5]);
    put(&mut d, 0, 0, CELTIC);
    summon(&mut d, SKULL);
    assert_eq!(d.players[0].hand.to_vec(), vec![CELTIC]);
}

#[test]
fn a_monster_lost_in_battle_draws() {
    let e = forced(&[CELTIC, CELTIC], "fallen_draw", 0);
    let mut d = duel(&e, &[], &[CELTIC; 5]);
    put(&mut d, 0, 0, CELTIC);
    put(&mut d, 1, 0, SKULL);
    next_turn(&mut d, Phase::Battle);
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Monster(0) }).unwrap();
    settle(&mut d);
    assert!(d.players[0].monsters[0].is_none());
    assert_eq!(d.players[0].hand.to_vec(), vec![CELTIC]);
}

#[test]
fn a_grant_is_gone_once_the_monster_is_face_down() {
    let e = guard_for(CELTIC, false);
    let mut d = duel(&e, &[CELTIC], &[CELTIC; 5]);
    summon(&mut d, CELTIC);
    let zone = zone_of(&d, 0, CELTIC);
    let m = d.players[0].monsters[zone].as_mut().unwrap();
    assert_ne!(m.gifts, 0);
    m.renew();
    assert_eq!(m.gifts, 0);
}

/// "At the start of the Duel: Add 1 X": the player picks which.
#[test]
fn the_player_chooses_what_is_added() {
    let deck = vec![HARPIE, HARPIE, CELTIC, AXE_RAIDER, POT, RAIGEKI, REBORN];
    let e = forced(&deck, "open_spell", 0);
    let mut main = deck.clone();
    main.extend([CELTIC; 34]);
    // Whatever the opening hand holds, some Spell is left in some game.
    for seed in 0..20 {
        let (mut d, _) = Duel::new(db(), [main.clone(), vec![CELTIC; 40]], config(&e, seed, Vec::new())).unwrap();
        for _ in 0..20 {
            let picks: Vec<Action> = d.legal_actions().into_iter().filter(|a| matches!(a, Action::Pick { .. })).collect();
            if picks.len() >= 2 {
                let Action::Pick { card } = picks[1] else { unreachable!() };
                let want = d.players[0].deck[card.idx];
                d.apply(picks[1].clone()).unwrap();
                settle(&mut d);
                assert!(d.players[0].hand.contains(&want));
                return;
            }
            if d.phase == Phase::Main1 {
                break;
            }
            let legal = d.legal_actions();
            let a = if legal.contains(&Action::Pass) { Action::Pass } else { legal[0].clone() };
            d.apply(a).unwrap();
        }
    }
    panic!("never asked which Spell");
}

/// Player 0 reaches their next Main Phase 1 with `grave` in the GY; whether
/// they were asked, answering `yes`.
fn next_main(d: &mut Duel, yes: bool) -> bool {
    let turn = d.turn;
    let mut asked = false;
    for _ in 0..200 {
        let legal = d.legal_actions();
        if d.turn > turn && d.turn_player == 0 && d.phase == Phase::Main1 && d.prompt().kind == PromptKind::Idle {
            return asked;
        }
        let used = legal.iter().find(|a| matches!(a, Action::Activate { source, .. } if source.loc == Location::Sigil)).cloned();
        let a = if let Some(a) = used {
            assert_eq!((d.phase, d.turn_player), (Phase::Main1, 0), "at the start of your Main Phase 1");
            asked = true;
            if yes { a } else { Action::Pass }
        } else if legal.contains(&Action::Pass) {
            Action::Pass
        } else if legal.contains(&Action::NextPhase) {
            Action::NextPhase
        } else {
            legal[0].clone()
        };
        d.apply(a).unwrap();
    }
    panic!("never got there");
}

#[test]
fn revive_and_recover_ask_once_per_duel_at_the_start_of_main_phase_1() {
    let revive = forced(&[HARPIE, HARPIE, HARPIE], "revive", 0);
    let mut d = duel(&revive, &[], &[CELTIC; 9]);
    d.players[0].graveyard = vec![HARPIE, HARPIE].into();
    // "You can": a no is not a use.
    assert!(next_main(&mut d, false));
    assert!(monsters(&d, 0).is_empty());
    assert!(next_main(&mut d, true));
    assert_eq!(monsters(&d, 0), [HARPIE]);
    assert!(!next_main(&mut d, true), "once per Duel");

    let named = forced(&[HARPIE, HARPIE, HARPIE], "gy_named", 0);
    let mut d = duel(&named, &[], &[CELTIC; 9]);
    d.players[0].graveyard = vec![CELTIC].into();
    assert!(!next_main(&mut d, true), "not there");
    d.players[0].graveyard = vec![HARPIE].into();
    assert!(next_main(&mut d, true));
    assert!(d.players[0].hand.contains(&HARPIE));
}

/// Its Summon guard and ATK are only for the monsters it is about.
#[test]
fn a_summon_gives_atk_to_that_monster_only() {
    let e = forced(&[HARPIE, HARPIE, HARPIE], "summon_atk", 0);
    let mut d = duel(&e, &[HARPIE, CELTIC], &[CELTIC; 5]);
    summon(&mut d, HARPIE);
    let z = zone_of(&d, 0, HARPIE);
    assert!(atk(&d, 0, z) > 1300);
    let was = atk(&d, 0, z);
    next_main(&mut d, true);
    summon(&mut d, CELTIC);
    assert_eq!(atk(&d, 0, zone_of(&d, 0, CELTIC)), 1400);
    assert_eq!(atk(&d, 0, z), was);
}

// ------------------------------------------------------------- scripts

/// Whatever card a template names, its script can say it.
#[test]
fn every_cards_name_compiles() {
    let db = db();
    let idents = script::Idents::from_db(&db);
    let mut bad = Vec::new();
    for id in db.ids() {
        let name = &db.get(id).unwrap().name;
        let src = format!(
            "sigil pure_chaos {{ effect {{ label: \"x\"; continuous: [ boost(controlled, 300, 0, while = count(face_up & name == {}, $user.monster_zone) > 0) ]; }} }}",
            script::card_ident(name)
        );
        if let Err(e) = script::compile_sigil(&src, &idents) {
            bad.push(format!("{name}: {e}"));
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

/// The script's label is the sigil's text: what the Duel shows.
#[test]
fn a_rolled_effect_shows_its_text_in_the_duel() {
    for &(key, _) in CHAOS_TEMPLATES.iter() {
        let e = forced(&rich_deck(), key, 1);
        let d = duel(&e, &[], &[CELTIC; 5]);
        let card = d.card_at(CardRef::sigil(0, 0)).unwrap();
        assert_eq!(d.sigil_label(card), Some(e.sigil.text()), "{key}");
        assert!(!e.sigil.text().contains("Life Points"));
    }
}

#[test]
fn a_script_that_does_not_compile_is_refused() {
    let mut sigils = sigil_cards(&["warrior_blade"]);
    sigils[0].script = Some("sigil pure_chaos { effect { nonsense } }".into());
    let r = Duel::new(db(), [vec![CELTIC; 40], vec![CELTIC; 40]], DuelConfig { sigils: [sigils, Vec::new()], ..Default::default() });
    assert!(matches!(r, Err(DuelError::Scripts(_))));
}

/// Quick-saves and replays keep the rolled script.
#[test]
fn a_saved_duel_keeps_the_rolled_effect() {
    let e = forced(&[HARPIE, HARPIE, HARPIE], "while_weaken", 0);
    let (mut d, _) = Duel::new(db(), [vec![HARPIE; 40], vec![CELTIC; 40]], config(&e, 0, Vec::new())).unwrap();
    to_phase(&mut d, Phase::Main1);
    let json = serde_json::to_string(&d.record()).unwrap();
    let record: DuelRecord = serde_json::from_str(&json).unwrap();
    let (mut back, _) = Duel::replay(db(), &record).unwrap();
    put(&mut back, 1, 0, SKULL);
    put(&mut back, 0, 0, HARPIE);
    assert!(atk(&back, 1, 0) < 2500);
}

// --------------------------------------------------------------- the run

fn run_with_chaos() -> RogueRun {
    let data = rogue_data();
    let mut run = RogueRun::new(&data, 3);
    run.sigils = vec!["pure_chaos".into()];
    run
}

#[test]
fn the_run_keeps_its_effect_and_takes_it_into_the_duel() {
    let (db, data) = (db(), rogue_data());
    let mut run = run_with_chaos();
    let deck = rich_deck();
    run.ensure_chaos(&db, &data, &deck);
    let rolled = run.chaos.clone().expect("rolled");
    run.ensure_chaos(&db, &data, &deck);
    assert_eq!(run.chaos.as_ref(), Some(&rolled), "kept");
    let json = serde_json::to_string(&run).unwrap();
    let mut back: RogueRun = serde_json::from_str(&json).unwrap();
    back.ensure_chaos(&db, &data, &deck);
    assert_eq!(back.chaos.as_ref(), Some(&rolled), "the save keeps it");
    let mut cfg = DuelConfig::default();
    apply_curses(&back, &data, &db, 0, &mut cfg, &mut [vec![CELTIC; 40], vec![CELTIC; 40]]);
    let mine: Vec<_> = cfg.sigils[0].iter().map(|s| (s.id.as_str(), s.script.clone())).collect();
    assert_eq!(mine, [("pure_chaos", rolled.sigil.script.clone())]);
}

/// A save from before the scripts: the old effect loads, and a new one is
/// rolled in its place.
#[test]
fn an_effect_with_no_script_is_rolled_again() {
    let (db, data) = (db(), rogue_data());
    let mut run = run_with_chaos();
    let deck = rich_deck();
    run.ensure_chaos(&db, &data, &deck);
    let mut json = serde_json::to_value(&run).unwrap();
    let old = json["chaos"].as_object_mut().unwrap();
    old.remove("attribute");
    let sigil = old["sigil"].as_object_mut().unwrap();
    sigil.remove("script");
    sigil.insert("effects".into(), serde_json::json!([{ "trigger": "standby", "ops": [{ "op": "draw", "n": 1 }] }]));
    let mut back: RogueRun = serde_json::from_value(json).unwrap();
    assert!(back.chaos.as_ref().unwrap().sigil.script.is_none());
    back.ensure_chaos(&db, &data, &deck);
    assert!(back.chaos.as_ref().unwrap().compiles(&db));
}

/// Transplant sigils give every monster of the Deck their Attribute, in
/// place of its own.
#[test]
fn a_transplanted_attribute_is_the_only_one_it_is_about() {
    let deck = warriors();
    let water = vec!["water".to_string()];
    let mut some = 0;
    for s in 0..150 {
        let e = generate(cards(), base(), &deck, &mut rng(s), None, &water).unwrap();
        assert!(e.attribute.is_none() || e.attribute.as_deref() == Some("water"), "{:?}", e.attribute);
        if e.attribute.is_some() {
            some += 1;
            assert!(e.sigil.text().contains("WATER"), "{}", e.sigil.text());
        }
    }
    assert!(some > 0);
    let earth = (0..150).map(|s| generate(cards(), base(), &deck, &mut rng(s), None, &[]).unwrap()).find(|e| e.attribute.as_deref() == Some("earth")).unwrap();
    assert!(earth.keeps_attribute(&[]) && !earth.keeps_attribute(&water));
}
