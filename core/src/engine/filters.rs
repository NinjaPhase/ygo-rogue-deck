//! Matching cards against a `CardFilter`.

use super::*;

impl Duel {
    /// Whether the card data matches `f`'s card properties (not where it is
    /// or who controls it).
    pub(super) fn card_matches(&self, f: &CardFilter, id: CardId) -> bool {
        self.card_matches_as(f, id, None, None)
    }

    /// `card_matches`, with the card's Type replaced by `race` and its
    /// Attributes by `attributes` if given (a monster can have several:
    /// the Rogue Transplant sigils).
    pub(super) fn card_matches_as(
        &self,
        f: &CardFilter,
        id: CardId,
        race: Option<&Option<String>>,
        attributes: Option<&[String]>,
    ) -> bool {
        let Some(c) = self.card(id) else { return false };
        let race = race.unwrap_or(&c.race);
        let printed: Vec<String> = c.attribute.iter().cloned().collect();
        let attributes = attributes.unwrap_or(&printed);
        let has_attribute = |want: &String| attributes.iter().any(|v| v.eq_ignore_ascii_case(want));
        let eq = |a: &Option<String>, b: &Option<String>| match a {
            None => true,
            Some(want) => b.as_ref().is_some_and(|v| v.eq_ignore_ascii_case(want)),
        };
        !(f.kind.is_some_and(|k| c.kind != k)
            || f.kind_not.is_some_and(|k| c.kind == k)
            || f.subtype.is_some_and(|s| !c.subtypes.contains(&s))
            || f.subtype_not.is_some_and(|s| c.subtypes.contains(&s))
            || !eq(&f.race, race)
            || f.race_not.as_ref().is_some_and(|r| race.as_ref().is_some_and(|v| v.eq_ignore_ascii_case(r)))
            || f.attribute.as_ref().is_some_and(|a| !has_attribute(a))
            || f.attribute_not.as_ref().is_some_and(has_attribute)
            || (!f.ids.is_empty() && !f.ids.contains(&id))
            || (c.is_monster() && f.level.is_some_and(|l| c.level != l))
            || (c.is_monster() && f.level_min.is_some_and(|l| c.level < l))
            || f.level_max.is_some_and(|l| c.level > l)
            || (f.normal_summonable && !c.can_normal_summon())
            || (f.normal_card && (c.is_monster() || !c.subtypes.is_empty()))
            || (f.lv && !(c.is_monster() && super::sod::is_lv_name(&c.name))))
    }

    /// Whether the card at `r` matches `f`, seen from `me`; `this` is the
    /// card using the effect.
    pub fn matches(&self, f: &CardFilter, me: PlayerId, r: CardRef, this: Option<CardRef>) -> bool {
        // aux.SpElimFilter: a monster's Monster Zone stands in for its GY.
        let sp_elim_field = f.sp_elim.is_some() && r.loc == Location::Monster;
        if !f.zone.is_empty() && !f.zone.contains(&zone_of(r.loc)) && !sp_elim_field {
            return false;
        }
        if let Some(face_up) = f.sp_elim
            && matches!(r.loc, Location::Monster | Location::Grave)
        {
            let eliminated = self.spirit_eliminated(r.player);
            let is_monster = self.card_at(r).and_then(|id| self.card(id)).is_some_and(|c| c.is_monster());
            if r.loc == Location::Monster {
                let up = self.field_card(r).is_some_and(|m| m.position.is_face_up());
                if !eliminated || (face_up && !up) {
                    return false;
                }
            } else if eliminated && is_monster {
                return false;
            }
        }
        if !players_for(f.controller, me).contains(&r.player) || (!f.include_self && this == Some(r)) {
            return false;
        }
        if let Some(o) = f.owner {
            let owner = self.field_card(r).and_then(|m| m.owner).unwrap_or(r.player);
            if !players_for(o, me).contains(&owner) {
                return false;
            }
        }
        let Some(id) = self.card_at(r) else { return false };
        let Some(c) = self.card(id) else { return false };
        let mut race = (f.race.is_some() || f.race_not.is_some()).then(|| self.race_of(r));
        // Perfect Adaptation, Genetic Override: every Type.
        if race.is_some() && self.sigf_all_traits(r) {
            if f.race_not.is_some() {
                return false;
            }
            race = Some(f.race.clone());
        } else if race.is_some() {
            // Cold Blood: also each Type a face-up Field Spell raises.
            let extra = self.sigf_field_types(r);
            if f.race_not.as_ref().is_some_and(|n| extra.iter().any(|x| x.eq_ignore_ascii_case(n))) {
                return false;
            }
            if let Some(want) = &f.race
                && extra.iter().any(|x| x.eq_ignore_ascii_case(want))
            {
                race = Some(Some(want.clone()));
            }
        }
        // Its Attributes where it is: changed on the field, or by the
        // Transplant sigils in the hand, Deck and GY too.
        let attributes = (f.attribute.is_some() || f.attribute_not.is_some()).then(|| self.attributes_of(r));
        // A card treated as another (A Legendary Ocean is "Umi") matches
        // that card's id too.
        let treated = (!f.ids.is_empty() && !f.ids.contains(&id))
            .then(|| self.treated_as(r))
            .flatten()
            .filter(|t| f.ids.contains(t));
        let f_ids;
        let f = match treated {
            Some(t) => {
                f_ids = CardFilter { ids: vec![id, t], ..f.clone() };
                &f_ids
            }
            None => f,
        };
        // A Trap Monster is a monster too (Embodiment of Apophis), and a
        // Trap Summoned as a Normal Monster (Tiki Peace).
        let f_trap;
        let f = if f.kind == Some(CardKind::Monster) && (self.trap_monster_at(r) || self.tlm_as_normal(r).is_some()) {
            f_trap = CardFilter { kind: None, ..f.clone() };
            &f_trap
        } else {
            f
        };
        // Name Changer's Toon: the subtype it adds counts.
        let f_sub;
        let f = match f.subtype {
            Some(s) if self.treated_subtype(r, s) => {
                f_sub = CardFilter { subtype: None, ..f.clone() };
                &f_sub
            }
            _ => f,
        };
        // A monster on the field: its current Level (Demotion, Tokens).
        let by_level = r.loc == Location::Monster && (f.level.is_some() || f.level_min.is_some() || f.level_max.is_some());
        if by_level {
            let l = self.level_of(r);
            if f.level.is_some_and(|x| l != x) || f.level_min.is_some_and(|x| l < x) || f.level_max.is_some_and(|x| l > x) {
                return false;
            }
            let rest = CardFilter { level: None, level_min: None, level_max: None, ..f.clone() };
            if !self.card_matches_as(&rest, id, race.as_ref(), attributes.as_deref()) {
                return false;
            }
        } else if !self.card_matches_as(f, id, race.as_ref(), attributes.as_deref()) {
            return false;
        }
        if let Some(part) = &f.name_has
            && !c.in_archetype(part)
            && !self.treated_name_has(r, part)
        {
            return false;
        }
        if let Some(part) = &f.text_has
            && !c.text.contains(part.as_str())
        {
            return false;
        }
        if f.chain_target && !self.chain.last().is_some_and(|l| l.targets.iter().any(|(t, tid)| *t == r && *tid == id)) {
            return false;
        }
        if f.bound_by_this && this.and_then(|t| self.field_card(t)).and_then(|t| t.target) != Some((r, id)) {
            return false;
        }
        if f.not_equipped_by_this && this.and_then(|t| self.field_card(t)).and_then(|t| t.equipped_to) == Some(r) {
            return false;
        }
        if let Some(n) = f.counters_min
            && self.field_card(r).map_or(0, |m| m.spell_counters) < n
        {
            return false;
        }
        if f.can_hold_counter && self.counter_room(r) == 0 {
            return false;
        }
        if let Some(want) = f.has_union
            && (r.loc != Location::Monster || self.union_of(r).is_some() != want)
        {
            return false;
        }
        if f.union && (r.loc != Location::SpellTrap || !self.field_card(r).is_some_and(|m| m.union)) {
            return false;
        }
        if f.def_max_this_atk {
            let Some(t) = this.filter(|&t| self.card_at(t).is_some()) else { return false };
            let def = if self.field_card(r).is_some() { self.def(r) } else { c.def };
            if def > self.atk(t) {
                return false;
            }
        }
        if f.attacked_this_turn && self.field_card(r).is_none_or(|m| !m.attacked_this_turn) {
            return false;
        }
        if f.battled_this_turn && self.field_card(r).is_none_or(|m| m.battled_turn != Some(self.turn)) {
            return false;
        }
        if f.equipped_by_this && (this.is_none() || this.and_then(|t| self.field_card(t)).and_then(|t| t.equipped_to) != Some(r)) {
            return false;
        }
        if let Some(want) = f.summoned_this_turn {
            let now = self
                .field_card(r)
                .is_some_and(|m| m.placed_turn == self.turn || m.summoned_turn == Some(self.turn));
            if now != want {
                return false;
            }
        }
        if f.battling {
            let in_battle = match self.attack {
                Some((a, target)) => {
                    a == r || matches!(target, AttackTarget::Monster(z) if r == CardRef::monster(opponent(a.player), z))
                }
                None => false,
            };
            if !in_battle {
                return false;
            }
        }
        if f.killed_by_this {
            let killed = this.and_then(|t| self.field_card(t)).is_some_and(|t| t.battle_kills.contains(&(r.player, id)));
            if !killed || r.loc != Location::Grave {
                return false;
            }
        }
        if f.equipped_to_this && (this.is_none() || field_equipped_to(self.field_card(r)) != this) {
            return false;
        }
        // An Equip Card equipped to a monster (Tailor of the Fickle).
        if f.equipping && field_equipped_to(self.field_card(r)).is_none() {
            return false;
        }
        if f.not_chain_target && self.chain.last().is_some_and(|l| l.targets.iter().any(|(t, _)| *t == r)) {
            return false;
        }
        if f.not_attack_target
            && let Some((a, AttackTarget::Monster(z))) = self.attack
            && r == CardRef::monster(opponent(a.player), z)
        {
            return false;
        }
        if f.attack_target && !matches!(self.attack, Some((a, AttackTarget::Monster(z))) if r == CardRef::monster(opponent(a.player), z)) {
            return false;
        }
        if let Some(top) = f.top
            && r.loc == Location::Deck
            && r.idx + top < self.players[r.player].deck.len()
        {
            return false;
        }
        let field = self.field_card(r);
        if let Some(up) = f.face_up {
            let is_up = field.is_none_or(|m| m.position.is_face_up());
            if is_up != up {
                return false;
            }
        }
        if let Some(pos) = f.position {
            let Some(m) = field else { return false };
            let ok = match pos {
                BattlePosition::Attack => m.position.is_attack(),
                BattlePosition::Defense => !m.position.is_attack(),
            };
            if !ok {
                return false;
            }
        }
        if f.atk_min.is_some() || f.atk_max.is_some() {
            let atk = if field.is_some() { self.atk(r) } else { c.atk };
            if f.atk_min.is_some_and(|min| atk < min) || f.atk_max.is_some_and(|max| atk > max) {
                return false;
            }
        }
        if let Some(max) = f.def_max {
            let def = if field.is_some() { self.def(r) } else { c.def };
            if def > max {
                return false;
            }
        }
        if !self.ast_matches(f, r) {
            return false;
        }
        if let Some(w) = &f.equipped_with {
            let ok = self.equips_of(r).iter().any(|&(eq, er)| {
                (w.ids.is_empty() || w.ids.contains(&eq)) && self.field_card(er).is_some_and(|f| f.counter >= w.counter_min)
            });
            if !ok {
                return false;
            }
        }
        if let Some(sp) = f.special_summoned
            && field.is_none_or(|m| m.special != sp)
        {
            return false;
        }
        if f.tributes_min.is_some_and(|n| field.is_none_or(|m| m.special || m.materials.len() < n)) {
            return false;
        }
        if let Some(g) = &f.grave {
            if r.loc != Location::Grave {
                return false;
            }
            let turn = self.turn;
            let ok = self.grave_mark(r).is_some_and(|m| {
                (!g.this_turn || m.turn == turn)
                    && (!g.battle || m.battle)
                    && (!g.destroyed || m.destroyed)
                    && (!g.not_battle || !m.battle)
                    && (!g.by_opponent || m.by_opponent)
                    && (!g.from_monster_zone || m.from_monster_zone)
                    && (!g.fusion_material || m.fusion_material)
                    && (!g.by_continuous_spell || m.by_continuous_spell)
                    && (!g.not_battle || !m.battle)
            });
            if !ok {
                return false;
            }
        }
        if !self.ioc_matches(f, r, this) || !self.fet_matches(f, r, this) || !self.tlm_matches(f, me, r) || !self.sigb_matches(f, r) || !self.phs_matches(f, me, r, this) || !self.arc_matches(f, r) || !self.ss_matches(f, r) || !self.sigf_matches(f, r) {
            return false;
        }
        if !self.sigr_matches(f, r, this) {
            return false;
        }
        // "A face-up Spell, or a Set card" (De-Spell).
        if !f.any_of.is_empty()
            && !f.any_of.iter().any(|g| self.matches(&CardFilter { include_self: true, ..g.clone() }, me, r, this))
        {
            return false;
        }
        if f.not_ids.contains(&id) {
            return false;
        }
        if f.atk_max_lp {
            let atk = if field.is_some() { self.atk(r) } else { c.atk };
            if atk > self.players[r.player].lp {
                return false;
            }
        }
        if f.kills_min.is_some_and(|n| field.is_none_or(|m| m.total_kills < n)) {
            return false;
        }
        if f.killed_in_attack_position
            && !this.and_then(|t| self.field_card(t)).is_some_and(|t| t.attack_kills.contains(&(r.player, id)))
        {
            return false;
        }
        // A monster that can't be Special Summoned (from where it is).
        // Summon conditions printed on it (Tsukuyomi, the Guardians).
        if f.summonable && (!self.can_special_summon_from(id, r.loc) || !self.summon_rules_allow(me, id, true)) {
            return false;
        }
        // Summoned only by its own procedure or the cards it names (Dark
        // Magician Knight): an effect of another card can't pick it.
        if f.summonable && !self.may_be_summoned_by(id, this.and_then(|t| self.card_at(t)).unwrap_or(0), false) {
            return false;
        }
        // A Fusion, Ritual or Special-Summon-only monster: from the GY only
        // if it was properly summoned, and never from the Deck or hand,
        // unless the effect names it (its summon condition allows that one:
        // Elegant Egotist).
        !(f.summonable
            && c.needs_proper()
            && ((r.loc == Location::Grave && !self.players[r.player].grave_proper.contains(&id))
                || (matches!(r.loc, Location::Deck | Location::Hand) && !f.ids.contains(&id))))
            // ...the card it names summons it from the GY too (Knight's Title,
            // whose summon is Dark Magician Knight's proper one).
            || (f.summonable && r.loc == Location::Grave && f.ids.contains(&id) && self.names_summoner(id, this))
    }

    /// Every card matching `f` (Monster zones when `f` names no zone).
    pub fn candidates(&self, f: &CardFilter, me: PlayerId, this: Option<CardRef>) -> Vec<CardRef> {
        let mut zones = if f.zone.is_empty() { vec![Zone::Monster] } else { f.zone.clone() };
        if f.sp_elim.is_some() && !zones.contains(&Zone::Monster) {
            zones.push(Zone::Monster);
        }
        let mut out = Vec::new();
        for p in players_for(f.controller, me) {
            let pl = &self.players[p];
            for z in &zones {
                let refs: Vec<CardRef> = match z {
                    Zone::Monster => (0..MONSTER_ZONES).map(|i| CardRef::monster(p, i)).collect(),
                    Zone::SpellTrap => (0..SPELL_TRAP_ZONES).map(|i| CardRef::spell_trap(p, i)).collect(),
                    Zone::Field => vec![CardRef::field_zone(p)],
                    Zone::Hand => (0..pl.hand.len()).map(|i| CardRef::hand(p, i)).collect(),
                    Zone::Grave => (0..pl.graveyard.len()).map(|i| CardRef::grave(p, i)).collect(),
                    Zone::Extra => (0..pl.extra.len()).map(|i| CardRef::extra(p, i)).collect(),
                    Zone::Banished => (0..pl.banished.len()).map(|i| CardRef::new(p, Location::Banished, i)).collect(),
                    // Top of the Deck first.
                    Zone::Deck => (0..pl.deck.len()).rev().map(|i| CardRef::new(p, Location::Deck, i)).collect(),
                    // Sigils are never chosen.
                    Zone::Sigil => Vec::new(),
                };
                // A monster being summoned can't be chosen or tributed.
                let summoning = self.summoning.map(|(r, _)| r);
                out.extend(refs.into_iter().filter(|&r| Some(r) != summoning && self.matches(f, me, r, this)));
                if *z == Zone::Field && !f.ids.is_empty() {
                    out.extend(self.field_stand_ins(p, &f.ids));
                }
            }
        }
        out
    }

    /// `p`'s face-up monsters that make the field count as one of `ids`
    /// while no Field Spell is face-up (Maiden of the Aqua: "Umi").
    pub(super) fn field_stand_ins(&self, p: PlayerId, ids: &[CardId]) -> Vec<CardRef> {
        let any_field = (0..2).any(|q| self.field_card(CardRef::field_zone(q)).is_some_and(|f| f.position.is_face_up()));
        if any_field || self.finding_stand_ins.replace(true) {
            return Vec::new();
        }
        let found = self
            .statics()
            .into_iter()
            .filter(|(owner, src, s)| {
                *owner == p && src.loc == Location::Monster && matches!(s, Static::TreatAsField { id } if ids.contains(id))
            })
            .map(|(_, src, _)| src)
            .collect();
        self.finding_stand_ins.set(false);
        found
    }
}
