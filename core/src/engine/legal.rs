//! What the player prompted may do: the legal actions, the effects they
//! can activate now, and those effects' targets.

use super::*;
use crate::script::op::rule;

impl Duel {
    /// Every action the prompted player may take now.
    pub fn legal_actions(&self) -> Vec<Action> {
        let mut out = self.legal_actions_all();
        // Chain Energy: what is played from the hand costs LP.
        let p = self.prompt().player;
        let cost = self.hand_cost();
        if cost > 0 {
            // With what the Jammers ask for the same activation.
            let extra = |a: &Action| match a {
                Action::Activate { source, .. } => self.card_at(*source).and_then(|id| self.usable_effect(*source, id)).map_or(0, |(_, e)| self.activation_lp(p, *source, e)),
                _ => 0,
            };
            out.retain(|a| !self.costs_hand_lp(p, a) || self.can_pay_lp(p, cost + extra(a)));
        }
        // Prohibition: its name's cards can't be used.
        if self.prohibitions() {
            out.retain(|a| !self.uses_prohibited(p, a));
        }
        // Royal Guard.
        out.retain(|a| !matches!(a, Action::Activate { source, .. } if self.name_locked(p, *source)));
        out
    }

    /// Some face-up Prohibition has declared a name.
    pub(super) fn prohibitions(&self) -> bool {
        self.players.iter().any(|pl| pl.spell_traps.iter().flatten().any(|f| f.named.is_some() && f.position.is_face_up()))
    }

    /// No card with `id`'s name can be used (a face-up Prohibition, its
    /// effects not negated, declared it).
    pub(super) fn prohibited_name(&self, id: CardId) -> bool {
        let key = self.name_key(id);
        (0..2).any(|p| {
            (0..SPELL_TRAP_ZONES).any(|z| {
                let r = CardRef::spell_trap(p, z);
                self.field_card(r).is_some_and(|f| f.position.is_face_up() && f.named.is_some_and(|n| self.name_key(n) == key)) && !self.unresolved(r) && !self.negated_at(r)
            })
        })
    }

    /// The card at `r` can't be used: its name is prohibited, and it wasn't
    /// on the field when it was declared.
    pub(super) fn prohibited_at(&self, r: CardRef) -> bool {
        if is_field(r.loc) && self.field_card(r).is_some_and(|f| f.unprohibited) {
            return false;
        }
        self.card_at(r).is_some_and(|id| self.prohibited_name(id))
    }

    /// `a` (by `p`) uses a prohibited card: summons, Sets, activates it, or
    /// has it attack or change position.
    fn uses_prohibited(&self, p: PlayerId, a: &Action) -> bool {
        match a {
            Action::NormalSummon { hand_idx, .. } | Action::SetMonster { hand_idx, .. } | Action::SetSpellTrap { hand_idx } => self.prohibited_at(crate::action::summon_ref(p, *hand_idx)),
            Action::FlipSummon { zone } | Action::ChangePosition { zone } => self.prohibited_at(CardRef::monster(p, *zone)),
            Action::Attack { attacker, .. } => self.prohibited_at(CardRef::monster(p, *attacker)),
            Action::Activate { source, .. } => self.prohibited_at(*source),
            _ => false,
        }
    }

    /// Every card name that can be declared, by one card that has it
    /// (Tokens and sigils aside).
    pub fn declarable_names(&self) -> Vec<CardId> {
        let mut seen = std::collections::HashSet::new();
        let mut out: Vec<CardId> = self
            .db
            .ids()
            .into_iter()
            .filter(|&id| id < crate::SIGIL_ID_BASE)
            .filter(|&id| self.card(id).is_some_and(|c| !c.is_token()))
            .collect();
        // Dark Designator: Monster Cards.
        if self.lasting.declaring_name == Some(true) {
            out.retain(|&id| self.card(id).is_some_and(|c| c.is_monster()));
        }
        out.sort_unstable();
        out.retain(|&id| seen.insert(self.name_key(id)));
        out
    }

    /// `a` (by `p`) plays a card from the hand (Chain Energy's cost).
    pub(super) fn costs_hand_lp(&self, p: PlayerId, a: &Action) -> bool {
        match a {
            Action::NormalSummon { .. } | Action::SetMonster { .. } | Action::SetSpellTrap { .. } => true,
            // A Spell/Trap Card activated from the hand, or a monster's own
            // Special Summon from there (a Toon's).
            Action::Activate { source, .. } if source.loc == Location::Hand && source.player == p => self.card_at(*source).is_some_and(|id| {
                self.card(id).is_some_and(|c| c.kind != CardKind::Monster)
                    || self.usable_effect(*source, id).is_some_and(|(_, e)| e.trigger == Trigger::Procedure)
            }),
            _ => false,
        }
    }

    /// Chain Energy's LP for each card played from the hand (each copy
    /// face-up adds its own).
    pub(super) fn hand_cost(&self) -> i32 {
        self.continuous()
            .into_iter()
            .map(|(_, _, c)| match c {
                Continuous::HandCost { n } => n,
                _ => 0,
            })
            .sum()
    }

    fn legal_actions_all(&self) -> Vec<Action> {
        let _s = crate::prof::span("duel.legal_actions");
        if self.is_over() {
            return Vec::new();
        }
        // Anime Rule #1: a Normal Summon under way.
        if self.lasting.sigils.positioned.is_some() {
            return vec![Action::ChoosePosition { defense: false }, Action::ChoosePosition { defense: true }];
        }
        if let Some(p) = &self.picking
            && p.ritual.is_some()
        {
            let mut out: Vec<Action> = self.pick_allowed(&p.picked).into_iter().map(|card| Action::Pick { card }).collect();
            if self.pick_complete(&p.picked) {
                out.push(Action::Pass);
            }
            return out;
        }
        if let Some(p) = &self.picking {
            let mut out: Vec<Action> = p.options.iter().map(|&card| Action::Pick { card }).collect();
            // "Up to": enough is picked, the player may stop.
            if p.min == 0 && !p.hand_limit {
                out.push(Action::Pass);
            }
            return out;
        }
        if self.choosing_player.is_some() {
            return vec![Action::ChoosePlayer { opponent: false }, Action::ChoosePlayer { opponent: true }];
        }
        // An effect's Normal Summon or Set: the monsters in hand, each way
        // to Tribute for them.
        if let Some((p, _)) = self.choosing_summon {
            let mut out = Vec::new();
            if self.choosing_untributed > 0 {
                self.untributed_summon_actions(p, self.choosing_untributed as usize, &mut out);
            } else {
                self.summon_actions(p, &mut out);
            }
            return out;
        }
        if self.calling_coin.is_some() {
            return vec![Action::CallCoin { heads: true }, Action::CallCoin { heads: false }];
        }
        if let Some((_, _, kind, options, _)) = &self.declaring {
            if *kind == DeclareKind::Name {
                return self.declarable_names().into_iter().map(|card| Action::DeclareName { card }).collect();
            }
            return (0..options.len()).map(|index| Action::Declare { index: index as u8 }).collect();
        }
        if self.asking.is_some() {
            return vec![Action::Answer { yes: true }, Action::Answer { yes: false }];
        }
        if let Some((p, ..)) = self.choosing_position {
            if self.no_defense_summons(p) {
                return vec![Action::ChoosePosition { defense: false }];
            }
            return vec![Action::ChoosePosition { defense: false }, Action::ChoosePosition { defense: true }];
        }
        if let Some(attacker) = self.replaying {
            let mut out = vec![Action::Pass];
            out.extend(self.attack_targets(attacker).into_iter().map(|target| Action::Attack { attacker, target }));
            return out;
        }
        if let Some(c) = self.choosing {
            let Some(eff) = self.card(c.card).and_then(|d| d.effects.get(c.effect)) else { return vec![Action::Pass] };
            let mut out: Vec<Action> = self
                .target_options(eff, c.player, c.source, c.trigger_card)
                .into_iter()
                .map(|targets| Action::Activate { source: c.source, targets })
                .collect();
            // Bait Doll's Trap is activated: no Pass.
            if ((eff.optional || self.may_stay(&c)) && !self.forcing && !self.copying) || out.is_empty() {
                out.push(Action::Pass);
            }
            return out;
        }
        if let Some(w) = self.window {
            let mut out = vec![Action::Pass];
            out.extend(self.responses(w.responder, w.cause));
            return out;
        }
        let tp = self.turn_player;
        let me = &self.players[tp];
        let mut out = Vec::new();
        match self.phase {
            Phase::Draw | Phase::Standby => out.push(Action::NextPhase),
            Phase::Main1 | Phase::Main2 => {
                out.push(Action::NextPhase);
                // Berserk Gorilla: into the Battle Phase.
                if self.phase == Phase::Main1 && self.turn > 1 && !self.must_enter_battle(tp) {
                    out.push(Action::ToEndPhase);
                }
                if !me.normal_summoned_this_turn {
                    self.summon_actions(tp, &mut out);
                } else {
                    // Court Audience: one of the Knights too, a Normal
                    // Summon and not a Set. Legion the Fiend Jester: one
                    // more, a Tribute Summon.
                    let court = |i: usize| self.sigil_rule(rule::ADDITIONAL_NORMAL_SUMMON, crate::action::summon_ref(tp, i));
                    if self.extra_summon_open(tp) || (0..me.hand.len()).any(court) || self.summonable_graves(tp).into_iter().any(|i| court(crate::action::GRAVE_HAND + i)) {
                        let mut more = Vec::new();
                        self.summon_actions(tp, &mut more);
                        more.retain(|a| matches!(a, Action::NormalSummon { hand_idx, tributes } if court(*hand_idx) || self.extra_summon_fits(tp, *hand_idx, tributes)));
                        out.extend(more);
                    }
                }
                for (zone, m) in me.monsters.iter().enumerate() {
                    let Some(m) = m else { continue };
                    let r = CardRef::monster(tp, zone);
                    if m.placed_turn >= self.turn && !self.sigil_rule(rule::CHANGES_POSITION_AT_ONCE, r) || m.position_changed_this_turn || self.locked(r).is_some() || self.position_kept(r) {
                        continue;
                    }
                    if m.position == Position::FaceDownDefense {
                        // Dark Magic Curtain, Jam Breeding Machine.
                        // Gravekeeper's Chief: not a second one.
                        // Rivalry of Warlords: nor one of another Type.
                        let races = self.races_in(tp, Location::Monster, m.card);
                        let second = self.cannot_be_face_up(tp, m.card, &races, &[r]);
                        if !self.normal_locked(tp) && !self.summon_banned(tp, m.card) && !second && self.archfiend_there(tp, m.card) {
                            out.push(Action::FlipSummon { zone });
                        }
                    } else if !m.attacked_this_turn {
                        out.push(Action::ChangePosition { zone });
                    }
                }
                for (hand_idx, &id) in me.hand.iter().enumerate() {
                    let Some(card) = self.card(id) else { continue };
                    if card.is_monster() {
                        continue;
                    }
                    if self.room_for_spell_trap(tp, card.subtypes.contains(&Subtype::Field)) && !self.spell_trap_sets_locked(tp) {
                        // The "Spirit Message" cards: only Destiny Board
                        // places them.
                        if !self.special_only(id) {
                            out.push(Action::SetSpellTrap { hand_idx });
                        }
                    }
                }
            }
            // Last Turn's Battle Phase: its two monsters only.
            Phase::Battle if self.in_last_turn_battle() => {
                out.push(Action::NextPhase);
                out.extend(self.last_turn_attacks());
            }
            Phase::Battle => {
                // A monster that must attack and can (Amazoness Archers,
                // Berserk Gorilla): the Battle Phase goes on.
                if !self.forced_attack_pending() && !self.attack_owed() {
                    out.push(Action::NextPhase);
                }
                for zone in 0..MONSTER_ZONES {
                    if self.may_attack(CardRef::monster(tp, zone)) {
                        let targets = self.attack_targets(zone);
                        // Patrician of Darkness picks the target: one
                        // attack to declare.
                        let take = if self.attack_target_chooser(CardRef::monster(tp, zone)).is_some() { 1 } else { targets.len() };
                        out.extend(targets.into_iter().take(take).map(|target| Action::Attack { attacker: zone, target }));
                    }
                }
            }
            Phase::End => out.push(Action::EndTurn),
        }
        out.extend(self.activations(tp, None));
        out
    }

    /// `p`'s Normal Summons and Sets of the monsters in their hand, with
    /// each way to Tribute for them.
    pub(super) fn summon_actions(&self, p: PlayerId, out: &mut Vec<Action>) {
        if self.normal_summons_banned(p) {
            return;
        }
        let from = out.len();
        self.summon_actions_of(p, out);
        // Shield Breaker: no monster of theirs is Set.
        if self.no_monster_sets(p) {
            let mut k = 0;
            out.retain(|a| {
                k += 1;
                k <= from || !matches!(a, Action::SetMonster { .. })
            });
        }
        // The Egyptian Gods: never Set.
        let hand = &self.players[p].hand;
        let mut k = from;
        while k < out.len() {
            if let Action::SetMonster { hand_idx, .. } = out[k]
                && hand.get(hand_idx).is_some_and(|&id| self.summon_rule(id, crate::script::op::summon_rule::NO_SET).is_some())
            {
                out.remove(k);
            } else {
                k += 1;
            }
        }
    }

    fn summon_actions_of(&self, p: PlayerId, out: &mut Vec<Action>) {
        for hand_idx in 0..self.players[p].hand.len() {
            let from = out.len();
            self.plain_summons(p, hand_idx, out);
            // Fewer Tributes, or Spell Counters for them.
            let more = self.spirit_summons(p, hand_idx, &out[from..]);
            out.extend(more.into_iter().map(|(a, _)| a));
            // Caged Fury: it breathed from the hand.
            if self.caged(CardRef::hand(p, hand_idx)) {
                let mut k = 0;
                out.retain(|a| {
                    k += 1;
                    k <= from || !matches!(a, Action::NormalSummon { .. })
                });
            }
        }
        // Skull Servant: those in the GY too.
        self.grave_summons(p, out, |d, hand_idx, out| {
            d.plain_summons(p, hand_idx, out);
            let more = d.spirit_summons(p, hand_idx, out);
            out.extend(more.into_iter().map(|(a, _)| a));
        });
    }

    /// The Normal Summons and Sets of the monster in `p`'s hand at `only`,
    /// but for those [`Self::spirit_summons`] adds.
    pub(super) fn plain_summons(&self, p: PlayerId, only: usize, out: &mut Vec<Action>) {
        let before = out.len();
        self.plain_summons_and_sets(p, only, out);
        // Family Plot is for a Tribute Summon only.
        let mut k = 0;
        out.retain(|a| {
            k += 1;
            k <= before || !matches!(a, Action::SetMonster { tributes, .. } if tributes.iter().any(|&z| z >= crate::action::GRAVE_TRIBUTE))
        });
    }

    fn plain_summons_and_sets(&self, p: PlayerId, only: usize, out: &mut Vec<Action>) {
        for (hand_idx, &id) in self.players[p].hand.iter().enumerate().skip(only).take(1) {
            let Some(card) = self.card(id) else { continue };
            if !card.can_normal_summon() || self.special_only(id) {
                continue;
            }
            // Fusion Fever: none whose Level needs a Tribute, even one that
            // can be Summoned without.
            if self.no_tribute_summons(p) && self.tributes_for(CardRef::hand(p, hand_idx)) > 0 {
                continue;
            }
            // Cave Dragon: not Normal Summoned while its player controls a
            // monster; a Set still is.
            let summon_ok = self.summon_rule(id, crate::script::op::summon_rule::NO_NORMAL_SUMMON_WITH_MONSTER).is_none()
                || self.players[p].monsters.iter().all(|m| m.is_none());
            // Terrorking Archfiend: with an "Archfiend" monster only.
            let summon_ok = summon_ok && self.archfiend_there(p, id);
            // Mystic Swordsman LV4: Normal Set only.
            let summon_ok = summon_ok && self.summon_rule(id, crate::script::op::summon_rule::SET_ONLY).is_none();
            // Victory Dragon: 3 Dragons, Set or Summoned.
            if let Some(n) = self.summon_rule(id, crate::script::op::summon_rule::MUST_TRIBUTE) {
                let any = n & 0xFF == crate::script::op::summon_rule::ANY_MONSTER;
                let needed = self.tributes_for(CardRef::hand(p, hand_idx));
                let dragons = if any { Vec::new() } else { self.grave_summon_tributes(p, n & 0xFF) };
                for tributes in self.tribute_options(p, CardRef::hand(p, hand_idx), needed) {
                    let gone: Vec<CardRef> = tributes.iter().map(|&z| crate::action::tribute_ref(p, z)).collect();
                    if !any && !gone.iter().all(|r| dragons.contains(r)) {
                        continue;
                    }
                    if !self.normal_locked(p) && !self.summon_banned(p, id) && summon_ok && !self.cannot_place(p, id, true, &gone) {
                        out.push(Action::NormalSummon { hand_idx, tributes: tributes.clone() });
                    }
                    if !self.cannot_place(p, id, self.no_sets(), &gone) {
                        out.push(Action::SetMonster { hand_idx, tributes });
                    }
                }
                continue;
            }
            // Swift Gaia the Fierce Knight: the only card in the hand, a
            // Normal Summon (not a Set) without Tributing too; Mist
            // Archfiend: always. Jack's Knight with Court Audience.
            let needed = self.tributes_for(CardRef::hand(p, hand_idx));
            if needed > 0
                && (card.continuous().any(|c| (*c == Continuous::NoTributeAlone && self.players[p].hand.len() == 1) || *c == Continuous::NoTributeSummon)
                    || self.sigil_rule(rule::NO_TRIBUTES_FOR, CardRef::hand(p, hand_idx)))
                && summon_ok
                && self.players[p].free_monster_zone().is_some()
                && !self.normal_locked(p)
                && !self.summon_banned(p, id)
                && !self.cannot_place(p, id, true, &[])
            {
                out.push(Action::NormalSummon { hand_idx, tributes: Vec::new() });
            }
            // Fusilier Dragon, Behemoth the King of All Animals: with fewer
            // Tributes, Summoned or Set.
            if let Some(n) = card.continuous().find_map(|c| match c {
                Continuous::FewerTributes { n, .. } if (*n as usize) < needed => Some(*n as usize),
                _ => None,
            }) {
                let n = self.with_more_tributes(p, n);
                for tributes in self.tribute_options(p, CardRef::hand(p, hand_idx), n) {
                    let gone: Vec<CardRef> = tributes.iter().map(|&z| crate::action::tribute_ref(p, z)).collect();
                    if !self.normal_locked(p) && !self.summon_banned(p, id) && summon_ok && !self.cannot_place(p, id, true, &gone) {
                        out.push(Action::NormalSummon { hand_idx, tributes: tributes.clone() });
                    }
                    if !self.cannot_place(p, id, self.no_sets(), &gone) {
                        out.push(Action::SetMonster { hand_idx, tributes });
                    }
                }
            }
            for tributes in self.tribute_options(p, CardRef::hand(p, hand_idx), needed) {
                // Dark Magic Curtain, Jam Breeding Machine: no Summons,
                // but a Normal Set.
                let gone: Vec<CardRef> = tributes.iter().map(|&z| crate::action::tribute_ref(p, z)).collect();
                if !self.normal_locked(p) && !self.summon_banned(p, id) && summon_ok && !self.cannot_place(p, id, true, &gone) {
                    out.push(Action::NormalSummon { hand_idx, tributes: tributes.clone() });
                }
                if !self.cannot_place(p, id, self.no_sets(), &gone) {
                    out.push(Action::SetMonster { hand_idx, tributes });
                }
            }
            // Kaiser Sea Horse as 2 of its Tributes.
            for tributes in self.double_tributes(p, hand_idx, needed) {
                let gone: Vec<CardRef> = tributes.iter().map(|&z| crate::action::tribute_ref(p, z)).collect();
                if !self.normal_locked(p) && !self.summon_banned(p, id) && summon_ok && !self.cannot_place(p, id, true, &gone) {
                    out.push(Action::NormalSummon { hand_idx, tributes: tributes.clone() });
                }
                if !self.cannot_place(p, id, self.no_sets(), &gone) {
                    out.push(Action::SetMonster { hand_idx, tributes });
                }
            }
            // Gilford the Lightning: with 3 Tributes, a Summon only.
            if let Some(n) = self.extra_tributes(p, id)
                && summon_ok
                && !self.normal_locked(p)
                && !self.summon_banned(p, id)
            {
                let n = self.with_more_tributes(p, n);
                out.extend(self.tribute_options(p, CardRef::hand(p, hand_idx), n).into_iter().map(|tributes| Action::NormalSummon { hand_idx, tributes }));
            }
        }
    }

    /// The ways to Tribute fewer than `n` monsters for the monster in `p`'s
    /// hand at `hand_idx`, one or more of them counting as 2
    /// (`double_tribute`: Kaiser Sea Horse; a sigil's, Baby Dragon). Every one
    /// of them is needed.
    fn double_tributes(&self, p: PlayerId, hand_idx: usize, n: usize) -> Vec<Vec<usize>> {
        if n < 2 || self.no_tributing(p) {
            return Vec::new();
        }
        let hand = CardRef::hand(p, hand_idx);
        let worth = |z: usize| {
            let r = crate::action::tribute_ref(p, z);
            let double = self.card_at(r).and_then(|id| self.card(id)).is_some_and(|c| {
                c.continuous().any(|c| matches!(c, Continuous::Rule { kind: rule::DOUBLE_TRIBUTE, pred } if self.script_pred_on(r, *pred, hand)))
            });
            if double && !self.negated_at(r) || self.sigil_doubles_tribute(r, hand) { 2 } else { 1 }
        };
        if !(0..MONSTER_ZONES * 2).any(|z| self.card_at(crate::action::tribute_ref(p, z)).is_some() && worth(z) == 2) {
            return Vec::new();
        }
        (1..n)
            .flat_map(|k| self.tribute_options(p, hand, k))
            .filter(|c| {
                let total: usize = c.iter().map(|&z| worth(z)).sum();
                total >= n && c.iter().all(|&z| total - worth(z) < n)
            })
            .collect()
    }

    /// `can_tribute(3, monster)` (Gilford the Lightning, Moisture Creature):
    /// how many monsters `p` may Tribute for `id` now instead of the usual,
    /// while the opponent controls the cards it is for.
    fn extra_tributes(&self, p: PlayerId, id: CardId) -> Option<usize> {
        use crate::script::op::summon_rule as rule;
        let n = self.summon_rule(id, rule::EXTRA_TRIBUTES)?;
        let them = &self.players[opponent(p)];
        let any = if n >> 8 == rule::EXTRA_FOR_MONSTERS {
            them.monsters.iter().any(Option::is_some)
        } else {
            them.spell_traps.iter().any(Option::is_some) || them.field_zone.is_some()
        };
        any.then_some((n & 0xFF) as usize)
    }

    /// The card that lets `p` activate a Trap Card the turn it was Set
    /// (`trap_same_turn()`: Temple of the Kings), not used yet this turn, as
    /// its name's key. Not while its own activation is still on the chain.
    pub(super) fn same_turn_trap(&self, p: PlayerId) -> Option<String> {
        self.continuous().into_iter().filter(|(q, _, c)| *q == p && *c == Continuous::TrapSameTurn).find_map(|(_, at, _)| {
            if self.chain.iter().any(|l| l.source == at && l.card_activation) {
                return None;
            }
            let key = self.name_key(self.card_at(at)?);
            (!self.used_this_turn.iter().any(|(q, k, e)| *q == p && *k == key && *e == SAME_TURN_TRAP)).then_some(key)
        })
    }

    /// Whether `p` has a monster in hand to Normal Summon or Set for an
    /// effect (the turn's Normal Summon not counted), more than the effects
    /// of theirs already on the chain will use (Ultimate Offering's cost
    /// check, as ygopro's flag effect counts them).
    pub(super) fn can_summon_by_effect(&self, p: PlayerId) -> bool {
        let mut acts = Vec::new();
        self.summon_actions(p, &mut acts);
        acts.retain(|a| !self.uses_prohibited(p, a));
        let mut cards: Vec<usize> = acts
            .iter()
            .filter_map(|a| match a {
                Action::NormalSummon { hand_idx, .. } | Action::SetMonster { hand_idx, .. } => Some(*hand_idx),
                _ => None,
            })
            .collect();
        cards.sort_unstable();
        cards.dedup();
        let pending = self.chain.iter().filter(|l| l.player == p && self.link_effect(l).is_some_and(|e| e.summons)).count();
        cards.len() > pending
    }

    /// `p` may Normal or Flip Summon `id` as far as the "Archfiend" monster
    /// it needs goes (`no_summon_without_archfiend`: Terrorking Archfiend).
    pub(super) fn archfiend_there(&self, p: PlayerId, id: CardId) -> bool {
        self.summon_rule(id, crate::script::op::summon_rule::NEEDS_ARCHFIEND).is_none()
            || (0..MONSTER_ZONES).map(|z| CardRef::monster(p, z)).any(|r| self.field_card(r).is_some_and(|m| m.position.is_face_up()) && self.in_archetype(r, "Archfiend"))
    }

    /// Whether `id` can only be Special Summoned (`summon_condition:
    /// special_only(by = ...)`: Harpie Lady Sisters).
    pub(super) fn special_only(&self, id: CardId) -> bool {
        self.db.script(id).is_some_and(|s| !s.special_only.is_empty())
    }

    /// `id`'s `summon_condition:` of `op::summon_rule` kind `kind`: its
    /// number (a Type's index).
    pub(super) fn summon_rule(&self, id: CardId, kind: u16) -> Option<u32> {
        self.db.script(id)?.summon_rules.iter().find(|&&(k, _)| k == kind).map(|&(_, n)| n)
    }

    /// Whether the card at `r` may be Special Summoned from where it is
    /// by `p`, as its summon conditions go: Dark Ruler Ha Des never from
    /// the GY; Tyrant Dragon from the GY only with a monster of the Type
    /// for `p` to Tribute (rule `summon-conditions`).
    pub(super) fn summon_conditions_allow(&self, p: PlayerId, r: CardRef) -> bool {
        let Some(id) = self.card_at(r) else { return false };
        // A Spirit: never. Dark Paladin: only by a Fusion Summon. A Guardian:
        // only while its summoner controls its card. Archlord Zerato: only by
        // its own procedure.
        if self.summon_rule(id, crate::script::op::summon_rule::NO_SPECIAL_SUMMON).is_some()
            || self.summon_rule(id, crate::script::op::summon_rule::FUSION_SUMMON_ONLY).is_some()
            || self.summon_rule(id, crate::script::op::summon_rule::OWN_PROCEDURE_ONLY).is_some()
            || self.needs_face_up_card(p, id)
        {
            return false;
        }
        if r.loc != Location::Grave {
            return true;
        }
        if self.summon_rule(id, crate::script::op::summon_rule::NOT_FROM_GRAVEYARD).is_some() {
            return false;
        }
        match self.summon_rule(id, crate::script::op::summon_rule::TRIBUTE_FROM_GRAVEYARD) {
            Some(race) => !self.grave_summon_tributes(p, race).is_empty(),
            None => true,
        }
    }

    /// The monsters `p` controls that are of Type `race` (`effects::RACES`
    /// index), face-down ones by their own Type, and can be Tributed:
    /// Tyrant Dragon's Tribute to come from the GY.
    pub(super) fn grave_summon_tributes(&self, p: PlayerId, race: u32) -> Vec<CardRef> {
        if self.no_tributes() {
            return Vec::new();
        }
        let want = crate::effects::RACES.get(race as usize).copied().unwrap_or_default();
        (0..MONSTER_ZONES)
            .map(|z| CardRef::monster(p, z))
            .filter(|&r| {
                let races = self.races_of(r);
                self.field_card(r).is_some() && self.can_be_tributed_for_summon(r) && races.iter().any(|x| x.eq_ignore_ascii_case(want))
            })
            .collect()
    }

    /// Every way for `p` to Tribute `n` monsters for a Tribute Summon
    /// (zones, as `action::tribute_ref` reads them), leaving a zone to
    /// summon to. The opponent's monsters `p` may Tribute as their own
    /// (Soul Exchange) count, and as many of them as `n` takes must be
    /// Tributed; a monster that can't be Tributed for a Tribute Summon
    /// (Multiply's Kuriboh Tokens) doesn't. None under Mask of Restrict.
    pub(super) fn tribute_options(&self, p: PlayerId, hand: CardRef, n: usize) -> Vec<Vec<usize>> {
        let me = &self.players[p];
        let free = me.free_monster_zone().is_some();
        if n == 0 {
            return if free { vec![vec![]] } else { vec![] };
        }
        if self.no_tributes() || self.no_tributing(p) {
            return vec![];
        }
        let mut can: Vec<usize> = (0..MONSTER_ZONES)
            .filter(|&z| me.monsters[z].as_ref().is_some_and(|m| !self.untributable.contains(&m.uid) && !self.untributable_turn.iter().any(|&(u, t)| u == m.uid && t == self.turn)) && self.can_be_tributed_for_summon(CardRef::monster(p, z)))
            .collect();
        let extras: Vec<usize> = self.tributable_extras(p).into_iter().map(|r| r.idx + MONSTER_ZONES).collect();
        let must = n.min(extras.len());
        can.extend(&extras);
        // Illusionary Tribute: Spells and Traps too.
        if self.sigil_rule(rule::SPELL_TRAP_TRIBUTES, hand) {
            let of = |k: &usize| self.card_at(crate::action::tribute_ref(p, *k)).is_some();
            can.extend((0..=SPELL_TRAP_ZONES).map(|k| crate::action::SPELL_TRAP_TRIBUTE + k).filter(of));
        }
        // Family Plot: monsters in the GY.
        can.extend(self.grave_tributes(p, hand));
        let from_grave = |z: usize| z >= crate::action::GRAVE_TRIBUTE;
        combinations(&can, n)
            .into_iter()
            .filter(|c| c.iter().filter(|&&z| z >= MONSTER_ZONES && !from_grave(z)).count() >= must && (free || c.iter().any(|&z| z < MONSTER_ZONES)))
            .collect()
    }

    /// The opponent's monsters `p` may Tribute as their own this turn
    /// (Soul Exchange), face-up or not, while they are still on the field
    /// the opponent's. None under Mask of Restrict.
    pub(super) fn tributable_extras(&self, p: PlayerId) -> Vec<CardRef> {
        if self.no_tributes() {
            return Vec::new();
        }
        let mut out: Vec<CardRef> = self
            .tribute_as_own
            .iter()
            .filter(|&&(q, _, turn)| q == p && turn == self.turn)
            .filter_map(|&(_, is, _)| self.find(is))
            .filter(|r| r.loc == Location::Monster && r.player != p)
            .collect();
        out.sort_by_key(|r| r.idx);
        out.dedup();
        out
    }

    /// A face-up card says so (`no_tributes()`: Mask of Restrict): no one
    /// can Tribute.
    pub(super) fn no_tributes(&self) -> bool {
        self.continuous().iter().any(|(_, _, c)| *c == Continuous::NoTributes)
    }

    /// `p` can't Summon `card` now: a face-up card of theirs allows only
    /// another card (Jam Breeding Machine's `no_summons_except`).
    pub(super) fn summon_banned(&self, p: PlayerId, card: CardId) -> bool {
        self.summon_barred(p, card) || self.only_rides(p, card)
    }

    /// [`Self::summon_banned`], but for monsters that ride a Dragon instead
    /// of being Ritual or Fusion Summoned (see [`Self::takes`]).
    pub(super) fn summon_barred(&self, p: PlayerId, card: CardId) -> bool {
        self.needs_face_up_card(p, card) || self.continuous().iter().any(|(q, _, c)| *q == p && matches!(c, Continuous::SummonsOnly { card: only } if *only != card))
    }

    /// A Guardian (`control_face_up(...)`): `p` doesn't control a face-up
    /// card of the name it needs to be Summoned (rule `guardian-summons`).
    pub(super) fn needs_face_up_card(&self, p: PlayerId, card: CardId) -> bool {
        let Some(need) = self.summon_rule(card, crate::script::op::summon_rule::CONTROL_FACE_UP) else { return false };
        let key = self.name_key(need);
        let pl = &self.players[p];
        let up = pl.monsters.iter().chain(pl.spell_traps.iter()).chain(std::iter::once(&pl.field_zone)).flatten().filter(|f| f.position.is_face_up());
        !up.into_iter().any(|f| self.name_key(f.card) == key)
    }

    /// The one card a face-up card of `p`'s lets them summon (Jam Breeding
    /// Machine's Slime Token).
    pub(super) fn summons_only(&self, p: PlayerId) -> Option<CardId> {
        self.continuous().into_iter().find_map(|(q, _, c)| match c {
            Continuous::SummonsOnly { card } if q == p => Some(card),
            _ => None,
        })
    }

    /// `p` can't conduct a Battle Phase this turn (Soul Exchange's oath).
    pub(super) fn battle_phase_banned(&self, p: PlayerId) -> bool {
        self.no_battle_phase.iter().any(|&(q, turn, _)| q == p && turn == self.turn)
            // D.D. Borderline.
            || self.live_rules(rule::NO_BATTLE_PHASES).iter().any(|&(at, pred)| self.script_pred_on(at, pred, at))
    }

    /// The effect of the card `id` at `source` its controller could use
    /// now (whatever its targets), with its index: a Spell's activation, a
    /// Set Trap's, a monster's ignition or quick effect.
    pub(super) fn usable_effect(&self, source: CardRef, id: CardId) -> Option<(usize, &EffectDecl)> {
        self.usable_effect_in(source, id, self.window.map(|w| w.cause))
    }

    /// [`Duel::usable_effect`] in a window opened for `cause` (`None`: the
    /// player acts freely): the first of the card's effects that fits it
    /// (Solemn Judgment's answers a summon, or else an activation). In a
    /// window, of several that answer it, the first whose conditions hold
    /// (Arcana Knight Joker: the one for a Spell when a Spell is
    /// activated).
    pub(super) fn usable_effect_in(&self, source: CardRef, id: CardId, cause: Option<WindowCause>) -> Option<(usize, &EffectDecl)> {
        let mut fitting = self.usable_effects_in(source, id, cause);
        let first = fitting.next()?;
        if cause.is_none() {
            return Some(first);
        }
        let holds = |e: &EffectDecl| self.fits(e, source.player, source, cause).is_some_and(|ans| self.script_conditions_hold(e, source.player, Some(source), ans));
        if holds(first.1) {
            return Some(first);
        }
        Some(fitting.find(|(_, e)| holds(e)).unwrap_or(first))
    }

    /// The effects a Union Monster that is an Equip Card offers now, each
    /// with a way to use it: its player says which when there are more
    /// (Kiryu, Second Goblin).
    pub(super) fn union_effects(&self, source: CardRef, id: CardId) -> Vec<usize> {
        self.usable_effects_in(source, id, None).map(|(i, _)| i).collect()
    }

    /// Every effect of the card that fits, in its order.
    fn usable_effects_in(&self, source: CardRef, id: CardId, cause: Option<WindowCause>) -> Box<dyn Iterator<Item = (usize, &EffectDecl)> + '_> {
        let none = || -> Box<dyn Iterator<Item = (usize, &EffectDecl)>> { Box::new(std::iter::empty()) };
        let Some(card) = self.card(id) else { return none() };
        // A Trap Card that is a Normal Monster has no effects (Tiki
        // Peace's).
        if self.trap_monster_at(source).is_some_and(|t| !t.effect) {
            return none();
        }
        // Only a Counter Trap answers a Counter Trap (Spell Speed 3).
        if cause.is_some() && self.chain.last().is_some_and(|l| self.is_counter_trap(l.card)) && !self.is_counter_trap(id) {
            return none();
        }
        // Fusion Gate: the turn player's, whoever controls it.
        let either = is_field(source.loc) && card.effects.iter().any(|e| e.either_player && e.during.is_none());
        // Royal Oppression: the player asking.
        let both = is_field(source.loc) && card.effects.iter().any(|e| e.both_players);
        let p = if both { self.asking_for.get().unwrap_or_else(|| self.acting_player()) } else if either { self.turn_player } else { source.player };
        let open = self.window.is_none() && self.chain.is_empty() && self.picking.is_none();
        let own_main = open && p == self.turn_player && matches!(self.phase, Phase::Main1 | Phase::Main2);
        let face_down = self.field_card(source).is_some_and(|f| !f.position.is_face_up());
        let set_before = self.field_card(source).is_some_and(|f| {
            f.placed_turn < self.turn || card.kind == CardKind::Trap && source.loc == Location::SpellTrap && !f.position.is_face_up() && self.same_turn_trap(source.player).is_some()
        });
        // A Gemini monster that is a Normal Monster: its Gemini Summon
        // only, a summon and not an effect (Gigaplant).
        if self.gemini_normal(source) {
            return Box::new(card.effects.iter().enumerate().filter(move |(_, e)| e.trigger == Trigger::Procedure && e.field_effect && self.usable_now(card.kind, source.loc, e, own_main, face_down, set_before, p)));
        }
        // Its effects are negated (Jinzo's Traps), or it can't be
        // activated (Jinzo).
        if self.activation_negated_at(source) || self.activation_banned(source) {
            return none();
        }
        // A Spell/Trap as a monster (Magical Hats), face-down too.
        if self.field_card(source).is_some_and(|f| f.hat) {
            return none();
        }
        // Cold Wave: no Spell/Trap Card is activated (their effects on the
        // field still are).
        let spell_trap = matches!(card.kind, CardKind::Spell | CardKind::Trap);
        // A Union Monster that is an Equip Card by its own effect has its
        // `from: union;` effects, and only those.
        let as_equip = !spell_trap && source.loc == Location::SpellTrap;
        let as_union = as_equip && self.field_card(source).is_some_and(|f| f.union == crate::state::UNION_OWN);
        Box::new(card.effects.iter().enumerate().filter(move |(i, e)| {
            if if as_equip { !as_union || !e.from_union } else { e.from_union } {
                return false;
            }
            // Gemini Summoned already: no Gemini Summon (Gigaplant).
            if e.trigger == Trigger::Procedure && e.field_effect && card.kind == CardKind::Monster {
                return false;
            }
            if self.use_locked(p, source, card.id, e) {
                return false;
            }
            if e.once_as_union && self.field_card(source).is_some_and(|f| f.union_used == Some(self.turn)) {
                return false;
            }
            // Used already while face-up (`limit: once_while_face_up`).
            if e.once_while_face_up && self.field_card(source).is_some_and(|f| f.used_once.contains(&(*i as u16))) {
                return false;
            }
            // On the chain already from this copy (`limit: once_per_chain`).
            if e.once_per_chain && self.chain.iter().any(|l| l.source == source && crate::ridden::same(l.card, card.id) && l.effect == *i) {
                return false;
            }
            // Used this turn by this copy (`limit: once_per_turn`).
            if e.once_per_turn && self.field_card(source).is_some_and(|f| f.used_turn.contains(&(*i as u16, self.turn))) {
                return false;
            }
            // A Quick Effect only in its step (Sanga's damage calculation).
            if e.trigger == Trigger::Quick && e.during.is_some_and(|d| !self.during_holds(d, p)) {
                return false;
            }
            if spell_trap
                && e.trigger != Trigger::Ignition
                && !e.field_effect
                && (self.spell_traps_locked(p) || self.activation_banned_for(p, source, card.kind == CardKind::Spell) || card.kind == CardKind::Trap && self.traps_locked(p, cause))
            {
                return false;
            }
            // Anti-Spell Fragrance: a Spell Card is activated only Set, and
            // only once a turn of its controller's has begun since it was
            // Set (a Quick-Play Set in your turn waits for your next one,
            // then can be used in either player's turn).
            let own_turn_since = |placed: u32| {
                let last_own = if p == self.turn_player { self.turn } else { self.turn.saturating_sub(1) };
                placed < last_own
            };
            if card.kind == CardKind::Spell
                && matches!(e.trigger, Trigger::Activate | Trigger::Quick)
                && !(source.loc != Location::Hand && face_down && self.field_card(source).is_some_and(|f| own_turn_since(f.placed_turn)))
                && self.spells_set_first()
            {
                return false;
            }
            // Spell Sanctuary: the same, for its player's cards.
            let of_card = card.kind == CardKind::Spell && !e.field_effect && e.trigger != Trigger::Ignition;
            if of_card
                && !(source.loc != Location::Hand && face_down && self.field_card(source).is_some_and(|f| f.placed_turn < self.turn))
                && self.has_players_rule(p, crate::script::op::players_rule::SPELLS_SET_FIRST)
            {
                return false;
            }
            let quick = of_card
                && matches!(e.trigger, Trigger::Activate | Trigger::Quick | Trigger::Happened | Trigger::OpponentActivates | Trigger::CardActivated | Trigger::OpponentAttack)
                && !(e.trigger == Trigger::Activate && e.during.is_some())
                && self.quick_spell(p, source);
            (quick || self.usable_now(card.kind, source.loc, e, own_main, face_down, set_before, p))
                && self.fits(e, p, source, cause).is_some()
                && (!as_union || !self.target_options(e, p, source, None).is_empty())
        }))
    }

    /// `p` can't Normal, Flip or Special Summon this turn, but for a
    /// Special Summon by the card `by` (Dark Magic Curtain's lock).
    pub(super) fn summon_locked(&self, p: PlayerId, by: CardId) -> bool {
        self.summon_locks.iter().any(|&(q, turn, card)| q == p && turn == self.turn && card != by)
            // The Last Warrior from Another Planet: no Summons, Sets still.
            || self.continuous().iter().any(|(_, _, c)| *c == Continuous::NoSummons)
    }

    /// `p` can't Normal Summon or Flip Summon now (Normal Sets still can):
    /// no Summons at all, or Tour of Doom's lock for this turn.
    pub(super) fn normal_locked(&self, p: PlayerId) -> bool {
        self.summon_locked(p, 0) || self.lasting.no_normal_flip.contains(&(p, self.turn))
    }

    /// Mausoleum of the Emperor's summons for `p`: each monster in their
    /// hand that needs exactly `n` Tributes, Normal Summoned (not Set)
    /// without them, while their Normal Summon/Set is unused. A monster
    /// that must be Tributed for a certain way (the Wicked Gods, Victory
    /// Dragon) can't (rule `mausoleum-of-the-emperor`).
    pub(super) fn untributed_summon_actions(&self, p: PlayerId, n: usize, out: &mut Vec<Action>) {
        if self.players[p].normal_summoned_this_turn || self.normal_summons_banned(p) || self.no_tribute_summons(p) || self.players[p].free_monster_zone().is_none() {
            return;
        }
        self.untributed_from_hand(p, n, 0, out);
        self.grave_summons(p, out, |d, hand_idx, out| d.untributed_from_hand(p, n, hand_idx, out));
    }

    /// [`Self::untributed_summon_actions`], from the card at `from` in the
    /// hand on.
    fn untributed_from_hand(&self, p: PlayerId, n: usize, from: usize, out: &mut Vec<Action>) {
        for (hand_idx, &id) in self.players[p].hand.iter().enumerate().skip(from) {
            let Some(card) = self.card(id) else { continue };
            if !card.is_monster() || !card.can_normal_summon() || self.special_only(id) {
                continue;
            }
            if self.summon_rule(id, crate::script::op::summon_rule::MUST_TRIBUTE).is_some() || self.usual_tributes(CardRef::hand(p, hand_idx)) != n {
                continue;
            }
            let summon_ok = (self.summon_rule(id, crate::script::op::summon_rule::NO_NORMAL_SUMMON_WITH_MONSTER).is_none() || self.players[p].monsters.iter().all(|m| m.is_none()))
                && self.archfiend_there(p, id)
                && self.summon_rule(id, crate::script::op::summon_rule::SET_ONLY).is_none();
            if summon_ok && !self.normal_locked(p) && !self.summon_banned(p, id) && !self.cannot_place(p, id, true, &[]) {
                out.push(Action::NormalSummon { hand_idx, tributes: Vec::new() });
            }
        }
    }

    /// `p` still has the Tribute Summon a face-up `extra_tribute_summon`
    /// of theirs gives (Legion the Fiend Jester), once a turn.
    pub(super) fn extra_summon_open(&self, p: PlayerId) -> bool {
        !self.lasting.extra_summoned.contains(&(p, self.turn)) && self.live_rules(crate::script::op::rule::EXTRA_TRIBUTE_SUMMON).iter().any(|&(at, _)| at.player == p)
    }

    /// The Normal Summon of `p`'s `hand_idx` with `tributes` is one their
    /// `extra_tribute_summon` allows: a Tribute Summon of a monster its
    /// filter holds for.
    pub(super) fn extra_summon_fits(&self, p: PlayerId, hand_idx: usize, tributes: &[usize]) -> bool {
        !tributes.is_empty()
            && self.extra_summon_open(p)
            && self.live_rules(crate::script::op::rule::EXTRA_TRIBUTE_SUMMON).iter().any(|&(at, pred)| at.player == p && self.script_pred_on(at, pred, crate::action::summon_ref(p, hand_idx)))
    }

    /// The effect borrows a Normal Trap's from the GY (Trap of Darkness).
    pub(super) fn borrows(&self, eff: &EffectDecl) -> bool {
        eff.continuous.contains(&Continuous::BorrowsGraveyardTrap)
    }

    /// The effect of the Normal Trap `id` that Trap of Darkness can
    /// borrow: its activation's, if its resolution doesn't read its cost
    /// (rule `trap-of-darkness`).
    pub(super) fn borrowable(&self, id: CardId) -> Option<usize> {
        let c = self.card(id)?;
        if c.kind != CardKind::Trap || !c.subtypes.is_empty() {
            return None;
        }
        let k = c.effects.iter().position(|e| {
            !e.field_effect
                && !e.from_grave
                && !e.from_hand
                && matches!(e.trigger, Trigger::Quick | Trigger::OpponentActivates | Trigger::CardActivated | Trigger::OpponentAttack | Trigger::WouldSummon | Trigger::MonsterSummoned | Trigger::Happened)
        })?;
        let e = &c.effects[k];
        if self.borrows(e) || self.script_of(e, id).is_none_or(|(s, i)| s.effects[i].cost_feeds) {
            return None;
        }
        Some(k)
    }

    /// Trap of Darkness's choices: a Normal Trap in `p`'s GY whose
    /// activation would be legal now, conditions and targets but not cost
    /// or limits, then that Trap's targets.
    pub(super) fn borrow_options(&self, eff: &EffectDecl, p: PlayerId, source: CardRef, cause: Option<WindowCause>) -> Vec<Vec<CardRef>> {
        if !self.script_conditions_hold(eff, p, Some(source), None) || self.grave_banish_banned(p) || !self.can_pay_lp(p, self.activation_lp(p, source, eff)) {
            return Vec::new();
        }
        let mut out = Vec::new();
        for i in 0..self.players[p].graveyard.len() {
            let x = CardRef::grave(p, i);
            let Some(id) = self.card_at(x) else { continue };
            let Some(k) = self.borrowable(id) else { continue };
            let Some(xe) = self.card(id).map(|c| &c.effects[k]) else { continue };
            let Some(answered) = self.fits(xe, p, x, cause) else { continue };
            if !self.script_conditions_hold(xe, p, Some(x), answered) {
                continue;
            }
            for t in self.script_target_options(xe, p, x, answered) {
                if !t.contains(&source) {
                    out.push(std::iter::once(x).chain(t).collect());
                }
            }
        }
        out
    }

    /// How many coins the effect of `l` tosses (Lucky Chance, Proton
    /// Blast).
    pub(super) fn link_coins(&self, l: &Link) -> u16 {
        self.link_effect(l).and_then(|e| self.script_of(e, l.card)).map_or(0, |(s, i)| s.effects[i].coins)
    }

    /// `p` has a Cybernetic Fusion Support's GY materials to use this
    /// turn.
    pub(super) fn fusion_support_open(&self, p: PlayerId) -> bool {
        self.lasting.fusion_support.contains(&(p, self.turn))
    }

    /// The card is a Gemini monster (`gemini()`: Gigaplant).
    pub(super) fn is_gemini(&self, id: CardId) -> bool {
        self.card(id).is_some_and(|c| c.continuous().any(|k| *k == Continuous::Gemini))
    }

    /// The card at `r` is a Gemini monster that is a Normal Monster now:
    /// face-up on the field and not Gemini Summoned, or in the GY.
    pub(super) fn gemini_normal(&self, r: CardRef) -> bool {
        let Some(id) = self.card_at(r) else { return false };
        if !self.is_gemini(id) {
            return false;
        }
        match r.loc {
            Location::Grave => true,
            Location::Monster => self.field_card(r).is_some_and(|f| f.position.is_face_up() && !f.gemini),
            _ => false,
        }
    }

    /// The face-up Gemini monster at `r` could be Gemini Summoned now by
    /// its controller: their Normal Summon unused and allowed.
    pub(super) fn can_gemini_summon(&self, r: CardRef) -> bool {
        let p = r.player;
        let Some(id) = self.card_at(r) else { return false };
        r.loc == Location::Monster
            && self.gemini_normal(r)
            && !self.players[p].normal_summoned_this_turn
            && !self.normal_summons_banned(p)
            && !self.normal_locked(p)
            && !self.summon_banned(p, id)
    }

    /// `p` can't Special Summon from the Extra Deck (The Seal of
    /// Orichalcos).
    pub(super) fn extra_locked(&self, p: PlayerId) -> bool {
        self.continuous().iter().any(|&(q, _, ref c)| q == p && *c == Continuous::NoExtraDeckSummons)
    }

    /// `p` can't banish cards from either GY (Kycoo the Ghost Destroyer).
    pub(super) fn grave_banish_banned(&self, p: PlayerId) -> bool {
        self.continuous().iter().any(|(owner, _, c)| matches!(c, Continuous::NoGraveBanish { who } if players_for(*who, *owner).contains(&p)))
    }

    /// `p` can't Special Summon now: no Summons at all, or a face-up card
    /// bans Special Summons (Jowgen the Spiritualist).
    pub(super) fn special_locked(&self, p: PlayerId, by: CardId) -> bool {
        self.summon_locked(p, by) || self.lasting.no_summons.contains(&(p, self.turn)) || self.lasting.no_special.contains(&(p, self.turn)) || self.has_players_rule(p, crate::script::op::players_rule::NO_SPECIAL_SUMMONS) || self.continuous().iter().any(|(_, _, c)| *c == Continuous::NoSpecialSummons)
    }

    /// `p` can't Normal Set monsters (Shield Breaker).
    pub(super) fn no_monster_sets(&self, p: PlayerId) -> bool {
        self.has_players_rule(p, crate::script::op::players_rule::NO_MONSTER_SETS)
    }

    /// `p` can't Summon in Defense Position (Shield Breaker, amplified):
    /// where they choose, it is Attack Position.
    pub(super) fn no_defense_summons(&self, p: PlayerId) -> bool {
        self.has_players_rule(p, crate::script::op::players_rule::NO_DEFENSE_SUMMONS)
    }

    /// `p` can't activate or Set Spell/Trap Cards now (Cold Wave).
    pub(super) fn spell_traps_locked(&self, p: PlayerId) -> bool {
        self.no_spell_traps.iter().any(|&(q, until)| q == p && self.turn < until)
    }

    /// Whether card `id` is a Counter Trap (Spell Speed 3).
    pub(super) fn is_counter_trap(&self, id: CardId) -> bool {
        self.card(id).is_some_and(|c| c.kind == CardKind::Trap && c.subtypes.contains(&Subtype::Counter))
    }

    /// Whether `eff` (of `p`'s card) can be used in a window opened for
    /// `cause` (`None`: acting freely): `Some` with the card it answers
    /// there (the summoned monster, the card activated), if any.
    pub(super) fn fits(&self, eff: &EffectDecl, p: PlayerId, source: CardRef, cause: Option<WindowCause>) -> Option<Option<CardRef>> {
        // Damage calculation takes only the effects for it (Sanga's), and
        // those only then.
        let in_calc = matches!(cause, Some(WindowCause::DamageCalc { .. }))
            || cause == Some(WindowCause::Chain) && matches!(self.chain_cause, Some(WindowCause::DamageCalc { .. }));
        if in_calc != eff.during.is_some_and(|d| d.damage_calculation) && !(in_calc && eff.damage_step_too) {
            return None;
        }
        let answers = matches!(
            eff.trigger,
            Trigger::MonsterSummoned | Trigger::OpponentActivates | Trigger::WouldSummon | Trigger::CardActivated | Trigger::OpponentAttack | Trigger::Happened
        );
        let Some(cause) = cause else { return (!answers).then_some(None) };
        // A summon after it succeeded (Trap Hole): by those players, of
        // the kinds it answers.
        let summoned = |r: CardRef| {
            let special = self.field_card(r).is_some_and(|m| m.special);
            (players_for(eff.whose, p).contains(&r.player) && !eff.special_summon.is_some_and(|s| s != special)).then_some(Some(r))
        };
        match (cause, eff.trigger) {
            // A summon under way takes only what negates it, by whose it is.
            (WindowCause::WouldSummon(r), Trigger::WouldSummon) => {
                (self.card_at(r).is_some() && players_for(eff.whose, p).contains(&r.player)).then_some(Some(r))
            }
            (WindowCause::WouldSummon(_), _) => None,
            // A window takes Spell Speed 2, and what answers its cause.
            (_, Trigger::Quick) => Some(None),
            // A Spell a sigil makes as quick (Spell Ambush).
            (_, Trigger::Activate) if self.quick_spell(p, source) => Some(None),
            (WindowCause::Summon(r), Trigger::MonsterSummoned) => self.answers_summon(r, summoned, eff, p, source),
            (WindowCause::Chain, Trigger::MonsterSummoned) => match self.chain_cause {
                Some(WindowCause::Summon(r)) => self.answers_summon(r, summoned, eff, p, source),
                _ => None,
            },
            // The opponent's monster declared an attack (Mirror Force).
            (WindowCause::Attack { attacker, .. }, Trigger::OpponentAttack) => (attacker.player != p || eff.any_attacker).then_some(Some(attacker)),
            (WindowCause::Chain, Trigger::OpponentAttack) => match self.chain_cause {
                Some(WindowCause::Attack { attacker, .. }) if attacker.player != p || eff.any_attacker => Some(Some(attacker)),
                _ => None,
            },
            // The opponent's link just activated (Anti Raigeki).
            (WindowCause::Chain, Trigger::OpponentActivates) => match self.chain.last() {
                Some(l) if players_for(eff.whose, p).contains(&l.player) => Some(Some(l.source)),
                _ => None,
            },
            // What just happened (Numinous Healer, Michizure).
            (WindowCause::Happened { from, to }, Trigger::Happened) => self.answers_happening(eff, p, source, from, to),
            (WindowCause::Chain, Trigger::Happened) => match self.chain_cause {
                Some(WindowCause::Happened { from, to }) => self.answers_happening(eff, p, source, from, to),
                _ => None,
            },
            // A Spell or Trap Card just activated, by whose (Magic Jammer).
            (WindowCause::Chain, Trigger::CardActivated) => match self.chain.last() {
                Some(l) if l.card_activation && players_for(eff.whose, p).contains(&l.player) => Some(Some(l.source)),
                _ => None,
            },
            _ => None,
        }
    }

    /// Whether `eff` (of `p`'s card) answers one of `happenings[from..to]`:
    /// `Some` with the card it happened to (none for damage), the first
    /// for which the conditions of the effect (of the card at `source`)
    /// hold (Michizure's monster, Gust's Spell).
    /// A response to the summon of the monster at `r`, by `summoned`: the
    /// monster it answers. Monsters summoned at the same time are one
    /// summon: it answers the first of them for which its conditions hold
    /// (Chain Destruction's 2000 or less ATK), as `answers_happening`.
    fn answers_summon(&self, r: CardRef, summoned: impl Fn(CardRef) -> Option<Option<CardRef>>, eff: &EffectDecl, p: PlayerId, source: CardRef) -> Option<Option<CardRef>> {
        let group = self.summoned_with(r);
        if group.len() < 2 {
            return summoned(r);
        }
        group.into_iter().find_map(|m| summoned(m).flatten().filter(|_| self.script_conditions_hold(eff, p, Some(source), Some(m)))).map(Some)
    }

    fn answers_happening(&self, eff: &EffectDecl, p: PlayerId, source: CardRef, from: u16, to: u16) -> Option<Option<CardRef>> {
        use crate::script::op::event;
        let whose = players_for(eff.whose, p);
        let by = players_for(eff.event_by, p);
        self.happenings(from, to).iter().find_map(|h| {
            let card = match (*h, eff.event) {
                (Happening::Damage { player, .. }, event::TOOK_DAMAGE) if whose.contains(&player) => None,
                (Happening::Damage { player, direct: true }, event::DIRECT_DAMAGE) if whose.contains(&player) => None,
                (Happening::ToGrave { at, card, from_field, .. }, event::TO_GRAVEYARD)
                    if whose.contains(&at.player) && (from_field || !eff.from_field) && self.holds(at, card) =>
                {
                    Some(at)
                }
                (Happening::ToGrave { at, card, from_field: true, destroyed_by: Some(b) }, event::DESTROYED)
                    if whose.contains(&at.player) && by.contains(&b) && self.holds(at, card) =>
                {
                    Some(at)
                }
                (Happening::Drew { player, in_draw_phase }, event::DREW) if whose.contains(&player) && !(eff.from_field && in_draw_phase) && !eff.normal_draw_only => None,
                (Happening::NormalDraw { at, card }, event::DREW) if eff.normal_draw_only && whose.contains(&at.player) && self.holds(at, card) => Some(at),
                (Happening::Returned { player, by: b }, event::RETURNED) if whose.contains(&player) && by.contains(&b) => None,
                (Happening::HandDiscard { player }, event::HAND_DISCARD) if whose.contains(&player) => None,
                (Happening::CounterNegated { player }, event::COUNTER_NEGATED) if whose.contains(&player) => None,
                (Happening::BattleDestroyed { at, card, controller }, event::DESTROYED_BY_BATTLE)
                    if whose.contains(&controller) && self.holds(at, card) =>
                {
                    Some(at)
                }
                // Desrook Archfiend.
                // Soul Rope: by an effect only, and not in the Damage Step
                // (Desrook Archfiend answers it there).
                (Happening::MonsterDestroyed { at, card, controller, battle, damage_step }, event::DESTROYED_TO_GRAVEYARD)
                    if whose.contains(&controller)
                        && !(battle && eff.not_by_battle)
                        && !(damage_step && !eff.damage_step_too)
                        && self.holds(at, card) =>
                {
                    Some(at)
                }
                (Happening::Set { at, card }, event::SET) | (Happening::Equipped { at, card }, event::EQUIPPED) | (Happening::ToDefense { at, card }, event::MONSTER_TO_DEFENSE)
                    if whose.contains(&at.player) && self.holds(at, card) =>
                {
                    Some(at)
                }
                _ => return None,
            };
            self.script_conditions_hold(eff, p, Some(source), card).then_some(card)
        })
    }

    /// Whether it is now the step `d` names, for `p`'s effect.
    pub(super) fn during_holds(&self, d: During, p: PlayerId) -> bool {
        players_for(d.whose, p).contains(&self.turn_player) && (!d.damage_calculation || self.in_damage_calc && self.attack.is_some())
    }

    /// Whether the effect `e` of a card of `kind` at `loc` can be used now,
    /// by where it is and what it is.
    #[allow(clippy::too_many_arguments)]
    fn usable_now(&self, kind: CardKind, loc: Location, e: &EffectDecl, own_main: bool, face_down: bool, set_before: bool, p: PlayerId) -> bool {
        match (kind, loc, e.trigger) {
            // From the GY, answering an activation (Proton Blast).
            (_, Location::Grave, Trigger::OpponentActivates) => e.from_grave,
            // A Spell from the hand or Set: Normal ones in your Main Phase,
            // Quick-Play ones in your turn (Set: in either, from the next turn).
            // Only in that Standby Phase (Curse of Fiend).
            (CardKind::Spell, Location::Hand, Trigger::Activate) if e.during.is_some() => {
                self.window.is_none() && self.chain.is_empty() && p == self.turn_player && self.phase == Phase::Standby
            }
            (CardKind::Spell, Location::Hand, Trigger::Activate) => own_main,
            (CardKind::Spell, Location::Hand, Trigger::Quick) => p == self.turn_player,
            (CardKind::Spell, Location::SpellTrap, Trigger::Activate) if e.during.is_some() => {
                face_down && self.window.is_none() && self.chain.is_empty() && p == self.turn_player && self.phase == Phase::Standby
            }
            (CardKind::Spell, Location::SpellTrap | Location::FieldZone, Trigger::Activate) => own_main && face_down,
            // A face-up Spell/Trap's own Quick Effect (`from: field;
            // speed: quick;`: Ultimate Offering), not its activation.
            (CardKind::Spell | CardKind::Trap, Location::SpellTrap | Location::FieldZone, Trigger::Quick) if e.field_effect => !face_down,
            // A face-up Spell/Trap's effect answering a summon or an
            // activation (Royal Oppression).
            (CardKind::Spell | CardKind::Trap, Location::SpellTrap | Location::FieldZone, Trigger::WouldSummon | Trigger::OpponentActivates) if e.field_effect => !face_down,
            (CardKind::Spell, Location::SpellTrap, Trigger::Quick) => face_down && (set_before || p == self.turn_player),
            // A Quick-Play Spell answering what just happened (Sebek's
            // Blessing; `shells` refuses one without `speed: quick;`):
            // from the hand in your turn, or Set. Also a Spell/Trap Card's
            // activation (My Body as a Shield).
            (CardKind::Spell, Location::Hand, Trigger::Happened | Trigger::OpponentActivates | Trigger::CardActivated | Trigger::OpponentAttack) => p == self.turn_player,
            (CardKind::Spell, Location::SpellTrap, Trigger::Happened | Trigger::OpponentActivates | Trigger::CardActivated | Trigger::OpponentAttack) => face_down && (set_before || p == self.turn_player),
            // A Trap: Set, from the turn after.
            (
                CardKind::Trap,
                Location::SpellTrap,
                Trigger::Quick
                | Trigger::MonsterSummoned
                | Trigger::OpponentActivates
                | Trigger::WouldSummon
                | Trigger::CardActivated
                | Trigger::OpponentAttack
                | Trigger::Happened,
            ) => {
                face_down && set_before
            }
            // From the hand (Makyura the Destructor).
            (
                CardKind::Trap,
                Location::Hand,
                Trigger::Quick
                | Trigger::MonsterSummoned
                | Trigger::OpponentActivates
                | Trigger::WouldSummon
                | Trigger::CardActivated
                | Trigger::OpponentAttack
                | Trigger::Happened,
            ) => !e.field_effect && self.hand_traps.contains(&(p, self.turn)),
            (CardKind::Monster, Location::Monster, Trigger::Ignition) => own_main && !face_down && !e.from_hand,
            // A Gemini Summon (Gigaplant): `procedure: true; from: field;`.
            (CardKind::Monster, Location::Monster, Trigger::Procedure) => own_main && !face_down && e.field_effect && p == self.turn_player,
            // `from: union;` (`usable_effects_in` checked it is one).
            (CardKind::Monster, Location::SpellTrap, Trigger::Ignition) => own_main && !face_down && e.from_union,
            // An effect answering another, from the hand (Gravekeeper's
            // Watcher).
            (CardKind::Monster, Location::Hand, Trigger::OpponentActivates) => e.from_hand,
            // From the Extra Deck (XY-Dragon Cannon).
            (CardKind::Monster, Location::Extra, Trigger::Procedure) => e.from_extra && own_main && p == self.turn_player && !self.special_locked(p, 0) && !self.extra_locked(p),
            // `from: field;`: a face-up Spell/Trap's effect (Type Zero
            // Magic Crusher).
            (CardKind::Spell | CardKind::Trap, Location::SpellTrap | Location::FieldZone, Trigger::Ignition) => own_main && !face_down,
            // `from: hand;` (Cocoon of Evolution).
            (CardKind::Monster, Location::Hand, Trigger::Ignition) => own_main && e.from_hand,
            // Its summon procedure (Larvae Moth), as a Normal Summon would be.
            (CardKind::Monster, Location::Hand, Trigger::Procedure) => !e.from_deck && !e.from_extra && own_main && p == self.turn_player && !self.special_locked(p, 0),
            // From the Deck (Metalzoa).
            (CardKind::Monster, Location::Deck, Trigger::Procedure) => e.from_deck && own_main && p == self.turn_player && !self.special_locked(p, 0),
            // A sigil or curse: in your Main Phase, or a Quick Effect.
            (CardKind::Sigil, Location::Sigil, Trigger::Ignition) => own_main,
            (CardKind::Sigil, Location::Sigil, Trigger::Quick) => true,
            (CardKind::Monster, Location::Monster, Trigger::Quick) => !face_down && !e.from_hand,
            // A Trap Monster's Quick Effect (Tiki Peace).
            (CardKind::Trap, Location::Monster, Trigger::Quick) if e.field_effect => !face_down,
            // Answering a card's activation: face-up, or face-down too with
            // `from: face_down;` (Big Shield Gardna).
            (CardKind::Monster, Location::Monster, Trigger::CardActivated) => !e.from_hand && (!face_down || e.face_down_too),
            // A face-up monster's effect answering an activation (Doomcaliber
            // Knight).
            (CardKind::Monster, Location::Monster, Trigger::OpponentActivates) => !e.from_hand && !face_down,
            // A Quick Effect from the hand (Kuriboh).
            (CardKind::Monster, Location::Hand, Trigger::Quick) => e.from_hand,
            // One answering what just happened (Desrook Archfiend).
            (CardKind::Monster, Location::Hand, Trigger::Happened) => e.from_hand,
            _ => false,
        }
    }

    /// The `Activate` actions `p` has now; `cause`: the window they answer
    /// (`None`: they act freely).
    pub(super) fn activations(&self, p: PlayerId, cause: Option<WindowCause>) -> Vec<Action> {
        let pl = &self.players[p];
        let mut sources: Vec<CardRef> = (0..pl.hand.len()).map(|i| CardRef::hand(p, i)).collect();
        sources.extend((0..SPELL_TRAP_ZONES).filter(|&z| pl.spell_traps[z].is_some()).map(|z| CardRef::spell_trap(p, z)));
        sources.extend(pl.field_zone.iter().map(|_| CardRef::field_zone(p)));
        sources.extend((0..MONSTER_ZONES).filter(|&z| pl.monsters[z].is_some()).map(|z| CardRef::monster(p, z)));
        sources.extend((0..pl.sigils.len()).map(|i| CardRef::sigil(p, i)));
        // The opponent's face-up cards whose effect both players use, in
        // any window (Royal Oppression).
        {
            let q = opponent(p);
            let theirs = (0..SPELL_TRAP_ZONES).map(|z| CardRef::spell_trap(q, z)).chain(self.players[q].field_zone.iter().map(|_| CardRef::field_zone(q)));
            sources.extend(theirs.filter(|&r| {
                self.field_card(r).is_some_and(|f| f.position.is_face_up())
                    && self.card_at(r).and_then(|id| self.card(id)).is_some_and(|c| c.effects.iter().any(|e| e.both_players))
            }));
        }
        let was_asking = self.asking_for.replace(Some(p));
        // The opponent's face-up cards whose effect either player uses
        // (Fusion Gate).
        if cause.is_none() {
            let q = opponent(p);
            let theirs = (0..SPELL_TRAP_ZONES).map(|z| CardRef::spell_trap(q, z)).chain(self.players[q].field_zone.iter().map(|_| CardRef::field_zone(q)));
            sources.extend(theirs.filter(|&r| {
                self.field_card(r).is_some_and(|f| f.position.is_face_up())
                    && self.card_at(r).and_then(|id| self.card(id)).is_some_and(|c| c.effects.iter().any(|e| e.either_player && e.during.is_none()))
            }));
        }
        // A card's effect from the GY answering an activation (Proton
        // Blast): only in a window.
        if cause.is_some() {
            sources.extend((0..pl.graveyard.len()).map(|i| CardRef::new(p, Location::Grave, i)).filter(|&r| {
                self.card_at(r).and_then(|id| self.card(id)).is_some_and(|c| c.effects.iter().any(|e| e.from_grave && e.trigger == Trigger::OpponentActivates))
            }));
        }
        // A summon procedure from the Deck (Metalzoa): one copy of each
        // name is enough, the summons alike.
        if cause.is_none() {
            let mut seen = Vec::new();
            for (i, &id) in pl.deck.iter().enumerate() {
                if !seen.contains(&id) && self.card(id).is_some_and(|d| d.effects.iter().any(|e| e.from_deck)) {
                    seen.push(id);
                    sources.push(CardRef::new(p, Location::Deck, i));
                }
            }
        }
        // And from the Extra Deck (XY-Dragon Cannon).
        if cause.is_none() {
            let mut seen = Vec::new();
            for (i, &id) in pl.extra.iter().enumerate() {
                if !seen.contains(&id) && self.card(id).is_some_and(|d| d.effects.iter().any(|e| e.from_extra)) {
                    seen.push(id);
                    sources.push(CardRef::extra(p, i));
                }
            }
        }
        let mut out = Vec::new();
        // The chain The Winged Dragon of Ra's Normal Summon started: its
        // own effects alone (rule `egyptian-gods`).
        let own_chain = self.lasting.own_chain.filter(|&t| self.chain.first().is_some_and(|l| l.is == Some(t)));
        for source in sources {
            if own_chain.is_some_and(|t| self.tracked(source) != Some(t)) {
                continue;
            }
            let Some(id) = self.card_at(source) else { continue };
            // Which of its effects its player says after (Orca).
            let several = if cause.is_none() { self.ignition_choice(source, id) } else { None };
            if several.as_ref().is_some_and(|e| e.len() > 1) {
                out.push(Action::Activate { source, targets: Vec::new() });
                continue;
            }
            let only = several.and_then(|e| e.first().copied()).and_then(|i| self.card(id)?.effects.get(i).map(|e| (i, e)));
            let Some((_, eff)) = only.or_else(|| self.usable_effect_in(source, id, cause)) else { continue };
            let Some(answered) = self.fits(eff, p, source, cause) else { continue };
            // A Spell from the hand needs a zone to go to (as a monster
            // card that equips: Cocoon of Evolution).
            let field = self.card(id).is_some_and(|c| c.subtypes.contains(&Subtype::Field));
            let needs_zone = self.card(id).is_some_and(|c| c.kind != CardKind::Monster) || eff.is_equip() || eff.script.category & crate::script::op::category::EQUIP != 0;
            if source.loc == Location::Hand && field && !self.room_for_spell_trap(p, true) {
                continue;
            }
            if source.loc == Location::Hand && !field && needs_zone && eff.trigger != Trigger::Procedure && !self.room_for_spell_trap(p, false) {
                continue;
            }
            // Trap of Darkness: a Normal Trap in the GY, and its targets.
            let options = if self.borrows(eff) { self.borrow_options(eff, p, source, cause) } else { self.target_options(eff, p, source, answered) };
            for targets in options {
                out.push(Action::Activate { source, targets });
            }
        }
        // Effects granted for the turn (Last Will): in the player's own
        // turn, while they act freely, not during an attack.
        if cause.is_none() {
            for g in self.usable_grants(p) {
                let Some(source) = self.grant_source(&g) else { continue };
                let Some(eff) = self.card(g.card).and_then(|c| c.effects.get(g.effect)) else { continue };
                for targets in self.target_options(eff, p, source, None) {
                    out.push(Action::Activate { source, targets });
                }
            }
        }
        self.asking_for.set(was_asking);
        out
    }

    /// `p`'s grants usable now (Last Will's summon).
    fn usable_grants(&self, p: PlayerId) -> Vec<Grant> {
        let open = self.window.is_none() && self.chain.is_empty() && self.picking.is_none() && self.attack.is_none();
        if !open || p != self.turn_player {
            return Vec::new();
        }
        self.grants.iter().filter(|g| g.player == p && g.turn == self.turn).copied().collect()
    }

    /// Where the card of a grant is now: its owner's GY, banished, hand or
    /// Deck.
    fn grant_source(&self, g: &Grant) -> Option<CardRef> {
        let o = &self.players[g.owner];
        o.graveyard
            .find_uid(g.uid)
            .map(|i| CardRef::grave(g.owner, i))
            .or_else(|| o.banished.find_uid(g.uid).map(|i| CardRef::new(g.owner, Location::Banished, i)))
            .or_else(|| o.hand.find_uid(g.uid).map(|i| CardRef::hand(g.owner, i)))
            .or_else(|| o.deck.find_uid(g.uid).map(|i| CardRef::new(g.owner, Location::Deck, i)))
    }

    /// The usable grant whose card is at `source`, if any.
    pub(super) fn grant_at(&self, source: CardRef) -> Option<usize> {
        let uid = self.tracked(source)?.uid;
        let p = self.turn_player;
        if self.usable_grants(p).is_empty() {
            return None;
        }
        self.grants.iter().position(|g| g.uid == uid && g.player == p && g.turn == self.turn)
    }

    /// What `p` can activate in a window opened for `cause`.
    pub(super) fn responses(&self, p: PlayerId, cause: WindowCause) -> Vec<Action> {
        self.activations(p, Some(cause))
    }

    /// Whether `p` stops at a window opened for `cause`.
    /// Smart Activation: a card meant for the opponent's cards (`smart:
    /// opponent;`, Mystical Space Typhoon) doesn't count unless it can
    /// target one of them.
    pub(super) fn wants_window(&self, p: PlayerId, cause: WindowCause) -> bool {
        self.stop_always[p] || self.responses(p, cause).iter().any(|a| !self.smart_idle(p, a, Some(cause)))
    }

    /// Whether `a` is an activation of a `smart: opponent;` effect that
    /// targets none of the opponent's cards. One with no targets (Magic
    /// Jammer, Solemn Judgment) is idle unless the card the window answers
    /// is the opponent's: the link just activated, or the monster summoned.
    fn smart_idle(&self, p: PlayerId, a: &Action, cause: Option<WindowCause>) -> bool {
        let Action::Activate { source, targets } = a else { return false };
        let Some(id) = self.card_at(*source) else { return false };
        let Some((_, e)) = self.usable_effect_in(*source, id, cause.or(self.window.map(|w| w.cause))).filter(|(_, e)| e.smart_opponent) else { return false };
        // A cost's picks (Magic Jammer's discard) aren't targets.
        let targets = &targets[self.script_cost_picks(e, id, targets.len()).min(targets.len())..];
        if targets.is_empty() {
            return self.answered_player(cause) != Some(opponent(p));
        }
        !targets.iter().any(|t| t.player != p)
    }

    /// Whether Smart Activation counts `p`'s action `a` as worth stopping
    /// for when they aren't in a window (their own Draw, Standby or End
    /// Phase): not Mystical Space Typhoon with only their own cards to
    /// target. FULL CHAIN counts everything.
    pub fn smart_worth(&self, p: PlayerId, a: &Action) -> bool {
        self.stop_always[p] || !self.smart_idle(p, a, None)
    }

    /// Whose card a window opened for `cause` answers: the last link's
    /// activator, or the controller of the monster summoned.
    fn answered_player(&self, cause: Option<WindowCause>) -> Option<PlayerId> {
        match cause? {
            WindowCause::Chain => self.chain.last().map(|l| l.player),
            WindowCause::Summon(r) | WindowCause::WouldSummon(r) => Some(r.player),
            _ => None,
        }
    }

    /// Whether the effect the card at `source` would use now is `smart:
    /// opponent;`.
    pub fn smart_opponent_at(&self, source: CardRef) -> bool {
        self.card_at(source).and_then(|id| self.usable_effect(source, id)).is_some_and(|(_, e)| e.smart_opponent)
    }

    /// Every target list `eff` (of the card at `source`) can be activated
    /// with; empty when it can't be.
    pub(super) fn target_options(&self, eff: &EffectDecl, me: PlayerId, source: CardRef, trigger_card: Option<CardRef>) -> Vec<Vec<CardRef>> {
        // Serial Spell's copy: its Spell's conditions aren't looked at again.
        if self.serial_copy {
            return self.script_target_options(eff, me, source, trigger_card);
        }
        // A sigil's were checked as the event happened.
        let free_ritual = self.card_at(source).is_some_and(|id| self.ritual_spell_free(me, id));
        if eff.trigger != Trigger::Event && !free_ritual && !self.script_conditions_hold(eff, me, Some(source), trigger_card) {
            return Vec::new();
        }
        if self.is_sigil(source) && self.sigil_used(source, eff.script.effect as usize) {
            return Vec::new();
        }
        // The Jammers, Trapbound Idol: not without the LP.
        let extra = self.activation_lp(me, source, eff);
        if extra > 0 && !self.can_pay_lp(me, extra) {
            return Vec::new();
        }
        // Used this turn already (`limit: once_per_turn_by_name`), or its name
        // can't be activated this turn (Sangan's search).
        if let Some(id) = self.card_at(source) {
            if eff.once_per_turn_by_name && self.used_this_turn.contains(&(me, self.name_key(id), eff.script.effect)) {
                return Vec::new();
            }
            if eff.once_per_duel_by_name && self.used_this_duel.contains(&(me, self.name_key(id), eff.script.effect)) {
                return Vec::new();
            }
            if eff.once_per_battle && self.tracked(source).is_some_and(|t| self.used_this_battle.contains(&(t.uid, eff.script.effect, self.battles))) {
                return Vec::new();
            }
            if self.name_locks.contains(&(me, self.name_key(id))) {
                return Vec::new();
            }
            // Fairy of the Spring's Equip Spell, this turn.
            if self.tracked(source).is_some_and(|t| self.lasting.no_activation.iter().any(|&(u, turn)| u.uid == t.uid && turn == self.turn)) {
                return Vec::new();
            }
        }
        if self.spits(source, eff) {
            return self.spit_options(me);
        }
        if eff.is_fusion() {
            // From a monster on the field (The Light - Hex-Sealed Fusion):
            // Tribute materials on the field, this card among them.
            return if source.loc == Location::Monster { self.hex_fusion_options(me, source) } else { self.fusion_options(me) };
        }
        self.script_target_options(eff, me, source, trigger_card)
    }

    /// Polymerization's choices: a Fusion Monster in `p`'s Extra Deck, then
    /// its Fusion Materials (one card for each it names) from their hand
    /// or field.
    /// How many Fusion Materials the Fusion Monster `id` takes.
    pub(super) fn fusion_material_count(&self, id: CardId) -> usize {
        match self.summon_rule(id, crate::script::op::summon_rule::MATERIAL_TYPE) {
            Some(n) => (n >> 8) as usize,
            None => self.db.script(id).map_or(0, |s| s.materials.len()),
        }
    }

    pub(super) fn fusion_options(&self, p: PlayerId) -> Vec<Vec<CardRef>> {
        self.fusion_options_with(p, None)
    }

    /// The Hex-Sealed Fusions' choices: a Fusion Monster of its Attribute
    /// that a Fusion Summon isn't the only way to summon, and Fusion
    /// Materials on the field that include the card at `hex` (rule
    /// `hex-sealed-fusion`).
    pub(super) fn hex_fusion_options(&self, p: PlayerId, hex: CardRef) -> Vec<Vec<CardRef>> {
        if self.field_card(hex).is_none_or(|f| !f.position.is_face_up()) {
            return Vec::new();
        }
        self.fusion_options_with(p, Some(hex))
    }

    fn fusion_options_with(&self, p: PlayerId, hex: Option<CardRef>) -> Vec<Vec<CardRef>> {
        // The Seal of Orichalcos: nothing from the Extra Deck.
        if self.extra_locked(p) {
            return Vec::new();
        }
        let pl = &self.players[p];
        let hex_attribute = hex.and_then(|h| self.card_at(h)).and_then(|id| self.card(id)).and_then(|c| c.attribute.clone());
        // Prohibition: a declared name is no Fusion Material, and its Fusion
        // Monster can't be summoned.
        let banned = self.prohibitions();
        let base_pool: Vec<CardRef> = (0..pl.hand.len())
            .map(|i| CardRef::hand(p, i))
            .chain((0..MONSTER_ZONES).filter(|&z| pl.monsters[z].is_some()).map(|z| CardRef::monster(p, z)))
            .filter(|&r| hex.is_none() || r.loc == Location::Monster)
            .filter(|&r| !(banned && self.prohibited_at(r)))
            .collect();
        // Cybernetic Fusion Support: monsters in the GY too, for a Machine
        // Fusion Monster (banished; not under Necrovalley).
        let support_pool: Vec<CardRef> = if hex.is_none() && self.fusion_support_open(p) && !self.grave_locked(p) {
            let gy = (0..pl.graveyard.len()).map(|i| CardRef::new(p, Location::Grave, i)).filter(|&r| self.card_at(r).and_then(|id| self.card(id)).is_some_and(|c| c.is_monster()));
            base_pool.iter().copied().chain(gy).filter(|&r| !(banned && self.prohibited_at(r))).collect()
        } else {
            Vec::new()
        };
        let mut out = Vec::new();
        for (i, &fusion) in pl.extra.iter().enumerate() {
            let machine = self.card(fusion).and_then(|c| c.race.as_deref()).is_some_and(|r| r.eq_ignore_ascii_case("machine"));
            let pool = if machine && !support_pool.is_empty() { &support_pool } else { &base_pool };
            if banned && self.prohibited_name(fusion) {
                continue;
            }
            if self.special_only(fusion) {
                continue;
            }
            if hex.is_some() {
                if self.only_rides(p, fusion) {
                    continue;
                }
                use crate::script::op::summon_rule::{FUSION_ONLY, FUSION_SUMMON_ONLY, MATERIAL_TYPE, NO_SPECIAL_SUMMON, OWN_PROCEDURE_ONLY};
                let attribute_ok = self.card(fusion).is_some_and(|c| c.attribute.is_some() && c.attribute == hex_attribute);
                if !attribute_ok || [FUSION_ONLY, FUSION_SUMMON_ONLY, MATERIAL_TYPE, NO_SPECIAL_SUMMON, OWN_PROCEDURE_ONLY].iter().any(|&r| self.summon_rule(fusion, r).is_some()) {
                    continue;
                }
            }
            // Fusion Gate: any monsters, as many as it takes. What the
            // field allows depends only on which leave it.
            if hex.is_none() && self.any_material(p) {
                let n = self.fusion_material_count(fusion);
                if n == 0 || pl.extra[..i].contains(&fusion) {
                    continue;
                }
                let mut seen: Vec<CardId> = Vec::new();
                let any: Vec<CardRef> = pool.iter().copied().filter(|&r| self.card_at(r).and_then(|id| self.card(id)).is_some_and(|c| c.is_monster())).filter(|&r| {
                    // Copies in the hand are alike: no more than it takes.
                    let id = self.card_at(r).unwrap_or_default();
                    seen.push(id);
                    r.loc == Location::Monster || seen.iter().filter(|&&c| c == id).count() <= n
                }).collect();
                let mut fields: Vec<(Vec<CardRef>, bool)> = Vec::new();
                let mut listed: std::collections::HashSet<(Vec<CardRef>, Vec<CardId>)> = std::collections::HashSet::new();
                for set in combinations(&any, n) {
                    let (field, rest): (Vec<CardRef>, Vec<CardRef>) = set.iter().copied().partition(|r| r.loc == Location::Monster);
                    let fits = match fields.iter().find(|(f, _)| *f == field) {
                        Some(&(_, ok)) => ok,
                        None => {
                            let ok = self.takes(p, fusion, &field);
                            fields.push((field.clone(), ok));
                            ok
                        }
                    };
                    let mut ids: Vec<CardId> = rest.iter().filter_map(|&r| self.card_at(r)).collect();
                    ids.sort_unstable();
                    // Not twice with copies from the hand; from the GY they
                    // are banished, so where each is matters.
                    let alike = rest.iter().all(|r| r.loc == Location::Hand);
                    if fits && (!alike || listed.insert((field, ids))) {
                        out.push([vec![CardRef::extra(p, i)], set].concat());
                    }
                    if out.len() >= 10 * MAX_OPTIONS {
                        return out;
                    }
                }
                continue;
            }
            // Five-Headed Dragon: monsters of a Type, no substitute.
            if let Some(n) = self.summon_rule(fusion, crate::script::op::summon_rule::MATERIAL_TYPE) {
                let race = crate::effects::RACES.get((n & 0xFF) as usize).copied().unwrap_or_default();
                let of: Vec<CardRef> = pool.iter().copied().filter(|&r| self.races_of(r).iter().any(|x| x.eq_ignore_ascii_case(race))).collect();
                for set in combinations(&of, (n >> 8) as usize) {
                    if !self.takes(p, fusion, &set) {
                        continue;
                    }
                    let mut targets = vec![CardRef::extra(p, i)];
                    targets.extend(set);
                    out.push(targets);
                    if out.len() >= MAX_OPTIONS {
                        return out;
                    }
                }
                continue;
            }
            let Some(materials) = self.db.script(fusion).map(|s| s.materials.clone()).filter(|m| !m.is_empty()) else { continue };
            // Dark Balter the Terrible: its own materials only.
            let materials_only = self.summon_rule(fusion, crate::script::op::summon_rule::MATERIALS_ONLY).is_some();
            // Each set is the cards picked so far and whether one of them
            // stands in for a material it isn't (a substitute: Mystical
            // Sheep #1). Only one may, and the rest must be the right ones.
            let mut sets: Vec<(Vec<CardRef>, bool)> = vec![(Vec::new(), false)];
            for want in materials {
                sets = sets
                    .into_iter()
                    .flat_map(|(picked, substituted)| {
                        let free: Vec<(CardRef, bool)> = pool
                            .iter()
                            .copied()
                            .filter(|r| !picked.contains(r))
                            .filter_map(|r| {
                                let id = self.card_at(r)?;
                                // Either art of a card with two (Dark Magician).
                                if self.names_of(r).contains(&self.db.alt_art(want)) {
                                    Some((r, false))
                                } else if !substituted && !materials_only && self.db.script(id).is_some_and(|s| s.substitute) {
                                    Some((r, true))
                                } else {
                                    None
                                }
                            })
                            .collect();
                        free.into_iter()
                            .map(|(r, sub)| {
                                let mut next = picked.clone();
                                next.push(r);
                                (next, substituted || sub)
                            })
                            .collect::<Vec<_>>()
                    })
                    .collect();
            }
            for (mut set, _) in sets {
                // Each set of cards once, in any order.
                set.sort_by_key(|r| (r.loc as u8, r.idx));
                if hex.is_some_and(|h| !set.contains(&h)) {
                    continue;
                }
                // The Fusion Monster needs a zone: a material on the field
                // frees one.
                let rides = self.only_rides(p, fusion);
                if !rides && pl.free_monster_zone().is_none() && !set.iter().any(|r| r.loc == Location::Monster) {
                    continue;
                }
                if if rides { self.seats(p, &set).is_empty() } else { self.cannot_place(p, fusion, true, &set) } {
                    continue;
                }
                let mut targets = vec![CardRef::extra(p, i)];
                targets.extend(set);
                if !out.contains(&targets) {
                    out.push(targets);
                }
                if out.len() >= MAX_OPTIONS {
                    return out;
                }
            }
        }
        out
    }
}
