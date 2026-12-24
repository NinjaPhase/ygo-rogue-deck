//! The pack opening, each frame: moving its reveal on, playing what it
//! cues, and drawing its cards layer with the scene renderer (gpui can't
//! turn cards in 3D or add light; see `screens::pack_open`).

use std::sync::Arc;
use duel_core::plat::time::Instant;

use gpui_kit::*;

use crate::scene::Renderer;
use crate::screens::pack_fx::{Ace, PopupSound};
use crate::screens::pack_open::{self, Cue};
use crate::sound::{Audio, Sfx};
use super::{AppView, Screen};

impl AppView {
    /// Move the open pack's reveal on, play its sounds and draw its cards.
    pub(crate) fn tick_opening(&mut self, window: &mut Window) {
        let now = Instant::now();
        let Some(db) = self.db.clone() else { return };
        let o = match &mut self.screen {
            Screen::Shop(s) => s.opening.as_mut(),
            Screen::Rogue(r) => r.opening.as_mut(),
            _ => None,
        };
        let Some(o) = o else { return };
        o.prepare(&db);
        for cue in o.advance(now) {
            play(&mut self.audio, cue);
        }
        if o.done {
            if let Some(old) = o.frame.take() {
                let _ = window.drop_image(old);
            }
            return;
        }
        let area = pack_open::area(window);
        // The area is in design pixels.
        let scale = window.scale_factor() * crate::scale::k();
        let (pw, ph) = ((area.0 * scale).round() as usize, (area.1 * scale).round() as usize);
        if pw == 0 || ph == 0 {
            return;
        }
        if self.renderer.is_none() {
            match Renderer::new(&self.paths.skin, &self.paths.img) {
                Ok(r) => self.renderer = Some(r),
                Err(e) => return eprintln!("pack opening: no renderer: {e}"),
            }
        }
        let Some(renderer) = self.renderer.as_mut() else { return };
        // The pack's faces, drawn off the main thread before they turn.
        if let Some(cards) = o.packs.get(o.pack) {
            let ids: Vec<_> = cards.iter().map(|c| c.id).collect();
            renderer.prefetch_faces(ids.iter().copied(), ids.iter().copied());
        }
        if o.frame.is_none() {
            renderer.new_layer();
        }
        let sprites = o.sprites(area, now);
        match renderer.render_sprites(pw, ph, scale, &sprites) {
            Ok(canvas) => {
                let Some(buf) = image::RgbaImage::from_raw(canvas.w as u32, canvas.h as u32, canvas.px) else { return };
                let img = Arc::new(RenderImage::new(vec![image::Frame::new(buf)]));
                if let Some(old) = o.frame.replace(img) {
                    let _ = window.drop_image(old);
                }
            }
            Err(e) => eprintln!("pack opening: render failed: {e}"),
        }
    }
}

/// The sounds for a cue, as the mockup layers them.
fn play(audio: &mut Audio, cue: Cue) {
    use duel_core::Rarity;
    match cue {
        Cue::Deal => {
            let rate = 1.0 + audio.random() * 0.1;
            audio.play_with(Sfx::Deal, rate, 0.35, 0.0, false);
        }
        Cue::Build(Rarity::Ultra) => audio.play_with(Sfx::PackRise, 1.0, 1.0, 0.0, false),
        Cue::Build(Rarity::Secret) => audio.play_with(Sfx::PackSwell, 1.0, 1.0, 0.0, false),
        Cue::Build(_) => {}
        Cue::Flip(n) => {
            // Two flip sounds in turn, each a little higher or lower.
            let rate = 0.94 + audio.random() * 0.12;
            audio.play_with(if n % 2 == 0 { Sfx::Flip2 } else { Sfx::Flip }, rate, 0.9, 0.0, false);
        }
        Cue::Reveal(r) => match r {
            Rarity::Common => {}
            Rarity::ShortPrint => audio.play_with(Sfx::PackSp, 1.0, 1.0, 0.0, false),
            Rarity::Rare => audio.play_with(Sfx::PackRare, 1.0, 1.0, 0.0, false),
            Rarity::Super => audio.play_with(Sfx::PackSuper, 1.0, 1.0, 0.0, false),
            Rarity::Ultra => {
                audio.play_with(Sfx::Reveal, 1.0, 0.9, 0.0, false);
                audio.play_with(Sfx::PackUltra, 1.0, 1.0, 0.0, false);
            }
            Rarity::Secret => audio.play_with(Sfx::PackSecret, 1.0, 1.0, 0.0, false),
        },
        Cue::Popup(ace, sound) => match (ace, sound) {
            (Ace::BlueEyes, PopupSound::Open) => {
                // The clap's hit is half a second in: start there.
                audio.play_with(Sfx::ThunderClap, 1.0, 1.0, 0.5, true);
                audio.play_with(Sfx::ThunderDry, 1.0, 0.55, 0.0, true);
                audio.play_with(Sfx::SpecialSummon, 0.9, 0.7, 0.0, true);
                audio.play_with(Sfx::PackRoar, 1.0, 1.0, 0.0, true);
            }
            (Ace::BlueEyes, PopupSound::Thunder) => audio.play_with(Sfx::ThunderLoud, 1.0, 0.8, 0.0, true),
            (Ace::RedEyes, PopupSound::Open) => {
                audio.play_with(Sfx::Summon, 0.85, 0.9, 0.0, true);
                audio.play_with(Sfx::PackFire, 1.0, 1.0, 0.0, true);
            }
            (Ace::DarkMagician, PopupSound::Open) => {
                audio.play_with(Sfx::Activate, 1.0, 0.9, 0.0, true);
                audio.play_with(Sfx::PackArcane, 1.0, 1.0, 0.0, true);
            }
            (Ace::Exodia, PopupSound::Open) => audio.play_with(Sfx::PackPad, 1.0, 1.0, 0.0, true),
            (_, PopupSound::Clank) => audio.play_with(Sfx::PackClank, 1.0, 1.0, 0.0, false),
            (_, PopupSound::Boom) => audio.play_with(Sfx::PackBoom, 1.0, 1.0, 0.0, true),
            _ => {}
        },
        Cue::PopupGone => audio.fade_kept(0.6),
    }
}
