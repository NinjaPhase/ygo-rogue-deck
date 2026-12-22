//! The Sanctuary in the Sky (OCG, 2003-11-20), The Valuable Book 6, and the
//! new cards of Yugi's and Joey's second Structure Decks. New here: damage
//! doubled or none by a filter (Stone Statue of the Aztecs, The Sanctuary in
//! the Sky), The Unhappy Girl's hold, Amplifier, Weapon Change, equips from
//! the GY (The Kick Man), monsters only their own procedure summons
//! (Archlord Zerato).
use crate::ygoscript_the_new_ruler::*;
use duel_core::action::AttackTarget;
use duel_core::*;

const THE_AGENT_OF_JUDGMENT_SATURN: CardId = 91345518; // fairy light l6 2400/0
const THE_AGENT_OF_WISDOM_MERCURY: CardId = 38730226; // fairy light l4 0/1700
const THE_AGENT_OF_CREATION_VENUS: CardId = 64734921; // fairy light l3 1600/0
const THE_AGENT_OF_FORCE_MARS: CardId = 91123920; // fairy light l3 0/0
const THE_UNHAPPY_GIRL: CardId = 27618634; // spellcaster light l2 400/300
const SOUL_ABSORBING_BONE_TOWER: CardId = 63012333; // zombie dark l3 400/1500
const THE_KICK_MAN: CardId = 90407382; // zombie dark l3 1300/300
const VAMPIRE_LADY: CardId = 26495087; // zombie dark l4 1550/1550
const STONE_STATUE_OF_THE_AZTECS: CardId = 31812496; // rock earth l4 300/2000
const ROCKET_JUMPER: CardId = 53890795; // rock earth l3 1000/800
const AVATAR_OF_THE_POT: CardId = 99284890; // rock earth l3 1200/1300
const LEGENDARY_JUJITSU_MASTER: CardId = 25773409; // rock earth l3 1300/1800
const GEAR_GOLEM_THE_MOVING_FORTRESS: CardId = 30190809; // machine earth l4 800/2200
const KA_2_DES_SCISSORS: CardId = 52768103; // machine dark l4 1000/1000
const NEEDLE_BURROWER: CardId = 98162242; // machine dark l5 1700/1700
const SONIC_JAMMER: CardId = 84550200; // machine wind l2 350/650
const BLOWBACK_DRAGON: CardId = 25551951; // machine dark l6 2300/1200
const ZABORG_THE_THUNDER_MONARCH: CardId = 51945556; // thunder light l5 2400/1000
const ATOMIC_FIREFLY: CardId = 87340664; // insect light l1 100/200
const MERMAID_KNIGHT: CardId = 24435369; // aqua water l4 1500/700
const PIRANHA_ARMY: CardId = 50823978; // fish water l2 800/200
const TWO_THOUSAND_NEEDLES: CardId = 83228073; // beast earth l5 2000/1800
const DISC_FIGHTER: CardId = 19612721; // warrior earth l4 1000/1000
const ARCANE_ARCHER_OF_THE_FOREST: CardId = 55001420; // warrior earth l3 900/1400
const LADY_NINJA_YAE: CardId = 82005435; // warrior wind l3 1100/200
const GOBLIN_KING: CardId = 18590133; // fiend dark l1 0/0
const SOLAR_FLARE_DRAGON: CardId = 45985838; // pyro fire l4 1500/1000
const WHITE_MAGICIAN_PIKERU: CardId = 81383947; // spellcaster light l2 1200/0
const ARCHLORD_ZERATO: CardId = 18378582; // fairy light l8 2800/2300
const MAZERA_DEVILLE: CardId = 6133894; // fiend dark l8 2800/2300
const OPTI_CAMOUFLAGE_ARMOR: CardId = 44762290;
const MYSTIK_WOK: CardId = 80161395;
const ENEMY_CONTROLLER: CardId = 98045062;
const BURST_STREAM_OF_DESTRUCTION: CardId = 17655904;
const MONSTER_GATE: CardId = 43040603;
const AMPLIFIER: CardId = 303660;
const WEAPON_CHANGE: CardId = 10035717;
const THE_SANCTUARY_IN_THE_SKY: CardId = 56433456;
const EARTHQUAKE: CardId = 82828051;
const TALISMAN_OF_TRAP_SEALING: CardId = 19312169;
const GOBLIN_THIEF: CardId = 45311864;
const BACKFIRE: CardId = 82705573;
const MICRO_RAY: CardId = 18190572;
const LIGHT_OF_JUDGMENT: CardId = 44595286;
const TALISMAN_OF_SPELL_SEALING: CardId = 71983925;
const WALL_OF_REVEALING_LIGHT: CardId = 17078030;
const SOLAR_RAY: CardId = 44472639;
const NINJITSU_ART_OF_TRANSFORMATION: CardId = 70861343;
const BECKONING_LIGHT: CardId = 16255442;
const DRAINING_SHIELD: CardId = 43250041;
const ARMOR_BREAK: CardId = 79649195;
const MAXIMUM_SIX: CardId = 30707994; // warrior earth l6 1900/1600
const DANGEROUS_MACHINE_TYPE_6: CardId = 76895648;
const SIXTH_SENSE: CardId = 3280747;
const FOOLISH_BURIAL: CardId = 81439173;
const MAGICAL_DIMENSION: CardId = 28553439;
const WARRIOR_OF_ZERA: CardId = 66073051; // warrior earth l4 1600/1600
const PANDEMONIUM: CardId = 94585852;
const JINZO: CardId = 77585513; // machine dark l6 2400/1500
const MYSTICAL_SHINE_BALL: CardId = 39552864; // fairy light l2 500/500
const SEALMASTER_MEISEI: CardId = 2468169; // spellcaster dark l3 1100/900
const MAGIC_JAMMER: CardId = 77414722;
const DARK_MAGICIAN: CardId = 36996508; // spellcaster dark l7 2500/2100

fn def_pos(d: &mut Duel, p: PlayerId, z: usize, id: CardId) {
    place(d, p, z, id, Position::FaceUpDefense);
}

fn def(d: &Duel, p: PlayerId, z: usize) -> i32 {
    d.def(m(p, z))
}

#[test]
fn the_agent_of_judgment_saturn_burns_for_the_lead() {
    let mut d = third(&[]);
    atk_pos(&mut d, 0, 0, THE_AGENT_OF_JUDGMENT_SATURN);
    field_spell(&mut d, 0, THE_SANCTUARY_IN_THE_SKY);
    assert!(options_at(&d, m(0, 0)).is_empty(), "no lead");
    d.players[1].lp = 5500;
    play(&mut d, m(0, 0), any);
    assert_eq!(lp(&d), [8000, 3000]);
    d.apply(Action::NextPhase).unwrap();
    assert_ne!(d.phase, Phase::Battle);
}

#[test]
fn the_agent_of_wisdom_mercury_draws_after_an_empty_hand() {
    let mut d = theirs(&[], &[]);
    atk_pos(&mut d, 0, 0, THE_AGENT_OF_WISDOM_MERCURY);
    next_turn(&mut d, Phase::Main1);
    assert_eq!(d.players[0].hand.len(), 2);
    let mut d = theirs(&[SILVER_FANG], &[]);
    atk_pos(&mut d, 0, 0, THE_AGENT_OF_WISDOM_MERCURY);
    next_turn(&mut d, Phase::Main1);
    assert_eq!(d.players[0].hand.len(), 2);
}

#[test]
fn the_agent_of_creation_venus_and_mars() {
    let mut d = duel(&[MYSTICAL_SHINE_BALL]);
    atk_pos(&mut d, 0, 0, THE_AGENT_OF_CREATION_VENUS);
    play(&mut d, m(0, 0), any);
    assert!(monsters(&d, 0).contains(&MYSTICAL_SHINE_BALL));
    assert_eq!(lp(&d), [7500, 8000]);
    let mut d = duel(&[]);
    atk_pos(&mut d, 0, 0, THE_AGENT_OF_FORCE_MARS);
    d.players[1].lp = 7000;
    assert_eq!(atk(&d, 0, 0), 0);
    field_spell(&mut d, 0, THE_SANCTUARY_IN_THE_SKY);
    assert_eq!((atk(&d, 0, 0), def(&d, 0, 0)), (1000, 1000));
    d.players[1].lp = 9000;
    assert_eq!(atk(&d, 0, 0), 0);
}

#[test]
fn the_unhappy_girl_holds_what_battled_her() {
    let mut d = theirs(&[], &[]);
    atk_pos(&mut d, 0, 0, THE_UNHAPPY_GIRL);
    atk_pos(&mut d, 1, 0, SUMMONED_SKULL);
    fight(&mut d, 0, 0);
    assert_eq!(monsters(&d, 0), [THE_UNHAPPY_GIRL], "not destroyed by battle");
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main1);
    let turned = |d: &Duel| d.legal_actions().iter().any(|a| matches!(a, Action::ChangePosition { .. }));
    assert!(!turned(&d));
    let mut e = d.clone();
    to_phase(&mut d, Phase::Battle);
    assert!(attack_options(&d, 0).is_empty());
    // In Defense Position she holds nothing.
    e.players[0].monsters[0].as_mut().unwrap().position = Position::FaceUpDefense;
    assert!(turned(&e));
}

#[test]
fn soul_absorbing_bone_tower_hides_behind_zombies_and_mills() {
    let mut d = theirs(&[], &[]);
    atk_pos(&mut d, 0, 0, SOUL_ABSORBING_BONE_TOWER);
    atk_pos(&mut d, 0, 1, VAMPIRE_LADY);
    atk_pos(&mut d, 1, 0, SUMMONED_SKULL);
    to_phase(&mut d, Phase::Battle);
    assert_eq!(attack_options(&d, 0), [AttackTarget::Monster(1)]);
    let mut d = duel(&[MONSTER_REBORN]);
    atk_pos(&mut d, 0, 0, SOUL_ABSORBING_BONE_TOWER);
    d.players[0].graveyard = vec![VAMPIRE_LADY].into();
    let deck = d.players[1].deck.len();
    play(&mut d, CardRef::hand(0, 0), any);
    assert_eq!(d.players[1].deck.len(), deck - 2);
}

#[test]
fn the_kick_man_picks_up_an_equip_that_fits() {
    let mut d = duel(&[MONSTER_REBORN]);
    d.players[0].graveyard = vec![THE_KICK_MAN, AXE_OF_DESPAIR, AMPLIFIER, POT_OF_GREED].into();
    start(&mut d, CardRef::hand(0, 0), any);
    pass_windows(&mut d);
    let engine::PromptKind::ChooseTargets { source } = d.prompt().kind else { panic!("{:?}", d.prompt()) };
    assert_eq!(options_at(&d, source).len(), 1, "Axe of Despair only");
    run(&mut d);
    assert_eq!(atk(&d, 0, zone_of(&d, 0, THE_KICK_MAN)), 2300);
    assert!(!in_grave(&d, 0, AXE_OF_DESPAIR));
}

#[test]
fn vampire_lady_makes_them_send_a_card() {
    let mut d = third(&[]);
    atk_pos(&mut d, 0, 0, VAMPIRE_LADY);
    direct(&mut d, 0);
    assert_eq!(d.players[1].graveyard.len(), 1);
}

#[test]
fn stone_statue_and_piranha_army_double_damage() {
    let mut d = third(&[]);
    atk_pos(&mut d, 0, 0, SILVER_FANG);
    def_pos(&mut d, 1, 0, STONE_STATUE_OF_THE_AZTECS);
    fight(&mut d, 0, 0);
    assert_eq!(lp(&d), [8000 - 1600, 8000]);
    let mut d = third(&[]);
    atk_pos(&mut d, 0, 0, PIRANHA_ARMY);
    direct(&mut d, 0);
    assert_eq!(lp(&d), [8000, 6400]);
    let mut d = third(&[]);
    atk_pos(&mut d, 0, 0, PIRANHA_ARMY);
    atk_pos(&mut d, 1, 0, THE_AGENT_OF_WISDOM_MERCURY);
    fight(&mut d, 0, 0);
    assert_eq!(lp(&d), [8000, 7200], "a direct attack only");
}

#[test]
fn rocket_jumper_and_avatar_of_the_pot() {
    let mut d = third(&[POT_OF_GREED]);
    atk_pos(&mut d, 0, 0, ROCKET_JUMPER);
    atk_pos(&mut d, 0, 1, AVATAR_OF_THE_POT);
    def_pos(&mut d, 1, 0, SILVER_FANG);
    play(&mut d, m(0, 1), any);
    assert_eq!(d.players[0].hand.len(), 3);
    to_phase(&mut d, Phase::Battle);
    assert!(attack_options(&d, 0).contains(&AttackTarget::Direct));
}

#[test]
fn legendary_jujitsu_master_and_two_thousand_needles_answer_in_defense() {
    let mut d = third(&[]);
    atk_pos(&mut d, 0, 0, SUMMONED_SKULL);
    def_pos(&mut d, 1, 0, LEGENDARY_JUJITSU_MASTER);
    fight(&mut d, 0, 0);
    assert_eq!(d.players[0].deck.last(), Some(&SUMMONED_SKULL));
    assert!(in_grave(&d, 1, LEGENDARY_JUJITSU_MASTER));
    for (attacker, dies) in [(BATTLE_OX, true), (TWO_THOUSAND_NEEDLES, false)] {
        let mut d = third(&[]);
        atk_pos(&mut d, 0, 0, attacker);
        def_pos(&mut d, 1, 0, TWO_THOUSAND_NEEDLES);
        fight(&mut d, 0, 0);
        assert_eq!(in_grave(&d, 0, attacker), dies);
    }
}

#[test]
fn gear_golem_pays_to_attack_directly() {
    let mut d = third(&[]);
    atk_pos(&mut d, 0, 0, GEAR_GOLEM_THE_MOVING_FORTRESS);
    atk_pos(&mut d, 1, 0, SUMMONED_SKULL);
    play(&mut d, m(0, 0), any);
    direct(&mut d, 0);
    assert_eq!(lp(&d), [7200, 7200]);
}

#[test]
fn ka_2_and_needle_burrower_burn_by_level() {
    for card in [KA_2_DES_SCISSORS, NEEDLE_BURROWER] {
        let mut d = third(&[]);
        atk_pos(&mut d, 0, 0, card);
        def_pos(&mut d, 1, 0, SILVER_FANG);
        fight(&mut d, 0, 0);
        assert_eq!(lp(&d), [8000, 6500]);
    }
}

#[test]
fn sonic_jammer_stops_spell_cards_until_the_end_of_the_next_turn() {
    let mut d = third(&[]);
    place(&mut d, 0, 0, SONIC_JAMMER, Position::FaceDownDefense);
    flip(&mut d, 0);
    next_turn(&mut d, Phase::Main1);
    d.players[1].hand = vec![POT_OF_GREED].into();
    assert!(options_at(&d, CardRef::hand(1, 0)).is_empty());
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main1);
    let pot = hand_ref(&d, 1, POT_OF_GREED);
    assert!(!options_at(&d, pot).is_empty());
}

#[test]
fn blowback_dragon_tosses_and_zaborg_destroys() {
    let mut d = duel(&[]);
    atk_pos(&mut d, 0, 0, BLOWBACK_DRAGON);
    set_trap(&mut d, 1, 0, TRAP_HOLE);
    play(&mut d, m(0, 0), any);
    assert!(options_at(&d, m(0, 0)).is_empty(), "once per turn");
    let mut d = duel(&[ZABORG_THE_THUNDER_MONARCH]);
    atk_pos(&mut d, 0, 0, SILVER_FANG);
    atk_pos(&mut d, 1, 0, SUMMONED_SKULL);
    summon(&mut d, vec![0]);
    pass_windows(&mut d);
    let engine::PromptKind::ChooseTargets { source } = d.prompt().kind else { panic!("{:?}", d.prompt()) };
    play(&mut d, source, |t| t == [m(1, 0)]);
    assert!(monsters(&d, 1).is_empty());
}

#[test]
fn atomic_firefly_burns_what_destroyed_it_unless_it_was_flipped() {
    for (pos, burns) in [(Position::FaceUpDefense, 1000), (Position::FaceDownDefense, 0)] {
        let mut d = third(&[]);
        atk_pos(&mut d, 0, 0, SILVER_FANG);
        place(&mut d, 1, 0, ATOMIC_FIREFLY, pos);
        fight(&mut d, 0, 0);
        assert!(in_grave(&d, 1, ATOMIC_FIREFLY));
        assert_eq!(lp(&d), [8000 - burns, 8000]);
    }
}

#[test]
fn mermaid_knight_attacks_twice_with_umi() {
    for umi in [false, true] {
        let mut d = third(&[]);
        atk_pos(&mut d, 0, 0, MERMAID_KNIGHT);
        if umi {
            field_spell(&mut d, 0, UMI);
        }
        direct(&mut d, 0);
        assert_eq!(attack_options(&d, 0).is_empty(), !umi);
    }
}

#[test]
fn disc_fighter_destroys_a_wall_before_damage() {
    for pos in [Position::FaceUpDefense, Position::FaceDownDefense] {
        let mut d = third(&[]);
        atk_pos(&mut d, 0, 0, DISC_FIGHTER);
        place(&mut d, 1, 0, GIANT_SOLDIER_OF_STONE, pos);
        fight(&mut d, 0, 0);
        assert!(in_grave(&d, 1, GIANT_SOLDIER_OF_STONE));
        assert_eq!(lp(&d), [8000, 8000]);
    }
    let mut d = third(&[]);
    atk_pos(&mut d, 0, 0, DISC_FIGHTER);
    def_pos(&mut d, 1, 0, LEGENDARY_JUJITSU_MASTER);
    fight(&mut d, 0, 0);
    assert_eq!(lp(&d), [7200, 8000], "1800 DEF: a battle as any other");
}

#[test]
fn arcane_archer_goblin_king_and_solar_flare_dragon_need_company() {
    for (card, other) in [(ARCANE_ARCHER_OF_THE_FOREST, MYSTIC_TOMATO), (GOBLIN_KING, SUMMONED_SKULL), (SOLAR_FLARE_DRAGON, SOLAR_FLARE_DRAGON)] {
        let mut d = theirs(&[], &[]);
        atk_pos(&mut d, 0, 0, card);
        atk_pos(&mut d, 1, 0, SILVER_FANG);
        to_phase(&mut d, Phase::Battle);
        assert_eq!(attack_options(&d, 0), [AttackTarget::Monster(0)]);
        atk_pos(&mut d, 0, 1, other);
        let left = attack_options(&d, 0);
        assert!(!left.contains(&AttackTarget::Monster(0)) && !left.contains(&AttackTarget::Direct), "{left:?}");
        assert_eq!(left.is_empty(), card == SOLAR_FLARE_DRAGON, "each guards the other");
    }
    let mut d = duel(&[]);
    atk_pos(&mut d, 0, 0, GOBLIN_KING);
    atk_pos(&mut d, 1, 0, SUMMONED_SKULL);
    assert_eq!(atk(&d, 0, 0), 1000);
}

#[test]
fn solar_flare_dragon_burns_in_its_end_phase() {
    let mut d = duel(&[]);
    atk_pos(&mut d, 0, 0, SOLAR_FLARE_DRAGON);
    next_turn(&mut d, Phase::Main1);
    assert_eq!(lp(&d), [8000, 7500]);
    next_turn(&mut d, Phase::Main1);
    assert_eq!(lp(&d), [8000, 7500], "not theirs");
}

#[test]
fn lady_ninja_yae_and_pikeru() {
    let mut d = theirs(&[], &[]);
    atk_pos(&mut d, 0, 0, WHITE_MAGICIAN_PIKERU);
    atk_pos(&mut d, 0, 1, LADY_NINJA_YAE);
    next_turn(&mut d, Phase::Main1);
    assert_eq!(lp(&d), [8800, 8000]);
    d.players[0].hand = vec![SONIC_JAMMER].into();
    set_trap(&mut d, 1, 0, TRAP_HOLE);
    up(&mut d, 1, 1, BACKFIRE);
    play(&mut d, m(0, 1), any);
    assert_eq!(d.players[1].hand.len(), 2);
}

#[test]
fn archlord_zerato_comes_only_by_warrior_of_zera() {
    let mut d = duel(&[ARCHLORD_ZERATO, MYSTICAL_SHINE_BALL, MONSTER_REBORN]);
    atk_pos(&mut d, 0, 0, WARRIOR_OF_ZERA);
    atk_pos(&mut d, 1, 0, SUMMONED_SKULL);
    assert!(options_at(&d, CardRef::hand(0, 0)).is_empty());
    field_spell(&mut d, 0, THE_SANCTUARY_IN_THE_SKY);
    play(&mut d, CardRef::hand(0, 0), any);
    assert_eq!(monsters(&d, 0), [ARCHLORD_ZERATO]);
    let z = zone_of(&d, 0, ARCHLORD_ZERATO);
    play(&mut d, m(0, z), any);
    assert!(monsters(&d, 1).is_empty());
    // Never again once it is gone.
    d.players[0].hand = vec![DARK_HOLE, MONSTER_REBORN].into();
    play(&mut d, CardRef::hand(0, 0), any);
    assert!(in_grave(&d, 0, ARCHLORD_ZERATO));
    let reborn = CardRef::hand(0, 0);
    assert!(options_at(&d, reborn).iter().all(|t| d.card_at(t[0]) != Some(ARCHLORD_ZERATO)));
}

#[test]
fn mazera_deville_discards_three_at_random() {
    for held in [2, 4] {
        let mut d = duel(&[MAZERA_DEVILLE]);
        atk_pos(&mut d, 0, 0, WARRIOR_OF_ZERA);
        field_spell(&mut d, 0, PANDEMONIUM);
        d.players[1].hand = vec![SILVER_FANG; held].into();
        play(&mut d, CardRef::hand(0, 0), any);
        assert_eq!(monsters(&d, 0), [MAZERA_DEVILLE]);
        assert_eq!(d.players[1].hand.len(), held.saturating_sub(3));
    }
}

#[test]
fn opti_camouflage_armor_lets_a_level_1_monster_attack_directly() {
    let mut d = third(&[OPTI_CAMOUFLAGE_ARMOR]);
    atk_pos(&mut d, 0, 0, SILVER_FANG);
    atk_pos(&mut d, 0, 1, ATOMIC_FIREFLY);
    atk_pos(&mut d, 1, 0, SUMMONED_SKULL);
    assert_eq!(options_at(&d, CardRef::hand(0, 0)), [vec![m(0, 1)]]);
    play(&mut d, CardRef::hand(0, 0), any);
    direct(&mut d, 1);
    assert_eq!(lp(&d), [8000, 7900]);
}

#[test]
fn mystik_wok_asks_for_atk_or_def() {
    for (index, gains) in [(0, 1200), (1, 800)] {
        let mut d = duel(&[MYSTIK_WOK]);
        atk_pos(&mut d, 0, 0, SILVER_FANG);
        start(&mut d, CardRef::hand(0, 0), any);
        assert_eq!(d.declare_options().expect("which").1.len(), 2);
        d.apply(Action::Declare { index }).unwrap();
        run(&mut d);
        assert_eq!(lp(&d), [8000 + gains, 8000]);
        assert!(monsters(&d, 0).is_empty());
    }
    // 0 DEF: the ATK is the only one.
    let mut d = duel(&[MYSTIK_WOK]);
    atk_pos(&mut d, 0, 0, THE_AGENT_OF_CREATION_VENUS);
    start(&mut d, CardRef::hand(0, 0), any);
    assert_eq!(d.declare_options().map_or(1, |(_, o)| o.len()), 1);
    run(&mut d);
    assert_eq!(lp(&d), [9600, 8000]);
}

#[test]
fn enemy_controller_turns_or_takes() {
    let mut d = duel(&[ENEMY_CONTROLLER]);
    atk_pos(&mut d, 1, 0, SUMMONED_SKULL);
    let mut e = d.clone();
    play(&mut d, CardRef::hand(0, 0), |t| t == [m(1, 0)]);
    assert_eq!(d.players[1].monsters[0].as_ref().unwrap().position, Position::FaceUpDefense);
    atk_pos(&mut e, 0, 0, SILVER_FANG);
    let mut full = e.clone();
    play(&mut e, CardRef::hand(0, 0), |t| t == [m(0, 0), m(1, 0)]);
    assert_eq!(monsters(&e, 0), [SUMMONED_SKULL]);
    next_turn(&mut e, Phase::Main1);
    assert_eq!(monsters(&e, 1), [SUMMONED_SKULL]);
    // Mataza the Zapper can be turned, not taken.
    atk_pos(&mut full, 1, 0, MATAZA_THE_ZAPPER);
    assert_eq!(options_at(&full, CardRef::hand(0, 0)), [vec![m(1, 0)]]);
}

#[test]
fn burst_stream_keeps_blue_eyes_from_attacking() {
    let mut d = third(&[BURST_STREAM_OF_DESTRUCTION]);
    atk_pos(&mut d, 0, 0, BLUE_EYES_WHITE_DRAGON);
    atk_pos(&mut d, 0, 1, SILVER_FANG);
    atk_pos(&mut d, 1, 0, SUMMONED_SKULL);
    play(&mut d, CardRef::hand(0, 0), any);
    assert!(monsters(&d, 1).is_empty());
    to_phase(&mut d, Phase::Battle);
    assert!(attack_options(&d, 0).is_empty() && !attack_options(&d, 1).is_empty());
}

#[test]
fn burst_stream_negated_leaves_blue_eyes_free() {
    let mut d = third(&[BURST_STREAM_OF_DESTRUCTION]);
    atk_pos(&mut d, 0, 0, BLUE_EYES_WHITE_DRAGON);
    atk_pos(&mut d, 1, 0, SILVER_FANG);
    set_trap(&mut d, 1, 0, MAGIC_JAMMER);
    d.players[1].hand = vec![SILVER_FANG].into();
    start(&mut d, CardRef::hand(0, 0), any);
    assert!(respond(&mut d, st(1, 0), any));
    run(&mut d);
    to_phase(&mut d, Phase::Battle);
    assert!(!attack_options(&d, 0).is_empty());
}

#[test]
fn monster_gate_digs_for_a_monster() {
    let mut d = duel(&[MONSTER_GATE]);
    atk_pos(&mut d, 0, 0, SILVER_FANG);
    d.players[0].deck = vec![SILVER_FANG, BATTLE_OX, POT_OF_GREED, ARCHLORD_ZERATO].into();
    play(&mut d, CardRef::hand(0, 0), any);
    assert_eq!(monsters(&d, 0), [BATTLE_OX]);
    assert!(in_grave(&d, 0, POT_OF_GREED) && in_grave(&d, 0, ARCHLORD_ZERATO));
}

#[test]
fn amplifier_frees_its_controllers_traps_from_jinzo() {
    let mut d = third(&[AMPLIFIER]);
    atk_pos(&mut d, 0, 0, JINZO);
    set_trap(&mut d, 0, 0, SOLAR_RAY);
    set_trap(&mut d, 0, 1, DRAINING_SHIELD);
    atk_pos(&mut d, 0, 1, WHITE_MAGICIAN_PIKERU);
    set_trap(&mut d, 1, 0, SOLAR_RAY);
    atk_pos(&mut d, 1, 0, WHITE_MAGICIAN_PIKERU);
    assert!(options_at(&d, st(0, 0)).is_empty());
    play(&mut d, CardRef::hand(0, 0), any);
    play(&mut d, st(0, 0), any);
    assert_eq!(lp(&d), [8000, 7400]);
    // Not theirs. Without Amplifier, Jinzo goes too.
    next_turn(&mut d, Phase::Main1);
    assert!(options_at(&d, st(1, 0)).is_empty());
    d.players[1].hand = vec![MYSTICAL_SPACE_TYPHOON].into();
    let z = d.players[0].spell_traps.iter().position(|f| f.as_ref().is_some_and(|f| f.card == AMPLIFIER)).unwrap();
    play(&mut d, CardRef::hand(1, 0), |t| t == [st(0, z)]);
    assert!(in_grave(&d, 0, JINZO));
}

#[test]
fn weapon_change_switches_until_the_end_of_their_turn() {
    let mut d = theirs(&[], &[]);
    up(&mut d, 0, 0, WEAPON_CHANGE);
    atk_pos(&mut d, 0, 0, GEAR_GOLEM_THE_MOVING_FORTRESS);
    next_turn(&mut d, Phase::Main1);
    assert_eq!((atk(&d, 0, 0), def(&d, 0, 0)), (2200, 800));
    assert_eq!(lp(&d), [7300, 8000]);
    next_turn(&mut d, Phase::Main1);
    assert_eq!(atk(&d, 0, 0), 2200);
    let mut gone = d.clone();
    gone.players[0].spell_traps[0] = None;
    assert_eq!(atk(&gone, 0, 0), 800, "only while Weapon Change is there");
    d.players[0].lp = 700;
    next_turn(&mut d, Phase::Draw);
    assert_eq!(atk(&d, 0, 0), 800);
}

#[test]
fn weapon_change_keeps_the_figures_it_switched() {
    let mut d = theirs(&[], &[]);
    up(&mut d, 0, 0, WEAPON_CHANGE);
    atk_pos(&mut d, 0, 0, BLOWBACK_DRAGON); // 2300/1200
    next_turn(&mut d, Phase::Main1);
    assert_eq!((atk(&d, 0, 0), def(&d, 0, 0)), (1200, 2300));
    d.players[0].hand = vec![AXE_OF_DESPAIR].into();
    play(&mut d, CardRef::hand(0, 0), any);
    assert_eq!((atk(&d, 0, 0), def(&d, 0, 0)), (2200, 2300));
}

#[test]
fn the_sanctuary_in_the_sky_spares_fairies_controllers() {
    let mut d = third(&[]);
    field_spell(&mut d, 0, THE_SANCTUARY_IN_THE_SKY);
    atk_pos(&mut d, 0, 0, SUMMONED_SKULL);
    atk_pos(&mut d, 1, 0, THE_AGENT_OF_CREATION_VENUS);
    fight(&mut d, 0, 0);
    assert_eq!(lp(&d), [8000, 8000]);
    assert!(in_grave(&d, 1, THE_AGENT_OF_CREATION_VENUS));
}

#[test]
fn earthquake_goblin_thief_and_foolish_burial() {
    let mut d = duel(&[EARTHQUAKE, GOBLIN_THIEF, FOOLISH_BURIAL]);
    atk_pos(&mut d, 1, 0, SUMMONED_SKULL);
    play(&mut d, CardRef::hand(0, 0), any);
    assert_eq!(d.players[1].monsters[0].as_ref().unwrap().position, Position::FaceUpDefense);
    play(&mut d, CardRef::hand(0, 0), any);
    assert_eq!(lp(&d), [8500, 7500]);
    play(&mut d, CardRef::hand(0, 0), any);
    assert!(in_grave(&d, 0, SILVER_FANG));
}

#[test]
fn the_talismans_seal_with_sealmaster_meisei() {
    let mut d = third(&[TALISMAN_OF_TRAP_SEALING, POT_OF_GREED]);
    assert!(options_at(&d, CardRef::hand(0, 0)).is_empty());
    atk_pos(&mut d, 0, 0, SEALMASTER_MEISEI);
    set_trap(&mut d, 0, 1, SIXTH_SENSE);
    set_trap(&mut d, 0, 2, TALISMAN_OF_SPELL_SEALING);
    assert!(!options_at(&d, st(0, 1)).is_empty());
    let mut e = d.clone();
    play(&mut d, CardRef::hand(0, 0), any);
    assert!(options_at(&d, st(0, 1)).is_empty());
    d.players[0].monsters[0] = None;
    d.players[0].hand = vec![GOBLIN_THIEF].into();
    play(&mut d, CardRef::hand(0, 0), any);
    assert!(in_grave(&d, 0, TALISMAN_OF_TRAP_SEALING), "without Meisei it goes");
    play(&mut e, st(0, 2), any);
    let pot = hand_ref(&e, 0, POT_OF_GREED);
    assert!(options_at(&e, pot).is_empty());
}

#[test]
fn backfire_burns_for_a_face_up_fire_monster_destroyed() {
    for (card, pos, burns) in [(SOLAR_FLARE_DRAGON, Position::FaceUpAttack, 500), (SOLAR_FLARE_DRAGON, Position::FaceDownDefense, 0), (SILVER_FANG, Position::FaceUpAttack, 0)] {
        let mut d = duel(&[DARK_HOLE]);
        up(&mut d, 0, 0, BACKFIRE);
        place(&mut d, 0, 0, card, pos);
        play(&mut d, CardRef::hand(0, 0), any);
        assert_eq!(lp(&d), [8000, 8000 - burns]);
    }
}

#[test]
fn micro_ray_takes_all_the_def_for_the_turn() {
    let mut d = third(&[]);
    set_trap(&mut d, 0, 0, MICRO_RAY);
    def_pos(&mut d, 1, 0, GIANT_SOLDIER_OF_STONE);
    play(&mut d, st(0, 0), any);
    assert_eq!(def(&d, 1, 0), 0);
    next_turn(&mut d, Phase::Main1);
    assert_eq!(def(&d, 1, 0), 2000);
}

#[test]
fn light_of_judgment_asks_as_it_resolves() {
    for index in [0, 1] {
        let mut d = third(&[MYSTICAL_SHINE_BALL]);
        field_spell(&mut d, 0, THE_SANCTUARY_IN_THE_SKY);
        set_trap(&mut d, 0, 0, LIGHT_OF_JUDGMENT);
        d.players[1].hand = vec![SILVER_FANG].into();
        atk_pos(&mut d, 1, 0, SUMMONED_SKULL);
        start(&mut d, st(0, 0), any);
        while d.declare_options().is_none() {
            d.apply(Action::Pass).unwrap();
        }
        d.apply(Action::Declare { index }).unwrap();
        run(&mut d);
        assert_eq!(d.players[1].hand.is_empty(), index == 0);
        assert_eq!(monsters(&d, 1).is_empty(), index == 1);
    }
}

#[test]
fn wall_of_revealing_light_stops_weaker_attackers() {
    let mut d = third(&[]);
    set_trap(&mut d, 0, 0, WALL_OF_REVEALING_LIGHT);
    let options = options_at(&d, st(0, 0));
    assert!(!options.is_empty());
    d.apply(Action::Activate { source: st(0, 0), targets: options[0].clone() }).unwrap();
    let (_, amounts) = d.declare_options().expect("how much");
    let index = amounts.iter().position(|a| a.contains("2000")).expect("2000 LP") as u8;
    d.apply(Action::Declare { index }).unwrap();
    run(&mut d);
    assert_eq!(lp(&d), [6000, 8000]);
    atk_pos(&mut d, 1, 0, SILVER_FANG);
    atk_pos(&mut d, 1, 1, SUMMONED_SKULL);
    next_turn(&mut d, Phase::Battle);
    assert!(attack_options(&d, 0).is_empty() && !attack_options(&d, 1).is_empty());
}

#[test]
fn ninjitsu_art_of_transformation_leaves_with_its_monster() {
    let mut d = third(&[BATTLE_OX]);
    set_trap(&mut d, 0, 0, NINJITSU_ART_OF_TRANSFORMATION);
    atk_pos(&mut d, 0, 0, LADY_NINJA_YAE);
    play(&mut d, st(0, 0), any);
    assert_eq!(monsters(&d, 0), [SILVER_FANG], "no Beast-Warrior");
    d.players[0].hand = vec![MYSTICAL_SPACE_TYPHOON].into();
    play(&mut d, CardRef::hand(0, 0), |t| t == [st(0, 0)]);
    assert!(monsters(&d, 0).is_empty());
}

#[test]
fn beckoning_light_trades_the_hand_for_light_monsters() {
    let mut d = third(&[SILVER_FANG, SILVER_FANG]);
    set_trap(&mut d, 0, 0, BECKONING_LIGHT);
    d.players[0].graveyard = vec![MYSTICAL_SHINE_BALL].into();
    assert!(options_at(&d, st(0, 0)).is_empty());
    d.players[0].graveyard = vec![MYSTICAL_SHINE_BALL, MYSTICAL_SHINE_BALL].into();
    play(&mut d, st(0, 0), any);
    assert_eq!(&d.players[0].hand[..], [MYSTICAL_SHINE_BALL, MYSTICAL_SHINE_BALL]);
}

#[test]
fn draining_shield_solar_ray_and_armor_break() {
    let mut d = theirs(&[], &[]);
    set_trap(&mut d, 0, 0, DRAINING_SHIELD);
    atk_pos(&mut d, 1, 0, SUMMONED_SKULL);
    attack(&mut d, 0, AttackTarget::Direct);
    assert!(respond(&mut d, st(0, 0), any));
    run(&mut d);
    assert_eq!(lp(&d), [10500, 8000]);
    let mut d = theirs(&[], &[OPTI_CAMOUFLAGE_ARMOR]);
    set_trap(&mut d, 0, 0, ARMOR_BREAK);
    atk_pos(&mut d, 1, 0, ATOMIC_FIREFLY);
    start(&mut d, CardRef::hand(1, 0), any);
    assert!(respond(&mut d, st(0, 0), any));
    run(&mut d);
    assert!(in_grave(&d, 1, OPTI_CAMOUFLAGE_ARMOR));
}

#[test]
fn maximum_six_and_dangerous_machine_type_6_roll() {
    let mut d = duel(&[MAXIMUM_SIX]);
    atk_pos(&mut d, 0, 0, SILVER_FANG);
    summon(&mut d, vec![0]);
    run(&mut d);
    let gained = atk(&d, 0, zone_of(&d, 0, MAXIMUM_SIX)) - 1900;
    assert!(gained % 200 == 0 && (200..=1200).contains(&gained));
    let mut d = theirs(&[], &[]);
    up(&mut d, 0, 0, DANGEROUS_MACHINE_TYPE_6);
    let mut rolled = Vec::new();
    while d.phase != Phase::Main1 || d.turn_player != 0 {
        rolled.extend(run(&mut d));
        d.apply(if d.phase == Phase::End { Action::EndTurn } else { Action::NextPhase }).map(|e| rolled.extend(e)).unwrap();
    }
    assert!(rolled.iter().any(|e| matches!(e, event::Event::DiceRolled { player: 0, .. })));
}

#[test]
fn sixth_sense_draws_or_mills_what_the_opponent_rolls() {
    let (mut drew, mut milled) = (false, false);
    for seed in 0..24 {
        let mut d = seeded(&[], seed);
        next_turn(&mut d, Phase::Main1);
        next_turn(&mut d, Phase::Main1);
        d.players[0].hand.clear();
        set_trap(&mut d, 0, 0, SIXTH_SENSE);
        // 1 and 2.
        let ev = play(&mut d, st(0, 0), any);
        let n = ev.iter().find_map(|e| if let event::Event::DiceRolled { player: 1, result } = e { Some(*result as usize) } else { None }).expect("the opponent rolls");
        if n <= 2 {
            assert_eq!(d.players[0].hand.len(), n);
            drew = true;
        } else {
            assert_eq!(d.players[0].graveyard.len(), n + 1);
            milled = true;
        }
    }
    assert!(drew && milled);
}

#[test]
fn magical_dimension_swaps_a_monster_for_a_spellcaster() {
    let mut d = third(&[MAGICAL_DIMENSION, DARK_MAGICIAN]);
    atk_pos(&mut d, 0, 0, SILVER_FANG);
    assert!(options_at(&d, CardRef::hand(0, 0)).is_empty(), "no Spellcaster");
    atk_pos(&mut d, 0, 1, WHITE_MAGICIAN_PIKERU);
    play(&mut d, CardRef::hand(0, 0), |t| t == [m(0, 0)]);
    assert!(in_grave(&d, 0, SILVER_FANG));
    // The first monster on the field was destroyed after.
    assert_eq!(monsters(&d, 0).len(), 1);
}
const MATAZA_THE_ZAPPER: CardId = 22609617;

#[test]
fn an_equip_on_gora_works_once_gora_is_negated() {
    let mut d = theirs(&[], &[SNATCH_STEAL]);
    atk_pos(&mut d, 0, 0, GORA_TURTLE_OF_ILLUSION);
    play(&mut d, CardRef::hand(1, 0), any);
    assert_eq!(monsters(&d, 0), [GORA_TURTLE_OF_ILLUSION]);
    let turn = d.turn;
    d.players[0].monsters[0].as_mut().unwrap().negated_turn = Some(turn);
    d.apply(Action::NextPhase).unwrap();
    assert_eq!(monsters(&d, 1), [GORA_TURTLE_OF_ILLUSION], "it takes control then");
}

#[test]
fn beckoning_light_under_banisher_of_the_light() {
    let mut d = third(&[SILVER_FANG]);
    set_trap(&mut d, 0, 0, BECKONING_LIGHT);
    atk_pos(&mut d, 1, 0, BANISHER_OF_THE_LIGHT);
    d.players[0].graveyard = vec![MYSTICAL_SHINE_BALL].into();
    play(&mut d, st(0, 0), any);
    assert!(d.players[0].hand.is_empty(), "nothing was discarded to the GY");
    assert!(d.players[0].banished.contains(&SILVER_FANG));
}

#[test]
fn beckoning_light_can_take_back_what_it_discarded() {
    let mut d = third(&[MYSTICAL_SHINE_BALL]);
    set_trap(&mut d, 0, 0, BECKONING_LIGHT);
    d.players[0].graveyard = vec![BLUE_EYES_WHITE_DRAGON].into();
    start(&mut d, st(0, 0), any);
    assert_eq!(d.legal_actions().iter().filter(|a| matches!(a, Action::Pick { .. })).count(), 2);
}

#[test]
fn burst_stream_after_a_blue_eyes_that_attacked_is_gone() {
    for attacked in [true, false] {
        let mut d = third(&[BURST_STREAM_OF_DESTRUCTION]);
        atk_pos(&mut d, 0, 0, BLUE_EYES_WHITE_DRAGON);
        atk_pos(&mut d, 0, 1, BLUE_EYES_WHITE_DRAGON);
        atk_pos(&mut d, 1, 0, SILVER_FANG);
        atk_pos(&mut d, 1, 1, SILVER_FANG);
        if attacked {
            fight(&mut d, 0, 0);
        }
        d.players[0].monsters[0] = None;
        to_phase(&mut d, Phase::Main2);
        assert_eq!(options_at(&d, CardRef::hand(0, 0)).is_empty(), attacked);
    }
}

#[test]
fn opti_camouflage_armor_gone_during_the_attack_is_a_replay() {
    let mut d = third(&[OPTI_CAMOUFLAGE_ARMOR]);
    atk_pos(&mut d, 0, 0, ATOMIC_FIREFLY);
    atk_pos(&mut d, 1, 0, SUMMONED_SKULL);
    play(&mut d, CardRef::hand(0, 0), any);
    set_trap(&mut d, 1, 0, MYSTICAL_SPACE_TYPHOON);
    attack(&mut d, 0, AttackTarget::Direct);
    let armor = d.players[0].spell_traps.iter().position(|f| f.is_some()).unwrap();
    assert!(respond(&mut d, st(1, 0), |t| t == [st(0, armor)]));
    run(&mut d);
    assert!(matches!(d.prompt().kind, engine::PromptKind::Replay { .. }), "{:?}", d.prompt());
    assert_eq!(lp(&d), [8000, 8000]);
}
const SNATCH_STEAL: CardId = 45986603;
const GORA_TURTLE_OF_ILLUSION: CardId = 42868711;
const BANISHER_OF_THE_LIGHT: CardId = 61528025; // fairy light l3 100/2000
