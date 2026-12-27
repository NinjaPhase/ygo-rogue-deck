//! What sigils stop (the lab's "Blocks"): a shield of hexagons over the LP
//! box that damage lands on, the medal that clamps what it negates, and the
//! shell round a card it keeps. The cards are drawn with the battle, the
//! stamp or [`Draw::guard`]; all this goes over the HUD. Timed in
//! `fx/block.rs`.

use super::*;
use crate::fx::{Blocked, Guard, LpChange, Own, Shell, Stamp};
use crate::scene::clash::summon::lying;

const LOST: Rgb = hex(0xff3355);
const DARK: Rgb = hex(0x14000a);

/// How far a card in a shell is shaken, `t` ms after the hit.
pub(in crate::scene::clash) fn rock(t: f32) -> f32 {
    let k = seg(t, 0.0, 300.0);
    7.0 / PX * (k * PI * 5.0).sin() * (1.0 - k)
}

impl Medals<'_, '_> {
    /// A large number that pops, `t` ms after it came.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn figure(&mut self, text: &str, (x, y): P2, size: f32, c: Rgb, a: f32, t: f32) {
        if a <= 0.003 {
            return;
        }
        // Written at one size, then swelled.
        let k = size / 60.0 * (1.0 + 0.5 * (1.0 - t / 130.0).clamp(0.0, 1.0));
        for (dx, dy, c, a) in [(-3.0, 0.0, DARK, 0.8), (3.0, 0.0, DARK, 0.8), (0.0, -3.0, DARK, 0.8), (0.0, 3.0, DARK, 0.8), (-2.0, 0.0, YOU.a, 1.0), (2.0, 0.0, OPP.a, 1.0), (0.0, 0.0, c, 1.0)].map(|(x, y, c, b)| (x, y, c, a * b)) {
            self.words(Face::Display, text, 60.0, (x + dx, y + dy), (k, k), 0.0, c, a);
        }
    }

    /// `b` landing on the shield at `h`. Its medals are those from `first`
    /// on. `back`: what a Retribution Ward among them sends back.
    pub(super) fn ward(&mut self, b: &Blocked, first: usize, back: Option<&LpChange>, t: f32, h: f32) {
        let Some(m) = b.medals.first() else { return };
        let (l, p, t) = (tone(m), b.player, t - h);
        let at = self.plate(p);
        let a = env(t, -360.0, -240.0, 340.0, 620.0);
        let r = if b.left > 0 { 62.0 } else { 74.0 };
        if a > 0.0 {
            let grown = r * 1.25 * out_back(seg(t, -360.0, -160.0));
            self.fill(&hexagon(at.0, at.1, grown, 2.0), l.a, 0.16 * a, Blend::Normal);
            self.rim(at, grown, 2.0, 9.0, l.a, 0.3 * a, Blend::Light);
            self.rim(at, grown, 2.0, 3.0, l.a, a, Blend::Normal);
            self.rim(at, r * 1.12 * out_back(seg(t, -300.0, -120.0)), 2.0, 1.2, l.b, 0.6 * a, Blend::Normal);
        }
        let on = self.on(at);
        self.d.hex_shield(on, t, l.a);
        // Toward the field, away from the corner they are in.
        let (side, up) = if p == HUMAN { (1.0, -1.0) } else { (-1.0, 1.0) };
        let dir = if p == HUMAN { -PI / 3.0 } else { PI * 2.0 / 3.0 };
        let hit = self.on((at.0 + 60.0 * side, at.1 + 50.0 * up));
        if b.left == 0 {
            self.d.burst(t / 1000.0, &Burst { at: hit, n: 44, speed: 460.0, dir, spread: 2.4, life: 0.55, size: 2.6, fall: 0.0, streaks: true, seed: 8 }, &[l.a, WHITE, l.b]);
        }
        let (dock, out) = (self.beside(p), out_cubic(seg(t, -460.0, -220.0)));
        let gone = 1.0 - seg(t, 400.0, 600.0);
        let spot = |i: usize| (lerp(at.0, dock.0 + 74.0 * i as f32 * side, out), lerp(at.1, dock.1, out));
        for (i, m) in b.medals.iter().enumerate() {
            let crack = f32::from(m.cursed);
            self.medal(first + i, spot(i), 40.0, Look { a: seg(t, -460.0, -400.0) * gone, white: env(t, -20.0, 10.0, 20.0, 240.0), crack, ..LOOK });
        }
        let sends = back.map(|c| (c, spot(b.medals.iter().position(|m| m.is(Own::Reflect)).unwrap_or_default())));
        if let Some((c, at)) = sends {
            self.sent_back(c, at, t + h, h);
        }
        if b.more > 0 {
            self.tag(&format!("+{}", b.more), spot(b.medals.len()), l, out * gone, 14.0);
        }
        // Clear of the screen's edge.
        let (x, y) = (at.0, if p == HUMAN { self.plates[p][1] - 40.0 } else { self.plates[p][3] + 40.0 });
        if b.left == 0 {
            self.figure("0", (x, y), 60.0, l.a, env(t, 60.0, 140.0, 560.0, 800.0), t - 60.0);
            return;
        }
        const CUT: f32 = Blocked::CUT;
        self.figure(&format!("-{}", b.full), (x, y), 46.0, LOST, env(t, 0.0, 40.0, CUT - 20.0, CUT + 20.0), t + 40.0);
        self.figure(&format!("-{}", b.left), (x, y), 46.0, LOST, env(t, CUT, CUT + 40.0, 790.0, 1090.0), t - CUT);
        // (The opponent's has the screen's edge beside it.)
        let far = if p == HUMAN { 60.0 } else { 10.0 };
        let falls = (x + 120.0 + far * out_cubic(seg(t, CUT, CUT + 480.0)), y + 180.0 * in_cubic(seg(t, CUT, CUT + 530.0)));
        let falls = sends.map_or(falls, |(_, at)| {
            let e = in_out(seg(t, CUT, CUT + 200.0));
            (lerp(x + 120.0, at.0, e), lerp(y, at.1, e))
        });
        self.figure(&(b.full - b.left).to_string(), falls, 40.0, l.b, 0.9 * env(t, CUT - 10.0, CUT + 20.0, CUT + 180.0, CUT + 480.0), 200.0);
        let cut = self.on((x + 90.0, y));
        self.d.burst((t - CUT) / 1000.0, &Burst { at: cut, n: 26, speed: 280.0, dir: 0.0, spread: TAU, life: 0.6, size: 3.0, fall: 700.0, streaks: true, seed: 5 }, &[l.a, WHITE]);
    }

    /// The shell round a card whose middle is at `at`, `t` ms after the hit.
    /// Its medal is the `i`th.
    pub(super) fn shell(&mut self, i: usize, at: Vec3, t: f32) {
        let m = &self.s.medals[i];
        let (l, crack) = (tone(m), f32::from(m.cursed));
        // As large as the card is, that far back.
        let wide = |at: Vec3| self.d.px(at + v3(0.5, 0.0, 0.0)).0 - self.d.px(at - v3(0.5, 0.0, 0.0)).0;
        let near = cast::spot(CardRef::monster(HUMAN, 2));
        let size = wide(at) / wide(v3(near.0, near.1, 0.0));
        let (x, y) = self.over((at.x, at.y), at.z * PX + 24.0);
        let up = out_back(seg(t, -340.0, -160.0));
        let r = 92.0 * up * size;
        let on = seg(t, -340.0, -280.0);
        let a = on * (1.0 - seg(t, Shell::FALLS - 20.0, Shell::FALLS + 40.0));
        if a > 0.0 {
            let h = hexagon(x, y, r, 1.0);
            self.fill(&h, l.a, 0.18 * a, Blend::Normal);
            for p in h {
                self.path(&[(x, y - 8.0 * size), p], 1.4, l.b, 0.4 * a, Blend::Normal);
            }
            self.rim((x, y), r, 1.0, 11.0, l.a, 0.3 * a, Blend::Light);
            self.rim((x, y), r, 1.0, 4.0, l.a, a, Blend::Normal);
            if t > 0.0 {
                for i in 0..5 {
                    let (s, c) = (i as f32 * 1.3 + 0.3).sin_cos();
                    let mut pts = vec![(x, y - 40.0 * size), (x + c * r * 0.5 + 9.0 * size, y - 40.0 * size + s * r * 0.4), (x + c * r * 0.85, y - 30.0 * size + s * r * 0.7)];
                    pts.truncate(if t > 60.0 { 3 } else { 2 });
                    self.path(&pts, 2.0, WHITE, 0.9 * a, Blend::Normal);
                }
            }
        }
        let mid = self.on((x, y - 30.0 * size));
        self.d.hex_shield(mid, t, l.a);
        self.medal(i, (x, y - 104.0 * size), 26.0 * up * size.max(0.85), Look { a: on * (1.0 - seg(t, 600.0, 800.0)), white: env(t, -20.0, 10.0, 20.0, 240.0), crack, ..LOOK });
        for (i, dx) in [-45.0, 0.0, 45.0].into_iter().enumerate() {
            let at = self.on((x + dx * size, y));
            self.d.burst((t - Shell::FALLS) / 1000.0, &Burst { at, n: 14, speed: 220.0, dir: 0.0, spread: TAU, life: 0.6, size: 3.4, fall: 620.0, streaks: true, seed: 14 + i as u32 }, &[l.a, l.b, WHITE]);
        }
    }

    pub(super) fn shells(&mut self, g: &Guard, ms: f32) {
        for (i, s) in g.on.iter().enumerate() {
            let (x, y) = cast::spot(s.at);
            self.shell(i, v3(x, y, 0.0), ms - Guard::HIT);
        }
    }

    /// What a battle's sigils stop.
    pub(super) fn clash(&mut self, c: &crate::fx::Clash, ms: f32) {
        let t = c.motion(ms);
        let first = c.blocked.as_ref().map_or(0, |b| b.medals.len());
        for (i, s) in c.saved.iter().enumerate() {
            let at = if s.at == c.attacker {
                attacker(c, t).p
            } else {
                let (x, y) = cast::spot(s.at);
                v3(x, y, 0.0)
            };
            self.shell(first + i, at, t - crate::fx::Clash::HIT);
        }
        if let Some((b, h)) = c.blocked.as_ref().zip(c.wards()) {
            // (Whatever cut it before, the doll took the rest.)
            if let Some(i) = b.medals.iter().position(|m| m.is(Own::Doll)).filter(|_| b.left == 0) {
                // Between you and the attacker, or by your LP.
                let k = self.d.k;
                let at = if c.target.is_none() { struck(self.d.cam, c).0 } else { self.on(self.beside(b.player)) };
                self.doll(b, i, (at.0 / k, at.1 / k), t, h);
                return;
            }
            self.ward(b, 0, None, t, h);
        }
    }

    /// The medal slams onto what it negates, and a hexagon clamps round it.
    pub(super) fn clamp(&mut self, s: &Stamp, ms: f32) {
        let Some(m) = &s.sigil else { return };
        if s.verdict() {
            return self.judges(s, ms);
        }
        let (l, crack, hit, from) = (tone(m), f32::from(m.cursed), s.hit(), self.plate(m.owner));
        let off = if s.wreck.is_some() { s.breaks() } else { 1060.0 };
        let a = 1.0 - seg(ms, off - 20.0, off + 60.0);
        let p = cast::stamped(s, ms.min(off));
        let [top, _, foot, _] = p.corners(1.0).map(|v| self.d.px(v));
        let tall = ((top.0 - foot.0).powi(2) + (top.1 - foot.1).powi(2)).sqrt() / self.d.k;
        let c = self.d.px(p.p);
        let (x, y) = (c.0 / self.d.k, c.1 / self.d.k);
        let r = tall * 0.56;
        if ms < hit {
            let e = in_cubic(seg(ms, 260.0, hit));
            let to = (lerp(from.0, x, e), lerp(from.1, y, e) - (e * PI).sin() * 60.0);
            self.wake(from, (x, y), e, 40.0, l);
            self.medal(0, to, lerp(30.0, r * 0.9, e), Look { a: seg(ms, 200.0, 270.0), turn: (e * TAU).cos(), crack, ..LOOK });
            return;
        }
        if a > 0.0 {
            let shut = r * (1.0 + 0.06 * (ms / 40.0).sin() * (1.0 - seg(ms, hit, hit + 240.0)));
            self.rim((x, y), shut, 1.0, 20.0, l.a, 0.3 * a, Blend::Light);
            self.rim((x, y), shut, 1.0, 7.0, l.a, a, Blend::Normal);
            self.rim((x, y), r * 0.885, 1.0, 1.6, WHITE, 0.7 * a, Blend::Normal);
            self.medal(0, (x, y - r), r * 0.25, Look { a, crack, ..LOOK });
            self.slam_sized("NEGATED", (x, y + 6.0), a * seg(ms, hit + 60.0, hit + 100.0), in_cubic(seg(ms, hit + 40.0, hit + 140.0)), tall * 0.125);
        }
        self.pulse(ms - hit, (x, y), r, l);
    }
}

impl Draw<'_> {
    /// The cards an effect would destroy: struck, and only shaken.
    pub(in crate::scene::clash) fn guard(&mut self, g: &Guard, ms: f32) {
        let t = ms - Guard::HIT;
        self.screen(NIGHT, 0.3 * env(ms, 0.0, 200.0, Guard::HIT + 400.0, Guard::END - 100.0));
        for s in &g.on {
            let mut p = lying(s.at, s.defense, s.face_down);
            p.p.x += if t > 0.0 { rock(t) } else { 0.0 };
            p.p.z += 8.0 / PX * env(t, -10.0, 20.0, 40.0, 300.0);
            let l = tone(&s.medal);
            self.card(self.face(s.at, s.card, None), p, 0.7 * env(t, -5.0, 0.0, 10.0, 160.0), 0.6 * env(t, -300.0, -160.0, 300.0, 600.0), l.a);
            let at = self.px(p.p);
            if t > 0.0 {
                self.star(at, 120.0 * out_cubic(seg(t, 0.0, 90.0)), BAD.b, 1.0 - seg(t, 40.0, 220.0));
            }
        }
    }
}
