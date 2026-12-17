//! What a player's own monsters are also treated as for the whole duel
//! (`DuelConfig::treat_as`; Rogue sigils DNA Rewrite and Name Changer):
//! wherever they are, their Type is replaced and they count as members of
//! extra archetypes (a name filter matches them) and subtypes. Upstream
//! registers EFFECT_CHANGE_RACE / EFFECT_ADD_SETCODE / EFFECT_ADD_TYPE on
//! LOCATION_ALL for the player's monsters (feedback_update.py
//! `type_script`, passives.py).

use std::borrow::Cow;

use super::*;

impl Duel {
    /// The player who owns the card at `r` (its controller, unless they
    /// took control of it).
    fn owner_at(&self, r: CardRef) -> PlayerId {
        self.field_card(r).and_then(|m| m.owner).unwrap_or(r.player)
    }

    /// What the monster at `r` is also treated as, if anything.
    fn treated(&self, r: CardRef) -> Option<&TreatAs> {
        let id = self.card_at(r)?;
        if !self.card(id).is_some_and(CardData::is_monster) {
            return None;
        }
        Some(&self.cfg.treat_as[self.owner_at(r)]).filter(|t| !t.is_empty())
    }

    /// The Type of the monster at `r` before field effects change it:
    /// `race`, or the one its owner's monsters become (DNA Rewrite).
    pub(super) fn treated_race(&self, r: CardRef, race: Option<String>) -> Option<String> {
        self.treated(r).and_then(|t| t.race.clone()).or(race)
    }

    /// Whether the monster at `r` is also of the archetype `part` (a name
    /// part a filter looks for): one its owner's monsters are treated as
    /// contains it, as a name would (Name Changer).
    pub(super) fn treated_name_has(&self, r: CardRef, part: &str) -> bool {
        let part = part.to_lowercase();
        self.treated(r).is_some_and(|t| t.archetypes.iter().any(|a| a.to_lowercase().contains(&part)))
    }

    /// Whether the monster at `r` also has subtype `s` (Name Changer's
    /// Toon).
    pub(super) fn treated_subtype(&self, r: CardRef, s: Subtype) -> bool {
        self.treated(r).is_some_and(|t| t.subtypes.contains(&s))
    }

    /// Card `c` as a player's own monster is treated (for `owner`'s sigil
    /// boosts, which read card data): its Type replaced, the archetypes
    /// added to its name (so a name part matches), the subtypes added.
    pub(super) fn seen_as<'a>(&self, owner: PlayerId, c: &'a CardData) -> Cow<'a, CardData> {
        let t = &self.cfg.treat_as[owner];
        if t.is_empty() || !c.is_monster() {
            return Cow::Borrowed(c);
        }
        let mut seen = c.clone();
        if let Some(r) = &t.race {
            seen.race = Some(r.clone());
        }
        for a in &t.archetypes {
            seen.name.push(' ');
            seen.name.push_str(a);
        }
        for s in &t.subtypes {
            if !seen.subtypes.contains(s) {
                seen.subtypes.push(*s);
            }
        }
        Cow::Owned(seen)
    }

    /// [`Duel::seen_as`] for the card at `r` (its owner's).
    pub(super) fn seen_at(&self, r: CardRef) -> Option<Cow<'_, CardData>> {
        let id = self.card_at(r)?;
        let c = self.card(id)?;
        Some(self.seen_as(self.owner_at(r), c))
    }
}
