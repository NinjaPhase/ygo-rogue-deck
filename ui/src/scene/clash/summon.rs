//! Summons and Sets (the mockup's chosen ones, `card-fx.js` and
//! `card-fx-ideas.js` in `docs/design/ui-themes/`): Drop, Pedestal, Gate,
//! Snap, Lock on, Vortex, Level stars and Pop. Each kind has one colour, so
//! it's known at a glance; a Normal Summon has its player's.

use super::*;
use crate::fx::{Arrival, Arrive, Summon};
use crate::scene::camera::{FIELD_ANGLE, FIELD_X};
use crate::scene::layout::{self, Placement};

/// Tipped up to face the camera.
pub(super) const FACE: f32 = -FIELD_ANGLE;
pub(super) const NIGHT: Rgb = [0.0, 0.02, 0.05];
const GOLD: Rgb = hex(0xffd34d);

pub(super) const YOURS: Lights = Lights { a: hex(0x19f0ff), b: hex(0xa9fbff), c: WHITE };
pub(super) const THEIRS: Lights = Lights { a: hex(0xff2bd6), b: hex(0xff9bea), c: hex(0xfff0fc) };
pub(super) const TRIBUTE: Lights = Lights { a: GOLD, b: hex(0xfff3b0), c: WHITE };
pub(super) const GATE: Lights = Lights { a: hex(0xb45cff), b: hex(0xff7ae6), c: hex(0xf6e6ff) };
pub(super) const RITUAL: Lights = Lights { a: hex(0x3f8bff), b: hex(0x9cc8ff), c: hex(0xeef6ff) };
pub(super) const FLIP: Lights = Lights { a: hex(0xffa63b), b: hex(0xffd79a), c: hex(0xfff6e6) };
pub(super) const SPELL: Lights = Lights { a: hex(0x1fd6a0), b: hex(0x8dffdc), c: hex(0xeafff8) };
pub(super) const PINK: Rgb = hex(0xffd0ea);

/// A Summon and what the duel knows of it.
#[derive(Debug, Clone, PartialEq)]
pub struct SummonView {
    pub summon: Summon,
    /// The Levels of its first monster, and of each one used for it (a
    /// Ritual's stars).
    pub level: u8,
    pub used: Vec<u8>,
}

impl SummonView {
    /// Whether the card in zone `r` has settled there, `ms` in: its plate
    /// shows from then on.
    pub fn settled(&self, r: CardRef, ms: f32) -> bool {
        let s = &self.summon;
        s.cards.iter().position(|c| c.at == r).is_none_or(|i| s.motion(i, ms) >= s.hit() + if s.meteor().is_some() { 420.0 } else { 180.0 })
    }
}

/// A card's pose where `Placement` puts it.
pub(super) fn posed(p: Placement) -> Pose {
    let over = p.rot.y.abs() > 1.5;
    Pose {
        p: p.pos,
        rx: p.rot.x,
        ry: if over { PI } else { 0.0 },
        rz: if over { p.roll - p.rot.z } else { p.roll + p.rot.z },
        s: 1.0,
    }
}

pub(super) fn lying(at: CardRef, defense: bool, face_down: bool) -> Pose {
    zone_rect(at).map_or(home(at, defense), |z| posed(layout::field_placement(at.player, z, defense, face_down, 0.002)))
}

/// `k` of the way from `a` to `b`, turning the short way round, `arc`
/// mockup pixels higher midway.
pub(super) fn between(a: Pose, b: Pose, k: f32, arc: f32) -> Pose {
    let turn = |x: f32, y: f32| x + ((y - x + PI).rem_euclid(TAU) - PI) * k;
    let mut p = a.p + (b.p - a.p) * k;
    p.z += (k * PI).sin() * arc / PX;
    Pose { p, rx: lerp(a.rx, b.rx, k), ry: turn(a.ry, b.ry), rz: turn(a.rz, b.rz), s: lerp(a.s, b.s, k) }
}

/// Over zone `at`, `z` mockup pixels up, facing the camera.
pub(super) fn held_up(at: CardRef, z: f32, tip: f32, s: f32, face_down: bool) -> Pose {
    let (x, y) = zone_rect(at).map_or((FIELD_X, 0.0), |z| z.center());
    // Face down, the same plane seen from behind.
    let (rx, ry) = if face_down { (-FACE * tip, PI) } else { (FACE * tip, 0.0) };
    Pose { p: v3(x, y, z / PX), rx, ry, rz: 0.0, s }
}

/// Where a card used for the Summon was.
pub(super) fn was(s: &Summon, g: &crate::fx::Ghost) -> Pose {
    let p = g.at.player;
    match g.at.loc {
        Location::Hand => in_hand(p, g.at.idx, s.hands[p]),
        _ => lying(g.at, g.defense, g.face_down),
    }
}

pub(super) fn in_hand(p: usize, i: usize, len: usize) -> Pose {
    posed(layout::hand_placement(p, i, len.max(i + 1), p != HUMAN, false))
}

impl Draw<'_> {
    pub(super) fn summon(&mut self, v: &SummonView, ms: f32, start: Option<Placement>) {
        let s = &v.summon;
        if let Some(a) = s.meteor() {
            return self.meteor(v, a, ms, start);
        }
        if s.how.own() {
            return self.summon_own(s, ms);
        }
        let t = s.motion(0, ms);
        // The field steps back.
        let dim = match s.how {
            Arrive::Normal => 0.20 * env(t, 0.0, 200.0, 560.0, 860.0),
            Arrive::Tribute => 0.35 * env(t, 0.0, 300.0, 1050.0, 1450.0),
            Arrive::Special => 0.30 * env(ms, 0.0, 200.0, s.dur().as_secs_f32() * 1000.0 - 400.0, s.dur().as_secs_f32() * 1000.0 - 80.0),
            Arrive::Flip => 0.20 * env(t, 0.0, 200.0, 620.0, 940.0),
            Arrive::Revive => 0.50 * env(ms, 0.0, 250.0, s.dur().as_secs_f32() * 1000.0 - 400.0, s.dur().as_secs_f32() * 1000.0 - 80.0),
            Arrive::Fusion => 0.55 * env(t, 100.0, 400.0, 1500.0, 1950.0),
            Arrive::Ritual => 0.60 * env(t, 80.0, 400.0, 1650.0, 2100.0),
            Arrive::Set => 0.12 * env(t, 0.0, 200.0, 560.0, 860.0),
            Arrive::Token if s.sigil.is_some() => 0.2 * env(ms, 0.0, 200.0, 700.0, 1000.0),
            Arrive::Token | Arrive::Circle | Arrive::Arch | Arrive::Hands => 0.0,
            Arrive::Become => 0.25 * env(t, 0.0, 200.0, 600.0, 900.0),
        };
        self.screen(NIGHT, dim);
        if let Some(r) = s.spell {
            let l = if s.how == Arrive::Ritual { RITUAL } else { SPELL };
            self.zone_glow(r, l, env(t, 0.0, 120.0, 1400.0, 1800.0), 0.0);
        }
        if s.how == Arrive::Revive {
            self.revived(s, ms);
        }
        for (i, c) in s.cards.iter().enumerate() {
            let t = s.motion(i, ms);
            if t < 0.0 {
                continue;
            }
            // Where it leaves the hand from: as it was last drawn there.
            let from = start.filter(|_| i == 0).map(posed).or_else(|| c.from.map(|(n, _)| in_hand(c.at.player, n, s.hands[c.at.player])));
            match s.how {
                Arrive::Normal => self.dropped(c, t, from),
                Arrive::Tribute => self.pedestal(s, c, t, from),
                Arrive::Special => self.gated(c, t, ms),
                // All together, above.
                Arrive::Revive => {}
                // Drawn apart.
                Arrive::Circle | Arrive::Arch | Arrive::Hands => {}
                Arrive::Flip => {
                    self.flipped(c, t);
                    if let Some(a) = s.ace {
                        if a.cut_in {
                            self.screen(NIGHT, super::ace::DIM * (1.0 - seg(t, 0.0, 300.0)));
                        }
                        let (x, y) = zone_rect(c.at).map_or((0.0, 0.0), |z| z.center());
                        self.shock(t - 560.0, x, y, 240.0, super::ace::glow(a.element).a, 0.8, 4.0);
                    }
                }
                Arrive::Set => self.locked(c, t, from),
                Arrive::Fusion => self.vortex(s, c, t, ms),
                Arrive::Ritual => {
                    self.stars(v, c, t, ms, from);
                }
                // Once its light has come.
                Arrive::Token if t < s.lead() => {}
                Arrive::Token => self.pop(c, t - s.lead(), i as u32),
                Arrive::Become => self.become_it(s, c, t),
            }
        }
        let flash = match s.how {
            Arrive::Tribute => 0.3 * (1.0 - seg(t, Summon::CRUSH, Summon::CRUSH + 220.0)) * f32::from(t >= Summon::CRUSH),
            Arrive::Fusion => 0.55 * (1.0 - seg(t, 1080.0, 1300.0)) * f32::from(t >= 1080.0),
            Arrive::Ritual => 0.4 * (1.0 - seg(t, 1480.0, 1700.0)) * f32::from(t >= 1480.0),
            _ => 0.0,
        };
        self.screen(WHITE, flash);
    }

    // ---- the pieces they share

    pub(super) fn screen(&mut self, c: Rgb, a: f32) {
        if a > 0.003 {
            self.items.push(DrawItem::Screen { rect: [0.0, 0.0, self.cam.width, self.cam.height], uv: [0.0; 4], tex: None, tint: [c[0], c[1], c[2], a] });
        }
    }

    /// The full-size picture if it's drawn: these cards come close.
    pub(super) fn near(&self, r: CardRef, card: duel_core::CardId) -> (TexId, TexId) {
        (self.t.full_or_card(card), self.face(r, card, None).1)
    }

    pub(super) fn zone_glow(&mut self, r: CardRef, l: Lights, a: f32, grow: f32) {
        let Some(z) = zone_rect(r).filter(|_| a > 0.003) else { return };
        let g = grow / PX;
        let (x0, x1, y0, y1) = (z.min_x() + 0.04 - g, z.max_x() - 0.04 + g, z.min_y() + 0.04 - g, z.max_y() - 0.04 + g);
        let q = [(x0, y0), (x1, y0), (x1, y1), (x0, y1)].map(|(x, y)| self.px(v3(x, y, 0.01)));
        self.poly(&q, l.a, a * 0.3, Blend::Light);
        for i in 0..4 {
            self.line(q[i], q[(i + 1) % 4], 7.0, l.a, a * 0.4);
            self.line(q[i], q[(i + 1) % 4], 2.0, l.b, a);
        }
    }

    /// A card landing: a ring, dust, its zone lit.
    pub(super) fn land(&mut self, r: CardRef, t: f32, l: Lights, w: f32) {
        let Some(z) = zone_rect(r).filter(|_| (0.0..=600.0).contains(&t)) else { return };
        let (x, y) = z.center();
        self.zone_glow(r, l, 1.0 - seg(t, 60.0, 420.0), 10.0 * w * seg(t, 0.0, 300.0));
        let k = seg(t, 0.0, 420.0);
        self.ring(x, y, (60.0 + 90.0 * w) * out_cubic(k), l.a, 3.5 * w * (1.0 - k) + 0.4, 1.0 - seg(t, 80.0, 420.0));
        for i in 0..5 {
            // From along the card, not one point.
            let q = v3(x + (i as f32 - 2.0) * 0.14, y + (rnd(5, i, 9) - 0.5) * 0.7, 0.05);
            let at = self.px(q);
            self.burst(t / 1000.0, &Burst { at, n: (4.0 * w).ceil() as u32, speed: 330.0 * w, dir: 0.0, spread: TAU, life: 0.5, size: 2.2, fall: 160.0, streaks: false, seed: 50 + i }, &[l.a, l.b, l.c]);
        }
    }

    /// A hole in the field: dark, with arms turning into it.
    pub(super) fn hole(&mut self, c: Vec3, r: f32, l: Lights, a: f32, ms: f32) {
        if a <= 0.003 || r <= 1.0 {
            return;
        }
        let on = |k: f32, q: f32| c + v3(q.cos() * r * k / PX, q.sin() * r * k / PX, 0.0);
        for (k, dark, al) in [(1.0, hex(0x2a0650), 0.6), (0.8, [0.0; 3], 0.85)] {
            let rim: Vec<P2> = (0..40).map(|i| self.px(on(k, i as f32 / 20.0 * PI))).collect();
            self.poly(&rim, dark, a * al, Blend::Normal);
        }
        for i in 0..5 {
            let arm: Vec<P2> = (0..14).map(|j| j as f32 / 13.0).map(|k| self.px(on(k, i as f32 * 1.257 + k * 2.6 - ms / 260.0))).collect();
            for p in arm.windows(2) {
                self.line(p[0], p[1], 2.0, if i % 2 == 1 { l.a } else { l.b }, a * 0.55);
            }
        }
        let rim: Vec<P2> = (0..=48).map(|i| self.px(on(1.0, i as f32 / 24.0 * PI))).collect();
        for p in rim.windows(2) {
            self.line(p[0], p[1], 12.0, l.a, a * 0.35);
            self.line(p[0], p[1], 4.0, l.a, a);
        }
    }

    /// A seal lying on the field: two rings, a turning square, ticks.
    pub(super) fn seal(&mut self, x: f32, y: f32, r: f32, l: Lights, a: f32, ms: f32) {
        if a <= 0.003 || r <= 0.0 {
            return;
        }
        self.ring(x, y, r, l.a, 2.4, a);
        self.ring(x, y, r * 0.82, l.b, 1.1, a * 0.7);
        let on = |k: f32, q: f32| v3(x + q.cos() * r * k / PX, y + q.sin() * r * k / PX, 0.02);
        let sq: Vec<P2> = (0..=4).map(|i| self.px(on(0.82, ms / 600.0 + i as f32 * FRAC_PI_2))).collect();
        for p in sq.windows(2) {
            self.line(p[0], p[1], 1.6, l.a, a * 0.85);
        }
        for i in 0..24 {
            let q = i as f32 / 12.0 * PI - ms / 1400.0;
            let (p, e) = (self.px(on(if i % 3 == 0 { 0.87 } else { 0.93 }, q)), self.px(on(1.0, q)));
            self.line(p, e, 1.2, l.b, a * 0.7);
        }
    }

    /// Light rising off the field.
    pub(super) fn motes(&mut self, x: f32, y: f32, l: Lights, a: f32, ms: f32) {
        if a <= 0.0 {
            return;
        }
        for i in 0..22 {
            let k = (ms / 700.0 + rnd(71, i, 0)).fract();
            let p = v3(x + (rnd(71, i, 1) - 0.5) * 96.0 / PX, y + (rnd(71, i, 2) - 0.5) * 124.0 / PX, k * 110.0 / PX);
            self.dot(self.px(p), 6.0, if i % 3 == 0 { l.c } else { l.a }, a * (k * PI).sin());
        }
    }

    /// Cracks running out over the field.
    pub(super) fn cracks(&mut self, x: f32, y: f32, r: f32, l: Lights, a: f32) {
        if a <= 0.003 || r <= 0.0 {
            return;
        }
        for i in 0..11u32 {
            let q = i as f32 / 11.0 * TAU + rnd(4, i, 0) * 0.5;
            let len = r * (0.5 + rnd(4, i, 1) * 0.5);
            let pts: Vec<P2> = (0..7u32)
                .map(|j| {
                    let k = j as f32 / 6.0;
                    let w = (rnd(4, i, j + 2) - 0.5) * 26.0 * k;
                    self.px(v3(x + (q.cos() * len * k - q.sin() * w) / PX, y + (q.sin() * len * k + q.cos() * w) / PX, 0.01))
                })
                .collect();
            for p in pts.windows(2) {
                self.line(p[0], p[1], 7.0, l.a, a * 0.5);
                self.line(p[0], p[1], 1.8, l.c, a);
            }
        }
    }

    pub(super) fn lightning(&mut self, a: P2, b: P2, seed: u32, c: Rgb, al: f32) {
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let len = (dx * dx + dy * dy).sqrt().max(1.0);
        let pts: Vec<P2> = (0..=9u32)
            .map(|i| {
                let k = i as f32 / 9.0;
                let o = (rnd(seed, i, 0) - 0.5) * 24.0 * self.k * (k * PI).sin();
                (a.0 + dx * k - dy / len * o, a.1 + dy * k + dx / len * o)
            })
            .collect();
        for p in pts.windows(2) {
            self.line(p[0], p[1], 5.6, c, al * 0.35);
            self.line(p[0], p[1], 1.4, c, al);
            self.line(p[0], p[1], 0.6, WHITE, al);
        }
    }

    /// A Level star on the screen.
    fn level_star(&mut self, (x, y): P2, r: f32, c: Rgb, a: f32) {
        // A fan from its middle: a star isn't convex.
        let mut pts = vec![(x, y)];
        pts.extend((0..=10).map(|j| {
            let q = -FRAC_PI_2 + j as f32 * PI / 5.0;
            let l = r * self.k * if j % 2 == 1 { 0.45 } else { 1.0 };
            (x + q.cos() * l, y + q.sin() * l)
        }));
        self.poly(&pts, c, a, Blend::Normal);
    }

    // ---- the Summons

    /// Normal: it hangs for a moment, then lands with weight.
    fn dropped(&mut self, c: &Arrival, t: f32, from: Option<Pose>) {
        let l = if c.at.player == HUMAN { YOURS } else { THEIRS };
        self.zone_glow(c.at, l, 0.8 * env(t, 60.0, 260.0, 440.0, 480.0), 0.0);
        let rest = lying(c.at, c.defense, c.face_down);
        let up = held_up(c.at, 150.0, 0.8, 1.45, c.face_down);
        let from = from.unwrap_or(Pose { s: 0.4, ..up });
        let p = if t < 370.0 { between(from, up, out_cubic(seg(t, 0.0, 300.0)), 30.0) } else { between(up, rest, in_cubic(seg(t, 370.0, 470.0)), 0.0) };
        self.card(self.near(c.at, c.card), p, 0.8 * env(t, 460.0, 475.0, 480.0, 640.0), 0.5 * env(t, 100.0, 300.0, 420.0, 700.0), l.a);
        self.land(c.at, t - 470.0, l, 1.0);
    }

    /// Tribute: the Tributes stack up in the zone, and the monster comes
    /// down on them and breaks the stack.
    fn pedestal(&mut self, s: &Summon, c: &Arrival, t: f32, from: Option<Pose>) {
        const HIT: f32 = Summon::CRUSH;
        let rest = lying(c.at, c.defense, c.face_down);
        let (x, y) = (rest.p.x, rest.p.y);
        let mine = c.at.player == HUMAN;
        let mut broken = Vec::new();
        for (i, w) in s.used.iter().enumerate() {
            let k = i as f32;
            let stack = Pose { p: v3(x, y, (10.0 + k * 9.0) / PX), rz: if mine { 0.0 } else { PI } + if i % 2 == 1 { 0.12 } else { -0.1 }, ..lying(c.at, false, false) };
            let p = between(was(s, &w.ghost), stack, in_out(seg(t, k * 90.0, 360.0 + k * 90.0)), 60.0);
            if t < HIT {
                self.card(self.face(w.ghost.at, w.ghost.card, w.ghost.token_from), p, 0.5 * seg(t, 700.0, HIT), seg(t, 420.0, 800.0), TRIBUTE.a);
            } else {
                broken.push((w, p, if i % 2 == 1 { 1.0 } else { -1.0 }));
            }
        }
        self.cracks(x, y, 210.0 * out_cubic(seg(t, HIT, HIT + 120.0)), TRIBUTE, env(t, HIT - 5.0, HIT + 10.0, HIT + 140.0, HIT + 590.0));
        // Up out of the hand once they are stacked, then down.
        let high = held_up(c.at, 260.0, 1.0, 1.9, c.face_down);
        let from = from.unwrap_or(Pose { s: 0.4, ..high });
        let p = if t < 720.0 { between(from, high, in_out(seg(t, 330.0, 690.0)), 40.0) } else { between(high, rest, in_cubic(seg(t, 720.0, HIT)), 0.0) };
        self.card(self.near(c.at, c.card), p, env(t, HIT - 10.0, HIT + 5.0, HIT + 15.0, HIT + 260.0), seg(t, 200.0, 500.0) * (1.0 - seg(t, HIT + 150.0, HIT + 550.0)), TRIBUTE.a);
        for (w, p, dir) in broken {
            self.wreck(w, p, t - HIT, dir, TRIBUTE);
        }
        self.land(c.at, t - HIT, TRIBUTE, 1.8);
    }

    /// Special: a hole opens in the zone and it rises out of it.
    fn gated(&mut self, c: &Arrival, t: f32, ms: f32) {
        let rest = lying(c.at, c.defense, c.face_down);
        let (x, y) = (rest.p.x, rest.p.y);
        self.hole(v3(x, y, 0.012), 74.0 * out_back(seg(t, 0.0, 280.0)) * (1.0 - in_cubic(seg(t, 780.0, 960.0))), GATE, 1.0, ms);
        self.motes(x, y, GATE, env(t, 120.0, 300.0, 700.0, 900.0), ms);
        if t > 220.0 {
            let k = out_cubic(seg(t, 220.0, 620.0));
            let up = |k: f32| held_up(c.at, lerp(2.0, 92.0, k), 1.2, lerp(0.25, 1.25, k), c.face_down);
            let p = if t < 760.0 { up(k) } else { between(up(1.0), rest, in_cubic(seg(t, 760.0, 880.0)), 0.0) };
            self.card(self.near(c.at, c.card), p, 1.0 - seg(t, 240.0, 560.0), 1.0 - seg(t, 800.0, 1150.0), GATE.a);
        }
        self.land(c.at, t - 880.0, GATE, 1.0);
    }

    /// Flip: light leaks from under it, it jumps, and turns over.
    fn flipped(&mut self, c: &Arrival, t: f32) {
        let (down, rest) = (lying(c.at, true, true), lying(c.at, c.defense, c.face_down));
        let (x, y) = (rest.p.x, rest.p.y);
        self.zone_glow(c.at, FLIP, env(t, 0.0, 240.0, 560.0, 760.0), 0.0);
        self.dot(self.px(v3(x, y, 0.03)), 120.0 * env(t, 0.0, 280.0, 560.0, 700.0), FLIP.a, 0.8);
        let mut p = between(down, rest, in_out(seg(t, 300.0, 540.0)), 0.0);
        p.p.x += (t / 13.0).sin() * 2.4 * env(t, 0.0, 200.0, 260.0, 320.0) / PX;
        p.p.z += 120.0 / PX * (seg(t, 280.0, 560.0) * PI).sin();
        self.card(self.near(c.at, c.card), p, env(t, 400.0, 430.0, 440.0, 640.0), env(t, 0.0, 260.0, 600.0, 950.0), FLIP.a);
        self.star(self.px(v3(x, y, 60.0 / PX)), 170.0 * out_cubic(seg(t, 410.0, 500.0)), FLIP.a, env(t, 400.0, 420.0, 460.0, 660.0));
        self.land(c.at, t - 560.0, FLIP, 1.0);
    }

    /// Set: a lighter Drop. It turns over on its way up, hangs, and lands
    /// face down; brackets close on it, and a scan line locks it.
    fn locked(&mut self, c: &Arrival, t: f32, from: Option<Pose>) {
        const HIT: f32 = 470.0;
        let rest = lying(c.at, c.defense, c.face_down);
        let up = held_up(c.at, 120.0, 0.8, 1.35, c.face_down);
        let from = from.unwrap_or(Pose { s: 0.4, ..up });
        let p = if t < 370.0 { between(from, up, out_cubic(seg(t, 0.0, 300.0)), 30.0) } else { between(up, rest, in_cubic(seg(t, 370.0, HIT)), 0.0) };
        let l = if c.at.player == HUMAN { YOURS } else { THEIRS };
        self.zone_glow(c.at, l, 0.6 * env(t, 60.0, 260.0, 440.0, 480.0), 0.0);
        self.card(self.face(c.at, c.card, None), p, 0.0, 0.4 * env(t, 100.0, 300.0, 420.0, 600.0), l.a);
        self.land(c.at, t - HIT, l, 0.7);
        let a = env(t, HIT, 540.0, 700.0, 880.0);
        let [q0, q1, q2, q3] = rest.corners(1.5 - 0.36 * out_cubic(seg(t, HIT, 640.0)));
        let o = [q0, q1, q3, q2].map(|v| self.px(v));
        for i in 0..4 {
            let m = o[i];
            for n in [o[(i + 1) % 4], o[(i + 3) % 4]] {
                let e = (lerp(m.0, n.0, 0.22), lerp(m.1, n.1, 0.22));
                self.solid(m, e, 5.0, NIGHT, a * 0.5);
                self.solid(m, e, 2.4, l.a, a);
            }
        }
        if t > 600.0 && t < 820.0 {
            let k = seg(t, 600.0, 820.0);
            let (u, v) = (rest.at(0.0, k), rest.at(1.0, k));
            let (u, v) = (self.px(u), self.px(v));
            self.line(u, v, 7.0, l.a, 0.4);
            self.line(u, v, 2.0, l.a, 0.9);
        }
    }

    /// A line that isn't light: seen on a pale field too.
    pub(super) fn solid(&mut self, a: P2, b: P2, w: f32, c: Rgb, alpha: f32) {
        let n = self.items.len();
        self.line(a, b, w, c, alpha);
        for i in &mut self.items[n..] {
            if let DrawItem::Poly { blend, .. } = i {
                *blend = Blend::Normal;
            }
        }
    }

    /// Fusion: a vortex takes the materials in, and the Fusion Monster
    /// flies out of it to its zone.
    fn vortex(&mut self, s: &Summon, c: &Arrival, t: f32, ms: f32) {
        let mid = self.whirl(s, t, ms);
        if t > 1090.0 {
            let show = Pose { p: mid + v3(0.0, 0.1, 0.5), rx: FACE, ry: 0.0, rz: 0.0, s: 2.0 };
            let p = if t < 1690.0 {
                Pose { s: 2.0 * out_back(seg(t, 1090.0, 1330.0)).max(0.03), ry: (1.0 - out_cubic(seg(t, 1090.0, 1400.0))) * -2.4, ..show }
            } else {
                between(show, lying(c.at, c.defense, c.face_down), in_cubic(seg(t, 1690.0, 1800.0)), 0.0)
            };
            self.card(self.near(c.at, c.card), p, (1.0 - seg(t, 1100.0, 1400.0)).max(env(t, 1790.0, 1805.0, 1810.0, 2000.0)), 1.0 - seg(t, 1850.0, 2200.0), GATE.a);
        }
        self.land(c.at, t - 1800.0, GATE, 1.5);
    }

    /// The vortex, till it bursts (at 1080); its middle.
    pub(super) fn whirl(&mut self, s: &Summon, t: f32, ms: f32) -> Vec3 {
        let mid = v3(FIELD_X - 0.25, -0.15, 0.8);
        self.hole(mid, 120.0 * out_cubic(seg(t, 220.0, 620.0)) * (1.0 - in_cubic(seg(t, 1200.0, 1480.0))), GATE, env(t, 220.0, 420.0, 1200.0, 1480.0), ms * 1.8);
        let n = s.used.len().max(1) as f32;
        for (i, w) in s.used.iter().enumerate().filter(|_| t < 1070.0) {
            let e = seg(t, 180.0, 1060.0);
            let q = PI + i as f32 / n * TAU + in_cubic(e) * 9.0 + e * 2.0;
            let r = 150.0 * (1.0 - in_cubic(e)) / PX;
            let orbit = Pose { p: mid + v3(q.cos() * r, q.sin() * r * 0.8, 0.15), rx: FACE * 0.7, ry: 0.0, rz: 0.0, s: 1.15 * (1.0 - 0.8 * in_cubic(e)) };
            let k = out_cubic(seg(t, 180.0, 460.0));
            let mut p = between(was(s, &w.ghost), orbit, k, 0.0);
            p.rz += in_cubic(e) * 5.0;
            self.card(self.face(w.ghost.at, w.ghost.card, w.ghost.token_from), p, seg(t, 700.0, 1050.0) * 0.9, k, GATE.a);
        }
        let at = self.px(mid);
        let core = env(t, 500.0, 1080.0, 1100.0, 1500.0);
        self.dot(at, 170.0 * core, GATE.a, core);
        self.star(at, 330.0 * out_cubic(seg(t, 1070.0, 1180.0)), GATE.b, env(t, 1060.0, 1090.0, 1140.0, 1420.0));
        self.burst((t - 1080.0) / 1000.0, &Burst { at, n: 60, speed: 620.0, dir: 0.0, spread: TAU, life: 0.8, size: 3.0, fall: 0.0, streaks: false, seed: 8 }, &[GATE.a, GATE.b, GATE.c]);
        if t > 400.0 && t < 1080.0 {
            let step = (t / 50.0) as u32;
            for i in 0..4 {
                let q = rnd(step, i, 0) * 7.0;
                self.lightning(at, (at.0 + q.cos() * 120.0 * self.k, at.1 + q.sin() * 80.0 * self.k), step + i * 9, GATE.b, 0.8);
            }
        }
        mid
    }

    /// Ritual: the Tributes give up their Level stars, which fill the
    /// places over the Ritual Monster's shadow till it's real.
    /// (An ace leaves as a meteor from up there, at 1720.) Where it's held.
    pub(super) fn stars(&mut self, v: &SummonView, c: &Arrival, t: f32, ms: f32, from: Option<Pose>) -> Pose {
        const REAL: f32 = 1480.0;
        let s = &v.summon;
        let rest = lying(c.at, c.defense, c.face_down);
        let side = if c.at.player == HUMAN { 1.0 } else { -1.0 };
        self.seal(rest.p.x, rest.p.y, 80.0 * out_cubic(seg(t, 300.0, 600.0)), RITUAL, env(t, 300.0, 520.0, 1800.0, 2100.0), ms);

        let mid = FIELD_X - 0.25;
        let up = Pose { p: v3(mid, 0.35 * side, 1.31), rx: FACE, ry: 0.0, rz: 0.0, s: 1.75 };
        let start = from.unwrap_or(Pose { s: 0.3, ..up });
        let p = if t < 1720.0 { between(start, up, in_out(seg(t, 420.0, 720.0)), 60.0) } else { between(up, rest, in_cubic(seg(t, 1720.0, 1820.0)), 0.0) };
        let white = env(t, 1470.0, 1490.0, 1500.0, 1720.0).max(env(t, 1810.0, 1825.0, 1830.0, 2000.0));
        let ace = s.ace.is_some();
        let white = if ace { white.max(in_cubic(seg(t, 1630.0, 1720.0))) } else { white };
        let here = !ace || t < 1720.0;
        if here {
            self.card(self.near(c.at, c.card), p, 0.0, if t < REAL { 0.5 * seg(t, 420.0, 720.0) } else { 1.0 - seg(t, 1950.0, 2250.0) }, RITUAL.a);
        }
        // Only its shadow, till it's paid for.
        let q = p.corners(1.0);
        let q = [q[0], q[1], q[3], q[2]].map(|v| self.px(v));
        self.poly(&q, hex(0x041232), 0.86 * seg(t, 520.0, 720.0) * (1.0 - seg(t, REAL, 1600.0)), Blend::Normal);
        if here {
            self.poly(&q, WHITE, white, Blend::Light);
        }

        // The Tributes, to either side of it.
        let spots: Vec<Pose> = (0..s.used.len())
            .map(|i| {
                let (row, right) = ((i / 2) as f32, i % 2 == 1);
                let x = (250.0 + row * 74.0) / PX;
                Pose { p: v3(mid + if right { x } else { -x }, 0.5 * side, 0.52 + row * 0.1), rx: FACE * 0.8, ry: 0.0, rz: 0.0, s: 1.15 }
            })
            .collect();
        for (w, &spot) in s.used.iter().zip(&spots) {
            if t < Summon::OFFERED {
                let p = between(was(s, &w.ghost), spot, in_out(seg(t, 160.0, 520.0)), 60.0);
                self.card(self.face(w.ghost.at, w.ghost.card, w.ghost.token_from), p, 0.75 * seg(t, 700.0, Summon::OFFERED), seg(t, 400.0, 700.0), RITUAL.a);
            } else {
                self.rise(w, spot, t - Summon::OFFERED, RITUAL);
            }
        }

        // Their stars. What they have over its Level flies off past the row.
        let need = v.level.max(1) as usize;
        let mut owed: Vec<(usize, usize, usize)> = Vec::new(); // whose, which of its, of how many
        for (i, &n) in v.used.iter().enumerate().take(spots.len()) {
            owed.extend((0..n as usize).map(|k| (i, k, n as usize)));
        }
        // Some count as the whole Tribute: the last one gives the rest.
        while owed.len() < need && !spots.is_empty() {
            owed.push((spots.len() - 1, 0, 1));
        }
        owed.truncate(need + 4);
        let gap = 595.0 / (need as f32 - 1.0).max(7.0);
        let head = self.px(up.at(0.5, 0.0));
        for i in 0..need {
            self.level_star(self.slot(head, i, need), 11.0, hex(0x3c64be), 0.55 * env(t, 520.0, 660.0, 1500.0, 1680.0));
        }
        for (i, &(whose, k, of)) in owed.iter().enumerate() {
            let at = 700.0 + i.min(need) as f32 * gap;
            let e = in_out(seg(t, at, at + 260.0));
            let extra = i >= need;
            let to = if extra { (head.0 + (i - need) as f32 * 25.0 * self.k, head.1 - 62.0 * self.k) } else { self.slot(head, i, need) };
            let top = self.px(spots[whose].at(0.5, 0.0));
            let src = (top.0 + (k as f32 - (of as f32 - 1.0) / 2.0) * 13.0 * self.k, top.1 - 12.0 * self.k);
            let p = (lerp(src.0, to.0, e), lerp(src.1, to.1, e) - (e * PI).sin() * 60.0 * self.k);
            let out = if extra { 1.0 - seg(t, at + 200.0, at + 420.0) } else { 1.0 - seg(t, 1500.0, 1680.0) };
            let seen = seg(t, 480.0, 600.0) * out;
            // Its glow under it, or the row runs together.
            self.dot(p, 18.0 + 16.0 * env(t, at + 220.0, at + 260.0, at + 270.0, at + 420.0), GOLD, lerp(0.15, 0.45, e) * seen);
            self.level_star(p, lerp(7.0, 12.0, e), GOLD, seen);
        }
        if !ace {
            self.land(c.at, t - 1820.0, RITUAL, 1.5);
        }
        up
    }

    /// The place of star `i` of `n`, over the card's top edge.
    fn slot(&self, (x, y): P2, i: usize, n: usize) -> P2 {
        (x + (i as f32 - (n as f32 - 1.0) / 2.0) * 25.0 * self.k, y - 26.0 * self.k)
    }

    /// Its card going up in motes of light, which run to its pile.
    pub(super) fn rise(&mut self, w: &Wreck, p: Pose, t: f32, l: Lights) {
        const NX: u32 = 8;
        const NY: u32 = 12;
        let (face, _) = self.face(w.ghost.at, w.ghost.card, w.ghost.token_from);
        for i in 0..NX * NY {
            let (cu, cv) = (((i % NX) as f32 + 0.5) / NX as f32, ((i / NX) as f32 + 0.5) / NY as f32);
            let from = rnd(23, i, 0) * 170.0 + (1.0 - cv) * 170.0;
            let k = seg(t, from, from + 330.0);
            if k >= 1.0 {
                continue;
            }
            let (hu, hv) = (0.5 / NX as f32 * (1.0 - 0.75 * k), 0.5 / NY as f32 * (1.0 - 0.75 * k));
            let uv = [(cu - hu, cv - hv), (cu + hu, cv - hv), (cu + hu, cv + hv), (cu - hu, cv + hv)];
            let world = uv.map(|(u, v)| p.at(u, v) + v3(0.0, 0.0, 170.0 / PX * k * k));
            self.items.push(DrawItem::Poly {
                verts: world.iter().zip(uv).map(|(&q, (u, v))| (self.cam.clip(q), [u, v])).collect(),
                tex: Some(face),
                tint: [1.0, 1.0, 1.0, 1.0 - k],
                blend: Blend::Normal,
            });
            let on = world.map(|q| self.px(q));
            self.poly(&on, if k > 0.1 { l.b } else { l.a }, (1.0 - k) * ((t / 160.0).min(1.0) * 0.55 + k * 0.4), Blend::Light);
        }
        self.to_pile(w, p, t, l);
    }

    /// A Token pops up with a bounce.
    fn pop(&mut self, c: &Arrival, t: f32, i: u32) {
        let rest = lying(c.at, c.defense, c.face_down);
        let mut p = Pose { s: out_back(seg(t, 0.0, 260.0)).max(0.05), ..rest };
        p.p.z += 60.0 / PX * (seg(t, 0.0, 300.0) * PI).sin();
        self.card(self.face(c.at, c.card, None), p, 1.0 - seg(t, 0.0, 240.0), 0.0, WHITE);
        let at = self.px(v3(rest.p.x, rest.p.y, 0.05));
        self.burst(t / 1000.0, &Burst { at, n: 18, speed: 260.0, dir: 0.0, spread: TAU, life: 0.45, size: 2.6, fall: 0.0, streaks: false, seed: 80 + i }, &[WHITE, SPELL.b, PINK]);
        self.ring(rest.p.x, rest.p.y, 70.0 * out_cubic(seg(t, 0.0, 280.0)), WHITE, 2.0, 1.0 - seg(t, 40.0, 280.0));
    }
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use crate::fx::Ghost;

    #[test]
    fn a_pose_is_the_cards_own_placement() {
        // So nothing jumps as an effect takes a card over, or lets it go.
        let zone = |r| zone_rect(r).unwrap();
        let mut all = vec![];
        for p in [0, 1] {
            for (d, f) in [(false, false), (true, false), (false, true), (true, true)] {
                all.push(layout::field_placement(p, zone(CardRef::monster(p, 1)), d, f, 0.0));
            }
            for f in [false, true] {
                all.push(layout::hand_placement(p, 0, 5, f, false));
            }
        }
        for pl in all {
            let (pose, quad) = (posed(pl).corners(1.0), layout::card_quad(&pl));
            // The back is drawn mirrored, so its corners are the other way.
            let same = |order: [usize; 4]| (0..4).all(|i| {
                let d = pose[i] - quad[order[i]].0;
                d.dot(d) < 1e-4
            });
            assert!(same(if pl.face_down { [1, 0, 3, 2] } else { [0, 1, 2, 3] }), "{pl:?}");
        }
    }

    pub(in crate::scene::clash) fn view(how: Arrive, player: usize, cards: usize) -> SummonView {
        let ghost = |at| Ghost { card: 2, at, defense: false, face_down: false, nth: 0, token: false, token_from: None, aloft: false, to: CardRef::new(at.player, Location::Grave, 0) };
        let pile = Some(CardRef::new(player, Location::Grave, 0));
        SummonView {
            summon: Summon {
                how,
                cards: (0..cards)
                    .map(|i| Arrival { card: 1, at: if how == Arrive::Set { CardRef::spell_trap(player, i) } else { CardRef::monster(player, i) }, defense: i == 1, face_down: how == Arrive::Set, from: Some((0, 0)), grave: (how == Arrive::Revive).then_some(i % 2) })
                    .collect(),
                used: [CardRef::monster(player, 3), CardRef::hand(player, 2), CardRef::new(player, Location::Deck, 0)].map(|at| Wreck { ghost: ghost(at), pile }).to_vec(),
                spell: Some(CardRef::spell_trap(player, 4)),
                hands: [5, 5],
                ace: None,
                sigil: None,
            },
            level: 8,
            used: vec![4, 6, 1],
        }
    }

    #[test]
    fn every_moment_of_every_summon_draws_and_ends_where_the_card_lies() {
        use Arrive::*;
        let cam = Camera::new(1280.0, 800.0);
        let t = Textures::fake();
        for (how, n) in [(Normal, 1), (Tribute, 1), (Special, 3), (Revive, 3), (Flip, 1), (Set, 1), (Fusion, 1), (Ritual, 1), (Token, 4)] {
            for player in [0, 1] {
                let v = view(how, player, n);
                let end = v.summon.dur().as_secs_f32() * 1000.0;
                let mut ms = 0.0;
                let mut last = Vec::new();
                while ms < end + 25.0 {
                    let mut d = Draw { cam: &cam, t: &t, dot: TexId::fake(99), k: 1.0, tokens: &[], items: Vec::new() };
                    d.summon(&v, ms, None);
                    for i in &d.items {
                        if let DrawItem::Poly { verts, tint, .. } = i {
                            assert!(verts.iter().all(|(p, _)| p.iter().all(|x| x.is_finite())) && tint.iter().all(|x| x.is_finite()), "{how:?} {ms}");
                        }
                    }
                    last = d.items;
                    ms += 25.0;
                }
                let cards: Vec<_> = last.iter().filter_map(|i| if let DrawItem::Quad { corners, .. } = i { Some(corners) } else { None }).collect();
                assert_eq!(cards.len(), n, "{how:?}: only what arrived is left");
                for (q, c) in cards.iter().zip(&v.summon.cards) {
                    let (x, y) = zone_rect(c.at).unwrap().center();
                    let mid = q.iter().fold(v3(0.0, 0.0, 0.0), |a, (v, _)| a + *v) * 0.25;
                    assert!((mid.x - x).abs() < 1e-3 && (mid.y - y).abs() < 1e-3 && mid.z < 0.03, "{how:?} {mid:?}");
                }
            }
        }
    }
}
