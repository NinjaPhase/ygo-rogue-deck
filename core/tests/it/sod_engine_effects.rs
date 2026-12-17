//! Soul of the Duelist card effects that needed engine features (the "LV"
//! monsters, Level Up!, Muko, Greed ...), against the real card database.

use duel_core::action::AttackTarget;
use duel_core::engine::PromptKind;
use duel_core::state::FieldCard;
use duel_core::*;

const DB_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/data/cards/cards.db");

// Cards from earlier sets.
const SILVER_FANG: CardId = 90357090; // EARTH beast 1200/800, Normal
const CELTIC: CardId = 91152256; // EARTH warrior 1400/1200, Normal
const BEWD: CardId = 89631139; // 3000/2500, Normal
const DARK_HOLE: CardId = 53129443;
const POT: CardId = 55144522;
const POLYMERIZATION: CardId = 24094653;
const WODAN: CardId = 42883273; // 900/1200, +100/+100 per face-up Plant
const FIREGRASS: CardId = 53293545; // Plant, Normal
const RAIMEI: CardId = 56260110; // 300 damage
const CHANGE_OF_HEART: CardId = 4031928;
const SKULL_MARINER: CardId = 5265750; // WATER
const OJAMA_GREEN: CardId = 12482652;
const OJAMA_YELLOW: CardId = 42941100;
const OJAMA_BLACK: CardId = 79335209;

// Soul of the Duelist.
const ULTIMATE_INSECT_LV1: CardId = 49441499;
const HORUS_LV4: CardId = 75830094; // 1600/1000
const HORUS_LV6: CardId = 11224103; // 2300/1600
const HORUS_LV8: CardId = 48229808; // 3000/1800
const DARK_MIMIC_LV1: CardId = 74713516;
const DARK_MIMIC_LV3: CardId = 1102515; // 1000/1000
const MYSTIC_SWORDSMAN_LV2: CardId = 47507260; // 900/0
const MYSTIC_SWORDSMAN_LV4: CardId = 74591968;
const ARMED_DRAGON_LV3: CardId = 980973; // 1200/900
const ARMED_DRAGON_LV5: CardId = 46384672; // 2400/1700
const ARMED_DRAGON_LV7: CardId = 73879377;
const GOBLIN_CALLIGRAPHER: CardId = 12057781; // 400/400, Normal
const ELEMENT_SOLDIER: CardId = 66712593;
const MALICE_DOLL: CardId = 72657739; // 1600/1700
const NINJA_SASUKE: CardId = 4041838; // Ninja Grandmaster Sasuke, 1800/1000
const OJAMA_KING: CardId = 90140980;
const HAMMER_SHOT: CardId = 26412047;
const LEVEL_UP: CardId = 25290459;
const ECTOPLASMER: CardId = 97342942;
const GRAVEYARD_4TH_DIM: CardId = 88089103;
const ABSOLUTE_END: CardId = 27744077;
const NINJITSU_DECOY: CardId = 89628781;
const ENERVATING_MIST: CardId = 26022485;
const GREED: CardId = 89405199;
const MUKO: CardId = 80863132;
const GORGONS_EYE: CardId = 52648457;
const HALLOWED_LIFE_BARRIER: CardId = 88789641;

fn db() -> CardDb {
    CardDb::load(DB_PATH).unwrap()
}

/// Player 0 in Main Phase 1 of turn 1 holding `hand`; decks of Silver Fang
/// with `deck` (player 0's) at the bottom.
fn duel_with(hand: &[CardId], deck: &[CardId]) -> Duel {
    let mut mine = deck.to_vec();
    mine.extend(vec![SILVER_FANG; 40 - deck.len()]);
    let (mut d, _) = Duel::new(db(), [mine, vec![SILVER_FANG; 40]], DuelConfig::default()).unwrap();
    d.players[0].hand = hand.to_vec();
    while d.phase != Phase::Main1 {
        d.apply(Action::NextPhase).unwrap();
    }
    d
}

fn duel(hand: &[CardId]) -> Duel {
    duel_with(hand, &[])
}

fn place(d: &mut Duel, p: PlayerId, zone: usize, id: CardId, pos: Position) {
    d.players[p].monsters[zone] = Some(FieldCard::new(id, pos, 0));
}

/// A card set face-down in a Spell & Trap Zone before this turn.
fn set_card(d: &mut Duel, p: PlayerId, zone: usize, id: CardId) {
    d.players[p].spell_traps[zone] = Some(FieldCard::new(id, Position::FaceDownDefense, 0));
}

/// A face-up Continuous card in a Spell & Trap Zone.
fn face_up(d: &mut Duel, p: PlayerId, zone: usize, id: CardId) {
    d.players[p].spell_traps[zone] = Some(FieldCard::new(id, Position::FaceUpAttack, 0));
}

fn hand_ref(d: &Duel, p: PlayerId, id: CardId) -> CardRef {
    CardRef::hand(p, d.players[p].hand.iter().position(|&c| c == id).unwrap())
}

fn activate(d: &mut Duel, id: CardId, targets: Vec<CardRef>) -> Vec<Event> {
    let source = hand_ref(d, 0, id);
    d.apply(Action::Activate { source, targets }).unwrap()
}

fn has_activation(d: &Duel, source: CardRef) -> bool {
    d.legal_actions().iter().any(|a| matches!(a, Action::Activate { source: s, .. } if *s == source))
}

/// Use the first way offered to activate `source`.
fn use_at(d: &mut Duel, source: CardRef) -> Vec<Event> {
    let a = d
        .legal_actions()
        .into_iter()
        .find(|a| matches!(a, Action::Activate { source: s, .. } if *s == source))
        .unwrap_or_else(|| panic!("{source:?} can't be used: {:?}", d.legal_actions()));
    d.apply(a).unwrap()
}

/// The targets offered for activating `source`.
fn options(d: &Duel, source: CardRef) -> Vec<Vec<CardRef>> {
    d.legal_actions()
        .into_iter()
        .filter_map(|a| match a {
            Action::Activate { source: s, targets } if s == source => Some(targets),
            _ => None,
        })
        .collect()
}

fn idle(d: &Duel) -> bool {
    d.prompt().kind == PromptKind::Idle
}

/// The cards offered by the pick asked now.
fn picks(d: &Duel) -> Vec<CardRef> {
    d.legal_actions()
        .into_iter()
        .filter_map(|a| match a {
            Action::Pick { card } => Some(card),
            _ => None,
        })
        .collect()
}

/// Resolve what is going on: pass every window, take the first pick and
/// declaration offered, until the duel is idle.
fn resolve(d: &mut Duel) -> Vec<Event> {
    let mut ev = Vec::new();
    for _ in 0..100 {
        if idle(d) {
            return ev;
        }
        let a = match d.prompt().kind {
            PromptKind::Pick { .. } => Action::Pick { card: picks(d)[0] },
            PromptKind::Declare { .. } => d.legal_actions()[0].clone(),
            _ => Action::Pass,
        };
        ev.extend(d.apply(a).unwrap());
    }
    panic!("never settled");
}

/// Play on (passing every window, ending every turn) until `stop` holds.
fn play_until(d: &mut Duel, stop: impl Fn(&Duel) -> bool) -> Vec<Event> {
    let mut ev = Vec::new();
    for _ in 0..500 {
        if stop(d) {
            return ev;
        }
        let legal = d.legal_actions();
        let a = [Action::Pass, Action::NextPhase, Action::EndTurn]
            .into_iter()
            .find(|a| legal.contains(a))
            .or_else(|| legal.first().cloned())
            .expect("something to do");
        ev.extend(d.apply(a).unwrap());
    }
    panic!("never got there");
}

/// Play on to `phase` of turn `turn`.
fn to(d: &mut Duel, turn: u32, phase: Phase) {
    play_until(d, |d| d.turn == turn && d.phase == phase && d.prompt().player == d.turn_player);
}

fn monsters(d: &Duel, p: PlayerId) -> Vec<CardId> {
    d.players[p].monsters.iter().flatten().map(|m| m.card).collect()
}

fn attack(d: &mut Duel, attacker: usize, target: AttackTarget) {
    d.apply(Action::Attack { attacker, target }).unwrap();
    resolve(d);
}

const M0: fn(usize) -> CardRef = |z| CardRef::monster(0, z);
const M1: fn(usize) -> CardRef = |z| CardRef::monster(1, z);

// ------------------------------------------------------------- LV monsters

#[test]
fn armed_dragon_lv3_levels_up_in_the_standby_phase() {
    let mut d = duel_with(&[], &[ARMED_DRAGON_LV5]);
    place(&mut d, 0, 0, ARMED_DRAGON_LV3, Position::FaceUpAttack);
    play_until(&mut d, |d| d.turn == 3 && has_activation(d, M0(0)));
    assert_eq!(d.phase, Phase::Standby);
    use_at(&mut d, M0(0));
    resolve(&mut d);
    assert_eq!(monsters(&d, 0), vec![ARMED_DRAGON_LV5]);
    assert!(d.players[0].graveyard.contains(&ARMED_DRAGON_LV3));
}

#[test]
fn an_lv_monster_with_nothing_to_become_does_nothing() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, ARMED_DRAGON_LV3, Position::FaceUpAttack);
    to(&mut d, 3, Phase::Main1);
    assert_eq!(monsters(&d, 0), vec![ARMED_DRAGON_LV3]);
}

#[test]
fn horus_lv4_levels_up_only_after_destroying_a_monster() {
    for kill in [true, false] {
        let mut d = duel_with(&[], &[HORUS_LV6]);
        to(&mut d, 3, Phase::Main1);
        place(&mut d, 0, 0, HORUS_LV4, Position::FaceUpAttack);
        if kill {
            place(&mut d, 1, 0, SILVER_FANG, Position::FaceUpAttack);
        }
        d.apply(Action::NextPhase).unwrap();
        resolve(&mut d);
        if kill {
            attack(&mut d, 0, AttackTarget::Monster(0));
            assert!(monsters(&d, 1).is_empty());
        }
        let offered = play_until(&mut d, |d| d.turn > 3 || has_activation(d, M0(0)));
        let _ = offered;
        assert_eq!(d.turn == 3, kill, "only after a kill");
        if kill {
            assert_eq!(d.phase, Phase::End);
            use_at(&mut d, M0(0));
            resolve(&mut d);
            assert_eq!(monsters(&d, 0), vec![HORUS_LV6]);
        }
    }
}

#[test]
fn horus_lv8_negates_and_destroys_a_spell() {
    let mut d = duel(&[DARK_HOLE]);
    place(&mut d, 1, 0, HORUS_LV8, Position::FaceUpAttack);
    place(&mut d, 0, 0, CELTIC, Position::FaceUpAttack);
    activate(&mut d, DARK_HOLE, vec![]);
    assert!(has_activation(&d, M1(0)));
    use_at(&mut d, M1(0));
    resolve(&mut d);
    assert_eq!(monsters(&d, 1), vec![HORUS_LV8]);
    assert_eq!(monsters(&d, 0), vec![CELTIC]);
    assert!(d.players[0].graveyard.contains(&DARK_HOLE));
}

#[test]
fn horus_lv8_cant_be_normal_summoned_or_revived() {
    let d = duel(&[HORUS_LV8, HORUS_LV4]);
    let summons: Vec<Action> =
        d.legal_actions().into_iter().filter(|a| matches!(a, Action::NormalSummon { .. } | Action::SetMonster { .. })).collect();
    assert!(summons.iter().all(|a| matches!(a, Action::NormalSummon { hand_idx: 1, .. } | Action::SetMonster { hand_idx: 1, .. })));
}

#[test]
fn horus_lv6_ignores_spells() {
    let mut d = duel(&[DARK_HOLE]);
    place(&mut d, 1, 0, HORUS_LV6, Position::FaceUpAttack);
    place(&mut d, 1, 1, CELTIC, Position::FaceUpAttack);
    activate(&mut d, DARK_HOLE, vec![]);
    resolve(&mut d);
    assert_eq!(monsters(&d, 1), vec![HORUS_LV6]);
}

#[test]
fn ultimate_insect_lv1_ignores_spells() {
    let mut d = duel(&[DARK_HOLE]);
    place(&mut d, 1, 0, ULTIMATE_INSECT_LV1, Position::FaceUpAttack);
    activate(&mut d, DARK_HOLE, vec![]);
    resolve(&mut d);
    assert_eq!(monsters(&d, 1), vec![ULTIMATE_INSECT_LV1]);
}

/// Dark Mimic LV3 at Monster Zone 0 attacks Celtic Guardian and is
/// destroyed: the cards player 0 drew for it.
fn mimic_draws(summoned_by_lv1: bool) -> usize {
    let mut d = duel_with(&[], &[DARK_MIMIC_LV3]);
    // Summoned by LV1, it lands in the first free zone (the center).
    let zone = if summoned_by_lv1 { 2 } else { 0 };
    if summoned_by_lv1 {
        place(&mut d, 0, 0, DARK_MIMIC_LV1, Position::FaceUpAttack);
        play_until(&mut d, |d| d.turn == 3 && has_activation(d, M0(0)));
        use_at(&mut d, M0(0));
        resolve(&mut d);
        assert_eq!(monsters(&d, 0), vec![DARK_MIMIC_LV3]);
        assert_eq!(d.players[0].monsters[zone].as_ref().unwrap().card, DARK_MIMIC_LV3);
        to(&mut d, 3, Phase::Main1);
    } else {
        to(&mut d, 3, Phase::Main1);
        place(&mut d, 0, 0, DARK_MIMIC_LV3, Position::FaceUpAttack);
    }
    place(&mut d, 1, 0, CELTIC, Position::FaceUpAttack);
    d.apply(Action::NextPhase).unwrap();
    resolve(&mut d);
    let hand = d.players[0].hand.len();
    attack(&mut d, zone, AttackTarget::Monster(0));
    assert!(monsters(&d, 0).is_empty());
    d.players[0].hand.len() - hand
}

#[test]
fn dark_mimic_lv3_draws_two_when_dark_mimic_lv1_summoned_it() {
    assert_eq!(mimic_draws(true), 2);
    assert_eq!(mimic_draws(false), 1);
}

#[test]
fn dark_mimic_lv1_draws_when_flipped() {
    let mut d = duel(&[]);
    to(&mut d, 3, Phase::Main1);
    place(&mut d, 0, 0, DARK_MIMIC_LV1, Position::FaceDownDefense);
    let hand = d.players[0].hand.len();
    d.apply(Action::FlipSummon { zone: 0 }).unwrap();
    resolve(&mut d);
    assert_eq!(d.players[0].hand.len(), hand + 1);
}

#[test]
fn mystic_swordsman_lv4_can_be_set_but_not_summoned() {
    let d = duel(&[MYSTIC_SWORDSMAN_LV4]);
    let legal = d.legal_actions();
    assert!(legal.iter().any(|a| matches!(a, Action::SetMonster { hand_idx: 0, .. })));
    assert!(!legal.iter().any(|a| matches!(a, Action::NormalSummon { hand_idx: 0, .. })));
}

#[test]
fn mystic_swordsman_lv2_destroys_a_face_down_monster() {
    let mut d = duel(&[]);
    to(&mut d, 3, Phase::Main1);
    place(&mut d, 0, 0, MYSTIC_SWORDSMAN_LV2, Position::FaceUpAttack);
    place(&mut d, 1, 0, BEWD, Position::FaceDownDefense);
    d.apply(Action::NextPhase).unwrap();
    resolve(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    assert!(monsters(&d, 1).is_empty());
    assert_eq!(monsters(&d, 0), vec![MYSTIC_SWORDSMAN_LV2]);
}

#[test]
fn mystic_swordsman_lv2_levels_up_after_a_battle_kill() {
    let mut d = duel_with(&[], &[MYSTIC_SWORDSMAN_LV4]);
    to(&mut d, 3, Phase::Main1);
    place(&mut d, 0, 0, MYSTIC_SWORDSMAN_LV2, Position::FaceUpAttack);
    place(&mut d, 1, 0, GOBLIN_CALLIGRAPHER, Position::FaceUpAttack);
    d.apply(Action::NextPhase).unwrap();
    resolve(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    assert!(monsters(&d, 1).is_empty());
    play_until(&mut d, |d| d.turn > 3 || has_activation(d, M0(0)));
    assert_eq!(d.turn, 3);
    use_at(&mut d, M0(0));
    resolve(&mut d);
    assert_eq!(monsters(&d, 0), vec![MYSTIC_SWORDSMAN_LV4]);
}

#[test]
fn armed_dragon_lv5_destroys_a_monster_no_stronger_than_the_one_sent() {
    let mut d = duel(&[SILVER_FANG]);
    place(&mut d, 0, 0, ARMED_DRAGON_LV5, Position::FaceUpAttack);
    place(&mut d, 1, 0, CELTIC, Position::FaceUpAttack); // 1400
    place(&mut d, 1, 1, SILVER_FANG, Position::FaceUpAttack); // 1200
    assert_eq!(options(&d, M0(0)), vec![vec![CardRef::hand(0, 0), M1(1)]]);
    use_at(&mut d, M0(0));
    resolve(&mut d);
    assert_eq!(monsters(&d, 1), vec![CELTIC]);
    assert!(d.players[0].hand.is_empty());
}

#[test]
fn armed_dragon_lv7_destroys_every_monster_no_stronger_than_the_one_sent() {
    let mut d = duel(&[CELTIC]);
    place(&mut d, 0, 0, ARMED_DRAGON_LV7, Position::FaceUpAttack);
    place(&mut d, 1, 0, CELTIC, Position::FaceUpAttack);
    place(&mut d, 1, 1, SILVER_FANG, Position::FaceUpAttack);
    place(&mut d, 1, 2, BEWD, Position::FaceUpAttack);
    use_at(&mut d, M0(0));
    resolve(&mut d);
    assert_eq!(monsters(&d, 1), vec![BEWD]);
}

#[test]
fn level_up_summons_the_monster_the_sent_one_lists() {
    let mut d = duel_with(&[LEVEL_UP], &[HORUS_LV6, HORUS_LV8]);
    place(&mut d, 0, 0, HORUS_LV6, Position::FaceUpAttack);
    place(&mut d, 0, 1, SILVER_FANG, Position::FaceUpAttack);
    // Only LV monsters can be sent.
    assert_eq!(options(&d, hand_ref(&d, 0, LEVEL_UP)), vec![vec![M0(0)]]);
    activate(&mut d, LEVEL_UP, vec![M0(0)]);
    resolve(&mut d);
    // Horus LV8 ignores its Summoning condition.
    assert_eq!(monsters(&d, 0), vec![SILVER_FANG, HORUS_LV8]);
    assert!(d.players[0].deck.contains(&HORUS_LV6), "not the copy sent");
}

#[test]
fn the_graveyard_in_the_fourth_dimension_returns_two_lv_monsters() {
    let mut d = duel(&[GRAVEYARD_4TH_DIM]);
    d.players[0].graveyard = vec![HORUS_LV4, SILVER_FANG, ARMED_DRAGON_LV3];
    let deck = d.players[0].deck.len();
    let g = |i| CardRef::grave(0, i);
    assert_eq!(options(&d, hand_ref(&d, 0, GRAVEYARD_4TH_DIM)), vec![vec![g(0), g(2)]]);
    activate(&mut d, GRAVEYARD_4TH_DIM, vec![g(0), g(2)]);
    resolve(&mut d);
    assert_eq!(d.players[0].deck.len(), deck + 2);
    assert_eq!(d.players[0].graveyard, vec![SILVER_FANG, GRAVEYARD_4TH_DIM]);
}

// --------------------------------------------------------- other monsters

#[test]
fn ojama_king_locks_three_of_the_opponents_zones() {
    let mut d = duel(&[POLYMERIZATION, OJAMA_GREEN, OJAMA_YELLOW, OJAMA_BLACK]);
    d.players[0].extra = vec![OJAMA_KING];
    let fusion = vec![CardRef::extra(0, 0), CardRef::hand(0, 1), CardRef::hand(0, 2), CardRef::hand(0, 3)];
    d.apply(Action::Activate { source: CardRef::hand(0, 0), targets: fusion }).unwrap();
    resolve(&mut d);
    assert_eq!(monsters(&d, 0), vec![OJAMA_KING]);
    assert_eq!(d.players[1].locked_zones.len(), 3, "{:?}", d.players[1].locked_zones);
    assert!(d.players[0].locked_zones.is_empty());
}

#[test]
fn ojama_king_may_lock_fewer_zones() {
    let mut d = duel(&[POLYMERIZATION, OJAMA_GREEN, OJAMA_YELLOW, OJAMA_BLACK]);
    d.players[0].extra = vec![OJAMA_KING];
    for z in 0..4 {
        place(&mut d, 1, z, SILVER_FANG, Position::FaceUpAttack);
    }
    let fusion = vec![CardRef::extra(0, 0), CardRef::hand(0, 1), CardRef::hand(0, 2), CardRef::hand(0, 3)];
    d.apply(Action::Activate { source: CardRef::hand(0, 0), targets: fusion }).unwrap();
    resolve(&mut d);
    // One zone is free, so one is locked: an occupied one may be chosen,
    // and its monster stays.
    assert_eq!(d.players[1].locked_zones.len(), 1, "{:?}", d.players[1].locked_zones);
    assert_eq!(monsters(&d, 1).len(), 4);
}

#[test]
fn malice_doll_comes_back_after_ectoplasmer_tributes_it() {
    let mut d = duel(&[]);
    face_up(&mut d, 0, 0, ECTOPLASMER);
    place(&mut d, 0, 0, MALICE_DOLL, Position::FaceUpAttack);
    to(&mut d, 2, Phase::Main1);
    assert!(monsters(&d, 0).is_empty());
    assert_eq!(d.players[1].lp, 8000 - 800);
    to(&mut d, 3, Phase::Main1);
    assert_eq!(monsters(&d, 0), vec![MALICE_DOLL]);
}

#[test]
fn malice_doll_stays_in_the_graveyard_after_dark_hole() {
    let mut d = duel(&[DARK_HOLE]);
    place(&mut d, 0, 0, MALICE_DOLL, Position::FaceUpAttack);
    activate(&mut d, DARK_HOLE, vec![]);
    resolve(&mut d);
    to(&mut d, 3, Phase::Main1);
    assert!(monsters(&d, 0).is_empty());
}

// ------------------------------------------------------------------ spells

#[test]
fn hammer_shot_destroys_the_strongest_attack_position_monster() {
    let mut d = duel(&[HAMMER_SHOT]);
    place(&mut d, 0, 0, CELTIC, Position::FaceUpAttack);
    place(&mut d, 1, 0, BEWD, Position::FaceUpDefense);
    place(&mut d, 1, 1, SILVER_FANG, Position::FaceUpAttack);
    activate(&mut d, HAMMER_SHOT, vec![]);
    resolve(&mut d);
    assert!(monsters(&d, 0).is_empty(), "Celtic has the highest ATK in Attack Position");
    assert_eq!(monsters(&d, 1), vec![BEWD, SILVER_FANG]);
}

#[test]
fn hammer_shot_lets_you_choose_between_ties() {
    let mut d = duel(&[HAMMER_SHOT]);
    place(&mut d, 0, 0, CELTIC, Position::FaceUpAttack);
    place(&mut d, 1, 0, CELTIC, Position::FaceUpAttack);
    place(&mut d, 1, 1, SILVER_FANG, Position::FaceUpAttack);
    activate(&mut d, HAMMER_SHOT, vec![]);
    play_until(&mut d, |d| matches!(d.prompt().kind, PromptKind::Pick { .. }));
    let mut offered = picks(&d);
    offered.sort_by_key(|r| (r.player, r.idx));
    assert_eq!(offered, vec![M0(0), M1(0)]);
    d.apply(Action::Pick { card: M1(0) }).unwrap();
    resolve(&mut d);
    assert_eq!(monsters(&d, 0), vec![CELTIC]);
    assert_eq!(monsters(&d, 1), vec![SILVER_FANG]);
}

#[test]
fn ectoplasmer_makes_the_turn_player_tribute_for_damage() {
    let mut d = duel(&[]);
    face_up(&mut d, 0, 0, ECTOPLASMER);
    place(&mut d, 0, 0, CELTIC, Position::FaceUpAttack);
    place(&mut d, 1, 0, BEWD, Position::FaceUpAttack);
    // Our End Phase: Celtic goes, 700 to them.
    to(&mut d, 2, Phase::Main1);
    assert!(monsters(&d, 0).is_empty());
    assert_eq!(d.players[1].lp, 8000 - 700);
    // Their End Phase: the Blue-Eyes goes, 1500 to us.
    to(&mut d, 3, Phase::Main1);
    assert!(monsters(&d, 1).is_empty());
    assert_eq!(d.players[0].lp, 8000 - 1500);
}

// ------------------------------------------------------------------- traps

#[test]
fn absolute_end_turns_attacks_into_direct_attacks() {
    let mut d = duel(&[]);
    set_card(&mut d, 0, 0, ABSOLUTE_END);
    place(&mut d, 0, 0, BEWD, Position::FaceUpAttack);
    to(&mut d, 2, Phase::Main1);
    place(&mut d, 1, 0, CELTIC, Position::FaceUpAttack);
    let declare = Action::Attack { attacker: 0, target: AttackTarget::Monster(0) };
    play_until(&mut d, |d| d.legal_actions().contains(&declare));
    d.apply(declare).unwrap();
    // We answer the attack.
    play_until(&mut d, |d| d.prompt().player == 0 && has_activation(d, CardRef::spell_trap(0, 0)));
    use_at(&mut d, CardRef::spell_trap(0, 0));
    resolve(&mut d);
    assert_eq!(monsters(&d, 1), vec![CELTIC], "no battle with the Blue-Eyes");
    assert_eq!(d.players[0].lp, 8000 - 1400);
}

#[test]
fn ninjitsu_art_of_decoy_keeps_a_ninja_from_battle_destruction() {
    let mut d = duel(&[]);
    to(&mut d, 3, Phase::Main1);
    set_card(&mut d, 0, 0, NINJITSU_DECOY);
    place(&mut d, 0, 0, NINJA_SASUKE, Position::FaceUpAttack);
    place(&mut d, 0, 1, CELTIC, Position::FaceUpAttack);
    place(&mut d, 1, 0, BEWD, Position::FaceUpAttack);
    // Only a Ninja can be chosen.
    assert_eq!(options(&d, CardRef::spell_trap(0, 0)), vec![vec![M0(0)]]);
    use_at(&mut d, CardRef::spell_trap(0, 0));
    resolve(&mut d);
    d.apply(Action::NextPhase).unwrap();
    resolve(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    assert_eq!(monsters(&d, 0), vec![NINJA_SASUKE, CELTIC]);
    assert_eq!(d.players[0].lp, 8000 - 1200);
    attack(&mut d, 1, AttackTarget::Monster(0));
    assert_eq!(monsters(&d, 0), vec![NINJA_SASUKE], "only the chosen Ninja");
}

#[test]
fn enervating_mist_limits_the_opponents_hand_to_five() {
    let mut d = duel(&[]);
    face_up(&mut d, 0, 0, ENERVATING_MIST);
    to(&mut d, 2, Phase::Main1);
    d.players[1].hand = vec![SILVER_FANG; 7];
    to(&mut d, 3, Phase::Draw);
    assert_eq!(d.players[1].hand.len(), 5);
    // Ours stays at 6.
    d.players[0].hand = vec![SILVER_FANG; 6];
    to(&mut d, 4, Phase::Draw);
    assert_eq!(d.players[0].hand.len(), 6);
}

#[test]
fn greed_charges_500_for_each_card_drawn_by_an_effect() {
    let mut d = duel(&[POT]);
    face_up(&mut d, 1, 0, GREED);
    activate(&mut d, POT, vec![]);
    resolve(&mut d);
    assert_eq!(d.players[0].lp, 8000);
    to(&mut d, 2, Phase::Draw);
    assert_eq!(d.players[0].lp, 8000 - 1000);
    // Normal draws cost nothing.
    to(&mut d, 3, Phase::Main1);
    assert_eq!(d.players[1].lp, 8000);
}

#[test]
fn muko_sends_the_cards_drawn_to_the_graveyard() {
    let mut d = duel(&[POT]);
    set_card(&mut d, 1, 0, MUKO);
    activate(&mut d, POT, vec![]);
    assert!(has_activation(&d, CardRef::spell_trap(1, 0)));
    use_at(&mut d, CardRef::spell_trap(1, 0));
    resolve(&mut d);
    assert!(d.players[0].hand.is_empty());
    assert_eq!(d.players[0].graveyard, vec![SILVER_FANG, SILVER_FANG, POT]);
}

#[test]
fn muko_only_answers_draws() {
    let mut d = duel(&[DARK_HOLE]);
    place(&mut d, 1, 0, CELTIC, Position::FaceUpAttack);
    set_card(&mut d, 1, 0, MUKO);
    activate(&mut d, DARK_HOLE, vec![]);
    assert!(!has_activation(&d, CardRef::spell_trap(1, 0)));
}

#[test]
fn gorgons_eye_negates_defense_position_monsters_this_turn() {
    let mut d = duel(&[]);
    set_card(&mut d, 0, 0, GORGONS_EYE);
    place(&mut d, 0, 0, WODAN, Position::FaceUpDefense);
    place(&mut d, 0, 1, FIREGRASS, Position::FaceUpAttack);
    place(&mut d, 1, 0, WODAN, Position::FaceUpAttack);
    assert_eq!(d.atk(M0(0)), 1000);
    use_at(&mut d, CardRef::spell_trap(0, 0));
    resolve(&mut d);
    assert_eq!(d.atk(M0(0)), 900, "in Defense Position: negated");
    assert_eq!(d.atk(M1(0)), 1000, "in Attack Position: not");
    to(&mut d, 2, Phase::Main1);
    assert_eq!(d.atk(M0(0)), 1000, "only this turn");
}

#[test]
fn hallowed_life_barrier_stops_the_opponents_damage_this_turn() {
    let mut d = duel(&[RAIMEI, POT]);
    set_card(&mut d, 1, 0, HALLOWED_LIFE_BARRIER);
    d.players[1].hand = vec![SILVER_FANG];
    activate(&mut d, RAIMEI, vec![]);
    use_at(&mut d, CardRef::spell_trap(1, 0));
    resolve(&mut d);
    assert_eq!(d.players[1].lp, 8000);
    assert!(d.players[1].hand.is_empty(), "the discard");
}

#[test]
fn element_soldier_cant_change_control_while_a_water_monster_is_face_up() {
    for water in [true, false] {
        let mut d = duel(&[CHANGE_OF_HEART]);
        place(&mut d, 1, 0, ELEMENT_SOLDIER, Position::FaceUpAttack);
        if water {
            place(&mut d, 1, 1, SKULL_MARINER, Position::FaceUpAttack);
        }
        activate(&mut d, CHANGE_OF_HEART, vec![M1(0)]);
        resolve(&mut d);
        assert_eq!(monsters(&d, 0).contains(&ELEMENT_SOLDIER), !water, "WATER on the field: {water}");
    }
}
