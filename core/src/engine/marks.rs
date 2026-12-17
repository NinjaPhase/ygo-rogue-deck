//! What the field shows on a card besides its picture: a turn timer, a
//! doom count, its counters (see `docs/design/ui-themes/counters.js`).

use super::*;

/// Turns left of a timer, of how many it started with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Timer {
    pub left: u32,
    pub of: u32,
}

/// The marks on a field card.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Marks {
    /// A lasting card's turns left (Swords of Revealing Light), or a
    /// dooming equip's (Ekibyo Drakmord: its monster's).
    pub timer: Option<Timer>,
    /// A monster that is destroyed when its count runs out (Ekibyo
    /// Drakmord's, Limiter Removal's).
    pub doom: Option<Timer>,
    /// Spell Counters on it, and the most it can hold (`None`: no limit).
    pub spell: Option<(u32, Option<u32>)>,
    /// Any other counters on it (Balloon Lizard's, B.E.S. Big Core's).
    pub other: Option<u32>,
}

impl Duel {
    /// The marks on the face-up card at `r` (none for an empty zone or a
    /// face-down card).
    pub fn marks(&self, r: CardRef) -> Marks {
        let Some(f) = self.field_card(r).filter(|f| f.position.is_face_up()) else { return Marks::default() };
        let mut out = Marks {
            doom: self.doom_left(r),
            ..Marks::default()
        };
        if r.loc == Location::SpellTrap {
            out.timer = self.lasting_left(r).or_else(|| f.equipped_to.filter(|&t| self.field_card(t).is_some_and(|m| m.doom_equip == Some(f.card))).and_then(|t| self.doom_left(t)));
        }
        if self.holds_spell_counters(r) {
            let max = self.own_statics(r).into_iter().find_map(|s| match s {
                Static::SpellCounter { max, .. } => Some(max),
                _ => None,
            });
            out.spell = (f.spell_counters > 0).then_some((f.spell_counters, max.flatten()));
        } else if f.counter > 0 && out.timer.is_none() && f.equipped_to.is_none() && self.places_counters(f.card) {
            out.other = Some(f.counter);
        }
        out
    }

    /// Turns left before the monster at `r` is destroyed by a doom
    /// (`Operation::Doom`), counting this one.
    pub fn doom_left(&self, r: CardRef) -> Option<Timer> {
        let m = self.field_card(r).filter(|_| r.loc == Location::Monster)?;
        let at = m.doom_turn.filter(|&at| at >= self.turn)?;
        let span = at - self.turn;
        // Its controller's turns only: every other turn, `at` being one.
        let left = if m.doom_every { span + 1 } else { span / 2 + 1 };
        Some(Timer { left, of: m.doom_turns.max(left) })
    }

    /// Turns left of the lasting Spell/Trap at `r` (`effects::Lasts`).
    fn lasting_left(&self, r: CardRef) -> Option<Timer> {
        let st = self.field_card(r)?;
        let lasts = self.card(st.card)?.effects.iter().find_map(|e| e.lasts)?;
        let left = lasts.end_phases.checked_sub(st.counter).filter(|&n| n > 0)?;
        Some(Timer { left, of: lasts.end_phases })
    }

    /// Whether `card`'s effects place counters on cards (`add_counters`):
    /// its `counter` is then a count of them.
    fn places_counters(&self, card: CardId) -> bool {
        self.card(card)
            .and_then(|c| serde_json::to_string(&c.effects).ok())
            .is_some_and(|s| s.contains("\"add_counters\""))
    }
}
