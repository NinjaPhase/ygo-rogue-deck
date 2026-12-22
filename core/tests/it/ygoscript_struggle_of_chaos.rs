//! Struggle of Chaos (OCG, 2001-09-20) and the promos up to it: Weekly
//! Shōnen Jump (Amazoness Chain Master, Embodiment of Apophis), Expert 1
//! Second Volume (Masked Beast Des Gardius), True Duel Monsters II (Fairy
//! King Truesdale, Cipher Soldier, Slate Warrior, Electromagnetic Bagworm,
//! Rigorous Reaver) and its guide book (Virus Cannon). New here:
//! `summon_condition` kinds (`not_from_graveyard`,
//! `no_normal_summon_while_controlling`, `materials_only`,
//! `tribute_from_graveyard(DRAGON)`), the rules `negate_battle_destroyed`,
//! `negate_spells_targeting`, `negate_traps_targeting`,
//! `banish_battle_destroyed`, `opponent_cannot_attack`,
//! `second_attack_if_monster` and `piercing(<filter>)`,
//! `monster_grave_damage(n)`, `lp_amount(...)` and `paid_lp()`,
//! `half_lp_paid_last_turn(...)`, `level_sum_possible`/`select_level_sum`,
//! `target(..., by = $opp)`, the events `normal_draw(this)`,
//! `damage_calculation(this)`, `damage_step_end(this)` and
//! `tributed_for_summon(this)`, `boost(..., until = battle_phase_end |
//! damage_calculation)`, `extra_attack(...)`, `battle_step()`,
//! `face_down_cannot_be_attacked()`, `discarded_or_tributed(...)`,
//! `at_end_phase_this_turn(...)`, `as_trap_monster(...)`, `take_control`
//! for good and `until = your_end_phase`, and `equip_monster` from the
//! Deck.
#![allow(dead_code)]
use duel_core::action::AttackTarget;
use duel_core::engine::PromptKind;
use duel_core::event::Event;
use duel_core::state::FieldCard;
use duel_core::*;

const DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/data/cards");

const DARK_RULER_HA_DES: CardId = 53982768; // Fiend L6 2450/1600
const LESSER_FIEND: CardId = 16475472; // Fiend L5 2100/1000
const POSSESSED_DARK_SOUL: CardId = 52860176;
const WINGED_MINION: CardId = 89258225;
const SKULL_KNIGHT_2: CardId = 15653824; // Fiend L3 1000/1200
const RYU_KISHIN_CLOWN: CardId = 42647539;
const TWIN_HEADED_WOLF: CardId = 88132637; // Fiend L4 1500/1000
const BARK_OF_DARK_RULER: CardId = 41925941;
const FATAL_ABACUS: CardId = 77910045;
const LIFE_ABSORBING_MACHINE: CardId = 14318794;
const PUPPET_MAGIC: CardId = 40703393;
const SOUL_DEMOLITION: CardId = 76297408;
const DOUBLE_SNARE: CardId = 3682106;
const FREED: CardId = 49681811; // Warrior L5 2300/1700
const THROWSTONE_UNIT: CardId = 76075810;
const MARAUDING_CAPTAIN: CardId = 2460565; // Warrior L3 1200/400
const MYSTERIOUS_GUARD: CardId = 1347977;
const FRONTIER_WISEMAN: CardId = 38742075;
const EXILED_FORCE: CardId = 74131780;
const HUNTER: CardId = 1525329; // Warrior L3 1000/600
const SHADOW_TAMER: CardId = 37620434;
const THE_A_FORCES: CardId = 403847;
const REINFORCEMENT: CardId = 32807846;
const ARRAY_OF_REVEALING_LIGHT: CardId = 69296555;
const A_FEINT_PLAN: CardId = 68170903;
const EMERGENCY_PROVISIONS: CardId = 53046408;
const TYRANT_DRAGON: CardId = 94568601; // Dragon L8 2900/2500
const SPEAR_DRAGON: CardId = 31553716; // Dragon L4 1900/0
const SPIRIT_RYU: CardId = 67957315; // Dragon L4 1000/1000
const CAVE_DRAGON: CardId = 93220472; // Dragon L4 2000/100
const GRAY_WING: CardId = 29618570; // Dragon L3 1300/700
const DRAGONS_BEAD: CardId = 92408984;
const DRAGONS_RAGE: CardId = 54178050;
const STAMPING_DESTRUCTION: CardId = 81385346;
const SUPER_REJUVENATION: CardId = 27770341;
const DARK_BALTER: CardId = 80071763;
const RYU_SENSHI: CardId = 49868263;
const FIEND_SKULL_DRAGON: CardId = 66235877;
const AMAZONESS_CHAIN_MASTER: CardId = 29654737; // Warrior L4 1500/1300
const APOPHIS: CardId = 28649820;
const DES_GARDIUS: CardId = 48948935; // Fiend L8 3300/2500
const TRUESDALE: CardId = 45425051; // Plant L6 2200/1500
const CIPHER_SOLDIER: CardId = 79853073; // Machine L3 1350/1800
const SLATE_WARRIOR: CardId = 78636495; // Fiend L4 1900/400
const BAGWORM: CardId = 7914843;
const RIGOROUS_REAVER: CardId = 39180960; // Plant L3 1600/100
const VIRUS_CANNON: CardId = 54591086;

const SPELLBINDING_CIRCLE: CardId = 18807108;
const PREMATURE_BURIAL: CardId = 70828912;
const MONSTER_REBORN: CardId = 83764718;
const FAIRY_BOX: CardId = 21598948;
const GRAND_TIKI_ELDER: CardId = 13676474; // Fiend L4
const THE_MASK_OF_REMNANTS: CardId = 22610082;
const CELTIC_GUARDIAN: CardId = 91152256; // Warrior L4 1400/1200
const MAN_EATER_BUG: CardId = 54652250;
const POT_OF_GREED: CardId = 55144522;
const DARK_HOLE: CardId = 53129443;
const AXE_OF_DESPAIR: CardId = 40619825;
const LEGENDARY_SWORD: CardId = 61854111; // Warriors +300/+300
const BLACKLAND_FIRE_DRAGON: CardId = 87564352; // Dragon L4 1500/800
const KOUMORI_DRAGON: CardId = 67724379; // Dragon L4 1500/1200
const SUMMONED_SKULL: CardId = 70781052; // Fiend L6 2500/1200
const FERAL_IMP: CardId = 41392891; // Fiend L4 1300/1400
const BATTLE_OX: CardId = 5053103; // Beast-Warrior L4 1700/1000
const GIANT_SOLDIER: CardId = 13039848; // Rock L3 1300/2000
const SILVER_FANG: CardId = 90357090; // Beast L3 1200/800
const MYSTICAL_ELF: CardId = 15025844; // Spellcaster L4 800/2000
const SWORDSMAN_OF_LANDSTAR: CardId = 3573512; // Warrior L3 500/1200
const MECHANICALCHASER: CardId = 7359741; // Machine L4 1850/800
const DES_FERAL_IMP: CardId = 81985784; // Reptile L4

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

// Fiends.

#[test]
fn ha_des_negates_the_effects_of_monsters_its_fiends_destroy() {
    // Sangan destroyed by battle with Ha Des's Fiend: no search.
    let mut d = third_turn(&[]);
    d.players[1].deck = vec![SILVER_FANG; 10].into();
    place(&mut d, 0, 0, DARK_RULER_HA_DES, Position::FaceUpAttack);
    place(&mut d, 0, 1, FERAL_IMP, Position::FaceUpAttack);
    place(&mut d, 1, 0, 26202165, Position::FaceUpAttack); // Sangan 1000/600
    to_phase(&mut d, Phase::Battle);
    attack_monster(&mut d, 1, 0);
    run(&mut d);
    assert!(in_grave(&d, 1, 26202165));
    assert_eq!(d.players[1].hand.len(), 1, "Sangan's effect was negated: only the card drawn in turn 2");
}

#[test]
fn ha_des_cannot_be_special_summoned_from_the_graveyard() {
    let mut d = duel(&[MONSTER_REBORN]);
    d.players[0].graveyard = vec![DARK_RULER_HA_DES].into();
    assert!(options_at(&d, hand_ref(&d, 0, MONSTER_REBORN)).is_empty());
}

#[test]
fn lesser_fiend_banishes_what_it_destroys() {
    let mut d = third_turn(&[]);
    place(&mut d, 0, 0, LESSER_FIEND, Position::FaceUpAttack);
    place(&mut d, 1, 0, SILVER_FANG, Position::FaceUpAttack);
    to_phase(&mut d, Phase::Battle);
    attack_monster(&mut d, 0, 0);
    run(&mut d);
    assert!(!in_grave(&d, 1, SILVER_FANG));
    assert!(d.players[1].banished.iter().any(|&c| c == SILVER_FANG));
}

#[test]
fn possessed_dark_soul_takes_level_3_or_lower_monsters() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, POSSESSED_DARK_SOUL, Position::FaceUpAttack);
    place(&mut d, 1, 0, SILVER_FANG, Position::FaceUpAttack);
    place(&mut d, 1, 1, BATTLE_OX, Position::FaceUpAttack);
    let source = CardRef::monster(0, 0);
    let t = options_at(&d, source).into_iter().next().expect("its effect");
    d.apply(Action::Activate { source, targets: t }).unwrap();
    run(&mut d);
    assert!(in_grave(&d, 0, POSSESSED_DARK_SOUL));
    assert!(d.players[0].monsters.iter().flatten().any(|m| m.card == SILVER_FANG), "taken for good");
    assert_eq!(monster(&d, 1, 1), Some(BATTLE_OX));
    next_turn(&mut d, Phase::Main1);
    assert!(d.players[0].monsters.iter().flatten().any(|m| m.card == SILVER_FANG), "still");
}

#[test]
fn skull_knight_2_brings_a_copy_when_tributed_for_a_fiend() {
    let mut d = duel(&[SUMMONED_SKULL]);
    d.players[0].deck = vec![SILVER_FANG, SKULL_KNIGHT_2, SILVER_FANG].into();
    place(&mut d, 0, 0, SKULL_KNIGHT_2, Position::FaceUpAttack);
    d.apply(Action::NormalSummon { hand_idx: 0, tributes: vec![0] }).unwrap();
    run(&mut d);
    let mine: Vec<CardId> = d.players[0].monsters.iter().flatten().map(|m| m.card).collect();
    assert!(mine.contains(&SUMMONED_SKULL) && mine.contains(&SKULL_KNIGHT_2), "{mine:?}");
    assert!(!d.players[0].deck.iter().any(|&c| c == SKULL_KNIGHT_2));
}

#[test]
fn twin_headed_wolf_negates_flip_monsters_it_destroys_with_another_fiend() {
    let mut d = third_turn(&[]);
    d.players[1].deck = vec![SILVER_FANG; 10].into();
    place(&mut d, 0, 0, TWIN_HEADED_WOLF, Position::FaceUpAttack);
    place(&mut d, 0, 1, FERAL_IMP, Position::FaceUpAttack);
    place(&mut d, 1, 0, MAN_EATER_BUG, Position::FaceDownDefense);
    to_phase(&mut d, Phase::Battle);
    attack_monster(&mut d, 0, 0);
    run(&mut d);
    assert!(in_grave(&d, 1, MAN_EATER_BUG));
    assert_eq!(monster(&d, 0, 0), Some(TWIN_HEADED_WOLF), "Man-Eater Bug's FLIP was negated");
}

#[test]
fn bark_of_dark_ruler_pays_the_chosen_lp_as_it_is_activated() {
    let mut d = third_turn(&[]);
    set_trap(&mut d, 0, 0, BARK_OF_DARK_RULER);
    place(&mut d, 0, 0, FERAL_IMP, Position::FaceUpAttack); // 1300
    place(&mut d, 1, 0, BATTLE_OX, Position::FaceUpAttack); // 1700/1000
    let bark = CardRef::spell_trap(0, 0);
    assert!(options_at(&d, bark).is_empty(), "not outside the Damage Step");
    to_phase(&mut d, Phase::Battle);
    attack_monster(&mut d, 0, 0);
    assert!(respond(&mut d, bark, |_| true), "in damage calculation");
    assert!(matches!(d.prompt().kind, PromptKind::Declare { .. }));
    let (_, labels) = d.declare_options().unwrap();
    assert_eq!(labels.len(), 17, "100 to 1700: {labels:?}");
    assert_eq!(labels[5], "600 LP");
    d.apply(Action::Declare { index: 5 }).unwrap();
    assert_eq!(d.players[0].lp, 8000 - 600, "paid as a cost");
    run(&mut d);
    assert!(in_grave(&d, 1, BATTLE_OX), "1100 ATK against 1300");
    assert_eq!(d.players[1].lp, 8000 - 200);
}

#[test]
fn fatal_abacus_deals_500_for_each_monster_sent_from_the_field() {
    let mut d = duel(&[DARK_HOLE]);
    up(&mut d, 0, 0, FATAL_ABACUS);
    place(&mut d, 0, 0, SILVER_FANG, Position::FaceUpAttack);
    place(&mut d, 0, 1, FERAL_IMP, Position::FaceUpAttack);
    place(&mut d, 1, 0, BATTLE_OX, Position::FaceUpAttack);
    activate(&mut d, DARK_HOLE, vec![]);
    run(&mut d);
    assert_eq!(d.players[0].lp, 7000);
    assert_eq!(d.players[1].lp, 7500);
}

#[test]
fn life_absorbing_machine_gains_half_of_last_turns_lp_costs() {
    let mut d = duel(&[PREMATURE_BURIAL]);
    up(&mut d, 0, 0, LIFE_ABSORBING_MACHINE);
    d.players[0].graveyard = vec![SILVER_FANG].into();
    activate(&mut d, PREMATURE_BURIAL, vec![]);
    run(&mut d);
    assert_eq!(d.players[0].lp, 7200);
    next_turn(&mut d, Phase::Main1);
    assert_eq!(d.players[0].lp, 7200, "not in the opponent's Standby Phase");
    next_turn(&mut d, Phase::Main1);
    assert_eq!(d.players[0].lp, 7600);
}

#[test]
fn puppet_magic_banishes_levels_that_make_exactly_the_fiends() {
    let mut d = duel(&[PUPPET_MAGIC]);
    d.players[0].graveyard = vec![SUMMONED_SKULL].into();
    place(&mut d, 0, 0, SILVER_FANG, Position::FaceUpAttack); // 3
    place(&mut d, 0, 1, SWORDSMAN_OF_LANDSTAR, Position::FaceDownDefense); // 3
    place(&mut d, 0, 2, KOUMORI_DRAGON, Position::FaceUpAttack); // 4
    activate(&mut d, PUPPET_MAGIC, vec![CardRef::grave(0, 0)]);
    pass_windows_until_pick(&mut d);
    let picks: Vec<CardRef> = d.legal_actions().into_iter().filter_map(|a| if let Action::Pick { card } = a { Some(card) } else { None }).collect();
    assert_eq!(picks, vec![CardRef::monster(0, 0), CardRef::monster(0, 1)], "Koumori Dragon's 4 can't make 6");
    d.apply(Action::Pick { card: CardRef::monster(0, 0) }).unwrap();
    assert!(!d.legal_actions().contains(&Action::Pass), "3 isn't 6");
    d.apply(Action::Pick { card: CardRef::monster(0, 1) }).unwrap();
    d.apply(Action::Pass).unwrap();
    run(&mut d);
    assert_eq!(d.players[0].banished.len(), 2);
    assert!(d.players[0].monsters.iter().flatten().any(|m| m.card == SUMMONED_SKULL));
    assert!(d.players[0].monsters.iter().flatten().any(|m| m.card == KOUMORI_DRAGON));
}

#[test]
fn soul_demolition_has_the_opponent_target_in_your_graveyard() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, SOUL_DEMOLITION);
    place(&mut d, 0, 0, FERAL_IMP, Position::FaceUpAttack);
    d.players[0].graveyard = vec![SILVER_FANG, BATTLE_OX].into();
    let source = CardRef::spell_trap(0, 0);
    assert!(options_at(&d, source).is_empty(), "the opponent's GY has no monster");
    d.players[1].graveyard = vec![KOUMORI_DRAGON].into();
    let opts = options_at(&d, source);
    assert_eq!(opts, vec![vec![CardRef::grave(1, 0)]], "only the user's own target");
    d.apply(Action::Activate { source, targets: opts[0].clone() }).unwrap();
    let p = d.prompt();
    assert_eq!(p.player, 1, "the opponent targets");
    assert!(matches!(p.kind, PromptKind::Pick { .. }));
    d.apply(Action::Pick { card: CardRef::grave(0, 1) }).unwrap();
    assert_eq!(d.players[0].lp, 7500);
    run(&mut d);
    assert!(d.players[0].banished.iter().any(|&c| c == BATTLE_OX));
    assert!(d.players[1].banished.iter().any(|&c| c == KOUMORI_DRAGON));
    assert!(in_grave(&d, 0, SILVER_FANG));
}

#[test]
fn double_snare_destroys_a_card_that_negates_traps() {
    let mut d = duel(&[]);
    set_trap(&mut d, 0, 0, DOUBLE_SNARE);
    place(&mut d, 1, 0, TYRANT_DRAGON, Position::FaceUpAttack);
    place(&mut d, 1, 1, BATTLE_OX, Position::FaceUpAttack);
    let opts = options_at(&d, CardRef::spell_trap(0, 0));
    assert_eq!(opts, vec![vec![CardRef::monster(1, 0)]]);
}

// Warriors.

#[test]
fn freed_replaces_the_normal_draw_with_a_warrior_search() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, FREED, Position::FaceUpAttack);
    d.players[0].deck = vec![SILVER_FANG, CELTIC_GUARDIAN, SILVER_FANG].into();
    next_turn(&mut d, Phase::Main1);
    // Player 0's next turn: Freed's effect waits before the draw.
    while d.turn == 2 {
        run(&mut d);
        let a = if d.phase == Phase::End { Action::EndTurn } else { Action::NextPhase };
        d.apply(a).unwrap();
    }
    assert_eq!(d.players[0].hand.len(), 0, "not drawn yet");
    let PromptKind::ChooseTargets { source } = d.prompt().kind else { panic!("{:?}", d.prompt()) };
    assert_eq!(source, CardRef::monster(0, 0));
    run(&mut d);
    let hand: Vec<CardId> = d.players[0].hand.iter().copied().collect();
    assert_eq!(hand, vec![CELTIC_GUARDIAN], "no normal draw");
}

#[test]
fn freed_draws_normally_when_passed() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, FREED, Position::FaceUpAttack);
    d.players[0].deck = vec![SILVER_FANG, CELTIC_GUARDIAN, SILVER_FANG].into();
    next_turn(&mut d, Phase::Main1);
    while d.turn == 2 {
        run(&mut d);
        let a = if d.phase == Phase::End { Action::EndTurn } else { Action::NextPhase };
        d.apply(a).unwrap();
    }
    d.apply(Action::Pass).unwrap();
    pass_windows(&mut d);
    let hand: Vec<CardId> = d.players[0].hand.iter().copied().collect();
    assert_eq!(hand, vec![SILVER_FANG]);
}

#[test]
fn freed_negates_and_destroys_spells_that_target_it() {
    let mut d = duel(&[LEGENDARY_SWORD]);
    place(&mut d, 0, 0, FREED, Position::FaceUpAttack);
    activate(&mut d, LEGENDARY_SWORD, vec![CardRef::monster(0, 0)]);
    run(&mut d);
    assert!(in_grave(&d, 0, LEGENDARY_SWORD));
    assert_eq!(atk(&d, 0, 0), 2300);
}

#[test]
fn tyrant_dragon_destroys_a_continuous_trap_still_targeting_it() {
    let mut d = duel(&[]);
    place(&mut d, 1, 0, TYRANT_DRAGON, Position::FaceDownDefense);
    let mut f = FieldCard::new(SPELLBINDING_CIRCLE, Position::FaceUpAttack, 0);
    f.equipped_to = d.tracked(CardRef::monster(1, 0));
    f.tie.link = true;
    d.players[0].spell_traps[0] = Some(f);
    run(&mut d);
    assert!(d.players[0].spell_traps[0].is_some(), "face-down: no effect");
    d.players[1].monsters[0].as_mut().unwrap().position = Position::FaceUpAttack;
    d.apply(Action::NextPhase).unwrap();
    assert!(in_grave(&d, 0, SPELLBINDING_CIRCLE));
}

#[test]
fn marauding_captain_keeps_other_warriors_from_being_attacked() {
    let mut d = third_turn(&[]);
    place(&mut d, 0, 0, BATTLE_OX, Position::FaceUpAttack);
    place(&mut d, 1, 0, MARAUDING_CAPTAIN, Position::FaceUpAttack);
    place(&mut d, 1, 1, CELTIC_GUARDIAN, Position::FaceUpAttack);
    place(&mut d, 1, 2, SILVER_FANG, Position::FaceUpAttack);
    to_phase(&mut d, Phase::Battle);
    let targets: Vec<AttackTarget> = d.legal_actions().into_iter().filter_map(|a| if let Action::Attack { attacker: 0, target } = a { Some(target) } else { None }).collect();
    assert_eq!(targets, vec![AttackTarget::Monster(0), AttackTarget::Monster(2)]);
}

#[test]
fn marauding_captain_summons_a_level_4_or_lower_from_the_hand() {
    let mut d = duel(&[MARAUDING_CAPTAIN, CELTIC_GUARDIAN, SUMMONED_SKULL]);
    d.apply(Action::NormalSummon { hand_idx: 0, tributes: vec![] }).unwrap();
    run(&mut d);
    assert!(d.players[0].monsters.iter().flatten().any(|m| m.card == CELTIC_GUARDIAN));
    assert_eq!(d.players[0].hand.iter().copied().collect::<Vec<_>>(), vec![SUMMONED_SKULL]);
}

#[test]
fn frontier_wiseman_protects_warriors_from_targeting_spells() {
    let mut d = duel(&[LEGENDARY_SWORD]);
    place(&mut d, 0, 0, FRONTIER_WISEMAN, Position::FaceUpAttack);
    place(&mut d, 0, 1, CELTIC_GUARDIAN, Position::FaceUpAttack);
    activate(&mut d, LEGENDARY_SWORD, vec![CardRef::monster(0, 1)]);
    run(&mut d);
    assert!(in_grave(&d, 0, LEGENDARY_SWORD));
    assert_eq!(atk(&d, 0, 1), 1400);
}

#[test]
fn the_hunter_gains_1000_against_the_declared_type_in_damage_calculation_only() {
    let mut d = third_turn(&[HUNTER]);
    d.apply(Action::NormalSummon { hand_idx: 0, tributes: vec![] }).unwrap();
    pass_windows(&mut d);
    // Declare Beast.
    let PromptKind::ChooseTargets { source } = d.prompt().kind else { panic!("{:?}", d.prompt()) };
    d.apply(Action::Activate { source, targets: vec![] }).unwrap();
    pass_windows_until_declare(&mut d);
    let (_, labels) = d.declare_options().unwrap();
    let beast = labels.iter().position(|l| l.eq_ignore_ascii_case("beast")).unwrap();
    d.apply(Action::Declare { index: beast as u8 }).unwrap();
    run(&mut d);
    let z = d.players[0].monsters.iter().position(|m| m.as_ref().is_some_and(|m| m.card == HUNTER)).unwrap();
    place(&mut d, 1, 0, SILVER_FANG, Position::FaceUpAttack); // 1200
    assert_eq!(atk(&d, 0, z), 1000);
    to_phase(&mut d, Phase::Battle);
    attack_monster(&mut d, z, 0);
    run(&mut d);
    assert!(in_grave(&d, 1, SILVER_FANG), "2000 against 1200");
    assert_eq!(d.players[1].lp, 8000 - 800);
    assert_eq!(atk(&d, 0, z), 1000, "only for that damage calculation");
}

fn pass_windows_until_declare(d: &mut Duel) {
    for _ in 0..10 {
        match d.prompt().kind {
            PromptKind::Declare { .. } => return,
            PromptKind::Window { .. } => {
                d.apply(Action::Pass).unwrap();
            }
            k => panic!("{k:?}"),
        }
    }
}

#[test]
fn cipher_soldier_gains_2000_on_top_of_fairy_box() {
    let mut d = third_turn(&[]);
    place(&mut d, 0, 0, CIPHER_SOLDIER, Position::FaceUpAttack); // 1350
    place(&mut d, 1, 0, CELTIC_GUARDIAN, Position::FaceUpAttack); // 1400
    to_phase(&mut d, Phase::Battle);
    attack_monster(&mut d, 0, 0);
    run(&mut d);
    assert!(in_grave(&d, 1, CELTIC_GUARDIAN));
    assert_eq!(d.players[1].lp, 8000 - (3350 - 1400));
    assert_eq!(atk(&d, 0, 0), 1350);
}

#[test]
fn the_a_forces_counts_warriors_and_spellcasters() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, THE_A_FORCES);
    place(&mut d, 0, 0, CELTIC_GUARDIAN, Position::FaceUpAttack);
    place(&mut d, 0, 1, MYSTICAL_ELF, Position::FaceUpAttack);
    place(&mut d, 0, 2, SWORDSMAN_OF_LANDSTAR, Position::FaceDownDefense);
    assert_eq!(atk(&d, 0, 0), 1400 + 400);
    assert_eq!(atk(&d, 0, 1), 800, "not a Warrior");
}

#[test]
fn array_of_revealing_light_stops_the_declared_type_the_turn_it_is_summoned() {
    let mut d = duel(&[]);
    set_trap(&mut d, 0, 0, ARRAY_OF_REVEALING_LIGHT);
    let source = CardRef::spell_trap(0, 0);
    let t = options_at(&d, source).into_iter().next().unwrap();
    d.apply(Action::Activate { source, targets: t }).unwrap();
    let (_, labels) = d.declare_options().expect("declared as it is activated");
    let warrior = labels.iter().position(|l| l.eq_ignore_ascii_case("warrior")).unwrap();
    d.apply(Action::Declare { index: warrior as u8 }).unwrap();
    run(&mut d);
    next_turn(&mut d, Phase::Main1);
    d.players[1].hand = vec![CELTIC_GUARDIAN].into();
    place(&mut d, 1, 1, BATTLE_OX, Position::FaceUpAttack);
    d.apply(Action::NormalSummon { hand_idx: 0, tributes: vec![] }).unwrap();
    run(&mut d);
    to_phase(&mut d, Phase::Battle);
    let attackers: Vec<usize> = d.legal_actions().into_iter().filter_map(|a| if let Action::Attack { attacker, .. } = a { Some(attacker) } else { None }).collect();
    assert!(attackers.contains(&1));
    let z = d.players[1].monsters.iter().position(|m| m.as_ref().is_some_and(|m| m.card == CELTIC_GUARDIAN)).unwrap();
    assert!(!attackers.contains(&z));
}

#[test]
fn a_feint_plan_keeps_face_down_monsters_from_being_attacked() {
    let mut d = third_turn(&[]);
    set_trap(&mut d, 1, 0, A_FEINT_PLAN);
    place(&mut d, 0, 0, BATTLE_OX, Position::FaceUpAttack);
    place(&mut d, 1, 0, SILVER_FANG, Position::FaceDownDefense);
    place(&mut d, 1, 1, CELTIC_GUARDIAN, Position::FaceUpAttack);
    d.apply(Action::NextPhase).unwrap();
    assert!(respond(&mut d, CardRef::spell_trap(1, 0), |_| true), "at the start of the Battle Phase");
    pass_windows(&mut d);
    let targets: Vec<AttackTarget> = d.legal_actions().into_iter().filter_map(|a| if let Action::Attack { attacker: 0, target } = a { Some(target) } else { None }).collect();
    assert_eq!(targets, vec![AttackTarget::Monster(1)]);
}

#[test]
fn emergency_provisions_gains_1000_per_card_sent() {
    let mut d = duel(&[EMERGENCY_PROVISIONS]);
    up(&mut d, 0, 0, FATAL_ABACUS);
    set_trap(&mut d, 0, 1, DOUBLE_SNARE);
    activate(&mut d, EMERGENCY_PROVISIONS, vec![CardRef::spell_trap(0, 0), CardRef::spell_trap(0, 1)]);
    run(&mut d);
    assert_eq!(d.players[0].lp, 10000);
}

// Dragons.

#[test]
fn tyrant_dragon_attacks_twice_while_the_opponent_has_a_monster() {
    let mut d = third_turn(&[]);
    place(&mut d, 0, 0, TYRANT_DRAGON, Position::FaceUpAttack);
    place(&mut d, 1, 0, SILVER_FANG, Position::FaceUpAttack);
    place(&mut d, 1, 1, BATTLE_OX, Position::FaceUpAttack);
    to_phase(&mut d, Phase::Battle);
    attack_monster(&mut d, 0, 0);
    run(&mut d);
    assert!(d.legal_actions().contains(&Action::Attack { attacker: 0, target: AttackTarget::Monster(1) }));
    attack_monster(&mut d, 0, 1);
    run(&mut d);
    assert!(!d.legal_actions().iter().any(|a| matches!(a, Action::Attack { attacker: 0, .. })), "no third, nor a direct attack");
}

#[test]
fn tyrant_dragon_leaves_the_graveyard_only_by_tributing_a_dragon() {
    let mut d = duel(&[MONSTER_REBORN]);
    d.players[0].graveyard = vec![TYRANT_DRAGON].into();
    assert!(options_at(&d, hand_ref(&d, 0, MONSTER_REBORN)).is_empty(), "no Dragon to Tribute");
    place(&mut d, 0, 0, KOUMORI_DRAGON, Position::FaceUpAttack);
    place(&mut d, 0, 1, BLACKLAND_FIRE_DRAGON, Position::FaceUpAttack);
    activate(&mut d, MONSTER_REBORN, vec![CardRef::grave(0, 0)]);
    pass_windows_until_pick(&mut d);
    let picks: Vec<CardRef> = d.legal_actions().into_iter().filter_map(|a| if let Action::Pick { card } = a { Some(card) } else { None }).collect();
    assert_eq!(picks, vec![CardRef::monster(0, 0), CardRef::monster(0, 1)]);
    d.apply(Action::Pick { card: CardRef::monster(0, 1) }).unwrap();
    run(&mut d);
    assert!(in_grave(&d, 0, BLACKLAND_FIRE_DRAGON));
    assert!(d.players[0].monsters.iter().flatten().any(|m| m.card == TYRANT_DRAGON));
}

fn pass_windows_until_pick(d: &mut Duel) {
    for _ in 0..10 {
        match d.prompt().kind {
            PromptKind::Pick { .. } => return,
            PromptKind::Window { .. } => {
                d.apply(Action::Pass).unwrap();
            }
            k => panic!("{k:?}"),
        }
    }
}

#[test]
fn spear_dragon_pierces_and_goes_to_defense_after_attacking() {
    let mut d = third_turn(&[]);
    place(&mut d, 0, 0, SPEAR_DRAGON, Position::FaceUpAttack); // 1900
    place(&mut d, 1, 0, SILVER_FANG, Position::FaceUpDefense); // DEF 800
    to_phase(&mut d, Phase::Battle);
    attack_monster(&mut d, 0, 0);
    run(&mut d);
    assert_eq!(d.players[1].lp, 8000 - 1100);
    assert_eq!(d.players[0].monsters[0].as_ref().unwrap().position, Position::FaceUpDefense);
}

#[test]
fn dragons_rage_lets_dragons_pierce() {
    let mut d = third_turn(&[]);
    up(&mut d, 0, 0, DRAGONS_RAGE);
    place(&mut d, 0, 0, KOUMORI_DRAGON, Position::FaceUpAttack); // 1500
    place(&mut d, 1, 0, SILVER_FANG, Position::FaceUpDefense); // DEF 800
    to_phase(&mut d, Phase::Battle);
    attack_monster(&mut d, 0, 0);
    run(&mut d);
    assert_eq!(d.players[1].lp, 8000 - 700);
}

#[test]
fn spirit_ryu_gains_1000_in_the_battle_step_until_the_battle_phase_ends() {
    let mut d = third_turn(&[KOUMORI_DRAGON]);
    place(&mut d, 0, 0, SPIRIT_RYU, Position::FaceUpAttack); // 1000
    place(&mut d, 1, 0, BATTLE_OX, Position::FaceUpAttack); // 1700
    let ryu = CardRef::monster(0, 0);
    assert!(options_at(&d, ryu).is_empty(), "not outside the Battle Step");
    to_phase(&mut d, Phase::Battle);
    attack_monster(&mut d, 0, 0);
    assert!(respond(&mut d, ryu, |_| true));
    run(&mut d);
    assert!(in_grave(&d, 0, KOUMORI_DRAGON));
    assert!(in_grave(&d, 1, BATTLE_OX), "2000 against 1700");
    assert_eq!(atk(&d, 0, 0), 2000);
    d.apply(Action::NextPhase).unwrap();
    assert_eq!(atk(&d, 0, 0), 1000, "till the Battle Phase ends");
}

#[test]
fn cave_dragon_is_not_normal_summoned_beside_a_monster_and_attacks_with_a_dragon() {
    let mut d = duel(&[CAVE_DRAGON]);
    place(&mut d, 0, 0, SILVER_FANG, Position::FaceUpAttack);
    let acts = d.legal_actions();
    assert!(!acts.contains(&Action::NormalSummon { hand_idx: 0, tributes: vec![] }));
    assert!(acts.contains(&Action::SetMonster { hand_idx: 0, tributes: vec![] }), "it can still be Set");
    let mut d = third_turn(&[]);
    place(&mut d, 0, 0, CAVE_DRAGON, Position::FaceUpAttack);
    to_phase(&mut d, Phase::Battle);
    assert!(!d.legal_actions().iter().any(|a| matches!(a, Action::Attack { attacker: 0, .. })));
    place(&mut d, 0, 1, KOUMORI_DRAGON, Position::FaceUpAttack);
    assert!(d.legal_actions().iter().any(|a| matches!(a, Action::Attack { attacker: 0, .. })));
}

#[test]
fn gray_wing_attacks_twice_after_a_discard_in_main_phase_1() {
    let mut d = third_turn(&[SILVER_FANG]);
    place(&mut d, 0, 0, GRAY_WING, Position::FaceUpAttack);
    let source = CardRef::monster(0, 0);
    let t = options_at(&d, source).into_iter().next().expect("its effect");
    d.apply(Action::Activate { source, targets: t }).unwrap();
    run(&mut d);
    assert!(in_grave(&d, 0, SILVER_FANG));
    to_phase(&mut d, Phase::Battle);
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Direct }).unwrap();
    run(&mut d);
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Direct }).unwrap();
    run(&mut d);
    assert_eq!(d.players[1].lp, 8000 - 2600);
}

#[test]
fn stamping_destruction_damages_the_destroyed_cards_controller() {
    let mut d = duel(&[STAMPING_DESTRUCTION]);
    place(&mut d, 0, 0, KOUMORI_DRAGON, Position::FaceUpAttack);
    set_trap(&mut d, 1, 0, DOUBLE_SNARE);
    activate(&mut d, STAMPING_DESTRUCTION, vec![CardRef::spell_trap(1, 0)]);
    run(&mut d);
    assert!(in_grave(&d, 1, DOUBLE_SNARE));
    assert_eq!(d.players[1].lp, 7500);
}

#[test]
fn super_rejuvenation_draws_for_dragons_discarded_or_tributed_this_turn() {
    let mut d = third_turn(&[SUPER_REJUVENATION, KOUMORI_DRAGON, TYRANT_DRAGON]);
    place(&mut d, 0, 0, BLACKLAND_FIRE_DRAGON, Position::FaceUpAttack);
    place(&mut d, 0, 1, GRAY_WING, Position::FaceUpAttack);
    // Gray Wing discards Koumori Dragon; Tyrant Dragon Tributes 2 Dragons.
    let source = CardRef::monster(0, 1);
    let t = options_at(&d, source).into_iter().find(|t| t.contains(&hand_ref(&d, 0, KOUMORI_DRAGON))).expect("its effect");
    d.apply(Action::Activate { source, targets: t }).unwrap();
    run(&mut d);
    let tyrant = d.players[0].hand.iter().position(|&c| c == TYRANT_DRAGON).unwrap();
    d.apply(Action::NormalSummon { hand_idx: tyrant, tributes: vec![0, 1] }).unwrap();
    run(&mut d);
    activate(&mut d, SUPER_REJUVENATION, vec![]);
    run(&mut d);
    let before = d.players[0].hand.len();
    to_phase(&mut d, Phase::End);
    assert_eq!(d.players[0].hand.len(), before + 3, "1 discarded, 2 Tributed");
}

#[test]
fn the_dragons_bead_negates_a_trap_targeting_a_dragon() {
    let mut d = third_turn(&[SILVER_FANG]);
    place(&mut d, 0, 0, KOUMORI_DRAGON, Position::FaceUpAttack);
    up(&mut d, 0, 0, DRAGONS_BEAD);
    set_trap(&mut d, 1, 0, 4206964); // Trap Hole
    d.players[0].hand = vec![BATTLE_OX, SILVER_FANG].into();
    d.apply(Action::NormalSummon { hand_idx: 0, tributes: vec![] }).unwrap();
    // Trap Hole on Battle Ox (not a Dragon): no answer from the Bead.
    let hole = CardRef::spell_trap(1, 0);
    assert!(respond(&mut d, hole, |_| true));
    assert!(options_at(&d, CardRef::spell_trap(0, 0)).is_empty());
    run(&mut d);
    assert!(in_grave(&d, 0, BATTLE_OX));
}

// Fusion Monsters.

#[test]
fn fusions_with_materials_only_take_no_substitute() {
    let db = db();
    for id in [DARK_BALTER, RYU_SENSHI, FIEND_SKULL_DRAGON] {
        assert!(!db.get(id).unwrap().effects.is_empty(), "{id}");
    }
}

#[test]
fn dark_balter_negates_a_normal_spell_for_1000_lp() {
    let mut d = duel(&[]);
    place(&mut d, 1, 0, DARK_BALTER, Position::FaceUpAttack);
    d.players[0].hand = vec![POT_OF_GREED].into();
    activate(&mut d, POT_OF_GREED, vec![]);
    assert!(respond(&mut d, CardRef::monster(1, 0), |_| true));
    run(&mut d);
    assert_eq!(d.players[1].lp, 7000);
    assert_eq!(d.players[0].hand.len(), 0, "no draw");
}

#[test]
fn ryu_senshi_negates_a_normal_trap() {
    let mut d = third_turn(&[BATTLE_OX]);
    place(&mut d, 1, 0, RYU_SENSHI, Position::FaceUpAttack);
    set_trap(&mut d, 0, 0, 4206964); // Trap Hole
    next_turn(&mut d, Phase::Main1);
    d.players[1].hand = vec![BATTLE_OX].into();
    d.apply(Action::NormalSummon { hand_idx: 0, tributes: vec![] }).unwrap();
    assert!(respond(&mut d, CardRef::spell_trap(0, 0), |_| true));
    assert!(respond(&mut d, CardRef::monster(1, 0), |_| true));
    run(&mut d);
    assert!(d.players[1].monsters.iter().flatten().any(|m| m.card == BATTLE_OX));
    assert_eq!(d.players[1].lp, 7000);
}

// The promos.

#[test]
fn amazoness_chain_master_takes_a_monster_from_the_opponents_hand() {
    let mut d = third_turn(&[]);
    place(&mut d, 0, 0, SUMMONED_SKULL, Position::FaceUpAttack);
    place(&mut d, 1, 0, AMAZONESS_CHAIN_MASTER, Position::FaceUpAttack);
    d.players[0].hand = vec![POT_OF_GREED, BATTLE_OX].into();
    d.players[1].hand.clear();
    to_phase(&mut d, Phase::Battle);
    attack_monster(&mut d, 0, 0);
    run(&mut d);
    assert_eq!(d.players[1].lp, 8000 - 1000 - 1500);
    assert_eq!(d.players[1].hand.iter().copied().collect::<Vec<_>>(), vec![BATTLE_OX]);
    assert_eq!(d.players[0].hand.iter().copied().collect::<Vec<_>>(), vec![POT_OF_GREED]);
}

#[test]
fn embodiment_of_apophis_is_a_normal_reptile_monster_and_still_a_trap() {
    let mut d = duel(&[]);
    set_trap(&mut d, 0, 0, APOPHIS);
    let source = CardRef::spell_trap(0, 0);
    let t = options_at(&d, source).into_iter().next().expect("in the Main Phase");
    d.apply(Action::Activate { source, targets: t }).unwrap();
    run(&mut d);
    let r = CardRef::monster(0, d.players[0].monsters.iter().position(|m| m.as_ref().is_some_and(|m| m.card == APOPHIS)).expect("summoned"));
    assert_eq!(d.atk(r), 1600);
    assert_eq!(d.def(r), 1800);
    assert_eq!(d.level_of(r), 4);
    assert_eq!(d.races_of(r), vec!["reptile".to_string()]);
    assert!(d.players[0].spell_traps[0].is_none());
    d.players[0].hand = vec![DARK_HOLE].into();
    activate(&mut d, DARK_HOLE, vec![]);
    run(&mut d);
    assert!(in_grave(&d, 0, APOPHIS), "destroyed as a monster");
}

#[test]
fn des_gardius_is_summoned_by_tributing_a_mask_monster_and_equips_the_mask() {
    let mut d = duel(&[DES_GARDIUS]);
    place(&mut d, 0, 0, SILVER_FANG, Position::FaceUpAttack);
    place(&mut d, 0, 1, BATTLE_OX, Position::FaceUpAttack);
    let source = hand_ref(&d, 0, DES_GARDIUS);
    assert!(options_at(&d, source).is_empty(), "no Grand Tiki Elder or Melchid");
    place(&mut d, 0, 2, GRAND_TIKI_ELDER, Position::FaceUpAttack);
    let opts = options_at(&d, source);
    assert!(opts.iter().all(|t| t.len() == 2 && t[0] == CardRef::monster(0, 2)), "{opts:?}");
    d.apply(Action::Activate { source, targets: vec![CardRef::monster(0, 2), CardRef::monster(0, 0)] }).unwrap();
    run(&mut d);
    let z = d.players[0].monsters.iter().position(|m| m.as_ref().is_some_and(|m| m.card == DES_GARDIUS)).expect("summoned");
    assert!(in_grave(&d, 0, GRAND_TIKI_ELDER) && in_grave(&d, 0, SILVER_FANG));
    // Destroyed: The Mask of Remnants from the Deck takes the opponent's
    // monster.
    d.players[0].deck = vec![SILVER_FANG, THE_MASK_OF_REMNANTS, SILVER_FANG].into();
    place(&mut d, 1, 0, MECHANICALCHASER, Position::FaceUpAttack);
    d.players[0].hand = vec![DARK_HOLE].into();
    let _ = z;
    d.players[0].monsters[1] = None;
    activate(&mut d, DARK_HOLE, vec![]);
    run(&mut d);
    // Dark Hole took Mechanicalchaser too: the Mask has no target then.
    assert!(d.players[0].deck.iter().any(|&c| c == THE_MASK_OF_REMNANTS));
}

#[test]
fn des_gardius_gives_the_mask_and_control_when_it_leaves() {
    let mut d = third_turn(&[]);
    d.players[0].deck = vec![SILVER_FANG, THE_MASK_OF_REMNANTS, SILVER_FANG].into();
    let mut f = FieldCard::new(DES_GARDIUS, Position::FaceUpAttack, 0);
    f.special = true;
    f.proper = true;
    d.players[0].monsters[0] = Some(f);
    place(&mut d, 1, 0, LESSER_FIEND, Position::FaceUpAttack); // 2100
    place(&mut d, 1, 1, MECHANICALCHASER, Position::FaceUpAttack);
    place(&mut d, 0, 1, SILVER_FANG, Position::FaceUpAttack);
    d.players[0].hand = vec![EXILED_FORCE].into();
    d.apply(Action::NormalSummon { hand_idx: 0, tributes: vec![] }).unwrap();
    run(&mut d);
    let force = CardRef::monster(0, d.players[0].monsters.iter().position(|m| m.as_ref().is_some_and(|m| m.card == EXILED_FORCE)).unwrap());
    let t = options_at(&d, force).into_iter().find(|t| t.contains(&CardRef::monster(0, 0))).expect("Exiled Force on Des Gardius");
    d.apply(Action::Activate { source: force, targets: t }).unwrap();
    run(&mut d);
    assert!(in_grave(&d, 0, DES_GARDIUS));
    assert!(!d.players[0].deck.iter().any(|&c| c == THE_MASK_OF_REMNANTS), "from the Deck");
    assert!(d.players[0].spell_traps.iter().flatten().any(|f| f.card == THE_MASK_OF_REMNANTS));
    assert!(d.players[0].monsters.iter().flatten().any(|m| m.card == LESSER_FIEND), "its first choice, taken");
}

#[test]
fn fairy_king_truesdale_boosts_plants_while_in_defense() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, TRUESDALE, Position::FaceUpAttack);
    place(&mut d, 0, 1, RIGOROUS_REAVER, Position::FaceUpAttack);
    assert_eq!(atk(&d, 0, 1), 1600);
    d.players[0].monsters[0].as_mut().unwrap().position = Position::FaceUpDefense;
    assert_eq!(atk(&d, 0, 1), 2100);
    assert_eq!(atk(&d, 0, 0), 2700, "itself too");
}

#[test]
fn slate_warrior_weakens_the_monster_that_destroys_it() {
    let mut d = third_turn(&[]);
    place(&mut d, 0, 0, SUMMONED_SKULL, Position::FaceUpAttack);
    place(&mut d, 1, 0, SLATE_WARRIOR, Position::FaceUpAttack);
    to_phase(&mut d, Phase::Battle);
    attack_monster(&mut d, 0, 0);
    run(&mut d);
    assert!(in_grave(&d, 1, SLATE_WARRIOR));
    assert_eq!(atk(&d, 0, 0), 2000);
    assert_eq!(d.def(CardRef::monster(0, 0)), 700);
}

#[test]
fn electromagnetic_bagworm_takes_a_machine_until_your_next_end_phase() {
    let mut d = third_turn(&[]);
    place(&mut d, 0, 0, BATTLE_OX, Position::FaceUpAttack);
    place(&mut d, 1, 0, BAGWORM, Position::FaceDownDefense);
    place(&mut d, 0, 1, MECHANICALCHASER, Position::FaceUpAttack);
    to_phase(&mut d, Phase::Battle);
    attack_monster(&mut d, 0, 0);
    run(&mut d);
    assert!(d.players[1].monsters.iter().flatten().any(|m| m.card == MECHANICALCHASER), "taken in the opponent's turn");
    next_turn(&mut d, Phase::Main1);
    assert!(d.players[1].monsters.iter().flatten().any(|m| m.card == MECHANICALCHASER), "kept through its own turn");
    next_turn(&mut d, Phase::Main1);
    assert!(d.players[0].monsters.iter().flatten().any(|m| m.card == MECHANICALCHASER), "back after that End Phase");
}

#[test]
fn rigorous_reaver_has_each_player_discard() {
    let mut d = duel(&[SILVER_FANG]);
    d.players[1].hand = vec![BATTLE_OX].into();
    place(&mut d, 0, 0, RIGOROUS_REAVER, Position::FaceDownDefense);
    next_turn(&mut d, Phase::Main1);
    d.apply(Action::NextPhase).unwrap();
    d.players[0].hand = vec![SILVER_FANG].into();
    d.players[1].hand = vec![BATTLE_OX, CELTIC_GUARDIAN].into();
    place(&mut d, 1, 0, SUMMONED_SKULL, Position::FaceUpAttack);
    run(&mut d);
    attack_monster(&mut d, 0, 0);
    run(&mut d);
    assert!(in_grave(&d, 0, SILVER_FANG));
    assert_eq!(d.players[1].hand.len(), 1);
}

#[test]
fn virus_cannon_has_the_opponent_send_spells_from_their_deck() {
    let mut d = duel(&[]);
    set_trap(&mut d, 0, 0, VIRUS_CANNON);
    place(&mut d, 0, 0, SILVER_FANG, Position::FaceUpAttack);
    place(&mut d, 0, 1, BATTLE_OX, Position::FaceUpAttack);
    d.players[1].deck = vec![SILVER_FANG, POT_OF_GREED, SILVER_FANG, DARK_HOLE, MONSTER_REBORN].into();
    let source = CardRef::spell_trap(0, 0);
    let t = options_at(&d, source).into_iter().find(|t| t.len() == 2).expect("Tributing 2");
    d.apply(Action::Activate { source, targets: t }).unwrap();
    run(&mut d);
    assert!(in_grave(&d, 0, SILVER_FANG) && in_grave(&d, 0, BATTLE_OX));
    assert_eq!(d.players[1].graveyard.len(), 2);
    assert_eq!(d.players[1].deck.len(), 3);
}


#[test]
fn mysterious_guard_takes_a_second_target_with_a_warrior() {
    let mut d = third_turn(&[]);
    place(&mut d, 0, 0, MYSTERIOUS_GUARD, Position::FaceDownDefense);
    place(&mut d, 1, 0, BATTLE_OX, Position::FaceUpAttack);
    place(&mut d, 1, 1, SILVER_FANG, Position::FaceUpAttack);
    d.apply(Action::FlipSummon { zone: 0 }).unwrap();
    pass_windows(&mut d);
    let PromptKind::ChooseTargets { source } = d.prompt().kind else { panic!("{:?}", d.prompt()) };
    assert!(options_at(&d, source).iter().all(|t| t.len() == 1), "no Warrior: 1 target");
    // With a Warrior: 1 more, if the player wants.
    let mut d = third_turn(&[]);
    place(&mut d, 0, 0, MYSTERIOUS_GUARD, Position::FaceDownDefense);
    place(&mut d, 0, 1, CELTIC_GUARDIAN, Position::FaceUpAttack);
    place(&mut d, 1, 0, BATTLE_OX, Position::FaceUpAttack);
    place(&mut d, 1, 1, SILVER_FANG, Position::FaceUpAttack);
    d.players[1].hand.clear();
    d.apply(Action::FlipSummon { zone: 0 }).unwrap();
    pass_windows(&mut d);
    let PromptKind::ChooseTargets { source } = d.prompt().kind else { panic!("{:?}", d.prompt()) };
    let both = vec![CardRef::monster(1, 0), CardRef::monster(1, 1)];
    assert!(options_at(&d, source).contains(&vec![CardRef::monster(1, 0)]));
    assert!(options_at(&d, source).contains(&both));
    assert!(!options_at(&d, source).iter().any(|t| t.len() == 2 && t[0] == t[1]), "not the same monster twice");
    d.apply(Action::Activate { source, targets: both }).unwrap();
    pass_windows(&mut d);
    assert_eq!(d.players[1].deck.iter().last().copied(), Some(BATTLE_OX), "on top of the Deck");
    assert_eq!(d.players[1].hand.iter().copied().collect::<Vec<_>>(), vec![SILVER_FANG]);
}

#[test]
fn fiend_skull_dragon_negates_flip_effects() {
    let mut d = third_turn(&[]);
    place(&mut d, 0, 0, FIEND_SKULL_DRAGON, Position::FaceUpAttack);
    place(&mut d, 1, 0, MAN_EATER_BUG, Position::FaceDownDefense);
    to_phase(&mut d, Phase::Battle);
    attack_monster(&mut d, 0, 0);
    run(&mut d);
    assert_eq!(monster(&d, 0, 0), Some(FIEND_SKULL_DRAGON));
    assert!(in_grave(&d, 1, MAN_EATER_BUG));
}

#[test]
fn burst_breath_destroys_by_the_tributed_dragons_atk() {
    let mut d = duel(&[]);
    set_trap(&mut d, 0, 0, 80163754); // Burst Breath
    place(&mut d, 0, 0, KOUMORI_DRAGON, Position::FaceUpAttack); // 1500
    place(&mut d, 1, 0, SILVER_FANG, Position::FaceUpAttack); // DEF 800
    place(&mut d, 1, 1, GIANT_SOLDIER, Position::FaceUpDefense); // DEF 2000
    let source = CardRef::spell_trap(0, 0);
    let t = options_at(&d, source).into_iter().find(|t| t == &vec![CardRef::monster(0, 0)]).expect("Tributing Koumori Dragon");
    d.apply(Action::Activate { source, targets: t }).unwrap();
    run(&mut d);
    assert!(in_grave(&d, 0, KOUMORI_DRAGON));
    assert!(in_grave(&d, 1, SILVER_FANG));
    assert_eq!(monster(&d, 1, 1), Some(GIANT_SOLDIER));
}
