//! Flat and turning sprites drawn onto a clear frame, for gpui to lay over
//! its own elements: the pack opening's cards and their effects. Positions
//! are logical pixels; [`Renderer::render_sprites`] scales them.

use std::collections::HashMap;
use std::f32::consts::PI;

use duel_core::CardId;
use image::RgbaImage;

use super::Renderer;
use super::camera::Camera;
use super::gpu::{Blend, Canvas, DrawItem, Filter, Gpu, TexId};

/// Each card's perspective distance (the mockup's CSS `perspective`).
const PERSPECTIVE: f32 = 900.0;
/// The foil stripes' slant (the mockup's `rotate(24deg)`).
const FOIL_SLANT: f32 = 24.0 * PI / 180.0;

/// A generated texture.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Fx {
    /// A soft white disc: particles, glows.
    Dot,
    /// Foil stripes, one tile wide, repeating.
    Holo,
    Gold,
    Prism,
    /// Light rays fading out from the centre.
    RaysGold,
    RaysPink,
    /// A soft white band, across (a glint).
    Band,
    /// A blue scan line, down (bright at the bottom).
    Scan,
}

/// Where a card is: its centre, size, turn about its upright axis (0
/// shows the back, `PI` the face) and tilt in its plane (radians).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pose {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub turn: f32,
    pub tilt: f32,
}

impl Pose {
    /// The point `(u, v)` of the card (0..1 across and down) on screen, as
    /// if lying flat (no turn).
    pub fn at(&self, u: f32, v: f32) -> (f32, f32) {
        rotate((u - 0.5) * self.w, (v - 0.5) * self.h, self.tilt, (self.x, self.y))
    }

    pub fn moved(self, dx: f32, dy: f32) -> Self {
        Self { x: self.x + dx, y: self.y + dy, ..self }
    }
}

fn rotate(dx: f32, dy: f32, a: f32, (cx, cy): (f32, f32)) -> (f32, f32) {
    let (s, c) = a.sin_cos();
    (cx + dx * c - dy * s, cy + dx * s + dy * c)
}

/// A colour gradient filling a rectangle.
#[derive(Debug, Clone, PartialEq)]
pub enum Grad {
    /// `inner` at `(cx, cy)` (pixels from the rectangle's corner) turning
    /// to `outer` at `rx` across and `ry` down, and beyond.
    Radial { cx: f32, cy: f32, rx: f32, ry: f32, inner: [f32; 4], outer: [f32; 4] },
    /// `bottom` turning to `mid` at `mid_at` of the height, then `top`.
    Vertical { bottom: [f32; 4], mid: [f32; 4], mid_at: f32, top: [f32; 4] },
}

/// One thing to draw, in painter's order.
#[derive(Debug, Clone, PartialEq)]
pub enum Sprite {
    /// A card: the back while `pose.turn` is under a quarter turn, the face
    /// after. `big` draws the full-size art; `hide_below` hides that much
    /// of its height from the bottom (rising out of something). `clip`
    /// (x0, y0, x1, y1) cuts it to a rectangle (a reel's window).
    Card { pose: Pose, face: CardId, big: bool, tint: [f32; 4], blend: Blend, hide_below: f32, clip: Option<[f32; 4]> },
    /// Foil stripes over part of a face-up card: `inset` is left, top,
    /// right, bottom, as fractions of the card. The stripes are `tile`
    /// pixels apart and `phase` tiles along.
    Foil { pose: Pose, inset: [f32; 4], kind: Fx, tile: f32, phase: f32, tint: [f32; 4] },
    /// A rectangle centred on `(x, y)`, turned by `rot`, showing the `uv`
    /// area (u0, v0, u1, v1) of `tex` (none: solid).
    Quad { x: f32, y: f32, w: f32, h: f32, rot: f32, tex: Option<Fx>, uv: [f32; 4], tint: [f32; 4], blend: Blend },
    /// A convex polygon: points x, y, u, v.
    Poly { pts: Vec<[f32; 4]>, tex: Option<Fx>, tint: [f32; 4], blend: Blend },
    /// A straight line.
    Line { a: (f32, f32), b: (f32, f32), width: f32, tint: [f32; 4], blend: Blend },
    /// A gradient over the rectangle x, y, w, h, at `alpha`.
    Gradient { rect: [f32; 4], grad: Grad, alpha: f32 },
}

impl Sprite {
    /// A solid rectangle (x, y, w, h).
    pub fn rect(rect: [f32; 4], tint: [f32; 4], blend: Blend) -> Self {
        let [x, y, w, h] = rect;
        Sprite::Quad { x: x + w / 2.0, y: y + h / 2.0, w, h, rot: 0.0, tex: None, uv: [0.0, 0.0, 1.0, 1.0], tint, blend }
    }

    /// A soft dot of light.
    pub fn dot(x: f32, y: f32, size: f32, tint: [f32; 4]) -> Self {
        Sprite::Quad { x, y, w: size, h: size, rot: 0.0, tex: Some(Fx::Dot), uv: [0.0, 0.0, 1.0, 1.0], tint, blend: Blend::Light }
    }
}

/// A glow `r` pixels wide around the rectangle x, y, w, h (and under it),
/// like CSS `drop-shadow(0 0 r color)` of an opaque card.
pub fn glow(rect: [f32; 4], r: f32, tint: [f32; 4], out: &mut Vec<Sprite>) {
    if r <= 0.5 || tint[3] <= 0.0 {
        return;
    }
    let [x0, y0, w, h] = rect;
    let (x1, y1) = (x0 + w, y0 + h);
    let mut q = |ax: f32, ay: f32, bx: f32, by: f32, uv: [f32; 4]| {
        out.push(Sprite::Quad {
            x: (ax + bx) / 2.0,
            y: (ay + by) / 2.0,
            w: bx - ax,
            h: by - ay,
            rot: 0.0,
            tex: Some(Fx::Dot),
            uv,
            tint,
            blend: Blend::Light,
        });
    };
    // The dot's centre is full strength and its rim clear: corners take its
    // quarters, edges a line through its middle.
    q(x0 - r, y0 - r, x0, y0, [0.0, 0.0, 0.5, 0.5]);
    q(x1, y0 - r, x1 + r, y0, [0.5, 0.0, 1.0, 0.5]);
    q(x0 - r, y1, x0, y1 + r, [0.0, 0.5, 0.5, 1.0]);
    q(x1, y1, x1 + r, y1 + r, [0.5, 0.5, 1.0, 1.0]);
    q(x0, y0 - r, x1, y0, [0.5, 0.0, 0.5, 0.5]);
    q(x0, y1, x1, y1 + r, [0.5, 0.5, 0.5, 1.0]);
    q(x0 - r, y0, x0, y1, [0.0, 0.5, 0.5, 0.5]);
    q(x1, y0, x1 + r, y1, [0.5, 0.5, 1.0, 0.5]);
    q(x0, y0, x1, y1, [0.5, 0.5, 0.5, 0.5]);
}

/// Cut a convex polygon (x, y, u, v points) to the rectangle x0, y0, x1,
/// y1 (Sutherland-Hodgman), interpolating the UVs.
pub fn clip_poly(pts: &[[f32; 4]], rect: [f32; 4]) -> Vec<[f32; 4]> {
    clip_poly_n(pts, rect)
}

/// [`clip_poly`] for points carrying any number of values after x and y,
/// all interpolated.
fn clip_poly_n<const N: usize>(pts: &[[f32; N]], [x0, y0, x1, y1]: [f32; 4]) -> Vec<[f32; N]> {
    let mut poly = pts.to_vec();
    // (axis, limit, keep the side below the limit)
    for (axis, limit, below) in [(0, x0, false), (0, x1, true), (1, y0, false), (1, y1, true)] {
        let inside = |p: &[f32; N]| if below { p[axis] <= limit } else { p[axis] >= limit };
        let mut out = Vec::with_capacity(poly.len() + 2);
        for i in 0..poly.len() {
            let (a, b) = (poly[i], poly[(i + 1) % poly.len()]);
            if inside(&a) {
                out.push(a);
            }
            if inside(&a) != inside(&b) {
                let t = (limit - a[axis]) / (b[axis] - a[axis]);
                out.push(std::array::from_fn(|k| a[k] + (b[k] - a[k]) * t));
            }
        }
        poly = out;
        if poly.is_empty() {
            break;
        }
    }
    poly
}

/// The generated textures, made on first use.
pub struct FxTextures {
    tex: HashMap<Fx, TexId>,
    /// Gradients by their description and size.
    grads: HashMap<String, TexId>,
}

impl FxTextures {
    pub(super) fn new(gpu: &mut Gpu) -> Self {
        let mut tex = HashMap::new();
        tex.insert(Fx::Dot, gpu.upload(&dot_image(), Filter::Smooth));
        for (fx, stops) in [(Fx::Holo, HOLO), (Fx::Gold, GOLD), (Fx::Prism, PRISM)] {
            tex.insert(fx, gpu.upload(&strip_image(stops), Filter::Wrap));
        }
        tex.insert(Fx::RaysGold, gpu.upload(&rays_image(false), Filter::Smooth));
        tex.insert(Fx::RaysPink, gpu.upload(&rays_image(true), Filter::Smooth));
        tex.insert(Fx::Band, gpu.upload(&band_image(), Filter::Crisp));
        tex.insert(Fx::Scan, gpu.upload(&scan_image(), Filter::Crisp));
        Self { tex, grads: HashMap::new() }
    }

    /// The soft white dot of light.
    pub(super) fn dot(&self) -> TexId {
        self.tex[&Fx::Dot]
    }

    fn gradient(&mut self, gpu: &mut Gpu, grad: &Grad, w: f32, h: f32) -> TexId {
        // Gradients are smooth: a small texture, stretched, is enough.
        let (tw, th) = (((w / 8.0) as u32).clamp(8, 320), ((h / 8.0) as u32).clamp(8, 320));
        let key = format!("{grad:?} {tw}x{th}");
        if let Some(&t) = self.grads.get(&key) {
            return t;
        }
        let img = gradient_image(grad, w, h, tw, th);
        let t = gpu.upload(&img, Filter::Crisp);
        self.grads.insert(key, t);
        t
    }
}

type Stops = &'static [(f32, [f32; 4])];
/// The mockup's foil gradients (`packs.css` `.ovl.*`), one tile each.
const HOLO: Stops = &[
    (0.0, [255.0, 0.0, 170.0, 0.0]),
    (0.18, [255.0, 0.0, 170.0, 0.0]),
    (0.30, [255.0, 0.0, 170.0, 0.55]),
    (0.42, [0.0, 255.0, 255.0, 0.55]),
    (0.54, [255.0, 255.0, 0.0, 0.5]),
    (0.66, [140.0, 90.0, 255.0, 0.55]),
    (0.80, [140.0, 90.0, 255.0, 0.0]),
    (1.0, [140.0, 90.0, 255.0, 0.0]),
];
const GOLD: Stops = &[
    (0.0, [250.0, 204.0, 21.0, 0.12]),
    (0.30, [250.0, 204.0, 21.0, 0.12]),
    (0.48, [255.0, 246.0, 194.0, 0.95]),
    (0.58, [250.0, 204.0, 21.0, 0.5]),
    (0.72, [250.0, 204.0, 21.0, 0.12]),
    (1.0, [250.0, 204.0, 21.0, 0.12]),
];
const PRISM: Stops = &[
    (0.0, [255.0, 60.0, 60.0, 0.5]),
    (0.17, [255.0, 210.0, 60.0, 0.5]),
    (0.33, [80.0, 255.0, 120.0, 0.5]),
    (0.50, [40.0, 230.0, 255.0, 0.5]),
    (0.67, [90.0, 110.0, 255.0, 0.5]),
    (0.83, [255.0, 60.0, 220.0, 0.5]),
    (1.0, [255.0, 60.0, 60.0, 0.5]),
];

/// The colour of `stops` at `t` (0..1), mixed with premultiplied alpha as
/// CSS does.
fn stop_at(stops: Stops, t: f32) -> [f32; 4] {
    let i = stops.iter().rposition(|s| s.0 <= t).unwrap_or(0).min(stops.len() - 2);
    let ((t0, a), (t1, b)) = (stops[i], stops[i + 1]);
    let k = ((t - t0) / (t1 - t0).max(1e-6)).clamp(0.0, 1.0);
    let alpha = a[3] + (b[3] - a[3]) * k;
    let rgb = [0, 1, 2].map(|c| {
        let pre = a[c] * a[3] + (b[c] * b[3] - a[c] * a[3]) * k;
        if alpha > 1e-4 { pre / alpha } else { a[c] + (b[c] - a[c]) * k }
    });
    [rgb[0], rgb[1], rgb[2], alpha * 255.0]
}

fn px(c: [f32; 4]) -> image::Rgba<u8> {
    image::Rgba(c.map(|v| v.round().clamp(0.0, 255.0) as u8))
}

fn strip_image(stops: Stops) -> RgbaImage {
    RgbaImage::from_fn(256, 2, |x, _| px(stop_at(stops, (x as f32 + 0.5) / 256.0)))
}

fn dot_image() -> RgbaImage {
    RgbaImage::from_fn(64, 64, |x, y| {
        let (dx, dy) = ((x as f32 + 0.5) / 32.0 - 1.0, (y as f32 + 0.5) / 32.0 - 1.0);
        let r = (dx * dx + dy * dy).sqrt().min(1.0);
        let a = (1.0 - r) * (1.0 - r) * (1.0 + 2.0 * r);
        px([255.0, 255.0, 255.0, a * 255.0])
    })
}

/// Stripes turning round the centre (`repeating-conic-gradient`), fading
/// out with the distance (the mockup's radial mask).
fn rays_image(pink: bool) -> RgbaImage {
    const N: u32 = 256;
    RgbaImage::from_fn(N, N, |x, y| {
        let mut sum = [0.0f32; 4];
        // 3x3 samples a pixel: the stripes' edges stay smooth.
        for sy in 0..3 {
            for sx in 0..3 {
                let fx = (x as f32 + (sx as f32 + 0.5) / 3.0) / (N as f32 / 2.0) - 1.0;
                let fy = (y as f32 + (sy as f32 + 0.5) / 3.0) / (N as f32 / 2.0) - 1.0;
                let deg = (fx.atan2(-fy).to_degrees() + 360.0) % 18.0;
                let c: [f32; 4] = match (pink, deg) {
                    (false, d) if d < 6.0 => [250.0, 204.0, 21.0, 0.55],
                    (true, d) if d < 5.0 => [244.0, 114.0, 182.0, 0.55],
                    (true, d) if d < 9.0 => [25.0, 240.0, 255.0, 0.35],
                    _ => [0.0; 4],
                };
                // Clear from 62% of the corner distance, solid inside 10%.
                let r = (fx * fx + fy * fy).sqrt() / std::f32::consts::SQRT_2;
                let mask = ((0.62 - r) / 0.52).clamp(0.0, 1.0);
                let a = c[3] * mask;
                for k in 0..3 {
                    sum[k] += c[k] * a;
                }
                sum[3] += a;
            }
        }
        let a = sum[3] / 9.0;
        let rgb = if sum[3] > 0.0 { [sum[0] / sum[3], sum[1] / sum[3], sum[2] / sum[3]] } else { [0.0; 3] };
        px([rgb[0], rgb[1], rgb[2], a * 255.0])
    })
}

fn band_image() -> RgbaImage {
    RgbaImage::from_fn(64, 2, |x, _| {
        let t = (x as f32 + 0.5) / 64.0;
        px([255.0, 255.0, 255.0, (1.0 - (t * 2.0 - 1.0).abs()) * 0.9 * 255.0])
    })
}

const SCAN: Stops = &[
    (0.0, [96.0, 165.0, 250.0, 0.0]),
    (0.60, [96.0, 165.0, 250.0, 0.25]),
    (0.92, [200.0, 225.0, 255.0, 0.9]),
    (1.0, [200.0, 225.0, 255.0, 0.0]),
];

fn scan_image() -> RgbaImage {
    RgbaImage::from_fn(2, 64, |_, y| px(stop_at(SCAN, (y as f32 + 0.5) / 64.0)))
}

fn mix(a: [f32; 4], b: [f32; 4], t: f32) -> [f32; 4] {
    [0, 1, 2, 3].map(|i| a[i] + (b[i] - a[i]) * t.clamp(0.0, 1.0))
}

/// `grad` over a `w` x `h` rectangle, as a `tw` x `th` image.
fn gradient_image(grad: &Grad, w: f32, h: f32, tw: u32, th: u32) -> RgbaImage {
    RgbaImage::from_fn(tw, th, |x, y| {
        let (fx, fy) = ((x as f32 + 0.5) / tw as f32 * w, (y as f32 + 0.5) / th as f32 * h);
        let c = match grad {
            Grad::Radial { cx, cy, rx, ry, inner, outer } => {
                let (dx, dy) = ((fx - cx) / rx, (fy - cy) / ry);
                mix(*inner, *outer, (dx * dx + dy * dy).sqrt())
            }
            Grad::Vertical { bottom, mid, mid_at, top } => {
                let up = 1.0 - fy / h;
                if up < *mid_at { mix(*bottom, *mid, up / mid_at) } else { mix(*mid, *top, (up - mid_at) / (1.0 - mid_at)) }
            }
        };
        px([c[0] * 255.0, c[1] * 255.0, c[2] * 255.0, c[3] * 255.0])
    })
}

/// A clip-space vertex for pixel `(x, y)` of a `w` x `h` frame, at depth
/// `depth` (1 = the screen's plane).
fn clip(x: f32, y: f32, w: f32, h: f32, depth: f32) -> [f32; 4] {
    [(x / w * 2.0 - 1.0) * depth, (1.0 - y / h * 2.0) * depth, 0.0, depth]
}

impl Renderer {
    /// Start drawing faces [`Renderer::render_sprites`] will show soon, off
    /// the main thread: `full` ones full size (`big` sprites), `small` ones
    /// field-sized. Until a face is drawn its card shows the next best: the
    /// smaller face, or its back. Whether faces asked for before have
    /// arrived since the last call (a still frame would change).
    pub fn prefetch_faces(&mut self, full: impl IntoIterator<Item = CardId>, small: impl IntoIterator<Item = CardId>) -> bool {
        // The small ones first: they stand in until the big ones come.
        for id in small {
            self.textures.want_card(id);
        }
        for id in full {
            self.textures.want_full(id);
        }
        self.textures.take_drawn(&mut self.gpu)
    }

    /// Draw faces now, on the main thread (stills made in tests).
    #[cfg(test)]
    pub fn preload_faces(&mut self, ids: impl IntoIterator<Item = CardId>) {
        let ids: Vec<CardId> = ids.into_iter().collect();
        for &id in &ids {
            self.textures.full(id, &mut self.gpu);
        }
        self.textures.preload(ids, &mut self.gpu);
    }

    /// Draw `sprites` onto a clear `w` x `h` pixel frame, `scale` pixels to
    /// a logical pixel.
    pub fn render_sprites(&mut self, w: usize, h: usize, scale: f32, sprites: &[Sprite]) -> Result<Canvas, String> {
        let (fw, fh) = (w as f32, h as f32);
        let fx = self.fx.get_or_insert_with(|| FxTextures::new(&mut self.gpu));
        let tex = |f: Option<Fx>| f.map(|f| fx.tex[&f]);
        let poly = |pts: &[[f32; 4]], depth: &[f32], tex: Option<TexId>, tint: [f32; 4], blend: Blend| DrawItem::Poly {
            verts: pts
                .iter()
                .zip(depth.iter().chain(std::iter::repeat(&1.0)))
                .map(|(p, &d)| (clip(p[0] * scale, p[1] * scale, fw, fh, d), [p[2], p[3]]))
                .collect(),
            tex,
            tint,
            blend,
        };
        let mut items = Vec::with_capacity(sprites.len());
        let mut grads = Vec::new();
        for s in sprites {
            match s {
                Sprite::Card { pose, face, big, tint, blend, hide_below, clip: cut } => {
                    let up = pose.turn.rem_euclid(2.0 * PI);
                    let face_up = up > PI / 2.0 && up < 1.5 * PI;
                    let t = if !face_up {
                        self.textures.cover
                    } else if *big {
                        self.textures.full_soon(*face, &mut self.gpu)
                    } else {
                        self.textures.card_soon(*face, &mut self.gpu)
                    };
                    let (s, c) = pose.turn.sin_cos();
                    let shown = (1.0 - hide_below).clamp(0.0, 1.0);
                    let mut pts = Vec::with_capacity(4);
                    let mut depth = Vec::with_capacity(4);
                    // Round the card: top-left, top-right, bottom-right, bottom-left.
                    for (u, v) in [(0.0, 0.0), (1.0, 0.0), (1.0, shown), (0.0, shown)] {
                        let dx = (u - 0.5) * pose.w;
                        let dy = (v - 0.5) * pose.h;
                        // Turned about the upright axis; nearer is bigger.
                        let z = dx * s;
                        let d = (PERSPECTIVE - z) / PERSPECTIVE;
                        let (x, y) = rotate(dx * c / d, dy / d, pose.tilt, (pose.x, pose.y));
                        // The face is seen from behind the back's side.
                        let tu = if face_up { 1.0 - u } else { u };
                        pts.push([x, y, tu, v]);
                        depth.push(d);
                    }
                    if let Some(rect) = cut {
                        // Cut on screen: u / d, v / d and 1 / d run straight
                        // across it (the perspective-correct values).
                        let pre: Vec<[f32; 5]> = pts.iter().zip(&depth).map(|(p, &d)| [p[0], p[1], p[2] / d, p[3] / d, 1.0 / d]).collect();
                        let cut = clip_poly_n(&pre, *rect);
                        if cut.len() < 3 {
                            continue;
                        }
                        pts = cut.iter().map(|q| [q[0], q[1], q[2] / q[4], q[3] / q[4]]).collect();
                        depth = cut.iter().map(|q| 1.0 / q[4]).collect();
                    }
                    items.push(poly(&pts, &depth, Some(t), *tint, *blend));
                }
                Sprite::Foil { pose, inset, kind, tile, phase, tint } => {
                    let [l, t, r, b] = *inset;
                    let (sn, cs) = FOIL_SLANT.sin_cos();
                    let pts: Vec<[f32; 4]> = [(l, t), (1.0 - r, t), (1.0 - r, 1.0 - b), (l, 1.0 - b)]
                        .iter()
                        .map(|&(u, v)| {
                            let (x, y) = pose.at(u, v);
                            // Along the slanted stripes' cross direction, in tiles.
                            let along = (u * pose.w * cs + v * pose.h * sn) / tile - phase;
                            [x, y, along, 0.5]
                        })
                        .collect();
                    items.push(poly(&pts, &[], tex(Some(*kind)), *tint, Blend::Light));
                }
                Sprite::Quad { x, y, w, h, rot, tex: t, uv, tint, blend } => {
                    let [u0, v0, u1, v1] = *uv;
                    let pts: Vec<[f32; 4]> = [(-0.5, -0.5, u0, v0), (0.5, -0.5, u1, v0), (0.5, 0.5, u1, v1), (-0.5, 0.5, u0, v1)]
                        .iter()
                        .map(|&(a, b, u, v)| {
                            let (px, py) = rotate(a * w, b * h, *rot, (*x, *y));
                            [px, py, u, v]
                        })
                        .collect();
                    items.push(poly(&pts, &[], tex(*t), *tint, *blend));
                }
                Sprite::Poly { pts, tex: t, tint, blend } => items.push(poly(pts, &[], tex(*t), *tint, *blend)),
                Sprite::Line { a, b, width, tint, blend } => {
                    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
                    let len = (dx * dx + dy * dy).sqrt().max(1e-4);
                    let (nx, ny) = (-dy / len * width / 2.0, dx / len * width / 2.0);
                    let pts = [
                        [a.0 + nx, a.1 + ny, 0.5, 0.5],
                        [b.0 + nx, b.1 + ny, 0.5, 0.5],
                        [b.0 - nx, b.1 - ny, 0.5, 0.5],
                        [a.0 - nx, a.1 - ny, 0.5, 0.5],
                    ];
                    items.push(poly(&pts, &[], None, *tint, *blend));
                }
                Sprite::Gradient { rect, grad, alpha } => {
                    let [x, y, gw, gh] = *rect;
                    grads.push((items.len(), grad.clone(), gw, gh));
                    let pts = [[x, y, 0.0, 0.0], [x + gw, y, 1.0, 0.0], [x + gw, y + gh, 1.0, 1.0], [x, y + gh, 0.0, 1.0]];
                    items.push(poly(&pts, &[], None, [1.0, 1.0, 1.0, *alpha], Blend::Normal));
                }
            }
        }
        // Gradients need the GPU, which the closures above held.
        for (i, grad, gw, gh) in grads {
            let fx = self.fx.as_mut().expect("made above");
            let t = fx.gradient(&mut self.gpu, &grad, gw, gh);
            if let DrawItem::Poly { tex, .. } = &mut items[i] {
                *tex = Some(t);
            }
        }
        let cam = Camera::new(fw, fh);
        self.gpu.draw_clear(&cam, &items)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clipping_keeps_the_inside_and_interpolates_uvs() {
        // A square from 0 to 10 cut to x <= 5: half of it, u running 0..0.5.
        let sq = [[0.0, 0.0, 0.0, 0.0], [10.0, 0.0, 1.0, 0.0], [10.0, 10.0, 1.0, 1.0], [0.0, 10.0, 0.0, 1.0]];
        let cut = clip_poly(&sq, [-1.0, -1.0, 5.0, 11.0]);
        assert_eq!(cut.len(), 4);
        assert!(cut.iter().all(|p| p[0] <= 5.0));
        assert!(cut.iter().any(|p| p[0] == 5.0 && (p[2] - 0.5).abs() < 1e-6));
        assert!(clip_poly(&sq, [20.0, 20.0, 30.0, 30.0]).is_empty());
    }

    #[test]
    fn foil_strips_wrap_without_a_seam() {
        for stops in [HOLO, GOLD, PRISM] {
            let (a, b) = (stop_at(stops, 0.0), stop_at(stops, 1.0));
            assert!((a[3] - b[3]).abs() < 1e-3, "alpha jumps at the seam");
        }
    }

    #[test]
    fn stops_mix_in_premultiplied_alpha() {
        // Fading to clear keeps the colour (no dark fringe).
        let c = stop_at(HOLO, 0.24);
        assert!((c[0] - 255.0).abs() < 1e-3 && c[1].abs() < 1e-3 && (c[2] - 170.0).abs() < 1e-3, "{c:?}");
        assert!(c[3] > 0.0 && c[3] < 0.55 * 255.0);
    }

    #[test]
    fn a_glow_has_corners_edges_and_middle() {
        let mut out = Vec::new();
        glow([10.0, 10.0, 100.0, 140.0], 20.0, [1.0; 4], &mut out);
        assert_eq!(out.len(), 9);
        glow([10.0, 10.0, 100.0, 140.0], 0.0, [1.0; 4], &mut out);
        assert_eq!(out.len(), 9);
    }
}
