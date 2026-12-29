//! Chains, response windows, lasting effects and Fusion, against the real
//! card database.

use crate::common::*;
use duel_core::effects::Trigger;
use duel_core::engine::{PromptKind, WindowCause};
use duel_core::state::{FieldCard, Location};
use duel_core::*;

const DB_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/data/cards/cards.db");

const BEWD: CardId = 89631139; // dragon 3000/2500
const CELTIC: CardId = 91152256; // warrior 1400/1200
const SILVER_FANG: CardId = 90357090; // beast 1200/800
const MAN_EATER: CardId = 54652250;
const ARMED_NINJA: CardId = 9076207;
const RAIGEKI: CardId = 12580477;
const REBORN: CardId = 83764718;
const STOP_DEFENSE: CardId = 63102017;
const TRAP_HOLE: CardId = 4206964;
const TWO_PRONGED: CardId = 83887306;
const SWORDS: CardId = 72302403;
const JAR: CardId = 50045299;
const POLY: CardId = 24094653;
const GAIA_KNIGHT: CardId = 6368038;
const CURSE_OF_DRAGON: CardId = 28279543;
const GAIA_CHAMPION: CardId = 66889139;

fn db() -> CardDb {
    CardDb::load(DB_PATH).unwrap()
}

/// Player 0 in Main Phase 1 of turn 1 holding `hand`; decks of Silver Fang;
/// `extra` as player 0's Extra Deck.
fn duel_with(hand: &[CardId], extra: &[CardId]) -> Duel {
    let cfg = DuelConfig { extra: [extra.to_vec(), vec![]], ..Default::default() };
    let (mut d, _) = Duel::new(db(), [vec![SILVER_FANG; 40], vec![SILVER_FANG; 40]], cfg).unwrap();
    d.players[0].hand = hand.to_vec().into();
    while d.phase != Phase::Main1 {
        d.apply(Action::NextPhase).unwrap();
    }
    d
}

fn duel(hand: &[CardId]) -> Duel {
    duel_with(hand, &[])
}

/// A card set face-down in a Spell & Trap Zone before this turn.
fn set_card(d: &mut Duel, p: PlayerId, zone: usize, id: CardId) {
    d.players[p].spell_traps[zone] = Some(FieldCard::new(id, Position::FaceDownDefense, 0));
}

fn activate(d: &mut Duel, id: CardId, targets: Vec<CardRef>) -> Vec<Event> {
    let idx = d.players[0].hand.iter().position(|&c| c == id).unwrap();
    d.apply(Action::Activate { source: CardRef::hand(0, idx), targets }).unwrap()
}

fn destroyed(ev: &[Event]) -> Vec<(PlayerId, CardId)> {
    ev.iter()
        .filter_map(|e| match e {
            Event::Destroyed { player, card, .. } => Some((*player, *card)),
            _ => None,
        })
        .collect()
}

/// Play on (passing every window, ending every turn) until `stop` holds.
fn play_until(d: &mut Duel, stop: impl Fn(&Duel) -> bool) {
    for _ in 0..500 {
        if stop(d) {
            return;
        }
        let legal = d.legal_actions();
        // A flip effect's targets: the first choice.
        let a = [Action::Pass, Action::EndTurn, Action::NextPhase]
            .into_iter()
            .find(|a| legal.contains(a))
            .or_else(|| legal.first().cloned())
            .expect("something to do");
        d.apply(a).unwrap();
    }
    panic!("never got there");
}

#[test]
fn every_scripted_card_loads() {
    let db = db();
    let scripted = db.ids().into_iter().filter(|&id| db.script(id).is_some()).count();
    assert!(scripted >= 50, "{scripted}");
    let two = &db.get(TWO_PRONGED).unwrap().effects[0];
    assert_eq!(two.trigger, Trigger::Quick);
    assert_eq!(db.script(GAIA_CHAMPION).unwrap().materials, vec![GAIA_KNIGHT, CURSE_OF_DRAGON]);
}

#[test]
fn two_pronged_attack_needs_two_of_yours_and_one_of_theirs() {
    let mut d = duel(&[]);
    set_card(&mut d, 0, 0, TWO_PRONGED);
    place(&mut d, 0, 0, CELTIC, Position::FaceUpAttack);
    place(&mut d, 1, 0, BEWD, Position::FaceUpAttack);
    let src = CardRef::spell_trap(0, 0);
    let usable = |d: &Duel| d.legal_actions().iter().any(|a| matches!(a, Action::Activate { source, .. } if *source == src));
    assert!(!usable(&d), "only one monster of mine");
    place(&mut d, 0, 1, SILVER_FANG, Position::FaceUpAttack);
    place(&mut d, 0, 2, MAN_EATER, Position::FaceUpAttack);
    place(&mut d, 1, 1, CELTIC, Position::FaceUpAttack);
    assert!(usable(&d));
    let targets = vec![CardRef::monster(0, 0), CardRef::monster(0, 2), CardRef::monster(1, 1)];
    let ev = d.apply(Action::Activate { source: src, targets }).unwrap();
    let mut gone = destroyed(&ev);
    gone.sort();
    let mut want = vec![(0, MAN_EATER), (0, CELTIC), (1, CELTIC)];
    want.sort();
    assert_eq!(gone, want);
    assert_eq!((d.players[0].monster_count(), d.players[1].monster_count()), (1, 1));
    assert_eq!(d.players[0].graveyard.last(), Some(&TWO_PRONGED));
}

#[test]
fn a_trap_answers_an_attack_declaration() {
    let mut d = duel(&[]);
    // Player 1's turn 2: their Blue-Eyes attacks; player 0 has Two-Pronged.
    set_card(&mut d, 0, 0, TWO_PRONGED);
    place(&mut d, 0, 0, CELTIC, Position::FaceUpAttack);
    place(&mut d, 0, 1, SILVER_FANG, Position::FaceUpAttack);
    place(&mut d, 1, 0, BEWD, Position::FaceUpAttack);
    play_until(&mut d, |d| d.turn == 2 && d.phase == Phase::Battle && d.prompt().kind == PromptKind::Idle);
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Monster(0) }).unwrap();
    let p = d.prompt();
    assert_eq!(p.player, 0);
    assert!(matches!(p.kind, PromptKind::Window { cause: WindowCause::Attack { .. } }));
    let targets = vec![CardRef::monster(0, 0), CardRef::monster(0, 1), CardRef::monster(1, 0)];
    d.apply(Action::Activate { source: CardRef::spell_trap(0, 0), targets }).unwrap();
    // Player 1 has nothing to chain: it resolves and the attack is off.
    play_until(&mut d, |d| d.prompt().kind == PromptKind::Idle);
    assert_eq!(d.players[1].monster_count(), 0);
    assert_eq!(d.players[0].lp, state::STARTING_LP);
}

#[test]
fn a_chain_resolves_last_link_first() {
    let mut d = duel(&[RAIGEKI]);
    set_card(&mut d, 1, 0, TWO_PRONGED);
    place(&mut d, 0, 0, CELTIC, Position::FaceUpAttack);
    place(&mut d, 1, 0, BEWD, Position::FaceUpAttack);
    place(&mut d, 1, 1, SILVER_FANG, Position::FaceUpAttack);
    place(&mut d, 1, 2, MAN_EATER, Position::FaceUpAttack);
    activate(&mut d, RAIGEKI, vec![]);
    // Player 1 may chain Two-Pronged Attack to Raigeki.
    assert_eq!(d.prompt(), Prompt { player: 1, kind: PromptKind::Window { cause: WindowCause::Chain } });
    let targets = vec![CardRef::monster(1, 1), CardRef::monster(1, 2), CardRef::monster(0, 0)];
    // Player 0 has nothing to chain (so isn't asked): the chain resolves.
    let ev = d.apply(Action::Activate { source: CardRef::spell_trap(1, 0), targets }).unwrap();
    let gone = destroyed(&ev);
    // Two-Pronged first (1's two and 0's Celtic), then Raigeki (Blue-Eyes).
    assert_eq!(gone.last(), Some(&(1, BEWD)));
    assert_eq!(gone.len(), 4);
    assert!(d.chain().is_empty());
    assert_eq!(d.prompt(), Prompt { player: 0, kind: PromptKind::Idle });
}

#[test]
fn a_target_that_left_is_skipped() {
    let mut d = duel(&[STOP_DEFENSE]);
    set_card(&mut d, 1, 0, TWO_PRONGED);
    place(&mut d, 0, 0, CELTIC, Position::FaceUpAttack);
    place(&mut d, 1, 0, SILVER_FANG, Position::FaceUpDefense);
    place(&mut d, 1, 1, MAN_EATER, Position::FaceUpAttack);
    activate(&mut d, STOP_DEFENSE, vec![CardRef::monster(1, 0)]);
    // Player 1 destroys their own target in response.
    let targets = vec![CardRef::monster(1, 0), CardRef::monster(1, 1), CardRef::monster(0, 0)];
    let ev = d.apply(Action::Activate { source: CardRef::spell_trap(1, 0), targets }).unwrap();
    assert!(!ev.iter().any(|e| matches!(e, Event::PositionChanged { .. })));
    assert_eq!(d.players[0].graveyard.last(), Some(&STOP_DEFENSE));
}

#[test]
fn windows_open_only_with_something_to_activate_unless_full_chain() {
    let mut d = duel(&[CELTIC, SILVER_FANG]);
    // Nothing set: the summon needs no answer.
    d.apply(Action::NormalSummon { hand_idx: 0, tributes: vec![] }).unwrap();
    assert_eq!(d.prompt().kind, PromptKind::Idle);
    // Full chain: player 1 is asked anyway.
    let mut d = duel(&[CELTIC, SILVER_FANG]);
    d.set_full_chain(1, true);
    d.apply(Action::NormalSummon { hand_idx: 0, tributes: vec![] }).unwrap();
    assert_eq!(d.prompt(), Prompt { player: 1, kind: PromptKind::Window { cause: WindowCause::Summon(CardRef::monster(0, 2)) } });
    assert_eq!(d.legal_actions(), vec![Action::Pass]);
    d.apply(Action::Pass).unwrap();
    assert_eq!(d.prompt().kind, PromptKind::Idle);
}

#[test]
fn trap_hole_answers_a_big_enough_summon() {
    let mut d = duel(&[CELTIC]);
    set_card(&mut d, 1, 0, TRAP_HOLE);
    d.apply(Action::NormalSummon { hand_idx: 0, tributes: vec![] }).unwrap();
    assert!(matches!(d.prompt().kind, PromptKind::Window { cause: WindowCause::Summon(_) }));
    let summoned = CardRef::monster(0, d.players[0].monsters.iter().position(|m| m.is_some()).unwrap());
    d.apply(Action::Activate { source: CardRef::spell_trap(1, 0), targets: vec![summoned] }).unwrap();
    // Player 0 has nothing to chain: it resolves.
    assert_eq!(d.players[0].monster_count(), 0);
    assert_eq!(d.prompt(), Prompt { player: 0, kind: PromptKind::Idle });
}

/// As ygopro: the flip effect starts the chain, and the Flip Summon is
/// answered by chaining to it (Torrential Tribute is Chain Link 2).
#[test]
fn a_flip_effect_starts_the_chain_its_flip_summon_answers() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, MAN_EATER, Position::FaceDownDefense);
    place(&mut d, 1, 0, BEWD, Position::FaceUpAttack);
    d.set_full_chain(1, true);
    d.apply(Action::FlipSummon { zone: 0 }).unwrap();
    assert_eq!(d.prompt(), Prompt { player: 0, kind: PromptKind::ChooseTargets { source: CardRef::monster(0, 0) } });
    d.apply(Action::Activate { source: CardRef::monster(0, 0), targets: vec![CardRef::monster(1, 0)] }).unwrap();
    // Player 1 (full chain) answers the flip effect, and with it the summon.
    assert_eq!(d.prompt(), Prompt { player: 1, kind: PromptKind::Window { cause: WindowCause::Chain } });
    assert_eq!(d.answering_summon(), Some(CardRef::monster(0, 0)));
    d.apply(Action::Pass).unwrap();
    assert_eq!(d.players[1].monster_count(), 0);
    // The summon can't be answered once the chain is over. Full chain
    // still offers the "sent to the GY" window (Michizure would answer it).
    while let PromptKind::Window { cause } = d.prompt().kind {
        assert!(!matches!(cause, WindowCause::Summon(_)), "{cause:?}");
        d.apply(Action::Pass).unwrap();
    }
    assert_eq!(d.prompt().kind, PromptKind::Idle);
}

#[test]
fn armed_ninja_reveals_a_set_trap_and_leaves_it() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, ARMED_NINJA, Position::FaceDownDefense);
    set_card(&mut d, 1, 0, TRAP_HOLE);
    set_card(&mut d, 1, 1, RAIGEKI);
    d.apply(Action::FlipSummon { zone: 0 }).unwrap();
    let ninja = CardRef::monster(0, 0);
    let ev = d.apply(Action::Activate { source: ninja, targets: vec![CardRef::spell_trap(1, 0)] }).unwrap();
    assert!(ev.contains(&Event::Revealed { player: 1, card: TRAP_HOLE }));
    let st = d.players[1].spell_traps[0].as_ref().unwrap();
    assert!(!st.position.is_face_up());
    // A set Spell is destroyed (another flip, another target).
    d.players[0].monsters[0].as_mut().unwrap().position = Position::FaceDownDefense;
    d.players[0].monsters[0].as_mut().unwrap().position_changed_this_turn = false;
    d.apply(Action::FlipSummon { zone: 0 }).unwrap();
    d.apply(Action::Activate { source: ninja, targets: vec![CardRef::spell_trap(1, 1)] }).unwrap();
    assert!(d.players[1].spell_traps[1].is_none());
}

#[test]
fn swords_stop_attacks_for_three_of_the_opponents_turns() {
    let mut d = duel(&[SWORDS]);
    place(&mut d, 1, 0, BEWD, Position::FaceUpAttack);
    place(&mut d, 1, 1, MAN_EATER, Position::FaceDownDefense);
    activate(&mut d, SWORDS, vec![]);
    // Their set monster is flipped (and its flip effect goes off).
    assert!(d.players[1].monsters[1].as_ref().unwrap().position.is_face_up());
    let swords_up = |d: &Duel| d.players[0].spell_traps.iter().flatten().any(|s| s.card == SWORDS);
    for turn in [2, 4, 6] {
        play_until(&mut d, |d| d.turn == turn && d.phase == Phase::Battle && d.prompt().kind == PromptKind::Idle);
        assert!(swords_up(&d), "turn {turn}");
        assert!(!d.legal_actions().iter().any(|a| matches!(a, Action::Attack { .. })), "turn {turn}");
    }
    play_until(&mut d, |d| d.turn == 7);
    assert!(!swords_up(&d));
    assert!(d.players[0].graveyard.contains(&SWORDS));
}

#[test]
fn dragon_capture_jar_holds_dragons_in_defense() {
    let mut d = duel(&[]);
    set_card(&mut d, 0, 0, JAR);
    place(&mut d, 0, 0, CELTIC, Position::FaceUpAttack);
    place(&mut d, 1, 0, BEWD, Position::FaceUpAttack);
    d.apply(Action::Activate { source: CardRef::spell_trap(0, 0), targets: vec![] }).unwrap();
    // A Continuous Trap: it stays.
    assert!(d.players[0].spell_traps[0].as_ref().is_some_and(|s| s.position.is_face_up()));
    assert_eq!(d.players[1].monsters[0].as_ref().unwrap().position, Position::FaceUpDefense);
    assert!(d.players[0].monsters[0].as_ref().unwrap().position.is_attack());
    // On player 1's turn the dragon can't be switched back or attack.
    play_until(&mut d, |d| d.turn == 2 && d.phase == Phase::Main1);
    assert!(!d.legal_actions().contains(&Action::ChangePosition { zone: 0 }));
}

#[test]
fn polymerization_fusion_summons_from_hand_and_field() {
    let mut d = duel_with(&[POLY, GAIA_KNIGHT], &[GAIA_CHAMPION]);
    place(&mut d, 0, 0, CURSE_OF_DRAGON, Position::FaceUpAttack);
    let poly = CardRef::hand(0, 0);
    let fusion = vec![CardRef::extra(0, 0), CardRef::hand(0, 1), CardRef::monster(0, 0)];
    assert!(d.legal_actions().contains(&Action::Activate { source: poly, targets: fusion.clone() }));
    d.apply(Action::Activate { source: poly, targets: fusion }).unwrap();
    // Its player picks the battle position.
    assert!(matches!(d.prompt().kind, PromptKind::ChoosePosition { monster: GAIA_CHAMPION, .. }));
    let ev = d.apply(Action::ChoosePosition { defense: true }).unwrap();
    assert!(ev.iter().any(|e| matches!(e, Event::FusionSummon { card: GAIA_CHAMPION, .. })));
    assert!(d.players[0].monsters.iter().flatten().all(|m| m.position == Position::FaceUpDefense));
    assert!(d.players[0].extra.is_empty());
    assert!(d.players[0].monsters.iter().flatten().any(|m| m.card == GAIA_CHAMPION && m.proper));
    for c in [GAIA_KNIGHT, CURSE_OF_DRAGON, POLY] {
        assert!(d.players[0].graveyard.contains(&c), "{c}");
    }
}

#[test]
fn monster_reborn_brings_back_only_properly_summoned_fusions() {
    let mut d = duel_with(&[POLY, GAIA_KNIGHT, CURSE_OF_DRAGON, RAIGEKI, REBORN], &[GAIA_CHAMPION]);
    let reborn_targets = |d: &Duel| -> Vec<CardId> {
        d.legal_actions()
            .into_iter()
            .filter_map(|a| match a {
                Action::Activate { source, targets } if d.card_at(source) == Some(REBORN) => d.card_at(targets[0]),
                _ => None,
            })
            .collect()
    };
    // Sent to the GY without being summoned: not a target.
    d.players[1].graveyard.push(duel_core::pile::Card::from(GAIA_CHAMPION));
    assert!(!reborn_targets(&d).contains(&GAIA_CHAMPION));
    d.players[1].graveyard.clear();
    // Summoned properly, then destroyed: a target.
    let fusion = vec![CardRef::extra(0, 0), CardRef::hand(0, 1), CardRef::hand(0, 2)];
    d.apply(Action::Activate { source: CardRef::hand(0, 0), targets: fusion }).unwrap();
    d.apply(Action::ChoosePosition { defense: false }).unwrap();
    d.players[0].monsters.iter_mut().for_each(|m| *m = None);
    d.players[0].graveyard.push(duel_core::pile::Card::from(GAIA_CHAMPION));
    d.players[0].grave_proper.push(GAIA_CHAMPION);
    assert!(reborn_targets(&d).contains(&GAIA_CHAMPION));
    let gy = d.players[0].graveyard.iter().position(|&c| c == GAIA_CHAMPION).unwrap();
    let reborn = d.players[0].hand.iter().position(|&c| c == REBORN).unwrap();
    d.apply(Action::Activate { source: CardRef::hand(0, reborn), targets: vec![CardRef::grave(0, gy)] }).unwrap();
    // Monster Reborn leaves the position to the player.
    d.apply(Action::ChoosePosition { defense: false }).unwrap();
    assert!(d.players[0].monsters.iter().flatten().any(|m| m.card == GAIA_CHAMPION && m.proper));
    assert!(d.players[0].grave_proper.is_empty());
}

#[test]
fn a_fusion_monster_bounced_goes_back_to_the_extra_deck() {
    let mut d = duel_with(&[POLY, GAIA_KNIGHT, CURSE_OF_DRAGON], &[GAIA_CHAMPION]);
    let fusion = vec![CardRef::extra(0, 0), CardRef::hand(0, 1), CardRef::hand(0, 2)];
    d.apply(Action::Activate { source: CardRef::hand(0, 0), targets: fusion }).unwrap();
    d.apply(Action::ChoosePosition { defense: false }).unwrap();
    let zone = d.players[0].monsters.iter().position(|m| m.is_some()).unwrap();
    // Hane-Hane's flip effect, owned by player 1, bounces it.
    place(&mut d, 1, 0, 7089711, Position::FaceDownDefense);
    play_until(&mut d, |d| d.turn == 2 && d.phase == Phase::Main1);
    d.apply(Action::FlipSummon { zone: 0 }).unwrap();
    d.apply(Action::Activate { source: CardRef::monster(1, 0), targets: vec![CardRef::monster(0, zone)] }).unwrap();
    assert_eq!(d.players[0].extra, vec![GAIA_CHAMPION]);
    assert!(!d.players[0].hand.contains(&GAIA_CHAMPION));
    assert_eq!(d.card_at(CardRef::extra(0, 0)), Some(GAIA_CHAMPION));
    let _ = Location::Extra;
}

#[test]
fn ai_duels_with_every_card_finish() {
    let db = db();
    let ai = RuleAgent::load(concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/data/ai/basic.json")).unwrap();
    let extra = db.extra_deck_from(db.ids());
    // The scripted cards (the only ones with effects) and Normal Monsters.
    let mut pool: Vec<CardId> = db
        .ids()
        .into_iter()
        .filter(|&id| db.get(id).is_some_and(|c| !c.is_extra_deck() && (db.script(id).is_some() || (c.is_monster() && !c.needs_script() && c.level <= 4))))
        .collect();
    pool.sort_by_key(|&id| (db.script(id).is_none(), id));
    pool.truncate(120);
    let deck = |seed: u64| -> Vec<CardId> { (0..40).map(|i| pool[(seed as usize * 7 + i * 13) % pool.len()]).collect() };
    let (mut fusions, mut chains, mut reveals, mut activations) = (0, 0, 0, 0);
    for seed in 0..60 {
        let decks = [deck(seed), deck(seed + 1000)];
        let cfg = DuelConfig { seed, max_turns: Some(40), extra: [extra.clone(), extra.clone()], ..Default::default() };
        let (mut d, _) = Duel::new(db.clone(), decks, cfg).unwrap();
        let mut agents = [ai.clone(), ai.clone()];
        let mut steps = 0;
        while !d.is_over() {
            let legal = d.legal_actions();
            assert!(!legal.is_empty(), "seed {seed}: stuck at {:?}", d.prompt());
            let p = d.prompt().player;
            let a = agents[p].choose(&d, &legal);
            for e in d.apply(a).unwrap() {
                match e {
                    Event::FusionSummon { .. } => fusions += 1,
                    Event::ChainResolving { links } if links > 1 => chains += 1,
                    Event::Revealed { .. } => reveals += 1,
                    Event::Activate { .. } => activations += 1,
                    _ => {}
                }
            }
            steps += 1;
            assert!(steps < 20_000, "seed {seed}: no end");
        }
    }
    eprintln!("fusions {fusions}, chains {chains}, reveals {reveals}, activations {activations}");
    // These sets have little to chain with (Two-Pronged Attack, Dragon
    // Capture Jar): the AIs use their effects.
    assert!(activations > 100, "the AIs use their cards: {activations}");
}

#[test]
fn the_ai_fusion_summons_when_it_can() {
    let ai = RuleAgent::load(concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/data/ai/basic.json")).unwrap();
    let mut d = duel_with(&[POLY, GAIA_KNIGHT, CURSE_OF_DRAGON], &[GAIA_CHAMPION]);
    let mut agent = ai.clone();
    for _ in 0..5 {
        let legal = d.legal_actions();
        let a = agent.choose(&d, &legal);
        d.apply(a).unwrap();
        if d.players[0].monsters.iter().flatten().any(|m| m.card == GAIA_CHAMPION) {
            return;
        }
    }
    panic!("no Fusion Summon: {:?}", d.players[0]);
}
