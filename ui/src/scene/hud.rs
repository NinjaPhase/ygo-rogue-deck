//! The in-frame HUD, drawn by the scene renderer on top of the field: LP
//! bars and turn info, the phase buttons, ATK/DEF labels and the 2D effects
//! (banners, the shown card, LP changes; see `crate::fx`). Layout is in
//! logical pixels (gpui's), scaled to the frame's physical pixels.

use duel_core::{CardId, CardRef, Phase, PlayerId};

use super::clash::{self, ClashView, Figure, Figures};
use super::gpu::{Blend, DrawItem, TexId};
use super::text::{Align, Face, Font};
use super::{HUMAN, Renderer};
use crate::fx::{Life, ShowStyle};
use crate::theme::{BG, DEEP, FG, LIME, ON_LIT, RED};
use crate::util::grouped;

/// Left area kept free for the card detail panel (gpui).
pub const DETAIL_W: f32 = 270.0;
/// A name plate: the player's name, the LP bar, the LP count.
pub const PLATE_W: f32 = 236.0;
/// A Duel Spirit's colour (Spirit Mode).
const SPIRIT: u32 = 0xb79bff;
pub const PLATE_H: f32 = 80.0;
/// The portrait box beside a name plate (gpui draws the picture).
pub const AVATAR: f32 = 76.0;
const AVATAR_GAP: f32 = 12.0;
/// From the window's edges.
pub const EDGE: f32 = 16.0;
/// The duel track: TURN n, the phase plates, End Turn.
const TURN_W: f32 = 78.0;
const BTN_W: f32 = 46.0;
const END_W: f32 = 118.0;
const BTN_H: f32 = 32.0;
const BTN_GAP: f32 = 6.0;
/// The track's top, below the Shadow Duel marquee.
const TRACK_TOP: f32 = 22.0;
/// "99999/99999": the widest ATK/DEF a plate fits.
const STAT_FIT: &str = "99999/99999";
/// The Shadow Duel marquee across the top.
const MARQUEE_H: f32 = 18.0;
/// LP segments in a bar.
const SEGMENTS: usize = 20;
/// EDOPro lays out its 2D effects on a 1024x640 window.
const EDO_H: f32 = 640.0;
const SHOW_W: f32 = 177.0;
const SHOW_H: f32 = 254.0;
/// The activation boom: when each circle appears (0..1 through the effect)
/// and its radius as a share of half the shown card's height. Circles stay
/// once shown, stacking up in rings.
const BOOM_STEPS: [(f32, f32); 4] = [(0.10, 0.45), (0.25, 0.65), (0.40, 0.85), (0.55, 1.05)];
const BOOM_ALPHA: f32 = 0.3;

/// Coin and die sizes and how high they go, in EDOPro pixels (see `EDO_H`).
const COIN_SIZE: f32 = 110.0;
const COIN_RISE: f32 = 150.0;
/// Half-turns a coin makes before it lands (even: it lands on the face it
/// started on, which is drawn as the result).
const COIN_HALF_TURNS: f32 = 12.0;
const DIE_SIZE: f32 = 100.0;
const DIE_DROP: f32 = 170.0;
/// Quarter-turns a die tumbles through before it settles.
const DIE_TURNS: u32 = 9;
const GOLD: [f32; 3] = [1.0, 0.84, 0.3];
const SILVER: [f32; 3] = [0.86, 0.89, 0.96];

/// Fade out over the last 15% of an effect.
fn fade_out(t: f32) -> f32 {
    if t > 0.85 { ((1.0 - t) / 0.15).max(0.0) } else { 1.0 }
}

/// A short bump 0 -> 1 -> 0 over `[a, a + len]`.
pub(crate) fn bump(u: f32, a: f32, len: f32) -> f32 {
    if (a..a + len).contains(&u) { (std::f32::consts::PI * (u - a) / len).sin() } else { 0.0 }
}

/// How a tossed coin is drawn at `u` (0..1 through its own toss).
#[derive(Debug, Clone, Copy, PartialEq)]
struct CoinFlip {
    /// Share of the coin's size: the width narrows as it turns edge-on.
    width: f32,
    height: f32,
    /// Height above the ground, 0..1.
    lift: f32,
    /// Whether the face that lands up (the result) is showing.
    front: bool,
    /// The result label's alpha.
    label: f32,
}

/// Up and down in the first 60%, turning over and over and slowing as it
/// falls; then a squash as it lands, and the label.
fn coin_flip(u: f32) -> CoinFlip {
    const AIR: f32 = 0.6;
    let f = (u / AIR).min(1.0);
    let theta = COIN_HALF_TURNS * std::f32::consts::PI * (1.0 - (1.0 - f).powi(3));
    let cos = theta.cos();
    let squash = bump(u, AIR, 0.1);
    CoinFlip {
        width: cos.abs().max(0.06) * (1.0 + 0.1 * squash),
        height: 1.0 - 0.12 * squash,
        lift: if f < 1.0 { (std::f32::consts::PI * f).sin().max(0.0) } else { 0.0 },
        front: cos >= 0.0,
        label: ((u - 0.65) / 0.1).clamp(0.0, 1.0),
    }
}

/// How a rolled die is drawn at `t` (0..1 through the roll).
#[derive(Debug, Clone, Copy, PartialEq)]
struct DieRoll {
    width: f32,
    height: f32,
    lift: f32,
    /// Sideways offset, in units of 90 EDOPro pixels.
    dx: f32,
    face: u8,
    label: f32,
}

/// The faces shown while tumbling: varied, no face twice in a row, ending
/// on `result`.
fn tumble_face(step: u32, result: u8) -> u8 {
    if step >= DIE_TURNS {
        return result;
    }
    let pick = |s: u32| ((result as u32 + s * s * 3 + s * 5) % 6) as u8 + 1;
    let mut f = pick(step);
    let next = if step + 1 >= DIE_TURNS { result } else { pick(step + 1) };
    let prev = if step == 0 { 0 } else { pick(step - 1) };
    while f == prev || f == next {
        f = f % 6 + 1;
    }
    f
}

/// Drops in and bounces twice while tumbling through faces (each turn
/// narrows it along one axis, the faces swapping when it is thinnest), then
/// pops on the result.
fn die_roll(t: f32, result: u8) -> DieRoll {
    const AIR: f32 = crate::fx::DICE_LAND;
    let f = (t / AIR).min(1.0);
    // A fall, then two smaller bounces (parabolic arcs).
    let arc = |a: f32, b: f32, peak: f32| {
        let s = (f - a) / (b - a);
        peak * 4.0 * s * (1.0 - s)
    };
    let lift = if f < 0.35 {
        1.0 - (f / 0.35).powi(2)
    } else if f < 0.72 {
        arc(0.35, 0.72, 0.3)
    } else if f < 1.0 {
        arc(0.72, 1.0, 0.1)
    } else {
        0.0
    };
    let turns = DIE_TURNS as f32 * (1.0 - (1.0 - f).powi(2));
    let step = turns.floor() as u32;
    let s = turns.fract();
    // The face changes halfway through each quarter-turn, when edge-on.
    let face = tumble_face(if s < 0.5 { step } else { step + 1 }, result);
    let thin = if f < 1.0 { 0.55 * (std::f32::consts::PI * s).sin() } else { 0.0 };
    let pop = 1.0 + 0.15 * bump(t, AIR, 0.08);
    let (mut width, mut height) = (pop, pop);
    if step % 2 == 0 {
        width *= 1.0 - thin;
    } else {
        height *= 1.0 - thin;
    }
    DieRoll {
        width,
        height,
        lift,
        dx: -(1.0 - f).powi(2) + 0.08 * (f * 25.0).sin() * (1.0 - f),
        face,
        label: ((t - AIR - 0.03) / 0.06).clamp(0.0, 1.0),
    }
}

pub const PHASES: [(Phase, &str); 6] = [
    (Phase::Draw, "DP"),
    (Phase::Standby, "SP"),
    (Phase::Main1, "M1"),
    (Phase::Battle, "BP"),
    (Phase::Main2, "M2"),
    (Phase::End, "EP"),
];

/// A clickable HUD button.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum HudButton {
    Phase(Phase),
    EndTurn,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PlayerHud {
    pub name: String,
    pub lp: i32,
    /// LP at the start (the bar is full there).
    pub start_lp: i32,
    /// Whose turn it is.
    pub active: bool,
    /// A portrait box beside the plate (gpui draws it).
    pub avatar: bool,
    /// Its LP alight (effect damage) or filling (a gain): the colour, and
    /// how much of it.
    pub glow: Option<(u32, f32)>,
    /// Spell Counters on its Duel Spirit, and the most it can hold.
    pub counters: Option<(u32, u32)>,
    /// The coins they have, and those their sigils promise for a win, when a
    /// sigil or group in the Duel is about them (Treasury, Prize Belt).
    pub coins: Option<(u32, u32)>,
}

/// A monster's ATK/DEF, drawn on a plate the card's width under it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StatPlate {
    pub r: CardRef,
    pub atk: i32,
    pub def: i32,
    /// The printed figures: higher is drawn lime, lower red.
    pub base_atk: i32,
    pub base_def: i32,
    /// In Defense Position: DEF is the figure lit, ATK dimmed.
    pub defense: bool,
}

/// A number on a field card's badge; rolling in from `from` while
/// `roll` < 1 (its tick playing).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Shown {
    pub n: u32,
    /// A timer's turns in all (pips when 3 or fewer), or the counters' limit.
    pub max: Option<u32>,
    pub from: Option<u32>,
    pub roll: f32,
}

/// What a rising chip says.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChipKind {
    Turn,
    SpellCounter,
    Counter,
}

/// A field card's badges (see `docs/design/ui-themes/counters.js`): a
/// turn timer plate under it, a doomed monster's skull tag top right, its
/// counters top left; while one changes, a chip rising over it.
#[derive(Debug, Clone, PartialEq)]
pub struct CardBadges {
    pub r: CardRef,
    pub defense: bool,
    pub timer: Option<Shown>,
    pub doom: Option<Shown>,
    pub counter: Option<Shown>,
    /// Spell Counters (a gem), else other counters (a dot).
    pub spell: bool,
    /// The chip over it: the change, what changed, 0..1 through its cue.
    pub chip: Option<(i32, ChipKind, f32)>,
}

/// A 2D effect in progress; `t` runs 0..1.
#[derive(Debug, Clone, PartialEq)]
pub enum HudEffect {
    Banner { text: String, t: f32 },
    /// A card shown big; `face`: a sigil or curse, drawn as its own face
    /// (it has no card picture).
    /// `token_from`: a Token's summoner (`FieldCard::token_from`), for its artwork.
    Showcase { card: CardId, style: ShowStyle, token_from: Option<(CardId, u8)>, t: f32, face: Option<ShowFace> },
    /// LP paid or lost.
    Lp { player: PlayerId, delta: i32, t: f32 },
    /// Effect damage or LP gained, and ms into it (see [`super::clash::life`]).
    Life(Life, f32),
    /// A battle: its numbers, the flash and the damage (the cards are on
    /// the field, see [`super::clash`]).
    Clash(Box<ClashView>),
    /// Coins flipping onto `results` (see [`crate::fx::CueKind::Coin`]).
    Coin { results: Vec<bool>, t: f32 },
    /// A die tumbling onto `result`; `mine`: the human rolled it.
    Dice { mine: bool, result: u8, t: f32 },
}

/// A sigil's or curse's face, shown big in place of a card picture: its
/// name, its art (a sigil's icon, a curse's skull), what it is and whose,
/// and its effect (see `docs/design/ui-themes/curses.js`).
#[derive(Debug, Clone, PartialEq)]
pub struct ShowFace {
    pub name: String,
    pub curse: bool,
    /// What it is called, if not a curse ("RELIC", "SIGIL").
    pub word: &'static str,
    /// Whose it is: "Yours", or the opponent's name.
    pub owner: String,
    /// The opponent's (their name on a red tag).
    pub theirs: bool,
    pub text: String,
    /// The sigil's icon file (a curse has none).
    pub icon: Option<std::path::PathBuf>,
}

/// The textures the 2D effects draw with.
#[derive(Debug, Clone, Copy)]
pub struct FxTex {
    /// A white disc: the activation boom, and (tinted) shadows.
    pub disc: TexId,
    /// Tails, heads.
    pub coin: [TexId; 2],
    /// Faces 1 to 6.
    pub die: [TexId; 6],
}

/// Everything the HUD shows.
#[derive(Debug, Clone, PartialEq)]
pub struct Hud {
    pub players: [PlayerHud; 2],
    /// Turn number and whose turn, or the result.
    pub center: String,
    pub turn: u32,
    /// The duel is over (`center` is the result).
    pub over: bool,
    /// A Shadow Duel: the red palette and the marquee.
    pub shadow: bool,
    /// Seconds on the backdrop's clock: where the marquee has scrolled to.
    pub clock: f32,
    pub phase: Phase,
    /// Buttons that can be clicked now.
    pub enabled: Vec<HudButton>,
    pub hover: Option<HudButton>,
    /// The button the controller highlights.
    pub pad_focus: Option<HudButton>,
    /// ATK/DEF under monsters.
    pub labels: Vec<StatPlate>,
    /// Timers and counters on field cards.
    pub badges: Vec<CardBadges>,
    /// The links waiting on the chain: their numbers.
    pub chain: Vec<crate::fx::LinkView>,
    pub effect: Option<HudEffect>,
}

/// A damage number's red.
const HURT: u32 = 0xff5c78;

/// The opponent's name plate (top right, its portrait, if any, to the
/// right of it).
pub fn opponent_plate(w: f32, avatar: bool) -> [f32; 4] {
    let x1 = w - EDGE - if avatar { AVATAR + AVATAR_GAP } else { 0.0 };
    [x1 - PLATE_W, EDGE, x1, EDGE + PLATE_H]
}

/// The human's name plate (bottom left, above the controls ribbon; its
/// portrait, if any, to the left of it).
pub fn human_plate(h: f32, avatar: bool) -> [f32; 4] {
    let x0 = EDGE + if avatar { AVATAR + AVATAR_GAP } else { 0.0 };
    let y1 = h - crate::widgets::nav::RIBBON_H - 12.0;
    [x0, y1 - PLATE_H, x0 + PLATE_W, y1]
}

/// Both players' plates, by player.
pub fn plates(hud: &Hud, w: f32, h: f32) -> [[f32; 4]; 2] {
    std::array::from_fn(|p| if p == HUMAN { human_plate(h, hud.players[p].avatar) } else { opponent_plate(w, hud.players[p].avatar) })
}

/// The duel track's whole width: TURN n, the phase plates, End Turn.
fn track_width() -> f32 {
    TURN_W + PHASES.len() as f32 * (BTN_W + BTN_GAP) + 8.0 + END_W
}

/// Where the duel track starts: centred between the detail panel and the
/// opponent's name plate.
fn track_x(w: f32) -> f32 {
    // Clear of the opponent's plate with a portrait, so it stays put.
    let (l, r) = (DETAIL_W + 16.0, opponent_plate(w, true)[0] - 12.0);
    (l + ((r - l - track_width()) / 2.0).max(0.0)).round()
}

/// The duel track's box (x0, y0, x1, y1), for what lines up under it (the
/// FULL CHAIN / NO CHAIN badge).
pub fn track_rect(w: f32) -> [f32; 4] {
    let x = track_x(w);
    [x, TRACK_TOP, x + track_width(), TRACK_TOP + BTN_H]
}

/// Where each button sits, in logical pixels (x0, y0, x1, y1): one row
/// at the top centre, after the turn number.
pub fn buttons(w: f32, _h: f32) -> Vec<(HudButton, [f32; 4])> {
    let mut x = track_x(w) + TURN_W;
    let mut out: Vec<(HudButton, [f32; 4])> = PHASES
        .iter()
        .map(|&(p, _)| {
            let r = [x, TRACK_TOP, x + BTN_W, TRACK_TOP + BTN_H];
            x += BTN_W + BTN_GAP;
            (HudButton::Phase(p), r)
        })
        .collect();
    x += 8.0;
    out.push((HudButton::EndTurn, [x, TRACK_TOP, x + END_W, TRACK_TOP + BTN_H]));
    out
}

fn rgb(c: u32, a: f32) -> [f32; 4] {
    [
        ((c >> 16) & 0xff) as f32 / 255.0,
        ((c >> 8) & 0xff) as f32 / 255.0,
        (c & 0xff) as f32 / 255.0,
        a,
    ]
}


/// The HUD's colours: normal, or a Shadow Duel's.
#[derive(Clone, Copy)]
struct Pal {
    /// Lines, the current phase, the player's side.
    lead: u32,
    /// The opponent's side, End Turn, damage.
    accent: u32,
    /// Plate bodies.
    body: u32,
    muted: [f32; 4],
}

fn pal(shadow: bool) -> Pal {
    if shadow {
        Pal { lead: 0xff3b5c, accent: 0xffb020, body: 0x1a0610, muted: [1.0, 0.65, 0.7, 0.7] }
    } else {
        Pal { lead: 0x19f0ff, accent: 0xff2bd6, body: DEEP, muted: [0.67, 0.92, 0.96, 0.62] }
    }
}

struct Painter<'a> {
    font: &'a mut Font,
    /// Logical -> physical pixels.
    s: f32,
    items: Vec<DrawItem>,
}

impl Painter<'_> {
    fn rect(&mut self, r: [f32; 4], tint: [f32; 4]) {
        let s = self.s;
        self.items.push(DrawItem::Screen {
            rect: r.map(|v| (v * s).round()),
            uv: [0.0; 4],
            tex: None,
            tint,
        });
    }

    /// A chamfered plate (top-left and bottom-right corners cut by `cut`):
    /// `edge`, then `body` 1px inside. Drawn as 1px rows over the cuts.
    fn plate(&mut self, r: [f32; 4], cut: f32, edge: [f32; 4], body: [f32; 4]) {
        self.chamfer(r, cut, edge);
        self.chamfer([r[0] + 1.0, r[1] + 1.0, r[2] - 1.0, r[3] - 1.0], (cut - 0.5).max(0.0), body);
    }

    fn chamfer(&mut self, r: [f32; 4], cut: f32, tint: [f32; 4]) {
        let k = cut.min((r[3] - r[1]) / 2.0).round();
        let rows = k as i32;
        for i in 0..rows {
            let y = r[1] + i as f32;
            self.rect([r[0] + k - i as f32, y, r[2], y + 1.0], tint);
            let y = r[3] - 1.0 - i as f32;
            self.rect([r[0], y, r[2] - k + i as f32, y + 1.0], tint);
        }
        self.rect([r[0], r[1] + k, r[2], r[3] - k], tint);
    }

    /// Corner brackets just outside `r`: top-right and bottom-left.
    fn brackets(&mut self, r: [f32; 4], tint: [f32; 4]) {
        let (o, arm, t) = (4.0, 12.0, 2.0);
        let (x0, y0, x1, y1) = (r[0] - o, r[1] - o, r[2] + o, r[3] + o);
        self.rect([x1 - arm, y0, x1, y0 + t], tint);
        self.rect([x1 - t, y0, x1, y0 + arm], tint);
        self.rect([x0, y1 - t, x0 + arm, y1], tint);
        self.rect([x0, y1 - arm, x0 + t, y1], tint);
    }

    #[allow(clippy::too_many_arguments)]
    fn text_in(&mut self, face: Face, text: &str, size: f32, x: f32, y: f32, align: Align, tint: [f32; 4]) {
        let s = self.s;
        let items = self.font.text_in(face, text, size * s, x * s, y * s, align, tint);
        self.items.extend(items);
    }

    fn width_in(&mut self, face: Face, text: &str, size: f32) -> f32 {
        self.font.width_in(face, text, size * self.s) / self.s
    }

    fn icon(&mut self, name: &str, size: f32, x: f32, y: f32, tint: [f32; 4]) {
        let c = crate::widgets::cy::glyph(name).to_string();
        self.text_in(Face::Icons, &c, size, x, y, Align::Left, tint);
    }

    /// `text` with a copy offset behind it in `ghost` (the chromatic look).
    #[allow(clippy::too_many_arguments)]
    fn chroma(&mut self, text: &str, size: f32, x: f32, y: f32, align: Align, tint: [f32; 4], ghost: [f32; 4]) {
        let d = (size / 16.0).max(1.5);
        self.text_in(Face::Display, text, size, x + d, y + d * 0.6, align, ghost);
        self.text_in(Face::Display, text, size, x, y, align, tint);
    }

    /// `text` centred at (`x`, `y`), swelling smoothly: drawn at `full`
    /// size and scaled, so growing doesn't fill the glyph atlas.
    fn swell(&mut self, text: &str, full: f32, f: &Figure, dx: f32, tint: [f32; 4]) {
        let (k, s) = (f.size / full, self.s);
        let (cx, cy) = ((f.x + dx) * s, f.y * s);
        let mut items = self.font.text_in(Face::Display, text, full * s, cx, cy, Align::Center, tint);
        for i in &mut items {
            if let DrawItem::Screen { rect, .. } = i {
                *rect = [cx + (rect[0] - cx) * k, cy + (rect[1] - cy) * k, cx + (rect[2] - cx) * k, cy + (rect[3] - cy) * k];
            }
        }
        self.items.extend(items);
    }

    /// Red closing in from the edges, in steps too fine to see.
    fn hurt(&mut self, hurt: f32, w: f32, h: f32) {
        if hurt <= 0.0 {
            return;
        }
        const STEPS: usize = 24;
        let step = 6.0 * h / 800.0;
        for i in 0..STEPS {
            let (d, a) = (i as f32 * step, 1.0 - i as f32 / STEPS as f32);
            let c = [1.0, 0.12, 0.24, hurt * 0.75 * a * a];
            self.rect([d, d, w - d, d + step], c);
            self.rect([d, h - d - step, w - d, h - d], c);
            self.rect([d, d + step, d + step, h - d - step], c);
            self.rect([w - d - step, d + step, w - d, h - d - step], c);
        }
    }

    /// A big number, `d`, its colours split.
    fn big(&mut self, d: &Figure, color: u32, u: f32, pal: Pal) {
        // Glyphs drawn big enough for its size after the pop.
        let full = 84.0 * u;
        let off = 2.5 * u;
        for (dx, dy) in [(-3.0, 0.0), (3.0, 0.0), (0.0, -3.0), (0.0, 3.0)] {
            self.swell(&d.text, full, &Figure { y: d.y + dy * u, ..d.clone() }, dx * u, [0.08, 0.0, 0.03, 0.8 * d.alpha]);
        }
        self.swell(&d.text, full, d, -off, rgb(pal.lead, d.alpha));
        self.swell(&d.text, full, d, off, rgb(pal.accent, d.alpha));
        self.swell(&d.text, full, d, 0.0, rgb(color, d.alpha));
    }

    /// Effect damage or LP gained: the number beside each plate it is for.
    fn life(&mut self, l: &Life, ms: f32, plates: [[f32; 4]; 2], w: f32, h: f32, pal: Pal) {
        let u = h / 800.0;
        let end = l.dur().as_secs_f32() * 1000.0;
        for c in l.changes() {
            let back = l.back() == Some(c);
            let t = ms - if back { l.returns() } else { l.hit() };
            let (r, d) = (plates[c.player], c.to - c.from);
            let weight = (d.abs() as f32 / 3000.0).min(1.0);
            if l.burn && c.player == HUMAN && d != 0 {
                self.hurt((0.3 + 0.4 * weight) * (t / 80.0).clamp(0.0, 1.0) * (1.0 - (t - 200.0) / 500.0).clamp(0.0, 1.0), w, h);
            }
            // (Over a sigil's shield, its numbers are too.)
            if t <= 0.0 || l.blocked.is_some() && !back {
                continue;
            }
            let pop = 1.0 + 0.5 * (1.0 - t / 130.0).max(0.0);
            let size = (38.0 + 22.0 * weight) * u * pop;
            let fig = Figure {
                x: (r[0] + r[2]) / 2.0,
                // Theirs under the plate, yours over it.
                y: if c.player == HUMAN { r[1] - 40.0 * u } else { r[3] + 40.0 * u },
                size,
                alpha: (t / 60.0).min(1.0) * ((end - ms) / 220.0).clamp(0.0, 1.0),
                text: format!("{}{}", if l.burn { "-" } else { "+" }, d.abs()),
            };
            self.big(&fig, if l.burn { HURT } else { LIME }, u, pal);
        }
    }

    /// A battle's numbers and flashes.
    fn clash(&mut self, f: &Figures, w: f32, h: f32, pal: Pal) {
        let u = h / 800.0;
        for pl in &f.plates {
            let (g, side) = (&pl.fig, if pl.mine { pal.lead } else { pal.accent });
            let edge = if pl.lost { RED } else { side };
            let k = g.size / 21.0;
            let half = (self.width_in(Face::Display, &g.text, 21.0) + 50.0 * u) / 2.0 * k;
            let r = [g.x - half, g.y - 16.0 * k, g.x + half, g.y + 16.0 * k];
            self.plate(r, 7.0 * k, rgb(edge, g.alpha), rgb(BG, 0.92 * g.alpha));
            let label = if pl.defense { "DEF" } else { "ATK" };
            self.swell(label, 9.0 * u, &Figure { x: r[0] + 21.0 * k, size: 9.0 * k, ..g.clone() }, 0.0, rgb(side, g.alpha));
            self.swell(&g.text, 21.0 * u, g, 13.0 * k, rgb(if pl.lost { RED } else { FG }, g.alpha));
        }
        if f.flash > 0.0 {
            self.rect([0.0, 0.0, w, h], [1.0, 1.0, 1.0, f.flash]);
        }
        self.hurt(f.hurt, w, h);
        if let Some(d) = &f.damage {
            self.big(d, if f.fresh { 0xffffff } else { HURT }, u, pal);
        }
        for n in &f.numbers {
            self.number(n, w, h);
        }
        if let Some(c) = &f.count {
            self.swell(&c.text, 22.0 * u, c, 0.0, rgb(FG, c.alpha));
        }
        if let Some((n, mine)) = &f.note {
            let edge = if *mine { 0x1fd6a0 } else { RED };
            let half = self.width_in(Face::Display, &n.text, n.size) / 2.0 + 10.0 * u;
            self.plate([n.x - half, n.y - 12.0 * u, n.x + half, n.y + 12.0 * u], 5.0 * u, rgb(edge, n.alpha), rgb(BG, 0.94 * n.alpha));
            self.text_in(Face::Display, &n.text, n.size, n.x, n.y, Align::Center, rgb(FG, n.alpha));
        }
        if let Some(word) = &f.word {
            self.stamp(word, w, h);
        }
        if let Some((a, step)) = f.tear {
            for i in 0..9 {
                let y = clash::strip(step, i, 1) * h;
                let c = if i % 2 == 1 { pal.lead } else { RED };
                self.rect([0.0, y, w, y + (2.0 + clash::strip(step, i, 2) * 16.0) * u], rgb(c, a * 0.3 * clash::strip(step, i, 0)));
            }
        }
    }

    /// A large ATK or DEF: its name to the left, an arrow to the right the
    /// way it went.
    fn number(&mut self, n: &clash::alter::Number, w: f32, h: f32) {
        let (f, full) = (&n.fig, 40.0 * h / 800.0);
        let col = match n.way {
            1 => LIME,
            -1 => RED,
            _ => FG,
        };
        let size = f.size;
        let half = self.width_in(Face::Display, "0000", full) / 2.0 * size / full;
        let small = size * 0.38;
        let name_w = self.width_in(Face::Display, n.name, full) * small / full;
        let name = Figure { x: f.x - half - size * 0.14 - name_w / 2.0, size: small, text: n.name.into(), ..f.clone() };
        // A dark edge all round, for it to read over any card.
        for (g, o) in [(&name, size * 0.06), (f, size * 0.08)] {
            for i in 0..8 {
                let (s, c) = (i as f32 * std::f32::consts::FRAC_PI_4).sin_cos();
                self.swell(&g.text, full, &Figure { y: g.y + s * o, ..g.clone() }, c * o, [0.0, 0.03, 0.05, 0.94 * f.alpha]);
            }
        }
        self.swell(&name.text, full, &name, 0.0, rgb(FG, f.alpha));
        self.swell(&f.text, full, f, 0.0, rgb(col, f.alpha));
        if n.way != 0 {
            let x = f.x + half + size * 0.36;
            let tri = |g: f32| {
                let (b, t) = ((size * 0.22 + g * 1.6), (size * 0.24 + g) * n.way as f32);
                [(x - b, f.y + t), (x + b, f.y + t), (x, f.y - t - g * 0.6 * n.way as f32)]
            };
            self.poly(&tri(size * 0.08), [0.0, 0.03, 0.05, 0.94 * f.alpha], w, h);
            self.poly(&tri(0.0), rgb(col, f.alpha), w, h);
        }
    }

    /// A polygon in a `w` x `h` frame.
    fn poly(&mut self, pts: &[(f32, f32)], tint: [f32; 4], w: f32, h: f32) {
        self.items.push(DrawItem::Poly {
            verts: pts.iter().map(|&(x, y)| ([x / w * 2.0 - 1.0, 1.0 - y / h * 2.0, 0.0, 1.0], [0.5; 2])).collect(),
            tex: None,
            tint,
            blend: Blend::Normal,
        });
    }

    /// NEGATED, stamped across a card at a slant.
    fn stamp(&mut self, f: &clash::cast::Word, w: f32, h: f32) {
        let (sin, cos) = (-0.2f32).sin_cos();
        let at = |x: f32, y: f32| (f.x + x * cos - y * sin, f.y + x * sin + y * cos);
        let half = f.size * 0.78;
        let tall = half * 0.27;
        let a = f.alpha;
        let bx = |g: f32| [at(-half + g, -tall + g), at(half - g, -tall + g), at(half - g, tall - g), at(-half + g, tall - g)];
        let line = half * 0.035;
        for (g, c) in [(0.0, rgb(RED, a)), (line, rgb(0x1e0008, a)), (line * 2.2, rgb(RED, a)), (line * 2.8, rgb(0x2a0009, a))] {
            self.poly(&bx(g), c, w, h);
        }
        // Drawn at one size and scaled, as it slams down through many.
        let full = h / 800.0 * 40.0;
        let k = half * 1.68 / self.width_in(Face::Display, "NEGATED", full).max(1.0);
        let s = self.s;
        for i in self.font.text_in(Face::Display, "NEGATED", full * s, 0.0, 0.0, Align::Center, rgb(0xff8c9f, a)) {
            let DrawItem::Screen { rect: [x0, y0, x1, y1], uv: [u0, v0, u1, v1], tint, .. } = i else { continue };
            let v = |x: f32, y: f32, u: f32, tv: f32| {
                let (x, y) = at(x / s * k, y / s * k);
                ([x / w * 2.0 - 1.0, 1.0 - y / h * 2.0, 0.0, 1.0], [u, tv])
            };
            self.items.push(DrawItem::Poly { verts: vec![v(x0, y0, u0, v0), v(x1, y0, u1, v0), v(x1, y1, u1, v1), v(x0, y1, u0, v1)], tex: None, tint, blend: Blend::Normal });
        }
    }

    /// A chain link's number, in a hexagon.
    fn link_badge(&mut self, b: &clash::cast::Badge, w: f32, h: f32) {
        let hex = |r: f32| -> Vec<(f32, f32)> { (0..6).map(|i| (i as f32 / 3.0 * std::f32::consts::PI + std::f32::consts::FRAC_PI_6).sin_cos()).map(|(s, c)| (b.x + c * r, b.y + s * r)).collect() };
        self.poly(&hex(b.r + 2.0), rgb(BG, b.alpha), w, h);
        self.poly(&hex(b.r), rgb(0xffc34d, b.alpha), w, h);
        self.poly(&hex(b.r * 0.84), rgb(0x171004, b.alpha), w, h);
        let full = 17.0 * h / 800.0;
        self.swell(&b.n.to_string(), full, &Figure { x: b.x, y: b.y, size: b.r * 1.15, alpha: b.alpha, text: String::new() }, 0.0, rgb(0xfff0cc, b.alpha));
    }

    fn shadow_text(&mut self, text: &str, size: f32, x: f32, y: f32, align: Align, tint: [f32; 4]) {
        let s = self.s;
        let items = self.font.shadow_text(text, size * s, x * s, y * s, align, tint);
        self.items.extend(items);
    }

    fn image(&mut self, r: [f32; 4], uv: [f32; 4], tex: TexId, alpha: f32) {
        self.tinted(r, uv, tex, [1.0, 1.0, 1.0, alpha]);
    }

    fn tinted(&mut self, r: [f32; 4], uv: [f32; 4], tex: TexId, tint: [f32; 4]) {
        let s = self.s;
        self.items.push(DrawItem::Screen {
            rect: r.map(|v| v * s),
            uv,
            tex: Some(tex),
            tint,
        });
    }

    /// A 1px outline just inside `r`.
    fn outline(&mut self, r: [f32; 4], tint: [f32; 4]) {
        let [x0, y0, x1, y1] = r;
        self.rect([x0, y0, x1, y0 + 1.0], tint);
        self.rect([x0, y1 - 1.0, x1, y1], tint);
        self.rect([x0, y0 + 1.0, x0 + 1.0, y1 - 1.0], tint);
        self.rect([x1 - 1.0, y0 + 1.0, x1, y1 - 1.0], tint);
    }

    /// `text` cut to fit `max_w`, with an ellipsis if it was cut.
    fn fit(&mut self, face: Face, text: &str, size: f32, max_w: f32) -> String {
        if self.width_in(face, text, size) <= max_w {
            return text.to_string();
        }
        let mut s: String = text.to_string();
        while !s.is_empty() && self.width_in(face, &format!("{s}\u{2026}"), size) > max_w {
            s.pop();
        }
        format!("{}\u{2026}", s.trim_end())
    }

    /// `text` in lines no wider than `max_w`, broken at spaces.
    fn wrap(&mut self, face: Face, text: &str, size: f32, max_w: f32) -> Vec<String> {
        let mut lines: Vec<String> = Vec::new();
        let mut line = String::new();
        for word in text.split_whitespace() {
            let next = if line.is_empty() { word.to_string() } else { format!("{line} {word}") };
            if !line.is_empty() && self.width_in(face, &next, size) > max_w {
                lines.push(std::mem::take(&mut line));
                line = word.to_string();
            } else {
                line = next;
            }
        }
        if !line.is_empty() {
            lines.push(line);
        }
        lines
    }

    /// A sigil's or curse's face filling `r` (card-shaped), at `alpha`:
    /// name bar, art window (`art`: the sigil's icon; a curse draws a
    /// skull), "RELIC" / "SIGIL" / "CURSE" and whose, the effect text.
    fn face(&mut self, r: [f32; 4], f: &ShowFace, art: Option<TexId>, disc: TexId, alpha: f32) {
        let a = |c: [f32; 4]| [c[0], c[1], c[2], c[3] * alpha];
        let k = (r[2] - r[0]) / SHOW_W;
        let (edge, body, deep, ink, soft) = if f.curse {
            (0xff3b5c, 0x22040c, 0x12020a, 0xffe6ea, 0xff5c78)
        } else {
            (0x19f0ff, 0x08202e, 0x04121c, 0xe6fbff, 0x19f0ff)
        };
        let [x0, y0, x1, y1] = r;
        // Glow, frame, body.
        let g = 22.0 * k;
        self.tinted([x0 - g, y0 - g, x1 + g, y1 + g], [0.0, 0.0, 1.0, 1.0], disc, a(rgb(edge, 0.22)));
        self.rect(r, a(rgb(edge, 1.0)));
        self.rect([x0 + 2.0 * k, y0 + 2.0 * k, x1 - 2.0 * k, y1 - 2.0 * k], a(rgb(body, 1.0)));
        let pad = 9.0 * k;
        let (l, rr) = (x0 + pad, x1 - pad);
        // Name bar.
        let name_b = y0 + pad + 22.0 * k;
        self.rect([l, y0 + pad, rr, name_b], a(rgb(edge, 0.16)));
        self.rect([l, name_b - 1.0, rr, name_b], a(rgb(edge, 0.6)));
        let name = self.fit(Face::Display, &f.name.to_uppercase(), 11.0 * k, rr - l - 12.0 * k);
        self.text_in(Face::Display, &name, 11.0 * k, l + 6.0 * k, (y0 + pad + name_b) / 2.0, Align::Left, a(rgb(ink, 1.0)));
        // Art window.
        let at = name_b + 6.0 * k;
        let ab = at + 108.0 * k;
        let art_r = [l, at, rr, ab];
        self.rect(art_r, a(rgb(deep, 1.0)));
        let (mx, my) = ((l + rr) / 2.0, (at + ab) / 2.0);
        if f.curse {
            let gl = 0.95 * (ab - at);
            self.tinted([mx - gl / 2.0, my - gl / 2.0, mx + gl / 2.0, my + gl / 2.0], [0.0, 0.0, 1.0, 1.0], disc, a(rgb(0xff2850, 0.55)));
            let c = crate::widgets::cy::glyph("skull").to_string();
            self.text_in(Face::Icons, &c, 76.0 * k, mx, my, Align::Center, a(rgb(0xffd0d8, 1.0)));
        } else if let Some(tex) = art {
            let gl = 0.95 * (ab - at);
            self.tinted([mx - gl / 2.0, my - gl / 2.0, mx + gl / 2.0, my + gl / 2.0], [0.0, 0.0, 1.0, 1.0], disc, a(rgb(edge, 0.25)));
            let side = 0.86 * (ab - at);
            self.centred(mx, my, side, side, tex, alpha);
        }
        self.outline(art_r, a(rgb(edge, 0.6)));
        // What it is, and whose.
        let ty = ab + 12.0 * k;
        let (icon, kind) = if f.curse { ("skull", "CURSE") } else { ("auto_awesome", f.word) };
        self.icon(icon, 13.0 * k, l, ty, a(rgb(soft, 1.0)));
        self.text_in(Face::Display, kind, 9.0 * k, l + 16.0 * k, ty, Align::Left, a(rgb(soft, 1.0)));
        if f.curse || f.theirs {
            let size = 9.0 * k;
            let who = self.fit(Face::Mono, &f.owner, size, rr - l - 70.0 * k);
            if f.theirs {
                let w = self.width_in(Face::Mono, &who, size) + 10.0 * k;
                self.rect([rr - w, ty - 7.0 * k, rr, ty + 7.0 * k], a(rgb(0xa3123a, 1.0)));
                self.text_in(Face::Mono, &who, size, rr - 5.0 * k, ty, Align::Right, a(rgb(0xffffff, 1.0)));
            } else {
                self.text_in(Face::Mono, &who, size, rr, ty, Align::Right, a(rgb(ink, 0.85)));
            }
        }
        // The effect, as many lines as fit.
        let tb = [l, ty + 11.0 * k, rr, y1 - pad];
        self.rect(tb, a(rgb(deep, 0.85)));
        self.outline(tb, a(rgb(edge, 0.35)));
        let (size, step) = (8.5 * k, 11.0 * k);
        let fits = (((tb[3] - tb[1]) - 8.0 * k) / step).floor().max(0.0) as usize;
        let mut lines = self.wrap(Face::Mono, &f.text, size, tb[2] - tb[0] - 10.0 * k);
        if lines.len() > fits {
            lines.truncate(fits);
            if let Some(last) = lines.last_mut() {
                let cut = format!("{last} \u{2026}");
                *last = self.fit(Face::Mono, &cut, size, tb[2] - tb[0] - 10.0 * k);
            }
        }
        for (i, line) in lines.iter().enumerate() {
            let y = tb[1] + 4.0 * k + step * (i as f32 + 0.5);
            self.text_in(Face::Mono, line, size, l + 5.0 * k, y, Align::Left, a(rgb(ink, 0.95)));
        }
    }

    /// `tex` centred on `(x, y)`, `w` by `h`.
    fn centred(&mut self, x: f32, y: f32, w: f32, h: f32, tex: TexId, alpha: f32) {
        self.image([x - w / 2.0, y - h / 2.0, x + w / 2.0, y + h / 2.0], [0.0, 0.0, 1.0, 1.0], tex, alpha);
    }

    /// A soft dark ellipse on the ground under a tossed object, smaller and
    /// fainter the higher it is (`lift` 0..1).
    fn ground_shadow(&mut self, disc: TexId, x: f32, y: f32, size: f32, lift: f32, alpha: f32) {
        let k = 1.0 - 0.5 * lift.clamp(0.0, 1.0);
        let (w, h) = (size * 0.9 * k, size * 0.22 * k);
        let r = [x - w / 2.0, y - h / 2.0, x + w / 2.0, y + h / 2.0];
        self.tinted(r, [0.0, 0.0, 1.0, 1.0], disc, [0.0, 0.0, 0.0, 0.45 * k * alpha]);
    }

    fn coins(&mut self, results: &[bool], t: f32, cx: f32, cy: f32, k: f32, tex: &FxTex) {
        let n = results.len().max(1);
        let total = crate::fx::coin_duration(n).as_secs_f32();
        let (coin_s, stagger) = (crate::fx::COIN.as_secs_f32(), crate::fx::COIN_STAGGER.as_secs_f32());
        let size = COIN_SIZE * k;
        let fade = fade_out(t);
        let ground = cy + size * 0.55;
        for (i, &heads) in results.iter().enumerate() {
            let u = ((t * total - i as f32 * stagger) / coin_s).clamp(0.0, 1.0);
            let x = cx + (i as f32 - (n as f32 - 1.0) / 2.0) * size * 1.35;
            let flip = coin_flip(u);
            let alpha = fade * (u / 0.05).min(1.0);
            let y = ground - size / 2.0 - flip.lift * COIN_RISE * k;
            self.ground_shadow(tex.disc, x, ground, size, flip.lift, alpha);
            let face = if flip.front { heads } else { !heads };
            self.centred(x, y, size * flip.width, size * flip.height, tex.coin[face as usize], alpha);
            if flip.label > 0.0 {
                let (label, color) = if heads { ("HEADS", GOLD) } else { ("TAILS", SILVER) };
                let c = [color[0], color[1], color[2], flip.label * fade];
                self.shadow_text(label, 26.0 * k, x, ground + 26.0 * k, Align::Center, c);
            }
        }
    }

    fn die(&mut self, mine: bool, result: u8, t: f32, cx: f32, cy: f32, k: f32, tex: &FxTex, pal: Pal) {
        let size = DIE_SIZE * k;
        let fade = fade_out(t);
        let ground = cy + size * 0.55;
        let roll = die_roll(t, result);
        let alpha = fade * (t / 0.04).min(1.0);
        let x = cx + roll.dx * 90.0 * k;
        let y = ground - size / 2.0 - roll.lift * DIE_DROP * k;
        self.ground_shadow(tex.disc, x, ground, size, roll.lift, alpha);
        let face = tex.die[(roll.face.clamp(1, 6) - 1) as usize];
        self.centred(x, y, size * roll.width, size * roll.height, face, alpha);
        // Who rolled what, beside the landed die (clear of the monster
        // rows), on a dark plate edged in their colour so it reads over the
        // field; it slides out from the die.
        if roll.label > 0.0 {
            let a = roll.label * fade;
            let text = format!("{} rolled {result}", if mine { "You" } else { "Opponent" });
            let size = 26.0 * k;
            let ly = ground - DIE_SIZE * k / 2.0;
            let tw = self.width_in(Face::Display, &text, size);
            let lx = cx + (DIE_SIZE * 0.5 + 18.0 - 12.0 * (1.0 - roll.label)) * k;
            let pad = 14.0 * k;
            let r = [lx, ly - size * 0.7, lx + tw + 2.0 * pad, ly + size * 0.7];
            let edge = if mine { crate::theme::CYAN } else { pal.accent };
            self.plate(r, 6.0, rgb(edge, a), rgb(BG, 0.9 * a));
            self.shadow_text(&text, size, lx + pad + tw / 2.0, ly, Align::Center, [GOLD[0], GOLD[1], GOLD[2], a]);
        }
    }

    /// A slanted plate (a parallelogram leaning right by `lean`): the
    /// mockup's phase plates. Drawn as 1px rows.
    fn slant(&mut self, r: [f32; 4], lean: f32, tint: [f32; 4]) {
        let h = (r[3] - r[1]).round() as i32;
        for i in 0..h {
            let k = lean * (1.0 - (i as f32 + 0.5) / h as f32);
            let y = r[1] + i as f32;
            self.rect([r[0] + k, y, r[2] - lean + k, y + 1.0], tint);
        }
    }

    /// A player's name plate at `r`: the name, the segmented LP bar, and
    /// the LP under it. `right`: the opponent's, its text right-aligned
    /// and its bar of colour on the right edge.
    fn name_plate(&mut self, p: &PlayerHud, r: [f32; 4], color: u32, right: bool, pal: Pal) {
        let [x0, y, x1, _] = r;
        self.rect(r, rgb(pal.body, 0.86));
        let edge = if p.active { 1.0 } else { 0.55 };
        if right {
            self.rect([x1 - 3.0, r[1], x1, r[3]], rgb(color, edge));
        } else {
            self.rect([x0, r[1], x0 + 3.0, r[3]], rgb(color, edge));
        }
        let (lx, rx) = (x0 + 14.0, x1 - 14.0);
        let (ax, align) = if right { (rx, Align::Right) } else { (lx, Align::Left) };
        let name = p.name.to_uppercase();
        // A long one ("Blue-Eyes White Dragon") is drawn smaller.
        let room = r[2] - r[0] - 2.0 * (ax - if right { r[2] } else { r[0] }).abs();
        let size = (15.0 * room / self.width_in(Face::Display, &name, 15.0).max(1.0)).clamp(9.0, 15.0);
        self.text_in(Face::Display, &name, size, ax, y + 15.0, align, rgb(FG, 1.0));
        // Segments: lit up to the LP left of the start (the opponent's
        // empty from the left, so it drains towards its portrait).
        let frac = (p.lp as f32 / p.start_lp.max(1) as f32).clamp(0.0, 1.0);
        let lit = (frac * SEGMENTS as f32).ceil() as usize;
        let lit_by = |c: [f32; 4]| match p.glow {
            Some((g, k)) => {
                let g = rgb(g, c[3]);
                std::array::from_fn(|i| c[i] + (g[i] - c[i]) * k)
            }
            None => c,
        };
        let (by, bw) = (y + 30.0, rx - lx);
        let seg = bw / SEGMENTS as f32;
        for i in 0..SEGMENTS {
            let on = if right { i >= SEGMENTS - lit } else { i < lit };
            let sx = lx + i as f32 * seg;
            let tint = if on { lit_by(rgb(color, 0.95)) } else { rgb(color, 0.14) };
            self.rect([sx, by, sx + seg - 2.0, by + 7.0], tint);
        }
        let lp = grouped(p.lp);
        let ly = y + 58.0;
        let lw = self.width_in(Face::Display, &lp, 30.0);
        if right {
            self.text_in(Face::Display, &lp, 30.0, rx, ly, Align::Right, lit_by(rgb(FG, 1.0)));
            self.text_in(Face::Mono, "LP", 13.0, rx - lw - 8.0, ly + 5.0, Align::Right, pal.muted);
        } else {
            let lpw = self.width_in(Face::Mono, "LP", 13.0);
            self.text_in(Face::Mono, "LP", 13.0, lx, ly + 5.0, Align::Left, pal.muted);
            self.text_in(Face::Display, &lp, 30.0, lx + lpw + 8.0, ly, Align::Left, lit_by(rgb(FG, 1.0)));
        }
    }

    /// A Duel Spirit's Spell Counters, on a tab over its player's plate `r`:
    /// a gem for each it can hold, the ones it has lit, and "4/6".
    /// Returns where it ends.
    fn spirit_counters(&mut self, (n, max): (u32, u32), r: [f32; 4], pal: Pal) -> f32 {
        const H: f32 = 22.0;
        const STEP: f32 = 15.0;
        // More than the most are kept when that falls.
        let gems = max.max(n);
        let text = format!("{n}/{max}");
        let wd = 14.0 + gems as f32 * STEP + 6.0 + self.width_in(Face::Mono, &text, 14.0) + 10.0;
        let (x, y) = (r[0], r[1] - H - 3.0);
        self.rect([x, y, x + wd, y + H], rgb(pal.body, 0.86));
        self.rect([x, y, x + 3.0, y + H], rgb(SPIRIT, 1.0));
        for i in 0..gems {
            let gx = x + 14.0 + i as f32 * STEP + 5.0;
            self.gem(gx, y + H / 2.0, 12.0, rgb(SPIRIT, 0.9));
            if i >= n {
                self.gem(gx, y + H / 2.0, 8.0, rgb(pal.body, 1.0));
            }
        }
        self.text_in(Face::Mono, &text, 14.0, x + 14.0 + gems as f32 * STEP + 6.0, y + H / 2.0, Align::Left, rgb(FG, 1.0));
        x + wd
    }

    /// The coins `n` its player has, from `x` on over their plate `r`, and
    /// "+10 if you win".
    fn purse(&mut self, (n, more): (u32, u32), x: f32, r: [f32; 4], pal: Pal) {
        const H: f32 = 22.0;
        let gold = rgb(crate::theme::GOLD, 1.0);
        let text = format!("{n} coins");
        let bonus = if more > 0 { format!("+{more} if you win") } else { String::new() };
        let (tw, bw) = (self.width_in(Face::Mono, &text, 14.0), self.width_in(Face::Mono, &bonus, 14.0));
        let wd = 26.0 + tw + if more > 0 { bw + 10.0 } else { 0.0 } + 10.0;
        let y = r[1] - H - 3.0;
        self.rect([x, y, x + wd, y + H], rgb(pal.body, 0.86));
        self.rect([x, y, x + 3.0, y + H], gold);
        self.gem(x + 15.0, y + H / 2.0, 12.0, gold);
        self.text_in(Face::Mono, &text, 14.0, x + 26.0, y + H / 2.0, Align::Left, rgb(FG, 1.0));
        self.text_in(Face::Mono, &bonus, 14.0, x + 26.0 + tw + 10.0, y + H / 2.0, Align::Left, gold);
    }

    /// A badge's number at `x` (left edge), centred on `cy`: rolling up
    /// from the old one while its tick plays. Returns its width.
    fn badge_num(&mut self, sh: &Shown, size: f32, x: f32, cy: f32, tint: [f32; 4]) -> f32 {
        let now = sh.n.to_string();
        let wd = self.width_in(Face::Display, &now, size);
        match sh.from.filter(|_| sh.roll < 1.0) {
            Some(from) => {
                // The old number leaves upwards, the new one comes up from
                // below, over the first 20% (the mockup's roll).
                let k = (sh.roll / 0.2).clamp(0.0, 1.0);
                let old = from.to_string();
                let d = size * 0.8;
                self.text_in(Face::Display, &old, size, x, cy - d * k, Align::Left, [tint[0], tint[1], tint[2], tint[3] * (1.0 - k)]);
                self.text_in(Face::Display, &now, size, x, cy + d * (1.0 - k), Align::Left, [tint[0], tint[1], tint[2], tint[3] * k]);
                wd.max(self.width_in(Face::Display, &old, size))
            }
            None => {
                self.text_in(Face::Display, &now, size, x, cy, Align::Left, tint);
                wd
            }
        }
    }

    /// A small diamond (a Spell Counter's gem) centred on `(x, y)`.
    fn gem(&mut self, x: f32, y: f32, size: f32, tint: [f32; 4]) {
        let n = size.round().max(3.0) as i32;
        for i in 0..n {
            let half = (n as f32 / 2.0 - (i as f32 + 0.5 - n as f32 / 2.0).abs()).max(0.5);
            let yy = y - n as f32 / 2.0 + i as f32;
            self.rect([x - half, yy, x + half, yy + 1.0], tint);
        }
    }

    /// A field card's badges over its screen box `bx`.
    fn badges(&mut self, b: &CardBadges, bx: [f32; 4], mine: bool, pal: Pal) {
        let cw = (bx[2] - bx[0]).min(bx[3] - bx[1]);
        let k = (cw / 64.0).clamp(0.6, 1.4);
        let size = (13.0 * k).round();
        let h = (size + 6.0).round();
        let side = if mine { None } else { Some(pal.accent) };
        // Timer: a gold plate centred under the card, hourglass, turns
        // left, a pip a turn (3 at most; more shows the number alone).
        if let Some(t) = &b.timer {
            let last = t.n <= 1;
            let c = if last { RED } else { crate::theme::GOLD };
            let pips = t.max.filter(|&m| m <= 3).unwrap_or(0);
            let (pw, pg) = ((5.0 * k).round(), (2.0 * k).round().max(1.0));
            let nw = self.width_in(Face::Display, &t.n.to_string(), size);
            let w = 4.0 + size + 2.0 + nw + if pips > 0 { 4.0 + pips as f32 * (pw + pg) } else { 0.0 } + 6.0;
            let cx = (bx[0] + bx[2]) / 2.0;
            let r = [cx - w / 2.0, bx[3] - h / 2.0, cx + w / 2.0, bx[3] + h / 2.0];
            let edge = if last { RED } else { side.unwrap_or(crate::theme::GOLD) };
            self.plate(r, 5.0, rgb(edge, 0.85), rgb(BG, 0.94));
            let cy = (r[1] + r[3]) / 2.0;
            self.icon("hourglass_top", size, r[0] + 4.0, cy, rgb(c, 1.0));
            let mut x = r[0] + 4.0 + size + 2.0;
            x += self.badge_num(t, size, x, cy, rgb(c, 1.0)) + 4.0;
            for i in 0..pips {
                let lit = i < t.n;
                let pr = [x, cy - size * 0.35, x + pw, cy + size * 0.35];
                self.slant(pr, 2.0, if lit { rgb(c, 1.0) } else { rgb(FG, 0.16) });
                x += pw + pg;
            }
        }
        // A doomed monster: a skull and its turns left, top right; red at 1.
        if let Some(d) = &b.doom {
            let last = d.n <= 1;
            let nw = self.width_in(Face::Display, &d.n.to_string(), size);
            let w = 4.0 + size + 2.0 + nw + 5.0;
            let r = [bx[2] - w + 3.0, bx[1] - 3.0, bx[2] + 3.0, bx[1] - 3.0 + h];
            let body = if last { rgb(0x5a0718, 0.96) } else { rgb(BG, 0.94) };
            self.plate(r, 4.0, rgb(RED, if last { 1.0 } else { 0.7 }), body);
            let cy = (r[1] + r[3]) / 2.0;
            let fg = if last { rgb(FG, 1.0) } else { rgb(0xffd0d8, 1.0) };
            self.icon("skull", size, r[0] + 4.0, cy, fg);
            self.badge_num(d, size, r[0] + 4.0 + size + 2.0, cy, fg);
        }
        // Counters, top left: a gem (Spell Counters; lime at their limit)
        // or a dot (others), the count, "/max" dimmed.
        if let Some(n) = &b.counter {
            let full = b.spell && n.max.is_some_and(|m| n.n >= m);
            let c = if !b.spell || full { LIME } else { crate::theme::CYAN };
            let max = n.max.filter(|_| b.spell).map(|m| format!("/{m}"));
            let small = (size * 0.75).round();
            let nw = self.width_in(Face::Display, &n.n.to_string(), size);
            let mw = max.as_ref().map_or(0.0, |m| self.width_in(Face::Display, m, small) + 1.0);
            let g = (size * 0.7).round();
            let w = 5.0 + g + 4.0 + nw + mw + 5.0;
            let r = [bx[0] - 3.0, bx[1] - 3.0, bx[0] - 3.0 + w, bx[1] - 3.0 + h];
            let edge = if mine || full || !b.spell { c } else { pal.accent };
            self.plate(r, 4.0, rgb(edge, 0.8), rgb(BG, 0.94));
            let cy = (r[1] + r[3]) / 2.0;
            let gx = r[0] + 5.0 + g / 2.0;
            if b.spell {
                self.gem(gx, cy, g, rgb(c, 1.0));
            } else {
                let d = g * 0.7;
                self.rect([gx - d / 2.0, cy - d / 2.0, gx + d / 2.0, cy + d / 2.0], rgb(c, 1.0));
            }
            let x = r[0] + 5.0 + g + 4.0;
            let nw = self.badge_num(n, size, x, cy, rgb(c, 1.0));
            if let Some(m) = max {
                self.text_in(Face::Display, &m, small, x + nw + 1.0, cy + 1.0, Align::Left, rgb(c, 0.55));
            }
        }
    }

    /// The chip rising over a card whose number changed: "−1" (a timer,
    /// gold; magenta-edged on the opponent's) or "+1" (counters, cyan), on
    /// a dark plate so it reads over any art, what changed under it.
    fn chip(&mut self, (delta, kind, t): (i32, ChipKind, f32), bx: [f32; 4], mine: bool, pal: Pal) {
        // In at 7-14% (overshooting), up slowly, out at 70-84%.
        let a = if t < 0.07 { 0.0 } else if t < 0.14 { (t - 0.07) / 0.07 } else if t < 0.7 { 1.0 } else { (1.0 - (t - 0.7) / 0.14).max(0.0) };
        if a <= 0.0 {
            return;
        }
        let grow = if t < 0.14 { 0.5 + 0.75 * ((t - 0.07) / 0.07).max(0.0) } else if t < 0.22 { 1.25 - 0.25 * (t - 0.14) / 0.08 } else { 1.0 };
        let rise = if t < 0.14 { -10.0 + 16.0 * ((t - 0.07) / 0.07).max(0.0) } else { 6.0 + 30.0 * ((t - 0.14) / 0.7).min(1.0) };
        let k = ((bx[2] - bx[0]).min(bx[3] - bx[1]) / 64.0).clamp(0.7, 1.4);
        let size = (26.0 * k * grow).round();
        let c = match kind {
            ChipKind::Turn => crate::theme::GOLD,
            ChipKind::SpellCounter | ChipKind::Counter if delta < 0 => crate::theme::GOLD,
            ChipKind::SpellCounter | ChipKind::Counter => crate::theme::CYAN,
        };
        let text = if delta < 0 { format!("\u{2212}{}", -delta) } else { format!("+{delta}") };
        let label = match kind {
            ChipKind::Turn => "TURN",
            ChipKind::SpellCounter => "SPELL COUNTER",
            ChipKind::Counter => "COUNTER",
        };
        let cx = (bx[0] + bx[2]) / 2.0;
        let cy = (bx[1] + bx[3]) / 2.0 - rise;
        let tw = self.width_in(Face::Display, &text, size);
        let r = [cx - tw / 2.0 - 10.0, cy - size * 0.65, cx + tw / 2.0 + 10.0, cy + size * 0.65];
        let edge = if mine || kind != ChipKind::Turn { c } else { pal.accent };
        self.plate(r, 6.0, rgb(edge, a), rgb(BG, 0.92 * a));
        self.text_in(Face::Display, &text, size, cx + 2.0, cy + 1.5, Align::Center, rgb(pal.accent, 0.8 * a));
        self.text_in(Face::Display, &text, size, cx, cy, Align::Center, rgb(c, a));
        let ls = (9.0 * k).round();
        let lw = self.width_in(Face::Display, label, ls);
        let ly = r[3] + 3.0 + ls * 0.7;
        let lr = [cx - lw / 2.0 - 6.0, ly - ls * 0.7, cx + lw / 2.0 + 6.0, ly + ls * 0.7];
        self.rect(lr, rgb(c, 0.6 * a));
        self.rect([lr[0] + 1.0, lr[1] + 1.0, lr[2] - 1.0, lr[3] - 1.0], rgb(BG, 0.92 * a));
        self.text_in(Face::Display, label, ls, cx, ly, Align::Center, rgb(c, a));
    }

    /// A monster's ATK/DEF plate: `x0..x1` wide, centred on `cy`; mono
    /// figures sized so five digits a stat fit.
    fn stat_plate(&mut self, sp: &StatPlate, x0: f32, x1: f32, cy: f32, edge: u32) {
        let w = x1 - x0;
        let size = (12.0 * (w - 4.0) / self.width_in(Face::Mono, STAT_FIT, 12.0).max(1.0)).clamp(6.0, 12.0);
        let hh = (size * 0.75 + 2.0).round();
        let r = [x0, cy - hh, x1, cy + hh];
        self.rect(r, rgb(edge, 0.55));
        self.rect([x0 + 1.0, r[1] + 1.0, x1 - 1.0, r[3] - 1.0], rgb(BG, 0.92));
        let figure = |now: i32, base: i32, lit: bool| {
            let c = match now.cmp(&base) {
                std::cmp::Ordering::Greater => LIME,
                std::cmp::Ordering::Less => RED,
                std::cmp::Ordering::Equal => FG,
            };
            rgb(c, if lit { 1.0 } else { 0.6 })
        };
        let num = |v: i32| if v < 0 { "?".to_string() } else { v.to_string() };
        let (a, d) = (num(sp.atk), num(sp.def));
        let (aw, sw, dw) = (self.width_in(Face::Mono, &a, size), self.width_in(Face::Mono, "/", size), self.width_in(Face::Mono, &d, size));
        let mut x = (x0 + x1) / 2.0 - (aw + sw + dw) / 2.0;
        self.text_in(Face::Mono, &a, size, x, cy, Align::Left, figure(sp.atk, sp.base_atk, !sp.defense));
        x += aw;
        self.text_in(Face::Mono, "/", size, x, cy, Align::Left, rgb(FG, 0.45));
        x += sw;
        self.text_in(Face::Mono, &d, size, x, cy, Align::Left, figure(sp.def, sp.base_def, sp.defense));
    }
}

/// HUD draw items for a frame of logical size `w` x `h` at `scale`.
/// `showcase` is the full-size art of the card being shown, if any (for a
/// sigil's face, its icon).
pub fn build(
    hud: &Hud,
    w: f32,
    h: f32,
    scale: f32,
    font: &mut Font,
    showcase: Option<TexId>,
    tex: &FxTex,
) -> Vec<DrawItem> {
    let disc = tex.disc;
    let pal = pal(hud.shadow);
    let mut p = Painter {
        font,
        s: scale,
        items: Vec::new(),
    };

    // ATK/DEF plates on the field: the card's width, over the bottom of
    // its zone.
    for sp in &hud.labels {
        let Some((x0, x1, y)) = Renderer::plate_anchor(w, h, sp.r) else { continue };
        let edge = if sp.r.player == HUMAN { pal.lead } else { pal.accent };
        p.stat_plate(sp, x0, x1, y - 7.0, edge);
    }
    // Timers and counters on field cards, then the chips rising over the
    // ones changing.
    for b in &hud.badges {
        if let Some(bx) = Renderer::card_box(w, h, b.r, b.defense) {
            p.badges(b, bx, b.r.player == HUMAN, pal);
        }
    }
    for b in &hud.badges {
        if let (Some(bx), Some(chip)) = (Renderer::card_box(w, h, b.r, b.defense), b.chip) {
            p.chip(chip, bx, b.r.player == HUMAN, pal);
        }
    }

    for b in clash::cast::badges(&hud.chain, w, h) {
        p.link_badge(&b, w, h);
    }

    // A Shadow Duel: a marquee across the top, scrolling left at the
    // menus' marquee's speed.
    if hud.shadow {
        p.rect([0.0, 0.0, w, MARQUEE_H], rgb(0x3a0410, 0.92));
        p.rect([0.0, MARQUEE_H - 1.0, w, MARQUEE_H], rgb(pal.lead, 0.9));
        let unit = "SHADOW DUEL  //  BOSS PROTOCOL  //  ";
        let uw = p.width_in(Face::Mono, unit, 11.0).max(1.0);
        let mut x = -((hud.clock * crate::widgets::backdrop::MARQUEE_SPEED) % uw);
        while x < w {
            p.text_in(Face::Mono, unit, 11.0, x, MARQUEE_H / 2.0, Align::Left, rgb(pal.accent, 0.9));
            x += uw;
        }
    }

    // Name plates: the opponent's top right, ours bottom left.
    let opp = &hud.players[1 - HUMAN];
    p.name_plate(opp, opponent_plate(w, opp.avatar), pal.accent, true, pal);
    p.name_plate(&hud.players[HUMAN], human_plate(h, hud.players[HUMAN].avatar), pal.lead, false, pal);
    let plate = human_plate(h, hud.players[HUMAN].avatar);
    let after = hud.players[HUMAN].counters.map_or(plate[0], |c| p.spirit_counters(c, plate, pal) + 4.0);
    if let Some(c) = hud.players[HUMAN].coins {
        p.purse(c, after, plate, pal);
    }

    // The duel track: TURN n, the phase plates, End Turn; the result in
    // its place once the duel is over.
    let tx = track_x(w);
    let ty = TRACK_TOP + BTN_H / 2.0;
    if hud.over {
        let mid = tx + track_width() / 2.0;
        let tw = p.width_in(Face::Display, &hud.center, 15.0);
        let r = [mid - tw / 2.0 - 16.0, TRACK_TOP - 2.0, mid + tw / 2.0 + 16.0, TRACK_TOP + BTN_H + 2.0];
        p.plate(r, 8.0, rgb(pal.lead, 0.8), rgb(pal.body, 0.9));
        p.text_in(Face::Display, &hud.center, 15.0, mid, ty, Align::Center, rgb(FG, 1.0));
    } else {
        let tw = p.width_in(Face::Mono, "TURN", 12.0);
        p.text_in(Face::Mono, "TURN", 12.0, tx, ty + 2.0, Align::Left, pal.muted);
        p.text_in(Face::Display, &hud.turn.to_string(), 22.0, tx + tw + 6.0, ty, Align::Left, rgb(FG, 1.0));
        // Lit in our colour on our turn, the opponent's on theirs.
        let whose = if hud.players[HUMAN].active { pal.lead } else { pal.accent };
        for (b, r) in buttons(w, h) {
            let enabled = hud.enabled.contains(&b);
            let hovered = enabled && hud.hover == Some(b);
            let mid = ((r[0] + r[2]) / 2.0, (r[1] + r[3]) / 2.0);
            match b {
                HudButton::Phase(ph) => {
                    let label = PHASES.iter().find(|(x, _)| *x == ph).map_or("", |(_, l)| l);
                    let past = PHASES.iter().position(|(x, _)| *x == ph) < PHASES.iter().position(|(x, _)| *x == hud.phase);
                    let (edge, body, fg) = if ph == hud.phase {
                        (rgb(whose, 1.0), rgb(whose, 1.0), rgb(ON_LIT, 1.0))
                    } else if hovered {
                        (rgb(pal.lead, 1.0), rgb(pal.lead, 0.3), rgb(FG, 1.0))
                    } else if enabled {
                        (rgb(pal.lead, 0.6), rgb(pal.body, 0.9), rgb(FG, 0.95))
                    } else if past {
                        (rgb(pal.lead, 0.2), rgb(pal.body, 0.85), pal.muted.map(|v| v * 0.55))
                    } else {
                        (rgb(pal.lead, 0.25), rgb(pal.body, 0.85), pal.muted)
                    };
                    p.slant(r, 8.0, edge);
                    p.slant([r[0] + 1.0, r[1] + 1.0, r[2] - 1.0, r[3] - 1.0], 7.0, body);
                    p.text_in(Face::Display, label, 13.0, mid.0, mid.1, Align::Center, fg);
                }
                HudButton::EndTurn => {
                    let (edge, body, fg) = if hovered {
                        (rgb(pal.lead, 1.0), rgb(pal.lead, 0.35), rgb(FG, 1.0))
                    } else if enabled {
                        (rgb(pal.lead, 0.8), rgb(pal.body, 0.9), rgb(FG, 1.0))
                    } else {
                        (rgb(pal.lead, 0.2), rgb(BG, 0.6), rgb(FG, 0.3))
                    };
                    p.plate(r, 7.0, edge, body);
                    p.icon("hourglass_top", 16.0, r[0] + 12.0, mid.1, fg);
                    p.text_in(Face::Display, "END TURN", 12.0, mid.0 + 10.0, mid.1, Align::Center, fg);
                }
            }
            if hud.pad_focus == Some(b) {
                p.brackets(r, rgb(pal.lead, 1.0));
            }
        }
    }

    // Effects, centred on the field as in EDOPro.
    let k = h / EDO_H;
    let (cx, cy) = Renderer::project(w, h, super::camera::FIELD_X, 0.0);
    match &hud.effect {
        Some(HudEffect::Banner { text, t }) => {
            let t = *t;
            // Slide in from the left fading in, hold, slide out right.
            let (dx, alpha) = if t < 0.15 {
                (-160.0 * (1.0 - t / 0.15), t / 0.15)
            } else if t > 0.85 {
                (160.0 * (t - 0.85) / 0.15, (1.0 - t) / 0.15)
            } else {
                (0.0, 1.0)
            };
            // A band across the field, the words over it.
            let band = 34.0 * k;
            p.rect([DETAIL_W, cy - band, w, cy + band], rgb(BG, 0.86 * alpha));
            p.rect([DETAIL_W, cy - band, w, cy - band + 2.0], rgb(pal.lead, alpha));
            p.rect([DETAIL_W, cy + band - 2.0, w, cy + band], rgb(pal.lead, alpha));
            let words = text.to_uppercase();
            p.chroma(&words, 40.0 * k, cx + dx, cy, Align::Center, rgb(pal.lead, alpha), rgb(pal.accent, 0.75 * alpha));
        }
        Some(HudEffect::Showcase { style, t, face, .. }) => {
            if showcase.is_some() || face.is_some() {
                let t = *t;
                let (sw, sh) = (SHOW_W * k, SHOW_H * k);
                let (x, y) = (cx - sw / 2.0, cy - sh / 2.0);
                // Fade in, hold, fade out fast.
                let alpha = if t < 0.3 {
                    t / 0.3
                } else if t > 0.85 {
                    (1.0 - t) / 0.15
                } else {
                    1.0
                };
                let alpha = alpha.clamp(0.0, 1.0);
                match (face, showcase) {
                    (Some(f), art) => p.face([x, y, x + sw, y + sh], f, art, disc, alpha),
                    (None, Some(tex)) => p.image([x, y, x + sw, y + sh], [0.0, 0.0, 1.0, 1.0], tex, alpha),
                    (None, None) => {}
                }
                // Activations boom: white circles stepping up in size over
                // the card, then fading.
                if *style == ShowStyle::Activate {
                    let fade = if t > 0.75 { (1.0 - t) / 0.25 } else { 1.0 };
                    for (start, size) in BOOM_STEPS {
                        if t < start {
                            break;
                        }
                        let r = size * sh / 2.0;
                        p.image([cx - r, cy - r, cx + r, cy + r], [0.0, 0.0, 1.0, 1.0], disc, BOOM_ALPHA * fade.max(0.0));
                    }
                }
            }
        }
        Some(HudEffect::Lp { player, delta, t }) => {
            let alpha = if *t > 0.7 { (1.0 - t) / 0.3 } else { 1.0 };
            let text = format!("-{}", grouped(-delta));
            // Over the losing player's half, as EDOPro.
            let y = if *player == HUMAN { h * 470.0 / EDO_H } else { h * 160.0 / EDO_H };
            p.chroma(&text, 46.0 * k, cx, y - 20.0 * t * k, Align::Center, rgb(pal.accent, alpha), rgb(pal.lead, 0.7 * alpha));
        }
        Some(HudEffect::Life(l, ms)) => p.life(l, *ms, plates(hud, w, h), w, h, pal),
        Some(HudEffect::Clash(c)) => p.clash(&clash::figures(c, w, h, [0, 1].map(|i| hud.players[i].avatar)), w, h, pal),
        Some(HudEffect::Coin { results, t }) => p.coins(results, *t, cx, cy, k, tex),
        Some(HudEffect::Dice { mine, result, t }) => p.die(*mine, *result, *t, cx, cy, k, tex, pal),
        None => {}
    }
    p.items
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fx_tex() -> FxTex {
        FxTex {
            disc: TexId::fake(51),
            coin: [TexId::fake(60), TexId::fake(61)],
            die: std::array::from_fn(|i| TexId::fake(70 + i as u32)),
        }
    }

    fn hud_with(effect: HudEffect) -> Hud {
        Hud {
            players: std::array::from_fn(|_| PlayerHud {
                name: String::new(),
                lp: 8000,
                start_lp: 8000,
                active: false,
                avatar: false,
                glow: None, counters: None, coins: None,
            }),
            center: String::new(),
            turn: 1,
            over: false,
            shadow: false,
            clock: 0.0,
            phase: Phase::Main1,
            enabled: vec![],
            hover: None,
            pad_focus: None,
            labels: vec![],
            badges: vec![],
            chain: vec![],
            effect: Some(effect),
        }
    }

    fn showcase(style: ShowStyle, t: f32, font: &mut Font) -> Vec<(TexId, f32, f32)> {
        let hud = hud_with(HudEffect::Showcase { card: 1, token_from: None, style, t, face: None });
        let (card, disc) = (TexId::fake(50), TexId::fake(51));
        build(&hud, 1280.0, 800.0, 1.0, font, Some(card), &fx_tex())
            .into_iter()
            .filter_map(|i| match i {
                DrawItem::Screen {
                    rect,
                    tex: Some(t),
                    tint,
                    ..
                } if t == card || t == disc => Some((t, tint[3], rect[2] - rect[0])),
                _ => None,
            })
            .collect()
    }

    fn face(curse: bool) -> ShowFace {
        ShowFace {
            name: if curse { "Rain of Mercy" } else { "Immortal Dark Magic" }.into(),
            curse,
            word: "RELIC",
            owner: if curse { "Yugi Muto" } else { "Yours" }.into(),
            theirs: curse,
            text: "At the start of your opponent's Standby Phase, they gain 400 LP.".into(),
            icon: (!curse).then(|| "sigil.png".into()),
        }
    }

    /// A sigil's or curse's face: drawn without a card picture (the sigil's
    /// icon inside it, a curse with none), the booms still over it.
    #[test]
    fn a_sigil_or_curse_shows_its_own_face() {
        let Ok(mut font) = Font::load() else { return };
        let (icon, disc) = (TexId::fake(50), TexId::fake(51));
        let shown = |f: ShowFace, art: Option<TexId>, font: &mut Font| {
            let hud = hud_with(HudEffect::Showcase { card: 1, token_from: None, style: ShowStyle::Activate, t: 0.6, face: Some(f) });
            build(&hud, 1280.0, 800.0, 1.0, font, art, &fx_tex())
        };
        let uses = |items: &[DrawItem], t: TexId| items.iter().filter(|i| matches!(i, DrawItem::Screen { tex: Some(x), .. } if *x == t)).count();

        let sigil = shown(face(false), Some(icon), &mut font);
        assert_eq!(uses(&sigil, icon), 1, "the icon in the art window");
        // Its glow, the art's glow, then the 4 booms.
        assert_eq!(uses(&sigil, disc), 2 + 4);
        assert!(sigil.len() > 40, "frame, name, text: {}", sigil.len());

        let curse = shown(face(true), None, &mut font);
        assert_eq!(uses(&curse, icon), 0);
        assert_eq!(uses(&curse, disc), 2 + 4);
        assert!(curse.len() > 40);

        // Nothing to show: no card picture and no face.
        let hud = hud_with(HudEffect::Showcase { card: 1, token_from: None, style: ShowStyle::Activate, t: 0.6, face: None });
        assert_eq!(uses(&build(&hud, 1280.0, 800.0, 1.0, &mut font, None, &fx_tex()), disc), 0);
    }

    #[test]
    fn showcase_fades_and_activation_booms() {
        let Ok(mut font) = Font::load() else { return };
        let (card, disc) = (TexId::fake(50), TexId::fake(51));
        let discs = |v: &[(TexId, f32, f32)]| v.iter().filter(|i| i.0 == disc).count();

        let s = showcase(ShowStyle::Reveal, 0.1, &mut font);
        assert_eq!(s.len(), 1);
        assert!(s[0].0 == card && s[0].1 < 1.0, "fading in");
        assert_eq!(showcase(ShowStyle::Reveal, 0.5, &mut font)[0].1, 1.0);
        assert_eq!(discs(&showcase(ShowStyle::Reveal, 0.6, &mut font)), 0);

        assert_eq!(discs(&showcase(ShowStyle::Activate, 0.3, &mut font)), 2);
        let a = showcase(ShowStyle::Activate, 0.6, &mut font);
        assert_eq!(a[0].0, card, "circles over the card");
        assert_eq!(discs(&a), 4);
        assert!(a[1..].windows(2).all(|w| w[1].2 > w[0].2), "each circle bigger");
        let late = showcase(ShowStyle::Activate, 0.9, &mut font);
        assert!(late[1..].iter().all(|i| i.1 < BOOM_ALPHA), "fading out");
    }

    #[test]
    fn the_phase_track_is_laid_out_left_to_right() {
        let bs = buttons(1100.0, 760.0);
        assert_eq!(bs.len(), 7);
        // Without overlap, End Turn last.
        assert!(bs.windows(2).all(|p| p[0].1[2] <= p[1].1[0]));
        assert_eq!(bs[6].0, HudButton::EndTurn);
    }

    #[test]
    fn coin_spins_edge_on_and_lands_flat_on_its_result() {
        let start = coin_flip(0.0);
        assert!(start.front && start.lift == 0.0);
        // Some point mid-air shows the coin edge-on, and some the back.
        let air: Vec<CoinFlip> = (1..60).map(|i| coin_flip(i as f32 / 100.0)).collect();
        assert!(air.iter().any(|c| c.width < 0.2), "turns edge-on");
        assert!(air.iter().any(|c| !c.front), "shows the other face");
        assert!(air.iter().all(|c| c.label == 0.0));
        let landed = coin_flip(1.0);
        assert!(landed.front && landed.lift == 0.0 && landed.label == 1.0);
        assert!((landed.width - 1.0).abs() < 1e-3 && (landed.height - 1.0).abs() < 1e-3);
    }

    #[test]
    fn die_tumbles_through_faces_and_settles_on_the_result() {
        for result in 1..=6 {
            let faces: Vec<u8> = (0..60).map(|i| die_roll(i as f32 / 100.0, result).face).collect();
            assert!(faces.iter().all(|f| (1..=6).contains(f)));
            let mut distinct = faces.clone();
            distinct.dedup();
            assert!(distinct.len() >= 5, "tumbles through faces: {distinct:?}");
            let end = die_roll(1.0, result);
            assert_eq!(end.face, result);
            assert!(end.lift == 0.0 && end.width == 1.0 && end.height == 1.0 && end.label == 1.0);
        }
    }

    #[test]
    fn coins_and_dice_draw_their_textures() {
        let Ok(mut font) = Font::load() else { return };
        let tex = fx_tex();
        let drawn = |effect: HudEffect, font: &mut Font| -> Vec<TexId> {
            build(&hud_with(effect), 1280.0, 800.0, 1.0, font, None, &tex)
                .into_iter()
                .filter_map(|i| match i {
                    DrawItem::Screen { tex: Some(t), .. } if tex.coin.contains(&t) || tex.die.contains(&t) => Some(t),
                    _ => None,
                })
                .collect()
        };
        for t in [0.0, 0.5, 1.0] {
            let coins = drawn(HudEffect::Coin { results: vec![true, false, true], t }, &mut font);
            assert_eq!(coins.iter().filter(|x| tex.coin.contains(x)).count(), 3, "three coins at {t}");
        }
        // Landed: each shows its own result.
        let landed = drawn(HudEffect::Coin { results: vec![true, false], t: 0.9 }, &mut font);
        assert_eq!(&landed[..2], &[tex.coin[1], tex.coin[0]]);
        let die = drawn(HudEffect::Dice { mine: true, result: 5, t: 0.9 }, &mut font);
        assert_eq!(die[0], tex.die[4]);
    }

    #[test]
    fn die_lands_then_shows_its_label() {
        const LAND: f32 = crate::fx::DICE_LAND;
        let before = die_roll(LAND - 0.02, 4);
        assert!(before.label == 0.0, "no label in the air");
        let landed = die_roll(LAND, 4);
        assert_eq!(landed.face, 4);
        assert_eq!(landed.lift, 0.0);
        assert_eq!(die_roll(LAND + 0.1, 4).label, 1.0, "the label is up soon after it lands");
    }
}
