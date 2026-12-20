use super::*;

use crate::paths::ROOT;

/// A battle where the human goes first, still in their first Draw Phase.
fn battle(seed: u64) -> Battle {
    let db = CardDb::load(format!("{ROOT}/assets/data/cards/cards.db")).unwrap();
    let decks = [db.random_deck(40, 3, seed), db.random_deck(40, 3, seed + 1)];
    let cfg = DuelConfig {
        seed,
        first_player: HUMAN,
        ..Default::default()
    };
    let (duel, events) = Duel::new(db, decks, cfg).unwrap();
    let ai = RuleAgent::load(format!("{ROOT}/assets/data/ai/2004.json")).unwrap();
    let mut b = Battle::new(duel, events, ai, "Opponent".into());
    b.fx = Fx::instant([8000, 8000]);
    b
}

/// Clear both fields and hands; the human gets `hand`.
fn bare(b: &mut Battle, hand: &[CardId]) {
    for pl in &mut b.duel.players {
        pl.monsters.iter_mut().for_each(|m| *m = None);
        pl.spell_traps.iter_mut().for_each(|m| *m = None);
        pl.hand.clear();
    }
    b.duel.players[HUMAN].hand = hand.to_vec();
}

fn put(b: &mut Battle, p: PlayerId, zone: usize, id: CardId) {
    b.duel.players[p].monsters[zone] = Some(duel_core::state::FieldCard::new(id, Position::FaceUpAttack, 0));
}

#[test]
fn two_pronged_attack_picks_two_of_yours_then_one_of_theirs() {
    const TWO_PRONGED: CardId = 83887306;
    const CELTIC: CardId = 91152256;
    let mut b = battle(3);
    to_main1(&mut b);
    bare(&mut b, &[]);
    b.duel.players[HUMAN].spell_traps[0] =
        Some(duel_core::state::FieldCard::new(TWO_PRONGED, Position::FaceDownDefense, 0));
    for z in 0..3 {
        put(&mut b, HUMAN, z, CELTIC);
    }
    put(&mut b, AI_SEAT, 0, CELTIC);
    put(&mut b, AI_SEAT, 1, CELTIC);
    let trap = CardRef::spell_trap(HUMAN, 0);
    b.click(Some(trap));
    assert_eq!(b.menu.as_ref().unwrap().items[0].label, "Activate");
    b.choose_menu(0);
    let mine: Vec<CardRef> = (0..3).map(|z| CardRef::monster(HUMAN, z)).collect();
    assert_eq!(b.selectable(), mine);
    assert!(b.selection_title().contains("Choose 2 of your monsters"), "{}", b.selection_title());
    // Any order: the third first.
    b.click(Some(mine[2]));
    assert_eq!(b.selectable(), vec![mine[0], mine[1]]);
    b.click(Some(mine[0]));
    assert!(b.selection_title().contains("opponent"), "{}", b.selection_title());
    assert_eq!(b.selectable(), vec![CardRef::monster(AI_SEAT, 0), CardRef::monster(AI_SEAT, 1)]);
    assert!(!b.can_finish());
    b.click(Some(CardRef::monster(AI_SEAT, 1)));
    assert!(b.selection.is_none());
    assert_eq!(b.duel.players[HUMAN].monster_count(), 1);
    assert_eq!(b.duel.players[AI_SEAT].monster_count(), 1);
}

#[test]
fn gravedigger_picks_from_a_card_list_and_can_stop_at_one() {
    const GHOUL: CardId = 82542267;
    const CELTIC: CardId = 91152256;
    const BEWD: CardId = 89631139;
    let mut b = battle(4);
    to_main1(&mut b);
    bare(&mut b, &[GHOUL]);
    b.duel.players[AI_SEAT].graveyard = vec![CELTIC, BEWD];
    b.click(Some(CardRef::hand(HUMAN, 0)));
    b.choose_menu(0);
    let (_, cards) = b.card_list().expect("graveyard picks come in a list");
    assert_eq!(cards.iter().map(|c| c.1).collect::<Vec<_>>(), vec![CELTIC, BEWD]);
    b.click(Some(CardRef::grave(AI_SEAT, 1)));
    assert!(b.can_finish(), "one of up to two");
    b.finish();
    assert_eq!(b.duel.players[AI_SEAT].banished, vec![BEWD]);
    assert_eq!(b.duel.players[AI_SEAT].graveyard, vec![CELTIC]);
}

#[test]
fn the_inexperienced_spy_picks_blind_and_ancient_telescope_declares_a_number() {
    const SPY: CardId = 81820689;
    const TELESCOPE: CardId = 17092736;
    const BEWD: CardId = 89631139;
    let mut b = battle(5);
    to_main1(&mut b);
    bare(&mut b, &[SPY, TELESCOPE]);
    b.duel.players[AI_SEAT].hand = vec![BEWD, BEWD];
    b.click(Some(CardRef::hand(HUMAN, 0)));
    b.choose_menu(0);
    let w = b.window_prompt().expect("a card to pick");
    let labels: Vec<&str> = w.options.iter().map(|(l, _)| l.as_str()).collect();
    assert_eq!(labels, vec!["Card 1 (opponent's hand)", "Card 2 (opponent's hand)"], "no names");
    let Then::Apply(a) = w.options[1].1.clone() else { panic!("an action") };
    b.apply(a);
    assert_eq!(b.duel.players[AI_SEAT].hand.len(), 2);
    b.click(Some(CardRef::hand(HUMAN, 0)));
    b.choose_menu(0);
    let w = b.window_prompt().expect("a number to declare");
    assert!(w.title.contains("declare a number"), "{}", w.title);
    let labels: Vec<&str> = w.options.iter().map(|(l, _)| l.as_str()).collect();
    assert_eq!(labels, vec!["1", "2", "3", "4", "5"]);
}

#[test]
fn deck_offers_surrender_which_loses_the_duel() {
    let mut b = battle(2);
    // Even in the opponent's turn or mid-phase: any time.
    b.click(Some(CardRef::new(HUMAN, Location::Deck, 0)));
    let menu = b.menu.as_ref().expect("a menu on the deck");
    assert_eq!(menu.items.len(), 1);
    assert_eq!(menu.items[0].label, "Surrender");
    b.choose_menu(0);
    assert!(b.confirm_surrender && !b.duel.is_over(), "asks first");
    b.surrender();
    assert_eq!(b.result_text().as_deref(), Some("You lose (surrendered)"));
    // Over: the deck has nothing more to offer.
    b.click(Some(CardRef::new(HUMAN, Location::Deck, 0)));
    assert!(b.menu.is_none());
}

#[test]
fn next_attacker_wraps_round_the_zones() {
    let mut b = battle(1);
    while !(b.duel.turn_player == HUMAN && b.duel.turn > 1) {
        if b.duel.prompt().player == HUMAN && b.duel.phase == Phase::Main1 {
            // Summon whatever can be, to have attackers next turn.
            if let Some(a) = b.duel.legal_actions().into_iter().find(
                |a| matches!(a, Action::NormalSummon { tributes, .. } if tributes.is_empty()),
            ) {
                b.apply(a);
            }
            b.apply(b.phase_action(Phase::End).unwrap());
        }
        b.tick();
    }
    tick_to_main1(&mut b);
    b.apply(b.phase_action(Phase::Battle).unwrap());
    let ready: Vec<usize> = b
        .duel
        .legal_actions()
        .into_iter()
        .filter_map(|a| match a {
            Action::Attack { attacker, .. } => Some(attacker),
            _ => None,
        })
        .collect();
    let Some(&first) = ready.first() else { return };
    // From the zone just before it, the next one is `first`.
    let before = (first + MONSTER_ZONES - 1) % MONSTER_ZONES;
    assert_eq!(b.next_attacker(before), Some(CardRef::monster(HUMAN, first)));
    // From itself, it comes round to itself if it is the only one.
    if ready.len() == 1 {
        assert_eq!(b.next_attacker(first), Some(CardRef::monster(HUMAN, first)));
    }
}

#[test]
fn effects_hold_the_duel_until_they_finish() {
    let mut b = battle(1);
    b.fx = Fx::new([8000, 8000]);
    b.apply(Action::NextPhase); // Draw -> Standby: a phase banner
    assert!(b.fx.busy());
    assert!(!b.human_to_act(), "no input while effects play");
    assert_eq!(b.phase_action(Phase::Main1), None);
    b.tick();
    assert_eq!(b.duel.phase, Phase::Standby, "tick waits for the banner");
}

/// Tick on to Main Phase 1; where the human could play a card in the Draw
/// or Standby Phase (so the game waits for them), move on.
fn tick_to_main1(b: &mut Battle) {
    while b.duel.phase != Phase::Main1 {
        let p = b.duel.prompt();
        if p.player == HUMAN && p.kind == PromptKind::Idle && b.duel.legal_actions().contains(&Action::NextPhase) {
            b.apply(Action::NextPhase);
        }
        b.tick();
    }
}

fn to_main1(b: &mut Battle) {
    b.apply(b.phase_action(Phase::Standby).expect("Draw -> Standby"));
    b.apply(b.phase_action(Phase::Main1).expect("Standby -> Main 1"));
    assert_eq!(b.duel.phase, Phase::Main1);
}

#[test]
fn draw_standby_and_end_advance_but_main_phases_wait() {
    let mut b = battle(1);
    assert_eq!(b.duel.phase, Phase::Draw);
    b.tick();
    assert_eq!(b.duel.phase, Phase::Standby);
    b.tick();
    assert_eq!(b.duel.phase, Phase::Main1);
    let v = b.version;
    for _ in 0..5 {
        b.tick();
    }
    assert_eq!((b.duel.phase, b.version), (Phase::Main1, v), "Main 1 waits for the player");

    // Summoning everything possible still leaves the turn with the player.
    while let Some(a) = b
        .duel
        .legal_actions()
        .into_iter()
        .find(|a| matches!(a, Action::NormalSummon { .. } | Action::SetSpellTrap { .. }))
    {
        b.apply(a);
        b.tick();
    }
    b.tick();
    assert_eq!(b.duel.phase, Phase::Main1);
    assert_eq!(b.duel.prompt().player, HUMAN);

    // Turn 1 has no Battle Phase: Main 1 goes to the End Phase, which
    // then ends the turn by itself.
    b.apply(b.phase_action(Phase::End).unwrap());
    assert_eq!(b.duel.phase, Phase::End);
    b.tick();
    assert_eq!(b.duel.turn_player, AI_SEAT, "the End Phase passes the turn");
}

#[test]
fn battle_phase_waits_for_the_player() {
    let mut b = battle(1);
    // Play out to the human's second turn, in the Battle Phase.
    while !(b.duel.turn_player == HUMAN && b.duel.turn > 1) {
        if b.duel.prompt().player == HUMAN && b.duel.phase == Phase::Main1 {
            b.apply(b.phase_action(Phase::End).unwrap());
        }
        b.tick();
    }
    tick_to_main1(&mut b);
    b.apply(b.phase_action(Phase::Battle).unwrap());
    // The opponent may answer the phase change (a trap); let it settle.
    for _ in 0..50 {
        if b.duel.prompt().player == HUMAN && b.duel.prompt().kind == PromptKind::Idle {
            break;
        }
        b.tick();
    }
    let v = b.version;
    for _ in 0..5 {
        b.tick();
    }
    assert_eq!((b.duel.phase, b.version), (Phase::Battle, v));
}

#[test]
fn playing_from_hand_records_where_the_card_landed() {
    let mut summoned = false;
    let mut set_st = false;
    for seed in 0..40 {
        for kind in 0..2 {
            let mut b = battle(seed);
            to_main1(&mut b);
            let legal = b.duel.legal_actions();
            let a = legal.into_iter().find(|a| match (kind, a) {
                (0, Action::NormalSummon { tributes, .. }) => tributes.is_empty(),
                (1, Action::SetSpellTrap { .. }) => true,
                _ => false,
            });
            let Some(a) = a else { continue };
            let (Action::NormalSummon { hand_idx, .. } | Action::SetSpellTrap { hand_idx }) = a else {
                unreachable!()
            };
            let card = b.duel.players[HUMAN].hand[hand_idx];
            b.apply(a);
            assert_eq!(b.plays.len(), 1, "seed {seed}");
            let play = &b.plays[0];
            assert_eq!((play.player, play.card, play.hand_idx), (HUMAN, card, hand_idx));
            assert_eq!(b.duel.card_at(play.to), Some(card), "lands where the card now is");
            let want = if kind == 0 { Location::Monster } else { Location::SpellTrap };
            assert_eq!(play.to.loc, want);
            summoned |= kind == 0;
            set_st |= kind == 1;
        }
        if summoned && set_st {
            break;
        }
    }
    assert!(summoned && set_st, "found a summon and a spell/trap set to test");

    // A spell activated from the hand lands in a spell/trap zone, even
    // though it resolved and went to the graveyard.
    let mut activated = false;
    for seed in 0..80 {
        let mut b = battle(seed);
        to_main1(&mut b);
        let a = b.duel.legal_actions().into_iter().find(
            |a| matches!(a, Action::Activate { source, targets, .. } if source.loc == Location::Hand && targets.is_empty()),
        );
        let Some(a) = a else { continue };
        b.apply(a);
        let Some(play) = b.plays.first() else { continue };
        assert_eq!(play.to.loc, Location::SpellTrap, "seed {seed}");
        activated = true;
        break;
    }
    assert!(activated, "found a spell to activate from the hand");

    // Changing phase plays nothing.
    let mut b = battle(1);
    to_main1(&mut b);
    assert!(b.plays.is_empty());
}

#[test]
fn a_late_duel_loop_is_a_stall_but_a_pause_is_not() {
    use std::time::Duration;
    let mut b = battle(6);
    b.clock(Duration::ZERO, false);
    std::thread::sleep(Duration::from_millis(30));
    b.clock(Duration::ZERO, false);
    assert!(b.stall >= Duration::from_millis(30));
    let mut b = battle(6);
    b.clock(Duration::ZERO, false);
    b.clock(Duration::ZERO, true);
    std::thread::sleep(Duration::from_millis(30));
    b.clock(Duration::ZERO, false);
    assert!(b.stall < Duration::from_millis(30), "the pause isn't counted: {:?}", b.stall);
}

#[test]
fn the_duel_log_has_who_chose_each_step_and_why() {
    use duel_core::log;
    let mut b = battle(6);
    let seats = [log::Seat::human("You"), log::Seat::ai("Opponent", "basic.json", "{}")];
    let header = log::Header::new(&b.duel, log::new_id(), "player".into(), "story", seats);
    b.start_log(Recorder::in_memory(header));
    b.clock(std::time::Duration::from_millis(250), false);
    b.tick(); // Draw -> Standby: the game moves on by itself
    b.tick();
    assert_eq!(b.duel.phase, Phase::Main1);
    b.apply(b.phase_action(Phase::End).or_else(|| b.phase_action(Phase::Battle)).expect("move on"));
    // Let the turn end and the AI play its turn (or until it's ours).
    for _ in 0..400 {
        if b.duel.is_over() || (b.duel.turn >= 2 && b.duel.prompt().player == HUMAN) {
            break;
        }
        b.tick();
    }
    assert!(b.duel.turn >= 2, "the AI never got a turn");
    b.surrender();
    let lines: Vec<log::Line> =
        b.recorder.as_ref().unwrap().lines().iter().map(|l| log::parse(l).remove(0)).collect();
    let steps: Vec<_> = lines.iter().filter_map(|l| if let log::Line::Step(s) = l { Some(s) } else { None }).collect();
    assert_eq!(steps[0].actor, Actor::Auto);
    assert!(steps.iter().any(|s| s.actor == Actor::Human));
    let ai: Vec<_> = steps.iter().filter(|s| s.actor == Actor::Ai).collect();
    assert!(!ai.is_empty() && ai.iter().all(|s| s.decision.is_some()), "AI steps carry their reasons");
    // Every step has when it happened and where the time went; only the
    // AI's say how long it thought.
    assert!(steps.iter().all(|s| s.at.as_deref().is_some_and(|t| t.ends_with('Z')) && s.timing.is_some()));
    assert!(ai.iter().all(|s| s.timing.unwrap().think_ms.is_some()));
    assert!(steps.iter().filter(|s| s.actor != Actor::Ai).all(|s| s.timing.unwrap().think_ms.is_none()));
    let Some(log::Line::Result(r)) = lines.last() else { panic!("no result line") };
    assert_eq!((r.winner, r.reason.as_str()), (Some(AI_SEAT), "Surrender"));
    assert_eq!(b.saved().duel_id.as_deref(), Some(b.recorder.as_ref().unwrap().duel_id()));
}

const MST: CardId = 5318639;
const TRAP_HOLE: CardId = 4206964;

fn set(b: &mut Battle, p: PlayerId, zone: usize, id: CardId) {
    b.duel.players[p].spell_traps[zone] = Some(duel_core::state::FieldCard::new(id, Position::FaceDownDefense, 0));
}

/// Run prompts (the AI's, and Pass or the next phase for the human)
/// until `stop`.
fn drive(b: &mut Battle, stop: impl Fn(&Battle) -> bool) {
    for _ in 0..200 {
        if stop(b) {
            return;
        }
        if b.duel.prompt().player == AI_SEAT {
            b.tick();
            continue;
        }
        let legal = b.duel.legal_actions();
        let a = [Action::Pass, Action::NextPhase, Action::EndTurn].into_iter().find(|a| legal.contains(a));
        b.apply(a.unwrap_or_else(|| panic!("no way on from {:?} ({:?})", b.duel.prompt(), b.duel.phase)));
    }
    panic!("never got there");
}

#[test]
fn a_response_window_asks_yes_or_no_and_yes_is_the_default() {
    const CELTIC: CardId = 91152256;
    let mut b = battle(1);
    bare(&mut b, &[]);
    set(&mut b, HUMAN, 0, TRAP_HOLE);
    drive(&mut b, |b| b.duel.turn_player == AI_SEAT && b.duel.phase == Phase::Main1 && b.duel.prompt().player == AI_SEAT);
    b.duel.players[AI_SEAT].hand = vec![CELTIC];
    b.apply(Action::NormalSummon { hand_idx: 0, tributes: vec![] });
    let w = b.window_prompt().expect("Trap Hole can answer the summon");
    assert!(w.title.ends_with("Activate the effect of a card?"), "{}", w.title);
    let labels: Vec<&str> = w.options.iter().map(|(l, _)| l.as_str()).collect();
    assert_eq!(labels, ["Yes", "No"]);
    assert!(w.stacked);
    assert_eq!(w.focus, 0, "Yes is highlighted first");
    assert_eq!(w.no_index(), Some(1));
    // Nothing is activated by itself.
    for _ in 0..5 {
        b.tick();
    }
    assert!(b.window_prompt().is_some());
    // Yes: the Set Trap is outlined; Cancel goes back to the question.
    let (_, yes) = w.options[0].clone();
    b.run(yes);
    assert_eq!(b.selectable(), vec![CardRef::spell_trap(HUMAN, 0)]);
    assert!(b.window_prompt().is_none());
    b.cancel();
    b.window_prompt().expect("asked again");
    // No (B): the summon stands and the Trap stays Set.
    b.cancel();
    drive(&mut b, |b| b.duel.prompt().player == AI_SEAT && b.duel.prompt().kind == PromptKind::Idle);
    assert!(b.duel.players[AI_SEAT].monsters.iter().flatten().any(|m| m.card == CELTIC));
    assert_eq!(b.duel.players[HUMAN].spell_traps[0].as_ref().map(|f| f.card), Some(TRAP_HOLE));
}

#[test]
fn yes_then_a_card_activates_it_on_its_one_target() {
    let mut b = battle(1);
    bare(&mut b, &[]);
    set(&mut b, HUMAN, 0, MST);
    set(&mut b, AI_SEAT, 0, TRAP_HOLE);
    // Your own Draw Phase, with MST to use: asked, not skipped.
    assert_eq!(b.duel.phase, Phase::Draw);
    for _ in 0..5 {
        b.tick();
    }
    assert_eq!(b.duel.phase, Phase::Draw);
    let w = b.window_prompt().expect("Draw Phase banner");
    assert_eq!(w.title, "Draw Phase. Activate the effect of a card?");
    assert_eq!(w.event_and_question(), (Some("Draw Phase."), "Activate the effect of a card?"));
    // No: on to the Standby Phase (asked again there).
    b.run(w.options[w.no_index().unwrap()].1.clone());
    assert_eq!(b.duel.phase, Phase::Standby);
    let w = b.window_prompt().expect("Standby Phase banner");
    b.run(w.options[0].1.clone());
    let mst = CardRef::spell_trap(HUMAN, 0);
    assert_eq!(b.selectable(), vec![mst]);
    // The card: its one target is taken at once (nothing to choose).
    b.click(Some(mst));
    assert!(b.selection.is_none(), "one target: no target selection");
    drive(&mut b, |b| b.duel.chain().is_empty() && b.duel.phase == Phase::Standby && b.duel.prompt().player == HUMAN);
    assert!(b.duel.players[AI_SEAT].graveyard.contains(&TRAP_HOLE));
    assert!(b.duel.players[HUMAN].graveyard.contains(&MST));
}

#[test]
fn an_optional_trigger_asks_the_same_question() {
    const CHIEF: CardId = 62473983;
    const SPY: CardId = 24317029;
    const CELTIC: CardId = 91152256;
    let mut b = battle(1);
    bare(&mut b, &[CHIEF]);
    put(&mut b, HUMAN, 0, CELTIC);
    b.duel.players[HUMAN].graveyard = vec![SPY];
    drive(&mut b, |b| b.duel.phase == Phase::Main1);
    b.apply(Action::NormalSummon { hand_idx: 0, tributes: vec![0] });
    drive(&mut b, |b| matches!(b.duel.prompt().kind, PromptKind::ChooseTargets { .. }));
    let w = b.window_prompt().expect("Gravekeeper's Chief may revive");
    assert_eq!(w.title, "Activate the effect of a card?");
    assert_eq!(w.event_and_question(), (None, "Activate the effect of a card?"));
    assert_eq!(w.focus, 0);
    b.run(w.options[0].1.clone());
    let chief = b.selectable();
    assert_eq!(chief.len(), 1);
    assert_eq!(b.duel.card_at(chief[0]), Some(CHIEF));
    // One card in the GY to revive: activated on it at once.
    b.click(Some(chief[0]));
    assert!(b.selection.is_none(), "one target: no target selection");
    drive(&mut b, |b| b.duel.chain().is_empty());
    assert!(b.duel.players[HUMAN].monsters.iter().flatten().any(|m| m.card == SPY), "the Spy is revived");
}

#[test]
fn the_phase_overlay_lists_every_phase_and_lights_the_next_one() {
    let mut b = battle(1);
    tick_to_main1(&mut b);
    let rows = b.phase_choices();
    assert_eq!(rows.len(), crate::scene::hud::PHASES.len() + 1, "the phases, then End Turn");
    assert_eq!(rows.last().map(|r| r.choice), Some(PhaseChoice::EndTurn));
    let now: Vec<_> = rows.iter().filter(|r| r.current).collect();
    assert_eq!(now.len(), 1);
    assert_eq!(now[0].choice, PhaseChoice::Phase(Phase::Main1));
    let enabled = |c| rows.iter().find(|r| r.choice == c).is_some_and(|r| r.enabled);
    assert!(!enabled(PhaseChoice::Phase(Phase::Draw)), "behind us");
    assert!(!enabled(PhaseChoice::Phase(Phase::Main1)), "where we are");
    // Whoever goes first can't battle on the first turn: greyed too.
    assert!(!enabled(PhaseChoice::Phase(Phase::Battle)));
    assert!(enabled(PhaseChoice::Phase(Phase::End)));
    assert!(!enabled(PhaseChoice::EndTurn), "only legal from the End Phase");
    assert_eq!(b.default_phase(), Some(PhaseChoice::Phase(Phase::End)), "the next one there is");
    assert_eq!(b.phase_choice_action(PhaseChoice::Phase(Phase::Draw)), None);
}

#[test]
fn the_phase_overlay_opens_only_when_the_human_is_free_to_act() {
    let mut b = battle(1);
    tick_to_main1(&mut b);
    assert!(b.can_open_phase_overlay());
    b.confirm_surrender = true;
    assert!(!b.can_open_phase_overlay(), "the surrender question is up");
    b.confirm_surrender = false;
    b.pause = Some(crate::screens::settings::PausePane::Menu);
    assert!(!b.can_open_phase_overlay(), "paused");
}

#[test]
fn the_card_menu_remembers_its_card_and_goes_when_the_card_does() {
    let mut b = battle(1);
    const GHOUL: CardId = 82542267;
    to_main1(&mut b);
    bare(&mut b, &[GHOUL]);
    let card = CardRef::hand(HUMAN, 0);
    b.click(Some(card));
    assert_eq!(b.menu.as_ref().map(|m| m.at), Some(card));
    b.drop_stale_menu();
    assert!(b.menu.is_some(), "still has commands");
    b.duel.players[HUMAN].hand.clear();
    b.drop_stale_menu();
    assert!(b.menu.is_none(), "the card left the hand");
    // The deck's Surrender menu has no commands to lose.
    b.click(Some(CardRef::new(HUMAN, Location::Deck, 0)));
    b.drop_stale_menu();
    assert!(b.menu.is_some());
}

/// Tick until the hand pick the engine asks for is open.
fn open_hand_pick(b: &mut Battle) {
    for _ in 0..20 {
        if b.selection.is_some() {
            return;
        }
        b.tick();
    }
}

fn picked(b: &Battle) -> Vec<CardRef> {
    b.selection.as_ref().expect("a selection").picked.clone()
}

#[test]
fn graceful_charity_discards_two_picked_in_the_hand() {
    const GRACEFUL_CHARITY: CardId = 79571449;
    let mut b = battle(7);
    to_main1(&mut b);
    bare(&mut b, &[GRACEFUL_CHARITY]);
    b.click(Some(CardRef::hand(HUMAN, 0)));
    b.choose_menu(0);
    open_hand_pick(&mut b);

    // The hand is picked from: no buttons, no list.
    let sel = b.selection.as_ref().expect("picked in the hand");
    assert_eq!(sel.kind, SelKind::HandPick { min: 2, max: 2 });
    assert!(sel.forced, "no cancel");
    assert!(b.window_prompt().is_none());
    assert!(b.card_list().is_none());
    assert!(b.hand_picking());
    let hand: Vec<CardRef> = (0..3).map(|i| CardRef::hand(HUMAN, i)).collect();
    assert_eq!(b.selectable(), hand);
    assert!(b.selection_title().ends_with("(0/2)"), "{}", b.selection_title());
    assert!(!b.can_finish());

    // A card picks, and picking it again takes it back.
    b.click(Some(hand[0]));
    assert_eq!(picked(&b), vec![hand[0]]);
    assert!(b.selection_title().ends_with("(1/2)"), "{}", b.selection_title());
    assert!(!b.can_finish(), "2 are needed");
    assert_eq!(b.lifted(), &[hand[0]]);
    b.click(Some(hand[0]));
    assert!(picked(&b).is_empty());
    // No more than 2 at once.
    b.click(Some(hand[0]));
    b.click(Some(hand[2]));
    b.click(Some(hand[1]));
    assert_eq!(picked(&b), vec![hand[0], hand[2]]);
    assert!(b.can_finish());
    // With both cards it asks, previewing them; there's no Done in the bar.
    assert!(b.confirm_pick);
    assert!(!b.done_in_bar());
    let (title, cards) = b.pick_confirm().expect("asks first");
    assert_eq!(title, "Discard these cards?");
    assert_eq!(cards.len(), 2);
    // No: back to picking, the picks kept.
    b.cancel();
    assert!(!b.confirm_pick && b.pick_confirm().is_none());
    assert_eq!(picked(&b), vec![hand[0], hand[2]]);
    // B takes back the last pick only; with none picked it does nothing.
    b.cancel();
    assert_eq!(picked(&b), vec![hand[0]]);
    b.cancel();
    b.cancel();
    assert!(picked(&b).is_empty());
    assert!(b.selection.is_some(), "a hand pick can't be cancelled");

    let ids = b.duel.players[HUMAN].hand.clone();
    b.click(Some(hand[1]));
    b.click(Some(hand[2]));
    assert!(b.confirm_pick);
    // Yes: discard.
    b.finish();
    assert!(!b.confirm_pick);
    assert!(b.selection.is_none());
    assert_eq!(b.duel.players[HUMAN].hand, vec![ids[0]]);
    assert_eq!(b.duel.players[HUMAN].graveyard.len(), 3, "the 2 discards and Graceful Charity");
}

#[test]
fn ending_the_turn_over_the_hand_limit_discards_the_cards_picked() {
    const CELTIC: CardId = 91152256;
    const KURIBOH: CardId = 40640057;
    let mut b = battle(7);
    to_main1(&mut b);
    bare(&mut b, &[CELTIC, CELTIC, KURIBOH, CELTIC, CELTIC, CELTIC, KURIBOH, CELTIC]);
    // To the End Phase: with only End Turn left the turn ends on its own,
    // and the discard is asked.
    b.apply(b.phase_action(Phase::End).expect("Main 1 -> End"));
    open_hand_pick(&mut b);
    assert_eq!(b.duel.turn_player, HUMAN, "the turn waits for the discard");
    let sel = b.selection.as_ref().expect("picked in the hand");
    assert_eq!(sel.kind, SelKind::HandPick { min: 2, max: 2 });
    assert!(sel.forced, "no cancel");

    // The rule asks, not a card: its name and icon, the limit as a hint.
    let head = b.selection_head().expect("a heading");
    assert_eq!(head.rule, Some(("Hand size limit", "back_hand")));
    assert_eq!(head.source, None);
    assert_eq!(head.what, "End Phase");
    assert_eq!(head.head.question, "Discard 2 cards to end your turn");
    assert_eq!(head.head.hint.as_deref(), Some("Your hand size limit is 6 · you hold 8"));
    assert_eq!(head.count, Some((0, 2)));

    let hand: Vec<CardRef> = (0..8).map(|i| CardRef::hand(HUMAN, i)).collect();
    assert_eq!(b.selectable(), hand);
    b.click(Some(hand[2]));
    assert_eq!(b.selection_head().unwrap().count, Some((1, 2)));
    b.click(Some(hand[6]));
    let (title, cards) = b.pick_confirm().expect("asks first");
    assert_eq!(title, "Discard these cards?");
    assert_eq!(cards, vec![KURIBOH, KURIBOH]);
    b.finish();
    assert!(b.selection.is_none());
    assert_eq!(b.duel.players[HUMAN].graveyard, vec![KURIBOH, KURIBOH], "the cards picked");
    assert_eq!(b.duel.players[HUMAN].hand, vec![CELTIC; 6]);
    assert_eq!(b.duel.turn, 2, "then the opponent's turn");
}

#[test]
fn an_up_to_pick_in_the_hand_can_stop_early() {
    const BIG_WAVE_SMALL_WAVE: CardId = 51562916;
    const ABYSS_SOLDIER: CardId = 18318842; // WATER
    let mut b = battle(8);
    to_main1(&mut b);
    bare(&mut b, &[BIG_WAVE_SMALL_WAVE, ABYSS_SOLDIER, ABYSS_SOLDIER]);
    // As many as were destroyed (2) may come.
    put(&mut b, HUMAN, 0, ABYSS_SOLDIER);
    put(&mut b, HUMAN, 1, ABYSS_SOLDIER);
    b.click(Some(CardRef::hand(HUMAN, 0)));
    b.choose_menu(0);
    open_hand_pick(&mut b);
    let sel = b.selection.as_ref().expect("picked in the hand");
    assert_eq!(sel.kind, SelKind::HandPick { min: 0, max: 2 });
    assert!(b.can_finish(), "any number, even none");
    assert!(b.done_in_bar(), "an up-to pick keeps Done, which asks");
    b.click(Some(CardRef::hand(HUMAN, 0)));
    assert!(!b.confirm_pick, "1 of up to 2 doesn't ask by itself");
    b.done();
    assert!(b.confirm_pick);
    assert_eq!(b.pick_confirm().map(|(t, c)| (t, c.len())), Some(("Choose these cards?".to_string(), 1)));
    b.finish();
    assert!(b.selection.is_none());
    assert_eq!(b.duel.players[HUMAN].monster_count(), 1, "both were destroyed, one came");
    assert_eq!(b.duel.players[HUMAN].hand.len(), 1);
}

#[test]
fn a_cost_in_the_hand_counts_and_dims_the_rest() {
    const TRIBUTE_TO_THE_DOOMED: CardId = 79759861;
    const CELTIC: CardId = 91152256;
    let mut b = battle(9);
    to_main1(&mut b);
    bare(&mut b, &[TRIBUTE_TO_THE_DOOMED, CELTIC, CELTIC]);
    put(&mut b, AI_SEAT, 0, CELTIC);
    b.click(Some(CardRef::hand(HUMAN, 0)));
    b.choose_menu(0);
    let sel = b.selection.as_ref().expect("choosing the discard");
    assert_eq!(sel.kind, SelKind::Target);
    assert!(b.hand_picking());
    assert!(b.selection_title().ends_with("(0/1)"), "{}", b.selection_title());
    assert!(b.selectable().iter().all(|r| r.loc == Location::Hand));
    b.click(Some(CardRef::hand(HUMAN, 1)));
    assert_eq!(b.lifted(), &[CardRef::hand(HUMAN, 1)]);
}

// ------------------------------------------------------------------ sigil prompts and the pick grid

use super::pick_grid::PickCell;

const MYSTICAL_ELF: CardId = 15025844; // LIGHT spellcaster L4
const DARK_MAGICIAN: CardId = 46986414;
const DARK_MAGICIAN_GIRL: CardId = 38033121;
const DARK_MAGIC_ATTACK: CardId = 2314238;
const DARK_PALADIN: CardId = 98502113;
const DARK_HOLE: CardId = 53129443;
const SILVER_FANG: CardId = 90357090;

/// The human holding the sigil `id` in Main Phase 1 of turn 3, with `hand`,
/// `deck` (drawn from the end) and `extra`; the badge the duel screen gets.
fn sigil_battle(id: &str, hand: &[CardId], deck: &[CardId], extra: &[CardId]) -> Battle {
    use duel_core::rogue::{RogueData, StatBoost};
    use duel_core::engine::SigilCard;
    let data = RogueData::load(format!("{ROOT}/assets/data/rogue")).unwrap();
    let def = data.sigil(id).unwrap();
    let db = CardDb::load(format!("{ROOT}/assets/data/cards/cards.db")).unwrap();
    let mut sigils: [Vec<SigilCard>; 2] = Default::default();
    sigils[HUMAN] = def.duel_card().into_iter().collect();
    let mut boosts: [Vec<StatBoost>; 2] = Default::default();
    boosts[HUMAN] = def.boosts();
    let mut ex: [Vec<CardId>; 2] = Default::default();
    ex[HUMAN] = extra.to_vec();
    let cfg = DuelConfig { seed: 0, first_player: HUMAN, sigils, boosts, extra: ex, ..Default::default() };
    let (duel, events) = Duel::new(db, [vec![SILVER_FANG; 40], vec![SILVER_FANG; 40]], cfg).unwrap();
    let ai = RuleAgent::load(format!("{ROOT}/assets/data/ai/2004.json")).unwrap();
    let mut b = Battle::new(duel, events, ai, "Opponent".into());
    b.fx = Fx::instant([8000, 8000]);
    to_main1(&mut b);
    b.duel.turn = 3;
    b.duel.players[HUMAN].hand = hand.to_vec();
    b.duel.players[HUMAN].deck = deck.to_vec();
    let card = b.duel.players[HUMAN].sigils[0];
    b.sigils = vec![SigilBadge { card, owner: HUMAN, name: def.name.clone(), icon: def.icon.clone().into(), text: String::new(), curse: false }];
    b
}

fn normal_summon(b: &mut Battle, id: CardId) {
    let idx = b.duel.players[HUMAN].hand.iter().position(|&c| c == id).unwrap();
    let a = b.duel.legal_actions().into_iter().find(|a| matches!(a, Action::NormalSummon { hand_idx, .. } if *hand_idx == idx)).unwrap();
    b.apply(a);
}

/// Answer Yes to the window prompt.
fn yes(b: &mut Battle) {
    let wp = b.window_prompt().expect("a prompt");
    assert_eq!(wp.options[0].0, "Yes");
    b.run(wp.options[0].1.clone());
}

#[test]
fn a_sigils_prompt_asks_its_own_question_and_yes_uses_it() {
    let mut b = sigil_battle("immortal_dark_magic", &[MYSTICAL_ELF], &[DARK_MAGIC_ATTACK, DARK_MAGICIAN, DARK_MAGICIAN], &[]);
    normal_summon(&mut b, MYSTICAL_ELF);
    let wp = b.window_prompt().expect("the sigil asks");
    let sigil = b.duel.players[HUMAN].sigils[0];
    assert_eq!((wp.source, wp.what), (Some(sigil), "Sigil"));
    let (_, question) = wp.event_and_question();
    assert_eq!(question, "Special Summon a \"Dark Magician\" monster and add a card that mentions it to your hand?");
    // Yes / No side by side, Yes first highlighted; Yes goes straight on
    // (no card to pick at the side).
    assert!(!wp.stacked);
    assert_eq!(wp.focus, 0);
    assert!(matches!(wp.options[0].1, Then::Apply(Action::Activate { .. })), "{:?}", wp.options[0].1);
    yes(&mut b);
    while b.pick_grid().is_none() && b.window_prompt().is_some() {
        // The opponent's chance to respond, and the like.
        b.tick();
    }
    // The pick: a grid, the two Dark Magicians in one cell, from one place
    // (no tags, no tabs).
    let g = b.pick_grid().expect("a pick grid");
    assert_eq!(b.sigil_badge(g.source).map(|s| s.name.as_str()), Some("Immortal Dark Magic"));
    assert_eq!(g.cells.len(), 1);
    assert_eq!((g.cells[0].id, g.cells[0].count), (DARK_MAGICIAN, 2));
    assert_eq!(g.from, "From your Deck");
    assert!(!g.tagged() && !g.tabs());
    assert!(b.window_prompt().is_none(), "the grid, not a list");
    b.run(Then::Apply(Action::Pick { card: g.cells[0].card }));
    // Then the card to add: Dark Magic Attack (and the other Dark Magician).
    let g = b.pick_grid().expect("the second pick");
    let ids: Vec<CardId> = g.cells.iter().map(|c| c.id).collect();
    assert_eq!(ids, vec![DARK_MAGICIAN, DARK_MAGIC_ATTACK], "monsters first");
}

#[test]
fn a_pick_from_two_places_tags_each_card() {
    let mut b = sigil_battle("immortal_dark_magic", &[DARK_HOLE], &[SILVER_FANG, DARK_MAGICIAN_GIRL], &[DARK_PALADIN]);
    put(&mut b, HUMAN, 0, DARK_MAGICIAN);
    b.apply(Action::Activate { source: CardRef::hand(HUMAN, 0), targets: vec![] });
    for _ in 0..20 {
        if b.window_prompt().is_some_and(|w| w.what == "Sigil") {
            break;
        }
        match b.window_prompt() {
            Some(w) => b.run(w.options.last().unwrap().1.clone()),
            None => {
                b.tick();
            }
        }
    }
    let wp = b.window_prompt().expect("the sigil asks");
    assert_eq!(wp.event_and_question().1, "Special Summon a monster that mentions \"Dark Magician\"?");
    yes(&mut b);
    let g = b.pick_grid().expect("a pick grid");
    assert_eq!(g.places, vec![Location::Deck, Location::Extra]);
    assert_eq!(g.from, "From your Deck or Extra Deck");
    assert!(g.tagged(), "two places: tagged");
    assert!(!g.tabs(), "few enough: no tabs");
    // Dark Paladin (Level 8) before Dark Magician Girl (Level 6).
    assert_eq!(g.cells.iter().map(|c| c.id).collect::<Vec<_>>(), vec![DARK_PALADIN, DARK_MAGICIAN_GIRL]);
}

#[test]
fn a_long_pick_from_two_places_has_tabs() {
    let cell = |loc, idx, id| PickCell { card: CardRef::new(HUMAN, loc, idx), id, count: 1 };
    let mut cells: Vec<PickCell> = (0..12).map(|i| cell(Location::Deck, i, 1000 + i as CardId)).collect();
    cells.extend((0..3).map(|i| cell(Location::Extra, i, 2000 + i as CardId)));
    let mut g = PickGrid {
        title: "Choose a monster".into(),
        from: String::new(),
        source: 0,
        cells,
        places: vec![Location::Deck, Location::Extra],
        tab: None,
        can_pass: false,
    };
    assert!(g.tabs());
    assert_eq!(g.tab_list(), vec![(None, 15), (Some(Location::Deck), 12), (Some(Location::Extra), 3)]);
    g.tab = Some(Location::Extra);
    assert_eq!(g.shown().len(), 3);
    assert!(!g.tagged(), "one place's tab: no tags");
    assert_eq!(PickGrid::place_from(HUMAN, &[Location::Hand, Location::Deck, Location::Grave]), "From your hand, Deck or GY");
}

/// The boss's curse beside the human's sigil: the strip keeps to the
/// human's, and each shows as its own face (no blank card), whose it is.
#[test]
fn an_opponents_curse_shows_as_its_own_face_with_their_name() {
    use crate::screens::duel::hud_view::show_face;
    let mut b = sigil_battle("immortal_dark_magic", &[], &[], &[]);
    b.opponent_name = "Yugi Muto".into();
    let curse = duel_core::SIGIL_ID_BASE + 99;
    b.sigils.push(SigilBadge { card: curse, owner: AI_SEAT, name: "Rain of Mercy".into(), icon: Default::default(), text: "Gain 400 LP.".into(), curse: true });
    assert_eq!(b.human_sigils().map(|s| s.name.as_str()).collect::<Vec<_>>(), ["Immortal Dark Magic"]);

    let f = show_face(&b, curse).expect("a curse has a face");
    assert!(f.curse && f.theirs && f.icon.is_none());
    assert_eq!((f.name.as_str(), f.owner.as_str()), ("Rain of Mercy", "Yugi Muto"));

    let mine = b.duel.players[HUMAN].sigils[0];
    let f = show_face(&b, mine).expect("a sigil has a face");
    assert!(!f.curse && !f.theirs && f.icon.is_some());
    assert_eq!(f.owner, "Yours");
    assert!(show_face(&b, SILVER_FANG).is_none(), "a card shows its picture");
}

#[test]
fn the_log_shows_a_chain_link_by_link_and_what_negated_what() {
    const CELTIC: CardId = 91152256;
    const SEVEN_TOOLS: CardId = 3819470;
    let mut b = battle(1);
    bare(&mut b, &[]);
    set(&mut b, HUMAN, 0, TRAP_HOLE);
    set(&mut b, AI_SEAT, 0, SEVEN_TOOLS);
    drive(&mut b, |b| b.duel.turn_player == AI_SEAT && b.duel.phase == Phase::Main1 && b.duel.prompt().player == AI_SEAT);
    b.duel.players[AI_SEAT].hand = vec![CELTIC];
    b.apply(Action::NormalSummon { hand_idx: 0, tributes: vec![] });
    let activation = |b: &Battle, r: CardRef| {
        b.duel
            .legal_actions()
            .into_iter()
            .find(|a| matches!(a, Action::Activate { source, .. } if *source == r))
            .unwrap_or_else(|| panic!("no activation of {r:?}"))
    };
    // Trap Hole on the summon, Seven Tools on Trap Hole.
    b.apply(activation(&b, CardRef::spell_trap(HUMAN, 0)));
    assert_eq!(b.duel.prompt().player, AI_SEAT);
    b.apply(activation(&b, CardRef::spell_trap(AI_SEAT, 0)));
    drive(&mut b, |b| b.duel.chain().is_empty() && b.duel.prompt().kind == PromptKind::Idle);

    let turn = b.log.turns.last().unwrap();
    assert_eq!((turn.turn, turn.player), (2, Some(AI_SEAT)));
    let lines: Vec<(String, bool)> = turn
        .steps
        .iter()
        .flat_map(|s| s.lines.iter().map(|l| (b.log_text(&l.segs), l.nested)))
        .collect();
    let has = |text: &str, nested: bool| {
        assert!(lines.iter().any(|(l, n)| l == text && *n == nested), "{text:?} (nested {nested}) not in {lines:#?}")
    };
    has("Opponent Normal Summoned Celtic Guardian", false);
    has("Chain Link 1: You activated Trap Hole", false);
    has("Chain Link 2: Opponent activated Seven Tools of the Bandit", false);
    has("Opponent lost 1000 LP (LP 7000)", false);
    has("The chain of 2 links resolves, last first", false);
    has("Chain Link 2: Opponent's Seven Tools of the Bandit resolves", false);
    has("Your Trap Hole was negated by Seven Tools of the Bandit", true);
    has("Chain Link 1: Your Trap Hole (negated, no effect)", false);
    // Each step is titled by what was done.
    let titles: Vec<String> = turn.steps.iter().map(|s| b.log_text(&s.title)).collect();
    assert!(titles.contains(&"Activate Trap Hole".to_string()), "{titles:?}");
    assert!(titles.contains(&"Activate Seven Tools of the Bandit".to_string()), "{titles:?}");
}

#[test]
fn the_duel_info_screen_steps_through_the_log_and_its_turns() {
    let mut b = battle(1);
    drive(&mut b, |b| b.duel.turn == 3 && b.duel.phase == Phase::Main1);
    assert!(b.log.turns.iter().any(|t| t.turn == 2));
    b.toggle_log_view();
    let last = b.log.last().unwrap();
    assert_eq!(b.log_at(), Some(last), "opens on the latest step");
    assert!(!b.step_log(1), "nothing after the latest");
    assert!(b.step_log(-1));
    assert_ne!(b.log_at(), Some(last));
    // Left: this turn's first step, then the turn before's.
    assert!(b.step_log_turn(-1));
    assert_eq!(b.log_at().map(|a| a.1), Some(0));
    let this_turn = b.log_at().unwrap().0;
    assert!(b.step_log_turn(-1));
    assert!(b.log_at().unwrap().0 < this_turn);
    assert!(b.step_log_turn(1));
    assert_eq!(b.log_at(), Some((this_turn, 0)));
    b.cycle_log_tab(1);
    assert_eq!(b.log_view.map(|v| v.tab), Some(LogTab::Info));
    b.cycle_log_tab(1);
    assert_eq!(b.log_view.map(|v| v.tab), Some(LogTab::Log));
    b.toggle_log_view();
    assert!(b.log_view.is_none());
}

#[test]
fn the_log_names_the_sigil_that_negated_a_card() {
    const OOKAZI: CardId = 19523799;
    let mut b = sigil_battle("solemn_relic", &[], &[SILVER_FANG; 5], &[]);
    let relic = b.duel.card(b.duel.players[HUMAN].sigils[0]).unwrap().name.clone();
    drive(&mut b, |b| b.duel.turn_player == AI_SEAT && b.duel.phase == Phase::Main1 && b.duel.prompt().player == AI_SEAT);
    b.duel.players[AI_SEAT].hand = vec![OOKAZI];
    let a = b
        .duel
        .legal_actions()
        .into_iter()
        .find(|a| matches!(a, Action::Activate { source, .. } if source.loc == Location::Hand))
        .expect("Ookazi can be activated");
    b.apply(a);
    let lines: Vec<String> =
        b.log.turns.last().unwrap().steps.iter().flat_map(|s| s.lines.iter().map(|l| b.log_text(&l.segs))).collect();
    let want = format!("Opponent's Ookazi was negated by {relic}");
    assert!(lines.contains(&want), "{want:?} not in {lines:#?}");
}

/// Like [`battle`], with the YGOScript cards (`cards.dat`) loaded.
fn scripted_battle(seed: u64) -> Battle {
    let mut db = CardDb::load(format!("{ROOT}/assets/data/cards/cards.db")).unwrap();
    db.load_scripts_from(format!("{ROOT}/assets/data/cards")).unwrap();
    let decks = [db.random_deck(40, 3, seed), db.random_deck(40, 3, seed + 1)];
    let cfg = DuelConfig { seed, first_player: HUMAN, ..Default::default() };
    let (duel, events) = Duel::new(db, decks, cfg).unwrap();
    let ai = RuleAgent::load(format!("{ROOT}/assets/data/ai/2004.json")).unwrap();
    let mut b = Battle::new(duel, events, ai, "Opponent".into());
    b.fx = Fx::instant([8000, 8000]);
    b
}

/// YGOScript `target(..., select = true)`: an Equip Spell with one monster
/// to equip still asks for it; without the flag (the JSON effect) it is
/// equipped at once.
#[test]
fn a_select_target_asks_even_for_its_only_monster() {
    const LEGENDARY_SWORD: CardId = 61854111;
    const CELTIC: CardId = 91152256;
    for scripted in [true, false] {
        let mut b = if scripted { scripted_battle(5) } else { battle(5) };
        to_main1(&mut b);
        bare(&mut b, &[LEGENDARY_SWORD]);
        put(&mut b, HUMAN, 0, CELTIC);
        let celtic = CardRef::monster(HUMAN, 0);
        b.click(Some(CardRef::hand(HUMAN, 0)));
        let i = b.menu.as_ref().unwrap().items.iter().position(|m| m.label == "Activate").expect("Activate");
        b.choose_menu(i);
        if scripted {
            assert_eq!(b.selectable(), vec![celtic], "the only Warrior, still to pick");
            b.click(Some(celtic));
        }
        assert!(b.selection.is_none());
        assert_eq!(b.duel.atk(celtic), 1400 + 300, "scripted: {scripted}");
    }
}

/// A YGOScript `select` of monsters (Fissure's tie) is picked on the field,
/// not in a list, and goes as soon as one is clicked.
#[test]
fn a_script_select_on_the_field_is_picked_there() {
    const FISSURE: CardId = 66788016;
    const CELTIC: CardId = 91152256;
    let mut b = scripted_battle(7);
    to_main1(&mut b);
    bare(&mut b, &[FISSURE]);
    put(&mut b, AI_SEAT, 1, CELTIC);
    put(&mut b, AI_SEAT, 3, CELTIC);
    b.click(Some(CardRef::hand(HUMAN, 0)));
    let i = b.menu.as_ref().unwrap().items.iter().position(|m| m.label == "Activate").expect("Activate");
    b.choose_menu(i);
    drive(&mut b, |b| matches!(b.duel.prompt().kind, PromptKind::Pick { .. }) && b.duel.prompt().player == HUMAN);
    b.tick();
    let sel = b.selection.as_ref().expect("a field pick");
    assert_eq!(sel.kind, SelKind::FieldPick { min: 1, max: 1 });
    assert!(b.window_prompt().is_none(), "no list");
    let tied = vec![CardRef::monster(AI_SEAT, 1), CardRef::monster(AI_SEAT, 3)];
    assert_eq!(b.selectable(), tied);
    b.click(Some(tied[1]));
    assert!(b.selection.is_none());
    assert!(b.duel.players[AI_SEAT].monsters[3].is_none());
    assert!(b.duel.players[AI_SEAT].monsters[1].is_some());
}
