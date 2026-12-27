//! Keeping them from attacking.

use crate::CardId;
use crate::action::Action;
use crate::phase::Phase;
use crate::state::CardRef;

use super::super::behaviour::aim::use_or_lose;
use super::super::behaviour::{Behaviour, Set, Verdict};
use super::super::view::View;
use super::ids;

pub const ALL: &[Behaviour] = &[
    Behaviour { name: "Swords of Revealing Light", cards: &[ids::SWORDS_OF_REVEALING_LIGHT], set: Set::RogueDuelist, activate: swords_of_revealing_light },
    Behaviour { name: "Nightmare's Steelcage", cards: &[ids::NIGHTMARES_STEELCAGE], set: Set::RogueDuelist, activate: nightmares_steelcage },
    Behaviour { name: "Level lock", cards: &[ids::GRAVITY_BIND, ids::LEVEL_LIMIT_AREA_B], set: Set::RogueDuelist, activate: level_lock },
    Behaviour { name: "Messenger of Peace", cards: &[ids::MESSENGER_OF_PEACE], set: Set::RogueDuelist, activate: messenger_of_peace },
    Behaviour { name: "Scapegoat", cards: &[ids::SCAPEGOAT], set: Set::RogueDuelist, activate: scapegoat },
];

/// Cards that already keep them from attacking.
const LOCKS: &[CardId] = &[
    ids::SWORDS_OF_REVEALING_LIGHT,
    ids::NIGHTMARES_STEELCAGE,
    ids::GRAVITY_BIND,
    ids::LEVEL_LIMIT_AREA_B,
    ids::MESSENGER_OF_PEACE,
];

fn locked(v: &View) -> bool {
    LOCKS.iter().any(|&id| v.controls(v.me, id))
}

fn swords_of_revealing_light(v: &View, acts: &[&Action]) -> Verdict {
    if locked(v) {
        return Verdict::hold("they can't attack already");
    }
    if v.monsters(v.op).is_empty() {
        return Verdict::hold("no monsters to stop");
    }
    // Behind, or after our own attacks.
    Verdict::when(v.in_danger() || v.phase() == Phase::Main2, acts, 70, "no attacks for 3 turns", "we're ahead")
}

/// It stops us too.
fn nightmares_steelcage(v: &View, acts: &[&Action]) -> Verdict {
    Verdict::when(v.in_danger() && !locked(v), acts, 70, "no attacks for 2 turns", "we'd rather attack")
}

/// A lasting lock is worth it when it stops one of their monsters and none
/// of ours (`stops`).
fn lock(v: &View, acts: &[&Action], stops: impl Fn(CardRef) -> bool) -> Verdict {
    if locked(v) {
        return Verdict::hold("they can't attack already");
    }
    let theirs = v.monsters(v.op).into_iter().any(|r| v.face_up(r) && stops(r));
    let ours = v.monsters(v.me).into_iter().any(&stops);
    Verdict::when(theirs && !ours, acts, 75, "stops theirs, not ours", "it wouldn't favour us")
}

fn level_lock(v: &View, acts: &[&Action]) -> Verdict {
    lock(v, acts, |r| v.known(r).is_some_and(|c| c.level >= 4))
}

fn messenger_of_peace(v: &View, acts: &[&Action]) -> Verdict {
    lock(v, acts, |r| v.atk(r) >= 1500)
}

/// Four walls when they attack an empty field. It keeps us from summoning,
/// so never in our turn.
fn scapegoat(v: &View, acts: &[&Action]) -> Verdict {
    if v.our_turn() {
        return Verdict::hold("it would stop our summons");
    }
    if use_or_lose(v, acts) {
        return Verdict::first(acts, 95, "about to be destroyed");
    }
    let bare = v.monsters(v.me).len() <= 1;
    Verdict::when(bare && (v.attack_hurts() || v.their_attack().is_some() && v.in_danger()), acts, 90, "4 walls", "not needed yet")
}
