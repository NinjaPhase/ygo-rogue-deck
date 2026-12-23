//! The sigils with an effect of their own (the lab's "One sigil each",
//! `docs/design/ui-themes/sigil-fx-special.js`). What lies on the mat or is
//! a card is drawn by [`Draw`], under the HUD; medals, and what flies to
//! the LP, by [`Medals`], over it. Timed in `fx/own.rs`.

use super::*;
use crate::fx::{Arrival, Count, Eye, Imprint, Life, LifeOwn, LpChange, Own, Prelude, Stamp, Summon};
use crate::scene::clash::cast::GRAVE;
use crate::scene::clash::summon::{FACE, GATE, between, held_up, lying};
use crate::scene::clash::travel::LIFE;

const FIRE: Lights = Lights { a: hex(0xff7a1f), b: hex(0xffcf3b), c: hex(0xfff2c4) };
const EMBER: Rgb = hex(0xff3b14);
const GOLD: Lights = Lights { a: hex(0xffd34d), b: hex(0xfff3b0), c: WHITE };
/// The Clock's face.
const DIAL: Lights = Lights { a: hex(0xff4567), b: hex(0xffb0bb), c: WHITE };
const VOID: Lights = Lights { a: WHITE, b: hex(0x9fd8ff), c: WHITE };
/// Chaos Orb's two.
const PALE: Rgb = hex(0xfff6d0);
const DEEP: Rgb = hex(0x1a0230);
const LOST: Rgb = hex(0xff3355);

fn el(name: &str) -> Lights {
    lights(Some(name))
}

/// A spot of the mat, mockup pixels from its middle.
fn mat(x: f32, y: f32, z: f32) -> Vec3 {
    v3(FIELD_X + x / PX, y / PX, z / PX)
}

/// 1 on the half nearest the camera, -1 on the other.
fn side(p: usize) -> f32 {
    HALF[p].signum()
}

/// Points of an arc from `q0` to `q1`.
fn arc(n: usize, q0: f32, q1: f32) -> impl Iterator<Item = P2> {
    (0..=n).map(move |i| lerp(q0, q1, i as f32 / n as f32).sin_cos()).map(|(s, c)| (c, s))
}

/// The arch of `p`'s Fusion Gate: how far down the screen, and how high.
fn arch(p: usize) -> (f32, f32) {
    if p == HUMAN { (300.0, 128.0) } else { (150.0, 88.0) }
}

/// The orbs' places round `p`'s half (as [`Prelude::ORBS`]).
fn corners(p: usize) -> [P2; 6] {
    [(-300.0, 60.0), (-300.0, 232.0), (300.0, 60.0), (300.0, 232.0), (0.0, 38.0), (0.0, 254.0)].map(|(x, y)| (x, y * side(p)))
}

fn orb_lights(i: usize) -> Lights {
    el(["fire", "water", "wind", "earth", "light", "dark"][i])
}

/// A card judged by Solemn Relic: up at once, and back only if it stays.
fn judged(s: &Stamp, ms: f32) -> Pose {
    let up = held_up(s.at, 80.0, 1.0, if s.at.player == HUMAN { 1.7 } else { 2.0 }, false);
    let k = out_back(seg(ms, 0.0, 200.0)) * if s.wreck.is_some() { 1.0 } else { 1.0 - in_out(seg(ms, 1950.0, 2200.0)) };
    between(lying(s.at, s.defense, false), up, k, 0.0)
}

/// How dark the field is behind LP changing in a sigil's own way (what
/// [`LifeOwn::Rebirth`] does is over everything, and dims it itself).
pub(in crate::scene::clash) fn dim(own: &LifeOwn, ms: f32) -> f32 {
    match own {
        LifeOwn::Rebirth { .. } | LifeOwn::Reflect { .. } => 0.0,
        LifeOwn::Clock { .. } => 0.55 * env(ms, 0.0, 300.0, 1250.0, 1800.0),
        LifeOwn::Crown { .. } => 0.5 * env(ms, 0.0, 260.0, 1260.0, 1760.0),
        LifeOwn::Turned { .. } => 0.35 * env(ms, 0.0, 200.0, 1050.0, 1500.0),
    }
}

/// What `life` lays on the mat, under the HUD.
pub fn on_mat(life: &Life, ms: f32, cam: &Camera, t: &Textures, dot: TexId) -> Vec<DrawItem> {
    let mut d = Draw { cam, t, dot, k: cam.height / 800.0, tokens: &[], items: Vec::new() };
    if let Some(&LifeOwn::Clock { strikes, stored }) = life.own.as_ref().filter(|_| life.blocked.is_none()) {
        d.dial(ms, strikes, stored);
    }
    d.items
}

/// Narrow Gate's shutters at rest over `zones`; `rattle`: the one that
/// shakes, for so many ms.
pub fn shutters(zones: &[CardRef], rattle: Option<(CardRef, f32)>, cam: &Camera, t: &Textures, dot: TexId) -> Vec<DrawItem> {
    let mut d = Draw { cam, t, dot, k: cam.height / 800.0, tokens: &[], items: Vec::new() };
    for &r in zones {
        let jog = rattle.filter(|x| x.0 == r).map_or(0.0, |(_, u)| (u / 14.0).sin() * 4.0 * env(u, 0.0, 20.0, 40.0, 280.0));
        d.shutter(r, 1.0, 1.0, 0.55, jog, 1.0);
    }
    d.items
}

/// The zones Narrow Gate shuts, the left ones of the screen first.
fn outer() -> Vec<CardRef> {
    let last = duel_core::state::MONSTER_ZONES - 1;
    let mut out: Vec<CardRef> = (0..2).flat_map(|p| [0, last].into_iter().flat_map(move |z| [CardRef::monster(p, z), CardRef::spell_trap(p, z)])).collect();
    out.sort_by(|a, b| cast::spot(*a).0.total_cmp(&cast::spot(*b).0));
    out
}

/// The Third Gate's marks by the human's GY: the first `lit` of `of` are
/// lit, the last of those `since` ms ago.
pub(in crate::scene::clash) fn marks(d: &mut Draw, font: &mut Font, lit: u32, of: u32, since: f32, a: f32) {
    let (x, y) = cast::spot(CardRef::new(HUMAN, Location::Grave, 0));
    for i in 0..of {
        let on = i < lit;
        let last = i + 1 == of;
        let l = if last { VOID } else { YOU };
        let u = if i + 1 == lit { since } else { f32::MAX };
        let at = d.px(v3(x + 0.66, y + (i as f32 - (of as f32 - 1.0) / 2.0) * 0.4, 0.03));
        let at = (at.0 / d.k, at.1 / d.k);
        let r = 17.0 * (1.0 + 0.5 * env(u, 0.0, 40.0, 60.0, 240.0));
        let on_screen = |d: &Draw, r: f32| hexagon(at.0, at.1, r, 1.0).map(|p| (p.0 * d.k, p.1 * d.k)).to_vec();
        let (inner, outer) = (on_screen(d, r), on_screen(d, r + 1.6));
        d.poly(&outer, if on { l.a } else { hex(0x4b6a76) }, a, Blend::Normal);
        d.poly(&inner, hex(0x020a10), a, Blend::Normal);
        if on {
            d.poly(&inner, l.a, 0.4 * a, Blend::Light);
        }
        let c = if on { WHITE } else { hex(0x5f7f8b) };
        let text = "I".repeat(i as usize + 1);
        let items = font.text_in(Face::Display, &text, 13.0 * d.k, at.0 * d.k, at.1 * d.k, Align::Center, [c[0], c[1], c[2], a]);
        d.items.extend(items);
    }
}

impl Draw<'_> {
    /// Lights running from `from` to `to`, each `dur` ms, setting off over
    /// `gap`.
    #[allow(clippy::too_many_arguments)]
    fn runs(&mut self, t: f32, from: Vec3, to: Vec3, l: Lights, n: u32, dur: f32, gap: f32, high: f32) {
        for i in 0..n {
            let st = rnd(43, i, 0) * gap;
            let k = seg(t, st, st + dur);
            if k <= 0.0 || k >= 1.0 {
                continue;
            }
            let e = in_out(k);
            let mut p = from + (to - from) * e;
            p.x += (rnd(43, i, 1) - 0.5) * 60.0 / PX * (1.0 - e);
            p.y += (rnd(43, i, 2) - 0.5) * 60.0 / PX * (1.0 - e);
            p.z += (e * PI).sin() * high / PX;
            self.dot(self.px(p), 9.0, if i % 3 == 0 { l.c } else { l.a }, 0.9);
        }
    }

    /// A round of the mat about `c`, `r` wide each way.
    fn disc_on(&mut self, c: Vec3, r: f32, col: Rgb, a: f32) {
        if r <= 0.0 {
            return;
        }
        let pts: Vec<P2> = arc(40, 0.0, TAU).skip(1).map(|(x, y)| self.px(c + v3(x * r / PX, y * r / PX, 0.0))).collect();
        self.poly(&pts, col, a, Blend::Normal);
    }

    /// The sign the first ones make on the mat before a stamping.
    pub(in crate::scene::clash) fn prelude(&mut self, p: &Prelude, t: f32) {
        let owner = p.medals().first().map_or(HUMAN, |m| m.owner);
        match p {
            Prelude::Chaos { .. } => {
                self.screen(NIGHT, 0.45 * env(t, 0.0, 260.0, 1250.0, 1650.0));
                self.halves(HALF[owner], t);
            }
            Prelude::Elements { lit, .. } => {
                let z = Prelude::lights(lit.len()) + 100.0;
                self.screen(NIGHT, 0.4 * env(t, 0.0, 260.0, z, z + 300.0));
                let at = corners(owner);
                // Round the outside.
                for (n, w) in [0, 4, 2, 3, 5, 1, 0].windows(2).enumerate() {
                    let on = [w[0], w[1]].into_iter().find(|i| lit.iter().position(|l| l == i).is_some_and(|k| t > Prelude::lights(k)));
                    let c = on.map_or(hex(0x35505c), |i| orb_lights(i).a);
                    let [p, q] = [w[0], w[1]].map(|i| self.px(mat(at[i].0, at[i].1, 2.0)));
                    self.solid(p, q, 3.0, c, 0.7 * env(t, 80.0 + n as f32 * 20.0, 320.0, z, z + 260.0));
                }
            }
        }
    }

    /// The light half and the dark one, turning into each other.
    fn halves(&mut self, y: f32, t: f32) {
        let a = env(t, 700.0, 780.0, 1250.0, 1600.0);
        if a <= 0.0 {
            return;
        }
        let r = 118.0 * out_back(seg(t, 720.0, 960.0));
        let q = t / 420.0;
        let mid = mat(0.0, y, 2.0);
        self.disc_on(mid, r, DEEP, 0.95 * a);
        let half: Vec<P2> = arc(24, q, q + PI).map(|(x, y)| self.px(mid + v3(x * r / PX, y * r / PX, 0.0))).collect();
        self.poly(&half, PALE, a, Blend::Normal);
        // Each swells into the other at one end.
        for (s, c, eye) in [(1.0, DEEP, PALE), (-1.0, PALE, DEEP)] {
            let at = mid + v3(q.cos() * r / 2.0 * s / PX, q.sin() * r / 2.0 * s / PX, 0.0);
            self.disc_on(at, r / 2.0, c, a);
            self.disc_on(at, r * 0.13, eye, a);
        }
        self.ring(mid.x, mid.y, r, el("light").a, 4.0, a);
        self.ring(mid.x, mid.y, r * 1.1, el("dark").a, 2.0, a);
    }

    /// The Clock's face over the whole mat, and its hands.
    fn dial(&mut self, t: f32, strikes: i32, stored: i32) {
        let a = env(t, 0.0, 260.0, 1250.0, 1700.0);
        let r = 232.0 * out_back(seg(t, 0.0, 320.0));
        self.disc_on(mat(0.0, 0.0, 2.0), r, hex(0x0c0006), 0.6 * a);
        for (k, c, w, al) in [(1.0, DIAL.a, 4.0, 1.0), (0.9, DIAL.b, 1.2, 0.7), (0.2, DIAL.a, 2.0, 1.0)] {
            self.ring(FIELD_X, 0.0, r * k, c, w, a * al);
        }
        let on = |q: f32, d: f32| mat(q.cos() * d, q.sin() * d, 3.0);
        for i in 0..60 {
            let (q, big) = (i as f32 / 60.0 * TAU - FRAC_PI_2, i % 5 == 0);
            let struck = big && i > 0 && i / 5 <= strikes;
            let (p, e) = (self.px(on(q, r * if big { 0.74 } else { 0.84 })), self.px(on(q, r * 0.88)));
            self.line(p, e, if big { 5.0 } else { 1.5 }, if struck { GOLD.a } else if big { WHITE } else { DIAL.a }, a * if big { 1.0 } else { 0.6 });
        }
        // What it kept, waiting on the dial.
        for i in 0..(stored / 100).clamp(0, 12) {
            let at = self.px(on(PI * 0.25 + i as f32 * 0.16, r * 0.6));
            self.dot(at, 26.0, BAD.a, a * (1.0 - seg(t, 900.0, 1050.0)));
        }
        let ticks: f32 = (0..4).map(|i| 300.0 + i as f32 * 130.0).map(|at| out_back(seg(t, at, at + 70.0))).sum();
        let hour = -FRAC_PI_2 + TAU * strikes as f32 / 144.0;
        let minute = (strikes + 1) as f32 / 12.0 * TAU - FRAC_PI_2 - (4.0 - ticks) * 0.13;
        for (q, long, wide, c, a) in [(hour, 104.0, 9.0, hex(0xffd0d8), env(t, 60.0, 260.0, 1200.0, 1500.0)), (minute, 176.0, 7.0, WHITE, env(t, 60.0, 260.0, LifeOwn::HAND.0, LifeOwn::HAND.0 + 60.0))] {
            let (s, c0) = q.sin_cos();
            let p = [(-30.0, 0.0), (0.0, wide), (long, 0.0), (0.0, -wide)].map(|(d, o)| self.px(mat(c0 * d - s * o, s * d + c0 * o, 8.0)));
            self.poly(&p, c, a, Blend::Normal);
            for i in 0..4 {
                self.solid(p[i], p[(i + 1) % 4], 2.0, BAD.a, a);
            }
        }
    }

    // ---- Summons

    /// Immortal Dark Magic's circle on `p`'s half, drawn round to `k`.
    fn magic_circle(&mut self, p: usize, k: f32, t: f32, a: f32) {
        const R: f32 = 205.0;
        if a <= 0.003 || k <= 0.0 {
            return;
        }
        let (l, y) = (el("dark"), 130.0 * side(p));
        let on = |x: f32, v: f32, r: f32| mat(x * r, y + v * r, 2.0);
        for (r, w, c) in [(R, 4.0, l.a), (R * 0.9, 1.4, l.b), (R * 0.52, 2.0, l.b)] {
            let pts: Vec<P2> = arc(48, -FRAC_PI_2, -FRAC_PI_2 + TAU * k).map(|(x, v)| self.px(on(x, v, r))).collect();
            for (w, a) in [(w * 3.0, a * 0.35), (w, a)] {
                self.stroke(&Stroke { pts: &pts, w: &|_| w, c, a, soft: false, blend: Blend::Light });
            }
        }
        // A star of two triangles.
        for o in [0.0, PI] {
            let c: Vec<P2> = (0..4).map(|i| (o - FRAC_PI_2 + i as f32 * TAU / 3.0 + t / 2600.0).sin_cos()).map(|(s, c)| self.px(on(c, s, R * 0.9))).collect();
            for (i, e) in c.windows(2).enumerate() {
                let part = (k * 4.0 - 1.0 - i as f32).clamp(0.0, 1.0);
                self.line(e[0], (lerp(e[0].0, e[1].0, part), lerp(e[0].1, e[1].1, part)), 2.4, l.a, a * part.min(0.01) * 100.0);
            }
        }
        for i in (0..36).filter(|&i| i as f32 / 36.0 <= k) {
            let q = i as f32 / 36.0 * TAU - t / 1900.0;
            let p = [0, if rnd(31, i, 0) > 0.5 { 3 } else { 1 }, 2].map(|j: i32| {
                let (s, c) = (q + (j & 1) as f32 * 0.05).sin_cos();
                self.px(on(c, s, R * (0.92 + 0.06 * (j >> 1) as f32)))
            });
            self.line(p[0], p[1], 1.4, l.c, 0.8 * a);
            self.line(p[1], p[2], 1.4, l.c, 0.8 * a);
        }
    }

    /// An ace's name is only just off the screen: the dark behind it goes.
    fn after_cut_in(&mut self, s: &Summon, ms: f32) {
        if s.ace.is_some_and(|a| a.cut_in) {
            self.screen(NIGHT, super::super::ace::DIM * (1.0 - seg(ms, 0.0, 300.0)));
        }
    }

    /// A Summon by a sigil with a way of its own.
    pub(in crate::scene::clash) fn summon_own(&mut self, s: &Summon, ms: f32) {
        use crate::fx::Arrive;
        self.after_cut_in(s, ms);
        let depth = match s.how {
            Arrive::Circle => env(ms, 0.0, 320.0, 1600.0, 2100.0),
            Arrive::Arch => env(ms, 0.0, 300.0, 1600.0, 2050.0),
            _ => env(ms, 0.0, 300.0, 1300.0, 1800.0),
        };
        self.screen(NIGHT, 0.55 * depth);
        for (i, c) in s.cards.iter().enumerate() {
            let t = s.motion(i, ms);
            if t < 0.0 {
                continue;
            }
            match s.how {
                Arrive::Circle => self.circled(c, t, i == 0),
                Arrive::Arch => self.walks_out(c, t),
                _ => self.dug_up(c, t),
            }
        }
    }

    /// Up through the middle of the circle, and to its zone.
    fn circled(&mut self, c: &Arrival, t: f32, first: bool) {
        let (l, p) = (el("dark"), c.at.player);
        let y = 80.0 * side(p);
        if first {
            self.magic_circle(p, seg(t, 60.0, 620.0), t, env(t, 60.0, 260.0, 1650.0, 2100.0));
            let mid = self.px(mat(0.0, 130.0 * side(p), 2.0));
            self.dot(mid, 260.0 * env(t, 700.0, 800.0, 1000.0, 1700.0), l.a, 0.7);
            // The light it comes up in.
            let (a, k) = (env(t, 740.0, 860.0, 1300.0, 1560.0), self.k);
            let foot = self.px(mat(0.0, y, 2.0));
            for (w, c, a) in [(78.0, l.a, 0.3 * a), (54.0, l.a, 0.4 * a), (20.0, l.c, 0.5 * a)] {
                let top = foot.1 - 520.0 * k;
                self.poly(&[(foot.0 - w * k, foot.1), (foot.0 - w * k * 0.7, top), (foot.0 + w * k * 0.7, top), (foot.0 + w * k, foot.1)], c, a, Blend::Light);
            }
        }
        if t > 760.0 {
            let k = out_cubic(seg(t, 760.0, 1180.0));
            let high = held_up(c.at, 130.0, 1.4, 1.5, c.face_down);
            let up = Pose { p: mat(0.0, y, lerp(-10.0, 130.0, k)), s: lerp(0.4, 1.5, k), ..high };
            let rest = lying(c.at, c.defense, c.face_down);
            let p = if t < 1380.0 { up } else { between(up, rest, in_cubic(seg(t, 1380.0, 1500.0)), 0.0) };
            self.card(self.near(c.at, c.card), p, (1.0 - seg(t, 780.0, 1100.0)).max(env(t, 1490.0, 1505.0, 1510.0, 1700.0)), 1.0 - seg(t, 1600.0, 2000.0), l.a);
        }
        self.motes(FIELD_X, y / PX, l, env(t, 640.0, 800.0, 1350.0, 1550.0), t);
        self.land(c.at, t - 1500.0, l, 1.5);
    }

    /// The card that follows, a page of light out of the circle.
    pub(in crate::scene::clash) fn page(&mut self, f: &crate::fx::Fetch, ms: f32) {
        let (l, p) = (el("dark"), f.medal.owner);
        let a = env(ms, 0.0, 120.0, f.flies(0), f.end());
        self.screen(NIGHT, 0.4 * a);
        self.magic_circle(p, 1.0, 2000.0 + ms, a);
        for (i, d) in f.cards.iter().enumerate() {
            let Some(at) = d.from.map(|g| g.at) else { continue };
            let slides = f.slides(i);
            if ms < slides || ms >= f.flies(i) {
                continue;
            }
            // (No smaller as it is taken over by its flight.)
            let s = (1.0 + 0.4 * (1.0 - in_out(seg(ms, f.flies(i) - 160.0, f.flies(i))))) * out_back(seg(ms, slides, slides + 200.0));
            let up = Pose { s, ..super::super::summon::posed(over_circle(at)) };
            self.card(self.near(at, d.card), up, 1.0 - seg(ms, slides + 20.0, slides + 240.0), 1.0, l.a);
        }
    }

    /// Out of an arch standing behind the zones.
    fn walks_out(&mut self, c: &Arrival, t: f32) {
        let (l, p) = (GATE, c.at.player);
        let extra = CardRef::new(p, Location::Extra, 0);
        self.zone_glow(extra, l, env(t, 0.0, 160.0, 500.0, 800.0), 0.0);
        self.seal(FIELD_X, 80.0 * side(p) / PX, 120.0 * out_cubic(seg(t, 260.0, 620.0)), l, env(t, 260.0, 460.0, 1500.0, 1800.0), t);
        let (cy, high) = arch(p);
        let (a, r) = (1.0 - seg(t, 1640.0, 1900.0), high * out_back(seg(t, 260.0, 640.0)));
        let mid = (self.px(v3(FIELD_X, 0.0, 0.0)).0, cy * self.k);
        // Where on the mat the arch stands over.
        let out = mat(0.0, if p == HUMAN { -10.0 } else { -300.0 }, 74.0);
        let e = cast::spot(extra);
        self.runs(t, v3(e.0, e.1, 0.05), out, l, 26, 420.0, 220.0, 40.0);
        if a > 0.0 && r > 0.0 {
            let k = self.k;
            let on = |r: f32, (c, s): P2| (mid.0 + c * r * 0.84 * k, mid.1 + s * r * k);
            let rim: Vec<P2> = arc(48, 0.0, TAU).skip(1).map(|q| on(r, q)).collect();
            self.poly(&rim, hex(0x0c001a), 0.94 * a, Blend::Normal);
            for i in 0..9 {
                let arm: Vec<P2> = (0..16)
                    .map(|j| j as f32 / 15.0)
                    .map(|u| {
                        let (s, c) = (i as f32 / 9.0 * TAU + u * 2.8 - t / 210.0).sin_cos();
                        on(r * u, (c, s))
                    })
                    .collect();
                let (c, w) = (if i % 3 == 0 { l.b } else if i % 2 == 1 { hex(0xff9a3b) } else { hex(0x3f8bff) }, 5.0 - (i % 3) as f32);
                self.stroke(&Stroke { pts: &arm, w: &|_| w, c, a: 0.75 * a, soft: false, blend: Blend::Light });
            }
            for (g, w, c) in [(1.0, 7.0, l.a), (1.09, 2.0, WHITE)] {
                let pts: Vec<P2> = arc(48, 0.0, TAU).map(|q| on(r * g, q)).collect();
                self.stroke(&Stroke { pts: &pts, w: &|_| w, c, a, soft: false, blend: Blend::Light });
            }
            self.dot(mid, r * 0.9, l.a, 0.5 * a);
        }
        if t > 840.0 {
            let from = Pose { p: out, rx: FACE * 1.3, ry: 0.0, rz: 0.0, s: 0.3 };
            let up = held_up(c.at, 170.0, 1.0, 1.75, c.face_down);
            let rest = lying(c.at, c.defense, c.face_down);
            let p = if t < 1430.0 { between(from, up, out_cubic(seg(t, 840.0, 1260.0)), 0.0) } else { between(up, rest, in_cubic(seg(t, 1430.0, 1560.0)), 0.0) };
            self.card(self.near(c.at, c.card), p, (1.0 - seg(t, 900.0, 1240.0)).max(env(t, 1550.0, 1565.0, 1575.0, 1800.0)), 1.0 - seg(t, 1700.0, 2050.0), l.a);
        }
        self.land(c.at, t - 1560.0, l, 1.7);
        if t >= 1560.0 {
            self.screen(WHITE, 0.25 * (1.0 - seg(t, 1560.0, 1780.0)));
        }
    }

    /// Pushed up out of the ground by bone hands.
    fn dug_up(&mut self, c: &Arrival, t: f32) {
        let l = GRAVE;
        let grave = cast::spot(CardRef::new(c.grave.unwrap_or(c.at.player), Location::Grave, 0));
        let (x, y) = cast::spot(c.at);
        self.hole(v3(grave.0, grave.1, 0.012), 70.0 * out_cubic(seg(t, 0.0, 260.0)) * (1.0 - in_cubic(seg(t, 700.0, 900.0))), l, 1.0, t);
        self.runs(t - 160.0, v3(grave.0, grave.1, 0.05), v3(x, y, 0.05), l, 34, 340.0, 260.0, 20.0);
        let a = env(t, 300.0, 420.0, 1350.0, 1700.0);
        self.cracks(x, y, 120.0 * out_cubic(seg(t, 320.0, 620.0)), l, a);
        let r = 66.0 * out_cubic(seg(t, 340.0, 640.0)) * (1.0 - in_cubic(seg(t, 1350.0, 1600.0)));
        self.disc_on(v3(x, y, 0.02), r, hex(0x04000c), 0.95 * a);
        self.ring(x, y, r, l.a, 4.0, a);
        self.arms(x, y, t, false);
        if t > 860.0 {
            let k = out_cubic(seg(t, 860.0, 1200.0));
            let mut up = held_up(c.at, lerp(-10.0, 78.0, k), 1.4, lerp(0.35, 1.2, k), c.face_down);
            up.rz = 0.06 * (t / 34.0).sin() * (1.0 - seg(t, 1150.0, 1270.0));
            let p = if t < 1270.0 { up } else { between(up, lying(c.at, c.defense, c.face_down), in_cubic(seg(t, 1270.0, 1380.0)), 0.0) };
            self.card(self.near(c.at, c.card), p, 0.0, 1.0 - seg(t, 1400.0, 1800.0), l.a);
            // Still in the dark.
            let [q0, q1, q2, q3] = p.corners(1.0).map(|v| self.px(v));
            self.poly(&[q0, q1, q3, q2], hex(0x1a0a30), 0.85 * (1.0 - seg(t, 900.0, 1250.0)), Blend::Normal);
        }
        self.arms(x, y, t, true);
        self.land(c.at, t - 1380.0, l, 1.2);
    }

    /// The arms round the hole at (`x`, `y`): those behind it, or before.
    fn arms(&mut self, x: f32, y: f32, t: f32, front: bool) {
        let k = self.k * if y < 0.0 { 0.75 } else { 1.0 };
        for i in 0..7 {
            let f = i as f32;
            let (s, c) = (f / 7.0 * TAU + 0.3).sin_cos();
            let up = out_back(seg(t, 520.0 + f * 50.0, 800.0 + f * 50.0)) * (1.0 - in_cubic(seg(t, 1300.0, 1520.0)));
            if (s > 0.0) != front || up <= 0.02 {
                continue;
            }
            let foot = self.px(v3(x + c * 62.0 / PX, y + s * 62.0 / PX, 0.0));
            let hand = (foot.0 + (c * 16.0 + (t / 130.0 + f * 2.0).sin() * 5.0) * k, foot.1 - 74.0 * up * k);
            let wide = k / self.k;
            for (col, w) in [(hex(0x1a0a30), 5.0), (hex(0xd8cfe8), 0.0)] {
                self.solid(foot, hand, (6.0 + w) * wide, col, 1.0);
                self.solid((foot.0 + 5.0 * k, foot.1), (hand.0 + 4.0 * k, hand.1), (3.0 + w) * wide, col, 1.0);
                for j in 0..5 {
                    let (su, cu) = ((j as f32 - 2.0) * 0.34 - c * 0.35).sin_cos();
                    let long = if j == 0 { 15.0 } else { 24.0 } * up * k;
                    let joint = (hand.0 + su * long * 0.6, hand.1 - cu * long * 0.6);
                    let tip = (joint.0 + su * long * 0.4 - c * 9.0 * k, joint.1 - cu * long * 0.3);
                    self.solid(hand, joint, (2.6 + w) * wide, col, 1.0);
                    self.solid(joint, tip, (2.6 + w) * wide, col, 1.0);
                }
            }
            self.dot(foot, 26.0, GRAVE.a, 0.5 * up);
        }
    }

    // ---- the rest

    /// Judged: a column of gold, and the card is stone, and crumbles.
    pub(in crate::scene::clash) fn verdict(&mut self, s: &Stamp, ms: f32) {
        let (hit, breaks, k) = (s.hit(), s.breaks(), self.k);
        self.screen(NIGHT, 0.72 * env(ms, 180.0, 560.0, 1500.0, 2100.0));
        if let Some(by) = s.by {
            self.zone_glow(by, GOLD, env(ms, 120.0, 260.0, 560.0, 860.0), 0.0);
        }
        let p = judged(s, ms);
        let at = self.px(p.p);
        let [q0, q1, q2, q3] = p.corners(1.0).map(|v| self.px(v));
        let (wide, foot) = ((q1.0 - q0.0).abs().max((q3.0 - q2.0).abs()) / 2.0, q2.1.max(q3.1));
        self.line((at.0, -20.0 * k), at, 3.0, GOLD.b, 0.5 * env(ms, 380.0, 700.0, 790.0, 810.0));
        let a = env(ms, hit - 20.0, hit + 10.0, 1150.0, 1500.0);
        let w = wide * 1.25 * (1.0 - 0.55 * seg(ms, 860.0, 1500.0));
        for (g, c, al) in [(1.5, GOLD.a, 0.3), (1.0, GOLD.a, 0.45), (0.45, WHITE, 0.6)] {
            let w = w * g;
            self.poly(&[(at.0 - w * 0.8, -20.0 * k), (at.0 + w * 0.8, -20.0 * k), (at.0 + w, foot), (at.0 - w, foot)], c, a * al, Blend::Light);
        }
        let face = self.near(s.at, s.card);
        match &s.wreck {
            Some(w) if ms >= breaks => {
                for i in 0..84u32 {
                    let (cx, cy) = ((i % 7) as f32, (i / 7) as f32);
                    let from = breaks + (1.0 - cy / 12.0) * 170.0 + rnd(3, i, 0) * 120.0;
                    let e = seg(ms, from, from + 480.0);
                    if e >= 1.0 {
                        continue;
                    }
                    let mut q = p;
                    q.p.x += (rnd(5, i, 0) - 0.3) * 54.0 / PX * e;
                    q.p.z -= 130.0 / PX * e * e;
                    let (u0, u1, v0, v1) = (cx / 7.0, (cx + 1.0) / 7.0, cy / 12.0, (cy + 1.0) / 12.0);
                    // (`piece` turns about its own middle: put that back.)
                    let mid = p.at((u0 + u1) / 2.0, (v0 + v1) / 2.0) - p.p;
                    q.p = q.p + mid;
                    let shown = self.piece(face.0, &[(u0, v0), (u1, v0), (u1, v1), (u0, v1)], q, 1.0 - e);
                    let g = (84.0 + 24.0 * rnd(4, i, 0)) / 255.0;
                    self.poly(&shown, [g, g + 0.016, g + 0.047], 0.72 * (1.0 - e), Blend::Normal);
                }
                self.to_pile(w, Pose { s: 0.4, ..p }, ms - breaks - 100.0 + crate::fx::Wreck::LEAVES, GRAVE);
            }
            wreck => {
                self.card(face, p, 0.7 * env(ms, hit - 5.0, hit, hit + 10.0, hit + 160.0), 0.8 * env(ms, 0.0, 200.0, hit - 20.0, hit + 20.0), GOLD.a);
                // To stone, from its top.
                let st = seg(ms, 860.0, 1220.0);
                let a = if wreck.is_some() { 1.0 } else { 1.0 - seg(ms, 1700.0, 2000.0) };
                let down = |v: f32| (self.px(p.at(0.0, v)), self.px(p.at(1.0, v)));
                let ((l0, r0), (l1, r1)) = (down(0.0), down(st));
                if st > 0.0 {
                    self.poly(&[l0, r0, r1, l1], hex(0x596069), 0.78 * a, Blend::Normal);
                }
                if st > 0.0 && st < 1.0 {
                    self.line(l1, r1, 3.0, GOLD.b, 0.9);
                }
            }
        }
        self.star(at, 260.0 * out_cubic(seg(ms, hit, hit + 100.0)), GOLD.a, if ms < hit { 0.0 } else { 1.0 - seg(ms, hit + 30.0, hit + 240.0) });
        self.burst((ms - hit) / 1000.0, &Burst { at: (at.0, at.1 + 60.0 * k), n: 50, speed: 520.0, dir: 0.0, spread: TAU, life: 0.6, size: 3.0, fall: 0.0, streaks: true, seed: 5 }, &[GOLD.a, WHITE]);
        if ms >= hit {
            self.screen(WHITE, 0.35 * (1.0 - seg(ms, hit, hit + 200.0)));
        }
    }

    /// Eye of the Typhoon's cloud over `p`'s half, `hole` wide at its
    /// middle.
    pub(in crate::scene::clash) fn storm(&mut self, p: usize, t: f32, hole: f32, a: f32) {
        if a <= 0.003 {
            return;
        }
        let (l, y) = (el("wind"), 120.0 * side(p));
        for i in 0..150u32 {
            let k = rnd(77, i, 0);
            let r = (46.0 + 330.0 * k).max(hole + 30.0 * rnd(77, i, 5));
            let q = rnd(77, i, 1) * TAU + t * (0.0062 - 0.0036 * k) + k * 3.0;
            let on = |q: f32| self.px(mat(q.cos() * r, y + q.sin() * r * 0.55, 70.0 + 60.0 * k));
            let (p, e) = (on(q), on(q - 0.2));
            if i % 3 == 0 {
                self.dot(p, 34.0, if i % 2 == 0 { hex(0x7fd8c0) } else { hex(0xd8fff0) }, a * 0.5);
            } else {
                self.solid(p, e, 2.4, if i % 2 == 0 { l.c } else { l.a }, a * 0.8);
            }
        }
    }

    /// The storm still, and its eye: the face-down monsters turn clear.
    pub(in crate::scene::clash) fn eye(&mut self, e: &Eye, t: f32) {
        self.screen(NIGHT, 0.4 * env(t, 0.0, 160.0, 1550.0, Eye::END));
        let l = el("wind");
        let see = env(t, Eye::CLEAR.0, Eye::CLEAR.0 + 200.0, Eye::CLEAR.1 - 200.0, Eye::CLEAR.1);
        for &(r, card) in &e.on {
            let mut p = lying(r, true, false);
            if e.seen && see > 0.0 {
                p.p.z += 3.0 / PX;
                let q = p.corners(1.0);
                let uv = [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)];
                let tex = self.face(r, card, None).0;
                self.items.push(DrawItem::Quad { corners: [0, 1, 2, 3].map(|i| (q[i], uv[i])), tex, alpha: 0.88 * see });
                // A line of light looking it over.
                let v = (t / 600.0).fract();
                let (a, b) = (self.px(p.at(0.0, v)), self.px(p.at(1.0, v)));
                self.line(a, b, 2.0, l.b, 0.5 * see);
            }
            let (x, y) = cast::spot(r);
            self.trace((x - FIELD_X) * PX, y * PX, 88.0, PI / 6.0, seg(t, Eye::CLEAR.0, Eye::CLEAR.0 + 220.0), l.a, 2.4, see);
        }
        let hole = 40.0 + 330.0 * out_cubic(seg(t, Eye::PARTS.0, Eye::PARTS.1));
        let a = lerp(0.5, 0.13, seg(t, Eye::PARTS.0, Eye::PARTS.1)) * env(t, 0.0, 120.0, 1550.0, Eye::END - 40.0);
        self.storm(1 - e.medal.owner, t, hole, a);
    }

    /// The gate over a GY, and what the count banishes falling into it.
    pub(in crate::scene::clash) fn count(&mut self, c: &Count, ms: f32) {
        for (i, x) in c.cards.iter().enumerate().filter(|&(i, _)| c.third(i)) {
            let u = ms - c.at(i);
            let pile = CardRef::new(x.player, Location::Grave, 0);
            let mut p = lying(pile, false, false);
            p.p.z += 6.0 / PX;
            let r = 88.0 * out_back(seg(u, 0.0, Count::FALLS.0)) * (1.0 - in_cubic(seg(u, 620.0, 860.0)));
            if u > 0.0 {
                self.hole(v3(p.p.x, p.p.y, 0.03), r, VOID, 1.0, ms * 1.4);
            }
            if u < Count::FALLS.1 {
                // It lifts as the gate opens under it.
                p.p.z += 70.0 / PX * out_cubic(seg(u, 0.0, Count::FALLS.0));
                let f = in_cubic(seg(u, Count::FALLS.0, Count::FALLS.1));
                p.p.z = lerp(p.p.z, 6.0 / PX, f);
                p.rz += seg(u, Count::FALLS.0, Count::FALLS.1) * 5.0;
                p.s = 1.0 - 0.95 * f;
                self.card(self.face(pile, x.card, None), p, 0.8 * env(u, Count::FALLS.0 - 20.0, Count::FALLS.0, Count::FALLS.0 + 20.0, Count::FALLS.0 + 160.0), seg(u, 0.0, 200.0), WHITE);
            }
        }
    }

    /// The shutters come down, two by two, and lock.
    pub(in crate::scene::clash) fn shuts(&mut self, t: f32) {
        self.screen(NIGHT, 0.35 * env(t, 0.0, 240.0, 1100.0, 1600.0));
        for (i, r) in outer().into_iter().enumerate() {
            let h = SigilCue::SHUTS[usize::from(i > 3)];
            let k = in_cubic(seg(t, h - 220.0, h));
            self.shutter(r, k, seg(t, h - 220.0, h - 150.0), lerp(1.0, 0.55, seg(t, 1250.0, 1700.0)), 0.0, out_back(seg(t, 1000.0, 1150.0)));
            let (x, y) = cast::spot(r);
            let at = self.px(v3(x, y + 0.2, 0.05));
            self.burst((t - h) / 1000.0, &Burst { at, n: 18, speed: 240.0, dir: 0.0, spread: TAU, life: 0.45, size: 2.2, fall: 300.0, streaks: true, seed: 80 + i as u32 }, &[BAD.a, GOLD.a, WHITE]);
        }
    }

    /// An iron shutter over zone `r`, `k` of the way down.
    fn shutter(&mut self, r: CardRef, k: f32, a: f32, lit: f32, jog: f32, lock: f32) {
        if k <= 0.0 || a <= 0.0 {
            return;
        }
        let (x, y) = cast::spot(r);
        let (z, a) = ((1.0 - k) * 190.0 / PX + 0.004, a * lit);
        let at = |d: &Self, u: f32, v: f32| d.px(v3(x + (u + jog) / PX, y + v / PX, z));
        const W: f32 = 46.0;
        const H: f32 = 60.0;
        let row = |d: &Self, v0: f32, v1: f32| [at(d, -W, v0), at(d, W, v0), at(d, W, v1), at(d, -W, v1)];
        let whole = row(self, -H, H);
        self.poly(&whole, hex(0x0a060a), 0.82 * a, Blend::Normal);
        for n in 0..6 {
            let v = -H + n as f32 * 20.0;
            let slat = row(self, v + 2.0, v + 16.0);
            self.poly(&slat, if n % 2 == 1 { hex(0x3a2a30) } else { hex(0x46343a) }, a, Blend::Normal);
            self.solid(slat[0], slat[1], 1.0, hex(0xffaab4), 0.5 * a);
        }
        for i in 0..4 {
            self.solid(whole[i], whole[(i + 1) % 4], 2.4, BAD.a, a);
        }
        if lock <= 0.0 {
            return;
        }
        let (c, s, a) = (at(self, 0.0, 0.0), lock * self.k, (lit + 0.2).min(1.0));
        for (r, col) in [(18.5, BAD.a), (16.0, hex(0x1a0008))] {
            self.poly(&hexagon(c.0, c.1, r * s, 1.0), col, a, Blend::Normal);
        }
        let pink = hex(0xffb0bb);
        let hoop: Vec<P2> = arc(10, PI, TAU).map(|(u, v)| (c.0 + u * 4.2 * s, c.1 - 2.5 * s + v * 5.0 * s)).collect();
        self.stroke(&Stroke { pts: &hoop, w: &|_| 2.0 * lock, c: pink, a, soft: false, blend: Blend::Normal });
        self.poly(&[(c.0 - 6.5 * s, c.1 - 2.5 * s), (c.0 + 6.5 * s, c.1 - 2.5 * s), (c.0 + 6.5 * s, c.1 + 7.5 * s), (c.0 - 6.5 * s, c.1 + 7.5 * s)], pink, a, Blend::Normal);
    }
}

/// Where a card out of the circle hangs, the `at.idx`th of them, and flies
/// to the hand from.
pub fn over_circle(at: CardRef) -> crate::scene::layout::Placement {
    crate::scene::layout::Placement { pos: mat(112.0 * at.idx as f32, 130.0 * side(at.player), 150.0), rot: v3(FACE, 0.0, 0.0), roll: 0.0, face_down: false }
}

impl Medals<'_, '_> {
    /// The `i`th icon alone, `size` wide, turned.
    fn plain(&mut self, i: usize, (x, y): P2, size: f32, turn: f32, a: f32) {
        let Some(icon) = self.icons.get(i).copied().flatten().filter(|_| a > 0.003) else { return };
        let (w, h) = if icon.aspect >= 1.0 { (size, size / icon.aspect) } else { (size * icon.aspect, size) };
        let (s, c) = turn.sin_cos();
        let verts = [(-0.5, -0.5), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)].map(|(u, v): P2| {
            let p = self.on((x + u * w * c - v * h * s, y + u * w * s + v * h * c));
            (self.d.cam.clip_screen(p.0, p.1), [u + 0.5, v + 0.5])
        });
        self.d.items.push(DrawItem::Poly { verts: verts.to_vec(), tex: Some(icon.color), tint: [1.0, 1.0, 1.0, a.min(1.0)], blend: Blend::Normal });
    }

    /// Where the numbers by `p`'s LP are.
    fn by_lp(&self, p: usize) -> P2 {
        (self.plate(p).0, if p == HUMAN { self.plates[p][1] - 40.0 } else { self.plates[p][3] + 40.0 })
    }

    /// A star and sparks where something hits `at`.
    #[allow(clippy::too_many_arguments)]
    fn hits(&mut self, u: f32, at: P2, r: f32, l: Lights, n: u32, speed: f32) {
        if u < 0.0 {
            return;
        }
        let at = self.on(at);
        self.d.star(at, r * out_cubic(seg(u, 0.0, 95.0)), l.a, 1.0 - seg(u, 30.0, 230.0));
        self.d.burst(u / 1000.0, &Burst { at, n, speed, dir: 0.0, spread: TAU, life: 0.6, size: 3.0, fall: 0.0, streaks: true, seed: 6 }, &[l.a, WHITE, l.b]);
    }

    /// A ball of light from `a` to `b`, `e` of the way.
    fn thrown(&mut self, a: P2, b: P2, e: f32, r: f32, l: Lights, high: f32) {
        if e <= 0.0 || e >= 1.0 {
            return;
        }
        let e = in_cubic(e) * 0.8 + e * 0.2;
        for j in (0..10).rev() {
            let (q, f) = ((e - j as f32 * 0.025).max(0.0), 1.0 - j as f32 / 11.0);
            let p = self.on((lerp(a.0, b.0, q), lerp(a.1, b.1, q) - (q * PI).sin() * high));
            self.d.flame(p, r * f, l.a, 0.8 * f);
            if j < 4 {
                self.d.dot(p, r * 0.6 * f, if j < 2 { WHITE } else { l.b }, 0.8 * f);
            }
        }
    }

    // ---- LP

    /// Rebirth, over everything.
    pub(super) fn reborn(&mut self, life: &Life, sacred: bool, t: f32) {
        const AT: f32 = LifeOwn::REBORN;
        let p = life.who.first().map_or(HUMAN, |c| c.player);
        self.d.screen(NIGHT, (0.82 * env(t, 0.0, 440.0, AT - 50.0, AT + 60.0)).max(0.3 * env(t, AT, AT + 60.0, 2700.0, 3300.0)));
        if t >= AT {
            self.d.screen(WHITE, 0.55 * (1.0 - seg(t, AT, AT + 260.0)));
        }
        let (cx, cy) = (self.mid, if p == HUMAN { 505.0 } else { 330.0 });
        let (k, a) = (out_back(seg(t, AT, AT + 450.0)), env(t, AT, AT + 60.0, 2750.0, 3250.0));
        if a > 0.0 {
            if sacred {
                self.wings((cx, cy - 70.0), 1.22, k, 0.7 * a, t);
            }
            self.wings((cx, cy), 1.0, k, a, t);
            self.dot((cx, cy - 10.0), 210.0 * k, FIRE.a, a);
            self.dot((cx, cy - 10.0), 100.0 * k, FIRE.b, a);
            // Embers off them.
            for i in 0..80u32 {
                let u = (t - AT) / 1000.0 - i as f32 / 80.0 * 0.9;
                let lives = 0.6 + 0.4 * rnd(400, i, 0);
                if u > 0.0 && u < lives {
                    let x = cx + (rnd(400, i, 1) - 0.5) * 760.0 * k + (rnd(400, i, 2) - 0.5) * 90.0 * u;
                    let y = cy + 20.0 + (rnd(400, i, 3) - 0.5) * 60.0 - 110.0 * u - 95.0 * u * u;
                    self.dot((x, y), 11.0 * (1.0 - u / lives), [FIRE.a, FIRE.b, EMBER][i as usize % 3], a * (1.0 - u / lives));
                }
            }
        }
        // The feather, down from the top of the screen.
        let f = seg(t, 500.0, AT - 20.0);
        if f > 0.0 && f < 1.0 {
            let sway = (f * PI * 3.2).sin();
            let (x, y) = (cx + sway * 120.0 * (1.0 - f * 0.8), lerp(-60.0, cy - 10.0, f) + sway.abs() * 14.0);
            self.dot((x, y), 130.0, FIRE.a, 0.75);
            self.dot((x, y), 60.0, FIRE.b, 0.6);
            self.plain(1, (x, y), 92.0, sway * 0.5, seg(f, 0.0, 0.1));
        }
        if t > AT {
            self.medal(0, (cx, cy - 20.0), 74.0 * out_back(seg(t, AT, AT + 250.0)), Look { el: Some(FIRE), a: 1.0 - seg(t, 2900.0, 3200.0), white: 1.0 - seg(t, AT, 2200.0), glow: 1.0, ..LOOK });
        }
        self.pulse(t - AT, (cx, cy - 20.0), 90.0, FIRE);
        self.name((cx, cy + 82.0), env(t, 2050.0, 2200.0, 2800.0, 3000.0));
        let at = self.by_lp(p);
        self.figure("0", at, 60.0, LOST, env(t, 40.0, 120.0, AT - 200.0, AT - 20.0), t - 40.0);
        let to = self.plate(p);
        for i in 0..40u32 {
            let st = AT + 60.0 + rnd(9, i, 0) * 380.0;
            let k = seg(t, st, st + 420.0);
            if k > 0.0 && k < 1.0 {
                let e = in_out(k);
                let from = (cx + (rnd(9, i, 1) - 0.5) * 300.0, cy - 35.0);
                self.dot((lerp(from.0, to.0 + (rnd(9, i, 2) - 0.5) * 200.0, e), lerp(from.1, to.1, e) - (k * PI).sin() * 60.0), 15.0, if i % 3 == 0 { WHITE } else { FIRE.b }, 0.9);
            }
        }
        self.dot(to, 240.0, FIRE.a, 0.5 * env(t, 2150.0, 2350.0, 2800.0, 3300.0));
    }

    /// A pair of wings: an arm that rises out and curls over, feathers
    /// hanging from it, the longest at the tip.
    fn wings(&mut self, (cx, cy): P2, size: f32, k: f32, a: f32, t: f32) {
        let s = size * k;
        for way in [-1.0, 1.0] {
            for i in (0..14).rev() {
                let u = i as f32 / 13.0;
                let flap = 0.1 * (t / 150.0 + u * 1.6).sin() - 0.5 * (1.0 - k);
                let b = (cx + way * (22.0 + 300.0 * u) * s, cy - (170.0 * (u * 2.1).sin() - 10.0) * s);
                let (sin, cos) = (lerp(1.45, -0.42, u.powf(1.25)) + flap).sin_cos();
                let (long, wide) = ((90.0 + 175.0 * u.powf(0.8)) * s, (17.0 + 7.0 * u) * size);
                let on = |along: f32, out: f32| (b.0 + cos * way * long * along - sin * wide * out, b.1 + sin * long * along + cos * way * wide * out);
                for (e, m, c) in [(1.0, 1.0, hex(0xb3200a)), (0.78, 0.93, FIRE.a), (0.42, 0.8, FIRE.b)] {
                    self.fill(&[on(0.0, 0.0), on(0.35, e), on(0.8 * m, 0.7 * e), on(m, 0.0), on(0.7 * m, -0.8 * e)], c, a, Blend::Normal);
                }
                self.path(&[on(0.0, 0.0), on(0.9, 0.0)], 1.4, WHITE, 0.5 * a, Blend::Light);
                self.dot(on(1.0, 0.0), 26.0 * size, FIRE.a, 0.45 * a);
            }
        }
    }

    /// LP changing in the way of its own `own`, over the HUD.
    pub(super) fn own_life(&mut self, life: &Life, own: &LifeOwn, t: f32) {
        let Some(&c) = life.who.first() else { return };
        match own {
            LifeOwn::Clock { .. } => self.strikes(&c, t),
            LifeOwn::Crown { from } => self.crowned(&c, *from, t),
            LifeOwn::Turned { .. } => self.turns_over(life, &c, t),
            LifeOwn::Rebirth { .. } | LifeOwn::Reflect { .. } => {}
        }
    }

    /// The Clock's medal and number, and its hand flying off.
    fn strikes(&mut self, c: &LpChange, t: f32) {
        let mid = self.over((FIELD_X, 0.0), 10.0);
        let (leaves, hits) = LifeOwn::HAND;
        self.medal(0, mid, 34.0, Look { el: Some(BAD), a: env(t, 60.0, 260.0, 1250.0, 1600.0), white: env(t, 800.0, 830.0, 850.0, 1000.0), ..LOOK });
        self.figure(&(c.from - c.to).to_string(), (mid.0, mid.1 + 74.0), 50.0, GOLD.a, env(t, 700.0, 800.0, 1000.0, 1150.0), t - 700.0);
        self.name((mid.0, mid.1 + 128.0), env(t, 260.0, 380.0, 1000.0, 1150.0));
        let to = self.plate(c.player);
        let k = in_cubic(seg(t, leaves, hits));
        if k > 0.0 && k < 1.0 {
            let (x, y) = (lerp(mid.0, to.0, k), lerp(mid.1, to.1, k));
            let (s, co) = (to.1 - mid.1).atan2(to.0 - mid.0).sin_cos();
            for i in 0..8 {
                let i = i as f32;
                self.dot((x - co * i * 22.0, y - s * i * 22.0), 34.0 - i * 3.0, BAD.a, 1.0 - i / 8.0);
            }
            self.fill(&[(x + co * 60.0, y + s * 60.0), (x - s * 9.0, y + co * 9.0), (x - co * 40.0, y - s * 40.0), (x + s * 9.0, y - co * 9.0)], WHITE, 1.0, Blend::Normal);
        }
        self.hits(t - hits, to, 150.0, BAD, 40, 420.0);
    }

    /// Its embers climb, close into a crown, and that comes down.
    fn crowned(&mut self, c: &LpChange, from: CardRef, t: f32) {
        let (closes, leaves, hits) = LifeOwn::CROWN;
        let s = self.over(cast::spot(from), 10.0);
        let top = (self.mid, if c.player == HUMAN { 400.0 } else { 268.0 });
        let to = self.plate(c.player);
        for i in 0..60u32 {
            let st = 20.0 + rnd(12, i, 0) * 330.0;
            let a = seg(t, st, st + 60.0) * (1.0 - seg(t, leaves - 20.0, leaves + 50.0));
            if a <= 0.0 {
                continue;
            }
            let u = in_out(seg(t, st, st + 460.0));
            let (sin, cos) = (i as f32 / 60.0 * TAU + t / 300.0).sin_cos();
            // Five teeth round the rim.
            let peak = 34.0 * (1.0 - ((i % 12) as f32 / 12.0 - 0.5).abs() * 2.0);
            let at = (top.0 + cos * 82.0, top.1 + sin * 20.0 - peak - (i % 3) as f32 * 7.0);
            let x = lerp(s.0 + (rnd(12, i, 1) - 0.5) * 70.0, at.0, u);
            let y = lerp(s.1 + (rnd(12, i, 2) - 0.5) * 90.0, at.1, u) - (u * PI).sin() * 40.0;
            self.dot((x, y), 13.0, if i % 3 == 0 { FIRE.b } else { FIRE.a }, a);
        }
        let form = seg(t, closes, closes + 140.0);
        self.dot(top, 150.0 * form, FIRE.a, 0.6 * (1.0 - seg(t, leaves - 20.0, leaves + 50.0)));
        let k = in_cubic(seg(t, leaves, hits));
        let on = |q: f32| (lerp(top.0, to.0, q), lerp(top.1, to.1, q) - (q * PI).sin() * 90.0);
        if k > 0.0 && k < 1.0 {
            for i in 0..14 {
                let f = i as f32;
                self.dot(on((k - f * 0.02).max(0.0)), 70.0 - f * 4.0, if i % 2 == 1 { EMBER } else { FIRE.a }, 0.8 * (1.0 - f / 14.0));
            }
        }
        if form > 0.0 && k < 1.0 {
            self.medal(0, on(k), 58.0 * out_back(form), Look { el: Some(FIRE), white: 1.0 - seg(t, closes + 40.0, closes + 240.0), glow: 1.0, turn: (k * TAU).cos(), ..LOOK });
        }
        self.name((top.0, top.1 + 82.0), env(t, closes + 60.0, closes + 140.0, leaves - 20.0, leaves + 60.0));
        self.hits(t - hits, to, 230.0, FIRE, 60, 540.0);
        let at = self.on(to);
        self.d.burst((t - hits) / 1000.0, &Burst { at, n: 50, speed: 280.0, dir: 0.0, spread: TAU, life: 0.75, size: 5.0, fall: -180.0, streaks: false, seed: 61 }, &[FIRE.a, FIRE.b, EMBER]);
    }

    /// The medal in the way flips as each ball goes through it: red in,
    /// green out, or the other way.
    fn turns_over(&mut self, life: &Life, c: &LpChange, t: f32) {
        const THROUGH: f32 = LifeOwn::THROUGH;
        let p = c.player;
        let to = self.plate(p);
        let from = life.by.or(None).map_or_else(
            || life.sigil.as_ref().map_or_else(|| self.over((FIELD_X, 0.0), 20.0), |m| self.plate(m.owner)),
            |r| self.over(cast::spot(r), 20.0),
        );
        let m = if p == HUMAN { (450.0, 440.0) } else { (890.0, 330.0) };
        let (into, out, good) = if life.burn { (LIFE, FIRE, false) } else { (FIRE, LIFE, true) };
        let kf = seg(t, THROUGH - 40.0, 980.0);
        for i in 0..3 {
            let f = i as f32;
            let h = THROUGH + f * 110.0;
            self.thrown(from, m, seg(t, h - 360.0, h), 28.0, into, 40.0);
            let end = (to.0 - 50.0 + f * 50.0, to.1);
            self.thrown(m, end, seg(t, h + 10.0, h + 340.0), 28.0, out, 40.0);
            if good {
                let at = self.on(end);
                self.d.burst((t - h - 340.0) / 1000.0, &Burst { at, n: 18, speed: 160.0, dir: 0.0, spread: TAU, life: 0.55, size: 3.0, fall: -140.0, streaks: false, seed: 20 + i as u32 }, &[LIFE.a, LIFE.b]);
            } else {
                self.hits(t - h - 340.0, end, 90.0, FIRE, 18, 300.0);
            }
        }
        let crack = f32::from(self.s.medals[0].cursed);
        let size = 58.0 * out_back(seg(t, 60.0, 280.0)) * (1.0 - in_cubic(seg(t, 1250.0, 1420.0)));
        self.medal(0, m, size, Look { el: Some(if kf < 0.5 { into } else { out }), turn: (kf * PI * 3.0).cos(), white: 0.5 * env(t, THROUGH - 40.0, THROUGH + 20.0, 900.0, 1050.0), glow: 1.0, crack, ..LOOK });
        self.name((m.0, m.1 + 84.0), env(t, 240.0, 340.0, 1150.0, 1300.0));
        // Its sign turns over in front of you.
        let v = (c.to - c.from).abs();
        let (minus, plus) = ((format!("-{v}"), LOST), (format!("+{v}"), LIFE.a));
        let (was, is) = if good { (minus, plus) } else { (plus, minus) };
        let at = (m.0 + 124.0, m.1 - 44.0);
        self.figure(&was.0, at, 44.0, was.1, env(t, 380.0, 460.0, 740.0, 780.0), t - 380.0);
        self.figure(&is.0, at, 44.0, is.1, env(t, 780.0, 810.0, 1000.0, 1080.0), t - 780.0);
        self.dot(to, 220.0, out.a, 0.4 * env(t, 980.0, 1100.0, 1300.0, 1700.0));
    }

    /// Retribution Ward: the slice swings round its medal, now `at`, and
    /// goes back. `h`: when the hit landed.
    pub(super) fn sent_back(&mut self, back: &LpChange, at: P2, t: f32, h: f32) {
        let (u, lands) = (t - h, LifeOwn::REFLECTS);
        let q = seg(u, 40.0, 310.0);
        if q > 0.0 && q < 1.0 {
            for i in 0..9 {
                let f = i as f32;
                let k = (q - f * 0.03).max(0.0);
                let ((s, c), r) = ((PI * 0.8 + k * TAU * 0.9).sin_cos(), 74.0 * (1.0 - 0.4 * k));
                self.dot((at.0 + c * r, at.1 + s * r), 26.0 - f * 2.0, if i > 0 { CYAN } else { WHITE }, 1.0 - f / 10.0);
            }
        }
        let to = self.plate(back.player);
        self.thrown(at, to, seg(u, 300.0, lands), 36.0, YOU, 90.0);
        self.hits(u - lands, to, 120.0, YOU, 34, 380.0);
    }

    // ---- what stands in the way

    /// The doll hops in, is hit instead (at `h`), and bursts into straw.
    pub(super) fn doll(&mut self, b: &crate::fx::Blocked, i: usize, at: P2, t: f32, h: f32) {
        let u = t - h;
        let straw = [hex(0xe8c46a), hex(0xc99a3e), hex(0xfff0c0)];
        if u > -400.0 && u < 6.0 {
            let k = seg(u, -240.0, -30.0);
            let hop = if u > -260.0 { (k * PI * 1.5).cos().abs() * (1.0 - k) } else { 0.0 };
            let y = lerp(at.1 - 260.0, at.1, in_cubic(seg(u, -400.0, -260.0))) - 50.0 * hop;
            self.dot((at.0, at.1 + 60.0), 70.0, hex(0xe0a04a), 0.4);
            self.plain(i, (at.0, y), 150.0, 0.06 * (t / 40.0).sin(), seg(u, -400.0, -350.0));
        }
        let mid = self.on(at);
        if u >= 0.0 {
            self.d.star(mid, 180.0 * out_cubic(seg(u, 0.0, 80.0)), hex(0xffd9a0), 1.0 - seg(u, 20.0, 200.0));
        }
        for (n, fall, speed) in [(46, 420.0, 420.0), (26, 260.0, 240.0)] {
            self.d.burst(u / 1000.0, &Burst { at: mid, n, speed, dir: 0.0, spread: TAU, life: 0.8, size: 4.2, fall, streaks: true, seed: n }, &straw);
        }
        let to = self.by_lp(b.player);
        self.figure("0", to, 60.0, CYAN, env(u, 60.0, 140.0, 560.0, 800.0), u - 60.0);
        let m = &self.s.medals[i];
        self.tag(&m.name.to_uppercase(), (at.0, at.1 + 96.0), tone(m), env(u, 80.0, 180.0, 560.0, 760.0), 13.0);
    }

    // ---- the rest

    /// The orbs before a stamping.
    pub(super) fn first(&mut self, imp: &Imprint, p: &Prelude, t: f32) {
        match p {
            Prelude::Chaos { medals, on } => {
                let y = HALF[medals[0].owner];
                let orbs = [el("light"), el("dark")];
                let k = seg(t, 40.0, Prelude::CLOSES);
                let spin = |k: f32, o: f32| ((o + k * k * 13.0).cos() * 250.0 * (1.0 - in_cubic(k)), (o + k * k * 13.0).sin() * 250.0 * (1.0 - in_cubic(k)) * 0.55);
                let place = |m: &Self, (x, v): P2| m.over((FIELD_X + x / PX, (y + v) / PX), 60.0);
                if k < 1.0 {
                    for (i, l) in orbs.into_iter().enumerate() {
                        let o = i as f32 * PI;
                        for j in 1..12 {
                            let at = place(self, spin((k - j as f32 * 0.012).max(0.0), o));
                            self.dot(at, 40.0 - j as f32 * 3.0, l.a, 0.6 * (1.0 - j as f32 / 12.0));
                        }
                        let at = place(self, spin(k, o));
                        self.medal(i, at, 40.0 * out_back(seg(t, 0.0, 200.0)), Look { el: Some(l), ..LOOK });
                    }
                    return;
                }
                let mid = place(self, (0.0, 0.0));
                let mid = (mid.0, mid.1 - 20.0 * out_cubic(seg(t, Prelude::CLOSES, 1000.0)));
                for (n, &(r, dark)) in on.iter().enumerate() {
                    let to = self.over(cast::spot(r), 10.0);
                    let l = orbs[usize::from(dark)];
                    for i in 0..14u32 {
                        let st = Prelude::CLOSES + 140.0 + rnd(43 + n as u32, i, 0) * 130.0;
                        let e = seg(t, st, st + 260.0);
                        if e > 0.0 && e < 1.0 {
                            let e = in_out(e);
                            self.dot((lerp(mid.0, to.0, e), lerp(mid.1, to.1, e) - (e * PI).sin() * 30.0), 12.0, if i % 3 == 0 { WHITE } else { l.a }, 0.9);
                        }
                    }
                }
                let both = Lights { a: hex(0xd9a6ff), b: hex(0xfff3b0), c: WHITE };
                self.medal(2, mid, 58.0, Look { el: Some(both), a: 1.0 - seg(t, 1250.0, 1500.0), white: 1.0 - seg(t, Prelude::CLOSES, 980.0), glow: 1.0, ..LOOK });
            }
            Prelude::Elements { medals, lit } => {
                let owner = medals[0].owner;
                let (from, z) = (self.plate(owner), Prelude::lights(lit.len()) + 100.0);
                let mine: Vec<CardRef> = imp.on.iter().filter(|s| s.medals.iter().any(|m| m.is(Own::Elements))).map(|s| s.change.body.at).collect();
                for (i, (x, y)) in corners(owner).into_iter().enumerate() {
                    let (l, f) = (orb_lights(i), i as f32 * 40.0);
                    let n = lit.iter().position(|&j| j == i).map(|n| t - Prelude::lights(n));
                    let to = self.over((FIELD_X + x / PX, y / PX), 40.0);
                    let e = out_back(seg(t, f, f + 300.0));
                    let at = (lerp(from.0, to.0, e), lerp(from.1, to.1, e));
                    let dull = 1.0 - n.map_or(0.0, |u| seg(u, 0.0, 60.0));
                    self.medal(i, at, 32.0, Look { el: Some(l), a: seg(t, f, f + 60.0) * (1.0 - seg(t, z, z + 260.0)), dull, white: n.map_or(0.0, |u| env(u, -10.0, 20.0, 30.0, 220.0)), ..LOOK });
                    let Some(u) = n else { continue };
                    self.pulse(u, at, 32.0, l);
                    for &r in &mine {
                        let to = self.over(cast::spot(r), 10.0);
                        let (k, a) = (seg(u, 0.0, 70.0), 1.0 - seg(u, 100.0, 220.0));
                        if k > 0.0 {
                            let end = (lerp(at.0, to.0, k), lerp(at.1, to.1, k));
                            self.path(&[at, end], 7.0, l.a, 0.35 * a, Blend::Light);
                            self.path(&[at, end], 2.2, l.a, a, Blend::Normal);
                        }
                    }
                }
            }
        }
    }

    /// The medal over a Summon in its own way.
    pub(super) fn summons(&mut self, s: &Summon, ms: f32) {
        use crate::fx::Arrive;
        let owner = self.s.medals[0].owner;
        let mid = self.mid;
        match s.how {
            Arrive::Circle => {
                let y = if owner == HUMAN { lerp(300.0, 210.0, out_cubic(seg(ms, 760.0, 1180.0))) } else { 470.0 };
                let a = env(ms, 120.0, 260.0, 1500.0, 1750.0);
                self.medal(0, (mid, y), 40.0, Look { el: Some(el("dark")), a, white: env(ms, 740.0, 770.0, 780.0, 960.0), ..LOOK });
                self.name((mid, y + 62.0), a);
            }
            Arrive::Arch => {
                let (cy, high) = arch(owner);
                let (a, r) = (1.0 - seg(ms, 1640.0, 1900.0), high * 1.09 * out_back(seg(ms, 260.0, 640.0)));
                for i in 0..6 {
                    let (s, c) = (i as f32 / 6.0 * TAU - FRAC_PI_2).sin_cos();
                    let size = if i == 0 { 30.0 } else { 10.0 } * seg(r, 0.0, 40.0);
                    self.medal(0, (mid + c * r * 0.84, cy + s * r), size, Look { el: Some(GATE), a, ..LOOK });
                }
                self.name((mid, cy + high + 34.0), env(ms, 480.0, 600.0, 1300.0, 1420.0));
            }
            _ => {
                let y = if owner == HUMAN { 270.0 } else { 470.0 };
                let a = env(ms, 100.0, 260.0, 1000.0, 1250.0);
                self.medal(0, (mid, y), 40.0, Look { el: Some(GRAVE), a, ..LOOK });
                self.name((mid, y + 62.0), a);
            }
        }
    }

    /// Over the page of light ([`Draw::page`]).
    pub(super) fn paged(&mut self, f: &crate::fx::Fetch, ms: f32) {
        let y = if f.medal.owner == HUMAN { 210.0 } else { 470.0 };
        let a = env(ms, 0.0, 120.0, f.flies(0), f.end());
        self.medal(0, (self.mid, y), 40.0, Look { el: Some(el("dark")), a, ..LOOK });
        self.name((self.mid, y + 62.0), a);
    }

    /// The relic beside what it judges, stone itself after.
    pub(super) fn judges(&mut self, s: &Stamp, ms: f32) {
        let hit = s.hit();
        let p = judged(s, 200.0);
        let c = self.d.px(p.p);
        let (x, y) = (c.0 / self.d.k, c.1 / self.d.k);
        let top = self.d.px(p.at(0.5, 0.0)).1 / self.d.k;
        let from = self.plate(self.s.medals[0].owner);
        let to = (if x > self.mid + 200.0 { x - 190.0 } else { x + 190.0 }, y - 6.0);
        let e = out_cubic(seg(ms, 160.0, 460.0));
        let at = (lerp(from.0, to.0, e), lerp(from.1, to.1, e));
        self.wake(from, to, e, 40.0, GOLD);
        self.medal(0, at, 56.0, Look { el: Some(GOLD), a: seg(ms, 160.0, 220.0) * (1.0 - seg(ms, 2280.0, 2480.0)), turn: (e * TAU).cos(), white: env(ms, hit - 20.0, hit + 5.0, hit + 20.0, hit + 230.0), dull: seg(ms, 1850.0, 2100.0), glow: 1.0, ..LOOK });
        self.name((to.0, to.1 + 82.0), env(ms, 460.0, 560.0, 1700.0, 1850.0));
        self.slam_sized("NEGATED", (x, y), env(ms, 900.0, 940.0, 1260.0, 1340.0), in_cubic(seg(ms, 880.0, 980.0)), (y - top).abs() * 0.25);
    }

    /// Over the storm: the medal, still at its middle, `lift` px up the
    /// screen from it.
    pub(super) fn at_the_eye(&mut self, owner: usize, a: f32, white: f32, lift: f32) -> P2 {
        let at = self.over((FIELD_X, 120.0 * side(1 - owner) / PX), 110.0);
        let at = (at.0, at.1 - lift);
        self.medal(0, at, 46.0 * a.min(1.0), Look { el: Some(el("wind")), a, white, ..LOOK });
        at
    }

    pub(super) fn sees(&mut self, e: &Eye, t: f32) {
        let l = el("wind");
        let (clear, gone) = Eye::CLEAR;
        // (Up off the monsters it shows.)
        let at = self.at_the_eye(e.medal.owner, 1.0 - seg(t, 1650.0, Eye::END - 40.0), env(t, clear - 20.0, clear + 10.0, clear + 30.0, clear + 250.0), 84.0 * out_cubic(seg(t, 0.0, clear)));
        self.pulse(t - clear, at, 60.0, l);
        self.name((at.0, at.1 - 66.0), env(t, 60.0, 180.0, 1550.0, 1700.0));
        for &(r, _) in &e.on {
            let (x, y) = self.over(cast::spot(r), 4.0);
            self.tag(if e.seen { "ONLY YOU" } else { "SEEN" }, (x, y + 52.0), l, env(t, clear, clear + 200.0, gone - 200.0, gone), 9.0);
        }
    }

    pub(super) fn counts(&mut self, c: &Count, ms: f32) {
        // The last one counted by now.
        let last = (0..c.cards.len()).rev().find(|&i| ms >= c.at(i));
        let (lit, since) = match last {
            Some(i) if c.third(i) && ms - c.at(i) > Count::FELL - 250.0 => (0, 0.0),
            Some(i) => (c.cards[i].n, ms - c.at(i)),
            None => (c.before(), f32::MAX),
        };
        marks(&mut self.d, self.font, lit, c.of, since, 1.0);
        if let Some(i) = last.filter(|&i| c.third(i)) {
            let u = ms - c.at(i);
            let at = self.over(cast::spot(CardRef::new(c.cards[i].player, Location::Grave, 0)), 190.0);
            let a = 1.0 - seg(u, 620.0, 860.0);
            self.medal(0, at, 40.0 * out_back(seg(u, 0.0, 200.0)), Look { el: Some(VOID), a, ..LOOK });
            // (On the screen, beside the GY's column.)
            self.name((at.0, at.1 - 58.0), a * seg(u, 100.0, 200.0));
        }
    }

    /// Narrow Gate's medal, as its shutters come down.
    pub(super) fn shut(&mut self, t: f32) {
        self.call(t, 1000.0, 1250.0);
    }
}
