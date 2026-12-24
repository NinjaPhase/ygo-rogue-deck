//! Card faces drawn from their parts: the card's artwork, frame layers and
//! icons, and its name, type, text and stats in the TCG fonts.
//!
//! The look is ygocarder's (github.com/lauqerm/ygocarder): its frame layers
//! and its layout numbers (`src/model/canvas.ts`, `coordinate-data.tsx`,
//! `font-data-*.ts`), with a smaller type line and ygo-fabrica's ATK/DEF
//! (`scripts/composer/modes/proxy/layout.lua`). Everything is in the
//! 813 x 1185 pixels of a full card.
//!
//! The parts are in the art download, not the repo (`assets/img/card_face/`):
//! `frame/`, `background/`, `attribute/`, `subfamily/` and `fonts/`.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use duel_core::CardData;
use duel_core::card::{CardKind, Subtype};
use image::imageops::{self, FilterType};
use image::{Rgba, RgbaImage};

/// A face's size.
pub const WIDTH: u32 = 813;
pub const HEIGHT: u32 = 1185;
/// The artwork's box on a face.
pub const ART: (i64, i64, u32) = (100, 219, 614);
/// Where the artwork is on a full card image of this size (for cutting it out).
pub const ART_ON_CARD: (u32, u32, u32) = (100, 218, 613);

// ------------------------------------------------------------------ fonts

#[derive(Clone, Copy)]
enum Face {
    Name,
    Type,
    Effect,
    Lore,
    Stats,
}

impl Face {
    const ALL: [(Face, &'static str); 5] = [
        (Face::Name, "name.ttf"),
        (Face::Type, "type.ttf"),
        (Face::Effect, "effect.ttf"),
        (Face::Lore, "lore.otf"),
        (Face::Stats, "stats.ttf"),
    ];
}

struct Fonts(Vec<fontdue::Font>);

impl Fonts {
    fn get(&self, f: Face) -> &fontdue::Font {
        &self.0[f as usize]
    }
}

/// How a line of text is set.
#[derive(Clone, Copy)]
struct Set {
    face: Face,
    px: f32,
    /// Added after each letter, in pixels.
    track: f32,
    /// The widest the line may be: it's squeezed to fit.
    max_w: Option<f32>,
    align: Align,
    /// `y` is the line's top (its ascent), not its baseline.
    top: bool,
    color: [u8; 3],
}

#[derive(Clone, Copy, PartialEq)]
enum Align {
    Left,
    Right,
}

const fn set(face: Face, px: f32) -> Set {
    Set { face, px, track: 0.0, max_w: None, align: Align::Left, top: false, color: [0, 0, 0] }
}

/// Each letter's pen position and the line's width (kerning and tracking in).
fn layout(font: &fontdue::Font, s: &str, px: f32, track: f32) -> (Vec<(char, f32)>, f32) {
    let mut pen = 0.0;
    let mut out = Vec::with_capacity(s.len());
    let mut prev: Option<char> = None;
    for (i, ch) in s.chars().enumerate() {
        if let Some(p) = prev {
            pen += font.horizontal_kern(p, ch, px).unwrap_or(0.0);
        }
        if i > 0 {
            pen += track;
        }
        out.push((ch, pen));
        pen += font.metrics(ch, px).advance_width;
        prev = Some(ch);
    }
    (out, pen)
}

fn width(font: &fontdue::Font, s: &str, px: f32) -> f32 {
    layout(font, s, px, 0.0).1
}

/// Draw one line at (x, y); returns its drawn width.
fn draw(img: &mut RgbaImage, fonts: &Fonts, s: &str, x: f32, y: f32, st: &Set) -> f32 {
    if s.is_empty() {
        return 0.0;
    }
    let font = fonts.get(st.face);
    let (pens, w) = layout(font, s, st.px, st.track);
    let scale = match st.max_w {
        Some(m) if w > m => m / w,
        _ => 1.0,
    };
    let lm = font.horizontal_line_metrics(st.px).expect("a horizontal font");
    let baseline = if st.top { y + lm.ascent } else { y };
    // The line's coverage at full width, then squeezed into place.
    let pad = 4i32;
    let top = (baseline - lm.ascent).floor() as i32 - pad;
    let (bw, bh) = (w.ceil() as i32 + pad * 2 + 2, (lm.ascent - lm.descent).ceil() as i32 + pad * 2 + 2);
    let mut cov = vec![0f32; (bw * bh) as usize];
    for (ch, pen) in pens {
        let (m, bitmap) = font.rasterize(ch, st.px);
        let gx = pad + (pen + m.xmin as f32).round() as i32;
        let gy = (baseline - (m.height as f32 + m.ymin as f32)).round() as i32 - top;
        for row in 0..m.height {
            for col in 0..m.width {
                let (cx, cy) = (gx + col as i32, gy + row as i32);
                if cx >= 0 && cy >= 0 && cx < bw && cy < bh {
                    let c = &mut cov[(cy * bw + cx) as usize];
                    *c = (*c + bitmap[row * m.width + col] as f32 / 255.0).min(1.0);
                }
            }
        }
    }
    let shown = w * scale;
    let left = match st.align {
        Align::Left => x,
        Align::Right => x - shown,
    };
    let x0 = left - pad as f32 * scale;
    let out_w = (bw as f32 * scale).ceil() as i32;
    for oy in 0..bh {
        for ox in 0..out_w {
            // The source span this output pixel covers (a box filter).
            let (s0, s1) = (ox as f32 / scale, (ox + 1) as f32 / scale);
            let mut a = 0.0;
            let mut sx = s0;
            while sx < s1 {
                let next = (sx.floor() + 1.0).min(s1);
                let i = sx.floor() as i32;
                if i >= 0 && i < bw {
                    a += cov[(oy * bw + i) as usize] * (next - sx);
                }
                sx = next;
            }
            a *= scale;
            if a <= 0.0 {
                continue;
            }
            let (px, py) = ((x0.round() as i32) + ox, top + oy);
            if px >= 0 && py >= 0 && (px as u32) < img.width() && (py as u32) < img.height() {
                blend(img.get_pixel_mut(px as u32, py as u32), st.color, a.min(1.0));
            }
        }
    }
    shown
}

fn blend(p: &mut Rgba<u8>, c: [u8; 3], a: f32) {
    for i in 0..3 {
        p.0[i] = (p.0[i] as f32 * (1.0 - a) + c[i] as f32 * a).round() as u8;
    }
}

/// The text's lines in `max_w` pixels; each paragraph's last is marked.
fn wrap(font: &fontdue::Font, text: &str, px: f32, max_w: f32) -> Vec<(String, bool)> {
    let mut lines = Vec::new();
    for para in text.split('\n') {
        let mut line = String::new();
        for word in para.split_whitespace() {
            let test = if line.is_empty() { word.to_string() } else { format!("{line} {word}") };
            if !line.is_empty() && width(font, &test, px) > max_w {
                lines.push((std::mem::replace(&mut line, word.to_string()), false));
            } else {
                line = test;
            }
        }
        lines.push((line, true));
    }
    lines
}

/// The text in the box, at the largest (size, line height) of `sizes`
/// that fits `max_h`, justified but for each paragraph's last line.
#[allow(clippy::too_many_arguments)]
fn paragraph(img: &mut RgbaImage, fonts: &Fonts, face: Face, text: &str, sizes: &[(f32, f32)], x: f32, first_baseline: f32, max_w: f32, max_h: f32) {
    let font = fonts.get(face);
    let mut chosen = sizes[sizes.len() - 1];
    for &(px, lh) in sizes {
        if wrap(font, text, px, max_w).len() as f32 * lh <= max_h {
            chosen = (px, lh);
            break;
        }
    }
    let (px, lh) = chosen;
    let st = set(face, px);
    for (n, (line, last)) in wrap(font, text, px, max_w).iter().enumerate() {
        let y = first_baseline + n as f32 * lh;
        let words: Vec<&str> = line.split(' ').collect();
        if !last && words.len() > 1 {
            let gap = (max_w - words.iter().map(|w| width(font, w, px)).sum::<f32>()) / (words.len() - 1) as f32;
            let mut wx = x;
            for w in words {
                draw(img, fonts, w, wx, y, &st);
                wx += width(font, w, px) + gap;
            }
        } else {
            draw(img, fonts, line, x, y, &st);
        }
    }
}

// ------------------------------------------------------------------ cards

fn frame_of(c: &CardData) -> &'static str {
    match c.kind {
        CardKind::Spell => "spell",
        CardKind::Trap => "trap",
        // A sigil has no card.
        CardKind::Sigil => "normal",
        CardKind::Monster => {
            let has = |s| c.subtypes.contains(&s);
            if has(Subtype::Fusion) {
                "fusion"
            } else if has(Subtype::Ritual) {
                "ritual"
            } else if has(Subtype::Token) {
                "token"
            } else if has(Subtype::Effect) {
                "effect"
            } else {
                "normal"
            }
        }
    }
}

fn subtype_word(s: Subtype) -> &'static str {
    match s {
        Subtype::Normal => "Normal",
        Subtype::Effect => "Effect",
        Subtype::Fusion => "Fusion",
        Subtype::Ritual => "Ritual",
        Subtype::Continuous => "Continuous",
        Subtype::Equip => "Equip",
        Subtype::Field => "Field",
        Subtype::QuickPlay => "Quick-Play",
        Subtype::Counter => "Counter",
        Subtype::Flip => "Flip",
        Subtype::Token => "Token",
        Subtype::Toon => "Toon",
        Subtype::Union => "Union",
        Subtype::Spirit => "Spirit",
    }
}

/// Where a subtype goes in the type line: printed order.
fn subtype_rank(s: Subtype) -> usize {
    [Subtype::Fusion, Subtype::Ritual, Subtype::Token, Subtype::Toon, Subtype::Spirit, Subtype::Union, Subtype::Flip, Subtype::Normal, Subtype::Effect]
        .iter()
        .position(|&t| t == s)
        .unwrap_or(9)
}

/// "[Spellcaster/Flip/Effect]".
pub fn type_line(c: &CardData) -> String {
    let race: Vec<String> = c
        .race
        .as_deref()
        .unwrap_or("")
        .split('_')
        .map(|w| {
            let mut cs = w.chars();
            cs.next().map(|f| f.to_uppercase().chain(cs).collect()).unwrap_or_default()
        })
        .collect();
    let mut subs = c.subtypes.clone();
    if subs.contains(&Subtype::Token) {
        subs.retain(|s| *s != Subtype::Normal); // "[Plant/Token]"
    }
    subs.sort_by_key(|s| subtype_rank(*s));
    let mut words = vec![race.join("-")];
    words.extend(subs.iter().map(|s| subtype_word(*s).to_string()));
    format!("[{}]", words.join("/"))
}

/// The Spell/Trap type's icon (`subfamily-<name>.png`).
fn st_icon(c: &CardData) -> Option<&'static str> {
    c.subtypes.iter().find_map(|s| match s {
        Subtype::Continuous => Some("continuous"),
        Subtype::Equip => Some("equip"),
        Subtype::Field => Some("field"),
        Subtype::QuickPlay => Some("quick-play"),
        Subtype::Counter => Some("counter"),
        Subtype::Ritual => Some("ritual"),
        _ => None,
    })
}

/// A Normal Monster's lore in quotes, a ruling after it ("(This card is
/// always treated as ...)") on its own line outside them.
pub fn lore(text: &str) -> String {
    let (lore, rule) = match text.find("(This card") {
        Some(i) => (text[..i].trim(), Some(&text[i..])),
        None => (text.trim(), None),
    };
    let lore = if lore.is_empty() || lore.starts_with(['"', '\u{201c}']) { lore.to_string() } else { format!("\u{201c}{lore}\u{201d}") };
    match rule {
        Some(r) => format!("{lore}\n{r}"),
        None => lore,
    }
}

// ------------------------------------------------------------------ faces

/// Everything a face is drawn from, loaded once.
pub struct Parts {
    dir: PathBuf,
    fonts: Fonts,
    images: HashMap<String, RgbaImage>,
}

fn open(path: &Path) -> Result<RgbaImage, String> {
    #[cfg(target_family = "wasm")]
    let img = duel_core::plat::fs::read(path).map_err(image::ImageError::IoError).and_then(|b| image::load_from_memory(&b));
    #[cfg(not(target_family = "wasm"))]
    let img = image::open(path);
    Ok(img.map_err(|e| format!("{}: {e}", path.display()))?.to_rgba8())
}

impl Parts {
    /// The parts in `dir` (`assets/img/card_face`).
    pub fn load(dir: impl Into<PathBuf>) -> Result<Self, String> {
        let dir = dir.into();
        let mut fonts = Vec::new();
        for (_, file) in Face::ALL {
            let path = dir.join("fonts").join(file);
            let bytes = duel_core::plat::fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))?;
            fonts.push(fontdue::Font::from_bytes(bytes, fontdue::FontSettings::default()).map_err(|e| format!("{}: {e}", path.display()))?);
        }
        Ok(Self { dir, fonts: Fonts(fonts), images: HashMap::new() })
    }

    /// The image `rel`, loaded on first use.
    fn image(&mut self, rel: &str) -> Result<&RgbaImage, String> {
        if !self.images.contains_key(rel) {
            let img = open(&self.dir.join(rel))?;
            self.images.insert(rel.to_string(), img);
        }
        Ok(&self.images[rel])
    }

    fn put(&mut self, img: &mut RgbaImage, rel: &str, x: i64, y: i64) -> Result<(), String> {
        let layer = self.image(rel)?;
        imageops::overlay(img, layer, x, y);
        Ok(())
    }

    /// Card `c`'s face with artwork `art` (any size; it's fitted to the box).
    pub fn render(&mut self, c: &CardData, art: &RgbaImage) -> Result<RgbaImage, String> {
        let fr = frame_of(c);
        let mut img = self.image(&format!("frame/frame-{fr}.png"))?.clone();
        self.put(&mut img, &format!("background/background-name-{fr}.png"), 0, 0)?;
        self.put(&mut img, &format!("background/background-text-{fr}.png"), 35 + 19, 860 + 24)?;
        let (ax, ay, aw) = ART;
        imageops::overlay(&mut img, &imageops::resize(art, aw, aw, FilterType::Lanczos3), ax, ay);
        self.put(&mut img, "frame/card-border-normal.png", 0, 0)?;
        self.put(&mut img, "frame/effect-border-normal.png", 35, 860)?;
        self.put(&mut img, "frame/art-border-normal.png", 60, 170)?;
        self.put(&mut img, "frame/frame-border-normal.png", 0, 0)?;
        self.put(&mut img, "frame/name-border-normal.png", 0, 0)?;
        let att = match c.kind {
            CardKind::Monster => c.attribute.clone().unwrap_or_default(),
            CardKind::Spell => "spell".into(),
            CardKind::Trap => "trap".into(),
            CardKind::Sigil => String::new(),
        };
        // A missing attribute (a Token without one) is left off.
        let _ = self.put(&mut img, &format!("attribute/attr-tcg-{att}.png"), 680, 55);

        let fonts = &self.fonts;
        let light = matches!(fr, "spell" | "trap");
        let name = Set { track: 91.0 * 0.015, max_w: Some(608.0), color: if light { [255; 3] } else { [0; 3] }, ..set(Face::Name, 91.0) };
        draw(&mut img, fonts, &c.name, 63.0, 116.0, &name);

        if c.is_monster() {
            let ty = Set { track: 27.6 * -0.03, max_w: Some(684.5), ..set(Face::Type, 27.6) };
            draw(&mut img, fonts, &type_line(c), 62.5, 920.0, &ty);
            let effect = [(24.5, 24.7), (19.28, 21.3), (17.78, 18.9), (15.46, 16.8), (12.99, 15.0)];
            if c.subtypes.contains(&Subtype::Normal) && !c.is_token() {
                let mut sizes = effect;
                sizes[0] = (22.0, 22.6); // lore is set a size smaller
                paragraph(&mut img, fonts, Face::Lore, &lore(&c.text), &sizes, 65.0, 920.8 + 24.7, 684.0, 152.0);
            } else {
                paragraph(&mut img, fonts, Face::Effect, &c.text, &effect, 65.0, 920.8 + 24.7, 684.0, 152.0);
            }
            // ygo-fabrica's ATK/DEF: its 'values' font at 8.5 pt, 300 dpi.
            let px = 8.5 * 300.0 / 72.0;
            let label = Set { top: true, ..set(Face::Stats, px) };
            let num = Set { align: Align::Right, ..label };
            let stat = |v: i32| if v < 0 { "?".to_string() } else { v.to_string() };
            draw(&mut img, fonts, "ATK/", 442.0, 1085.0, &label);
            draw(&mut img, fonts, &stat(c.atk), 586.0, 1085.0, &num);
            draw(&mut img, fonts, "DEF/", 610.0, 1085.0, &label);
            draw(&mut img, fonts, &stat(c.def), 750.0, 1085.0, &num);
            let n = c.level.min(12) as i64;
            for i in 0..n {
                self.put(&mut img, "subfamily/subfamily-level.png", 728 - 50 - 54 * i, 145)?;
            }
            self.put(&mut img, "frame/frame-stat-border.png", 0, 1070)?;
        } else {
            // "[SPELL CARD]", the type's icon before the "]".
            let label = Set { track: 44.5 * -0.03, align: Align::Right, ..set(Face::Type, 44.5) };
            let mut x = 732.0 - draw(&mut img, fonts, "]", 732.0, 187.5, &label);
            let icon = st_icon(c).map(|i| format!("subfamily/subfamily-{i}.png"));
            let word = if c.kind == CardKind::Trap { "[Trap Card" } else { "[Spell Card" };
            let sizes = [(24.38, 24.7), (19.94, 21.15), (18.5, 19.2), (17.0, 17.6), (15.6, 16.3)];
            paragraph(&mut img, fonts, Face::Effect, &c.text, &sizes, 64.8, 890.23 + 24.7, 684.0, 211.0);
            if let Some(icon) = icon {
                x -= 43.0 + 2.0;
                let ic = imageops::resize(self.image(&icon)?, 43, 44, FilterType::Lanczos3);
                imageops::overlay(&mut img, &ic, x.round() as i64, (187.5f32 - 44.0 * 0.8).round() as i64);
                x -= 2.0;
            }
            draw(&mut img, &self.fonts, word, x, 187.5, &label);
        }
        Ok(img)
    }
}

/// The artwork cut from a full card image (813 x 1185, or scaled), or the
/// image itself if it's square already (a cropped artwork).
pub fn artwork(card_or_art: &RgbaImage) -> RgbaImage {
    let (w, h) = card_or_art.dimensions();
    if (w as f32 / h as f32 - 1.0).abs() < 0.05 {
        return card_or_art.clone();
    }
    let k = w as f32 / WIDTH as f32;
    let (x, y, s) = ART_ON_CARD;
    let at = |v: u32| (v as f32 * k).round() as u32;
    imageops::crop_imm(card_or_art, at(x), at(y), at(s), at(s)).to_image()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn card(subtypes: Vec<Subtype>, race: &str) -> CardData {
        CardData {
            id: 1,
            name: "X".into(),
            kind: CardKind::Monster,
            subtypes,
            attribute: Some("dark".into()),
            race: Some(race.into()),
            level: 4,
            atk: 0,
            def: 0,
            text: String::new(),
            effects: Vec::new(),
            unimplemented: false,
            set_code: String::new(),
        }
    }

    #[test]
    fn the_type_line_is_in_printed_order() {
        assert_eq!(type_line(&card(vec![Subtype::Effect, Subtype::Flip], "spellcaster")), "[Spellcaster/Flip/Effect]");
        assert_eq!(type_line(&card(vec![Subtype::Normal], "beast_warrior")), "[Beast-Warrior/Normal]");
        assert_eq!(type_line(&card(vec![Subtype::Effect, Subtype::Toon], "zombie")), "[Zombie/Toon/Effect]");
        assert_eq!(type_line(&card(vec![Subtype::Token, Subtype::Normal], "plant")), "[Plant/Token]");
    }

    #[test]
    fn faces_pick_their_frame() {
        assert_eq!(frame_of(&card(vec![Subtype::Fusion], "dragon")), "fusion");
        assert_eq!(frame_of(&card(vec![Subtype::Token, Subtype::Normal], "fiend")), "token");
        assert_eq!(frame_of(&card(vec![Subtype::Ritual, Subtype::Effect], "fiend")), "ritual");
        assert_eq!(frame_of(&card(vec![Subtype::Normal], "fiend")), "normal");
    }

    #[test]
    fn lore_is_quoted_and_rulings_are_not() {
        assert_eq!(lore("A fiend."), "\u{201c}A fiend.\u{201d}");
        assert_eq!(
            lore("A fiend. (This card is always treated as an \"Archfiend\" card.)"),
            "\u{201c}A fiend.\u{201d}\n(This card is always treated as an \"Archfiend\" card.)"
        );
        assert_eq!(lore("\"Already.\""), "\"Already.\"");
    }
}
