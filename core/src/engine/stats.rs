//! What cards are now: ATK and DEF with what changes them, Level, Type,
//! Attribute, equips, and the lasting effects of face-up cards.

use super::*;
use crate::script::op::{players_rule, rule};

/// The names in `list` whose bit is set.
pub(super) fn names_in(list: &[&str], bits: u32) -> Vec<String> {
    list.iter().enumerate().filter(|(i, _)| bits >> i & 1 != 0).map(|(_, x)| x.to_string()).collect()
}

/// The bits of `names` in `list`.
pub(super) fn bits_of(list: &[&str], names: &[String]) -> u32 {
    list.iter().enumerate().filter(|(_, x)| names.iter().any(|n| n.eq_ignore_ascii_case(x))).fold(0, |b, (i, _)| b | 1 << i)
}

/// What sigils give a Trap Monster, and its `own`.
fn with_own(made: Option<Vec<String>>, own: &str) -> Vec<String> {
    let mut all = made.unwrap_or_default();
    if !all.iter().any(|x| x.eq_ignore_ascii_case(own)) {
        all.push(own.to_string());
    }
    all
}

impl Duel {
    /// The monster at `r`'s ATK now (its printed ATK off the field).
    pub fn atk(&self, r: CardRef) -> i32 {
        self.stat(r, 0)
    }

    /// The monster at `r`'s DEF now (its printed DEF off the field).
    pub fn def(&self, r: CardRef) -> i32 {
        self.stat(r, 1)
    }

    /// The printed ATK of the card at `r`.
    pub fn base_atk(&self, r: CardRef) -> i32 {
        if let Some(t) = self.trap_monster_at(r) {
            return if self.stats_swapped(r) { t.def } else { t.atk };
        }
        let (a, d) = self.card_at(r).and_then(|id| self.card(id)).map_or((0, 0), |c| (c.atk, c.def));
        if self.stats_swapped(r) { d } else { a }
    }

    /// Reversed Might: the ATK and DEF the face-up monster at `r` started
    /// with are swapped; what a card makes them later isn't.
    fn stats_swapped(&self, r: CardRef) -> bool {
        r.loc == Location::Monster
            && self.players.iter().any(|p| !p.sigils.is_empty())
            && self.field_card(r).is_some_and(|m| m.position.is_face_up())
            && self.rule_on(rule::ORIGINAL_STATS_SWAPPED, r)
    }

    /// The original ATK and DEF the monster at `r` was given: a Token's are
    /// those it started with, so Reversed Might swaps them.
    fn given_stats(&self, r: CardRef) -> Option<[i32; 2]> {
        let [a, d] = self.field_card(r)?.base_stats?;
        let token = self.card_at(r).and_then(|id| self.card(id)).is_some_and(|c| c.is_token());
        Some(if token && self.stats_swapped(r) { [d, a] } else { [a, d] })
    }

    /// The monster a Trap Card in a Monster Zone is (Embodiment of Apophis).
    /// A Trap Card Special Summoned as a monster that is not a Trap Card
    /// (Tiki Peace's).
    pub(super) fn not_trap_at(&self, r: CardRef) -> bool {
        self.trap_monster_at(r).is_some_and(|t| t.not_trap)
    }

    pub fn trap_monster_at(&self, r: CardRef) -> Option<crate::state::TrapMonster> {
        self.field_card(r).filter(|_| r.loc == Location::Monster).and_then(|f| f.trap_monster)
    }

    /// The printed DEF of the card at `r`.
    pub fn base_def(&self, r: CardRef) -> i32 {
        if let Some(t) = self.trap_monster_at(r) {
            return if self.stats_swapped(r) { t.atk } else { t.def };
        }
        let (a, d) = self.card_at(r).and_then(|id| self.card(id)).map_or((0, 0), |c| (c.atk, c.def));
        if self.stats_swapped(r) { a } else { d }
    }

    /// ATK (`k` 0) or DEF (1): the printed value, plus its equips' and the
    /// field's boosts while it is face-up on the field.
    fn stat(&self, r: CardRef, k: usize) -> i32 {
        // Gradius' Option: the ATK/DEF its "Gradius" has now.
        if r.loc == Location::Monster
            && self.field_card(r).is_some_and(|m| m.position.is_face_up())
            && let Some(g) = self.equipped_monster(r).filter(|&g| g != r && self.field_card(g).is_some_and(|m| m.position.is_face_up()))
            && self.rule_on(rule::COPY_LINKED_STATS, r)
            && !self.rule_on(rule::COPY_LINKED_STATS, g)
        {
            return self.stat(g, k);
        }
        // Cipher Soldier: during this damage calculation only, on top of
        // whatever sets the ATK (Fairy Box).
        let calc: i32 = match self.field_card(r).filter(|m| r.loc == Location::Monster && m.position.is_face_up()) {
            Some(m) => {
                let each = m.boosts.iter().filter(|&&(_, _, t)| t == super::script::DAMAGE_CALC_BOOST).map(|&(a, d, _)| self.gained(r, if k == 0 { a } else { d }));
                let (up, down) = each.fold((0, 0), |(u, l), n| (u + n.max(0), l + n.min(0)));
                up + self.lessened(r, down)
            }
            None => 0,
        };
        (self.stat_before_calc(r, k) + calc).max(0)
    }

    fn stat_before_calc(&self, r: CardRef, k: usize) -> i32 {
        let on_field = r.loc == Location::Monster && self.field_card(r).is_some_and(|m| m.position.is_face_up());
        if !on_field {
            return if k == 0 { self.base_atk(r) } else { self.base_def(r) };
        }
        // Original ATK and DEF switched this turn (Shield & Sword): each is
        // read as the other.
        let swapped = self.field_card(r).is_some_and(|m| m.swapped_turn == Some(self.turn));
        let k_orig = if swapped { 1 - k } else { k };
        let base = if k_orig == 0 { self.base_atk(r) } else { self.base_def(r) };
        // Become its original ATK/DEF (Twin-Headed Behemoth).
        let base = self.given_stats(r).map_or(base, |b| b[k_orig]);
        // Switched this turn (Amazoness Spellcaster).
        let base = match self.tracked(r).and_then(|t| self.lasting.turn_base_atk.iter().rev().find(|&&(u, turn, _)| u == t && turn == self.turn)) {
            Some(&(_, _, n)) if k_orig == 0 => n,
            _ => base,
        };
        // Its original DEF as an effect set it for this turn.
        let base = match self.tracked(r).and_then(|t| self.lasting.turn_base_def.iter().rev().find(|&&(u, turn, _)| u == t && turn == self.turn)) {
            Some(&(_, _, n)) if k_orig == 1 => n,
            _ => base,
        };
        // Cat's Ear Tribe: the original ATK of the opponent's monster
        // battling it in that monster's turn, in the Damage Step.
        let base = if k == 0 && self.cats_ear_battler(r) { 200 } else { base };
        // Set till the end of this turn (Unity).
        if let Some(&(_, _, n)) = self.tracked(r).filter(|_| k == 1).and_then(|t| self.lasting.turn_def.iter().rev().find(|&&(u, turn, _)| u == t && turn == self.turn)) {
            return n.max(0);
        }
        // Set for this damage calculation, whatever else applies.
        if let Some(n) = self.field_card(r).and_then(|m| m.calc_atk).filter(|_| k == 0) {
            return n.max(0);
        }
        // Set till the end of the Battle Phase (Fairy Box).
        if let Some(t) = self.field_card(r).filter(|_| k == 0).map(|m| m.tracked())
            && let Some(&(_, n)) = self.battle_atk.iter().find(|&&(u, _)| u == t)
        {
            return n.max(0);
        }
        // Mokey Mokey Smackdown: every one of that name its player controls.
        if k == 0 && !self.lasting.name_atk.is_empty() {
            let key = self.card_at(r).map(|id| self.name_key(id));
            if let Some(&(_, _, _, n)) = self.lasting.name_atk.iter().rev().find(|(p, name, t, _)| *p == r.player && *t == self.turn && Some(name) == key.as_ref()) {
                return n.max(0);
            }
        }
        // Set till the end of this turn (Goddess of Whim).
        if let Some((n, _)) = self.field_card(r).and_then(|m| m.turn_atk).filter(|&(_, t)| k == 0 && t == self.turn) {
            return n.max(0);
        }
        // Micro Ray.
        if let Some((n, _)) = self.field_card(r).and_then(|m| m.turn_def).filter(|&(_, t)| k == 1 && t == self.turn) {
            return n.max(0);
        }
        // Weapon Change: what it was, switched as that resolved.
        let switched: i32 = self.field_card(r).map_or(0, |m| {
            m.switched
                .iter()
                .filter(|s| self.turn <= s.until && self.find(s.by).is_some_and(|at| self.field_card(at).is_some_and(|f| f.position.is_face_up()) && !self.negated_at(at)))
                .map(|s| if k == 0 { s.atk } else { s.def })
                .sum()
        });
        // Its final ATK/DEF (Copycat), while it isn't negated.
        if let Some(s) = self.field_card(r).and_then(|m| m.final_stats).filter(|_| !self.negated_at(r)) {
            return (s[k] + switched).max(0);
        }
        // Arsenal Bug, alone.
        let base = match self.original_stats(r) {
            Some(s) => s[k_orig],
            None => base,
        };
        // An equip that sets its original ATK/DEF (Cocoon of Evolution).
        let base = self
            .equips_of(r)
            .into_iter()
            .filter(|&(_, eq)| !self.negated_at(eq))
            .filter_map(|(_, eq)| self.field_card(eq))
            .filter(|f| f.position.is_face_up())
            .find_map(|f| f.script_original)
            .map_or(base, |o| o[k_orig]);
        // Adhesion Trap Hole.
        let base = match self.field_card(r) {
            Some(m) if k_orig == 0 => (0..m.orig_halved).fold(base, |b, _| (b + 1) / 2),
            _ => base,
        };
        // Hourglass of Courage: halved (rounded up) until the End Phase of
        // its controller's next turn, doubled after.
        let base = match self.field_card(r).and_then(|m| m.halved_until) {
            Some(t) if self.turn < t || self.turn == t && self.phase != Phase::End => (base + 1) / 2,
            Some(_) => base * 2,
            None => base,
        };
        // Shrink: halved (rounded up) till the end of the turn, over the rest.
        let base = match self.field_card(r).and_then(|m| m.shrunk) {
            Some((n, t)) if k_orig == 0 && t == self.turn => (0..n).fold(base, |b, _| (b + 1) / 2),
            _ => base,
        };
        // Megamorph: doubled while its controller has less LP, halved
        // while more.
        let immune = |at: CardRef| self.immune_to(r, at);
        let base = match self.equips_of(r).into_iter().find(|&(id, eq)| {
            k == 0
                && !immune(eq)
                && !self.negated_at(eq)
                && self.card(id).is_some_and(|c| c.continuous().any(|c| *c == Continuous::EquippedLpScaledAtk))
        }) {
            Some((_, eq)) => {
                let (mine, theirs) = (self.players[eq.player].lp, self.players[opponent(eq.player)].lp);
                match mine.cmp(&theirs) {
                    Ordering::Less => base * 2,
                    Ordering::Greater => base / 2,
                    Ordering::Equal => base,
                }
            }
            None => base,
        };
        // Maju Garzett: its ATK becomes a number, over its original ATK.
        let base = match self.own_lasting(r, |c| match *c {
            Continuous::AtkBecomes { per } if k == 0 => Some(per),
            _ => None,
        }) {
            Some(per) => self.script_count(r.player, r, per),
            None => base,
        };
        // Token Resonance: each gain, again for each copy.
        let times = 1 + self.double_gains(r);
        let more = |n: i32| if n > 0 { n * times } else { n };
        // What adds, and what subtracts: sigils lessen the second.
        let split = |n: i32| (n.max(0), n.min(0));
        let add = |a: (i32, i32), n: i32| (a.0 + split(n).0, a.1 + split(n).1);
        let equips = self
            .equips_of(r)
            .into_iter()
            .filter(|&(_, eq)| !immune(eq))
            .filter(|&(_, eq)| !self.negated_at(eq))
            .filter_map(|(_, eq)| self.field_card(eq))
            .filter(|f| f.position.is_face_up())
            .map(|f| more(f.script_equip[k]))
            .fold((0, 0), add);
        // Gained till the end of this turn (Rush Recklessly).
        let turn: i32 = self
            .field_card(r)
            .and_then(|m| m.turn_boost)
            .filter(|&(_, _, t)| t == self.turn)
            .map_or(0, |(a, d, _)| if k == 0 { a } else { d });
        let gains = self.field_card(r).and_then(|m| m.turn_gains).filter(|&(_, _, t)| t == self.turn).map_or(0, |(a, d, _)| if k == 0 { a } else { d });
        // Past this turn (Bazoo the Soul-Eater, Zombyra the Dark).
        let changes = self.field_card(r).map_or((0, 0), |m| {
            m.boosts.iter().filter(|&&(_, _, t)| self.turn <= t && t != super::script::DAMAGE_CALC_BOOST).map(|&(a, d, _)| more(if k == 0 { a } else { d })).fold(equips, add)
        });
        let changes = add(add(changes, gains * times), turn - gains);
        let changes = if k == 0 { add(add(changes, more(self.tributed_atk(r))), more(self.union_attack_bonus(r))) } else { changes };
        let races = self.races_of(r);
        let attributes = self.attributes_of(r);
        // Field Amplifier: what its player's Field Spell adds, again.
        let field_times = [0, 1].map(|p| 1 + self.players_rules(p, players_rule::DOUBLE_FIELD).len() as i32);
        let changes = self
            .continuous()
            .into_iter()
            .filter(|&(_, at, _)| !immune(at))
            .filter_map(|(p, at, c)| {
                let n = match c {
                Continuous::Boost { races: rs, atk, def } if rs.iter().any(|x| races.iter().any(|y| y.eq_ignore_ascii_case(x))) => {
                    Some(if k == 0 { atk } else { def })
                }
                Continuous::BoostAttribute { attributes: xs, atk, def } if xs.iter().any(|x| attributes.iter().any(|y| y.eq_ignore_ascii_case(x))) => {
                    Some(if k == 0 { atk } else { def })
                }
                // Its own, counted now (Shadow Ghoul's monsters in the GY).
                Continuous::Gains { atk, def, per } if at == r => Some(if k == 0 { atk } else { def } * self.script_count(p, at, per)),
                // Any filter (Chorus of Sanctuary).
                Continuous::BoostIf { atk, def, pred } if self.script_pred_on(at, pred, r) => Some(if k == 0 { atk } else { def }),
                Continuous::BoostIfPer { atk, def, pred, per } if self.script_pred_on(at, pred, r) => {
                    Some(if k == 0 { atk } else { def } * self.script_count_for(p, at, per, r))
                }
                // Its equip card's, counted by the equip (Germ Infection).
                Continuous::EquippedGains { atk, def, per } if self.is_equipped_to(at, r) => {
                    Some(if k == 0 { atk } else { def } * self.script_count(p, at, per))
                }
                _ => None,
                }?;
                Some(if at.loc == Location::FieldZone && n > 0 { n * field_times[at.player] } else { n })
            })
            .map(more)
            .fold(changes, add);
        // Reverse Trap: what adds or subtracts is reversed till the end of
        // the turn, the End Phase included (ygopro's `RESET_PHASE+PHASE_END`);
        // a doubling (Limiter Removal) is not.
        let scaled: i32 = self
            .field_card(r)
            .and_then(|m| m.turn_scaled)
            .filter(|&(_, _, t)| t == self.turn)
            .map_or(0, |(a, d, _)| if k == 0 { a } else { d });
        let (scaled, switched) = if scaled.min(switched) < 0 && self.sigil_rule(rule::NO_STAT_LOSS, r) { (scaled.max(0), switched.max(0)) } else { (scaled, switched) };
        // Metalmorph: attacking a monster, half its ATK (rounded up) for
        // each, in damage calculation only; Reverse Trap turns it to a loss.
        let half_target: i32 = match self.attacking() {
            Some((a, AttackTarget::Monster(z))) if k == 0 && self.in_damage_calc && a == r => {
                let each = self
                    .equips_of(r)
                    .into_iter()
                    .filter(|&(_, eq)| !immune(eq))
                    .filter(|&(_, eq)| !self.negated_at(eq) && self.field_card(eq).is_some_and(|f| f.position.is_face_up()))
                    .filter(|&(id, _)| self.card(id).is_some_and(|c| c.continuous().any(|c| *c == Continuous::EquippedAttackHalfTarget)))
                    .count() as i32;
                if each > 0 { each * ((self.atk(CardRef::monster(self.defender_side(a.player), z)) + 1) / 2) } else { 0 }
            }
            _ => 0,
        };
        // Mirage Knight: the original ATK of the opponent's monster it
        // battles, in damage calculation only.
        let mirage: i32 = match self.attacking() {
            Some((a, AttackTarget::Monster(z))) if k == 0 && self.in_damage_calc => {
                let d = CardRef::monster(self.defender_side(a.player), z);
                let other = if a == r { Some(d) } else if d == r { Some(a) } else { None };
                match other {
                    Some(o) if o.player != r.player && self.field_card(o).is_some() && self.rule_on(rule::GAINS_BATTLER_ORIGINAL_ATK, r) => self.original_atk_now(o),
                    _ => 0,
                }
            }
            _ => 0,
        };
        // A "?" ATK or DEF is nothing until its card says what it is
        // (Megarock Dragon, The Wicked Eraser).
        let (up, down) = add(add(changes, more(half_target)), more(mirage));
        let (up, down) = if self.reversed_turn == Some(self.turn) { (-down, -up) } else { (up, down) };
        let total = (base.max(0) + up + self.lessened(r, down) + scaled + switched).max(0);
        // The Wicked Dreadroot: every monster but it, last of all.
        let total = self.live_rules(rule::HALVES_OTHER_MONSTERS).into_iter().filter(|&(at, _)| at != r && !(at.player != r.player && self.sigil_rule(rule::NO_STAT_LOSS, r))).fold(total, |a, _| (a + 1) / 2);
        // Dark Artist: attacked by a monster of those Attributes, its DEF
        // is halved (rounded up) in damage calculation.
        if k == 1
            && self.in_damage_calc
            && let Some((a, AttackTarget::Monster(z))) = self.attacking()
            && r == CardRef::monster(self.defender_side(a.player), z)
            && self.card_at(r).and_then(|id| self.card(id)).is_some_and(|c| {
                let attrs = self.attributes_of(a);
                c.continuous().any(|c| matches!(c, Continuous::HalveDefAgainst { attributes: xs } if xs.iter().any(|x| attrs.iter().any(|y| y.eq_ignore_ascii_case(x)))))
            })
            && !self.negated_at(r)
            && !self.sigil_rule(rule::NO_STAT_LOSS, r)
        {
            return (total + 1) / 2;
        }
        // Mirror Wall: halved (rounded up) for each still there.
        if k == 0
            && let Some(m) = self.field_card(r)
            && !m.halved_by.is_empty()
            && !self.sigil_rule(rule::NO_STAT_LOSS, r)
        {
            let walls: Vec<Tracked> = self.mirror_walls(opponent(r.player)).into_iter().filter(|&w| !self.unaffected_by(r, w)).filter_map(|w| self.tracked(w)).collect();
            let n = m.halved_by.iter().filter(|w| walls.contains(w)).count();
            return (0..n).fold(total, |a, _| (a + 1) / 2);
        }
        total
    }

    /// The original ATK and DEF the monster at `r` gives itself while its
    /// condition holds (`original_stats_while`: Arsenal Bug).
    fn original_stats(&self, r: CardRef) -> Option<[i32; 2]> {
        let numbers = self.card_at(r).and_then(|id| self.card(id))?.continuous().find_map(|c| match c {
            Continuous::OriginalStats { atk, def } => Some([*atk, *def]),
            _ => None,
        })?;
        self.own_rule(r, rule::ORIGINAL_STATS_WHILE).then_some(numbers)
    }

    /// `p`'s face-up Mirror Walls (`halve_attackers()`), not negated.
    pub(super) fn mirror_walls(&self, p: PlayerId) -> Vec<CardRef> {
        (0..SPELL_TRAP_ZONES)
            .map(|z| CardRef::spell_trap(p, z))
            .filter(|&w| {
                self.field_card(w).is_some_and(|f| {
                    f.position.is_face_up() && !self.unresolved_card(f) && self.card(f.card).is_some_and(|c| c.continuous().any(|c| *c == Continuous::HalveAttackers))
                }) && !self.negated_at(w)
            })
            .collect()
    }

    /// What `id` would have as `p`'s face-up Attack Position monster (the
    /// card list's preview of a monster in a pile).
    pub fn preview_stats(&mut self, p: PlayerId, id: CardId) -> Option<(i32, i32)> {
        let card = self.card(id)?;
        if !card.is_monster() {
            return None;
        }
        let (atk, def) = (card.atk, card.def);
        let zone = self.players[p].monsters.iter().position(Option::is_none);
        let Some(zone) = zone else { return Some((atk, def)) };
        let r = CardRef::monster(p, zone);
        self.players[p].monsters[zone] = Some(FieldCard::new(id, Position::FaceUpAttack, self.turn));
        let stats = (self.atk(r), self.def(r));
        self.players[p].monsters[zone] = None;
        Some(stats)
    }

    /// The equip cards equipped to the monster at `r`: (card, where it is).
    /// The cards `link`ed to the monster at `r` (Spellbinding Circle; a
    /// monster's too: Invitation to a Dark Sleep).
    pub fn links_of(&self, r: CardRef) -> Vec<CardRef> {
        let mut out = Vec::new();
        let Some(t) = self.tracked(r) else { return out };
        for p in 0..2 {
            let pl = &self.players[p];
            let sts = pl.spell_traps.iter().enumerate().map(|(z, c)| (CardRef::spell_trap(p, z), c));
            let mons = pl.monsters.iter().enumerate().map(|(z, c)| (CardRef::monster(p, z), c));
            for (at, c) in sts.chain(mons) {
                if c.as_ref().is_some_and(|c| c.tie.link && c.equipped_to == Some(t)) {
                    out.push(at);
                }
            }
        }
        out
    }

    pub fn equips_of(&self, r: CardRef) -> Vec<(CardId, CardRef)> {
        let mut out = Vec::new();
        let Some(t) = self.tracked(r) else { return out };
        for p in 0..2 {
            for (z, st) in self.players[p].spell_traps.iter().enumerate() {
                if let Some(st) = st
                    && st.equipped_to == Some(t)
                    && !st.tie.link
                {
                    out.push((st.card, CardRef::spell_trap(p, z)));
                }
            }
        }
        out
    }

    /// The Level of the card at `r`.
    pub fn level_of(&self, r: CardRef) -> u8 {
        // Perfect Adaptation: the Level it copied.
        let copied = self.field_card(r).filter(|f| r.loc == Location::Monster && f.position.is_face_up()).and_then(|f| f.copied);
        let level = match self.trap_monster_at(r) {
            Some(t) => t.level,
            None if copied.is_some() => copied.map_or(0, |c| c.level),
            None => self.card_at(r).and_then(|id| self.card(id)).map_or(0, |c| c.level),
        };
        let level = self.given(r, |t| t.level).map_or(level, |(_, n)| n);
        // Ancient Dragon: the Levels it gained on the field.
        let level = level.saturating_add(self.field_card(r).filter(|_| r.loc == Location::Monster).map_or(0, |m| m.level_up));
        // Shadow of Anubis: "Sphinx" monsters in the hand.
        let level = if r.loc == Location::Hand && level > 0 && self.sigil_rule(rule::LEVEL_FOUR_IN_HAND, r) { 4 } else { level };
        // A Legendary Ocean, Demotion: in the hand, or face-up on the field.
        let applies = r.loc == Location::Hand || r.loc == Location::Monster && self.field_card(r).is_some_and(|m| m.position.is_face_up());
        if level == 0 || !applies {
            return level;
        }
        // Level Conversion Lab: this turn the Level is what it rolled (a
        // later Cost Down lowers that).
        let level = self.tracked(r).and_then(|t| self.lasting.level_set.iter().rev().find(|&&(u, turn, _)| u == t.uid && turn == self.turn)).map_or(level, |&(_, _, n)| n);
        let lower = self.live_rules(rule::LOWER_LEVEL).into_iter().filter(|&(at, pred)| !self.immune_to(r, at) && self.script_pred_on(at, pred, r)).count();
        // Cost Down: this turn.
        let cost_down: i32 = self.tracked(r).map_or(0, |t| self.lasting.level_down.iter().filter(|&&(u, turn, _)| u == t.uid && turn == self.turn).map(|&(_, _, n)| n).sum());
        (level as i32 - lower as i32 - cost_down).max(1) as u8
    }

    /// The Tributes the monster in the hand at `r` needs to be Normal
    /// Summoned or Set, by its Level now (A Legendary Ocean), and the
    /// additional ones its player must Tribute (Tribute Payment).
    pub(super) fn tributes_for(&self, r: CardRef) -> usize {
        self.with_more_tributes(r.player, self.usual_tributes(r))
    }

    /// `n` Tributes, and Tribute Payment's for `p`: none for a monster that
    /// needs none.
    pub(super) fn with_more_tributes(&self, p: PlayerId, n: usize) -> usize {
        if n == 0 { 0 } else { n + self.more_tributes(p) }
    }

    /// [`Self::tributes_for`] without Tribute Payment's.
    pub(super) fn usual_tributes(&self, r: CardRef) -> usize {
        // Victory Dragon, the Wicked Gods: that many, whatever the Level.
        if let Some(n) = self.card_at(r).and_then(|id| self.summon_rule(id, crate::script::op::summon_rule::MUST_TRIBUTE)) {
            // Tribute Free: 1 less, however many copies (as upstream).
            return (n >> 8) as usize - self.tributes_off(r).min(1);
        }
        if r.loc == Location::Hand && self.sigil_rule(rule::NO_TRIBUTES_NEEDED, r) {
            return 0;
        }
        let n: usize = match self.level_of(r) {
            0..=4 => 0,
            5 | 6 => 1,
            _ => 2,
        };
        n.saturating_sub(self.tributes_off(r))
    }

    /// The Types of the card at `r` (one, for a monster): a face-up monster
    /// on the field is the Type a face-up DNA Surgery declared. Sigils can
    /// change it wherever it is, and give a monster several.
    pub fn races_of(&self, r: CardRef) -> Vec<String> {
        let mut out = self.races_without_field_spells(r);
        if r.loc == Location::Monster && self.field_card(r).is_some_and(|m| m.position.is_face_up()) {
            // Cold Blood adds to the monster's own Types only: what replaces
            // them came later.
            let own = self.replaced_race(r).is_none() && self.made_at(r, crate::script::op::everywhere::RACE).is_none();
            // A ridden Dragon's riders' too.
            let riders = self.field_card(r).filter(|_| own).map_or(Vec::new(), |m| m.riders.iter().filter_map(|x| self.card(x.1)?.race.clone()).collect());
            // Outbreak's "treated as a Zombie monster".
            let also = self.field_card(r).filter(|_| own).and_then(|m| m.also_race).map(|t| crate::effects::RACES[t as usize].to_string());
            for t in riders.into_iter().chain(also).chain(if own { self.field_spell_types(r) } else { Vec::new() }) {
                if !out.iter().any(|x| x.eq_ignore_ascii_case(&t)) {
                    out.push(t);
                }
            }
        }
        // Vampire Lord: the monsters in the opponent's GY.
        if r.loc == Location::Grave && !out.is_empty() && self.grave_is_zombie(r.player) && !out.iter().any(|x| x.eq_ignore_ascii_case("zombie")) {
            out.push("zombie".into());
        }
        out
    }

    fn races_without_field_spells(&self, r: CardRef) -> Vec<String> {
        // A card on the field came after the sigils.
        if let Some(all) = self.replaced_race(r) {
            return all;
        }
        let made = self.made_at(r, crate::script::op::everywhere::RACE);
        if r.loc == Location::Monster && self.field_card(r).is_some_and(|m| m.position.is_face_up()) {
            // A Trap Monster's own is added to what sigils give; a copying
            // Token's replaces it.
            if let Some(t) = self.trap_monster_at(r) {
                return with_own(made.filter(|_| !self.is_token_at(r)), crate::effects::ALL_RACES[t.race as usize]);
            }
            // Perfect Adaptation.
            if made.is_none() && self.every_type(r) {
                return crate::effects::ALL_RACES.iter().map(|x| x.to_string()).collect();
            }
        }
        made.unwrap_or_else(|| self.card_at(r).and_then(|id| self.card(id)).and_then(|c| c.race.clone()).into_iter().collect())
    }

    /// The Types an effect replaces those of the face-up monster at `r`
    /// with, if one does.
    fn replaced_race(&self, r: CardRef) -> Option<Vec<String>> {
        if r.loc != Location::Monster || !self.field_card(r).is_some_and(|m| m.position.is_face_up()) {
            return None;
        }
        // D. Tribe: this turn. Parasite Paracide: its controller's monsters.
        // DNA Surgery.
        if let Some(t) = self.turn_race(r.player).or_else(|| self.side_race(r.player)) {
            return Some(vec![crate::effects::RACES[t].to_string()]);
        }
        let declared = self.declared_race(r).filter(|_| !self.unaffected(r)).map(|(at, d)| (at, vec![crate::effects::RACES[d].to_string()]));
        let given = self.given(r, |t| t.races).map(|(at, m)| (at, names_in(&crate::effects::ALL_RACES, m)));
        declared.into_iter().chain(given).max_by_key(|&(at, _)| at).map(|(_, all)| all)
    }

    fn is_token_at(&self, r: CardRef) -> bool {
        self.card_at(r).and_then(|id| self.card(id)).is_some_and(|c| c.is_token())
    }

    /// The last of what the face-up monster at `r` was given now
    /// (`FieldCard::traits`) that has `of`, and when.
    fn given<T>(&self, r: CardRef, of: impl Fn(&crate::state::Traits) -> Option<T>) -> Option<(u32, T)> {
        let m = self.field_card(r).filter(|m| r.loc == Location::Monster && m.position.is_face_up())?;
        m.traits.iter().rev().filter(|t| t.until.is_none_or(|turn| turn == self.turn)).find_map(|t| Some((t.at, of(t)?)))
    }

    /// How many sigils double what the monster at `r` gains (Token
    /// Resonance).
    fn double_gains(&self, r: CardRef) -> i32 {
        if self.no_sigils() {
            return 0;
        }
        let holds = |at: CardRef, c: &Continuous| matches!(*c, Continuous::Rule { kind: rule::DOUBLE_GAINS, pred } if self.script_pred_on(at, pred, r));
        (0..2).flat_map(|p| self.sigil_effects(p)).filter(|&(at, c)| holds(at, c)).count() as i32
    }

    /// The ATK or DEF the monster at `r` loses in all (`n`, 0 or below), as
    /// sigils lessen it: none (Almighty), or half, what is left rounded up
    /// (Stand Tall).
    fn lessened(&self, r: CardRef, n: i32) -> i32 {
        if n == 0 || self.no_sigils() {
            n
        } else if self.sigil_rule(rule::NO_STAT_LOSS, r) {
            0
        } else if self.sigil_rule(rule::HALF_STAT_LOSS, r) {
            n + -n / 2
        } else {
            n
        }
    }

    /// The effect resolving is the opponent's, and a sigil keeps its effects
    /// from setting, halving or switching the ATK/DEF of the monster at `r`
    /// (Almighty).
    pub(super) fn stats_kept(&self, r: CardRef) -> bool {
        !self.no_sigils() && self.effect_player == Some(opponent(r.player)) && self.sigil_rule(rule::NO_STAT_LOSS, r)
    }

    /// `n` ATK or DEF, as the monster at `r` gains it.
    fn gained(&self, r: CardRef, n: i32) -> i32 {
        if n > 0 { n * (1 + self.double_gains(r)) } else { n }
    }

    /// The Type a face-up `race_becomes(declared())` card declared (DNA
    /// Surgery), looked at directly (not through `continuous`, which reads
    /// Types).
    fn declared_race(&self, r: CardRef) -> Option<(u32, usize)> {
        self.last_declared(r, Continuous::RaceDeclared, crate::effects::RACES.len())
    }

    /// What the face-up Spell/Trap with the rule `rule` that declared last
    /// declared (under `n`), and when; not while its activation is still
    /// on the chain.
    fn last_declared(&self, r: CardRef, rule: Continuous, n: usize) -> Option<(u32, usize)> {
        self.players
            .iter()
            .enumerate()
            .flat_map(|(p, side)| side.spell_traps.iter().flatten().map(move |f| (p, f)))
            .filter(|(_, f)| self.card(f.card).is_some_and(|c| c.continuous().any(|c| *c == rule)))
            .filter(|&(p, f)| !self.spell_trap_immune(r, p, f.card))
            .map(|(_, f)| f)
            .filter(|f| f.position.is_face_up() && f.negated_turn != Some(self.turn))
            .filter(|f| !self.unresolved_card(f))
            .filter_map(|f| Some((f.declared_at, f.declared.filter(|&d| (d as usize) < n)? as usize)))
            .max_by_key(|&(at, _)| at)
    }

    /// The Type a face-up `race_becomes(<Type>)` monster of `p`'s gives
    /// their monsters (Parasite Paracide).
    fn side_race(&self, p: PlayerId) -> Option<usize> {
        self.players[p].monsters.iter().flatten().filter(|m| m.position.is_face_up() && m.negated_turn != Some(self.turn)).find_map(|m| {
            self.card(m.card)?.continuous().find_map(|c| match c {
                Continuous::RaceSide { race } if (*race as usize) < crate::effects::RACES.len() => Some(*race as usize),
                _ => None,
            })
        })
    }

    /// The monster at `r` is unaffected by Spell effects now (Deepsea
    /// Warrior, The Legendary Fisherman: while "Umi" is face-up).
    pub fn spell_immune(&self, r: CardRef) -> bool {
        self.own_rule(r, rule::SPELL_IMMUNE) || self.rule_on(rule::UNAFFECTED_BY_OTHER_SPELLS, r)
    }

    /// The monster at `r` is unaffected by the effects of `p`'s Spells now,
    /// as above or while that player's opponent's card says so (Metallizing
    /// Parasite - Lunatite).
    pub(super) fn spell_immune_from(&self, r: CardRef, p: PlayerId) -> bool {
        self.spell_immune(r) || !self.rules(rule::OPPONENT_SPELL_IMMUNE).is_empty() && self.live_rules(rule::OPPONENT_SPELL_IMMUNE).iter().any(|&(at, pred)| at.player != p && self.script_pred_on(at, pred, r))
    }

    /// The card at `by` is a Spell, whose effects leave the monster at `r`
    /// alone (not Non-Spellcasting Area's own).
    fn immune_to(&self, r: CardRef, by: CardRef) -> bool {
        self.unaffected_by(r, by) || self.card_at(by).and_then(|id| self.card(id)).is_some_and(|c| c.kind == crate::card::CardKind::Spell)
            && (self.own_rule(r, rule::SPELL_IMMUNE)
                || self.live_rules(rule::UNAFFECTED_BY_OTHER_SPELLS).into_iter().any(|(at, pred)| at != by && self.script_pred_on(at, pred, r))
                || !self.rules(rule::OPPONENT_SPELL_IMMUNE).is_empty() && self.live_rules(rule::OPPONENT_SPELL_IMMUNE).iter().any(|&(at, pred)| at.player != by.player && self.script_pred_on(at, pred, r)))
    }

    /// The original ATK of the monster at `r`, face-up or not.
    pub(super) fn original_atk_of(&self, r: CardRef) -> i32 {
        self.original_stats(r).or(self.given_stats(r)).map_or_else(|| self.base_atk(r), |s| s[0]).max(0)
    }

    /// What Great Maju Garzett at `r` gains: twice the original ATK of the
    /// monster Tributed for it.
    fn tributed_atk(&self, r: CardRef) -> i32 {
        if self.lasting.tributed_atk.is_empty() || !self.own_rule(r, rule::TRIBUTED_ATK_DOUBLED) {
            return 0;
        }
        let is = self.tracked(r);
        self.lasting.tributed_atk.iter().find(|(t, _)| Some(*t) == is).and_then(|(_, a)| a.first()).map_or(0, |a| a * 2)
    }

    /// The monster at `r` can't be attacked now (The Legendary Fisherman).
    pub fn not_attackable(&self, r: CardRef) -> bool {
        self.own_rule(r, rule::NOT_ATTACKED)
    }

    /// The monster at `r` isn't destroyed by battle now (Rocket Warrior in
    /// its controller's Battle Phase).
    /// A Spell/Trap's rule names its monster (Heart of Clear Water's
    /// equipped monster, Ninjitsu Art of Decoy's linked one).
    pub(super) fn battle_proof(&self, r: CardRef) -> bool {
        self.has_gift(r, crate::state::GIFT_BATTLE_PROOF)
            || self.own_rule(r, rule::BATTLE_PROOF)
            || self.turn_rule(rule::BATTLE_PROOF, r)
            || self.live_rules(rule::BATTLE_PROOF).into_iter().any(|(at, pred)| at.loc != Location::Monster && self.script_pred_on(at, pred, r))
    }

    /// The sigil that keeps the monster at `r` from being destroyed by its
    /// battle with `other`, if no card does. `limited`: it is one with a
    /// `limit:`.
    pub(super) fn battle_saver(&self, r: CardRef, other: Option<CardRef>, limited: bool) -> Option<CardRef> {
        if limited {
            return self.sigil_rule_at(rule::BATTLE_PROOF, r).map(|s| s.0);
        }
        let gift = self.has_gift(r, crate::state::GIFT_BATTLE_PROOF).then(|| self.noted_sigil(r, crate::state::BATTLE_PROOF_NOTE)).flatten();
        let by_card = self.own_rule(r, rule::BATTLE_PROOF)
            || self.turn_rule(rule::BATTLE_PROOF, r)
            || self.battle_proof_turn.contains(&(r.player, self.turn))
            || other.is_some_and(|o| self.live_rules(rule::BATTLE_PROOF_AGAINST).iter().any(|&(at, pred)| at == r && self.script_pred_on(at, pred, o)));
        let rules = self.live_rules(rule::BATTLE_PROOF);
        let holds = rules.into_iter().filter(|&(at, pred)| at.loc != Location::Monster && self.script_pred_on(at, pred, r));
        Self::only_sigil(gift.into_iter().chain(holds.map(|x| x.0))).filter(|_| !by_card)
    }

    /// The first of `rules`' sources, if all of them are sigils: what a card
    /// does too isn't a sigil's doing.
    pub(super) fn only_sigil(rules: impl Iterator<Item = CardRef>) -> Option<CardRef> {
        let mut first = None;
        for at in rules {
            if at.loc != Location::Sigil {
                return None;
            }
            first = first.or(Some(at));
        }
        first
    }

    /// An effect gave the monster at `r` that while it stays face-up.
    fn has_gift(&self, r: CardRef, gift: u8) -> bool {
        self.field_card(r).is_some_and(|m| m.position.is_face_up() && m.gifts & gift != 0)
    }

    /// Lord of D.: the card at `r`, on the field, can't be targeted by card
    /// effects now.
    pub(super) fn untargetable(&self, r: CardRef) -> bool {
        is_field(r.loc)
            && self.field_card(r).is_some()
            && self.rule_holds(rule::UNTARGETABLE, r)
    }

    /// [`Self::untargetable`], or `by` is the opponent of a card that
    /// keeps it from them (Horus' Servant).
    pub(super) fn untargetable_by(&self, r: CardRef, by: PlayerId) -> bool {
        self.untargetable(r)
            || is_field(r.loc)
                && self.field_card(r).is_some()
                && self.live_rules(rule::OPPONENT_UNTARGETABLE).into_iter().any(|(at, pred)| at.player != by && self.script_pred_on(at, pred, r))
    }

    /// Spirit Barrier: `p` takes no battle damage now.
    pub(super) fn barrier_spares(&self, p: PlayerId) -> bool {
        self.live_rules(rule::NO_BATTLE_DAMAGE_WHILE).into_iter().any(|(at, pred)| at.player == p && self.script_pred_on(at, pred, at))
    }

    /// Battles involving the monster at `r` deal its controller no damage
    /// now (Rocket Warrior in its controller's Battle Phase).
    pub(super) fn no_damage_from_battle(&self, r: CardRef) -> bool {
        self.own_rule(r, rule::NO_DAMAGE_FROM_BATTLE)
    }

    /// A face-up monster's own rule (`unaffected_by_spells(...)`) whose
    /// condition holds.
    pub(super) fn own_rule(&self, r: CardRef, kind: u16) -> bool {
        let Some(m) = self.field_card(r).filter(|m| r.loc == Location::Monster && m.position.is_face_up()) else { return false };
        let Some(card) = self.card(m.card) else { return false };
        card.continuous().any(|c| matches!(*c, Continuous::Rule { kind: k, pred } if k == kind && !self.negated_at(r) && self.script_pred_on(r, pred, r)))
    }

    /// The Attributes of the card at `r` (one, for a monster).
    pub fn attributes_of(&self, r: CardRef) -> Vec<String> {
        let made = self.made_at(r, crate::script::op::everywhere::ATTRIBUTE);
        // Scroll of Bewitchment on it, DNA Transplant: the one that came
        // last (rule `dna-transplant`).
        if r.loc == Location::Monster && self.field_card(r).is_some_and(|m| m.position.is_face_up()) {
            let equip = |eq: CardRef| {
                let f = self.field_card(eq).filter(|f| f.position.is_face_up())?;
                let d = f.declared.filter(|&d| (d as usize) < crate::effects::ATTRIBUTES.len())?;
                let gives = !self.negated_at(eq) && self.card(f.card)?.continuous().any(|c| *c == Continuous::AttributeDeclared);
                gives.then_some((f.declared_at, d as usize))
            };
            // Homunculus the Alchemic Being: its own declaration, kept while it
            // is face-up.
            let own = equip(r);
            let given = self.equips_of(r).into_iter().filter_map(|(_, eq)| equip(eq)).chain(own).chain(self.declared_attribute(r));
            let given = given.max_by_key(|&(at, _)| at).filter(|_| !self.unaffected(r)).map(|(at, d)| (at, vec![crate::effects::ATTRIBUTES[d].to_string()]));
            let own = self.given(r, |t| t.attributes).map(|(at, m)| (at, names_in(&crate::effects::ALL_ATTRIBUTES, m.into())));
            if let Some((_, all)) = given.into_iter().chain(own).max_by_key(|&(at, _)| at) {
                return all;
            }
            if let Some(t) = self.trap_monster_at(r) {
                return with_own(made.filter(|_| !self.is_token_at(r)), crate::effects::ALL_ATTRIBUTES[t.attribute as usize]);
            }
            // Perfect Adaptation.
            if made.is_none() && self.every_type(r) {
                return crate::effects::ALL_ATTRIBUTES.iter().map(|x| x.to_string()).collect();
            }
        }
        made.unwrap_or_else(|| self.card_at(r).and_then(|id| self.card(id)).and_then(|c| c.attribute.clone()).into_iter().collect())
    }

    /// The Attribute a face-up `all_attributes_become(declared())` card
    /// declared (DNA Transplant), looked at directly, as
    /// [`Self::declared_race`].
    fn declared_attribute(&self, r: CardRef) -> Option<(u32, usize)> {
        self.last_declared(r, Continuous::AllAttributesDeclared, crate::effects::ATTRIBUTES.len())
    }

    /// Whether the effects of the face-up card at `r` are negated: for this
    /// turn (Mystic Probe), or by a face-up card's `negate(<filter>)`
    /// (Jinzo's Traps) that isn't negated itself.
    pub fn negated_at(&self, r: CardRef) -> bool {
        // A Gemini monster that is a Normal Monster has no effects.
        self.battle_negated_at(r) || self.negated_by(r, &self.negators(), 2) || r.loc == Location::Monster && self.gemini_normal(r)
    }

    /// Every face-up card's `negate(<filter>)` and `negate_effects(<filter>)`
    /// rule.
    fn negators(&self) -> Vec<(CardRef, u16)> {
        let mut all = self.rules(rule::NEGATE);
        all.extend(self.rules(rule::NEGATE_EFFECTS));
        all
    }

    /// [`Self::negated_at`], but not by a `negate_effects(<filter>)` rule
    /// (Skill Drain): the card's effects can't even be activated, and its
    /// upkeep isn't paid (rule `skill-drain`).
    pub fn activation_negated_at(&self, r: CardRef) -> bool {
        if self.rules(rule::NEGATE_EFFECTS).is_empty() {
            return self.negated_at(r);
        }
        let hard = self.rules(rule::NEGATE);
        let all = self.negators();
        let Some(f) = self.field_card(r).filter(|f| f.position.is_face_up()) else { return self.battle_negated_at(r) };
        if self.battle_negated_at(r) || f.negated_turn == Some(self.turn) || f.hat {
            return true;
        }
        // A hard negator that isn't itself negated by anything.
        hard.iter().any(|&(at, pred)| at != r && self.script_pred_on(at, pred, r) && !self.negated_by(at, &all, 1))
    }

    /// The card at `r` was destroyed by battle with Dark Ruler Ha Des's
    /// Fiend: its effects are negated, on the field and in the GY, till it
    /// leaves the GY (rule `negated-in-the-graveyard`).
    pub(super) fn battle_negated_at(&self, r: CardRef) -> bool {
        // The End of Anubis: nothing activates in a GY.
        if r.loc == Location::Grave && !self.live_rules(rule::NEGATE_GRAVE).is_empty() {
            return true;
        }
        !self.battle_negated.is_empty() && self.tracked(r).is_some_and(|t| self.battle_negated.contains(&t))
    }

    /// [`Self::negated_at`] with the face-up cards' `negate` rules found
    /// already, looking `depth` cards deep at whether the negating card is
    /// negated (a Trap negating Spells and a Spell negating Traps don't
    /// loop).
    fn negated_by(&self, r: CardRef, negators: &[(CardRef, u16)], depth: u8) -> bool {
        let Some(f) = self.field_card(r).filter(|f| f.position.is_face_up()) else { return false };
        // Blue-Eyes Radiance: no card's effect touches it.
        if self.unaffected(r) {
            return false;
        }
        // A Spell/Trap as a monster (Magical Hats): no effects.
        if f.hat {
            return true;
        }
        // Judgment of the Pharaoh.
        if matches!(r.loc, Location::SpellTrap | Location::FieldZone) && self.lasting.negated_spell_traps.contains(&(r.player, self.turn)) {
            return true;
        }
        // Triangle Ecstasy Spark: their Traps.
        if matches!(r.loc, Location::SpellTrap | Location::FieldZone) && !self.lasting.negated_traps.is_empty() && self.lasting.negated_traps.contains(&(r.player, self.turn)) && self.card_at(r).and_then(|id| self.card(id)).is_some_and(|c| c.kind == crate::card::CardKind::Trap) {
            return true;
        }
        if r.loc == Location::Monster && self.lasting.negated_monsters.contains(&(r.player, self.turn)) {
            return true;
        }
        // Gorgon's Eye.
        if r.loc == Location::Monster && f.position == Position::FaceUpDefense && self.lasting.defense_negated == Some(self.turn) {
            return true;
        }
        let negated = f.negated_turn == Some(self.turn)
            || depth > 0 && negators.iter().any(|&(at, pred)| at != r && self.script_pred_on(at, pred, r) && !self.unaffected_by(r, at) && !self.negated_by(at, negators, depth - 1) && !self.spares(at, r))
            || depth > 0 && self.negated_by_its_host(r, f, negators, depth - 1);
        // Amplifier.
        negated && !self.card(f.card).is_some_and(|c| c.continuous().any(|c| matches!(c, Continuous::Rule { kind: rule::NEVER_NEGATED, .. })))
    }

    /// Amplifier: the Jinzo at `at` leaves its own controller's Trap at `r`
    /// alone.
    fn spares(&self, at: CardRef, r: CardRef) -> bool {
        at.player == r.player
            && at.loc == Location::Monster
            && self.card_at(r).and_then(|id| self.card(id)).is_some_and(|c| c.kind == CardKind::Trap)
            && self.rules(rule::SPARES_CONTROLLERS_TRAPS).into_iter().any(|(by, pred)| self.script_pred_on(by, pred, at))
    }

    /// Gora Turtle of Illusion: the opponent's Spell or Trap at `r` (its
    /// field card `f`) on the monster negates nothing but itself: its
    /// effects are negated while the monster's aren't.
    fn negated_by_its_host(&self, r: CardRef, f: &FieldCard, negators: &[(CardRef, u16)], depth: u8) -> bool {
        r.loc == Location::SpellTrap
            && f.union == 0
            && f.equipped_to.and_then(|t| self.find(t)).is_some_and(|m| {
                m.loc == Location::Monster
                    && m.player != r.player
                    && self.guards_from_targeting(m)
                    && self.field_card(m).is_some_and(|x| x.position.is_face_up())
                    && !self.battle_negated_at(m)
                    && !self.negated_by(m, negators, depth)
            })
    }

    /// The opponent of a sigil's player, `by`, can't target the card at `r`
    /// with a Spell or Trap (Invincible).
    pub(super) fn spell_trap_untargetable(&self, r: CardRef, by: PlayerId, card: CardId) -> bool {
        self.card(card).is_some_and(|c| matches!(c.kind, crate::card::CardKind::Spell | crate::card::CardKind::Trap)) && r.loc == Location::Monster && self.opponents_sigil_rule(rule::OPPONENT_SPELL_TRAP_UNTARGETABLE, r, by)
    }

    /// A rule of `kind` of a face-up card holds for the card at `r`, which
    /// that card's effects affect.
    pub(super) fn rule_holds(&self, kind: u16, r: CardRef) -> bool {
        self.live_rules(kind).into_iter().any(|(at, pred)| !self.unaffected_by(r, at) && self.script_pred_on(at, pred, r))
    }

    /// [`Self::rules`] of the cards whose effects aren't negated.
    pub(super) fn live_rules(&self, kind: u16) -> Vec<(CardRef, u16)> {
        self.rules(kind).into_iter().filter(|&(at, _)| !self.negated_at(at)).collect()
    }

    /// The Spell/Trap at `r` was activated and its activation hasn't
    /// resolved: it does nothing yet (rule `continuous-from-resolution`).
    pub(super) fn unresolved(&self, r: CardRef) -> bool {
        !self.chain.is_empty() && self.field_card(r).is_some_and(|f| self.unresolved_card(f))
    }

    /// [`Self::unresolved`] of a card on the field.
    pub(super) fn unresolved_card(&self, f: &FieldCard) -> bool {
        self.chain.iter().any(|l| l.card_activation && l.is == Some(f.tracked()))
    }

    /// The lasting effects of `p`'s sigils, then curses: no card negates
    /// them (rule `only-sigils-negate-sigils`; Relic Seal's are not in the
    /// Duel at all). Not the rules with a `limit:`, which are looked for
    /// where they are used (`sigil_rule`, `use_sigil_rule`).
    pub(super) fn sigil_effects(&self, p: PlayerId) -> impl Iterator<Item = (CardRef, &Continuous)> {
        let of = move |(i, s): (usize, &Card)| self.card(s.id).into_iter().flat_map(|c| c.effects.iter().filter(|e| !e.limited())).flat_map(|e| &e.continuous).map(move |c| (CardRef::sigil(p, i), c));
        self.players[p].sigils.iter().enumerate().flat_map(of)
    }

    /// The face-up cards (and sigils) with a rule of `kind`
    /// (`op::rule::*`): where each is, the predicate's address.
    pub(super) fn rules(&self, kind: u16) -> Vec<(CardRef, u16)> {
        let mut out = Vec::new();
        for p in 0..2 {
            let refs = (0..MONSTER_ZONES)
                .map(|z| CardRef::monster(p, z))
                .chain((0..SPELL_TRAP_ZONES).map(|z| CardRef::spell_trap(p, z)))
                .chain(self.players[p].field_zone.iter().map(|_| CardRef::field_zone(p)));
            for r in refs {
                let Some(card) = self.field_card(r).filter(|f| f.position.is_face_up() && !self.unresolved_card(f) && f.trap_monster.is_none_or(|t| t.effect)).and_then(|f| self.card(f.card)) else { continue };
                for c in card.continuous() {
                    if let Continuous::Rule { kind: k, pred } = *c
                        && k == kind
                    {
                        out.push((r, pred));
                    }
                }
            }
            for (r, c) in self.sigil_effects(p) {
                if let Continuous::Rule { kind: k, pred } = *c
                    && k == kind
                {
                    out.push((r, pred));
                }
            }
        }
        out
    }

    /// The card at `r` (and its effects) can't be activated: a face-up
    /// card's `cannot_activate(<filter>)` holds for it (Jinzo's Traps).
    pub(super) fn activation_banned(&self, r: CardRef) -> bool {
        self.live_rules(rule::NO_ACTIVATION).into_iter().any(|(at, pred)| self.script_pred_on(at, pred, r) && !self.spares(at, r))
    }

    /// Its controller can't change the position of the monster at `r` now:
    /// kept (Goblin Attack Force), or a face-up card's
    /// `cannot_change_position(<filter>)` (Thousand-Eyes Restrict).
    pub(super) fn position_kept(&self, r: CardRef) -> bool {
        self.field_card(r).is_some_and(|m| m.kept_until.is_some_and(|t| self.turn <= t))
            || self.position_locks.iter().any(|&(p, turn)| p == r.player && self.turn == turn)
            || self.rule_holds(rule::NO_POSITION_CHANGE, r)
            || self.pinned(r)
            || self.desert_pinned(r)
    }

    /// The card a monster equipped to the monster at `r` as a card, if it
    /// has `battle_substitute` (Relinquished: destroyed by battle instead).
    pub(super) fn battle_substitute(&self, r: CardRef) -> Option<CardRef> {
        self.monster_equip(r, |c| matches!(c, Continuous::BattleSubstitute))
    }

    /// The first Monster Card equipped to the monster at `r`, if the
    /// monster's own lasting effects include one `want` holds for.
    pub(super) fn monster_equip(&self, r: CardRef, want: impl Fn(&Continuous) -> bool) -> Option<CardRef> {
        self.own_lasting(r, |c| want(c).then_some(()))?;
        self.equips_of(r).into_iter().find(|&(id, _)| self.card(id).is_some_and(|c| c.is_monster())).map(|(_, at)| at)
    }

    /// A face-up card says so (`cannot_set()`: Light of Intervention).
    pub(super) fn no_sets(&self) -> bool {
        self.continuous().iter().any(|(_, _, c)| *c == Continuous::NoSets)
    }

    /// A face-up card says so (`set_spells_first()`: Anti-Spell Fragrance).
    pub(super) fn spells_set_first(&self) -> bool {
        self.continuous().iter().any(|(_, _, c)| *c == Continuous::SpellsSetFirst)
    }

    /// A face-up card says so (`banish_instead()`: Banisher of the Light):
    /// its controller.
    pub(super) fn banisher(&self) -> Option<PlayerId> {
        self.continuous().into_iter().find_map(|(p, _, c)| (c == Continuous::BanishInstead).then_some(p))
    }

    /// The lasting effects of every face-up card on the field whose
    /// effects aren't negated, and of the sigils: (its controller, where it
    /// is, the effect).
    pub(super) fn continuous(&self) -> Vec<(PlayerId, CardRef, Continuous)> {
        let _s = crate::prof::span("duel.continuous");
        let negators = self.negators();
        let mut out = Vec::new();
        for p in 0..2 {
            let pl = &self.players[p];
            let refs = (0..MONSTER_ZONES)
                .map(|z| CardRef::monster(p, z))
                .chain((0..SPELL_TRAP_ZONES).map(|z| CardRef::spell_trap(p, z)))
                .chain(pl.field_zone.iter().map(|_| CardRef::field_zone(p)));
            for r in refs {
                let Some(f) = self.field_card(r).filter(|f| f.position.is_face_up() && !self.unresolved_card(f)) else { continue };
                let Some(card) = self.card(f.card) else { continue };
                if self.negated_by(r, &negators, 2) || self.battle_negated_at(r) || r.loc == Location::Monster && self.gemini_normal(r) || self.trap_monster_at(r).is_some_and(|t| !t.effect) {
                    continue;
                }
                for e in &card.effects {
                    out.extend(e.continuous.iter().map(|c| (p, r, c.clone())));
                }
            }
            out.extend(self.sigil_effects(p).map(|(r, c)| (p, r, c.clone())));
        }
        out
    }

    /// What the first lasting effect of the face-up monster at `r` that
    /// `want` answers for says, while it isn't negated.
    fn own_lasting<T>(&self, r: CardRef, want: impl FnMut(&Continuous) -> Option<T>) -> Option<T> {
        let m = self.field_card(r).filter(|m| r.loc == Location::Monster && m.position.is_face_up())?;
        if self.negated_at(r) {
            return None;
        }
        self.card(m.card)?.continuous().find_map(want)
    }

    /// The name a face-up card on the field has by its own effect
    /// (`name_becomes(umi)`: Forgotten Temple of the Deep), unless negated.
    pub(super) fn name_on_field(&self, r: CardRef) -> Option<CardId> {
        // Tiki Peace's: named so face-down too, whatever negates it.
        if let Some(t) = self.trap_monster_at(r).filter(|t| t.name != 0) {
            return Some(t.name);
        }
        let f = self.field_card(r).filter(|f| matches!(r.loc, Location::Monster | Location::SpellTrap | Location::FieldZone) && f.position.is_face_up())?;
        if self.negated_at(r) {
            return None;
        }
        let card = self.card(f.card)?.continuous().find_map(|c| match c {
            Continuous::NameBecomes { card } => Some(*card as CardId),
            _ => None,
        })?;
        Some(self.db.alt_art(card))
    }

    /// The face-up Toon at `r`: the card it needs (Toon World).
    pub(super) fn toon_world_of(&self, r: CardRef) -> Option<CardId> {
        self.own_lasting(r, |c| match c {
            Continuous::Toon { world } => Some(*world),
            _ => None,
        })
    }

    /// The face-up monster at `r` is destroyed when that card is
    /// (`destroyed_with(toon_world)`: Toon Gemini Elf).
    pub(super) fn goes_with(&self, r: CardRef) -> Option<CardId> {
        self.own_lasting(r, |c| match c {
            Continuous::DestroyedWith { card } => Some(*card),
            _ => None,
        })
    }

    /// The card the field is treated as (Maiden of the Aqua's "Umi"), while
    /// no Field Spell is face-up on either side.
    pub(super) fn field_treated_as(&self) -> Option<CardId> {
        if self.players.iter().any(|p| p.field_zone.as_ref().is_some_and(|f| f.position.is_face_up())) {
            return None;
        }
        (0..2).flat_map(|p| (0..MONSTER_ZONES).map(move |z| CardRef::monster(p, z))).find_map(|r| {
            self.own_lasting(r, |c| match c {
                Continuous::FieldTreatedAs { card } => Some(*card),
                _ => None,
            })
        })
    }

    /// What the monster at `r` may do this turn: pierce, or attack directly
    /// (Exarion Universe, Secret Pass to the Treasures).
    fn turn_grant(&self, r: CardRef, direct: bool) -> bool {
        !self.turn_grants.is_empty()
            && self.tracked(r).is_some_and(|t| {
                self.turn_grants.iter().any(|g| g.is == t && g.turn == self.turn && g.direct.is_some() == direct && g.direct.is_none_or(|most| most == 0 || self.atk(r) <= most))
            })
    }

    /// A Toon monster at `r`, face-up if on the field (what a Toon must
    /// attack): Name Changer's too.
    pub(super) fn is_toon(&self, r: CardRef) -> bool {
        let card = self.card_at(r).and_then(|id| self.card(id));
        // Off the field (in a hand, Deck or GY: Toon Mask) it is a Toon
        // monster by its own Type.
        (if is_field(r.loc) { self.field_card(r).is_some_and(|m| m.position.is_face_up()) } else { card.is_some_and(|c| c.kind == CardKind::Monster) })
            && (card.is_some_and(|c| c.subtypes.contains(&crate::card::Subtype::Toon))
                || self.made_at(r, crate::script::op::everywhere::ARCHETYPE).is_some_and(|all| all.iter().any(|a| a == "Toon"))
                || is_field(r.loc) && self.rule_holds(rule::TREATED_AS_TOON, r))
    }

    /// Whether the monster at `r` is in a position to attack: Attack
    /// Position, or face-up Defense Position with `attack_in_defense`
    /// (Total Defense Shogun).
    pub fn in_attacking_position(&self, r: CardRef) -> bool {
        self.field_card(r).is_some_and(|m| {
            m.position.is_attack()
                || m.position == Position::FaceUpDefense
                    && (self.attacks_with_def(r) || self.continuous().into_iter().any(|(_, at, c)| at == r && c == Continuous::AttackInDefense))
        })
    }

    pub fn attacks_directly(&self, r: CardRef) -> bool {
        self.attacks_directly_unlimited(r) || self.limited_direct_attack(r)
    }

    pub(super) fn attacks_directly_unlimited(&self, r: CardRef) -> bool {
        self.turn_grant(r, true)
            || self.continuous().into_iter().any(|(_, at, c)| at == r && c == Continuous::DirectAttack)
            || self.own_rule(r, rule::DIRECT_ATTACK_IF)
            || self.rule_on(rule::CAN_ATTACK_DIRECTLY, r)
    }

    /// The monster at `r` can attack directly by a sigil's rule with a
    /// `limit:` (Dojo): one with a use left, or the one this attack used, for
    /// its replay.
    fn limited_direct_attack(&self, r: CardRef) -> bool {
        self.sigil_rule(rule::CAN_ATTACK_DIRECTLY, r)
            || self.attack.is_some_and(|(at, _, card)| at == r && self.is(r, card) && self.lasting.direct_by_limit == Some(card))
    }

    /// The monster at `r` can't attack: an equip card says so (Paralyzing
    /// Potion's `cannot_attack(equipped)`).
    pub fn attack_barred_by_equip(&self, r: CardRef) -> bool {
        self.continuous()
            .into_iter()
            .any(|(_, at, c)| c == Continuous::EquippedCannotAttack && self.is_equipped_to(at, r))
    }

    /// The monster at `r` can't attack: a `cannot_attack(<filter>)` holds
    /// for it (Gravity Bind, Insect Barrier, Messenger of Peace).
    pub(super) fn attack_banned(&self, r: CardRef) -> bool {
        // Blue-Eyes White Dragon after Paladin of White Dragon.
        if self.turn_rule(rule::CANNOT_ATTACK, r) || self.pinned(r) {
            return true;
        }
        // Toon Kingdom: its own effect doesn't count the turn it is Summoned.
        let at_once = self.attacks_when_summoned(r);
        let own = |at, pred| {
            let was = self.summon_turn_unseen.replace(at_once && at == r);
            let yes = self.script_pred_on(at, pred, r);
            self.summon_turn_unseen.set(was);
            yes
        };
        self.continuous().into_iter().any(|(p, at, c)| match c {
            Continuous::CannotAttackIf { who, pred } => !self.unaffected_by(r, at) && players_for(who, p).contains(&r.player) && own(at, pred),
            _ => false,
        })
    }

    /// The monster at `r`'s attacks pierce: its own `piercing(this)` (Mad
    /// Sword Beast) or its equip card's (Fairy Meteor Crush).
    pub(super) fn pierces(&self, r: CardRef) -> bool {
        // Meteorain.
        if self.turn_rule(rule::PIERCING_IF, r) || self.has_gift(r, crate::state::GIFT_PIERCING) {
            return true;
        }
        self.turn_grant(r, false) || self.continuous().into_iter().any(|(_, at, c)| match c {
            Continuous::Piercing => at == r,
            Continuous::EquippedPiercing => self.is_equipped_to(at, r),
            // Dragon's Rage.
            Continuous::Rule { kind: rule::PIERCING_IF, pred } => !self.unaffected_by(r, at) && self.script_pred_on(at, pred, r),
            _ => false,
        })
    }

    /// The LP the monster at `r` costs to declare an attack (Dark Elf's
    /// `attack_cost(this, 1000)`).
    pub fn attack_cost(&self, r: CardRef) -> i32 {
        self.continuous()
            .into_iter()
            .filter_map(|(_, at, c)| match c {
                Continuous::AttackCost { lp } if at == r => Some(lp),
                Continuous::AttackCostAll { who, lp } if players_for(who, at.player).contains(&r.player) => Some(lp),
                _ => None,
            })
            .sum()
    }

    /// The monsters the monster at `r` could Tribute to declare an attack,
    /// if it must Tribute one (Panther Warrior): its controller's others,
    /// or, while there are any, the opponent's they must Tribute as their
    /// own (Soul Exchange). None under Mask of Restrict.
    pub fn attack_tributes(&self, r: CardRef) -> Option<Vec<CardRef>> {
        self.continuous().into_iter().any(|(_, at, c)| c == Continuous::AttackTribute && at == r).then(|| {
            if self.no_tributes() {
                return Vec::new();
            }
            let extras = self.tributable_extras(r.player);
            if !extras.is_empty() {
                return extras;
            }
            (0..MONSTER_ZONES).map(|z| CardRef::monster(r.player, z)).filter(|&m| m != r && self.field_card(m).is_some()).collect()
        })
    }

    /// The cards from the top of their Deck the attack of the monster at
    /// `r` sends to the GY (Gravekeeper's Servant).
    pub fn attack_mill(&self, r: CardRef) -> i32 {
        self.continuous()
            .into_iter()
            .filter_map(|(_, at, c)| match c {
                Continuous::AttackMill { who, n } if players_for(who, at.player).contains(&r.player) => Some(n),
                _ => None,
            })
            .sum()
    }

    /// A live `<rule>(<filter>)` of `kind` holds for the card at `r`.
    /// The original ATK of the monster at `r` now: as printed, or as an
    /// effect made it (Twin-Headed Behemoth, Amazoness Spellcaster).
    pub(super) fn original_atk_now(&self, r: CardRef) -> i32 {
        let base = self.given_stats(r).map_or(self.base_atk(r), |b| b[0]);
        match self.tracked(r).and_then(|t| self.lasting.turn_base_atk.iter().rev().find(|&&(u, turn, _)| u == t && turn == self.turn)) {
            Some(&(_, _, n)) => n,
            None => base,
        }
    }

    /// The original DEF of the monster at `r` now, as printed or as an effect
    /// made it.
    pub(super) fn original_def_now(&self, r: CardRef) -> i32 {
        let base = self.given_stats(r).map_or(self.base_def(r), |b| b[1]);
        match self.tracked(r).and_then(|t| self.lasting.turn_base_def.iter().rev().find(|&&(u, turn, _)| u == t && turn == self.turn)) {
            Some(&(_, _, n)) => n,
            None => base,
        }
    }

    /// The monster at `r` attacks, in its controller's turn and the Damage
    /// Step, a face-up monster with `battlers_original_atk_200` (Cat's Ear
    /// Tribe).
    fn cats_ear_battler(&self, r: CardRef) -> bool {
        if !self.lasting.in_damage_step {
            return false;
        }
        let Some((a, AttackTarget::Monster(z))) = self.attacking() else { return false };
        let d = CardRef::monster(self.defender_side(a.player), z);
        a == r && r.player == self.turn_player && d.player != r.player && self.field_card(d).is_some_and(|f| f.position.is_face_up()) && self.rule_on(rule::BATTLERS_ORIGINAL_ATK_200, d)
    }

    pub(super) fn rule_on(&self, kind: u16, r: CardRef) -> bool {
        self.live_rules(kind).into_iter().any(|(at, pred)| !self.unaffected_by(r, at) && self.script_pred_on(at, pred, r))
    }

    /// Who picks the attack target of the monster at `r`, if not its
    /// controller: the opponent with Patrician of Darkness.
    pub(super) fn attack_target_chooser(&self, r: CardRef) -> Option<PlayerId> {
        self.live_rules(rule::CHOOSE_ATTACK_TARGETS)
            .into_iter()
            .find(|&(at, pred)| at.player != r.player && self.script_pred_on(at, pred, r))
            .map(|(at, _)| at.player)
    }

    /// How many attacks the monster at `r` may declare each Battle Phase
    /// (`attacks(this, 2)`: Hayabusa Knight).
    pub(super) fn attacks_allowed(&self, r: CardRef) -> i32 {
        self.continuous()
            .into_iter()
            .filter_map(|(_, at, c)| match c {
                Continuous::Attacks { n } if at == r => Some(n),
                Continuous::AttacksPerEquip if at == r => Some(1 + self.equips_of(r).len() as i32),
                _ => None,
            })
            .chain(self.equips_of(r).into_iter().filter(|&(_, at)| !self.negated_at(at)).filter_map(|(id, _)| {
                self.card(id).and_then(|c| c.continuous().find_map(|c| match *c {
                    Continuous::EquippedAttacks { n } => Some(n),
                    _ => None,
                }))
            }))
            .max()
            .unwrap_or(1)
            // Gray Wing: twice this turn. Tyrant Dragon: twice while the
            // opponent controls a monster.
            .max(if self.can_attack_twice(r) { 2 } else { 1 })
            // Berserker's Pact: 1 more, however many copies.
            + i32::from(self.sigil_rule(rule::ONE_MORE_ATTACK, r))
    }

    fn can_attack_twice(&self, r: CardRef) -> bool {
        let turn = self.turn;
        if self.tracked(r).is_some_and(|t| self.extra_attacks.contains(&(t, turn))) {
            return true;
        }
        self.rule_holds(rule::SECOND_ATTACK, r)
            || self.players[opponent(r.player)].monsters.iter().any(|m| m.is_some())
                && self.rule_holds(rule::SECOND_ATTACK_IF_MONSTER, r)
    }

    /// `p`'s monsters can't attack (`cannot_attack`).
    pub(super) fn attacks_barred(&self, p: PlayerId) -> bool {
        self.lasting.no_attacks.contains(&(p, self.turn))
            || self.attack_bars(p).into_iter().any(|at| (0..MONSTER_ZONES).map(|z| CardRef::monster(p, z)).all(|r| !self.unaffected_by(r, at)))
    }

    /// The face-up cards that keep all of `p`'s monsters from attacking
    /// (Swords of Revealing Light).
    fn attack_bars(&self, p: PlayerId) -> Vec<CardRef> {
        self.continuous().into_iter().filter(|(owner, _, c)| matches!(*c, Continuous::CannotAttack { who } if players_for(who, *owner).contains(&p))).map(|(_, at, _)| at).collect()
    }

    /// One of them affects the monster at `r`, when it doesn't affect every
    /// one of theirs (Blessing of Mars).
    pub(super) fn barred_with_others(&self, r: CardRef) -> bool {
        self.players.iter().any(|p| !p.sigils.is_empty()) && self.attack_bars(r.player).into_iter().any(|at| !self.unaffected_by(r, at))
    }

    /// The position the monster at `r` is locked in (`lock_position`):
    /// Defense: true.
    pub fn locked(&self, r: CardRef) -> Option<bool> {
        let m = self.field_card(r).filter(|m| r.loc == Location::Monster && m.position.is_face_up())?;
        let attack = m.position.is_attack();
        // Insect Princess.
        if self.rule_holds(rule::KEPT_IN_ATTACK, r) {
            return Some(false);
        }
        let races = self.races_of(r);
        self.continuous().into_iter().find_map(|(_, at, c)| match c {
            // Where it is (Spellbinding Circle).
            _ if self.unaffected_by(r, at) => None,
            Continuous::EquippedLockPosition if self.is_equipped_to(at, r) => Some(!attack),
            Continuous::LockPosition { race, defense } if races.iter().any(|x| x.eq_ignore_ascii_case(&race)) => Some(defense),
            _ => None,
        })
    }

    /// Whether `p` would take battle damage from the current attack, as
    /// things stand.
    pub fn would_take_battle_damage(&self, p: PlayerId) -> bool {
        self.battle_outcome().is_some_and(|o| o.damage[p].is_some())
    }

    /// Run `f` (the old engine cached lookups in this scope; kept for the
    /// AI's look-ahead).
    pub(crate) fn steady<R>(&self, f: impl FnOnce() -> R) -> R {
        f()
    }
}
