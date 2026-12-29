//! Duel Spirits (Spirit Mode, `docs/spirit/SPIRIT_MODE.md`): the Spell
//! Counters one holds, its focus monsters, the Ranks of its groups, and what
//! its effects hear that no sigil of Rogue Mode does (rules `spirit-...`,
//! CARD_INTERPRETATIONS.md section 14).

use super::sigils::News;
use super::*;
use crate::script::op::{event, players_rule, rule};

/// The passives and groups with `add_spirit_counters` in their script.
pub const PLACES_COUNTERS: [&str; 6] = ["violet_arcanist", "spell_fed_wings", "arcana", "conduit", "spare_battery", "moonlit_basin"];

/// The most Spell Counters a Duel Spirit holds, unless an effect says 6.
const COUNTERS: u32 = 3;
const MORE_COUNTERS: u32 = 6;
/// The highest Rank.
pub const TOP_RANK: u32 = 3;

/// Attribute `a` beats `b`: monsters of `b` are weak to `a` (rule
/// `weak-to-an-attribute`). DIVINE is outside the wheel.
pub fn beats(a: &str, b: &str) -> bool {
    const WHEEL: [(&str, &str); 6] = [("light", "dark"), ("dark", "light"), ("water", "earth"), ("earth", "fire"), ("fire", "wind"), ("wind", "water")];
    WHEEL.iter().any(|(x, y)| a.eq_ignore_ascii_case(x) && b.eq_ignore_ascii_case(y))
}

impl Duel {
    /// The Duel Spirit `p` plays as.
    pub fn spirit(&self, p: PlayerId) -> Option<&DuelSpirit> {
        self.cfg.spirits[p].as_ref()
    }

    /// The Spell Counters on `p`'s Duel Spirit.
    pub fn spirit_counters(&self, p: PlayerId) -> u32 {
        self.lasting.sigils.spirit_counters[p]
    }

    /// Whether `p` has anything that places Spell Counters on their Duel
    /// Spirit: if not, a count of them means nothing to them.
    pub fn uses_spirit_counters(&self, p: PlayerId) -> bool {
        self.spirit_counters(p) > 0 || self.cfg.sigils[p].iter().any(|s| PLACES_COUNTERS.contains(&s.id.as_str()))
    }

    /// The most it can hold now.
    pub fn spirit_counter_max(&self, p: PlayerId) -> u32 {
        let more = self.rules(rule::SPIRIT_HOLDS_SIX).into_iter().any(|(at, pred)| at.player == p && self.script_pred_on(at, pred, at));
        if more { MORE_COUNTERS } else { COUNTERS }
    }

    /// Place up to `n` on it, no more than it can hold. Those it has over a
    /// maximum that fell stay (rule `spirit-counters`).
    pub(super) fn add_spirit_counters(&mut self, p: PlayerId, n: u32) {
        if self.spirit(p).is_some() {
            self.lasting.sigils.spirit_counters[p] += n.min(self.spirit_counter_room(p));
        }
    }

    /// How many more can be placed on it now.
    pub(super) fn spirit_counter_room(&self, p: PlayerId) -> u32 {
        self.spirit_counter_max(p).saturating_sub(self.spirit_counters(p))
    }

    pub(super) fn remove_spirit_counters(&mut self, p: PlayerId, n: u32) {
        let n = n.min(self.spirit_counters(p));
        self.lasting.sigils.spirit_counters[p] -= n;
        self.counters_removed(p, n);
    }

    /// `p` removed `n` Spell Counters, from wherever.
    pub(super) fn counters_removed(&mut self, p: PlayerId, n: u32) {
        if n > 0 {
            self.note_counters(p, n);
            self.sigils_hear(event::SPELL_COUNTERS_REMOVED, p, 0, None, News::amount(n as i32));
        }
    }

    /// The monster at `r` is one of `p`'s Duel Spirit's focus.
    pub(super) fn is_focus(&self, r: CardRef, p: PlayerId) -> bool {
        // Ridden by one, it is treated as one.
        if r.player == p && r.loc == Location::Monster && self.field_card(r).is_some_and(|m| !m.riders.is_empty()) {
            return true;
        }
        self.spirit(p).is_some_and(|s| {
            let small = |most: u8| (1..=most).contains(&self.level_of(r));
            s.max_level.is_some_and(small) || self.races_of(r).iter().any(|t| s.races.iter().any(|f| f.eq_ignore_ascii_case(t)))
        })
    }

    /// The card at `r` has the name of `p`'s Duel Spirit.
    pub(super) fn has_spirits_name(&self, r: CardRef, p: PlayerId) -> bool {
        self.spirit(p).is_some_and(|s| {
            let key = self.name_key(s.card);
            self.names_of(r).into_iter().any(|id| self.name_key(id) == key)
        })
    }

    /// The coins `p` has now: what they started the Duel with, less what
    /// they paid in it. Coins earned come after the Duel (rule
    /// `coins-in-a-duel`).
    pub fn coins(&self, p: PlayerId) -> u32 {
        self.spirit(p).map_or(0, |s| s.coins).saturating_sub(self.coins_paid(p))
    }

    /// The coins `p` paid this Duel (Treasury).
    pub fn coins_paid(&self, p: PlayerId) -> u32 {
        self.lasting.sigils.coins_paid[p]
    }

    pub(super) fn pay_coins(&mut self, p: PlayerId, n: u32) {
        self.lasting.sigils.coins_paid[p] += n.min(self.coins(p));
    }

    /// The coins `p`'s sigils give them if they win this Duel, by the
    /// sigil's id (Prize Belt, Pawn Ticket, Wanted Poster).
    pub fn coins_if_won(&self, p: PlayerId) -> Vec<(String, u32)> {
        self.lasting.sigils.coins_if_won.iter().filter(|c| c.0 == p).map(|(_, id, n)| (id.clone(), *n)).collect()
    }

    /// The sigil at `at` promises its player `n` more, `max` in all.
    pub(super) fn promise_coins(&mut self, at: CardRef, n: u32, max: u32) {
        let Some(id) = self.sigil_card(at).map(|s| s.id.clone()) else { return };
        let all = &mut self.lasting.sigils.coins_if_won;
        match all.iter_mut().find(|(p, s, _)| *p == at.player && *s == id) {
            Some((_, _, had)) => *had = (*had + n).min(max),
            None => all.push((at.player, id, n.min(max))),
        }
    }

    /// The card at `r` is `p`'s own, and has the name of one they won from
    /// the card roulette this run (rule `won-from-the-card-roulette`).
    pub(super) fn won_from_roulette(&self, r: CardRef, p: PlayerId) -> bool {
        let Some(s) = self.spirit(p).filter(|s| !s.won.is_empty() && self.owner_of(r) == p) else { return false };
        self.card_at(r).is_some_and(|id| {
            let key = self.name_key(id);
            s.won.iter().any(|&w| self.name_key(w) == key)
        })
    }

    /// The monster at `r` is weak to an Attribute of one of those at `to`.
    pub(super) fn weak_to(&self, r: CardRef, to: &[CardRef]) -> bool {
        let mine = self.attributes_of(r);
        to.iter().flat_map(|&t| self.attributes_of(t)).any(|a| mine.iter().any(|m| beats(&a, m)))
    }

    /// The Rank of the group at `at` now: 0 if it isn't one.
    pub(super) fn rank_at(&self, at: CardRef) -> u32 {
        let Some(s) = self.sigil_card(at) else { return 0 };
        if s.carried == 0 || !self.spirit(at.player).is_some_and(|d| d.groups.contains(&s.id)) {
            return 0;
        }
        let raised = self
            .rules(rule::RAISES_RANKS)
            .into_iter()
            .filter(|&(by, pred)| by.player == at.player && (0..2).flat_map(|q| (0..MONSTER_ZONES).map(move |z| CardRef::monster(q, z))).any(|r| self.field_card(r).is_some() && self.script_pred_on(by, pred, r)))
            .count() as u32;
        (s.carried + raised).min(TOP_RANK)
    }

    /// `p`'s active groups and their Ranks now.
    pub fn ranks(&self, p: PlayerId) -> Vec<(String, u32)> {
        (0..self.players[p].sigils.len())
            .map(|i| CardRef::sigil(p, i))
            .filter_map(|at| Some((self.sigil_card(at)?.id.clone(), self.rank_at(at))).filter(|(_, n)| *n > 0))
            .collect()
    }

    /// How many Spell Counters fewer `p`'s Duel Spirit's passive removes
    /// (Quick Recall).
    pub(super) fn passive_removes_fewer(&self, p: PlayerId) -> i32 {
        self.players_rules(p, players_rule::PASSIVE_REMOVES_FEWER).into_iter().sum()
    }

    /// The link `li` just went on the chain: whether it is the first Spell
    /// Card its player activated this turn.
    pub(super) fn first_spell(&mut self, li: usize) -> bool {
        let l = &self.chain[li];
        if !l.card_activation || !self.card(l.card).is_some_and(|c| c.kind == CardKind::Spell) {
            return false;
        }
        let (p, is, turn) = (l.player, l.is, self.turn);
        let first = &mut self.lasting.sigils.first_spells[p];
        if first.is_some_and(|(t, _)| t == turn) {
            return false;
        }
        *first = Some((turn, is));
        true
    }

    /// A Spell Card of `link` resolved, and is at `at` now: heard if it was
    /// its player's first this turn.
    pub(super) fn first_spell_resolved(&mut self, link: &Link, at: Option<CardRef>) {
        if link.is.is_none() || self.lasting.sigils.first_spells[link.player] != Some((self.turn, link.is)) {
            return;
        }
        let mut found = self.sigils_answering(event::FIRST_SPELL_RESOLVED, link.player, 0, at, News::default());
        // Those with no chain go in front one by one: the first stays first.
        found.reverse();
        self.sigils_trigger(found);
    }

    /// An effect of the card `by` destroyed the cards at `at` (their old
    /// places) itself: heard once for each if it was a group's.
    pub(super) fn group_destroyed(&mut self, by: CardId, destroyed: &[CardRef]) {
        if self.cfg.spirits.iter().all(Option::is_none) {
            return;
        }
        // A Spell Card's effect a group applies is the group's.
        let by = self.lasting.sigils.applying.unwrap_or(by);
        let at = (0..2).flat_map(|p| (0..self.players[p].sigils.len()).map(move |i| CardRef::sigil(p, i))).find(|&r| self.holds(r, by));
        if let Some(at) = at.filter(|&r| self.rank_at(r) > 0) {
            self.group_burnt(at.player, destroyed);
            for _ in destroyed {
                self.sigils_hear(event::DESTROYED_BY_GROUP, at.player, 0, None, News::default());
            }
        }
    }
}
