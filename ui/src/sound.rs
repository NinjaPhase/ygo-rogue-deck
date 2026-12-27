//! Sound effects and music, laid out like EDOPro's `sound/` folder (the
//! Lahrenheit EDOPRO-Soundpack): `<name>.wav` effects at the top, music in
//! `BGM/<scene>/`. Without an audio device or the files, everything is
//! silent (EDOPro's `SoundManager::IsUsable`).

use std::collections::HashMap;
#[cfg(not(target_family = "wasm"))]
use std::io::{BufReader, Cursor};
use std::path::{Path, PathBuf};
#[cfg(not(target_family = "wasm"))]
use std::sync::Arc;

#[cfg(not(target_family = "wasm"))]
use rodio::{Decoder, MixerDeviceSink, Player, Source};

#[cfg(target_family = "wasm")]
mod page;
#[cfg(target_family = "wasm")]
use page::{MixerDeviceSink, Player};
#[cfg(target_family = "wasm")]
use duel_core::plat::Files;

const SFX_VOLUME: f32 = 0.6;
const MUSIC_VOLUME: f32 = 0.35;
/// The same effect again within this long is not played.
const SAME_SOUND: std::time::Duration = std::time::Duration::from_millis(40);

/// A sound effect (a file in the sound folder).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Sfx {
    Activate,
    Set,
    Summon,
    Flip,
    Attack,
    DirectAttack,
    Damage,
    Recover,
    Destroyed,
    Draw,
    Phase,
    NextTurn,
    Equip,
    Button,
    /// A coin toss (EDOPro's `SFX::COIN`).
    Coin,
    /// A die rolling (EDOPro's `SFX::DICE`).
    Dice,
    /// The screen changing (the wipe).
    Whoosh,
    /// A menu entry entering.
    PopIn,
    /// The mouse or the controller's highlight moving onto a button.
    Select,
    /// A card turning over, the other way (alternates with `Flip`).
    Flip2,
    /// A card dealt out of an opened pack.
    Deal,
    /// An Ultra Rare's reveal (with `PackUltra`).
    Reveal,
    SpecialSummon,
    /// The pack opening's stingers, made in the mockup
    /// (`docs/design/ui-themes/export_sounds.py`): a rarity's reveal...
    PackSp,
    PackRare,
    PackSuper,
    PackUltra,
    PackSecret,
    /// ...an Ultra's riser and a Secret's swell before the flip...
    PackRise,
    PackSwell,
    /// ...and the ace popups' parts.
    PackRoar,
    PackFire,
    PackArcane,
    PackPad,
    PackClank,
    PackBoom,
    /// Blue-Eyes' thunder: the clap (its hit is 0.5s in), the dry rumble
    /// under it, and the loud thunder with the big strike.
    ThunderClap,
    ThunderDry,
    ThunderLoud,
    /// A counter placed on a card, or a turn timer counting (EDOPro's
    /// `SFX::COUNTER_ADD` / `COUNTER_REMOVE`).
    AddCounter,
    RemoveCounter,
    /// A Fusion Summon: the materials swirling together, then the burst
    /// (made by `tools/sounds/fusion.py`).
    Fusion,
    /// A Token popping up (EDOPro's `SFX::TOKEN`).
    Token,
    /// Chained on; a target picked out.
    Chain,
    Target,
    Banished,
    CardDrop,
    Shuffle,
}

impl Sfx {
    pub const ALL: [Sfx; 48] = [
        Sfx::Activate,
        Sfx::Set,
        Sfx::Summon,
        Sfx::Flip,
        Sfx::Attack,
        Sfx::DirectAttack,
        Sfx::Damage,
        Sfx::Recover,
        Sfx::Destroyed,
        Sfx::Draw,
        Sfx::Phase,
        Sfx::NextTurn,
        Sfx::Equip,
        Sfx::Button,
        Sfx::Coin,
        Sfx::Dice,
        Sfx::Whoosh,
        Sfx::PopIn,
        Sfx::Select,
        Sfx::Flip2,
        Sfx::Deal,
        Sfx::Reveal,
        Sfx::SpecialSummon,
        Sfx::PackSp,
        Sfx::PackRare,
        Sfx::PackSuper,
        Sfx::PackUltra,
        Sfx::PackSecret,
        Sfx::PackRise,
        Sfx::PackSwell,
        Sfx::PackRoar,
        Sfx::PackFire,
        Sfx::PackArcane,
        Sfx::PackPad,
        Sfx::PackClank,
        Sfx::PackBoom,
        Sfx::ThunderClap,
        Sfx::ThunderDry,
        Sfx::ThunderLoud,
        Sfx::AddCounter,
        Sfx::RemoveCounter,
        Sfx::Fusion,
        Sfx::Token,
        Sfx::Chain,
        Sfx::Target,
        Sfx::Banished,
        Sfx::CardDrop,
        Sfx::Shuffle,
    ];

    pub fn file(self) -> &'static str {
        match self {
            Sfx::Activate => "activate.wav",
            Sfx::Set => "set.wav",
            Sfx::Summon => "summon.wav",
            Sfx::Flip => "flip.wav",
            Sfx::Attack => "attack.wav",
            Sfx::DirectAttack => "directattack.wav",
            Sfx::Damage => "damage.wav",
            Sfx::Recover => "gainlp.wav",
            Sfx::Destroyed => "destroyed.wav",
            Sfx::Draw => "draw.wav",
            Sfx::Phase => "phase.wav",
            Sfx::NextTurn => "nextturn.wav",
            Sfx::Equip => "equip.wav",
            Sfx::Button => "cyber_click.mp3",
            Sfx::Coin => "coinflip.wav",
            Sfx::Dice => "diceroll.wav",
            Sfx::Whoosh => "cyber_whoosh.mp3",
            Sfx::PopIn => "cyber_popin.mp3",
            Sfx::Select => "cyber_select.mp3",
            Sfx::Flip2 => "flip2.wav",
            Sfx::Deal => "cardpick.wav",
            Sfx::Reveal => "reveal.wav",
            Sfx::SpecialSummon => "specialsummon.wav",
            Sfx::PackSp => "pack_sp.wav",
            Sfx::PackRare => "pack_rare.wav",
            Sfx::PackSuper => "pack_super.wav",
            Sfx::PackUltra => "pack_ultra.wav",
            Sfx::PackSecret => "pack_secret.wav",
            Sfx::PackRise => "pack_rise.wav",
            Sfx::PackSwell => "pack_swell.wav",
            Sfx::PackRoar => "pack_roar.wav",
            Sfx::PackFire => "pack_fire.wav",
            Sfx::PackArcane => "pack_arcane.wav",
            Sfx::PackPad => "pack_pad.wav",
            Sfx::PackClank => "pack_clank.wav",
            Sfx::PackBoom => "pack_boom.wav",
            Sfx::ThunderClap => "pack_thunder_clap.mp3",
            Sfx::ThunderDry => "pack_thunder_dry.mp3",
            Sfx::ThunderLoud => "pack_thunder_loud.mp3",
            Sfx::AddCounter => "addcounter.wav",
            Sfx::RemoveCounter => "removecounter.wav",
            Sfx::Fusion => "fusion.wav",
            Sfx::Token => "token.wav",
            Sfx::Chain => "chain.wav",
            Sfx::Target => "target.wav",
            Sfx::Banished => "banished.wav",
            Sfx::CardDrop => "carddrop.wav",
            Sfx::Shuffle => "shuffle.wav",
        }
    }
}

/// A music scene (folder `BGM/<name>/`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Bgm {
    Menu,
    /// Deck building and the shop.
    Deck,
    Duel,
    Advantage,
    Disadvantage,
    Win,
    Lose,
}

impl Bgm {
    pub const ALL: [Bgm; 7] = [Bgm::Menu, Bgm::Deck, Bgm::Duel, Bgm::Advantage, Bgm::Disadvantage, Bgm::Win, Bgm::Lose];

    fn dir(self) -> &'static str {
        match self {
            Bgm::Menu => "menu",
            Bgm::Deck => "deck",
            Bgm::Duel => "duel",
            Bgm::Advantage => "advantage",
            Bgm::Disadvantage => "disadvantage",
            Bgm::Win => "win",
            Bgm::Lose => "lose",
        }
    }

    /// Whether a track plays on repeat until the scene changes; the win and
    /// loss jingles play once.
    fn looped(self) -> bool {
        !matches!(self, Bgm::Win | Bgm::Lose)
    }

    /// The duel music for these life points, by EDOPro's rule
    /// (`gframe/game.cpp`): disadvantage at half the opponent's LP or less,
    /// advantage at double or more.
    #[allow(dead_code)]
    /// Not used now: a duel keeps one looped track throughout.
    #[allow(dead_code)]
    pub fn for_lp(mine: i32, theirs: i32) -> Bgm {
        if mine > 0 && mine <= theirs / 2 {
            Bgm::Disadvantage
        } else if mine > 0 && mine >= theirs.saturating_mul(2) {
            Bgm::Advantage
        } else {
            Bgm::Duel
        }
    }
}

#[cfg(not(target_family = "wasm"))]
type Effects = HashMap<Sfx, Arc<[u8]>>;
/// In a browser: their files, played by it.
#[cfg(target_family = "wasm")]
type Effects = HashMap<Sfx, PathBuf>;
type Music = HashMap<Bgm, Vec<PathBuf>>;

/// Load the effects and list the music under `dir`.
fn scan(dir: &Path) -> (Effects, Music) {
    #[cfg(target_family = "wasm")]
    let sfx = Sfx::ALL.iter().map(|&s| (s, dir.join(s.file()))).filter(|(_, p)| p.file_on_disk()).collect();
    #[cfg(not(target_family = "wasm"))]
    let sfx = Sfx::ALL
        .iter()
        .filter_map(|&s| Some((s, Arc::<[u8]>::from(std::fs::read(dir.join(s.file())).ok()?))))
        .collect();
    let music = Bgm::ALL
        .iter()
        .map(|&b| {
            let mut tracks: Vec<PathBuf> = duel_core::plat::fs::read_dir(dir.join("BGM").join(b.dir()))
                .into_iter()
                .flatten()
                .flatten()
                .map(|e| e.path())
                .filter(|p| {
                    p.extension()
                        .and_then(|e| e.to_str())
                        .is_some_and(|e| matches!(e.to_ascii_lowercase().as_str(), "mp3" | "ogg" | "wav" | "flac"))
                })
                .collect();
            tracks.sort();
            (b, tracks)
        })
        .collect();
    (sfx, music)
}

/// A volume level's gain: level 4 is the volume the sounds were mixed for.
fn level_gain(level: u8) -> f32 {
    level as f32 / 4.0
}

pub struct Audio {
    /// The output device; `None` when there is none (silent).
    device: Option<MixerDeviceSink>,
    sfx: Effects,
    music: Music,
    bgm: Option<(Bgm, Player)>,
    /// The track last picked for each scene, so the next pick differs.
    last: HashMap<Bgm, usize>,
    /// The effect last played, and when.
    last_sfx: std::cell::Cell<Option<(Sfx, duel_core::plat::time::Instant)>>,
    /// Long effects kept to fade out early (a popup's thunder), each with
    /// its volume.
    kept: Vec<(Player, f32)>,
    /// Fading the kept effects out: since when, over how long.
    fading: Option<(duel_core::plat::time::Instant, f32)>,
    /// Volume levels, 0 (off) to `settings::LEVEL_MAX`.
    sfx_level: u8,
    music_level: u8,
    rng: u64,
}

impl Audio {
    pub fn new(dir: &Path) -> Self {
        #[cfg(target_family = "wasm")]
        let device = Some(MixerDeviceSink);
        #[cfg(not(target_family = "wasm"))]
        let mut device = rodio::DeviceSinkBuilder::open_default_sink()
            .map_err(|e| eprintln!("audio: no output device ({e}); sound is off"))
            .ok();
        #[cfg(not(target_family = "wasm"))]
        if let Some(d) = &mut device {
            d.log_on_drop(false);
        }
        let (sfx, music) = scan(dir);
        if sfx.is_empty() {
            eprintln!("audio: no sound effects in {}", dir.display());
        }
        let seed = duel_core::plat::time::SystemTime::now()
            .duration_since(duel_core::plat::time::UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(1);
        Self {
            device,
            sfx,
            music,
            bgm: None,
            last: HashMap::new(),
            last_sfx: Default::default(),
            kept: Vec::new(),
            fading: None,
            sfx_level: 4,
            music_level: 4,
            rng: seed | 1,
        }
    }

    /// No output at all, not even a device (scenario runs).
    #[cfg(any(feature = "scenario", feature = "control"))]
    pub fn silent() -> Self {
        Self {
            device: None,
            sfx: Effects::new(),
            music: Music::new(),
            bgm: None,
            last: HashMap::new(),
            last_sfx: Default::default(),
            kept: Vec::new(),
            fading: None,
            sfx_level: 0,
            music_level: 0,
            rng: 1,
        }
    }

    pub fn play(&self, s: Sfx) {
        if self.sfx_level == 0 {
            return;
        }
        // One press can reach two callers (a button and the setting it
        // moves): the same sound twice at once plays once.
        let now = duel_core::plat::time::Instant::now();
        if self.last_sfx.get().is_some_and(|(was, at)| was == s && now.duration_since(at) < SAME_SOUND) {
            return;
        }
        self.last_sfx.set(Some((s, now)));
        let (Some(device), Some(bytes)) = (&self.device, self.sfx.get(&s)) else { return };
        #[cfg(target_family = "wasm")]
        Player::start(device, bytes, SFX_VOLUME * level_gain(self.sfx_level), false).leave();
        #[cfg(not(target_family = "wasm"))]
        match Decoder::new(Cursor::new(bytes.clone())) {
            Ok(src) => device.mixer().add(src.amplify(SFX_VOLUME * level_gain(self.sfx_level))),
            Err(e) => eprintln!("audio: {}: {e}", s.file()),
        }
    }

    /// Play `s` at `rate` (its pitch moving with it) and `gain`, from
    /// `skip` seconds in. A `keep` sound can be faded out early with
    /// [`Audio::fade_kept`].
    pub fn play_with(&mut self, s: Sfx, rate: f32, gain: f32, skip: f32, keep: bool) {
        if self.sfx_level == 0 {
            return;
        }
        let (Some(device), Some(bytes)) = (&self.device, self.sfx.get(&s)) else { return };
        #[cfg(not(target_family = "wasm"))]
        let src = match Decoder::new(Cursor::new(bytes.clone())) {
            Ok(src) => src.skip_duration(std::time::Duration::from_secs_f32(skip.max(0.0))).speed(rate),
            Err(e) => return eprintln!("audio: {}: {e}", s.file()),
        };
        let volume = SFX_VOLUME * level_gain(self.sfx_level) * gain;
        #[cfg(target_family = "wasm")]
        {
            let player = Player::start(device, bytes, volume, false);
            player.tune(rate, skip);
            if keep {
                self.kept.retain(|(p, _)| !p.empty());
                self.kept.push((player, volume));
            } else {
                player.leave();
            }
        }
        #[cfg(not(target_family = "wasm"))]
        if keep {
            let player = Player::connect_new(device.mixer());
            player.set_volume(volume);
            player.append(src);
            self.kept.retain(|(p, _)| !p.empty());
            self.kept.push((player, volume));
        } else {
            device.mixer().add(src.amplify(volume));
        }
    }

    /// Fade the kept sounds out over `secs`.
    pub fn fade_kept(&mut self, secs: f32) {
        if !self.kept.is_empty() && self.fading.is_none() {
            self.fading = Some((duel_core::plat::time::Instant::now(), secs.max(0.01)));
        }
    }

    /// A random number in 0..1 (pitch wobble and such).
    pub fn random(&mut self) -> f32 {
        (self.next_rand() >> 40) as f32 / (1u64 << 24) as f32
    }

    /// Play `scene`'s music (a random track), unless it is already on.
    pub fn set_bgm(&mut self, scene: Bgm) {
        if self.music_level == 0 {
            self.bgm = None;
            return;
        }
        if self.bgm.as_ref().is_some_and(|(b, _)| *b == scene) {
            return;
        }
        self.bgm = None;
        self.start_track(scene);
    }

    /// Start a fresh track for `scene` even if it is already playing (each
    /// duel gets new music).
    pub fn restart(&mut self, scene: Bgm) {
        self.bgm = None;
        self.set_bgm(scene);
    }

    /// Keep music going if a looped track stopped anyway, and move fades on.
    pub fn poll(&mut self) {
        if let Some((at, secs)) = self.fading {
            let k = 1.0 - at.elapsed().as_secs_f32() / secs;
            if k <= 0.0 {
                // Dropping a player stops it.
                self.kept.clear();
                self.fading = None;
            } else {
                for (p, v) in &self.kept {
                    p.set_volume(v * k);
                }
            }
        }
        // A browser plays nothing until the page is clicked.
        #[cfg(target_family = "wasm")]
        if let Some((_, player)) = &self.bgm {
            player.nudge();
        }
        if let Some((scene, player)) = &self.bgm
            && scene.looped()
            && player.empty()
        {
            let scene = *scene;
            self.start_track(scene);
        }
    }

    /// Set the music volume (0: off). Music on screen follows at once.
    pub fn set_music_level(&mut self, level: u8) {
        self.music_level = level;
        match &self.bgm {
            _ if level == 0 => self.bgm = None, // dropping the player stops it
            Some((_, player)) => player.set_volume(MUSIC_VOLUME * level_gain(level)),
            None => {}
        }
    }

    /// Set the sound effect volume (0: off).
    pub fn set_sound_level(&mut self, level: u8) {
        self.sfx_level = level;
    }


    fn next_rand(&mut self) -> u64 {
        // xorshift64
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 7;
        self.rng ^= self.rng << 17;
        self.rng
    }

    fn start_track(&mut self, scene: Bgm) {
        let n = self.music.get(&scene).map_or(0, Vec::len);
        if self.device.is_none() || n == 0 {
            return;
        }
        let mut pick = (self.next_rand() % n as u64) as usize;
        // Not the same track twice in a row.
        if n > 1 && self.last.get(&scene) == Some(&pick) {
            pick = (pick + 1 + (self.next_rand() % (n as u64 - 1)) as usize) % n;
        }
        self.last.insert(scene, pick);
        let Some(device) = &self.device else { return };
        let path = &self.music[&scene][pick];
        #[cfg(target_family = "wasm")]
        {
            self.bgm = Some((scene, Player::start(device, path, MUSIC_VOLUME * level_gain(self.music_level), scene.looped())));
        }
        #[cfg(not(target_family = "wasm"))]
        {
            let player = Player::connect_new(device.mixer());
            player.set_volume(MUSIC_VOLUME * level_gain(self.music_level));
            let added = std::fs::File::open(path).map_err(|e| e.to_string()).and_then(|f| {
                let reader = BufReader::new(f);
                if scene.looped() {
                    Decoder::new_looped(reader).map(|src| player.append(src))
                } else {
                    Decoder::new(reader).map(|src| player.append(src))
                }
                .map_err(|e| e.to_string())
            });
            match added {
                Ok(()) => self.bgm = Some((scene, player)),
                Err(e) => eprintln!("audio: {}: {e}", path.display()),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::paths::ROOT;

    #[test]
    fn missing_folder_is_silent() {
        let (sfx, music) = scan(Path::new("definitely/not/here"));
        assert!(sfx.is_empty());
        assert!(music.values().all(Vec::is_empty));
    }

    #[test]
    fn soundpack_has_every_effect_and_music() {
        let dir = PathBuf::from(format!("{ROOT}/assets/sound"));
        if !dir.exists() {
            return; // the pack is supplied separately
        }
        let (sfx, music) = scan(&dir);
        let missing: Vec<_> = Sfx::ALL.iter().filter(|s| !sfx.contains_key(s)).collect();
        assert!(missing.is_empty(), "missing effects: {missing:?}");
        // Advantage and disadvantage music isn't played (see `Bgm::for_lp`).
        for b in Bgm::ALL.into_iter().filter(|b| !matches!(b, Bgm::Advantage | Bgm::Disadvantage)) {
            assert!(!music[&b].is_empty(), "no {b:?} music");
        }
        for s in Sfx::ALL {
            Decoder::new(Cursor::new(sfx[&s].clone())).unwrap_or_else(|e| panic!("{}: {e}", s.file()));
        }
    }

    #[test]
    fn music_follows_edopro_lp_rule() {
        assert_eq!(Bgm::for_lp(8000, 8000), Bgm::Duel);
        assert_eq!(Bgm::for_lp(4000, 8000), Bgm::Disadvantage);
        assert_eq!(Bgm::for_lp(8000, 4000), Bgm::Advantage);
        assert_eq!(Bgm::for_lp(0, 8000), Bgm::Duel);
    }
}
