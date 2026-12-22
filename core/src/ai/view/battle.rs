//! Attacks: the one being made, and the damage still to come this turn.
//! After ygo-rogue-duelist's `incomingBattleDamage`, `damageAfterAttack`
//! and `planDamage`.

use crate::CardId;
use crate::action::AttackTarget;
use crate::engine::{PromptKind, WindowCause};
use crate::phase::Phase;
use crate::state::{CardRef, PlayerId};

use super::super::cards::ids;
use super::View;

/// The battle the open window is about.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Battle {
    pub attacker: CardRef,
    /// `None`: a direct attack.
    pub defender: Option<CardRef>,
}

/// What an attack would do to us.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Hit {
    pub damage: i32,
    /// The monster attacked is destroyed.
    pub kills_ours: bool,
    /// The attacker is destroyed.
    pub kills_theirs: bool,
}

/// Their cards that take every Spell/Trap of ours.
const SWEEPERS: &[CardId] = &[ids::HEAVY_STORM, ids::HARPIES_FEATHER_DUSTER, ids::GIANT_TRUNADE, ids::DARK_MAGIC_ATTACK];

impl View<'_> {
    pub fn battle(&self) -> Option<Battle> {
        match self.prompt() {
            PromptKind::Window { cause: WindowCause::Attack { attacker, target } | WindowCause::DamageCalc { attacker, target } } => {
                let defender = match target {
                    AttackTarget::Monster(z) => Some(CardRef::monster(1 - attacker.player, z)),
                    AttackTarget::Direct => None,
                };
                Some(Battle { attacker, defender })
            }
            _ => None,
        }
    }

    /// The battle of an attack of theirs.
    pub fn their_attack(&self) -> Option<Battle> {
        self.battle().filter(|b| b.attacker.player == self.op)
    }

    /// `p`'s monsters that can still attack this turn (the one attacking
    /// now not among them). None once the Battle Phase is over.
    pub fn attackers_left(&self, p: PlayerId) -> Vec<CardRef> {
        if self.duel.turn_player != p || self.duel.turn < 2 {
            return Vec::new();
        }
        let now = self.battle().map(|b| b.attacker);
        let can = |r: CardRef| match self.phase() {
            Phase::Battle => self.duel.may_attack(r),
            Phase::Main2 | Phase::End => false,
            _ => self.face_up(r) && self.is_attack(r) && self.duel.can_attack(p),
        };
        self.monsters(p).into_iter().filter(|&r| Some(r) != now && can(r)).collect()
    }

    /// Battle damage we'd still take this turn if nothing were done: the
    /// attack being made on its target, then their other attackers into our
    /// monsters. `without`: a monster of theirs gone first; `extra`: the
    /// ATK of one more Attack Position monster of ours.
    pub fn incoming_damage(&self, without: Option<CardRef>, extra: Option<i32>) -> i32 {
        let mut damage = 0;
        // (what it takes to beat it, whether that costs us LP)
        let mut walls: Vec<(CardRef, i32, bool)> =
            self.monsters(self.me).into_iter().map(|r| (r, self.power(r), self.is_attack(r))).collect();
        if let Some(b) = self.their_attack().filter(|b| Some(b.attacker) != without) {
            let atk = self.atk(b.attacker).max(0);
            match b.defender {
                None => damage += atk,
                Some(d) if atk > self.power(d) => {
                    if self.is_attack(d) {
                        damage += atk - self.power(d);
                    }
                    walls.retain(|(r, ..)| *r != d);
                }
                Some(_) => {}
            }
        }
        let mut walls: Vec<(i32, bool)> = walls.into_iter().map(|(_, v, a)| (v, a)).chain(extra.map(|v| (v, true))).collect();
        walls.sort_by_key(|w| std::cmp::Reverse(w.0));
        let mut strikers: Vec<i32> =
            self.attackers_left(self.op).into_iter().filter(|r| Some(*r) != without).map(|r| self.atk(r).max(0)).collect();
        strikers.sort_unstable();
        // Each wall takes the weakest striker that beats it.
        for (v, attack) in walls {
            let Some(i) = strikers.iter().position(|s| *s > v) else { return damage };
            if attack {
                damage += strikers[i] - v;
            }
            strikers.remove(i);
        }
        damage + strikers.iter().sum::<i32>()
    }

    /// The damage our attackers can do this turn: each of their monsters is
    /// taken by the weakest attacker that beats it and the rest attack
    /// directly. 0 when one can't be cleared in battle, or we can't attack.
    /// `without`: monsters of theirs gone first; `extra`: ATK of attackers
    /// we'd add.
    pub fn planned_damage(&self, without: &[CardRef], extra: &[i32]) -> i32 {
        if !self.our_turn() || self.duel.turn < 2 || !matches!(self.phase(), Phase::Draw | Phase::Standby | Phase::Main1 | Phase::Battle) {
            return 0;
        }
        let mut ours: Vec<i32> =
            self.attackers_left(self.me).into_iter().map(|r| self.atk(r).max(0)).chain(extra.iter().copied()).collect();
        ours.sort_unstable();
        let mut walls: Vec<CardRef> = self.monsters(self.op).into_iter().filter(|r| !without.contains(r)).collect();
        walls.sort_by_key(|&r| std::cmp::Reverse(self.power(r)));
        let mut damage = 0;
        for r in walls {
            // One we can't see could be anything.
            if self.known(r).is_none() {
                return 0;
            }
            let Some(i) = ours.iter().position(|a| *a > self.power(r)) else { return 0 };
            if self.is_attack(r) {
                damage += ours[i] - self.power(r);
            }
            ours.remove(i);
        }
        damage + ours.iter().sum::<i32>()
    }

    /// Whether taking `without` off their field (and adding `extra`
    /// attackers) wins this turn when we wouldn't win already.
    pub fn opens_lethal(&self, without: &[CardRef], extra: &[i32]) -> bool {
        let lp = self.their_lp();
        self.planned_damage(&[], &[]) < lp && self.planned_damage(without, extra) >= lp
    }

    /// Their board could finish us, or is far ahead of ours.
    pub fn in_danger(&self) -> bool {
        let sum = |p| self.monsters(p).into_iter().map(|r| self.power(r).max(0)).sum::<i32>();
        let theirs = sum(self.op);
        theirs >= self.my_lp() || theirs > sum(self.me) + 1000
    }

    /// What their attack would do as things stand, protections counted
    /// (Waboku). `None` when they aren't attacking.
    pub fn their_attack_outcome(&self) -> Option<Hit> {
        self.their_attack()?;
        let o = self.duel.battle_outcome()?;
        Some(Hit {
            damage: o.damage[self.me].map_or(0, |(_, n)| n),
            kills_ours: o.destroy_defender,
            kills_theirs: o.destroy_attacker,
        })
    }

    /// Whether their attack is worth a card to stop: it takes a monster of
    /// ours, 1000 LP or more, or the Duel.
    pub fn attack_hurts(&self) -> bool {
        self.their_attack_outcome().is_some_and(|h| h.kills_ours || h.damage >= 1000 || h.damage >= self.my_lp())
    }

    /// An opponent's link is about to take our Spell/Trap at `r` off the
    /// field: use it or lose it.
    pub fn is_threatened(&self, r: CardRef) -> bool {
        self.chain()
            .iter()
            .any(|l| l.player == self.op && !l.negated && (SWEEPERS.contains(&l.card) || l.targets.contains(&r)))
    }

    /// A link of ours already deals with their monster at `r`.
    pub fn already_answered(&self, r: CardRef) -> bool {
        self.chain().iter().any(|l| l.player == self.me && !l.negated && l.targets.contains(&r))
    }
}
