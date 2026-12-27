//! A battle on the field (the mockup's Card clash, `clash()` in
//! `docs/design/ui-themes/battle-fx.js`): the attacking card lifts, draws
//! back and slams its target; what it destroys breaks like glass and its
//! lights run to its pile; the damage flies out of the hit to the LP it
//! comes off. Everything is worked out from the time alone. Summons are
//! drawn the same way, in [`summon`], activations in [`cast`], what
//! changes a monster in [`alter`], what an effect destroys in [`ruin`], cards on their
//! way between the field, the hands and the piles in [`travel`],
//! effect damage and gained LP in [`life`], and sigils in [`sigil`].

use std::f32::consts::{FRAC_PI_2, PI, TAU};
use std::sync::OnceLock;

use duel_core::{CardRef, Location};

use super::camera::Camera;
use super::gpu::{Blend, DrawItem, TexId};
use super::math::{Vec3, v3};
use super::textures::Textures;
use super::layout::Placement;
use super::{HUMAN, arrow_ends, hud, zone_rect};
use crate::fx::{Cast, Clash, Control, Count, Equipped, Eye, Fetch, Guard, Imprint, LinkView, Ruin, SigilCue, Stamp, StatChange, Travel, Turned, Wreck};

pub mod ace;
pub mod alter;
pub mod cast;
pub mod life;
mod ruin;
pub mod sigil;
pub mod summon;
mod travel;
pub use travel::draw_flights;
use summon::SummonView;

/// The mockup's field pixels to a world unit (its card is 80 wide, ours
/// 0.7).
const PX: f32 = 80.0 / 0.7;
const CARD_W: f32 = 0.7;
const CARD_H: f32 = 1.0;
const CYAN: Rgb = [0.10, 0.94, 1.0];
const WHITE: Rgb = [1.0; 3];
/// How long a card's pieces fly, in ms.
const SHATTER: f32 = 760.0;

type Rgb = [f32; 3];
type P2 = (f32, f32);

/// An attribute's lights: main, second, core.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Lights {
    a: Rgb,
    b: Rgb,
    c: Rgb,
}

const fn hex(c: u32) -> Rgb {
    [((c >> 16) & 0xff) as f32 / 255.0, ((c >> 8) & 0xff) as f32 / 255.0, (c & 0xff) as f32 / 255.0]
}

/// The lights of a monster of `attribute` (cards.db's name for it).
pub fn lights(attribute: Option<&str>) -> Lights {
    let l = |a, b, c| Lights { a: hex(a), b: hex(b), c: hex(c) };
    match attribute.unwrap_or_default() {
        "dark" => l(0xb45cff, 0xff2bd6, 0xf3dcff),
        "fire" => l(0xff7a1f, 0xffcf3b, 0xfff2c4),
        "water" => l(0x2f9bff, 0x7fe9ff, 0xe4fbff),
        "wind" => l(0x4dffa8, 0xc8ffe2, 0xf4fffa),
        "earth" => l(0xe0a04a, 0xffd9a0, 0xfff3dd),
        // Light, and the gods.
        _ => l(0xffd34d, 0xfff3b0, 0xffffff),
    }
}

/// What is playing: a whole battle, one monster breaking up after it, or a
/// Summon or Set.
#[derive(Debug, Clone, PartialEq)]
pub enum Playing {
    Clash(Clash),
    Wreck(Wreck),
    Ruin(Ruin),
    Summon(SummonView),
    /// An ace's cut-in: drawn on the overlayer, by [`ace::cut_in`].
    CutIn(ace::CutIn),
    Cast(Cast),
    Field(crate::fx::FieldTurn),
    Stamp(Stamp),
    /// Cards a sigil keeps (their shells over the HUD: [`sigil::work`]).
    Guard(Guard),
    Equip(Equipped),
    Stats(Vec<StatChange>),
    Turn(Vec<Turned>),
    Control(Control),
    Travel(Travel),
    /// Whose Decks are shuffled.
    Shuffle([bool; 2]),
    /// Sigils at work: here what they do on the mat, their medals over the
    /// HUD ([`sigil::draw_medals`]).
    Sigil(SigilCue),
    /// Monsters stamped by sigils, and cards a sigil finds in the Deck
    /// (their medals over the HUD too: [`sigil::work`]).
    Imprint(Imprint),
    Fetch(Fetch),
    Eye(Eye),
    Count(Count),
}

/// The battle or Summon on the field now.
#[derive(Debug, Clone, PartialEq)]
pub struct ClashView {
    pub playing: Playing,
    /// Ms into it.
    pub ms: f32,
    /// The attacker's lights, the target's.
    pub lights: [Lights; 2],
    /// The Tokens on the field, and what summoned each: their artwork.
    pub tokens: Vec<TokenAt>,
}

/// A Token's zone, its card, and `FieldCard::token_from`.
pub type TokenAt = (CardRef, duel_core::CardId, (duel_core::CardId, u8));

impl ClashView {
    /// Whether the card in zone `r` is drawn here, not by the field.
    pub fn draws(&self, r: CardRef) -> bool {
        match &self.playing {
            Playing::Clash(c) => c.attacker == r || c.target.is_some_and(|t| t.0 == r),
            Playing::Wreck(w) => w.ghost.at == r,
            Playing::Ruin(x) => x.cards.iter().any(|c| c.wreck.ghost.at == r),
            Playing::Summon(s) => s.summon.cards.iter().any(|c| c.at == r),
            Playing::Cast(c) => c.at == r,
            Playing::Field(_) | Playing::CutIn(_) | Playing::Sigil(_) | Playing::Fetch(_) | Playing::Eye(_) | Playing::Count(_) => false,
            Playing::Stamp(s) => s.at == r,
            Playing::Guard(g) => g.on.iter().any(|s| s.at == r),
            Playing::Equip(e) => e.from == r || e.to.at == r,
            Playing::Stats(cs) => cs.iter().any(|c| c.body.at == r),
            Playing::Imprint(i) => i.on.iter().any(|s| s.change.body.at == r),
            Playing::Turn(ts) => ts.iter().any(|t| t.at == r),
            Playing::Control(c) => c.to == r,
            // (A hand or a pile has other cards.)
            Playing::Travel(t) => zone_rect(r).is_some() && !matches!(r.loc, Location::Grave | Location::Banished) && t.cards.iter().any(|c| c.ghost.at == r),
            Playing::Shuffle(_) => false,
        }
    }

    /// Whether the card in the hand slot `r` is drawn here. `gone`: it has
    /// left the hand, and only its place is kept. (One discarded for its own
    /// effect isn't the card in that slot now.)
    pub fn lifts(&self, r: CardRef, gone: bool) -> bool {
        self.draws(r) && (gone || !matches!(&self.playing, Playing::Cast(c) if c.spent))
    }

    /// Whether what stands on the cards (badges, strings) goes over it: it
    /// leaves every card in its place, or a badge stays till its card goes.
    pub fn under_badges(&self) -> bool {
        matches!(self.playing, Playing::Guard(_) | Playing::Stats(_) | Playing::Imprint(_) | Playing::Turn(_) | Playing::Ruin(_))
    }

    /// Whether the plate of the card in zone `r` is hidden meanwhile.
    pub fn hides_plate(&self, r: CardRef) -> bool {
        match &self.playing {
            Playing::Summon(s) => !s.settled(r, self.ms),
            // The numbers under it change with it.
            Playing::Equip(_) | Playing::Guard(_) | Playing::Stats(_) | Playing::Imprint(_) | Playing::Turn(_) => false,
            Playing::Control(c) => c.to == r && self.ms < c.hit() + 130.0,
            // A card up off the zone behind stands over the monster's plate.
            Playing::Cast(Cast { at, .. }) | Playing::Stamp(Stamp { at, .. }) if at.loc == Location::SpellTrap => r.loc == Location::Monster && r.player == at.player && r.idx == at.idx,
            _ => self.draws(r),
        }
    }
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}
/// How far `t` is from `a` to `b`, 0..1.
fn seg(t: f32, a: f32, b: f32) -> f32 {
    ((t - a) / (b - a)).clamp(0.0, 1.0)
}
fn out_cubic(t: f32) -> f32 {
    1.0 - (1.0 - t).powi(3)
}
fn in_cubic(t: f32) -> f32 {
    t * t * t
}
fn in_out(t: f32) -> f32 {
    if t < 0.5 { 4.0 * t * t * t } else { 1.0 - (-2.0 * t + 2.0).powi(3) / 2.0 }
}
fn out_back(t: f32) -> f32 {
    1.0 + 2.7 * (t - 1.0).powi(3) + 1.7 * (t - 1.0).powi(2)
}
/// Up from 0 to 1 over a..b, held, then down over c..d.
fn env(t: f32, a: f32, b: f32, c: f32, d: f32) -> f32 {
    seg(t, a, b).min(1.0 - seg(t, c, d))
}
/// A number 0..1 for (seed, particle, use), always the same.
fn rnd(s: u32, i: u32, n: u32) -> f32 {
    let mut h = s.wrapping_add(1).wrapping_mul(0x9e37_79b1) ^ i.wrapping_add(7).wrapping_mul(0x85eb_ca6b) ^ n.wrapping_add(3).wrapping_mul(0xc2b2_ae35);
    h = (h ^ (h >> 15)).wrapping_mul(0x2c1b_3c6d);
    h = (h ^ (h >> 12)).wrapping_mul(0x297a_2d39);
    (h ^ (h >> 15)) as f32 / 4_294_967_296.0
}

/// Where a card is: its middle, how it lies (`rz`), its tip toward the
/// camera (`rx`: near edge up), how far it's turned over (`ry`) and its
/// size.
#[derive(Debug, Clone, Copy)]
struct Pose {
    p: Vec3,
    rx: f32,
    ry: f32,
    rz: f32,
    s: f32,
}

impl Pose {
    fn at(&self, u: f32, v: f32) -> Vec3 {
        let (x, y) = ((u - 0.5) * CARD_W * self.s, (v - 0.5) * CARD_H * self.s);
        let (sz, cz) = self.rz.sin_cos();
        let (x, y) = (x * cz - y * sz, x * sz + y * cz);
        let (sx, cx) = self.rx.sin_cos();
        let (y, z) = (y * cx, y * sx);
        let (sy, cy) = self.ry.sin_cos();
        self.p + v3(x * cy + z * sy, y, z * cy - x * sy)
    }

    /// Its corners in vertex order, `grow` times its size.
    fn corners(&self, grow: f32) -> [Vec3; 4] {
        let g = Pose { s: self.s * grow, ..*self };
        [g.at(0.0, 0.0), g.at(1.0, 0.0), g.at(0.0, 1.0), g.at(1.0, 1.0)]
    }
}

/// The card in pieces: convex, each a list of points (u, v).
fn glass() -> &'static [Vec<P2>] {
    static GLASS: OnceLock<Vec<Vec<P2>>> = OnceLock::new();
    GLASS.get_or_init(|| {
        // Struck at its middle: every crack runs near it.
        let mut out = vec![vec![(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]];
        for i in 0..9 {
            let through = (0.5 + (rnd(11, i, 0) - 0.5) * 0.5, 0.5 + (rnd(11, i, 1) - 0.5) * 0.5);
            out = out
                .into_iter()
                .enumerate()
                .flat_map(|(n, p)| if rnd(5, i, n as u32) < 0.15 { vec![p] } else { cut(&p, through, rnd(11, i, 2) * PI) })
                .collect();
        }
        out
    })
}

/// `pts` cut by the line through `at`, its normal at `angle`.
fn cut(pts: &[P2], at: P2, angle: f32) -> Vec<Vec<P2>> {
    let (ny, nx) = angle.sin_cos();
    let side = |p: P2| (p.0 - at.0) * nx + (p.1 - at.1) * ny;
    let (mut l, mut r) = (Vec::new(), Vec::new());
    for (i, &p) in pts.iter().enumerate() {
        let q = pts[(i + 1) % pts.len()];
        let (a, b) = (side(p), side(q));
        if a >= 0.0 { l.push(p) } else { r.push(p) }
        if a * b < 0.0 {
            let k = a / (a - b);
            let m = (lerp(p.0, q.0, k), lerp(p.1, q.1, k));
            l.push(m);
            r.push(m);
        }
    }
    [l, r].into_iter().filter(|p| p.len() > 2).collect()
}

/// Particles thrown out at once.
struct Burst {
    at: P2,
    n: u32,
    speed: f32,
    dir: f32,
    spread: f32,
    life: f32,
    size: f32,
    fall: f32,
    streaks: bool,
    seed: u32,
}

struct Draw<'a> {
    cam: &'a Camera,
    t: &'a Textures,
    /// A soft dot of light.
    dot: TexId,
    /// Screen pixels to one of the mockup's.
    k: f32,
    tokens: &'a [TokenAt],
    items: Vec<DrawItem>,
}

/// Draw items for `view`, over the field and the hands. `start`: where the
/// card Summoned or Set was in the hand, as last drawn.
/// `left`: the cards that left a hand in it, and from where.
pub fn draw(view: &ClashView, cam: &Camera, t: &Textures, dot: TexId, start: Option<Placement>, left: &[(crate::fx::Ghost, Placement)]) -> Vec<DrawItem> {
    let mut d = Draw { cam, t, dot, k: cam.height / 800.0, tokens: &view.tokens, items: Vec::new() };
    match &view.playing {
        Playing::Clash(c) => d.clash(c, c.motion(view.ms), view.lights),
        Playing::Wreck(w) => d.wreck(w, home(w.ghost.at, w.ghost.defense), view.ms, 1.0, view.lights[0]),
        Playing::Ruin(r) => d.ruin(r, view.ms),
        Playing::Summon(s) => d.summon(s, view.ms, start),
        Playing::CutIn(_) => d.screen(summon::NIGHT, ace::dim(view.ms)),
        Playing::Cast(c) => d.cast(c, view.ms, start),
        Playing::Field(f) => d.surge(f, view.ms),
        Playing::Stamp(s) => d.stamp(s, view.ms),
        Playing::Guard(g) => d.guard(g, view.ms),
        Playing::Equip(e) => d.equip(e, view.ms),
        Playing::Stats(c) => d.stats(c, view.ms),
        Playing::Turn(t) => d.turn(t, view.ms),
        Playing::Control(c) => d.control(c, view.ms),
        Playing::Travel(t) => d.travel(t, view.ms, left),
        Playing::Shuffle(who) => d.shuffle(*who, view.ms),
        Playing::Sigil(s) => d.sigil_mat(s, view.ms),
        Playing::Imprint(i) => d.imprint(i, view.ms),
        Playing::Fetch(f) => d.fetch(f, view.ms),
        Playing::Eye(e) => d.eye(e, view.ms),
        Playing::Count(c) => d.count(c, view.ms),
    }
    d.items
}

/// Draw items for the chain waiting on the field.
pub fn draw_links(links: &[LinkView], cam: &Camera, t: &Textures, dot: TexId) -> Vec<DrawItem> {
    let mut d = Draw { cam, t, dot, k: cam.height / 800.0, tokens: &[], items: Vec::new() };
    d.links(links);
    d.items
}

/// A monster at rest in its zone.
fn home(r: CardRef, defense: bool) -> Pose {
    let (x, y) = zone_rect(r).map_or((0.0, 0.0), |z| z.center());
    let turn = if defense { if r.player == HUMAN { -FRAC_PI_2 } else { FRAC_PI_2 } } else { 0.0 };
    let side = if r.player == HUMAN || defense { 0.0 } else { PI };
    Pose { p: v3(x, y, 0.012), rx: 0.0, ry: 0.0, rz: side + turn, s: 1.0 }
}

/// Where the attacker is, and what it goes for: the opponent's LP box, if a
/// sigil's shield is over it.
pub(crate) fn ends(c: &Clash) -> (Vec3, Vec3) {
    let (a, b) = arrow_ends(c.attacker, c.target.map(|t| t.0));
    let Some(w) = c.blocked.as_ref().filter(|_| c.target.is_none()) else { return (a, b) };
    let side = if w.player == HUMAN { 1.0 } else { -1.0 };
    (a, v3(super::camera::FIELD_X - 330.0 / PX * side, 270.0 / PX * side, b.z))
}

/// The attacker `t` ms into the battle.
fn attacker(c: &Clash, t: f32) -> Pose {
    let rest = home(c.attacker, false);
    let (ux, uy) = c.dir();
    let (hx, hy) = {
        // Edge to edge with a monster; a player is reached.
        let (_, to) = ends(c);
        let reach = if c.target.is_some() { 62.0 / PX } else { 0.3 };
        (to.x - ux * reach, to.y - uy * reach)
    };
    let dy = if uy < 0.0 { 1.0 } else { -1.0 };
    let z = |px: f32| rest.p.z + px / PX;
    if t < Clash::HIT {
        let (up, back, dash) = (out_cubic(seg(t, 0.0, 190.0)), in_out(seg(t, 170.0, 350.0)), in_cubic(seg(t, 350.0, Clash::HIT)));
        let draw = 34.0 / PX * back;
        return Pose {
            p: v3(lerp(rest.p.x - ux * draw, hx, dash), lerp(rest.p.y - uy * draw, hy, dash), z(64.0 * up + 16.0 * back - 46.0 * dash)),
            ry: 0.0,
            rx: dy * (-0.5 * back + 0.95 * dash),
            rz: rest.rz + ux * 0.9 * dy * dash * (1.0 - dash * 0.2),
            s: 1.0 + 0.1 * up,
        };
    }
    // Home again: a hop, or thrown back turning over by a wall.
    let held = c.held();
    let back = if held { out_cubic(seg(t, Clash::HIT, Clash::HIT + 420.0)) } else { in_out(seg(t, Clash::HIT + 130.0, Clash::HIT + 500.0)) };
    let hop = (back * PI).sin() * if held { 90.0 } else { 46.0 };
    let over = if held && back < 1.0 { back * TAU * dy } else { 0.0 };
    Pose {
        p: v3(lerp(hx, rest.p.x, back), lerp(hy, rest.p.y, back), z(lerp(34.0, 0.0, back) + hop)),
        ry: 0.0,
        rx: dy * 0.45 * (1.0 - back) + over,
        rz: rest.rz + ux * 0.72 * dy * (1.0 - back),
        s: lerp(1.1, 1.0, back),
    }
}

impl Draw<'_> {
    fn px(&self, p: Vec3) -> P2 {
        let s = self.cam.project(p);
        (s.x, s.y)
    }

    fn poly(&mut self, pts: &[P2], c: Rgb, a: f32, blend: Blend) {
        if a <= 0.003 || pts.len() < 3 {
            return;
        }
        self.items.push(DrawItem::Poly {
            verts: pts.iter().map(|&(x, y)| (self.cam.clip_screen(x, y), [0.5, 0.5])).collect(),
            tex: None,
            tint: [c[0], c[1], c[2], a.min(1.0)],
            blend,
        });
    }

    /// Light over a card's quad.
    fn light_quad(&mut self, q: [Vec3; 4], c: Rgb, a: f32) {
        self.poly(&[q[0], q[1], q[3], q[2]].map(|v| self.px(v)), c, a, Blend::Light);
    }

    fn dot(&mut self, (x, y): P2, r: f32, c: Rgb, a: f32) {
        let r = r * self.k;
        if a <= 0.003 || r <= 0.0 {
            return;
        }
        let v = |sx: f32, sy: f32| (self.cam.clip_screen(x + sx * r, y + sy * r), [0.5 + sx / 2.0, 0.5 + sy / 2.0]);
        self.items.push(DrawItem::Poly {
            verts: vec![v(-1.0, -1.0), v(1.0, -1.0), v(1.0, 1.0), v(-1.0, 1.0)],
            tex: Some(self.dot),
            tint: [c[0], c[1], c[2], a.min(1.0) * 0.85],
            blend: Blend::Light,
        });
    }

    fn line(&mut self, a: P2, b: P2, w: f32, c: Rgb, alpha: f32) {
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let len = (dx * dx + dy * dy).sqrt().max(1e-4);
        let h = (w * self.k).max(0.6) / 2.0;
        let (nx, ny) = (-dy / len * h, dx / len * h);
        self.poly(&[(a.0 + nx, a.1 + ny), (b.0 + nx, b.1 + ny), (b.0 - nx, b.1 - ny), (a.0 - nx, a.1 - ny)], c, alpha, Blend::Light);
    }

    /// A ring lying on the field, `r` mockup pixels wide.
    fn ring(&mut self, x: f32, y: f32, r: f32, c: Rgb, w: f32, a: f32) {
        if a <= 0.003 || r <= 0.0 {
            return;
        }
        let r = r / PX;
        let pts: Vec<P2> = (0..=48).map(|i| (i as f32 / 24.0 * PI).sin_cos()).map(|(s, co)| self.px(v3(x + co * r, y + s * r, 0.03))).collect();
        for (w, a) in [(w * 3.0, a * 0.35), (w, a)] {
            self.stroke(&ruin::Stroke { pts: &pts, w: &|_| w, c, a, soft: false, blend: Blend::Light });
        }
    }

    fn burst(&mut self, t: f32, o: &Burst, colors: &[Rgb]) {
        if t < 0.0 || t > o.life {
            return;
        }
        // They slow down as they go.
        let drag = -60.0 * 0.94f32.ln();
        for i in 0..o.n {
            let r = |n| rnd(o.seed, i, n);
            let life = o.life * (0.6 + r(0) * 0.4);
            if t >= life {
                continue;
            }
            let (sin, cos) = (o.dir + (r(1) - 0.5) * o.spread).sin_cos();
            let speed = o.speed * (0.3 + r(2) * 0.7) * self.k;
            let e = (1.0 - (-drag * t).exp()) / drag;
            let fall = o.fall * self.k / drag;
            let (x, y) = (o.at.0 + cos * speed * e, o.at.1 + fall * t + (sin * speed - fall) * e);
            let left = 1.0 - t / life;
            let s = o.size * (0.5 + r(5)) * (0.4 + 0.6 * left);
            let c = colors[i as usize % colors.len()];
            if o.streaks {
                let l = s * 7.0 * left * self.k;
                self.line((x, y), (x - cos * l, y - sin * l), (s * 0.5).max(0.8), c, left);
            } else {
                self.dot((x, y), s * 3.0, c, left);
            }
        }
    }

    /// The spark a hit makes: a star of thin blades.
    fn star(&mut self, (x, y): P2, r: f32, c: Rgb, a: f32) {
        if a <= 0.003 {
            return;
        }
        let rk = r * self.k;
        for i in 0..12u32 {
            let an = i as f32 / 12.0 * TAU + rnd(3, i, 0) * 0.5;
            let (l, w) = (rk * (0.45 + rnd(3, i, 1) * 0.75), 0.035 + rnd(3, i, 2) * 0.05);
            let at = |an: f32, r: f32| (x + an.cos() * r, y + an.sin() * r);
            self.poly(&[at(an - w * 3.0, rk * 0.1), at(an, l), at(an + w * 3.0, rk * 0.1)], if i % 3 == 0 { WHITE } else { c }, a, Blend::Light);
        }
        self.dot((x, y), r * 0.6, c, a);
        self.dot((x, y), r * 0.3, WHITE, a);
    }

    /// A shield of hexagons, lit from where it was struck.
    fn hex_shield(&mut self, (x, y): P2, t: f32, c: Rgb) {
        if !(0.0..=620.0).contains(&t) {
            return;
        }
        const R: f32 = 15.0;
        let a = 1.0 - seg(t, 260.0, 620.0);
        for q in -4i32..=4 {
            for r in -4i32..=4 {
                let (hx, hy) = (R * 1.76 * (q as f32 + r as f32 / 2.0), R * 1.53 * r as f32);
                let d = (hx * hx + hy * hy).sqrt();
                if d > 92.0 {
                    continue;
                }
                let on = d * 0.9;
                let lit = env(t, on, on + 40.0, on + 90.0, on + 420.0) * a * (1.0 - d / 120.0);
                let pts: Vec<P2> = (0..6)
                    .map(|i| (i as f32 / 3.0 * PI).sin_cos())
                    .map(|(s, co)| (x + (hx + s * R * 0.93) * self.k, y + (hy + co * R * 0.93) * self.k))
                    .collect();
                self.poly(&pts, c, lit * 0.4, Blend::Light);
                for i in 0..6 {
                    self.line(pts[i], pts[(i + 1) % 6], 1.6, c, lit);
                }
            }
        }
    }

    /// Light, rings and sparks: what every hit has.
    fn impact(&mut self, c: &Clash, t: f32, at: P2, floor: (f32, f32), l: Lights) {
        if !(0.0..=700.0).contains(&t) {
            return;
        }
        let (s, w) = (t / 1000.0, 0.7 + c.weight() * 0.8);
        let (ux, uy) = c.dir();
        self.star(at, (90.0 + 90.0 * w) * out_cubic(seg(t, 0.0, 90.0)), l.b, 1.0 - seg(t, 40.0, 210.0));
        self.dot(at, 150.0 * w, l.a, 0.8 * (1.0 - seg(t, 0.0, 320.0)));
        let sparks = Burst { at, n: (26.0 * w) as u32, speed: 560.0 * w, dir: uy.atan2(ux), spread: 2.4, life: 0.5, size: 3.0, fall: 0.0, streaks: true, seed: 21 };
        self.burst(s, &sparks, &[l.c, l.b, l.a]);
        let embers = Burst { n: (22.0 * w) as u32, speed: 300.0 * w, spread: TAU, life: 0.6, size: 2.0, fall: 260.0, streaks: false, seed: 22, ..sparks };
        self.burst(s, &embers, &[l.a, l.b]);
        let (fx, fy) = floor;
        let a = 1.0 - seg(t, 120.0, 420.0);
        self.ring(fx, fy, 150.0 * w * out_cubic(seg(t, 0.0, 420.0)), l.a, 4.0 * (1.0 - seg(t, 0.0, 420.0)) + 0.5, a);
        self.ring(fx, fy, 100.0 * w * out_cubic(seg(t, 60.0, 420.0)), l.c, 2.0, 0.7 * a);
    }

    fn face(&self, r: CardRef, card: duel_core::CardId, token_from: Option<(duel_core::CardId, u8)>) -> (TexId, TexId) {
        let token_from = token_from.or_else(|| self.tokens.iter().find(|t| (t.0, t.1) == (r, card)).map(|t| t.2));
        (self.t.card_on_field(card, token_from), if r.player == HUMAN { self.t.cover } else { self.t.cover_opponent })
    }

    /// A card, over its shadow; `white`: lit by the hit, `glow` around it.
    fn card(&mut self, (face, back): (TexId, TexId), p: Pose, white: f32, glow: f32, color: Rgb) {
        let z = (p.p.z * PX - 1.5).max(0.0);
        if z > 2.0 {
            let flat = Pose { p: v3(p.p.x, p.p.y, 0.013), rx: 0.0, ry: 0.0, ..p };
            let a = 0.55 - (z / 400.0).min(0.3);
            for g in [1.0, 1.05, 1.1] {
                let q = flat.corners(g + z / 900.0);
                self.items.push(DrawItem::Fill { corners: q, rgba: [0, 0, 0, (a / 2.6 * 255.0) as u8] });
            }
        }
        for (g, a) in [(1.22, 0.10), (1.14, 0.16), (1.07, 0.26)] {
            self.light_quad(p.corners(g), color, glow * a);
        }
        let q = p.corners(1.0);
        // Turned past its edge, it shows its back.
        let s = q.map(|v| self.px(v));
        let up = (s[1].0 - s[0].0) * (s[2].1 - s[0].1) - (s[1].1 - s[0].1) * (s[2].0 - s[0].0) > 0.0;
        let uv = if up { [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)] } else { [(1.0, 0.0), (0.0, 0.0), (1.0, 1.0), (0.0, 1.0)] };
        self.items.push(DrawItem::Quad { corners: [0, 1, 2, 3].map(|i| (q[i], uv[i])), tex: if up { face } else { back }, alpha: 1.0 });
        self.light_quad(q, WHITE, white);
    }

    /// `w`'s card breaking up from `p`, `t` ms after it began; `dir`: which
    /// way it was hit (+1 toward the human).
    fn wreck(&mut self, w: &Wreck, p: Pose, t: f32, dir: f32, l: Lights) {
        if t < 0.0 {
            return;
        }
        if t <= SHATTER {
            self.pieces(w, p, t, dir, l);
        }
        self.to_pile(w, p, t, l);
    }

    /// `w`'s lights running from `p` to its pile, `t` ms after it broke.
    fn to_pile(&mut self, w: &Wreck, p: Pose, t: f32, l: Lights) {
        let u = t - Wreck::LEAVES;
        let Some(pile) = w.pile.and_then(zone_rect).filter(|_| (0.0..=560.0).contains(&u)) else { return };
        let (gx, gy) = pile.center();
        for i in 0..26u32 {
            let st = rnd(41, i, 0) * 160.0;
            let k = seg(u, st, st + 340.0);
            if k <= 0.0 || k >= 1.0 {
                continue;
            }
            let e = in_out(k);
            let off = |n: u32, by: f32| (rnd(41, i, n) - 0.5) * by / PX * (1.0 - e);
            let at = v3(lerp(p.p.x, gx, e) + off(1, 70.0), lerp(p.p.y, gy, e) + off(2, 80.0), (10.0 + (e * PI).sin() * 70.0) / PX);
            self.dot(self.px(at), 7.0, if i % 3 == 0 { l.c } else { l.a }, 0.9);
        }
        self.ring(gx, gy, 20.0 + 40.0 * seg(u, 380.0, 560.0), l.a, 2.0, env(u, 340.0, 420.0, 420.0, 560.0));
    }

    /// A piece of a card, its middle at `p`; its corners on screen.
    fn piece(&mut self, face: TexId, pts: &[P2], p: Pose, a: f32) -> Vec<P2> {
        let n = pts.len() as f32;
        let (cu, cv) = (pts.iter().map(|q| q.0).sum::<f32>() / n, pts.iter().map(|q| q.1).sum::<f32>() / n);
        let world: Vec<Vec3> = pts.iter().map(|&(u, v)| p.at(u - cu + 0.5, v - cv + 0.5)).collect();
        self.items.push(DrawItem::Poly {
            verts: world.iter().zip(pts).map(|(&v, &(u, tv))| (self.cam.clip(v), [u, tv])).collect(),
            tex: Some(face),
            tint: [1.0, 1.0, 1.0, a],
            blend: Blend::Normal,
        });
        world.into_iter().map(|v| self.px(v)).collect()
    }

    fn pieces(&mut self, w: &Wreck, p: Pose, t: f32, dir: f32, l: Lights) {
        let s = t / 1000.0;
        let (face, _) = self.face(w.ghost.at, w.ghost.card, w.ghost.token_from);
        let (sz, cz) = p.rz.sin_cos();
        for (i, pts) in glass().iter().enumerate() {
            let r = |n| rnd(23, i as u32, n);
            let a = 1.0 - seg(t, 380.0 + r(6) * 160.0, 620.0 + r(6) * 140.0);
            if a <= 0.0 {
                continue;
            }
            let n = pts.len() as f32;
            let (cu, cv) = (pts.iter().map(|q| q.0).sum::<f32>() / n, pts.iter().map(|q| q.1).sum::<f32>() / n);
            // Where its middle was, from the card's.
            let (lx, ly) = ((cu - 0.5) * CARD_W, (cv - 0.5) * CARD_H);
            let (ox, oy) = (lx * cz - ly * sz, lx * sz + ly * cz);
            // Thrown out and back, up, then falling, turning over.
            let e = 1.0 - (-3.2 * s).exp();
            let at = v3(
                p.p.x + ox + (ox * 3.0 + (r(0) - 0.5) * 90.0 / PX) * e,
                p.p.y + oy + (oy * 3.0 + dir * 190.0 / PX * (0.4 + r(1))) * e,
                (p.p.z + (330.0 * (0.4 + r(2)) * s - 520.0 * s * s) / PX).max(0.02),
            );
            let turned = Pose { p: at, rx: (r(3) - 0.5) * 14.0 * s, ry: (r(4) - 0.5) * 14.0 * s, rz: p.rz + (r(5) - 0.5) * 9.0 * s, s: p.s };
            let on = self.piece(face, pts, turned, a);
            let edge = 0.55 * (1.0 - seg(t, 100.0, 500.0));
            for j in 0..on.len() {
                self.line(on[j], on[(j + 1) % on.len()], 1.0, l.c, edge);
            }
        }
        let at = self.px(p.p + v3(0.0, 0.0, 6.0 / PX));
        self.burst(s, &Burst { at, n: 26, speed: 330.0, dir: 0.0, spread: TAU, life: 0.65, size: 2.0, fall: 0.0, streaks: true, seed: 12 }, &[l.a, l.c]);
    }

    fn clash(&mut self, c: &Clash, t: f32, [al, tl]: [Lights; 2]) {
        const H: f32 = Clash::HIT;
        const KILL: f32 = Clash::KILL;
        let (ux, uy) = c.dir();
        let dead = |r: CardRef| c.dead.iter().find(|w| w.ghost.at == r);
        // The field steps back.
        let dim = 0.34 * env(t, 0.0, 200.0, H + 420.0, H + 700.0);
        self.items.push(DrawItem::Screen { rect: [0.0, 0.0, self.cam.width, self.cam.height], uv: [0.0; 4], tex: None, tint: [0.0, 0.02, 0.05, dim] });

        if let Some((r, card)) = c.target {
            let mut p = home(r, c.defense);
            p.p.z += 16.0 / PX * env(t, H - 160.0, H - 20.0, H + 260.0, H + 420.0);
            // Knocked back: for good, or springing back into place.
            let u = t - H;
            let kick = if c.kills(r) { 26.0 * seg(t, H, KILL) } else if u > 0.0 { 20.0 * (-u / 90.0).exp() * (u / 28.0).cos() } else { 0.0 };
            p.p = p.p + if c.shell(r).is_some() { v3(sigil::block::rock(u.max(0.0)), 0.0, 0.0) } else { v3(ux * kick / PX, uy * kick / PX, 0.0) };
            match dead(r).filter(|_| t >= KILL) {
                Some(w) => self.wreck(w, p, t - KILL, uy.signum(), tl),
                None => {
                    let token = dead(r).and_then(|w| w.ghost.token_from);
                    let white = if u > 0.0 { 0.9 * (1.0 - seg(u, 0.0, 160.0)) } else { 0.0 };
                    self.card(self.face(r, card, token), p, white, 0.0, tl.a);
                }
            }
        }

        // Light gathers under the attacker as it draws back.
        let a = attacker(c, t);
        let gather = env(t, 60.0, 300.0, 350.0, 420.0);
        let rest = home(c.attacker, false).p;
        self.ring(rest.x, rest.y, lerp(100.0, 46.0, seg(t, 60.0, 350.0)), al.a, 2.5, gather);
        self.dot(self.px(a.p), 100.0 * gather, al.a, 0.5 * gather);
        // The dash: where the card just was.
        if t > 350.0 && t < H + 130.0 {
            for i in (1..=5).rev() {
                let was = attacker(c, t.min(H - 0.01) - i as f32 * 13.0);
                let fade = 0.22 * (1.0 - i as f32 / 6.0) * (1.0 - seg(t, H, H + 130.0));
                self.light_quad(was.corners(1.0), if i % 2 == 1 { al.a } else { al.b }, fade);
            }
        }
        match dead(c.attacker).filter(|_| t >= KILL) {
            Some(w) => self.wreck(w, attacker(c, H), t - KILL, -uy.signum(), al),
            None => {
                let token = dead(c.attacker).and_then(|w| w.ghost.token_from);
                let white = if t > H { 0.7 * (1.0 - seg(t, H, H + 140.0)) } else { 0.0 };
                self.card(self.face(c.attacker, c.card, token), a, white, 0.8 * env(t, 80.0, 300.0, H, H + 220.0), al.a);
            }
        }

        let (at, floor) = struck(self.cam, c);
        self.impact(c, t - H, at, floor, al);
        if c.held() && c.target.is_some_and(|(r, _)| c.shell(r).is_none()) {
            self.hex_shield(at, t - H, CYAN);
        }
    }
}

/// Where the hit lands: on screen, and on the field.
fn struck(cam: &Camera, c: &Clash) -> (P2, (f32, f32)) {
    let (ux, uy) = c.dir();
    let (_, to) = ends(c);
    let reach = if c.target.is_some() { 31.0 / PX } else { 0.0 };
    let s = cam.project(v3(to.x - ux * reach, to.y - uy * reach, 26.0 / PX));
    ((s.x, s.y), (to.x, to.y))
}

/// A number the battle shows: a fighter's ATK or DEF, or the damage.
#[derive(Debug, Clone, PartialEq)]
pub struct Figure {
    pub x: f32,
    pub y: f32,
    pub size: f32,
    pub alpha: f32,
    pub text: String,
}

/// A fighter's plate.
#[derive(Debug, Clone, PartialEq)]
pub struct Plate {
    pub fig: Figure,
    pub defense: bool,
    pub mine: bool,
    /// It lost: red.
    pub lost: bool,
}

/// What the HUD draws for a battle, in a `w` x `h` frame.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Figures {
    pub plates: Vec<Plate>,
    pub damage: Option<Figure>,
    /// The damage number just struck out: white.
    pub fresh: bool,
    /// A white flash over everything.
    pub flash: f32,
    /// The human's LP took it: the screen's edges go red.
    pub hurt: f32,
    /// The last blow: the picture tears (its strength, and a number that
    /// changes as it does).
    pub tear: Option<(f32, u32)>,
    /// What was negated is stamped so.
    pub word: Option<cast::Word>,
    /// ATK and DEF changing, large.
    pub numbers: Vec<alter::Number>,
    /// How many Equip Cards a badge counts.
    pub count: Option<Figure>,
    /// What an Equip Card does, in words, and whether it's the human's.
    pub note: Option<(Figure, bool)>,
}

/// A number changing with every tear strip (see [`Figures::tear`]).
pub fn strip(step: u32, i: u32, n: u32) -> f32 {
    rnd(step, i, n)
}

pub fn figures(view: &ClashView, w: f32, h: f32, avatars: [bool; 2]) -> Figures {
    if let Playing::Stamp(s) = &view.playing {
        return Figures { word: cast::word(s, view.ms, w, h), ..Default::default() };
    }
    match &view.playing {
        Playing::Stats(c) => return alter::stats_figures(c, view.ms, w, h),
        Playing::Imprint(i) => return Figures { numbers: sigil::work::gains(i, view.ms, w, h), ..Default::default() },
        Playing::Equip(e) => return alter::equip_figures(e, view.ms, w, h),
        _ => {}
    }
    let Playing::Clash(c) = &view.playing else { return Figures::default() };
    const H: f32 = Clash::HIT;
    let cam = Camera::new(w, h);
    let k = h / 800.0;
    let t = c.motion(view.ms);
    let mut out = Figures::default();

    // Each one's ATK (or DEF) under it till the hit settles it.
    let alpha = env(t, 60.0, 180.0, H + 120.0, H + 320.0);
    let fighters = [Some((c.attacker, c.atk, false)), c.target.map(|(r, _)| (r, c.against, c.defense))];
    for (r, value, defense) in fighters.into_iter().flatten().filter(|_| alpha > 0.0 && c.target.is_some()) {
        let Some(rect) = zone_rect(r) else { continue };
        let lost = t > H && (c.kills(r) || (r == c.attacker && c.held()));
        let win = if t > H && !lost { 1.0 + 0.25 * env(t, H, H + 60.0, H + 60.0, H + 240.0) } else { 1.0 };
        let (x, _) = rect.center();
        // On the side away from the fight.
        let s = cam.project(v3(x, if r.player == HUMAN { rect.max_y() } else { rect.min_y() }, 0.08));
        // Theirs clear of the card, which lies nearly flat back there.
        let up = if r.player == HUMAN { 0.0 } else { 16.0 * k };
        out.plates.push(Plate {
            fig: Figure { x: s.x, y: s.y - up, size: 21.0 * k * out_back(seg(t, 60.0, 240.0)) * win, alpha: alpha * if lost { 0.75 } else { 1.0 }, text: value.max(0).to_string() },
            defense,
            mine: r.player == HUMAN,
            lost,
        });
    }

    let since = view.ms - H;
    let weight = c.weight();
    let (most, over) = if c.last_blow() { (0.55, 320.0) } else { (0.1 + 0.4 * weight, 130.0) };
    if since >= 0.0 {
        out.flash = most * (1.0 - seg(since, 0.0, over));
    }
    let Some(player) = c.victim() else { return out };
    if player == HUMAN && c.lost() > 0 {
        let at = c.wards().map_or(H, |_| c.lp_at());
        out.hurt = env(t, at, at + 60.0, at + 160.0, at + 700.0) * (0.35 + 0.5 * weight);
    }
    if c.last_blow() {
        let a = env(t, c.lp_at() - 60.0, c.lp_at(), c.lp_at() + 200.0, c.lp_at() + 420.0);
        out.tear = (a > 0.0).then_some((a, (t / 40.0) as u32));
    }
    // The damage: struck out of the hit, flown to the LP it comes off.
    let (u, fly) = (t - Clash::DAMAGE, Clash::LP_AT - Clash::DAMAGE);
    // (A direct attack lands on a sigil's shield itself.)
    if (0.0..=fly + 80.0).contains(&u) && c.wards() != Some(H) {
        // Out of the target, or (its own attack failed) the attacker.
        let from = if player == c.attacker.player { cam.project(attacker(c, H).p) } else {
            let ((x, y), _) = struck(&cam, c);
            super::camera::Projected { x, y }
        };
        let to = if player == HUMAN { hud::human_plate(h, avatars[HUMAN]) } else { hud::opponent_plate(w, avatars[1 - HUMAN]) };
        let e = in_cubic(seg(u, fly - 190.0, fly));
        out.damage = Some(Figure {
            x: lerp(from.x, (to[0] + to[2]) / 2.0, e),
            y: lerp(from.y - 34.0 * k * out_cubic(seg(u, 0.0, 200.0)), (to[1] + to[3]) / 2.0, e),
            size: lerp(40.0, 82.0, weight) * k * out_back(seg(u, 0.0, 150.0)) * (1.0 - 0.55 * e),
            alpha: 1.0 - seg(u, fly, fly + 80.0),
            text: format!("-{}", c.struck_for()),
        });
        out.fresh = u < 90.0;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fx::Ghost;

    fn clash(from: CardRef, target: Option<CardRef>, defense: bool, dead: &[CardRef], damage: Option<(usize, i32, i32)>) -> ClashView {
        let wreck = |&at: &CardRef| Wreck {
            ghost: Ghost { card: 2, at, defense: false, face_down: false, nth: 0, token: false, token_from: None, aloft: false, to: CardRef::new(at.player, Location::Grave, 0) },
            pile: Some(CardRef::new(at.player, Location::Grave, 0)),
        };
        ClashView {
            playing: Playing::Clash(Clash {
                attacker: from,
                card: 1,
                atk: 2500,
                target: target.map(|r| (r, 2)),
                against: 1000,
                defense,
                dead: dead.iter().map(wreck).collect(),
                damage,
                blocked: None,
                saved: Vec::new(),
            }),
            ms: 0.0,
            lights: [lights(Some("dark")), lights(Some("fire"))],
            tokens: Vec::new(),
        }
    }

    #[test]
    fn a_card_breaks_into_pieces_that_make_it_up() {
        let area = |p: &[P2]| (0..p.len()).map(|i| (p[i], p[(i + 1) % p.len()])).map(|(a, b)| a.0 * b.1 - b.0 * a.1).sum::<f32>().abs() / 2.0;
        let g = glass();
        assert!((12..80).contains(&g.len()), "{} pieces", g.len());
        let whole: f32 = g.iter().map(|p| area(p)).sum();
        assert!((whole - 1.0).abs() < 1e-3, "{whole}");
    }

    #[test]
    fn the_attacker_leaves_its_zone_reaches_the_target_and_comes_home() {
        for (from, to) in [(CardRef::monster(0, 1), CardRef::monster(1, 1)), (CardRef::monster(1, 0), CardRef::monster(0, 4))] {
            let v = clash(from, Some(to), false, &[to], None);
            let Playing::Clash(c) = &v.playing else { panic!() };
            let gap = |t: f32, r: CardRef| {
                let ((x, y), p) = (zone_rect(r).unwrap().center(), attacker(c, t).p);
                ((x - p.x).powi(2) + (y - p.y).powi(2)).sqrt()
            };
            assert!(gap(0.0, from) < 1e-3);
            assert!(gap(Clash::HIT, to) < 0.6, "edge to edge: {}", gap(Clash::HIT, to));
            assert!(gap(Clash::HIT + 600.0, from) < 1e-3);
        }
    }

    #[test]
    fn every_moment_of_every_result_draws() {
        let (me, them) = (CardRef::monster(0, 1), CardRef::monster(1, 3));
        let cam = Camera::new(1280.0, 800.0);
        let t = Textures::fake();
        let cases = [
            clash(me, Some(them), false, &[them], Some((1, 8000, 6500))),
            clash(me, Some(them), false, &[me, them], None),
            clash(me, Some(them), true, &[], Some((0, 8000, 7000))),
            clash(them, None, false, &[], Some((0, 1000, 0))),
        ];
        for mut v in cases {
            let Playing::Clash(c) = v.playing.clone() else { panic!() };
            while v.ms < c.dur().as_secs_f32() * 1000.0 {
                for i in draw(&v, &cam, &t, TexId::fake(99), None, &[]) {
                    if let DrawItem::Poly { verts, tint, .. } = i {
                        assert!(verts.iter().all(|(p, _)| p.iter().all(|x| x.is_finite())) && tint.iter().all(|x| x.is_finite()));
                    }
                }
                let f = figures(&v, 1280.0, 800.0, [true, true]);
                assert!(f.plates.iter().map(|p| &p.fig).chain(&f.damage).all(|f| f.size.is_finite() && f.size < 120.0));
                v.ms += 25.0;
            }
        }
    }
}
