//! What a card effect destroys (the mockup's Shatter, Swallow, One bolt,
//! White-out, Cross cut, Twister and Pop, `card-fx.js` and
//! `card-fx-ideas.js` in `docs/design/ui-themes/`), and a monster's equip
//! badge and Equip Cards going with it. All of it ends in the Graveyard's
//! violet lights running to the pile.

use super::alter::{badge_at, badge_r, side};
use super::cast::{BAD, GRAVE, TRAP, tone};
use super::summon::{GATE, NIGHT, PINK, SPELL, lying};
use super::*;
use crate::fx::{How, Ruined};
use crate::scene::camera::FIELD_X;

const STORM: Rgb = hex(0xcfe8ff);
const SKY: Rgb = hex(0x9fd0ff);
const HOLE: Rgb = hex(0x2a0650);

/// The card in four slices, top to bottom.
fn slices() -> &'static [Vec<P2>] {
    static SLICES: OnceLock<Vec<Vec<P2>>> = OnceLock::new();
    SLICES.get_or_init(|| {
        let mut out = vec![vec![(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]];
        for k in [0.2, 0.5, 0.8] {
            out = out.iter().flat_map(|p| cut(p, (0.5, k), 1.25)).collect();
        }
        let down = |p: &[P2]| p.iter().map(|q| q.1).sum::<f32>() / p.len() as f32;
        out.sort_by(|a, b| down(a).total_cmp(&down(b)));
        out
    })
}

/// A path across the screen, one unbroken stroke.
pub(super) struct Stroke<'a> {
    pub(super) pts: &'a [P2],
    /// Its width (mockup pixels) at 0..1 along it.
    pub(super) w: &'a dyn Fn(f32) -> f32,
    pub(super) c: Rgb,
    pub(super) a: f32,
    /// Fading to its sides, instead of a hard edge.
    pub(super) soft: bool,
    pub(super) blend: Blend,
}

/// A lightning bolt's path from `a` to `b`, straying up to `amp` pixels:
/// big bends, then smaller ones along them.
fn jagged(a: P2, b: P2, seed: u32, amp: f32) -> Vec<P2> {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let len = (dx * dx + dy * dy).sqrt().max(1.0);
    let mut off = vec![0.0f32; 33];
    let (mut step, mut amp) = (16, amp);
    while step > 0 {
        for i in (step..33).step_by(step * 2) {
            off[i] = (off[i - step] + off[i + step]) / 2.0 + (rnd(seed, i as u32, step as u32) - 0.5) * 2.0 * amp;
        }
        step /= 2;
        amp *= 0.55;
    }
    let on = |(i, o): (usize, &f32)| (a.0 + dx * i as f32 / 32.0 - dy / len * o, a.1 + dy * i as f32 / 32.0 + dx / len * o);
    off.iter().enumerate().map(on).collect()
}

impl Draw<'_> {
    pub(super) fn stroke(&mut self, s: &Stroke) {
        let n = s.pts.len();
        if n < 2 || s.a <= 0.003 {
            return;
        }
        let dir = |i: usize| {
            let (a, b) = (s.pts[i], s.pts[i + 1]);
            let (dx, dy) = (b.0 - a.0, b.1 - a.1);
            let l = (dx * dx + dy * dy).sqrt().max(1e-3);
            (dx / l, dy / l)
        };
        // Its two sides at each point, square to the bend there.
        let sides: Vec<[P2; 2]> = (0..n)
            .map(|i| {
                let (a, b) = (dir(i.saturating_sub(1)), dir(i.min(n - 2)));
                let (tx, ty) = (a.0 + b.0, a.1 + b.1);
                let l = (tx * tx + ty * ty).sqrt().max(0.8);
                let h = (s.w)(i as f32 / (n - 1) as f32) * self.k / 2.0;
                let (nx, ny) = (-ty / l * h, tx / l * h);
                let (x, y) = s.pts[i];
                [(x + nx, y + ny), (x - nx, y - ny)]
            })
            .collect();
        // Across the soft dot's middle, side to side.
        for q in sides.windows(2) {
            let at = [q[0][0], q[1][0], q[1][1], q[0][1]];
            // (A solid one is all mid-texture: see `Font::sync`.)
            let across = if s.soft { [0.0, 0.0, 1.0, 1.0] } else { [0.5; 4] };
            self.items.push(DrawItem::Poly {
                verts: at.iter().zip(across).map(|(p, u)| (self.cam.clip_screen(p.0, p.1), [u, 0.5])).collect(),
                tex: s.soft.then_some(self.dot),
                tint: [s.c[0], s.c[1], s.c[2], s.a],
                blend: s.blend,
            });
        }
    }

    /// A bolt from `a` to `b`, `w` wide, narrowing to its end.
    #[allow(clippy::too_many_arguments)]
    fn thunderbolt(&mut self, (a, b): (P2, P2), seed: u32, c: Rgb, w: f32, al: f32, amp: f32) {
        let pts = jagged(a, b, seed, amp * self.k);
        for (wide, c, a, soft) in [(7.0, SKY, 0.55, true), (2.4, c, 0.9, true), (0.7, WHITE, 1.0, false)] {
            self.stroke(&Stroke { pts: &pts, w: &|k| w * wide * (1.0 - 0.45 * k), c, a: a * al, soft, blend: Blend::Light });
        }
    }

    pub(super) fn ruin(&mut self, r: &Ruin, ms: f32) {
        let (last, end) = (r.last(), r.dur().as_secs_f32() * 1000.0);
        let depth = |h: How| match h {
            How::Swallow => 0.65,
            How::Bolt => 0.6,
            How::Light => 0.5,
            How::Twist => 0.35,
            How::Cut => 0.3,
            How::Shatter => 0.22,
            How::Pop | How::Follow(_) => 0.0,
        };
        let deep = r.cards.iter().map(|c| depth(c.how)).fold(0.0, f32::max);
        self.screen(NIGHT, deep * env(ms, 0.0, 180.0, last + 180.0, end.max(last + 200.0)));
        if let Some((_, kind, Some(by))) = r.by
            && !matches!(by.loc, Location::Hand | Location::Deck | Location::Monster)
            && r.cards.iter().all(|c| c.wreck.ghost.at != by)
        {
            self.around(lying(by, false, false), tone(kind), env(ms, 0.0, 100.0, last, last + 300.0));
        }
        if r.any(How::Swallow) {
            let size = 200.0 * out_cubic(seg(ms, 0.0, 640.0)) * (1.0 - in_cubic(seg(ms, Ruin::COLLAPSE - 130.0, Ruin::COLLAPSE)));
            self.hole(v3(FIELD_X, 0.0, 0.012), size, GATE, env(ms, 0.0, 240.0, Ruin::COLLAPSE - 10.0, Ruin::COLLAPSE + 20.0), ms * 2.2);
        }
        for (i, c) in r.cards.iter().enumerate() {
            let at = r.breaks(i);
            // Ms into its own breaking.
            let t = ms - at + Ruin::lead(c.how);
            match c.how {
                How::Shatter => self.shattered(c, t),
                How::Swallow => self.swallowed(r, i, ms),
                How::Bolt | How::Light => self.struck_down(c, ms - at),
                How::Cut => self.crossed(c, t),
                How::Twist => self.twisted(c, t),
                How::Pop => self.popped(c, t),
                How::Follow(_) => self.followed(c, ms - at),
            }
            if c.how != How::Swallow {
                self.badge_breaks(c, ms - at);
            }
        }
        if r.eye() {
            let owner = r.sigil.as_ref().map_or(HUMAN, |m| m.owner);
            self.storm(1 - owner, ms, 40.0, 0.5 * env(ms, 0.0, 420.0, end - 120.0, end));
        }
        if r.any(How::Swallow) {
            self.collapse(ms);
        }
        if r.any(How::Bolt) {
            self.forks(r, ms);
        }
        if r.any(How::Light) {
            self.sunburst(r, ms);
        }
    }

    /// A card as it lies there, turned face-up by `up` (0..1), `z` mockup
    /// pixels up.
    fn lifted(c: &Ruined, z: f32, up: f32) -> Pose {
        let g = &c.wreck.ghost;
        let set = g.face_down && up < 1.0;
        let mut p = lying(g.at, g.defense, set);
        if set {
            p.ry = PI * (1.0 - up);
        }
        p.p.z += z / PX;
        p
    }

    /// Which way its pieces fly: back to its own side.
    fn away(c: &Ruined) -> f32 {
        if c.wreck.ghost.at.player == HUMAN { 1.0 } else { -1.0 }
    }

    fn shattered(&mut self, c: &Ruined, t: f32) {
        const HIT: f32 = 300.0;
        let w = &c.wreck;
        // Face-down, it turns over: you see what it was.
        let set = w.ghost.face_down;
        let high = if set { 44.0 } else { 18.0 };
        if t >= HIT {
            let p = Self::lifted(c, high, 1.0);
            self.pieces(w, p, (t - HIT).min(SHATTER), Self::away(c), BAD);
            self.to_pile(w, p, t - HIT, GRAVE);
            let at = self.px(p.p);
            self.star(at, 120.0 * out_cubic(seg(t, HIT - 10.0, HIT + 70.0)), BAD.a, 1.0 - seg(t, HIT + 10.0, HIT + 200.0));
            return;
        }
        let u = t.max(0.0);
        let mut p = Self::lifted(c, high * out_cubic(seg(u, 0.0, 200.0)), in_out(seg(u, 20.0, 210.0)));
        p.p.x += (u / 8.0).sin() * 4.0 / PX * env(u, 0.0, 200.0, 280.0, HIT);
        self.card(self.face(w.ghost.at, w.ghost.card, w.ghost.token_from), p, 0.9 * in_cubic(seg(u, 60.0, HIT)), 0.8 * seg(u, 0.0, 280.0), BAD.a);
        // Cracks run out from its middle.
        let (x, y) = self.px(p.p);
        for i in 0..7u32 {
            let q = i as f32 * 0.95 + rnd(6, i, 0);
            let l = 46.0 * self.k * out_cubic(seg(u, 60.0 + i as f32 * 12.0, 280.0));
            if l <= 0.0 {
                continue;
            }
            let on = |q: f32, l: f32| (x + q.cos() * l, y + q.sin() * l);
            let mid = on(q + 0.12, l * 0.5);
            self.solid((x, y), mid, 1.8, WHITE, 0.95);
            self.solid(mid, on(q - 0.1, l), 1.4, WHITE, 0.95);
        }
    }

    /// Dragged round and into the hole.
    fn swallowed(&mut self, r: &Ruin, i: usize, ms: f32) {
        let c = &r.cards[i];
        let g = &c.wreck.ghost;
        // It goes to its pile once the hole has fallen in.
        let mid = Pose { p: v3(FIELD_X, 0.0, 6.0 / PX), rx: 0.0, ry: 0.0, rz: 0.0, s: 1.0 };
        self.to_pile(&c.wreck, mid, ms - Ruin::COLLAPSE, GRAVE);
        let wait = i as f32 * (240.0 / r.cards.len() as f32).min(60.0);
        let e = in_cubic(seg(ms, Ruin::PULLS + wait, Ruin::COLLAPSE - 240.0 + wait));
        if e >= 1.0 {
            return;
        }
        let mut p = lying(g.at, g.defense, g.face_down);
        let (dx, dy) = (p.p.x - FIELD_X, p.p.y);
        let (far, turn) = ((dx * dx + dy * dy).sqrt() * (1.0 - e), dy.atan2(dx) - e * 5.5);
        p.p = v3(FIELD_X + turn.cos() * far, turn.sin() * far, p.p.z + (26.0 * ((e * 1.4).min(1.0) * PI).sin() + 3.0 * seg(ms, 100.0, 200.0)) / PX);
        p.rz -= e * 9.0;
        p.s = 1.0 - 0.93 * e;
        self.card(self.face(g.at, g.card, g.token_from), p, 0.0, 0.5 * env(ms, 0.0, 200.0, 500.0, 900.0), GATE.a);
        let [q0, q1, q2, q3] = p.corners(1.0).map(|v| self.px(v));
        self.poly(&[q0, q1, q3, q2], HOLE, 0.8 * e, Blend::Normal);
    }

    /// Light drawn in from all over, and the hole falling in on itself.
    fn collapse(&mut self, ms: f32) {
        const AT: f32 = Ruin::COLLAPSE;
        let pull = env(ms, 90.0, 340.0, AT - 180.0, AT);
        for i in 0..50u32 {
            let k = (ms / 700.0 + rnd(17, i, 0)).fract();
            let (q, r) = (rnd(17, i, 1) * 7.0 + k * 3.0, 330.0 * (1.0 - k).powf(1.4) / PX);
            let at = self.px(v3(FIELD_X + q.cos() * r, q.sin() * r, 4.0 / PX));
            self.dot(at, 8.0, if i % 3 == 0 { GATE.c } else { GATE.a }, k * pull);
        }
        if ms < AT - 10.0 {
            return;
        }
        let at = self.px(v3(FIELD_X, 0.0, 6.0 / PX));
        self.star(at, 420.0 * out_cubic(seg(ms, AT, AT + 100.0)), GATE.a, 1.0 - seg(ms, AT + 50.0, AT + 340.0));
        for d in [0.0, 90.0] {
            if ms > AT + d {
                self.ring(FIELD_X, 0.0, 480.0 * out_cubic(seg(ms, AT + d, AT + 580.0)), GATE.b, 5.0, 1.0 - seg(ms, AT + 60.0, AT + 580.0));
            }
        }
        self.screen(WHITE, 0.4 * (1.0 - seg(ms, AT, AT + 200.0)));
    }

    /// Struck by the bolt or the light, `t` ms ago: it burns, or breaks.
    fn struck_down(&mut self, c: &Ruined, t: f32) {
        let w = &c.wreck;
        if t < 0.0 {
            let p = lying(w.ghost.at, w.ghost.defense, w.ghost.face_down);
            self.card(self.face(w.ghost.at, w.ghost.card, w.ghost.token_from), p, 0.9 * seg(t, -90.0, 0.0), 0.0, WHITE);
            return;
        }
        let p = lying(w.ghost.at, w.ghost.defense, false);
        if c.how == How::Bolt {
            self.burnt(w, p, t);
        } else if t <= SHATTER {
            self.pieces(w, p, t, Self::away(c), TRAP);
        }
        self.to_pile(w, p, t, GRAVE);
    }

    /// It burns away from its near edge.
    fn burnt(&mut self, w: &Wreck, p: Pose, t: f32) {
        const NX: u32 = 8;
        const NY: u32 = 12;
        let l = lights(None);
        let (face, _) = self.face(w.ghost.at, w.ghost.card, w.ghost.token_from);
        for i in 0..NX * NY {
            let (cu, cv) = (((i % NX) as f32 + 0.5) / NX as f32, ((i / NX) as f32 + 0.5) / NY as f32);
            let from = (1.0 - cv) * 330.0 + rnd(23, i, 0) * 90.0;
            let k = seg(t, from, from + 120.0);
            if k >= 1.0 {
                continue;
            }
            let (hu, hv) = (0.5 / NX as f32, 0.5 / NY as f32);
            let pts = [(cu - hu, cv - hv), (cu + hu, cv - hv), (cu + hu, cv + hv), (cu - hu, cv + hv)];
            let on = self.piece(face, &pts, Pose { p: p.at(cu, cv) + v3(0.0, 0.0, 26.0 / PX * k), s: p.s * (1.0 - 0.5 * k), ..p }, 1.0);
            if k > 0.0 {
                self.poly(&on, if k < 0.5 { l.b } else { l.a }, 0.55 + 0.45 * k, Blend::Light);
            } else {
                self.poly(&on, hex(0x1a0500), 0.5 * seg(t, 0.0, from), Blend::Normal);
            }
        }
        // Embers going up from it.
        for i in 0..24u32 {
            let k = seg(t, rnd(31, i, 0) * 360.0, rnd(31, i, 0) * 360.0 + 420.0);
            if k > 0.0 && k < 1.0 {
                let at = p.at(rnd(31, i, 1), 1.0 - k * 0.6) + v3(0.0, 0.0, (10.0 + 110.0 * k) / PX);
                self.dot(self.px(at), 7.0 * (1.0 - k), if i % 2 == 0 { l.a } else { l.b }, 1.0 - k);
            }
        }
    }

    /// The bolt, and its forks to every monster.
    fn forks(&mut self, r: &Ruin, ms: f32) {
        const AT: f32 = Ruin::STRIKES;
        let spots: Vec<P2> = r.cards.iter().filter(|c| c.how == How::Bolt).filter_map(|c| zone_rect(c.wreck.ghost.at)).map(|z| z.center()).collect();
        let Some(&(_, y)) = spots.first() else { return };
        let c = self.px(v3(FIELD_X, y, 4.0 / PX));
        let a = env(ms, AT - 30.0, AT - 10.0, AT + 160.0, AT + 400.0);
        if a > 0.0 {
            let n = (ms / 50.0) as u32;
            let top = -80.0 * self.k;
            self.thunderbolt(((c.0 + 40.0 * self.k, top), c), n, hex(0xe8f4ff), 12.0, a, 60.0);
            self.thunderbolt(((c.0 - 90.0 * self.k, top), c), n + 40, SKY, 3.5, a, 90.0);
            let k = seg(ms, AT, AT + 60.0);
            for (i, &(x, y)) in spots.iter().enumerate() {
                let e = self.px(v3(x, y, 4.0 / PX));
                self.thunderbolt((c, (lerp(c.0, e.0, k), lerp(c.1, e.1, k))), n + i as u32 * 7, STORM, 4.0, a, 24.0);
                self.dot(e, 62.0 * k, SKY, 0.8 * a);
            }
            self.dot(c, 170.0 * a, SKY, 0.8 * a);
        }
        let k = seg(ms, AT, AT + 520.0);
        if k > 0.0 && k < 1.0 {
            self.ring(FIELD_X, y, 420.0 * out_cubic(k), STORM, 7.0, 1.0 - k);
        }
        self.screen(WHITE, 0.55 * f32::from(ms >= AT) * (1.0 - seg(ms, AT, AT + 220.0)));
    }

    /// The Trap opening like a sun, its light growing over the field.
    fn sunburst(&mut self, r: &Ruin, ms: f32) {
        const AT: f32 = Ruin::SHINES;
        let foe = r.cards.first().map_or(0, |c| c.wreck.ghost.at.player);
        let from = r.by.and_then(|b| b.2).and_then(zone_rect).map_or((FIELD_X, if foe == HUMAN { -1.2 } else { 1.2 }), |z| z.center());
        let (x, y) = self.px(v3(from.0, from.1, 40.0 / PX));
        let on = |q: f32, r: f32| (x + q.cos() * r, y + q.sin() * r);
        let a = env(ms, AT - 10.0, AT + 20.0, AT + 180.0, AT + 480.0);
        let size = 620.0 * self.k * out_cubic(seg(ms, AT, AT + 430.0));
        if a > 0.0 && size > 1.0 {
            // Faint within, brighter to its rim: the soft dot's falloff,
            // from its edge to its middle.
            for (k0, k1, dim0, dim1, c, al) in [(0.1, 0.96, 1.0, 0.5, PINK, 0.4), (0.8, 0.97, 1.0, 0.5, WHITE, 0.8), (0.97, 1.02, 0.5, 1.0, WHITE, 0.8)] {
                for i in 0..48 {
                    let q = [i as f32 / 24.0 * PI, (i + 1) as f32 / 24.0 * PI];
                    let at = [on(q[0], size * k0), on(q[1], size * k0), on(q[1], size * k1), on(q[0], size * k1)];
                    let u = [dim0, dim0, dim1, dim1];
                    self.items.push(DrawItem::Poly {
                        verts: (0..4).map(|n| (self.cam.clip_screen(at[n].0, at[n].1), [u[n], 0.5])).collect(),
                        tex: Some(self.dot),
                        tint: [c[0], c[1], c[2], al * a],
                        blend: Blend::Light,
                    });
                }
            }
        }
        let c = env(ms, 0.0, AT, AT + 60.0, AT + 420.0);
        for i in 0..18u32 {
            let q = i as f32 / 18.0 * TAU + ms / 3000.0;
            let l = (190.0 + 200.0 * rnd(6, i, 0)) * c * self.k;
            self.poly(&[on(q - 0.05, 30.0 * self.k), on(q, l), on(q + 0.05, 30.0 * self.k)], if i % 2 == 1 { hex(0xffe2a8) } else { WHITE }, 0.7 * c, Blend::Light);
        }
        self.dot((x, y), 170.0 * c, WHITE, c);
        self.screen(WHITE, 0.6 * f32::from(ms >= AT) * (1.0 - seg(ms, AT, AT + 220.0)));
    }

    /// It falls apart in slices.
    fn sliced(&mut self, w: &Wreck, p: Pose, t: f32, dir: f32) {
        let l = lights(Some("wind"));
        if !(0.0..=SHATTER).contains(&t) {
            return;
        }
        let a = 1.0 - seg(t, 300.0, 640.0);
        let e = out_cubic(seg(t, 0.0, 620.0));
        let (face, _) = self.face(w.ghost.at, w.ghost.card, w.ghost.token_from);
        let all = slices();
        for (i, pts) in all.iter().enumerate().filter(|_| a > 0.003) {
            let n = pts.len() as f32;
            let (cu, cv) = (pts.iter().map(|q| q.0).sum::<f32>() / n, pts.iter().map(|q| q.1).sum::<f32>() / n);
            let k = i as f32 - (all.len() as f32 - 1.0) / 2.0;
            let off = v3(k * 26.0 + if i % 2 == 1 { 34.0 } else { -34.0 }, dir * 22.0, 26.0) * (e / PX);
            let on = self.piece(face, pts, Pose { p: p.at(cu, cv) + off, rz: p.rz + k * 0.16 * e, ..p }, a);
            self.poly(&on, l.c, 0.8 * (1.0 - seg(t, 0.0, 160.0)), Blend::Light);
            for j in 0..on.len() {
                self.line(on[j], on[(j + 1) % on.len()], 1.2, l.c, 0.6 * (1.0 - seg(t, 100.0, 500.0)));
            }
        }
        let at = self.px(p.p);
        self.burst(t / 1000.0, &Burst { at, n: 26, speed: 330.0, dir: 0.0, spread: TAU, life: 0.65, size: 2.0, fall: 0.0, streaks: true, seed: 12 }, &[l.a, l.c]);
    }

    /// Cross cut: up it comes, face-up, and two slashes part it.
    fn crossed(&mut self, c: &Ruined, t: f32) {
        const HIT: f32 = 430.0;
        let (w, wind) = (&c.wreck, lights(Some("wind")));
        let high = if w.ghost.face_down { 48.0 } else { 30.0 };
        let p = Self::lifted(c, high * out_cubic(seg(t, 20.0, 220.0)), in_out(seg(t, 40.0, 240.0)));
        if t < HIT {
            self.card(self.face(w.ghost.at, w.ghost.card, w.ghost.token_from), p, 0.8 * seg(t, 340.0, HIT), 0.0, WHITE);
        } else {
            self.sliced(w, p, t - HIT, Self::away(c));
        }
        let (x, y) = self.px(p.p);
        for (d, s) in [(270.0, 1.0), (360.0, -1.0)] {
            let a = env(t, d, d + 40.0, d + 100.0, d + 260.0);
            if a <= 0.0 {
                continue;
            }
            let k = out_cubic(seg(t, d, d + 90.0));
            let from = (x - 105.0 * s * self.k, y - 62.0 * self.k);
            let to = (lerp(from.0, x + 105.0 * s * self.k, k), lerp(from.1, y + 62.0 * self.k, k));
            // A blade in its glow, thin at both ends.
            let (dx, dy) = (to.0 - from.0, to.1 - from.1);
            let len = (dx * dx + dy * dy).sqrt().max(1.0);
            let mid = ((from.0 + to.0) / 2.0, (from.1 + to.1) / 2.0);
            for (h, c, al, blend) in [(15.0, wind.a, 0.16, Blend::Light), (10.0, wind.a, 0.25, Blend::Light), (6.0, wind.a, 0.5, Blend::Normal), (3.4, WHITE, 1.0, Blend::Normal)] {
                let h = h * a * self.k;
                self.poly(&[from, (mid.0 - dy / len * h, mid.1 + dx / len * h), to, (mid.0 + dy / len * h, mid.1 - dx / len * h)], c, al * a, blend);
            }
        }
        self.to_pile(w, p, t - HIT, GRAVE);
    }

    /// Twister: a whirlwind takes it up, spinning, and tears it apart.
    fn twisted(&mut self, c: &Ruined, t: f32) {
        const HIT: f32 = 640.0;
        let (w, wind) = (&c.wreck, lights(Some("wind")));
        let a = env(t, 0.0, 200.0, 720.0, 1020.0);
        let e = in_cubic(seg(t, 180.0, HIT));
        let mut p = Self::lifted(c, 130.0 * e, in_out(seg(t, 380.0, 580.0)));
        let (ox, oy) = (p.p.x, p.p.y);
        p.rz += e * 9.0;
        let winds = |d: &mut Self, far: bool| {
            for i in (0..9).filter(|i| (i % 2 == 0) == far) {
                let f = i as f32;
                let (r, q0) = (20.0 + f * 8.0 + 5.0 * (t / 60.0 + f).sin(), t / 90.0 + f * 0.8);
                let pts: Vec<P2> = (0..22)
                    .map(|j| q0 + j as f32 * 0.2)
                    .map(|q| d.px(v3(ox + (q.cos() * r + (t / 130.0 + f * 0.5).sin() * 7.0) / PX, oy + q.sin() * r / PX, f * 24.0 / PX)))
                    .collect();
                // Thinning along its tail.
                let w = 4.5 - f * 0.25;
                d.stroke(&Stroke { pts: &pts, w: &|k| w * 5.0 * k, c: wind.a, a: 0.5 * a, soft: true, blend: Blend::Light });
                d.stroke(&Stroke { pts: &pts, w: &|k| w * k, c: if i % 3 == 0 { wind.b } else { wind.a }, a: 0.85 * a, soft: false, blend: Blend::Normal });
            }
        };
        winds(self, true);
        if t < HIT {
            self.card(self.face(w.ghost.at, w.ghost.card, w.ghost.token_from), p, 0.0, 0.6 * a, wind.a);
        } else {
            self.sliced(w, p, t - HIT, Self::away(c));
        }
        winds(self, false);
        let at = self.px(v3(ox, oy, 100.0 / PX));
        self.burst((t - HIT) / 1000.0, &Burst { at, n: 34, speed: 420.0, dir: 0.0, spread: TAU, life: 0.6, size: 2.6, fall: 0.0, streaks: true, seed: 15 }, &[wind.a, wind.c]);
        self.to_pile(w, p, t - HIT, GRAVE);
    }

    /// A Token swells and pops.
    fn popped(&mut self, c: &Ruined, t: f32) {
        const HIT: f32 = 200.0;
        let g = &c.wreck.ghost;
        let mut p = Self::lifted(c, 10.0, 1.0);
        p.s = 1.0 + 0.22 * out_cubic(seg(t, 0.0, 180.0));
        if t < HIT {
            self.card(self.face(g.at, g.card, g.token_from), p, seg(t, 40.0, HIT), 0.0, WHITE);
            return;
        }
        let at = self.px(p.p);
        for i in 0..4u32 {
            let from = self.px(p.at(0.2 + 0.2 * i as f32, 0.3 + 0.4 * rnd(3, i, 0)));
            self.burst((t - HIT) / 1000.0, &Burst { at: from, n: 12, speed: 330.0, dir: 0.0, spread: TAU, life: 0.45, size: 4.0, fall: -40.0, streaks: false, seed: 3 + i }, &[WHITE, PINK, SPELL.b]);
        }
        self.ring(p.p.x, p.p.y, 95.0 * out_cubic(seg(t, HIT, 500.0)), WHITE, 3.0, 1.0 - seg(t, 240.0, 500.0));
        self.dot(at, 90.0 * (1.0 - seg(t, HIT, 420.0)), WHITE, 1.0 - seg(t, HIT, 420.0));
    }

    /// An Equip Card, its monster gone: it dulls, and comes apart in light.
    fn followed(&mut self, c: &Ruined, t: f32) {
        let (w, p) = (&c.wreck, Self::lifted(c, 0.0, 1.0));
        if t >= 0.0 {
            self.rise(w, p, t, GRAVE);
            return;
        }
        self.card(self.face(w.ghost.at, w.ghost.card, w.ghost.token_from), p, 0.0, 0.0, WHITE);
        let [q0, q1, q2, q3] = p.corners(1.0).map(|v| self.px(v));
        self.poly(&[q0, q1, q3, q2], hex(0x3c3c46), 0.4 * seg(t, -300.0, -100.0), Blend::Normal);
        self.light_quad(p.corners(1.0), WHITE, 0.8 * seg(t, -110.0, 0.0));
    }

    /// The badge of a monster that broke `t` ms ago: it splits in two.
    fn badge_breaks(&mut self, c: &Ruined, t: f32) {
        let f = seg(t, 0.0, 460.0);
        if c.worn.is_empty() || t < 0.0 || f >= 1.0 {
            return;
        }
        let at = self.px(badge_at(c.wreck.ghost.at, false));
        let r = badge_r(c.worn.len());
        let colour = |mine: bool| c.worn.iter().map(|w| side(w.0)).find(|l| (*l == side(CardRef::monster(HUMAN, 0))) == mine);
        for o in [-1.0f32, 1.0] {
            let l = colour(o < 0.0).or_else(|| colour(o > 0.0)).unwrap_or(BAD);
            let p = (at.0 + o * 34.0 * f * self.k, at.1 + (90.0 * f * f - 26.0 * f) * self.k);
            // The left half, or the right, turned as it falls.
            let q0 = if o < 0.0 { FRAC_PI_2 } else { -FRAC_PI_2 } + o * 1.4 * f;
            let half: Vec<P2> = (0..=16).map(|i| q0 + i as f32 / 16.0 * PI).map(|q| (p.0 + q.cos() * (r + 3.0) * self.k, p.1 + q.sin() * (r + 3.0) * self.k)).collect();
            self.poly(&half, hex(0x01080c), 0.95 * (1.0 - f), Blend::Normal);
            self.arc(p, r, q0, q0 + PI, r * 0.24, l.a, 1.0 - f);
        }
        self.burst(t / 1000.0, &Burst { at, n: 26, speed: 330.0, dir: 0.0, spread: TAU, life: 0.5, size: 2.6, fall: 400.0, streaks: false, seed: 12 }, &[SPELL.a, BAD.a, WHITE]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fx::{CastKind, Ghost};

    fn ruined(how: How, at: CardRef, face_down: bool) -> Ruined {
        let ghost = Ghost { card: 2, at, defense: false, face_down, nth: 0, token: how == How::Pop, token_from: None, aloft: false, to: CardRef::new(at.player, Location::Grave, 0) };
        let pile = (how != How::Pop).then(|| CardRef::new(at.player, Location::Grave, 0));
        Ruined { wreck: Wreck { ghost, pile }, how, worn: vec![(CardRef::spell_trap(1 - at.player, 0), 3), (CardRef::spell_trap(at.player, 0), 4)] }
    }

    #[test]
    fn slices_make_up_the_card() {
        let area = |p: &[P2]| (0..p.len()).map(|i| (p[i], p[(i + 1) % p.len()])).map(|(a, b)| a.0 * b.1 - b.0 * a.1).sum::<f32>().abs() / 2.0;
        assert_eq!(slices().len(), 4);
        assert!((slices().iter().map(|p| area(p)).sum::<f32>() - 1.0).abs() < 1e-3);
    }

    #[test]
    fn every_moment_draws_from_the_card_at_rest_to_nothing_left() {
        let (cam, t) = (Camera::new(1280.0, 800.0), Textures::fake());
        for how in [How::Shatter, How::Swallow, How::Bolt, How::Light, How::Cut, How::Twist, How::Pop, How::Follow(CardRef::monster(0, 4))] {
            for p in [0, 1] {
                for down in [false, true] {
                    let zone = |z| if matches!(how, How::Cut | How::Twist | How::Follow(_)) { CardRef::spell_trap(p, z) } else { CardRef::monster(p, z) };
                    let r = Ruin { by: Some((9, CastKind::Trap, Some(CardRef::spell_trap(1 - p, 4)))), sigil: None, cards: vec![ruined(how, zone(1), down), ruined(how, zone(3), false)] };
                    let end = r.dur().as_secs_f32() * 1000.0;
                    let drawn = |ms: f32| {
                        let mut d = Draw { cam: &cam, t: &t, dot: TexId::fake(99), k: 1.0, tokens: &[], items: Vec::new() };
                        d.ruin(&r, ms);
                        d.items
                    };
                    let cards = |items: &[DrawItem]| items.iter().filter(|i| matches!(i, DrawItem::Quad { .. })).count();
                    assert_eq!(cards(&drawn(0.0)), 2, "{how:?}");
                    let mut ms = 0.0;
                    while ms <= end + 25.0 {
                        for i in drawn(ms) {
                            if let DrawItem::Poly { verts, tint, .. } = i {
                                assert!(verts.iter().all(|(p, _)| p.iter().all(|x| x.is_finite())) && tint.iter().all(|x| x.is_finite()), "{how:?} {ms}");
                            }
                        }
                        ms += 25.0;
                    }
                    assert_eq!(cards(&drawn(end)), 0, "{how:?}: nothing left");
                }
            }
        }
    }
}
