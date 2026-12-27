//! What the field shows on a card besides its picture: a turn timer (see
//! `docs/design/ui-themes/counters.js`).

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
    /// A lasting card's turns left (Swords of Revealing Light).
    pub timer: Option<Timer>,
    /// A monster destroyed when its count runs out.
    pub doom: Option<Timer>,
    /// Spell Counters on it, and the most it can hold (`None`: no limit).
    pub spell: Option<(u32, Option<u32>)>,
    /// Any other counters on it.
    pub other: Option<u32>,
}

impl Duel {
    /// The marks on the face-up card at `r` (none for an empty zone or a
    /// face-down card).
    pub fn marks(&self, r: CardRef) -> Marks {
        let Some(counters) = self.field_card(r).filter(|f| f.position.is_face_up()).map(|f| f.counters) else { return Marks::default() };
        // Spell Counters, on a card whose text is about them (Tower of
        // Babel, Legendary Flame Lord).
        let holds = self.card_at(r).and_then(|id| self.card(id)).is_some_and(|c| c.text.contains("Spell Counter"));
        let spell = (counters > 0 && holds).then_some((counters, None));
        let doom = self.field_card(r).and_then(|f| f.doom).map(|d| Timer { left: d.left, of: d.of });
        let f = self.field_card(r);
        let held = f.map_or(0, |f| f.spell_counters);
        // Spell Counters: on a card that can hold them, or still on one
        // (a negated Spell/Trap keeps them); else Tower of Babel's counters.
        let spell = match self.spell_counter_kind(r) {
            Some((max, _)) => Some((held, (max > 0).then_some(max))),
            None if held > 0 => Some((held, None)),
            None => spell,
        };
        let other = f.map(|f| f.counters).filter(|&n| n > 0 && !holds);
        Marks { timer: self.lasting_left(r), doom, spell, other }
    }

    /// Turns left of the lasting Spell/Trap at `r` (`effects::Lasts`).
    pub(super) fn lasting_left(&self, r: CardRef) -> Option<Timer> {
        let st = self.field_card(r).filter(|_| r.loc == Location::SpellTrap)?;
        let lasts = self.card(st.card)?.effects.iter().find_map(|e| e.lasts)?;
        let left = lasts.end_phases.checked_sub(st.counter).filter(|&n| n > 0)?;
        Some(Timer { left, of: lasts.end_phases })
    }
}
