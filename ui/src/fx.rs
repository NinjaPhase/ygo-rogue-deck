//! The duel's effects timeline, modelled on EDOPro's message handling
//! (`gframe/duelclient.cpp`): each engine event becomes a short cue (a
//! banner, a card showcase, the attack arrow, a destroyed card fading, an LP
//! change) played one after another, each starting its sound as it begins.
//! The duel waits for the cues: the AI and the human act only once
//! [`Fx::busy`] is false.

use std::collections::VecDeque;
use std::time::{Duration, Instant};

use duel_core::state::{FieldCard, Player};
use duel_core::*;

use crate::scene::HUMAN;
use crate::sound::Sfx;

const BANNER: Duration = Duration::from_millis(700);
const PHASE_BANNER: Duration = Duration::from_millis(550);
const SHOWCASE: Duration = Duration::from_millis(650);
/// Long enough for the activation boom's four steps and fade.
const ACTIVATE: Duration = Duration::from_millis(900);
const ATTACK: Duration = Duration::from_millis(700);
const LP: Duration = Duration::from_millis(800);
/// A direct attack's damage: the field shakes this far, this long.
const SHAKE_PX: f32 = 14.0;
const SHAKE_SECS: f32 = 0.45;
/// A card flying from where it was to the graveyard.
const TO_GRAVE: Duration = Duration::from_millis(350);
/// A discard leaving the hand; shorter than its flight, so several
/// discards go one just after another.
const DISCARD: Duration = Duration::from_millis(250);
/// One coin's flip and landing; each extra coin starts [`COIN_STAGGER`]
/// after the one before.
pub const COIN: Duration = Duration::from_millis(1600);
pub const COIN_STAGGER: Duration = Duration::from_millis(250);
/// A Token leaving the field: it breaks up where it stood (it has no GY
/// to fly to).
const TOKEN_GONE: Duration = Duration::from_millis(600);
/// Counters and turn timers changing: the cards pop, a chip rises.
const TICKS: Duration = Duration::from_millis(1000);
/// A die tumbling and settling, then its result held while the monsters'
/// ATK/DEF change.
const DICE: Duration = Duration::from_millis(2400);
/// How far through the dice cue the die lands (0..1): the monsters'
/// ATK/DEF are shown as they were until then.
pub const DICE_LAND: f32 = 0.4;
/// The gap between drawn cards leaving the Deck: shorter than their flight
/// ([`crate::scene::anim::DRAW`]), so an opening hand deals out quickly.
const DRAW: Duration = Duration::from_millis(120);
/// A monster turning over or to another position.
const TURN: Duration = Duration::from_millis(350);
/// The equip mark's flight to its monster.
const EQUIP_FLY: Duration = Duration::from_millis(500);
/// The materials' spiral, the burst and the Fusion Monster's reveal.
pub const FUSION: Duration = Duration::from_millis(2600);

/// How a card is shown big beside the field.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShowStyle {
    /// Faded in with a white boom over it, then faded out.
    Activate,
    /// Faded in, held, faded out fast.
    Summon,
    /// A Flip Summon: as `Summon`, but left out for a monster with a FLIP
    /// effect, whose activation is shown instead (see
    /// [`Fx::drop_flip_shows`]).
    FlipSummon,
    /// A card shown, not activated (a Set card revealed): as `Summon`, no
    /// activation boom.
    Reveal,
}

#[derive(Debug, Clone, PartialEq)]
pub enum CueKind {
    /// Text sliding across the field: a new turn or phase, the result.
    Banner(String),
    /// A card shown big; `glow` is the zone that lights up (activations).
    Showcase {
        card: CardId,
        style: ShowStyle,
        glow: Option<CardRef>,
        /// A Special Summon's zone: the monster is left out of it until
        /// this has played (shown, then it lands), so several summoned at
        /// once (Scapegoat's Sheep) arrive one by one.
        at: Option<CardRef>,
        /// A Token: what summoned it (`FieldCard::token_from`), for its
        /// artwork (each Sheep its own colour).
        token_from: Option<(CardId, u8)>,
    },
    /// The attack arrow; `to` is `None` for a direct attack. `strike`: the
    /// attacker hits its target (not yet at a face-down one: it strikes
    /// once the target has been flipped).
    Attack { from: CardRef, to: Option<CardRef>, strike: bool },
    /// A player's LP changing.
    /// `shake`: battle damage from a direct attack (the screen shakes).
    Lp { player: PlayerId, from: i32, to: i32, shake: bool },
    /// A card leaving a field zone for the graveyard (destroyed, tributed,
    /// resolved); it stays drawn in the zone until this starts.
    ToGrave(Ghost),
    /// Coins flipping and landing on `results`, side by side.
    Coin { results: Vec<bool> },
    /// `player`'s die tumbling and landing on `result` (1 to 6).
    Dice { player: PlayerId, result: u8 },
    /// A card leaving the Deck for the hand; it is left out of the hand
    /// until this starts.
    Draw(Drawn),
    /// Counters or turn timers changing on field cards, all at once: each
    /// card pops and its number rolls (see `docs/design/ui-themes/counters.js`).
    Ticks(Vec<Tick>),
    /// A monster turning: changing battle position or flipping face-up.
    /// Until this starts it is drawn as it was (`defense`, `face_down`),
    /// so it turns after the activation that turned it.
    Turn { at: CardRef, defense: bool, face_down: bool },
    /// The equip mark flying from an Equip Card's zone to its monster,
    /// whose own mark waits until this has played.
    EquipFly { from: CardRef, to: CardRef },
    /// A Fusion Summon: the materials spiral into the middle and fuse,
    /// the Fusion Monster is revealed, then fades. `at`: its zone, left
    /// empty until this has played (as a Special Summon's showcase).
    Fusion { materials: Vec<CardId>, card: CardId, at: Option<CardRef> },
    /// A monster flying from one Monster Zone to another (Change of Heart:
    /// to the other side of the field, and back). It is drawn where it was
    /// (`from`) until this starts, then flies to `to`, which stays empty
    /// till then.
    Fly { from: Ghost, to: CardRef },
    /// Only a sound.
    Sound,
}

/// Which badge on a field card a number is shown in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Badge {
    /// A turn timer: a lasting card's, or a dooming equip's.
    Timer,
    /// A doomed monster's turns left.
    Doom,
    /// Counters on it (Spell Counters or others).
    Counter,
}

/// A number on a field card changing from `from` to `to`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Tick {
    pub at: CardRef,
    pub badge: Badge,
    pub from: u32,
    pub to: u32,
    /// The timer's turns in all, or the counters' limit.
    pub max: Option<u32>,
    /// Spell Counters (not other counters).
    pub spell: bool,
    /// The card it is on.
    pub card: CardId,
}

/// A field card's marks, for [`Fx::push_ticks`]: where, which card, what.
pub type FieldMarks = (CardRef, CardId, Marks);

#[derive(Debug, Clone, PartialEq)]
pub struct Cue {
    pub kind: CueKind,
    pub dur: Duration,
    pub sfx: Option<Sfx>,
}

impl Cue {
    fn new(kind: CueKind, dur: Duration, sfx: Option<Sfx>) -> Self {
        Self { kind, dur, sfx }
    }
    fn sound(sfx: Sfx) -> Self {
        Self::new(CueKind::Sound, Duration::ZERO, Some(sfx))
    }
}

/// A card on its way to the graveyard, still drawn where it was: a field
/// zone, or (for a discard) a hand slot.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ghost {
    pub card: CardId,
    pub at: CardRef,
    pub defense: bool,
    pub face_down: bool,
    /// For a hand card: how many copies of it came earlier in the hand
    /// (its animation slot).
    pub nth: usize,
    /// A Token: it breaks up in its zone instead of flying to the GY.
    pub token: bool,
    /// A Token: what summoned it (`FieldCard::token_from`), for its artwork.
    pub token_from: Option<(CardId, u8)>,
    /// Where it flies: its owner's graveyard, or their banished pile.
    pub to: Location,
}

/// A drawn card on its way from the Deck to the hand.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Drawn {
    pub player: PlayerId,
    pub card: CardId,
    /// How many copies of it come earlier in the hand (its animation slot).
    pub nth: usize,
    /// Returned to the hand from the field: where it leaves from (else the
    /// Deck).
    pub from: Option<Ghost>,
}

/// How long the coin cue lasts for `n` coins.
pub fn coin_duration(n: usize) -> Duration {
    COIN + COIN_STAGGER * n.saturating_sub(1) as u32
}

pub struct Fx {
    queue: VecDeque<Cue>,
    active: Option<(Cue, Instant)>,
    shown_lp: [i32; 2],
    sounds: Vec<Sfx>,
    /// Cards that started moving to the graveyard (see [`Fx::take_moves`]).
    moves: Vec<Ghost>,
    /// Cards that started flying from the Deck (see [`Fx::take_draws`]).
    draws: Vec<Drawn>,
    /// Monsters that started flying to another zone (see
    /// [`Fx::take_flights`]).
    flights: Vec<(Ghost, CardRef)>,
    /// Skip all timing (tests): events change LP at once and queue nothing.
    instant: bool,
    /// Where the last batch's "Your Turn" banner went in the queue: the
    /// turn's counted timers pop before it (see [`Fx::push_ticks`]).
    turn_cue: Option<usize>,
    /// The last attack declared (attacker, target): a face-down target it
    /// flips is shown turning over, then struck.
    last_attack: Option<(CardRef, Option<CardRef>)>,
}

impl Fx {
    pub fn new(lp: [i32; 2]) -> Self {
        Self {
            queue: VecDeque::new(),
            active: None,
            shown_lp: lp,
            sounds: Vec::new(),
            moves: Vec::new(),
            draws: Vec::new(),
            flights: Vec::new(),
            instant: false,
            turn_cue: None,
            last_attack: None,
        }
    }

    /// No effects at all: for tests that drive the duel directly.
    #[cfg(test)]
    pub fn instant(lp: [i32; 2]) -> Self {
        Self {
            instant: true,
            ..Self::new(lp)
        }
    }

    /// Whether effects are still playing (or waiting to).
    pub fn busy(&self) -> bool {
        self.active.is_some() || !self.queue.is_empty()
    }

    /// Advance the timeline to `now`: finish cues whose time is up and start
    /// the next ones, collecting their sounds (see [`Fx::take_sounds`]).
    pub fn update(&mut self, now: Instant) {
        loop {
            if let Some((cue, start)) = &self.active {
                if now.saturating_duration_since(*start) < crate::settings::scaled(cue.dur) {
                    return;
                }
                if let CueKind::Lp { player, to, .. } = cue.kind {
                    self.shown_lp[player] = to;
                }
                self.active = None;
            }
            let Some(cue) = self.queue.pop_front() else { return };
            self.sounds.extend(cue.sfx);
            match cue.kind {
                CueKind::ToGrave(g) if !g.token => self.moves.push(g),
                CueKind::Draw(d) => self.draws.push(d),
                CueKind::Fly { from, to } => self.flights.push((from, to)),
                _ => {}
            }
            self.active = Some((cue, now));
        }
    }

    /// Sounds of cues that started since the last call.
    pub fn take_sounds(&mut self) -> Vec<Sfx> {
        std::mem::take(&mut self.sounds)
    }

    /// Cards whose flight to the graveyard started since the last call,
    /// with where they leave from.
    pub fn take_moves(&mut self) -> Vec<Ghost> {
        std::mem::take(&mut self.moves)
    }

    /// Cards whose flight from the Deck to the hand started since the last
    /// call.
    pub fn take_draws(&mut self) -> Vec<Drawn> {
        std::mem::take(&mut self.draws)
    }

    /// Monsters whose flight to another zone started since the last call:
    /// (where it was, where it goes).
    pub fn take_flights(&mut self) -> Vec<(Ghost, CardRef)> {
        std::mem::take(&mut self.flights)
    }

    /// Cards the queued effects will show big (showcases, fusions).
    pub fn upcoming(&self) -> Vec<CardId> {
        self.queue
            .iter()
            .flat_map(|c| match &c.kind {
                CueKind::Showcase { card, .. } => vec![*card],
                CueKind::Fusion { materials, card, .. } => materials.iter().copied().chain([*card]).collect(),
                _ => Vec::new(),
            })
            .collect()
    }

    /// `p`'s discarded cards still waiting in the hand (their discard
    /// hasn't played yet), as `(card, hand index before, nth)`: the hand
    /// is drawn with them in their places till they fly.
    pub fn hand_held(&self, p: PlayerId) -> Vec<(CardId, usize, usize)> {
        self.queue
            .iter()
            .filter_map(|c| match c.kind {
                CueKind::ToGrave(g) if g.at.loc == Location::Hand && g.at.player == p => Some((g.card, g.at.idx, g.nth)),
                _ => None,
            })
            .collect()
    }

    /// `p`'s drawn cards still waiting in the Deck (not shown in the hand
    /// yet), as `(card, nth)`.
    pub fn draw_pending(&self, p: PlayerId) -> Vec<(CardId, usize)> {
        self.queue
            .iter()
            .filter_map(|c| match c.kind {
                CueKind::Draw(d) if d.player == p => Some((d.card, d.nth)),
                _ => None,
            })
            .collect()
    }

    /// `p`'s graveyard cards still waiting in their zones (not shown in the
    /// graveyard yet).
    pub fn grave_pending(&self, p: PlayerId) -> Vec<CardId> {
        self.queue
            .iter()
            .filter_map(|c| match c.kind {
                CueKind::ToGrave(g) if g.to == Location::Grave && g.at.player == p => Some(g.card),
                _ => None,
            })
            .collect()
    }

    /// `p`'s banished cards still waiting in their zones (not shown on the
    /// banished pile yet).
    pub fn banish_pending(&self, p: PlayerId) -> Vec<CardId> {
        self.queue
            .iter()
            .filter_map(|c| match c.kind {
                CueKind::ToGrave(g) if g.to == Location::Banished && g.at.player == p => Some(g.card),
                _ => None,
            })
            .collect()
    }

    /// Monsters still drawn as they were, their turn not started yet:
    /// (zone, defense, face down). The first waiting cue for a zone wins.
    pub fn held_positions(&self) -> Vec<(CardRef, bool, bool)> {
        let mut out: Vec<(CardRef, bool, bool)> = Vec::new();
        for c in &self.queue {
            if let CueKind::Turn { at, defense, face_down } = c.kind
                && !out.iter().any(|(r, ..)| *r == at)
            {
                out.push((at, defense, face_down));
            }
        }
        out
    }

    /// Players whose Field Spell's activation hasn't played yet: the field
    /// keeps its old look until it has.
    pub fn field_pending(&self) -> Vec<PlayerId> {
        self.active
            .iter()
            .map(|(c, _)| c)
            .chain(self.queue.iter())
            .filter_map(|c| match c.kind {
                CueKind::Showcase { glow: Some(r), .. } if r.loc == Location::FieldZone => Some(r.player),
                _ => None,
            })
            .collect()
    }

    /// Monsters whose equip mark is still on its way (or waits to be).
    pub fn equip_pending(&self) -> Vec<CardRef> {
        self.active
            .iter()
            .map(|(c, _)| c)
            .chain(self.queue.iter())
            .filter_map(|c| match c.kind {
                CueKind::EquipFly { to, .. } => Some(to),
                _ => None,
            })
            .collect()
    }

    /// Leave out the Flip Summon showcase of monsters with a FLIP effect:
    /// their effect's activation shows them.
    pub fn drop_flip_shows(&mut self, has_flip_effect: impl Fn(CardId) -> bool) {
        self.queue.retain(|c| !matches!(c.kind, CueKind::Showcase { card, style: ShowStyle::FlipSummon, .. } if has_flip_effect(card)));
    }

    /// Monster zones whose Special Summon is still being shown (or waits
    /// to be): their monsters are left out until it has played.
    pub fn summon_pending(&self) -> Vec<CardRef> {
        self.active
            .iter()
            .map(|(c, _)| c)
            .chain(self.queue.iter())
            .filter_map(|c| match c.kind {
                CueKind::Showcase { at, .. } | CueKind::Fusion { at, .. } => at,
                _ => None,
            })
            // A monster yet to fly in (once flying, it is drawn on its way).
            .chain(self.queue.iter().filter_map(|c| match c.kind {
                CueKind::Fly { to, .. } => Some(to),
                _ => None,
            }))
            .collect()
    }

    /// A die still to land or just landed: how far through its cue it is
    /// (0 while waiting in the queue; it lands at [`DICE_LAND`]). The
    /// monsters' ATK/DEF are held as they were until it lands.
    pub fn dice_rolling(&self, now: Instant) -> Option<f32> {
        match self.current(now) {
            Some((CueKind::Dice { .. }, t)) => Some(t),
            _ => self.queue.iter().any(|c| matches!(c.kind, CueKind::Dice { .. })).then_some(0.0),
        }
    }

    /// The cue playing now and how far through it is (0..1).
    pub fn current(&self, now: Instant) -> Option<(&CueKind, f32)> {
        let (cue, start) = self.active.as_ref()?;
        let t = if cue.dur.is_zero() {
            1.0
        } else {
            let dur = crate::settings::scaled(cue.dur);
            (now.saturating_duration_since(*start).as_secs_f32() / dur.as_secs_f32()).min(1.0)
        };
        Some((&cue.kind, t))
    }

    /// Seconds since the current cue started, in effect time (faster or
    /// slower with the animation speed).
    pub fn elapsed(&self, now: Instant) -> f32 {
        self.active.as_ref().map_or(0.0, |(_, start)| {
            now.saturating_duration_since(*start).as_secs_f32() / crate::settings::anim_scale()
        })
    }

    /// How far the field is thrown now, in pixels: it shakes as a direct
    /// attack's damage lands.
    pub fn shake(&self, now: Instant) -> (f32, f32) {
        match self.current(now) {
            Some((CueKind::Lp { shake: true, .. }, t)) => {
                let secs = LP.as_secs_f32();
                let (x, y, _) = crate::screens::pack_fx::shake(7, t * secs, SHAKE_PX, SHAKE_SECS);
                (x, y)
            }
            _ => (0.0, 0.0),
        }
    }

    /// The LP to display: counts towards the new value during an LP cue.
    pub fn shown_lp(&self, p: PlayerId, now: Instant) -> i32 {
        if let Some((CueKind::Lp { player, from, to, .. }, t)) = self.current(now)
            && *player == p
        {
            // EDOPro shows the change first, then counts.
            let k = ((t - 0.3) / 0.4).clamp(0.0, 1.0);
            return from + ((to - from) as f32 * k).round() as i32;
        }
        self.shown_lp[p]
    }

    /// Cards that left the field but are still drawn in their zones,
    /// waiting for their turn to fly to the graveyard.
    pub fn ghosts(&self) -> Vec<Ghost> {
        self.queue
            .iter()
            .filter_map(|c| match c.kind {
                CueKind::ToGrave(g) => Some(g),
                CueKind::Draw(Drawn { from: Some(g), .. }) => Some(g),
                CueKind::Fly { from, .. } => Some(from),
                _ => None,
            })
            .collect()
    }

    /// Mark the queued cards leaving for the GY that are Tokens: they break
    /// up in their zones instead (and take a little longer doing it).
    pub fn mark_tokens(&mut self, is_token: impl Fn(CardId) -> bool) {
        for cue in &mut self.queue {
            if let CueKind::ToGrave(g) = &mut cue.kind
                && g.at.loc != Location::Hand
                && !g.token
                && is_token(g.card)
            {
                g.token = true;
                cue.dur = TOKEN_GONE;
            }
        }
    }

    /// Queue one cue for the numbers that changed on field cards between
    /// `before` and `after` (the same card in the same zone): counters
    /// placed or removed, turn timers counting down. It plays before the
    /// last batch's new-turn banner, if any (a timer counts in the End
    /// Phase), else after everything else.
    pub fn push_ticks(&mut self, before: &[FieldMarks], after: &[FieldMarks]) {
        if self.instant {
            return;
        }
        let mut ticks = Vec::new();
        for &(r, card, now) in after {
            let Some(&(_, _, was)) = before.iter().find(|(br, bc, _)| *br == r && *bc == card) else { continue };
            let counter = |m: &Marks| m.spell.map(|(n, max)| (n, max, true)).or(m.other.map(|n| (n, None, false)));
            let pairs = [
                (Badge::Timer, was.timer.map(|t| (t.left, Some(t.of), false)), now.timer.map(|t| (t.left, Some(t.of), false))),
                (Badge::Doom, was.doom.map(|t| (t.left, Some(t.of), false)), now.doom.map(|t| (t.left, Some(t.of), false))),
                (Badge::Counter, counter(&was), counter(&now)),
            ];
            for (badge, a, b) in pairs {
                let (from, to) = (a.map_or(0, |x| x.0), b.map_or(0, |x| x.0));
                // A timer that just started or ran out isn't a tick.
                if from == to || (badge != Badge::Counter && (a.is_none() || b.is_none())) {
                    continue;
                }
                let (max, spell) = b.or(a).map_or((None, false), |x| (x.1, x.2));
                ticks.push(Tick { at: r, badge, from, to, max, spell, card });
            }
        }
        if ticks.is_empty() {
            return;
        }
        let sfx = if ticks.iter().any(|t| t.to > t.from) { Sfx::AddCounter } else { Sfx::RemoveCounter };
        let cue = Cue::new(CueKind::Ticks(ticks), TICKS, Some(sfx));
        match self.turn_cue.take().filter(|&i| i <= self.queue.len()) {
            Some(i) => self.queue.insert(i, cue),
            None => self.queue.push_back(cue),
        }
    }

    /// A number changing on the badge `badge` of the card at `at`: its old
    /// and new values, and how far through its cue is (`None`: waiting, so
    /// the old value still shows).
    pub fn tick_of(&self, at: CardRef, badge: Badge, now: Instant) -> Option<(Tick, Option<f32>)> {
        if let Some((CueKind::Ticks(ts), t)) = self.current(now)
            && let Some(tk) = ts.iter().find(|tk| tk.at == at && tk.badge == badge)
        {
            return Some((*tk, Some(t)));
        }
        self.queue.iter().find_map(|c| match &c.kind {
            CueKind::Ticks(ts) => ts.iter().find(|tk| tk.at == at && tk.badge == badge).map(|tk| (*tk, None)),
            _ => None,
        })
    }

    /// The zones with a tick queued or playing (see [`Fx::tick_of`]).
    pub fn ticking_cards(&self, now: Instant) -> Vec<(CardRef, CardId)> {
        let active = self.current(now).map(|(k, _)| k);
        active
            .into_iter()
            .chain(self.queue.iter().map(|c| &c.kind))
            .filter_map(|k| match k {
                CueKind::Ticks(ts) => Some(ts.iter().map(|t| (t.at, t.card))),
                _ => None,
            })
            .flatten()
            .collect()
    }

    /// Queue the cues for `events`, produced by one action that turned the
    /// players' state from `before` into `after`.
    pub fn push_events(&mut self, events: &[Event], before: &[Player; 2], after: &[Player; 2]) {
        if self.instant {
            for e in events {
                if let Event::LpChanged { player, lp, .. } | Event::SavedAtZero { player, lp, .. } = e {
                    self.shown_lp[*player] = *lp;
                }
            }
            return;
        }
        self.turn_cue = None;
        let mut ghosted: Vec<CardRef> = Vec::new();
        // Each player's LP as of the events so far: the engine stops LP at
        // 0 but reports the whole hit, so a final blow's `lp - delta` would
        // count up from above the LP they had.
        let mut lp_now = [before[0].lp, before[1].lp];
        // The zone of the card being activated: where it stays, else where
        // it was set, else (from the hand) the first free zone, which is
        // where the engine puts it.
        let mut activated: Option<(CardId, CardRef)> = None;
        // Hand slots of discarded cards already accounted for.
        let mut discarded: Vec<usize> = Vec::new();
        // A card leaving field zone `at` (as it was before) for the GY.
        let leave_to = |at: CardRef, card: CardId, sfx: Option<Sfx>, to: Location| {
            let fc = match at.loc {
                Location::Monster => before[at.player].monsters[at.idx].as_ref(),
                Location::FieldZone => before[at.player].field_zone.as_ref(),
                _ => before[at.player].spell_traps[at.idx].as_ref(),
            };
            let pos = fc.map_or(Position::FaceUpAttack, |f| f.position);
            Cue::new(
                CueKind::ToGrave(Ghost {
                    card,
                    at,
                    defense: !pos.is_attack() && at.loc == Location::Monster,
                    // Activated cards are face-up by the time they leave.
                    face_down: !pos.is_face_up() && at.loc == Location::Monster,
                    nth: 0,
                    token: false,
                    token_from: None,
                    to,
                }),
                TO_GRAVE,
                sfx,
            )
        };
        let leave = |at: CardRef, card: CardId, sfx: Option<Sfx>| leave_to(at, card, sfx, Location::Grave);
        // Where `card` was on the field before, on either side (a card
        // goes to its owner's hand or pile, whoever controlled it).
        let on_field = |card: CardId, ghosted: &[CardRef]| {
            (0..2).find_map(|q| field_zone_of(&before[q], q, card, ghosted)).map(|(r, _)| r)
        };
        // Monsters turned face-up earlier in this batch (a face-down monster
        // flipped by an attack): they leave the field face-up.
        let mut flipped_now: Vec<CardRef> = Vec::new();
        for (i, e) in events.iter().enumerate() {
            let cue = match e {
                Event::DuelStart { .. } => continue,
                Event::TurnStart { player, .. } => {
                    self.turn_cue.get_or_insert(self.queue.len());
                    Cue::new(
                    CueKind::Banner(if *player == HUMAN { "Your Turn" } else { "Opponent's Turn" }.into()),
                    BANNER,
                    Some(Sfx::NextTurn),
                )
                }
                Event::PhaseChanged { phase, .. } => {
                    self.last_attack = None;
                    Cue::new(
                    CueKind::Banner(format!("{} Phase", phase.label())),
                    PHASE_BANNER,
                    Some(Sfx::Phase),
                )
                }
                Event::PhaseSkipped { phase, .. } => Cue::new(CueKind::Banner(format!("{} Phase skipped", phase.label())), PHASE_BANNER, None),
                Event::Draw { player, card } => {
                    // Drawn cards go to the end of the hand, so this one is
                    // the copy before any drawn later in the same batch.
                    let p = *player;
                    let in_hand = after[p].hand.iter().filter(|&&c| c == *card).count();
                    let later = events[i + 1..]
                        .iter()
                        .filter(|e| matches!(e, Event::Draw { player, card: c } if *player == p && c == card))
                        .count();
                    let nth = in_hand.saturating_sub(1 + later);
                    Cue::new(CueKind::Draw(Drawn { player: p, card: *card, nth, from: None }), DRAW, Some(Sfx::Draw))
                }
                Event::Summon { set: true, .. } | Event::SetSpellTrap { .. } => Cue::sound(Sfx::Set),
                Event::Summon { card, .. } => Cue::new(
                    CueKind::Showcase {
                        card: *card,
                        style: ShowStyle::Summon,
                        glow: None,
                        at: None,
                        token_from: None,
                    },
                    SHOWCASE,
                    Some(Sfx::Summon),
                ),
                Event::FlipSummon { player, zone, card } => {
                    self.queue.push_back(turn(before, *player, *zone, Some(Sfx::Flip)));
                    Cue::new(
                    CueKind::Showcase {
                        card: *card,
                        style: ShowStyle::FlipSummon,
                        glow: None,
                        at: None,
                        token_from: None,
                    },
                    SHOWCASE,
                    None,
                )
                }
                Event::Flip { player, zone, .. } => {
                    let at = CardRef::monster(*player, *zone);
                    flipped_now.push(at);
                    // Flipped by the attack: it turns over, then the
                    // attacker strikes it, then (destroyed) it leaves.
                    match self.last_attack {
                        Some((from, Some(to))) if to == at => {
                            self.queue.push_back(turn(before, *player, *zone, Some(Sfx::Flip)));
                            Cue::new(CueKind::Attack { from, to: Some(to), strike: true }, ATTACK, Some(Sfx::Attack))
                        }
                        _ => turn(before, *player, *zone, Some(Sfx::Flip)),
                    }
                }
                Event::Activate { player, card, .. } => {
                    let p = *player;
                    // A sigil or curse has no zone on the field to light.
                    let sigil = *card >= duel_core::SIGIL_ID_BASE;
                    // Played from the hand (another copy may be set already:
                    // that zone isn't this one).
                    let held = |pl: &Player| pl.hand.iter().filter(|&&c| c == *card).count();
                    let from_hand = held(&before[p]) > held(&after[p]);
                    let zone = new_spell_zone(&before[p], &after[p], p, *card)
                        .or_else(|| from_hand.then(|| before[p].free_spell_trap_zone().map(|z| CardRef::spell_trap(p, z))).flatten())
                        .or_else(|| spell_zone_of(&after[p], p, *card))
                        .or_else(|| spell_zone_of(&before[p], p, *card))
                        // A flip effect: the monster's zone.
                        .or_else(|| field_zone_of(&before[p], p, *card, &[]).map(|(r, _)| r))
                        .or_else(|| before[p].free_spell_trap_zone().map(|z| CardRef::spell_trap(p, z)))
                        .filter(|_| !sigil);
                    activated = zone.map(|z| (*card, z));
                    // Played from the hand: it lands in its zone first (the
                    // flight starts as the action applies), then is shown.
                    if from_hand && zone.is_some() {
                        self.queue.push_back(Cue::new(CueKind::Sound, crate::scene::anim::PLAY.dur, None));
                    }
                    Cue::new(
                        CueKind::Showcase {
                            card: *card,
                            style: ShowStyle::Activate,
                            glow: zone,
                            at: None,
                            token_from: None,
                        },
                        ACTIVATE,
                        Some(Sfx::Activate),
                    )
                }
                Event::SentToGrave { player, card } => {
                    let from = match activated {
                        Some((c, z)) if c == *card && z.player == *player && !ghosted.contains(&z) => Some(z),
                        _ => field_zone_of(&before[*player], *player, *card, &ghosted)
                            .map(|(r, _)| r)
                            .filter(|r| matches!(r.loc, Location::SpellTrap | Location::FieldZone)),
                    };
                    let Some(from) = from else {
                        // From the hand (Cocoon of Evolution with nothing
                        // to equip to): it flies like a discard.
                        let hand = &before[*player].hand;
                        if let Some(i) = (0..hand.len()).find(|&i| hand[i] == *card && !discarded.contains(&i)) {
                            discarded.push(i);
                            self.moves.push(Ghost {
                                card: *card,
                                at: CardRef::hand(*player, i),
                                defense: false,
                                face_down: false,
                                nth: hand[..i].iter().filter(|&&c| c == *card).count(),
                                token: false,
                                token_from: None,
                                to: Location::Grave,
                            });
                        }
                        continue;
                    };
                    ghosted.push(from);
                    leave(from, *card, None)
                }
                Event::Tribute { player, card } => {
                    let Some((at, _)) = field_zone_of(&before[*player], *player, *card, &ghosted) else {
                        // Tributed from the hand (Valkyrion the Magna
                        // Warrior): it flies like a discard.
                        let hand = &before[*player].hand;
                        if let Some(i) = (0..hand.len()).find(|&i| hand[i] == *card && !discarded.contains(&i)) {
                            discarded.push(i);
                            self.moves.push(Ghost {
                                card: *card,
                                at: CardRef::hand(*player, i),
                                defense: false,
                                face_down: false,
                                nth: hand[..i].iter().filter(|&&c| c == *card).count(),
                                token: false,
                                token_from: None,
                                to: Location::Grave,
                            });
                        }
                        continue;
                    };
                    ghosted.push(at);
                    leave(at, *card, None)
                }
                // Discards wait their turn (a cost's discard after the
                // activation it pays for), the card held in the hand till
                // it flies (see `Fx::hand_held`).
                Event::Discard { player, card } => {
                    let hand = &before[*player].hand;
                    let Some(i) = (0..hand.len()).find(|&i| hand[i] == *card && !discarded.contains(&i)) else { continue };
                    discarded.push(i);
                    // Its place in the hand as drawn till it flies: less the
                    // cards before it that left the hand otherwise (the
                    // Spell it was discarded for).
                    let gone = (0..i)
                        .filter(|&j| !discarded.contains(&j))
                        .filter(|&j| {
                            let id = hand[j];
                            let nth = hand[..=j].iter().filter(|&&c| c == id).count();
                            nth > after[*player].hand.iter().filter(|&&c| c == id).count()
                        })
                        .count();
                    Cue::new(
                        CueKind::ToGrave(Ghost {
                            card: *card,
                            at: CardRef::hand(*player, i - gone),
                            defense: false,
                            face_down: false,
                            nth: hand[..i].iter().filter(|&&c| c == *card).count(),
                            token: false,
                            token_from: None,
                            to: Location::Grave,
                        }),
                        DISCARD,
                        None,
                    )
                }
                // The mark flies from the Equip Card to its monster.
                Event::Equip { player, card, to } => {
                    let from = match activated {
                        Some((c, z)) if c == *card => Some(z),
                        _ => spell_zone_of(&after[*player], *player, *card),
                    };
                    match from {
                        Some(from) if to.loc == Location::Monster => {
                            Cue::new(CueKind::EquipFly { from, to: *to }, EQUIP_FLY, Some(Sfx::Equip))
                        }
                        _ => Cue::sound(Sfx::Equip),
                    }
                }
                Event::Attack { player, attacker, target } => {
                    let to = match target {
                        AttackTarget::Monster(z) => Some(CardRef::monster(1 - player, *z)),
                        AttackTarget::Direct => None,
                    };
                    self.last_attack = Some((CardRef::monster(*player, *attacker), to));
                    Cue::new(
                        CueKind::Attack {
                            from: CardRef::monster(*player, *attacker),
                            to,
                            strike: !face_down_at(before, to),
                        },
                        ATTACK,
                        Some(if to.is_some() { Sfx::Attack } else { Sfx::DirectAttack }),
                    )
                }
                Event::Destroyed { player, card, .. } => {
                    match field_zone_of(&before[*player], *player, *card, &ghosted) {
                        Some((at, _)) => {
                            ghosted.push(at);
                            let mut cue = leave(at, *card, Some(Sfx::Destroyed));
                            if flipped_now.contains(&at)
                                && let CueKind::ToGrave(g) = &mut cue.kind
                            {
                                g.face_down = false;
                            }
                            cue
                        }
                        None => Cue::sound(Sfx::Destroyed),
                    }
                }
                Event::LpChanged { player, delta, lp, battle } => {
                    let from = if *lp == 0 { (lp - delta).min(lp_now[*player]) } else { lp - delta };
                    lp_now[*player] = *lp;
                    Cue::new(
                        CueKind::Lp {
                            player: *player,
                            from,
                            to: *lp,
                            shake: *battle && *delta < 0 && matches!(self.last_attack, Some((_, None))),
                        },
                        LP,
                        Some(if *delta < 0 { Sfx::Damage } else { Sfx::Recover }),
                    )
                }
                // No chain, so nothing else says which it is.
                Event::SigilApplied { card, .. } => sigil_shown(*card),
                Event::SavedAtZero { player, card, lp, .. } => {
                    self.queue.push_back(sigil_shown(*card));
                    lp_now[*player] = *lp;
                    Cue::new(CueKind::Lp { player: *player, from: 0, to: *lp, shake: false }, LP, Some(Sfx::Recover))
                }
                Event::DuelEnd { result } => Cue::new(
                    CueKind::Banner(
                        match result {
                            DuelResult::Draw => "Draw",
                            DuelResult::Win { winner, .. } if *winner == HUMAN => "You Win",
                            DuelResult::Win { .. } => "You Lose",
                        }
                        .into(),
                    ),
                    BANNER * 2,
                    None,
                ),
                Event::PositionChanged { player, zone, .. } => turn(before, *player, *zone, None),
                Event::FieldActivated { .. } => continue,
                Event::ChainResolving { .. } | Event::ChainLink { .. } => continue,
                Event::Revealed { card, .. } => Cue::new(
                    CueKind::Showcase {
                        card: *card,
                        style: ShowStyle::Reveal,
                        glow: None,
                        at: None,
                        token_from: None,
                    },
                    SHOWCASE,
                    Some(Sfx::Flip),
                ),
                Event::HandRevealed { .. } => continue,
                // Only the one who looked sees which card.
                Event::Looked { viewer, card, .. } if *viewer == HUMAN => Cue::new(
                    CueKind::Showcase {
                        card: *card,
                        style: ShowStyle::Reveal,
                        glow: None,
                        at: None,
                        token_from: None,
                    },
                    SHOWCASE,
                    Some(Sfx::Flip),
                ),
                Event::Looked { .. } => continue,
                // The materials are the cards that went to the GY (or were
                // banished) since the chain link began, but the Spell.
                Event::FusionSummon { player, card, zone } => {
                    let from = events[..i]
                        .iter()
                        .rposition(|e| matches!(e, Event::ChainLink { .. } | Event::ChainResolving { .. } | Event::Activate { .. }))
                        .map_or(0, |k| k + 1);
                    let spell = activated.map(|(c, _)| c);
                    let materials: Vec<CardId> = events[from..i]
                        .iter()
                        .filter_map(|e| match e {
                            Event::SentToGrave { card, .. } | Event::Banished { card, .. } if Some(*card) != spell => Some(*card),
                            _ => None,
                        })
                        .collect();
                    let landed = after[*player].monsters.get(*zone).and_then(|m| m.as_ref()).filter(|m| m.card == *card);
                    Cue::new(
                        CueKind::Fusion { materials, card: *card, at: landed.map(|_| CardRef::monster(*player, *zone)) },
                        FUSION,
                        Some(Sfx::Fusion),
                    )
                }
                Event::SpecialSummon { player, card, zone }
                | Event::RitualSummon { player, card, zone } => {
                    // Only if it's still there (not gone in the same batch).
                    let landed = after[*player].monsters.get(*zone).and_then(|m| m.as_ref()).filter(|m| m.card == *card);
                    Cue::new(
                    CueKind::Showcase {
                        card: *card,
                        style: ShowStyle::Summon,
                        glow: None,
                        at: landed.map(|_| CardRef::monster(*player, *zone)),
                        token_from: None,
                    },
                    SHOWCASE,
                    Some(Sfx::Summon),
                )
                }
                // Off the field into the hand: it flies from its zone to its
                // slot there, like a draw from the Deck.
                Event::ReturnedToHand { player, card } => {
                    let p = *player;
                    let Some(at) = on_field(*card, &ghosted) else {
                        self.queue.push_back(Cue::sound(Sfx::Set));
                        continue;
                    };
                    ghosted.push(at);
                    let Cue { kind: CueKind::ToGrave(ghost), .. } = leave(at, *card, None) else { unreachable!() };
                    let in_hand = after[p].hand.iter().filter(|&&c| c == *card).count();
                    let later = events[i + 1..]
                        .iter()
                        .filter(|e| matches!(e, Event::Draw { player, card: c } | Event::ReturnedToHand { player, card: c } if *player == p && c == card))
                        .count();
                    let nth = in_hand.saturating_sub(1 + later);
                    Cue::new(CueKind::Draw(Drawn { player: p, card: *card, nth, from: Some(ghost) }), TO_GRAVE, Some(Sfx::Set))
                }
                Event::ReturnedToExtra { .. } => Cue::sound(Sfx::Set),
                // Off the field to the banished pile, flying like a card
                // to the GY (from a GY: only the sound).
                Event::Banished { player, card, .. } => match on_field(*card, &ghosted) {
                    Some(at) => {
                        ghosted.push(at);
                        leave_to(at, *card, Some(Sfx::Destroyed), Location::Banished)
                    }
                    // From a GY (Gravedigger Ghoul): each card flies from
                    // the pile to the banished one in turn, shown on the GY
                    // until then.
                    None if before[*player].graveyard.contains(card) => Cue::new(
                        CueKind::ToGrave(Ghost {
                            card: *card,
                            at: CardRef::new(*player, Location::Grave, 0),
                            defense: false,
                            face_down: false,
                            nth: 0,
                            token: false,
                            token_from: None,
                            to: Location::Banished,
                        }),
                        TO_GRAVE,
                        Some(Sfx::Destroyed),
                    ),
                    None => Cue::sound(Sfx::Destroyed),
                },
                // From the Deck, seen by no one: only the sound.
                Event::BanishedFaceDown { .. } => Cue::sound(Sfx::Set),
                // Like EDOPro's MSG_TOSS_COIN popup: every result at once.
                Event::CoinToss { results, .. } => Cue::new(
                    CueKind::Coin { results: results.clone() },
                    coin_duration(results.len()),
                    Some(Sfx::Coin),
                ),
                // The human's own call needs no banner: they just made it.
                Event::CoinCalled { player, heads } if *player != HUMAN => Cue::new(
                    CueKind::Banner(format!("Opponent called {}", coin_face(*heads))),
                    BANNER,
                    None,
                ),
                Event::CoinCalled { .. } => continue,
                Event::Declared { player, label, .. } if *player != HUMAN => Cue::new(
                    CueKind::Banner(format!("Opponent declared {}", declared_label(*player, label))),
                    BANNER,
                    None,
                ),
                Event::Declared { .. } => continue,
                Event::TurnSkipped { player } => Cue::new(
                    CueKind::Banner(if *player == HUMAN { "Your turn is skipped".into() } else { "Opponent's turn is skipped".into() }),
                    BANNER,
                    None,
                ),
                Event::Negated { card, .. } => Cue::new(
                    CueKind::Showcase {
                        card: *card,
                        style: ShowStyle::Activate,
                        glow: None,
                        at: None,
                        token_from: None,
                    },
                    SHOWCASE,
                    Some(Sfx::Destroyed),
                ),
                // Taken (Change of Heart) or given back: it flies across
                // the field from its old zone to its new one.
                Event::ControlChanged { player, card, zone } => {
                    let to = CardRef::monster(*player, *zone);
                    let landed = after[*player].monsters.get(*zone).and_then(|m| m.as_ref()).filter(|m| m.card == *card);
                    let was = field_zone_of(&before[1 - *player], 1 - *player, *card, &ghosted).filter(|(r, _)| r.loc == Location::Monster);
                    if let (Some(_), Some((from, m))) = (landed, was) {
                        ghosted.push(from);
                        let ghost = Ghost {
                            card: *card,
                            at: from,
                            defense: !m.position.is_attack(),
                            face_down: !m.position.is_face_up(),
                            nth: 0,
                            token: false,
                            token_from: None,
                            to: Location::Monster,
                        };
                        self.queue.push_back(Cue::new(CueKind::Fly { from: ghost, to }, crate::scene::anim::PLAY.dur, Some(Sfx::Summon)));
                        continue;
                    }
                    Cue::new(
                        CueKind::Showcase {
                            card: *card,
                            style: ShowStyle::Reveal,
                            glow: landed.map(|_| CardRef::monster(*player, *zone)),
                            at: landed.map(|_| CardRef::monster(*player, *zone)),
                            token_from: None,
                        },
                        SHOWCASE,
                        Some(Sfx::Summon),
                    )
                }
                // From a GY into the hand (Magician of Faith): it flies
                // from the pile to its slot there, like a draw.
                Event::AddedToHand { player, card } if before[*player].graveyard.contains(card) => {
                    let p = *player;
                    let ghost = Ghost {
                        card: *card,
                        at: CardRef::new(p, Location::Grave, 0),
                        defense: false,
                        face_down: false,
                        nth: 0,
                        token: false,
                        token_from: None,
                        to: Location::Grave,
                    };
                    let in_hand = after[p].hand.iter().filter(|&&c| c == *card).count();
                    let later = events[i + 1..]
                        .iter()
                        .filter(|e| matches!(e, Event::Draw { player, card: c } | Event::ReturnedToHand { player, card: c } | Event::AddedToHand { player, card: c } if *player == p && c == card))
                        .count();
                    let nth = in_hand.saturating_sub(1 + later);
                    Cue::new(CueKind::Draw(Drawn { player: p, card: *card, nth, from: Some(ghost) }), TO_GRAVE, Some(Sfx::Draw))
                }
                Event::AddedToHand { .. } => Cue::sound(Sfx::Draw),
                Event::Placed { .. } => Cue::sound(Sfx::Set),
                Event::ReturnedToDeck { .. } => Cue::sound(Sfx::Set),
                Event::DeckShuffled { .. } | Event::BattlePhaseEnded { .. } => continue,
                Event::DiceRolled { player, result } => {
                    Cue::new(CueKind::Dice { player: *player, result: (*result).clamp(1, 6) }, DICE, Some(Sfx::Dice))
                }
                Event::AttackNegated { .. } => Cue::new(CueKind::Banner("Attack negated".into()), BANNER, Some(Sfx::Destroyed)),
                // Redirected (Shift, Ancient Lamp): the strike again, at
                // the new target.
                Event::AttackChanged { player, attacker, target, own } => {
                    let from = CardRef::monster(*player, *attacker);
                    let to = match target {
                        AttackTarget::Monster(z) => Some(CardRef::monster(if *own { *player } else { 1 - player }, *z)),
                        AttackTarget::Direct => None,
                    };
                    self.last_attack = Some((from, to));
                    Cue::new(CueKind::Attack { from, to, strike: !face_down_at(before, to) }, ATTACK, Some(if to.is_some() { Sfx::Attack } else { Sfx::DirectAttack }))
                }
            };
            self.queue.push_back(cue);
        }
    }
}

/// Whether the monster at `at` was face-down in `before`.
fn face_down_at(before: &[Player; 2], at: Option<CardRef>) -> bool {
    at.and_then(|r| before[r.player].monsters.get(r.idx)?.as_ref()).is_some_and(|m| !m.position.is_face_up())
}

/// A sigil's or curse's face, shown big as its effect starts.
fn sigil_shown(card: duel_core::CardId) -> Cue {
    Cue::new(CueKind::Showcase { card, style: ShowStyle::Activate, glow: None, at: None, token_from: None }, ACTIVATE, Some(Sfx::Activate))
}

/// A monster at `player`'s `zone` turning (position change or flip),
/// held as it was in `before` until the cue starts.
fn turn(before: &[Player; 2], player: PlayerId, zone: usize, sfx: Option<Sfx>) -> Cue {
    let pos = before[player].monsters.get(zone).and_then(|m| m.as_ref()).map_or(Position::FaceUpAttack, |m| m.position);
    Cue::new(
        CueKind::Turn { at: CardRef::monster(player, zone), defense: !pos.is_attack(), face_down: !pos.is_face_up() },
        TURN,
        sfx,
    )
}

/// The spell/trap zone (or field zone) holding `card`, if any.
/// A declaration as the human reads it: a zone the opponent named "Your
/// Monster Zone" is the opponent's own.
pub fn declared_label(player: PlayerId, label: &str) -> String {
    if player == HUMAN {
        return label.to_string();
    }
    if let Some(rest) = label.strip_prefix("Your ") {
        format!("Opponent's {rest}")
    } else if let Some(rest) = label.strip_prefix("Opponent's ") {
        format!("Your {rest}")
    } else {
        label.to_string()
    }
}

/// "Heads" or "Tails" (EDOPro's system strings 60 and 61).
pub fn coin_face(heads: bool) -> &'static str {
    if heads { "Heads" } else { "Tails" }
}

/// Coin results joined by `sep`, in the order tossed.
pub fn coin_faces(results: &[bool], sep: &str) -> String {
    results.iter().map(|&h| coin_face(h)).collect::<Vec<_>>().join(sep)
}

fn spell_zone_of(pl: &Player, p: PlayerId, card: CardId) -> Option<CardRef> {
    if pl.field_zone.as_ref().is_some_and(|f| f.card == card) {
        return Some(CardRef::field_zone(p));
    }
    let z = pl.spell_traps.iter().position(|s| s.as_ref().is_some_and(|f| f.card == card))?;
    Some(CardRef::spell_trap(p, z))
}

/// The Spell/Trap zone where `card` turned face-up between `before` and
/// `after` (put there, or a set copy flipped): the one just activated.
fn new_spell_zone(before: &Player, after: &Player, p: PlayerId, card: CardId) -> Option<CardRef> {
    let up = |f: &Option<FieldCard>| f.as_ref().is_some_and(|f| f.card == card && f.position.is_face_up());
    if up(&after.field_zone) && !up(&before.field_zone) {
        return Some(CardRef::field_zone(p));
    }
    let z = (0..after.spell_traps.len()).find(|&z| up(&after.spell_traps[z]) && !before.spell_traps.get(z).is_some_and(up))?;
    Some(CardRef::spell_trap(p, z))
}

/// The field zone holding `card` (monsters first), skipping zones in `used`.
fn field_zone_of<'a>(pl: &'a Player, p: PlayerId, card: CardId, used: &[CardRef]) -> Option<(CardRef, &'a FieldCard)> {
    let monsters = pl.monsters.iter().enumerate().map(|(z, m)| (CardRef::monster(p, z), m));
    let spells = pl.spell_traps.iter().enumerate().map(|(z, s)| (CardRef::spell_trap(p, z), s));
    let field = std::iter::once((CardRef::field_zone(p), &pl.field_zone));
    monsters
        .chain(spells)
        .chain(field)
        .find_map(|(r, f)| f.as_ref().filter(|f| f.card == card && !used.contains(&r)).map(|f| (r, f)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn players(lp: i32) -> [Player; 2] {
        let mut p = [Player::new(vec![]), Player::new(vec![])];
        p[0].lp = lp;
        p[1].lp = lp;
        p
    }

    #[test]
    fn a_redirected_attack_strikes_again_at_its_new_target() {
        let before = players(8000);
        let events = [
            Event::Attack { player: 0, attacker: 1, target: AttackTarget::Monster(2) },
            // Ancient Lamp: the attacker's own monster in zone 3.
            Event::AttackChanged { player: 0, attacker: 1, target: AttackTarget::Monster(3), own: true },
            // Shift: an opponent's monster in zone 0.
            Event::AttackChanged { player: 0, attacker: 1, target: AttackTarget::Monster(0), own: false },
        ];
        let mut fx = Fx::new([8000, 8000]);
        fx.push_events(&events, &before, &before);
        let kinds: Vec<_> = fx.queue.iter().map(|c| c.kind.clone()).collect();
        let from = CardRef::monster(0, 1);
        assert_eq!(kinds, vec![
            CueKind::Attack { from, to: Some(CardRef::monster(1, 2)), strike: true },
            CueKind::Attack { from, to: Some(CardRef::monster(0, 3)), strike: true },
            CueKind::Attack { from, to: Some(CardRef::monster(1, 0)), strike: true },
        ]);
    }

    #[test]
    fn a_sigil_or_curse_activating_lights_no_zone() {
        let before = players(8000);
        let card = duel_core::SIGIL_ID_BASE + 3;
        let events = [Event::Activate { player: 1, card, targets: vec![], link: 1 }];
        let mut fx = Fx::new([8000, 8000]);
        fx.push_events(&events, &before, &before);
        let kinds: Vec<_> = fx.queue.iter().map(|c| c.kind.clone()).collect();
        assert_eq!(kinds, vec![CueKind::Showcase { card, style: ShowStyle::Activate, glow: None, at: None, token_from: None }]);
    }

    #[test]
    fn a_direct_attack_shakes_and_a_face_down_target_is_struck_once_flipped() {
        let mut before = players(8000);
        before[0].monsters[1] = Some(FieldCard::new(5, Position::FaceUpAttack, 1));
        before[1].monsters[2] = Some(FieldCard::new(6, Position::FaceDownDefense, 1));
        let mut fx = Fx::new([8000, 8000]);
        fx.push_events(&[Event::Attack { player: 0, attacker: 1, target: AttackTarget::Direct }], &before, &before);
        fx.push_events(&[Event::LpChanged { player: 1, delta: -1000, lp: 7000, battle: true }], &before, &before);
        fx.push_events(&[Event::LpChanged { player: 1, delta: -500, lp: 6500, battle: false }], &before, &before);
        let shakes: Vec<bool> = fx.queue.iter().filter_map(|c| match c.kind { CueKind::Lp { shake, .. } => Some(shake), _ => None }).collect();
        assert_eq!(shakes, [true, false], "only the direct attack's damage");
        // At a face-down monster: the arrow first, the hit after the flip.
        let mut fx = Fx::new([8000, 8000]);
        fx.push_events(&[Event::Attack { player: 0, attacker: 1, target: AttackTarget::Monster(2) }], &before, &before);
        fx.push_events(&[Event::Flip { player: 1, zone: 2, card: 6 }], &before, &before);
        let strikes: Vec<bool> = fx.queue.iter().filter_map(|c| match c.kind { CueKind::Attack { strike, .. } => Some(strike), _ => None }).collect();
        assert_eq!(strikes, [false, true]);
    }

    #[test]
    fn a_final_blow_counts_down_from_the_lp_left() {
        // 1000 LP hit for 3000: the engine reports the whole hit and LP 0.
        let before = players(1000);
        let mut after = before.clone();
        after[1].lp = 0;
        let events = [Event::LpChanged { player: 1, delta: -3000, lp: 0, battle: true }];
        let mut fx = Fx::new([1000, 1000]);
        fx.push_events(&events, &before, &after);
        let kinds: Vec<_> = fx.queue.iter().map(|c| c.kind.clone()).collect();
        assert_eq!(kinds, vec![CueKind::Lp { player: 1, from: 1000, to: 0, shake: false }]);
    }

    #[test]
    fn battle_plays_attack_then_destroy_then_damage() {
        let mut before = players(8000);
        before[1].monsters[2] = Some(FieldCard::new(77, Position::FaceUpAttack, 1));
        let mut after = before.clone();
        after[1].monsters[2] = None;
        after[1].lp = 7500;
        let events = [
            Event::Attack {
                player: 0,
                attacker: 1,
                target: AttackTarget::Monster(2),
            },
            Event::Destroyed { player: 1, card: 77, battle: true },
            Event::SentToGrave { player: 1, card: 77 },
            Event::LpChanged {
                player: 1,
                delta: -500,
                lp: 7500,
                battle: true,
            },
        ];
        let mut fx = Fx::new([8000, 8000]);
        fx.push_events(&events, &before, &after);
        let kinds: Vec<_> = fx.queue.iter().map(|c| c.kind.clone()).collect();
        assert_eq!(kinds, vec![
            CueKind::Attack {
                from: CardRef::monster(0, 1),
                to: Some(CardRef::monster(1, 2)),
                strike: true,
            },
            CueKind::ToGrave(Ghost {
                card: 77,
                at: CardRef::monster(1, 2),
                defense: false,
                face_down: false,
                nth: 0,
                token: false,
                token_from: None,
                to: Location::Grave,
            }),
            CueKind::Lp {
                player: 1,
                from: 8000,
                to: 7500,
                shake: false,
            },
        ]);

        // The destroyed card stays visible during the attack.
        let t0 = Instant::now();
        fx.update(t0);
        assert_eq!(fx.take_sounds(), vec![Sfx::Attack]);
        assert_eq!(fx.ghosts().len(), 1);
        assert_eq!(fx.grave_pending(1), vec![77]);
        assert!(fx.take_sounds().is_empty(), "each sound once");

        // Then it flies from its zone to the graveyard.
        let t1 = t0 + ATTACK;
        fx.update(t1);
        assert_eq!(fx.take_sounds(), vec![Sfx::Destroyed]);
        assert_eq!(fx.take_moves().iter().map(|g| g.at).collect::<Vec<_>>(), vec![CardRef::monster(1, 2)]);
        assert!(fx.ghosts().is_empty());

        let t2 = t1 + TO_GRAVE;
        fx.update(t2);
        assert_eq!(fx.take_sounds(), vec![Sfx::Damage]);
        assert_eq!(fx.shown_lp(1, t2), 8000, "LP shows the old value first");
        assert_eq!(fx.shown_lp(1, t2 + LP / 2), 7750, "then counts");
        fx.update(t2 + LP);
        assert_eq!(fx.shown_lp(1, t2 + LP), 7500);
        assert!(!fx.busy());
    }

    #[test]
    fn hand_spell_rests_in_its_zone_then_goes_to_the_graveyard() {
        let mut before = players(8000);
        before[0].spell_traps[0] = Some(FieldCard::new(9, Position::FaceDownDefense, 1));
        let mut after = before.clone();
        after[0].graveyard.push(duel_core::pile::Card::from(42));
        after[1].lp = 7500;
        let events = [
            Event::Activate {
                player: 0,
                card: 42,
                targets: vec![],
                link: 1,
            },
            Event::LpChanged {
                player: 1,
                delta: -500,
                lp: 7500,
                battle: true,
            },
            Event::SentToGrave { player: 0, card: 42 },
        ];
        let mut fx = Fx::new([8000, 8000]);
        fx.push_events(&events, &before, &after);
        let zone = CardRef::spell_trap(0, 2);
        let kinds: Vec<_> = fx.queue.iter().map(|c| c.kind.clone()).collect();
        assert_eq!(kinds[0], CueKind::Showcase {
            card: 42,
            style: ShowStyle::Activate,
            glow: Some(zone),
            at: None,
            token_from: None,
        });
        assert!(matches!(kinds[1], CueKind::Lp { .. }));
        let held = Ghost {
            card: 42,
            at: zone,
            defense: false,
            face_down: false,
            nth: 0,
            token: false,
            token_from: None,
            to: Location::Grave,
        };
        assert_eq!(kinds[2], CueKind::ToGrave(held));

        // Held in the zone, not yet in the graveyard, until its move.
        let t0 = Instant::now();
        fx.update(t0);
        assert_eq!(fx.grave_pending(0), vec![42]);
        assert!(fx.grave_pending(1).is_empty());
        assert_eq!(fx.ghosts(), vec![held]);
        assert!(fx.take_moves().is_empty());

        assert_eq!(fx.queue.front().map(|c| c.dur), Some(LP), "after a 900 ms activation");
        let t1 = t0 + ACTIVATE + LP;
        fx.update(t0 + ACTIVATE);
        fx.update(t1);
        assert_eq!(fx.take_moves(), vec![held]);
        assert!(fx.take_moves().is_empty(), "each move once");
        assert!(fx.grave_pending(0).is_empty());
        assert!(fx.ghosts().is_empty(), "drawn in the graveyard while it flies");
    }

    #[test]
    fn equip_goes_to_the_graveyard_from_its_zone() {
        let mut before = players(8000);
        before[0].monsters[0] = Some(FieldCard::new(5, Position::FaceUpAttack, 1));
        before[0].spell_traps[3] = Some(FieldCard::new(6, Position::FaceUpAttack, 1));
        let after = players(8000);
        let events = [
            Event::SentToGrave { player: 0, card: 6 },
            Event::Destroyed { player: 0, card: 5, battle: false },
        ];
        let mut fx = Fx::new([8000, 8000]);
        fx.push_events(&events, &before, &after);
        assert!(matches!(fx.queue[0].kind, CueKind::ToGrave(g) if g.card == 6 && g.at == CardRef::spell_trap(0, 3)));
        assert!(matches!(fx.queue[1].kind, CueKind::ToGrave(g) if g.card == 5 && g.at == CardRef::monster(0, 0)));
    }

    #[test]
    fn tributes_fly_from_their_zone_and_discards_wait_their_turn() {
        let mut before = players(8000);
        before[0].monsters[1] = Some(FieldCard::new(5, Position::FaceDownDefense, 1));
        before[0].hand = vec![7, 8, 7].into();
        let after = players(8000);
        let events = [
            Event::Tribute { player: 0, card: 5 },
            Event::PhaseChanged {
                player: 0,
                phase: Phase::End,
            },
            Event::Discard { player: 0, card: 7 },
            Event::Discard { player: 0, card: 7 },
        ];
        let mut fx = Fx::new([8000, 8000]);
        fx.push_events(&events, &before, &after);
        assert_eq!(fx.queue[0].kind, CueKind::ToGrave(Ghost {
            card: 5,
            at: CardRef::monster(0, 1),
            defense: true,
            face_down: true,
            nth: 0,
            token: false,
            token_from: None,
            to: Location::Grave,
        }));
        // Discards wait behind the banner, held in the hand meanwhile.
        assert!(fx.take_moves().is_empty());
        assert_eq!(fx.hand_held(0), vec![(7, 0, 0), (7, 1, 1)], "card 8 left the hand too: the second 7 sits after the first");
        assert_eq!(fx.grave_pending(0), vec![5, 7, 7]);
    }

    #[test]
    fn turns_and_phases_get_banners_and_instant_skips_everything() {
        let p = players(8000);
        let events = [
            Event::TurnStart { turn: 2, player: 1 },
            Event::PhaseChanged {
                player: 1,
                phase: Phase::Draw,
            },
            Event::Draw { player: 1, card: 5 },
        ];
        let mut fx = Fx::new([8000, 8000]);
        fx.push_events(&events, &p, &p);
        assert_eq!(fx.queue[0].kind, CueKind::Banner("Opponent's Turn".into()));
        assert_eq!(fx.queue[1].kind, CueKind::Banner("Draw Phase".into()));
        assert_eq!(fx.queue[2].sfx, Some(Sfx::Draw));
        assert_eq!(fx.queue[2].kind, CueKind::Draw(Drawn { player: 1, card: 5, nth: 0, from: None }));

        let mut fx = Fx::instant([8000, 8000]);
        fx.push_events(&events, &p, &p);
        assert!(!fx.busy());
    }

    #[test]
    fn coins_and_dice_get_their_own_cues() {
        let p = players(8000);
        let mut fx = Fx::new([8000, 8000]);
        let events = [
            Event::CoinToss { player: 0, results: vec![true, false, true] },
            Event::DiceRolled { player: 1, result: 4 },
        ];
        fx.push_events(&events, &p, &p);
        assert_eq!(fx.queue[0].kind, CueKind::Coin { results: vec![true, false, true] });
        assert_eq!(fx.queue[0].sfx, Some(Sfx::Coin));
        assert_eq!(fx.queue[0].dur, COIN + COIN_STAGGER * 2, "later coins start staggered");
        assert_eq!(fx.queue[1].kind, CueKind::Dice { player: 1, result: 4 });
        assert_eq!(fx.queue[1].sfx, Some(Sfx::Dice));
    }

    #[test]
    fn a_die_holds_the_old_stats_until_it_lands() {
        let p = players(8000);
        let mut fx = Fx::new([8000, 8000]);
        assert_eq!(fx.dice_rolling(Instant::now()), None);
        fx.push_events(&[Event::DiceRolled { player: 0, result: 3 }], &p, &p);
        assert_eq!(fx.dice_rolling(Instant::now()), Some(0.0), "queued: not landed yet");
        let start = Instant::now();
        fx.update(start);
        let mid = start + crate::settings::scaled(DICE).mul_f32(DICE_LAND / 2.0);
        assert!(fx.dice_rolling(mid).is_some_and(|t| t < DICE_LAND), "in the air");
        let after = start + crate::settings::scaled(DICE).mul_f32((DICE_LAND + 1.0) / 2.0);
        assert!(fx.dice_rolling(after).is_some_and(|t| t > DICE_LAND), "landed");
    }

    #[test]
    fn draws_wait_in_the_deck_then_fly_once_each() {
        let before = players(8000);
        let mut after = before.clone();
        // One copy of 7 was already in hand; two more and a 9 are drawn.
        after[0].hand = vec![7, 7, 9, 7].into();
        let events = [
            Event::Draw { player: 0, card: 7 },
            Event::Draw { player: 0, card: 9 },
            Event::Draw { player: 0, card: 7 },
        ];
        let mut fx = Fx::new([8000, 8000]);
        fx.push_events(&events, &before, &after);
        assert_eq!(fx.draw_pending(0), vec![(7, 1), (9, 0), (7, 2)]);
        assert!(fx.draw_pending(1).is_empty());

        let t0 = Instant::now();
        fx.update(t0);
        assert_eq!(fx.take_draws(), vec![Drawn { player: 0, card: 7, nth: 1, from: None }]);
        assert!(fx.take_draws().is_empty(), "each draw once");
        assert_eq!(fx.draw_pending(0), vec![(9, 0), (7, 2)]);

        // Each starts once the one before has had its turn.
        fx.update(t0 + Duration::from_secs(5));
        fx.update(t0 + Duration::from_secs(10));
        assert_eq!(fx.take_draws().len(), 2);
        assert!(fx.draw_pending(0).is_empty());
    }

    fn timer(left: u32, of: u32) -> Option<duel_core::Timer> {
        Some(duel_core::Timer { left, of })
    }

    #[test]
    fn a_timer_counting_down_ticks_before_the_turn_banner() {
        let swords = CardRef::spell_trap(0, 2);
        let library = CardRef::monster(1, 0);
        let marks = |t: u32, n: u32| {
            vec![
                (swords, 72302403, Marks { timer: timer(t, 3), ..Default::default() }),
                (library, 70791313, Marks { spell: Some((n, Some(3))), ..Default::default() }),
            ]
        };
        let p = players(8000);
        let mut fx = Fx::new([8000, 8000]);
        fx.push_events(&[Event::TurnStart { turn: 2, player: 1 }], &p, &p);
        let banner = fx.queue.len() - 1;
        fx.push_ticks(&marks(3, 1), &marks(2, 1));
        let CueKind::Ticks(ts) = &fx.queue[banner].kind else { panic!("no tick cue before the banner: {:?}", fx.queue) };
        assert_eq!(ts.len(), 1, "only the timer changed");
        assert_eq!((ts[0].at, ts[0].badge, ts[0].from, ts[0].to, ts[0].max), (swords, Badge::Timer, 3, 2, Some(3)));
        assert_eq!(fx.queue[banner].sfx, Some(Sfx::RemoveCounter));
        // Waiting: the badge still shows the old number.
        assert_eq!(fx.tick_of(swords, Badge::Timer, Instant::now()).map(|(t, k)| (t.from, k)), Some((3, None)));

        // A Spell Counter placed: one cue, the add sound.
        let mut fx = Fx::new([8000, 8000]);
        fx.push_ticks(&marks(2, 1), &marks(2, 2));
        let CueKind::Ticks(ts) = &fx.queue[0].kind else { panic!() };
        assert_eq!((ts[0].at, ts[0].badge, ts[0].from, ts[0].to, ts[0].spell), (library, Badge::Counter, 1, 2, true));
        assert_eq!(fx.queue[0].sfx, Some(Sfx::AddCounter));
    }

    #[test]
    fn timers_starting_or_ending_and_other_cards_are_no_ticks() {
        let r = CardRef::spell_trap(0, 0);
        let on = |m: Marks| vec![(r, 1, m)];
        let mut fx = Fx::new([8000, 8000]);
        fx.push_ticks(&[], &on(Marks { timer: timer(3, 3), ..Default::default() }));
        fx.push_ticks(&on(Marks { timer: timer(1, 3), ..Default::default() }), &[]);
        fx.push_ticks(&on(Marks { timer: timer(1, 3), ..Default::default() }), &on(Marks::default()));
        // Another card now in the zone.
        fx.push_ticks(&on(Marks { other: Some(2), ..Default::default() }), &[(r, 2, Marks { other: Some(1), ..Default::default() })]);
        assert!(fx.queue.is_empty(), "{:?}", fx.queue);
        // The last counter removed is a tick (to 0).
        fx.push_ticks(&on(Marks { other: Some(1), ..Default::default() }), &on(Marks::default()));
        assert!(matches!(&fx.queue[0].kind, CueKind::Ticks(ts) if ts[0].from == 1 && ts[0].to == 0));
    }

    #[test]
    fn a_token_leaving_breaks_up_without_reaching_the_gy() {
        let mut before = players(8000);
        before[0].monsters[0] = Some(FieldCard::new(73915052, Position::FaceUpDefense, 1));
        before[0].monsters[1] = Some(FieldCard::new(5, Position::FaceUpAttack, 1));
        let after = players(8000);
        let events = [
            Event::Destroyed { player: 0, card: 73915052, battle: false },
            Event::Destroyed { player: 0, card: 5, battle: false },
        ];
        let mut fx = Fx::new([8000, 8000]);
        fx.push_events(&events, &before, &after);
        fx.mark_tokens(|c| c == 73915052);
        let tokens: Vec<_> = fx.queue.iter().filter_map(|c| match c.kind { CueKind::ToGrave(g) => Some(g.token), _ => None }).collect();
        assert_eq!(tokens, vec![true, false]);
        let t0 = Instant::now();
        let mut moved = Vec::new();
        for i in 0..6 {
            fx.update(t0 + Duration::from_secs(10 * i));
            moved.extend(fx.take_moves().iter().map(|g| g.card));
        }
        assert_eq!(moved, vec![5], "only the real card flies to the GY");
    }
}
