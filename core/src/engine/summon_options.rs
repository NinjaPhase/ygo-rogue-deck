//! Summoning procedures: Fusion, Ritual and Tribute options, and the summon actions.

use super::*;
use crate::action::SPELL_TRAP_TRIBUTE;

impl Duel {
    /// Polymerization's targets: a Fusion Monster in `me`'s Extra Deck, then
    /// one material for each of its `materials`, from the hand or field (or
    /// the zones in `from`: Rogue sigils Fusion Time, Soul Fusion).
    /// Whether `me`'s Fusion Summon of the Fusion Monster at `fusion` (in
    /// the Extra Deck) can use GY materials, banishing them all (Cybernetic
    /// Fusion Support).
    pub(super) fn fusion_banishes(&self, me: PlayerId, fusion: CardRef) -> bool {
        self.players[me].fusion_banish.as_ref().is_some_and(|(turn, f)| {
            *turn == self.turn && self.matches(&CardFilter { include_self: true, ..f.clone() }, me, fusion, None)
        })
    }

    pub(super) fn fusion_options(&self, me: PlayerId, from: &[Zone]) -> Vec<Vec<CardRef>> {
        let pl = &self.players[me];
        let from = if from.is_empty() { &[Zone::Hand, Zone::Monster][..] } else { from };
        let pool: Vec<CardRef> = self
            .ss_own_refs(me, from)
            .into_iter()
            .filter(|&r| self.card_at(r).and_then(|id| self.card(id)).is_some_and(|c| c.is_monster()))
            .collect();
        // Cybernetic Fusion Support: monsters in the GY too.
        let with_grave: Vec<CardRef> = pool
            .iter()
            .copied()
            .chain(
                self.ss_own_refs(me, &[Zone::Grave])
                    .into_iter()
                    .filter(|&r| !pool.contains(&r) && self.card_at(r).and_then(|id| self.card(id)).is_some_and(|c| c.is_monster())),
            )
            .collect();
        let mut out = Vec::new();
        let mut seen = Vec::new();
        for (i, &id) in pl.extra.iter().enumerate() {
            if seen.contains(&id) {
                continue;
            }
            seen.push(id);
            let Some(eff) = self.effect(id, Trigger::Fusion) else { continue };
            let pool = if self.fusion_banishes(me, CardRef::extra(me, i)) { &with_grave } else { &pool };
            // Fusion Gate: any monster as any material.
            let any = self.sigf_any_material(me, CardRef::extra(me, i));
            let mut sets: Vec<Vec<CardRef>> = vec![vec![]];
            for m in &eff.materials {
                let mut next = Vec::new();
                for s in &sets {
                    for &r in pool {
                        if !s.contains(&r) && (any || self.matches(m, me, r, None) || self.ast_substitutes(m, r, s)) {
                            let mut v = s.clone();
                            v.push(r);
                            next.push(v);
                        }
                    }
                }
                sets = next;
            }
            for mats in sets {
                // The Fusion Monster needs a zone once the materials are gone.
                if pl.free_monster_zone().is_none() && !mats.iter().any(|r| r.loc == Location::Monster) {
                    continue;
                }
                let mut v = vec![CardRef::extra(me, i)];
                v.extend(mats);
                out.push(v);
                if out.len() >= MAX_OPTIONS {
                    return out;
                }
            }
        }
        out
    }

    /// Ritual Summon targets: a Ritual Monster the effect's first choice
    /// allows, then monsters from the hand or field (not it) whose Levels
    /// add up to at least its Level, none of them spare. Rogue sigils: from
    /// the Deck too (Ritual Archive), and monsters in the GY as material
    /// (Corpse Ritual).
    pub(super) fn ritual_options(&self, eff: &EffectDecl, me: PlayerId, source: CardRef) -> Vec<Vec<CardRef>> {
        let Some(first) = eff.choose.first() else { return Vec::new() };
        let pl = &self.players[me];
        // Unbound Rite: its Ritual Spells Tribute nothing.
        if self.ss_ritual_free(me, source) {
            if pl.free_monster_zone().is_none() {
                return Vec::new();
            }
            return self.ss_ritual_candidates(&first.filter, me, source).into_iter().map(|r| vec![r]).take(MAX_OPTIONS).collect();
        }
        if !self.can_tribute() {
            return Vec::new();
        }
        let level = |r: CardRef| self.card_at(r).and_then(|id| self.card(id)).map_or(0, |c| c.level as u32);
        let mut out = Vec::new();
        let exact = eff.operation.iter().any(|o| matches!(o, Operation::RitualSummonExact));
        let from = self.ss_ritual_material_zones(me);
        for ritual in self.ss_ritual_candidates(&first.filter, me, source) {
            let need = level(ritual);
            let grave_ok = self.ss_ritual_grave_ok(me, ritual);
            let pool: Vec<CardRef> = self
                .ss_own_refs(me, &from)
                .into_iter()
                .filter(|&r| r != ritual && r != source)
                .filter(|&r| r.loc != Location::Grave || grave_ok)
                .filter(|&r| self.card_at(r).and_then(|id| self.card(id)).is_some_and(|c| c.is_monster() && c.level > 0))
                .collect();
            let levels: Vec<u32> = pool.iter().map(|&r| level(r)).collect();
            // At most `need` tributes: each has a Level, and none is spare.
            for k in 1..=pool.len().min(need as usize) {
                let mut sets = Vec::new();
                ritual_sets(&levels, need, k, 0, 0, &mut Vec::new(), &mut sets, MAX_OPTIONS);
                for set in sets {
                    let set: Vec<CardRef> = set.into_iter().map(|i| pool[i]).collect();
                    let total: u32 = set.iter().map(|&r| level(r)).sum();
                    if exact && total != need {
                        continue;
                    }
                    if pl.free_monster_zone().is_none() && !set.iter().any(|r| r.loc == Location::Monster) {
                        continue;
                    }
                    let mut v = vec![ritual];
                    v.extend(set);
                    out.push(v);
                    if out.len() >= MAX_OPTIONS {
                        return out;
                    }
                }
            }
        }
        out
    }

    /// Sets of monster zones `p` could tribute for `n` tributes: their own,
    /// and (as `MONSTER_ZONES + z`) the opponent's monsters `p` may Tribute
    /// as if they controlled them (Soul Exchange), one of which must then
    /// be among the tributes.
    pub(super) fn tribute_options(&self, p: PlayerId, n: usize) -> Vec<Vec<usize>> {
        let me = &self.players[p];
        let extra = self.extra_tribute_zones(p);
        let mut occupied: Vec<usize> =
            (0..MONSTER_ZONES).filter(|&z| me.monsters[z].is_some() && self.tributable(CardRef::monster(p, z))).collect();
        occupied.extend(extra.iter().map(|z| MONSTER_ZONES + z));
        // Illusionary Tribute: their Spells/Traps too.
        occupied.extend(self.ss_spell_trap_tributes(p));
        let free = me.free_monster_zone().is_some();
        match n {
            0 if free => vec![vec![]],
            0 => vec![],
            _ if !self.can_tribute() => vec![],
            _ => combinations(&occupied, n)
                .into_iter()
                .filter(|t| {
                    let theirs = t.iter().filter(|&&z| (MONSTER_ZONES..SPELL_TRAP_TRIBUTE).contains(&z)).count();
                    let own = t.iter().filter(|&&z| z < MONSTER_ZONES).count();
                    // Tributing only the opponent's monsters (or Spells and
                    // Traps) frees none of the summoner's zones.
                    (extra.is_empty() || theirs > 0) && (own > 0 || free)
                })
                .collect(),
        }
    }

    /// The opponent's Monster Zones holding monsters `p` may Tribute this
    /// turn as if they controlled them (Soul Exchange).
    pub(super) fn extra_tribute_zones(&self, p: PlayerId) -> Vec<usize> {
        let mut out: Vec<usize> = self
            .extra_tributes
            .iter()
            .filter(|&&(q, r, id, turn)| {
                q == p && turn == self.turn && r.player != p && r.loc == Location::Monster && self.card_at(r) == Some(id)
            })
            .map(|(_, r, ..)| r.idx)
            .collect();
        out.sort_unstable();
        out.dedup();
        out
    }

    /// `p`'s Normal Summons and Sets of monsters in their hand, with each way
    /// to tribute for them.
    pub(super) fn summon_actions(&self, p: PlayerId, out: &mut Vec<Action>) {
        let from = out.len();
        self.hand_summon_actions(p, out);
        // Anime Rule #1: in face-up Defense Position too.
        self.sigr_defense_summons(p, out, from);
    }

    fn hand_summon_actions(&self, p: PlayerId, out: &mut Vec<Action>) {
        // Chain Energy: summoning or Setting from the hand costs LP.
        if !self.hand_cost_payable(p) {
            return;
        }
        // Non Aggression Area, Narrow Pass.
        if self.normal_summons_blocked(p) {
            return;
        }
        for (hand_idx, &id) in self.players[p].hand.iter().enumerate() {
            let Some(card) = self.card(id) else { continue };
            // Fusion and Special-Summon-only monsters can't be Normal
            // Summoned or Set.
            if !card.can_normal_summon() || self.prohibited(id) {
                continue;
            }
            // Cave Dragon: not while a card matches.
            let blocked = card.effects.iter().flat_map(|e| e.statics.iter()).any(|s| match s {
                Static::NoNormalSummonIf { needs } => !self.candidates(needs, p, None).is_empty(),
                _ => false,
            });
            if blocked {
                continue;
            }
            let summon = self.may_summon(p, id, false) && !self.set_only(id);
            // Mausoleum of the Emperor: without Tributing, paying LP.
            self.tlm_lp_summons(p, hand_idx, summon, out);
            // Moisture Creature: also with more tributes than it needs.
            let level = self.level_at(CardRef::hand(p, hand_idx), id);
            let required = self.tributes_needed(p, &CardData { level, ..card.clone() });
            let mut counts = vec![required];
            // Fusilier Dragon: also without Tributing.
            if required > 0 && self.no_tribute_halved(card) {
                counts.push(0);
            }
            // Behemoth the King of All Animals: also with fewer Tributes.
            if let Some(n) = self.fet_reduced_tributes(card)
                && n < required
                && !counts.contains(&n)
            {
                counts.push(n);
            }
            for e in &card.effects {
                for c in &e.condition {
                    if let Condition::TributeSummoned { min } = c
                        && *min as usize > required
                        && !counts.contains(&(*min as usize))
                    {
                        counts.push(*min as usize);
                    }
                }
            }
            // Tribute Payment: more Tributes for those that need any.
            let extra = self.extra_tributes(p);
            if extra > 0 {
                for n in counts.iter_mut().filter(|n| **n > 0) {
                    *n += extra;
                }
                let mut seen = Vec::new();
                counts.retain(|&n| !seen.contains(&n) && {
                    seen.push(n);
                    true
                });
            }
            // Fusion Fever: no Tribute Summons or Sets.
            if self.tribute_summons_barred(p) {
                counts.retain(|&n| n == 0);
            }
            // Swift Gaia the Fierce Knight: Normal Summoned (not Set)
            // without Tributing while it is the only card in the hand.
            if summon && required > 0 && !counts.contains(&0) && self.tlm_no_tribute_alone(p, card) && !self.monster_capped(p, 0) {
                out.push(Action::NormalSummon { hand_idx, tributes: Vec::new() });
            }
            // Rogue sigil Court Audience: once per turn without Tributing.
            let free = Action::NormalSummon { hand_idx, tributes: Vec::new() };
            if summon && !counts.contains(&0) && !out.contains(&free) && self.ss_no_tribute_once(p, hand_idx) && !self.monster_capped(p, 0) {
                out.push(free);
            }
            let mut options: Vec<Vec<usize>> = counts.into_iter().flat_map(|n| self.tribute_options(p, n)).collect();
            // Victory Dragon: only Dragons, of its summoner's own.
            if let Some(f) = super::tlm::tlm_tribute_filter(card) {
                options.retain(|t| {
                    t.iter().all(|&z| z < MONSTER_ZONES && self.matches(&CardFilter { include_self: true, ..f.clone() }, p, CardRef::monster(p, z), None))
                });
            }
            for tributes in options {
                // Kaiser Colosseum: not past its count once the Tributes are
                // gone (EFFECT_MAX_MZONE, EFFECT_UNRELEASABLE_SUM).
                if self.monster_capped(p, tributes.iter().filter(|&&z| z < SPELL_TRAP_TRIBUTE).count()) {
                    continue;
                }
                if summon {
                    out.push(Action::NormalSummon { hand_idx, tributes: tributes.clone() });
                }
                out.push(Action::SetMonster { hand_idx, tributes });
            }
        }
        self.ast_double_tribute_summons(p, out);
    }

    /// Whether `p` can't Normal Summon or Set now: Non Aggression Area, or
    /// Narrow Pass's count used up.
    pub(super) fn normal_summons_blocked(&self, p: PlayerId) -> bool {
        self.players[p].no_summon_turn == Some(self.turn)
            || self.tlm_no_monsters(p)
            || self.statics().into_iter().any(|(_, src, s)| match s {
                Static::SummonLimit { count } => self.field_card(src).is_some_and(|f| f.summons[p] >= count),
                _ => false,
            })
    }

    /// Whether `p` already controls a face-up `id` that must be unique on
    /// their field (Gravekeeper's Chief).
    pub(super) fn unique_held(&self, p: PlayerId, id: CardId) -> bool {
        self.card(id).is_some_and(|c| c.effects.iter().any(|e| e.statics.contains(&Static::UniqueOnField)))
            && self.players[p].monsters.iter().flatten().any(|m| m.card == id && m.position.is_face_up())
    }

    /// The player prompted for an extra Normal Summon or Set now, as a link
    /// resolves (Ultimate Offering).
    pub(super) fn extra_summoner(&self) -> Option<PlayerId> {
        self.extra_summon
    }
}

/// The sets of `k` indexes into `levels` (in `combinations`' order) whose
/// Levels add up to at least `need` with none of them spare, at most `limit`.
fn ritual_sets(levels: &[u32], need: u32, k: usize, from: usize, total: u32, set: &mut Vec<usize>, out: &mut Vec<Vec<usize>>, limit: usize) {
    if out.len() >= limit {
        return;
    }
    if set.len() == k {
        if total >= need && set.iter().all(|&i| total - levels[i] < need) {
            out.push(set.clone());
        }
        return;
    }
    // Already enough: one more would be spare.
    if total >= need {
        return;
    }
    for i in from..levels.len() {
        if levels.len() - i < k - set.len() {
            break;
        }
        set.push(i);
        ritual_sets(levels, need, k, i + 1, total + levels[i], set, out, limit);
        set.pop();
    }
}
