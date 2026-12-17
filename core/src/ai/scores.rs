//! What the executors know about the board, and how they score it:
//! WindBot's `AIUtil` helpers and Classic2004's scores.
//!
//! Only public information is used: an opponent's face-down card is an
//! unknown card (no name, 0 ATK/DEF), as it is to a WindBot client.

use crate::card::{CardData, CardKind, Subtype};
use crate::engine::{Duel, opponent};
use crate::state::{CardRef, Location, PlayerId, Position};
use crate::CardId;

use super::tables::{AiTables, BonusIf};

/// One decision's view: the duel, who is deciding, and their numbers.
pub struct Ctx<'a> {
    pub duel: &'a Duel,
    pub me: PlayerId,
    pub op: PlayerId,
    pub t: &'a AiTables,
}

impl<'a> Ctx<'a> {
    pub fn new(duel: &'a Duel, t: &'a AiTables) -> Self {
        let me = duel.prompt().player;
        Self { duel, me, op: opponent(me), t }
    }

    /// The card at `r` if `me` may know it: not an opponent's face-down
    /// field card.
    pub fn known(&self, r: CardRef) -> Option<&'a CardData> {
        if r.player != self.me && matches!(r.loc, Location::Monster | Location::SpellTrap | Location::FieldZone) && !self.face_up(r) {
            return None;
        }
        self.duel.card_at(r).and_then(|id| self.duel.card(id))
    }

    pub fn id_at(&self, r: CardRef) -> Option<CardId> {
        self.known(r).map(|c| c.id)
    }

    pub fn face_up(&self, r: CardRef) -> bool {
        self.duel.field_card(r).is_some_and(|m| m.position.is_face_up())
    }

    pub fn position(&self, r: CardRef) -> Option<Position> {
        self.duel.field_card(r).map(|m| m.position)
    }

    pub fn is_attack(&self, r: CardRef) -> bool {
        self.position(r).is_some_and(|p| p.is_attack())
    }

    /// `p`'s occupied monster zones.
    pub fn monsters(&self, p: PlayerId) -> Vec<CardRef> {
        (0..self.duel.players[p].monsters.len())
            .map(|z| CardRef::monster(p, z))
            .filter(|&r| self.duel.field_card(r).is_some())
            .collect()
    }

    /// `p`'s occupied Spell/Trap Zones and Field Zone.
    pub fn spells(&self, p: PlayerId) -> Vec<CardRef> {
        (0..self.duel.players[p].spell_traps.len())
            .map(|z| CardRef::spell_trap(p, z))
            .chain(std::iter::once(CardRef::field_zone(p)))
            .filter(|&r| self.duel.field_card(r).is_some())
            .collect()
    }

    /// Spell/Trap Zones in use, without the Field Zone.
    pub fn spell_count_without_field(&self, p: PlayerId) -> usize {
        self.spells(p).iter().filter(|r| r.loc == Location::SpellTrap).count()
    }

    pub fn atk(&self, r: CardRef) -> i32 {
        if self.known(r).is_some() { self.duel.atk(r) } else { 0 }
    }

    pub fn def(&self, r: CardRef) -> i32 {
        if self.known(r).is_some() { self.duel.def(r) } else { 0 }
    }

    /// WindBot's `GetDefensePower`: ATK in Attack Position, else DEF. An
    /// unknown face-down monster counts as `face_down_power`.
    pub fn power(&self, r: CardRef) -> i32 {
        if self.known(r).is_none() {
            return self.t.n("face_down_power", 0);
        }
        if self.is_attack(r) { self.duel.atk(r) } else { self.duel.def(r) }
    }

    /// `GetBestPower`: -1 with no monsters.
    pub fn best_power(&self, p: PlayerId, only_atk: bool) -> i32 {
        self.monsters(p).into_iter().filter(|&r| !only_atk || self.is_attack(r)).map(|r| self.power(r)).max().unwrap_or(-1)
    }

    /// `IsAllEnemyBetterThanValue`: false when they have no monsters.
    pub fn all_enemy_better_than(&self, v: i32, only_atk: bool) -> bool {
        let m = self.monsters(self.op);
        !m.is_empty() && m.iter().all(|&r| self.power(r) > v && (!only_atk || self.is_attack(r)))
    }

    pub fn one_enemy_better_than(&self, v: i32, only_atk: bool) -> bool {
        self.monsters(self.op).iter().any(|&r| self.power(r) > v && (!only_atk || self.is_attack(r)))
    }

    pub fn all_enemy_better(&self, only_atk: bool) -> bool {
        self.all_enemy_better_than(self.best_power(self.me, only_atk), only_atk)
    }

    pub fn one_enemy_better(&self, only_atk: bool) -> bool {
        self.one_enemy_better_than(self.best_power(self.me, only_atk), only_atk)
    }

    /// `GetTotalAttackingMonsterAttack`: the summed ATK of `p`'s monsters
    /// in Attack Position.
    pub fn attack_total(&self, p: PlayerId) -> i32 {
        self.monsters(p).into_iter().filter(|&r| self.is_attack(r)).map(|r| self.atk(r).max(0)).sum()
    }

    // ------------------------------------------------------------ scores

    /// Classic's `MonsterValue` of a card by id (in a GY or hand).
    pub fn value_of_id(&self, id: CardId, face_down: bool) -> i32 {
        let Some(c) = self.duel.card(id) else { return 0 };
        value(c.atk, c.def, self.t.priority(id), c.subtypes.contains(&Subtype::Effect), face_down)
    }

    /// `MonsterValue` of a card anywhere: current stats on the field.
    pub fn monster_value(&self, r: CardRef) -> i32 {
        let face_down = self.position(r).is_some_and(|p| !p.is_face_up());
        if r.loc != Location::Monster {
            return self.duel.card_at(r).map_or(0, |id| self.value_of_id(id, false));
        }
        match self.known(r) {
            Some(c) => value(self.duel.atk(r), self.duel.def(r), self.t.priority(c.id), c.subtypes.contains(&Subtype::Effect), face_down),
            None => value(0, 0, 0, false, true),
        }
    }

    /// `ThreatScore`: face-down monsters may be anything.
    pub fn threat(&self, r: CardRef) -> i32 {
        if matches!(r.loc, Location::SpellTrap | Location::FieldZone) {
            return self.spell_threat(r);
        }
        let mut s = self.monster_value(r);
        if self.position(r).is_some_and(|p| !p.is_face_up()) {
            s += 700;
        } else if self.known(r).is_some_and(|c| c.subtypes.contains(&Subtype::Effect)) {
            s += 350;
        }
        s
    }

    /// `SpellTrapThreatScore`.
    pub fn spell_threat(&self, r: CardRef) -> i32 {
        let c = self.known(r);
        let mut s = c.map_or(0, |c| self.t.priority(c.id));
        s += if self.face_up(r) { 1400 } else { 900 };
        if c.is_some_and(|c| c.subtypes.iter().any(|s| matches!(s, Subtype::Continuous | Subtype::Equip | Subtype::Field))) {
            s += 1000;
        }
        s
    }

    /// `SacrificeScore`: lower is spent first.
    pub fn sacrifice(&self, r: CardRef) -> i32 {
        let Some(id) = self.duel.card_at(r) else { return 10_000 };
        let monster = self.duel.card(id).is_some_and(|c| c.is_monster());
        let mut s = if monster { self.monster_value(r) } else { self.t.priority(id) };
        s += self.t.sacrifice.get(&id).copied().unwrap_or(0);
        if r.loc == Location::Monster && self.face_up(r) {
            s += self.t.sacrifice_face_up.get(&id).copied().unwrap_or(0);
        }
        s
    }

    /// `SearchScore`.
    pub fn search_score(&self, id: CardId) -> i32 {
        let c = self.duel.card(id);
        self.t.priority(id) + c.filter(|c| c.is_monster()).map_or(0, |c| c.atk.max(0))
    }

    /// `HandThreatScore`.
    pub fn hand_threat(&self, id: CardId) -> i32 {
        let mut s = self.t.priority(id);
        if self.duel.card(id).is_some_and(|c| c.is_monster()) {
            s += self.value_of_id(id, false);
        }
        s + self.t.hand_threat.get(&id).copied().unwrap_or(0)
    }

    /// `GraveyardThreatScore`.
    pub fn grave_threat(&self, id: CardId) -> i32 {
        let monster = self.duel.card(id).is_some_and(|c| c.is_monster());
        let s = if monster { self.value_of_id(id, false) } else { self.t.priority(id) };
        s + self.t.grave_threat.get(&id).copied().unwrap_or(0)
    }

    /// Summed `MonsterValue` of `p`'s monsters.
    pub fn board_value(&self, p: PlayerId) -> i32 {
        self.monsters(p).into_iter().map(|r| self.monster_value(r)).sum()
    }

    /// The opponent's best max(ATK, DEF) (Classic's "behind" check).
    pub fn enemy_best_stat(&self) -> i32 {
        self.monsters(self.op).into_iter().map(|r| self.atk(r).max(0).max(self.def(r).max(0))).max().unwrap_or(0)
    }

    pub fn bonus_holds(&self, cond: BonusIf, card: &CardData) -> bool {
        match cond {
            BonusIf::Behind => self.enemy_best_stat() > card.atk.max(0),
            BonusIf::OpponentHasSpells => !self.spells(self.op).is_empty(),
            BonusIf::OpponentHasMonsters => !self.monsters(self.op).is_empty(),
            BonusIf::OpponentHasDefender => self.monsters(self.op).iter().any(|&r| !self.is_attack(r)),
            BonusIf::OpponentGyNotEmpty => !self.duel.players[self.op].graveyard.is_empty(),
            BonusIf::OwnFaceUp { card } => {
                self.monsters(self.me).iter().any(|&r| self.face_up(r) && self.duel.card_at(r) == Some(card))
            }
        }
    }

    /// Classic's `NormalSummonScore` (for Level 4 or lower), and for
    /// tribute monsters their `tribute_score` (Jinzo, Airknight) or value.
    pub fn summon_score(&self, id: CardId) -> i32 {
        let Some(c) = self.duel.card(id) else { return 0 };
        if c.level > 4
            && let Some(b) = self.t.tribute_score.get(&id)
        {
            return if self.bonus_holds(b.cond, c) { b.yes } else { b.no };
        }
        let mut s = self.value_of_id(id, false);
        for b in self.t.summon_bonus.get(&id).into_iter().flatten() {
            s += if self.bonus_holds(b.cond, c) { b.yes } else { b.no };
        }
        s
    }

    pub fn is_spell_or_trap(&self, r: CardRef) -> bool {
        self.duel.card_at(r).and_then(|id| self.duel.card(id)).is_some_and(|c| c.kind != CardKind::Monster)
    }
}

fn value(atk: i32, def: i32, priority: i32, effect: bool, face_down: bool) -> i32 {
    atk.max(0).max(def.max(0)) + priority + if effect { 250 } else { 0 } + if face_down { 250 } else { 0 }
}
