//! Activations, negations and the chain (the mockup's Stand up, Snap,
//! Bolt, Burst, Reticle, Wave, Stamp and Chained cards, `card-fx.js` and
//! `card-fx-ideas.js` in `docs/design/ui-themes/`): green for a Spell,
//! magenta for a Trap, amber for a monster's effect, red for what is
//! targeted or negated.

use super::summon::{FACE, FLIP as EFFECT, NIGHT, SPELL, between, in_hand, lying, posed};
use super::*;
use crate::fx::{Cast, CastKind, FieldTurn, LinkView, Stamp};
use crate::scene::camera::FIELD_X;
use crate::scene::layout;

pub(super) const TRAP: Lights = Lights { a: hex(0xff3fa8), b: hex(0xff9bd2), c: hex(0xfff0f8) };
pub(super) const BAD: Lights = Lights { a: hex(0xff2d4f), b: hex(0xff9aab), c: hex(0xfff0f2) };
/// The Graveyard's own light.
pub(super) const GRAVE: Lights = Lights { a: hex(0x8b5cff), b: hex(0xc9b0ff), c: hex(0xf0e8ff) };
const CHAIN: Rgb = hex(0xffc34d);
/// How far a Field Spell's wave runs.
const WAVE: f32 = 1040.0 / PX;
/// The field, for what runs over all of it.
const REACH: f32 = 620.0;

pub(super) fn tone(kind: CastKind) -> Lights {
    match kind {
        CastKind::Spell | CastKind::Field => SPELL,
        CastKind::Trap => TRAP,
        CastKind::Monster => EFFECT,
    }
}

/// The spot on the field for the card at `r`: a hand's is before its
/// player.
fn spot(r: CardRef) -> P2 {
    zone_rect(r).map_or((FIELD_X, if r.player == HUMAN { 1.3 } else { -1.3 }), |z| z.center())
}

/// Over its spot, facing the camera.
fn raised(r: CardRef, z: f32, tip: f32, s: f32) -> Pose {
    let (x, y) = spot(r);
    Pose { p: v3(x, y, z / PX), rx: FACE * tip, ry: 0.0, rz: 0.0, s }
}

/// Where a monster discarded for its effect is held, activating it.
pub(super) fn aloft(r: CardRef) -> Pose {
    let (z, tip, s) = held(CastKind::Monster, r.player == HUMAN);
    raised(r, z, tip, s)
}

/// How high a card activating is held, how far tipped up, and its size.
fn held(kind: CastKind, mine: bool) -> (f32, f32, f32) {
    match kind {
        CastKind::Monster if mine => (56.0, 0.75, 1.3),
        CastKind::Monster => (66.0, 1.0, 1.65),
        _ => (74.0, 1.0, if mine { 1.55 } else { 1.9 }),
    }
}

/// How far a Field Spell's wave has run, `ms` in.
pub fn wave(ms: f32) -> f32 {
    WAVE * seg(ms, FieldTurn::RUNS.0, FieldTurn::RUNS.1).powf(1.2)
}

/// Where the stamp is, `ms` in: its card in the air, tilted by the blow.
fn stamped(s: &Stamp, ms: f32) -> Pose {
    let mine = s.at.player == HUMAN;
    let (rest, up) = (lying(s.at, s.defense, false), raised(s.at, 80.0, 1.0, if mine { 1.7 } else { 2.0 }));
    let k = out_back(seg(ms, 0.0, 240.0)) * if s.wreck.is_some() { 1.0 } else { 1.0 - in_out(seg(ms, 920.0, 1120.0)) };
    let mut p = between(rest, up, k, 0.0);
    let hit = out_cubic(seg(ms, Stamp::HIT, Stamp::HIT + 80.0));
    p.rz -= 0.09 * hit * k.min(1.0);
    p.p.z -= 16.0 / PX * env(ms, Stamp::HIT, Stamp::HIT + 30.0, Stamp::HIT + 40.0, Stamp::HIT + 200.0);
    p
}

impl Draw<'_> {
    pub(super) fn cast(&mut self, c: &Cast, ms: f32, start: Option<Placement>) {
        let (t, l) = (c.motion(ms), tone(c.kind));
        let (falls, down) = c.settles();
        let (x, y) = spot(c.at);
        self.screen(NIGHT, 0.36 * env(t, 0.0, 160.0, falls, down + 60.0));
        // Out of a pile: it opens, the card climbs out, and it shuts
        // under the card as that lies down again.
        let pile = matches!(c.at.loc, Location::Grave | Location::Banished);
        if pile {
            self.hole(v3(x, y, 0.012), 82.0 * out_back(seg(t, 0.0, 220.0)) * (1.0 - in_cubic(seg(t, falls, down))), GRAVE, 1.0, t);
            self.motes(x, y, GRAVE, env(t, 60.0, 200.0, falls, down), t);
        } else if c.at.loc != Location::Hand {
            self.zone_glow(c.at, l, env(t, 0.0, 120.0, falls, down + 80.0), 0.0);
        }
        match c.kind {
            CastKind::Spell | CastKind::Field => {
                let a = env(t, 0.0, 120.0, falls, down);
                self.sigil(x, y, 100.0 * out_back(seg(t, 0.0, 260.0)), l, a, t, 3);
                self.motes(x, y, l, env(t, 120.0, 260.0, falls, down), t);
                for d in [200.0, 320.0] {
                    self.pulse(x, y, REACH, t - d, 640.0, l.a, 4.0, 0.8);
                }
            }
            CastKind::Trap => {
                self.sigil(x, y, 96.0 * out_back(seg(t, 0.0, 200.0)), l, env(t, 0.0, 80.0, falls, down), -t * 1.6, 4);
                for d in [150.0, 230.0, 310.0] {
                    let (u, r) = (t - d, 400.0 * out_cubic(seg(t, d, d + 420.0)) / PX);
                    if u > 0.0 {
                        let q = [(-r, 0.0), (0.0, -r), (r, 0.0), (0.0, r)].map(|(a, b)| self.px(v3(x + a, y + b, 0.02)));
                        for i in 0..4 {
                            self.line(q[i], q[(i + 1) % 4], 9.0, l.a, 0.35 * (1.0 - seg(u, 40.0, 420.0)));
                            self.line(q[i], q[(i + 1) % 4], 3.0, l.a, 1.0 - seg(u, 40.0, 420.0));
                        }
                    }
                }
                self.edges(l.a, 0.5 * env(t, 120.0, 160.0, 180.0, 460.0));
            }
            CastKind::Monster if c.targets.is_empty() => self.gather(x, y, t, l),
            CastKind::Monster => {
                for d in [0.0, 140.0, 280.0] {
                    self.pulse(x, y, 110.0, t - d, 380.0, l.a, 3.0, 1.0);
                }
            }
        }

        // The card: up it comes, facing you, then back.
        let (z, tip, s) = held(c.kind, c.at.player == HUMAN);
        // It draws up just before it drops.
        let lift = if c.drops() { 44.0 * in_out(seg(t, falls - 150.0, falls)) } else { 0.0 };
        let up = raised(c.at, z + lift, tip, s);
        let rest = |face_down| match c.at.loc {
            Location::Hand => in_hand(c.at.player, c.at.idx, c.hand),
            _ => lying(c.at, c.defense, face_down),
        };
        let mut p = if t < falls { between(rest(c.was_set), up, out_back(seg(t, 0.0, 200.0)), 0.0) } else { between(up, rest(false), if c.drops() { in_cubic(seg(t, falls, down)) } else { in_out(seg(t, falls, down)) }, 0.0) };
        if c.spent && t >= falls {
            p = up;
        }
        if c.placed && t < 0.0 {
            // Up over its zone and down into it, as a Summon goes; only
            // then does it activate.
            let (u, i) = (t + c.placing(), c.from.map_or(0, |f| f.0));
            self.zone_glow(c.at, l, 0.8 * env(u, 40.0, 200.0, Cast::FALLS, Cast::LANDS), 0.0);
            let hand = start.map_or_else(|| in_hand(c.at.player, i, c.hand), posed);
            let over = raised(c.at, 120.0, 0.8, 1.3);
            p = if u < Cast::FALLS { between(hand, over, out_cubic(seg(u, 0.0, 250.0)), 30.0) } else { between(over, rest(false), in_cubic(seg(u, Cast::FALLS, Cast::LANDS)), 0.0) };
        }
        if c.placed {
            self.land(c.at, t + c.placing() - Cast::LANDS, l, 0.8);
        }
        // From the hand: straight up over its zone.
        if let Some((i, _)) = c.from.filter(|_| t < falls && !c.placed) {
            let hand = start.map_or_else(|| in_hand(c.at.player, i, c.hand), posed);
            p = between(hand, up, out_cubic(seg(t, 0.0, 260.0)), 30.0);
        }
        if c.was_set && t < falls {
            // It has turned over before it stops.
            p.ry = PI * (1.0 - in_out(seg(t, 0.0, 190.0)));
        }
        let burst = c.kind == CastKind::Monster && c.targets.is_empty();
        let white = if burst {
            (0.5 * seg(t, 200.0, Cast::BURST) * f32::from(t < Cast::BURST)).max(0.85 * env(t, Cast::BURST - 10.0, Cast::BURST, Cast::BURST + 10.0, Cast::BURST + 180.0))
        } else {
            0.6 * env(t, 150.0, 200.0, 210.0, 420.0)
        };
        if pile && t < falls {
            let low = raised(c.at, 2.0, tip, 0.3);
            p = between(low, up, out_back(seg(t, 80.0, 320.0)), 0.0);
        }
        self.card(self.near(c.at, c.card), p, white, env(t, 0.0, 180.0, falls, down), l.a);
        if !burst {
            self.frame(p, l, env(t, 190.0, 230.0, 260.0, 560.0), 1.08 + 0.5 * out_cubic(seg(t, 190.0, 560.0)));
        }
        let from = self.px(p.p);
        if burst && t > Cast::BURST {
            self.star(from, 190.0 * out_cubic(seg(t, Cast::BURST, Cast::BURST + 100.0)), l.a, 1.0 - seg(t, Cast::BURST + 50.0, Cast::BURST + 260.0));
        }

        if c.drops() {
            self.land(c.at, t - down, l, 1.0);
        }

        for &(r, _) in &c.targets {
            let (tx, ty) = spot(r);
            let to = self.px(v3(tx, ty, 0.06));
            if c.kind == CastKind::Monster {
                self.bolt(from, to, t, l);
            } else {
                self.aim(from, to, seg(t, 300.0, 620.0), 1.0 - seg(t, c.lock() + 40.0, falls + 120.0), t);
            }
            self.reticle(tx, ty, seg(t, c.lock() - 180.0, c.lock()), t, lerp(1.0, 0.6, seg(t, falls, down)));
            self.dot(to, 90.0, BAD.a, 0.8 * env(t, c.lock() - 10.0, c.lock(), c.lock() + 20.0, c.lock() + 240.0));
        }
    }

    /// A ring running out `r` mockup pixels in `long` ms.
    #[allow(clippy::too_many_arguments)]
    fn pulse(&mut self, x: f32, y: f32, r: f32, t: f32, long: f32, c: Rgb, w: f32, a: f32) {
        if t > 0.0 && t < long {
            self.ring(x, y, r * out_cubic(t / long), c, w * (1.0 - t / long) + 0.5, a * (1.0 - seg(t, 60.0, long)));
        }
    }

    /// A seal of `sides`-cornered figures: two triangles, or a square.
    #[allow(clippy::too_many_arguments)]
    fn sigil(&mut self, x: f32, y: f32, r: f32, l: Lights, a: f32, t: f32, sides: usize) {
        if sides == 4 {
            return self.seal(x, y, r, l, a, t);
        }
        if a <= 0.003 || r <= 0.0 {
            return;
        }
        self.ring(x, y, r, l.a, 2.4, a);
        self.ring(x, y, r * 0.82, l.b, 1.1, a * 0.7);
        let on = |k: f32, q: f32| v3(x + q.cos() * r * k / PX, y + q.sin() * r * k / PX, 0.02);
        for turn in [0.0, PI] {
            let pts: Vec<P2> = (0..=sides).map(|i| self.px(on(0.82, turn + t / 600.0 + i as f32 * TAU / sides as f32))).collect();
            for p in pts.windows(2) {
                self.line(p[0], p[1], 1.6, l.a, a * 0.85);
            }
        }
        for i in 0..24 {
            let q = i as f32 / 12.0 * PI - t / 1400.0;
            let (p, e) = (self.px(on(if i % 3 == 0 { 0.87 } else { 0.93 }, q)), self.px(on(1.0, q)));
            self.line(p, e, 1.2, l.b, a * 0.7);
        }
    }

    /// A line round a card, `grow` times its size.
    fn frame(&mut self, p: Pose, l: Lights, a: f32, grow: f32) {
        let [q0, q1, q2, q3] = p.corners(grow).map(|v| self.px(v));
        let o = [q0, q1, q3, q2];
        for i in 0..4 {
            self.line(o[i], o[(i + 1) % 4], 6.0, l.a, a * 0.4);
            self.line(o[i], o[(i + 1) % 4], 2.0, l.b, a);
        }
    }

    /// Light in from the left and right edges of the screen.
    fn edges(&mut self, c: Rgb, a: f32) {
        if a <= 0.003 {
            return;
        }
        let (w, h, step) = (self.cam.width, self.cam.height, 8.0 * self.k);
        for i in 0..24 {
            let (d, k) = (i as f32 * step, 1.0 - i as f32 / 24.0);
            for x in [d, w - d - step] {
                self.poly(&[(x, 0.0), (x + step, 0.0), (x + step, h), (x, h)], c, a * k * k, Blend::Light);
            }
        }
    }

    /// Burst: light drawn into the monster, then let go over the whole
    /// field, at nobody.
    fn gather(&mut self, x: f32, y: f32, t: f32, l: Lights) {
        const HIT: f32 = Cast::BURST;
        for i in 0..30u32 {
            let st = rnd(33, i, 0) * HIT * 0.5;
            let k = seg(t, st, st + HIT * 0.5);
            if k <= 0.0 || k >= 1.0 {
                continue;
            }
            let (q, r) = (rnd(33, i, 1) * TAU, (90.0 + 70.0 * rnd(33, i, 2)) * (1.0 - in_cubic(k)) / PX);
            let at = self.px(v3(x + q.cos() * r, y + q.sin() * r, (6.0 + 40.0 * k) / PX));
            self.dot(at, 9.0, if i % 3 == 0 { l.c } else { l.a }, k);
        }
        for d in [0.0, 120.0] {
            let k = seg(t, d, HIT);
            if k > 0.0 && k < 1.0 {
                self.ring(x, y, 130.0 * (1.0 - in_cubic(k)), l.a, 3.0, k);
            }
        }
        for (i, d) in [0.0, 80.0, 160.0].into_iter().enumerate() {
            self.pulse(x, y, REACH, t - HIT - d, 520.0, if i == 1 { l.c } else { l.a }, 5.0, 1.0);
        }
        let u = seg(t, HIT, HIT + 360.0);
        if u > 0.0 && u < 1.0 {
            for i in 0..28u32 {
                let q = i as f32 / 28.0 * TAU + rnd(12, i, 0) * 0.2;
                let r0 = 60.0 + 430.0 * out_cubic(u);
                let r1 = r0 + (40.0 + 90.0 * rnd(12, i, 1)) * (1.0 - u);
                let on = |r: f32| self.px(v3(x + q.cos() * r / PX, y + q.sin() * r / PX, 0.04));
                let (a, b) = (on(r0), on(r1));
                self.line(a, b, 3.0, if i % 3 == 0 { l.c } else { l.a }, 1.0 - u);
            }
        }
    }

    /// Bolt: a ball of light gathers over the monster, and is thrown.
    fn bolt(&mut self, from: P2, to: P2, t: f32, l: Lights) {
        let from = (from.0, from.1 - 26.0 * self.k);
        let c = env(t, 100.0, 420.0, 440.0, 480.0);
        self.dot(from, 60.0 * c, l.a, c);
        self.dot(from, 26.0 * c, WHITE, c);
        let h = in_cubic(seg(t, Cast::FLIES, Cast::BOLT));
        if t > Cast::FLIES && t < Cast::BOLT + 20.0 {
            for i in 0..9 {
                let (q, fade) = ((h - i as f32 * 0.045).max(0.0), 1.0 - i as f32 / 10.0);
                let at = (lerp(from.0, to.0, q), lerp(from.1, to.1, q) - (q * PI).sin() * 50.0 * self.k);
                self.dot(at, 34.0 * fade, if i == 0 { WHITE } else { l.a }, fade);
            }
        }
        if t > Cast::BOLT {
            self.star(to, 130.0 * out_cubic(seg(t, Cast::BOLT, Cast::BOLT + 80.0)), l.a, 1.0 - seg(t, Cast::BOLT + 20.0, Cast::BOLT + 220.0));
        }
    }

    /// A dotted line running from a card to its target.
    fn aim(&mut self, from: P2, to: P2, k: f32, a: f32, t: f32) {
        let (dx, dy) = (to.0 - from.0, to.1 - from.1);
        let len = (dx * dx + dy * dy).sqrt().max(1.0);
        let step = 15.0 * self.k;
        let mut d = (t / 26.0 * self.k) % step;
        while d < len * k && a > 0.003 {
            let e = (d + step * 0.55).min(len * k);
            let on = |d: f32| (from.0 + dx * d / len, from.1 + dy * d / len);
            self.solid(on(d), on(e), 5.0, NIGHT, a * 0.4);
            self.solid(on(d), on(e), 2.6, BAD.a, a);
            d += step;
        }
    }

    /// A reticle closing (0..1) on a spot of the field, and staying.
    fn reticle(&mut self, x: f32, y: f32, k: f32, t: f32, a: f32) {
        if k <= 0.0 || a <= 0.003 {
            return;
        }
        let e = out_cubic(k);
        let (r, turn) = (lerp(136.0, 50.0, e) / PX, (1.0 - e) * 2.4 + t / 2600.0);
        let a = a * seg(k, 0.0, 0.4);
        let on = |q: f32, r: f32| v3(x + q.cos() * r, y + q.sin() * r, 0.05);
        for i in 0..4 {
            let q0 = turn + i as f32 * FRAC_PI_2;
            let pts: Vec<P2> = (0..=8).map(|j| self.px(on(q0 + j as f32 / 8.0 * 1.1, r))).collect();
            for p in pts.windows(2) {
                self.solid(p[0], p[1], 6.0, NIGHT, a * 0.45);
            }
            for p in pts.windows(2) {
                self.solid(p[0], p[1], 3.4, BAD.a, a);
            }
            let tick = q0 + 0.55;
            let (u, v) = (self.px(on(tick, r * 0.62)), self.px(on(tick, r * 0.86)));
            self.solid(u, v, 2.4, BAD.b, a);
        }
    }

    /// A Field Spell taking over: a wave runs out of its zone over the
    /// field, foam on its crest and spray off it. The new field is behind
    /// it (see `Builder::field_underlay`).
    pub(super) fn surge(&mut self, f: &FieldTurn, ms: f32) {
        if f.card.is_none() {
            return;
        }
        let (at, l) = (CardRef::field_zone(f.player), SPELL);
        let ((x, y), r) = (spot(at), wave(ms));
        self.zone_glow(at, l, env(ms, 0.0, 80.0, 500.0, 900.0), 8.0 * seg(ms, 0.0, 300.0));
        self.sigil(x, y, 100.0 * out_back(seg(ms, 0.0, 200.0)), l, env(ms, 0.0, 80.0, 500.0, 800.0), ms, 3);
        let (x1, x2) = (layout::monster_zone(0, 0).min_x(), layout::monster_zone(0, 4).max_x());
        let (y1, y2) = (layout::spell_zone(1, 0).min_y(), layout::spell_zone(0, 0).max_y());
        let on_field = |p: Vec3| (x1..=x2).contains(&p.x) && (y1..=y2).contains(&p.y);
        let on = |q: f32, r: f32, z: f32| v3(x + q.cos() * r, y + q.sin() * r, z / PX);
        const N: usize = 180;
        let a = env(ms, FieldTurn::RUNS.0, FieldTurn::RUNS.0 + 60.0, FieldTurn::RUNS.1 - 40.0, FieldTurn::RUNS.1 + 60.0);
        // How high the crest is there: it rolls as it runs.
        let high = |q: f32| 34.0 + 9.0 * (q * 9.0 + ms / 90.0).sin() + 5.0 * (q * 23.0 - ms / 60.0).sin();
        for i in 0..N {
            let (q0, q1) = (i as f32 / N as f32 * TAU, (i + 1) as f32 / N as f32 * TAU);
            if !on_field(on((q0 + q1) / 2.0, r, 0.0)) {
                continue;
            }
            // The water under the crest, leaning forward.
            let side = |q: f32, back: f32, up: f32| self.px(on(q, (r - back / PX).max(0.0), up * high(q)));
            let wall = [side(q0, 0.0, 1.0), side(q1, 0.0, 1.0), side(q1, 34.0, 0.0), side(q0, 34.0, 0.0)];
            let foot = [side(q0, 0.0, 1.0), side(q1, 0.0, 1.0), side(q1, 8.0, 0.0), side(q0, 8.0, 0.0)];
            let foam: Vec<(P2, P2)> = [(0.0, 1.0), (24.0, 0.3), (52.0, 0.0), (84.0, 0.0)].map(|(b, u)| (side(q0, b, u), side(q1, b, u))).to_vec();
            self.poly(&wall, hex(0x0f8f86), 0.55 * a, Blend::Normal);
            self.poly(&foot, l.a, 0.45 * a, Blend::Normal);
            for (k, (p, e)) in foam.into_iter().enumerate() {
                let k = k as f32;
                self.solid(p, e, 5.5 - 1.3 * k, WHITE, a * (0.95 - 0.25 * k));
            }
        }
        for i in 0..90u32 {
            let q = rnd(61, i, 0) * TAU;
            let k = (ms / 420.0 + rnd(61, i, 1)).fract();
            let p = on(q, (r - 50.0 / PX * k * rnd(61, i, 2)).max(0.0), 26.0 + 80.0 * (k * PI).sin() * rnd(61, i, 3));
            if on_field(p) {
                self.dot(self.px(p), 11.0, if i % 3 == 0 { l.a } else { WHITE }, a * (1.0 - k));
            }
        }
    }

    pub(super) fn stamp(&mut self, s: &Stamp, ms: f32) {
        const HIT: f32 = Stamp::HIT;
        let off = if s.wreck.is_some() { Stamp::BREAK } else { 920.0 };
        self.screen(NIGHT, 0.45 * env(ms, 0.0, 160.0, off, off + 380.0));
        if let Some(by) = s.by {
            self.zone_glow(by, EFFECT, env(ms, 120.0, 260.0, 560.0, 860.0), 0.0);
        }
        let p = stamped(s, ms);
        let at = self.px(p.p);
        match &s.wreck {
            Some(w) if ms >= Stamp::BREAK => {
                let dir = if s.at.player == HUMAN { 1.0 } else { -1.0 };
                self.wreck(w, p, ms - Stamp::BREAK, dir, BAD);
                self.star(at, 210.0 * out_cubic(seg(ms, Stamp::BREAK, Stamp::BREAK + 90.0)), BAD.a, 1.0 - seg(ms, Stamp::BREAK + 40.0, Stamp::BREAK + 240.0));
                self.screen(WHITE, 0.22 * (1.0 - seg(ms, Stamp::BREAK, Stamp::BREAK + 160.0)));
            }
            wreck => {
                let white = (0.7 * env(ms, HIT - 5.0, HIT, HIT + 10.0, HIT + 160.0)).max(if wreck.is_some() { 0.8 * seg(ms, off - 50.0, off) } else { 0.0 });
                self.card(self.near(s.at, s.card), p, 0.0, 0.8 * env(ms, 0.0, 200.0, HIT, HIT + 60.0), WHITE);
                // Gone dull under the stamp.
                let [q0, q1, q2, q3] = p.corners(1.0).map(|v| self.px(v));
                let dull = 0.55 * seg(ms, HIT, HIT + 120.0) * if wreck.is_some() { 1.0 } else { 1.0 - seg(ms, 920.0, 1120.0) };
                self.poly(&[q0, q1, q3, q2], hex(0x10141e), dull, Blend::Normal);
                self.light_quad(p.corners(1.0), WHITE, white);
            }
        }
        let sparks = Burst { at, n: 44, speed: 520.0, dir: 0.0, spread: TAU, life: 0.45, size: 2.6, fall: 0.0, streaks: true, seed: 4 };
        self.burst((ms - HIT) / 1000.0, &sparks, &[BAD.a, BAD.b]);
    }

    /// What waits on the chain: each link chained to the one before, and
    /// what it targets.
    pub(super) fn links(&mut self, links: &[LinkView]) {
        for l in links {
            let a = 0.6 * l.snap.map_or(1.0, |ms| 1.0 - seg(ms, 0.0, 200.0));
            for &(r, _) in &l.targets {
                let (x, y) = spot(r);
                self.reticle(x, y, 1.0, 0.0, a);
            }
        }
        for w in links.windows(2).filter(|w| w[1].chained) {
            let (from, to) = (spot(w[0].at), spot(w[1].at));
            self.chain(from, to, w[1].grow, w[1].snap);
        }
    }

    /// A chain over the field, `grow` of the way there; breaking for
    /// `snap` ms.
    fn chain(&mut self, (x0, y0): P2, (x1, y1): P2, grow: f32, snap: Option<f32>) {
        let (dx, dy) = (x1 - x0, y1 - y0);
        let len = (dx * dx + dy * dy).sqrt();
        let n = (len * PX / 19.0).round() as u32;
        if n == 0 {
            return;
        }
        let (ux, uy) = (dx / len, dy / len);
        for i in 0..n {
            let k = (i as f32 + 0.5) / n as f32;
            if k > grow {
                break;
            }
            // Sagging up off the field a little; thrown apart as it breaks.
            let e = snap.map_or(0.0, |ms| out_cubic(seg(ms, 60.0, 360.0)));
            let (ox, oy) = ((rnd(29, i, 0) - 0.5) * 0.9 * e, (rnd(29, i, 1) - 0.5) * 0.9 * e);
            let z = 0.05 + (k * PI).sin() * 0.12 + e * rnd(29, i, 2) * 0.5;
            let turn = e * (rnd(29, i, 3) - 0.5) * 5.0;
            let (s, c) = turn.sin_cos();
            let (ax, ay) = (ux * c - uy * s, ux * s + uy * c);
            let (long, wide) = (13.0 / PX, if i % 2 == 0 { 6.5 } else { 2.2 } / PX);
            let pts: Vec<P2> = (0..=12)
                .map(|j| (j as f32 / 6.0 * PI).sin_cos())
                .map(|(s, c)| self.px(v3(x0 + dx * k + ox + ax * c * long - ay * s * wide, y0 + dy * k + oy + ay * c * long + ax * s * wide, z)))
                .collect();
            let a = 1.0 - e;
            let hot = snap.map_or(0.0, |ms| 1.0 - seg(ms, 0.0, 200.0));
            for p in pts.windows(2) {
                self.solid(p[0], p[1], 5.0, NIGHT, a * 0.7);
            }
            for p in pts.windows(2) {
                self.solid(p[0], p[1], 2.4, CHAIN, a);
                self.line(p[0], p[1], 3.0, WHITE, hot);
            }
        }
    }
}

/// A chain link's number, on its card's corner.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Badge {
    pub n: usize,
    pub x: f32,
    pub y: f32,
    pub r: f32,
    pub alpha: f32,
}

/// The numbers of the links waiting on the chain, in a `w` x `h` frame.
pub fn badges(links: &[LinkView], w: f32, h: f32) -> Vec<Badge> {
    let (cam, k) = (Camera::new(w, h), h / 800.0);
    links
        .iter()
        .filter(|l| l.chained && l.grow > 0.0)
        .map(|l| {
            let (x, y) = spot(l.at);
            // The corner to the right as seen, clear of the card's middle.
            let s = cam.project(v3(x + 0.34, y - 0.46, 0.06));
            let snap = l.snap.map_or(0.0, |ms| out_cubic(seg(ms, 0.0, 360.0)));
            Badge { n: l.n, x: s.x, y: s.y, r: 15.0 * k * out_back(l.grow) * (1.0 + 0.9 * snap), alpha: 1.0 - snap }
        })
        .collect()
}

/// The word NEGATED over a card: where, how big (1: across the card), its
/// slant and strength.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Word {
    pub x: f32,
    pub y: f32,
    pub size: f32,
    pub alpha: f32,
}

pub(super) fn word(s: &Stamp, ms: f32, w: f32, h: f32) -> Option<Word> {
    let cam = Camera::new(w, h);
    let p = stamped(s, ms);
    let (l, r) = (cam.project(p.at(0.0, 0.5)), cam.project(p.at(1.0, 0.5)));
    let off = if s.wreck.is_some() { Stamp::BREAK } else { 900.0 };
    let alpha = env(ms, 300.0, 360.0, off, off + 70.0);
    // It slams down on the card, and flies apart with it.
    let slam = lerp(3.4, 1.0, in_cubic(seg(ms, 300.0, Stamp::HIT))) * (1.0 + 0.4 * seg(ms, off, off + 70.0));
    let c = cam.project(p.p);
    (alpha > 0.0).then_some(Word { x: c.x, y: c.y, size: (r.x - l.x).abs() * slam, alpha })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fx::Ghost;

    fn casts() -> Vec<Cast> {
        let mut out = Vec::new();
        for player in [0, 1] {
            let foe = 1 - player;
            for (kind, at) in [
                (CastKind::Spell, CardRef::spell_trap(player, 0)),
                (CastKind::Trap, CardRef::spell_trap(player, 4)),
                (CastKind::Monster, CardRef::monster(player, 2)),
                (CastKind::Monster, CardRef::hand(player, 1)),
                (CastKind::Monster, CardRef::new(player, Location::Grave, 0)),
                (CastKind::Field, CardRef::field_zone(player)),
            ] {
                for targets in [vec![], vec![(CardRef::monster(foe, 1), 5), (CardRef::new(foe, Location::Grave, 0), 6)]] {
                    out.push(Cast { kind, card: 1, at, defense: false, was_set: kind == CastKind::Trap, hand: 5, targets, link: 1, from: None, placed: false, spent: false });
                }
            }
        }
        out
    }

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

    fn cards(items: &[DrawItem]) -> Vec<Vec3> {
        items
            .iter()
            .filter_map(|i| if let DrawItem::Quad { corners, .. } = i { Some(corners.iter().fold(v3(0.0, 0.0, 0.0), |a, (v, _)| a + *v) * 0.25) } else { None })
            .collect()
    }

    #[test]
    fn every_activation_draws_and_leaves_its_card_where_it_was() {
        for c in casts() {
            let end = c.dur().as_secs_f32() * 1000.0;
            for i in 0..=40 {
                drawn(|d| d.cast(&c, end * i as f32 / 40.0, None));
            }
            let last = cards(&drawn(|d| d.cast(&c, end, None)));
            assert_eq!(last.len(), 1, "{c:?}");
            if let Some(z) = zone_rect(c.at) {
                let (x, y) = z.center();
                assert!((last[0].x - x).abs() < 1e-3 && (last[0].y - y).abs() < 1e-3 && last[0].z < 0.03, "{c:?} {last:?}");
            }
        }
    }

    #[test]
    fn a_spell_from_the_hand_lies_in_its_zone_before_it_activates() {
        let c = Cast { kind: CastKind::Spell, card: 1, at: CardRef::spell_trap(0, 2), defense: false, was_set: false, hand: 5, targets: vec![], link: 1, from: Some((3, 0)), placed: true, spent: false };
        let at = |ms| cards(&drawn(|d| d.cast(&c, ms, None)))[0];
        let (x, y) = spot(c.at);
        for ms in [Cast::LANDS, c.placing() - 1.0, c.placing()] {
            assert!((at(ms).x - x).abs() < 1e-3 && (at(ms).y - y).abs() < 1e-3 && at(ms).z < 0.03);
        }
        assert!(at(Cast::FALLS).z > 0.5 && at(c.placing() + 300.0).z > 0.5);
    }

    #[test]
    fn a_monster_discarded_for_its_effect_stays_up_till_it_goes() {
        for p in [0, 1] {
            let c = Cast { kind: CastKind::Monster, card: 1, at: CardRef::hand(p, 2), defense: false, was_set: false, hand: 5, targets: vec![], link: 1, from: None, placed: false, spent: true };
            let last = cards(&drawn(|d| d.cast(&c, c.dur().as_secs_f32() * 1000.0, None)))[0];
            let up = aloft(c.at).p;
            assert!((last.x - up.x).abs() < 1e-3 && (last.y - up.y).abs() < 1e-3 && (last.z - up.z).abs() < 1e-3);
        }
    }

    #[test]
    fn a_wave_covers_the_whole_field_by_its_end() {
        for p in [0, 1] {
            assert_eq!(wave(0.0), 0.0);
            let (r, (x, y)) = (wave(FieldTurn::RUNS.1), spot(CardRef::field_zone(p)));
            for q in 0..2 {
                for z in [layout_corner(q, 0), layout_corner(q, 4)] {
                    assert!(((z.0 - x).powi(2) + (z.1 - y).powi(2)).sqrt() < r);
                }
            }
            for i in 0..=30 {
                drawn(|d| d.surge(&FieldTurn { player: p, card: Some(1) }, i as f32 * 40.0));
            }
        }
    }

    fn layout_corner(p: usize, z: usize) -> P2 {
        let r = zone_rect(CardRef::spell_trap(p, z)).unwrap();
        (if z == 0 { r.min_x() } else { r.max_x() }, if p == 0 { r.max_y() } else { r.min_y() })
    }

    #[test]
    fn a_negated_card_breaks_under_its_stamp_or_goes_back_down() {
        for at in [CardRef::spell_trap(1, 2), CardRef::monster(0, 0), CardRef::hand(1, 0)] {
            let ghost = Ghost { card: 2, at, defense: false, face_down: false, nth: 0, token: false, token_from: None, aloft: false, to: CardRef::new(at.player, Location::Grave, 0) };
            let kept = Stamp { card: 2, at, defense: false, by: Some(CardRef::spell_trap(0, 0)), link: 1, wreck: None };
            let broken = Stamp { wreck: Some(Wreck { ghost, pile: Some(CardRef::new(at.player, Location::Grave, 0)) }), ..kept };
            for (s, left) in [(kept, 1), (broken, 0)] {
                let end = s.dur().as_secs_f32() * 1000.0;
                for i in 0..=40 {
                    drawn(|d| d.stamp(&s, end * i as f32 / 40.0));
                }
                assert_eq!(cards(&drawn(|d| d.stamp(&s, end))).len(), left);
                assert!(word(&s, 600.0, 1280.0, 800.0).is_some() && word(&s, end, 1280.0, 800.0).is_none());
            }
        }
    }

    #[test]
    fn a_chain_of_one_has_no_number() {
        let link = |n, chained, snap| LinkView { n, at: CardRef::spell_trap(0, n), targets: vec![(CardRef::monster(1, 0), 1)], chained, grow: 1.0, snap };
        assert!(badges(&[link(1, false, None)], 1280.0, 800.0).is_empty());
        let two = [link(1, true, None), link(2, true, None)];
        assert_eq!(badges(&two, 1280.0, 800.0).iter().map(|b| b.n).collect::<Vec<_>>(), [1, 2]);
        let whole = drawn(|d| d.links(&two)).len();
        let gone = [link(1, true, None), link(2, true, Some(360.0))];
        assert!(drawn(|d| d.links(&gone)).len() < whole, "the chain has flown apart");
        assert_eq!(badges(&gone, 1280.0, 800.0)[1].alpha, 0.0);
    }
}
