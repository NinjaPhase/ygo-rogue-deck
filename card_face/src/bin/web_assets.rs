//! What the game needs ready-made to run in a browser (`tools/web.py`,
//! docs/WEB.md): its cards without SQLite, and every face drawn, since a
//! browser is slow to draw one.
//!
//!     cargo run -p card_face --bin web-assets -- OUT
//!
//! Run from the repo's root. Writes `OUT/assets/data/cards/cards.cbor` and
//! `OUT/faces/<id>.jpg` (`<id>_<art>.jpg`). A face newer than all it is
//! drawn from is left alone.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::SystemTime;

use card_face::Parts;
use duel_core::{CardData, CardDb, CardId};
use image::codecs::jpeg::JpegEncoder;
use image::imageops::{self, FilterType};

/// As wide as the screens show a face (`faces::SCREEN_W` in `ui`).
const WIDTH: u32 = 610;
const QUALITY: u8 = 88;

fn time(p: &Path) -> SystemTime {
    std::fs::metadata(p).and_then(|m| m.modified()).unwrap_or(SystemTime::UNIX_EPOCH)
}

/// The newest file under `dir`.
fn newest(dir: &Path) -> SystemTime {
    let entries = std::fs::read_dir(dir).into_iter().flatten().flatten();
    entries.map(|e| if e.path().is_dir() { newest(&e.path()) } else { time(&e.path()) }).max().unwrap_or(SystemTime::UNIX_EPOCH)
}

fn main() {
    let out = PathBuf::from(std::env::args().nth(1).expect("usage: web-assets OUT"));
    let (db_path, parts_dir, art_dir) = (Path::new("assets/data/cards/cards.db"), Path::new("assets/img/card_face"), Path::new("assets/img/cards_cropped"));
    let db = CardDb::load_cards(db_path).expect("the card database");
    let data = out.join("assets/data/cards");
    std::fs::create_dir_all(&data).expect("the output folder");
    std::fs::write(data.join("cards.cbor"), db.snapshot()).expect("cards.cbor");

    let faces = out.join("faces");
    std::fs::create_dir_all(&faces).expect("the faces' folder");
    let tokens = duel_core::rogue::custom_tokens("assets/data/rogue").expect("the sigils' Tokens");
    let tokens: HashMap<CardId, &CardData> = tokens.iter().map(|t| (t.id, t)).collect();
    // What every face is drawn from.
    let shared = [time(db_path), newest(parts_dir), std::env::current_exe().map(|e| time(&e)).unwrap_or(SystemTime::UNIX_EPOCH)].into_iter().max().unwrap();
    let mut todo: Vec<(PathBuf, PathBuf, &CardData)> = Vec::new();
    for e in std::fs::read_dir(art_dir).expect("the card art (see the README)").flatten() {
        let art = e.path();
        let Some(stem) = art.file_stem().and_then(|s| s.to_str()).filter(|_| art.extension().is_some_and(|x| x == "jpg")) else { continue };
        let Some(id) = stem.split('_').next().and_then(|s| s.parse::<CardId>().ok()) else { continue };
        let Some(card) = db.get(id).or_else(|| tokens.get(&id).copied()) else { continue };
        let to = faces.join(format!("{stem}.jpg"));
        if time(&to) < shared.max(time(&art)) {
            todo.push((art, to, card));
        }
    }
    let (next, failed) = (AtomicUsize::new(0), AtomicUsize::new(0));
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get()).saturating_sub(2).max(1);
    std::thread::scope(|s| {
        for _ in 0..threads {
            s.spawn(|| {
                let mut parts = Parts::load(parts_dir).expect("the faces' parts");
                while let Some((art, to, card)) = todo.get(next.fetch_add(1, Ordering::Relaxed)) {
                    let drawn = image::open(art).map_err(|e| e.to_string()).and_then(|a| parts.render(card, &a.to_rgba8())).and_then(|face| {
                        let h = (WIDTH as f32 * card_face::HEIGHT as f32 / card_face::WIDTH as f32).round() as u32;
                        let face = imageops::resize(&face, WIDTH, h, FilterType::Triangle);
                        let mut jpg = Vec::new();
                        JpegEncoder::new_with_quality(&mut jpg, QUALITY).encode_image(&image::DynamicImage::ImageRgba8(face).to_rgb8()).map_err(|e| e.to_string())?;
                        std::fs::write(to, jpg).map_err(|e| e.to_string())
                    });
                    if let Err(e) = drawn {
                        eprintln!("{}: {e}", art.display());
                        failed.fetch_add(1, Ordering::Relaxed);
                    }
                }
            });
        }
    });
    println!("{} cards; {} faces drawn, {} failed", db.len(), todo.len(), failed.into_inner());
}
