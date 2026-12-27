//! Spelleater (Spirit Mode, `docs/spirit/sigils/12_dragons.md`): Dragon
//! monsters equipped with Normal Spell Cards that apply them again (rules
//! `spelleater-...`, CARD_INTERPRETATIONS.md section 14).

use super::ctx::Ctx;
use super::sigils::News;
use super::types::Picking;
use super::*;
use crate::script::op::{event, players_rule, rule};

/// The Spell Counters its effect removes.
const PRICE: u32 = 3;
/// The Spell Counters the group places on a monster at most, and at Rank III.
const HELD: u32 = 3;
const MORE_HELD: u32 = 4;

/// Spelleater's effect being used: what its player still says before it goes
/// on the chain.
#[derive(Debug, Clone)]
pub(super) struct Spitting {
    source: CardRef,
    effect: usize,
    /// The Spell Card's place on the field, then what was picked for it.
    targets: Vec<CardRef>,
    /// 1 more Spell Counter instead of the Spell Card's cost.
    free: Option<bool>,
    /// Where the Spell Counters come from: a card, or the Duel Spirit.
    from: Vec<Option<CardRef>>,
    /// The Spell Card stays equipped (Never Full).
    stays: Option<bool>,
}

impl Duel {
    /// `p`'s Spelleater and its Rank: `None` while it isn't active.
    fn spelleater(&self, p: PlayerId) -> Option<(CardRef, u32)> {
        (0..self.players[p].sigils.len())
            .map(|i| CardRef::sigil(p, i))
            .find(|&r| self.sigil_card(r).is_some_and(|s| s.id == "spelleater"))
            .map(|r| (r, self.rank_at(r)))
            .filter(|&(_, rank)| rank > 0)
    }

    pub(super) fn spelleater_rank(&self, p: PlayerId) -> u32 {
        self.spelleater(p).map_or(0, |(_, rank)| rank)
    }

    pub(super) fn is_normal_spell(&self, id: CardId) -> bool {
        use crate::card::Subtype::*;
        self.card(id).is_some_and(|c| c.kind == CardKind::Spell && !c.subtypes.iter().any(|s| matches!(s, Continuous | Equip | Field | QuickPlay | Ritual)))
    }

    /// The Normal Spell Cards equipped to the monster at `r`.
    fn swallowed_on(&self, r: CardRef) -> Vec<CardRef> {
        if r.loc != Location::Monster {
            return Vec::new();
        }
        self.equips_of(r).into_iter().map(|(_, at)| at).filter(|&at| self.field_card(at).is_some_and(|f| f.swallowed)).collect()
    }

    /// The first of them.
    pub(super) fn swallowed_by(&self, r: CardRef) -> Option<CardRef> {
        self.swallowed_on(r).into_iter().next()
    }

    /// `p` controls the face-up Dragon at `r`, and it has room for a Spell
    /// Card.
    pub(super) fn can_swallow(&self, r: CardRef, p: PlayerId) -> bool {
        r.loc == Location::Monster && r.player == p && self.field_card(r).is_some_and(|m| m.position.is_face_up()) && self.is_dragon(r) && self.swallowed_on(r).len() < self.stomachs(p)
    }

    fn swallowers(&self, p: PlayerId) -> Vec<CardRef> {
        (0..MONSTER_ZONES).map(|z| CardRef::monster(p, z)).filter(|&r| self.can_swallow(r, p)).collect()
    }

    /// The most Spell Counters the monster at `r` holds for the Spell Card it
    /// is equipped with.
    pub(super) fn swallowed_counters(&self, r: CardRef) -> Option<u32> {
        let at = self.swallowed_by(r)?;
        Some(if self.spelleater_rank(at.player) >= 3 { MORE_HELD } else { HELD })
    }

    // ---- Equipping one ----

    /// The Normal Spell Card of `link` resolved: it stays on the field while
    /// its player (or with Magpie Feather their opponent) says whether one of
    /// their Dragons is equipped with it.
    pub(super) fn hold_for_dragon(&mut self, link: &Link) -> bool {
        if self.no_sigils() || !self.is_normal_spell(link.card) {
            return false;
        }
        for p in [link.player, opponent(link.player)] {
            let theirs = p != link.source.player;
            if p != link.player && !self.has_players_rule(p, players_rule::OPPONENTS_SPELLS_TOO)
                || self.swallowers(p).is_empty()
                || theirs && self.players[p].free_spell_trap_zone().is_none()
            {
                continue;
            }
            let found = self.sigils_answering(event::NORMAL_SPELL_RESOLVED, p, 0, Some(link.source), News::default());
            if !found.is_empty() {
                self.lasting.sigils.swallowing = found;
                self.lasting.sigils.held.extend(link.is);
                return true;
            }
        }
        false
    }

    /// What waits for that answer triggers, after all else that answers the
    /// Spell Card (so it is asked first).
    pub(super) fn ask_dragons(&mut self) {
        let found = std::mem::take(&mut self.lasting.sigils.swallowing);
        self.sigils_trigger(found);
    }

    /// Cards still held with nobody left to ask go to the GY: whether any.
    pub(super) fn release_held(&mut self, ev: &mut Vec<Event>) -> bool {
        let held = std::mem::take(&mut self.lasting.sigils.held);
        let mut any = false;
        for t in held {
            if let Some(r) = self.find(t).filter(|r| r.loc == Location::SpellTrap && self.field_card(*r).is_some_and(|f| f.equipped_to.is_none())) {
                self.held_to_grave(r, ev);
                any = true;
            }
        }
        any
    }

    /// The Spell Card held at `r` goes to the GY after all: what else answers
    /// its resolution finds it there.
    fn held_to_grave(&mut self, r: CardRef, ev: &mut Vec<Event>) {
        let Some(uid) = self.tracked(r).map(|t| t.uid) else { return };
        self.send_to_grave(r, ev);
        let at = self.gone_to(uid);
        let is = at.and_then(|r| self.tracked(r));
        let waiting = self.todo.iter_mut().chain(&mut self.spawned).chain(&mut self.lasting.sigils.after_chain);
        for t in waiting {
            if let Todo::Effect(c) | Todo::Unchained(c) = t
                && c.trigger_id.is_some_and(|t| t.uid == uid)
            {
                (c.trigger_card, c.trigger_id) = (at, is);
            }
        }
    }

    /// `swallow_spell(card)`: its player says which Dragon is equipped with
    /// the Spell Card at `r`, or none. `false`: it waits for the answer.
    pub(super) fn swallow_spell(&mut self, r: CardRef, ctx: &mut Ctx, ev: &mut Vec<Event>) -> bool {
        let me = ctx.me;
        if r.loc != Location::SpellTrap || self.field_card(r).is_none() {
            return true;
        }
        if let Some(t) = self.tracked(r) {
            self.lasting.sigils.held.retain(|&h| h != t);
        }
        let hosts = self.swallowers(me);
        let host = ctx.picked.first().copied().filter(|h| hosts.contains(h));
        if host.is_none() && !ctx.pick_done && !hosts.is_empty() {
            let name = self.card_at(r).and_then(|id| self.card(id)).map(|c| c.name.clone()).unwrap_or_default();
            self.picking = Some(Picking { good: true, ..Picking::new(me, ctx.card, format!("Choose a Dragon monster to equip \"{name}\" to, or Done"), hosts, 0, 1) });
            return false;
        }
        match host {
            Some(host) => self.equip_swallowed(r, host, me, ev),
            None => {
                // Not used this turn.
                if let Some(t) = ctx.this {
                    self.unuse_sigil(t);
                }
                self.held_to_grave(r, ev);
            }
        }
        true
    }

    /// The Spell Card at `r` (on the field, or in the hand) becomes an Equip
    /// Card of `me`'s on the monster at `host`.
    pub(super) fn equip_swallowed(&mut self, r: CardRef, host: CardRef, me: PlayerId, ev: &mut Vec<Event>) {
        let (Some(to), Some(id)) = (self.tracked(host), self.card_at(host)) else { return };
        let at = if r.loc == Location::SpellTrap && r.player == me {
            r
        } else {
            let Some(zone) = self.players[me].free_spell_trap_zone() else {
                if is_field(r.loc) {
                    self.held_to_grave(r, ev);
                }
                return;
            };
            let owner = self.owner_of(r);
            let card = if r.loc == Location::SpellTrap {
                // It changes sides, and never leaves the field.
                self.players[r.player].spell_traps[r.idx].take()
            } else {
                self.take(r, ev).map(|(moved, _)| FieldCard::placed(moved, Position::FaceUpAttack, self.turn))
            };
            let Some(mut f) = card else { return };
            f.owner = (owner != me).then_some(owner);
            self.players[me].spell_traps[zone] = Some(f);
            CardRef::spell_trap(me, zone)
        };
        let Some(f) = self.field_card_mut(at) else { return };
        f.equipped_to = Some(to);
        f.swallowed = true;
        let card = f.card;
        self.deed(me, "dragon_swallowed_spell");
        self.note_swallowed(me, card, host);
        ev.push(Event::Equip { player: me, card, to: host });
        self.spawn_trigger(host, id, Trigger::Equipped, Some(at));
        self.happenings.push(Happening::Equipped { at: host, card: id });
        self.equip_news(me, card, false);
    }

    // ---- Applying it again ----

    /// The effect at `source` is the one that applies the Spell Card's.
    pub(super) fn spits(&self, source: CardRef, eff: &EffectDecl) -> bool {
        source.loc == Location::Sigil && eff.trigger == Trigger::Quick && self.sigil_card(source).is_some_and(|s| s.id == "spelleater")
    }

    /// When it can be used: as a Spell Card in its player's Main Phase, and
    /// at Rank II in their opponent's turn too.
    pub(super) fn spit_timing(&self, p: PlayerId) -> bool {
        if self.turn_player == p {
            self.window.is_none() && self.chain.is_empty() && matches!(self.phase, Phase::Main1 | Phase::Main2)
        } else {
            self.spelleater_rank(p) >= 2
        }
    }

    /// Where `p` can remove Spell Counters from for the monster at `host`:
    /// it, or with Deep Gullet any of their cards and their Duel Spirit.
    fn spit_counters(&self, p: PlayerId, host: CardRef, taken: &[Option<CardRef>]) -> Vec<(Option<CardRef>, u32)> {
        let anywhere = self.has_players_rule(p, players_rule::COUNTERS_FROM_ANYWHERE);
        let mut all: Vec<(Option<CardRef>, u32)> = if anywhere {
            let mut all: Vec<_> = self.field_refs(p).into_iter().map(|r| (Some(r), self.field_card(r).filter(|f| f.position.is_face_up()).map_or(0, |f| f.spell_counters))).collect();
            all.sort_by_key(|&(r, _)| r != Some(host));
            all.push((None, self.spirit_counters(p)));
            all
        } else {
            vec![(Some(host), self.field_card(host).map_or(0, |f| f.spell_counters))]
        };
        for (r, n) in &mut all {
            *n = n.saturating_sub(taken.iter().filter(|t| *t == r).count() as u32);
        }
        all.retain(|&(_, n)| n > 0);
        all
    }

    /// The Spell Card at `at` can be applied now with these picks: paying
    /// its cost, and with 1 more Spell Counter instead of it.
    fn spit_ways(&self, p: PlayerId, at: CardRef) -> [Vec<Vec<CardRef>>; 2] {
        let none = [Vec::new(), Vec::new()];
        let Some(host) = self.equipped_monster(at) else { return none };
        let Some(m) = self.field_card(host).filter(|m| host.player == p && m.position.is_face_up()) else { return none };
        let own = self.turn_player == p;
        if m.spell_breathed_turn == Some(self.turn)
            || own && m.attacked_this_turn
            || m.breathed_turn == Some(self.turn) && !self.has_players_rule(p, players_rule::BREATHES_AFTER_SPELL)
        {
            return none;
        }
        let have: u32 = self.spit_counters(p, host, &[]).iter().map(|&(_, n)| n).sum();
        let Some(eff) = self.card_at(at).and_then(|id| self.card(id)?.effects.get(self.activation_effect(id)?)) else { return none };
        if have < PRICE {
            return none;
        }
        // Not the card itself: it is in the GY by then.
        let ways = |d: &Self| -> Vec<Vec<CardRef>> { d.target_options(eff, p, at, None).into_iter().filter(|t| !t.contains(&at)).collect() };
        let paid = ways(self);
        let free = if have > PRICE && self.spelleater_rank(p) >= 3 && self.cost_can_be_waived(eff, self.card_at(at).unwrap_or_default(), p, at) {
            self.waived.set(true);
            let free = ways(self);
            self.waived.set(false);
            free
        } else {
            Vec::new()
        };
        [paid, free]
    }

    /// Every way to use it: the Spell Card, then what is picked for it.
    pub(super) fn spit_options(&self, p: PlayerId) -> Vec<Vec<CardRef>> {
        let mut out: Vec<Vec<CardRef>> = Vec::new();
        for z in 0..SPELL_TRAP_ZONES {
            let at = CardRef::spell_trap(p, z);
            if !self.field_card(at).is_some_and(|f| f.swallowed) {
                continue;
            }
            for t in self.spit_ways(p, at).into_iter().flatten() {
                let t: Vec<CardRef> = std::iter::once(at).chain(t).collect();
                if !out.contains(&t) {
                    out.push(t);
                }
            }
        }
        out
    }

    /// The picks it asks for: the Spell Card, then that card's own.
    pub(super) fn spit_choices(&self, p: PlayerId) -> Vec<crate::effects::Choice> {
        let options = self.spit_options(p);
        let choice = |min: usize, max: usize, prompt: &str| crate::effects::Choice { name: "target".into(), min, max: Some(max), prompt: prompt.into(), select: true };
        let mut out = vec![choice(1, 1, "Choose the Spell Card to apply")];
        let mut cards: Vec<CardRef> = options.iter().map(|t| t[0]).collect();
        cards.dedup();
        if let [at] = cards[..]
            && self.spit_ways(p, at)[1].is_empty()
            && let Some(id) = self.card_at(at)
            && let Some(eff) = self.activation_effect(id).and_then(|k| self.card(id)?.effects.get(k))
            && !eff.is_fusion()
        {
            out.extend(self.script_choices(eff, id));
        } else {
            let most = options.iter().map(Vec::len).max().unwrap_or(1);
            if most > 1 {
                let least = options.iter().map(Vec::len).min().unwrap_or(1);
                out.push(choice(least - 1, most - 1, "Choose cards for that Spell Card's cost or effect"));
            }
        }
        out
    }

    /// Its player used it on `targets`: what they still say, then it goes on
    /// the chain.
    pub(super) fn spit(&mut self, source: CardRef, effect: usize, targets: &[CardRef], ev: &mut Vec<Event>) {
        self.lasting.sigils.spitting = Some(Spitting { source, effect, targets: targets.to_vec(), free: None, from: Vec::new(), stays: None });
        self.spit_on(None, ev);
    }

    /// `said`: the answer to what was asked last.
    pub(super) fn spit_on(&mut self, said: Option<u16>, ev: &mut Vec<Event>) {
        let Some(mut s) = self.lasting.sigils.spitting.take() else { return };
        let me = s.source.player;
        let Some(id) = self.card_at(s.source) else { return };
        let Some((&at, picks)) = s.targets.split_first() else { return };
        let Some(host) = self.equipped_monster(at) else { return };
        let mut said = said;
        if s.free.is_none() {
            let [paid, free] = self.spit_ways(me, at).map(|w| w.iter().any(|t| t == picks));
            s.free = match (paid, free) {
                (true, true) => match said.take() {
                    Some(v) => Some(v == 1),
                    None => {
                        let labels = vec!["Pay that Spell Card's cost".to_string(), "Remove 1 additional Spell Counter instead".to_string()];
                        self.declaring = Some((me, id, DeclareKind::Option, labels, vec![0, 1]));
                        self.lasting.sigils.spitting = Some(s);
                        return;
                    }
                },
                (_, free) => Some(free),
            };
        }
        let free = s.free == Some(true);
        let need = (PRICE + u32::from(free)) as usize;
        while s.from.len() < need {
            let all = self.spit_counters(me, host, &s.from);
            let Some(&(first, _)) = all.first() else { return };
            let left: u32 = all.iter().map(|&(_, n)| n).sum();
            let from = if all.len() == 1 || left as usize == need - s.from.len() {
                first
            } else if let Some((r, _)) = said.take().and_then(|k| all.get(k as usize)) {
                *r
            } else {
                let labels = all
                    .iter()
                    .map(|&(r, n)| match r {
                        Some(r) => {
                            let zone = match r.loc {
                                Location::Monster => format!("Monster Zone {}", r.idx + 1),
                                Location::SpellTrap => format!("Spell & Trap Zone {}", r.idx + 1),
                                _ => "Field Zone".to_string(),
                            };
                            let name = self.card_at(r).and_then(|id| self.card(id)).map(|c| c.name.clone()).unwrap_or_default();
                            format!("Remove 1 from \"{name}\" ({zone}, has {n})")
                        }
                        None => format!("Remove 1 from your Duel Spirit (has {n})"),
                    })
                    .collect();
                self.declaring = Some((me, id, DeclareKind::Option, labels, (0..all.len() as u16).collect()));
                self.lasting.sigils.spitting = Some(s);
                return;
            };
            s.from.push(from);
        }
        if s.stays.is_none() && self.sigil_rule(rule::APPLIED_SPELL_STAYS, host) {
            let Some(v) = said.take() else {
                let labels = vec!["Send that Spell Card to the GY".to_string(), "Keep it equipped (once per Duel)".to_string()];
                self.declaring = Some((me, id, DeclareKind::Option, labels, vec![0, 1]));
                self.lasting.sigils.spitting = Some(s);
                return;
            };
            s.stays = Some(v == 1);
        }
        self.spit_out(s, host, free, ev);
    }

    /// All is said: the Spell Counters go, the Equip Card goes to the GY, and
    /// the Spell Card's effect goes on the chain.
    fn spit_out(&mut self, s: Spitting, host: CardRef, free: bool, ev: &mut Vec<Event>) {
        let (source, me, turn) = (s.source, s.source.player, self.turn);
        let (Some(id), at) = (self.card_at(source), s.targets[0]) else { return };
        let Some((spell, is)) = self.card_at(at).zip(self.tracked(at)) else { return };
        let Some(k) = self.activation_effect(spell) else { return };
        let Some(trigger) = self.card(spell).and_then(|c| c.effects.get(k)).map(|e| e.trigger) else { return };
        let targets: Vec<_> = s.targets[1..].iter().map(|&t| self.target_of(t)).collect();
        self.count_use(me, source, id, s.effect);
        ev.push(Event::SigilApplied { player: me, card: id });
        let cause = self.window.take().map(|w| w.cause);
        if self.chain.is_empty() {
            self.chain_cause = cause;
        }
        for r in &s.from {
            match r {
                Some(r) => {
                    if let Some(f) = self.field_card_mut(*r) {
                        f.spell_counters = f.spell_counters.saturating_sub(1);
                    }
                }
                None => self.lasting.sigils.spirit_counters[me] -= 1,
            }
        }
        self.counters_removed(me, s.from.len() as u32);
        let own = self.turn_player == me;
        if let Some(m) = self.field_card_mut(host) {
            m.spell_breathed_turn = Some(turn);
            if own {
                m.no_attack_turn = Some(turn);
            } else {
                m.no_attack_turns.push(turn + 1);
            }
        }
        let from = if s.stays == Some(true) {
            self.use_sigil_rule(rule::APPLIED_SPELL_STAYS, host);
            at
        } else {
            let paying = std::mem::replace(&mut self.lasting.sigils.paying, true);
            self.send_to_grave(at, ev);
            self.lasting.sigils.paying = paying;
            self.gone_to(is.uid).unwrap_or(at)
        };
        let c = Pending { player: me, source: from, card: spell, trigger, trigger_card: None, is: self.tracked(from), trigger_id: None, effect: k, news: News::default(), order: 0 };
        if self.chain.is_empty() {
            self.forget_links();
        }
        let link = Link { cost_free: free, by_group: Some(id), ..Link::of(&c, targets) };
        let costs = self.link_cost_picks(&link);
        ev.push(Event::Activate { player: me, card: spell, targets: link.targets[costs..].iter().map(|t| t.0).collect(), link: self.chain.len() + 1, from: Some(host) });
        self.chain.push(link);
        self.lasting.activated.push((me, turn));
        self.after_activation(ev);
    }

    /// How many of the picks of `link` are its cost's.
    pub(super) fn link_cost_picks(&self, link: &Link) -> usize {
        if link.cost_free {
            return 0;
        }
        self.link_effect(link).map_or(0, |e| self.script_cost_picks(e, link.card, link.targets.len())).min(link.targets.len())
    }

    // ---- Hiccup ----

    /// The monster at `r` leaves the field with Spell Cards on it: what
    /// answers that, once each card is where it goes.
    pub(super) fn swallower_leaving(&self, r: CardRef) -> Vec<(crate::pile::Uid, Vec<Todo>)> {
        if self.no_sigils() {
            return Vec::new();
        }
        let each = |at: CardRef| Some((self.tracked(at)?.uid, self.sigils_answering(event::SPELL_LOST_ITS_DRAGON, at.player, 0, Some(at), News::default())));
        self.swallowed_on(r).into_iter().filter_map(each).filter(|(_, f)| !f.is_empty()).collect()
    }

    /// The Spell Cards of `cards` whose effect `p` could apply now, cost and
    /// all.
    pub(super) fn appliable_spells(&self, cards: &[CardRef], p: PlayerId) -> Vec<CardRef> {
        let can = |&r: &CardRef| {
            let Some(id) = self.card_at(r).filter(|_| matches!(r.loc, Location::Grave | Location::Banished)) else { return false };
            let eff = self.activation_effect(id).and_then(|k| self.card(id)?.effects.get(k));
            self.is_normal_spell(id) && eff.is_some_and(|e| !self.target_options(e, p, r, None).is_empty())
        };
        cards.iter().copied().filter(can).collect()
    }

    /// `apply_spell(card)`: `me` applies the effect of the Normal Spell Card
    /// at `r` (in a GY) once this one has resolved, as Double Spell does.
    pub(super) fn apply_spell(&mut self, r: CardRef, me: PlayerId) {
        if self.appliable_spells(&[r], me).is_empty() {
            return;
        }
        let Some(card) = self.card_at(r) else { return };
        let Some(effect) = self.activation_effect(card) else { return };
        let Some(trigger) = self.card(card).and_then(|c| c.effects.get(effect)).map(|e| e.trigger) else { return };
        self.copied = Some(Pending { player: me, source: r, card, trigger, trigger_card: None, is: self.tracked(r), trigger_id: None, effect, news: News::default(), order: 0 });
    }
}
