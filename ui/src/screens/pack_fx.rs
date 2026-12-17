//! The pack opening's effects, after the mockup in
//! `docs/design/ui-themes/packs.js`: what each rarity does around its card, the
//! particles, the shakes, and the ace cards' popups. Everything is worked
//! out from the time since it started (and a seed), so the same moment
//! always looks the same and speeding up is only a faster clock.

use std::f32::consts::PI;

use duel_core::{CardId, Rarity};
use gpui_kit::base::{h_flex, v_flex};
use gpui_kit::*;
use crate::scale::px;

use crate::scene::gpu::Blend;
use crate::scene::sprites::{Fx, Grad, Pose, Sprite, clip_poly, glow};
use crate::theme;
use crate::widgets::cy;

// ---------------------------------------------------------------- basics

/// A repeatable random number in 0..1 for `(seed, i, k)`.
pub fn rnd(seed: u32, i: u32, k: u32) -> f32 {
    let mut h = seed.wrapping_mul(0x9E37_79B1) ^ i.wrapping_mul(0x85EB_CA77) ^ k.wrapping_mul(0xC2B2_AE3D);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    h = h.wrapping_mul(0x297A_2D39);
    h ^= h >> 15;
    (h >> 8) as f32 / 16_777_216.0
}

/// `#rrggbb` as linear 0..1 RGB with alpha `a`.
pub fn rgba(hex: u32, a: f32) -> [f32; 4] {
    [((hex >> 16) & 255) as f32 / 255.0, ((hex >> 8) & 255) as f32 / 255.0, (hex & 255) as f32 / 255.0, a]
}

fn fade(c: [f32; 4], k: f32) -> [f32; 4] {
    [c[0], c[1], c[2], c[3] * k]
}

/// CSS `cubic-bezier(x1, y1, x2, y2)` at `t`.
pub fn bezier(x1: f32, y1: f32, x2: f32, y2: f32, t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    let curve = |a: f32, b: f32, s: f32| 3.0 * a * s * (1.0 - s) * (1.0 - s) + 3.0 * b * s * s * (1.0 - s) + s * s * s;
    // Solve x(s) = t by bisection: plenty for a frame's easing.
    let (mut lo, mut hi) = (0.0f32, 1.0f32);
    for _ in 0..24 {
        let mid = (lo + hi) / 2.0;
        if curve(x1, x2, mid) < t { lo = mid } else { hi = mid }
    }
    curve(y1, y2, (lo + hi) / 2.0)
}

/// CSS `ease`.
pub fn ease(t: f32) -> f32 {
    bezier(0.25, 0.1, 0.25, 1.0, t)
}

pub fn ease_in_out(t: f32) -> f32 {
    bezier(0.42, 0.0, 0.58, 1.0, t)
}

pub fn ease_out(t: f32) -> f32 {
    bezier(0.0, 0.0, 0.58, 1.0, t)
}

/// `from` to `to` over `secs` from `t = 0`, eased with `e`.
fn tween(t: f32, secs: f32, from: f32, to: f32, e: fn(f32) -> f32) -> f32 {
    from + (to - from) * e((t / secs).clamp(0.0, 1.0))
}

/// A jolt `px` strong settling over `secs` (the mockup's `shake`): an
/// offset and a tilt in radians.
pub fn shake(seed: u32, t: f32, px: f32, secs: f32) -> (f32, f32, f32) {
    const STEPS: usize = 9;
    if !(0.0..secs).contains(&t) {
        return (0.0, 0.0, 0.0);
    }
    let key = |i: usize, k: u32| {
        if i >= STEPS {
            return 0.0;
        }
        let strength = 1.0 - i as f32 / STEPS as f32;
        (rnd(seed, i as u32, k) - 0.5) * 2.0 * px * strength
    };
    let p = t / secs * STEPS as f32;
    let (i, f) = (p as usize, p.fract());
    let at = |k| key(i, k) + (key(i + 1, k) - key(i, k)) * f;
    (at(0), at(1), (at(2) * 0.3).to_radians())
}

/// A steady tremble (the mockup's `tremble`): offset and tilt.
pub fn tremble(t: f32, px: f32, period: f32) -> (f32, f32, f32) {
    let keys = [(0.0, 0.0, 0.0), (-px, px / 2.0, -0.6), (px, -px / 2.0, 0.6), (-px / 2.0, -px, 0.0), (0.0, 0.0, 0.0)];
    let p = (t / period).fract() * 4.0;
    let (i, f) = ((p as usize).min(3), p.fract());
    let (a, b) = (keys[i], keys[i + 1]);
    let l = |x: f32, y: f32| x + (y - x) * f;
    (l(a.0, b.0), l(a.1, b.1), l(a.2, b.2).to_radians())
}

// ---------------------------------------------------------------- particles

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Shape {
    Dot,
    Star,
    Shard,
}

/// Particles thrown out at once from about `(x, y)` (the mockup's
/// `burst`), seen `t` seconds later.
#[derive(Debug, Clone, Copy)]
pub struct Burst {
    pub x: f32,
    pub y: f32,
    pub n: u32,
    pub speed: f32,
    pub spread: f32,
    pub dir: f32,
    pub life: f32,
    pub size: f32,
    pub colors: &'static [u32],
    /// Gravity, pixels/s².
    pub g: f32,
    /// Speed kept per 60th of a second.
    pub drag: f32,
    pub shape: Shape,
    pub a: f32,
    /// Spread of the start points.
    pub jx: f32,
    pub jy: f32,
    pub shrink: bool,
    pub seed: u32,
}

impl Default for Burst {
    fn default() -> Self {
        Self {
            x: 0.0,
            y: 0.0,
            n: 1,
            speed: 200.0,
            spread: 2.0 * PI,
            dir: 0.0,
            life: 1.0,
            size: 2.0,
            colors: &[0xffffff],
            g: 0.0,
            drag: 1.0,
            shape: Shape::Dot,
            a: 1.0,
            jx: 0.0,
            jy: 0.0,
            shrink: true,
            seed: 0,
        }
    }
}

impl Burst {
    /// Draw the particles still alive `t` seconds after the burst.
    pub fn draw(&self, t: f32, out: &mut Vec<Sprite>) {
        if t < 0.0 {
            return;
        }
        // Drag per 60th of a second as a rate: v' = g - k v.
        let k = if self.drag < 1.0 { -60.0 * self.drag.ln() } else { 0.0 };
        for i in 0..self.n {
            let r = |n| rnd(self.seed, i, n);
            let life = self.life * (0.6 + r(0) * 0.4);
            if t >= life {
                continue;
            }
            let ang = self.dir + (r(1) - 0.5) * self.spread;
            let sp = self.speed * (0.3 + r(2) * 0.7);
            let (vx, vy) = (ang.cos() * sp, ang.sin() * sp);
            let x0 = self.x + (r(3) - 0.5) * self.jx;
            let y0 = self.y + (r(4) - 0.5) * self.jy;
            let (x, y) = if k > 0.0 {
                let e = (-k * t).exp();
                let term = self.g / k;
                (x0 + vx * (1.0 - e) / k, y0 + term * t + (vy - term) * (1.0 - e) / k)
            } else {
                (x0 + vx * t, y0 + vy * t + 0.5 * self.g * t * t)
            };
            let left = 1.0 - t / life;
            let s = self.size * (0.5 + r(5)) * if self.shrink { 0.4 + 0.6 * left } else { 1.0 };
            let c = rgba(self.colors[i as usize % self.colors.len()], (left * self.a).max(0.0));
            particle(self.shape, x, y, s, t * 8.0 + s, c, out);
        }
    }
}

/// One particle of radius `s`.
fn particle(shape: Shape, x: f32, y: f32, s: f32, spin: f32, c: [f32; 4], out: &mut Vec<Sprite>) {
    let bar = |w: f32, h: f32, rot: f32| Sprite::Quad { x, y, w, h, rot, tex: None, uv: [0.0, 0.0, 1.0, 1.0], tint: c, blend: Blend::Light };
    match shape {
        // The soft dot is wider than a hard circle of the same weight.
        Shape::Dot => out.push(Sprite::dot(x, y, s * 3.0, c)),
        Shape::Star => {
            out.push(bar(s * 6.0, 1.4, 0.0));
            out.push(bar(1.4, s * 6.0, 0.0));
            out.push(Sprite::dot(x, y, s * 2.4, c));
        }
        Shape::Shard => out.push(bar(s * 2.0, s * 0.66, spin)),
    }
}

/// A burst of one particle every 60th of a second from `from` to `to`
/// (seconds), seen at `t`: `make(k)` sets particle `k`'s burst.
pub fn stream(t: f32, from: f32, to: f32, life: f32, make: impl Fn(u32) -> Burst, out: &mut Vec<Sprite>) {
    let first = ((t - life - from) * 60.0).floor().max(0.0) as u32;
    let last = ((t.min(to) - from) * 60.0).floor();
    if last < 0.0 {
        return;
    }
    for k in first..=last as u32 {
        let born = from + k as f32 / 60.0;
        make(k).draw(t - born, out);
    }
}

// ---------------------------------------------------------------- rarities

pub const GOLD: u32 = 0xfacc15;
pub const PINK: u32 = 0xf472b6;
pub const VIOLET: u32 = 0xa78bfa;
pub const BLUE: u32 = 0x60a5fa;

/// The card's art box and name bar (`packs.js` `ART`, `NAME`), as insets.
pub const ART: [f32; 4] = [0.11, 0.18, 0.11, 0.33];
pub const NAME: [f32; 4] = [0.06, 0.035, 0.06, 0.865];

/// Seconds of build-up before a card turns (Ultra and Secret).
pub fn pre_secs(r: Rarity) -> f32 {
    match r {
        Rarity::Ultra => 1.1,
        Rarity::Secret => 1.4,
        _ => 0.0,
    }
}

/// A rare-slot rarity: it turns slower and gets more room after.
pub fn big(r: Rarity) -> bool {
    !matches!(r, Rarity::Common | Rarity::ShortPrint)
}

pub fn flip_secs(r: Rarity) -> f32 {
    if big(r) { 0.6 } else { 0.3 }
}

/// Seconds of reaction after the reveal before the next card.
pub fn post_secs(r: Rarity) -> f32 {
    match r {
        Rarity::Common => 0.0,
        Rarity::ShortPrint => 0.55,
        Rarity::Rare => 1.1,
        Rarity::Super => 0.8,
        Rarity::Ultra => 0.9,
        Rarity::Secret => 1.5,
    }
}

/// The 3D flip's easing (`cubic-bezier(.3,.7,.3,1)`).
pub fn turn(k: f32) -> f32 {
    bezier(0.3, 0.7, 0.3, 1.0, k) * PI
}

/// The badge text for a rarity (none for commons).
pub fn badge(r: Rarity) -> Option<&'static str> {
    match r {
        Rarity::Common => None,
        Rarity::ShortPrint => Some("SP"),
        Rarity::Rare => Some("R"),
        Rarity::Super => Some("SR"),
        Rarity::Ultra => Some("UR"),
        Rarity::Secret => Some("ScR"),
    }
}

/// Where a card is in its turn, for the effects around it.
#[derive(Debug, Clone, Copy)]
pub struct Moment {
    pub rarity: Rarity,
    /// Seconds into the build-up, if it has begun.
    pub pre: Option<f32>,
    /// Seconds since the reveal (the turn's end), if it has come.
    pub post: Option<f32>,
    pub seed: u32,
}

/// How far the card is pushed about: offset and tilt.
pub fn wobble(m: &Moment) -> (f32, f32, f32) {
    let (mut x, mut y, mut a) = (0.0, 0.0, 0.0);
    let mut add = |(dx, dy, da): (f32, f32, f32)| {
        x += dx;
        y += dy;
        a += da;
    };
    if let (Some(t), None) = (m.pre, m.post) {
        match m.rarity {
            Rarity::Ultra => add(tremble(t, 2.0, 0.11)),
            Rarity::Secret => add(tremble(t, 3.0, 0.09)),
            _ => {}
        }
    }
    if let Some(t) = m.post {
        match m.rarity {
            Rarity::Super => add(shake(m.seed, t, 4.0, 0.38)),
            Rarity::Ultra => add(shake(m.seed, t, 7.0, 0.46)),
            Rarity::Secret => add(shake(m.seed, t, 10.0, 0.52)),
            _ => {}
        }
    }
    (x, y, a)
}

/// The whole modal's jolt for this card's reveal.
pub fn jolt(m: &Moment) -> (f32, f32) {
    let Some(t) = m.post else { return (0.0, 0.0) };
    let (x, y, _) = match m.rarity {
        Rarity::Ultra => shake(m.seed ^ 0x5a5a, t, 3.0, 0.36),
        Rarity::Secret => shake(m.seed ^ 0x5a5a, t, 6.0, 0.48),
        _ => (0.0, 0.0, 0.0),
    };
    (x, y)
}

/// How dark the Secret build-up makes everything but its card (0..0.9).
pub fn dim(m: &Moment) -> f32 {
    if m.rarity != Rarity::Secret {
        return 0.0;
    }
    match (m.pre, m.post) {
        (_, Some(t)) if t >= 1.5 => tween(t - 1.5, 0.6, 0.9, 0.0, ease),
        (_, Some(_)) => 0.9,
        (Some(t), None) => tween(t, 0.5, 0.0, 0.9, ease),
        _ => 0.0,
    }
}

/// The rays behind the card (Ultra gold, Secret pink).
pub fn rays(m: &Moment, x: f32, y: f32, out: &mut Vec<Sprite>) {
    let Some(t) = m.post else { return };
    let (tex, alpha, rot) = match m.rarity {
        Rarity::Ultra => {
            let a = if t < 0.9 { tween(t, 0.3, 0.0, 1.0, ease) } else { tween(t - 0.9, 0.8, 1.0, 0.4, ease) };
            (Fx::RaysGold, a, t / 9.0 * 2.0 * PI)
        }
        Rarity::Secret => (Fx::RaysPink, 1.0, -t / 12.0 * 2.0 * PI),
        _ => return,
    };
    out.push(Sprite::Quad { x, y, w: 520.0, h: 520.0, rot, tex: Some(tex), uv: [0.0, 0.0, 1.0, 1.0], tint: [1.0, 1.0, 1.0, alpha], blend: Blend::Light });
}

/// The glow round the card: its radius and colour.
pub fn halo(m: &Moment) -> Option<(f32, [f32; 4])> {
    let (r, hex) = match (m.rarity, m.pre, m.post) {
        (Rarity::Super, _, Some(t)) => (tween(t, 0.4, 0.0, 16.0, ease), VIOLET),
        (Rarity::Ultra, _, Some(t)) => (tween(t, 0.9, 34.0, 18.0, ease), GOLD),
        (Rarity::Ultra, Some(t), None) => (tween(t, 1.1, 0.0, 26.0, ease), GOLD),
        (Rarity::Secret, _, Some(t)) => (tween(t, 0.9, 30.0, 18.0, ease), PINK),
        (Rarity::Secret, Some(t), None) => (tween(t, 1.4, 0.0, 24.0, ease), PINK),
        _ => return None,
    };
    Some((r, rgba(hex, 0.75)))
}

/// The card's rectangle (x, y, w, h) when lying flat at `pose`.
pub fn rect_of(p: &Pose) -> [f32; 4] {
    [p.x - p.w / 2.0, p.y - p.h / 2.0, p.w, p.h]
}

/// What goes over a card after (and before) it turns: foils, the glitch,
/// the glint, the scan line, the edge trace and the flash.
pub fn over_card(m: &Moment, pose: &Pose, face: CardId, out: &mut Vec<Sprite>) {
    let Some(t) = m.post else { return };
    let r = rect_of(pose);
    let card = [r[0], r[1], r[0] + r[2], r[1] + r[3]];
    let foil = |inset, kind, tile: f32, secs: f32, a: f32| Sprite::Foil {
        pose: *pose,
        inset,
        kind,
        tile,
        phase: t / secs,
        tint: [1.0, 1.0, 1.0, a * tween(t, 0.4, 0.0, 1.0, ease)],
    };
    match m.rarity {
        Rarity::ShortPrint if t < 0.55 => {
            // A white glint across, slanted (skewX(-20deg)), cut to the card.
            let left = tween(t, 0.55, -0.6, 1.4, ease_in_out) * r[2];
            let (bw, lean) = (0.4 * r[2], (20.0f32).to_radians().tan());
            let (top, bottom) = (r[1] - 0.2 * r[3], r[1] + 1.2 * r[3]);
            let mid = (top + bottom) / 2.0;
            let x = |u: f32, y: f32| r[0] + left + u * bw - lean * (y - mid);
            let band = [[x(0.0, top), top, 0.0, 0.5], [x(1.0, top), top, 1.0, 0.5], [x(1.0, bottom), bottom, 1.0, 0.5], [x(0.0, bottom), bottom, 0.0, 0.5]];
            let pts = clip_poly(&band, card);
            if pts.len() >= 3 {
                out.push(Sprite::Poly { pts, tex: Some(Fx::Band), tint: [1.0; 4], blend: Blend::Light });
            }
        }
        Rarity::Rare => {
            if t < 0.7 {
                // A blue scan line down the card.
                let top = r[1] + tween(t, 0.7, -0.25, 1.05, ease_in_out) * r[3];
                let h = 0.22 * r[3];
                let band = [[card[0], top, 0.5, 0.0], [card[2], top, 0.5, 0.0], [card[2], top + h, 0.5, 1.0], [card[0], top + h, 0.5, 1.0]];
                let pts = clip_poly(&band, card);
                if pts.len() >= 3 {
                    out.push(Sprite::Poly { pts, tex: Some(Fx::Scan), tint: [1.0; 4], blend: Blend::Light });
                }
            }
            trace(t, r, out);
        }
        Rarity::Super => out.push(foil(ART, Fx::Holo, 240.0, 2.6, 0.85)),
        Rarity::Ultra => {
            out.push(foil(ART, Fx::Holo, 240.0, 2.6, 0.85));
            out.push(foil(NAME, Fx::Gold, 160.0, 1.8, 1.0));
        }
        Rarity::Secret => {
            out.push(foil([0.0; 4], Fx::Prism, 300.0, 3.2, 0.6));
            if t < 0.5 {
                // The glitch: red and cyan copies jumping about (steps(4)).
                let step = ((t / 0.5) * 4.0) as usize;
                let (dx, a, dy) = [(5.0, 0.9, 0.0), (-5.0, 0.6, 0.0), (10.0, 0.9, 2.0), (0.0, 0.0, 0.0)][step.min(3)];
                for (sign, tint) in [(1.0, [1.0, 0.25, 0.3, 0.8 * a]), (-1.0, [0.2, 0.9, 1.0, 0.8 * a])] {
                    out.push(Sprite::Card {
                        pose: pose.moved(dx * sign, dy),
                        face,
                        big: false,
                        tint,
                        blend: Blend::Light,
                        hide_below: 0.0,
                        clip: None,
                    });
                }
            }
        }
        Rarity::Common | Rarity::ShortPrint => {}
    }
    // A white flash as an Ultra lands.
    if m.rarity == Rarity::Ultra && t < 0.45 {
        out.push(Sprite::Quad {
            x: pose.x,
            y: pose.y,
            w: pose.w,
            h: pose.h,
            rot: pose.tilt,
            tex: None,
            uv: [0.0, 0.0, 1.0, 1.0],
            tint: [1.0, 1.0, 1.0, tween(t, 0.45, 0.9, 0.0, ease)],
            blend: Blend::Normal,
        });
    }
}

/// The Rare's light running twice round the card's edge, then the blue
/// outline it leaves.
fn trace(t: f32, r: [f32; 4], out: &mut Vec<Sprite>) {
    // The ring sits 5px out from the card, 3px wide.
    let (x0, y0, x1, y1) = (r[0] - 3.5, r[1] - 3.5, r[0] + r[2] + 3.5, r[1] + r[3] + 3.5);
    let (cx, cy) = ((x0 + x1) / 2.0, (y0 + y1) / 2.0);
    let blue = rgba(BLUE, 1.0);
    let line = |a: (f32, f32), b: (f32, f32), c: [f32; 4], out: &mut Vec<Sprite>| {
        // drop-shadow(0 0 8px) and (0 0 3px): a wide faint glow, a narrow bright one.
        out.push(Sprite::Line { a, b, width: 16.0, tint: fade(c, 0.22), blend: Blend::Light });
        out.push(Sprite::Line { a, b, width: 7.0, tint: fade(c, 0.4), blend: Blend::Light });
        out.push(Sprite::Line { a, b, width: 3.0, tint: c, blend: Blend::Normal });
    };
    if t >= 0.9 {
        // Resting: blue, dipping then settling (opacity 1, .4, .8).
        let u = ((t - 0.9) / 0.5).clamp(0.0, 1.0);
        let a = if u < 0.5 { 1.0 - 1.2 * ease(u * 2.0) } else { 0.4 + 0.4 * ease(u * 2.0 - 1.0) };
        let c = fade(blue, a);
        let corners = [(x0, y0), (x1, y0), (x1, y1), (x0, y1)];
        for i in 0..4 {
            line(corners[i], corners[(i + 1) % 4], c, out);
        }
        return;
    }
    // The head's angle, round from the top (conic-gradient from --a).
    let head = bezier(0.5, 0.0, 0.3, 1.0, t / 0.9) * 720.0;
    const N: usize = 96;
    let perim = 2.0 * ((x1 - x0) + (y1 - y0));
    let at = |d: f32| {
        let d = d.rem_euclid(perim);
        let (w, h) = (x1 - x0, y1 - y0);
        if d < w {
            (x0 + d, y0)
        } else if d < w + h {
            (x1, y0 + d - w)
        } else if d < 2.0 * w + h {
            (x1 - (d - w - h), y1)
        } else {
            (x0, y1 - (d - 2.0 * w - h))
        }
    };
    for i in 0..N {
        let (a, b) = (at(i as f32 / N as f32 * perim), at((i + 1) as f32 / N as f32 * perim));
        let (mx, my) = ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0);
        let ang = (mx - cx).atan2(-(my - cy)).to_degrees();
        let rel = (ang - head).rem_euclid(360.0);
        let lerp = |p: f32, q: f32, k: f32| p + (q - p) * k;
        let (k_white, alpha) = if rel < 200.0 {
            (0.0, 0.25)
        } else if rel < 320.0 {
            (0.0, lerp(0.25, 0.9, (rel - 200.0) / 120.0))
        } else if rel < 357.0 {
            let k = (rel - 320.0) / 37.0;
            (k, lerp(0.9, 1.0, k))
        } else {
            let k = (rel - 357.0) / 3.0;
            (1.0 - k, lerp(1.0, 0.25, k))
        };
        let c = [lerp(blue[0], 1.0, k_white), lerp(blue[1], 1.0, k_white), lerp(blue[2], 1.0, k_white), alpha];
        line(a, b, c, out);
    }
}

/// Particles around a card: motes rising in the Ultra build-up, then each
/// rarity's burst.
pub fn sparks(m: &Moment, x: f32, y: f32, w: f32, h: f32, out: &mut Vec<Sprite>) {
    if let (Rarity::Ultra, Some(t)) = (m.rarity, m.pre) {
        let until = if m.post.is_some() { 1.1 } else { t };
        stream(t, 0.0, until.min(1.1), 0.9, |k| Burst {
            x,
            y: y + h * 0.2,
            dir: -PI / 2.0,
            spread: 0.6,
            speed: 90.0,
            life: 0.9,
            size: 1.6,
            colors: &[0xffd34d],
            jx: w,
            jy: h * 0.6,
            seed: m.seed ^ k.wrapping_mul(7919),
            ..Default::default()
        }, out);
    }
    let Some(t) = m.post else { return };
    let b = match m.rarity {
        Rarity::Super => Burst {
            n: 12,
            speed: 170.0,
            life: 0.9,
            size: 1.6,
            shape: Shape::Star,
            colors: &[0xffffff, 0xc4b5fd],
            jx: w * 0.6,
            jy: h * 0.6,
            ..Default::default()
        },
        Rarity::Ultra => Burst {
            n: 80,
            speed: 380.0,
            life: 1.5,
            size: 2.0,
            g: 420.0,
            drag: 0.98,
            colors: &[0xffd34d, GOLD, 0xfff6c2],
            ..Default::default()
        },
        Rarity::Secret => Burst {
            n: 90,
            speed: 420.0,
            life: 1.4,
            size: 1.8,
            drag: 0.97,
            shape: Shape::Star,
            colors: &[PINK, 0x19f0ff, 0xffffff, 0xffd34d],
            ..Default::default()
        },
        _ => return,
    };
    Burst { x, y, seed: m.seed, ..b }.draw(t, out);
}

/// The whole stage's pale flash as a Secret lands: its strength.
pub fn stage_flash(m: &Moment) -> f32 {
    match (m.rarity, m.post) {
        (Rarity::Secret, Some(t)) if t < 0.5 => tween(t, 0.5, 0.55, 0.0, ease),
        _ => 0.0,
    }
}

/// The "SECRET RARE" title: its opacity and how much of it shows (0..1).
pub fn secret_title(m: &Moment) -> Option<(f32, f32)> {
    let (Rarity::Secret, Some(t)) = (m.rarity, m.post) else { return None };
    if t < 0.4 {
        // steps(6) wiping in from the left.
        let step = ((t / 0.4) * 6.0).floor() / 6.0;
        Some((1.0, (0.6 * step / 0.5).clamp(0.1, 1.0)))
    } else if t < 1.5 {
        Some((1.0, 1.0))
    } else if t < 1.9 {
        Some((1.0 - (t - 1.5) / 0.4, 1.0))
    } else {
        None
    }
}

/// Text in the Orbitron black weight with the chromatic edge: magenta
/// and cyan copies either side.
pub fn chroma(text: &str, size: f32, edge: f32, color: Hsla) -> Div {
    let copy = |dx: f32, c: Hsla| cy::title(text, size).absolute().left(px(dx)).top_0().text_color(c);
    div()
        .relative()
        .child(cy::title(text, size).invisible())
        .child(copy(-edge, theme::c(0xff2bd6).opacity(0.85)))
        .child(copy(edge, theme::c(0x19f0ff).opacity(0.85)))
        .child(copy(0.0, color))
}

// ---------------------------------------------------------------- aces

/// A card with a popup of its own when pulled.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ace {
    BlueEyes,
    RedEyes,
    DarkMagician,
    Exodia,
}

/// A sound a popup plays at a moment (seconds after it opens).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PopupSound {
    /// Its opening sounds.
    Open,
    /// Blue-Eyes: the loud thunder, as the big strike comes.
    Thunder,
    /// Exodia: a chain snapping.
    Clank,
    /// Exodia: the seal breaking.
    Boom,
}

impl Ace {
    /// The ace a card is, by name (every print counts).
    pub fn of(name: &str) -> Option<Self> {
        Some(match name {
            "Blue-Eyes White Dragon" => Ace::BlueEyes,
            "Red-Eyes Black Dragon" | "Red-Eyes B. Dragon" => Ace::RedEyes,
            "Dark Magician" => Ace::DarkMagician,
            "Exodia the Forbidden One" => Ace::Exodia,
            _ => return None,
        })
    }

    /// Its colour, kicker and tag line.
    fn words(self) -> (u32, &'static str, &'static str) {
        match self {
            Ace::BlueEyes => (0x9fdcff, "Signature pull · Dragon", "This legendary dragon is a powerful engine of destruction."),
            Ace::RedEyes => (0xff4a4a, "Signature pull · Dragon", "A ferocious dragon with a deadly attack."),
            Ace::DarkMagician => (0xc084fc, "Signature pull · Spellcaster", "The ultimate wizard in terms of attack and defense."),
            Ace::Exodia => (0xffd34d, "Signature pull · Forbidden One", "Sealed away, waiting for all five pieces."),
        }
    }

    /// When its name and stats come in.
    pub fn text_at(self) -> f32 {
        match self {
            Ace::BlueEyes => 0.5,
            Ace::RedEyes => 0.9,
            Ace::DarkMagician => 1.2,
            Ace::Exodia => EXODIA_BOOM + 0.2,
        }
    }

    /// How long it stays up before going on by itself.
    pub fn lasts(self) -> f32 {
        self.text_at()
            + match self {
                Ace::BlueEyes => 5.0,
                Ace::Exodia => 3.6,
                _ => 4.2,
            }
    }

    /// Its sounds, by time.
    pub fn sounds(self) -> &'static [(f32, PopupSound)] {
        match self {
            Ace::BlueEyes => &[(0.0, PopupSound::Open), (1.25, PopupSound::Thunder)],
            Ace::Exodia => &[
                (0.0, PopupSound::Open),
                (EXODIA_SNAPS[0], PopupSound::Clank),
                (EXODIA_SNAPS[1], PopupSound::Clank),
                (EXODIA_SNAPS[2], PopupSound::Clank),
                (EXODIA_SNAPS[3], PopupSound::Clank),
                (EXODIA_BOOM, PopupSound::Boom),
            ],
            _ => &[(0.0, PopupSound::Open)],
        }
    }
}

/// When Exodia's chains snap, and its seal breaks.
const EXODIA_SNAPS: [f32; 4] = [0.8, 1.2, 1.6, 2.0];
const EXODIA_BOOM: f32 = 2.4;
/// A popup fading away once dismissed.
pub const POPUP_OUT: f32 = 0.3;

/// The mockup's stage, which the popup is laid out on (scaled to fit).
const STAGE: (f32, f32) = (1280.0, 800.0);
/// The card in a popup: left 250, top 150, 340 wide.
const AC: [f32; 4] = [250.0, 150.0, 340.0, 496.0];

/// A popup's frame: the stage's scale and corner in the area.
#[derive(Debug, Clone, Copy)]
pub struct Frame {
    pub k: f32,
    pub ox: f32,
    pub oy: f32,
    pub w: f32,
    pub h: f32,
}

impl Frame {
    pub fn new(w: f32, h: f32) -> Self {
        let k = (w / STAGE.0).min(h / STAGE.1);
        Self { k, ox: (w - STAGE.0 * k) / 2.0, oy: (h - STAGE.1 * k) / 2.0, w, h }
    }

    /// A stage point in the area.
    pub fn at(&self, x: f32, y: f32) -> (f32, f32) {
        (self.ox + x * self.k, self.oy + y * self.k)
    }
}

/// A popup's layer: the background, the card and its effects. `t` is
/// seconds since it opened, `alpha` its fade (closing).
pub fn popup_sprites(ace: Ace, card: CardId, seed: u32, t: f32, alpha: f32, f: &Frame, out: &mut Vec<Sprite>) {
    let k = f.k;
    let base = [2.0 / 255.0, 7.0 / 255.0, 13.0 / 255.0];
    let over = |c: [f32; 3], a: f32| [base[0] + (c[0] / 255.0 - base[0]) * a, base[1] + (c[1] / 255.0 - base[1]) * a, base[2] + (c[2] / 255.0 - base[2]) * a, 1.0];
    let open = alpha * tween(t, 0.3, 0.0, 1.0, ease);
    // A shake of the whole popup: Blue-Eyes' landing and its big strike.
    let (sx, sy) = match ace {
        Ace::BlueEyes => {
            let steps = |t: f32, secs: f32, keys: &[(f32, f32)]| {
                if (0.0..secs).contains(&t) { keys[((t / secs) * keys.len() as f32) as usize] } else { (0.0, 0.0) }
            };
            let a = steps(t, 0.38, &[(0.0, 0.0), (-8.0, 5.0), (7.0, -6.0), (-4.0, 3.0), (0.0, 0.0)]);
            let b = steps(t - 1.55, 0.3, &[(0.0, 0.0), (6.0, -4.0), (-5.0, 4.0), (0.0, 0.0)]);
            ((a.0 + b.0) * k, (a.1 + b.1) * k)
        }
        _ => (0.0, 0.0),
    };
    let at = |x: f32, y: f32| {
        let (px, py) = f.at(x, y);
        (px + sx, py + sy)
    };
    let (cx0, cy0) = at(AC[0], AC[1]);
    let (cw, ch) = (AC[2] * k, AC[3] * k);
    let centre = (cx0 + cw / 2.0, cy0 + ch / 2.0);
    // Background: solid, then the ace's gradient over the whole area.
    let (gx, gy) = at(0.33 * STAGE.0, 0.5 * STAGE.1);
    let grad = match ace {
        Ace::BlueEyes => Grad::Radial { cx: gx, cy: gy, rx: 568.0 * k, ry: 568.0 * k, inner: over([120.0, 190.0, 255.0], 0.4), outer: over([2.0, 7.0, 13.0], 0.94) },
        Ace::RedEyes => Grad::Vertical {
            bottom: over([150.0, 8.0, 0.0], 0.9),
            mid: over([25.0, 0.0, 0.0], 0.96),
            mid_at: 0.55,
            top: [0.0, 0.0, 0.0, 1.0],
        },
        Ace::DarkMagician => {
            let (gx, gy) = at(0.33 * STAGE.0, 0.75 * STAGE.1);
            Grad::Radial { cx: gx, cy: gy, rx: 728.0 * k, ry: 509.0 * k, inner: over([150.0, 60.0, 255.0], 0.45), outer: over([10.0, 2.0, 20.0], 0.95) }
        }
        Ace::Exodia => Grad::Radial { cx: gx, cy: gy, rx: 568.0 * k, ry: 568.0 * k, inner: over([120.0, 80.0, 10.0], 0.55), outer: over([8.0, 5.0, 0.0], 0.96) },
    };
    out.push(Sprite::Gradient { rect: [0.0, 0.0, f.w, f.h], grad, alpha: open });
    let card_at = |pose: Pose, tint: [f32; 4], hide_below: f32| Sprite::Card { pose, face: card, big: true, tint, blend: Blend::Normal, hide_below, clip: None };
    match ace {
        Ace::BlueEyes => {
            let s = bezier(0.2, 1.4, 0.4, 1.0, t / 0.5);
            let s = 0.4 + 0.6 * s;
            let a = alpha * (t / 0.5).clamp(0.0, 1.0);
            let pose = Pose { x: centre.0, y: centre.1, w: cw * s, h: ch * s, turn: PI, tilt: 0.0 };
            glow(rect_of(&pose), 34.0 * k, rgba(0x7cc4ff, 0.8 * a), out);
            out.push(card_at(pose, [1.0, 1.0, 1.0, a], 0.0));
            lightning(seed, t, f, (sx, sy), alpha, out);
            // The flashes: the landing, the small strikes' flickers, the big strike.
            let mut flash = tween(t, 0.7, 1.0, 0.0, ease);
            if (1.55..2.0).contains(&t) {
                flash = flash.max(tween(t - 1.55, 0.45, 0.85, 0.0, ease));
            }
            for (at, _) in strikes(seed).iter().filter(|s| s.1 == Strike::Flicker) {
                if (*at..at + 0.16).contains(&t) {
                    flash = flash.max(tween(t - at, 0.16, 0.25, 0.0, ease));
                }
            }
            out.push(Sprite::rect([0.0, 0.0, f.w, f.h], [0.9, 0.95, 1.0, flash * alpha], Blend::Normal));
        }
        Ace::RedEyes => {
            let u = ease_out(t / 0.9);
            let pose = Pose { x: centre.0, y: centre.1 + (1.0 - u) * 60.0 * k, w: cw, h: ch, turn: PI, tilt: 0.0 };
            let a = alpha * u;
            glow(rect_of(&pose), 30.0 * k, rgba(0xff2a00, 0.8 * a), out);
            out.push(card_at(pose, [u, u, u, a], 0.0));
            // Flames rising from below, and from under the card; embers.
            let flames: &'static [u32] = &[0xff4d00, 0xff8a00, 0xc40000, 0xff2a00];
            let until = t;
            for lane in 0..6u32 {
                stream(t, 0.0, until, 1.1, |n| {
                    let r = |i| rnd(seed ^ lane.wrapping_mul(1013), n, i);
                    let (x, y) = at(r(9) * STAGE.0, 820.0);
                    Burst { x, y, dir: -PI / 2.0, spread: 0.3, speed: 380.0 * k, life: 1.1, size: 22.0 * k, a: 0.22 * alpha, colors: &flames[((r(8) * 4.0) as usize).min(3)..], seed: seed ^ n ^ (lane << 20), ..Default::default() }
                }, out);
            }
            for lane in 0..2u32 {
                stream(t, 0.0, until, 0.9, |n| {
                    let (x, y) = at(AC[0] + AC[2] / 2.0, AC[1] + AC[3]);
                    Burst { x, y, dir: -PI / 2.0, spread: 0.5, speed: 300.0 * k, life: 0.9, size: 18.0 * k, a: 0.25 * alpha, jx: cw, colors: &[0xff4d00, 0xff8a00], seed: seed ^ 0xf1a3 ^ n ^ (lane << 22), ..Default::default() }
                }, out);
            }
            stream(t, 0.0, until, 2.5, |n| {
                // Half the frames make an ember.
                let r = |i| rnd(seed ^ 0xe3be, n, i);
                let (x, y) = at(r(9) * STAGE.0, 800.0);
                Burst { x, y, n: (r(7) < 0.5) as u32, dir: -PI / 2.0, spread: 0.6, speed: 160.0 * k, life: 2.5, size: 1.6 * k, colors: &[0xffc07a], shrink: false, a: alpha, seed: seed ^ 0xe3be ^ n, ..Default::default() }
            }, out);
            // The eyes glint once the card is in.
            if t >= 1.0 {
                let e = t - 1.0;
                let (s, a) = if e < 0.2 { (1.8 * e / 0.2, e / 0.2) } else { (tween(e - 0.2, 0.3, 1.8, 1.0, ease), tween(e - 0.2, 0.3, 1.0, 0.9, ease)) };
                for (ex, ey) in [(0.43, 0.32), (0.55, 0.31)] {
                    let (x, y) = (pose.x - cw / 2.0 + cw * ex, pose.y - ch / 2.0 + ch * ey);
                    let a = a * alpha;
                    out.push(Sprite::Quad { x, y, w: 136.0 * k, h: 2.0 * k, rot: 0.0, tex: Some(Fx::Band), uv: [0.0, 0.0, 1.0, 1.0], tint: rgba(0xff4040, a), blend: Blend::Light });
                    out.push(Sprite::dot(x, y, 22.0 * k * s, rgba(0xff2b2b, a)));
                    out.push(Sprite::dot(x, y, 7.0 * k * s, [1.0, 1.0, 1.0, a]));
                }
            }
        }
        Ace::DarkMagician => {
            let (mx, my) = at(AC[0] + AC[2] / 2.0, AC[1] + AC[3]);
            // The light pillar over the circle.
            let pa = if t < 0.48 { t / 0.48 } else { tween(t - 0.48, 1.12, 1.0, 0.4, ease) };
            let (px0, _) = at(AC[0] - 20.0, 0.0);
            out.push(Sprite::Gradient {
                rect: [px0, 0.0, (AC[2] + 40.0) * k, my],
                grad: Grad::Vertical { bottom: rgba(0xc084fc, 0.55), mid: rgba(0xc084fc, 0.0), mid_at: 0.8, top: rgba(0xc084fc, 0.0) },
                alpha: pa * alpha,
            });
            let open = (t / 0.5).clamp(0.0, 1.0);
            magic_circle(mx, my, k * (0.6 + 0.4 * ease(open)), t / 8.0 * 2.0 * PI, open * alpha, seed, out);
            // The card rising out of the circle.
            let p = bezier(0.3, 0.8, 0.3, 1.0, t / 1.3);
            let top = my - ch * p;
            let pose = Pose { x: centre.0, y: top + ch / 2.0, w: cw, h: ch, turn: PI, tilt: 0.0 };
            if p > 0.01 {
                glow([pose.x - cw / 2.0, top, cw, ch * p], 26.0 * k, rgba(0xa855f7, 0.8 * alpha), out);
                out.push(card_at(pose, [1.0, 1.0, 1.0, alpha], 1.0 - p));
            }
            stream(t, 0.0, t, 1.4, |n| {
                let r = |i| rnd(seed ^ 0xd4, n, i);
                let a = r(9) * 2.0 * PI;
                Burst {
                    x: mx + a.cos() * 250.0 * k,
                    y: my + a.sin() * 80.0 * k,
                    dir: -PI / 2.0,
                    spread: 0.3,
                    speed: 140.0 * k,
                    life: 1.4,
                    size: 1.5 * k,
                    shape: Shape::Star,
                    a: alpha,
                    seed: seed ^ 0xd4 ^ n,
                    ..Default::default()
                }
                .with_colors(&[0xe9d5ff, 0xc084fc, 0xf0abfc], r(8))
            }, out);
        }
        Ace::Exodia => {
            let gold = rgba(0xffd34d, 1.0);
            let broke = t >= EXODIA_BOOM;
            // The seal behind the card, turning; it bursts outward when broken.
            let (ss, sa) = if broke { (tween(t - EXODIA_BOOM, 0.6, 1.0, 1.35, ease), tween(t - EXODIA_BOOM, 0.6, 1.0, 0.0, ease)) } else { (1.0, 1.0) };
            if sa > 0.0 {
                seal(centre, ss * k, t / 6.0 * (72.0f32).to_radians(), fade(gold, sa * alpha * tween(t, 0.4, 0.0, 1.0, ease)), out);
            }
            let s = tween(t, 0.5, 0.9, 1.0, ease);
            let pose = Pose { x: centre.0, y: centre.1, w: cw * s, h: ch * s, turn: PI, tilt: 0.0 };
            let lit = if broke { tween(t - EXODIA_BOOM, 0.5, 0.45, 1.0, ease) } else { 0.45 };
            let a = alpha * (t / 0.5).clamp(0.0, 1.0);
            if broke {
                glow(rect_of(&pose), 30.0 * k * (lit - 0.45) / 0.55, rgba(0xffb800, 0.8 * a), out);
            }
            // brightness(.45) saturate(.6): dim and a little grey.
            out.push(card_at(pose, [lit, lit, lit * if broke { 1.0 } else { 0.85 }, a], 0.0));
            chains(t, f, seed, alpha, out);
            if broke {
                Burst {
                    x: centre.0,
                    y: centre.1,
                    n: 90,
                    speed: 520.0 * k,
                    life: 1.4,
                    size: 5.0 * k,
                    shape: Shape::Shard,
                    drag: 0.97,
                    g: 200.0 * k,
                    colors: &[0xffd34d, 0xe8b923, 0xfff2b3],
                    a: alpha,
                    seed: seed ^ 0xb00,
                    ..Default::default()
                }
                .draw(t - EXODIA_BOOM, out);
                let fl = tween(t - EXODIA_BOOM, 0.6, 0.85, 0.0, ease);
                out.push(Sprite::rect([0.0, 0.0, f.w, f.h], fade(rgba(0xffe9a8, 1.0), fl * alpha), Blend::Normal));
            }
        }
    }
}

impl Burst {
    /// One of `colors`, picked by `r` (0..1), for a single-particle burst.
    fn with_colors(mut self, colors: &'static [u32], r: f32) -> Self {
        let i = ((r * colors.len() as f32) as usize).min(colors.len() - 1);
        self.colors = &colors[i..=i];
        self
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Strike {
    /// A small strike; a quarter of them flicker the screen.
    Small,
    Flicker,
    /// One of the three heavy bolts at 1.55s.
    Big,
}

/// Blue-Eyes' strikes: when, and how big.
fn strikes(seed: u32) -> Vec<(f32, Strike)> {
    let mut v = Vec::new();
    let mut at = 0.0;
    let mut i = 0;
    while at < 3.2 {
        let kind = if rnd(seed, i, 50) < 0.25 { Strike::Flicker } else { Strike::Small };
        v.push((at, kind));
        at += 0.08 + rnd(seed, i, 51) * 0.14;
        i += 1;
    }
    v.extend([(1.55, Strike::Big), (1.55, Strike::Big), (1.55, Strike::Big)]);
    v
}

/// A jagged bolt from `a` to `b` by midpoint displacement.
fn bolt(a: (f32, f32), b: (f32, f32), d: f32, seed: u32, n: &mut u32, out: &mut Vec<(f32, f32)>) {
    if d < 5.0 {
        out.push(b);
        return;
    }
    *n += 1;
    let m = ((a.0 + b.0) / 2.0 + (rnd(seed, *n, 1) - 0.5) * d, (a.1 + b.1) / 2.0 + (rnd(seed, *n, 2) - 0.5) * d);
    bolt(a, m, d / 2.0, seed, n, out);
    bolt(m, b, d / 2.0, seed, n, out);
}

fn lightning(seed: u32, t: f32, f: &Frame, (sx, sy): (f32, f32), alpha: f32, out: &mut Vec<Sprite>) {
    for (i, (at, kind)) in strikes(seed).into_iter().enumerate() {
        let (w, life) = if kind == Strike::Big { (4.0, 0.4) } else { (2.2, 0.22) };
        let age = t - at;
        if !(0.0..life).contains(&age) {
            continue;
        }
        let s = seed ^ (i as u32).wrapping_mul(0x9e37);
        let r = |k| rnd(s, 0, k);
        let end = (AC[0] + r(3) * AC[2], AC[1] + r(4) * AC[3] * 0.6);
        let start = (80.0 + r(5) * 1120.0, -10.0);
        let mut n = 0;
        let mut main = vec![start];
        bolt(start, end, 220.0, s, &mut n, &mut main);
        let from = main[(main.len() as f32 * (0.3 + r(6) * 0.4)) as usize];
        let mut branch = vec![from];
        bolt(from, (from.0 + (r(7) - 0.5) * 300.0, from.1 + 120.0 + r(8) * 160.0), 90.0, s ^ 77, &mut n, &mut branch);
        let a = (1.0 - age / life) * alpha;
        for (pts, w) in [(main, w), (branch, w / 2.0)] {
            let pts: Vec<(f32, f32)> = pts
                .iter()
                .map(|&(x, y)| {
                    let (px, py) = f.at(x, y);
                    (px + sx, py + sy)
                })
                .collect();
            let k = f.k;
            for seg in pts.windows(2) {
                let (p, q) = (seg[0], seg[1]);
                out.push(Sprite::Line { a: p, b: q, width: w * 9.0 * k, tint: rgba(0x4aa8ff, 0.18 * a), blend: Blend::Light });
                out.push(Sprite::Line { a: p, b: q, width: w * 2.4 * k, tint: rgba(0x8fd0ff, a), blend: Blend::Normal });
            }
            for seg in pts.windows(2) {
                out.push(Sprite::Line { a: seg[0], b: seg[1], width: w * k, tint: [1.0, 1.0, 1.0, a], blend: Blend::Normal });
            }
        }
    }
}

/// A closed polyline through `pts`.
fn ring(pts: &[(f32, f32)], width: f32, c: [f32; 4], glow_c: [f32; 4], out: &mut Vec<Sprite>) {
    for i in 0..pts.len() {
        let (a, b) = (pts[i], pts[(i + 1) % pts.len()]);
        out.push(Sprite::Line { a, b, width: width * 4.0, tint: glow_c, blend: Blend::Light });
        out.push(Sprite::Line { a, b, width, tint: c, blend: Blend::Normal });
    }
}

/// Dark Magician's circle, lying flat under the card (squashed to a third
/// of its height) and turning by `spin`.
fn magic_circle(cx: f32, cy: f32, k: f32, spin: f32, a: f32, seed: u32, out: &mut Vec<Sprite>) {
    if a <= 0.0 {
        return;
    }
    let c = rgba(0xc084fc, a);
    let g = rgba(0xa855f7, 0.22 * a);
    let p = |r: f32, ang: f32| (cx + (ang + spin).cos() * r * k, cy + (ang + spin).sin() * r * k * 0.32);
    for (r, w) in [(250.0, 3.0), (212.0, 3.0), (120.0, 2.0)] {
        let pts: Vec<_> = (0..72).map(|i| p(r, i as f32 / 72.0 * 2.0 * PI)).collect();
        ring(&pts, w * k, c, g, out);
    }
    for start in [-PI / 2.0, PI / 2.0] {
        let pts: Vec<_> = (0..3).map(|i| p(200.0, start + i as f32 * 2.0 * PI / 3.0)).collect();
        ring(&pts, 3.0 * k, c, g, out);
    }
    // Rune marks round the band between the outer rings: a few strokes
    // each, the same every time.
    let rune = rgba(0xe9d5ff, a);
    for i in 0..40u32 {
        let ang = i as f32 / 40.0 * 2.0 * PI;
        let strokes = 2 + (rnd(seed, i, 60) * 2.0) as u32;
        for j in 0..strokes {
            let r = |n| rnd(seed, i * 8 + j, n);
            // Points within the mark's box: radius 221..241, a few degrees wide.
            let q = |u: f32, v: f32| p(221.0 + v * 20.0, ang + (u - 0.5) * 0.06);
            let a1 = q((r(1) * 3.0).floor() / 2.0, (r(2) * 3.0).floor() / 2.0);
            let a2 = q((r(3) * 3.0).floor() / 2.0, (r(4) * 3.0).floor() / 2.0);
            if a1 != a2 {
                out.push(Sprite::Line { a: a1, b: a2, width: 1.6 * k, tint: rune, blend: Blend::Normal });
            }
        }
    }
}

/// Exodia's seal: two circles and a five-pointed star.
fn seal((cx, cy): (f32, f32), k: f32, spin: f32, c: [f32; 4], out: &mut Vec<Sprite>) {
    let g = fade(rgba(0xffb800, 1.0), 0.2 * c[3]);
    let p = |r: f32, ang: f32| (cx + (ang + spin).cos() * r * k, cy + (ang + spin).sin() * r * k);
    for (r, w) in [(300.0, 3.0), (270.0, 1.5)] {
        let pts: Vec<_> = (0..90).map(|i| p(r, i as f32 / 90.0 * 2.0 * PI)).collect();
        ring(&pts, w * k, c, g, out);
    }
    let star: Vec<_> = (0..5).map(|i| p(300.0, -PI / 2.0 + i as f32 * 4.0 * PI / 5.0)).collect();
    ring(&star, 3.0 * k, c, g, out);
}

/// Exodia's four chains across the card, snapping one by one.
fn chains(t: f32, f: &Frame, seed: u32, alpha: f32, out: &mut Vec<Sprite>) {
    let [x, y, w, h] = AC;
    let lines = [
        (x - 70.0, y + 40.0, x + w + 70.0, y + h - 40.0),
        (x + w + 70.0, y + 40.0, x - 70.0, y + h - 40.0),
        (x - 90.0, y + h * 0.3, x + w + 90.0, y + h * 0.3),
        (x - 90.0, y + h * 0.72, x + w + 90.0, y + h * 0.72),
    ];
    let k = f.k;
    let shown = alpha * tween(t, 0.4, 0.0, 1.0, ease);
    for (i, &(x1, y1, x2, y2)) in lines.iter().enumerate() {
        let len = ((x2 - x1).powi(2) + (y2 - y1).powi(2)).sqrt();
        let (ux, uy) = ((x2 - x1) / len, (y2 - y1) / len);
        let ang = uy.atan2(ux);
        let n = (len / 22.0).round() as usize;
        let snap = t - EXODIA_SNAPS[i];
        // Each half flies off its own way and fades (ease-in, 0.7s).
        let off = |half: usize| {
            if snap < 0.0 {
                return (0.0, 0.0, 1.0);
            }
            let e = bezier(0.42, 0.0, 1.0, 1.0, snap / 0.7);
            let dir = if half == 0 { -1.0 } else { 1.0 };
            (dir * ux * 160.0 * e, (dir * uy * 160.0 + 140.0) * e, 1.0 - e)
        };
        for j in 0..n {
            let p = (j as f32 + 0.5) / n as f32;
            let half = (p >= 0.5) as usize;
            let (dx, dy, a) = off(half);
            if a <= 0.0 {
                continue;
            }
            let (cx, cy) = f.at(x1 + (x2 - x1) * p + dx, y1 + (y2 - y1) * p + dy);
            let (rx, ry) = (14.0 * k, if j % 2 == 1 { 3.5 } else { 8.0 } * k);
            let pts: Vec<_> = (0..14)
                .map(|m| {
                    let a = m as f32 / 14.0 * 2.0 * PI;
                    let (ex, ey) = (a.cos() * rx, a.sin() * ry);
                    (cx + ex * ang.cos() - ey * ang.sin(), cy + ex * ang.sin() + ey * ang.cos())
                })
                .collect();
            ring(&pts, 4.0 * k, rgba(0xe8c766, a * shown), rgba(0xffb800, 0.12 * a * shown), out);
        }
        if snap >= 0.0 {
            let (mx, my) = f.at((x1 + x2) / 2.0, (y1 + y2) / 2.0);
            Burst { x: mx, y: my, n: 26, speed: 300.0 * k, life: 0.7, size: 1.6 * k, colors: &[0xfff2b3, 0xffd34d], g: 300.0 * k, a: alpha, seed: seed ^ (i as u32 * 31), ..Default::default() }.draw(snap, out);
        }
    }
}

/// The popup's words: kicker, name, tag line and stats counting up (and
/// Exodia's pieces), and the way out.
pub fn popup_text(ace: Ace, name: &str, atk: i32, def: i32, t: f32, alpha: f32, f: &Frame) -> Div {
    let (hex, kick, tag) = ace.words();
    let k = f.k;
    let lead = theme::c(hex);
    let e = t - ace.text_at();
    let shown = (e / 0.4).clamp(0.0, 1.0);
    let slide = 40.0 * (1.0 - bezier(0.2, 1.0, 0.3, 1.0, shown));
    let count = |to: i32| {
        let c = (e / 0.9).clamp(0.0, 1.0);
        let v = (to as f32 * (1.0 - (1.0 - c).powi(3))).round() as i32;
        let s = v.to_string();
        // Thousands with a comma, as the mockup's toLocaleString.
        if s.len() > 3 { format!("{},{}", &s[..s.len() - 3], &s[s.len() - 3..]) } else { s }
    };
    let stat = |label: &'static str, v: String| {
        h_flex()
            .items_baseline()
            .gap(px(8.0 * k))
            .child(div().font_family(theme::MONO).text_size(px(14.0 * k)).text_color(theme::fg().opacity(0.6)).child(label))
            .child(cy::title(v, 34.0 * k).font_weight(FontWeight::BOLD).text_color(lead))
    };
    let (tx, ty) = f.at(660.0 + slide, 230.0);
    let mut words = v_flex()
        .absolute()
        .left(px(tx))
        .top(px(ty))
        .w(px(560.0 * k))
        .opacity(alpha * shown)
        .child(
            h_flex()
                .gap(px(6.0 * k))
                .font_family(theme::MONO)
                .text_size(px(14.0 * k))
                .child(div().text_color(theme::mg()).child("//"))
                .child(cy::spaced(&kick.to_uppercase(), 14.0 * k, 0.22).text_color(lead)),
        )
        .child(div().mt(px(10.0 * k)).mb(px(14.0 * k)).child(chroma(name, 50.0 * k, 3.0 * k, theme::c(0xffffff)).whitespace_normal()))
        .child(div().font_family(theme::BODY).text_size(px(18.0 * k)).mb(px(22.0 * k)).text_color(theme::fg().opacity(0.8)).child(tag))
        .child(h_flex().gap(px(28.0 * k)).child(stat("ATK", count(atk))).child(stat("DEF", count(def))));
    if ace == Ace::Exodia {
        let blink = if e < 0.9 { [0.0, 1.0, 0.3, 1.0][((e / 0.9) * 4.0) as usize % 4] } else { 1.0 };
        words = words.child(h_flex().mt(px(18.0 * k)).gap(px(8.0 * k)).children((0..5).map(|i| {
            let on = i == 0;
            let gold = theme::c(0xffd34d);
            div()
                .w(px(44.0 * k))
                .h(px(10.0 * k))
                .border_1()
                .border_color(gold.opacity(0.4))
                .bg(if on { gold.opacity(blink) } else { gold.opacity(0.15) })
        })));
    }
    let (hx, hy) = (f.w - 30.0 * k, f.h - 22.0 * k);
    div()
        .absolute()
        .inset_0()
        .child(words)
        .child(
            div()
                .absolute()
                .right(px(f.w - hx))
                .bottom(px(f.h - hy))
                .opacity(alpha)
                .font_family(theme::MONO)
                .text_size(px(13.0 * k))
                .text_color(theme::fg().opacity(0.5))
                .child("CLICK OR Z TO CONTINUE"),
        )
}

#[cfg(test)]
mod tests {
    // Not `super::*`: gpui's `test` macro would shadow the built-in one.
    use std::f32::consts::PI;

    use duel_core::Rarity;

    use super::{Ace, Burst, badge, ease, ease_in_out, ease_out, pre_secs, shake, tremble, turn};

    #[test]
    fn easing_hits_its_ends() {
        for e in [ease, ease_in_out, ease_out] {
            assert!(e(0.0).abs() < 1e-3 && (e(1.0) - 1.0).abs() < 1e-3);
        }
        assert!((turn(1.0) - PI).abs() < 1e-3);
    }

    #[test]
    fn shakes_settle() {
        assert_eq!(shake(3, 0.6, 7.0, 0.46), (0.0, 0.0, 0.0));
        let (x, y, _) = shake(3, 0.01, 7.0, 0.46);
        assert!(x.abs() <= 7.0 && y.abs() <= 7.0);
        let (x, y, a) = tremble(0.0, 2.0, 0.11);
        assert!(x.abs() < 1e-6 && y.abs() < 1e-6 && a.abs() < 1e-6);
    }

    #[test]
    fn bursts_are_repeatable_and_die_out() {
        let b = Burst { n: 20, seed: 9, ..Default::default() };
        let (mut a, mut c) = (Vec::new(), Vec::new());
        b.draw(0.3, &mut a);
        b.draw(0.3, &mut c);
        assert_eq!(a, c);
        assert!(!a.is_empty());
        a.clear();
        b.draw(1.01, &mut a);
        assert!(a.is_empty());
    }

    #[test]
    fn aces_by_name() {
        assert_eq!(Ace::of("Blue-Eyes White Dragon"), Some(Ace::BlueEyes));
        assert_eq!(Ace::of("Dark Magician"), Some(Ace::DarkMagician));
        assert_eq!(Ace::of("Dark Magician Girl"), None);
        assert!(Ace::Exodia.lasts() > Ace::Exodia.text_at());
    }

    #[test]
    fn rarities_grow() {
        let order = [Rarity::Common, Rarity::ShortPrint, Rarity::Rare, Rarity::Super, Rarity::Ultra, Rarity::Secret];
        assert!(order.windows(2).all(|w| pre_secs(w[0]) <= pre_secs(w[1])));
        assert_eq!(badge(Rarity::Common), None);
        assert_eq!(badge(Rarity::Secret), Some("ScR"));
    }
}
