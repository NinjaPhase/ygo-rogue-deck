//! Sending logs from a browser: the page's `fetch`, while the game goes on.
//! They are held in memory only (see `plat::web`): one that can't be sent is
//! tried again with the next, until the page is closed.

use std::cell::Cell;
use std::path::{Path, PathBuf};

use super::{DUELS, RUNS, SendError, Telemetry, TokenReply, gzip, no_key, no_server, pending};
use crate::plat::{fs, web};

thread_local! {
    /// Logs are being sent; more came meanwhile.
    static BUSY: Cell<bool> = const { Cell::new(false) };
    static MORE: Cell<bool> = const { Cell::new(false) };
}

fn log(text: String) {
    crate::log::trouble(&format!("duel logs: {text}"));
}

async fn post(url: &str, auth: &str, kind: &str, encoding: Option<&str>, body: &[u8]) -> Result<String, SendError> {
    let auth = format!("Bearer {auth}");
    let mut headers = vec![("Authorization", auth.as_str()), ("Content-Type", kind)];
    headers.extend(encoding.map(|e| ("Content-Encoding", e)));
    match web::post(url, &headers, body).await.map_err(SendError::Other)? {
        (200..=299, text) => Ok(text),
        (status, _) => Err(SendError::of(status)),
    }
}

/// The player's app token, kept in the settings file `file`.
pub(in crate::log) async fn token(t: &mut Telemetry, url: &str, file: &Path, renew: bool) -> Result<String, SendError> {
    if !renew && let Some(token) = &t.token {
        return Ok(token.clone());
    }
    let key = Telemetry::key().ok_or_else(no_key)?;
    let body = serde_json::json!({ "player_id": t.player_id }).to_string();
    let failed = |e: String| SendError::Other(format!("getting a token: {e}"));
    let reply = post(&format!("{url}/v1/token"), &key, "application/json", None, body.as_bytes()).await.map_err(|e| failed(e.to_string()))?;
    let reply: TokenReply = serde_json::from_str(&reply).map_err(|e| failed(e.to_string()))?;
    t.token = Some(reply.token.clone());
    t.save_token(file);
    Ok(reply.token)
}

async fn send(t: &mut Telemetry, file: &Path, (route, kind): (&str, &str), text: &str) -> Result<(), SendError> {
    let url = t.url().ok_or_else(no_server)?;
    let (to, body) = (format!("{url}{route}"), gzip(text.as_bytes()));
    let auth = token(t, &url, file, false).await?;
    match post(&to, &auth, kind, Some("gzip"), &body).await {
        Err(SendError::Unauthorized) => {
            let auth = token(t, &url, file, true).await?;
            post(&to, &auth, kind, Some("gzip"), &body).await.map(|_| ())
        }
        r => r.map(|_| ()),
    }
}

/// Send all that waits, letting go of what the server has or won't have.
async fn send_all(file: &Path, duels: &Path, runs: &Path) -> Result<(), SendError> {
    // (Read now: the player may have turned it off.)
    let mut t = Telemetry::load_or_create(file);
    if !t.sends() {
        return Ok(());
    }
    let waiting = pending(duels).into_iter().map(|p| (p, DUELS)).chain(crate::log::runs::pending(runs).into_iter().map(|p| (p, RUNS)));
    for (path, to) in waiting {
        let Ok(text) = fs::read_to_string(&path) else { continue };
        match send(&mut t, file, to, &text).await {
            Ok(()) => {}
            Err(SendError::Refused(e)) => log(format!("{}: {e}", path.display())),
            Err(e) => return Err(e),
        }
        // A run's record written again meanwhile is still to be sent.
        if fs::read_to_string(&path).is_ok_and(|now| now == text) {
            let _ = fs::remove_file(&path);
        }
    }
    Ok(())
}

/// Send `duels`' pending logs, then `runs`' records, as the settings file
/// `file` says. Errors go to the console.
pub fn send_pending_in_background(file: PathBuf, duels: PathBuf, runs: PathBuf) {
    if BUSY.replace(true) {
        MORE.set(true);
        return;
    }
    wasm_bindgen_futures::spawn_local(async move {
        loop {
            MORE.set(false);
            if let Err(e) = send_all(&file, &duels, &runs).await {
                log(e.to_string());
            }
            if !MORE.get() {
                break;
            }
        }
        BUSY.set(false);
    });
}
