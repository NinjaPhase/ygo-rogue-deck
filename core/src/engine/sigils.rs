//! Sigils' and curses' triggered effects: hearing what happens
//! (`Trigger::Event`), their limits, answering an activation, and the order
//! effects that trigger at the same time go on the chain in (rules
//! `sigil-...`, CARD_INTERPRETATIONS.md section 14).

use super::*;
use crate::effects::Continuous;
use crate::script::op::{event, players_rule, rule, summon};

/// What an event was, besides the card it happened to: `$event.by` and
/// `$event.amount` of a sigil's effect.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct News {
    pub(super) by: Option<Tracked>,
    pub(super) amount: i32,
    /// The DEF of the monster destroyed (`amount` is its ATK).
    pub(super) def: i32,
    /// The step that destroyed the monster (`lasting.batch`): those of one
    /// step were destroyed together.
    pub(super) batch: u32,
    /// Monsters Summoned at the same time: which of `SigilState::summons`,
    /// from 1 (0: none).
    pub(super) summon: usize,
}

impl News {
    pub(super) fn by(by: Option<Tracked>) -> News {
        News { by, ..News::default() }
    }

    pub(super) fn amount(amount: i32) -> News {
        News { amount, ..News::default() }
    }
}

/// How a sigil or curse works, as it last did ([`Duel::sigil_use`]).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum SigilManner {
    /// When something happens, or its player says so.
    #[default]
    Answer,
    /// As a phase starts, turn after turn, or as the Duel does.
    Routine,
    /// Once per Duel.
    Once,
}

/// What a sigil or curse last did, for showing it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SigilUse {
    pub manner: SigilManner,
    /// It does nothing more in this Duel.
    pub spent: bool,
}

/// What the engine keeps for them.
#[derive(Debug, Clone, Default)]
pub(super) struct SigilState {
    /// The effects with a limit that were used: which sigil, which effect,
    /// in which turn.
    uses: Vec<(crate::pile::Uid, usize, u32)>,
    /// Sigils' effects for a monster that left its Monster Zone, till it is
    /// known where it went: one that is on the field again didn't leave it.
    left: Vec<(crate::pile::Uid, Vec<Todo>)>,
    /// How monsters just Special Summoned were (`summon::RITUAL`,
    /// `summon::FUSION`).
    pub(super) how: Vec<(crate::pile::Uid, u16)>,
    /// Sigils' effects answering the last links, still to go on the chain;
    /// `answering` till they all did.
    answers: Vec<Pending>,
    pub(super) answering: bool,
    /// One of them uses no chain and resolves now, before the chain goes on
    /// (Agents of Heaven): what waited before it.
    pub(super) apart: Option<std::collections::VecDeque<Todo>>,
    /// What came of it (the Summon's windows, what triggered): it waits for
    /// the chain to be done.
    pub(super) after_chain: std::collections::VecDeque<Todo>,
    /// The monsters Summoned at the same time, for each Summon this turn a
    /// sigil heard (`$event.cards`).
    pub(super) summons: Vec<Vec<Tracked>>,
    /// The Normal Summons and Sets each player used in which turn.
    pub(super) normal_uses: [(u32, i32); 2],
    /// The names of the monsters destroyed, in which step and whose.
    pub(super) destroyed: Vec<(u32, PlayerId, CardId)>,
    /// The links already heard.
    heard: usize,
    /// The effects a player picks the next one of for the chain: their
    /// places in what waits.
    pub(super) ordering: Option<Vec<usize>>,
    /// A cost is being paid: what goes to the GY for it isn't sent by a
    /// card's effect.
    pub(super) paying: bool,
    /// What each sigil had its player declare as the Duel started
    /// (`declared()`, `declared_second()`), kept for the whole Duel.
    declared: Vec<(crate::pile::Uid, [Option<u16>; 2])>,
    /// What each Doomsday Clock counts.
    pub(super) clocks: Vec<(crate::pile::Uid, super::sigil_damage::Clock)>,
    /// A Retribution Ward is inflicting what it took off: no Ward cuts that.
    pub(super) reflecting: bool,
    /// What the Jammers ask for the last link is paid: its own cost is next.
    pub(super) extra_paid: bool,
    /// The card whose effect gives the LP being gained.
    pub(super) lp_from: Option<CardRef>,
    /// How many Standby Phases each player has had this Duel.
    pub(super) standbys: [u32; 2],
    /// The last turn each player tossed or rolled again for Let's Go
    /// Gambling.
    pub(super) gambled: [Option<u32>; 2],
    /// Each player's Ritual Summons this Duel.
    pub(super) rituals: [u32; 2],
    /// How many cards would have gone to a GY this Duel (The Third Gate).
    to_graves: u32,
    /// The limited effect that kept a card from being destroyed, in which
    /// step: it keeps the others destroyed together with it too.
    pub(super) spared: Option<(u32, CardRef, usize)>,
    /// A Normal Summon waits for the position its player chooses, and what
    /// they chose (Anime Rule #1).
    pub(super) positioned: Option<Action>,
    pub(super) in_defense: bool,
    pub(super) position_chosen: bool,
    /// The battle damage each player took, in which turn.
    pub(super) battle_damage: [(u32, i32); 2],
    /// The turn's fallen monster, for each Undying Legion.
    fallen: Vec<(crate::pile::Uid, u32, Tracked)>,
    /// The face-up monsters that left the field with Equip Spells on them
    /// (whose, the monster, the Spells), the last step's still to be heard.
    equips_lost: Vec<(PlayerId, Tracked, Vec<Tracked>)>,
    equips_heard: usize,
    /// The names each player can't activate cards or effects of any more.
    name_locks: Vec<(PlayerId, String)>,
    /// The Spell Counters on each player's Duel Spirit.
    pub(super) spirit_counters: [u32; 2],
    /// Ley Line: the link whose player says how many of the Spell Counters
    /// its cost removes come from their Duel Spirit, and the answer.
    pub(super) from_spirit_link: Option<usize>,
    pub(super) from_spirit: Option<u32>,
    /// The coins each player paid this Duel.
    pub(super) coins_paid: [u32; 2],
    /// The coins sigils give their player if they win the Duel, by the
    /// sigil's id.
    pub(super) coins_if_won: Vec<(PlayerId, String, u32)>,
    /// The first Spell Card each player activated, in which turn.
    pub(super) first_spells: [Option<(u32, Option<Tracked>)>; 2],
    /// The Equip Cards on their way from the field, and who controlled each.
    pub(super) leaving_equips: Vec<(crate::pile::Uid, PlayerId)>,
    /// The zones Narrow Gate closes now.
    pub(super) gate: u8,
    /// The Normal Spells that resolved and wait on the field for Spelleater,
    /// and what asks about the last one.
    pub(super) held: Vec<Tracked>,
    /// The Dragon the monster being Ritual or Fusion Summoned rides instead
    /// (Gaia the Dragon Champion's Warriors).
    pub(super) seat: Option<CardRef>,
    pub(super) swallowing: Vec<Todo>,
    /// The monster being taken off the field was destroyed (Dragonriders'
    /// Rank III).
    pub(super) mount_destroyed: bool,
    /// Spelleater's effect that applies one is being used.
    pub(super) spitting: Option<super::spelleater::Spitting>,
    /// The group whose effect applies the Spell Card's that is resolving.
    pub(super) applying: Option<CardId>,
    /// The zones the Dragon groups closed for a while.
    pub(super) closed: Vec<super::dragons::ClosedZone>,
    /// The monster that attacked and used Breath's effect in the same turn,
    /// for each player's Second Wind.
    pub(super) second_wind: [Option<(u32, crate::pile::Uid)>; 2],
    /// The monsters in a hand that breathed, and in which turn (Caged Fury).
    pub(super) caged: Vec<(Tracked, u32)>,
    /// The last monster Tribute Summoned by removing Spell Counters from a
    /// Duel Spirit.
    pub(super) summoned_by_counters: Option<Tracked>,
    /// What sigils counted (`add_to_tally()`), by whose and which.
    pub(super) tallies: Vec<(PlayerId, CardId, i32)>,
    /// What each player did this Duel that can open a Duel Spirit or earns a
    /// hidden achievement (`Duel::spirit_deeds`), and the "Red-Eyes" they
    /// Summoned (Black, Black Metal, Darkness).
    pub(super) deeds: [Vec<&'static str>; 2],
    pub(super) red_eyes: [[bool; 3]; 2],
    /// How many monsters each player Special Summoned from a GY, and whether
    /// Trick or Treat sent them a Monster, a Spell and a Trap Card.
    pub(super) raised: [u32; 2],
    /// How often each player Special Summoned each Zombie from their GY.
    pub(super) comebacks: Vec<(PlayerId, crate::pile::Uid, u32)>,
    pub(super) treats: [[bool; 3]; 2],
    /// The Spell Counters each player removed.
    pub(super) counters_spent: [u32; 2],
    /// How often a sigil kept LP that became 0 from ending the Duel.
    pub(super) saves: u32,
}

impl Duel {
    /// Whether the card at `r` is a sigil or curse, which no card's
    /// protection stops (rule `sigils-are-not-cards`).
    pub(super) fn is_sigil(&self, r: CardRef) -> bool {
        r.loc == Location::Sigil
    }

    /// What the script of the sigil or curse `id` says it does (its
    /// effects' labels).
    pub fn sigil_label(&self, id: CardId) -> Option<String> {
        Some(self.db.script(id)?.effects.iter().filter_map(|e| e.label.as_deref()).collect::<Vec<_>>().join(" "))
    }

    /// The effect resolving is a sigil's or curse's.
    pub(super) fn sigil_resolving(&self) -> bool {
        self.lasting.effect_card.and_then(|id| self.card(id)).is_some_and(|c| c.kind == CardKind::Sigil)
    }

    /// The effect resolving is one of a sigil that adds to LP gained
    /// (`lp_gained(..., except = echoes)`), whichever of its effects it is
    /// (rule `healing-echo-and-vampires-feast`).
    fn echo_resolving(&self) -> bool {
        self.echoes(event::LP_GAINED, 1)
    }

    /// ... or to effect damage inflicted (`took_effect_damage(..., except =
    /// echoes)`: rule `damage-echo-and-scorched-hourglass`).
    pub(super) fn damage_echo_resolving(&self) -> bool {
        self.echoes(event::EFFECT_DAMAGE, 2)
    }

    fn echoes(&self, event: u16, except: u16) -> bool {
        self.lasting.effect_card.and_then(|id| self.card(id)).is_some_and(|c| c.effects.iter().any(|e| e.trigger == Trigger::Event && e.event == event && e.event_kinds & except != 0))
    }

    /// The effect `effect` of the sigil at `source` is used up: this turn
    /// (`once_per_turn`, `twice_per_turn`) or this Duel (`once_per_duel`),
    /// by this copy; `..._by_name`, by any copy its player has (rule
    /// `sigil-copies-that-share`).
    pub(super) fn sigil_used(&self, source: CardRef, effect: usize) -> bool {
        let Some(id) = self.card_at(source) else { return false };
        let Some(e) = self.card(id).and_then(|c| c.effects.get(effect)) else { return false };
        if e.once_per_turn_by_name || e.once_per_duel_by_name {
            let used = if e.once_per_turn_by_name { &self.used_this_turn } else { &self.used_this_duel };
            return used.contains(&(source.player, self.name_key(id), effect as u16));
        }
        let Some(uid) = self.tracked(source).map(|t| t.uid) else { return false };
        let most = match () {
            _ if e.once_per_turn || e.once_per_duel => 1,
            _ if e.twice_per_turn => 2,
            _ => return false,
        };
        self.lasting.sigils.uses.iter().filter(|&&(u, k, turn)| u == uid && k == effect && (e.once_per_duel || turn == self.turn)).count() >= most
    }

    /// How the sigil or curse `card` (its id in this Duel) worked when it
    /// last did. `None`: it hasn't.
    pub fn sigil_use(&self, card: CardId) -> Option<SigilUse> {
        let source = (0..2).find_map(|p| (0..self.players[p].sigils.len()).map(|i| CardRef::sigil(p, i)).find(|&r| self.holds(r, card)))?;
        let uid = self.tracked(source)?.uid;
        let &(_, last, _) = self.lasting.sigils.uses.iter().rev().find(|u| u.0 == uid)?;
        let effects = &self.card(card)?.effects;
        let once = |e: &EffectDecl| e.once_per_duel || e.once_per_duel_by_name;
        let e = effects.get(last)?;
        let manner = match e.trigger {
            _ if once(e) => SigilManner::Once,
            Trigger::Standby | Trigger::DrawPhase | Trigger::NormalDraw | Trigger::EndPhase => SigilManner::Routine,
            Trigger::Event if e.event == event::DUEL_START => SigilManner::Routine,
            _ => SigilManner::Answer,
        };
        let spent = effects.iter().enumerate().all(|(k, e)| once(e) && e.continuous.is_empty() && self.sigil_used(source, k));
        Some(SigilUse { manner, spent })
    }

    pub(super) fn use_sigil(&mut self, source: CardRef, effect: usize) {
        if let Some(uid) = self.tracked(source).map(|t| t.uid).filter(|_| self.is_sigil(source)) {
            self.lasting.sigils.uses.push((uid, effect, self.turn));
        }
    }

    /// The sigil at `source` didn't do what it last started to, after all.
    pub(super) fn unuse_sigil(&mut self, source: CardRef) {
        let Some(uid) = self.tracked(source).map(|t| t.uid) else { return };
        let uses = &mut self.lasting.sigils.uses;
        if let Some(i) = uses.iter().rposition(|u| u.0 == uid) {
            uses.remove(i);
        }
    }

    /// The first turn's Draw Phase starts: the sigils that do something as
    /// the Duel starts, the turn player's first.
    pub(super) fn sigils_start_duel(&mut self) {
        for p in [self.turn_player, opponent(self.turn_player)] {
            let found = self.sigils_answering(event::DUEL_START, p, 0, None, News::default());
            self.spawned.extend(found);
        }
    }

    /// The sigil at `r` keeps what its player declared: its second
    /// declaration, or its first.
    pub(super) fn sigil_declares(&mut self, r: CardRef, second: bool, value: u16) {
        let Some(uid) = self.tracked(r).map(|t| t.uid).filter(|_| self.is_sigil(r)) else { return };
        let kept = &mut self.lasting.sigils.declared;
        let i = kept.iter().position(|(u, _)| *u == uid).unwrap_or_else(|| {
            kept.push((uid, [None; 2]));
            kept.len() - 1
        });
        kept[i].1[usize::from(second)] = Some(value);
    }

    /// What the sigil at `r` had declared, and which of the declarations
    /// that was, the later the higher.
    pub(super) fn sigil_declared(&self, r: CardRef, second: bool) -> Option<(usize, u16)> {
        let uid = self.tracked(r)?.uid;
        let (i, (_, kept)) = self.lasting.sigils.declared.iter().enumerate().find(|(_, (u, _))| *u == uid)?;
        Some((i, kept[usize::from(second)]?))
    }

    /// What the card at `r` keeps of its declarations (`declared()`, or
    /// `declared_second()`).
    pub(super) fn kept_declaration(&self, r: CardRef, second: bool) -> Option<u16> {
        if self.is_sigil(r) {
            return self.sigil_declared(r, second).map(|(_, d)| d);
        }
        self.field_card(r).and_then(|f| if second { f.declared_second } else { f.declared })
    }

    /// The effects of sigils that answer `event`, which happened to `whose`
    /// (to their `card`), their conditions checked now: the turn player's,
    /// then the other's. `kinds` says more about it (`op::event`).
    pub(super) fn sigils_answering(&self, event: u16, whose: PlayerId, kinds: u16, card: Option<CardRef>, news: News) -> Vec<Todo> {
        let mut out = Vec::new();
        for p in [self.turn_player, opponent(self.turn_player)] {
            for i in 0..self.players[p].sigils.len() {
                let source = CardRef::sigil(p, i);
                let Some((id, data)) = self.card_at(source).and_then(|id| Some((id, self.card(id)?))) else { continue };
                for (effect, e) in data.effects.iter().enumerate() {
                    // A GY that a sigil uses as its player's (Vampire Lord),
                    // and by whom.
                    let (whose, kinds) = if event == event::BANISHED_FROM_GRAVEYARD && self.sigil_graveyard(p) != p { (opponent(whose), kinds ^ 1) } else { (whose, kinds) };
                    if e.trigger != Trigger::Event || e.event != event || !players_for(e.whose, p).contains(&whose) {
                        continue;
                    }
                    let fits = match event {
                        // Any of these kinds.
                        event::SUMMONED => e.event_kinds & kinds != 0,
                        event::MONSTER_DESTROYED => e.event_kinds & kinds & !event::TOGETHER != 0,
                        // Not from Healing Echo or Vampire's Feast: they
                        // would answer each other forever.
                        event::LP_GAINED => e.event_kinds == 0 || !self.echo_resolving(),
                        event::BATTLE_DAMAGE => true,
                        // All it asks for.
                        _ => e.event_kinds & !event::TOGETHER & !kinds == 0,
                    };
                    if !fits || self.sigil_used(source, effect) || !self.script_conditions_for(e, p, Some(source), card, news) {
                        continue;
                    }
                    let c = Pending {
                        player: p,
                        source,
                        card: id,
                        trigger: Trigger::Event,
                        trigger_card: card,
                        is: self.tracked(source),
                        trigger_id: card.and_then(|r| self.tracked(r)),
                        effect,
                        news,
                        order: 0,
                    };
                    out.push(if e.maintenance { Todo::Unchained(c) } else { Todo::Effect(c) });
                }
            }
        }
        out
    }

    /// These effects trigger. One without a chain goes first, so the others
    /// stay together.
    pub(super) fn sigils_trigger(&mut self, found: Vec<Todo>) {
        for t in found {
            match t {
                Todo::Unchained(_) => self.spawned.insert(0, t),
                t => self.spawned.push(t),
            }
        }
    }

    /// [`Self::sigils_trigger`], the card it happened to being at `at` now
    /// (it was destroyed).
    pub(super) fn sigils_trigger_at(&mut self, mut found: Vec<Todo>, at: Option<CardRef>) {
        let id = at.and_then(|r| self.tracked(r));
        for t in &mut found {
            if let Todo::Effect(c) | Todo::Unchained(c) = t {
                (c.trigger_card, c.trigger_id) = (at, id);
            }
        }
        // `together = true`: once for the monsters one step destroyed.
        found.retain(|t| {
            let (Todo::Effect(c) | Todo::Unchained(c)) = t else { return true };
            let (is, effect, news) = (c.is, c.effect, c.news);
            let together = self.card(c.card).and_then(|d| d.effects.get(c.effect)).is_some_and(|e| matches!(e.event, event::MONSTER_DESTROYED | event::DESTROYED_TO_GRAVEYARD) && e.event_kinds & event::TOGETHER != 0);
            if !together {
                return true;
            }
            // Their ATK add up (Anime Rule #2).
            for s in &mut self.spawned {
                if let Todo::Effect(w) | Todo::Unchained(w) = s
                    && (w.is, w.effect, w.news.batch) == (is, effect, news.batch)
                {
                    w.news.amount += news.amount & !1; // each halved on its own
                    return false;
                }
            }
            true
        });
        self.sigils_trigger(found);
    }

    /// A card would go to a GY: whether a sigil has it banished instead
    /// (The Third Gate: one count, whoever has it and however many).
    pub(super) fn banished_by_count(&mut self, player: PlayerId, card: CardId) -> bool {
        let Some((of, at)) = self.counts_to() else { return false };
        self.lasting.sigils.to_graves += 1;
        let n = (self.lasting.sigils.to_graves - 1) % of + 1;
        if let Some(by) = self.card_at(at) {
            self.counted.push(Event::Counted { player, card, by, n, of });
        }
        n == of
    }

    /// The Third Gate: how many cards it counts to, and where it is.
    fn counts_to(&self) -> Option<(u32, CardRef)> {
        let counts = |p| {
            self.sigil_effects(p).filter_map(|(at, c)| match *c {
                Continuous::PlayersRule { kind: players_rule::BANISHES_EVERY, n } => Some((n.max(1) as u32, at)),
                _ => None,
            })
        };
        (0..2).flat_map(counts).min_by_key(|c| c.0)
    }

    /// The Third Gate's count: how many of how many cards, and whose sigil
    /// it is. `None`: neither player has it.
    pub fn grave_count(&self) -> Option<(u32, u32, PlayerId)> {
        self.counts_to().map(|(of, at)| (self.lasting.sigils.to_graves % of, of, at.player))
    }

    /// A sigil's `cannot_be_destroyed_by_effects` with a `limit:` keeps the
    /// card at `r`, and every other it holds for destroyed in the same step
    /// (Harpie Lady Sisters' Nest).
    pub(super) fn spared_by_limited(&mut self, r: CardRef) -> bool {
        let batch = self.lasting.batch;
        if let Some((_, at, effect)) = self.lasting.sigils.spared.filter(|s| s.0 == batch)
            && let Some(e) = self.card_at(at).and_then(|id| self.card(id)).and_then(|c| c.effects.get(effect))
            && e.continuous.iter().any(|c| matches!(*c, Continuous::Rule { kind: rule::EFFECT_DESTROY_PROOF, pred } if self.script_pred_on(at, pred, r)))
        {
            return true;
        }
        if self.tracked(r).is_some_and(|t| self.lasting.exposed.contains(&t.uid)) {
            return false;
        }
        let Some((at, effect)) = self.sigil_rule_at(rule::EFFECT_DESTROY_PROOF, r) else { return false };
        self.lasting.sigils.spared = Some((batch, at, effect));
        self.use_sigil_rule(rule::EFFECT_DESTROY_PROOF, r)
    }

    /// `p` Normal Summons (`a`): if a sigil lets them choose the position,
    /// they are asked, and the Summon waits (Anime Rule #1).
    pub(super) fn asks_summon_position(&mut self, a: &Action, p: PlayerId) -> bool {
        let Action::NormalSummon { hand_idx, .. } = *a else { return false };
        if std::mem::take(&mut self.lasting.sigils.position_chosen) || self.no_defense_summons(p) {
            return false;
        }
        let Some(at) = self.sigil_effects(p).find(|(_, c)| matches!(c, Continuous::PlayersRule { kind: players_rule::NORMAL_IN_DEFENSE, .. })).map(|(at, _)| at) else { return false };
        let (Some(sigil), Some(monster)) = (self.card_at(at), self.card_at(crate::action::summon_ref(p, hand_idx))) else { return false };
        self.lasting.sigils.positioned = Some(a.clone());
        self.choosing_position = Some((p, sigil, monster));
        true
    }

    /// The sigil at `at` keeps the first of `cards` that is in its player's
    /// GY as the turn's fallen one.
    pub(super) fn remember_fallen(&mut self, at: CardRef, cards: &[CardRef]) {
        let turn = self.turn;
        let Some(uid) = self.tracked(at).map(|t| t.uid) else { return };
        if self.lasting.sigils.fallen.iter().any(|f| f.0 == uid && f.1 == turn) {
            return;
        }
        if let Some(t) = cards.iter().find(|r| r.loc == Location::Grave && r.player == at.player).and_then(|&r| self.tracked(r)) {
            self.lasting.sigils.fallen.retain(|f| f.1 == turn);
            self.lasting.sigils.fallen.push((uid, turn, t));
        }
    }

    pub(super) fn fallen(&self, at: CardRef) -> Vec<CardRef> {
        let Some(uid) = self.tracked(at).map(|t| t.uid) else { return Vec::new() };
        let kept = self.lasting.sigils.fallen.iter().filter(|f| f.0 == uid && f.1 == self.turn);
        kept.filter_map(|f| self.find(f.2)).filter(|r| r.loc == Location::Grave).collect()
    }

    /// `p` can't activate cards or effects with the names the cards at
    /// `cards` have now, for the rest of the Duel (Royal Guard).
    pub(super) fn lock_names(&mut self, p: PlayerId, cards: &[CardRef]) {
        for id in cards.iter().flat_map(|&r| self.names_of(r)).collect::<Vec<_>>() {
            let key = self.name_key(id);
            self.lasting.sigils.name_locks.push((p, key.to_string()));
        }
    }

    pub(super) fn name_locked(&self, p: PlayerId, r: CardRef) -> bool {
        let locks = &self.lasting.sigils.name_locks;
        !locks.is_empty() && !self.is_sigil(r) && self.names_of(r).into_iter().any(|id| {
            let key = self.name_key(id).to_string();
            locks.iter().any(|(q, n)| *q == p && *n == key)
        })
    }

    /// The monster at `r` is about to be destroyed: the names it goes by,
    /// for `other_name_than_destroyed`.
    pub(super) fn note_destroyed_names(&mut self, r: CardRef) {
        if self.players.iter().all(|p| p.sigils.is_empty()) {
            return;
        }
        let batch = self.lasting.batch;
        let mut names = self.names_of(r);
        names.extend(self.card_at(r).map(|id| self.db.alt_art(id)));
        self.lasting.sigils.destroyed.extend(names.into_iter().map(|n| (batch, r.player, n)));
    }

    /// The card at `r` has none of the names of `p`'s monsters destroyed in
    /// the step `batch`.
    pub(super) fn other_name_than_destroyed(&self, r: CardRef, p: PlayerId, batch: u32) -> bool {
        let names = self.names_of(r);
        !self.lasting.sigils.destroyed.iter().any(|&(b, q, n)| b == batch && q == p && names.contains(&n))
    }

    /// `event` happened: the sigils that answer it trigger.
    pub(super) fn sigils_hear(&mut self, event: u16, whose: PlayerId, kinds: u16, card: Option<CardRef>, news: News) {
        let found = self.sigils_answering(event, whose, kinds, card, news);
        self.sigils_trigger(found);
    }

    /// `player` drew the card at `at`: once for cards drawn together, with
    /// how many.
    pub(super) fn sigils_hear_draw(&mut self, player: PlayerId, at: CardRef, in_draw_phase: bool) {
        // The opening hand isn't drawn in the Duel.
        if self.turn == 0 {
            return;
        }
        let kinds = if !in_draw_phase { 1 } else if player == self.turn_player { 2 } else { 0 };
        let mut found = self.sigils_answering(event::DREW, player, kinds, Some(at), News::amount(1));
        // Every sigil's `$event.card` is one of the cards that player drew.
        let same = |a: &Pending, b: &Pending| a.is == b.is && a.effect == b.effect && a.trigger_card.map(|r| r.player) == b.trigger_card.map(|r| r.player);
        found.retain(|t| {
            let (Todo::Effect(c) | Todo::Unchained(c)) = t else { return true };
            for s in &mut self.spawned {
                if let Todo::Effect(w) | Todo::Unchained(w) = s
                    && same(w, c)
                {
                    w.news.amount += 1;
                    return false;
                }
            }
            true
        });
        self.sigils_trigger(found);
    }

    /// Monsters were summoned at the same time: once for each effect, for
    /// the first of them it answers. `bits`: how (`op::summon`).
    /// `answered`: whether effects can answer it; if not (the Egyptian Gods),
    /// only those with no chain apply (Seal of the Sun).
    pub(super) fn sigils_hear_summon(&mut self, group: &[(CardRef, CardId)], bits: u16, answered: bool) {
        if self.players.iter().all(|p| p.sigils.is_empty()) {
            self.lasting.sigils.how.clear();
            return;
        }
        let together = group.iter().filter_map(|&(r, _)| self.tracked(r)).collect();
        self.lasting.sigils.summons.push(together);
        let news = News { summon: self.lasting.sigils.summons.len(), ..News::default() };
        let mut all: Vec<Todo> = Vec::new();
        for &(r, _) in group {
            let uid = self.tracked(r).map(|t| t.uid);
            let how = self.lasting.sigils.how.iter().filter(|(u, _)| Some(*u) == uid).fold(0, |a, (_, b)| a | b);
            let tribute = if bits & summon::NORMAL != 0 && self.field_card(r).is_some_and(|m| m.tributes > 0) { summon::TRIBUTE } else { 0 };
            for t in self.sigils_answering(event::SUMMONED, r.player, bits | how | tribute, Some(r), news) {
                let key = |t: &Todo| if let Todo::Effect(c) | Todo::Unchained(c) = t { Some((c.is, c.effect)) } else { None };
                if !all.iter().any(|a| key(a) == key(&t)) {
                    all.push(t);
                }
            }
        }
        self.lasting.sigils.how.clear();
        all.retain(|t| answered || matches!(t, Todo::Unchained(_)));
        self.sigils_trigger(all);
    }

    /// The monster at `r` is about to leave its Monster Zone.
    pub(super) fn sigils_hear_leaving(&mut self, r: CardRef) {
        if !self.no_sigils() && self.field_card(r).is_some_and(|m| m.position.is_face_up()) {
            let spells: Vec<Tracked> = self.equips_of(r).into_iter().filter(|(id, _)| self.card(*id).is_some_and(|c| c.kind == CardKind::Spell)).filter_map(|(_, at)| self.tracked(at)).collect();
            if let Some(t) = self.tracked(r).filter(|_| !spells.is_empty()) {
                self.lasting.sigils.equips_lost.push((r.player, t, spells));
            }
        }
        // Which monster it was (Oblivion Fusion Destruction).
        let found = self.sigils_answering(event::MONSTER_LEFT_FIELD, r.player, 0, Some(r), News::by(self.tracked(r)));
        self.sigils_hear_left(r, found);
    }

    /// `found` is heard if the card at `r` has left the field once the step
    /// is done.
    pub(super) fn sigils_hear_left(&mut self, r: CardRef, found: Vec<Todo>) {
        if let Some(uid) = self.tracked(r).map(|t| t.uid).filter(|_| !found.is_empty()) {
            self.lasting.sigils.left.push((uid, found));
        }
    }

    /// The step is done: those that did leave the field.
    pub(super) fn sigils_left_field(&mut self) {
        for (uid, found) in std::mem::take(&mut self.lasting.sigils.left) {
            if (0..2).flat_map(|p| self.field_refs(p)).any(|r| self.tracked(r).is_some_and(|t| t.uid == uid)) {
                continue;
            }
            self.sigils_trigger_at(found, None);
        }
        // Its Equip Spells are where they went: Inherited Blade.
        while let Some(&(p, monster, _)) = self.lasting.sigils.equips_lost.get(self.lasting.sigils.equips_heard) {
            self.lasting.sigils.equips_heard += 1;
            if self.find(monster).is_none_or(|r| r.loc != Location::Monster) {
                let destroyed = self.lasting.fell.iter().any(|f| f.uid == monster.uid && f.turn == self.turn);
                self.sigils_hear(event::EQUIPS_LOST, p, u16::from(destroyed), None, News::by(Some(monster)));
            }
        }
    }

    /// The Equip Spells `monster` had as it left, in `p`'s GY now, that `p`
    /// can equip to a monster they control.
    pub(super) fn lost_equips(&self, p: PlayerId, monster: Option<Tracked>) -> Vec<CardRef> {
        let Some((_, _, spells)) = monster.and_then(|m| self.lasting.sigils.equips_lost.iter().rev().find(|(_, t, _)| *t == m)) else { return Vec::new() };
        let grave = &self.players[p].graveyard;
        spells.iter().filter_map(|t| grave.find_uid(t.uid)).map(|i| CardRef::grave(p, i)).filter(|&e| !self.equip_hosts(p, e).is_empty()).collect()
    }

    /// The face-up monsters `p` controls that the Equip Spell at `e` fits,
    /// if they have a zone for it.
    pub(super) fn equip_hosts(&self, p: PlayerId, e: CardRef) -> Vec<CardRef> {
        if self.players[p].free_spell_trap_zone().is_none() || self.grave_locked(p) {
            return Vec::new();
        }
        (0..MONSTER_ZONES).map(|z| CardRef::monster(p, z)).filter(|&m| self.equip_fits(e, m, p)).collect()
    }

    /// Where the card `uid` is, in a GY or banished.
    pub(super) fn gone_to(&self, uid: crate::pile::Uid) -> Option<CardRef> {
        (0..2).find_map(|p| {
            let pl = &self.players[p];
            pl.graveyard.find_uid(uid).map(|i| CardRef::grave(p, i)).or_else(|| pl.banished.find_uid(uid).map(|i| CardRef::new(p, Location::Banished, i)))
        })
    }

    /// The chain has new links, their costs paid: the sigils that answer an
    /// activation go on it next, then the last link's player's opponent may
    /// respond. Only a card's activation, not another sigil's (rule
    /// `sigils-answer-cards`).
    pub(super) fn offer_chain(&mut self, ev: &mut Vec<Event>) {
        // The others go on first (`advance` carries on).
        if self.lasting.sigils.answering {
            return;
        }
        let mut found = Vec::new();
        for li in self.lasting.sigils.heard.min(self.chain.len())..self.chain.len() {
            let l = &self.chain[li];
            let (player, source, card) = (l.player, l.source, l.card_activation);
            if self.is_sigil(source) {
                continue;
            }
            found.extend(self.sigils_answering(event::ACTIVATED, player, 0, Some(source), News::default()));
            if card {
                found.extend(self.sigils_answering(event::CARD_ACTIVATED, player, 0, Some(source), News::default()));
            }
            if self.first_spell(li) {
                found.extend(self.sigils_answering(event::FIRST_SPELL_ACTIVATED, player, 0, Some(source), News::default()));
            }
        }
        self.lasting.sigils.heard = self.chain.len();
        self.lasting.sigils.answers = found.into_iter().filter_map(|t| if let Todo::Effect(c) | Todo::Unchained(c) = t { Some(c) } else { None }).collect();
        if self.lasting.sigils.answers.is_empty() {
            if let Some(p) = self.chain.last().map(|l| l.player) {
                self.offer(opponent(p), WindowCause::Chain, false, ev);
            }
            return;
        }
        self.lasting.sigils.answering = true;
    }

    /// A new chain: no link of it was heard yet.
    pub(super) fn forget_links(&mut self) {
        self.lasting.sigils.heard = 0;
    }

    /// The next of the sigils' effects answering an activation, or on with
    /// the chain after the last.
    pub(super) fn next_answer(&mut self, ev: &mut Vec<Event>) {
        if self.lasting.sigils.apart.is_some() {
            self.flush_spawned();
            let held = self.lasting.sigils.apart.take().unwrap_or_default();
            let came = std::mem::replace(&mut self.todo, held);
            self.lasting.sigils.after_chain.extend(came);
        }
        let run = std::mem::take(&mut self.lasting.sigils.answers);
        let (mut run, asked) = self.in_order(run);
        if asked || run.is_empty() {
            self.lasting.sigils.answers = run;
            if !asked {
                self.lasting.sigils.answering = false;
                self.offer_chain(ev);
            }
            return;
        }
        let c = run.remove(0);
        self.lasting.sigils.answers = run;
        self.choose_if_usable(c);
    }

    /// `c`'s player activates it, or passes if they may: not if it can't be
    /// used now.
    pub(super) fn choose_if_usable(&mut self, c: Pending) {
        if self.effect_usable(c) {
            self.choosing = Some(c);
        }
    }

    fn effect_usable(&mut self, c: Pending) -> bool {
        // The card must still be where it was.
        if !self.holds(c.source, c.card) {
            return false;
        }
        let Some(eff) = self.card(c.card).and_then(|d| d.effects.get(c.effect)).cloned() else { return false };
        // The normal draw is replaced once: a sigil's effect and a card's
        // (Destiny Draw, Freed the Matchless General) don't both do it.
        if c.trigger == Trigger::NormalDraw
            && (self.is_sigil(c.source) && self.normal_draw_given_up == Some(self.turn) || self.chain.iter().any(|l| l.trigger == Trigger::NormalDraw && self.is_sigil(l.source)))
        {
            return false;
        }
        // Its targets may ask about the event (`news_of`).
        let was = self.choosing.replace(c);
        let usable = !self.use_locked(c.player, c.source, c.card, &eff) && !self.target_options(&eff, c.player, c.source, c.trigger_card).is_empty();
        self.choosing = was;
        usable
    }

    /// The news of the effect of the card at `source` that is being chosen.
    pub(super) fn news_of(&self, source: CardRef) -> News {
        self.choosing.filter(|c| c.source == source).map(|c| c.news).unwrap_or_default()
    }

    /// A chain is about to start with the effects that wait first: they go
    /// on it in the official order (rule `sigil-trigger-order`). Whether a
    /// player must say which of their cards' is next.
    pub(super) fn order_effects(&mut self) -> bool {
        let n = self.todo.iter().take_while(|t| matches!(t, Todo::Effect(_))).count();
        let run: Vec<Pending> = self.todo.iter().take(n).filter_map(|t| if let Todo::Effect(c) = t { Some(*c) } else { None }).collect();
        let (run, asked) = self.in_order(run);
        for (k, c) in run.into_iter().enumerate() {
            self.todo[k] = Todo::Effect(c);
        }
        asked
    }

    /// `run` in order: the turn player's mandatory effects, the other
    /// player's, the turn player's optional ones, the other player's. Each
    /// player's sigils and curses come first, in a fixed order nobody is
    /// asked about: the lists' (`SigilCard::place`), then the zone's. Then
    /// their cards, as they pick (`Pending::order`), asked one at a time.
    fn in_order(&mut self, mut run: Vec<Pending>) -> (Vec<Pending>, bool) {
        if run.len() < 2 || run.iter().all(|c| c.order != 0) {
            return (run, false);
        }
        let class = |d: &Self, c: &Pending| {
            let optional = d.card(c.card).and_then(|x| x.effects.get(c.effect)).is_some_and(|e| e.optional);
            (optional, c.player != d.turn_player)
        };
        let key = |d: &Self, c: &Pending| match d.sigil_card(c.source) {
            // What goes on top of the Deck resolves last: a search's shuffle
            // would lose it (Name Tag beside Roll Call).
            Some(s) => (u8::from(!d.stacks_the_deck(c)), s.place, c.source.idx, c.effect),
            None => (2, if c.order == 0 { u8::MAX.into() } else { c.order.into() }, 0, 0),
        };
        let mut keyed: Vec<_> = run.iter().map(|c| ((class(self, c), key(self, c)), *c)).collect();
        keyed.sort_by_key(|(k, _)| *k);
        run = keyed.iter().map(|(_, c)| *c).collect();
        let classes: Vec<(bool, bool)> = keyed.into_iter().map(|((k, _), _)| k).collect();
        for k in 0..run.len() {
            if k > 0 && classes[k] == classes[k - 1] {
                continue;
            }
            // Its cards' different effects still to order (copies of one are
            // the same to order).
            let mut options: Vec<usize> = Vec::new();
            for i in (0..run.len()).filter(|&i| classes[i] == classes[k]) {
                let c = run[i];
                let same = |j: &usize| run[*j].effect == c.effect && self.name_key(run[*j].card) == self.name_key(c.card);
                if c.order == 0 && !self.is_sigil(c.source) && !options.iter().any(same) && self.effect_usable(c) {
                    options.push(i);
                }
            }
            if options.len() < 2 {
                continue;
            }
            let name = |c: &Pending| self.card(c.card).map(|d| d.name.clone()).unwrap_or_default();
            let labels: Vec<String> = options
                .iter()
                .map(|&i| {
                    let mine = name(&run[i]);
                    // Two effects of one card: its text says which.
                    let twice = options.iter().any(|&j| j != i && name(&run[j]) == mine);
                    let text = self.db.script(run[i].card).and_then(|s| s.effects.get(run[i].effect)).and_then(|e| e.label.clone());
                    match text.filter(|_| twice) {
                        Some(t) => format!("{mine}: {t}"),
                        None => mine,
                    }
                })
                .collect();
            let first = run[options[0]];
            self.declaring = Some((first.player, first.card, DeclareKind::Order, labels, (0..options.len() as u16).collect()));
            self.lasting.sigils.ordering = Some(options);
            return (run, true);
        }
        for c in &mut run {
            c.order = u8::MAX;
        }
        (run, false)
    }

    /// Whether the effect puts a card on top of a Deck.
    fn stacks_the_deck(&self, c: &Pending) -> bool {
        use crate::script::{load::decode, op::Op};
        let Some(s) = self.db.script(c.card) else { return false };
        let mut pos = s.effects.get(c.effect).map_or(s.bytes.len(), |e| e.resolution as usize);
        while pos < s.bytes.len() {
            match decode(&s.bytes, &mut pos) {
                Ok(i) if i.op == Op::ToDeckTop => return true,
                Ok(i) if i.op != Op::Ret => {}
                _ => return false,
            }
        }
        false
    }

    /// The player picked which of their effects is next.
    pub(super) fn ordered(&mut self, options: Vec<usize>, index: usize) {
        self.declaring = None;
        let Some(&at) = options.get(index) else { return };
        let answering = self.lasting.sigils.answering;
        let mut run: Vec<&mut Pending> = if answering {
            self.lasting.sigils.answers.iter_mut().collect()
        } else {
            self.todo.iter_mut().map_while(|t| if let Todo::Effect(c) = t { Some(c) } else { None }).collect()
        };
        let next = run.iter().map(|c| c.order).filter(|&o| o != u8::MAX).max().unwrap_or(0) + 1;
        if let Some(c) = run.get_mut(at) {
            c.order = next;
        }
    }
}
