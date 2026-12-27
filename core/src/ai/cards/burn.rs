//! Effect damage.

use crate::action::Action;
use crate::card::Subtype;
use crate::phase::Phase;

use super::super::behaviour::aim::use_or_lose;
use super::super::behaviour::{Behaviour, Set, Verdict};
use super::super::view::View;
use super::ids;

pub const ALL: &[Behaviour] = &[
    Behaviour { name: "Just Desserts", cards: &[ids::JUST_DESSERTS], set: Set::RogueDuelist, activate: just_desserts },
    Behaviour { name: "Ceasefire", cards: &[ids::CEASEFIRE], set: Set::RogueDuelist, activate: ceasefire },
];

/// `damage` now: to win, before the card is lost, or once it is `enough`.
fn burn(v: &View, acts: &[&Action], damage: i32, enough: bool) -> Verdict {
    if damage >= v.their_lp() {
        return Verdict::first(acts, 198, format!("{damage} damage wins"));
    }
    if damage > 0 && use_or_lose(v, acts) {
        return Verdict::first(acts, 95, format!("about to be destroyed: {damage} damage"));
    }
    Verdict::when(enough, acts, 80, format!("{damage} damage"), "more damage later")
}

/// In their turn it waits for the Battle Phase, after they have summoned.
fn just_desserts(v: &View, acts: &[&Action]) -> Verdict {
    let n = v.monsters(v.op).len() as i32;
    let time = v.our_turn() || !matches!(v.phase(), Phase::Draw | Phase::Standby | Phase::Main1);
    burn(v, acts, 500 * n, n >= 2 && time)
}

/// Counts the Effect Monsters we can see.
fn ceasefire(v: &View, acts: &[&Action]) -> Verdict {
    let effect = |r| v.known(r).is_some_and(|c| c.subtypes.contains(&Subtype::Effect));
    let n = [v.me, v.op].into_iter().flat_map(|p| v.monsters(p)).filter(|&r| effect(r)).count() as i32;
    burn(v, acts, 500 * n, n >= 2)
}
