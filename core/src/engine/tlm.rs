//! The Lost Millennium to Duelist Pack 2 (2005-2006, the opponent cards in
//! partial sets): the engine features their cards need (Trap Monsters,
//! lasting original stats, Yu-Jo Friendship's handshake, Exchange of the
//! Spirit, Judgment of the Pharaoh, Damage Condenser ...), kept apart from
//! the rest of the engine, which calls these hooks. The later partial sets'
//! cards too: Van'Dalgyon the Dark Dragon Lord, Trap of Darkness, Union
//! Attack, Lucky Chance, Proton Blast, the Tikis ...

use super::*;
use super::ops::OpFlow;

/// What these cards keep track of during a duel.
#[derive(Debug, Clone, Default)]
pub(super) struct TlmState {
    /// The turn each player can't Normal Summon, Set, Flip Summon or
    /// Special Summon in (Judgment of the Pharaoh).
    no_monsters: [Option<u32>; 2],
    /// The battle damage each player took last (Damage Condenser).
    damage_taken: [i32; 2],
    /// Monsters that can't be destroyed by card effects this turn: (the
    /// user, which, the turn) (Aegis of the Ocean Dragon Lord).
    effect_safe: Vec<(PlayerId, CardFilter, u32)>,
    /// The coins tossed by the chain link resolving now: (its index, the
    /// results of each toss) (Lucky Chance, Proton Blast).
    tossed: Vec<(usize, Vec<bool>)>,
    /// Lucky Chance's call for the link resolving now: (its index, the
    /// Lucky Chance's controller, the call once made).
    lucky: Option<(usize, PlayerId, Option<bool>)>,
    /// The Lucky Chances used in this chain.
    lucky_used: Vec<CardRef>,
    /// Monsters that inflict no battle damage to their controller's
    /// opponent: (where, which, the turn) (Union Attack).
    no_damage_from: Vec<(CardRef, CardId, u32)>,
    /// Chain links whose effect is applied to the other player (Mystical
    /// Refpanel); cleared when the chain resolves.
    reflected: Vec<usize>,
    /// The turn each player last Special Summoned a monster in (Card of
    /// Demise).
    special_turn: [Option<u32>; 2],
    /// The turn each player can't Special Summon in (Card of Demise).
    no_special_turn: [Option<u32>; 2],
}

impl Duel {
    /// Whether the card at `r` is a Trap Card Special Summoned as a monster
    /// (Embodiment of Apophis): on the field, it is a monster too.
    pub(super) fn trap_monster_at(&self, r: CardRef) -> bool {
        r.loc == Location::Monster
            && self.field_card(r).is_some_and(|m| m.token_stats.is_some() && m.as_normal.is_none())
            && self.card_at(r).and_then(|id| self.card(id)).is_some_and(|c| !c.is_monster())
    }

    /// The name of the Trap Card at `r` Special Summoned as a Normal Monster
    /// that isn't a Trap (Tiki Peace), face-up or not.
    pub(super) fn tlm_as_normal(&self, r: CardRef) -> Option<CardId> {
        if r.loc != Location::Monster {
            return None;
        }
        self.field_card(r).and_then(|m| m.as_normal)
    }

    /// `player`'s Trap Monster `card` (owned by `owner`) was destroyed and
    /// would go to the GY: Set it in their Spell & Trap Zone instead, if it
    /// was the opponent's card (by battle or card effect) and they have a
    /// face-up Tiki Soul monster (`SetsDestroyedTrapMonsters`) and a free
    /// zone.
    pub(super) fn tlm_set_instead(&mut self, player: PlayerId, owner: PlayerId, card: CardId, ev: &mut Vec<Event>) -> bool {
        let by_opponent = self.by_battle || self.effect_player.or(self.acting) == Some(opponent(player));
        if owner != player || !by_opponent {
            return false;
        }
        let soul = (0..MONSTER_ZONES).map(|z| CardRef::monster(player, z)).any(|o| {
            self.trap_monster_at(o)
                && self.field_card(o).is_some_and(|m| m.position.is_face_up())
                && self.card_at(o).and_then(|id| self.card(id)).is_some_and(|c| {
                    c.effects.iter().any(|e| e.statics.contains(&Static::SetsDestroyedTrapMonsters))
                })
        });
        let Some(zone) = self.players[player].free_spell_trap_zone().filter(|_| soul) else { return false };
        self.players[player].spell_traps[zone] = Some(FieldCard::new(card, Position::FaceDownDefense, self.turn));
        ev.push(Event::SetSpellTrap { player, zone, card, field: false });
        true
    }

    /// The original ATK and DEF effects give the face-up monster at `r`
    /// (The Wicked Eraser, The Wicked Avatar).
    pub(super) fn tlm_base_stats(&self, r: CardRef) -> Option<(i32, i32)> {
        if r.loc != Location::Monster || !self.field_card(r).is_some_and(|m| m.position.is_face_up()) {
            return None;
        }
        self.own_statics(r).into_iter().find_map(|s| match s {
            Static::StatsPer { per, each } => {
                let n = self.candidates(&per, r.player, Some(r)).len() as i32 * each;
                Some((n, n))
            }
            Static::AboveTopAtk { by } => {
                let top = (0..2)
                    .flat_map(|p| (0..MONSTER_ZONES).map(move |z| CardRef::monster(p, z)))
                    .filter(|&o| o != r && self.field_card(o).is_some_and(|m| m.position.is_face_up()))
                    .filter(|&o| !self.own_statics(o).iter().any(|s| matches!(s, Static::AboveTopAtk { .. })))
                    .map(|o| self.atk(o))
                    .max()
                    .unwrap_or(0);
                Some((top + by, top + by))
            }
            _ => None,
        })
    }

    /// Whether the monster at `r` has its ATK and DEF halved by another
    /// face-up monster (The Wicked Dreadroot).
    pub(super) fn tlm_halved(&self, r: CardRef) -> bool {
        r.loc == Location::Monster
            && self.any_own_static(|s| *s == Static::HalveOthers)
            && (0..2).flat_map(|p| (0..MONSTER_ZONES).map(move |z| CardRef::monster(p, z))).any(|o| {
                o != r
                    && self.field_card(o).is_some_and(|m| m.position.is_face_up())
                    && self.own_statics(o).contains(&Static::HalveOthers)
            })
    }

    /// The monsters matching `filter` (seen from `p`) can't be destroyed by
    /// card effects this turn.
    pub(super) fn tlm_effect_safe(&mut self, p: PlayerId, filter: CardFilter) {
        let turn = self.turn;
        self.tlm.effect_safe.retain(|(_, _, t)| *t == turn);
        self.tlm.effect_safe.push((p, filter, turn));
    }

    /// Whether the card at `r` can't be destroyed by card effects now.
    pub(super) fn tlm_effect_proof(&self, r: CardRef) -> bool {
        self.tlm.effect_safe.iter().any(|(p, f, t)| *t == self.turn && self.matches(f, *p, r, None))
    }

    /// Whether a face-up card of `p`'s lets them Special Summon no Fusion
    /// Monsters (The Seal of Orichalcos).
    pub(super) fn tlm_no_extra_deck(&self, p: PlayerId, id: CardId) -> bool {
        self.card(id).is_some_and(|c| c.subtypes.contains(&Subtype::Fusion))
            && self.any_static(|q, _, s| q == p && *s == Static::NoExtraDeckSummons)
    }

    /// Whether `p` can activate Trap Cards the turn they were Set (Temple
    /// of the Kings).
    pub(super) fn tlm_traps_the_turn_set(&self, p: PlayerId) -> bool {
        self.any_static(|q, _, s| q == p && *s == Static::TrapsTheTurnSet)
    }

    /// After a battle: an opponent's monster that battled a Trap Monster is
    /// destroyed while its controller has another Trap Monster with
    /// `TrapMonstersDestroyFoes` (Tiki Curse).
    pub(super) fn tlm_battled(&mut self, attacker: usize, target: AttackTarget, ev: &mut Vec<Event>) {
        let AttackTarget::Monster(z) = target else { return };
        let (tp, op) = (self.turn_player, opponent(self.turn_player));
        let (a, d) = (CardRef::monster(tp, attacker), CardRef::monster(op, z));
        for (mine, foe) in [(a, d), (d, a)] {
            if !self.trap_monster_at(mine) || self.card_at(foe).is_none() {
                continue;
            }
            let backed = (0..MONSTER_ZONES).map(|i| CardRef::monster(mine.player, i)).any(|o| {
                o != mine
                    && self.trap_monster_at(o)
                    && self.field_card(o).is_some_and(|m| m.position.is_face_up())
                    && !self.negated_at(o)
                    && self.card_at(o).and_then(|id| self.card(id)).is_some_and(|c| {
                        c.effects.iter().any(|e| e.statics.contains(&Static::TrapMonstersDestroyFoes))
                    })
            });
            if backed {
                self.destroy(foe, ev);
            }
        }
    }

    /// The original DEF of the monster at `r` (Unity).
    pub(super) fn tlm_base_def(&self, r: CardRef) -> i32 {
        let Some(m) = self.field_card(r) else { return 0 };
        if let Some((_, d)) = m.base_stats {
            return d;
        }
        m.token_stats.as_ref().map_or_else(|| self.card(m.card).map_or(0, |c| c.def.max(0)), |t| t.def)
    }

    /// Whether `p` can't Summon or Set monsters now (Judgment of the
    /// Pharaoh).
    pub(super) fn tlm_no_monsters(&self, p: PlayerId) -> bool {
        self.tlm.no_monsters[p] == Some(self.turn)
    }

    /// `to` took `amount` battle damage.
    pub(super) fn tlm_battle_damage(&mut self, to: PlayerId, amount: i32) {
        self.tlm.damage_taken[to] = amount;
        self.happen(EventKind::BattleDamage, to, None);
    }

    /// The parts of a filter these cards added (see `CardFilter`), for the
    /// card at `r` seen from `me`.
    pub(super) fn tlm_matches(&self, f: &CardFilter, me: PlayerId, r: CardRef) -> bool {
        // Tiki Peace: a Normal Monster that isn't a Trap, by its new name.
        if let Some(name) = self.tlm_as_normal(r) {
            if matches!(f.kind, Some(CardKind::Spell | CardKind::Trap)) || f.kind_not == Some(CardKind::Monster) {
                return false;
            }
            if (!f.ids.is_empty() && !f.ids.contains(&name)) || f.ids_not.contains(&name) {
                return false;
            }
        }
        if f.lowest_atk {
            let up = |o: CardRef| self.field_card(o).is_some_and(|m| m.position.is_face_up());
            if r.loc != Location::Monster || !up(r) {
                return false;
            }
            let atk = self.atk(r);
            if (0..MONSTER_ZONES).map(|z| CardRef::monster(r.player, z)).any(|o| o != r && up(o) && self.atk(o) < atk) {
                return false;
            }
        }
        if let Some(n) = f.tributes_max
            && self.field_card(r).is_none_or(|m| m.special || m.materials.len() > n as usize)
        {
            return false;
        }
        if f.same_race_on_field {
            let race = self.race_of(r);
            let shared = (0..2).flat_map(|p| (0..MONSTER_ZONES).map(move |z| CardRef::monster(p, z))).any(|o| {
                o != r && self.field_card(o).is_some_and(|m| m.position.is_face_up()) && race.is_some() && self.race_of(o) == race
            });
            if !shared {
                return false;
            }
        }
        if f.trap_usable_now && !self.tlm_trap_usable(me, r) {
            return false;
        }
        if !f.summoned_by.is_empty() && !self.summoned_by_of(r).is_some_and(|by| f.summoned_by.contains(&by)) {
            return false;
        }
        if f.atk_max_damage_taken {
            let atk = if self.field_card(r).is_some() {
                self.atk(r)
            } else {
                self.card_at(r).and_then(|id| self.card(id)).map_or(0, |c| c.atk)
            };
            if atk > self.tlm.damage_taken[me] {
                return false;
            }
        }
        true
    }

    /// Toss `n` coins for `me`'s effect (chain link `link`); `again`: the
    /// toss before is redone (Second Coin Toss, Let's Go Gambling). With 2
    /// or more coins, a Proton Blast in `me`'s GY is banished to make every
    /// result heads. Each coin is weighted as `toss_coin` weights it.
    /// Coins whose results were chosen (Rogue sigil Divine Gambler), kept
    /// for the link as tossed ones are.
    pub(super) fn tlm_chosen_toss(&mut self, results: &[bool], link: Option<usize>) {
        if let Some(i) = link {
            self.tlm.tossed.push((i, results.to_vec()));
        }
    }

    pub(super) fn tlm_toss(&mut self, me: PlayerId, n: u32, link: Option<usize>, again: bool, ev: &mut Vec<Event>) -> Vec<bool> {
        let heads = n >= 2 && link.is_some() && self.tlm_banish_for_heads(me, ev);
        let results: Vec<bool> = if heads { vec![true; n as usize] } else { (0..n).map(|_| self.toss_coin(me)).collect() };
        if let Some(i) = link {
            if again && self.tlm.tossed.last().is_some_and(|(l, _)| *l == i) {
                self.tlm.tossed.pop();
            }
            self.tlm.tossed.push((i, results.clone()));
        }
        results
    }

    /// Banish a card with `AllHeadsFromGrave` from `p`'s GY, if there is
    /// one (Proton Blast).
    fn tlm_banish_for_heads(&mut self, p: PlayerId, ev: &mut Vec<Event>) -> bool {
        if !self.can_banish_from_grave(p) {
            return false;
        }
        let found = self.players[p].graveyard.iter().position(|&id| {
            self.card(id).is_some_and(|c| c.effects.iter().any(|e| e.statics.contains(&Static::AllHeadsFromGrave)))
        });
        let Some(i) = found else { return false };
        let Some((card, _, owner)) = self.take(CardRef::grave(p, i), ev) else { return false };
        self.players[owner].banished.push(card);
        ev.push(Event::Banished { player: p, card, by: p });
        self.ioc_banished(owner, card);
        true
    }

    /// Whether a Lucky Chance call is waiting or was just made for the
    /// link resolving now (the chain was announced already).
    pub(super) fn tlm_calling(&self) -> bool {
        self.tlm.lucky.is_some()
    }

    /// Before chain link `i` resolves: if it is a monster effect that
    /// tosses one coin, the controller of a face-up Lucky Chance not used
    /// in this chain calls it too. Whether that call is now awaited.
    pub(super) fn tlm_lucky_call(&mut self, link: &Link, eff: &EffectDecl, i: usize) -> bool {
        if self.tlm.lucky.is_some()
            || link.source.loc == Location::Sigil
            || !self.card(link.card).is_some_and(|c| c.is_monster())
            || coins_tossed(&eff.operation) != Some(1)
        {
            return false;
        }
        let used = &self.tlm.lucky_used;
        let Some((p, src)) = self
            .statics()
            .into_iter()
            .find_map(|(p, src, s)| (s == Static::CallsMonsterCoins && !used.contains(&src)).then_some((p, src)))
        else {
            return false;
        };
        self.tlm.lucky_used.push(src);
        self.tlm.lucky = Some((i, p, None));
        self.calling = Some(p);
        true
    }

    /// A coin was called: whether it was Lucky Chance's call.
    pub(super) fn tlm_lucky_called(&mut self, heads: bool) -> bool {
        match &mut self.tlm.lucky {
            Some((_, _, call @ None)) => {
                *call = Some(heads);
                true
            }
            _ => false,
        }
    }

    /// Chain link `at` resolved: Lucky Chance's right call draws a card,
    /// and a face-up Proton Blast applies its effect for the heads, at once.
    pub(super) fn tlm_link_resolved(&mut self, at: Option<usize>, ev: &mut Vec<Event>) {
        let tosses: Vec<Vec<bool>> =
            std::mem::take(&mut self.tlm.tossed).into_iter().filter(|(l, _)| Some(*l) == at).map(|(_, r)| r).collect();
        let Some(i) = at else { return };
        if let Some((l, p, Some(call))) = self.tlm.lucky.take()
            && l == i
            && tosses.last().and_then(|r| r.first()) == Some(&call)
        {
            self.draw(p, ev);
        }
        let heads = tosses.iter().flatten().filter(|&&h| h).count();
        if heads == 0 {
            return;
        }
        // Proton Blast: once per turn, its effect resolves next.
        let turn = self.turn;
        for p in [self.turn_player, opponent(self.turn_player)] {
            for z in 0..SPELL_TRAP_ZONES {
                let r = CardRef::spell_trap(p, z);
                let Some(f) = self.field_card(r).filter(|f| f.position.is_face_up() && f.used_turn != Some(turn)) else { continue };
                let card = f.card;
                let Some(effect) =
                    self.card(card).and_then(|c| c.effects.iter().position(|e| e.trigger == Trigger::CoinsResolved))
                else {
                    continue;
                };
                if self.negated_at(r) {
                    continue;
                }
                if let Some(f) = self.field_card_mut(r) {
                    f.used_turn = Some(turn);
                }
                self.chain.push(Link {
                    player: p,
                    source: r,
                    card,
                    trigger: Trigger::CoinsResolved,
                    targets: Vec::new(),
                    trigger_card: None,
                    trigger_id: None,
                    answers: None,
                    negated: false,
                    protects: Vec::new(),
                    cost_atk: 0,
                    card_activation: false,
                    call: None,
                    declared: Vec::new(),
                    event_count: heads,
                    forced: None,
                    effect,
                });
            }
        }
    }

    /// The activation effect of the Normal Trap at `r` (in `me`'s GY) that
    /// could be applied now, its cost aside (Trap of Darkness): one used
    /// in the open, with no declarations, whose conditions hold and whose
    /// choices can be made.
    fn tlm_grave_trap_effect(&self, me: PlayerId, r: CardRef) -> Option<EffectDecl> {
        let card = self.card_at(r).and_then(|id| self.card(id))?;
        if card.kind != CardKind::Trap || !card.subtypes.is_empty() {
            return None;
        }
        let eff = card.effects.iter().find(|e| e.trigger == Trigger::Quick && !e.on_field)?;
        if !eff.declare.is_empty() || eff.operation.iter().any(|o| matches!(o, Operation::UseGraveTrap { .. })) {
            return None;
        }
        let eff = EffectDecl { cost: Vec::new(), ..eff.clone() };
        (!self.target_options(&eff, me, r, None).is_empty()).then_some(eff)
    }

    fn tlm_trap_usable(&self, me: PlayerId, r: CardRef) -> bool {
        r.loc == Location::Grave && self.tlm_grave_trap_effect(me, r).is_some()
    }

    /// `me`'s card `by` negated the activation of chain link `l`: if `by`
    /// is a Counter Trap Card and `l` the opponent's, the cards in `me`'s
    /// hand waiting for that may start (Van'Dalgyon the Dark Dragon Lord),
    /// with what was negated as the event count (see `CounterNegated`).
    pub(super) fn tlm_counter_negated(&mut self, me: PlayerId, by: CardId, l: &Link) {
        let counter = self.card(by).is_some_and(|c| c.kind == CardKind::Trap && c.subtypes.contains(&Subtype::Counter));
        if !counter || l.player == me || self.in_damage_calc {
            return;
        }
        let kind = match self.card(l.card).map(|c| c.kind) {
            Some(CardKind::Spell) if l.card_activation => 1,
            Some(CardKind::Trap) if l.card_activation => 2,
            Some(CardKind::Monster) => 4,
            _ => return,
        };
        let trigger = Trigger::CounterNegated;
        let hand = self.players[me].hand.clone();
        for (i, c) in hand.into_iter().enumerate() {
            if self.effect(c, trigger).is_some() {
                self.spawned.push(Todo::Effect(Pending {
                    player: me,
                    source: CardRef::hand(me, i),
                    card: c,
                    trigger,
                    trigger_card: None,
                    trigger_id: None,
                    event_count: kind,
                }));
            }
        }
    }

    /// The chain resolved: Lucky Chance can be used again.
    pub(super) fn tlm_chain_resolved(&mut self) {
        self.tlm.lucky_used.clear();
        self.tlm.lucky = None;
        self.tlm.reflected.clear();
    }

    /// Whether chain link `i`'s effect is applied to the other player
    /// (Mystical Refpanel).
    pub(super) fn tlm_reflected(&self, i: usize) -> bool {
        self.tlm.reflected.contains(&i)
    }

    /// A monster was summoned at `r`: a Special Summon is noted (Card of
    /// Demise).
    pub(super) fn tlm_on_summoned(&mut self, r: CardRef) {
        if self.field_card(r).is_some_and(|m| m.special) {
            self.tlm.special_turn[r.player] = Some(self.turn);
        }
    }

    /// Whether `p` can't Special Summon this turn (Card of Demise).
    pub(super) fn tlm_no_special(&self, p: PlayerId) -> bool {
        self.tlm.no_special_turn[p] == Some(self.turn)
    }

    /// Swift Gaia the Fierce Knight: `card`, the only card in `p`'s hand,
    /// can be Normal Summoned without Tributing.
    pub(super) fn tlm_no_tribute_alone(&self, p: PlayerId, card: &CardData) -> bool {
        self.players[p].hand.len() == 1
            && card.effects.iter().flat_map(|e| e.statics.iter()).any(|s| *s == Static::NoTributeIfAlone)
    }

    pub(super) fn tlm_condition(&self, c: &Condition, me: PlayerId) -> bool {
        match c {
            Condition::ChainLastTargetsPlayer => self.chain.last().is_some_and(|l| self.link_targets_player(l)),
            Condition::NoSpecialSummonsThisTurn => self.tlm.special_turn[me] != Some(self.turn),
            Condition::DamageTakenAtLeast { min } => self.tlm.damage_taken[me] >= *min,
            _ => false,
        }
    }

    /// Whether a chain link is a Spell Card's activation that targets 1
    /// player (`player_target`, from EDOPro's EFFECT_FLAG_PLAYER_TARGET:
    /// Ookazi, Dian Keto, Pot of Greed; not Tremendous Fire, which burns
    /// both).
    fn link_targets_player(&self, l: &Link) -> bool {
        l.card_activation
            && self.card(l.card).is_some_and(|c| c.kind == CardKind::Spell)
            && self.link_effect(l).is_some_and(|e| e.player_target)
    }

    /// Whether the monster `card` at `by` inflicts no battle damage to `to`
    /// (Union Attack).
    pub(super) fn tlm_no_damage_from(&self, by: CardRef, card: CardId, to: PlayerId) -> bool {
        by.player != to && self.tlm.no_damage_from.iter().any(|&(r, c, t)| r == by && c == card && t == self.turn)
    }

    pub(super) fn tlm_op(&mut self, op: &Operation, ctx: &mut Ctx, picked: Vec<CardRef>, ev: &mut Vec<Event>) -> OpFlow {
        let me = ctx.me;
        match op {
            Operation::SetBaseStats { atk, def, .. } => {
                let stats = (self.amount(atk, ctx), self.amount(def, ctx));
                let mut n = 0;
                for r in picked.into_iter().filter(|r| r.loc == Location::Monster) {
                    if let Some(m) = self.field_card_mut(r) {
                        m.base_stats = Some(stats);
                        n += 1;
                    }
                }
                return OpFlow::Next(n);
            }
            Operation::ResetBoosts { .. } => {
                for r in picked {
                    if let Some(m) = self.field_card_mut(r).filter(|_| r.loc == Location::Monster) {
                        m.boosts.retain(|b| b.until.is_some());
                    }
                }
            }
            Operation::TrapMonster { atk, def, level, race, attribute, defense, no_attack, declared } => {
                // Swamp Mirrorer: the declared Type, then Attribute.
                let (race, attribute) = if *declared {
                    let race = ctx.declared.first().and_then(|&v| RACES.get(v as usize)).map_or_else(|| race.clone(), |r| r.to_string());
                    let attr =
                        ctx.declared.get(1).and_then(|&v| ATTRIBUTES.get(v as usize)).map_or_else(|| attribute.clone(), |a| a.to_string());
                    (race, attr)
                } else {
                    (race.clone(), attribute.clone())
                };
                let Some(from) = self.locate_this(ctx).filter(|r| r.loc == Location::SpellTrap) else {
                    return OpFlow::Next(0);
                };
                // Shield Breaker, amplified: not in Defense Position.
                if !self.may_summon(me, ctx.card, true) || (*defense && self.defense_summons_barred(me)) {
                    return OpFlow::Next(0);
                }
                let Some(zone) = self.players[me].free_monster_zone() else { return OpFlow::Next(0) };
                let Some((card, _, owner)) = self.take(from, ev) else { return OpFlow::Next(0) };
                let pos = if *defense { Position::FaceUpDefense } else { Position::FaceUpAttack };
                let r = self.place_special(me, zone, card, true, owner, pos, ev);
                if let Some(m) = self.field_card_mut(r) {
                    if *no_attack {
                        m.no_attack_until = Some(u32::MAX);
                    }
                    m.token_stats = Some(TokenStats {
                        atk: *atk,
                        def: *def,
                        level: *level,
                        race: Some(race),
                        attribute: Some(attribute),
                    });
                }
                self.spawn_summon_window(r);
                self.spawn_trigger(r, card, Trigger::SpecialSummoned, None);
                ctx.summoned.push(r);
            }
            Operation::TrapAsNormal { atk, def, level, race, attribute, .. } => {
                let traps: Vec<CardRef> = picked
                    .into_iter()
                    .filter(|r| matches!(r.loc, Location::Grave | Location::Banished) && r.player == me)
                    .collect();
                let mut n = 0;
                let mut revived = false;
                for (from, card, _, owner) in self.take_all(&traps, ev) {
                    let Some(zone) = self.players[me].free_monster_zone().filter(|_| self.may_summon(me, card, true)) else {
                        // No room: it stays where it was.
                        match from.loc {
                            Location::Grave => self.players[owner].graveyard.push(card),
                            _ => self.players[owner].banished.push(card),
                        }
                        continue;
                    };
                    revived |= from.loc == Location::Grave;
                    let r = self.place_special(me, zone, card, false, owner, Position::FaceUpAttack, ev);
                    if let Some(m) = self.field_card_mut(r) {
                        m.token_stats = Some(TokenStats {
                            atk: *atk,
                            def: *def,
                            level: *level,
                            race: Some(race.clone()),
                            attribute: Some(attribute.clone()),
                        });
                        m.as_normal = Some(ctx.card);
                    }
                    self.spawn_summon_window(r);
                    self.spawn_trigger(r, card, Trigger::SpecialSummoned, None);
                    ctx.summoned.push(r);
                    n += 1;
                }
                if revived {
                    self.spawn_revived(me);
                }
                return OpFlow::Next(n);
            }
            Operation::AverageLp => {
                let lp = (self.players[0].lp + self.players[1].lp) / 2;
                for p in 0..2 {
                    let from = self.players[p].lp;
                    if from != lp {
                        self.players[p].lp = lp;
                        ev.push(Event::LpChanged { player: p, delta: lp - from, lp, battle: false });
                    }
                }
            }
            Operation::SwapDeckAndGrave { to } => {
                let order: Vec<PlayerId> = if self.turn_player == me { vec![me, opponent(me)] } else { vec![opponent(me), me] };
                for p in order.into_iter().filter(|p| players_for(*to, me).contains(p)) {
                    let pl = &mut self.players[p];
                    std::mem::swap(&mut pl.deck, &mut pl.graveyard);
                    pl.grave_marks.clear();
                    self.shuffle_deck(p);
                    ev.push(Event::DeckShuffled { player: p });
                }
            }
            Operation::NoMonstersThisTurn { to } => {
                for p in players_for(*to, me) {
                    self.tlm.no_monsters[p] = Some(self.turn);
                }
            }
            Operation::LevelUp { by, .. } => {
                let mut n = 0;
                for r in picked.into_iter().filter(|r| r.loc == Location::Monster) {
                    if let Some(m) = self.field_card_mut(r).filter(|m| m.position.is_face_up()) {
                        m.level_plus += by;
                        n += 1;
                    }
                }
                return OpFlow::Next(n);
            }
            Operation::NoAttackForGood { .. } => {
                let mut n = 0;
                for r in picked.into_iter().filter(|r| r.loc == Location::Monster) {
                    if let Some(m) = self.field_card_mut(r) {
                        m.no_attack_until = Some(u32::MAX);
                        n += 1;
                    }
                }
                return OpFlow::Next(n);
            }
            Operation::ReturnToOwners => {
                let mut n = 0;
                for p in 0..2 {
                    for z in 0..MONSTER_ZONES {
                        let r = CardRef::monster(p, z);
                        if let Some(o) = self.field_card(r).and_then(|m| m.owner).filter(|&o| o != p)
                            && self.move_control(r, o, false, ev).is_some()
                        {
                            n += 1;
                        }
                    }
                }
                return OpFlow::Next(n);
            }
            Operation::IfHeads { min, then } => {
                if ctx.event_count >= *min as usize {
                    self.run_ops(then, ctx, ev);
                }
                return OpFlow::Skip;
            }
            Operation::EquipTaking { what, to } => {
                return OpFlow::Next(usize::from(self.tlm_equip_taking(what, to, ctx, ev)));
            }
            Operation::PerNegatedKind { spell, trap, monster } => {
                let ops: Vec<Operation> = [(1, spell), (2, trap), (4, monster)]
                    .into_iter()
                    .filter(|(bit, _)| ctx.event_count & bit != 0)
                    .flat_map(|(_, ops)| ops.iter().cloned())
                    .collect();
                self.run_ops(&ops, ctx, ev);
                return OpFlow::Skip;
            }
            Operation::UseGraveTrap { what } => {
                let Some(&from) = picked.first().filter(|r| r.loc == Location::Grave) else { return OpFlow::Next(0) };
                let Some(eff) = self.tlm_grave_trap_effect(me, from) else { return OpFlow::Next(0) };
                // Banished first, while it is where it was chosen (the
                // effect it lends may move other cards in the GY).
                self.run_ops_inner(&[Operation::Banish { what: what.clone() }], ctx, ev);
                // Its activation's effect, its choices made as it resolves.
                let mut sub: Vec<Operation> = eff
                    .choose
                    .iter()
                    .map(|ch| Operation::Pick {
                        name: ch.name.clone(),
                        by: Controller::You,
                        filter: ch.filter.clone(),
                        count: Amount::Fixed(ch.min.max(1) as i32),
                        good: true,
                        prompt: ch.prompt.clone(),
                        up_to: ch.min == 0,
                        among: None,
                        all_if_fit: false,
                        at_least: 0,
                    })
                    .collect();
                sub.extend(eff.operation.iter().cloned());
                let mut inner = Ctx { zone_ref: ctx.zone_ref, ..Ctx::new(me, ctx.card, ctx.this) };
                self.run_ops_inner(&sub, &mut inner, ev);
            }
            Operation::BoostBySumAtk { of, lasts, .. } => {
                let n: i32 = self
                    .select(of, ctx)
                    .into_iter()
                    .filter(|&r| r.loc == Location::Monster && self.field_card(r).is_some_and(|m| m.position.is_face_up()))
                    .map(|r| self.atk(r))
                    .sum();
                let turn = self.turn;
                let until = match lasts {
                    Duration::NextTurn => Some(turn + 1),
                    Duration::Forever => None,
                    _ => Some(turn),
                };
                let (battle, battle_phase) = (*lasts == Duration::Battle, *lasts == Duration::BattlePhase);
                let mut done = 0;
                for r in picked.into_iter().filter(|r| r.loc == Location::Monster) {
                    if let Some(m) = self.field_card_mut(r).filter(|m| m.position.is_face_up()) {
                        m.boosts.push(crate::state::TempBoost { atk: n, def: 0, until, battle, battle_phase, face_up: false });
                        done += 1;
                    }
                }
                return OpFlow::Next(done);
            }
            // Mystical Refpanel.
            Operation::ReflectPlayer => {
                let Some(i) = ctx.answers.filter(|&i| i < self.chain.len()) else { return OpFlow::Next(0) };
                self.tlm.reflected.push(i);
            }
            // Card of Demise.
            Operation::NoSpecialSummonThisTurn => self.tlm.no_special_turn[me] = Some(self.turn),
            Operation::HandLevelBecomes { level, .. } => {
                let turn = self.turn;
                for r in picked.into_iter().filter(|r| r.loc == Location::Hand) {
                    let Some(id) = self.card_at(r) else { continue };
                    let set = &mut self.players[r.player].hand_level_set;
                    set.retain(|&(c, t, _)| t == turn && c != id);
                    set.push((id, turn, *level));
                }
            }
            Operation::NoBattleDamageFrom { .. } => {
                let turn = self.turn;
                self.tlm.no_damage_from.retain(|e| e.2 == turn);
                for r in picked.into_iter().filter(|r| r.loc == Location::Monster) {
                    if let Some(c) = self.card_at(r) {
                        self.tlm.no_damage_from.push((r, c, turn));
                    }
                }
            }
            _ => return OpFlow::Skip,
        }
        OpFlow::Next(1)
    }

    /// Masked Beast Des Gardius: the card `what` selects (The Mask of
    /// Remnants, in the Deck) becomes an Equip Card of the user's, equipped
    /// to the face-up monster `to` selects, which the user controls while it
    /// stays equipped (as Snatch Steal). Whether it was equipped.
    fn tlm_equip_taking(&mut self, what: &Selector, to: &Selector, ctx: &mut Ctx, ev: &mut Vec<Event>) -> bool {
        let me = ctx.me;
        let Some(eq) = self.select(what, ctx).into_iter().find(|r| !is_field(r.loc)) else { return false };
        let Some(t) = self.select(to, ctx).into_iter().find(|&r| {
            r.loc == Location::Monster && self.field_card(r).is_some_and(|m| m.position.is_face_up())
        }) else {
            return false;
        };
        let Some(z) = self.players[me].free_spell_trap_zone() else { return false };
        let Some((card, _, owner)) = self.take(eq, ev) else { return false };
        let mut fc = FieldCard::new(card, Position::FaceUpAttack, self.turn);
        fc.owner = (owner != me).then_some(owner);
        fc.equipped_to = Some(t);
        self.players[me].spell_traps[z] = Some(fc);
        let er = CardRef::spell_trap(me, z);
        ev.push(Event::Equip { player: me, card, to: t });
        self.equipped(er, t, ev);
        // Gearfried the Iron Knight may have destroyed it.
        if self.field_card(er).is_none_or(|f| f.equipped_to != Some(t)) {
            return true;
        }
        if t.player != me
            && let Some(nr) = self.move_control(t, me, false, ev)
        {
            self.field_card_mut(nr).expect("moved").held_by = Some((er, card));
        }
        true
    }

    /// Mausoleum of the Emperor: what `p` pays to Normal Summon or Set the
    /// monster at `hand_idx` of their hand without Tributing, if they can
    /// now (in their Main Phase, as their Normal Summon for the turn).
    pub fn lp_summon_cost(&self, p: PlayerId, hand_idx: usize) -> Option<i32> {
        let (each, max) = self.statics().into_iter().find_map(|(_, _, s)| match s {
            Static::LpForTributes { each, max } => Some((each, max)),
            _ => None,
        })?;
        if p != self.turn_player
            || !matches!(self.phase, Phase::Main1 | Phase::Main2)
            || self.extra_summon.is_some()
            || self.players[p].normal_summoned_this_turn
        {
            return None;
        }
        let id = *self.players[p].hand.get(hand_idx)?;
        let card = self.card(id)?;
        if !card.can_normal_summon() || tlm_tributes_required(card).is_some() {
            return None;
        }
        let level = self.level_at(CardRef::hand(p, hand_idx), id);
        let n = self.tributes_needed(p, &CardData { level, ..card.clone() });
        if n == 0 {
            return None;
        }
        let cost = (each * n as i32).min(max);
        (self.players[p].lp >= cost).then_some(cost)
    }

    /// Mausoleum of the Emperor: `p`'s Normal Summon (if `summon`) and Set
    /// of the monster at `hand_idx` without Tributing, paying LP.
    pub(super) fn tlm_lp_summons(&self, p: PlayerId, hand_idx: usize, summon: bool, out: &mut Vec<Action>) {
        if self.lp_summon_cost(p, hand_idx).is_none()
            || self.players[p].free_monster_zone().is_none()
            || self.monster_capped(p, 0)
        {
            return;
        }
        if summon {
            out.push(Action::LpSummon { hand_idx, set: false });
        }
        out.push(Action::LpSummon { hand_idx, set: true });
    }

    /// The turn player pays the LP and Normal Summons or Sets the monster at
    /// `hand_idx` (see `Action::LpSummon`).
    pub(super) fn tlm_lp_summon(&mut self, hand_idx: usize, set: bool, ev: &mut Vec<Event>) {
        let tp = self.turn_player;
        let Some(cost) = self.lp_summon_cost(tp, hand_idx) else { return };
        self.pay_lp(tp, cost, ev);
        if self.is_over() {
            return;
        }
        if set && !self.no_set() {
            let zone = self.summon(tp, hand_idx, &[], Position::FaceDownDefense, true, ev);
            self.happen(EventKind::MonsterSet, tp, Some(CardRef::monster(tp, zone)));
        } else {
            // Light of Intervention: a Set is a Summon in face-up Defense.
            let position = if set { Position::FaceUpDefense } else { Position::FaceUpAttack };
            self.normal_summon(tp, hand_idx, &[], position, ev);
        }
    }
}

/// The Tributes `card` must be Normal Summoned or Set with, if its effects
/// say (the Wicked Gods).
pub(super) fn tlm_tributes_required(card: &CardData) -> Option<usize> {
    card.effects.iter().flat_map(|e| e.statics.iter()).find_map(|s| match s {
        Static::TributesRequired { count, .. } => Some(*count),
        _ => None,
    })
}

/// What each of `card`'s Tributes must match, if its effects say (Victory
/// Dragon).
pub(super) fn tlm_tribute_filter(card: &CardData) -> Option<&CardFilter> {
    card.effects.iter().flat_map(|e| e.statics.iter()).find_map(|s| match s {
        Static::TributesRequired { filter, .. } => filter.as_deref(),
        _ => None,
    })
}

/// How many coins the operations toss first, if any (a called coin is one).
fn coins_tossed(ops: &[Operation]) -> Option<u32> {
    ops.iter().find_map(|o| match o {
        Operation::Coin { call: true, .. } => Some(1),
        Operation::Coin { times, .. } | Operation::CoinCount { times, .. } => Some((*times).clamp(1, MAX_COIN_COUNT)),
        Operation::IfDone { then, otherwise } | Operation::If { then, otherwise, .. } | Operation::Call { then, otherwise, .. } => {
            coins_tossed(then).or_else(|| coins_tossed(otherwise))
        }
        _ => None,
    })
}
