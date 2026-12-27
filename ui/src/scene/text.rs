//! Text for the in-frame HUD: glyphs rasterized with `fontdue` into one
//! atlas texture, laid out as screen-space quads. The game's own fonts
//! are bundled: Orbitron (numbers, labels), Share Tech Mono (readouts) and
//! Material Symbols (icons, by codepoint).

use std::collections::HashMap;

use image::{Rgba, RgbaImage};

use super::gpu::{DrawItem, Filter, Gpu, TexId};

const ATLAS: u32 = 1024;
const PAD: u32 = 1;

const DISPLAY: &[u8] = include_bytes!("../../../assets/fonts/Orbitron-Bold.ttf");
const MONO: &[u8] = include_bytes!("../../../assets/fonts/ShareTechMono-Regular.ttf");
const ICONS: &[u8] = include_bytes!("../../../assets/fonts/MaterialSymbolsRounded.ttf");

/// Which typeface to draw with.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Face {
    /// Orbitron Bold (`DUEL_FONT` replaces it).
    Display,
    Mono,
    /// Material Symbols: pass the glyph's codepoint as the text.
    Icons,
}

#[derive(Debug, Clone, Copy)]
struct Glyph {
    /// Atlas pixels x, y, w, h.
    at: [u32; 4],
    /// Offset of the bitmap's left edge from the pen, and of its top edge
    /// above the baseline.
    left: f32,
    top: f32,
    advance: f32,
}

/// Where text sits relative to the given point.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Align {
    Left,
    Center,
    Right,
}

pub struct Font {
    faces: [fontdue::Font; 3],
    atlas: RgbaImage,
    glyphs: HashMap<(Face, char, u32), Glyph>,
    /// Packing cursor: x, y, current row height.
    cursor: (u32, u32, u32),
    tex: Option<TexId>,
    dirty: bool,
}

impl Font {
    pub fn load() -> Result<Self, String> {
        let face = |bytes: Vec<u8>| fontdue::Font::from_bytes(bytes, fontdue::FontSettings::default());
        let display = std::env::var("DUEL_FONT").ok().and_then(|p| duel_core::plat::fs::read(p).ok()).unwrap_or_else(|| DISPLAY.to_vec());
        Ok(Self {
            faces: [face(display)?, face(MONO.to_vec())?, face(ICONS.to_vec())?],
            atlas: RgbaImage::from_pixel(ATLAS, ATLAS, Rgba([255, 255, 255, 0])),
            glyphs: HashMap::new(),
            cursor: (0, 0, 0),
            tex: None,
            dirty: true,
        })
    }

    fn font(&self, face: Face) -> &fontdue::Font {
        &self.faces[face as usize]
    }

    fn glyph(&mut self, face: Face, c: char, px: u32) -> Glyph {
        if let Some(g) = self.glyphs.get(&(face, c, px)) {
            return *g;
        }
        let (m, bitmap) = self.font(face).rasterize(c, px as f32);
        let (w, h) = (m.width as u32, m.height as u32);
        let (mut x, mut y, mut row) = self.cursor;
        if x + w + PAD > ATLAS {
            (x, y, row) = (0, y + row + PAD, 0);
        }
        if y + h + PAD > ATLAS {
            // Full: start over (only text in use since gets redrawn).
            self.glyphs.clear();
            self.atlas = RgbaImage::from_pixel(ATLAS, ATLAS, Rgba([255, 255, 255, 0]));
            (x, y, row) = (0, 0, 0);
        }
        for j in 0..h {
            for i in 0..w {
                let a = bitmap[(j * w + i) as usize];
                self.atlas.put_pixel(x + i, y + j, Rgba([255, 255, 255, a]));
            }
        }
        self.cursor = (x + w + PAD, y, row.max(h));
        let g = Glyph {
            at: [x, y, w, h],
            left: m.xmin as f32,
            top: m.ymin as f32 + h as f32,
            advance: m.advance_width,
        };
        self.glyphs.insert((face, c, px), g);
        self.dirty = true;
        g
    }

    /// Width of `text` at `size` pixels.
    pub fn width_in(&mut self, face: Face, text: &str, size: f32) -> f32 {
        let px = size.round().max(1.0) as u32;
        text.chars().map(|c| self.glyph(face, c, px).advance).sum()
    }

    /// Height above the baseline of capitals, for centring.
    fn ascent(&self, face: Face, size: f32) -> f32 {
        if face == Face::Icons {
            // Icons sit on the baseline and fill the em square.
            return size * 0.9;
        }
        self.font(face)
            .horizontal_line_metrics(size)
            .map_or(size * 0.75, |m| m.ascent * 0.72)
    }

    /// Quads drawing `text` with its vertical middle at `y`.
    pub fn text(&mut self, text: &str, size: f32, x: f32, y: f32, align: Align, tint: [f32; 4]) -> Vec<DrawItem> {
        self.text_in(Face::Display, text, size, x, y, align, tint)
    }

    #[allow(clippy::too_many_arguments)]
    pub fn text_in(&mut self, face: Face, text: &str, size: f32, x: f32, y: f32, align: Align, tint: [f32; 4]) -> Vec<DrawItem> {
        let px = size.round().max(1.0) as u32;
        let w = self.width_in(face, text, size);
        let mut pen = match align {
            Align::Left => x,
            Align::Center => x - w / 2.0,
            Align::Right => x - w,
        }
        .round();
        let baseline = (y + self.ascent(face, px as f32) / 2.0).round();
        let mut out = Vec::new();
        for c in text.chars() {
            let g = self.glyph(face, c, px);
            let [ax, ay, gw, gh] = g.at;
            if gw > 0 && gh > 0 {
                let x0 = pen + g.left;
                let y0 = baseline - g.top;
                let n = ATLAS as f32;
                out.push(DrawItem::Screen {
                    rect: [x0, y0, x0 + gw as f32, y0 + gh as f32],
                    uv: [ax as f32 / n, ay as f32 / n, (ax + gw) as f32 / n, (ay + gh) as f32 / n],
                    tex: self.tex,
                    tint,
                });
            }
            pen += g.advance;
        }
        out
    }

    /// `text` with a dark drop shadow (EDOPro `DrawShadowText`).
    pub fn shadow_text(&mut self, text: &str, size: f32, x: f32, y: f32, align: Align, tint: [f32; 4]) -> Vec<DrawItem> {
        let d = (size / 18.0).max(1.0);
        let shadow = [0.0, 0.0, 0.0, tint[3] * 0.8];
        let mut out = self.text(text, size, x + d, y + d, align, shadow);
        out.extend(self.text(text, size, x, y, align, tint));
        out
    }

    /// Upload the atlas if glyphs were added. Text drawn before the first
    /// upload gets its texture id patched in.
    pub fn sync(&mut self, gpu: &mut Gpu, items: &mut [DrawItem]) {
        let id = match self.tex {
            Some(id) => {
                if self.dirty {
                    gpu.replace(id, &self.atlas, Filter::Crisp);
                }
                id
            }
            None => {
                let id = gpu.upload(&self.atlas, Filter::Crisp);
                self.tex = Some(id);
                id
            }
        };
        self.dirty = false;
        for item in items {
            if let DrawItem::Screen { tex: tex @ None, uv, .. } = item
                && *uv != [0.0; 4]
            {
                *tex = Some(id);
            }
            // Slanted text (a solid polygon's corners are all mid-texture).
            if let DrawItem::Poly { tex: tex @ None, verts, .. } = item
                && verts.iter().any(|(_, uv)| *uv != [0.5; 2])
            {
                *tex = Some(id);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lays_out_text_left_to_right_and_centres() {
        let Ok(mut f) = Font::load() else { return };
        let w = f.width_in(Face::Display, "1800", 20.0);
        assert!(w > 20.0 && w < 80.0, "{w}");
        let items = f.text("AB", 20.0, 100.0, 50.0, Align::Center, [1.0; 4]);
        assert_eq!(items.len(), 2);
        let xs: Vec<f32> = items
            .iter()
            .map(|i| match i {
                DrawItem::Screen { rect, .. } => rect[0],
                _ => unreachable!(),
            })
            .collect();
        assert!(xs[0] < 100.0 && xs[1] > xs[0]);
        // Glyphs come out of the atlas, not the solid white texture.
        assert!(items.iter().all(|i| matches!(i, DrawItem::Screen { uv, .. } if *uv != [0.0; 4])));
    }
}
