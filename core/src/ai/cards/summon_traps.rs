//! Answers to a summon of theirs.

use crate::action::Action;
use crate::state::Location;

use super::super::behaviour::aim::{best_single, targeting, targets};
use super::super::behaviour::{Behaviour, Set, Verdict};
use super::super::view::View;
use super::ids;

pub const ALL: &[Behaviour] = &[
    Behaviour { name: "Torrential Tribute", cards: &[ids::TORRENTIAL_TRIBUTE], set: Set::Classic2004, activate: torrential_tribute },
    Behaviour { name: "Trap Hole", cards: &[ids::TRAP_HOLE, ids::BOTTOMLESS_TRAP_HOLE], set: Set::RogueDuelist, activate: trap_hole },
    Behaviour { name: "Acid Trap Hole", cards: &[ids::ACID_TRAP_HOLE], set: Set::RogueDuelist, activate: acid_trap_hole },
];

fn torrential_tribute(v: &View, acts: &[&Action]) -> Verdict {
    const SCORE: i32 = 190;
    // Its summon, or the chain its triggers started.
    let Some(r) = v.answering_summon() else { return Verdict::hold("no summon to answer") };
    if r.player != v.op {
        return Verdict::hold("our own summon");
    }
    let (theirs, ours) = (v.board_value(v.op), v.board_value(v.me));
    if v.monsters(v.op).len() >= 2 && theirs >= ours {
        return Verdict::first(acts, SCORE, format!("their board {theirs} >= ours {ours}"));
    }
    let big = v.t.n("torrential_threat", 4100);
    let threat = v.monsters(v.op).iter().any(|&m| v.threat(m) >= big) && theirs >= ours - 500;
    Verdict::when(threat, acts, SCORE, format!("a threat of {big}+ and boards even"), "not worth our board")
}

fn trap_hole(v: &View, acts: &[&Action]) -> Verdict {
    let Some(r) = v.answering_summon().filter(|r| r.player == v.op) else { return Verdict::hold("not their summon") };
    if v.already_answered(r) {
        return Verdict::hold("the monster is dealt with");
    }
    if !v.destroys(acts, r) {
        return Verdict::hold("it isn't destroyed by it");
    }
    let a = targeting(v, acts, r).or_else(|| acts.iter().find(|a| targets(a).is_empty()).map(|a| (*a).clone()));
    Verdict::some(a, 100, format!("destroy {}", v.name(r)), "can't target it")
}

/// Their Set monster: never one of ours.
fn acid_trap_hole(v: &View, acts: &[&Action]) -> Verdict {
    let best = best_single(v, acts, |r| {
        (r.player == v.op && r.loc == Location::Monster && !v.already_answered(r)).then(|| v.threat(r))
    });
    Verdict::some(best.map(|(_, a, _)| a), 75, "flip and destroy their Set monster", "only our own to target")
}
