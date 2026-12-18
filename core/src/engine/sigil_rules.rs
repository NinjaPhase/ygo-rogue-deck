//! Rogue sigils' rules for the whole duel (ygo-rogue-duelist's relics:
//! Traps No More, Spells No More, Solemn Relic, Tactical Espionage, Anime
//! Rule #1, Deep Pockets, The Third Gate, Restless Stone, Good Spirits,
//! Millennium Eye, Broke Man's Rulebook and the Transplants), kept apart
//! from the rest of the engine, which calls these hooks.

use super::*;

/// What these sigils keep track of during a duel.
#[derive(Debug, Clone, Default)]
pub(super) struct SigilRulesState {
    /// The sigils whose once-per-Duel negation is used (Solemn Relic).
    negated_first: Vec<CardRef>,
    /// The non-Token cards counted on their way to a GY (The Third Gate).
    grave_count: u32,
    /// The turn each player last changed a monster's position in the turn
    /// it was placed (Restless Stone).
    fresh_change_turn: [Option<u32>; 2],
}

impl Duel {
    // ------------------------------------------------------------ negation

    /// Traps No More, Spells No More: whether the activated effect of
    /// `link` is negated as it resolves: `Some(the sigil, if it is known)`.
    /// Sigils' own effects never are.
    pub(super) fn sigr_activation_negated(&self, link: &Link) -> Option<Option<CardId>> {
        if link.card >= SIGIL_ID_BASE {
            return None;
        }
        self.statics().into_iter().find_map(|(_, src, s)| match s {
            Static::NegateActivated { filter } if self.card_matches(&filter, link.card) => Some(self.card_at(src)),
            _ => None,
        })
    }

    /// Solemn Relic: the last link was just added to the chain; if it is
    /// the opponent's first activation that can be negated, every unused
    /// `negate_first_activation` of theirs is spent on it, and it is
    /// negated (a Spell/Trap Card activated goes to the GY).
    pub(super) fn sigr_chained(&mut self, ev: &mut Vec<Event>) {
        let Some(link) = self.chain.last().cloned() else { return };
        if link.negated || link.card >= SIGIL_ID_BASE || link.source.loc == Location::Sigil {
            return;
        }
        if self.link_effect(&link).is_some_and(|e| e.no_negate) {
            return;
        }
        let ready: Vec<(CardRef, bool)> = self
            .statics()
            .into_iter()
            .filter(|(owner, src, s)| {
                matches!(s, Static::NegateFirstActivation | Static::NegateFirstActivationLockName)
                    && *owner != link.player
                    && !self.sigr.negated_first.contains(src)
            })
            .map(|(_, src, s)| (src, s == Static::NegateFirstActivationLockName))
            .collect();
        if ready.is_empty() {
            return;
        }
        // Royal Guard: that card's names are locked for the rest of the Duel.
        if ready.iter().any(|&(_, lock)| lock) {
            let mut names = vec![link.card];
            names.extend(self.treated_as(link.source).filter(|_| self.card_at(link.source) == Some(link.card)));
            let locked = &mut self.players[link.player].duel_locked_names;
            for n in names {
                if !locked.contains(&n) {
                    locked.push(n);
                }
            }
        }
        let by = ready.first().and_then(|&(src, _)| self.card_at(src));
        self.sigr.negated_first.extend(ready.into_iter().map(|(src, _)| src));
        let i = self.chain.len() - 1;
        self.chain[i].negated = true;
        ev.push(Event::Negated { player: link.player, card: link.card, by });
        if link.card_activation && is_field(link.source.loc) && self.card_at(link.source) == Some(link.card) {
            if let Some((card, proper, owner)) = self.take(link.source, ev) {
                self.put_in_grave(owner, card, proper, link.source, ev);
                ev.push(Event::SentToGrave { player: link.source.player, card });
            }
        }
    }

    // ------------------------------------------------------------ summons

    /// Tactical Espionage: whether `p`'s Normal Summons can't be answered by
    /// Trap Cards.
    pub(super) fn sigr_summon_locks_traps(&self, p: PlayerId) -> bool {
        self.any_static(|owner, _, s| owner == p && *s == Static::NoTrapsOnNormalSummons)
    }

    /// Anime Rule #1: each Normal Summon `p` can make (those in `out` from
    /// `from` on) can also be made in face-up Defense Position.
    pub(super) fn sigr_defense_summons(&self, p: PlayerId, out: &mut Vec<Action>, from: usize) {
        if out.len() <= from || !self.any_static(|owner, _, s| owner == p && *s == Static::SummonInDefense) {
            return;
        }
        let more: Vec<Action> = out[from..]
            .iter()
            .filter_map(|a| match a {
                Action::NormalSummon { hand_idx, tributes } => {
                    Some(Action::SummonDefense { hand_idx: *hand_idx, tributes: tributes.clone() })
                }
                _ => None,
            })
            .collect();
        out.extend(more);
    }

    // ------------------------------------------------------------ hands

    /// Deep Pockets: how much `p`'s hand size limit is raised.
    pub(super) fn sigr_hand_limit_up(&self, p: PlayerId) -> usize {
        self.statics()
            .into_iter()
            .filter_map(|(owner, _, s)| match s {
                Static::HandLimitUp { by } if owner == p => Some(by),
                _ => None,
            })
            .sum()
    }

    /// Millennium Eye, Broke Man's Rulebook: `p`'s opening hand size, from
    /// `base` (the duel's own).
    pub(super) fn sigr_opening_hand(&self, p: PlayerId, base: usize) -> usize {
        let statics = self.statics();
        if let Some(size) = statics.iter().find_map(|(_, _, s)| match s {
            Static::OpeningHandSize { size } => Some(*size),
            _ => None,
        }) {
            return size;
        }
        base + statics
            .iter()
            .filter_map(|(owner, _, s)| match s {
                Static::OpeningHandUp { by } if *owner == p => Some(*by),
                _ => None,
            })
            .sum::<usize>()
    }

    // ------------------------------------------------------------ the GY

    /// The Third Gate: a non-Token card is on its way to a GY; whether it is
    /// the one in `nth` that is banished instead. One count for the Duel,
    /// however many copies there are.
    pub(super) fn sigr_counted_banish(&mut self) -> bool {
        let nth = self.statics().into_iter().find_map(|(_, _, s)| match s {
            Static::BanishEveryNth { nth } if nth > 0 => Some(nth),
            _ => None,
        });
        let Some(nth) = nth else { return false };
        self.sigr.grave_count += 1;
        self.sigr.grave_count.is_multiple_of(nth)
    }

    // ------------------------------------------------------------ positions

    /// Restless Stone: whether the monster at `r`, placed this turn, can
    /// still change its battle position (or be Flip Summoned) this turn.
    pub(super) fn sigr_fresh_change(&self, r: CardRef) -> bool {
        let p = r.player;
        let spent = self.sigr.fresh_change_turn[p] == Some(self.turn);
        self.statics().into_iter().any(|(owner, src, s)| match s {
            Static::FreshPositionChange { filter, unlimited } => {
                owner == p && (unlimited || !spent) && self.matches(&CardFilter { include_self: true, ..*filter }, owner, r, Some(src))
            }
            _ => false,
        })
    }

    /// Restless Stone: `p` changed the position of a monster placed this
    /// turn; that is their one for the turn.
    pub(super) fn sigr_fresh_change_used(&mut self, p: PlayerId) {
        self.sigr.fresh_change_turn[p] = Some(self.turn);
    }

    // ------------------------------------------------------------ Spirits

    /// Good Spirits: whether `p`'s Spirit monsters stay unless its effect
    /// returns them.
    pub(super) fn sigr_spirits_may_stay(&self, p: PlayerId) -> bool {
        self.any_static(|owner, _, s| owner == p && *s == Static::SpiritsMayStay)
    }

    /// Whether the monster at `r` is a face-up Spirit monster that returns
    /// to the hand this End Phase (Normal Summoned or flipped this turn).
    pub(super) fn spirit_returning(&self, r: CardRef) -> bool {
        let turn = self.turn;
        r.loc == Location::Monster
            && self.field_card(r).is_some_and(|m| {
                m.position.is_face_up()
                    && (m.summoned_turn == Some(turn) || m.flipped_turn == Some(turn))
                    && self.card(m.card).is_some_and(|c| c.subtypes.contains(&Subtype::Spirit))
            })
    }

    // ------------------------------------------------------------ filters

    /// The filter flags these sigils added (`spirit_returning`,
    /// `sigil_unused`: not by the sigil `this` this turn).
    pub(super) fn sigr_matches(&self, f: &CardFilter, r: CardRef, this: Option<CardRef>) -> bool {
        let sigil = this.and_then(|t| self.card_at(t));
        (!f.spirit_returning || self.spirit_returning(r))
            && (!f.sigil_unused
                || self
                    .field_card(r)
                    .is_some_and(|m| !m.sigil_used.iter().any(|&(s, t)| Some(s) == sigil && t == self.turn)))
    }

    // ------------------------------------------------------------ Attributes

    /// The Transplant sigils: the Attributes the monster card `c` at `r`
    /// has from its controller's `transplant_attribute` statics (in the
    /// hand, Deck, GY or a Monster Zone), lower case; none if it has none.
    pub(super) fn sigr_transplants(&self, r: CardRef, c: &CardData) -> Vec<String> {
        if !c.is_monster() || !matches!(r.loc, Location::Hand | Location::Deck | Location::Grave | Location::Monster) {
            return Vec::new();
        }
        // Only sigils hold these, and nothing negates a sigil: they are read
        // straight from the sigil zone (attributes are looked at often).
        let mut out: Vec<String> = Vec::new();
        for &id in &self.players[r.player].sigils {
            for s in self.card(id).map(|c| c.effects.as_slice()).unwrap_or_default().iter().flat_map(|e| &e.statics) {
                if let Static::TransplantAttribute { attribute } = s {
                    let a = attribute.to_lowercase();
                    if !out.contains(&a) {
                        out.push(a);
                    }
                }
            }
        }
        out
    }
}
