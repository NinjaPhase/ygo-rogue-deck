//! Rules added for Dark Crisis (DCR): summon conditions, the Archfiends'
//! dice, battle damage changes, Tribute memories and the like. The hooks
//! in the rest of the engine call these.


use super::*;
use crate::effects::Static;

/// What Dark Crisis's cards keep track of during a duel.
#[derive(Debug, Clone, Default)]
pub(super) struct DcrState {
    /// Cards going to the GY now have their effects negated (they were
    /// destroyed by battle with Guardian Baou).
    pub silencing: bool,
    /// The cards remembered by cards that left the field: (their controller,
    /// the card, what it remembered).
    pub gone_materials: Vec<(PlayerId, CardId, Vec<CardId>)>,
    /// The turn the next die roll is rolled again (Dice Re-Roll).
    pub reroll: Option<u32>,
    /// Monsters destroyed at the end of the Damage Step (Reflect Bounder).
    pub after_battle: Vec<(CardRef, CardId)>,
    /// The only monster the attacking player may attack: (that player, the
    /// monster, the turn) (Staunch Defender).
    pub forced_target: Option<(PlayerId, CardRef, CardId, u32)>,
    /// Monsters that can attack directly this turn, and the battle damage
    /// their direct attacks inflict (Checkmate, Dark Scorpion Combination).
    pub direct: Vec<(CardRef, CardId, u32, Option<i32>)>,
    /// Final Countdown: (who wins, at the end of which turn).
    pub countdowns: Vec<(PlayerId, u32)>,
    /// Cost Down: (the turn, how many Levels lower) for each player.
    pub level_down: [Option<(u32, u8)>; 2],
    /// Monsters that battled: (where, which card, the turn).
    pub battled: Vec<(CardRef, CardId, u32)>,
    /// The monster destroyed by battle in the last damage calculation was in
    /// Defense Position.
    pub killed_defender: bool,
    /// Monsters attacked this turn by each attacker: (attacker, its card,
    /// the attacked card, the turn) (Berserk Dragon).
    pub attack_all: Vec<(CardRef, CardId, CardId, u32)>,
    /// The face-up monsters on the field when the Spells of the current
    /// chain were activated.
    pub spell_witnesses: Vec<(CardRef, CardId)>,
}

impl Duel {
    /// Summon conditions printed on `id` (Guardians, Terrorking Archfiend,
    /// Tsukuyomi): `special` is a Special Summon, otherwise a Normal or
    /// Flip Summon (Setting is always allowed).
    pub(super) fn summon_rules_allow(&self, p: PlayerId, id: CardId, special: bool) -> bool {
        if id == 0 {
            return true;
        }
        let Some(c) = self.card(id) else { return true };
        c.effects.iter().all(|e| match e.trigger {
            Trigger::SummonCondition => self.conditions_hold(e, p, None, None),
            Trigger::NormalCondition => special || self.conditions_hold(e, p, None, None),
            Trigger::NoSpecial => !special,
            _ => true,
        })
    }

    /// A monster leaving the field: what it remembers stays known.
    pub(super) fn keep_materials(&mut self, p: PlayerId, m: &FieldCard) {
        if m.materials.is_empty() {
            return;
        }
        self.dcr.gone_materials.push((p, m.card, m.materials.clone()));
        let n = self.dcr.gone_materials.len();
        if n > 16 {
            self.dcr.gone_materials.drain(..n - 16);
        }
    }

    /// The Spell/Trap at `r` is about to leave the field: an Equip Spell
    /// leaving its monster (Morale Boost); what it remembers stays known
    /// (Different Dimension Gate).
    pub(super) fn equip_leaving(&mut self, r: CardRef) {
        let Some(f) = self.field_card(r).cloned() else { return };
        if f.equipped_to.is_some() && self.card(f.card).is_some_and(|c| c.kind == CardKind::Spell) {
            self.happen(EventKind::EquipLeft, r.player, None);
        }
        self.keep_materials(r.player, &f);
    }

    /// Statics of cards equipped to the monster at `r`.
    fn granted(&self, r: CardRef) -> Vec<Static> {
        self.statics()
            .into_iter()
            .filter(|(_, src, _)| field_equipped_to(self.field_card(*src)) == Some(r))
            .map(|(_, _, s)| s)
            .collect()
    }

    /// Roll a six-sided die for `player` (Dice Re-Roll rolls it again).
    pub(super) fn roll_die(&mut self, player: PlayerId, ev: &mut Vec<Event>) -> u8 {
        let mut roll: u8 = self.roll_d6(player);
        ev.push(Event::DiceRolled { player, result: roll });
        if self.dcr.reroll == Some(self.turn) {
            self.dcr.reroll = None;
            roll = self.roll_d6(player);
            ev.push(Event::DiceRolled { player, result: roll });
        }
        // Graceful & Skull Dice: the first die each turn.
        if self.players[player].dice_turn != Some(self.turn) {
            self.players[player].dice_turn = Some(self.turn);
            if self.holds(player, |s| *s == Static::GracefulDice) {
                let v = roll as i32 * 100;
                self.recover_lp(player, v, ev);
                let turn = self.turn;
                for z in 0..MONSTER_ZONES {
                    if let Some(m) = self.field_card_mut(CardRef::monster(player, z)).filter(|m| m.position.is_face_up()) {
                        m.boosts.push(crate::state::TempBoost { atk: -v, def: 0, until: Some(turn), battle: false, battle_phase: false, face_up: false });
                    }
                }
            }
        }
        roll
    }

    /// Before `link` resolves: the Archfiends roll to negate effects of the
    /// opponent's cards that target them (only with `dice`), and
    /// `negate_targeting` monsters (Gora Turtle of Illusion) and equips (Rod
    /// of Silence - Kay'est) negate Spells/Traps that target them. A negated
    /// card on the field is destroyed.
    pub(super) fn protected_from(&mut self, link: &Link, dice: bool, ev: &mut Vec<Event>) -> bool {
        if link.targets.is_empty() {
            return false;
        }
        let kind = self.card(link.card).map(|c| c.kind);
        let mut negate = false;
        let mut by = None;
        for (owner, src, s) in self.statics() {
            match s {
                Static::TargetDieNegate { rolls, filter } if dice && owner != link.player => {
                    let covered = link.targets.iter().any(|&(t, id)| {
                        t.loc == Location::Monster
                            && t.player == owner
                            && self.card_at(t) == Some(id)
                            && match &filter {
                                None => t == src,
                                Some(f) => self.matches(&CardFilter { include_self: true, ..CardFilter::clone(&f) }, owner, t, Some(src)),
                            }
                    });
                    // Let's Go Gambling: this roll comes before the link
                    // resolves (nothing can wait), so a roll that fails
                    // its owner is rolled again at once.
                    // Divine Gambler: its holder chooses the number (the
                    // link waits on the chain while they are asked).
                    let chosen = covered.then(|| self.sigf_archfiend_die(owner, src, &rolls)).flatten();
                    if covered && self.gambling.is_some() {
                        return false;
                    }
                    if let Some(n) = chosen {
                        ev.push(Event::DiceRolled { player: owner, result: n });
                        if rolls.contains(&n) {
                            negate = true;
                            by = self.card_at(src);
                            break;
                        }
                    } else if covered && {
                        let mut hit = rolls.contains(&self.roll_die(owner, ev));
                        if !hit && self.can_retry(owner) {
                            self.spend_retry(owner);
                            hit = rolls.contains(&self.roll_die(owner, ev));
                        }
                        hit
                    } {
                        negate = true;
                        by = self.card_at(src);
                        break;
                    }
                }
                Static::ShieldFromTargeting { equipped, spells_only, opponent } => {
                    let kind_ok = match kind {
                        Some(CardKind::Spell) => true,
                        Some(CardKind::Trap) => !spells_only,
                        _ => false,
                    };
                    if !kind_ok || link.source == src || (opponent && link.player == owner) {
                        continue;
                    }
                    let guarded = if equipped { field_equipped_to(self.field_card(src)) } else { Some(src) };
                    let Some(m) = guarded.filter(|m| self.field_card(*m).is_some_and(|f| f.position.is_face_up())) else {
                        continue;
                    };
                    if link.targets.iter().any(|&(t, id)| t == m && self.card_at(t) == Some(id)) {
                        negate = true;
                        by = self.card_at(src);
                        break;
                    }
                }
                _ => {}
            }
        }
        if negate {
            ev.push(Event::Negated { player: link.player, card: link.card, by });
            if is_field(link.source.loc) && self.card_at(link.source) == Some(link.card) {
                self.destroy(link.source, ev);
            }
        }
        negate
    }

    /// ATK the monster at `r` gains for damage calculation against the one
    /// at `other` (Mirage Knight).
    pub(super) fn battle_gain(&self, r: CardRef, other: CardRef) -> i32 {
        if !self.own_statics(r).contains(&Static::GainOpponentBaseAtk) {
            return 0;
        }
        self.card_at(other).and_then(|id| self.card(id)).map_or(0, |c| c.atk.max(0))
    }

    /// Whether the monster at `r` can't be destroyed by battle with the one
    /// at `other`.
    pub(super) fn battle_proof(&self, r: CardRef, other: CardRef) -> bool {
        // Rogue sigil Pure Chaos's `grant`.
        if self.field_card(r).is_some_and(|m| m.granted_battle_proof) {
            return true;
        }
        self.statics().into_iter().any(|(owner, src, s)| match s {
            Static::Indestructible { filter, battle: true, vs, same_atk, .. } => {
                self.protects(owner, src, &filter, r)
                    && vs.is_none_or(|f| self.matches(&CardFilter { include_self: true, ..*f }, owner, other, Some(src)))
                    && (!same_atk || self.atk(r) == self.atk(other))
            }
            _ => false,
        })
    }

    /// Whether `filter` (none: the card at `src` itself) covers the card at
    /// `r`.
    fn protects(&self, owner: PlayerId, src: CardRef, filter: &Option<Box<CardFilter>>, r: CardRef) -> bool {
        match filter {
            None => src == r,
            Some(f) => self.matches(&CardFilter { include_self: true, ..CardFilter::clone(f) }, owner, r, Some(src)),
        }
    }

    /// Whether the monster at `r` is shielded this turn (Amazoness Scouts).
    pub(super) fn shielded(&self, r: CardRef) -> bool {
        r.loc == Location::Monster && self.field_card(r).is_some_and(|m| m.shielded_turn == Some(self.turn))
    }

    /// Whether the effect resolving in `ctx` can't destroy the card at `v`.
    pub(super) fn effect_proof(&self, v: CardRef, ctx: &Ctx) -> bool {
        let kind = self.card(ctx.card).map(|c| c.kind);
        let targeted = ctx.chosen.iter().any(|(n, cards)| n != "cost" && cards.contains(&v));
        // White Hole.
        if v.loc == Location::Monster
            && ctx.link.is_some_and(|l| self.spared.iter().any(|&(i, p)| i == l && p == v.player))
        {
            return true;
        }
        if self.tlm_effect_proof(v) || self.shielded(v) {
            return true;
        }
        // Rogue sigil Seal of the Sun.
        if self.sigb_effect_proof(v) {
            return true;
        }
        self.statics().into_iter().any(|(owner, src, s)| match s {
            Static::Indestructible { filter, effect: true, spell_trap, opponent, untargeted, .. } => {
                self.protects(owner, src, &filter, v)
                    && (!spell_trap || kind.is_some_and(|k| k != CardKind::Monster))
                    && (!opponent || ctx.me != owner)
                    && (!untargeted || !targeted)
            }
            _ => false,
        })
    }

    /// Whether the monsters the one at `r` destroys by battle lose their
    /// effects (Guardian Baou, Wicked-Breaking Flamberge - Baou,
    /// Terrorking Archfiend).
    pub(super) fn silences(&self, r: CardRef) -> bool {
        self.own_statics(r).contains(&Static::NegateBattleVictims { equipped: false })
            || self.granted(r).contains(&Static::NegateBattleVictims { equipped: true })
    }

    /// The battle damage the monster at `by` inflicts on `to`, after the
    /// effects that change it.
    pub(super) fn adjust_battle_damage(&self, by: CardRef, to: PlayerId, amount: i32) -> i32 {
        if by.player == to || by.loc != Location::Monster {
            return amount;
        }
        let mut n = amount;
        let card = self.card_at(by);
        if matches!(self.attack, Some((a, AttackTarget::Direct)) if a == by)
            && let Some(d) = self
                .dcr
                .direct
                .iter()
                .rev()
                .find(|&&(r, id, turn, d)| r == by && Some(id) == card && turn == self.turn && d.is_some())
                .and_then(|e| e.3)
        {
            n = d;
        }
        for s in self.granted(by) {
            if let Static::EquippedBattleDamage { amount } = s {
                n = amount;
            }
        }
        if self.own_statics(by).contains(&Static::HalfBattleDamage) {
            n /= 2;
        }
        n
    }

    /// A Spell Card was activated: who saw it.
    /// `me` activated the Spell Card now at `at`.
    pub(super) fn spell_activated(&mut self, me: PlayerId, at: CardRef) {
        if self.chain.is_empty() {
            self.dcr.spell_witnesses.clear();
        }
        for p in 0..2 {
            for z in 0..MONSTER_ZONES {
                let r = CardRef::monster(p, z);
                if let Some(m) = self.field_card(r).filter(|m| m.position.is_face_up()) {
                    self.dcr.spell_witnesses.push((r, m.card));
                }
            }
        }
        // The happening's card is the Spell (Rogue sigil Agents of Heaven:
        // a Field Spell).
        self.happen(EventKind::SpellActivated, me, Some(at));
    }

    /// Face-up monsters that need a card no longer there are destroyed
    /// (Exodia Necross). Whether any was.
    pub(super) fn monsters_needing_cards(&mut self, ev: &mut Vec<Event>) -> bool {
        let mut changed = false;
        if !self.any_own_static(|s| matches!(s, Static::NeedsCard { .. })) {
            return changed;
        }
        for p in 0..2 {
            for z in 0..MONSTER_ZONES {
                let r = CardRef::monster(p, z);
                if !self.field_card(r).is_some_and(|m| m.position.is_face_up()) {
                    continue;
                }
                let gone = self.own_statics(r).into_iter().any(|s| match s {
                    Static::NeedsCard { filter } => self.candidates(&filter, p, Some(r)).is_empty(),
                    _ => false,
                });
                if gone {
                    self.destroy_monster(p, z, ev);
                    changed = true;
                }
            }
        }
        changed
    }

    /// Cestus of Dagla: the equipped monster's controller gains the battle
    /// damage it inflicted.
    pub(super) fn drain_battle_damage(&mut self, by: CardRef, to: PlayerId, amount: i32, ev: &mut Vec<Event>) {
        if by.player != to && by.loc == Location::Monster && self.granted(by).contains(&Static::EquippedDrain) {
            self.change_lp(by.player, amount, ev);
        }
    }

    /// Both monsters battled: their "after damage calculation" effects
    /// (D.D. Warrior Lady) wait to start.
    pub(super) fn spawn_battled(&mut self, a: CardRef, a_card: CardId, d: CardRef, d_card: CardId) {
        let turn = self.turn;
        self.dcr.battled.retain(|e| e.2 == turn);
        self.dcr.battled.push((a, a_card, turn));
        self.dcr.battled.push((d, d_card, turn));
        if self.card_at(a) == Some(a_card) && self.card_at(d) == Some(d_card) {
            self.spawn_trigger(a, a_card, Trigger::AfterDamageCalc, Some(d));
            self.spawn_trigger(d, d_card, Trigger::AfterDamageCalc, Some(a));
            // Their Equip Cards (Sword of Dragon's Soul).
            for (m, foe) in [(a, d), (d, a)] {
                for (eq_card, eq) in self.equips_of(m) {
                    if self.effect(eq_card, Trigger::EquippedBattled).is_some() {
                        self.spawn_trigger(eq, eq_card, Trigger::EquippedBattled, Some(foe));
                    }
                }
            }
        }
    }

    /// Anti-Spell Fragrance: whether the Spell at `source` may be activated
    /// (Set, and its controller's turn has come since).
    pub(super) fn spell_set_long_enough(&self, source: CardRef) -> bool {
        // Spell Sanctuary: Set first, and not activated the turn it was Set.
        if self.holds(source.player, |s| *s == Static::SpellSanctuary) {
            let Some(f) = self.field_card(source).filter(|_| is_field(source.loc)) else { return false };
            if !f.position.is_face_up() && f.placed_turn >= self.turn {
                return false;
            }
        }
        if !self.any_static(|_, _, s| *s == Static::SpellsMustBeSet) {
            return true;
        }
        if !is_field(source.loc) {
            return false;
        }
        let Some(f) = self.field_card(source) else { return false };
        if f.position.is_face_up() {
            return true;
        }
        let placed = f.placed_turn;
        self.turn > placed && (self.turn_player == source.player || self.turn >= placed + 2)
    }

    /// The end of the Damage Step: monsters doomed for it are destroyed.
    pub(super) fn destroy_after_battle(&mut self, ev: &mut Vec<Event>) {
        for (r, id) in std::mem::take(&mut self.dcr.after_battle) {
            if self.card_at(r) == Some(id) {
                self.destroy(r, ev);
            }
        }
    }

    /// Whether the monster at `r` can attack directly by an effect: for
    /// this turn (`direct_attack_this_turn`: Checkmate, Gear Golem), by an
    /// equip (Shooting Star Bow - Ceal, Opti-Camouflage Armor) or while its
    /// `direct_attack_while` conditions hold (Drillago, Rocket Jumper).
    pub(super) fn may_attack_directly(&self, r: CardRef) -> bool {
        let card = self.card_at(r);
        self.dcr.direct.iter().any(|&(d, id, turn, _)| d == r && Some(id) == card && turn == self.turn)
            || self.granted(r).contains(&Static::EquippedDirectAttack)
            || self.statics().into_iter().any(|(owner, src, s)| match s {
                Static::DirectAttackFor { filter } => self.matches(&filter, owner, r, Some(src)),
                _ => false,
            })
            || self.own_statics(r).into_iter().any(|s| match s {
                Static::DirectAttackWhile { needs, unless } => {
                    needs.is_none_or(|f| !self.candidates(&f, r.player, Some(r)).is_empty())
                        && unless.iter().all(|f| self.candidates(f, r.player, Some(r)).is_empty())
                }
                _ => false,
            })
    }

    /// Attack targets ruled out for the monster at `r`: all but Staunch
    /// Defender's monster, and those Berserk Dragon already attacked.
    pub(super) fn limit_attack_targets(&self, r: CardRef, out: &mut Vec<AttackTarget>) {
        if let Some((p, t, id, turn)) = self.dcr.forced_target
            && p == r.player
            && turn == self.turn
            && self.card_at(t) == Some(id)
        {
            out.retain(|a| *a == AttackTarget::Monster(t.idx));
        }
        if self.own_statics(r).contains(&Static::AttackAll) {
            let card = self.card_at(r);
            let hit: Vec<CardId> = self
                .dcr
                .attack_all
                .iter()
                .filter(|&&(a, id, _, turn)| a == r && Some(id) == card && turn == self.turn)
                .map(|e| e.2)
                .collect();
            let attacked = self.field_card(r).map_or(0, |m| m.attacks);
            out.retain(|a| match a {
                AttackTarget::Direct => attacked == 0,
                AttackTarget::Monster(z) => {
                    let t = CardRef::monster(opponent(r.player), *z);
                    self.card_at(t).is_none_or(|id| !hit.contains(&id))
                }
            });
        }
    }

    /// Whether the opponent's monsters can't attack the monster at `r`
    /// (Vilepawn Archfiend, Prickle Fairy).
    pub(super) fn unattackable(&self, r: CardRef) -> bool {
        self.statics().into_iter().any(|(owner, src, s)| match s {
            Static::Unattackable { filter } => self.matches(&filter, owner, r, Some(src)),
            _ => false,
        })
    }

    /// How many attacks the monster at `r` can declare, if an effect of
    /// these says so.
    pub(super) fn extra_attacks(&self, r: CardRef) -> Option<u32> {
        if self.own_statics(r).contains(&Static::AttackAll) {
            let attacks = self.field_card(r).map_or(0, |m| m.attacks);
            let mut targets = vec![AttackTarget::Direct];
            targets.extend((0..MONSTER_ZONES).filter(|&z| self.card_at(CardRef::monster(opponent(r.player), z)).is_some()).map(AttackTarget::Monster));
            if targets.len() > 1 {
                targets.retain(|t| *t != AttackTarget::Direct);
            }
            self.limit_attack_targets(r, &mut targets);
            return Some(if targets.is_empty() { attacks } else { attacks + 1 });
        }
        self.granted(r).contains(&Static::EquippedExtraAttack).then_some(2)
    }

    /// An attack was declared.
    pub(super) fn note_attack(&mut self, r: CardRef, card: CardId, defender: Option<CardId>) {
        self.dcr.after_battle.clear();
        let turn = self.turn;
        self.dcr.attack_all.retain(|e| e.3 == turn);
        if let Some(d) = defender {
            self.dcr.attack_all.push((r, card, d, turn));
        }
    }

    /// Maju Garzett's ATK: from the monsters Tributed for it.
    pub(super) fn tribute_atk(&self, r: CardRef) -> Option<i32> {
        let double = self.own_statics(r).into_iter().find_map(|s| match s {
            Static::AtkFromTributes { double } => Some(double),
            _ => None,
        })?;
        let m = self.field_card(r)?;
        if m.materials.is_empty() {
            return None;
        }
        let atks = m.materials.iter().map(|&id| self.card(id).map_or(0, |c| c.atk.max(0)));
        Some(if double { atks.max().unwrap_or(0) * 2 } else { atks.sum() })
    }

    /// Whether Spell effects (of `user`'s, if known) don't reach the
    /// monster at `r` because of another card (Non-Spellcasting Area, Dust
    /// Barrier; a Union, Lunatite).
    pub(super) fn spell_immune(&self, r: CardRef, user: Option<PlayerId>) -> bool {
        let union = self.equips_of(r).into_iter().any(|(id, _)| {
            self.card(id).is_some_and(|c| {
                c.is_monster() && c.effects.iter().any(|e| e.statics.contains(&Static::UnionSpellImmunity))
            })
        });
        union
            || self.statics().into_iter().any(|(owner, src, s)| match s {
                Static::SpellImmune { filter, opponent } => {
                    (!opponent || user.is_some_and(|u| u != owner)) && self.matches(&filter, owner, r, Some(src))
                }
                _ => false,
            })
    }

    /// Skill Drain: the face-up monster at `r` has its effects negated.
    /// `raw` is `raw_statics`, gathered by the caller.
    pub(super) fn skill_drained_in(&self, r: CardRef, raw: &[(PlayerId, CardRef, Static)]) -> bool {
        r.loc == Location::Monster
            && self.field_card(r).is_some_and(|m| m.position.is_face_up())
            && raw.iter().any(|(o, src, s)| {
                (*s == Static::NegateMonsterEffects && src.loc != Location::Monster && !self.negated_at(*src))
                    // Iron Silence: its holder's own monsters.
                    || (*s == Static::SilenceOwnMonsters && *o == r.player)
            })
    }

    /// Goblin of Greed: effects can't be activated by discarding.
    pub(super) fn discard_cost_blocked(&self, eff: &EffectDecl) -> bool {
        eff.cost.iter().any(|o| matches!(o, Operation::Discard { .. } | Operation::DiscardRandom { .. }))
            && self.any_static(|_, _, s| *s == Static::NoDiscardCost)
    }

    /// Whether the monster at `r` can be Tributed for a Tribute Summon.
    pub(super) fn tributable(&self, r: CardRef) -> bool {
        !self.own_statics(r).contains(&Static::NotTributeSummon) && self.may_be_tributed(r)
    }

    /// Whether the monster at `r` can be Tributed at all this turn (Mind
    /// Control).
    pub(super) fn may_be_tributed(&self, r: CardRef) -> bool {
        r.loc != Location::Monster || self.field_card(r).is_none_or(|m| m.no_tribute_turn != Some(self.turn))
    }

    /// How many Tributes `p` needs to Normal Summon `card` (Cost Down).
    pub(super) fn tributes_needed(&self, p: PlayerId, card: &CardData) -> usize {
        // The Egyptian and Wicked Gods (3); Tribute Free takes 1 off them
        // too.
        if let Some(n) = super::tlm::tlm_tributes_required(card) {
            return n.saturating_sub(self.ss_fewer_tributes(p, card.level));
        }
        // Anime Rule #3.
        if self.holds(p, |s| *s == Static::NoTributesNeeded) {
            return 0;
        }
        let down = match self.dcr.level_down[p] {
            Some((turn, by)) if turn == self.turn => by,
            _ => 0,
        };
        let level = card.level.saturating_sub(down);
        let n: usize = match level {
            0..=4 => 0,
            5 | 6 => 1,
            _ => 2,
        };
        // Rogue sigil Tribute Free.
        n.saturating_sub(self.ss_fewer_tributes(p, level))
    }

    /// Tribute Payment: how many more Tributes `p`'s Tribute Summons and
    /// Tribute Sets need (those needing none are left alone).
    pub(super) fn extra_tributes(&self, p: PlayerId) -> usize {
        self.statics()
            .iter()
            .map(|(o, _, s)| match s {
                Static::ExtraTributes { count } if *o == p => *count,
                _ => 0,
            })
            .sum()
    }

    /// Whether `p` can't Tribute Summon or Tribute Set at all (Fusion
    /// Fever, Tribute Payment amplified).
    pub(super) fn tribute_summons_barred(&self, p: PlayerId) -> bool {
        self.holds(p, |s| *s == Static::NoTributeSummon)
    }

    /// The damage the controller of the monster at `r` takes when it is
    /// destroyed (Ojama Token).
    pub(super) fn destroy_damage(&self, r: CardRef) -> Option<i32> {
        self.own_statics(r).into_iter().find_map(|s| match s {
            Static::DestroyDamage { amount } => Some(amount),
            _ => None,
        })
    }

    /// Blindly Loyal Goblin, Mataza the Zapper: control of it can't switch.
    pub(super) fn control_fixed(&self, r: CardRef) -> bool {
        r.loc == Location::Monster
            && self.own_statics(r).iter().any(|s| match s {
                Static::NoControlChange => true,
                Static::NoControlChangeWhile { needs } => !self.candidates(needs, r.player, Some(r)).is_empty(),
                _ => false,
            })
            // Rogue sigil Loyalty.
            || (r.loc == Location::Monster && self.sigb_control_fixed(r))
    }

    /// Final Countdown: at the end of its last turn, its user wins (both
    /// players at once: a draw).
    pub(super) fn countdown_over(&mut self, ev: &mut Vec<Event>) -> bool {
        let turn = self.turn;
        let due: Vec<PlayerId> = self.dcr.countdowns.iter().filter(|c| c.1 <= turn).map(|c| c.0).collect();
        if due.is_empty() {
            return false;
        }
        self.dcr.countdowns.retain(|c| c.1 > turn);
        let result = if due.contains(&0) && due.contains(&1) {
            DuelResult::Draw
        } else {
            DuelResult::Win { winner: due[0], reason: WinReason::FinalCountdown }
        };
        self.finish(result, ev);
        true
    }

    /// The conditions added for Dark Crisis.
    pub(super) fn dcr_condition(&self, c: &Condition, me: PlayerId, this: Option<CardRef>) -> bool {
        let field = this.and_then(|t| self.field_card(t));
        match c {
            Condition::LpBehind { by } => self.players[opponent(me)].lp - self.players[me].lp >= *by,
            Condition::SummonedThisTurn { flipped } => field.is_some_and(|m| {
                m.summoned_turn == Some(self.turn)
                    || (m.special && m.placed_turn == self.turn)
                    || (*flipped && m.flipped && m.position_changed_this_turn)
            }),
            Condition::BattledThisTurn => this.zip(field).is_some_and(|(t, m)| {
                self.dcr.battled.iter().any(|&(r, id, turn)| r == t && id == m.card && turn == self.turn)
            }),
            Condition::KilledDefender => self.dcr.killed_defender,
            Condition::SawSpell => this.zip(field).is_some_and(|(t, m)| self.dcr.spell_witnesses.contains(&(t, m.card))),
            _ => false,
        }
    }

    /// `{"select": "materials"}`: the remembered cards now in `zone`.
    pub(super) fn materials_in(&self, ctx: &Ctx, zone: Zone, controller: Controller) -> Vec<CardRef> {
        let here = ctx
            .zone_ref
            .or_else(|| self.locate_this(ctx))
            .and_then(|r| self.field_card(r))
            .filter(|f| f.card == ctx.card && !f.materials.is_empty())
            .map(|f| f.materials.clone());
        let mut left = here
            .or_else(|| self.dcr.gone_materials.iter().rev().find(|e| e.1 == ctx.card).map(|e| e.2.clone()))
            .unwrap_or_default();
        let mut out = Vec::new();
        for p in players_for(controller, ctx.me) {
            let pl = &self.players[p];
            let (pile, loc) = match zone {
                Zone::Grave => (&pl.graveyard, Location::Grave),
                Zone::Banished => (&pl.banished, Location::Banished),
                Zone::Hand => (&pl.hand, Location::Hand),
                Zone::Deck => (&pl.deck, Location::Deck),
                _ => continue,
            };
            for (i, id) in pile.iter().enumerate().rev() {
                if let Some(k) = left.iter().position(|x| x == id) {
                    left.remove(k);
                    out.push(CardRef::new(p, loc, i));
                }
            }
        }
        out
    }

    /// The card whose activation the resolving effect answered, wherever it
    /// is now (on the field, or in its GY).
    pub(super) fn answered_card(&self, ctx: &Ctx) -> Option<CardRef> {
        let l = self.chain.get(ctx.answers?)?;
        if self.card_at(l.source) == Some(l.card) {
            return Some(l.source);
        }
        (0..2).find_map(|p| self.relocate(CardRef::grave(p, 0), l.card))
    }

    /// The operations added for Dark Crisis; how many cards they acted on.
    pub(super) fn dcr_op(&mut self, op: &Operation, _picked: &[CardRef], ctx: &mut Ctx, ev: &mut Vec<Event>) -> usize {
        let me = ctx.me;
        let turn = self.turn;
        let first_monster = |d: &Self, sel: &Selector, ctx: &Ctx| d.select(sel, ctx).into_iter().find(|r| r.loc == Location::Monster);
        match op {
            Operation::EquipCard { what, to } => {
                let Some(eq) = self.select(what, ctx).into_iter().next() else { return 0 };
                let Some(t) = first_monster(self, to, ctx) else { return 0 };
                let Some(card) = self.card_at(eq) else { return 0 };
                if !self.card(card).is_some_and(|c| c.subtypes.contains(&Subtype::Equip)) || !self.can_equip(card, me, t) {
                    return 0;
                }
                let zr = if eq.loc == Location::SpellTrap && eq.player == me {
                    eq
                } else {
                    let Some(z) = self.players[me].free_spell_trap_zone() else { return 0 };
                    let Some((card, _, owner)) = self.take(eq, ev) else { return 0 };
                    let mut fc = FieldCard::new(card, Position::FaceUpAttack, turn);
                    fc.owner = (owner != me).then_some(owner);
                    self.players[me].spell_traps[z] = Some(fc);
                    CardRef::spell_trap(me, z)
                };
                // The monster may have moved if a card left the field.
                if self.card_at(t).is_none() {
                    return 0;
                }
                let st = self.players[me].spell_traps[zr.idx].as_mut().expect("placed");
                st.equipped_to = Some(t);
                st.counter = 0;
                ev.push(Event::Equip { player: me, card, to: t });
                self.equipped(zr, t, ev);
                1
            }
            Operation::Remember { what } => {
                let ids: Vec<CardId> = self.select(what, ctx).into_iter().filter_map(|r| self.card_at(r)).collect();
                let at = ctx.zone_ref.or_else(|| self.locate_this(ctx));
                match at.and_then(|r| self.field_card_mut(r)) {
                    Some(f) => {
                        f.materials = ids;
                        f.materials.len()
                    }
                    None => 0,
                }
            }
            Operation::AddCounters { what, count } => {
                let n = self.amount(count, ctx);
                let at: Vec<CardRef> = match what {
                    Some(sel) => self.select(sel, ctx),
                    None => ctx.zone_ref.or_else(|| self.locate_this(ctx)).into_iter().collect(),
                };
                let mut done = 0;
                for r in at {
                    // A card that holds Spell Counters (`spell_counter`): up to
                    // its limit (Magician's Force).
                    if self.holds_spell_counters(r) {
                        let room = self.counter_room(r);
                        if let Some(f) = self.field_card_mut(r) {
                            let before = f.spell_counters;
                            f.spell_counters = if n >= 0 {
                                f.spell_counters + (n as u32).min(room)
                            } else {
                                f.spell_counters.saturating_sub(n.unsigned_abs())
                            };
                            done += (f.spell_counters != before) as usize;
                        }
                        continue;
                    }
                    if let Some(f) = self.field_card_mut(r) {
                        f.counter = (f.counter as i64 + n as i64).max(0) as u32;
                        done += 1;
                    }
                }
                done
            }
            Operation::RerollDie => {
                self.dcr.reroll = Some(turn);
                1
            }
            Operation::DestroyAfterBattle { what } => {
                let cards: Vec<(CardRef, CardId)> =
                    self.select(what, ctx).into_iter().filter_map(|r| Some((r, self.card_at(r)?))).collect();
                let n = cards.len();
                self.dcr.after_battle.extend(cards);
                n
            }
            Operation::ForceAttackTarget { what } => {
                let Some(t) = first_monster(self, what, ctx) else { return 0 };
                let Some(id) = self.card_at(t) else { return 0 };
                self.dcr.forced_target = Some((opponent(t.player), t, id, turn));
                1
            }
            Operation::DirectAttackThisTurn { what, damage } => {
                let cards: Vec<(CardRef, CardId)> = self
                    .select(what, ctx)
                    .into_iter()
                    .filter(|r| r.loc == Location::Monster)
                    .filter_map(|r| Some((r, self.card_at(r)?)))
                    .collect();
                let n = cards.len();
                // Kept on the monster too, so it holds if control changes
                // (Jowls of Dark Demise).
                for &(r, _) in &cards {
                    if let Some(m) = self.field_card_mut(r) {
                        m.direct_turn = Some(turn);
                    }
                }
                self.dcr.direct.retain(|e| e.2 == turn);
                self.dcr.direct.extend(cards.into_iter().map(|(r, id)| (r, id, turn, *damage)));
                n
            }
            Operation::WinAfterTurns { turns } => {
                self.dcr.countdowns.push((me, turn + turns.saturating_sub(1)));
                1
            }
            Operation::SkipBattlePhase { to } => {
                for p in players_for(*to, me) {
                    let skip = if self.turn_player != p {
                        turn + 1
                    } else if matches!(self.phase, Phase::Draw | Phase::Standby | Phase::Main1 | Phase::Battle) {
                        turn
                    } else {
                        turn + 2
                    };
                    self.no_bp_turn[p] = Some(skip);
                    // Already in it: it ends.
                    if skip == turn && self.phase == Phase::Battle {
                        self.end_battle = true;
                    }
                }
                1
            }
            Operation::LevelDown { by } => {
                self.dcr.level_down[me] = Some((turn, *by));
                1
            }
            Operation::Unequip => {
                let Some(r) = ctx.zone_ref.or_else(|| self.locate_this(ctx)).filter(|r| r.loc == Location::SpellTrap) else {
                    return 0;
                };
                if self.card_at(r) != Some(ctx.card) || self.players[me].free_monster_zone().is_none() || !self.may_summon(me, ctx.card, true) {
                    return 0;
                }
                let Some((card, _, owner)) = self.take(r, ev) else { return 0 };
                let zone = self.players[me].free_monster_zone().expect("checked");
                let m = self.place_special(me, zone, card, false, owner, Position::FaceUpAttack, ev);
                self.spawn_summon_window(m);
                self.spawn_trigger(m, card, Trigger::SpecialSummoned, None);
                ctx.summoned.push(m);
                1
            }
            _ => 0,
        }
    }
}

impl Duel {
    /// After an effect destroyed these face-up monsters (where they were,
    /// which card): those destroyed together with the card their
    /// `destroyed_with` effect names start it from the GY (Andro Sphinx
    /// with Sphinx Teleia, for Theinen the Great Sphinx).
    pub(super) fn spawn_destroyed_with(&mut self, before: &[(CardRef, CardId)]) {
        let gone: Vec<(CardRef, CardId)> =
            before.iter().copied().filter(|&(r, id)| r.loc == Location::Monster && self.card_at(r) != Some(id)).collect();
        if gone.len() < 2 {
            return;
        }
        let tp = self.turn_player;
        for p in [tp, opponent(tp)] {
            let had = |id: CardId| gone.iter().any(|&(r, c)| r.player == p && c == id);
            let pl = &self.players[p];
            let watching: Vec<(CardRef, CardId, [CardId; 2])> = pl
                .hand
                .iter()
                .enumerate()
                .map(|(i, &c)| (CardRef::hand(p, i), c))
                .chain(pl.deck.iter().enumerate().map(|(i, &c)| (CardRef::new(p, Location::Deck, i), c)))
                .filter_map(|(r, c)| {
                    let ids = self.card(c)?.effects.iter().find_map(|e| match e.trigger {
                        Trigger::BothDestroyed { ids } => Some(ids),
                        _ => None,
                    })?;
                    Some((r, c, ids))
                })
                .collect();
            for (r, c, ids) in watching {
                if had(ids[0]) && had(ids[1]) {
                    self.spawn_trigger(r, c, Trigger::BothDestroyed { ids }, None);
                }
            }
        }
    }
}
