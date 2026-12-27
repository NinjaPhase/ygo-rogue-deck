//! Monsters and Spells back from a GY.

use crate::CardId;
use crate::action::Action;
use crate::card::CardKind;
use crate::phase::Phase;
use crate::state::PlayerId;

use super::super::behaviour::aim::best_revive;
use super::super::behaviour::{Behaviour, Set, Verdict};
use super::super::view::View;
use super::ids;

pub const ALL: &[Behaviour] = &[
    Behaviour { name: "Monster Reborn", cards: &[ids::MONSTER_REBORN], set: Set::Classic2004, activate: monster_reborn },
    Behaviour { name: "Premature Burial", cards: &[ids::PREMATURE_BURIAL], set: Set::Classic2004, activate: premature_burial },
    Behaviour { name: "Call of the Haunted", cards: &[ids::CALL_OF_THE_HAUNTED], set: Set::Classic2004, activate: call_of_the_haunted },
    Behaviour { name: "The Shallow Grave", cards: &[ids::THE_SHALLOW_GRAVE], set: Set::RogueDuelist, activate: shallow_grave },
    Behaviour {
        name: "Return from the Different Dimension",
        cards: &[ids::RETURN_FROM_THE_DIFFERENT_DIMENSION],
        set: Set::RogueDuelist,
        activate: different_dimension,
    },
    Behaviour { name: "Graverobber", cards: &[ids::GRAVEROBBER], set: Set::RogueDuelist, activate: graverobber },
];

/// Half our LP for monsters that are banished again in the End Phase: only
/// for the damage they do this turn, if that wins or is more than it costs.
fn different_dimension(v: &View, acts: &[&Action]) -> Verdict {
    if !v.our_turn() || v.phase() != Phase::Main1 {
        return Verdict::hold("they'd be gone before they attack");
    }
    let Some(a) = acts.first() else { return Verdict::hold("not legal") };
    let more = v.after(a, |then| then.planned_damage(&[], &[])).unwrap_or(0);
    let gained = more - v.planned_damage(&[], &[]);
    let worth = gained > 0 && (more >= v.their_lp() || gained > v.my_lp() / 2);
    Verdict::when(worth, acts, 90, format!("{gained} more damage"), "not worth half our LP")
}

fn monster_reborn(v: &View, acts: &[&Action]) -> Verdict {
    match best_revive(v, acts, false, true) {
        Some((a, value)) => Verdict::play(a, 143, format!("revive value {value}")),
        None => Verdict::hold("nothing to revive"),
    }
}

fn premature_burial(v: &View, acts: &[&Action]) -> Verdict {
    if v.my_lp() <= v.t.n("premature_burial_lp", 800) {
        return Verdict::hold("too little LP");
    }
    match best_revive(v, acts, true, true) {
        Some((a, value)) if value >= v.t.n("premature_burial_value", 2600) => Verdict::play(a, 142, format!("revive value {value}")),
        _ => Verdict::hold("nothing worth 800 LP"),
    }
}

fn call_of_the_haunted(v: &View, acts: &[&Action]) -> Verdict {
    let Some((a, value)) = best_revive(v, acts, true, true) else { return Verdict::hold("nothing to revive") };
    if v.our_turn() {
        return Verdict::hold("saved for their turn");
    }
    let threatened = v.attack_total(v.op) >= v.my_lp() || v.all_enemy_better(true);
    if !threatened && !(v.phase() == Phase::End && value >= v.t.n("call_end_phase_value", 3000)) {
        return Verdict::hold("not needed yet");
    }
    Verdict::play(a, 175, format!("revive value {value}: {}", if threatened { "under attack" } else { "End Phase" }))
}

/// Both players get one back: only when ours is clearly better.
fn shallow_grave(v: &View, acts: &[&Action]) -> Verdict {
    let best = |p: PlayerId| {
        v.grave(p).iter().filter_map(|&id| v.card(id)).filter(|c| c.is_monster()).map(|c| c.atk.max(c.def)).max().unwrap_or(0)
    };
    let (ours, theirs) = (best(v.me), best(v.op));
    if ours < theirs + 500 {
        return Verdict::hold(format!("ours {ours}, theirs {theirs}"));
    }
    match best_revive(v, acts, true, false) {
        Some((a, value)) => Verdict::play(a, 90, format!("revive value {value}")),
        None => Verdict::first(acts, 90, format!("ours {ours}, theirs {theirs}")),
    }
}

/// Whether we'd get something out of this Spell this turn. It costs 2000 LP,
/// so only the ones that do a lot.
fn spell_now(v: &View, id: CardId) -> bool {
    let theirs = v.monsters(v.op).len();
    match id {
        ids::RAIGEKI => theirs >= 2 || v.one_enemy_better(false),
        ids::DARK_HOLE => v.board_value(v.op) > v.board_value(v.me) + 1800,
        ids::CHANGE_OF_HEART | ids::SNATCH_STEAL => v.opens_lethal(&v.monsters(v.op), &[]) || v.one_enemy_better(false),
        ids::HARPIES_FEATHER_DUSTER => v.spells(v.op).len() >= 2,
        ids::POT_OF_GREED | ids::GRACEFUL_CHARITY => v.deck_len(v.me) > 5,
        ids::MONSTER_REBORN => v.monsters(v.me).is_empty(),
        _ => false,
    }
}

fn graverobber(v: &View, acts: &[&Action]) -> Verdict {
    if !v.our_turn() || v.phase() != Phase::Main1 {
        return Verdict::hold("saved for our Main Phase");
    }
    if v.my_lp() <= v.t.n("graverobber_lp", 3000) {
        return Verdict::hold("2000 damage is too risky");
    }
    let found = v.grave(v.op).iter().copied().find(|&id| v.is_kind(id, CardKind::Spell) && spell_now(v, id));
    let name = found.and_then(|id| v.card(id)).map_or("", |c| &c.name);
    Verdict::when(found.is_some(), acts, 80, format!("borrow {name}"), "no Spell worth 2000 LP")
}
