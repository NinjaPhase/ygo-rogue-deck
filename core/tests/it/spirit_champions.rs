//! The Dragon Duel Spirits (`docs/spirit/spirits/`): Blue-Eyes White Dragon,
//! Red-Eyes Black Dragon, Gaia the Dragon Champion and Curse of Dragon, their
//! passives, buffs, and what unlocks the last two.

use super::*;

const ULTIMATE: CardId = 23995346;
const RED_EYES: CardId = 74677422; // L7 2400/2000
const CHICK: CardId = 36262024;
const CHAMPION: CardId = 66889139; // Gaia the Dragon Champion, L7 2600/2100
const GAIA: CardId = 6368038; // Gaia The Fierce Knight, L7 2300/2100

/// [`spirit`], for the Spirit `who` with a focus on `races`.
fn as_who(who: CardId, races: &[&str], ids: &[&str], hand: &[CardId], deck: &[CardId]) -> Duel {
    let (mine, groups) = cards(ids);
    let who = DuelSpirit { card: who, races: races.iter().map(|r| r.to_string()).collect(), groups, ..Default::default() };
    let mut main = vec![FANG; 40 - deck.len()];
    main.extend(deck);
    let cfg = DuelConfig { sigils: [mine, Vec::new()], spirits: [Some(who), None], ..Default::default() };
    let mut d = Duel::new(db(), [main.clone(), main], cfg).unwrap().0;
    to_phase(&mut d, Phase::Main1);
    if deck.is_empty() {
        d.turn = 3;
        d.players[0].hand = hand.to_vec().into();
        d.players[1].hand.clear();
    }
    d
}

fn dragon(who: CardId, ids: &[&str], hand: &[CardId]) -> Duel {
    as_who(who, &["dragon"], ids, hand, &[])
}

fn champion(ids: &[&str], hand: &[CardId]) -> Duel {
    let mut d = as_who(CHAMPION, &["warrior", "dragon"], ids, hand, &[]);
    d.players[0].extra = vec![CHAMPION].into();
    d
}

/// The Tributes of each way to Normal Summon the first card in the hand, and
/// the Spell Counters each removes.
fn ways(d: &Duel) -> Vec<(usize, u32)> {
    let mut out: Vec<_> = d.legal_actions().iter().filter_map(|a| match a { Action::NormalSummon { hand_idx: 0, tributes } => Some((tributes.len(), d.counters_for_tributes(0, a))), _ => None }).collect();
    out.sort_unstable();
    out.dedup();
    out
}

fn set_tributes(d: &Duel) -> Vec<usize> {
    d.legal_actions().iter().filter_map(|a| match a { Action::SetMonster { hand_idx: 0, tributes } => Some(tributes.len()), _ => None }).collect()
}

/// `n` Spell Counters on Curse of Dragon's Spirit, by its passive (sigil 0).
fn stocked(ids: &[&str], hand: &[CardId], n: usize) -> Duel {
    let mut d = dragon(CURSE, ids, hand);
    counters(&mut d, n);
    d.players[1].monsters.iter_mut().for_each(|m| *m = None);
    d.players[1].graveyard.clear();
    assert_eq!(d.spirit_counters(0), n as u32);
    d
}

// --------------------------------------------------- Blue-Eyes White Dragon

#[test]
fn blue_eyes_tributes_one_less() {
    let mut d = dragon(BLUE_EYES, &["burst_of_white"], &[BLUE_EYES]);
    assert!(ways(&d).is_empty());
    place(&mut d, 0, 0, FANG, ATT);
    assert_eq!((ways(&d), set_tributes(&d).len()), (vec![(1, 0)], 0), "a Set takes 2");
    place(&mut d, 0, 1, FANG, ATT);
    assert_eq!(ways(&d), [(1, 0), (2, 0)], "or both");
    d.apply(Action::NormalSummon { hand_idx: 0, tributes: vec![0] }).unwrap();
    run(&mut d);
    assert_eq!(monsters(&d, 0), [BLUE_EYES, FANG]);
    // A Level 5 one still takes its Tribute, and not for the opponent.
    let mut d = dragon(BLUE_EYES, &["burst_of_white"], &[CURSE]);
    assert!(ways(&d).is_empty());
    place(&mut d, 0, 0, FANG, ATT);
    assert_eq!(ways(&d), [(1, 0)]);
    let mut d = dragon(BLUE_EYES, &["burst_of_white"], &[]);
    d.players[1].hand = vec![BLUE_EYES].into();
    place(&mut d, 1, 0, FANG, ATT);
    turn_to(&mut d, 1);
    assert!(!d.legal_actions().iter().any(|a| matches!(a, Action::NormalSummon { tributes, .. } if tributes.len() == 1)));
}

#[test]
fn the_legendary_three_counts_the_copies() {
    let mut d = dragon(BLUE_EYES, &["the_legendary_three"], &[]);
    deck_has(&mut d, &[BLUE_EYES]);
    place(&mut d, 1, 0, FANG, SET);
    assert!(!usable(&d, 0), "none yet");
    d.players[0].hand = vec![BLUE_EYES].into();
    use_sigil(&mut d, 0);
    answering(&mut d, true);
    assert_eq!(d.players[0].hand.iter().filter(|&&c| c == BLUE_EYES).count(), 2);
    deck_has(&mut d, &[BLUE_EYES]);
    assert!(!usable(&d, 0), "once per Duel");
    // One on the field, one in the hand: it can't be targeted.
    let fissure = |mine: &[CardId]| {
        let mut d = dragon(BLUE_EYES, &["the_legendary_three"], mine);
        place(&mut d, 0, 0, BLUE_EYES, ATT);
        place(&mut d, 0, 1, FANG, ATT);
        d.players[1].hand = vec![TRIBUTE_TO_DOOMED, FANG].into();
        turn_to(&mut d, 1);
        options_at(&d, CardRef::hand(1, 0)).into_iter().flatten().filter(|r| r.loc == Location::Monster).collect::<Vec<_>>()
    };
    assert!(fissure(&[]).contains(&mon(0, 0)));
    let with = fissure(&[BLUE_EYES]);
    assert!(!with.contains(&mon(0, 0)) && with.contains(&mon(0, 1)));
    // 3 of them, wherever they are.
    let mut d = dragon(BLUE_EYES, &["the_legendary_three"], &[BLUE_EYES]);
    d.players[0].graveyard = vec![BLUE_EYES].into();
    place(&mut d, 1, 0, FANG, SET);
    place(&mut d, 1, 1, RED_EYES, ATT);
    assert!(!usable(&d, 0));
    place(&mut d, 0, 0, BLUE_EYES, ATT);
    use_sigil(&mut d, 0);
    run(&mut d);
    assert!(monsters(&d, 1).is_empty() && monsters(&d, 0) == [BLUE_EYES]);
    place(&mut d, 1, 0, FANG, ATT);
    assert!(!usable(&d, 0), "once per Duel");
}

const TRIBUTE_TO_DOOMED: CardId = 79759861;

#[test]
fn ultimate_fusion_shuffles_three_back() {
    let mut d = dragon(BLUE_EYES, &["ultimate_fusion"], &[BLUE_EYES]);
    d.players[0].graveyard = vec![BLUE_EYES].into();
    place(&mut d, 0, 0, BLUE_EYES, ATT);
    assert!(!usable(&d, 0), "no Ultimate Dragon");
    d.players[0].extra = vec![CHAMPION, ULTIMATE].into();
    let deck = d.players[0].deck.len();
    use_sigil(&mut d, 0);
    run(&mut d);
    assert_eq!(monsters(&d, 0), [ULTIMATE]);
    assert_eq!((d.players[0].deck.len(), d.players[0].hand.len(), d.players[0].graveyard.len(), d.players[0].extra.len()), (deck + 3, 0, 0, 1));
    // A full field: only one that leaves it makes room.
    let mut d = dragon(BLUE_EYES, &["ultimate_fusion"], &[BLUE_EYES, BLUE_EYES]);
    d.players[0].graveyard = vec![BLUE_EYES].into();
    d.players[0].extra = vec![ULTIMATE].into();
    (0..5).for_each(|z| place(&mut d, 0, z, FANG, ATT));
    assert!(!usable(&d, 0));
    place(&mut d, 0, 2, BLUE_EYES, ATT);
    let all = options_at(&d, sigil(0));
    assert!(!all.is_empty() && all.iter().all(|t| t.contains(&mon(0, 2))), "{all:?}");
    use_sigil(&mut d, 0);
    run(&mut d);
    assert!(monsters(&d, 0).contains(&ULTIMATE));
}

#[test]
fn caged_fury_breathes_from_the_hand() {
    let mut d = dragon(BLUE_EYES, &["breath:1", "caged_fury"], &[BLUE_EYES, RED_EYES]);
    place(&mut d, 1, 0, RED_EYES, ATT);
    place(&mut d, 0, 0, FANG, ATT);
    place(&mut d, 0, 1, FANG, ATT);
    aim(&mut d, 0, vec![mon(1, 0)]);
    run_to_pick(&mut d);
    assert_eq!(picks(&d), [BLUE_EYES]);
    let ev = d.apply(Action::Pick { card: CardRef::hand(0, 0) }).unwrap();
    assert!(ev.iter().any(|e| matches!(e, Event::Revealed { player: 0, card: BLUE_EYES })), "{ev:?}");
    run(&mut d);
    assert!(in_grave(&d, 1, RED_EYES) && d.players[0].hand.len() == 2);
    let summons = |d: &Duel, i: usize| d.legal_actions().iter().any(|a| matches!(a, Action::NormalSummon { hand_idx, .. } if *hand_idx == i));
    assert!(!summons(&d, 0) && summons(&d, 1));
    assert!(d.legal_actions().iter().any(|a| matches!(a, Action::SetMonster { hand_idx: 0, .. })));
    turn_to(&mut d, 1);
    turn_to(&mut d, 0);
    let at = d.players[0].hand.iter().position(|&c| c == BLUE_EYES).unwrap();
    assert!(summons(&d, at), "the next turn it can be");
    // No Special Summon either, and only with Breath's own rules: at Rank I
    // one is enough, at Rank II it adds up.
    let mut d = dragon(BLUE_EYES, &["breath:1", "caged_fury", "manifest:1"], &[BLUE_EYES]);
    place(&mut d, 1, 0, FANG, ATT);
    assert!(usable(&d, 2));
    aim(&mut d, 0, vec![mon(1, 0)]);
    answering(&mut d, true);
    assert!(in_grave(&d, 1, FANG) && !usable(&d, 2));
    let mut d = dragon(BLUE_EYES, &["breath:2", "caged_fury"], &[BLUE_EYES]);
    place(&mut d, 0, 0, SPEAR, ATT);
    place(&mut d, 1, 0, ULTIMATE, ATT);
    aim(&mut d, 0, vec![mon(1, 0)]);
    answering(&mut d, true);
    assert!(in_grave(&d, 1, ULTIMATE), "3000 + 1900 against 3800");
}

// ---------------------------------------------------- Red-Eyes Black Dragon

#[test]
fn red_eyes_burns_instead_of_attacking() {
    let mut d = dragon(RED_EYES, &["black_flame"], &[]);
    place(&mut d, 0, 0, RED_EYES, ATT);
    place(&mut d, 0, 1, CELTIC, ATT);
    assert_eq!(options_at(&d, sigil(0)), [vec![mon(0, 0)]]);
    use_sigil(&mut d, 0);
    run(&mut d);
    assert_eq!(d.players[1].lp, 8000 - 1200);
    assert!(!usable(&d, 0));
    to_battle(&mut d);
    assert!(!can_attack(&d, 0) && can_attack(&d, 1));
    // Not after an attack.
    let mut d = dragon(RED_EYES, &["black_flame"], &[]);
    place(&mut d, 0, 0, RED_EYES, ATT);
    to_battle(&mut d);
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Direct }).unwrap();
    run(&mut d);
    to_phase(&mut d, Phase::Main2);
    assert!(!usable(&d, 0));
}

#[test]
fn hatchery_adds_the_chick() {
    let d = as_who(RED_EYES, &["dragon"], &["hatchery"], &[], &[CHICK]);
    assert!(d.players[0].hand.contains(&CHICK));
    let d = as_who(RED_EYES, &["dragon"], &["hatchery"], &[], &[SPEAR]);
    assert!(!d.players[0].hand.contains(&CHICK));
}

#[test]
fn last_ember_and_hidden_potential() {
    let mut d = dragon(RED_EYES, &["last_ember", "hidden_potential"], &[RAIGEKI]);
    place(&mut d, 0, 0, RED_EYES, ATT);
    place(&mut d, 0, 1, RED_EYES, ATT);
    let fall = |d: &mut Duel, z: usize, yes: bool| {
        place(d, 1, 0, BLUE_EYES, ATT);
        to_battle(d);
        d.apply(Action::Attack { attacker: z, target: AttackTarget::Monster(0) }).unwrap();
        answering(d, yes);
    };
    fall(&mut d, 0, true);
    assert_eq!((d.players[1].lp, atk(&d, 1)), (50_000 - 1200, 2400), "the one there gains nothing");
    fall(&mut d, 1, true);
    assert_eq!(d.players[1].lp, 50_000, "once per turn");
    // The next one has 2 falls behind it.
    turn_to(&mut d, 1);
    turn_to(&mut d, 0);
    d.players[0].hand = vec![RED_EYES, SPEAR].into();
    d.players[1].monsters.iter_mut().for_each(|m| *m = None);
    place(&mut d, 0, 0, FANG, ATT);
    place(&mut d, 0, 1, FANG, ATT);
    d.apply(Action::NormalSummon { hand_idx: 0, tributes: vec![0, 1] }).unwrap();
    run(&mut d);
    assert_eq!(atk(&d, 0), 3400);
}

// ------------------------------------------------- Gaia the Dragon Champion

#[test]
fn gaia_is_fused_from_a_dragon_and_a_warrior() {
    let mut d = champion(&["rider_and_mount"], &[]);
    place(&mut d, 0, 0, PETIT, ATT);
    place(&mut d, 0, 1, CELTIC, ATT);
    assert!(!usable(&d, 0), "Levels 2 and 4");
    place(&mut d, 0, 2, SPEAR, ATT);
    assert_eq!(options_at(&d, sigil(0)), [vec![mon(0, 1), mon(0, 2)]]);
    place(&mut d, 0, 3, SKILLED, ATT);
    place(&mut d, 0, 4, SKILLED, ATT);
    use_sigil(&mut d, 0);
    run(&mut d);
    assert!(monsters(&d, 0).contains(&CHAMPION) && in_grave(&d, 0, SPEAR) && in_grave(&d, 0, CELTIC));
    assert!(!usable(&d, 0));
    // No copy left in the Extra Deck, no Fusion Summon.
    let mut d = champion(&["rider_and_mount"], &[]);
    d.players[0].extra.clear();
    place(&mut d, 0, 1, CELTIC, ATT);
    place(&mut d, 0, 2, SPEAR, ATT);
    assert!(!usable(&d, 0));
}

#[test]
fn a_rider_and_its_dragon_become_gaia() {
    let mut d = champion(&["rider_and_mount", "dragonriders:3"], &[]);
    place(&mut d, 0, 0, SPEAR, ATT);
    place(&mut d, 0, 1, CELTIC, ATT);
    ride(&mut d, 1, &[mon(0, 0), mon(0, 1)]);
    assert_eq!(riders(&d), [CELTIC]);
    let all = options_at(&d, sigil(0));
    assert_eq!(all.len(), 1, "{all:?}");
    use_sigil(&mut d, 0);
    run(&mut d);
    assert_eq!(monsters(&d, 0), [CHAMPION]);
    assert!(in_grave(&d, 0, SPEAR) && in_grave(&d, 0, CELTIC) && riders(&d).is_empty());
    // Not one that rides another.
    let mut d = champion(&["rider_and_mount", "dragonriders:1"], &[]);
    place(&mut d, 0, 0, SPEAR, ATT);
    place(&mut d, 0, 1, CELTIC, ATT);
    ride(&mut d, 1, &[mon(0, 0), mon(0, 1)]);
    place(&mut d, 0, 1, BLUE_EYES, ATT);
    let rider = CardRef::spell_trap(0, d.players[0].spell_traps.iter().position(Option::is_some).unwrap());
    assert!(options_at(&d, sigil(0)).iter().all(|t| !(t.contains(&rider) && t.contains(&mon(0, 1)))));
}

#[test]
fn born_to_ride_seats_a_strong_warrior_anywhere() {
    for with in [false, true] {
        let ids: &[&str] = if with { &["dragonriders:1", "born_to_ride"] } else { &["dragonriders:1"] };
        let mut d = champion(ids, &[]);
        place(&mut d, 0, 0, PETIT, ATT);
        place(&mut d, 0, 1, GAIA, ATT);
        assert_eq!(usable(&d, 0), with);
        if with {
            ride(&mut d, 0, &[mon(0, 0), mon(0, 1)]);
            assert_eq!((riders(&d), atk(&d, 0)), (vec![GAIA], 600 + 1150));
        }
        // A Level 4 one still has to fit.
        let mut d = champion(ids, &[]);
        place(&mut d, 0, 0, PETIT, ATT);
        place(&mut d, 0, 1, CELTIC, ATT);
        assert!(!usable(&d, 0));
    }
}

#[test]
fn spiral_charge_goes_through_the_defense() {
    // What attacks, what is there in Defense Position, and whether it goes on.
    let charge = |mount: CardId, ridden: bool, position: Position| {
        let mut d = champion(&["dragonriders:1", "spiral_charge"], &[]);
        place(&mut d, 0, 0, mount, ATT);
        if ridden {
            place(&mut d, 0, 1, CELTIC, ATT);
            ride(&mut d, 0, &[mon(0, 0), mon(0, 1)]);
        }
        place(&mut d, 1, 0, FANG, position);
        place(&mut d, 1, 1, FANG, position);
        place(&mut d, 1, 2, FANG, position);
        to_battle(&mut d);
        d.apply(Action::Attack { attacker: 0, target: AttackTarget::Monster(0) }).unwrap();
        answering(&mut d, true);
        let again = can_attack(&d, 0);
        if again {
            d.apply(Action::Attack { attacker: 0, target: AttackTarget::Monster(1) }).unwrap();
            answering(&mut d, true);
            assert!(!can_attack(&d, 0), "once per turn");
        }
        again
    };
    assert!(charge(CHAMPION, false, SET) && charge(CURSE, true, SET));
    assert!(!charge(CHAMPION, false, ATT) && !charge(BLUE_EYES, false, SET));
}

#[test]
fn leap_clear_sends_the_rider_instead() {
    for yes in [true, false] {
        let mut d = champion(&["dragonriders:1", "leap_clear"], &[RAIGEKI]);
        place(&mut d, 0, 0, SPEAR, ATT);
        place(&mut d, 0, 1, CELTIC, ATT);
        ride(&mut d, 0, &[mon(0, 0), mon(0, 1)]);
        place(&mut d, 1, 0, BLUE_EYES, ATT);
        to_battle(&mut d);
        d.apply(Action::Attack { attacker: 0, target: AttackTarget::Monster(0) }).unwrap();
        while !matches!(d.prompt().kind, PromptKind::Pick { .. }) {
            d.apply(Action::Pass).unwrap();
        }
        assert_eq!(picks(&d), [CELTIC]);
        let a = if yes { d.legal_actions().into_iter().find(|a| matches!(a, Action::Pick { .. })).unwrap() } else { Action::Pass };
        d.apply(a).unwrap();
        run(&mut d);
        assert_eq!((d.card_at(mon(0, 0)), in_grave(&d, 0, CELTIC)), (yes.then_some(SPEAR), true));
    }
    // Not a card that is no rider.
    let mut d = champion(&["dragonriders:1", "leap_clear"], &[AXE]);
    place(&mut d, 0, 0, SPEAR, ATT);
    activate(&mut d, AXE, vec![mon(0, 0)]);
    run(&mut d);
    place(&mut d, 1, 0, BLUE_EYES, ATT);
    to_battle(&mut d);
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Monster(0) }).unwrap();
    run(&mut d);
    assert!(in_grave(&d, 0, SPEAR));
}

/// He starts in the Extra Deck: Manifest and Loyal Return reach it.
#[test]
fn gaia_comes_from_the_extra_deck_and_goes_back() {
    let mut d = champion(&["manifest:1", "loyal_return"], &[]);
    use_sigil(&mut d, 0);
    run(&mut d);
    assert_eq!(monsters(&d, 0), [CHAMPION]);
    let mut d = champion(&["loyal_return"], &[]);
    d.players[0].extra.clear();
    d.players[0].graveyard = vec![CHAMPION].into();
    to_battle(&mut d);
    while d.phase != Phase::End {
        let a = d.legal_actions().into_iter().find(|a| matches!(a, Action::NextPhase | Action::Pass | Action::Answer { yes: true })).unwrap_or_else(|| d.legal_actions().remove(0));
        d.apply(a).unwrap();
    }
    answering(&mut d, true);
    assert_eq!((d.players[0].extra.len(), d.players[0].graveyard.len()), (1, 0));
}

// ---------------------------------------------------------- Curse of Dragon

#[test]
fn normal_spells_feed_the_curse() {
    let mut d = dragon(CURSE, &["spell_fed_wings"], &[OOKAZI, AXE, OOKAZI, OOKAZI, OOKAZI]);
    place(&mut d, 0, 0, SPEAR, ATT);
    cast(&mut d, OOKAZI);
    assert_eq!(d.spirit_counters(0), 1);
    activate(&mut d, AXE, vec![mon(0, 0)]);
    run(&mut d);
    assert_eq!(d.spirit_counters(0), 1, "an Equip Spell");
    (0..3).for_each(|_| cast(&mut d, OOKAZI));
    assert_eq!(d.spirit_counters(0), 3);
}

#[test]
fn counters_stand_in_for_tributes() {
    let mut d = stocked(&["spell_fed_wings"], &[CURSE], 1);
    assert!(ways(&d).is_empty() && d.uses_spirit_counters(0));
    d = stocked(&["spell_fed_wings"], &[CURSE], 3);
    assert_eq!((ways(&d), set_tributes(&d).len()), (vec![(0, 2)], 0));
    d.apply(Action::NormalSummon { hand_idx: 0, tributes: vec![] }).unwrap();
    run(&mut d);
    assert_eq!((monsters(&d, 0), d.spirit_counters(0)), (vec![CURSE], 1));
    assert_eq!(d.atk(mon(0, d.players[0].monsters.iter().position(Option::is_some).unwrap())), 2000);
    // A Level 7 one: 3 Counters are only one Tribute.
    let mut d = stocked(&["spell_fed_wings"], &[RED_EYES], 3);
    assert!(ways(&d).is_empty());
    place(&mut d, 0, 0, FANG, ATT);
    assert_eq!(ways(&d), [(1, 2)]);
    place(&mut d, 0, 1, FANG, ATT);
    assert_eq!(ways(&d), [(1, 2), (2, 0)]);
    d.apply(Action::NormalSummon { hand_idx: 0, tributes: vec![1] }).unwrap();
    run(&mut d);
    assert_eq!((monsters(&d, 0), d.spirit_counters(0)), (vec![FANG, RED_EYES], 1));
    // Dragons only, and a full field has no room.
    assert!(ways(&stocked(&["spell_fed_wings"], &[DM], 3)).is_empty());
    let mut d = stocked(&["spell_fed_wings"], &[CURSE], 3);
    (0..5).for_each(|z| place(&mut d, 0, z, FANG, ATT));
    assert_eq!(ways(&d), [(1, 0)]);
}

#[test]
fn feeding_time_feeds_the_summoned_dragon() {
    let feed = |by_counters: bool, ids: &[&str]| {
        let mut d = stocked(ids, &[CURSE], 3);
        d.players[0].graveyard = vec![OOKAZI, AXE].into();
        place(&mut d, 0, 4, FANG, ATT);
        d.apply(Action::NormalSummon { hand_idx: 0, tributes: if by_counters { vec![] } else { vec![4] } }).unwrap();
        answering(&mut d, true);
        swallowed(&d, 0)
    };
    let ids = &["spell_fed_wings", "spelleater:1", "feeding_time"];
    assert_eq!(feed(true, ids), [OOKAZI]);
    assert!(feed(false, ids).is_empty() && feed(true, &["spell_fed_wings", "feeding_time"]).is_empty());
}

#[test]
fn second_stomach_holds_two() {
    let mut d = dragon(CURSE, &["spelleater:1", "second_stomach"], &[OOKAZI, OOKAZI]);
    place(&mut d, 0, 0, SPEAR, ATT);
    cast_onto(&mut d, OOKAZI, Some(0));
    turn_to(&mut d, 1);
    turn_to(&mut d, 0);
    cast_onto(&mut d, OOKAZI, Some(0));
    assert_eq!(swallowed(&d, 0), [OOKAZI, OOKAZI]);
    assert_eq!(on_monster(&d, 0), 1, "they share its Spell Counters");
    d.players[0].monsters[0].as_mut().unwrap().spell_counters = 3;
    let lp = d.players[1].lp;
    use_sigil(&mut d, 0);
    run(&mut d);
    assert_eq!((d.players[1].lp, swallowed(&d, 0), on_monster(&d, 0)), (lp - 800, vec![OOKAZI], 0));
    assert!(!usable(&d, 0));
}

/// Hiccup hears each card of a Dragon that held two, once per turn.
#[test]
fn hiccup_with_two_spells() {
    let mut d = dragon(CURSE, &["spelleater:1", "second_stomach", "hiccup"], &[DARK_HOLE]);
    fed(&mut d, 0, OOKAZI, 0);
    turn_to(&mut d, 1);
    turn_to(&mut d, 0);
    give(&mut d, HINOTAMA);
    cast_onto(&mut d, HINOTAMA, Some(0));
    assert_eq!(swallowed(&d, 0).len(), 2);
    let lp = d.players[1].lp;
    let hole = CardRef::hand(0, d.players[0].hand.iter().position(|&c| c == DARK_HOLE).unwrap());
    d.apply(Action::Activate { source: hole, targets: Vec::new() }).unwrap();
    answering(&mut d, true);
    let lost = lp - d.players[1].lp;
    assert!([500, 800].contains(&lost), "{lost}");
}

#[test]
fn never_full_keeps_the_spell_once() {
    for stay in [true, false] {
        let mut d = dragon(CURSE, &["spelleater:1", "never_full"], &[]);
        fed(&mut d, 0, OOKAZI, 3);
        let at = st(0, d.players[0].spell_traps.iter().position(Option::is_some).unwrap());
        let lp = d.players[1].lp;
        aim(&mut d, 0, vec![at]);
        answers(&mut d, &[if stay { "Keep it equipped (once per Duel)" } else { "Send that Spell Card to the GY" }]);
        run(&mut d);
        assert_eq!((d.players[1].lp, swallowed(&d, 0).len(), in_grave(&d, 0, OOKAZI)), (lp - 800, usize::from(stay), !stay));
        if stay {
            assert_eq!(d.card_at(at), Some(OOKAZI));
            // Used up: the next time it goes, with nothing asked.
            turn_to(&mut d, 1);
            turn_to(&mut d, 0);
            d.players[0].monsters[0].as_mut().unwrap().spell_counters = 3;
            aim(&mut d, 0, vec![at]);
            assert!(answers(&mut d, &[]).is_empty());
            run(&mut d);
            assert!(in_grave(&d, 0, OOKAZI) && d.players[1].lp == lp - 1600);
        }
    }
}

// ------------------------------------------------------------------ Unlocks

#[test]
fn what_opens_gaia_and_the_curse() {
    let mut d = warriors(&["dragonriders:1"], &[]);
    place(&mut d, 0, 0, SPEAR, ATT);
    place(&mut d, 0, 1, CELTIC, ATT);
    assert!(d.spirit_deeds(0).is_empty());
    ride(&mut d, 0, &[mon(0, 0), mon(0, 1)]);
    assert_eq!((d.spirit_deeds(0), d.spirit_deeds(1).len()), (vec!["warrior_rode_dragon"], 0));
    // A Spellcaster isn't a Warrior.
    let mut d = spirit(&["dragonriders:1"], &[]);
    place(&mut d, 0, 0, SPEAR, ATT);
    place(&mut d, 0, 1, SKILLED, ATT);
    ride(&mut d, 0, &[mon(0, 0), mon(0, 1)]);
    assert!(d.spirit_deeds(0).is_empty());
    let mut d = spirit(&["spelleater:1"], &[OOKAZI]);
    place(&mut d, 0, 0, SPEAR, ATT);
    cast_onto(&mut d, OOKAZI, None);
    assert!(d.spirit_deeds(0).is_empty());
    give(&mut d, OOKAZI);
    cast_onto(&mut d, OOKAZI, Some(0));
    assert_eq!(d.spirit_deeds(0), ["dragon_swallowed_spell"]);
}

// ----------------------------------------------------- Hidden achievements

const CAPTAIN: CardId = 2460565;
const KNIGHT_CARD: CardId = 10375182; // Command Knight, L4
const POLY: CardId = 24094653;
const THOUSAND: CardId = 41462083;
const TOON_DRAGON: CardId = 53183600;
const TOON_WORLD: CardId = 15259703;
const METAL: CardId = 64335804;
const METALMORPH: CardId = 68540058;
const DARKNESS: CardId = 96561011;
const REBORN: CardId = 83764718;
const MAGICIAN_GIRL: CardId = 38033121;

/// Activate the card in player 0's hand with the first targets it can have.
fn play_card(d: &mut Duel, id: CardId) {
    let source = hand_ref(d, 0, id);
    let targets = options_at(d, source).into_iter().next().expect("it can be used");
    d.apply(Action::Activate { source, targets }).unwrap();
    run(d);
}

#[test]
fn deed_captain_calls_command_knight() {
    let mut d = spirit(&[], &[CAPTAIN, KNIGHT_CARD]);
    summon(&mut d, CAPTAIN);
    run(&mut d);
    assert!(monsters(&d, 0).contains(&KNIGHT_CARD));
    assert_eq!((d.spirit_deeds(0), d.spirit_deeds(1).len()), (vec!["captain_called_knight"], 0));
    // Not another monster, nor Command Knight Summoned otherwise.
    let mut d = spirit(&[], &[CAPTAIN, CELTIC]);
    summon(&mut d, CAPTAIN);
    run(&mut d);
    assert!(monsters(&d, 0).contains(&CELTIC) && d.spirit_deeds(0).is_empty());
    let mut d = spirit(&[], &[KNIGHT_CARD]);
    place(&mut d, 0, 0, CAPTAIN, ATT);
    summon(&mut d, KNIGHT_CARD);
    run(&mut d);
    assert!(monsters(&d, 0).contains(&KNIGHT_CARD) && d.spirit_deeds(0).is_empty());
}

#[test]
fn deed_thousand_dragon_is_fused() {
    let mut d = spirit(&[], &[POLY, BABY, WIZARD]);
    d.players[0].extra = vec![THOUSAND].into();
    play_card(&mut d, POLY);
    assert_eq!((monsters(&d, 0), d.spirit_deeds(0)), (vec![THOUSAND], vec!["thousand_dragon_fused"]));
    // A Thousand Years sends the same two and only Special Summons it.
    let mut d = spirit(&[DRAGON, "a_thousand_years"], &[BABY, WIZARD]);
    d.players[0].extra = vec![THOUSAND].into();
    use_sigil(&mut d, 1);
    upright(&mut d);
    assert_eq!((monsters(&d, 0), d.spirit_deeds(0).len()), (vec![THOUSAND], 0));
}

#[test]
fn deed_toon_dragon_and_the_magicians() {
    let mut d = spirit(&[], &[TOON_WORLD, TOON_DRAGON]);
    place(&mut d, 0, 0, FANG, ATT);
    place(&mut d, 0, 1, FANG, ATT);
    play_card(&mut d, TOON_WORLD);
    assert!(d.spirit_deeds(0).is_empty());
    play_card(&mut d, TOON_DRAGON);
    assert_eq!((monsters(&d, 0), d.spirit_deeds(0)), (vec![TOON_DRAGON], vec!["toon_dragon_summoned"]));
    // At the same time, face-up, on one side.
    let mut st = duel_core::rogue::DuelStats::new(8000);
    let mut d = spirit(&["arcana:2"], &[]);
    place(&mut d, 0, 0, DM, ATT);
    place(&mut d, 1, 0, MAGICIAN_GIRL, ATT);
    st.observe(&d, 0);
    assert!(!st.magicians && st.own_spirit);
    place(&mut d, 0, 1, MAGICIAN_GIRL, SET);
    st.observe(&d, 0);
    assert!(!st.magicians);
    place(&mut d, 0, 1, MAGICIAN_GIRL, ATT);
    st.observe(&d, 0);
    d.players[0].monsters[0] = None;
    st.observe(&d, 0);
    assert!(st.magicians && !st.own_spirit, "the one stays, the other is as last seen");
    assert_eq!((st.group_ranks.get("arcana"), st.most_groups, st.most_top_groups), (Some(&2), 1, 0));
}

#[test]
fn deed_red_eyes_family_reunion() {
    let mut d = spirit(&[], &[RED_EYES, DARKNESS, REBORN]);
    place(&mut d, 0, 0, FANG, ATT);
    place(&mut d, 0, 1, FANG, ATT);
    summon(&mut d, RED_EYES);
    run(&mut d);
    play_card(&mut d, DARKNESS);
    assert_eq!(monsters(&d, 0), [DARKNESS]);
    d.players[0].graveyard = vec![RED_EYES].into();
    play_card(&mut d, REBORN);
    assert!(monsters(&d, 0).contains(&RED_EYES) && d.spirit_deeds(0).is_empty(), "two of the three");
    let z = zone_of(&d, 0, RED_EYES);
    equip(&mut d, 0, 0, METALMORPH, mon(0, z));
    deck_has(&mut d, &[METAL]);
    let a = d.legal_actions().into_iter().find(|a| matches!(a, Action::Activate { source, .. } if d.card_at(*source) == Some(METAL))).expect("from the Deck");
    d.apply(a).unwrap();
    run(&mut d);
    assert!(monsters(&d, 0).contains(&METAL));
    assert_eq!(d.spirit_deeds(0), ["red_eyes_reunion"]);
}

#[test]
fn deed_gaia_rides_and_the_curse_eats() {
    // Another Warrior on Curse of Dragon, then Gaia on another Dragon: no.
    let ridden = |mount: CardId, rider: CardId| {
        let mut d = warriors(&["dragonriders:1"], &[]);
        place(&mut d, 0, 0, mount, ATT);
        place(&mut d, 0, 1, rider, ATT);
        ride(&mut d, 0, &[mon(0, 0), mon(0, 1)]);
        d.spirit_deeds(0)
    };
    assert_eq!(ridden(CURSE, GAIA), ["warrior_rode_dragon", "gaia_rode_curse"]);
    assert_eq!(ridden(CURSE, CELTIC), ["warrior_rode_dragon"]);
    assert_eq!(ridden(BLUE_EYES, GAIA), ["warrior_rode_dragon"]);
    let eaten = |host: CardId| {
        let mut d = spirit(&["spelleater:1"], &[POLY, BABY, WIZARD]);
        d.players[0].extra = vec![THOUSAND].into();
        place(&mut d, 0, 0, host, ATT);
        let source = hand_ref(&d, 0, POLY);
        let targets = options_at(&d, source).remove(0);
        d.apply(Action::Activate { source, targets }).unwrap();
        run_to_pick(&mut d);
        d.apply(Action::Pick { card: mon(0, 0) }).unwrap();
        run(&mut d);
        d.spirit_deeds(0).contains(&"curse_ate_polymerization")
    };
    assert!(eaten(CURSE) && !eaten(SPEAR));
}
