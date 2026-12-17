//! Soul of the Duelist card effects, against the real card database.

use duel_core::engine::PromptKind;
use duel_core::state::FieldCard;
use duel_core::*;

const DB_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/data/cards/cards.db");

// Cards from earlier sets.
const SILVER_FANG: CardId = 90357090; // EARTH beast 1200/800, Level 3, Normal
const CELTIC: CardId = 91152256; // EARTH warrior 1400/1200, Level 4, Normal
const BEWD: CardId = 89631139; // LIGHT dragon 3000/2500
const REBD: CardId = 74677422; // DARK dragon 2400/2000, Level 7
const MYSTICAL_ELF: CardId = 15025844; // LIGHT spellcaster 800/2000, Level 4, Normal
const DARKFIRE_SOLDIER: CardId = 5388481; // FIRE pyro 1700/1150
const HYOSUBE: CardId = 2118022; // WATER aqua 1500, Level 4, Normal
const FLYING_KAMAKIRI_2: CardId = 3134241; // WIND insect 1500/800
const LIZARD_SOLDIER: CardId = 20831168; // WIND dragon 1100
const HITOTSU_ME: CardId = 76184692; // EARTH beast-warrior 1200/1000
const GOGIGA: CardId = 39674352; // WATER, Level 8, Normal
const BIG_KOALA: CardId = 42129512; // EARTH beast, Level 7, Normal
const DES_KANGAROO: CardId = 78613627;
const SANGAN: CardId = 26202165;
const WITCH: CardId = 78010363; // Witch of the Black Forest
const MYSTIC_TOMATO: CardId = 83011277;
const METAL_DRAGON: CardId = 9293977; // WIND machine Fusion, Level 6, 1850/1700
const GAIA_DRAGON: CardId = 66889139; // Fusion, Level 7
const PERFORMANCE_OF_SWORD: CardId = 4849037; // Ritual, Level 6
const POLYMERIZATION: CardId = 24094653;
const SNATCH_STEAL: CardId = 45986603;
const POT: CardId = 55144522;
const RAIGEKI: CardId = 12580477;

// Soul of the Duelist.
const HORUS_SERVANT: CardId = 9264485;
const HORUS_LV6: CardId = 11224103;
const CHICK: CardId = 36262024; // Black Dragon's Chick
const SASUKE: CardId = 4041838; // Ninja Grandmaster Sasuke 1800
const RAFFLESIA: CardId = 31440542;
const BASEBALL_KID: CardId = 67934141; // 500/1000
const MOBIUS: CardId = 4929256;
const ELEMENT_DRAGON: CardId = 30314994; // 1500/1200
const ELEMENT_SOLDIER: CardId = 66712593; // 1500/1200
const HOWLING_INSECT: CardId = 93107608;
const MASKED_DRAGON: CardId = 39191307;
const MIND_ON_AIR: CardId = 66690411;
const UNSHAVEN_ANGLER: CardId = 92084010;
const TROJAN_HORSE: CardId = 38479725;
const NOBLEMAN_EATER_BUG: CardId = 65878864;
const MUKA_MUKA: CardId = 91862578; // 1200/600
const HADE_HANE: CardId = 28357177;
const PENUMBRAL: CardId = 64751286; // 2100/1400
const MASTER_OF_OZ: CardId = 27134689;
const SANWITCH: CardId = 53539634;
const DARK_FACTORY: CardId = 90928333;
const MIND_WIPE: CardId = 52817046;
const HEAVY_SLUMP: CardId = 52417194;
const ABYSSAL_DESIGNATOR: CardId = 89801755;
const MIND_CRUSH: CardId = 15800838;
const INFERNO_FIRE_BLAST: CardId = 52684508;
const TWO_MAN_CELL: CardId = 25578802;
const BIG_WAVE: CardId = 51562916;
const FUSION_WEAPON: CardId = 27967615;
const RITUAL_WEAPON: CardId = 54351224;
const TAUNT: CardId = 90740329;
const SPIRIT_BARRIER: CardId = 53239672;
const CEMETARY_BOMB: CardId = 51394546;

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

fn up(d: &mut Duel, p: PlayerId, zone: usize, id: CardId) {
    place(d, p, zone, id, Position::FaceUpAttack);
}

/// A face-up Spell/Trap (activated before this turn).
fn place_st(d: &mut Duel, p: PlayerId, zone: usize, id: CardId) {
    d.players[p].spell_traps[zone] = Some(FieldCard::new(id, Position::FaceUpAttack, 0));
}

/// A card set face-down in a Spell & Trap Zone before this turn.
fn set_card(d: &mut Duel, p: PlayerId, zone: usize, id: CardId) {
    d.players[p].spell_traps[zone] = Some(FieldCard::new(id, Position::FaceDownDefense, 0));
}

fn hand_ref(d: &Duel, p: PlayerId, id: CardId) -> CardRef {
    CardRef::hand(p, d.players[p].hand.iter().position(|&c| c == id).unwrap())
}

fn activate(d: &mut Duel, id: CardId, targets: Vec<CardRef>) -> Vec<Event> {
    let source = hand_ref(d, 0, id);
    d.apply(Action::Activate { source, targets }).unwrap()
}

fn activate_at(d: &mut Duel, source: CardRef, targets: Vec<CardRef>) -> Vec<Event> {
    d.apply(Action::Activate { source, targets }).unwrap()
}

fn has_activation(d: &Duel, source: CardRef) -> bool {
    d.legal_actions().iter().any(|a| matches!(a, Action::Activate { source: s, .. } if *s == source))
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

/// Answer the current pick prompt with `targets`.
fn pick(d: &mut Duel, targets: Vec<CardRef>) {
    match d.prompt().kind {
        PromptKind::ChooseTargets { source } => {
            d.apply(Action::Activate { source, targets }).unwrap();
        }
        PromptKind::Pick { .. } => {
            for card in targets {
                d.apply(Action::Pick { card }).unwrap();
            }
        }
        _ => panic!("not choosing: {:?}", d.prompt()),
    }
}

/// Pick the card `id` for the resolving effect.
fn pick_card(d: &mut Duel, id: CardId) {
    assert!(matches!(d.prompt().kind, PromptKind::Pick { .. }), "not picking: {:?}", d.prompt().kind);
    let card = d.pick_options().into_iter().find(|&r| d.card_at(r) == Some(id)).expect("can pick it");
    d.apply(Action::Pick { card }).unwrap();
}

fn choosing(d: &Duel) -> bool {
    matches!(d.prompt().kind, PromptKind::ChooseTargets { .. } | PromptKind::Pick { .. })
}

fn picking_by(d: &Duel, p: PlayerId) -> bool {
    matches!(d.prompt().kind, PromptKind::Pick { .. }) && d.prompt().player == p
}

fn declaring(d: &Duel) -> bool {
    matches!(d.prompt().kind, PromptKind::Declare { .. })
}

/// Make the declaration that reads `label`.
fn declare(d: &mut Duel, label: &str) {
    assert!(declaring(d), "not declaring: {:?}", d.prompt().kind);
    let opts = d.declare_options();
    let v = opts.iter().find(|(_, l)| l == label).unwrap_or_else(|| panic!("no {label} in {opts:?}")).0;
    d.apply(Action::Declare { value: v }).unwrap();
}

fn idle(d: &Duel) -> bool {
    d.prompt().kind == PromptKind::Idle
}

/// Pass every window (but not a pick or declaration) until something else
/// is asked.
fn settle(d: &mut Duel) {
    for _ in 0..100 {
        if choosing(d) || declaring(d) || idle(d) {
            return;
        }
        d.apply(Action::Pass).unwrap();
    }
    panic!("never settled");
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

fn attack(d: &mut Duel, attacker: usize, target: AttackTarget) {
    d.apply(Action::Attack { attacker, target }).unwrap();
}

fn can_attack(d: &Duel, zone: usize) -> bool {
    d.legal_actions().iter().any(|a| matches!(a, Action::Attack { attacker, .. } if *attacker == zone))
}

/// The monsters player 0's monster in `zone` may attack.
fn attack_targets(d: &Duel, zone: usize) -> Vec<AttackTarget> {
    d.legal_actions()
        .into_iter()
        .filter_map(|a| match a {
            Action::Attack { attacker, target } if attacker == zone => Some(target),
            _ => None,
        })
        .collect()
}

fn monsters(d: &Duel, p: PlayerId) -> Vec<CardId> {
    d.players[p].monsters.iter().flatten().map(|m| m.card).collect()
}

fn summon(d: &mut Duel, id: CardId, tributes: Vec<usize>) {
    let hand_idx = d.players[0].hand.iter().position(|&c| c == id).unwrap();
    d.apply(Action::NormalSummon { hand_idx, tributes }).unwrap();
}

fn can_summon(d: &Duel, id: CardId, tributes: Vec<usize>) -> bool {
    let hand_idx = d.players[0].hand.iter().position(|&c| c == id).unwrap();
    d.legal_actions().contains(&Action::NormalSummon { hand_idx, tributes })
}

/// Flip Summon player 0's face-down monster in `zone` (on turn 3).
fn flip_summon(d: &mut Duel, zone: usize) {
    d.turn = 3;
    d.apply(Action::FlipSummon { zone }).unwrap();
    settle(d);
}

const M0: fn(usize) -> CardRef = |z| CardRef::monster(0, z);
const M1: fn(usize) -> CardRef = |z| CardRef::monster(1, z);
const ST0: fn(usize) -> CardRef = |z| CardRef::spell_trap(0, z);

#[test]
fn every_listed_soul_of_the_duelist_card_has_effects() {
    let db = db();
    for id in [
        HORUS_SERVANT, CHICK, SASUKE, RAFFLESIA, BASEBALL_KID, MOBIUS, ELEMENT_DRAGON, ELEMENT_SOLDIER, HOWLING_INSECT,
        MASKED_DRAGON, MIND_ON_AIR, UNSHAVEN_ANGLER, TROJAN_HORSE, NOBLEMAN_EATER_BUG, MUKA_MUKA, HADE_HANE, PENUMBRAL,
        MASTER_OF_OZ, SANWITCH, DARK_FACTORY, MIND_WIPE, HEAVY_SLUMP, ABYSSAL_DESIGNATOR, MIND_CRUSH, INFERNO_FIRE_BLAST,
        TWO_MAN_CELL, BIG_WAVE, FUSION_WEAPON, RITUAL_WEAPON, TAUNT, SPIRIT_BARRIER, CEMETARY_BOMB,
    ] {
        assert!(!db.get(id).unwrap().effects.is_empty(), "{id}");
    }
}

// ---------------------------------------------------------------- monsters

#[test]
fn horus_servant_shields_horus_from_the_opponent() {
    let mut d = duel(&[SNATCH_STEAL]);
    up(&mut d, 1, 0, HORUS_SERVANT);
    up(&mut d, 1, 1, HORUS_LV6);
    assert_eq!(options(&d, hand_ref(&d, 0, SNATCH_STEAL)), vec![vec![M1(0)]], "not Horus");
    // Without the Servant, Horus can be targeted.
    let mut d = duel(&[SNATCH_STEAL]);
    up(&mut d, 1, 1, HORUS_LV6);
    assert_eq!(options(&d, hand_ref(&d, 0, SNATCH_STEAL)), vec![vec![M1(1)]]);
}

#[test]
fn black_dragons_chick_calls_red_eyes_from_the_hand() {
    let mut d = duel(&[REBD]);
    up(&mut d, 0, 0, CHICK);
    activate_at(&mut d, M0(0), vec![]);
    settle(&mut d);
    if choosing(&d) {
        pick_card(&mut d, REBD);
        settle(&mut d);
    }
    assert_eq!(monsters(&d, 0), vec![REBD]);
    assert!(d.players[0].graveyard.contains(&CHICK));
    // Not without Red-Eyes in the hand.
    let mut d = duel(&[CELTIC]);
    up(&mut d, 0, 0, CHICK);
    assert!(!has_activation(&d, M0(0)));
}

#[test]
fn sasuke_destroys_face_up_defense_monsters_before_damage() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, SASUKE);
    place(&mut d, 1, 0, MYSTICAL_ELF, Position::FaceUpDefense);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    settle(&mut d);
    assert!(monsters(&d, 1).is_empty());
    assert_eq!(d.players[0].lp, 8000);
    // Not an Attack Position one.
    let mut d = duel(&[]);
    up(&mut d, 0, 0, SASUKE);
    up(&mut d, 1, 0, BEWD);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    settle(&mut d);
    assert_eq!(monsters(&d, 1), vec![BEWD]);
    assert_eq!(d.players[0].lp, 8000 - 1200);
    // Nor a face-down one (it is flipped only after the check).
    let mut d = duel(&[]);
    up(&mut d, 0, 0, SASUKE);
    place(&mut d, 1, 0, BEWD, Position::FaceDownDefense);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    settle(&mut d);
    assert_eq!(monsters(&d, 1), vec![BEWD]);
}

#[test]
fn rafflesia_seduction_takes_a_monster_until_the_end_phase() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, RAFFLESIA, Position::FaceDownDefense);
    up(&mut d, 1, 0, BEWD);
    flip_summon(&mut d, 0);
    assert!(choosing(&d));
    pick(&mut d, vec![M1(0)]);
    settle(&mut d);
    assert!(monsters(&d, 0).contains(&BEWD));
    assert!(monsters(&d, 1).is_empty());
    play_until(&mut d, |d| d.turn == 4 && d.phase == Phase::Main1 && idle(d));
    assert_eq!(monsters(&d, 1), vec![BEWD], "back in the End Phase");
}

#[test]
fn ultimate_baseball_kid_grows_with_fire_and_throws_them() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, BASEBALL_KID);
    assert_eq!(d.atk(M0(0)), 500);
    up(&mut d, 0, 1, DARKFIRE_SOLDIER);
    up(&mut d, 1, 0, DARKFIRE_SOLDIER);
    place(&mut d, 1, 1, DARKFIRE_SOLDIER, Position::FaceDownDefense);
    assert_eq!(d.atk(M0(0)), 2500, "other face-up FIRE monsters on either side");
    assert_eq!(options(&d, M0(0)), vec![vec![M0(1)]], "only another FIRE monster of yours");
    activate_at(&mut d, M0(0), vec![M0(1)]);
    settle(&mut d);
    assert_eq!(d.players[1].lp, 7500);
    assert!(d.players[0].graveyard.contains(&DARKFIRE_SOLDIER));
    assert_eq!(d.atk(M0(0)), 1500);
}

#[test]
fn mobius_destroys_up_to_two_spell_traps_when_tribute_summoned() {
    let mut d = duel(&[MOBIUS]);
    up(&mut d, 0, 0, CELTIC);
    set_card(&mut d, 1, 0, POT);
    set_card(&mut d, 1, 1, RAIGEKI);
    set_card(&mut d, 1, 2, POT);
    summon(&mut d, MOBIUS, vec![0]);
    settle(&mut d);
    assert!(choosing(&d));
    assert!(d.legal_actions().contains(&Action::Pass), "optional");
    pick(&mut d, vec![CardRef::spell_trap(1, 0), CardRef::spell_trap(1, 1)]);
    settle(&mut d);
    assert_eq!(d.players[1].spell_traps.iter().flatten().count(), 1);
    // Special Summoned: no effect.
    let mut d = duel(&[]);
    d.players[0].hand = vec![id_of("Monster Reborn")];
    d.players[0].graveyard = vec![MOBIUS];
    set_card(&mut d, 1, 0, POT);
    activate_at(&mut d, CardRef::hand(0, 0), vec![CardRef::grave(0, 0)]);
    settle(&mut d);
    assert!(!choosing(&d));
    assert_eq!(monsters(&d, 0), vec![MOBIUS]);
}

fn id_of(name: &str) -> CardId {
    let db = db();
    let mut ids: Vec<CardId> = db.ids().into_iter().filter(|&i| db.get(i).unwrap().name == name).collect();
    ids.sort();
    *ids.first().unwrap_or_else(|| panic!("no card named {name}"))
}

#[test]
fn element_dragon_gains_500_with_fire() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, ELEMENT_DRAGON);
    assert_eq!(d.atk(M0(0)), 1500);
    up(&mut d, 1, 0, DARKFIRE_SOLDIER);
    assert_eq!(d.atk(M0(0)), 2000);
}

#[test]
fn element_dragon_attacks_again_with_wind() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, ELEMENT_DRAGON);
    up(&mut d, 0, 1, FLYING_KAMAKIRI_2);
    up(&mut d, 1, 0, SILVER_FANG);
    up(&mut d, 1, 1, SILVER_FANG);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    settle(&mut d);
    assert_eq!(monsters(&d, 1), vec![SILVER_FANG]);
    assert!(can_attack(&d, 0), "a second attack");
    // Not without a WIND monster.
    let mut d = duel(&[]);
    up(&mut d, 0, 0, ELEMENT_DRAGON);
    up(&mut d, 1, 0, SILVER_FANG);
    up(&mut d, 1, 1, SILVER_FANG);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    settle(&mut d);
    assert!(!can_attack(&d, 0));
}

#[test]
fn element_soldier_negates_what_it_destroys_with_earth() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, ELEMENT_SOLDIER);
    up(&mut d, 0, 1, HITOTSU_ME);
    up(&mut d, 1, 0, MYSTIC_TOMATO);
    d.players[1].deck.push(MYSTIC_TOMATO);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    settle(&mut d);
    assert!(!choosing(&d), "Mystic Tomato is negated");
    assert!(monsters(&d, 1).is_empty());
    // Without EARTH, Mystic Tomato's effect goes ahead.
    let mut d = duel(&[]);
    up(&mut d, 0, 0, ELEMENT_SOLDIER);
    up(&mut d, 1, 0, MYSTIC_TOMATO);
    d.players[1].deck.push(MYSTIC_TOMATO);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    settle(&mut d);
    assert!(choosing(&d) && d.prompt().player == 1);
}

/// Player 0's monster in zone 0 attacks a Blue-Eyes and is destroyed.
fn suicide(d: &mut Duel) {
    up(d, 1, 0, BEWD);
    to_battle(d);
    attack(d, 0, AttackTarget::Monster(0));
    settle(d);
}

#[test]
fn howling_insect_and_masked_dragon_call_their_type_from_the_deck() {
    for (caller, called) in [(HOWLING_INSECT, FLYING_KAMAKIRI_2), (MASKED_DRAGON, LIZARD_SOLDIER)] {
        let mut d = duel(&[]);
        d.players[0].deck.push(called);
        d.players[0].deck.push(BEWD);
        up(&mut d, 0, 0, caller);
        suicide(&mut d);
        assert!(choosing(&d), "{caller}");
        assert!(d.legal_actions().contains(&Action::Pass), "optional");
        let at = d.players[0].deck.iter().position(|&c| c == called).unwrap();
        pick(&mut d, vec![CardRef::new(0, Location::Deck, at)]);
        settle(&mut d);
        assert_eq!(monsters(&d, 0), vec![called], "{caller}");
    }
}

#[test]
fn mind_on_air_reveals_the_opponents_hand() {
    let mut d = duel(&[]);
    assert!(!d.hand_revealed(1));
    up(&mut d, 0, 0, MIND_ON_AIR);
    assert!(d.hand_revealed(1));
    assert!(!d.hand_revealed(0));
}

#[test]
fn angler_and_trojan_horse_count_as_two_tributes_for_their_attribute() {
    for (double, big) in [(UNSHAVEN_ANGLER, GOGIGA), (TROJAN_HORSE, BIG_KOALA)] {
        let mut d = duel(&[big, REBD]);
        up(&mut d, 0, 0, double);
        assert!(can_summon(&d, big, vec![0]), "{double}");
        assert!(!can_summon(&d, REBD, vec![0]), "{double}: DARK isn't");
        summon(&mut d, big, vec![0]);
        settle(&mut d);
        assert_eq!(monsters(&d, 0), vec![big]);
    }
}

#[test]
fn nobleman_eater_bug_destroys_two_monsters() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, NOBLEMAN_EATER_BUG, Position::FaceDownDefense);
    up(&mut d, 1, 0, BEWD);
    up(&mut d, 1, 1, CELTIC);
    up(&mut d, 1, 2, SILVER_FANG);
    flip_summon(&mut d, 0);
    assert!(choosing(&d));
    pick(&mut d, vec![M1(0), M1(1)]);
    settle(&mut d);
    assert_eq!(monsters(&d, 1), vec![SILVER_FANG]);
    assert_eq!(monsters(&d, 0), vec![NOBLEMAN_EATER_BUG]);
}

#[test]
fn enraged_muka_muka_gains_400_per_card_in_hand() {
    let mut d = duel(&[POT, POT, RAIGEKI]);
    up(&mut d, 0, 0, MUKA_MUKA);
    assert_eq!((d.atk(M0(0)), d.def(M0(0))), (1200 + 1200, 600 + 1200));
    d.players[0].hand.clear();
    assert_eq!((d.atk(M0(0)), d.def(M0(0))), (1200, 600));
}

#[test]
fn hade_hane_returns_up_to_three_monsters() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, HADE_HANE, Position::FaceDownDefense);
    up(&mut d, 1, 0, BEWD);
    up(&mut d, 1, 1, CELTIC);
    up(&mut d, 1, 2, SILVER_FANG);
    up(&mut d, 1, 3, HYOSUBE);
    d.players[1].hand.clear();
    flip_summon(&mut d, 0);
    assert!(choosing(&d));
    assert!(d.legal_actions().contains(&Action::Pass), "optional");
    pick(&mut d, vec![M1(0), M1(1), M1(2)]);
    settle(&mut d);
    assert_eq!(monsters(&d, 1), vec![HYOSUBE]);
    assert_eq!(d.players[1].hand.len(), 3);
}

#[test]
fn penumbral_soldier_lady_gains_1000_against_light() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, PENUMBRAL);
    up(&mut d, 1, 0, MYSTICAL_ELF);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    settle(&mut d);
    assert_eq!(d.players[1].lp, 8000 - (3100 - 800));
    assert_eq!(d.atk(M0(0)), 2100, "only during the Damage Step");
    // Not against EARTH.
    let mut d = duel(&[]);
    up(&mut d, 0, 0, PENUMBRAL);
    up(&mut d, 1, 0, CELTIC);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    settle(&mut d);
    assert_eq!(d.players[1].lp, 8000 - 700);
}

#[test]
fn master_of_oz_and_sanwitch_fuse_from_their_materials() {
    for (fusion, a, b) in [(MASTER_OF_OZ, BIG_KOALA, DES_KANGAROO), (SANWITCH, SANGAN, WITCH)] {
        let mut d = duel(&[POLYMERIZATION, a, b]);
        d.players[0].extra = vec![fusion];
        let targets = vec![CardRef::extra(0, 0), CardRef::hand(0, 1), CardRef::hand(0, 2)];
        assert!(d.legal_actions().contains(&Action::Activate { source: CardRef::hand(0, 0), targets: targets.clone() }));
        d.apply(Action::Activate { source: CardRef::hand(0, 0), targets }).unwrap();
        settle(&mut d);
        assert_eq!(monsters(&d, 0), vec![fusion]);
        // Not with the wrong materials.
        let mut d = duel(&[POLYMERIZATION, a, CELTIC]);
        d.players[0].extra = vec![fusion];
        assert!(!has_activation(&d, CardRef::hand(0, 0)), "{fusion}");
    }
}

// ---------------------------------------------------------------- spells

#[test]
fn dark_factory_adds_two_normal_monsters_from_the_grave() {
    let mut d = duel(&[DARK_FACTORY]);
    d.players[0].graveyard = vec![SILVER_FANG, MYSTIC_TOMATO, CELTIC];
    let src = hand_ref(&d, 0, DARK_FACTORY);
    assert_eq!(options(&d, src), vec![vec![CardRef::grave(0, 0), CardRef::grave(0, 2)]], "Normal Monsters only");
    activate(&mut d, DARK_FACTORY, vec![CardRef::grave(0, 0), CardRef::grave(0, 2)]);
    settle(&mut d);
    assert_eq!(sorted(d.players[0].hand.clone()), sorted(vec![SILVER_FANG, CELTIC]));
    assert_eq!(d.players[0].graveyard, vec![MYSTIC_TOMATO, DARK_FACTORY]);
    // Not with just one.
    let mut d = duel(&[DARK_FACTORY]);
    d.players[0].graveyard = vec![SILVER_FANG];
    assert!(!has_activation(&d, hand_ref(&d, 0, DARK_FACTORY)));
}

fn sorted(mut v: Vec<CardId>) -> Vec<CardId> {
    v.sort();
    v
}

#[test]
fn mind_wipe_reshuffles_a_small_hand() {
    let mut d = duel(&[MIND_WIPE]);
    d.players[1].hand = vec![POT, POT, RAIGEKI];
    let deck = d.players[1].deck.len();
    activate(&mut d, MIND_WIPE, vec![]);
    settle(&mut d);
    assert_eq!(d.players[1].hand.len(), 3);
    assert_eq!(d.players[1].deck.len(), deck);
    assert!(d.players[0].graveyard.contains(&MIND_WIPE));
    // Not against 4 cards.
    let mut d = duel(&[MIND_WIPE]);
    d.players[1].hand = vec![POT, POT, RAIGEKI, CELTIC];
    assert!(!has_activation(&d, hand_ref(&d, 0, MIND_WIPE)));
}

#[test]
fn abyssal_designator_makes_them_send_a_declared_monster() {
    let mut d = duel(&[ABYSSAL_DESIGNATOR]);
    d.players[1].hand = vec![POT];
    activate(&mut d, ABYSSAL_DESIGNATOR, vec![]);
    settle(&mut d);
    declare(&mut d, "Beast");
    settle(&mut d);
    declare(&mut d, "EARTH");
    settle(&mut d);
    assert!(picking_by(&d, 1), "they choose: {:?}", d.prompt());
    pick_card(&mut d, SILVER_FANG);
    settle(&mut d);
    assert_eq!(d.players[0].lp, 7000);
    assert_eq!(d.players[1].graveyard, vec![SILVER_FANG]);
    // Nothing of that Type and Attribute: nothing happens.
    let mut d = duel(&[ABYSSAL_DESIGNATOR]);
    activate(&mut d, ABYSSAL_DESIGNATOR, vec![]);
    settle(&mut d);
    declare(&mut d, "Dragon");
    settle(&mut d);
    declare(&mut d, "EARTH");
    settle(&mut d);
    assert!(d.players[1].graveyard.is_empty());
}

#[test]
fn inferno_fire_blast_burns_red_eyes_original_atk() {
    let mut d = duel(&[INFERNO_FIRE_BLAST]);
    d.turn = 3;
    up(&mut d, 0, 0, REBD);
    activate(&mut d, INFERNO_FIRE_BLAST, vec![M0(0)]);
    settle(&mut d);
    assert_eq!(d.players[1].lp, 8000 - 2400);
    to_battle(&mut d);
    assert!(!can_attack(&d, 0), "Red-Eyes can't attack this turn");
    // Nor can one that arrives later in the turn.
    up(&mut d, 0, 1, REBD);
    assert!(!can_attack(&d, 1), "a later Red-Eyes can't attack either");
    // Not after a Red-Eyes attacked.
    let mut d = duel(&[INFERNO_FIRE_BLAST]);
    d.turn = 3;
    up(&mut d, 0, 0, REBD);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Direct);
    play_until(&mut d, |d| d.phase == Phase::Main2);
    assert!(!has_activation(&d, hand_ref(&d, 0, INFERNO_FIRE_BLAST)));
    // Not without Red-Eyes.
    let mut d = duel(&[INFERNO_FIRE_BLAST]);
    up(&mut d, 0, 0, BEWD);
    assert!(!has_activation(&d, hand_ref(&d, 0, INFERNO_FIRE_BLAST)));
}

#[test]
fn two_man_cell_battle_summons_a_level_4_normal_in_each_end_phase() {
    let mut d = duel(&[CELTIC, SILVER_FANG]);
    place_st(&mut d, 0, 0, TWO_MAN_CELL);
    play_until(&mut d, |d| choosing(d));
    assert!(picking_by(&d, 0));
    assert_eq!(d.phase, Phase::End);
    pick_card(&mut d, CELTIC);
    settle(&mut d);
    assert_eq!(monsters(&d, 0), vec![CELTIC]);
    // The opponent in their own End Phase.
    d.players[1].hand = vec![HYOSUBE];
    play_until(&mut d, |d| choosing(d));
    assert_eq!(d.turn, 2);
    assert!(picking_by(&d, 1));
    pick_card(&mut d, HYOSUBE);
    settle(&mut d);
    assert_eq!(monsters(&d, 1), vec![HYOSUBE]);
}

#[test]
fn two_man_cell_battle_can_be_declined() {
    let mut d = duel(&[CELTIC]);
    place_st(&mut d, 0, 0, TWO_MAN_CELL);
    play_until(&mut d, |d| choosing(d));
    assert!(d.legal_actions().contains(&Action::Pass));
    d.apply(Action::Pass).unwrap();
    settle(&mut d);
    assert!(monsters(&d, 0).is_empty());
    assert_eq!(d.players[0].hand, vec![CELTIC]);
}

#[test]
fn big_wave_small_wave_trades_water_monsters() {
    let mut d = duel(&[BIG_WAVE, GOGIGA, HYOSUBE, CELTIC]);
    up(&mut d, 0, 0, HYOSUBE);
    up(&mut d, 0, 1, HYOSUBE);
    up(&mut d, 0, 2, SILVER_FANG);
    activate(&mut d, BIG_WAVE, vec![]);
    settle(&mut d);
    assert!(picking_by(&d, 0));
    pick_card(&mut d, GOGIGA);
    pick_card(&mut d, HYOSUBE);
    settle(&mut d);
    assert_eq!(sorted(monsters(&d, 0)), sorted(vec![SILVER_FANG, GOGIGA, HYOSUBE]));
    assert_eq!(d.players[0].hand, vec![CELTIC]);
    assert_eq!(d.players[0].graveyard.iter().filter(|&&c| c == HYOSUBE).count(), 2);
}

#[test]
fn fusion_and_ritual_weapon_equip_small_fusion_and_ritual_monsters() {
    for (weapon, ok, too_big) in [(FUSION_WEAPON, METAL_DRAGON, GAIA_DRAGON), (RITUAL_WEAPON, PERFORMANCE_OF_SWORD, CELTIC)] {
        let mut d = duel(&[weapon]);
        up(&mut d, 0, 0, ok);
        up(&mut d, 0, 1, too_big);
        assert_eq!(options(&d, hand_ref(&d, 0, weapon)), vec![vec![M0(0)]], "{weapon}");
        let (atk, def) = (d.atk(M0(0)), d.def(M0(0)));
        activate(&mut d, weapon, vec![M0(0)]);
        settle(&mut d);
        assert_eq!((d.atk(M0(0)), d.def(M0(0))), (atk + 1500, def + 1500), "{weapon}");
    }
}

// ---------------------------------------------------------------- traps

#[test]
fn heavy_slump_reshuffles_a_big_hand_into_two_cards() {
    let mut d = duel(&[]);
    set_card(&mut d, 0, 0, HEAVY_SLUMP);
    d.players[1].hand = vec![POT; 8];
    let deck = d.players[1].deck.len();
    activate_at(&mut d, ST0(0), vec![]);
    settle(&mut d);
    assert_eq!(d.players[1].hand.len(), 2);
    assert_eq!(d.players[1].deck.len(), deck + 6);
    // Not against 7 cards.
    let mut d = duel(&[]);
    set_card(&mut d, 0, 0, HEAVY_SLUMP);
    d.players[1].hand = vec![POT; 7];
    assert!(!has_activation(&d, ST0(0)));
}

#[test]
fn mind_crush_discards_the_declared_card_or_costs_you_one() {
    let mut d = duel(&[SILVER_FANG]);
    set_card(&mut d, 0, 0, MIND_CRUSH);
    d.players[1].hand = vec![POT, RAIGEKI, POT];
    activate_at(&mut d, ST0(0), vec![]);
    settle(&mut d);
    declare(&mut d, "Pot of Greed");
    settle(&mut d);
    assert_eq!(d.players[1].hand, vec![RAIGEKI]);
    assert_eq!(d.players[1].graveyard, vec![POT, POT]);
    assert_eq!(d.players[0].hand, vec![SILVER_FANG]);
    // A miss: you discard a random card.
    let mut d = duel(&[SILVER_FANG]);
    set_card(&mut d, 0, 0, MIND_CRUSH);
    d.players[1].hand = vec![POT];
    activate_at(&mut d, ST0(0), vec![]);
    settle(&mut d);
    declare(&mut d, "Raigeki");
    settle(&mut d);
    assert_eq!(d.players[1].hand, vec![POT]);
    assert!(d.players[0].hand.is_empty());
    assert!(d.players[0].graveyard.contains(&SILVER_FANG));
}

#[test]
fn taunt_forces_attacks_onto_the_selected_monster() {
    let mut d = duel(&[POT]);
    d.turn = 3;
    up(&mut d, 0, 0, BEWD);
    up(&mut d, 1, 0, SILVER_FANG);
    up(&mut d, 1, 1, CELTIC);
    set_card(&mut d, 1, 0, TAUNT);
    activate(&mut d, POT, vec![]);
    assert!(has_activation(&d, CardRef::spell_trap(1, 0)), "in the opponent's Main Phase 1");
    activate_at(&mut d, CardRef::spell_trap(1, 0), vec![M1(1)]);
    settle(&mut d);
    to_battle(&mut d);
    assert_eq!(attack_targets(&d, 0), vec![AttackTarget::Monster(1)]);
    // Not in the Battle Phase.
    let mut d = duel(&[]);
    up(&mut d, 0, 0, BEWD);
    up(&mut d, 1, 0, SILVER_FANG);
    set_card(&mut d, 1, 0, TAUNT);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    for _ in 0..10 {
        assert!(!has_activation(&d, CardRef::spell_trap(1, 0)));
        if idle(&d) || choosing(&d) {
            break;
        }
        d.apply(Action::Pass).unwrap();
    }
}

#[test]
fn spirit_barrier_stops_battle_damage_while_you_have_a_monster() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, BEWD);
    up(&mut d, 1, 0, SILVER_FANG);
    place_st(&mut d, 1, 0, SPIRIT_BARRIER);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    settle(&mut d);
    assert!(monsters(&d, 1).is_empty());
    assert_eq!(d.players[1].lp, 8000);
    // With no monster it doesn't.
    let mut d = duel(&[]);
    up(&mut d, 0, 0, BEWD);
    place_st(&mut d, 1, 0, SPIRIT_BARRIER);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Direct);
    settle(&mut d);
    assert_eq!(d.players[1].lp, 5000);
    // Also when its controller's own monster attacks a stronger one.
    let mut d = duel(&[]);
    up(&mut d, 0, 0, SILVER_FANG);
    up(&mut d, 1, 0, BEWD);
    place_st(&mut d, 0, 0, SPIRIT_BARRIER);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    settle(&mut d);
    assert_eq!(d.players[0].lp, 8000);
}

#[test]
fn cemetary_bomb_burns_100_per_card_in_their_grave() {
    let mut d = duel(&[]);
    set_card(&mut d, 0, 0, CEMETARY_BOMB);
    d.players[1].graveyard = vec![POT, RAIGEKI, CELTIC, SILVER_FANG, BEWD];
    d.players[0].graveyard = vec![POT];
    activate_at(&mut d, ST0(0), vec![]);
    settle(&mut d);
    assert_eq!(d.players[1].lp, 7500);
}
