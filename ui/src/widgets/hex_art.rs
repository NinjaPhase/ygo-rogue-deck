//! A card's art cut to a hexagon. gpui can't clip a picture to a shape, so
//! each is cut once on the CPU and cached as a `RenderImage` (as `tilted`
//! turns its pictures).

use std::cell::RefCell;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use gpui_kit::*;
use crate::scale::px;
use crate::files::img;

/// Pixels per logical pixel (sharp on a 2x screen).
const SCALE: f32 = 2.0;
/// Behind a picture with a clear background.
const GROUND: [u8; 3] = [0x0a, 0x1c, 0x2a];

/// The hexagon's corners, in fractions of its box.
pub const CORNERS: [(f32, f32); 6] = [(0.5, 0.0), (0.95, 0.25), (0.95, 0.75), (0.5, 1.0), (0.05, 0.75), (0.05, 0.25)];

type Key = (PathBuf, u32, u32);

thread_local! {
    static CACHE: RefCell<HashMap<Key, Option<Arc<RenderImage>>>> = RefCell::new(HashMap::new());
}

/// The picture at `path` covering a `w`×`h` hexagon (`None` if the file
/// can't be read).
pub fn hex_art(path: &Path, w: f32, h: f32) -> Option<Img> {
    let key = (path.to_path_buf(), w as u32, h as u32);
    let picture = CACHE.with(|c| {
        c.borrow_mut()
            .entry(key)
            .or_insert_with(|| {
                let src = crate::files::open_image(path).ok()?.to_rgba8();
                Some(Arc::new(RenderImage::new(vec![image::Frame::new(cut(&src, w, h))])))
            })
            .clone()
    })?;
    Some(img(picture).flex_none().w(px(w)).h(px(h)))
}

/// `src` scaled to cover `w`×`h` (its top kept in view) and clear outside
/// the hexagon, its edge smooth: BGRA, as gpui wants.
fn cut(src: &image::RgbaImage, w: f32, h: f32) -> image::RgbaImage {
    let (n, m) = ((w * SCALE).round() as u32, (h * SCALE).round() as u32);
    let fit = (n as f32 / src.width() as f32).max(m as f32 / src.height() as f32);
    let (sw, sh) = ((n as f32 / fit).min(src.width() as f32), (m as f32 / fit).min(src.height() as f32));
    let (x, y) = ((src.width() as f32 - sw) / 2.0, (src.height() as f32 - sh) * 0.22);
    let part = image::imageops::crop_imm(src, x as u32, y as u32, sw as u32, sh as u32).to_image();
    let mut out = image::imageops::resize(&part, n, m, image::imageops::FilterType::Triangle);
    let at = CORNERS.map(|(fx, fy)| (fx * n as f32, fy * m as f32));
    for (x, y, p) in out.enumerate_pixels_mut() {
        let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
        // How far inside the nearest edge (the corners run clockwise).
        let inside = (0..6).fold(f32::MAX, |d, i| {
            let ((ax, ay), (bx, by)) = (at[i], at[(i + 1) % 6]);
            let (ex, ey) = (bx - ax, by - ay);
            d.min((ex * (py - ay) - ey * (px - ax)) / ex.hypot(ey))
        });
        let a = p.0[3] as f32 / 255.0;
        let [r, g, b] = [0, 1, 2].map(|i| (p.0[i] as f32 * a + GROUND[i] as f32 * (1.0 - a)) as u8);
        p.0 = [b, g, r, (255.0 * (inside + 0.5).clamp(0.0, 1.0)) as u8];
    }
    out
}

/// A plain hexagon filling its (relative) parent, `inset` pixels in.
pub fn hex_fill(fill: impl Into<Background>, inset: f32) -> impl IntoElement {
    let fill = fill.into();
    canvas(
        |_, _, _| {},
        move |b, _, window, _| {
            let k = px(inset);
            let mut p = PathBuilder::fill();
            for (i, (fx, fy)) in CORNERS.iter().enumerate() {
                let pt = point(b.origin.x + k + (b.size.width - k * 2.0) * *fx, b.origin.y + k + (b.size.height - k * 2.0) * *fy);
                if i == 0 { p.move_to(pt) } else { p.line_to(pt) }
            }
            p.close();
            if let Ok(path) = p.build() {
                window.paint_path(path, fill);
            }
        },
    )
    .absolute()
    .inset_0()
}
