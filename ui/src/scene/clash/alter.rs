//! What changes a monster already on the field (the mockup's Cord and
//! badge, Big number, Shield and swing, and Strings, `card-fx-picks.js`,
//! `card-fx.js` and `card-fx-ideas.js` in `docs/design/ui-themes/`), and
//! what stays on it after: the badge of its Equip Cards, the strings of one
//! taken, and the wiring to its Equip Cards while it's pointed at.

use super::summon::{FACE, FLIP, NIGHT, SPELL, THEIRS, YOURS, between, lying};
use super::*;
use crate::fx::{Body, Control, Equipped, StatChange, Turned};
use crate::scene::layout;
use crate::scene::text::{Align, Face, Font};

/// Green for your Equip Cards, red for the opponent's.
const MINE: Lights = SPELL;
const FOES: Lights = Lights { a: hex(0xff2d4f), b: hex(0xff9aab), c: hex(0xfff0f2) };
const STRING: Lights = Lights { a: hex(0xff3fa8), b: hex(0xffd6ec), c: WHITE };
const UP: Rgb = hex(0xa8ff3e);
const DOWN: Rgb = hex(0xff2d4f);
/// Where the artwork is on a card's face: its middle, and half its width
/// and height there.
const ART: (f32, f32, f32, f32) = (0.5, 0.45, 0.36, 0.25);

pub(super) fn side(r: CardRef) -> Lights {
    if r.player == HUMAN { MINE } else { FOES }
}

/// Which way a number went.
fn way(n: i32) -> Rgb {
    match n.signum() {
        1 => UP,
        -1 => DOWN,
        _ => CYAN,
    }
}

/// Where a monster's equip badge sits: its card's top right corner.
pub(super) fn badge_at(r: CardRef, low: bool) -> Vec3 {
    let (x, y) = zone_rect(r).map_or((0.0, 0.0), |z| z.center());
    v3(x + 47.0 / PX, y - if low { 14.0 } else { 44.0 } / PX, 6.0 / PX)
}

/// The middle of the edge of an Equip Card that faces the monsters.
fn rim(r: CardRef) -> Vec3 {
    let (x, y) = zone_rect(r).map_or((0.0, 0.0), |z| z.center());
    v3(x, y - 30.0 / PX * if r.player == HUMAN { 1.0 } else { -1.0 }, 4.0 / PX)
}

/// The badge on a monster with Equip Cards, as it is shown now.
#[derive(Debug, Clone, PartialEq)]
pub struct Badge {
    pub at: CardRef,
    pub low: bool,
    pub equips: Vec<crate::fx::Worn>,
}

/// An Equip Card gone: its cord snaps back to the monster, `ms` in.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Snap {
    pub from: CardRef,
    pub to: CardRef,
    pub ms: f32,
}

/// What is pointed at: a monster's Equip Cards, or an Equip Card's monster.
#[derive(Debug, Clone, PartialEq)]
pub struct Wiring {
    pub at: CardRef,
    pub defense: bool,
    pub low: bool,
    /// Each Equip Card's zone, and what it does in short.
    pub equips: Vec<(CardRef, String)>,
    /// What they do together (more than one of them).
    pub total: String,
}

/// What is always there, apart from any effect playing.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Standing {
    pub badges: Vec<Badge>,
    pub snap: Option<Snap>,
    pub wiring: Option<Wiring>,
    /// Monsters under the control of one who doesn't own them: where, in
    /// Defense Position or not.
    pub borrowed: Vec<(CardRef, bool)>,
    /// The Third Gate's count, and of how many.
    pub count: Option<(u32, u32)>,
}

impl Standing {
    pub fn is_empty(&self) -> bool {
        self.badges.is_empty() && self.snap.is_none() && self.wiring.is_none() && self.borrowed.is_empty() && self.count.is_none()
    }
}

/// Draw items for what stands on the field, under any effect playing.
pub fn draw_standing(s: &Standing, cam: &Camera, t: &Textures, dot: TexId, font: &mut Font) -> Vec<DrawItem> {
    let mut d = Draw { cam, t, dot, k: cam.height / 800.0, tokens: &[], items: Vec::new() };
    if let Some((n, of)) = s.count {
        super::sigil::own::marks(&mut d, font, n, of, f32::MAX, 0.75);
    }
    for &(r, defense) in &s.borrowed {
        d.held_strings(lying(r, defense, false));
    }
    if let Some(w) = &s.wiring {
        d.wires(w);
    }
    for b in &s.badges {
        let snapped = s.snap.filter(|x| x.to == b.at).map_or(0.0, |x| env(x.ms, 220.0, 250.0, 260.0, 350.0));
        let at = d.px(badge_at(b.at, b.low));
        let parts: Vec<(Lights, f32)> = b.equips.iter().map(|e| (side(e.0), 1.0)).collect();
        let r = badge_r(parts.len()) * (1.0 + 0.35 * snapped);
        d.badge(at, r, &parts, single(&b.equips), 1.0, 0.0, 1.0);
        if parts.len() > 1 {
            let n = parts.len().to_string();
            d.text(font, &n, digits(r, parts.len()), at, WHITE);
        }
    }
    if let Some(x) = s.snap {
        let k = in_cubic(seg(x.ms, 0.0, 240.0));
        let pts = d.cord(rim(x.from), badge_at(x.to, false), k, 1.0, 0.09 * k);
        d.wire(&pts, FOES, env(x.ms, 0.0, 30.0, 220.0, 260.0));
    }
    if let Some(w) = &s.wiring {
        for (r, does) in w.equips.iter().filter(|e| !e.1.is_empty()) {
            let (x, y) = zone_rect(*r).map_or((0.0, 0.0), |z| z.center());
            let at = d.px(v3(x, y + 0.2, 0.03));
            d.tag(font, does, at, side(*r));
        }
        if !w.total.is_empty() {
            let (x, y) = zone_rect(w.at).map_or((0.0, 0.0), |z| z.center());
            let at = d.px(v3(x, y + 0.26, 0.03));
            d.tag(font, &w.total, at, YOURS);
        }
    }
    d.items
}

/// The one Equip Card whose artwork a badge shows.
fn single(equips: &[crate::fx::Worn]) -> Option<(duel_core::CardId, f32)> {
    if let [e] = equips { Some((e.1, 1.0)) } else { None }
}

pub(super) fn badge_r(n: usize) -> f32 {
    if n > 1 { 20.0 } else { 17.0 }
}

/// How big a badge's count is.
fn digits(r: f32, n: usize) -> f32 {
    r * if n > 9 { 0.86 } else { 1.05 }
}

impl Draw<'_> {
    fn text(&mut self, font: &mut Font, text: &str, size: f32, (x, y): P2, c: Rgb) {
        let items = font.text_in(Face::Display, text, size * self.k, x, y, Align::Center, [c[0], c[1], c[2], 1.0]);
        self.items.extend(items);
    }

    /// A few words on a dark plate, no wider than a card.
    fn tag(&mut self, font: &mut Font, text: &str, (x, y): P2, l: Lights) {
        let mut size = 12.0;
        let w = font.width_in(Face::Display, text, size * self.k);
        let most = 84.0 * self.k;
        let w = if w > most {
            size = (size * most / w).max(8.0);
            font.width_in(Face::Display, text, size * self.k)
        } else {
            w
        };
        let (hw, hh) = (w / 2.0 + 6.0 * self.k, (size * 0.5 + 4.0) * self.k);
        let q = |g: f32| [(x - hw - g, y - hh - g), (x + hw + g, y - hh - g), (x + hw + g, y + hh + g), (x - hw - g, y + hh + g)];
        self.poly(&q(1.0), l.a, 0.9, Blend::Normal);
        self.poly(&q(0.0), hex(0x020c12), 1.0, Blend::Normal);
        self.text(font, text, size, (x, y), l.b);
    }

    /// Part of a ring on the screen, round `c`.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn arc(&mut self, c: P2, r: f32, q0: f32, q1: f32, w: f32, col: Rgb, a: f32) {
        let n = ((q1 - q0).abs() * 6.0).ceil().max(2.0) as usize;
        let on = |i: usize| {
            let (s, co) = lerp(q0, q1, i as f32 / n as f32).sin_cos();
            (c.0 + co * r * self.k, c.1 + s * r * self.k)
        };
        let pts: Vec<P2> = (0..=n).map(on).collect();
        for p in pts.windows(2) {
            self.solid(p[0], p[1], w, col, a);
        }
    }

    fn disc(&mut self, c: P2, r: f32, tex: Option<duel_core::CardId>, col: Rgb, a: f32) {
        if a <= 0.003 || r <= 0.0 {
            return;
        }
        let (u, v, hu, hv) = ART;
        let tex = tex.map(|id| self.t.card_on_field(id, None));
        let verts = (0..36)
            .map(|i| (i as f32 / 18.0 * PI).sin_cos())
            .map(|(s, co)| (self.cam.clip_screen(c.0 + co * r * self.k, c.1 + s * r * self.k), if tex.is_some() { [u + co * hu, v + s * hv] } else { [0.5; 2] }))
            .collect();
        self.items.push(DrawItem::Poly { verts, tex, tint: [col[0], col[1], col[2], a], blend: Blend::Normal });
    }

    /// A monster's equip badge, `r` wide each way. `parts`: a piece for each
    /// Equip Card, in its side's colour, and how much of it is there. One
    /// shows its artwork (`art`: the card, how much of it shows), `open`:
    /// from the equip mark (a ring and a cross, turned by `turn`) to that.
    /// More are a ring in pieces, yours down the left and the opponent's
    /// down the right, for the count to go in.
    #[allow(clippy::too_many_arguments)]
    fn badge(&mut self, at: P2, r: f32, parts: &[(Lights, f32)], art: Option<(duel_core::CardId, f32)>, open: f32, turn: f32, a: f32) {
        let parts: Vec<(Lights, f32)> = parts.iter().copied().filter(|p| p.1 > 0.01).collect();
        if parts.is_empty() || a <= 0.003 || r < 1.0 {
            return;
        }
        self.disc(at, r + 3.0, None, hex(0x01080c), 0.95 * a);
        if let &[(l, _)] = &parts[..] {
            if let Some((id, k)) = art {
                self.disc(at, r, Some(id), WHITE, a * open * k);
            }
            let inner = lerp(0.0, r * 0.78, open);
            for i in 0..4 {
                let (s, c) = (turn + i as f32 * FRAC_PI_2).sin_cos();
                let on = |d: f32| (at.0 + c * d * self.k, at.1 + s * d * self.k);
                self.solid(on(inner), on(r), r * 0.24, l.b, a);
            }
            self.arc(at, r, 0.0, TAU, (r * 0.15).max(2.0), l.b, a);
            self.dot(at, r * 2.0, l.a, 0.25 * a * (1.0 - open));
            return;
        }
        if let Some((id, k)) = art {
            self.disc(at, r * 0.8, Some(id), WHITE, a * k);
        }
        let sum: f32 = parts.iter().map(|p| p.1).sum();
        let (mut left, mut right) = (0.0, 0.0);
        for (l, k) in parts {
            let w = TAU * k / sum;
            let from = if l == MINE {
                left += w;
                -FRAC_PI_2 - left
            } else {
                right += w;
                -FRAC_PI_2 + right - w
            };
            let gap = (w * 0.2).min(0.09);
            self.arc(at, r, from + gap, from + w - gap, r * 0.24, l.a, a);
            self.arc(at, r, from + gap, from + w - gap, r * 0.09, l.b, a);
        }
    }

    /// A cord's line from `a` to `b` (its part from `k0` to `k1`), arched
    /// over the field and shaking by `wob`.
    fn cord(&self, a: Vec3, b: Vec3, k0: f32, k1: f32, wob: f32) -> Vec<P2> {
        (0..26)
            .map(|i| lerp(k0, k1, i as f32 / 25.0))
            .map(|k| {
                let p = a + (b - a) * k;
                self.px(v3(p.x + wob * (k * 14.0).sin(), p.y, p.z + (k * PI).sin() * 54.0 / PX))
            })
            .collect()
    }

    fn wire(&mut self, pts: &[P2], l: Lights, a: f32) {
        for p in pts.windows(2) {
            self.line(p[0], p[1], 9.0, l.a, 0.35 * a);
        }
        // A dark edge, to be seen on a pale field.
        for (w, c, k) in [(5.4, NIGHT, 0.45), (3.2, l.a, 1.0), (1.2, l.c, 0.8)] {
            for p in pts.windows(2) {
                self.solid(p[0], p[1], w, c, k * a);
            }
        }
    }

    /// From a monster's badge, down the gap beside it and along each Spell &
    /// Trap row to its Equip Cards.
    fn wires(&mut self, w: &Wiring) {
        let b = badge_at(w.at, w.low);
        let on = |x: f32, y: f32| v3(x, y, 0.03);
        self.around(lying(w.at, w.defense, false), YOURS, 1.0);
        for p in [HUMAN, 1 - HUMAN] {
            let own: Vec<CardRef> = w.equips.iter().map(|e| e.0).filter(|r| r.player == p).collect();
            let Some(first) = own.first() else { continue };
            let (l, z) = (side(*first), layout::spell_zone(p, 0));
            let m = layout::monster_zone(p, 0);
            let mine = p == HUMAN;
            // Between the two rows.
            let y = if mine { (m.max_y() + z.min_y()) / 2.0 } else { (m.min_y() + z.max_y()) / 2.0 };
            let edge = z.center().1 + if mine { -0.5 } else { 0.5 };
            let xs: Vec<f32> = own.iter().filter_map(|&r| zone_rect(r)).map(|z| z.center().0).collect();
            let x0 = b.x + 6.0 / PX;
            let (lo, hi) = xs.iter().fold((x0, x0), |(a, b), &x| (a.min(x), b.max(x)));
            let mut runs = vec![(on(x0, b.y), on(x0, y)), (on(lo, y), on(hi, y))];
            runs.extend(xs.iter().map(|&x| (on(x, y), on(x, edge))));
            for (a, b) in runs {
                let pts = [self.px(a), self.px(b)];
                self.wire(&pts, l, 1.0);
            }
            for &r in &own {
                self.around(lying(r, false, false), l, 0.8);
            }
        }
    }

    /// A lit line round a card.
    pub(super) fn around(&mut self, p: Pose, l: Lights, a: f32) {
        let [q0, q1, q2, q3] = p.corners(1.05).map(|v| self.px(v));
        self.wire(&[q0, q1, q3, q2, q0], l, a);
    }

    pub(super) fn equip(&mut self, e: &Equipped, t: f32) {
        const HIT: f32 = Equipped::HIT;
        let (l, first, shows) = (side(e.from), e.others.is_empty(), e.shows());
        let mut own = lying(e.from, false, false);
        own.p.z += 20.0 / PX * env(t, 0.0, 140.0, 600.0, 800.0);
        self.card(self.face(e.from, e.card, None), own, 0.0, env(t, 0.0, 140.0, 600.0, 900.0), l.a);

        // The monster takes it.
        let white = 0.7 * env(t, HIT - 10.0, HIT + 10.0, HIT + 20.0, HIT + 240.0);
        let glow = (env(t, HIT - 40.0, HIT + 40.0, 900.0, 1160.0), l.a);
        let lift = 30.0 * env(t, HIT - 60.0, HIT + 20.0, HIT + 25.0, HIT + 120.0);
        self.changed(e.to, e.change.as_ref(), t - shows, white, glow, lift);
        if e.barred && e.change.is_none() {
            let [q0, q1, q2, q3] = lying(e.to.at, e.to.defense, false).corners(1.0).map(|v| self.px(v));
            self.poly(&[q0, q1, q3, q2], hex(0x3c000e), 0.5 * env(t, 560.0, 760.0, 1300.0, 1540.0), Blend::Normal);
        }

        // The mark rides the cord; it winds round the monster; the badge.
        let (a, b) = (rim(e.from), badge_at(e.to.at, e.low));
        let k = in_out(seg(t, 160.0, HIT));
        if t > 160.0 {
            let pts = self.cord(a, b, 0.0, k, 0.0);
            self.wire(&pts, l, 1.0 - seg(t, 700.0, 1050.0));
        }
        let wound = env(t, 500.0, 620.0, 760.0, 980.0);
        let (x, y) = zone_rect(e.to.at).map_or((0.0, 0.0), |z| z.center());
        for n in 0..2 {
            let q0 = t / 170.0 + n as f32 * PI;
            let pts: Vec<P2> = (0..14)
                .map(|j| (j as f32, (q0 + j as f32 * 0.16).sin_cos()))
                .map(|(j, (s, c))| self.px(v3(x + c * 58.0 / PX, y + s * 72.0 / PX, (20.0 + j * 4.0) / PX)))
                .collect();
            for p in pts.windows(2) {
                self.line(p[0], p[1], 3.5, l.b, 0.9 * wound);
            }
        }
        let at = self.px(b);
        let had: Vec<(Lights, f32)> = e.others.iter().map(|o| (side(o.0), 1.0)).collect();
        if t < HIT {
            self.badge(at, badge_r(had.len()), &had, single(&e.others), 1.0, 0.0, 1.0);
            let head = if t > 160.0 { *self.cord(a, b, 0.0, k, 0.0).last().unwrap_or(&at) } else { self.px(a) };
            let r = out_back(seg(t, 0.0, 160.0)) * lerp(15.0, 27.0, (seg(t, 160.0, HIT) * PI / 2.0).sin());
            self.dot(head, 60.0, l.b, 0.6 * seg(t, 100.0, 200.0));
            self.badge(head, r, &[(l, 1.0)], None, 0.0, (1.0 - k) * 7.0, 1.0);
        } else {
            let mut parts = had;
            parts.push((l, if first { 1.0 } else { in_out(seg(t, HIT, HIT + 180.0)) }));
            let r = badge_r(parts.len()) * popped(t);
            let open = if first { in_out(seg(t, 700.0, 900.0)) } else { 1.0 };
            // Whose it is, then how many there are.
            let art = if first { 1.0 } else { 1.0 - seg(t, 800.0, 960.0) };
            self.badge(at, r, &parts, Some((e.card, art)), open, 0.0, 1.0);
            self.star(at, 110.0 * out_cubic(seg(t, HIT - 5.0, HIT + 70.0)), l.b, env(t, HIT - 8.0, HIT + 5.0, HIT + 30.0, HIT + 220.0));
        }
    }

    /// Monsters' ATK/DEF changing: each card glows and beats as its numbers
    /// count (see [`numbers`]).
    pub(super) fn stats(&mut self, changes: &[StatChange], ms: f32) {
        for (i, c) in changes.iter().enumerate() {
            self.changed(c.body, Some(c), ms - i as f32 * StatChange::STEP, 0.0, (0.0, WHITE), 0.0);
        }
    }

    fn changed(&mut self, b: Body, change: Option<&StatChange>, t: f32, white: f32, mut glow: (f32, Rgb), lift: f32) {
        let mut p = lying(b.at, b.defense, false);
        p.p.z += lift / PX;
        if let Some(c) = change.filter(|_| t > 0.0) {
            let up = c.sum();
            p.s += 0.05 * (seg(t, 0.0, 760.0) * PI * 3.0).sin().abs() * up as f32;
            glow = (up_down(t).max(glow.0), way(up));
        }
        self.card(self.face(b.at, b.card, None), p, white, glow.0, glow.1);
    }

    pub(super) fn turn(&mut self, turns: &[Turned], ms: f32) {
        for (i, c) in turns.iter().enumerate() {
            let t = ms - i as f32 * Turned::STEP;
            let (from, to) = (lying(c.at, c.was.0, c.was.1), lying(c.at, c.now.0, c.now.1));
            let k = seg(t, 0.0, 280.0);
            // Turned over, it doesn't swing past.
            let mut p = between(from, to, if c.was.1 == c.now.1 { out_back(k) } else { in_out(k) }, 0.0);
            p.p.z += (k * PI).sin() * if c.was.1 == c.now.1 { 40.0 } else { 62.0 } / PX;
            let col = if c.guards() { CYAN } else { FLIP.a };
            self.card(self.face(c.at, c.card, None), p, 0.0, env(t, 60.0, 220.0, 300.0, 700.0), col);
            let (x, y) = (to.p.x, to.p.y);
            let mid = self.px(v3(x, y, 16.0 / PX));
            if c.guards() {
                self.hex_shield(mid, t - 200.0, CYAN);
            } else if c.strikes() {
                let (a, k) = (env(t, 180.0, 260.0, 320.0, 560.0), seg(t, 180.0, 420.0));
                let pts: Vec<P2> = (0..16)
                    .map(|j| (-2.4 + k * 1.2 + j as f32 * 0.13).sin_cos())
                    .map(|(s, co)| self.px(v3(x + co * 74.0 / PX, y + s * 74.0 / PX, 20.0 / PX)))
                    .collect();
                for p in pts.windows(2) {
                    self.line(p[0], p[1], 11.0, FLIP.a, 0.4 * a);
                    self.line(p[0], p[1], 5.0, FLIP.b, a);
                }
                let tip = self.px(v3(x, y - 0.42, 16.0 / PX));
                self.star(tip, 70.0 * k, FLIP.a, a);
            }
        }
    }

    pub(super) fn control(&mut self, c: &Control, t: f32) {
        let hit = c.hit();
        let taker = if c.to.player == HUMAN { YOURS } else { THEIRS };
        self.screen(NIGHT, if c.home { 0.15 } else { 0.35 } * env(t, 0.0, 200.0, hit - 100.0, hit + 300.0));
        if let Some(by) = c.by.filter(|_| !c.home) {
            self.around(lying(by, false, false), STRING, env(t, 0.0, 100.0, 700.0, 1100.0));
        }
        let from = lying(c.from.at, c.from.defense, c.from.face_down);
        let to = lying(c.to, c.now.0, c.now.1);
        // Up in the air, leaning to the camera.
        let up = |p: Pose| Pose { p: v3(p.p.x, p.p.y, 110.0 / PX), rx: FACE * 0.4 * if p.ry.abs() > 1.5 { -1.0 } else { 1.0 }, ..p };
        let [lifts, crosses, drops] = if c.home { [(0.0, 200.0), (180.0, 580.0), (590.0, hit)] } else { [(440.0, 700.0), (700.0, 1140.0), (1160.0, hit)] };
        let over = in_out(seg(t, crosses.0, crosses.1));
        let mut p = between(from, up(from), in_out(seg(t, lifts.0, lifts.1)), 0.0);
        p = between(p, up(to), over, 0.0);
        p = between(p, to, in_cubic(seg(t, drops.0, drops.1)), 0.0);
        // It swings as it hangs.
        p.rz += 0.08 * (t / 90.0).sin() * env(t, lifts.0 + 60.0, lifts.1, drops.0 - 60.0, drops.0 + 90.0);
        let col = if over > 0.5 { taker.a } else { STRING.a };
        self.card(self.face(c.to, c.from.card, c.from.token_from), p, 0.0, env(t, lifts.0, lifts.1, hit, hit + 300.0), col);
        if c.home {
            // They let go of it, and are drawn up.
            self.strings(p, 1.0 - in_cubic(seg(t, 0.0, 260.0)), 1.0 - seg(t, 120.0, 260.0));
        } else {
            self.strings(p, out_cubic(seg(t, 180.0, 420.0)), seg(t, 180.0, 300.0) * (1.0 - seg(t, hit, hit + 300.0)));
        }
        self.land(c.to, t - hit, taker, 0.8);
        if !c.home {
            let a = seg(t, hit, hit + 300.0);
            self.held_by(to, a);
        }
    }

    /// Strings from above the screen to each corner of a card, `down` of
    /// the way there.
    fn strings(&mut self, p: Pose, down: f32, a: f32) {
        let o = p.corners(1.0).map(|v| self.px(v));
        let x = o.iter().map(|q| q.0).sum::<f32>() / 4.0;
        for q in o {
            let top = (x + if q.0 > x { 22.0 } else { -22.0 } * self.k, -20.0);
            let end = (lerp(top.0, q.0, down), lerp(top.1, q.1, down));
            self.line(top, end, 6.0, STRING.a, 0.35 * a);
            self.line(top, end, 1.4, STRING.b, a);
            self.dot(end, 12.0, STRING.a, a);
        }
    }

    /// The strings still on a monster its controller doesn't own: faint, and
    /// gone a little way up.
    fn held_strings(&mut self, p: Pose) {
        self.held_by(p, 1.0);
    }

    fn held_by(&mut self, p: Pose, a: f32) {
        let o = p.corners(1.0).map(|v| self.px(v));
        let x = o.iter().map(|q| q.0).sum::<f32>() / 4.0;
        const N: usize = 6;
        for q in o {
            let top = (lerp(q.0, x, 0.35), q.1 - 78.0 * self.k);
            for i in 0..N {
                let on = |i: usize| (lerp(q.0, top.0, i as f32 / N as f32), lerp(q.1, top.1, i as f32 / N as f32));
                let fade = 1.0 - i as f32 / N as f32;
                self.solid(on(i), on(i + 1), 3.6, STRING.a, 0.35 * a * fade);
                self.solid(on(i), on(i + 1), 1.4, STRING.b, 0.8 * a * fade);
            }
            self.dot(q, 9.0, STRING.a, 0.8 * a);
        }
    }
}

/// How big the numbers of a change are, `t` ms in (0..1).
fn up_down(t: f32) -> f32 {
    out_back(seg(t, 0.0, 180.0)) * (1.0 - in_out(seg(t, 860.0, 1020.0)))
}

/// A badge jumps as a mark lands on it.
fn popped(t: f32) -> f32 {
    1.0 + 0.8 * (1.0 - out_cubic(seg(t, Equipped::HIT, Equipped::HIT + 180.0)))
}

/// A large ATK or DEF.
#[derive(Debug, Clone, PartialEq)]
pub struct Number {
    pub fig: Figure,
    /// "ATK" or "DEF", to its left; none as the two trade places.
    pub name: &'static str,
    /// Which way it went: 1 up, -1 down, 0 not yet.
    pub way: i32,
}

/// The large numbers of `changes`, `ms` in: only what changed, over each
/// monster's plate, to the left of its badge.
fn numbers(changes: &[StatChange], ms: f32, w: f32, h: f32) -> Vec<Number> {
    let (cam, u) = (Camera::new(w, h), h / 800.0);
    let most = if changes.len() > 1 { 23.0 } else { 36.0 } * u;
    let mut out = Vec::new();
    for (i, c) in changes.iter().enumerate() {
        let t = ms - i as f32 * StatChange::STEP;
        let k = up_down(t);
        if k <= 0.02 {
            continue;
        }
        let (x, y) = zone_rect(c.body.at).map_or((0.0, 0.0), |z| z.center());
        let s = cam.project(v3(x - if c.worn && changes.len() == 1 { 52.0 / PX } else { 0.0 }, y + 64.0 / PX, 1.0 / PX));
        let (dirs, e, read) = (c.dirs(), c.counted(t), c.read(t));
        let two = dirs[0] != 0 && dirs[1] != 0;
        let row = [1.0, 0.0].map(|n| s.y - if two { most * (0.95 + 1.18 * n) } else { most * 1.7 } * k);
        let alpha = (k * 1.4).min(1.0);
        for j in (0..2).filter(|&j| dirs[j] != 0) {
            let n = if c.swaps() {
                // They pass each other on their way to the other's row.
                let m = e[0];
                let away = most * 2.1 * (m * PI).sin() * if j == 0 { 1.0 } else { -1.0 };
                let now = if m > 0.5 { 1 - j } else { j };
                Number {
                    fig: Figure { x: s.x + away, y: lerp(row[j], row[1 - j], m), size: most * k, alpha, text: c.from[j].to_string() },
                    name: if m > 0.08 && m < 0.92 { "" } else { ["ATK", "DEF"][now] },
                    way: if m > 0.5 { dirs[1 - j] } else { 0 },
                }
            } else {
                Number { fig: Figure { x: s.x, y: row[j], size: most * k, alpha, text: read[j].to_string() }, name: ["ATK", "DEF"][j], way: if e[j] > 0.0 { dirs[j] } else { 0 } }
            };
            out.push(n);
        }
    }
    out
}

pub(super) fn stats_figures(changes: &[StatChange], ms: f32, w: f32, h: f32) -> Figures {
    Figures { numbers: numbers(changes, ms, w, h), ..Default::default() }
}

/// An equip's: the badge's count, and what the Equip Card does.
pub(super) fn equip_figures(e: &Equipped, t: f32, w: f32, h: f32) -> Figures {
    let (cam, u) = (Camera::new(w, h), h / 800.0);
    let mut out = Figures::default();
    if let Some(c) = e.change {
        out.numbers = numbers(&[c], t - e.shows(), w, h);
    }
    let landed = t >= Equipped::HIT;
    let n = e.others.len() + usize::from(landed);
    // While its artwork shows, no number.
    let alpha = if landed { seg(t, 800.0, 960.0) } else { 1.0 };
    if n > 1 && alpha > 0.0 {
        let s = cam.project(badge_at(e.to.at, e.low));
        let r = badge_r(n) * if landed { popped(t) } else { 1.0 };
        out.count = Some(Figure { x: s.x, y: s.y, size: digits(r, n) * u, alpha, text: n.to_string() });
    }
    if e.barred && e.change.is_none() {
        let alpha = env(t, 700.0, 780.0, 1350.0, 1550.0);
        let (x, y) = zone_rect(e.to.at).map_or((0.0, 0.0), |z| z.center());
        let s = cam.project(v3(x, y - 74.0 / PX, 40.0 / PX));
        let rise = 14.0 * out_cubic(seg(t, 700.0, 1000.0)) * u;
        out.note = (alpha > 0.0).then(|| (Figure { x: s.x, y: s.y - rise, size: 15.0 * u, alpha, text: "CAN'T ATTACK".into() }, e.from.player == HUMAN));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fx::Ghost;

    fn drawn(f: impl FnOnce(&mut Draw)) -> Vec<DrawItem> {
        let (cam, t) = (Camera::new(1280.0, 800.0), Textures::fake());
        let mut d = Draw { cam: &cam, t: &t, dot: TexId::fake(99), k: 1.0, tokens: &[], items: Vec::new() };
        f(&mut d);
        for i in &d.items {
            if let DrawItem::Poly { verts, tint, .. } = i {
                assert!(verts.iter().all(|(p, _)| p.iter().all(|x| x.is_finite())) && tint.iter().all(|x| x.is_finite()));
            }
        }
        d.items
    }

    /// The middles of the cards drawn, and where their first corners are.
    fn cards(items: &[DrawItem]) -> Vec<(Vec3, Vec3)> {
        items
            .iter()
            .filter_map(|i| if let DrawItem::Quad { corners, .. } = i { Some((corners.iter().fold(v3(0.0, 0.0, 0.0), |a, (v, _)| a + *v) * 0.25, corners[0].0)) } else { None })
            .collect()
    }

    fn rests(drawn: (Vec3, Vec3), p: Pose) {
        let near = |a: Vec3, b: Vec3| (a.x - b.x).abs() < 5e-3 && (a.y - b.y).abs() < 5e-3 && (a.z - b.z).abs() < 0.02;
        assert!(near(drawn.0, p.p) && near(drawn.1, p.corners(1.0)[0]), "{drawn:?} {p:?}");
    }

    #[test]
    fn a_turn_ends_as_the_monster_lies() {
        for player in [0, 1] {
            let at = CardRef::monster(player, 1);
            for (was, now) in [((false, false), (true, false)), ((true, false), (false, false)), ((false, false), (true, true)), ((true, true), (true, false))] {
                let t = Turned { card: 1, at, was, now };
                rests(cards(&drawn(|d| d.turn(&[t], 0.0)))[0], lying(at, was.0, was.1));
                for i in 0..20 {
                    drawn(|d| d.turn(&[t], i as f32 * 40.0));
                }
                rests(cards(&drawn(|d| d.turn(&[t], 800.0)))[0], lying(at, now.0, now.1));
            }
        }
    }

    #[test]
    fn a_monster_taken_is_set_down_on_the_other_side() {
        for (from, to) in [(CardRef::monster(1, 3), CardRef::monster(0, 0)), (CardRef::monster(0, 2), CardRef::monster(1, 4))] {
            for home in [false, true] {
                for now in [(false, false), (true, false), (true, true)] {
                    let ghost = Ghost { card: 2, at: from, defense: now.0, face_down: now.1, nth: 0, token: false, token_from: None, aloft: false, to };
                    let c = Control { from: ghost, to, now, home, by: Some(CardRef::spell_trap(to.player, 0)) };
                    rests(cards(&drawn(|d| d.control(&c, 0.0)))[0], lying(from, now.0, now.1));
                    for i in 0..40 {
                        drawn(|d| d.control(&c, i as f32 * 45.0));
                    }
                    rests(cards(&drawn(|d| d.control(&c, c.dur().as_secs_f32() * 1000.0)))[0], lying(to, now.0, now.1));
                }
            }
        }
    }

    fn change(from: [i32; 2], to: [i32; 2]) -> StatChange {
        StatChange { body: Body { card: 1, at: CardRef::monster(0, 2), defense: false }, from, to, worn: false }
    }

    #[test]
    fn only_the_numbers_that_change_are_shown() {
        let names = |c: StatChange, ms| numbers(&[c], ms, 1280.0, 800.0).iter().map(|n| (n.name, n.fig.text.clone(), n.way)).collect::<Vec<_>>();
        assert_eq!(names(change([2500, 2100], [3200, 2100]), 800.0), [("ATK", "3200".to_string(), 1)]);
        assert_eq!(names(change([2500, 2100], [2900, 1900]), 800.0), [("ATK", "2900".to_string(), 1), ("DEF", "1900".to_string(), -1)]);
        assert_eq!(names(change([2500, 2100], [3200, 2100]), 100.0), [("ATK", "2500".to_string(), 0)]);
        // Traded: each number goes to the other's row.
        let swap = change([2500, 2100], [2100, 2500]);
        assert_eq!(names(swap, 800.0), [("DEF", "2500".to_string(), 1), ("ATK", "2100".to_string(), -1)]);
        assert_eq!((swap.read(0.0), swap.read(800.0)), ([2500, 2100], [2100, 2500]));
        assert!(names(swap, StatChange::END).is_empty());
    }

    #[test]
    fn an_equip_draws_and_counts_what_was_there() {
        for (n, change) in [(0, Some(change([2500, 2100], [3500, 2100]))), (1, None), (9, None)] {
            let others = (0..n).map(|i| (CardRef::spell_trap(i / 5, i % 5), 7)).collect();
            let e = Equipped { from: CardRef::spell_trap(1, 4), card: 3, to: Body { card: 1, at: CardRef::monster(0, 2), defense: false }, others, change, barred: true, low: false };
            let end = e.dur().as_secs_f32() * 1000.0;
            for i in 0..=40 {
                drawn(|d| d.equip(&e, end * i as f32 / 40.0));
            }
            let count = equip_figures(&e, end, 1280.0, 800.0).count.map(|f| f.text);
            assert_eq!(count, (n > 0).then(|| (n + 1).to_string()));
            assert_eq!(equip_figures(&e, 1000.0, 1280.0, 800.0).note.is_some(), change.is_none());
        }
    }
}
