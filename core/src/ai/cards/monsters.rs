//! Monster effects.

use crate::action::Action;
use crate::card::Subtype;
use crate::phase::Phase;

use super::super::behaviour::aim::{best_removal, best_enemy, target_choice, targeting};
use super::super::behaviour::{Behaviour, Set, Verdict};
use super::super::view::View;
use super::ids;

pub const ALL: &[Behaviour] = &[
    Behaviour { name: "Black Luster Soldier", cards: &[ids::BLACK_LUSTER_SOLDIER], set: Set::Classic2004, activate: black_luster_soldier },
    Behaviour { name: "Breaker the Magical Warrior", cards: &[ids::BREAKER], set: Set::Classic2004, activate: breaker },
    Behaviour { name: "D.D. Warrior Lady", cards: &[ids::DD_WARRIOR_LADY], set: Set::Classic2004, activate: dd_warrior_lady },
    Behaviour { name: "Kycoo the Ghost Destroyer", cards: &[ids::KYCOO], set: Set::Classic2004, activate: kycoo },
    Behaviour { name: "Magician of Faith", cards: &[ids::MAGICIAN_OF_FAITH], set: Set::Classic2004, activate: magician_of_faith },
    Behaviour { name: "Sinister Serpent", cards: &[ids::SINISTER_SERPENT], set: Set::Classic2004, activate: sinister_serpent },
    Behaviour { name: "Tsukuyomi", cards: &[ids::TSUKUYOMI], set: Set::Classic2004, activate: tsukuyomi },
    Behaviour { name: "Exiled Force", cards: &[ids::EXILED_FORCE], set: Set::RogueDuelist, activate: exiled_force },
    Behaviour { name: "Chaos Sorcerer", cards: &[ids::CHAOS_SORCERER], set: Set::RogueDuelist, activate: chaos_sorcerer },
    Behaviour { name: "Tribe-Infecting Virus", cards: &[ids::TRIBE_INFECTING_VIRUS], set: Set::RogueDuelist, activate: tribe_infecting_virus },
];

/// The best targets, or the first way when there is nothing to choose.
fn best_target(v: &View, acts: &[&Action], score: i32) -> Verdict {
    match target_choice(v, acts) {
        Some((a, why)) => Verdict::play(a, score, why),
        None => Verdict::first(acts, score, "no choice of targets"),
    }
}

fn black_luster_soldier(v: &View, acts: &[&Action]) -> Verdict {
    const SCORE: i32 = 130;
    if v.phase() == Phase::Battle {
        return Verdict::first(acts, SCORE, "second attack");
    }
    let Some(target) = v.monsters(v.op).into_iter().max_by_key(|&r| v.threat(r)) else { return Verdict::hold("no monsters") };
    let Some(Action::Activate { source, .. }) = acts.first() else { return Verdict::hold("not legal") };
    let power = v.atk(target).max(0).max(v.def(target).max(0));
    let problem = v.threat(target) >= v.t.n("bls_threat", 3600);
    if !problem && power < v.atk(*source) {
        return Verdict::hold("it can attack instead");
    }
    Verdict::some(targeting(v, acts, target), SCORE, format!("banish {}", v.name(target)), "can't target it")
}

fn breaker(v: &View, acts: &[&Action]) -> Verdict {
    let Some(t) = v.spells(v.op).into_iter().max_by_key(|&r| v.spell_threat(r)) else { return Verdict::hold("nothing to destroy") };
    Verdict::some(targeting(v, acts, t), 128, format!("destroy {}", v.name(t)), "can't target it")
}

fn dd_warrior_lady(v: &View, acts: &[&Action]) -> Verdict {
    let enemy = v.battle().and_then(|b| if b.attacker.player == v.op { Some(b.attacker) } else { b.defender });
    let Some(enemy) = enemy else { return Verdict::hold("no battle") };
    let power = v.atk(enemy).max(0).max(v.def(enemy).max(0));
    if v.threat(enemy) >= v.t.n("dd_lady_threat", 3300) || power >= v.t.n("dd_lady_power", 1800) {
        return best_target(v, acts, 126);
    }
    Verdict::hold("not worth her")
}

fn kycoo(v: &View, acts: &[&Action]) -> Verdict {
    if v.grave(v.op).iter().any(|&id| v.is_monster(id)) { best_target(v, acts, 124) } else { Verdict::hold("no monsters in their GY") }
}

fn magician_of_faith(v: &View, acts: &[&Action]) -> Verdict {
    best_target(v, acts, 122)
}

fn sinister_serpent(_: &View, acts: &[&Action]) -> Verdict {
    Verdict::first(acts, 120, "free card")
}

fn tsukuyomi(v: &View, acts: &[&Action]) -> Verdict {
    const SCORE: i32 = 118;
    let faith = v.monsters(v.me).into_iter().find(|&r| v.face_up(r) && v.id_at(r) == Some(ids::MAGICIAN_OF_FAITH));
    if let Some(a) = faith.and_then(|r| targeting(v, acts, r)) {
        return Verdict::play(a, SCORE, "reuse Magician of Faith");
    }
    let Some(t) = v.monsters(v.op).into_iter().filter(|&r| v.face_up(r)).max_by_key(|&r| v.threat(r)) else {
        return Verdict::hold("no face-up monster of theirs");
    };
    Verdict::some(targeting(v, acts, t), SCORE, format!("flip down {}", v.name(t)), "can't target it")
}

/// Its own body is part of the price.
fn exiled_force(v: &View, acts: &[&Action]) -> Verdict {
    let Some((r, a, worth)) = best_removal(v, acts, |r| v.destroys(acts, r)) else { return Verdict::hold("nothing of theirs worth destroying") };
    Verdict::when(worth >= 1700, &[&a], 104, format!("destroy {}", v.name(r)), "it would cost us more")
}

/// It can't attack that turn: not for a lone monster it beats in battle.
fn chaos_sorcerer(v: &View, acts: &[&Action]) -> Verdict {
    let Some((r, a, worth)) = best_enemy(v, acts) else { return Verdict::hold("no face-up monster of theirs") };
    let beats = v.phase() == Phase::Main1
        && v.monsters(v.op).len() == 1
        && v.monsters(v.me).into_iter().any(|m| v.id_at(m) == Some(ids::CHAOS_SORCERER) && v.is_attack(m) && v.atk(m) > v.power(r));
    Verdict::when(worth >= 1500 && !beats, &[&a], 115, format!("banish {}", v.name(r)), "it can attack instead")
}

/// It costs a card each time; the Type most of theirs have is declared.
fn tribe_infecting_virus(v: &View, acts: &[&Action]) -> Verdict {
    let real = |r| {
        let effect = v.known(r).is_some_and(|c| c.subtypes.contains(&Subtype::Effect));
        v.face_up(r) && (v.power(r) >= 1600 || effect && v.threat(r) >= 2000)
    };
    let n = v.monsters(v.op).into_iter().filter(|&r| real(r)).count();
    Verdict::when(n > 0 && !v.hand().is_empty(), acts, 101, format!("{n} worth a discard"), "nothing worth a discard")
}
