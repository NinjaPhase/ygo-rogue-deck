//! Where the game's files are: each from its environment variable, else its
//! place in the repo.

use std::path::{Path, PathBuf};

use duel_core::{CardDb, CardId, RuleAgent};
use gpui_kit::ImageSource;

/// The repo's root (where this was built): only debug builds and tests
/// fall back to it, so a release carries no path from the machine that
/// built it.
pub const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/..");

/// Where the game's files are: the first of the folder the game's exe is
/// in and the folder it was started from that has an `assets/` folder;
/// else, in a debug build, the repo's root; else the exe's folder.
pub(crate) fn base() -> PathBuf {
    let exe_dir = std::env::current_exe().ok().and_then(|exe| exe.parent().map(Path::to_path_buf));
    let found = [exe_dir.clone(), std::env::current_dir().ok()].into_iter().flatten().find(|dir| dir.join("assets").is_dir());
    found.unwrap_or_else(|| if cfg!(debug_assertions) { PathBuf::from(ROOT) } else { exe_dir.unwrap_or_default() })
}

/// A path from an env var, or the default under `base()`.
pub(crate) fn path_from(var: &str, default: &str) -> PathBuf {
    std::env::var(var).map(PathBuf::from).unwrap_or_else(|_| base().join(default))
}

/// The saves folder: `DUEL_SAVES`, or `saves/`.
pub fn saves_dir() -> PathBuf {
    path_from("DUEL_SAVES", "saves")
}

/// The sound pack: `DUEL_SOUND`, or `assets/sound/`.
pub fn sound_dir() -> PathBuf {
    path_from("DUEL_SOUND", "assets/sound")
}

/// Rogue Mode's data: `DUEL_ROGUE`, or `assets/data/rogue/`.
pub fn rogue_dir() -> PathBuf {
    path_from("DUEL_ROGUE", "assets/data/rogue")
}

/// Story Mode's data: `DUEL_STORY`, or `assets/data/story`.
pub fn story_dir() -> PathBuf {
    path_from("DUEL_STORY", "assets/data/story")
}

/// The AI's rules: `DUEL_AI`, or `assets/data/ai/2004.json`.
pub fn ai_file() -> PathBuf {
    path_from("DUEL_AI", "assets/data/ai/2004.json")
}

/// The card database (`DUEL_CARDS`, or `assets/data/cards/cards.db`).
pub fn load_db() -> Result<CardDb, String> {
    let cards = path_from("DUEL_CARDS", "assets/data/cards/cards.db");
    // With its compiled YGOScript effects (`cards.dat`, beside it).
    let mut db = CardDb::load(&cards).map_err(|e| format!("cards ({}): {e}", cards.display()))?;
    // The duelists' own boosters, next to the database.
    let packs = cards.parent().map(|d| d.join("packs")).unwrap_or_default();
    db.load_custom_packs(&packs).map_err(|e| e.to_string())?;
    // Only what plays as printed is handed out (`DUEL_UNGATED=1`: all of
    // it, to play-test cards and sigils that aren't scripted yet).
    if std::env::var_os("DUEL_UNGATED").is_none_or(|v| v != "1") {
        db.gate();
    }
    Ok(db)
}

/// The AI's rules, read from `ai_file()`.
pub fn load_ai() -> Result<RuleAgent, String> {
    let path = ai_file();
    RuleAgent::load(&path).map_err(|e| format!("AI ({}): {e}", path.display()))
}

/// The folders of images the screens draw from.
pub struct Paths {
    /// Card artwork the faces are drawn from (`crate::faces`), as
    /// `<id>.jpg` (and `<id>_<art>.jpg` for other arts).
    pub img: PathBuf,
    /// Booster pack art.
    pub packs: PathBuf,
    /// Sigil images.
    pub sigils: PathBuf,
    /// Rogue duelists' portraits.
    pub duelists: PathBuf,
    /// Skin textures (field, card back, ...).
    pub skin: PathBuf,
    /// Controller glyphs.
    pub glyphs: PathBuf,
    /// The UI's own images (the menu backdrops `bg.png`, `bg_shadow.png`).
    pub ui_img: PathBuf,
}

impl Paths {
    pub fn from_env() -> Self {
        Self {
            img: path_from("DUEL_IMG", "assets/img/cards_cropped"),
            packs: path_from("DUEL_PACKS", "assets/img/packs"),
            sigils: path_from("DUEL_SIGILS", "assets/img/sigils"),
            duelists: path_from("DUEL_DUELISTS", "assets/img/duelists"),
            skin: skin_dir(),
            glyphs: path_from("DUEL_GAMEPAD", "assets/img/gamepad"),
            ui_img: path_from("DUEL_UI_IMG", "assets/img/ui"),
        }
    }

    /// The card back.
    pub fn cover(&self) -> PathBuf {
        self.skin.join("cover.png")
    }
}

/// The skin's folder: `DUEL_SKIN`, or the bundled one.
pub fn skin_dir() -> PathBuf {
    path_from("DUEL_SKIN", "assets/textures/linkevo/Textures")
}

/// A card's picture when it has no face: the skin's `unknown` card.
pub fn unknown_card() -> PathBuf {
    let dir = skin_dir();
    ["jpg", "png"].iter().map(|e| dir.join(format!("unknown.{e}"))).find(|p| p.exists()).unwrap_or_else(|| dir.join("unknown.jpg"))
}

/// The picture of card `id`: its face, drawn from its artwork in
/// `img_dir` (else the `unknown` card).
pub fn card_path(img_dir: &Path, id: CardId) -> ImageSource {
    card_art_path(img_dir, id, None)
}

/// The picture of `id` with art `art` (`None`: standard art).
pub fn card_art_path(img_dir: &Path, id: CardId, art: Option<&str>) -> ImageSource {
    crate::faces::source(img_dir, id, art).unwrap_or_else(|| unknown_card().into())
}
