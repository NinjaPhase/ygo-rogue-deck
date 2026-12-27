//! From a browser: the page's own `WebSocket`, looked after every quarter of a
//! second while the game goes on.

use std::cell::{Cell, RefCell};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;

use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;
use web_sys::{CloseEvent, MessageEvent, WebSocket};

use super::{BEAT, End, Feed, OK, Tries, address};
use crate::log::Telemetry;
use crate::log::upload::page::token;
use crate::plat::time::{Duration, Instant};
use crate::plat::web::sleep;

/// How often to look for new lines.
const LOOK: i32 = 250;
/// The most a connection may take to be made.
const PATIENCE: Duration = Duration::from_secs(10);

pub(super) fn start(file: PathBuf, feed: Arc<Feed>) {
    wasm_bindgen_futures::spawn_local(async move {
        let mut tries = Tries::default();
        loop {
            let end = once(&file, &feed, tries.renew).await;
            let Some(wait) = tries.after(end) else { return };
            let until = Instant::now() + wait;
            while Instant::now() < until {
                sleep(LOOK).await;
                let log = feed.log();
                if log.cut || log.ended {
                    return;
                }
            }
        }
    });
}

/// A socket, and what its events said. Its handlers go with it.
struct Socket {
    ws: WebSocket,
    ok: Rc<Cell<bool>>,
    closed: Rc<RefCell<Option<(u16, String)>>>,
    _message: Closure<dyn FnMut(MessageEvent)>,
    _close: Closure<dyn FnMut(CloseEvent)>,
}

impl Socket {
    fn open(url: &str) -> Result<Self, String> {
        let ws = WebSocket::new(url).map_err(|e| format!("{e:?}"))?;
        let (ok, closed) = (Rc::new(Cell::new(false)), Rc::new(RefCell::new(None)));
        let (o, c) = (ok.clone(), closed.clone());
        let _message = Closure::<dyn FnMut(MessageEvent)>::new(move |e: MessageEvent| {
            if e.data().as_string().as_deref() == Some(OK) {
                o.set(true);
            }
        });
        let _close = Closure::<dyn FnMut(CloseEvent)>::new(move |e: CloseEvent| *c.borrow_mut() = Some((e.code(), e.reason())));
        ws.set_onmessage(Some(_message.as_ref().unchecked_ref()));
        ws.set_onclose(Some(_close.as_ref().unchecked_ref()));
        Ok(Self { ws, ok, closed, _message, _close })
    }

    /// What ended it, if it has.
    fn end(&self, worked: bool) -> Option<End> {
        self.closed.borrow().as_ref().map(|(code, reason)| End::of(*code, reason, worked))
    }
}

impl Drop for Socket {
    fn drop(&mut self) {
        self.ws.set_onmessage(None);
        self.ws.set_onclose(None);
        // (What was sent still goes first.)
        let _ = self.ws.close();
    }
}

/// One connection, until it ends.
async fn once(file: &Path, feed: &Feed, renew: bool) -> End {
    // Read each time: the player may have turned it off.
    let mut t = Telemetry::load_or_create(file);
    if !t.sends() {
        return End::Done;
    }
    let Some(url) = t.url() else { return End::Done };
    let token = match token(&mut t, &url, file, renew).await {
        Ok(t) => t,
        Err(e) => return End::Lost(e.to_string(), false),
    };
    let s = match Socket::open(&address(&url)) {
        Ok(s) => s,
        Err(e) => return End::Lost(e, false),
    };
    let since = Instant::now();
    let mut asked = false;
    while !s.ok.get() {
        if let Some(end) = s.end(false) {
            return end;
        }
        if since.elapsed() > PATIENCE {
            return End::Lost("no answer".into(), false);
        }
        if !asked && s.ws.ready_state() == WebSocket::OPEN {
            asked = true;
            let _ = s.ws.send_with_str(&token);
        }
        sleep(50).await;
    }
    let (mut sent, mut last) = (0, Instant::now());
    loop {
        if let Some(end) = s.end(since.elapsed() > BEAT) {
            return end;
        }
        let (new, over) = {
            let log = feed.log();
            if log.cut {
                return End::Done;
            }
            (log.lines[sent..].to_vec(), log.ended)
        };
        for l in &new {
            let _ = s.ws.send_with_str(l);
        }
        sent += new.len();
        if !new.is_empty() {
            last = Instant::now();
        } else if last.elapsed() > BEAT {
            let _ = s.ws.send_with_str("");
            last = Instant::now();
        }
        if over {
            return End::Done;
        }
        sleep(LOOK).await;
    }
}
