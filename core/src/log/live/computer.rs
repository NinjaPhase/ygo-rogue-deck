//! From a computer: a thread for each duel, with a socket of its own.

use std::net::{TcpStream, ToSocketAddrs};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use tungstenite::client::IntoClientRequest;
use tungstenite::stream::{MaybeTlsStream, Mode};
use tungstenite::{Connector, Error, Message, WebSocket};

use super::{BEAT, End, Feed, OK, Tries, address};
use crate::log::Telemetry;
use crate::log::upload::Sender;

type Socket = WebSocket<MaybeTlsStream<TcpStream>>;

/// The most a connection may take to be made, or a message to go.
const PATIENCE: Duration = Duration::from_secs(10);
/// How long to look whether the server closed it.
const GLANCE: Duration = Duration::from_millis(5);

pub(super) fn start(file: PathBuf, feed: Arc<Feed>) {
    let _ = std::thread::Builder::new().name("live-duel".into()).spawn(move || {
        let mut tries = Tries::default();
        loop {
            let end = once(&file, &feed, tries.renew);
            let Some(wait) = tries.after(end) else { return };
            // (A duel that is over isn't worth another try: its whole log is
            // sent anyway.)
            if !rest(&feed, wait) {
                return;
            }
        }
    });
}

/// Wait `d`. Whether there is still a duel to send.
fn rest(feed: &Feed, d: Duration) -> bool {
    let until = Instant::now() + d;
    let mut log = feed.log();
    loop {
        if log.cut || log.ended {
            return false;
        }
        let left = until.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return true;
        }
        log = feed.more.wait_timeout(log, left).unwrap_or_else(|e| e.into_inner()).0;
    }
}

/// The most a read may wait from here on.
fn patience(s: &Socket, d: Duration) -> std::io::Result<()> {
    match s.get_ref() {
        MaybeTlsStream::Rustls(t) => t.sock.set_read_timeout(Some(d)),
        MaybeTlsStream::Plain(t) => t.set_read_timeout(Some(d)),
        _ => Err(std::io::Error::other("an unknown kind of socket")),
    }
}

fn connect(url: &str) -> Result<Socket, String> {
    let request = url.into_client_request().map_err(|e| e.to_string())?;
    let uri = request.uri();
    let tls = matches!(tungstenite::client::uri_mode(uri).map_err(|e| e.to_string())?, Mode::Tls);
    let host = uri.host().ok_or("no host")?.trim_matches(['[', ']']);
    let port = uri.port_u16().unwrap_or(if tls { 443 } else { 80 });
    let mut last = format!("{host}: no address");
    let stream = (host, port)
        .to_socket_addrs()
        .map_err(|e| format!("{host}: {e}"))?
        .find_map(|a| TcpStream::connect_timeout(&a, PATIENCE).map_err(|e| last = format!("{a}: {e}")).ok())
        .ok_or(last)?;
    for r in [stream.set_nodelay(true), stream.set_read_timeout(Some(PATIENCE)), stream.set_write_timeout(Some(PATIENCE))] {
        r.map_err(|e| e.to_string())?;
    }
    let connector = if tls { Connector::Rustls(crate::net::tls()) } else { Connector::Plain };
    tungstenite::client_tls_with_config(request, stream, None, Some(connector)).map(|(s, _)| s).map_err(|e| e.to_string())
}

/// What ended it, if the server closed it or it broke.
fn closed(r: Result<Message, Error>, worked: bool) -> Option<End> {
    match r {
        Ok(Message::Close(Some(f))) => Some(End::of(f.code.into(), &f.reason, worked)),
        Ok(Message::Close(None)) => Some(End::Lost("closed".into(), worked)),
        Ok(_) => None,
        Err(Error::Io(e)) if matches!(e.kind(), std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut) => None,
        Err(e) => Some(End::Lost(e.to_string(), worked)),
    }
}

/// One connection, until it ends.
fn once(file: &Path, feed: &Feed, renew: bool) -> End {
    // Read each time: the player may have turned it off.
    let mut t = Telemetry::load_or_create(file);
    if !t.sends() {
        return End::Done;
    }
    let Some(url) = t.url() else { return End::Done };
    let token = match (Sender { t: &mut t, save_to: Some(file) }).token(renew) {
        Ok(t) => t,
        Err(e) => return End::Lost(e.to_string(), false),
    };
    let mut s = match connect(&address(&url)) {
        Ok(s) => s,
        Err(e) => return End::Lost(e, false),
    };
    if let Err(e) = s.send(Message::text(token)) {
        return End::Lost(e.to_string(), false);
    }
    match s.read() {
        Ok(Message::Text(t)) if t.as_str() == OK => {}
        r => return closed(r, false).unwrap_or_else(|| End::Lost("no answer".into(), false)),
    }
    if let Err(e) = patience(&s, GLANCE) {
        return End::Lost(e.to_string(), false);
    }
    let since = Instant::now();
    let mut sent = 0;
    loop {
        let (new, ended) = {
            let log = feed.log();
            let quiet = |l: &mut super::Log| l.lines.len() == sent && !l.ended && !l.cut;
            let (log, _) = feed.more.wait_timeout_while(log, BEAT, quiet).unwrap_or_else(|e| e.into_inner());
            if log.cut {
                drop(log);
                let _ = s.close(None);
                let _ = s.flush();
                return End::Done;
            }
            (log.lines[sent..].to_vec(), log.ended)
        };
        // Held up for a while: it had worked.
        let worked = since.elapsed() > BEAT;
        let messages: Vec<Message> = if new.is_empty() { vec![Message::text("")] } else { new.iter().map(|l| Message::text(&**l)).collect() };
        for m in messages {
            if feed.log().cut {
                break;
            }
            if let Err(e) = s.send(m) {
                // Closed by the server: its reason may still be there.
                return closed(s.read(), worked).unwrap_or_else(|| End::Lost(e.to_string(), worked));
            }
        }
        sent += new.len();
        if let Some(end) = closed(s.read(), worked) {
            return end;
        }
        if ended && feed.log().lines.len() == sent {
            // Close it properly, so the last lines are read before it is gone.
            let _ = patience(&s, PATIENCE);
            let _ = s.close(None);
            while s.read().is_ok() {}
            return End::Done;
        }
    }
}
