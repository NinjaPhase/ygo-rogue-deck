//! Rogue sigils' archetype rules (ygo-rogue-duelist's relics: Field of
//! Attraction, Guardian's Call, Gate Calling, Jin Trio, Shadow of Anubis,
//! Blessing of Mars, Substitution Jutsu ...), kept apart from the rest of
//! the engine, which calls these hooks.

use super::*;

/// What these sigils keep track of during a duel.
#[derive(Debug, Clone, Default)]
pub(super) struct SigilArchetypeState {
    /// Once-per-turn sigil effects used: (the sigil, the effect's trigger,
    /// the turn) (Jin Trio).
    used: Vec<(CardRef, Trigger, u32)>,
}

impl Duel {
    // ------------------------------------------------------------- once per turn

    /// Whether the once-per-turn effect with `trigger` of the sigil at
    /// `source` was used this turn.
    pub(super) fn arc_used(&self, source: CardRef, trigger: Trigger) -> bool {
        self.arc.used.iter().any(|&(r, t, turn)| r == source && t == trigger && turn == self.turn)
    }

    /// Mark the once-per-turn effect with `trigger` of the sigil at `source`
    /// used this turn.
    pub(super) fn arc_mark_used(&mut self, source: CardRef, trigger: Trigger) {
        let turn = self.turn;
        self.arc.used.retain(|u| u.2 == turn);
        self.arc.used.push((source, trigger, turn));
    }

    // ------------------------------------------------------------- conditions

    pub(super) fn arc_condition(&self, c: &Condition, me: PlayerId, this: Option<CardRef>) -> bool {
        match c {
            Condition::Names { filter, min } => {
                let mut names: Vec<CardId> =
                    self.candidates(filter, me, this).into_iter().filter_map(|r| self.card_at(r)).collect();
                names.sort_unstable();
                names.dedup();
                names.len() >= *min
            }
            _ => false,
        }
    }

    // ------------------------------------------------------------- filters

    /// The parts of a filter these sigils added (see `CardFilter`).
    pub(super) fn arc_matches(&self, f: &CardFilter, r: CardRef) -> bool {
        if f.summon_condition_met {
            let Some(id) = self.card_at(r) else { return false };
            let has = self.card(id).is_some_and(|c| c.effects.iter().any(|e| e.trigger == Trigger::SummonCondition));
            if !has || !self.summon_rules_allow(r.player, id, true) {
                return false;
            }
        }
        true
    }

    /// The `pick` parts of a filter these sigils added: names other than the
    /// trigger card's, or the first target's.
    pub(super) fn arc_pick(&self, f: &CardFilter, ctx: &Ctx, options: &mut Vec<CardRef>) {
        if f.other_name_than_trigger
            && let Some(id) = ctx.trigger_card.and_then(|t| self.card_at(t))
        {
            options.retain(|&r| self.card_at(r) != Some(id));
        }
        if f.other_name_than_target
            && let Some(&id) = ctx.target_ids.first()
        {
            options.retain(|&r| self.card_at(r) != Some(id));
        }
    }

    // ------------------------------------------------------------- statics

    /// Shadow of Anubis: the Level a `level_becomes` static gives the
    /// monster at `r`, if one does.
    pub(super) fn arc_level(&self, r: CardRef) -> Option<u8> {
        self.statics().into_iter().find_map(|(owner, src, s)| match s {
            Static::LevelBecomes { filter, level, needs } => (self
                .matches(&CardFilter { include_self: true, ..*filter }, owner, r, Some(src))
                && needs.is_none_or(|n| !self.candidates(&n, owner, Some(src)).is_empty()))
            .then_some(level),
            _ => None,
        })
    }

    /// Blessing of Mars: whether the effect of `card` (a Spell or Trap Card;
    /// `None`: one whose name isn't known, a lasting change) doesn't reach
    /// the face-up monster at `r`. `user`: who uses the effect, if known
    /// (Agents of Heaven's immunity is from the opponent's only; a lasting
    /// change whose user isn't known reaches its monsters).
    pub(super) fn arc_spell_trap_immune(&self, r: CardRef, card: Option<CardId>, user: Option<PlayerId>) -> bool {
        if r.loc != Location::Monster || !self.field_card(r).is_some_and(|m| m.position.is_face_up()) {
            return false;
        }
        if let Some(c) = card
            && (c >= SIGIL_ID_BASE || !self.card(c).is_some_and(|c| matches!(c.kind, CardKind::Spell | CardKind::Trap)))
        {
            return false;
        }
        self.statics().into_iter().any(|(owner, src, s)| match s {
            Static::UnaffectedBySpellTraps { filter, needs, except, opponent } => {
                (!opponent || user.is_some_and(|u| u != owner))
                    && card.is_none_or(|c| !except.contains(&c))
                    && self.matches(&CardFilter { include_self: true, ..*filter }, owner, r, Some(src))
                    && needs.is_none_or(|n| !self.candidates(&n, owner, Some(src)).is_empty())
            }
            _ => false,
        })
    }

    /// Jin Trio: at the start of the Damage Step, the opponent's monster at
    /// `d` that the monster at `a` attacks has 0 ATK until the end of the
    /// turn.
    pub(super) fn arc_damage_step(&mut self, a: CardRef, d: CardRef) {
        let zero = self.statics().into_iter().any(|(owner, src, s)| match s {
            Static::ZeroTargetAtk { filter } => {
                owner == a.player && self.matches(&CardFilter { include_self: true, ..*filter }, owner, a, Some(src))
            }
            _ => false,
        });
        if zero && let Some(id) = self.field_card(d).map(|m| m.card) {
            let turn = self.turn;
            self.ast.set_stats.push((d, id, turn, Some(0), None));
        }
    }
}
