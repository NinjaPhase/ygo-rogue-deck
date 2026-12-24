//! The game in a browser: what happens before it starts, and what stands in
//! for the console. The rest that differs is beside what it stands in for
//! (`duel_core::plat::web`, `scene::readback`, `sound::page`).

/// `eprintln!`, in the browser's console (a page has no stderr).
macro_rules! eprintln {
    ($($t:tt)*) => { ::web_sys::console::log_1(&::std::format!($($t)*).into()) };
}

/// Tell the page: `web/index.html`'s `gameStatus(text, failed)`.
fn status(text: &str, failed: bool) {
    let Some(w) = web_sys::window() else { return };
    if let Ok(f) = js_sys::Reflect::get(&w, &"gameStatus".into())
        && let Ok(f) = wasm_bindgen::JsCast::dyn_into::<js_sys::Function>(f)
    {
        let _ = f.call2(&w, &text.into(), &failed.into());
    }
}

/// Fetch the game's data, open the GPU, then `start`.
pub fn boot(start: impl FnOnce() + 'static) {
    gpui_kit::platform::web_init();
    wasm_bindgen_futures::spawn_local(async move {
        let ready = async {
            duel_core::plat::web::boot().await?;
            crate::scene::readback::prepare().await
        };
        match ready.await {
            Ok(()) => {
                status("", false);
                start();
            }
            Err(e) => {
                eprintln!("the game can't start: {e}");
                status(&format!("The game can't start: {e}"), true);
            }
        }
    });
}

/// The game's application: one thread, pictures fetched by the browser.
pub fn application() -> gpui_kit::Application {
    let platform = std::rc::Rc::new(gpui_kit::web::WebPlatform::new(false));
    let http = std::sync::Arc::new(platform.fetch_http_client());
    gpui_kit::Application::with_platform(platform).with_http_client(http).with_assets(Icons)
}

/// GPUI Kit's icons, which it only has built in on a computer.
struct Icons;

impl gpui_kit::AssetSource for Icons {
    fn load(&self, path: &str) -> gpui_kit::Result<Option<std::borrow::Cow<'static, [u8]>>> {
        Ok(duel_core::plat::fs::read(path).ok().map(Into::into))
    }

    fn list(&self, path: &str) -> gpui_kit::Result<Vec<gpui_kit::SharedString>> {
        let files = duel_core::plat::fs::read_dir(path).into_iter().flatten().flatten();
        Ok(files.map(|e| e.path().to_string_lossy().into_owned().into()).collect())
    }
}
