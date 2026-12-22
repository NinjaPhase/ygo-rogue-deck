//! Mythological Age (OCG, 2001-11-29) and Structure Deck: Joey. New here:
//! the Spirit monsters (`summon_condition: no_special_summon`, the
//! `spirit_return` template, `no_spirit_return`), `choose_attack_targets`,
//! `direct_attack_only`, `attack_all`, `halve_battle_damage`,
//! `lower_level`, `copy_linked_stats` and a summon procedure's `resolve:`
//! (Gradius' Option), the limits `once_per_battle` and
//! `once_per_duel_by_name`, `set_base_stats`, `at_draw_phase` with
//! `from: later`, `register_battle_damage` with `from: registered`,
//! `destroy_battled_at_battle_end`, `add_shield`, the protections
//! `cannot_be_destroyed_by_targeting`/`_by_effects`, the events
//! `returned_to_deck`, `left_field`, `destroyed_while_equipped`,
//! `monster_returned_to_hand` and `drew(..., normal = true)`,
//! `redo_coin_toss()`, `deck_top_revealed()`, `gains_become_damage(...)`,
//! `battle_damage_amount(...)`, `main_phase_1()`, and the effect fields
//! `both_players` and `maintenance`.
#![allow(dead_code)]
use duel_core::action::AttackTarget;
use duel_core::engine::PromptKind;
use duel_core::event::Event;
use duel_core::state::FieldCard;
use duel_core::*;

const DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/data/cards");

const FIBER_JAR: CardId = 78706415;
const SERPENTINE_PRINCESS: CardId = 71829750;
const PATRICIAN_OF_DARKNESS: CardId = 19153634; // 2000/1400
const THUNDER_NYAN_NYAN: CardId = 70797118; // LIGHT 1900/800
const GRADIUS_OPTION: CardId = 14291024;
const INJECTION_FAIRY_LILY: CardId = 79575620; // 400/1500
const WOODLAND_SPRITE: CardId = 6979239;
const AIRKNIGHT_PARSHATH: CardId = 18036057; // 1900/1400
const TWIN_HEADED_BEHEMOTH: CardId = 43586926; // 1500/1200
const MAHARAGHI: CardId = 40695128;
const INABA_WHITE_RABBIT: CardId = 77084837; // 700/500
const YATA_GARASU: CardId = 3078576;
const SUSA_SOLDIER: CardId = 40473581; // 2000/1600
const HINO_KAGU_TSUCHI: CardId = 75745607; // 2800/2900
const ASURA_PRIEST: CardId = 2134346; // 1700/1200
const FENGSHENG_MIRROR: CardId = 37406863;
const SPRING_OF_REBIRTH: CardId = 94425169;
const HEART_OF_CLEAR_WATER: CardId = 64801562;
const A_LEGENDARY_OCEAN: CardId = 295517;
const MURASAME_BLADE: CardId = 37684215;
const SMOKE_GRENADE: CardId = 63789924;
const CREATURE_SWAP: CardId = 31036355;
const SETTLE_MACHINE: CardId = 99173029;
const SECOND_COIN_TOSS: CardId = 36562627;
const CONVULSION_OF_NATURE: CardId = 62966332;
const SECRET_OF_THE_BANDIT: CardId = 99351431;
const AFTER_THE_STRUGGLE: CardId = 25345186;
const MAGIC_REFLECTOR: CardId = 61844784;
const BUBBLE_CRASH: CardId = 61622107;
const ROYAL_OPPRESSION: CardId = 93016201;
const BOTTOMLESS_TRAP_HOLE: CardId = 29401950;
const BAD_REACTION_TO_SIMOCHI: CardId = 40633297;
const OMINOUS_FORTUNETELLING: CardId = 56995655;
const SPIRITS_INVITATION: CardId = 92394653;
const NUTRIENT_Z: CardId = 29389368;
const DROP_OFF: CardId = 55773067;
const FIEND_COMEDIAN: CardId = 81172176;
const LAST_TURN: CardId = 28566710;
const SUPER_ROBOLADY: CardId = 75923050;
const SUPER_ROBOYAROU: CardId = 1412158;
const LUMINOUS_SOLDIER: CardId = 57482479; // 2100/1400
const COMMAND_KNIGHT: CardId = 10375182; // FIRE Warrior 1200/1900

const GRADIUS: CardId = 10992251; // 1200/800
const MST: CardId = 5318639;
const TRIBUTE_TO_THE_DOOMED: CardId = 79759861;
const DIAN_KETO: CardId = 84257639;
const KAIRYU_SHIN: CardId = 76634149; // WATER L5 1800/1500
const MONSTER_REBORN: CardId = 83764718;
const SUMMONED_SKULL: CardId = 70781052; // DARK 2500/1200
const BATTLE_OX: CardId = 5053103; // EARTH 1700/1000
const GIANT_SOLDIER: CardId = 13039848; // 1300/2000
const SILVER_FANG: CardId = 90357090; // EARTH 1200/800
const MYSTICAL_ELF: CardId = 15025844; // LIGHT 800/2000
const CELTIC_GUARDIAN: CardId = 91152256; // EARTH Warrior 1400/1200
const VILE_GERMS: CardId = 39774685;

fn db() -> CardDb {
    let mut db = CardDb::load(format!("{DIR}/cards.db")).unwrap();
    db.load_scripts_from(DIR).unwrap();
    db
}

/// Player 0 in Main Phase 1 of turn 1 holding `hand`; player 1's hand is
/// empty.
fn duel(hand: &[CardId]) -> Duel {
    let deck = vec![SILVER_FANG; 40];
    let (mut d, _) = Duel::new(db(), [deck.clone(), deck], DuelConfig::default()).unwrap();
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

fn set_trap(d: &mut Duel, p: PlayerId, zone: usize, id: CardId) {
    d.players[p].spell_traps[zone] = Some(FieldCard::new(id, Position::FaceDownDefense, 0));
}

fn up(d: &mut Duel, p: PlayerId, zone: usize, id: CardId) {
    d.players[p].spell_traps[zone] = Some(FieldCard::new(id, Position::FaceUpAttack, 0));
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

/// Activate the card in hand with its first choice ending in `targets`.
fn activate(d: &mut Duel, id: CardId, targets: Vec<CardRef>) {
    let source = hand_ref(d, 0, id);
    let opts = options_at(d, source);
    let targets = opts.into_iter().find(|o| o.ends_with(&targets)).expect("it can be activated");
    d.apply(Action::Activate { source, targets }).unwrap();
}

/// Pass every open window; a pick takes its first card, a question is
/// answered yes. The events.
fn pass_windows(d: &mut Duel) -> Vec<Event> {
    let mut ev = Vec::new();
    loop {
        match d.prompt().kind {
            PromptKind::Window { .. } => ev.extend(d.apply(Action::Pass).unwrap()),
            PromptKind::Pick { .. } => {
                let pick = d.legal_actions().into_iter().find(|a| matches!(a, Action::Pick { .. })).unwrap_or(Action::Pass);
                ev.extend(d.apply(pick).unwrap());
            }
            PromptKind::Ask { .. } => ev.extend(d.apply(Action::Answer { yes: true }).unwrap()),
            PromptKind::ChoosePosition { .. } => ev.extend(d.apply(Action::ChoosePosition { defense: false }).unwrap()),
            PromptKind::CallCoin { .. } => ev.extend(d.apply(Action::CallCoin { heads: true }).unwrap()),
            PromptKind::Declare { .. } => ev.extend(d.apply(Action::Declare { index: 0 }).unwrap()),
            _ => return ev,
        }
    }
}

/// Pass windows and use every trigger with its first choice.
fn run(d: &mut Duel) {
    pass_windows(d);
    while let PromptKind::ChooseTargets { source } = d.prompt().kind {
        let targets = options_at(d, source).into_iter().next().unwrap_or_default();
        d.apply(Action::Activate { source, targets }).unwrap();
        pass_windows(d);
    }
}

fn to_phase(d: &mut Duel, to: Phase) {
    while d.phase != to {
        run(d);
        d.apply(Action::NextPhase).unwrap();
    }
    run(d);
}

/// On to the next turn's phase `to`, using every trigger on the way.
fn next_turn(d: &mut Duel, to: Phase) {
    let turn = d.turn;
    while d.turn == turn {
        run(d);
        let a = if d.phase == Phase::End { Action::EndTurn } else { Action::NextPhase };
        d.apply(a).unwrap();
    }
    to_phase(d, to);
}

fn monster(d: &Duel, p: PlayerId, z: usize) -> Option<CardId> {
    d.players[p].monsters[z].as_ref().map(|m| m.card)
}

/// Player 0's turn 3, Main Phase 1 (so they can attack).
fn third_turn(hand: &[CardId]) -> Duel {
    let mut d = duel(&[]);
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main1);
    d.players[0].hand = hand.to_vec().into();
    d
}

fn atk(d: &Duel, p: PlayerId, z: usize) -> i32 {
    d.atk(CardRef::monster(p, z))
}

fn attack_monster(d: &mut Duel, attacker: usize, z: usize) {
    d.apply(Action::Attack { attacker, target: AttackTarget::Monster(z) }).unwrap();
}

/// Pass windows until `source` can be activated with targets `pick`
/// takes, then activate it. Whether it was.
fn respond(d: &mut Duel, source: CardRef, pick: impl Fn(&[CardRef]) -> bool) -> bool {
    for _ in 0..20 {
        if let Some(targets) = options_at(d, source).into_iter().find(|t| pick(t)) {
            d.apply(Action::Activate { source, targets }).unwrap();
            return true;
        }
        match d.prompt().kind {
            PromptKind::Window { .. } => {
                d.apply(Action::Pass).unwrap();
            }
            _ => return false,
        }
    }
    false
}

fn in_grave(d: &Duel, p: PlayerId, id: CardId) -> bool {
    d.players[p].graveyard.iter().any(|&c| c == id)
}

fn st(d: &Duel, p: PlayerId, z: usize) -> Option<CardId> {
    d.players[p].spell_traps[z].as_ref().map(|m| m.card)
}

fn attack_options(d: &Duel, attacker: usize) -> Vec<AttackTarget> {
    d.legal_actions()
        .into_iter()
        .filter_map(|a| match a {
            Action::Attack { attacker: x, target } if x == attacker => Some(target),
            _ => None,
        })
        .collect()
}

fn summon(d: &mut Duel, id: CardId) {
    let hand_idx = d.players[0].hand.iter().position(|&c| c == id).unwrap();
    d.apply(Action::NormalSummon { hand_idx, tributes: vec![] }).unwrap();
}

// Spirits.

#[test]
fn a_spirit_cannot_be_special_summoned() {
    let mut d = duel(&[MONSTER_REBORN]);
    d.players[0].graveyard = vec![YATA_GARASU].into();
    assert!(options_at(&d, hand_ref(&d, 0, MONSTER_REBORN)).is_empty());
}

#[test]
fn a_spirit_returns_to_the_hand_in_the_end_phase_it_was_summoned() {
    let mut d = duel(&[INABA_WHITE_RABBIT]);
    summon(&mut d, INABA_WHITE_RABBIT);
    run(&mut d);
    to_phase(&mut d, Phase::End);
    assert_eq!(monster(&d, 0, 2), None);
    assert!(d.players[0].hand.iter().any(|&c| c == INABA_WHITE_RABBIT));
}

#[test]
fn a_spirit_placed_earlier_stays() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, INABA_WHITE_RABBIT, Position::FaceUpAttack);
    to_phase(&mut d, Phase::End);
    assert_eq!(monster(&d, 0, 0), Some(INABA_WHITE_RABBIT));
}

#[test]
fn settle_machine_keeps_spirits_and_asks_a_discard_with_no_chain() {
    let mut d = duel(&[INABA_WHITE_RABBIT, SILVER_FANG]);
    up(&mut d, 0, 0, SETTLE_MACHINE);
    summon(&mut d, INABA_WHITE_RABBIT);
    run(&mut d);
    to_phase(&mut d, Phase::End);
    assert!(d.players[0].monsters.iter().flatten().any(|m| m.card == INABA_WHITE_RABBIT), "kept on the field");
    assert!(in_grave(&d, 0, SILVER_FANG), "discarded for its upkeep");
    assert_eq!(st(&d, 0, 0), Some(SETTLE_MACHINE));
}

#[test]
fn settle_machine_leaving_returns_the_spirits() {
    let mut d = duel(&[MST]);
    up(&mut d, 0, 0, SETTLE_MACHINE);
    place(&mut d, 0, 0, YATA_GARASU, Position::FaceUpAttack);
    activate(&mut d, MST, vec![CardRef::spell_trap(0, 0)]);
    run(&mut d);
    assert!(in_grave(&d, 0, SETTLE_MACHINE));
    assert_eq!(monster(&d, 0, 0), None);
    assert!(d.players[0].hand.iter().any(|&c| c == YATA_GARASU));
}

#[test]
fn inaba_attacks_only_directly() {
    let mut d = third_turn(&[]);
    place(&mut d, 0, 0, INABA_WHITE_RABBIT, Position::FaceUpAttack);
    place(&mut d, 1, 0, SILVER_FANG, Position::FaceUpAttack);
    to_phase(&mut d, Phase::Battle);
    assert_eq!(attack_options(&d, 0), vec![AttackTarget::Direct]);
}

#[test]
fn asura_priest_attacks_each_monster_once() {
    let mut d = third_turn(&[]);
    place(&mut d, 0, 0, ASURA_PRIEST, Position::FaceUpAttack);
    place(&mut d, 1, 0, GIANT_SOLDIER, Position::FaceUpDefense);
    place(&mut d, 1, 1, MYSTICAL_ELF, Position::FaceUpDefense);
    to_phase(&mut d, Phase::Battle);
    attack_monster(&mut d, 0, 0);
    run(&mut d);
    let left = attack_options(&d, 0);
    assert_eq!(left, vec![AttackTarget::Monster(1)], "not the one it attacked, and no direct attack");
}

#[test]
fn susa_soldier_halves_its_battle_damage() {
    let mut d = third_turn(&[]);
    place(&mut d, 0, 0, SUSA_SOLDIER, Position::FaceUpAttack);
    place(&mut d, 1, 0, SILVER_FANG, Position::FaceUpAttack);
    to_phase(&mut d, Phase::Battle);
    attack_monster(&mut d, 0, 0);
    run(&mut d);
    assert_eq!(d.players[1].lp, 8000 - 400);
}

#[test]
fn hino_kagu_tsuchi_empties_the_hand_before_the_draw() {
    let mut d = third_turn(&[]);
    place(&mut d, 0, 0, HINO_KAGU_TSUCHI, Position::FaceUpAttack);
    d.players[1].hand = vec![SILVER_FANG, BATTLE_OX].into();
    to_phase(&mut d, Phase::Battle);
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Direct }).unwrap();
    run(&mut d);
    assert_eq!(d.players[1].lp, 8000 - 2800);
    next_turn(&mut d, Phase::Standby);
    assert_eq!(d.players[1].hand.len(), 1, "only the card drawn");
    assert!(in_grave(&d, 1, BATTLE_OX));
}

#[test]
fn maharaghi_puts_the_top_card_to_the_bottom_before_the_draw() {
    let mut d = duel(&[MAHARAGHI]);
    summon(&mut d, MAHARAGHI);
    run(&mut d);
    next_turn(&mut d, Phase::Main1);
    d.players[0].deck = vec![GIANT_SOLDIER, MYSTICAL_ELF, BATTLE_OX].into();
    next_turn(&mut d, Phase::Standby);
    assert_eq!(d.players[0].deck.first().copied(), Some(BATTLE_OX), "to the bottom");
    assert!(d.players[0].hand.iter().any(|&c| c == MYSTICAL_ELF), "then drew the next");
}

#[test]
fn patrician_of_darkness_picks_the_attack_target() {
    let mut d = third_turn(&[]);
    place(&mut d, 0, 0, BATTLE_OX, Position::FaceUpAttack);
    place(&mut d, 1, 0, PATRICIAN_OF_DARKNESS, Position::FaceUpAttack);
    place(&mut d, 1, 1, SILVER_FANG, Position::FaceUpAttack);
    to_phase(&mut d, Phase::Battle);
    let opts = attack_options(&d, 0);
    assert_eq!(opts.len(), 1, "one attack action: the target is the opponent's call");
    d.apply(Action::Attack { attacker: 0, target: opts[0] }).unwrap();
    assert_eq!(d.prompt().player, 1);
    assert!(matches!(d.prompt().kind, PromptKind::Pick { .. }));
    d.apply(Action::Pick { card: CardRef::monster(1, 0) }).unwrap();
    run(&mut d);
    assert!(in_grave(&d, 0, BATTLE_OX), "it attacked Patrician");
}

#[test]
fn thunder_nyan_nyan_is_destroyed_beside_a_non_light_monster() {
    let mut d = duel(&[SILVER_FANG]);
    place(&mut d, 0, 0, THUNDER_NYAN_NYAN, Position::FaceUpAttack);
    summon(&mut d, SILVER_FANG);
    run(&mut d);
    assert!(in_grave(&d, 0, THUNDER_NYAN_NYAN));
}

#[test]
fn gradius_option_copies_its_gradius_and_goes_with_it() {
    let mut d = third_turn(&[GRADIUS_OPTION]);
    place(&mut d, 0, 0, GRADIUS, Position::FaceUpAttack);
    let source = hand_ref(&d, 0, GRADIUS_OPTION);
    let t = options_at(&d, source).into_iter().next().expect("its summon");
    d.apply(Action::Activate { source, targets: t }).unwrap();
    run(&mut d);
    let z = d.players[0].monsters.iter().position(|m| m.as_ref().is_some_and(|m| m.card == GRADIUS_OPTION)).expect("summoned");
    assert_eq!(atk(&d, 0, z), 1200);
    place(&mut d, 1, 0, BATTLE_OX, Position::FaceUpAttack);
    to_phase(&mut d, Phase::Battle);
    attack_monster(&mut d, 0, 0);
    run(&mut d);
    assert!(in_grave(&d, 0, GRADIUS));
    assert!(in_grave(&d, 0, GRADIUS_OPTION), "destroyed without its Gradius");
}

#[test]
fn injection_fairy_lily_pays_2000_for_3000_atk_in_damage_calculation() {
    let mut d = third_turn(&[]);
    place(&mut d, 0, 0, INJECTION_FAIRY_LILY, Position::FaceUpAttack);
    place(&mut d, 1, 0, BATTLE_OX, Position::FaceUpAttack);
    to_phase(&mut d, Phase::Battle);
    attack_monster(&mut d, 0, 0);
    assert!(respond(&mut d, CardRef::monster(0, 0), |_| true));
    run(&mut d);
    assert_eq!(d.players[0].lp, 6000);
    assert_eq!(d.players[1].lp, 8000 - 1700);
    assert!(in_grave(&d, 1, BATTLE_OX));
    assert_eq!(atk(&d, 0, 0), 400, "for that damage calculation only");
}

#[test]
fn twin_headed_behemoth_comes_back_once_with_1000_atk() {
    let mut d = third_turn(&[]);
    place(&mut d, 0, 0, TWIN_HEADED_BEHEMOTH, Position::FaceUpAttack);
    place(&mut d, 1, 0, BATTLE_OX, Position::FaceUpAttack);
    to_phase(&mut d, Phase::Battle);
    attack_monster(&mut d, 0, 0);
    run(&mut d);
    assert!(in_grave(&d, 0, TWIN_HEADED_BEHEMOTH));
    to_phase(&mut d, Phase::End);
    let z = d.players[0].monsters.iter().position(|m| m.as_ref().is_some_and(|m| m.card == TWIN_HEADED_BEHEMOTH)).expect("back");
    assert_eq!((atk(&d, 0, z), d.def(CardRef::monster(0, z))), (1000, 1000));
}

#[test]
fn woodland_sprite_sends_an_equip_for_500_damage() {
    let mut d = duel(&[VILE_GERMS]);
    place(&mut d, 0, 0, WOODLAND_SPRITE, Position::FaceUpAttack);
    activate(&mut d, VILE_GERMS, vec![CardRef::monster(0, 0)]);
    run(&mut d);
    let source = CardRef::monster(0, 0);
    let t = options_at(&d, source).into_iter().next().expect("its effect");
    d.apply(Action::Activate { source, targets: t }).unwrap();
    run(&mut d);
    assert!(in_grave(&d, 0, VILE_GERMS));
    assert_eq!(d.players[1].lp, 7500);
}

// Spells.

#[test]
fn heart_of_clear_water_stops_targeting_destruction() {
    let mut d = duel(&[HEART_OF_CLEAR_WATER, TRIBUTE_TO_THE_DOOMED, SILVER_FANG]);
    place(&mut d, 0, 0, MYSTICAL_ELF, Position::FaceUpAttack);
    activate(&mut d, HEART_OF_CLEAR_WATER, vec![CardRef::monster(0, 0)]);
    run(&mut d);
    activate(&mut d, TRIBUTE_TO_THE_DOOMED, vec![CardRef::monster(0, 0)]);
    run(&mut d);
    assert_eq!(monster(&d, 0, 0), Some(MYSTICAL_ELF));
}

#[test]
fn heart_of_clear_water_goes_at_1300_atk() {
    let mut d = duel(&[HEART_OF_CLEAR_WATER]);
    place(&mut d, 0, 0, BATTLE_OX, Position::FaceUpAttack);
    activate(&mut d, HEART_OF_CLEAR_WATER, vec![CardRef::monster(0, 0)]);
    run(&mut d);
    assert!(in_grave(&d, 0, HEART_OF_CLEAR_WATER));
}

#[test]
fn a_legendary_ocean_lowers_water_levels_in_the_hand() {
    let mut d = duel(&[KAIRYU_SHIN]);
    up(&mut d, 0, 0, A_LEGENDARY_OCEAN);
    d.players[0].spell_traps[0] = None;
    d.players[0].field_zone = Some(FieldCard::new(A_LEGENDARY_OCEAN, Position::FaceUpAttack, 0));
    assert!(d.legal_actions().contains(&Action::NormalSummon { hand_idx: 0, tributes: vec![] }), "Level 4 now");
    summon(&mut d, KAIRYU_SHIN);
    run(&mut d);
    assert_eq!(atk(&d, 0, 2), 2000);
}

#[test]
fn murasame_blade_is_not_destroyed_by_effects() {
    let mut d = duel(&[MURASAME_BLADE, MST]);
    place(&mut d, 0, 0, CELTIC_GUARDIAN, Position::FaceUpAttack);
    activate(&mut d, MURASAME_BLADE, vec![CardRef::monster(0, 0)]);
    run(&mut d);
    assert_eq!(atk(&d, 0, 0), 2200);
    let z = (0..5).find(|&z| st(&d, 0, z) == Some(MURASAME_BLADE)).unwrap();
    activate(&mut d, MST, vec![CardRef::spell_trap(0, z)]);
    run(&mut d);
    assert_eq!(st(&d, 0, z), Some(MURASAME_BLADE));
}

#[test]
fn smoke_grenade_destroyed_while_equipped_discards_from_the_opponents_hand() {
    let mut d = duel(&[SMOKE_GRENADE, MST]);
    d.players[1].hand = vec![SILVER_FANG, BATTLE_OX].into();
    place(&mut d, 0, 0, CELTIC_GUARDIAN, Position::FaceUpAttack);
    activate(&mut d, SMOKE_GRENADE, vec![CardRef::monster(0, 0)]);
    run(&mut d);
    let z = (0..5).find(|&z| st(&d, 0, z) == Some(SMOKE_GRENADE)).unwrap();
    activate(&mut d, MST, vec![CardRef::spell_trap(0, z)]);
    run(&mut d);
    assert!(in_grave(&d, 0, SMOKE_GRENADE));
    assert_eq!(d.players[1].hand.len(), 1);
}

#[test]
fn creature_swap_switches_the_monsters_each_player_picks() {
    let mut d = duel(&[CREATURE_SWAP]);
    place(&mut d, 0, 0, SILVER_FANG, Position::FaceUpAttack);
    place(&mut d, 1, 0, BATTLE_OX, Position::FaceUpAttack);
    activate(&mut d, CREATURE_SWAP, vec![]);
    run(&mut d);
    assert!(d.players[0].monsters.iter().flatten().any(|m| m.card == BATTLE_OX));
    assert!(d.players[1].monsters.iter().flatten().any(|m| m.card == SILVER_FANG));
}

#[test]
fn second_coin_toss_offers_a_redo_once_per_turn() {
    let mut d = duel(&[]);
    d.players[1].graveyard = vec![SILVER_FANG].into();
    up(&mut d, 0, 0, SECOND_COIN_TOSS);
    set_trap(&mut d, 0, 1, FIEND_COMEDIAN);
    set_trap(&mut d, 0, 2, FIEND_COMEDIAN);
    d.apply(Action::Activate { source: CardRef::spell_trap(0, 1), targets: vec![] }).unwrap();
    let mut asked = 0;
    loop {
        match d.prompt().kind {
            PromptKind::Window { .. } => {
                d.apply(Action::Pass).unwrap();
            }
            PromptKind::CallCoin { .. } => {
                d.apply(Action::CallCoin { heads: true }).unwrap();
            }
            PromptKind::Ask { .. } => {
                asked += 1;
                d.apply(Action::Answer { yes: true }).unwrap();
            }
            _ => break,
        }
    }
    assert_eq!(asked, 1);
    // Used this turn: the next toss stands.
    if d.players[1].graveyard.len() > 0 {
        d.apply(Action::Activate { source: CardRef::spell_trap(0, 2), targets: vec![] }).unwrap();
        let mut asked = 0;
        loop {
            match d.prompt().kind {
                PromptKind::Window { .. } => {
                    d.apply(Action::Pass).unwrap();
                }
                PromptKind::CallCoin { .. } => {
                    d.apply(Action::CallCoin { heads: true }).unwrap();
                }
                PromptKind::Ask { .. } => {
                    asked += 1;
                    d.apply(Action::Answer { yes: true }).unwrap();
                }
                _ => break,
            }
        }
        assert_eq!(asked, 0);
    }
}

#[test]
fn convulsion_of_nature_shows_the_deck_tops() {
    let mut d = duel(&[]);
    d.players[1].deck = vec![SILVER_FANG, BATTLE_OX].into();
    assert_eq!(d.deck_top_shown(1), None);
    up(&mut d, 0, 0, CONVULSION_OF_NATURE);
    assert_eq!(d.deck_top_shown(1), Some(BATTLE_OX));
}

#[test]
fn the_secret_of_the_bandit_discards_at_random_on_battle_damage() {
    let mut d = third_turn(&[SECRET_OF_THE_BANDIT]);
    d.players[1].hand = vec![SILVER_FANG, BATTLE_OX].into();
    place(&mut d, 0, 0, BATTLE_OX, Position::FaceUpAttack);
    activate(&mut d, SECRET_OF_THE_BANDIT, vec![CardRef::monster(0, 0)]);
    run(&mut d);
    to_phase(&mut d, Phase::Battle);
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Direct }).unwrap();
    run(&mut d);
    assert_eq!(d.players[1].hand.len(), 1);
}

#[test]
fn the_secret_of_the_bandit_only_in_main_phase_1() {
    let mut d = third_turn(&[SECRET_OF_THE_BANDIT]);
    place(&mut d, 0, 0, BATTLE_OX, Position::FaceUpAttack);
    to_phase(&mut d, Phase::Main2);
    assert!(options_at(&d, hand_ref(&d, 0, SECRET_OF_THE_BANDIT)).is_empty());
}

#[test]
fn after_the_struggle_destroys_the_monsters_that_battled() {
    let mut d = third_turn(&[AFTER_THE_STRUGGLE]);
    place(&mut d, 0, 0, BATTLE_OX, Position::FaceUpAttack);
    place(&mut d, 0, 1, SILVER_FANG, Position::FaceUpAttack);
    place(&mut d, 1, 0, GIANT_SOLDIER, Position::FaceUpDefense);
    activate(&mut d, AFTER_THE_STRUGGLE, vec![]);
    run(&mut d);
    to_phase(&mut d, Phase::Battle);
    attack_monster(&mut d, 0, 0);
    run(&mut d);
    assert_eq!(monster(&d, 1, 0), Some(GIANT_SOLDIER));
    to_phase(&mut d, Phase::Main2);
    assert!(in_grave(&d, 0, BATTLE_OX) && in_grave(&d, 1, GIANT_SOLDIER));
    assert_eq!(monster(&d, 0, 1), Some(SILVER_FANG), "it didn't battle");
}

#[test]
fn magic_reflector_spares_a_spell_once() {
    let mut d = duel(&[MAGIC_REFLECTOR, MST, MST]);
    up(&mut d, 0, 0, SPRING_OF_REBIRTH);
    activate(&mut d, MAGIC_REFLECTOR, vec![CardRef::spell_trap(0, 0)]);
    run(&mut d);
    activate(&mut d, MST, vec![CardRef::spell_trap(0, 0)]);
    run(&mut d);
    assert_eq!(st(&d, 0, 0), Some(SPRING_OF_REBIRTH), "the counter went instead");
    activate(&mut d, MST, vec![CardRef::spell_trap(0, 0)]);
    run(&mut d);
    assert!(in_grave(&d, 0, SPRING_OF_REBIRTH));
}

#[test]
fn spring_of_rebirth_gains_500_when_monsters_return_to_the_hand() {
    let mut d = duel(&[INABA_WHITE_RABBIT]);
    up(&mut d, 0, 0, SPRING_OF_REBIRTH);
    summon(&mut d, INABA_WHITE_RABBIT);
    run(&mut d);
    to_phase(&mut d, Phase::End);
    assert_eq!(d.players[0].lp, 8500);
}

#[test]
fn fengsheng_mirror_discards_a_spirit_from_the_opponents_hand() {
    let mut d = duel(&[FENGSHENG_MIRROR]);
    d.players[1].hand = vec![SILVER_FANG, YATA_GARASU].into();
    activate(&mut d, FENGSHENG_MIRROR, vec![]);
    run(&mut d);
    assert!(in_grave(&d, 1, YATA_GARASU));
    assert_eq!(d.players[1].hand.len(), 1);
}

// Traps.

#[test]
fn bubble_crash_cuts_each_player_to_5() {
    let mut d = duel(&[]);
    set_trap(&mut d, 0, 0, BUBBLE_CRASH);
    d.players[1].hand = vec![SILVER_FANG; 7].into();
    let source = CardRef::spell_trap(0, 0);
    let t = options_at(&d, source).into_iter().next().expect("it can be activated");
    d.apply(Action::Activate { source, targets: t }).unwrap();
    run(&mut d);
    assert_eq!(d.players[1].hand.len(), 5);
    assert!(d.players[0].hand.is_empty());
}

#[test]
fn royal_oppression_can_be_used_by_its_controllers_opponent() {
    let mut d = duel(&[MONSTER_REBORN]);
    d.players[0].graveyard = vec![BATTLE_OX].into();
    up(&mut d, 1, 0, ROYAL_OPPRESSION);
    activate(&mut d, MONSTER_REBORN, vec![CardRef::grave(0, 0)]);
    assert!(respond(&mut d, CardRef::spell_trap(1, 0), |_| true), "the opponent's Royal Oppression");
    run(&mut d);
    assert_eq!(d.players[1].lp, 7200);
    assert!(in_grave(&d, 0, BATTLE_OX), "not summoned");
}

#[test]
fn royal_oppression_can_be_used_by_its_controller() {
    let mut d = duel(&[MONSTER_REBORN]);
    d.players[0].graveyard = vec![BATTLE_OX].into();
    up(&mut d, 0, 0, ROYAL_OPPRESSION);
    // The controller's own: it answers their own Monster Reborn too.
    let source = hand_ref(&d, 0, MONSTER_REBORN);
    let t = options_at(&d, source).into_iter().next().unwrap();
    d.apply(Action::Activate { source, targets: t }).unwrap();
    // Player 1 passes; player 0 can then chain it.
    let mut used = false;
    for _ in 0..6 {
        if d.prompt().player == 0
            && let Some(t) = options_at(&d, CardRef::spell_trap(0, 0)).into_iter().next()
        {
            d.apply(Action::Activate { source: CardRef::spell_trap(0, 0), targets: t }).unwrap();
            used = true;
            break;
        }
        if !matches!(d.prompt().kind, PromptKind::Window { .. }) {
            break;
        }
        d.apply(Action::Pass).unwrap();
    }
    assert!(used);
    run(&mut d);
    assert_eq!(d.players[0].lp, 7200);
}

#[test]
fn bottomless_trap_hole_banishes_a_1500_atk_summon() {
    let mut d = duel(&[]);
    set_trap(&mut d, 0, 0, BOTTOMLESS_TRAP_HOLE);
    next_turn(&mut d, Phase::Main1);
    d.players[1].hand = vec![BATTLE_OX].into();
    d.apply(Action::NormalSummon { hand_idx: 0, tributes: vec![] }).unwrap();
    assert!(respond(&mut d, CardRef::spell_trap(0, 0), |_| true));
    run(&mut d);
    assert!(d.players[1].banished.iter().any(|&c| c == BATTLE_OX));
}

#[test]
fn bad_reaction_to_simochi_turns_gains_into_damage() {
    let mut d = duel(&[DIAN_KETO]);
    up(&mut d, 1, 0, BAD_REACTION_TO_SIMOCHI);
    activate(&mut d, DIAN_KETO, vec![]);
    run(&mut d);
    assert_eq!(d.players[0].lp, 7000);
}

#[test]
fn ominous_fortunetelling_deals_700_on_a_right_call() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, OMINOUS_FORTUNETELLING);
    next_turn(&mut d, Phase::Main1);
    d.players[1].hand = vec![SILVER_FANG; 3].into();
    next_turn(&mut d, Phase::Main1);
    // Declared "Monster" (the first option): right.
    assert_eq!(d.players[1].lp, 7300);
}

#[test]
fn spirits_invitation_costs_500_each_standby_with_no_chain() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, SPIRITS_INVITATION);
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main1);
    assert_eq!(d.players[0].lp, 7500);
    assert_eq!(st(&d, 0, 0), Some(SPIRITS_INVITATION));
}

#[test]
fn spirits_invitation_bounces_when_a_spirit_returns() {
    let mut d = duel(&[INABA_WHITE_RABBIT]);
    up(&mut d, 0, 0, SPIRITS_INVITATION);
    place(&mut d, 1, 0, BATTLE_OX, Position::FaceUpAttack);
    summon(&mut d, INABA_WHITE_RABBIT);
    run(&mut d);
    to_phase(&mut d, Phase::End);
    assert_eq!(monster(&d, 1, 0), None);
    assert!(d.players[1].hand.iter().any(|&c| c == BATTLE_OX));
}

#[test]
fn nutrient_z_gains_4000_before_2000_battle_damage() {
    let mut d = duel(&[]);
    set_trap(&mut d, 0, 0, NUTRIENT_Z);
    next_turn(&mut d, Phase::Main1);
    place(&mut d, 1, 0, SUMMONED_SKULL, Position::FaceUpAttack);
    to_phase(&mut d, Phase::Battle);
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Direct }).unwrap();
    assert!(respond(&mut d, CardRef::spell_trap(0, 0), |_| true));
    run(&mut d);
    assert_eq!(d.players[0].lp, 8000 + 4000 - 2500);
}

#[test]
fn drop_off_discards_the_card_drawn() {
    let mut d = duel(&[]);
    set_trap(&mut d, 0, 0, DROP_OFF);
    d.players[1].deck = vec![SILVER_FANG, BATTLE_OX].into();
    while d.phase != Phase::End {
        d.apply(Action::NextPhase).unwrap();
    }
    d.apply(Action::EndTurn).unwrap();
    assert!(respond(&mut d, CardRef::spell_trap(0, 0), |_| true), "after the normal draw");
    run(&mut d);
    assert!(in_grave(&d, 1, BATTLE_OX));
    assert!(d.players[1].hand.is_empty());
}

/// Player 0 at 1000 LP keeps `kept` with Last Turn Set; player 1's turn 2
/// starts (its Deck: Battle Ox under 2 MSTs) and Last Turn is activated in
/// its Draw Phase and resolved, the monster picked first each time.
fn last_turn(kept: CardId, pos: Position) -> Duel {
    let mut d = duel(&[MST]);
    d.players[0].lp = 1000;
    place(&mut d, 0, 0, kept, pos);
    place(&mut d, 0, 1, SILVER_FANG, Position::FaceUpAttack);
    set_trap(&mut d, 0, 0, LAST_TURN);
    d.players[1].deck = vec![BATTLE_OX, MST, MST].into();
    d.players[1].hand = vec![MST].into();
    place(&mut d, 1, 0, SUMMONED_SKULL, Position::FaceUpAttack);
    while d.phase != Phase::End {
        d.apply(Action::NextPhase).unwrap();
    }
    d.apply(Action::EndTurn).unwrap();
    assert!(respond(&mut d, CardRef::spell_trap(0, 0), |_| true), "Last Turn in their Draw Phase");
    run(&mut d);
    d
}

#[test]
fn last_turn_summons_battles_without_damage_then_goes_back_to_the_phase() {
    let d = last_turn(MYSTICAL_ELF, Position::FaceUpAttack);
    assert_eq!(d.phase, Phase::Draw, "the Draw Phase goes on after its Battle Phase");
    assert!(d.players[1].hand.is_empty() && in_grave(&d, 1, SUMMONED_SKULL) && in_grave(&d, 0, SILVER_FANG) && in_grave(&d, 0, MST), "the rest sent");
    assert!(d.players[1].monsters.iter().flatten().any(|m| m.card == BATTLE_OX), "summoned from the Deck");
    assert!(in_grave(&d, 0, MYSTICAL_ELF), "attacked and destroyed");
    assert_eq!((d.players[0].lp, d.players[1].lp), (1000, 8000), "no battle damage");
    assert!(d.result.is_none());
}

#[test]
fn last_turn_monster_can_still_attack_in_the_turns_battle_phase() {
    let mut d = last_turn(MYSTICAL_ELF, Position::FaceUpAttack);
    to_phase(&mut d, Phase::Battle);
    let z = d.players[1].monsters.iter().position(|m| m.as_ref().is_some_and(|m| m.card == BATTLE_OX)).unwrap();
    assert_eq!(attack_options(&d, z), vec![AttackTarget::Direct]);
    d.apply(Action::Attack { attacker: z, target: AttackTarget::Direct }).unwrap();
    run(&mut d);
    assert_eq!(d.result, Some(DuelResult::Win { winner: 1, reason: WinReason::LifePoints }));
}

#[test]
fn last_turn_wins_for_the_player_alone_with_a_monster_at_the_end_phase() {
    let mut d = last_turn(MYSTICAL_ELF, Position::FaceUpAttack);
    to_phase(&mut d, Phase::End);
    assert_eq!(d.result, Some(DuelResult::Win { winner: 1, reason: WinReason::CardEffect }));
}

#[test]
fn last_turn_is_a_draw_when_both_monsters_remain() {
    let mut d = last_turn(GIANT_SOLDIER, Position::FaceUpDefense);
    assert!(d.players[0].monsters.iter().flatten().any(|m| m.card == GIANT_SOLDIER));
    assert_eq!(d.players[1].lp, 8000, "no battle damage either way");
    to_phase(&mut d, Phase::End);
    assert_eq!(d.result, Some(DuelResult::Draw));
}

#[test]
fn last_turn_needs_1000_lp_or_less_in_the_opponents_turn() {
    let mut d = duel(&[]);
    d.players[0].lp = 1500;
    place(&mut d, 0, 0, SILVER_FANG, Position::FaceUpAttack);
    set_trap(&mut d, 0, 0, LAST_TURN);
    assert!(options_at(&d, CardRef::spell_trap(0, 0)).is_empty(), "not in its own turn");
    // Player 0 gets every window of player 1's turn: never usable above
    // 1000 LP, usable at 1000.
    d.set_full_chain(0, true);
    while d.phase != Phase::End {
        d.apply(Action::NextPhase).unwrap();
    }
    d.apply(Action::EndTurn).unwrap();
    assert!(matches!(d.prompt().kind, PromptKind::Window { .. }) && d.prompt().player == 0);
    assert!(options_at(&d, CardRef::spell_trap(0, 0)).is_empty(), "not above 1000 LP");
    d.players[0].lp = 1000;
    assert!(!options_at(&d, CardRef::spell_trap(0, 0)).is_empty(), "at 1000 LP");
}

// Fusion Monsters.

#[test]
fn super_robolady_swaps_for_super_roboyarou() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, SUPER_ROBOLADY, Position::FaceUpAttack);
    d.players[0].extra = vec![SUPER_ROBOYAROU].into();
    let source = CardRef::monster(0, 0);
    let t = options_at(&d, source).into_iter().next().expect("its effect");
    d.apply(Action::Activate { source, targets: t }).unwrap();
    run(&mut d);
    assert!(d.players[0].monsters.iter().flatten().any(|m| m.card == SUPER_ROBOYAROU));
    assert!(d.players[0].extra.iter().any(|&c| c == SUPER_ROBOLADY));
    let z = d.players[0].monsters.iter().position(|m| m.as_ref().is_some_and(|m| m.card == SUPER_ROBOYAROU)).unwrap();
    assert!(options_at(&d, CardRef::monster(0, z)).is_empty(), "not the turn it was Special Summoned");
}

// Structure Deck: Joey.

#[test]
fn command_knight_boosts_warriors_and_hides_behind_others() {
    let mut d = third_turn(&[]);
    place(&mut d, 1, 0, COMMAND_KNIGHT, Position::FaceUpAttack);
    place(&mut d, 1, 1, CELTIC_GUARDIAN, Position::FaceUpAttack);
    assert_eq!(atk(&d, 1, 1), 1800);
    assert_eq!(atk(&d, 1, 0), 1600);
    place(&mut d, 0, 0, BATTLE_OX, Position::FaceUpAttack);
    to_phase(&mut d, Phase::Battle);
    assert_eq!(attack_options(&d, 0), vec![AttackTarget::Monster(1)]);
}

#[test]
fn luminous_soldier_gains_500_against_dark() {
    let mut d = third_turn(&[]);
    place(&mut d, 0, 0, LUMINOUS_SOLDIER, Position::FaceUpAttack);
    place(&mut d, 1, 0, SUMMONED_SKULL, Position::FaceUpAttack);
    to_phase(&mut d, Phase::Battle);
    attack_monster(&mut d, 0, 0);
    run(&mut d);
    assert!(in_grave(&d, 1, SUMMONED_SKULL));
    assert_eq!(d.players[1].lp, 8000 - 100);
}
