//! The YGOScript VM: runs a scripted effect's bytecode (`crate::script`).
//!
//! A stack machine; every card effect runs here. Activation targets are
//! found by running the activation code as a *plan*: each `target` is a
//! choice point, and the choices become `Action::Activate { targets }`. A
//! `select`, a position or a player the player must choose while the effect
//! resolves stops the VM (`Duel::vm_suspended`) until they answer.

use std::sync::Arc;

use super::*;
use crate::effects::{ALL_ATTRIBUTES, RACES};
use crate::script::load::{CardScript, EffectScript, Instr, decode};
use crate::script::op::{Op, who};

/// A value on the VM's stack.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Value {
    Int(i32),
    /// Every value a card has of a property it can have several of (a
    /// monster treated as more than one Type): `==` matches any.
    Set(Vec<i32>),
    Cards(Vec<CardRef>),
    Zones(Vec<(PlayerId, u16)>),
    Players(Vec<PlayerId>),
}

impl Value {
    fn truthy(&self) -> bool {
        match self {
            Value::Int(n) => *n != 0,
            Value::Set(s) => !s.is_empty(),
            Value::Cards(c) => !c.is_empty(),
            Value::Zones(z) => !z.is_empty(),
            Value::Players(p) => !p.is_empty(),
        }
    }
}

/// Where a scripted effect's code is stopped, and its slots (D24, D25).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct VmState {
    pub(super) pc: usize,
    stack: Vec<Value>,
    targets: Vec<(u16, Vec<CardRef>)>,
    outs: Vec<(u16, Vec<CardRef>)>,
}

/// What the code is run for.
#[derive(Debug, Clone, Copy)]
struct Env {
    me: PlayerId,
    this: Option<CardRef>,
    event: Option<CardRef>,
    /// The card a predicate tests.
    it: Option<CardRef>,
}

enum Step {
    Next,
    Ret(Option<Value>),
    /// An action, its operands not yet taken off the stack.
    Action(Instr),
}

/// How a plan run ended.
enum Plan {
    Done(VmState),
    /// A `target` with nothing picked for it yet: its candidates, and how
    /// many (at least, at most: `up_to` takes from 1).
    Choice(Vec<CardRef>, usize, usize),
    /// It can't be used (too few candidates, bad picks).
    Fail,
}

fn slot_get(slots: &[(u16, Vec<CardRef>)], n: u16) -> Vec<CardRef> {
    slots.iter().find(|(k, _)| *k == n).map(|(_, v)| v.clone()).unwrap_or_default()
}

fn slot_set(slots: &mut Vec<(u16, Vec<CardRef>)>, n: u16, v: Vec<CardRef>) {
    slots.retain(|(k, _)| *k != n);
    slots.push((n, v));
}

impl Duel {
    /// The script of the card at `source`, and the effect `eff` runs.
    fn script_of(&self, eff: &EffectDecl, id: CardId) -> Option<(Arc<CardScript>, usize)> {
        let sr = eff.script;
        let s = self.db.script_arc(id)?;
        (usize::from(sr.effect) < s.effects.len()).then_some((s, sr.effect as usize))
    }

    fn zone_cards(&self, p: PlayerId, zone: u16) -> Vec<CardRef> {
        let pl = &self.players[p];
        let pile = |loc, n: usize| (0..n).map(move |i| CardRef::new(p, loc, i));
        match zone {
            0 => pile(Location::Hand, pl.hand.len()).collect(),
            1 => pile(Location::Deck, pl.deck.len()).collect(),
            2 => pile(Location::Grave, pl.graveyard.len()).collect(),
            3 => pile(Location::Banished, pl.banished.len()).collect(),
            4 => (0..MONSTER_ZONES).filter(|&z| pl.monsters[z].is_some()).map(|z| CardRef::monster(p, z)).collect(),
            5 => (0..SPELL_TRAP_ZONES).filter(|&z| pl.spell_traps[z].is_some()).map(|z| CardRef::spell_trap(p, z)).collect(),
            6 => pl.field_zone.iter().map(|_| CardRef::field_zone(p)).collect(),
            7 => pile(Location::Extra, pl.extra.len()).collect(),
            _ => Vec::new(),
        }
    }

    fn vm_prop(&self, r: CardRef, prop: u16) -> Value {
        let data = self.card_at(r).and_then(|id| self.card(id));
        let on_field = r.loc == Location::Monster && self.field_card(r).is_some();
        let index = |list: &[&str], names: Vec<String>| {
            Value::Set(names.iter().filter_map(|n| list.iter().position(|x| x.eq_ignore_ascii_case(n))).map(|i| i as i32).collect())
        };
        match prop {
            0 => Value::Int(if on_field { self.atk(r) } else { data.map_or(0, |c| c.atk) }),
            1 => Value::Int(if on_field { self.def(r) } else { data.map_or(0, |c| c.def) }),
            2 => Value::Int(self.level_of(r) as i32),
            3 => index(&RACES, self.races_of(r)),
            4 => index(&ALL_ATTRIBUTES, self.attributes_of(r)),
            5 => Value::Int(self.card_at(r).unwrap_or(0) as i32),
            _ => Value::Int(0),
        }
    }

    fn vm_is(&self, r: CardRef, test: u16, _env: &Env) -> bool {
        let data = self.card_at(r).and_then(|id| self.card(id));
        let face_up = match self.field_card(r) {
            Some(f) => f.position.is_face_up(),
            None => matches!(r.loc, Location::Grave | Location::Banished),
        };
        match test {
            0 => face_up,
            1 => self.field_card(r).is_some() && !face_up,
            2 => data.is_some_and(|c| c.is_monster()),
            3 => data.is_some_and(|c| c.kind == CardKind::Spell),
            4 => data.is_some_and(|c| c.kind == CardKind::Trap),
            5 => data.is_some_and(|c| {
                // A Fusion Monster only if it was properly summoned first.
                let needs_proper = c.needs_proper() || self.special_only(c.id);
                c.is_monster() && !c.is_token() && (!needs_proper || self.players[r.player].grave_proper.contains(&c.id) && r.loc == Location::Grave)
            }),
            6 => self.field_card(r).is_some_and(|f| r.loc == Location::Monster && f.position.is_attack()),
            7 => self.field_card(r).is_some_and(|f| r.loc == Location::Monster && !f.position.is_attack()),
            _ => false,
        }
    }

    /// Run the predicate at `addr` on `it`.
    fn vm_pred(&self, code: &[u8], addr: usize, env: &Env) -> Result<bool, String> {
        let mut st = VmState { pc: addr, ..Default::default() };
        loop {
            match self.vm_step(code, &mut st, env)? {
                Step::Next => {}
                Step::Ret(v) => return Ok(v.is_some_and(|v| v.truthy())),
                Step::Action(i) => return Err(format!("`{}` in a predicate", i.op.name())),
            }
        }
    }

    /// One instruction that changes nothing but the VM.
    fn vm_step(&self, code: &[u8], st: &mut VmState, env: &Env) -> Result<Step, String> {
        let mut pos = st.pc;
        let i = decode(code, &mut pos)?;
        st.pc = pos;
        let arg = |k: usize| i.args[k].int();
        let pop = |st: &mut VmState| st.stack.pop().ok_or_else(|| format!("`{}` with an empty stack", i.op.name()));
        let cards = |v: Value| match v {
            Value::Cards(c) => Ok(c),
            v => Err(format!("expected cards, found {v:?}")),
        };
        let int = |v: Value| match v {
            Value::Int(n) => Ok(n),
            v => Err(format!("expected a number, found {v:?}")),
        };
        match i.op {
            Op::Ret => return Ok(Step::Ret(st.stack.pop())),
            Op::PushInt | Op::PushInt32 => st.stack.push(Value::Int(arg(0) as i32)),
            Op::PushNeg => st.stack.push(Value::Int(-(arg(0) as i32))),
            Op::Player => {
                let mask = arg(0) as u16;
                let ps = [(who::USER, env.me), (who::OPP, opponent(env.me))];
                st.stack.push(Value::Players(ps.into_iter().filter(|(bit, _)| mask & bit != 0).map(|(_, p)| p).collect()));
            }
            Op::Zone => {
                let Value::Players(ps) = pop(st)? else { return Err("`zone` of something not a player".into()) };
                st.stack.push(Value::Zones(ps.into_iter().map(|p| (p, arg(0) as u16)).collect()));
            }
            Op::Union => {
                let b = pop(st)?;
                let a = pop(st)?;
                st.stack.push(match (a, b) {
                    (Value::Players(mut a), Value::Players(b)) => {
                        a.extend(b.into_iter().filter(|p| !a.contains(p)).collect::<Vec<_>>());
                        Value::Players(a)
                    }
                    (Value::Zones(mut a), Value::Zones(b)) => {
                        a.extend(b.into_iter().filter(|z| !a.contains(z)).collect::<Vec<_>>());
                        Value::Zones(a)
                    }
                    (Value::Cards(mut a), Value::Cards(b)) => {
                        a.extend(b.into_iter().filter(|c| !a.contains(c)).collect::<Vec<_>>());
                        Value::Cards(a)
                    }
                    (a, b) => return Err(format!("can't join {a:?} and {b:?}")),
                });
            }
            Op::This => st.stack.push(Value::Cards(env.this.into_iter().collect())),
            Op::EventCard => st.stack.push(Value::Cards(env.event.into_iter().collect())),
            Op::It => st.stack.push(Value::Cards(env.it.into_iter().collect())),
            Op::LoadTarget => st.stack.push(Value::Cards(slot_get(&st.targets, arg(0) as u16))),
            Op::LoadOut => st.stack.push(Value::Cards(slot_get(&st.outs, arg(0) as u16))),
            Op::StoreOut => {
                let v = cards(pop(st)?)?;
                slot_set(&mut st.outs, arg(0) as u16, v);
            }
            Op::Pop => {
                pop(st)?;
            }
            Op::Filter => {
                let from = match pop(st)? {
                    Value::Zones(zs) => zs.into_iter().flat_map(|(p, z)| self.zone_cards(p, z)).collect(),
                    Value::Cards(c) => c,
                    v => return Err(format!("`filter` of {v:?}")),
                };
                let mut out = Vec::new();
                for r in from {
                    if self.vm_pred(code, arg(0) as usize, &Env { it: Some(r), ..*env })? {
                        out.push(r);
                    }
                }
                st.stack.push(Value::Cards(out));
            }
            Op::CardCode => st.stack.push(Value::Int(arg(0) as i32)),
            Op::Count => {
                let n = cards(pop(st)?)?.len();
                st.stack.push(Value::Int(n as i32));
            }
            Op::Min | Op::Max => {
                let vals: Vec<i32> = cards(pop(st)?)?
                    .into_iter()
                    .filter_map(|r| match self.vm_prop(r, arg(0) as u16) {
                        Value::Int(n) => Some(n),
                        _ => None,
                    })
                    .collect();
                // None to compare: nothing equals it.
                let v = if i.op == Op::Min { vals.into_iter().min().unwrap_or(i32::MAX) } else { vals.into_iter().max().unwrap_or(i32::MIN) };
                st.stack.push(Value::Int(v));
            }
            Op::Prop => {
                let c = cards(pop(st)?)?;
                st.stack.push(c.first().map_or(Value::Int(0), |&r| self.vm_prop(r, arg(0) as u16)));
            }
            Op::Is => {
                let c = cards(pop(st)?)?;
                st.stack.push(Value::Int(c.first().is_some_and(|&r| self.vm_is(r, arg(0) as u16, env)) as i32));
            }
            Op::Eq | Op::Ne | Op::Lt | Op::Le | Op::Gt | Op::Ge => {
                let b = pop(st)?;
                let a = pop(st)?;
                let r = match (&a, &b) {
                    (Value::Set(s), Value::Int(n)) | (Value::Int(n), Value::Set(s)) if matches!(i.op, Op::Eq | Op::Ne) => {
                        s.contains(n) == (i.op == Op::Eq)
                    }
                    _ => {
                        let (a, b) = (int(a)?, int(b)?);
                        match i.op {
                            Op::Eq => a == b,
                            Op::Ne => a != b,
                            Op::Lt => a < b,
                            Op::Le => a <= b,
                            Op::Gt => a > b,
                            _ => a >= b,
                        }
                    }
                };
                st.stack.push(Value::Int(r as i32));
            }
            Op::And | Op::Or => {
                let b = int(pop(st)?)?;
                let a = int(pop(st)?)?;
                st.stack.push(Value::Int(if i.op == Op::And { a & b } else { a | b }));
            }
            Op::Not => {
                let a = pop(st)?.truthy();
                st.stack.push(Value::Int(!a as i32));
            }
            Op::StopUnless => {
                if !pop(st)?.truthy() {
                    return Ok(Step::Ret(None));
                }
            }
            Op::Target
            | Op::Select
            | Op::Destroy
            | Op::Equip
            | Op::GainLp
            | Op::Damage
            | Op::SendToGraveyard
            | Op::SpecialSummon
            | Op::Flip
            | Op::Reveal
            | Op::Draw
            | Op::ReturnToHand
            | Op::Banish
            | Op::ChangePosition
            | Op::FusionSummon
            | Op::ChoosePlayer
            | Op::AddToHand
            | Op::DestroyAt
            | Op::CannotAttackNextTurn => {
                st.pc = i.at;
                return Ok(Step::Action(i));
            }
            op => return Err(format!("header instruction `{}` in code", op.name())),
        }
        Ok(Step::Next)
    }

    /// The scripted effect's conditions beyond its trigger (Trap Hole:
    /// 1000 or more ATK).
    pub(super) fn script_conditions_hold(
        &self,
        eff: &EffectDecl,
        me: PlayerId,
        this: Option<CardRef>,
        trigger_card: Option<CardRef>,
    ) -> bool {
        let Some(id) = this.and_then(|r| self.card_at(r)) else { return true };
        let Some((s, i)) = self.script_of(eff, id) else { return true };
        let env = Env { me, this, event: trigger_card, it: None };
        s.effects[i].conditions.iter().all(|&a| self.vm_pred(&s.bytes, a as usize, &env).unwrap_or(false))
    }

    /// Who the targets of a scripted effect can be: a Spell or Trap doesn't
    /// target itself (De-Spell); a monster can (Man-Eater Bug).
    fn script_targetable(&self, source: CardRef, cands: Vec<CardRef>) -> Vec<CardRef> {
        let spell_trap_source = self.card_at(source).and_then(|id| self.card(id)).is_some_and(|c| c.kind != CardKind::Monster);
        cands.into_iter().filter(|&c| !spell_trap_source || c != source).collect()
    }

    /// Run the activation code with `picks` as its targets, actions left
    /// undone. `bind`: the picks were made already (resolving): take them
    /// as they are.
    fn script_plan(&self, s: &CardScript, e: &EffectScript, env: &Env, source: CardRef, picks: &[CardRef], bind: bool) -> Plan {
        let mut st = VmState::default();
        let Some(start) = e.activation else { return Plan::Done(st) };
        st.pc = start as usize;
        let mut used = 0;
        loop {
            let step = match self.vm_step(&s.bytes, &mut st, env) {
                Ok(s) => s,
                Err(_) => return Plan::Fail,
            };
            match step {
                Step::Next => {}
                Step::Ret(_) => return Plan::Done(st),
                Step::Action(i) => {
                    let mut pos = i.at;
                    let _ = decode(&s.bytes, &mut pos);
                    st.pc = pos;
                    let take = |st: &mut VmState| st.stack.pop();
                    match i.op {
                        Op::Target => {
                            let (Some(Value::Int(count)), Some(Value::Cards(cands))) = (take(&mut st), take(&mut st)) else {
                                return Plan::Fail;
                            };
                            let count = count.max(0) as usize;
                            let slot = i.args[0].int() as u16;
                            // `up_to`: the last target, so the picks left are all its.
                            let up_to = i.args[1].int() as u16 & crate::script::op::TARGET_UP_TO != 0;
                            let min = if up_to { 1.min(count) } else { count };
                            let count = if up_to && picks.len() > used { (picks.len() - used).min(count) } else { count };
                            if bind {
                                let end = (used + count).min(picks.len());
                                slot_set(&mut st.targets, slot, picks[used..end].to_vec());
                                used = end;
                                continue;
                            }
                            let cands = self.script_targetable(source, cands);
                            if picks.len() <= used && count > 0 || picks.len() < used + count {
                                return if cands.len() < min { Plan::Fail } else { Plan::Choice(cands, min, count) };
                            }
                            let mine = &picks[used..used + count];
                            if !mine.iter().all(|p| cands.contains(p)) {
                                return Plan::Fail;
                            }
                            slot_set(&mut st.targets, slot, mine.to_vec());
                            used += count;
                        }
                        // Costs aren't paid while planning.
                        Op::Select
                        | Op::Destroy
                        | Op::SendToGraveyard
                        | Op::SpecialSummon
                        | Op::Flip
                        | Op::ReturnToHand
                        | Op::AddToHand
                        | Op::Banish
                        | Op::ChangePosition => {
                            if i.op == Op::Select {
                                take(&mut st);
                            }
                            take(&mut st);
                            st.stack.push(Value::Cards(Vec::new()));
                        }
                        _ => {
                            let n = match i.op {
                                Op::Equip => 3,
                                Op::Reveal | Op::DestroyAt | Op::CannotAttackNextTurn => 1,
                                Op::FusionSummon => 0,
                                // Planning: any player will do.
                                Op::ChoosePlayer => {
                                    st.stack.push(Value::Players(vec![env.me]));
                                    0
                                }
                                _ => 2,
                            };
                            for _ in 0..n {
                                take(&mut st);
                            }
                        }
                    }
                }
            }
        }
    }

    /// Every target list a scripted effect can be activated with (as
    /// `target_options`); empty when it can't be.
    pub(super) fn script_target_options(&self, eff: &EffectDecl, me: PlayerId, source: CardRef, trigger_card: Option<CardRef>) -> Vec<Vec<CardRef>> {
        let Some(id) = self.card_at(source) else { return Vec::new() };
        let Some((s, i)) = self.script_of(eff, id) else { return Vec::new() };
        let e = &s.effects[i];
        let env = Env { me, this: Some(source), event: trigger_card, it: None };
        // What it must find to do anything (D18).
        if !e.requires.iter().all(|&a| self.vm_pred(&s.bytes, a as usize, &env).unwrap_or(false)) {
            return Vec::new();
        }
        // A Special Summon needs a Monster Zone to summon to.
        if e.category & crate::script::op::category::REVIVE != 0 && self.players[me].free_monster_zone().is_none() {
            return Vec::new();
        }
        let mut out = Vec::new();
        let mut todo: Vec<Vec<CardRef>> = vec![Vec::new()];
        while let Some(prefix) = todo.pop() {
            match self.script_plan(&s, e, &env, source, &prefix, false) {
                Plan::Done(_) => out.push(prefix),
                Plan::Fail => {}
                Plan::Choice(cands, min, max) => {
                    for k in (min..=max.min(cands.len())).rev() {
                        for comb in combinations(&cands, k).into_iter().rev() {
                            let mut next = prefix.clone();
                            next.extend(comb);
                            todo.push(next);
                        }
                    }
                }
            }
            if out.len() >= MAX_OPTIONS {
                break;
            }
        }
        out
    }

    /// The picks a scripted effect asks for when activated, for the prompt
    /// (`Duel::choices`): one for each `target`, with its count.
    pub(super) fn script_choices(&self, eff: &EffectDecl, id: CardId) -> Vec<Choice> {
        let Some((s, i)) = self.script_of(eff, id) else { return Vec::new() };
        let Some(start) = s.effects[i].activation else { return Vec::new() };
        let mut out = Vec::new();
        let mut pos = start as usize;
        let mut last = 1;
        while let Ok(ins) = decode(&s.bytes, &mut pos) {
            match ins.op {
                Op::Ret => break,
                Op::PushInt => last = ins.args[0].int(),
                Op::Target => {
                    let flags = ins.args[1].int() as u16;
                    let select = flags & crate::script::op::TARGET_SELECT != 0;
                    let (min, max) = if flags & crate::script::op::TARGET_UP_TO != 0 { (1, Some(last)) } else { (last, None) };
                    out.push(Choice {
                        name: format!("target{}", ins.args[0].int()),
                        min: min as usize,
                        max: max.map(|m| m as usize),
                        prompt: String::new(),
                        select,
                    });
                }
                _ => {}
            }
        }
        out
    }


    /// Resolve a scripted link: fill its target slots from the cards
    /// chosen (those still there), then run its resolution. `false`: it
    /// stopped for the player's answer.
    pub(super) fn script_resolve(&mut self, link: &Link, eff: &EffectDecl, ctx: &mut Ctx, ev: &mut Vec<Event>) -> bool {
        let Some((s, i)) = self.script_of(eff, link.card) else { return true };
        let env = Env { me: ctx.me, this: ctx.this, event: ctx.trigger_card, it: None };
        let picks: Vec<CardRef> = link.targets.iter().map(|(r, _)| *r).collect();
        let mut st = match self.script_plan(&s, &s.effects[i], &env, link.source, &picks, true) {
            Plan::Done(st) => st,
            _ => VmState::default(),
        };
        // Slot 0: every pick as made (Polymerization's Fusion Monster and
        // materials, which come from the engine, not a `target`).
        slot_set(&mut st.targets, 0, picks);
        for (_, cards) in &mut st.targets {
            cards.retain(|r| link.targets.iter().any(|(t, id)| t == r && self.card_at(*r) == Some(*id)));
        }
        st.stack.clear();
        st.pc = s.effects[i].resolution as usize;
        self.script_run(link, eff, st, ctx, ev)
    }

    /// Run a link's code from where `st` is. `false`: it stopped for the
    /// player's answer (the link goes back on the chain, its VM in
    /// `vm_suspended`).
    pub(super) fn script_run(&mut self, link: &Link, eff: &EffectDecl, mut st: VmState, ctx: &mut Ctx, ev: &mut Vec<Event>) -> bool {
        let Some((s, _)) = self.script_of(eff, link.card) else { return true };
        let env = Env { me: ctx.me, this: ctx.this, event: ctx.trigger_card, it: None };
        let before = self.effect_player.replace(link.player);
        loop {
            if self.is_over() {
                break;
            }
            let step = match self.vm_step(&s.bytes, &mut st, &env) {
                Ok(step) => step,
                Err(e) => {
                    debug_assert!(false, "YGOScript card {} at {}: {e}", link.card, st.pc);
                    break;
                }
            };
            match step {
                Step::Next => {}
                Step::Ret(_) => break,
                Step::Action(i) => {
                    if !self.vm_action(&s.bytes, i, &mut st, ctx, ev) {
                        self.effect_player = before;
                        self.vm_suspended = Some((st, ctx.clone()));
                        self.chain.push(link.clone());
                        return false;
                    }
                }
            }
        }
        self.effect_player = before;
        true
    }

    /// Special Summon the card at `r` to `p`'s field in `position`: the
    /// zone, if it was.
    fn vm_special_summon(&mut self, p: PlayerId, r: CardRef, position: Position, fusion: bool, by: CardId, ev: &mut Vec<Event>) -> Option<usize> {
        self.players[p].free_monster_zone()?;
        let (card, proper) = self.take(r, ev)?;
        // Summoned by the card its summon condition names (Harpie Lady
        // Sisters by Elegant Egotist): properly.
        let proper = proper || self.db.script(card).is_some_and(|s| s.special_only.contains(&by));
        let zone = self.place_monster(p, card, position).expect("a free zone");
        if let Some(m) = self.players[p].monsters[zone].as_mut() {
            m.special = true;
            m.proper = proper || fusion;
        }
        if fusion {
            ev.push(Event::FusionSummon { player: p, card, zone });
        } else {
            ev.push(Event::SpecialSummon { player: p, card, zone });
        }
        self.spawned.push(Todo::SummonDone { r: CardRef::monster(p, zone), card, kind: SummonKind::Special });
        Some(zone)
    }

    /// Turn the face-down monster at `r` face-up in `position`; its FLIP
    /// effect starts.
    fn vm_flip(&mut self, r: CardRef, position: Position, ev: &mut Vec<Event>) {
        let Some(m) = self.field_card_mut(r).filter(|m| !m.position.is_face_up()) else { return };
        m.position = position;
        let card = m.card;
        ev.push(Event::Flip { player: r.player, zone: r.idx, card });
        if position.is_attack() {
            ev.push(Event::PositionChanged { player: r.player, zone: r.idx, position });
        }
        self.spawn_trigger(r, card, Trigger::Flip, None);
    }

    /// Carry out an action. `false`: it waits for the player's answer.
    fn vm_action(&mut self, code: &[u8], i: Instr, st: &mut VmState, ctx: &mut Ctx, ev: &mut Vec<Event>) -> bool {
        let mut pos = i.at;
        let _ = decode(code, &mut pos);
        st.pc = pos;
        let mut pop = || st.stack.pop();
        let cards = |v: Option<Value>| match v {
            Some(Value::Cards(c)) => c,
            _ => Vec::new(),
        };
        let int = |v: Option<Value>| match v {
            Some(Value::Int(n)) => n,
            _ => 0,
        };
        let me = ctx.me;
        match i.op {
            Op::Select => {
                let count = int(pop()).max(0) as usize;
                let cands = cards(pop());
                let picked = if cands.len() <= count {
                    cands
                } else if ctx.picked.len() >= count {
                    std::mem::take(&mut ctx.picked)
                } else {
                    // The player's choice (Fissure: a tie for the lowest ATK).
                    let options: Vec<CardRef> = cands.iter().copied().filter(|c| !ctx.picked.contains(c)).collect();
                    let left = count - ctx.picked.len();
                    self.picking = Some(Picking {
                        player: me,
                        card: ctx.card,
                        prompt: "Choose a card".into(),
                        good: options.iter().all(|r| r.player == me),
                        min: left,
                        max: left,
                        options,
                        hand_limit: false,
                        picked: Vec::new(),
                    });
                    st.stack.push(Value::Cards(cands));
                    st.stack.push(Value::Int(count as i32));
                    st.pc = i.at;
                    return false;
                };
                st.stack.push(Value::Cards(picked));
            }
            Op::Destroy => {
                let done = cards(pop()).into_iter().filter(|&r| is_field(r.loc) && self.destroy(r, false, ev)).collect();
                st.stack.push(Value::Cards(done));
            }
            Op::SendToGraveyard => {
                let mut done = Vec::new();
                for (r, card, proper) in self.take_all(&cards(pop()), ev) {
                    self.put_in_grave(r.player, card, proper);
                    ev.push(if r.loc == Location::Hand { Event::Discard { player: r.player, card } } else { Event::SentToGrave { player: r.player, card } });
                    done.push(r);
                }
                st.stack.push(Value::Cards(done));
            }
            Op::SpecialSummon => {
                let what = cards(pop());
                let position = i.args[0].int() as u16;
                // The player's choice, one monster at a time (it waits for each).
                if position == crate::script::op::position::CHOOSE
                    && let Some(&next) = what.get(ctx.positions.len())
                    && let Some(monster) = self.card_at(next)
                    && self.players[me].free_monster_zone().is_some()
                {
                    self.choosing_position = Some((me, ctx.card, monster));
                    st.stack.push(Value::Cards(what));
                    st.pc = i.at;
                    return false;
                }
                let positions = std::mem::take(&mut ctx.positions);
                let mut each: Vec<(CardRef, bool)> = what
                    .into_iter()
                    .enumerate()
                    .map(|(k, r)| {
                        let defense = match position {
                            crate::script::op::position::ATTACK => false,
                            crate::script::op::position::DEFENSE => true,
                            _ => positions.get(k).copied().unwrap_or(false),
                        };
                        (r, defense)
                    })
                    .collect();
                // The last of a pile first: the others keep their places.
                each.sort_by_key(|(r, _)| std::cmp::Reverse(r.idx));
                let mut done = Vec::new();
                for (r, defense) in each {
                    let position = if defense { Position::FaceUpDefense } else { Position::FaceUpAttack };
                    if let Some(zone) = self.vm_special_summon(me, r, position, false, ctx.card, ev) {
                        done.push(CardRef::monster(me, zone));
                    }
                }
                st.stack.push(Value::Cards(done));
            }
            Op::Flip => {
                let what = cards(pop());
                for &r in &what {
                    self.vm_flip(r, Position::FaceUpDefense, ev);
                }
                let done: Vec<CardRef> = what.into_iter().filter(|&r| self.field_card(r).is_some_and(|f| f.position.is_face_up())).collect();
                st.stack.push(Value::Cards(done));
            }
            // Ask the user for a player (they answer with
            // `Action::ChoosePlayer`, which resumes here).
            Op::ChoosePlayer => {
                if ctx.players_chosen.is_empty() {
                    self.choosing_player = Some((me, ctx.card));
                    st.pc = i.at;
                    return false;
                }
                let p = ctx.players_chosen.remove(0);
                st.stack.push(Value::Players(vec![p]));
            }
            // The effect's targets as picked: the Fusion Monster, then its
            // materials (slot 0, see `script_resolve`). Nothing if any is
            // gone.
            Op::FusionSummon => {
                let picks = slot_get(&st.targets, 0);
                let Some((&fusion, materials)) = picks.split_first() else { return true };
                let want = self.db.script(self.card_at(fusion).unwrap_or_default()).map(|s| s.materials.len()).unwrap_or(0);
                if fusion.loc != Location::Extra || materials.len() != want || want == 0 {
                    return true;
                }
                let fusion_card = self.card_at(fusion);
                for (r, card, _) in self.take_all(materials, ev) {
                    self.put_in_grave(r.player, card, false);
                    ev.push(Event::SentToGrave { player: r.player, card });
                }
                // The Extra Deck's indices hold (nothing else moved there).
                if self.card_at(fusion) == fusion_card {
                    self.vm_special_summon(me, fusion, Position::FaceUpAttack, true, ctx.card, ev);
                }
            }
            Op::Draw => {
                let count = int(pop()).max(0);
                let Some(Value::Players(ps)) = pop() else { return true };
                for p in ps {
                    for _ in 0..count {
                        self.draw(p, ev);
                    }
                }
            }
            Op::ReturnToHand => {
                let mut done = Vec::new();
                for (r, card, _) in self.take_all(&cards(pop()).into_iter().filter(|r| is_field(r.loc)).collect::<Vec<_>>(), ev) {
                    self.put_in_hand(r.player, card, ev);
                    ev.push(Event::ReturnedToHand { player: r.player, card });
                    done.push(r);
                }
                st.stack.push(Value::Cards(done));
            }
            Op::Banish => {
                let mut done = Vec::new();
                for (r, card, _) in self.take_all(&cards(pop()), ev) {
                    if self.card(card).is_some_and(|c| c.is_token()) {
                        continue;
                    }
                    self.players[r.player].banished.push(card);
                    ev.push(Event::Banished { player: r.player, card, by: me });
                    done.push(r);
                }
                st.stack.push(Value::Cards(done));
            }
            Op::ChangePosition => {
                let defense = i.args[0].int() as u16 == crate::script::op::position::DEFENSE;
                let mut done = Vec::new();
                for r in cards(pop()) {
                    let Some(m) = self.field_card(r).filter(|_| r.loc == Location::Monster) else { continue };
                    if m.position == Position::FaceDownDefense {
                        // Face-down to Attack: flipped face-up (its FLIP
                        // effect starts); to Defense: nothing changes.
                        if !defense {
                            self.vm_flip(r, Position::FaceUpAttack, ev);
                            done.push(r);
                        }
                        continue;
                    }
                    let to = if defense { Position::FaceUpDefense } else { Position::FaceUpAttack };
                    if m.position != to
                        && let Some(m) = self.field_card_mut(r)
                    {
                        m.position = to;
                        ev.push(Event::PositionChanged { player: r.player, zone: r.idx, position: to });
                        done.push(r);
                    }
                }
                st.stack.push(Value::Cards(done));
            }
            Op::Reveal => {
                for r in cards(pop()) {
                    if let Some(card) = self.card_at(r) {
                        ev.push(Event::Revealed { player: r.player, card });
                    }
                }
            }
            // Equip this card to the monster; it gives it ATK and DEF (or,
            // `original`, they become its original ATK and DEF).
            Op::Equip => {
                let def = int(pop());
                let atk = int(pop());
                let to = cards(pop());
                let Some(mut this) = ctx.this else { return true };
                let target = to.first().copied().filter(|&t| t.loc == Location::Monster && self.field_card(t).is_some_and(|m| m.position.is_face_up()));
                // From the hand (a monster card, Cocoon of Evolution): to a
                // Spell & Trap Zone first. If its monster is gone, face-down
                // or no longer the player's, or there's no zone, the card
                // goes to the GY instead.
                if this.loc == Location::Hand {
                    let hand = &self.players[this.player].hand;
                    let Some(idx) = (hand.get(this.idx) == Some(&ctx.card)).then_some(this.idx).or_else(|| hand.iter().position(|&c| c == ctx.card))
                    else {
                        return true;
                    };
                    let zone = self.players[this.player].free_spell_trap_zone();
                    let (Some(zone), Some(_)) = (zone, target.filter(|t| t.player == this.player)) else {
                        let card = self.players[this.player].hand.remove(idx);
                        self.put_in_grave(this.player, card, true);
                        ev.push(Event::SentToGrave { player: this.player, card });
                        return true;
                    };
                    let card = self.players[this.player].hand.remove(idx);
                    self.players[this.player].spell_traps[zone] = Some(FieldCard::new(card, Position::FaceUpAttack, self.turn));
                    ev.push(Event::Placed { player: this.player, card });
                    this = CardRef::spell_trap(this.player, zone);
                    ctx.this = Some(this);
                }
                let Some(target) = target else { return true };
                let original = i.args[0].int() as u16 & crate::script::op::EQUIP_ORIGINAL != 0;
                let Some(f) = self.field_card_mut(this) else { return true };
                f.equipped_to = Some(target);
                if original {
                    f.script_original = Some([atk, def]);
                } else {
                    f.script_equip = [atk, def];
                }
                let card = f.card;
                ctx.stays = true;
                ev.push(Event::Equip { player: me, card, to: target });
            }
            Op::GainLp | Op::Damage => {
                let amount = int(pop());
                let Some(Value::Players(ps)) = pop() else { return true };
                let delta = if i.op == Op::GainLp { amount } else { -amount };
                for p in ps {
                    self.change_lp(p, delta, false, ev);
                }
            }
            // From a GY or the Deck to the owner's hand.
            Op::AddToHand => {
                let mut done = Vec::new();
                let from: Vec<CardRef> = cards(pop()).into_iter().filter(|r| matches!(r.loc, Location::Grave | Location::Deck)).collect();
                for (r, card, _) in self.take_all(&from, ev) {
                    self.put_in_hand(r.player, card, ev);
                    ev.push(Event::AddedToHand { player: r.player, card });
                    done.push(r);
                }
                st.stack.push(Value::Cards(done));
            }
            // Destroyed in the N-th End Phase of those players after this
            // turn (Steel Scorpion).
            Op::DestroyAt => {
                let n = i.args[0].int() as u32;
                let mask = i.args[1].int() as u16;
                let whose = if mask == who::USER { me } else { opponent(me) };
                let turn = self.turn;
                for r in cards(pop()) {
                    if let Some(m) = self.field_card_mut(r).filter(|_| r.loc == Location::Monster) {
                        m.doom = Some(crate::state::Doom { left: n, of: n, whose, since: turn });
                    }
                }
            }
            // It can't attack during its controller's next turn (Electric
            // Lizard).
            Op::CannotAttackNextTurn => {
                let tp = self.turn_player;
                let turn = self.turn;
                for r in cards(pop()) {
                    if let Some(m) = self.field_card_mut(r).filter(|_| r.loc == Location::Monster) {
                        m.no_attack_turn = Some(if r.player == tp { turn + 2 } else { turn + 1 });
                    }
                }
            }
            // Targets are chosen at activation (D20).
            _ => {}
        }
        true
    }
}
