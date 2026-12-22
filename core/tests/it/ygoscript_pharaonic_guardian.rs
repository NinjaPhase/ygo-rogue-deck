//! Pharaonic Guardian (OCG, 2002-03-21) and the promos and Structure Decks
//! from 2001-12-20 up to it. New here: monsters that turn themselves
//! face-down, 3-Tribute Summons (`can_tribute`), `double_tribute`, Traps the
//! turn they were Set or from the hand, `swap_deck_and_graveyard`,
//! `destroy_at_standby`, `destroy_in_standby`, `field_treated_as`,
//! `original_stats_while`, `gains_per_spell`, `destroyed_with`,
//! `make_direct_attack`, `choose_effect`, `roll_off`, `roll_die(again = 6)`,
//! `remember`, `protect_set_spell_traps`, `advance_turn_count`,
//! `skip_draw_phases`, `to_deck_face_up`, `direct_attack_this_turn`,
//! `piercing_this_turn`, `once_per_duel_by_name`, and the events
//! `turned_face_up`, `defeats`, `attacks_face_down`, `destroyed_while_set`
//! and `damage_step_end_flipped`.
#![allow(dead_code)]
use duel_core::action::AttackTarget;
use duel_core::engine::PromptKind;
use duel_core::event::Event;
use duel_core::state::FieldCard;
use duel_core::*;

const DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/data/cards");

const ARSENAL_BUG: CardId = 42364374;
const BATTLE_OX: CardId = 5053103;
const BIRDFACE: CardId = 45547649;
const BLUE_EYES: CardId = 89631139;
const BOOK_OF_LIFE: CardId = 2204140;
const BOOK_OF_MOON: CardId = 14087893;
const BOOK_OF_TAIYOU: CardId = 38699854;
const BOTTOMLESS_SHIFTING_SAND: CardId = 76532077;
const CALL_OF_THE_MUMMY: CardId = 4861205;
const COBRAMAN_SAKUZY: CardId = 75109441;
const CURSE_OF_ROYAL: CardId = 2926176;
const DARK_COFFIN: CardId = 1804528;
const DARK_DUST_SPIRIT: CardId = 89111398;
const DARK_HOLE: CardId = 53129443;
const DARK_MAGICIAN: CardId = 46986414;
const DARK_SCORPION_BURGLARS: CardId = 40933924;
const DES_LACOODA: CardId = 2326738;
const DES_VOLSTGALPH: CardId = 81059524;
const DICE_JAR: CardId = 3549275;
const DON_ZALOOG: CardId = 76922029;
const EIGHT_CLAWS_SCORPION: CardId = 14261867;
const EXARION_UNIVERSE: CardId = 63749102;
const EXCHANGE_OF_THE_SPIRIT: CardId = 17484499;
const FOREST: CardId = 87430998;
const FUSHIOH_RICHIE: CardId = 39711336;
const GIANT_AXE_MUMMY: CardId = 78266168;
const GIANT_SOLDIER: CardId = 13039848;
const GILFORD_THE_LIGHTNING: CardId = 36354007;
const GORA_TURTLE: CardId = 80233946;
const GREAT_DEZARD: CardId = 88989706;
const GUARDIAN_SPHINX: CardId = 40659562;
const HARPIE_LADY: CardId = 76812113;
const HEAVY_STORM: CardId = 19613556;
const JOWLS_OF_DARK_DEMISE: CardId = 5257687;
const JUST_DESSERTS: CardId = 24068492;
const KAISER_SEA_HORSE: CardId = 17444133;
const KING_TIGER_WANGHU: CardId = 83986578;
const KRYUEL: CardId = 82642348;
const LEGENDARY_FIEND: CardId = 99747800;
const LIGHTFORCE_SWORD: CardId = 49587034;
const MAIDEN_OF_THE_AQUA: CardId = 17214465;
const MAKYURA_THE_DESTRUCTOR: CardId = 21593977;
const MANGA_RYU_RAN: CardId = 38369349;
const MAN_EATER_BUG: CardId = 54652250;
const MIRAGE_OF_NIGHTMARE: CardId = 41482598;
const MOISTURE_CREATURE: CardId = 75285069;
const MST: CardId = 5318639;
const MUCUS_YOLK: CardId = 70307656;
const MYSTICAL_BEAST_OF_SERKET: CardId = 89194033;
const MYSTICAL_ELF: CardId = 15025844;
const NEEDLE_CEILING: CardId = 38411870;
const NEEDLE_WALL: CardId = 38299233;
const OOKAZI: CardId = 19523799;
const ORDEAL_OF_A_TRAVELER: CardId = 39537362;
const PHARAOHS_TREASURE: CardId = 63571750;
const POISON_MUMMY: CardId = 43716289;
const PYRAMID_ENERGY: CardId = 76754619;
const PYRAMID_TURTLE: CardId = 77044671;
const PYRO_CLOCK: CardId = 1082946;
const RAIGEKI: CardId = 12580477;
const RECKLESS_GREED: CardId = 37576645;
const ROYAL_KEEPER: CardId = 16509093;
const SASUKE_SAMURAI: CardId = 16222645;
const SECRET_PASS: CardId = 77876207;
const SERVANT_OF_CATABOLISM: CardId = 2792265;
const SILVER_FANG: CardId = 90357090;
const SKULL_SERVANT: CardId = 32274490;
const STATUE_OF_THE_WICKED: CardId = 65810489;
const SUMMONED_SKULL: CardId = 70781052;
const SWARM_OF_LOCUSTS: CardId = 41872150;
const SWARM_OF_SCARABS: CardId = 15383415;
const SWORDS_OF_REVEALING_LIGHT: CardId = 72302403;
const TEMPLE_OF_THE_KINGS: CardId = 29762407;
const TIMEATER: CardId = 44913552;
const TIMIDITY: CardId = 40350910;
const TOON_CANNON_SOLDIER: CardId = 79875176;
const TOON_DARK_MAGICIAN_GIRL: CardId = 90960358;
const TOON_DEFENSE: CardId = 43509019;
const TOON_GEMINI_ELF: CardId = 42386471;
const TOON_GOBLIN_ATTACK_FORCE: CardId = 15270885;
const TOON_MASKED_SORCERER: CardId = 16392422;
const TOON_TABLE_OF_CONTENTS: CardId = 89997728;
const TOON_WORLD: CardId = 15259703;
const TORNADO_WALL: CardId = 18605135;
const TRAP_DUSTSHOOT: CardId = 64697231;
const TRIBUTE_TO_THE_DOOMED: CardId = 79759861;
const TUTAN_MASK: CardId = 3149764;
const VAMPIRE_LORD: CardId = 53839837;
const VISER_DES: CardId = 56043446;
const WABOKU: CardId = 12607053;
const WANDERING_MUMMY: CardId = 42994702;
const WICKED_TOKEN: CardId = 65810490;
const ZOMBYRA: CardId = 88472456;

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
    run_events(d);
}

/// `run`, with the events.
fn run_events(d: &mut Duel) -> Vec<Event> {
    let mut ev = pass_windows(d);
    while let PromptKind::ChooseTargets { source } = d.prompt().kind {
        let targets = options_at(d, source).into_iter().next().unwrap_or_default();
        ev.extend(d.apply(Action::Activate { source, targets }).unwrap());
        ev.extend(pass_windows(d));
    }
    ev
}

/// Pass windows and use triggers up to a prompt `at` takes.
fn run_to(d: &mut Duel, at: impl Fn(&PromptKind) -> bool) {
    loop {
        let kind = d.prompt().kind;
        if at(&kind) {
            return;
        }
        let a = match kind {
            PromptKind::Window { .. } => Action::Pass,
            PromptKind::ChooseTargets { source } => {
                Action::Activate { source, targets: options_at(d, source).into_iter().next().unwrap_or_default() }
            }
            k => panic!("{k:?}"),
        };
        d.apply(a).unwrap();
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

/// Set player 1's monster in zone 0 on player 0's turn-3 Battle Phase, with
/// player 0's `id` in zone 0.
fn battle_with(id: CardId, theirs: CardId, pos: Position) -> Duel {
    let mut d = third_turn(&[]);
    place(&mut d, 0, 0, id, Position::FaceUpAttack);
    place(&mut d, 1, 0, theirs, pos);
    to_phase(&mut d, Phase::Battle);
    d
}

fn attack_directly(d: &mut Duel, attacker: usize) {
    d.apply(Action::Attack { attacker, target: AttackTarget::Direct }).unwrap();
}

fn pos_of(d: &Duel, p: PlayerId, z: usize) -> Option<Position> {
    d.players[p].monsters[z].as_ref().map(|m| m.position)
}

fn find_monster(d: &Duel, p: PlayerId, id: CardId) -> Option<usize> {
    d.players[p].monsters.iter().position(|m| m.as_ref().is_some_and(|m| m.card == id))
}

/// The zone `z` monster of player 0 uses its own effect.
fn use_monster(d: &mut Duel, z: usize) {
    let source = CardRef::monster(0, z);
    let targets = options_at(d, source).into_iter().next().expect("its effect can be used");
    d.apply(Action::Activate { source, targets }).unwrap();
    pass_windows(d);
}

fn use_st(d: &mut Duel, z: usize) {
    let source = CardRef::spell_trap(0, z);
    let targets = options_at(d, source).into_iter().next().expect("it can be used");
    d.apply(Action::Activate { source, targets }).unwrap();
}

// The promos.

#[test]
fn toon_dark_magician_girl_attacks_directly_the_turn_it_is_summoned() {
    let mut d = third_turn(&[TOON_DARK_MAGICIAN_GIRL]);
    up(&mut d, 0, 0, TOON_WORLD);
    place(&mut d, 0, 0, SILVER_FANG, Position::FaceUpAttack);
    place(&mut d, 1, 0, BATTLE_OX, Position::FaceUpAttack);
    d.players[1].graveyard = vec![DARK_MAGICIAN].into();
    let source = hand_ref(&d, 0, TOON_DARK_MAGICIAN_GIRL);
    let targets = options_at(&d, source).into_iter().next().expect("by its Tribute");
    d.apply(Action::Activate { source, targets }).unwrap();
    run(&mut d);
    let z = find_monster(&d, 0, TOON_DARK_MAGICIAN_GIRL).expect("summoned");
    assert_eq!(atk(&d, 0, z), 2300);
    to_phase(&mut d, Phase::Battle);
    assert!(attack_options(&d, z).contains(&AttackTarget::Direct));
    let lp = d.players[0].lp;
    attack_directly(&mut d, z);
    run(&mut d);
    assert_eq!(d.players[0].lp, lp, "no LP to attack");
    assert_eq!(d.players[1].lp, 8000 - 2300);
}

#[test]
fn exarion_universe_loses_400_and_pierces() {
    let mut d = battle_with(EXARION_UNIVERSE, SILVER_FANG, Position::FaceUpDefense); // 800 DEF
    attack_monster(&mut d, 0, 0);
    assert!(respond(&mut d, CardRef::monster(0, 0), |_| true));
    run(&mut d);
    assert_eq!(atk(&d, 0, 0), 1400);
    assert_eq!(d.players[1].lp, 8000 - 600);
}

#[test]
fn exarion_universe_not_against_attack_position() {
    let mut d = battle_with(EXARION_UNIVERSE, SILVER_FANG, Position::FaceUpAttack);
    attack_monster(&mut d, 0, 0);
    assert!(!respond(&mut d, CardRef::monster(0, 0), |_| true));
}

#[test]
fn gilford_tributes_3_only_while_the_opponent_has_a_monster() {
    let mut d = duel(&[GILFORD_THE_LIGHTNING]);
    for z in 0..3 {
        place(&mut d, 0, z, SILVER_FANG, Position::FaceUpAttack);
    }
    let three = |d: &Duel, set: bool| {
        d.legal_actions().iter().any(|a| match a {
            Action::NormalSummon { tributes, .. } => !set && tributes.len() == 3,
            Action::SetMonster { tributes, .. } => set && tributes.len() == 3,
            _ => false,
        })
    };
    assert!(!three(&d, false));
    place(&mut d, 1, 0, BATTLE_OX, Position::FaceUpAttack);
    place(&mut d, 1, 1, SILVER_FANG, Position::FaceDownDefense);
    assert!(three(&d, false));
    assert!(!three(&d, true), "not Set");
    d.apply(Action::NormalSummon { hand_idx: 0, tributes: vec![0, 1, 2] }).unwrap();
    run(&mut d);
    assert!(find_monster(&d, 0, GILFORD_THE_LIGHTNING).is_some());
    assert!(d.players[1].monsters.iter().all(Option::is_none));
}

#[test]
fn gilford_with_2_tributes_destroys_nothing() {
    let mut d = duel(&[GILFORD_THE_LIGHTNING]);
    place(&mut d, 0, 0, SILVER_FANG, Position::FaceUpAttack);
    place(&mut d, 0, 1, SILVER_FANG, Position::FaceUpAttack);
    place(&mut d, 1, 0, BATTLE_OX, Position::FaceUpAttack);
    d.apply(Action::NormalSummon { hand_idx: 0, tributes: vec![0, 1] }).unwrap();
    run(&mut d);
    assert_eq!(monster(&d, 1, 0), Some(BATTLE_OX));
}

#[test]
fn moisture_creature_with_3_tributes_destroys_their_spells_and_traps() {
    let mut d = duel(&[MOISTURE_CREATURE]);
    for z in 0..3 {
        place(&mut d, 0, z, SILVER_FANG, Position::FaceUpAttack);
    }
    set_trap(&mut d, 0, 0, WABOKU);
    set_trap(&mut d, 1, 0, WABOKU);
    set_trap(&mut d, 1, 3, MST);
    d.players[1].field_zone = Some(FieldCard::new(FOREST, Position::FaceUpAttack, 0));
    d.apply(Action::NormalSummon { hand_idx: 0, tributes: vec![0, 1, 2] }).unwrap();
    run(&mut d);
    assert!(d.players[1].spell_traps.iter().all(Option::is_none) && d.players[1].field_zone.is_none());
    assert_eq!(st(&d, 0, 0), Some(WABOKU));
}

#[test]
fn des_volstgalph_deals_500_and_gains_per_spell() {
    let mut d = third_turn(&[OOKAZI, OOKAZI]);
    place(&mut d, 0, 0, DES_VOLSTGALPH, Position::FaceUpAttack);
    place(&mut d, 1, 0, BATTLE_OX, Position::FaceUpAttack);
    activate(&mut d, OOKAZI, vec![]);
    run(&mut d);
    activate(&mut d, OOKAZI, vec![]);
    run(&mut d);
    assert_eq!(atk(&d, 0, 0), 2600);
    let lp = d.players[1].lp;
    to_phase(&mut d, Phase::Battle);
    attack_monster(&mut d, 0, 0);
    run(&mut d);
    assert_eq!(d.players[1].lp, lp - 900 - 500);
    next_turn(&mut d, Phase::Main1);
    assert_eq!(atk(&d, 0, 0), 2200);
}

#[test]
fn temple_of_the_kings_lets_one_trap_be_used_the_turn_it_is_set() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, TEMPLE_OF_THE_KINGS);
    let turn = d.turn;
    for z in [1, 2] {
        d.players[0].spell_traps[z] = Some(FieldCard::new(JUST_DESSERTS, Position::FaceDownDefense, turn));
    }
    place(&mut d, 1, 0, BATTLE_OX, Position::FaceUpAttack);
    assert!(!options_at(&d, CardRef::spell_trap(0, 1)).is_empty());
    use_st(&mut d, 1);
    run(&mut d);
    assert_eq!(d.players[1].lp, 7500);
    assert!(options_at(&d, CardRef::spell_trap(0, 2)).is_empty(), "1 a turn");
}

#[test]
fn a_trap_set_this_turn_needs_the_temple() {
    let mut d = duel(&[]);
    let turn = d.turn;
    d.players[0].spell_traps[1] = Some(FieldCard::new(JUST_DESSERTS, Position::FaceDownDefense, turn));
    place(&mut d, 1, 0, BATTLE_OX, Position::FaceUpAttack);
    assert!(options_at(&d, CardRef::spell_trap(0, 1)).is_empty());
}

#[test]
fn temple_of_the_kings_sends_serket_to_summon_from_the_deck() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, TEMPLE_OF_THE_KINGS);
    place(&mut d, 0, 0, MYSTICAL_BEAST_OF_SERKET, Position::FaceUpAttack);
    for z in 1..5 {
        place(&mut d, 0, z, SILVER_FANG, Position::FaceUpAttack);
    }
    d.players[0].deck = vec![BLUE_EYES].into();
    use_st(&mut d, 0);
    run(&mut d);
    assert!(in_grave(&d, 0, MYSTICAL_BEAST_OF_SERKET) && in_grave(&d, 0, TEMPLE_OF_THE_KINGS));
    assert_eq!(monster(&d, 0, 0), Some(BLUE_EYES));
}

#[test]
fn mystical_beast_of_serket_banishes_and_grows() {
    let mut d = third_turn(&[]);
    up(&mut d, 0, 0, TEMPLE_OF_THE_KINGS);
    place(&mut d, 0, 0, MYSTICAL_BEAST_OF_SERKET, Position::FaceUpAttack);
    place(&mut d, 1, 0, BATTLE_OX, Position::FaceUpAttack);
    to_phase(&mut d, Phase::Battle);
    attack_monster(&mut d, 0, 0);
    run(&mut d);
    assert!(d.players[1].banished.contains(&BATTLE_OX));
    assert_eq!(atk(&d, 0, 0), 3000);
}

#[test]
fn mystical_beast_of_serket_goes_without_the_temple() {
    let mut d = duel(&[OOKAZI]);
    place(&mut d, 0, 0, MYSTICAL_BEAST_OF_SERKET, Position::FaceUpAttack);
    activate(&mut d, OOKAZI, vec![]);
    run(&mut d);
    assert!(in_grave(&d, 0, MYSTICAL_BEAST_OF_SERKET));
}

#[test]
fn makyura_lets_one_trap_be_used_from_the_hand() {
    let mut d = duel(&[TRIBUTE_TO_THE_DOOMED, SILVER_FANG, JUST_DESSERTS, JUST_DESSERTS]);
    place(&mut d, 0, 0, MAKYURA_THE_DESTRUCTOR, Position::FaceUpAttack);
    place(&mut d, 1, 0, BATTLE_OX, Position::FaceUpAttack);
    assert!(options_at(&d, hand_ref(&d, 0, JUST_DESSERTS)).is_empty());
    let source = hand_ref(&d, 0, TRIBUTE_TO_THE_DOOMED);
    let (cost, target) = (hand_ref(&d, 0, SILVER_FANG), CardRef::monster(0, 0));
    d.apply(Action::Activate { source, targets: vec![cost, target] }).unwrap();
    run(&mut d);
    let source = hand_ref(&d, 0, JUST_DESSERTS);
    assert!(!options_at(&d, source).is_empty());
    d.apply(Action::Activate { source, targets: vec![] }).unwrap();
    run(&mut d);
    assert_eq!(d.players[1].lp, 7500);
    assert!(options_at(&d, hand_ref(&d, 0, JUST_DESSERTS)).is_empty(), "only 1");
}

#[test]
fn exchange_of_the_spirit_swaps_deck_and_graveyard_once_a_duel() {
    let mut d = duel(&[EXCHANGE_OF_THE_SPIRIT]);
    set_trap(&mut d, 0, 0, EXCHANGE_OF_THE_SPIRIT);
    set_trap(&mut d, 0, 1, EXCHANGE_OF_THE_SPIRIT);
    d.players[0].graveyard = vec![BATTLE_OX; 15].into();
    d.players[1].graveyard = vec![BATTLE_OX; 14].into();
    assert!(options_at(&d, CardRef::spell_trap(0, 0)).is_empty());
    d.players[1].graveyard = vec![BATTLE_OX; 16].into();
    let decks = [d.players[0].deck.len(), d.players[1].deck.len()];
    use_st(&mut d, 0);
    run(&mut d);
    assert_eq!(d.players[0].lp, 7000);
    assert_eq!((d.players[0].deck.len(), d.players[1].deck.len()), (15, 16));
    assert_eq!((d.players[0].graveyard.len(), d.players[1].graveyard.len()), (decks[0] + 1, decks[1]));
    assert!(options_at(&d, CardRef::spell_trap(0, 1)).is_empty(), "once per Duel");
}

#[test]
fn kaiser_sea_horse_is_2_tributes_for_a_light_monster() {
    let one = |d: &Duel| d.legal_actions().iter().any(|a| matches!(a, Action::NormalSummon { tributes, .. } if *tributes == vec![0]));
    let mut d = duel(&[BLUE_EYES]);
    place(&mut d, 0, 0, KAISER_SEA_HORSE, Position::FaceUpAttack);
    assert!(one(&d));
    d.apply(Action::NormalSummon { hand_idx: 0, tributes: vec![0] }).unwrap();
    run(&mut d);
    assert!(find_monster(&d, 0, BLUE_EYES).is_some());
    // Not for a DARK one.
    let mut d = duel(&[DARK_MAGICIAN]);
    place(&mut d, 0, 0, KAISER_SEA_HORSE, Position::FaceUpAttack);
    assert!(!one(&d));
}

#[test]
fn vampire_lord_has_the_opponent_send_the_declared_kind() {
    let mut d = third_turn(&[]);
    place(&mut d, 0, 0, VAMPIRE_LORD, Position::FaceUpAttack);
    d.players[1].deck = vec![SILVER_FANG, OOKAZI, WABOKU, SILVER_FANG].into();
    to_phase(&mut d, Phase::Battle);
    attack_directly(&mut d, 0);
    run_to(&mut d, |k| matches!(k, PromptKind::Declare { .. }));
    assert_eq!(d.prompt().player, 0);
    d.apply(Action::Declare { index: 2 }).unwrap();
    assert_eq!(d.prompt().player, 1, "the opponent picks it");
    run(&mut d);
    assert!(in_grave(&d, 1, WABOKU) && !in_grave(&d, 1, OOKAZI));
}

#[test]
fn vampire_lord_comes_back_in_its_next_standby_phase() {
    // Destroyed by the opponent's Dark Hole in their turn.
    let mut d = duel(&[]);
    place(&mut d, 0, 0, VAMPIRE_LORD, Position::FaceUpAttack);
    next_turn(&mut d, Phase::Main1);
    d.players[1].hand = vec![RAIGEKI].into();
    let source = hand_ref(&d, 1, RAIGEKI);
    d.apply(Action::Activate { source, targets: vec![] }).unwrap();
    run(&mut d);
    assert!(in_grave(&d, 0, VAMPIRE_LORD));
    next_turn(&mut d, Phase::Main1);
    assert!(find_monster(&d, 0, VAMPIRE_LORD).is_some());
}

#[test]
fn vampire_lord_stays_gone_after_its_own_dark_hole() {
    let mut d = duel(&[DARK_HOLE]);
    place(&mut d, 0, 0, VAMPIRE_LORD, Position::FaceUpAttack);
    activate(&mut d, DARK_HOLE, vec![]);
    run(&mut d);
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main1);
    assert!(in_grave(&d, 0, VAMPIRE_LORD));
}

#[test]
fn viser_des_destroys_its_target_in_the_third_standby_phase() {
    let mut d = duel(&[VISER_DES]);
    place(&mut d, 1, 0, BATTLE_OX, Position::FaceUpDefense);
    summon(&mut d, VISER_DES);
    run(&mut d);
    for k in 1..=3 {
        assert_eq!(monster(&d, 1, 0), Some(BATTLE_OX), "before Standby Phase {k}");
        next_turn(&mut d, Phase::End);
        next_turn(&mut d, Phase::Main1);
    }
    assert_eq!(monster(&d, 1, 0), None);
}

#[test]
fn viser_des_survives_battle_while_its_target_is_there() {
    let mut d = duel(&[VISER_DES]);
    place(&mut d, 1, 0, BATTLE_OX, Position::FaceUpAttack);
    summon(&mut d, VISER_DES);
    run(&mut d);
    let z = find_monster(&d, 0, VISER_DES).unwrap();
    next_turn(&mut d, Phase::Battle);
    attack_monster(&mut d, 0, z);
    run(&mut d);
    assert_eq!(monster(&d, 0, z), Some(VISER_DES));
    assert_eq!(d.players[0].lp, 8000 - 1200);
}

#[test]
fn legendary_fiend_gains_700_each_standby() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, LEGENDARY_FIEND, Position::FaceUpAttack);
    for _ in 0..4 {
        next_turn(&mut d, Phase::Main1);
    }
    assert_eq!(atk(&d, 0, 0), 1500 + 1400);
}

// Structure Deck: Pegasus.

#[test]
fn a_newer_toon_waits_a_turn_and_attacks_directly_with_toon_world() {
    let mut d = third_turn(&[TOON_GEMINI_ELF]);
    summon(&mut d, TOON_GEMINI_ELF);
    run(&mut d);
    let z = find_monster(&d, 0, TOON_GEMINI_ELF).unwrap();
    to_phase(&mut d, Phase::Battle);
    assert!(attack_options(&d, z).is_empty(), "not the turn it is Summoned");
    let mut d = third_turn(&[]);
    place(&mut d, 0, 0, TOON_GEMINI_ELF, Position::FaceUpAttack);
    place(&mut d, 1, 0, BATTLE_OX, Position::FaceUpAttack);
    d.players[1].hand = vec![OOKAZI].into();
    to_phase(&mut d, Phase::Battle);
    assert!(!attack_options(&d, 0).contains(&AttackTarget::Direct));
    up(&mut d, 0, 0, TOON_WORLD);
    assert!(attack_options(&d, 0).contains(&AttackTarget::Direct));
    place(&mut d, 1, 1, TOON_CANNON_SOLDIER, Position::FaceUpAttack);
    assert!(!attack_options(&d, 0).contains(&AttackTarget::Direct));
    d.players[1].monsters[1] = None;
    let lp = d.players[0].lp;
    attack_directly(&mut d, 0);
    run(&mut d);
    assert_eq!((d.players[0].lp, d.players[1].lp), (lp, 6100));
    assert!(in_grave(&d, 1, OOKAZI), "a random discard");
}

#[test]
fn a_newer_toon_is_destroyed_with_toon_world() {
    let mut d = duel(&[MST]);
    up(&mut d, 0, 0, TOON_WORLD);
    place(&mut d, 0, 0, TOON_MASKED_SORCERER, Position::FaceUpAttack);
    place(&mut d, 0, 1, SILVER_FANG, Position::FaceUpAttack);
    activate(&mut d, MST, vec![CardRef::spell_trap(0, 0)]);
    run(&mut d);
    assert!(in_grave(&d, 0, TOON_MASKED_SORCERER));
    assert_eq!(monster(&d, 0, 1), Some(SILVER_FANG));
}

#[test]
fn toon_cannon_soldier_tributes_for_500() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, TOON_CANNON_SOLDIER, Position::FaceUpAttack);
    place(&mut d, 0, 1, SILVER_FANG, Position::FaceUpAttack);
    let source = CardRef::monster(0, 0);
    d.apply(Action::Activate { source, targets: vec![CardRef::monster(0, 1)] }).unwrap();
    run(&mut d);
    assert_eq!(d.players[1].lp, 7500);
}

#[test]
fn toon_goblin_attack_force_goes_to_defense() {
    let mut d = third_turn(&[]);
    place(&mut d, 0, 0, TOON_GOBLIN_ATTACK_FORCE, Position::FaceUpAttack);
    to_phase(&mut d, Phase::Battle);
    attack_directly(&mut d, 0);
    run(&mut d);
    to_phase(&mut d, Phase::Main2);
    assert_eq!(pos_of(&d, 0, 0), Some(Position::FaceUpDefense));
}

#[test]
fn toon_table_of_contents_finds_a_toon_card() {
    let mut d = duel(&[TOON_TABLE_OF_CONTENTS]);
    d.players[0].deck = vec![SILVER_FANG, MANGA_RYU_RAN, SILVER_FANG].into();
    activate(&mut d, TOON_TABLE_OF_CONTENTS, vec![]);
    run(&mut d);
    assert_eq!(d.players[0].hand.to_vec(), vec![MANGA_RYU_RAN]);
}

#[test]
fn toon_defense_makes_the_attack_direct() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, TOON_DEFENSE);
    place(&mut d, 0, 0, TOON_MASKED_SORCERER, Position::FaceUpAttack);
    place(&mut d, 1, 0, BATTLE_OX, Position::FaceUpAttack);
    next_turn(&mut d, Phase::Battle);
    attack_monster(&mut d, 0, 0);
    run(&mut d);
    assert_eq!(monster(&d, 0, 0), Some(TOON_MASKED_SORCERER));
    assert_eq!(d.players[0].lp, 8000 - 1700);
}

#[test]
fn toon_defense_not_against_a_monster_that_cannot_attack_directly() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, TOON_DEFENSE);
    place(&mut d, 0, 0, TOON_MASKED_SORCERER, Position::FaceUpAttack);
    place(&mut d, 1, 0, ZOMBYRA, Position::FaceUpAttack);
    next_turn(&mut d, Phase::Battle);
    attack_monster(&mut d, 0, 0);
    run(&mut d);
    assert_eq!(monster(&d, 0, 0), None);
}

// Pharaonic Guardian: monsters.

#[test]
fn a_monster_turns_itself_face_down_once_a_turn() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, DES_LACOODA, Position::FaceUpAttack);
    use_monster(&mut d, 0);
    assert_eq!(pos_of(&d, 0, 0), Some(Position::FaceDownDefense));
    assert!(options_at(&d, CardRef::monster(0, 0)).is_empty());
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main1);
    let hand = d.players[0].hand.len();
    d.apply(Action::FlipSummon { zone: 0 }).unwrap();
    run(&mut d);
    assert_eq!(d.players[0].hand.len(), hand + 1);
    assert!(!options_at(&d, CardRef::monster(0, 0)).is_empty(), "again this turn");
}

#[test]
fn royal_keeper_gains_300_when_flipped() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, ROYAL_KEEPER, Position::FaceDownDefense);
    d.apply(Action::FlipSummon { zone: 0 }).unwrap();
    run(&mut d);
    assert_eq!((atk(&d, 0, 0), d.def(CardRef::monster(0, 0))), (1900, 2000));
    next_turn(&mut d, Phase::Main1);
    assert_eq!(atk(&d, 0, 0), 1600);
}

#[test]
fn guardian_sphinx_returns_their_monsters() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, GUARDIAN_SPHINX, Position::FaceDownDefense);
    place(&mut d, 1, 0, BATTLE_OX, Position::FaceUpAttack);
    place(&mut d, 1, 1, SILVER_FANG, Position::FaceDownDefense);
    d.apply(Action::FlipSummon { zone: 0 }).unwrap();
    run(&mut d);
    assert_eq!(d.players[1].hand.len(), 2);
}

#[test]
fn swarms_destroy_a_card_when_flip_summoned() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, SWARM_OF_SCARABS, Position::FaceDownDefense);
    place(&mut d, 0, 1, SWARM_OF_LOCUSTS, Position::FaceDownDefense);
    place(&mut d, 1, 0, BATTLE_OX, Position::FaceUpAttack);
    set_trap(&mut d, 1, 0, WABOKU);
    d.apply(Action::FlipSummon { zone: 0 }).unwrap();
    run(&mut d);
    d.apply(Action::FlipSummon { zone: 1 }).unwrap();
    run(&mut d);
    assert_eq!((monster(&d, 1, 0), st(&d, 1, 0)), (None, None));
}

#[test]
fn wandering_mummy_rearranges_the_face_down_monsters() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, WANDERING_MUMMY, Position::FaceUpAttack);
    place(&mut d, 0, 1, BATTLE_OX, Position::FaceDownDefense);
    place(&mut d, 0, 3, SILVER_FANG, Position::FaceDownDefense);
    let source = CardRef::monster(0, 0);
    d.apply(Action::Activate { source, targets: vec![] }).unwrap();
    while !matches!(d.prompt().kind, PromptKind::Pick { .. }) {
        d.apply(Action::Pass).unwrap();
    }
    for z in [3, 0, 1] {
        d.apply(Action::Pick { card: CardRef::monster(0, z) }).unwrap();
    }
    run(&mut d);
    assert_eq!([monster(&d, 0, 0), monster(&d, 0, 1), monster(&d, 0, 3)], [Some(SILVER_FANG), Some(WANDERING_MUMMY), Some(BATTLE_OX)]);
    assert_eq!(pos_of(&d, 0, 1), Some(Position::FaceDownDefense));
}

#[test]
fn giant_axe_mummy_destroys_a_weaker_attacker() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, GIANT_AXE_MUMMY, Position::FaceDownDefense); // 2000 DEF
    place(&mut d, 1, 0, BATTLE_OX, Position::FaceUpAttack);
    next_turn(&mut d, Phase::Battle);
    attack_monster(&mut d, 0, 0);
    run(&mut d);
    assert!(in_grave(&d, 1, BATTLE_OX));
    assert_eq!(monster(&d, 0, 0), Some(GIANT_AXE_MUMMY));
    // Face-up already: nothing.
    let mut d = duel(&[]);
    place(&mut d, 0, 0, GIANT_AXE_MUMMY, Position::FaceUpDefense);
    place(&mut d, 1, 0, BATTLE_OX, Position::FaceUpAttack);
    next_turn(&mut d, Phase::Battle);
    attack_monster(&mut d, 0, 0);
    run(&mut d);
    assert_eq!(monster(&d, 1, 0), Some(BATTLE_OX));
}

#[test]
fn eight_claws_scorpion_has_2400_against_a_face_down_monster() {
    let mut d = battle_with(EIGHT_CLAWS_SCORPION, MYSTICAL_ELF, Position::FaceDownDefense); // 2000 DEF
    attack_monster(&mut d, 0, 0);
    run(&mut d);
    assert!(in_grave(&d, 1, MYSTICAL_ELF));
    assert_eq!(atk(&d, 0, 0), 300);
    let mut d = battle_with(EIGHT_CLAWS_SCORPION, MYSTICAL_ELF, Position::FaceUpDefense);
    attack_monster(&mut d, 0, 0);
    run(&mut d);
    assert_eq!(monster(&d, 1, 0), Some(MYSTICAL_ELF));
}

#[test]
fn sasuke_samurai_destroys_a_face_down_monster_unflipped() {
    let mut d = battle_with(SASUKE_SAMURAI, MAN_EATER_BUG, Position::FaceDownDefense);
    attack_monster(&mut d, 0, 0);
    let ev = pass_windows(&mut d);
    assert!(!ev.iter().any(|e| matches!(e, Event::Flip { .. })));
    run(&mut d);
    assert!(in_grave(&d, 1, MAN_EATER_BUG));
    assert_eq!(monster(&d, 0, 0), Some(SASUKE_SAMURAI), "no FLIP effect");
    assert_eq!(d.prompt().kind, PromptKind::Idle);
}

#[test]
fn king_tiger_wanghu_destroys_a_weak_summon() {
    let mut d = duel(&[SILVER_FANG]);
    place(&mut d, 0, 0, KING_TIGER_WANGHU, Position::FaceUpAttack);
    summon(&mut d, SILVER_FANG);
    run(&mut d);
    assert!(in_grave(&d, 0, SILVER_FANG));
    let mut d = duel(&[BATTLE_OX]);
    place(&mut d, 0, 0, KING_TIGER_WANGHU, Position::FaceUpAttack);
    summon(&mut d, BATTLE_OX);
    run(&mut d);
    assert!(!in_grave(&d, 0, BATTLE_OX));
}

#[test]
fn great_dezard_after_2_kills_becomes_fushioh_richie() {
    let mut d = third_turn(&[]);
    place(&mut d, 0, 0, GREAT_DEZARD, Position::FaceUpAttack);
    place(&mut d, 1, 0, BATTLE_OX, Position::FaceUpAttack);
    d.players[0].deck = vec![FUSHIOH_RICHIE; 5].into();
    to_phase(&mut d, Phase::Battle);
    attack_monster(&mut d, 0, 0);
    run(&mut d);
    to_phase(&mut d, Phase::Main2);
    assert!(options_at(&d, CardRef::monster(0, 0)).is_empty(), "1 is not enough");
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main1);
    place(&mut d, 1, 0, BATTLE_OX, Position::FaceUpAttack);
    to_phase(&mut d, Phase::Battle);
    attack_monster(&mut d, 0, 0);
    run(&mut d);
    to_phase(&mut d, Phase::Main2);
    use_monster(&mut d, 0);
    assert!(in_grave(&d, 0, GREAT_DEZARD));
    assert!(find_monster(&d, 0, FUSHIOH_RICHIE).is_some());
}

#[test]
fn great_dezard_negates_targeting_after_1_kill() {
    let mut d = third_turn(&[]);
    place(&mut d, 0, 0, GREAT_DEZARD, Position::FaceUpAttack);
    place(&mut d, 1, 0, BATTLE_OX, Position::FaceUpAttack);
    to_phase(&mut d, Phase::Battle);
    attack_monster(&mut d, 0, 0);
    run(&mut d);
    to_phase(&mut d, Phase::Main2);
    d.players[0].hand = vec![BOOK_OF_MOON].into();
    activate(&mut d, BOOK_OF_MOON, vec![CardRef::monster(0, 0)]);
    run(&mut d);
    assert_eq!(pos_of(&d, 0, 0), Some(Position::FaceUpAttack));
}

#[test]
fn fushioh_richie_revives_a_zombie_when_flipped() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, FUSHIOH_RICHIE, Position::FaceDownDefense);
    d.players[0].graveyard = vec![SKULL_SERVANT].into();
    d.apply(Action::FlipSummon { zone: 0 }).unwrap();
    while let PromptKind::ChooseTargets { source } = d.prompt().kind {
        let targets = options_at(&d, source).into_iter().next().unwrap();
        d.apply(Action::Activate { source, targets }).unwrap();
        run(&mut d);
    }
    run(&mut d);
    assert!(find_monster(&d, 0, SKULL_SERVANT).is_some());
}

#[test]
fn birdface_and_pyramid_turtle_search_when_destroyed_by_battle() {
    for (id, deck) in [(BIRDFACE, HARPIE_LADY), (PYRAMID_TURTLE, SKULL_SERVANT)] {
        let mut d = battle_with(id, SUMMONED_SKULL, Position::FaceUpAttack);
        d.players[0].deck = vec![SILVER_FANG, deck, SILVER_FANG].into();
        attack_monster(&mut d, 0, 0);
        run(&mut d);
        if id == BIRDFACE {
            assert!(d.players[0].hand.contains(&HARPIE_LADY));
        } else {
            assert!(find_monster(&d, 0, SKULL_SERVANT).is_some());
        }
    }
}

#[test]
fn kryuel_tosses_a_coin_for_a_monster() {
    let mut d = battle_with(KRYUEL, SUMMONED_SKULL, Position::FaceUpAttack);
    attack_monster(&mut d, 0, 0);
    pass_windows(&mut d);
    assert!(matches!(d.prompt().kind, PromptKind::ChooseTargets { .. }));
    let PromptKind::ChooseTargets { source } = d.prompt().kind else { unreachable!() };
    d.apply(Action::Activate { source, targets: vec![CardRef::monster(1, 0)] }).unwrap();
    let ev = pass_windows(&mut d);
    let heads = ev.iter().any(|e| matches!(e, Event::CoinToss { results, .. } if results == &vec![true]));
    assert_eq!(monster(&d, 1, 0).is_none(), heads);
}

#[test]
fn arsenal_bug_is_1000_alone() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, ARSENAL_BUG, Position::FaceUpAttack);
    assert_eq!((atk(&d, 0, 0), d.def(CardRef::monster(0, 0))), (1000, 1000));
    place(&mut d, 0, 1, SWARM_OF_LOCUSTS, Position::FaceUpAttack);
    assert_eq!(atk(&d, 0, 0), 2000);
}

#[test]
fn maiden_of_the_aqua_makes_the_field_umi() {
    let mut d = duel(&[]);
    set_trap(&mut d, 0, 0, TORNADO_WALL);
    assert!(options_at(&d, CardRef::spell_trap(0, 0)).is_empty());
    place(&mut d, 0, 0, MAIDEN_OF_THE_AQUA, Position::FaceUpAttack);
    assert!(!options_at(&d, CardRef::spell_trap(0, 0)).is_empty());
    d.players[1].field_zone = Some(FieldCard::new(FOREST, Position::FaceUpAttack, 0));
    assert!(options_at(&d, CardRef::spell_trap(0, 0)).is_empty());
}

#[test]
fn jowls_takes_a_monster_that_can_attack_directly() {
    let mut d = third_turn(&[]);
    place(&mut d, 0, 0, JOWLS_OF_DARK_DEMISE, Position::FaceDownDefense);
    place(&mut d, 1, 0, BATTLE_OX, Position::FaceUpAttack);
    place(&mut d, 1, 1, MYSTICAL_ELF, Position::FaceUpDefense);
    d.apply(Action::FlipSummon { zone: 0 }).unwrap();
    pass_windows(&mut d);
    let PromptKind::ChooseTargets { source } = d.prompt().kind else { panic!("{:?}", d.prompt()) };
    d.apply(Action::Activate { source, targets: vec![CardRef::monster(1, 0)] }).unwrap();
    run(&mut d);
    let z = find_monster(&d, 0, BATTLE_OX).expect("taken");
    to_phase(&mut d, Phase::Battle);
    assert!(attack_options(&d, z).contains(&AttackTarget::Direct));
    to_phase(&mut d, Phase::End);
    assert_eq!(find_monster(&d, 0, BATTLE_OX), None);
}

#[test]
fn timeater_skips_main_phase_1() {
    let mut d = battle_with(TIMEATER, BATTLE_OX, Position::FaceUpAttack);
    attack_monster(&mut d, 0, 0);
    run(&mut d);
    let turn = d.turn;
    while d.turn == turn {
        run(&mut d);
        let a = if d.phase == Phase::End { Action::EndTurn } else { Action::NextPhase };
        d.apply(a).unwrap();
    }
    let mut seen = Vec::new();
    while d.turn == turn + 1 {
        run(&mut d);
        seen.push(d.phase);
        let a = if d.phase == Phase::End { Action::EndTurn } else { Action::NextPhase };
        d.apply(a).unwrap();
    }
    assert!(!seen.contains(&Phase::Main1), "{seen:?}");
    assert!(seen.contains(&Phase::Battle), "{seen:?}");
}

#[test]
fn mucus_yolk_grows_in_the_next_standby_phase() {
    let mut d = third_turn(&[]);
    place(&mut d, 0, 0, MUCUS_YOLK, Position::FaceUpAttack);
    d.players[0].monsters[0].as_mut().unwrap().boosts.push((100, 0, u32::MAX));
    place(&mut d, 1, 0, MYSTICAL_ELF, Position::FaceUpDefense);
    to_phase(&mut d, Phase::Battle);
    attack_directly(&mut d, 0);
    run(&mut d);
    assert_eq!(atk(&d, 0, 0), 100);
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main1);
    assert_eq!(atk(&d, 0, 0), 1100);
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main1);
    assert_eq!(atk(&d, 0, 0), 1100, "once");
}

#[test]
fn gora_turtle_stops_1900_atk() {
    let mut d = third_turn(&[]);
    place(&mut d, 1, 0, GORA_TURTLE, Position::FaceUpAttack);
    place(&mut d, 0, 0, SUMMONED_SKULL, Position::FaceUpAttack);
    place(&mut d, 0, 1, BATTLE_OX, Position::FaceUpAttack);
    to_phase(&mut d, Phase::Battle);
    assert!(attack_options(&d, 0).is_empty() && !attack_options(&d, 1).is_empty());
}

#[test]
fn poison_mummy_and_servant_of_catabolism() {
    let mut d = third_turn(&[]);
    place(&mut d, 0, 0, POISON_MUMMY, Position::FaceDownDefense);
    place(&mut d, 0, 1, SERVANT_OF_CATABOLISM, Position::FaceUpAttack);
    place(&mut d, 1, 0, MYSTICAL_ELF, Position::FaceUpDefense);
    d.apply(Action::FlipSummon { zone: 0 }).unwrap();
    run(&mut d);
    assert_eq!(d.players[1].lp, 7500);
    to_phase(&mut d, Phase::Battle);
    attack_directly(&mut d, 1);
    run(&mut d);
    assert_eq!(d.players[1].lp, 6800);
}

#[test]
fn dark_dust_spirit_destroys_the_others_and_goes_back() {
    let mut d = duel(&[DARK_DUST_SPIRIT]);
    place(&mut d, 0, 2, SILVER_FANG, Position::FaceUpAttack);
    place(&mut d, 0, 0, SILVER_FANG, Position::FaceDownDefense);
    place(&mut d, 0, 1, SILVER_FANG, Position::FaceUpAttack);
    place(&mut d, 1, 0, BATTLE_OX, Position::FaceUpAttack);
    let hand_idx = 0;
    d.apply(Action::NormalSummon { hand_idx, tributes: vec![2] }).unwrap();
    run(&mut d);
    assert_eq!([monster(&d, 0, 0), monster(&d, 0, 1), monster(&d, 1, 0)], [Some(SILVER_FANG), None, None]);
    to_phase(&mut d, Phase::End);
    assert!(d.players[0].hand.contains(&DARK_DUST_SPIRIT));
}

#[test]
fn dice_jar_burns_the_loser() {
    for _ in 0..12 {
        let mut d = duel(&[]);
        place(&mut d, 0, 0, DICE_JAR, Position::FaceDownDefense);
        let mut ev = d.apply(Action::FlipSummon { zone: 0 }).unwrap();
        ev.extend(run_events(&mut d));
        let rolls: Vec<(PlayerId, i32)> = ev
            .iter()
            .filter_map(|e| match e {
                Event::DiceRolled { player, result } => Some((*player, *result as i32)),
                _ => None,
            })
            .collect();
        let [(p, a), (_, b)] = rolls[rolls.len() - 2..] else { unreachable!() };
        assert_ne!(a, b);
        assert_eq!(rolls.len() % 2, 0);
        let (loser, won) = if a < b { (p, b) } else { (1 - p, a) };
        let loss = if won == 6 { 6000 } else { won * 500 };
        assert_eq!(d.players[loser].lp, 8000 - loss);
        assert_eq!(d.players[1 - loser].lp, 8000);
    }
}

#[test]
fn dark_scorpion_burglars_send_a_spell() {
    let mut d = third_turn(&[]);
    place(&mut d, 0, 0, DARK_SCORPION_BURGLARS, Position::FaceUpAttack);
    d.players[1].deck = vec![SILVER_FANG, OOKAZI, SILVER_FANG].into();
    to_phase(&mut d, Phase::Battle);
    attack_directly(&mut d, 0);
    run(&mut d);
    assert!(in_grave(&d, 1, OOKAZI));
}

#[test]
fn don_zaloog_chooses_as_it_activates() {
    for (index, hand, milled) in [(0u16, 0, 1), (1, 1, 2)] {
        let mut d = third_turn(&[]);
        place(&mut d, 0, 0, DON_ZALOOG, Position::FaceUpAttack);
        d.players[1].hand = vec![SILVER_FANG].into();
        to_phase(&mut d, Phase::Battle);
        attack_directly(&mut d, 0);
        loop {
            match d.prompt().kind {
                PromptKind::Declare { .. } => break,
                PromptKind::ChooseTargets { source } => {
                    d.apply(Action::Activate { source, targets: vec![] }).unwrap();
                }
                PromptKind::Ask { .. } => {
                    d.apply(Action::Answer { yes: true }).unwrap();
                }
                PromptKind::Window { .. } => {
                    d.apply(Action::Pass).unwrap();
                }
                k => panic!("{k:?}"),
            }
        }
        d.apply(Action::Declare { index: index as _ }).unwrap();
        run(&mut d);
        assert_eq!((d.players[1].hand.len(), d.players[1].graveyard.len()), (hand, milled));
    }
}

#[test]
fn don_zaloog_offers_only_what_can_be_done() {
    let mut d = third_turn(&[]);
    place(&mut d, 0, 0, DON_ZALOOG, Position::FaceUpAttack);
    d.players[1].hand.clear();
    to_phase(&mut d, Phase::Battle);
    attack_directly(&mut d, 0);
    loop {
        match d.prompt().kind {
            PromptKind::Declare { .. } => break,
            PromptKind::ChooseTargets { source } => {
                d.apply(Action::Activate { source, targets: vec![] }).unwrap();
            }
            PromptKind::Ask { .. } => {
                d.apply(Action::Answer { yes: true }).unwrap();
            }
            PromptKind::Window { .. } => {
                d.apply(Action::Pass).unwrap();
            }
            k => panic!("{k:?}"),
        }
    }
    let n = d.legal_actions().iter().filter(|a| matches!(a, Action::Declare { .. })).count();
    assert_eq!(n, 1);
    d.apply(Action::Declare { index: 0 }).unwrap();
    run(&mut d);
    assert_eq!(d.players[1].graveyard.len(), 2);
}

#[test]
fn cobraman_sakuzy_looks_at_set_cards() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, COBRAMAN_SAKUZY, Position::FaceDownDefense);
    set_trap(&mut d, 1, 0, WABOKU);
    let mut ev = d.apply(Action::FlipSummon { zone: 0 }).unwrap();
    ev.extend(run_events(&mut d));
    assert!(ev.iter().any(|e| matches!(e, Event::Revealed { player: 1, card: WABOKU })));
}

// Pharaonic Guardian: Spells.

#[test]
fn book_of_life_revives_and_banishes() {
    let mut d = duel(&[BOOK_OF_LIFE]);
    d.players[0].graveyard = vec![SKULL_SERVANT, BATTLE_OX].into();
    assert!(options_at(&d, hand_ref(&d, 0, BOOK_OF_LIFE)).is_empty(), "both targets");
    d.players[1].graveyard = vec![BATTLE_OX].into();
    assert_eq!(options_at(&d, hand_ref(&d, 0, BOOK_OF_LIFE)), vec![vec![CardRef::grave(0, 0), CardRef::grave(1, 0)]]);
    activate(&mut d, BOOK_OF_LIFE, vec![]);
    run(&mut d);
    assert!(find_monster(&d, 0, SKULL_SERVANT).is_some());
    assert!(d.players[1].banished.contains(&BATTLE_OX));
}

#[test]
fn book_of_taiyou_flips_a_monster_with_its_effect() {
    let mut d = duel(&[BOOK_OF_TAIYOU]);
    place(&mut d, 0, 0, POISON_MUMMY, Position::FaceDownDefense);
    activate(&mut d, BOOK_OF_TAIYOU, vec![CardRef::monster(0, 0)]);
    run(&mut d);
    assert_eq!(pos_of(&d, 0, 0), Some(Position::FaceUpAttack));
    assert_eq!(d.players[1].lp, 7500);
}

#[test]
fn book_of_moon_stops_an_attacker_and_not_its_target() {
    // The attacker face-down: no attack.
    let mut d = duel(&[]);
    set_trap(&mut d, 0, 0, BOOK_OF_MOON);
    place(&mut d, 0, 0, SILVER_FANG, Position::FaceUpAttack);
    place(&mut d, 1, 0, BATTLE_OX, Position::FaceUpAttack);
    next_turn(&mut d, Phase::Battle);
    attack_monster(&mut d, 0, 0);
    assert!(respond(&mut d, CardRef::spell_trap(0, 0), |t| t == [CardRef::monster(1, 0)]));
    run(&mut d);
    assert_eq!((monster(&d, 0, 0), pos_of(&d, 1, 0)), (Some(SILVER_FANG), Some(Position::FaceDownDefense)));
    // The target face-down: the attack goes on, against its DEF.
    let mut d = duel(&[]);
    set_trap(&mut d, 0, 0, BOOK_OF_MOON);
    place(&mut d, 0, 0, GIANT_SOLDIER, Position::FaceUpAttack); // 1300/2000
    place(&mut d, 1, 0, BATTLE_OX, Position::FaceUpAttack); // 1700
    next_turn(&mut d, Phase::Battle);
    attack_monster(&mut d, 0, 0);
    assert!(respond(&mut d, CardRef::spell_trap(0, 0), |t| t == [CardRef::monster(0, 0)]));
    run(&mut d);
    assert_eq!(pos_of(&d, 0, 0), Some(Position::FaceUpDefense));
    assert_eq!(d.players[1].lp, 7700);
}

#[test]
fn mirage_of_nightmare_draws_and_discards_as_many() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, MIRAGE_OF_NIGHTMARE);
    d.players[0].hand = vec![BATTLE_OX].into();
    next_turn(&mut d, Phase::Main1);
    assert_eq!(d.players[0].hand.len(), 4);
    next_turn(&mut d, Phase::Main1);
    // 1 drawn for the turn, 3 discarded (the draw comes first).
    assert_eq!(d.players[0].hand.len(), 2);
    assert_eq!(d.players[0].graveyard.len(), 3);
    next_turn(&mut d, Phase::Main1);
    assert_eq!(d.players[0].hand.len(), 4, "again, 2 this time");
    next_turn(&mut d, Phase::Main1);
    assert_eq!(d.players[0].graveyard.len(), 5);
}

#[test]
fn secret_pass_needs_1000_atk_and_a_battle_phase() {
    let mut d = duel(&[SECRET_PASS]);
    place(&mut d, 0, 0, SKULL_SERVANT, Position::FaceUpAttack);
    assert!(options_at(&d, hand_ref(&d, 0, SECRET_PASS)).is_empty(), "turn 1 has no Battle Phase");
    let mut d = third_turn(&[SECRET_PASS]);
    place(&mut d, 0, 0, SKULL_SERVANT, Position::FaceUpAttack);
    place(&mut d, 0, 1, BATTLE_OX, Position::FaceUpAttack);
    place(&mut d, 1, 0, BATTLE_OX, Position::FaceUpAttack);
    assert_eq!(options_at(&d, hand_ref(&d, 0, SECRET_PASS)), vec![vec![CardRef::monster(0, 0)]]);
    activate(&mut d, SECRET_PASS, vec![]);
    run(&mut d);
    to_phase(&mut d, Phase::Battle);
    assert!(attack_options(&d, 0).contains(&AttackTarget::Direct));
    d.players[0].monsters[0].as_mut().unwrap().boosts.push((1000, 0, u32::MAX));
    assert!(!attack_options(&d, 0).contains(&AttackTarget::Direct), "over 1000 ATK");
}

#[test]
fn call_of_the_mummy_only_with_no_monsters() {
    let mut d = duel(&[SKULL_SERVANT, SKULL_SERVANT]);
    up(&mut d, 0, 0, CALL_OF_THE_MUMMY);
    use_st(&mut d, 0);
    run(&mut d);
    let z = find_monster(&d, 0, SKULL_SERVANT).expect("summoned");
    d.players[0].monsters[z] = None;
    assert!(options_at(&d, CardRef::spell_trap(0, 0)).is_empty(), "once per turn");
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main1);
    place(&mut d, 0, 0, SILVER_FANG, Position::FaceUpAttack);
    assert!(options_at(&d, CardRef::spell_trap(0, 0)).is_empty());
}

#[test]
fn timidity_protects_set_cards_till_their_end_phase() {
    let mut d = duel(&[TIMIDITY, HEAVY_STORM]);
    set_trap(&mut d, 1, 0, WABOKU);
    up(&mut d, 1, 1, TOON_WORLD);
    let timidity = d.players[0].hand.iter().position(|&c| c == TIMIDITY).unwrap();
    assert!(!options_at(&d, CardRef::hand(0, timidity)).is_empty());
    activate(&mut d, TIMIDITY, vec![]);
    run(&mut d);
    activate(&mut d, HEAVY_STORM, vec![]);
    run(&mut d);
    assert_eq!((st(&d, 1, 0), st(&d, 1, 1)), (Some(WABOKU), None));
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main1);
    d.players[0].hand = vec![HEAVY_STORM].into();
    activate(&mut d, HEAVY_STORM, vec![]);
    run(&mut d);
    assert_eq!(st(&d, 1, 0), None);
}

#[test]
fn pyro_clock_moves_swords_and_lightforce_sword_on() {
    let mut d = duel(&[SWORDS_OF_REVEALING_LIGHT]);
    set_trap(&mut d, 0, 1, PYRO_CLOCK);
    assert!(options_at(&d, CardRef::spell_trap(0, 1)).is_empty(), "nothing counts turns");
    activate(&mut d, SWORDS_OF_REVEALING_LIGHT, vec![]);
    run(&mut d);
    let z = (0..5).find(|&z| st(&d, 0, z) == Some(SWORDS_OF_REVEALING_LIGHT)).expect("on the field");
    let left = |d: &Duel| d.marks(CardRef::spell_trap(0, z)).timer.map(|t| t.left);
    assert_eq!(left(&d), Some(3));
    use_st(&mut d, 1);
    run(&mut d);
    assert_eq!(left(&d), Some(2));
    for _ in 0..3 {
        next_turn(&mut d, Phase::Main1);
    }
    next_turn(&mut d, Phase::Main1);
    assert!(in_grave(&d, 0, SWORDS_OF_REVEALING_LIGHT), "2 of their turns");

    // Lightforce Sword counts from the GY.
    let mut d = duel(&[]);
    set_trap(&mut d, 0, 0, LIGHTFORCE_SWORD);
    for z in 1..5 {
        set_trap(&mut d, 0, z, PYRO_CLOCK);
    }
    d.players[1].hand = vec![BATTLE_OX].into();
    use_st(&mut d, 0);
    run(&mut d);
    assert!(d.players[1].banished.contains(&BATTLE_OX));
    for z in 1..5 {
        assert!(d.players[1].hand.is_empty());
        use_st(&mut d, z);
        run(&mut d);
    }
    assert!(d.players[1].hand.contains(&BATTLE_OX));
}

#[test]
fn reckless_greed_skips_2_draws_and_copies_do_not_add_up() {
    let mut d = duel(&[]);
    set_trap(&mut d, 0, 0, RECKLESS_GREED);
    set_trap(&mut d, 0, 1, RECKLESS_GREED);
    use_st(&mut d, 0);
    run(&mut d);
    use_st(&mut d, 1);
    run(&mut d);
    assert_eq!(d.players[0].hand.len(), 4);
    for hand in [4, 4, 5] {
        next_turn(&mut d, Phase::Main1);
        next_turn(&mut d, Phase::Main1);
        assert_eq!(d.players[0].hand.len(), hand);
    }
}

#[test]
fn pharaohs_treasure_drawn_face_up_gets_a_card_back() {
    let mut d = duel(&[]);
    set_trap(&mut d, 0, 0, PHARAOHS_TREASURE);
    d.players[0].deck.clear();
    use_st(&mut d, 0);
    run(&mut d);
    assert_eq!(d.players[0].deck.to_vec(), vec![PHARAOHS_TREASURE]);
    d.players[0].graveyard = vec![BATTLE_OX].into();
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main1);
    assert_eq!(d.players[0].hand.to_vec(), vec![BATTLE_OX]);
    assert!(in_grave(&d, 0, PHARAOHS_TREASURE));
}

#[test]
fn pharaohs_treasure_with_an_empty_graveyard_still_goes_there() {
    let mut d = duel(&[]);
    set_trap(&mut d, 0, 0, PHARAOHS_TREASURE);
    d.players[0].deck.clear();
    use_st(&mut d, 0);
    run(&mut d);
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main1);
    assert!(d.players[0].hand.is_empty() && in_grave(&d, 0, PHARAOHS_TREASURE));
}

#[test]
fn pharaohs_treasure_drawn_face_down_does_nothing() {
    let mut d = duel(&[]);
    d.players[0].deck = vec![PHARAOHS_TREASURE].into();
    d.players[0].graveyard = vec![BATTLE_OX].into();
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main1);
    assert_eq!(d.players[0].hand.to_vec(), vec![PHARAOHS_TREASURE]);
}

// Pharaonic Guardian: Traps.

#[test]
fn pyramid_energy_chooses_atk_or_def() {
    for (index, atk_def) in [(0u16, (1900, 1000)), (1, (1700, 1500))] {
        let mut d = duel(&[]);
        set_trap(&mut d, 0, 0, PYRAMID_ENERGY);
        assert!(options_at(&d, CardRef::spell_trap(0, 0)).is_empty(), "no monsters");
        place(&mut d, 0, 0, BATTLE_OX, Position::FaceUpAttack);
        use_st(&mut d, 0);
        assert!(matches!(d.prompt().kind, PromptKind::Declare { .. }));
        d.apply(Action::Declare { index: index as _ }).unwrap();
        run(&mut d);
        assert_eq!((atk(&d, 0, 0), d.def(CardRef::monster(0, 0))), atk_def);
    }
}

#[test]
fn pyramid_energy_can_be_used_in_the_opponents_turn() {
    let mut d = duel(&[]);
    set_trap(&mut d, 0, 0, PYRAMID_ENERGY);
    place(&mut d, 0, 0, BATTLE_OX, Position::FaceUpAttack);
    place(&mut d, 1, 0, BATTLE_OX, Position::FaceUpAttack);
    next_turn(&mut d, Phase::Battle);
    attack_monster(&mut d, 0, 0);
    assert!(respond(&mut d, CardRef::spell_trap(0, 0), |_| true));
    run(&mut d); // the first choice: 200 ATK
    assert_eq!((monster(&d, 0, 0), monster(&d, 1, 0)), (Some(BATTLE_OX), None));
}

#[test]
fn tutan_mask_negates_what_targets_a_zombie() {
    let mut d = duel(&[BOOK_OF_MOON]);
    set_trap(&mut d, 0, 0, TUTAN_MASK);
    place(&mut d, 0, 0, SKULL_SERVANT, Position::FaceUpAttack);
    place(&mut d, 0, 1, BATTLE_OX, Position::FaceUpAttack);
    activate(&mut d, BOOK_OF_MOON, vec![CardRef::monster(0, 0)]);
    assert!(respond(&mut d, CardRef::spell_trap(0, 0), |_| true));
    run(&mut d);
    assert_eq!(pos_of(&d, 0, 0), Some(Position::FaceUpAttack));
    d.players[0].hand = vec![BOOK_OF_MOON].into();
    set_trap(&mut d, 0, 0, TUTAN_MASK);
    activate(&mut d, BOOK_OF_MOON, vec![CardRef::monster(0, 1)]);
    assert!(!respond(&mut d, CardRef::spell_trap(0, 0), |_| true));
}

#[test]
fn ordeal_of_a_traveler_returns_the_attacker_on_a_wrong_call() {
    for (index, back) in [(0u16, false), (1, true)] {
        let mut d = duel(&[]);
        up(&mut d, 0, 0, ORDEAL_OF_A_TRAVELER);
        d.players[0].hand = vec![SILVER_FANG].into();
        place(&mut d, 0, 0, MYSTICAL_ELF, Position::FaceUpDefense);
        place(&mut d, 1, 0, BATTLE_OX, Position::FaceUpAttack);
        next_turn(&mut d, Phase::Battle);
        attack_monster(&mut d, 0, 0);
        loop {
            match d.prompt().kind {
                PromptKind::Declare { .. } => break,
                PromptKind::ChooseTargets { source } => {
                    d.apply(Action::Activate { source, targets: vec![] }).unwrap();
                }
                PromptKind::Ask { .. } => {
                    d.apply(Action::Answer { yes: true }).unwrap();
                }
                PromptKind::Window { .. } => {
                    let source = CardRef::spell_trap(0, 0);
                    let a = if options_at(&d, source).is_empty() { Action::Pass } else { Action::Activate { source, targets: vec![] } };
                    d.apply(a).unwrap();
                }
                k => panic!("{k:?}"),
            }
        }
        assert_eq!(d.prompt().player, 1, "the opponent calls");
        d.apply(Action::Declare { index: index as _ }).unwrap();
        run(&mut d);
        assert_eq!(d.players[1].hand.contains(&BATTLE_OX), back);
    }
}

#[test]
fn bottomless_shifting_sand_destroys_the_highest_atk() {
    let mut d = duel(&[SILVER_FANG, SILVER_FANG, SILVER_FANG, SILVER_FANG]);
    up(&mut d, 0, 0, BOTTOMLESS_SHIFTING_SAND);
    place(&mut d, 0, 0, SUMMONED_SKULL, Position::FaceUpAttack);
    place(&mut d, 1, 0, BATTLE_OX, Position::FaceUpAttack);
    next_turn(&mut d, Phase::End);
    assert_eq!((monster(&d, 0, 0), monster(&d, 1, 0)), (None, Some(BATTLE_OX)));
    // 5 cards in hand after the draw: it stays.
    next_turn(&mut d, Phase::Main1);
    assert_eq!(st(&d, 0, 0), Some(BOTTOMLESS_SHIFTING_SAND));
    d.players[0].hand.clear();
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main1);
    assert_eq!(st(&d, 0, 0), None);
}

#[test]
fn curse_of_royal_answers_one_card_destruction_only() {
    for (id, answered) in [(MST, true), (HEAVY_STORM, false)] {
        let mut d = duel(&[id]);
        set_trap(&mut d, 0, 0, CURSE_OF_ROYAL);
        set_trap(&mut d, 1, 0, WABOKU);
        let target = if id == MST { vec![CardRef::spell_trap(1, 0)] } else { vec![] };
        activate(&mut d, id, target);
        assert_eq!(respond(&mut d, CardRef::spell_trap(0, 0), |_| true), answered);
        run(&mut d);
        assert_eq!(st(&d, 1, 0).is_some(), answered);
    }
}

#[test]
fn needle_ceiling_needs_4_monsters() {
    let mut d = duel(&[]);
    set_trap(&mut d, 0, 0, NEEDLE_CEILING);
    place(&mut d, 0, 0, SILVER_FANG, Position::FaceUpAttack);
    place(&mut d, 0, 1, SILVER_FANG, Position::FaceDownDefense);
    place(&mut d, 1, 0, SILVER_FANG, Position::FaceUpAttack);
    assert!(options_at(&d, CardRef::spell_trap(0, 0)).is_empty());
    place(&mut d, 1, 1, SILVER_FANG, Position::FaceUpAttack);
    use_st(&mut d, 0);
    run(&mut d);
    assert_eq!(monster(&d, 0, 1), Some(SILVER_FANG));
    assert_eq!(d.players[0].monsters.iter().chain(&d.players[1].monsters).flatten().count(), 1);
}

#[test]
fn statue_of_the_wicked_leaves_a_token() {
    let mut d = duel(&[MST]);
    set_trap(&mut d, 0, 0, STATUE_OF_THE_WICKED);
    assert!(options_at(&d, CardRef::spell_trap(0, 0)).is_empty(), "never activated");
    activate(&mut d, MST, vec![CardRef::spell_trap(0, 0)]);
    run(&mut d);
    let z = find_monster(&d, 0, WICKED_TOKEN).expect("a Token");
    assert_eq!(atk(&d, 0, z), 1000);
}

#[test]
fn dark_coffin_gives_the_opponent_the_choice() {
    for yes in [true, false] {
        let mut d = duel(&[MST]);
        set_trap(&mut d, 0, 0, DARK_COFFIN);
        d.players[1].hand = vec![SILVER_FANG].into();
        place(&mut d, 1, 0, BATTLE_OX, Position::FaceUpAttack);
        activate(&mut d, MST, vec![CardRef::spell_trap(0, 0)]);
        run_to(&mut d, |k| matches!(k, PromptKind::Ask { .. }));
        assert_eq!(d.prompt().player, 1);
        d.apply(Action::Answer { yes }).unwrap();
        run(&mut d);
        assert_eq!((d.players[1].hand.is_empty(), monster(&d, 1, 0).is_none()), (yes, !yes));
    }
}

#[test]
fn needle_wall_destroys_the_rolled_zone() {
    for _ in 0..8 {
        let mut d = duel(&[]);
        up(&mut d, 0, 0, NEEDLE_WALL);
        next_turn(&mut d, Phase::End);
        for z in 0..5 {
            place(&mut d, 1, z, SILVER_FANG, Position::FaceUpDefense);
        }
        let mut rolls = Vec::new();
        let roll = |ev: Vec<Event>| ev.into_iter().filter_map(|e| if let Event::DiceRolled { result, .. } = e { Some(result) } else { None });
        rolls.extend(roll(d.apply(Action::EndTurn).unwrap()));
        while d.phase != Phase::Main1 {
            rolls.extend(roll(run_events(&mut d)));
            if d.phase != Phase::Main1 {
                rolls.extend(roll(d.apply(Action::NextPhase).unwrap()));
            }
        }
        let last = *rolls.last().expect("a roll");
        assert!(rolls[..rolls.len() - 1].iter().all(|&r| r == 6) && last < 6);
        let gone: Vec<usize> = (0..5).filter(|&z| monster(&d, 1, z).is_none()).collect();
        assert_eq!(gone, vec![last as usize - 1]);
    }
}

#[test]
fn trap_dustshoot_returns_a_monster_to_the_deck() {
    let mut d = duel(&[]);
    set_trap(&mut d, 0, 0, TRAP_DUSTSHOOT);
    d.players[1].hand = vec![OOKAZI, OOKAZI, BATTLE_OX].into();
    assert!(options_at(&d, CardRef::spell_trap(0, 0)).is_empty());
    d.players[1].hand = vec![OOKAZI, OOKAZI, BATTLE_OX, WABOKU].into();
    use_st(&mut d, 0);
    run(&mut d);
    assert_eq!(d.players[1].hand.len(), 3);
    assert!(d.players[1].deck.contains(&BATTLE_OX));
}
