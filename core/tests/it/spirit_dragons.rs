//! The Dragon groups and their sigils (`docs/spirit/sigils/12_dragons.md`).

use super::*;

const SPEAR: CardId = 31553716; // Spear Dragon, WIND L4 1900/0
const LUSTER: CardId = 11091375; // Luster Dragon, WIND L4 1900/1600
const LESSER: CardId = 55444629; // Lesser Dragon, WIND L4 1200/1000
const PETIT: CardId = 75356564; // Petit Dragon, WIND L2 600/700

fn mon(p: usize, z: usize) -> CardRef {
    CardRef::monster(p, z)
}

fn st(p: usize, z: usize) -> CardRef {
    CardRef::spell_trap(p, z)
}

/// Use sigil `i` on `targets`.
fn aim(d: &mut Duel, i: usize, targets: Vec<CardRef>) {
    assert!(options_at(d, sigil(i)).contains(&targets), "{targets:?} of {:?}", options_at(d, sigil(i)));
    d.apply(Action::Activate { source: sigil(i), targets }).unwrap();
}

fn pick(d: &mut Duel, card: CardRef) {
    d.apply(Action::Pick { card }).unwrap();
}

fn turn_to(d: &mut Duel, player: usize) {
    while d.turn_player != player || d.phase != Phase::Main1 {
        let a = d.legal_actions().into_iter().find(|a| matches!(a, Action::Pass | Action::NextPhase | Action::EndTurn | Action::Answer { yes: false })).unwrap_or_else(|| d.legal_actions().remove(0));
        d.apply(a).unwrap();
    }
}

fn can_attack(d: &Duel, z: usize) -> bool {
    d.legal_actions().iter().any(|a| matches!(a, Action::Attack { attacker, .. } if *attacker == z))
}

// ------------------------------------------------------------------ Breath

#[test]
fn breath_burns_a_monster_with_no_more_def_than_the_atk() {
    let mut d = spirit(&["breath:1"], &[]);
    place(&mut d, 0, 0, SPEAR, ATT);
    place(&mut d, 0, 1, CELTIC, ATT);
    place(&mut d, 1, 0, BLUE_EYES, ATT);
    place(&mut d, 1, 1, DM, SET);
    assert!(!usable(&d, 0), "2500 DEF; one face-down");
    place(&mut d, 1, 2, SKILLED, ATT);
    place(&mut d, 1, 3, FANG, ATT);
    assert_eq!(options_at(&d, sigil(0)).len(), 2, "one at a time");
    aim(&mut d, 0, vec![mon(1, 2)]);
    run_to_pick(&mut d);
    assert_eq!(picks(&d), [SPEAR], "the Warrior is no Dragon or focus");
    pick(&mut d, mon(0, 0));
    run(&mut d);
    assert!(in_grave(&d, 1, SKILLED) && !usable(&d, 0));
    to_battle(&mut d);
    assert!(!can_attack(&d, 0) && can_attack(&d, 1));
}

/// A focus monster breathes too; one that attacked doesn't.
#[test]
fn breath_is_instead_of_an_attack() {
    let mut d = spirit(&["breath:1"], &[]);
    place(&mut d, 0, 0, SKILLED, ATT);
    place(&mut d, 1, 0, FANG, ATT);
    place(&mut d, 1, 1, FANG, ATT);
    assert!(usable(&d, 0));
    to_battle(&mut d);
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Monster(0) }).unwrap();
    run(&mut d);
    to_phase(&mut d, Phase::Main2);
    assert!(!usable(&d, 0));
}

#[test]
fn breath_two_adds_the_atk_up() {
    let mut d = spirit(&["breath:2"], &[]);
    place(&mut d, 0, 0, LESSER, ATT);
    place(&mut d, 0, 1, PETIT, ATT);
    place(&mut d, 0, 2, SPEAR, ATT);
    place(&mut d, 1, 0, BLUE_EYES, ATT);
    aim(&mut d, 0, vec![mon(1, 0)]);
    run_to_pick(&mut d);
    // 2500: 600, 1200 and 1900.
    pick(&mut d, mon(0, 1));
    assert_eq!(picks(&d), [LESSER, SPEAR]);
    pick(&mut d, mon(0, 0));
    assert_eq!(picks(&d), [SPEAR]);
    pick(&mut d, mon(0, 2));
    run(&mut d);
    assert!(in_grave(&d, 1, BLUE_EYES));
    to_battle(&mut d);
    assert!(!(0..3).any(|z| can_attack(&d, z)));
}

#[test]
fn breath_three_burns_several() {
    let mut d = spirit(&["breath:3"], &[]);
    place(&mut d, 0, 0, SPEAR, ATT);
    place(&mut d, 1, 0, FANG, ATT);
    place(&mut d, 1, 1, FANG, ATT);
    place(&mut d, 1, 2, CELTIC, ATT);
    let all = options_at(&d, sigil(0));
    // 800 + 800 is within 1900; with 1200 more it isn't.
    assert!(all.contains(&vec![mon(1, 0), mon(1, 1)]) && !all.iter().any(|t| t.contains(&mon(1, 2)) && t.len() > 1));
    aim(&mut d, 0, vec![mon(1, 0), mon(1, 1)]);
    answering(&mut d, true);
    assert_eq!(monsters(&d, 1), [CELTIC]);
}

#[test]
fn second_wind_lets_one_dragon_do_both() {
    let mut d = spirit(&["breath:1", "dragons_second_wind"], &[]);
    place(&mut d, 0, 0, SPEAR, ATT);
    place(&mut d, 1, 0, FANG, ATT);
    place(&mut d, 1, 1, FANG, ATT);
    aim(&mut d, 0, vec![mon(1, 0)]);
    answering(&mut d, true);
    to_battle(&mut d);
    assert!(can_attack(&d, 0));
    // The other way round.
    let mut d = spirit(&["breath:1", "dragons_second_wind"], &[]);
    place(&mut d, 0, 0, LUSTER, ATT);
    place(&mut d, 0, 1, SKILLED, ATT);
    place(&mut d, 1, 0, FANG, ATT);
    place(&mut d, 1, 1, FANG, ATT);
    to_battle(&mut d);
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Monster(0) }).unwrap();
    run(&mut d);
    to_phase(&mut d, Phase::Main2);
    aim(&mut d, 0, vec![mon(1, 1)]);
    run_to_pick(&mut d);
    assert_eq!(picks(&d), [LUSTER, SKILLED]);
}

#[test]
fn held_breath_doubles_after_a_turn_of_rest() {
    let mut d = spirit(&["breath:1", "held_breath"], &[]);
    d.players[1].deck = vec![FANG; 30].into();
    place(&mut d, 0, 0, LESSER, ATT);
    place(&mut d, 1, 0, DM, Position::FaceUpDefense);
    assert!(!usable(&d, 0), "2100 DEF");
    turn_to(&mut d, 1);
    turn_to(&mut d, 0);
    assert!(usable(&d, 0), "2400");
}

#[test]
fn smoke_ring_covers_a_dragon_that_did_not_attack() {
    for attacks in [false, true] {
        let mut d = spirit(&["smoke_ring"], &[]);
        d.players[0].lp = 50_000;
        place(&mut d, 0, 0, LUSTER, ATT);
        place(&mut d, 1, 0, BLUE_EYES, ATT);
        place(&mut d, 1, 1, FANG, ATT);
        to_battle(&mut d);
        if attacks {
            d.apply(Action::Attack { attacker: 0, target: AttackTarget::Monster(1) }).unwrap();
            run(&mut d);
        }
        turn_to(&mut d, 1);
        to_battle(&mut d);
        d.apply(Action::Attack { attacker: 0, target: AttackTarget::Monster(0) }).unwrap();
        run(&mut d);
        assert_eq!(in_grave(&d, 0, LUSTER), attacks);
    }
}

// --------------------------------------------------------------- Backdraft

/// Player 0's Luster Dragon destroys the monster in zone 2 by battle, a Set
/// card in each of player 1's Spell & Trap Zones `sets`.
fn burnt_by_battle(ids: &[&str], sets: &[usize]) -> Duel {
    let mut d = spirit(ids, &[]);
    d.players[1].lp = 50_000;
    place(&mut d, 0, 0, LUSTER, ATT);
    place(&mut d, 1, 2, FANG, ATT);
    for &z in sets {
        set_trap(&mut d, 1, z, JAR);
    }
    to_battle(&mut d);
    d.apply(Action::Attack { attacker: 0, target: AttackTarget::Monster(2) }).unwrap();
    answering(&mut d, true);
    d
}

fn sets_left(d: &Duel) -> Vec<usize> {
    (0..5).filter(|&z| d.players[1].spell_traps[z].is_some()).collect()
}

#[test]
fn backdraft_reaches_the_card_behind() {
    assert_eq!(sets_left(&burnt_by_battle(&["backdraft:1"], &[1, 2, 4])), [1, 4]);
    assert_eq!(sets_left(&burnt_by_battle(&["backdraft:1"], &[1])), [1], "nothing behind it");
    assert_eq!(sets_left(&burnt_by_battle(&["backdraft:2"], &[1, 2, 3, 4])), [4]);
}

#[test]
fn backdraft_three_closes_the_zones_till_their_turn_ends() {
    let mut d = burnt_by_battle(&["backdraft:3"], &[1, 2, 4]);
    d.players[1].deck = vec![FANG; 30].into();
    assert_eq!((sets_left(&d), d.closed_zones(1)), (vec![4], [0, 0b110]));
    assert_eq!(d.players[1].free_spell_trap_zones(), 2);
    turn_to(&mut d, 1);
    assert_eq!(d.players[1].free_spell_trap_zones(), 2);
    turn_to(&mut d, 0);
    assert_eq!((d.players[1].free_spell_trap_zones(), d.closed_zones(1)), (4, [0, 0]));
}

/// Breath III: the player says which of the monsters it is behind. Scorch
/// Mark closes both zones.
#[test]
fn breath_and_backdraft_and_scorch_mark() {
    let mut d = spirit(&["breath:3", "backdraft:1", "scorch_mark"], &[]);
    place(&mut d, 0, 0, SPEAR, ATT);
    place(&mut d, 1, 0, FANG, ATT);
    place(&mut d, 1, 3, FANG, ATT);
    set_trap(&mut d, 1, 0, JAR);
    set_trap(&mut d, 1, 3, JAR);
    aim(&mut d, 0, vec![mon(1, 0), mon(1, 3)]);
    loop {
        match d.prompt().kind {
            PromptKind::Declare { .. } => break,
            PromptKind::Ask { .. } => d.apply(Action::Answer { yes: true }).unwrap(),
            PromptKind::Window { .. } => d.apply(Action::Pass).unwrap(),
            _ => {
                let a = d.legal_actions().remove(0);
                d.apply(a).unwrap()
            }
        };
    }
    assert_eq!(d.closed_zones(1), [0b1001, 0]);
    d.apply(Action::Declare { index: 1 }).unwrap();
    run(&mut d);
    assert_eq!(sets_left(&d), [0]);
    assert!(!d.players[1].monster_zone_free(0) && d.players[1].monster_zone_free(1));
}

#[test]
fn chimney_and_where_cards_go() {
    let mut d = spirit(&["chimney"], &[]);
    place(&mut d, 1, 3, CELTIC, ATT);
    place(&mut d, 1, 0, CELTIC, ATT);
    set_trap(&mut d, 1, 0, JAR);
    place(&mut d, 0, 0, CELTIC, ATT);
    assert_eq!([mon(1, 3), mon(1, 0), mon(0, 0)].map(|r| d.def(r)), [800, 1200, 1200]);
    turn_to(&mut d, 1);
    assert_eq!(d.players[1].free_spell_trap_zone(), Some(3), "behind a monster");
    assert_eq!(d.players[0].free_spell_trap_zone(), Some(2));
}

#[test]
fn fire_blanket_smothers_the_card_behind() {
    const MIRROR_FORCE: CardId = 44095762;
    for (mine, zone, could) in [(LUSTER, 0, false), (LUSTER, 1, true), (CELTIC, 0, true)] {
        let mut d = spirit(&["fire_blanket"], &[]);
        place(&mut d, 0, 0, mine, ATT);
        place(&mut d, 1, 0, FANG, ATT);
        set_trap(&mut d, 1, zone, MIRROR_FORCE);
        to_battle(&mut d);
        d.apply(Action::Attack { attacker: 0, target: AttackTarget::Monster(0) }).unwrap();
        assert_eq!(respond(&mut d, st(1, zone), |_| true), could);
    }
}

#[test]
fn crosswind_moves_a_card() {
    let mut d = spirit(&["crosswind"], &[]);
    set_trap(&mut d, 1, 0, JAR);
    aim(&mut d, 0, vec![st(1, 0)]);
    while !matches!(d.prompt().kind, PromptKind::Declare { .. }) {
        d.apply(Action::Pass).unwrap();
    }
    assert_eq!(d.legal_actions().len(), 4);
    d.apply(Action::Declare { index: 3 }).unwrap();
    run(&mut d);
    assert_eq!(sets_left(&d), [4]);
    let mut d = spirit(&["crosswind"], &[]);
    (0..5).for_each(|z| set_trap(&mut d, 1, z, JAR));
    assert!(!usable(&d, 0), "nowhere to go");
}

// ------------------------------------------------- the sigils that stand alone

#[test]
fn searchlight_shows_a_monster_without_its_flip_effect() {
    let mut d = spirit(&["searchlight"], &[]);
    place(&mut d, 1, 0, EATER, SET);
    place(&mut d, 0, 0, FANG, ATT);
    use_sigil(&mut d, 0);
    answering(&mut d, true);
    assert_eq!(d.players[1].monsters[0].as_ref().unwrap().position, Position::FaceUpDefense);
    assert_eq!(monsters(&d, 0), [FANG]);
}

#[test]
fn jousting_lance_needs_an_equipped_dragon() {
    for (mine, equipped, damage) in [(LUSTER, true, 2100), (LUSTER, false, 0), (CELTIC, true, 0)] {
        let mut d = battled(&["jousting_lance"], mine, FANG, Position::FaceUpDefense, |d| {
            d.players[1].lp = 50_000;
            if equipped {
                equip(d, 0, 0, AXE, mon(0, 0));
            }
        });
        run(&mut d);
        assert_eq!(50_000 - d.players[1].lp, damage);
    }
}

#[test]
fn warm_nest_finds_a_smaller_dragon() {
    let mut d = spirit(&["warm_nest"], &[]);
    deck_has(&mut d, &[LESSER, PETIT, BLUE_EYES]);
    place(&mut d, 0, 0, LUSTER, ATT);
    d.turn_player = 0;
    d.players[0].hand = vec![DARK_HOLE].into();
    cast_and_pick(&mut d, DARK_HOLE);
    assert_eq!(picks(&d), [PETIT], "lower than Level 4");
}

fn cast_and_pick(d: &mut Duel, id: CardId) {
    activate(d, id, vec![]);
    until_asked(d);
}

/// Pass the windows and say yes, until something else is asked.
fn until_asked(d: &mut Duel) {
    loop {
        match d.prompt().kind {
            PromptKind::Window { .. } => d.apply(Action::Pass).unwrap(),
            PromptKind::Ask { .. } => d.apply(Action::Answer { yes: true }).unwrap(),
            PromptKind::ChooseTargets { source } => d.apply(Action::Activate { source, targets: vec![] }).unwrap(),
            _ => return,
        };
    }
}

#[test]
fn the_whistles_find_a_dragon_of_their_levels() {
    const KIRYU: CardId = 84814897;
    let deck = [LESSER, PETIT, KIRYU, BLUE_EYES, CELTIC, DM];
    for (id, found) in [("bronze_dragon_whistle", vec![PETIT, LESSER]), ("silver_dragon_whistle", vec![KIRYU]), ("gold_dragon_whistle", vec![BLUE_EYES])] {
        let mut d = new_duel(&[id], &deck);
        until_asked(&mut d);
        let mut seen = picks(&d);
        seen.retain(|c| deck.contains(c));
        // Some may be in the opening hand already.
        assert!(seen.iter().all(|c| found.contains(c)), "{id}: {seen:?}");
        assert!(seen.len() + d.players[0].hand.iter().filter(|c| found.contains(c)).count() == found.len(), "{id}: {seen:?} {:?}", d.prompt());
    }
}

#[test]
fn gilded_scale_strengthens_dragons() {
    let mut d = spirit(&["gilded_scale"], &[]);
    place(&mut d, 0, 0, SPEAR, ATT);
    place(&mut d, 0, 1, CELTIC, ATT);
    place(&mut d, 1, 0, SPEAR, ATT);
    assert_eq!([mon(0, 0), mon(0, 1), mon(1, 0)].map(|r| (d.atk(r), d.def(r))), [(2100, 200), (1400, 1200), (1900, 0)]);
}
