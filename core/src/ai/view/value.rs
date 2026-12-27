//! What cards are worth: the numbers general play and the behaviours
//! compare. A monster's is about its ATK or DEF, whichever is higher.

use crate::CardId;
use crate::card::{CardData, Subtype};
use crate::state::{CardRef, Location, PlayerId};

use super::super::general::windbot;
use super::super::tables::BonusIf;
use super::View;

impl View<'_> {
    /// Classic's `MonsterValue` of a card by id (in a GY or hand): as our
    /// monster.
    pub fn value_of_id(&self, id: CardId, face_down: bool) -> i32 {
        let Some(c) = self.card(id) else { return 0 };
        let (atk, def) = if c.is_monster() { self.played(id) } else { (c.atk, c.def) };
        value(atk, def, self.t.priority(id), c.subtypes.contains(&Subtype::Effect), face_down)
    }

    /// [`View::value_of_id`] once it is Special Summoned face-up: a FLIP
    /// monster's priority is for an effect it won't have.
    pub fn value_face_up(&self, id: CardId) -> i32 {
        self.value_of_id(id, false) - if windbot::flips(self, id) { self.t.priority(id) } else { 0 }
    }

    /// `MonsterValue` of a card anywhere: current stats on the field.
    pub fn monster_value(&self, r: CardRef) -> i32 {
        let face_down = self.position(r).is_some_and(|p| !p.is_face_up());
        if r.loc != Location::Monster {
            return self.id_at(r).map_or(0, |id| self.value_of_id(id, false));
        }
        match self.known(r) {
            Some(c) => value(self.atk(r), self.def(r), self.t.priority(c.id), c.subtypes.contains(&Subtype::Effect), face_down),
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
        let Some(id) = self.id_at(r) else { return 10_000 };
        let monster = self.card(id).is_some_and(|c| c.is_monster());
        let mut s = if monster { self.monster_value(r) } else { self.t.priority(id) };
        s += self.t.sacrifice.get(&id).copied().unwrap_or(0);
        // Banished from the GY as a Tribute (Family Plot): it was gone.
        if r.loc == Location::Grave {
            return s / 4;
        }
        if r.loc == Location::Monster && self.face_up(r) {
            s += self.t.sacrifice_face_up.get(&id).copied().unwrap_or(0);
        }
        s
    }

    /// `SearchScore`.
    pub fn search_score(&self, id: CardId) -> i32 {
        let c = self.card(id);
        self.t.priority(id) + c.filter(|c| c.is_monster()).map_or(0, |c| c.atk.max(0))
    }

    /// `HandThreatScore`.
    pub fn hand_threat(&self, id: CardId) -> i32 {
        let mut s = self.t.priority(id);
        if self.card(id).is_some_and(|c| c.is_monster()) {
            s += self.value_of_id(id, false);
        }
        s + self.t.hand_threat.get(&id).copied().unwrap_or(0)
    }

    /// `GraveyardThreatScore`.
    pub fn grave_threat(&self, id: CardId) -> i32 {
        let monster = self.card(id).is_some_and(|c| c.is_monster());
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
            BonusIf::Behind => self.enemy_best_stat() > self.played(card.id).0.max(0),
            BonusIf::OpponentHasSpells => !self.spells(self.op).is_empty(),
            BonusIf::OpponentHasMonsters => !self.monsters(self.op).is_empty(),
            BonusIf::OpponentHasDefender => self.monsters(self.op).iter().any(|&r| !self.is_attack(r)),
            BonusIf::OpponentGyNotEmpty => !self.grave(self.op).is_empty(),
            BonusIf::OwnFaceUp { card } => {
                self.monsters(self.me).iter().any(|&r| self.face_up(r) && self.id_at(r) == Some(card))
            }
        }
    }

    /// Classic's `NormalSummonScore` (for Level 4 or lower), and for
    /// tribute monsters their `tribute_score` (Jinzo, Airknight) or value.
    pub fn summon_score(&self, id: CardId) -> i32 {
        let Some(c) = self.card(id) else { return 0 };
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
}

fn value(atk: i32, def: i32, priority: i32, effect: bool, face_down: bool) -> i32 {
    atk.max(0).max(def.max(0)) + priority + if effect { 250 } else { 0 } + if face_down { 250 } else { 0 }
}
