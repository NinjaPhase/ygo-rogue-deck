//! Destroying Spells and Traps.

use crate::action::Action;
use crate::card::{CardKind, Subtype};
use crate::phase::Phase;
use crate::state::{CardRef, Location};

use super::super::behaviour::aim::{Choice, best_single, targeting, use_or_lose};
use super::super::behaviour::{Behaviour, Set, Verdict};
use super::super::view::View;
use super::ids;

pub const ALL: &[Behaviour] = &[
    Behaviour { name: "Mystical Space Typhoon", cards: &[ids::MYSTICAL_SPACE_TYPHOON], set: Set::Classic2004, activate: mystical_space_typhoon },
    Behaviour { name: "Harpie's Feather Duster", cards: &[ids::HARPIES_FEATHER_DUSTER], set: Set::Classic2004, activate: feather_duster },
    Behaviour { name: "Heavy Storm", cards: &[ids::HEAVY_STORM], set: Set::Classic2004, activate: heavy_storm },
    Behaviour { name: "Dust Tornado", cards: &[ids::DUST_TORNADO], set: Set::RogueDuelist, activate: dust_tornado },
    Behaviour { name: "De-Spell", cards: &[ids::DE_SPELL], set: Set::RogueDuelist, activate: de_spell },
    Behaviour { name: "Remove Trap", cards: &[ids::REMOVE_TRAP], set: Set::RogueDuelist, activate: remove_trap },
    Behaviour { name: "Stamping Destruction", cards: &[ids::STAMPING_DESTRUCTION], set: Set::RogueDuelist, activate: stamping_destruction },
    Behaviour { name: "Dark Magic Attack", cards: &[ids::DARK_MAGIC_ATTACK], set: Set::RogueDuelist, activate: dark_magic_attack },
    Behaviour { name: "Giant Trunade", cards: &[ids::GIANT_TRUNADE], set: Set::RogueDuelist, activate: giant_trunade },
];

/// A card that stays on the field: destroying it stops its effect.
fn lasting(v: &View, r: CardRef) -> bool {
    v.known(r).is_some_and(|c| c.subtypes.iter().any(|s| matches!(s, Subtype::Continuous | Subtype::Equip | Subtype::Field)))
}

fn mystical_space_typhoon(v: &View, acts: &[&Action]) -> Verdict {
    if v.chain().iter().any(|l| l.card == ids::MYSTICAL_SPACE_TYPHOON) {
        return Verdict::hold("one is on the chain already");
    }
    let mut spells = v.spells(v.op).into_iter().filter(|&r| !v.leaves_after_resolving(r));
    let pick = if v.our_turn() { spells.find(|&r| !v.face_up(r)) } else { spells.find(|&r| lasting(v, r)) };
    let Some(r) = pick else { return Verdict::hold("nothing worth destroying now") };
    Verdict::some(targeting(v, acts, r), 170, format!("destroy {}", v.name(r)), "can't target it")
}

fn feather_duster(v: &View, acts: &[&Action]) -> Verdict {
    const SCORE: i32 = 165;
    let spells = v.spells(v.op);
    if spells.len() >= 2 {
        return Verdict::first(acts, SCORE, format!("{} of their spells/traps", spells.len()));
    }
    let need = v.t.n("feather_duster_threat", 3200);
    let threat = spells.iter().any(|&r| v.face_up(r) && v.spell_threat(r) >= need);
    Verdict::when(threat, acts, SCORE, "a face-up threat", "too few to be worth it")
}

fn heavy_storm(v: &View, acts: &[&Action]) -> Verdict {
    const SCORE: i32 = 160;
    let (theirs, ours) = (v.spells(v.op), v.spells(v.me).len());
    if theirs.is_empty() {
        return Verdict::hold("they have none");
    }
    if theirs.len() >= ours + 2 {
        return Verdict::first(acts, SCORE, format!("{} of theirs vs {ours} of ours", theirs.len()));
    }
    let ahead = theirs.len() > ours && theirs.iter().any(|&r| v.face_up(r));
    Verdict::when(ahead, acts, SCORE, "more of theirs, one face-up", "it would cost us as much")
}

/// The best Spell/Trap of theirs that isn't leaving by itself, of those
/// `ok` allows.
fn best_of_theirs(v: &View, acts: &[&Action], ok: impl Fn(CardRef) -> bool) -> Choice {
    let best = best_single(v, acts, |r| {
        let theirs = r.player == v.op && r.loc != Location::Monster;
        (theirs && !v.leaves_after_resolving(r) && !v.already_answered(r) && ok(r)).then(|| v.spell_threat(r))
    });
    best.map(|(r, a, _)| (a, format!("destroy {}", v.name(r))))
}

fn play(found: Choice, score: i32, not: &str) -> Verdict {
    match found {
        Some((a, why)) => Verdict::play(a, score, why),
        None => Verdict::hold(not),
    }
}

/// A lasting card at once; a Set one in their End Phase (before they can use
/// it), or in our turn to clear the way.
fn dust_tornado(v: &View, acts: &[&Action]) -> Verdict {
    if let Some((a, why)) = best_of_theirs(v, acts, |r| lasting(v, r)) {
        return Verdict::play(a, 110, why);
    }
    let now = v.our_turn() || v.phase() == Phase::End || use_or_lose(v, acts);
    if !now {
        return Verdict::hold("Set cards wait for their End Phase");
    }
    play(best_of_theirs(v, acts, |r| !v.face_up(r)), 95, "nothing to destroy")
}

fn de_spell(v: &View, acts: &[&Action]) -> Verdict {
    play(best_of_theirs(v, acts, |r| v.known(r).is_some_and(|c| c.kind == CardKind::Spell)), 105, "no face-up Spell of theirs")
}

fn remove_trap(v: &View, acts: &[&Action]) -> Verdict {
    play(best_of_theirs(v, acts, |r| v.face_up(r)), 105, "no face-up Trap of theirs")
}

fn stamping_destruction(v: &View, acts: &[&Action]) -> Verdict {
    play(best_of_theirs(v, acts, |_| true), 105, "nothing of theirs to destroy")
}

fn dark_magic_attack(v: &View, acts: &[&Action]) -> Verdict {
    Verdict::when(!v.spells(v.op).is_empty(), acts, 110, "destroy all their Spells and Traps", "they have none")
}

/// They get them all back: only to attack past them.
fn giant_trunade(v: &View, acts: &[&Action]) -> Verdict {
    let hidden = v.spells(v.op).into_iter().filter(|&r| !v.face_up(r)).count();
    let attack = v.phase() == Phase::Main1 && v.planned_damage(&[], &[]) >= 1500;
    Verdict::when(hidden > 0 && attack, acts, 100, format!("attack past {hidden} Set card(s)"), "no attack to clear the way for")
}
