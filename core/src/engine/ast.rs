//! Ancient Sanctuary (AST): the engine features its cards need, kept apart
//! from the rest of the engine, which calls these hooks.

use super::{Ctx, Duel, is_field, opponent, players_for};
use crate::action::{Action, AttackTarget};
use crate::card::{CardId, CardKind};
use crate::effects::{Amount, CardFilter, Condition, Duration, EffectDecl, Operation, Selector, Static, Trigger};
use crate::event::Event;
use crate::state::*;
use crate::Phase;

/// What AST cards keep track of during a duel.
#[derive(Debug, Clone, Default)]
pub(super) struct AstState {
    /// Monsters whose ATK and DEF are switched until the end of a turn.
    swapped: Vec<(CardRef, CardId, u32)>,
    /// Monsters whose ATK/DEF are set in a turn: (where, card, turn, ATK, DEF).
    pub(super) set_stats: Vec<(CardRef, CardId, u32, Option<i32>, Option<i32>)>,
    /// Monsters that battled a `PinsBattled` monster: (it, its card, the
    /// monster, its card).
    pinned: Vec<(CardRef, CardId, CardRef, CardId)>,
    /// ATK given by Equip Cards on top of their own: (equip, its card, ATK).
    equip_atk: Vec<(CardRef, CardId, i32)>,
    /// The last tribute cost each card paid: (its zone, card, highest Level,
    /// total ATK, total DEF).
    costs: Vec<(CardRef, CardId, u32, i32, i32)>,
    /// Monsters destroyed when a card leaves the field: (card's zone, card,
    /// monster, its card).
    tied: Vec<(CardRef, CardId, CardRef, CardId)>,
    /// Dora of Fate: (player, Level, damage per Level, turn).
    fates: Vec<(PlayerId, u32, i32, u32)>,
    /// Monsters flipped while a `LockFlipped` card was face-up: (card's zone,
    /// card, monster, its card).
    flip_locked: Vec<(CardRef, CardId, CardRef, CardId)>,
    /// The attacker of the current battle and whether its target was
    /// face-down when attacked.
    pub(super) face_down_target: Option<(CardRef, bool)>,
}

/// Whether the card at a ref is still `id`.
fn same(d: &Duel, r: CardRef, id: CardId) -> bool {
    d.card_at(r) == Some(id)
}

impl Duel {
    // ------------------------------------------------------------- statics

    /// Statics as printed, with `While` statics opened up while their
    /// conditions hold.
    pub(super) fn ast_expand(&self, p: PlayerId, r: CardRef, statics: &[Static]) -> Vec<(PlayerId, CardRef, Static)> {
        let mut out = Vec::new();
        for s in statics {
            match s {
                Static::While { cond, statics } => {
                    // Its condition may look at cards whose own statics
                    // are read on the way (Mermaid Knight's count meets a
                    // field stand-in's negation check): there, `While`
                    // statics don't hold, so there is no endless recursion.
                    if self.checking_while.replace(true) {
                        continue;
                    }
                    let holds = cond.iter().all(|c| self.condition_holds(c, p, Some(r), None, &[]));
                    self.checking_while.set(false);
                    if holds {
                        out.extend(self.ast_expand(p, r, statics));
                    }
                }
                s => out.push((p, r, s.clone())),
            }
        }
        out
    }

    /// ATK/DEF changes of AST cards: LP-difference gains, Equip bonuses and
    /// values set until the end of the turn.
    pub(super) fn ast_stat(&self, r: CardRef, atk: bool, mut v: i32) -> i32 {
        let Some(m) = self.field_card(r) else { return v };
        let card = m.card;
        if m.position.is_face_up() {
            if self.own_statics(r).contains(&Static::LpDiffBoost) {
                v += (self.players[r.player].lp - self.players[opponent(r.player)].lp).max(0);
            }
            if atk {
                for &(er, eid, a) in &self.ast.equip_atk {
                    if same(self, er, eid)
                        && self.field_card(er).is_some_and(|f| f.equipped_to == Some(r))
                        && !self.negated_at(er)
                    {
                        v += a;
                    }
                }
            }
        }
        for &(sr, sid, turn, a, d) in &self.ast.set_stats {
            if sr == r && sid == card && turn == self.turn {
                if let Some(x) = if atk { a } else { d } {
                    v = x;
                }
            }
        }
        v
    }

    /// Whether the monster at `r` has its ATK and DEF switched (Weapon Change).
    pub(super) fn ast_swapped(&self, r: CardRef) -> bool {
        let Some(id) = self.card_at(r) else { return false };
        self.ast.swapped.iter().filter(|&&(sr, sid, until)| sr == r && sid == id && until >= self.turn).count() % 2 == 1
    }

    /// The filter fields AST added.
    pub(super) fn ast_matches(&self, f: &CardFilter, r: CardRef) -> bool {
        let Some(id) = self.card_at(r) else { return false };
        let Some(c) = self.card(id) else { return false };
        let field = self.field_card(r);
        if let Some(min) = f.def_min {
            let def = if field.is_some() { self.def(r) } else { c.def };
            if def < min {
                return false;
            }
        }
        if f.ids_not.contains(&id) {
            return false;
        }
        if let Some(part) = &f.name_contains
            && !c.in_archetype(part)
            && !self.treated_name_has(r, part)
        {
            return false;
        }
        if let Some(a) = f.attacked
            && field.is_none_or(|m| m.attacked_this_turn) != a
        {
            return false;
        }
        if !f.not_equipped_with.is_empty() && self.equips_of(r).iter().any(|(eq, _)| f.not_equipped_with.contains(eq)) {
            return false;
        }
        if let Some(n) = f.namesakes_field_min {
            let count = self.players.iter().flat_map(|p| p.monsters.iter().flatten()).filter(|m| m.card == id && m.position.is_face_up()).count();
            if r.loc != Location::Monster || count < n {
                return false;
            }
        }
        if let Some(n) = f.namesakes_min {
            let count = self.players[r.player]
                .monsters
                .iter()
                .flatten()
                .filter(|m| m.card == id && m.position.is_face_up())
                .count();
            if r.loc != Location::Monster || count < n {
                return false;
            }
        }
        true
    }

    pub(super) fn ast_condition(&self, c: &Condition, me: PlayerId, this: Option<CardRef>, trigger_card: Option<CardRef>) -> bool {
        match c {
            Condition::LpHigher => self.players[me].lp > self.players[opponent(me)].lp,
            Condition::TriggerAtkBelowDef => match (this, trigger_card) {
                (Some(t), Some(a)) if self.field_card(a).is_some() && self.field_card(t).is_some() => {
                    self.atk(a) < self.def(t)
                }
                _ => false,
            },
            Condition::TriggerAttackedDirectly => trigger_card.is_some_and(|t| self.ioc_hit_directly(t)),
            Condition::KilledFaceDown => this.is_some_and(|t| self.ast.face_down_target == Some((t, true))),
            Condition::NotFewer { filter, than } => {
                self.candidates(filter, me, this).len() >= self.candidates(than, me, this).len()
            }
            _ => false,
        }
    }

    pub(super) fn ast_amount(&self, a: &Amount, ctx: &Ctx) -> i32 {
        let cost = self.ast_cost(ctx);
        match a {
            Amount::CostAtk { .. } => ctx.cost_atk,
            Amount::CostDef { .. } => cost.map_or(0, |c| c.4),
            Amount::LpDiff { .. } => (self.players[ctx.me].lp - self.players[opponent(ctx.me)].lp).max(0),
            Amount::LevelOf { level_of, each } => {
                let levels: i32 = self
                    .select(level_of, ctx)
                    .into_iter()
                    .filter_map(|r| self.card_at(r).and_then(|id| self.card(id)))
                    .map(|c| c.level as i32)
                    .sum();
                levels * each
            }
            _ => 0,
        }
    }

    /// The tribute cost the card using `ctx` paid last.
    fn ast_cost(&self, ctx: &Ctx) -> Option<(CardRef, CardId, u32, i32, i32)> {
        let this = ctx.this?;
        self.ast.costs.iter().rev().find(|c| c.0 == this && c.1 == ctx.card).copied()
    }

    /// Note the monsters tributed (as a cost) by the card using `ctx`.
    pub(super) fn ast_note_cost(&mut self, ctx: &Ctx, monsters: &[CardRef]) {
        let Some(this) = ctx.this else { return };
        let level = monsters
            .iter()
            .filter_map(|&r| self.card_at(r).and_then(|id| self.card(id)))
            .map(|c| c.level as u32)
            .max()
            .unwrap_or(0);
        let atk = monsters.iter().map(|&r| self.atk(r)).sum();
        let def = monsters.iter().map(|&r| self.def(r)).sum();
        self.ast.costs.retain(|c| !(c.0 == this && c.1 == ctx.card));
        self.ast.costs.push((this, ctx.card, level, atk, def));
    }

    // --------------------------------------------------------------- battle

    /// A monster `PinsBattled` holds (it can't attack or change position).
    fn ast_pinned(&self, r: CardRef) -> bool {
        let Some(id) = self.card_at(r) else { return false };
        self.ast.pinned.iter().any(|&(gr, gid, mr, mid)| {
            mr == r
                && mid == id
                && same(self, gr, gid)
                && self.field_card(gr).is_some_and(|g| g.position.is_attack())
                && self.own_statics(gr).contains(&Static::PinsBattled)
        })
    }

    pub(super) fn ast_attack_blocked(&self, r: CardRef) -> bool {
        self.ast_pinned(r)
    }

    pub(super) fn ast_position_fixed(&self, r: CardRef) -> bool {
        if self.ast_pinned(r) {
            return true;
        }
        let Some(id) = self.card_at(r) else { return false };
        self.ast.flip_locked.iter().any(|&(jr, jid, mr, mid)| {
            mr == r && mid == id && same(self, jr, jid) && self.own_statics(jr).contains(&Static::LockFlipped)
        })
    }

    /// Battle damage as statics change it before damage calculation:
    /// doubled (Piranha Army, Stone Statue of the Aztecs) or none (The
    /// Sanctuary in the Sky, Dark Flare Knight). The rest is in
    /// `adjust_battle_damage`.
    pub(super) fn ast_battle_damage(&self, a_ref: CardRef, target: AttackTarget, to: PlayerId, amount: i32) -> i32 {
        if amount <= 0 {
            return amount;
        }
        let d_ref = match target {
            AttackTarget::Monster(z) => Some(CardRef::monster(opponent(a_ref.player), z)),
            AttackTarget::Direct => None,
        };
        // The monster of `to`'s in this battle.
        let mine = if a_ref.player == to { Some(a_ref) } else { d_ref };
        let mut amount = amount;
        for (owner, src, s) in self.statics() {
            match s {
                Static::NoBattleDamageWith { filter } => {
                    let covered = mine.is_some_and(|m| match &filter {
                        None => m == src,
                        Some(f) => self.matches(f, owner, m, Some(src)),
                    });
                    if covered {
                        return 0;
                    }
                }
                // Canyon: attacking a monster that matches.
                Static::DoubleBattleDamage { defender: Some(f), .. } => {
                    if d_ref.is_some_and(|d| self.matches(&f, owner, d, Some(src))) && to == a_ref.player {
                        amount *= 2;
                    }
                }
                Static::DoubleBattleDamage { direct: true, .. } => {
                    if src == a_ref && d_ref.is_none() && to != a_ref.player {
                        amount *= 2;
                    }
                }
                Static::DoubleBattleDamage { direct: false, .. } => {
                    if Some(src) == d_ref && to == a_ref.player {
                        amount *= 2;
                    }
                }
                _ => {}
            }
        }
        // Cross Counter.
        self.fet_adjust_battle_damage(a_ref, d_ref, to, amount)
    }

    /// A battle is about to be calculated: `PinsBattled` monsters note the
    /// other monster.
    pub(super) fn ast_on_battle(&mut self, a_ref: CardRef, target: AttackTarget) {
        let AttackTarget::Monster(z) = target else { return };
        let d_ref = CardRef::monster(opponent(a_ref.player), z);
        for (x, y) in [(a_ref, d_ref), (d_ref, a_ref)] {
            let (Some(xid), Some(yid)) = (self.card_at(x), self.card_at(y)) else { continue };
            if self.field_card(x).is_some_and(|m| m.position.is_attack()) && self.own_statics(x).contains(&Static::PinsBattled) {
                self.ast.pinned.push((x, xid, y, yid));
            }
        }
    }

    /// Disc Fighter: the target is destroyed before damage calculation.
    pub(super) fn ast_before_damage(&mut self, a_ref: CardRef, target: AttackTarget, ev: &mut Vec<Event>) {
        let AttackTarget::Monster(z) = target else { return };
        let d_ref = CardRef::monster(opponent(a_ref.player), z);
        // A target attacked face-down is flipped before this, but it wasn't
        // face-up when the Damage Step started (Ninja Grandmaster Sasuke).
        let was_face_down = self.ast.face_down_target == Some((a_ref, true));
        let hit = self.own_statics(a_ref).into_iter().any(|s| match s {
            Static::DestroyBeforeDamage { vs } => {
                !(was_face_down && vs.face_up == Some(true)) && self.matches(&vs, a_ref.player, d_ref, Some(a_ref))
            }
            _ => false,
        });
        if hit {
            let before = self.acting.replace(a_ref.player);
            self.destroy(d_ref, ev);
            self.acting = before;
        }
    }

    // ----------------------------------------------------------- card moves

    /// Grave Protector: a monster destroyed by battle is shuffled into the
    /// Deck instead; Amazoness Trainee: put at the bottom of it. Whether it
    /// was.
    pub(super) fn ast_to_deck_instead(&mut self, owner: PlayerId, card: CardId, from: CardRef, ev: &mut Vec<Event>) -> bool {
        if !(self.by_battle && from.loc == Location::Monster) {
            return false;
        }
        let bottom = self.deck_bottoming;
        if !bottom && !self.any_static(|_, _, s| *s == Static::BattleDestroyedToDeck) {
            return false;
        }
        if self.card(card).is_some_and(|c| c.is_extra_deck()) {
            self.players[owner].extra.push(card);
            ev.push(Event::ReturnedToExtra { player: owner, card });
        } else if bottom {
            self.players[owner].deck.insert(0, card);
            ev.push(Event::ReturnedToDeck { player: owner, card, bottom: true });
        } else {
            self.players[owner].deck.push(card);
            ev.push(Event::ReturnedToDeck { player: owner, card, bottom: false });
            self.shuffle_deck(owner);
            ev.push(Event::DeckShuffled { player: owner });
        }
        true
    }

    /// A card reached its owner's GY at `at` (from `from`).
    pub(super) fn ast_on_grave(&mut self, owner: PlayerId, card: CardId, from: CardRef, at: CardRef) {
        if !same(self, at, card) {
            return;
        }
        if from.loc == Location::Hand {
            self.spawn_trigger(at, card, Trigger::HandToGrave, None);
            if self.discarding && self.acting == Some(opponent(owner)) {
                self.happen(crate::effects::EventKind::DiscardedByOpponent, owner, None);
            }
        }
        if from.loc == Location::Monster && self.destroying {
            self.happen(crate::effects::EventKind::MonsterDestroyed, owner, Some(at));
        }
    }

    /// A card is leaving where it is: monsters tied to it are destroyed.
    pub(super) fn ast_on_take(&mut self, r: CardRef, ev: &mut Vec<Event>) {
        if !is_field(r.loc) || self.ast.tied.is_empty() {
            return;
        }
        let Some(id) = self.card_at(r) else { return };
        let (gone, keep): (Vec<_>, Vec<_>) = std::mem::take(&mut self.ast.tied).into_iter().partition(|t| t.0 == r && t.1 == id);
        self.ast.tied = keep;
        for (_, _, m, mid) in gone {
            if same(self, m, mid) {
                self.destroy(m, ev);
            }
        }
    }

    /// Protector of the Sanctuary: `player` can't draw now.
    pub(super) fn ast_draw_blocked(&self, player: PlayerId) -> bool {
        self.phase != Phase::Draw
            && self.any_static(|owner, _, s| {
                matches!(s, Static::NoDrawOutsideDrawPhase { controller } if players_for(*controller, owner).contains(&player))
            })
    }

    /// Amplifier: the negator at `src` (Jinzo) doesn't touch `p`'s cards.
    pub(super) fn ast_exempt(&self, src: Option<CardRef>, p: PlayerId) -> bool {
        let Some(s) = src.filter(|s| s.player == p && s.loc == Location::Monster) else { return false };
        self.raw_statics()
            .into_iter()
            .any(|(_, er, st)| st == Static::ExemptOwnTraps && self.field_card(er).and_then(|f| f.equipped_to) == Some(s))
    }

    /// Whether `p` may activate `id` after all: what blocks it only blocks
    /// other players' cards (Jinzo with Amplifier).
    pub(super) fn ast_activation_allowed(&self, p: PlayerId, id: CardId) -> bool {
        let Some(c) = self.card(id) else { return false };
        if c.is_monster() || self.spell_trap_lock.is_some_and(|t| self.turn < t) || self.prohibited(id) {
            return false;
        }
        !self.negators().into_iter().any(|(src, f, no_activate)| {
            no_activate && self.card_matches(&f, id) && src.is_none_or(|s| !self.negated_at(s)) && !self.ast_exempt(src, p)
        })
    }

    /// Spell Economics: the user of `ctx` pays no LP for this Spell.
    pub(super) fn ast_free_cost(&self, ctx: &Ctx) -> bool {
        self.card(ctx.card).is_some_and(|c| c.kind == CardKind::Spell)
            && self.any_static(|owner, _, s| *s == Static::NoSpellLpCost && owner == ctx.me)
    }

    /// The End of Anubis: whether the link is an effect in a GY or one that
    /// targets a card in a GY, while that is negated.
    pub(super) fn ast_link_negated(&self, link: &super::Link, eff: &EffectDecl) -> bool {
        if !self.any_static(|_, _, s| *s == Static::NegateGraveEffects) {
            return false;
        }
        if link.source.loc == Location::Grave {
            return true;
        }
        let refs: Vec<CardRef> = link.targets.iter().map(|(r, _)| *r).collect();
        eff.split(&refs).into_iter().any(|(name, part)| name != "cost" && part.iter().any(|r| r.loc == Location::Grave))
    }

    /// King of the Swamp: the card at `r` can stand in for the named
    /// material `m` (one substitute for each Fusion).
    pub(super) fn ast_substitutes(&self, m: &CardFilter, r: CardRef, picked: &[CardRef]) -> bool {
        let subs = |r: CardRef| {
            self.card_at(r)
                .and_then(|id| self.card(id))
                .is_some_and(|c| c.effects.iter().any(|e| e.statics.contains(&Static::FusionSubstitute)))
        };
        !m.ids.is_empty() && subs(r) && !picked.iter().any(|&q| subs(q))
    }

    /// Double Coston: Tribute Summons of 2-Tribute monsters with one
    /// monster that counts as 2.
    pub(super) fn ast_double_tribute_summons(&self, p: PlayerId, out: &mut Vec<Action>) {
        // Not with Fusion Fever.
        if !self.can_tribute() || self.tribute_summons_barred(p) {
            return;
        }
        let extra = self.extra_tributes(p);
        let doubles: Vec<(usize, CardFilter)> = (0..MONSTER_ZONES)
            .filter_map(|z| {
                let r = CardRef::monster(p, z);
                self.own_statics(r).into_iter().find_map(|s| match s {
                    Static::DoubleTribute { filter } => Some((z, filter)),
                    _ => None,
                })
            })
            .collect();
        if doubles.is_empty() {
            return;
        }
        for (hand_idx, &id) in self.players[p].hand.iter().enumerate() {
            let Some(card) = self.card(id) else { continue };
            if !card.can_normal_summon() || self.prohibited(id) {
                continue;
            }
            // Tribute Payment: the double Tribute counts as 2 towards the
            // Tributes needed with the curse's, the rest are other monsters.
            let need = if extra == 0 {
                if card.tributes_required() != 2 {
                    continue;
                }
                2
            } else {
                let level = self.level_at(CardRef::hand(p, hand_idx), id);
                match self.tributes_needed(p, &crate::CardData { level, ..card.clone() }) {
                    0 => continue,
                    n => n + extra,
                }
            };
            if need < 2 {
                continue;
            }
            for (z, f) in &doubles {
                if !self.card_matches(f, id) {
                    continue;
                }
                let others: Vec<Vec<usize>> = if need == 2 {
                    vec![Vec::new()]
                } else {
                    self.tribute_options(p, need - 2).into_iter().filter(|t| !t.contains(z)).collect()
                };
                for rest in others {
                    let mut tributes = vec![*z];
                    tributes.extend(rest);
                    if self.may_summon(p, id, false) {
                        out.push(Action::NormalSummon { hand_idx, tributes: tributes.clone() });
                    }
                    out.push(Action::SetMonster { hand_idx, tributes });
                }
            }
        }
    }

    /// Dora of Fate: `card` was just Normal Summoned at `r`.
    pub(super) fn ast_on_normal_summon(&mut self, r: CardRef, card: CardId, ev: &mut Vec<Event>) {
        let level = self.card(card).map_or(0, |c| c.level as u32);
        let turn = self.turn;
        let due: Vec<usize> = (0..self.ast.fates.len())
            .filter(|&i| {
                let (p, l, _, t) = self.ast.fates[i];
                p == r.player && t == turn && self.turn_player == p && l == level + 1
            })
            .collect();
        for i in due.into_iter().rev() {
            let (p, l, each, _) = self.ast.fates.remove(i);
            self.change_lp(opponent(p), -(l as i32 * each), ev);
        }
    }

    /// Judgment of the Desert: a monster was flipped face-up at `r`.
    pub(super) fn ast_on_flip(&mut self, r: CardRef, card: CardId) {
        let lockers: Vec<CardRef> =
            self.statics().into_iter().filter(|(_, _, s)| *s == Static::LockFlipped).map(|(_, src, _)| src).collect();
        for src in lockers {
            if let Some(sid) = self.card_at(src) {
                self.ast.flip_locked.push((src, sid, r, card));
            }
        }
    }

    // ----------------------------------------------------------- operations

    /// Carry out an AST operation: `Some(cards acted on)`, or `None` when it
    /// ran other operations (which set `ctx.done` themselves).
    pub(super) fn ast_op(&mut self, op: &Operation, ctx: &mut Ctx, ev: &mut Vec<Event>) -> Option<usize> {
        let me = ctx.me;
        let turn = self.turn;
        let monsters = |d: &Duel, what: &Selector, ctx: &Ctx| -> Vec<(CardRef, CardId)> {
            d.select(what, ctx)
                .into_iter()
                .filter(|r| r.loc == Location::Monster)
                .filter_map(|r| d.card_at(r).map(|id| (r, id)))
                .collect()
        };
        match op {
            Operation::SwapAtkDefFor { what, lasts } => {
                let until = match lasts {
                    Duration::Turn | Duration::Battle | Duration::BattlePhase => turn,
                    Duration::NextTurn => turn + 1,
                    Duration::Forever => u32::MAX,
                };
                let picked: Vec<_> = monsters(self, what, ctx).into_iter().filter(|&(r, _)| self.face_up_at(r)).collect();
                for &(r, id) in &picked {
                    self.ast.swapped.push((r, id, until));
                }
                Some(picked.len())
            }
            Operation::SetStatUntilEnd { what, atk, def } => {
                let (atk, def) = (atk.as_ref().map(|a| self.amount(a, ctx)), def.as_ref().map(|d| self.amount(d, ctx)));
                let picked: Vec<_> = monsters(self, what, ctx).into_iter().filter(|&(r, _)| self.face_up_at(r)).collect();
                for &(r, id) in &picked {
                    self.ast.set_stats.push((r, id, turn, atk, def));
                }
                Some(picked.len())
            }
            Operation::CoinCount { times, cases } => {
                let n = (*times).clamp(1, crate::effects::MAX_COIN_COUNT);
                // Let's Go Gambling may ask first: the operation runs
                // again once answered.
                let results = self.toss_coins(me, n, None, ctx, ev)?;
                let heads = results.iter().filter(|&&h| h).count() as u32;
                if let Some(case) = cases.iter().find(|c| c.heads == heads) {
                    let then = case.then.clone();
                    self.run_ops(&then, ctx, ev);
                    return None;
                }
                Some(0)
            }
            Operation::EquipBoostPerDone { atk } => {
                let Some(er) = ctx.equip_ref.or(ctx.zone_ref) else { return Some(0) };
                let Some(id) = self.card_at(er) else { return Some(0) };
                let n = ctx.done as i32;
                if n > 0 {
                    self.ast.equip_atk.push((er, id, atk * n));
                }
                Some(ctx.done)
            }
            Operation::LevelFromCost { plus, then } => {
                let level = self.ast_cost(ctx).map_or(0, |c| c.2) as i32 + plus;
                let level = level.clamp(0, u8::MAX as i32) as u8;
                let ops: Vec<Operation> = then
                    .iter()
                    .cloned()
                    .map(|mut o| {
                        if let Operation::Pick { filter, .. } = &mut o {
                            filter.level_max = Some(level);
                        }
                        o
                    })
                    .collect();
                self.run_ops(&ops, ctx, ev);
                None
            }
            Operation::TieMonster { what } => {
                let Some(zr) = ctx.zone_ref.filter(|z| is_field(z.loc)) else { return Some(0) };
                let Some(zid) = self.card_at(zr) else { return Some(0) };
                let picked = monsters(self, what, ctx);
                for &(r, id) in &picked {
                    self.ast.tied.push((zr, zid, r, id));
                }
                ctx.stays = true;
                Some(picked.len())
            }
            Operation::SummonLevelBurn { what, each } => {
                let Some((_, id)) = monsters(self, what, ctx).into_iter().find(|&(r, _)| self.face_up_at(r)) else {
                    return Some(0);
                };
                let level = self.card(id).map_or(0, |c| c.level as u32);
                // The user's next turn.
                let next = if self.turn_player == me { turn + 2 } else { turn + 1 };
                self.ast.fates.push((me, level, *each, next));
                Some(1)
            }
            _ => Some(0),
        }
    }

    fn face_up_at(&self, r: CardRef) -> bool {
        self.field_card(r).is_some_and(|m| m.position.is_face_up())
    }
}
