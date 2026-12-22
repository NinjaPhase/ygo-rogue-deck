//! The later cards Rogue Mode's packs and decks use, first printed in OCG
//! Series 6 to 12, as YGOScript: `core/scripts/series6` to `series12`.
//! Beyond the older sets: `bottom_battle_destroyed`, `optional_spirit_return`,
//! `equip_destroyed_instead`, `monsters_left_field`, `banished(this)`,
//! `equipped_returned_to_hand`, `name_becomes`, `treated_as_toon`,
//! `this_turn(..., current)`, `raise_level`, `left_as_race`.

use crate::common::*;
use duel_core::action::AttackTarget;
use duel_core::engine::PromptKind;
use duel_core::*;

const SILVER_FANG: CardId = 90357090; // Level 3, 1200/800, EARTH Beast
const BLUE_EYES: CardId = 89631139; // 3000/2500
const DARK_MAGICIAN: CardId = 36996508; // Level 7 Spellcaster, DARK
const MYSTICAL_ELF: CardId = 15025844; // Level 4 Spellcaster, LIGHT
const SUMMONED_SKULL: CardId = 70781052;
const TOON_WORLD: CardId = 15259703;
const TOON_MERMAID: CardId = 65458948; // Level 4 Toon, WATER Aqua
const TOON_SUMMONED_SKULL: CardId = 91842653;
const KAISER_SEA_HORSE: CardId = 17444133; // Level 4 Sea Serpent
const MYSTIC_TOMATO: CardId = 83011277; // Level 4 Plant, 1400/1100
const MIRROR_FORCE: CardId = 44095762;
const POT_OF_GREED: CardId = 55144522;
const DARK_HOLE: CardId = 53129443;
const MYSTICAL_SPACE_TYPHOON: CardId = 5318639;
const SPIRIT_REAPER: CardId = 23205979;
const RED_EYES_BLACK_DRAGON: CardId = 74677422;
const MOTHER_GRIZZLY: CardId = 57839750; // Level 4 WATER Beast-Warrior
const FENRIR: CardId = 218704; // Level 4 WATER Beast
const SANGA: CardId = 25955164;

const TWIN_BARREL_DRAGON: CardId = 70050374;
const MIRROR_OF_YATA: CardId = 1200843;
const ORB_OF_YASAKA: CardId = 74115234;
const FISH_DEPTH_CHARGE: CardId = 58873391;
const BOTANICAL_GIRL: CardId = 84824601;
const GIGANTIC_CEPHALOTUS: CardId = 82116191;
const TYTANNIAL: CardId = 11819616;
const DNA_CHECKUP: CardId = 27340877;
const PLANT_FOOD_CHAIN: CardId = 54451023;
const THE_WORLD_TREE: CardId = 5973663;
const LONEFIRE_BLOSSOM: CardId = 48686504;
const HALF_OR_NOTHING: CardId = 15552258;
const RED_EYES_WYVERN: CardId = 67300516;
const AEGIS_OF_THE_OCEAN_DRAGON_LORD: CardId = 7935043;
const HYDRO_PRESSURE_CANNON: CardId = 12174035;
const WATER_HAZARD: CardId = 49669730;
const FORGOTTEN_TEMPLE_OF_THE_DEEP: CardId = 43889633;
const AMAZONESS_VILLAGE: CardId = 712559;
const AMAZONESS_SAGE: CardId = 53162898;
const AMAZONESS_TRAINEE: CardId = 89567993;
const AMAZONESS_ARCHER: CardId = 91869203; // Level 4
const AMAZONESS_BLOWPIPER: CardId = 73574678; // Level 3
const ROSE_WITCH: CardId = 23087070;
const FISH_AND_KICKS: CardId = 32703716;
const SURFACE: CardId = 33057951;
const AMAZONESS_SCOUTS: CardId = 71209500;
const DICEPHOON: CardId = 3493058;
const ANCIENT_DRAGON: CardId = 38520918;
const SOUL_CHARGE: CardId = 54447022;
const DARK_RENEWAL: CardId = 9287078;
const TOON_BRIEFCASE: CardId = 5832914;
const ROULETTE_SPIDER: CardId = 36708764;
const TOON_MASK: CardId = 79447365;
const COMIC_HAND: CardId = 33453260;
const JURAGEDO: CardId = 59546797;
const CARD_OF_DEMISE: CardId = 59750328;
const TOON_DARK_MAGICIAN: CardId = 21296502;
const GIANT_REX: CardId = 80280944;
const ATTACK_GUIDANCE_ARMOR: CardId = 3103067;

const ALL: [CardId; 36] = [
    TWIN_BARREL_DRAGON, MIRROR_OF_YATA, ORB_OF_YASAKA, FISH_DEPTH_CHARGE, BOTANICAL_GIRL, GIGANTIC_CEPHALOTUS, TYTANNIAL, DNA_CHECKUP, PLANT_FOOD_CHAIN,
    THE_WORLD_TREE, LONEFIRE_BLOSSOM, HALF_OR_NOTHING, RED_EYES_WYVERN, AEGIS_OF_THE_OCEAN_DRAGON_LORD, HYDRO_PRESSURE_CANNON, WATER_HAZARD,
    FORGOTTEN_TEMPLE_OF_THE_DEEP, AMAZONESS_VILLAGE, AMAZONESS_SAGE, AMAZONESS_TRAINEE, ROSE_WITCH, FISH_AND_KICKS, SURFACE, AMAZONESS_SCOUTS, DICEPHOON,
    ANCIENT_DRAGON, SOUL_CHARGE, DARK_RENEWAL, TOON_BRIEFCASE, ROULETTE_SPIDER, TOON_MASK, COMIC_HAND, JURAGEDO, CARD_OF_DEMISE, TOON_DARK_MAGICIAN, GIANT_REX,
];

fn hand_count(d: &Duel, p: PlayerId) -> usize {
    d.players[p].hand.len()
}

fn grave(d: &Duel, p: PlayerId, id: CardId) -> bool {
    in_grave(d, p, id)
}

fn field_up(d: &mut Duel, p: PlayerId, zone: usize, id: CardId) {
    up(d, p, zone, id);
}

/// Everything settles: windows passed, triggers used with their first
/// choice, questions answered yes.
fn settle_all(d: &mut Duel) {
    run(d);
}

#[test]
fn every_card_here_is_scripted() {
    let db = db();
    for id in ALL.into_iter().chain([ATTACK_GUIDANCE_ARMOR]) {
        let c = db.get(id).unwrap_or_else(|| panic!("{id} is in the database"));
        assert!(!c.effects.is_empty(), "{} has effects", c.name);
    }
}

// Helpers.

const ASURA_PRIEST: CardId = 2134346; // a Level 4 Spirit
const SEVEN_COLORED_FISH: CardId = 23771716; // Level 4 Fish, WATER, 1800/800
const WATER_ELEMENT: CardId = 3732747; // Level 3 Aqua, WATER
const PSYCHIC_KAPPA: CardId = 7892180; // Level 2 Aqua, WATER

fn normal_summon(d: &mut Duel, id: CardId) {
    let idx = d.players[0].hand.iter().position(|&c| c == id).expect("in hand");
    d.apply(Action::NormalSummon { hand_idx: idx, tributes: vec![] }).unwrap();
}

fn activate_from_hand(d: &mut Duel, id: CardId) {
    activate(d, id, vec![]);
}

fn in_hand(d: &Duel, p: PlayerId, id: CardId) -> bool {
    d.players[p].hand.iter().any(|&c| c == id)
}

fn lp(d: &Duel, p: PlayerId) -> i32 {
    d.players[p].lp
}

fn st(d: &Duel, p: PlayerId, z: usize) -> Option<CardId> {
    d.players[p].spell_traps[z].as_ref().map(|f| f.card)
}

/// Whether `p` controls the Spell/Trap, wherever it is.
fn controls_st(d: &Duel, p: PlayerId, id: CardId) -> bool {
    d.players[p].spell_traps.iter().flatten().any(|f| f.card == id)
}

/// The zone of `p`'s Spell/Trap `id`.
fn st_zone(d: &Duel, p: PlayerId, id: CardId) -> usize {
    d.players[p].spell_traps.iter().position(|f| f.as_ref().is_some_and(|f| f.card == id)).expect("it is there")
}

fn can_activate(d: &Duel, source: CardRef) -> bool {
    !options_at(d, source).is_empty()
}

// The Duelist Genesis.

#[test]
fn twin_barrel_dragon_asks_for_a_card_the_opponent_controls_when_summoned() {
    let mut d = duel(&[TWIN_BARREL_DRAGON]);
    set_trap(&mut d, 1, 0, MIRROR_FORCE);
    normal_summon(&mut d, TWIN_BARREL_DRAGON);
    let PromptKind::ChooseTargets { source } = d.prompt().kind else { panic!("{:?}", d.prompt().kind) };
    let opts = options_at(&d, source);
    assert!(!opts.is_empty());
    assert!(opts.iter().all(|t| t == &vec![CardRef::spell_trap(1, 0)]), "only the opponent's card");
}

#[test]
fn fish_depth_charge_needs_a_fish_to_tribute() {
    let mut d = duel(&[]);
    set_trap(&mut d, 0, 0, FISH_DEPTH_CHARGE);
    place(&mut d, 1, 0, SUMMONED_SKULL, Position::FaceUpAttack);
    let charge = CardRef::spell_trap(0, 0);
    place(&mut d, 0, 0, KAISER_SEA_HORSE, Position::FaceUpAttack);
    assert!(!can_activate(&d, charge), "a Sea Serpent is not a Fish");
    place(&mut d, 0, 1, SEVEN_COLORED_FISH, Position::FaceUpAttack);
    assert!(can_activate(&d, charge));
}

#[test]
fn fish_depth_charge_tributes_a_fish_as_cost_then_destroys_a_card_and_draws() {
    let mut d = duel(&[]);
    set_trap(&mut d, 0, 0, FISH_DEPTH_CHARGE);
    place(&mut d, 0, 0, SEVEN_COLORED_FISH, Position::FaceUpAttack);
    place(&mut d, 1, 0, SUMMONED_SKULL, Position::FaceUpAttack);
    let before = hand_count(&d, 0);
    let source = CardRef::spell_trap(0, 0);
    let targets = options_at(&d, source).into_iter().find(|t| t.ends_with(&[CardRef::monster(1, 0)])).expect("it can target their monster");
    d.apply(Action::Activate { source, targets }).unwrap();
    run(&mut d);
    assert!(grave(&d, 0, SEVEN_COLORED_FISH), "Tributed as the cost");
    assert!(grave(&d, 1, SUMMONED_SKULL), "destroyed");
    assert_eq!(hand_count(&d, 0), before + 1, "and you draw 1 card");
}

// Mirror of Yata and Orb of Yasaka.

fn equip_to(d: &mut Duel, id: CardId, host: CardRef) {
    let source = hand_ref(d, 0, id);
    let targets = options_at(d, source).into_iter().find(|t| t.contains(&host)).expect("it can equip there");
    d.apply(Action::Activate { source, targets }).unwrap();
    run(d);
}

#[test]
fn mirror_of_yata_equips_only_to_a_spirit() {
    let mut d = duel(&[MIRROR_OF_YATA]);
    let source = hand_ref(&d, 0, MIRROR_OF_YATA);
    place(&mut d, 0, 0, SILVER_FANG, Position::FaceUpAttack);
    assert!(!can_activate(&d, source), "no Spirit to equip");
    place(&mut d, 0, 1, ASURA_PRIEST, Position::FaceUpAttack);
    let opts = options_at(&d, source);
    assert!(!opts.is_empty());
    assert!(opts.iter().all(|t| t.contains(&CardRef::monster(0, 1))), "only the Spirit");
}

#[test]
fn mirror_of_yata_is_destroyed_instead_of_the_equipped_spirit_in_battle() {
    let mut d = duel(&[MIRROR_OF_YATA]);
    place(&mut d, 0, 1, ASURA_PRIEST, Position::FaceUpAttack);
    place(&mut d, 1, 0, SUMMONED_SKULL, Position::FaceUpAttack);
    equip_to(&mut d, MIRROR_OF_YATA, CardRef::monster(0, 1));
    assert!(controls_st(&d, 0, MIRROR_OF_YATA));
    // The Spirit is attacked by a monster stronger than it.
    next_turn(&mut d, Phase::Battle);
    attack_monster(&mut d, 0, 1);
    run(&mut d);
    assert_eq!(monster(&d, 0, 1), Some(ASURA_PRIEST), "the Spirit stays");
    assert!(grave(&d, 0, MIRROR_OF_YATA), "the Equip Card goes in its place");
}

#[test]
fn mirror_of_yata_makes_the_end_phase_return_optional() {
    let mut d = duel(&[ASURA_PRIEST, MIRROR_OF_YATA]);
    normal_summon(&mut d, ASURA_PRIEST);
    run(&mut d);
    let z = zone_of(&d, 0, ASURA_PRIEST);
    equip_to(&mut d, MIRROR_OF_YATA, CardRef::monster(0, z));
    // The End Phase: the return asks; answered no, the Spirit stays.
    while d.phase != Phase::End {
        run(&mut d);
        d.apply(Action::NextPhase).unwrap();
    }
    let mut asked = false;
    for _ in 0..30 {
        match d.prompt().kind {
            PromptKind::Window { .. } => {
                d.apply(Action::Pass).unwrap();
            }
            PromptKind::ChooseTargets { source } => {
                let targets = options_at(&d, source).into_iter().next().unwrap_or_default();
                d.apply(Action::Activate { source, targets }).unwrap();
            }
            PromptKind::Ask { .. } => {
                asked = true;
                d.apply(Action::Answer { yes: false }).unwrap();
            }
            _ => break,
        }
    }
    assert!(asked, "it asks");
    assert_eq!(monster(&d, 0, z), Some(ASURA_PRIEST), "answered no: it stays");
}

#[test]
fn a_spirit_without_the_mirror_returns_with_no_question() {
    let mut d = duel(&[ASURA_PRIEST]);
    normal_summon(&mut d, ASURA_PRIEST);
    run(&mut d);
    while d.phase != Phase::End {
        run(&mut d);
        d.apply(Action::NextPhase).unwrap();
    }
    for _ in 0..30 {
        match d.prompt().kind {
            PromptKind::Window { .. } => {
                d.apply(Action::Pass).unwrap();
            }
            PromptKind::ChooseTargets { source } => {
                let targets = options_at(&d, source).into_iter().next().unwrap_or_default();
                d.apply(Action::Activate { source, targets }).unwrap();
            }
            PromptKind::Ask { .. } => panic!("no question"),
            _ => break,
        }
    }
    assert!(in_hand(&d, 0, ASURA_PRIEST), "returned to the hand");
}

#[test]
fn orb_of_yasaka_gains_lp_equal_to_the_original_atk_of_what_the_spirit_destroys() {
    let mut d = duel(&[ORB_OF_YASAKA]);
    place(&mut d, 0, 1, ASURA_PRIEST, Position::FaceUpAttack); // 1700
    place(&mut d, 1, 0, SILVER_FANG, Position::FaceUpAttack); // 1200
    equip_to(&mut d, ORB_OF_YASAKA, CardRef::monster(0, 1));
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Battle);
    let before = lp(&d, 0);
    attack_monster(&mut d, 1, 0);
    run(&mut d);
    assert!(grave(&d, 1, SILVER_FANG));
    assert_eq!(lp(&d, 1), 8000 - 500, "500 battle damage");
    assert_eq!(lp(&d, 0), before + 1200, "and you gain its original ATK");
}

#[test]
fn orb_of_yasaka_returns_to_the_hand_when_the_equipped_spirit_returns() {
    let mut d = duel(&[ASURA_PRIEST, ORB_OF_YASAKA]);
    normal_summon(&mut d, ASURA_PRIEST);
    run(&mut d);
    let z = zone_of(&d, 0, ASURA_PRIEST);
    equip_to(&mut d, ORB_OF_YASAKA, CardRef::monster(0, z));
    while d.phase != Phase::End {
        run(&mut d);
        d.apply(Action::NextPhase).unwrap();
    }
    run(&mut d);
    assert!(in_hand(&d, 0, ASURA_PRIEST), "the Spirit returned");
    assert!(in_hand(&d, 0, ORB_OF_YASAKA), "and the Orb with it");
    assert!(!grave(&d, 0, ORB_OF_YASAKA));
}


// Crossroads of Chaos.

const WOODLAND_SPRITE: CardId = 6979239; // Level 3 Plant, 900/400
const MYSTIC_TOMATO_ID: CardId = MYSTIC_TOMATO;

/// The turn player's monster at `z` attacks the opponent's at `target`.
fn battle(d: &mut Duel, attacker: usize, target: usize) {
    attack_monster(d, attacker, target);
    run(d);
}

#[test]
fn botanical_girl_adds_a_low_def_plant_from_the_deck_when_sent_from_the_field() {
    let mut d = duel(&[DARK_HOLE]);
    place(&mut d, 0, 0, BOTANICAL_GIRL, Position::FaceUpAttack);
    d.players[0].deck = vec![SILVER_FANG, WOODLAND_SPRITE, MYSTIC_TOMATO].into();
    activate_from_hand(&mut d, DARK_HOLE);
    run(&mut d);
    assert!(grave(&d, 0, BOTANICAL_GIRL));
    assert!(in_hand(&d, 0, WOODLAND_SPRITE), "a Plant with 1000 or less DEF");
    assert!(!in_hand(&d, 0, MYSTIC_TOMATO), "Mystic Tomato has 1100 DEF");
}

#[test]
fn gigantic_cephalotus_gains_200_atk_when_a_plant_goes_from_the_field_to_the_graveyard() {
    let mut d = duel(&[DARK_HOLE]);
    place(&mut d, 0, 0, GIGANTIC_CEPHALOTUS, Position::FaceUpAttack);
    place(&mut d, 1, 0, WOODLAND_SPRITE, Position::FaceUpAttack);
    place(&mut d, 1, 1, WOODLAND_SPRITE, Position::FaceUpAttack);
    place(&mut d, 0, 1, SILVER_FANG, Position::FaceUpAttack);
    // Dark Hole destroys the Cephalotus too; use a battle instead.
    d.players[0].hand.clear();
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Battle);
    assert_eq!(atk(&d, 0, 0), 1850);
    attack_monster(&mut d, 0, 0);
    run(&mut d);
    assert!(grave(&d, 1, WOODLAND_SPRITE));
    assert_eq!(atk(&d, 0, 0), 2050, "a Plant-Type monster was sent from the field to the Graveyard");
}

#[test]
fn gigantic_cephalotus_ignores_monsters_that_are_not_plants() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, GIGANTIC_CEPHALOTUS, Position::FaceUpAttack);
    place(&mut d, 1, 0, SILVER_FANG, Position::FaceUpAttack);
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Battle);
    attack_monster(&mut d, 0, 0);
    run(&mut d);
    assert!(grave(&d, 1, SILVER_FANG));
    assert_eq!(atk(&d, 0, 0), 1850);
}

#[test]
fn plant_food_chain_equips_a_plant_you_control_for_500_atk() {
    let mut d = duel(&[PLANT_FOOD_CHAIN]);
    set_trap(&mut d, 0, 0, PLANT_FOOD_CHAIN);
    d.players[0].hand.clear();
    place(&mut d, 0, 1, SILVER_FANG, Position::FaceUpAttack);
    let chain = CardRef::spell_trap(0, 0);
    assert!(!can_activate(&d, chain), "it needs a Plant");
    place(&mut d, 0, 2, WOODLAND_SPRITE, Position::FaceUpAttack);
    place(&mut d, 1, 0, WOODLAND_SPRITE, Position::FaceUpAttack);
    let opts = options_at(&d, chain);
    assert!(opts.iter().all(|t| t.contains(&CardRef::monster(0, 2))), "only your own Plant: {opts:?}");
    d.apply(Action::Activate { source: chain, targets: opts[0].clone() }).unwrap();
    run(&mut d);
    assert_eq!(atk(&d, 0, 2), 900 + 500);
}

#[test]
fn plant_food_chain_special_summons_a_plant_when_destroyed_by_a_card_effect() {
    let mut d = duel(&[MYSTICAL_SPACE_TYPHOON]);
    set_trap(&mut d, 0, 0, PLANT_FOOD_CHAIN);
    place(&mut d, 0, 2, WOODLAND_SPRITE, Position::FaceUpAttack);
    d.players[0].graveyard.push(duel_core::pile::Card::from(MYSTIC_TOMATO));
    let chain = CardRef::spell_trap(0, 0);
    let opts = options_at(&d, chain);
    d.apply(Action::Activate { source: chain, targets: opts[0].clone() }).unwrap();
    run(&mut d);
    let zone = st_zone(&d, 0, PLANT_FOOD_CHAIN);
    let source = hand_ref(&d, 0, MYSTICAL_SPACE_TYPHOON);
    let targets = options_at(&d, source).into_iter().find(|t| t.contains(&CardRef::spell_trap(0, zone))).expect("it can destroy it");
    d.apply(Action::Activate { source, targets }).unwrap();
    run(&mut d);
    assert!(controls_monster(&d, 0, MYSTIC_TOMATO), "Special Summoned from the Graveyard");
}

fn controls_monster(d: &Duel, p: PlayerId, id: CardId) -> bool {
    monsters(d, p).contains(&id)
}

#[test]
fn plant_food_chain_is_destroyed_when_the_monster_stops_being_a_plant() {
    let mut d = duel(&[]);
    set_trap(&mut d, 0, 0, PLANT_FOOD_CHAIN);
    place(&mut d, 0, 2, WOODLAND_SPRITE, Position::FaceUpAttack);
    let chain = CardRef::spell_trap(0, 0);
    let opts = options_at(&d, chain);
    d.apply(Action::Activate { source: chain, targets: opts[0].clone() }).unwrap();
    run(&mut d);
    assert!(controls_st(&d, 0, PLANT_FOOD_CHAIN));
    // Turned face-down, it is no face-up Plant any more.
    d.players[0].monsters[2].as_mut().unwrap().position = Position::FaceDownDefense;
    d.apply(Action::NextPhase).unwrap();
    run(&mut d);
    assert!(!controls_st(&d, 0, PLANT_FOOD_CHAIN), "destroyed: the equipped monster is no Plant now");
    assert!(grave(&d, 0, PLANT_FOOD_CHAIN));
}

#[test]
fn dna_checkup_has_the_opponent_declare_two_attributes() {
    let mut d = duel(&[]);
    set_trap(&mut d, 0, 0, DNA_CHECKUP);
    let checkup = CardRef::spell_trap(0, 0);
    assert!(!can_activate(&d, checkup), "no face-down monster");
    place(&mut d, 0, 0, SILVER_FANG, Position::FaceDownDefense);
    assert!(can_activate(&d, checkup));
    let opts = options_at(&d, checkup);
    d.apply(Action::Activate { source: checkup, targets: opts[0].clone() }).unwrap();
    let mut declared = 0;
    for _ in 0..40 {
        match d.prompt().kind {
            PromptKind::Window { .. } => {
                d.apply(Action::Pass).unwrap();
            }
            PromptKind::Declare { .. } => {
                let (_, options) = d.declare_options().expect("an attribute to declare");
                // Silver Fang is EARTH: declare the first two attributes the first time.
                declared += 1;
                let index = if declared == 1 { 0 } else { 1 };
                assert!(!options.is_empty());
                d.apply(Action::Declare { index }).unwrap();
            }
            _ => break,
        }
    }
    assert_eq!(declared, 2, "two Attributes");
}

#[test]
fn the_world_tree_gets_a_flower_counter_for_each_face_up_plant_destroyed() {
    let mut d = duel(&[DARK_HOLE]);
    up(&mut d, 0, 0, THE_WORLD_TREE);
    place(&mut d, 0, 0, WOODLAND_SPRITE, Position::FaceUpAttack);
    place(&mut d, 0, 1, WOODLAND_SPRITE, Position::FaceDownDefense);
    place(&mut d, 1, 0, SILVER_FANG, Position::FaceUpAttack);
    activate_from_hand(&mut d, DARK_HOLE);
    run(&mut d);
    let counters = d.players[0].spell_traps[0].as_ref().unwrap().counters;
    assert_eq!(counters, 1, "once for the Plants destroyed together; the face-down one wasn't face-up");
}

/// Use the Tree's effect that asks for `n` counters: the Tree says which
/// (the order of its effects), then the target is picked.
fn tree_effect(d: &mut Duel, index: u8, target: Option<CardRef>) {
    d.apply(Action::Activate { source: CardRef::spell_trap(0, 0), targets: vec![] }).unwrap();
    d.apply(Action::Declare { index }).unwrap();
    if let PromptKind::ChooseTargets { source } = d.prompt().kind {
        let targets = options_at(d, source).into_iter().find(|t| target.is_none_or(|x| t.contains(&x))).expect("a target");
        d.apply(Action::Activate { source, targets }).unwrap();
    }
    run(d);
}

#[test]
fn the_world_tree_with_two_counters_offers_the_one_and_two_counter_effects() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, THE_WORLD_TREE);
    place(&mut d, 0, 0, WOODLAND_SPRITE, Position::FaceUpAttack);
    place(&mut d, 1, 0, SUMMONED_SKULL, Position::FaceUpAttack);
    let tree = CardRef::spell_trap(0, 0);
    assert!(!can_activate(&d, tree), "no counters");
    d.players[0].spell_traps[0].as_mut().unwrap().counters = 2;
    d.apply(Action::Activate { source: tree, targets: vec![] }).unwrap();
    assert_eq!(d.legal_actions(), vec![Action::Declare { index: 0 }, Action::Declare { index: 1 }], "the 3 Counter effect has no Plant in the GY");
}

#[test]
fn the_world_tree_two_counters_destroy_a_card() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, THE_WORLD_TREE);
    place(&mut d, 0, 0, WOODLAND_SPRITE, Position::FaceUpAttack);
    place(&mut d, 1, 0, SUMMONED_SKULL, Position::FaceUpAttack);
    d.players[0].spell_traps[0].as_mut().unwrap().counters = 2;
    tree_effect(&mut d, 1, Some(CardRef::monster(1, 0)));
    assert!(grave(&d, 1, SUMMONED_SKULL));
    assert_eq!(d.players[0].spell_traps[0].as_ref().unwrap().counters, 0, "2 counters removed");
}

#[test]
fn the_world_tree_one_counter_gives_a_plant_400_atk_and_def() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, THE_WORLD_TREE);
    place(&mut d, 0, 0, WOODLAND_SPRITE, Position::FaceUpAttack);
    place(&mut d, 1, 0, SUMMONED_SKULL, Position::FaceUpAttack);
    d.players[0].spell_traps[0].as_mut().unwrap().counters = 1;
    tree_effect_one(&mut d);
    assert_eq!(atk(&d, 0, 0), 900 + 400);
    assert_eq!(d.players[0].spell_traps[0].as_ref().unwrap().counters, 0);
}

fn tree_effect_one(d: &mut Duel) {
    // With 1 counter only the first effect is usable: no choice to make.
    let source = CardRef::spell_trap(0, 0);
    let targets = options_at(d, source).into_iter().next().expect("it can be used");
    d.apply(Action::Activate { source, targets }).unwrap();
    run(d);
}

#[test]
fn the_world_tree_three_counters_special_summon_a_plant_from_the_graveyard() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, THE_WORLD_TREE);
    d.players[0].graveyard.push(duel_core::pile::Card::from(MYSTIC_TOMATO));
    d.players[0].spell_traps[0].as_mut().unwrap().counters = 3;
    tree_effect_last(&mut d);
    assert!(controls_monster(&d, 0, MYSTIC_TOMATO));
    assert_eq!(d.players[0].spell_traps[0].as_ref().unwrap().counters, 0);
}

fn tree_effect_last(d: &mut Duel) {
    // The only effect usable: no question, its target is in the GY.
    let source = CardRef::spell_trap(0, 0);
    let targets = options_at(d, source).into_iter().next().expect("it can be used");
    assert_eq!(targets[0].loc, Location::Grave);
    d.apply(Action::Activate { source, targets }).unwrap();
    run(d);
}

#[test]
fn lonefire_blossom_tributes_a_plant_to_special_summon_a_plant_from_the_deck() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, LONEFIRE_BLOSSOM, Position::FaceUpAttack);
    d.players[0].deck = vec![SILVER_FANG, MYSTIC_TOMATO].into();
    let source = CardRef::monster(0, 0);
    assert!(can_activate(&d, source));
    let targets = options_at(&d, source).into_iter().next().unwrap();
    d.apply(Action::Activate { source, targets }).unwrap();
    run(&mut d);
    assert!(controls_monster(&d, 0, MYSTIC_TOMATO));
    assert!(grave(&d, 0, LONEFIRE_BLOSSOM), "Tributed itself");
}

#[test]
fn rose_witch_counts_as_two_tributes_for_a_plant() {
    let mut d = duel(&[BLUE_EYES]);
    // A Level 7 or higher monster needs 2 Tributes.
    place(&mut d, 0, 0, ROSE_WITCH, Position::FaceUpAttack);
    let idx = d.players[0].hand.iter().position(|&c| c == BLUE_EYES).unwrap();
    let one = d.legal_actions().into_iter().any(|a| matches!(&a, Action::NormalSummon { hand_idx, tributes } if *hand_idx == idx && tributes == &vec![0]));
    assert!(!one, "Blue-Eyes isn't a Plant");
    let mut d = duel(&[DARK_MAGICIAN]);
    place(&mut d, 0, 0, ROSE_WITCH, Position::FaceUpAttack);
    assert!(!d.legal_actions().iter().any(|a| matches!(a, Action::NormalSummon { tributes, .. } if tributes == &vec![0])));
}

#[test]
fn red_eyes_wyvern_summons_a_red_eyes_monster_from_the_graveyard_in_the_end_phase() {
    let mut d = duel(&[]);
    d.players[0].graveyard.push(duel_core::pile::Card::from(RED_EYES_WYVERN));
    d.players[0].graveyard.push(duel_core::pile::Card::from(RED_EYES_BLACK_DRAGON));
    while d.phase != Phase::End {
        d.apply(Action::NextPhase).unwrap();
    }
    run(&mut d);
    assert!(controls_monster(&d, 0, RED_EYES_BLACK_DRAGON), "{:?}", d.legal_actions());
    assert!(d.players[0].banished.iter().any(|&c| c == RED_EYES_WYVERN), "banished as the cost");
}

#[test]
fn red_eyes_wyvern_needs_a_turn_with_no_normal_summon() {
    let mut d = duel(&[SILVER_FANG]);
    d.players[0].graveyard.push(duel_core::pile::Card::from(RED_EYES_WYVERN));
    d.players[0].graveyard.push(duel_core::pile::Card::from(RED_EYES_BLACK_DRAGON));
    normal_summon(&mut d, SILVER_FANG);
    run(&mut d);
    while d.phase != Phase::End {
        d.apply(Action::NextPhase).unwrap();
    }
    run(&mut d);
    assert!(!controls_monster(&d, 0, RED_EYES_BLACK_DRAGON));
}
