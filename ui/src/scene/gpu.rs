//! Renders the duel scene with wgpu into an off-screen texture and reads it
//! back as BGRA pixels (what gpui's `RenderImage` expects).
//!
//! Everything is a textured quad drawn in painter's order: no depth buffer.
//! Vertex positions are computed on the CPU in clip space, so perspective
//! texturing comes from the GPU's perspective-correct interpolation.

use std::ops::Range;

use bytemuck::{Pod, Zeroable};
use image::RgbaImage;
use image::imageops::FilterType;

use super::camera::Camera;
use super::math::Vec3;

#[cfg(not(target_family = "wasm"))]
const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Bgra8Unorm;
const DASH: f32 = 7.0;

/// How a texture is sampled.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Filter {
    /// Mipmapped, for large images seen at a slant (field, background).
    Smooth,
    /// Base level only, bilinear: card art stays as sharp as the source.
    Crisp,
    /// Bilinear and repeating: a pattern tiled by UVs past 0..1 (foils).
    Wrap,
}

/// How a draw mixes with what is under it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Blend {
    /// Ordinary alpha blending.
    #[default]
    Normal,
    /// Adds light: foils, glows and sparks brighten what they cover.
    Light,
    /// Turns what it covers into its negative, in its own colour.
    Negative,
}

/// A texture uploaded to the GPU.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TexId(u32);

#[cfg(test)]
impl TexId {
    pub fn fake(n: u32) -> Self {
        Self(n)
    }
}

/// One thing to draw, in painter's order.
#[derive(Debug, Clone)]
pub enum DrawItem {
    /// `tex` scaled to cover the whole frame, cropping to keep its aspect.
    Background { tex: TexId },
    /// A textured world-space quad, Irrlicht vertex order with UVs.
    Quad {
        corners: [(Vec3, (f32, f32)); 4],
        tex: TexId,
        alpha: f32,
    },
    /// A solid world-space quad.
    Fill { corners: [Vec3; 4], rgba: [u8; 4] },
    /// The outline of a world-space quad, `width` in pixels.
    Outline {
        corners: [Vec3; 4],
        rgba: [u8; 4],
        width: f32,
        dashed: bool,
    },
    /// A flat rectangle on the screen (HUD): `rect` is x0, y0, x1, y1 in
    /// pixels, `uv` the texture area u0, v0, u1, v1; no texture is solid.
    Screen {
        rect: [f32; 4],
        uv: [f32; 4],
        tex: Option<TexId>,
        tint: [f32; 4],
    },
    /// A convex polygon already in clip space (a fan from the first
    /// vertex), with UVs: screen effects that are not rectangles.
    Poly {
        verts: Vec<([f32; 4], [f32; 2])>,
        tex: Option<TexId>,
        tint: [f32; 4],
        blend: Blend,
    },
}

/// A rendered frame: BGRA8, tightly packed.
pub struct Canvas {
    pub w: usize,
    pub h: usize,
    pub px: Vec<u8>,
}

impl Canvas {
    /// One clear pixel: the frame itself was drawn on the page.
    #[cfg(target_family = "wasm")]
    fn nothing() -> Canvas {
        Canvas { w: 1, h: 1, px: vec![0; 4] }
    }

    /// Lay `over` (the same size, from [`Gpu::draw_clear`]) on this opaque
    /// frame, as gpui does on screen.
    pub fn lay(&mut self, over: &Canvas) {
        for (p, o) in self.px.as_chunks_mut::<4>().0.iter_mut().zip(over.px.as_chunks::<4>().0) {
            let a = o[3] as u32;
            for (v, &o) in p[..3].iter_mut().zip(o) {
                *v = ((o as u32 * a + *v as u32 * (255 - a) + 127) / 255) as u8;
            }
        }
    }
}

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Pod, Zeroable)]
pub struct Vertex {
    clip: [f32; 4],
    uv: [f32; 2],
    tint: [f32; 4],
    /// Outlines only: (signed distance from the line's centre in pixels,
    /// half the line width). Zero for everything else (no edge fade).
    edge: [f32; 2],
}

/// Consecutive vertices that share a texture and a blend.
#[derive(Debug, Clone, PartialEq)]
pub struct Batch {
    pub tex: TexId,
    pub blend: Blend,
    pub verts: Range<u32>,
}

struct GpuTexture {
    w: u32,
    h: u32,
    bind_group: wgpu::BindGroup,
}

/// Size-dependent render targets.
struct Targets {
    w: u32,
    h: u32,
    resolve: wgpu::Texture,
    resolve_view: wgpu::TextureView,
    readback: wgpu::Buffer,
    padded_row: u32,
}

pub struct Gpu {
    device: wgpu::Device,
    queue: wgpu::Queue,
    pipeline: wgpu::RenderPipeline,
    /// [`Blend::Light`]'s pipeline.
    light: wgpu::RenderPipeline,
    /// [`Blend::Negative`]'s pipeline.
    negative: wgpu::RenderPipeline,
    layout: wgpu::BindGroupLayout,
    smooth: wgpu::Sampler,
    crisp: wgpu::Sampler,
    wrap: wgpu::Sampler,
    textures: Vec<GpuTexture>,
    white: TexId,
    targets: Option<Targets>,
    vertices: Option<wgpu::Buffer>,
    /// What frames are drawn in.
    format: wgpu::TextureFormat,
    /// Textures replaced so far: a frame using one has changed.
    #[cfg(target_family = "wasm")]
    replaced: u64,
    #[cfg(target_family = "wasm")]
    web: super::readback::Readbacks,
}

fn rgba_f(c: [u8; 4]) -> [f32; 4] {
    c.map(|v| v as f32 / 255.0)
}

fn push_quad(out: &mut Vec<Vertex>, v: [Vertex; 4]) {
    // Irrlicht order: v0 (0,0), v1 (1,0), v2 (0,1), v3 (1,1).
    out.extend_from_slice(&[v[0], v[1], v[3], v[0], v[3], v[2]]);
}

/// Thick-line quads (screen space) outlining the projected quad.
fn outline(out: &mut Vec<Vertex>, cam: &Camera, corners: [Vec3; 4], tint: [f32; 4], width: f32, dashed: bool) {
    let p = corners.map(|v| {
        let s = cam.project(v);
        (s.x, s.y)
    });
    let half = width * 0.5;
    // The quad reaches a pixel past the line so the fade fits inside it.
    let reach = half + 1.0;
    let mut seg = |a: (f32, f32), b: (f32, f32), ext: f32| {
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let len = (dx * dx + dy * dy).sqrt().max(1e-6);
        let (ux, uy) = (dx / len, dy / len);
        let (nx, ny) = (-uy * reach, ux * reach);
        let a = (a.0 - ux * ext, a.1 - uy * ext);
        let b = (b.0 + ux * ext, b.1 + uy * ext);
        let v = |x: f32, y: f32, d: f32| Vertex {
            clip: cam.clip_screen(x, y),
            uv: [0.5, 0.5],
            tint,
            edge: [d, half],
        };
        push_quad(out, [
            v(a.0 + nx, a.1 + ny, reach),
            v(b.0 + nx, b.1 + ny, reach),
            v(a.0 - nx, a.1 - ny, -reach),
            v(b.0 - nx, b.1 - ny, -reach),
        ]);
    };
    // Perimeter order: v0 -> v1 -> v3 -> v2 -> v0.
    for (i, j) in [(0, 1), (1, 3), (3, 2), (2, 0)] {
        let (a, b) = (p[i], p[j]);
        if !dashed {
            seg(a, b, half);
            continue;
        }
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let len = (dx * dx + dy * dy).sqrt();
        let mut t = 0.0;
        while t < len {
            let e = (t + DASH).min(len);
            let at = |d: f32| (a.0 + dx * d / len, a.1 + dy * d / len);
            seg(at(t), at(e), 0.0);
            t += 2.0 * DASH;
        }
    }
}

/// Turn draw items into vertices and per-texture batches.
pub fn tessellate(
    items: &[DrawItem],
    cam: &Camera,
    tex_size: impl Fn(TexId) -> (u32, u32),
    white: TexId,
) -> (Vec<Vertex>, Vec<Batch>) {
    let mut verts = Vec::new();
    let mut batches: Vec<Batch> = Vec::new();
    for item in items {
        let start = verts.len() as u32;
        let mut blend = Blend::Normal;
        let tex = match item {
            DrawItem::Background { tex } => {
                let (tw, th) = tex_size(*tex);
                let (w, h) = (cam.width, cam.height);
                let scale = (w / tw as f32).max(h / th as f32);
                let (sw, sh) = (tw as f32 * scale, th as f32 * scale);
                let (ox, oy) = ((sw - w) * 0.5, (sh - h) * 0.5);
                let (u0, u1) = (ox / sw, (ox + w) / sw);
                let (v0, v1) = (oy / sh, (oy + h) / sh);
                let v = |x: f32, y: f32, u: f32, vv: f32| Vertex {
                    clip: cam.clip_screen(x, y),
                    uv: [u, vv],
                    tint: [1.0; 4],
                    edge: [0.0; 2],
                };
                push_quad(&mut verts, [v(0.0, 0.0, u0, v0), v(w, 0.0, u1, v0), v(0.0, h, u0, v1), v(w, h, u1, v1)]);
                *tex
            }
            DrawItem::Quad { corners, tex, alpha } => {
                let tint = [1.0, 1.0, 1.0, *alpha];
                push_quad(&mut verts, corners.map(|(p, (u, v))| Vertex {
                    clip: cam.clip(p),
                    uv: [u, v],
                    tint,
                    edge: [0.0; 2],
                }));
                *tex
            }
            DrawItem::Fill { corners, rgba } => {
                let tint = rgba_f(*rgba);
                push_quad(&mut verts, corners.map(|p| Vertex {
                    clip: cam.clip(p),
                    uv: [0.5, 0.5],
                    tint,
                    edge: [0.0; 2],
                }));
                white
            }
            DrawItem::Outline { corners, rgba, width, dashed } => {
                outline(&mut verts, cam, *corners, rgba_f(*rgba), *width, *dashed);
                white
            }
            DrawItem::Screen { rect, uv, tex, tint } => {
                let [x0, y0, x1, y1] = *rect;
                let [u0, v0, u1, v1] = *uv;
                let v = |x: f32, y: f32, u: f32, vv: f32| Vertex {
                    clip: cam.clip_screen(x, y),
                    uv: [u, vv],
                    tint: *tint,
                    edge: [0.0; 2],
                };
                push_quad(&mut verts, [v(x0, y0, u0, v0), v(x1, y0, u1, v0), v(x0, y1, u0, v1), v(x1, y1, u1, v1)]);
                tex.unwrap_or(white)
            }
            DrawItem::Poly { verts: pts, tex, tint, blend: b } => {
                blend = *b;
                let v = |(clip, uv): ([f32; 4], [f32; 2])| Vertex { clip, uv, tint: *tint, edge: [0.0; 2] };
                for i in 1..pts.len().saturating_sub(1) {
                    verts.extend_from_slice(&[v(pts[0]), v(pts[i]), v(pts[i + 1])]);
                }
                tex.unwrap_or(white)
            }
        };
        let end = verts.len() as u32;
        if start == end {
            continue;
        }
        match batches.last_mut() {
            Some(b) if b.tex == tex && b.blend == blend && b.verts.end == start => b.verts.end = end,
            _ => batches.push(Batch { tex, blend, verts: start..end }),
        }
    }
    (verts, batches)
}

impl Gpu {
    /// Open a GPU device: the best adapter, or the software fallback (WARP on
    /// Windows) when there is none.
    pub fn new() -> Result<Self, String> {
        let (device, queue, format) = Self::open()?;

        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("texture"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });
        let shader = device.create_shader_module(wgpu::include_wgsl!("shader.wgsl"));
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("scene"),
            bind_group_layouts: &[Some(&layout)],
            immediate_size: 0,
        });
        let attributes = wgpu::vertex_attr_array![0 => Float32x4, 1 => Float32x2, 2 => Float32x4, 3 => Float32x2];
        let make_pipeline = |blend: wgpu::BlendState| device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("scene"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                compilation_options: Default::default(),
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: size_of::<Vertex>() as u64,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &attributes,
                })],
            },
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            // No MSAA: card edges stay hard, like the CPU renderer's.
            multisample: wgpu::MultisampleState::default(),
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_main"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: Some(blend),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            multiview_mask: None,
            cache: None,
        });
        let over = wgpu::BlendComponent {
            src_factor: wgpu::BlendFactor::One,
            dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha,
            operation: wgpu::BlendOperation::Add,
        };
        // Straight alpha, like the CPU renderer; the frame stays opaque.
        let pipeline = make_pipeline(wgpu::BlendState {
            color: wgpu::BlendComponent {
                src_factor: wgpu::BlendFactor::SrcAlpha,
                dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha,
                operation: wgpu::BlendOperation::Add,
            },
            alpha: over,
        });
        // Light adds its colour; its alpha still covers a clear frame.
        let light = make_pipeline(wgpu::BlendState {
            color: wgpu::BlendComponent {
                src_factor: wgpu::BlendFactor::SrcAlpha,
                dst_factor: wgpu::BlendFactor::One,
                operation: wgpu::BlendOperation::Add,
            },
            alpha: over,
        });
        let negative = make_pipeline(wgpu::BlendState {
            color: wgpu::BlendComponent {
                src_factor: wgpu::BlendFactor::OneMinusDst,
                dst_factor: wgpu::BlendFactor::Zero,
                operation: wgpu::BlendOperation::Add,
            },
            alpha: over,
        });
        let crisp = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("crisp"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        let smooth = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("smooth"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::MipmapFilterMode::Linear,
            anisotropy_clamp: 8,
            ..Default::default()
        });
        let wrap = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("wrap"),
            address_mode_u: wgpu::AddressMode::Repeat,
            address_mode_v: wgpu::AddressMode::Repeat,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        let mut gpu = Self {
            device,
            queue,
            pipeline,
            light,
            negative,
            wrap,
            layout,
            smooth,
            crisp,
            textures: Vec::new(),
            white: TexId(0),
            targets: None,
            vertices: None,
            format,
            #[cfg(target_family = "wasm")]
            replaced: 0,
            #[cfg(target_family = "wasm")]
            web: Default::default(),
        };
        gpu.white = gpu.upload(&RgbaImage::from_pixel(1, 1, image::Rgba([255; 4])), Filter::Crisp);
        Ok(gpu)
    }

    #[cfg(not(target_family = "wasm"))]
    fn open() -> Result<(wgpu::Device, wgpu::Queue, wgpu::TextureFormat), String> {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
        let request = |fallback| {
            pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::HighPerformance,
                force_fallback_adapter: fallback,
                compatible_surface: None,
                ..Default::default()
            }))
        };
        let adapter = request(false)
            .or_else(|_| request(true))
            .map_err(|e| format!("no GPU adapter: {e}"))?;
        let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
            label: Some("duel scene"),
            required_limits: adapter.limits(),
            ..Default::default()
        }))
        .map_err(|e| format!("GPU device: {e}"))?;
        Ok((device, queue, FORMAT))
    }

    /// In a browser the GPU was opened before the game started.
    #[cfg(target_family = "wasm")]
    fn open() -> Result<(wgpu::Device, wgpu::Queue, wgpu::TextureFormat), String> {
        let r = super::readback::ready().ok_or("the GPU isn't open")?;
        Ok((r.device, r.queue, r.format))
    }

    /// Upload an image (straight RGBA); `Smooth` gets a full mip chain.
    pub fn upload(&mut self, img: &RgbaImage, filter: Filter) -> TexId {
        let t = self.make_texture(img, filter);
        self.textures.push(t);
        TexId(self.textures.len() as u32 - 1)
    }

    /// Upload a smooth texture whose smaller levels were made already
    /// (by [`mip_chain`], off the main thread: making them is the slow
    /// part of an upload).
    pub fn upload_mipped(&mut self, img: &RgbaImage, mips: &[RgbaImage]) -> TexId {
        let t = self.make_levels(img, mips, Filter::Smooth);
        self.textures.push(t);
        TexId(self.textures.len() as u32 - 1)
    }

    /// Replace texture `id`'s image (e.g. a glyph atlas that grew).
    pub fn replace(&mut self, id: TexId, img: &RgbaImage, filter: Filter) {
        let t = self.make_texture(img, filter);
        self.textures[id.0 as usize] = t;
        #[cfg(target_family = "wasm")]
        {
            self.replaced += 1;
        }
    }

    fn make_texture(&self, img: &RgbaImage, filter: Filter) -> GpuTexture {
        let mips = match filter {
            Filter::Smooth => mip_chain(img),
            Filter::Crisp | Filter::Wrap => Vec::new(),
        };
        self.make_levels(img, &mips, filter)
    }

    /// A texture of `img` and its smaller levels `mips` (none: one level).
    fn make_levels(&self, img: &RgbaImage, mips: &[RgbaImage], filter: Filter) -> GpuTexture {
        let (w, h) = img.dimensions();
        let levels = 1 + mips.len() as u32;
        let size = wgpu::Extent3d {
            width: w,
            height: h,
            depth_or_array_layers: 1,
        };
        // Non-sRGB on purpose: blending happens in gamma space, as before.
        let texture = self.device.create_texture(&wgpu::TextureDescriptor {
            label: None,
            size,
            mip_level_count: levels,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        for (level, level_img) in std::iter::once(img).chain(mips).enumerate() {
            let level = level as u32;
            let (lw, lh) = level_img.dimensions();
            self.queue.write_texture(
                wgpu::TexelCopyTextureInfo {
                    texture: &texture,
                    mip_level: level,
                    origin: wgpu::Origin3d::ZERO,
                    aspect: wgpu::TextureAspect::All,
                },
                level_img.as_raw(),
                wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(4 * lw),
                    rows_per_image: Some(lh),
                },
                wgpu::Extent3d {
                    width: lw,
                    height: lh,
                    depth_or_array_layers: 1,
                },
            );
        }
        let view = texture.create_view(&Default::default());
        let bind_group = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &self.layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(match filter {
                        Filter::Smooth => &self.smooth,
                        Filter::Crisp => &self.crisp,
                        Filter::Wrap => &self.wrap,
                    }),
                },
            ],
        });
        GpuTexture { w, h, bind_group }
    }

    fn targets(&mut self, w: u32, h: u32) -> &Targets {
        if self.targets.as_ref().is_none_or(|t| t.w != w || t.h != h) {
            let size = wgpu::Extent3d {
                width: w,
                height: h,
                depth_or_array_layers: 1,
            };
            let tex = |usage| {
                self.device.create_texture(&wgpu::TextureDescriptor {
                    label: None,
                    size,
                    mip_level_count: 1,
                    sample_count: 1,
                    dimension: wgpu::TextureDimension::D2,
                    format: self.format,
                    usage,
                    view_formats: &[],
                    texture_binding_view_dimension: None,
                })
            };
            let resolve = tex(wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC);
            let resolve_view = resolve.create_view(&Default::default());
            let align = wgpu::COPY_BYTES_PER_ROW_ALIGNMENT;
            let padded_row = (w * 4).div_ceil(align) * align;
            let readback = self.device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("readback"),
                size: padded_row as u64 * h as u64,
                usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
            self.targets = Some(Targets {
                w,
                h,
                resolve,
                resolve_view,
                readback,
                padded_row,
            });
        }
        self.targets.as_ref().unwrap()
    }

    fn vertex_buffer(&mut self, bytes: u64) -> &wgpu::Buffer {
        if self.vertices.as_ref().is_none_or(|b| b.size() < bytes) {
            self.vertices = Some(self.device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("vertices"),
                size: bytes.next_power_of_two().max(4096),
                usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            }));
        }
        self.vertices.as_ref().unwrap()
    }

    /// Render `items` at the camera's size and read the pixels back.
    pub fn draw(&mut self, cam: &Camera, items: &[DrawItem]) -> Result<Canvas, String> {
        self.render(cam, items, false)
    }

    /// [`Gpu::draw`] onto a clear frame, for gpui to lay over other
    /// elements: its pixels come back in straight alpha, as gpui blends.
    pub fn draw_clear(&mut self, cam: &Camera, items: &[DrawItem]) -> Result<Canvas, String> {
        let mut c = self.render(cam, items, true)?;
        // Blending onto a clear frame leaves colour multiplied by alpha.
        for p in c.px.as_chunks_mut::<4>().0 {
            let a = p[3] as u32;
            if a > 0 && a < 255 {
                for v in &mut p[..3] {
                    *v = (*v as u32 * 255 / a).min(255) as u8;
                }
            }
        }
        Ok(c)
    }

    fn render(&mut self, cam: &Camera, items: &[DrawItem], clear: bool) -> Result<Canvas, String> {
        let (w, h) = (cam.width as u32, cam.height as u32);
        let (verts, batches) = tessellate(items, cam, |t| self.size(t), self.white);
        let bytes: &[u8] = bytemuck::cast_slice(&verts);
        // The field goes straight on the page.
        #[cfg(target_family = "wasm")]
        let on_page = !clear && super::readback::on_page();
        #[cfg(target_family = "wasm")]
        {
            use std::hash::{Hash, Hasher};
            // (Frames that came back since the last draw, on WebGL.)
            let _ = self.device.poll(wgpu::PollType::Poll);
            let mut what = std::hash::DefaultHasher::new();
            (w, h, self.replaced, bytes).hash(&mut what);
            for b in &batches {
                (b.tex, b.blend as u8, b.verts.start, b.verts.end).hash(&mut what);
            }
            if !self.web.wants(clear, what.finish()) {
                return Ok(if on_page { Canvas::nothing() } else { self.web.latest(clear, w, h) });
            }
        }
        #[cfg(target_family = "wasm")]
        let page = if on_page {
            let Some(frame) = super::readback::page_frame(&self.device, w, h) else {
                self.web.missed(clear);
                return Ok(Canvas::nothing());
            };
            let view = frame.texture.create_view(&Default::default());
            Some((frame, view))
        } else {
            None
        };
        let vbuf = self.vertex_buffer(bytes.len() as u64).clone();
        if !bytes.is_empty() {
            self.queue.write_buffer(&vbuf, 0, bytes);
        }
        self.targets(w, h);
        let t = self.targets.as_ref().unwrap();

        let view = &t.resolve_view;
        #[cfg(target_family = "wasm")]
        let view = page.as_ref().map_or(view, |(_, v)| v);
        let mut enc = self.device.create_command_encoder(&Default::default());
        {
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("scene"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(if clear { wgpu::Color::TRANSPARENT } else { wgpu::Color::BLACK }),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                ..Default::default()
            });
            pass.set_vertex_buffer(0, vbuf.slice(..));
            for b in &batches {
                pass.set_pipeline(match b.blend {
                    Blend::Normal => &self.pipeline,
                    Blend::Light => &self.light,
                    Blend::Negative => &self.negative,
                });
                pass.set_bind_group(0, &self.textures[b.tex.0 as usize].bind_group, &[]);
                pass.draw(b.verts.clone(), 0..1);
            }
        }
        #[cfg(target_family = "wasm")]
        if let Some((frame, _)) = page {
            self.queue.submit([enc.finish()]);
            self.queue.present(frame);
            return Ok(Canvas::nothing());
        }
        #[cfg(not(target_family = "wasm"))]
        let readback = &t.readback;
        #[cfg(target_family = "wasm")]
        let readback = &self.web.buffer(clear, &self.device, t.padded_row as u64 * h as u64);
        enc.copy_texture_to_buffer(
            wgpu::TexelCopyTextureInfo {
                texture: &t.resolve,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            wgpu::TexelCopyBufferInfo {
                buffer: readback,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(t.padded_row),
                    rows_per_image: Some(h),
                },
            },
            wgpu::Extent3d {
                width: w,
                height: h,
                depth_or_array_layers: 1,
            },
        );
        self.queue.submit([enc.finish()]);

        #[cfg(target_family = "wasm")]
        {
            self.web.send(clear, readback.clone(), w, h, t.padded_row, self.format == wgpu::TextureFormat::Rgba8Unorm);
            Ok(self.web.latest(clear, w, h))
        }
        #[cfg(not(target_family = "wasm"))]
        {
            let (tx, rx) = std::sync::mpsc::channel();
            t.readback.slice(..).map_async(wgpu::MapMode::Read, move |r| {
                let _ = tx.send(r);
            });
            self.device
                .poll(wgpu::PollType::wait_indefinitely())
                .map_err(|e| format!("GPU poll: {e}"))?;
            rx.recv()
                .map_err(|e| e.to_string())?
                .map_err(|e| format!("GPU readback: {e}"))?;
            let mut px = Vec::with_capacity((w * h * 4) as usize);
            {
                let data = t.readback.get_mapped_range(..).map_err(|e| format!("GPU readback: {e}"))?;
                for row in data.chunks_exact(t.padded_row as usize) {
                    px.extend_from_slice(&row[..(w * 4) as usize]);
                }
            }
            t.readback.unmap();
            Ok(Canvas {
                w: w as usize,
                h: h as usize,
                px,
            })
        }
    }

    /// What was last drawn is still on its way (only in a browser: see
    /// `readback`): draw again soon.
    pub fn behind(&self) -> bool {
        #[cfg(target_family = "wasm")]
        return self.web.behind();
        #[cfg(not(target_family = "wasm"))]
        false
    }

    /// The clear layer starts afresh: no frame of what it showed before
    /// comes back (only in a browser could one).
    pub fn forget_clear(&mut self) {
        #[cfg(target_family = "wasm")]
        self.web.forget();
    }

    pub fn size(&self, t: TexId) -> (u32, u32) {
        let g = &self.textures[t.0 as usize];
        (g.w, g.h)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::math::v3;

    #[test]
    fn tessellate_batches_by_texture() {
        let cam = Camera::new(1280.0, 800.0);
        let (a, b, white) = (TexId(1), TexId(2), TexId(0));
        let q = |tex| DrawItem::Quad {
            corners: [
                (v3(1.0, 1.0, 0.0), (0.0, 0.0)),
                (v3(2.0, 1.0, 0.0), (1.0, 0.0)),
                (v3(1.0, 2.0, 0.0), (0.0, 1.0)),
                (v3(2.0, 2.0, 0.0), (1.0, 1.0)),
            ],
            tex,
            alpha: 1.0,
        };
        let items = [DrawItem::Background { tex: a }, q(a), q(b), q(b)];
        let (verts, batches) = tessellate(&items, &cam, |_| (1920, 1080), white);
        assert_eq!(verts.len(), 24);
        assert_eq!(batches, vec![
            Batch { tex: a, blend: Blend::Normal, verts: 0..12 },
            Batch { tex: b, blend: Blend::Normal, verts: 12..24 },
        ]);
        // The background covers the frame: wider image, cropped left/right.
        let bg = &verts[..6];
        assert!(bg.iter().all(|v| v.clip[0].abs() == 1.0 && v.clip[1].abs() == 1.0));
        assert!(bg[0].uv[0] > 0.0 && bg[0].uv[1] == 0.0);
    }

    #[test]
    fn polygons_fan_and_batch_by_blend() {
        let cam = Camera::new(100.0, 100.0);
        let white = TexId(0);
        let poly = |n: usize, blend| DrawItem::Poly {
            verts: (0..n).map(|i| ([i as f32, 0.0, 0.0, 1.0], [0.0, 0.0])).collect(),
            tex: None,
            tint: [1.0; 4],
            blend,
        };
        let items = [poly(5, Blend::Light), poly(4, Blend::Light), poly(3, Blend::Normal), poly(2, Blend::Normal)];
        let (verts, batches) = tessellate(&items, &cam, |_| (1, 1), white);
        // A pentagon is 3 triangles, a quad 2, a triangle 1; 2 points draw nothing.
        assert_eq!(verts.len(), 18);
        assert_eq!(batches, vec![
            Batch { tex: white, blend: Blend::Light, verts: 0..15 },
            Batch { tex: white, blend: Blend::Normal, verts: 15..18 },
        ]);
    }
}

/// The smaller levels of a smooth texture of `img`, each half the one
/// before, down to 1 pixel (the full set a [`Filter::Smooth`] texture
/// samples). Slow for a big picture: make them off the main thread and
/// upload with [`Gpu::upload_mipped`].
pub fn mip_chain(img: &RgbaImage) -> Vec<RgbaImage> {
    let (w, h) = img.dimensions();
    let levels = 32 - w.max(h).max(1).leading_zeros();
    let mut out: Vec<RgbaImage> = Vec::new();
    for _ in 1..levels {
        let prev = out.last().unwrap_or(img);
        let (lw, lh) = prev.dimensions();
        out.push(image::imageops::resize(prev, (lw / 2).max(1), (lh / 2).max(1), FilterType::Triangle));
    }
    out
}
