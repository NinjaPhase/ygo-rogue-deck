//! Picks (`PromptKind::Pick`) for an AI file whose executor has no
//! opinion.

use crate::action::Action;
use crate::engine::Duel;
use crate::state::Location;

use super::super::fallback;

/// What to pick: the strongest card when the pick is good for us (a
/// summon), the weakest otherwise (a discard).
pub fn pick(duel: &Duel, legal: &[Action]) -> Action {
    // A Ritual Summon's Tributes: the least valuable that still finish,
    // then Done.
    if duel.pick_ritual().is_some() {
        if legal.contains(&Action::Pass) {
            return Action::Pass;
        }
        return legal.iter().min_by_key(|a| value_of(duel, a)).cloned().unwrap_or_else(|| fallback(legal));
    }
    let good = duel.pick_prompt().is_some_and(|(_, good)| good);
    // Cards in the opponent's hidden hand are picked blind (The
    // Inexperienced Spy): the first.
    let me = duel.prompt().player;
    let blind = |a: &Action| {
        matches!(a, Action::Pick { card } if card.loc == Location::Hand && card.player != me && !duel.players[card.player].hand_shown)
    };
    if let Some(a) = legal.iter().find(|a| blind(a)) {
        return a.clone();
    }
    // "Any number of" (the player may stop): take every good card; of the
    // others (which monsters go face-down), only those that defend better
    // than they attack.
    if legal.contains(&Action::Pass) {
        let defends = |a: &&Action| match a {
            Action::Pick { card } => duel.card_at(*card).and_then(|id| duel.card(id)).map(|c| c.def - c.atk),
            _ => None,
        };
        let best = if good {
            legal.iter().filter(|a| matches!(a, Action::Pick { .. })).max_by_key(|a| value_of(duel, a))
        } else {
            legal.iter().filter(|a| defends(a).is_some_and(|d| d > 0)).max_by_key(|a| defends(a))
        };
        return best.cloned().unwrap_or(Action::Pass);
    }
    let value = |a: &&Action| value_of(duel, a);
    let best = if good { legal.iter().max_by_key(value) } else { legal.iter().min_by_key(value) };
    best.cloned().unwrap_or_else(|| fallback(legal))
}

/// What [`pick`] did, for a duel log.
pub fn describe(good: bool, may_stop: bool) -> &'static str {
    match (good, may_stop) {
        (true, false) => "good pick: the most valuable",
        (false, false) => "bad pick: the least valuable",
        (true, true) => "any number, good: the most valuable, else stop",
        (false, true) => "any number, bad: one that defends better than it attacks, else stop",
    }
}

/// How much a picked card is worth.
pub fn value_of(duel: &Duel, a: &Action) -> i32 {
    match a {
        Action::Pick { card } => duel
            .card_at(*card)
            .and_then(|id| duel.card(id))
            .map_or(0, |c| if c.is_monster() { c.atk.max(c.def) } else { 1000 }),
        _ => 0,
    }
}
