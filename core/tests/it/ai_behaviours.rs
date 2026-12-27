//! The AI's card behaviours (`core/src/ai/cards`): which are loaded, and
//! what the ones after ygo-rogue-duelist do.

use crate::common::*;
use duel_core::ai::behaviour::Set;
use duel_core::ai::{Decision, cards};
use duel_core::*;

const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/..");

const SILVER_FANG: CardId = 90357090; // 1200/800
const BEWD: CardId = 89631139; // 3000/2500
const SAKURETSU: CardId = 56120475;
const WABOKU: CardId = 12607053;
const MST: CardId = 5318639;
const SMASHING_GROUND: CardId = 97169186;
const RAIGEKI_BREAK: CardId = 4178474;
const TRIBUTE_TO_THE_DOOMED: CardId = 79759861;
const SKULL_SERVANT: CardId = 32274490; // DARK
const BLS: CardId = 72989439;
const CHAOS_SORCERER: CardId = 9596126;
const LUMINOUS_SOLDIER: CardId = 57482479; // LIGHT
const JAR_OF_GREED: CardId = 83968380;

fn db() -> CardDb {
    CardDb::load(format!("{ROOT}/assets/data/cards/cards.db")).unwrap()
}

/// 2004.json with these sets of behaviours.
fn agent(sets: &[Set]) -> RuleAgent {
    let mut a = RuleAgent::load(format!("{ROOT}/assets/data/ai/2004.json")).unwrap();
    a.rules.behaviours = Some(sets.to_vec());
    a
}

fn both() -> RuleAgent {
    agent(&[Set::Classic2004, Set::RogueDuelist])
}

/// Player 0 in Main Phase 1 of turn 1 holding `hand`, both Decks Silver Fangs
/// but for `mine` and `theirs` on top.
fn duel(hand: &[CardId], mine: &[CardId], theirs: &[CardId]) -> Duel {
    let deck = |extra: &[CardId]| [extra, &vec![SILVER_FANG; 40 - extra.len()][..]].concat();
    let (mut d, _) = Duel::new(db(), [deck(mine), deck(theirs)], DuelConfig::default()).unwrap();
    d.players[0].hand = hand.to_vec().into();
    while d.phase != Phase::Main1 {
        d.apply(Action::NextPhase).unwrap();
    }
    d
}

fn decide(a: &mut RuleAgent, d: &Duel) -> (Action, Decision) {
    let mut t = Decision::default();
    let action = a.decide(d, &d.legal_actions(), Some(&mut t));
    (action, t)
}

fn loaded(a: &RuleAgent) -> Vec<CardId> {
    a.kit().names().map(|(id, _)| id).collect()
}

#[test]
fn every_behaviour_is_for_real_cards_and_no_card_has_two() {
    let db = db();
    let mut seen = std::collections::HashSet::new();
    for b in cards::all() {
        for id in b.cards {
            assert!(db.get(*id).is_some(), "{}: no card {id}", b.name);
            assert!(seen.insert(*id), "{id} ({}) has two behaviours", b.name);
        }
    }
}

#[test]
fn only_the_decks_own_behaviours_are_loaded() {
    let d = duel(&[SILVER_FANG], &[WABOKU, MST], &[SAKURETSU]);
    let mut a = both();
    decide(&mut a, &d);
    // Not Sakuretsu Armor: that is in the opponent's Deck.
    assert_eq!(loaded(&a), [MST, WABOKU]);

    // Without the set, not Waboku either.
    let mut a = agent(&[Set::Classic2004]);
    decide(&mut a, &d);
    assert_eq!(loaded(&a), [MST]);
}

#[test]
fn a_card_from_elsewhere_loads_when_it_can_be_activated() {
    let mut d = duel(&[SMASHING_GROUND], &[], &[]);
    place(&mut d, 1, 0, BEWD, Position::FaceUpAttack);
    let mut a = both();
    let (action, t) = decide(&mut a, &d);
    assert_eq!(loaded(&a), [SMASHING_GROUND]);
    assert!(matches!(action, Action::Activate { .. }), "{action:?}");
    assert_eq!(t.path, "behaviour");
    assert_eq!(t.opinions.len(), 1);
}

#[test]
fn a_new_duel_loads_afresh() {
    let mut a = both();
    decide(&mut a, &duel(&[SILVER_FANG], &[WABOKU], &[]));
    decide(&mut a, &duel(&[SILVER_FANG], &[SAKURETSU], &[]));
    assert_eq!(loaded(&a), [SAKURETSU]);
}

#[test]
fn the_rules_cannot_play_a_card_its_behaviour_holds() {
    // Tribute to the Doomed for a Silver Fang: not worth two cards.
    let mut d = duel(&[TRIBUTE_TO_THE_DOOMED, SILVER_FANG], &[], &[]);
    place(&mut d, 1, 0, SILVER_FANG, Position::FaceUpAttack);
    let (action, t) = decide(&mut both(), &d);
    assert!(!matches!(action, Action::Activate { .. }), "{action:?}");
    assert_eq!(t.opinions[0].score, None);

    // For a Blue-Eyes it is: theirs, not ours, for our cheapest card.
    let mut d = duel(&[TRIBUTE_TO_THE_DOOMED, SILVER_FANG, BEWD], &[], &[]);
    place(&mut d, 0, 0, BEWD, Position::FaceUpDefense);
    place(&mut d, 1, 0, BEWD, Position::FaceUpAttack);
    let (action, _) = decide(&mut both(), &d);
    let Action::Activate { targets, .. } = action else { panic!("{action:?}") };
    assert_eq!(targets.iter().map(|r| (r.player, d.card_at(*r))).collect::<Vec<_>>(), [(0, Some(SILVER_FANG)), (1, Some(BEWD))]);
}

/// What player 0 does, all through the opponent's turn 2, with `trap` Set and
/// `attacker` on the other side attacking its Silver Fang.
fn answers(trap: CardId, attacker: CardId, defender: CardId) -> Vec<(Phase, Decision)> {
    let mut d = duel(&[SILVER_FANG], &[trap], &[]);
    place(&mut d, 0, 0, defender, Position::FaceUpAttack);
    place(&mut d, 1, 0, attacker, Position::FaceUpAttack);
    set_trap(&mut d, 0, 0, trap);
    let mut a = both();
    let mut out = Vec::new();
    let mut attacked = false;
    while !d.is_over() && d.turn < 3 {
        let legal = d.legal_actions();
        let me = d.prompt().player == 0;
        let act = if me && d.turn == 2 {
            let (act, t) = decide(&mut a, &d);
            if matches!(act, Action::Activate { .. }) {
                out.push((d.phase, t));
            }
            act
        } else if let Some(at) = legal.iter().find(|l| !attacked && !me && matches!(l, Action::Attack { .. })) {
            attacked = true;
            at.clone()
        } else {
            [Action::Pass, Action::NextPhase, Action::EndTurn].into_iter().find(|l| legal.contains(l)).unwrap_or_else(|| legal[0].clone())
        };
        d.apply(act).unwrap();
    }
    out
}

#[test]
fn waboku_waits_for_an_attack_that_hurts() {
    let used = answers(WABOKU, BEWD, SILVER_FANG);
    assert_eq!(used.len(), 1);
    assert_eq!(used[0].0, Phase::Battle);
    // Theirs loses the battle: nothing to answer.
    assert!(answers(WABOKU, SILVER_FANG, BEWD).is_empty());
}

#[test]
fn sakuretsu_armor_destroys_the_attacker() {
    let used = answers(SAKURETSU, BEWD, SILVER_FANG);
    assert_eq!(used.len(), 1);
    assert!(used[0].1.note.as_deref().unwrap().contains("Blue-Eyes"), "{:?}", used[0].1.note);
}

/// Its discard is listed with its target.
#[test]
fn raigeki_break_destroys_the_attacker() {
    let used = answers(RAIGEKI_BREAK, BEWD, SILVER_FANG);
    assert_eq!(used.len(), 1);
    assert!(used[0].1.note.as_deref().unwrap().contains("Blue-Eyes"), "{:?}", used[0].1.note);
}

#[test]
fn jar_of_greed_waits_for_their_end_phase() {
    let used = answers(JAR_OF_GREED, BEWD, SILVER_FANG);
    assert_eq!(used.iter().map(|u| u.0).collect::<Vec<_>>(), [Phase::End]);
}

/// With nothing of theirs to banish, the behaviour for the effect must not
/// keep the monster in the hand.
#[test]
fn chaos_monsters_are_summoned_from_the_hand() {
    for id in [BLS, CHAOS_SORCERER] {
        let mut d = duel(&[id], &[], &[]);
        d.players[0].graveyard = vec![LUMINOUS_SOLDIER, SKULL_SERVANT].into();
        let (action, _) = decide(&mut both(), &d);
        assert!(matches!(&action, Action::Activate { source, .. } if source.loc == Location::Hand), "{id}: {action:?}");
    }
}
