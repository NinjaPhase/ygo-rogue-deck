//! Sending finished duel logs to the telemetry server.
//!
//! 1. With no app token yet, `POST {url}/v1/token` with the bootstrap key
//!    (as a bearer token) and `{"player_id": "<uuid>"}` gets one (kept in
//!    `settings.txt`).
//! 2. Each log goes gzipped to `POST {url}/v1/duels` with the app token.
//!    Once the server has it, `<id>.jsonl` is renamed `<id>.sent.jsonl`; a
//!    log that fails stays as it was and is tried again next time.
//! 3. If the server refuses the app token (expired, or its secret changed),
//!    a new one is fetched and the log sent again, once.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::Duration;

use super::{Line, Telemetry};

/// Gzip `text`.
pub fn gzip(text: &[u8]) -> Vec<u8> {
    let mut enc = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
    let _ = enc.write_all(text);
    enc.finish().unwrap_or_default()
}

fn agent() -> ureq::Agent {
    crate::net::agent(Some(Duration::from_secs(20)), None)
}

/// Why a send failed.
#[derive(Debug)]
pub enum SendError {
    /// The server refused the token (401).
    Unauthorized,
    Other(String),
}

impl std::fmt::Display for SendError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SendError::Unauthorized => write!(f, "the server refused the token"),
            SendError::Other(e) => write!(f, "{e}"),
        }
    }
}

fn sent(r: Result<ureq::http::Response<ureq::Body>, ureq::Error>) -> Result<ureq::http::Response<ureq::Body>, SendError> {
    match r {
        Ok(res) => Ok(res),
        Err(ureq::Error::StatusCode(401)) => Err(SendError::Unauthorized),
        Err(e) => Err(SendError::Other(e.to_string())),
    }
}

/// Trade the bootstrap `key` and `player_id` for an app token.
pub fn fetch_token(url: &str, key: &str, player_id: &str) -> Result<String, String> {
    #[derive(serde::Deserialize)]
    struct Reply {
        token: String,
    }
    let body = serde_json::json!({ "player_id": player_id }).to_string();
    let mut res = sent(
        agent()
            .post(format!("{}/v1/token", url.trim_end_matches('/')))
            .header("Authorization", format!("Bearer {key}"))
            .header("Content-Type", "application/json")
            .send(body.as_bytes()),
    )
    .map_err(|e| format!("getting a token: {e}"))?;
    let reply: Reply = res.body_mut().read_json().map_err(|e| format!("getting a token: {e}"))?;
    Ok(reply.token)
}

/// Send one log file's text with an app token.
pub fn send(url: &str, token: &str, text: &str) -> Result<(), SendError> {
    send_to(url, "/v1/duels", "application/x-ndjson", token, text)
}

fn send_to(url: &str, route: &str, kind: &str, token: &str, text: &str) -> Result<(), SendError> {
    let body = gzip(text.as_bytes());
    sent(
        agent()
            .post(format!("{}{route}", url.trim_end_matches('/')))
            .header("Authorization", format!("Bearer {token}"))
            .header("Content-Type", kind)
            .header("Content-Encoding", "gzip")
            .send(&body[..]),
    )
    .map(|_| ())
}

/// Whether a log file is a finished duel (its last line is the result).
fn finished(text: &str) -> bool {
    text.lines()
        .rev()
        .find(|l| !l.trim().is_empty())
        .and_then(|l| serde_json::from_str::<Line>(l).ok())
        .is_some_and(|l| matches!(l, Line::Result(_)))
}

/// Logs in `dir` that are finished and not yet sent.
pub fn pending(dir: &Path) -> Vec<PathBuf> {
    let Ok(rd) = std::fs::read_dir(dir) else { return Vec::new() };
    let mut v: Vec<PathBuf> = rd
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            let name = p.file_name().and_then(|n| n.to_str()).unwrap_or("");
            name.ends_with(".jsonl") && !name.ends_with(".sent.jsonl")
        })
        .filter(|p| std::fs::read_to_string(p).is_ok_and(|t| finished(&t)))
        .collect();
    v.sort();
    v
}

/// Sends logs for one player, getting (and keeping) app tokens as needed.
pub struct Sender<'a> {
    pub t: &'a mut Telemetry,
    /// Where to keep a new token (`settings.txt`); `None`: memory only.
    pub save_to: Option<&'a Path>,
}

impl Sender<'_> {
    fn url(&self) -> Result<String, String> {
        self.t.url().ok_or_else(|| "no telemetry server (DUEL_TELEMETRY_URL when built)".to_string())
    }

    fn token(&mut self, renew: bool) -> Result<String, String> {
        if !renew && let Some(t) = &self.t.token {
            return Ok(t.clone());
        }
        let key = Telemetry::key().ok_or("no telemetry key built in (see telemetry/keys/README.md)")?;
        let token = fetch_token(&self.url()?, &key, &self.t.player_id)?;
        self.t.token = Some(token.clone());
        if let Some(p) = self.save_to {
            self.t.save(p);
        }
        Ok(token)
    }

    fn post(&mut self, route: &str, kind: &str, text: &str) -> Result<(), String> {
        let url = self.url()?;
        let token = self.token(false)?;
        match send_to(&url, route, kind, &token, text) {
            Err(SendError::Unauthorized) => {
                let token = self.token(true)?;
                send_to(&url, route, kind, &token, text).map_err(|e| e.to_string())
            }
            r => r.map_err(|e| e.to_string()),
        }
    }

    /// Send every run record in `dir` not sent as it is now (see
    /// [`super::runs`]). One written again meanwhile stays, to be sent again.
    pub fn send_runs(&mut self, dir: &Path) -> (usize, Option<String>) {
        if !self.t.enabled {
            return (0, None);
        }
        let mut n = 0;
        for p in super::runs::pending(dir) {
            let Ok(text) = std::fs::read_to_string(&p) else { continue };
            if let Err(e) = self.post("/v1/runs", "application/json", &text) {
                return (n, Some(e));
            }
            n += 1;
            if std::fs::read_to_string(&p).is_ok_and(|now| now == text)
                && let Err(e) = std::fs::rename(&p, p.with_extension("sent.json"))
            {
                return (n, Some(format!("{}: {e}", p.display())));
            }
        }
        (n, None)
    }

    /// Send `path` and mark it sent.
    pub fn send_file(&mut self, path: &Path) -> Result<PathBuf, String> {
        let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
        self.post("/v1/duels", "application/x-ndjson", &text)?;
        let done = path.with_extension("sent.jsonl");
        std::fs::rename(path, &done).map_err(|e| format!("{}: {e}", path.display()))?;
        Ok(done)
    }

    /// Send every finished, unsent log in `dir`. Returns how many went and
    /// the error that stopped it, if one did (the rest wait).
    pub fn send_pending(&mut self, dir: &Path) -> (usize, Option<String>) {
        if !self.t.enabled {
            return (0, None);
        }
        let mut n = 0;
        for p in pending(dir) {
            match self.send_file(&p) {
                Ok(_) => n += 1,
                Err(e) => return (n, Some(e)),
            }
        }
        (n, None)
    }
}

/// Send `dir`'s pending logs, then `runs`' records, on a background thread, as the settings file
/// `telemetry_file` says (read there, so a token another run saved is
/// used). Errors go to stderr.
pub fn send_pending_in_background(telemetry_file: PathBuf, dir: PathBuf, runs: PathBuf) {
    let _ = std::thread::Builder::new().name("duel-log-upload".into()).spawn(move || {
        let mut t = Telemetry::load_or_create(&telemetry_file);
        if !t.sends() {
            return;
        }
        let mut sender = Sender { t: &mut t, save_to: Some(&telemetry_file) };
        let duels = sender.send_pending(&dir).1;
        for e in duels.into_iter().chain(sender.send_runs(&runs).1) {
            eprintln!("[duel log upload] {e}");
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_finished_logs_are_pending() {
        assert!(!finished(r#"{"type":"step"}"#));
        assert!(finished(
            "{}\n{\"type\":\"result\",\"winner\":0,\"reason\":\"LifePoints\",\"turns\":5,\"steps\":9,\"lp\":[1,0],\"duration_ms\":3}\n\n"
        ));
        let z = gzip(b"hello hello hello");
        let mut out = String::new();
        std::io::Read::read_to_string(&mut flate2::read::GzDecoder::new(&z[..]), &mut out).unwrap();
        assert_eq!(out, "hello hello hello");
    }
}
