//! `Classic2004SmartExecutor` (Thronior/ygo-rogue-duelist), a WindBot deck
//! executor for the 2004 format, on top of [`super::windbot`]: what to
//! summon and what to pick. Its card handlers are behaviours
//! ([`crate::ai::cards`]); every number comes from the AI file's `tables`.
//!
//! Where this differs from the C#:
//! - Mirror Force looks at the monster actually attacking, not the first
//!   in the opponent's zone list.
//! - Tribute monsters other than Jinzo and Airknight are summoned too (by
//!   value, if `DefaultMonsterSummon` allows): the C# never summons them,
//!   which suits its fixed deck but not ours.
//! - Choosing a card from our own GY or Deck to add takes the best one;
//!   the C# routes Magician of Faith's pick to the cheapest.
//! - Which Level 4 or lower monster to summon is chosen among those that
//!   can be summoned now (the C# looks at the whole hand), and one that
//!   would attack is scored by its ATK, not max(ATK, DEF).

use crate::CardId;
use crate::action::Action;
use crate::state::{CardRef, Location};

use super::super::behaviour::aim::Choice;
use super::super::sigils;
use super::super::view::View;
use super::windbot;

/// Picks (`PromptKind::Pick`): a good pick takes the most valuable card
/// (from the opponent's hand the most threatening), a bad one the card
/// that costs least. `None` for "any number" and blind picks.
pub fn pick(v: &View, legal: &[Action]) -> Choice {
    if legal.contains(&Action::Pass) {
        return None;
    }
    let good = v.pick_is_good();
    let cards: Vec<CardRef> = legal.iter().filter_map(|a| if let Action::Pick { card } = a { Some(*card) } else { None }).collect();
    if cards.iter().any(|r| r.loc == Location::Hand && r.player != v.me && !v.their_hand_shown()) {
        return None;
    }
    if let Some(card) = sigils::pick(v, &cards) {
        return Some((Action::Pick { card }, format!("for the sigil: {}", v.name(card))));
    }
    let value = |r: CardRef| -> i32 {
        if r.player == v.op && matches!(r.loc, Location::Monster | Location::SpellTrap | Location::FieldZone) {
            return v.threat(r);
        }
        let Some(id) = v.id_at(r) else { return 0 };
        let monster = v.card(id).is_some_and(|c| c.is_monster());
        match (r.player == v.op, r.loc) {
            (true, Location::Hand) => v.hand_threat(id),
            (true, Location::Grave | Location::Banished) => v.grave_threat(id),
            (true, _) => v.threat(r),
            (false, Location::Monster) => v.monster_value(r),
            (false, _) if monster => v.value_of_id(id, false).max(v.search_score(id)),
            (false, _) => v.search_score(id),
        }
    };
    let best = if good {
        cards.iter().copied().max_by_key(|&r| value(r))
    } else {
        cards.iter().copied().min_by_key(|&r| if r.player == v.me { v.sacrifice(r) } else { value(r) })
    }?;
    let what = v.known(best).map_or("a card".to_string(), |c| c.name.clone());
    Some((Action::Pick { card: best }, format!("{} pick: {what}", if good { "good" } else { "cheapest" })))
}

/// `SmartSummonOrSet` with `OnSelectMonsterSummonOrSet`.
pub fn summon_or_set(v: &View, legal: &[Action]) -> Choice {
    let hand = v.hand();
    let card = |id: CardId| v.card(id);
    let set_it = |id: CardId| {
        card(id).is_some_and(|_| {
            v.t.always_set.contains(&id)
                || (v.t.set_when_outclassed.contains(&id) && v.all_enemy_better_than(v.played(id).0, true))
                || windbot::prefers_set(v, id)
        })
    };
    // NormalSummonScore counts max(ATK, DEF): right for the 2004 deck's
    // beaters, but a wall summoned face-up only fights with its ATK. So a
    // monster that would attack is scored by ATK; one we'd Set keeps DEF.
    let score = |id: CardId| {
        let s = v.summon_score(id);
        let (atk, def) = v.played(id);
        if card(id).is_some_and(|c| c.level <= 4) && !set_it(id) && def > atk { s - (def - atk.max(0)) } else { s }
    };
    // The best Level 4 or lower monster we can summon now, by
    // NormalSummonScore (the C# looks at the whole hand: a monster that
    // can't be Normal Summoned there would stop every summon).
    let able = windbot::summonable(legal);
    let top_low = able
        .iter()
        .filter(|&&i| v.no_tributes(i))
        .filter_map(|&i| hand.get(i).copied())
        .filter(|&id| card(id).is_some_and(|c| c.is_monster()))
        .max_by_key(|&id| score(id));
    let mut best: Option<(i32, usize, CardId)> = None;
    for i in able {
        let Some(&id) = hand.get(i) else { continue };
        let Some(c) = card(id) else { continue };
        if !c.is_monster() || v.t.never_summon.contains(&id) {
            continue;
        }
        let ok = if v.no_tributes(i) {
            top_low == Some(id)
        } else {
            let mine = score(id);
            let beaten = hand.iter().enumerate().any(|(j, &o)| {
                j != i && o != id
                    && card(o).is_some_and(|oc| oc.is_monster()) && !v.no_tributes(j)
                    && !v.t.never_summon.contains(&o)
                    && score(o) > mine
            });
            !beaten && windbot::monster_summon_ok(v, legal, i, id)
        };
        if ok && best.is_none_or(|(s, ..)| score(id) > s) {
            best = Some((score(id), i, id));
        }
    }
    let (score, i, id) = best?;
    let c = card(id)?;
    let set = set_it(id);
    let sac = |z: usize| v.sacrifice(crate::action::tribute_ref(v.me, z));
    let a = if set {
        windbot::summon_action(v, legal, i, true, &sac).or_else(|| windbot::summon_action(v, legal, i, false, &sac))
    } else {
        windbot::summon_action(v, legal, i, false, &sac).or_else(|| windbot::summon_action(v, legal, i, true, &sac))
    }?;
    let verb = if windbot::sets(&a) { "set" } else { "summon" };
    Some((a, format!("{verb} {} (summon score {score})", c.name)))
}

pub fn decide(v: &View, legal: &[Action]) -> Choice {
    windbot::main(v, legal, &summon_or_set)
}
