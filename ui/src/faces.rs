//! Card faces drawn live from their artwork (the `card_face` crate): for
//! the screens as a GPUI asset, drawn in the background the first time it
//! is shown; for the 3D scene as pixels for a texture.
//!
//! A face is drawn from the card's cropped artwork (`<id>.jpg`, and
//! `<id>_<art>.jpg` for another art, in `DUEL_IMG` or
//! `assets/img/cards_cropped/`) and the face's parts (`DUEL_CARD_FACE`, or
//! `assets/img/card_face/`). A card without artwork gets a blank one;
//! without the parts there are no faces, and the screens show the skin's
//! `unknown` picture.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};

use card_face::Parts;
use duel_core::{CardData, CardDb, CardId};
use gpui_kit::*;
use image::imageops::{self, FilterType};
use image::{Rgba, RgbaImage};

/// A face's width on the screens.
pub const SCREEN_W: u32 = 610;

struct Faces {
    parts: PathBuf,
    db: CardDb,
    /// Sigils' custom Tokens (not in the database).
    tokens: Vec<CardData>,
    /// Loaded parts, one taken by each face being drawn.
    pool: Mutex<Vec<Parts>>,
}

static FACES: OnceLock<Option<Faces>> = OnceLock::new();

fn faces() -> Option<&'static Faces> {
    FACES
        .get_or_init(|| {
            let parts = crate::paths::path_from("DUEL_CARD_FACE", "assets/img/card_face");
            if !parts.join("fonts").is_dir() {
                eprintln!("card faces: no parts in {}: cards are shown blank", parts.display());
                return None;
            }
            let loaded = Parts::load(&parts).map_err(|e| eprintln!("card faces: {e}")).ok()?;
            let db = crate::paths::load_db().map_err(|e| eprintln!("card faces: {e}")).ok()?;
            let tokens = duel_core::rogue::custom_tokens(crate::paths::rogue_dir()).unwrap_or_else(|e| {
                eprintln!("card faces: {e}");
                Vec::new()
            });
            Some(Faces { parts, db, tokens, pool: Mutex::new(vec![loaded]) })
        })
        .as_ref()
}

/// The artwork of `id` with art `art` in `dir` (its own if there is one,
/// else the standard one).
fn artwork(dir: &Path, id: CardId, art: Option<&str>) -> Option<PathBuf> {
    let own = art.map(|a| dir.join(format!("{id}_{a}.jpg"))).filter(|p| p.exists());
    own.or_else(|| Some(dir.join(format!("{id}.jpg")))).filter(|p| p.exists())
}

/// Artwork for a card without any: a dark slate.
fn blank_artwork() -> RgbaImage {
    RgbaImage::from_fn(64, 64, |_, y| {
        let k = 40 - (y as i32 * 16 / 64);
        Rgba([k as u8, (k + 6) as u8, (k + 12) as u8, 255])
    })
}

impl Faces {
    fn card(&self, id: CardId) -> Option<&CardData> {
        self.db.get(id).or_else(|| self.tokens.iter().find(|t| t.id == id))
    }
}

/// Whether card `id` is drawn as a face.
pub fn available(id: CardId) -> bool {
    faces().is_some_and(|f| f.card(id).is_some())
}

/// A Token's other artworks in `art_dir` (`<id>_<art>.jpg`: the Sheep
/// Whether card `id` is a Token (whose faces include its other artworks).
pub fn is_token(id: CardId) -> bool {
    faces().and_then(|f| f.card(id)).is_some_and(CardData::is_token)
}

/// Tokens' colours, ...), by name; none for other cards.
pub fn token_arts(art_dir: &Path, id: CardId) -> Vec<String> {
    if !is_token(id) {
        return Vec::new();
    }
    let prefix = format!("{id}_");
    let mut arts: Vec<String> = std::fs::read_dir(art_dir)
        .map(|d| {
            d.filter_map(|e| e.ok()?.file_name().into_string().ok())
                .filter_map(|n| n.strip_prefix(&prefix)?.strip_suffix(".jpg").map(str::to_string))
                .collect()
        })
        .unwrap_or_default();
    arts.sort();
    arts
}

/// The artworks the Tokens a card summons take, in the order it summons
/// them (`""`: the Token's own): one of each.
fn token_set(source: CardId) -> Option<&'static [&'static str]> {
    Some(match source {
        73915051 => &["", "Orange", "Yellow", "Red"], // Scapegoat: Blue, Orange, Yellow, Red
        60764581 => &["", "B"],                       // Stray Lambs
        15341821 => &["", "B"],                       // Dandylion
        29843091 => &["", "Yellow", "Black"],         // Ojama Trio: Green, Yellow, Black
        _ => return None,
    })
}

/// Which of a Token's other artworks `arts` it shows (`None`: its own),
/// given what summoned it (`FieldCard::token_from`): Scapegoat's Sheep one
/// of each colour; another card's Tokens take them in turn.
pub fn token_art(from: Option<(CardId, u8)>, arts: &[String]) -> Option<&str> {
    let (source, nth) = from?;
    let nth = nth as usize;
    let pick = match token_set(source) {
        Some(set) => set[nth % set.len()],
        None if arts.is_empty() => return None,
        None => match nth % (arts.len() + 1) {
            0 => return None,
            k => arts[k - 1].as_str(),
        },
    };
    arts.iter().map(String::as_str).find(|a| !pick.is_empty() && *a == pick)
}

/// Card `id`'s face with art `art` from `art_dir`, `width` wide (`None`:
/// no such card, or no parts to draw it with).
pub fn render(art_dir: &Path, id: CardId, art: Option<&str>, width: u32) -> Option<RgbaImage> {
    let f = faces()?;
    let card = f.card(id)?;
    let pic = match artwork(art_dir, id, art) {
        Some(path) => image::open(&path).map_err(|e| eprintln!("card faces: {}: {e}", path.display())).ok().map(|p| p.to_rgba8()),
        None => None,
    };
    let pic = pic.unwrap_or_else(blank_artwork);
    let taken = f.pool.lock().unwrap_or_else(|e| e.into_inner()).pop();
    let mut parts = match taken {
        Some(p) => p,
        None => Parts::load(&f.parts).map_err(|e| eprintln!("card faces: {e}")).ok()?,
    };
    let face = parts.render(card, &pic);
    f.pool.lock().unwrap_or_else(|e| e.into_inner()).push(parts);
    let face = face.map_err(|e| eprintln!("card faces: {id}: {e}")).ok()?;
    if width >= card_face::WIDTH {
        return Some(face);
    }
    let h = (width as f32 * card_face::HEIGHT as f32 / card_face::WIDTH as f32).round() as u32;
    Some(imageops::resize(&face, width, h, FilterType::Triangle))
}

/// What a face is drawn from: where the artwork is, the card, its art.
#[derive(Clone, Hash, PartialEq, Eq)]
pub struct FaceKey {
    dir: PathBuf,
    id: CardId,
    art: Option<String>,
}

/// A face as a GPUI image, drawn on the background executor.
pub enum FaceAsset {}

impl Asset for FaceAsset {
    type Source = FaceKey;
    type Output = Result<Arc<RenderImage>, ImageCacheError>;

    fn load(key: FaceKey, cx: &mut App) -> impl Future<Output = Self::Output> + Send + 'static {
        let task = cx.background_executor().spawn(async move {
            let Some(mut face) = render(&key.dir, key.id, key.art.as_deref(), SCREEN_W) else {
                return Err(ImageCacheError::Asset(format!("no face for card {}", key.id).into()));
            };
            // GPUI's images are BGRA.
            for p in face.chunks_exact_mut(4) {
                p.swap(0, 2);
            }
            Ok(Arc::new(RenderImage::new(vec![image::Frame::new(face)])))
        });
        async move { task.await }
    }
}

/// Start loading card `id`'s face as [`source`] shows it, before it is
/// shown (each is drawn on the background executor, ~100 ms).
pub fn prefetch(art_dir: &Path, id: CardId, window: &mut Window, cx: &mut App) {
    if available(id) {
        let key = FaceKey { dir: art_dir.to_path_buf(), id, art: None };
        let _ = window.use_asset::<FaceAsset>(&key, cx);
    }
}

/// Card `id`'s face as an image source (`None`: it isn't drawn as a face).
pub fn source(art_dir: &Path, id: CardId, art: Option<&str>) -> Option<ImageSource> {
    if !available(id) {
        return None;
    }
    let key = FaceKey { dir: art_dir.to_path_buf(), id, art: art.map(str::to_string) };
    Some(ImageSource::Custom(Arc::new(move |window: &mut Window, cx: &mut App| window.use_asset::<FaceAsset>(&key, cx))))
}

#[cfg(test)]
mod tests {
    use super::token_art;

    #[test]
    fn tokens_take_one_artwork_each() {
        let sheep: Vec<String> = ["Orange", "Red", "Yellow"].map(String::from).to_vec();
        let scapegoat: Vec<_> = (0..4).map(|n| token_art(Some((73915051, n)), &sheep)).collect();
        assert_eq!(scapegoat, [None, Some("Orange"), Some("Yellow"), Some("Red")]);
        let ojama: Vec<String> = ["Black", "Blue", "Red", "Yellow"].map(String::from).to_vec();
        let trio: Vec<_> = (0..3).map(|n| token_art(Some((29843091, n)), &ojama)).collect();
        assert_eq!(trio, [None, Some("Yellow"), Some("Black")]);
        // Another card's Tokens take them in turn; a Token from nowhere, its own.
        let other: Vec<_> = (0..5).map(|n| token_art(Some((1, n)), &sheep)).collect();
        assert_eq!(other, [None, Some("Orange"), Some("Red"), Some("Yellow"), None]);
        assert_eq!(token_art(None, &sheep), None);
    }
}
