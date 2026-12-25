//! Taking, swapping and turning monsters.

use crate::action::Action;
use crate::phase::Phase;
use crate::state::Location;

use super::super::behaviour::aim::{best_single, targeting};
use super::super::behaviour::{Behaviour, Set, Verdict};
use super::super::view::View;
use super::ids;

pub const ALL: &[Behaviour] = &[
    Behaviour { name: "Change of Heart", cards: &[ids::CHANGE_OF_HEART], set: Set::Classic2004, activate: change_of_heart },
    Behaviour { name: "Snatch Steal", cards: &[ids::SNATCH_STEAL], set: Set::Classic2004, activate: snatch_steal },
    Behaviour { name: "Book of Moon", cards: &[ids::BOOK_OF_MOON], set: Set::Classic2004, activate: book_of_moon },
    Behaviour { name: "Enemy Controller", cards: &[ids::ENEMY_CONTROLLER], set: Set::RogueDuelist, activate: enemy_controller },
    Behaviour { name: "Creature Swap", cards: &[ids::CREATURE_SWAP], set: Set::RogueDuelist, activate: creature_swap },
];

fn take_best_enemy(v: &View, acts: &[&Action], score: i32) -> Verdict {
    let Some(t) = v.monsters(v.op).into_iter().max_by_key(|&r| v.threat(r)) else { return Verdict::hold("no monsters") };
    Verdict::some(targeting(v, acts, t), score, format!("take {}", v.name(t)), "can't target their best")
}

fn change_of_heart(v: &View, acts: &[&Action]) -> Verdict {
    take_best_enemy(v, acts, 145)
}

fn snatch_steal(v: &View, acts: &[&Action]) -> Verdict {
    take_best_enemy(v, acts, 144)
}

fn book_of_moon(v: &View, acts: &[&Action]) -> Verdict {
    const SCORE: i32 = 180;
    // Turned face-down, it attacks no more.
    if let Some(b) = v.their_attack()
        && v.their_attack_outcome().is_some_and(|h| h.damage >= v.my_lp())
        && !v.already_answered(b.attacker)
    {
        return Verdict::some(targeting(v, acts, b.attacker), 190, "stop a lethal attack", "can't target the attacker");
    }
    if !v.our_turn()
        && let Some(b) = v.their_attack()
        && let Some(defender) = b.defender
        && v.face_up(defender)
        && v.atk(b.attacker) >= v.atk(defender)
    {
        return Verdict::some(targeting(v, acts, b.attacker), SCORE, "save our monster", "can't target the attacker");
    }
    let best = v.monsters(v.op).into_iter().filter(|&r| v.face_up(r)).max_by_key(|&r| v.threat(r));
    let Some(t) = best else { return Verdict::hold("no face-up monster of theirs") };
    if v.threat(t) < v.t.n("book_of_moon_threat", 3400) {
        return Verdict::hold("no threat worth it");
    }
    Verdict::some(targeting(v, acts, t), SCORE, format!("flip {}", v.name(t)), "can't target it")
}

/// Their attacker to Defense Position, which stops its attack; in our turn a
/// monster we can only beat in its other position.
fn enemy_controller(v: &View, acts: &[&Action]) -> Verdict {
    if let Some(b) = v.their_attack() {
        if v.already_answered(b.attacker) || !v.attack_hurts() {
            return Verdict::hold("the attack does little");
        }
        return Verdict::some(targeting(v, acts, b.attacker), 96, format!("stop {}", v.name(b.attacker)), "can't target the attacker");
    }
    if !v.our_turn() || v.phase() != Phase::Main1 {
        return Verdict::hold("saved for an attack");
    }
    let best = v.attackers_left(v.me).into_iter().map(|r| v.atk(r)).max().unwrap_or(0);
    let opened = best_single(v, acts, |r| {
        let theirs = r.player == v.op && r.loc == Location::Monster && v.face_up(r);
        let turned = if v.is_attack(r) { v.def(r) } else { v.atk(r) };
        (theirs && best > turned && best <= v.power(r)).then(|| v.threat(r))
    });
    match opened {
        Some((r, a, _)) => Verdict::play(a, 90, format!("turn {} so we can beat it", v.name(r))),
        None => Verdict::hold("saved for an attack"),
    }
}

/// Each player gives the monster they choose, so they give their worst.
fn creature_swap(v: &View, acts: &[&Action]) -> Verdict {
    let give = v.monsters(v.me).into_iter().map(|r| v.monster_value(r)).min();
    let take = v.monsters(v.op).into_iter().map(|r| if v.face_up(r) { v.monster_value(r) } else { 0 }).min();
    let (Some(give), Some(take)) = (give, take) else { return Verdict::hold("a side has no monster") };
    Verdict::when(give + 400 < take, acts, 102, format!("give {give} for {take}"), "we'd give more than we get")
}
