//! The AI with sigils in the duel: the stats and battles they make, what
//! they protect, and its own sigils' effects (`core/src/ai/sigils.rs`).

use crate::common::*;
use duel_core::ai::{Decision, RuleAgent};
use duel_core::state::Position;
use duel_core::*;

const ATT: Position = Position::FaceUpAttack;
const DEF: Position = Position::FaceUpDefense;

const SILVER_FANG: CardId = 90357090; // Normal, 1200/800, Level 3
const CELTIC_GUARDIAN: CardId = 91152256; // Normal, 1400/1200, Level 4
const BEWD: CardId = 89631139; // Normal, 3000/2500
const JINZO: CardId = 77585513; // Effect, 2400/1500, Level 6
const SMASHING_GROUND: CardId = 97169186;
const SAKURETSU: CardId = 56120475;
const WORM_DRAKE: CardId = 73216412; // Reptile, 1400/1500
const SUMMONED_SKULL: CardId = 70781052; // 2500/1200
const SKULL_SERVANT: CardId = 32274490; // 300/200
const FLAME_SWORDSMAN: CardId = 45231177; // Fusion, 1800/1600
const MAGICIAN_OF_FAITH: CardId = 31560081; // FLIP
const SANGA: CardId = 25955164;
const KAZEJIN: CardId = 62340868;
const SUIJIN: CardId = 98434877;
const GATE_GUARDIAN: CardId = 25833572;

fn agent() -> RuleAgent {
    RuleAgent::load(concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/data/ai/2004.json")).unwrap()
}

fn decide(d: &Duel) -> (Action, Decision) {
    let mut t = Decision::default();
    let a = agent().decide(d, &d.legal_actions(), Some(&mut t));
    (a, t)
}

fn hand(d: &mut Duel, cards: &[CardId]) {
    d.players[0].hand = cards.to_vec().into();
}

/// Player 0's Battle Phase, with no cards in either hand.
fn battle(mine: &[&str], theirs: &[&str], ours: CardId, target: CardId, pos: Position) -> Duel {
    let mut d = sigil_duel(mine, theirs);
    hand(&mut d, &[]);
    d.players[1].hand = Vec::<CardId>::new().into();
    place(&mut d, 0, 0, ours, ATT);
    place(&mut d, 1, 0, target, pos);
    to_phase(&mut d, Phase::Battle);
    d
}

fn attacks(d: &Duel) -> bool {
    matches!(decide(d).0, Action::Attack { .. })
}

#[test]
fn it_summons_in_attack_what_its_sigil_makes_strong_enough() {
    // Silver Fang's 1200 loses to Celtic Guardian's 1400; not with 1000 more.
    let played = |mine: &[&str]| {
        let mut d = sigil_duel(mine, &[]);
        hand(&mut d, &[SILVER_FANG]);
        place(&mut d, 1, 0, CELTIC_GUARDIAN, ATT);
        decide(&d).0
    };
    assert!(matches!(played(&["commoners_crown"]), Action::NormalSummon { .. }), "{:?}", played(&["commoners_crown"]));
    assert!(!matches!(played(&[]), Action::NormalSummon { .. }), "{:?}", played(&[]));
}

#[test]
fn it_attacks_with_the_boosted_atk() {
    assert!(!attacks(&battle(&[], &[], SILVER_FANG, CELTIC_GUARDIAN, ATT)));
    assert!(attacks(&battle(&["commoners_crown"], &[], SILVER_FANG, CELTIC_GUARDIAN, ATT)));
    // And theirs, on theirs.
    assert!(!attacks(&battle(&[], &["commoners_crown"], CELTIC_GUARDIAN, SILVER_FANG, ATT)));
}

#[test]
fn it_does_not_attack_what_battle_cannot_destroy() {
    // Gaia Plate: +1500 DEF, and one in Defense Position isn't destroyed.
    assert!(attacks(&battle(&[], &[], BEWD, SILVER_FANG, DEF)));
    assert!(!attacks(&battle(&[], &["gaia_plate"], BEWD, SILVER_FANG, DEF)));
    // Giant Killer's Cradle: not destroyed, but the damage counts.
    assert!(attacks(&battle(&[], &["giant_killers_cradle"], BEWD, SILVER_FANG, ATT)));
}

#[test]
fn it_knows_jin_trio_takes_the_targets_atk() {
    assert!(!attacks(&battle(&[], &[], SANGA, BEWD, ATT)));
    assert!(attacks(&battle(&["jin_trio"], &[], SANGA, BEWD, ATT)));
}

#[test]
fn it_attacks_directly_past_a_wall_for_the_win() {
    let mut d = battle(&[], &["commoners_crown"], BEWD, SILVER_FANG, DEF);
    assert!(attacks(&d));
    let mut e = battle(&["reckless_spear"], &[], CELTIC_GUARDIAN, BEWD, ATT);
    for d in [&mut d, &mut e] {
        d.players[1].lp = 1000;
    }
    assert_eq!(decide(&e).0, Action::Attack { attacker: 0, target: AttackTarget::Direct });
}

#[test]
fn it_keeps_removal_from_what_effects_cannot_destroy() {
    // Smashing Ground on a Normal Monster of theirs, with and without
    // Commoner's Crown. Jinzo is an Effect Monster: no protection.
    let used = |theirs: &[&str], target: CardId| {
        let mut d = sigil_duel(&[], theirs);
        hand(&mut d, &[SMASHING_GROUND]);
        place(&mut d, 1, 0, target, ATT);
        matches!(decide(&d).0, Action::Activate { .. })
    };
    assert!(used(&[], BEWD));
    assert!(!used(&["commoners_crown"], BEWD));
    assert!(used(&["commoners_crown"], JINZO));
}

#[test]
fn it_holds_an_attack_trap_that_would_not_destroy() {
    let used = |theirs: &[&str]| {
        let mut d = sigil_duel(&[], theirs);
        hand(&mut d, &[]);
        d.players[1].hand = Vec::<CardId>::new().into();
        next_turn(&mut d, Phase::Main1);
        set_trap(&mut d, 0, 0, SAKURETSU);
        place(&mut d, 1, 0, BEWD, ATT);
        to_phase(&mut d, Phase::Battle);
        d.apply(Action::Attack { attacker: 0, target: AttackTarget::Direct }).unwrap();
        assert_eq!(d.prompt().player, 0);
        matches!(decide(&d).0, Action::Activate { .. })
    };
    assert!(used(&[]));
    assert!(!used(&["commoners_crown"]));
}

#[test]
fn it_summons_gate_guardian_with_jin_trio() {
    let mut d = sigil_duel(&["jin_trio"], &[]);
    hand(&mut d, &[]);
    for (z, id) in [SANGA, KAZEJIN, SUIJIN].into_iter().enumerate() {
        place(&mut d, 0, z, id, ATT);
    }
    d.players[0].deck = vec![SILVER_FANG, GATE_GUARDIAN, SILVER_FANG].into();
    let (a, t) = decide(&d);
    assert!(matches!(a, Action::Activate { source, .. } if source.loc == Location::Sigil), "{a:?} {t:?}");
    assert_eq!(t.path, "behaviour");
}

#[test]
fn it_returns_their_best_card_with_maelstrom() {
    let mut d = sigil_duel(&["maelstrom"], &[]);
    hand(&mut d, &[]);
    for z in 0..3 {
        place(&mut d, 0, z, SUIJIN, ATT);
    }
    place(&mut d, 1, 0, SILVER_FANG, ATT);
    place(&mut d, 1, 1, BEWD, ATT);
    let mut a = agent();
    let first = a.decide(&d, &d.legal_actions(), None);
    assert!(matches!(&first, Action::Activate { source, .. } if source.loc == Location::Sigil), "{first:?}");
    d.apply(first).unwrap();
    while d.prompt().kind != PromptKind::Idle {
        let next = if d.prompt().player == 0 { a.decide(&d, &d.legal_actions(), None) } else { Action::Pass };
        d.apply(next).unwrap();
    }
    assert_eq!(monster(&d, 1, 1), None, "Blue-Eyes went back");
    assert_eq!(monster(&d, 1, 0), Some(SILVER_FANG));
}

#[test]
fn trying_an_effect_leaves_the_duel_alone() {
    let mut d = sigil_duel(&["jin_trio", "maelstrom"], &[]);
    for (z, id) in [SANGA, KAZEJIN, SUIJIN].into_iter().enumerate() {
        place(&mut d, 0, z, id, ATT);
    }
    d.players[0].deck = vec![SILVER_FANG, GATE_GUARDIAN, SILVER_FANG].into();
    let before = (d.legal_actions(), monsters(&d, 0), d.players[0].deck.len());
    let first = decide(&d).0;
    assert_eq!(before, (d.legal_actions(), monsters(&d, 0), d.players[0].deck.len()));
    // The same choice every time.
    assert_eq!(first, decide(&d).0);
}

/// The AI's plays in its Main Phase 1, till it goes on to the next phase.
fn main_phase(d: &mut Duel) -> Vec<Action> {
    let mut a = agent();
    let mut done = Vec::new();
    while d.phase == Phase::Main1 && d.turn == 3 {
        let act = a.decide(d, &d.legal_actions(), None);
        d.apply(act.clone()).unwrap();
        if d.phase == Phase::Main1 {
            done.push(act);
        }
        assert!(done.len() < 100, "{done:?}");
    }
    done
}

fn uses_of_sigils(done: &[Action]) -> usize {
    done.iter().filter(|a| matches!(a, Action::Activate { source, .. } if source.loc == Location::Sigil)).count()
}

#[test]
fn it_copies_a_strong_monster_with_mimicry_only_to_attack() {
    let start = || {
        let mut d = sigil_duel(&["mimicry"], &[]);
        hand(&mut d, &[]);
        place(&mut d, 0, 0, WORM_DRAKE, ATT);
        d.players[1].graveyard = vec![SILVER_FANG, SUMMONED_SKULL].into();
        d
    };
    let mut d = start();
    assert_eq!(uses_of_sigils(&main_phase(&mut d)), 1);
    assert_eq!(stats(&d, 0, 0), (2500, 1200), "Summoned Skull, not Silver Fang");
    // With nothing better in the GYs it waits.
    let mut d = start();
    d.players[1].graveyard = vec![SILVER_FANG].into();
    assert_eq!(uses_of_sigils(&main_phase(&mut d)), 0);
}

#[test]
fn it_blesses_two_monsters_for_a_fusion_worth_it() {
    let blessed = |sigils: &[&str]| {
        let mut d = sigil_duel(sigils, &[]);
        hand(&mut d, &[]);
        place(&mut d, 0, 0, SKULL_SERVANT, ATT);
        place(&mut d, 0, 1, SKULL_SERVANT, ATT);
        d.players[0].extra = vec![FLAME_SWORDSMAN].into();
        main_phase(&mut d);
        monsters(&d, 0)
    };
    assert_eq!(blessed(&["tainted_goddess_blessing", "fusion_time"]), [FLAME_SWORDSMAN]);
    assert_eq!(blessed(&["tainted_goddess_blessing"]), [SKULL_SERVANT; 2]);
}

#[test]
fn it_turns_a_flip_monster_over_with_living_monolith() {
    let used = |id: CardId| {
        let mut d = sigil_duel(&["living_monolith"], &[]);
        hand(&mut d, &[]);
        place(&mut d, 0, 0, CELTIC_GUARDIAN, ATT);
        place(&mut d, 0, 1, id, DEF);
        let n = uses_of_sigils(&main_phase(&mut d));
        (n, d.players[0].monsters[0].as_ref().unwrap().position, d.players[0].monsters[1].as_ref().unwrap().position)
    };
    let (n, celtic, flip) = used(MAGICIAN_OF_FAITH);
    assert!(n >= 1);
    assert_eq!((celtic, flip), (ATT, Position::FaceDownDefense));
    assert_eq!(used(SILVER_FANG).0, 0);
}

/// The sigils `duel_core::ai::sigils::FUSES` names are those whose script
/// Fusion Summons.
#[test]
fn it_knows_every_sigil_that_fusion_summons() {
    let mut fuse = Vec::new();
    for dir in ["sigils", "fusions", "cursed"] {
        for f in std::fs::read_dir(format!("{}/scripts/rogue/{dir}", env!("CARGO_MANIFEST_DIR"))).unwrap() {
            let text = std::fs::read_to_string(f.unwrap().path()).unwrap().replace('\r', "");
            for s in format!("\n{text}").split("\nsigil ").skip(1) {
                if ["fusion_summon(", "fusion_summon_with(", "fusion_summon_banishing("].iter().any(|c| s.contains(c)) {
                    fuse.push(s.split([' ', '{']).next().unwrap().to_string());
                }
            }
        }
    }
    fuse.sort();
    assert_eq!(fuse, duel_core::ai::sigils::FUSES);
}
