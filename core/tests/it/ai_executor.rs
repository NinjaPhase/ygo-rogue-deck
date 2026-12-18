//! The AI files' executors (`assets/data/ai/basic.json`: WindBot's DefaultExecutor;
//! `assets/data/ai/2004.json`: Classic2004SmartExecutor) and `_extends`.

use duel_core::engine::{PromptKind, WindowCause};
use duel_core::state::FieldCard;
use duel_core::*;

const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/..");

const SILVER_FANG: CardId = 90357090; // 1200/800
const CELTIC: CardId = 91152256; // 1400/1200
const BEWD: CardId = 89631139; // 3000/2500
const WITCH: CardId = 78010363; // 1100/1200
const JINZO: CardId = 77585513; // 2400/1500, Level 6
const MIRROR_FORCE: CardId = 44095762;
const SOLEMN: CardId = 41420027;
const RAIGEKI: CardId = 12580477;
const TORRENTIAL: CardId = 53582587;
const HANNIBAL: CardId = 5640330; // Hannibal Necromancer: a Spell Counter when Normal Summoned

fn agent(file: &str) -> RuleAgent {
    RuleAgent::load(format!("{ROOT}/assets/data/ai/{file}")).unwrap()
}

fn db() -> CardDb {
    CardDb::load(format!("{ROOT}/assets/data/cards/cards.db")).unwrap()
}

/// Player 0 in Main Phase 1 of turn 1 holding `hand`.
fn duel(hand: &[CardId]) -> Duel {
    let (mut d, _) = Duel::new(db(), [vec![SILVER_FANG; 40], vec![SILVER_FANG; 40]], DuelConfig::default()).unwrap();
    d.players[0].hand = hand.to_vec();
    while d.phase != Phase::Main1 {
        d.apply(Action::NextPhase).unwrap();
    }
    d
}

fn place(d: &mut Duel, p: PlayerId, zone: usize, id: CardId, pos: Position) {
    d.players[p].monsters[zone] = Some(FieldCard::new(id, pos, 0));
}

fn set_trap(d: &mut Duel, p: PlayerId, zone: usize, id: CardId) {
    d.players[p].spell_traps[zone] = Some(FieldCard::new(id, Position::FaceDownDefense, 0));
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

/// Player 1 attacks with the monster in zone 0; player 0 has Mirror Force
/// set. What does 2004.json answer?
fn mirror_force_answer(attackers: &[CardId]) -> (Duel, Action) {
    let mut d = duel(&[]);
    set_trap(&mut d, 0, 0, MIRROR_FORCE);
    for (z, &id) in attackers.iter().enumerate() {
        place(&mut d, 1, z, id, Position::FaceUpAttack);
    }
    place(&mut d, 0, 0, CELTIC, Position::FaceUpAttack);
    to_opponent(&mut d, Phase::Battle);
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Monster(0) }).unwrap();
    assert!(matches!(d.prompt().kind, PromptKind::Window { cause: WindowCause::Attack { .. } }), "{:?}", d.prompt());
    assert_eq!(d.prompt().player, 0);
    let legal = d.legal_actions();
    let a = agent("2004.json").choose(&d, &legal);
    (d, a)
}

#[test]
fn mirror_force_waits_for_a_worthwhile_attack() {
    // One 1200 attacker: hold it (and basic's respond rule doesn't fire it
    // either: the card belongs to its handler).
    let (_, a) = mirror_force_answer(&[SILVER_FANG]);
    assert_eq!(a, Action::Pass);
    // Two attackers: fire.
    let (d, a) = mirror_force_answer(&[SILVER_FANG, CELTIC]);
    assert!(activates(&a, MIRROR_FORCE, &d), "{a:?}");
    // One 3000 attacker: fire.
    let (d, a) = mirror_force_answer(&[BEWD]);
    assert!(activates(&a, MIRROR_FORCE, &d), "{a:?}");
}

/// Player 1 Normal Summons Silver Fang into player 0's set Solemn Judgment.
fn solemn_answer(lp: i32) -> (Duel, Action) {
    let mut d = duel(&[]);
    set_trap(&mut d, 0, 0, SOLEMN);
    d.players[0].lp = lp;
    to_opponent(&mut d, Phase::Main1);
    let idx = d.players[1].hand.iter().position(|&c| c == SILVER_FANG).unwrap();
    d.apply(Action::NormalSummon { hand_idx: idx, tributes: vec![] }).unwrap();
    assert_eq!(d.prompt().player, 0, "{:?}", d.prompt());
    let legal = d.legal_actions();
    let a = agent("2004.json").choose(&d, &legal);
    (d, a)
}

#[test]
fn solemn_judgment_spends_lp_only_when_healthy() {
    let (d, a) = solemn_answer(8000);
    assert!(activates(&a, SOLEMN, &d), "{a:?}");
    let (_, a) = solemn_answer(3000);
    assert_eq!(a, Action::Pass);
}

/// A summon whose trigger starts a chain is answered in the chain's window
/// (ygopro: Torrential Tribute is Chain Link 2): the AI still uses it.
#[test]
fn torrential_tribute_answers_a_summon_trigger_chain() {
    let mut d = duel(&[]);
    set_trap(&mut d, 0, 0, TORRENTIAL);
    to_opponent(&mut d, Phase::Main1);
    place(&mut d, 1, 1, BEWD, Position::FaceUpAttack);
    place(&mut d, 1, 2, CELTIC, Position::FaceUpAttack);
    d.players[1].hand.push(HANNIBAL);
    let idx = d.players[1].hand.len() - 1;
    d.apply(Action::NormalSummon { hand_idx: idx, tributes: vec![] }).unwrap();
    assert_eq!(d.prompt().player, 0, "{:?}", d.prompt());
    assert_eq!(d.prompt().kind, PromptKind::Window { cause: WindowCause::Chain });
    assert_eq!(d.chain().len(), 1);
    let legal = d.legal_actions();
    let a = agent("2004.json").choose(&d, &legal);
    assert!(activates(&a, TORRENTIAL, &d), "{a:?}");
}

#[test]
fn witch_is_set_when_outclassed_and_summoned_otherwise() {
    let mut d = duel(&[WITCH]);
    place(&mut d, 1, 0, CELTIC, Position::FaceUpAttack);
    let a = agent("2004.json").choose(&d, &d.legal_actions());
    assert!(matches!(a, Action::SetMonster { .. }), "{a:?}");

    let d = duel(&[WITCH]);
    let a = agent("2004.json").choose(&d, &d.legal_actions());
    assert!(matches!(a, Action::NormalSummon { .. }), "{a:?}");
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

const WABOKU: CardId = 12607053;
const GEMINI_ELF: CardId = 69140098; // 1900/900
const AXE_OF_DESPAIR: CardId = 40619825; // +1000 ATK

/// Player 1's monster in zone 0 attacks player 0's Celtic Guardian (in
/// `pos`); player 0 has Waboku set. What does 2004.json answer?
fn waboku_answer(attacker: CardId, pos: Position) -> (Duel, Action) {
    let mut d = duel(&[]);
    set_trap(&mut d, 0, 0, WABOKU);
    place(&mut d, 1, 0, attacker, Position::FaceUpAttack);
    place(&mut d, 0, 0, CELTIC, pos);
    to_opponent(&mut d, Phase::Battle);
    // Waboku could answer the Battle Phase starting: pass that window.
    while d.prompt().player == 0 {
        d.apply(Action::Pass).unwrap();
    }
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Monster(0) }).unwrap();
    assert!(matches!(d.prompt().kind, PromptKind::Window { cause: WindowCause::Attack { .. } }), "{:?}", d.prompt());
    let legal = d.legal_actions();
    let a = agent("2004.json").choose(&d, &legal);
    (d, a)
}

#[test]
fn waboku_only_answers_an_attack_that_would_hurt() {
    // 3000 into our 1400 in Attack Position: 1600 damage. Waboku.
    let (d, a) = waboku_answer(BEWD, Position::FaceUpAttack);
    assert!(activates(&a, WABOKU, &d), "{a:?}");
    // 1200 into our 1400: no damage to us. Hold it.
    let (_, a) = waboku_answer(SILVER_FANG, Position::FaceUpAttack);
    assert_eq!(a, Action::Pass);
    // 3000 into our Defense Position monster: destroyed, but no damage.
    let (mut d, a) = waboku_answer(BEWD, Position::FaceUpDefense);
    assert_eq!(a, Action::Pass);
    // And the attack goes on as usual.
    d.apply(a).unwrap();
    let mut guard = 0;
    while d.players[0].monsters[0].is_some() && guard < 20 {
        let legal = d.legal_actions();
        let a = [Action::Pass, Action::NextPhase].into_iter().find(|a| legal.contains(a)).unwrap();
        d.apply(a).unwrap();
        guard += 1;
    }
    assert!(d.players[0].monsters[0].is_none());
    assert_eq!(d.players[0].lp, 8000);
}

#[test]
fn a_weaker_monster_is_set_against_a_face_up_attacker() {
    // We already have a face-up monster (WindBot alone would summon), but
    // their Gemini Elf runs over Celtic Guardian: Set it.
    let mut d = duel(&[CELTIC]);
    place(&mut d, 0, 0, SILVER_FANG, Position::FaceUpAttack);
    place(&mut d, 1, 0, GEMINI_ELF, Position::FaceUpAttack);
    let a = agent("2004.json").choose(&d, &d.legal_actions());
    assert!(matches!(a, Action::SetMonster { .. }), "{a:?}");

    // An Axe of Despair in hand lifts it to 2400: summon it to attack.
    let mut d = duel(&[CELTIC, AXE_OF_DESPAIR]);
    place(&mut d, 1, 0, GEMINI_ELF, Position::FaceUpAttack);
    let a = agent("2004.json").choose(&d, &d.legal_actions());
    assert!(matches!(a, Action::NormalSummon { hand_idx: 0, .. }), "{a:?}");

    // Our Blue-Eyes can destroy their Gemini Elf: summon it.
    let mut d = duel(&[CELTIC]);
    place(&mut d, 0, 0, BEWD, Position::FaceUpAttack);
    place(&mut d, 1, 0, GEMINI_ELF, Position::FaceUpAttack);
    let a = agent("2004.json").choose(&d, &d.legal_actions());
    assert!(matches!(a, Action::NormalSummon { .. }), "{a:?}");
}

const BLAST_SPHERE: CardId = 26302522; // 1400/1400: works only when attacked face-down

#[test]
fn blast_sphere_is_set_and_never_flip_summoned() {
    // Nothing on their side to fear: a plain 1400 would be summoned, but
    // Blast Sphere face-up is just a 1400. Set it.
    for file in ["basic.json", "2004.json"] {
        let d = duel(&[BLAST_SPHERE]);
        let a = agent(file).choose(&d, &d.legal_actions());
        assert!(matches!(a, Action::SetMonster { .. }), "{file}: {a:?}");
    }
    // Set from an earlier turn, against a weaker monster: leave it face-down.
    for file in ["basic.json", "2004.json"] {
        let mut d = duel(&[]);
        place(&mut d, 0, 0, BLAST_SPHERE, Position::FaceDownDefense);
        place(&mut d, 1, 0, SILVER_FANG, Position::FaceUpAttack);
        let legal = d.legal_actions();
        assert!(legal.contains(&Action::FlipSummon { zone: 0 }), "{legal:?}");
        let a = agent(file).choose(&d, &legal);
        assert_ne!(a, Action::FlipSummon { zone: 0 }, "{file}");
    }
}

const SHRINK: CardId = 55713623;

/// Player 1's Blue-Eyes attacks player 0's Celtic Guardian into a set
/// Shrink: the AI may halve the attacker, never its own monster (the
/// respond rule's lowest-ATK pick used to take Celtic Guardian).
#[test]
fn a_harmful_effect_is_never_aimed_at_our_own_monster() {
    for file in ["basic.json", "2004.json"] {
        let mut d = duel(&[]);
        set_trap(&mut d, 0, 0, SHRINK);
        place(&mut d, 1, 0, BEWD, Position::FaceUpAttack);
        place(&mut d, 0, 0, CELTIC, Position::FaceUpAttack);
        to_opponent(&mut d, Phase::Battle);
        // Shrink opens windows of its own on the way: pass them.
        while d.prompt().player == 0 {
            d.apply(Action::Pass).unwrap();
        }
        d.apply(Action::Attack { attacker: 0, target: AttackTarget::Monster(0) }).unwrap();
        assert_eq!(d.prompt().player, 0);
        let legal = d.legal_actions();
        assert!(legal.iter().any(|a| matches!(a, Action::Activate { targets, .. } if targets.iter().any(|t| t.player == 0))));
        let a = agent(file).choose(&d, &legal);
        if let Action::Activate { targets, .. } = &a {
            assert!(targets.iter().all(|t| t.player == 1), "{file}: {a:?}");
        }
    }
}

const DUST_TORNADO: CardId = 60082869;
const MST: CardId = 5318639;
const REMEDY: CardId = 11868825; // Goblin's Secret Remedy: gain 600 LP

/// Player 1 activates Goblin's Secret Remedy into player 0's set Dust
/// Tornado or Mystical Space Typhoon: destroying it doesn't stop the LP
/// gain, so the AI keeps its card (it was spending it here).
#[test]
fn spell_removal_is_not_wasted_on_a_card_that_leaves_anyway() {
    for removal in [DUST_TORNADO, MST] {
        for file in ["basic.json", "2004.json"] {
            let mut d = duel(&[]);
            set_trap(&mut d, 0, 0, removal);
            to_opponent(&mut d, Phase::Main1);
            d.players[1].hand.push(REMEDY);
            let idx = d.players[1].hand.len() - 1;
            d.apply(Action::Activate { source: CardRef::hand(1, idx), targets: vec![] }).unwrap();
            assert_eq!(d.prompt().player, 0, "{:?}", d.prompt());
            let remedy = (0..d.players[1].spell_traps.len())
                .map(|z| CardRef::spell_trap(1, z))
                .find(|&r| d.card_at(r) == Some(REMEDY))
                .expect("on the field while it resolves");
            assert!(d.leaves_after_resolving(remedy));
            let legal = d.legal_actions();
            assert!(legal.iter().any(|a| matches!(a, Action::Activate { targets, .. } if targets.contains(&remedy))));
            let a = agent(file).choose(&d, &legal);
            if let Action::Activate { targets, .. } = &a {
                assert!(!targets.contains(&remedy), "{file}: {a:?}");
            }
        }
    }
}

/// An Equip Spell stays once it resolves: still worth destroying.
#[test]
fn an_equip_being_activated_does_not_leave_after_resolving() {
    let mut d = duel(&[]);
    set_trap(&mut d, 0, 0, DUST_TORNADO);
    place(&mut d, 1, 0, CELTIC, Position::FaceUpAttack);
    to_opponent(&mut d, Phase::Main1);
    d.players[1].hand.push(AXE_OF_DESPAIR);
    let idx = d.players[1].hand.len() - 1;
    d.apply(Action::Activate { source: CardRef::hand(1, idx), targets: vec![CardRef::monster(1, 0)] }).unwrap();
    let axe = (0..d.players[1].spell_traps.len())
        .map(|z| CardRef::spell_trap(1, z))
        .find(|&r| d.card_at(r) == Some(AXE_OF_DESPAIR))
        .expect("on the field while it resolves");
    assert!(!d.leaves_after_resolving(axe));
}
