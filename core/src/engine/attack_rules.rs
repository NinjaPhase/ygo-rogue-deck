//! Who may attack, what, and how often.

use super::*;

impl Duel {
    /// Whether `p`'s monsters may attack (no effect stops all of them).
    pub fn can_attack(&self, p: PlayerId) -> bool {
        !self.fet_attacks_blocked(p)
            && !self.statics().iter().any(|(owner, _, s)| {
            matches!(s, Static::NoAttack { controller, filter: None } if players_for(*controller, *owner).contains(&p))
        })
    }

    /// Whether the turn player may enter a second Battle Phase now
    /// (Weather Report, EFFECT_BP_TWICE).
    pub(super) fn can_battle_again(&self, tp: PlayerId) -> bool {
        let p = &self.players[tp];
        p.bp_twice_turn == Some(self.turn) && p.battle_phases == 1 && !self.no_battle_phase(tp)
    }

    /// Whether one of the turn player's monsters could declare an attack in
    /// a new Battle Phase now (for the AI: Weather Report's second one).
    pub fn could_attack(&self) -> bool {
        let tp = self.turn_player;
        (0..MONSTER_ZONES).any(|z| {
            let r = CardRef::monster(tp, z);
            self.attack_position(r)
                && self.may_attack(r)
                && !self.attack_targets(z).is_empty()
        })
    }

    /// How many attacks the monster at `r` can declare each Battle Phase.
    pub(super) fn max_attacks(&self, r: CardRef) -> u32 {
        let Some(m) = self.field_card(r) else { return 1 };
        // Diffusion Wave-Motion: as many as the opponent has monsters.
        if m.attack_all_turn == Some(self.turn) {
            return m.attacks + 1;
        }
        let statics = self.own_statics(r);
        // Berserker's Pact: one more than it otherwise could.
        let bonus = statics.iter().filter(|s| **s == Static::BonusAttack).count() as u32;
        // Berserk Dragon, Asura Priest: each of the opponent's monsters once;
        // other extra attacks dcr keeps track of.
        if let Some(n) = self.extra_attacks(r) {
            return n + bonus;
        }
        // EFFECT_EXTRA_ATTACK: values don't add up; the largest counts.
        let this_turn = m.extra_attack.filter(|&(t, _)| t == self.turn).map_or(0, |(_, n)| n);
        let lasting = statics.iter().any(|s| match s {
            Static::ExtraAttack { needs } => needs.as_ref().is_none_or(|f| !self.candidates(f, r.player, Some(r)).is_empty()),
            _ => false,
        }) || self.sigc_extra_attack(r);
        // Armed Samurai - Ben Kei: one more for each Equip Card.
        1 + this_turn.max(lasting as u32).max(self.fet_extra_attacks(r)) + bonus
    }

    /// Whether the monster at `r` can attack in its position: Attack
    /// Position, or face-up Defense Position with Shield Bash.
    pub(super) fn attack_position(&self, r: CardRef) -> bool {
        self.field_card(r).is_some_and(|m| {
            m.position.is_attack() || (m.position.is_face_up() && self.own_statics(r).iter().any(|s| matches!(s, Static::DefenseAttack { .. })))
        })
    }

    /// Whether the turn player has a monster that could attack now
    /// (Berserker's Pact's Battle Phase).
    pub(super) fn must_battle_now(&self, tp: PlayerId) -> bool {
        self.turn > 1
            && !self.no_battle_phase(tp)
            && (0..MONSTER_ZONES).any(|z| {
                let r = CardRef::monster(tp, z);
                self.attack_position(r)
                    && self.field_card(r).is_some_and(|m| m.attacks < self.max_attacks(r))
                    && self.may_attack(r)
                    && !self.attack_targets(z).is_empty()
            })
    }

    /// Whether the opponent's monster at `r` is shielded from attacks now
    /// (A Feint Plan; Marauding Captain and Amazoness Tiger,
    /// EFFECT_CANNOT_SELECT_BATTLE_TARGET).
    pub(super) fn attack_shielded(&self, r: CardRef) -> bool {
        self.attack_shields
            .iter()
            .any(|(turn, p, f)| *turn == self.turn && *p == r.player && self.matches(f, *p, r, None))
            || self.statics().into_iter().any(|(owner, src, s)| match s {
                Static::ProtectFromAttack { filter } => owner == r.player && self.matches(&filter, owner, r, Some(src)),
                _ => false,
            })
            // Rogue sigils Protect the Weak, Sacrifice the Weak.
            || self.sigb_guarded(r)
    }

    /// Whether the monster at `r` can be chosen as an attack target.
    pub(super) fn attackable(&self, r: CardRef) -> bool {
        !self.unattackable(r)
            && !self.own_statics(r).into_iter().any(|s| match s {
            Static::CannotBeAttacked { needs } => needs.is_none_or(|f| !self.candidates(&f, r.player, Some(r)).is_empty()),
            _ => false,
        })
    }

    /// Whether the monster at `r` can't change its battle position now.
    pub(super) fn position_fixed(&self, r: CardRef) -> bool {
        let Some(m) = self.field_card(r) else { return false };
        m.position_locked_until.is_some_and(|t| t >= self.turn)
            || self.positions_locked_turn == Some(self.turn)
            || self.still_face_up(m.pos_bound_by)
            || self.ast_position_fixed(r)
            || self.statics().into_iter().any(|(owner, src, s)| match s {
                Static::NoPositionChange { filter } => self.matches(&filter, owner, r, Some(src)),
                _ => false,
            })
    }

    /// Whether the card `bound` names is still face-up where it was.
    pub(super) fn still_face_up(&self, bound: Option<(CardRef, CardId)>) -> bool {
        bound.is_some_and(|(src, card)| self.field_card(src).is_some_and(|f| f.card == card && f.position.is_face_up()))
    }

    /// Whether the monster at `r` may declare an attack (ignoring whether
    /// it already did).
    pub fn may_attack(&self, r: CardRef) -> bool {
        let Some(m) = self.field_card(r) else { return false };
        if !self.can_attack(r.player)
            || m.no_attack_turn == Some(self.turn)
            || m.no_attack_until.is_some_and(|t| self.turn <= t)
            || self.still_face_up(m.bound_by)
            || self.sod_no_attack(m.card)
            // Conscription Drum.
            || (m.normal_summon_turn == Some(self.turn) && self.holds(r.player, |s| *s == Static::NoAttackNormalSummonTurn))
        {
            return false;
        }
        if self.ast_attack_blocked(r) {
            return false;
        }
        let stopped = self.statics().into_iter().any(|(owner, src, s)| match s {
            Static::NoAttack { controller, filter: Some(f) } => {
                players_for(controller, owner).contains(&r.player) && self.matches(&f, owner, r, Some(src))
            }
            _ => false,
        });
        if stopped {
            return false;
        }
        let (lp, mill) = self.attack_costs(r);
        if self.players[r.player].lp < lp || self.players[r.player].deck.len() < mill {
            return false;
        }
        // Insect Queen: another monster to Tribute.
        if self.own_statics(r).iter().any(|s| matches!(s, Static::AttackCost { tribute: true, .. }))
            && !(0..MONSTER_ZONES).map(|z| CardRef::monster(r.player, z)).any(|t| {
                t != r && self.card_at(t).is_some() && self.can_tribute() && self.may_be_tributed(t)
            })
        {
            return false;
        }
        // Toons can't attack in the turn they were Special Summoned
        // (Rogue sigil Toon Kingdom: they can).
        if m.placed_turn == self.turn && m.special && self.own_statics(r).contains(&Static::NoAttackSummonTurn) && !self.sigf_summon_turn_attack(r) {
            return false;
        }
        // Vengeful Bog Spirit: not in the turn it was Summoned.
        if m.placed_turn == self.turn && self.any_static(|_, _, s| *s == Static::NoAttackOnSummonTurn) {
            return false;
        }
        // Armor Exe: not in the turn it was Normal, Flip or Special
        // Summoned.
        if (m.summoned_turn == Some(self.turn) || (m.special && m.placed_turn == self.turn))
            && self.own_statics(r).contains(&Static::NoAttackWhenSummoned)
            && !self.sigf_summon_turn_attack(r)
        {
            return false;
        }
        // Ultimate Obedient Fiend, Cave Dragon: only while its conditions
        // hold.
        let blocked = self.own_statics(r).into_iter().any(|s| match s {
            Static::AttackOnlyIf { cond } => !cond.iter().all(|c| self.condition_holds(c, r.player, Some(r), None, &[])),
            _ => false,
        });
        if blocked {
            return false;
        }
        // The Dark Door: one attack per Battle Phase.
        if self.any_static(|_, _, s| *s == Static::OneAttackPerBattlePhase)
            && self.players[r.player].monsters.iter().flatten().any(|m| m.attacked_this_turn)
        {
            return false;
        }
        // Equips that stop it attacking.
        !self.statics().into_iter().any(|(owner, src, s)| match s {
            Static::EquippedNoAttack { only } => {
                self.field_card(src).and_then(|f| f.equipped_to) == Some(r)
                    && only.is_none_or(|f| self.matches(&f, owner, r, None))
            }
            _ => false,
        })
    }

    /// What attacking with the monster at `r` costs its controller: LP and
    /// cards from the top of their Deck (its own cost, Toll, Gravekeeper's
    /// Servant).
    pub(super) fn attack_costs(&self, r: CardRef) -> (i32, usize) {
        let mut lp: i32 = self
            .own_statics(r)
            .into_iter()
            .filter_map(|s| match s {
                Static::AttackCost { lp, .. } => Some(lp),
                _ => None,
            })
            .sum();
        let mut mill = 0;
        for (owner, _, s) in self.statics() {
            if let Static::AttackTax { controller, lp: n, mill: m } = s
                && players_for(controller, owner).contains(&r.player)
            {
                lp += n;
                mill += m;
            }
        }
        (lp, mill)
    }

    /// The position the monster at `r` is locked in, if any.
    pub fn locked(&self, r: CardRef) -> Option<BattlePosition> {
        self.field_card(r).filter(|m| m.position.is_face_up())?;
        self.statics().into_iter().find_map(|(owner, _, s)| match s {
            Static::LockPosition { filter, to } if self.matches(&filter, owner, r, None) => Some(to),
            _ => None,
        })
    }
}
