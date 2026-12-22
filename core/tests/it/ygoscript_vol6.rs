//! OCG Vol.6 as YGOScript: `core/scripts/series1/vol6/vol6.ygo`. Beyond Vol.5:
//! `when(sent_to_graveyard(this, from = field))` with `limit:
//! once_per_turn` and `cannot_activate`, `boost(attribute == ...)` and
//! `boost(this, ..., per = ...)`, `pay_lp`, and the Counter Traps:
//! `when(would_be_summoned(...))` with `negate_summon` (a summon's own
//! window, before it succeeds), `when(card_activated(...))` with
//! `negate_activation`, and Spell Speed 3 (only a Counter Trap answers
//! one).

use crate::common::*;
use duel_core::engine::{PromptKind, WindowCause};
use duel_core::state::FieldCard;
use duel_core::*;


const SANGAN: CardId = 26202165;
const WITCH_OF_THE_BLACK_FOREST: CardId = 78010363;
const HOSHININGEN: CardId = 67629977;
const STAR_BOY: CardId = 8201910;
const SHADOW_GHOUL: CardId = 30778711;
const MUKA_MUKA: CardId = 46657337;
const CANNON_SOLDIER: CardId = 11384280;
const DRAGON_PIPER: CardId = 55763552;
const GREAT_MOTH: CardId = 14141448;
const SOLEMN_JUDGMENT: CardId = 41420027;
const HORN_OF_HEAVEN: CardId = 98069388;
const MAGIC_JAMMER: CardId = 77414722;
const SEVEN_TOOLS: CardId = 3819470;
const THOUSAND_DRAGON: CardId = 41462083;
const TIME_WIZARD: CardId = 71625222;
const BABY_DRAGON: CardId = 88819587;

const PETIT_MOTH: CardId = 58192742;
const COCOON_OF_EVOLUTION: CardId = 40240595;
const DRAGON_CAPTURE_JAR: CardId = 50045299;
const SILVER_FANG: CardId = 90357090; // EARTH, 1200 ATK
const SUMMONED_SKULL: CardId = 70781052; // DARK, 2500 ATK
const BLUE_EYES: CardId = 89631139; // LIGHT, 3000 ATK
const POT_OF_GREED: CardId = 55144522;
const DARK_HOLE: CardId = 53129443;
const MONSTER_REBORN: CardId = 83764718;

/// Player 0 in Main Phase 1 of turn 1 holding `hand`, with `deck` (top
/// last) for both; player 1's hand is empty.
fn duel_with(hand: &[CardId], deck: Vec<CardId>) -> Duel {
    let (mut d, _) = Duel::new(db(), [deck.clone(), deck], DuelConfig::default()).unwrap();
    d.players[0].hand = hand.to_vec().into();
    d.players[1].hand.clear();
    while d.phase != Phase::Main1 {
        d.apply(Action::NextPhase).unwrap();
    }
    d
}

fn duel(hand: &[CardId]) -> Duel {
    duel_with(hand, vec![SILVER_FANG; 40])
}

fn activate(d: &mut Duel, id: CardId, targets: Vec<CardRef>) {
    let source = hand_ref(d, 0, id);
    d.apply(Action::Activate { source, targets }).unwrap();
}

/// Pass every open window; a pick takes its first card.
fn pass_windows(d: &mut Duel) {
    loop {
        match d.prompt().kind {
            PromptKind::Window { .. } => {
                d.apply(Action::Pass).unwrap();
            }
            PromptKind::Pick { .. } => {
                let pick = d.legal_actions().into_iter().find(|a| matches!(a, Action::Pick { .. })).unwrap();
                d.apply(pick).unwrap();
            }
            _ => return,
        }
    }
}

/// Go on to the next turn's phase `to`.
fn next_turn(d: &mut Duel, to: Phase) {
    let turn = d.turn;
    while d.turn == turn {
        pass_windows(d);
        let a = if d.phase == Phase::End { Action::EndTurn } else { Action::NextPhase };
        d.apply(a).unwrap();
    }
    while d.phase != to {
        pass_windows(d);
        d.apply(Action::NextPhase).unwrap();
    }
    pass_windows(d);
}

/// The trigger waiting, if any: activate it with its only choice.
fn use_trigger(d: &mut Duel) -> bool {
    let PromptKind::ChooseTargets { source } = d.prompt().kind else { return false };
    let targets = options_at(d, source).into_iter().next().unwrap_or_default();
    d.apply(Action::Activate { source, targets }).unwrap();
    pass_windows(d);
    true
}

#[test]
fn vol6s_cards_load() {
    let db = db();
    for id in [SANGAN, WITCH_OF_THE_BLACK_FOREST, HOSHININGEN, STAR_BOY, SHADOW_GHOUL, MUKA_MUKA, CANNON_SOLDIER, DRAGON_PIPER, GREAT_MOTH, HORN_OF_HEAVEN, MAGIC_JAMMER, SEVEN_TOOLS] {
        assert_eq!(db.get(id).unwrap().effects.len(), 1, "{id}");
    }
    // Solemn Judgment: a summon, or an activation.
    let solemn: Vec<_> = db.get(SOLEMN_JUDGMENT).unwrap().effects.iter().map(|e| e.trigger).collect();
    assert_eq!(solemn, [effects::Trigger::WouldSummon, effects::Trigger::CardActivated]);
    assert_eq!(db.get(SANGAN).unwrap().effects[0].trigger, effects::Trigger::LeftFieldToGrave);
    assert!(db.get(SANGAN).unwrap().effects[0].once_per_turn_by_name);
    for id in [HOSHININGEN, SHADOW_GHOUL, MUKA_MUKA] {
        assert_eq!(db.get(id).unwrap().effects[0].trigger, effects::Trigger::Continuous, "{id}");
    }
    assert_eq!(db.script(THOUSAND_DRAGON).unwrap().materials, [TIME_WIZARD, BABY_DRAGON]);
}

#[test]
fn hoshiningen_raises_light_and_lowers_dark_on_both_fields() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, HOSHININGEN, Position::FaceUpAttack);
    place(&mut d, 0, 1, SILVER_FANG, Position::FaceUpAttack);
    place(&mut d, 1, 0, BLUE_EYES, Position::FaceUpAttack);
    place(&mut d, 1, 1, SUMMONED_SKULL, Position::FaceUpAttack);
    // Hoshiningen is LIGHT itself (500).
    assert_eq!(d.atk(CardRef::monster(0, 0)), 1000);
    assert_eq!(d.atk(CardRef::monster(0, 1)), 1200, "EARTH: untouched");
    assert_eq!(d.atk(CardRef::monster(1, 0)), 3500);
    assert_eq!(d.atk(CardRef::monster(1, 1)), 2100);
    assert_eq!(d.def(CardRef::monster(1, 1)), 1200, "ATK only");
    // Face-down, it does nothing.
    d.players[0].monsters[0].as_mut().unwrap().position = Position::FaceDownDefense;
    assert_eq!(d.atk(CardRef::monster(1, 0)), 3000);
}

#[test]
fn shadow_ghoul_and_muka_muka_count_as_things_are() {
    let mut d = duel(&[SILVER_FANG, SILVER_FANG, POT_OF_GREED]);
    place(&mut d, 0, 0, SHADOW_GHOUL, Position::FaceUpAttack);
    place(&mut d, 0, 1, MUKA_MUKA, Position::FaceUpAttack);
    d.players[0].graveyard = vec![SILVER_FANG, POT_OF_GREED, SUMMONED_SKULL].into();
    d.players[1].graveyard = vec![SILVER_FANG; 5].into();
    // 2 monsters in its own GY; the opponent's don't count.
    assert_eq!(d.atk(CardRef::monster(0, 0)), 1600 + 200);
    // 3 cards in hand: 900 ATK and DEF.
    assert_eq!(d.atk(CardRef::monster(0, 1)), 600 + 900);
    assert_eq!(d.def(CardRef::monster(0, 1)), 300 + 900);
    d.players[0].hand.clear();
    assert_eq!(d.atk(CardRef::monster(0, 1)), 600);
}

#[test]
fn cannon_soldier_tributes_a_monster_for_500_damage() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, CANNON_SOLDIER, Position::FaceUpAttack);
    place(&mut d, 0, 1, SILVER_FANG, Position::FaceUpAttack);
    let soldier = CardRef::monster(0, 0);
    // Either monster, itself too.
    assert_eq!(options_at(&d, soldier).len(), 2);
    d.apply(Action::Activate { source: soldier, targets: vec![CardRef::monster(0, 1)] }).unwrap();
    pass_windows(&mut d);
    assert_eq!(d.players[1].lp, 7500);
    assert_eq!(monster(&d, 0, 1), None);
    assert!(d.players[0].graveyard.contains(&SILVER_FANG));
}

#[test]
fn sangan_searches_once_a_turn_when_it_leaves_the_field() {
    let mut deck = vec![SILVER_FANG; 38];
    deck.push(CANNON_SOLDIER);
    deck.push(SUMMONED_SKULL);
    let mut d = duel_with(&[DARK_HOLE], deck);
    place(&mut d, 0, 0, SANGAN, Position::FaceUpAttack);
    place(&mut d, 0, 1, SANGAN, Position::FaceDownDefense);
    activate(&mut d, DARK_HOLE, vec![]);
    pass_windows(&mut d);
    // Both went to the GY (a Set one too); only one searches.
    assert_eq!(d.players[0].graveyard.iter().filter(|&&c| c == SANGAN).count(), 2);
    assert!(use_trigger(&mut d), "Sangan's trigger");
    assert!(!use_trigger(&mut d), "once per turn");
    assert_eq!(d.players[0].hand.len(), 1);
    assert!(d.players[0].hand.iter().all(|&c| c != SUMMONED_SKULL), "2500 ATK isn't 1500 or less");
}

#[test]
fn sangans_search_locks_that_name_for_the_turn() {
    let mut deck = vec![SUMMONED_SKULL; 39];
    deck.push(CANNON_SOLDIER);
    let mut d = duel_with(&[DARK_HOLE], deck);
    place(&mut d, 0, 0, SANGAN, Position::FaceUpAttack);
    activate(&mut d, DARK_HOLE, vec![]);
    pass_windows(&mut d);
    assert!(use_trigger(&mut d));
    assert_eq!(d.players[0].hand, vec![CANNON_SOLDIER]);
    // A Cannon Soldier on the field: its effect can't be used this turn.
    place(&mut d, 0, 2, CANNON_SOLDIER, Position::FaceUpAttack);
    place(&mut d, 0, 3, SUMMONED_SKULL, Position::FaceUpAttack);
    assert!(options_at(&d, CardRef::monster(0, 2)).is_empty());
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main1);
    assert!(!options_at(&d, CardRef::monster(0, 2)).is_empty(), "next turn it can");
}

#[test]
fn a_tributed_sangan_searches_once_the_summon_succeeded() {
    let mut d = duel_with(&[SUMMONED_SKULL], vec![SILVER_FANG; 40]);
    place(&mut d, 0, 0, SANGAN, Position::FaceUpAttack);
    d.apply(Action::NormalSummon { hand_idx: 0, tributes: vec![0] }).unwrap();
    pass_windows(&mut d);
    assert!((0..5).any(|z| monster(&d, 0, z) == Some(SUMMONED_SKULL)));
    assert!(use_trigger(&mut d), "Sangan's trigger, after the summon");
    assert_eq!(d.players[0].hand, vec![SILVER_FANG]);
}

#[test]
fn solemn_judgment_negates_a_summon_before_it_succeeds() {
    let mut d = duel(&[SILVER_FANG]);
    set_trap(&mut d, 1, 0, SOLEMN_JUDGMENT);
    d.apply(Action::NormalSummon { hand_idx: 0, tributes: vec![] }).unwrap();
    // Zones fill from the center.
    let r = CardRef::monster(0, d.players[0].monsters.iter().position(|m| m.is_some()).unwrap());
    assert_eq!(d.prompt().kind, PromptKind::Window { cause: WindowCause::WouldSummon(r) });
    assert_eq!(d.prompt().player, 1);
    let solemn = CardRef::spell_trap(1, 0);
    assert_eq!(options_at(&d, solemn), vec![Vec::<CardRef>::new()]);
    d.apply(Action::Activate { source: solemn, targets: vec![] }).unwrap();
    assert_eq!(d.players[1].lp, 4000, "half of 8000, paid as it activates");
    pass_windows(&mut d);
    assert_eq!(d.players[0].monster_count(), 0);
    assert!(d.players[0].graveyard.contains(&SILVER_FANG));
    assert!(d.players[1].graveyard.contains(&SOLEMN_JUDGMENT));
    // It was a Normal Summon all the same.
    assert!(d.players[0].normal_summoned_this_turn);
}

#[test]
fn a_summon_window_takes_only_what_negates_a_summon() {
    let mut d = duel(&[SILVER_FANG]);
    set_trap(&mut d, 1, 0, DRAGON_CAPTURE_JAR);
    set_trap(&mut d, 1, 1, MAGIC_JAMMER);
    d.apply(Action::NormalSummon { hand_idx: 0, tributes: vec![] }).unwrap();
    // No window before it succeeds: nothing of theirs negates a summon.
    assert!(!matches!(d.prompt().kind, PromptKind::Window { cause: WindowCause::WouldSummon(_) }));
    pass_windows(&mut d);
    assert!((0..5).any(|z| monster(&d, 0, z) == Some(SILVER_FANG)));
}

#[test]
fn solemn_judgment_negates_a_spells_activation() {
    let mut d = duel(&[POT_OF_GREED]);
    set_trap(&mut d, 1, 0, SOLEMN_JUDGMENT);
    activate(&mut d, POT_OF_GREED, vec![]);
    let solemn = CardRef::spell_trap(1, 0);
    assert_eq!(options_at(&d, solemn), vec![Vec::<CardRef>::new()]);
    d.apply(Action::Activate { source: solemn, targets: vec![] }).unwrap();
    pass_windows(&mut d);
    assert!(d.players[0].hand.is_empty(), "no draw");
    assert!(d.players[0].graveyard.contains(&POT_OF_GREED));
    assert_eq!(d.players[1].lp, 4000);
}

#[test]
fn magic_jammer_discards_to_negate_a_spell() {
    let mut d = duel(&[POT_OF_GREED]);
    set_trap(&mut d, 1, 0, MAGIC_JAMMER);
    d.players[1].hand = vec![SUMMONED_SKULL].into();
    activate(&mut d, POT_OF_GREED, vec![]);
    let jammer = CardRef::spell_trap(1, 0);
    // Its cost's pick: the card to discard.
    assert_eq!(options_at(&d, jammer), vec![vec![CardRef::hand(1, 0)]]);
    d.apply(Action::Activate { source: jammer, targets: vec![CardRef::hand(1, 0)] }).unwrap();
    pass_windows(&mut d);
    assert!(d.players[0].hand.is_empty());
    assert!(d.players[1].hand.is_empty());
    assert!(d.players[1].graveyard.contains(&SUMMONED_SKULL));
    assert!(d.players[0].graveyard.contains(&POT_OF_GREED));
}

/// Smart Activation (rule `smart-activation`): Magic Jammer stops its
/// player for the opponent's Spell, not their own; FULL CHAIN offers it
/// for their own too.
#[test]
fn magic_jammer_stops_only_for_the_opponents_spell() {
    let mut d = duel(&[POT_OF_GREED, SUMMONED_SKULL]);
    set_trap(&mut d, 0, 0, MAGIC_JAMMER);
    activate(&mut d, POT_OF_GREED, vec![]);
    assert!(!matches!(d.prompt().kind, PromptKind::Window { .. }), "{:?}", d.prompt());
    assert_eq!(d.players[0].graveyard.last(), Some(&POT_OF_GREED));
    // FULL CHAIN: offered against its own Spell.
    let mut d = duel(&[POT_OF_GREED, SUMMONED_SKULL]);
    set_trap(&mut d, 0, 0, MAGIC_JAMMER);
    d.set_full_chain(0, true);
    activate(&mut d, POT_OF_GREED, vec![]);
    pass_until(&mut d, 0);
    assert!(!options_at(&d, CardRef::spell_trap(0, 0)).is_empty());
    // The opponent's Spell: it stops.
    let mut d = duel(&[POT_OF_GREED]);
    set_trap(&mut d, 1, 0, MAGIC_JAMMER);
    d.players[1].hand = vec![SUMMONED_SKULL].into();
    activate(&mut d, POT_OF_GREED, vec![]);
    assert_eq!(d.prompt().player, 1);
    assert!(matches!(d.prompt().kind, PromptKind::Window { .. }));
}

/// Pass windows till `p` is asked.
fn pass_until(d: &mut Duel, p: PlayerId) {
    while d.prompt().player != p && matches!(d.prompt().kind, PromptKind::Window { .. }) {
        d.apply(Action::Pass).unwrap();
    }
    assert!(matches!(d.prompt().kind, PromptKind::Window { .. }) && d.prompt().player == p, "{:?}", d.prompt());
}

#[test]
fn magic_jammer_needs_a_card_to_discard_and_a_spell() {
    let mut d = duel(&[POT_OF_GREED]);
    set_trap(&mut d, 1, 0, MAGIC_JAMMER);
    set_trap(&mut d, 0, 0, DRAGON_CAPTURE_JAR);
    activate(&mut d, POT_OF_GREED, vec![]);
    assert!(options_at(&d, CardRef::spell_trap(1, 0)).is_empty(), "nothing in hand to discard");
    pass_windows(&mut d);
    // A Trap's activation: not a Spell.
    d.players[1].hand = vec![SILVER_FANG].into();
    d.apply(Action::Activate { source: CardRef::spell_trap(0, 0), targets: vec![] }).unwrap();
    assert!(options_at(&d, CardRef::spell_trap(1, 0)).is_empty());
}

#[test]
fn seven_tools_pays_1000_to_negate_a_trap() {
    let mut d = duel(&[]);
    set_trap(&mut d, 0, 0, DRAGON_CAPTURE_JAR);
    set_trap(&mut d, 1, 0, SEVEN_TOOLS);
    d.apply(Action::Activate { source: CardRef::spell_trap(0, 0), targets: vec![] }).unwrap();
    let tools = CardRef::spell_trap(1, 0);
    assert_eq!(options_at(&d, tools), vec![Vec::<CardRef>::new()]);
    d.apply(Action::Activate { source: tools, targets: vec![] }).unwrap();
    pass_windows(&mut d);
    assert_eq!(d.players[1].lp, 7000);
    assert!(d.players[0].spell_traps[0].is_none());
    assert!(d.players[0].graveyard.contains(&DRAGON_CAPTURE_JAR));
    // Not with 1000 or less... with less than 1000 LP.
    let mut d = duel(&[]);
    set_trap(&mut d, 0, 0, DRAGON_CAPTURE_JAR);
    set_trap(&mut d, 1, 0, SEVEN_TOOLS);
    d.players[1].lp = 900;
    d.apply(Action::Activate { source: CardRef::spell_trap(0, 0), targets: vec![] }).unwrap();
    assert!(options_at(&d, CardRef::spell_trap(1, 0)).is_empty());
}

#[test]
fn only_a_counter_trap_answers_a_counter_trap() {
    let mut d = duel(&[POT_OF_GREED]);
    set_trap(&mut d, 1, 0, SOLEMN_JUDGMENT);
    set_trap(&mut d, 0, 0, DRAGON_CAPTURE_JAR);
    set_trap(&mut d, 0, 1, SEVEN_TOOLS);
    activate(&mut d, POT_OF_GREED, vec![]);
    d.apply(Action::Activate { source: CardRef::spell_trap(1, 0), targets: vec![] }).unwrap();
    // Their Solemn Judgment: Dragon Capture Jar (Spell Speed 2) can't
    // answer it; Seven Tools can.
    assert!(options_at(&d, CardRef::spell_trap(0, 0)).is_empty());
    assert_eq!(options_at(&d, CardRef::spell_trap(0, 1)), vec![Vec::<CardRef>::new()]);
    d.apply(Action::Activate { source: CardRef::spell_trap(0, 1), targets: vec![] }).unwrap();
    pass_windows(&mut d);
    // Solemn Judgment was negated: Pot of Greed drew 2.
    assert_eq!(d.players[0].hand.len(), 2);
    assert_eq!(d.players[0].lp, 7000);
    assert_eq!(d.players[1].lp, 4000);
    assert!(d.players[1].graveyard.contains(&SOLEMN_JUDGMENT));
}

#[test]
fn horn_of_heaven_tributes_to_negate_a_summon() {
    let mut d = duel(&[SILVER_FANG]);
    set_trap(&mut d, 1, 0, HORN_OF_HEAVEN);
    place(&mut d, 1, 0, SUMMONED_SKULL, Position::FaceUpAttack);
    d.apply(Action::NormalSummon { hand_idx: 0, tributes: vec![] }).unwrap();
    let horn = CardRef::spell_trap(1, 0);
    assert_eq!(options_at(&d, horn), vec![vec![CardRef::monster(1, 0)]]);
    d.apply(Action::Activate { source: horn, targets: vec![CardRef::monster(1, 0)] }).unwrap();
    pass_windows(&mut d);
    assert_eq!(monster(&d, 0, 0), None);
    assert_eq!(monster(&d, 1, 0), None);
    assert!(d.players[0].graveyard.contains(&SILVER_FANG));
    assert!(d.players[1].graveyard.contains(&SUMMONED_SKULL));
}

#[test]
fn a_flip_summon_can_be_negated_and_then_flips_nothing() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, DRAGON_PIPER, Position::FaceDownDefense);
    set_trap(&mut d, 1, 0, SOLEMN_JUDGMENT);
    d.apply(Action::FlipSummon { zone: 0 }).unwrap();
    let solemn = CardRef::spell_trap(1, 0);
    d.apply(Action::Activate { source: solemn, targets: vec![] }).unwrap();
    pass_windows(&mut d);
    assert_eq!(monster(&d, 0, 0), None);
    assert!(!matches!(d.prompt().kind, PromptKind::ChooseTargets { .. }), "no FLIP effect");
}

#[test]
fn dragon_piper_breaks_the_jar_and_frees_the_dragons() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, DRAGON_PIPER, Position::FaceDownDefense);
    place(&mut d, 1, 0, BLUE_EYES, Position::FaceUpDefense);
    d.players[1].spell_traps[0] = Some(FieldCard::new(DRAGON_CAPTURE_JAR, Position::FaceUpAttack, 0));
    d.apply(Action::FlipSummon { zone: 0 }).unwrap();
    pass_windows(&mut d);
    assert!(use_trigger(&mut d), "FLIP");
    assert!(d.players[1].spell_traps[0].is_none());
    assert!(d.players[1].monsters[0].as_ref().unwrap().position.is_attack());
}

#[test]
fn great_moth_is_summoned_by_its_procedure_and_can_be_negated() {
    let cocooned = |turns: u32| {
        let mut d = duel(&[GREAT_MOTH]);
        place(&mut d, 0, 0, PETIT_MOTH, Position::FaceUpAttack);
        let mut cocoon = FieldCard::new(COCOON_OF_EVOLUTION, Position::FaceUpAttack, 0);
        cocoon.equipped_to = d.tracked(CardRef::monster(0, 0));
        cocoon.equip_turns = turns;
        d.players[0].spell_traps[0] = Some(cocoon);
        d
    };
    let d = cocooned(3);
    assert!(options_at(&d, hand_ref(&d, 0, GREAT_MOTH)).is_empty(), "not yet its 4th turn");
    let mut d = cocooned(4);
    set_trap(&mut d, 1, 0, SOLEMN_JUDGMENT);
    let source = hand_ref(&d, 0, GREAT_MOTH);
    assert_eq!(options_at(&d, source), vec![vec![CardRef::monster(0, 0)]]);
    d.apply(Action::Activate { source, targets: vec![CardRef::monster(0, 0)] }).unwrap();
    if matches!(d.prompt().kind, PromptKind::ChoosePosition { .. }) {
        d.apply(Action::ChoosePosition { defense: false }).unwrap();
    }
    // Its summon is under way: Solemn Judgment can negate it.
    assert!(matches!(d.prompt().kind, PromptKind::Window { cause: WindowCause::WouldSummon(_) }));
    pass_windows(&mut d);
    assert!((0..5).any(|z| monster(&d, 0, z) == Some(GREAT_MOTH)));
    assert!(d.players[0].graveyard.contains(&PETIT_MOTH));
}

#[test]
fn a_summon_by_an_effect_has_no_window_to_negate_it() {
    let mut d = duel(&[MONSTER_REBORN]);
    d.players[0].graveyard = vec![SUMMONED_SKULL].into();
    set_trap(&mut d, 1, 0, SOLEMN_JUDGMENT);
    activate(&mut d, MONSTER_REBORN, vec![CardRef::new(0, Location::Grave, 0)]);
    // Solemn Judgment answers Monster Reborn's activation...
    assert_eq!(options_at(&d, CardRef::spell_trap(1, 0)), vec![Vec::<CardRef>::new()]);
    // ... but the summon it makes is part of its effect: no window for it.
    loop {
        match d.prompt().kind {
            PromptKind::Window { cause: WindowCause::WouldSummon(_) } => panic!("an effect's summon can't be negated"),
            PromptKind::Window { .. } => d.apply(Action::Pass).unwrap(),
            PromptKind::ChoosePosition { .. } => d.apply(Action::ChoosePosition { defense: false }).unwrap(),
            _ => break,
        };
    }
    assert!((0..5).any(|z| monster(&d, 0, z) == Some(SUMMONED_SKULL)));
}
