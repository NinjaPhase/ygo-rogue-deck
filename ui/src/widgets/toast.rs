//! Toasts: short notices over every screen ("A deck can hold no more cards
//! named "Harpie Lady""). A toast slides in about three quarters of the way
//! down the screen, floats up to the top of the stack, and goes after
//! [`TOAST_SECS`], or sooner once more than [`MAX_TOASTS`] are up (the
//! oldest first). They sit at the right of the screen.
//!
//! A click sends one away (the mouse only: the controller can't reach
//! them). [`push`] from anywhere with the app; the root view draws
//! [`layer`].

use std::time::Instant;

use gpui_kit::*;
use crate::scale::px;
use gpui_kit::base::h_flex;

use crate::theme;
use crate::widgets::cy;

/// How long a toast stays up.
pub const TOAST_SECS: f32 = 2.5;
/// Most toasts up at once: a new one past this sends the oldest away.
pub const MAX_TOASTS: usize = 5;
/// Where a toast comes in, as a share of the screen's height.
const ENTER_AT: f32 = 0.75;
/// The slide in from the right, and the fade out.
const IN_SECS: f32 = 0.22;
const OUT_SECS: f32 = 0.3;
/// How fast a toast closes on its place in the stack (higher: faster).
const FLOAT_RATE: f32 = 7.0;
const TOAST_H: f32 = 44.0;
const TOAST_W: f32 = 460.0;
const GAP: f32 = 8.0;
const TOP: f32 = 18.0;
/// From the screen's right edge.
const RIGHT: f32 = 18.0;

/// What a toast is about: its icon and colour.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToastKind {
    /// A plain notice (none yet: the Trunk only warns).
    #[allow(dead_code)]
    Info,
    /// Something refused ("no more cards with that name").
    Warn,
}

struct Toast {
    id: u64,
    kind: ToastKind,
    text: SharedString,
    born: Instant,
    /// Where it is (design px from the top), easing toward its place.
    y: Option<f32>,
    /// Going away since.
    gone_at: Option<Instant>,
}

#[derive(Default)]
pub struct Toasts {
    list: Vec<Toast>,
    next: u64,
    /// The last frame drawn (for the float's step).
    last: Option<Instant>,
}

impl Global for Toasts {}

/// Show a toast (the same text again: another toast).
pub fn push(cx: &mut App, kind: ToastKind, text: impl Into<SharedString>) {
    let text = text.into();
    let now = Instant::now();
    let t = cx.default_global::<Toasts>();
    t.next += 1;
    let id = t.next;
    t.list.push(Toast { id, kind, text, born: now, y: None, gone_at: None });
    // More than the most: the oldest go.
    let live: Vec<usize> = (0..t.list.len()).filter(|&i| t.list[i].gone_at.is_none()).collect();
    for &i in live.iter().take(live.len().saturating_sub(MAX_TOASTS)) {
        t.list[i].gone_at = Some(now);
    }
}

/// The toasts over the screen (`None`: none up). Moves them on a frame,
/// asking for the next while any are up.
pub fn layer(window: &mut Window, cx: &mut App) -> Option<Div> {
    let (_, h) = crate::scale::viewport(window);
    let now = Instant::now();
    let t = cx.try_global::<Toasts>()?;
    if t.list.is_empty() {
        return None;
    }
    let t = cx.global_mut::<Toasts>();
    let dt = t.last.map_or(0.0, |l| now.duration_since(l).as_secs_f32()).min(0.1);
    t.last = Some(now);
    for x in &mut t.list {
        if x.gone_at.is_none() && now.duration_since(x.born).as_secs_f32() >= TOAST_SECS {
            x.gone_at = Some(now);
        }
    }
    t.list.retain(|x| x.gone_at.is_none_or(|g| now.duration_since(g).as_secs_f32() < OUT_SECS));
    if t.list.is_empty() {
        t.last = None;
        return None;
    }
    // Each one up eases toward its place: the oldest at the top.
    let step = 1.0 - (-FLOAT_RATE * dt).exp();
    let mut slot = 0usize;
    let mut els = Vec::new();
    for x in &mut t.list {
        let place = TOP + slot as f32 * (TOAST_H + GAP);
        let start = h * ENTER_AT;
        let mut y = x.y.unwrap_or(start);
        let age = now.duration_since(x.born).as_secs_f32();
        // In: at its start until it has slid in, then up.
        if x.gone_at.is_none() && age >= IN_SECS {
            y += (place - y) * step;
        }
        x.y = Some(y);
        let (alpha, dx) = match x.gone_at {
            Some(g) => (1.0 - (now.duration_since(g).as_secs_f32() / OUT_SECS).min(1.0), 0.0),
            None => {
                let k = (age / IN_SECS).min(1.0);
                let ease = 1.0 - (1.0 - k).powi(3);
                (ease, (1.0 - ease) * 60.0)
            }
        };
        if x.gone_at.is_none() {
            slot += 1;
        }
        els.push(toast_el(x, y, dx, alpha));
    }
    window.request_animation_frame();
    Some(div().absolute().top_0().left_0().right_0().bottom_0().children(els))
}

/// Send toast `id` away (clicked).
fn dismiss(cx: &mut App, id: u64) {
    let now = Instant::now();
    if let Some(x) = cx.global_mut::<Toasts>().list.iter_mut().find(|x| x.id == id && x.gone_at.is_none()) {
        x.gone_at = Some(now);
    }
}

fn toast_el(x: &Toast, y: f32, dx: f32, alpha: f32) -> Div {
    let id = x.id;
    let (icon, accent) = match x.kind {
        ToastKind::Info => ("info", theme::cy()),
        ToastKind::Warn => ("warning", theme::c(theme::RED)),
    };
    // At the right of the screen, `dx` further right while sliding in.
    h_flex()
        .absolute()
        .top(px(y))
        .right(px(RIGHT - dx))
        .child(
            h_flex()
                .id(("toast", x.id as usize))
                // A click sends it away. The mouse only: not a nav target,
                // so the controller never lands on it.
                .occlude()
                .cursor_pointer()
                .on_click(move |_, _, cx| dismiss(cx, id))
                .w(px(TOAST_W))
                .h(px(TOAST_H))
                .px(px(14.0))
                .gap(px(10.0))
                .items_center()
                .opacity(alpha)
                .bg(theme::ca(0x020a10, 0.94))
                .border_1()
                .border_color(accent.opacity(0.6))
                .border_l_4()
                .shadow(cy::halo(accent.opacity(0.3), 16.0))
                .child(div().flex_none().text_color(accent).child(cy::ico(icon, 20.0)))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .font_family(theme::BODY)
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_size(px(14.0))
                        .text_color(theme::fg())
                        .child(x.text.clone()),
                ),
        )
}
