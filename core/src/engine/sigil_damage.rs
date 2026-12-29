//! Damage and LP: what sigils and curses change about damage dealt and
//! taken, LP gained and LP paid, all in one order (rules
//! `order-of-damage-changes`, `order-of-lp-gains`, `order-of-lp-costs`,
//! CARD_INTERPRETATIONS.md section 14).
//!
//! Effect damage: turned into LP; stopped by a card; the sigils' multipliers,
//! multiplied together and rounded down once; "less 400"; "you take no
//! damage instead"; the curses' multipliers, rounded down once.
//! Battle damage (`Duel::battle_outcome`): what cards do to it; made effect
//! damage; the sigils' multipliers; "you take no damage instead"; the
//! curses' multipliers.

use super::*;
use crate::effects::EffectDecl;
use crate::script::op::{event, lp_rule, rule, times};

/// Which multipliers apply: the sigils', then the curses'.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Stage {
    Sigils,
    Curses,
}

/// A sigil's effect that stops damage: where the sigil is, which effect.
pub(crate) type Stopper = (CardRef, usize);

/// A Doomsday Clock: how often it dealt damage, and the damage it stopped
/// since.
#[derive(Debug, Clone, Copy, Default)]
pub(super) struct Clock {
    strikes: i32,
    stored: i32,
}

/// `n` times all of them, rounded down once.
fn times_all(n: i32, by: &[(CardRef, i32, i32)]) -> i32 {
    let (num, den) = by.iter().fold((n as i128, 1i128), |(num, den), &(_, a, b)| (num * a as i128, den * b as i128));
    (num / den) as i32
}

impl Duel {
    pub(super) fn no_sigils(&self) -> bool {
        self.players.iter().all(|p| p.sigils.is_empty())
    }

    /// The multipliers of `kind` (`op::times`) for `p`: whose, and by what.
    /// `by`: whose effect or monster deals it.
    fn times(&self, stage: Stage, p: PlayerId, kind: i32, by: Option<PlayerId>) -> Vec<(CardRef, i32, i32)> {
        let mut out = Vec::new();
        for q in 0..2 {
            for (at, c) in self.sigil_effects(q) {
                let Continuous::Times { who, kind: k, num, den } = *c else { continue };
                if (k & times::CURSE != 0) != (stage == Stage::Curses) || k & kind == 0 || !players_for(who, q).contains(&p) {
                    continue;
                }
                // "Effect damage you inflict".
                if k & times::INFLICTED != 0 && by != Some(q) {
                    continue;
                }
                out.push((at, num, den));
            }
        }
        out
    }

    /// `n`, times every one of those, rounded down once.
    fn multiplied(&self, stage: Stage, p: PlayerId, kind: i32, by: Option<PlayerId>, n: i32) -> i32 {
        times_all(n, &self.times(stage, p, kind, by))
    }

    /// `n`, times those that make it more only; and the sigils, the curses
    /// that make it less.
    fn uncut(&self, p: PlayerId, kind: i32, by: Option<PlayerId>, n: i32) -> (i32, [Vec<CardRef>; 2]) {
        let [(more_s, less_s), (more_c, less_c)] = [Stage::Sigils, Stage::Curses].map(|s| self.times(s, p, kind, by).into_iter().partition::<Vec<_>, _>(|&(_, a, b)| a >= b));
        (times_all(times_all(n, &more_s), &more_c), [less_s, less_c].map(|v| v.into_iter().map(|x| x.0).collect()))
    }

    /// The damage `p` takes is `left` of `full`, by the sigils and curses
    /// at `by`.
    fn tell_cut(&self, p: PlayerId, full: i32, left: i32, battle: bool, by: Vec<CardRef>, ev: &mut Vec<Event>) {
        let by: Vec<CardId> = by.into_iter().filter_map(|r| self.card_at(r)).collect();
        if left < full && !by.is_empty() {
            ev.push(Event::DamageCut { player: p, full, left, battle, by });
        }
    }

    /// The numbers of the rules of `kind` (`op::lp_rule`) for `p`, and the
    /// player whose they are.
    fn lp_rules(&self, kind: i32, p: PlayerId) -> Vec<(CardRef, i32, i32)> {
        let mut out = Vec::new();
        for q in 0..2 {
            out.extend(self.sigil_effects(q).filter_map(|(at, c)| match *c {
                Continuous::LpRule { who, kind: k, n, more } if k == kind && players_for(who, q).contains(&p) => Some((at, n, more)),
                _ => None,
            }));
        }
        out
    }

    /// The first of `p`'s sigils that says "you take no damage instead" of
    /// this (`kind`) and has a use left.
    fn stopper(&self, kind: i32, p: PlayerId, fits: impl Fn(i32) -> bool) -> Option<Stopper> {
        self.players[p].sigils.iter().enumerate().find_map(|(i, s)| {
            let at = CardRef::sigil(p, i);
            let holds = |e: &EffectDecl| e.continuous.iter().any(|c| matches!(*c, Continuous::LpRule { kind: k, n, .. } if k == kind && fits(n)));
            self.card(s.id)?.effects.iter().enumerate().find(|&(k, e)| holds(e) && !self.sigil_used(at, k)).map(|(k, _)| (at, k))
        })
    }

    fn use_stopper(&mut self, (at, effect): Stopper) {
        if let Some(id) = self.card_at(at) {
            self.count_use(at.player, at, id, effect);
        }
    }

    // ------------------------------------------------------ turned around

    /// Reversed Remedy, either player's.
    fn remedy(&self) -> bool {
        self.remedy_at().is_some()
    }

    fn remedy_at(&self) -> Option<CardRef> {
        (0..2).find_map(|p| self.lp_rules(lp_rule::ALL_REVERSED, p).first().map(|r| r.0))
    }

    /// `does` changes `p`'s LP the other way round, by the sigil or curse
    /// at `by`: told before, if anything comes of it.
    fn tell_turned(&mut self, p: PlayerId, by: Option<CardRef>, gain: bool, cost: bool, ev: &mut Vec<Event>, does: impl FnOnce(&mut Self, &mut Vec<Event>)) {
        let told = ev.len();
        ev.extend(by.and_then(|at| self.card_at(at)).map(|card| Event::TurnedAround { player: p, card, gain, cost }));
        let from = ev.len();
        does(self, ev);
        if ev.len() == from {
            ev.truncate(told);
        }
    }

    /// Effect damage to `p` is LP they gain, and LP they would gain is
    /// damage: Reversed Remedy or Effect Reverser, not both (they cancel
    /// out).
    fn turned_around(&self, p: PlayerId) -> bool {
        self.turned_by(p).is_some()
    }

    /// The one that does.
    fn turned_by(&self, p: PlayerId) -> Option<CardRef> {
        if self.no_sigils() {
            return None;
        }
        // Amplified, only by the cursed player's effects.
        let reverser = self.lp_rules(lp_rule::EFFECTS_REVERSED, p).into_iter().find(|&(at, by_holder, _)| by_holder == 0 || self.effect_player == Some(at.player)).map(|r| r.0);
        self.remedy_at().xor(reverser)
    }

    /// `p` can't gain LP (Zombie's Bargain).
    fn no_lp_gain(&self, p: PlayerId) -> bool {
        !self.no_sigils() && !self.lp_rules(lp_rule::NO_GAIN, p).is_empty()
    }

    // ------------------------------------------------------ battle damage

    /// The battle damage `n` that `p` would take from `src`, as sigils and
    /// curses make it: how much, whether it is effect damage now (Scorching
    /// Strikes), and the sigil that stops it (Straw Doll).
    pub(super) fn changed_battle_damage(&self, p: PlayerId, src: CardRef, n: i32, battlers: &[CardRef]) -> (i32, bool, Option<Stopper>) {
        if self.no_sigils() || n <= 0 {
            return (n, false, None);
        }
        // It never is battle damage: nothing below changes it.
        if let Some(&(_, num, den)) = self.lp_rules(lp_rule::BATTLE_TO_EFFECT, p).first() {
            return ((n as i64 * num as i64 / den as i64) as i32, true, None);
        }
        let n = self.multiplied(Stage::Sigils, p, times::BATTLE, Some(src.player), self.doubled(p, n, battlers));
        if n > 0
            && let Some(s) = self.stopper(lp_rule::STOPS_BATTLE, p, |own| own != 0 || self.turn_player != p)
        {
            return (0, false, Some(s));
        }
        (self.multiplied(Stage::Curses, p, times::BATTLE, Some(src.player), n), false, None)
    }

    /// Bedrock: `n` twice as much, once for each copy.
    fn doubled(&self, p: PlayerId, n: i32, battlers: &[CardRef]) -> i32 {
        let by = opponent(p);
        let doubled = self.live_rules(rule::BATTLE_DAMAGE_DOUBLED_WITH).into_iter().filter(|&(at, pred)| at.player == by && battlers.iter().any(|&r| self.script_pred_on(at, pred, r))).count();
        n.saturating_mul(1 << doubled.min(16))
    }

    /// The battle damage `n` as [`Self::changed_battle_damage`] makes it, had
    /// nothing made it less.
    pub(super) fn uncut_battle_damage(&self, p: PlayerId, src: CardRef, n: i32, battlers: &[CardRef]) -> i32 {
        if self.no_sigils() { n } else { self.uncut(p, times::BATTLE, Some(src.player), self.doubled(p, n, battlers)).0 }
    }

    /// The battle's damage that sigils and curses stopped or cut.
    pub(super) fn tell_battle_cuts(&self, out: &BattleOutcome, ev: &mut Vec<Event>) {
        for p in 0..2 {
            let left = out.damage[p].map_or(0, |d| d.1);
            if left >= out.full[p] {
                continue;
            }
            let [sigils, curses] = self.uncut(p, times::BATTLE, None, 0).1;
            let by = out.stopped[p].map(|s| s.0).into_iter().chain(sigils).chain(curses).collect();
            self.tell_cut(p, out.full[p], left, true, by, ev);
        }
    }

    /// A battle's damage is known: the sigils that stopped some are used.
    pub(super) fn use_stoppers(&mut self, stopped: [Option<Stopper>; 2]) {
        for s in stopped.into_iter().flatten() {
            self.use_stopper(s);
        }
    }

    // ------------------------------------------------------ effect damage

    /// `p` takes `n` effect damage. Whose effect: `effect_player`.
    pub(super) fn effect_damage(&mut self, p: PlayerId, n: i32, ev: &mut Vec<Event>) {
        if n <= 0 || self.is_over() {
            return;
        }
        if let Some(by) = self.turned_by(p) {
            // As much LP: not LP gained by an effect, so nothing turns it
            // back and Withered Hope doesn't halve it.
            if !self.no_lp_gain(p) {
                self.tell_turned(p, Some(by), true, false, ev, |d, ev| d.change_lp(p, n, LpCause::Other, ev));
            }
            return;
        }
        self.fixed_effect_damage(p, n, false, ev);
    }

    /// [`Self::effect_damage`] that doesn't become LP. `sigils`: a sigil's
    /// own, whatever effect is resolving.
    pub(super) fn fixed_effect_damage(&mut self, p: PlayerId, n: i32, sigils: bool, ev: &mut Vec<Event>) {
        if n <= 0 || self.is_over() || self.effect_damage_spared(p) {
            return;
        }
        let by_sigil = sigils || self.sigil_resolving();
        let (mut reflected, mut ward) = (0, None);
        let mut n = n;
        if !self.no_sigils() {
            let (full, [mut cut, curses]) = self.uncut(p, times::EFFECT, self.effect_player, n);
            n = self.multiplied(Stage::Sigils, p, times::EFFECT, self.effect_player, n);
            // Life Shield, Retribution Ward: each copy. A Ward's damage is
            // cut by no Ward.
            for (at, less, inflicts) in self.lp_rules(lp_rule::LESS_EFFECT_DAMAGE, p) {
                if inflicts != 0 && self.lasting.sigils.reflecting {
                    continue;
                }
                let off = less.min(n);
                n -= off;
                if off > 0 {
                    cut.push(at);
                }
                if inflicts != 0 {
                    reflected += off;
                    ward = ward.or(Some(at));
                }
            }
            // Fire Extinguisher (a card's only), Doomsday Clock (any).
            if n > 0
                && let Some(s) = self.stopper(lp_rule::STOPS_EFFECT, p, |any| any != 0 || !by_sigil)
            {
                self.use_stopper(s);
                self.clock(s.0).stored += n;
                n = 0;
                cut.insert(0, s.0);
            }
            n = self.multiplied(Stage::Curses, p, times::EFFECT, self.effect_player, n);
            cut.extend(curses);
            self.tell_cut(p, full, n, false, cut, ev);
        }
        if n > 0 {
            self.change_lp(p, -n, LpCause::Burn, ev);
            if !by_sigil {
                self.note_burn_win(p);
            }
            self.happenings.push(Happening::Damage { player: p, direct: false });
            self.effect_damage_taken(p, n);
            self.lp_lost(p, n);
        }
        // Not if the rest of the damage took the last of `p`'s LP.
        if reflected > 0 && self.players[p].lp > 0 {
            let before = (self.effect_player.replace(p), std::mem::replace(&mut self.lasting.sigils.reflecting, true));
            let told = ev.len();
            ev.extend(ward.and_then(|at| self.card_at(at)).map(|card| Event::SigilApplied { player: p, card }));
            let does = ev.len();
            self.fixed_or_turned(opponent(p), reflected, ev);
            if ev.len() == does {
                ev.truncate(told);
            }
            (self.effect_player, self.lasting.sigils.reflecting) = before;
        }
    }

    /// A sigil's own damage, with no effect of it resolving.
    fn fixed_or_turned(&mut self, p: PlayerId, n: i32, ev: &mut Vec<Event>) {
        if self.turned_around(p) {
            self.effect_damage(p, n, ev);
        } else {
            self.fixed_effect_damage(p, n, true, ev);
        }
    }

    /// `p` lost LP to damage or a cost (Heartstrings).
    pub(super) fn lp_lost(&mut self, p: PlayerId, n: i32) {
        self.sigils_hear(event::LP_LOST, p, 0, None, News::amount(n));
    }

    /// What the Doomsday Clock at `at` counts.
    fn clock(&mut self, at: CardRef) -> &mut Clock {
        let uid = self.tracked(at).map(|t| t.uid).unwrap_or_default();
        let clocks = &mut self.lasting.sigils.clocks;
        let i = clocks.iter().position(|(u, _)| *u == uid).unwrap_or_else(|| {
            clocks.push((uid, Clock::default()));
            clocks.len() - 1
        });
        &mut clocks[i].1
    }

    /// `clock_strikes(p, n, more)`: the sigil at `at` deals `p` `n` damage,
    /// `more` for each time it already did, and what it stopped since.
    pub(super) fn clock_strikes(&mut self, at: CardRef, p: PlayerId, n: i32, more: i32, ev: &mut Vec<Event>) {
        // What it stored is spent, even on a strike that is stopped.
        let strikes = self.clock(at).strikes;
        let stored = std::mem::take(&mut self.clock(at).stored);
        let before = (self.players[p].lp, self.lasting.sigils.saves);
        let told = ev.len();
        ev.extend(self.card_at(at).map(|card| Event::ClockStruck { player: at.player, card, strikes, stored }));
        let does = ev.len();
        self.effect_damage(p, n + more * strikes + stored, ev);
        if ev.len() == does {
            ev.truncate(told);
        }
        // Damage that was stopped, or was LP instead, isn't inflicted.
        if self.lost_since(p, before) {
            self.clock(at).strikes += 1;
        }
    }

    /// `p` lost LP since they had `was` (their LP, `sigils.saves`): one
    /// saved at 0 may have more now.
    pub(super) fn lost_since(&self, p: PlayerId, was: (i32, u32)) -> bool {
        self.players[p].lp < was.0 || self.lasting.sigils.saves != was.1
    }

    /// `p`'s LP are 0: the first of their sigils that has them become more
    /// instead (Phoenix Feather) does, and the Duel goes on.
    pub(super) fn saved_at_zero(&mut self, p: PlayerId, ev: &mut Vec<Event>) -> bool {
        if self.players[p].lp > 0 {
            return true;
        }
        let to = std::cell::Cell::new(0);
        let Some(s) = self.stopper(lp_rule::SAVES, p, |n| { to.set(n); true }) else { return false };
        self.use_stopper(s);
        self.lasting.sigils.saves += 1;
        let lp = to.get();
        self.players[p].lp = lp;
        let (card, sigil) = (self.card_at(s.0).unwrap_or_default(), self.sigil_card(s.0).map(|c| c.id.clone()).unwrap_or_default());
        ev.push(Event::SavedAtZero { player: p, card, sigil, lp });
        true
    }

    // --------------------------------------------------------------- gains

    /// `p` gains `n` LP by an effect, `from` its card.
    pub(super) fn gain_lp(&mut self, p: PlayerId, n: i32, from: Option<CardRef>, ev: &mut Vec<Event>) {
        if n <= 0 || self.is_over() || self.no_lp_gain(p) {
            return;
        }
        // Bad Reaction to Simochi, Reversed Remedy: damage instead, that
        // nothing turns back into LP.
        let simochi = self.continuous().into_iter().any(|(q, _, c)| matches!(c, Continuous::GainsBecomeDamage { who } if players_for(who, q).contains(&p)));
        let by = self.turned_by(p);
        if simochi || by.is_some() {
            // (The card's doing, if it would be anyway.)
            self.tell_turned(p, by.filter(|_| !simochi), false, false, ev, |d, ev| d.fixed_effect_damage(p, n, false, ev));
            return;
        }
        let n = self.multiplied(Stage::Sigils, p, times::GAIN, None, n);
        let n = self.multiplied(Stage::Curses, p, times::GAIN, None, n);
        let was = std::mem::replace(&mut self.lasting.sigils.lp_from, from);
        self.change_lp(p, n, LpCause::Other, ev);
        self.lasting.sigils.lp_from = was;
    }

    // --------------------------------------------------------------- costs

    /// `p` can pay `n` LP: always under Reversed Remedy, that makes it LP
    /// they gain.
    pub(super) fn can_pay_lp(&self, p: PlayerId, n: i32) -> bool {
        self.players[p].lp >= n || !self.no_sigils() && self.remedy()
    }

    /// Reversed Remedy: `p` gains the LP they would pay. Whether they did
    /// (so it isn't paid).
    pub(super) fn cost_turned_around(&mut self, p: PlayerId, n: i32, ev: &mut Vec<Event>) -> bool {
        let Some(by) = self.remedy_at() else { return false };
        if !self.no_lp_gain(p) {
            self.tell_turned(p, Some(by), true, true, ev, |d, ev| d.change_lp(p, n, LpCause::Other, ev));
        }
        true
    }

    /// What `p`'s sigils and curses make them pay to activate the card, or
    /// the monster's effect, `id`: each one's on its own. `card`: it is a
    /// Spell or Trap Card's activation.
    fn activation_costs(&self, p: PlayerId, id: CardId, card: bool) -> Vec<i32> {
        if self.players[p].sigils.is_empty() {
            return Vec::new();
        }
        let kind = match self.card(id).map(|c| c.kind) {
            Some(CardKind::Spell) if card => lp_rule::SPELL_COST,
            Some(CardKind::Trap) if card => lp_rule::TRAP_COST,
            Some(CardKind::Monster) => lp_rule::MONSTER_COST,
            _ => return Vec::new(),
        };
        self.lp_rules(kind, p).into_iter().map(|(_, n, _)| n).collect()
    }

    /// `p` has the LP their sigils and curses ask to activate the Spell or
    /// Trap Card `id`.
    pub(super) fn affords_card(&self, p: PlayerId, id: CardId) -> bool {
        self.can_pay_lp(p, self.activation_costs(p, id, true).into_iter().sum())
    }

    /// The LP `p` must pay besides the cost printed on it to activate `eff`
    /// of the card at `source`, before it is on the chain.
    pub(super) fn activation_lp(&self, p: PlayerId, source: CardRef, eff: &EffectDecl) -> i32 {
        if self.players[p].sigils.is_empty() || eff.maintenance || matches!(eff.trigger, Trigger::Procedure | Trigger::Continuous) || self.is_sigil(source) {
            return 0;
        }
        let Some(id) = self.card_at(source) else { return 0 };
        let set = self.field_card(source).is_some_and(|f| !f.position.is_face_up());
        let card = (source.loc == Location::Hand || is_field(source.loc) && set) && !eff.field_effect;
        self.activation_costs(p, id, card).into_iter().sum()
    }

    /// The last link's costs are paid, as it is activated: what its player's
    /// sigils and curses ask, then its own.
    pub(super) fn pay_last_link(&mut self, ev: &mut Vec<Event>) {
        self.pay_activation_costs(ev);
        self.script_pay(self.chain.len() - 1, ev);
        self.lasting.sigils.extra_paid = false;
    }

    fn pay_activation_costs(&mut self, ev: &mut Vec<Event>) {
        let Some((p, id, card)) = self.chain.last().filter(|l| !self.is_sigil(l.source)).map(|l| (l.player, l.card, l.card_activation)) else { return };
        for n in self.activation_costs(p, id, card) {
            self.pay_lp_cost(p, n, None, ev);
        }
        self.lasting.sigils.extra_paid = true;
    }

    /// The LP the link at `li` still costs its player that way.
    pub(super) fn link_activation_lp(&self, li: usize) -> i32 {
        self.chain.get(li).filter(|l| !self.is_sigil(l.source)).map_or(0, |l| self.activation_costs(l.player, l.card, l.card_activation).into_iter().sum())
    }
}
