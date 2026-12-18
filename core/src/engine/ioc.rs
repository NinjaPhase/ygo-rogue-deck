//! What Invasion of Chaos cards need from the engine, kept apart from the
//! rest of it: activation and summon limits for the turn (Chaos Emperor
//! Dragon, Stray Lambs), banish and battle triggers, Spell resolutions
//! (Curse of Darkness, Tower of Babel) and their statics.

use super::*;
use crate::effects::LockedCards;

/// Per-duel state for these cards.
#[derive(Debug, Clone, Default)]
pub(super) struct IocState {
    /// The turn each player last activated a card or effect.
    activated_turn: [Option<u32>; 2],
    /// Activation locks (`activation_lock`): the player, what they can't
    /// activate, and the last turn of it.
    locks: Vec<(PlayerId, LockedCards, u32)>,
    /// The turn each player last Summoned a monster.
    summoned_turn: [Option<u32>; 2],
    /// The turn each player can't Summon monsters in.
    no_summon_turn: [Option<u32>; 2],
    /// Card names each player can't activate for the rest of the Duel.
    sealed: [Vec<CardId>; 2],
    /// Counters monsters had when they last left the field: (owner, card,
    /// counters).
    left_counters: Vec<(PlayerId, CardId, u32)>,
    /// The last monster that inflicted battle damage by a direct attack:
    /// (where, which card, the turn).
    direct_hit: Option<(CardRef, CardId, u32)>,
    /// Face-up monsters that just left the field and are banished instead
    /// of going to the GY or hand (Dark Magician of Chaos).
    leaving: Vec<CardId>,
}

/// The card selector of the operations added here.
pub(super) fn op_what(op: &Operation) -> Option<&Selector> {
    match op {
        Operation::NoAttackThisTurn { what }
        | Operation::NoTributeThisTurn { what }
        | Operation::GainDefAsAtk { what }
        | Operation::SummonElseGrave { what } => {
            Some(what)
        }
        _ => None,
    }
}

impl Duel {
    /// Every face-up card on the field, the turn player's first.
    pub(super) fn ioc_face_up_cards(&self) -> Vec<(CardRef, CardId)> {
        let tp = self.turn_player;
        let mut out = Vec::new();
        for p in [tp, opponent(tp)] {
            let zones = (0..MONSTER_ZONES)
                .map(|z| CardRef::monster(p, z))
                .chain((0..SPELL_TRAP_ZONES).map(|z| CardRef::spell_trap(p, z)))
                .chain(std::iter::once(CardRef::field_zone(p)));
            for r in zones {
                if let Some(f) = self.field_card(r).filter(|f| f.position.is_face_up()) {
                    out.push((r, f.card));
                }
            }
            out.extend(self.sigil_cards(p));
        }
        out
    }

    /// `p` activated a card or effect.
    pub(super) fn ioc_note_activation(&mut self, p: PlayerId) {
        self.ioc.activated_turn[p] = Some(self.turn);
    }

    /// Whether `p` can't activate `id` (`activating`: as a card activation,
    /// not an effect of a monster or a face-up card) now: activation locks
    /// (Chaos Emperor Dragon, Sasuke Samurai #2, Sonic Jammer), sealed names
    /// (Cursed Seal of the Forbidden Spell) and `cant_activate` statics.
    pub(super) fn ioc_cant_activate(&self, p: PlayerId, id: CardId, activating: bool) -> bool {
        let kind = self.card(id).map(|c| c.kind);
        let locked = self.ioc.locks.iter().any(|&(q, cards, until)| {
            q == p
                && self.turn <= until
                && match cards {
                    LockedCards::All => true,
                    LockedCards::Spells => activating && kind == Some(CardKind::Spell),
                    LockedCards::SpellTraps => activating && matches!(kind, Some(CardKind::Spell | CardKind::Trap)),
                    LockedCards::Traps => activating && kind == Some(CardKind::Trap),
                    LockedCards::Monsters => !activating && kind == Some(CardKind::Monster),
                }
        });
        if locked {
            return true;
        }
        if !activating {
            return false;
        }
        self.ioc.sealed[p].contains(&id)
            || self.statics().into_iter().any(|(owner, _, s)| match s {
                Static::CantActivate { controller, filter } => {
                    players_for(controller, owner).contains(&p) && self.card_matches(&filter, id)
                }
                _ => false,
            })
    }

    /// Whether `p` can't Summon monsters this turn (Stray Lambs).
    pub(super) fn ioc_no_summon(&self, p: PlayerId) -> bool {
        self.ioc.no_summon_turn[p] == Some(self.turn)
    }

    /// A monster was Normal, Flip or Special Summoned at `r` (Tokens too):
    /// the summon is noted, and cards that watch for any summon answer it.
    pub(super) fn ioc_on_summoned(&mut self, r: CardRef) {
        self.ioc.summoned_turn[r.player] = Some(self.turn);
        for (w, card) in self.ioc_face_up_cards() {
            if self.effect(card, Trigger::AnyMonsterSummoned).is_some() {
                self.spawn_trigger(w, card, Trigger::AnyMonsterSummoned, Some(r));
            }
        }
    }

    /// `owner`'s `card` was just banished (it is the last copy in their
    /// banished pile).
    pub(super) fn ioc_banished(&mut self, owner: PlayerId, card: CardId) {
        let Some(i) = self.players[owner].banished.iter().rposition(|&c| c == card) else { return };
        let r = CardRef::new(owner, Location::Banished, i);
        self.happen(EventKind::Banished, owner, Some(r));
        self.spawn_trigger(r, card, Trigger::Banished, None);
    }

    /// The monsters of a battle that are still on the field, at the end of
    /// the Damage Step: their `battled` effects.
    pub(super) fn ioc_battled(&mut self, attacker: usize, card: CardId, target: AttackTarget, defender: Option<CardId>) {
        self.fet_battle_over();
        let tp = self.turn_player;
        let a = CardRef::monster(tp, attacker);
        let a_here = self.card_at(a) == Some(card);
        let AttackTarget::Monster(z) = target else {
            if a_here {
                self.spawn_trigger(a, card, Trigger::AttackEnd, None);
            }
            return;
        };
        let d = CardRef::monster(opponent(tp), z);
        let d_card = defender.filter(|&c| self.card_at(d) == Some(c));
        if a_here {
            self.spawn_trigger(a, card, Trigger::DamageStepEnd, d_card.map(|_| d));
            self.spawn_trigger(a, card, Trigger::AttackEnd, d_card.map(|_| d));
        }
        if let Some(c) = d_card {
            self.spawn_trigger(d, c, Trigger::DamageStepEnd, a_here.then_some(a));
        }
    }

    /// The monster at `by` (`card`) inflicted battle damage: face-up cards
    /// that watch for it answer (Begone, Knave!; Des Counterblow).
    pub(super) fn ioc_battle_damage(&mut self, by: CardRef, card: CardId) {
        if self.card_at(by) != Some(card) {
            return;
        }
        if matches!(self.attack, Some((a, AttackTarget::Direct)) if a == by) {
            self.ioc.direct_hit = Some((by, card, self.turn));
        }
        for (r, c) in self.ioc_face_up_cards() {
            if self.effect(c, Trigger::AnyBattleDamage).is_some() {
                self.spawn_trigger(r, c, Trigger::AnyBattleDamage, Some(by));
            }
        }
    }

    /// Whether the monster at `r` inflicted battle damage by a direct attack
    /// (the last one to, this turn).
    pub(super) fn ioc_hit_directly(&self, r: CardRef) -> bool {
        self.ioc.direct_hit.is_some_and(|(at, card, turn)| at == r && turn == self.turn && self.card_at(r) == Some(card))
    }

    /// A link resolved: if it was a Spell Card's activation, cards that
    /// watch for that answer it.
    pub(super) fn ioc_link_resolved(&mut self, link: &Link) {
        self.rds_link_resolved(link);
        if !link.card_activation || !self.card(link.card).is_some_and(|c| c.kind == CardKind::Spell) {
            return;
        }
        let at = if self.card_at(link.source) == Some(link.card) {
            link.source
        } else {
            [link.source.player, opponent(link.source.player)]
                .into_iter()
                .find_map(|p| {
                    self.players[p].graveyard.iter().rposition(|&c| c == link.card).map(|i| CardRef::grave(p, i))
                })
                .unwrap_or(link.source)
        };
        for (r, c) in self.ioc_face_up_cards() {
            if self.effect(c, Trigger::SpellResolved).is_some() {
                self.spawn_trigger(r, c, Trigger::SpellResolved, Some(at));
            }
        }
    }

    /// A monster left the field (`m`, from `p`'s Monster Zone): its counters
    /// are kept, and a face-up one that is banished when it leaves is
    /// noted.
    pub(super) fn ioc_left_field(&mut self, p: PlayerId, m: &FieldCard) {
        let owner = m.owner.unwrap_or(p);
        self.ioc.left_counters.retain(|&(o, c, _)| (o, c) != (owner, m.card));
        self.ioc.left_counters.push((owner, m.card, m.counter));
        let banishes = m.position.is_face_up()
            && self
                .card(m.card)
                .is_some_and(|c| c.effects.iter().any(|e| e.statics.contains(&Static::BanishWhenLeaving)));
        if banishes {
            self.ioc.leaving.push(m.card);
        }
    }

    /// Whether `card`, on its way to the GY or hand, is banished instead
    /// (and banish it).
    pub(super) fn ioc_banish_instead(&mut self, owner: PlayerId, card: CardId, ev: &mut Vec<Event>) -> bool {
        let Some(i) = self.ioc.leaving.iter().position(|&c| c == card) else { return false };
        self.ioc.leaving.remove(i);
        self.players[owner].banished.push(card);
        ev.push(Event::Banished { player: owner, card, by: self.acting.unwrap_or(owner) });
        self.ioc_banished(owner, card);
        true
    }

    /// Monsters destroyed by their own statics (Berserk Gorilla in face-up
    /// Defense Position). Whether any was.
    pub(super) fn ioc_check_state(&mut self, ev: &mut Vec<Event>) -> bool {
        // Monsters noted as they left the field have reached their place.
        self.ioc.leaving.clear();
        let mut changed = false;
        if !self.any_own_static(|s| *s == Static::DestroyedInDefense) {
            return changed;
        }
        for p in 0..2 {
            for z in 0..MONSTER_ZONES {
                let r = CardRef::monster(p, z);
                let Some(m) = self.field_card(r) else { continue };
                if m.position == Position::FaceUpDefense && self.own_statics(r).contains(&Static::DestroyedInDefense) {
                    self.destroy(r, ev);
                    changed = true;
                }
            }
        }
        changed
    }

    /// Actions taken away by these statics: Spatial Collapse's limit, and
    /// the Battle Phase can't end while a monster that must attack can.
    pub(super) fn ioc_filter_actions(&self, out: &mut Vec<Action>) {
        let tp = self.turn_player;
        let limit = self
            .statics()
            .into_iter()
            .filter_map(|(_, _, s)| match s {
                Static::FieldLimit { max } => Some(max),
                _ => None,
            })
            .min();
        if let Some(max) = limit {
            let pl = &self.players[tp];
            let count = pl.monsters.iter().flatten().count()
                + pl.spell_traps.iter().flatten().count()
                + usize::from(pl.field_zone.is_some());
            if count >= max {
                out.retain(|a| match a {
                    Action::NormalSummon { tributes, .. }
                    | Action::SummonDefense { tributes, .. }
                    | Action::SetMonster { tributes, .. } => {
                        count - tributes.len() < max
                    }
                    Action::LpSummon { .. } => false,
                    Action::SetSpellTrap { .. } => false,
                    Action::Activate { source, .. } if source.loc == Location::Hand => {
                        self.card_at(*source).and_then(|id| self.card(id)).is_some_and(|c| c.is_monster())
                    }
                    _ => true,
                });
            }
        }
        if self.phase == Phase::Battle && self.prompt().kind == PromptKind::Idle {
            let must = out.iter().any(|a| match a {
                Action::Attack { attacker, .. } => {
                    self.own_statics(CardRef::monster(tp, *attacker)).contains(&Static::MustAttack)
                }
                _ => false,
            });
            if must {
                out.retain(|a| !matches!(a, Action::NextPhase | Action::ToEndPhase));
            }
        }
    }

    /// Whether the monster at `r` inflicts piercing damage by another
    /// card's static (Enraged Battle Ox).
    pub(super) fn ioc_piercing(&self, r: CardRef) -> bool {
        self.statics().into_iter().any(|(owner, src, s)| match s {
            Static::PiercingFor { filter } => {
                self.matches(&CardFilter { include_self: true, ..*filter }, owner, r, Some(src))
            }
            _ => false,
        })
    }

    /// Whether no Battle Phase can be conducted now (D.D. Borderline).
    pub(super) fn ioc_no_battle_phase(&self) -> bool {
        self.statics().into_iter().any(|(owner, src, s)| match s {
            Static::NoBattlePhaseUnless { needs } => self.candidates(&needs, owner, Some(src)).is_empty(),
            _ => false,
        })
    }

    /// The Attribute a static gives the monster at `r` (DNA Transplant).
    pub(super) fn ioc_attribute(&self, r: CardRef) -> Option<String> {
        if r.loc != Location::Monster || !self.field_card(r).is_some_and(|m| m.position.is_face_up()) {
            return None;
        }
        let mut out = None;
        for (owner, src, s) in self.statics() {
            if let Static::SetAttribute { filter, attribute, declared_attribute } = s {
                let declared = declared_attribute
                    .and_then(|i| self.field_card(src).and_then(|f| f.declared.get(i).copied()))
                    .and_then(|v| ATTRIBUTES.get(v as usize))
                    .map(|a| a.to_string());
                if let Some(a) = attribute.or(declared)
                    && self.matches(&CardFilter { include_self: true, ..*filter }, owner, r, Some(src))
                {
                    out = Some(a);
                }
            }
        }
        out
    }

    /// Where the card using the effect is, if it left the field and was
    /// banished (Strike Ninja, for its return).
    pub(super) fn ioc_banished_this(&self, ctx: &Ctx) -> Option<CardRef> {
        let t = ctx.this.filter(|t| is_field(t.loc))?;
        [t.player, opponent(t.player)].into_iter().find_map(|p| {
            self.players[p].banished.iter().rposition(|&c| c == ctx.card).map(|i| CardRef::new(p, Location::Banished, i))
        })
    }

    /// The filter fields added for these cards.
    pub(super) fn ioc_matches(&self, f: &CardFilter, r: CardRef, this: Option<CardRef>) -> bool {
        if f.atk_above_this {
            let Some(t) = this.filter(|&t| self.field_card(t).is_some_and(|m| m.position.is_face_up())) else {
                return false;
            };
            let up = self.field_card(r).is_some_and(|m| m.position.is_face_up());
            if r.loc != Location::Monster || !up || self.atk(r) <= self.atk(t) {
                return false;
            }
        }
        if let Some(n) = f.counter_min
            && self.field_card(r).is_none_or(|m| m.counter < n)
        {
            return false;
        }
        true
    }

    /// The face-up monster matching `f` with the highest DEF.
    pub(super) fn ioc_highest_def(&self, f: &CardFilter, me: PlayerId, this: Option<CardRef>) -> Vec<CardRef> {
        let mut best: Option<(CardRef, i32)> = None;
        for r in self.candidates(f, me, this) {
            if !self.field_card(r).is_some_and(|m| m.position.is_face_up()) {
                continue;
            }
            let def = self.def(r);
            if best.is_none_or(|(_, b)| def > b) {
                best = Some((r, def));
            }
        }
        best.map(|(r, _)| r).into_iter().collect()
    }

    /// The amounts added for these cards.
    pub(super) fn ioc_amount(&self, a: &Amount, ctx: &Ctx) -> i32 {
        match a {
            Amount::LastEach { last_each, each } => {
                let who = players_for(*last_each, ctx.me);
                ctx.last_ids.iter().filter(|(p, _)| who.contains(p)).count() as i32 * each
            }
            Amount::LeftCounter { left_counter } => {
                let owner = ctx.this.map_or(ctx.me, |t| t.player);
                self.ioc
                    .left_counters
                    .iter()
                    .rev()
                    .find(|&&(o, c, _)| o == owner && c == ctx.card)
                    .map_or(0, |&(_, _, n)| n as i32 * left_counter)
            }
            _ => 0,
        }
    }

    /// The conditions added for these cards.
    pub(super) fn ioc_condition(
        &self,
        c: &Condition,
        me: PlayerId,
        this: Option<CardRef>,
        trigger_card: Option<CardRef>,
        declared: &[u32],
    ) -> bool {
        let this_card = this.and_then(|t| self.field_card(t));
        match c {
            Condition::Not { not } => !not.iter().all(|c| self.condition_holds(c, me, this, trigger_card, declared)),
            Condition::NoActivationsThisTurn => self.ioc.activated_turn[me] != Some(self.turn),
            Condition::NotUsedThisTurn => this_card.is_none_or(|m| m.used_turn != Some(self.turn)),
            // Nor locked out of summoning: by a card resolved already, or by
            // one of `me`'s on the chain that will (Scapegoat, Stray Lambs:
            // upstream their lock is a cost, so a second copy can't chain).
            Condition::NoSummonsThisTurn => {
                self.ioc.summoned_turn[me] != Some(self.turn)
                    && !self.ioc_no_summon(me)
                    && !self.chain.iter().any(|l| {
                        l.player == me && self.link_effect(l).is_some_and(|e| e.operation.iter().chain(&e.cost).any(|op| matches!(op, Operation::NoSummonThisTurn)))
                    })
            }
            _ => false,
        }
    }

    /// The operations added for these cards. `picked` are the cards the
    /// operation's selector stands for; how many it acted on.
    pub(super) fn ioc_op(&mut self, op: &Operation, ctx: &mut Ctx, picked: Vec<CardRef>, ev: &mut Vec<Event>) -> usize {
        let me = ctx.me;
        let turn = self.turn;
        match op {
            Operation::ActivationLock { to, cards, lasts, their_turns } => {
                let until = match lasts {
                    Duration::Turn | Duration::Battle | Duration::BattlePhase => turn,
                    Duration::NextTurn => turn + 1,
                    Duration::Forever => u32::MAX,
                };
                for p in players_for(*to, me) {
                    // The Wicked Avatar: to the end of their `n`th turn.
                    let until = match *their_turns {
                        0 => until,
                        n if p == self.turn_player => turn + 2 * (n - 1),
                        n => turn + 2 * n - 1,
                    };
                    self.ioc.locks.push((p, *cards, until));
                }
                1
            }
            Operation::AttackAgain => {
                let Some(t) = self.locate_this(ctx).filter(|t| t.loc == Location::Monster) else { return 0 };
                let Some(m) = self.field_card_mut(t) else { return 0 };
                m.attacks = m.attacks.saturating_sub(1);
                m.used_turn = Some(turn);
                1
            }
            Operation::NoAttackThisTurn { .. } => {
                let mut n = 0;
                for r in picked {
                    if let Some(m) = self.field_card_mut(r).filter(|_| r.loc == Location::Monster) {
                        m.no_attack_turn = Some(turn);
                        n += 1;
                    }
                }
                n
            }
            Operation::NoTributeThisTurn { .. } => {
                let mut n = 0;
                for r in picked {
                    if let Some(m) = self.field_card_mut(r).filter(|_| r.loc == Location::Monster) {
                        m.no_tribute_turn = Some(turn);
                        n += 1;
                    }
                }
                n
            }
            Operation::GainDefAsAtk { .. } => {
                let mut n = 0;
                for r in picked {
                    if r.loc != Location::Monster || !self.field_card(r).is_some_and(|m| m.position.is_face_up()) {
                        continue;
                    }
                    let def = self.def(r);
                    if let Some(m) = self.field_card_mut(r) {
                        m.boosts.push(TempBoost { atk: def, def: 0, until: Some(turn), battle: false, battle_phase: false, face_up: false });
                        n += 1;
                    }
                }
                n
            }
            Operation::SealName => {
                let Some(l) = ctx.answers.and_then(|i| self.chain.get(i)) else { return 0 };
                let (p, card) = (l.player, l.card);
                if !self.ioc.sealed[p].contains(&card) {
                    self.ioc.sealed[p].push(card);
                }
                1
            }
            Operation::NoSummonThisTurn => {
                self.ioc.no_summon_turn[me] = Some(turn);
                1
            }
            Operation::SummonElseGrave { .. } => {
                let mut n = 0;
                for r in picked {
                    let Some(id) = self.card_at(r) else { continue };
                    let summonable = self.card(id).is_some_and(|c| c.is_monster() && !c.needs_proper())
                        && self.may_summon(me, id, true)
                        && self.players[me].free_monster_zone().is_some();
                    let Some((card, proper, owner)) = self.take(r, ev) else { continue };
                    if summonable && let Some(zone) = self.players[me].free_monster_zone() {
                        let at = self.place_special(me, zone, card, proper, owner, Position::FaceUpAttack, ev);
                        self.spawn_summon_window(at);
                        self.spawn_trigger(at, card, Trigger::SpecialSummoned, None);
                        ctx.summoned.push(at);
                    } else {
                        self.put_in_grave(owner, card, proper, r, ev);
                        ev.push(Event::SentToGrave { player: owner, card });
                    }
                    n += 1;
                }
                n
            }
            Operation::BothLpZero => {
                for p in 0..2 {
                    let delta = -self.players[p].lp;
                    self.players[p].lp = 0;
                    ev.push(Event::LpChanged { player: p, delta, lp: 0, battle: false });
                }
                self.finish(DuelResult::Draw, ev);
                1
            }
            _ => 0,
        }
    }
}
