//! The card roulette after a won duel: the spoils, one reel per card
//! (upstream's reward slots). The cards are already drawn, and in the
//! trunk (`SaveData::record_rogue_result`); each reel only shows its card
//! off, and a landed one can be rerolled for coins. See the lab,
//! `docs/design/ui-themes/roulette.html` (style C, grid layout), and
//! `themes/cyberse.notes.md`, "Card roulette".
//!
//! Three looks, by the Display setting Roulette Mode:
//! - **3D**: a turning carousel, drawn by the scene renderer onto a clear
//!   layer between the window and its words (as the pack opening is);
//! - **2.5D**: the same carousel in plain gpui images, each narrowed by its
//!   angle and shrunk by its depth (no renderer);
//! - **Slot**: a slot machine's reel, cards running down.
//!
//! Story Mode shows the same roulette after a won duel, on its own screen
//! (`Screen::StorySpoils`): the spoils are the save's either way
//! (`SaveData::spoils`).
//!
//! Spirit Mode's Pot Luck adds to it: while the spoils say so
//! (`Spoils::beside`), a landed reel's cards at the left and right are
//! buttons, and one of them can be taken instead; and the roulette may spin
//! a second time (`Spoils::again`).
//!
//! Controller: A spins the highlighted reel, X rerolls it, Y spins them
//! all, Start continues (once every reel has landed).

use std::f32::consts::PI;
use std::path::PathBuf;
use std::sync::Arc;
use duel_core::plat::time::Instant;

use duel_core::rogue::{self, RogueRun, Spoils, Stage};
use duel_core::{CardDb, CardId, Rarity, SaveData};
use gpui_kit::base::{h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use crate::scale::px;

use crate::app::{AppView, Screen};
use crate::paths::{Paths, card_path};
use crate::scene::gpu::Blend;
use crate::scene::sprites::{Fx, Pose, Sprite, clip_poly, glow};
use crate::screens::pack_fx::{self as pfx, Moment};
use crate::settings::{RouletteMode, anim_scale};
use crate::sound::Sfx;
use crate::theme;
use crate::widgets::card_detail::CARD_RATIO;
use crate::widgets::cy::{self, Btn};
use crate::widgets::nav::{self, PadNav, Target};
use crate::files::img;

/// The Story roulette's screen: the roulette while up, and a message
/// (a reroll's error).
pub(crate) struct StorySpoilsState {
    pub roulette: Option<Box<Roulette>>,
    pub message: Option<String>,
}

impl StorySpoilsState {
    pub fn new() -> Self {
        Self { roulette: None, message: None }
    }
}

/// The screen's roulette and message, on the Rogue screen or Story's.
fn slots(screen: &mut Screen) -> Option<(&mut Option<Box<Roulette>>, &mut Option<String>)> {
    match screen {
        Screen::Rogue(r) => Some((&mut r.spoils, &mut r.message)),
        Screen::StorySpoils(s) => Some((&mut s.roulette, &mut s.message)),
        _ => None,
    }
}

/// The roulette on screen, if it is up.
fn roulette_mut(screen: &mut Screen) -> Option<&mut Roulette> {
    slots(screen)?.0.as_deref_mut()
}

/// The window, centred in the screen.
const WIN_W: f32 = 1080.0;
const WIN_H: f32 = 700.0;
/// Where the reels go inside it: between the heading and the buttons.
const GRID_X: f32 = 20.0;
const GRID_W: f32 = WIN_W - 2.0 * GRID_X;
const GRID_Y: f32 = 92.0;
const GRID_H: f32 = WIN_H - GRID_Y - 82.0;
/// The name, rarity and reroll row under each reel.
const META_H: f32 = 50.0;
/// The reel: a card back, this many of the Deck's other cards, the prize,
/// then a few more to show past it.
const RUN_UP: usize = 14;
const RUN_OUT: usize = 2;
/// Seconds a reel spins (upstream: 3.2s), and more for each reel further
/// along when they start together (the slot machine stops them one by one).
const SPIN_SECS: f32 = 3.2;
const STAGGER: f32 = 0.08;
const STAGGER_SLOT: f32 = 0.35;
/// The carousel: degrees between cards, the ring's radius and perspective
/// (in card widths), and how far the ring leans back.
const RING_STEP: f32 = 30.0;
const RING_R: f32 = 2.1;
const RING_P: f32 = 6.0;
const RING_LEAN: f32 = 8.0;
/// Seconds a landing's effects play (the renderer redraws until then).
const LAND_FX: f32 = 3.0;
/// The Ultra Rare's whole-screen answer: flash, shake and banner.
const ULTRA_FLASH: f32 = 0.45;
const ULTRA_SHAKE: f32 = 0.45;
const ULTRA_BANNER: f32 = 1.7;
/// Seconds a reel takes to move on to the card beside its own (Pot Luck).
const NUDGE_SECS: f32 = 0.7;

/// Navigation keys.
pub(crate) const ALL_KEY: &str = "spoils-all";
pub(crate) const CONTINUE_KEY: &str = "spoils-continue";
fn slot_key(i: usize) -> ElementId {
    ("spoils-slot", i).into()
}
/// The card at reel `i`'s left (or right).
fn side_key(i: usize, left: bool) -> ElementId {
    (if left { "spoils-left" } else { "spoils-right" }, i).into()
}

/// A card's rarity as the roulette shows it (Short Prints count as
/// Common, Secrets as Ultra).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tier {
    Common,
    Rare,
    Super,
    Ultra,
}

impl Tier {
    pub fn of(r: Rarity) -> Self {
        match r {
            Rarity::Common | Rarity::ShortPrint => Tier::Common,
            Rarity::Rare => Tier::Rare,
            Rarity::Super => Tier::Super,
            Rarity::Ultra | Rarity::Secret => Tier::Ultra,
        }
    }

    fn label(self) -> &'static str {
        match self {
            Tier::Common => "COMMON",
            Tier::Rare => "RARE",
            Tier::Super => "SUPER RARE",
            Tier::Ultra => "ULTRA RARE",
        }
    }

    /// Its light (frames, glows, bulbs).
    fn color(self) -> u32 {
        match self {
            Tier::Common => 0x19f0ff,
            Tier::Rare => 0x60a5fa,
            Tier::Super => 0xa78bfa,
            Tier::Ultra => 0xfacc15,
        }
    }

    /// Its tag's colour.
    fn tag(self) -> Background {
        match self {
            Tier::Common => rgb(0xbfc8cc).into(),
            Tier::Rare => rgb(0x60a5fa).into(),
            Tier::Super => rgb(0xa78bfa).into(),
            Tier::Ultra => linear_gradient(135.0, linear_color_stop(rgb(0xfff2a8), 0.0), linear_color_stop(rgb(0xd89a00), 1.0)),
        }
    }

    /// The pack opening's rarity whose effects it borrows.
    fn rarity(self) -> Rarity {
        match self {
            Tier::Common => Rarity::Common,
            Tier::Rare => Rarity::Rare,
            Tier::Super => Rarity::Super,
            Tier::Ultra => Rarity::Ultra,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReelState {
    Idle,
    Spinning,
    Done,
}

/// One slot's reel.
pub struct Reel {
    pub state: ReelState,
    /// Its prize.
    pub card: CardId,
    pub tier: Tier,
    /// The cards along the reel (`None`: the card back); the prize at `win`.
    seq: Vec<Option<CardId>>,
    win: usize,
    /// Where it set off from (0; the last card, when it only moves on).
    from: f32,
    /// When it started (on the roulette's clock), how long it spins, and
    /// how far past the prize it swings before settling.
    t0: f32,
    dur: f32,
    over: f32,
    /// The card last under the middle (a tick as each passes), and where
    /// the reel stood last frame.
    shown: i64,
    last_p: f32,
    /// When it landed.
    landed: Option<f32>,
}

impl Reel {
    fn new(card: CardId, db: &CardDb) -> Self {
        Self {
            state: ReelState::Idle,
            card,
            tier: Tier::of(rogue::card_rarity(db, card)),
            seq: vec![None],
            win: 0,
            from: 0.0,
            t0: 0.0,
            dur: 1.0,
            over: 0.0,
            shown: 0,
            last_p: 0.0,
            landed: None,
        }
    }

    /// Where the reel stands at `clock`, in cards along `seq`, and whether
    /// it has landed: eased out past the prize, then swung back onto it.
    fn position(&self, clock: f32) -> (f32, bool) {
        if self.state == ReelState::Idle {
            return (0.0, false);
        }
        let e = clock - self.t0;
        let w = self.win as f32;
        if e <= 0.0 {
            return (self.from, false);
        }
        let main = self.dur * 0.86;
        if e < main {
            let k = 1.0 - (1.0 - e / main).powi(3);
            return (self.from + (w + self.over - self.from) * k, false);
        }
        let u = ((e - main) / (self.dur - main)).min(1.0);
        (w + self.over * (1.0 - u) * (u * PI * 1.5).cos(), e >= self.dur)
    }
}

/// Something to hear.
enum Cue {
    /// A card passing the middle, at this many cards a second.
    Tick(f32),
    Land(Tier),
}

/// The roulette on screen (the run's spoils are the truth; this is only
/// their show).
pub struct Roulette {
    pub reels: Vec<Reel>,
    /// The cards it was made for.
    made_for: Vec<CardId>,
    /// What the reels run through (the beaten Deck): their faces are drawn
    /// as the roulette opens, not as each card first spins past.
    source: Vec<CardId>,
    /// Seconds, at the animation speed.
    clock: f32,
    last: Option<Instant>,
    /// When the last Ultra Rare landed (the screen's flash, shake and
    /// banner).
    ultra: Option<f32>,
    /// The 3D layer (3D mode), and the area it was drawn for.
    pub frame: Option<Arc<RenderImage>>,
    frame_area: (f32, f32),
    rng: u64,
    seed: u32,
}

impl Roulette {
    fn new(spoils: &Spoils, db: &CardDb) -> Self {
        let seed = spoils.seed ^ u64::from(spoils.rerolls) ^ crate::app::now_seed();
        Self {
            reels: spoils.cards.iter().map(|&c| Reel::new(c, db)).collect(),
            made_for: spoils.cards.clone(),
            source: spoils.source.clone(),
            clock: 0.0,
            last: None,
            ultra: None,
            frame: None,
            frame_area: (0.0, 0.0),
            rng: seed | 1,
            seed: seed as u32,
        }
    }

    fn random(&mut self, n: usize) -> usize {
        // xorshift: the reels' run-up is only for show.
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 7;
        self.rng ^= self.rng << 17;
        (self.rng % n.max(1) as u64) as usize
    }

    /// Start reel `i` (idle) spinning onto its card, `stagger` reels along;
    /// `beside`: the cards that stop at its left and right.
    fn spin(&mut self, i: usize, source: &[CardId], beside: Option<[CardId; 2]>, mode: RouletteMode, stagger: usize) {
        if self.reels.get(i).is_none_or(|r| r.state != ReelState::Idle) {
            return;
        }
        let prize = self.reels[i].card;
        let others: Vec<CardId> = source.iter().copied().filter(|&c| c != prize).collect();
        let mut seq = vec![None];
        let pick = |seq: &mut Vec<Option<CardId>>, this: &mut Self| {
            if others.is_empty() {
                seq.push(Some(prize));
                return;
            }
            let mut c = others[this.random(others.len())];
            // Not the same card twice running, if it can be helped.
            if seq.last() == Some(&Some(c)) {
                c = others[this.random(others.len())];
            }
            seq.push(Some(c));
        };
        for _ in 0..RUN_UP {
            pick(&mut seq, self);
        }
        let win = seq.len();
        seq.push(Some(prize));
        for _ in 0..RUN_OUT {
            pick(&mut seq, self);
        }
        // Later cards come in from the left (`ring`).
        if let Some([left, right]) = beside {
            seq[win + 1] = Some(left);
            seq[win - 1] = Some(right);
        }
        let slot = mode == RouletteMode::Slot;
        let per = if slot { STAGGER_SLOT } else { STAGGER };
        let clock = self.clock;
        let r = &mut self.reels[i];
        r.seq = seq;
        r.win = win;
        r.from = 0.0;
        r.t0 = clock;
        r.dur = SPIN_SECS + stagger as f32 * per;
        r.over = if slot { 0.32 } else { 0.14 };
        r.state = ReelState::Spinning;
        r.shown = 0;
        r.last_p = 0.0;
        r.landed = None;
    }

    /// Landed reel `i` moves on to `card`, the one at its left or right.
    fn nudge(&mut self, i: usize, left: bool, card: CardId, db: &CardDb) {
        let (clock, more) = (self.clock, self.source.get(self.rng as usize % self.source.len().max(1)).copied());
        let Some(r) = self.reels.get_mut(i).filter(|r| r.state == ReelState::Done && r.win > 0) else { return };
        r.from = r.win as f32;
        if left {
            r.win += 1;
            r.seq.extend(more.map(Some));
        } else {
            r.win -= 1;
        }
        r.card = card;
        r.tier = Tier::of(rogue::card_rarity(db, card));
        r.seq[r.win] = Some(card);
        r.t0 = clock;
        r.dur = NUDGE_SECS;
        r.over = if left { 0.06 } else { -0.06 };
        r.state = ReelState::Spinning;
        r.shown = r.from as i64;
        r.last_p = r.from;
        r.landed = None;
        self.made_for[i] = card;
    }

    /// Move the reels on to `now`.
    fn advance(&mut self, now: Instant) -> Vec<Cue> {
        let dt = self.last.map_or(0.0, |l| now.saturating_duration_since(l).as_secs_f32()).min(0.1);
        self.last = Some(now);
        // Animation Speed: slower settings stretch the spin.
        self.clock += dt / anim_scale();
        let clock = self.clock;
        let mut cues = Vec::new();
        for r in &mut self.reels {
            if r.state != ReelState::Spinning {
                continue;
            }
            let (p, done) = r.position(clock);
            let speed = if dt > 0.0 { (p - r.last_p).abs() / dt } else { 0.0 };
            r.last_p = p;
            let at = (p + 0.5).floor() as i64;
            if at != r.shown {
                r.shown = at;
                cues.push(Cue::Tick(speed));
            }
            if done {
                r.state = ReelState::Done;
                r.landed = Some(clock);
                cues.push(Cue::Land(r.tier));
                if r.tier == Tier::Ultra {
                    self.ultra = Some(clock);
                }
            }
        }
        cues
    }

    pub fn idle(&self) -> usize {
        self.reels.iter().filter(|r| r.state == ReelState::Idle).count()
    }

    pub fn busy(&self) -> bool {
        self.reels.iter().any(|r| r.state == ReelState::Spinning)
    }

    pub fn all_done(&self) -> bool {
        self.reels.iter().all(|r| r.state == ReelState::Done)
    }

    /// Seconds since the last Ultra Rare landed.
    fn since_ultra(&self) -> Option<f32> {
        self.ultra.map(|u| self.clock - u)
    }

    /// The window's shake (an Ultra Rare landing).
    fn shake(&self) -> (f32, f32) {
        match self.since_ultra() {
            Some(t) if t < ULTRA_SHAKE => {
                let (x, y, _) = pfx::shake(self.seed, t, 6.0, ULTRA_SHAKE);
                (x, y)
            }
            _ => (0.0, 0.0),
        }
    }

    /// Whether the 3D layer must be drawn again.
    fn moving(&self) -> bool {
        self.busy()
            || self.reels.iter().any(|r| r.landed.is_some_and(|l| self.clock - l < LAND_FX || r.tier == Tier::Ultra))
    }
}

// ------------------------------------------------------------------ layout

/// A layout's card width, reel window and gaps.
struct Lay {
    cw: f32,
    ww: f32,
    wh: f32,
    gap_x: f32,
    gap_y: f32,
}

impl Lay {
    fn of(n: usize, mode: RouletteMode) -> Self {
        let slot = mode == RouletteMode::Slot;
        match n {
            0 | 1 => Lay { cw: 220.0, ww: 600.0, wh: if slot { 440.0 } else { 360.0 }, gap_x: 40.0, gap_y: 10.0 },
            2 => Lay { cw: 196.0, ww: 420.0, wh: if slot { 400.0 } else { 330.0 }, gap_x: 40.0, gap_y: 10.0 },
            3 => Lay { cw: 150.0, ww: 330.0, wh: if slot { 290.0 } else { 252.0 }, gap_x: 20.0, gap_y: 10.0 },
            // 3 wide: 3 + 2, or 3 + 3; then 4 wide (a Shadow Duel with Better
            // Odds and Trophy Shelf: 7).
            7.. => Lay { cw: 104.0, ww: 246.0, wh: if slot { 196.0 } else { 192.0 }, gap_x: 16.0, gap_y: 10.0 },
            _ => Lay { cw: 112.0, ww: 290.0, wh: if slot { 196.0 } else { 192.0 }, gap_x: 24.0, gap_y: 10.0 },
        }
    }

    fn ch(&self) -> f32 {
        (self.cw * CARD_RATIO).round()
    }

    /// Reel `i` of `n`'s window in the roulette's window: x, y, w, h.
    fn rect(&self, n: usize, i: usize) -> [f32; 4] {
        let wide = if n > 6 { 4 } else { 3 };
        let rows: Vec<usize> = if n <= wide { vec![n] } else { vec![wide, n - wide] };
        let block = self.wh + META_H;
        let total = rows.len() as f32 * block + (rows.len() - 1) as f32 * self.gap_y;
        let top = GRID_Y + (GRID_H - total) / 2.0;
        let (row, col) = if i < rows[0] { (0, i) } else { (1, i - rows[0]) };
        let in_row = rows[row] as f32;
        let row_w = in_row * self.ww + (in_row - 1.0) * self.gap_x;
        [GRID_X + (GRID_W - row_w) / 2.0 + col as f32 * (self.ww + self.gap_x), top + row as f32 * (block + self.gap_y), self.ww, self.wh]
    }
}

/// The roulette window's corner in an area `w` × `h`.
fn origin((w, h): (f32, f32)) -> (f32, f32) {
    (((w - WIN_W) / 2.0).max(0.0), ((h - WIN_H) / 2.0).max(0.0))
}

/// A card on the carousel `d` places from the middle: its offset from the
/// window's centre, its scale (by depth), its turn (radians) and how lit
/// it is (opacity, brightness).
struct RingCard {
    dx: f32,
    dy: f32,
    k: f32,
    turn: f32,
    alpha: f32,
    bright: f32,
}

fn ring(d: f32, cw: f32, lean: bool) -> Option<RingCard> {
    if d.abs() >= 3.4 {
        return None;
    }
    let a = (d * RING_STEP).to_radians();
    let (r, p) = (cw * RING_R, cw * RING_P);
    let z = r * (a.cos() - 1.0);
    let k = p / (p - z);
    // The lane leans back (rotateX): further cards ride a little higher.
    let dy = if lean { z * RING_LEAN.to_radians().sin() * k } else { 0.0 };
    Some(RingCard {
        dx: -a.sin() * r * k,
        dy,
        k,
        turn: a,
        alpha: (1.0 - d.abs() * 0.26).max(0.0),
        bright: 1.0 - (d.abs() * 0.22).min(0.6),
    })
}

/// The landed card's pop: its scale `t` seconds after landing.
fn pop(t: f32) -> f32 {
    if (0.0..0.35).contains(&t) { 1.0 + 0.08 * (t / 0.35 * PI).sin() } else { 1.0 }
}

// ------------------------------------------------------------------ the 3D layer

/// The 3D layer for an area `w` × `h`: every reel's cards and the landing
/// effects (in logical pixels).
fn sprites(ro: &Roulette, area: (f32, f32)) -> Vec<Sprite> {
    let mut out = Vec::new();
    let n = ro.reels.len();
    let lay = Lay::of(n, RouletteMode::ThreeD);
    let (ox, oy) = origin(area);
    let (sx, sy) = ro.shake();
    let ch = lay.ch();
    for (i, r) in ro.reels.iter().enumerate() {
        let [x, y, w, h] = lay.rect(n, i);
        let (x, y) = (ox + sx + x, oy + sy + y);
        let (cx, cy) = (x + w / 2.0, y + h / 2.0);
        let win = [x, y, x + w, y + h];
        let (p, _) = r.position(ro.clock);
        let since = r.landed.map(|l| ro.clock - l);
        let m = since.map(|t| Moment { rarity: r.tier.rarity(), pre: Some(t), post: Some(t), seed: ro.seed ^ (i as u32).wrapping_mul(0x0100_0193) });
        // Behind: an Ultra's rays, turning, cut to the window.
        if let (Some(t), Tier::Ultra) = (since, r.tier) {
            let size = w.max(h) * 1.3;
            let alpha = (t / 0.4).min(1.0);
            let (s, c) = (t / 6.0 * 2.0 * PI).sin_cos();
            let corner = |u: f32, v: f32| {
                let (dx, dy) = ((u - 0.5) * size, (v - 0.5) * size);
                [cx + dx * c - dy * s, cy + dx * s + dy * c, u, v]
            };
            let pts = clip_poly(&[corner(0.0, 0.0), corner(1.0, 0.0), corner(1.0, 1.0), corner(0.0, 1.0)], win);
            if pts.len() >= 3 {
                out.push(Sprite::Poly { pts, tex: Some(Fx::RaysGold), tint: [1.0, 1.0, 1.0, alpha], blend: Blend::Light });
            }
        }
        // Far cards first.
        let mut order: Vec<usize> = (0..r.seq.len()).collect();
        order.sort_by(|&a, &b| (b as f32 - p).abs().total_cmp(&(a as f32 - p).abs()));
        for k in order {
            let d = k as f32 - p;
            let Some(rc) = ring(d, lay.cw, true) else { continue };
            let landed = k == r.win && r.state == ReelState::Done;
            let grow = since.filter(|_| landed).map_or(1.0, pop);
            let (wx, wy, tilt) = m.filter(|_| landed).map_or((0.0, 0.0, 0.0), |m| pfx::wobble(&m));
            let face = r.seq[k];
            let pose = Pose {
                x: cx + rc.dx + wx,
                y: cy + rc.dy + wy,
                w: lay.cw * rc.k * grow,
                h: ch * rc.k * grow,
                // The back shows under a quarter turn, the face after.
                turn: if face.is_some() { PI + rc.turn } else { rc.turn },
                tilt,
            };
            if landed && let Some(m) = &m {
                match pfx::halo(m) {
                    Some((rad, c)) => glow(pfx::rect_of(&pose), rad, c, &mut out),
                    None => glow(pfx::rect_of(&pose), 10.0, pfx::rgba(r.tier.color(), 0.55), &mut out),
                }
            }
            let b = rc.bright;
            out.push(Sprite::Card {
                pose,
                face: face.unwrap_or(r.card),
                // Full size only for the prize, where it stops: the rest go
                // by too fast to tell.
                big: lay.cw > 150.0 && k == r.win,
                tint: [b, b, b, rc.alpha],
                blend: Blend::Normal,
                hide_below: 0.0,
                clip: Some(win),
            });
            if landed && let Some(m) = &m {
                pfx::over_card(m, &pose, r.card, &mut out);
            }
        }
        if let Some(m) = &m {
            pfx::sparks(m, cx, cy, lay.cw, ch, &mut out);
        }
    }
    out
}

/// Draw the 3D layer (3D mode), when something on it has moved.
pub(crate) fn draw_layer(ro: &mut Roulette, renderer: &mut crate::scene::Renderer, area: (f32, f32), window: &mut Window) {
    // Every face it may show, drawn off the main thread from the start.
    let big = Lay::of(ro.reels.len(), RouletteMode::ThreeD).cw > 150.0;
    let prizes: Vec<CardId> = ro.reels.iter().map(|r| r.card).collect();
    let small = prizes.iter().chain(&ro.source).chain(ro.reels.iter().flat_map(|r| r.seq.iter().flatten())).copied();
    let arrived = renderer.prefetch_faces(prizes.iter().copied().filter(|_| big), small);
    if ro.frame.is_some() && !ro.moving() && ro.frame_area == area && !arrived && !renderer.behind() {
        return;
    }
    // The area is in design pixels.
    let scale = window.scale_factor() * crate::scale::k();
    let (pw, ph) = ((area.0 * scale).round() as usize, (area.1 * scale).round() as usize);
    if pw == 0 || ph == 0 {
        return;
    }
    let _s = duel_core::prof::span("spoils.render_3d");
    if ro.frame.is_none() {
        renderer.new_layer();
    }
    match renderer.render_sprites(pw, ph, scale, &sprites(ro, area)) {
        Ok(canvas) => {
            let Some(buf) = image::RgbaImage::from_raw(canvas.w as u32, canvas.h as u32, canvas.px) else { return };
            let img = Arc::new(RenderImage::new(vec![image::Frame::new(buf)]));
            if let Some(old) = ro.frame.replace(img) {
                let _ = window.drop_image(old);
            }
            ro.frame_area = area;
        }
        Err(e) => eprintln!("card roulette: render failed: {e}"),
    }
}

// ------------------------------------------------------------------ when it shows

/// Whether the run's spoils wait to be shown: after the duel's own
/// choices (a sigil's, the cursed sigil after a Shadow Duel).
pub(crate) fn pending(run: &RogueRun) -> bool {
    run.spoils.is_some() && run.cursed_offer.is_none() && matches!(run.stage, Stage::Ready | Stage::Shop(_))
}

/// Whether the roulette is on screen (nothing over it).
pub(crate) fn on_screen(this: &AppView) -> bool {
    if let Screen::StorySpoils(_) = &this.screen {
        return this.save.as_ref().is_some_and(|s| s.spoils().is_some());
    }
    let Screen::Rogue(r) = &this.screen else { return false };
    r.opening.is_none()
        && r.fusion.is_none()
        && !super::choice::on_screen(this)
        && this.save.as_ref().and_then(|s| s.rogue.as_ref()).is_some_and(pending)
}

/// Each frame: keep the roulette in step with the run's spoils, move its
/// reels, play what they cue and draw the 3D layer.
pub(crate) fn tick(this: &mut AppView, window: &mut Window) {
    let _s = duel_core::prof::span("spoils.tick");
    let on = on_screen(this);
    let mode = this.settings.roulette;
    let Some(db) = this.db.clone() else { return };
    let Some((state, _)) = slots(&mut this.screen) else { return };
    let spoils = this.save.as_ref().and_then(|s| s.spoils()).filter(|_| on);
    let Some(spoils) = spoils else {
        if let Some(old) = state.take().and_then(|r| r.frame) {
            let _ = window.drop_image(old);
        }
        return;
    };
    if state.as_ref().is_none_or(|r| r.made_for.len() != spoils.cards.len()) {
        if let Some(old) = state.take().and_then(|r| r.frame) {
            let _ = window.drop_image(old);
        }
        *state = Some(Box::new(Roulette::new(spoils, &db)));
    }
    let ro = state.as_mut().expect("made above");
    let cues = ro.advance(Instant::now());
    if mode == RouletteMode::ThreeD {
        let area = crate::screens::pack_open::area(window);
        if this.renderer.is_none() {
            match crate::scene::Renderer::new(&this.paths.skin, &this.paths.img) {
                Ok(r) => this.renderer = Some(r),
                Err(e) => eprintln!("card roulette: no renderer: {e}"),
            }
        }
        if let Some(renderer) = this.renderer.as_mut() {
            draw_layer(ro, renderer, area, window);
        }
    } else if let Some(old) = ro.frame.take() {
        let _ = window.drop_image(old);
    }
    window.request_animation_frame();
    for cue in cues {
        match cue {
            Cue::Tick(speed) => {
                // A click as each card passes, higher while it's fast.
                let rate = 0.8 + (speed / 30.0).min(1.0) * 0.6;
                this.audio.play_with(Sfx::Deal, rate, 0.3, 0.0, false);
            }
            Cue::Land(tier) => {
                if mode == RouletteMode::Slot {
                    this.audio.play_with(Sfx::Set, 1.0, 0.8, 0.0, false);
                }
                match tier {
                    Tier::Common => this.audio.play_with(Sfx::Flip, 1.0, 0.6, 0.0, false),
                    Tier::Rare => this.audio.play_with(Sfx::PackRare, 1.0, 0.9, 0.0, false),
                    Tier::Super => this.audio.play_with(Sfx::PackSuper, 1.0, 0.9, 0.0, false),
                    Tier::Ultra => {
                        this.audio.play_with(Sfx::Reveal, 1.0, 0.9, 0.0, false);
                        this.audio.play_with(Sfx::PackUltra, 1.0, 1.0, 0.0, false);
                    }
                }
            }
        }
    }
}

// ------------------------------------------------------------------ actions

/// What the reels run through, and the cards that stop beside each slot's
/// (Pot Luck; else none).
fn source(this: &AppView) -> (Vec<CardId>, Vec<[CardId; 2]>) {
    this.save.as_ref().and_then(|s| s.spoils()).map(|s| (s.source.clone(), s.beside.clone())).unwrap_or_default()
}

/// A: spin reel `i`.
pub(crate) fn spin(this: &mut AppView, i: usize) {
    let (mode, (src, beside)) = (this.settings.roulette, source(this));
    if let Some(ro) = roulette_mut(&mut this.screen) {
        ro.spin(i, &src, beside.get(i).copied(), mode, 0);
    }
}

/// Y: spin every reel not spun yet, one after another.
pub(crate) fn spin_all(this: &mut AppView) {
    let (mode, (src, beside)) = (this.settings.roulette, source(this));
    let Some(ro) = roulette_mut(&mut this.screen) else { return };
    let idle: Vec<usize> = (0..ro.reels.len()).filter(|&i| ro.reels[i].state == ReelState::Idle).collect();
    if idle.is_empty() {
        return;
    }
    for (n, i) in idle.into_iter().enumerate() {
        ro.spin(i, &src, beside.get(i).copied(), mode, n);
    }
    this.audio.play_with(Sfx::Whoosh, 1.0, 0.7, 0.0, false);
}

/// X: reroll landed reel `i`: pay, swap the card in the trunk, spin again.
pub(crate) fn reroll(this: &mut AppView, i: usize) {
    let landed = roulette_mut(&mut this.screen).is_some_and(|ro| ro.reels.get(i).is_some_and(|r| r.state == ReelState::Done));
    if !landed {
        return;
    }
    let Some(db) = this.db.clone() else { return };
    let Some(save) = this.save.as_mut() else { return };
    match save.reroll_spoils(i) {
        Ok(card) => {
            this.audio.play_with(Sfx::Coin, 1.0, 0.8, 0.0, false);
            let notice = this.write_save();
            let (mode, (src, beside)) = (this.settings.roulette, source(this));
            if let Some((ro, message)) = slots(&mut this.screen) {
                *message = notice;
                if let Some(ro) = ro {
                    ro.reels[i] = Reel::new(card, &db);
                    ro.made_for[i] = card;
                    ro.spin(i, &src, beside.get(i).copied(), mode, 0);
                }
            }
        }
        Err(e) => {
            if let Some((_, message)) = slots(&mut this.screen) {
                *message = Some(e.to_string());
            }
        }
    }
}

/// Pot Luck: landed reel `i` moves on to the card at its left (or right),
/// which takes the place of its own.
fn nudge(this: &mut AppView, i: usize, left: bool) {
    let landed = roulette_mut(&mut this.screen).is_some_and(|ro| ro.reels.get(i).is_some_and(|r| r.state == ReelState::Done));
    let Some(db) = this.db.clone().filter(|_| landed) else { return };
    let Some(card) = this.save.as_mut().and_then(|s| s.nudge_spoils(i, left).ok()) else { return };
    this.audio.play_with(Sfx::Whoosh, 1.2, 0.6, 0.0, false);
    let notice = this.write_save();
    if let Some((ro, message)) = slots(&mut this.screen) {
        *message = notice;
        if let Some(ro) = ro {
            ro.nudge(i, left, card, &db);
        }
    }
}

/// Start: take the spoils (once every reel has landed) and go on to the
/// second spin (Pot Luck), or to the round screen (Story: back to the
/// character select).
pub(crate) fn accept(this: &mut AppView) {
    let done = roulette_mut(&mut this.screen).is_some_and(|ro| ro.all_done());
    if !done {
        return;
    }
    let Some(db) = this.db.clone() else { return };
    let again = this.save.as_mut().is_some_and(|s| s.accept_spoils(&db));
    this.audio.play(Sfx::Button);
    let notice = this.write_save();
    if again {
        this.audio.play_with(Sfx::PackSuper, 1.0, 0.8, 0.0, false);
        if let Some((ro, message)) = slots(&mut this.screen) {
            *message = notice;
            // `tick` makes it anew for the second spin's cards.
            if let Some(ro) = ro {
                ro.made_for.clear();
            }
        }
        return;
    }
    if let Screen::StorySpoils(_) = &this.screen {
        this.screen = Screen::StorySelect(crate::screens::story::SelectState::new(notice));
        return;
    }
    if let Screen::Rogue(state) = &mut this.screen {
        state.message = notice;
    }
}

/// Whether the controller highlights a card beside a reel's (Pot Luck).
pub(crate) fn on_side(nav: &PadNav) -> bool {
    nav.focused.as_ref().is_some_and(|f| (0..8).any(|i| *f == side_key(i, true) || *f == side_key(i, false)))
}

/// The reel the controller highlights.
pub(crate) fn focused(cx: &App) -> Option<usize> {
    let nav = cx.global::<PadNav>();
    let f = nav.focused.as_ref()?;
    (0..8).find(|&i| *f == slot_key(i) || *f == side_key(i, true) || *f == side_key(i, false))
}

// ------------------------------------------------------------------ the screen

/// Where things are drawn from.
struct View<'a> {
    ro: &'a Roulette,
    save: &'a SaveData,
    db: &'a CardDb,
    img: PathBuf,
    cover: PathBuf,
    mode: RouletteMode,
    lay: Lay,
}

pub(crate) fn spoils_screen(roulette: Option<&Roulette>, save: &SaveData, db: &CardDb, dirs: &Paths, mode: RouletteMode, window: &mut Window, cx: &mut Context<AppView>) -> Div {
    let Some(spoils) = save.spoils() else { return div() };
    let Some(ro) = roulette.filter(|r| r.reels.len() == spoils.cards.len()) else { return div() };
    let area = crate::screens::pack_open::area(window);
    let (ox, oy) = origin(area);
    let (sx, sy) = ro.shake();
    if mode != RouletteMode::ThreeD {
        // The faces the reels run through, loading before they spin.
        for &id in ro.reels.iter().map(|r| &r.card).chain(&ro.source) {
            crate::faces::prefetch(&dirs.img, id, window, cx);
        }
    }
    let v = View { ro, save, db, img: dirs.img.clone(), cover: dirs.cover(), mode, lay: Lay::of(ro.reels.len(), mode) };
    let n = ro.reels.len();

    // The window: plate, heading, reel windows (cards in them unless the
    // 3D layer draws them).
    let mut panel = div()
        .absolute()
        .left(px(ox + sx))
        .top(px(oy + sy))
        .w(px(WIN_W))
        .h(px(WIN_H))
        .child(cy::plate(cy::CUT + 2.0, cy::Paint::panel()))
        .child(cy::brackets(theme::cy(), 6.0))
        .child(heading(spoils, save.rogue.as_ref(), save));
    for i in 0..n {
        panel = panel.child(reel_window(&v, i));
    }
    // Over the cards: the windows' furniture, words and buttons.
    let mut over = div().absolute().left(px(ox + sx)).top(px(oy + sy)).w(px(WIN_W)).h(px(WIN_H));
    for i in 0..n {
        over = over.child(reel_over(&v, i, cx)).children(sides(&v, i, cx)).child(meta(&v, i, cx));
    }
    over = over.child(footer(&v, cx));

    let layer = (mode == RouletteMode::ThreeD).then(|| ro.frame.clone().map(|f| img(ImageSource::Render(f)).size_full())).flatten();
    let ultra = ro.since_ultra().filter(|&t| t < ULTRA_BANNER);
    div()
        .relative()
        .size_full()
        .child(panel)
        .children(layer.map(|l| div().absolute().inset_0().child(l)))
        .child(over)
        .children(ultra.map(ultra_screen))
}

/// "// Victory · Seto Kaiba", SPOILS, and the LP and wallet chips.
fn heading(spoils: &Spoils, run: Option<&RogueRun>, save: &SaveData) -> Div {
    let kicker = match (spoils.shadow, spoils.opponent.is_empty()) {
        (true, true) => "Shadow Duel won".to_string(),
        (true, false) => format!("Shadow Duel won \u{b7} {}", spoils.opponent),
        (false, true) => "Victory".to_string(),
        (false, false) => format!("Victory \u{b7} {}", spoils.opponent),
    };
    let kicker = if spoils.second { format!("{kicker} \u{b7} Second spin") } else { kicker };
    let chip = |label: &'static str, icon: &'static str, color: Hsla, value: String| {
        h_flex()
            .relative()
            .gap_2()
            .px_3()
            .py_1()
            .items_center()
            .child(cy::plate(7.0, cy::Paint::flat(theme::cya(0.3))))
            .child(cy::spaced(label, 12.0, 0.14).text_color(theme::muted()))
            .child(cy::ico(icon, 15.0).text_color(color))
            .child(div().text_size(px(15.0)).text_color(theme::fg()).child(value))
    };
    h_flex()
        .absolute()
        .left(px(30.0))
        .right(px(30.0))
        .top(px(18.0))
        .items_end()
        .gap_4()
        .child(v_flex().gap_1().child(cy::kicker(kicker)).child(cy::title("Spoils", 26.0)))
        .child(div().flex_1())
        .children(run.map(|run| chip("LP", "favorite", rgb(theme::LIME).into(), run.lp.to_string())))
        .child(chip("WALLET", "monetization_on", theme::c(theme::GOLD), save.coins.to_string()))
}

/// Reel `i`'s window, and its cards (2.5D and Slot; 3D draws them on its
/// layer).
fn reel_window(v: &View, i: usize) -> Div {
    let n = v.ro.reels.len();
    let r = &v.ro.reels[i];
    let [x, y, w, h] = v.lay.rect(n, i);
    let lit = (r.state == ReelState::Done).then(|| theme::c(r.tier.color()));
    let edge = lit.unwrap_or(theme::cya(0.25));
    let mut win = div()
        .absolute()
        .left(px(x))
        .top(px(y))
        .w(px(w))
        .h(px(h))
        .overflow_hidden()
        .border_1()
        .border_color(edge)
        .bg(linear_gradient(180.0, linear_color_stop(hsla(0.0, 0.0, 0.0, 0.45), 0.0), linear_color_stop(theme::ca(0x021018, 0.6), 1.0)))
        // Landed: lit in its rarity's colour, glowing more the rarer it is.
        .when_some(lit.filter(|_| r.tier != Tier::Common), |d, c| {
            let (a, blur) = match r.tier {
                Tier::Rare => (0.3, 18.0),
                Tier::Super => (0.35, 22.0),
                _ => (0.5, 30.0),
            };
            d.shadow(cy::halo(c.opacity(a), blur))
        });
    if v.mode != RouletteMode::Slot {
        // The carousel's floor glow and grid.
        win = win
            .child(
                div()
                    .absolute()
                    .left(relative(0.1))
                    .right(relative(0.1))
                    .bottom(px(6.0))
                    .h(px(24.0))
                    .rounded_full()
                    .bg(theme::cya(0.05))
                    .shadow(cy::halo(theme::cya(if r.state == ReelState::Spinning { 0.12 + 0.1 * (v.ro.clock * 8.0).sin().abs() } else { 0.2 }), 20.0)),
            )
            .children((0..(w / 22.0) as usize).map(|k| div().absolute().top(relative(0.3)).bottom_0().left(px(k as f32 * 22.0)).w(px(1.0)).bg(theme::cya(0.04))))
            .children((0..(h / 22.0) as usize).filter(|k| *k as f32 * 22.0 > h * 0.3).map(|k| div().absolute().left_0().right_0().top(px(k as f32 * 22.0)).h(px(1.0)).bg(theme::cya(0.03))));
    }
    match v.mode {
        RouletteMode::ThreeD => win,
        RouletteMode::Flat => win.children(flat_cards(v, i)),
        RouletteMode::Slot => win.children(slot_cards(v, i)),
    }
}

/// The picture of a reel's card (`None`: the back).
fn picture(v: &View, face: Option<CardId>) -> ImageSource {
    face.map_or_else(|| v.cover.clone().into(), |id| card_path(&v.img, id))
}

/// A card drawn by gpui at x, y (its corner in the window), w × h, with a
/// dimming and a rarity glow.
fn flat_card(path: ImageSource, [x, y, w, h]: [f32; 4], alpha: f32, bright: f32, glow_c: Option<Hsla>) -> Div {
    div()
        .absolute()
        .left(px(x))
        .top(px(y))
        .w(px(w.max(0.0)))
        .h(px(h))
        .opacity(alpha)
        .rounded(px(3.0))
        .border_1()
        .border_color(theme::cya(0.35))
        .when_some(glow_c, |d, c| d.border_2().border_color(c).shadow(cy::halo(c, 18.0)))
        .child(img(path).size_full())
        .when(bright < 0.99, |d| d.child(div().absolute().inset_0().bg(hsla(0.0, 0.0, 0.0, 1.0 - bright))))
}

/// The landed card's glow and its sheen (Super, Ultra), in gpui.
fn landed_look(r: &Reel, clock: f32) -> (Option<Hsla>, f32) {
    let Some(l) = r.landed.filter(|_| r.state == ReelState::Done) else { return (None, 1.0) };
    (Some(theme::c(r.tier.color())), pop(clock - l))
}

/// 2.5D: the carousel's cards as flat pictures, narrowed by their angle
/// and shrunk by their depth.
fn flat_cards(v: &View, i: usize) -> Vec<Div> {
    let n = v.ro.reels.len();
    let r = &v.ro.reels[i];
    let [_, _, w, h] = v.lay.rect(n, i);
    let (cw, ch) = (v.lay.cw, v.lay.ch());
    let (p, _) = r.position(v.ro.clock);
    let mut order: Vec<usize> = (0..r.seq.len()).collect();
    order.sort_by(|&a, &b| (b as f32 - p).abs().total_cmp(&(a as f32 - p).abs()));
    order
        .into_iter()
        .filter_map(|k| {
            let d = k as f32 - p;
            let rc = ring(d, cw, false)?;
            let landed = k == r.win && r.state == ReelState::Done;
            let (glow_c, grow) = if landed { landed_look(r, v.ro.clock) } else { (None, 1.0) };
            let (cw2, ch2) = (cw * rc.turn.cos().max(0.0) * rc.k * grow, ch * rc.k * grow);
            let (x, y) = (w / 2.0 + rc.dx - cw2 / 2.0, h / 2.0 + rc.dy - ch2 / 2.0);
            Some(flat_card(picture(v, r.seq[k]), [x, y, cw2, ch2], rc.alpha, rc.bright, glow_c).children(sheen(r, landed, v.ro.clock)))
        })
        .collect()
}

/// Slot: the reel's cards running down past the pay line.
fn slot_cards(v: &View, i: usize) -> Vec<Div> {
    let n = v.ro.reels.len();
    let r = &v.ro.reels[i];
    let [_, _, w, h] = v.lay.rect(n, i);
    let (cw, ch) = (v.lay.cw, v.lay.ch());
    let step = ch + 8.0;
    let (p, _) = r.position(v.ro.clock);
    (0..r.seq.len())
        .filter_map(|k| {
            let d = k as f32 - p;
            if d.abs() * step >= h / 2.0 + ch {
                return None;
            }
            let landed = k == r.win && r.state == ReelState::Done;
            let (glow_c, grow) = if landed { landed_look(r, v.ro.clock) } else { (None, 1.0) };
            let (cw2, ch2) = (cw * grow, ch * grow);
            let (x, y) = ((w - cw2) / 2.0, (h - ch2) / 2.0 + d * step);
            Some(flat_card(picture(v, r.seq[k]), [x, y, cw2, ch2], 1.0, 1.0, glow_c).children(sheen(r, landed, v.ro.clock)))
        })
        .collect()
}

/// A Super's violet or an Ultra's gold sheen over the landed card: a band
/// of light sweeping across every 2.2s (gpui's stand-in for the
/// renderer's foils), and an Ultra's white flash as it lands.
fn sheen(r: &Reel, landed: bool, clock: f32) -> Option<Div> {
    let t = r.landed.map(|l| clock - l).filter(|_| landed)?;
    let color = match r.tier {
        Tier::Super => 0xc4b5fd,
        Tier::Ultra => 0xfff6c2,
        _ => return None,
    };
    // The band: 40% of the card wide, from off the left to off the right.
    let along = (t / 2.2).fract() * 1.8 - 0.4;
    let (clear, lit) = (theme::ca(color, 0.0), theme::ca(color, 0.5));
    let half = |from: Hsla, to: Hsla| div().flex_1().h_full().bg(linear_gradient(90.0, linear_color_stop(from, 0.0), linear_color_stop(to, 1.0)));
    Some(
        div()
            .absolute()
            .inset_0()
            .overflow_hidden()
            .child(h_flex().absolute().top_0().bottom_0().left(relative(along)).w(relative(0.4)).child(half(clear, lit)).child(half(lit, clear)))
            .when(r.tier == Tier::Ultra && t < ULTRA_FLASH, |d| d.child(div().absolute().inset_0().bg(hsla(0.0, 0.0, 1.0, 0.9 * (1.0 - t / ULTRA_FLASH))))),
    )
}

/// Over reel `i`'s cards: its furniture by style, TAP TO SPIN, and its
/// click (and controller) target.
fn reel_over(v: &View, i: usize, cx: &mut Context<AppView>) -> Div {
    let n = v.ro.reels.len();
    let r = &v.ro.reels[i];
    let [x, y, w, h] = v.lay.rect(n, i);
    let (cw, ch) = (v.lay.cw, v.lay.ch());
    let key = slot_key(i);
    let t = cx.global::<PadNav>().hot_t(&key);
    let idle = r.state == ReelState::Idle;
    let first_idle = v.ro.reels.iter().position(|r| r.state == ReelState::Idle);
    let mut el = div()
        .id(key.clone())
        .size_full()
        .when(idle, |d| d.cursor_pointer())
        .when(t > 0.0, |d| d.border_2().border_color(theme::cy().opacity(t)));
    match v.mode {
        RouletteMode::ThreeD | RouletteMode::Flat => {
            // Brackets round the middle card while it spins.
            let fade = if r.state == ReelState::Done { 0.0 } else { 1.0 };
            el = el.child(corner_brackets(w, h, cw + 18.0, ch + 18.0, theme::cy().opacity(fade)));
        }
        RouletteMode::Slot => {
            let dark = theme::ca(0x020a10, 0.95);
            let clear = theme::ca(0x020a10, 0.0);
            el = el
                .child(div().absolute().left_0().right_0().top_0().h(relative(0.26)).bg(linear_gradient(180.0, linear_color_stop(dark, 0.0), linear_color_stop(clear, 1.0))))
                .child(div().absolute().left_0().right_0().bottom_0().h(relative(0.26)).bg(linear_gradient(0.0, linear_color_stop(dark, 0.0), linear_color_stop(clear, 1.0))));
            if r.state != ReelState::Done {
                // The pay line, and its arrows.
                let band = ch + 10.0;
                let top = (h - band) / 2.0;
                let line = |y: f32| div().absolute().left(px(6.0)).right(px(6.0)).top(px(y)).h(px(2.0)).bg(theme::mg().opacity(0.75));
                let arrow = |left: bool| {
                    div()
                        .absolute()
                        .top(px(h / 2.0 - 9.0))
                        .when(left, |d| d.left(px(0.0)))
                        .when(!left, |d| d.right(px(0.0)))
                        .text_size(px(14.0))
                        .text_color(theme::mg())
                        .child(if left { "\u{25b6}" } else { "\u{25c0}" })
                };
                el = el.child(line(top)).child(line(top + band - 2.0)).child(arrow(true)).child(arrow(false));
            }
            // The bulbs down both sides: chasing while it spins, lit in the
            // rarity's colour once it lands.
            let blink = (v.ro.clock * 4.0) as i64;
            let bulb = |k: usize, side: bool| {
                let on = match r.state {
                    ReelState::Spinning => (k as i64 + blink + side as i64) % 2 == 0,
                    ReelState::Done => true,
                    ReelState::Idle => false,
                };
                let c = if r.state == ReelState::Done { theme::c(r.tier.color()) } else { theme::cy() };
                div()
                    .size(px(6.0))
                    .rounded_full()
                    .bg(if on { c } else { theme::cya(0.25) })
                    .when(on, |d| d.shadow(cy::halo(c, 6.0)))
            };
            for side in [false, true] {
                el = el.child(
                    v_flex()
                        .absolute()
                        .top(px(8.0))
                        .bottom(px(8.0))
                        .when(!side, |d| d.left(px(6.0)))
                        .when(side, |d| d.right(px(6.0)))
                        .justify_between()
                        .children((0..6).map(|k| bulb(k, side))),
                );
            }
        }
    }
    if idle {
        // TAP TO SPIN, floating.
        let k = (v.ro.clock / 1.8 * 2.0 * PI).sin();
        el = el.child(
            div()
                .absolute()
                .inset_0()
                .flex()
                .items_center()
                .justify_center()
                .child(
                    cy::bold(cw * 0.1)
                        .relative()
                        .top(px(-k * 0.04 * cw * 0.5))
                        .opacity(0.78 + 0.22 * k)
                        .text_color(white())
                        .child(cy::spaced("TAP TO SPIN", cw * 0.1, 0.16)),
                ),
        );
    }
    let target = Target::new(key).primary_if(first_idle == Some(i) || (first_idle.is_none() && i == 0)).group("spoils");
    let el = nav::custom(target, true, el, cx, Some(Box::new(move |this: &mut AppView, _: &mut Window, cx: &mut Context<AppView>| {
        spin(this, i);
        cx.notify();
    })), None);
    div().absolute().left(px(x)).top(px(y)).w(px(w)).h(px(h)).child(el)
}

/// Pot Luck: the cards at landed reel `i`'s left and right, each a button
/// that takes it instead, while no reel was moved yet.
fn sides(v: &View, i: usize, cx: &mut Context<AppView>) -> Vec<Div> {
    let r = &v.ro.reels[i];
    let Some(&beside) = v.save.spoils().and_then(|s| s.beside.get(i)).filter(|_| r.state == ReelState::Done) else { return Vec::new() };
    let [x, y, w, h] = v.lay.rect(v.ro.reels.len(), i);
    let (cw, ch) = (v.lay.cw, v.lay.ch());
    let mut out = Vec::new();
    for (left, card) in [(true, beside[0]), (false, beside[1])] {
        // On the carousel they stand there; the slot machine's are above
        // and below, mostly out of sight, so it shows them small.
        let slot = v.mode == RouletteMode::Slot;
        let (mid, cw2, ch2) = if slot {
            let small = (cw * 0.62).min((w - cw) / 2.0 - 30.0);
            ((cw + small) / 2.0 + 10.0, small, small * CARD_RATIO)
        } else {
            let Some(rc) = ring(1.0, cw, v.mode == RouletteMode::ThreeD) else { continue };
            (rc.dx.abs(), cw * rc.turn.cos() * rc.k, ch * rc.k)
        };
        let mid = w / 2.0 + if left { -mid } else { mid };
        let (x0, x1) = ((mid - cw2 / 2.0).max(1.0), (mid + cw2 / 2.0).min(w - 1.0));
        let key = side_key(i, left);
        let t = cx.global::<PadNav>().hot_t(&key);
        let tag = h_flex()
            .absolute()
            .left_0()
            .right_0()
            .bottom(px(6.0))
            .justify_center()
            .child(div().px(px(6.0)).py(px(2.0)).bg(theme::cy()).text_color(rgb(0x02070d)).text_size(px(10.0)).font_family(theme::DISPLAY).font_weight(FontWeight::BOLD).child("TAKE"));
        let el = div()
            .id(key.clone())
            .size_full()
            .cursor_pointer()
            .border_2()
            .border_color(theme::cy().opacity(0.35 + 0.65 * t))
            .when(slot, |d| d.child(img(picture(v, Some(card))).size_full()))
            .child(tag);
        let el = nav::custom(Target::new(key).group("spoils"), true, el, cx, Some(Box::new(move |this: &mut AppView, _: &mut Window, cx: &mut Context<AppView>| {
            cx.stop_propagation();
            nudge(this, i, left);
            cx.notify();
        })), None);
        out.push(div().absolute().left(px(x + x0)).top(px(y + (h - ch2) / 2.0)).w(px(x1 - x0)).h(px(ch2)).child(el));
    }
    out
}

/// Corner brackets round a w × h box centred in a `ww` × `wh` window.
fn corner_brackets(ww: f32, wh: f32, w: f32, h: f32, c: Hsla) -> Div {
    let (x0, y0) = ((ww - w) / 2.0, (wh - h) / 2.0);
    let arm = |x: f32, y: f32, aw: f32, ah: f32| div().absolute().left(px(x)).top(px(y)).w(px(aw)).h(px(ah)).bg(c);
    let (l, t, r, b) = (x0, y0, x0 + w, y0 + h);
    div()
        .absolute()
        .inset_0()
        .child(arm(l, t, 14.0, 2.0))
        .child(arm(l, t, 2.0, 14.0))
        .child(arm(r - 14.0, t, 14.0, 2.0))
        .child(arm(r - 2.0, t, 2.0, 14.0))
        .child(arm(l, b - 2.0, 14.0, 2.0))
        .child(arm(l, b - 14.0, 2.0, 14.0))
        .child(arm(r - 14.0, b - 2.0, 14.0, 2.0))
        .child(arm(r - 2.0, b - 14.0, 2.0, 14.0))
}

/// Under reel `i`: the card's name (once landed), its rarity and the
/// reroll button.
fn meta(v: &View, i: usize, cx: &mut Context<AppView>) -> Div {
    let n = v.ro.reels.len();
    let r = &v.ro.reels[i];
    let [x, y, w, h] = v.lay.rect(n, i);
    let done = r.state == ReelState::Done;
    let name = match r.state {
        ReelState::Idle => None,
        ReelState::Spinning => None,
        ReelState::Done => Some(v.db.get(r.card).map_or_else(|| r.card.to_string(), |c| c.name.clone())),
    };
    let waiting = match r.state {
        ReelState::Idle => "NOT SPUN",
        _ => "REVEALING\u{2026}",
    };
    let label = match name {
        Some(n) => div().flex_1().min_w_0().overflow_hidden().whitespace_nowrap().text_ellipsis().text_size(px(14.0)).text_color(theme::fg()).child(n),
        None => div().flex_1().min_w_0().child(cy::spaced(waiting, 12.0, 0.14).text_color(theme::muted())),
    };
    let tag = done.then(|| {
        div()
            .flex_none()
            .px(px(6.0))
            .pt(px(3.0))
            .pb(px(2.0))
            .bg(r.tier.tag())
            .font_family(theme::DISPLAY)
            .font_weight(FontWeight::BOLD)
            .text_size(px(10.0))
            .text_color(rgb(0x02070d))
            .child(r.tier.label())
    });
    // Scrapbook: a second copy of it comes too.
    let twice = done && v.save.spoils().is_some_and(|s| s.normal_copies) && rogue::is_normal_monster(v.db, r.card);
    let twice = twice.then(|| div().flex_none().text_size(px(13.0)).font_weight(FontWeight::BOLD).text_color(theme::cy()).child("x2"));
    // The reroll: 15 coins (or LP with Blood Toll; Free Spin's first is
    // free), once landed.
    let price = v.save.spoils().map_or(rogue::SPOILS_REROLL_PRICE, Spoils::reroll_price);
    let lp = v.save.rogue.as_ref().is_some_and(RogueRun::pays_in_lp);
    let (icon, amount) = if lp { ("favorite", (price as i32 * rogue::LP_PER_COIN).to_string()) } else { ("monetization_on", price.to_string()) };
    let can = done && !v.ro.busy_slot(i) && v.save.can_pay(price);
    let gold = theme::c(theme::GOLD);
    let button = h_flex()
        .id(("spoils-reroll", i))
        .relative()
        .flex_none()
        .h(px(26.0))
        .px(px(9.0))
        .gap_1()
        .items_center()
        .text_size(px(14.0))
        .text_color(gold)
        .bg(gold.opacity(0.1))
        .border_1()
        .border_color(gold.opacity(0.45))
        .when(!can, |d| d.opacity(0.3))
        .when(can, |d| {
            d.cursor_pointer().hover(|s| s.bg(gold).text_color(rgb(0x02070d))).on_click(cx.listener(move |this, _, _, cx| {
                cx.stop_propagation();
                reroll(this, i);
                cx.notify();
            }))
        })
        .child(cy::ico("refresh", 15.0))
        .when(price > 0, |d| d.child(cy::ico(icon, 13.0)))
        .child(if price > 0 { amount } else { "Free".into() });
    h_flex()
        .absolute()
        .left(px(x))
        .top(px(y + h))
        .w(px(w))
        .h(px(META_H))
        .pt(px(6.0))
        .px(px(2.0))
        .gap_2()
        .items_center()
        .child(label)
        .children(twice)
        .children(tag)
        .child(button)
}

impl Roulette {
    /// Reel `i` is moving.
    fn busy_slot(&self, i: usize) -> bool {
        self.reels.get(i).is_some_and(|r| r.state == ReelState::Spinning)
    }
}

/// While a reel can be moved: what the highlighted side card is, or that
/// one can be taken.
fn side_hint(v: &View, cx: &App) -> Option<String> {
    let beside = &v.save.spoils()?.beside;
    let nav = cx.global::<PadNav>();
    let landed = |i: &usize| v.ro.reels.get(*i).is_some_and(|r| r.state == ReelState::Done);
    let name = |id: CardId| v.db.get(id).map_or_else(|| id.to_string(), |c| c.name.clone());
    for (i, sides) in beside.iter().enumerate().filter(|(i, _)| landed(i)) {
        for (left, card) in [(true, sides[0]), (false, sides[1])] {
            if nav.is_hot(&side_key(i, left)) {
                let tier = Tier::of(rogue::card_rarity(v.db, card)).label();
                return Some(format!("Take {} ({tier}) instead of {}", name(card), name(v.ro.reels[i].card)));
            }
        }
    }
    (!beside.is_empty() && v.ro.all_done()).then(|| "Pot Luck: move 1 wheel to the card at its left or right".into())
}

/// SPIN ALL, the hint, CONTINUE.
fn footer(v: &View, cx: &mut Context<AppView>) -> Div {
    let idle = v.ro.idle();
    let busy = v.ro.busy();
    let again = v.save.spoils().is_some_and(|s| s.again);
    let hint = if busy {
        "Revealing\u{2026}".to_string()
    } else if idle == v.ro.reels.len() {
        if idle == 1 { "Tap the card to spin".into() } else { "Tap a card to spin".into() }
    } else if idle > 0 {
        format!("{idle} left to spin")
    } else if again {
        "Pot Luck: the card roulette spins again".into()
    } else {
        "All cards added to your trunk".into()
    };
    let hint = side_hint(v, cx).unwrap_or(hint);
    let all = nav::button(Target::new(ALL_KEY).group("spoils-foot"), Btn::new(ALL_KEY).icon("casino").label("Spin all"), idle == 0, cx, |this, _, cx| {
        spin_all(this);
        cx.notify();
    });
    let go = nav::button(
        Target::new(CONTINUE_KEY).group("spoils-foot").primary_if(v.ro.all_done()),
        Btn::new(CONTINUE_KEY).primary().label(if again && v.ro.all_done() { "Spin again" } else { "Continue" }).icon("chevron_right"),
        !v.ro.all_done(),
        cx,
        |this, _, cx| {
            accept(this);
            cx.notify();
        },
    );
    h_flex()
        .absolute()
        .left(px(30.0))
        .right(px(30.0))
        .bottom(px(20.0))
        .h(px(46.0))
        .gap_4()
        .items_center()
        .child(all)
        .child(div().flex_1().flex().justify_center().child(cy::spaced(&hint.to_uppercase(), 13.0, 0.14).text_color(theme::muted())))
        .child(go)
}

/// An Ultra Rare's answer over the whole screen: a white flash and the
/// ULTRA RARE banner, `t` seconds in.
fn ultra_screen(t: f32) -> Div {
    let flash = (t < ULTRA_FLASH).then(|| div().absolute().inset_0().bg(hsla(0.0, 0.0, 1.0, 0.85 * (1.0 - t / ULTRA_FLASH))));
    // In big and wide, holds, then fades.
    let k = t / ULTRA_BANNER;
    let (alpha, scale) = if k < 0.18 {
        let e = k / 0.18;
        (e, 1.6 - 0.6 * e)
    } else if k < 0.75 {
        (1.0, 1.0)
    } else {
        let e = (k - 0.75) / 0.25;
        (1.0 - e, 1.0 - 0.04 * e)
    };
    let gold = theme::c(0xfacc15);
    div()
        .absolute()
        .inset_0()
        .children(flash)
        .child(
            div()
                .absolute()
                .left_0()
                .right_0()
                .top(relative(0.41))
                .flex()
                .justify_center()
                .opacity(alpha.clamp(0.0, 1.0))
                .child(
                    div().rounded_full().shadow(cy::halo(gold.opacity(0.35 * alpha), 60.0)).child(
                        pfx::chroma("ULTRA RARE", 54.0 * scale, 3.0, rgb(0xfff3b0).into()).font_family(theme::DISPLAY).font_weight(FontWeight::BLACK),
                    ),
                ),
        )
}

#[cfg(test)]
mod tests {
    // Not a glob: gpui's `test` macro would shadow the standard one.
    use super::{GRID_H, GRID_W, GRID_X, GRID_Y, Lay, META_H, RUN_OUT, Rarity, Reel, ReelState, RouletteMode, SPIN_SECS, Tier, ring};

    fn reel(win: usize, over: f32) -> Reel {
        Reel {
            state: ReelState::Spinning,
            card: 1,
            tier: Tier::Common,
            seq: vec![None; win + 1 + RUN_OUT],
            win,
            from: 0.0,
            t0: 0.0,
            dur: SPIN_SECS,
            over,
            shown: 0,
            last_p: 0.0,
            landed: None,
        }
    }

    #[test]
    fn a_reel_swings_past_its_card_and_lands_on_it() {
        for over in [0.14, 0.32] {
            let r = reel(15, over);
            assert_eq!(r.position(0.0), (0.0, false));
            // Past the prize before the end...
            let most = (1..32).map(|k| r.position(SPIN_SECS * k as f32 / 32.0).0).fold(0.0, f32::max);
            assert!(most > 15.0 + over * 0.9, "{most}");
            // ...and on it, landed, at the end.
            let (p, done) = r.position(SPIN_SECS);
            assert!(done && (p - 15.0).abs() < 1e-4, "{p}");
            assert!(!r.position(SPIN_SECS - 0.01).1);
        }
    }

    #[test]
    fn a_nudged_reel_goes_from_its_card_to_the_next() {
        for (win, over) in [(16, 0.06), (14, -0.06)] {
            let r = Reel { from: 15.0, dur: 0.7, ..reel(win, over) };
            assert_eq!(r.position(0.0), (15.0, false));
            for k in 0..=20 {
                let (p, _) = r.position(0.7 * k as f32 / 20.0);
                assert!((p - 15.0).abs() < 1.2 && (p - 15.0) * (win as f32 - 15.0) >= 0.0, "{p}");
            }
            let (p, done) = r.position(0.7);
            assert!(done && (p - win as f32).abs() < 1e-4);
        }
    }

    #[test]
    fn reels_sit_inside_the_grid_without_overlapping() {
        for mode in [RouletteMode::ThreeD, RouletteMode::Flat, RouletteMode::Slot] {
            for n in [1, 2, 3, 5, 6, 7, 8] {
                let lay = Lay::of(n, mode);
                let rects: Vec<[f32; 4]> = (0..n).map(|i| lay.rect(n, i)).collect();
                for (i, &[x, y, w, h]) in rects.iter().enumerate() {
                    assert!(x >= GRID_X && x + w <= GRID_X + GRID_W, "{mode:?} {n} #{i} across");
                    assert!(y >= GRID_Y && y + h + META_H <= GRID_Y + GRID_H, "{mode:?} {n} #{i} down");
                    // The card fits its window.
                    assert!(lay.ch() < h && lay.cw < w);
                    for &[x2, y2, w2, h2] in &rects[..i] {
                        let apart = x + w <= x2 || x2 + w2 <= x || y + h + META_H <= y2 || y2 + h2 + META_H <= y;
                        assert!(apart, "{mode:?} {n}: #{i} overlaps");
                    }
                }
            }
        }
    }

    #[test]
    fn the_carousel_shrinks_and_turns_cards_away_from_the_middle() {
        let mid = ring(0.0, 100.0, true).expect("shown");
        assert!(mid.dx.abs() < 1e-4 && (mid.k - 1.0).abs() < 1e-4 && mid.turn == 0.0);
        let next = ring(1.0, 100.0, true).expect("shown");
        // Later cards come in from the left, further back.
        assert!(next.dx < 0.0 && next.k < 1.0 && next.alpha < 1.0);
        assert!(ring(3.5, 100.0, true).is_none());
    }

    #[test]
    fn rarities_fold_into_four() {
        assert_eq!(Tier::of(Rarity::ShortPrint), Tier::Common);
        assert_eq!(Tier::of(Rarity::Secret), Tier::Ultra);
    }
}
