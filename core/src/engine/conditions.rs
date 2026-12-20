//! Targets, effect conditions, and what a chain link would do.

use super::*;

impl Duel {
    /// Every valid target list for `eff` used by `me` from `source`; empty
    /// when it can't be used. Untargeted effects give one empty list.
    pub(super) fn target_options(
        &self,
        eff: &EffectDecl,
        me: PlayerId,
        source: CardRef,
        trigger_card: Option<CardRef>,
    ) -> Vec<Vec<CardRef>> {
        // Serial Spell: the choices of the Spell it would answer.
        if let Some(copied) = self.rds_copied(eff, self.chain.len().checked_sub(1)) {
            return self.target_options(&copied, me, source, trigger_card);
        }
        if !self.conditions_hold(eff, me, Some(source), trigger_card) || !self.has_effect(eff, me, source, trigger_card) {
            return Vec::new();
        }
        // A scripted Polymerization's targets are the Fusion choices below.
        let fusion = eff.operation.iter().any(|o| matches!(o, Operation::FusionSummon { .. }));
        if eff.script.is_some() && !fusion {
            return self.script_target_options(eff, me, source, trigger_card);
        }
        if let Some(Operation::FusionSummon { tribute: true, fusion, .. }) =
            eff.operation.iter().find(|o| matches!(o, Operation::FusionSummon { .. }))
        {
            return self.fet_hex_options(me, source, fusion.as_ref());
        }
        if let Some(Operation::FusionSummon { from, each_zone_once, .. }) =
            eff.operation.iter().find(|o| matches!(o, Operation::FusionSummon { .. }))
        {
            // Oblivion Fusion Destruction: from one zone not used yet.
            if *each_zone_once {
                return self
                    .sigf_fusion_zones_left(me, from)
                    .into_iter()
                    .flat_map(|z| self.fusion_options(me, &[z]))
                    .take(MAX_OPTIONS)
                    .collect();
            }
            return self.fusion_options(me, from);
        }
        if eff.operation.iter().any(|o| matches!(o, Operation::RitualSummon | Operation::RitualSummonExact)) {
            return self.ritual_options(eff, me, source);
        }
        // Rogue sigil Spiritual Retribution.
        if eff.operation.iter().any(|o| matches!(o, Operation::BanishTributeSummon)) {
            return self.ss_banish_tribute_options(eff, me, source);
        }
        let mut acc: Vec<Vec<CardRef>> = vec![vec![]];
        let level = |r: &CardRef| self.card_at(*r).and_then(|id| self.card(id)).map_or(0, |c| c.level as i32);
        // With `spell_trap`, only a Spell/Trap Card's effects are kept off
        // (Invincible).
        let spell_trap_source = source.loc != Location::Sigil
            && self.card_at(source).and_then(|id| self.card(id)).is_some_and(|c| c.kind != CardKind::Monster);
        // Cards no card effect can target (Lord of D.).
        let shields: Vec<(PlayerId, CardRef, CardFilter)> = if eff.choose.is_empty() {
            Vec::new()
        } else {
            self.statics()
                .into_iter()
                .filter_map(|(owner, src, s)| match s {
                    Static::NoTarget { filter, by, spell_trap }
                        if players_for(by, owner).contains(&me) && (!spell_trap || spell_trap_source) =>
                    {
                        Some((owner, src, *filter))
                    }
                    _ => None,
                })
                .collect()
        };
        for ch in &eff.choose {
            let mut cands = self.candidates(&ch.filter, me, Some(source));
            if ch.filter.exclude_trigger {
                cands.retain(|&c| Some(c) != trigger_card);
            }
            // Centrifugal Field: a material the destroyed Fusion Monster lists.
            if ch.filter.material_of_trigger {
                cands.retain(|&c| self.fet_listed_material(trigger_card, c));
            }
            // Monsters that can't be Tributed this turn (Mind Control).
            let tributed = eff.cost.iter().any(|o| match o {
                Operation::Tribute { what: Selector::Chosen { name } } => name == &ch.name,
                Operation::Tribute { what: Selector::Targets } => true,
                _ => false,
            });
            if tributed {
                cands.retain(|&c| self.may_be_tributed(c));
            }
            // A cost isn't a target.
            if ch.name != "cost" {
                cands.retain(|&c| !shields.iter().any(|(owner, src, f)| self.matches(f, *owner, c, Some(*src))));
                // Amazoness Scouts: not by monster effects.
                if self.card_at(source).and_then(|id| self.card(id)).is_some_and(|c| c.is_monster()) {
                    cands.retain(|&c| !self.shielded(c));
                }
            }
            // Necrovalley: cards in a locked GY can't be chosen (ygopro's
            // NecroValleyFilter).
            let ignore = ch.filter.ignore_grave_lock || self.card_at(source).is_some_and(|id| self.ignores_grave_lock(id));
            cands.retain(|&c| !self.grave_locked(c, ignore));
            // Where the pick whose Level sets this choice's count is.
            let level_at = ch.count_level_of.as_ref().and_then(|name| {
                let i = eff.choose.iter().position(|c| &c.name == name)?;
                Some(eff.choose[..i].iter().map(|c| c.min).sum::<usize>())
            });
            // Where the pick whose Level the picks must add up to is.
            let sum_at = ch.level_sum_of.as_ref().and_then(|name| {
                let i = eff.choose.iter().position(|c| &c.name == name)?;
                Some(eff.choose[..i].iter().map(|c| c.min).sum::<usize>())
            });
            // Where the pick whose ATK the picks' must not pass is.
            let atk_at = ch.atk_max_of.as_ref().and_then(|name| {
                let i = eff.choose.iter().position(|c| &c.name == name)?;
                Some(eff.choose[..i].iter().map(|c| c.min).sum::<usize>())
            });
            // Where the pick whose Level the picks' must be below is.
            let below_at = ch.level_below_of.as_ref().and_then(|name| {
                let i = eff.choose.iter().position(|c| &c.name == name)?;
                Some(eff.choose[..i].iter().map(|c| c.min).sum::<usize>())
            });
            let mut next = Vec::new();
            'outer: for prefix in &acc {
                let want = ch.level_plus.and_then(|plus| prefix.last().map(|p| level(p) + plus));
                let sum = sum_at.and_then(|at| prefix.get(at)).map(level);
                let atk_max = atk_at
                    .and_then(|at| prefix.get(at))
                    .and_then(|&r| self.card_at(r))
                    .and_then(|id| self.card(id))
                    .map(|c| c.atk);
                let avail: Vec<CardRef> = cands
                    .iter()
                    .copied()
                    .filter(|c| !prefix.contains(c) && want.is_none_or(|w| level(c) == w))
                    .filter(|&c| atk_max.is_none_or(|m| self.atk(c) <= m))
                    .filter(|c| below_at.and_then(|at| prefix.get(at)).is_none_or(|p| level(c) < level(p)))
                    .collect();
                let (lo, hi) = match level_at {
                    Some(at) => {
                        let level = prefix
                            .get(at)
                            .and_then(|&r| self.card_at(r))
                            .and_then(|id| self.card(id))
                            .map_or(0, |c| c.level as usize);
                        if level == 0 {
                            continue;
                        }
                        (level, level)
                    }
                    None if ch.count_tributes => {
                        let n = self.field_card(source).filter(|m| !m.special).map_or(0, |m| m.materials.len());
                        if n == 0 {
                            continue;
                        }
                        (n, n)
                    }
                    // Infernal Flame Emperor: no more than the cards it
                    // could destroy.
                    None => {
                        let hi = match &ch.max_count {
                            Some(f) => ch.max().min(self.candidates(f, me, Some(source)).len()),
                            None => ch.max(),
                        };
                        let free = self.players[me].monsters.iter().filter(|m| m.is_none()).count();
                        (ch.min, if ch.max_free_zones { hi.min(free) } else { hi })
                    }
                };
                for k in lo..=hi.min(avail.len()) {
                    let picks = if ch.ordered { permutations(&avail, k) } else { combinations(&avail, k) };
                    for comb in picks {
                        if sum.is_some_and(|s| comb.iter().map(level).sum::<i32>() != s) {
                            continue;
                        }
                        let mut v = prefix.clone();
                        v.extend(comb);
                        next.push(v);
                        if next.len() >= MAX_OPTIONS {
                            break 'outer;
                        }
                    }
                }
            }
            acc = next;
            if acc.is_empty() {
                return acc;
            }
        }
        acc
    }

    /// Effects that act on cards without choosing them need some card to act
    /// on (lasting effects are worth activating anyway), and costs must be
    /// payable.
    pub(super) fn has_effect(&self, eff: &EffectDecl, me: PlayerId, source: CardRef, trigger_card: Option<CardRef>) -> bool {
        // From the hand, Chain Energy's charge is paid too.
        let hand_cost = if source.loc == Location::Hand { self.hand_cost() } else { 0 };
        let lp = self.players[me].lp - hand_cost;
        let payable = eff.cost.iter().all(|op| match op {
            Operation::PayLp { amount: Amount::Fixed(n) } => lp >= *n,
            Operation::DiscardRandom { count: Amount::Fixed(n), .. } => self.players[me].hand.len() >= *n as usize,
            Operation::Tribute { .. } => self.can_tribute(),
            Operation::Banish { .. } => self.can_banish_from_grave(me),
            // Spell Counters to remove (Breaker, Royal Magical Library).
            Operation::RemoveCounters { what, count: Some(n), .. } => {
                let ctx = Ctx { trigger_card, ..Ctx::new(me, self.card_at(source).unwrap_or_default(), Some(source)) };
                self.counters_on(&self.select(what, &ctx)) >= *n
            }
            _ => true,
        });
        if !payable || self.discard_cost_blocked(eff) {
            return false;
        }
        if eff.is_lasting() {
            return true;
        }
        let tributes = eff.cost.iter().any(|o| matches!(o, Operation::Tribute { .. }));
        let this_id = self.card_at(source);
        // What comes after a summon may act on what it summons (Paladin of
        // White Dragon's Blue-Eyes can't attack): nothing to find yet.
        let summons_at = eff
            .operation
            .iter()
            .position(|op| matches!(op, Operation::SpecialSummon { .. } | Operation::Token { .. }))
            .unwrap_or(usize::MAX);
        eff.operation.iter().enumerate().all(|(i, op)| match op {
            _ if i > summons_at && matches!(op_what(op), Some(Selector::All { .. })) => true,
            // Summoning needs a free zone on the user's side (or one a cost
            // tribute frees), and summoning allowed.
            Operation::SpecialSummon { what, .. } => {
                let id = match what {
                    Selector::This => this_id,
                    _ => None,
                };
                (tributes || self.players[me].free_monster_zone().is_some())
                    && id.map_or(self.may_summon(me, 0, true), |id| self.may_summon(me, id, true))
            }
            Operation::Token { id, to, .. } => players_for(*to, me)
                .into_iter()
                .any(|p| self.players[p].free_monster_zone().is_some() && self.may_summon(p, *id, true)),
            Operation::SummonEquip { .. } => self.players[me].free_monster_zone().is_some() && self.may_summon(me, 0, true),
            Operation::FusionSummon { .. } | Operation::RitualSummon | Operation::RitualSummonExact => self.may_summon(me, 0, true),
            Operation::Tribute { .. } => self.can_tribute(),
            Operation::BecomeEquip { .. } => self.players[me].free_spell_trap_zone().is_some() || source.loc == Location::SpellTrap,
            Operation::TakeControl { .. } => self.players[me].free_monster_zone().is_some(),
            // Ultimate Offering: a monster to summon, one for each of the
            // user's links already on the chain that will summon too.
            Operation::ExtraSummon => {
                let mut options = Vec::new();
                self.summon_actions(me, &mut options);
                let mut monsters: Vec<usize> = options
                    .iter()
                    .filter_map(|a| match a {
                        Action::NormalSummon { hand_idx, .. }
                        | Action::SummonDefense { hand_idx, .. }
                        | Action::SetMonster { hand_idx, .. } => Some(*hand_idx),
                        _ => None,
                    })
                    .collect();
                monsters.dedup();
                let waiting = self
                    .chain
                    .iter()
                    .filter(|l| l.player == me && !l.negated)
                    .filter(|l| {
                        self.link_effect(l).is_some_and(|e| e.operation.iter().any(|o| matches!(o, Operation::ExtraSummon)))
                    })
                    .count();
                monsters.len() > waiting
            }
            // A monster equipped from the hand or GY needs a Spell & Trap Zone.
            Operation::Equip { .. } if matches!(source.loc, Location::Hand | Location::Grave) => {
                self.card_at(source).and_then(|id| self.card(id)).is_none_or(|c| !c.is_monster())
                    || self.players[me].free_spell_trap_zone().is_some()
            }
            _ => match op_what(op) {
                // Burst Breath: what it hits depends on the Tribute, chosen
                // as it is activated (Makiu, the Magical Mist: on the target).
                Some(Selector::All { filter }) if filter.def_max_cost_atk || filter.atk_max_cost_atk || filter.def_max_target_atk => true,
                Some(what @ (Selector::All { .. } | Selector::LowestAtk { .. } | Selector::TriggerCard | Selector::Random { .. })) => {
                    let ctx = Ctx { trigger_card, ..Ctx::new(me, 0, Some(source)) };
                    let picked = self.select(what, &ctx);
                    // "The 1 monster with the lowest ATK" (Fissure) must be
                    // one it can reach: under Normal Barrier there is no 1.
                    // "All" (Dark Hole) may be none, so it still activates.
                    if matches!(what, Selector::LowestAtk { .. }) {
                        let card = this_id.unwrap_or_default();
                        picked.into_iter().any(|r| self.effect_reaches(r, card, me))
                    } else {
                        !picked.is_empty()
                    }
                }
                _ => true,
            },
        })
    }

    pub(super) fn conditions_hold(&self, eff: &EffectDecl, me: PlayerId, this: Option<CardRef>, trigger_card: Option<CardRef>) -> bool {
        eff.condition.iter().all(|c| self.condition_holds(c, me, this, trigger_card, &[]))
            && (eff.script.is_none() || self.script_conditions_hold(eff, me, this, trigger_card))
    }

    pub(super) fn condition_holds(
        &self,
        c: &Condition,
        me: PlayerId,
        this: Option<CardRef>,
        trigger_card: Option<CardRef>,
        declared: &[u32],
    ) -> bool {
        match c {
            Condition::Not { .. }
            | Condition::NoActivationsThisTurn
            | Condition::NotUsedThisTurn
            | Condition::NoSummonsThisTurn => self.ioc_condition(c, me, this, trigger_card, declared),
            Condition::ChainLastTargetsPlayer | Condition::NoSpecialSummonsThisTurn | Condition::DamageTakenAtLeast { .. } => {
                self.tlm_condition(c, me)
            }
            Condition::Count { filter, min, max } => {
                let n = self.candidates(filter, me, this).len();
                n >= *min && max.is_none_or(|m| n <= m)
            }
            Condition::Any { any } => any.iter().any(|c| self.condition_holds(c, me, this, trigger_card, declared)),
            Condition::All { all } => all.iter().all(|c| self.condition_holds(c, me, this, trigger_card, declared)),
            Condition::LpAtMost { who, lp } => players_for(*who, me).iter().all(|&p| self.players[p].lp <= *lp),
            Condition::LpAtLeast { lp } => self.players[me].lp >= *lp,
            Condition::Phase { phases } => phases.contains(&self.phase),
            Condition::StartOfMain1 => self.phase == Phase::Main1 && self.phase_actions == 0 && self.chain.is_empty(),
            Condition::MoreMonsters { by } => {
                self.players[opponent(me)].monster_count() >= self.players[me].monster_count() + by
            }
            Condition::AttackedThisTurn => this.and_then(|t| self.field_card(t)).is_some_and(|m| m.attacks > 0),
            Condition::ChainLastTargetsOne { filter } => self.chain.last().is_some_and(|l| {
                l.player != me
                    && l.card_activation
                    && l.targets.len() == 1
                    && self.card_at(l.targets[0].0) == Some(l.targets[0].1)
                    && self.matches(filter, me, l.targets[0].0, this)
            }),
            Condition::AttackTarget { filter } => match self.attack {
                Some((a, AttackTarget::Monster(z))) => self.matches(filter, me, CardRef::monster(opponent(a.player), z), this),
                _ => false,
            },
            Condition::Declared { decision, value } => declared.get(*decision) == Some(value),
            Condition::FreeZones { min } => self.players[me].free_monster_zones() >= *min,
            Condition::TriggerCard { filter } => trigger_card.is_some_and(|t| self.matches(filter, me, t, this)),
            Condition::HandHas { cards } => {
                let hand = &self.players[me].hand;
                cards.iter().all(|c| hand.contains(c))
            }
            Condition::ChainLast { filter } => {
                self.chain.last().is_some_and(|l| l.player != me && self.card_matches(filter, l.card))
            }
            Condition::ChainLastActivation { filter } => {
                self.chain.last().is_some_and(|l| l.card_activation && self.card_matches(filter, l.card))
            }
            Condition::ChainLastDestroys { filter } => self.chain.last().is_some_and(|l| {
                l.player != me && self.link_destroys(l).iter().any(|&r| self.matches(filter, me, r, this))
            }),
            Condition::AttackTargetIsSelf => match (self.attack, this) {
                (Some((attacker, AttackTarget::Monster(z))), Some(t)) => {
                    t == CardRef::monster(opponent(attacker.player), z)
                }
                _ => false,
            },
            Condition::OpponentsTurn => self.turn_player != me,
            Condition::LpHigher
            | Condition::TriggerAttackedDirectly
            | Condition::TriggerAtkBelowDef
            | Condition::KilledFaceDown
            | Condition::NotFewer { .. } => self.ast_condition(c, me, this, trigger_card),
            Condition::YourTurn => self.turn_player == me,
            Condition::NotInPhase { phases } => !phases.contains(&self.phase),
            Condition::ThisFlipped => this.and_then(|t| self.field_card(t)).is_some_and(|m| m.flipped),
            Condition::MonsterToGraveThisTurn => self.to_grave_turn[me] == Some(self.turn),
            Condition::LpBehind { .. }
            | Condition::SummonedThisTurn { .. }
            | Condition::BattledThisTurn
            | Condition::KilledDefender
            | Condition::SawSpell => self.dcr_condition(c, me, this),
            Condition::Counters { filter, min } => {
                let f = CardFilter { include_self: true, ..filter.clone() };
                self.counters_on(&self.candidates(&f, me, this)) >= *min
            }
            Condition::WouldTakeBattleDamage => self.would_take_battle_damage(me),
            Condition::This { filter } => this.is_some_and(|t| {
                let f = CardFilter { include_self: true, ..filter.clone() };
                self.matches(&f, me, t, Some(t))
            }),
            Condition::ChainLastTargetsOneMonster => self.chain.last().is_some_and(|l| {
                l.targets.len() == 1 && l.targets[0].0.loc == Location::Monster
            }),
            Condition::ChainLastTargetsThis => this.is_some_and(|t| {
                self.chain.last().is_some_and(|l| {
                    l.player != me && l.targets.iter().any(|&(r, id)| r == t && self.card_at(t) == Some(id))
                })
            }),
            Condition::Battling { filter } => match self.attack {
                Some((a, AttackTarget::Monster(z))) => {
                    let d = CardRef::monster(opponent(a.player), z);
                    let mine = if a.player == me { a } else { d };
                    self.card_at(a).is_some()
                        && self.card_at(d).is_some()
                        && self.matches(&CardFilter { include_self: true, ..filter.clone() }, me, mine, this)
                }
                _ => false,
            },
            Condition::BattleDamageAtLeast { min } => {
                self.battle_outcome().is_some_and(|o| o.damage[me].is_some_and(|(_, n)| n >= *min))
            }
            Condition::ChainLastSummons => self.chain.last().and_then(|l| self.link_effect(l)).is_some_and(|e| {
                e.operation.iter().any(|o| matches!(o, Operation::SpecialSummon { .. } | Operation::FusionSummon { .. }))
            }),
            // Only in an `if` (it needs the operation before).
            Condition::LastIs { .. } => false,
            Condition::AttackerWeakerThanDefender => match self.attack {
                Some((attacker, AttackTarget::Monster(z))) if attacker.player != me => {
                    let d = CardRef::monster(me, z);
                    self.field_card(d).is_some_and(|m| !m.position.is_attack()) && self.atk(attacker) < self.def(d)
                }
                _ => false,
            },
            Condition::TributeSummoned { min } => this.and_then(|t| self.field_card(t)).is_some_and(|m| m.tributes >= *min),
            Condition::ChainLastDiscards { who } => self.chain.last().is_some_and(|l| {
                l.player != me && players_for(*who, me).iter().any(|&p| self.link_discards(l, p))
            }),
            Condition::ChainLastDamages { who } => self.chain.last().is_some_and(|l| {
                players_for(*who, me).iter().any(|&p| self.link_damages(l, p))
            }),
            Condition::NormalSummonUnused => !self.players[me].normal_summoned_this_turn,
            Condition::KilledThisTurn | Condition::SummonedBy { .. } | Condition::ChainLastDraws => {
                self.sod_condition(c, me, this)
            }
            Condition::EquipLost { .. } => self.rds_condition(c, me, this),
            Condition::TriggerIsThis | Condition::DirectHitLastTurn => self.fet_condition(c, this, trigger_card),
            Condition::YouDeclaredAttack => self.players[me].attacks_declared > 0,
            Condition::TriggerKilled { filter } => self.sigb_trigger_killed(filter, me, trigger_card),
            Condition::TriggerKilledMarked => self.sigb_trigger_killed_marked(this, trigger_card),
            Condition::TriggerCanEquip { filter } => self.sigf_trigger_can_equip(filter, me, this, trigger_card),
            Condition::TriggerLeft { filter } => self.sigf_trigger_left(filter, me, trigger_card),
            Condition::TriggerUnionEquippable => self.sigf_trigger_union_equippable(me, trigger_card),
            Condition::SameLevel { .. } | Condition::FirstTurn | Condition::FirstLpPayment => self.phs_condition(c, me, this),
            Condition::Names { .. } => self.arc_condition(c, me, this),
        }
    }

    /// Whether a chain link's operations would make `p` discard.
    pub(super) fn link_discards(&self, l: &Link, p: PlayerId) -> bool {
        fn walk(ops: &[Operation], l: &Link, p: PlayerId) -> bool {
            ops.iter().any(|op| match op {
                Operation::DiscardRandom { to, .. } => players_for(*to, l.player).contains(&p),
                Operation::Discard { what: Selector::All { filter } | Selector::Random { filter, .. } } => {
                    filter.zone.contains(&Zone::Hand) && players_for(filter.controller, l.player).contains(&p)
                }
                Operation::Discard { .. } => l.targets.iter().any(|(r, _)| r.loc == Location::Hand && r.player == p),
                // A pick from the hand that is then discarded.
                Operation::Pick { filter, .. } => {
                    filter.zone.contains(&Zone::Hand)
                        && players_for(filter.controller, l.player).contains(&p)
                        && ops.iter().any(|o| matches!(o, Operation::Discard { .. }))
                }
                Operation::If { then, otherwise, .. }
                | Operation::IfDone { then, otherwise }
                | Operation::Coin { then, otherwise, .. }
                | Operation::Chance { then, otherwise, .. }
                | Operation::Call { then, otherwise, .. } => walk(then, l, p) || walk(otherwise, l, p),
                _ => false,
            })
        }
        self.link_effect(l).is_some_and(|e| walk(&e.operation, l, p))
    }

    /// Whether a chain link's operations would inflict damage to `p`.
    pub(super) fn link_damages(&self, l: &Link, p: PlayerId) -> bool {
        fn walk(ops: &[Operation], l: &Link, p: PlayerId) -> bool {
            ops.iter().any(|op| match op {
                Operation::Damage { to, .. } => players_for(*to, l.player).contains(&p),
                Operation::DamageController { .. } => l.targets.iter().any(|(r, _)| r.player == p),
                Operation::Destroy { damage_half_atk: true, damage_to, .. } => {
                    damage_to.map_or(vec![l.player], |c| players_for(c, l.player)).contains(&p)
                }
                Operation::If { then, otherwise, .. }
                | Operation::IfDone { then, otherwise }
                | Operation::Coin { then, otherwise, .. }
                | Operation::Chance { then, otherwise, .. }
                | Operation::Call { then, otherwise, .. } => walk(then, l, p) || walk(otherwise, l, p),
                _ => false,
            })
        }
        self.link_effect(l).is_some_and(|e| walk(&e.operation, l, p))
    }

    /// The cards a chain link's destroy operations would destroy now.
    pub(super) fn link_destroys(&self, l: &Link) -> Vec<CardRef> {
        let Some(eff) = self.link_effect(l) else { return Vec::new() };
        let refs: Vec<CardRef> = l.targets.iter().map(|(r, _)| *r).collect();
        let chosen = eff.split(&refs).into_iter().map(|(n, v)| (n.to_string(), v.to_vec())).collect();
        let ctx = Ctx { chosen, trigger_card: l.trigger_card, ..Ctx::new(l.player, l.card, Some(l.source)) };
        let mut out = Vec::new();
        for op in &eff.operation {
            if let Operation::Destroy { what, .. } = op {
                out.extend(self.select(what, &ctx));
            }
        }
        out
    }
}
