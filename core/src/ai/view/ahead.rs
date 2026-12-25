//! Trying an activation out: what the board would be after it. For effects
//! no behaviour knows (a sigil's), it says whether they are worth it.
//!
//! It is done on a copy of the duel, where the opponent answers nothing (we
//! can't see what they could answer with) and we choose as we always do.
//! What comes of it is judged through a [`View`], so their face-down cards
//! are still unknown, and a card drawn is only one more card.

use crate::CardId;
use crate::action::Action;
use crate::engine::{Duel, PromptKind};
use crate::pile::Uid;
use crate::state::{DuelResult, PlayerId};

use super::super::agent::answer;
use super::super::behaviour::aim;
use super::super::fallback;
use super::super::general::{classic, pick};
use super::super::sigils;
use super::View;

/// A card in the hand or a Spell/Trap Zone.
const CARD: i32 = 700;
/// A card in our GY (Fusion Materials, targets to revive).
const GRAVE: i32 = 40;
/// So many LP are worth 1 ATK on the board.
const LP: i32 = 5;
const WIN: i32 = 1_000_000;
/// The Duel, in [`View::battle_gain`].
pub const DUEL: i32 = 10;

impl View<'_> {
    /// How much better (or worse) off we'd be after `a`, in ATK on the
    /// board. `None`: it can't be told.
    pub fn gain(&self, a: &Action) -> Option<i32> {
        self.after(a, |v| v.standing()).map(|then| then - self.standing())
    }

    /// `f` of the duel as it is once `a` and what it starts are done.
    pub fn after<R>(&self, a: &Action, f: impl FnOnce(&View) -> R) -> Option<R> {
        let mut d = self.duel.clone();
        d.apply(a.clone()).ok()?;
        for _ in 0..200 {
            if d.is_over() || d.prompt().kind == PromptKind::Idle {
                return Some(f(&View::of(&d, self.me, self.t)));
            }
            let next = self.choice(&d);
            d.apply(next).ok()?;
        }
        None
    }

    /// Whether `a` puts a monster on the field that isn't there now. `None`:
    /// it can't be told.
    pub fn summons_any(&self, a: &Action) -> Option<bool> {
        let now = self.uids(self.me).into_iter().chain(self.uids(self.op)).collect::<Vec<_>>();
        self.after(a, |v| [v.me, v.op].into_iter().flat_map(|p| v.uids(p)).any(|u| !now.contains(&u)))
    }

    /// How much better the battle being fought goes for us with `a` than
    /// with nothing: a monster lost or destroyed counts 1, the Duel
    /// [`DUEL`]. `None`: there is none, or it can't be told (their monster is
    /// face-down).
    pub fn battle_gain(&self, a: &Action) -> Option<i32> {
        if self.battle()?.defender.is_some_and(|d| self.known(d).is_none()) {
            return None;
        }
        let score = |v: &View| {
            let duel = match &v.duel.result {
                Some(DuelResult::Win { winner, .. }) => if *winner == self.me { DUEL } else { -DUEL },
                _ => 0,
            };
            let left = |p| {
                let there = v.uids(p);
                self.uids(p).iter().filter(|u| there.contains(u)).count() as i32
            };
            duel + left(self.me) - left(self.op)
        };
        Some(self.after(a, score)? - self.after(&Action::Pass, score)?)
    }

    fn uids(&self, p: PlayerId) -> Vec<Uid> {
        self.duel.players[p].monsters.iter().flatten().map(|m| m.uid).collect()
    }

    fn choice(&self, d: &Duel) -> Action {
        let legal = d.legal_actions();
        if d.prompt().player != self.me {
            return fallback(&legal);
        }
        let v = View::new(d, self.t);
        if let Some((_, a, _)) = answer(d, &v, &legal) {
            return a;
        }
        match d.prompt().kind {
            PromptKind::Pick { .. } => classic::pick(&v, &legal).map_or_else(|| pick::pick(d, &legal), |(a, _)| a),
            PromptKind::ChooseTargets { .. } => {
                let acts: Vec<&Action> = legal.iter().filter(|a| matches!(a, Action::Activate { .. })).collect();
                // At theirs, if it can (Man-Eater Bug), as the rules would.
                let theirs = |a: &&&Action| aim::targets(a).iter().all(|r| r.player != self.me);
                let at_them: Vec<&Action> = acts.iter().filter(theirs).copied().collect();
                let acts = if at_them.is_empty() { acts } else { at_them };
                aim::target_choice(&v, &acts).map(|(a, _)| a).or_else(|| acts.first().map(|a| (*a).clone())).unwrap_or_else(|| fallback(&legal))
            }
            _ => fallback(&legal),
        }
    }

    /// The card (or sigil) `id` Fusion Summons.
    fn fuses(&self, id: CardId) -> bool {
        match self.duel.sigil_name(id) {
            Some(name) => sigils::FUSES.contains(&name),
            None => self.card(id).is_some_and(|c| c.effects.iter().any(|e| e.is_fusion())),
        }
    }

    /// A card in our hand or Spell/Trap Zones, or a sigil of ours, Fusion
    /// Summons.
    pub fn can_fuse(&self) -> bool {
        let set = self.spells(self.me).into_iter().filter_map(|r| self.id_at(r));
        let sigils = self.duel.players[self.me].sigils.iter().map(|c| c.id);
        self.hand().iter().copied().chain(set).chain(sigils).any(|id| self.fuses(id))
    }

    /// How much better off the best Fusion Summon we can start now leaves us.
    /// `None`: there is none.
    pub fn best_fusion(&self) -> Option<i32> {
        let fuses = |a: &Action| matches!(a, Action::Activate { .. }) && self.source_id(a).is_some_and(|id| self.fuses(id));
        self.duel.legal_actions().iter().filter(|a| fuses(a)).filter_map(|a| self.gain(a)).max()
    }

    /// Our board, hand and LP less theirs.
    fn standing(&self) -> i32 {
        if let Some(r) = &self.duel.result {
            return match r {
                DuelResult::Win { winner, .. } if *winner == self.me => WIN,
                DuelResult::Win { .. } => -WIN,
                DuelResult::Draw => 0,
            };
        }
        self.side(self.me) - self.side(self.op)
    }

    fn side(&self, p: PlayerId) -> i32 {
        let monsters: i32 = self.monsters(p).into_iter().map(|r| self.monster_value(r) - self.wasted_def(r)).sum();
        let cards = self.duel.players[p].hand.len() + self.spells(p).len();
        monsters + cards as i32 * CARD + self.grave(p).len() as i32 * GRAVE + self.lp(p) / LP
    }

    /// The DEF [`View::monster_value`] counts that a monster in Attack
    /// Position doesn't fight with.
    fn wasted_def(&self, r: crate::state::CardRef) -> i32 {
        if self.is_attack(r) { (self.def(r) - self.atk(r).max(0)).max(0) } else { 0 }
    }
}
