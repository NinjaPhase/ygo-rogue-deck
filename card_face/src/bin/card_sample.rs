//! `card-sample [--art DIR] [--out DIR] [ID ...]`: draws card faces (a
//! sample set covering every frame and Spell/Trap type, or the cards given)
//! next to their real card images, for checking the look.
//!
//! - `--art`: the card images the artwork is cut from (`<id>.jpg` or
//!   `.png`, full cards or square artworks); default `assets/img/cards_cropped`.
//! - `--real`: the real card images for the sheet; default the `--art` folder.
//! - `--out`: where `<id>.png` and `sheet.png` (real | drawn) go; default
//!   `target/card_sample`.
//! - `--parts`: the face's parts; default `assets/img/card_face`.
//!
//! Run from the repo root: `cargo run -p card_face --release --bin card-sample`.

use std::path::{Path, PathBuf};
use std::time::Instant;

use card_face::{Parts, artwork};
use duel_core::{CardDb, CardId};
use image::imageops::{self, FilterType};
use image::{Rgba, RgbaImage};

/// One of each: Normal, Effect (Flip), Fusion, Ritual, Toon, Union, Token,
/// long effect text, and Spells/Traps of every type.
const SAMPLE: &[CardId] = &[
    46986414, // Dark Magician: Normal
    31560081, // Magician of Faith: Flip Effect
    66889139, // Gaia the Dragon Champion: Fusion
    3627449,  // Skull Guardian: Ritual
    15270885, // Toon Goblin Attack Force: Toon
    12965761, // Des Dendle: Union
    15341822, // Fluff Token: Token
    8581705,  // Infernalqueen Archfiend: long effect text
    83764718, // Monster Reborn: Normal Spell
    295517,   // A Legendary Ocean: Field Spell
    1689516,  // The Big March of Animals: Quick-Play Spell
    403847,   // The A. Forces: Continuous Spell
    44095762, // Mirror Force: Normal Trap
    2926176,  // Curse of Royal: Counter Trap
];

fn picture(dir: &Path, id: CardId) -> Option<PathBuf> {
    ["jpg", "png"].iter().map(|e| dir.join(format!("{id}.{e}"))).find(|p| p.exists())
}

fn main() {
    let mut args = std::env::args().skip(1);
    let (mut art, mut out, mut parts) = (PathBuf::from("assets/img/cards_cropped"), PathBuf::from("target/card_sample"), PathBuf::from("assets/img/card_face"));
    let mut real_dir: Option<PathBuf> = None;
    let mut ids: Vec<CardId> = Vec::new();
    while let Some(a) = args.next() {
        match a.as_str() {
            "--art" => art = args.next().expect("--art DIR").into(),
            "--real" => real_dir = Some(args.next().expect("--real DIR").into()),
            "--out" => out = args.next().expect("--out DIR").into(),
            "--parts" => parts = args.next().expect("--parts DIR").into(),
            id => ids.push(id.parse().unwrap_or_else(|_| panic!("not a card id: {id}"))),
        }
    }
    if ids.is_empty() {
        ids = SAMPLE.to_vec();
    }
    let db = CardDb::load(std::env::var("DUEL_CARDS").unwrap_or_else(|_| "assets/data/cards/cards.db".into())).expect("the card database");
    let mut parts = match Parts::load(&parts) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("card-sample: {e} (the parts are in the art download)");
            std::process::exit(1);
        }
    };
    std::fs::create_dir_all(&out).expect("the output folder");

    // A sheet of real | drawn pairs, four pairs a row.
    let (tw, th, gap, per_row) = (300u32, 437u32, 24u32, 4u32);
    let rows = (ids.len() as u32).div_ceil(per_row);
    let mut sheet = RgbaImage::from_pixel(gap + per_row * (2 * tw + 6 + gap), gap + rows * (th + gap), Rgba([24, 26, 30, 255]));
    let started = Instant::now();
    let mut drawn = 0;
    for (k, &id) in ids.iter().enumerate() {
        let (Some(c), Some(pic)) = (db.get(id), picture(&art, id)) else {
            eprintln!("{id}: no card or no picture of it, skipped");
            continue;
        };
        let source = image::open(&pic).expect("a card picture").to_rgba8();
        let real = match real_dir.as_deref().and_then(|d| picture(d, id)) {
            Some(p) => image::open(p).expect("a card picture").to_rgba8(),
            None => source.clone(),
        };
        let t = Instant::now();
        let face = match parts.render(c, &artwork(&source)) {
            Ok(f) => f,
            Err(e) => {
                eprintln!("{id}: {e}");
                continue;
            }
        };
        let ms = t.elapsed().as_millis();
        face.save(out.join(format!("{id}.png"))).expect("write the face");
        println!("{id} {} ({ms} ms)", c.name);
        drawn += 1;
        let (x, y) = (gap + (k as u32 % per_row) * (2 * tw + 6 + gap), gap + (k as u32 / per_row) * (th + gap));
        imageops::overlay(&mut sheet, &imageops::resize(&real, tw, th, FilterType::Lanczos3), x as i64, y as i64);
        imageops::overlay(&mut sheet, &imageops::resize(&face, tw, th, FilterType::Lanczos3), (x + tw + 6) as i64, y as i64);
    }
    sheet.save(out.join("sheet.png")).expect("write the sheet");
    println!("{drawn} faces and sheet.png in {} ({:.1}s)", out.display(), started.elapsed().as_secs_f32());
}
