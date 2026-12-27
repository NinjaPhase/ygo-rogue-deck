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
//!
//! Drawing one takes ~100 ms on the Steam Deck, so each is drawn once and
//! kept on disk (`DUEL_FACE_CACHE`, or `cache/faces/` beside the saves'
//! folder): see [`cached`].

use std::hash::Hash;
#[cfg(not(target_family = "wasm"))]
use std::hash::Hasher;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};

use card_face::Parts;
use duel_core::{CardData, CardDb, CardId};
use gpui_kit::*;
use image::imageops::{self, FilterType};
use image::{Rgba, RgbaImage};
use crate::files::Files;

/// A face's width on the screens.
pub const SCREEN_W: u32 = 610;

struct Faces {
    parts: PathBuf,
    db: CardDb,
    /// Sigils' custom Tokens (not in the database).
    tokens: Vec<CardData>,
    /// Loaded parts, one taken by each face being drawn.
    pool: Mutex<Vec<Parts>>,
    /// Where drawn faces are kept (`None`: they aren't).
    cache: Option<PathBuf>,
}

/// Bump when `card_face` draws faces differently: faces drawn before are
/// then drawn again.
#[cfg(not(target_family = "wasm"))]
const CACHE_VERSION: u32 = 1;

/// A hash that holds for the build (std's SipHash, fixed keys).
#[cfg(not(target_family = "wasm"))]
fn stamp(h: impl Hash) -> u64 {
    let mut s = std::hash::DefaultHasher::new();
    h.hash(&mut s);
    s.finish()
}

/// The folder drawn faces are kept in: one per version of the drawing and
/// of the face's parts (their files' names, sizes and times), so a change
/// to either draws them all again. Folders of other versions are deleted.
#[cfg(not(target_family = "wasm"))]
fn cache_dir(parts: &Path) -> Option<PathBuf> {
    let root = crate::paths::path_from("DUEL_FACE_CACHE", "cache/faces");
    let mut files = Vec::new();
    let mut dirs = vec![parts.to_path_buf()];
    while let Some(d) = dirs.pop() {
        for e in std::fs::read_dir(&d).ok()?.flatten() {
            let (path, meta) = (e.path(), e.metadata().ok()?);
            if meta.is_dir() {
                dirs.push(path);
            } else {
                files.push((path.strip_prefix(parts).ok()?.to_path_buf(), meta.len(), meta.modified().ok()));
            }
        }
    }
    files.sort();
    let name = format!("{:016x}", stamp((CACHE_VERSION, files)));
    if let Ok(old) = std::fs::read_dir(&root) {
        for e in old.flatten().filter(|e| e.file_name() != name.as_str()) {
            let _ = std::fs::remove_dir_all(e.path());
        }
    }
    let dir = root.join(name);
    std::fs::create_dir_all(&dir).map_err(|e| eprintln!("card faces: no cache in {}: {e}", dir.display())).ok()?;
    Some(dir)
}

static FACES: OnceLock<Option<Faces>> = OnceLock::new();

fn faces() -> Option<&'static Faces> {
    FACES
        .get_or_init(|| {
            let parts = crate::paths::path_from("DUEL_CARD_FACE", "assets/img/card_face");
            if !parts.join("fonts").dir_on_disk() {
                eprintln!("card faces: no parts in {}: cards are shown blank", parts.display());
                return None;
            }
            let loaded = Parts::load(&parts).map_err(|e| eprintln!("card faces: {e}")).ok()?;
            let db = crate::paths::load_db().map_err(|e| eprintln!("card faces: {e}")).ok()?;
            let tokens = duel_core::rogue::custom_tokens(crate::paths::rogue_dir()).unwrap_or_else(|e| {
                eprintln!("card faces: {e}");
                Vec::new()
            });
            #[cfg(not(target_family = "wasm"))]
            let cache = cache_dir(&parts);
            #[cfg(target_family = "wasm")]
            let cache = None;
            Some(Faces { parts, db, tokens, pool: Mutex::new(vec![loaded]), cache })
        })
        .as_ref()
}

/// The artwork of `id` with art `art` in `dir` (its own if there is one,
/// else the standard one).
fn artwork(dir: &Path, id: CardId, art: Option<&str>) -> Option<PathBuf> {
    let own = art.map(|a| dir.join(format!("{id}_{a}.jpg"))).filter(|p| p.on_disk());
    own.or_else(|| Some(dir.join(format!("{id}.jpg")))).filter(|p| p.on_disk())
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
        let id = duel_core::ridden::plain(id);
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
    let mut arts: Vec<String> = duel_core::plat::fs::read_dir(art_dir)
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
/// no such card, or no parts to draw it with): from the cache when it was
/// drawn before, else drawn and kept there.
pub fn render(art_dir: &Path, id: CardId, art: Option<&str>, width: u32) -> Option<RgbaImage> {
    let f = faces()?;
    let card = f.card(id)?;
    #[cfg(target_family = "wasm")]
    if let Some(face) = made(id, art).and_then(|p| crate::files::open_image(&p).ok()).map(|p| p.to_rgba8()) {
        return Some(sized(face, width));
    }
    let art_path = artwork(art_dir, id, art);
    #[cfg(target_family = "wasm")]
    return draw(f, card, art_path.as_deref(), width);
    #[cfg(not(target_family = "wasm"))]
    kept(f, card, art, art_path, width)
}

/// The face made ahead for a browser, which is slow to draw one
/// (`web-assets` in `card_face`), if there is one.
#[cfg(target_family = "wasm")]
fn made(id: CardId, art: Option<&str>) -> Option<PathBuf> {
    let own = art.map(|a| PathBuf::from(format!("faces/{id}_{a}.jpg"))).filter(|p| p.file_on_disk());
    own.or_else(|| Some(PathBuf::from(format!("faces/{id}.jpg")))).filter(|p| p.file_on_disk())
}

/// [`render`], its file fetched first, so the page isn't held up.
#[cfg(target_family = "wasm")]
pub async fn fetched(art_dir: &Path, id: CardId, art: Option<&str>, width: u32) -> Option<RgbaImage> {
    let file = made(id, art).or_else(|| artwork(art_dir, id, art));
    if let Some(p) = &file {
        duel_core::plat::web::fetch(p).await;
    }
    let face = render(art_dir, id, art, width);
    if let Some(p) = &file {
        duel_core::plat::web::release(p);
    }
    face
}

/// [`render`] through the cache on disk.
#[cfg(not(target_family = "wasm"))]
fn kept(f: &Faces, card: &CardData, art: Option<&str>, art_path: Option<PathBuf>, width: u32) -> Option<RgbaImage> {
    let Some(dir) = &f.cache else { return draw(f, card, art_path.as_deref(), width) };
    let path = cached(dir, card, art, art_path.as_deref(), width);
    if let Some(face) = image::open(&path).ok().map(|p| p.to_rgba8()).filter(|p| p.width() == width.min(card_face::WIDTH)) {
        return Some(face);
    }
    let face = draw(f, card, art_path.as_deref(), width)?;
    keep(&path, &face);
    Some(face)
}

/// Where the face of `card` (art `art`, drawn from `art_path`) `width` wide
/// is kept: named for the card, its art and the width, and a hash of the
/// card's data and the artwork file (its size and time), so an edited card
/// or new artwork is drawn again.
#[cfg(not(target_family = "wasm"))]
fn cached(dir: &Path, card: &CardData, art: Option<&str>, art_path: Option<&Path>, width: u32) -> PathBuf {
    let art_file = art_path.and_then(|p| std::fs::metadata(p).ok()).map(|m| (m.len(), m.modified().ok()));
    let hash = stamp((format!("{card:?}"), art_path, art_file));
    let art = art.map(|a| format!("_{a}")).unwrap_or_default();
    dir.join(format!("{}{art}_{width}_{hash:016x}.jpg", card.id))
}

/// Keep a drawn face at `path`: written beside it and moved there, so a
/// face being written is never read half-done.
#[cfg(not(target_family = "wasm"))]
fn keep(path: &Path, face: &RgbaImage) {
    // JPEG has no transparency: a face with any isn't kept (drawn each time).
    if face.pixels().any(|p| p.0[3] != 255) {
        return;
    }
    let tmp = path.with_extension(format!("{}.tmp", std::process::id()));
    let written = std::fs::File::create(&tmp).map_err(image::ImageError::IoError).and_then(|f| {
        let rgb = image::DynamicImage::ImageRgba8(face.clone()).to_rgb8();
        image::codecs::jpeg::JpegEncoder::new_with_quality(std::io::BufWriter::new(f), 92).encode_image(&rgb)
    });
    match written {
        Ok(()) => {
            let _ = std::fs::rename(&tmp, path);
        }
        Err(e) => {
            eprintln!("card faces: {}: {e}", path.display());
            let _ = std::fs::remove_file(&tmp);
        }
    }
}

/// Draw `card`'s face from the artwork at `art_path`, `width` wide.
fn draw(f: &Faces, card: &CardData, art_path: Option<&Path>, width: u32) -> Option<RgbaImage> {
    let id = card.id;
    let pic = match art_path {
        Some(path) => crate::files::open_image(path).map_err(|e| eprintln!("card faces: {}: {e}", path.display())).ok().map(|p| p.to_rgba8()),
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
    Some(sized(face, width))
}

/// `face`, at most `width` wide.
fn sized(face: RgbaImage, width: u32) -> RgbaImage {
    if width >= face.width() {
        return face;
    }
    let h = (width as f32 * card_face::HEIGHT as f32 / card_face::WIDTH as f32).round() as u32;
    imageops::resize(&face, width, h, FilterType::Triangle)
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
        #[cfg(target_family = "wasm")]
        let drawn = duel_core::plat::web::OnPage(async move { fetched(&key.dir, key.id, key.art.as_deref(), SCREEN_W).await });
        #[cfg(not(target_family = "wasm"))]
        let drawn = async move { render(&key.dir, key.id, key.art.as_deref(), SCREEN_W) };
        let task = cx.background_executor().spawn(async move {
            let Some(mut face) = drawn.await else {
                return Err(ImageCacheError::Asset("no face for the card".to_string().into()));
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
    use super::{cached, keep, token_art};
    use image::{Rgba, RgbaImage};

    #[test]
    fn a_cached_face_is_named_for_its_card_art_width_and_data() {
        let dir = std::path::Path::new("cache");
        let db = crate::paths::load_db().unwrap();
        let card = db.get(89631139).unwrap().clone();
        let base = cached(dir, &card, None, None, 610);
        assert!(base.file_name().unwrap().to_str().unwrap().starts_with("89631139_610_"), "{}", base.display());
        assert_eq!(cached(dir, &card, None, None, 610), base, "the same each time");
        assert_ne!(cached(dir, &card, None, None, 300), base, "another width");
        assert!(cached(dir, &card, Some("2"), None, 610).file_name().unwrap().to_str().unwrap().starts_with("89631139_2_610_"));
        let mut edited = card.clone();
        edited.atk = 2500;
        assert_ne!(cached(dir, &edited, None, None, 610), base, "edited card data draws it again");
    }

    #[test]
    fn a_kept_face_reads_back_and_one_with_transparency_isnt_kept() {
        let dir = std::env::temp_dir().join(format!("face-cache-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let face = RgbaImage::from_pixel(61, 89, Rgba([200, 30, 30, 255]));
        let path = dir.join("1_61_0.jpg");
        keep(&path, &face);
        let back = image::open(&path).unwrap().to_rgba8();
        assert_eq!(back.dimensions(), (61, 89));
        assert!(back.get_pixel(30, 40).0[0] > 180, "close to the drawn colour");
        let clear = dir.join("2_61_0.jpg");
        keep(&clear, &RgbaImage::from_pixel(61, 89, Rgba([0, 0, 0, 0])));
        assert!(!clear.exists());
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 1, "no temporary file left");
        let _ = std::fs::remove_dir_all(&dir);
    }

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
