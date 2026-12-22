//! Sigils whose ATK/DEF boost counts something, holds only while something
//! is true, or comes with a lasting rule (`core/scripts/rogue/*/counted.ygo`,
//! `conditional.ygo`, `rules.ygo`).

use duel_core::state::FieldCard;
use duel_core::*;

use crate::common::*;

const SILVER_FANG: CardId = 90357090; // EARTH beast L3 1200/800
const CELTIC: CardId = 91152256; // EARTH warrior L4 1400/1200
const AXE_RAIDER: CardId = 48305365; // EARTH warrior L4 1700/1150
const SKULL: CardId = 70781052; // Summoned Skull, DARK fiend L6 2500/1200, an "Archfiend" card
const BEWD: CardId = 89631139; // LIGHT dragon L8 3000/2500
const DARK_MAGICIAN: CardId = 46986414;
const BABY_DRAGON: CardId = 88819587; // WIND dragon L3 1200/700
const THUNDER_KID: CardId = 15510988; // thunder 700/600
const THUNDER_DRAGON: CardId = 31786629; // thunder 1600/1500
const HARPIE_GIRL: CardId = 34100324; // 500/500
const MAN_EATER_BUG: CardId = 54652250; // an Effect Monster L2 450/600
const X_HEAD: CardId = 62651957; // 1800/1500
const Y_HEAD: CardId = 65622692; // a Union Monster
const DON_ZALOOG: CardId = 76922029; // 1400/1500
const CLIFF: CardId = 6967870; // Dark Scorpion - Cliff the Trap Remover 1200/1000
const TERRORKING: CardId = 35975813; // 2000/1500
const AMAZONESS_FIGHTER: CardId = 55821894; // 1500/1300
const LIBRARY: CardId = 70791313; // Royal Magical Library 0/2000
const MST: CardId = 5318639;
const DARK_HOLE: CardId = 53129443;
const RAIGEKI: CardId = 12580477;
const NECROVALLEY: CardId = 47355498;
const SOLEMN_WISHES: CardId = 35346968;

const ATT: Position = Position::FaceUpAttack;
const DEF: Position = Position::FaceUpDefense;
const SET: Position = Position::FaceDownDefense;

/// Player 0 with those sigils and monsters, neither with a hand.
fn board(sigils: &[&str], mine: &[CardId]) -> Duel {
    let mut d = sigil_duel(sigils, &[]);
    d.players[0].hand.clear();
    d.players[1].hand.clear();
    for (z, &id) in mine.iter().enumerate() {
        place(&mut d, 0, z, id, ATT);
    }
    d
}

fn grave(d: &mut Duel, p: PlayerId, ids: &[CardId]) {
    d.players[p].graveyard = ids.to_vec().into();
}

/// What the sigil adds to player 0's monster in zone 0 (1200/800).
fn gain(d: &Duel) -> (i32, i32) {
    let (a, b) = stats(d, 0, 0);
    (a - 1200, b - 800)
}

// ---------------------------------------------------------------- counted

#[test]
fn boosts_for_each_card_in_the_grave_up_to_a_maximum() {
    let mut d = board(&["grave_lantern"], &[SILVER_FANG]);
    grave(&mut d, 0, &[CELTIC, MAN_EATER_BUG, MST]);
    grave(&mut d, 1, &[CELTIC]);
    assert_eq!(gain(&d), (0, 200));
    grave(&mut d, 0, &[CELTIC; 8]);
    assert_eq!(gain(&d), (0, 800));
    grave(&mut d, 0, &[CELTIC; 12]);
    assert_eq!(gain(&d), (0, 800));

    let mut d = board(&["commoners_epitaph"], &[SILVER_FANG]);
    grave(&mut d, 0, &[CELTIC, MAN_EATER_BUG, MST, SKULL]);
    assert_eq!(gain(&d), (150, 0));
    grave(&mut d, 0, &[CELTIC; 9]);
    assert_eq!(gain(&d), (600, 0));
    // Two copies: each up to its own maximum.
    let mut d = board(&["commoners_epitaph", "commoners_epitaph"], &[SILVER_FANG]);
    grave(&mut d, 0, &[CELTIC; 9]);
    assert_eq!(gain(&d), (1200, 0));
}

#[test]
fn boosts_for_each_different_type_or_attribute() {
    // Beast, Warrior, Warrior, Dragon; the face-down Fiend doesn't count.
    let mut d = board(&["prismatic_menagerie"], &[SILVER_FANG, CELTIC, AXE_RAIDER, BEWD]);
    place(&mut d, 0, 4, SKULL, SET);
    place(&mut d, 1, 0, SKULL, ATT);
    assert_eq!(gain(&d), (300, 0));
    // EARTH, EARTH, LIGHT, WIND.
    let d = board(&["four_elements"], &[SILVER_FANG, CELTIC, BEWD, BABY_DRAGON]);
    assert_eq!(gain(&d), (600, 600));
}

#[test]
fn chaos_orb_boosts_light_and_dark() {
    let d = board(&["chaos_orb"], &[BEWD, SKULL, SILVER_FANG]);
    assert_eq!(stats(&d, 0, 0), (3400, 2900));
    assert_eq!(stats(&d, 0, 1), (2900, 1600));
    assert_eq!(stats(&d, 0, 2), (1200, 800), "EARTH");
}

#[test]
fn boosts_for_cards_on_the_field_or_banished() {
    let mut d = board(&["arcane_resonance"], &[SILVER_FANG]);
    up(&mut d, 0, 0, SOLEMN_WISHES);
    up(&mut d, 1, 0, SOLEMN_WISHES);
    set_trap(&mut d, 1, 1, MST);
    d.players[1].field_zone = Some(FieldCard::new(NECROVALLEY, ATT, 0));
    assert_eq!(gain(&d), (300, 0));

    let mut d = board(&["exile_standard"], &[SILVER_FANG]);
    d.players[0].banished = vec![CELTIC, MST].into();
    d.players[1].banished = vec![CELTIC, CELTIC].into();
    assert_eq!(gain(&d), (150, 0));

    let mut d = board(&["counterweight"], &[SILVER_FANG, LIBRARY, LIBRARY]);
    place(&mut d, 1, 0, LIBRARY, ATT);
    for (p, z, n) in [(0, 1, 2), (0, 2, 3), (1, 0, 3)] {
        d.players[p].monsters[z].as_mut().unwrap().spell_counters = n;
    }
    assert_eq!(gain(&d), (500, 0));
}

#[test]
fn boosts_for_each_other_monster_like_it() {
    // The others of the boosted monster's own Type.
    let mut d = board(&["kindred_bond"], &[SILVER_FANG, CELTIC, AXE_RAIDER, CELTIC]);
    place(&mut d, 1, 0, SILVER_FANG, ATT);
    assert_eq!(gain(&d), (0, 0));
    assert_eq!(stats(&d, 0, 1), (1600, 1400));

    let mut d = board(&["overcharge"], &[THUNDER_KID, THUNDER_DRAGON, SILVER_FANG]);
    place(&mut d, 1, 0, THUNDER_KID, ATT);
    assert_eq!((atk(&d, 0, 0), atk(&d, 0, 1), atk(&d, 0, 2), atk(&d, 1, 0)), (900, 1800, 1200, 700));
}

#[test]
fn boosts_for_each_monster_of_an_archetype_on_the_field() {
    let mut d = board(&["harpies_of_a_feather"], &[HARPIE_GIRL, HARPIE_GIRL, SILVER_FANG]);
    place(&mut d, 1, 0, HARPIE_GIRL, ATT);
    assert_eq!((atk(&d, 0, 0), atk(&d, 0, 2), atk(&d, 1, 0)), (1100, 1200, 500));

    let mut d = board(&["dark_scorpion_squad"], &[DON_ZALOOG, CLIFF, SILVER_FANG]);
    grave(&mut d, 0, &[DON_ZALOOG, CELTIC]);
    grave(&mut d, 1, &[DON_ZALOOG]);
    assert_eq!((atk(&d, 0, 0), atk(&d, 0, 1), atk(&d, 0, 2)), (2000, 1800, 1200));

    // Summoned Skull is an "Archfiend" card.
    let mut d = board(&["all_for_one_terrorking"], &[TERRORKING, SKULL]);
    place(&mut d, 1, 0, SKULL, ATT);
    assert_eq!((atk(&d, 0, 0), atk(&d, 0, 1)), (3000, 2500));
}

#[test]
fn unionize_counts_the_unions_on_each_monster() {
    let mut d = board(&["unionize"], &[X_HEAD, X_HEAD]);
    let mut y = FieldCard::new(Y_HEAD, ATT, 0);
    y.equipped_to = d.tracked(CardRef::monster(0, 0));
    d.players[0].spell_traps[0] = Some(y);
    let plain = {
        let mut p = board(&[], &[X_HEAD, X_HEAD]);
        let mut y = FieldCard::new(Y_HEAD, ATT, 0);
        y.equipped_to = p.tracked(CardRef::monster(0, 0));
        p.players[0].spell_traps[0] = Some(y);
        atk(&p, 0, 0)
    };
    assert_eq!((atk(&d, 0, 0), atk(&d, 0, 1)), (plain + 300, 1800));
}

#[test]
fn magician_staff_gives_dark_magicians_300_more() {
    let d = board(&["magician_staff"], &[DARK_MAGICIAN, LIBRARY, CELTIC]);
    assert_eq!((atk(&d, 0, 0), atk(&d, 0, 1), atk(&d, 0, 2)), (3100, 300, 1400));
}

// ------------------------------------------------------------ conditional

#[test]
fn boosts_while_something_is_true() {
    let mut d = board(&["last_word"], &[SILVER_FANG]);
    assert_eq!(gain(&d), (700, 0));
    d.players[0].hand = vec![CELTIC].into();
    assert_eq!(gain(&d), (0, 0));

    assert_eq!(gain(&board(&["lone_champion"], &[SILVER_FANG])), (200, 0));
    let mut d = board(&["lone_champion"], &[SILVER_FANG]);
    place(&mut d, 0, 1, CELTIC, SET);
    assert_eq!(gain(&d), (0, 0));

    let mut d = board(&["eclipse_locket"], &[SILVER_FANG]);
    grave(&mut d, 0, &[BEWD]);
    assert_eq!(gain(&d), (0, 0));
    grave(&mut d, 0, &[BEWD, SKULL]);
    assert_eq!(gain(&d), (350, 350));

    let mut d = board(&["sun_and_moon_dial"], &[SILVER_FANG]);
    assert_eq!(gain(&d), (200, 0));
    next_turn(&mut d, Phase::Main1);
    assert_eq!(gain(&d), (0, 200));

    // Both: less LP, and fewer monsters.
    let mut d = board(&["underdogs_emblem"], &[SILVER_FANG]);
    d.players[0].lp = 5000;
    assert_eq!(gain(&d), (0, 0));
    place(&mut d, 1, 0, CELTIC, ATT);
    place(&mut d, 1, 1, CELTIC, SET);
    assert_eq!(gain(&d), (900, 0));
    d.players[0].lp = 8000;
    assert_eq!(gain(&d), (0, 0));

    assert_eq!(gain(&board(&["twin_banner"], &[SILVER_FANG, CELTIC])), (200, 200));
    assert_eq!(gain(&board(&["twin_banner"], &[SILVER_FANG, SILVER_FANG])), (0, 0));
    assert_eq!(gain(&board(&["twin_banner"], &[SILVER_FANG, CELTIC, BEWD])), (0, 0));
    let mut d = board(&["twin_banner"], &[SILVER_FANG, CELTIC]);
    place(&mut d, 0, 2, CELTIC, SET);
    assert_eq!(gain(&d), (0, 0));

    let mut d = board(&["rallying_banner"], &[SILVER_FANG, CELTIC]);
    assert_eq!((gain(&d), stats(&d, 0, 1)), ((0, 0), (1900, 1700)));
    d.players[0].lp = 7000;
    assert_eq!((gain(&d), stats(&d, 0, 1)), ((700, 0), (2600, 1700)));
}

#[test]
fn cursed_boosts_have_their_price() {
    let two = |s: &str, a: CardId, b: CardId| {
        let d = board(&[s], &[a, b]);
        (stats(&d, 0, 0), stats(&d, 0, 1))
    };
    assert_eq!(two("ashen_nursery", SILVER_FANG, SKULL), ((1900, 800), (1800, 1200)));
    assert_eq!(two("giants_oath", CELTIC, SKULL), ((1100, 1200), (3300, 1200)));
    assert_eq!(two("commoners_chain", CELTIC, MAN_EATER_BUG), ((1700, 1500), (250, 400)));
    assert_eq!(gain(&board(&["solitary_tyrant"], &[SILVER_FANG])), (600, 0));
    assert_eq!(gain(&board(&["solitary_tyrant"], &[SILVER_FANG, CELTIC])), (-400, 0));
    let mut d = board(&["nocturnal_guard"], &[SILVER_FANG]);
    assert_eq!(gain(&d), (-300, 0));
    next_turn(&mut d, Phase::Main1);
    assert_eq!(gain(&d), (0, 600));
}

// ------------------------------------------------------------------ rules

#[test]
fn sigils_that_let_monsters_attack_directly() {
    for (sigil, id, direct) in [("reckless_spear", CELTIC, true), ("don_zaloogs_hideout", DON_ZALOOG, true), ("don_zaloogs_hideout", CELTIC, false)] {
        let mut d = board(&[sigil], &[id]);
        place(&mut d, 1, 0, BEWD, ATT);
        to_phase(&mut d, Phase::Battle);
        assert_eq!(attack_options(&d, 0).contains(&AttackTarget::Direct), direct, "{sigil} {id}");
    }
    assert_eq!(atk(&board(&["reckless_spear"], &[CELTIC]), 0, 0), 700);
}

#[test]
fn amazoness_village_gives_piercing() {
    let mut d = board(&["amazoness_village"], &[AMAZONESS_FIGHTER]);
    place(&mut d, 1, 0, SILVER_FANG, DEF);
    to_phase(&mut d, Phase::Battle);
    attack_monster(&mut d, 0, 0);
    run(&mut d);
    assert_eq!(d.players[1].lp, 8000 - (2300 - 800));
}

#[test]
fn giant_killers_cradle_saves_low_levels_from_high_ones() {
    for (attacker, survives) in [(BEWD, true), (CELTIC, false)] {
        let mut d = sigil_duel(&[], &["giant_killers_cradle"]);
        place(&mut d, 0, 0, attacker, ATT);
        // 450 + 1000 ATK, but its DEF is 600.
        place(&mut d, 1, 0, MAN_EATER_BUG, DEF);
        to_phase(&mut d, Phase::Battle);
        attack_monster(&mut d, 0, 0);
        run(&mut d);
        assert_eq!(monster(&d, 1, 0).is_some(), survives);
    }
}

#[test]
fn commoners_crown_saves_normal_monsters_from_the_opponents_effects() {
    let mut d = sigil_duel(&[], &["commoners_crown"]);
    place(&mut d, 1, 0, CELTIC, ATT);
    place(&mut d, 1, 1, MAN_EATER_BUG, ATT);
    d.players[0].hand = vec![RAIGEKI].into();
    activate(&mut d, RAIGEKI, vec![]);
    run(&mut d);
    assert_eq!(monsters(&d, 1), [CELTIC]);
    assert_eq!(stats(&d, 1, 0), (2400, 2200));
    // Their own effect does destroy it.
    let mut d = board(&["commoners_crown"], &[CELTIC]);
    d.players[0].hand = vec![DARK_HOLE].into();
    activate(&mut d, DARK_HOLE, vec![]);
    run(&mut d);
    assert!(monsters(&d, 0).is_empty());
}

#[test]
fn tyrants_throne_helps_a_monster_alone() {
    let mut d = board(&["tyrants_throne"], &[SKULL]);
    place(&mut d, 1, 0, CELTIC, ATT);
    place(&mut d, 1, 1, CELTIC, ATT);
    assert_eq!(atk(&d, 0, 0), 3700);
    to_phase(&mut d, Phase::Battle);
    attack_monster(&mut d, 0, 0);
    run(&mut d);
    attack_monster(&mut d, 0, 1);
    run(&mut d);
    assert!(attack_options(&d, 0).is_empty());

    for (more, left) in [(false, 1), (true, 0)] {
        let mut d = sigil_duel(&[], &["tyrants_throne"]);
        place(&mut d, 1, 0, SKULL, ATT);
        if more {
            place(&mut d, 1, 1, CELTIC, ATT);
        }
        d.players[0].hand = vec![RAIGEKI].into();
        // With nothing it can affect, it can't be activated either.
        if !options_at(&d, CardRef::hand(0, 0)).is_empty() {
            activate(&mut d, RAIGEKI, vec![]);
            run(&mut d);
        }
        assert_eq!(monsters(&d, 1).len(), left);
    }
}

#[test]
fn warriors_vow_keeps_attack_position() {
    let can = |sigils: &[&str], pos: Position| {
        let mut d = board(sigils, &[]);
        place(&mut d, 0, 0, CELTIC, pos);
        d.legal_actions().contains(&Action::ChangePosition { zone: 0 })
    };
    assert!(can(&[], ATT));
    assert!(!can(&["warriors_vow"], ATT));
    assert!(can(&["warriors_vow"], DEF));
}

// --------------------------------------------------------------- triggers

#[test]
fn storm_conduit_summons_a_thunder_monster_once_per_turn() {
    let mut d = board(&["storm_conduit"], &[THUNDER_KID, THUNDER_KID]);
    place(&mut d, 1, 0, THUNDER_KID, ATT);
    assert_eq!((atk(&d, 0, 0), atk(&d, 1, 0)), (700 + 600 + 600, 700));
    d.players[0].deck = vec![SILVER_FANG, THUNDER_DRAGON, THUNDER_DRAGON, SILVER_FANG].into();
    d.players[0].hand = vec![DARK_HOLE].into();
    activate(&mut d, DARK_HOLE, vec![]);
    run(&mut d);
    assert_eq!(monsters(&d, 0), [THUNDER_DRAGON]);
    // Not for another Type.
    let mut d = board(&["storm_conduit"], &[CELTIC]);
    d.players[0].deck = vec![SILVER_FANG, THUNDER_DRAGON].into();
    d.players[0].hand = vec![DARK_HOLE].into();
    activate(&mut d, DARK_HOLE, vec![]);
    run(&mut d);
    assert!(monsters(&d, 0).is_empty());
}

#[test]
fn spell_counter_engine_places_up_to_2() {
    let mut d = board(&["spell_counter_engine"], &[LIBRARY]);
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main1);
    assert_eq!(d.players[0].monsters[0].as_ref().unwrap().spell_counters, 2);
    assert_eq!(atk(&d, 0, 0), 400);
}

/// The hand's preview of a monster counts it as if it were on the field.
#[test]
fn the_preview_shows_counted_and_conditional_boosts() {
    let mut d = board(&["kindred_bond", "lone_champion"], &[]);
    assert_eq!(d.preview_stats(0, CELTIC), Some((1600, 1200)));
    place(&mut d, 0, 0, AXE_RAIDER, ATT);
    assert_eq!(d.preview_stats(0, CELTIC), Some((1500, 1300)));
}
