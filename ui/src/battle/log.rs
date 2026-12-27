//! The duel log (turns, the steps in them and what each step did), the
//! result text, and card names and text.
//!
//! A step is one action (a summon, an activation, a pass that resolves a
//! chain...) and everything it caused; a new turn starts a new step. Lines
//! keep players and cards apart from their words ([`Seg`]), so names are
//! put in when the log is drawn (the human's character's name is set after
//! the duel's first events are logged) and cards can be lit up.

use duel_core::*;
use duel_core::engine::opponent;
use duel_core::state::Player;

use crate::scene::HUMAN;
use super::Battle;

/// A step's title for the next phase (renamed for the phase reached).
const NEXT_PHASE: &str = "Next phase";

/// At most this many steps are kept (the oldest turns go first).
pub(crate) const LOG_STEPS: usize = 1500;

/// A card's name and text for the detail panels (its kind and stats are
/// drawn with icons: `crate::widgets::card_icons::card_meta`).
pub struct CardInfo {
    pub name: String,
    pub text: String,
}

pub fn describe(c: &CardData) -> CardInfo {
    CardInfo {
        name: c.name.clone(),
        text: c.text.clone(),
    }
}

/// A piece of a log line.
#[derive(Debug, Clone, PartialEq)]
pub enum Seg {
    Text(String),
    /// A player's name.
    Who(PlayerId),
    /// A player's name as an owner: "Your", "Kaiba's".
    Whose(PlayerId),
    /// A card's name.
    Card(CardId),
}

/// How a line is coloured.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    Plain,
    /// A phase, a turn.
    Phase,
    /// A chain link, a chain resolving.
    Chain,
    /// Negated, destroyed, damage.
    Bad,
    /// LP gained.
    Good,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LogLine {
    pub segs: Vec<Seg>,
    pub tone: Tone,
    /// Under a chain link as it resolves.
    pub nested: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LogStep {
    /// Who acted (`None`: the duel itself, as a turn starts).
    pub actor: Option<PlayerId>,
    pub title: Vec<Seg>,
    pub lines: Vec<LogLine>,
    pub phase: Phase,
    /// LP afterwards.
    pub lp: [i32; 2],
}

impl LogStep {
    /// The cards named in the step, first mention first.
    pub fn cards(&self) -> Vec<CardId> {
        let mut out = Vec::new();
        for s in self.title.iter().chain(self.lines.iter().flat_map(|l| &l.segs)) {
            if let Seg::Card(c) = s
                && !out.contains(c)
            {
                out.push(*c);
            }
        }
        out
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct LogTurn {
    /// 0: before the first turn.
    pub turn: u32,
    pub player: Option<PlayerId>,
    pub steps: Vec<LogStep>,
}

/// The whole duel's log, turn by turn.
#[derive(Debug, Clone, Default)]
pub struct DuelLog {
    pub turns: Vec<LogTurn>,
    /// The chain resolving has this many links (from `ChainResolving`).
    chain: usize,
}

impl DuelLog {
    /// Every step, in order: (turn index, step index).
    pub fn steps(&self) -> Vec<(usize, usize)> {
        self.turns.iter().enumerate().flat_map(|(t, turn)| (0..turn.steps.len()).map(move |s| (t, s))).collect()
    }

    pub fn step(&self, at: (usize, usize)) -> Option<&LogStep> {
        self.turns.get(at.0)?.steps.get(at.1)
    }

    pub fn last(&self) -> Option<(usize, usize)> {
        self.steps().last().copied()
    }

    fn len(&self) -> usize {
        self.turns.iter().map(|t| t.steps.len()).sum()
    }

    fn turn_mut(&mut self) -> &mut LogTurn {
        if self.turns.is_empty() {
            self.turns.push(LogTurn { turn: 0, player: None, steps: Vec::new() });
        }
        self.turns.last_mut().expect("one turn")
    }

    /// Keep the step if it says anything.
    fn push(&mut self, mut step: LogStep) {
        if step.lines.is_empty() {
            return;
        }
        // Moving on a phase: named after the phase it got to.
        if matches!(step.title.as_slice(), [Seg::Text(s)] if s == NEXT_PHASE)
            && let Some(phase) = step.lines.iter().filter(|l| l.tone == Tone::Phase).find_map(|l| match l.segs.as_slice() {
                [Seg::Text(s)] if s.ends_with(" Phase") => Some(s.clone()),
                _ => None,
            })
        {
            step.title = vec![t(format!("To the {phase}"))];
        }
        self.turn_mut().steps.push(step);
        while self.len() > LOG_STEPS && self.turns.len() > 1 {
            self.turns.remove(0);
        }
    }

    /// An engine error, as a step of its own.
    pub fn error(&mut self, actor: Option<PlayerId>, text: String, phase: Phase, lp: [i32; 2]) {
        let line = LogLine { segs: vec![Seg::Text(format!("Engine error: {text}"))], tone: Tone::Bad, nested: false };
        self.push(LogStep { actor, title: vec![Seg::Text("Error".into())], lines: vec![line], phase, lp });
    }
}

fn t(s: impl Into<String>) -> Seg {
    Seg::Text(s.into())
}

/// `cards` as a list: `A, B and C`.
fn list(cards: Vec<Seg>) -> Vec<Seg> {
    let n = cards.len();
    let mut out = Vec::new();
    for (i, c) in cards.into_iter().enumerate() {
        if i > 0 {
            out.push(t(if i + 1 == n { " and " } else { ", " }));
        }
        out.push(c);
    }
    out
}

/// Whose zone, for names looked up in the field as it was before a step
/// and as it is after it.
struct Fields<'a> {
    before: &'a [Player; 2],
    after: &'a Duel,
}

impl Fields<'_> {
    /// The card at `r`, after the step or (gone since) before it, and
    /// whether it is face-up there.
    fn at(&self, r: CardRef) -> Option<(CardId, bool)> {
        let look = |p: &Player| -> Option<(CardId, bool)> {
            match r.loc {
                Location::Monster => p.monsters.get(r.idx)?.as_ref().map(|f| (f.card, f.position.is_face_up())),
                Location::SpellTrap => p.spell_traps.get(r.idx)?.as_ref().map(|f| (f.card, f.position.is_face_up())),
                Location::FieldZone => p.field_zone.as_ref().map(|f| (f.card, f.position.is_face_up())),
                Location::Hand => p.hand.get(r.idx).map(|&c| (c, false)),
                Location::Grave => p.graveyard.get(r.idx).map(|&c| (c, true)),
                Location::Banished => p.banished.get(r.idx).map(|&c| (c, !self.after.banished_face_down(r))),
                Location::Deck => p.deck.get(r.idx).map(|&c| (c, false)),
                Location::Extra => p.extra.get(r.idx).map(|&c| (c, false)),
                Location::Sigil => p.sigils.get(r.idx).map(|c| (c.id, true)),
            }
        };
        look(&self.after.players[r.player]).or_else(|| look(&self.before[r.player]))
    }

    /// A card at `r` as the human may know it: its name, or what it is.
    fn shown(&self, r: CardRef) -> Seg {
        match self.at(r) {
            Some((c, up)) if up || r.player == HUMAN => Seg::Card(c),
            _ => t(match r.loc {
                Location::Monster => "a Set monster",
                Location::SpellTrap => "a Set card",
                Location::Hand => "a card in hand",
                _ => "a card",
            }),
        }
    }
}

impl Battle {
    pub(crate) fn card_name(&self, id: CardId) -> String {
        self.duel
            .card(id)
            .map(|c| c.name.clone())
            .unwrap_or_else(|| format!("#{id}"))
    }

    pub fn result_text(&self) -> Option<String> {
        Some(match self.duel.result? {
            DuelResult::Draw => "Draw".into(),
            DuelResult::Win { winner, reason } => {
                let why = match reason {
                    WinReason::LifePoints => "LP reached 0",
                    WinReason::DeckOut => "deck out",
                    WinReason::TurnLimit => "turn limit",
                    WinReason::Exodia => "Exodia the Forbidden One",
                    WinReason::FinalCountdown => "Final Countdown",
                    WinReason::DestinyBoard => "Destiny Board",
                    WinReason::CardEffect => "card effect",
                    WinReason::Surrender if winner == HUMAN => "opponent surrendered",
                    WinReason::Surrender => "surrendered",
                };
                let who = if winner == HUMAN { "You win!" } else { "You lose" };
                format!("{who} ({why})")
            }
        })
    }

    /// What `a` does, as its step's title, worded for the player about to
    /// take it (read before it is applied).
    pub(crate) fn action_title(&self, a: &Action) -> Vec<Seg> {
        let d = &self.duel;
        let p = d.prompt().player;
        let f = Fields { before: &d.players, after: d };
        let hand = |i: usize| -> Seg {
            match d.card_at(duel_core::action::summon_ref(p, i)) {
                Some(c) => Seg::Card(c),
                None => t("a card"),
            }
        };
        let monster = |z: usize| f.shown(CardRef::monster(p, z));
        let tributing = |tributes: &[usize]| -> Vec<Seg> {
            if tributes.is_empty() {
                return Vec::new();
            }
            let names = tributes.iter().map(|&z| f.shown(duel_core::action::tribute_ref(p, z))).collect();
            let mut v = vec![t(" (Tributing ")];
            v.extend(list(names));
            v.push(t(")"));
            v
        };
        let mut v = match a {
            Action::NextPhase => vec![t(NEXT_PHASE)],
            Action::ToEndPhase => vec![t("Go to the End Phase")],
            Action::EndTurn => vec![t("End the turn")],
            Action::NormalSummon { hand_idx, tributes } => {
                let mut v = vec![t("Normal Summon "), hand(*hand_idx)];
                if *hand_idx >= duel_core::action::GRAVE_HAND {
                    v.push(t(" from the GY"));
                }
                v.extend(tributing(tributes));
                v
            }
            Action::SetMonster { hand_idx, tributes } => {
                let mut v = if p == HUMAN { vec![t("Set "), hand(*hand_idx)] } else { vec![t("Set a monster")] };
                v.extend(tributing(tributes));
                v
            }
            Action::FlipSummon { zone } => vec![t("Flip Summon "), Seg::Card(f.at(CardRef::monster(p, *zone)).map_or(0, |c| c.0))],
            Action::ChangePosition { zone } => vec![t("Change the position of "), monster(*zone)],
            Action::SetSpellTrap { hand_idx } => {
                if p == HUMAN {
                    vec![t("Set "), hand(*hand_idx)]
                } else {
                    vec![t("Set a Spell/Trap")]
                }
            }
            Action::Activate { source, .. } => {
                let card = f.at(*source).map(|(c, _)| Seg::Card(c)).unwrap_or_else(|| t("a card"));
                vec![t("Activate "), card]
            }
            Action::Attack { attacker, target } => {
                let mut v = vec![t("Attack with "), monster(*attacker)];
                match target {
                    AttackTarget::Direct => v.push(t(" directly")),
                    AttackTarget::Monster(z) => {
                        v.push(t(" → "));
                        v.push(f.shown(CardRef::monster(opponent(p), *z)));
                    }
                }
                v
            }
            Action::Pass => vec![t("Pass")],
            Action::ChoosePlayer { opponent } => vec![t(if *opponent { "Their opponent" } else { "Themself" })],
            Action::CallCoin { heads } => vec![t(format!("Call {}", if *heads { "Heads" } else { "Tails" }))],
            Action::Answer { yes } => vec![t(if *yes { "Yes" } else { "No" })],
            Action::Declare { index } => vec![t(format!("Declare option {}", index + 1))],
            Action::DeclareName { card } => vec![t(format!("Declare \u{201c}{}\u{201d}", self.duel.card(*card).map_or("?", |c| c.name.as_str())))],
            Action::ChoosePosition { defense } => vec![t(format!("{} Position", if *defense { "Defense" } else { "Attack" }))],
            Action::Pick { card } => {
                let hidden = card.player != HUMAN && matches!(card.loc, Location::Hand | Location::Deck);
                let c = if hidden { t("a card") } else { f.shown(*card) };
                vec![t("Choose "), c]
            }
        };
        // A face-down card being activated has no name until it flips.
        for s in &mut v {
            if *s == Seg::Card(0) {
                *s = t("a card");
            }
        }
        v
    }

    /// Log one step: `title`, done by `actor`, and the `events` it caused,
    /// with `before` the players as they were before it.
    pub(crate) fn record_step(&mut self, actor: Option<PlayerId>, title: Vec<Seg>, events: &[Event], before: &[Player; 2]) {
        self.stats.tally(events, HUMAN, self.duel.db());
        self.stats.observe(&self.duel, HUMAN);
        let lp = [0, 1].map(|p| self.duel.players[p].lp);
        let phase = self.duel.phase;
        let mut step = LogStep { actor, title, lines: Vec::new(), phase, lp };
        let mut nested = false;
        for e in events {
            // A new turn: what came before stays in the last one.
            if let Event::TurnStart { turn, player } = e {
                let done = std::mem::replace(
                    &mut step,
                    LogStep { actor: None, title: vec![t(format!("Turn {turn} begins"))], lines: Vec::new(), phase, lp },
                );
                self.log.push(done);
                self.log.turns.push(LogTurn { turn: *turn, player: Some(*player), steps: Vec::new() });
                nested = false;
                continue;
            }
            let Some((segs, tone)) = self.event_line(e, before) else { continue };
            match e {
                Event::ChainLink { .. } => {
                    step.lines.push(LogLine { segs, tone, nested: false });
                    nested = true;
                }
                Event::ChainResolving { .. } | Event::PhaseChanged { .. } | Event::DuelEnd { .. } => {
                    nested = false;
                    step.lines.push(LogLine { segs, tone, nested: false });
                }
                _ => step.lines.push(LogLine { segs, tone, nested }),
            }
        }
        self.log.push(step);
    }

    /// One event as a line, or `None` for one not worth a line.
    fn event_line(&mut self, e: &Event, before: &[Player; 2]) -> Option<(Vec<Seg>, Tone)> {
        let f = Fields { before, after: &self.duel };
        let who = |p: &PlayerId| Seg::Who(*p);
        let whose = |p: &PlayerId| Seg::Whose(*p);
        let card = |c: &CardId| Seg::Card(*c);
        let plain = |v: Vec<Seg>| Some((v, Tone::Plain));
        let bad = |v: Vec<Seg>| Some((v, Tone::Bad));
        match e {
            Event::DuelStart { first_player } => plain(vec![t("Duel start: "), who(first_player), t(" goes first")]),
            Event::TurnStart { .. } => None,
            Event::PhaseChanged { phase, .. } => Some((vec![t(format!("{} Phase", phase.label()))], Tone::Phase)),
            // Time Seal, Solomon's Lawbook.
            Event::PhaseSkipped { player, phase } => plain(vec![who(player), t(format!(" skipped the {} Phase", phase.label()))]),
            // The opening hands.
            Event::Draw { .. } if self.log.turns.last().is_none_or(|t| t.turn == 0) => None,
            Event::Draw { player, card: c } => {
                if *player == HUMAN {
                    plain(vec![who(player), t(" drew "), card(c)])
                } else {
                    plain(vec![who(player), t(" drew a card")])
                }
            }
            Event::Summon { player, card: c, set: true, .. } => {
                if *player == HUMAN {
                    plain(vec![who(player), t(" Set "), card(c)])
                } else {
                    plain(vec![who(player), t(" Set a monster")])
                }
            }
            Event::Summon { player, card: c, .. } => plain(vec![who(player), t(" Normal Summoned "), card(c)]),
            Event::FlipSummon { player, card: c, .. } => plain(vec![who(player), t(" Flip Summoned "), card(c)]),
            Event::PositionChanged { player, zone, position } => {
                let c = f.shown(CardRef::monster(*player, *zone));
                let pos = if position.is_attack() {
                    "Attack Position"
                } else if position.is_face_up() {
                    "Defense Position"
                } else {
                    "face-down Defense Position"
                };
                plain(vec![who(player), t(" changed "), c, t(format!(" to {pos}"))])
            }
            Event::SetSpellTrap { player, card: c, .. } => {
                if *player == HUMAN && *c != 0 {
                    plain(vec![who(player), t(" Set "), card(c)])
                } else {
                    plain(vec![who(player), t(" Set a card")])
                }
            }
            Event::Applies { player, card: c, .. } => plain(vec![whose(player), t(" "), card(c), t("'s effect applied")]),
            Event::Activate { player, card: c, targets, link, .. } => {
                let mut v = Vec::new();
                if *link > 0 {
                    v.push(t(format!("Chain Link {link}: ")));
                }
                v.extend([who(player), t(" activated "), card(c)]);
                if !targets.is_empty() {
                    v.push(t(", targeting "));
                    v.extend(list(targets.iter().map(|&r| f.shown(r)).collect()));
                }
                Some((v, if *link > 0 { Tone::Chain } else { Tone::Plain }))
            }
            Event::ChainResolving { links } => {
                self.log.chain = *links;
                (*links > 1).then(|| (vec![t(format!("The chain of {links} links resolves, last first"))], Tone::Chain))
            }
            Event::ChainLink { player, card: c, link, negated } => {
                // One link alone: its effects need no heading.
                if self.log.chain <= 1 && !negated {
                    return None;
                }
                let mut v = vec![t(format!("Chain Link {link}: ")), whose(player), t(" "), card(c)];
                v.push(t(if *negated { " (negated, no effect)" } else { " resolves" }));
                Some((v, Tone::Chain))
            }
            Event::Negated { player, card: c, by } => {
                let mut v = vec![whose(player), t(" "), card(c), t(" was negated")];
                if let Some(by) = by {
                    v.extend([t(" by "), card(by)]);
                }
                bad(v)
            }
            Event::Equip { card: c, to, .. } => plain(vec![card(c), t(" was equipped to "), f.shown(*to)]),
            Event::Tribute { player, card: c } => plain(vec![who(player), t(" Tributed "), card(c)]),
            Event::Attack { player, attacker, target } => {
                let a = f.shown(CardRef::monster(*player, *attacker));
                match target {
                    AttackTarget::Direct => plain(vec![a, t(" attacks directly")]),
                    AttackTarget::Monster(z) => plain(vec![a, t(" attacks "), f.shown(CardRef::monster(opponent(*player), *z))]),
                }
            }
            Event::AttackChanged { player, attacker, target, own } => {
                let a = f.shown(CardRef::monster(*player, *attacker));
                match target {
                    AttackTarget::Direct => plain(vec![a, t(" now attacks directly")]),
                    AttackTarget::Monster(z) => {
                        let side = if *own { *player } else { opponent(*player) };
                        plain(vec![a, t(" now attacks "), f.shown(CardRef::monster(side, *z))])
                    }
                }
            }
            Event::AttackNegated { player } => bad(vec![whose(player), t(" attack was negated")]),
            Event::Flip { card: c, .. } => plain(vec![card(c), t(" was flipped face-up")]),
            Event::Destroyed { player, card: c, battle } => {
                bad(vec![whose(player), t(" "), card(c), t(if *battle { " was destroyed by battle" } else { " was destroyed" })])
            }
            Event::SentToGrave { player, card: c } => plain(vec![whose(player), t(" "), card(c), t(" went to the GY")]),
            Event::Discard { player, card: c } => plain(vec![who(player), t(" discarded "), card(c)]),
            Event::LpChanged { player, delta, lp, battle, .. } => {
                let (verb, tone) = match (*delta < 0, *battle) {
                    (true, true) => ("took", Tone::Bad),
                    (true, false) => ("lost", Tone::Bad),
                    (false, _) => ("gained", Tone::Good),
                };
                let what = if *battle { "battle damage" } else { "LP" };
                Some((vec![who(player), t(format!(" {verb} {} {what} (LP {lp})", delta.abs()))], tone))
            }
            Event::SpecialSummon { player, card: c, .. } => plain(vec![who(player), t(" Special Summoned "), card(c)]),
            Event::FusionSummon { player, card: c, .. } => plain(vec![who(player), t(" Fusion Summoned "), card(c)]),
            Event::RitualSummon { player, card: c, .. } => plain(vec![who(player), t(" Ritual Summoned "), card(c)]),
            Event::ReturnedToHand { player, card: c } => plain(vec![whose(player), t(" "), card(c), t(" returned to the hand")]),
            Event::ReturnedToExtra { player, card: c } => {
                plain(vec![whose(player), t(" "), card(c), t(" returned to the Extra Deck")])
            }
            Event::Banished { player, card: c, by } => {
                let mut v = vec![whose(player), t(" "), card(c), t(" was banished")];
                if by != player {
                    v.extend([t(" by "), who(by)]);
                }
                plain(v)
            }
            Event::BanishedFaceDown { player } => plain(vec![who(player), t(" banished a card face-down")]),
            // The attack's line says who fought; what came of it follows.
            Event::FieldActivated { .. } | Event::Battled { .. } => None,
            Event::Placed { player, card: c } => plain(vec![who(player), t(" placed "), card(c), t(" face-up")]),
            Event::HandRevealed { player, cards } => {
                let mut v = vec![whose(player), t(" hand was revealed: ")];
                if cards.is_empty() {
                    v.push(t("nothing"));
                } else {
                    v.extend(list(cards.iter().map(card).collect()));
                }
                plain(v)
            }
            Event::Revealed { player, card: c } => plain(vec![who(player), t(" revealed "), card(c)]),
            // Only the viewer is told which card; the other player, where.
            Event::Looked { viewer, player, loc, card: c } => {
                let place = if matches!(*loc, Location::Deck) { "Deck" } else { "hand" };
                if *viewer == HUMAN {
                    plain(vec![who(viewer), t(" looked at "), card(c), t(format!(" in {} {place}", if *player == HUMAN { "your" } else { "their" }))])
                } else {
                    plain(vec![who(viewer), t(format!(" looked at a card in {} {place}", if *player == HUMAN { "your" } else { "their" }))])
                }
            }
            Event::DuelEnd { .. } => Some((vec![t(self.result_text().unwrap_or_default())], Tone::Phase)),
            Event::CoinToss { player, results } => {
                plain(vec![who(player), t(format!(" tossed: {}", crate::fx::coin_faces(results, ", ")))])
            }
            Event::CoinCalled { player, heads } => plain(vec![who(player), t(format!(" called {}", crate::fx::coin_face(*heads)))]),
            Event::Declared { player, card: c, label } => plain(vec![
                who(player),
                t(format!(" declared {} for ", crate::fx::declared_label(*player, label))),
                card(c),
            ]),
            Event::TurnSkipped { player } => bad(vec![whose(player), t(" turn is skipped")]),
            Event::ControlChanged { player, card: c, .. } => plain(vec![who(player), t(" took control of "), card(c)]),
            Event::AddedToHand { player, card: c } => plain(vec![who(player), t(" added "), card(c), t(" to the hand")]),
            Event::ReturnedToDeck { player, card: c, bottom } => {
                let shown = if *player == HUMAN { card(c) } else { t("a card") };
                plain(vec![who(player), t(" put "), shown, t(if *bottom { " on the bottom of the Deck" } else { " on top of the Deck" })])
            }
            Event::DeckShuffled { player } => plain(vec![who(player), t(" shuffled the Deck")]),
            Event::BattlePhaseEnded { player } => plain(vec![whose(player), t(" Battle Phase ended")]),
            Event::DamageCut { player, full, left, by, .. } => {
                let mut v = vec![who(player), t(if *left == 0 { format!(" took none of the {full} damage (") } else { format!(" took {left} of the {full} damage (") })];
                v.extend(by.iter().enumerate().flat_map(|(i, c)| [t(if i > 0 { ", " } else { "" }), card(c)]));
                v.push(t(")"));
                plain(v)
            }
            // (Said by what follows: the damage, or the card's way.)
            Event::ClockStruck { .. } => return None,
            Event::TurnedAround { player, card: c, gain, cost } => {
                let what = match (gain, cost) {
                    (true, false) => " gained LP instead of taking damage (",
                    (true, true) => " gained LP instead of paying LP (",
                    _ => " took damage instead of gaining LP (",
                };
                plain(vec![who(player), t(what), card(c), t(")")])
            }
            Event::Counted { player, card: c, by, n, of } => plain(vec![card(by), t(format!(" counts {n} of {of}: ")), whose(player), t(" "), card(c)]),
            Event::Saved { player, card: c, battle, by, .. } => plain(vec![whose(player), t(" "), card(c), t(if *battle { " was not destroyed by battle (" } else { " was not destroyed (" }), card(by), t(")")]),
            Event::SigilApplied { player, card: c } => plain(vec![whose(player), t(" "), card(c), t(" takes effect")]),
            Event::SavedAtZero { player, card: c, lp, .. } => plain(vec![whose(player), t(" LP became "), t(format!("{lp} instead of 0 (")), card(c), t(")")]),
            Event::DiceRolled { player, result } => plain(vec![who(player), t(format!(" rolled a {result}"))]),
        }
    }

    /// `segs` as plain text, names put in.
    #[cfg_attr(not(any(test, feature = "control")), allow(dead_code))]
    pub fn log_text(&self, segs: &[Seg]) -> String {
        segs.iter()
            .map(|s| match s {
                Seg::Text(s) => s.clone(),
                Seg::Who(p) => self.name(*p),
                Seg::Whose(p) => self.possessive(*p),
                Seg::Card(c) => self.card_name(*c),
            })
            .collect()
    }

    /// "Your", or a name with "'s".
    pub fn possessive(&self, p: PlayerId) -> String {
        match self.name(p) {
            n if n == "You" => "Your".into(),
            n if n.ends_with('s') => format!("{n}'"),
            n => format!("{n}'s"),
        }
    }

    pub fn card_info(&self, id: CardId) -> Option<CardInfo> {
        self.duel.card(id).map(describe)
    }
}

impl Battle {
    /// Open the duel information screen (Y) on its log, or close it.
    pub fn toggle_log_view(&mut self) {
        self.log_view = match self.log_view {
            Some(_) => None,
            None => Some(super::LogView { tab: super::LogTab::Log, at: None }),
        };
        self.version += 1;
    }

    /// LB / RB: the tab `d` along, wrapping.
    pub fn cycle_log_tab(&mut self, d: isize) {
        let Some(v) = &mut self.log_view else { return };
        let tabs = super::LogTab::ALL;
        let i = tabs.iter().position(|&t| t == v.tab).unwrap_or(0) as isize;
        v.tab = tabs[(i + d).rem_euclid(tabs.len() as isize) as usize];
        self.version += 1;
    }

    /// The log step picked: the one asked for, else the latest.
    pub fn log_at(&self) -> Option<(usize, usize)> {
        let at = self.log_view.and_then(|v| v.at).filter(|&at| self.log.step(at).is_some());
        at.or_else(|| self.log.last())
    }

    /// Up / down: the step `d` along (stops at the ends).
    pub fn step_log(&mut self, d: isize) -> bool {
        let steps = self.log.steps();
        let Some(cur) = self.log_at() else { return false };
        let i = steps.iter().position(|&s| s == cur).unwrap_or(0) as isize;
        let j = (i + d).clamp(0, steps.len() as isize - 1) as usize;
        self.pick_log(steps[j], i as usize != j)
    }

    /// Left / right: the first step of the turn `d` along (left on a turn's
    /// later step: its first).
    pub fn step_log_turn(&mut self, d: isize) -> bool {
        let Some((turn, step)) = self.log_at() else { return false };
        let has_steps = |t: usize| self.log.turns.get(t).is_some_and(|x| !x.steps.is_empty());
        let target = if d < 0 && step > 0 {
            Some(turn)
        } else if d < 0 {
            (0..turn).rev().find(|&t| has_steps(t))
        } else {
            (turn + 1..self.log.turns.len()).find(|&t| has_steps(t))
        };
        match target {
            Some(t) => self.pick_log((t, 0), (t, 0) != (turn, step)),
            None => false,
        }
    }

    fn pick_log(&mut self, at: (usize, usize), moved: bool) -> bool {
        if let Some(v) = &mut self.log_view {
            v.at = Some(at);
            self.version += 1;
        }
        moved
    }
}
