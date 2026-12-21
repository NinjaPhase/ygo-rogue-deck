//! OCG Booster 5 as YGOScript: `core/scripts/series1/booster5/booster5.ygo`.
//! Beyond Vol.7: `summoned_by == monster_reborn` and
//! `send_to_graveyard(<filter>)` in `continuous:` (Call of Darkness), and
//! `negate(trap)` that leaves its own card alone (Royal Decree).

use duel_core::engine::PromptKind;
use duel_core::state::FieldCard;
use duel_core::*;

const DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/data/cards");

const MYSTERIOUS_PUPPETEER: CardId = 54098121;
const TRAP_MASTER: CardId = 46461247;
const MACHINE_KING: CardId = 46700124;
const NEEDLE_BALL: CardId = 94230224;
const DRAGON_SEEKER: CardId = 28563545;
const NEEDLE_WORM: CardId = 81843628;
const MORPHING_JAR: CardId = 33508719;
const CALL_OF_DARKNESS: CardId = 78637313;
const JUST_DESSERTS: CardId = 24068492;
const ROYAL_DECREE: CardId = 51452091;

const SILVER_FANG: CardId = 90357090; // beast, 1200 ATK
const CANNON_SOLDIER: CardId = 11384280; // Machine
const BLUE_EYES: CardId = 89631139; // Dragon
const MYSTICAL_ELF: CardId = 15025844; // Spellcaster
const SUMMONED_SKULL: CardId = 70781052;
const MONSTER_REBORN: CardId = 83764718;
const TRAP_HOLE: CardId = 4206964;
const GRAVITY_BIND: CardId = 85742772;
const DARK_HOLE: CardId = 53129443;
const POT_OF_GREED: CardId = 55144522;
const DE_SPELL: CardId = 19159413;

fn db() -> CardDb {
    let mut db = CardDb::load(format!("{DIR}/cards.db")).unwrap();
    db.load_scripts_from(DIR).unwrap();
    db
}

/// Player 0 in Main Phase 1 of turn 1 holding `hand`; both Decks are
/// Silver Fangs; player 1's hand is empty.
fn duel(hand: &[CardId]) -> Duel {
    let (mut d, _) = Duel::new(db(), [vec![SILVER_FANG; 40], vec![SILVER_FANG; 40]], DuelConfig::default()).unwrap();
    d.players[0].hand = hand.to_vec().into();
    d.players[1].hand.clear();
    while d.phase != Phase::Main1 {
        d.apply(Action::NextPhase).unwrap();
    }
    d
}

fn place(d: &mut Duel, p: PlayerId, zone: usize, id: CardId, pos: Position) {
    d.players[p].monsters[zone] = Some(FieldCard::new(id, pos, 0));
}

fn set_st(d: &mut Duel, p: PlayerId, zone: usize, id: CardId) {
    d.players[p].spell_traps[zone] = Some(FieldCard::new(id, Position::FaceDownDefense, 0));
}

fn face_up_st(d: &mut Duel, p: PlayerId, zone: usize, id: CardId) {
    d.players[p].spell_traps[zone] = Some(FieldCard::new(id, Position::FaceUpAttack, 0));
}

fn monster(d: &Duel, p: PlayerId, z: usize) -> Option<CardId> {
    d.players[p].monsters[z].as_ref().map(|m| m.card)
}

fn hand_ref(d: &Duel, p: PlayerId, id: CardId) -> CardRef {
    CardRef::hand(p, d.players[p].hand.iter().position(|&c| c == id).unwrap())
}

fn options_at(d: &Duel, source: CardRef) -> Vec<Vec<CardRef>> {
    d.legal_actions()
        .into_iter()
        .filter_map(|a| match a {
            Action::Activate { source: s, targets } if s == source => Some(targets),
            _ => None,
        })
        .collect()
}

fn activate(d: &mut Duel, id: CardId, targets: Vec<CardRef>) {
    let source = hand_ref(d, 0, id);
    d.apply(Action::Activate { source, targets }).unwrap();
}

/// Pass every open window, answer yes to a question, take the first of a
/// pick; stop at anything else (a trigger waiting).
fn run(d: &mut Duel) {
    for _ in 0..200 {
        match d.prompt().kind {
            PromptKind::Window { .. } => {
                d.apply(Action::Pass).unwrap();
            }
            PromptKind::Ask { .. } => {
                d.apply(Action::Answer { yes: true }).unwrap();
            }
            PromptKind::Pick { .. } => {
                let pick = d.legal_actions().into_iter().find(|a| matches!(a, Action::Pick { .. })).unwrap();
                d.apply(pick).unwrap();
            }
            _ => return,
        }
    }
    panic!("the duel never settled");
}

/// The trigger waiting, if any: activate it with its first choice.
fn use_trigger(d: &mut Duel) -> bool {
    let PromptKind::ChooseTargets { source } = d.prompt().kind else { return false };
    let targets = options_at(d, source).into_iter().next().unwrap_or_default();
    d.apply(Action::Activate { source, targets }).unwrap();
    run(d);
    true
}

#[test]
fn booster5s_cards_load() {
    let db = db();
    for id in [MYSTERIOUS_PUPPETEER, TRAP_MASTER, MACHINE_KING, NEEDLE_BALL, DRAGON_SEEKER, NEEDLE_WORM, MORPHING_JAR] {
        assert_eq!(db.get(id).unwrap().effects.len(), 1, "{id}");
    }
    for id in [CALL_OF_DARKNESS, JUST_DESSERTS, ROYAL_DECREE] {
        assert!(!db.get(id).unwrap().effects.is_empty(), "{id}");
    }
}

#[test]
fn mysterious_puppeteer_gains_500_for_each_normal_or_flip_summon() {
    let mut d = duel(&[SILVER_FANG]);
    place(&mut d, 1, 0, MYSTERIOUS_PUPPETEER, Position::FaceUpAttack);
    place(&mut d, 0, 0, SILVER_FANG, Position::FaceDownDefense);
    d.apply(Action::NormalSummon { hand_idx: 0, tributes: vec![] }).unwrap();
    run(&mut d);
    assert!(use_trigger(&mut d), "its trigger, for their opponent's summon");
    assert_eq!(d.players[1].lp, 8500, "its controller gains, whoever summoned");
    assert_eq!(d.players[0].lp, 8000);
    // A Flip Summon counts.
    d.apply(Action::FlipSummon { zone: 0 }).unwrap();
    run(&mut d);
    assert!(use_trigger(&mut d), "a Flip Summon too");
    assert_eq!(d.players[1].lp, 9000);
}

#[test]
fn machine_king_gains_100_for_each_machine_on_the_field() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, MACHINE_KING, Position::FaceUpAttack);
    assert_eq!(d.atk(CardRef::monster(0, 0)), 2300, "itself");
    place(&mut d, 0, 1, CANNON_SOLDIER, Position::FaceUpAttack);
    place(&mut d, 1, 0, CANNON_SOLDIER, Position::FaceUpAttack);
    place(&mut d, 1, 1, SILVER_FANG, Position::FaceUpAttack);
    assert_eq!(d.atk(CardRef::monster(0, 0)), 2500, "either side's Machines");
}

#[test]
fn dragon_seeker_destroys_a_face_up_dragon_on_the_field() {
    let mut d = duel(&[DRAGON_SEEKER]);
    place(&mut d, 0, 0, BLUE_EYES, Position::FaceUpAttack);
    place(&mut d, 0, 1, MYSTICAL_ELF, Position::FaceUpAttack);
    place(&mut d, 1, 0, SILVER_FANG, Position::FaceUpAttack);
    // Level 6: Mystical Elf is Tributed, the Dragon stays.
    d.apply(Action::NormalSummon { hand_idx: 0, tributes: vec![1] }).unwrap();
    run(&mut d);
    assert!(use_trigger(&mut d));
    assert_eq!(monster(&d, 0, 0), None, "even its own Dragon");
    assert!(d.players[0].graveyard.contains(&BLUE_EYES));
    assert_eq!(monster(&d, 1, 0), Some(SILVER_FANG));
}

#[test]
fn trap_master_destroys_a_set_trap_and_leaves_a_set_spell() {
    // A Set Trap: seen, destroyed.
    let mut d = duel(&[]);
    place(&mut d, 0, 0, TRAP_MASTER, Position::FaceDownDefense);
    set_st(&mut d, 1, 0, TRAP_HOLE);
    set_st(&mut d, 1, 1, POT_OF_GREED);
    d.apply(Action::FlipSummon { zone: 0 }).unwrap();
    run(&mut d);
    let PromptKind::ChooseTargets { source } = d.prompt().kind else { panic!("its FLIP effect") };
    let options = options_at(&d, source);
    assert!(options.contains(&vec![CardRef::spell_trap(1, 0)]) && options.contains(&vec![CardRef::spell_trap(1, 1)]));
    d.apply(Action::Activate { source, targets: vec![CardRef::spell_trap(1, 0)] }).unwrap();
    run(&mut d);
    assert!(d.players[1].spell_traps[0].is_none());
    assert!(d.players[1].graveyard.contains(&TRAP_HOLE));

    // A Set Spell: seen, and back where it was.
    let mut d = duel(&[]);
    place(&mut d, 0, 0, TRAP_MASTER, Position::FaceDownDefense);
    set_st(&mut d, 1, 1, POT_OF_GREED);
    d.apply(Action::FlipSummon { zone: 0 }).unwrap();
    run(&mut d);
    let PromptKind::ChooseTargets { source } = d.prompt().kind else { panic!("its FLIP effect") };
    d.apply(Action::Activate { source, targets: vec![CardRef::spell_trap(1, 1)] }).unwrap();
    run(&mut d);
    let back = d.players[1].spell_traps[1].as_ref().expect("still there");
    assert_eq!(back.card, POT_OF_GREED);
    assert!(!back.position.is_face_up(), "still Set");
}

#[test]
fn trap_master_cannot_pick_a_face_up_spell() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, TRAP_MASTER, Position::FaceDownDefense);
    face_up_st(&mut d, 1, 0, DE_SPELL);
    set_st(&mut d, 1, 1, TRAP_HOLE);
    d.apply(Action::FlipSummon { zone: 0 }).unwrap();
    run(&mut d);
    let PromptKind::ChooseTargets { source } = d.prompt().kind else { panic!("its FLIP effect") };
    let options = options_at(&d, source);
    assert!(!options.contains(&vec![CardRef::spell_trap(1, 0)]));
    assert!(options.contains(&vec![CardRef::spell_trap(1, 1)]));
}

#[test]
fn needle_ball_pays_2000_lp_for_1000_damage() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, NEEDLE_BALL, Position::FaceDownDefense);
    d.apply(Action::FlipSummon { zone: 0 }).unwrap();
    run(&mut d);
    assert!(use_trigger(&mut d));
    assert_eq!(d.players[0].lp, 6000);
    assert_eq!(d.players[1].lp, 7000);
}

#[test]
fn needle_ball_cannot_be_paid_for_with_too_little_lp() {
    let mut d = duel(&[]);
    d.players[0].lp = 1500;
    place(&mut d, 0, 0, NEEDLE_BALL, Position::FaceDownDefense);
    d.apply(Action::FlipSummon { zone: 0 }).unwrap();
    run(&mut d);
    assert!(!matches!(d.prompt().kind, PromptKind::ChooseTargets { .. }), "it can't be paid for: no trigger");
    assert_eq!((d.players[0].lp, d.players[1].lp), (1500, 8000));
}

#[test]
fn needle_worm_sends_the_top_5_of_their_deck() {
    let mut d = duel(&[]);
    d.players[1].deck = vec![SILVER_FANG, SILVER_FANG, SILVER_FANG, BLUE_EYES, SUMMONED_SKULL, CANNON_SOLDIER, SILVER_FANG, SILVER_FANG].into();
    place(&mut d, 0, 0, NEEDLE_WORM, Position::FaceDownDefense);
    d.apply(Action::FlipSummon { zone: 0 }).unwrap();
    run(&mut d);
    use_trigger(&mut d);
    assert_eq!(d.players[1].deck, vec![SILVER_FANG, SILVER_FANG, SILVER_FANG], "the top is the last");
    assert_eq!(d.players[1].graveyard.len(), 5);
    assert!(d.players[1].graveyard.contains(&BLUE_EYES));
    assert!(d.players[0].graveyard.is_empty());
}

#[test]
fn needle_worm_sends_as_many_as_there_are() {
    let mut d = duel(&[]);
    d.players[1].deck = vec![BLUE_EYES, SILVER_FANG].into();
    place(&mut d, 0, 0, NEEDLE_WORM, Position::FaceDownDefense);
    d.apply(Action::FlipSummon { zone: 0 }).unwrap();
    run(&mut d);
    use_trigger(&mut d);
    assert!(d.players[1].deck.is_empty());
    assert_eq!(d.players[1].graveyard.len(), 2);
}

#[test]
fn morphing_jar_discards_both_hands_and_draws_5_each() {
    let mut d = duel(&[BLUE_EYES, SUMMONED_SKULL]);
    d.players[1].hand = vec![CANNON_SOLDIER, DARK_HOLE, POT_OF_GREED].into();
    place(&mut d, 0, 0, MORPHING_JAR, Position::FaceDownDefense);
    d.apply(Action::FlipSummon { zone: 0 }).unwrap();
    run(&mut d);
    use_trigger(&mut d);
    assert_eq!(d.players[0].hand.len(), 5);
    assert_eq!(d.players[1].hand.len(), 5);
    assert!(d.players[0].hand.iter().chain(&d.players[1].hand).all(|&c| c == SILVER_FANG), "the old hands are gone");
    assert!(d.players[0].graveyard.contains(&BLUE_EYES) && d.players[0].graveyard.contains(&SUMMONED_SKULL));
    assert_eq!(d.players[1].graveyard.len(), 3);
}

#[test]
fn just_desserts_deals_500_for_each_monster_they_control() {
    let mut d = duel(&[]);
    place(&mut d, 1, 0, SILVER_FANG, Position::FaceUpAttack);
    place(&mut d, 1, 1, SILVER_FANG, Position::FaceDownDefense);
    place(&mut d, 1, 2, BLUE_EYES, Position::FaceUpAttack);
    place(&mut d, 0, 0, SILVER_FANG, Position::FaceUpAttack);
    set_st(&mut d, 0, 0, JUST_DESSERTS);
    let source = CardRef::spell_trap(0, 0);
    assert!(!options_at(&d, source).is_empty(), "Set on an earlier turn");
    d.apply(Action::Activate { source, targets: vec![] }).unwrap();
    run(&mut d);
    assert_eq!(d.players[1].lp, 8000 - 1500);
    assert_eq!(d.players[0].lp, 8000);
}

#[test]
fn royal_decree_negates_other_traps_but_not_itself() {
    let mut d = duel(&[]);
    face_up_st(&mut d, 1, 0, ROYAL_DECREE);
    face_up_st(&mut d, 1, 1, GRAVITY_BIND);
    face_up_st(&mut d, 0, 0, DE_SPELL);
    assert!(!d.negated_at(CardRef::spell_trap(1, 0)), "not itself");
    assert!(d.negated_at(CardRef::spell_trap(1, 1)), "either side's other Traps");
    assert!(!d.negated_at(CardRef::spell_trap(0, 0)), "a Spell is not a Trap");
}

#[test]
fn royal_decree_negates_a_trap_that_resolves() {
    let mut d = duel(&[]);
    face_up_st(&mut d, 1, 0, ROYAL_DECREE);
    set_st(&mut d, 1, 1, TRAP_HOLE);
    place(&mut d, 0, 0, SILVER_FANG, Position::FaceUpAttack);
    // Trap Hole answers a Normal Summon with 1000 or more ATK.
    d.players[0].hand = vec![SUMMONED_SKULL].into();
    d.apply(Action::NormalSummon { hand_idx: 0, tributes: vec![0] }).unwrap();
    let hole = CardRef::spell_trap(1, 1);
    if !options_at(&d, hole).is_empty() {
        d.apply(Action::Activate { source: hole, targets: options_at(&d, hole).remove(0) }).unwrap();
    }
    run(&mut d);
    assert!(d.players[0].monsters.iter().flatten().any(|m| m.card == SUMMONED_SKULL), "Trap Hole destroyed nothing");
}

#[test]
fn call_of_darkness_sends_a_monster_reborn_monster_to_the_graveyard() {
    let mut d = duel(&[MONSTER_REBORN]);
    d.players[0].graveyard = vec![BLUE_EYES].into();
    set_st(&mut d, 1, 0, CALL_OF_DARKNESS);
    activate(&mut d, MONSTER_REBORN, vec![CardRef::grave(0, 0)]);
    assert_eq!(d.prompt().player, 1);
    let call = CardRef::spell_trap(1, 0);
    assert!(!options_at(&d, call).is_empty(), "it answers Monster Reborn");
    d.apply(Action::Activate { source: call, targets: vec![] }).unwrap();
    run(&mut d);
    assert_eq!(d.players[0].monster_count(), 0, "sent to the GY");
    assert!(d.players[0].graveyard.contains(&BLUE_EYES));
}

#[test]
fn call_of_darkness_leaves_other_special_summons_alone() {
    let mut d = duel(&[]);
    face_up_st(&mut d, 1, 0, CALL_OF_DARKNESS);
    place(&mut d, 0, 0, BLUE_EYES, Position::FaceUpAttack);
    d.players[0].monsters[0].as_mut().unwrap().special = true;
    d.players[0].monsters[0].as_mut().unwrap().summoned_by = Some(DARK_HOLE);
    d.apply(Action::NextPhase).unwrap();
    run(&mut d);
    assert_eq!(monster(&d, 0, 0), Some(BLUE_EYES));
}

#[test]
fn monster_reborn_cannot_be_activated_while_call_of_darkness_is_face_up() {
    let mut d = duel(&[MONSTER_REBORN]);
    d.players[0].graveyard = vec![BLUE_EYES].into();
    assert!(!options_at(&d, hand_ref(&d, 0, MONSTER_REBORN)).is_empty(), "it can, without it");
    face_up_st(&mut d, 1, 0, CALL_OF_DARKNESS);
    assert!(options_at(&d, hand_ref(&d, 0, MONSTER_REBORN)).is_empty());
    // Either player's.
    let mut d = duel(&[]);
    d.players[1].hand = vec![MONSTER_REBORN].into();
    face_up_st(&mut d, 0, 0, CALL_OF_DARKNESS);
    assert!(options_at(&d, hand_ref(&d, 1, MONSTER_REBORN)).is_empty());
}
