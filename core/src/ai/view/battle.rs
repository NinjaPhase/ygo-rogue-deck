//! Attacks: the one being made, and the damage still to come this turn.
//! After ygo-rogue-duelist's `incomingBattleDamage`, `damageAfterAttack`
//! and `planDamage`.

use crate::CardId;
use crate::action::{Action, AttackTarget};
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

/// What an attack of ours would do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Clash {
    pub kills_ours: bool,
    pub kills_theirs: bool,
    pub we_take: i32,
    pub we_deal: i32,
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

    /// What `attacker`'s attack on `target` (`None`: a direct one) would do:
    /// the engine's damage calculation, so protections, piercing and what
    /// sigils and curses change count. `None` for a monster we can't see.
    pub fn clash(&self, attacker: CardRef, target: Option<CardRef>) -> Option<Clash> {
        if target.is_some_and(|d| self.known(d).is_none()) {
            return None;
        }
        let o = self.duel.attack_outcome(attacker, target.map_or(AttackTarget::Direct, |d| AttackTarget::Monster(d.idx)))?;
        let damage = |p: PlayerId| o.damage[p].map_or(0, |(_, n)| n);
        Some(Clash { kills_ours: o.destroy_attacker, kills_theirs: o.destroy_defender, we_take: damage(self.me), we_deal: damage(self.op) })
    }

    /// Their monster at `r` (or ours) isn't destroyed by battle.
    pub fn stands(&self, r: CardRef) -> bool {
        self.known(r).is_some() && self.face_up(r) && self.duel.stands_in_battle(r)
    }

    /// The card `acts` activates would destroy the monster at `r`: nothing
    /// protects it from that. One we can't see, we take to be destroyed.
    pub fn destroys(&self, acts: &[&Action], r: CardRef) -> bool {
        let Some(id) = acts.first().and_then(|a| self.source_id(a)) else { return true };
        self.known(r).is_none() || !self.face_up(r) || !self.duel.survives_effect(r, self.me, id)
    }

    /// Battle damage of `n` from the monster at `src`, as `p` would take it.
    fn felt(&self, p: PlayerId, src: Option<CardRef>, n: i32) -> i32 {
        src.map_or(n, |r| self.duel.damage_felt(p, r, n))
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
                None => damage += self.felt(self.me, Some(b.attacker), atk),
                Some(d) if atk > self.power(d) => {
                    if self.is_attack(d) {
                        damage += self.felt(self.me, Some(b.attacker), atk - self.power(d));
                    }
                    if !self.stands(d) {
                        walls.retain(|(r, ..)| *r != d);
                    }
                }
                Some(_) => {}
            }
        }
        let mut strikers: Vec<(i32, CardRef)> =
            self.attackers_left(self.op).into_iter().filter(|r| Some(*r) != without).map(|r| (self.atk(r).max(0), r)).collect();
        strikers.sort_by_key(|s| s.0);
        // One that isn't destroyed stands between us and every attack: they
        // only do damage through a monster in Attack Position.
        if walls.iter().any(|w| self.stands(w.0)) {
            let weakest = walls.iter().filter(|w| w.2).map(|w| w.1).min();
            let through = |&(s, r): &(i32, CardRef)| {
                if self.duel.attacks_directly(r) { self.felt(self.me, Some(r), s) } else { weakest.map_or(0, |v| self.felt(self.me, Some(r), (s - v).max(0))) }
            };
            return damage + strikers.iter().map(through).sum::<i32>();
        }
        let mut walls: Vec<(i32, bool)> = walls.into_iter().map(|(_, v, a)| (v, a)).chain(extra.map(|v| (v, true))).collect();
        walls.sort_by_key(|w| std::cmp::Reverse(w.0));
        // They needn't clear our field: their strongest into our weakest
        // monsters in Attack Position.
        let weak = walls.iter().rev().filter(|w| w.1).map(|w| w.0);
        let past_walls = damage + strikers.iter().rev().zip(weak).map(|(&(s, r), v)| self.felt(self.me, Some(r), (s - v).max(0))).sum::<i32>();
        // Each wall takes the weakest striker that beats it.
        for (v, attack) in walls {
            let Some(i) = strikers.iter().position(|s| s.0 > v) else { return damage.max(past_walls) };
            if attack {
                damage += self.felt(self.me, Some(strikers[i].1), strikers[i].0 - v);
            }
            strikers.remove(i);
        }
        past_walls.max(damage + strikers.iter().map(|&(s, r)| self.felt(self.me, Some(r), s)).sum::<i32>())
    }

    /// The damage our attackers can do this turn: each of their monsters is
    /// taken by the weakest attacker that beats it and the rest attack
    /// directly. When one can't be cleared in battle, only what those that can
    /// attack directly do. 0 when we can't attack.
    /// `without`: monsters of theirs gone first; `extra`: ATK of attackers
    /// we'd add.
    pub fn planned_damage(&self, without: &[CardRef], extra: &[i32]) -> i32 {
        if !self.our_turn() || self.duel.turn < 2 || !matches!(self.phase(), Phase::Draw | Phase::Standby | Phase::Main1 | Phase::Battle) {
            return 0;
        }
        let left = self.attackers_left(self.me);
        let hit = |src: Option<CardRef>, n: i32| self.felt(self.op, src, n);
        let past: i32 = left.iter().filter(|&&r| self.duel.attacks_directly(r)).map(|&r| hit(Some(r), self.atk(r).max(0))).sum();
        let mut ours: Vec<(i32, Option<CardRef>)> =
            left.into_iter().map(|r| (self.atk(r).max(0), Some(r))).chain(extra.iter().map(|&n| (n, None))).collect();
        ours.sort_by_key(|s| s.0);
        let mut walls: Vec<CardRef> = self.monsters(self.op).into_iter().filter(|r| !without.contains(r)).collect();
        walls.sort_by_key(|&r| std::cmp::Reverse(self.power(r)));
        let mut damage = 0;
        for r in walls {
            // One we can't see could be anything.
            if self.known(r).is_none() || self.stands(r) {
                return past;
            }
            let Some(i) = ours.iter().position(|a| a.0 > self.power(r)) else { return past };
            if self.is_attack(r) {
                damage += hit(ours[i].1, ours[i].0 - self.power(r));
            }
            ours.remove(i);
        }
        past.max(damage + ours.iter().map(|&(n, r)| hit(r, n)).sum::<i32>())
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
