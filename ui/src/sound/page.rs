//! Sound in a browser: each sound an audio element, which fetches and
//! decodes its file itself. In place of rodio's types of the same names.

use std::path::Path;

use web_sys::HtmlAudioElement;

/// The page always has an output.
pub struct MixerDeviceSink;

pub struct Player(Option<HtmlAudioElement>);

fn play(a: &HtmlAudioElement) {
    if let Ok(p) = a.play() {
        // Refused until the page is first clicked: not worth a word.
        wasm_bindgen_futures::spawn_local(async move {
            let _ = wasm_bindgen_futures::JsFuture::from(p).await;
        });
    }
}

impl Player {
    pub fn start(_: &MixerDeviceSink, path: &Path, volume: f32, looped: bool) -> Self {
        let a = HtmlAudioElement::new_with_src(&duel_core::plat::web::url(&path.to_string_lossy())).ok();
        if let Some(a) = &a {
            a.set_volume(volume.clamp(0.0, 1.0) as f64);
            a.set_loop(looped);
            play(a);
        }
        Self(a)
    }

    /// Faster and higher by `rate`, from `skip` seconds in.
    pub fn tune(&self, rate: f32, skip: f32) {
        if let Some(a) = &self.0 {
            let _ = js_sys::Reflect::set(a, &"preservesPitch".into(), &false.into());
            a.set_playback_rate(rate as f64);
            if skip > 0.0 {
                a.set_current_time(skip as f64);
            }
        }
    }

    pub fn set_volume(&self, v: f32) {
        if let Some(a) = &self.0 {
            a.set_volume(v.clamp(0.0, 1.0) as f64);
        }
    }

    pub fn empty(&self) -> bool {
        self.0.as_ref().is_none_or(|a| a.ended())
    }

    /// Start it again if the browser didn't let it.
    pub fn nudge(&self) {
        if let Some(a) = &self.0
            && a.paused()
            && !a.ended()
        {
            play(a);
        }
    }

    /// Let it play to its end on its own.
    pub fn leave(mut self) {
        self.0 = None;
    }
}

/// As rodio's: dropping one stops it.
impl Drop for Player {
    fn drop(&mut self) {
        if let Some(a) = &self.0 {
            let _ = a.pause();
        }
    }
}
