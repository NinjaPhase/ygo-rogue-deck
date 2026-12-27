//! The Duel Spirits' pictures: cut out of their background, blacked out
//! while a Spirit is locked, and all white as it is unlocked.

use std::path::PathBuf;
use std::sync::Arc;

use duel_core::rogue::CharacterDef;
use image::{Rgba, RgbaImage};

use super::*;
use crate::files::img;

/// The outline of a blacked out Spirit, in its picture's pixels.
const RIM: i32 = 2;
/// A bigger picture is made smaller for its shape (the duelists').
const MOST: u32 = 400;

/// `who`, `w` by `h`: the cutout, or its card's art if it has none.
/// `locked`: blacked out.
pub(crate) fn portrait(dirs: &Paths, who: &CharacterDef, w: f32, h: f32, locked: bool) -> Div {
    match (dirs.cutout(who), &who.spirit) {
        (Some(p), _) => {
            let source = if locked { shape(p, Fill::Black) } else { p.into() };
            div().relative().flex_none().w(px(w)).h(px(h)).child(img(source).absolute().inset_0().size_full().object_fit(ObjectFit::Contain))
        }
        (None, Some(s)) => art(dirs, s.card, w, h).when(locked, |d| d.opacity(0.4)),
        (None, None) => div().flex_none().w(px(w)).h(px(h)),
    }
}

/// `who`'s cutout all in white, `w` by `h` (none without a cutout).
pub(super) fn white_shape(dirs: &Paths, who: &CharacterDef, w: f32, h: f32) -> Option<Div> {
    let source = shape(dirs.cutout(who)?, Fill::White);
    Some(div().relative().flex_none().w(px(w)).h(px(h)).child(img(source).absolute().inset_0().size_full().object_fit(ObjectFit::Contain)))
}

/// The picture at `path` (a duelist's, of any size) blacked out.
pub(crate) fn black_shape(path: PathBuf) -> ImageSource {
    shape(path, Fill::Thin)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Fill {
    /// Within a thin line of light.
    Black,
    /// The same, the line as thin whatever the picture's size.
    Thin,
    White,
}

/// The shape of the cutout at `path`.
fn shape(path: PathBuf, fill: Fill) -> ImageSource {
    let source = (path, fill);
    ImageSource::Custom(Arc::new(move |window: &mut Window, cx: &mut App| window.use_asset::<Shape>(&source, cx)))
}

enum Shape {}

impl Asset for Shape {
    type Source = (PathBuf, Fill);
    type Output = Result<Arc<RenderImage>, ImageCacheError>;

    fn load((path, fill): Self::Source, cx: &mut App) -> impl Future<Output = Self::Output> + Send + 'static {
        let task = cx.background_executor().spawn(async move {
            let pic = crate::files::open_image(&path).map_err(|e| ImageCacheError::Asset(format!("{}: {e}", path.display()).into()))?;
            let pic = if pic.width().max(pic.height()) > MOST { pic.thumbnail(MOST, MOST) } else { pic };
            let mut pic = pic.to_rgba8();
            match fill {
                Fill::Black => pic = blacken(&pic, RIM),
                Fill::Thin => pic = blacken(&pic, (pic.width() as i32 / 200).max(1)),
                Fill::White => pic.pixels_mut().for_each(|p| *p = Rgba([255, 255, 255, p[3]])),
            }
            Ok(Arc::new(RenderImage::new(vec![image::Frame::new(pic)])))
        });
        async move { task.await }
    }
}

/// `pic`'s shape in black, with its outline, as GPUI wants it (BGRA).
fn blacken(pic: &RgbaImage, thick: i32) -> RgbaImage {
    let (w, h) = (pic.width() as i32, pic.height() as i32);
    let alpha = |x: i32, y: i32| if (0..w).contains(&x) && (0..h).contains(&y) { f32::from(pic.get_pixel(x as u32, y as u32)[3]) / 255.0 } else { 0.0 };
    let rim = theme::CYAN;
    RgbaImage::from_fn(pic.width(), pic.height(), |x, y| {
        let (x, y) = (x as i32, y as i32);
        let near = (-thick..=thick).flat_map(|dy| (-thick..=thick).map(move |dx| (dx, dy))).filter(|(dx, dy)| dx * dx + dy * dy <= thick * thick).map(|(dx, dy)| alpha(x + dx, y + dy)).fold(0.0, f32::max);
        let inside = alpha(x, y);
        let out = inside + near * 0.7 * (1.0 - inside);
        let c = |shift: u32| (((rim >> shift) & 0xff) as f32 * near * 0.7 * (1.0 - inside) / out.max(0.001)) as u8;
        Rgba([c(0), c(8), c(16), (out * 255.0) as u8])
    })
}

#[cfg(test)]
mod tests {
    use super::{Rgba, RgbaImage, blacken};

    #[test]
    fn a_locked_spirit_is_a_black_shape() {
        let mut pic = RgbaImage::new(9, 9);
        pic.put_pixel(4, 4, Rgba([200, 100, 50, 255]));
        let out = blacken(&pic, super::RIM);
        assert_eq!(out.get_pixel(4, 4), &Rgba([0, 0, 0, 255]), "nothing of the picture shows");
        assert!(out.get_pixel(4, 2)[3] > 100, "its outline does");
        assert_eq!(out.get_pixel(0, 0)[3], 0);
    }
}
