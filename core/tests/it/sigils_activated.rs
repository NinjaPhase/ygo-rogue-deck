//! Sigils you activate yourself (`core/scripts/rogue/*/activated.ygo`): when
//! they are offered, their costs, what they do, and how they are answered.

use duel_core::*;

use crate::common::*;

const SILVER_FANG: CardId = 90357090; // EARTH beast L3 1200/800
const CELTIC: CardId = 91152256; // EARTH warrior L4 1400/1200
const SUMMONED_SKULL: CardId = 70781052; // DARK fiend L6 2500/1200
const GREAT_WHITE: CardId = 13429800; // WATER fish 1600/800
const BABY_DRAGON: CardId = 88819587; // WIND dragon L3 1200/700
const GIANT_SOLDIER: CardId = 13039848; // EARTH rock 1300/2000
const WORM_DRAKE: CardId = 73216412; // EARTH reptile L4 1400/1500
const DARK_MAGICIAN: CardId = 46986414;
const DMOC: CardId = 40737112;
const SANCTUARY: CardId = 56433456;
const PETIT_ANGEL: CardId = 38142739; // LIGHT fairy
const WINGWEAVER: CardId = 31447217; // LIGHT fairy L7
const BLUE_EYES: CardId = 89631139;
const SHINING: CardId = 53347303;
const ULTIMATE: CardId = 23995346;
const FLAME_SWORDSMAN: CardId = 45231177;
const FLAME_MANIPULATOR: CardId = 34460851;
const MASAKI: CardId = 44287299;
const POLYMERIZATION: CardId = 24094653;
const ELMA: CardId = 74367458; // Guardian Elma
const CEAL: CardId = 10755153; // Guardian Ceal
const DAGGER: CardId = 69243953; // Butterfly Dagger - Elma
const HINO: CardId = 75745607; // FIRE spirit L8 2800/2900
const GREAT_LONG_NOSE: CardId = 2356994; // DARK spirit L5 1900/1700
const SUSA: CardId = 40473581; // EARTH spirit L4 2000/1600
const SANGA: CardId = 25955164;
const KAZEJIN: CardId = 62340868;
const SUIJIN: CardId = 98434877;
const GATE_GUARDIAN: CardId = 25833572;
const BLACK_LUSTER: CardId = 5405694; // ritual L8
const RELINQUISHED: CardId = 64631466; // ritual L1
const BLACK_ILLUSION: CardId = 41426869; // Ritual Spell
const SOLEMN_JUDGMENT: CardId = 41420027;
const RAIGEKI: CardId = 12580477;
const POT_OF_GREED: CardId = 55144522;
const BOOK_OF_MOON: CardId = 14087893;
const FISSURE: CardId = 66788016;
const MAN_EATER_BUG: CardId = 54652250;
const JAR_OF_GREED: CardId = 83968380;

const ATT: Position = Position::FaceUpAttack;
const SET: Position = Position::FaceDownDefense;
const SIGIL: CardRef = CardRef { player: 0, loc: Location::Sigil, idx: 0 };

/// [`sigil_duel`], player 0 holding `hand` and player 1 nothing.
fn duel_with(mine: &[&str], hand: &[CardId]) -> Duel {
    let mut d = sigil_duel(mine, &[]);
    d.players[0].hand = hand.to_vec().into();
    d.players[1].hand.clear();
    d
}

fn id_at(d: &Duel, r: CardRef) -> CardId {
    let p = &d.players[r.player];
    match r.loc {
        Location::Hand => p.hand[r.idx],
        Location::Deck => p.deck[r.idx],
        Location::Extra => p.extra[r.idx],
        Location::Grave => p.graveyard[r.idx],
        Location::Banished => p.banished[r.idx],
        Location::Monster => p.monsters[r.idx].as_ref().unwrap().card,
        Location::SpellTrap => p.spell_traps[r.idx].as_ref().unwrap().card,
        _ => 0,
    }
}

/// The ways the sigil can be used now.
fn uses(d: &Duel) -> Vec<Vec<CardRef>> {
    options_at(d, SIGIL)
}

/// Use the sigil with its first choice.
fn start(d: &mut Duel) {
    let targets = uses(d).into_iter().next().expect("the sigil can be used");
    d.apply(Action::Activate { source: SIGIL, targets }).unwrap();
}

/// Everything resolves; each pick takes the next card of `want`, then the
/// first offered (Pass when `want` is done and it can stop). The events.
fn finish(d: &mut Duel, want: &[CardId]) -> Vec<Event> {
    let mut want = want.iter();
    let mut ev = Vec::new();
    loop {
        let legal = d.legal_actions();
        let a = match d.prompt().kind {
            PromptKind::Pick { .. } => {
                let cards: Vec<CardRef> = legal.iter().filter_map(|a| if let Action::Pick { card } = a { Some(*card) } else { None }).collect();
                match want.next() {
                    Some(&w) => Action::Pick { card: *cards.iter().find(|&&r| id_at(d, r) == w).unwrap_or_else(|| panic!("{w} isn't offered: {:?}", cards.iter().map(|&r| id_at(d, r)).collect::<Vec<_>>())) },
                    None if legal.contains(&Action::Pass) => Action::Pass,
                    None => Action::Pick { card: cards[0] },
                }
            }
            PromptKind::Window { .. } => Action::Pass,
            PromptKind::ChoosePosition { .. } => Action::ChoosePosition { defense: false },
            PromptKind::Ask { .. } => Action::Answer { yes: true },
            PromptKind::ChooseTargets { .. } => legal[0].clone(),
            _ => {
                assert!(want.next().is_none(), "not everything was asked");
                return ev;
            }
        };
        ev.extend(d.apply(a).unwrap());
    }
}

fn extra(d: &mut Duel, cards: &[CardId]) {
    d.players[0].extra = cards.to_vec().into();
}

fn grave(d: &mut Duel, cards: &[CardId]) {
    d.players[0].graveyard = cards.to_vec().into();
}

fn deck_top(d: &mut Duel, cards: &[CardId]) {
    for &c in cards {
        d.players[0].deck.push(duel_core::pile::Card::from(c));
    }
}

fn banished(d: &Duel, id: CardId) -> usize {
    d.players[0].banished.iter().filter(|&&c| c == id).count()
}

// ------------------------------------------------------- with a chain

#[test]
fn black_chaos_rite_tributes_a_dark_magician_once_per_duel() {
    let mut d = duel_with(&["black_chaos_rite"], &[DMOC]);
    assert!(uses(&d).is_empty(), "no Dark Magician");
    place(&mut d, 0, 0, DARK_MAGICIAN, ATT);
    place(&mut d, 0, 1, DARK_MAGICIAN, ATT);
    deck_top(&mut d, &[DMOC]);
    start(&mut d);
    assert!(in_grave(&d, 0, DARK_MAGICIAN), "a cost, paid at once");
    assert!(matches!(d.prompt().kind, PromptKind::Window { .. } | PromptKind::Pick { .. }));
    finish(&mut d, &[DMOC]);
    let mut mine = monsters(&d, 0);
    mine.sort();
    assert_eq!(mine, [DMOC, DARK_MAGICIAN]);
    assert!(uses(&d).is_empty(), "once per Duel");
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main1);
    assert!(uses(&d).is_empty(), "once per Duel");
}

#[test]
fn a_copy_of_the_sigil_has_its_own_use() {
    let mut d = duel_with(&["black_chaos_rite", "black_chaos_rite"], &[DMOC, DMOC]);
    place(&mut d, 0, 0, DARK_MAGICIAN, ATT);
    place(&mut d, 0, 1, DARK_MAGICIAN, ATT);
    start(&mut d);
    finish(&mut d, &[DMOC]);
    assert!(uses(&d).is_empty());
    assert!(!options_at(&d, CardRef::sigil(0, 1)).is_empty());
}

#[test]
fn the_opponent_cannot_use_my_sigil_and_i_only_in_my_main_phase() {
    let mut d = duel_with(&["black_chaos_rite"], &[DMOC]);
    place(&mut d, 0, 0, DARK_MAGICIAN, ATT);
    assert!(!uses(&d).is_empty());
    d.apply(Action::NextPhase).unwrap();
    assert_eq!(d.phase, Phase::Battle);
    assert!(uses(&d).is_empty());
    next_turn(&mut d, Phase::Main1);
    assert_eq!(d.turn_player, 1);
    assert!(uses(&d).is_empty());
}

#[test]
fn herald_of_heaven_needs_the_sanctuary() {
    let mut d = duel_with(&["herald_of_heaven"], &[WINGWEAVER]);
    place(&mut d, 0, 0, PETIT_ANGEL, SET);
    assert!(uses(&d).is_empty());
    // Either player's.
    d.players[1].field_zone = Some(duel_core::state::FieldCard::new(SANCTUARY, ATT, 0));
    start(&mut d);
    finish(&mut d, &[WINGWEAVER]);
    assert_eq!(monsters(&d, 0), [WINGWEAVER]);
}

#[test]
fn dragon_lords_decree_keeps_a_dragon_to_summon() {
    let mut d = duel_with(&["dragon_lords_decree"], &[BLUE_EYES, BABY_DRAGON]);
    assert!(uses(&d).is_empty(), "the Blue-Eyes would be discarded");
    d.players[0].hand = vec![BLUE_EYES, BABY_DRAGON, BABY_DRAGON].into();
    let ways = uses(&d);
    assert!(!ways.is_empty() && ways.iter().all(|w| w.iter().all(|&r| id_at(&d, r) == BABY_DRAGON)), "{ways:?}");
    start(&mut d);
    finish(&mut d, &[BLUE_EYES]);
    assert_eq!(monsters(&d, 0), [BLUE_EYES]);
    assert_eq!(d.players[0].graveyard.len(), 2);
}

#[test]
fn blue_eyes_radiance_needs_a_zone_and_its_dragon_is_unaffected() {
    let mut d = duel_with(&["blue_eyes_radiance"], &[BLUE_EYES, BLUE_EYES, BLUE_EYES, BLUE_EYES, SHINING]);
    for z in 0..5 {
        place(&mut d, 0, z, CELTIC, ATT);
    }
    assert!(uses(&d).is_empty(), "no zone");
    place(&mut d, 0, 0, BLUE_EYES, ATT);
    let ways = uses(&d);
    assert!(!ways.is_empty() && ways.iter().all(|w| w.contains(&CardRef::monster(0, 0))), "one from the field makes room");
    start(&mut d);
    finish(&mut d, &[SHINING]);
    let z = zone_of(&d, 0, SHINING);
    // Raigeki by the opponent: only it survives.
    next_turn(&mut d, Phase::Main1);
    d.players[1].hand = vec![RAIGEKI, RAIGEKI].into();
    let raigeki = |d: &mut Duel| {
        d.apply(Action::Activate { source: CardRef::hand(1, 0), targets: Vec::new() }).unwrap();
        finish(d, &[]);
    };
    raigeki(&mut d);
    assert_eq!(monsters(&d, 0), [SHINING]);
    assert_eq!(zone_of(&d, 0, SHINING), z);
    // Their next turn: no longer.
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main1);
    let i = hand_ref(&d, 1, RAIGEKI);
    d.apply(Action::Activate { source: i, targets: Vec::new() }).unwrap();
    finish(&mut d, &[]);
    assert!(monsters(&d, 0).is_empty());
}

#[test]
fn dragon_blood_fusion_summons_what_lists_the_banished_monster() {
    let mut d = duel_with(&["dragon_blood_fusion"], &[]);
    place(&mut d, 0, 0, BLUE_EYES, ATT);
    extra(&mut d, &[FLAME_SWORDSMAN]);
    assert!(uses(&d).is_empty(), "nothing lists it");
    extra(&mut d, &[FLAME_SWORDSMAN, ULTIMATE]);
    start(&mut d);
    assert_eq!(banished(&d, BLUE_EYES), 1);
    finish(&mut d, &[ULTIMATE]);
    assert_eq!(monsters(&d, 0), [ULTIMATE]);
}

#[test]
fn tainted_goddess_blessing_makes_two_monsters_the_materials() {
    let mut d = duel_with(&["tainted_goddess_blessing", "fusion_time"], &[POLYMERIZATION]);
    place(&mut d, 0, 0, CELTIC, ATT);
    place(&mut d, 0, 1, SILVER_FANG, ATT);
    extra(&mut d, &[ULTIMATE]);
    assert!(uses(&d).is_empty(), "3 materials");
    extra(&mut d, &[FLAME_SWORDSMAN]);
    let time = CardRef::sigil(0, 1);
    assert!(options_at(&d, time).is_empty());
    start(&mut d);
    finish(&mut d, &[]);
    assert!(!options_at(&d, hand_ref(&d, 0, POLYMERIZATION)).is_empty(), "for Polymerization too");
    d.apply(Action::Activate { source: time, targets: Vec::new() }).unwrap();
    finish(&mut d, &[FLAME_SWORDSMAN, CELTIC, SILVER_FANG]);
    assert_eq!(monsters(&d, 0), [FLAME_SWORDSMAN]);
}

#[test]
fn the_blessing_ends_with_the_turn() {
    let mut d = duel_with(&["tainted_goddess_blessing", "fusion_time"], &[]);
    place(&mut d, 0, 0, CELTIC, ATT);
    place(&mut d, 0, 1, SILVER_FANG, ATT);
    extra(&mut d, &[FLAME_SWORDSMAN]);
    start(&mut d);
    finish(&mut d, &[]);
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main1);
    assert!(options_at(&d, CardRef::sigil(0, 1)).is_empty());
}

#[test]
fn mimicry_copies_till_the_turn_ends_and_perfect_adaptation_for_good() {
    let mut d = duel_with(&["mimicry"], &[]);
    place(&mut d, 0, 0, WORM_DRAKE, ATT);
    d.players[1].graveyard = vec![SUMMONED_SKULL].into();
    start(&mut d);
    finish(&mut d, &[]);
    assert_eq!(stats(&d, 0, 0), (2500, 1200));
    assert_eq!(d.level_of(CardRef::monster(0, 0)), 4, "not its Level");
    next_turn(&mut d, Phase::Main1);
    assert_eq!(stats(&d, 0, 0), (1400, 1500));

    let mut d = duel_with(&["perfect_adaptation"], &[]);
    place(&mut d, 0, 0, WORM_DRAKE, ATT);
    place(&mut d, 0, 1, WORM_DRAKE, SET);
    d.players[1].graveyard = vec![SUMMONED_SKULL].into();
    start(&mut d);
    finish(&mut d, &[]);
    assert_eq!(stats(&d, 0, 0), (3100, 1200));
    assert_eq!(d.level_of(CardRef::monster(0, 0)), 6);
    next_turn(&mut d, Phase::Main1);
    assert_eq!(stats(&d, 0, 0), (3100, 1200), "while it stays face-up");
    assert_eq!(d.players[0].monsters[1].as_ref().unwrap().position, SET);
}

#[test]
fn perfect_adaptation_is_every_type_and_attribute() {
    let mut d = duel_with(&["perfect_adaptation", "maelstrom"], &[]);
    for z in 0..3 {
        place(&mut d, 0, z, WORM_DRAKE, ATT);
    }
    place(&mut d, 1, 0, CELTIC, ATT);
    assert_eq!(stats(&d, 0, 0), (1400 + 600 + 400, 1500 + 400), "WATER too");
    assert!(!options_at(&d, CardRef::sigil(0, 1)).is_empty(), "3 WATER monsters");
}

#[test]
fn living_monolith_turns_monsters_over_twice_a_turn() {
    let mut d = duel_with(&["living_monolith"], &[GIANT_SOLDIER]);
    let i = hand_ref(&d, 0, GIANT_SOLDIER).idx;
    d.apply(Action::NormalSummon { hand_idx: i, tributes: Vec::new() }).unwrap();
    finish(&mut d, &[]);
    let z = zone_of(&d, 0, GIANT_SOLDIER);
    assert_eq!(stats(&d, 0, z), (1900, 2600));
    assert!(d.legal_actions().contains(&Action::ChangePosition { zone: z }), "the turn it is Summoned");
    start(&mut d);
    finish(&mut d, &[GIANT_SOLDIER]);
    assert_eq!(d.players[0].monsters[z].as_ref().unwrap().position, SET);
    assert!(uses(&d).is_empty(), "nothing face-up");
    d.apply(Action::FlipSummon { zone: z }).unwrap();
    finish(&mut d, &[]);
    start(&mut d);
    finish(&mut d, &[GIANT_SOLDIER]);
    place(&mut d, 0, 4, CELTIC, ATT);
    assert!(uses(&d).is_empty(), "twice per turn");
    next_turn(&mut d, Phase::Main1);
    next_turn(&mut d, Phase::Main1);
    assert!(!uses(&d).is_empty());
}

#[test]
fn maelstrom_returns_a_card_with_three_water_monsters() {
    let mut d = duel_with(&["maelstrom"], &[]);
    place(&mut d, 1, 0, CELTIC, ATT);
    place(&mut d, 0, 0, GREAT_WHITE, ATT);
    place(&mut d, 0, 1, GREAT_WHITE, ATT);
    assert!(uses(&d).is_empty());
    place(&mut d, 0, 2, GREAT_WHITE, ATT);
    start(&mut d);
    finish(&mut d, &[]);
    assert!(monsters(&d, 1).is_empty());
    assert_eq!(d.players[1].hand.len(), 1);
    place(&mut d, 1, 0, CELTIC, ATT);
    assert!(uses(&d).is_empty(), "once per turn");
}

#[test]
fn maelstrom_returns_the_monster_that_destroyed_a_water_monster() {
    let mut d = duel_with(&["maelstrom"], &[]);
    place(&mut d, 0, 0, GREAT_WHITE, ATT);
    place(&mut d, 1, 0, SUMMONED_SKULL, ATT);
    to_phase(&mut d, Phase::Battle);
    attack_monster(&mut d, 0, 0);
    run(&mut d);
    assert!(monsters(&d, 0).is_empty() && monsters(&d, 1).is_empty());
    assert!(d.players[1].hand.iter().any(|&c| c == SUMMONED_SKULL));
}

// ---------------------------------------------------------------- Jin Trio

#[test]
fn jin_trio_leaves_an_attacked_monster_no_atk() {
    let mut d = duel_with(&["jin_trio"], &[]);
    place(&mut d, 0, 0, SANGA, ATT);
    place(&mut d, 1, 0, BLUE_EYES, ATT);
    to_phase(&mut d, Phase::Battle);
    attack_monster(&mut d, 0, 0);
    run(&mut d);
    assert_eq!(d.players[1].lp, 8000 - 2600);
    assert!(monsters(&d, 1).is_empty());
}

/// The opponent flips Man-Eater Bug `n` times: how many of its effects
/// resolved, with those two monsters on my side.
fn bugs_that_resolved(two: [CardId; 2], n: usize) -> usize {
    let mut d = duel_with(&["jin_trio"], &[]);
    place(&mut d, 0, 0, two[0], ATT);
    place(&mut d, 0, 1, two[1], ATT);
    next_turn(&mut d, Phase::Main1);
    for z in 2..5 {
        place(&mut d, 0, z, SILVER_FANG, ATT);
    }
    let mut resolved = 0;
    for z in 0..n {
        place(&mut d, 1, z, MAN_EATER_BUG, SET);
        d.apply(Action::FlipSummon { zone: z }).unwrap();
        let mine = monsters(&d, 0).len();
        // It targets one of my Silver Fangs.
        let source = CardRef::monster(1, z);
        assert!(respond(&mut d, source, |t| t == [CardRef::monster(0, 2 + z)]), "{:?}", d.prompt());
        finish(&mut d, &[]);
        let gone = mine - monsters(&d, 0).len();
        assert_eq!(gone == 0, d.players[1].monsters[z].is_none(), "negated: the bug is destroyed");
        resolved += gone;
    }
    resolved
}

#[test]
fn jin_trio_negates_a_monster_effect_once_for_each_of_them() {
    assert_eq!(bugs_that_resolved([SANGA, SANGA], 1), 1, "one name");
    assert_eq!(bugs_that_resolved([SANGA, KAZEJIN], 2), 0);
    assert_eq!(bugs_that_resolved([SANGA, KAZEJIN], 3), 1, "both used");
}

#[test]
fn jin_trio_negates_traps_but_not_spells_or_counter_traps() {
    let two = |d: &mut Duel| {
        place(d, 0, 0, SANGA, ATT);
        place(d, 0, 1, KAZEJIN, ATT);
        next_turn(d, Phase::Main1);
        d.players[1].hand.clear();
    };
    let mut d = duel_with(&["jin_trio"], &[]);
    two(&mut d);
    d.players[1].hand = vec![POT_OF_GREED].into();
    d.apply(Action::Activate { source: CardRef::hand(1, 0), targets: Vec::new() }).unwrap();
    finish(&mut d, &[]);
    assert_eq!(d.players[1].hand.len(), 2, "a Spell resolves");

    let mut d = duel_with(&["jin_trio"], &[]);
    two(&mut d);
    set_trap(&mut d, 1, 0, JAR_OF_GREED);
    assert!(respond(&mut d, CardRef::spell_trap(1, 0), |_| true));
    finish(&mut d, &[]);
    assert!(d.players[1].hand.is_empty(), "negated");
    assert!(in_grave(&d, 1, JAR_OF_GREED));

    // Solemn Judgment, against my Trap in their turn.
    let mut d = duel_with(&["jin_trio"], &[]);
    two(&mut d);
    set_trap(&mut d, 0, 0, JAR_OF_GREED);
    set_trap(&mut d, 1, 0, SOLEMN_JUDGMENT);
    d.players[1].hand = vec![POT_OF_GREED].into();
    d.apply(Action::Activate { source: CardRef::hand(1, 0), targets: Vec::new() }).unwrap();
    assert!(respond(&mut d, CardRef::spell_trap(0, 0), |_| true));
    assert!(respond(&mut d, CardRef::spell_trap(1, 0), |_| true));
    let held = d.players[0].hand.len();
    finish(&mut d, &[]);
    assert_eq!(d.players[0].hand.len(), held, "Solemn Judgment negated it");
}

#[test]
fn jin_trio_summons_gate_guardian_with_all_three() {
    let mut d = duel_with(&["jin_trio"], &[]);
    deck_top(&mut d, &[GATE_GUARDIAN]);
    place(&mut d, 0, 0, SANGA, ATT);
    place(&mut d, 0, 1, KAZEJIN, ATT);
    assert!(uses(&d).is_empty());
    place(&mut d, 0, 2, SUIJIN, ATT);
    start(&mut d);
    finish(&mut d, &[]);
    assert_eq!(monsters(&d, 0), [SANGA, KAZEJIN, SUIJIN, GATE_GUARDIAN]);
}

// ------------------------------------------------------- with no chain

#[test]
fn guardians_call_summons_a_guardian_whose_card_is_face_up() {
    let mut d = duel_with(&["guardians_call"], &[CEAL, ELMA]);
    assert!(uses(&d).is_empty());
    up(&mut d, 0, 0, DAGGER);
    start(&mut d);
    // Only Guardian Elma: Butterfly Dagger - Elma isn't Guardian Ceal's.
    assert!(!d.legal_actions().iter().any(|a| matches!(a, Action::Pick { card } if id_at(&d, *card) == CEAL)));
    finish(&mut d, &[]);
    assert_eq!(monsters(&d, 0), [ELMA]);
    assert!(uses(&d).is_empty());
}

#[test]
fn a_summon_with_no_chain_can_be_negated_but_not_the_sigil() {
    let mut d = duel_with(&["fusion_time"], &[]);
    place(&mut d, 0, 0, FLAME_MANIPULATOR, ATT);
    place(&mut d, 0, 1, MASAKI, ATT);
    extra(&mut d, &[FLAME_SWORDSMAN]);
    set_trap(&mut d, 1, 0, SOLEMN_JUDGMENT);
    start(&mut d);
    // The Fusion Monster and its materials first: nothing to answer yet.
    assert!(matches!(d.prompt().kind, PromptKind::Pick { .. }));
    let mut answered = false;
    for _ in 0..12 {
        match d.prompt().kind {
            PromptKind::Pick { .. } => {
                let a = d.legal_actions().into_iter().find(|a| matches!(a, Action::Pick { .. })).unwrap();
                d.apply(a).unwrap();
            }
            PromptKind::ChoosePosition { .. } => {
                d.apply(Action::ChoosePosition { defense: false }).unwrap();
            }
            PromptKind::Window { .. } => {
                assert_eq!(monsters(&d, 0), [FLAME_SWORDSMAN], "its Summon is what is answered");
                answered = respond(&mut d, CardRef::spell_trap(1, 0), |_| true);
                break;
            }
            _ => break,
        }
    }
    assert!(answered);
    finish(&mut d, &[]);
    assert!(monsters(&d, 0).is_empty());
    assert!(in_grave(&d, 0, FLAME_SWORDSMAN));
}

#[test]
fn fusion_time_has_no_limit_and_uses_the_field_only() {
    let mut d = duel_with(&["fusion_time"], &[MASAKI]);
    place(&mut d, 0, 0, FLAME_MANIPULATOR, ATT);
    extra(&mut d, &[FLAME_SWORDSMAN, FLAME_SWORDSMAN]);
    assert!(uses(&d).is_empty(), "Masaki is in the hand");
    for _ in 0..2 {
        place(&mut d, 0, 0, FLAME_MANIPULATOR, ATT);
        place(&mut d, 0, 1, MASAKI, ATT);
        start(&mut d);
        finish(&mut d, &[FLAME_SWORDSMAN, MASAKI, FLAME_MANIPULATOR]);
        let z = zone_of(&d, 0, FLAME_SWORDSMAN);
        let up = d.players[0].monsters[z].take();
        d.players[0].monsters[4] = up;
    }
    assert_eq!(d.players[0].graveyard.len(), 4);
}

#[test]
fn soul_fusion_banishes_from_the_gy_and_its_monster_cannot_attack() {
    let mut d = duel_with(&["soul_fusion"], &[]);
    extra(&mut d, &[FLAME_SWORDSMAN]);
    grave(&mut d, &[FLAME_MANIPULATOR, CELTIC]);
    assert!(uses(&d).is_empty());
    grave(&mut d, &[FLAME_MANIPULATOR, CELTIC, MASAKI]);
    start(&mut d);
    finish(&mut d, &[FLAME_SWORDSMAN, FLAME_MANIPULATOR, MASAKI]);
    assert_eq!(d.players[0].banished.len(), 2);
    let z = zone_of(&d, 0, FLAME_SWORDSMAN);
    to_phase(&mut d, Phase::Battle);
    assert!(attack_options(&d, z).is_empty());
}

#[test]
fn silent_rite_tributes_for_a_ritual_monster_in_the_hand() {
    let mut d = duel_with(&["silent_rite"], &[BLACK_LUSTER, CELTIC]);
    assert!(uses(&d).is_empty(), "4 Levels");
    place(&mut d, 0, 0, CELTIC, ATT);
    start(&mut d);
    let ev = finish(&mut d, &[BLACK_LUSTER, CELTIC, CELTIC]);
    assert!(ev.iter().any(|e| matches!(e, Event::RitualSummon { card: BLACK_LUSTER, .. })));
    assert_eq!(monsters(&d, 0), [BLACK_LUSTER]);
    assert_eq!(d.players[0].graveyard.len(), 2);
    assert!(uses(&d).is_empty());
}

#[test]
fn unbound_rite_frees_ritual_spells_of_their_tributes() {
    let mut d = duel_with(&["unbound_rite"], &[BLACK_ILLUSION]);
    assert!(options_at(&d, hand_ref(&d, 0, BLACK_ILLUSION)).is_empty());
    deck_top(&mut d, &[BLACK_LUSTER]);
    let r = hand_ref(&d, 0, BLACK_ILLUSION);
    d.apply(Action::Activate { source: r, targets: Vec::new() }).unwrap();
    let ev = finish(&mut d, &[BLACK_LUSTER]);
    assert!(ev.iter().any(|e| matches!(e, Event::RitualSummon { card: BLACK_LUSTER, .. })));
    assert_eq!(monsters(&d, 0), [BLACK_LUSTER]);
    assert!(in_grave(&d, 0, BLACK_ILLUSION));
}

#[test]
fn unbound_rite_asks_when_the_ritual_spell_could_tribute() {
    for yes in [true, false] {
        let mut d = duel_with(&["unbound_rite"], &[BLACK_ILLUSION, RELINQUISHED, CELTIC]);
        let r = hand_ref(&d, 0, BLACK_ILLUSION);
        d.apply(Action::Activate { source: r, targets: Vec::new() }).unwrap();
        while !matches!(d.prompt().kind, PromptKind::Ask { .. }) {
            d.apply(Action::Pass).unwrap();
        }
        d.apply(Action::Answer { yes }).unwrap();
        finish(&mut d, if yes { &[RELINQUISHED] } else { &[CELTIC] });
        assert_eq!(monsters(&d, 0), [RELINQUISHED]);
        assert_eq!(in_grave(&d, 0, CELTIC), !yes);
    }
}

#[test]
fn spiritual_retribution_is_the_normal_summon_of_the_turn() {
    let mut d = duel_with(&["spiritual_retribution"], &[HINO, GREAT_LONG_NOSE, SUSA, CELTIC]);
    assert!(uses(&d).is_empty());
    grave(&mut d, &[SILVER_FANG]);
    start(&mut d);
    // Two Tributes for Hino-Kagu-Tsuchi, none for Susa Soldier.
    let offered: Vec<CardId> = d.legal_actions().iter().filter_map(|a| if let Action::Pick { card } = a { Some(id_at(&d, *card)) } else { None }).collect();
    assert_eq!(offered, [GREAT_LONG_NOSE]);
    finish(&mut d, &[GREAT_LONG_NOSE, SILVER_FANG]);
    assert_eq!(monsters(&d, 0), [GREAT_LONG_NOSE]);
    assert_eq!(banished(&d, SILVER_FANG), 1);
    assert!(!d.legal_actions().iter().any(|a| matches!(a, Action::NormalSummon { .. })));
}

/// A Spirit monster Normal Summoned from the hand, one Flip Summoned in zone 4.
fn summon_two_spirits(d: &mut Duel) {
    place(d, 0, 4, SUSA, SET);
    let hand_idx = hand_ref(d, 0, SUSA).idx;
    d.apply(Action::NormalSummon { hand_idx, tributes: Vec::new() }).unwrap();
    finish(d, &[]);
    d.apply(Action::FlipSummon { zone: 4 }).unwrap();
    finish(d, &[]);
}

#[test]
fn spirits_may_stay_and_a_return_gains_lp() {
    let mut d = duel_with(&["spirit_sanctuary"], &[SUSA]);
    summon_two_spirits(&mut d);
    assert_eq!(stats(&d, 0, 4), (2500, 1600));
    while d.phase != Phase::End {
        d.apply(Action::NextPhase).unwrap();
    }
    // One stays, one returns: each is asked.
    let mut stay = true;
    while !matches!(d.prompt().kind, PromptKind::Idle) {
        let a = match d.prompt().kind {
            PromptKind::ChooseTargets { .. } if stay => {
                stay = false;
                Action::Pass
            }
            PromptKind::ChooseTargets { .. } => d.legal_actions()[0].clone(),
            _ => Action::Pass,
        };
        d.apply(a).unwrap();
    }
    assert_eq!(monsters(&d, 0), [SUSA]);
    assert_eq!(d.players[0].lp, 8500);
}

#[test]
fn oblivion_fuses_from_the_deck_and_the_gy_and_gives_the_materials_back() {
    let mut d = duel_with(&["oblivion_fusion_destruction"], &[]);
    extra(&mut d, &[FLAME_SWORDSMAN, FLAME_SWORDSMAN]);
    deck_top(&mut d, &[FLAME_MANIPULATOR, MASAKI]);
    grave(&mut d, &[FLAME_MANIPULATOR, MASAKI]);
    start(&mut d);
    // Which of its two effects.
    let ways = d.legal_actions();
    assert_eq!(ways, [Action::Declare { index: 0 }, Action::Declare { index: 1 }]);
    assert_eq!(d.declare_options().unwrap().1, ["Banish Fusion Materials from your Deck", "Banish Fusion Materials from your GY"]);
    d.apply(ways[0].clone()).unwrap();
    finish(&mut d, &[FLAME_SWORDSMAN, FLAME_MANIPULATOR, MASAKI]);
    assert_eq!(d.players[0].banished.len(), 2);
    assert_eq!(d.players[0].graveyard.len(), 2, "from the Deck");
    // The other one is left.
    start(&mut d);
    finish(&mut d, &[FLAME_SWORDSMAN, FLAME_MANIPULATOR, MASAKI]);
    assert!(d.players[0].graveyard.is_empty());
    assert!(uses(&d).is_empty());
    // One is destroyed: its materials come back.
    place(&mut d, 1, 0, CELTIC, SET);
    next_turn(&mut d, Phase::Main1);
    d.players[1].hand = vec![FISSURE].into();
    let targets = options_at(&d, CardRef::hand(1, 0)).remove(0);
    d.apply(Action::Activate { source: CardRef::hand(1, 0), targets }).unwrap();
    finish(&mut d, &[]);
    let mut mine = monsters(&d, 0);
    mine.sort();
    let mut want = vec![FLAME_SWORDSMAN, FLAME_MANIPULATOR, MASAKI];
    want.sort();
    assert_eq!(mine, want);
    assert_eq!(d.players[0].banished.len(), 2);
}

#[test]
fn a_sigils_effect_is_answered_by_a_quick_play_spell() {
    let mut d = duel_with(&["mimicry"], &[]);
    place(&mut d, 0, 0, WORM_DRAKE, ATT);
    grave(&mut d, &[SUMMONED_SKULL]);
    set_trap(&mut d, 1, 0, BOOK_OF_MOON);
    start(&mut d);
    assert!(respond(&mut d, CardRef::spell_trap(1, 0), |_| true));
    finish(&mut d, &[]);
    assert_eq!(d.players[0].monsters[0].as_ref().unwrap().position, SET);
    assert!(uses(&d).is_empty(), "used all the same");
}

#[test]
fn good_spirits_only_for_its_holder() {
    for (holder, asked) in [(0, true), (1, false)] {
        let mut d = if holder == 0 { sigil_duel(&["good_spirits"], &[]) } else { sigil_duel(&[], &["good_spirits"]) };
        d.players[0].hand = vec![SUSA].into();
        summon_two_spirits(&mut d);
        let mut stayed = false;
        while d.phase != Phase::End {
            d.apply(Action::NextPhase).unwrap();
        }
        while !matches!(d.prompt().kind, PromptKind::Idle) {
            let legal = d.legal_actions();
            stayed |= matches!(d.prompt().kind, PromptKind::ChooseTargets { .. }) && legal.contains(&Action::Pass);
            d.apply(if legal.contains(&Action::Pass) { Action::Pass } else { legal[0].clone() }).unwrap();
        }
        assert_eq!(stayed, asked);
        assert_eq!(monsters(&d, 0).len(), if asked { 2 } else { 0 });
    }
}

/// The AI plays to the end with every one of them on both sides: nothing
/// stops it, and it doesn't use one with no limit for ever.
#[test]
fn the_ai_finishes_duels_with_all_of_them() {
    let all: Vec<String> = rogue_data()
        .sigils
        .iter()
        .map(|s| s.id.clone())
        .filter(|id| ["sigils", "fusions"].iter().any(|g| {
            let path = format!("{}/scripts/rogue/{g}/activated.ygo", env!("CARGO_MANIFEST_DIR"));
            std::fs::read_to_string(path).unwrap().contains(&format!("sigil {id} {{"))
        }))
        .collect();
    assert_eq!(all.len(), 19);
    let ids: Vec<&str> = all.iter().map(String::as_str).collect();
    let mut used = 0;
    std::thread::scope(|s| {
        let duels: Vec<_> = (0..4u64)
            .map(|seed| {
                let ids = &ids;
                s.spawn(move || {
                    let db = db();
                    let decks = [db.random_deck(40, 3, seed), db.random_deck(40, 3, seed + 100)];
                    let cfg = DuelConfig { seed, sigils: [sigil_cards(ids), sigil_cards(ids)], ..Default::default() };
                    let mut d = Duel::new(db, decks, cfg).unwrap().0;
                    let mut ai = RuleAgent::load(concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/data/ai/2004.json")).unwrap();
                    let (mut steps, mut used, mut turn_steps, mut turn) = (0, 0, 0, 0);
                    while !d.is_over() && d.turn < 40 {
                        let legal = d.legal_actions();
                        let a = ai.choose(&d, &legal);
                        used += usize::from(matches!(a, Action::Activate { source, .. } if source.loc == Location::Sigil));
                        d.apply(a).unwrap();
                        turn_steps = if d.turn == turn { turn_steps + 1 } else { 0 };
                        turn = d.turn;
                        steps += 1;
                        assert!(turn_steps < 600, "seed {seed}: turn {turn} never ends ({steps} steps)");
                    }
                    used
                })
            })
            .collect();
        used = duels.into_iter().map(|h| h.join().unwrap()).sum();
    });
    println!("the AI used a sigil {used} time(s)");
}

/// No sigil has one yet: a Quick Effect answers a chain, in either turn.
#[test]
fn a_quick_effect_answers_a_chain_in_the_opponents_turn() {
    let src = r#"sigil mimicry {
        effect {
            label: "Gain 500 LP.";
            speed: quick;
            limit: once_per_turn;
            resolve: [ gain_lp($user, 500) ];
        }
    }"#;
    let mut d = crate::sigils_triggered::scripted(&["mimicry"], &[], src);
    next_turn(&mut d, Phase::Main1);
    assert_eq!(d.turn_player, 1);
    let lp = d.players[0].lp;
    d.players[1].hand = vec![RAIGEKI].into();
    place(&mut d, 0, 0, CELTIC, ATT);
    d.apply(Action::Activate { source: CardRef::hand(1, 0), targets: Vec::new() }).unwrap();
    assert!(respond(&mut d, SIGIL, |_| true));
    finish(&mut d, &[]);
    assert_eq!(d.players[0].lp, lp + 500);
    assert!(monsters(&d, 0).is_empty(), "Raigeki resolved after it");
}

#[test]
fn two_targets_are_asked_for_in_order() {
    let mut d = duel_with(&["mimicry"], &[]);
    place(&mut d, 0, 0, WORM_DRAKE, ATT);
    grave(&mut d, &[SUMMONED_SKULL]);
    let asked: Vec<String> = d.choices(SIGIL).into_iter().map(|c| c.prompt).collect();
    assert_eq!(asked, ["Choose the first target", "Choose the second target"]);
}
