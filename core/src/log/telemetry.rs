//! Who this install is and where its duel logs go: kept in
//! `saves/settings.txt` (see [`crate::settings_file`]) as `player_id`,
//! `send_logs` (`on` / `off`), `telemetry_token` and `telemetry_url`.
//!
//! The game has a **bootstrap key** built in (`telemetry/keys/telemetry.key` when it
//! was built; see `telemetry/keys/README.md`). The key can do one thing: trade this
//! install's player id (a random UUID) for an **app token** at
//! `POST /v1/token`. The app token is what sends logs; it is kept here and
//! replaced when the server stops taking it.

use std::path::Path;

use crate::settings_file;

/// The telemetry server built in: `DUEL_TELEMETRY_URL` when the game was
/// built (see `core/build.rs`), else the game's own. Set but empty in the
/// environment: none, so logs are kept and never sent.
pub const BUILT_IN_URL: &str = match option_env!("DUEL_TELEMETRY_URL") {
    Some(url) => url,
    None => "https://ygospirit.duckdns.org/telemetry",
};

/// Made on first run with a new random player id.
#[derive(Debug, Clone, PartialEq)]
pub struct Telemetry {
    /// This install (a UUID), in every log it sends.
    pub player_id: String,
    /// Send finished duels' logs to the server.
    pub enabled: bool,
    /// The app token the server gave this player (kept between runs).
    pub token: Option<String>,
    pub url: Option<String>,
}

/// A random (version 4) UUID.
pub fn new_uuid() -> String {
    let b = rand::random::<u128>().to_be_bytes();
    let mut b = b;
    b[6] = (b[6] & 0x0f) | 0x40;
    b[8] = (b[8] & 0x3f) | 0x80;
    let h: String = b.iter().map(|x| format!("{x:02x}")).collect();
    format!("{}-{}-{}-{}-{}", &h[0..8], &h[8..12], &h[12..16], &h[16..20], &h[20..32])
}

/// `8-4-4-4-12` hex digits.
pub fn is_uuid(s: &str) -> bool {
    s.len() == 36
        && s.bytes().enumerate().all(|(i, b)| if matches!(i, 8 | 13 | 18 | 23) { b == b'-' } else { b.is_ascii_hexdigit() })
}

impl Telemetry {
    /// A new install's: a new player id, sending on.
    pub fn new() -> Self {
        Self { player_id: new_uuid(), enabled: true, token: None, url: None }
    }

    /// Read it from the settings file `path`; a new player id (saved there)
    /// if it has none, or one that is not a UUID.
    pub fn load_or_create(path: &Path) -> Self {
        let mut t = Self { player_id: String::new(), enabled: true, token: None, url: None };
        for (k, v) in settings_file::read(path) {
            match k.as_str() {
                "player_id" => t.player_id = v,
                "send_logs" => t.enabled = v != "off",
                "telemetry_token" => t.token = Some(v).filter(|v| !v.is_empty()),
                "telemetry_url" => t.url = Some(v).filter(|v| !v.is_empty()),
                _ => {}
            }
        }
        if !is_uuid(&t.player_id) {
            t.player_id = new_uuid();
            t.save(path);
        }
        t
    }

    /// Write its keys to the settings file `path` (keeping the others).
    pub fn save(&self, path: &Path) {
        let pairs = [
            ("player_id", Some(self.player_id.clone())),
            ("send_logs", Some(if self.enabled { "on" } else { "off" }.to_string())),
            ("telemetry_token", self.token.clone()),
            ("telemetry_url", self.url.clone()),
        ];
        if let Err(e) = settings_file::update(path, &pairs) {
            eprintln!("telemetry ({}): {e}", path.display());
        }
    }

    /// The bootstrap key: `DUEL_TELEMETRY_KEY`, else the one built in.
    pub fn key() -> Option<String> {
        std::env::var("DUEL_TELEMETRY_KEY")
            .ok()
            .or_else(|| option_env!("DUEL_TELEMETRY_KEY").map(str::to_string))
            .map(|k| k.trim().to_string())
            .filter(|k| !k.is_empty())
    }

    /// The server: `telemetry_url` in the settings, else
    /// `DUEL_TELEMETRY_URL` at run time, else the one built in.
    pub fn url(&self) -> Option<String> {
        [self.url.clone(), std::env::var("DUEL_TELEMETRY_URL").ok(), Some(BUILT_IN_URL.to_string())]
            .into_iter()
            .flatten()
            .map(|u| u.trim().trim_end_matches('/').to_string())
            .find(|u| !u.is_empty())
    }

    /// Logs are sent: on, there is a server, and a token or a key to get one.
    pub fn sends(&self) -> bool {
        self.enabled && self.url().is_some() && (self.token.is_some() || Self::key().is_some())
    }
}

impl Default for Telemetry {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn made_once_then_kept() {
        let dir = std::env::temp_dir().join(format!("duel-telemetry-{}", super::super::new_id()));
        let path = dir.join("settings.txt");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(&path, "music=2\n").unwrap();
        let mut a = Telemetry::load_or_create(&path);
        let b = Telemetry::load_or_create(&path);
        assert_eq!(a.player_id, b.player_id);
        assert!(a.enabled && is_uuid(&a.player_id));
        a.enabled = false;
        a.token = Some("tok".into());
        a.save(&path);
        assert_eq!(Telemetry::load_or_create(&path), a);
        // The other settings are kept.
        assert!(std::fs::read_to_string(&path).unwrap().starts_with("music=2\n"));
        // A player id that is not a UUID gets a new one.
        std::fs::write(&path, "player_id=abc\nsend_logs=off\n").unwrap();
        assert!(is_uuid(&Telemetry::load_or_create(&path).player_id));
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn uuids_are_version_4() {
        let u = new_uuid();
        assert!(is_uuid(&u), "{u}");
        assert_eq!(&u[14..15], "4");
        assert!(matches!(&u[19..20], "8" | "9" | "a" | "b"));
        assert_ne!(u, new_uuid());
    }
}
