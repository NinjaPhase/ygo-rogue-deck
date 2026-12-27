//! `equip_sent_instead(<filter>)` (Dented Shield): a monster that would be
//! destroyed stays, an Equip Card on it sent to the GY instead. Its player
//! chooses the Equip Card, or none, before anything is destroyed.
//! `rider_sent_instead(<filter>)` (Leap Clear) is the same for the focus
//! monsters Dragonriders equipped to it.
//!
//! A destruction by battle and one by an effect's `destroy(...)` ask before
//! they start. Any other (a rule, a card that leaves and takes the monster
//! with it) puts the monster in [`Shield::waiting`] and asks as soon as the
//! Duel can.

use super::*;
use crate::script::op::rule;

/// Where the question came up: what goes on once it is answered.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum ShieldFrom {
    /// The effect resolving, asked again.
    Effect,
    /// Between two Chain Links.
    Chain,
    /// The Damage Step, or the open Duel.
    Open,
}

/// A monster whose destruction waits for the question.
#[derive(Debug, Clone)]
pub(super) struct Waiting {
    pub(super) is: Tracked,
    pub(super) banish: bool,
    /// Whose effect destroys it, and which card's.
    by: Option<PlayerId>,
    card: Option<CardId>,
}

#[derive(Debug, Clone, Default)]
pub(super) struct Shield {
    pub(super) asked: Option<ShieldFrom>,
    /// The chain resolving goes on after a question between two links.
    pub(super) resuming: bool,
    /// Who said no, for the destruction asked about now.
    declined: [bool; 2],
    /// The monsters saved from it: where they were.
    saved: Vec<(Tracked, CardRef)>,
    pub(super) waiting: Vec<Waiting>,
    /// Monsters no longer asked about: they are being destroyed.
    passed: Vec<Tracked>,
    /// On a copy of the Duel only: the monsters nothing else saved.
    trial: Option<Vec<CardRef>>,
}

impl Shield {
    /// `t` is destroyed with no question, till [`Self::passed_by`].
    pub(super) fn passing(&mut self, t: Option<Tracked>) {
        self.passed.extend(t);
    }

    pub(super) fn passed_by(&mut self, t: Option<Tracked>) {
        self.passed.retain(|&x| Some(x) != t);
    }
}

impl Duel {
    /// What can go instead of the monster at `r`: by which sigil's rule, and
    /// the Equip Cards on it.
    fn shields_of(&self, r: CardRef) -> Vec<(CardRef, u16, Vec<CardRef>)> {
        if self.no_sigils() {
            return Vec::new();
        }
        let of = |kind: u16, cards: Vec<CardRef>| self.sigil_rule_at(kind, r).map(|(at, _)| (at, kind, cards));
        // The one with no limit first: it is the one used.
        [of(rule::RIDER_SENT_INSTEAD, self.riders_of(r)), of(rule::EQUIP_SENT_INSTEAD, self.equips_of(r).into_iter().map(|(_, at)| at).collect())].into_iter().flatten().filter(|s| !s.2.is_empty()).collect()
    }

    /// The first question about `dying`, destroyed together: its player, the
    /// sigil, and the Equip Cards to choose from. Not those destroyed too.
    fn shield_options(&self, dying: &[CardRef]) -> Option<(PlayerId, CardId, Vec<CardRef>)> {
        [self.turn_player, opponent(self.turn_player)].into_iter().filter(|&p| !self.lasting.shield.declined[p]).find_map(|p| {
            let mut sigil = None;
            let mut equips = Vec::new();
            for &r in dying.iter().filter(|r| r.loc == Location::Monster) {
                for (at, _, cards) in self.shields_of(r).into_iter().filter(|s| s.0.player == p) {
                    for e in cards.into_iter().filter(|e| !dying.contains(e)) {
                        sigil = sigil.or(self.card_at(at));
                        if !equips.contains(&e) {
                            equips.push(e);
                        }
                    }
                }
            }
            sigil.filter(|_| !equips.is_empty()).map(|id| (p, id, equips))
        })
    }

    /// Ask about `dying`, if there is something to ask.
    fn ask_shield(&mut self, dying: &[CardRef], from: ShieldFrom) -> bool {
        let Some((p, sigil, options)) = self.shield_options(dying) else { return false };
        let mut names: Vec<String> = Vec::new();
        for &e in &options {
            if let Some(name) = self.equipped_monster(e).and_then(|m| self.card_at(m)).and_then(|id| self.card(id)).map(|c| format!("\"{}\"", c.name))
                && !names.contains(&name)
            {
                names.push(name);
            }
        }
        let riders = options.iter().all(|&e| self.field_card(e).is_some_and(|f| f.rider));
        let what = if riders { "the focus monster" } else { "1 Equip Card" };
        let prompt = format!("{} would be destroyed: send {what} equipped to it to the GY instead, or Done to send none", names.join(" or "));
        self.picking = Some(Picking { good: true, ..Picking::new(p, sigil, prompt, options, 0, 1) });
        self.lasting.shield.asked = Some(from);
        true
    }

    /// The answer: the Equip Card at `equip` goes instead of its monster, or
    /// (`None`) nothing does.
    pub(super) fn shield_answered(&mut self, equip: Option<CardRef>, ev: &mut Vec<Event>) {
        let p = self.picking.take().map_or(self.turn_player, |p| p.player);
        let from = self.lasting.shield.asked.take();
        match equip.and_then(|e| Some((e, self.equipped_monster(e)?))) {
            Some((e, m)) => {
                if let Some((by, kind, _)) = self.shields_of(m).into_iter().find(|s| s.2.contains(&e)) {
                    self.tell_saved(m, by, false, ev);
                    self.use_sigil_rule(kind, m);
                }
                let is = self.tracked(m);
                self.lasting.shield.saved.extend(is.map(|t| (t, m)));
                self.send_to_grave(e, ev);
            }
            None => self.lasting.shield.declined[p] = true,
        }
        match from {
            Some(ShieldFrom::Effect) => self.resolve_chain(ev),
            Some(ShieldFrom::Chain) => {
                self.lasting.shield.resuming = true;
                self.resolve_chain(ev);
            }
            _ => {}
        }
    }

    /// The destruction asked about is decided: the places of the monsters
    /// saved from it.
    pub(super) fn shield_done(&mut self) -> Vec<CardRef> {
        self.lasting.shield.declined = [false; 2];
        std::mem::take(&mut self.lasting.shield.saved).into_iter().map(|(_, r)| r).collect()
    }

    /// The monsters `what` an effect destroys together: whether a question
    /// about them comes first. Tried on a copy of the Duel, so that one
    /// something else saves isn't asked about.
    pub(super) fn shield_effect(&mut self, what: &[CardRef], banish: bool, to_top: bool, link: Option<usize>) -> bool {
        if self.lasting.shield.trial.is_some() {
            return false;
        }
        let saved: Vec<CardRef> = self.lasting.shield.saved.iter().map(|&(_, r)| r).collect();
        let spared = |r: &CardRef| r.loc == Location::Monster && self.spared.iter().any(|s| Some(s.link) == link && s.player == r.player);
        let what: Vec<CardRef> = what.iter().copied().filter(|r| is_field(r.loc) && !saved.contains(r) && !spared(r)).collect();
        if self.shield_options(&what).is_none() {
            return false;
        }
        let mut d = self.clone();
        d.lasting.shield.trial = Some(Vec::new());
        d.lasting.destroying = what.clone();
        for &r in &what {
            d.destroy_to_top = to_top;
            d.destroy_as(r, false, banish, &mut Vec::new());
            d.destroy_to_top = false;
        }
        let hit = d.lasting.shield.trial.unwrap_or_default();
        // Its Equip Cards that go too are no choice.
        let dying: Vec<CardRef> = what.into_iter().filter(|r| r.loc != Location::Monster || hit.contains(r)).collect();
        self.ask_shield(&dying, ShieldFrom::Effect)
    }

    /// The monsters `dying` by battle: whether a question comes first. Not
    /// one whose own card goes instead (Relinquished, Mirror of Yata).
    pub(super) fn shield_battle(&mut self, dying: &[CardRef]) -> bool {
        let yata = self.live_rules(rule::EQUIP_DESTROYED_INSTEAD);
        let saved: Vec<CardRef> = self.lasting.shield.saved.iter().map(|&(_, r)| r).collect();
        let dying: Vec<CardRef> = dying
            .iter()
            .copied()
            .filter(|&r| !saved.contains(&r) && self.battle_substitute(r).is_none() && self.union_shield(r, true).is_none() && !yata.iter().any(|&(src, pred)| self.script_pred_on(src, pred, r)))
            .collect();
        self.ask_shield(&dying, ShieldFrom::Open)
    }

    /// These are destroyed now, with no more questions.
    pub(super) fn shield_pass(&mut self, what: &[CardRef]) {
        self.lasting.shield.passed = what.iter().filter(|r| r.loc == Location::Monster).filter_map(|&r| self.tracked(r)).collect();
    }

    /// Nothing else saves the monster at `r` from being destroyed: whether
    /// that waits for the question.
    pub(super) fn shield_waits(&mut self, r: CardRef, banish: bool) -> bool {
        if r.loc != Location::Monster {
            return false;
        }
        if let Some(hit) = self.lasting.shield.trial.as_mut() {
            hit.push(r);
            return false;
        }
        let Some(is) = self.tracked(r) else { return false };
        if self.lasting.shield.passed.contains(&is) {
            return false;
        }
        if self.lasting.shield.waiting.iter().any(|w| w.is == is) {
            return true;
        }
        if self.shields_of(r).iter().all(|s| s.2.iter().all(|e| self.lasting.destroying.contains(e))) {
            return false;
        }
        let (by, card) = (self.effect_player, self.lasting.effect_card);
        self.lasting.shield.waiting.push(Waiting { is, banish, by, card });
        true
    }

    /// The monsters waiting: ask about them, or destroy them. Whether a
    /// player must answer.
    pub(super) fn shield_next(&mut self, from: ShieldFrom, ev: &mut Vec<Event>) -> bool {
        while !self.lasting.shield.waiting.is_empty() {
            let saved: Vec<Tracked> = self.lasting.shield.saved.iter().map(|&(t, _)| t).collect();
            self.lasting.shield.waiting.retain(|w| !saved.contains(&w.is));
            let there: Vec<(CardRef, Waiting)> =
                self.lasting.shield.waiting.iter().filter_map(|w| Some((self.find(w.is).filter(|r| r.loc == Location::Monster)?, w.clone()))).collect();
            let dying: Vec<CardRef> = there.iter().map(|x| x.0).collect();
            if self.ask_shield(&dying, from) {
                return true;
            }
            self.shield_done();
            self.lasting.shield.waiting.clear();
            let was = (self.effect_player, self.lasting.effect_card);
            for (_, w) in there {
                let Some(r) = self.find(w.is).filter(|r| r.loc == Location::Monster) else { continue };
                (self.effect_player, self.lasting.effect_card) = (w.by, w.card);
                self.shield_pass(&[r]);
                self.destroy_as(r, false, w.banish, ev);
            }
            self.lasting.shield.passed.clear();
            (self.effect_player, self.lasting.effect_card) = was;
        }
        false
    }
}
