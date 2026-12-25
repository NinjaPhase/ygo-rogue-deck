//! The AI files' executors (`assets/data/ai/basic.json`: WindBot's DefaultExecutor;
//! `assets/data/ai/2004.json`: Classic2004SmartExecutor) and `_extends`.

use crate::common::*;
use duel_core::*;

const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/..");

const SILVER_FANG: CardId = 90357090; // 1200/800
const CELTIC: CardId = 91152256; // 1400/1200
const BEWD: CardId = 89631139; // 3000/2500
const WITCH: CardId = 78010363; // 1100/1200
const JINZO: CardId = 77585513; // 2400/1500, Level 6
const MIRROR_FORCE: CardId = 44095762;
const RAIGEKI: CardId = 12580477;

fn agent(file: &str) -> RuleAgent {
    RuleAgent::load(format!("{ROOT}/assets/data/ai/{file}")).unwrap()
}

fn db() -> CardDb {
    CardDb::load(format!("{ROOT}/assets/data/cards/cards.db")).unwrap()
}

/// Player 0 in Main Phase 1 of turn 1 holding `hand`.
fn duel(hand: &[CardId]) -> Duel {
    let (mut d, _) = Duel::new(db(), [vec![SILVER_FANG; 40], vec![SILVER_FANG; 40]], DuelConfig::default()).unwrap();
    d.players[0].hand = hand.to_vec().into();
    while d.phase != Phase::Main1 {
        d.apply(Action::NextPhase).unwrap();
    }
    d
}

/// Pass turn 1 (player 0's) and go to player 1's `phase`.
fn to_opponent(d: &mut Duel, phase: Phase) {
    while !(d.turn == 2 && d.phase == phase) {
        let legal = d.legal_actions();
        let a = [Action::Pass, Action::NextPhase, Action::EndTurn].into_iter().find(|a| legal.contains(a)).unwrap();
        d.apply(a).unwrap();
    }
}

fn activates(a: &Action, id: CardId, d: &Duel) -> bool {
    matches!(a, Action::Activate { source, .. } if d.card_at(*source) == Some(id))
}

#[test]
fn extends_merges_rules_tables_and_executor() {
    let basic = agent("basic.json");
    let a = agent("2004.json");
    assert_eq!(basic.rules.executor, Some(ExecutorKind::Windbot));
    assert_eq!(a.rules.executor, Some(ExecutorKind::Classic2004));
    // 2004.json has no rules of its own: basic's follow.
    assert_eq!(a.rules.rules.len(), basic.rules.rules.len());
    // Its tables, and basic's thresholds underneath.
    assert_eq!(a.rules.tables.priority.get(&MIRROR_FORCE), Some(&5000));
    assert_eq!(a.rules.tables.n("solemn_lp", 0), 4000);
    assert!(a.rules.tables.thresholds.contains_key("face_down_power"));
    // The merged JSON loads on its own, the same.
    let again = RuleAgent::from_json_str(&a.resolved_json()).unwrap();
    assert_eq!(again.rules.tables, a.rules.tables);
}

#[test]
fn extends_needs_a_folder_and_rejects_cycles() {
    assert!(RuleAgent::from_json_str(r#"{"_extends":"basic.json","rules":[]}"#).is_err());
    let dir = std::env::temp_dir().join(format!("ai_cycle_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("a.json"), r#"{"_extends":"b.json","rules":[]}"#).unwrap();
    std::fs::write(dir.join("b.json"), r#"{"_extends":"a.json","rules":[]}"#).unwrap();
    let err = RuleAgent::load(dir.join("a.json")).unwrap_err().to_string();
    assert!(err.contains("cycle"), "{err}");
    let ok = RuleAgent::from_json_str_in(r#"{"_extends":"basic.json","rules":[]}"#, format!("{ROOT}/assets/data/ai")).unwrap();
    assert_eq!(ok.rules.executor, Some(ExecutorKind::Windbot));
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn witch_is_set_when_outclassed_and_summoned_otherwise() {
    let mut d = duel(&[WITCH]);
    place(&mut d, 1, 0, CELTIC, Position::FaceUpAttack);
    let a = agent("2004.json").choose(&d, &d.legal_actions());
    assert!(matches!(a, Action::SetMonster { .. }), "{a:?}");

    // Something she beats.
    let mut d = duel(&[WITCH]);
    place(&mut d, 1, 0, WITCH, Position::FaceUpAttack);
    d.players[1].monsters[0].as_mut().unwrap().base_stats = Some([1000, 1000]);
    let a = agent("2004.json").choose(&d, &d.legal_actions());
    assert!(matches!(a, Action::NormalSummon { .. }), "{a:?}");
    // Against an empty field she defends better (1100/1200).
    let d = duel(&[WITCH]);
    let a = agent("2004.json").choose(&d, &d.legal_actions());
    assert!(matches!(a, Action::SetMonster { .. }), "{a:?}");
}

#[test]
fn tribute_summons_spend_the_cheapest_monster() {
    let mut d = duel(&[JINZO]);
    place(&mut d, 0, 0, CELTIC, Position::FaceUpAttack);
    place(&mut d, 0, 1, SILVER_FANG, Position::FaceUpAttack);
    let a = agent("2004.json").choose(&d, &d.legal_actions());
    assert_eq!(a, Action::NormalSummon { hand_idx: 0, tributes: vec![1] });
}

#[test]
fn raigeki_waits_for_a_reason() {
    // One weaker monster against our Blue-Eyes: hold Raigeki.
    let mut d = duel(&[RAIGEKI]);
    place(&mut d, 0, 0, BEWD, Position::FaceUpAttack);
    place(&mut d, 1, 0, SILVER_FANG, Position::FaceUpAttack);
    let a = agent("2004.json").choose(&d, &d.legal_actions());
    assert!(!activates(&a, RAIGEKI, &d), "{a:?}");
    // Two monsters: clear them.
    place(&mut d, 1, 1, CELTIC, Position::FaceUpAttack);
    let a = agent("2004.json").choose(&d, &d.legal_actions());
    assert!(activates(&a, RAIGEKI, &d), "{a:?}");
}

#[test]
fn windbot_attacks_what_it_beats_and_goes_direct_when_empty() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, CELTIC, Position::FaceUpAttack);
    place(&mut d, 1, 0, SILVER_FANG, Position::FaceUpAttack);
    place(&mut d, 1, 1, BEWD, Position::FaceUpAttack);
    // Turn 1 has no Battle Phase: give player 0 a turn 3.
    to_opponent(&mut d, Phase::End);
    while !(d.turn == 3 && d.phase == Phase::Battle) {
        let legal = d.legal_actions();
        let a = [Action::Pass, Action::NextPhase, Action::EndTurn].into_iter().find(|a| legal.contains(a)).unwrap();
        d.apply(a).unwrap();
    }
    let a = agent("basic.json").choose(&d, &d.legal_actions());
    assert_eq!(a, Action::Attack { attacker: 0, target: AttackTarget::Monster(0) });
}

const TYPHOON: CardId = 5318639;
const DRAINING_SHIELD: CardId = 43250041;
const MESSENGER_OF_PEACE: CardId = 44656491;
const MAN_EATER_BUG: CardId = 54652250;

/// Typhoon on player 0's own card is legal, but neither AI file makes it.
fn keeps_typhoon(d: &Duel) {
    let own = |a: &Action| activates(a, TYPHOON, d) && matches!(a, Action::Activate { targets, .. } if targets.iter().all(|r| r.player == 0));
    let legal = d.legal_actions();
    assert!(legal.iter().any(own), "{legal:?}");
    for file in ["basic.json", "2004.json"] {
        let a = agent(file).choose(d, &legal);
        assert!(!own(&a), "{file}: {a:?}");
    }
}

#[test]
fn typhoon_is_not_wasted_on_our_own_card() {
    // Our Messenger of Peace is the only target (a Deck Duel, 2026-12-24).
    let mut d = duel(&[TYPHOON]);
    up(&mut d, 0, 2, MESSENGER_OF_PEACE);
    // (More monsters on their side: basic.json's first rules look at that.)
    place(&mut d, 1, 0, SILVER_FANG, Position::FaceUpAttack);
    keeps_typhoon(&d);
    // With one of theirs there too, that is the one it goes for.
    set_trap(&mut d, 1, 0, DRAINING_SHIELD);
    keeps_typhoon(&d);
    for file in ["basic.json", "2004.json"] {
        let a = agent(file).choose(&d, &d.legal_actions());
        let Action::Activate { targets, .. } = &a else { panic!("{file}: {a:?}") };
        assert_eq!(targets[..], [CardRef::new(1, Location::SpellTrap, 0)], "{file}");
    }
}

#[test]
fn typhoon_is_not_chained_at_our_own_set_card() {
    let mut d = duel(&[]);
    set_trap(&mut d, 0, 1, TYPHOON);
    set_trap(&mut d, 0, 2, DRAINING_SHIELD);
    to_opponent(&mut d, Phase::Main1);
    // Pot of Greed is gone once it resolves: nothing of theirs to hit.
    d.players[1].hand = vec![55144522].into();
    let pot = d.legal_actions().into_iter().find(|a| activates(a, 55144522, &d)).unwrap();
    d.apply(pot).unwrap();
    assert_eq!(d.prompt().player, 0);
    keeps_typhoon(&d);
}

#[test]
fn a_flip_effect_that_must_target_aims_at_their_monster() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, MAN_EATER_BUG, Position::FaceDownDefense);
    place(&mut d, 0, 1, BEWD, Position::FaceUpAttack);
    place(&mut d, 1, 0, CELTIC, Position::FaceUpAttack);
    d.apply(Action::FlipSummon { zone: 0 }).unwrap();
    for file in ["basic.json", "2004.json"] {
        let a = agent(file).choose(&d, &d.legal_actions());
        let Action::Activate { targets, .. } = &a else { panic!("{file}: {a:?}") };
        assert_eq!(targets[..], [CardRef::monster(1, 0)], "{file}");
    }
}
