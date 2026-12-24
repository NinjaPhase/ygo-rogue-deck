//! Game settings kept between launches, in `settings.txt` in the saves
//! folder (one `key=value` per line; telemetry's keys are there too, see
//! `duel_core::settings_file`).

use std::path::PathBuf;
use std::sync::atomic::{AtomicU8, Ordering};
use std::time::Duration;

use crate::paths;

/// Volume levels and animation speeds go from 0 (or 1) to this.
pub const LEVEL_MAX: u8 = 5;
/// The animation speed the effects were timed for.
pub const SPEED_DEFAULT: u8 = 3;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Settings {
    /// The window fills the screen.
    pub fullscreen: bool,
    /// Music volume, 0 (off) to `LEVEL_MAX`.
    pub music: u8,
    /// Sound effect volume, 0 (off) to `LEVEL_MAX`.
    pub sound: u8,
    /// Animation speed, 1 (slowest) to `LEVEL_MAX`; `SPEED_DEFAULT` is
    /// normal.
    pub speed: u8,
    /// The CRT overlay (fine dark lines and a vignette) over everything.
    pub crt: bool,
    /// How the trunk's Related cards are laid out.
    pub related_view: RelatedView,
    /// Controller glyphs everywhere, even with no controller in use (to
    /// check them on a desktop).
    pub pad_glyphs: bool,
    /// The VS screen shows the player's best monster's art instead of their
    /// run's duelist.
    pub vs_card: bool,
    /// How the post-duel card roulette draws its reels.
    pub roulette: RouletteMode,
    /// Updates on boot take pre-releases too (`crate::updater`). On while
    /// every release is a pre-release.
    pub update_prereleases: bool,
}

/// The card roulette's look: a 3D carousel (drawn by the scene renderer),
/// the same carousel flat (cheaper: plain images, narrowed and shrunk), or
/// a slot machine's reel.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum RouletteMode {
    #[default]
    ThreeD,
    Flat,
    Slot,
}

impl RouletteMode {
    pub fn label(self) -> &'static str {
        match self {
            RouletteMode::ThreeD => "3D",
            RouletteMode::Flat => "2.5D",
            RouletteMode::Slot => "SLOT",
        }
    }

    /// The next one, choosing the setting again.
    pub fn next(self) -> Self {
        match self {
            RouletteMode::ThreeD => RouletteMode::Flat,
            RouletteMode::Flat => RouletteMode::Slot,
            RouletteMode::Slot => RouletteMode::ThreeD,
        }
    }

    fn key(self) -> &'static str {
        match self {
            RouletteMode::ThreeD => "3d",
            RouletteMode::Flat => "2.5d",
            RouletteMode::Slot => "slot",
        }
    }
}

/// The trunk's Related cards: pictures four to a row, or one compact line
/// per card.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum RelatedView {
    #[default]
    Grid,
    List,
}

impl Default for Settings {
    fn default() -> Self {
        Self { fullscreen: false, music: 4, sound: 4, speed: SPEED_DEFAULT, crt: true, related_view: RelatedView::Grid, pad_glyphs: false, vs_card: false, roulette: RouletteMode::ThreeD, update_prereleases: true }
    }
}

/// A quick setting changed with Left / Right.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Slider {
    Music,
    Sound,
    Speed,
}

impl Slider {
    pub const ALL: [Slider; 3] = [Slider::Music, Slider::Sound, Slider::Speed];

    pub fn label(self) -> &'static str {
        match self {
            Slider::Music => "Music",
            Slider::Sound => "Sound",
            Slider::Speed => "Animation Speed",
        }
    }

    /// The navigation key of its row.
    pub fn key(self) -> &'static str {
        match self {
            Slider::Music => "set-music",
            Slider::Sound => "set-sound",
            Slider::Speed => "set-speed",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|s| s.key() == key)
    }

    pub fn min(self) -> u8 {
        if self == Slider::Speed { 1 } else { 0 }
    }

    pub fn get(self, s: &Settings) -> u8 {
        match self {
            Slider::Music => s.music,
            Slider::Sound => s.sound,
            Slider::Speed => s.speed,
        }
    }

    /// Move the value by `delta`, within its range. Returns whether it
    /// changed.
    pub fn step(self, s: &mut Settings, delta: i8) -> bool {
        let v = self.get(s);
        let next = (v as i16 + delta as i16).clamp(self.min() as i16, LEVEL_MAX as i16) as u8;
        match self {
            Slider::Music => s.music = next,
            Slider::Sound => s.sound = next,
            Slider::Speed => s.speed = next,
        }
        next != v
    }
}

impl Settings {
    pub(crate) fn file() -> PathBuf {
        paths::saves_dir().join("settings.txt")
    }

    /// The saved settings, or the defaults when there are none.
    pub fn load() -> Self {
        let mut s = Self::default();
        if let Ok(text) = duel_core::plat::fs::read_to_string(Self::file()) {
            s = Self::parse(&text);
        }
        s
    }

    fn parse(text: &str) -> Self {
        let mut s = Self::default();
        let level = |v: &str, min: u8, default: u8| v.parse::<u8>().map_or(default, |n| n.clamp(min, LEVEL_MAX));
        for line in text.lines() {
            let Some((key, value)) = line.split_once('=') else { continue };
            let value = value.trim();
            match key.trim() {
                "display" => s.fullscreen = value == "fullscreen",
                "music" => s.music = level(value, 0, s.music),
                "sound" => s.sound = level(value, 0, s.sound),
                "speed" => s.speed = level(value, 1, s.speed),
                "crt" => s.crt = value != "off",
                "glyphs" => s.pad_glyphs = value == "pad",
                "vs" => s.vs_card = value == "card",
                "roulette" => s.roulette = [RouletteMode::ThreeD, RouletteMode::Flat, RouletteMode::Slot].into_iter().find(|m| m.key() == value).unwrap_or_default(),
                "prereleases" => s.update_prereleases = value != "off",
                "related" => s.related_view = if value == "list" { RelatedView::List } else { RelatedView::Grid },
                _ => {}
            }
        }
        s
    }

    /// Its keys and values, as the file has them.
    fn pairs(&self) -> [(&'static str, String); 10] {
        let display = if self.fullscreen { "fullscreen" } else { "windowed" };
        let crt = if self.crt { "on" } else { "off" };
        let related = if self.related_view == RelatedView::List { "list" } else { "grid" };
        let glyphs = if self.pad_glyphs { "pad" } else { "auto" };
        let vs = if self.vs_card { "card" } else { "duelist" };
        [
            ("display", display.into()),
            ("music", self.music.to_string()),
            ("sound", self.sound.to_string()),
            ("speed", self.speed.to_string()),
            ("crt", crt.into()),
            ("related", related.into()),
            ("glyphs", glyphs.into()),
            ("vs", vs.into()),
            ("roulette", self.roulette.key().into()),
            ("prereleases", if self.update_prereleases { "on" } else { "off" }.into()),
        ]
    }

    #[cfg(test)]
    fn text(&self) -> String {
        self.pairs().iter().map(|(k, v)| format!("{k}={v}\n")).collect()
    }

    /// Write its keys to the file, keeping the others (telemetry's).
    pub fn save(&self) {
        let path = Self::file();
        let pairs: Vec<(&str, Option<String>)> = self.pairs().into_iter().map(|(k, v)| (k, Some(v))).collect();
        if let Err(e) = duel_core::settings_file::update(&path, &pairs) {
            eprintln!("settings ({}): {e}", path.display());
        }
    }

    /// Make the animation speed take effect (see [`scaled`]).
    pub fn apply_speed(&self) {
        SPEED.store(self.speed, Ordering::Relaxed);
    }
}

static SPEED: AtomicU8 = AtomicU8::new(SPEED_DEFAULT);

/// How long animations take at the current speed, as a share of their
/// normal length: speed 1 → 2×, 2 → 1.5×, 3 → 1×, 4 → 0.7×, 5 → 0.5×.
pub fn anim_scale() -> f32 {
    match SPEED.load(Ordering::Relaxed) {
        0 | 1 => 2.0,
        2 => 1.5,
        3 => 1.0,
        4 => 0.7,
        _ => 0.5,
    }
}

/// `d` at the current animation speed.
pub fn scaled(d: Duration) -> Duration {
    d.mul_f32(anim_scale())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_and_write_round_trip() {
        let s = Settings { fullscreen: true, music: 0, sound: 5, speed: 1, crt: false, related_view: RelatedView::List, pad_glyphs: true, vs_card: true, roulette: RouletteMode::Slot, update_prereleases: false };
        assert_eq!(Settings::parse(&s.text()), s);
        // Older files only had the display line.
        assert_eq!(Settings::parse("display=windowed\n"), Settings::default());
        // Out of range values are clamped.
        let s = Settings::parse("music=9\nspeed=0\n");
        assert_eq!((s.music, s.speed), (LEVEL_MAX, 1));
    }

    #[test]
    fn sliders_stay_in_range() {
        let mut s = Settings::default();
        assert!(!Slider::Speed.step(&mut { Settings { speed: 1, ..s } }, -1));
        assert!(Slider::Music.step(&mut s, 1));
        assert!(!Slider::Music.step(&mut s, 1), "already at the top");
        assert_eq!(s.music, LEVEL_MAX);
    }
}
