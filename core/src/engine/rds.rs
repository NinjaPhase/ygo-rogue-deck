//! Rise of Destiny (RDS): the engine features its cards need (Eagle Eye's
//! trap lock, Fusilier Dragon, Tragedy, Chain Burst, Serial Spell, Xing
//! Zhen Hu ...), kept apart from the rest of the engine, which calls these
//! hooks.

use super::*;
use super::ops::OpFlow;
use crate::effects::{Duration, Static, ATTRIBUTES};
use crate::state::TempBoost;

/// What RDS's cards keep track of during a duel.
#[derive(Debug, Clone, Default)]
pub(super) struct RdsState {
    /// A monster whose Normal Summon no Trap Card can answer until the
    /// chain answering it ends (Eagle Eye).
    trap_lock: Option<CardRef>,
    /// The turn each player takes no damage from card effects in (Pikeru's
    /// Circle of Enchantment).
    no_effect_damage: [Option<u32>; 2],
    /// Cards that can't be activated while a card stays face-up: (that
    /// card's zone, its id, the cards) (Xing Zhen Hu).
    locks: Vec<(CardRef, CardId, Vec<(CardRef, CardId)>)>,
    /// Equip Cards sent to the GY because the monster they equipped left
    /// the field: (the Equip Card, the turn, that monster was destroyed by
    /// battle, it was destroyed, the Equip Card's controller controlled
    /// it, it went to the hand) (Flint, Necklace of Command, Orb of Yasaka).
    pub(super) lost_equips: Vec<(CardId, u32, bool, bool, bool, bool)>,
    /// The monsters leaving the field now go to the hand (Orb of Yasaka).
    pub(super) to_hand: bool,
    /// The turn the effects of each player's Trap Cards on the field are
    /// negated in (Triangle Ecstasy Spark).
    traps_negated: [Option<u32>; 2],
    /// The turn each player's Spell Cards on the field have their effects
    /// negated in (Judgment of the Pharaoh).
    spells_negated: [Option<u32>; 2],
    /// Cards with a `left_field` effect that just left the field face-up,
    /// or with a `destroyed` effect that were just destroyed: (owner,
    /// card, the lengths of the owner's GY, banished pile, Extra Deck,
    /// hand and Deck before it left, the trigger), to find where it went.
    left_face_up: Vec<(PlayerId, CardId, [usize; 5], Trigger)>,
    /// Monsters that just left the field: (their controller, owner, card,
    /// the owner's pile lengths as in `left_face_up`), for the
    /// `monster_left_field` event once they have landed.
    left_monsters: Vec<(PlayerId, PlayerId, CardId, [usize; 5])>,
    /// The monsters a `destroy` destroys go on top of their owner's Deck
    /// (Mystic Swordsman LV6).
    pub(super) destroy_to_deck: bool,
}

impl Duel {
    // --------------------------------------------------------- leaving

    fn piles(&self, p: PlayerId) -> [(Location, &Vec<CardId>); 5] {
        let pl = &self.players[p];
        [
            (Location::Grave, &pl.graveyard),
            (Location::Banished, &pl.banished),
            (Location::Extra, &pl.extra),
            (Location::Hand, &pl.hand),
            (Location::Deck, &pl.deck),
        ]
    }

    /// A monster (or a Spell/Trap: Pyramid of Light) left the field: if it
    /// was face-up and has a `left_field` effect, or was destroyed and has
    /// a `destroyed` effect, its effect starts once it lands.
    pub(super) fn rds_left_field(&mut self, p: PlayerId, m: &FieldCard) {
        let destroyed = self.destroying || self.by_battle;
        let owner = m.owner.unwrap_or(p);
        let lens = self.piles(owner).map(|(_, v)| v.len());
        for (trigger, applies) in [(Trigger::LeftField, m.position.is_face_up()), (Trigger::Destroyed, destroyed)] {
            if applies && self.effect(m.card, trigger).is_some() {
                self.rds.left_face_up.push((owner, m.card, lens, trigger));
            }
        }
    }

    /// A monster `p` controlled left the field: once it lands, the
    /// `monster_left_field` event (Rogue sigil Storm Conduit).
    pub(super) fn rds_monster_left(&mut self, p: PlayerId, m: &FieldCard) {
        // Rogue sigil Oblivion Fusion Destruction.
        self.sigf_monster_left(p, m);
        let owner = m.owner.unwrap_or(p);
        let lens = self.piles(owner).map(|(_, v)| v.len());
        self.rds.left_monsters.push((p, owner, m.card, lens));
    }

    /// The monsters that left the field have landed: the
    /// `monster_left_field` happenings, with where each is now (none for a
    /// Token, which is gone).
    pub(super) fn rds_monsters_landed(&mut self) {
        for (p, owner, card, lens) in std::mem::take(&mut self.rds.left_monsters) {
            let found = self.piles(owner).into_iter().zip(lens).find_map(|((loc, pile), len)| {
                (len..pile.len()).rev().find(|&i| pile[i] == card).map(|i| CardRef::new(owner, loc, i))
            });
            if let Some(r) = found {
                self.happen(EventKind::MonsterLeftField, p, Some(r));
            }
        }
    }

    /// The cards that left the field face-up have landed: their
    /// `left_field` effects start where they are now.
    pub(super) fn rds_left_field_landed(&mut self) {
        for (owner, card, lens, trigger) in std::mem::take(&mut self.rds.left_face_up) {
            let found = self.piles(owner).into_iter().zip(lens).find_map(|((loc, pile), len)| {
                (len..pile.len()).rev().find(|&i| pile[i] == card).map(|i| CardRef::new(owner, loc, i))
            });
            if let Some(r) = found {
                self.spawn_trigger(r, card, trigger, None);
            }
        }
    }

    /// A destroyed monster goes on top of its owner's Deck instead of to
    /// the GY (a Fusion Monster to the Extra Deck; a Token vanishes):
    /// whether it was put there.
    pub(super) fn rds_destroyed_to_deck(&mut self, owner: PlayerId, card: CardId, ev: &mut Vec<Event>) -> bool {
        if !self.rds.destroy_to_deck {
            return false;
        }
        match self.card(card) {
            Some(c) if c.is_token() => {}
            Some(c) if c.is_extra_deck() => {
                self.players[owner].extra.push(card);
                ev.push(Event::ReturnedToExtra { player: owner, card });
            }
            _ => {
                self.players[owner].deck.push(card);
                ev.push(Event::ReturnedToDeck { player: owner, card, bottom: false });
            }
        }
        true
    }

    // ------------------------------------------------------------- summons

    /// A monster was summoned at `r`: when it was Normal Summoned and stops
    /// Traps (Eagle Eye), none can answer it.
    pub(super) fn rds_summon_window(&mut self, r: CardRef) {
        let normal = self.field_card(r).is_some_and(|m| !m.special && !m.flipped && m.summoned_turn == Some(self.turn));
        // Rogue sigil Tactical Espionage: every monster its owner Normal
        // Summons.
        let locks = self.own_statics(r).contains(&Static::NoTrapsOnNormalSummon) || self.sigr_summon_locks_traps(r.player);
        self.rds.trap_lock = (normal && locks).then_some(r);
    }

    /// A window opened: one that isn't the locked summon's, or a chain
    /// answering it, ends the lock.
    pub(super) fn rds_window(&mut self, cause: WindowCause) {
        if !matches!(cause, WindowCause::Summon(_) | WindowCause::Chain) {
            self.rds.trap_lock = None;
        }
    }

    /// The chain is over: Eagle Eye's lock ends.
    pub(super) fn rds_chain_over(&mut self) {
        self.rds.trap_lock = None;
    }

    /// Whether Traps can't be activated now (Eagle Eye's summon, or the
    /// chain answering it).
    fn traps_locked(&self) -> bool {
        let Some(r) = self.rds.trap_lock else { return false };
        match self.window.map(|w| w.cause) {
            Some(WindowCause::Summon(s)) => s == r,
            Some(WindowCause::Chain) => self.chain_cause == Some(WindowCause::Summon(r)),
            _ => false,
        }
    }

    /// Whether the card `id` at `source` can't be activated now (`activating`:
    /// a card's activation): a Trap answering Eagle Eye, or a card Xing Zhen
    /// Hu locks.
    pub(super) fn rds_cant_activate(&self, source: CardRef, id: CardId, activating: bool) -> bool {
        if !activating {
            return false;
        }
        if self.card(id).is_some_and(|c| c.kind == CardKind::Trap) && self.traps_locked() {
            return true;
        }
        self.rds.locks.iter().any(|(src, card, cards)| {
            cards.contains(&(source, id))
                && self.field_card(*src).is_some_and(|f| f.card == *card && f.position.is_face_up())
                && !self.negated_at(*src)
        })
    }

    /// Whether `card` can be Normal Summoned or Set without Tributing, its
    /// original ATK and DEF then halved (Fusilier Dragon).
    pub(super) fn no_tribute_halved(&self, card: &CardData) -> bool {
        card.effects.iter().any(|e| e.statics.contains(&Static::NoTributeHalved))
    }

    /// `p` Normal Summoned or Set the monster at `zone` with `tributes`
    /// Tributes: one needing Tributes summoned without them has its
    /// original ATK and DEF halved (Fusilier Dragon).
    pub(super) fn rds_summoned_from_hand(&mut self, p: PlayerId, zone: usize, tributes: usize) {
        let r = CardRef::monster(p, zone);
        let Some(card) = self.card_at(r).and_then(|id| self.card(id)).cloned() else { return };
        if tributes == 0 && self.no_tribute_halved(&card) && self.tributes_needed(p, &card) > 0 {
            if let Some(m) = self.field_card_mut(r) {
                m.stats_halved = true;
            }
        }
    }

    // ------------------------------------------------------------- happenings

    /// A monster changed position: from face-up Attack to face-up Defense
    /// Position, Tragedy answers it.
    pub(super) fn rds_position_changed(&mut self, r: CardRef, from: Position, to: Position) {
        if from.is_attack() && to == Position::FaceUpDefense {
            self.happen(EventKind::ToDefense, r.player, Some(r));
        }
    }

    /// A link resolved: if it was a Trap Card's activation, cards that watch
    /// for that answer it (Chain Burst).
    pub(super) fn rds_link_resolved(&mut self, link: &Link) {
        if !link.card_activation || !self.card(link.card).is_some_and(|c| c.kind == CardKind::Trap) {
            return;
        }
        let at = if self.card_at(link.source) == Some(link.card) {
            link.source
        } else {
            [link.source.player, opponent(link.source.player)]
                .into_iter()
                .find_map(|p| self.players[p].graveyard.iter().rposition(|&c| c == link.card).map(|i| CardRef::grave(p, i)))
                .unwrap_or(link.source)
        };
        for (r, c) in self.ioc_face_up_cards() {
            if self.effect(c, Trigger::TrapResolved).is_some() {
                self.spawn_trigger(r, c, Trigger::TrapResolved, Some(at));
            }
        }
    }

    /// Equip Cards went to the GY with the monster `p` controlled that they
    /// equipped (`destroyed`, by battle with `battle`).
    pub(super) fn rds_equips_lost(&mut self, p: PlayerId, equips: &[(CardId, CardRef)], destroyed: bool, battle: bool) {
        let turn = self.turn;
        self.rds.lost_equips.retain(|e| e.1 == turn);
        for &(card, er) in equips {
            self.rds.lost_equips.push((card, turn, battle, destroyed, er.player == p, self.rds.to_hand));
        }
    }

    // ----------------------------------------------------------- conditions

    /// The conditions added for RDS.
    pub(super) fn rds_condition(&self, c: &Condition, _me: PlayerId, this: Option<CardRef>) -> bool {
        match c {
            Condition::EquipLost { battle, own, to_hand } => {
                let Some(id) = this.and_then(|t| self.card_at(t)) else { return false };
                self.rds.lost_equips.iter().any(|&(card, turn, b, destroyed, mine, hand)| {
                    let how = if *to_hand { hand } else { destroyed };
                    card == id && turn == self.turn && how && (!battle || b) && (!own || mine)
                })
            }
            _ => false,
        }
    }

    // ----------------------------------------------------------- operations

    pub(super) fn rds_op(&mut self, op: &Operation, ctx: &mut Ctx, me: PlayerId, picked: Vec<CardRef>, _ev: &mut Vec<Event>) -> OpFlow {
        let turn = self.turn;
        match op {
            Operation::DirectAttackNow => {
                if let Some((a, AttackTarget::Monster(_))) = self.attack {
                    self.attack = Some((a, AttackTarget::Direct));
                }
            }
            Operation::NoEffectDamageThisTurn { to } => {
                for p in players_for(*to, me) {
                    self.rds.no_effect_damage[p] = Some(turn);
                }
            }
            Operation::NoAttackTurns { turns, .. } => {
                let tp = self.turn_player;
                for r in picked {
                    // Their controller's next `turns` turns.
                    let first = if r.player == tp { turn + 2 } else { turn + 1 };
                    let until = first + 2 * turns.saturating_sub(1);
                    if let Some(m) = self.field_card_mut(r).filter(|_| r.loc == Location::Monster) {
                        m.no_attack_until = Some(m.no_attack_until.map_or(until, |t| t.max(until)));
                    }
                }
            }
            Operation::ChangeAttribute { declared } => {
                let attribute = ctx.declared.get(*declared).and_then(|&v| ATTRIBUTES.get(v as usize)).map(|a| a.to_string());
                let Some(t) = ctx.this.filter(|t| t.loc == Location::Monster && self.card_at(*t) == Some(ctx.card)) else {
                    return OpFlow::Skip;
                };
                if let (Some(a), Some(m)) = (attribute, self.field_card_mut(t)) {
                    m.attribute = Some(a);
                }
            }
            Operation::BoostByAtk { of, lasts, .. } => {
                let Some(n) = self.select(of, ctx).first().filter(|r| r.loc == Location::Monster).map(|&r| self.atk(r)) else {
                    return OpFlow::Skip;
                };
                let until = match lasts {
                    Duration::NextTurn => Some(turn + 1),
                    Duration::Forever => None,
                    _ => Some(turn),
                };
                let (battle, battle_phase) = (*lasts == Duration::Battle, *lasts == Duration::BattlePhase);
                for r in picked {
                    if let Some(m) = self.field_card_mut(r).filter(|_| r.loc == Location::Monster) {
                        m.boosts.push(TempBoost { atk: n, def: 0, until, battle, battle_phase, face_up: false });
                    }
                }
            }
            Operation::LockTargets => {
                let Some(t) = ctx.zone_ref.or(ctx.this).filter(|t| self.card_at(*t) == Some(ctx.card)) else {
                    return OpFlow::Skip;
                };
                let cards: Vec<(CardRef, CardId)> = ctx
                    .chosen
                    .iter()
                    .flat_map(|(_, v)| v.iter().copied())
                    .filter_map(|r| Some((r, self.card_at(r)?)))
                    .collect();
                let mut locks = std::mem::take(&mut self.rds.locks);
                locks.retain(|(src, card, _)| self.card_at(*src) == Some(*card) && *src != t);
                self.rds.locks = locks;
                self.rds.locks.push((t, ctx.card, cards));
            }
            Operation::NegateTrapsUntilEnd { of, spells } => {
                for p in players_for(*of, me) {
                    self.rds.traps_negated[p] = Some(turn);
                    if *spells {
                        self.rds.spells_negated[p] = Some(turn);
                    }
                }
            }
            // Replaced by the answered Spell's operations (`rds_copied`);
            // with that Spell gone, nothing happens.
            Operation::CopyAnswered => {}
            _ => return OpFlow::Skip,
        }
        OpFlow::Next(1)
    }

    /// `eff` copies the Spell of the chain link `answers` (Serial Spell):
    /// that Spell's activation effect (its choices, declarations and
    /// operations) with `eff`'s trigger, conditions and cost, as EDOPro runs
    /// the other card's target and operation functions. None when `eff`
    /// copies nothing.
    pub(super) fn rds_copied(&self, eff: &EffectDecl, answers: Option<usize>) -> Option<EffectDecl> {
        if !eff.operation.iter().any(|o| matches!(o, Operation::CopyAnswered)) {
            return None;
        }
        let l = self.chain.get(answers?)?;
        let spell = self.card(l.card)?.effects.iter().find(|e| e.trigger == Trigger::Activate)?;
        Some(EffectDecl {
            choose: spell.choose.clone(),
            declare: spell.declare.clone(),
            operation: spell.operation.clone(),
            all_targets: spell.all_targets,
            ..eff.clone()
        })
    }

    /// Whether the Trap Card at `r` on the field has its effects negated
    /// (Triangle Ecstasy Spark).
    pub(super) fn rds_trap_negated(&self, r: CardRef) -> bool {
        let kind = self.card_at(r).and_then(|id| self.card(id)).map(|c| c.kind);
        (self.rds.traps_negated[r.player] == Some(self.turn) && kind == Some(CardKind::Trap))
            || (self.rds.spells_negated[r.player] == Some(self.turn) && kind == Some(CardKind::Spell))
    }

    /// `p` takes no damage from card effects this turn (Pikeru's Circle of
    /// Enchantment).
    pub(super) fn rds_effect_damage_blocked(&self, p: PlayerId) -> bool {
        self.rds.no_effect_damage[p] == Some(self.turn)
    }

    // --------------------------------------------------------------- battle

    /// ATK the monster at `a` gains attacking a face-down Defense Position
    /// monster, from its Equip Cards (Ballista of Rampart Smashing).
    pub(super) fn rds_vs_face_down(&self, a: CardRef) -> i32 {
        if !self.attack_flipped {
            return 0;
        }
        self.equips_of(a)
            .into_iter()
            .filter(|&(_, er)| !self.negated_at(er))
            .flat_map(|(_, er)| self.own_statics(er))
            .map(|s| match s {
                Static::EquippedVsFaceDown { atk } => atk,
                _ => 0,
            })
            .sum()
    }
}
