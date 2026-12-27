//! What the Zombie sigils of Spirit Mode do with a GY: which Traps answer a
//! monster coming back from one (Will-o'-the-Wisp), and which monsters go
//! there instead of being banished (Unmarked Grave).
//!
//! `sent_to_graveyard_instead_of_banished(<filter>)` asks before the monster
//! leaves, so that everything after it goes as it was decided. What would
//! banish one isn't known beforehand (a raised monster is banished whatever
//! takes it off the field), so each step is first tried on a copy of the
//! Duel that notes who would be: an action of an effect, a step of the Duel
//! outside effects, or what a player does (a Tribute, a cost).

use super::*;
use crate::script::op::{raises, rule};

/// What goes on once the question is answered.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum GraveFrom {
    /// The effect resolving: the action it was at.
    Effect,
    /// The Duel, which comes back to the same step.
    Open,
    /// What the player did.
    Action(Action),
}

#[derive(Debug, Clone, Default)]
struct Trial {
    /// The monsters that would be banished and could go to the GY.
    found: Vec<crate::pile::Uid>,
    /// Inside an effect's action, which asks for itself.
    muted: bool,
    /// The steps of the Duel's loop left to try (`None`: not tried by step).
    steps: Option<u8>,
}

#[derive(Debug, Clone, Default)]
pub(super) struct Unmarked {
    /// On a copy of the Duel only.
    trial: Option<Trial>,
    pub(super) asked: Option<GraveFrom>,
    /// The monsters that go to the GY instead, and those that don't.
    sent: Vec<crate::pile::Uid>,
    declined: Vec<crate::pile::Uid>,
    /// Those that went to a GY on their way elsewhere: still to be told.
    pub(super) told: Vec<(PlayerId, CardId)>,
}

impl Unmarked {
    /// On a copy that tries one step of the Duel's loop: that step is over.
    pub(super) fn step_over(&mut self) -> bool {
        let Some(n) = self.trial.as_mut().and_then(|t| t.steps.as_mut()) else { return false };
        let over = *n == 0;
        *n = n.saturating_sub(1);
        over
    }

    /// An action of an effect starts or is over: what the copy noted before.
    pub(super) fn mute(&mut self, muted: bool) -> bool {
        self.trial.as_mut().is_some_and(|t| std::mem::replace(&mut t.muted, muted))
    }

    /// The Duel waits for a player again: what was decided is over.
    pub(super) fn settled(&mut self) {
        if self.asked.is_none() {
            self.sent.clear();
            self.declined.clear();
        }
    }
}

impl Duel {
    /// The card activated at `at` answers a monster's Special Summon from
    /// `me`'s GY, or is chained to an effect that would Special Summon one
    /// from there (`answers_a_raise()`).
    pub(super) fn answers_a_raise(&self, at: CardRef, me: PlayerId) -> bool {
        let Some(k) = self.chain.iter().rposition(|l| l.source == at) else { return false };
        if k > 0 && self.would_raise(&self.chain[k - 1], me) {
            return true;
        }
        let Some(WindowCause::Summon(r) | WindowCause::WouldSummon(r)) = self.chain_cause else { return false };
        // Further up the chain, only a card that is about that Summon.
        let group = self.summoned_with(r);
        if k > 0 && !self.chain[k].trigger_card.is_some_and(|t| group.contains(&t)) {
            return false;
        }
        // A card comes back from its owner's GY.
        group.into_iter().any(|m| self.field_card(m).is_some_and(|f| f.revived) && self.owner_of(m) == me)
    }

    // ---- Unmarked Grave ----

    /// `moved`, a monster on its way out of a Monster Zone, is about to be
    /// banished: whether its player chose the GY for it. On a copy, noted.
    pub(super) fn grave_instead(&mut self, owner: PlayerId, moved: Card) -> bool {
        if self.lasting.unmarked.sent.contains(&moved.uid) {
            return true;
        }
        if self.lasting.unmarked.trial.is_some() && self.banisher().is_none() && !self.banished_by_count(owner, moved.id) && !self.card(moved.id).is_some_and(|c| c.is_token())
            && let Some(t) = self.lasting.unmarked.trial.as_mut().filter(|t| !t.muted)
        {
            t.found.push(moved.uid);
        }
        false
    }

    pub(super) fn stays_unbanished(&mut self, moved: Card) {
        self.lasting.unmarked.sent.retain(|&u| u != moved.uid);
        self.lasting.banish_leaving.retain(|&u| u != moved.uid);
    }

    /// `moved` goes to its owner's GY and isn't banished.
    pub(super) fn send_instead(&mut self, owner: PlayerId, moved: Card) {
        self.stays_unbanished(moved);
        let proper = self.lasting.taken_proper.contains(&moved.uid);
        self.put_in_grave(owner, moved, proper);
    }

    /// Whether the monster at `r` goes to the GY though it was to be
    /// banished.
    pub(super) fn chosen_for_grave(&self, r: CardRef) -> bool {
        self.tracked(r).is_some_and(|t| self.lasting.unmarked.sent.contains(&t.uid))
    }

    /// The monsters a sigil could send to the GY now, were they banished.
    fn savable(&self) -> Vec<CardRef> {
        if self.no_sigils() {
            return Vec::new();
        }
        let undecided = |r: CardRef| self.tracked(r).is_some_and(|t| !self.lasting.unmarked.sent.contains(&t.uid) && !self.lasting.unmarked.declined.contains(&t.uid));
        (0..2)
            .flat_map(|p| (0..MONSTER_ZONES).map(move |z| CardRef::monster(p, z)))
            .filter(|&r| self.field_card(r).is_some() && undecided(r) && self.sigil_rule(rule::GRAVE_INSTEAD, r))
            .collect()
    }

    /// Whether leaving the field, for whatever reason, banishes the monster
    /// at `r`.
    fn banished_if_it_leaves(&self, r: CardRef) -> bool {
        self.field_card(r).is_some_and(|m| {
            m.position.is_face_up() && (m.banish_leaving || self.card(m.card).is_some_and(|c| c.continuous().any(|c| matches!(c, Continuous::Rule { kind: rule::BANISHED_LEAVING, .. }))))
        })
    }

    pub(super) fn leaving_banishes_one(&self) -> bool {
        self.lasting.unmarked.trial.is_none() && (0..2).flat_map(|p| (0..MONSTER_ZONES).map(move |z| CardRef::monster(p, z))).any(|r| self.banished_if_it_leaves(r))
    }

    /// `run` is about to happen: whether a player must say first what becomes
    /// of a monster it would banish. `any`: it may banish one that leaving
    /// alone doesn't.
    pub(super) fn grave_asks(&mut self, from: GraveFrom, any: bool, run: impl FnOnce(&mut Duel)) -> bool {
        if self.lasting.unmarked.trial.is_some() {
            return false;
        }
        if self.lasting.unmarked.asked.is_some() {
            return true;
        }
        let savable = self.savable();
        if savable.is_empty() || !any && !savable.iter().any(|&r| self.banished_if_it_leaves(r)) {
            return false;
        }
        let mut d = self.clone();
        let steps = (from == GraveFrom::Open && any).then_some(1);
        d.lasting.unmarked.trial = Some(Trial { steps, ..Trial::default() });
        run(&mut d);
        let found = d.lasting.unmarked.trial.take().unwrap_or_default().found;
        let hit: Vec<CardRef> = savable.into_iter().filter(|&r| self.tracked(r).is_some_and(|t| found.contains(&t.uid))).collect();
        let Some(p) = [self.turn_player, opponent(self.turn_player)].into_iter().find(|&p| hit.iter().any(|r| r.player == p)) else { return false };
        let options: Vec<CardRef> = hit.into_iter().filter(|r| r.player == p).collect();
        let sigil = self.sigil_rule_at(rule::GRAVE_INSTEAD, options[0]).and_then(|(at, _)| self.card_at(at)).unwrap_or_default();
        let prompt = match options[..] {
            [r] => format!("\"{}\" would be banished: choose it to send it to the GY instead, or Done to let it be banished", self.card_at(r).and_then(|id| self.card(id)).map_or("", |c| c.name.as_str())),
            _ => "These monsters would be banished: choose 1 to send to the GY instead, or Done to let them be banished".to_string(),
        };
        self.picking = Some(Picking { good: true, ..Picking::new(p, sigil, prompt, options, 0, 1) });
        self.lasting.unmarked.asked = Some(from);
        true
    }

    /// The answer: the monster at `chosen` goes to the GY, or none does.
    pub(super) fn grave_answered(&mut self, chosen: Option<CardRef>, ev: &mut Vec<Event>) {
        let Some(asked) = self.picking.take() else { return };
        let from = self.lasting.unmarked.asked.take();
        match chosen.and_then(|r| Some((r, self.tracked(r)?.uid))) {
            Some((r, uid)) => {
                self.use_sigil_rule(rule::GRAVE_INSTEAD, r);
                ev.push(Event::SigilApplied { player: asked.player, card: asked.card });
                self.lasting.unmarked.sent.push(uid);
            }
            None => {
                let all: Vec<_> = asked.options.iter().filter_map(|&r| self.tracked(r)).map(|t| t.uid).collect();
                self.lasting.unmarked.declined.extend(all);
            }
        }
        match from {
            Some(GraveFrom::Effect) => self.resolve_chain(ev),
            Some(GraveFrom::Action(a)) => self.act(a, ev),
            _ => {}
        }
    }

    /// `action` happens, once nothing is left to ask about it.
    pub(super) fn act(&mut self, action: Action, ev: &mut Vec<Event>) {
        let a = action.clone();
        if !self.grave_asks(GraveFrom::Action(action.clone()), false, |d| d.apply_action(a, &mut Vec::new())) {
            self.apply_action(action, ev);
        }
    }

    // ---- Family Plot ----

    /// The monsters in `p`'s GY that can be banished as Tributes for the
    /// Tribute Summon of the monster in their hand at `hand`, as
    /// `action::tribute_ref` numbers them.
    pub(super) fn grave_tributes(&self, p: PlayerId, hand: CardRef) -> Vec<usize> {
        if self.grave_banish_banned(p) || self.grave_locked(p) || !self.sigil_rule(rule::GRAVE_TRIBUTES, hand) {
            return Vec::new();
        }
        let grave = &self.players[p].graveyard;
        (0..grave.len()).filter(|&i| grave.get(i).and_then(|&id| self.card(id)).is_some_and(|c| c.is_monster())).map(|i| crate::action::GRAVE_TRIBUTE + i).collect()
    }

    // ---- Will-o'-the-Wisp ----

    /// The effect of `l` would Special Summon a monster from `p`'s GY, or
    /// could.
    fn would_raise(&self, l: &Link, p: PlayerId) -> bool {
        let Some(e) = self.link_effect(l).and_then(|e| self.script_of(e, l.card)).map(|(s, i)| s.effects[i].raises) else { return false };
        let own = if l.player == p { raises::USER } else { raises::OPP };
        let there = |r: Option<CardRef>| r.is_some_and(|r| r.loc == Location::Grave && r.player == p);
        e & own != 0
            || e & raises::TARGET != 0 && l.targets.iter().any(|&(_, _, t)| there(self.find(t)))
            || e & raises::EVENT != 0 && there(l.trigger_id.and_then(|t| self.find(t)))
            || e & raises::THIS != 0 && there(l.is.and_then(|t| self.find(t)))
    }
}
