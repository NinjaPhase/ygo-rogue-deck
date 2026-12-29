//! Where the game's files are: each from its environment variable, else its
//! place in the repo.

use std::path::{Path, PathBuf};

use duel_core::{CardDb, CardId, RuleAgent};
use gpui_kit::ImageSource;
use crate::files::Files;

/// The repo's root (where this was built): only debug builds and tests
/// fall back to it, so a release carries no path from the machine that
/// built it.
pub const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/..");

/// Where the game's files are: the first of the folder the game's exe is
/// in and the folder it was started from that has an `assets/` folder;
/// else, in a debug build, the repo's root; else the exe's folder.
pub(crate) fn base() -> PathBuf {
    // In a browser: beside the page.
    if cfg!(target_family = "wasm") {
        return PathBuf::new();
    }
    let exe_dir = std::env::current_exe().ok().and_then(|exe| exe.parent().map(Path::to_path_buf));
    let found = [exe_dir.clone(), std::env::current_dir().ok()].into_iter().flatten().find(|dir| dir.join("assets").dir_on_disk());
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
    // Spirit Mode's packs.
    db.load_halves(spirit_dir().join("packs.json")).map_err(|e| e.to_string())?;
    // Only what plays as printed is handed out (`DUEL_UNGATED=1`: all of
    // it, to play-test cards and sigils that aren't scripted yet).
    if std::env::var_os("DUEL_UNGATED").is_none_or(|v| v != "1") {
        db.gate();
    }
    Ok(db)
}

/// Spirit Mode's data (`DUEL_SPIRIT_DATA`).
pub fn spirit_dir() -> PathBuf {
    path_from("DUEL_SPIRIT_DATA", "assets/data/spirit")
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
    /// The Duel Spirits' cutouts (Spirit Mode).
    pub spirits: PathBuf,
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
            spirits: path_from("DUEL_SPIRITS", "assets/img/spirits"),
            skin: skin_dir(),
            glyphs: path_from("DUEL_GAMEPAD", "assets/img/gamepad"),
            ui_img: path_from("DUEL_UI_IMG", "assets/img/ui"),
        }
    }

    /// A Duel Spirit's cutout, if it has one.
    pub fn cutout(&self, c: &duel_core::rogue::CharacterDef) -> Option<PathBuf> {
        (c.spirit.is_some() && !c.portrait.is_empty()).then(|| self.spirits.join(&c.portrait)).filter(|p| p.file_on_disk())
    }

    /// A duelist's portrait, or a Duel Spirit's cutout or else its card's
    /// art, if it is there.
    pub fn character(&self, c: &duel_core::rogue::CharacterDef) -> Option<PathBuf> {
        let path = match &c.spirit {
            Some(_) if self.cutout(c).is_some() => return self.cutout(c),
            Some(s) => self.img.join(format!("{}.jpg", s.card)),
            None => self.duelists.join(&c.portrait),
        };
        path.file_on_disk().then_some(path)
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
    ["jpg", "png"].iter().map(|e| dir.join(format!("unknown.{e}"))).find(|p| p.on_disk()).unwrap_or_else(|| dir.join("unknown.jpg"))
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

#[cfg(test)]
mod tests {
    use std::path::Path;

    /// The paths in `tools/release.py`'s list `name = [...]`.
    fn release_list(script: &str, name: &str) -> Vec<String> {
        let start = script.find(&format!("\n{name} = [")).unwrap_or_else(|| panic!("no {name} in release.py")) + name.len() + 5;
        let end = start + script[start..].find(']').unwrap();
        script[start..end].split(',').map(|p| p.trim().trim_matches('"').to_string()).filter(|p| !p.is_empty()).collect()
    }

    /// Every `"assets/..."` the game's code names, with the file it is in.
    fn named_assets(dir: &Path, out: &mut Vec<(String, String)>) {
        for e in std::fs::read_dir(dir).unwrap().flatten() {
            let path = e.path();
            if path.is_dir() {
                named_assets(&path, out);
            } else if path.extension().is_some_and(|x| x == "rs") {
                let text = std::fs::read_to_string(&path).unwrap();
                for (i, _) in text.match_indices("\"assets/") {
                    let lit = &text[i + 1..];
                    let lit = &lit[..lit.find('"').unwrap()];
                    out.push((lit.to_string(), path.display().to_string()));
                }
            }
        }
    }

    /// What the release ships (and the Steam Deck deploy stages) is
    /// `tools/release.py`'s DATA and ART: every asset the game reads must
    /// be in one of them, or a release (or the Deck) plays without it.
    #[test]
    fn the_release_ships_every_asset_the_game_reads() {
        let root = Path::new(super::ROOT);
        let script = std::fs::read_to_string(root.join("tools/release.py")).unwrap();
        let shipped: Vec<String> = [release_list(&script, "DATA"), release_list(&script, "ART")].concat();
        assert!(shipped.iter().any(|p| p == "assets/data"), "all of assets/data ships: {shipped:?}");
        let mut named = Vec::new();
        for src in ["ui/src", "core/src", "card_face/src"] {
            named_assets(&root.join(src), &mut named);
        }
        // Asset folders only (a test's made-up `assets/a.txt` isn't one);
        // the fonts are built into the game.
        let kinds = ["data", "img", "sound", "textures"];
        let missing: Vec<_> = named
            .iter()
            .filter(|(lit, _)| kinds.iter().any(|k| lit.starts_with(&format!("assets/{k}/")) || lit == &format!("assets/{k}")))
            .filter(|(lit, _)| !shipped.iter().any(|s| lit == s || lit.starts_with(&format!("{s}/"))))
            .collect();
        assert!(missing.is_empty(), "read by the game but not shipped by tools/release.py (add them to DATA or ART): {missing:?}");
        assert!(named.iter().any(|(lit, _)| lit == "assets/data/story"), "the scan finds the game's assets");
    }
}
