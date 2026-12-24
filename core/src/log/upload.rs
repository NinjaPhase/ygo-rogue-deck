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
//! 4. If it refuses the log itself, the others are still sent.
//!
//! In a browser ([`page`]) the page sends them, and what is sent isn't kept.

use std::io::Write;
use std::path::{Path, PathBuf};

use super::{Line, Telemetry};
use crate::plat::fs;

#[cfg(not(target_family = "wasm"))]
pub(super) mod computer;
#[cfg(not(target_family = "wasm"))]
pub use computer::{Sender, fetch_token, send, send_pending_in_background};
#[cfg(target_family = "wasm")]
pub(super) mod page;
#[cfg(target_family = "wasm")]
pub use page::send_pending_in_background;

const DUELS: (&str, &str) = ("/v1/duels", "application/x-ndjson");
const RUNS: (&str, &str) = ("/v1/runs", "application/json");

/// Gzip `text`.
pub fn gzip(text: &[u8]) -> Vec<u8> {
    let mut enc = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
    let _ = enc.write_all(text);
    enc.finish().unwrap_or_default()
}

/// Why a send failed.
#[derive(Debug)]
pub enum SendError {
    /// The server refused the token (401).
    Unauthorized,
    /// It won't have this log, now or later (400, 403, 413).
    Refused(String),
    Other(String),
}

impl SendError {
    /// What an answer other than 2xx means.
    fn of(status: u16) -> Self {
        match status {
            401 => SendError::Unauthorized,
            400 | 403 | 413 => SendError::Refused(format!("the server refused the log (HTTP {status})")),
            _ => SendError::Other(format!("HTTP {status}")),
        }
    }
}

impl std::fmt::Display for SendError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SendError::Unauthorized => write!(f, "the server refused the token"),
            SendError::Refused(e) | SendError::Other(e) => write!(f, "{e}"),
        }
    }
}

fn no_server() -> SendError {
    SendError::Other("no telemetry server (DUEL_TELEMETRY_URL when built)".to_string())
}

fn no_key() -> SendError {
    SendError::Other("no telemetry key built in (see telemetry/keys/README.md)".to_string())
}

#[derive(serde::Deserialize)]
struct TokenReply {
    token: String,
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
    let Ok(rd) = fs::read_dir(dir) else { return Vec::new() };
    let mut v: Vec<PathBuf> = rd
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            let name = p.file_name().and_then(|n| n.to_str()).unwrap_or("");
            name.ends_with(".jsonl") && !name.ends_with(".sent.jsonl")
        })
        .filter(|p| fs::read_to_string(p).is_ok_and(|t| finished(&t)))
        .collect();
    v.sort();
    v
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
        assert!(matches!(SendError::of(401), SendError::Unauthorized));
        assert!(matches!(SendError::of(403), SendError::Refused(_)));
        assert!(matches!(SendError::of(429), SendError::Other(_)), "tried again later");
        let z = gzip(b"hello hello hello");
        let mut out = String::new();
        std::io::Read::read_to_string(&mut flate2::read::GzDecoder::new(&z[..]), &mut out).unwrap();
        assert_eq!(out, "hello hello hello");
    }
}
