//! Cursed sigils with a drawback, and the fusions of Summons, phases and
//! battles that came with them: Shield Bash, Anime Rule #3, Berserker's
//! Pact, Echo Glass, Union Buster ...

use crate::common::*;
use duel_core::state::FieldCard;
use duel_core::*;

const BEWD: CardId = 89631139; // Level 8, 3000/2500, Normal
const SUMMONED_SKULL: CardId = 70781052; // Level 6, 2500/1200
const OBELISK: CardId = 10000000;
const SILVER_FANG: CardId = 90357090; // Level 3, 1200/800, Beast
const MYSTICAL_ELF: CardId = 15025844; // Level 4, 800/2000
const BATTLE_OX: CardId = 5053103; // Level 4, 1700/1000, Beast-Warrior
const SANGAN: CardId = 26202165; // Level 3, 1000/600, its effect in the GY
const BUG: CardId = 54652250; // Man-Eater Bug, Level 2
const EXILED_FORCE: CardId = 74131780;
const HARPIE: CardId = 76812113; // Level 4, 1300/1400, WIND
const KING_REX: CardId = 94119974; // Level 4, 1600/1200, Dinosaur
const URABY: CardId = 1784619; // Level 4, 1500/800, Dinosaur
const MEGAZOWLER: CardId = 75390004; // Level 6, Dinosaur
const SANGA: CardId = 25955164;
const KAZEJIN: CardId = 62340868;
const SUIJIN: CardId = 98434877;
const X_HEAD: CardId = 62651957;
const Y_DRAGON: CardId = 65622692;
const Z_TANK: CardId = 64500000;
const LV3: CardId = 1995985; // Silent Swordsman LV3
const LV5: CardId = 74388798;
const LEVEL_UP: CardId = 25290459;
const YAMI: CardId = 59197169;
const RAIGEKI: CardId = 12580477;
const DARK_HOLE: CardId = 53129443;
const JAR: CardId = 83968380;
const ATT: Position = Position::FaceUpAttack;
const DEF: Position = Position::FaceUpDefense;
const SET: Position = Position::FaceDownDefense;

fn duel_with(mine: &[&str], theirs: &[&str], hand: &[CardId]) -> Duel {
    let mut d = sigil_duel(mine, theirs);
    d.players[0].hand = hand.to_vec().into();
    d.players[1].hand.clear();
    d
}

/// Goes on to player 1's turn, Main Phase 1, they holding `hand`.
fn over_to_them(d: &mut Duel, hand: &[CardId]) {
    next_turn(d, Phase::Main1);
    assert_eq!(d.turn_player, 1);
    d.players[1].hand = hand.to_vec().into();
}

/// The turn player Normal Summons `id`, with whatever Tributes come first.
fn summon(d: &mut Duel, id: CardId) {
    let p = d.turn_player;
    let a = d.legal_actions().into_iter().find(|a| matches!(a, Action::NormalSummon { hand_idx, .. } if d.players[p].hand[*hand_idx] == id)).expect("it can be Normal Summoned");
    d.apply(a).unwrap();
}

/// How many Tributes each Normal Summon (or Set) of `id` takes.
fn ways(d: &Duel, id: CardId, set: bool) -> Vec<usize> {
    let hand = &d.players[d.turn_player].hand;
    let mut out: Vec<usize> = d
        .legal_actions()
        .iter()
        .filter_map(|a| match a {
            Action::NormalSummon { hand_idx, tributes } if !set && hand[*hand_idx] == id => Some(tributes.len()),
            Action::SetMonster { hand_idx, tributes } if set && hand[*hand_idx] == id => Some(tributes.len()),
            _ => None,
        })
        .collect();
    out.sort_unstable();
    out.dedup();
    out
}

/// Answers all that comes: picks and targets take the first of `want` they
/// have, the optional ones are used if `yes`. What the picks offered.
fn finish(d: &mut Duel, want: &[CardId], yes: bool) -> Vec<Vec<CardId>> {
    let mut offered = Vec::new();
    loop {
        let legal = d.legal_actions();
        let a = match d.prompt().kind {
            PromptKind::Pick { .. } => {
                let cards: Vec<(CardRef, CardId)> = legal.iter().filter_map(|a| if let Action::Pick { card } = a { Some((*card, d.card_at(*card)?)) } else { None }).collect();
                let mut ids: Vec<CardId> = cards.iter().map(|c| c.1).collect();
                ids.sort_unstable();
                ids.dedup();
                offered.push(ids);
                match cards.iter().find(|c| want.contains(&c.1)) {
                    Some(c) => Action::Pick { card: c.0 },
                    None if legal.contains(&Action::Pass) => Action::Pass,
                    None => Action::Pick { card: cards[0].0 },
                }
            }
            PromptKind::ChooseTargets { .. } if !yes && legal.contains(&Action::Pass) => Action::Pass,
            PromptKind::ChooseTargets { .. } => {
                let wanted = |a: &&Action| matches!(a, Action::Activate { targets, .. } if targets.iter().any(|&t| d.card_at(t).is_some_and(|c| want.contains(&c))));
                legal.iter().find(wanted).unwrap_or(&legal[0]).clone()
            }
            PromptKind::Window { .. } => Action::Pass,
            PromptKind::ChoosePosition { .. } => Action::ChoosePosition { defense: false },
            PromptKind::Ask { .. } => Action::Answer { yes },
            _ => return offered,
        };
        d.apply(a).unwrap();
    }
}

fn count_in_hand(d: &Duel, p: PlayerId, id: CardId) -> usize {
    d.players[p].hand.iter().filter(|&&c| c == id).count()
}

// --------------------------------------------------------- cursed sigils

#[test]
fn iron_silence_negates_your_monsters_everywhere() {
    for silent in [false, true] {
        let sigils: &[&str] = if silent { &["iron_silence"] } else { &[] };
        // From the field: Exiled Force's Tribute, then its destruction.
        let mut d = duel_with(sigils, &[], &[]);
        place(&mut d, 0, 0, EXILED_FORCE, ATT);
        place(&mut d, 1, 0, BEWD, ATT);
        assert_eq!(stats(&d, 0, 0), if silent { (1600, 1600) } else { (1000, 1000) });
        let source = CardRef::monster(0, 0);
        let targets = options_at(&d, source).remove(0);
        d.apply(Action::Activate { source, targets }).unwrap();
        finish(&mut d, &[], true);
        assert_eq!(monsters(&d, 1).len(), usize::from(silent));
        // From the GY: Sangan's search.
        let mut d = duel_with(sigils, &[], &[DARK_HOLE]);
        place(&mut d, 0, 0, SANGAN, ATT);
        activate(&mut d, DARK_HOLE, vec![]);
        finish(&mut d, &[], true);
        assert_eq!(d.players[0].hand.len(), usize::from(!silent));
    }
    // Not the opponent's.
    let mut d = duel_with(&[], &["iron_silence"], &[]);
    place(&mut d, 0, 0, EXILED_FORCE, ATT);
    place(&mut d, 1, 0, BEWD, ATT);
    let source = CardRef::monster(0, 0);
    let targets = options_at(&d, source).remove(0);
    d.apply(Action::Activate { source, targets }).unwrap();
    finish(&mut d, &[], true);
    assert!(monsters(&d, 1).is_empty());
}

#[test]
fn shield_bash_attacks_with_def() {
    let mut d = duel_with(&["shield_bash"], &[], &[]);
    place(&mut d, 0, 0, MYSTICAL_ELF, DEF); // DEF 2000
    place(&mut d, 0, 1, BEWD, ATT);
    place(&mut d, 0, 2, MYSTICAL_ELF, SET);
    place(&mut d, 1, 0, BATTLE_OX, ATT); // ATK 1700
    let lp = [d.players[0].lp, d.players[1].lp];
    to_phase(&mut d, Phase::Battle);
    assert!(attack_options(&d, 1).is_empty(), "not from Attack Position");
    assert!(attack_options(&d, 2).is_empty(), "nor face-down");
    attack_monster(&mut d, 0, 0);
    run(&mut d);
    assert!(monsters(&d, 1).is_empty());
    assert_eq!([d.players[0].lp, d.players[1].lp], [lp[0], lp[1] - 300]);
    // Losing, it is destroyed, and its player takes the difference.
    let mut d = duel_with(&["shield_bash"], &[], &[]);
    place(&mut d, 0, 0, MYSTICAL_ELF, DEF);
    place(&mut d, 1, 0, BEWD, ATT);
    to_phase(&mut d, Phase::Battle);
    attack_monster(&mut d, 0, 0);
    run(&mut d);
    assert!(monsters(&d, 0).is_empty());
    assert_eq!(d.players[0].lp, lp[0] - 1000);
    // Directly: its DEF too.
    let mut d = duel_with(&["shield_bash"], &[], &[]);
    place(&mut d, 0, 0, MYSTICAL_ELF, DEF);
    to_phase(&mut d, Phase::Battle);
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Direct }).unwrap();
    run(&mut d);
    assert_eq!(d.players[1].lp, lp[1] - 2000);
}

#[test]
fn conscription_drum_gives_two_summons_that_wait_a_turn() {
    // A second copy adds none (Upstream).
    for sigils in [&["conscription_drum"][..], &["conscription_drum", "conscription_drum"][..]] {
        let mut d = duel_with(sigils, &[], &[SILVER_FANG, BATTLE_OX, MYSTICAL_ELF]);
        summon(&mut d, SILVER_FANG);
        run(&mut d);
        assert_eq!((ways(&d, BATTLE_OX, false), ways(&d, BATTLE_OX, true)), (vec![0], vec![0]));
        let i = hand_ref(&d, 0, BATTLE_OX).idx;
        d.apply(Action::SetMonster { hand_idx: i, tributes: vec![] }).unwrap();
        run(&mut d);
        assert!(ways(&d, MYSTICAL_ELF, false).is_empty() && ways(&d, MYSTICAL_ELF, true).is_empty());
        place(&mut d, 0, 4, BEWD, ATT);
        let fang = zone_of(&d, 0, SILVER_FANG);
        to_phase(&mut d, Phase::Battle);
        assert!(attack_options(&d, fang).is_empty());
        assert!(!attack_options(&d, 4).is_empty());
        next_turn(&mut d, Phase::Main1);
        next_turn(&mut d, Phase::Main1);
        // One each turn is still only used up by two.
        d.players[0].hand = vec![SILVER_FANG, SILVER_FANG].into();
        summon(&mut d, SILVER_FANG);
        run(&mut d);
        assert_eq!(ways(&d, SILVER_FANG, false), [0]);
        to_phase(&mut d, Phase::Battle);
        assert!(!attack_options(&d, fang).is_empty());
    }
    // A Flip Summoned monster can attack.
    let mut d = duel_with(&["conscription_drum"], &[], &[]);
    place(&mut d, 0, 0, BATTLE_OX, SET);
    d.apply(Action::FlipSummon { zone: 0 }).unwrap();
    run(&mut d);
    to_phase(&mut d, Phase::Battle);
    assert!(!attack_options(&d, 0).is_empty());
}

#[test]
fn anime_rule_3_needs_no_tributes_but_a_field_spell() {
    for (sigil, loss) in [("anime_rule_3", 1000), ("duelist_kingdom_rules", 0)] {
        let mut d = duel_with(&[sigil], &[], &[BEWD, SUMMONED_SKULL, OBELISK]);
        assert_eq!((ways(&d, BEWD, false), ways(&d, BEWD, true)), (vec![0], vec![0]), "{sigil}");
        assert_eq!(ways(&d, SUMMONED_SKULL, false), [0]);
        // Upstream: a God's own procedure isn't changed.
        assert!(ways(&d, OBELISK, false).is_empty());
        for z in 0..3 {
            place(&mut d, 0, z, SILVER_FANG, ATT);
        }
        assert_eq!((ways(&d, OBELISK, false), ways(&d, BEWD, false)), (vec![3], vec![0]));
        summon(&mut d, BEWD);
        run(&mut d);
        assert_eq!(monsters(&d, 0).len(), 4);
        assert_eq!(stats(&d, 0, 3), (3000 - loss, 2500 - loss));
        // The opponent's Field Spell doesn't count.
        d.players[1].field_zone = Some(FieldCard::new(YAMI, ATT, 0));
        assert_eq!(stats(&d, 0, 3), (3000 - loss, 2500 - loss));
        d.players[1].field_zone = None;
        d.players[0].field_zone = Some(FieldCard::new(YAMI, SET, 0));
        assert_eq!(stats(&d, 0, 3), (3000 - loss, 2500 - loss), "face-down");
        d.players[0].field_zone = Some(FieldCard::new(YAMI, ATT, 0));
        let more = if loss > 0 { (0, 0) } else { (900, 750) };
        assert_eq!(stats(&d, 0, 3), (3000 + more.0, 2500 + more.1));
    }
}

#[test]
fn berserkers_pact_attacks_twice_and_must() {
    // Copies don't add up (Upstream).
    for sigils in [&["berserkers_pact"][..], &["berserkers_pact", "berserkers_pact"][..]] {
        let mut d = duel_with(sigils, &[], &[SILVER_FANG]);
        assert!(ways(&d, SILVER_FANG, true).is_empty(), "no Set");
        // The Battle Phase must be conducted, a monster or not.
        assert!(!d.legal_actions().contains(&Action::ToEndPhase));
        place(&mut d, 0, 0, BEWD, ATT);
        for z in 0..3 {
            place(&mut d, 1, z, SILVER_FANG, ATT);
        }
        to_phase(&mut d, Phase::Battle);
        for z in 0..2 {
            assert!(!d.legal_actions().contains(&Action::NextPhase), "each attack is owed");
            attack_monster(&mut d, 0, z);
            run(&mut d);
        }
        assert!(attack_options(&d, 0).is_empty());
        assert!(d.legal_actions().contains(&Action::NextPhase));
    }
    // The opponent's monsters are as ever.
    let mut d = duel_with(&[], &["berserkers_pact"], &[]);
    place(&mut d, 0, 0, BEWD, ATT);
    assert!(d.legal_actions().contains(&Action::ToEndPhase));
}

// ---------------------------------------------------------------- phases

#[test]
fn jar_of_greed_draws_in_the_first_standby_phase_only() {
    let mut plain = sigil_duel(&[], &[]);
    let mut d = sigil_duel(&["jar_of_greed"], &[]);
    assert_eq!(d.players[0].hand.len(), plain.players[0].hand.len() + 1);
    for _ in 0..2 {
        next_turn(&mut d, Phase::Main1);
        next_turn(&mut plain, Phase::Main1);
    }
    assert_eq!(d.players[0].hand.len(), plain.players[0].hand.len() + 1);
}

#[test]
fn waning_star_lowers_a_level_for_the_turn() {
    let mut d = duel_with(&["waning_star"], &[], &[]);
    next_turn(&mut d, Phase::Main1);
    d.players[0].hand = vec![SUMMONED_SKULL].into();
    d.players[0].deck = vec![SUMMONED_SKULL; 20].into();
    next_turn(&mut d, Phase::Standby);
    let levels = |d: &Duel| {
        let mut l: Vec<u8> = (0..d.players[0].hand.len()).map(|i| d.level_of(CardRef::hand(0, i))).collect();
        l.sort_unstable();
        l
    };
    assert_eq!(levels(&d), [5, 6]);
    next_turn(&mut d, Phase::Main1);
    assert_eq!(levels(&d), [6, 6]);
}

#[test]
fn stars_aligned_needs_one_level_in_the_gy_and_field() {
    // GY, field, and whether it is offered.
    for (grave, field, works) in [
        (&[BATTLE_OX][..], &[(MYSTICAL_ELF, ATT)][..], true),
        (&[BATTLE_OX, MYSTICAL_ELF], &[], true),
        (&[], &[(MYSTICAL_ELF, ATT)], false),
        (&[BATTLE_OX, SILVER_FANG], &[], false),
        // Upstream: a face-down one counts too.
        (&[BATTLE_OX], &[(SILVER_FANG, SET)], false),
    ] {
        let mut d = duel_with(&["stars_aligned"], &[], &[HARPIE, SILVER_FANG, RAIGEKI]);
        d.players[0].graveyard = grave.to_vec().into();
        for (z, &(id, pos)) in field.iter().enumerate() {
            place(&mut d, 0, z, id, pos);
        }
        while d.phase != Phase::End {
            d.apply(Action::NextPhase).unwrap();
            if d.phase != Phase::End {
                finish(&mut d, &[], false);
            }
        }
        finish(&mut d, &[HARPIE], true);
        assert_eq!(monsters(&d, 0).contains(&HARPIE), works, "{grave:?} {field:?}");
        assert!(!monsters(&d, 0).contains(&SILVER_FANG) || field.iter().any(|f| f.0 == SILVER_FANG));
    }
}

#[test]
fn mind_reader_shows_a_set_card_and_leaves_it() {
    let mut d = duel_with(&["mind_reader"], &[], &[]);
    next_turn(&mut d, Phase::Main1);
    place(&mut d, 1, 0, BUG, SET);
    set_trap(&mut d, 1, 0, JAR);
    place(&mut d, 1, 1, BEWD, ATT);
    let turn = d.turn;
    let mut offered = Vec::new();
    while d.turn == turn || d.phase != Phase::Main1 {
        offered.extend(finish(&mut d, &[JAR], true));
        if d.turn != turn && d.phase == Phase::Main1 {
            break;
        }
        d.apply(if d.phase == Phase::End { Action::EndTurn } else { Action::NextPhase }).unwrap();
    }
    assert_eq!(offered, [{
        let mut both = vec![BUG, JAR];
        both.sort_unstable();
        both
    }]);
    assert_eq!(d.players[1].monsters[0].as_ref().unwrap().position, SET);
    assert!(!d.players[1].spell_traps[0].as_ref().unwrap().position.is_face_up());
}

#[test]
fn eye_of_the_typhoon_destroys_in_their_end_phase() {
    let mut d = duel_with(&["eye_of_the_typhoon"], &[], &[]);
    over_to_them(&mut d, &[]);
    set_trap(&mut d, 1, 0, JAR);
    place(&mut d, 1, 0, BUG, SET);
    place(&mut d, 0, 0, BEWD, ATT);
    while d.phase != Phase::End {
        assert!(!in_grave(&d, 1, JAR));
        d.apply(Action::NextPhase).unwrap();
        finish(&mut d, &[], true);
    }
    assert!(in_grave(&d, 1, JAR));
    assert_eq!(d.players[1].monsters[0].as_ref().unwrap().position, SET);
    assert_eq!(monsters(&d, 0), [BEWD], "no FLIP effect");
}

// --------------------------------------------------------------- Summons

#[test]
fn gate_calling_summons_another_of_the_three() {
    let mut d = duel_with(&["gate_calling"], &[], &[SANGA, SANGA, KAZEJIN, SUIJIN]);
    place(&mut d, 0, 0, SILVER_FANG, ATT);
    place(&mut d, 0, 1, SILVER_FANG, ATT);
    summon(&mut d, SANGA);
    let offered = finish(&mut d, &[KAZEJIN], true);
    assert_eq!(offered, [[KAZEJIN, SUIJIN]]);
    // Once per turn: Kazejin's own Special Summon doesn't go on.
    let mut on = monsters(&d, 0);
    on.sort_unstable();
    assert_eq!(on, [SANGA, KAZEJIN]);
    // It is optional.
    let mut d = duel_with(&["gate_calling"], &[], &[SANGA, KAZEJIN]);
    place(&mut d, 0, 0, SILVER_FANG, ATT);
    place(&mut d, 0, 1, SILVER_FANG, ATT);
    summon(&mut d, SANGA);
    finish(&mut d, &[], false);
    assert_eq!(monsters(&d, 0), [SANGA]);
}

#[test]
fn echo_glass_copies_the_first_low_monster_once() {
    let mut d = duel_with(&["echo_glass"], &[], &[]);
    over_to_them(&mut d, &[BATTLE_OX]);
    d.players[0].hand.clear();
    summon(&mut d, BATTLE_OX);
    run(&mut d);
    assert_eq!(d.players[0].hand.to_vec(), [BATTLE_OX]);
    assert_eq!(monsters(&d, 1), [BATTLE_OX], "the monster itself stays");
    next_turn(&mut d, Phase::Main1);
    over_to_them(&mut d, &[MYSTICAL_ELF]);
    summon(&mut d, MYSTICAL_ELF);
    run(&mut d);
    assert_eq!(count_in_hand(&d, 0, MYSTICAL_ELF), 0);
    // Not a Level 5 or higher one, which doesn't use it up.
    let mut d = duel_with(&["echo_glass"], &["anime_rule_3"], &[]);
    over_to_them(&mut d, &[SUMMONED_SKULL]);
    summon(&mut d, SUMMONED_SKULL);
    run(&mut d);
    assert_eq!(count_in_hand(&d, 0, SUMMONED_SKULL), 0);
    // Nor your own.
    let mut d = duel_with(&["echo_glass"], &[], &[BATTLE_OX]);
    summon(&mut d, BATTLE_OX);
    run(&mut d);
    assert_eq!(count_in_hand(&d, 0, BATTLE_OX), 0);
}

#[test]
fn seal_of_the_sun_guards_a_divine_beast_till_the_next_standby_phase() {
    let mut d = duel_with(&["seal_of_the_sun"], &[], &[OBELISK]);
    for z in 0..3 {
        place(&mut d, 0, z, SILVER_FANG, ATT);
    }
    summon(&mut d, OBELISK);
    run(&mut d);
    // Obelisk can't be targeted, but Raigeki destroys it.
    over_to_them(&mut d, &[RAIGEKI, RAIGEKI]);
    let raigeki = |d: &mut Duel| {
        let source = hand_ref(d, 1, RAIGEKI);
        d.apply(Action::Activate { source, targets: vec![] }).unwrap();
        run(d);
    };
    raigeki(&mut d);
    assert_eq!(monsters(&d, 0), [OBELISK]);
    next_turn(&mut d, Phase::Main1);
    over_to_them(&mut d, &[RAIGEKI]);
    raigeki(&mut d);
    assert!(monsters(&d, 0).is_empty());
}

#[test]
fn territory_and_apex_predator_weaken_what_they_summon() {
    for (sigil, beasts, loss) in [("territory", 2, 500), ("territory", 1, 0), ("apex_predator", 1, 800), ("apex_predator", 0, 0)] {
        let mut d = duel_with(&[sigil], &[], &[]);
        for z in 0..beasts {
            place(&mut d, 0, z, SILVER_FANG, ATT);
        }
        place(&mut d, 1, 4, BATTLE_OX, ATT);
        over_to_them(&mut d, &[MYSTICAL_ELF]);
        let was = stats(&d, 1, 4);
        summon(&mut d, MYSTICAL_ELF);
        run(&mut d);
        let z = zone_of(&d, 1, MYSTICAL_ELF);
        assert_eq!(stats(&d, 1, z), ((800 - loss).max(0), 2000 - loss), "{sigil} {beasts}");
        assert_eq!(stats(&d, 1, 4), was, "only the Summoned one");
        // It stays when the Beasts are gone.
        for z in 0..beasts {
            d.players[0].monsters[z] = None;
        }
        assert_eq!(stats(&d, 1, z), ((800 - loss).max(0), 2000 - loss));
    }
}

#[test]
fn apex_predator_gains_lp_for_the_ones_it_weakened() {
    let mut d = duel_with(&["apex_predator"], &[], &[]);
    place(&mut d, 0, 0, SILVER_FANG, ATT);
    place(&mut d, 0, 1, BATTLE_OX, ATT);
    assert_eq!((atk(&d, 0, 0), atk(&d, 0, 1)), (1700, 2200));
    over_to_them(&mut d, &[BATTLE_OX]);
    summon(&mut d, BATTLE_OX);
    run(&mut d);
    next_turn(&mut d, Phase::Main1);
    let ox = zone_of(&d, 1, BATTLE_OX);
    place(&mut d, 1, 4, MYSTICAL_ELF, ATT);
    let lp = d.players[0].lp;
    to_phase(&mut d, Phase::Battle);
    // Not one it didn't weaken, nor by a Beast-Warrior.
    attack_monster(&mut d, 0, ox);
    run(&mut d);
    assert_eq!(d.players[0].lp, lp + 1700);
    attack_monster(&mut d, 1, 4);
    run(&mut d);
    assert_eq!(d.players[0].lp, lp + 1700);
}

#[test]
fn cyclone_crown_returns_a_card_and_turns_an_attack() {
    let mut d = duel_with(&["cyclone_crown"], &[], &[HARPIE]);
    place(&mut d, 1, 0, BEWD, ATT);
    set_trap(&mut d, 1, 0, JAR);
    summon(&mut d, HARPIE);
    finish(&mut d, &[BEWD], true);
    assert_eq!((monsters(&d, 1), d.players[1].hand.to_vec()), (vec![], vec![BEWD]));
    assert_eq!(stats(&d, 0, zone_of(&d, 0, HARPIE)), (1700, 1400));
    for alone in [true, false] {
        let mut d = duel_with(&["cyclone_crown"], &[], &[]);
        place(&mut d, 0, 0, HARPIE, ATT);
        if !alone {
            place(&mut d, 0, 1, SILVER_FANG, ATT);
        }
        over_to_them(&mut d, &[]);
        place(&mut d, 1, 0, BEWD, ATT);
        let lp = d.players[0].lp;
        to_phase(&mut d, Phase::Battle);
        attack_monster(&mut d, 0, 0);
        finish(&mut d, &[], true);
        assert_eq!(monsters(&d, 0).contains(&HARPIE), alone);
        assert_eq!(d.players[0].lp, lp - if alone { 3000 } else { 1300 });
    }
}

#[test]
fn union_buster_equips_from_the_hand_or_deck() {
    let mut d = duel_with(&["union_buster"], &[], &[X_HEAD, Z_TANK]);
    d.players[0].deck = vec![SILVER_FANG, Y_DRAGON, SILVER_FANG].into();
    summon(&mut d, X_HEAD);
    let offered = finish(&mut d, &[Y_DRAGON], true);
    assert_eq!(offered, [[Z_TANK, Y_DRAGON]]);
    let st = d.players[0].spell_traps.iter().flatten().next().expect("equipped");
    assert_eq!((st.card, st.position.is_face_up()), (Y_DRAGON, true));
    assert_eq!(d.players[0].deck.len(), 2);
    // Y-Dragon Head's own 400/400, and 400 for the monster equipped.
    assert_eq!(stats(&d, 0, zone_of(&d, 0, X_HEAD)), (1800 + 400 + 400, 1900));
    // No free Spell & Trap Zone: nothing.
    let mut d = duel_with(&["union_buster"], &[], &[X_HEAD, Z_TANK]);
    for z in 0..5 {
        set_trap(&mut d, 0, z, JAR);
    }
    summon(&mut d, X_HEAD);
    assert!(finish(&mut d, &[], true).is_empty());
    assert_eq!(count_in_hand(&d, 0, Z_TANK), 1);
    // Nor for a monster no Union lists.
    let mut d = duel_with(&["union_buster"], &[], &[BATTLE_OX, Z_TANK]);
    summon(&mut d, BATTLE_OX);
    assert!(finish(&mut d, &[], true).is_empty());
}

// --------------------------------------------------------------- battles

#[test]
fn pack_of_tyrants_summons_and_attacks_again_once() {
    let mut d = duel_with(&["pack_of_tyrants"], &[], &[URABY, URABY, MEGAZOWLER, SILVER_FANG]);
    place(&mut d, 0, 0, KING_REX, ATT);
    assert_eq!(atk(&d, 0, 0), 2200);
    for z in 0..4 {
        place(&mut d, 1, z, SILVER_FANG, ATT);
    }
    to_phase(&mut d, Phase::Battle);
    attack_monster(&mut d, 0, 0);
    let offered = finish(&mut d, &[URABY], true);
    assert!(offered.iter().all(|o| o == &[URABY]), "{offered:?}");
    assert_eq!(monsters(&d, 0), [KING_REX, URABY]);
    // The second attack in a row; another Dinosaur comes, but no third.
    attack_monster(&mut d, 0, 1);
    finish(&mut d, &[URABY], true);
    assert_eq!(monsters(&d, 0), [KING_REX, URABY, URABY]);
    assert!(attack_options(&d, 0).is_empty());
    assert!(!attack_options(&d, 1).is_empty());
}

// ----------------------------------------------------- Level Up Chain

#[test]
fn level_up_chain_guards_lv_monsters_from_their_monsters() {
    // Man-Eater Bug destroys nothing of theirs.
    let mut d = duel_with(&[], &["level_up_chain"], &[RAIGEKI]);
    place(&mut d, 1, 0, LV3, ATT);
    place(&mut d, 0, 0, BUG, SET);
    assert_eq!(atk(&d, 1, 0), 1500);
    d.apply(Action::FlipSummon { zone: 0 }).unwrap();
    finish(&mut d, &[LV3], true);
    assert_eq!(monsters(&d, 1), [LV3]);
    // Spells still work.
    activate(&mut d, RAIGEKI, vec![]);
    finish(&mut d, &[], true);
    assert!(monsters(&d, 1).is_empty());
    // Not another monster.
    let mut d = duel_with(&[], &["level_up_chain"], &[]);
    place(&mut d, 1, 0, BEWD, ATT);
    place(&mut d, 0, 0, BUG, SET);
    d.apply(Action::FlipSummon { zone: 0 }).unwrap();
    finish(&mut d, &[BEWD], true);
    assert!(monsters(&d, 1).is_empty());
}

#[test]
fn the_fusions_of_start_sigils_add_their_cards() {
    let start = |sigil: &str, deck: Vec<CardId>| {
        let cfg = DuelConfig { sigils: [sigil_cards(&[sigil]), vec![]], ..Default::default() };
        let (mut d, _) = Duel::new(db(), [deck, vec![SILVER_FANG; 40]], cfg).unwrap();
        to_phase(&mut d, Phase::Main1);
        d
    };
    let mut deck = vec![SILVER_FANG; 38];
    deck.extend([LV5, LEVEL_UP]);
    let d = start("level_up_chain", deck.clone());
    assert_eq!(count_in_hand(&d, 0, LEVEL_UP), 1);
    deck[0] = LV3;
    let d = start("level_up_chain", deck);
    assert_eq!((count_in_hand(&d, 0, LEVEL_UP), count_in_hand(&d, 0, LV3)), (1, 1));
    let mut deck = vec![SILVER_FANG; 39];
    deck.push(YAMI);
    let d = start("duelist_kingdom_rules", deck);
    assert_eq!(count_in_hand(&d, 0, YAMI), 1);
}
