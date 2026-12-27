//! Sigils and curses that change the start of the Duel: the opening hand, the
//! hand size limit, the normal draw, and the cards brought in during the
//! first Standby Phases (rules `order-of-the-start-of-the-duel`,
//! `sigil-hand-size-limit`).

use duel_core::engine::PromptKind;
use duel_core::state::FieldCard;
use duel_core::*;

use crate::common::*;

const SILVER_FANG: CardId = 90357090; // L3 1200/800
const CELTIC: CardId = 91152256; // L4 1400/1200
const BEWD: CardId = 89631139;
const SUMMONED_SKULL: CardId = 70781052; // L6
const METALMORPH: CardId = 68540058;
const STRONGHOLD: CardId = 13955608;
const AXE_OF_DESPAIR: CardId = 40619825;
const HARPIE_LADY: CardId = 76812113;
const UMI: CardId = 22702055;
const TOON_WORLD: CardId = 15259703;
const PYRAMID_OF_LIGHT: CardId = 53569894;
const FINAL_COUNTDOWN: CardId = 95308449;
const HORUS_LV4: CardId = 75830094;
const LEVEL_UP: CardId = 25290459;
const Y_DRAGON_HEAD: CardId = 65622692;
const BLACK_LUSTER_RITUAL: CardId = 55761792;
const NECROVALLEY: CardId = 47355498;
const DESTINY_BOARD: CardId = 94212438;
const SANCTUARY: CardId = 56433456;
const INFINITE_CARDS: CardId = 94163677;
const ENERVATING_MIST: CardId = 26022485;
const TOON_MERMAID: CardId = 65458948;
const PARASITE: CardId = 27911549;
const SANGA: CardId = 25955164;
const KAZEJIN: CardId = 62340868;
const SUIJIN: CardId = 98434877;
const GATE_GUARDIAN: CardId = 25833572;
const RED_GADGET: CardId = 86445415;
const GREEN_GADGET: CardId = 41172955;
const YELLOW_GADGET: CardId = 13839120;
const BURST_STREAM: CardId = 17655904;
const FREED: CardId = 49681811;
const REINFORCEMENT: CardId = 32807846;
const MST: CardId = 5318639;
const FISSURE: CardId = 66788016;
const TRIBUTE_TO_THE_DOOMED: CardId = 79759861;
const DIAN_KETO: CardId = 84257639;
const SHINING_ANGEL: CardId = 95956346;
const TYRANT_DRAGON: CardId = 94568601;
const TRAP_HOLE: CardId = 4206964;
const POT_OF_GREED: CardId = 55144522;

const ATT: Position = Position::FaceUpAttack;

/// A new Duel in turn 1's Draw Phase, nothing passed yet.
fn begin(mine: &[&str], theirs: &[&str]) -> Duel {
    begin_with([sigil_cards(mine), sigil_cards(theirs)])
}

fn begin_with(sigils: [Vec<SigilCard>; 2]) -> Duel {
    let deck = vec![SILVER_FANG; 40];
    Duel::new(db(), [deck.clone(), deck], DuelConfig { sigils, ..Default::default() }).unwrap().0
}

/// [`begin`], `cards` the bottom of player 0's Deck, no cards in the hands.
fn with_deck(mine: &[&str], cards: &[CardId]) -> Duel {
    let mut d = begin(mine, &[]);
    empty_hands(&mut d);
    put_in_deck(&mut d, 0, cards);
    d
}

fn empty_hands(d: &mut Duel) {
    for p in 0..2 {
        d.players[p].hand.clear();
    }
}

fn put_in_deck(d: &mut Duel, p: PlayerId, cards: &[CardId]) {
    d.players[p].deck = cards.iter().copied().chain(vec![SILVER_FANG; 20]).collect::<Vec<_>>().into();
}

fn hand(d: &Duel, p: PlayerId) -> Vec<CardId> {
    d.players[p].hand.iter().copied().collect()
}

fn count(d: &Duel, p: PlayerId, card: CardId) -> usize {
    hand(d, p).iter().filter(|&&c| c == card).count()
}

fn in_deck(d: &Duel, p: PlayerId, card: CardId) -> usize {
    d.players[p].deck.iter().filter(|&&c| c == card).count()
}

fn field_card(d: &Duel, p: PlayerId) -> Option<CardId> {
    d.players[p].field_zone.as_ref().map(|f| f.card)
}

fn spells(d: &Duel, p: PlayerId) -> Vec<CardId> {
    d.players[p].spell_traps.iter().flatten().map(|f| f.card).collect()
}

/// Pass the windows up to a sigil's effect that waits to be used.
fn to_trigger(d: &mut Duel, phase: Phase) {
    for _ in 0..40 {
        match d.prompt().kind {
            PromptKind::ChooseTargets { .. } => return,
            PromptKind::Pick { .. } => {
                let card = picks(d)[0];
                d.apply(Action::Pick { card }).unwrap();
            }
            PromptKind::Window { .. } => {
                d.apply(Action::Pass).unwrap();
            }
            _ if d.phase != phase => {
                d.apply(Action::NextPhase).unwrap();
            }
            _ => return,
        }
    }
}

/// Use the effect that waits, and pass until it asks for a pick or is done.
fn use_it(d: &mut Duel) {
    let PromptKind::ChooseTargets { source } = d.prompt().kind else { panic!("{:?}", d.prompt().kind) };
    d.apply(Action::Activate { source, targets: Vec::new() }).unwrap();
    while matches!(d.prompt().kind, PromptKind::Window { .. }) {
        d.apply(Action::Pass).unwrap();
    }
}

fn picks(d: &Duel) -> Vec<CardRef> {
    d.legal_actions().into_iter().filter_map(|a| if let Action::Pick { card } = a { Some(card) } else { None }).collect()
}

fn pick(d: &mut Duel, card: CardId) {
    let at = picks(d).into_iter().find(|&r| d.card_at(r) == Some(card)).unwrap_or_else(|| panic!("{card} can't be picked"));
    d.apply(Action::Pick { card: at }).unwrap();
}

// ------------------------------------------------------- The opening hand

#[test]
fn the_opening_hand_is_five_and_what_sigils_and_curses_change() {
    for (mine, want) in [
        (vec![], 5),
        (vec!["millennium_eye"], 6),
        (vec!["millennium_eye", "millennium_eye"], 7),
        (vec!["destiny_draw"], 7),
        (vec!["premature_triumph"], 4),
        (vec!["set_it_up"], 2),
        (vec!["short_handed"], 3),
        (vec!["short_handed+"], 2),
        (vec!["millennium_eye", "short_handed"], 4),
        (vec!["set_it_up", "premature_triumph", "short_handed+"], 0),
    ] {
        let d = begin(&mine, &[]);
        assert_eq!((d.players[0].hand.len(), d.players[1].hand.len()), (want, 5), "{mine:?}");
        let d = begin(&[], &mine);
        assert_eq!((d.players[0].hand.len(), d.players[1].hand.len()), (5, want), "{mine:?}, theirs");
    }
}

#[test]
fn grimoire_of_greed_draws_six_then_discards_five_of_its_players_choice() {
    let mut d = begin(&["grimoire_of_greed"], &[]);
    d.players[0].hand = vec![METALMORPH; 5].into();
    to_trigger(&mut d, Phase::Draw);
    use_it(&mut d);
    assert_eq!(d.phase, Phase::Draw);
    assert_eq!(d.players[0].hand.len(), 11);
    for _ in 0..5 {
        pick(&mut d, METALMORPH);
    }
    assert_eq!(hand(&d, 0), vec![SILVER_FANG; 6]);
    assert_eq!(d.players[0].graveyard.len(), 5);
    // Once: not at the next Draw Phase.
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main1);
    assert_eq!(d.players[0].hand.len(), 7);
}

// ---------------------------------------------------- The hand size limit

#[test]
fn the_hand_size_limit_is_what_sigils_curses_and_cards_make_it() {
    for (mine, want) in [
        (vec![], 6),
        (vec!["deep_pockets"], 9),
        (vec!["deep_pockets", "deep_pockets"], 12),
        (vec!["starving_library"], 3),
        (vec!["divine_archive"], 8),
        (vec!["starving_library", "divine_archive"], 5),
        (vec!["starving_library", "deep_pockets"], 6),
        (vec!["mass_grave"], 4),
        (vec!["empty_hand_pact"], 4),
        (vec!["crowded_crypt"], 2),
        (vec!["crowded_crypt", "empty_hand_pact", "hand_limiter"], 0),
        (vec!["hand_limiter"], 4),
        (vec!["hand_limiter+"], 3),
    ] {
        let mut d = sigil_duel(&mine, &[]);
        assert_eq!(d.hand_limit_of(0), Some(want), "{mine:?}");
        assert_eq!(d.hand_limit_of(1), Some(6));
        // Enervating Mist's 5 is in place of a sigil's 3 or 8.
        up(&mut d, 1, 0, ENERVATING_MIST);
        let changed = match mine.as_slice() {
            ["starving_library"] | ["divine_archive"] | ["starving_library", "divine_archive"] => 5,
            ["starving_library", "deep_pockets"] => 8,
            _ => (want as i32 - 1).max(0) as usize,
        };
        let changed = if mine.len() == 3 { 0 } else { changed };
        assert_eq!(d.hand_limit_of(0), Some(changed), "{mine:?} with Enervating Mist");
        // Infinite Cards: none at all.
        d.players[1].spell_traps[0] = None;
        up(&mut d, 1, 0, INFINITE_CARDS);
        assert_eq!(d.hand_limit_of(0), None, "{mine:?} with Infinite Cards");
    }
}

#[test]
fn the_turn_ends_with_the_discard_to_the_changed_limit() {
    let mut d = sigil_duel(&["starving_library"], &[]);
    d.players[0].hand = vec![SILVER_FANG; 5].into();
    while d.phase != Phase::End {
        d.apply(Action::NextPhase).unwrap();
        while matches!(d.prompt().kind, PromptKind::Window { .. }) {
            d.apply(Action::Pass).unwrap();
        }
    }
    d.apply(Action::EndTurn).unwrap();
    assert_eq!(d.hand_limit_discard(), Some((3, 5)));
}

// -------------------------------------------------------- The normal draw

#[test]
fn starving_library_draws_one_more_for_the_normal_draw() {
    for (mine, want) in [(vec!["starving_library"], 2), (vec!["divine_archive"], 2), (vec!["starving_library", "divine_archive"], 2), (vec![], 1)] {
        let mut d = begin(&[], &mine);
        empty_hands(&mut d);
        next_turn(&mut d, Phase::Main1);
        assert_eq!((d.players[0].hand.len(), d.players[1].hand.len()), (0, want), "{mine:?}");
        // The next turn is the other player's: 1.
        next_turn(&mut d, Phase::Main1);
        assert_eq!(d.players[0].hand.len(), 1);
    }
    // Only the normal draw: Pot of Greed draws 2.
    let mut d = sigil_duel(&["starving_library"], &[]);
    d.players[0].hand = vec![POT_OF_GREED].into();
    activate(&mut d, POT_OF_GREED, vec![]);
    run(&mut d);
    assert_eq!(d.players[0].hand.len(), 2);
}

#[test]
fn destiny_draw_adds_a_chosen_card_instead_of_the_normal_draw_once() {
    let mut d = begin(&[], &["destiny_draw"]);
    empty_hands(&mut d);
    put_in_deck(&mut d, 1, &[METALMORPH, METALMORPH]);
    let size = d.players[1].deck.len();
    while d.turn == 1 {
        pass_windows(&mut d);
        d.apply(if d.phase == Phase::End { Action::EndTurn } else { Action::NextPhase }).unwrap();
    }
    to_trigger(&mut d, Phase::Draw);
    assert_eq!((d.turn, d.phase), (2, Phase::Draw));
    use_it(&mut d);
    pick(&mut d, METALMORPH);
    to_phase(&mut d, Phase::Main1);
    assert_eq!(hand(&d, 1), [METALMORPH], "no draw as well");
    assert_eq!(d.players[1].deck.len(), size - 1);
    // Used: turn 4 draws as usual.
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main1);
    assert_eq!(hand(&d, 1), [METALMORPH, SILVER_FANG]);
}

#[test]
fn destiny_draw_can_be_declined_and_kept() {
    let mut d = begin(&[], &["destiny_draw"]);
    empty_hands(&mut d);
    while d.turn == 1 {
        pass_windows(&mut d);
        d.apply(if d.phase == Phase::End { Action::EndTurn } else { Action::NextPhase }).unwrap();
    }
    for want in [1, 2] {
        to_trigger(&mut d, Phase::Draw);
        assert!(matches!(d.prompt().kind, PromptKind::ChooseTargets { .. }), "offered {want}");
        d.apply(Action::Pass).unwrap();
        assert_eq!(d.players[1].hand.len(), want, "the normal draw");
        let turn = d.turn;
        while d.turn < turn + 2 {
            pass_windows(&mut d);
            d.apply(if d.phase == Phase::End { Action::EndTurn } else { Action::NextPhase }).unwrap();
        }
    }
}

#[test]
fn only_one_effect_replaces_the_normal_draw() {
    let mut d = begin(&[], &["destiny_draw"]);
    empty_hands(&mut d);
    put_in_deck(&mut d, 1, &[CELTIC, CELTIC, CELTIC]);
    place(&mut d, 1, 0, FREED, ATT);
    next_turn(&mut d, Phase::Main1);
    assert_eq!(d.turn, 2);
    assert_eq!(d.players[1].hand.len(), 1, "one card, by one of them");
}

// ----------------------------------------------- Added from the Deck

/// Every sigil that adds 1 card, and a card it finds.
const FETCHES: [(&str, CardId); 11] = [
    ("metal_coating", METALMORPH),
    ("gadget_stronghold", STRONGHOLD),
    ("armory_aid", AXE_OF_DESPAIR),
    ("terraforming", UMI),
    ("final_hour", FINAL_COUNTDOWN),
    ("level_one", HORUS_LV4),
    ("level_up", LEVEL_UP),
    ("union_hangar", Y_DRAGON_HEAD),
    ("ten_thousand_hands", BLACK_LUSTER_RITUAL),
    ("necrovalley_throne", NECROVALLEY),
    ("final_message", DESTINY_BOARD),
];

#[test]
fn a_card_goes_from_the_deck_to_the_hand_in_the_first_standby_phase() {
    for (id, card) in FETCHES {
        let mut d = with_deck(&[id], &[card, card]);
        to_phase(&mut d, Phase::Standby);
        assert_eq!(hand(&d, 0), [card], "{id}");
        assert_eq!(in_deck(&d, 0, card), 1);
        // Once per Duel.
        next_turn(&mut d, Phase::Main1);
        assert_eq!(hand(&d, 0), [card], "{id}");
    }
}

#[test]
fn with_none_in_the_deck_it_waits_for_a_later_standby_phase_of_either_player() {
    for (id, card) in FETCHES {
        let mut d = with_deck(&[id], &[]);
        to_phase(&mut d, Phase::Main1);
        assert!(hand(&d, 0).is_empty(), "{id}: nothing is made up");
        put_in_deck(&mut d, 0, &[card]);
        // The opponent's Standby Phase.
        next_turn(&mut d, Phase::Standby);
        assert_eq!((d.turn_player, hand(&d, 0)), (1, vec![card]), "{id}");
    }
}

#[test]
fn copies_that_share_add_one_card_and_the_others_one_each() {
    for (id, card) in FETCHES {
        let shared = ["metal_coating", "gadget_stronghold", "level_up", "necrovalley_throne"].contains(&id);
        let mut d = with_deck(&[id, id], &[card, card, card]);
        next_turn(&mut d, Phase::Main1);
        assert_eq!(count(&d, 0, card), if shared { 1 } else { 2 }, "{id}");
    }
}

#[test]
fn harpies_call_adds_up_to_three() {
    for (n, want) in [(1, 1), (3, 3), (4, 3)] {
        let mut d = with_deck(&["harpies_call"], &vec![HARPIE_LADY; n]);
        to_phase(&mut d, Phase::Main1);
        assert_eq!(count(&d, 0, HARPIE_LADY), want);
    }
}

#[test]
fn level_one_takes_no_other_lv_monster() {
    const HORUS_LV6: CardId = 11224103;
    let mut d = with_deck(&["level_one"], &[HORUS_LV6, SUMMONED_SKULL]);
    to_phase(&mut d, Phase::Main1);
    assert!(hand(&d, 0).is_empty());
}

#[test]
fn set_it_up_adds_the_chosen_card() {
    let mut run = duel_core::rogue::RogueRun::new(&rogue_data(), 3);
    run.sigils = vec!["set_it_up".into()];
    run.set_it_up = Some(METALMORPH);
    let card = run.duel_card(rogue_data().sigil("set_it_up").unwrap(), &db()).unwrap();
    let mut d = begin_with([vec![card], Vec::new()]);
    assert_eq!(d.players[0].hand.len(), 2);
    empty_hands(&mut d);
    put_in_deck(&mut d, 0, &[METALMORPH, STRONGHOLD]);
    to_phase(&mut d, Phase::Main1);
    assert_eq!(hand(&d, 0), [METALMORPH]);
}

#[test]
fn ultimate_gate_adds_each_of_the_three_the_hand_lacks() {
    let mut d = with_deck(&["ultimate_gate_combination"], &[SANGA, SANGA, KAZEJIN, SUIJIN]);
    d.players[0].hand = vec![KAZEJIN].into();
    to_phase(&mut d, Phase::Main1);
    let mut have = hand(&d, 0);
    have.sort();
    assert_eq!(have, [SANGA, KAZEJIN, SUIJIN]);
    assert_eq!(in_deck(&d, 0, SANGA), 1);
}

#[test]
fn ultimate_gates_effects_hold_with_only_gate_guardian() {
    let mut d = sigil_duel(&["ultimate_gate_combination"], &[]);
    d.players[0].hand.clear();
    put_in_deck(&mut d, 0, &[GATE_GUARDIAN]);
    place(&mut d, 0, 0, SUIJIN, ATT);
    let source = CardRef::sigil(0, 0);
    let targets = options_at(&d, source).into_iter().next().expect("Gate Guardian can be Summoned");
    d.apply(Action::Activate { source, targets }).unwrap();
    run(&mut d);
    assert!(monsters(&d, 0).contains(&GATE_GUARDIAN));
    assert!(options_at(&d, source).is_empty(), "once per turn");
}

#[test]
fn guardians_armory_adds_a_guardian_and_its_equip_spell() {
    const PAIRS: [(CardId, CardId); 6] =
        [(73544866, 68427465), (10755153, 95638658), (74367458, 69243953), (47150851, 32022366), (9633505, 95515060), (46037213, 21900719)];
    // From outside the Duel, with none in the Deck.
    let mut d = with_deck(&["guardians_armory"], &[]);
    let size = d.players[0].deck.len();
    to_phase(&mut d, Phase::Main1);
    let have = hand(&d, 0);
    assert_eq!(have.len(), 2);
    assert!(PAIRS.contains(&(have[0], have[1])), "{have:?}");
    assert_eq!(d.players[0].deck.len(), size);
    // From the Deck when it has them.
    let all: Vec<CardId> = PAIRS.iter().flat_map(|&(a, b)| [a, b]).collect();
    let mut d = with_deck(&["guardians_armory"], &all);
    let size = d.players[0].deck.len();
    to_phase(&mut d, Phase::Main1);
    let have = hand(&d, 0);
    assert!(PAIRS.contains(&(have[0], have[1])), "{have:?}");
    assert_eq!(d.players[0].deck.len(), size - 2);
}

#[test]
fn guardians_armory_protects_a_guardian_while_its_card_is_face_up() {
    const ELMA: CardId = 74367458;
    const BUTTERFLY_DAGGER: CardId = 69243953;
    for (dagger, safe) in [(true, true), (false, false)] {
        let mut d = sigil_duel(&[], &["guardians_armory"]);
        place(&mut d, 1, 0, ELMA, ATT);
        if dagger {
            up(&mut d, 0, 4, BUTTERFLY_DAGGER);
        }
        d.players[0].hand = vec![TRIBUTE_TO_THE_DOOMED, SILVER_FANG, FISSURE].into();
        assert_eq!(options_at(&d, hand_ref(&d, 0, TRIBUTE_TO_THE_DOOMED)).is_empty(), safe, "targeted");
        activate(&mut d, FISSURE, vec![]);
        run(&mut d);
        assert_eq!(monster(&d, 1, 0) == Some(ELMA), safe, "destroyed");
    }
}

// --------------------------------------------------------------- Placed

#[test]
fn toon_world_is_placed_without_being_activated() {
    for id in ["toon_premiere", "toon_kingdom"] {
        let mut d = with_deck(&[id], &[TOON_WORLD]);
        to_phase(&mut d, Phase::Main1);
        assert_eq!(spells(&d, 0), [TOON_WORLD], "{id}");
        assert_eq!(d.players[0].lp, 8000, "its cost isn't paid");
        assert_eq!(in_deck(&d, 0, TOON_WORLD), 0);
    }
}

#[test]
fn placing_waits_for_a_free_zone() {
    let mut d = with_deck(&["toon_premiere"], &[TOON_WORLD]);
    for z in 0..5 {
        set_trap(&mut d, 0, z, TRAP_HOLE);
    }
    to_phase(&mut d, Phase::Main1);
    assert_eq!(in_deck(&d, 0, TOON_WORLD), 1);
    d.players[0].spell_traps[2] = None;
    next_turn(&mut d, Phase::Main1);
    assert!(spells(&d, 0).contains(&TOON_WORLD));
}

#[test]
fn toon_kingdoms_toons_attack_the_turn_they_are_summoned() {
    for (id, can) in [("toon_kingdom", true), ("toon_premiere", false)] {
        let mut d = sigil_duel(&[id], &[]);
        up(&mut d, 0, 0, TOON_WORLD);
        d.players[0].hand = vec![TOON_MERMAID].into();
        let source = hand_ref(&d, 0, TOON_MERMAID);
        let targets = options_at(&d, source).into_iter().next().expect("it can be Summoned");
        d.apply(Action::Activate { source, targets }).unwrap();
        run(&mut d);
        to_phase(&mut d, Phase::Battle);
        let zone = zone_of(&d, 0, TOON_MERMAID);
        assert_eq!(!attack_options(&d, zone).is_empty(), can, "{id}");
        assert_eq!(stats(&d, 0, zone).0, if can { 1900 } else { 1400 });
    }
}

#[test]
fn ocean_dominion_places_umi_in_an_empty_field_zone() {
    let mut d = with_deck(&["ocean_dominion"], &[UMI]);
    d.players[0].field_zone = Some(FieldCard::new(NECROVALLEY, ATT, 0));
    to_phase(&mut d, Phase::Main1);
    assert_eq!(field_card(&d, 0), Some(NECROVALLEY), "only into an empty one");
    d.players[0].field_zone = None;
    next_turn(&mut d, Phase::Main1);
    assert_eq!(field_card(&d, 0), Some(UMI));
    // It can't be destroyed by card effects.
    d.players[1].hand = vec![MST].into();
    let targets = vec![CardRef::field_zone(0)];
    d.apply(Action::Activate { source: hand_ref(&d, 1, MST), targets }).unwrap();
    run(&mut d);
    assert_eq!(field_card(&d, 0), Some(UMI));
}

#[test]
fn heavenly_court_activates_the_sanctuary_on_a_chain_of_its_own() {
    let mut d = with_deck(&["heavenly_court"], &[SANCTUARY]);
    to_trigger(&mut d, Phase::Standby);
    let PromptKind::ChooseTargets { source } = d.prompt().kind else { panic!() };
    let mut ev = d.apply(Action::Activate { source, targets: Vec::new() }).unwrap();
    ev.extend(run(&mut d));
    assert_eq!(field_card(&d, 0), Some(SANCTUARY));
    let sanctuary: Vec<usize> = ev.iter().filter_map(|e| if let Event::Activate { card: SANCTUARY, link, .. } = e { Some(*link) } else { None }).collect();
    assert_eq!(sanctuary, [1], "activated, chain link 1: {ev:?}");
    assert_eq!(d.phase, Phase::Standby);
}

#[test]
fn heavenly_courts_other_effects() {
    let mut d = sigil_duel(&["heavenly_court"], &[]);
    place(&mut d, 0, 0, SHINING_ANGEL, ATT);
    d.players[0].hand = vec![DIAN_KETO].into();
    activate(&mut d, DIAN_KETO, vec![]);
    run(&mut d);
    assert_eq!((d.players[0].lp, d.players[1].lp), (9000, 7000));
    assert_eq!(atk(&d, 0, 0), 2400);
}

#[test]
fn parasite_infestation_goes_into_the_opponents_deck() {
    let mut d = begin(&["parasite_infestation"], &[]);
    let size = d.players[1].deck.len();
    to_phase(&mut d, Phase::Standby);
    assert_eq!(in_deck(&d, 1, PARASITE), 1);
    assert_eq!((d.players[1].deck.len(), d.players[1].hand.len()), (size + 1, 5));
    // Drawn, it is Special Summoned and deals 1000 damage.
    d.players[1].deck = vec![SILVER_FANG, SILVER_FANG].into();
    let mut d2 = begin(&["parasite_infestation"], &[]);
    d2.players[1].deck.clear();
    to_phase(&mut d2, Phase::Standby);
    next_turn(&mut d2, Phase::Main1);
    assert_eq!(monsters(&d2, 1), [PARASITE]);
    assert_eq!(d2.players[1].lp, 7000);
}

// ---------------------------------------------- The first Standby Phase

#[test]
fn twin_eyes_only_acts_in_its_players_first_standby_phase() {
    let mut d = with_deck(&["twin_eyes"], &[BEWD]);
    to_phase(&mut d, Phase::Main1);
    assert_eq!(monsters(&d, 0), [BEWD]);
    assert_eq!(d.players[0].monsters.iter().flatten().next().unwrap().position, ATT);
    // Nothing for it then: it doesn't come later.
    let mut d = with_deck(&["twin_eyes"], &[]);
    to_phase(&mut d, Phase::Main1);
    put_in_deck(&mut d, 0, &[BEWD]);
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main1);
    assert!(monsters(&d, 0).is_empty());
    // The player who goes second: turn 2.
    let mut d = begin(&[], &["twin_eyes"]);
    put_in_deck(&mut d, 1, &[BEWD]);
    to_phase(&mut d, Phase::Main1);
    assert!(monsters(&d, 1).is_empty());
    next_turn(&mut d, Phase::Main1);
    assert_eq!(monsters(&d, 1), [BEWD]);
}

#[test]
fn dark_lotus_summons_any_monster_if_its_player_wants_to() {
    // Gate Guardian, whatever its conditions.
    let mut d = with_deck(&["dark_lotus"], &[GATE_GUARDIAN]);
    to_trigger(&mut d, Phase::Standby);
    use_it(&mut d);
    pick(&mut d, GATE_GUARDIAN);
    run(&mut d);
    assert_eq!(monsters(&d, 0), [GATE_GUARDIAN]);
    let mut d = with_deck(&["dark_lotus"], &[GATE_GUARDIAN]);
    to_trigger(&mut d, Phase::Standby);
    assert!(d.legal_actions().contains(&Action::Pass), "it may be declined");
    d.apply(Action::Pass).unwrap();
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main1);
    assert!(monsters(&d, 0).is_empty());
}

#[test]
fn mulligans_offer_exchanges_the_chosen_cards_and_closes_the_deck() {
    let mut d = with_deck(&["mulligans_offer", "metal_coating"], &[METALMORPH]);
    d.players[0].hand = vec![CELTIC, BEWD, REINFORCEMENT, SUMMONED_SKULL].into();
    let size = d.players[0].deck.len();
    to_trigger(&mut d, Phase::Standby);
    use_it(&mut d);
    pick(&mut d, BEWD);
    pick(&mut d, SUMMONED_SKULL);
    d.apply(Action::Pass).unwrap();
    assert_eq!((d.players[0].hand.len(), d.players[0].deck.len()), (4, size));
    assert!(hand(&d, 0).contains(&CELTIC) && hand(&d, 0).contains(&REINFORCEMENT));
    to_phase(&mut d, Phase::Main1);
    assert_eq!(in_deck(&d, 0, METALMORPH) + count(&d, 0, METALMORPH), 1);
    assert_eq!(d.players[0].hand.len(), 4, "Metal Coating adds nothing");
    // A search adds nothing; drawing is fine.
    d.players[0].hand = vec![REINFORCEMENT, POT_OF_GREED].into();
    put_in_deck(&mut d, 0, &[CELTIC]);
    if !options_at(&d, hand_ref(&d, 0, REINFORCEMENT)).is_empty() {
        activate(&mut d, REINFORCEMENT, vec![]);
        run(&mut d);
    }
    assert_eq!((count(&d, 0, CELTIC), in_deck(&d, 0, CELTIC)), (0, 1));
    activate(&mut d, POT_OF_GREED, vec![]);
    run(&mut d);
    assert!(d.players[0].hand.len() >= 2);
}

#[test]
fn my_pride_and_soul() {
    let mut d = with_deck(&["my_pride_and_soul"], &[BEWD, BURST_STREAM]);
    to_phase(&mut d, Phase::Main1);
    assert_eq!((monsters(&d, 0), hand(&d, 0)), (vec![BEWD], vec![BURST_STREAM]));
    assert_eq!(stats(&d, 0, zone_of(&d, 0, BEWD)), (3800, 3300));
    // Destroyed: a LIGHT Dragon from the hand, Deck or Extra Deck.
    let mut d = sigil_duel(&[], &["my_pride_and_soul"]);
    place(&mut d, 1, 0, BEWD, ATT);
    put_in_deck(&mut d, 1, &[BEWD, TYRANT_DRAGON]);
    d.players[0].hand = vec![FISSURE].into();
    activate(&mut d, FISSURE, vec![]);
    to_trigger(&mut d, Phase::Main1);
    use_it(&mut d);
    assert_eq!(picks(&d).len(), 1, "not Tyrant Dragon (FIRE)");
    pick(&mut d, BEWD);
    run(&mut d);
    assert_eq!(monsters(&d, 1), [BEWD]);
    // No Trap Cards in its player's Battle Phase.
    for (id, theirs) in [(vec!["my_pride_and_soul"], true), (vec![], false)] {
        const MIRROR_FORCE: CardId = 44095762;
        let mut d = sigil_duel(&id, &[]);
        place(&mut d, 0, 0, CELTIC, ATT);
        set_trap(&mut d, 1, 0, MIRROR_FORCE);
        to_phase(&mut d, Phase::Battle);
        d.apply(Action::Attack { attacker: 0, target: AttackTarget::Direct }).unwrap();
        assert_eq!(options_at(&d, CardRef::spell_trap(1, 0)).is_empty(), theirs);
    }
}

#[test]
fn overwhelming_power() {
    let mut d = with_deck(&["overwhelming_power"], &[BEWD, SUMMONED_SKULL]);
    to_phase(&mut d, Phase::Main1);
    assert_eq!(monsters(&d, 0), [BEWD]);
    // Targeted: negated, and 500 more ATK.
    let mut d = sigil_duel(&[], &["overwhelming_power"]);
    place(&mut d, 1, 0, BEWD, ATT);
    d.players[0].hand = vec![TRIBUTE_TO_THE_DOOMED, SILVER_FANG].into();
    activate(&mut d, TRIBUTE_TO_THE_DOOMED, vec![CardRef::monster(1, 0)]);
    run(&mut d);
    assert_eq!((monster(&d, 1, 0), atk(&d, 1, 0)), (Some(BEWD), 3500));
    assert!(in_grave(&d, 0, TRIBUTE_TO_THE_DOOMED));
    // A battle won: the original ATK as damage, then 500 more.
    let mut d = sigil_duel(&["overwhelming_power"], &[]);
    place(&mut d, 0, 0, BEWD, ATT);
    place(&mut d, 1, 0, CELTIC, ATT);
    to_phase(&mut d, Phase::Battle);
    attack_monster(&mut d, 0, 0);
    run(&mut d);
    assert_eq!(d.players[1].lp, 8000 - 1600 - 1400);
    assert_eq!(atk(&d, 0, 0), 3500);
}

#[test]
fn gadget_gadget_summons_two_with_different_names() {
    for (deck, want) in [(vec![GREEN_GADGET, GREEN_GADGET, YELLOW_GADGET, YELLOW_GADGET, STRONGHOLD], 3), (vec![GREEN_GADGET, GREEN_GADGET, STRONGHOLD], 2)] {
        let mut d = sigil_duel(&["gadget_gadget"], &[]);
        d.players[0].hand = vec![RED_GADGET].into();
        put_in_deck(&mut d, 0, &deck);
        d.apply(Action::NormalSummon { hand_idx: 0, tributes: vec![] }).unwrap();
        run(&mut d);
        assert_eq!(monsters(&d, 0).len(), want, "{:?}", monsters(&d, 0));
        assert_eq!(count(&d, 0, STRONGHOLD), 1);
    }
}

#[test]
fn a_boards_cards_cant_be_targeted() {
    for id in ["sealed_fate", "final_message"] {
        let mut d = sigil_duel(&[], &[id]);
        up(&mut d, 1, 0, DESTINY_BOARD);
        up(&mut d, 1, 1, INFINITE_CARDS);
        d.players[0].hand = vec![MST].into();
        assert_eq!(options_at(&d, hand_ref(&d, 0, MST)), [vec![CardRef::spell_trap(1, 1)]], "{id}");
    }
}

// ------------------------------------------ Sphinxes, Ninjas, full fields

const ANDRO_SPHINX: CardId = 15013468;
const GUARDIAN_SPHINX: CardId = 40659562; // L5
const CRIOSPHINX: CardId = 18654201; // L6
const EXXOD: CardId = 55737443;
const STRIKE_NINJA: CardId = 41006930;
const LADY_NINJA_YAE: CardId = 82005435;
const ARMED_NINJA: CardId = 9076207;
const TRANSFORMATION: CardId = 70861343;
const DARK_HOLE: CardId = 53129443;

fn field_spell(d: &mut Duel, id: CardId) {
    d.players[0].hand = vec![id].into();
}

#[test]
fn pyramid_of_light_is_placed_and_chimera_sphinxs_cant_be_destroyed() {
    for (id, stays) in [("pyramid_of_lightning", false), ("chimera_sphinx", true)] {
        let mut d = with_deck(&[id], &[PYRAMID_OF_LIGHT]);
        to_phase(&mut d, Phase::Main1);
        assert_eq!(spells(&d, 0), [PYRAMID_OF_LIGHT], "{id}");
        let zone = d.players[0].spell_traps.iter().position(|s| s.is_some()).unwrap();
        field_spell(&mut d, MST);
        activate(&mut d, MST, vec![CardRef::spell_trap(0, zone)]);
        run(&mut d);
        assert_eq!(spells(&d, 0).contains(&PYRAMID_OF_LIGHT), stays, "{id}");
        // Only from the Deck.
        let mut d = with_deck(&[id], &[]);
        to_phase(&mut d, Phase::Main1);
        assert!(spells(&d, 0).is_empty());
    }
}

#[test]
fn sphinxes_in_the_hand_are_level_4() {
    let free = |d: &Duel| d.legal_actions().iter().filter(|a| matches!(a, Action::NormalSummon { tributes, .. } if tributes.is_empty())).count();
    for (id, andro, want) in [("chimera_sphinx", false, 4), ("shadow_of_anubis", false, 6), ("shadow_of_anubis", true, 4)] {
        let mut d = sigil_duel(&[id], &[]);
        d.players[0].hand = vec![CRIOSPHINX, SUMMONED_SKULL].into();
        if andro {
            place(&mut d, 0, 4, ANDRO_SPHINX, ATT);
        }
        place(&mut d, 0, 0, CRIOSPHINX, ATT);
        assert_eq!(d.level_of(CardRef::hand(0, 0)), want, "{id}");
        assert_eq!((d.level_of(CardRef::hand(0, 1)), d.level_of(CardRef::monster(0, 0))), (6, 6));
        assert_eq!(free(&d), usize::from(want == 4), "{id}: with no Tribute");
    }
    let mut d = sigil_duel(&[], &["chimera_sphinx"]);
    d.players[0].hand = vec![CRIOSPHINX].into();
    assert_eq!(d.level_of(CardRef::hand(0, 0)), 6, "the opponent's sigil");
}

#[test]
fn a_sphinx_brings_another_one_or_its_card() {
    let mut d = sigil_duel(&["chimera_sphinx"], &[]);
    d.players[0].hand = vec![GUARDIAN_SPHINX].into();
    put_in_deck(&mut d, 0, &[ANDRO_SPHINX, EXXOD, CELTIC, PYRAMID_OF_LIGHT]);
    d.apply(Action::NormalSummon { hand_idx: 0, tributes: vec![] }).unwrap();
    to_trigger(&mut d, Phase::Main1);
    use_it(&mut d);
    assert_eq!(picks(&d).len(), 2);
    pick(&mut d, EXXOD);
    run(&mut d);
    let mut have = monsters(&d, 0);
    have.sort();
    assert_eq!(have, [GUARDIAN_SPHINX, EXXOD], "whatever its conditions");

    let mut d = sigil_duel(&["bond_of_egypt"], &[]);
    d.players[0].hand = vec![GUARDIAN_SPHINX].into();
    place(&mut d, 0, 0, CELTIC, ATT);
    put_in_deck(&mut d, 0, &[ANDRO_SPHINX, EXXOD, CELTIC, PYRAMID_OF_LIGHT]);
    d.apply(Action::NormalSummon { hand_idx: 0, tributes: vec![0] }).unwrap();
    to_trigger(&mut d, Phase::Main1);
    use_it(&mut d);
    assert_eq!(picks(&d).len(), 3);
    pick(&mut d, PYRAMID_OF_LIGHT);
    assert_eq!(hand(&d, 0), [PYRAMID_OF_LIGHT]);
}

#[test]
fn grandmasters_scroll_answers_ninjas_destroyed_together_once() {
    // The two names destroyed are both left out.
    let mut d = sigil_duel(&["grandmasters_scroll"], &[]);
    place(&mut d, 0, 0, STRIKE_NINJA, ATT);
    place(&mut d, 0, 1, LADY_NINJA_YAE, ATT);
    assert_eq!(stats(&d, 0, 0).0, 2200);
    d.players[0].hand = vec![DARK_HOLE, STRIKE_NINJA, LADY_NINJA_YAE, ARMED_NINJA, ARMED_NINJA].into();
    activate(&mut d, DARK_HOLE, vec![]);
    to_trigger(&mut d, Phase::Main1);
    use_it(&mut d);
    assert!(picks(&d).iter().all(|&r| d.card_at(r) == Some(ARMED_NINJA)) && picks(&d).len() == 2);
    pick(&mut d, ARMED_NINJA);
    run(&mut d);
    assert_eq!(monsters(&d, 0), [ARMED_NINJA], "one Summon");
    assert_eq!(d.players[0].monsters.iter().flatten().next().unwrap().position, Position::FaceDownDefense);
    // Only those names: nothing.
    let mut d = sigil_duel(&["grandmasters_scroll"], &[]);
    place(&mut d, 0, 0, STRIKE_NINJA, ATT);
    place(&mut d, 0, 1, LADY_NINJA_YAE, ATT);
    d.players[0].hand = vec![DARK_HOLE, STRIKE_NINJA].into();
    activate(&mut d, DARK_HOLE, vec![]);
    run(&mut d);
    assert!(monsters(&d, 0).is_empty());
    // Not by battle.
    let mut d = sigil_duel(&["grandmasters_scroll"], &[]);
    place(&mut d, 0, 0, STRIKE_NINJA, ATT);
    place(&mut d, 1, 0, BEWD, ATT);
    d.players[0].hand = vec![ARMED_NINJA].into();
    to_phase(&mut d, Phase::Battle);
    attack_monster(&mut d, 0, 0);
    run(&mut d);
    assert!(monsters(&d, 0).is_empty());
    // Its Trap Card.
    let mut d = with_deck(&["grandmasters_scroll", "grandmasters_scroll"], &[TRANSFORMATION, TRANSFORMATION]);
    next_turn(&mut d, Phase::Main1);
    assert_eq!(count(&d, 0, TRANSFORMATION), 1);
}

#[test]
fn a_destroyed_monsters_zone_is_free_for_the_one_that_answers() {
    // The field was full.
    for (id, dead, next) in [("my_pride_and_soul", BEWD, BEWD), ("grandmasters_scroll", STRIKE_NINJA, ARMED_NINJA)] {
        let mut d = sigil_duel(&[], &[id]);
        for z in 1..5 {
            place(&mut d, 1, z, SUMMONED_SKULL, ATT);
        }
        place(&mut d, 1, 0, dead, ATT);
        d.players[1].hand = vec![next].into();
        d.players[0].hand = vec![TRIBUTE_TO_THE_DOOMED, SILVER_FANG].into();
        activate(&mut d, TRIBUTE_TO_THE_DOOMED, vec![CardRef::monster(1, 0)]);
        run(&mut d);
        assert_eq!(monster(&d, 1, 0), Some(next), "{id}");
    }
}
