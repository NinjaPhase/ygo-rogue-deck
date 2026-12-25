//! Choosing between a card's targets.

use crate::action::Action;
use crate::state::{CardRef, Location};

use super::super::view::View;

/// An action and why it was chosen.
pub type Choice = Option<(Action, String)>;

pub fn targets(a: &Action) -> &[CardRef] {
    match a {
        Action::Activate { targets, .. } => targets,
        _ => &[],
    }
}

/// What `a` is aimed at: its targets but for the card it discards from our
/// hand, which is listed with them.
fn aims(v: &View, a: &Action) -> Vec<CardRef> {
    targets(a).iter().copied().filter(|r| !(r.player == v.me && r.loc == Location::Hand)).collect()
}

/// What the cards `a` discards from our hand are worth to us.
fn discard_cost(v: &View, a: &Action) -> i32 {
    let hand = targets(a).iter().filter(|r| r.player == v.me && r.loc == Location::Hand);
    hand.filter_map(|&r| v.id_at(r)).map(|id| if v.is_monster(id) { v.value_of_id(id, false) } else { v.search_score(id) }).sum()
}

/// The activation whose targets score highest (`None`: none scores), the
/// cheapest discard of those.
pub fn best_by(v: &View, acts: &[&Action], f: impl Fn(&[CardRef]) -> Option<i32>) -> Option<(Action, i32)> {
    let scored = acts.iter().filter_map(|a| f(&aims(v, a)).map(|s| (*a, s)));
    scored.max_by_key(|(a, s)| (*s, -discard_cost(v, a))).map(|(a, s)| (a.clone(), s))
}

/// The activation with exactly one target, the one that scores highest.
pub fn best_single(v: &View, acts: &[&Action], f: impl Fn(CardRef) -> Option<i32>) -> Option<(CardRef, Action, i32)> {
    let (a, s) = best_by(v, acts, |t| if let &[r] = t { f(r) } else { None })?;
    Some((*aims(v, &a).first()?, a, s))
}

/// The activation targeting exactly `r`.
pub fn targeting(v: &View, acts: &[&Action], r: CardRef) -> Option<Action> {
    best_by(v, acts, |t| (t == [r]).then_some(0)).map(|(a, _)| a)
}

/// Their monster worth most among the targets.
pub fn best_enemy(v: &View, acts: &[&Action]) -> Option<(CardRef, Action, i32)> {
    best_single(v, acts, |r| (r.player == v.op && r.loc == Location::Monster).then(|| v.threat(r)))
}

/// The best monster to revive (`MonsterValue` of the GY card), from our own
/// GY only with `own_only`. `up`: it comes back face-up, so a FLIP effect is
/// worth nothing.
pub fn best_revive(v: &View, acts: &[&Action], own_only: bool, up: bool) -> Option<(Action, i32)> {
    best_by(v, acts, |t| {
        let &[r] = t else { return None };
        if r.loc != Location::Grave || (own_only && r.player != v.me) {
            return None;
        }
        v.id_at(r).map(|id| if up { v.value_face_up(id) } else { v.value_of_id(id, false) })
    })
}

/// `OnSelectCard` for an effect's targets: the opponent's most threatening
/// cards; from our own GY/Deck the best card. `None` when the choice is
/// among our own field cards (left to the rules).
pub fn target_choice(v: &View, acts: &[&Action]) -> Choice {
    let score = |t: &[CardRef]| -> Option<i32> {
        if t.is_empty() {
            return None;
        }
        let mut s = 0;
        for &r in t {
            s += match (r.player == v.op, r.loc) {
                // A card leaving once its activation resolves: no gain.
                (true, Location::SpellTrap) if v.leaves_after_resolving(r) => 0,
                (true, Location::Monster | Location::SpellTrap | Location::FieldZone) => v.threat(r),
                (true, Location::Grave | Location::Banished) => v.grave_threat(v.id_at(r)?),
                // One we can't see is worth nothing in particular.
                (true, _) => v.id_at(r).map_or(0, |id| v.hand_threat(id)),
                (false, Location::Monster | Location::SpellTrap | Location::FieldZone) => return None,
                (false, Location::Grave) if v.is_monster(v.id_at(r)?) => v.value_of_id(v.id_at(r)?, false),
                (false, _) => v.search_score(v.id_at(r)?),
            };
        }
        Some(s)
    };
    // Mixed choices (some own field cards): leave them to the rules.
    if acts.iter().any(|a| score(targets(a)).is_none() && !targets(a).is_empty()) {
        return None;
    }
    best_by(v, acts, score).map(|(a, s)| (a, format!("best targets (score {s})")))
}

/// The activation that takes the opponent's monster we most want gone, and
/// how much that is worth (see [`removal_worth`]). `works`: whether it takes
/// the monster there (one may be protected from it).
pub fn best_removal(v: &View, acts: &[&Action], works: impl Fn(CardRef) -> bool) -> Option<(CardRef, Action, i32)> {
    let theirs = |t: &[CardRef]| t.iter().copied().find(|r| r.player == v.op && r.loc == Location::Monster);
    let ours = |t: &[CardRef]| t.iter().any(|r| r.player == v.me && r.loc == Location::Monster);
    let (a, s) = best_by(v, acts, |t| if ours(t) { None } else { theirs(t).filter(|&r| works(r)).and_then(|r| removal_worth(v, r)) })?;
    Some((theirs(&aims(v, &a))?, a, s))
}

/// What destroying their monster at `r` is worth: its threat, and a lot more
/// when that wins the Duel this turn. `None` when a link of ours already
/// deals with it, or one of our monsters can simply attack it.
pub fn removal_worth(v: &View, r: CardRef) -> Option<i32> {
    if v.already_answered(r) {
        return None;
    }
    if v.opens_lethal(&[r], &[]) {
        return Some(LETHAL);
    }
    let beaten = v.our_turn() && v.known(r).is_some() && v.attackers_left(v.me).iter().any(|&a| v.atk(a) > v.power(r));
    (!beaten).then(|| v.threat(r))
}

/// [`removal_worth`] of the monster that stands between us and the win.
pub const LETHAL: i32 = 20_000;

/// Our Spell/Trap being activated is about to leave the field anyway.
pub fn use_or_lose(v: &View, acts: &[&Action]) -> bool {
    acts.iter().any(|a| matches!(a, Action::Activate { source, .. } if v.is_threatened(*source)))
}
