//! Effect damage and LP gained (the mockup's Fireballs and Stream,
//! `card-fx.js` in `docs/design/ui-themes/`): from the card to the plate
//! the LP are on, so over the HUD.

use super::travel::LIFE;
use super::*;
use crate::fx::{Life, LpChange};
use crate::scene::camera::FIELD_X;

const FIRE: [Rgb; 3] = [hex(0xff7a1f), hex(0xffcf3b), hex(0xff3b14)];
const EMBER: Rgb = hex(0xfff2c4);

/// The field darkens for the lights to be seen (under the HUD).
pub fn dim(life: &Life, ms: f32, cam: &Camera) -> DrawItem {
    let end = life.dur().as_secs_f32() * 1000.0;
    let own = life.own.as_ref().filter(|_| life.blocked.is_none());
    let a = own.map_or_else(|| 0.35 * env(ms, 0.0, 160.0, end - 380.0, end - 40.0), |o| super::sigil::own::dim(o, ms));
    DrawItem::Screen { rect: [0.0, 0.0, cam.width, cam.height], uv: [0.0; 4], tex: None, tint: [0.0, 0.02, 0.05, a] }
}

/// How lit up `p`'s plate is by it, 0 to 1.
pub fn glow(life: &Life, p: usize, ms: f32) -> f32 {
    if life.back().is_some_and(|c| c.player == p) {
        let at = life.returns();
        return env(ms, at - 20.0, at + 80.0, at + 460.0, at + 860.0);
    }
    // Nothing to it if a sigil stopped all of it.
    if life.blocked.as_ref().is_some_and(|b| b.left == 0) {
        return 0.0;
    }
    let end = life.dur().as_secs_f32() * 1000.0;
    env(ms, life.hit() - 20.0, life.hit() + 80.0, life.counted(), end)
}

/// `plates`: where each player's LP are, in the frame's pixels.
pub fn draw_life(life: &Life, ms: f32, cam: &Camera, t: &Textures, dot: TexId, plates: [[f32; 4]; 2]) -> Vec<DrawItem> {
    let mut d = Draw { cam, t, dot, k: cam.height / 800.0, tokens: &[], items: Vec::new() };
    let at = life.by.and_then(zone_rect).map_or(v3(FIELD_X, 0.0, 0.3), |z| v3(z.center().0, z.center().1, 0.3));
    let from = super::sigil::work::muzzle(life, plates, d.k).unwrap_or_else(|| d.px(at));
    if life.by.is_some() && life.sigil.is_none() {
        let c = if life.burn { FIRE[0] } else { LIFE.a };
        d.dot(from, 120.0, c, 0.7 * env(ms, 0.0, 120.0, life.hit(), life.hit() + 260.0));
    }
    for c in &life.who {
        if life.burn { d.fireballs(life, c, ms, from, plates[c.player]) } else { d.streams(life, c, ms, from, plates[c.player]) }
    }
    d.items
}

/// How high to throw something from `a` to `b`, `most` at most, and still
/// keep it on the screen.
fn arc(a: P2, b: P2, most: f32, k: f32) -> f32 {
    (most * k).min((a.1 + b.1) / 2.0 - 20.0 * k).max(30.0 * k)
}

impl Draw<'_> {
    /// A soft dot of colour, not light.
    pub(super) fn flame(&mut self, at: P2, r: f32, c: Rgb, a: f32) {
        let n = self.items.len();
        self.dot(at, r, c, a);
        if let Some(DrawItem::Poly { blend, .. }) = self.items.get_mut(n) {
            *blend = Blend::Normal;
        }
    }

    fn fireballs(&mut self, life: &Life, c: &LpChange, ms: f32, from: P2, [x0, y0, x1, y1]: [f32; 4]) {
        let (w, y, k) = (x1 - x0, (y0 + y1) / 2.0, self.k);
        let lands = life.lands(c);
        let n = lands.len() as f32;
        for (i, &at) in lands.iter().enumerate() {
            // Not one after the other along the plate.
            let place = (i * 2) % lands.len() + if lands.len().is_multiple_of(2) && i * 2 >= lands.len() { 1 } else { 0 };
            let to = (x0 + w * (0.15 + 0.7 * (place as f32 + 0.5) / n), y);
            let fly = seg(ms, at - Life::FLIGHT, at);
            if fly > 0.0 && fly < 1.0 {
                let high = arc(from, to, 190.0, k);
                // Its flames colour what they pass (light alone goes white on
                // the bright field), then its hot core.
                for j in (0..12u32).rev() {
                    let q = (in_cubic(fly) * 0.85 + fly * 0.15 - j as f32 * 0.025).max(0.0);
                    let tail = 1.0 - j as f32 / 13.0;
                    let flick = (rnd((ms / 30.0) as u32, i as u32, j) - 0.5) * 10.0 * k;
                    let p = (lerp(from.0, to.0, q) + flick, lerp(from.1, to.1, q) - (q * PI).sin() * high);
                    self.flame(p, 40.0 * tail, FIRE[if j % 2 == 0 { 2 } else { 0 }], 0.8 * tail);
                    if j < 4 {
                        self.dot(p, 24.0 * tail, if j < 2 { EMBER } else { FIRE[1] }, 0.8 * tail);
                    }
                }
            }
            // On a sigil's shield: that one has its own.
            if life.blocked.is_some() {
                return;
            }
            let u = ms - at;
            self.burst(u / 1000.0, &Burst { at: to, n: 34, speed: 360.0, dir: 0.0, spread: TAU, life: 0.6, size: 4.5, fall: -200.0, streaks: false, seed: 30 + i as u32 }, &FIRE);
            if u > 0.0 {
                self.star(to, 100.0 * out_cubic(seg(u, 0.0, 80.0)), FIRE[1], 1.0 - seg(u, 20.0, 200.0));
            }
        }
        let on = [x0 + 0.04 * w, y0 + (y1 - y0) * 0.7, x1 - 0.04 * w, y1];
        self.rising(ms, life, on, 0.5, 190.0, 6.0, &FIRE);
    }

    fn streams(&mut self, life: &Life, c: &LpChange, ms: f32, from: P2, [x0, y0, x1, y1]: [f32; 4]) {
        let (w, h, k) = (x1 - x0, y1 - y0, self.k);
        let n = (24 + (c.to - c.from) / 40).clamp(30, 90) as u32;
        for i in 0..n {
            let r = |n| rnd(26, i, n);
            let starts = life.lead() + r(0) * 420.0;
            let fly = seg(ms, starts, starts + 460.0);
            if fly <= 0.0 || fly >= 1.0 {
                continue;
            }
            let (a, b) = ((from.0 + (r(1) - 0.5) * 80.0 * k, from.1), (x0 + w * (0.08 + 0.84 * r(2)), y0 + h * (0.3 + 0.4 * r(4))));
            // A medal pours it straight in.
            let high = if life.sigil.is_some() { 14.0 * r(3) * k } else { arc(a, b, 90.0 + 110.0 * r(3), k) };
            // A short tail, so it reads as running light.
            for j in 0..4 {
                let e = in_out((fly - j as f32 * 0.03).max(0.0));
                let p = (lerp(a.0, b.0, e), lerp(a.1, b.1, e) - (e * PI).sin() * high);
                self.dot(p, 13.0 - 2.5 * j as f32, if i % 3 == 0 { WHITE } else { LIFE.a }, 0.9 - 0.2 * j as f32);
            }
        }
        let on = [x0, y0 + h * 0.6, x1, y1];
        self.rising(ms, life, on, 0.45, 110.0, 3.4, &[LIFE.a, LIFE.c]);
        self.dot(((x0 + x1) / 2.0, (y0 + y1) / 2.0), 210.0, LIFE.a, 0.3 * glow(life, c.player, ms));
    }

    /// Sparks rising off `r` from the hit on, each `lives` s at most: the
    /// last is out as `life` ends.
    #[allow(clippy::too_many_arguments)]
    fn rising(&mut self, ms: f32, life: &Life, r: [f32; 4], lives: f32, lift: f32, size: f32, colors: &[Rgb]) {
        let ms = ms - life.hit();
        let lasts = life.dur().as_secs_f32() * 1000.0 - life.hit() - lives * 1000.0;
        let n = (lasts * 0.18) as u32;
        for i in 0..n {
            let q = |n| rnd(200, i, n);
            let u = (ms - i as f32 / n as f32 * lasts) / 1000.0;
            let life = lives * (0.6 + 0.4 * q(0));
            if u <= 0.0 || u >= life {
                continue;
            }
            let left = 1.0 - u / life;
            let x = lerp(r[0], r[2], q(1)) + (q(2) - 0.5) * 50.0 * self.k * u;
            let y = lerp(r[1], r[3], q(3)) - (60.0 * u + lift * u * u / 2.0) * self.k;
            self.dot((x, y), size * 3.0 * (0.4 + 0.6 * left), colors[i as usize % colors.len()], 0.5 * left);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn they_go_from_the_card_to_the_plate_and_leave_nothing() {
        let cam = Camera::new(1280.0, 800.0);
        let t = Textures::fake();
        let plates = [hud::human_plate(800.0, true), hud::opponent_plate(1280.0, true)];
        for burn in [true, false] {
            let d = if burn { -1000 } else { 1000 };
            let life = Life { burn, who: (0..2).map(|player| LpChange { player, from: 4000, to: 4000 + d }).collect(), by: Some(CardRef::spell_trap(0, 2)), sigil: None, blocked: None, own: None };
            let at = |ms| draw_life(&life, ms, &cam, &t, TexId::fake(99), plates).len();
            assert!(at(life.hit() - 40.0) > 20 && at(life.hit() + 60.0) > 20);
            assert_eq!(at(life.dur().as_secs_f32() * 1000.0 + 1.0), 0);
            assert_eq!(glow(&life, life.who[0].player, 0.0), 0.0);
            assert_eq!(glow(&life, life.who[0].player, life.hit() + 100.0), 1.0);
        }
    }
}
