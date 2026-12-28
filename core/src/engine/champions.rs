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

/// The cards the hidden achievements are about.
const COMMAND_KNIGHT: CardId = 10375182;
const MARAUDING_CAPTAIN: CardId = 2460565;
const TOON_DRAGON: CardId = 53183600;
const THOUSAND_DRAGON: CardId = 41462083;
const BABY_DRAGON: CardId = 88819587;
const TIME_WIZARD: CardId = 71625222;
const POLYMERIZATION: CardId = 24094653;
const CURSE_OF_DRAGON: CardId = 28279543;
const GAIA_THE_FIERCE_KNIGHT: CardId = 6368038;
/// "Red-Eyes Black Dragon", its Black Metal form and its Darkness form.
const RED_EYES: [CardId; 3] = [74677422, 64335804, 96561011];
const VAMPIRE_GENESIS: CardId = 22056710;
const VAMPIRE_BABY: CardId = 56387350;
const SKULL_SERVANT: CardId = 32274490;
const BLUE_EYES: CardId = 89631139;
const BLACK_DRAGONS_CHICK: CardId = 36262024;
const GAIA_THE_DRAGON_CHAMPION: CardId = 66889139;
const PUMPKING: CardId = 29155212;
const PUMPKIN_TOKEN: CardId = 190000062;

/// The original ATK of what "Vampire Baby" takes, and of what "Skull Servant"
/// destroys, at least; and the monsters raised for Back to Work.
const BABY_TAKES: i32 = 1500;
const SERVANT_FELLS: i32 = 3000;
const RAISES: u32 = 5;
/// How often the same Zombie comes back to unlock Pumpking.
const COMEBACKS: u32 = 3;
/// The Spell Counters removed in one Duel for Counter Spell.
const SPENT: u32 = 6;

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
        // From the GY, its actions say nothing of counters.
        if self.players[p].sigils.is_empty() || hand_idx >= crate::action::GRAVE_HAND {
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
        if self.summons_shut(p) || self.extra_locked(p) {
            return Vec::new();
        }
        let banned = self.prohibitions();
        let can = |&r: &CardRef| {
            r.loc == Location::Extra
                && self.card_at(r).is_some_and(|id| self.card(id).is_some_and(|c| c.is_extra_deck()) && !(banned && self.prohibited_name(id)) && !self.special_only(id) && !self.summon_barred(p, id) && self.takes(p, id, gone))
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
        let id = self.card_at(fusion).unwrap_or_default();
        if !self.take_seat(id, &[], ctx) {
            return false;
        }
        let Some(defense) = self.fusion_position(id, ctx) else { return false };
        ctx.picked.clear();
        ctx.pick_done = false;
        self.fuse(ctx.me, fusion, &[], false, defense, ctx.card, ctx.procedure, ev);
        true
    }

    /// `gaia_and_his_mount(cards)`: the cards, if they are a face-up "Curse of
    /// Dragon" of `p`'s and the "Gaia The Fierce Knight" that rides it; else
    /// none.
    pub(super) fn gaia_and_his_mount(&self, cards: &[CardRef], p: PlayerId) -> Vec<CardRef> {
        let &[a, b] = cards else { return Vec::new() };
        let pair = |dragon: CardRef, rider: CardRef| dragon.player == p && self.holds(dragon, CURSE_OF_DRAGON) && self.holds(rider, GAIA_THE_FIERCE_KNIGHT) && self.riders_of(dragon).contains(&rider);
        if pair(a, b) || pair(b, a) { cards.to_vec() } else { Vec::new() }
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

    // ---- Unlocks and achievements ----

    /// What `p` did this Duel that can open a Duel Spirit (the names of
    /// `rogue::DEEDS`) or earns an achievement (`rogue::HIDDEN`,
    /// `rogue::MASTERY`).
    pub fn spirit_deeds(&self, p: PlayerId) -> Vec<&'static str> {
        self.lasting.sigils.deeds[p].clone()
    }

    pub(super) fn deed(&mut self, p: PlayerId, deed: &'static str) {
        let done = &mut self.lasting.sigils.deeds[p];
        if !done.contains(&deed) {
            done.push(deed);
        }
    }

    /// The card at `r` is `card`, in any art and whoever rides it.
    pub(super) fn is_card(&self, r: CardRef, card: CardId) -> bool {
        self.holds(r, card) || self.card_at(r).is_some_and(|c| self.name_key(c) == self.name_key(card))
    }

    /// The monsters of `group` were Summoned (not negated).
    pub(super) fn note_summons(&mut self, group: &[(CardRef, CardId)]) {
        for &(r, _) in group {
            let Some(m) = self.field_card(r).filter(|m| m.position.is_face_up()) else { continue };
            let (p, by) = (r.player, m.summoned_by);
            if self.is_card(r, COMMAND_KNIGHT) && by.is_some_and(|b| self.name_key(b) == self.name_key(MARAUDING_CAPTAIN)) {
                self.deed(p, "captain_called_knight");
            }
            if self.is_card(r, RED_EYES[0]) && by.is_some_and(|b| self.name_key(b) == self.name_key(BLACK_DRAGONS_CHICK)) {
                self.deed(p, "chick_grew_up");
            }
            if self.is_card(r, GAIA_THE_DRAGON_CHAMPION) && by.is_some_and(|b| self.sigil_name(b) == Some("rider_and_mount")) {
                self.deed(p, "champion_entered");
            }
            if self.is_card(r, PUMPKING) && by.is_some_and(|b| self.sigil_name(b) == Some("haunted_patch")) {
                self.deed(p, "pumpking_rose");
            }
            if self.is_card(r, TOON_DRAGON) {
                self.deed(p, "toon_dragon_summoned");
            }
            if self.is_card(r, THOUSAND_DRAGON) && self.fused_from(r, &[BABY_DRAGON, TIME_WIZARD]) {
                self.deed(p, "thousand_dragon_fused");
            }
            // It comes only by banishing "Vampire Lord".
            if self.is_card(r, VAMPIRE_GENESIS) {
                self.deed(p, "vampire_genesis_summoned");
            }
            if by.is_some_and(|b| self.name_key(b) == self.name_key(VAMPIRE_BABY)) && self.original_atk_of(r) >= BABY_TAKES {
                self.deed(p, "vampire_baby_took");
            }
            for (i, id) in RED_EYES.into_iter().enumerate() {
                if self.is_card(r, id) {
                    self.lasting.sigils.red_eyes[p][i] = true;
                }
            }
            if self.lasting.sigils.red_eyes[p] == [true; 3] {
                self.deed(p, "red_eyes_reunion");
            }
        }
    }

    /// `p` Special Summoned `card` from `from`'s GY. It is the same one as
    /// before by its `uid`: another copy counts on its own.
    pub(super) fn note_raised(&mut self, p: PlayerId, from: PlayerId, card: Card) {
        self.lasting.sigils.raised[p] += 1;
        if self.lasting.sigils.raised[p] >= RAISES {
            self.deed(p, "raised_five");
        }
        if from != p || !self.card(card.id).is_some_and(|c| c.race.as_deref().is_some_and(|t| t.eq_ignore_ascii_case("zombie"))) {
            return;
        }
        let back = &mut self.lasting.sigils.comebacks;
        let i = back.iter().position(|b| (b.0, b.1) == (p, card.uid)).unwrap_or_else(|| {
            back.push((p, card.uid, 0));
            back.len() - 1
        });
        back[i].2 += 1;
        if back[i].2 >= COMEBACKS {
            self.deed(p, "zombie_rose_thrice");
        }
    }

    /// `p`'s card `by` sent `card` to the GY.
    pub(super) fn note_treat(&mut self, p: PlayerId, by: CardId, card: CardId) {
        if self.sigil_name(by) != Some("trick_or_treat") {
            return;
        }
        let Some(kind) = self.card(card).map(|c| c.kind) else { return };
        let i = match kind {
            CardKind::Monster => 0,
            CardKind::Spell => 1,
            CardKind::Trap => 2,
            _ => return,
        };
        self.lasting.sigils.treats[p][i] = true;
        if self.lasting.sigils.treats[p] == [true; 3] {
            self.deed(p, "trick_and_treat");
        }
    }

    /// The monster at `r` is destroyed by battle now.
    pub(super) fn note_felled(&mut self, r: CardRef) {
        if let Some(by) = self.battle_killer
            && by.player != r.player
            && self.is_card(by, SKULL_SERVANT)
            && self.original_atk_of(r) >= SERVANT_FELLS
        {
            self.deed(by.player, "servant_felled_a_giant");
        }
    }

    /// The monster at `by` just inflicted battle damage, as an attacker or
    /// attacked: did it win the Duel?
    pub(super) fn note_battle_win(&mut self, by: CardRef) {
        let p = by.player;
        if !matches!(self.result, Some(DuelResult::Win { winner, .. }) if winner == p) {
            return;
        }
        if (1..=3).contains(&self.level_of(by)) {
            self.deed(p, "small_one_won");
        }
        if self.is_card(by, SKULL_SERVANT) {
            self.deed(p, "servant_won");
        }
        if self.is_dragon(by) && self.equipped_with_warrior(by) {
            self.deed(p, "ridden_dragon_won");
        }
        if self.field_card(by).is_some_and(|m| m.raised_by == Some(p)) {
            self.deed(p, "theirs_won");
        }
    }

    /// `winner` just won: what they control.
    pub(super) fn note_winning_field(&mut self, winner: PlayerId) {
        if self.spirit(winner).is_none() {
            return;
        }
        let up: Vec<CardRef> = (0..MONSTER_ZONES).map(|z| CardRef::monster(winner, z)).filter(|&r| self.field_card(r).is_some_and(|m| m.position.is_face_up())).collect();
        if up.iter().filter(|&&r| self.races_of(r).iter().any(|t| t.eq_ignore_ascii_case("warrior"))).count() >= 5 {
            self.deed(winner, "five_warriors_won");
        }
        if up.iter().filter(|&&r| self.is_card(r, BLUE_EYES)).count() >= 3 {
            self.deed(winner, "three_blue_eyes_won");
        }
    }

    /// The effect resolving is a Spell Card's that Spelleater applied.
    fn spelleater_applies(&self) -> bool {
        self.lasting.sigils.applying.is_some_and(|g| self.sigil_name(g) == Some("spelleater"))
    }

    /// The effect of a card just inflicted damage to `p`.
    pub(super) fn note_burn_win(&mut self, p: PlayerId) {
        let by = opponent(p);
        if matches!(self.result, Some(DuelResult::Win { winner, .. }) if winner == by) && self.effect_player == Some(by) && self.spelleater_applies() {
            self.deed(by, "swallowed_spell_won");
        }
    }

    /// `p` Fusion Summoned the monster at `r` with the card `by`.
    pub(super) fn note_fused(&mut self, p: PlayerId, r: CardRef, by: CardId) {
        if self.name_key(by) == self.name_key(POLYMERIZATION) && self.is_card(r, GAIA_THE_DRAGON_CHAMPION) && self.spelleater_applies() {
            self.deed(p, "swallowed_fusion");
        }
    }

    /// `p` removed `n` Spell Counters.
    pub(super) fn note_counters(&mut self, p: PlayerId, n: u32) {
        self.lasting.sigils.counters_spent[p] += n;
        if self.lasting.sigils.counters_spent[p] >= SPENT {
            self.deed(p, "six_counters");
        }
    }

    /// The face-up "Pumpkin Tokens" `p` controls.
    pub fn pumpkins(&self, p: PlayerId) -> u32 {
        (0..MONSTER_ZONES).map(|z| CardRef::monster(p, z)).filter(|&r| self.is_card(r, PUMPKIN_TOKEN)).count() as u32
    }

    /// The attacking monster at `by` just inflicted battle damage, with a
    /// direct attack or not: did it win the Duel?
    pub(super) fn note_last_attack(&mut self, by: CardRef, direct: bool) {
        let p = by.player;
        if !matches!(self.result, Some(DuelResult::Win { winner, .. }) if winner == p) {
            return;
        }
        let Some((raised, clocked)) = self.field_card(by).map(|m| (m.raised_by, m.clocked_in)) else { return };
        if direct && raised == Some(p) {
            self.deed(p, "won_with_theirs");
        }
        if clocked == Some(p) && self.is_card(by, SKULL_SERVANT) {
            self.deed(p, "servant_overtime");
        }
    }

    /// The monster at `r` was Fusion Summoned with exactly `mats`.
    fn fused_from(&self, r: CardRef, mats: &[CardId]) -> bool {
        let Some((_, used)) = self.tracked(r).and_then(|t| self.fusion_mats.iter().rev().find(|(f, _)| *f == t)) else { return false };
        used.len() == mats.len() && mats.iter().all(|&m| used.iter().any(|&u| self.find(u).is_some_and(|at| self.is_card(at, m))))
    }

    /// Spell Card `spell` was equipped to the Dragon at `host` by Spelleater.
    pub(super) fn note_swallowed(&mut self, p: PlayerId, spell: CardId, host: CardRef) {
        if self.name_key(spell) == self.name_key(POLYMERIZATION) && self.is_card(host, CURSE_OF_DRAGON) {
            self.deed(p, "curse_ate_polymerization");
        }
    }

    /// Player `p` controls these face-up, each in a zone of its own.
    pub fn controls_all(&self, p: PlayerId, ids: &[CardId]) -> bool {
        ids.iter().all(|&id| (0..MONSTER_ZONES).map(|z| CardRef::monster(p, z)).any(|r| self.field_card(r).is_some_and(|m| m.position.is_face_up()) && self.is_card(r, id)))
    }

    /// Player `p` controls a face-up monster with their Duel Spirit's name.
    pub fn controls_own_spirit(&self, p: PlayerId) -> bool {
        self.spirit(p).is_some_and(|s| self.controls_all(p, &[s.card]))
    }

    /// `p`'s active groups (ids) and their Ranks now.
    pub fn active_groups(&self, p: PlayerId) -> Vec<(String, u32)> {
        (0..self.players[p].sigils.len())
            .map(|i| CardRef::sigil(p, i))
            .filter_map(|r| Some((self.sigil_card(r)?.id.clone(), self.rank_at(r))))
            .filter(|g| g.1 > 0)
            .collect()
    }
}
