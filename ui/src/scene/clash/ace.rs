//! An ace's entrance (the mockup's Cut-in and meteor, `card-fx-picks.js` in
//! `docs/design/ui-themes/`; timed by `fx::ace`): its artwork crosses the
//! screen with its name, Level and ATK/DEF; then its own kind of Summon
//! begins, a meteor bursts out of that and comes down in its zone. The trail
//! has the Summon's colour, the landing the monster's Attribute.

use super::cast::GRAVE;
use super::summon::*;
use super::*;
use crate::fx::{Ace, Arrival, Arrive, Element, Summon, face};
use crate::scene::text::{Align, Face, Font};

const GOLD: Rgb = hex(0xffd34d);
const INK: Rgb = hex(0x031823);
const DARK: Rgb = hex(0x020a10);
/// How far the field steps back.
pub(super) const DIM: f32 = 0.55;

/// What a cut-in shows.
#[derive(Debug, Clone, PartialEq)]
pub struct CutIn {
    pub card: duel_core::CardId,
    pub name: String,
    pub level: u8,
    /// Below 0: "?".
    pub atk: i32,
    pub def: i32,
}

/// An Attribute's lights (a god's are gold).
pub(super) fn glow(e: Element) -> Lights {
    match e {
        Element::Dark => lights(Some("dark")),
        Element::Light => lights(Some("light")),
        Element::Fire => lights(Some("fire")),
        Element::Water => lights(Some("water")),
        Element::Wind => lights(Some("wind")),
        Element::Earth => lights(Some("earth")),
        Element::Divine => Lights { a: hex(0xffcf3b), b: hex(0xfff3b0), c: WHITE },
    }
}

/// A name on two lines, broken where they come out most even.
fn two(name: &str) -> [String; 2] {
    let name = name.to_uppercase().replace(" - ", " ");
    let words: Vec<&str> = name.split(' ').collect();
    (1..words.len())
        .map(|i| [words[..i].join(" "), words[i..].join(" ")])
        .min_by_key(|l| l[0].chars().count().max(l[1].chars().count()))
        .unwrap_or([String::new(), name])
}

/// What of the convex `pts` is inside the convex `of` (its corners clockwise
/// on the screen).
pub(super) fn within(pts: &[P2], of: &[P2]) -> Vec<P2> {
    let mut out = pts.to_vec();
    for i in 0..of.len() {
        let (a, b) = (of[i], of[(i + 1) % of.len()]);
        let side = |p: P2| (b.0 - a.0) * (p.1 - a.1) - (b.1 - a.1) * (p.0 - a.0);
        let from = std::mem::take(&mut out);
        for (j, &p) in from.iter().enumerate() {
            let q = from[(j + 1) % from.len()];
            let (u, v) = (side(p), side(q));
            if u >= 0.0 {
                out.push(p);
            }
            if u * v < 0.0 {
                let k = u / (u - v);
                out.push((lerp(p.0, q.0, k), lerp(p.1, q.1, k)));
            }
        }
    }
    out
}

/// How dark the field is behind a cut-in, `ms` in. (Its Summon goes on from
/// there.)
pub(super) fn dim(ms: f32) -> f32 {
    DIM * out_cubic(seg(ms * 1.25, 0.0, 200.0))
}

/// Draw items for a cut-in's band, `ms` in, for the overlayer
/// (`scene::Frame::over`). `art`: the card's artwork.
#[allow(clippy::too_many_arguments)]
pub fn cut_in(v: &CutIn, ms: f32, l: Lights, cam: &Camera, t: &Textures, dot: TexId, art: Option<TexId>, font: &mut Font) -> Vec<DrawItem> {
    let k = cam.height / 800.0;
    let mut d = Draw { cam, t, dot, k, tokens: &[], items: Vec::new() };
    let t = ms * 1.25;
    let (o, c) = (out_cubic(seg(t, 0.0, 200.0)), in_cubic(seg(t, 1240.0, 1400.0)));
    if o * (1.0 - c) <= 0.003 {
        return d.items;
    }
    // In the mockup's pixels, the screen `w` wide.
    let w = cam.width / k;
    let half = 176.0 * o * (1.0 - c);
    let (y0, y1) = (390.0 - half, 390.0 + half);
    let band = [(0.0, y0 + 34.0), (w, y0 - 34.0), (w, y1 - 34.0), (0.0, y1 + 34.0)];
    let on = |p: P2| (p.0 * k, p.1 * k);
    d.poly(&band.map(on), INK, 1.0, Blend::Normal);

    let size = 940.0 + t * 0.05;
    let x = lerp(620.0, 380.0, out_cubic(seg(t, 0.0, 420.0))) - (t - 420.0) * 0.03 + (w - 1280.0);
    let y = (390.0 - size * face(v.card)).clamp(566.0 - size, 214.0);
    let rect = |x0: f32, y0: f32, x1: f32, y1: f32| [(x0, y0), (x1, y0), (x1, y1), (x0, y1)];
    if let Some(art) = art {
        let verts = within(&rect(x, y, x + size, y + size), &band);
        if verts.len() > 2 {
            d.items.push(DrawItem::Poly {
                verts: verts.iter().map(|&p| (cam.clip_screen(p.0 * k, p.1 * k), [(p.0 - x) / size, (p.1 - y) / size])).collect(),
                tex: Some(art),
                tint: [1.0; 4],
                blend: Blend::Normal,
            });
        }
    }
    // It comes out of the dark on the left.
    for i in 0..30 {
        let (a, b) = (x - 1.0 + i as f32 * 10.0, x + (i + 1) as f32 * 10.0);
        let q: Vec<P2> = within(&rect(a, 0.0, b, 800.0), &band).into_iter().map(on).collect();
        d.poly(&q, INK, 1.0 - (i as f32 + 0.5) / 30.0, Blend::Normal);
    }
    for i in 0..40u32 {
        let r = |n| rnd(91, i, n);
        let q = (r(1) * 1900.0 - t * (1.4 + r(2) * 2.0)).rem_euclid(w + 620.0) - 300.0;
        let y = lerp(180.0, 600.0, r(3));
        let q: Vec<P2> = within(&rect(q, y, q + 120.0 + r(0) * 300.0, y + 1.0 + r(4) * 3.0), &band).into_iter().map(on).collect();
        d.poly(&q, if i % 3 > 0 { l.a } else { WHITE }, 0.22, Blend::Light);
    }
    for y in [y0, y1] {
        let (a, b) = (on((0.0, y + 34.0)), on((w, y - 34.0)));
        d.line(a, b, 10.0, l.a, 0.4);
        d.line(a, b, 2.5, WHITE, 1.0);
    }

    // The words, leaning with the band.
    let a = seg(t, 160.0, 300.0) * (1.0 - c);
    let slide = lerp(-40.0, 60.0, out_cubic(seg(t, 160.0, 380.0)));
    let lean = |(x, y): P2| (slide + x - 0.1 * y, y - 0.053 * x);
    let name = two(&v.name);
    let long = name.iter().map(|s| font.width_in(Face::Display, s, 42.0 * k)).fold(1.0, f32::max) / k;
    let size = 42.0 * (640.0 / long).min(1.0);
    let say = |n: i32| if n < 0 { "?".to_string() } else { n.to_string() };
    let words = [
        (name[0].clone(), size, 372.0, l.a),
        (name[1].clone(), size, 420.0, WHITE),
        (format!("ATK {} / DEF {}", say(v.atk), say(v.def)), 22.0, 474.0, GOLD),
    ];
    for (text, size, y, c) in &words {
        let glyphs = font.text_in(Face::Display, text, size * k, 40.0 * k, y * k, Align::Left, [1.0; 4]);
        let edge = (0..8).map(|i| (i as f32 / 4.0 * PI).sin_cos()).map(|(s, co)| ((co * 3.5, s * 3.5), DARK, 0.8));
        for (by, c, al) in edge.chain([((0.0, 0.0), *c, 1.0)]) {
            for g in &glyphs {
                let DrawItem::Screen { rect: [x0, y0, x1, y1], uv: [u0, v0, u1, v1], tex, .. } = g else { continue };
                let v = |x: f32, y: f32, uv: [f32; 2]| {
                    let p = lean((x / k + by.0, y / k + by.1));
                    (cam.clip_screen(p.0 * k, p.1 * k), uv)
                };
                d.items.push(DrawItem::Poly {
                    verts: vec![v(*x0, *y0, [*u0, *v0]), v(*x1, *y0, [*u1, *v0]), v(*x1, *y1, [*u1, *v1]), v(*x0, *y1, [*u0, *v1])],
                    tex: *tex,
                    tint: [c[0], c[1], c[2], al * a],
                    blend: Blend::Normal,
                });
            }
        }
    }
    // Its Level stars, landing one by one.
    for i in 0..v.level {
        let u = t - 380.0 - i as f32 * 50.0;
        if u < 0.0 {
            continue;
        }
        let e = seg(u, 0.0, 160.0);
        let (x, r) = (56.0 + i as f32 * 36.0, 15.0 * out_back(e) * (1.0 + 1.6 * (1.0 - e)));
        let mut star = vec![on(lean((x, 324.0)))];
        star.extend((0..=10).map(|j| {
            let (s, co) = (-FRAC_PI_2 + j as f32 * PI / 5.0).sin_cos();
            let r = if j % 2 == 1 { r * 0.45 } else { r };
            on(lean((x + co * r, 324.0 + s * r)))
        }));
        d.poly(&star, GOLD, a, Blend::Normal);
        d.dot(star[0], 30.0, GOLD, env(u, 0.0, 80.0, 100.0, 320.0) * a);
    }
    d.items
}

impl Draw<'_> {
    /// A wave running out over the field.
    pub(super) fn shock(&mut self, t: f32, x: f32, y: f32, r: f32, c: Rgb, a: f32, w: f32) {
        let k = seg(t, 0.0, 520.0);
        if k > 0.0 && k < 1.0 {
            self.ring(x, y, r * out_cubic(k), c, w, a * (1.0 - k));
        }
    }

    /// A column of light standing on the field, fading upward.
    fn pillar(&mut self, x: f32, y: f32, r: f32, h: f32, l: Lights, a: f32) {
        if a <= 0.003 {
            return;
        }
        let (px, py) = self.px(v3(x, y, 0.0));
        let (r, h) = (r * self.k, h * self.k);
        const N: usize = 48;
        for (wide, c, al) in [(1.0, l.a, 0.55), (0.45, l.c, 0.8)] {
            let half = |j: usize| r * wide * (1.0 - 0.2 * j as f32 / N as f32);
            for j in 0..N {
                let (y0, y1) = (py - h * j as f32 / N as f32, py - h * (j + 1) as f32 / N as f32);
                self.poly(&[(px - half(j), y0), (px - half(j + 1), y1), (px + half(j + 1), y1), (px + half(j), y0)], c, a * al * (1.0 - (j as f32 + 0.5) / N as f32), Blend::Light);
            }
        }
        self.dot((px, py), r / self.k * 1.6, l.a, a * 0.6);
    }

    /// Rubble thrown up, tumbling.
    fn rubble(&mut self, at: P2, t: f32, n: u32, speed: f32, size: f32, colors: &[Rgb], seed: u32) {
        let s = t / 1000.0;
        for i in 0..n {
            let r = |m| rnd(seed, i, m);
            let life = 0.9 * (0.6 + 0.4 * r(0));
            if s < 0.0 || s >= life {
                continue;
            }
            let (sn, cs) = (-FRAC_PI_2 + (r(1) - 0.5) * 2.2).sin_cos();
            let v = speed * (0.3 + 0.7 * r(2)) * self.k;
            let (x, y) = (at.0 + cs * v * s, at.1 + sn * v * s + 550.0 * self.k * s * s);
            let half = size * (0.6 + r(3)) * self.k;
            let q0 = r(4) * TAU + (r(5) - 0.5) * 16.0 * s;
            let pts: Vec<P2> = (0..5).map(|j| (q0 + j as f32 / 5.0 * TAU).sin_cos()).enumerate().map(|(j, (s, c))| (x + c * half * (0.7 + 0.5 * r(6 + j as u32)), y + s * half)).collect();
            self.poly(&pts, colors[i as usize % colors.len()], (1.0 - s / life).min(0.4) / 0.4, Blend::Normal);
        }
    }

    /// It lands in the zone round (`x`, `y`), by its Attribute.
    fn landing(&mut self, t: f32, e: Element, x: f32, y: f32) {
        if !(0.0..1000.0).contains(&t) {
            return;
        }
        let l = glow(e);
        let at = self.px(v3(x, y, 10.0 / PX));
        // Round the zone: `q` the angle, `r` how far, `z` how high.
        let round = |q: f32, r: f32, z: f32| v3(x + q.cos() * r / PX, y + q.sin() * r / PX, z / PX);
        self.rubble(at, t, 30, 720.0, 5.0, &[hex(0x5d6b78), hex(0x8a98a5), l.a], 6);
        match e {
            Element::Earth => {
                self.rubble(at, t, 46, 900.0, 8.0, &[hex(0x6b5a45), hex(0xa5865c), hex(0x3f3a35)], 16);
                let h = 74.0 * out_cubic(seg(t, 0.0, 120.0)) * (1.0 - in_cubic(seg(t, 420.0, 800.0)));
                for i in (0..9).filter(|_| h > 1.0) {
                    let q = i as f32 / 9.0 * TAU;
                    let (a, b, c) = (round(q - 0.14, 92.0, 0.0), round(q + 0.14, 92.0, 0.0), round(q, 104.0, h));
                    let [a, b, c] = [a, b, c].map(|p| self.px(p));
                    self.poly(&[a, b, c], hex(0x4b4238), 1.0, Blend::Normal);
                    self.solid(a, c, 1.6, l.b, 0.8);
                    self.solid(c, b, 1.6, l.b, 0.8);
                }
            }
            Element::Fire => {
                let a = env(t, 0.0, 60.0, 350.0, 800.0);
                for i in 0..16u32 {
                    let q = i as f32 / 16.0 * TAU;
                    let h = 130.0 * env(t, 0.0, 120.0, 300.0, 800.0) * (0.6 + rnd(i, (t / 45.0) as u32, 0) * 0.5);
                    for j in 0..5 {
                        let p = self.px(round(q, 88.0, h * j as f32 / 4.0));
                        let r = 34.0 * (1.0 - j as f32 / 6.0);
                        self.flame(p, r, if j < 3 { l.a } else { hex(0xff3b14) }, a * 0.8);
                        if j < 2 {
                            self.dot(p, r * 0.6, l.b, a * 0.7);
                        }
                    }
                }
            }
            Element::Water => {
                self.burst(t / 1000.0, &Burst { at, n: 70, speed: 760.0, dir: -FRAC_PI_2, spread: 1.5, life: 0.9, size: 3.4, fall: 1100.0, streaks: false, seed: 21 }, &[l.a, l.b, WHITE]);
                for i in 0..3 {
                    self.shock(t - i as f32 * 110.0, x, y, 330.0 - i as f32 * 60.0, l.a, 1.0, 9.0);
                }
            }
            Element::Wind => {
                for i in 0..6 {
                    let k = env(t, 0.0, 140.0, 300.0, 820.0);
                    let q0 = t / 110.0 + i as f32 * TAU / 6.0;
                    let pts: Vec<P2> = (0..16).map(|j| j as f32).map(|j| self.px(round(q0 + j * 0.13, (46.0 + j * 6.0) * (1.0 + t / 620.0), 12.0 + j * 9.0 * k))).collect();
                    for p in pts.windows(2) {
                        self.line(p[0], p[1], 4.0, if i % 2 == 0 { l.c } else { l.a }, k * 0.9);
                    }
                }
            }
            Element::Light => {
                self.pillar(x, y, 58.0, 700.0, l, env(t, 0.0, 50.0, 110.0, 420.0));
                self.burst(t / 1000.0, &Burst { at, n: 40, speed: 620.0, dir: 0.0, spread: TAU, life: 0.7, size: 3.0, fall: 0.0, streaks: true, seed: 23 }, &[l.a, l.b, WHITE]);
            }
            Element::Dark => {
                for i in 0..34u32 {
                    let st = rnd(51, i, 0) * 300.0;
                    let k = seg(t, st, st + 640.0);
                    if k > 0.0 && k < 1.0 {
                        let p = self.px(round(rnd(51, i, 1) * TAU + k * 1.4, 60.0 + 90.0 * k, 150.0 * k));
                        self.flame(p, 46.0 * (1.0 - k * 0.4), if i % 3 > 0 { hex(0x5a1fa0) } else { l.b }, 0.55 * (k * PI).sin());
                    }
                }
            }
            Element::Divine => {
                self.pillar(x, y, 90.0, 800.0, l, env(t, 0.0, 40.0, 400.0, 900.0));
                for i in 0..6u32 {
                    let u = t - i as f32 * 70.0;
                    if u > 0.0 && u < 240.0 {
                        let r = |n| rnd(7, i, n) - 0.5;
                        let from = (at.0 + r(0) * 700.0 * self.k, -40.0);
                        let to = (at.0 + r(1) * 260.0 * self.k, at.1 + r(2) * 90.0 * self.k);
                        self.lightning(from, to, i + (u / 60.0) as u32 * 7, if i % 2 == 1 { l.a } else { hex(0xff6a3b) }, 1.0 - u / 240.0);
                    }
                }
            }
        }
    }

    /// The meteor from `a` to `b`, `e` of the way, its tail behind it.
    fn trail(&mut self, e: f32, a: P2, b: P2, r: f32, l: Lights, own: Lights) {
        for i in (0..19u32).rev() {
            let q = (e - i as f32 * 0.03 * (0.6 + e)).clamp(0.0, 1.0);
            let shake = (rnd((e * 40.0) as u32, i, 0) - 0.5) * 8.0 * self.k;
            let p = (lerp(a.0, b.0, q) + shake, lerp(a.1, b.1, q));
            let left = 1.0 - i as f32 / 20.0;
            if i < 2 {
                self.dot(p, r * 0.5, WHITE, 1.0);
            } else {
                self.flame(p, r * (1.0 - i as f32 / 21.0), [own.a, l.a, l.b][i as usize % 3], 0.55 * left);
                self.dot(p, r * 0.6 * left, own.b, 0.3 * left);
            }
        }
    }

    /// The Tributes stack in the zone, the monster sinks into them and leaves
    /// from the top; it breaks them as it lands. Where it leaves from.
    fn altar(&mut self, s: &Summon, c: &Arrival, t: f32, from: Option<Pose>) -> Pose {
        let (go, hit) = (s.leaves(), s.hit());
        let rest = lying(c.at, c.defense, false);
        let (x, y) = (rest.p.x, rest.p.y);
        let on = |z: f32, turn: f32| {
            let p = lying(c.at, false, false);
            Pose { p: v3(x, y, z / PX), rz: p.rz + turn, ..p }
        };
        for (i, w) in s.used.iter().enumerate() {
            let k = i as f32;
            let stack = on(10.0 + k * 9.0, if i % 2 == 1 { 0.12 } else { -0.1 });
            if t < hit {
                let p = between(was(s, &w.ghost), stack, in_out(seg(t, k * 80.0, 340.0 + k * 80.0)), 60.0);
                self.card(self.face(w.ghost.at, w.ghost.card, w.ghost.token_from), p, 0.7 * env(t, 420.0, go, go + 40.0, go + 300.0), seg(t, 300.0, go), TRIBUTE.a);
            } else {
                self.wreck(w, stack, t - hit, if i % 2 == 1 { 1.0 } else { -1.0 }, TRIBUTE);
            }
        }
        let top = Pose { s: 0.9, ..on(16.0 + s.used.len() as f32 * 9.0, 0.0) };
        if t < go {
            let e = in_out(seg(t, 260.0, 620.0));
            self.card(self.near(c.at, c.card), between(from.unwrap_or(held_up(c.at, 200.0, 1.0, 1.2, false)), top, e, 120.0), in_cubic(e), 1.0, TRIBUTE.a);
        }
        self.pillar(x, y, 50.0, 420.0, TRIBUTE, env(t, 520.0, go, go + 40.0, go + 260.0));
        top
    }

    /// A gate opens where it comes from, and it rises out of it.
    fn summoned_from(&mut self, a: Ace, c: &Arrival, t: f32, from: Option<Pose>, l: Lights, go: f32) -> Pose {
        // Out of the hand: before it, on the field's edge.
        let side = if c.at.player == HUMAN { 1.0 } else { -1.0 };
        let at = match (from, a.out_of) {
            (Some(h), _) => (h.p.x, 2.15 * side),
            (_, r) => zone_rect(r.unwrap_or(c.at)).map_or((0.0, 0.0), |z| z.center()),
        };
        let up = Pose { p: v3(at.0, at.1, 104.0 / PX), rx: FACE * 1.2, ry: 0.0, rz: 0.0, s: 1.2 };
        self.hole(v3(at.0, at.1, 0.012), 74.0 * out_back(seg(t, 0.0, 260.0)) * (1.0 - in_cubic(seg(t, go + 60.0, go + 260.0))), l, 1.0, t);
        self.motes(at.0, at.1, l, env(t, 100.0, 260.0, go, go + 160.0), t);
        let card = self.near(c.at, c.card);
        let mut rises = 200.0;
        if let Some(h) = from {
            rises = 290.0;
            if t < 280.0 {
                let into = Pose { p: v3(at.0, at.1, 0.02), rx: 0.0, ry: 0.0, rz: 0.0, s: 0.4 };
                self.card(card, between(h, into, in_cubic(seg(t, 60.0, 280.0)), 60.0), 0.0, 0.4, l.a);
            }
        }
        if t > rises && t < go {
            let k = out_cubic(seg(t, rises, 520.0));
            let p = Pose { p: v3(at.0, at.1, lerp(2.0, 104.0, k) / PX), s: lerp(0.25, 1.2, k), ..up };
            self.card(card, p, (1.0 - seg(t, rises, 480.0)).max(in_cubic(seg(t, 500.0, go))), 1.0, l.a);
        }
        up
    }

    /// An ace: its Summon, the meteor, the landing.
    pub(super) fn meteor(&mut self, v: &SummonView, a: Ace, ms: f32, start: Option<Placement>) {
        let s = &v.summon;
        let c = &s.cards[0];
        let (go, falls, hit) = (s.leaves(), s.falls(), s.hit());
        let big = if a.element == Element::Divine || v.level > 9 { 1.35 } else { 1.0 };
        let own = glow(a.element);
        let l = match s.how {
            Arrive::Tribute => TRIBUTE,
            Arrive::Ritual => RITUAL,
            Arrive::Revive => GRAVE,
            Arrive::Normal => if c.at.player == HUMAN { YOURS } else { THEIRS },
            _ => GATE,
        };
        let rest = lying(c.at, c.defense, false);
        let (x, y) = (rest.p.x, rest.p.y);
        self.screen(NIGHT, DIM * if a.cut_in && ms < hit { 1.0 } else { env(ms, 0.0, 200.0, hit, hit + 600.0) });
        if let Some(r) = s.spell {
            self.zone_glow(r, if s.how == Arrive::Ritual { RITUAL } else { SPELL }, env(ms, 0.0, 120.0, go, hit), 0.0);
        }

        // On the field: where it will land, then what it leaves there.
        self.ring(x, y, lerp(210.0, 46.0, in_cubic(seg(ms, falls - 100.0, hit))), own.a, 3.0, env(ms, falls - 100.0, falls + 40.0, hit - 30.0, hit));
        if a.element == Element::Dark {
            self.hole(v3(x, y, 0.011), 120.0 * out_cubic(seg(ms, hit, hit + 160.0)) * (1.0 - in_cubic(seg(ms, hit + 420.0, hit + 800.0))), own, 1.0, ms);
        }
        self.cracks(x, y, 330.0 * big * out_cubic(seg(ms, hit, hit + 110.0)), own, env(ms, hit - 5.0, hit + 10.0, hit + 250.0, hit + 900.0));

        let from = start.map(posed).or_else(|| c.from.map(|(n, _)| in_hand(c.at.player, n, s.hands[c.at.player])));
        let src = match s.how {
            Arrive::Tribute => self.altar(s, c, ms, from),
            Arrive::Fusion => {
                let mid = self.whirl(s, ms + Summon::WHIRL, ms);
                Pose { p: mid, rx: FACE, ry: 0.0, rz: 0.0, s: 1.0 }
            }
            Arrive::Ritual => self.stars(v, c, ms + Summon::STARS, ms, from),
            Arrive::Normal => {
                let up = held_up(c.at, 150.0, 0.8, 1.45, false);
                if ms < go {
                    self.zone_glow(c.at, l, 0.8 * env(ms, 60.0, 260.0, go, go + 100.0), 0.0);
                    self.card(self.near(c.at, c.card), between(from.unwrap_or(Pose { s: 0.4, ..up }), up, out_cubic(seg(ms, 0.0, 300.0)), 30.0), in_cubic(seg(ms, 280.0, go)), 1.0, l.a);
                }
                up
            }
            _ => self.summoned_from(a, c, ms, from.filter(|_| c.from.is_some()), l, go),
        };

        if ms >= hit - 20.0 {
            self.card(self.near(c.at, c.card), rest, 1.0 - seg(ms, hit + 20.0, hit + 350.0), 1.0 - seg(ms, hit + 300.0, hit + 850.0), own.a);
        }
        self.landing(ms - hit, a.element, x, y);
        let at = self.px(v3(x, y, 10.0 / PX));
        self.star(at, 330.0 * big * out_cubic(seg(ms, hit - 5.0, hit + 80.0)), own.a, env(ms, hit - 10.0, hit + 5.0, hit + 40.0, hit + 240.0));
        self.shock(ms - hit, x, y, 460.0 * big, own.a, 1.0, 7.0);
        self.shock(ms - hit - 90.0, x, y, 380.0, l.a, 0.8, 4.0);
        self.land(c.at, ms - hit, own, 2.0);

        // Up and off the screen, then down on its zone.
        let k = self.k;
        let mid = self.cam.width / 2.0;
        let out = self.px(src.p);
        if ms > go - 10.0 && ms < falls {
            let e = seg(ms, go - 10.0, go + 280.0).powf(1.5);
            self.trail(e, out, (lerp(out.0, mid, 0.3), -190.0 * k), 66.0, l, own);
        }
        if ms > falls && ms < hit {
            let away = if out.0 < mid - 40.0 * k { -220.0 } else if out.0 > mid + 60.0 * k { 260.0 } else { 160.0 };
            self.trail(seg(ms, falls, hit).powf(1.7), (mid + away * k, -190.0 * k), at, 90.0 * big, l, own);
        }
        self.screen(WHITE, 0.5 * (1.0 - seg(ms, hit, hit + 200.0)) * f32::from(ms >= hit));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_breaks_where_its_lines_are_most_even() {
        assert_eq!(two("Jinzo"), ["", "JINZO"]);
        assert_eq!(two("Blue-Eyes White Dragon"), ["BLUE-EYES", "WHITE DRAGON"]);
        assert_eq!(two("Dark Master - Zorc"), ["DARK", "MASTER ZORC"]);
    }

    #[test]
    fn only_what_is_inside_the_band_is_kept() {
        let band = [(0.0, 34.0), (100.0, 0.0), (100.0, 80.0), (0.0, 114.0)];
        assert_eq!(within(&band, &band).len(), 4);
        assert!(within(&[(0.0, 200.0), (50.0, 200.0), (50.0, 210.0)], &band).is_empty());
        let part = within(&[(40.0, -50.0), (60.0, -50.0), (60.0, 50.0), (40.0, 50.0)], &band);
        assert!(part.len() == 4 && part.iter().all(|p| p.1 > 10.0), "{part:?}");
    }

    #[test]
    fn a_cut_in_draws_and_leaves_nothing() {
        let Ok(mut font) = Font::load() else { return };
        let v = CutIn { card: 10000010, name: "The Winged Dragon of Ra".into(), level: 10, atk: -1, def: -1 };
        for (w, h) in [(1280.0, 800.0), (2560.0, 1080.0)] {
            let (cam, t) = (Camera::new(w, h), Textures::fake());
            let mut at = |ms| cut_in(&v, ms, glow(Element::Divine), &cam, &t, TexId::fake(9), Some(TexId::fake(8)), &mut font);
            assert!(at(600.0).len() > 100);
            assert!(at(1120.0).is_empty());
        }
    }

    #[test]
    fn every_ace_lands_in_its_zone_by_every_summon() {
        use Arrive::*;
        let (cam, t) = (Camera::new(1280.0, 800.0), Textures::fake());
        for e in [Element::Dark, Element::Light, Element::Fire, Element::Water, Element::Wind, Element::Earth, Element::Divine] {
            for how in [Normal, Tribute, Special, Revive, Flip, Fusion, Ritual] {
                for (player, out_of) in [(0, None), (1, Some(CardRef::new(1, Location::Deck, 0)))] {
                    let mut v = super::super::summon::tests::view(how, player, 1);
                    v.summon.ace = Some(Ace { element: e, out_of, cut_in: player == 0 });
                    if out_of.is_some() {
                        v.summon.cards[0].from = None;
                    }
                    let end = v.summon.dur().as_secs_f32() * 1000.0;
                    let mut last = Vec::new();
                    for i in 0..=60 {
                        let mut d = Draw { cam: &cam, t: &t, dot: TexId::fake(99), k: 1.0, tokens: &[], items: Vec::new() };
                        d.summon(&v, end * i as f32 / 60.0, None);
                        for i in &d.items {
                            if let DrawItem::Poly { verts, tint, .. } = i {
                                assert!(verts.iter().all(|(p, _)| p.iter().all(|x| x.is_finite())) && tint.iter().all(|x| x.is_finite()));
                            }
                        }
                        last = d.items;
                    }
                    let cards: Vec<_> = last.iter().filter_map(|i| if let DrawItem::Quad { corners, .. } = i { Some(corners) } else { None }).collect();
                    assert_eq!(cards.len(), 1, "{e:?} {how:?}: only the ace is left");
                    let (x, y) = zone_rect(v.summon.cards[0].at).unwrap().center();
                    let mid = cards[0].iter().fold(v3(0.0, 0.0, 0.0), |a, (v, _)| a + *v) * 0.25;
                    assert!((mid.x - x).abs() < 1e-3 && (mid.y - y).abs() < 1e-3 && mid.z < 0.03, "{e:?} {how:?} {mid:?}");
                }
            }
        }
    }
}
