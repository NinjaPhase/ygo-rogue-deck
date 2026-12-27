//! Frames coming back from the GPU in a browser, where nothing can wait for
//! them: a page's one thread must return before a frame is ready. So each
//! draw sends its frame off and gives back the last one that arrived, a
//! frame or two behind; while one is on its way ([`Readbacks::behind`]) the
//! screens keep drawing, so the last frame of a movement is shown too.
//!
//! The duel's field doesn't come back at all, being under everything else:
//! it is drawn on a canvas of its own ([`Page`]) under the game's, which is
//! see-through there.

use std::sync::{Arc, Mutex};

use super::gpu::Canvas;

/// Frames on their way at once, at most: more only fall further behind.
const IN_FLIGHT: u32 = 2;

thread_local! {
    static READY: std::cell::RefCell<Option<Ready>> = const { std::cell::RefCell::new(None) };
    static PAGE: std::cell::RefCell<Option<Page>> = const { std::cell::RefCell::new(None) };
}

/// The canvas under the game's, that the duel's field is drawn on.
struct Page {
    canvas: web_sys::HtmlCanvasElement,
    surface: wgpu::Surface<'static>,
    config: wgpu::SurfaceConfiguration,
    /// Where it was last put ([`place`]).
    placed: Option<(f32, f32)>,
}

/// Whether the field is drawn on the page (else it comes back like the rest).
pub fn on_page() -> bool {
    PAGE.with_borrow(Option::is_some)
}

/// Show the field's canvas, moved by `at` (page pixels), or hide it.
pub fn place(at: Option<(f32, f32)>) {
    PAGE.with_borrow_mut(|p| {
        let Some(p) = p.as_mut().filter(|p| p.placed != at) else { return };
        p.placed = at;
        let style = p.canvas.style();
        let _ = style.set_property("visibility", if at.is_some() { "visible" } else { "hidden" });
        if let Some((x, y)) = at {
            let _ = style.set_property("transform", &format!("translate({x}px, {y}px)"));
        }
    });
}

/// The page's next frame of the field, `w` by `h`.
pub fn page_frame(device: &wgpu::Device, w: u32, h: u32) -> Option<wgpu::SurfaceTexture> {
    PAGE.with_borrow_mut(|p| {
        let p = p.as_mut()?;
        if (p.config.width, p.config.height) != (w, h) {
            (p.config.width, p.config.height) = (w, h);
            p.surface.configure(device, &p.config);
        }
        match p.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(t) | wgpu::CurrentSurfaceTexture::Suboptimal(t) => Some(t),
            wgpu::CurrentSurfaceTexture::Lost | wgpu::CurrentSurfaceTexture::Outdated => {
                p.surface.configure(device, &p.config);
                None
            }
            _ => None,
        }
    })
}

/// The GPU, opened before the game starts ([`prepare`]).
#[derive(Clone)]
pub struct Ready {
    pub device: wgpu::Device,
    pub queue: wgpu::Queue,
    pub format: wgpu::TextureFormat,
}

pub fn ready() -> Option<Ready> {
    READY.with_borrow(Clone::clone)
}

/// Open the GPU for the scene: WebGPU, else WebGL 2.
pub async fn prepare() -> Result<(), String> {
    let mut desc = wgpu::InstanceDescriptor::new_without_display_handle();
    desc.backends = wgpu::Backends::BROWSER_WEBGPU | wgpu::Backends::GL;
    let instance = wgpu::util::new_instance_with_webgpu_detection(desc).await;
    // The field's canvas (WebGL draws everything through it).
    let document = web_sys::window().and_then(|w| w.document()).ok_or("no page")?;
    let canvas = document
        .create_element("canvas")
        .ok()
        .and_then(|c| wasm_bindgen::JsCast::dyn_into::<web_sys::HtmlCanvasElement>(c).ok())
        .ok_or("no canvas")?;
    let _ = canvas.set_attribute("style", "position: fixed; inset: 0; width: 100%; height: 100%; z-index: -1; pointer-events: none; visibility: hidden");
    document.body().and_then(|b| b.append_child(&canvas).ok()).ok_or("no page")?;
    let surface = instance.create_surface(wgpu::SurfaceTarget::Canvas(canvas.clone())).map_err(|e| format!("scene canvas: {e}"))?;
    let adapter = instance
        .request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            compatible_surface: Some(&surface),
            ..Default::default()
        })
        .await
        .map_err(|e| format!("no GPU adapter: {e}"))?;
    let (device, queue) = adapter
        .request_device(&wgpu::DeviceDescriptor { label: Some("duel scene"), required_limits: adapter.limits(), ..Default::default() })
        .await
        .map_err(|e| format!("GPU device: {e}"))?;
    // WebGL reads back RGBA only.
    let gl = adapter.get_info().backend == wgpu::Backend::Gl;
    let format = if gl { wgpu::TextureFormat::Rgba8Unorm } else { wgpu::TextureFormat::Bgra8Unorm };
    let caps = surface.get_capabilities(&adapter);
    match surface.get_default_config(&adapter, 1, 1) {
        // (With WebGL no canvas can be see-through, the game's included.)
        Some(config) if !gl && caps.formats.contains(&format) => {
            let config = wgpu::SurfaceConfiguration { format, view_formats: Vec::new(), ..config };
            surface.configure(&device, &config);
            PAGE.set(Some(Page { canvas, surface, config, placed: None }));
        }
        // The WebGL context lives as long as its surface.
        _ => std::mem::forget(surface),
    }
    READY.set(Some(Ready { device, queue, format }));
    Ok(())
}

#[derive(Default)]
struct Arrived {
    latest: Option<Canvas>,
    in_flight: u32,
    /// Read buffers to use again.
    free: Vec<wgpu::Buffer>,
    /// Frames sent before the last [`Readbacks::forget`] are dropped.
    since: u64,
}

#[derive(Default)]
struct Layer {
    arrived: Arc<Mutex<Arrived>>,
    /// What the last frame sent showed.
    sent: Option<u64>,
    skipped: bool,
}

/// The two layers' frames: the opaque one, and the clear one over it.
#[derive(Default)]
pub struct Readbacks {
    layers: [Layer; 2],
}

fn lock(a: &Mutex<Arrived>) -> std::sync::MutexGuard<'_, Arrived> {
    a.lock().unwrap_or_else(|e| e.into_inner())
}

impl Readbacks {
    /// Whether to draw a frame showing `what`: not if the last one sent
    /// showed the same, nor with enough on their way.
    pub fn wants(&mut self, clear: bool, what: u64) -> bool {
        let l = &mut self.layers[clear as usize];
        if l.sent == Some(what) {
            l.skipped = false;
            return false;
        }
        // (Frames drawn on the page aren't waited for.)
        l.skipped = lock(&l.arrived).in_flight >= IN_FLIGHT;
        if l.skipped {
            return false;
        }
        l.sent = Some(what);
        true
    }

    /// The last frame wanted couldn't be drawn: try again.
    pub fn missed(&mut self, clear: bool) {
        let l = &mut self.layers[clear as usize];
        l.sent = None;
        l.skipped = true;
    }

    /// A buffer of `size` to copy a frame into.
    pub fn buffer(&self, clear: bool, device: &wgpu::Device, size: u64) -> wgpu::Buffer {
        let mut a = lock(&self.layers[clear as usize].arrived);
        a.free.retain(|b| b.size() == size);
        a.free.pop().unwrap_or_else(|| {
            device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("readback"),
                size,
                usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            })
        })
    }

    /// The frame just submitted into `buffer`, `w` by `h`, is kept once it
    /// arrives. `rgba`: its red and blue are the other way round.
    pub fn send(&self, clear: bool, buffer: wgpu::Buffer, w: u32, h: u32, padded_row: u32, rgba: bool) {
        let arrived = self.layers[clear as usize].arrived.clone();
        let since = {
            let mut a = lock(&arrived);
            a.in_flight += 1;
            a.since
        };
        let b = buffer.clone();
        buffer.slice(..).map_async(wgpu::MapMode::Read, move |r| {
            let mut a = lock(&arrived);
            a.in_flight = a.in_flight.saturating_sub(1);
            if let Err(e) = r {
                eprintln!("GPU readback: {e}");
                return;
            }
            let mut px = Vec::with_capacity((w * h * 4) as usize);
            match b.get_mapped_range(..) {
                Ok(data) => {
                    for row in data.chunks_exact(padded_row as usize) {
                        px.extend_from_slice(&row[..(w * 4) as usize]);
                    }
                }
                Err(e) => return eprintln!("GPU readback: {e}"),
            }
            b.unmap();
            if rgba {
                px.as_chunks_mut::<4>().0.iter_mut().for_each(|p| p.swap(0, 2));
            }
            a.free.push(b);
            if a.since == since {
                a.latest = Some(Canvas { w: w as usize, h: h as usize, px });
            }
        });
    }

    /// The last frame that arrived; until one has, an empty one.
    pub fn latest(&self, clear: bool, w: u32, h: u32) -> Canvas {
        let a = lock(&self.layers[clear as usize].arrived);
        match &a.latest {
            Some(c) => Canvas { w: c.w, h: c.h, px: c.px.clone() },
            None => Canvas { w: w as usize, h: h as usize, px: [0, 0, 0, if clear { 0 } else { 255 }].repeat((w * h) as usize) },
        }
    }

    /// The clear layer is showing something else from now on: nothing
    /// drawn before is given back.
    pub fn forget(&mut self) {
        let l = &mut self.layers[1];
        l.sent = None;
        l.skipped = false;
        let mut a = lock(&l.arrived);
        a.latest = None;
        a.since += 1;
    }

    /// Whether what was last drawn has yet to arrive.
    pub fn behind(&self) -> bool {
        self.layers.iter().any(|l| l.skipped || lock(&l.arrived).in_flight > 0)
    }
}
