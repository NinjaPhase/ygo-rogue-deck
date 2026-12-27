//! Their hand.

use crate::action::Action;

use super::super::behaviour::{Behaviour, Set, Verdict};
use super::super::view::View;
use super::ids;

pub const ALL: &[Behaviour] = &[
    Behaviour { name: "Delinquent Duo", cards: &[ids::DELINQUENT_DUO], set: Set::Classic2004, activate: delinquent_duo },
    Behaviour { name: "The Forceful Sentry", cards: &[ids::FORCEFUL_SENTRY], set: Set::Classic2004, activate: forceful_sentry },
    Behaviour { name: "Confiscation", cards: &[ids::CONFISCATION], set: Set::Classic2004, activate: confiscation },
];

fn delinquent_duo(v: &View, acts: &[&Action]) -> Verdict {
    let hand = v.their_hand_len();
    let ok = v.my_lp() > v.t.n("hand_spell_lp", 1000) && hand >= 2;
    Verdict::when(ok, acts, 137, format!("they hold {hand}"), "too few cards, or too little LP")
}

fn forceful_sentry(_: &View, acts: &[&Action]) -> Verdict {
    Verdict::first(acts, 136, "free card")
}

fn confiscation(v: &View, acts: &[&Action]) -> Verdict {
    let hand = v.their_hand_len();
    let ok = v.my_lp() > v.t.n("hand_spell_lp", 1000) && hand > 0;
    Verdict::when(ok, acts, 135, format!("they hold {hand}"), "no cards, or too little LP")
}
