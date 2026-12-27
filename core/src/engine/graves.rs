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
use crate::script::op::{players_rule, raises, rule};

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
        if k > 0 && self.would_raise(&self.chain[k - 1], self.sigil_graveyard(me)) {
            return true;
        }
        let Some(WindowCause::Summon(r) | WindowCause::WouldSummon(r)) = self.chain_cause else { return false };
        // Further up the chain, only a card that is about that Summon.
        let group = self.summoned_with(r);
        if k > 0 && !self.chain[k].trigger_card.is_some_and(|t| group.contains(&t)) {
            return false;
        }
        // A card comes back from its owner's GY.
        let whose = self.sigil_graveyard(me);
        group.into_iter().any(|m| self.field_card(m).is_some_and(|f| f.revived) && self.owner_of(m) == whose)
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

    /// The monsters in `p`'s GY (or the one their sigils use) that can be
    /// banished as Tributes for the Tribute Summon of the monster in their hand at `hand`, as
    /// `action::tribute_ref` numbers them.
    pub(super) fn grave_tributes(&self, p: PlayerId, hand: CardRef) -> Vec<usize> {
        let whose = self.sigil_graveyard(p);
        if self.grave_banish_banned(p) || self.grave_locked(whose) || !self.sigil_rule(rule::GRAVE_TRIBUTES, hand) {
            return Vec::new();
        }
        let grave = &self.players[whose].graveyard;
        let first = if whose == p { crate::action::GRAVE_TRIBUTE } else { crate::action::THEIR_GRAVE_TRIBUTE };
        (0..grave.len()).filter(|&i| grave.get(i).and_then(|&id| self.card(id)).is_some_and(|c| c.is_monster())).map(|i| first + i).collect()
    }

    // ---- Vampire Lord ----

    /// Whose GY `p`'s sigils and groups use as theirs.
    pub(super) fn sigil_graveyard(&self, p: PlayerId) -> PlayerId {
        if self.has_players_rule(p, players_rule::FEEDS_ON_OPPONENT) { opponent(p) } else { p }
    }

    /// The monsters in `p`'s GY are Zombies too, for their opponent's
    /// passive.
    pub(super) fn grave_is_zombie(&self, p: PlayerId) -> bool {
        self.has_players_rule(opponent(p), players_rule::THEIR_GRAVE_IS_ZOMBIE)
    }

    // ---- Skull Servant ----

    /// The effect of one of `p`'s sigils with a rule of `kind`, which holds
    /// for `r` (`None`: for the sigil itself), if it can be used.
    fn own_sigil_rule(&self, p: PlayerId, kind: u16, r: Option<CardRef>) -> Option<(CardRef, usize)> {
        (0..self.players[p].sigils.len()).map(|i| CardRef::sigil(p, i)).find_map(|at| {
            let effects = &self.card(self.card_at(at)?)?.effects;
            let holds = |c: &Continuous| matches!(*c, Continuous::Rule { kind: x, pred } if x == kind && self.script_pred_on(at, pred, r.unwrap_or(at)));
            effects.iter().enumerate().find(|(k, e)| e.continuous.iter().any(holds) && !self.sigil_used(at, *k)).map(|(k, _)| (at, k))
        })
    }

    /// The monsters in `p`'s GY they can Normal Summon as if they were in
    /// their hand.
    pub(super) fn summonable_graves(&self, p: PlayerId) -> Vec<usize> {
        if self.players[p].sigils.is_empty() || self.grave_locked(p) {
            return Vec::new();
        }
        let grave = &self.players[p].graveyard;
        let monster = |i: &usize| grave.get(*i).and_then(|&id| self.card(id)).is_some_and(|c| c.is_monster());
        (0..grave.len()).filter(monster).filter(|&i| self.own_sigil_rule(p, rule::NORMAL_FROM_GRAVE, Some(CardRef::grave(p, i))).is_some()).collect()
    }

    /// The Normal Summons (no Sets) of the monsters in `p`'s GY: what `make`
    /// gives for each on a copy of the Duel where it is the last card in
    /// their hand.
    pub(super) fn grave_summons(&self, p: PlayerId, out: &mut Vec<Action>, make: impl Fn(&Duel, usize, &mut Vec<Action>)) {
        use crate::action::{GRAVE_HAND, GRAVE_TRIBUTE, THEIR_GRAVE_TRIBUTE};
        let from = self.summonable_graves(p);
        if from.is_empty() {
            return;
        }
        let mut d = self.clone();
        let last = d.players[p].hand.len();
        for g in from {
            let card = d.players[p].graveyard.remove(g);
            d.players[p].hand.put_back(last, card);
            let mut acts = Vec::new();
            make(&d, last, &mut acts);
            let card = d.players[p].hand.remove(last);
            d.players[p].graveyard.put_back(g, card);
            for a in acts {
                let Action::NormalSummon { mut tributes, .. } = a else { continue };
                // The Tributes in the GY after it are one further.
                for z in &mut tributes {
                    if (GRAVE_TRIBUTE + g..THEIR_GRAVE_TRIBUTE).contains(z) {
                        *z += 1;
                    }
                }
                out.push(Action::NormalSummon { hand_idx: GRAVE_HAND + g, tributes });
            }
        }
    }

    /// The monster at `g` in `p`'s GY, about to be Normal Summoned, goes to
    /// their hand for it: where, and its Tributes as they are numbered now.
    pub(super) fn grave_to_hand(&mut self, p: PlayerId, g: usize, tributes: &[usize], ev: &mut Vec<Event>) -> Option<(usize, Vec<usize>)> {
        use crate::action::{GRAVE_TRIBUTE, THEIR_GRAVE_TRIBUTE};
        let (sigil, _) = self.own_sigil_rule(p, rule::NORMAL_FROM_GRAVE, Some(CardRef::grave(p, g)))?;
        let card = self.card_at(sigil)?;
        let (moved, _) = self.take(CardRef::grave(p, g), ev)?;
        self.lasting.summoned_from_grave = Some(moved.uid);
        ev.push(Event::SigilApplied { player: p, card });
        self.players[p].hand.push(moved);
        let after = |z: usize| if (GRAVE_TRIBUTE + g + 1..THEIR_GRAVE_TRIBUTE).contains(&z) { z - 1 } else { z };
        Some((self.players[p].hand.len() - 1, tributes.iter().map(|&z| after(z)).collect()))
    }

    /// `p` is about to draw from an empty Deck: their GY and banished cards
    /// are shuffled into it, if a sigil of theirs does that.
    pub(super) fn refill_deck(&mut self, p: PlayerId, ev: &mut Vec<Event>) {
        if self.players[p].graveyard.is_empty() && self.players[p].banished.is_empty() {
            return;
        }
        let Some((at, effect)) = self.own_sigil_rule(p, rule::REFILLS_DECK, None) else { return };
        let Some(card) = self.card_at(at) else { return };
        self.count_use(p, at, card, effect);
        self.deed(p, "deck_refilled");
        ev.push(Event::SigilApplied { player: p, card });
        let grave = (0..self.players[p].graveyard.len()).map(|i| CardRef::grave(p, i));
        let all: Vec<CardRef> = grave.chain((0..self.players[p].banished.len()).map(|i| CardRef::new(p, Location::Banished, i))).collect();
        for (_, moved, _, owner) in self.take_all(&all, ev) {
            let card = moved.id;
            if self.card(card).is_some_and(|c| c.is_extra_deck()) {
                self.players[owner].extra.push(moved);
                ev.push(Event::ReturnedToExtra { player: owner, card });
            } else {
                self.players[owner].deck.push(moved);
                ev.push(Event::ReturnedToDeck { player: owner, card, bottom: false });
            }
        }
        self.shuffle_deck(p);
        ev.push(Event::DeckShuffled { player: p });
    }

    // ---- Pumpking the King of Ghosts ----

    /// What answers the monster at `r` being destroyed or Tributed, as it is
    /// on the field.
    pub(super) fn lost_to(&self, r: CardRef) -> Vec<Todo> {
        let news = super::sigils::News { batch: self.lasting.batch, ..super::sigils::News::amount(self.level_of(r) as i32) };
        self.sigils_answering(crate::script::op::event::DESTROYED_OR_TRIBUTED, r.player, 0, Some(r), news)
    }

    // ---- Will-o'-the-Wisp ----

    /// The effect of `l` would Special Summon a monster from `p`'s GY, or
    /// could.
    fn would_raise(&self, l: &Link, p: PlayerId) -> bool {
        let Some(e) = self.link_effect(l).and_then(|e| self.script_of(e, l.card)).map(|(s, i)| s.effects[i].raises) else { return false };
        let own = if l.player == p { raises::USER } else { raises::OPP };
        let there = |r: Option<CardRef>| r.is_some_and(|r| r.loc == Location::Grave && r.player == p);
        e & own != 0
            || e & raises::SIGILS != 0 && self.sigil_graveyard(l.player) == p
            || e & raises::TARGET != 0 && l.targets.iter().any(|&(_, _, t)| there(self.find(t)))
            || e & raises::EVENT != 0 && there(l.trigger_id.and_then(|t| self.find(t)))
            || e & raises::THIS != 0 && there(l.is.and_then(|t| self.find(t)))
    }
}
