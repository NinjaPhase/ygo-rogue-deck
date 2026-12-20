//! Free helper functions.

use super::*;

pub fn opponent(p: PlayerId) -> PlayerId {
    1 - p
}

/// Players covered by `c`, seen from `me`.
pub(super) fn players_for(c: Controller, me: PlayerId) -> Vec<PlayerId> {
    match c {
        Controller::You => vec![me],
        Controller::Opponent => vec![opponent(me)],
        Controller::Any => vec![me, opponent(me)],
    }
}

pub(super) fn is_field(loc: Location) -> bool {
    matches!(loc, Location::Monster | Location::SpellTrap | Location::FieldZone)
}

/// Every way to pick `k` of `items`, in order.
pub(super) fn combinations<T: Copy>(items: &[T], k: usize) -> Vec<Vec<T>> {
    if k == 0 {
        return vec![vec![]];
    }
    let mut out = Vec::new();
    for i in 0..items.len() {
        for mut rest in combinations(&items[i + 1..], k - 1) {
            rest.insert(0, items[i]);
            out.push(rest);
        }
    }
    out
}



