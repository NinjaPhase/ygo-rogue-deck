//! Destroying monsters on our own terms: Spells, and Traps not tied to an
//! attack.

use crate::action::Action;
use crate::state::{CardRef, PlayerId};

use super::super::behaviour::aim::{LETHAL, best_removal, best_enemy, removal_worth, targeting, use_or_lose};
use super::super::behaviour::{Behaviour, Set, Verdict};
use super::super::view::View;
use super::ids;

pub const ALL: &[Behaviour] = &[
    Behaviour { name: "Raigeki", cards: &[ids::RAIGEKI], set: Set::Classic2004, activate: raigeki },
    Behaviour { name: "Dark Hole", cards: &[ids::DARK_HOLE], set: Set::Classic2004, activate: dark_hole },
    Behaviour { name: "Ring of Destruction", cards: &[ids::RING_OF_DESTRUCTION], set: Set::Classic2004, activate: ring_of_destruction },
    Behaviour { name: "Fissure", cards: &[ids::FISSURE], set: Set::RogueDuelist, activate: fissure },
    Behaviour { name: "Smashing Ground", cards: &[ids::SMASHING_GROUND], set: Set::RogueDuelist, activate: smashing_ground },
    Behaviour { name: "Hammer Shot", cards: &[ids::HAMMER_SHOT], set: Set::RogueDuelist, activate: hammer_shot },
    Behaviour { name: "Tribute to the Doomed", cards: &[ids::TRIBUTE_TO_THE_DOOMED], set: Set::RogueDuelist, activate: tribute_to_the_doomed },
    Behaviour { name: "Offerings to the Doomed", cards: &[ids::OFFERINGS_TO_THE_DOOMED], set: Set::RogueDuelist, activate: offerings_to_the_doomed },
    Behaviour { name: "Thousand Knives", cards: &[ids::THOUSAND_KNIVES], set: Set::RogueDuelist, activate: thousand_knives },
    Behaviour { name: "Nobleman of Crossout", cards: &[ids::NOBLEMAN_OF_CROSSOUT], set: Set::RogueDuelist, activate: nobleman_of_crossout },
    Behaviour { name: "Raigeki Break", cards: &[ids::RAIGEKI_BREAK], set: Set::RogueDuelist, activate: raigeki_break },
    Behaviour { name: "Compulsory Evacuation Device", cards: &[ids::COMPULSORY_EVACUATION_DEVICE], set: Set::RogueDuelist, activate: compulsory_evacuation },
];

fn raigeki(v: &View, acts: &[&Action]) -> Verdict {
    const SCORE: i32 = 155;
    match destroyed(v, acts, v.op)[..] {
        [] => Verdict::hold("no monsters it would destroy"),
        [r] => {
            let threat = v.threat(r) >= v.t.n("raigeki_threat", 3200) || v.one_enemy_better(false);
            Verdict::when(threat, acts, SCORE, format!("{} is a threat", v.name(r)), "one monster, no threat")
        }
        ref m => Verdict::first(acts, SCORE, format!("{} monsters", m.len())),
    }
}

/// `p`'s monsters that the card destroys if it destroys them all.
fn destroyed(v: &View, acts: &[&Action], p: PlayerId) -> Vec<CardRef> {
    v.monsters(p).into_iter().filter(|&r| v.destroys(acts, r)).collect()
}

fn dark_hole(v: &View, acts: &[&Action]) -> Verdict {
    const SCORE: i32 = 150;
    let gone = destroyed(v, acts, v.op);
    if gone.is_empty() {
        return Verdict::hold("no monsters it would destroy");
    }
    let worth = |m: &[CardRef]| m.iter().map(|&r| v.monster_value(r)).sum::<i32>();
    let (theirs, ours) = (worth(&gone), worth(&destroyed(v, acts, v.me)));
    if theirs > ours + v.t.n("dark_hole_margin", 1800) {
        return Verdict::first(acts, SCORE, format!("behind: {theirs} vs {ours}"));
    }
    let big = v.t.n("dark_hole_threat", 4200);
    let threat = gone.iter().any(|&r| v.threat(r) >= big) && theirs >= ours;
    Verdict::when(threat, acts, SCORE, "an overwhelming threat", "not worth our board")
}

fn ring_of_destruction(v: &View, acts: &[&Action]) -> Verdict {
    let (my_lp, op_lp) = (v.my_lp(), v.their_lp());
    let target = v
        .monsters(v.op)
        .into_iter()
        .filter(|&r| v.face_up(r) && v.atk(r) > 0 && v.atk(r) < my_lp && v.atk(r) <= op_lp && v.destroys(acts, r))
        .max_by_key(|&r| v.atk(r));
    let Some(target) = target else { return Verdict::hold("no monster we'd survive") };
    let wins = v.atk(target) >= op_lp;
    let emergency = !v.our_turn() && v.attack_total(v.op) >= my_lp;
    let high = v.threat(target) >= v.t.n("ring_threat", 3700);
    if !(wins || emergency || high) {
        return Verdict::hold("nothing big enough");
    }
    Verdict::some(targeting(v, acts, target), 185, format!("destroy {}", v.name(target)), "can't target it")
}

/// A removal card's score for a target worth `worth`, if that is at least
/// `least`.
fn trade(worth: i32, least: i32, score: i32) -> Option<i32> {
    if worth >= LETHAL {
        Some(182)
    } else {
        (worth >= least).then_some(score)
    }
}

/// A card that takes the monster at `victim` with nothing to choose.
fn takes(v: &View, acts: &[&Action], victim: Option<CardRef>, least: i32, score: i32) -> Verdict {
    let Some(r) = victim else { return Verdict::hold("nothing of theirs to destroy") };
    if !v.destroys(acts, r) {
        return Verdict::hold(format!("{} isn't destroyed by it", v.name(r)));
    }
    match removal_worth(v, r).and_then(|w| trade(w, least, score)) {
        Some(s) => Verdict::first(acts, s, format!("destroy {}", v.name(r))),
        None => Verdict::hold(format!("{} isn't worth it", v.name(r))),
    }
}

/// A card that targets: the monster of theirs we most want gone.
fn aimed(v: &View, acts: &[&Action], least: i32, score: i32) -> Verdict {
    let Some((r, a, worth)) = best_removal(v, acts, |r| v.destroys(acts, r)) else { return Verdict::hold("nothing of theirs worth destroying") };
    match trade(worth, least, score) {
        Some(s) => Verdict::play(a, s, format!("destroy {}", v.name(r))),
        None => Verdict::hold(format!("{} isn't worth it", v.name(r))),
    }
}

fn their_face_up(v: &View) -> impl Iterator<Item = CardRef> {
    v.monsters(v.op).into_iter().filter(|&r| v.face_up(r))
}

fn fissure(v: &View, acts: &[&Action]) -> Verdict {
    takes(v, acts, their_face_up(v).min_by_key(|&r| v.atk(r)), 1200, 105)
}

fn smashing_ground(v: &View, acts: &[&Action]) -> Verdict {
    takes(v, acts, their_face_up(v).max_by_key(|&r| v.def(r)), 1200, 106)
}

fn hammer_shot(v: &View, acts: &[&Action]) -> Verdict {
    let strongest = [v.me, v.op]
        .into_iter()
        .flat_map(|p| v.monsters(p))
        .filter(|&r| v.is_attack(r))
        .max_by_key(|&r| (v.atk(r), r.player == v.me));
    if strongest.is_some_and(|r| r.player == v.me) {
        return Verdict::hold("ours is the strongest");
    }
    takes(v, acts, strongest, 1400, 106)
}

/// It costs a card too, so the target must be worth two.
fn tribute_to_the_doomed(v: &View, acts: &[&Action]) -> Verdict {
    if v.hand().len() < 2 {
        return Verdict::hold("nothing to discard");
    }
    aimed(v, acts, 1900, 103)
}

/// It costs our next draw.
fn offerings_to_the_doomed(v: &View, acts: &[&Action]) -> Verdict {
    aimed(v, acts, 2000, 102)
}

fn thousand_knives(v: &View, acts: &[&Action]) -> Verdict {
    aimed(v, acts, 1000, 110)
}

fn nobleman_of_crossout(v: &View, acts: &[&Action]) -> Verdict {
    let best = best_enemy(v, acts);
    Verdict::some(best.map(|(_, a, _)| a), 105, "banish their Set monster", "only our own to target")
}

/// It costs a card: for an attack that hurts, or a real threat.
fn raigeki_break(v: &View, acts: &[&Action]) -> Verdict {
    if use_or_lose(v, acts)
        && let Some((r, a, _)) = best_removal(v, acts, |r| v.destroys(acts, r))
    {
        return Verdict::play(a, 95, format!("about to be destroyed: take {}", v.name(r)));
    }
    if v.attack_hurts()
        && let Some(b) = v.their_attack()
        && !v.already_answered(b.attacker)
        && v.destroys(acts, b.attacker)
        && let Some(a) = targeting(v, acts, b.attacker)
    {
        return Verdict::play(a, 98, format!("destroy {}", v.name(b.attacker)));
    }
    aimed(v, acts, 2600, 90)
}

/// They can summon it again: for an attack that hurts, or a monster that
/// took Tributes or a Fusion to summon.
fn compulsory_evacuation(v: &View, acts: &[&Action]) -> Verdict {
    if v.attack_hurts()
        && let Some(b) = v.their_attack()
        && !v.already_answered(b.attacker)
        && let Some(a) = targeting(v, acts, b.attacker)
    {
        return Verdict::play(a, 97, format!("return {}", v.name(b.attacker)));
    }
    let Some((r, a, worth)) = best_removal(v, acts, |_| true) else { return Verdict::hold("nothing of theirs worth returning") };
    if worth >= LETHAL {
        return Verdict::play(a, 182, "clears the way to win");
    }
    if use_or_lose(v, acts) {
        return Verdict::play(a, 95, format!("about to be destroyed: return {}", v.name(r)));
    }
    let costly = v.known(r).is_some_and(|c| c.level > 4);
    Verdict::when(costly && worth >= 2300, &[&a], 90, format!("return {}", v.name(r)), "nothing that costs them much")
}
