//! The app's look, "Cyberse Link": a duel-disk HUD in black-teal with cyan
//! and magenta circuitry. Applied to gpui-component's theme (so its inputs
//! and scrollbars match) and used by our own widgets (`cy`, `nav`).
//!
//! Shadow Duels switch the palette to red ("boss protocol"): the app sets
//! [`set_shadow`] each frame for the screen it draws, and the colour
//! functions below follow it. The reference mockups live in
//! `docs/design/ui-themes/` (`themes/cyberse.css`).

use std::cell::Cell;

use gpui_kit::component::{Theme, ThemeMode};
use gpui_kit::*;

/// Window background (ink).
pub const BG: u32 = 0x02070d;
/// A deeper panel ground.
pub const DEEP: u32 = 0x041320;
/// Panels, menu items and modals.
pub const PANEL: u32 = 0x062a3a;
/// A panel's border.
pub const PANEL_BORDER: u32 = 0x0e5566;
/// Hover and controller highlight (the darker cyan).
pub const ACCENT: u32 = 0x0aa6c2;
/// The highlight's bright edge (cyan).
pub const CYAN: u32 = 0x19f0ff;
pub const MAGENTA: u32 = 0xff2bd6;
pub const LIME: u32 = 0xb6ff3b;
pub const GOLD: u32 = 0xffd34d;
pub const RED: u32 = 0xff4567;
/// Shadow Duel red and its hazard amber.
pub const BLOOD: u32 = 0xff3b5c;
pub const AMBER: u32 = 0xffb020;
/// Text.
pub const FG: u32 = 0xe6fbff;
/// Dark text on a lit (focused) plate.
pub const ON_LIT: u32 = 0x001418;

/// Headings, buttons and big numbers.
pub const DISPLAY: &str = "Orbitron";
/// Labels and readouts.
pub const MONO: &str = "Share Tech Mono";
/// Long text: card effects, descriptions.
pub const BODY: &str = "Exo 2";
/// Icons, by codepoint (see `cy::ico`).
pub const ICONS: &str = "Material Symbols Rounded";

/// How far the top of a menu screen's content sits below the window's top.
pub const MENU_TOP: f32 = 120.0;
/// A menu screen's left margin.
pub const MENU_LEFT: f32 = 96.0;

thread_local! {
    static SHADOW: Cell<bool> = const { Cell::new(false) };
    /// Seconds since the screen changed, and the entrances handed out
    /// this frame (see [`entrance`]).
    static SCREEN_AGE: Cell<f32> = const { Cell::new(f32::MAX) };
    static ENTRANCES: Cell<u32> = const { Cell::new(0) };
}

/// How long after a screen change things keep entering.
pub const ENTRANCE_SECS: f32 = 1.2;
const ENTRANCE_DELAY: f32 = 0.12;
/// When the first element starts entering.
pub const ENTRANCE_START: f32 = ENTRANCE_DELAY;
const ENTRANCE_STEP: f32 = 0.05;
const ENTRANCE_IN: f32 = 0.3;
/// Elements past this many enter together with it.
const ENTRANCE_MAX: u32 = 12;
/// How far an entering element rises from.
const ENTRANCE_RISE: f32 = 14.0;

/// How many of this frame's entrances have begun by now (call after the
/// screen is built).
pub fn entrances_begun() -> u32 {
    let n = ENTRANCES.with(Cell::get);
    let age = SCREEN_AGE.with(Cell::get);
    (0..n).filter(|&i| age >= ENTRANCE_DELAY + i.min(ENTRANCE_MAX) as f32 * ENTRANCE_STEP).count() as u32
}

/// Start a frame `age` seconds after the screen changed.
pub fn set_screen_age(age: f32) {
    SCREEN_AGE.with(|s| s.set(age));
    ENTRANCES.with(|n| n.set(0));
}

/// The next element's entrance: its opacity and how far below its place
/// it is. Elements enter one after another, in the order they ask.
pub fn entrance() -> (f32, f32) {
    let i = ENTRANCES.with(|n| {
        let i = n.get();
        n.set(i + 1);
        i
    });
    let age = SCREEN_AGE.with(Cell::get);
    // Capped, so the last is in well before frames stop being asked for.
    let i = i.min(ENTRANCE_MAX);
    let t = ((age - ENTRANCE_DELAY - i as f32 * ENTRANCE_STEP) / ENTRANCE_IN).clamp(0.0, 1.0);
    let e = 1.0 - (1.0 - t).powi(3);
    (e, ENTRANCE_RISE * (1.0 - e))
}

/// Draw in Shadow Duel red from now on (`false`: the normal cyan).
pub fn set_shadow(on: bool) {
    SHADOW.with(|s| s.set(on));
}

pub fn shadow() -> bool {
    SHADOW.with(Cell::get)
}

pub fn c(hex: u32) -> Hsla {
    rgb(hex).into()
}

pub fn ca(hex: u32, a: f32) -> Hsla {
    c(hex).opacity(a)
}

/// The lead colour: cyan, or red in a Shadow Duel.
pub fn cy() -> Hsla {
    c(if shadow() { BLOOD } else { CYAN })
}

/// The lead colour, darker.
pub fn cy2() -> Hsla {
    c(if shadow() { 0xa3123a } else { ACCENT })
}

/// The lead colour at alpha `a`.
pub fn cya(a: f32) -> Hsla {
    cy().opacity(a)
}

pub fn mg() -> Hsla {
    c(MAGENTA)
}

pub fn fg() -> Hsla {
    c(FG)
}

/// A plate's dark fill (top-left, bottom-right of its gradient).
pub fn fill() -> (Hsla, Hsla) {
    if shadow() {
        (hsla_rgb(60, 6, 24, 0.92), hsla_rgb(40, 4, 14, 0.85))
    } else {
        (hsla_rgb(6, 46, 62, 0.95), hsla_rgb(3, 22, 32, 0.92))
    }
}

/// Secondary text.
pub fn muted() -> Hsla {
    if shadow() {
        hsla_rgb(255, 200, 210, 0.62)
    } else {
        hsla_rgb(170, 235, 245, 0.62)
    }
}

/// The dimmer behind a modal.
pub fn dimmer() -> Hsla {
    hsla_rgb(0, 6, 10, 0.78)
}

fn hsla_rgb(r: u8, g: u8, b: u8, a: f32) -> Hsla {
    Rgba {
        r: r as f32 / 255.0,
        g: g as f32 / 255.0,
        b: b as f32 / 255.0,
        a,
    }
    .into()
}

/// `a` blended towards `b` by `t` (0..1).
pub fn mix(a: Hsla, b: Hsla, t: f32) -> Hsla {
    let (a, b) = (Rgba::from(a), Rgba::from(b));
    let l = |x: f32, y: f32| x + (y - x) * t;
    Rgba {
        r: l(a.r, b.r),
        g: l(a.g, b.g),
        b: l(a.b, b.b),
        a: l(a.a, b.a),
    }
    .into()
}

/// Load the bundled fonts (Orbitron, Share Tech Mono, Exo 2, the icons).
pub fn load_fonts(cx: &mut App) {
    let fonts: Vec<std::borrow::Cow<'static, [u8]>> = vec![
        include_bytes!("../../assets/fonts/Orbitron-Medium.ttf")
            .as_slice()
            .into(),
        include_bytes!("../../assets/fonts/Orbitron-Bold.ttf")
            .as_slice()
            .into(),
        include_bytes!("../../assets/fonts/Orbitron-Black.ttf")
            .as_slice()
            .into(),
        include_bytes!("../../assets/fonts/ShareTechMono-Regular.ttf")
            .as_slice()
            .into(),
        include_bytes!("../../assets/fonts/Exo2-Regular.ttf")
            .as_slice()
            .into(),
        include_bytes!("../../assets/fonts/Exo2-SemiBold.ttf")
            .as_slice()
            .into(),
        include_bytes!("../../assets/fonts/Exo2-Bold.ttf").as_slice().into(),
        include_bytes!("../../assets/fonts/MaterialSymbolsRounded.ttf")
            .as_slice()
            .into(),
    ];
    if let Err(e) = cx.text_system().add_fonts(fonts) {
        eprintln!("could not load the UI fonts: {e:#}");
    }
}

/// Dark mode with this palette and fonts (call once at start-up, after
/// `init`).
pub fn apply(cx: &mut App) {
    load_fonts(cx);
    Theme::change(ThemeMode::Dark, None, cx);
    Theme::update(cx, |t| {
        let accent = c(ACCENT);
        let panel = c(PANEL);
        let lit = c(CYAN);
        t.font_family = MONO.into();
        t.background = c(BG);
        t.foreground = fg();
        t.muted = panel;
        t.muted_foreground = muted();
        t.border = c(PANEL_BORDER);
        t.ring = lit;
        t.accent = accent;
        t.accent_foreground = c(ON_LIT);
        t.primary = accent;
        t.primary_hover = lit;
        t.primary_active = mg();
        t.primary_foreground = c(ON_LIT);
        t.secondary = panel;
        t.secondary_hover = accent;
        t.secondary_active = mg();
        t.secondary_foreground = fg();
        t.button = panel;
        t.button_hover = accent;
        t.button_active = mg();
        t.button_foreground = fg();
        t.button_primary = accent;
        t.button_primary_hover = lit;
        t.button_primary_active = mg();
        t.button_primary_foreground = c(ON_LIT);
        t.button_secondary = panel;
        t.button_secondary_hover = accent;
        t.button_secondary_active = mg();
        t.button_secondary_foreground = fg();
        t.popover = c(DEEP);
        t.popover_foreground = fg();
    });
}
