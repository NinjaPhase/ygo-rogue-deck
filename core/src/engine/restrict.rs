//! What cards keep players and monsters from doing for a while (Chaos
//! Emperor Dragon's oath, Sasuke Samurai #2, Spatial Collapse), and what
//! they keep count of (cards banished together, Final Countdown).

use super::lasting::{Countdown, EventKind, Rolling};
use super::*;
use crate::script::load::decode;
use crate::script::op::{Op, rule};

/// The turns of a Final Countdown.
const COUNTDOWN_TURNS: u32 = 20;
/// The cards each player can have on the field under Spatial Collapse.
const FIELD_LIMIT: usize = 5;

impl Duel {
    /// `p` can't use the effect `e` of the card `id` at `source` now: an
    /// oath, a card's effect for the rest of the turn or the Duel, or Goblin
    /// of Greed. Summon procedures and upkeep aren't activated.
    pub(super) fn use_locked(&self, p: PlayerId, source: CardRef, id: CardId, e: &EffectDecl) -> bool {
        if e.maintenance || matches!(e.trigger, Trigger::Procedure | Trigger::LeftField) {
            return false;
        }
        let Some(card) = self.card(id) else { return false };
        let now = |l: &[(PlayerId, u32)]| l.contains(&(p, self.turn));
        if self.lasting.no_activations.iter().any(|&(q, t, _)| (q, t) == (p, self.turn)) {
            return true;
        }
        if if card.is_monster() { now(&self.lasting.no_monster_effects) } else { now(&self.lasting.no_spell_trap_use) } {
            return true;
        }
        // The card itself, not an effect of it face-up on the field.
        let activates_card = !card.is_monster() && !self.field_card(source).is_some_and(|f| f.position.is_face_up()) && matches!(source.loc, Location::Hand | Location::SpellTrap | Location::FieldZone);
        if activates_card && !self.lasting.forbidden_names.is_empty() {
            let name = self.name_key(id);
            if self.lasting.forbidden_names.iter().any(|(q, n)| *q == p && *n == name) {
                return true;
            }
        }
        !self.live_rules(rule::NO_DISCARD_COSTS).is_empty() && self.discards_as_cost(e, id)
    }

    /// The cost of `e` discards (Goblin of Greed).
    fn discards_as_cost(&self, e: &EffectDecl, id: CardId) -> bool {
        let Some(s) = self.db.script(id) else { return false };
        let Some(start) = s.effects.get(e.script.effect as usize).and_then(|e| e.activation) else { return false };
        let mut pos = start as usize;
        std::iter::from_fn(|| decode(&s.bytes, &mut pos).ok()).take_while(|i| i.op != Op::Ret).any(|i| i.op == Op::Discard)
    }

    /// `p` can't Set Spells or Traps for the rest of the turn (Judgment of
    /// the Pharaoh), or now (Cold Wave).
    pub(super) fn spell_trap_sets_locked(&self, p: PlayerId) -> bool {
        self.spell_traps_locked(p) || self.lasting.no_spell_trap_sets.contains(&(p, self.turn))
    }

    /// The cards `p` controls, Tokens among them.
    pub(super) fn field_count(&self, p: PlayerId) -> usize {
        let pl = &self.players[p];
        pl.monsters.iter().flatten().count() + pl.spell_traps.iter().flatten().count() + usize::from(pl.field_zone.is_some())
    }

    /// How many more cards `p` can have on the field (Spatial Collapse).
    /// Its own activation still on the chain doesn't count yet.
    pub(super) fn field_room(&self, p: PlayerId) -> usize {
        if !self.field_limited() {
            return usize::MAX;
        }
        FIELD_LIMIT.saturating_sub(self.field_count(p))
    }

    fn field_limited(&self) -> bool {
        self.live_rules(rule::FIVE_CARDS_EACH).iter().any(|&(at, _)| !self.chain.iter().any(|l| l.source == at && l.card_activation))
    }

    /// `p` has a Spell & Trap Zone to put a card in, within Spatial
    /// Collapse's limit; `field`: a Field Spell, which takes the place of
    /// the one there.
    pub(super) fn room_for_spell_trap(&self, p: PlayerId, field: bool) -> bool {
        let pl = &self.players[p];
        if field {
            return pl.field_zone.is_some() || self.field_room(p) > 0;
        }
        pl.free_spell_trap_zone().is_some() && self.field_room(p) > 0
    }

    /// More cards on a player's field than Spatial Collapse lets them have:
    /// they choose the ones that go to the GY.
    pub(super) fn check_field_limit(&mut self) {
        if self.is_over() || !self.chain.is_empty() || self.awaiting() || !self.field_limited() {
            return;
        }
        for p in [self.turn_player, opponent(self.turn_player)] {
            let over = self.field_count(p).saturating_sub(FIELD_LIMIT);
            if over == 0 {
                continue;
            }
            let source = self.live_rules(rule::FIVE_CARDS_EACH).first().and_then(|&(at, _)| self.card_at(at)).unwrap_or_default();
            let options: Vec<CardRef> = (0..MONSTER_ZONES)
                .map(|z| CardRef::monster(p, z))
                .chain((0..SPELL_TRAP_ZONES).map(|z| CardRef::spell_trap(p, z)))
                .chain(std::iter::once(CardRef::field_zone(p)))
                .filter(|&r| self.field_card(r).is_some())
                .collect();
            let cards = if over == 1 { "1 card".to_string() } else { format!("{over} cards") };
            self.lasting.choosing_excess = true;
            self.picking = Some(Picking { good: true, ..Picking::new(p, source, format!("Send {cards} you control to the GY"), options, over, over) });
            return;
        }
    }

    /// A card was picked for [`Self::check_field_limit`]: once all are, they
    /// go together.
    pub(super) fn excess_picked(&mut self, card: CardRef, ev: &mut Vec<Event>) {
        let Some(mut p) = self.picking.take() else { return };
        p.picked.push(card);
        if p.take(card) {
            self.picking = Some(p);
            return;
        }
        self.lasting.choosing_excess = false;
        self.lasting.batch += 1;
        for (r, moved, proper, owner) in self.take_all(&p.picked, ev) {
            self.put_in_grave(owner, moved, proper);
            ev.push(Event::SentToGrave { player: r.player, card: moved.id });
        }
    }

    /// The monster at `r` can be Tributed (Archfiend's Roar's can't).
    pub(super) fn can_be_tributed(&self, r: CardRef) -> bool {
        if r.loc != Location::Monster {
            return true;
        }
        if self.own_rule(r, rule::CANNOT_BE_TRIBUTED) {
            return false;
        }
        let Some(t) = self.tracked(r) else { return true };
        !self.lasting.no_tribute.contains(&t) && !self.lasting.no_tribute_turn.iter().any(|&(k, turn)| k == t && turn == self.turn)
    }

    /// [`Self::can_be_tributed`], and a Tribute Summon or Set may use it
    /// (not Fox Fire's, face-up).
    pub(super) fn can_be_tributed_for_summon(&self, r: CardRef) -> bool {
        self.can_be_tributed(r) && !self.own_rule(r, rule::NO_TRIBUTE_SUMMON)
    }

    /// The turn player has a face-up monster that must attack (Berserk
    /// Gorilla): they enter their Battle Phase if they can.
    pub(super) fn must_enter_battle(&self, p: PlayerId) -> bool {
        self.turn > 1 && !self.battle_phase_banned(p) && !self.live_rules(rule::MUST_ATTACK).is_empty() && (0..MONSTER_ZONES).any(|z| self.must_attack_rule(CardRef::monster(p, z)))
    }

    fn must_attack_rule(&self, r: CardRef) -> bool {
        self.field_card(r).is_some_and(|f| f.position == Position::FaceUpAttack) && self.rule_on(rule::MUST_ATTACK, r)
    }

    /// A monster of the turn player's must still attack this Battle Phase,
    /// and can.
    pub(super) fn attack_owed(&self) -> bool {
        !self.live_rules(rule::MUST_ATTACK).is_empty()
            && (0..MONSTER_ZONES).any(|z| {
                let r = CardRef::monster(self.turn_player, z);
                self.must_attack_rule(r) && self.field_card(r).is_some_and(|m| m.attacks_this_turn == 0) && self.may_attack(r) && !self.attack_targets(z).is_empty()
            })
    }

    /// A card was banished, now at `at`: remembered with those banished at
    /// the same time, and the face-up cards that answer it trigger once for
    /// them all (Soul Absorption).
    pub(super) fn note_banished(&mut self, at: CardRef) {
        let Some(t) = self.tracked(at) else { return };
        let turn = self.turn;
        self.lasting.banished_turn.retain(|&(_, u)| u == turn);
        self.lasting.banished_turn.push((t, turn));
        // Giant Rex: its own effect, in the banished zone.
        if let Some(id) = self.card_at(at) {
            self.spawn_trigger(at, id, Trigger::BanishedSelf, None);
        }
        if self.note_group(EventKind::Banished, 0, t) {
            for (r, id, _) in self.watchers(Trigger::CardsBanished) {
                self.spawn_trigger(r, id, Trigger::CardsBanished, Some(at));
            }
        }
    }

    /// `t` joins the cards the same thing happened to at once: whether it is
    /// the first of them.
    pub(super) fn note_group(&mut self, kind: EventKind, player: PlayerId, t: Tracked) -> bool {
        let batch = self.lasting.batch;
        match self.lasting.groups.iter_mut().find(|(b, k, p, _)| (*b, *k, *p) == (batch, kind, player)) {
            Some((_, _, _, cards)) => {
                cards.push(t);
                false
            }
            None => {
                self.lasting.groups.push((batch, kind, player, vec![t]));
                true
            }
        }
    }

    /// The cards the same thing happened to at once as to `t`, or none.
    pub(super) fn group_of(&self, t: Tracked) -> &[Tracked] {
        self.lasting.groups.iter().rev().find(|(_, _, _, c)| c.contains(&t)).map_or(&[], |(_, _, _, c)| c.as_slice())
    }

    /// A monster of `controller`'s went from the field to the GY, at `at`,
    /// destroyed: the face-up cards that answer it (Pandemonium, for each
    /// player), once for those destroyed together, and Quick Effects in the
    /// hand (Desrook Archfiend).
    pub(super) fn note_monster_destroyed(&mut self, at: CardRef, controller: PlayerId, battle: bool) {
        let (Some(t), Some(card)) = (self.tracked(at), self.card_at(at)) else { return };
        self.happenings.push(Happening::MonsterDestroyed { at, card, controller, battle, damage_step: self.lasting.in_damage_step });
        // Those destroyed together, by whose GY they are in.
        let owner = at.player;
        self.note_group(EventKind::Destroyed, owner, t);
        let batch = self.lasting.batch;
        for p in [self.turn_player, opponent(self.turn_player)] {
            // A face-up monster answers too (Firebird, Maji-Gire Panda).
            for r in (0..SPELL_TRAP_ZONES).map(|z| CardRef::spell_trap(p, z)).chain([CardRef::field_zone(p)]).chain((0..MONSTER_ZONES).map(|z| CardRef::monster(p, z))) {
                let Some(f) = self.field_card(r).filter(|f| f.position.is_face_up()) else { continue };
                let (id, is) = (f.card, f.tracked());
                if self.chain.iter().any(|l| l.source == r && l.card_activation) {
                    continue;
                }
                let due: Vec<(usize, EffectDecl)> = self
                    .card(id)
                    .map(|c| c.effects.iter().cloned().enumerate().filter(|(_, e)| e.trigger == Trigger::MonsterDestroyed && !(battle && e.not_by_battle)).collect())
                    .unwrap_or_default();
                for (k, e) in due {
                    // For either player's monsters, it is their owner's to
                    // use (Pandemonium).
                    let user = if players_for(e.whose, p).len() > 1 { owner } else { p };
                    let key = (is, k * 2 + user, batch);
                    if !players_for(e.whose, p).contains(&controller) || self.lasting.answered.contains(&key) {
                        continue;
                    }
                    // The first of them its conditions hold for.
                    if !self.script_conditions_hold(&e, user, Some(r), Some(at)) {
                        continue;
                    }
                    self.lasting.answered.retain(|&(_, _, b)| b == batch);
                    self.lasting.answered.push(key);
                    self.spawn_effect(user, r, id, k, Some(at));
                }
            }
        }
        // A Trigger Effect of a monster in the hand or Deck (Theinen the
        // Great Sphinx): only when no chain still waits below the effect that
        // destroyed them (it misses the timing), one copy for the event.
        if self.chain.is_empty() {
            for p in [self.turn_player, opponent(self.turn_player)] {
                for (loc, n) in [(Location::Hand, self.players[p].hand.len()), (Location::Deck, self.players[p].deck.len())] {
                    for i in 0..n {
                        let r = CardRef::new(p, loc, i);
                        let (Some(id), Some(is)) = (self.card_at(r), self.tracked(r)) else { continue };
                        let due: Vec<(usize, EffectDecl)> = self
                            .card(id)
                            .map(|c| {
                                c.effects
                                    .iter()
                                    .cloned()
                                    .enumerate()
                                    .filter(|(_, e)| e.trigger == Trigger::MonsterDestroyed && if loc == Location::Hand { e.from_hand } else { e.from_deck })
                                    .collect()
                            })
                            .unwrap_or_default();
                        for (k, e) in due {
                            let key = (is, k * 2 + p, batch);
                            if !players_for(e.whose, p).contains(&controller) || self.lasting.answered.contains(&key) {
                                continue;
                            }
                            if !self.script_conditions_hold(&e, p, Some(r), Some(at)) {
                                continue;
                            }
                            self.lasting.answered.retain(|&(_, _, b)| b == batch);
                            self.lasting.answered.push(key);
                            self.spawn_effect(p, r, id, k, Some(at));
                            return;
                        }
                    }
                }
            }
        }
    }

    /// The monster `t` was destroyed and sent to the GY: the Tokens tied to
    /// it are destroyed (Cloning).
    pub(super) fn destroy_tied(&mut self, t: Tracked, ev: &mut Vec<Event>) {
        let (tied, rest): (Vec<_>, Vec<_>) = std::mem::take(&mut self.lasting.along_with).into_iter().partition(|&(_, with)| with == t);
        self.lasting.along_with = rest;
        for (token, _) in tied {
            if let Some(r) = self.find(token).filter(|r| is_field(r.loc)) {
                self.destroy(r, false, ev);
            }
        }
    }

    /// The cards face-up on the field as the Spell Card `id` is activated
    /// (`Link::face_up`); none for anything else.
    pub(super) fn face_up_for(&self, id: CardId, card_activation: bool) -> Vec<Tracked> {
        if !card_activation || !self.card(id).is_some_and(|c| c.kind == CardKind::Spell) {
            return Vec::new();
        }
        (0..2)
            .flat_map(|p| (0..MONSTER_ZONES).map(move |z| CardRef::monster(p, z)).chain((0..SPELL_TRAP_ZONES).map(move |z| CardRef::spell_trap(p, z))).chain([CardRef::field_zone(p)]))
            .filter_map(|r| self.field_card(r).filter(|f| f.position.is_face_up()).map(|f| f.tracked()))
            .collect()
    }

    /// The Spell Card of `link` resolved: each card that counts them and was
    /// face-up as it was activated, and still is, gets a counter, with no
    /// chain (Tower of Babel, Legendary Flame Lord). Not a card whose own
    /// activation is still on the chain.
    pub(super) fn count_spell(&mut self, link: &Link) {
        let (by, source) = (link.player, link.source);
        for (at, _) in self.live_rules(rule::COUNTS_SPELLS) {
            if at == source || self.chain.iter().any(|l| l.source == at && l.card_activation) {
                continue;
            }
            // A Spell Counter (rule `spell-counters`), up to its maximum.
            let max = self.spell_counter_kind(at).map_or(0, |(m, _)| m);
            let Some(f) = self.field_card_mut(at).filter(|f| link.face_up.contains(&f.tracked())) else { continue };
            if max > 0 && f.spell_counters >= max {
                continue;
            }
            f.spell_counters += 1;
            let (t, id) = (f.tracked(), f.card);
            self.lasting.counted_for.retain(|&(u, _)| u != t);
            self.lasting.counted_for.push((t, by));
            self.spawn_trigger(at, id, Trigger::SpellCounted, None);
        }
    }

    /// The Spell Card of `link` finished resolving, its effect negated or
    /// not, but not its activation: the face-up monsters that answer it, for
    /// the player who activated it (Spirit of the Pot of Greed).
    pub(super) fn answer_spell_resolved(&mut self, link: &Link) {
        if !link.card_activation || self.lasting.unactivated.contains(&self.chain.len()) || !self.card(link.card).is_some_and(|c| c.kind == CardKind::Spell) {
            return;
        }
        // Where the Spell is now.
        let gone = |d: &Self| link.is.and_then(|t| d.find(t).or_else(|| (0..2).find_map(|p| d.players[p].graveyard.find_uid(t.uid).map(|i| CardRef::grave(p, i)))));
        for p in [self.turn_player, opponent(self.turn_player)] {
            // A face-up Spell or Trap answers too (Spell Absorption).
            for at in (0..MONSTER_ZONES).map(|z| CardRef::monster(p, z)).chain((0..SPELL_TRAP_ZONES).map(|z| CardRef::spell_trap(p, z))) {
                let Some(id) = self.field_card(at).filter(|f| f.position.is_face_up()).map(|f| f.card) else { continue };
                if !self.card(id).is_some_and(|c| c.effects.iter().any(|e| e.trigger == Trigger::SpellResolved)) {
                    continue;
                }
                if let Some(spell) = gone(self) {
                    self.spawn_trigger_for(link.player, at, id, Trigger::SpellResolved, Some(spell));
                }
            }
        }
    }

    /// A turn ends: each Final Countdown is a turn further, and its player
    /// wins after the 20th; both players' at once, a draw. Whether the Duel
    /// ended.
    pub(super) fn countdowns_pass(&mut self, ev: &mut Vec<Event>) -> bool {
        self.count_down(|_| true, ev)
    }

    /// The countdowns `which` holds for are a turn further.
    pub(super) fn count_down(&mut self, which: impl Fn(&Countdown) -> bool, ev: &mut Vec<Event>) -> bool {
        let mut won: Vec<PlayerId> = Vec::new();
        for c in self.lasting.countdowns.iter_mut().filter(|c| which(c)) {
            if c.turns >= COUNTDOWN_TURNS {
                won.push(c.player);
            }
            c.turns += 1;
        }
        won.dedup();
        let result = match won.as_slice() {
            [] => return false,
            [p] => DuelResult::Win { winner: *p, reason: WinReason::FinalCountdown },
            _ => DuelResult::Draw,
        };
        self.finish(result, ev);
        true
    }

    /// The turn each Final Countdown is on, by whose it is, for the UI.
    pub fn countdowns(&self) -> Vec<(PlayerId, u32)> {
        self.lasting.countdowns.iter().map(|c| (c.player, c.turns)).collect()
    }

    /// The die an "Archfiend" monster has rolled as the opponent's effect
    /// that targets it resolves: on its numbers the effect is negated, and
    /// its card destroyed. `None`: a player is asked whether to have it
    /// rolled again (Dice Re-Roll).
    pub(super) fn archfiend_roll(&mut self, link: &Link, ev: &mut Vec<Event>) -> Option<bool> {
        // No card negates a sigil's effect.
        if self.is_sigil(link.source) {
            return Some(false);
        }
        let kinds: [(u16, &[u8]); 3] = [(rule::ROLL_3, &[3]), (rule::ROLL_2_5, &[2, 5]), (rule::ROLL_1_3_6, &[1, 3, 6])];
        let costs = self.link_effect(link).map_or(0, |e| self.script_cost_picks(e, link.card, link.targets.len())).min(link.targets.len());
        let targets: Vec<CardRef> = link.targets[costs..].iter().filter_map(|&(_, _, t)| self.find(t)).filter(|r| r.loc == Location::Monster).collect();
        let mut rolls: Vec<(CardRef, &[u8])> = Vec::new();
        for (kind, hits) in kinds {
            for (at, pred) in self.live_rules(kind) {
                // A card the opponent controls, whatever it is.
                if at.player != link.player && targets.iter().any(|&r| self.script_pred_on(at, pred, r)) {
                    rolls.push((at, hits));
                }
            }
        }
        rolls.sort_by_key(|&(at, _)| (at.player, at.idx));
        // One die for each of them (Darkbishop Archfiend's besides the
        // monster's own), until one negates it.
        while let Some(&(at, hits)) = rolls.get(self.lasting.archfiend_rolls) {
            let card = self.card_at(at).unwrap_or_default();
            let result = self.rolls_kept(at.player, 1, ev)?.first().copied().unwrap_or(1);
            self.lasting.archfiend_rolls += 1;
            if hits.contains(&result) {
                self.lasting.archfiend_rolls = 0;
                ev.push(Event::Negated { player: link.player, card: link.card, by: Some(card) });
                if is_field(link.source.loc) && self.link_in_place(link) {
                    let before = self.effect_player.replace(at.player);
                    self.destroy(link.source, false, ev);
                    self.effect_player = before;
                }
                return Some(true);
            }
        }
        self.lasting.archfiend_rolls = 0;
        Some(false)
    }

    /// `n` dice rolled together for `me`'s effect, once no player wants them
    /// all rolled again (Dice Re-Roll); `None` while one is asked
    /// (`lasting.rolling`).
    pub(super) fn rolls_kept(&mut self, me: PlayerId, n: usize, ev: &mut Vec<Event>) -> Option<Vec<u8>> {
        let turn = self.turn;
        let mut roll = match self.lasting.rolling.take() {
            Some(r) => r,
            None => Rolling { results: self.roll_dice(me, n, ev), asked: None, answer: None, declined: Vec::new() },
        };
        if let Some(q) = roll.asked.take() {
            if roll.answer.take() == Some(true) {
                if let Some(k) = self.lasting.dice_redo.iter().position(|&(p, t)| (p, t) == (q, turn)) {
                    self.lasting.dice_redo.remove(k);
                }
                roll.results = self.roll_dice(me, n, ev);
            } else {
                roll.declined.push(q);
            }
        }
        let next = [self.turn_player, opponent(self.turn_player)].into_iter().find(|q| !roll.declined.contains(q) && self.lasting.dice_redo.contains(&(*q, turn)));
        let Some(q) = next else { return Some(roll.results) };
        roll.asked = Some(q);
        let shown: Vec<String> = roll.results.iter().map(|r| r.to_string()).collect();
        self.asking = Some((q, self.lasting.redo_card, format!("The die roll is {}. Negate it and roll again?", shown.join(" and "))));
        self.lasting.rolling = Some(roll);
        None
    }

    fn roll_dice(&mut self, me: PlayerId, n: usize, ev: &mut Vec<Event>) -> Vec<u8> {
        (0..n)
            .map(|_| {
                let result = rand::Rng::gen_range(&mut self.rng, 1..=6u8);
                ev.push(Event::DiceRolled { player: me, result });
                result
            })
            .collect()
    }
}
