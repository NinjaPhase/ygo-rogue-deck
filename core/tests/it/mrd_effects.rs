//! Metal Raiders card effects, against the real card database.

use duel_core::card::{CardKind, Subtype};
use duel_core::engine::{PromptKind, WindowCause};
use duel_core::state::FieldCard;
use duel_core::*;

const DB_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/data/cards/cards.db");

const BEWD: CardId = 89631139; // LIGHT dragon 3000/2500
const CELTIC: CardId = 91152256; // EARTH warrior 1400/1200
const SILVER_FANG: CardId = 90357090; // EARTH beast 1200/800
const POT: CardId = 55144522;
const DARK_HOLE: CardId = 53129443;
const TRAP_HOLE: CardId = 4206964;
const TWO_PRONGED: CardId = 83887306;

const SUMMONED_SKULL: CardId = 70781052; // DARK fiend 2500/1200
const CATAPULT: CardId = 95727991;
const SANGAN: CardId = 26202165;
const SOLEMN: CardId = 41420027;
const SEVEN_TOOLS: CardId = 3819470;
const MAGIC_JAMMER: CardId = 77414722;
const CHANGE_OF_HEART: CardId = 4031928;
const TIME_WIZARD: CardId = 71625222;
const GATE_GUARDIAN: CardId = 25833572;
const SANGA: CardId = 25955164;
const KAZEJIN: CardId = 62340868;
const SUIJIN: CardId = 98434877;
const PETIT_MOTH: CardId = 58192742;
const COCOON: CardId = 40240595;
const GREAT_MOTH: CardId = 14141448;
const HOSHININGEN: CardId = 67629977;
const MYSTIC_LAMP: CardId = 98049915;
const KURIBOH: CardId = 40640057;
const MIRROR_FORCE: CardId = 44095762;
const BIG_EYE: CardId = 16768387;
const SHARE_THE_PAIN: CardId = 56830749;
const FAKE_TRAP: CardId = 3027001;
const HEAVY_STORM: CardId = 19613556;
const UNHAPPY_MAIDEN: CardId = 51275027;
const SWORD_DEEP: CardId = 98495314;
const DARK_ELF: CardId = 21417692;
const CASTLE: CardId = 62121;
const ARMORED_ZOMBIE: CardId = 20277860; // zombie 1500/0
const THUNDER_DRAGON: CardId = 31786629;
const YADO_KARU: CardId = 29380133;
const SWAMP: CardId = 40453765;
const LAVA: CardId = 20394040;
const RING: CardId = 20436034;
const HORN: CardId = 98069388;
const REBORN: CardId = 83764718;
const MAN_EATER: CardId = 54652250;
const JIRAI_GUMO: CardId = 94773007; // insect 2200/100
const BARREL_DRAGON: CardId = 81480460;
const WITCH: CardId = 78010363; // Witch of the Black Forest
const HARPIE_LADY: CardId = 76812113;
const HARPIE_SISTERS: CardId = 12206212;
const EGOTIST: CardId = 90219263;

fn db() -> CardDb {
    CardDb::load(DB_PATH).unwrap()
}

/// Player 0 in Main Phase 1 of turn 1 holding `hand`; decks of Silver Fang.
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

/// A card set face-down in a Spell & Trap Zone before this turn.
fn set_card(d: &mut Duel, p: PlayerId, zone: usize, id: CardId) {
    d.players[p].spell_traps[zone] = Some(FieldCard::new(id, Position::FaceDownDefense, 0));
}

fn activate(d: &mut Duel, id: CardId, targets: Vec<CardRef>) -> Vec<Event> {
    let idx = d.players[0].hand.iter().position(|&c| c == id).unwrap();
    d.apply(Action::Activate { source: CardRef::hand(0, idx), targets }).unwrap()
}

fn has_activation(d: &Duel, source: CardRef) -> bool {
    d.legal_actions().iter().any(|a| matches!(a, Action::Activate { source: s, .. } if *s == source))
}

/// The cards player 0's Monster Reborn (in hand) can bring back.
fn reborn_targets(d: &Duel) -> Vec<CardId> {
    d.legal_actions()
        .into_iter()
        .filter_map(|a| match a {
            Action::Activate { source, targets } if d.card_at(source) == Some(REBORN) => d.card_at(targets[0]),
            _ => None,
        })
        .collect()
}

/// Pick the first offered targets for the effect waiting on a choice.
fn choose_first(d: &mut Duel) {
    assert!(matches!(d.prompt().kind, PromptKind::ChooseTargets { .. }));
    let a = d.legal_actions()[0].clone();
    d.apply(a).unwrap();
}

/// Play on (passing every window, ending every turn) until `stop` holds.
fn play_until(d: &mut Duel, stop: impl Fn(&Duel) -> bool) {
    for _ in 0..500 {
        if stop(d) {
            return;
        }
        let legal = d.legal_actions();
        let a = [Action::Pass, Action::EndTurn, Action::NextPhase]
            .into_iter()
            .find(|a| legal.contains(a))
            .or_else(|| legal.first().cloned())
            .expect("something to do");
        d.apply(a).unwrap();
    }
    panic!("never got there");
}

/// Player 0's Battle Phase on turn 3 (monsters placed before can attack).
fn to_battle(d: &mut Duel) {
    d.turn = 3;
    while d.phase != Phase::Battle {
        d.apply(Action::NextPhase).unwrap();
    }
}

/// Player 1's Battle Phase on turn 2, ready to attack.
fn to_opponent_battle(d: &mut Duel) {
    play_until(d, |d| d.turn == 2 && d.phase == Phase::Battle && d.prompt().kind == PromptKind::Idle);
}

#[test]
fn every_metal_raiders_effect_card_has_effects() {
    let db = db();
    let mrd = db.set("MRD").expect("MRD is in the database");
    assert_eq!(mrd.cards.len(), 144);
    for (id, _) in &mrd.cards {
        let c = db.get(*id).unwrap();
        let normal = c.kind == CardKind::Monster && c.subtypes.contains(&Subtype::Normal);
        assert!(normal || !c.effects.is_empty(), "{} has no effects", c.name);
    }
}

#[test]
fn catapult_turtle_burns_half_the_tributes_atk_once_per_turn() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, CATAPULT, Position::FaceUpAttack);
    place(&mut d, 0, 1, BEWD, Position::FaceUpAttack);
    d.apply(Action::Activate { source: CardRef::monster(0, 0), targets: vec![CardRef::monster(0, 1)] }).unwrap();
    assert_eq!(d.players[1].lp, 8000 - 1500);
    assert!(d.players[0].graveyard.contains(&BEWD));
    assert!(!has_activation(&d, CardRef::monster(0, 0)), "once per turn");
}

#[test]
fn sangan_searches_when_it_leaves_the_field() {
    let mut d = duel(&[DARK_HOLE]);
    place(&mut d, 0, 0, SANGAN, Position::FaceUpAttack);
    activate(&mut d, DARK_HOLE, vec![]);
    assert!(matches!(d.prompt().kind, PromptKind::ChooseTargets { .. }));
    let a = d.legal_actions()[0].clone();
    d.apply(a).unwrap();
    assert!(d.players[0].hand.contains(&SILVER_FANG));
    assert!(d.players[0].locked_names.contains(&SILVER_FANG));
}

#[test]
fn sangan_searches_only_once_per_turn() {
    let mut d = duel(&[DARK_HOLE]);
    place(&mut d, 0, 0, SANGAN, Position::FaceUpAttack);
    place(&mut d, 0, 1, SANGAN, Position::FaceUpAttack);
    activate(&mut d, DARK_HOLE, vec![]);
    choose_first(&mut d);
    assert_eq!(d.prompt().kind, PromptKind::Idle, "the second Sangan doesn't search");
    assert_eq!(d.players[0].hand, vec![SILVER_FANG]);
    assert!(d.players[0].used_names.contains(&SANGAN));
    play_until(&mut d, |d| d.turn == 2);
    assert!(d.players[0].used_names.is_empty(), "usable again next turn");
}

#[test]
fn sangan_and_witch_each_search_once() {
    let mut d = duel(&[DARK_HOLE]);
    place(&mut d, 0, 0, SANGAN, Position::FaceUpAttack);
    place(&mut d, 0, 1, WITCH, Position::FaceUpAttack);
    activate(&mut d, DARK_HOLE, vec![]);
    choose_first(&mut d);
    choose_first(&mut d);
    assert_eq!(d.prompt().kind, PromptKind::Idle);
    assert_eq!(d.players[0].hand, vec![SILVER_FANG, SILVER_FANG]);
}

/// Simultaneous Effects Go On Chain (ygopro's PointEvent): destroyed
/// together, Sangan and Witch of the Black Forest are Chain Links 1 and 2 of
/// one chain before anyone may answer.
#[test]
fn sangan_and_witch_go_on_one_chain() {
    let mut d = duel(&[DARK_HOLE]);
    place(&mut d, 0, 0, SANGAN, Position::FaceUpAttack);
    place(&mut d, 0, 1, WITCH, Position::FaceUpAttack);
    activate(&mut d, DARK_HOLE, vec![]);
    d.set_full_chain(1, true);
    choose_first(&mut d);
    assert!(matches!(d.prompt().kind, PromptKind::ChooseTargets { .. }), "the second trigger, not a window");
    choose_first(&mut d);
    assert_eq!(d.chain().len(), 2);
    assert_eq!(d.chain().iter().map(|l| l.card).collect::<Vec<_>>(), vec![SANGAN, WITCH]);
    // Then the opponent answers.
    assert_eq!(d.prompt().player, 1);
    assert!(matches!(d.prompt().kind, PromptKind::Window { cause: WindowCause::Chain }));
}

#[test]
fn a_card_sangan_added_cant_use_its_effect_that_turn() {
    let mut d = duel(&[DARK_HOLE, DARK_HOLE]);
    d.players[0].deck = vec![SILVER_FANG, SILVER_FANG, WITCH];
    place(&mut d, 0, 0, SANGAN, Position::FaceUpAttack);
    activate(&mut d, DARK_HOLE, vec![]);
    let get_witch = d
        .legal_actions()
        .into_iter()
        .find(|a| matches!(a, Action::Activate { targets, .. } if d.card_at(targets[0]) == Some(WITCH)))
        .unwrap();
    d.apply(get_witch).unwrap();
    assert!(d.players[0].locked_names.contains(&WITCH));
    // A Witch on the field, sent to the GY the same turn, doesn't search.
    place(&mut d, 0, 0, WITCH, Position::FaceUpAttack);
    activate(&mut d, DARK_HOLE, vec![]);
    assert_eq!(d.prompt().kind, PromptKind::Idle);
    assert_eq!(d.players[0].deck.len(), 2);
}

#[test]
fn harpie_lady_sisters_must_first_be_summoned_by_elegant_egotist() {
    let mut d = duel(&[EGOTIST, HARPIE_SISTERS, DARK_HOLE, REBORN]);
    // Sent to the GY without being summoned: not a target.
    d.players[0].graveyard.push(HARPIE_SISTERS);
    assert!(!reborn_targets(&d).contains(&HARPIE_SISTERS));
    d.players[0].graveyard.clear();
    // Summoned by Elegant Egotist, then destroyed: a target.
    place(&mut d, 0, 0, HARPIE_LADY, Position::FaceUpAttack);
    activate(&mut d, EGOTIST, vec![CardRef::hand(0, 1)]);
    play_until(&mut d, |d| d.prompt().kind == PromptKind::Idle);
    assert!(d.players[0].monsters.iter().flatten().any(|m| m.card == HARPIE_SISTERS && m.proper));
    activate(&mut d, DARK_HOLE, vec![]);
    play_until(&mut d, |d| d.prompt().kind == PromptKind::Idle);
    assert_eq!(d.players[0].grave_proper, vec![HARPIE_SISTERS]);
    assert!(reborn_targets(&d).contains(&HARPIE_SISTERS));
    assert!(reborn_targets(&d).contains(&HARPIE_LADY));
}

#[test]
fn gate_guardian_can_be_revived_only_after_its_own_summon() {
    let mut d = duel(&[GATE_GUARDIAN, DARK_HOLE, REBORN]);
    d.players[0].graveyard.push(GATE_GUARDIAN);
    assert!(!reborn_targets(&d).contains(&GATE_GUARDIAN));
    d.players[0].graveyard.clear();
    place(&mut d, 0, 0, SANGA, Position::FaceUpAttack);
    place(&mut d, 0, 1, KAZEJIN, Position::FaceUpAttack);
    place(&mut d, 0, 2, SUIJIN, Position::FaceUpAttack);
    let targets = vec![CardRef::monster(0, 0), CardRef::monster(0, 1), CardRef::monster(0, 2)];
    activate(&mut d, GATE_GUARDIAN, targets);
    play_until(&mut d, |d| d.prompt().kind == PromptKind::Idle);
    assert!(d.players[0].monsters.iter().flatten().any(|m| m.card == GATE_GUARDIAN && m.proper));
    activate(&mut d, DARK_HOLE, vec![]);
    play_until(&mut d, |d| d.prompt().kind == PromptKind::Idle);
    assert!(reborn_targets(&d).contains(&GATE_GUARDIAN));
}

#[test]
fn solemn_judgment_negates_a_spell_and_seven_tools_negates_solemn() {
    // Solemn alone: Pot of Greed is negated and destroyed.
    let mut d = duel(&[POT]);
    set_card(&mut d, 1, 0, SOLEMN);
    activate(&mut d, POT, vec![]);
    assert_eq!(d.prompt().player, 1);
    d.apply(Action::Activate { source: CardRef::spell_trap(1, 0), targets: vec![] }).unwrap();
    assert_eq!(d.players[1].lp, 4000);
    assert_eq!(d.players[0].hand.len(), 0, "Pot of Greed drew nothing");
    assert!(d.players[0].graveyard.contains(&POT));

    // With Seven Tools set, player 0 answers Solemn. Two-Pronged Attack (a
    // Normal Trap) can't answer a Counter Trap.
    let mut d = duel(&[POT]);
    set_card(&mut d, 1, 0, SOLEMN);
    set_card(&mut d, 0, 0, SEVEN_TOOLS);
    set_card(&mut d, 0, 1, TWO_PRONGED);
    place(&mut d, 0, 0, CELTIC, Position::FaceUpAttack);
    place(&mut d, 0, 1, SILVER_FANG, Position::FaceUpAttack);
    place(&mut d, 1, 0, BEWD, Position::FaceUpAttack);
    activate(&mut d, POT, vec![]);
    d.apply(Action::Activate { source: CardRef::spell_trap(1, 0), targets: vec![] }).unwrap();
    assert_eq!(d.prompt().player, 0);
    assert!(has_activation(&d, CardRef::spell_trap(0, 0)));
    assert!(!has_activation(&d, CardRef::spell_trap(0, 1)), "only Counter Traps answer a Counter Trap");
    d.apply(Action::Activate { source: CardRef::spell_trap(0, 0), targets: vec![] }).unwrap();
    play_until(&mut d, |d| d.prompt().kind == PromptKind::Idle);
    assert_eq!(d.players[0].lp, 7000);
    assert_eq!(d.players[1].lp, 4000, "Solemn's cost was paid");
    assert_eq!(d.players[0].hand.len(), 2, "Pot of Greed resolved");
}

#[test]
fn magic_jammer_discards_to_negate_a_spell() {
    let mut d = duel(&[POT]);
    set_card(&mut d, 1, 0, MAGIC_JAMMER);
    d.players[1].hand = vec![CELTIC];
    activate(&mut d, POT, vec![]);
    d.apply(Action::Activate { source: CardRef::spell_trap(1, 0), targets: vec![CardRef::hand(1, 0)] }).unwrap();
    assert!(d.players[1].graveyard.contains(&CELTIC));
    assert!(d.players[0].graveyard.contains(&POT));
    assert!(d.players[0].hand.is_empty());
}

#[test]
fn change_of_heart_returns_control_in_the_end_phase() {
    let mut d = duel(&[CHANGE_OF_HEART]);
    place(&mut d, 1, 0, BEWD, Position::FaceUpAttack);
    activate(&mut d, CHANGE_OF_HEART, vec![CardRef::monster(1, 0)]);
    assert_eq!(d.players[0].monsters[2].as_ref().map(|m| m.card), Some(BEWD));
    assert_eq!(d.players[1].monster_count(), 0);
    d.apply(Action::NextPhase).unwrap(); // turn 1: Main 1 -> End
    assert_eq!(d.players[1].monsters[2].as_ref().map(|m| m.card), Some(BEWD));
    assert_eq!(d.players[0].monster_count(), 0);
}

#[test]
fn change_of_heart_tributes_go_to_the_owners_graveyard() {
    let mut d = duel(&[CHANGE_OF_HEART, SUMMONED_SKULL]);
    place(&mut d, 1, 0, BEWD, Position::FaceUpAttack);
    activate(&mut d, CHANGE_OF_HEART, vec![CardRef::monster(1, 0)]);
    d.apply(Action::NormalSummon { hand_idx: 0, tributes: vec![2] }).unwrap();
    assert!(d.players[1].graveyard.contains(&BEWD));
}

/// The results of the one coin toss among `ev`.
fn coin_results(ev: &[Event]) -> Vec<bool> {
    let tosses: Vec<&Vec<bool>> = ev
        .iter()
        .filter_map(|e| match e {
            Event::CoinToss { results, .. } => Some(results),
            _ => None,
        })
        .collect();
    assert_eq!(tosses.len(), 1, "one toss message: {ev:?}");
    tosses[0].clone()
}

/// A duel from `seed`, player 0 in Main Phase 1.
fn seeded(seed: u64) -> Duel {
    let (mut d, _) =
        Duel::new(db(), [vec![SILVER_FANG; 40], vec![SILVER_FANG; 40]], DuelConfig { seed, ..Default::default() }).unwrap();
    while d.phase != Phase::Main1 {
        d.apply(Action::NextPhase).unwrap();
    }
    d
}

#[test]
fn time_wizard_calls_the_coin_then_destroys_one_side() {
    let mut outcomes = [false; 2];
    for seed in 0..12 {
        let mut d = seeded(seed);
        place(&mut d, 0, 0, TIME_WIZARD, Position::FaceUpAttack);
        place(&mut d, 0, 1, CELTIC, Position::FaceUpAttack);
        place(&mut d, 1, 0, BEWD, Position::FaceUpAttack);
        let ev = d.apply(Action::Activate { source: CardRef::monster(0, 0), targets: vec![] }).unwrap();
        assert!(!ev.iter().any(|e| matches!(e, Event::CoinToss { .. })), "no toss before the call");
        assert_eq!(d.prompt().player, 0);
        assert_eq!(d.prompt().kind, PromptKind::CallCoin { card: TIME_WIZARD });
        assert_eq!(d.legal_actions(), vec![Action::CallCoin { heads: true }, Action::CallCoin { heads: false }]);
        let call = seed % 2 == 0;
        let ev = d.apply(Action::CallCoin { heads: call }).unwrap();
        assert!(ev.contains(&Event::CoinCalled { player: 0, heads: call }));
        let results = coin_results(&ev);
        assert_eq!(results.len(), 1);
        let right = results[0] == call;
        outcomes[right as usize] = true;
        if right {
            assert_eq!(d.players[1].monster_count(), 0);
            assert_eq!(d.players[0].monster_count(), 2);
        } else {
            assert_eq!(d.players[0].monster_count(), 0);
            assert_eq!(d.players[1].monster_count(), 1);
            assert_eq!(d.players[0].lp, 8000 - (500 + 1400) / 2);
        }
        assert!(d.chain().is_empty());
        assert_eq!(d.prompt().kind, PromptKind::Idle);
    }
    assert_eq!(outcomes, [true, true], "both a right and a wrong call came up");
}

#[test]
fn jirai_gumo_halves_its_controllers_lp_on_a_wrong_call() {
    let mut outcomes = [false; 2];
    for seed in 0..12 {
        let mut d = seeded(seed);
        place(&mut d, 0, 0, JIRAI_GUMO, Position::FaceUpAttack);
        to_battle(&mut d);
        let mut ev = d.apply(Action::Attack { attacker: 0, target: AttackTarget::Direct }).unwrap();
        while d.prompt().kind != (PromptKind::CallCoin { card: JIRAI_GUMO }) {
            ev = d.apply(Action::Pass).unwrap();
        }
        assert!(!ev.iter().any(|e| matches!(e, Event::CoinToss { .. })));
        let ev = d.apply(Action::CallCoin { heads: true }).unwrap();
        let right = coin_results(&ev)[0];
        outcomes[right as usize] = true;
        play_until(&mut d, |d| d.phase != Phase::Battle || d.players[1].lp < 8000);
        assert_eq!(d.players[0].lp, if right { 8000 } else { 4000 });
        assert_eq!(d.players[1].lp, 8000 - 2200, "the attack goes on either way");
    }
    assert_eq!(outcomes, [true, true]);
}

#[test]
fn barrel_dragon_tosses_three_coins_without_a_call() {
    let mut outcomes = [false; 2];
    for seed in 0..12 {
        let mut d = seeded(seed);
        place(&mut d, 0, 0, BARREL_DRAGON, Position::FaceUpAttack);
        place(&mut d, 1, 0, BEWD, Position::FaceUpAttack);
        let ev = d
            .apply(Action::Activate { source: CardRef::monster(0, 0), targets: vec![CardRef::monster(1, 0)] })
            .unwrap();
        assert_ne!(d.prompt().kind, PromptKind::CallCoin { card: BARREL_DRAGON });
        let results = coin_results(&ev);
        assert_eq!(results.len(), 3);
        let destroyed = results.iter().filter(|&&h| h).count() >= 2;
        outcomes[destroyed as usize] = true;
        assert_eq!(d.players[1].monster_count(), if destroyed { 0 } else { 1 });
    }
    assert_eq!(outcomes, [true, true]);
}

#[test]
fn a_called_toss_replays_the_same() {
    let mut d = seeded(5);
    place(&mut d, 0, 0, TIME_WIZARD, Position::FaceUpAttack);
    place(&mut d, 1, 0, BEWD, Position::FaceUpAttack);
    // Placed cards aren't in the record: replay from before them.
    let mut r = Duel::replay(db(), &d.record()).unwrap().0;
    place(&mut r, 0, 0, TIME_WIZARD, Position::FaceUpAttack);
    place(&mut r, 1, 0, BEWD, Position::FaceUpAttack);
    for x in [&mut d, &mut r] {
        x.apply(Action::Activate { source: CardRef::monster(0, 0), targets: vec![] }).unwrap();
        x.apply(Action::CallCoin { heads: false }).unwrap();
    }
    assert_eq!(serde_json::to_string(&d.players).unwrap(), serde_json::to_string(&r.players).unwrap());
    // The call is recorded as a step.
    assert!(d.record().steps.iter().any(|s| matches!(s, duel_core::engine::Step::Act(Action::CallCoin { heads: false }))));
}

#[test]
fn no_follow_up_effect_calls_a_coin() {
    let db = db();
    for id in db.ids() {
        for eff in &db.get(id).unwrap().effects {
            if eff.trigger == duel_core::effects::Trigger::FollowUp {
                assert!(!duel_core::effects::calls_coin(&eff.operation), "{id}: a follow-up can't stop for a call");
            }
        }
    }
}

#[test]
fn gate_guardian_is_summoned_by_tributing_the_three() {
    let mut d = duel(&[GATE_GUARDIAN]);
    assert!(!d.legal_actions().iter().any(|a| matches!(a, Action::NormalSummon { .. } | Action::SetMonster { .. })));
    place(&mut d, 0, 0, SANGA, Position::FaceUpAttack);
    place(&mut d, 0, 1, KAZEJIN, Position::FaceUpAttack);
    place(&mut d, 0, 2, SUIJIN, Position::FaceUpAttack);
    assert!(!d.legal_actions().iter().any(|a| matches!(a, Action::NormalSummon { .. })), "can't be Normal Summoned");
    let targets = vec![CardRef::monster(0, 0), CardRef::monster(0, 1), CardRef::monster(0, 2)];
    activate(&mut d, GATE_GUARDIAN, targets);
    assert_eq!(d.players[0].monsters.iter().flatten().map(|m| m.card).collect::<Vec<_>>(), vec![GATE_GUARDIAN]);
    assert_eq!(d.players[0].graveyard.len(), 3);
}

#[test]
fn cocoon_of_evolution_grows_into_great_moth() {
    let mut d = duel(&[COCOON, GREAT_MOTH]);
    place(&mut d, 0, 0, PETIT_MOTH, Position::FaceUpAttack);
    let petit = CardRef::monster(0, 0);
    activate(&mut d, COCOON, vec![petit]);
    assert_eq!(d.equips_of(petit).len(), 1);
    assert_eq!((d.atk(petit), d.def(petit)), (0, 2000));
    let moth = CardRef::hand(0, 0);
    assert!(!has_activation(&d, moth), "not yet");
    // Player 0's next Standby Phase counts one turn.
    play_until(&mut d, |d| d.turn == 3 && d.phase == Phase::Main1);
    let cocoon = d.equips_of(petit)[0].1;
    assert_eq!(d.field_card(cocoon).unwrap().counter, 1);
    d.players[0].spell_traps[cocoon.idx].as_mut().unwrap().counter = 4;
    let moth = CardRef::hand(0, d.players[0].hand.iter().position(|&c| c == GREAT_MOTH).unwrap());
    d.apply(Action::Activate { source: moth, targets: vec![petit] }).unwrap();
    assert!(d.players[0].monsters.iter().flatten().any(|m| m.card == GREAT_MOTH));
    assert!(d.players[0].graveyard.contains(&PETIT_MOTH));
}

#[test]
fn attribute_boosters_and_battleguards() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, HOSHININGEN, Position::FaceUpAttack);
    place(&mut d, 0, 1, CELTIC, Position::FaceUpAttack);
    place(&mut d, 1, 0, SUMMONED_SKULL, Position::FaceUpAttack);
    place(&mut d, 1, 1, BEWD, Position::FaceDownDefense);
    assert_eq!(d.atk(CardRef::monster(0, 0)), 1000, "LIGHT: itself too");
    assert_eq!(d.atk(CardRef::monster(0, 1)), 1400, "EARTH: no change");
    assert_eq!(d.atk(CardRef::monster(1, 0)), 2100, "DARK: -400 on both sides");

    let mut d = duel(&[]);
    place(&mut d, 0, 0, SWAMP, Position::FaceUpAttack);
    place(&mut d, 0, 1, LAVA, Position::FaceUpAttack);
    assert_eq!(d.atk(CardRef::monster(0, 0)), 1800 + 500);
    assert_eq!(d.atk(CardRef::monster(0, 1)), 1550 + 500);
}

#[test]
fn castle_of_dark_illusions_boosts_zombies_once_flipped() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, CASTLE, Position::FaceDownDefense);
    place(&mut d, 0, 1, ARMORED_ZOMBIE, Position::FaceUpAttack);
    assert_eq!(d.atk(CardRef::monster(0, 1)), 1500);
    d.apply(Action::FlipSummon { zone: 0 }).unwrap();
    assert_eq!(d.atk(CardRef::monster(0, 1)), 1700);
}

#[test]
fn mystic_lamp_attacks_directly_past_monsters() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, MYSTIC_LAMP, Position::FaceUpAttack);
    place(&mut d, 1, 0, BEWD, Position::FaceUpAttack);
    to_battle(&mut d);
    let direct = Action::Attack { attacker: 0, target: AttackTarget::Direct };
    assert!(d.legal_actions().contains(&direct));
    d.apply(direct).unwrap();
    play_until(&mut d, |d| d.prompt().kind == PromptKind::Idle);
    assert_eq!(d.players[1].lp, 8000 - 400);
}

#[test]
fn dark_elf_pays_to_attack() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, DARK_ELF, Position::FaceUpAttack);
    to_battle(&mut d);
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Direct }).unwrap();
    play_until(&mut d, |d| d.prompt().kind == PromptKind::Idle);
    assert_eq!(d.players[0].lp, 7000);
    assert_eq!(d.players[1].lp, 6000);
}

#[test]
fn ring_of_magnetism_draws_every_attack() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, BEWD, Position::FaceUpAttack);
    place(&mut d, 1, 0, CELTIC, Position::FaceUpAttack);
    place(&mut d, 1, 1, SILVER_FANG, Position::FaceUpAttack);
    d.players[1].spell_traps[0] = Some(FieldCard { equipped_to: Some(CardRef::monster(1, 1)), ..FieldCard::new(RING, Position::FaceUpAttack, 0) });
    assert_eq!(d.atk(CardRef::monster(1, 1)), 700);
    to_battle(&mut d);
    let attacks: Vec<Action> = d.legal_actions().into_iter().filter(|a| matches!(a, Action::Attack { .. })).collect();
    assert_eq!(attacks, vec![Action::Attack { attacker: 0, target: AttackTarget::Monster(1) }]);
}

fn damage_calc_window(d: &Duel, player: PlayerId) -> bool {
    let p = d.prompt();
    p.player == player && matches!(p.kind, PromptKind::Window { cause: WindowCause::DamageCalc { .. } })
}

fn kuriboh_in_hand(d: &Duel) -> CardRef {
    CardRef::hand(0, d.players[0].hand.iter().position(|&c| c == KURIBOH).unwrap())
}

#[test]
fn kuriboh_stops_the_battle_damage_at_damage_calculation() {
    let mut d = duel(&[KURIBOH]);
    set_card(&mut d, 0, 0, MIRROR_FORCE);
    place(&mut d, 0, 0, CELTIC, Position::FaceUpAttack);
    place(&mut d, 1, 0, BEWD, Position::FaceUpAttack);
    to_opponent_battle(&mut d);
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Monster(0) }).unwrap();
    // Not when the attack is declared: only Mirror Force is offered there.
    assert!(matches!(d.prompt().kind, PromptKind::Window { cause: WindowCause::Attack { .. } }));
    assert!(!has_activation(&d, kuriboh_in_hand(&d)));
    d.apply(Action::Pass).unwrap();
    assert!(damage_calc_window(&d, 0));
    assert!(!has_activation(&d, CardRef::spell_trap(0, 0)), "only damage-calculation effects");
    d.apply(Action::Activate { source: kuriboh_in_hand(&d), targets: vec![] }).unwrap();
    play_until(&mut d, |d| d.prompt().kind == PromptKind::Idle);
    assert!(d.players[0].graveyard.contains(&CELTIC));
    assert!(d.players[0].graveyard.contains(&KURIBOH));
    assert_eq!(d.players[0].lp, 8000);
}

#[test]
fn kuriboh_needs_battle_damage_to_stop() {
    let mut d = duel(&[KURIBOH]);
    place(&mut d, 0, 0, BEWD, Position::FaceUpDefense);
    place(&mut d, 1, 0, CELTIC, Position::FaceUpAttack);
    to_opponent_battle(&mut d);
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Monster(0) }).unwrap();
    assert!(!damage_calc_window(&d, 0), "no damage to take: no window");
    play_until(&mut d, |d| d.prompt().kind == PromptKind::Idle);
    assert!(d.players[0].hand.contains(&KURIBOH));
    assert_eq!(d.players[1].lp, 8000 - (2500 - 1400));
}

#[test]
fn kuriboh_only_works_in_the_opponents_turn() {
    let mut d = duel(&[KURIBOH]);
    place(&mut d, 0, 0, CELTIC, Position::FaceUpAttack);
    place(&mut d, 1, 0, BEWD, Position::FaceUpAttack);
    to_battle(&mut d);
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Monster(0) }).unwrap();
    assert!(!damage_calc_window(&d, 0));
    assert_eq!(d.players[0].lp, 8000 - (3000 - 1400));
    assert!(d.players[0].hand.contains(&KURIBOH));
}

#[test]
fn sanga_zeroes_the_attacker_at_damage_calculation() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, SANGA, Position::FaceUpAttack);
    place(&mut d, 1, 0, BEWD, Position::FaceUpAttack);
    to_opponent_battle(&mut d);
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Monster(0) }).unwrap();
    assert!(damage_calc_window(&d, 0));
    d.apply(Action::Activate { source: CardRef::monster(0, 0), targets: vec![] }).unwrap();
    play_until(&mut d, |d| d.prompt().kind == PromptKind::Idle);
    assert!(d.players[1].graveyard.contains(&BEWD));
    assert_eq!(d.players[1].lp, 8000 - 2600);
    assert!(d.players[0].monsters[0].as_ref().unwrap().used_once);
}

#[test]
fn set_kazejin_is_flipped_before_damage_calculation() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, KAZEJIN, Position::FaceDownDefense);
    place(&mut d, 1, 0, BEWD, Position::FaceUpAttack);
    to_opponent_battle(&mut d);
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Monster(0) }).unwrap();
    assert!(damage_calc_window(&d, 0));
    assert_eq!(d.players[0].monsters[0].as_ref().unwrap().position, Position::FaceUpDefense);
    d.apply(Action::Activate { source: CardRef::monster(0, 0), targets: vec![] }).unwrap();
    play_until(&mut d, |d| d.prompt().kind == PromptKind::Idle);
    assert!(d.players[0].monsters[0].is_some(), "Kazejin survives");
    assert_eq!(d.players[1].lp, 8000 - 2200, "0 ATK into 2200 DEF");
}

#[test]
fn suijin_works_once_while_face_up() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, SUIJIN, Position::FaceUpAttack);
    place(&mut d, 1, 0, BEWD, Position::FaceUpAttack);
    place(&mut d, 1, 1, BEWD, Position::FaceUpAttack);
    to_opponent_battle(&mut d);
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Monster(0) }).unwrap();
    d.apply(Action::Activate { source: CardRef::monster(0, 0), targets: vec![] }).unwrap();
    play_until(&mut d, |d| d.prompt().kind == PromptKind::Idle);
    assert!(d.players[0].monsters[0].is_some());
    d.apply(Action::Attack { attacker: 1, target: AttackTarget::Monster(0) }).unwrap();
    assert!(!damage_calc_window(&d, 0), "already used");
    assert!(d.players[0].monsters[0].is_none());
}

#[test]
fn kuriboh_chains_to_sanga_at_damage_calculation() {
    let mut d = duel(&[KURIBOH]);
    place(&mut d, 0, 0, SANGA, Position::FaceUpAttack);
    place(&mut d, 1, 0, BEWD, Position::FaceUpAttack);
    to_opponent_battle(&mut d);
    // A 3000 ATK attacker into Sanga (2600): Kuriboh and Sanga both fit.
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Monster(0) }).unwrap();
    assert!(damage_calc_window(&d, 0));
    assert!(has_activation(&d, kuriboh_in_hand(&d)));
    d.apply(Action::Activate { source: CardRef::monster(0, 0), targets: vec![] }).unwrap();
    // Player 1 has nothing, so the window comes back to player 0.
    assert_eq!(d.prompt().player, 0);
    assert!(matches!(d.prompt().kind, PromptKind::Window { cause: WindowCause::Chain }));
    d.apply(Action::Activate { source: kuriboh_in_hand(&d), targets: vec![] }).unwrap();
    play_until(&mut d, |d| d.prompt().kind == PromptKind::Idle);
    assert_eq!(d.chain().len(), 0);
    assert!(d.players[0].graveyard.contains(&KURIBOH));
    assert!(d.players[1].graveyard.contains(&BEWD));
    assert_eq!(d.players[0].lp, 8000);
}

#[test]
fn mirror_force_destroys_attack_position_attackers() {
    let mut d = duel(&[]);
    set_card(&mut d, 0, 0, MIRROR_FORCE);
    place(&mut d, 1, 0, BEWD, Position::FaceUpAttack);
    place(&mut d, 1, 1, SUMMONED_SKULL, Position::FaceUpAttack);
    place(&mut d, 1, 2, CELTIC, Position::FaceUpDefense);
    to_opponent_battle(&mut d);
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Direct }).unwrap();
    d.apply(Action::Activate { source: CardRef::spell_trap(0, 0), targets: vec![] }).unwrap();
    play_until(&mut d, |d| d.prompt().kind == PromptKind::Idle);
    assert_eq!(d.players[1].monster_count(), 1, "the Defense Position monster stays");
    assert_eq!(d.players[0].lp, 8000);
}

#[test]
fn big_eye_reorders_the_top_of_the_deck() {
    let mut d = duel(&[]);
    d.players[0].deck = vec![1, 2, 3, 4, 5, 6].into_iter().map(|i| [BEWD, CELTIC, SILVER_FANG, POT, DARK_HOLE, KURIBOH][i - 1]).collect();
    place(&mut d, 0, 0, BIG_EYE, Position::FaceDownDefense);
    d.apply(Action::FlipSummon { zone: 0 }).unwrap();
    assert!(matches!(d.prompt().kind, PromptKind::ChooseTargets { .. }));
    let deck = |i| CardRef::new(0, state::Location::Deck, i);
    // Pot of Greed (index 3) on top, then Kuriboh (index 5).
    d.apply(Action::Activate { source: CardRef::monster(0, 0), targets: vec![deck(3), deck(5)] }).unwrap();
    assert_eq!(d.players[0].deck, vec![BEWD, CELTIC, SILVER_FANG, DARK_HOLE, KURIBOH, POT]);
}

#[test]
fn share_the_pain_lets_the_opponent_choose() {
    let mut d = duel(&[SHARE_THE_PAIN]);
    place(&mut d, 0, 0, CELTIC, Position::FaceUpAttack);
    place(&mut d, 1, 0, BEWD, Position::FaceUpAttack);
    place(&mut d, 1, 1, SILVER_FANG, Position::FaceUpAttack);
    activate(&mut d, SHARE_THE_PAIN, vec![CardRef::monster(0, 0)]);
    let p = d.prompt();
    assert_eq!(p.player, 1);
    assert!(matches!(p.kind, PromptKind::ChooseTargets { .. }));
    let src = match p.kind {
        PromptKind::ChooseTargets { source } => source,
        _ => unreachable!(),
    };
    d.apply(Action::Activate { source: src, targets: vec![CardRef::monster(1, 1)] }).unwrap();
    assert_eq!(d.players[1].monsters[0].as_ref().map(|m| m.card), Some(BEWD));
    assert!(d.players[1].graveyard.contains(&SILVER_FANG));
    assert!(d.players[0].graveyard.contains(&CELTIC));
    assert_eq!(d.prompt().kind, PromptKind::Idle);
}

#[test]
fn fake_trap_takes_the_hit_for_the_other_traps() {
    let mut d = duel(&[HEAVY_STORM]);
    set_card(&mut d, 1, 0, FAKE_TRAP);
    set_card(&mut d, 1, 1, TRAP_HOLE);
    activate(&mut d, HEAVY_STORM, vec![]);
    assert_eq!(d.prompt().player, 1);
    d.apply(Action::Activate { source: CardRef::spell_trap(1, 0), targets: vec![] }).unwrap();
    play_until(&mut d, |d| d.prompt().kind == PromptKind::Idle);
    assert_eq!(d.card_at(CardRef::spell_trap(1, 1)), Some(TRAP_HOLE));
    assert!(d.players[1].graveyard.contains(&FAKE_TRAP));
}

#[test]
fn fake_trap_reveals_and_stays_until_the_chain_ends() {
    let mut d = duel(&[HEAVY_STORM]);
    set_card(&mut d, 1, 0, FAKE_TRAP);
    set_card(&mut d, 1, 1, TRAP_HOLE);
    activate(&mut d, HEAVY_STORM, vec![]);
    // Player 0 has no answer, so the chain resolves right away.
    let ev = d.apply(Action::Activate { source: CardRef::spell_trap(1, 0), targets: vec![] }).unwrap();
    assert!(ev.iter().any(|e| matches!(e, Event::Revealed { card, .. } if *card == TRAP_HOLE)));
    // Fake Trap resolves first but is still there when Heavy Storm resolves,
    // and is destroyed in Trap Hole's place (not sent to the GY on resolving).
    assert!(!ev.iter().any(|e| matches!(e, Event::SentToGrave { card, .. } if *card == FAKE_TRAP)));
    let destroyed: Vec<CardId> = ev
        .iter()
        .filter_map(|e| match e {
            Event::Destroyed { player: 1, card, .. } => Some(*card),
            _ => None,
        })
        .collect();
    assert_eq!(destroyed, vec![FAKE_TRAP]);
    assert_eq!(d.card_at(CardRef::spell_trap(1, 1)), Some(TRAP_HOLE));
    assert_eq!(d.card_at(CardRef::spell_trap(1, 0)), None);
}

#[test]
fn fake_trap_needs_another_trap_to_protect() {
    let mut d = duel(&[HEAVY_STORM]);
    set_card(&mut d, 1, 0, FAKE_TRAP);
    activate(&mut d, HEAVY_STORM, vec![]);
    assert!(!has_activation(&d, CardRef::spell_trap(1, 0)));
}

#[test]
fn a_negated_fake_trap_protects_nothing() {
    let mut d = duel(&[HEAVY_STORM]);
    set_card(&mut d, 0, 0, SEVEN_TOOLS);
    set_card(&mut d, 1, 0, FAKE_TRAP);
    set_card(&mut d, 1, 1, TRAP_HOLE);
    activate(&mut d, HEAVY_STORM, vec![]);
    d.apply(Action::Activate { source: CardRef::spell_trap(1, 0), targets: vec![] }).unwrap();
    assert_eq!(d.prompt().player, 0);
    d.apply(Action::Activate { source: CardRef::spell_trap(0, 0), targets: vec![] }).unwrap();
    play_until(&mut d, |d| d.prompt().kind == PromptKind::Idle);
    assert!(d.players[1].graveyard.contains(&FAKE_TRAP));
    assert!(d.players[1].graveyard.contains(&TRAP_HOLE));
}

#[test]
fn fake_trap_only_replaces_for_the_chain_it_answered() {
    let mut d = duel(&[HEAVY_STORM, HEAVY_STORM]);
    set_card(&mut d, 1, 0, FAKE_TRAP);
    set_card(&mut d, 1, 1, TRAP_HOLE);
    activate(&mut d, HEAVY_STORM, vec![]);
    d.apply(Action::Activate { source: CardRef::spell_trap(1, 0), targets: vec![] }).unwrap();
    play_until(&mut d, |d| d.prompt().kind == PromptKind::Idle);
    assert_eq!(d.card_at(CardRef::spell_trap(1, 1)), Some(TRAP_HOLE));
    activate(&mut d, HEAVY_STORM, vec![]);
    play_until(&mut d, |d| d.prompt().kind == PromptKind::Idle);
    assert!(d.players[1].graveyard.contains(&TRAP_HOLE));
}

#[test]
fn the_unhappy_maiden_ends_the_battle_phase() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, BEWD, Position::FaceUpAttack);
    place(&mut d, 0, 1, CELTIC, Position::FaceUpAttack);
    place(&mut d, 1, 0, UNHAPPY_MAIDEN, Position::FaceUpAttack);
    to_battle(&mut d);
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Monster(0) }).unwrap();
    play_until(&mut d, |d| d.prompt().kind == PromptKind::Idle);
    assert_eq!(d.phase, Phase::Main2);
}

#[test]
fn sword_of_deep_seated_goes_back_on_top_of_the_deck() {
    let mut d = duel(&[SWORD_DEEP, HEAVY_STORM]);
    place(&mut d, 0, 0, CELTIC, Position::FaceUpAttack);
    activate(&mut d, SWORD_DEEP, vec![CardRef::monster(0, 0)]);
    assert_eq!(d.atk(CardRef::monster(0, 0)), 1900);
    activate(&mut d, HEAVY_STORM, vec![]);
    assert_eq!(d.players[0].deck.last(), Some(&SWORD_DEEP));
    assert_eq!(d.atk(CardRef::monster(0, 0)), 1400);
}

#[test]
fn thunder_dragon_searches_two_copies() {
    let mut d = duel(&[THUNDER_DRAGON]);
    d.players[0].deck.extend([THUNDER_DRAGON, THUNDER_DRAGON]);
    let n = d.players[0].deck.len();
    let deck = |i| CardRef::new(0, state::Location::Deck, i);
    activate(&mut d, THUNDER_DRAGON, vec![deck(n - 1), deck(n - 2)]);
    assert_eq!(d.players[0].hand, vec![THUNDER_DRAGON, THUNDER_DRAGON]);
    assert_eq!(d.players[0].graveyard, vec![THUNDER_DRAGON]);
}

#[test]
fn yado_karu_puts_cards_under_the_deck() {
    let mut d = duel(&[POT]);
    let mut yado = FieldCard::new(YADO_KARU, Position::FaceUpAttack, 0);
    yado.placed_turn = 0;
    d.players[0].monsters[0] = Some(yado);
    d.apply(Action::ChangePosition { zone: 0 }).unwrap();
    assert!(matches!(d.prompt().kind, PromptKind::ChooseTargets { .. }));
    d.apply(Action::Activate { source: CardRef::monster(0, 0), targets: vec![CardRef::hand(0, 0)] }).unwrap();
    play_until(&mut d, |d| d.prompt().kind == PromptKind::Idle);
    assert_eq!(d.players[0].deck.first(), Some(&POT));
    assert!(d.players[0].hand.is_empty());
}

#[test]
fn a_replayed_mrd_duel_matches() {
    let db = db();
    let ai = RuleAgent::load(concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/data/ai/basic.json")).unwrap();
    let pool = db.ids_in_set("mrd");
    let deck: Vec<CardId> = pool.iter().copied().filter(|&id| !db.get(id).unwrap().is_extra_deck()).take(40).collect();
    let extra = db.extra_deck_from(pool.iter().copied());
    for seed in 0..20 {
        let cfg = DuelConfig { seed, max_turns: Some(30), extra: [extra.clone(), extra.clone()], ..Default::default() };
        let (mut d, _) = Duel::new(db.clone(), [deck.clone(), deck.clone()], cfg).unwrap();
        let mut agents = [ai.clone(), ai.clone()];
        let mut steps = 0;
        while !d.is_over() {
            let legal = d.legal_actions();
            assert!(!legal.is_empty(), "seed {seed}: stuck at {:?}", d.prompt());
            let a = agents[d.prompt().player].choose(&d, &legal);
            d.apply(a).unwrap();
            steps += 1;
            assert!(steps < 20_000, "seed {seed}: no end");
        }
        let (r, _) = Duel::replay(db.clone(), &d.record()).unwrap();
        assert_eq!(r.result, d.result);
        assert_eq!(r.players[0].lp, d.players[0].lp);
    }
}

// ------------------------------------------- Solemn Judgment / Horn of Heaven

fn summoning(r: CardRef) -> PromptKind {
    PromptKind::Window { cause: WindowCause::Summoning(r) }
}

#[test]
fn solemn_judgment_negates_a_normal_summon_before_it_succeeds() {
    let mut d = duel(&[CELTIC]);
    set_card(&mut d, 1, 0, SOLEMN);
    set_card(&mut d, 1, 1, TRAP_HOLE);
    d.apply(Action::NormalSummon { hand_idx: 0, tributes: vec![] }).unwrap();
    let r = CardRef::monster(0, 2);
    assert_eq!(d.prompt(), Prompt { player: 1, kind: summoning(r) });
    assert!(has_activation(&d, CardRef::spell_trap(1, 0)));
    assert!(!has_activation(&d, CardRef::spell_trap(1, 1)), "Trap Hole needs a summon that succeeded");
    d.apply(Action::Activate { source: CardRef::spell_trap(1, 0), targets: vec![] }).unwrap();
    assert_eq!(d.prompt().kind, PromptKind::Idle, "no Trap Hole window: the summon never happened");
    assert!(d.players[0].monsters[2].is_none());
    assert!(d.players[0].graveyard.contains(&CELTIC));
    assert!(d.players[1].graveyard.contains(&SOLEMN));
    assert_eq!(d.players[1].lp, 4000);
    assert!(d.players[0].normal_summoned_this_turn, "the Normal Summon was still used");
    assert!(d.players[1].spell_traps[1].is_some(), "Trap Hole stays set");
}

#[test]
fn solemn_judgment_negates_a_flip_summon_and_its_flip_effect() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, MAN_EATER, Position::FaceDownDefense);
    place(&mut d, 1, 0, BEWD, Position::FaceUpAttack);
    set_card(&mut d, 1, 0, SOLEMN);
    d.apply(Action::FlipSummon { zone: 0 }).unwrap();
    assert_eq!(d.prompt(), Prompt { player: 1, kind: summoning(CardRef::monster(0, 0)) });
    d.apply(Action::Activate { source: CardRef::spell_trap(1, 0), targets: vec![] }).unwrap();
    assert_eq!(d.prompt().kind, PromptKind::Idle, "Man-Eater Bug's flip effect never starts");
    assert!(d.players[0].graveyard.contains(&MAN_EATER));
    assert!(d.players[1].monsters[0].is_some(), "Blue-Eyes survives");
}

#[test]
fn horn_of_heaven_tributes_one_of_your_monsters() {
    // With no monster to tribute, Horn can't be used: no window opens.
    let mut d = duel(&[CELTIC]);
    set_card(&mut d, 1, 0, HORN);
    d.apply(Action::NormalSummon { hand_idx: 0, tributes: vec![] }).unwrap();
    assert_eq!(d.prompt().kind, PromptKind::Idle);
    assert!(d.players[0].monsters[2].is_some());

    let mut d = duel(&[CELTIC]);
    set_card(&mut d, 1, 0, HORN);
    place(&mut d, 1, 0, SILVER_FANG, Position::FaceDownDefense);
    d.apply(Action::NormalSummon { hand_idx: 0, tributes: vec![] }).unwrap();
    assert_eq!(d.prompt(), Prompt { player: 1, kind: summoning(CardRef::monster(0, 2)) });
    let horn = Action::Activate { source: CardRef::spell_trap(1, 0), targets: vec![CardRef::monster(1, 0)] };
    assert_eq!(d.legal_actions(), vec![Action::Pass, horn.clone()]);
    d.apply(horn).unwrap();
    assert_eq!(d.prompt().kind, PromptKind::Idle);
    assert!(d.players[0].graveyard.contains(&CELTIC));
    assert!(d.players[1].graveyard.contains(&SILVER_FANG));
    assert!(d.players[1].monsters[0].is_none());
}

#[test]
fn horn_of_heaven_on_your_own_summon_cant_tribute_the_summoned_monster() {
    let mut d = duel(&[CELTIC]);
    set_card(&mut d, 0, 0, HORN);
    d.apply(Action::NormalSummon { hand_idx: 0, tributes: vec![] }).unwrap();
    assert_eq!(d.prompt().kind, PromptKind::Idle, "Celtic itself can't be tributed");

    let mut d = duel(&[CELTIC]);
    set_card(&mut d, 0, 0, HORN);
    place(&mut d, 0, 0, SILVER_FANG, Position::FaceUpAttack);
    d.apply(Action::NormalSummon { hand_idx: 0, tributes: vec![] }).unwrap();
    // The summoning player is asked first.
    assert_eq!(d.prompt(), Prompt { player: 0, kind: summoning(CardRef::monster(0, 2)) });
    let horn = Action::Activate { source: CardRef::spell_trap(0, 0), targets: vec![CardRef::monster(0, 0)] };
    assert_eq!(d.legal_actions(), vec![Action::Pass, horn]);
}

#[test]
fn seven_tools_answers_solemn_and_the_summon_succeeds() {
    let mut d = duel(&[CELTIC]);
    set_card(&mut d, 0, 0, SEVEN_TOOLS);
    set_card(&mut d, 1, 0, SOLEMN);
    set_card(&mut d, 1, 1, TRAP_HOLE);
    d.apply(Action::NormalSummon { hand_idx: 0, tributes: vec![] }).unwrap();
    d.apply(Action::Activate { source: CardRef::spell_trap(1, 0), targets: vec![] }).unwrap();
    assert_eq!(d.prompt().player, 0);
    d.apply(Action::Activate { source: CardRef::spell_trap(0, 0), targets: vec![] }).unwrap();
    // Solemn is negated, so Celtic is summoned: now Trap Hole can answer.
    let r = CardRef::monster(0, 2);
    assert_eq!(d.card_at(r), Some(CELTIC));
    assert_eq!(d.prompt(), Prompt { player: 1, kind: PromptKind::Window { cause: WindowCause::Summon(r) } });
    assert!(has_activation(&d, CardRef::spell_trap(1, 1)));
    assert_eq!((d.players[0].lp, d.players[1].lp), (7000, 4000));
    assert!(d.players[1].graveyard.contains(&SOLEMN));
}

#[test]
fn solemn_negates_monster_reborn_but_not_the_summon_it_makes() {
    // Solemn can't negate a summon made by a resolving effect.
    let mut d = duel(&[REBORN]);
    d.players[0].graveyard.push(BEWD);
    set_card(&mut d, 1, 0, SOLEMN);
    activate(&mut d, REBORN, vec![CardRef::grave(0, 0)]);
    assert_eq!(d.prompt().player, 1);
    d.apply(Action::Pass).unwrap();
    assert_eq!(d.prompt().kind, PromptKind::Idle);
    assert_eq!(d.card_at(CardRef::monster(0, 2)), Some(BEWD));
    assert!(d.players[1].spell_traps[0].is_some(), "Solemn is still set");

    // It negates Monster Reborn's activation instead.
    let mut d = duel(&[REBORN]);
    d.players[0].graveyard.push(BEWD);
    set_card(&mut d, 1, 0, SOLEMN);
    activate(&mut d, REBORN, vec![CardRef::grave(0, 0)]);
    d.apply(Action::Activate { source: CardRef::spell_trap(1, 0), targets: vec![] }).unwrap();
    play_until(&mut d, |d| d.prompt().kind == PromptKind::Idle);
    assert!(d.players[0].monsters.iter().all(Option::is_none));
    assert!(d.players[0].graveyard.contains(&REBORN));
    assert!(d.players[0].graveyard.contains(&BEWD));
}

#[test]
fn solemn_answers_its_owners_own_spell_in_full_chain_but_not_a_monster_effect() {
    // Smart chain: player 0 isn't asked to chain to their own Pot of Greed.
    let mut d = duel(&[POT]);
    set_card(&mut d, 0, 0, SOLEMN);
    activate(&mut d, POT, vec![]);
    assert_eq!(d.prompt().kind, PromptKind::Idle);
    assert_eq!(d.players[0].hand.len(), 2, "Pot of Greed resolved");

    // Full chain (held A): player 1 has nothing, then player 0 may chain.
    let mut d = duel(&[POT]);
    set_card(&mut d, 0, 0, SOLEMN);
    d.set_full_chain(0, true);
    activate(&mut d, POT, vec![]);
    assert_eq!(d.prompt().player, 0);
    d.apply(Action::Activate { source: CardRef::spell_trap(0, 0), targets: vec![] }).unwrap();
    play_until(&mut d, |d| d.prompt().kind == PromptKind::Idle);
    assert_eq!(d.players[0].lp, 4000);
    assert!(d.players[0].hand.is_empty(), "Pot of Greed drew nothing");

    let mut d = duel(&[]);
    place(&mut d, 0, 0, CATAPULT, Position::FaceUpAttack);
    place(&mut d, 0, 1, BEWD, Position::FaceUpAttack);
    set_card(&mut d, 1, 0, SOLEMN);
    d.apply(Action::Activate { source: CardRef::monster(0, 0), targets: vec![CardRef::monster(0, 1)] }).unwrap();
    assert_eq!(d.prompt().kind, PromptKind::Idle, "a monster effect isn't a card activation");
    assert_eq!(d.players[1].lp, 8000 - 1500);
}

#[test]
fn solemn_negates_a_summoning_procedure() {
    let mut d = duel(&[GREAT_MOTH]);
    place(&mut d, 0, 0, PETIT_MOTH, Position::FaceUpAttack);
    let petit = CardRef::monster(0, 0);
    let mut cocoon = FieldCard::new(COCOON, Position::FaceUpAttack, 0);
    cocoon.equipped_to = Some(petit);
    cocoon.counter = 4;
    d.players[0].spell_traps[0] = Some(cocoon);
    set_card(&mut d, 1, 0, SOLEMN);
    d.apply(Action::Activate { source: CardRef::hand(0, 0), targets: vec![petit] }).unwrap();
    assert!(matches!(d.prompt().kind, PromptKind::Window { cause: WindowCause::Summoning(_) }));
    assert_eq!(d.prompt().player, 1);
    d.apply(Action::Activate { source: CardRef::spell_trap(1, 0), targets: vec![] }).unwrap();
    assert_eq!(d.prompt().kind, PromptKind::Idle);
    assert!(d.players[0].monsters.iter().all(Option::is_none));
    assert!(d.players[0].graveyard.contains(&GREAT_MOTH));
    assert!(d.players[0].graveyard.contains(&PETIT_MOTH));
}

#[test]
fn magic_jammer_and_seven_tools_chain_to_your_own_cards_only_in_full_chain() {
    let jammer_ready = |full: bool| {
        let mut d = duel(&[POT, SILVER_FANG]);
        set_card(&mut d, 0, 0, MAGIC_JAMMER);
        d.set_full_chain(0, full);
        activate(&mut d, POT, vec![]);
        d.prompt().player == 0 && has_activation(&d, CardRef::spell_trap(0, 0))
    };
    assert!(!jammer_ready(false));
    assert!(jammer_ready(true));

    // Seven Tools on your own Trap, in full chain.
    let mut d = duel(&[]);
    set_card(&mut d, 0, 0, SEVEN_TOOLS);
    set_card(&mut d, 0, 1, TWO_PRONGED);
    place(&mut d, 0, 0, CELTIC, Position::FaceUpAttack);
    place(&mut d, 0, 1, SILVER_FANG, Position::FaceUpAttack);
    place(&mut d, 1, 0, BEWD, Position::FaceUpAttack);
    d.turn = 3;
    d.set_full_chain(0, true);
    let two = d
        .legal_actions()
        .into_iter()
        .find(|a| matches!(a, Action::Activate { source, .. } if *source == CardRef::spell_trap(0, 1)))
        .unwrap();
    d.apply(two).unwrap();
    // Player 1 passes (or has nothing); player 0 can answer their own Trap.
    if d.prompt().player == 1 {
        d.apply(Action::Pass).unwrap();
    }
    assert_eq!(d.prompt().player, 0);
    assert!(has_activation(&d, CardRef::spell_trap(0, 0)));
    d.apply(Action::Activate { source: CardRef::spell_trap(0, 0), targets: vec![] }).unwrap();
    play_until(&mut d, |d| d.prompt().kind == PromptKind::Idle);
    assert_eq!(d.players[0].lp, 7000);
    assert!(d.players[0].graveyard.contains(&TWO_PRONGED));
    assert!(d.players[1].monsters[0].is_some(), "Two-Pronged Attack was negated");
}


fn reborn_target_refs(d: &Duel) -> Vec<Vec<CardRef>> {
    let reborn = CardRef::hand(0, d.players[0].hand.iter().position(|&c| c == REBORN).unwrap());
    d.legal_actions()
        .into_iter()
        .filter_map(|a| match a {
            Action::Activate { source, targets } if source == reborn => Some(targets),
            _ => None,
        })
        .collect()
}

#[test]
fn harpie_lady_sisters_revive_only_after_elegant_egotist() {
    let mut d = duel(&[REBORN]);
    d.players[0].graveyard = vec![HARPIE_SISTERS];
    assert!(reborn_target_refs(&d).is_empty(), "never properly summoned");

    let mut d = duel(&[EGOTIST, DARK_HOLE, REBORN]);
    d.players[0].deck.push(HARPIE_SISTERS);
    place(&mut d, 0, 0, HARPIE_LADY, Position::FaceUpAttack);
    let deck_idx = d.players[0].deck.len() - 1;
    activate(&mut d, EGOTIST, vec![CardRef::new(0, Location::Deck, deck_idx)]);
    play_until(&mut d, |d| d.prompt().kind == PromptKind::Idle);
    assert!(d.players[0].monsters.iter().flatten().any(|m| m.card == HARPIE_SISTERS && m.proper));
    activate(&mut d, DARK_HOLE, vec![]);
    play_until(&mut d, |d| d.prompt().kind == PromptKind::Idle);
    let gy = d.players[0].graveyard.iter().position(|&c| c == HARPIE_SISTERS).unwrap();
    assert!(reborn_target_refs(&d).contains(&vec![CardRef::grave(0, gy)]));
}

#[test]
fn gate_guardian_is_revivable_after_its_own_summon() {
    let mut d = duel(&[GATE_GUARDIAN, DARK_HOLE, REBORN]);
    place(&mut d, 0, 0, SANGA, Position::FaceUpAttack);
    place(&mut d, 0, 1, KAZEJIN, Position::FaceUpAttack);
    place(&mut d, 0, 2, SUIJIN, Position::FaceUpAttack);
    let targets = vec![CardRef::monster(0, 0), CardRef::monster(0, 1), CardRef::monster(0, 2)];
    activate(&mut d, GATE_GUARDIAN, targets);
    activate(&mut d, DARK_HOLE, vec![]);
    play_until(&mut d, |d| d.prompt().kind == PromptKind::Idle);
    assert!(d.players[0].graveyard.contains(&GATE_GUARDIAN));
    let gy = d.players[0].graveyard.iter().position(|&c| c == GATE_GUARDIAN).unwrap();
    assert!(reborn_target_refs(&d).contains(&vec![CardRef::grave(0, gy)]));
}
