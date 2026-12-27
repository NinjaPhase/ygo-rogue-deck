//! Loads the skin textures (EDOPro file names) and card images.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, Sender};

use duel_core::CardId;
use duel_core::ridden::plain;
use gpui_kit::ImageSource;
use image::RgbaImage;
use image::imageops::FilterType;

use super::clash::sigil::Icon;
use super::gpu::{Filter, Gpu, TexId};
use crate::files::Files;

/// Card faces are drawn this wide for 3D sampling (full size for showing a
/// card big).
const CARD_TEX_WIDTH: u32 = 240;
/// Sigils' icons on their medals, at most this wide.
const MEDAL_TEX: u32 = 256;

pub struct Textures {
    pub bg: TexId,
    pub field: TexId,
    pub cover: TexId,
    pub cover_opponent: TexId,
    pub attack: TexId,
    /// The activation glow spun under an activated card.
    pub act: TexId,
    /// A soft-edged white disc (the activation boom).
    pub disc: TexId,
    /// The coin's faces: tails, heads (index by `heads as usize`).
    pub coin: [TexId; 2],
    /// Die faces 1 to 6 (index `n - 1`).
    pub die: [TexId; 6],
    pub unknown: TexId,
    cards: HashMap<CardId, TexId>,
    /// A Token's other artworks' faces, by name (`crate::faces::token_arts`).
    token_arts: HashMap<CardId, (Vec<String>, Vec<TexId>)>,
    /// Cards with no face (not drawn again).
    missing: std::collections::HashSet<CardId>,
    /// Full-size card art, for showing a card big (HUD effects).
    full: HashMap<CardId, TexId>,
    /// Full-size faces of Tokens' other artworks (see [`Textures::full_on_field`]).
    full_arts: HashMap<(CardId, String), TexId>,
    /// Faces being drawn off the main thread (see [`Textures::want_full`],
    /// [`Textures::want_card`]): those asked for (card, full size), the
    /// workers' queue (started on first use) and where the faces arrive.
    asked: std::collections::HashSet<(CardId, bool)>,
    jobs: Option<Sender<(CardId, bool)>>,
    drawn: (Sender<Drawn>, Receiver<Drawn>),
    /// Sigils' icons (see [`Textures::medals`]).
    icons: HashMap<PathBuf, Option<Icon>>,
    /// Pictures loaded by path (a sigil's icon on its face), `None` if missing.
    files: HashMap<PathBuf, Option<TexId>>,
    img_dir: PathBuf,
}

/// A face drawn off the main thread: the card, whether full size, and the
/// face with its smaller levels (full size only), `None` if it has none.
type Drawn = (CardId, bool, Option<(RgbaImage, Vec<RgbaImage>)>);

/// Workers drawing the faces sent to the returned queue, each to `out`: a
/// few, leaving a core for the frame.
#[cfg(not(target_family = "wasm"))]
fn start_workers(dir: PathBuf, out: Sender<Drawn>) -> Sender<(CardId, bool)> {
    let (tx, rx) = std::sync::mpsc::channel::<(CardId, bool)>();
    let rx = std::sync::Arc::new(std::sync::Mutex::new(rx));
    let n = std::thread::available_parallelism().map_or(4, |n| n.get()).saturating_sub(1).clamp(1, 6);
    for _ in 0..n {
        let (rx, out, dir) = (rx.clone(), out.clone(), dir.clone());
        std::thread::spawn(move || {
            loop {
                let job = rx.lock().unwrap_or_else(|e| e.into_inner()).recv();
                let Ok((id, full)) = job else { return };
                let width = if full { crate::faces::SCREEN_W } else { CARD_TEX_WIDTH };
                // The full size's smaller levels too: the main thread only
                // copies them to the GPU.
                let face = crate::faces::render(&dir, id, None, width).map(|img| {
                    let mips = if full { super::gpu::mip_chain(&img) } else { Vec::new() };
                    (img, mips)
                });
                if out.send((id, full, face)).is_err() {
                    return;
                }
            }
        });
    }
    tx
}

/// In a browser: one after another, between frames.
#[cfg(target_family = "wasm")]
fn start_workers(dir: PathBuf, out: Sender<Drawn>) -> Sender<(CardId, bool)> {
    use duel_core::plat::web;
    let (tx, rx) = std::sync::mpsc::channel::<(CardId, bool)>();
    wasm_bindgen_futures::spawn_local(async move {
        loop {
            let (id, full) = match rx.try_recv() {
                Ok(job) => job,
                Err(std::sync::mpsc::TryRecvError::Empty) => {
                    web::sleep(30).await;
                    continue;
                }
                Err(std::sync::mpsc::TryRecvError::Disconnected) => return,
            };
            let width = if full { crate::faces::SCREEN_W } else { CARD_TEX_WIDTH };
            let face = crate::faces::fetched(&dir, id, None, width).await.map(|img| {
                let mips = if full { super::gpu::mip_chain(&img) } else { Vec::new() };
                (img, mips)
            });
            if out.send((id, full, face)).is_err() {
                return;
            }
            web::sleep(0).await;
        }
    });
    tx
}

/// Load `<dir>/<stem>.png` or `.jpg`, downscaled to at most `max_w` wide.
fn load_stem(dir: &Path, stem: &str, max_w: Option<u32>) -> Result<RgbaImage, String> {
    for ext in ["png", "jpg", "jpeg"] {
        let p = dir.join(format!("{stem}.{ext}"));
        if p.on_disk() {
            return load_file(&p, max_w);
        }
    }
    Err(format!("missing texture {}/{stem}.png", dir.display()))
}

fn load_file(path: &Path, max_w: Option<u32>) -> Result<RgbaImage, String> {
    // By what it is, not its name: some sigils' icons are WebP named .png.
    let img = duel_core::plat::fs::read(path)
        .and_then(|b| image::ImageReader::new(std::io::Cursor::new(b)).with_guessed_format())
        .map_err(|e| e.to_string())
        .and_then(|r| r.decode().map_err(|e| e.to_string()))
        .map_err(|e| format!("{}: {e}", path.display()))?;
    let img = match max_w {
        Some(w) if img.width() > w => {
            let h = (img.height() as f32 * w as f32 / img.width() as f32).round() as u32;
            img.resize_exact(w, h, FilterType::Triangle)
        }
        _ => img,
    };
    Ok(img.into_rgba8())
}

/// A white disc filling a 256x256 image, with an antialiased edge.
fn disc_image() -> RgbaImage {
    const N: u32 = 256;
    let r = N as f32 / 2.0 - 1.0;
    RgbaImage::from_fn(N, N, |x, y| {
        let (dx, dy) = (x as f32 + 0.5 - N as f32 / 2.0, y as f32 + 0.5 - N as f32 / 2.0);
        let d = (dx * dx + dy * dy).sqrt();
        let a = ((r - d) / 1.5 + 0.5).clamp(0.0, 1.0);
        image::Rgba([255, 255, 255, (a * 255.0).round() as u8])
    })
}

/// Side of the generated coin and die images.
const FX_N: u32 = 256;

/// An image whose pixels are `color(x, y)` (straight RGBA, 0..1) averaged
/// over a 4x4 grid inside each pixel: antialiased edges for shapes given as
/// plain inside/outside tests.
fn supersampled(color: impl Fn(f32, f32) -> [f32; 4]) -> RgbaImage {
    const S: u32 = 4;
    RgbaImage::from_fn(FX_N, FX_N, |x, y| {
        let mut acc = [0.0f32; 4];
        for sy in 0..S {
            for sx in 0..S {
                let c = color(x as f32 + (sx as f32 + 0.5) / S as f32, y as f32 + (sy as f32 + 0.5) / S as f32);
                // Premultiplied while averaging, so edges don't darken.
                for i in 0..3 {
                    acc[i] += c[i] * c[3];
                }
                acc[3] += c[3];
            }
        }
        let n = (S * S) as f32;
        let a = acc[3] / n;
        let ch = |v: f32| ((if a > 0.0 { v / n / a } else { 0.0 }).clamp(0.0, 1.0) * 255.0).round() as u8;
        image::Rgba([ch(acc[0]), ch(acc[1]), ch(acc[2]), (a * 255.0).round() as u8])
    })
}

fn mix(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    let t = t.clamp(0.0, 1.0);
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]
}

/// Whether `(x, y)` is inside the polygon `pts` (even-odd rule).
fn in_polygon(pts: &[(f32, f32)], x: f32, y: f32) -> bool {
    let mut inside = false;
    let mut j = pts.len() - 1;
    for i in 0..pts.len() {
        let ((xi, yi), (xj, yj)) = (pts[i], pts[j]);
        if (yi > y) != (yj > y) && x < (xj - xi) * (y - yi) / (yj - yi) + xi {
            inside = !inside;
        }
        j = i;
    }
    inside
}

/// A gold coin: a bevelled rim, a ring, and a raised star (heads) or a
/// crescent and a dot (tails).
pub(crate) fn coin_image(heads: bool) -> RgbaImage {
    let c = FX_N as f32 / 2.0;
    let r = c - 2.0;
    let gold = [0.98, 0.80, 0.25];
    let deep = [0.62, 0.42, 0.08];
    let light = [1.0, 0.93, 0.62];
    // A five-pointed star, point up.
    let star: Vec<(f32, f32)> = (0..10)
        .map(|i| {
            let a = -std::f32::consts::FRAC_PI_2 + i as f32 * std::f32::consts::PI / 5.0;
            let rr = if i % 2 == 0 { r * 0.5 } else { r * 0.21 };
            (c + rr * a.cos(), c + rr * a.sin())
        })
        .collect();
    supersampled(|x, y| {
        let (dx, dy) = (x - c, y - c);
        let d = (dx * dx + dy * dy).sqrt() / r;
        if d > 1.0 {
            return [0.0; 4];
        }
        // Light from the top left.
        let lit = 0.5 - 0.5 * (dx + dy) / (r * 1.42);
        let base = if d > 0.86 {
            // The rim: a bevel, lit on the top left, dark on the bottom right.
            mix(deep, light, lit * 1.2)
        } else if (0.76..0.8).contains(&d) {
            deep
        } else {
            mix(gold, light, lit * 0.6 - d * 0.25)
        };
        let emblem = if heads {
            in_polygon(&star, x, y)
        } else {
            // A crescent (a disc minus a shifted disc), and a dot beside it.
            let (mx, my) = (dx + r * 0.1, dy);
            let moon = (mx * mx + my * my).sqrt() < r * 0.42;
            let bite = ((mx - r * 0.16).powi(2) + (my + r * 0.06).powi(2)).sqrt() < r * 0.36;
            let dot = ((dx - r * 0.3).powi(2) + (dy + r * 0.24).powi(2)).sqrt() < r * 0.08;
            (moon && !bite) || dot
        };
        let rgb = if emblem { mix(light, deep, 0.15 + lit * 0.2) } else { base };
        [rgb[0], rgb[1], rgb[2], 1.0]
    })
}

/// Where the pips of a die face sit, in units of the face's half-width.
fn pips(n: u8) -> &'static [(f32, f32)] {
    const L: f32 = -0.5;
    const R: f32 = 0.5;
    match n {
        1 => &[(0.0, 0.0)],
        2 => &[(L, L), (R, R)],
        3 => &[(L, L), (0.0, 0.0), (R, R)],
        4 => &[(L, L), (R, L), (L, R), (R, R)],
        5 => &[(L, L), (R, L), (0.0, 0.0), (L, R), (R, R)],
        _ => &[(L, L), (R, L), (L, 0.0), (R, 0.0), (L, R), (R, R)],
    }
}

/// An ivory die face with `n` pips (a red one for 1).
pub(crate) fn die_image(n: u8) -> RgbaImage {
    let c = FX_N as f32 / 2.0;
    let half = c - 4.0;
    let corner = half * 0.3;
    let ivory = [0.98, 0.96, 0.9];
    let shade = [0.78, 0.74, 0.66];
    let pip = if n == 1 { [0.8, 0.1, 0.12] } else { [0.12, 0.1, 0.1] };
    let pip_r = if n == 1 { half * 0.24 } else { half * 0.16 };
    supersampled(|x, y| {
        let (dx, dy) = (x - c, y - c);
        // Signed distance to the rounded square (negative inside).
        let (qx, qy) = (dx.abs() - (half - corner), dy.abs() - (half - corner));
        let outside = (qx.max(0.0).powi(2) + qy.max(0.0).powi(2)).sqrt();
        let sd = outside + qx.max(qy).min(0.0) - corner;
        if sd > 0.0 {
            return [0.0; 4];
        }
        // Darker towards the edge, and on the bottom right.
        let edge = (1.0 + sd / (half * 0.18)).clamp(0.0, 1.0);
        let lit = 0.5 + 0.5 * (dx + dy) / (half * 2.0);
        let mut rgb = mix(ivory, shade, edge * 0.8 + lit * 0.25);
        for &(px, py) in pips(n) {
            let (ex, ey) = (dx - px * half, dy - py * half);
            let d = (ex * ex + ey * ey).sqrt();
            if d < pip_r {
                // A little shading inside the pip, as if hollowed.
                rgb = mix(pip, [0.0, 0.0, 0.0], ((ex + ey) / (pip_r * 2.0) + 0.3).clamp(0.0, 0.5));
            }
        }
        [rgb[0], rgb[1], rgb[2], 1.0]
    })
}

impl Textures {
    /// `skin_dir` holds EDOPro-named textures (`field.png`, `cover.png`, ...);
    /// `img_dir` holds the artwork card faces are drawn from (`crate::faces`).
    pub fn load(skin_dir: &Path, img_dir: &Path, gpu: &mut Gpu) -> Result<Self, String> {
        let up_disc = gpu.upload(&disc_image(), Filter::Smooth);
        let coin = [false, true].map(|h| gpu.upload(&coin_image(h), Filter::Smooth));
        let die = [1, 2, 3, 4, 5, 6].map(|n| gpu.upload(&die_image(n), Filter::Smooth));
        let mut up = |stem: &str, max_w, filter| load_stem(skin_dir, stem, max_w).map(|img| gpu.upload(&img, filter));
        let card = Some(CARD_TEX_WIDTH);
        let cover = up("cover", card, Filter::Crisp)?;
        let cover_opponent = up("cover2", card, Filter::Crisp).unwrap_or(cover);
        Ok(Self {
            bg: up("bg", Some(1920), Filter::Smooth)?,
            field: up("field", None, Filter::Smooth)?,
            cover,
            cover_opponent,
            attack: up("attack", None, Filter::Smooth)?,
            act: up("act", None, Filter::Smooth)?,
            disc: up_disc,
            coin,
            die,
            unknown: up("unknown", card, Filter::Crisp)?,
            cards: HashMap::new(),
            token_arts: HashMap::new(),
            missing: Default::default(),
            full: HashMap::new(),
            full_arts: HashMap::new(),
            asked: Default::default(),
            jobs: None,
            drawn: std::sync::mpsc::channel(),
            files: HashMap::new(),
            icons: HashMap::new(),
            img_dir: img_dir.to_path_buf(),
        })
    }

    /// A card's picture for the screens (its face).
    pub fn card_path(&self, id: CardId) -> ImageSource {
        let id = plain(id);
        crate::paths::card_path(&self.img_dir, id)
    }

    /// Card `id`'s picture as it is on the field: a Token with several
    /// artworks, the one for what summoned it (see [`Textures::card_on_field`]).
    pub fn card_path_on_field(&self, id: CardId, token_from: Option<(CardId, u8)>) -> ImageSource {
        let id = plain(id);
        let art = self.token_arts.get(&id).and_then(|(names, _)| crate::faces::token_art(token_from, names));
        match art {
            Some(a) => crate::paths::card_art_path(&self.img_dir, id, Some(a)),
            None => self.card_path(id),
        }
    }

    /// Draw and cache the faces of these cards, several at once (a card
    /// with no face gets the `unknown` texture).
    pub fn preload(&mut self, ids: impl IntoIterator<Item = CardId>, gpu: &mut Gpu) {
        let mut todo: Vec<CardId> = ids.into_iter().map(plain).filter(|id| !self.cards.contains_key(id) && !self.missing.contains(id)).collect();
        todo.sort_unstable();
        todo.dedup();
        if todo.is_empty() {
            return;
        }
        // In a browser they come as they are ready (`waiting`), but for
        // Tokens, whose other artworks go by what is loaded.
        #[cfg(target_family = "wasm")]
        {
            for &id in &todo {
                self.want_card(id);
            }
            todo.retain(|&id| crate::faces::is_token(id));
        }
        let dir = &self.img_dir;
        // Each face: the card's own, and a Token's other artworks.
        let faces: Vec<(CardId, Option<String>)> =
            todo.iter().flat_map(|&id| std::iter::once((id, None)).chain(crate::faces::token_arts(dir, id).into_iter().map(move |a| (id, Some(a))))).collect();
        #[cfg(target_family = "wasm")]
        let drawn: Vec<(CardId, Option<String>, Option<RgbaImage>)> =
            faces.into_iter().map(|(id, art)| (id, art.clone(), crate::faces::render(dir, id, art.as_deref(), CARD_TEX_WIDTH))).collect();
        #[cfg(not(target_family = "wasm"))]
        let threads = std::thread::available_parallelism().map_or(4, |n| n.get()).min(faces.len());
        #[cfg(not(target_family = "wasm"))]
        let drawn: Vec<(CardId, Option<String>, Option<RgbaImage>)> = std::thread::scope(|s| {
            let jobs: Vec<_> = faces
                .chunks(faces.len().div_ceil(threads))
                .map(|chunk| {
                    s.spawn(move || chunk.iter().map(|(id, art)| (*id, art.clone(), crate::faces::render(dir, *id, art.as_deref(), CARD_TEX_WIDTH))).collect::<Vec<_>>())
                })
                .collect();
            jobs.into_iter().flat_map(|j| j.join().unwrap_or_default()).collect()
        });
        for (id, art, img) in drawn {
            match (art, img) {
                (None, Some(img)) => {
                    self.cards.insert(id, gpu.upload(&img, Filter::Crisp));
                }
                (None, None) => {
                    self.missing.insert(id);
                }
                (Some(art), Some(img)) => {
                    let tex = gpu.upload(&img, Filter::Crisp);
                    let (names, texs) = self.token_arts.entry(id).or_default();
                    names.push(art);
                    texs.push(tex);
                }
                (Some(_), None) => {}
            }
        }
    }

    /// The full-size face of a card, drawn on first use.
    #[cfg(test)]
    pub fn full(&mut self, id: CardId, gpu: &mut Gpu) -> TexId {
        let id = plain(id);
        if let Some(&t) = self.full.get(&id) {
            return t;
        }
        let t = match crate::faces::render(&self.img_dir, id, None, crate::faces::SCREEN_W) {
            Some(img) => gpu.upload(&img, Filter::Smooth),
            None => self.unknown,
        };
        self.full.insert(id, t);
        t
    }

    /// Queue a face to be drawn off the main thread (once): a face takes
    /// ~100 ms, and drawn as it was shown it froze the frame.
    fn ask(&mut self, id: CardId, full: bool) {
        let id = plain(id);
        if !self.asked.insert((id, full)) {
            return;
        }
        if self.jobs.is_none() {
            self.jobs = Some(start_workers(self.img_dir.clone(), self.drawn.0.clone()));
        }
        if let Some(jobs) = &self.jobs {
            let _ = jobs.send((id, full));
        }
    }

    /// Start drawing card `id`'s full-size face off the main thread. It
    /// arrives with [`Textures::take_drawn`].
    pub fn want_full(&mut self, id: CardId) {
        let id = plain(id);
        if !self.full.contains_key(&id) {
            self.ask(id, true);
        }
    }

    /// Start drawing card `id`'s field-sized face off the main thread (a
    /// Token's, with its other artworks, is drawn when it is first shown).
    pub fn want_card(&mut self, id: CardId) {
        let id = plain(id);
        if !self.cards.contains_key(&id) && !self.missing.contains(&id) && !crate::faces::is_token(id) {
            self.ask(id, false);
        }
    }

    /// Upload the faces drawn off the main thread since the last call;
    /// whether there were any.
    pub fn take_drawn(&mut self, gpu: &mut Gpu) -> bool {
        let unknown = self.unknown;
        let mut any = false;
        while let Ok((id, full, face)) = self.drawn.1.try_recv() {
            any = true;
            let _s = duel_core::prof::span("scene.upload_face");
            match (full, face) {
                (true, Some((img, mips))) => {
                    self.full.entry(id).or_insert_with(|| gpu.upload_mipped(&img, &mips));
                }
                (true, None) => {
                    self.full.entry(id).or_insert(unknown);
                }
                (false, Some((img, _))) => {
                    self.cards.entry(id).or_insert_with(|| gpu.upload(&img, Filter::Crisp));
                }
                (false, None) => {
                    self.missing.insert(id);
                }
            }
        }
        any
    }

    /// Card `id`'s full-size face if it is ready, else (while it is drawn
    /// off the main thread) its field-sized one, or the back if that isn't
    /// drawn either: no frame waits for it.
    pub fn full_soon(&mut self, id: CardId, gpu: &mut Gpu) -> TexId {
        let id = plain(id);
        self.take_drawn(gpu);
        if let Some(&t) = self.full.get(&id) {
            return t;
        }
        self.want_full(id);
        self.shown_card(id)
    }

    /// Card `id`'s field-sized face if it is drawn, else the back while it
    /// is drawn off the main thread.
    pub fn card_soon(&mut self, id: CardId, gpu: &mut Gpu) -> TexId {
        let id = plain(id);
        self.take_drawn(gpu);
        if crate::faces::is_token(id) {
            self.preload([id], gpu);
        }
        self.want_card(id);
        self.shown_card(id)
    }

    /// The field-sized face if drawn; the back while it may still come.
    fn shown_card(&self, id: CardId) -> TexId {
        let id = plain(id);
        match self.cards.get(&id) {
            Some(&t) => t,
            None if self.missing.contains(&id) => self.unknown,
            None => self.cover,
        }
    }

    /// The full-size face of card `id` as it is on the field: a Token with
    /// several artworks, the one for what summoned it (see
    /// [`Textures::card_on_field`]).
    pub fn full_on_field(&mut self, id: CardId, token_from: Option<(CardId, u8)>, gpu: &mut Gpu) -> TexId {
        let id = plain(id);
        let art = self.token_arts.get(&id).and_then(|(names, _)| crate::faces::token_art(token_from, names).map(str::to_string));
        let Some(art) = art else { return self.full_soon(id, gpu) };
        let key = (id, art);
        if let Some(&t) = self.full_arts.get(&key) {
            return t;
        }
        let t = match crate::faces::render(&self.img_dir, id, Some(&key.1), crate::faces::SCREEN_W) {
            Some(img) => gpu.upload(&img, Filter::Smooth),
            None => self.unknown,
        };
        self.full_arts.insert(key, t);
        t
    }

    /// The full-size face of a card if it has been drawn ([`Textures::full`]),
    /// else its field-sized face.
    pub fn full_or_card(&self, id: CardId) -> TexId {
        let id = plain(id);
        self.full.get(&id).copied().unwrap_or_else(|| self.card(id))
    }

    /// Card `id`'s artwork alone, loaded on first use.
    pub fn art(&mut self, id: CardId, gpu: &mut Gpu) -> Option<TexId> {
        let id = plain(id);
        let path = self.img_dir.join(format!("{id}.jpg"));
        self.file(&path, gpu)
    }

    /// The picture at `path`, loaded on first use (`None`: not there).
    pub fn file(&mut self, path: &Path, gpu: &mut Gpu) -> Option<TexId> {
        if let Some(&t) = self.files.get(path) {
            return t;
        }
        let t = load_file(path, None).ok().map(|img| gpu.upload(&img, Filter::Smooth));
        self.files.insert(path.to_path_buf(), t);
        t
    }

    /// Sigils' icons (their files) as their medals show them, loaded on
    /// first use, several at once: in colour, and in grey for one used up
    /// or sealed. `None`: not there.
    pub fn medals(&mut self, paths: &[Option<PathBuf>], gpu: &mut Gpu) -> Vec<Option<Icon>> {
        let mut todo: Vec<&PathBuf> = paths.iter().flatten().filter(|p| !self.icons.contains_key(*p)).collect();
        todo.sort_unstable();
        todo.dedup();
        if !todo.is_empty() {
            #[cfg(not(target_family = "wasm"))]
            let threads = std::thread::available_parallelism().map_or(4, |n| n.get()).min(todo.len());
            let load = |p: &PathBuf| {
                let color = load_file(p, Some(MEDAL_TEX)).ok()?;
                let mut grey = color.clone();
                for q in grey.pixels_mut() {
                    let [r, g, b, _] = q.0;
                    let l = ((r as u32 * 54 + g as u32 * 183 + b as u32 * 19) >> 8) as u8;
                    q.0[..3].fill(l);
                }
                Some([color, grey].map(|i| (super::gpu::mip_chain(&i), i)))
            };
            #[cfg(target_family = "wasm")]
            let drawn: Vec<_> = todo.iter().map(|p| load(p)).collect();
            #[cfg(not(target_family = "wasm"))]
            let drawn: Vec<_> = std::thread::scope(|s| {
                let jobs: Vec<_> = todo.chunks(todo.len().div_ceil(threads)).map(|c| s.spawn(move || c.iter().map(|p| load(p)).collect::<Vec<_>>())).collect();
                jobs.into_iter().flat_map(|j| j.join().unwrap_or_default()).collect()
            });
            for (path, imgs) in todo.into_iter().zip(drawn) {
                let icon = imgs.map(|imgs| {
                    let aspect = imgs[0].1.width() as f32 / imgs[0].1.height().max(1) as f32;
                    let [color, grey] = imgs.map(|(mips, i)| gpu.upload_mipped(&i, &mips));
                    Icon { color, grey, aspect }
                });
                self.icons.insert(path.clone(), icon);
            }
        }
        paths.iter().map(|p| self.icons.get(p.as_ref()?).copied().flatten()).collect()
    }

    /// Faces asked for are still to come and the scene should be drawn
    /// again for them. Not on a computer: what the field shows was drawn
    /// before it is shown (`preload`).
    pub fn waiting(&self) -> bool {
        cfg!(target_family = "wasm") && self.asked.iter().any(|(id, full)| if *full { !self.full.contains_key(id) } else { !self.cards.contains_key(id) && !self.missing.contains(id) })
    }

    pub fn card(&self, id: CardId) -> TexId {
        let id = plain(id);
        #[cfg(target_family = "wasm")]
        if self.asked.contains(&(id, false)) {
            return self.shown_card(id);
        }
        self.cards.get(&id).copied().unwrap_or(self.unknown)
    }

    /// Card `id`'s face on the field: a Token with several artworks shows
    /// the one for what summoned it (`FieldCard::token_from`).
    pub fn card_on_field(&self, id: CardId, token_from: Option<(CardId, u8)>) -> TexId {
        let id = plain(id);
        let Some((names, texs)) = self.token_arts.get(&id) else { return self.card(id) };
        match crate::faces::token_art(token_from, names).and_then(|a| names.iter().position(|n| n == a)) {
            Some(i) => texs[i],
            None => self.card(id),
        }
    }

    /// Distinct handles with no GPU behind them, for build-stage tests.
    #[cfg(test)]
    pub fn fake() -> Self {
        let id = TexId::fake;
        Self {
            bg: id(1),
            field: id(2),
            cover: id(3),
            cover_opponent: id(4),
            attack: id(5),
            unknown: id(7),
            act: id(8),
            disc: id(9),
            coin: [id(10), id(11)],
            die: [id(12), id(13), id(14), id(15), id(16), id(17)],
            cards: HashMap::new(),
            token_arts: HashMap::new(),
            missing: Default::default(),
            full: HashMap::new(),
            full_arts: HashMap::new(),
            asked: Default::default(),
            jobs: None,
            drawn: std::sync::mpsc::channel(),
            files: HashMap::new(),
            icons: HashMap::new(),
            img_dir: PathBuf::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generated_coin_and_dice_are_opaque_inside_and_clear_outside() {
        for img in [coin_image(true), coin_image(false), die_image(1), die_image(6)] {
            assert_eq!(img.dimensions(), (FX_N, FX_N));
            assert_eq!(img.get_pixel(1, 1)[3], 0, "corner is clear");
            assert_eq!(img.get_pixel(FX_N / 2, FX_N / 2 + 40)[3], 255, "middle is solid");
        }
        // The two coin faces differ, and so do the die faces.
        assert_ne!(coin_image(true), coin_image(false));
        assert_ne!(die_image(2), die_image(3));
    }
}
