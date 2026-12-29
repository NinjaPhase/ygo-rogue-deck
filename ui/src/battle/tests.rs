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
    b.duel.players[HUMAN].hand = hand.to_vec().into();
    b.forget_legal();
}

fn put(b: &mut Battle, p: PlayerId, zone: usize, id: CardId) {
    b.duel.players[p].monsters[zone] = Some(duel_core::state::FieldCard::new(id, Position::FaceUpAttack, 0));
    b.forget_legal();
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
    b.forget_legal();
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
    // The other two, and the one picked (to pick it back).
    let left = b.selectable();
    assert!(left.contains(&mine[0]) && left.contains(&mine[1]) && left.len() == 3, "{left:?}");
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
    b.duel.players[AI_SEAT].graveyard = vec![CELTIC, BEWD].into();
    b.forget_legal();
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
            // A Field Spell is Set in the Field Zone.
            let field = b.duel.card(card).is_some_and(|c| c.subtypes.contains(&duel_core::card::Subtype::Field));
            let want = match kind {
                0 => Location::Monster,
                _ if field => Location::FieldZone,
                _ => Location::SpellTrap,
            };
            assert_eq!(play.to.loc, want);
            summoned |= kind == 0;
            set_st |= kind == 1;
        }
        if summoned && set_st {
            break;
        }
    }
    assert!(summoned && set_st, "found a summon and a spell/trap set to test");

    // A spell activated from the hand lands in a spell/trap zone (a Field
    // Spell in the Field Zone), even though it resolved and went to the
    // graveyard.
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
        let field = b.duel.card(play.card).is_some_and(|c| c.subtypes.contains(&duel_core::card::Subtype::Field));
        assert_eq!(play.to.loc, if field { Location::FieldZone } else { Location::SpellTrap }, "seed {seed}");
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

const TRAP_HOLE: CardId = 4206964;

fn set(b: &mut Battle, p: PlayerId, zone: usize, id: CardId) {
    b.duel.players[p].spell_traps[zone] = Some(duel_core::state::FieldCard::new(id, Position::FaceDownDefense, 0));
    b.forget_legal();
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
        let a = [Action::Pass, Action::ChoosePosition { defense: false }, Action::NextPhase, Action::EndTurn].into_iter().find(|a| legal.contains(a));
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
    b.duel.players[AI_SEAT].hand = vec![CELTIC].into();
    b.forget_legal();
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

/// Smart Activation in the human's own Draw Phase: Mystical Space Typhoon
/// with only their own cards to target asks nothing, one of the
/// opponent's to target asks, and NO CHAIN asks nothing either.
#[test]
fn draw_phase_asks_about_mst_only_for_the_opponents_cards() {
    const MST: CardId = 5318639;
    let mut b = battle(1);
    bare(&mut b, &[MST]);
    set(&mut b, HUMAN, 0, TRAP_HOLE);
    assert_eq!(b.duel.phase, Phase::Draw);
    assert!(b.window_prompt().is_none(), "only its own Trap Hole to target");
    b.tick();
    assert_ne!(b.duel.phase, Phase::Draw, "on by itself");
    let mut b = battle(1);
    bare(&mut b, &[MST]);
    set(&mut b, AI_SEAT, 0, TRAP_HOLE);
    let w = b.window_prompt().expect("the opponent's Set card to target");
    assert!(w.title.starts_with("Draw Phase."), "{}", w.title);
    b.set_chain_mode(Some(ChainMode::Skip));
    assert!(b.window_prompt().is_none(), "NO CHAIN");
    b.tick();
    assert_ne!(b.duel.phase, Phase::Draw);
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
    b.forget_legal();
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

// ------------------------------------------------------------------ sigil prompts and the pick grid

use super::pick_grid::PickCell;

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
        ordered: false,
        held: false,
        order: Vec::new(),
        needed: 1,
    };
    assert!(g.tabs());
    assert_eq!(g.tab_list(), vec![(None, 15), (Some(Location::Deck), 12), (Some(Location::Extra), 3)]);
    g.tab = Some(Location::Extra);
    assert_eq!(g.shown().len(), 3);
    assert!(!g.tagged(), "one place's tab: no tags");
    assert_eq!(PickGrid::place_from(HUMAN, &[Location::Hand, Location::Deck, Location::Grave]), "From your hand, Deck or GY");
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
    let mut b = scripted_battle(5);
    to_main1(&mut b);
    bare(&mut b, &[LEGENDARY_SWORD]);
    put(&mut b, HUMAN, 0, CELTIC);
    let celtic = CardRef::monster(HUMAN, 0);
    b.click(Some(CardRef::hand(HUMAN, 0)));
    let i = b.menu.as_ref().unwrap().items.iter().position(|m| m.label == "Activate").expect("Activate");
    b.choose_menu(i);
    assert_eq!(b.selectable(), vec![celtic], "the only Warrior, still to pick");
    b.click(Some(celtic));
    assert!(b.selection.is_none());
    assert_eq!(b.duel.atk(celtic), 1400 + 300);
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

/// A FLIP effect with nothing to choose (Skelengel's draw) activates at
/// once: no empty target selection.
#[test]
fn a_flip_effect_with_no_targets_just_activates() {
    const SKELENGEL: CardId = 60694662;
    let mut b = scripted_battle(9);
    to_main1(&mut b);
    bare(&mut b, &[]);
    b.duel.players[HUMAN].monsters[0] = Some(duel_core::state::FieldCard::new(SKELENGEL, Position::FaceDownDefense, 0));
    b.forget_legal();
    let hand = b.duel.players[HUMAN].hand.len();
    b.apply(Action::FlipSummon { zone: 0 });
    for _ in 0..10 {
        b.tick();
        assert!(b.selection.is_none(), "no target selection");
    }
    drive(&mut b, |b| b.duel.chain().is_empty() && b.duel.prompt().kind == PromptKind::Idle);
    assert_eq!(b.duel.players[HUMAN].hand.len(), hand + 1, "drew 1");
}

#[test]
fn metalzoa_is_special_summoned_from_the_zoa_s_menu() {
    const ZOA: CardId = 24311372;
    const METALMORPH: CardId = 68540058;
    const METALZOA: CardId = 50705071;
    let mut b = battle(5);
    to_main1(&mut b);
    bare(&mut b, &[]);
    put(&mut b, HUMAN, 0, ZOA);
    set(&mut b, HUMAN, 0, METALMORPH);
    let zoa = CardRef::monster(HUMAN, 0);
    let labels = |b: &mut Battle| -> Vec<String> {
        b.click(Some(zoa));
        let l = b.menu.as_ref().map(|m| m.items.iter().map(|i| i.label.clone()).collect()).unwrap_or_default();
        b.cancel();
        l
    };
    b.duel.players[HUMAN].deck.push(METALZOA.into());
    b.forget_legal();
    assert!(!labels(&mut b).iter().any(|l| l.starts_with("Special Summon")), "not before Metalmorph");
    b.apply(Action::Activate { source: CardRef::spell_trap(HUMAN, 0), targets: vec![zoa] });
    drive(&mut b, |b| b.duel.prompt().player == HUMAN && b.duel.prompt().kind == PromptKind::Idle);
    let l = labels(&mut b);
    let i = l.iter().position(|l| l == "Special Summon Metalzoa").unwrap_or_else(|| panic!("{l:?}"));
    b.click(Some(zoa));
    b.choose_menu(i);
    // The player picks its battle position.
    assert!(matches!(b.duel.prompt().kind, PromptKind::ChoosePosition { .. }), "{:?}", b.duel.prompt());
    b.apply(Action::ChoosePosition { defense: false });
    drive(&mut b, |b| b.duel.prompt().player == HUMAN && b.duel.prompt().kind == PromptKind::Idle);
    assert!(b.duel.players[HUMAN].monsters.iter().flatten().any(|m| m.card == METALZOA));
    assert!(!b.duel.players[HUMAN].deck.contains(&METALZOA));
}

/// Enemy Controller asks for its Tribute before its target: Yes picks the
/// Tribute, then the monster to take; No goes on to the monster to turn.
#[test]
fn a_leading_optional_cost_is_asked_before_the_target() {
    const ENEMY_CONTROLLER: CardId = 98045062;
    const CELTIC: CardId = 91152256;
    for yes in [true, false] {
        let mut b = scripted_battle(9);
        to_main1(&mut b);
        bare(&mut b, &[ENEMY_CONTROLLER]);
        for z in [1, 2] {
            put(&mut b, HUMAN, z, CELTIC);
            put(&mut b, AI_SEAT, z, CELTIC);
        }
        b.click(Some(CardRef::hand(HUMAN, 0)));
        let i = b.menu.as_ref().unwrap().items.iter().position(|m| m.label == "Activate").expect("Activate");
        b.choose_menu(i);
        assert!(b.optional_ask().is_some());
        b.answer_optional(yes);
        assert!(b.optional_ask().is_none());
        if yes {
            assert_eq!(b.selectable(), vec![CardRef::monster(HUMAN, 1), CardRef::monster(HUMAN, 2)]);
            b.click(Some(CardRef::monster(HUMAN, 1)));
        }
        let theirs = CardRef::monster(AI_SEAT, 2);
        // The Tribute picked can still be clicked, to put it back.
        let targets: Vec<CardRef> = b.selectable().into_iter().filter(|r| r.player == AI_SEAT).collect();
        assert_eq!(targets, vec![CardRef::monster(AI_SEAT, 1), theirs]);
        b.click(Some(theirs));
        assert!(b.selection.is_none());
        assert_eq!(b.duel.players[AI_SEAT].monsters[2].is_none(), yes, "taken");
        assert_eq!(b.duel.players[HUMAN].monsters.iter().flatten().count(), 2);
    }
}

// ------------------------------------------------------------------ sigils the human activates

/// [`scripted_battle`] in Main Phase 1, the human with those sigils, both
/// fields and hands bare.
fn sigil_battle(ids: &[&str], hand: &[CardId], extra: &[CardId]) -> Battle {
    spirit_battle(ids, hand, extra, None)
}

/// [`sigil_battle`], the human playing as a Duel Spirit.
fn spirit_battle(ids: &[&str], hand: &[CardId], extra: &[CardId], card: Option<CardId>) -> Battle {
    let mut db = CardDb::load(format!("{ROOT}/assets/data/cards/cards.db")).unwrap();
    db.load_scripts_from(format!("{ROOT}/assets/data/cards")).unwrap();
    let data = duel_core::rogue::RogueData::load(format!("{ROOT}/assets/data/rogue")).unwrap();
    let spirit = duel_core::rogue::RogueData::load_spirit(format!("{ROOT}/assets/data/rogue"), format!("{ROOT}/assets/data/spirit")).unwrap();
    // `dragonriders:2` is that group at Rank II.
    let ranked: Vec<(&str, u32)> = ids.iter().map(|id| id.split_once(':').map_or((*id, 0), |(id, n)| (id, n.parse().unwrap()))).collect();
    let groups: Vec<String> = ranked.iter().filter(|(_, n)| *n > 0).map(|(id, _)| id.to_string()).collect();
    let mine: Vec<_> = ranked.iter().map(|&(id, n)| SigilCard { carried: n, ..data.sigil(id).or_else(|| spirit.sigil(id)).unwrap().duel_card(&db).unwrap() }).collect();
    let decks = [db.random_deck(40, 3, 5), db.random_deck(40, 3, 6)];
    let races = |card: CardId| spirit.characters.iter().filter_map(|c| c.spirit.as_ref()).find(|s| s.card == card).map(|s| s.races.clone()).unwrap_or_default();
    let cfg = DuelConfig { seed: 5, first_player: HUMAN, sigils: [mine, Vec::new()], spirits: [card.map(|card| DuelSpirit { card, races: races(card), groups: groups.clone(), ..Default::default() }), None], ..Default::default() };
    let (duel, events) = Duel::new(db, decks, cfg).unwrap();
    let ai = RuleAgent::load(format!("{ROOT}/assets/data/ai/2004.json")).unwrap();
    let mut b = Battle::new(duel, events, ai, "Opponent".into());
    b.fx = Fx::instant([8000, 8000]);
    b.sigils = b.duel.players[HUMAN]
        .sigils
        .iter()
        .map(|c| SigilBadge { card: c.id, owner: HUMAN, name: String::new(), icon: Default::default(), text: String::new(), curse: false, def: None })
        .collect();
    to_main1(&mut b);
    bare(&mut b, hand);
    b.duel.players[HUMAN].extra = extra.to_vec().into();
    b.forget_legal();
    b
}

/// Skull Servant: the GY's menu Summons a Zombie from it, by 1 Tribute or 2
/// where both can be.
#[test]
fn the_gy_menu_normal_summons_from_it() {
    const SERVANT: CardId = 32274490;
    const CLOWN: CardId = 92667214;
    const DESPAIR: CardId = 71200730;
    let pile = CardRef::grave(HUMAN, 0);
    let labels = |b: &Battle| b.menu.as_ref().map(|m| m.items.iter().map(|i| i.label.clone()).collect::<Vec<_>>()).unwrap_or_default();
    let mut b = sigil_battle(&["second_hand"], &[], &[]);
    b.duel.players[HUMAN].graveyard = vec![DESPAIR, CLOWN].into();
    b.forget_legal();
    b.click(Some(pile));
    assert_eq!(labels(&b), ["Summon", "Check"]);
    b.choose_menu(0);
    assert_eq!(listed(&b), [CardRef::grave(HUMAN, 1)], "Despair has no Tributes");
    b.click(Some(CardRef::grave(HUMAN, 1)));
    assert_eq!(b.duel.players[HUMAN].monsters.iter().flatten().map(|m| m.card).collect::<Vec<_>>(), [CLOWN]);

    // A Skull Servant that is 2 Tributes, or two other monsters.
    let mut b = sigil_battle(&["second_hand", "humble_beginnings"], &[], &[]);
    b.duel.players[HUMAN].graveyard = vec![DESPAIR].into();
    for (z, id) in [(0, CLOWN), (1, CLOWN)] {
        put(&mut b, HUMAN, z, id);
    }
    b.forget_legal();
    b.click(Some(pile));
    b.choose_menu(0);
    b.click(Some(pile));
    assert_eq!(b.selectable().len(), 2, "{}", b.selection_title());
    b.click(Some(CardRef::monster(HUMAN, 0)));
    b.click(Some(CardRef::monster(HUMAN, 1)));
    assert_eq!(b.duel.players[HUMAN].monsters.iter().flatten().map(|m| m.card).collect::<Vec<_>>(), [DESPAIR], "{}", b.selection_title());

    // Both ways: the menu stays until one is chosen.
    let mut b = spirit_battle(&["second_hand", "humble_beginnings"], &[], &[], Some(SERVANT));
    b.duel.players[HUMAN].graveyard = vec![CLOWN, DESPAIR].into();
    for (z, id) in [(0, SERVANT), (1, CLOWN), (2, CLOWN)] {
        put(&mut b, HUMAN, z, id);
    }
    b.forget_legal();
    b.click(Some(pile));
    b.choose_menu(0);
    b.click(Some(CardRef::grave(HUMAN, 1)));
    b.tick();
    b.drop_stale_menu();
    assert_eq!(labels(&b), ["Summon (1 Tribute)", "Summon (2 Tributes)"]);
    b.choose_menu(0);
    b.click(Some(CardRef::monster(HUMAN, 0)));
    assert!(b.duel.players[HUMAN].monsters.iter().flatten().any(|m| m.card == DESPAIR));
}

/// What the card list offers to pick now.
fn listed(b: &Battle) -> Vec<CardRef> {
    b.card_list().map(|(_, cards)| cards.into_iter().filter(|c| c.2).map(|c| c.0).collect()).unwrap_or_default()
}

#[test]
fn fusion_time_is_on_the_extra_deck_and_waits_for_done_at_each_pick() {
    const FLAME_SWORDSMAN: CardId = 45231177;
    const FLAME_MANIPULATOR: CardId = 34460851;
    const MASAKI: CardId = 44287299;
    const CELTIC: CardId = 91152256;
    let mut b = sigil_battle(&["black_chaos_rite", "fusion_time"], &[], &[FLAME_SWORDSMAN]);
    let extra = Some(CardRef::extra(HUMAN, 0));
    let buttons = |b: &Battle| b.menu.as_ref().map(|m| m.items.iter().map(|i| i.label.clone()).collect::<Vec<_>>()).unwrap_or_default();
    b.click(extra);
    assert_eq!(buttons(&b), ["Check"], "it can't be used");
    b.cancel();
    put(&mut b, HUMAN, 0, FLAME_MANIPULATOR);
    put(&mut b, HUMAN, 1, CELTIC);
    put(&mut b, HUMAN, 2, MASAKI);
    // Not in the Sigils list: on the Extra Deck.
    assert!(b.usable_sigils().is_none() && !b.open_sigils());
    b.click(extra);
    assert_eq!(buttons(&b), ["Relic", "Check"]);
    // B: nothing used.
    b.cancel();
    b.click(extra);
    b.choose_menu(0);
    // The Fusion Monster, in the grid: the only one, and asked all the
    // same. It is marked, taken back, marked again, then Done.
    for _ in 0..5 {
        b.tick();
    }
    let marked = |b: &Battle| b.pick_grid().expect("still asked").order;
    assert!(b.pick_grid().unwrap().held && marked(&b).is_empty());
    b.finish_pick_order();
    assert!(b.pick_grid().is_some(), "nothing marked");
    let card = CardRef::extra(HUMAN, 0);
    for want in [vec![card], vec![], vec![card]] {
        b.toggle_pick_order(card);
        assert_eq!(marked(&b), want);
    }
    b.finish_pick_order();
    assert!(b.pick_grid().is_none());
    b.tick();
    let zone = |z| CardRef::monster(HUMAN, z);
    let mut open = b.selectable();
    open.sort_by_key(|r| r.idx);
    assert_eq!(open, [zone(0), zone(2)], "only its materials");
    b.click(Some(zone(2)));
    assert!(!b.selectable().contains(&zone(1)));
    b.click(Some(zone(0)));
    // Both picked: they wait for Done. Cancel: none, back on the field.
    assert!(b.materials_held());
    b.cancel();
    assert!(!b.materials_held() && b.selection.as_ref().is_some_and(|s| s.picked.is_empty()));
    assert_eq!(b.focus_request, Some(zone(0)));
    b.click(Some(zone(2)));
    assert!(!b.materials_held());
    b.click(Some(zone(0)));
    assert!(b.materials_held());
    b.done();
    drive(&mut b, |b| b.duel.prompt().kind == PromptKind::Idle);
    assert_eq!(b.duel.players[HUMAN].monsters.iter().flatten().filter(|m| m.card == FLAME_SWORDSMAN).count(), 1);
    assert_eq!(b.duel.players[HUMAN].graveyard.len(), 2);
}

#[test]
fn a_sigils_cost_is_picked_on_the_field() {
    const DARK_MAGICIAN: CardId = 46986414;
    const DMOC: CardId = 40737112;
    let mut b = sigil_battle(&["black_chaos_rite"], &[DMOC], &[]);
    put(&mut b, HUMAN, 0, DARK_MAGICIAN);
    put(&mut b, HUMAN, 1, DARK_MAGICIAN);
    assert!(b.open_sigils());
    assert_eq!(listed(&b), [CardRef::sigil(HUMAN, 0)]);
    b.cancel();
    assert!(b.selection.is_none() && b.usable_sigils().is_some());
    b.open_sigils();
    b.click(Some(CardRef::sigil(HUMAN, 0)));
    assert_eq!(b.selectable().len(), 2);
    b.click(Some(CardRef::monster(HUMAN, 1)));
    assert!(b.duel.players[HUMAN].monsters[1].is_none(), "Tributed");
}

#[test]
fn a_sigil_asks_its_own_question_with_its_effect_in_the_info_panel() {
    const TRAP_HOLE: CardId = 4206964;
    let mut b = sigil_battle(&["typhoon"], &[], &[]);
    for p in [HUMAN, AI_SEAT] {
        b.duel.players[p].spell_traps[0] = Some(duel_core::state::FieldCard::new(TRAP_HOLE, Position::FaceDownDefense, 0));
    }
    b.forget_legal();
    drive(&mut b, |b| b.window_prompt().is_some_and(|w| w.title.contains("destroy")));
    assert_eq!(b.window_prompt().unwrap().title, "Would you like to destroy your Spell/Trap Card?");
    b.tick();
    let typhoon = b.duel.card_at(CardRef::sigil(HUMAN, 0));
    assert_eq!(b.detail, typhoon);
    // Pointing at a card shows it, till the next question.
    b.set_hover(Some(CardRef::spell_trap(HUMAN, 0)));
    b.tick();
    assert_eq!(b.detail, Some(TRAP_HOLE));
}

#[test]
fn a_spirit_that_may_stay_asks_whether_it_returns() {
    const SUSA: CardId = 40473581;
    for stays in [true, false] {
        let mut b = sigil_battle(&["good_spirits"], &[SUSA], &[]);
        b.apply(Action::NormalSummon { hand_idx: 0, tributes: Vec::new() });
        drive(&mut b, |b| b.window_prompt().is_some_and(|w| w.title.contains("Return")));
        let w = b.window_prompt().unwrap();
        assert_eq!(w.title, "Return this card to the hand?");
        b.run(w.options[stays as usize].1.clone());
        drive(&mut b, |b| b.duel.turn == 2);
        assert_eq!(b.duel.players[HUMAN].monsters.iter().flatten().count(), stays as usize);
        assert_eq!(b.duel.players[HUMAN].hand.contains(&SUSA), !stays);
    }
}

#[test]
fn a_tribute_summon_goes_to_the_zone_of_the_first_tribute_picked() {
    const CELTIC: CardId = 91152256;
    const BLUE_EYES: CardId = 89631139;
    let mut b = battle(3);
    to_main1(&mut b);
    bare(&mut b, &[BLUE_EYES]);
    put(&mut b, HUMAN, 0, CELTIC);
    put(&mut b, HUMAN, 4, CELTIC);
    b.click(Some(CardRef::hand(HUMAN, 0)));
    let i = b.menu.as_ref().unwrap().items.iter().position(|m| m.label.starts_with("Summon")).unwrap();
    b.choose_menu(i);
    b.click(Some(CardRef::monster(HUMAN, 4)));
    b.click(Some(CardRef::monster(HUMAN, 0)));
    assert_eq!(b.duel.card_at(CardRef::monster(HUMAN, 4)), Some(BLUE_EYES));
    assert_eq!(b.duel.players[HUMAN].monster_count(), 1);
}

/// The info panel shows each Sheep Token in its colour, even once it's gone.
#[test]
fn a_token_pointed_at_keeps_its_own_artwork() {
    let mut b = battle(1);
    for z in 0..2 {
        let mut t = duel_core::state::FieldCard::new(73915052, Position::FaceUpDefense, 1);
        t.token_from = Some((73915051, z as u8));
        b.duel.players[HUMAN].monsters[z] = Some(t);
    }
    for z in [1, 0, 1] {
        b.set_hover(Some(CardRef::monster(HUMAN, z)));
        assert_eq!(b.detail_token(), Some((73915051, z as u8)));
    }
    b.duel.players[HUMAN].monsters[1] = None;
    assert_eq!(b.detail_token(), Some((73915051, 1)));
}

#[test]
fn sigils_of_one_phase_go_on_the_chain_together_unasked() {
    let mut b = sigil_battle(&["eternal_flame", "bottomless_draw", "eternal_flame"], &[], &[]);
    bare(&mut b, &[]);
    let shown = |b: &Battle| b.duel.chain().len();
    b.apply(b.phase_action(Phase::End).unwrap());
    for _ in 0..20 {
        assert!(!matches!(b.duel.prompt().kind, PromptKind::Declare { .. }), "nobody is asked for an order");
        if b.duel.turn_player != HUMAN {
            break;
        } else {
            b.tick();
            assert!(b.duel.turn_player != HUMAN || shown(&b) == 0, "one tick puts them all on");
            assert!(b.detail.is_none_or(|id| b.sigil_badge(id).is_none()), "nothing asked: the info panel is left alone");
        }
    }
    assert_eq!(b.duel.players[AI_SEAT].lp, 8000 - 400);
    assert_eq!(b.duel.players[HUMAN].hand.len(), 1);
}

/// Family Plot: the list of the GY covers the field, so the monsters there
/// that can be Tributed are in it too.
#[test]
fn tributes_from_the_gy_and_the_field_are_in_one_list() {
    const DESPAIR: CardId = 71200730; // Despair from the Dark, zombie L8
    const SERVANT: CardId = 32274490;
    const CELTIC: CardId = 91152256;
    let mut b = sigil_battle(&["family_plot"], &[DESPAIR], &[]);
    put(&mut b, HUMAN, 1, CELTIC);
    b.duel.players[HUMAN].graveyard = vec![SERVANT, SERVANT].into();
    b.forget_legal();
    b.click(Some(CardRef::hand(HUMAN, 0)));
    let i = b.menu.as_ref().unwrap().items.iter().position(|i| i.label.contains("Summon")).unwrap();
    b.choose_menu(i);
    let (celtic, first) = (CardRef::monster(HUMAN, 1), CardRef::grave(HUMAN, 0));
    assert_eq!(listed(&b), [celtic, first, CardRef::grave(HUMAN, 1)]);
    b.click(Some(celtic));
    // The one picked stays in it, checked.
    let (_, cards) = b.card_list().unwrap();
    assert!(cards.iter().any(|c| c.0 == celtic && c.3 && !c.2) && listed(&b).len() == 2);
    b.click(Some(first));
    assert!(b.selection.is_none());
    assert_eq!(b.duel.players[HUMAN].monsters[1].as_ref().map(|m| m.card), Some(DESPAIR));
    assert_eq!((b.duel.players[HUMAN].banished.to_vec(), b.duel.players[HUMAN].graveyard.to_vec()), (vec![SERVANT], vec![SERVANT, CELTIC]));
}

/// Shovel: none, 1 or 2 cards pay for it, each choice open until Done.
#[test]
fn shovel_is_paid_with_up_to_two_cards() {
    const SERVANT: CardId = 32274490;
    const RYU: CardId = 57281778; // Ryu Kokki, zombie L6
    const DESPAIR: CardId = 71200730; // zombie L8
    const POT: CardId = 55144522;
    let start = |yes: bool| {
        let mut b = sigil_battle(&["shovel"], &[POT, POT, POT], &[]);
        b.duel.players[HUMAN].deck = vec![SERVANT, RYU, DESPAIR].into();
        b.forget_legal();
        assert!(b.open_sigils());
        b.click(Some(CardRef::sigil(HUMAN, 0)));
        assert!(b.optional_ask().unwrap().contains("Level 7 or higher"));
        b.answer_optional(yes);
        b
    };
    let sent = |b: &mut Battle| {
        for _ in 0..5 {
            b.tick();
        }
        // The only one there is goes at once.
        match b.pick_grid() {
            Some(g) => g.cells.iter().map(|c| c.id).collect::<Vec<_>>(),
            None => b.duel.players[HUMAN].graveyard.iter().copied().filter(|&c| c != POT).collect(),
        }
    };
    assert_eq!(sent(&mut start(false)), [SERVANT]);
    let mut b = start(true);
    b.click(Some(CardRef::hand(HUMAN, 0)));
    assert!(b.can_finish() && b.selection.is_some(), "1, or one more");
    let mut two = start(true);
    b.finish();
    let mut got = sent(&mut b);
    got.sort_unstable();
    assert_eq!(got, [SERVANT, RYU]);
    two.click(Some(CardRef::hand(HUMAN, 0)));
    two.click(Some(CardRef::hand(HUMAN, 2)));
    if two.selection.is_some() {
        two.finish();
    }
    assert_eq!(sent(&mut two), [DESPAIR]);
    assert_eq!(two.duel.players[HUMAN].hand.len(), 1);
}

/// Unmarked Grave: asked on the field, as Dark Hole resolves; the monster is
/// picked, or Done lets it be banished.
#[test]
fn unmarked_grave_asks_on_the_field() {
    const SERVANT: CardId = 32274490;
    const DARK_HOLE: CardId = 53129443;
    for save in [true, false] {
        let mut b = sigil_battle(&["unmarked_grave"], &[DARK_HOLE], &[]);
        put(&mut b, HUMAN, 1, SERVANT);
        b.duel.players[HUMAN].monsters[1].as_mut().unwrap().banish_leaving = true;
        b.forget_legal();
        b.click(Some(CardRef::hand(HUMAN, 0)));
        b.choose_menu(0);
        for _ in 0..5 {
            b.tick();
        }
        let at = CardRef::monster(HUMAN, 1);
        assert!(b.selection_title().contains("would be banished"), "{} {:?}", b.selection_title(), b.duel.prompt());
        assert_eq!(b.selectable(), vec![at]);
        assert!(b.card_list().is_none() && b.can_finish(), "on the field, and Done is there");
        if save {
            b.click(Some(at));
        }
        if b.selection.is_some() {
            b.finish();
        }
        for _ in 0..5 {
            b.tick();
        }
        let p = &b.duel.players[HUMAN];
        assert!(p.monsters[1].is_none());
        assert_eq!((p.graveyard.contains(&SERVANT), p.banished.contains(&SERVANT)), (save, !save));
    }
}

/// Only zones can be shut: a click on the 9th or later sigil (they, the buffs
/// and the groups are one list) or card of a pile crashed the game.
#[test]
fn a_card_far_down_a_list_can_be_clicked() {
    let mut b = battle(3);
    for loc in [Location::Sigil, Location::Grave, Location::Deck, Location::Hand, Location::Banished, Location::Extra] {
        for idx in [0, 7, 8, 40] {
            let r = CardRef { player: HUMAN, loc, idx };
            assert!(!b.shut(r));
            b.click(Some(r));
        }
    }
}

/// Dragonriders from a hand monster's own menu, first in it: the Dragon,
/// then a Tribute. Cancelled before the Dragon is picked, nothing is used.
#[test]
fn a_warrior_rides_from_its_own_menu() {
    const CURSE: CardId = 28279543; // Curse of Dragon
    const KNIGHT: CardId = 6368038; // Gaia The Fierce Knight
    const CELTIC: CardId = 91152256;
    let mut b = spirit_battle(&["rider_and_mount", "dragonriders:2"], &[KNIGHT, CELTIC], &[], Some(66889139));
    b.duel.players[HUMAN].monsters[0] = Some(duel_core::state::FieldCard::new(CURSE, Position::FaceUpAttack, 0));
    b.duel.players[HUMAN].monsters[1] = Some(duel_core::state::FieldCard::new(CELTIC, Position::FaceDownDefense, 0));
    b.forget_legal();
    let labels = |b: &Battle, i: usize| b.commands_for(CardRef::hand(HUMAN, i)).into_iter().map(|m| m.label).collect::<Vec<_>>();
    assert_eq!(labels(&b, 0)[0], "Ride a Dragon", "{:?}", labels(&b, 0));
    let open = |b: &mut Battle| {
        b.click(Some(CardRef::hand(HUMAN, 0)));
        b.choose_menu(0);
        assert_eq!(b.selection.as_ref().map(|s| b.selection_options(s)), Some(vec![CardRef::monster(HUMAN, 0)]));
    };
    open(&mut b);
    b.cancel();
    assert!(b.selection.is_none() && b.duel.prompt().kind == PromptKind::Idle && labels(&b, 0)[0] == "Ride a Dragon");
    open(&mut b);
    b.click(Some(CardRef::monster(HUMAN, 0)));
    for _ in 0..12 {
        b.tick();
    }
    // Only the Tribute is left to pick.
    assert!(b.duel.players[HUMAN].hand.contains(&KNIGHT));
    b.click(Some(CardRef::monster(HUMAN, 1)));
    for _ in 0..12 {
        b.tick();
    }
    assert!(b.duel.players[HUMAN].spell_traps.iter().flatten().any(|c| c.card == KNIGHT && c.rider));
    assert!(b.duel.players[HUMAN].graveyard.contains(&CELTIC) && b.riding.is_empty());
    // Once per turn.
    assert!(!labels(&b, 0).contains(&"Ride a Dragon".to_string()));
}
