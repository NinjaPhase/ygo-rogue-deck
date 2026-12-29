//! Battle state for the UI: the duel, the AI opponent, and the human's
//! in-progress choices (command menu, target selection), plus the overlay
//! drawn on top of the 3D field. By concern: the command menu
//! (`commands`), picking cards (`selection`), response windows (`prompt`)
//! and the duel log and card text (`log`).

use duel_core::log::{Actor, Recorder};
use duel_core::save::SavedBattle;
use duel_core::rogue::DuelStats;
use duel_core::state::{MONSTER_ZONES, SPELL_TRAP_ZONES};
use duel_core::*;

use crate::fx::Fx;
use crate::scene::{HUMAN, Play};

mod commands;
mod log;
mod pick_grid;
mod prompt;
mod selection;

pub use commands::{Menu, MenuItem, PhaseChoice, PhaseRow, Then};
pub use log::{DuelLog, LogLine, LogStep, Seg, Tone, describe};
pub use pick_grid::{PickGrid, place_tag};
pub use prompt::{ChainMode, Face, Head, Look, WindowPrompt, fill_figures, split_head};
pub use selection::{PromptHead, SelKind, Selection};

pub const AI_SEAT: PlayerId = 1 - HUMAN;

/// A card in a card list: where it is, the card, whether it can be
/// picked, and whether it already is.
pub type ListCard = (CardRef, CardId, bool, bool);

/// What is picked from a card list rather than on the field: a pile's
/// cards, and sigils.
pub fn off_field(r: CardRef) -> bool {
    matches!(r.loc, Location::Grave | Location::Extra | Location::Banished | Location::Deck | Location::Sigil)
}

/// A sigil or curse with duel effects (either player's), as the duel
/// screen shows it: it has no card picture, so it gets a face of its own.
#[derive(Debug, Clone)]
pub struct SigilBadge {
    /// Its card in the duel (in its owner's sigil zone).
    pub card: CardId,
    /// Whose sigil zone it is in.
    pub owner: PlayerId,
    pub name: String,
    pub icon: std::path::PathBuf,
    pub text: String,
    /// A Shadow Duel curse (shown with a skull, not an icon).
    pub curse: bool,
    /// The sigil's data (a curse has none).
    pub def: Option<duel_core::rogue::SigilDef>,
}

impl SigilBadge {
    /// How it looks as it works.
    pub fn medal(&self) -> crate::fx::Medal {
        crate::fx::Medal {
            icon: self.def.as_ref().map(|_| self.icon.clone()),
            name: self.name.clone(),
            // (Some work from their victim's side.)
            owner: if self.curse { AI_SEAT } else { self.owner },
            storm: self.def.as_ref().is_some_and(|d| d.id == "typhoon"),
            own: self.def.as_ref().and_then(|d| crate::fx::Own::of(&d.id)),
            curse: self.curse,
            cursed: self.def.as_ref().is_some_and(|d| d.cursed),
        }
    }
}

/// The duel information screen's tabs (LB / RB).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogTab {
    /// LP, piles, the human's sigils and the opponent's curses.
    Info,
    /// The duel log, turn by turn.
    Log,
}

impl LogTab {
    pub const ALL: [LogTab; 2] = [LogTab::Info, LogTab::Log];

    pub fn label(self) -> &'static str {
        match self {
            LogTab::Info => "Duel Information",
            LogTab::Log => "Duel Log",
        }
    }
}

/// The duel information screen (Y), open.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LogView {
    pub tab: LogTab,
    /// The step picked in the log (turn, step); `None`: the latest.
    pub at: Option<(usize, usize)>,
}

/// Seeds only: a card search for a player's hand (`Then::SeedAdd`).
#[derive(Debug, Clone, Default)]
pub struct SeedSearch {
    pub player: PlayerId,
    /// What has been typed.
    pub query: String,
    /// The set picked in the list beside it (its code): its cards show
    /// while nothing is typed.
    pub set: Option<String>,
    /// Not a seed's tool: the player declares a card name (Prohibition),
    /// and a click declares it.
    pub declare: bool,
}

pub struct Battle {
    pub duel: Duel,
    /// The legal actions as last listed, and the duel's step count then
    /// (see [`Battle::legal`]): listing them runs every effect's target
    /// search, so they are listed once until the duel changes.
    legal_cache: std::cell::RefCell<Option<(usize, Vec<Action>)>>,
    ai: RuleAgent,
    /// The duel log, turn by turn and step by step.
    pub log: DuelLog,
    pub hover: Option<CardRef>,
    /// The card shown in the detail panel.
    pub detail: Option<CardId>,
    /// Where the detail card was picked from (to show its field ATK).
    pub detail_at: Option<CardRef>,
    /// The Token last pointed at, its zone and `FieldCard::token_from`: it
    /// keeps its artwork in the info panel once it is gone.
    detail_token: Option<(CardRef, CardId, (CardId, u8))>,
    pub menu: Option<Menu>,
    pub selection: Option<Selection>,
    /// The duel information screen (Y) is open.
    pub log_view: Option<LogView>,
    /// Bumped whenever the drawn scene changes.
    pub version: u64,
    /// Cards played from a hand since the scene last looked, for the
    /// hand-to-field animation.
    pub plays: Vec<Play>,
    /// Effects playing for what just happened; the duel waits for them.
    pub fx: Fx,
    /// What the human did this duel (for the Rogue scorecard).
    pub stats: DuelStats,
    /// The opponent's name.
    pub opponent_name: String,
    /// The opponent's picture (a Rogue duelist's), shown in the corner.
    pub opponent_portrait: Option<std::path::PathBuf>,
    /// The human's character in a Rogue run: their name on the name plate
    /// ("You" without one) and their picture beside it.
    pub player_name: Option<String>,
    pub player_portrait: Option<std::path::PathBuf>,
    /// The phase overlay (X, or a right click) is open.
    pub phase_overlay: bool,
    /// The sigil drawer (Select) is open beside the card info panel; it
    /// shows while sigils or curses change the detail card.
    pub sigil_panel: bool,
    /// The detail card's ATK/DEF if the human played it now (see
    /// [`Battle::refresh_preview`]): the scene's version and the card it was
    /// read for, and the reading.
    preview: Option<(u64, CardId, Option<(i32, i32)>)>,
    /// The sigils and curses changing the detail card (see
    /// [`Battle::refresh_preview`]): the scene's version, the card and where
    /// it was, and their cards.
    changed_by: Option<(u64, CardId, Option<CardRef>, Vec<CardId>)>,
    /// "Surrender?" is waiting for an answer.
    pub confirm_surrender: bool,
    /// A seeded duel: the Decks' menus have the testing tools (Add a Card,
    /// Show Hand).
    pub seeded: bool,
    /// Seeds only: the card search open to add a card to a player's hand.
    pub seed_search: Option<SeedSearch>,
    /// "Discard these cards?" is waiting for an answer (a hand pick that has
    /// all its cards).
    pub confirm_pick: bool,
    /// The human's monster zone that just attacked: once they can act
    /// again, the controller moves to the next monster that can attack.
    pub attacked_from: Option<usize>,
    /// What Dragonriders' next questions are answered with, as picked in the
    /// rider's menu: the Dragon, then the rider.
    riding: Vec<duel_core::pile::Tracked>,
    /// Set while A (full) or B (skip) is held.
    pub chain_mode: Option<ChainMode>,
    /// A pile shown as a card list (a Graveyard, your Extra Deck).
    pub viewer: Option<CardRef>,
    /// Picking from both players' piles in the card list (Monster Reborn):
    /// whose cards show (`None`: the first side with a card to pick).
    pub list_side: Option<PlayerId>,
    /// A choice just started: the controller should go to this card.
    pub focus_request: Option<CardRef>,
    /// The pause menu is open (the duel waits).
    pub pause: Option<crate::screens::settings::PausePane>,
    /// A scenario script plays both sides: `tick` only plays effects and
    /// never acts.
    pub scripted: bool,
    /// The duel log being written (none in scenario runs or with
    /// `DUEL_LOG=0`).
    pub recorder: Option<Recorder>,
    /// Who chose the action about to be applied, and why (the AI's
    /// trace); unset: the human.
    next_actor: Option<(Actor, Option<Decision>)>,
    /// How long the AI took to choose the action about to be applied.
    next_think: Option<std::time::Duration>,
    /// When the duel loop last came round (`None` while paused), and the
    /// latest it has been since the last step (logged as the step's
    /// `stall_ms`).
    last_tick: Option<duel_core::plat::time::Instant>,
    stall: std::time::Duration,
    /// The human's sigils with duel effects (a Rogue run's), in sigil-zone
    /// order.
    pub sigils: Vec<SigilBadge>,
    /// The tab the pick grid shows (LB / RB), for the pick with this title:
    /// one place's cards instead of all of them.
    pub pick_tab: Option<(String, Location)>,
    /// An ordered pick's cards so far (Big Eye), first first: numbered in
    /// the grid, sent once Done is pressed.
    pub pick_order: Vec<CardRef>,
    /// The sigil or curse that asks the human something now.
    asking_sigil: Option<CardId>,
    /// The field's marks before the last action: while its effects play, a
    /// badge that wasn't there yet stays hidden (a timer appears with its
    /// card, not before the card has landed).
    pub marks_before: Vec<crate::fx::FieldMarks>,
    /// What each monster was equipped with before the last action: its zone,
    /// the card, its Equip Cards (shown till they are seen leaving).
    pub worn_before: Vec<(CardRef, CardId, Vec<crate::fx::Worn>)>,
}

/// A monster sigils change the ATK or DEF of, and what they make of them.
type Boosted = (CardRef, CardId, duel_core::SigilStats);

/// The sigils that count for more or less than they did, for each monster
/// nothing else changed. (A monster new there: all of its.)
fn new_boosts(before: &[Boosted], now: &[Boosted]) -> Vec<(CardRef, Vec<CardId>)> {
    let changed = |r: CardRef, card: CardId| {
        let find = |of: &[Boosted]| of.iter().find(|b| b.0 == r && b.1 == card).map(|b| b.2.clone());
        let (was, is) = (find(before), find(now));
        if let (Some(a), Some(b)) = (&was, &is)
            && a.without != b.without
        {
            return Vec::new();
        }
        let of = |s: &Option<duel_core::SigilStats>| s.as_ref().map(|s| s.by.clone()).unwrap_or_default();
        let (was, is) = (of(&was), of(&is));
        let mut out: Vec<CardId> = is.iter().filter(|x| !was.contains(x)).map(|x| x.0).collect();
        out.extend(was.iter().map(|x| x.0).filter(|id| !is.iter().any(|x| x.0 == *id)));
        out
    };
    let mut at: Vec<(CardRef, CardId)> = now.iter().chain(before).map(|b| (b.0, b.1)).collect();
    at.sort_by_key(|&(r, c)| (r.player, r.idx, c));
    at.dedup();
    at.into_iter().map(|(r, c)| (r, changed(r, c))).filter(|c| !c.1.is_empty()).collect()
}

impl Battle {
    pub fn new(duel: Duel, events: Vec<Event>, ai: RuleAgent, opponent_name: String) -> Self {
        Self::with_sigils(duel, events, ai, opponent_name, Vec::new())
    }

    /// [`Battle::new`], its players having these sigils and curses.
    pub fn with_sigils(duel: Duel, events: Vec<Event>, ai: RuleAgent, opponent_name: String, sigils: Vec<SigilBadge>) -> Self {
        let lp = [0, 1].map(|p| duel.players[p].lp);
        let stats = DuelStats::new(lp[AI_SEAT]);
        let mut b = Self {
            duel,
            ai,
            log: DuelLog::default(),
            legal_cache: std::cell::RefCell::new(None),
            hover: None,
            detail: None,
            detail_at: None,
            detail_token: None,
            menu: None,
            selection: None,
            log_view: None,
            version: 0,
            plays: Vec::new(),
            fx: Fx::new(lp),
            stats,
            opponent_name,
            opponent_portrait: None,
            player_name: None,
            player_portrait: None,
            phase_overlay: false,
            sigil_panel: false,
            preview: None,
            changed_by: None,
            confirm_surrender: false,
            seeded: false,
            seed_search: None,
            confirm_pick: false,
            attacked_from: None,
            riding: Vec::new(),
            chain_mode: None,
            viewer: None,
            list_side: None,
            focus_request: None,
            pause: None,
            scripted: false,
            recorder: None,
            next_actor: None,
            next_think: None,
            last_tick: None,
            stall: std::time::Duration::ZERO,
            sigils: Vec::new(),
            marks_before: Vec::new(),
            worn_before: Vec::new(),
            pick_tab: None,
            pick_order: Vec::new(),
            asking_sigil: None,
        };
        b.set_sigils(sigils);
        let players = b.duel.players.clone();
        b.learn(&events);
        b.fx.push_events(&events, &players, &players);
        b.record_step(None, vec![Seg::Text("Duel start".into())], &events, &players);
        b
    }

    /// The sigils and curses of both players, the human's first.
    pub fn set_sigils(&mut self, sigils: Vec<SigilBadge>) {
        self.fx.know_sigils(sigils.iter().map(|s| (s.card, s.medal())));
        self.sigils = sigils;
    }

    /// The face-up monsters' Attributes.
    fn elements(&self) -> Vec<(CardRef, crate::fx::Element)> {
        let zones = (0..2).flat_map(|p| (0..MONSTER_ZONES).map(move |z| CardRef::monster(p, z)));
        zones
            .filter(|&r| self.duel.field_card(r).is_some_and(|f| f.position.is_face_up()))
            .flat_map(|r| self.duel.attributes_of(r).into_iter().filter_map(move |a| Some((r, crate::fx::Element::of(&a)?))))
            .collect()
    }

    /// Whether the zone `r` is shut (Narrow Gate, Backdraft, Scorch Mark).
    pub fn shut(&self, r: CardRef) -> bool {
        let [monsters, spell_traps] = self.duel.shut_zones(r.player);
        let bits = match r.loc {
            Location::Monster => monsters,
            Location::SpellTrap => spell_traps,
            // No zone: a sigil's or a pile's `idx` can be past the bits.
            _ => return false,
        };
        bits & (1 << r.idx) != 0
    }

    /// Tell the effects what the cards in `events` are, and how the sigils
    /// in them work.
    fn learn(&mut self, events: &[Event]) {
        for e in events {
            if let Event::Activate { card, .. } | Event::Applies { card, .. } = e
                && let Some(c) = self.duel.card(*card)
            {
                self.fx.learn(*card, c.kind);
            }
            if let Event::Destroyed { card, .. } = e
                && self.duel.card(*card).is_some_and(|c| c.attribute.as_deref() == Some("fire"))
            {
                self.fx.learn_fire(*card);
            }
            if let Event::Activate { card, .. } | Event::SigilApplied { card, .. } | Event::SavedAtZero { card, .. } = e
                && let Some(does) = self.duel.sigil_use(*card)
            {
                self.fx.learn_sigil(*card, does);
            }
        }
    }

    /// Rebuild a duel left mid-way: its log and reward stats as they were,
    /// with nothing replayed on screen.
    pub fn resume(db: duel_core::CardDb, saved: &SavedBattle, ai: RuleAgent) -> Result<Self, String> {
        // Played again step by step, for the log.
        let record = &saved.record;
        let (duel, events) = Duel::new(db, record.decks.clone(), record.cfg.clone()).map_err(|e| e.to_string())?;
        let start_lp = record.cfg.starting_lp.map_or(duel_core::state::STARTING_LP, |lp| lp[AI_SEAT]);
        let mut b = Self::new(duel, Vec::new(), ai, saved.opponent_name.clone());
        b.stats = DuelStats::new(start_lp);
        let players = b.duel.players.clone();
        b.record_step(None, vec![Seg::Text("Duel start".into())], &events, &players);
        for step in &record.steps {
            let before = b.duel.players.clone();
            match step {
                duel_core::engine::Step::Act(a) => {
                    let actor = b.duel.prompt().player;
                    let title = b.action_title(a);
                    let events = b.duel.apply(a.clone()).map_err(|e| e.to_string())?;
                    b.forget_legal();
                    b.record_step(Some(actor), title, &events, &before);
                }
                &duel_core::engine::Step::FullChain { player, on } => b.duel.set_full_chain(player, on),
                &duel_core::engine::Step::Surrender(player) => {
                    let events = b.duel.surrender(player);
                    b.record_step(Some(player), vec![Seg::Text("Surrender".into())], &events, &before);
                }
            }
        }
        Ok(b)
    }

    /// The duel as a quick-save.
    pub fn saved(&self) -> SavedBattle {
        SavedBattle {
            record: self.duel.record(),
            opponent_name: self.opponent_name.clone(),
            duel_id: self.recorder.as_ref().map(|r| r.duel_id().to_string()),
        }
    }

    /// Log the duel from here on (see `duel_core::log`).
    pub fn start_log(&mut self, recorder: Recorder) {
        self.recorder = Some(recorder);
    }

    pub fn name(&self, p: PlayerId) -> String {
        if p == HUMAN { self.player_name.clone().unwrap_or_else(|| "You".into()) } else { self.opponent_name.clone() }
    }

    /// Whether the human may act now: their prompt, with no effects playing.
    pub fn human_to_act(&self) -> bool {
        !self.duel.is_over() && self.duel.prompt().player == HUMAN && !self.fx.busy()
    }

    /// The duel loop came round; it should every `every`. Notes how late
    /// it was: the screen was frozen for that long. A pause doesn't count,
    /// nor a gap so long the game must have been asleep (a Deck suspended).
    pub fn clock(&mut self, every: std::time::Duration, paused: bool) {
        const ASLEEP: std::time::Duration = std::time::Duration::from_secs(60);
        let now = duel_core::plat::time::Instant::now();
        if let Some(last) = self.last_tick.filter(|_| !paused) {
            let late = now.duration_since(last).saturating_sub(every);
            if late < ASLEEP {
                self.stall = self.stall.max(late);
            }
        }
        self.last_tick = (!paused).then_some(now);
    }

    /// One automatic step: the AI's action, or moving the human through
    /// the Draw, Standby and End Phases when there is nothing else to do
    /// there. Main 1, Battle and Main 2 always wait for the human, even with
    /// no moves left. Returns false once the duel is over.
    pub fn tick(&mut self) -> bool {
        if self.duel.is_over() {
            return false;
        }
        self.fx.update(duel_core::plat::time::Instant::now());
        if self.fx.busy() {
            return true;
        }
        if self.scripted {
            return true;
        }
        self.show_asking_sigil();
        // Picked in the rider's menu already.
        if let Some(card) = self.riding_pick() {
            self.apply(Action::Pick { card });
            return !self.duel.is_over();
        }
        // The human's own effect must pick a card and only one can be: it is
        // picked for them, no window (Elegant Egotist with one Harpie).
        if let Some(card) = self.only_pick() {
            self.next_actor = Some((Actor::Auto, None));
            self.apply(Action::Pick { card });
            return !self.duel.is_over();
        }
        // Cards of their own hand to pick (a discard): in the hand.
        if self.sync_hand_pick() {
            return true;
        }
        let prompt = self.duel.prompt();
        let legal = self.legal();
        // A flip effect of the human's: pick its targets now.
        if prompt.player == HUMAN
            && let PromptKind::ChooseTargets { source } = prompt.kind
            && self.selection.is_none()
            && !legal.contains(&Action::Pass)
        {
            self.menu = None;
            // Nothing to choose (Skelengel's draw): it simply activates.
            if let [a @ Action::Activate { targets, .. }] = legal.as_slice()
                && targets.is_empty()
            {
                let mut steps = self.duel.step_count();
                self.apply(a.clone());
                // Sigils ordered one after another go on the chain together,
                // for their medals to line up.
                while source.loc == Location::Sigil
                    && self.duel.step_count() > steps
                    && !self.duel.is_over()
                    && let Prompt { player: HUMAN, kind: PromptKind::ChooseTargets { source }, .. } = self.duel.prompt()
                    && source.loc == Location::Sigil
                    && let [a @ Action::Activate { targets, .. }] = self.legal().as_slice()
                    && targets.is_empty()
                {
                    steps = self.duel.step_count();
                    self.apply(a.clone());
                }
                return true;
            }
            self.selection = Some(Selection { forced: true, ..Selection::targets(source, legal) });
            self.focus_request = self.first_option();
            self.version += 1;
            return true;
        }
        let action = if prompt.player == AI_SEAT {
            let thinking = duel_core::plat::time::Instant::now();
            let chosen = if self.recorder.is_some() {
                let (a, why) = self.ai.choose_traced(&self.duel, &legal);
                Some((a, Actor::Ai, why))
            } else {
                Some((self.ai.choose(&self.duel, &legal), Actor::Ai, None))
            };
            self.next_think = Some(thinking.elapsed());
            chosen
        } else if matches!(prompt.kind, PromptKind::Window { .. })
            && self.chain_mode == Some(ChainMode::Skip)
            && self.selection.is_none()
        {
            Some((Action::Pass, Actor::Auto, None))
        } else if let Some(on) = (prompt.kind == PromptKind::Idle && prompt.player == HUMAN && matches!(self.duel.phase, Phase::Draw | Phase::Standby | Phase::End))
            .then(|| legal.iter().find(|a| matches!(a, Action::NextPhase | Action::EndTurn)).cloned())
            .flatten()
            .filter(|_| legal.iter().all(|a| matches!(a, Action::NextPhase | Action::EndTurn | Action::Activate { .. })) && self.phase_acts(&legal).is_empty())
        {
            // Nothing worth stopping for (Smart Activation): on.
            Some((on, Actor::Auto, None))
        } else {
            None
        };
        if let Some((a, actor, why)) = action {
            self.next_actor = Some((actor, why));
            self.apply(a);
        }
        !self.duel.is_over()
    }

    /// A sigil or curse asking the human something (to use its effect, a
    /// choice as it resolves) goes in the info panel as it asks: its effect
    /// is read there. Pointing at a card shows that instead, as ever.
    fn show_asking_sigil(&mut self) {
        let prompt = self.duel.prompt();
        let card = match prompt.kind {
            // (One that must be used, with nothing to pick, asks nothing.)
            PromptKind::ChooseTargets { .. } if matches!(self.legal().as_slice(), [Action::Activate { targets, .. }] if targets.is_empty()) => None,
            PromptKind::ChooseTargets { .. } => self.duel.choosing_card().map(|(id, _)| id),
            PromptKind::Pick { card } | PromptKind::Ask { card } | PromptKind::Declare { card } => Some(card),
            _ => None,
        };
        let asking = card.filter(|&id| prompt.player == HUMAN && self.sigil_badge(id).is_some());
        if asking != self.asking_sigil {
            self.asking_sigil = asking;
            if asking.is_some() {
                self.detail = asking;
                self.detail_at = None;
                self.version += 1;
            }
        }
    }

    /// The one card the human's own resolving effect can pick from a Deck,
    /// when it must pick (not "up to"): nothing to choose, so it isn't
    /// asked. A card on the board (or in a hand or GY) is always the
    /// player's to pick, even alone; so is the monster a sigil Summons from
    /// the Extra Deck ([`Battle::pick_held`]).
    fn only_pick(&self) -> Option<CardRef> {
        if self.scripted || self.selection.is_some() || self.pick_held() {
            return None;
        }
        let prompt = self.duel.prompt();
        let PromptKind::Pick { card } = prompt.kind else { return None };
        let mine = self.duel.chain().last().is_some_and(|l| l.player == HUMAN && duel_core::ridden::same(l.card, card));
        let must = self.duel.pick_progress().is_some_and(|p| p.min >= 1) && !self.legal().contains(&Action::Pass);
        let options = self.duel.pick_options();
        let from_deck = options.iter().all(|r| matches!(r.loc, Location::Deck | Location::Extra));
        (prompt.player == HUMAN && mine && must && from_deck && options.len() == 1).then(|| options[0])
    }

    /// The duel's legal actions, listed once until the duel changes: every
    /// change the engine makes is a step (an action, a chain setting, a
    /// surrender); a change made around it calls [`Battle::forget_legal`].
    pub fn legal(&self) -> Vec<Action> {
        let steps = self.duel.step_count();
        if let Some((at, l)) = self.legal_cache.borrow().as_ref()
            && *at == steps
        {
            return l.clone();
        }
        // Smart Activation only decides when to stop and ask: whatever can be
        // chosen is offered (Mystical Space Typhoon on its user's own cards
        // too; rule `smart-activation`).
        let l = self.duel.legal_actions();
        *self.legal_cache.borrow_mut() = Some((steps, l.clone()));
        l
    }

    /// The duel was changed outside the engine's steps (a seeded card
    /// added, a result set): list its legal actions afresh next time.
    pub fn forget_legal(&self) {
        self.legal_cache.borrow_mut().take();
    }

    pub fn apply(&mut self, a: Action) {
        let actor = self.duel.prompt().player;
        if let Err(e) = self.apply_events(a) {
            let lp = [0, 1].map(|p| self.duel.players[p].lp);
            self.log.error(Some(actor), e, self.duel.phase, lp);
        }
    }

    /// Like [`Battle::apply`], returning what happened (or the engine's
    /// error).
    pub fn apply_events(&mut self, a: Action) -> Result<Vec<Event>, String> {
        let _s = duel_core::prof::span("battle.apply");
        self.forget_legal();
        if let Action::Attack { attacker, .. } = a
            && self.duel.prompt().player == HUMAN
        {
            self.attacked_from = Some(attacker);
        }
        let source = self.play_source(&a);
        let before = source.map(|(p, ..)| self.zone_cards(p));
        let players_before = self.duel.players.clone();
        let marks_before = self.field_marks();
        let figures_before = self.figures();
        let sigils_before = self.sigil_stats();
        let worn_before = self.worn();
        let (actor, why) = self.next_actor.take().unwrap_or((Actor::Human, None));
        let think = self.next_think.take();
        let stall = std::mem::take(&mut self.stall);
        let pending = self.recorder.as_ref().map(|r| {
            let p = r.before(&self.duel, &a, actor, why).stalled(stall);
            match think {
                Some(t) => p.thought(t),
                None => p,
            }
        });
        let mover = self.duel.prompt().player;
        let title = self.action_title(&a);
        let result = self.duel.apply(a);
        self.forget_legal();
        let result = match result {
            Ok(events) => {
                if let (Some(r), Some(p)) = (&mut self.recorder, pending) {
                    r.after(p, &self.duel, &events);
                    r.finish(&self.duel);
                }
                self.learn(&events);
                self.fx.push_events(&events, &players_before, &self.duel.players);
                let sigils_now = self.sigil_stats();
                self.fx.learn_elements(self.elements());
                self.fx.learn_boosts(new_boosts(&sigils_before, &sigils_now));
                let arrived = self.stamped_on_arrival(&figures_before, &sigils_now);
                let changes = self
                    .figures()
                    .into_iter()
                    .filter_map(|(body, to)| {
                        let (_, from) = figures_before.iter().find(|(b, _)| b.at == body.at && duel_core::ridden::same(b.card, body.card))?;
                        // A "?" isn't a number to count from.
                        (*from != to && from.iter().chain(&to).all(|&n| n >= 0)).then_some(crate::fx::StatChange { body, from: *from, to, worn: !self.duel.equips_of(body.at).is_empty() })
                    })
                    .collect();
                let duel = &self.duel;
                self.fx.push_stats(changes, |r| (duel.attack_barred_by_equip(r), duel.marks(r).doom.is_some()));
                self.fx.push_arrived(arrived);
                self.worn_before = worn_before;
                self.fx.push_ticks(&marks_before, &self.field_marks());
                self.marks_before = marks_before;
                self.fx.mark_tokens(|c| self.duel.card(c).is_some_and(|d| d.is_token()));
                if let (Some((player, hand_idx, hand_len, card, nth)), Some(before)) = (source, before)
                    && let Some(to) = self.landing(player, card, &before)
                {
                    self.plays.push(Play {
                        player,
                        card,
                        nth,
                        hand_idx,
                        hand_len,
                        to,
                    });
                }
                self.record_step(Some(mover), title, &events, &players_before);
                Ok(events)
            }
            Err(e) => Err(e.to_string()),
        };
        self.menu = None;
        self.selection = None;
        self.confirm_pick = false;
        self.version += 1;
        result
    }

    /// For an action that plays a card from hand: (player, hand index, hand
    /// size, card, how many copies of it come earlier in the hand).
    fn play_source(&self, a: &Action) -> Option<(PlayerId, usize, usize, CardId, usize)> {
        let player = self.duel.prompt().player;
        let hand_idx = match a {
            Action::NormalSummon { hand_idx, .. }
            | Action::SetMonster { hand_idx, .. }
            | Action::SetSpellTrap { hand_idx } => *hand_idx,
            Action::Activate { source, .. } if source.loc == Location::Hand && source.player == player => source.idx,
            _ => return None,
        };
        let hand = &self.duel.players[player].hand;
        let card = *hand.get(hand_idx)?;
        let nth = hand[..hand_idx].iter().filter(|&&c| c == card).count();
        Some((player, hand_idx, hand.len(), card, nth))
    }

    /// What a player's monster and spell/trap zones hold, and the graveyard
    /// size.
    fn zone_cards(&self, p: PlayerId) -> (Vec<Option<CardId>>, usize) {
        let pl = &self.duel.players[p];
        // The Field Zone last.
        let zones = pl
            .monsters
            .iter()
            .chain(pl.spell_traps.iter())
            .chain(std::iter::once(&pl.field_zone))
            .map(|z| z.as_ref().map(|f| f.card))
            .collect();
        (zones, pl.graveyard.len())
    }

    /// Where `card`, just played from `p`'s hand, came to rest: a zone that
    /// newly holds it. A spell that resolved and went to the graveyard
    /// lands in the zone it was activated in (the first free one, as the
    /// engine picks); the effects move it on to the graveyard afterwards.
    fn landing(&self, p: PlayerId, card: CardId, before: &(Vec<Option<CardId>>, usize)) -> Option<CardRef> {
        let (now, grave) = self.zone_cards(p);
        if let Some(i) = (0..now.len()).find(|&i| now[i] == Some(card) && before.0[i] != Some(card)) {
            return Some(if i < MONSTER_ZONES {
                CardRef::monster(p, i)
            } else if i < MONSTER_ZONES + duel_core::state::SPELL_TRAP_ZONES {
                CardRef::spell_trap(p, i - MONSTER_ZONES)
            } else {
                CardRef::field_zone(p)
            });
        }
        let pl = &self.duel.players[p];
        if grave <= before.1 || pl.graveyard.last() != Some(&card) {
            return None;
        }
        Some(match duel_core::state::ZONE_FILL_ORDER.into_iter().find(|&z| before.0[MONSTER_ZONES + z].is_none()) {
            Some(z) => CardRef::spell_trap(p, z),
            None => CardRef::new(p, Location::Grave, 0),
        })
    }

    /// The banished card at `r` as the human may see it: the opponent's
    /// banished face-down stays unknown (Different Dimension Capsule).
    pub fn banished_seen(&self, r: CardRef) -> Option<CardId> {
        self.duel.card_at(r).filter(|_| r.player == HUMAN || !self.duel.banished_face_down(r))
    }

    /// The card id the human may look at in a slot, if any.
    pub fn visible_card(&self, r: CardRef) -> Option<CardId> {
        let d = &self.duel;
        match r.loc {
            Location::Hand => (r.player == HUMAN || d.hand_revealed(r.player)).then(|| d.card_at(r)).flatten(),
            Location::Monster | Location::SpellTrap | Location::FieldZone => {
                let f = d.field_card(r)?;
                (f.position.is_face_up() || r.player == HUMAN).then_some(f.card)
            }
            // Not while naming the monster at its bottom (Question).
            Location::Grave if d.grave_hidden(r.player) => None,
            Location::Grave => d.players[r.player].graveyard.last().copied(),
            Location::Banished => {
                let i = d.players[r.player].banished.len().checked_sub(1)?;
                self.banished_seen(CardRef::new(r.player, Location::Banished, i))
            }
            Location::Deck | Location::Extra | Location::Sigil => None,
        }
    }

    /// What summoned the Token `id` at `r`, for its artwork.
    pub fn token_from(&self, r: CardRef, id: CardId) -> Option<(CardId, u8)> {
        self.duel.field_card(r).filter(|f| duel_core::ridden::same(f.card, id))?.token_from
    }

    /// The same, for the Token the info panel shows.
    pub fn detail_token(&self) -> Option<(CardId, u8)> {
        let (r, id) = (self.detail_at?, self.detail?);
        self.token_from(r, id).or_else(|| self.detail_token.filter(|t| (t.0, t.1) == (r, id)).map(|t| t.2))
    }

    /// Update hover; returns whether anything visible changed.
    pub fn set_hover(&mut self, r: Option<CardRef>) -> bool {
        if self.hover == r {
            return false;
        }
        self.hover = r;
        if let Some((r, id)) = r.and_then(|r| Some((r, self.visible_card(r)?))) {
            self.detail = Some(id);
            self.detail_at = Some(r);
            self.detail_token = self.token_from(r, id).map(|t| (r, id, t));
        }
        true
    }

    /// The badge of the sigil or curse whose card is `id` (either player's).
    pub fn sigil_badge(&self, id: CardId) -> Option<&SigilBadge> {
        self.sigils.iter().find(|s| duel_core::ridden::same(s.card, id))
    }

    /// What this Duel's sigils are called: a Duel Spirit's are sigils, any
    /// others (a Rogue run's) relics.
    pub fn called(&self) -> &'static duel_core::rogue::Called {
        if self.duel.spirit(HUMAN).is_some() { &duel_core::rogue::SIGILS } else { &duel_core::rogue::RELICS }
    }

    /// Whether the sigil `s` is used up: it does nothing more in this Duel.
    pub fn sigil_spent(&self, s: &SigilBadge) -> bool {
        self.duel.sigil_use(s.card).is_some_and(|u| u.spent)
    }

    /// Whose a sigil or curse is, as its face says: "Yours", or the
    /// opponent's name.
    pub fn sigil_owner(&self, s: &SigilBadge) -> String {
        if s.owner == HUMAN { "Yours".into() } else { self.name(s.owner) }
    }

    /// Handle a left click on the field or hand.
    pub fn click(&mut self, r: Option<CardRef>) {
        if let Some(r) = r.filter(|&r| self.shut(r)) {
            self.fx.rattle(r);
        }
        if let Some((r, id)) = r.and_then(|r| Some((r, self.visible_card(r)?))) {
            self.detail = Some(id);
            self.detail_at = Some(r);
            self.detail_token = self.token_from(r, id).map(|t| (r, id, t));
        }
        if let Some(sel) = self.selection.take() {
            self.pick(sel, r);
            self.version += 1;
            return;
        }
        self.menu = None;
        // Your Extra Deck: Activate (if one of its cards can be) and Check.
        if let Some(r) = r
            && r.loc == Location::Extra
            && r.player == HUMAN
            && !self.pile(r).is_empty()
        {
            self.menu = Some(Menu { at: CardRef::new(HUMAN, Location::Extra, 0), items: self.pile_menu(Location::Extra) });
            self.version += 1;
            return;
        }
        // Your GY or banished cards with one that can be used now (Last
        // Will's summon): Activate and Check.
        if let Some(r) = r
            && matches!(r.loc, Location::Grave | Location::Banished)
            && r.player == HUMAN
            && !self.pile(r).is_empty()
        {
            let items = self.pile_menu(r.loc);
            if items.len() > 1 {
                self.menu = Some(Menu { at: CardRef::new(HUMAN, r.loc, 0), items });
                self.version += 1;
                return;
            }
        }
        // A Graveyard or banished pile: show its cards.
        if let Some(r) = r
            && matches!(r.loc, Location::Grave | Location::Banished)
            && !(r.loc == Location::Grave && self.duel.grave_hidden(r.player))
            && !self.pile(r).is_empty()
        {
            self.viewer = Some(CardRef::new(r.player, r.loc, 0));
            self.version += 1;
            return;
        }
        // Your deck: give up (any time until the duel ends). In a seeded
        // duel, either Deck: add a card to that hand, and theirs: show it.
        let deck = r.filter(|r| r.loc == Location::Deck && !self.duel.is_over());
        if let Some(d) = deck.filter(|d| d.player == HUMAN || self.seeded) {
            let p = d.player;
            let mut items = Vec::new();
            if p == HUMAN {
                items.push(MenuItem { label: "Surrender".into(), then: Then::Surrender });
            }
            if self.seeded {
                items.push(MenuItem { label: "Add a Card\u{2026}".into(), then: Then::SeedAdd(p) });
                if p != HUMAN {
                    let label = if self.duel.players[p].hand_shown { "Hide Hand" } else { "Show Hand" };
                    items.push(MenuItem { label: label.into(), then: Then::ToggleHand(p) });
                }
            }
            self.menu = Some(Menu { at: CardRef::new(p, Location::Deck, 0), items });
        } else if let Some(r) = r
            && self.human_to_act()
            // An effect's Normal Summon or Set (Ultimate Offering): the
            // same Summon / Set menu of a hand monster, tributes and all.
            && matches!(self.duel.prompt().kind, PromptKind::Idle | PromptKind::SummonOrSet { .. })
        {
            let items = self.commands_for(r);
            if !items.is_empty() {
                self.menu = Some(Menu { at: r, items });
            }
        }
        self.version += 1;
    }

    pub fn cancel(&mut self) {
        // An optional choice's question: B answers No.
        if self.optional_ask().is_some() {
            self.answer_optional(false);
            return;
        }
        // "No": back to picking, the cards still picked.
        if self.confirm_pick {
            self.confirm_pick = false;
            self.version += 1;
            return;
        }
        // The Fusion Materials picked: none of them, and back to the field.
        if self.materials_held() {
            if let Some(sel) = &mut self.selection {
                sel.picked.clear();
            }
            self.focus_request = self.first_option();
            self.version += 1;
            return;
        }
        // A Yes / No window: B answers No.
        if self.menu.is_none()
            && self.viewer.is_none()
            && let Some(wp) = self.window_prompt()
            && let Some(i) = wp.no_index()
        {
            self.run(wp.options[i].1.clone());
            return;
        }
        self.menu = None;
        self.viewer = None;
        if self.selection.as_ref().is_some_and(|s| s.forced) {
            // Mandatory: step back one pick instead.
            if let Some(sel) = &mut self.selection {
                sel.picked.pop();
            }
        } else {
            self.selection = None;
        }
        self.confirm_surrender = false;
        self.version += 1;
    }

    /// Run the menu entry `i`.
    pub fn choose_menu(&mut self, i: usize) {
        let Some(menu) = self.menu.take() else { return };
        let Some(item) = menu.items.into_iter().nth(i) else { return };
        self.run(item.then);
    }

    /// Do what a menu entry or response button stands for.
    pub fn run(&mut self, then: Then) {
        match then {
            Then::Apply(a) => self.apply(a),
            Then::Select(sel) => {
                self.selection = Some(sel);
                self.list_side = None;
                self.focus_request = self.first_option();
                self.version += 1;
            }
            Then::Surrender => {
                self.confirm_surrender = true;
                self.version += 1;
            }
            Then::Check(pile) => {
                self.menu = None;
                self.viewer = Some(pile);
                self.version += 1;
            }
            Then::SeedAdd(player) => {
                self.menu = None;
                self.seed_search = Some(SeedSearch { player, ..Default::default() });
                self.version += 1;
            }
            Then::ToggleHand(p) => {
                self.menu = None;
                self.duel.players[p].hand_shown = !self.duel.players[p].hand_shown;
                self.version += 1;
            }
        }
    }

    /// The player is to declare a card name (Prohibition): the card search
    /// in declare mode (open till they do).
    pub fn declaring_name(&self) -> bool {
        self.duel.prompt().player == HUMAN
            && matches!(self.duel.prompt().kind, PromptKind::Declare { .. })
            && self.duel.declare_options().is_some_and(|(k, _)| k == duel_core::engine::DeclareKind::Name)
    }

    /// The card search open now: a seed's, or the card name to declare.
    pub fn card_search(&self) -> Option<SeedSearch> {
        self.seed_search.clone().or_else(|| self.declaring_name().then(|| SeedSearch { player: HUMAN, declare: true, ..Default::default() }))
    }

    /// [`Self::card_search`], to type in or pick a set.
    pub fn card_search_mut(&mut self) -> Option<&mut SeedSearch> {
        if self.seed_search.is_none() && self.declaring_name() {
            self.seed_search = Some(SeedSearch { player: HUMAN, declare: true, ..Default::default() });
        }
        self.seed_search.as_mut()
    }

    /// A card clicked in the card search: declared, or added to a hand.
    pub fn card_search_pick(&mut self, card: CardId) {
        if self.card_search().is_some_and(|s| s.declare) {
            self.seed_search = None;
            self.apply(Action::DeclareName { card });
        } else {
            self.seed_add(card);
        }
    }

    /// Seeds only: put `card` in the searching player's hand, drawn from
    /// their Deck as a draw is (an Extra Deck monster goes to the Extra
    /// Deck). The search closes.
    pub fn seed_add(&mut self, card: CardId) {
        let Some(s) = self.seed_search.take() else { return };
        let before = self.duel.players.clone();
        let p = s.player;
        if self.duel.card(card).is_some_and(|c| c.is_extra_deck()) {
            self.duel.players[p].extra.push(duel_core::pile::Card::fresh(card));
        } else {
            self.duel.players[p].hand.push(duel_core::pile::Card::fresh(card));
            self.fx.push_events(&[Event::Draw { player: p, card }], &before, &self.duel.players);
        }
        self.forget_legal();
        self.version += 1;
    }

    /// Give up the duel: the opponent wins.
    pub fn surrender(&mut self) {
        let players_before = self.duel.players.clone();
        let events = self.duel.surrender(HUMAN);
        if let Some(r) = &mut self.recorder {
            r.finish(&self.duel);
        }
        self.fx.push_events(&events, &players_before, &self.duel.players);
        self.record_step(Some(HUMAN), vec![Seg::Text("Surrender".into())], &events, &players_before);
        self.menu = None;
        self.selection = None;
        self.phase_overlay = false;
        self.confirm_surrender = false;
        self.confirm_pick = false;
        self.version += 1;
    }

    /// Every face-up field card's marks (turn timers, doom, counters), for
    /// its badges and to see them change (see [`crate::fx::Fx::push_ticks`]).
    pub fn field_marks(&self) -> Vec<crate::fx::FieldMarks> {
        let mut out = Vec::new();
        for p in 0..2 {
            let zones = (0..MONSTER_ZONES).map(|z| CardRef::monster(p, z)).chain((0..SPELL_TRAP_ZONES).map(|z| CardRef::spell_trap(p, z)));
            for r in zones {
                let Some(card) = self.duel.card_at(r) else { continue };
                let m = self.duel.marks(r);
                if m != duel_core::Marks::default() {
                    out.push((r, card, m));
                }
            }
        }
        out
    }

    /// The face-up monsters and their ATK and DEF.
    fn figures(&self) -> Vec<(crate::fx::Body, [i32; 2])> {
        let zones = (0..2).flat_map(|p| (0..MONSTER_ZONES).map(move |z| CardRef::monster(p, z)));
        zones
            .filter_map(|at| {
                let m = self.duel.field_card(at).filter(|m| m.position.is_face_up())?;
                self.duel.card(m.card)?;
                Some((crate::fx::Body { card: m.card, at, defense: !m.position.is_attack() }, [self.duel.atk(at), self.duel.def(at)]))
            })
            .collect()
    }

    /// What sigils make of the ATK and DEF of the face-up monsters now.
    fn sigil_stats(&mut self) -> Vec<Boosted> {
        let zones = (0..2).flat_map(|p| (0..MONSTER_ZONES).map(move |z| CardRef::monster(p, z)));
        zones.filter_map(|r| Some((r, self.duel.card_at(r)?, self.duel.sigil_stats(r)?))).collect()
    }

    /// The monsters sigils change that weren't there face-up before: from
    /// what they would be with no sigils.
    fn stamped_on_arrival(&self, before: &[(crate::fx::Body, [i32; 2])], sigils: &[Boosted]) -> Vec<crate::fx::StatChange> {
        let new = self.figures().into_iter().filter(|(body, _)| !before.iter().any(|(b, _)| b.at == body.at && duel_core::ridden::same(b.card, body.card)));
        new.filter_map(|(body, to)| {
            let from = sigils.iter().find(|s| s.0 == body.at)?.2.without;
            (from != to && from.iter().chain(&to).all(|&n| n >= 0)).then_some(crate::fx::StatChange { body, from, to, worn: !self.duel.equips_of(body.at).is_empty() })
        })
        .collect()
    }

    /// What each monster is equipped with now (see `worn_before`).
    fn worn(&self) -> Vec<(CardRef, CardId, Vec<crate::fx::Worn>)> {
        let zones = (0..2).flat_map(|p| (0..MONSTER_ZONES).map(move |z| CardRef::monster(p, z)));
        zones
            .filter_map(|r| {
                let on: Vec<_> = self.duel.equips_of(r).into_iter().map(|(id, at)| (at, id)).collect();
                Some((r, self.duel.card_at(r)?, on)).filter(|w| !w.2.is_empty())
            })
            .collect()
    }

    /// Monsters with their current and printed ATK/DEF, for their plates:
    /// face-up ones, and the human's own face-down ones.
    pub fn monster_stats(&self) -> Vec<crate::scene::hud::StatPlate> {
        let mut out = Vec::new();
        for p in 0..2 {
            for z in 0..MONSTER_ZONES {
                let r = CardRef::monster(p, z);
                let Some(m) = self.duel.field_card(r) else { continue };
                if !(m.position.is_face_up() || p == HUMAN) {
                    continue;
                }
                if self.duel.card(m.card).is_none() {
                    continue;
                }
                // Printed stats; a Trap Monster's are its own (Embodiment of
                // Apophis).
                out.push(crate::scene::hud::StatPlate {
                    r,
                    atk: self.duel.atk(r),
                    def: self.duel.def(r),
                    base_atk: self.duel.base_atk(r),
                    base_def: self.duel.base_def(r),
                    defense: !m.position.is_attack(),
                });
            }
        }
        out
    }

    /// Whether the detail card is one in the human's hand.
    pub fn detail_in_hand(&self) -> bool {
        self.detail_at.is_some_and(|r| {
            r.loc == Location::Hand && r.player == HUMAN && self.duel.card_at(r) == self.detail
        })
    }

    /// Whether the detail card is one the human could play or is picking
    /// for their hand or field: one in their hand, or one in a pile listed
    /// while a choice is being made (a Search's Deck, a GY to revive from).
    pub fn detail_previewed(&self) -> bool {
        self.detail_in_hand()
            || self.detail_at.is_some_and(|r| {
                matches!(r.loc, Location::Deck | Location::Grave | Location::Banished | Location::Extra | Location::Hand)
                    && (self.selection.is_some() || self.pick_grid().is_some())
            })
    }

    /// Read which sigils and curses change the detail card: a face-up
    /// monster on either field as it is, one the human could play as if they
    /// did now.
    fn refresh_changed_by(&mut self) {
        let field = self.detail_at.filter(|&r| {
            r.loc == Location::Monster && self.duel.field_card(r).is_some_and(|m| Some(m.card) == self.detail && m.position.is_face_up())
        });
        let Some(id) = self.detail.filter(|_| field.is_some() || self.detail_previewed()) else {
            self.changed_by = None;
            return;
        };
        if self.changed_by.as_ref().is_some_and(|(v, c, at, _)| (*v, *c, *at) == (self.version, id, self.detail_at)) {
            return;
        }
        let by = match field {
            Some(r) => self.duel.sigils_on(r),
            None => self.duel.sigils_on_preview(HUMAN, id, self.detail_at.filter(|r| r.player == HUMAN && self.duel.card_at(*r) == Some(id))),
        };
        self.changed_by = Some((self.version, id, self.detail_at, by));
    }

    /// The sigils and curses changing the detail card, as last read by
    /// [`Battle::refresh_preview`].
    pub fn detail_changed_by(&self) -> impl Iterator<Item = &SigilBadge> {
        let by = self.changed_by.as_ref().filter(|x| self.detail == Some(x.1) && self.detail_at == x.2).map_or(&[][..], |x| &x.3);
        by.iter().filter_map(|&c| self.sigil_badge(c))
    }

    /// Read the detail card's ATK/DEF as if the human played it now (with
    /// sigils, curses, Field Spells and other cards' effects), once per
    /// card and change of the scene.
    pub fn refresh_preview(&mut self) {
        self.refresh_changed_by();
        let Some(id) = self.detail.filter(|_| self.detail_previewed()) else {
            self.preview = None;
            return;
        };
        if self.preview.is_some_and(|(v, c, _)| v == self.version && c == id) {
            return;
        }
        self.preview = Some((self.version, id, self.duel.preview_stats(HUMAN, id)));
    }

    /// The detail card's ATK/DEF if the human played it now (as last read
    /// by [`Battle::refresh_preview`]).
    pub fn detail_preview(&self) -> Option<(i32, i32)> {
        let (_, id, stats) = self.preview?;
        (self.detail == Some(id) && self.detail_previewed()).then_some(stats).flatten()
    }

    /// The detail card with the Level, Type and Attribute it has now, while
    /// it is a face-up monster on the field or in the human's hand. Of
    /// several, its own stays if it still has it.
    pub fn detail_field_card(&self, card: &duel_core::CardData) -> Option<duel_core::CardData> {
        let r = self.detail_at.filter(|_| card.is_monster())?;
        let shown = match r.loc {
            Location::Monster => self.duel.field_card(r).is_some_and(|m| Some(m.card) == self.detail && m.position.is_face_up()),
            Location::Hand => r.player == HUMAN && self.duel.card_at(r) == self.detail,
            _ => false,
        };
        if !shown {
            return None;
        }
        let of = |own: &Option<String>, now: Vec<String>| match own {
            Some(x) if now.is_empty() || now.iter().any(|n| n.eq_ignore_ascii_case(x)) => Some(x.clone()),
            _ => now.first().cloned(),
        };
        let mut c = card.clone();
        c.level = self.duel.level_of(r);
        c.race = of(&card.race, self.duel.races_of(r));
        c.attribute = of(&card.attribute, self.duel.attributes_of(r));
        Some(c)
    }

    /// The detail card's ATK/DEF on the field now (with equips, field
    /// spells and sigils), while it is still a visible monster there.
    pub fn detail_field_stats(&self) -> Option<(i32, i32)> {
        let r = self.detail_at.filter(|r| r.loc == Location::Monster)?;
        let m = self.duel.field_card(r)?;
        (Some(m.card) == self.detail && (m.position.is_face_up() || r.player == HUMAN)).then(|| (self.duel.atk(r), self.duel.def(r)))
    }
}

/// What activating the card at `source` does: activate at once, or pick
/// targets among `acts` first. Only one way to activate it (one card it
/// can choose, Elegant Egotist with one Harpie): at once, nothing to ask.
/// Activating `source` with one of `acts`: a target selection when there is
/// a choice, else the action at once. The player always picks what touches
/// the board (or a hand or GY), even the only choice; only the one card a
/// Deck can give goes at once. `select`: the effect asks to pick even then
/// (YGOScript `target(..., select = true)`).
/// `obvious`: the monster the window answers (summoned, or attacking). An
/// effect that can only target that one monster (Trap Hole, Magic Cylinder)
/// goes at once: the player chose it by activating in answer to it.
fn activation(source: CardRef, acts: Vec<Action>, select: bool, obvious: Option<CardRef>) -> Option<Then> {
    let first = acts.first()?.clone();
    if !select && acts.len() == 1 && obvious.is_some_and(|o| matches!(&first, Action::Activate { targets, .. } if targets.as_slice() == [o])) {
        return Some(Then::Apply(first));
    }
    let board = acts
        .iter()
        .any(|a| matches!(a, Action::Activate { targets, .. } if targets.iter().any(|r| !matches!(r.loc, Location::Deck | Location::Extra))));
    let targeted = (acts.len() > 1 || select || board) && acts.iter().any(|a| matches!(a, Action::Activate { targets, .. } if !targets.is_empty()));
    Some(if targeted { Then::Select(Selection::targets(source, acts)) } else { Then::Apply(first) })
}

impl Battle {
    /// Whether activating `source` must show its target pick even with
    /// one choice (see [`activation`]).
    fn always_select(&self, source: CardRef) -> bool {
        self.duel.choices(source).iter().any(|c| c.select)
    }
}

/// The human's card an action is about (what you click to get it).
fn action_subject(a: &Action) -> Option<CardRef> {
    Some(match a {
        Action::NormalSummon { hand_idx, .. }
        | Action::SetMonster { hand_idx, .. }
        | Action::SetSpellTrap { hand_idx } => duel_core::action::summon_ref(HUMAN, *hand_idx),
        Action::FlipSummon { zone } | Action::ChangePosition { zone } => CardRef::monster(HUMAN, *zone),
        Action::Attack { attacker, .. } => CardRef::monster(HUMAN, *attacker),
        Action::Activate { source, .. } => *source,
        _ => return None,
    })
}

/// The monster a summon's tribute index names: one of your zones, or
/// (`MONSTER_ZONES + z`) the opponent's zone `z`, tributed as if yours
/// (Soul Exchange).
fn tribute_ref(z: usize) -> CardRef {
    duel_core::action::tribute_ref(HUMAN, z)
}

#[cfg(test)]
mod tests;
