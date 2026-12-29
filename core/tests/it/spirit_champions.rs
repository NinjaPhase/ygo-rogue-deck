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

const BLS: CardId = 5405694; // Black Luster Soldier, warrior ritual L8 3000/2500
const BL_RITUAL: CardId = 55761792;
const ENVOY: CardId = 72989439;
const DARK_BLADE: CardId = 11321183; // warrior L4 1800
const PITCH_DARK: CardId = 47415292; // dragon L3
const BLADE_KNIGHT: CardId = 86805855; // Dark Blade the Dragon Knight, warrior fusion L6 2200

/// His passive (sigil 0) and Dragonriders at Rank `rank` (sigil 1).
fn rides(rank: u32, more: &[&str], hand: &[CardId]) -> Duel {
    let group = format!("dragonriders:{rank}");
    champion(&[&["rider_and_mount", group.as_str()], more].concat(), hand)
}

fn summons_of(d: &Duel, idx: usize) -> (bool, bool) {
    let all = d.legal_actions();
    (all.iter().any(|a| matches!(a, Action::NormalSummon { hand_idx, .. } if *hand_idx == idx)), all.iter().any(|a| matches!(a, Action::SetMonster { hand_idx, .. } if *hand_idx == idx)))
}

/// His Spirit counts as 2 Dragonriders sigils: Stirrups makes 3.
#[test]
fn gaia_starts_with_dragonriders_at_rank_two() {
    let data = spirit_data();
    let c = data.character("gaia_the_dragon_champion").unwrap();
    let relic = c.loadouts[0].relic.clone();
    let passive = c.spirit.as_ref().unwrap().passive.clone();
    let rank = |ids: &[&str]| data.group_ranks(&ids.iter().map(|s| s.to_string()).collect::<Vec<_>>()).iter().find(|g| g.group.id == "dragonriders").map(|g| (g.count, g.rank));
    assert_eq!(relic, "stirrups");
    assert_eq!((rank(&[&passive]), rank(&[&passive, &relic]), rank(&[&passive, &relic, "reins"])), (Some((2, 1)), Some((3, 2)), Some((4, 3))));
}

#[test]
fn gaias_warriors_are_set_but_never_summoned() {
    let mut d = rides(2, &[], &[CELTIC, SPEAR, REBORN]);
    d.players[0].graveyard = vec![CELTIC].into();
    assert_eq!((summons_of(&d, 0), summons_of(&d, 1)), ((false, true), (true, true)));
    // No Flip Summon.
    place(&mut d, 0, 0, CELTIC, SET);
    place(&mut d, 0, 1, FANG, SET);
    let flips: Vec<usize> = d.legal_actions().iter().filter_map(|a| if let Action::FlipSummon { zone } = a { Some(*zone) } else { None }).collect();
    assert_eq!(flips, [1]);
    // No Special Summon: "Monster Reborn" finds nothing, then only the Dragon.
    let reborn = |d: &Duel| d.legal_actions().iter().filter(|a| matches!(a, Action::Activate { source, .. } if *source == CardRef::hand(0, 2))).count();
    assert_eq!(reborn(&d), 0);
    d.players[0].graveyard = vec![CELTIC, SPEAR].into();
    assert!(reborn(&d) > 0);
    // Nor by its own procedure.
    let mut d = rides(2, &[], &[ENVOY]);
    d.players[0].graveyard = vec![BLUE_EYES, CURSE].into();
    assert!(!d.legal_actions().iter().any(|a| matches!(a, Action::Activate { source, .. } if *source == CardRef::hand(0, 0))));
    // Another Spirit's are Summoned.
    let mut d = champion(&["dragonriders:2"], &[CELTIC, ENVOY]);
    d.players[0].graveyard = vec![BLUE_EYES, CURSE].into();
    assert!(summons_of(&d, 0).0 && d.legal_actions().iter().any(|a| matches!(a, Action::Activate { source, .. } if *source == CardRef::hand(0, 1))));
}

#[test]
fn gaias_big_warriors_take_a_tribute_from_the_hand() {
    // A Level 4 one takes none.
    let mut d = rides(2, &[], &[CELTIC]);
    place(&mut d, 0, 0, SPEAR, ATT);
    ride(&mut d, 1, &[mon(0, 0), CardRef::hand(0, 0)]);
    assert_eq!((riders(&d), atk(&d, 0)), (vec![CELTIC], 1900 + 700));
    // The Fierce Knight: not without one; the Dragon itself is none.
    let mut d = rides(2, &[], &[GAIA]);
    place(&mut d, 0, 0, CURSE, ATT);
    assert!(!usable(&d, 1));
    // A Set Warrior will do, and the player picks.
    place(&mut d, 0, 1, CELTIC, SET);
    place(&mut d, 0, 2, FANG, ATT);
    use_sigil_to_pick(&mut d, 1);
    pick(&mut d, mon(0, 0));
    pick(&mut d, CardRef::hand(0, 0));
    assert_eq!(picks(&d), [CELTIC, FANG]);
    pick(&mut d, mon(0, 1));
    run(&mut d);
    assert_eq!((riders(&d), atk(&d, 0), monsters(&d, 0).len()), (vec![GAIA], 3150, 2));
    assert!(in_grave(&d, 0, CELTIC) && !d.players[0].normal_summoned_this_turn);
    // Other Spirits' riders take none.
    let mut d = champion(&["dragonriders:2"], &[GAIA]);
    place(&mut d, 0, 0, CURSE, ATT);
    assert!(usable(&d, 0));
}

/// Pass the windows, using what triggered, until a battle position (or anything else) is asked.
fn to_position(d: &mut Duel) {
    loop {
        match d.prompt().kind {
            PromptKind::Window { .. } => d.apply(Action::Pass).unwrap(),
            PromptKind::ChooseTargets { source } => d.apply(Action::Activate { source, targets: vec![] }).unwrap(),
            _ => return,
        };
    }
}

/// Dragons carry riders; they never ride one another.
#[test]
fn gaias_dragons_never_ride() {
    let mut d = rides(2, &[], &[SPEAR]);
    place(&mut d, 0, 0, SPEAR, ATT);
    place(&mut d, 0, 1, SPEAR, ATT);
    assert!(!usable(&d, 1) && d.mounts_for(0, CardRef::hand(0, 0)).is_empty());
    // Only the Warrior is offered; for a Spirit without the rule, a Dragon
    // rides too.
    d.players[0].hand = vec![SPEAR, CELTIC].into();
    assert_eq!(d.mounts_for(0, CardRef::hand(0, 1)), [mon(0, 0), mon(0, 1)]);
    assert!(d.mounts_for(0, CardRef::hand(0, 0)).is_empty() && usable(&d, 1));
    let mut d = champion(&["dragonriders:2"], &[SPEAR]);
    place(&mut d, 0, 0, SPEAR, ATT);
    assert_eq!(d.mounts_for(0, CardRef::hand(0, 0)), [mon(0, 0)]);
}

#[test]
fn the_fierce_knight_on_curse_of_dragon_becomes_gaia() {
    let mut d = rides(2, &[], &[GAIA]);
    place(&mut d, 0, 0, CURSE, ATT);
    place(&mut d, 0, 1, FANG, ATT);
    assert!(!usable(&d, 0));
    ride(&mut d, 1, &[mon(0, 0), CardRef::hand(0, 0), mon(0, 1)]);
    assert_eq!(options_at(&d, sigil(0)).len(), 1);
    use_sigil(&mut d, 0);
    to_position(&mut d);
    // Its player picks the battle position.
    assert!(matches!(d.prompt().kind, PromptKind::ChoosePosition { monster: CHAMPION, .. }));
    d.apply(Action::ChoosePosition { defense: true }).unwrap();
    run(&mut d);
    assert_eq!(monsters(&d, 0), [CHAMPION]);
    let z = d.players[0].monsters.iter().position(Option::is_some).unwrap();
    assert_eq!((atk(&d, z), d.def(mon(0, z))), (3150, 2100));
    assert!(in_grave(&d, 0, CURSE) && in_grave(&d, 0, GAIA) && riders(&d).is_empty() && !usable(&d, 0));
    // Not another pair, nor side by side, nor with none in the Extra Deck.
    let mut d = rides(1, &[], &[]);
    place(&mut d, 0, 0, CURSE, ATT);
    place(&mut d, 0, 1, GAIA, ATT);
    assert!(!usable(&d, 0));
    d.players[0].extra.clear();
    ride(&mut d, 1, &[mon(0, 0), mon(0, 1)]);
    assert!(!usable(&d, 0));
    let mut d = rides(1, &[], &[]);
    place(&mut d, 0, 0, SPEAR, ATT);
    place(&mut d, 0, 1, CELTIC, ATT);
    ride(&mut d, 1, &[mon(0, 0), mon(0, 1)]);
    assert!(!usable(&d, 0));
}

/// Rank III is the one way they are Summoned: also a Ritual Monster that
/// rode instead of being Summoned.
#[test]
fn gaias_warriors_jump_off_at_rank_three() {
    for (rank, on_foot) in [(2, false), (3, true)] {
        let mut d = rides(rank, &[], &[CELTIC, RAIGEKI]);
        place(&mut d, 0, 0, SPEAR, ATT);
        ride(&mut d, 1, &[mon(0, 0), CardRef::hand(0, 0)]);
        place(&mut d, 1, 0, BLUE_EYES, ATT);
        to_battle(&mut d);
        d.apply(Action::Attack { attacker: 0, target: AttackTarget::Monster(0) }).unwrap();
        playing_out(&mut d, true);
        assert_eq!((monsters(&d, 0), in_grave(&d, 0, CELTIC)), (if on_foot { vec![CELTIC] } else { vec![] }, !on_foot));
    }
}

#[test]
fn gaias_ritual_monster_rides_instead() {
    let start = |dragons: &[CardId]| {
        let mut d = rides(3, &[], &[BL_RITUAL, BLS, BLUE_EYES]);
        for (z, &c) in dragons.iter().enumerate() {
            place(&mut d, 0, z, c, ATT);
        }
        d
    };
    let ritual = |d: &Duel| d.legal_actions().into_iter().find(|a| matches!(a, Action::Activate { source, .. } if *source == CardRef::hand(0, 0)));
    // No Dragon, no Ritual Summon.
    assert!(ritual(&start(&[])).is_none() && ritual(&start(&[FANG])).is_none());
    // Any Level; which one is the player's pick.
    let mut d = start(&[SPEAR, FANG, PETIT]);
    d.apply(ritual(&d).unwrap()).unwrap();
    run_to_pick(&mut d);
    let blue = d.players[0].hand.iter().position(|&c| c == BLUE_EYES).unwrap();
    pick(&mut d, CardRef::hand(0, blue));
    if d.legal_actions().contains(&Action::Pass) {
        d.apply(Action::Pass).unwrap();
    }
    assert_eq!(picks(&d), [SPEAR, PETIT]);
    pick(&mut d, mon(0, 2));
    run(&mut d);
    assert_eq!((riders(&d), atk(&d, 2), monsters(&d, 0).len()), (vec![BLS], 600 + 1500, 3));
    assert!(in_grave(&d, 0, BLUE_EYES) && d.players[0].hand.is_empty());
    // It doesn't use Dragonriders' effect, and jumps off at Rank III.
    d.players[0].hand = vec![CELTIC].into();
    assert!(usable(&d, 1));
    place(&mut d, 1, 0, BLUE_EYES, ATT);
    to_battle(&mut d);
    d.apply(Action::Attack { attacker: 2, target: AttackTarget::Monster(0) }).unwrap();
    playing_out(&mut d, true);
    assert!(monsters(&d, 0).contains(&BLS));
}

#[test]
fn gaias_fusion_monster_rides_instead() {
    let start = |dragons: &[CardId]| {
        let mut d = rides(2, &[], &[POLY, DARK_BLADE]);
        d.players[0].extra = vec![BLADE_KNIGHT].into();
        for (z, &c) in dragons.iter().enumerate() {
            place(&mut d, 0, z, c, ATT);
        }
        d
    };
    let fuse = |d: &Duel| d.legal_actions().into_iter().find(|a| matches!(a, Action::Activate { source, .. } if *source == CardRef::hand(0, 0)));
    // The Dragon used as a material can't be ridden.
    assert!(fuse(&start(&[PITCH_DARK])).is_none());
    // The only one is taken with no question.
    let mut d = start(&[PITCH_DARK, SPEAR]);
    d.apply(fuse(&d).unwrap()).unwrap();
    run(&mut d);
    assert_eq!((riders(&d), atk(&d, 1), d.players[0].extra.len()), (vec![BLADE_KNIGHT], 1900 + 1100, 0));
    assert!(in_grave(&d, 0, PITCH_DARK) && in_grave(&d, 0, DARK_BLADE));
    // With several, the player picks; a full field is no matter.
    let mut d = start(&[PITCH_DARK, SPEAR, CURSE, FANG, FANG]);
    d.apply(fuse(&d).unwrap()).unwrap();
    run_to_pick(&mut d);
    assert_eq!(picks(&d), [SPEAR, CURSE]);
    pick(&mut d, mon(0, 2));
    run(&mut d);
    assert_eq!((riders(&d), atk(&d, 2)), (vec![BLADE_KNIGHT], 2000 + 1100));
    // His own Fusion Monster is a Dragon: it is Summoned.
    let mut d = rides(2, &[], &[POLY, GAIA, CURSE]);
    d.apply(fuse(&d).unwrap()).unwrap();
    run(&mut d);
    assert_eq!(monsters(&d, 0), [CHAMPION]);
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
        to_position(&mut d);
        d.apply(Action::ChoosePosition { defense: false }).unwrap();
        run_to_pick(&mut d);
        d.apply(Action::Pick { card: mon(0, 0) }).unwrap();
        run(&mut d);
        d.spirit_deeds(0).contains(&"curse_ate_polymerization")
    };
    assert!(eaten(CURSE) && !eaten(SPEAR));
}

// ------------------------------------------------------------ Mastery

fn sorted(mut ids: Vec<CardId>) -> Vec<CardId> {
    ids.sort_unstable();
    ids
}

#[test]
fn deed_the_chick_grows_up() {
    for by_chick in [true, false] {
        let mut d = dragon(RED_EYES, &[], &[RED_EYES]);
        if by_chick {
            place(&mut d, 0, 0, CHICK, ATT);
            let targets = options_at(&d, mon(0, 0)).remove(0);
            d.apply(Action::Activate { source: mon(0, 0), targets }).unwrap();
            playing_out(&mut d, true);
        } else {
            (0..2).for_each(|z| place(&mut d, 0, z, CHICK, ATT));
            summon(&mut d, RED_EYES);
            run(&mut d);
        }
        assert_eq!(monsters(&d, 0), [RED_EYES]);
        assert_eq!(d.spirit_deeds(0), if by_chick { vec!["chick_grew_up"] } else { vec![] });
    }
}

#[test]
fn deed_the_winning_field() {
    let won = |mine: &[CardId]| {
        let mut d = warriors(&[], &[OOKAZI]);
        mine.iter().enumerate().for_each(|(z, &id)| place(&mut d, 0, z, id, ATT));
        d.players[1].lp = 100;
        assert!(d.spirit_deeds(0).is_empty());
        cast(&mut d, OOKAZI);
        assert!(d.is_over());
        d.spirit_deeds(0)
    };
    assert_eq!(won(&[CELTIC; 5]), ["five_warriors_won"]);
    assert!(won(&[CELTIC; 4]).is_empty() && won(&[CELTIC, CELTIC, CELTIC, CELTIC, FANG]).is_empty());
    assert_eq!(won(&[BLUE_EYES; 3]), ["three_blue_eyes_won"]);
    assert!(won(&[BLUE_EYES; 2]).is_empty());
}

#[test]
fn deed_six_counters_are_removed() {
    let mut d = stocked(&["spell_fed_wings"], &[CURSE], 3);
    for n in 1..=3 {
        d.players[0].hand = vec![CURSE].into();
        d.players[0].monsters.iter_mut().for_each(|m| *m = None);
        counters(&mut d, 3);
        let (hand_idx, had) = (d.players[0].hand.iter().position(|&c| c == CURSE).unwrap(), d.spirit_counters(0));
        d.apply(Action::NormalSummon { hand_idx, tributes: vec![] }).unwrap();
        run(&mut d);
        assert_eq!(d.spirit_counters(0), had - 2);
        assert_eq!(d.spirit_deeds(0).contains(&"six_counters"), n == 3, "{n}");
        turn_to(&mut d, 1);
        turn_to(&mut d, 0);
    }
}

#[test]
fn deed_the_champion_enters() {
    let mut d = rides(2, &[], &[GAIA]);
    place(&mut d, 0, 0, CURSE, ATT);
    place(&mut d, 0, 1, FANG, ATT);
    ride(&mut d, 1, &[mon(0, 0), CardRef::hand(0, 0), mon(0, 1)]);
    use_sigil(&mut d, 0);
    playing_out(&mut d, true);
    assert_eq!(monsters(&d, 0), [CHAMPION]);
    assert!(d.spirit_deeds(0).contains(&"champion_entered") && !d.spirit_deeds(0).contains(&"swallowed_fusion"));
    // Not by Polymerization.
    let mut d = champion(&[], &[POLY, CURSE, GAIA]);
    play_card(&mut d, POLY);
    assert_eq!(monsters(&d, 0), [CHAMPION]);
    assert!(d.spirit_deeds(0).is_empty());
}

#[test]
fn deed_a_ridden_dragon_wins() {
    for ridden in [true, false] {
        let mut d = rides(2, &[], &[CELTIC]);
        place(&mut d, 0, 0, SPEAR, ATT);
        if ridden {
            ride(&mut d, 1, &[mon(0, 0), CardRef::hand(0, 0)]);
        }
        to_battle(&mut d);
        d.players[1].lp = 100;
        super::attack(&mut d, 0, AttackTarget::Direct);
        assert!(d.is_over());
        assert_eq!(d.spirit_deeds(0).contains(&"ridden_dragon_won"), ridden);
    }
}

#[test]
fn deed_a_swallowed_spell_wins() {
    // From the Dragon, and from the hand.
    for swallowed in [true, false] {
        let mut d = dragon(CURSE, &["spelleater:1"], &[OOKAZI]);
        if swallowed {
            fed(&mut d, 0, OOKAZI, 3);
            d.players[1].lp = 100;
            use_sigil(&mut d, 0);
            run(&mut d);
        } else {
            d.players[1].lp = 100;
            cast(&mut d, OOKAZI);
        }
        assert!(d.is_over());
        assert_eq!(d.spirit_deeds(0).contains(&"swallowed_spell_won"), swallowed);
    }
}

/// "Curse of Dragon" fuses with the "Polymerization" it was holding.
#[test]
fn deed_the_curse_becomes_what_it_ate() {
    // It eats the one that fused "Thousand Dragon" first.
    let mut d = dragon(CURSE, &["spelleater:1"], &[POLY, BABY, WIZARD]);
    d.players[0].extra = vec![THOUSAND, CHAMPION].into();
    place(&mut d, 0, 0, CURSE, ATT);
    let source = hand_ref(&d, 0, POLY);
    let targets = options_at(&d, source).remove(0);
    d.apply(Action::Activate { source, targets }).unwrap();
    to_position(&mut d);
    d.apply(Action::ChoosePosition { defense: false }).unwrap();
    run_to_pick(&mut d);
    d.apply(Action::Pick { card: mon(0, 0) }).unwrap();
    run(&mut d);
    assert_eq!(swallowed(&d, 0), [POLY]);
    d.players[0].monsters[0].as_mut().unwrap().spell_counters = 3;
    give(&mut d, GAIA);
    use_sigil(&mut d, 0);
    playing_out(&mut d, true);
    assert_eq!(sorted(monsters(&d, 0)), sorted(vec![CHAMPION, THOUSAND]));
    assert!(in_grave(&d, 0, CURSE) && in_grave(&d, 0, GAIA) && in_grave(&d, 0, POLY));
    assert!(d.spirit_deeds(0).contains(&"swallowed_fusion") && !d.spirit_deeds(0).contains(&"champion_entered"));
}
