//! Sigils and curses at work (the lab's Activations, `sigil-fx.js` and
//! `sigil-fx-special.js` in `docs/design/ui-themes/`): hexagonal medals out
//! of their owner's LP plate, so drawn over the HUD ([`draw_medals`]); what
//! lies on the mat is under it ([`Draw::sigil_mat`]), and red at the
//! screen's edges is on the overlayer ([`edges`]).
//!
//! Places are the mockup's pixels: 800 of them down the screen.

use super::ruin::Stroke;
use super::*;
use crate::fx::{Medal, SigilCue, SigilShow};
use crate::scene::camera::FIELD_X;
use crate::scene::text::{Align, Face, Font};

pub mod block;
pub mod own;
pub mod work;

const YOU: Lights = Lights { a: CYAN, b: hex(0xa9fbff), c: WHITE };
const OPP: Lights = Lights { a: hex(0xff2bd6), b: hex(0xffa0ec), c: WHITE };
const BAD: Lights = Lights { a: hex(0xff2347), b: hex(0xff9aab), c: hex(0xfff0f2) };
const NIGHT: Rgb = [0.0, 0.02, 0.05];
/// A medal's plate, one used up or sealed, and the rim of that.
const PLATE: Rgb = hex(0x04141c);
const DULL: Rgb = hex(0x10161b);
const STONE: Rgb = hex(0x5b6b74);
/// The middle of each half of the mat, from the field's middle.
const HALF: [f32; 2] = if HUMAN == 0 { [147.0, -147.0] } else { [-147.0, 147.0] };
/// Where medals stop over each half, down the screen.
const MID: [f32; 2] = if HUMAN == 0 { [452.0, 226.0] } else { [226.0, 452.0] };

/// A sigil's icon: in colour, in grey, and its width to its height.
#[derive(Debug, Clone, Copy)]
pub struct Icon {
    pub color: TexId,
    pub grey: TexId,
    pub aspect: f32,
}

/// How a medal is lit now.
#[derive(Clone, Copy)]
struct Look {
    a: f32,
    /// Its width as it turns: 1 facing you.
    turn: f32,
    white: f32,
    glow: f32,
    /// How far its cracks have run.
    crack: f32,
    /// 1: used up.
    dull: f32,
    /// Its icon alone.
    bare: bool,
    /// Its lights, if not its owner's.
    el: Option<Lights>,
}

const LOOK: Look = Look { a: 1.0, turn: 1.0, white: 0.0, glow: 0.6, crack: 0.0, dull: 0.0, bare: false, el: None };

pub(super) fn tone(m: &Medal) -> Lights {
    if m.curse || m.cursed { BAD } else { owner(m.owner) }
}

/// The spot beside `p`'s LP plate, `plate`.
fn beside([x0, y0, x1, y1]: [f32; 4], p: usize) -> P2 {
    if p == HUMAN { (x1.max(340.0) + 10.0, y0 - 56.0) } else { (x0 - 60.0, y1 + 32.0) }
}

fn owner(p: duel_core::PlayerId) -> Lights {
    if p == HUMAN { YOU } else { OPP }
}

/// A hexagon standing on its point, `sx` times as wide.
fn hexagon(x: f32, y: f32, r: f32, sx: f32) -> [P2; 6] {
    std::array::from_fn(|i| {
        let (s, c) = (i as f32 / 3.0 * PI - FRAC_PI_2).sin_cos();
        (x + c * r * sx, y + s * r)
    })
}

/// How dark the field is behind it.
fn dim(s: &SigilCue, t: f32) -> f32 {
    match &s.show {
        SigilShow::Rise { targets, .. } if targets.is_empty() => 0.35 * env(t, 0.0, 200.0, 640.0, 900.0),
        SigilShow::Rise { .. } => 0.3 * env(t, 0.0, 200.0, 900.0, 1150.0),
        SigilShow::Dock { .. } | SigilShow::Seep { .. } | SigilShow::Stone | SigilShow::Shut => 0.0,
        SigilShow::Brand { .. } => 0.5 * env(t, 0.0, 240.0, 1050.0, 1400.0),
        SigilShow::Crack { .. } => 0.5 * env(t, 0.0, 260.0, 900.0, 1300.0),
        SigilShow::Row { .. } => 0.35 * env(t, 0.0, 200.0, s.row_home(), s.end() - 150.0),
        SigilShow::RollCall => 0.3 * env(t, 0.0, 300.0, 1700.0, 2200.0),
        SigilShow::Sealed { .. } => {
            let go = s.sealed().1;
            0.68 * env(t, 300.0, SigilCue::SLAM, go, go + 500.0)
        }
    }
}

/// Red closing in from the edges of the screen, for the overlayer.
pub fn edges(s: &SigilCue, t: f32, cam: &Camera, tex: &Textures, dot: TexId) -> Vec<DrawItem> {
    let (a, deep) = match &s.show {
        SigilShow::Seep { .. } => (0.75 * env(t, 0.0, 380.0, 560.0, 1050.0), [300.0, 240.0, 160.0]),
        SigilShow::Sealed { .. } => {
            let go = s.sealed().1;
            (0.36 * env(t, 500.0, 800.0, go, go + 500.0), [260.0, 220.0, 180.0])
        }
        _ => return Vec::new(),
    };
    let mut d = Draw { cam, t: tex, dot, k: cam.height / 800.0, tokens: &[], items: Vec::new() };
    let (w, h, k) = (cam.width, cam.height, cam.height / 800.0);
    const N: usize = 24;
    let red = hex(0x96001a);
    for i in 0..N {
        let at = |deep: f32, i: usize| deep * k * i as f32 / N as f32;
        let a = a * (1.0 - (i as f32 + 0.5) / N as f32);
        let mut rect = |x0: f32, y0: f32, x1: f32, y1: f32| d.poly(&[(x0, y0), (x1, y0), (x1, y1), (x0, y1)], red, a, Blend::Normal);
        let (s0, s1) = (at(deep[0], i), at(deep[0], i + 1));
        rect(s0, 0.0, s1, h);
        rect(w - s1, 0.0, w - s0, h);
        rect(0.0, h - at(deep[1], i + 1), w, h - at(deep[1], i));
        rect(0.0, at(deep[2], i), w, at(deep[2], i + 1));
    }
    d.items
}

/// The medals `t` ms in. `icons`: one for each of them (`None`: a skull,
/// or it has no picture). `plates`: where each player's LP are, in the
/// frame's pixels.
#[allow(clippy::too_many_arguments)]
pub fn draw_medals(s: &SigilCue, t: f32, cam: &Camera, tex: &Textures, dot: TexId, icons: &[Option<Icon>], plates: [[f32; 4]; 2], font: &mut Font) -> Vec<DrawItem> {
    let k = cam.height / 800.0;
    let d = Draw { cam, t: tex, dot, k, tokens: &[], items: Vec::new() };
    let mid = d.px(v3(FIELD_X, 0.0, 0.0)).0 / k;
    let plates = plates.map(|p| p.map(|v| v / k));
    let mut m = Medals { d, s, icons, plates, mid, font };
    match &s.show {
        SigilShow::Rise { link, targets } => m.rise(t, *link, targets),
        SigilShow::Dock { link, .. } => m.dock(t, *link),
        SigilShow::Brand { link } => m.brand(t, *link),
        SigilShow::Crack { link, targets } => m.slammed(t, *link, targets),
        SigilShow::Seep { link, .. } => m.seep(t, *link),
        SigilShow::Row { links, more, .. } => m.row(t, links, *more),
        SigilShow::Stone => m.stone(t),
        SigilShow::RollCall => m.roll_call(t),
        SigilShow::Shut => m.shut(t),
        SigilShow::Sealed { taken, count, every, more } => m.sealed(t, taken, *count, *every, *more),
    }
    m.d.items
}

impl Draw<'_> {
    /// Hexagons lying on the mat about (`x`, `y`) mockup pixels from its
    /// middle, drawn round to `k`.
    #[allow(clippy::too_many_arguments)]
    fn trace(&mut self, x: f32, y: f32, r: f32, turn: f32, k: f32, c: Rgb, w: f32, a: f32) {
        if k <= 0.0 || a <= 0.003 {
            return;
        }
        let at = |i: usize, r: f32| {
            let (s, co) = (turn + i as f32 / 3.0 * PI - FRAC_PI_2).sin_cos();
            v3(FIELD_X + (x + co * r) / PX, (y + s * r) / PX, 0.02)
        };
        for i in 0..6 {
            let part = (k * 6.0 - i as f32).clamp(0.0, 1.0);
            if part <= 0.0 {
                break;
            }
            for (w, a, blend) in [(w * 3.4, a * 0.35, Blend::Light), (w, a, Blend::Normal)] {
                let q = [r + w / 2.0, r - w / 2.0].map(|r| {
                    let (p, q) = (at(i, r), at(i + 1, r));
                    (self.px(p), self.px(p + (q - p) * part))
                });
                self.poly(&[q[0].0, q[0].1, q[1].1, q[1].0], c, a, blend);
            }
        }
    }

    /// What a sigil or curse does on the mat, `t` ms in, under the HUD.
    pub(super) fn sigil_mat(&mut self, s: &SigilCue, t: f32) {
        self.screen(NIGHT, dim(s, t));
        let Some(first) = s.medals.first() else { return };
        const FLAT: f32 = PI / 6.0;
        let (y, l) = (HALF[first.owner], tone(first));
        match &s.show {
            SigilShow::Rise { targets, .. } => {
                let out = if targets.is_empty() { 820.0 } else { 1100.0 };
                let a = env(t, 180.0, 320.0, out - 200.0, out);
                self.trace(0.0, y, 120.0, FLAT, seg(t, 180.0, 420.0), l.a, 2.4, a);
                self.trace(0.0, y, 100.0, 0.0, seg(t, 220.0, 460.0), WHITE, 1.0, a * 0.5);
            }
            SigilShow::Brand { .. } => {
                let (a, k) = (1.0 - seg(t, 1080.0, 1400.0), seg(t, 0.0, 460.0));
                self.trace(0.0, y, 190.0, FLAT, k, l.a, 4.0, a);
                self.trace(0.0, y, 168.0, FLAT, k, WHITE, 1.2, a * 0.7);
                self.trace(0.0, y, 206.0, 0.0, seg(t, 120.0, 560.0), l.b, 1.2, a * 0.6);
            }
            SigilShow::Crack { .. } => {
                // On the one it is against.
                let y = -y;
                self.cracks(FIELD_X, y / PX, 260.0 * out_cubic(seg(t, 380.0, 620.0)), BAD, env(t, 380.0, 400.0, 900.0, 1300.0));
                self.trace(0.0, y, 110.0, FLAT, seg(t, 380.0, 520.0), BAD.a, 3.0, env(t, 380.0, 420.0, 900.0, 1200.0));
            }
            SigilShow::RollCall => {
                for (p, from) in [(HUMAN, 0.0), (1 - HUMAN, 90.0)] {
                    if s.medals.iter().any(|m| m.owner == p) {
                        self.trace(0.0, HALF[p], 250.0, FLAT, seg(t, from, from + 520.0), owner(p).a, 2.0, 0.7 * env(t, from, from + 200.0, 1500.0, 1800.0));
                    }
                }
            }
            SigilShow::Sealed { .. } => {
                let slam = SigilCue::SLAM;
                self.cracks(FIELD_X, HALF[1 - HUMAN] / PX, 420.0 * out_cubic(seg(t, slam, slam + 220.0)), BAD, env(t, slam, slam + 20.0, 1050.0, 1450.0));
            }
            SigilShow::Shut => self.shuts(t),
            SigilShow::Dock { .. } | SigilShow::Seep { .. } | SigilShow::Row { .. } | SigilShow::Stone => {}
        }
    }
}

struct Medals<'a, 'b> {
    d: Draw<'a>,
    s: &'b SigilCue,
    icons: &'b [Option<Icon>],
    plates: [[f32; 4]; 2],
    /// The field's middle, across the screen.
    mid: f32,
    font: &'b mut Font,
}

impl Medals<'_, '_> {
    fn on(&self, p: P2) -> P2 {
        (p.0 * self.d.k, p.1 * self.d.k)
    }

    fn fill(&mut self, pts: &[P2], c: Rgb, a: f32, blend: Blend) {
        let pts: Vec<P2> = pts.iter().map(|&p| self.on(p)).collect();
        self.d.poly(&pts, c, a, blend);
    }

    fn dot(&mut self, at: P2, r: f32, c: Rgb, a: f32) {
        let at = self.on(at);
        self.d.dot(at, r, c, a);
    }

    fn path(&mut self, pts: &[P2], w: f32, c: Rgb, a: f32, blend: Blend) {
        let pts: Vec<P2> = pts.iter().map(|&p| self.on(p)).collect();
        self.d.stroke(&Stroke { pts: &pts, w: &|_| w, c, a, soft: false, blend });
    }

    /// The outline of a hexagon, `w` wide.
    #[allow(clippy::too_many_arguments)]
    fn rim(&mut self, (x, y): P2, r: f32, sx: f32, w: f32, c: Rgb, a: f32, blend: Blend) {
        let (o, i) = (hexagon(x, y, r + w / 2.0, sx), hexagon(x, y, r - w / 2.0, sx));
        for j in 0..6 {
            let n = (j + 1) % 6;
            self.fill(&[o[j], o[n], i[n], i[j]], c, a, blend);
        }
    }

    /// `text` about (`x`, `y`), written at `size`, then stretched, turned.
    #[allow(clippy::too_many_arguments)]
    fn words(&mut self, face: Face, text: &str, size: f32, (x, y): P2, (sx, sy): P2, turn: f32, c: Rgb, a: f32) {
        if a <= 0.003 {
            return;
        }
        let k = self.d.k;
        let (x, y) = (x * k, y * k);
        let (sin, cos) = turn.sin_cos();
        for g in self.font.text_in(face, text, size * k, 0.0, 0.0, Align::Center, [1.0; 4]) {
            let DrawItem::Screen { rect: [x0, y0, x1, y1], uv: [u0, v0, u1, v1], tex, .. } = g else { continue };
            let v = |px: f32, py: f32, uv: [f32; 2]| {
                let (px, py) = (px * sx, py * sy);
                (self.d.cam.clip_screen(x + px * cos - py * sin, y + px * sin + py * cos), uv)
            };
            let verts = vec![v(x0, y0, [u0, v0]), v(x1, y0, [u1, v0]), v(x1, y1, [u1, v1]), v(x0, y1, [u0, v1])];
            self.d.items.push(DrawItem::Poly { verts, tex, tint: [c[0], c[1], c[2], a.min(1.0)], blend: Blend::Normal });
        }
    }

    fn width(&mut self, text: &str, size: f32) -> f32 {
        self.font.width_in(Face::Display, text, size * self.d.k) / self.d.k
    }

    /// A small label with two corners cut.
    fn tag(&mut self, text: &str, (x, y): P2, l: Lights, a: f32, size: f32) {
        if a <= 0.003 || text.is_empty() {
            return;
        }
        let (w, h) = (self.width(text, size) / 2.0 + 12.0, size * 0.85);
        let b = [(x - w + 7.0, y - h), (x + w, y - h), (x + w, y + h - 7.0), (x + w - 7.0, y + h), (x - w, y + h), (x - w, y - h + 7.0)];
        self.fill(&b, hex(0x020a10), 0.92 * a, Blend::Normal);
        for i in 0..6 {
            self.path(&[b[i], b[(i + 1) % 6]], 1.6, l.a, a, Blend::Normal);
        }
        self.words(Face::Display, text, size, (x, y), (1.0, 1.0), 0.0, WHITE, a);
    }

    /// The `i`th medal, `r` from its middle to its points.
    fn medal(&mut self, i: usize, at: P2, r: f32, o: Look) {
        let s = self.s;
        self.piece(&s.medals[i], self.icons.get(i).copied().flatten(), at, r, o);
    }

    fn piece(&mut self, m: &Medal, icon: Option<Icon>, (x, y): P2, r: f32, o: Look) {
        let (a, l, sx) = (o.a, o.el.unwrap_or_else(|| tone(m)), o.turn.abs().max(0.04));
        if a <= 0.01 || r < 1.0 {
            return;
        }
        let lit = 1.0 - o.dull;
        if !o.bare {
            self.dot((x, y), r * 2.1, l.a, a * o.glow * 0.55 * lit);
            self.fill(&hexagon(x, y, r, sx), if o.dull > 0.0 { DULL } else { PLATE }, a, Blend::Normal);
            self.fill(&hexagon(x, y, r * 0.94, sx), l.a, 0.16 * a * lit, Blend::Normal);
        }
        match icon {
            Some(icon) => self.icon(icon, (x, y), r, sx, a, o),
            // Drawn at one size, so a growing one doesn't fill the atlas.
            None => {
                let (glyph, k) = if m.curse { ("skull", r * 1.25 / 100.0) } else { ("auto_awesome", r * 0.9 / 100.0) };
                let glyph = crate::widgets::cy::glyph(glyph).to_string();
                self.words(Face::Icons, &glyph, 100.0, (x, y + r * 0.04), (k * sx, k), 0.0, if o.dull > 0.0 { STONE } else { l.b }, a);
            }
        }
        if !o.bare {
            let (c, inner) = if o.dull > 0.0 { (STONE, STONE) } else { (l.a, l.b) };
            self.rim((x, y), r, sx, r * 0.16, c, 0.35 * a, Blend::Normal);
            self.rim((x, y), r, sx, r * 0.07, c, a, Blend::Normal);
            self.rim((x, y), r * 0.86, sx, (r * 0.022).max(0.8), inner, 0.75 * a, Blend::Normal);
            let (p, q) = (hexagon(x, y, r * 1.12, sx), hexagon(x, y, r * 1.2, sx));
            for i in 0..6 {
                self.path(&[p[i], q[i]], r * 0.05, c, a, Blend::Normal);
            }
        }
        if o.crack > 0.0 {
            for i in 0..4 {
                let (sin, cos) = (rnd(6, i, 0) * TAU).sin_cos();
                let pts: Vec<P2> = (0..=5u32)
                    .map(|j| {
                        let k = j as f32 / 5.0 * o.crack * r * 0.92;
                        let w = if j > 0 { (rnd(6, i, j + 2) - 0.5) * r * 0.34 } else { 0.0 };
                        (x + (cos * k - sin * w) * sx, y + sin * k + cos * w)
                    })
                    .collect();
                self.path(&pts, r * 0.11, hex(0x140004), 0.8 * a, Blend::Normal);
                self.path(&pts, r * 0.05, BAD.a, a * if o.dull > 0.0 { 0.2 } else { 1.0 }, Blend::Normal);
            }
        }
        self.fill(&hexagon(x, y, r, sx), WHITE, o.white * a, Blend::Light);
    }

    /// Its icon, inside the rim: turning grey as it dulls.
    fn icon(&mut self, icon: Icon, (x, y): P2, r: f32, sx: f32, a: f32, o: Look) {
        let s = r * 0.71;
        let (w, h) = if icon.aspect >= 1.0 { (s, s / icon.aspect) } else { (s * icon.aspect, s) };
        let quad = [(-w, -h), (w, -h), (w, h), (-w, h)];
        let pts = if o.bare { quad.to_vec() } else { ace::within(&quad, &hexagon(0.0, 0.0, r * 0.86, 1.0)) };
        if pts.len() < 3 {
            return;
        }
        let dark = 1.0 - 0.5 * o.dull;
        for (tex, a) in [(icon.color, a), (icon.grey, a * o.dull)] {
            if a > 0.003 {
                let verts = pts.iter().map(|&(px, py)| {
                    let p = self.on((x + px * sx, y + py));
                    (self.d.cam.clip_screen(p.0, p.1), [0.5 + px / w / 2.0, 0.5 + py / h / 2.0])
                });
                self.d.items.push(DrawItem::Poly { verts: verts.collect(), tex: Some(tex), tint: [dark, dark, dark, a.min(1.0)], blend: Blend::Normal });
            }
        }
    }

    /// A hexagon opening out from a medal.
    fn pulse(&mut self, t: f32, at: P2, r: f32, l: Lights) {
        if t <= 0.0 || t >= 460.0 {
            return;
        }
        let (k, a) = (out_cubic(seg(t, 0.0, 460.0)), 1.0 - seg(t, 60.0, 460.0));
        for (grow, w, c, a) in [(1.5, 4.0 * (1.0 - k) + 0.6, l.a, a), (0.9, 1.4, l.b, a * 0.7)] {
            let r = r * (1.0 + grow * k);
            self.rim(at, r, 1.0, w * 3.0, c, a * 0.35, Blend::Light);
            self.rim(at, r, 1.0, w, c, a, Blend::Normal);
        }
    }

    /// The middle of `p`'s LP plate, and the spot beside it.
    fn plate(&self, p: usize) -> P2 {
        let [x0, y0, x1, y1] = self.plates[p];
        ((x0 + x1) / 2.0, (y0 + y1) / 2.0)
    }

    fn beside(&self, p: usize) -> P2 {
        beside(self.plates[p], p)
    }

    /// The usual way one shows: from its owner's plate, a full turn on the
    /// way, ringing as it stops; home from `hold` to `down`. Returns where
    /// it is.
    fn call(&mut self, t: f32, hold: f32, down: f32) -> P2 {
        const UP: f32 = 300.0;
        const R: f32 = 56.0;
        let m = &self.s.medals[0];
        let (p, l) = (m.owner, tone(m));
        let (a, to) = (self.plate(p), (self.mid, MID[p]));
        let high = if p == HUMAN { -60.0 } else { 40.0 };
        let (e, b) = (out_cubic(seg(t, 0.0, UP)), in_out(seg(t, hold, down)));
        let k = e * (1.0 - b);
        let at = (lerp(a.0, to.0, k), lerp(a.1, to.1, k) + (e * PI).sin() * high * (1.0 - b));
        let r = R * (0.3 + 0.7 * k) * (1.0 + 0.16 * env(t, UP - 40.0, UP + 20.0, UP + 40.0, UP + 200.0));
        if e < 1.0 {
            for i in 1..7 {
                let q = (e - i as f32 * 0.05).max(0.0);
                let i = i as f32;
                self.dot((lerp(a.0, to.0, q), lerp(a.1, to.1, q) + (q * PI).sin() * high), r * 0.7 * (1.0 - i / 8.0), l.a, 0.4 * (1.0 - i / 7.0));
            }
        }
        let cursed = m.cursed;
        self.medal(0, at, r, Look {
            a: seg(t, 0.0, 60.0) * (1.0 - seg(t, down - 60.0, down)),
            turn: (e * TAU).cos(),
            white: 0.9 * env(t, UP - 30.0, UP + 10.0, UP + 20.0, UP + 220.0),
            crack: if cursed { seg(t, 260.0, 420.0) } else { 0.0 },
            ..LOOK
        });
        self.pulse(t - UP, at, r, l);
        self.name((at.0, at.1 + r + 24.0), env(t, UP, UP + 80.0, hold - 40.0, hold + 60.0));
        at
    }

    fn name(&mut self, at: P2, a: f32) {
        let m = &self.s.medals[0];
        self.tag(&m.name.to_uppercase(), at, tone(m), a, 13.0);
    }

    /// Its number in the chain, on its shoulder.
    fn number(&mut self, link: usize, at: P2, a: f32) {
        if link > 1 {
            let l = tone(&self.s.medals[0]);
            self.tag(&link.to_string(), (at.0 + 52.0, at.1 - 44.0), l, a, 20.0);
        }
    }

    /// The same, on a small medal's.
    fn numbered(&mut self, link: usize, at: P2, r: f32, l: Lights, a: f32) {
        if link > 1 {
            self.tag(&link.to_string(), (at.0 + r * 0.95, at.1 - r * 0.8), l, a, 14.0);
        }
    }

    /// Lines of data from a medal at `from` to its targets, `k` of the way
    /// there.
    fn data(&mut self, from: P2, targets: &[CardRef], k: f32, a: f32, t: f32) {
        if k <= 0.0 || a <= 0.003 {
            return;
        }
        let l = tone(&self.s.medals[0]);
        for &r in targets {
            let (x, y) = cast::spot(r);
            let to = self.d.px(v3(x, y, 0.05));
            let to = (to.0 / self.d.k, to.1 / self.d.k);
            let bend = (lerp(from.0, to.0, 0.5), from.1);
            let l1 = (bend.0 - from.0).abs();
            let l2 = ((to.0 - bend.0).powi(2) + (to.1 - bend.1).powi(2)).sqrt();
            let len = (l1 + l2).max(1.0);
            let on = |q: f32| {
                let d = q * len;
                if d < l1 { (lerp(from.0, bend.0, d / l1), from.1) } else { (lerp(bend.0, to.0, (d - l1) / l2.max(1.0)), lerp(bend.1, to.1, (d - l1) / l2.max(1.0))) }
            };
            let mut pts = vec![from];
            if k * len > l1 {
                pts.push(bend);
            }
            pts.push(on(k));
            for p in pts.windows(2) {
                self.path(p, 5.0, NIGHT, a * 0.5, Blend::Normal);
                self.path(p, 8.0, l.a, a * 0.3, Blend::Light);
                self.path(p, 2.4, l.a, a, Blend::Normal);
            }
            for i in 0..4 {
                let q = (i as f32 / 4.0 + t / 700.0).fract();
                if q < k {
                    self.dot(on(q), 10.0, l.c, a);
                }
            }
            self.dot(on(k), 18.0, l.a, a);
        }
    }

    /// Hexagon brackets closing on its targets.
    fn locked(&mut self, targets: &[CardRef], t: f32, a: f32) {
        if t < 0.0 || a <= 0.003 {
            return;
        }
        let l = tone(&self.s.medals[0]);
        let k = out_cubic(seg(t, 0.0, 200.0));
        for &r in targets {
            let (x, y) = cast::spot(r);
            let (x, y) = ((x - FIELD_X) * PX, y * PX);
            self.d.trace(x, y, lerp(130.0, 78.0, k), PI / 6.0, 1.0, NIGHT, 6.0, a * 0.5);
            self.d.trace(x, y, lerp(130.0, 78.0, k), PI / 6.0, 1.0, l.a, 2.8, a);
            self.d.trace(x, y, lerp(150.0, 88.0, k), PI / 6.0 + (1.0 - k) * 0.8, 1.0, l.b, 1.2, a * 0.6);
        }
    }

    fn rise(&mut self, t: f32, link: usize, targets: &[CardRef]) {
        if targets.is_empty() {
            let at = self.call(t, 700.0, 920.0);
            self.number(link, at, env(t, 320.0, 380.0, 660.0, 760.0));
            return;
        }
        let from = (self.mid, MID[self.s.medals[0].owner]);
        self.data(from, targets, seg(t, 340.0, 600.0), 1.0 - seg(t, 900.0, 1050.0), t);
        self.locked(targets, t - self.s.locks_on(), 1.0 - seg(t, 1000.0, 1200.0));
        let at = self.call(t, 900.0, 1120.0);
        self.number(link, at, env(t, 320.0, 380.0, 860.0, 960.0));
    }

    fn dock(&mut self, t: f32, link: usize) {
        let m = &self.s.medals[0];
        let (at, l, cursed) = (self.beside(m.owner), tone(m), m.cursed);
        let k = out_back(seg(t, 0.0, 170.0)) * (1.0 - in_cubic(seg(t, 460.0, 590.0)));
        self.medal(0, at, 34.0 * k, Look { white: 0.8 * env(t, 120.0, 150.0, 160.0, 320.0), crack: f32::from(cursed), ..LOOK });
        self.pulse(t - 140.0, at, 34.0, l);
        self.numbered(link, at, 34.0, l, env(t, 150.0, 200.0, 440.0, 520.0));
    }

    fn brand(&mut self, t: f32, link: usize) {
        let m = &self.s.medals[0];
        let (y, l) = (HALF[m.owner], tone(m));
        let on_mat = |x: f32, y: f32, z: f32| v3(FIELD_X + x / PX, y / PX, z / PX);
        // The icon burnt into the mat.
        let a = env(t, 420.0, 560.0, 760.0, 1200.0);
        match self.icons.first().copied().flatten() {
            Some(icon) if a > 0.003 => {
                let (w, h) = if icon.aspect >= 1.0 { (105.0, 105.0 / icon.aspect) } else { (105.0 * icon.aspect, 105.0) };
                let q = [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)].map(|(u, v)| (on_mat(u * w, y + v * h, 2.0), (0.5 + u / 2.0, 0.5 + v / 2.0)));
                self.d.items.push(DrawItem::Quad { corners: q, tex: icon.color, alpha: a });
            }
            _ => {}
        }
        let mid = self.d.px(on_mat(0.0, y, 0.0));
        self.d.dot(mid, 330.0 * env(t, 520.0, 570.0, 600.0, 900.0), l.a, 0.8);
        let mid = (mid.0 / self.d.k, mid.1 / self.d.k);
        if t >= 560.0 {
            // It lifts off as light.
            let (k, a) = (out_cubic(seg(t, 600.0, 1100.0)), env(t, 600.0, 720.0, 1050.0, 1400.0));
            for i in 0..6 {
                let (s, c) = (PI / 6.0 + i as f32 / 3.0 * PI - FRAC_PI_2).sin_cos();
                let p = self.d.px(on_mat(c * 190.0, y + s * 190.0, 2.0));
                self.d.line(p, (p.0, p.1 - 150.0 * k * self.d.k), 3.0, l.a, 0.5 * a);
            }
            self.d.motes(FIELD_X, y / PX, l, a, t);
            self.medal(0, (mid.0, mid.1 - 90.0 * k), 74.0, Look { a, bare: true, ..LOOK });
        }
        self.name((mid.0, mid.1 + 118.0), env(t, 600.0, 700.0, 1080.0, 1200.0));
        self.number(link, (mid.0 + 30.0, mid.1 - 30.0), env(t, 320.0, 380.0, 1000.0, 1200.0));
    }

    /// A curse, down on the one it is against.
    fn slammed(&mut self, t: f32, link: usize, targets: &[CardRef]) {
        let from = self.s.medals[0].owner;
        let (p, down) = (self.plate(from), (self.mid, MID[1 - from]));
        let high = (self.mid + 184.0, if from == HUMAN { 520.0 } else { 150.0 });
        self.data(down, targets, seg(t, 480.0, 740.0), 1.0 - seg(t, 1000.0, 1150.0), t);
        self.locked(targets, t - self.s.locks_on(), 1.0 - seg(t, 1150.0, 1350.0));
        let (up, e) = (out_cubic(seg(t, 0.0, 200.0)), in_cubic(seg(t, 160.0, 380.0)));
        let at = (lerp(lerp(p.0, high.0, up), down.0, e), lerp(lerp(p.1, high.1, up), down.1, e));
        self.medal(0, at, lerp(74.0, 60.0, e) * (1.0 + 0.2 * env(t, 370.0, 390.0, 400.0, 520.0)), Look {
            a: seg(t, 0.0, 60.0) * (1.0 - seg(t, 980.0, 1180.0)),
            glow: 1.0,
            turn: (up * TAU).cos(),
            crack: seg(t, 380.0, 480.0),
            white: env(t, 370.0, 385.0, 395.0, 560.0),
            ..LOOK
        });
        self.name((down.0, down.1 + 88.0), env(t, 420.0, 500.0, 900.0, 1000.0));
        self.number(link, at, env(t, 420.0, 500.0, 900.0, 1000.0));
    }

    fn seep(&mut self, t: f32, link: usize) {
        let (x, y) = self.beside(1 - self.s.medals[0].owner);
        let shiver = (t / 60.0).sin() * 2.0 * env(t, 0.0, 380.0, 560.0, 1050.0);
        self.medal(0, (x + shiver, y), 40.0, Look { a: env(t, 160.0, 420.0, 640.0, 960.0), glow: 1.0, crack: 1.0, ..LOOK });
        self.numbered(link, (x + shiver, y), 40.0, BAD, env(t, 300.0, 420.0, 640.0, 860.0));
    }

    /// How far apart `n` medals of radius `r` in a row about the field's
    /// middle are, all on the screen.
    fn apart(&self, n: usize, r: f32) -> f32 {
        let half = self.d.cam.width / self.d.k - self.mid - r * 1.2 - 8.0;
        104f32.min(2.0 * half / (n.max(2) - 1) as f32)
    }

    fn row(&mut self, t: f32, links: &[usize], more: usize) {
        let s = self.s;
        let p = s.medals[0].owner;
        let (n, from, y) = (s.medals.len(), self.plate(p), MID[p]);
        let apart = self.apart(n, 32.0);
        let (r, home) = (42.0 * (apart / 104.0).max(0.62), s.row_home());
        for i in 0..n {
            let late = i as f32;
            let e = out_back(seg(t, late * 45.0, late * 45.0 + 300.0));
            let k = e * (1.0 - in_cubic(seg(t, home + late * 40.0, home + 250.0 + late * 40.0)));
            let h = 420.0 + late * s.row_gap();
            let to = self.mid + (late - (n - 1) as f32 / 2.0) * apart;
            let on = env(t, h, h + 40.0, h + 90.0, h + 260.0);
            let (x, y) = (lerp(from.0, to, k), lerp(from.1, y, k));
            self.medal(i, (x, y - 16.0 * on), r * (0.3 + 0.7 * k) * (1.0 + 0.14 * on), Look {
                a: seg(t, late * 45.0, late * 45.0 + 50.0) * (1.0 - seg(t, home + 210.0 + late * 40.0, home + 250.0 + late * 40.0)),
                white: 0.7 * on,
                glow: 0.3 + 0.9 * on,
                crack: f32::from(s.medals[i].cursed),
                ..LOOK
            });
            self.pulse(t - h, (x, y - 16.0), r, tone(&s.medals[i]));
            // Numbered once there is a chain of them.
            if links.iter().any(|&l| l > 1) && links[i] > 0 {
                self.tag(&links[i].to_string(), (x, y + r + 14.0), tone(&s.medals[i]), env(t, h, h + 60.0, home - 60.0, home + 20.0), 12.0);
            }
        }
        self.left_out(more, (self.mid, y + r + 44.0), owner(p), env(t, 420.0, 500.0, home, home + 150.0));
    }

    fn left_out(&mut self, more: usize, at: P2, l: Lights, a: f32) {
        if more > 0 {
            self.tag(&format!("+{more} MORE"), at, l, a, 13.0);
        }
    }

    fn stone(&mut self, t: f32) {
        let at = self.beside(self.s.medals[0].owner);
        let (k, up, f) = (out_back(seg(t, 0.0, 180.0)), seg(t, 420.0, 640.0), in_cubic(seg(t, 860.0, 1150.0)));
        let (x, y, r, a) = (at.0, at.1 + 130.0 * f, 44.0 * k, 1.0 - f);
        self.medal(0, (x, y), r, Look { a, ..LOOK });
        // Grey up to here, from its foot.
        let line = at.1 + 60.0 - 125.0 * up;
        let n = self.d.items.len();
        self.medal(0, (x, y), r, Look { a, dull: 1.0, ..LOOK });
        let grey = self.d.items.split_off(n);
        let top = self.d.cam.clip_screen(0.0, line * self.d.k)[1];
        self.d.items.extend(grey.into_iter().filter_map(|i| below(i, top)));
        if up > 0.0 && up < 1.0 {
            self.path(&[(x - 44.0, line), (x + 44.0, line)], 2.0, WHITE, 0.8, Blend::Light);
        }
        let long = 38.0 * out_cubic(seg(t, 640.0, 720.0));
        for i in 0..3 {
            let (s, c) = (i as f32 * 2.2 + 0.5).sin_cos();
            if long > 0.0 {
                self.path(&[(x, y - 6.0), (x + c * long, y - 6.0 + s * long)], 3.0, [0.0; 3], 0.8 * a, Blend::Normal);
            }
        }
    }

    fn roll_call(&mut self, t: f32) {
        let s = self.s;
        // The far side of the circle first.
        let mut all: Vec<(f32, usize, P2, f32, f32)> = Vec::new();
        for (p, wait) in [(HUMAN, 0.0), (1 - HUMAN, 90.0)] {
            let mine: Vec<usize> = (0..s.medals.len()).filter(|&i| s.medals[i].owner == p).collect();
            let small = (7.0 / mine.len().max(1) as f32).clamp(0.6, 1.0);
            for (n, &i) in mine.iter().enumerate() {
                let (from, late) = (wait + n as f32 * 70.0, 1500.0 + n as f32 * 50.0 + if s.medals[i].curse { 260.0 } else { 0.0 });
                let k = out_cubic(seg(t, from, from + 520.0)) * (1.0 - in_out(seg(t, late, late + 350.0)));
                let (sin, cos) = (n as f32 / mine.len() as f32 * TAU + t / 620.0).sin_cos();
                let at = v3(FIELD_X + cos * 260.0 / PX, (HALF[p] + sin * 74.0) / PX, 34.0 / PX);
                let (o, x) = (self.d.px(at), self.d.px(at + v3(1.0, 0.0, 0.0)));
                // Nearer is bigger.
                let size = (x.0 - o.0) / self.d.k / PX;
                let (o, home) = ((o.0 / self.d.k, o.1 / self.d.k), self.plate(p));
                let a = seg(t, from, from + 60.0) * (1.0 - seg(t, late + 300.0, late + 350.0));
                all.push((sin, i, (lerp(home.0, o.0, k), lerp(home.1, o.1, k)), 38.0 * small * size * (0.3 + 0.7 * k), a));
            }
        }
        all.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (_, i, at, r, a) in all {
            self.medal(i, at, r, Look { a, crack: f32::from(s.medals[i].cursed), ..LOOK });
        }
    }

    /// A chain from `a` to `b`, paid out to `k`: links face on and edge on
    /// in turn, `s` big.
    fn chain(&mut self, a: P2, b: P2, k: f32, al: f32, s: f32, sag: f32) {
        if k <= 0.0 || al <= 0.003 {
            return;
        }
        let len = ((b.0 - a.0).powi(2) + (b.1 - a.1).powi(2)).sqrt();
        let n = ((len / (s * 1.45)).round() as usize).max(2);
        let on = |q: f32| (lerp(a.0, b.0, q), lerp(a.1, b.1, q) + (q * PI).sin() * sag);
        for odd in [0, 1] {
            for i in (odd..n).step_by(2).take_while(|&i| (i as f32) < n as f32 * k) {
                let q = (i as f32 + 0.5) / n as f32;
                let ((x, y), p, r) = (on(q), on(q - 0.01), on(q + 0.01));
                let (dx, dy) = (r.0 - p.0, r.1 - p.1);
                let l = (dx * dx + dy * dy).sqrt().max(1e-3);
                let (ux, uy) = (dx / l, dy / l);
                for (c, w) in [(hex(0x12060a), 0.75), (hex(0x8e97a8), 0.42), (hex(0xe6ebf5), 0.12)] {
                    if odd == 1 {
                        let e = s * 0.85;
                        self.path(&[(x - ux * e, y - uy * e), (x + ux * e, y + uy * e)], s * w, c, al, Blend::Normal);
                    } else {
                        let ring: Vec<P2> = (0..=12)
                            .map(|j| {
                                let (sn, co) = (j as f32 / 6.0 * PI).sin_cos();
                                let (u, v) = (co * s, sn * s * 0.58);
                                (x + ux * u - uy * v, y + uy * u + ux * v)
                            })
                            .collect();
                        self.path(&ring, s * w, c, al, Blend::Normal);
                    }
                }
            }
        }
    }

    /// A padlock `s` big, closing (0..1).
    fn padlock(&mut self, (x, y): P2, s: f32, close: f32, a: f32) {
        if a <= 0.003 {
            return;
        }
        let up = (1.0 - close) * s * 0.7;
        let mut hoop = vec![(x - s * 0.5, y - up)];
        hoop.extend((0..=10).map(|i| {
            let (sn, co) = (PI + i as f32 / 10.0 * PI).sin_cos();
            (x + co * s * 0.5, y - s * 0.75 - up + sn * s * 0.5)
        }));
        hoop.push((x + s * 0.5, if close < 1.0 { y - s * 0.5 - up } else { y }));
        for (c, w) in [(hex(0x12060a), 0.52), (hex(0xaeb7c8), 0.28)] {
            self.path(&hoop, s * w, c, a, Blend::Normal);
        }
        let rect = |g: f32| [(x - s * 0.9 - g, y - s * 0.3 - g), (x + s * 0.9 + g, y - s * 0.3 - g), (x + s * 0.9 + g, y + s * 1.15 + g), (x - s * 0.9 - g, y + s * 1.15 + g)];
        self.fill(&rect(s * 0.07), BAD.a, a, Blend::Normal);
        self.fill(&rect(-s * 0.07), hex(0x4a0612), a, Blend::Normal);
        let hole: Vec<P2> = (0..12).map(|i| (i as f32 / 6.0 * PI).sin_cos()).map(|(sn, co)| (x + co * s * 0.2, y + s * 0.3 + sn * s * 0.2)).collect();
        self.fill(&hole, hex(0xffd0d6), a, Blend::Normal);
        let (w, t) = (s * 0.08, y + s * 0.3);
        self.fill(&[(x - w, t), (x + w, t), (x + w, t + s * 0.46), (x - w, t + s * 0.46)], hex(0xffd0d6), a, Blend::Normal);
    }

    /// Two chains drawn tight round the foot of a medal, and the lock: its
    /// icon stays in sight. `u`: ms since they came.
    fn bound(&mut self, (x, y): P2, r: f32, u: f32, a: f32) {
        if u <= 0.0 {
            return;
        }
        let (k, foot) = (out_cubic(seg(u, 0.0, 110.0)), (x, y + r * 0.72));
        for side in [-1.0, 1.0] {
            self.chain((x + side * r * 1.02, y - r * 0.3), foot, k, a, r * 0.15, r * 0.12);
        }
        let size = r * 0.27 * lerp(1.8, 1.0, in_cubic(seg(u, 60.0, 150.0)));
        self.padlock(foot, size, seg(u, 130.0, 170.0), a * seg(u, 60.0, 90.0));
    }

    /// Words slammed down in a box.
    fn slam(&mut self, text: &str, at: P2, a: f32, k: f32) {
        self.slam_sized(text, at, a, k, 28.0);
    }

    fn slam_sized(&mut self, text: &str, (x, y): P2, a: f32, k: f32, size: f32) {
        if a <= 0.003 {
            return;
        }
        const SIZE: f32 = 28.0;
        const TURN: f32 = -0.16;
        let z = lerp(3.2, 1.0, k) * size / SIZE;
        let (w, h) = (self.width(text, SIZE) / 2.0 + 18.0, SIZE * 0.95);
        let (sin, cos) = TURN.sin_cos();
        let rect = |g: f32| [(-w - g, -h - g), (w + g, -h - g), (w + g, h + g), (-w - g, h + g)].map(|(u, v)| (x + (u * cos - v * sin) * z, y + (u * sin + v * cos) * z));
        self.fill(&rect(2.0), BAD.a, a, Blend::Normal);
        self.fill(&rect(-2.0), hex(0x0a0208), a, Blend::Normal);
        self.words(Face::Display, text, SIZE, (x, y), (z, z), TURN, WHITE, a);
    }

    /// Relic Seal: the human's sigils come out, the skull slams down over
    /// them, and its chains take them.
    fn sealed(&mut self, t: f32, taken: &[usize], count: usize, every: bool, more: usize) {
        const SLAM: f32 = SigilCue::SLAM;
        let s = self.s;
        let (n, (last, go)) = (s.medals.len(), s.sealed());
        let skull = (self.mid, 232.0);
        let rows = if n > 9 { 2 } else { 1 };
        let per = n.div_ceil(rows);
        let r0 = if rows == 1 { 43.0 } else { 38.0 };
        let apart = self.apart(per, r0);
        let spot = |i: usize| {
            let (row, col) = (i / per, i % per);
            let len = if row + 1 == rows { n - row * per } else { per };
            (self.mid + (col as f32 - (len - 1) as f32 / 2.0) * apart, if rows == 1 { 500.0 } else { 462.0 + row as f32 * 110.0 })
        };
        let spots: Vec<P2> = (0..n).map(spot).collect();
        let nth = |i: usize| taken.iter().position(|&x| x == i);
        let off = in_cubic(seg(t, go, go + 200.0));
        for (j, &i) in taken.iter().enumerate() {
            let h = s.lock(j);
            let (x, y) = spots[i];
            self.chain(skull, (x, lerp(y - 44.0, 232.0, off)), out_cubic(seg(t, h - 150.0, h)), 1.0 - seg(t, go + 80.0, go + 220.0), 9.0, 26.0 * (1.0 - seg(t, h, h + 120.0)));
        }
        // The light running along them, choosing.
        let run = (!every && t > 900.0 && t < 1330.0).then(|| ((t - 900.0) / 31.0) as usize % n.max(1));
        let from = self.plate(HUMAN);
        for i in 0..n {
            let late = i as f32 * 40f32.min(360.0 / n as f32);
            let e = out_back(seg(t, late, late + 320.0));
            let shown = seg(t, late, late + 60.0);
            let to = spots[i];
            let crack = f32::from(s.medals[i].cursed);
            if let Some(j) = nth(i) {
                let h = s.lock(j);
                let drop = go + j as f32 * 25.0;
                let fall = in_cubic(seg(t, drop, drop + 460.0));
                let jolt = 12.0 * env(t, h - 10.0, h + 30.0, h + 60.0, h + 260.0) * ((t - h) / 22.0).cos();
                let at = (lerp(from.0, to.0, e), lerp(from.1, to.1, e) + jolt + 420.0 * fall);
                let (r, a) = (r0 * (0.3 + 0.7 * e), shown * (1.0 - seg(fall, 0.85, 1.0)));
                self.medal(i, at, r, Look { a, dull: if t > h { 0.6 } else { 0.0 }, white: env(t, h - 30.0, h, h + 20.0, h + 220.0), glow: 1.0, crack, ..LOOK });
                self.bound(at, r, t - h, a);
                let (x, y) = self.on(at);
                self.d.burst((t - h - 130.0) / 1000.0, &Burst { at: (x, y), n: 16, speed: 260.0, dir: 0.0, spread: TAU, life: 0.4, size: 2.4, fall: 0.0, streaks: true, seed: 60 + i as u32 }, &[hex(0xffd0a0), BAD.a]);
            } else {
                let home = in_out(seg(t, last + 520.0, last + 860.0));
                let k = e * (1.0 - home);
                let at = (lerp(from.0, to.0, k), lerp(from.1, to.1, k));
                self.medal(i, at, r0 * (0.3 + 0.7 * k), Look { a: shown * (1.0 - seg(home, 0.9, 1.0)), glow: 0.6 + 0.6 * env(t, last + 200.0, last + 300.0, last + 500.0, last + 700.0), crack, ..LOOK });
            }
            if run == Some(i) {
                self.dot(to, 90.0, BAD.a, 0.9);
                self.rim(to, r0 * 1.2, 1.0, 4.0, BAD.a, 1.0, Blend::Normal);
            }
        }
        // The curse, out from behind the opponent's LP.
        let curse = Medal { owner: 1 - HUMAN, curse: true, ..Medal::default() };
        let p = self.plate(1 - HUMAN);
        let (e, d) = (out_cubic(seg(t, SLAM - 480.0, SLAM - 200.0)), in_cubic(seg(t, SLAM - 170.0, SLAM)));
        let at = (lerp(p.0, skull.0, e), lerp(lerp(p.1, skull.1 - 90.0, e), skull.1, d));
        self.piece(&curse, None, at, 78.0 * (0.4 + 0.6 * e) * (1.0 + 0.4 * e * (1.0 - d)), Look {
            a: seg(t, SLAM - 480.0, SLAM - 420.0) * (1.0 - seg(t, go + 150.0, go + 420.0)),
            turn: (e * TAU).cos(),
            crack: seg(t, SLAM, SLAM + 100.0),
            white: env(t, SLAM - 10.0, SLAM, SLAM + 10.0, SLAM + 180.0),
            glow: 1.2,
            ..LOOK
        });
        self.pulse(t - SLAM, skull, 100.0, BAD);
        self.pulse(t - SLAM - 80.0, skull, 100.0, BAD);
        let bottom = spots.last().map_or(500.0, |p| p.1);
        self.left_out(more, (self.mid, bottom + r0 + 40.0), YOU, env(t, 420.0, 520.0, go - 60.0, go + 60.0));
        let text = if every { "ALL SEALED".to_string() } else { format!("{count} SEALED") };
        self.slam(&text, (self.mid, 372.0), env(t, last + 270.0, last + 320.0, go - 60.0, go + 60.0), in_cubic(seg(t, last + 250.0, last + 350.0)));
    }
}

/// What of a flat polygon on the screen is below `top` (in clip space).
fn below(item: DrawItem, top: f32) -> Option<DrawItem> {
    let DrawItem::Poly { verts, tex, tint, blend } = item else { return Some(item) };
    let mut out = Vec::with_capacity(verts.len() + 1);
    for (i, a) in verts.iter().enumerate() {
        let b = &verts[(i + 1) % verts.len()];
        let (u, v) = (top - a.0[1], top - b.0[1]);
        if u >= 0.0 {
            out.push(*a);
        }
        if u * v < 0.0 {
            let k = u / (u - v);
            out.push((std::array::from_fn(|j| lerp(a.0[j], b.0[j], k)), std::array::from_fn(|j| lerp(a.1[j], b.1[j], k))));
        }
    }
    (out.len() > 2).then_some(DrawItem::Poly { verts: out, tex, tint, blend })
}

#[cfg(test)]
mod tests {
    use super::*;

    pub(super) fn all() -> Vec<SigilCue> {
        let medal = |owner, curse| Medal { name: "Typhoon".into(), owner, curse, ..Medal::default() };
        let at = vec![CardRef::spell_trap(1, 2)];
        let one = |show, curse| SigilCue { show, medals: vec![medal(usize::from(curse), curse)] };
        let many = |show, n: usize| SigilCue { show, medals: (0..n).map(|i| medal(i % 2, false)).collect() };
        vec![
            one(SigilShow::Rise { link: 2, targets: vec![] }, false),
            one(SigilShow::Rise { link: 1, targets: at.clone() }, false),
            one(SigilShow::Dock { link: 2, when: 0 }, false),
            one(SigilShow::Brand { link: 0 }, false),
            one(SigilShow::Crack { link: 0, targets: at }, true),
            one(SigilShow::Seep { link: 2, when: 0 }, true),
            one(SigilShow::Stone, false),
            one(SigilShow::Shut, false),
            many(SigilShow::Row { links: (1..=15).collect(), when: 0, more: 3 }, 12),
            many(SigilShow::RollCall, 24),
            many(SigilShow::Sealed { taken: vec![0, 2, 5], count: 3, every: false, more: 0 }, 7),
            many(SigilShow::Sealed { taken: (0..18).collect(), count: 40, every: true, more: 22 }, 18),
        ]
    }

    /// `Font::sync` gives the glyphs' texture to what is off a texture's
    /// middle: a hard-edged line must not be.
    #[test]
    fn a_hard_edged_stroke_is_not_taken_for_text() {
        let cam = Camera::new(1280.0, 800.0);
        let t = Textures::fake();
        let mut d = Draw { cam: &cam, t: &t, dot: TexId::fake(99), k: 1.0, tokens: &[], items: Vec::new() };
        d.stroke(&Stroke { pts: &[(0.0, 0.0), (50.0, 0.0), (90.0, 40.0)], w: &|_| 3.0, c: WHITE, a: 1.0, soft: false, blend: Blend::Normal });
        assert_eq!(d.items.len(), 2);
        assert!(d.items.iter().all(|i| matches!(i, DrawItem::Poly { verts, tex: None, .. } if verts.iter().all(|v| v.1 == [0.5; 2]))));
    }

    #[test]
    fn each_comes_and_leaves_nothing_behind() {
        let cam = Camera::new(1280.0, 800.0);
        let t = Textures::fake();
        let dot = TexId::fake(99);
        let plates = [hud::human_plate(800.0, true), hud::opponent_plate(1280.0, true)];
        let icon = Icon { color: TexId::fake(1), grey: TexId::fake(2), aspect: 1.0 };
        let mut font = Font::load().unwrap();
        for s in all() {
            let icons = vec![Some(icon).filter(|_| !s.medals[0].curse); s.medals.len()];
            let mut seen = |ms: f32| {
                let view = ClashView { playing: Playing::Sigil(s.clone()), ms, lights: [YOU; 2], tokens: Vec::new() };
                let items = [draw(&view, &cam, &t, dot, None, &[]), draw_medals(&s, ms, &cam, &t, dot, &icons, plates, &mut font), edges(&s, ms, &cam, &t, dot)].concat();
                assert!(items.iter().all(|i| !matches!(i, DrawItem::Poly { verts, .. } if verts.iter().any(|v| v.0.iter().any(|x| !x.is_finite())))), "{:?} at {ms}", s.show);
                items.len()
            };
            assert!(seen(s.end() * 0.4) > 5, "{:?}", s.show);
            // (But for the shutters: they stay down.)
            assert!(seen(s.end()) == 0 || s.show == SigilShow::Shut, "{:?} is gone by its end", s.show);
        }
    }
}
