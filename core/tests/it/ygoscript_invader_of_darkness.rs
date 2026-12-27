//! Invader of Darkness (OCG, 2003-07-17). New here: monsters banished as
//! they leave the field, effects at the end of the Damage Step of a battle,
//! Gora Turtle of Illusion's negation, a monster with two effects to pick
//! from (Orca), exact Ritual Tributes (Earth Chant), Curse of Darkness.
use crate::ygoscript_the_new_ruler::*;
use duel_core::action::AttackTarget;
use duel_core::engine::PromptKind;
use duel_core::*;

const BURNING_ALGAE: CardId = 41859700; // pyro fire l3 500/1500
const THE_THING_IN_THE_CRATER: CardId = 78243409; // pyro fire l4 1000/1200
const MOLTEN_ZOMBIE: CardId = 4732017; // pyro fire l4 1600/400
const DARK_MAGICIAN_OF_CHAOS: CardId = 40737112; // spellcaster dark l8 2800/2600
const GORA_TURTLE_OF_ILLUSION: CardId = 42868711; // aqua water l4 1200/1400
const MANTICORE_OF_DARKNESS: CardId = 77121851; // beast-warrior fire l6 2300/1000
const STEALTH_BIRD: CardId = 3510565; // winged dark l3 700/1700
const SACRED_CRANE: CardId = 30914564; // winged light l4 1600/400
const ENRAGED_BATTLE_OX: CardId = 76909279; // beast-warrior earth l4 1700/1000
const DON_TURTLE: CardId = 3493978; // reptile water l3 1100/1200
const BALLOON_LIZARD: CardId = 39892082; // reptile earth l4 500/1900
const DARK_DRICERATOPS: CardId = 65287621; // dinosaur earth l6 2400/1500
const HYPER_HAMMERHEAD: CardId = 2671330; // dinosaur earth l4 1500/1200
const BLACK_TYRANNO: CardId = 38670435; // dinosaur earth l7 2600/1800
const ANTI_AIRCRAFT_FLOWER: CardId = 65064143; // plant earth l3 0/1600
const PRICKLE_FAIRY: CardId = 91559748; // plant earth l4 300/2000
const PINCH_HOPPER: CardId = 26185991; // insect earth l4 1000/1200
const SKULL_MARK_LADYBUG: CardId = 64306248; // insect earth l4 500/1500
const INSECT_PRINCESS: CardId = 37957847; // insect wind l6 1900/1200
const AMPHIBIOUS_BUGROTH_MK_3: CardId = 64342551; // machine water l4 1500/1300
const TORPEDO_FISH: CardId = 90337190; // fish water l3 1000/1000
const LEVIA_DRAGON_DAEDALUS: CardId = 37721209; // sea serpent water l7 2600/1500
const ORCA_MEGA_FORTRESS_OF_DARKNESS: CardId = 63120904; // sea serpent water l5 2100/1200
const CANNONBALL_SPEAR_SHELLFISH: CardId = 95614612; // aqua water l2 1000/1000
const MATAZA_THE_ZAPPER: CardId = 22609617; // warrior dark l3 1300/800
const GUARDIAN_ANGEL_JOAN: CardId = 68007326; // fairy light l7 2800/2000
const MANJU_OF_THE_TEN_THOUSAND_HANDS: CardId = 95492061; // fairy light l4 1400/1000
const GETSU_FUHMA: CardId = 21887179; // warrior dark l4 1700/1200
const RYU_KOKKI: CardId = 57281778; // zombie dark l6 2400/2000
const INVADER_OF_DARKNESS: CardId = 56647086; // fiend dark l8 2900/2500
const GRYPHONS_FEATHER_DUSTER: CardId = 34370473;
const STRAY_LAMBS: CardId = 60764581;
const SMASHING_GROUND: CardId = 97169186;
const DIMENSION_FUSION: CardId = 23557835;
const DEDICATION_THROUGH_LIGHT_AND_DARKNESS: CardId = 69542930;
const SALVAGE: CardId = 96947648;
const ULTRA_EVOLUTION_PILL: CardId = 22431243;
const MULTIPLICATION_OF_ANTS: CardId = 22493811;
const EARTH_CHANT: CardId = 59820352;
const JADE_INSECT_WHISTLE: CardId = 95214051;
const DESTRUCTION_RING: CardId = 21219755;
const FIENDS_HAND_MIRROR: CardId = 58607704;
const COMPULSORY_EVACUATION_DEVICE: CardId = 94192409;
const A_HERO_EMERGES: CardId = 21597117;
const SELF_DESTRUCT_BUTTON: CardId = 57585212;
const CURSE_OF_DARKNESS: CardId = 84970821;
const BEGONE_KNAVE: CardId = 20374520;
const DNA_TRANSPLANT: CardId = 56769674;
const ROBBIN_ZOMBIE: CardId = 83258273;
const TRAP_JAMMER: CardId = 19252988;
const DARK_MAGICIAN: CardId = 36996508; // spellcaster dark l7 2500/2100
const BUSTER_BLADER: CardId = 78193831; // warrior earth l7 2600/2300
const FISSURE: CardId = 66788016;
const SNATCH_STEAL: CardId = 45986603;
const CHANGE_OF_HEART: CardId = 4031928;
const LAMB_TOKEN: CardId = 60764582; // beast earth l1 0/0
const ARMY_ANT_TOKEN: CardId = 22493812; // insect earth l4 500/1200
const MAGIC_JAMMER: CardId = 77414722;
const PERFORMANCE_OF_SWORD: CardId = 4849037; // ritual earth L6

fn def_pos(d: &mut Duel, p: PlayerId, z: usize, id: CardId) {
    place(d, p, z, id, Position::FaceUpDefense);
}

/// The card is among `p`'s banished cards.
fn banished(d: &Duel, p: PlayerId, id: CardId) -> bool {
    d.players[p].banished.contains(&id)
}

#[test]
fn burning_algae_and_skull_mark_ladybug_heal_as_they_are_sent() {
    for (card, gains) in [(BURNING_ALGAE, [1000, 0]), (SKULL_MARK_LADYBUG, [0, 1000])] {
        let mut d = third(&[FISSURE]);
        atk_pos(&mut d, 1, 0, card);
        play(&mut d, CardRef::hand(0, 0), any);
        assert_eq!(lp(&d), [8000 + gains[0], 8000 + gains[1]]);
    }
}

#[test]
fn the_thing_in_the_crater_brings_a_pyro_and_molten_zombie_draws_only_from_the_graveyard() {
    let mut d = third(&[MOLTEN_ZOMBIE, BATTLE_OX]);
    atk_pos(&mut d, 0, 0, THE_THING_IN_THE_CRATER);
    atk_pos(&mut d, 1, 0, SUMMONED_SKULL);
    fight(&mut d, 0, 0);
    assert_eq!(monsters(&d, 0), [MOLTEN_ZOMBIE]);
    assert_eq!(d.players[0].hand.len(), 1, "from the hand: no draw");
    for card in [MOLTEN_ZOMBIE, SACRED_CRANE] {
        let mut d = duel(&[MONSTER_REBORN]);
        d.players[0].graveyard = vec![card].into();
        play(&mut d, CardRef::hand(0, 0), any);
        assert_eq!(d.players[0].hand.len(), 1);
    }
}

#[test]
fn dark_magician_of_chaos_gets_a_spell_back_in_the_end_phase_it_was_summoned() {
    let mut d = duel(&[MONSTER_REBORN]);
    d.players[0].graveyard = vec![DARK_MAGICIAN_OF_CHAOS].into();
    play(&mut d, CardRef::hand(0, 0), any);
    assert!(d.players[0].hand.is_empty());
    next_turn(&mut d, Phase::Main1);
    assert_eq!(&d.players[0].hand[..], [MONSTER_REBORN]);
    d.players[0].graveyard = vec![POT_OF_GREED].into();
    next_turn(&mut d, Phase::Draw);
    assert!(in_grave(&d, 0, POT_OF_GREED), "not in a later End Phase");
}

#[test]
fn dark_magician_of_chaos_is_banished_wherever_it_would_go() {
    for card in [FISSURE, COMPULSORY_EVACUATION_DEVICE] {
        let mut d = third(&[card]);
        atk_pos(&mut d, 1, 0, DARK_MAGICIAN_OF_CHAOS);
        let source = if card == FISSURE {
            CardRef::hand(0, 0)
        } else {
            set_trap(&mut d, 0, 0, card);
            st(0, 0)
        };
        play(&mut d, source, any);
        assert!(monsters(&d, 1).is_empty());
        assert!(banished(&d, 1, DARK_MAGICIAN_OF_CHAOS), "{card}");
        assert!(d.players[1].hand.is_empty() && !in_grave(&d, 1, DARK_MAGICIAN_OF_CHAOS));
    }
}

#[test]
fn dark_magician_of_chaos_banishes_what_it_destroys_by_battle() {
    let mut d = third(&[]);
    atk_pos(&mut d, 0, 0, DARK_MAGICIAN_OF_CHAOS);
    atk_pos(&mut d, 1, 0, PINCH_HOPPER);
    d.players[1].hand = vec![PINCH_HOPPER].into();
    fight(&mut d, 0, 0);
    assert!(banished(&d, 1, PINCH_HOPPER));
    assert!(monsters(&d, 1).is_empty(), "never sent to the GY");
}

#[test]
fn gora_turtle_of_illusion_negates_what_the_opponent_aims_at_it() {
    let mut d = theirs(&[], &[TRIBUTE_TO_THE_DOOMED, POT_OF_GREED, AXE_OF_DESPAIR]);
    atk_pos(&mut d, 0, 0, GORA_TURTLE_OF_ILLUSION);
    let s = hand_ref(&d, 1, TRIBUTE_TO_THE_DOOMED);
    play(&mut d, s, |t| t.last() == Some(&m(0, 0)));
    assert_eq!(monsters(&d, 0), [GORA_TURTLE_OF_ILLUSION]);
    assert!(in_grave(&d, 1, TRIBUTE_TO_THE_DOOMED));
    let s = hand_ref(&d, 1, AXE_OF_DESPAIR);
    play(&mut d, s, any);
    assert!(d.players[1].spell_traps.iter().flatten().any(|f| f.card == AXE_OF_DESPAIR), "equipped all the same");
    assert_eq!(atk(&d, 0, 0), 1200);
    // Its own player's works.
    let mut d = duel(&[AXE_OF_DESPAIR]);
    atk_pos(&mut d, 0, 0, GORA_TURTLE_OF_ILLUSION);
    play(&mut d, CardRef::hand(0, 0), any);
    assert_eq!(atk(&d, 0, 0), 2200);
}

#[test]
fn snatch_steal_takes_no_gora_turtle_of_illusion() {
    let mut d = theirs(&[], &[SNATCH_STEAL]);
    atk_pos(&mut d, 0, 0, GORA_TURTLE_OF_ILLUSION);
    play(&mut d, CardRef::hand(1, 0), any);
    assert_eq!(monsters(&d, 0), [GORA_TURTLE_OF_ILLUSION]);
}

#[test]
fn manticore_of_darkness_comes_back_in_the_end_phase_it_was_sent() {
    let mut d = duel(&[]);
    d.players[0].hand = vec![MANTICORE_OF_DARKNESS, SILVER_FANG].into();
    atk_pos(&mut d, 0, 0, THE_THING_IN_THE_CRATER);
    d.players[0].graveyard = vec![MANTICORE_OF_DARKNESS].into();
    next_turn(&mut d, Phase::Draw);
    assert!(!monsters(&d, 0).contains(&MANTICORE_OF_DARKNESS), "not sent this turn");
}

#[test]
fn manticore_of_darkness_discarded_for_the_hand_limit_still_comes_back() {
    let mut d = duel(&[MANTICORE_OF_DARKNESS, SILVER_FANG, SILVER_FANG, SILVER_FANG, SILVER_FANG, SILVER_FANG, SILVER_FANG]);
    next_turn(&mut d, Phase::Draw);
    assert_eq!(monsters(&d, 0), [MANTICORE_OF_DARKNESS]);
    assert_eq!(d.players[0].hand.len(), 5, "a Silver Fang sent for it");
    assert_eq!((d.turn, d.turn_player), (2, 1));
}

#[test]
fn manticore_of_darkness_with_a_full_field_needs_a_monster_from_it() {
    let mut d = duel(&[]);
    for z in 0..5 {
        atk_pos(&mut d, 0, z, SILVER_FANG);
    }
    d.players[0].hand = vec![MANTICORE_OF_DARKNESS, SILVER_FANG, SILVER_FANG, SILVER_FANG, SILVER_FANG, SILVER_FANG, SILVER_FANG].into();
    next_turn(&mut d, Phase::Draw);
    assert!(monsters(&d, 0).contains(&MANTICORE_OF_DARKNESS));
    assert_eq!((monsters(&d, 0).len(), d.players[0].hand.len()), (5, 6), "one from the field, none from the hand");
}

#[test]
fn stealth_bird_turns_face_down_and_burns_as_it_flips() {
    let mut d = third(&[]);
    place(&mut d, 0, 0, STEALTH_BIRD, Position::FaceDownDefense);
    flip(&mut d, 0);
    assert_eq!(lp(&d), [8000, 7000]);
    play(&mut d, m(0, 0), any);
    assert_eq!(d.players[0].monsters[0].as_ref().unwrap().position, Position::FaceDownDefense);
}

#[test]
fn enraged_battle_ox_and_dark_driceratops_pierce() {
    for card in [ENRAGED_BATTLE_OX, DARK_DRICERATOPS] {
        let mut d = third(&[]);
        atk_pos(&mut d, 0, 0, card);
        def_pos(&mut d, 1, 0, SILVER_FANG);
        let over = atk(&d, 0, 0) - 800;
        fight(&mut d, 0, 0);
        assert_eq!(lp(&d), [8000, 8000 - over]);
    }
}

#[test]
fn don_turtle_brings_every_copy() {
    let mut d = duel(&[DON_TURTLE, DON_TURTLE, DON_TURTLE]);
    summon(&mut d, vec![]);
    run(&mut d);
    assert_eq!(monsters(&d, 0), [DON_TURTLE; 3]);
}

#[test]
fn balloon_lizard_burns_the_controller_of_what_destroyed_it() {
    let mut d = theirs(&[], &[]);
    atk_pos(&mut d, 0, 0, BALLOON_LIZARD);
    next_turn(&mut d, Phase::Main1);
    assert_eq!(d.players[0].monsters[0].as_ref().unwrap().counters, 1);
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main1);
    let mut e = d.clone();
    // By battle, attacking: their monster destroyed it.
    atk_pos(&mut d, 1, 0, SUMMONED_SKULL);
    let before = lp(&d);
    fight(&mut d, 0, 0);
    assert_eq!(lp(&d), [before[0] - 2000, before[1] - 800]);
    // By its own player's Dark Hole.
    e.players[0].hand = vec![DARK_HOLE].into();
    play(&mut e, CardRef::hand(0, 0), any);
    assert_eq!(lp(&e), [before[0] - 800, before[1]]);
}

#[test]
fn hyper_hammerhead_returns_what_it_battled_even_destroyed() {
    let mut d = third(&[]);
    atk_pos(&mut d, 0, 0, HYPER_HAMMERHEAD);
    atk_pos(&mut d, 1, 0, SUMMONED_SKULL);
    fight(&mut d, 0, 0);
    assert!(in_grave(&d, 0, HYPER_HAMMERHEAD));
    assert_eq!(&d.players[1].hand[..], [SUMMONED_SKULL]);
    // Attacked, too.
    let mut d = third(&[]);
    atk_pos(&mut d, 0, 0, SUMMONED_SKULL);
    atk_pos(&mut d, 1, 0, HYPER_HAMMERHEAD);
    fight(&mut d, 0, 0);
    assert_eq!(&d.players[0].hand[..], [SUMMONED_SKULL]);
}

#[test]
fn getsu_fuhma_and_ryu_kokki_destroy_their_types_after_the_battle() {
    for (card, hit, spared) in [(GETSU_FUHMA, RYU_KOKKI, SUMMONED_SKULL), (RYU_KOKKI, BUSTER_BLADER, HYPER_HAMMERHEAD)] {
        let mut d = third(&[]);
        atk_pos(&mut d, 0, 0, card);
        atk_pos(&mut d, 1, 0, hit);
        fight(&mut d, 0, 0);
        assert!(in_grave(&d, 1, hit), "{card}");
        if card == GETSU_FUHMA {
            // A Fiend is one, too.
            let mut d = third(&[]);
            atk_pos(&mut d, 0, 0, card);
            atk_pos(&mut d, 1, 0, spared);
            fight(&mut d, 0, 0);
            assert!(in_grave(&d, 1, spared));
        }
    }
    let mut d = third(&[]);
    atk_pos(&mut d, 0, 0, GETSU_FUHMA);
    atk_pos(&mut d, 1, 0, BUSTER_BLADER);
    fight(&mut d, 0, 0);
    assert_eq!(monsters(&d, 1), [BUSTER_BLADER]);
}

#[test]
fn black_tyranno_attacks_directly_past_defense_position_monsters_alone() {
    let mut d = third(&[]);
    atk_pos(&mut d, 0, 0, BLACK_TYRANNO);
    def_pos(&mut d, 1, 0, SILVER_FANG);
    to_phase(&mut d, Phase::Battle);
    assert!(attack_options(&d, 0).contains(&AttackTarget::Direct));
    set_trap(&mut d, 1, 0, TRAP_HOLE);
    assert!(!attack_options(&d, 0).contains(&AttackTarget::Direct));
}

#[test]
fn anti_aircraft_flower_tributes_an_insect_for_800() {
    let mut d = duel(&[]);
    atk_pos(&mut d, 0, 0, ANTI_AIRCRAFT_FLOWER);
    assert!(options_at(&d, m(0, 0)).is_empty());
    atk_pos(&mut d, 0, 1, PINCH_HOPPER);
    play(&mut d, m(0, 0), any);
    assert_eq!(lp(&d), [8000, 7200]);
}

#[test]
fn prickle_fairy_guards_insects_and_turns_what_it_battled() {
    let mut d = third(&[]);
    atk_pos(&mut d, 0, 0, BATTLE_OX);
    def_pos(&mut d, 1, 0, PRICKLE_FAIRY);
    atk_pos(&mut d, 1, 1, SKULL_MARK_LADYBUG);
    to_phase(&mut d, Phase::Battle);
    assert_eq!(attack_options(&d, 0), [AttackTarget::Monster(0)]);
    fight(&mut d, 0, 0);
    assert_eq!(d.players[0].monsters[0].as_ref().unwrap().position, Position::FaceUpDefense);
}

#[test]
fn pinch_hopper_brings_an_insect_from_its_owners_field_only() {
    let mut d = duel(&[DARK_HOLE, INSECT_PRINCESS]);
    atk_pos(&mut d, 0, 0, PINCH_HOPPER);
    play(&mut d, CardRef::hand(0, 0), any);
    assert_eq!(monsters(&d, 0), [INSECT_PRINCESS]);
}

#[test]
fn insect_princess_holds_their_insects_in_attack_position_and_grows() {
    let mut d = third(&[]);
    atk_pos(&mut d, 0, 0, INSECT_PRINCESS);
    def_pos(&mut d, 1, 0, PINCH_HOPPER);
    fight(&mut d, 0, 0);
    assert!(in_grave(&d, 1, PINCH_HOPPER));
    assert_eq!(lp(&d), [8000, 7100], "in Attack Position");
    assert_eq!(atk(&d, 0, 0), 2400);
}

#[test]
fn umi_lets_bugroth_attack_directly_and_guards_the_fish() {
    let mut d = third(&[DARK_HOLE]);
    atk_pos(&mut d, 0, 0, AMPHIBIOUS_BUGROTH_MK_3);
    atk_pos(&mut d, 1, 0, TORPEDO_FISH);
    let mut e = d.clone();
    to_phase(&mut e, Phase::Battle);
    assert!(!attack_options(&e, 0).contains(&AttackTarget::Direct));
    field_spell(&mut d, 0, UMI);
    assert_eq!(atk(&d, 0, 0), 1300, "a Machine under Umi");
    let mut e = d.clone();
    play(&mut e, CardRef::hand(0, 0), any);
    assert_eq!(monsters(&e, 1), [TORPEDO_FISH], "unaffected by Dark Hole");
    assert!(monsters(&e, 0).is_empty());
    direct(&mut d, 0);
    assert_eq!(lp(&d)[1], 8000 - 1300);
}

#[test]
fn levia_dragon_daedalus_sends_umi_to_destroy_everything_else() {
    let mut d = duel(&[]);
    atk_pos(&mut d, 0, 0, LEVIA_DRAGON_DAEDALUS);
    field_spell(&mut d, 0, UMI);
    assert!(options_at(&d, m(0, 0)).is_empty(), "nothing else to destroy");
    atk_pos(&mut d, 0, 1, BATTLE_OX);
    atk_pos(&mut d, 1, 0, SUMMONED_SKULL);
    set_trap(&mut d, 1, 0, TRAP_HOLE);
    play(&mut d, m(0, 0), any);
    assert_eq!(monsters(&d, 0), [LEVIA_DRAGON_DAEDALUS]);
    assert!(monsters(&d, 1).is_empty() && d.players[1].spell_traps.iter().all(Option::is_none));
}

#[test]
fn orca_mega_fortress_asks_which_effect_when_both_can_be_used() {
    let mut d = duel(&[]);
    atk_pos(&mut d, 0, 0, ORCA_MEGA_FORTRESS_OF_DARKNESS);
    atk_pos(&mut d, 0, 1, TORPEDO_FISH);
    atk_pos(&mut d, 1, 0, SUMMONED_SKULL);
    set_trap(&mut d, 1, 0, TRAP_HOLE);
    let mut one = d.clone();
    atk_pos(&mut d, 0, 2, CANNONBALL_SPEAR_SHELLFISH);
    // One effect only: straight to its targets.
    play(&mut one, m(0, 0), |t| t == [m(0, 1), m(1, 0)]);
    assert!(in_grave(&one, 1, SUMMONED_SKULL));
    // Both: which one first.
    assert_eq!(options_at(&d, m(0, 0)), [Vec::<CardRef>::new()]);
    d.apply(Action::Activate { source: m(0, 0), targets: vec![] }).unwrap();
    let (_, options) = d.declare_options().expect("asked which");
    assert_eq!(options.len(), 2);
    d.apply(Action::Declare { index: 1 }).unwrap();
    assert!(matches!(d.prompt().kind, PromptKind::ChooseTargets { .. }), "{:?}", d.prompt());
    play(&mut d, m(0, 0), |t| t == [m(0, 2), st(1, 0)]);
    assert!(in_grave(&d, 1, TRAP_HOLE) && in_grave(&d, 0, CANNONBALL_SPEAR_SHELLFISH));
    assert_eq!(monsters(&d, 1), [SUMMONED_SKULL]);
    // Not once a turn: the other one now.
    play(&mut d, m(0, 0), |t| t == [m(0, 1), m(1, 0)]);
    assert!(monsters(&d, 1).is_empty());
}

#[test]
fn mataza_attacks_twice_and_never_changes_hands() {
    let mut d = third(&[]);
    atk_pos(&mut d, 0, 0, MATAZA_THE_ZAPPER);
    direct(&mut d, 0);
    direct(&mut d, 0);
    assert_eq!(lp(&d)[1], 8000 - 2600);
    let mut d = third(&[CHANGE_OF_HEART, SNATCH_STEAL]);
    atk_pos(&mut d, 1, 0, MATAZA_THE_ZAPPER);
    assert!(options_at(&d, CardRef::hand(0, 0)).is_empty() && options_at(&d, CardRef::hand(0, 1)).is_empty());
}

#[test]
fn guardian_angel_joan_gains_the_original_atk() {
    let mut d = third(&[]);
    atk_pos(&mut d, 0, 0, GUARDIAN_ANGEL_JOAN);
    atk_pos(&mut d, 1, 0, SUMMONED_SKULL);
    fight(&mut d, 0, 0);
    assert_eq!(lp(&d), [10500, 7700]);
}

#[test]
fn manju_searches_a_ritual_card() {
    let mut d = duel(&[MANJU_OF_THE_TEN_THOUSAND_HANDS]);
    d.players[0].deck = vec![SILVER_FANG, EARTH_CHANT, SILVER_FANG].into();
    summon(&mut d, vec![]);
    run(&mut d);
    assert_eq!(&d.players[0].hand[..], [EARTH_CHANT]);
}

#[test]
fn invader_of_darkness_stops_the_opponents_quick_play_spells() {
    let mut d = duel(&[MYSTICAL_SPACE_TYPHOON, POT_OF_GREED]);
    up(&mut d, 1, 0, CURSE_OF_DARKNESS);
    assert!(!options_at(&d, CardRef::hand(0, 0)).is_empty());
    atk_pos(&mut d, 1, 0, INVADER_OF_DARKNESS);
    assert!(options_at(&d, CardRef::hand(0, 0)).is_empty());
    assert!(!options_at(&d, CardRef::hand(0, 1)).is_empty());
    d.players[1].monsters[0] = None;
    atk_pos(&mut d, 0, 0, INVADER_OF_DARKNESS);
    assert!(!options_at(&d, CardRef::hand(0, 0)).is_empty(), "its own player may");
}

#[test]
fn gryphons_feather_duster_heals_for_what_it_destroys() {
    let mut d = duel(&[GRYPHONS_FEATHER_DUSTER]);
    set_trap(&mut d, 0, 0, TRAP_HOLE);
    set_trap(&mut d, 0, 1, TRAP_HOLE);
    play(&mut d, CardRef::hand(0, 0), any);
    assert_eq!(lp(&d), [9000, 8000]);
}

#[test]
fn stray_lambs_leave_no_other_summons() {
    let mut d = duel(&[STRAY_LAMBS, SILVER_FANG]);
    play(&mut d, CardRef::hand(0, 0), any);
    assert_eq!(monsters(&d, 0), [LAMB_TOKEN; 2]);
    assert!(!d.legal_actions().iter().any(|a| matches!(a, Action::NormalSummon { .. })));
}

#[test]
fn smashing_ground_destroys_the_highest_def() {
    let mut d = duel(&[SMASHING_GROUND]);
    atk_pos(&mut d, 1, 0, SUMMONED_SKULL);
    atk_pos(&mut d, 1, 1, GIANT_SOLDIER_OF_STONE);
    play(&mut d, CardRef::hand(0, 0), any);
    assert_eq!(monsters(&d, 1), [SUMMONED_SKULL]);
}

#[test]
fn dimension_fusion_brings_back_both_sides_banished_monsters() {
    let mut d = duel(&[DIMENSION_FUSION]);
    d.players[0].banished = vec![SILVER_FANG, BATTLE_OX].into();
    d.players[1].banished = vec![SUMMONED_SKULL].into();
    play(&mut d, CardRef::hand(0, 0), any);
    assert_eq!((monsters(&d, 0).len(), monsters(&d, 1).len()), (2, 1));
    assert_eq!(lp(&d), [6000, 8000]);
    // Theirs alone will do.
    let mut d = duel(&[DIMENSION_FUSION]);
    assert!(options_at(&d, CardRef::hand(0, 0)).is_empty());
    d.players[1].banished = vec![SUMMONED_SKULL].into();
    play(&mut d, CardRef::hand(0, 0), any);
    assert_eq!(monsters(&d, 1), [SUMMONED_SKULL]);
}

#[test]
fn dimension_fusion_brings_back_a_fusion_monster_once_properly_summoned() {
    for proper in [true, false] {
        let mut d = duel(&[DARK_HOLE, DIMENSION_FUSION]);
        atk_pos(&mut d, 0, 0, FLAME_SWORDSMAN);
        d.players[0].monsters[0].as_mut().unwrap().proper = proper;
        d.players[0].banished = vec![SILVER_FANG].into();
        atk_pos(&mut d, 1, 0, BANISHER_OF_THE_LIGHT);
        play(&mut d, CardRef::hand(0, 0), any);
        assert!(banished(&d, 0, FLAME_SWORDSMAN));
        play(&mut d, CardRef::hand(0, 0), any);
        assert_eq!(monsters(&d, 0).contains(&FLAME_SWORDSMAN), proper);
        assert!(monsters(&d, 0).contains(&SILVER_FANG));
    }
}

#[test]
fn dedication_turns_dark_magician_into_dark_magician_of_chaos() {
    let mut d = duel(&[DEDICATION_THROUGH_LIGHT_AND_DARKNESS]);
    d.players[0].deck = vec![SILVER_FANG, DARK_MAGICIAN_OF_CHAOS].into();
    assert!(options_at(&d, CardRef::hand(0, 0)).is_empty());
    atk_pos(&mut d, 0, 0, DARK_MAGICIAN);
    play(&mut d, CardRef::hand(0, 0), any);
    assert_eq!(monsters(&d, 0), [DARK_MAGICIAN_OF_CHAOS]);
}

#[test]
fn salvage_takes_two_weak_water_monsters() {
    let mut d = duel(&[SALVAGE]);
    d.players[0].graveyard = vec![TORPEDO_FISH, LEVIA_DRAGON_DAEDALUS].into();
    assert!(options_at(&d, CardRef::hand(0, 0)).is_empty());
    d.players[0].graveyard = vec![TORPEDO_FISH, DON_TURTLE, LEVIA_DRAGON_DAEDALUS].into();
    play(&mut d, CardRef::hand(0, 0), any);
    assert_eq!(d.players[0].hand.len(), 2);
}

#[test]
fn ultra_evolution_pill_and_multiplication_of_ants() {
    let mut d = duel(&[ULTRA_EVOLUTION_PILL, BLACK_TYRANNO]);
    atk_pos(&mut d, 0, 0, DON_TURTLE);
    play(&mut d, CardRef::hand(0, 0), any);
    assert_eq!(monsters(&d, 0), [BLACK_TYRANNO]);
    let mut d = duel(&[MULTIPLICATION_OF_ANTS]);
    atk_pos(&mut d, 0, 0, PINCH_HOPPER);
    play(&mut d, CardRef::hand(0, 0), any);
    assert_eq!(monsters(&d, 0), [ARMY_ANT_TOKEN; 2]);
}

#[test]
fn earth_chant_takes_exactly_the_level() {
    // Level 6: 3 + 3, not 3 + 4.
    let mut d = duel(&[EARTH_CHANT, PERFORMANCE_OF_SWORD, SILVER_FANG, BATTLE_OX]);
    assert!(options_at(&d, CardRef::hand(0, 0)).is_empty());
    d.players[0].hand = vec![EARTH_CHANT, PERFORMANCE_OF_SWORD, SILVER_FANG, BATTLE_OX, SILVER_FANG].into();
    play(&mut d, CardRef::hand(0, 0), any);
    assert_eq!(monsters(&d, 0), [PERFORMANCE_OF_SWORD]);
    assert_eq!(&d.players[0].hand[..], [BATTLE_OX]);
}

#[test]
fn jade_insect_whistle_stacks_their_deck_with_an_insect() {
    let mut d = duel(&[JADE_INSECT_WHISTLE]);
    d.players[1].deck = vec![PINCH_HOPPER, SILVER_FANG, SILVER_FANG].into();
    play(&mut d, CardRef::hand(0, 0), any);
    assert_eq!(d.players[1].deck.last(), Some(&PINCH_HOPPER));
}

#[test]
fn destruction_ring_burns_both() {
    let mut d = third(&[]);
    set_trap(&mut d, 0, 0, DESTRUCTION_RING);
    atk_pos(&mut d, 0, 0, SILVER_FANG);
    play(&mut d, st(0, 0), any);
    assert_eq!(lp(&d), [7000, 7000]);
}

#[test]
fn fiends_hand_mirror_sends_a_spell_to_another_target() {
    let mut d = third(&[MYSTICAL_SPACE_TYPHOON]);
    set_trap(&mut d, 0, 0, TRAP_HOLE);
    set_trap(&mut d, 1, 0, FIENDS_HAND_MIRROR);
    set_trap(&mut d, 1, 1, DARK_COFFIN);
    start(&mut d, CardRef::hand(0, 0), |t| t == [st(1, 1)]);
    assert!(respond(&mut d, st(1, 0), |t| t == [st(0, 0)]));
    run(&mut d);
    assert!(in_grave(&d, 0, TRAP_HOLE) && !in_grave(&d, 1, DARK_COFFIN));
}

#[test]
fn a_hero_emerges_with_a_random_card_from_the_hand() {
    let (mut came, mut went) = (false, false);
    for seed in 0..12 {
        let mut d = seeded(&[], seed);
        next_turn(&mut d, Phase::Main1);
        d.players[0].hand = vec![POT_OF_GREED, SUMMONED_SKULL].into();
        d.players[1].hand.clear();
        atk_pos(&mut d, 1, 0, SILVER_FANG);
        set_trap(&mut d, 0, 0, A_HERO_EMERGES);
        let mut none = d.clone();
        none.players[0].hand = vec![POT_OF_GREED].into();
        attack(&mut none, 0, AttackTarget::Direct);
        assert!(!respond(&mut none, st(0, 0), any), "no monster in the hand");
        attack(&mut d, 0, AttackTarget::Direct);
        assert!(respond(&mut d, st(0, 0), any));
        run(&mut d);
        let skull = monsters(&d, 0) == [SUMMONED_SKULL];
        assert_ne!(skull, in_grave(&d, 0, POT_OF_GREED));
        assert_eq!(d.players[0].hand.len(), 1);
        came |= skull;
        went |= !skull;
    }
    assert!(came && went);
}

#[test]
fn self_destruct_button_is_a_draw() {
    let mut d = third(&[]);
    set_trap(&mut d, 0, 0, SELF_DESTRUCT_BUTTON);
    d.players[0].lp = 1001;
    assert!(options_at(&d, st(0, 0)).is_empty());
    d.players[0].lp = 1000;
    play(&mut d, st(0, 0), any);
    assert_eq!(lp(&d), [0, 0]);
    assert!(d.is_over());
}

#[test]
fn curse_of_darkness_burns_whoever_activated_a_spell() {
    let mut d = third(&[POT_OF_GREED]);
    up(&mut d, 0, 0, CURSE_OF_DARKNESS);
    play(&mut d, CardRef::hand(0, 0), any);
    assert_eq!(lp(&d), [7000, 8000]);
    // Negated, its activation isn't one.
    let mut d = third(&[POT_OF_GREED]);
    up(&mut d, 0, 0, CURSE_OF_DARKNESS);
    set_trap(&mut d, 1, 0, MAGIC_JAMMER);
    d.players[1].hand = vec![SILVER_FANG].into();
    start(&mut d, CardRef::hand(0, 0), any);
    assert!(respond(&mut d, st(1, 0), any));
    run(&mut d);
    assert_eq!(lp(&d), [8000, 8000]);
}

#[test]
fn begone_knave_returns_a_monster_that_dealt_battle_damage() {
    let mut d = third(&[]);
    up(&mut d, 0, 0, BEGONE_KNAVE);
    atk_pos(&mut d, 0, 0, SILVER_FANG);
    direct(&mut d, 0);
    assert_eq!(&d.players[0].hand[..], [SILVER_FANG]);
}

#[test]
fn dna_transplant_changes_every_face_up_monsters_attribute() {
    let mut d = third(&[]);
    atk_pos(&mut d, 0, 0, SILVER_FANG);
    atk_pos(&mut d, 1, 0, SUMMONED_SKULL);
    set_trap(&mut d, 0, 0, DNA_TRANSPLANT);
    d.apply(Action::Activate { source: st(0, 0), targets: vec![] }).unwrap();
    let (_, options) = d.declare_options().expect("an Attribute");
    let fire = options.iter().position(|o| o.eq_ignore_ascii_case("fire")).unwrap();
    d.apply(Action::Declare { index: fire as u8 }).unwrap();
    run(&mut d);
    for r in [m(0, 0), m(1, 0)] {
        assert!(d.attributes_of(r)[0].eq_ignore_ascii_case("fire"));
    }
}

/// Play DNA Transplant or Scroll of Bewitchment at `at`, declaring `name`.
fn declaring(d: &mut Duel, at: CardRef, target: Option<CardRef>, name: &str) {
    d.apply(Action::Activate { source: at, targets: target.into_iter().collect() }).unwrap();
    while d.declare_options().is_none() {
        d.apply(Action::Pass).unwrap();
    }
    let (_, options) = d.declare_options().unwrap();
    let index = options.iter().position(|o| o.eq_ignore_ascii_case(name)).unwrap() as u8;
    d.apply(Action::Declare { index }).unwrap();
    run(d);
}

#[test]
fn the_last_attribute_given_is_the_one_that_counts() {
    for scroll_last in [true, false] {
        let mut d = third(&[SCROLL_OF_BEWITCHMENT]);
        atk_pos(&mut d, 0, 0, SILVER_FANG);
        atk_pos(&mut d, 1, 0, SUMMONED_SKULL);
        set_trap(&mut d, 0, 0, DNA_TRANSPLANT);
        let scroll = |d: &mut Duel| declaring(d, CardRef::hand(0, 0), Some(m(0, 0)), "water");
        if !scroll_last {
            scroll(&mut d);
        }
        declaring(&mut d, st(0, 0), None, "fire");
        if scroll_last {
            scroll(&mut d);
        }
        let is = |r, name: &str| d.attributes_of(r)[0].eq_ignore_ascii_case(name);
        assert!(is(m(0, 0), if scroll_last { "water" } else { "fire" }), "{scroll_last}");
        assert!(is(m(1, 0), "fire"));
    }
}

#[test]
fn dna_transplant_changes_nothing_before_it_resolves() {
    let mut d = third(&[]);
    atk_pos(&mut d, 0, 0, SILVER_FANG);
    set_trap(&mut d, 0, 0, DNA_TRANSPLANT);
    set_trap(&mut d, 1, 0, MYSTICAL_SPACE_TYPHOON);
    d.apply(Action::Activate { source: st(0, 0), targets: vec![] }).unwrap();
    let (_, options) = d.declare_options().unwrap();
    let index = options.iter().position(|o| o.eq_ignore_ascii_case("fire")).unwrap() as u8;
    d.apply(Action::Declare { index }).unwrap();
    assert!(!d.chain().is_empty(), "the opponent may answer");
    assert!(!d.attributes_of(m(0, 0))[0].eq_ignore_ascii_case("fire"));
}

#[test]
fn a_second_dna_transplant_takes_over() {
    for first in [0, 1] {
        let mut d = third(&[]);
        atk_pos(&mut d, 0, 0, SILVER_FANG);
        for z in 0..2 {
            set_trap(&mut d, 0, z, DNA_TRANSPLANT);
        }
        declaring(&mut d, st(0, first), None, "fire");
        declaring(&mut d, st(0, 1 - first), None, "wind");
        assert!(d.attributes_of(m(0, 0))[0].eq_ignore_ascii_case("wind"));
    }
}

#[test]
fn robbin_zombie_mills_for_battle_damage() {
    let mut d = third(&[]);
    up(&mut d, 0, 0, ROBBIN_ZOMBIE);
    atk_pos(&mut d, 0, 0, SILVER_FANG);
    let deck = d.players[1].deck.len();
    direct(&mut d, 0);
    assert_eq!(d.players[1].deck.len(), deck - 1);
}

#[test]
fn trap_jammer_only_in_the_battle_phase() {
    let mut d = third(&[]);
    atk_pos(&mut d, 0, 0, SILVER_FANG);
    set_trap(&mut d, 0, 0, TRAP_JAMMER);
    set_trap(&mut d, 1, 0, MIRROR_FORCE);
    attack(&mut d, 0, AttackTarget::Direct);
    assert!(respond(&mut d, st(1, 0), any));
    assert!(respond(&mut d, st(0, 0), any));
    run(&mut d);
    assert_eq!(monsters(&d, 0), [SILVER_FANG]);
    assert_eq!(lp(&d)[1], 6800);
}
const MIRROR_FORCE: CardId = 44095762;
const DARK_COFFIN: CardId = 1804528;
const BANISHER_OF_THE_LIGHT: CardId = 61528025; // fairy light l3 100/2000
const SCROLL_OF_BEWITCHMENT: CardId = 10352095;
const MYSTICAL_SPACE_TYPHOON: CardId = 5318639;
