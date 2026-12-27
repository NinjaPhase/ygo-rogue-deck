//! Drawing cards.

use crate::action::Action;
use crate::phase::Phase;

use super::super::behaviour::aim::use_or_lose;
use super::super::behaviour::{Behaviour, Set, Verdict};
use super::super::view::View;
use super::ids;

pub const ALL: &[Behaviour] = &[
    Behaviour { name: "Pot of Greed", cards: &[ids::POT_OF_GREED], set: Set::Classic2004, activate: pot_of_greed },
    Behaviour { name: "Graceful Charity", cards: &[ids::GRACEFUL_CHARITY], set: Set::Classic2004, activate: graceful_charity },
    Behaviour { name: "Upstart Goblin", cards: &[ids::UPSTART_GOBLIN], set: Set::RogueDuelist, activate: upstart_goblin },
    Behaviour { name: "Jar of Greed", cards: &[ids::JAR_OF_GREED], set: Set::RogueDuelist, activate: jar_of_greed },
    Behaviour { name: "Card Destruction", cards: &[ids::CARD_DESTRUCTION], set: Set::RogueDuelist, activate: card_destruction },
];

fn pot_of_greed(_: &View, acts: &[&Action]) -> Verdict {
    Verdict::first(acts, 139, "free card")
}

fn graceful_charity(_: &View, acts: &[&Action]) -> Verdict {
    Verdict::first(acts, 138, "free card")
}

fn upstart_goblin(v: &View, acts: &[&Action]) -> Verdict {
    Verdict::when(v.deck_len(v.me) > 3, acts, 95, "draw 1", "our Deck is running out")
}

/// Set, it is bait for their removal: drawn in answer to it, in their End
/// Phase, or in our turn.
fn jar_of_greed(v: &View, acts: &[&Action]) -> Verdict {
    if v.deck_len(v.me) <= 3 {
        return Verdict::hold("our Deck is running out");
    }
    if use_or_lose(v, acts) {
        return Verdict::first(acts, 95, "about to be destroyed");
    }
    Verdict::when(v.our_turn() || v.phase() == Phase::End, acts, 94, "draw 1", "bait until their End Phase")
}

/// For a hand we can't use, or when they can't draw as many as they must.
fn card_destruction(v: &View, acts: &[&Action]) -> Verdict {
    let theirs = v.their_hand_len();
    let rest: Vec<_> = v.hand().iter().filter(|&&id| id != ids::CARD_DESTRUCTION).filter_map(|&id| v.card(id)).collect();
    if theirs > v.deck_len(v.op) {
        return Verdict::first(acts, 190, "they deck out");
    }
    let tributes = v.monsters(v.me).len();
    let dead = |c: &crate::card::CardData| c.is_monster() && c.level > 4 && (c.level as usize - 3) / 2 > tributes;
    let ok = rest.len() >= 2 && rest.len() >= theirs && rest.iter().all(|c| dead(c)) && v.deck_len(v.me) > rest.len() + 3;
    Verdict::when(ok, acts, 75, format!("{} cards we can't use", rest.len()), "our hand is worth keeping")
}
