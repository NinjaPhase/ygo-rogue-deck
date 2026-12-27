//! What the passives and buffs of the Dragon Duel Spirits need besides the
//! Dragon groups (`docs/spirit/spirits/`): Tribute Summons with fewer
//! Tributes or for Spell Counters, Fusion Summons for a cost, "Blue-Eyes
//! White Dragon" breathing from the hand, and what unlocks a Spirit (rules
//! `champions-...`, CARD_INTERPRETATIONS.md section 14).

use super::ctx::Ctx;
use super::types::Picking;
use super::*;
use crate::script::op::{players_rule, rule, summon_rule};

/// The Spell Counters in place of one Tribute.
const PER_TRIBUTE: u32 = 2;

impl Duel {
    fn my_rule(&self, kind: u16, r: CardRef) -> bool {
        self.rules(kind).into_iter().any(|(at, pred)| at.player == r.player && self.script_pred_on(at, pred, r))
    }

    // ---- Tribute Summons ----

    /// The Tribute Summons a sigil adds for the monster in `p`'s hand at
    /// `hand_idx`, and the Spell Counters each removes from their Duel
    /// Spirit: with 1 less Tribute (Blue-Eyes White Dragon), or with Spell
    /// Counters in place of Tributes (Curse of Dragon). None that is one of
    /// `plain`. A Set is no Tribute Summon.
    pub(super) fn spirit_summons(&self, p: PlayerId, hand_idx: usize, plain: &[Action]) -> Vec<(Action, u32)> {
        let r = CardRef::hand(p, hand_idx);
        if self.players[p].sigils.is_empty() {
            return Vec::new();
        }
        let (less, paid) = (self.my_rule(rule::TRIBUTE_ONE_LESS, r), self.my_rule(rule::COUNTERS_FOR_TRIBUTES, r));
        let Some(id) = self.card_at(r).filter(|_| less || paid) else { return Vec::new() };
        let needed = self.tributes_for(r);
        if needed == 0
            || !self.card(id).is_some_and(|c| c.can_normal_summon())
            || self.special_only(id)
            || self.no_tribute_summons(p)
            || self.normal_locked(p)
            || self.summon_banned(p, id)
            || !self.archfiend_there(p, id)
            || self.summon_rule(id, summon_rule::SET_ONLY).is_some()
            || self.summon_rule(id, summon_rule::NO_NORMAL_SUMMON_WITH_MONSTER).is_some() && self.players[p].monsters.iter().any(Option::is_some)
        {
            return Vec::new();
        }
        let must = self.summon_rule(id, summon_rule::MUST_TRIBUTE);
        let mut ways: Vec<(Vec<usize>, u32)> = Vec::new();
        if less && needed > 1 {
            // Victory Dragon's are still Dragons.
            let only = must.filter(|n| n & 0xFF != summon_rule::ANY_MONSTER).map(|n| self.grave_summon_tributes(p, n & 0xFF));
            let fits = |t: &Vec<usize>| only.as_ref().is_none_or(|v| t.iter().all(|&z| v.contains(&crate::action::tribute_ref(p, z))));
            ways.extend(self.tribute_options(p, r, needed - 1).into_iter().filter(fits).map(|t| (t, 0)));
        }
        if paid && must.is_none() {
            for k in 0..needed {
                let price = PER_TRIBUTE * (needed - k) as u32;
                if price <= self.spirit_counters(p) {
                    ways.extend(self.tribute_options(p, r, k).into_iter().map(|t| (t, price)));
                }
            }
        }
        ways.into_iter()
            .filter(|(t, _)| {
                let gone: Vec<CardRef> = t.iter().map(|&z| crate::action::tribute_ref(p, z)).collect();
                !self.cannot_place(p, id, true, &gone)
            })
            .map(|(tributes, price)| (Action::NormalSummon { hand_idx, tributes }, price))
            .filter(|(a, _)| !plain.contains(a))
            .collect()
    }

    /// How a Normal Summon with these Tributes is one of
    /// [`Self::spirit_summons`]: the Spell Counters it removes.
    pub(super) fn spirit_summon(&self, p: PlayerId, hand_idx: usize, tributes: &[usize]) -> Option<u32> {
        if self.players[p].sigils.is_empty() {
            return None;
        }
        let action = crate::action::with_sorted_tributes(&Action::NormalSummon { hand_idx, tributes: tributes.to_vec() });
        let mut plain = Vec::new();
        self.plain_summons(p, hand_idx, &mut plain);
        self.spirit_summons(p, hand_idx, &plain).into_iter().find(|(a, _)| *a == action).map(|(_, price)| price)
    }

    /// The Spell Counters the legal `action` of `p`'s removes from their
    /// Duel Spirit in place of Tributes (the screen says so).
    pub fn counters_for_tributes(&self, p: PlayerId, action: &Action) -> u32 {
        match action {
            Action::NormalSummon { hand_idx, tributes } => self.spirit_summon(p, *hand_idx, tributes).unwrap_or(0),
            _ => 0,
        }
    }

    // ---- Fusion Summons whose cost isn't Fusion Materials ----

    /// Of the Fusion Monsters at `fusions` in `p`'s Extra Deck, those that
    /// can be Fusion Summoned once the cards at `gone` have left.
    pub(super) fn fusions_by(&self, p: PlayerId, fusions: &[CardRef], gone: &[CardRef]) -> Vec<CardRef> {
        let freed = gone.iter().filter(|r| r.loc == Location::Monster && r.player == p).count();
        if self.summons_shut(p) || self.extra_locked(p) || !self.has_room(p, freed) {
            return Vec::new();
        }
        let banned = self.prohibitions();
        let can = |&r: &CardRef| {
            r.loc == Location::Extra
                && self.card_at(r).is_some_and(|id| self.card(id).is_some_and(|c| c.is_extra_deck()) && !(banned && self.prohibited_name(id)) && !self.special_only(id) && !self.summon_banned(p, id) && !self.cannot_place(p, id, true, gone))
        };
        fusions.iter().copied().filter(can).collect()
    }

    /// `fusion_summon_one_of(cards)`: `false` while its player is asked
    /// which.
    pub(super) fn fuse_one_of(&mut self, cards: &[CardRef], ctx: &mut Ctx, ev: &mut Vec<Event>) -> bool {
        let options = self.fusions_by(ctx.me, cards, &[]);
        let Some(&first) = options.first() else { return true };
        let fusion = if options.iter().all(|&r| self.card_at(r) == self.card_at(first)) {
            first
        } else if let Some(&r) = ctx.picked.first().filter(|r| options.contains(r)) {
            r
        } else {
            self.picking = Some(Picking { good: true, ..Picking::new(ctx.me, ctx.card, "Choose a Fusion Monster to Fusion Summon".into(), options, 1, 1) });
            return false;
        };
        ctx.picked.clear();
        ctx.pick_done = false;
        self.fuse(ctx.me, fusion, &[], false, ctx.card, ctx.procedure, ev);
        true
    }

    /// `dragon_and_rider(cards, n)`: the cards, if they are a Dragon monster
    /// of `p`'s and a Warrior monster of theirs, or one riding that Dragon,
    /// with total Levels of `n` or more; else none.
    pub(super) fn dragon_and_rider(&self, cards: &[CardRef], p: PlayerId, n: i32) -> Vec<CardRef> {
        let &[a, b] = cards else { return Vec::new() };
        let up = |r: CardRef| r.player == p && r.loc == Location::Monster && self.field_card(r).is_some_and(|m| m.position.is_face_up());
        let warrior = |r: CardRef| self.races_of(r).iter().any(|t| t.eq_ignore_ascii_case("warrior"));
        let pair = |dragon: CardRef, w: CardRef| up(dragon) && self.is_dragon(dragon) && warrior(w) && (up(w) || self.riders_of(dragon).contains(&w));
        let levels = i32::from(self.level_of(a)) + i32::from(self.level_of(b));
        if a != b && levels >= n && (pair(a, b) || pair(b, a)) { cards.to_vec() } else { Vec::new() }
    }

    // ---- Breathing from the hand ----

    /// The monsters in `p`'s hand that can breathe as if they controlled
    /// them (Caged Fury).
    pub(super) fn hand_breathers(&self, p: PlayerId) -> Vec<CardRef> {
        if self.players[p].sigils.is_empty() {
            return Vec::new();
        }
        (0..self.players[p].hand.len()).map(|i| CardRef::hand(p, i)).filter(|&r| !self.caged(r) && self.my_rule(rule::BREATHES_FROM_HAND, r)).collect()
    }

    /// The card at `r` in the hand breathed: shown, and not Summoned this
    /// turn.
    pub(super) fn cage(&mut self, r: CardRef, ev: &mut Vec<Event>) {
        let turn = self.turn;
        if let Some((card, is)) = self.card_at(r).zip(self.tracked(r)) {
            ev.push(Event::Revealed { player: r.player, card });
            self.lasting.sigils.caged.push((is, turn));
        }
    }

    /// The card at `r` breathed from the hand this turn.
    pub(super) fn caged(&self, r: CardRef) -> bool {
        r.loc == Location::Hand && !self.lasting.sigils.caged.is_empty() && self.tracked(r).is_some_and(|t| self.lasting.sigils.caged.contains(&(t, self.turn)))
    }

    // ---- What sigils count for the whole Duel ----

    /// The number the sigil at `at` has counted (Hidden Potential).
    pub(super) fn tally(&self, at: CardRef) -> i32 {
        self.card_at(at).and_then(|id| self.lasting.sigils.tallies.iter().find(|t| t.0 == at.player && t.1 == id)).map_or(0, |t| t.2)
    }

    pub(super) fn add_to_tally(&mut self, at: CardRef) {
        let Some(id) = self.card_at(at) else { return };
        let all = &mut self.lasting.sigils.tallies;
        match all.iter_mut().find(|t| t.0 == at.player && t.1 == id) {
            Some(t) => t.2 += 1,
            None => all.push((at.player, id, 1)),
        }
    }

    // ---- Tests ----

    /// The monster at `r` is equipped with a Warrior monster, by
    /// Dragonriders or otherwise.
    pub(super) fn equipped_with_warrior(&self, r: CardRef) -> bool {
        let warrior = |id: CardId| self.card(id).is_some_and(|c| c.is_monster() && c.race.as_deref().is_some_and(|t| t.eq_ignore_ascii_case("warrior")));
        r.loc == Location::Monster && self.equips_of(r).into_iter().any(|(id, _)| warrior(id))
    }

    /// `p`'s Dragon monsters can each hold 2 Normal Spell Cards (Second
    /// Stomach), or 1.
    pub(super) fn stomachs(&self, p: PlayerId) -> usize {
        if self.has_players_rule(p, players_rule::TWO_SWALLOWED) { 2 } else { 1 }
    }

    // ---- Unlocks ----

    /// What `p` did this Duel that can open a Duel Spirit (the names of
    /// `rogue::DEEDS`).
    pub fn spirit_deeds(&self, p: PlayerId) -> Vec<&'static str> {
        let [rode, swallowed] = self.lasting.sigils.deeds[p];
        [(rode, "warrior_rode_dragon"), (swallowed, "dragon_swallowed_spell")].into_iter().filter(|d| d.0).map(|d| d.1).collect()
    }
}
