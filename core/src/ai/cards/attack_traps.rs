//! Answers to an attack of theirs: stop it, or destroy what makes it.

use crate::action::Action;
use crate::phase::Phase;
use crate::state::CardRef;

use super::super::behaviour::aim::{best_by, targeting, targets, use_or_lose};
use super::super::behaviour::{Behaviour, Set, Verdict};
use super::super::view::View;
use super::ids;

pub const ALL: &[Behaviour] = &[
    Behaviour { name: "Mirror Force", cards: &[ids::MIRROR_FORCE], set: Set::Classic2004, activate: mirror_force },
    Behaviour { name: "Sakuretsu Armor", cards: &[ids::SAKURETSU_ARMOR], set: Set::RogueDuelist, activate: destroy_attacker },
    Behaviour { name: "Widespread Ruin", cards: &[ids::WIDESPREAD_RUIN], set: Set::RogueDuelist, activate: widespread_ruin },
    Behaviour { name: "Magic Cylinder", cards: &[ids::MAGIC_CYLINDER], set: Set::RogueDuelist, activate: magic_cylinder },
    Behaviour { name: "Draining Shield", cards: &[ids::DRAINING_SHIELD], set: Set::RogueDuelist, activate: draining_shield },
    Behaviour { name: "Enchanted Javelin", cards: &[ids::ENCHANTED_JAVELIN], set: Set::RogueDuelist, activate: enchanted_javelin },
    Behaviour { name: "Negate Attack", cards: &[ids::NEGATE_ATTACK], set: Set::RogueDuelist, activate: negate_attack },
    Behaviour { name: "Waboku", cards: &[ids::WABOKU], set: Set::RogueDuelist, activate: waboku },
    Behaviour { name: "Threatening Roar", cards: &[ids::THREATENING_ROAR], set: Set::RogueDuelist, activate: threatening_roar },
];

/// Their attacker, unless a link of ours already deals with it, or it is
/// about to lose the battle by itself.
fn attacker(v: &View) -> Result<CardRef, &'static str> {
    let Some(b) = v.their_attack() else { return Err("they aren't attacking") };
    if v.already_answered(b.attacker) {
        return Err("the attacker is dealt with");
    }
    if v.their_attack_outcome().is_some_and(|h| h.kills_theirs && !h.kills_ours && h.damage < v.my_lp()) {
        return Err("the attacker loses the battle anyway");
    }
    Ok(b.attacker)
}

/// This attack isn't the one that kills us: a later one is, and stopping
/// that instead would save us.
fn save_for_a_bigger(v: &View, now: CardRef) -> bool {
    let lp = v.my_lp();
    v.incoming_damage(Some(now), None) >= lp && v.attackers_left(v.op).into_iter().any(|r| v.incoming_damage(Some(r), None) < lp)
}

/// The activation aimed at `r`, or the only one there is when it aims by
/// itself.
fn at(v: &View, acts: &[&Action], r: CardRef) -> Option<Action> {
    targeting(v, acts, r).or_else(|| acts.iter().find(|a| targets(a).is_empty()).map(|a| (*a).clone()))
}

fn mirror_force(v: &View, acts: &[&Action]) -> Verdict {
    const SCORE: i32 = 195;
    if v.our_turn() {
        return Verdict::hold("our turn");
    }
    let attackers: Vec<CardRef> = v.monsters(v.op).into_iter().filter(|&r| v.face_up(r) && v.is_attack(r) && v.destroys(acts, r)).collect();
    if attackers.is_empty() {
        return Verdict::hold("nothing in Attack Position it would destroy");
    }
    let total: i32 = attackers.iter().map(|&r| v.atk(r).max(0)).sum();
    let threat: i32 = attackers.iter().map(|&r| v.threat(r)).sum();
    if total >= v.my_lp() {
        return Verdict::first(acts, SCORE, format!("{total} ATK is lethal"));
    }
    if attackers.len() >= 2 {
        return Verdict::first(acts, SCORE, format!("{} attackers", attackers.len()));
    }
    if threat >= v.t.n("mirror_force_threat", 3400) {
        return Verdict::first(acts, SCORE, format!("threat {threat}"));
    }
    let attacking = v.battle().map_or(attackers[0], |b| b.attacker);
    let atk = v.atk(attacking);
    let big = atk >= v.t.n("mirror_force_atk", 1900);
    Verdict::when(big, acts, SCORE, format!("{} attacks with {atk}", v.name(attacking)), "one small attacker")
}

fn destroy_attacker(v: &View, acts: &[&Action]) -> Verdict {
    match attacker(v) {
        Err(why) => Verdict::hold(why),
        Ok(r) if save_for_a_bigger(v, r) => Verdict::hold("a later attack is the lethal one"),
        Ok(r) if !v.destroys(acts, r) => Verdict::hold("the attacker isn't destroyed by it"),
        Ok(r) => Verdict::some(at(v, acts, r), 100, format!("destroy {}", v.name(r)), "can't target the attacker"),
    }
}

/// It takes their strongest, which needn't be the attacker.
fn widespread_ruin(v: &View, acts: &[&Action]) -> Verdict {
    match attacker(v) {
        Err(why) => Verdict::hold(why),
        Ok(_) => Verdict::first(acts, 95, "destroy their strongest attacker"),
    }
}

fn magic_cylinder(v: &View, acts: &[&Action]) -> Verdict {
    let r = match attacker(v) {
        Err(why) => return Verdict::hold(why),
        Ok(r) => r,
    };
    let atk = v.atk(r).max(0);
    if atk >= v.their_lp() {
        return Verdict::some(at(v, acts, r), 199, format!("{atk} damage wins"), "can't target the attacker");
    }
    if save_for_a_bigger(v, r) {
        return Verdict::hold("a later attack is the lethal one");
    }
    // A much bigger one can still attack, and this one does us no harm.
    let bigger = v.attackers_left(v.op).into_iter().any(|o| v.atk(o) >= (2 * atk).max(atk + 1500));
    let hit = v.their_attack_outcome();
    if bigger && hit.is_none_or(|h| !h.kills_ours && h.damage < v.my_lp()) {
        return Verdict::hold("a much bigger attacker is left");
    }
    if atk == 0 {
        return Verdict::hold("no damage to turn back");
    }
    Verdict::some(at(v, acts, r), 100 + (atk / 100).min(70), format!("{atk} damage back"), "can't target the attacker")
}

fn draining_shield(v: &View, acts: &[&Action]) -> Verdict {
    match attacker(v) {
        Err(why) => Verdict::hold(why),
        Ok(r) if save_for_a_bigger(v, r) => Verdict::hold("a later attack is the lethal one"),
        Ok(_) if !v.attack_hurts() => Verdict::hold("the attack does little"),
        Ok(r) => Verdict::some(at(v, acts, r), 92, format!("stop {} and gain its ATK", v.name(r)), "can't target the attacker"),
    }
}

/// Only LP: it waits for their biggest attacker, unless this hit is lethal.
fn enchanted_javelin(v: &View, acts: &[&Action]) -> Verdict {
    let Some(b) = v.their_attack() else { return Verdict::hold("they aren't attacking") };
    let atk = v.atk(b.attacker);
    let lethal = v.their_attack_outcome().is_some_and(|h| h.damage >= v.my_lp());
    if !lethal && v.attackers_left(v.op).into_iter().any(|r| v.atk(r) > atk) {
        return Verdict::hold("a bigger attack is still to come");
    }
    if atk <= 0 {
        return Verdict::hold("no ATK to gain");
    }
    let best = best_by(v, acts, |t| Some(t.first().map_or(0, |&r| v.atk(r)))).map(|(a, _)| a);
    Verdict::some(best, 90, format!("gain {atk} LP"), "no target")
}

fn negate_attack(v: &View, acts: &[&Action]) -> Verdict {
    match attacker(v) {
        Err(why) => Verdict::hold(why),
        // It ends the Battle Phase: all their attacks count.
        Ok(_) if !v.attack_hurts() && v.incoming_damage(None, None) < v.my_lp().min(1000) => Verdict::hold("the attack does little"),
        Ok(r) => Verdict::some(at(v, acts, r), 88, "stop their attacks", "can't target the attacker"),
    }
}

fn waboku(v: &View, acts: &[&Action]) -> Verdict {
    if use_or_lose(v, acts) && !v.our_turn() {
        return Verdict::first(acts, 95, "about to be destroyed");
    }
    match attacker(v) {
        Err(why) => Verdict::hold(why),
        // The outcome counts a Waboku already used.
        Ok(_) => Verdict::when(v.attack_hurts(), acts, 89, "no battle damage this turn", "the attack does little"),
    }
}

/// It keeps them from declaring attacks, but doesn't stop one already
/// declared: used as they enter the Battle Phase, or at an attack that isn't
/// the lethal one, when their attacks this turn would beat us.
fn threatening_roar(v: &View, acts: &[&Action]) -> Verdict {
    if v.our_turn() {
        return Verdict::hold("our turn");
    }
    if v.phase() != Phase::Battle {
        return Verdict::hold("not their Battle Phase yet");
    }
    let to_come = v.attackers_left(v.op);
    if to_come.is_empty() {
        return Verdict::hold("no attack left to stop");
    }
    if use_or_lose(v, acts) {
        return Verdict::first(acts, 95, "about to be destroyed");
    }
    let lp = v.my_lp();
    if v.their_attack_outcome().is_some_and(|h| h.damage >= lp) {
        return Verdict::hold("too late to stop this attack");
    }
    let damage = v.incoming_damage(None, None);
    Verdict::when(damage >= lp, acts, 190, format!("their attacks would do {damage}"), "their attacks don't beat us")
}
