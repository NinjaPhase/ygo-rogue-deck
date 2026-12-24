//! Sending a duel's log as it is played, so it can be watched, and is known of
//! if it is never finished. The finished log is still sent whole
//! ([`super::upload`]): this one may be lost at any time.
//!
//! A WebSocket to `{url}/v1/live/send`:
//! 1. The app token is the first message (a page can't set a socket's
//!    headers). The server answers `ok`, or closes with one of the codes in
//!    [`super::wire`].
//! 2. The log so far, then each line as it is written, a message each.
//! 3. An empty message every [`BEAT`], as a player may think for minutes.
//!
//! A connection that drops is made again, and sent the whole log again: the
//! server skips what it has. The game never waits for any of it.
//!
//! On a computer it has a thread of its own ([`computer`]); in a browser the
//! page's timers do it ([`page`]).

use std::path::PathBuf;
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::time::Duration;

pub use super::wire::{BEAT, CLOSE_BUSY, CLOSE_REFUSED, CLOSE_REPLACED, CLOSE_TOKEN, OK, ROUTE};

#[cfg(not(target_family = "wasm"))]
mod computer;
#[cfg(target_family = "wasm")]
mod page;

/// The waits before trying again; the last from then on.
const RETRY: [Duration; 4] = [Duration::from_secs(2), Duration::from_secs(5), Duration::from_secs(15), Duration::from_secs(30)];

/// What is to be sent, shared by the duel and what sends it.
#[derive(Default)]
struct Feed {
    log: Mutex<Log>,
    more: Condvar,
}

#[derive(Default)]
struct Log {
    lines: Vec<Arc<str>>,
    /// No more lines will come.
    ended: bool,
    /// Send nothing more, not even these.
    cut: bool,
}

impl Feed {
    fn log(&self) -> MutexGuard<'_, Log> {
        self.log.lock().unwrap_or_else(|e| e.into_inner())
    }
}

/// How a connection ended.
enum End {
    /// All was sent, or nothing more may be.
    Done,
    /// The token was refused: a new one, then again.
    Token,
    /// Not this duel.
    Refused(String),
    /// Again later. `true`: it had worked for a while.
    Lost(String, bool),
}

impl End {
    /// What the server's close `code` means.
    fn of(code: u16, reason: &str, worked: bool) -> Self {
        match code {
            CLOSE_TOKEN => End::Token,
            CLOSE_REFUSED | CLOSE_REPLACED => End::Refused(format!("{code} {reason}")),
            _ => End::Lost(format!("closed: {code} {reason}"), worked),
        }
    }
}

/// When to try again, and whether with a new token.
#[derive(Default)]
struct Tries {
    failed: usize,
    renew: bool,
}

impl Tries {
    /// The wait before the next try; `None`: no more.
    fn after(&mut self, end: End) -> Option<Duration> {
        match end {
            End::Done => None,
            End::Refused(e) => {
                log(&e);
                None
            }
            // A new token refused too: as any other failure.
            End::Token if !self.renew => {
                self.renew = true;
                Some(Duration::ZERO)
            }
            End::Token => Some(self.wait()),
            End::Lost(e, worked) => {
                log(&e);
                if worked {
                    self.failed = 0;
                    self.renew = false;
                }
                Some(self.wait())
            }
        }
    }

    fn wait(&mut self) -> Duration {
        let d = RETRY[self.failed.min(RETRY.len() - 1)];
        self.failed += 1;
        d
    }
}

fn log(text: &str) {
    super::trouble(&format!("live duel: {text}"));
}

/// `http(s)://` as `ws(s)://`, at [`ROUTE`].
fn address(url: &str) -> String {
    let url = url.trim_end_matches('/');
    let ws = url.strip_prefix("https").map(|r| format!("wss{r}")).or_else(|| url.strip_prefix("http").map(|r| format!("ws{r}")));
    format!("{}{ROUTE}", ws.unwrap_or_else(|| url.to_string()))
}

/// A duel being sent. Dropped, what is left still goes, if it can.
pub struct Live(Arc<Feed>);

impl Live {
    /// Send `lines` and all that follow, as the settings file
    /// `telemetry_file` says (nothing, if the player said no).
    pub fn start(telemetry_file: PathBuf, lines: &[String]) -> Self {
        let feed = Arc::new(Feed::default());
        feed.log().lines = lines.iter().map(|l| l.as_str().into()).collect();
        #[cfg(not(target_family = "wasm"))]
        computer::start(telemetry_file, feed.clone());
        #[cfg(target_family = "wasm")]
        page::start(telemetry_file, feed.clone());
        Self(feed)
    }

    /// Another line was written.
    pub fn line(&self, text: &str) {
        self.0.log().lines.push(text.into());
        self.0.more.notify_one();
    }

    /// Send nothing more.
    pub fn cut(self) {
        self.0.log().cut = true;
    }
}

impl Drop for Live {
    fn drop(&mut self) {
        self.0.log().ended = true;
        self.0.more.notify_one();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn addresses() {
        assert_eq!(address("https://a.b/telemetry/"), "wss://a.b/telemetry/v1/live/send");
        assert_eq!(address("http://127.0.0.1:8088"), "ws://127.0.0.1:8088/v1/live/send");
    }

    #[test]
    fn it_tries_again_ever_less_often_and_renews_a_token_once() {
        let mut t = Tries::default();
        let lost = |worked| End::Lost("test".into(), worked);
        assert_eq!(t.after(End::Token), Some(Duration::ZERO));
        assert!(t.renew);
        let waits: Vec<_> = [End::Token, lost(false), lost(false), lost(false), lost(false)].into_iter().map(|e| t.after(e).unwrap().as_secs()).collect();
        assert_eq!(waits, [2, 5, 15, 30, 30]);
        // It worked for a while: from the start.
        assert_eq!(t.after(lost(true)), Some(RETRY[0]));
        assert!(!t.renew);
        assert_eq!(t.after(End::of(CLOSE_REFUSED, "", true)), None);
        assert_eq!(t.after(End::of(CLOSE_REPLACED, "", true)), None);
        assert!(t.after(End::of(CLOSE_BUSY, "", false)).is_some());
        assert_eq!(t.after(End::Done), None);
    }
}
