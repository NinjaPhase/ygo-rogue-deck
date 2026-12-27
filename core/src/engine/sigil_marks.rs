//! Which sigils and curses change a monster, for its info on the Duel
//! screen. Asked of the rules themselves, not kept beside them: a boost or
//! rule changes it if its filter holds for it, any other lasting effect if
//! the monster is different without that sigil.

use super::*;
use crate::effects::Continuous;
use crate::script::op::{everywhere, rule};

/// The rules sigils have about one monster on the field.
const ON_FIELD: &[u16] = &[
    rule::BATTLE_PROOF,
    rule::EFFECT_DESTROY_PROOF,
    rule::OPPONENT_EFFECT_PROOF,
    rule::UNTARGETABLE,
    rule::OPPONENT_UNTARGETABLE,
    rule::OPPONENT_SPELL_IMMUNE,
    rule::PIERCING_IF,
    rule::SECOND_ATTACK,
    rule::CAN_ATTACK_DIRECTLY,
    rule::NO_DIRECT_ATTACKS,
    rule::NO_POSITION_CHANGE,
    rule::CHANGES_POSITION_AT_ONCE,
    rule::ATTACKED_LOSES_ATK,
    rule::ATTACKS_WHEN_SUMMONED,
    rule::BATTLE_DAMAGE_DOUBLED_WITH,
    rule::MAY_STAY_ON_FIELD,
    rule::SPELL_TRAP_IMMUNE,
    rule::OPPONENT_SPELL_TRAP_IMMUNE,
    rule::OPPONENT_SPELL_TRAP_UNTARGETABLE,
    rule::OPPONENT_SPELL_TRAP_PROOF,
    rule::NO_ATTACK_TARGET,
    rule::CONTROL_LOCKED,
    rule::MUST_ATTACK,
    rule::ATTACKS_WITH_DEF,
    rule::OPPONENT_MONSTER_IMMUNE,
    rule::ONE_MORE_ATTACK,
    rule::NO_STAT_LOSS,
    rule::HALF_STAT_LOSS,
    rule::CANNOT_ATTACK,
    rule::TWO_TRIBUTES,
    rule::ATTACKS_AGAIN,
    rule::ATTACKS_TWICE,
];

/// Those about a monster in the hand.
const IN_HAND: &[u16] = &[rule::LEVEL_FOUR_IN_HAND, rule::ADDITIONAL_NORMAL_SUMMON, rule::NO_TRIBUTES_FOR, rule::ONE_LESS_TRIBUTE, rule::NO_TRIBUTES_NEEDED, rule::SPELL_TRAP_TRIBUTES, rule::GRAVE_TRIBUTES, rule::TRIBUTE_ONE_LESS, rule::COUNTERS_FOR_TRIBUTES];

/// What a monster is: ATK, DEF, Level, Types, Attributes, names, archetypes.
type Is = (i32, i32, u8, Vec<String>, Vec<String>, Vec<CardId>, Option<Vec<String>>);

/// Whether something `alone` has and `bare` hasn't is as it is `now`.
fn same_change(bare: &Is, alone: &Is, now: &Is) -> bool {
    fn at<T: PartialEq>(bare: &T, alone: &T, now: &T) -> bool {
        alone != bare && alone == now
    }
    at(&bare.0, &alone.0, &now.0)
        || at(&bare.1, &alone.1, &now.1)
        || at(&bare.2, &alone.2, &now.2)
        || at(&bare.3, &alone.3, &now.3)
        || at(&bare.4, &alone.4, &now.4)
        || at(&bare.5, &alone.5, &now.5)
        || at(&bare.6, &alone.6, &now.6)
}

/// What sigils do to a monster's ATK and DEF ([`Duel::sigil_stats`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SigilStats {
    /// What they would be with no sigils.
    pub without: [i32; 2],
    /// What each makes of them.
    pub by: Vec<(CardId, [i32; 2])>,
}

impl Duel {
    /// The effect of the sigil or curse `by` gave the monster at `r`
    /// something, till `until` (as `FieldCard::boosts`).
    pub(super) fn note_by_sigil(&mut self, by: CardId, r: CardRef, until: u32) {
        if by < crate::SIGIL_ID_BASE || r.loc != Location::Monster {
            return;
        }
        if let Some(m) = self.field_card_mut(r).filter(|m| m.position.is_face_up() && !m.by_sigils.contains(&(by, until))) {
            m.by_sigils.push((by, until));
        }
    }

    /// The sigil that gave the monster at `r` something till `until`.
    pub(super) fn noted_sigil(&self, r: CardRef, until: u32) -> Option<CardRef> {
        let &(by, _) = self.field_card(r)?.by_sigils.iter().find(|n| n.1 == until)?;
        (0..2).flat_map(|p| (0..self.players[p].sigils.len()).map(move |i| CardRef::sigil(p, i))).find(|&at| self.holds(at, by))
    }

    /// The sigils and curses, of both players, that change the face-up
    /// monster at `r` now: what it is (ATK, DEF, Level, Type, Attribute,
    /// name), what it can do and what can be done to it. Each one's card,
    /// `r`'s controller's first.
    pub fn sigils_on(&mut self, r: CardRef) -> Vec<CardId> {
        if r.loc != Location::Monster || self.no_sigils() {
            return Vec::new();
        }
        let turn = self.turn;
        let Some(m) = self.field_card(r).filter(|m| m.position.is_face_up()) else { return Vec::new() };
        let noted: Vec<CardId> = m.by_sigils.iter().filter(|&&(_, t)| turn <= t).map(|&(c, _)| c).collect();
        let mut out = self.sigils_with_rules(r, ON_FIELD);
        out.extend(noted);
        out.extend(self.sigils_boosting(r));
        out.extend(self.sigils_making(r));
        self.in_zone_order(r.player, out)
    }

    /// [`Self::sigils_on`] of the monster card `id` as `p`'s face-up
    /// Attack Position monster, played from `from` (its place in the hand).
    pub fn sigils_on_preview(&mut self, p: PlayerId, id: CardId, from: Option<CardRef>) -> Vec<CardId> {
        if self.no_sigils() || !self.card(id).is_some_and(|c| c.is_monster()) {
            return Vec::new();
        }
        let mut out = match from.filter(|r| r.loc == Location::Hand) {
            Some(r) => self.sigils_with_rules(r, IN_HAND),
            None => Vec::new(),
        };
        if let Some(zone) = self.players[p].monsters.iter().position(Option::is_none) {
            self.players[p].monsters[zone] = Some(FieldCard::new(id, Position::FaceUpAttack, self.turn));
            out.extend(self.sigils_on(CardRef::monster(p, zone)));
            self.players[p].monsters[zone] = None;
        }
        self.in_zone_order(p, out)
    }

    /// `found` once each, as the sigil zones have them, `p`'s first.
    fn in_zone_order(&self, p: PlayerId, found: Vec<CardId>) -> Vec<CardId> {
        [p, opponent(p)].into_iter().flat_map(|q| self.players[q].sigils.iter().map(|c| c.id)).filter(|c| found.contains(c)).collect()
    }

    /// The sigils with a rule of one of `kinds` that holds for the card at
    /// `r`, less those used up.
    fn sigils_with_rules(&self, r: CardRef, kinds: &[u16]) -> Vec<CardId> {
        let mut out = Vec::new();
        for p in 0..2 {
            for (i, id) in self.players[p].sigils.iter().map(|c| c.id).enumerate() {
                let at = CardRef::sigil(p, i);
                let effects = self.card(id).into_iter().flat_map(|c| c.effects.iter().enumerate());
                let holds = |c: &Continuous| match *c {
                    Continuous::Rule { kind, pred } => kinds.contains(&kind) && self.script_pred_on(at, pred, r),
                    // `cannot_attack(<filter>)`.
                    Continuous::CannotAttackIf { who, pred } => kinds.contains(&rule::CANNOT_ATTACK) && players_for(who, p).contains(&r.player) && self.script_pred_on(at, pred, r),
                    _ => false,
                };
                if effects.into_iter().any(|(k, e)| e.continuous.iter().any(holds) && !(e.limited() && self.sigil_used(at, k))) {
                    out.push(id);
                }
            }
        }
        out
    }

    /// The sigils whose boosts count for the monster at `r` now.
    fn sigils_boosting(&self, r: CardRef) -> Vec<CardId> {
        let (races, attributes) = (self.races_of(r), self.attributes_of(r));
        let any = |xs: &[String], ys: &[String]| xs.iter().any(|x| ys.iter().any(|y| y.eq_ignore_ascii_case(x)));
        let holds = |p: PlayerId, at: CardRef, c: &Continuous| match c {
            Continuous::Boost { races: xs, atk, def } => (*atk, *def) != (0, 0) && any(xs, &races),
            Continuous::BoostAttribute { attributes: xs, atk, def } => (*atk, *def) != (0, 0) && any(xs, &attributes),
            Continuous::BoostIf { atk, def, pred } => (*atk, *def) != (0, 0) && self.script_pred_on(at, *pred, r),
            Continuous::BoostIfPer { atk, def, pred, per } => (*atk, *def) != (0, 0) && self.script_pred_on(at, *pred, r) && self.script_count_for(p, at, *per, r) != 0,
            _ => false,
        };
        (0..2).flat_map(|p| self.sigil_effects(p).filter(move |&(at, c)| holds(p, at, c)).filter_map(|(at, _)| self.card_at(at))).collect()
    }

    /// The sigils that count in the ATK and DEF of the face-up monster at
    /// `r` now, with what each makes of them, and what they would be with
    /// no sigils. `None`: none does.
    pub fn sigil_stats(&mut self, r: CardRef) -> Option<SigilStats> {
        if r.loc != Location::Monster || self.no_sigils() || !self.field_card(r).is_some_and(|m| m.position.is_face_up()) {
            return None;
        }
        let mut ids = self.sigils_boosting(r);
        ids.extend(self.sigils_with_rules(r, &[rule::DOUBLE_GAINS, rule::ORIGINAL_STATS_SWAPPED]));
        let ids = self.in_zone_order(r.player, ids);
        if ids.is_empty() {
            return None;
        }
        let all = [self.players[0].sigils.clone(), self.players[1].sigils.clone()];
        let now = [self.atk(r), self.def(r)];
        let mut by = Vec::new();
        for id in ids {
            self.keep_sigils(&all, |c| c != id);
            let does = [now[0] - self.atk(r), now[1] - self.def(r)];
            if does != [0, 0] {
                by.push((id, does));
            }
        }
        self.keep_sigils(&all, |_| false);
        let without = [self.atk(r), self.def(r)];
        self.keep_sigils(&all, |_| true);
        (!by.is_empty()).then_some(SigilStats { without, by })
    }

    /// The sigils that make the monster at `r` what it is: it is different
    /// without that one, or (another does the same) that one alone makes it
    /// so. Not one another overrides (a Transplant under Unstable DNA).
    fn sigils_making(&mut self, r: CardRef) -> Vec<CardId> {
        let all = [self.players[0].sigils.clone(), self.players[1].sigils.clone()];
        let other = |c: &Continuous| {
            matches!(c, Continuous::Everywhere { .. })
                || matches!(c, Continuous::Rule { kind, .. } if [rule::EVERY_TYPE_AND_ATTRIBUTE, rule::FIELD_SPELL_TYPES, rule::DOUBLE_GAINS, rule::ORIGINAL_STATS_SWAPPED].contains(kind))
        };
        let lasting = |d: &Self, id: CardId| d.card(id).is_some_and(|c| c.effects.iter().flat_map(|e| &e.continuous).any(other));
        let ids: Vec<CardId> = all.iter().flat_map(|p| p.iter().map(|c| c.id)).filter(|&id| lasting(self, id)).collect();
        if ids.is_empty() {
            return ids;
        }
        let now = self.what_it_is(r);
        self.keep_sigils(&all, |_| false);
        let bare = self.what_it_is(r);
        let mut out = Vec::new();
        for id in ids {
            self.keep_sigils(&all, |c| c == id);
            let alone = self.what_it_is(r);
            let mut changes = same_change(&bare, &alone, &now);
            if !changes {
                self.keep_sigils(&all, |c| c != id);
                changes = self.what_it_is(r) != now;
            }
            if changes {
                out.push(id);
            }
        }
        let [mine, theirs] = all;
        self.players[0].sigils = mine;
        self.players[1].sigils = theirs;
        out
    }

    /// Both sigil zones as in `all`, those not kept in their places with no
    /// effects.
    fn keep_sigils(&mut self, all: &[Vec<crate::pile::Card>; 2], keep: impl Fn(CardId) -> bool) {
        for (p, pile) in all.iter().enumerate() {
            self.players[p].sigils = pile.iter().map(|c| if keep(c.id) { *c } else { crate::pile::Card { id: 0, ..*c } }).collect();
        }
    }

    fn what_it_is(&self, r: CardRef) -> Is {
        (self.atk(r), self.def(r), self.level_of(r), self.races_of(r), self.attributes_of(r), self.names_of(r), self.made_at(r, everywhere::ARCHETYPE))
    }
}
