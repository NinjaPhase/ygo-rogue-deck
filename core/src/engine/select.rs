//! Evaluating an effect's selectors and amounts.

use super::*;

impl Duel {
    /// Where the card using the effect is now (it may have moved in its
    /// hand or GY since).
    pub(super) fn locate_this(&self, ctx: &Ctx) -> Option<CardRef> {
        let this = ctx.this?;
        if self.card_at(this) == Some(ctx.card) {
            return Some(this);
        }
        let pl = &self.players[this.player];
        let pile = match this.loc {
            Location::Hand => &pl.hand,
            Location::Grave => &pl.graveyard,
            Location::Deck => &pl.deck,
            _ => return None,
        };
        pile.iter().rposition(|&c| c == ctx.card).map(|i| CardRef::new(this.player, this.loc, i))
    }

    /// The cards `sel` stands for.
    pub(super) fn select(&self, sel: &Selector, ctx: &Ctx) -> Vec<CardRef> {
        let (me, this, chosen) = (ctx.me, ctx.this, &ctx.chosen);
        match sel {
            Selector::Targets => chosen.iter().flat_map(|(_, v)| v.iter().copied()).collect(),
            Selector::Chosen { name } => chosen.iter().filter(|(n, _)| n == name).flat_map(|(_, v)| v.iter().copied()).collect(),
            // Burst Breath: DEF at most the ATK of the monsters Tributed.
            Selector::All { filter } if filter.def_max_cost_atk => {
                let f = CardFilter { def_max: Some(ctx.cost_atk), ..filter.clone() };
                self.candidates(&f, me, this)
            }
            // Makiu, the Magical Mist: DEF at most the target's ATK.
            Selector::All { filter } if filter.def_max_target_atk => {
                let Some(t) = chosen.iter().flat_map(|(_, v)| v.iter().copied()).next().filter(|&t| self.card_at(t).is_some()) else {
                    return Vec::new();
                };
                let f = CardFilter { def_max: Some(self.atk(t)), def_max_target_atk: false, ..filter.clone() };
                self.candidates(&f, me, this)
            }
            // Armed Dragon LV7: ATK at most the sent monster's.
            Selector::All { filter } if filter.atk_max_cost_atk => {
                let f = CardFilter { atk_max: Some(ctx.cost_atk), ..filter.clone() };
                self.candidates(&f, me, this)
            }
            // Last Turn: all but the cards picked for a choice.
            Selector::All { filter } if filter.except_chosen.is_some() => {
                let name = filter.except_chosen.as_deref().unwrap_or_default();
                let keep: Vec<CardRef> = chosen.iter().filter(|(n, _)| n == name).flat_map(|(_, v)| v.iter().copied()).collect();
                self.candidates(filter, me, this).into_iter().filter(|r| !keep.contains(r)).collect()
            }
            Selector::All { filter } => self.candidates(filter, me, this),
            Selector::HighestDef { filter } => self.ioc_highest_def(filter, me, this),
            Selector::LowestAtk { filter } => self
                .candidates(filter, me, this)
                .into_iter()
                .filter(|&r| self.field_card(r).is_some_and(|m| m.position.is_face_up()))
                .min_by_key(|&r| self.atk(r))
                .into_iter()
                .collect(),
            Selector::TriggerCard => ctx.trigger_card.into_iter().filter(|&r| self.card_at(r).is_some()).collect(),
            Selector::This if ctx.card == 0 => this.into_iter().collect(),
            Selector::This => self.locate_this(ctx).into_iter().collect(),
            Selector::Attached => {
                let at = ctx.zone_ref.or(ctx.equip_ref).or_else(|| self.locate_this(ctx));
                at.and_then(|r| self.field_card(r))
                    .and_then(|f| f.equipped_to.or(f.target.map(|(t, _)| t)))
                    .filter(|&r| self.card_at(r).is_some())
                    .into_iter()
                    .collect()
            }
            Selector::Summoned => ctx.summoned.iter().copied().filter(|&r| self.card_at(r).is_some()).collect(),
            Selector::Materials { zone, controller } => self.materials_in(ctx, *zone, *controller),
            Selector::Answered => self.answered_card(ctx).into_iter().collect(),
            Selector::Equipped => {
                let src = ctx.zone_ref.or_else(|| self.locate_this(ctx));
                src.and_then(|s| self.field_card(s)).and_then(|f| f.equipped_to).filter(|&m| self.card_at(m).is_some()).into_iter().collect()
            }
            // All of them here; `run_ops` picks at random.
            Selector::Random { filter, .. } => self.candidates(filter, me, this),
            // The cards the last operation drew, where they are in the hand.
            Selector::Last { filter } => {
                let mut out: Vec<CardRef> = Vec::new();
                for &(p, id) in &ctx.last_ids {
                    let at = self.players[p]
                        .hand
                        .iter()
                        .enumerate()
                        .map(|(i, _)| CardRef::hand(p, i))
                        .find(|r| self.card_at(*r) == Some(id) && !out.contains(r));
                    if let Some(r) = at.filter(|&r| filter.as_ref().is_none_or(|f| self.matches(f, me, r, None))) {
                        out.push(r);
                    }
                }
                out
            }
            Selector::HighestAtk { filter } => {
                let up: Vec<CardRef> = self
                    .candidates(filter, me, this)
                    .into_iter()
                    .filter(|&r| self.field_card(r).is_some_and(|m| m.position.is_face_up()))
                    .collect();
                let best = up.iter().map(|&r| self.atk(r)).max();
                up.into_iter().filter(|&r| Some(self.atk(r)) == best).collect()
            }
            Selector::First { filter } => self.candidates(filter, me, this).into_iter().take(1).collect(),
        }
    }

    /// The number of Life Points `a` stands for.
    pub(super) fn amount(&self, a: &Amount, ctx: &Ctx) -> i32 {
        match a {
            Amount::Fixed(n) => *n,
            Amount::Countdown { countdown, step, every, base } => countdown - step * ((base + self.turn) / (*every).max(1)) as i32,
            Amount::Per { per, each } => self.candidates(per, ctx.me, ctx.this).len() as i32 * each,
            Amount::HalfLp { half_lp } => players_for(*half_lp, ctx.me).first().map_or(0, |&p| self.players[p].lp / 2),
            Amount::HalfDeck { half_deck } => players_for(*half_deck, ctx.me).first().map_or(0, |&p| self.players[p].deck.len() as i32 / 2),
            Amount::HalfCostAtk { .. } => ctx.cost_atk / 2,
            Amount::BaseAtk { base_atk_of } => {
                self.select(base_atk_of, ctx).first().and_then(|&r| self.card_at(r)).and_then(|id| self.card(id)).map_or(0, |c| c.atk.max(0))
            }
            Amount::CostAtk { .. }
            | Amount::CostDef { .. }
            | Amount::LpDiff { .. }
            | Amount::LevelOf { .. } => self.ast_amount(a, ctx),
            Amount::TriggerAtk { .. } => ctx.trigger_card.filter(|&r| self.card_at(r).is_some()).map_or(0, |r| self.atk(r)),
            Amount::KilledBaseAtk { .. } => ctx
                .trigger_card
                .and_then(|r| self.field_card(r))
                .and_then(|m| m.battle_kills.last())
                .and_then(|&(_, id)| self.card(id))
                .map_or(0, |c| c.atk.max(0)),
            Amount::Def { def_of, half } => {
                let def = self.select(def_of, ctx).first().map_or(0, |&r| self.stat_or_printed(r, false));
                if *half { def / 2 } else { def }
            }
            Amount::Atk { atk_of, half } => {
                let atk = self.select(atk_of, ctx).first().map_or(0, |&r| self.stat_or_printed(r, true));
                if *half { atk / 2 } else { atk }
            }
            Amount::EventCount { event_count } => event_count * ctx.event_count as i32,
            Amount::LeftAtk { .. } => self.sigf_left_atk(ctx.trigger_card),
            Amount::Last { last } => {
                let who = players_for(*last, ctx.me);
                ctx.last_ids.iter().filter(|(p, _)| who.contains(p)).count() as i32
            }
            Amount::FreeZones { free_zones } => {
                players_for(*free_zones, ctx.me).first().map_or(0, |&p| self.players[p].free_monster_zones() as i32)
            }
            Amount::Least { least } => least.iter().map(|a| self.amount(a, ctx)).min().unwrap_or(0),
            Amount::LastEach { .. } | Amount::LeftCounter { .. } => self.ioc_amount(a, ctx),
            Amount::Sum { sum } => sum.iter().map(|a| self.amount(a, ctx)).sum(),
            Amount::Counted { counted } => {
                let at = ctx.zone_ref.or_else(|| self.locate_this(ctx));
                counted * at.and_then(|r| self.field_card(r)).map_or(0, |f| f.counter) as i32
            }
            Amount::LastAtk { .. } => ctx.last_ids.iter().filter_map(|&(_, id)| self.card(id)).map(|c| c.atk).sum(),
            Amount::Done { .. } => ctx.done as i32,
            Amount::HalfLastAtk { .. } => ctx.last_ids.iter().filter_map(|&(_, id)| self.card(id)).map(|c| c.atk.max(0)).sum::<i32>() / 2,
            Amount::Doubling { doubling } => {
                let n = self.locate_this(ctx).and_then(|r| self.field_card(r)).map_or(0, |f| f.counter.min(30));
                doubling.saturating_mul(1 << n)
            }
            Amount::Declared { declared, times } => ctx.declared.get(*declared).map_or(0, |&v| v as i32 * times),
            Amount::PaidLastTurn { .. } => self.players[ctx.me].lp_paid_last.iter().map(|n| (n + 1) / 2).sum(),
            Amount::BattleDamage { .. } => self.last_battle_damage[ctx.me],
            Amount::BattleDamageThisTurn { .. } => self.sigf_dealt_this_turn(ctx.me),
            Amount::Excess { excess, over } => (self.candidates(excess, ctx.me, ctx.this).len() as i32 - over).max(0),
            Amount::GivenUp { given_up } => self.players[ctx.me]
                .given_up
                .iter()
                .filter(|&&(id, turn)| turn == self.turn && self.card_matches(given_up, id))
                .count() as i32,
            Amount::Chosen { chosen, each } => {
                ctx.chosen.iter().filter(|(n, _)| n == chosen).map(|(_, v)| v.len()).sum::<usize>() as i32 * each
            }
            Amount::LpAbove { lp_above } => (self.players[ctx.me].lp - lp_above).max(0),
            Amount::BaseDef { base_def_of } => {
                self.select(base_def_of, ctx).first().and_then(|&r| self.card_at(r)).and_then(|id| self.card(id)).map_or(0, |c| c.def.max(0))
            }
            Amount::SumBaseDef { sum_base_def } => self
                .candidates(sum_base_def, ctx.me, ctx.this)
                .into_iter()
                .filter(|&r| self.field_card(r).is_some_and(|m| m.position.is_face_up()))
                .map(|r| self.tlm_base_def(r))
                .sum(),
            Amount::Percent { .. } | Amount::StandbyCost { .. } => self.sigb_amount(a, ctx),
            Amount::LastLevel { last_level } => {
                ctx.last_ids.iter().filter_map(|&(_, id)| self.card(id)).filter(|c| c.is_monster()).map(|c| c.level as i32).sum::<i32>()
                    * last_level
            }
        }
    }
}
