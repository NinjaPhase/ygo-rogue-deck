//! What a run brings into a Duel and takes out of it: choices made for
//! sigils, coins and dice, counts from earlier Duels, and Phoenix Feather
//! (rules `coin-and-die-sigils`, `phoenix-feather`, `counts-across-duels`).
//! The odds themselves: `engine/luck.rs`.

use duel_core::rogue::{Chosen, DuelStats, RogueRun};
use duel_core::*;

use crate::common::*;

const SILVER_FANG: CardId = 90357090; // 1200/800
const AXE_RAIDER: CardId = 48305365; // 1700
const SUMMONED_SKULL: CardId = 70781052; // 2500, L6
const HINOTAMA: CardId = 46130346; // 500 damage
const GRACEFUL_DICE: CardId = 74137509; // Quick-Play: 100 ATK for each
const SKULL_DICE: CardId = 126218;
const DICE_JAR: CardId = 3549275;
const DICE_RE_ROLL: CardId = 83241722;
const SECOND_COIN_TOSS: CardId = 36562627;
const FIEND_COMEDIAN: CardId = 81172176;
const SKULL_ARCHFIEND: CardId = 61370518; // rolls 1, 3, 6
const SOUL_TAKER: CardId = 81510157;
const SELF_DESTRUCT_BUTTON: CardId = 57585212;
const RITUAL: CardId = 55761792;
const SOLDIER: CardId = 5405694;
const PREMATURE_BURIAL: CardId = 70828912; // 800 LP

const ATT: Position = Position::FaceUpAttack;
const DOWN: Position = Position::FaceDownDefense;

/// Turn 3's Main Phase 1 with those sigils, `hand`, and an empty hand
/// across.
fn with(mine: Vec<SigilCard>, theirs: Vec<SigilCard>, hand: &[CardId], seed: u64) -> Duel {
    let deck = vec![SILVER_FANG; 40];
    let cfg = DuelConfig { sigils: [mine, theirs], seed, ..Default::default() };
    let (mut d, _) = Duel::new(db(), [deck.clone(), deck], cfg).unwrap();
    to_phase(&mut d, Phase::Main1);
    d.turn = 3;
    d.players[0].hand = hand.to_vec().into();
    d.players[1].hand.clear();
    d
}

fn duel_with(mine: &[&str], theirs: &[&str], hand: &[CardId]) -> Duel {
    with(sigil_cards(mine), sigil_cards(theirs), hand, 1)
}

fn chose(id: &str, choice: &str) -> SigilCard {
    SigilCard { choice: Some(choice.into()), ..sigil_cards(&[id]).remove(0) }
}

fn counted(id: &str, carried: u32) -> SigilCard {
    SigilCard { carried, ..sigil_cards(&[id]).remove(0) }
}

fn dice(ev: &[Event]) -> Vec<(PlayerId, u8)> {
    ev.iter().filter_map(|e| if let Event::DiceRolled { player, result } = e { Some((*player, *result)) } else { None }).collect()
}

fn coins(ev: &[Event]) -> Vec<bool> {
    ev.iter().filter_map(|e| if let Event::CoinToss { results, .. } = e { Some(results.clone()) } else { None }).flatten().collect()
}

/// Do `a`, use every trigger, and answer what is asked with `say`. The
/// events, and who was asked.
fn act(d: &mut Duel, a: Action, mut say: impl FnMut(&Duel) -> Action) -> (Vec<Event>, Vec<PlayerId>) {
    let (mut ev, mut asked) = (d.apply(a).unwrap(), Vec::new());
    loop {
        match d.prompt().kind {
            PromptKind::Window { .. } => ev.extend(d.apply(Action::Pass).unwrap()),
            PromptKind::Ask { .. } | PromptKind::Declare { .. } => {
                asked.push(d.prompt().player);
                let a = say(d);
                ev.extend(d.apply(a).unwrap());
            }
            PromptKind::CallCoin { .. } => ev.extend(d.apply(Action::CallCoin { heads: true }).unwrap()),
            PromptKind::ChooseTargets { source } => {
                let targets = options_at(d, source).into_iter().next().unwrap_or_default();
                ev.extend(d.apply(Action::Activate { source, targets }).unwrap());
            }
            _ => return (ev, asked),
        }
    }
}

fn yes(_: &Duel) -> Action {
    Action::Answer { yes: true }
}

fn no(_: &Duel) -> Action {
    Action::Answer { yes: false }
}

/// Activate the card in hand, with those targets.
fn play(d: &Duel, id: CardId, targets: &[CardRef]) -> Action {
    let source = hand_ref(d, 0, id);
    let targets = options_at(d, source).into_iter().find(|o| o.ends_with(targets)).expect("it can be activated");
    Action::Activate { source, targets }
}

fn trap(zone: usize) -> Action {
    Action::Activate { source: CardRef::spell_trap(0, zone), targets: vec![] }
}

/// Graceful Dice, answering with `say`.
fn roll(d: &mut Duel, say: impl FnMut(&Duel) -> Action) -> (Vec<Event>, Vec<PlayerId>) {
    let a = play(d, GRACEFUL_DICE, &[]);
    act(d, a, say)
}

/// To the End Phase, answering with `say`.
fn to_end(d: &mut Duel, mut say: impl FnMut(&Duel) -> Action) -> (Vec<Event>, Vec<PlayerId>) {
    let mut all = (Vec::new(), Vec::new());
    while d.phase != Phase::End {
        let (ev, asked) = act(d, Action::NextPhase, &mut say);
        all.0.extend(ev);
        all.1.extend(asked);
    }
    all
}

// ---------------------------------------------------- toss or roll again

#[test]
fn lets_go_gambling_rolls_again_once_per_turn_whatever_the_copies() {
    let mut d = duel_with(&["lets_go_gambling", "lets_go_gambling"], &[], &[GRACEFUL_DICE; 3]);
    place(&mut d, 0, 0, SILVER_FANG, ATT);
    // Said no: it isn't used.
    let (ev, asked) = roll(&mut d, no);
    assert_eq!((dice(&ev).len(), asked), (1, vec![0]));
    let before = atk(&d, 0, 0);
    let (ev, asked) = roll(&mut d, yes);
    let rolled = dice(&ev);
    assert_eq!((rolled.len(), asked), (2, vec![0]));
    assert_eq!(atk(&d, 0, 0) - before, i32::from(rolled[1].1) * 100, "the second result counts");
    let (ev, asked) = roll(&mut d, yes);
    assert_eq!((dice(&ev).len(), asked), (1, vec![]));
}

#[test]
fn lets_go_gambling_is_not_for_the_opponents_rolls() {
    let mut d = duel_with(&[], &["lets_go_gambling"], &[GRACEFUL_DICE]);
    place(&mut d, 0, 0, SILVER_FANG, ATT);
    assert_eq!(roll(&mut d, yes).1, Vec::<PlayerId>::new());
}

#[test]
fn lets_go_gambling_and_second_coin_toss_each_offer_a_called_coin_again() {
    let mut d = duel_with(&["lets_go_gambling"], &[], &[]);
    d.players[1].graveyard = vec![SILVER_FANG].into();
    up(&mut d, 0, 0, SECOND_COIN_TOSS);
    set_trap(&mut d, 0, 1, FIEND_COMEDIAN);
    let (ev, asked) = act(&mut d, trap(1), yes);
    let tossed = coins(&ev);
    assert_eq!((tossed.len(), asked), (3, vec![0, 0]));
    // Called Heads: right, the opponent's GY is banished.
    assert_eq!(d.players[1].graveyard.is_empty(), tossed[2]);
}

#[test]
fn in_dice_jar_lets_go_gambling_rolls_both_dice_again_for_its_user() {
    // Not for the opponent's Dice Jar.
    let mut d = duel_with(&[], &["lets_go_gambling"], &[]);
    place(&mut d, 0, 0, DICE_JAR, DOWN);
    assert_eq!(act(&mut d, Action::FlipSummon { zone: 0 }, yes).1, Vec::<PlayerId>::new());

    let mut d = duel_with(&["lets_go_gambling"], &[], &[]);
    place(&mut d, 0, 0, DICE_JAR, DOWN);
    let mut first = true;
    let (ev, _) = act(&mut d, Action::FlipSummon { zone: 0 }, |_| Action::Answer { yes: std::mem::take(&mut first) });
    let rolled = dice(&ev);
    assert_eq!(rolled.iter().map(|r| r.0).take(4).collect::<Vec<_>>(), [0, 1, 0, 1]);
    let lost = 8000 - d.players[0].lp.min(d.players[1].lp);
    assert!(lost > 0, "someone lost the roll");
}

#[test]
fn dice_re_roll_works_on_dice_jar_and_rolls_both_again() {
    let mut d = duel_with(&[], &[], &[]);
    set_trap(&mut d, 0, 1, DICE_RE_ROLL);
    place(&mut d, 0, 0, DICE_JAR, DOWN);
    act(&mut d, trap(1), yes);
    let (ev, asked) = act(&mut d, Action::FlipSummon { zone: 0 }, yes);
    assert_eq!(asked, vec![0]);
    assert_eq!(dice(&ev).iter().map(|r| r.0).take(4).collect::<Vec<_>>(), [0, 1, 0, 1]);
}

// ----------------------------------------------------- Divine Gambler

#[test]
fn divine_gambler_chooses_dice_and_coins() {
    let mut d = duel_with(&["divine_gambler"], &[], &[GRACEFUL_DICE; 2]);
    place(&mut d, 0, 0, SILVER_FANG, ATT);
    for n in [5u8, 2] {
        let before = atk(&d, 0, 0);
        let (ev, asked) = roll(&mut d, |d| {
            assert_eq!(d.declare_options().unwrap().1, ["1", "2", "3", "4", "5", "6"]);
            Action::Declare { index: n - 1 }
        });
        assert_eq!((dice(&ev), asked), (vec![(0, n)], vec![0]));
        assert_eq!(atk(&d, 0, 0) - before, i32::from(n) * 100);
    }
    // Every toss of the turn, once each.
    for (index, lp) in [(0, 9000), (1, 7000)] {
        let mut d = duel_with(&["divine_gambler", "poison_of_the_old_man", "poison_of_the_old_man"], &[], &[]);
        let mut asked = 0;
        to_end(&mut d, |d| {
            let toss = d.declare_options().unwrap().1 == ["Heads", "Tails"];
            asked += usize::from(toss);
            Action::Declare { index: if toss { index } else { 0 } }
        });
        assert_eq!((asked, d.players[0].lp), (2, lp));
    }
}

#[test]
fn divine_gambler_in_dice_jar_chooses_its_users_own_die() {
    let mut d = duel_with(&["divine_gambler"], &[], &[]);
    place(&mut d, 0, 0, DICE_JAR, DOWN);
    let (ev, asked) = act(&mut d, Action::FlipSummon { zone: 0 }, |_| Action::Declare { index: 5 });
    assert!(asked.iter().all(|&p| p == 0) && !asked.is_empty());
    assert!(dice(&ev).iter().filter(|r| r.0 == 0).all(|r| r.1 == 6));
    assert_eq!((d.players[0].lp, d.players[1].lp), (8000, 2000), "a 6 never loses");
    // The opponent's Dice Jar: they aren't asked about their die.
    let mut d = duel_with(&[], &["divine_gambler"], &[]);
    place(&mut d, 0, 0, DICE_JAR, DOWN);
    assert_eq!(act(&mut d, Action::FlipSummon { zone: 0 }, yes).1, Vec::<PlayerId>::new());
}

#[test]
fn an_archfiends_die_can_be_chosen_and_rolled_again() {
    let start = |theirs: &[&str]| {
        let mut d = duel_with(&[], theirs, &[SOUL_TAKER]);
        place(&mut d, 1, 2, SKULL_ARCHFIEND, ATT);
        let a = play(&d, SOUL_TAKER, &[CardRef::monster(1, 2)]);
        (d, a)
    };
    for (index, saved) in [(0, true), (1, false)] {
        let (mut d, a) = start(&["divine_gambler"]);
        let (ev, asked) = act(&mut d, a, |_| Action::Declare { index });
        assert_eq!((dice(&ev).len(), asked), (1, vec![1]));
        assert_eq!(monster(&d, 1, 2).is_some(), saved);
        assert!(in_grave(&d, 0, SOUL_TAKER));
    }
    let (mut d, a) = start(&["lets_go_gambling"]);
    let (ev, asked) = act(&mut d, a, yes);
    let rolled = dice(&ev);
    assert_eq!((rolled.len(), asked), (2, vec![1]));
    assert_eq!(monster(&d, 1, 2).is_some(), [1, 3, 6].contains(&rolled[1].1));
}

// ------------------------------------------ Jester's Coin, the two Dice

#[test]
fn jesters_coin_lasts_until_the_next_standby_phase() {
    let mut seen = [false; 2];
    for seed in 0..8 {
        let mut d = with(sigil_cards(&["jesters_coin"]), vec![], &[], seed);
        place(&mut d, 1, 0, SILVER_FANG, ATT);
        next_turn(&mut d, Phase::Main1);
        let mut before = None;
        for _ in 0..3 {
            // Its player's Standby Phase tosses.
            let turn = d.turn;
            while d.turn == turn {
                d.apply(if d.phase == Phase::End { Action::EndTurn } else { Action::NextPhase }).unwrap();
            }
            d.players[0].hand.clear();
            place(&mut d, 0, 0, SILVER_FANG, ATT);
            if let Some(v) = before {
                assert_eq!(stats(&d, 0, 0), v, "the last toss until then");
            }
            let mut ev = Vec::new();
            while d.phase != Phase::Main1 {
                ev.extend(run(&mut d));
                ev.extend(d.apply(Action::NextPhase).unwrap());
            }
            let tossed = coins(&ev);
            assert_eq!(tossed.len(), 1);
            seen[usize::from(tossed[0])] = true;
            let v = if tossed[0] { (1500, 1100) } else { (900, 500) };
            assert_eq!(stats(&d, 0, 0), v);
            assert_eq!(stats(&d, 1, 0), (1200, 800));
            // One that comes later too, and in the opponent's turn.
            next_turn(&mut d, Phase::Main1);
            place(&mut d, 0, 1, SILVER_FANG, ATT);
            assert_eq!(stats(&d, 0, 1), v);
            before = Some(v);
        }
    }
    assert_eq!(seen, [true, true]);
}

#[test]
fn graceful_and_skull_dice_answers_the_first_die_of_each_turn() {
    let mut d = duel_with(&["graceful_skull_dice"], &[], &[GRACEFUL_DICE; 2]);
    place(&mut d, 0, 0, SUMMONED_SKULL, ATT);
    place(&mut d, 1, 0, SILVER_FANG, ATT);
    let n = i32::from(dice(&roll(&mut d, yes).0)[0].1) * 100;
    assert_eq!(d.players[0].lp, 8000 + n);
    assert_eq!(atk(&d, 0, 0), 2500, "+{n} and -{n}");
    assert_eq!(atk(&d, 1, 0), 1200);
    let m = i32::from(dice(&roll(&mut d, yes).0)[0].1) * 100;
    assert_eq!((d.players[0].lp, atk(&d, 0, 0)), (8000 + n, 2500 + m));
    next_turn(&mut d, Phase::Main1);
    assert_eq!(atk(&d, 0, 0), 2500);
    // The opponent's die is theirs.
    let mut d = duel_with(&[], &["graceful_skull_dice"], &[]);
    place(&mut d, 1, 0, SUMMONED_SKULL, ATT);
    set_trap(&mut d, 0, 0, SKULL_DICE);
    d.apply(Action::Activate { source: CardRef::spell_trap(0, 0), targets: vec![] }).unwrap();
    run(&mut d);
    assert_eq!(d.players[1].lp, 8000);
}

#[test]
fn graceful_and_skull_dice_reads_the_die_that_stands() {
    let mut d = duel_with(&["graceful_skull_dice", "lets_go_gambling"], &[], &[GRACEFUL_DICE]);
    place(&mut d, 0, 0, SUMMONED_SKULL, ATT);
    let rolled = dice(&roll(&mut d, yes).0);
    assert_eq!(rolled.len(), 2);
    assert_eq!(d.players[0].lp, 8000 + i32::from(rolled[1].1) * 100);
    // Dice Jar's ties are more rolls, not more first ones.
    for seed in 0..12 {
        let mut d = with(sigil_cards(&["graceful_skull_dice"]), vec![], &[], seed);
        d.players[0].lp = 20000;
        place(&mut d, 0, 0, DICE_JAR, DOWN);
        let rolled = dice(&act(&mut d, Action::FlipSummon { zone: 0 }, yes).0);
        let (a, b) = (rolled[rolled.len() - 2].1, rolled[rolled.len() - 1].1);
        let hit = |n: u8| if n == 6 { 6000 } else { i32::from(n) * 500 };
        let lost = if a < b { hit(b) } else { 0 };
        assert_eq!(d.players[0].lp, 20000 - lost + i32::from(rolled[0].1) * 100, "{rolled:?}");
        // The die rolled for the opponent's Dice Jar isn't one you roll.
        let mut d = with(vec![], sigil_cards(&["graceful_skull_dice"]), &[], seed);
        d.players[1].lp = 20000;
        place(&mut d, 0, 0, DICE_JAR, DOWN);
        act(&mut d, Action::FlipSummon { zone: 0 }, yes);
        assert!(d.players[1].lp <= 20000 && (20000 - d.players[1].lp) % 500 == 0);
    }
}

// ----------------------------------------------- counts across Duels

#[test]
fn ritual_summons_count_on_from_earlier_duels() {
    let mut d = with(vec![counted("ritual_scar", 2)], vec![], &[RITUAL, SOLDIER, SUMMONED_SKULL, SUMMONED_SKULL], 1);
    place(&mut d, 0, 4, SILVER_FANG, ATT);
    assert_eq!(atk(&d, 0, 4), 1200 - 300 + 200);
    activate(&mut d, RITUAL, vec![]);
    run(&mut d);
    assert!(monsters(&d, 0).contains(&SOLDIER));
    assert_eq!(atk(&d, 0, zone_of(&d, 0, SOLDIER)), 3000 - 300 + 300);

    let mut d = with(vec![counted("grand_ritual_altar", 3)], vec![], &[RITUAL, SOLDIER, SUMMONED_SKULL, SUMMONED_SKULL], 1);
    place(&mut d, 1, 0, SILVER_FANG, ATT);
    activate(&mut d, RITUAL, vec![]);
    run(&mut d);
    assert_eq!(atk(&d, 0, zone_of(&d, 0, SOLDIER)), 3000 + 800);
    assert_eq!(atk(&d, 1, 0), 1200);
    assert_eq!(d.players[0].hand.iter().filter(|&&c| c == SILVER_FANG).count(), 1, "and draws 1");
}

#[test]
fn ominous_clock_drops_with_the_turns_of_every_duel() {
    let hit = |carried: u32| {
        let mut d = with(vec![counted("ominous_clock", carried)], vec![], &[], 1);
        next_turn(&mut d, Phase::Main1); // turn 4, the opponent's
        assert_eq!(d.players[0].lp, 8000);
        d.players[1].lp - 8000
    };
    assert_eq!(hit(0), -600);
    assert_eq!(hit(5), -600, "turn 9");
    assert_eq!(hit(6), -500, "turn 10");
    assert_eq!(hit(56), 0, "turn 60");
    assert_eq!(hit(76), 200, "turn 80");
}

// -------------------------------------------------------------- Phoenix

#[test]
fn phoenix_feather_saves_its_player_once() {
    for id in ["phoenix_feather", "sacred_phoenix"] {
        let mut d = duel_with(&[], &[id], &[HINOTAMA; 5]);
        d.players[1].lp = 500;
        let a = play(&d, HINOTAMA, &[]);
        let ev = act(&mut d, a, yes).0;
        assert!(ev.iter().any(|e| matches!(e, Event::SavedAtZero { player: 1, sigil, lp: 1000, .. } if sigil == id)));
        assert_eq!((d.players[1].lp, d.is_over()), (1000, false));
        activate(&mut d, HINOTAMA, vec![]);
        run(&mut d);
        assert_eq!(d.players[1].lp, 500);
        activate(&mut d, HINOTAMA, vec![]);
        run(&mut d);
        assert_eq!(d.result, Some(DuelResult::Win { winner: 0, reason: WinReason::LifePoints }));
    }
    // Two of them, one after the other.
    let mut d = duel_with(&[], &["phoenix_feather", "sacred_phoenix"], &[HINOTAMA; 5]);
    for lp in [1000, 1000] {
        d.players[1].lp = 100;
        activate(&mut d, HINOTAMA, vec![]);
        run(&mut d);
        assert_eq!(d.players[1].lp, lp);
    }
}

#[test]
fn phoenix_feather_saves_from_battle_costs_and_self_destruct_button() {
    let mut d = duel_with(&[], &["phoenix_feather"], &[]);
    d.players[1].lp = 300;
    place(&mut d, 0, 0, AXE_RAIDER, ATT);
    to_phase(&mut d, Phase::Battle);
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Direct }).unwrap();
    run(&mut d);
    assert_eq!((d.players[1].lp, d.is_over()), (1000, false));
    // All its LP paid.
    let mut d = duel_with(&["phoenix_feather"], &[], &[PREMATURE_BURIAL]);
    d.players[0].lp = 800;
    d.players[0].graveyard = vec![SILVER_FANG].into();
    activate(&mut d, PREMATURE_BURIAL, vec![CardRef { player: 0, loc: Location::Grave, idx: 0 }]);
    run(&mut d);
    assert_eq!((d.players[0].lp, d.is_over()), (1000, false));
    // Both players' LP become 0: only the other loses.
    let mut d = duel_with(&["phoenix_feather"], &[], &[]);
    d.players[0].lp = 100;
    set_trap(&mut d, 0, 0, SELF_DESTRUCT_BUTTON);
    d.apply(Action::Activate { source: CardRef::spell_trap(0, 0), targets: vec![] }).unwrap();
    run(&mut d);
    assert_eq!(d.result, Some(DuelResult::Win { winner: 0, reason: WinReason::LifePoints }));
    assert_eq!(d.players[0].lp, 1000);
}

// -------------------------------------------------- the run, both ways

fn holding(ids: &[&str]) -> RogueRun {
    let mut run = RogueRun::new(&rogue_data(), 1);
    run.sigils = ids.iter().map(|s| s.to_string()).collect();
    run
}

#[test]
fn a_run_gives_its_choices_and_counts_to_the_duel() {
    let (data, db) = (rogue_data(), db());
    let mut run = RogueRun::new(&data, 1);
    for (id, value, choice) in [("weighted_coins", Chosen::Coin(false), "Tails"), ("weighted_dice", Chosen::Die(4), "4")] {
        run.add_sigil(&data, id);
        run.answer_choice(value).unwrap();
        assert_eq!(run.duel_card(data.sigil(id).unwrap(), &db).unwrap().choice.as_deref(), Some(choice));
    }
    let mut run = holding(&["ritual_scar", "ominous_clock"]);
    let mut st = DuelStats::new(8000);
    (st.rituals, st.turn) = (2, 7);
    run.record_duel(true, &st, &data);
    run.record_duel(true, &st, &data);
    let carried = |id: &str| run.duel_card(data.sigil(id).unwrap(), &db).unwrap().carried;
    assert_eq!([carried("ritual_scar"), carried("grand_ritual_altar"), carried("ominous_clock"), carried("jesters_coin")], [4, 4, 14, 0]);
}

#[test]
fn only_the_phoenix_that_saved_its_player_is_used_up_or_pays() {
    let data = rogue_data();
    let saved = |ids: &[&str]| {
        let mut d = duel_with(&[], ids, &[HINOTAMA]);
        d.players[1].lp = 500;
        let a = play(&d, HINOTAMA, &[]);
        let ev = act(&mut d, a, yes).0;
        let mut st = DuelStats::new(8000);
        st.tally(&ev, 1, &db());
        assert!(st.final_blow.is_none(), "it wasn't the last blow");
        assert_eq!(st.my_lp, Some(1000));
        // The other player's stats: nobody saved them.
        let mut other = DuelStats::new(500);
        other.tally(&ev, 0, &db());
        assert_eq!((other.saved_by.len(), other.opponent_lp, other.overkill), (0, 1000, 0));
        st
    };
    let mut run = holding(&["phoenix_feather", "sacred_phoenix"]);
    run.record_duel(true, &saved(&["sacred_phoenix", "phoenix_feather"]), &data);
    assert_eq!(run.sigils, ["phoenix_feather", "sacred_phoenix"], "the Sacred one saved them, and stays");
    run.record_duel(true, &saved(&["phoenix_feather", "sacred_phoenix"]), &data);
    assert_eq!(run.sigils, ["sacred_phoenix"]);
    assert_eq!(run.spent_sigils, ["Phoenix Feather"]);
}

#[test]
fn a_quick_save_keeps_all_of_it() {
    let sigils = vec![chose("weighted_dice", "4"), counted("ritual_scar", 2), counted("ominous_clock", 6), sigil_cards(&["jesters_coin"]).remove(0), sigil_cards(&["lets_go_gambling"]).remove(0), sigil_cards(&["divine_gambler"]).remove(0)];
    let deck = vec![GRACEFUL_DICE; 40];
    let cfg = DuelConfig { sigils: [sigils, sigil_cards(&["phoenix_feather"])], ..Default::default() };
    let (mut d, _) = Duel::new(db(), [deck.clone(), vec![SILVER_FANG; 40]], cfg).unwrap();
    let mut stops = 0;
    for _ in 0..60 {
        let a = match d.prompt().kind {
            PromptKind::Ask { .. } => Action::Answer { yes: true },
            PromptKind::Declare { .. } => Action::Declare { index: 1 },
            _ => d.legal_actions().into_iter().find(|a| matches!(a, Action::NextPhase | Action::EndTurn | Action::Pass | Action::NormalSummon { .. })).unwrap_or_else(|| d.legal_actions().remove(0)),
        };
        // Saved while a player is asked, too.
        let waits = matches!(d.prompt().kind, PromptKind::Ask { .. } | PromptKind::Declare { .. });
        stops += usize::from(waits);
        let json = serde_json::to_string(&d.record()).unwrap();
        let (mut e, _) = Duel::replay(db(), &serde_json::from_str(&json).unwrap()).unwrap();
        assert_eq!(e.prompt().kind, d.prompt().kind);
        let (x, y) = (d.apply(a.clone()).unwrap(), e.apply(a).unwrap());
        assert_eq!(x, y);
        assert_eq!([d.players[0].lp, d.players[1].lp], [e.players[0].lp, e.players[1].lp]);
        if d.is_over() {
            break;
        }
    }
    assert!(stops > 0, "a coin was chosen");
}
