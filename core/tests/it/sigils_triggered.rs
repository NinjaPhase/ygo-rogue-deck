//! Sigils' and curses' triggered effects (`core/scripts/rogue/`): each event
//! they answer, their limits, the chain, and the order they go on it in.
//! Ported from the old engine's tests where it had them.

use duel_core::*;

use crate::common::*;

const SILVER_FANG: CardId = 90357090; // EARTH beast L3 1200/800
const CELTIC: CardId = 91152256; // EARTH warrior L4 1400/1200
const AXE_RAIDER: CardId = 48305365; // EARTH warrior L4 1700/1150
const BABY_DRAGON: CardId = 88819587; // WIND dragon L3 1200/700
const CURSE_OF_DRAGON: CardId = 28279543; // DARK dragon L5 2000/1500
const DARKFIRE_SOLDIER: CardId = 5388481; // FIRE pyro 1700/1150
const REX: CardId = 94119974; // EARTH dinosaur 1600/1200
const SUMMONED_SKULL: CardId = 70781052; // DARK fiend L6 2500/1200
const DARK_MAGICIAN: CardId = 46986414;
const GREAT_WHITE: CardId = 13429800; // WATER fish 1600/800
const SANGAN: CardId = 26202165;
const SKULL_SERVANT: CardId = 32274490; // DARK zombie 300/200
const FIREGRASS: CardId = 53293545; // EARTH plant 700/600
const SHEEP_TOKEN: CardId = 73915052;
const LIBRARY: CardId = 70791313; // Royal Magical Library: Spell Counters
const ALPHA: CardId = 99785935;
const BETA: CardId = 39256679;
const VALKYRION: CardId = 75347539;
const DARK_HOLE: CardId = 53129443;
const RAIGEKI: CardId = 12580477;
const FISSURE: CardId = 66788016;
const POT_OF_GREED: CardId = 55144522;
const MST: CardId = 5318639;
const HINOTAMA: CardId = 46130346; // 500 damage
const DIAN_KETO: CardId = 84257639; // 1000 LP
const PREMATURE_BURIAL: CardId = 70828912; // 800 LP
const PENGUIN_SOLDIER: CardId = 93920745;
const BLACK_LUSTER_RITUAL: CardId = 55761792;
const BLACK_LUSTER_SOLDIER: CardId = 5405694;

const ATT: Position = Position::FaceUpAttack;
const DEF: Position = Position::FaceUpDefense;

/// [`sigil_duel`], player 0 holding `hand` and player 1 nothing.
fn duel_with(mine: &[&str], theirs: &[&str], hand: &[CardId]) -> Duel {
    let mut d = sigil_duel(mine, theirs);
    d.players[0].hand = hand.to_vec().into();
    d.players[1].hand.clear();
    d
}

fn lp(d: &Duel) -> (i32, i32) {
    (d.players[0].lp, d.players[1].lp)
}

/// How both players' LP change in `f`.
fn change(d: &mut Duel, f: impl FnOnce(&mut Duel)) -> (i32, i32) {
    let was = lp(d);
    f(d);
    let now = lp(d);
    (now.0 - was.0, now.1 - was.1)
}

/// Player 0 plays the card and everything resolves.
fn play(d: &mut Duel, id: CardId, targets: &[CardRef]) {
    activate(d, id, targets.to_vec());
    run(d);
}

fn normal_summon(d: &mut Duel, id: CardId) {
    let r = hand_ref(d, 0, id);
    let a = d.legal_actions().into_iter().find(|a| matches!(a, Action::NormalSummon { hand_idx, .. } if *hand_idx == r.idx)).expect("it can be Normal Summoned");
    d.apply(a).unwrap();
}

/// Player 0's monster in zone 0 attacks player 1's in zone 0.
fn battle(d: &mut Duel) {
    to_phase(d, Phase::Battle);
    attack_monster(d, 0, 0);
    run(d);
}

/// The phase `to` of this turn is entered, nothing answered yet.
fn enter(d: &mut Duel, to: Phase) {
    while d.phase != to {
        run(d);
        d.apply(Action::NextPhase).unwrap();
    }
}

/// `src`: scripts for sigils that exist, in place of theirs.
pub fn scripted(mine: &[&str], theirs: &[&str], src: &str) -> Duel {
    use duel_core::script::{self, Idents};
    let (data, mut db) = (rogue_data(), db());
    let all = script::compile_all(&[("s.ygo".to_string(), src.to_string())], &Idents::from_db(&db), &data.script_ids()).unwrap_or_else(|e| panic!("{e:?}"));
    let (dat, idx) = all.sigils;
    db.load_sigils(dat, idx).unwrap();
    let cards = |ids: &[&str]| ids.iter().map(|i| data.sigil(i).unwrap().duel_card(&db).unwrap()).collect::<Vec<_>>();
    let cfg = DuelConfig { sigils: [cards(mine), cards(theirs)], ..Default::default() };
    let deck = vec![SILVER_FANG; 40];
    Duel::new(db, [deck.clone(), deck], cfg).unwrap().0
}

// ----------------------------------------------------------------- phases

#[test]
fn standby_and_end_phase_sigils_act_in_their_holders_turn_only() {
    let mut d = duel_with(&["healing_spring", "eternal_flame"], &[], &[]);
    // My End Phase, not the opponent's Standby Phase.
    assert_eq!(change(&mut d, |d| next_turn(d, Phase::Main1)), (0, -200));
    assert_eq!(change(&mut d, |d| to_phase(d, Phase::End)), (0, 0));
    assert_eq!(change(&mut d, |d| next_turn(d, Phase::Main1)), (200, 0));
}

#[test]
fn sigils_that_count_heal_for_each_or_need_none() {
    let mut d = duel_with(&["photosynthesis"], &[], &[]);
    place(&mut d, 0, 0, FIREGRASS, ATT);
    place(&mut d, 0, 1, FIREGRASS, DEF);
    place(&mut d, 0, 2, FIREGRASS, Position::FaceDownDefense);
    assert_eq!(change(&mut d, |d| { next_turn(d, Phase::Main1); next_turn(d, Phase::Main1) }), (600, 0));

    for (pos, gain) in [(ATT, 0), (DEF, 300)] {
        let mut d = duel_with(&["patient_guardian"], &[], &[]);
        place(&mut d, 0, 0, FIREGRASS, pos);
        assert_eq!(change(&mut d, |d| { next_turn(d, Phase::Main1); next_turn(d, Phase::Main1) }), (gain, 0));
    }
}

#[test]
fn an_empty_hand_draws_in_the_end_phase_and_second_wind_only_once() {
    let mut d = duel_with(&["bottomless_draw"], &[], &[]);
    to_phase(&mut d, Phase::End);
    assert_eq!(d.players[0].hand.len(), 1);
    let mut d = duel_with(&["bottomless_draw"], &[], &[CELTIC]);
    to_phase(&mut d, Phase::End);
    assert_eq!(d.players[0].hand.len(), 1);

    let mut d = duel_with(&["second_wind"], &[], &[]);
    to_phase(&mut d, Phase::End);
    assert_eq!(d.players[0].hand.len(), 2);
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main1);
    d.players[0].hand.clear();
    to_phase(&mut d, Phase::End);
    assert_eq!(d.players[0].hand.len(), 0, "once per Duel");
    // Each copy has its own use.
    let mut d = duel_with(&["second_wind", "second_wind"], &[], &[]);
    enter(&mut d, Phase::End);
    run(&mut d);
    assert_eq!(d.players[0].hand.len(), 4);
}

#[test]
fn spring_growth_stays_while_face_up() {
    let mut d = duel_with(&["spring_growth"], &[], &[]);
    place(&mut d, 0, 0, FIREGRASS, ATT);
    for _ in 0..4 {
        next_turn(&mut d, Phase::Main1);
    }
    assert_eq!(stats(&d, 0, 0), (1100, 600));
}

#[test]
fn standby_phase_picks_and_questions() {
    // A Spell/Trap back to the hand, mandatory.
    let mut d = duel_with(&["returning_tide"], &[], &[]);
    set_trap(&mut d, 1, 0, MST);
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main1);
    assert!(d.players[1].spell_traps[0].is_none());

    let mut d = duel_with(&["jar_of_echoes"], &[], &[]);
    place(&mut d, 0, 0, CELTIC, ATT);
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main1);
    assert_eq!(d.players[0].monsters[0].as_ref().unwrap().position, Position::FaceDownDefense);

    // "You can": the player may pass.
    for yes in [true, false] {
        let mut d = duel_with(&["omni_banishment"], &[], &[]);
        d.players[0].banished.clear();
        next_turn(&mut d, Phase::End);
        run(&mut d);
        d.apply(Action::EndTurn).unwrap();
        while d.phase != Phase::Standby {
            run(&mut d);
            d.apply(Action::NextPhase).unwrap();
        }
        let PromptKind::ChooseTargets { source } = d.prompt().kind else { panic!("{:?}", d.prompt()) };
        assert_eq!(source, CardRef::sigil(0, 0));
        assert!(d.legal_actions().contains(&Action::Pass));
        if yes {
            run(&mut d);
        } else {
            d.apply(Action::Pass).unwrap();
        }
        run(&mut d);
        assert_eq!(d.players[0].banished.len(), usize::from(yes));
    }

    let mut d = duel_with(&["spell_provider"], &[], &[]);
    place(&mut d, 0, 0, LIBRARY, DEF);
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main1);
    assert_eq!(d.players[0].monsters[0].as_ref().unwrap().spell_counters, 1);
}

#[test]
fn sigils_that_summon_from_the_grave() {
    let mut d = duel_with(&["the_creator"], &["restless_dead"], &[]);
    d.players[0].graveyard = vec![CELTIC].into();
    d.players[1].graveyard = vec![CELTIC, SKULL_SERVANT].into();
    next_turn(&mut d, Phase::Main1);
    // Restless Dead: the opponent's Standby Phase only.
    assert!(monsters(&d, 1).is_empty());
    next_turn(&mut d, Phase::Main1);
    assert_eq!(monsters(&d, 0), [CELTIC]);
    assert_eq!(monsters(&d, 1), [SKULL_SERVANT]);
    assert_eq!(d.players[1].monsters.iter().flatten().next().unwrap().position, DEF);
}

#[test]
fn typhoon_trades_a_spell_or_trap_in_the_opponents_end_phase() {
    let mut d = duel_with(&[], &["typhoon"], &[]);
    set_trap(&mut d, 0, 0, MST);
    set_trap(&mut d, 1, 0, FISSURE);
    to_phase(&mut d, Phase::End);
    assert!(in_grave(&d, 0, MST) && in_grave(&d, 1, FISSURE));
}

#[test]
fn disturbed_sleep_turns_everything_up_in_each_end_phase() {
    let mut d = duel_with(&["disturbed_sleep"], &[], &[]);
    place(&mut d, 0, 0, CELTIC, Position::FaceDownDefense);
    place(&mut d, 1, 0, CELTIC, Position::FaceDownDefense);
    to_phase(&mut d, Phase::End);
    assert!((0..2).all(|p| d.players[p].monsters[0].as_ref().unwrap().position == ATT));
    next_turn(&mut d, Phase::Main1);
    place(&mut d, 0, 0, CELTIC, Position::FaceDownDefense);
    to_phase(&mut d, Phase::End);
    assert_eq!(d.players[0].monsters[0].as_ref().unwrap().position, ATT);
}

#[test]
fn cursed_sigils_and_curses_act_in_their_phases() {
    let mut d = duel_with(&["blood_crown", "scorched_clock"], &[], &[]);
    assert_eq!(change(&mut d, |d| to_phase(d, Phase::End)), (-600, 0));
    assert_eq!(change(&mut d, |d| { next_turn(d, Phase::Main1); next_turn(d, Phase::Main1) }), (0, -400));

    let mut d = duel_with(&["sands_of_time"], &[], &[]);
    to_phase(&mut d, Phase::End);
    assert_eq!((d.players[0].graveyard.len(), d.players[1].graveyard.len()), (2, 0));
    next_turn(&mut d, Phase::End);
    assert_eq!((d.players[0].graveyard.len(), d.players[1].graveyard.len()), (2, 2));

    let mut d = duel_with(&["poison_of_the_old_man"], &[], &[]);
    let c = change(&mut d, |d| to_phase(d, Phase::End));
    assert!([(500, 0), (-500, 0)].contains(&c), "{c:?}");

    for (id, n) in [("tax", 200), ("tax+", 500)] {
        let mut d = duel_with(&[id], &[], &[]);
        assert_eq!(change(&mut d, |d| to_phase(d, Phase::End)), (-n, 0));
    }
    for (id, n) in [("rain_of_mercy", 400), ("rain_of_mercy+", 800)] {
        let mut d = duel_with(&[], &[id], &[]);
        assert_eq!(change(&mut d, |d| next_turn(d, Phase::Main1)), (0, n));
    }
    // Miller: the first Standby Phase, once.
    let d = duel_with(&["miller"], &[], &[]);
    assert_eq!(d.players[0].graveyard.len(), 10);
    let mut d = duel_with(&["miller+"], &[], &[]);
    let n = d.players[0].graveyard.len();
    assert_eq!(n, (d.players[0].deck.len() + n) / 2);
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main1);
    assert_eq!(d.players[0].graveyard.len(), n);
}

// ---------------------------------------------------------------- Summons

#[test]
fn tailwind_answers_a_normal_summon_of_a_wind_monster_once_per_turn() {
    let mut d = duel_with(&["tailwind"], &[], &[BABY_DRAGON]);
    set_trap(&mut d, 1, 0, MST);
    set_trap(&mut d, 1, 1, FISSURE);
    place(&mut d, 0, 1, BABY_DRAGON, Position::FaceDownDefense);
    normal_summon(&mut d, BABY_DRAGON);
    run(&mut d);
    assert_eq!(d.players[1].spell_traps.iter().flatten().count(), 1);
    // The Flip Summon is this turn's second.
    d.apply(Action::FlipSummon { zone: 1 }).unwrap();
    run(&mut d);
    assert_eq!(d.players[1].spell_traps.iter().flatten().count(), 1);

    // A Flip Summon alone does.
    let mut d = duel_with(&["tailwind"], &[], &[]);
    set_trap(&mut d, 1, 0, MST);
    place(&mut d, 0, 1, BABY_DRAGON, Position::FaceDownDefense);
    d.apply(Action::FlipSummon { zone: 1 }).unwrap();
    run(&mut d);
    assert!(d.players[1].spell_traps[0].is_none());

    // Not an EARTH monster.
    let mut d = duel_with(&["tailwind"], &[], &[CELTIC]);
    set_trap(&mut d, 1, 0, MST);
    normal_summon(&mut d, CELTIC);
    run(&mut d);
    assert!(d.players[1].spell_traps[0].is_some());
}

#[test]
fn vanguard_call_and_its_fusion_summon_a_warrior() {
    let mut d = duel_with(&["vanguard_call"], &[], &[CELTIC, AXE_RAIDER, SILVER_FANG]);
    normal_summon(&mut d, CELTIC);
    run(&mut d);
    assert_eq!(monsters(&d, 0).len(), 2);
    let z = zone_of(&d, 0, AXE_RAIDER);
    assert_eq!(d.players[0].monsters[z].as_ref().unwrap().position, DEF);

    // The Special Summon doesn't set it off again.
    let mut d = duel_with(&["banner_of_the_vanguard"], &[], &[CELTIC, AXE_RAIDER, AXE_RAIDER]);
    normal_summon(&mut d, CELTIC);
    run(&mut d);
    assert_eq!(monsters(&d, 0).len(), 2);
    assert_eq!(stats(&d, 0, zone_of(&d, 0, CELTIC)), (1900, 1200));
}

#[test]
fn ritual_incense_draws_for_a_ritual_summon() {
    let mut d = duel_with(&["ritual_incense"], &[], &[BLACK_LUSTER_RITUAL, BLACK_LUSTER_SOLDIER, SUMMONED_SKULL, SUMMONED_SKULL]);
    activate(&mut d, BLACK_LUSTER_RITUAL, vec![]);
    run(&mut d);
    assert!(monsters(&d, 0).contains(&BLACK_LUSTER_SOLDIER));
    assert_eq!(d.players[0].hand.iter().filter(|&&c| c == SILVER_FANG).count(), 1);
}

#[test]
fn field_of_attraction_searches_another_magnet_warrior() {
    let mut d = duel_with(&["field_of_attraction"], &[], &[ALPHA]);
    d.players[0].deck = vec![SILVER_FANG, ALPHA, BETA, VALKYRION, SILVER_FANG].into();
    normal_summon(&mut d, ALPHA);
    run(&mut d);
    let held: Vec<CardId> = d.players[0].hand.iter().copied().collect();
    assert!(held == [BETA] || held == [VALKYRION], "{held:?}");
}

// ----------------------------------------------------------------- battle

#[test]
fn dragons_claws_and_wildfire_burn_for_the_monster_that_destroyed() {
    for (sigil, mine, burn) in [("dragons_claws", CURSE_OF_DRAGON, 500), ("dragons_claws", AXE_RAIDER, 0), ("wildfire", DARKFIRE_SOLDIER, 1000)] {
        let mut d = duel_with(&[sigil], &[], &[]);
        place(&mut d, 0, 0, mine, ATT);
        place(&mut d, 1, 0, CELTIC, DEF);
        assert_eq!(change(&mut d, battle), (0, -burn), "{sigil}");
    }
    // The opponent's own monster destroying mine isn't theirs to answer.
    let mut d = duel_with(&["dragons_claws"], &[], &[]);
    place(&mut d, 0, 0, SILVER_FANG, ATT);
    place(&mut d, 1, 0, CURSE_OF_DRAGON, ATT);
    assert_eq!(change(&mut d, battle), (-800, 0));
}

#[test]
fn stampede_and_titans_charge_attack_once_more() {
    for (sigil, mine, again) in [("stampede", REX, true), ("stampede", SUMMONED_SKULL, false), ("titans_charge", DARK_MAGICIAN, true), ("titans_charge", SUMMONED_SKULL, false)] {
        let mut d = duel_with(&[sigil], &[], &[]);
        place(&mut d, 0, 0, mine, ATT);
        place(&mut d, 1, 0, CELTIC, ATT);
        place(&mut d, 1, 1, CELTIC, ATT);
        battle(&mut d);
        assert_eq!(!attack_options(&d, 0).is_empty(), again, "{sigil} {mine}");
        if again {
            attack_monster(&mut d, 0, 1);
            run(&mut d);
            assert!(attack_options(&d, 0).is_empty(), "once per turn");
        }
    }
}

#[test]
fn riptide_returns_the_monster_that_destroyed_a_water_monster_once_per_duel() {
    let mut d = duel_with(&[], &["riptide"], &[]);
    place(&mut d, 0, 0, SUMMONED_SKULL, ATT);
    place(&mut d, 0, 1, SUMMONED_SKULL, ATT);
    place(&mut d, 1, 0, GREAT_WHITE, DEF);
    place(&mut d, 1, 1, GREAT_WHITE, DEF);
    battle(&mut d);
    assert_eq!(monsters(&d, 0).len(), 1);
    assert_eq!(d.players[0].hand.len(), 1);
    attack_monster(&mut d, 1, 1);
    run(&mut d);
    assert_eq!(monsters(&d, 0).len(), 1);
}

#[test]
fn ghost_destruction_banishes_for_battle_damage() {
    let mut d = duel_with(&["ghost_destruction"], &[], &[]);
    d.players[1].graveyard = vec![CELTIC].into();
    place(&mut d, 0, 0, SUMMONED_SKULL, ATT);
    to_phase(&mut d, Phase::Battle);
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Direct }).unwrap();
    run(&mut d);
    assert!(!in_grave(&d, 1, CELTIC));
    // No damage, no effect.
    let mut d = duel_with(&["ghost_destruction"], &[], &[]);
    place(&mut d, 0, 0, SUMMONED_SKULL, ATT);
    place(&mut d, 1, 0, CELTIC, DEF);
    battle(&mut d);
    assert!(in_grave(&d, 1, CELTIC));
}

// -------------------------------------------------------------- destroyed

#[test]
fn fire_monsters_burn_as_they_are_destroyed_and_sent_to_the_grave() {
    for (sigil, n) in [("funeral_pyre", 600), ("inferno_crown", 1000)] {
        let mut d = duel_with(&[sigil], &[], &[DARK_HOLE]);
        place(&mut d, 0, 0, DARKFIRE_SOLDIER, ATT);
        place(&mut d, 0, 1, DARKFIRE_SOLDIER, Position::FaceDownDefense);
        place(&mut d, 0, 2, CELTIC, ATT);
        place(&mut d, 1, 0, DARKFIRE_SOLDIER, ATT);
        assert_eq!(change(&mut d, |d| play(d, DARK_HOLE, &[])), (0, -2 * n), "{sigil}");
    }
    // By battle too.
    let mut d = duel_with(&[], &["funeral_pyre"], &[]);
    place(&mut d, 0, 0, SUMMONED_SKULL, ATT);
    place(&mut d, 1, 0, DARKFIRE_SOLDIER, DEF);
    assert_eq!(change(&mut d, battle), (-600, 0));
}

#[test]
fn infernal_recruiter_searches_once_per_duel() {
    let mut d = duel_with(&["infernal_recruiter"], &[], &[DARK_HOLE, DARK_HOLE]);
    d.players[0].deck = vec![SILVER_FANG, SANGAN, SANGAN, SUMMONED_SKULL].into();
    for _ in 0..2 {
        place(&mut d, 0, 0, SUMMONED_SKULL, ATT);
        play(&mut d, DARK_HOLE, &[]);
    }
    assert_eq!(d.players[0].hand.iter().copied().collect::<Vec<_>>(), [SANGAN]);
}

#[test]
fn token_martyrs_burns_for_each_token() {
    let mut d = duel_with(&["token_martyrs"], &[], &[DARK_HOLE]);
    place(&mut d, 0, 0, SHEEP_TOKEN, DEF);
    place(&mut d, 0, 1, SHEEP_TOKEN, DEF);
    place(&mut d, 0, 2, CELTIC, DEF);
    assert_eq!(change(&mut d, |d| play(d, DARK_HOLE, &[])), (0, -1000));
}

#[test]
fn master_and_apprentice_replaces_a_dark_magician() {
    let mut d = duel_with(&["master_and_apprentice"], &[], &[DARK_HOLE, DARK_MAGICIAN]);
    place(&mut d, 0, 0, DARK_MAGICIAN, ATT);
    play(&mut d, DARK_HOLE, &[]);
    assert_eq!(monsters(&d, 0), [DARK_MAGICIAN]);
}

// ------------------------------------------------------------------ cards

#[test]
fn parting_gift_draws_for_the_opponents_card_effects_only() {
    let mut d = duel_with(&[], &["parting_gift"], &[RAIGEKI, RAIGEKI]);
    place(&mut d, 1, 0, CELTIC, ATT);
    place(&mut d, 1, 1, CELTIC, ATT);
    play(&mut d, RAIGEKI, &[]);
    assert_eq!(d.players[1].hand.len(), 1, "once per turn");
    // My own effect.
    let mut d = duel_with(&["parting_gift"], &[], &[DARK_HOLE]);
    place(&mut d, 0, 0, CELTIC, ATT);
    play(&mut d, DARK_HOLE, &[]);
    assert_eq!(d.players[0].hand.len(), 0);
}

#[test]
fn hot_deck_mills_as_many_as_were_drawn() {
    let mut d = duel_with(&[], &["hot_deck"], &[POT_OF_GREED]);
    play(&mut d, POT_OF_GREED, &[]);
    assert_eq!(d.players[0].graveyard.len(), 3); // with Pot of Greed
    // The normal draw is one.
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main1);
    assert_eq!(d.players[0].graveyard.len(), 4);
}

#[test]
fn crump_card_answers_each_monster_returned() {
    let mut d = duel_with(&["crump_card"], &[], &[]);
    place(&mut d, 0, 0, PENGUIN_SOLDIER, Position::FaceDownDefense);
    place(&mut d, 0, 1, AXE_RAIDER, ATT);
    place(&mut d, 1, 0, CELTIC, ATT);
    place(&mut d, 1, 1, CELTIC, ATT);
    d.apply(Action::FlipSummon { zone: 0 }).unwrap();
    while let PromptKind::ChooseTargets { source } = d.prompt().kind {
        // Both of the opponent's.
        let targets = options_at(&d, source).into_iter().find(|t| t.iter().filter(|r| r.player == 1).count() == 2).unwrap_or_default();
        d.apply(Action::Activate { source, targets }).unwrap();
        pass_windows(&mut d);
    }
    assert!(monsters(&d, 1).is_empty());
    assert_eq!(atk(&d, 0, 1), 1700 + 1000);
}

// --------------------------------------------------------------------- LP

#[test]
fn suns_judgment_burns_half_the_lp_paid() {
    let mut d = duel_with(&["suns_judgment"], &[], &[PREMATURE_BURIAL]);
    d.players[0].graveyard = vec![CELTIC].into();
    assert_eq!(change(&mut d, |d| play(d, PREMATURE_BURIAL, &[])), (-800, -400));
}

#[test]
fn healing_echo_adds_to_every_gain_but_its_own() {
    let mut d = duel_with(&["healing_echo"], &[], &[DIAN_KETO]);
    assert_eq!(change(&mut d, |d| play(d, DIAN_KETO, &[])), (1200, 0));
    // Nor another copy's.
    let mut d = duel_with(&["healing_echo", "healing_echo"], &[], &[DIAN_KETO]);
    assert_eq!(change(&mut d, |d| play(d, DIAN_KETO, &[])), (1400, 0));
    // And a sigil's.
    let mut d = duel_with(&["healing_echo", "healing_spring"], &[], &[]);
    assert_eq!(change(&mut d, |d| { next_turn(d, Phase::Main1); next_turn(d, Phase::Main1) }), (400, 0));
}

/// Rule `healing-echo-and-vampires-feast`.
#[test]
fn healing_echo_and_vampires_feast_do_not_answer_each_other() {
    for (sigils, gain) in [(vec!["vampires_feast"], 1200), (vec!["healing_echo", "vampires_feast"], 1400)] {
        let mut d = duel_with(&sigils, &[], &[DIAN_KETO]);
        assert_eq!(change(&mut d, |d| play(d, DIAN_KETO, &[])), (gain, 0));
        // Nor do they add to the battle healing: half of Celtic Guardian's.
        place(&mut d, 0, 0, SUMMONED_SKULL, ATT);
        place(&mut d, 1, 0, CELTIC, DEF);
        assert_eq!(change(&mut d, battle), (700, 0), "{sigils:?}");
    }
    // The original ATK, and nothing for a monster with 0.
    let mut d = duel_with(&["vampires_feast"], &[], &[]);
    place(&mut d, 0, 0, SUMMONED_SKULL, ATT);
    place(&mut d, 1, 0, SHEEP_TOKEN, DEF);
    assert_eq!(change(&mut d, battle), (0, 0));
}

#[test]
fn infernal_tithe_answers_lp_paid_and_effect_damage() {
    let mut d = duel_with(&["infernal_tithe"], &[], &[PREMATURE_BURIAL]);
    d.players[0].graveyard = vec![CELTIC].into();
    place(&mut d, 0, 0, SUMMONED_SKULL, ATT);
    play(&mut d, PREMATURE_BURIAL, &[]);
    assert_eq!(atk(&d, 0, 0), 2900);

    let mut d = duel_with(&[], &["infernal_tithe"], &[HINOTAMA]);
    place(&mut d, 1, 0, SUMMONED_SKULL, ATT);
    play(&mut d, HINOTAMA, &[]);
    assert_eq!(atk(&d, 1, 0), 2900);
    next_turn(&mut d, Phase::Main1);
    assert_eq!(atk(&d, 1, 0), 2500);
}

// -------------------------------------------------------- the chain, order

#[test]
fn a_sigils_effect_starts_a_chain_that_can_be_answered() {
    let mut d = duel_with(&["eternal_flame"], &[], &[]);
    set_trap(&mut d, 1, 0, MST);
    set_trap(&mut d, 0, 0, FISSURE);
    enter(&mut d, Phase::End);
    let PromptKind::ChooseTargets { source } = d.prompt().kind else { panic!("{:?}", d.prompt()) };
    // Mandatory.
    assert!(!d.legal_actions().contains(&Action::Pass));
    d.apply(Action::Activate { source, targets: vec![] }).unwrap();
    assert_eq!(d.players[1].lp, 8000);
    assert!(respond(&mut d, CardRef::spell_trap(1, 0), |_| true), "the opponent may respond");
    run(&mut d);
    assert!(in_grave(&d, 0, FISSURE));
    assert_eq!(d.players[1].lp, 7800);
}

#[test]
fn sigils_go_on_the_chain_in_the_lists_order_unasked() {
    let order = |places: [u32; 2]| {
        let mut mine = sigil_cards(&["eternal_flame", "blood_crown"]);
        for (s, n) in mine.iter_mut().zip(places) {
            s.place = n;
        }
        let mut d = sigil_duel_of([mine, sigil_cards(&["disturbed_sleep"])]);
        d.players[0].hand.clear();
        d.players[1].hand.clear();
        place(&mut d, 0, 0, CELTIC, Position::FaceDownDefense);
        enter(&mut d, Phase::End);
        let mut order = Vec::new();
        while let PromptKind::ChooseTargets { source } = d.prompt().kind {
            order.push(source);
            d.apply(Action::Activate { source, targets: vec![] }).unwrap();
        }
        run(&mut d);
        assert_eq!(d.players[1].lp, 7800);
        order
    };
    // The turn player's, then the other player's; no question.
    let [flame, crown, sleep] = [CardRef::sigil(0, 0), CardRef::sigil(0, 1), CardRef::sigil(1, 0)];
    assert_eq!(order([9, 4]), [crown, flame, sleep]);
    assert_eq!(order([4, 9]), [flame, crown, sleep]);
    // Not in the lists: as they stand in the zone.
    assert_eq!(order([0, 0]), [flame, crown, sleep]);
}

#[test]
fn the_lists_put_curses_before_sigils() {
    let data = rogue_data();
    let (last_curse, second) = (data.curses.last().unwrap().id.clone(), data.sigils[1].id.clone());
    let named = |id: &str| SigilCard { id: id.into(), ..Default::default() };
    let mut cfg = DuelConfig { sigils: [vec![named(&second), named(&format!("{last_curse}+")), named("made_up")], vec![named(&format!("{second}@"))]], ..Default::default() };
    data.place_sigils(&mut cfg);
    let n = data.curses.len() as u32;
    assert_eq!(cfg.sigils.map(|l| l.iter().map(|s| s.place).collect::<Vec<_>>()), [vec![n + 2, n, 0], vec![n + 2]]);
}

#[test]
fn copies_of_one_sigil_are_not_ordered() {
    let mut d = duel_with(&["eternal_flame", "eternal_flame"], &[], &[]);
    enter(&mut d, Phase::End);
    assert!(d.declare_options().is_none());
    assert_eq!(change(&mut d, |d| { run(d); }), (0, -400));
}

#[test]
fn mandatory_effects_go_on_the_chain_before_optional_ones() {
    // Typhoon ("You can") is the other player's; both Spells/Traps are there.
    let mut d = duel_with(&["eternal_flame"], &["typhoon", "disturbed_sleep"], &[]);
    set_trap(&mut d, 0, 0, FISSURE);
    set_trap(&mut d, 1, 0, FISSURE);
    place(&mut d, 0, 0, CELTIC, Position::FaceDownDefense);
    enter(&mut d, Phase::End);
    let mut order = Vec::new();
    while let PromptKind::ChooseTargets { source } = d.prompt().kind {
        order.push(source);
        let targets = options_at(&d, source).remove(0);
        d.apply(Action::Activate { source, targets }).unwrap();
    }
    assert_eq!(order, [CardRef::sigil(0, 0), CardRef::sigil(1, 1), CardRef::sigil(1, 0)]);
}

#[test]
fn a_sigil_answers_the_opponents_activation_on_the_same_chain() {
    let src = r#"sigil vampires_feast { effect { label: "a"; condition: [ when(activated($opp)) ]; limit: once_per_turn; resolve: [ damage($opp, 300) ]; } }"#;
    let mut d = scripted(&[], &["vampires_feast"], src);
    to_phase(&mut d, Phase::Main1);
    d.players[0].hand = vec![DIAN_KETO, DIAN_KETO].into();
    activate(&mut d, DIAN_KETO, vec![]);
    let PromptKind::ChooseTargets { source } = d.prompt().kind else { panic!("{:?}", d.prompt()) };
    assert_eq!(source, CardRef::sigil(1, 0));
    // It is above Dian Keto on the chain: the damage comes first.
    let mut ev = d.apply(Action::Activate { source, targets: vec![] }).unwrap();
    ev.extend(run(&mut d));
    assert_eq!(d.players[0].lp, 8000 - 300 + 1000);
    // Once per turn.
    play(&mut d, DIAN_KETO, &[]);
    assert_eq!(d.players[0].lp, 9700);
}

#[test]
fn sigils_do_not_answer_each_others_activations() {
    let src = r#"sigil vampires_feast { effect { label: "a"; condition: [ when(activated($user | $opp)) ]; resolve: [ gain_lp($user, 100) ]; } }"#;
    let mut d = scripted(&["vampires_feast"], &["vampires_feast"], src);
    to_phase(&mut d, Phase::Main1);
    d.players[0].hand = vec![DIAN_KETO].into();
    play(&mut d, DIAN_KETO, &[]);
    assert_eq!(lp(&d), (9100, 8100));
}

#[test]
fn a_sigil_acts_before_the_normal_draw() {
    let src = r#"sigil destiny_draw { effect { label: "a"; condition: [ when(normal_draw($user)) ]; resolve: [ gain_lp($user, 100 * count(card, $user.hand)) ]; } }"#;
    let mut d = scripted(&["destiny_draw"], &[], src);
    to_phase(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main1);
    d.players[0].hand = vec![CELTIC, CELTIC].into();
    let was = d.players[0].lp;
    next_turn(&mut d, Phase::Main1);
    assert_eq!(d.players[0].lp, was + 200, "before the draw");
    assert_eq!(d.players[0].hand.len(), 3);
}

#[test]
fn an_effect_without_a_chain_happens_at_once() {
    let src = r#"sigil healing_spring { effect { label: "a"; maintenance: true; condition: [ during($user.standby_phase) ]; limit: once_per_turn; resolve: [ gain_lp($user, 200) ]; } }
sigil vampires_feast { effect { label: "a"; maintenance: true; condition: [ when(battle_damage($user.monster_zone, $opp)) ]; resolve: [ gain_lp($user, $event.amount / 2) ]; } }"#;
    let mut d = scripted(&["healing_spring", "vampires_feast"], &[], src);
    while d.phase != Phase::Standby {
        d.apply(Action::NextPhase).unwrap();
    }
    assert!(d.chain().is_empty());
    assert_eq!(d.players[0].lp, 8200);
    to_phase(&mut d, Phase::Main1);
    d.turn = 3;
    place(&mut d, 0, 0, SUMMONED_SKULL, ATT);
    place(&mut d, 1, 0, SILVER_FANG, ATT);
    battle(&mut d);
    assert_eq!(lp(&d), (8200 + 650, 8000 - 1300));
}

#[test]
fn leaving_the_field_the_battle_phase_and_an_attack() {
    let src = r#"sigil storm_conduit { effect { label: "a"; condition: [ when(monster_left_field($user)) ]; resolve: [ gain_lp($user, 100) ]; } }
sigil vampires_feast { effect { label: "a"; condition: [ during($user.battle_phase_start) ]; resolve: [ gain_lp($user, 10) ]; } }
sigil destiny_draw { effect { label: "a"; condition: [ when(attack_declared($user)), count(monster, $event.by) > 0 ]; resolve: [ gain_lp($user, 1) ]; } }"#;
    let mut d = scripted(&["storm_conduit", "vampires_feast", "destiny_draw"], &[], src);
    to_phase(&mut d, Phase::Main1);
    d.turn = 3;
    d.players[0].hand = vec![DARK_HOLE].into();
    place(&mut d, 0, 0, SUMMONED_SKULL, ATT);
    place(&mut d, 1, 0, CELTIC, DEF);
    battle(&mut d);
    assert_eq!(d.players[0].lp, 8011);
    to_phase(&mut d, Phase::Main2);
    play(&mut d, DARK_HOLE, &[]);
    assert_eq!(d.players[0].lp, 8111);
}

/// Rule `sigils-are-not-cards`: Lord of D. keeps cards, not sigils, from
/// targeting Dragons.
#[test]
fn no_card_protects_from_a_sigils_target() {
    let src = r#"sigil vampires_feast { effect { label: "a"; condition: [ during($user.end_phase) ]; resolve: [ target(face_up & race == DRAGON, 1, $opp.monster_zone, 1), destroy($target.1) ]; } }"#;
    let mut d = scripted(&["vampires_feast"], &[], src);
    to_phase(&mut d, Phase::Main1);
    place(&mut d, 1, 0, 17985575, ATT); // Lord of D.
    place(&mut d, 1, 1, CURSE_OF_DRAGON, ATT);
    to_phase(&mut d, Phase::End);
    assert!(in_grave(&d, 1, CURSE_OF_DRAGON));
}

/// A Duel between AIs that both have the sigils `ids`, until turn `last`.
fn ai_duel(ids: &[&str], seed: u64, last: u32) {
    let deck: Vec<CardId> = [CELTIC, AXE_RAIDER, BABY_DRAGON, DARKFIRE_SOLDIER, REX, GREAT_WHITE, SANGAN, SKULL_SERVANT, FIREGRASS, ALPHA, DARK_HOLE, POT_OF_GREED, MST, HINOTAMA, DIAN_KETO, PREMATURE_BURIAL, PENGUIN_SOLDIER, LIBRARY, FISSURE, BETA].repeat(2);
    let rules = concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/data/ai/2004.json");
    let mut agents = [RuleAgent::load(rules).unwrap(), RuleAgent::load(rules).unwrap()];
    let cfg = DuelConfig { seed, sigils: [sigil_cards(ids), sigil_cards(ids)], ..Default::default() };
    let (mut d, _) = Duel::new(db(), [deck.clone(), deck], cfg).unwrap();
    let mut n = 0;
    while d.result.is_none() && d.turn < last {
        let p = d.prompt().player;
        let legal = d.legal_actions();
        let a = agents[p].choose(&d, &legal);
        d.apply(a).unwrap();
        n += 1;
        assert!(n < 6000, "{ids:?}, seed {seed}: it goes on forever: turn {}, {:?}", d.turn, d.prompt());
    }
}

/// The scripted sigils and curses.
fn scripted_ids() -> Vec<String> {
    let (data, db) = (rogue_data(), db());
    data.sigils.iter().map(|s| s.id.clone()).chain(data.curses.iter().map(|c| c.id.clone())).filter(|i| db.sigil_scripted(i)).collect()
}

/// Every scripted sigil and curse at once, on both sides: the first turn (a
/// Duel with them all is over in the next one).
#[test]
fn the_ai_plays_a_turn_with_every_scripted_sigil() {
    let mut ids = scripted_ids();
    // They turn or kill everything too soon to see the others.
    ids.retain(|i| !["miller", "sands_of_time", "hot_deck"].contains(&i.as_str()));
    ai_duel(&ids.iter().map(String::as_str).collect::<Vec<_>>(), 0, 2);
}

/// Each scripted sigil and curse in Duels of 11 turns: 12 or so on both
/// sides, those far apart in the data, in 4 threads.
#[test]
fn the_ai_plays_duels_with_groups_of_sigils() {
    let ids = scripted_ids();
    let groups = ids.len().div_ceil(12);
    std::thread::scope(|s| {
        for t in 0..4 {
            let ids = &ids;
            s.spawn(move || {
                for g in (t..groups).step_by(4) {
                    let group: Vec<&str> = ids.iter().skip(g).step_by(groups).map(String::as_str).collect();
                    ai_duel(&group, g as u64, 12);
                }
            });
        }
    });
}

/// Each condition in YGOSCRIPT.md's table for sigils compiles.
#[test]
fn every_documented_event_compiles() {
    let doc = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../docs/cards/YGOSCRIPT.md")).unwrap();
    let table = doc.split("| Condition | `$event.card` |").nth(1).expect("the table");
    let events: Vec<&str> = table
        .lines()
        .skip(2)
        .take_while(|l| l.starts_with('|'))
        .flat_map(|l| l.split(" | ").next().unwrap().split('`').skip(1).step_by(2))
        .filter(|c| c.starts_with("when(") || c.starts_with("during("))
        .collect();
    assert!(events.len() >= 16, "{events:?}");
    for e in events {
        let e = e.replace("\\|", "|");
        // The optional argument, with one of its values, and without it.
        let forms = match (e.find('['), e.find(']')) {
            (Some(a), Some(b)) => vec![format!("{}{}", &e[..a], &e[b + 1..]), format!("{}, by = battle{}", &e[..a], &e[b + 1..]), format!("{}, by = effect{}", &e[..a], &e[b + 1..])],
            _ => vec![e],
        };
        for f in forms {
            scripted(&["vampires_feast"], &[], &format!("sigil vampires_feast {{ effect {{ label: \"a\"; condition: [ {f} ]; resolve: [ draw($user, 1) ]; }} }}"));
        }
    }
}
