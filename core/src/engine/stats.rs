//! Reading a card's current stats: ATK/DEF, Type, Attribute, Level, counters and Unions.

use super::*;

impl Duel {
    /// Current ATK of the monster at `r`, including equips.
    pub fn atk(&self, r: CardRef) -> i32 {
        self.stat(r, true)
    }

    /// Current DEF of the monster at `r`, including equips.
    pub fn def(&self, r: CardRef) -> i32 {
        self.stat(r, false)
    }

    /// The ATK and DEF the monster `id` would have if `p` played it face-up
    /// now, from wherever it is (the hand, a Search's Deck or GY): with
    /// sigils, curses, Field Spells and other cards' effects. The card is
    /// put in a free Monster Zone of `p`'s (the last one, for the moment, if
    /// none is free) for the reading, then everything is put back. `None`
    /// for a card that isn't a monster.
    pub fn preview_stats(&mut self, p: PlayerId, id: CardId) -> Option<(i32, i32)> {
        if !self.card(id)?.is_monster() {
            return None;
        }
        // Out of its pile, so what counts the pile counts without it.
        let from = (0..5).find_map(|k| self.pile_mut(p, k).iter().position(|&c| c == id).map(|i| (k, i)));
        if let Some((k, i)) = from {
            self.pile_mut(p, k).remove(i);
        }
        let zone = self.players[p].monsters.iter().position(Option::is_none).unwrap_or(MONSTER_ZONES - 1);
        let r = CardRef::monster(p, zone);
        let before = self.players[p].monsters[zone].replace(FieldCard::new(id, Position::FaceUpAttack, self.turn));
        let stats = (self.atk(r), self.def(r));
        self.players[p].monsters[zone] = before;
        if let Some((k, i)) = from {
            self.pile_mut(p, k).insert(i, id);
        }
        Some(stats)
    }

    /// `preview_stats`' piles: hand, Deck, GY, banished, Extra Deck.
    fn pile_mut(&mut self, p: PlayerId, k: u8) -> &mut Vec<CardId> {
        let pl = &mut self.players[p];
        match k {
            0 => &mut pl.hand,
            1 => &mut pl.deck,
            2 => &mut pl.graveyard,
            3 => &mut pl.banished,
            _ => &mut pl.extra,
        }
    }

    /// ATK (or DEF) of the monster at `r`; off the field, as printed (the
    /// monster a Sphinx destroyed, in the GY).
    pub(super) fn stat_or_printed(&self, r: CardRef, atk: bool) -> i32 {
        if self.field_card(r).is_some() {
            return self.stat(r, atk);
        }
        self.card_at(r).and_then(|id| self.card(id)).map_or(0, |c| if atk { c.atk } else { c.def }.max(0))
    }

    pub(super) fn stat(&self, r: CardRef, atk: bool) -> i32 {
        let Some(m) = self.field_card(r) else { return 0 };
        let statics = self.statics();
        let rules = self.stat_rules(r, &statics);
        // EFFECT_SET_ATTACK_FINAL 0 (Fairy Box).
        if atk && m.zero_atk_bp && !rules.no_loss {
            return 0;
        }
        let Some(c) = self.card(m.card) else { return 0 };
        let equips: Vec<(CardId, CardRef)> = self.equips_of(r);
        let spells_reach = !self.unaffected_by_spells(r, None) && !self.arc_spell_trap_immune(r, None, None);
        // Blue-Eyes Radiance and Level Up Chain: other cards' (the
        // opponent's monsters') continuous effects don't reach it either, as
        // upstream's EFFECT_IMMUNE_EFFECT.
        let radiant = m.position.is_face_up() && m.unaffected_until.is_some_and(|t| t >= self.turn);
        let mut monster_immune: Option<bool> = None;
        if m.position.is_face_up() {
            for (owner, src, s) in &statics {
                if let Static::UnaffectedByMonsterEffects { filter, opponent } = s
                    && *owner == r.player
                    && self.matches(&CardFilter { include_self: true, ..*filter.clone() }, *owner, r, Some(*src))
                {
                    monster_immune = Some(monster_immune.unwrap_or(true) && *opponent);
                }
            }
        }
        let immune_to = |card: CardId, user: PlayerId| {
            card < SIGIL_ID_BASE
                && ((radiant && card != m.card)
                    || monster_immune.is_some_and(|opp_only| {
                        (!opp_only || user != r.player) && self.card(card).is_some_and(|c| c.is_monster())
                    }))
        };
        // Equip changes that apply to this monster (not from negated cards):
        // the operation, its Standby count, its declarations and how many times
        // it applies (`per`).
        let mut equip_ops: Vec<(Operation, u32, Vec<u32>, i32)> = Vec::new();
        // Megamorph: the controllers of the equips that scale the ATK by LP.
        let mut lp_scales: Vec<PlayerId> = Vec::new();
        let mut bonus = [0, 0];
        let mut equipped_stats = None;
        for &(eq, er) in &equips {
            let Some(fc) = self.field_card(er) else { continue };
            let Some(ec) = self.card(eq) else { continue };
            // A monster card used as an Equip Card.
            if ec.is_monster() {
                bonus[0] += fc.equip_bonus[0];
                bonus[1] += fc.equip_bonus[1];
                equipped_stats.get_or_insert((ec.atk, ec.def));
            }
            if self.negated_at(er) || (ec.kind == CardKind::Spell && !spells_reach) || immune_to(eq, er.player) {
                continue;
            }
            // A scripted Equip Card's gain (YGOScript `equip`).
            bonus[0] += fc.script_equip[0];
            bonus[1] += fc.script_equip[1];
            for op in ec.effects.iter().flat_map(|e| e.operation.iter()) {
                match op {
                    Operation::Equip { only: Some(f), .. } if !self.matches(f, er.player, r, None) => {}
                    Operation::Equip { per, lp_scale, .. } => {
                        if *lp_scale {
                            lp_scales.push(er.player);
                        }
                        let n = per.as_ref().map_or(1, |f| self.candidates(f, er.player, Some(er)).len() as i32);
                        equip_ops.push((op.clone(), fc.counter, fc.declared.clone(), n));
                    }
                    _ => {}
                }
            }
        }
        let (mut base_atk, mut base_def) = m.token_stats.as_ref().map_or((c.atk, c.def), |t| (t.atk, t.def));
        // Megarock Dragon, Sand Moth.
        if let Some(b) = m.base_stats {
            (base_atk, base_def) = b;
        }
        // The Wicked Eraser, The Wicked Avatar.
        if let Some(b) = self.tlm_base_stats(r) {
            (base_atk, base_def) = b;
        }
        // Rogue sigil Mimicry.
        if let Some(stats) = self.ss_base_stats(r) {
            (base_atk, base_def) = stats;
        }
        for (op, ..) in &equip_ops {
            if let Operation::Equip { base_atk: a, base_def: d, .. } = op {
                base_atk = a.unwrap_or(base_atk);
                base_def = d.unwrap_or(base_def);
            }
        }
        // Arsenal Bug: its ATK/DEF become these without another Insect.
        for s in self.own_statics(r) {
            if let Static::StatsWithout { atk: a, def: d, filter } = s
                && self.candidates(&filter, r.player, Some(r)).is_empty()
            {
                (base_atk, base_def) = (a, d);
            }
        }
        let face_up = m.position.is_face_up();
        // Adhesion Trap Hole halves it; Amazoness Spellcaster sets it.
        // Almighty doesn't stop halving (upstream: only fixed values).
        if m.base_halved {
            base_atk /= 2;
        }
        // Fusilier Dragon summoned without Tributing.
        if m.stats_halved {
            base_atk /= 2;
            base_def /= 2;
        }
        if let Some((v, t)) = m.base_atk_set
            && t >= self.turn
        {
            base_atk = v;
        }
        // Cat's Ear Tribe: the monster attacking it has 200 original ATK in
        // the Damage Step.
        if self.in_damage_calc
            && let Some((a, AttackTarget::Monster(z))) = self.attack
            && a == r
        {
            let d = CardRef::monster(opponent(a.player), z);
            for s in self.own_statics(d) {
                if let Static::BattlerBaseAtk { atk: v } = s {
                    base_atk = v;
                }
            }
        }
        if face_up
            && let Some((a, d)) = equipped_stats
            && self.own_statics(r).contains(&Static::CopyEquippedStats)
        {
            (base_atk, base_def) = (a, d);
        }
        // Maju Garzett: the Tributes' original ATK.
        if face_up && let Some(a) = self.tribute_atk(r) {
            base_atk = a;
        }
        // Gradius' Option: the stats of the monster it is bound to.
        if face_up
            && let Some((t, id)) = m.target
            && t != r
            && self.card_at(t) == Some(id)
            && self.own_statics(r).contains(&Static::CopyTargetStats)
        {
            (base_atk, base_def) = (self.atk(t), self.def(t));
        }
        // Megamorph: double the original ATK while the equip's controller
        // has less LP than the opponent, half while more.
        for owner in lp_scales {
            match self.players[owner].lp.cmp(&self.players[opponent(owner)].lp) {
                Ordering::Less => base_atk *= 2,
                Ordering::Greater => base_atk /= 2,
                Ordering::Equal => {}
            }
        }
        // Karate Man: EFFECT_SET_ATTACK_FINAL, double its original ATK.
        if atk && m.doubled && face_up {
            return base_atk * 2;
        }
        // Sword and Shield switches them for every monster.
        if m.swapped ^ self.ast_swapped(r) ^ rules.swap {
            std::mem::swap(&mut base_atk, &mut base_def);
        }
        let mut v = if atk { base_atk } else { base_def };
        // What sigils add, then what effects add or subtract (Reverse Trap
        // turns those around), one by one: (the change, the player whose
        // Field Spell gives it).
        let mut sigil_gains: Vec<i32> = Vec::new();
        let mut gains: Vec<(i32, Option<PlayerId>)> = Vec::new();
        if face_up {
            // Sigils boost their owner's own face-up monsters (by the
            // Attributes they have now: the Transplant sigils), as their
            // owner's monsters are treated (DNA Rewrite, Name Changer).
            let seen = self.seen_at(r);
            let seen = seen.as_deref().unwrap_or(c);
            let boosts = &self.cfg.boosts[r.player];
            let attributes = boosts.iter().any(|b| !b.attributes.is_empty()).then(|| self.attributes_of(r));
            // Its Types and Level as they are now (a Token that copied a
            // monster, Perfect Adaptation's every Type).
            let races = boosts.iter().any(|b| !b.races.is_empty()).then(|| self.races_of(r));
            let level = Some(self.level_of(r));
            sigil_gains.extend(
                boosts
                    .iter()
                    .filter(|b| b.matches_traits(seen, !equips.is_empty(), attributes.as_deref(), races.as_deref(), level))
                    .map(|b| self.sigil_boost(r, b, atk)),
            );
            // Face-up Field Spells on either side.
            if spells_reach {
                let my_races = self.races_of(r);
                for p in 0..2 {
                    let fr = CardRef::field_zone(p);
                    let Some(fz) = self.field_card(fr).filter(|f| f.position.is_face_up()) else { continue };
                    if self.negated_at(fr) || immune_to(fz.card, p) {
                        continue;
                    }
                    for e in self.card(fz.card).map(|c| c.effects.as_slice()).unwrap_or_default() {
                        for op in &e.operation {
                            if let Operation::FieldBoost { races, filter, atk: a, def: d } = op {
                                let by_race = my_races.iter().any(|x| races.contains(x));
                                let by_filter = filter.as_ref().is_some_and(|f| self.matches(f, p, r, None));
                                if by_race || by_filter {
                                    gains.push((if atk { *a } else { *d }, Some(p)));
                                }
                            }
                        }
                    }
                }
            }
            // Boosts from face-up cards.
            for (owner, src, s) in statics.iter().cloned() {
                let Static::Boost {
                    filter,
                    this,
                    atk: a,
                    def: d,
                    per,
                    needs,
                    grows,
                    grow_max,
                    after_flip,
                    battle_phase,
                    per_counter,
                } = s
                else {
                    continue;
                };
                let src_card = self.field_card(src);
                if after_flip && !src_card.is_some_and(|f| f.flipped) {
                    continue;
                }
                if battle_phase
                    .is_some_and(|c| self.phase != Phase::Battle || !players_for(c, owner).contains(&self.turn_player))
                {
                    continue;
                }
                if !spells_reach && self.card_at(src).and_then(|id| self.card(id)).is_some_and(|c| c.kind == CardKind::Spell) {
                    continue;
                }
                if needs.is_some_and(|f| self.candidates(&f, owner, Some(src)).is_empty()) {
                    continue;
                }
                if src != r && self.card_at(src).is_some_and(|id| immune_to(id, owner)) {
                    continue;
                }
                let applies = if this { src == r } else { self.matches(&filter, owner, r, Some(src)) };
                if !applies {
                    continue;
                }
                let n = if per_counter {
                    src_card.map_or(0, |f| f.spell_counters) as i32
                } else {
                    per.map_or(1, |f| self.candidates(&f, owner, Some(src)).len()) as i32
                };
                let grown = grows * src_card.map_or(0, |f| f.counter.min(grow_max)) as i32;
                gains.push(((if atk { a } else { d }) * n + grown, None));
            }
        }
        for (op, counter, declared, n) in &equip_ops {
            if let Operation::Equip { atk: a, def: d, per_standby_atk, by_declared, .. } = op {
                let [da, dd] = declared.first().and_then(|&i| by_declared.get(i as usize)).copied().unwrap_or([0, 0]);
                gains.push((if atk { a * n + da + per_standby_atk * *counter as i32 } else { d * n + dd }, None));
            }
        }
        gains.push((if atk { bonus[0] } else { bonus[1] }, None));
        // Gains for the Battle Phase count only during it (Union Attack).
        let battling = self.phase == Phase::Battle;
        gains.extend(m.boosts.iter().filter(|b| !b.battle_phase || battling).map(|b| (if atk { b.atk } else { b.def }, None)));
        // Reverse Trap: gains become losses and losses gains.
        let sign = if self.reverse_turn == Some(self.turn) { -1 } else { 1 };
        let parts: Vec<(i32, Option<PlayerId>)> =
            sigil_gains.into_iter().map(|x| (x, None)).chain(gains.into_iter().map(|(x, f)| (x * sign, f))).collect();
        v += rules.total(&parts);
        v = self.ast_stat(r, atk, v);
        if atk {
            // Mirror Wall: halved while that card stays face-up (Almighty
            // doesn't stop it: upstream, only fixed values).
            if let Some((src, card)) = m.halved_by
                && self.field_card(src).is_some_and(|f| f.card == card && f.position.is_face_up())
            {
                v /= 2;
            }
        }
        // The Wicked Dreadroot.
        if self.tlm_halved(r) {
            v /= 2;
        }
        v.max(0)
    }

    /// The Rogue sigil rules in force on how the ATK/DEF of the monster at
    /// `r` change (`statics`: those in force).
    fn stat_rules(&self, r: CardRef, statics: &[(PlayerId, CardRef, Static)]) -> StatRules {
        let mut out = StatRules::default();
        for (owner, src, s) in statics {
            let hits = |f: &CardFilter| self.matches(f, *owner, r, Some(*src));
            match s {
                Static::DoubleGains { filter } if hits(filter) => out.double += 1,
                Static::DoubleFieldGains => out.field_double[*owner] += 1,
                Static::NoStatLoss { filter } if hits(filter) => out.no_loss = true,
                Static::HalveStatLoss { filter } if hits(filter) => out.halve_loss = true,
                Static::SwapBaseStats => out.swap = true,
                // Reversed Might, amplified: only one side's.
                Static::SwapBaseStatsOf { controller } if players_for(*controller, *owner).contains(&r.player) => out.swap = true,
                _ => {}
            }
        }
        out
    }

    /// The Type of the card at `r`: a face-up monster's can be changed by
    /// equips and lasting effects (DNA Surgery).
    pub fn race_of(&self, r: CardRef) -> Option<String> {
        let id = self.card_at(r)?;
        let mut race = self.card(id)?.race.clone();
        if let Some(t) = self.field_card(r).and_then(|f| f.token_stats.as_ref()) {
            race = t.race.clone();
        }
        // DNA Rewrite: wherever the monster is.
        let mut race = self.treated_race(r, race);
        // Unstable DNA, Genetic Override: wherever it is too.
        if let (Some(new), _) = self.sigf_set_traits(r) {
            race = Some(new);
        }
        // Scapegoat Pasture: the Type its Token copied.
        if let Some(new) = self.sigf_copied(r).and_then(|c| c.race.clone()) {
            race = Some(new);
        }
        if r.loc != Location::Monster || !self.field_card(r).is_some_and(|m| m.position.is_face_up()) {
            return race;
        }
        for (eq, er) in self.equips_of(r) {
            if self.negated_at(er) {
                continue;
            }
            for e in self.card(eq).map(|c| c.effects.as_slice()).unwrap_or_default() {
                for op in &e.operation {
                    if let Operation::Equip { race: Some(new), .. } = op {
                        race = Some(new.clone());
                    }
                }
            }
        }
        for (owner, src, s) in self.statics() {
            if let Static::SetRace { filter, race: Some(new), .. } = s
                && (src == r || self.matches(&filter, owner, r, Some(src)))
            {
                race = Some(new);
            }
        }
        // D. Tribe: until the end of the turn.
        if let Some((new, until)) = self.field_card(r).and_then(|m| m.race_until.clone())
            && until >= self.turn
        {
            race = Some(new);
        }
        race
    }

    /// The Attribute of the monster at `r`, as equips may change it
    /// (Scroll of Bewitchment: the Attribute it declared).
    /// What a sigil boost (that applies to the monster at `r`) gives it
    /// now: nothing while its conditions don't hold, else its ATK (`atk`)
    /// or DEF, once per what it counts, up to its `max`.
    fn sigil_boost(&self, r: CardRef, b: &StatBoost, atk: bool) -> i32 {
        use crate::rogue::{BoostPer, BoostWhile};
        let p = r.player;
        let op = opponent(p);
        let monsters = |q: PlayerId| -> Vec<CardRef> {
            (0..MONSTER_ZONES).map(|z| CardRef::monster(q, z)).filter(|&m| self.field_card(m).is_some()).collect()
        };
        let face_up = |q: PlayerId| -> Vec<CardRef> {
            monsters(q).into_iter().filter(|&m| self.field_card(m).is_some_and(|f| f.position.is_face_up())).collect()
        };
        let holds = |w: &BoostWhile| match w {
            BoostWhile::HandEmpty => self.players[p].hand.is_empty(),
            BoostWhile::Monsters { count } => monsters(p).len() == *count,
            BoostWhile::MonstersAtLeast { count } => monsters(p).len() >= *count,
            BoostWhile::GraveAttributes { attributes } => attributes.iter().all(|a| {
                self.players[p].graveyard.iter().enumerate().any(|(i, &id)| {
                    self.card(id).is_some_and(|c| c.is_monster())
                        && self.attributes_of(CardRef::grave(p, i)).iter().any(|x| x.eq_ignore_ascii_case(a))
                })
            }),
            BoostWhile::YourTurn => self.turn_player == p,
            BoostWhile::OpponentsTurn => self.turn_player != p,
            BoostWhile::LpBehind => self.players[p].lp < self.players[op].lp,
            BoostWhile::FewerMonsters => monsters(p).len() < monsters(op).len(),
            BoostWhile::TwoTypes => {
                let up = face_up(p);
                up.len() == 2 && monsters(p).len() == 2 && self.race_of(up[0]) != self.race_of(up[1])
            }
            BoostWhile::NoFieldSpell => !self.players[p].field_zone.as_ref().is_some_and(|f| f.position.is_face_up()),
            BoostWhile::Jester { heads } => self.players[p].jester == Some(*heads),
            BoostWhile::OwnFieldSpell => self.players[p].field_zone.as_ref().is_some_and(|f| f.position.is_face_up()),
            BoostWhile::FieldSpell => {
                (0..2).any(|q| self.field_card(CardRef::field_zone(q)).is_some_and(|f| f.position.is_face_up()))
            }
        };
        if !b.while_.iter().all(holds) {
            return 0;
        }
        let matching = |m: &CardRef| self.seen_at(*m).is_some_and(|c| b.counts(&c));
        let distinct = |mut v: Vec<String>| {
            v.sort();
            v.dedup();
            v.len()
        };
        let grave = &self.players[p].graveyard;
        let n = match b.per {
            None => 1,
            Some(BoostPer::Attribute) => distinct(face_up(p).into_iter().flat_map(|m| self.attributes_of(m)).map(|a| a.to_lowercase()).collect()),
            Some(BoostPer::Race) => distinct(face_up(p).into_iter().filter_map(|m| self.race_of(m)).map(|a| a.to_lowercase()).collect()),
            Some(BoostPer::NormalInGrave) => {
                grave.iter().filter(|&&id| self.card(id).is_some_and(|c| c.is_monster() && c.subtypes.contains(&Subtype::Normal))).count()
            }
            Some(BoostPer::RitualSummon) => (b.count_base + self.players[p].rituals) as usize,
            Some(BoostPer::MonsterInGrave) => grave.iter().filter(|&&id| self.card(id).is_some_and(|c| c.is_monster())).count(),
            Some(BoostPer::FaceUpSpellTrap) => (0..2)
                .flat_map(|q| (0..SPELL_TRAP_ZONES).map(move |z| CardRef::spell_trap(q, z)))
                .filter(|&t| self.field_card(t).is_some_and(|f| f.position.is_face_up()))
                .count(),
            Some(BoostPer::BanishedMonster) => (0..2)
                .flat_map(|q| self.players[q].banished.iter())
                .filter(|&&id| self.card(id).is_some_and(|c| c.is_monster()))
                .count(),
            Some(BoostPer::Banished) => (0..2).map(|q| self.players[q].banished.len()).sum(),
            Some(BoostPer::Matching) => face_up(p).into_iter().chain(face_up(op)).filter(matching).count(),
            Some(BoostPer::OtherMatching) => face_up(p).into_iter().filter(|m| *m != r).filter(matching).count(),
            Some(BoostPer::OtherSameRace) => {
                let race = self.race_of(r);
                face_up(p).into_iter().filter(|m| *m != r && race.is_some() && self.race_of(*m) == race).count()
            }
            Some(BoostPer::MonsterEquipped) => {
                self.equips_of(r).into_iter().filter(|(id, _)| self.card(*id).is_some_and(|c| c.is_monster())).count()
            }
            Some(BoostPer::UnionEquipped) => self
                .equips_of(r)
                .into_iter()
                .filter(|(id, _)| self.card(*id).is_some_and(|c| c.subtypes.contains(&Subtype::Union)))
                .count(),
            Some(BoostPer::SpellCounter) => {
                let zones = (0..MONSTER_ZONES)
                    .map(|z| CardRef::monster(p, z))
                    .chain((0..SPELL_TRAP_ZONES).map(|z| CardRef::spell_trap(p, z)))
                    .chain(std::iter::once(CardRef::field_zone(p)));
                zones.filter_map(|z| self.field_card(z)).map(|f| f.spell_counters as usize).sum()
            }
            Some(BoostPer::OtherOnField) => face_up(p).into_iter().chain(face_up(op)).filter(|m| *m != r).filter(matching).count(),
            Some(BoostPer::MatchingWithGrave) => {
                face_up(p).into_iter().chain(face_up(op)).filter(matching).count()
                    + grave.iter().filter(|&&id| self.card(id).is_some_and(|c| b.counts(&self.seen_as(p, c)))).count()
            }
        } as i32;
        let v = (if atk { b.atk } else { b.def }) * n;
        let v = b.max.map_or(v, |max| v.min(max));
        // Duelist Kingdom Rules: a share of its original ATK/DEF.
        let pct = if atk { b.atk_pct } else { b.def_pct };
        if pct == 0 {
            return v;
        }
        let base = if atk { self.base_atk(r) } else { self.base_def(r) };
        v + base.max(0) * pct / 100
    }

    /// The (first) Attribute of the card at `r` (see `attributes_of`).
    pub fn attribute_of(&self, r: CardRef) -> Option<String> {
        self.attributes_of(r).into_iter().next()
    }

    /// The Attributes of the card at `r`: as changed on the field (DNA
    /// Transplant, Homunculus, equips), else those its controller's
    /// Transplant sigils give it (in the hand, Deck and GY too), else its
    /// own (a Token's).
    pub fn attributes_of(&self, r: CardRef) -> Vec<String> {
        // Perfect Adaptation, Genetic Override: every one.
        if self.sigf_all_traits(r) {
            return crate::effects::ALL_ATTRIBUTES.iter().map(|s| s.to_string()).collect();
        }
        if let Some(a) = self.changed_attribute(r) {
            return vec![a];
        }
        // Unstable DNA, Genetic Override: wherever it is.
        if let (_, Some(a)) = self.sigf_set_traits(r) {
            return vec![a];
        }
        let Some(c) = self.card_at(r).and_then(|id| self.card(id)) else { return Vec::new() };
        let transplanted = self.sigr_transplants(r, c);
        if !transplanted.is_empty() {
            return transplanted;
        }
        let token = self.field_card(r).and_then(|fc| fc.token_stats.as_ref());
        token.map_or_else(|| c.attribute.clone(), |t| t.attribute.clone()).into_iter().collect()
    }

    /// The Attribute a lasting effect, the monster's own change or an equip
    /// gives the face-up monster at `r`.
    fn changed_attribute(&self, r: CardRef) -> Option<String> {
        if let Some(a) = self.ioc_attribute(r) {
            return Some(a);
        }
        // Scapegoat Pasture: the Attribute its Token copied.
        if let Some(a) = self.sigf_copied(r).and_then(|c| c.attribute.clone()) {
            return Some(a);
        }
        let fc = self.field_card(r)?;
        // Homunculus the Alchemic Being: its own change.
        if let Some(a) = fc.attribute.as_ref().filter(|_| r.loc == Location::Monster && fc.position.is_face_up()) {
            return Some(a.clone());
        }
        if r.loc == Location::Monster && fc.position.is_face_up() {
            for (eq, er) in self.equips_of(r) {
                if self.negated_at(er) {
                    continue;
                }
                let declared = self.field_card(er).and_then(|f| f.declared.first().copied());
                for e in self.card(eq).map(|c| c.effects.as_slice()).unwrap_or_default() {
                    for op in &e.operation {
                        if let Operation::Equip { announced_attribute: true, .. } = op
                            && let Some(a) = declared.and_then(|i| crate::effects::ALL_ATTRIBUTES.get(i as usize))
                        {
                            return Some(a.to_string());
                        }
                    }
                }
            }
        }
        None
    }

    /// The Level of the card at `r`: a monster's on the field as Tokens
    /// copy it and equips change it (Demotion).
    pub fn level_of(&self, r: CardRef) -> u8 {
        let Some(id) = self.card_at(r) else { return 0 };
        // With level changes in force (A Legendary Ocean).
        let base = self.level_at(r, id);
        let Some(fc) = self.field_card(r).filter(|_| r.loc == Location::Monster) else { return base };
        let mut level = fc.token_stats.as_ref().map_or(base, |t| t.level) as i32;
        // Scapegoat Pasture, Perfect Adaptation: the Level it copied.
        if let Some(l) = self.sigf_copied(r).and_then(|c| c.level) {
            level = l as i32;
        }
        level += fc.level_plus;
        if !fc.position.is_face_up() {
            return level as u8;
        }
        for (eq, er) in self.equips_of(r) {
            if self.negated_at(er) {
                continue;
            }
            for e in self.card(eq).map(|c| c.effects.as_slice()).unwrap_or_default() {
                for op in &e.operation {
                    if let Operation::Equip { level: l, .. } = op {
                        level += l;
                    }
                }
            }
        }
        level.max(1) as u8
    }

    /// How many more Spell Counters the face-up card at `r` can hold.
    /// Whether the face-up card at `r` can hold Spell Counters
    /// (`spell_counter`).
    pub(super) fn holds_spell_counters(&self, r: CardRef) -> bool {
        self.field_card(r).is_some_and(|f| f.position.is_face_up())
            && self.own_statics(r).iter().any(|s| matches!(s, Static::SpellCounter { .. }))
    }

    pub(super) fn counter_room(&self, r: CardRef) -> u32 {
        let Some(fc) = self.field_card(r).filter(|f| f.position.is_face_up()) else { return 0 };
        self.own_statics(r)
            .into_iter()
            .find_map(|s| match s {
                Static::SpellCounter { max, .. } => Some(max.map_or(u32::MAX, |m| m.saturating_sub(fc.spell_counters))),
                _ => None,
            })
            .unwrap_or(0)
    }

    /// The Spell Counters on the cards at `refs`.
    pub(super) fn counters_on(&self, refs: &[CardRef]) -> u32 {
        refs.iter().filter_map(|&r| self.field_card(r)).map(|f| f.spell_counters).sum()
    }

    /// The Union monster card equipping the monster at `r` (by its own
    /// effect), if any.
    pub(super) fn union_of(&self, r: CardRef) -> Option<CardRef> {
        self.equips_of(r).into_iter().map(|(_, er)| er).find(|&er| self.field_card(er).is_some_and(|f| f.union))
    }

    /// The Union destroyed instead of the monster at `r` (by battle, or with
    /// `effects` by a card effect too), if one protects it.
    pub(super) fn union_substitute(&self, r: CardRef, effects: bool) -> Option<CardRef> {
        if r.loc != Location::Monster {
            return None;
        }
        // A Union, or an Equip Spell (Mirror of Yata).
        self.equips_of(r).into_iter().map(|(_, er)| er).find(|&u| {
            self.own_statics(u).into_iter().any(|s| matches!(s, Static::DestroyInstead { effects: e } if e || !effects))
        })
    }

    /// The original ATK of the monster at `r` as effects set it (Adhesion
    /// Trap Hole, Amazoness Spellcaster).
    pub(super) fn base_atk(&self, r: CardRef) -> i32 {
        let Some(m) = self.field_card(r) else { return 0 };
        let (mut a, mut d) = m.token_stats.as_ref().map_or_else(|| self.card(m.card).map_or((0, 0), |c| (c.atk, c.def)), |t| (t.atk, t.def));
        // Megarock Dragon, Sand Moth.
        if let Some(b) = m.base_stats {
            (a, d) = b;
        }
        // Rogue sigil Mimicry.
        if let Some(b) = self.ss_base_stats(r) {
            (a, d) = b;
        }
        // Sword and Shield, Reversed Might: its original DEF.
        let swapped = self.statics().iter().any(|(o, _, s)| match s {
            Static::SwapBaseStats => true,
            Static::SwapBaseStatsOf { controller } => players_for(*controller, *o).contains(&r.player),
            _ => false,
        });
        let mut atk = if swapped { d } else { a };
        if m.base_halved {
            atk /= 2;
        }
        if m.stats_halved {
            atk /= 2;
        }
        if let Some((v, t)) = m.base_atk_set
            && t >= self.turn
        {
            atk = v;
        }
        atk
    }

    /// The original DEF of the monster at `r` (as [`Duel::base_atk`]).
    pub(super) fn base_def(&self, r: CardRef) -> i32 {
        let Some(m) = self.field_card(r) else { return 0 };
        let (mut a, mut d) = m.token_stats.as_ref().map_or_else(|| self.card(m.card).map_or((0, 0), |c| (c.atk, c.def)), |t| (t.atk, t.def));
        if let Some(b) = m.base_stats {
            (a, d) = b;
        }
        if let Some(b) = self.ss_base_stats(r) {
            (a, d) = b;
        }
        let swapped = self.statics().iter().any(|(o, _, s)| match s {
            Static::SwapBaseStats => true,
            Static::SwapBaseStatsOf { controller } => players_for(*controller, *o).contains(&r.player),
            _ => false,
        });
        let mut def = if swapped { a } else { d };
        if m.stats_halved {
            def /= 2;
        }
        def
    }

    /// Whether the monster at `r` must still attack this turn (Amazoness
    /// Archers) and could.
    pub(super) fn must_attack(&self, r: CardRef) -> bool {
        self.field_card(r).is_some_and(|m| {
            m.must_attack_turn == Some(self.turn)
                && m.position.is_attack()
                && m.attacks < self.max_attacks(r)
                && self.may_attack(r)
                && !self.attack_targets(r.idx).is_empty()
        })
    }

    /// The card a face-up card at `r` is also treated as (A Legendary
    /// Ocean: "Umi").
    /// Off the field the name holds too (Harpie Lady 1 in the Deck).
    pub(super) fn treated_as(&self, r: CardRef) -> Option<CardId> {
        // Tiki Peace: even face-down.
        if let Some(name) = self.tlm_as_normal(r) {
            return Some(name);
        }
        let id = if is_field(r.loc) {
            let f = self.field_card(r).filter(|f| f.position.is_face_up())?;
            // Rogue sigils Tainted Goddess Blessing, Mimicry.
            if let Some((name, _)) = self.ss_name(r) {
                return Some(name);
            }
            if self.negated_at(r) {
                return None;
            }
            f.card
        } else {
            self.card_at(r)?
        };
        self.card(id)?.effects.iter().flat_map(|e| e.statics.iter()).find_map(|s| match s {
            Static::TreatedAs { id } => Some(*id),
            _ => None,
        })
    }

    /// The Level of the monster `id` at `r` (in the hand or on the field)
    /// after lasting changes (A Legendary Ocean), at least 1.
    pub(super) fn level_at(&self, r: CardRef, id: CardId) -> u8 {
        let Some(c) = self.card(id) else { return 0 };
        // Shadow of Anubis.
        let mut level = self.arc_level(r).map_or(c.level as i32, i32::from);
        // Level Conversion Lab.
        if r.loc == Location::Hand
            && let Some(&(_, _, l)) = self.players[r.player].hand_level_set.iter().find(|&&(c, t, _)| c == id && t == self.turn)
        {
            level = l as i32;
        }
        for (owner, src, s) in self.statics() {
            if let Static::LevelChange { filter, by } = s
                && self.matches(&CardFilter { include_self: true, ..*filter }, owner, r, Some(src))
            {
                level += by;
            }
        }
        // Waning Star: in the hand, and on the field the turn it got there.
        if r.loc == Location::Hand {
            level -= self.hand_level_down(r.player, id);
        } else if r.loc == Location::Monster {
            level -= self.field_level_down(r, id);
        }
        level.clamp(1, 12) as u8
    }

    /// Whether Spell effects (of `user`'s, if known: Dust Barrier only stops
    /// the opponent's) don't reach the monster at `r` now (The Legendary
    /// Fisherman with Umi, Non-Spellcasting Area).
    pub(super) fn unaffected_by_spells(&self, r: CardRef, user: Option<PlayerId>) -> bool {
        r.loc == Location::Monster
            && (self.spell_immune(r, user) || self.own_statics(r).into_iter().any(|s| match s {
                Static::UnaffectedBySpells { needs } => needs.is_none_or(|f| !self.candidates(&f, r.player, Some(r)).is_empty()),
                _ => false,
            }))
    }

    /// Equip cards attached to the monster at `r`: (card id, its zone).
    pub fn equips_of(&self, r: CardRef) -> Vec<(CardId, CardRef)> {
        let mut out = Vec::new();
        for p in 0..2 {
            for (z, st) in self.players[p].spell_traps.iter().enumerate() {
                if let Some(st) = st
                    && st.equipped_to == Some(r)
                {
                    out.push((st.card, CardRef::spell_trap(p, z)));
                }
            }
        }
        out
    }
}

/// The Rogue sigil rules on how one monster's ATK/DEF change.
#[derive(Default)]
struct StatRules {
    /// Its gains count this many more times (Token Resonance).
    double: i32,
    /// Gains from each player's Field Spells count this many more times
    /// (Field Amplifier).
    field_double: [i32; 2],
    /// No fixed loss lowers its ATK/DEF, nor a "becomes 0" (Almighty);
    /// halving still does.
    no_loss: bool,
    /// What lowers it is halved (Stand Tall).
    halve_loss: bool,
    /// Original ATK and DEF switched (Sword and Shield).
    swap: bool,
}

impl StatRules {
    /// The sum of `parts` (each change, and the player whose Field Spell
    /// gives it), with these rules.
    fn total(&self, parts: &[(i32, Option<PlayerId>)]) -> i32 {
        let mut gain: i32 = parts.iter().map(|p| p.0.max(0)).sum();
        gain += parts.iter().filter_map(|&(x, f)| f.map(|o| self.field_double[o] * x.max(0))).sum::<i32>();
        gain += self.double * gain;
        let loss: i32 = parts.iter().map(|p| p.0.min(0)).sum();
        let loss = if self.no_loss {
            0
        } else if self.halve_loss {
            loss - loss / 2
        } else {
            loss
        };
        gain + loss
    }
}
