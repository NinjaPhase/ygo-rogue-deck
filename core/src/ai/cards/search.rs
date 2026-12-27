//! Adding cards from the Deck.

use crate::action::Action;
use crate::card::{CardData, Subtype};

use super::super::behaviour::{Behaviour, Set, Verdict};
use super::super::view::View;
use super::ids;

pub const ALL: &[Behaviour] = &[
    Behaviour { name: "Terraforming", cards: &[ids::TERRAFORMING], set: Set::RogueDuelist, activate: terraforming },
    Behaviour { name: "Reinforcement of the Army", cards: &[ids::REINFORCEMENT_OF_THE_ARMY], set: Set::RogueDuelist, activate: reinforcement_of_the_army },
];

/// Not with a Field Spell already up or in hand.
fn terraforming(v: &View, acts: &[&Action]) -> Verdict {
    let field = |c: &CardData| c.subtypes.contains(&Subtype::Field);
    let have = v.hand().iter().filter_map(|&id| v.card(id)).any(field)
        || v.spells(v.me).into_iter().filter(|&r| v.face_up(r)).filter_map(|r| v.known(r)).any(field);
    Verdict::when(!have, acts, 80, "find a Field Spell", "we have one")
}

fn reinforcement_of_the_army(v: &View, acts: &[&Action]) -> Verdict {
    let warrior = |c: &CardData| c.level <= 4 && c.race.as_deref().is_some_and(|r| r.eq_ignore_ascii_case("warrior"));
    let found = v.my_deck().iter().filter_map(|&id| v.card(id)).any(warrior);
    Verdict::when(found, acts, 85, "find a Warrior", "no Warrior left")
}
