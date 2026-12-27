//! LP and nothing else.

use crate::action::Action;

use super::super::behaviour::{Behaviour, Set, Verdict};
use super::super::view::View;
use super::ids;

pub const ALL: &[Behaviour] = &[
    Behaviour { name: "LP Spell", cards: &[ids::RED_MEDICINE, ids::BLUE_MEDICINE, ids::GOBLINS_SECRET_REMEDY, ids::DIAN_KETO_THE_CURE_MASTER], set: Set::RogueDuelist, activate: heal },
];

fn heal(v: &View, acts: &[&Action]) -> Verdict {
    Verdict::when(v.my_lp() < 8000, acts, 40, "gain LP", "our LP is full")
}
