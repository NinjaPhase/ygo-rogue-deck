//! Medals at work (the lab's "What it does"): a sigil's medal fires or pours,
//! flies through what it destroys, turns into what it Summons, breaks into
//! Tokens, finds a card in the Deck, or stamps a monster. The cards are the
//! usual effects' own; this is what goes over the HUD, and the two only
//! sigils have ([`Draw::imprint`], [`Draw::fetch`]). Timed in `crate::fx`
//! (`Life::lead`, `Ruin::path`, `fx/work.rs`).

use super::*;
use crate::fx::{Arrive, Fetch, Imprint, Life, LifeOwn, Ruin, Stamped, Summon};
use crate::scene::clash::alter::Number;
use crate::scene::clash::summon::{FACE, PINK, between, posed};
use crate::scene::layout;

const FIRE: Lights = Lights { a: hex(0xff7a1f), b: hex(0xffcf3b), c: WHITE };

/// The medals over the HUD in `playing`.
pub fn medals_in(playing: &Playing) -> Vec<Medal> {
    match playing {
        Playing::Ruin(r) => r.sigil.iter().cloned().collect(),
        Playing::Summon(s) => s.summon.sigil.iter().cloned().collect(),
        Playing::Fetch(f) => vec![f.medal.clone()],
        Playing::Eye(e) => vec![e.medal.clone()],
        Playing::Count(c) => vec![c.medal.clone()],
        Playing::Imprint(i) => i.first.iter().flat_map(|p| p.medals().iter().cloned()).chain(i.on.iter().flat_map(|s| s.medals.iter().cloned())).collect(),
        Playing::Clash(c) => c.blocked.iter().flat_map(|b| b.medals.iter().cloned()).chain(c.saved.iter().map(|s| s.medal.clone())).collect(),
        Playing::Guard(g) => g.on.iter().map(|s| s.medal.clone()).collect(),
        Playing::Stamp(s) => s.sigil.iter().cloned().collect(),
        _ => Vec::new(),
    }
}

/// Where and how the medals are drawn (as for [`draw_medals`]).
pub struct Over<'a, 'b> {
    pub cam: &'a Camera,
    pub tex: &'a Textures,
    pub dot: TexId,
    pub icons: &'b [Option<Icon>],
    pub plates: [[f32; 4]; 2],
    pub font: &'b mut Font,
}

impl Over<'_, '_> {
    fn draw(self, medals: Vec<Medal>, f: impl FnOnce(&mut Medals)) -> Vec<DrawItem> {
        let k = self.cam.height / 800.0;
        let d = Draw { cam: self.cam, t: self.tex, dot: self.dot, k, tokens: &[], items: Vec::new() };
        let mid = d.px(v3(FIELD_X, 0.0, 0.0)).0 / k;
        let s = SigilCue { show: SigilShow::Stone, medals };
        let mut m = Medals { d, s: &s, icons: self.icons, plates: self.plates.map(|p| p.map(|v| v / k)), mid, font: self.font };
        f(&mut m);
        m.d.items
    }

    /// The medals of `playing` ([`medals_in`]), `ms` in.
    pub fn work(self, playing: &Playing, ms: f32) -> Vec<DrawItem> {
        let medals = medals_in(playing);
        if medals.is_empty() {
            return Vec::new();
        }
        self.draw(medals, |m| match playing {
            Playing::Ruin(r) if r.eye() => {
                let end = r.dur().as_secs_f32() * 1000.0;
                let at = m.at_the_eye(m.s.medals[0].owner, out_back(seg(ms, 120.0, 340.0)) * (1.0 - seg(ms, end - 140.0, end)), 0.0, 0.0);
                m.name((at.0, at.1 - 66.0), env(ms, 300.0, 400.0, end - 200.0, end));
            }
            Playing::Ruin(r) => m.strike(r, ms),
            Playing::Summon(s) if s.summon.how == Arrive::Token => m.split(&s.summon, ms),
            Playing::Summon(s) if s.summon.how.own() => m.summons(&s.summon, ms),
            Playing::Summon(s) => m.becomes(&s.summon, ms),
            Playing::Eye(e) => m.sees(e, ms),
            Playing::Count(c) => m.counts(c, ms),
            Playing::Fetch(f) if f.page() => m.paged(f, ms),
            Playing::Fetch(f) => m.scan(f, ms),
            Playing::Imprint(i) => m.stamps(i, ms),
            Playing::Clash(c) => m.clash(c, ms),
            Playing::Guard(g) => m.shells(g, ms),
            Playing::Stamp(s) => m.clamp(s, ms),
            _ => {}
        })
    }

    /// The medal that fires, or pours, or has a way of its own.
    pub fn life(self, life: &Life, ms: f32) -> Vec<DrawItem> {
        self.draw(life.medals(), |m| match &life.own {
            Some(LifeOwn::Rebirth { sacred }) => m.reborn(life, *sacred, ms),
            Some(own) if life.blocked.is_none() => m.own_life(life, own, ms),
            _ => m.fires(life, ms),
        })
    }

    /// The shield it lands on.
    pub fn ward(self, life: &Life, ms: f32) -> Vec<DrawItem> {
        let Some((at, b)) = life.wards() else { return Vec::new() };
        self.draw(b.medals.clone(), |m| m.ward(b, 0, life.back(), ms, at))
    }
}

/// Where the medal is for `life`, in the frame's pixels: beside its owner's
/// LP to fire, or over the LP of the one who gains.
fn dock(life: &Life, owner: usize, plates: [[f32; 4]; 2], k: f32) -> P2 {
    let p = match life.who[..] {
        [c] if !life.burn => c.player,
        _ => owner,
    };
    let (x, y) = beside(plates[p].map(|v| v / k), p);
    if life.burn || p != HUMAN { (x, y) } else { (x - 50.0, y - 40.0) }
}

/// Where what `life` throws comes from, if a medal throws it.
pub(in crate::scene::clash) fn muzzle(life: &Life, plates: [[f32; 4]; 2], k: f32) -> Option<P2> {
    let (x, y) = dock(life, life.sigil.as_ref()?.owner, plates, k);
    Some(if life.burn { ((x + 20.0) * k, (y - 20.0) * k) } else { ((x - 10.0) * k, (y + 30.0) * k) })
}

/// Where a card out of the Deck at `at` stands to be read, the `at.idx`th
/// of its row, and flies to the hand from.
pub fn stood_up(at: CardRef) -> Placement {
    let (x, y) = layout::deck_zone(at.player).center();
    let side = if at.player == HUMAN { -1.0 } else { 1.0 };
    Placement { pos: v3(x + side * (90.0 + 112.0 * at.idx as f32) / PX, y + 40.0 / PX * side, 110.0 / PX), rot: v3(FACE, 0.0, 0.0), roll: 0.0, face_down: false }
}

impl Medals<'_, '_> {
    /// A spot over the mat, in mockup pixels down the screen.
    pub(super) fn over(&self, (x, y): P2, z: f32) -> P2 {
        let p = self.d.px(v3(x, y, z / PX));
        (p.0 / self.d.k, p.1 / self.d.k)
    }

    /// Light behind a medal on its way from `a` to `b`, `e` of it done.
    pub(super) fn wake(&mut self, a: P2, b: P2, e: f32, r: f32, l: Lights) {
        if e > 0.0 && e < 1.0 {
            for i in 1..9 {
                let (q, i) = ((e - i as f32 * 0.05).max(0.0), i as f32);
                self.dot((lerp(a.0, b.0, q), lerp(a.1, b.1, q)), r * (1.0 - i / 11.0), l.a, 0.5 * (1.0 - i / 9.0));
            }
        }
    }

    fn fires(&mut self, life: &Life, t: f32) {
        let Some(m) = self.s.medals.first() else { return };
        let (cursed, k) = (m.cursed, self.d.k);
        let at = dock(life, m.owner, self.plates.map(|p| p.map(|v| v * k)), k);
        let (mut kick, out, el) = if life.burn {
            let mut lands: Vec<f32> = life.who.iter().flat_map(|c| life.lands(c)).collect();
            lands.sort_by(f32::total_cmp);
            let kick = lands.iter().map(|h| h - Life::FLIGHT).map(|h| env(t, h - 10.0, h + 5.0, h + 10.0, h + 130.0)).fold(0.0, f32::max);
            (kick, lands.last().copied().unwrap_or_default(), FIRE)
        } else {
            (0.0, 780.0, super::super::travel::LIFE)
        };
        if t > out {
            kick = 0.0;
        }
        let size = out_back(seg(t, 0.0, 180.0)) * (1.0 - in_cubic(seg(t, out, out + 160.0)));
        self.medal(0, (at.0 - 14.0 * kick, at.1 + 10.0 * kick), 42.0 * size, Look { el: Some(el), white: 0.5 * kick, crack: f32::from(cursed), ..LOOK });
        // Clear of their LP, at the top.
        self.name((at.0, at.1 + if at.1 < 400.0 { 62.0 } else { -62.0 }), env(t, 100.0, 180.0, out, out + 140.0));
    }

    /// It draws back, spins edge-on, and goes through them in turn.
    fn strike(&mut self, r: &Ruin, t: f32) {
        let path = r.path();
        let Some(&(last, _)) = path.last() else {
            // They go in a way of their own.
            self.call(t, 640.0, 860.0);
            return;
        };
        let m = &self.s.medals[0];
        let (owner, l, crack) = (m.owner, tone(m), f32::from(m.cursed));
        let mid = (self.mid, MID[owner]);
        self.name((mid.0, mid.1 + if owner == HUMAN { 126.0 } else { 80.0 }), env(t, 300.0, 380.0, last + 100.0, last + 260.0));
        if t < Ruin::DRAWS {
            self.call(t, 9e3, 1e4);
            return;
        }
        let back = in_out(seg(t, Ruin::DRAWS, Ruin::FLIES));
        let from = (mid.0 - 40.0 * back, mid.1 + if owner == HUMAN { 46.0 } else { -46.0 } * back);
        let stops: Vec<(f32, P2)> = path.iter().map(|&(at, r)| (at, self.over(cast::spot(r), 20.0))).collect();
        let end = stops[stops.len() - 1].1;
        let (at, a) = if t < Ruin::THROUGH {
            let e = in_cubic(seg(t, Ruin::FLIES, Ruin::THROUGH));
            self.wake(from, stops[0].1, e, 44.0, l);
            ((lerp(from.0, stops[0].1.0, e), lerp(from.1, stops[0].1.1, e)), 1.0)
        } else if let Some(w) = stops.windows(2).find(|w| t < w[1].0) {
            let e = seg(t, w[0].0, w[1].0);
            self.wake(w[0].1, w[1].1, e, 40.0, l);
            ((lerp(w[0].1.0, w[1].1.0, e), lerp(w[0].1.1, w[1].1.1, e)), 1.0)
        } else {
            let k = seg(t, last, last + 120.0);
            ((end.0 + 160.0 * k, end.1 - 120.0 * k), 1.0 - k)
        };
        let flying = t >= Ruin::FLIES;
        let r = 56.0 - 16.0 * seg(t, Ruin::FLIES, Ruin::THROUGH);
        self.medal(0, at, r, Look { a, turn: if flying { ((t - Ruin::FLIES) / 26.0).cos() * 0.5 } else { 1.0 }, glow: 1.0, crack, ..LOOK });
    }

    /// To each zone, where it is the monster ([`Draw::become_it`]).
    fn becomes(&mut self, s: &Summon, ms: f32) {
        let m = &self.s.medals[0];
        let (owner, l, crack) = (m.owner, tone(m), f32::from(m.cursed));
        let a = self.plate(owner);
        for (i, c) in s.cards.iter().enumerate() {
            let t = s.motion(i, ms);
            if t <= 0.0 || t >= Summon::TURNS {
                continue;
            }
            let to = self.over(cast::spot(c.at), 110.0);
            let (e, k) = (out_cubic(seg(t, 0.0, 320.0)), in_out(seg(t, 360.0, 520.0)));
            self.wake(a, to, e, 40.0, l);
            self.medal(0, (lerp(a.0, to.0, e), lerp(a.1, to.1, e)), lerp(20.0, 64.0, e), Look { a: seg(t, 0.0, 60.0), turn: (e * TAU).cos() * (1.0 - 0.6 * k), white: seg(t, 320.0, 430.0), crack, ..LOOK });
        }
        self.name((self.mid, MID[owner] + if owner == HUMAN { 150.0 } else { -60.0 }), env(ms, 120.0, 220.0, 1000.0, 1200.0));
    }

    /// It breaks into light, a lump for each Token.
    fn split(&mut self, s: &Summon, ms: f32) {
        const AT: f32 = Summon::SPLITS;
        let m = &self.s.medals[0];
        let (owner, l, crack) = (m.owner, tone(m), f32::from(m.cursed));
        let (from, to) = (self.plate(owner), (self.mid, 400.0));
        if ms < AT {
            let e = out_cubic(seg(ms, 0.0, 300.0));
            let at = (lerp(from.0, to.0, e), lerp(from.1, to.1, e));
            self.wake(from, to, e, 40.0, l);
            self.medal(0, at, 56.0 * (0.3 + 0.7 * e), Look { a: seg(ms, 0.0, 60.0), turn: (e * TAU).cos(), white: seg(ms, 300.0, AT), crack, ..LOOK });
        }
        let at = self.on(to);
        self.d.burst((ms - AT) / 1000.0, &Burst { at, n: 30, speed: 420.0, dir: 0.0, spread: TAU, life: 0.5, size: 3.0, fall: 0.0, streaks: false, seed: 3 }, &[l.a, WHITE, PINK]);
        if ms >= AT {
            self.d.star(at, 130.0 * out_cubic(seg(ms, AT, AT + 80.0)), l.a, 1.0 - seg(ms, AT + 20.0, AT + 180.0));
        }
        for (i, c) in s.cards.iter().enumerate() {
            // (Ms before its pop.)
            let left = s.lead() - s.motion(i, ms);
            let long = s.lead() + ms - s.motion(i, ms) - AT;
            let k = seg(-left, -long, 0.0);
            if k > 0.0 && k < 1.0 {
                let z = self.over(cast::spot(c.at), 10.0);
                for j in 0..6 {
                    let q = (k - j as f32 * 0.05).max(0.0);
                    let j = j as f32;
                    self.dot((lerp(to.0, z.0, q), lerp(to.1, z.1, q) - (q * PI).sin() * 110.0), 30.0 - j * 4.0, if j > 0.0 { l.a } else { WHITE }, 1.0 - j / 7.0);
                }
            }
        }
        self.name((to.0, to.1 + 84.0), env(ms, 120.0, 220.0, 1000.0, 1200.0));
    }

    /// Over the Deck, its light running down the pile.
    fn scan(&mut self, f: &Fetch, t: f32) {
        let m = &self.s.medals[0];
        let (l, crack, from) = (tone(m), f32::from(m.cursed), self.plate(m.owner));
        let p = f.cards.first().map_or(HUMAN, |d| d.player);
        let (x, y) = layout::deck_zone(p).center();
        let deck = self.over((x, y), 40.0);
        let to = (deck.0, deck.1 + if p == HUMAN { -120.0 } else { 120.0 });
        let (on, off) = Fetch::SCANS;
        let a = env(t, on - 20.0, on + 40.0, off - 40.0, off + 40.0);
        if a > 0.0 {
            let at = y + lerp(-58.0, 58.0, seg(t, on, off)) / PX;
            let (q, w) = (self.over((x - 42.0 / PX, at), 12.0), self.over((x + 42.0 / PX, at), 12.0));
            self.fill(&[to, q, w], l.a, 0.4 * a, Blend::Light);
            self.path(&[q, w], 7.0, l.a, 0.6 * a, Blend::Normal);
            self.path(&[q, w], 3.0, WHITE, a, Blend::Normal);
        }
        let (e, b) = (out_cubic(seg(t, 0.0, 280.0)), in_out(seg(t, 900.0, 1120.0)));
        let k = e * (1.0 - b);
        if b <= 0.0 {
            self.wake(from, to, e, 34.0, l);
        }
        let at = (lerp(from.0, to.0, k), lerp(from.1, to.1, k));
        self.medal(0, at, 40.0 * (0.3 + 0.7 * k), Look { a: seg(t, 0.0, 60.0) * (1.0 - seg(t, 1060.0, 1120.0)), turn: (e * TAU).cos(), white: 0.9 * env(t, 250.0, 290.0, 300.0, 500.0), crack, ..LOOK });
        self.pulse(t - 280.0, at, 40.0, l);
        self.name((to.0, to.1 + if p == HUMAN { -60.0 } else { 60.0 }), env(t, 220.0, 300.0, 900.0, 1040.0));
    }

    /// Small medals down onto the corner of each card, one after another.
    fn stamps(&mut self, imp: &Imprint, ms: f32) {
        let mut n = 0;
        if let Some(p) = &imp.first {
            self.first(imp, p, ms);
            n = p.medals().len();
        }
        let ms = ms - imp.lead();
        for (i, s) in imp.on.iter().enumerate() {
            let t = ms - i as f32 * StatChange::STEP;
            let h = 240.0 + s.medals.len() as f32 * Imprint::GAP;
            let (x, y) = self.over(cast::spot(s.change.body.at), 8.0);
            let gone = 1.0 - seg(t, h + 520.0, h + 760.0);
            let at = |j: usize| (x - 34.0 + j as f32 * 33.0, y - 52.0);
            for (j, m) in s.medals.iter().enumerate() {
                let u = t - (Imprint::DOWN - 190.0) - j as f32 * Imprint::GAP;
                let e = in_cubic(seg(u, 0.0, 190.0));
                let crack = f32::from(m.cursed);
                self.medal(n, at(j), lerp(54.0, 17.0, e), Look { a: seg(u, 0.0, 60.0) * gone, white: env(u, 180.0, 200.0, 210.0, 380.0), crack, ..LOOK });
                self.pulse(u - 190.0, at(j), 17.0, tone(m));
                n += 1;
            }
            if s.more > 0 {
                let l = tone(&s.medals[0]);
                self.tag(&format!("+{}", s.more), at(s.medals.len()), l, gone * seg(t, h - 60.0, h), 12.0);
            }
        }
    }
}

impl Draw<'_> {
    /// The monsters stamped: each up a little till its numbers climb.
    pub(in crate::scene::clash) fn imprint(&mut self, imp: &Imprint, ms: f32) {
        if let Some(p) = &imp.first {
            self.prelude(p, ms);
        }
        for (i, s) in imp.on.iter().enumerate() {
            let from = imp.lead() + i as f32 * StatChange::STEP;
            let (t, h, b) = (ms - from, imp.climbs(i) - from, s.change.body);
            let mut p = posed(layout::field_placement(b.at.player, zone_rect(b.at).unwrap_or_else(|| layout::deck_zone(b.at.player)), b.defense, false, 0.002));
            p.p.z += 16.0 * env(t, 0.0, 160.0, h, h + 200.0) / PX;
            let c = if s.change.sum() < 0 { BAD.a } else { CYAN };
            self.card(self.face(b.at, b.card, None), p, 0.0, 0.8 * env(t, 200.0, 320.0, h + 200.0, h + 600.0), c);
        }
    }

    /// The Deck lights up; what is wanted slides out and stands to be read.
    pub(in crate::scene::clash) fn fetch(&mut self, f: &Fetch, ms: f32) {
        if f.page() {
            return self.page(f, ms);
        }
        self.screen(NIGHT, 0.3 * env(ms, 0.0, 200.0, f.flies(0) + 50.0, f.end() - 60.0));
        let l = tone(&f.medal);
        for (i, d) in f.cards.iter().enumerate() {
            let Some(at) = d.from.map(|g| g.at) else { continue };
            let zone = layout::deck_zone(at.player);
            if i == 0 {
                let (x, y) = zone.center();
                let c = self.px(v3(x, y, 0.05));
                self.dot(c, 130.0, l.a, 0.7 * env(ms, 260.0, 360.0, 700.0, 1000.0));
            }
            let slides = f.slides(i);
            if ms < slides || ms >= f.flies(i) {
                continue;
            }
            // (No smaller as it is taken over by its flight.)
            let shrinks = 1.0 + 0.25 * (1.0 - in_out(seg(ms, f.flies(i) - 160.0, f.flies(i))));
            let up = Pose { s: shrinks, ..posed(stood_up(at)) };
            let deck = posed(layout::field_placement(at.player, zone, false, true, 0.1));
            let p = between(deck, up, out_back(seg(ms, slides, slides + 220.0)), 0.0);
            self.card(self.near(at, d.card), p, 0.6 * (1.0 - seg(ms, slides, slides + 200.0)), 1.0, l.a);
        }
    }

    /// The medal turned to card, coming round to face you, and down.
    pub(in crate::scene::clash) fn become_it(&mut self, s: &Summon, c: &crate::fx::Arrival, t: f32) {
        const DOWN: f32 = 640.0;
        let l = s.sigil.as_ref().map_or(YOU, tone);
        self.zone_glow(c.at, l, 0.8 * env(t, 200.0, 400.0, DOWN, 700.0), 0.0);
        if t < Summon::TURNS {
            return;
        }
        let rest = summon::lying(c.at, c.defense, c.face_down);
        let up = summon::held_up(c.at, 110.0, 1.0, 1.3, c.face_down);
        let turning = Pose { ry: up.ry + (1.0 - in_out(seg(t, 360.0, 520.0))) * 1.2, ..up };
        let p = between(turning, rest, in_cubic(seg(t, 540.0, DOWN)), 0.0);
        let white = (1.0 - seg(t, Summon::TURNS, 600.0)).max(env(t, 630.0, 645.0, 650.0, 800.0));
        self.card(self.near(c.at, c.card), p, white, 1.0 - seg(t, DOWN, 950.0), l.a);
        self.star(self.px(up.p), 150.0 * out_cubic(seg(t, 420.0, 520.0)), l.a, 1.0 - seg(t, 460.0, 620.0));
        self.land(c.at, t - DOWN, l, 1.0);
    }
}

/// What each monster gains or loses, over it, as its numbers climb.
pub(in crate::scene::clash) fn gains(imp: &Imprint, ms: f32, w: f32, h: f32) -> Vec<Number> {
    let (cam, k) = (Camera::new(w, h), h / 800.0);
    let size = if imp.on.len() > 1 { 23.0 } else { 34.0 } * k;
    let mut out = Vec::new();
    for (i, Stamped { change, .. }) in imp.on.iter().enumerate() {
        let t = ms - imp.climbs(i);
        let alpha = env(t, 0.0, 90.0, 500.0, 720.0);
        if alpha <= 0.0 {
            continue;
        }
        let (x, y) = cast::spot(change.body.at);
        let at = cam.project(v3(x, y, 8.0 / PX));
        // DEF over the card, ATK over DEF.
        let rows = (0..2).rev().filter(|&j| change.from[j] != change.to[j]);
        for (row, j) in rows.enumerate() {
            let by = change.to[j] - change.from[j];
            let y = at.y - (90.0 * k + size * 1.15 * row as f32) - 14.0 * k * out_cubic(seg(t, 0.0, 300.0));
            out.push(Number { fig: Figure { x: at.x, y, size, alpha, text: format!("{by:+}") }, name: ["ATK", "DEF"][j], way: by.signum() });
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fx::{Blocked, Body, Counted, Drawn, Ghost, How, LpChange, Own, Prelude, Ruined, Shell};

    const PLATES: [[f32; 4]; 2] = [[20.0, 660.0, 320.0, 780.0], [960.0, 20.0, 1260.0, 140.0]];

    /// Everything a medal does, over its whole length and past it, is
    /// finite, there at some time, and gone at the end.
    #[test]
    fn every_medal_works_and_goes() {
        let (cam, tex) = (Camera::new(1280.0, 800.0), Textures::fake());
        let mut font = Font::load().unwrap();
        for owner in [0, 1] {
            let m = Medal { owner, ..Medal::default() };
            let at = |z| CardRef::monster(1 - owner, z);
            let ruined = |z, how| Ruined { wreck: Wreck { ghost: Ghost::new(2, at(z), at(z)), pile: None }, how, worn: vec![] };
            let summoned = |how| {
                let mut v = summon::tests::view(how, owner, 3);
                v.summon.sigil = Some(m.clone());
                Playing::Summon(v)
            };
            let change = StatChange { body: Body { card: 1, at: at(0), defense: false }, from: [1000, 500], to: [1400, 500], worn: false };
            let drawn = |n| Drawn { player: owner, card: 1, nth: 0, from: Some(Ghost::new(1, CardRef::new(owner, Location::Deck, n), at(0))) };
            let fetch = Fetch { medal: m.clone(), cards: vec![drawn(0), drawn(1)] };
            let ruin = Ruin { by: None, sigil: Some(m.clone()), cards: vec![ruined(0, How::Shatter), ruined(2, How::Cut)] };
            let imprint = Imprint { on: vec![Stamped { change, medals: vec![m.clone(); 5], more: 2 }], first: None };
            let end = |s: &Playing| match s {
                Playing::Summon(v) => v.summon.dur().as_secs_f32() * 1000.0,
                Playing::Fetch(f) => f.end(),
                Playing::Ruin(r) => r.dur().as_secs_f32() * 1000.0,
                Playing::Imprint(i) => i.end(),
                Playing::Clash(c) => c.dur().as_secs_f32() * 1000.0,
                Playing::Guard(_) => Guard::END,
                Playing::Stamp(s) => s.dur().as_secs_f32() * 1000.0,
                Playing::Eye(_) => Eye::END,
                _ => unreachable!(),
            };
            let blocked = |left| Some(Blocked { player: owner, full: 1000, left, medals: vec![m.clone(); 3], more: 1 });
            let shell = |at: CardRef| Shell { at, card: 1, defense: false, face_down: false, medal: m.clone() };
            let fight = |direct: bool, left| {
                let from = CardRef::monster(1 - owner, 0);
                let to = CardRef::monster(owner, 1);
                Playing::Clash(Clash {
                    attacker: from,
                    card: 2,
                    atk: 2000,
                    target: (!direct).then_some((to, 1)),
                    against: 1000,
                    defense: false,
                    dead: vec![],
                    damage: (left > 0).then_some((owner, 8000, 8000 - left)),
                    blocked: blocked(left),
                    saved: if direct { vec![] } else { vec![shell(from), shell(to)] },
                })
            };
            let guard = Playing::Guard(Guard { on: vec![shell(CardRef::monster(owner, 0)), shell(CardRef::spell_trap(owner, 2)), shell(CardRef::new(owner, Location::FieldZone, 0))] });
            let stamp = |wreck| Playing::Stamp(Stamp { card: 2, at: at(1), defense: false, by: None, sigil: Some(m.clone()), link: 0, wreck });
            let mut check = |end: f32, draw: &mut dyn FnMut(Over, f32) -> Vec<DrawItem>| {
                let mut most = 0;
                let mut ms = 0.0;
                while ms <= end + 40.0 {
                    let over = Over { cam: &cam, tex: &tex, dot: TexId::fake(99), icons: &[], plates: PLATES, font: &mut font };
                    let items = draw(over, ms);
                    for i in &items {
                        if let DrawItem::Poly { verts, tint, .. } = i {
                            assert!(verts.iter().all(|(p, _)| p.iter().all(|x| x.is_finite())) && tint.iter().all(|x| x.is_finite()), "{ms}");
                        }
                    }
                    most = most.max(items.len());
                    assert!(ms < end || items.is_empty(), "still there at {ms} of {end}");
                    ms += 20.0;
                }
                assert!(most > 5);
            };
            for p in [summoned(Arrive::Become), summoned(Arrive::Token), Playing::Fetch(fetch), Playing::Ruin(ruin), Playing::Imprint(imprint), guard, stamp(None), stamp(Some(Wreck { ghost: Ghost::new(2, at(1), at(1)), pile: None })), fight(true, 0), fight(true, 400), fight(false, 0), fight(false, 400)] {
                check(end(&p), &mut |o, ms| o.work(&p, ms));
            }
            // Those with an effect of their own.
            let of = |own| Medal { own: Some(own), ..m.clone() };
            let by = |p: Playing, own| {
                let m = of(own);
                match p {
                    Playing::Summon(mut v) => {
                        v.summon.sigil = Some(m);
                        Playing::Summon(v)
                    }
                    Playing::Ruin(r) => Playing::Ruin(Ruin { sigil: Some(m), ..r }),
                    Playing::Stamp(s) => Playing::Stamp(Stamp { sigil: Some(m), ..s }),
                    Playing::Clash(c) => Playing::Clash(Clash { blocked: c.blocked.map(|b| Blocked { medals: vec![m], more: 0, ..b }), ..c }),
                    p => p,
                }
            };
            let imprint = |first| {
                let change = StatChange { body: Body { card: 1, at: at(0), defense: false }, from: [1000, 500], to: [1400, 500], worn: false };
                Playing::Imprint(Imprint { on: vec![Stamped { change, medals: vec![m.clone()], more: 0 }], first: Some(first) })
            };
            let gone = Some(Wreck { ghost: Ghost::new(2, at(1), at(1)), pile: None });
            let ruin = Ruin { by: None, sigil: None, cards: vec![ruined(0, How::Twist)] };
            let counted = |n| Counted { player: owner, card: 1, n };
            for p in [
                by(summoned(Arrive::Circle), Own::Circle),
                by(summoned(Arrive::Arch), Own::Arch),
                by(summoned(Arrive::Hands), Own::Hands),
                Playing::Fetch(Fetch { medal: of(Own::Circle), cards: vec![drawn(0)] }),
                by(Playing::Ruin(ruin), Own::Eye),
                by(stamp(None), Own::Verdict),
                by(stamp(gone), Own::Verdict),
                by(fight(true, 0), Own::Doll),
                by(fight(false, 0), Own::Doll),
                imprint(Prelude::Chaos { medals: vec![m.clone(); 3], on: vec![(at(0), true), (at(1), false)] }),
                imprint(Prelude::Elements { medals: vec![m.clone(); 6], lit: vec![0, 3, 5] }),
                Playing::Eye(Eye { medal: of(Own::Eye), on: vec![(at(0), 1), (at(2), 1)], seen: owner == 0 }),
            ] {
                check(end(&p), &mut |o, ms| o.work(&p, ms));
            }
            // (Its marks stay.)
            let count = Count { medal: of(Own::Count), cards: vec![counted(2), counted(3), counted(1)], of: 3 };
            let (last, marks) = (count.end(), Playing::Count(count));
            check(last + 100.0, &mut |o, ms| if ms > last { Vec::new() } else { o.work(&marks, ms) });
            for (burn, own) in [(false, LifeOwn::Rebirth { sacred: false }), (false, LifeOwn::Rebirth { sacred: true }), (true, LifeOwn::Clock { strikes: 9, stored: 500 }), (true, LifeOwn::Crown { from: at(1) }), (true, LifeOwn::Turned { by: m.clone() }), (false, LifeOwn::Turned { by: m.clone() })] {
                let to = if burn { 7000 } else { 9000 };
                let life = Life { burn, who: vec![LpChange { player: 1 - owner, from: 8000, to }], by: None, sigil: Some(m.clone()), blocked: None, own: Some(own) };
                check(life.dur().as_secs_f32() * 1000.0, &mut |o, ms| o.life(&life, ms));
            }
            let back = LifeOwn::Reflect { back: LpChange { player: 1 - owner, from: 8000, to: 7600 } };
            let life = Life { burn: true, who: vec![LpChange { player: owner, from: 8000, to: 7600 }], by: None, sigil: None, blocked: blocked(400), own: Some(back) };
            check(life.dur().as_secs_f32() * 1000.0, &mut |o, ms| o.ward(&life, ms));
            for burn in [false, true] {
                let to = if burn { 7000 } else { 9000 };
                let life = Life { burn, who: vec![LpChange { player: 1 - owner, from: 8000, to }], by: None, sigil: Some(m.clone()), blocked: None, own: None };
                check(life.dur().as_secs_f32() * 1000.0, &mut |o, ms| o.life(&life, ms));
            }
            for left in [0, 400] {
                let life = Life { burn: true, who: vec![LpChange { player: owner, from: 8000, to: 8000 - left }], by: None, sigil: None, blocked: blocked(left), own: None };
                check(life.dur().as_secs_f32() * 1000.0, &mut |o, ms| o.ward(&life, ms));
            }
        }
    }
}
