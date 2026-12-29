//! Pictures drawn at an angle (the duelist screen's fanned packs, the
//! mockup's `transform: rotate`). gpui can't rotate an image, so each is
//! turned once on the CPU and cached as a `RenderImage`.

use std::cell::RefCell;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use gpui_kit::*;
use crate::scale::px;
use crate::files::img;

/// Pixels per logical pixel the turned pictures are made at (sharp on a
/// 2x screen).
const SCALE: f32 = 2.0;

/// A turned picture's file, angle and size (tenths of a degree, of a pixel).
type Key = (PathBuf, i32, u32, u32);

thread_local! {
    static CACHE: RefCell<HashMap<Key, Option<Arc<RenderImage>>>> = RefCell::new(HashMap::new());
}

/// The picture at `path`, fitted to `w`×`h` and turned `deg` degrees
/// clockwise about `pivot` (a point of the unturned box, in fractions of
/// it), placed so the pivot stays where it was in a box at `left`, `top`.
/// Out of a relative parent; `None` if the file can't be read.
pub fn tilted(path: &Path, left: f32, top: f32, w: f32, h: f32, deg: f32, pivot: (f32, f32)) -> Option<Div> {
    let side = (w * w + h * h).sqrt().ceil();
    let picture = turned(path, w, h, deg, side)?;
    let t = deg.to_radians();
    // The pivot, from the box's centre, before and after turning.
    let (dx, dy) = ((pivot.0 - 0.5) * w, (pivot.1 - 0.5) * h);
    let (rx, ry) = (dx * t.cos() - dy * t.sin(), dx * t.sin() + dy * t.cos());
    // Move the centre so the turned pivot lands on the unturned one.
    let (cx, cy) = (left + w / 2.0 + dx - rx, top + h / 2.0 + dy - ry);
    Some(div().absolute().left(px(cx - side / 2.0)).top(px(cy - side / 2.0)).size(px(side)).child(img(picture).size_full()))
}

/// [`tilted`], a pack's picture: one [`Div`] a layer, the lowest first.
#[allow(clippy::too_many_arguments)]
pub fn tilted_pack(dir: &Path, set: &duel_core::card::CardSet, left: f32, top: f32, w: f32, h: f32, deg: f32, pivot: (f32, f32)) -> Vec<Div> {
    set.pack_images().filter_map(|p| tilted(&dir.join(p), left, top, w, h, deg, pivot)).collect()
}

/// The turned picture, `side` logical pixels square (cached).
fn turned(path: &Path, w: f32, h: f32, deg: f32, side: f32) -> Option<Arc<RenderImage>> {
    let key = (path.to_path_buf(), (deg * 10.0).round() as i32, (w * 10.0) as u32, (h * 10.0) as u32);
    CACHE.with(|c| {
        c.borrow_mut()
            .entry(key)
            .or_insert_with(|| {
                let src = crate::files::open_image(path).ok()?.to_rgba8();
                Some(Arc::new(RenderImage::new(vec![image::Frame::new(turn(&src, w, h, deg, side))])))
            })
            .clone()
    })
}

/// Fit `src` into `w`×`h` (keeping its shape), turn it, and draw it in the
/// middle of a clear square: BGRA, as gpui wants.
fn turn(src: &image::RgbaImage, w: f32, h: f32, deg: f32, side: f32) -> image::RgbaImage {
    let n = (side * SCALE).round() as u32;
    let (sw, sh) = (src.width() as f32, src.height() as f32);
    // `contain`: the scale from output pixels to source pixels.
    let fit = (w * SCALE / sw).min(h * SCALE / sh);
    let (t, c) = (deg.to_radians(), n as f32 / 2.0);
    let (sin, cos) = t.sin_cos();
    let mut out = image::RgbaImage::new(n, n);
    for y in 0..n {
        for x in 0..n {
            // Turn back by `deg` to find where this pixel comes from.
            let (ox, oy) = (x as f32 + 0.5 - c, y as f32 + 0.5 - c);
            let (ux, uy) = (cos * ox + sin * oy, -sin * ox + cos * oy);
            let (sx, sy) = (ux / fit + sw / 2.0 - 0.5, uy / fit + sh / 2.0 - 0.5);
            if let Some([r, g, b, a]) = sample(src, sx, sy) {
                out.put_pixel(x, y, image::Rgba([b, g, r, a]));
            }
        }
    }
    out
}

/// Bilinear sample of `src` at (`x`, `y`); clear outside, so the edges come out smooth.
fn sample(src: &image::RgbaImage, x: f32, y: f32) -> Option<[u8; 4]> {
    let (w, h) = (src.width() as i64, src.height() as i64);
    if x < -1.0 || y < -1.0 || x >= w as f32 || y >= h as f32 {
        return None;
    }
    let (x0, y0) = (x.floor() as i64, y.floor() as i64);
    let (fx, fy) = (x - x0 as f32, y - y0 as f32);
    let px = |x: i64, y: i64| -> [f32; 4] {
        if x < 0 || y < 0 || x >= w || y >= h {
            return [0.0; 4];
        }
        let p = src.get_pixel(x as u32, y as u32).0;
        // Premultiplied, so clear neighbours don't darken the edge.
        let a = p[3] as f32 / 255.0;
        [p[0] as f32 * a, p[1] as f32 * a, p[2] as f32 * a, p[3] as f32]
    };
    let (a, b, c, d) = (px(x0, y0), px(x0 + 1, y0), px(x0, y0 + 1), px(x0 + 1, y0 + 1));
    let mut o = [0.0f32; 4];
    for i in 0..4 {
        o[i] = (a[i] * (1.0 - fx) + b[i] * fx) * (1.0 - fy) + (c[i] * (1.0 - fx) + d[i] * fx) * fy;
    }
    if o[3] < 1.0 {
        return None;
    }
    let un = 255.0 / o[3];
    Some([(o[0] * un).min(255.0) as u8, (o[1] * un).min(255.0) as u8, (o[2] * un).min(255.0) as u8, o[3].min(255.0) as u8])
}
