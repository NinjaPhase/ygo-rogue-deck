//! How the AI uses its own sigils' effects (Relic Mirror gives a boss some
//! of the player's; Challenge Level 5 gives opponents their own).
//!
//! Only those it activates itself: the lasting ones count by themselves (the
//! AI reads stats and battles from the engine), a triggered one with a
//! choice is always used, and what one asks is answered as a card's would
//! be. An effect is tried out ([`View::gain`]) and used if it leaves us
//! better off, so a new sigil needs nothing here unless that can't tell its
//! worth.

use crate::action::Action;
use crate::engine::PromptKind;
use crate::phase::Phase;
use crate::state::{CardRef, Location};

use super::behaviour::aim::{best_by, targets};
use super::behaviour::{Behaviour, Set, Verdict};
use super::view::View;

/// By the sigil's id. The rest are [`WORTH_IT`].
const KNOWN: &[(&str, Behaviour)] = &[
    ("maelstrom", Behaviour { name: "Maelstrom", cards: &[], set: Set::Sigils, activate: maelstrom }),
    ("mimicry", Behaviour { name: "Mimicry", cards: &[], set: Set::Sigils, activate: mimicry }),
    ("tainted_goddess_blessing", Behaviour { name: "Tainted Goddess' Blessing", cards: &[], set: Set::Sigils, activate: tainted_goddess_blessing }),
    ("living_monolith", Behaviour { name: "Living Monolith", cards: &[], set: Set::Sigils, activate: living_monolith }),
];

const WORTH_IT: Behaviour = Behaviour { name: "A sigil", cards: &[], set: Set::Sigils, activate: worth_it };

/// How to use the sigil `id`.
pub fn behaviour(id: &str) -> &'static Behaviour {
    KNOWN.iter().find(|(k, _)| *k == id).map_or(&WORTH_IT, |(_, b)| b)
}

/// Those that Fusion Summon by themselves.
pub const FUSES: &[&str] = &["fusion_time", "oblivion_fusion_destruction", "soul_fusion"];

/// The most ways to use an effect that are tried out.
const TRIED: usize = 24;

/// The activation that leaves us best off, and by how much.
fn best_gain(v: &View, acts: &[&Action]) -> Option<(Action, i32)> {
    let mut acts = acts.to_vec();
    if acts.len() > TRIED {
        // The most promising: the strongest cards in a GY, the cheapest of
        // ours.
        let promise = |a: &Action| -> i32 {
            targets(a)
                .iter()
                .map(|&r| match (r.player == v.me, r.loc) {
                    (_, Location::Grave) => v.id_at(r).and_then(|id| v.card(id)).map_or(0, |c| c.atk.max(0)),
                    (true, Location::Hand | Location::Monster) => -v.sacrifice(r),
                    _ => 0,
                })
                .sum()
        };
        acts.sort_by_cached_key(|a| -promise(a));
        acts.truncate(TRIED);
    }
    let gains: Vec<(&Action, i32)> = acts.into_iter().filter_map(|a| v.gain(a).map(|g| (a, g))).collect();
    let refs: Vec<&Action> = gains.iter().map(|(a, _)| *a).collect();
    // `best_by` breaks ties by the cheapest discard.
    let top = gains.iter().map(|(_, g)| *g).max()?;
    let tied: Vec<&Action> = refs.into_iter().zip(&gains).filter(|(_, (_, g))| *g == top).map(|(a, _)| a).collect();
    best_by(v, &tied, |_| Some(0)).map(|(a, _)| (a, top))
}

fn worth_it(v: &View, acts: &[&Action]) -> Verdict {
    // Activated already: which targets, not whether.
    let choosing = matches!(v.prompt(), PromptKind::ChooseTargets { .. });
    if choosing && let [only] = acts {
        return Verdict::play((*only).clone(), 120, "the only choice");
    }
    match best_gain(v, acts) {
        Some((a, g)) if g >= v.t.n("sigil_gain", 200) => Verdict::play(a, 120, format!("{g} better off")),
        Some((a, g)) if choosing => Verdict::play(a, 120, format!("the best choice ({g})")),
        Some((_, g)) => Verdict::hold(format!("not worth it ({g})")),
        None => Verdict::hold("nothing comes of it"),
    }
}

/// Free, once per turn: the card of theirs we most want gone.
fn maelstrom(v: &View, acts: &[&Action]) -> Verdict {
    let best = best_by(v, acts, |t| match t {
        &[r] if r.player == v.op => Some(v.threat(r)),
        _ => None,
    });
    Verdict::some(best.map(|(a, _)| a), 125, "return their best card", "nothing of theirs to return")
}

/// Only for this turn: for an attack.
fn mimicry(v: &View, acts: &[&Action]) -> Verdict {
    if v.phase() != Phase::Main1 || v.attackers_left(v.me).is_empty() {
        return Verdict::hold("we can't attack this turn");
    }
    worth_it(v, acts)
}

/// Nothing by itself: when a Fusion Summon we can make after it is worth it.
fn tainted_goddess_blessing(v: &View, acts: &[&Action]) -> Verdict {
    // With no card or sigil that Fusion Summons, there is nothing to try.
    if !v.can_fuse() {
        return Verdict::hold("nothing to Fusion Summon with");
    }
    let then = |a: &Action| v.after(a, |w| w.best_fusion()).flatten().filter(|&g| g > 0);
    let now = v.best_fusion().unwrap_or(0);
    let best = acts.iter().take(TRIED).filter_map(|a| then(a).map(|g| (*a, g))).max_by_key(|(_, g)| *g);
    match best {
        Some((a, g)) if g > now => Verdict::play(a.clone(), 121, format!("a Fusion Summon {g} better off")),
        _ => Verdict::hold("no Fusion Summon worth it after"),
    }
}

/// To use a FLIP effect again.
fn living_monolith(v: &View, acts: &[&Action]) -> Verdict {
    let flips = v.monsters(v.me).into_iter().any(|r| flips_again(v, r));
    Verdict::when(flips, acts, 80, "use a FLIP effect again", "no FLIP effect to use again")
}

fn flips_again(v: &View, r: CardRef) -> bool {
    v.face_up(r) && v.known(r).is_some_and(|c| c.effects.iter().any(|e| e.trigger == crate::effects::Trigger::Flip))
}

/// The card to choose for a sigil's effect, where the usual choice (the most
/// valuable, the cheapest) is wrong.
pub fn pick(v: &View, cards: &[CardRef]) -> Option<CardRef> {
    match v.asking_sigil()? {
        "living_monolith" => cards.iter().copied().find(|&r| flips_again(v, r)),
        _ => None,
    }
}
