//! The game's files in a browser. `tools/web.py` lays them out:
//!
//! - `boot.bin`: what the game reads as it starts, in one download;
//! - `files.json`: every other file served beside the page (art, music) and
//!   its size, so the game can tell what is there without asking.
//!
//! What the game writes (saves, settings) goes to the browser's
//! `localStorage`, a few kilobytes a save. Its logs (`logs/`) are only held
//! in memory until they are sent: a Duel's would fill the storage, which the
//! saves need.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;

use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;

/// `localStorage` keys: this, then the file's path.
const STORED: &str = "ygo-rogue/";

#[derive(Default)]
struct Files {
    /// Files held in memory: `boot.bin`'s, saves, and those [`fetch`]ed.
    held: BTreeMap<String, Rc<[u8]>>,
    /// Files served beside the page, and their sizes.
    served: BTreeMap<String, u64>,
}

thread_local! {
    static FILES: RefCell<Files> = RefCell::default();
}

fn js_err(e: JsValue) -> String {
    e.as_string().or_else(|| js_sys::Reflect::get(&e, &"message".into()).ok()?.as_string()).unwrap_or_else(|| format!("{e:?}"))
}

fn window() -> web_sys::Window {
    web_sys::window().expect("the game runs in a page")
}

/// The address of the file at `path`, from the page's own.
pub fn url(path: &str) -> String {
    let base = window().document().and_then(|d| d.base_uri().ok().flatten()).unwrap_or_default();
    let path = String::from(js_sys::encode_uri_component(path)).replace("%2F", "/");
    web_sys::Url::new_with_base(&path, &base).map(|u| u.href()).unwrap_or(path)
}

async fn get(path: &str) -> Result<Vec<u8>, String> {
    let r = JsFuture::from(window().fetch_with_str(&url(path))).await.map_err(js_err)?;
    let r: web_sys::Response = r.unchecked_into();
    if !r.ok() {
        return Err(format!("{path}: HTTP {}", r.status()));
    }
    let buf = JsFuture::from(r.array_buffer().map_err(js_err)?).await.map_err(js_err)?;
    Ok(js_sys::Uint8Array::new(&buf).to_vec())
}

/// Fetch what the game needs to start, and the saves. Before anything else.
pub async fn boot() -> Result<(), String> {
    let listed: BTreeMap<String, u64> = serde_json::from_slice(&get("files.json").await?).map_err(|e| format!("files.json: {e}"))?;
    let boot = get("boot.bin").await?;
    // A u32 (how long the list is), the list as JSON ([[path, size], ..]),
    // then each file's bytes in that order.
    let bad = || "boot.bin: damaged".to_string();
    let n = u32::from_le_bytes(boot.get(..4).ok_or_else(bad)?.try_into().unwrap()) as usize;
    let list: Vec<(String, usize)> = serde_json::from_slice(boot.get(4..4 + n).ok_or_else(bad)?).map_err(|e| format!("boot.bin: {e}"))?;
    let mut at = 4 + n;
    FILES.with_borrow_mut(|f| {
        f.served = listed;
        for (path, size) in list {
            f.held.insert(path, boot.get(at..at + size).ok_or_else(bad)?.into());
            at += size;
        }
        for (path, bytes) in stored() {
            f.held.insert(path, bytes.into());
        }
        Ok(())
    })
}

/// Have the served file at `path` in memory, so reading it doesn't hold the
/// page up. Whether it is there.
pub async fn fetch(path: &std::path::Path) -> bool {
    let key = fs::key(path);
    if FILES.with_borrow(|f| f.held.contains_key(&key)) {
        return true;
    }
    if !FILES.with_borrow(|f| f.served.contains_key(&key)) {
        return false;
    }
    match get(&key).await {
        Ok(bytes) => {
            FILES.with_borrow_mut(|f| f.held.insert(key, bytes.into()));
            true
        }
        Err(_) => false,
    }
}

/// Let go of a [`fetch`]ed file (it can be fetched again).
pub fn release(path: &std::path::Path) {
    let key = fs::key(path);
    FILES.with_borrow_mut(|f| {
        if f.served.contains_key(&key) {
            f.held.remove(&key);
        }
    });
}

/// `POST` `body` to `url`: the reply's status and text.
pub async fn post(url: &str, headers: &[(&str, &str)], body: &[u8]) -> Result<(u16, String), String> {
    let init = web_sys::RequestInit::new();
    init.set_method("POST");
    init.set_body(&js_sys::Uint8Array::from(body));
    // It still arrives if the page is closed meanwhile. The browser takes
    // 64 KB of these at once, and refuses more.
    if body.len() < 48 * 1024 {
        js_sys::Reflect::set(&init, &"keepalive".into(), &true.into()).map_err(js_err)?;
    }
    let req = web_sys::Request::new_with_str_and_init(url, &init).map_err(js_err)?;
    for (k, v) in headers {
        req.headers().set(k, v).map_err(js_err)?;
    }
    let r = JsFuture::from(window().fetch_with_request(&req)).await.map_err(js_err)?;
    let r: web_sys::Response = r.unchecked_into();
    let text = JsFuture::from(r.text().map_err(js_err)?).await.map_err(js_err)?;
    Ok((r.status(), text.as_string().unwrap_or_default()))
}

/// Wait `ms` milliseconds (0: let the page draw and take input).
pub async fn sleep(ms: i32) {
    let wait = js_sys::Promise::new(&mut |done, _| {
        let _ = window().set_timeout_with_callback_and_timeout_and_arguments_0(&done, ms);
    });
    let _ = JsFuture::from(wait).await;
}

fn storage() -> Option<web_sys::Storage> {
    window().local_storage().ok().flatten()
}

/// Every file in the browser's storage.
fn stored() -> Vec<(String, Vec<u8>)> {
    let Some(s) = storage() else { return Vec::new() };
    (0..s.length().unwrap_or(0))
        .filter_map(|i| {
            let key = s.key(i).ok()??;
            let path = key.strip_prefix(STORED)?.to_string();
            Some((path, unhex(&s.get_item(&key).ok()??)?))
        })
        .collect()
}

fn store(path: &str, bytes: &[u8]) -> std::io::Result<()> {
    let hex: String = bytes.iter().map(|b| format!("{b:02x}")).collect();
    let s = storage().ok_or_else(|| std::io::Error::other("the browser's storage is off"))?;
    s.set_item(&format!("{STORED}{path}"), &hex).map_err(|e| std::io::Error::other(js_err(e)))
}

fn unhex(s: &str) -> Option<Vec<u8>> {
    let digits: Option<Vec<u8>> = s.chars().map(|c| Some(c.to_digit(16)? as u8)).collect();
    Some(digits?.chunks_exact(2).map(|d| d[0] << 4 | d[1]).collect())
}

/// The part of `std::fs` the game uses.
pub mod fs {
    use std::collections::BTreeSet;
    use std::ffi::OsString;
    use std::io::{Error, ErrorKind, Result};
    use std::path::{Component, Path, PathBuf};

    use super::{FILES, store, storage, url, STORED};

    /// `path` as files are listed: `/` between its parts, `..` worked out.
    pub(super) fn key(path: &Path) -> String {
        let mut parts: Vec<&str> = Vec::new();
        for c in path.components() {
            match c {
                Component::Normal(p) => parts.push(p.to_str().unwrap_or_default()),
                Component::ParentDir => {
                    parts.pop();
                }
                _ => {}
            }
        }
        parts.join("/")
    }

    fn missing(path: &Path) -> Error {
        Error::new(ErrorKind::NotFound, format!("{} is not there", path.display()))
    }

    /// Only what is written for good: not the temporary file a save is
    /// first written to, nor logs (see [`super`]).
    fn lasting(key: &str) -> bool {
        !key.ends_with(".tmp") && !key.starts_with("logs/")
    }

    /// A file being written on at its end (`plat::append`).
    pub struct File(PathBuf);

    impl File {
        pub(in crate::plat) fn at_end(path: &Path) -> Self {
            Self(path.to_path_buf())
        }
    }

    impl std::io::Write for File {
        fn write(&mut self, bytes: &[u8]) -> Result<usize> {
            let mut all = read(&self.0).unwrap_or_default();
            all.extend_from_slice(bytes);
            write(&self.0, all)?;
            Ok(bytes.len())
        }
        fn flush(&mut self) -> Result<()> {
            Ok(())
        }
    }

    /// The file's bytes. One not in memory is fetched there and then,
    /// holding the page up: [`super::fetch`] big ones first.
    pub fn read(path: impl AsRef<Path>) -> Result<Vec<u8>> {
        let path = path.as_ref();
        let key = key(path);
        if let Some(b) = FILES.with_borrow(|f| f.held.get(&key).cloned()) {
            return Ok(b.to_vec());
        }
        if !FILES.with_borrow(|f| f.served.contains_key(&key)) {
            return Err(missing(path));
        }
        let failed = |e| Error::other(format!("{key}: {}", super::js_err(e)));
        let r = web_sys::XmlHttpRequest::new().map_err(failed)?;
        r.open_with_async("GET", &url(&key), false).map_err(failed)?;
        // The only way to bytes from a request that is waited for: as text,
        // each byte a character.
        r.override_mime_type("text/plain; charset=x-user-defined").map_err(failed)?;
        r.send().map_err(failed)?;
        if r.status().unwrap_or(0) != 200 {
            return Err(missing(path));
        }
        let text = r.response_text().map_err(failed)?.unwrap_or_default();
        Ok(text.chars().map(|c| (c as u32 & 0xff) as u8).collect())
    }

    pub fn read_to_string(path: impl AsRef<Path>) -> Result<String> {
        String::from_utf8(read(path)?).map_err(|e| Error::new(ErrorKind::InvalidData, e))
    }

    pub fn write(path: impl AsRef<Path>, bytes: impl AsRef<[u8]>) -> Result<()> {
        let key = key(path.as_ref());
        if lasting(&key) {
            store(&key, bytes.as_ref())?;
        }
        FILES.with_borrow_mut(|f| f.held.insert(key, bytes.as_ref().into()));
        Ok(())
    }

    pub fn rename(from: impl AsRef<Path>, to: impl AsRef<Path>) -> Result<()> {
        let bytes = read(&from)?;
        write(to, bytes)?;
        remove_file(from)
    }

    pub fn remove_file(path: impl AsRef<Path>) -> Result<()> {
        let key = key(path.as_ref());
        if let Some(s) = storage() {
            let _ = s.remove_item(&format!("{STORED}{key}"));
        }
        FILES.with_borrow_mut(|f| f.held.remove(&key)).map(|_| ()).ok_or_else(|| missing(path.as_ref()))
    }

    /// Folders are only the paths of the files in them.
    pub fn create_dir_all(_: impl AsRef<Path>) -> Result<()> {
        Ok(())
    }

    pub struct Metadata {
        len: u64,
        dir: bool,
    }

    impl Metadata {
        #[allow(clippy::len_without_is_empty)]
        pub fn len(&self) -> u64 {
            self.len
        }
        pub fn is_dir(&self) -> bool {
            self.dir
        }
        pub fn is_file(&self) -> bool {
            !self.dir
        }
    }

    pub fn metadata(path: impl AsRef<Path>) -> Result<Metadata> {
        let key = key(path.as_ref());
        FILES.with_borrow(|f| {
            if let Some(len) = f.held.get(&key).map(|b| b.len() as u64).or_else(|| f.served.get(&key).copied()) {
                return Ok(Metadata { len, dir: false });
            }
            let inside = format!("{key}/");
            let any = f.held.range(inside.clone()..).next().is_some_and(|(k, _)| k.starts_with(&inside))
                || f.served.range(inside.clone()..).next().is_some_and(|(k, _)| k.starts_with(&inside));
            if any { Ok(Metadata { len: 0, dir: true }) } else { Err(missing(path.as_ref())) }
        })
    }

    pub struct DirEntry(PathBuf);

    impl DirEntry {
        pub fn path(&self) -> PathBuf {
            self.0.clone()
        }
        pub fn file_name(&self) -> OsString {
            self.0.file_name().unwrap_or_default().to_owned()
        }
        pub fn metadata(&self) -> Result<Metadata> {
            metadata(&self.0)
        }
    }

    pub fn read_dir(path: impl AsRef<Path>) -> Result<std::vec::IntoIter<Result<DirEntry>>> {
        let path = path.as_ref();
        let inside = format!("{}/", key(path));
        let names: BTreeSet<String> = FILES.with_borrow(|f| {
            let name = |k: &str| k.strip_prefix(&inside).map(|rest| rest.split('/').next().unwrap_or(rest).to_string());
            let held = f.held.range(inside.clone()..).map_while(|(k, _)| name(k));
            let served = f.served.range(inside.clone()..).map_while(|(k, _)| name(k));
            held.chain(served).collect()
        });
        if names.is_empty() {
            return Err(missing(path));
        }
        Ok(names.into_iter().map(|n| Ok(DirEntry(path.join(n)))).collect::<Vec<_>>().into_iter())
    }
}

/// A future of the page's, for an interface that wants one that can move
/// between threads.
pub struct OnPage<F>(pub F);

// SAFETY: the game is built without threads (no `atomics`): there is only
// the page's to be on.
#[cfg(not(target_feature = "atomics"))]
unsafe impl<F> Send for OnPage<F> {}

impl<F: Future> Future for OnPage<F> {
    type Output = F::Output;

    fn poll(self: std::pin::Pin<&mut Self>, cx: &mut std::task::Context<'_>) -> std::task::Poll<F::Output> {
        // SAFETY: the field is pinned with the struct.
        unsafe { self.map_unchecked_mut(|s| &mut s.0) }.poll(cx)
    }
}
