//! Cards on their way between the field, the hands and the piles (the
//! mockup's Sink, Flick and sink, Erased, Spring, Shuffle, Ankh and Arc,
//! `card-fx.js`, `card-fx-ideas.js` and `card-fx-picks.js` in
//! `docs/design/ui-themes/`). The Graveyard is violet; banishing is white
//! and black.

use super::cast::{GRAVE, TRAP};
use super::ruin::Stroke;
use super::summon::{FACE, YOURS, between, in_hand, lying, posed};
use super::*;
use crate::fx::{Ghost, Summon, Traveller, Way};
use crate::scene::anim::Flight;
use crate::scene::{layout, over_pile};

/// The dark in the Graveyard.
const DEPTH: Rgb = hex(0x160a33);
const BANISH: Lights = Lights { a: hex(0x9fd8ff), b: WHITE, c: WHITE };
pub(super) const LIFE: Lights = Lights { a: hex(0x8dff3b), b: hex(0xd6ffb0), c: hex(0xf8ffee) };

/// Over `pile`, `z` mockup pixels up, lying as its cards do.
fn over(pile: CardRef, z: f32, turn: f32, s: f32) -> Pose {
    let p = home(pile, false);
    Pose { p: v3(p.p.x, p.p.y, z / PX), rz: p.rz + turn, s, ..p }
}

/// Where a card was before it left.
fn was(g: &Ghost, left: &[(Ghost, Placement)]) -> Pose {
    match g.at.loc {
        Location::Hand if g.aloft => super::cast::aloft(g.at),
        Location::Hand => left.iter().rev().find(|l| l.0 == *g).map_or_else(|| in_hand(g.at.player, g.at.idx, g.at.idx + 1), |l| posed(l.1)),
        // The top of the Deck, face-down.
        Location::Deck | Location::Extra => lying(g.at, false, true),
        _ => lying(g.at, g.defense, g.face_down),
    }
}

impl Draw<'_> {
    pub(super) fn travel(&mut self, t: &Travel, ms: f32, left: &[(Ghost, Placement)]) {
        let end = t.dur().as_secs_f32() * 1000.0;
        if t.cards.iter().any(|c| c.way == Way::Erase) {
            self.screen([0.0, 0.02, 0.05], 0.45 * env(ms, 0.0, 200.0, end - 350.0, end - 40.0));
        }
        if t.cards.iter().any(|c| matches!(c.way, Way::Spring | Way::Raise)) {
            self.screen([0.0, 0.02, 0.05], 0.35 * env(ms, 0.0, 140.0, end - 280.0, end - 20.0));
        }
        for (pile, from, to) in t.openings() {
            let (x, y) = zone_rect(pile).map_or((0.0, 0.0), |z| z.center());
            let r = 70.0 * out_cubic(seg(ms, from, from + 210.0)) * (1.0 - in_cubic(seg(ms, to, to + 180.0)));
            let l = if pile.loc == Location::Banished { BANISH } else { GRAVE };
            let rising = pile == t.cards[0].ghost.at;
            self.hole(v3(x, y, 0.012), r, l, 1.0, if rising { -ms } else { ms });
            self.smoke(x, y, l, ms, from + 120.0, to - from);
        }
        // The next to go lies on top of the rest.
        for (i, c) in t.cards.iter().enumerate().rev() {
            let u = ms - t.starts(i);
            match c.way {
                Way::Sink | Way::Flick => self.sinks(c, u, left),
                Way::Erase => self.erased(c, u, left),
                Way::Return => self.returned(c, u, left),
                Way::Spring => self.sprung(c, u),
                Way::Raise => self.raised_up(c, u),
            }
        }
    }

    /// Smoke rising out of an opening for `long` ms.
    fn smoke(&mut self, x: f32, y: f32, l: Lights, ms: f32, from: f32, long: f32) {
        for i in 0..20 {
            let st = from + rnd(24, i, 0) * (long - 100.0).max(100.0);
            let k = seg(ms, st, st + 380.0);
            if k > 0.0 && k < 1.0 {
                let p = v3(x + ((rnd(24, i, 1) - 0.5) * 90.0 + (k * 6.0 + i as f32).sin() * 8.0) / PX, y + (rnd(24, i, 2) - 0.5) * 90.0 / PX, k * 100.0 / PX);
                self.dot(self.px(p), 17.0, l.a, 0.5 * (k * PI).sin());
            }
        }
    }

    /// `card`, `dark` of it lost in `c`.
    fn dimmed(&mut self, face: (TexId, TexId), p: Pose, c: Rgb, dark: f32) {
        self.card(face, p, 0.0, 0.0, c);
        let q = p.corners(1.0);
        self.poly(&[q[0], q[1], q[3], q[2]].map(|v| self.px(v)), c, dark, Blend::Normal);
    }

    fn sinks(&mut self, c: &Traveller, u: f32, left: &[(Ghost, Placement)]) {
        let g = &c.ghost;
        // In the hand, or the Deck, till it goes.
        if u >= Travel::GONE || (u < 0.0 && !crate::fx::shown_waiting(g)) {
            return;
        }
        let face = self.face(g.at, g.card, g.token_from);
        let over_it = over(g.to, 48.0, 0.5, 1.0);
        let flick = c.way == Way::Flick;
        let p = if u < Travel::OVER {
            let e = in_out(seg(u, 0.0, Travel::OVER - 10.0));
            let mut p = between(was(g, left), over_it, e, if flick { 140.0 } else { 70.0 });
            if flick {
                // Once round, tipping over as it goes.
                p.rz += (1.0 - e) * e * 5.0 - TAU * e;
                p.ry += (e * PI).sin() * 0.9;
            }
            p
        } else {
            let e = in_cubic(seg(u, Travel::OVER, Travel::GONE));
            over(g.to, lerp(48.0, 5.0, e), 0.5 + if flick { -2.4 } else { 2.2 } * e, 1.0 - 0.9 * e)
        };
        self.dimmed(face, p, DEPTH, 0.75 * seg(u, 100.0, Travel::GONE - 30.0));
    }

    /// Banished: a flash, then its negative, wiped away from one side; its
    /// outline is left, and fades.
    fn erased(&mut self, c: &Traveller, u: f32, left: &[(Ghost, Placement)]) {
        let g = &c.ghost;
        if u < 0.0 && !crate::fx::shown_waiting(g) {
            return;
        }
        let lift = out_cubic(seg(u, 0.0, 200.0));
        let mut p = was(g, left);
        p.p.z += 22.0 / PX * lift;
        let faces = self.face(g.at, g.card, g.token_from);
        if u < Travel::TURNS {
            return self.card(faces, p, 0.4 * seg(u, 60.0, Travel::TURNS), seg(u, 0.0, Travel::TURNS), WHITE);
        }
        // Its face from then on, whichever way it lay.
        if g.at.loc == Location::Hand {
            p = Pose { rx: FACE, ry: 0.0, ..p };
        } else {
            p = Pose { p: p.p, ..lying(g.at, g.defense, false) };
        }
        let k = in_out(seg(u, Travel::WIPE.0, Travel::WIPE.1));
        if k < 1.0 {
            let uv = [(k, 0.0), (1.0, 0.0), (1.0, 1.0), (k, 1.0)];
            let world = uv.map(|(a, b)| p.at(a, b));
            self.items.push(DrawItem::Poly {
                verts: world.iter().zip(uv).map(|(&v, (a, b))| (self.cam.clip(v), [a, b])).collect(),
                tex: Some(faces.0),
                tint: [1.0; 4],
                blend: Blend::Normal,
            });
            let on = world.map(|v| self.px(v));
            self.poly(&on, [0.90, 0.97, 1.0], 1.0, Blend::Negative);
            // Most of its colour goes too.
            self.poly(&on, [0.62, 0.70, 0.76], 0.35, Blend::Normal);
        }
        let a = env(u, 100.0, 140.0, 780.0, 970.0);
        let o = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)].map(|(x, y)| self.px(p.at(x, y)));
        for i in 0..4 {
            self.line(o[i], o[(i + 1) % 4], 7.0, BANISH.a, 0.4 * a);
            self.line(o[i], o[(i + 1) % 4], 1.8, WHITE, a);
        }
        if k > 0.0 && k < 1.0 {
            let (from, to) = (self.px(p.at(k, -0.06)), self.px(p.at(k, 1.06)));
            self.line(from, to, 16.0, BANISH.a, 0.5);
            self.line(from, to, 3.0, WHITE, 1.0);
        }
        // Dust off the wiping edge.
        for i in 0..28u32 {
            let q = i as f32 / 27.0;
            let s = (u - Travel::WIPE.0 - q * (Travel::WIPE.1 - Travel::WIPE.0)) / 1000.0;
            if (0.0..0.4).contains(&s) {
                let at = self.px(p.at(in_out(q), rnd(6, i, 0)));
                let turn = PI + (rnd(6, i, 1) - 0.5) * 1.6;
                let run = 120.0 * s * (0.5 + rnd(6, i, 2)) * self.k;
                self.dot((at.0 + turn.cos() * run, at.1 + turn.sin() * run), 3.6, if i % 2 == 0 { WHITE } else { BANISH.a }, 1.0 - s / 0.4);
            }
        }
    }

    /// Back to the Deck: it turns face-down on the way and slides in.
    fn returned(&mut self, c: &Traveller, u: f32, left: &[(Ghost, Placement)]) {
        let g = &c.ghost;
        if u >= Travel::IN || (u < 0.0 && !crate::fx::shown_waiting(g)) {
            return;
        }
        let mut to = lying(g.to, false, true);
        to.p.z += 16.0 / PX;
        let from = was(g, left);
        let mut p = between(from, to, in_out(seg(u, 0.0, Travel::IN)), 90.0);
        // Over by the time it's near.
        let turn = (to.ry - from.ry + PI).rem_euclid(TAU) - PI;
        p.ry = from.ry + turn * in_out(seg(u, 100.0, 360.0));
        // (Its back as its owner's cards have it.)
        let face = (self.face(g.at, g.card, g.token_from).0, self.face(g.to, g.card, None).1);
        self.card(face, p, 0.0, 0.0, WHITE);
    }

    /// Each `who`'s Deck, shuffled where it lies: cards out to both sides
    /// and back in.
    pub(super) fn shuffle(&mut self, who: [bool; 2], t: f32) {
        for p in (0..2).filter(|&p| who[p]) {
            let deck = CardRef::new(p, Location::Deck, 0);
            let rest = lying(deck, false, true);
            let faces = self.face(deck, 0, None);
            let l = if p == HUMAN { YOURS } else { super::summon::THEIRS };
            for i in (0..6).filter(|_| t < 640.0) {
                let n = i as f32;
                let out = (seg(t, n * 40.0, 240.0 + n * 40.0) * FRAC_PI_2).sin();
                let k = out * (1.0 - in_out(seg(t, 260.0 + n * 34.0, 470.0 + n * 34.0)));
                let o = if i % 2 == 0 { -1.0 } else { 1.0 };
                let mut q = rest;
                q.p = q.p + v3(o * 54.0 * k, 0.0, 12.0 + n * 5.0 + 30.0 * k) * (1.0 / PX);
                q.ry += o * 0.5 * k;
                q.rz += o * 0.12 * k;
                self.card(faces, q, 0.0, 0.0, WHITE);
            }
            self.ring(rest.p.x, rest.p.y, 70.0 * out_cubic(seg(t, 600.0, 790.0)), l.a, 3.0, f32::from(t > 600.0) * (1.0 - seg(t, 620.0, 790.0)));
        }
    }

    /// A ring `z` mockup pixels over the field.
    fn hoop(&mut self, (x, y): P2, z: f32, r: f32, c: Rgb, w: f32, a: f32) {
        if a <= 0.003 {
            return;
        }
        let pts: Vec<P2> = (0..=40).map(|i| i as f32 / 20.0 * PI).map(|q| self.px(v3(x + q.cos() * r / PX, y + q.sin() * r / PX, z / PX))).collect();
        self.stroke(&Stroke { pts: &pts, w: &|_| w, c, a, soft: false, blend: Blend::Light });
    }

    /// Back to the hand from the field: a spring under it, till it flies.
    fn sprung(&mut self, c: &Traveller, u: f32) {
        let g = &c.ghost;
        let rest = was(g, &[]);
        let (x, y) = (rest.p.x, rest.p.y);
        if u < Travel::THROWN {
            let k = seg(u, 110.0, Travel::THROWN);
            self.seal(x, y, 70.0 * out_cubic(seg(u, 40.0, 240.0)), TRAP, env(u, 40.0, 140.0, 300.0, 540.0), u * 2.0);
            self.card(self.face(g.at, g.card, g.token_from), Pose { s: 1.0 - 0.07 * k, ..rest }, 0.0, seg(u, 180.0, Travel::THROWN), TRAP.a);
        } else {
            self.seal(x, y, 70.0, TRAP, env(u, 40.0, 140.0, 300.0, 540.0), u * 2.0);
        }
        for i in 0..4 {
            let i = i as f32;
            self.hoop((x, y), 4.0 + i * 26.0 * out_cubic(seg(u, Travel::THROWN, Travel::THROWN + 180.0)), 46.0 - i * 5.0, TRAP.a, 3.0, env(u, Travel::THROWN - 10.0, Travel::THROWN + 20.0, 340.0, 600.0));
        }
    }

    /// Up out of a pile, bright by the time it's over it. (Then it flies
    /// to the hand.)
    fn raised_up(&mut self, c: &Traveller, u: f32) {
        let g = &c.ghost;
        let face = self.face(g.at, g.card, None);
        if u < 130.0 {
            // On its pile till that opens.
            return self.card(face, over(g.at, 1.0, 0.0, 1.0 - 0.7 * in_cubic(seg(u, 20.0, 130.0))), 0.0, 0.0, WHITE);
        }
        if u >= Travel::RAISED {
            return;
        }
        let up = posed(over_pile(g.at));
        let k = out_cubic(seg(u, 130.0, 440.0));
        let mut p = up;
        p.p.z = lerp(0.05, up.p.z, k);
        p.s = lerp(0.3, 1.0, k);
        let l = if g.at.loc == Location::Banished { BANISH } else { GRAVE };
        self.card(face, p, 0.0, 1.0, if u < 440.0 { l.a } else { CYAN });
        let q = p.corners(1.0);
        let q = [q[0], q[1], q[3], q[2]].map(|v| self.px(v));
        self.poly(&q, DEPTH, 0.8 * (1.0 - seg(u, 240.0, 480.0)), Blend::Normal);
        self.poly(&q, WHITE, 0.5 * env(u, 420.0, 470.0, 480.0, 640.0), Blend::Light);
    }

    /// Revived: the Graveyard opens under an ankh, and each monster is
    /// drawn up out of it and flies to its zone.
    pub(super) fn revived(&mut self, s: &Summon, ms: f32) {
        let motions: Vec<f32> = (0..s.cards.len()).map(|i| s.motion(i, ms)).collect();
        for p in 0..2 {
            // Open from the first of them to the last.
            let mut mine = (0..s.cards.len()).filter(|&i| s.cards[i].grave == Some(p)).map(|i| motions[i]);
            let Some(first) = mine.next() else { continue };
            let last = mine.next_back().unwrap_or(first);
            let grave = CardRef::new(p, Location::Grave, 0);
            let at = home(grave, false).p;
            let r = 74.0 * out_back(seg(first, 0.0, 280.0)) * (1.0 - in_cubic(seg(last, 860.0, 1080.0)));
            self.hole(v3(at.x, at.y, 0.012), r, GRAVE, 1.0, -ms);
            self.smoke(at.x, at.y, GRAVE, first, 120.0, 800.0);
            self.beam(at.x, at.y, 0.7 * env(first, 160.0, 420.0, 740.0, 1000.0) * (1.0 - seg(last, 860.0, 1080.0)));
        }
        for (i, c) in s.cards.iter().enumerate() {
            let t = motions[i];
            let Some(grave) = c.grave.map(|p| CardRef::new(p, Location::Grave, 0)).filter(|_| t >= 0.0) else { continue };
            self.zone_glow(c.at, LIFE, env(t, 640.0, 860.0, 1160.0, 1240.0), 0.0);
            if t > 300.0 {
                let up = |k: f32| Pose { rx: FACE, rz: 0.0, ..over(grave, lerp(6.0, 130.0, k), 0.0, lerp(0.3, 1.3, k)) };
                let rest = lying(c.at, c.defense, c.face_down);
                let p = if t < 820.0 { up(out_cubic(seg(t, 300.0, 740.0))) } else { between(up(1.0), rest, in_out(seg(t, 820.0, 1160.0)), 60.0) };
                self.card(self.near(c.at, c.card), p, 0.6 * env(t, 680.0, 740.0, 750.0, 920.0), 1.0 - seg(t, 1200.0, 1500.0), if t < 720.0 { GRAVE.a } else { LIFE.a });
                let q = p.corners(1.0);
                self.poly(&[q[0], q[1], q[3], q[2]].map(|v| self.px(v)), DEPTH, 0.85 * (1.0 - seg(t, 380.0, 740.0)), Blend::Normal);
            }
            self.land(c.at, t - 1160.0, LIFE, 1.4);
        }
        // Over the first of each Graveyard's.
        for p in 0..2 {
            if let Some(i) = s.cards.iter().position(|c| c.grave == Some(p)) {
                self.ankh(p, motions[i]);
            }
        }
    }

    /// Violet light standing up out of the Graveyard.
    fn beam(&mut self, x: f32, y: f32, a: f32) {
        for (w, k) in [(54.0, 0.22), (34.0, 0.28), (14.0, 0.4)] {
            for i in 0..8 {
                let (z0, z1) = (i as f32 * 40.0 / PX, (i + 1) as f32 * 40.0 / PX);
                let side = |s: f32, z: f32| v3(x + s * w / PX, y, z);
                let q = [side(-1.0, z0), side(1.0, z0), side(-1.0, z1), side(1.0, z1)];
                self.light_quad(q, GRAVE.a, a * k * (1.0 - i as f32 / 8.0));
            }
        }
    }

    fn ankh(&mut self, p: usize, t: f32) {
        let a = env(t, 80.0, 260.0, 780.0, 980.0);
        if a <= 0.003 {
            return;
        }
        let at = home(CardRef::new(p, Location::Grave, 0), false).p;
        // Over the card at its highest, but on the screen.
        let (x, y) = self.px(v3(at.x, at.y, 130.0 / PX));
        let k = self.k * 1.25;
        let y = (y - 120.0 * self.k - 14.0 * self.k * seg(t, 80.0, 880.0)).max(130.0 * self.k);
        let on = |dx: f32, dy: f32| (x + dx * k, y + dy * k);
        // Its loop comes to a point where the arms cross.
        let hoop: Vec<P2> = (0..=32).map(|i| i as f32 / 32.0 * TAU).map(|q| on(14.0 * q.sin() * (0.35 + 0.65 * (q / 2.0).sin()), -24.0 + 20.0 * q.cos())).collect();
        let stem = [on(0.0, -4.0), on(0.0, 42.0)];
        let arms = [on(-22.0, 2.0), on(22.0, 2.0)];
        self.dot((x, y), 80.0, LIFE.a, 0.4 * a);
        for (w, c, al) in [(16.0, LIFE.a, 0.45), (4.5, LIFE.c, 1.0)] {
            for pts in [&hoop[..], &stem, &arms] {
                self.stroke(&Stroke { pts, w: &|_| w, c, a: a * al, soft: w > 10.0, blend: Blend::Light });
            }
        }
    }
}

/// Draw items for the light of cards flying to a hand: where each left
/// from, its trail, and a flash as it turns over.
pub fn draw_flights(flights: &[Flight], cam: &Camera, t: &Textures, dot: TexId) -> Vec<DrawItem> {
    let mut d = Draw { cam, t, dot, k: cam.height / 800.0, tokens: &[], items: Vec::new() };
    for f in flights {
        if let Some(from) = f.from {
            d.dot(d.px(from), 80.0, CYAN, 0.45 * env(f.ms, 0.0, 60.0, 140.0, 300.0));
        }
        // Not on the card itself.
        for (i, &p) in f.trail.iter().enumerate() {
            let (i, away) = (i as f32 + 1.0, p - f.at.pos);
            let clear = (away.dot(away).sqrt() / 0.5).min(1.0);
            d.dot(d.px(p), 40.0 * (1.0 - i / 10.0), if i as u32 % 2 == 1 { CYAN } else { WHITE }, 0.4 * (1.0 - i / 9.0) * clear);
        }
        // (Halfway over, only its own corners tell how it lies.)
        let q = layout::card_quad(&f.at).map(|c| c.0);
        let grown = |g: f32| q.map(|v| f.at.pos + (v - f.at.pos) * g);
        for (g, a) in [(1.14, 0.12), (1.07, 0.16)] {
            d.light_quad(grown(g), CYAN, a * (1.0 - seg(f.k, 0.6, 1.0)));
        }
        d.light_quad(q, WHITE, 0.3 * env(f.k, 0.48, 0.58, 0.6, 0.88));
    }
    d.items
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fx::SHUFFLE;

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

    fn quads(items: &[DrawItem]) -> usize {
        items.iter().filter(|i| matches!(i, DrawItem::Quad { .. })).count()
    }

    #[test]
    fn every_way_draws_from_start_to_nothing_left() {
        let field = [CardRef::monster(0, 1), CardRef::monster(1, 3), CardRef::spell_trap(1, 0), CardRef::hand(0, 2), CardRef::hand(1, 0)];
        for p in 0..2 {
            let piles = [Location::Grave, Location::Banished, Location::Deck].map(|l| CardRef::new(p, l, 0));
            for to in piles {
                for at in field.into_iter().chain(piles).filter(|&a| a != to) {
                    let t = Travel::of(&[Ghost::new(2, at, to), Ghost { face_down: true, defense: true, ..Ghost::new(3, at, to) }]);
                    let end = t.dur().as_secs_f32() * 1000.0;
                    for i in 0..=40 {
                        drawn(|d| d.travel(&t, end * i as f32 / 40.0, &[]));
                    }
                    assert_eq!(quads(&drawn(|d| d.travel(&t, end, &[]))), 0, "{at:?} to {to:?}");
                }
            }
        }
    }

    #[test]
    fn cards_to_the_hand_are_let_go_as_they_fly() {
        for at in [CardRef::monster(1, 2), CardRef::spell_trap(0, 2), CardRef::new(0, Location::Grave, 0), CardRef::new(1, Location::Banished, 0)] {
            let t = Travel::to_hand(&[Ghost::new(2, at, at)]);
            assert_eq!(quads(&drawn(|d| d.travel(&t, 10.0, &[]))), 1);
            for i in 0..40 {
                drawn(|d| d.travel(&t, i as f32 * 20.0, &[]));
            }
            assert_eq!(quads(&drawn(|d| d.travel(&t, Travel::RAISED, &[]))), 0, "{at:?}");
        }
    }

    #[test]
    fn a_shuffled_deck_ends_as_it_was() {
        let end = SHUFFLE.as_secs_f32() * 1000.0;
        for i in 0..40 {
            drawn(|d| d.shuffle([true, true], end * i as f32 / 40.0));
        }
        assert_eq!(quads(&drawn(|d| d.shuffle([true, true], 100.0))), 12);
        assert_eq!(quads(&drawn(|d| d.shuffle([true, true], end))), 0);
    }
}
