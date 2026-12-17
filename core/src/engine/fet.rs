//! Flaming Eternity (FET): the engine features its cards need (Pole
//! Position, Deck Devastation Virus, Cross Counter, the Hex-Sealed Fusions,
//! Behemoth the King of All Animals ...), kept apart from the rest of the
//! engine, which calls these hooks.

use super::*;
use super::ops::OpFlow;
use crate::effects::Static;

/// What FET's cards keep track of during a duel.
#[derive(Debug, Clone, Default)]
pub(super) struct FetState {
    /// Monsters that inflicted battle damage by a direct attack: (where,
    /// the card, the turn) (Silent Swordsman LV5).
    direct_hits: Vec<(CardRef, CardId, u32)>,
    /// The monster whose battle damage to the opponent is doubled in the
    /// current battle: (it, the card, the turn) (Cross Counter).
    doubled: Option<(CardRef, CardId, u32)>,
    /// The turn each player can't declare attacks in (Threatening Roar).
    no_attacks: [Option<u32>; 2],
    /// The turn in whose Draw Phase each player can't draw (Penalty Game!).
    no_draw: [Option<u32>; 2],
    /// Draws shown and checked: (the user, the player drawing, the last
    /// turn, the cards destroyed) (Deck Devastation Virus).
    draw_watches: Vec<(PlayerId, PlayerId, u32, CardFilter)>,
    /// The face-up monsters with the highest ATK, as last worked out
    /// (Pole Position's EVENT_ADJUST).
    top_atk: Vec<(CardRef, CardId)>,
    /// A face-up Pole Position whose effects weren't negated left the
    /// field: the monsters with the highest ATK are destroyed.
    top_atk_doomed: bool,
}

impl Duel {
    // ------------------------------------------------------------- conditions

    pub(super) fn fet_condition(&self, c: &Condition, this: Option<CardRef>, trigger_card: Option<CardRef>) -> bool {
        match c {
            Condition::TriggerIsThis => this.is_some() && trigger_card == this,
            Condition::DirectHitLastTurn => {
                let Some(t) = this else { return false };
                let card = self.card_at(t);
                self.fet
                    .direct_hits
                    .iter()
                    .any(|&(r, id, turn)| r == t && card == Some(id) && turn < self.turn && self.turn - turn <= 2)
            }
            _ => false,
        }
    }

    /// The parts of a filter FET added (see `CardFilter`).
    pub(super) fn fet_matches(&self, f: &CardFilter, r: CardRef, this: Option<CardRef>) -> bool {
        if f.top_atk && !self.card_at(r).is_some_and(|id| self.fet.top_atk.contains(&(r, id))) {
            return false;
        }
        if let Some(each) = f.atk_max_counters {
            let counters = this.and_then(|t| self.field_card(t)).map_or(0, |m| m.spell_counters) as i32;
            let atk = if self.field_card(r).is_some() {
                self.atk(r)
            } else {
                self.card_at(r).and_then(|id| self.card(id)).map_or(0, |c| c.atk)
            };
            if counters == 0 || atk > counters * each {
                return false;
            }
        }
        true
    }

    /// Whether the monster at `c` is listed by name as a Fusion Material on
    /// the Fusion Monster at `fusion` (Centrifugal Field).
    pub(super) fn fet_listed_material(&self, fusion: Option<CardRef>, c: CardRef) -> bool {
        let Some(fid) = fusion.and_then(|f| self.card_at(f)) else { return false };
        let Some(id) = self.card_at(c) else { return false };
        self.effect(fid, Trigger::Fusion).is_some_and(|e| e.materials.iter().any(|m| m.ids.contains(&id)))
    }

    /// How many Spell Counters an effect removes for its first target's ATK:
    /// one for each `each` (rounded up), at least 1 (Blast Magician).
    pub(super) fn fet_counters_for(&self, ctx: &Ctx, each: i32) -> u32 {
        let target = ctx
            .chosen
            .iter()
            .find(|(n, v)| n != "cost" && !v.is_empty())
            .and_then(|(_, v)| v.first().copied());
        let atk = target.map_or(0, |t| self.atk(t)).max(0);
        ((atk + each - 1) / each.max(1)).max(1) as u32
    }

    // ------------------------------------------------------------- battle

    /// Battle damage `by`'s card dealt to `to`: a direct attack is noted
    /// (Silent Swordsman LV5).
    pub(super) fn fet_battle_damage(&mut self, by: CardRef, card: CardId, to: PlayerId) {
        if by.player == to || self.attack != Some((by, AttackTarget::Direct)) {
            return;
        }
        let turn = self.turn;
        self.fet.direct_hits.retain(|&(r, _, t)| r != by && turn - t <= 2);
        self.fet.direct_hits.push((by, card, turn));
    }

    /// Battle damage as Cross Counter changes it: doubled for the monster
    /// it was used for, on the opponent.
    pub(super) fn fet_adjust_battle_damage(&self, a_ref: CardRef, d_ref: Option<CardRef>, to: PlayerId, amount: i32) -> i32 {
        let Some((r, id, turn)) = self.fet.doubled else { return amount };
        let in_battle = r == a_ref || Some(r) == d_ref;
        if in_battle && turn == self.turn && self.card_at(r) == Some(id) && to != r.player {
            amount * 2
        } else {
            amount
        }
    }

    /// The Damage Step ended.
    pub(super) fn fet_battle_over(&mut self) {
        self.fet.doubled = None;
    }

    /// Whether `p` can't declare attacks now (Threatening Roar).
    pub(super) fn fet_attacks_blocked(&self, p: PlayerId) -> bool {
        self.fet.no_attacks[p] == Some(self.turn)
    }

    /// How many attacks Armed Samurai - Ben Kei gets: one more for each Equip
    /// Card equipped to it.
    pub(super) fn fet_extra_attacks(&self, r: CardRef) -> u32 {
        if self.own_statics(r).contains(&Static::ExtraAttackPerEquip) {
            self.equips_of(r).len() as u32
        } else {
            0
        }
    }

    // ------------------------------------------------------------- summons

    /// The fewer Tributes `card` may also be Normal Summoned or Set with
    /// (Behemoth the King of All Animals).
    pub(super) fn fet_reduced_tributes(&self, card: &CardData) -> Option<usize> {
        card.effects.iter().flat_map(|e| e.statics.iter()).find_map(|s| match s {
            Static::ReducedTributes { tributes, .. } => Some(*tributes),
            _ => None,
        })
    }

    /// `p` Normal Summoned or Set the monster at `zone` with `tributes`
    /// Tributes: with the fewer its card allows, its original ATK changes
    /// (Behemoth the King of All Animals).
    pub(super) fn fet_summoned_from_hand(&mut self, p: PlayerId, zone: usize, tributes: usize) {
        let r = CardRef::monster(p, zone);
        let Some(card) = self.card_at(r).and_then(|id| self.card(id)).cloned() else { return };
        let reduced = card.effects.iter().flat_map(|e| e.statics.iter()).find_map(|s| match s {
            Static::ReducedTributes { tributes, base_atk } => Some((*tributes, *base_atk)),
            _ => None,
        });
        if let Some((n, atk)) = reduced
            && tributes == n
            && n < self.tributes_needed(p, &card)
            && let Some(m) = self.field_card_mut(r)
        {
            m.base_atk_set = Some((atk, u32::MAX));
        }
    }

    /// The Hex-Sealed Fusions' picks: a Fusion Monster in `me`'s Extra
    /// Deck matching `fusion`, then its materials from `me`'s Monster
    /// Zones, `source` among them.
    pub(super) fn fet_hex_options(&self, me: PlayerId, source: CardRef, fusion: Option<&CardFilter>) -> Vec<Vec<CardRef>> {
        if !self.can_tribute() || !self.may_summon(me, 0, true) {
            return Vec::new();
        }
        let pool: Vec<CardRef> = (0..MONSTER_ZONES)
            .map(|z| CardRef::monster(me, z))
            .filter(|&r| self.card_at(r).is_some() && self.tributable(r))
            .collect();
        if !pool.contains(&source) {
            return Vec::new();
        }
        let pl = &self.players[me];
        let mut out = Vec::new();
        let mut seen = Vec::new();
        for (i, &id) in pl.extra.iter().enumerate() {
            if seen.contains(&id) {
                continue;
            }
            seen.push(id);
            let at = CardRef::extra(me, i);
            if fusion.is_some_and(|f| !self.matches(f, me, at, None)) || !self.may_summon(me, id, true) {
                continue;
            }
            let Some(eff) = self.effect(id, Trigger::Fusion) else { continue };
            let mut sets: Vec<Vec<CardRef>> = vec![vec![]];
            for m in &eff.materials {
                let mut next = Vec::new();
                for s in &sets {
                    for &r in &pool {
                        if !s.contains(&r) && (self.matches(m, me, r, None) || self.ast_substitutes(m, r, s)) {
                            let mut v = s.clone();
                            v.push(r);
                            next.push(v);
                        }
                    }
                }
                sets = next;
            }
            for mats in sets.into_iter().filter(|s| s.contains(&source)) {
                let mut v = vec![at];
                v.extend(mats);
                out.push(v);
                if out.len() >= MAX_OPTIONS {
                    return out;
                }
            }
        }
        out
    }

    /// The Hex-Sealed Fusions: the Fusion Monster picked (its materials were
    /// Tributed as the cost) is Special Summoned.
    pub(super) fn fet_hex_summon(&mut self, me: PlayerId, ctx: &Ctx, ev: &mut Vec<Event>) -> usize {
        let fusion = ctx
            .chosen
            .iter()
            .find(|(n, _)| n == "fusion")
            .and_then(|(_, v)| v.first().copied())
            .filter(|r| r.loc == Location::Extra);
        let Some(fusion) = fusion else { return 0 };
        let Some(card) = self.card_at(fusion) else { return 0 };
        let Some(zone) = self.players[me].free_monster_zone() else { return 0 };
        self.players[me].extra.remove(fusion.idx);
        let r = self.place_special(me, zone, card, false, me, Position::FaceUpAttack, ev);
        self.spawn_summon_window(r);
        self.spawn_trigger(r, card, Trigger::SpecialSummoned, None);
        1
    }

    // ------------------------------------------------------------- draws

    /// Whether `p` can't draw now (Penalty Game!: in that Draw Phase).
    pub(super) fn fet_draw_blocked(&self, p: PlayerId) -> bool {
        self.phase == Phase::Draw && self.turn_player == p && self.fet.no_draw[p] == Some(self.turn)
    }

    /// `p` just drew the card at `at`: Deck Devastation Virus shows it, and
    /// destroys it if it matches.
    pub(super) fn fet_drew(&mut self, p: PlayerId, at: CardRef, ev: &mut Vec<Event>) {
        let turn = self.turn;
        self.fet.draw_watches.retain(|w| w.2 >= turn);
        let watches: Vec<(PlayerId, CardFilter)> =
            self.fet.draw_watches.iter().filter(|w| w.1 == p).map(|w| (w.0, w.3.clone())).collect();
        for (user, f) in watches {
            let Some(card) = self.card_at(at) else { return };
            ev.push(Event::Revealed { player: p, card });
            if self.matches(&f, user, at, None) {
                self.destroy(at, ev);
                return;
            }
        }
    }

    /// A card in the hand is destroyed (Deck Devastation Virus).
    pub(super) fn fet_destroy_in_hand(&mut self, r: CardRef, ev: &mut Vec<Event>) {
        let Some(card) = self.card_at(r) else { return };
        self.players[r.player].hand.remove(r.idx);
        self.put_in_grave(r.player, card, false, r, ev);
        ev.push(Event::Destroyed { player: r.player, card, battle: false });
    }

    // ------------------------------------------------------------- the field

    /// A Spell/Trap Card is leaving the field from `r`: a face-up Pole
    /// Position whose effects aren't negated takes the monsters with the
    /// highest ATK with it.
    pub(super) fn fet_spell_trap_leaving(&mut self, r: CardRef) {
        let leaves = self.field_card(r).is_some_and(|f| f.position.is_face_up())
            && self.own_statics(r).contains(&Static::DestroyTopAtkOnLeaving)
            && !self.negated_at(r);
        if leaves {
            self.fet.top_atk_doomed = true;
        }
    }

    /// The face-up monsters with the highest ATK on the field now.
    fn top_atk_now(&self) -> Vec<(CardRef, CardId)> {
        let monsters: Vec<(CardRef, CardId, i32)> = (0..2)
            .flat_map(|p| (0..MONSTER_ZONES).map(move |z| CardRef::monster(p, z)))
            .filter_map(|r| {
                let m = self.field_card(r).filter(|m| m.position.is_face_up())?;
                Some((r, m.card, self.atk(r)))
            })
            .collect();
        let best = monsters.iter().map(|m| m.2).max();
        monsters.into_iter().filter(|m| Some(m.2) == best).map(|m| (m.0, m.1)).collect()
    }

    /// Between actions (EVENT_ADJUST): Pole Position's group is worked out
    /// again, and a Pole Position that left takes it. Whether anything
    /// was destroyed.
    pub(super) fn fet_check_state(&mut self, ev: &mut Vec<Event>) -> bool {
        let mut changed = false;
        if std::mem::take(&mut self.fet.top_atk_doomed) {
            for (r, id) in self.top_atk_now() {
                if self.card_at(r) == Some(id) {
                    self.destroy(r, ev);
                    changed = true;
                }
            }
        }
        let watched = self.any_static(|_, _, s| *s == Static::DestroyTopAtkOnLeaving);
        self.fet.top_atk = Vec::new();
        if watched {
            self.fet.top_atk = self.top_atk_now();
        }
        changed
    }

    /// `tp`'s Standby Phase: lasting cards that count Standby Phases count
    /// it, and go once their time is up (Swords of Concealing Light).
    pub(super) fn fet_count_standby(&mut self, tp: PlayerId, ev: &mut Vec<Event>) {
        for p in 0..2 {
            for z in 0..SPELL_TRAP_ZONES {
                let Some(st) = &self.players[p].spell_traps[z] else { continue };
                let Some(lasts) = self.card(st.card).and_then(|c| c.effects.iter().find_map(|e| e.lasts)) else {
                    continue;
                };
                if !lasts.standby || !st.position.is_face_up() || !players_for(lasts.of, p).contains(&tp) {
                    continue;
                }
                let st = self.players[p].spell_traps[z].as_mut().expect("checked");
                st.counter += 1;
                if st.counter >= lasts.end_phases {
                    self.destroy_spell_trap(p, z, ev);
                }
            }
        }
    }

    // ------------------------------------------------------------- operations

    pub(super) fn fet_op(&mut self, op: &Operation, me: PlayerId, picked: Vec<CardRef>) -> OpFlow {
        let turn = self.turn;
        match op {
            Operation::NegateEffects { .. } => {
                for r in &picked {
                    if let Some(m) = self.field_card_mut(*r).filter(|_| r.loc == Location::Monster) {
                        m.negated = true;
                    }
                }
                return OpFlow::Next(picked.len());
            }
            Operation::DoubleBattleDamageNow => {
                if let Some((a, AttackTarget::Monster(z))) = self.attack {
                    let d = CardRef::monster(opponent(a.player), z);
                    let mine = if a.player == me { a } else { d };
                    if let Some(id) = self.card_at(mine) {
                        self.fet.doubled = Some((mine, id, turn));
                    }
                }
            }
            Operation::NoAttacksThisTurn { to } => {
                for p in players_for(*to, me) {
                    self.fet.no_attacks[p] = Some(turn);
                }
            }
            Operation::NoDrawNextDrawPhase { to } => {
                for p in players_for(*to, me) {
                    self.fet.no_draw[p] = Some(if p == self.turn_player { turn + 2 } else { turn + 1 });
                }
            }
            Operation::DestroyDraws { to, turns, filter } => {
                for p in players_for(*to, me) {
                    let first = if p == self.turn_player { turn } else { turn + 1 };
                    let last = first + 2 * turns.saturating_sub(1);
                    self.fet.draw_watches.push((me, p, last, filter.clone()));
                }
            }
            _ => {}
        }
        OpFlow::Next(1)
    }
}
