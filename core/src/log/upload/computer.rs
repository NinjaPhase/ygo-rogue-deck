//! Sending logs from a computer: ureq, on a thread of its own.

use std::path::{Path, PathBuf};
use std::time::Duration;

use super::{DUELS, RUNS, SendError, TokenReply, Telemetry, gzip, no_key, no_server, pending};

fn agent() -> ureq::Agent {
    crate::net::agent(Some(Duration::from_secs(20)), None)
}

fn sent(r: Result<ureq::http::Response<ureq::Body>, ureq::Error>) -> Result<ureq::http::Response<ureq::Body>, SendError> {
    match r {
        Ok(res) => Ok(res),
        Err(ureq::Error::StatusCode(status)) => Err(SendError::of(status)),
        Err(e) => Err(SendError::Other(e.to_string())),
    }
}

/// Trade the bootstrap `key` and `player_id` for an app token.
pub fn fetch_token(url: &str, key: &str, player_id: &str) -> Result<String, String> {
    let body = serde_json::json!({ "player_id": player_id }).to_string();
    let mut res = sent(
        agent()
            .post(format!("{}/v1/token", url.trim_end_matches('/')))
            .header("Authorization", format!("Bearer {key}"))
            .header("Content-Type", "application/json")
            .send(body.as_bytes()),
    )
    .map_err(|e| format!("getting a token: {e}"))?;
    let reply: TokenReply = res.body_mut().read_json().map_err(|e| format!("getting a token: {e}"))?;
    Ok(reply.token)
}

/// Send one log file's text with an app token.
pub fn send(url: &str, token: &str, text: &str) -> Result<(), SendError> {
    send_to(url, DUELS, token, text)
}

fn send_to(url: &str, (route, kind): (&str, &str), token: &str, text: &str) -> Result<(), SendError> {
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

/// Sends logs for one player, getting (and keeping) app tokens as needed.
pub struct Sender<'a> {
    pub t: &'a mut Telemetry,
    /// Where to keep a new token (`settings.txt`); `None`: memory only.
    pub save_to: Option<&'a Path>,
}

impl Sender<'_> {
    fn url(&self) -> Result<String, SendError> {
        self.t.url().ok_or_else(no_server)
    }

    pub(in crate::log) fn token(&mut self, renew: bool) -> Result<String, SendError> {
        if !renew && let Some(t) = &self.t.token {
            return Ok(t.clone());
        }
        let key = Telemetry::key().ok_or_else(no_key)?;
        let token = fetch_token(&self.url()?, &key, &self.t.player_id).map_err(SendError::Other)?;
        self.t.token = Some(token.clone());
        if let Some(p) = self.save_to {
            self.t.save_token(p);
        }
        Ok(token)
    }

    fn post(&mut self, to: (&str, &str), text: &str) -> Result<(), SendError> {
        let url = self.url()?;
        let token = self.token(false)?;
        match send_to(&url, to, &token, text) {
            Err(SendError::Unauthorized) => {
                let token = self.token(true)?;
                send_to(&url, to, &token, text)
            }
            r => r,
        }
    }

    /// Send every run record in `dir` not sent as it is now (see
    /// [`crate::log::runs`]). One written again meanwhile stays, to be sent again.
    pub fn send_runs(&mut self, dir: &Path) -> (usize, Option<String>) {
        if !self.t.sends() {
            return (0, None);
        }
        let (mut n, mut refused) = (0, None);
        for p in crate::log::runs::pending(dir) {
            let Ok(text) = std::fs::read_to_string(&p) else { continue };
            match self.post(RUNS, &text) {
                Ok(()) => {}
                Err(SendError::Refused(e)) => {
                    refused = Some(format!("{}: {e}", p.display()));
                    continue;
                }
                Err(e) => return (n, Some(e.to_string())),
            }
            n += 1;
            if std::fs::read_to_string(&p).is_ok_and(|now| now == text)
                && let Err(e) = std::fs::rename(&p, p.with_extension("sent.json"))
            {
                return (n, Some(format!("{}: {e}", p.display())));
            }
        }
        (n, refused)
    }

    /// Send `path` and mark it sent.
    pub fn send_file(&mut self, path: &Path) -> Result<PathBuf, SendError> {
        let io = |e: std::io::Error| SendError::Other(format!("{}: {e}", path.display()));
        let text = std::fs::read_to_string(path).map_err(io)?;
        self.post(DUELS, &text)?;
        let done = path.with_extension("sent.jsonl");
        std::fs::rename(path, &done).map_err(io)?;
        Ok(done)
    }

    /// Send every finished, unsent log in `dir`. Returns how many went and
    /// the error that stopped it, if one did (the rest wait), or the last
    /// log the server refused (they don't hold up the others).
    pub fn send_pending(&mut self, dir: &Path) -> (usize, Option<String>) {
        if !self.t.sends() {
            return (0, None);
        }
        let (mut n, mut refused) = (0, None);
        for p in pending(dir) {
            match self.send_file(&p) {
                Ok(_) => n += 1,
                Err(SendError::Refused(e)) => refused = Some(format!("{}: {e}", p.display())),
                Err(e) => return (n, Some(e.to_string())),
            }
        }
        (n, refused)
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
            crate::log::trouble(&format!("duel logs: {e}"));
        }
    });
}
