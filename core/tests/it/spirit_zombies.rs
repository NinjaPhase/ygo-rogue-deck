//! The Zombie groups and their sigils (`docs/spirit/sigils/14_zombies.md`).

use super::*;
use duel_core::action::GRAVE_TRIBUTE;

const SERVANT: CardId = 32274490; // Skull Servant, zombie L1 300/200
const CLOWN: CardId = 92667214; // Clown Zombie, zombie L2 1350/0
const KYONSHEE: CardId = 24530661; // Master Kyonshee, zombie L4 1750/1000
const RYU: CardId = 57281778; // Ryu Kokki, zombie L6 2400/2000
const DESPAIR: CardId = 71200730; // Despair from the Dark, zombie L8 2800/3000
const DUST: CardId = 89111398; // Dark Dust Spirit, zombie L6: a Spirit monster
const DARK_CORE: CardId = 70231910;
const CROSSOUT: CardId = 71044499;
const EVACUATION: CardId = 94192409; // Compulsory Evacuation Device
const TORRENTIAL: CardId = 53582587;
const BOOK_OF_MOON: CardId = 14087893;
const SOUL_RELEASE: CardId = 5758500;
const DD_LADY: CardId = 7572887; // D.D. Warrior Lady L4 1500/1600
const LIGHT_BANISHER: CardId = 61528025; // Banisher of the Light

const LORD: CardId = 53839837; // Vampire Lord
const PUMPKING: CardId = 29155212;
const CASTLE: CardId = 62121; // Castle of Dark Illusions
const DANDYLION: CardId = 15341821;
const POISON: CardId = 40320754; // Lord Poison

fn mon(p: usize, z: usize) -> CardRef {
    CardRef::monster(p, z)
}

fn st(p: usize, z: usize) -> CardRef {
    CardRef::spell_trap(p, z)
}

/// Everything resolves, each question answered yes; Unmarked Grave's is
/// answered `save`. How often it asked.
fn deciding(d: &mut Duel, save: bool) -> usize {
    let mut n = 0;
    loop {
        let a = match d.prompt().kind {
            PromptKind::Pick { .. } => {
                let asks = d.pick_prompt().is_some_and(|(p, _)| p.contains("would be banished"));
                n += usize::from(asks);
                let first = d.legal_actions().into_iter().find(|a| matches!(a, Action::Pick { .. }));
                if asks && !save { Action::Pass } else { first.unwrap_or(Action::Pass) }
            }
            PromptKind::Window { .. } => Action::Pass,
            PromptKind::Ask { .. } => Action::Answer { yes: true },
            PromptKind::ChoosePosition { .. } => Action::ChoosePosition { defense: false },
            PromptKind::ChooseTargets { source } => Action::Activate { source, targets: options_at(d, source).into_iter().next().unwrap_or_default() },
            _ => return n,
        };
        d.apply(a).unwrap();
    }
}

/// Player 0 with `ids`, Graverise first, and `id` raised by it.
fn raised(ids: &[&str], hand: &[CardId], id: CardId) -> (Duel, usize) {
    let mut d = spirit(ids, hand);
    d.players[0].graveyard = vec![id].into();
    use_sigil(&mut d, 0);
    run(&mut d);
    let z = zone_of(&d, 0, id);
    (d, z)
}

fn banished(d: &Duel, p: usize) -> Vec<CardId> {
    d.players[p].banished.to_vec()
}

fn grave(d: &Duel, p: usize) -> Vec<CardId> {
    d.players[p].graveyard.to_vec()
}

fn turn_to(d: &mut Duel, player: usize) {
    while d.turn_player != player || d.phase != Phase::Main1 {
        let a = d.legal_actions().into_iter().find(|a| matches!(a, Action::Pass | Action::NextPhase | Action::EndTurn | Action::Answer { yes: false })).unwrap_or_else(|| d.legal_actions().remove(0));
        d.apply(a).unwrap();
    }
}

// --------------------------------------------------------------- Graverise

#[test]
fn graverise_reaches_higher_levels_with_each_rank() {
    for (rank, want) in [("graverise:1", vec![SERVANT, SKILLED]), ("graverise:2", vec![SERVANT, SKILLED, RYU]), ("graverise:3", vec![SERVANT, SKILLED, RYU, DESPAIR])] {
        let mut d = spirit(&[rank], &[]);
        d.players[0].graveyard = vec![SERVANT, FANG, SKILLED, DUST, RYU, POT, DESPAIR].into();
        d.players[1].graveyard = vec![SERVANT].into();
        use_sigil(&mut d, 0);
        run_to_pick(&mut d);
        assert_eq!(picks(&d), want, "{rank}: no Beast, no Spirit monster");
        run(&mut d);
        assert_eq!(monsters(&d, 0).len(), 1);
        assert!(!usable(&d, 0), "once per turn");
    }
    let mut d = spirit(&["graverise:1"], &[]);
    d.players[0].graveyard = vec![RYU, FANG].into();
    assert!(!usable(&d, 0));
    d.players[0].graveyard = vec![SERVANT].into();
    assert!(usable(&d, 0));
    for z in 0..5 {
        place(&mut d, 0, z, FANG, ATT);
    }
    assert!(!usable(&d, 0), "no free zone");
}

#[test]
fn a_raised_monster_is_banished_when_it_leaves() {
    let (mut d, _) = raised(&["graverise:1"], &[DARK_HOLE], SERVANT);
    place(&mut d, 0, 0, CLOWN, ATT);
    cast(&mut d, DARK_HOLE);
    assert_eq!(banished(&d, 0), [SERVANT]);
    assert!(in_grave(&d, 0, CLOWN));
    // Back to the hand too.
    let (mut d, z) = raised(&["graverise:1"], &[], SERVANT);
    set_trap(&mut d, 0, 0, EVACUATION);
    d.apply(Action::Activate { source: st(0, 0), targets: vec![mon(0, z)] }).unwrap();
    run(&mut d);
    assert_eq!((banished(&d, 0), d.players[0].hand.len()), (vec![SERVANT], 0));
    // Not once it was turned face-down.
    let (mut d, z) = raised(&["graverise:1"], &[BOOK_OF_MOON, DARK_HOLE], SERVANT);
    activate(&mut d, BOOK_OF_MOON, vec![mon(0, z)]);
    run(&mut d);
    cast(&mut d, DARK_HOLE);
    assert!(banished(&d, 0).is_empty() && in_grave(&d, 0, SERVANT));
}

#[test]
fn grave_soil_strengthens_what_came_from_the_gy() {
    let (mut d, z) = raised(&["graverise:1", "grave_soil"], &[], CLOWN);
    place(&mut d, 0, 0, FANG, ATT);
    assert_eq!((stats(&d, 0, z), atk(&d, 0, 0)), ((1550, 0), 1200));
}

// ----------------------------------------------------------- Unmarked Grave

#[test]
fn unmarked_grave_saves_a_raised_monster_however_it_leaves() {
    for save in [true, false] {
        let gone = |d: &Duel| {
            assert_eq!((in_grave(d, 0, SERVANT), banished(d, 0) == [SERVANT]), (save, !save));
            assert!(!d.players[0].hand.contains(&SERVANT));
        };
        // Destroyed.
        let (mut d, _) = raised(&["graverise:1", "unmarked_grave"], &[DARK_HOLE], SERVANT);
        activate(&mut d, DARK_HOLE, vec![]);
        assert_eq!(deciding(&mut d, save), 1);
        gone(&d);
        // Returned to the hand.
        let (mut d, z) = raised(&["graverise:1", "unmarked_grave"], &[], SERVANT);
        set_trap(&mut d, 0, 0, EVACUATION);
        d.apply(Action::Activate { source: st(0, 0), targets: vec![mon(0, z)] }).unwrap();
        assert_eq!(deciding(&mut d, save), 1);
        gone(&d);
        // Tributed: asked, and then the Summon goes on.
        let (mut d, z) = raised(&["graverise:1", "unmarked_grave"], &[SKULL], SERVANT);
        d.apply(Action::NormalSummon { hand_idx: 0, tributes: vec![z] }).unwrap();
        assert_eq!(deciding(&mut d, save), 1);
        gone(&d);
        assert_eq!(monsters(&d, 0), [SKULL]);
        // Destroyed by battle.
        let (mut d, z) = raised(&["graverise:1", "unmarked_grave"], &[], SERVANT);
        place(&mut d, 1, 0, BLUE_EYES, ATT);
        to_battle(&mut d);
        d.apply(Action::Attack { attacker: z, target: AttackTarget::Monster(0) }).unwrap();
        assert_eq!(deciding(&mut d, save), 1);
        gone(&d);
        assert_eq!(d.players[0].lp, 8000 - 2700);
    }
}

#[test]
fn unmarked_grave_answers_a_card_that_banishes() {
    for save in [true, false] {
        let mut d = spirit(&["unmarked_grave"], &[DARK_CORE, POT, DARK_CORE, POT]);
        place(&mut d, 0, 0, CELTIC, ATT);
        place(&mut d, 0, 1, CLOWN, ATT);
        activate(&mut d, DARK_CORE, vec![mon(0, 0)]);
        assert_eq!(deciding(&mut d, save), 1);
        assert_eq!((in_grave(&d, 0, CELTIC), banished(&d, 0).contains(&CELTIC)), (save, !save));
        // Declined, it isn't used up.
        activate(&mut d, DARK_CORE, vec![mon(0, 1)]);
        assert_eq!(deciding(&mut d, true), usize::from(!save), "once per turn");
        assert_eq!(banished(&d, 0).contains(&CLOWN), save);
        // Destroyed and banished.
        let mut d = spirit(&["unmarked_grave"], &[CROSSOUT]);
        place(&mut d, 0, 0, CELTIC, SET);
        activate(&mut d, CROSSOUT, vec![mon(0, 0)]);
        assert_eq!(deciding(&mut d, save), 1);
        assert_eq!((in_grave(&d, 0, CELTIC), banished(&d, 0).contains(&CELTIC)), (save, !save));
        // After a battle, by the opponent's monster.
        let mut d = spirit(&["unmarked_grave"], &[]);
        place(&mut d, 0, 0, SKILLED, ATT);
        place(&mut d, 1, 0, DD_LADY, ATT);
        to_battle(&mut d);
        d.apply(Action::Attack { attacker: 0, target: AttackTarget::Monster(0) }).unwrap();
        assert_eq!(deciding(&mut d, save), 1);
        assert_eq!((in_grave(&d, 0, SKILLED), banished(&d, 0).contains(&SKILLED)), (save, !save));
        assert_eq!(banished(&d, 1), [DD_LADY]);
    }
    // The opponent's monster isn't yours.
    let mut d = spirit(&["unmarked_grave"], &[DARK_CORE, POT]);
    place(&mut d, 1, 0, CELTIC, ATT);
    activate(&mut d, DARK_CORE, vec![mon(1, 0)]);
    assert_eq!(deciding(&mut d, true), 0);
    assert_eq!(banished(&d, 1), [CELTIC]);
}

#[test]
fn unmarked_grave_saves_one_of_two() {
    let mut d = spirit(&["unmarked_grave"], &[DARK_HOLE]);
    for (z, id) in [(0, SERVANT), (1, CLOWN)] {
        place(&mut d, 0, z, id, ATT);
        d.players[0].monsters[z].as_mut().unwrap().banish_leaving = true;
    }
    activate(&mut d, DARK_HOLE, vec![]);
    while !matches!(d.prompt().kind, PromptKind::Pick { .. }) {
        d.apply(Action::Pass).unwrap();
    }
    assert_eq!(picks(&d), [SERVANT, CLOWN]);
    d.apply(Action::Pick { card: mon(0, 1) }).unwrap();
    assert_eq!(deciding(&mut d, true), 0);
    assert_eq!(banished(&d, 0), [SERVANT]);
    assert!(in_grave(&d, 0, CLOWN));
}

#[test]
fn unmarked_grave_doesnt_ask_when_nothing_is_banished_or_everything_is() {
    let mut d = spirit(&["unmarked_grave"], &[DARK_HOLE]);
    place(&mut d, 0, 0, SERVANT, ATT);
    activate(&mut d, DARK_HOLE, vec![]);
    assert_eq!(deciding(&mut d, true), 0);
    assert!(in_grave(&d, 0, SERVANT));
    // Banisher of the Light: the GY isn't to be had.
    let (mut d, z) = raised(&["graverise:1", "unmarked_grave"], &[], SERVANT);
    place(&mut d, 1, 0, LIGHT_BANISHER, ATT);
    set_trap(&mut d, 0, 0, EVACUATION);
    d.apply(Action::Activate { source: st(0, 0), targets: vec![mon(0, z)] }).unwrap();
    assert_eq!(deciding(&mut d, true), 0);
    assert!(banished(&d, 0).contains(&SERVANT));
}

// ------------------------------------------------------------------- Shovel

/// Shovel, used with what its player picks from `pay`: what was sent.
fn dig(d: &mut Duel, i: usize, pay: &[CardRef]) -> Vec<CardId> {
    let had = d.players[0].deck.to_vec();
    assert!(options_at(d, sigil(i)).contains(&pay.to_vec()), "{pay:?} of {:?}", options_at(d, sigil(i)));
    d.apply(Action::Activate { source: sigil(i), targets: pay.to_vec() }).unwrap();
    run(d);
    let left = d.players[0].deck.to_vec();
    had.into_iter().filter(|c| !left.contains(c)).collect()
}

#[test]
fn shovel_digs_deeper_for_each_card() {
    let field = |deck: &[CardId]| {
        let mut d = spirit(&["shovel"], &[POT, POT]);
        place(&mut d, 0, 0, CELTIC, SET);
        deck_has(&mut d, deck);
        d
    };
    let (hand, set) = (CardRef::hand(0, 0), mon(0, 0));
    let all = [KYONSHEE, RYU, DESPAIR];
    let mut d = field(&all);
    assert_eq!(dig(&mut d, 0, &[]), [KYONSHEE]);
    assert!(!usable(&d, 0), "once per turn");
    let mut d = field(&[RYU, DESPAIR]);
    assert!(!options_at(&d, sigil(0)).contains(&vec![]), "nothing for no cards");
    assert_eq!(dig(&mut d, 0, &[hand]), [RYU]);
    assert_eq!((grave(&d, 0).contains(&POT), d.players[0].hand.len()), (true, 1));
    let mut d = field(&all);
    assert_eq!(dig(&mut d, 0, &[hand, set]), [DESPAIR]);
    assert_eq!(banished(&d, 0), [CELTIC], "a Set one too");
    // Only what leaves a Zombie to send.
    let d = field(&[DESPAIR]);
    assert!(options_at(&d, sigil(0)).iter().all(|t| t.len() == 2) && usable(&d, 0));
    let d = field(&[KYONSHEE]);
    assert!(options_at(&d, sigil(0)).iter().all(|t| t.len() < 2) && usable(&d, 0));
    assert!(!usable(&field(&[]), 0));
}

#[test]
fn shovels_payment_is_banished_as_written() {
    let (mut d, z) = raised(&["graverise:1", "shovel", "unmarked_grave"], &[], SERVANT);
    deck_has(&mut d, &[RYU]);
    assert_eq!(dig(&mut d, 1, &[mon(0, z)]), [RYU]);
    assert_eq!(banished(&d, 0), [SERVANT]);
}

// --------------------------------------------------------- Will-o'-the-Wisp

#[test]
fn will_o_the_wisp_guards_what_rises() {
    let ready = |trap: CardId, hand: &[CardId]| {
        let mut d = spirit(&["graverise:1", "will_o_the_wisp"], hand);
        d.players[0].graveyard = vec![SERVANT].into();
        set_trap(&mut d, 1, 0, trap);
        d
    };
    // Chained to the effect that raises.
    let mut d = ready(JAR, &[]);
    use_sigil(&mut d, 0);
    assert!(respond(&mut d, st(1, 0), |_| true));
    run(&mut d);
    assert!(d.players[1].hand.is_empty() && in_grave(&d, 1, JAR), "negated and destroyed");
    assert_eq!(monsters(&d, 0), [SERVANT]);
    // In response to the Summon.
    let mut d = ready(TORRENTIAL, &[]);
    use_sigil(&mut d, 0);
    run_to_pick(&mut d);
    d.apply(Action::Pick { card: CardRef::grave(0, 0) }).unwrap();
    if matches!(d.prompt().kind, PromptKind::ChoosePosition { .. }) {
        d.apply(Action::ChoosePosition { defense: false }).unwrap();
    }
    assert!(respond(&mut d, st(1, 0), |_| true));
    run(&mut d);
    assert_eq!(monsters(&d, 0), [SERVANT]);
    assert!(in_grave(&d, 1, TORRENTIAL));
    // Nothing to do with a Summon from the GY.
    let mut d = ready(JAR, &[POT]);
    activate(&mut d, POT, vec![]);
    assert!(respond(&mut d, st(1, 0), |_| true));
    run(&mut d);
    assert_eq!(d.players[1].hand.len(), 1);
    // A Summon from the hand.
    let mut d = ready(TORRENTIAL, &[CELTIC]);
    summon(&mut d, CELTIC);
    assert!(respond(&mut d, st(1, 0), |_| true));
    run(&mut d);
    assert!(monsters(&d, 0).is_empty());
}

// ------------------------------------------------------------ the other sigils

#[test]
fn robbers_sack_takes_one_from_their_gy_once_per_duel() {
    let mut d = spirit(&["robbers_sack", "jack_o_lantern"], &[]);
    d.players[0].graveyard = vec![DM].into();
    assert!(!usable(&d, 0));
    d.players[1].graveyard = vec![FANG, POT].into();
    use_sigil(&mut d, 0);
    run(&mut d);
    let z = zone_of(&d, 0, FANG);
    assert_eq!(stats(&d, 0, z), (1400, 1000), "a Zombie now");
    d.players[1].graveyard = vec![FANG].into();
    d.turn += 2;
    assert!(!usable(&d, 0));
}

#[test]
fn bite_mark_mills_for_focus_monsters() {
    for (id, sent) in [(SKILLED, 1), (KYONSHEE, 0)] {
        let mut d = spirit(&["bite_mark"], &[]);
        place(&mut d, 0, 0, id, ATT);
        to_battle(&mut d);
        attack(&mut d, 0, AttackTarget::Direct);
        assert_eq!(grave(&d, 1).len(), sent);
    }
}

#[test]
fn quarantine_sign_counts_your_gy_up_to_800() {
    let mut d = spirit(&["quarantine_sign"], &[]);
    for (z, id) in [(0, CLOWN), (1, SKILLED), (2, FANG)] {
        place(&mut d, 0, z, id, ATT);
    }
    for (n, up) in [(3, 300), (8, 800), (9, 800)] {
        let mut g = vec![FANG; n];
        g.push(POT);
        d.players[0].graveyard = g.into();
        assert_eq!([0, 1, 2].map(|z| atk(&d, 0, z)), [1350 + up, 1900 + up, 1200]);
    }
}

#[test]
fn coffin_nail_sends_two_as_the_duel_starts() {
    for (deck, want) in [(vec![SERVANT, CLOWN, KYONSHEE], 2), (vec![SERVANT], 1), (vec![], 0)] {
        let mut d = new_duel(&["coffin_nail"], &deck);
        to_phase(&mut d, Phase::Main1);
        assert_eq!(grave(&d, 0).len(), want);
        assert!(!grave(&d, 0).contains(&FANG) && grave(&d, 1).is_empty());
    }
}

#[test]
fn funeral_procession_sends_another_name() {
    let mut d = spirit(&["funeral_procession"], &[DARK_HOLE, DARK_HOLE]);
    place(&mut d, 0, 0, SERVANT, ATT);
    deck_has(&mut d, &[SERVANT, CLOWN, KYONSHEE]);
    activate(&mut d, DARK_HOLE, vec![]);
    run_to_pick(&mut d);
    let mut found = picks(&d);
    found.sort_unstable();
    assert_eq!(found, [KYONSHEE, CLOWN]);
    run(&mut d);
    let n = grave(&d, 0).len();
    assert_eq!(n, 3);
    place(&mut d, 0, 0, SERVANT, ATT);
    cast(&mut d, DARK_HOLE);
    assert_eq!(grave(&d, 0).len(), n + 2, "once per turn");
    let mut d = spirit(&["funeral_procession"], &[DARK_HOLE]);
    place(&mut d, 0, 0, FANG, ATT);
    deck_has(&mut d, &[CLOWN]);
    cast(&mut d, DARK_HOLE);
    assert_eq!(grave(&d, 0).len(), 2);
}

#[test]
fn bandage_roll_adds_a_zombie_for_one_flipped() {
    for (id, want) in [(SERVANT, vec![CLOWN]), (FANG, vec![])] {
        let mut d = spirit(&["bandage_roll"], &[]);
        place(&mut d, 0, 0, id, SET);
        d.players[0].graveyard = vec![FANG, CLOWN].into();
        flip_summon(&mut d, 0);
        run(&mut d);
        assert_eq!(d.players[0].hand.to_vec(), want);
    }
}

#[test]
fn jack_o_lantern_is_for_zombies() {
    let mut d = spirit(&["jack_o_lantern"], &[]);
    place(&mut d, 0, 0, CLOWN, ATT);
    place(&mut d, 0, 1, SKILLED, ATT);
    place(&mut d, 1, 0, CLOWN, ATT);
    assert_eq!((stats(&d, 0, 0), atk(&d, 0, 1), atk(&d, 1, 0)), ((1550, 200), 1900, 1350));
}

#[test]
fn spirit_board_and_cold_spot_answer_what_is_banished_from_your_gy() {
    let mut d = spirit(&["spirit_board", "cold_spot"], &[SOUL_RELEASE, SOUL_RELEASE]);
    place(&mut d, 1, 0, DM, ATT);
    d.players[0].graveyard = vec![SERVANT, CLOWN, FANG, POT].into();
    d.players[1].graveyard = vec![FANG].into();
    activate(&mut d, SOUL_RELEASE, vec![CardRef::grave(0, 3), CardRef::grave(1, 0)]);
    run(&mut d);
    assert_eq!((d.players[0].hand.len(), atk(&d, 1, 0)), (1, 2500), "a Spell; their monster");
    activate(&mut d, SOUL_RELEASE, vec![CardRef::grave(0, 0), CardRef::grave(0, 1)]);
    run(&mut d);
    assert_eq!((d.players[0].hand.len(), atk(&d, 1, 0)), (1, 2100), "1 card; 200 for each");
    next_turn(&mut d, Phase::Main1);
    assert_eq!(atk(&d, 1, 0), 2500);
}

// -------------------------------------------------------------- Family Plot

#[test]
fn family_plot_takes_tributes_from_the_gy() {
    let g = |i: usize| GRAVE_TRIBUTE + i;
    let mut d = spirit(&["family_plot"], &[RYU, DESPAIR, SKULL, DM]);
    d.players[0].graveyard = vec![SERVANT, POT, CLOWN].into();
    assert_eq!(tributes_for(&d, RYU), [[g(0)], [g(2)]]);
    assert_eq!(tributes_for(&d, DESPAIR), [[g(0), g(2)]]);
    assert_eq!(tributes_for(&d, DM), [[g(0), g(2)]], "a focus monster");
    assert!(tributes_for(&d, SKULL).is_empty());
    place(&mut d, 0, 1, FANG, ATT);
    assert_eq!(tributes_for(&d, DESPAIR), [[1, g(0)], [1, g(2)], [g(0), g(2)]], "one of each");
    // Not for a Set.
    assert!(d.legal_actions().iter().all(|a| !matches!(a, Action::SetMonster { tributes, .. } if tributes.iter().any(|&z| z >= GRAVE_TRIBUTE))));
    // Both, the later one first.
    let hand_idx = hand_ref(&d, 0, DESPAIR).idx;
    d.apply(Action::NormalSummon { hand_idx, tributes: vec![g(2), g(0)] }).unwrap();
    run(&mut d);
    assert_eq!((banished(&d, 0), grave(&d, 0)), (vec![CLOWN, SERVANT], vec![POT]));
    assert!(monsters(&d, 0).contains(&DESPAIR) && monsters(&d, 0).contains(&FANG));
    // With no free zone, one of them must be on the field.
    let mut d = spirit(&["family_plot"], &[DESPAIR]);
    d.players[0].graveyard = vec![SERVANT, CLOWN].into();
    for z in 0..5 {
        place(&mut d, 0, z, FANG, ATT);
    }
    assert!(tributes_for(&d, DESPAIR).iter().all(|t| t.iter().any(|&z| z < 5)));
    let mut d = spirit(&[], &[RYU]);
    d.players[0].graveyard = vec![SERVANT].into();
    assert!(tributes_for(&d, RYU).is_empty());
}

#[test]
fn family_plot_with_spirit_board_and_beanstalk() {
    let mut d = spirit(&["family_plot", "spirit_board", "beanstalk:2"], &[RYU]);
    d.players[0].graveyard = vec![SERVANT].into();
    summon(&mut d, RYU);
    run(&mut d);
    assert_eq!((d.players[0].hand.len(), monsters(&d, 0)), (1, vec![RYU]));
    assert_eq!(atk(&d, 0, zone_of(&d, 0, RYU)), 2400);
}

// ------------------------------------------------------------ Burial Ground

#[test]
fn burial_ground_fills_the_gy_in_your_standby_phase() {
    for (yes, sent) in [(true, 2), (false, 0)] {
        let mut d = spirit(&["burial_ground:1"], &[]);
        // Turn 1's.
        d.players[0].graveyard.clear();
        next_turn(&mut d, Phase::Main1);
        assert!(grave(&d, 0).is_empty(), "not in the opponent's");
        let turn = d.turn;
        while d.turn == turn || d.phase != Phase::Main1 {
            let a = match d.prompt().kind {
                PromptKind::Ask { .. } => Action::Answer { yes },
                PromptKind::ChooseTargets { source } if yes => Action::Activate { source, targets: vec![] },
                _ => d.legal_actions().into_iter().find(|a| matches!(a, Action::Pass | Action::NextPhase | Action::EndTurn)).unwrap(),
            };
            d.apply(a).unwrap();
        }
        assert_eq!(grave(&d, 0).len(), sent);
    }
}

#[test]
fn burial_ground_two_and_three_need_a_full_gy() {
    let with = |rank: &str, n: usize| {
        let mut d = spirit(&[rank], &[DARK_HOLE]);
        d.players[0].graveyard = vec![FANG; n].into();
        for (z, id) in [(0, CLOWN), (1, SKILLED), (2, FANG)] {
            place(&mut d, 0, z, id, ATT);
        }
        d
    };
    for (rank, n, up) in [("burial_ground:1", 9, 0), ("burial_ground:2", 4, 0), ("burial_ground:2", 5, 400)] {
        let d = with(rank, n);
        assert_eq!([0, 1, 2].map(|z| stats(&d, 0, z)), [(1350 + up, up), (1900 + up, 1700 + up), (1200, 800)], "{rank} {n}");
    }
    for (rank, n, left) in [("burial_ground:2", 10, vec![]), ("burial_ground:3", 9, vec![]), ("burial_ground:3", 10, vec![CLOWN, SKILLED])] {
        let mut d = with(rank, n);
        cast(&mut d, DARK_HOLE);
        assert_eq!(monsters(&d, 0), left, "{rank} {n}");
    }
}

// --------------------------------------------------------------- Possession

/// Two monsters attack; everything is answered yes. The damage they did.
fn haunt(rank: &str, ids: [CardId; 2]) -> (Duel, Vec<u32>) {
    let mut d = spirit(&[rank], &[]);
    d.players[0].graveyard = vec![SKILLED, FANG, CELTIC].into();
    for (z, id) in ids.into_iter().enumerate() {
        place(&mut d, 0, z, id, ATT);
    }
    to_battle(&mut d);
    let mut did = Vec::new();
    for z in 0..2 {
        let lp = d.players[1].lp;
        attack(&mut d, z, AttackTarget::Direct);
        run(&mut d);
        did.push((lp - d.players[1].lp) as u32);
    }
    (d, did)
}

#[test]
fn possession_lends_atk_for_one_battle() {
    for (rank, want, left) in [("possession:1", [1350 + 950, 1900], 2), ("possession:2", [1350 + 1900, 1900], 2), ("possession:3", [1350 + 1900, 1900 + 1200], 1)] {
        let (d, did) = haunt(rank, [CLOWN, SKILLED]);
        assert_eq!((did, grave(&d, 0).len(), banished(&d, 0).len()), (want.to_vec(), left, 3 - left), "{rank}");
        assert_eq!((atk(&d, 0, 0), atk(&d, 0, 1)), (1350, 1900), "it is over");
    }
    let (d, did) = haunt("possession:3", [FANG, CELTIC]);
    assert_eq!((did, grave(&d, 0).len()), (vec![1200, 1400], 3), "neither is one");
}

#[test]
fn possession_wins_a_battle_also_when_attacked() {
    let mut d = spirit(&["possession:1"], &[]);
    d.players[0].graveyard = vec![FANG].into();
    place(&mut d, 0, 0, CLOWN, ATT);
    place(&mut d, 1, 0, SKILLED, ATT);
    let mut e = d.clone();
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    run(&mut d);
    // 1950 to 1900.
    assert!(in_grave(&d, 1, SKILLED) && monsters(&d, 0) == [CLOWN]);
    assert_eq!(d.players[1].lp, 50_000 - 50);
    turn_to(&mut e, 1);
    to_phase(&mut e, Phase::Battle);
    attack(&mut e, 0, AttackTarget::Monster(0));
    run(&mut e);
    assert!(in_grave(&e, 1, SKILLED) && monsters(&e, 0) == [CLOWN]);
    assert_eq!(banished(&e, 0), [FANG]);
}

// ----------------------------------------------------------------- Outbreak

/// Player 0's `mine` each attack a Silver Fang.
fn spread(ids: &[&str], mine: &[CardId]) -> Duel {
    let mut d = spirit(ids, &[]);
    for (z, &id) in mine.iter().enumerate() {
        place(&mut d, 0, z, id, ATT);
        place(&mut d, 1, z, FANG, ATT);
    }
    to_battle(&mut d);
    for z in 0..mine.len() {
        attack(&mut d, z, AttackTarget::Monster(z));
        run(&mut d);
    }
    d
}

#[test]
fn outbreak_raises_what_it_beats() {
    for (rank, n, pos) in [("outbreak:1", 1, Position::FaceUpDefense), ("outbreak:2", 1, ATT), ("outbreak:3", 2, ATT)] {
        let d = spread(&[rank, "jack_o_lantern"], &[CLOWN, SKILLED]);
        let new: Vec<usize> = (0..5).filter(|&z| monster(&d, 0, z) == Some(FANG)).collect();
        assert_eq!(new.len(), n, "{rank}");
        assert_eq!(grave(&d, 1).len(), 2 - n);
        for z in new {
            assert_eq!(d.players[0].monsters[z].as_ref().unwrap().position, pos, "{rank}");
            assert_eq!(atk(&d, 0, z), 1400, "a Zombie");
        }
    }
    let d = spread(&["outbreak:3"], &[CELTIC]);
    assert_eq!(monsters(&d, 0), [CELTIC], "neither a Zombie nor a focus monster");
}

/// The card goes back to its owner's GY, and is what it was.
#[test]
fn what_outbreak_took_is_a_zombie_only_on_your_field() {
    let mut d = spread(&["outbreak:1", "jack_o_lantern"], &[CLOWN]);
    to_phase(&mut d, Phase::Main2);
    d.players[0].hand = vec![DARK_HOLE].into();
    cast(&mut d, DARK_HOLE);
    assert!(in_grave(&d, 1, FANG) && banished(&d, 1).is_empty());
}

#[test]
fn outbreak_takes_nothing_that_didnt_reach_the_gy() {
    let mut d = spirit(&["outbreak:3"], &[]);
    place(&mut d, 0, 0, CLOWN, ATT);
    place(&mut d, 1, 0, FANG, ATT);
    place(&mut d, 1, 1, LIGHT_BANISHER, ATT);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    run(&mut d);
    assert_eq!((monsters(&d, 0), banished(&d, 1)), (vec![CLOWN], vec![FANG]));
}

/// Banished "until the End Phase": sent to the GY, it stays there.
#[test]
fn unmarked_grave_and_a_card_that_would_return() {
    const TRANSPORTER: CardId = 36261276; // Interdimensional Matter Transporter
    for save in [true, false] {
        let mut d = spirit(&["unmarked_grave"], &[]);
        place(&mut d, 0, 0, CELTIC, ATT);
        set_trap(&mut d, 0, 0, TRANSPORTER);
        d.apply(Action::Activate { source: st(0, 0), targets: vec![mon(0, 0)] }).unwrap();
        assert_eq!(deciding(&mut d, save), 1);
        assert_eq!(in_grave(&d, 0, CELTIC), save);
        next_turn(&mut d, Phase::Main1);
        assert_eq!((monsters(&d, 0).contains(&CELTIC), in_grave(&d, 0, CELTIC)), (!save, save));
    }
}

/// In the opponent's turn too, and it is this sigil's player who is asked.
#[test]
fn unmarked_grave_answers_in_the_opponents_turn() {
    let (mut d, _) = raised(&["graverise:1", "unmarked_grave"], &[], SERVANT);
    turn_to(&mut d, 1);
    d.players[1].hand = vec![DARK_HOLE].into();
    let source = hand_ref(&d, 1, DARK_HOLE);
    d.apply(Action::Activate { source, targets: vec![] }).unwrap();
    while !matches!(d.prompt().kind, PromptKind::Pick { .. }) {
        d.apply(Action::Pass).unwrap();
    }
    assert_eq!(d.prompt().player, 0);
    assert_eq!(deciding(&mut d, true), 1);
    assert!(in_grave(&d, 0, SERVANT) && d.turn_player == 1);
}

/// The AI plays Zombie Decks with these sigils, some at random each time,
/// against cards that banish and destroy: no Duel gets stuck
/// (`ZOMBIE_DUELS=120` for more).
#[test]
fn zombie_duels_play_to_the_end() {
    use duel_core::ai::{Agent, RuleAgent};
    use rand::seq::SliceRandom;
    use rand::SeedableRng;
    let sigils = [
        "grave_soil", "shovel", "will_o_the_wisp", "unmarked_grave", "robbers_sack", "bite_mark", "quarantine_sign", "coffin_nail", "funeral_procession", "bandage_roll", "family_plot",
        "jack_o_lantern", "spirit_board", "cold_spot",
    ];
    let ranks = ["graverise:1", "graverise:3", "burial_ground:3", "possession:1", "possession:3", "outbreak:1", "outbreak:3"];
    let agent = RuleAgent::load(concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/data/ai/2004.json")).unwrap();
    let duels: u64 = std::env::var("ZOMBIE_DUELS").ok().and_then(|n| n.parse().ok()).unwrap_or(24);
    std::thread::scope(|t| {
        for part in 0..6 {
            let agent = agent.clone();
            t.spawn(move || {
                for seed in (0..duels).filter(|n| n % 6 == part) {
                    let mut rng = rand_chacha::ChaCha8Rng::seed_from_u64(seed);
                    let mut ids: Vec<&str> = ranks.choose_multiple(&mut rng, 3).copied().collect();
                    ids.sort_unstable();
                    ids.dedup_by_key(|id| id.split(':').next().unwrap());
                    ids.extend(sigils.choose_multiple(&mut rng, 5));
                    // As each Zombie Spirit in turn, with its passive and buffs.
                    let (card, races, own): (CardId, &[&str], &[&str]) = [
                        (DM, &["spellcaster"][..], &[][..]),
                        (LORD, &["zombie"], &["feeding_ground", "blood_drain", "drain_the_man", "drain_the_monster", "rise_my_child"]),
                        (SERVANT, &["zombie"], &["second_hand", "crown_of_bones", "skeleton_crew", "beneath_notice", "humble_beginnings"]),
                        (PUMPKING, &["zombie", "plant"], &["haunted_patch", "plants_vs_zombies", "pumpkin_patch", "trick_or_treat", "haunted_castle"]),
                    ][(seed / 6) as usize % 4];
                    ids.extend(own);
                    let (mine, groups) = cards(&ids);
                    let three = [SERVANT, CLOWN, KYONSHEE, RYU, DESPAIR, SKILLED, DARK_CORE, TORRENTIAL, EVACUATION, JAR, DD_LADY];
                    let mut deck: Vec<CardId> = three.iter().flat_map(|&c| [c; 3]).collect();
                    deck.extend([DM, DARK_HOLE, CROSSOUT, BOOK_OF_MOON, SOUL_RELEASE, POT, LIGHT_BANISHER]);
                    if card == PUMPKING {
                        deck.splice(15..24, [DANDYLION, DANDYLION, DANDYLION, POISON, POISON, POISON, CASTLE, PUMPKING, PUMPKING]);
                    }
                    let cfg = DuelConfig { seed, sigils: [mine, Vec::new()], spirits: [Some(DuelSpirit { card, races: races.iter().map(|r| r.to_string()).collect(), groups, ..Default::default() }), None], ..Default::default() };
                    let mut d = Duel::new(db(), [deck.clone(), deck], cfg).unwrap().0;
                    let (mut a, mut b) = (agent.clone(), agent.clone());
                    let mut seats: [&mut dyn Agent; 2] = [&mut a, &mut b];
                    log::play(&mut d, &mut seats, None, 20_000);
                    assert!(d.result.is_some(), "{seed} {ids:?}: stuck on {:?}", d.prompt());
                    for p in 0..2 {
                        let pl = &d.players[p];
                        let all = pl.deck.len() + pl.hand.len() + pl.graveyard.len() + pl.banished.len();
                        let field = (0..2).flat_map(|q| d.players[q].monsters.iter().flatten().chain(d.players[q].spell_traps.iter().flatten())).count();
                        assert!(all <= 40 && all + field >= 40, "{seed} {ids:?}: a card was lost or doubled ({all} and {field})");
                    }
                }
            });
        }
    });
}
