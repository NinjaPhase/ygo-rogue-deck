//! Advent of Union (OCG, 2002-07-18): the Union Monsters (equipping and
//! unequipping themselves, `from: union;`, `destroyed_instead`), the
//! monsters summoned by banishing others from the field (`summon { from:
//! extra_deck; }`), Kaiser Colosseum, Rivalry of Warlords, and Physical
//! Double's copying Token.
#![allow(dead_code)]
use super::ygoscript_the_new_ruler::*;
use duel_core::action::AttackTarget;
use duel_core::engine::PromptKind;
use duel_core::*;

pub const Y_DRAGON_HEAD: CardId = 65622692; // machine light L4 1500/1600
pub const Z_METAL_TANK: CardId = 64500000; // machine light L4 1500/1300
pub const X_HEAD_CANNON: CardId = 62651957; // machine light L4 1800/1500
pub const PITCH_DARK_DRAGON: CardId = 47415292; // dragon dark L3 900/600
pub const DARK_BLADE: CardId = 11321183; // warrior dark L4 1800/1500
pub const KIRYU: CardId = 84814897; // dragon dark L5 2000/1500
pub const DECAYED_COMMANDER: CardId = 10209545; // zombie earth L4 1000/1500
pub const ZOMBIE_TIGER: CardId = 47693640; // zombie earth L3 1400/1600
pub const GIANT_ORC: CardId = 73698349; // fiend dark L4 2200/0
pub const SECOND_GOBLIN: CardId = 19086954; // fiend dark L1 100/100
pub const VAMPIRIC_ORCHIS: CardId = 46571052; // plant earth L4 1700/1000
pub const DES_DENDLE: CardId = 12965761; // plant earth L4 300/2000
pub const WICKED_PLANT_TOKEN: CardId = 12965762; // plant earth L1 800/800
pub const BURNING_BEAST: CardId = 59364406; // pyro fire L4 1500/1000
pub const FREEZING_BEAST: CardId = 85359414; // aqua water L4 1500/1000
pub const UNION_RIDER: CardId = 11743119; // machine wind L2 1000/1000
pub const D_D_CRAZY_BEAST: CardId = 48148828; // beast earth L3 1400/1400
pub const SPELL_CANCELLER: CardId = 84636823; // machine wind L5 1800/1600
pub const NEKO_MANE_KING: CardId = 11021521; // beast earth L1 0/0
pub const HELPING_ROBO_FOR_COMBAT: CardId = 47025270; // machine light L4 1600/0
pub const DIMENSION_JAR: CardId = 73414375; // machine dark L2 200/200
pub const GREAT_PHANTOM_THIEF: CardId = 10809984; // spellcaster earth L3 1000/1000
pub const ROULETTE_BARREL: CardId = 46303688; // machine light L4 1000/2000
pub const PALADIN_OF_WHITE_DRAGON: CardId = 73398797; // dragon light L4 1900/1200
pub const WHITE_DRAGON_RITUAL: CardId = 9786492;
pub const FRONTLINE_BASE: CardId = 46181000;
pub const DEMOTION: CardId = 72575145;
pub const COMBINATION_ATTACK: CardId = 8964854;
pub const KAISER_COLOSSEUM: CardId = 35059553;
pub const AUTONOMOUS_ACTION_UNIT: CardId = 71453557;
pub const POISON_OF_THE_OLD_MAN: CardId = 8842266;
pub const ANTE: CardId = 34236961;
pub const DARK_CORE: CardId = 70231910;
pub const RAREGOLD_ARMOR: CardId = 7625614;
pub const METALSILVER_ARMOR: CardId = 33114323;
pub const KISHIDO_SPIRIT: CardId = 60519422;
pub const TRIBUTE_DOLL: CardId = 2903036;
pub const WAVE_MOTION_CANNON: CardId = 38992735;
pub const HUGE_REVOLUTION: CardId = 65396880;
pub const THUNDER_OF_RULER: CardId = 91781589;
pub const SPELL_SHIELD_TYPE_8: CardId = 38275183;
pub const METEORAIN: CardId = 64274292;
pub const PINEAPPLE_BLAST: CardId = 90669991;
pub const SECRET_BARREL: CardId = 27053506;
pub const PHYSICAL_DOUBLE: CardId = 63442604;
pub const MIRAGE_TOKEN: CardId = 63442605; // fiend dark L1 0/0
pub const RIVALRY_OF_WARLORDS: CardId = 90846359;
pub const FORMATION_UNION: CardId = 26931058;
pub const ADHESION_TRAP_HOLE: CardId = 62325062;
pub const XY_DRAGON_CANNON: CardId = 2111707; // machine light L6 2200/1900
pub const XYZ_DRAGON_CANNON: CardId = 91998119; // machine light L8 2800/2600
pub const XZ_TANK_CANNON: CardId = 99724761; // machine light L6 2400/2100
pub const YZ_TANK_DRAGON: CardId = 25119460; // machine light L6 2100/2200
pub const PEOPLE_RUNNING_ABOUT: CardId = 12143771; // pyro fire L2 600/600
pub const OPPRESSED_PEOPLE: CardId = 58538870; // aqua water L1 400/2000
pub const UNITED_RESISTANCE: CardId = 85936485; // thunder wind L3 1000/400
pub const CARD_DESTRUCTION: CardId = 72892473;
pub const SUIJIN: CardId = 98434877; // aqua water L7 2500/2400
pub const RAIGEKI: CardId = 12580477;

/// Equip the Union Monster in player 0's zone `z` to the monster at `host`.
fn equip(d: &mut Duel, z: usize, host: CardRef) {
    play(d, m(0, z), |t| t == [host]);
}

/// Where player 0 has this card in their Spell & Trap Zones.
fn st_of(d: &Duel, id: CardId) -> CardRef {
    st(0, d.players[0].spell_traps.iter().position(|f| f.as_ref().is_some_and(|f| f.card == id)).expect("it is there"))
}

/// Player 0 in turn 3 with `host` in zone 0, the Union Monster `union`
/// equipped to it.
fn with_union(host: CardId, union: CardId) -> Duel {
    let mut d = third(&[]);
    atk_pos(&mut d, 0, 0, host);
    atk_pos(&mut d, 0, 1, union);
    equip(&mut d, 1, m(0, 0));
    d
}

// Union Monsters.

#[test]
fn y_dragon_head_equips_once_a_turn_and_comes_back() {
    let mut d = with_union(X_HEAD_CANNON, Y_DRAGON_HEAD);
    assert_eq!((atk(&d, 0, 0), d.def(m(0, 0))), (2200, 1900));
    let at = st_of(&d, Y_DRAGON_HEAD);
    assert!(options_at(&d, at).is_empty(), "once per turn");
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main1);
    play(&mut d, at, any);
    assert!(monsters(&d, 0).contains(&Y_DRAGON_HEAD));
    assert_eq!(atk(&d, 0, 0), 1800);
    let z = zone_of(&d, 0, Y_DRAGON_HEAD);
    assert!(options_at(&d, m(0, z)).is_empty(), "it used its turn");
}

#[test]
fn y_dragon_head_is_destroyed_instead_by_an_effect_or_battle() {
    let mut d = with_union(X_HEAD_CANNON, Y_DRAGON_HEAD);
    d.players[0].hand = vec![DARK_HOLE].into();
    play(&mut d, CardRef::hand(0, 0), any);
    assert_eq!(monster(&d, 0, 0), Some(X_HEAD_CANNON));
    assert!(in_grave(&d, 0, Y_DRAGON_HEAD));

    let mut d = with_union(X_HEAD_CANNON, Y_DRAGON_HEAD);
    atk_pos(&mut d, 1, 0, SUMMONED_SKULL);
    fight(&mut d, 0, 0);
    assert_eq!(monster(&d, 0, 0), Some(X_HEAD_CANNON));
    assert!(in_grave(&d, 0, Y_DRAGON_HEAD));
    assert_eq!(lp(&d), [7700, 8000]);
}

#[test]
fn z_metal_tank_goes_on_either() {
    let mut d = third(&[]);
    atk_pos(&mut d, 0, 0, Z_METAL_TANK);
    atk_pos(&mut d, 0, 1, X_HEAD_CANNON);
    atk_pos(&mut d, 0, 2, Y_DRAGON_HEAD);
    atk_pos(&mut d, 1, 0, X_HEAD_CANNON);
    let mut opts = options_at(&d, m(0, 0));
    opts.sort_by_key(|t| format!("{t:?}"));
    assert_eq!(opts, vec![vec![m(0, 1)], vec![m(0, 2)]]);
}

#[test]
fn an_older_union_saves_its_monster_from_battle_only() {
    let mut d = with_union(DARK_BLADE, PITCH_DARK_DRAGON);
    assert_eq!(atk(&d, 0, 0), 2200);
    // Only 1 Union Monster at a time.
    atk_pos(&mut d, 0, 2, KIRYU);
    assert!(options_at(&d, m(0, 2)).is_empty());
    d.players[0].monsters[2] = None;
    // Piercing: 2200 against 2000 DEF.
    place(&mut d, 1, 0, GIANT_SOLDIER_OF_STONE, Position::FaceUpDefense);
    fight(&mut d, 0, 0);
    assert_eq!(lp(&d), [8000, 7800]);
    to_phase(&mut d, Phase::Main2);
    d.players[0].hand = vec![DARK_HOLE].into();
    play(&mut d, CardRef::hand(0, 0), any);
    assert!(in_grave(&d, 0, DARK_BLADE));
}

#[test]
fn kiryu_is_tributed_for_a_direct_attack() {
    let mut d = with_union(DARK_BLADE, KIRYU);
    assert_eq!(atk(&d, 0, 0), 2700);
    atk_pos(&mut d, 1, 0, SUMMONED_SKULL);
    let at = st_of(&d, KIRYU);
    play(&mut d, at, any);
    assert!(in_grave(&d, 0, KIRYU));
    direct(&mut d, 0);
    assert_eq!(lp(&d), [8000, 6200]);
}

#[test]
fn a_union_with_two_uses_asks_which() {
    let mut d = with_union(DARK_BLADE, KIRYU);
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main1);
    let at = st_of(&d, KIRYU);
    start(&mut d, at, any);
    let (_, options) = d.declare_options().expect("unequip it, or Tribute it");
    assert_eq!(options.len(), 2, "{options:?}");
    d.apply(Action::Declare { index: 0 }).unwrap();
    run(&mut d);
    assert!(monsters(&d, 0).contains(&KIRYU));
}

#[test]
fn decayed_commander_and_zombie_tiger() {
    let mut d = duel(&[DECAYED_COMMANDER, ZOMBIE_TIGER]);
    summon(&mut d, vec![]);
    run(&mut d);
    assert!(monsters(&d, 0).contains(&ZOMBIE_TIGER));

    let mut d = with_union(DECAYED_COMMANDER, ZOMBIE_TIGER);
    d.players[1].hand = vec![POT_OF_GREED, POT_OF_GREED].into();
    atk_pos(&mut d, 1, 0, SILVER_FANG);
    fight(&mut d, 0, 0);
    assert!(in_grave(&d, 1, SILVER_FANG));
    assert_eq!(d.players[1].hand.len(), 1);
}

#[test]
fn giant_orc_kneels_and_second_goblin_lifts_it() {
    let mut d = with_union(GIANT_ORC, SECOND_GOBLIN);
    direct(&mut d, 0);
    to_phase(&mut d, Phase::Main2);
    assert_eq!(d.players[0].monsters[0].as_ref().unwrap().position, Position::FaceUpDefense);
    let at = st_of(&d, SECOND_GOBLIN);
    play(&mut d, at, any);
    assert_eq!(d.players[0].monsters[0].as_ref().unwrap().position, Position::FaceUpAttack);
    assert!(options_at(&d, at).is_empty(), "once per turn");
}

#[test]
fn des_dendle_grows_a_token() {
    let mut d = with_union(VAMPIRIC_ORCHIS, DES_DENDLE);
    atk_pos(&mut d, 1, 0, SILVER_FANG);
    fight(&mut d, 0, 0);
    assert!(monsters(&d, 0).contains(&WICKED_PLANT_TOKEN));
}

#[test]
fn burning_and_freezing_beast_break_spells_and_traps() {
    for (host, union, hit) in [(FREEZING_BEAST, BURNING_BEAST, 0), (BURNING_BEAST, FREEZING_BEAST, 1)] {
        let mut d = with_union(host, union);
        up(&mut d, 1, 0, BANNER_OF_COURAGE);
        set_trap(&mut d, 1, 1, POT_OF_GREED);
        attack(&mut d, 0, AttackTarget::Direct);
        pass_windows(&mut d);
        if let PromptKind::ChooseTargets { source } = d.prompt().kind {
            play(&mut d, source, |t| t == [st(1, hit)]);
        }
        assert!(d.players[1].spell_traps[hit].is_none());
        assert!(d.players[1].spell_traps[1 - hit].is_some());
    }
}

#[test]
fn union_rider_carries_one_without_its_bonus() {
    let mut d = duel(&[]);
    atk_pos(&mut d, 0, 0, UNION_RIDER);
    atk_pos(&mut d, 1, 0, Y_DRAGON_HEAD);
    atk_pos(&mut d, 1, 1, Z_METAL_TANK);
    atk_pos(&mut d, 1, 2, BATTLE_OX);
    assert_eq!(options_at(&d, m(0, 0)).len(), 2);
    play(&mut d, m(0, 0), |t| t == [m(1, 0)]);
    let at = st_of(&d, Y_DRAGON_HEAD);
    assert_eq!(atk(&d, 0, 0), 1000);
    assert!(options_at(&d, m(0, 0)).is_empty(), "up to 1");
    assert!(options_at(&d, at).is_empty(), "it can't unequip itself");
    d.players[0].hand = vec![DARK_HOLE].into();
    play(&mut d, CardRef::hand(0, 0), any);
    assert!(in_grave(&d, 0, UNION_RIDER) && in_grave(&d, 1, Y_DRAGON_HEAD));
}

#[test]
fn frontline_base_and_formation_union() {
    let mut d = duel(&[Y_DRAGON_HEAD]);
    up(&mut d, 0, 0, FRONTLINE_BASE);
    play(&mut d, st(0, 0), any);
    let z = zone_of(&d, 0, Y_DRAGON_HEAD);
    assert!(options_at(&d, st(0, 0)).is_empty(), "once per turn");
    set_trap(&mut d, 0, 1, FORMATION_UNION);
    assert!(options_at(&d, st(0, 1)).is_empty(), "no \"X-Head Cannon\"");
    atk_pos(&mut d, 0, 0, X_HEAD_CANNON);
    assert_eq!(options_at(&d, st(0, 1)), vec![vec![m(0, z)]], "the Union Monster is the target");
    play(&mut d, st(0, 1), any);
    assert_eq!(atk(&d, 0, 0), 2200);
    let at = st_of(&d, Y_DRAGON_HEAD);
    set_trap(&mut d, 0, 1, FORMATION_UNION);
    assert_eq!(options_at(&d, st(0, 1)), vec![vec![at]]);
    play(&mut d, st(0, 1), any);
    assert!(monsters(&d, 0).contains(&Y_DRAGON_HEAD));
}

#[test]
fn combination_attack_frees_the_union_and_attacks_again() {
    let mut d = with_union(X_HEAD_CANNON, Y_DRAGON_HEAD);
    d.players[0].hand = vec![COMBINATION_ATTACK].into();
    to_phase(&mut d, Phase::Battle);
    assert!(options_at(&d, CardRef::hand(0, 0)).is_empty(), "it hasn't attacked");
    direct(&mut d, 0);
    play(&mut d, CardRef::hand(0, 0), any);
    let z = zone_of(&d, 0, Y_DRAGON_HEAD);
    direct(&mut d, 0);
    direct(&mut d, z);
    assert_eq!(lp(&d), [8000, 8000 - 2200 - 1800 - 1500]);
}

// Other monsters.

#[test]
fn dd_crazy_beast_banishes_what_it_beats() {
    let mut d = third(&[]);
    atk_pos(&mut d, 0, 0, D_D_CRAZY_BEAST);
    atk_pos(&mut d, 1, 0, SILVER_FANG);
    fight(&mut d, 0, 0);
    assert_eq!(d.players[1].banished.to_vec(), vec![SILVER_FANG]);
    // Both destroyed: both go to the GY.
    let mut d = third(&[]);
    atk_pos(&mut d, 0, 0, D_D_CRAZY_BEAST);
    atk_pos(&mut d, 1, 0, CELTIC_GUARDIAN);
    fight(&mut d, 0, 0);
    assert!(in_grave(&d, 1, CELTIC_GUARDIAN) && in_grave(&d, 0, D_D_CRAZY_BEAST));
}

#[test]
fn spell_canceller_stops_spells() {
    let mut d = duel(&[POT_OF_GREED]);
    up(&mut d, 0, 0, CARD_SHUFFLE);
    atk_pos(&mut d, 1, 0, SPELL_CANCELLER);
    assert!(options_at(&d, CardRef::hand(0, 0)).is_empty());
    assert!(options_at(&d, st(0, 0)).is_empty());
}

#[test]
fn neko_mane_king_ends_their_turn() {
    let mut d = theirs(&[], &[RAIGEKI, SILVER_FANG]);
    atk_pos(&mut d, 0, 0, NEKO_MANE_KING);
    start(&mut d, CardRef::hand(1, 0), any);
    run(&mut d);
    assert_eq!((d.turn_player, d.phase), (1, Phase::End));
    // By battle: nothing.
    let mut d = theirs(&[], &[]);
    atk_pos(&mut d, 0, 0, NEKO_MANE_KING);
    atk_pos(&mut d, 1, 0, SILVER_FANG);
    fight(&mut d, 0, 0);
    assert!(in_grave(&d, 0, NEKO_MANE_KING));
    assert_eq!(d.phase, Phase::Battle);
}

#[test]
fn helping_robo_for_combat_draws_and_puts_one_back() {
    let mut d = third(&[POT_OF_GREED]);
    d.players[0].deck = vec![SILVER_FANG, SILVER_FANG].into();
    atk_pos(&mut d, 0, 0, HELPING_ROBO_FOR_COMBAT);
    atk_pos(&mut d, 1, 0, SILVER_FANG);
    fight(&mut d, 0, 0);
    assert_eq!(d.players[0].hand.to_vec(), vec![SILVER_FANG]);
    assert_eq!(d.players[0].deck.first(), Some(&POT_OF_GREED));
}

#[test]
fn dimension_jar_banishes_from_both_graveyards() {
    let mut d = duel(&[]);
    d.players[0].graveyard = vec![SILVER_FANG].into();
    d.players[1].graveyard = vec![SILVER_FANG, POT_OF_GREED, BATTLE_OX, BATTLE_OX, BATTLE_OX].into();
    place(&mut d, 0, 0, DIMENSION_JAR, Position::FaceDownDefense);
    flip(&mut d, 0);
    assert_eq!((d.players[0].banished.len(), d.players[1].banished.len()), (1, 3));
    assert!(in_grave(&d, 1, POT_OF_GREED));
}

#[test]
fn great_phantom_thief_takes_every_copy() {
    let mut d = third(&[]);
    atk_pos(&mut d, 0, 0, GREAT_PHANTOM_THIEF);
    d.players[1].hand = vec![RAIGEKI, POT_OF_GREED, RAIGEKI].into();
    attack(&mut d, 0, AttackTarget::Direct);
    pass_windows(&mut d);
    start(&mut d, m(0, 0), any);
    name(&mut d, RAIGEKI);
    run(&mut d);
    assert_eq!(d.players[1].hand.to_vec(), vec![POT_OF_GREED]);
}

#[test]
fn roulette_barrel_chooses_between_its_two_rolls() {
    let mut d = duel(&[]);
    atk_pos(&mut d, 0, 0, ROULETTE_BARREL);
    for (z, id) in [SINISTER_SERPENT, MAN_EATER_BUG, SILVER_FANG, BATTLE_OX, ANCIENT_TOOL].into_iter().enumerate() {
        atk_pos(&mut d, 1, z, id);
    }
    atk_pos(&mut d, 0, 1, SUMMONED_SKULL);
    start(&mut d, m(0, 0), any);
    while matches!(d.prompt().kind, PromptKind::Window { .. }) {
        d.apply(Action::Pass).unwrap();
    }
    let (_, options) = d.declare_options().expect("the results");
    let level: usize = options[0].parse().unwrap();
    d.apply(Action::Declare { index: 0 }).unwrap();
    let hit = d.pick_options();
    assert!(!hit.is_empty() && hit.iter().all(|&r| usize::from(d.level_of(r)) == level));
    run(&mut d);
    assert_eq!(monsters(&d, 0).len() + monsters(&d, 1).len(), 6);
    assert!(options_at(&d, m(0, 0)).is_empty());
}

#[test]
fn paladin_of_white_dragon() {
    let mut d = third(&[WHITE_DRAGON_RITUAL, PALADIN_OF_WHITE_DRAGON, BATTLE_OX]);
    play(&mut d, CardRef::hand(0, 0), any);
    let z = zone_of(&d, 0, PALADIN_OF_WHITE_DRAGON);
    place(&mut d, 1, 0, MAN_EATER_BUG, Position::FaceDownDefense);
    fight(&mut d, z, 0);
    assert!(in_grave(&d, 1, MAN_EATER_BUG));
    assert_eq!(monster(&d, 0, z), Some(PALADIN_OF_WHITE_DRAGON), "destroyed face-down: no FLIP effect");

    let mut d = third(&[BLUE_EYES_WHITE_DRAGON]);
    atk_pos(&mut d, 0, 0, PALADIN_OF_WHITE_DRAGON);
    play(&mut d, m(0, 0), any);
    assert_eq!(monsters(&d, 0), vec![BLUE_EYES_WHITE_DRAGON]);
    atk_pos(&mut d, 0, 4, SILVER_FANG);
    to_phase(&mut d, Phase::Battle);
    let attackers: Vec<usize> = d.legal_actions().iter().filter_map(|a| if let Action::Attack { attacker, .. } = a { Some(*attacker) } else { None }).collect();
    assert_eq!(attackers, vec![4]);
}

// Spells.

#[test]
fn demotion_stacks_down_to_level_1() {
    let mut d = duel(&[DEMOTION, DEMOTION]);
    atk_pos(&mut d, 1, 0, SILVER_FANG);
    play(&mut d, CardRef::hand(0, 0), any);
    assert_eq!(d.level_of(m(1, 0)), 1);
    play(&mut d, CardRef::hand(0, 0), any);
    assert_eq!(d.level_of(m(1, 0)), 1);
}

#[test]
fn kaiser_colosseum_holds_the_opponent_to_its_players_count() {
    let mut d = theirs(&[], &[SILVER_FANG, MONSTER_REBORN]);
    d.players[1].graveyard = vec![BATTLE_OX].into();
    up(&mut d, 0, 0, KAISER_COLOSSEUM);
    let can = |d: &Duel| {
        let a = d.legal_actions();
        (a.iter().any(|a| matches!(a, Action::NormalSummon { .. })), a.iter().any(|a| matches!(a, Action::SetMonster { .. })), !options_at(d, CardRef::hand(1, 1)).is_empty())
    };
    assert_eq!(can(&d), (true, true, true), "its controller has no monster");
    atk_pos(&mut d, 0, 0, SILVER_FANG);
    assert_eq!(can(&d), (true, true, true));
    atk_pos(&mut d, 1, 0, SILVER_FANG);
    assert_eq!(can(&d), (false, false, false));
    // Those there stay, and can be Flip Summoned.
    place(&mut d, 1, 1, CELTIC_GUARDIAN, Position::FaceDownDefense);
    assert!(d.legal_actions().contains(&Action::FlipSummon { zone: 1 }));
}

#[test]
fn autonomous_action_unit_takes_from_their_graveyard() {
    let mut d = duel(&[AUTONOMOUS_ACTION_UNIT, MYSTICAL_SPACE_TYPHOON]);
    d.players[1].graveyard = vec![SUMMONED_SKULL].into();
    play(&mut d, CardRef::hand(0, 0), any);
    assert_eq!(lp(&d), [6500, 8000]);
    assert_eq!(monsters(&d, 0), vec![SUMMONED_SKULL]);
    play(&mut d, CardRef::hand(0, 0), any);
    assert!(in_grave(&d, 1, SUMMONED_SKULL));
}

#[test]
fn poison_of_the_old_man_is_chosen_as_it_is_activated() {
    for (index, end) in [(0, [9200, 8000]), (1, [8000, 7200])] {
        let mut d = duel(&[POISON_OF_THE_OLD_MAN]);
        start(&mut d, CardRef::hand(0, 0), any);
        assert!(d.declare_options().is_some(), "{:?}", d.prompt());
        d.apply(Action::Declare { index }).unwrap();
        run(&mut d);
        assert_eq!(lp(&d), end);
    }
}

#[test]
fn ante_compares_levels() {
    let mut d = duel(&[ANTE]);
    d.players[1].hand = vec![POT_OF_GREED].into();
    assert!(options_at(&d, CardRef::hand(0, 0)).is_empty(), "no other card");
    d.players[0].hand = vec![ANTE, SILVER_FANG].into();
    play(&mut d, CardRef::hand(0, 0), any);
    assert_eq!(lp(&d), [8000, 7000]);
    assert!(in_grave(&d, 1, POT_OF_GREED));
    assert_eq!(d.players[0].hand.to_vec(), vec![SILVER_FANG]);
}

#[test]
fn dark_core_banishes_a_face_up_monster() {
    let mut d = duel(&[DARK_CORE, SILVER_FANG]);
    atk_pos(&mut d, 1, 0, SUMMONED_SKULL);
    place(&mut d, 1, 1, SUMMONED_SKULL, Position::FaceDownDefense);
    play(&mut d, CardRef::hand(0, 0), any);
    assert_eq!(d.players[1].banished.to_vec(), vec![SUMMONED_SKULL]);
    assert!(monster(&d, 1, 1).is_some());
}

#[test]
fn raregold_armor_draws_every_attack() {
    let mut d = duel(&[RAREGOLD_ARMOR]);
    atk_pos(&mut d, 0, 0, SILVER_FANG);
    atk_pos(&mut d, 0, 1, BATTLE_OX);
    play(&mut d, CardRef::hand(0, 0), |t| t == [m(0, 1)]);
    atk_pos(&mut d, 1, 0, SUMMONED_SKULL);
    next_turn(&mut d, Phase::Battle);
    let targets: Vec<AttackTarget> = d.legal_actions().iter().filter_map(|a| if let Action::Attack { target, .. } = a { Some(*target) } else { None }).collect();
    assert_eq!(targets, vec![AttackTarget::Monster(1)]);
}

#[test]
fn metalsilver_armor_draws_every_target() {
    let mut d = theirs(&[], &[AXE_OF_DESPAIR, MONSTER_REBORN, DARK_HOLE]);
    atk_pos(&mut d, 0, 0, SILVER_FANG);
    atk_pos(&mut d, 1, 0, SILVER_FANG);
    d.players[1].graveyard = vec![BATTLE_OX].into();
    up(&mut d, 0, 0, METALSILVER_ARMOR);
    d.attach_equip(st(0, 0), m(0, 0)).unwrap();
    assert_eq!(options_at(&d, CardRef::hand(1, 0)), vec![vec![m(0, 0)]]);
    assert!(options_at(&d, CardRef::hand(1, 1)).is_empty());
    assert!(!options_at(&d, CardRef::hand(1, 2)).is_empty(), "it doesn't target");
}

#[test]
fn kishido_spirit_wins_ties() {
    let mut d = third(&[]);
    up(&mut d, 0, 0, KISHIDO_SPIRIT);
    atk_pos(&mut d, 0, 0, SILVER_FANG);
    atk_pos(&mut d, 1, 0, SILVER_FANG);
    fight(&mut d, 0, 0);
    assert_eq!((monster(&d, 0, 0), monster(&d, 1, 0)), (Some(SILVER_FANG), None));
}

#[test]
fn tribute_doll_summons_a_level_7_that_cannot_attack() {
    let mut d = third(&[TRIBUTE_DOLL, MYSTICAL_KNIGHT_OF_JACKAL]);
    assert!(options_at(&d, CardRef::hand(0, 0)).is_empty());
    atk_pos(&mut d, 0, 0, SILVER_FANG);
    play(&mut d, CardRef::hand(0, 0), any);
    assert_eq!(monsters(&d, 0), vec![MYSTICAL_KNIGHT_OF_JACKAL]);
    to_phase(&mut d, Phase::Battle);
    assert!(!d.legal_actions().iter().any(|a| matches!(a, Action::Attack { .. })));
}

#[test]
fn wave_motion_cannon_counts_its_standby_phases() {
    let mut d = duel(&[WAVE_MOTION_CANNON]);
    play(&mut d, CardRef::hand(0, 0), any);
    let at = st_of(&d, WAVE_MOTION_CANNON);
    assert!(options_at(&d, at).is_empty());
    for _ in 0..4 {
        next_turn(&mut d, Phase::Main1);
    }
    play(&mut d, at, any);
    assert_eq!(lp(&d), [8000, 6000]);
    assert!(in_grave(&d, 0, WAVE_MOTION_CANNON));
}

// Traps.

#[test]
fn huge_revolution_clears_their_hand_and_field() {
    let mut d = duel(&[]);
    set_trap(&mut d, 0, 0, HUGE_REVOLUTION);
    atk_pos(&mut d, 0, 0, PEOPLE_RUNNING_ABOUT);
    atk_pos(&mut d, 0, 1, OPPRESSED_PEOPLE);
    d.players[1].hand = vec![POT_OF_GREED].into();
    atk_pos(&mut d, 1, 0, SUMMONED_SKULL);
    set_trap(&mut d, 1, 0, TRAP_HOLE);
    assert!(options_at(&d, st(0, 0)).is_empty());
    atk_pos(&mut d, 0, 2, UNITED_RESISTANCE);
    play(&mut d, st(0, 0), any);
    assert_eq!(d.players[1].graveyard.len(), 3);
    assert_eq!(monsters(&d, 0).len(), 3);
}

#[test]
fn thunder_of_ruler_takes_their_battle_phase() {
    let mut d = duel(&[]);
    set_trap(&mut d, 0, 0, THUNDER_OF_RULER);
    atk_pos(&mut d, 1, 0, SUMMONED_SKULL);
    d.apply(Action::NextPhase).unwrap();
    d.apply(Action::EndTurn).unwrap();
    while options_at(&d, st(0, 0)).is_empty() {
        assert!(d.phase != Phase::Main1, "in the Standby Phase");
        let a = if matches!(d.prompt().kind, PromptKind::Window { .. }) { Action::Pass } else { Action::NextPhase };
        d.apply(a).unwrap();
    }
    play(&mut d, st(0, 0), any);
    while d.phase != Phase::Main1 {
        d.apply(Action::NextPhase).unwrap();
    }
    d.apply(Action::NextPhase).unwrap();
    assert_ne!(d.phase, Phase::Battle);
}

#[test]
fn spell_shield_type_8_costs_a_spell_unless_one_monster_is_targeted() {
    // Axe of Despair targets exactly 1 monster: no Spell needed.
    let mut d = theirs(&[], &[AXE_OF_DESPAIR]);
    set_trap(&mut d, 0, 0, SPELL_SHIELD_TYPE_8);
    atk_pos(&mut d, 1, 0, SILVER_FANG);
    start(&mut d, CardRef::hand(1, 0), any);
    assert!(respond(&mut d, st(0, 0), |t| t.is_empty()));
    pass_windows(&mut d);
    assert_eq!(atk(&d, 1, 0), 1200);
    // Pot of Greed: with a Spell only.
    for hand in [vec![], vec![DARK_HOLE]] {
        let mut d = theirs(&hand, &[POT_OF_GREED]);
        set_trap(&mut d, 0, 0, SPELL_SHIELD_TYPE_8);
        start(&mut d, CardRef::hand(1, 0), any);
        assert_eq!(respond(&mut d, st(0, 0), any), !hand.is_empty());
        run(&mut d);
        assert_eq!(d.players[1].hand.len(), if hand.is_empty() { 2 } else { 0 });
        assert!(d.players[0].hand.is_empty());
    }
}

#[test]
fn meteorain_pierces_for_the_turn() {
    let mut d = third(&[]);
    set_trap(&mut d, 0, 0, METEORAIN);
    play(&mut d, st(0, 0), any);
    atk_pos(&mut d, 0, 0, SUMMONED_SKULL);
    place(&mut d, 1, 0, GIANT_SOLDIER_OF_STONE, Position::FaceUpDefense);
    fight(&mut d, 0, 0);
    assert_eq!(lp(&d), [8000, 7500]);
}

#[test]
fn pineapple_blast_evens_the_field() {
    let mut d = duel(&[SILVER_FANG]);
    set_trap(&mut d, 0, 0, PINEAPPLE_BLAST);
    for z in 0..3 {
        atk_pos(&mut d, 1, z, BATTLE_OX);
    }
    summon(&mut d, vec![]);
    assert!(respond(&mut d, st(0, 0), any));
    while matches!(d.prompt().kind, PromptKind::Window { .. }) {
        d.apply(Action::Pass).unwrap();
    }
    assert_eq!(d.prompt().player, 1, "the opponent chooses");
    run(&mut d);
    assert_eq!(monsters(&d, 1).len(), 1);
}

#[test]
fn secret_barrel_counts_hand_and_field() {
    let mut d = duel(&[]);
    set_trap(&mut d, 0, 0, SECRET_BARREL);
    d.players[1].hand = vec![POT_OF_GREED, POT_OF_GREED].into();
    atk_pos(&mut d, 1, 0, SILVER_FANG);
    play(&mut d, st(0, 0), any);
    assert_eq!(lp(&d), [8000, 7400]);
}

#[test]
fn physical_double_copies_the_monster_till_the_end_phase() {
    let mut d = duel(&[]);
    set_trap(&mut d, 0, 0, PHYSICAL_DOUBLE);
    atk_pos(&mut d, 1, 0, SUMMONED_SKULL);
    assert!(options_at(&d, st(0, 0)).is_empty(), "the opponent's turn only");
    next_turn(&mut d, Phase::Main1);
    d.players[1].hand = vec![POT_OF_GREED].into();
    start(&mut d, CardRef::hand(1, 0), any);
    assert!(respond(&mut d, st(0, 0), any));
    run(&mut d);
    let z = zone_of(&d, 0, MIRAGE_TOKEN);
    let at = m(0, z);
    assert_eq!((d.atk(at), d.def(at), d.level_of(at)), (2500, 1200, 6));
    assert!(d.races_of(at).iter().any(|r| r.eq_ignore_ascii_case("fiend")));
    next_turn(&mut d, Phase::Main1);
    assert!(monsters(&d, 0).is_empty());
}

#[test]
fn rivalry_of_warlords_keeps_one_type_each() {
    let mut d = duel(&[BATTLE_OX, SILVER_FANG]);
    set_trap(&mut d, 0, 0, RIVALRY_OF_WARLORDS);
    atk_pos(&mut d, 0, 0, SILVER_FANG);
    atk_pos(&mut d, 0, 1, SUMMONED_SKULL);
    place(&mut d, 0, 4, CELTIC_GUARDIAN, Position::FaceDownDefense);
    start(&mut d, st(0, 0), any);
    while matches!(d.prompt().kind, PromptKind::Window { .. }) {
        d.apply(Action::Pass).unwrap();
    }
    assert_eq!((d.prompt().player, d.pick_options()), (0, vec![m(0, 0), m(0, 1)]));
    d.apply(Action::Pick { card: m(0, 0) }).unwrap();
    run(&mut d);
    assert_eq!(monsters(&d, 0), vec![SILVER_FANG, CELTIC_GUARDIAN]);
    assert!(in_grave(&d, 0, SUMMONED_SKULL));
    let acts = d.legal_actions();
    assert!(!acts.contains(&Action::NormalSummon { hand_idx: 0, tributes: vec![] }), "a Beast-Warrior");
    assert!(acts.contains(&Action::SetMonster { hand_idx: 0, tributes: vec![] }));
    assert!(acts.contains(&Action::NormalSummon { hand_idx: 1, tributes: vec![] }));
    assert!(!acts.contains(&Action::FlipSummon { zone: 4 }), "a Warrior");
}

#[test]
fn adhesion_trap_hole_halves_the_original_atk() {
    let mut d = theirs(&[], &[BATTLE_OX, AXE_OF_DESPAIR]);
    set_trap(&mut d, 0, 0, ADHESION_TRAP_HOLE);
    summon(&mut d, vec![]);
    assert!(respond(&mut d, st(0, 0), any));
    run(&mut d);
    let z = zone_of(&d, 1, BATTLE_OX);
    assert_eq!(atk(&d, 1, z), 850);
    play(&mut d, CardRef::hand(1, 0), any);
    assert_eq!(atk(&d, 1, z), 1850);
}

// Fusion Monsters.

#[test]
fn the_cannons_are_summoned_by_banishing_their_parts() {
    let mut d = duel(&[SILVER_FANG]);
    d.players[0].extra = vec![XY_DRAGON_CANNON, XYZ_DRAGON_CANNON, XZ_TANK_CANNON, YZ_TANK_DRAGON].into();
    atk_pos(&mut d, 0, 0, X_HEAD_CANNON);
    atk_pos(&mut d, 0, 1, Y_DRAGON_HEAD);
    let ways = |d: &Duel| (0..d.players[0].extra.len()).map(|i| options_at(d, CardRef::extra(0, i)).len()).collect::<Vec<_>>();
    assert_eq!(ways(&d), vec![1, 0, 0, 0]);
    atk_pos(&mut d, 0, 2, Z_METAL_TANK);
    assert_eq!(ways(&d), vec![1, 1, 1, 1]);
    play(&mut d, CardRef::extra(0, 1), any);
    assert_eq!(monsters(&d, 0), vec![XYZ_DRAGON_CANNON]);
    assert_eq!(d.players[0].banished.len(), 3);
    let z = zone_of(&d, 0, XYZ_DRAGON_CANNON);
    set_trap(&mut d, 1, 0, TRAP_HOLE);
    play(&mut d, m(0, z), any);
    assert!(in_grave(&d, 1, TRAP_HOLE) && in_grave(&d, 0, SILVER_FANG));
}

#[test]
fn the_cannons_never_come_from_the_graveyard_or_metamorphosis() {
    let mut d = duel(&[MONSTER_REBORN, METAMORPHOSIS]);
    d.players[0].graveyard = vec![XY_DRAGON_CANNON].into();
    d.players[0].extra = vec![XY_DRAGON_CANNON].into();
    atk_pos(&mut d, 0, 0, SUMMONED_SKULL);
    assert!(options_at(&d, CardRef::hand(0, 0)).is_empty());
    assert!(options_at(&d, CardRef::hand(0, 1)).is_empty());
}

#[test]
fn each_cannon_has_its_own_targets() {
    for (card, targets) in [
        (XY_DRAGON_CANNON, vec![st(1, 0)]),
        (XZ_TANK_CANNON, vec![st(1, 1)]),
        (YZ_TANK_DRAGON, vec![m(1, 1)]),
        (XYZ_DRAGON_CANNON, vec![m(1, 0), m(1, 1), st(1, 0), st(1, 1)]),
    ] {
        let mut d = duel(&[SILVER_FANG]);
        atk_pos(&mut d, 0, 0, card);
        atk_pos(&mut d, 1, 0, SILVER_FANG);
        place(&mut d, 1, 1, SILVER_FANG, Position::FaceDownDefense);
        up(&mut d, 1, 0, BANNER_OF_COURAGE);
        set_trap(&mut d, 1, 1, TRAP_HOLE);
        let mut hit: Vec<CardRef> = options_at(&d, m(0, 0)).iter().filter_map(|t| t.last().copied()).collect();
        hit.sort_by_key(|r| format!("{r:?}"));
        let mut want = targets;
        want.sort_by_key(|r| format!("{r:?}"));
        assert_eq!(hit, want, "{card}");
    }
}
