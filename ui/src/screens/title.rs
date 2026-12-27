//! The title screen: the glitching logo and the floating hero cards.

use duel_core::Mode;
use gpui_kit::*;
use crate::scale::px;
use gpui_kit::base::{h_flex, v_flex};

use crate::app::{AppView, Screen};
use crate::gamepad::PadButton;
use crate::screens::collection;
use crate::screens::settings::Section;
use crate::theme::{self, MENU_LEFT};
use crate::widgets::cy;
use crate::widgets::nav::{self, PadNav, Target};
use crate::files::img;

/// A baked hero card image's size (make_hero.py's CANVAS), the card's
/// centre at its centre.
const HERO_W: f32 = 540.0;

const HERO_H: f32 = 620.0;

/// The hero cards' centres, left to right: the mockup's fan (base.css
/// `.title-hero`), the side ones 150px out and 40px down.
const HERO_POS: [(f32, f32); 3] = [(795.0, 432.0), (945.0, 392.0), (1095.0, 432.0)];

/// The rings' centre: just above the middle card's.
const HERO_RING: (f32, f32) = (940.0, 381.0);

const HERO_FLOAT_SECS: f32 = 5.0;

/// The title's rings, from the mockup's `.title-hero::before` and `::after`.
/// Behind (`arcs` false): a dashed cyan ring turning once every 30s, glowing
/// on its inside. In front of the side cards (`arcs` true): a thin ring with
/// a magenta and a cyan arc, each fading in to a sharp head, turning the
/// other way every 6s.
fn hero_rings(t: f32, arcs: bool) -> impl IntoElement {
    use std::f32::consts::TAU;
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            let (cx, cy) = (bounds.origin.x + px(HERO_RING.0), bounds.origin.y + px(HERO_RING.1));
            // `a` in turns, clockwise from the top, as CSS conic angles.
            let at = |r: f32, a: f32| point(cx + px(r * (a * TAU).sin()), cy - px(r * (a * TAU).cos()));
            let ring = |r: f32, w: f32, from: f32, to: f32, steps: usize| {
                let mut b = PathBuilder::stroke(px(w));
                b.move_to(at(r, from));
                for i in 1..=steps {
                    b.line_to(at(r, from + (to - from) * i as f32 / steps as f32));
                }
                b
            };
            if !arcs {
                // The inner glow (an inset 60px box shadow): faint bands,
                // brightest at the rim.
                for i in 0..12 {
                    let k = i as f32 / 12.0;
                    if let Ok(p) = ring(258.0 - 5.0 * i as f32, 5.0, 0.0, 1.0, 120).build() {
                        window.paint_path(p, theme::cya(0.07 * (1.0 - k) * (1.0 - k)));
                    }
                }
                let spin = t / 30.0;
                if let Ok(p) = ring(259.0, 2.0, spin, spin + 1.0, 240).dash_array(&[px(6.0), px(6.0)]).build() {
                    window.paint_path(p, theme::cya(0.35));
                }
                return;
            }
            // Each arc: transparent until 70% round, up to full at 80%,
            // gone by 82% (conic-gradient stops), drawn in small segments.
            let spin = -t / 6.0;
            for (start, color, alpha) in [(0.0, theme::mg(), 0.5), (0.5, theme::cy(), 0.6)] {
                let seg = 0.005;
                let mut a = 0.70;
                while a < 0.82 {
                    let k = if a < 0.80 { (a - 0.70) / 0.10 } else { 1.0 - (a - 0.80) / 0.02 };
                    let from = spin + start + a;
                    if let Ok(p) = ring(188.5, 6.0, from, from + seg + 0.001, 2).build() {
                        window.paint_path(p, color.opacity(alpha * k));
                    }
                    a += seg;
                }
            }
        },
    )
    .absolute()
    .inset_0()
    .size_full()
}

/// The title logo's box: wide enough for "SIMULATOR" at 84px.
const LOGO_W: f32 = 720.0;

const LOGO_H: f32 = 96.0;

const GLITCH_SECS: f32 = 4.0;

/// The title logo, with a magenta copy offset behind for the chromatic edge,
/// glitching as the mockup's cyGlitch does: once every 4s it jumps right
/// and skews for a moment (90%), then shows only a band of itself shifted
/// left (91%), then settles (92%). GPUI can't skew or clip-path text, so the
/// skew is the logo cut into slices shifted by their height, and the band is
/// one slice.
fn glitch_logo(t: f32) -> Div {
    let logo = || {
        div()
            .absolute()
            .left_0()
            .top_0()
            .w(px(LOGO_W))
            .h(px(LOGO_H))
            .child(cy::title("Simulator", 84.0).absolute().left(px(3.0)).top(px(2.0)).text_color(theme::mg().opacity(0.8)))
            .child(cy::title("Simulator", 84.0).absolute().left_0().top_0().text_color(theme::c(0xbffaff)))
    };
    // The logo between `from` and `to` (fractions of its height), `dx` over.
    let slice = |from: f32, to: f32, dx: f32| {
        let top = from * LOGO_H;
        div()
            .absolute()
            .left_0()
            .top(px(top))
            .w(px(LOGO_W + 16.0))
            .h(px((to - from) * LOGO_H))
            .overflow_hidden()
            .child(logo().left(px(dx)).top(px(-top)))
    };
    let p = (t / GLITCH_SECS).fract();
    let frame = div().relative().w(px(LOGO_W)).h(px(LOGO_H));
    if (0.90..0.91).contains(&p) {
        // translateX(3px) skewX(-6deg): rows below the middle lean left.
        const SLICES: usize = 8;
        let lean = (6.0f32).to_radians().tan();
        frame.children((0..SLICES).map(|i| {
            let (from, to) = (i as f32 / SLICES as f32, (i + 1) as f32 / SLICES as f32);
            let mid = (from + to) / 2.0 * LOGO_H - LOGO_H / 2.0;
            slice(from, to, 3.0 - lean * mid)
        }))
    } else if (0.91..0.92).contains(&p) {
        // translateX(-4px), clip-path: inset(40% 0 30% 0).
        frame.child(slice(0.40, 0.70, -4.0))
    } else {
        frame.child(logo())
    }
}

/// The modes the title menu offers, first the default: Story Mode only with
/// the `story` feature, Spirit Mode only with `spirit`.
pub(crate) const MODES: &[Mode] = match (cfg!(feature = "story"), cfg!(feature = "spirit")) {
    (true, true) => &[Mode::Story, Mode::Rogue, Mode::Spirit],
    (true, false) => &[Mode::Story, Mode::Rogue],
    (false, true) => &[Mode::Rogue, Mode::Spirit],
    (false, false) => &[Mode::Rogue],
};

/// A mode's icon, on the title menu and over its saves.
pub(crate) fn mode_icon(mode: Mode) -> &'static str {
    match mode {
        Mode::Story => "menu_book",
        Mode::Rogue => "casino",
        Mode::Spirit => "auto_awesome",
    }
}

impl AppView {
    pub(crate) fn render_title(&self, error: Option<&String>, cx: &mut Context<Self>) -> Div {
        // Known once the card database is loaded (opening Rogue Mode loads it).
        let building = |mode: Mode| self.db.is_some() && self.data_for(mode).ok().is_some_and(|d| !d.runs_open());
        let sub = |mode: Mode| match mode {
            Mode::Story => "Collect · Duel · Earn coins",
            Mode::Rogue | Mode::Spirit if building(mode) => "Under Construction",
            Mode::Rogue => "Lose once, start over",
            Mode::Spirit => "Play as a Duel Spirit",
        };
        // The hero fan: three cards baked tilted, with their sheen and glow,
        // by docs/design/ui-themes/make_hero.py (hero_0..2.png, left to right),
        // floating over spinning rings.
        let t = self.screen_at.elapsed().as_secs_f32();
        let hero = |k: usize, (x, y): (f32, f32)| {
            // The mockup's cyFloat: up 12px and back every 5s, each card
            // 1.6s ahead of the one before.
            let p = ((t + k as f32 * 1.6) / HERO_FLOAT_SECS).fract();
            let lift = 12.0 * (0.5 - 0.5 * (p * std::f32::consts::TAU).cos());
            img(self.paths.ui_img.join(format!("hero_{k}.png")))
                .absolute()
                .left(px(x - HERO_W / 2.0))
                .top(px(y - HERO_H / 2.0 - lift))
                .w(px(HERO_W))
                .h(px(HERO_H))
        };
        // Painted as the mockup stacks them: the dashed ring, the side
        // cards, the arcs, then the middle card on top.
        div()
            .size_full()
            .relative()
            .child(hero_rings(t, false))
            .child(hero(0, HERO_POS[0]))
            .child(hero(2, HERO_POS[2]))
            .child(hero_rings(t, true))
            .child(hero(1, HERO_POS[1]))
            .child(
                v_flex()
                    .absolute()
                    .left(px(MENU_LEFT))
                    .top(px(84.0))
                    .child(
                        div()
                            .font_family(theme::DISPLAY)
                            .font_weight(FontWeight::BOLD)
                            .text_size(px(20.0))
                            .text_color(theme::mg())
                            .child("[  DUEL  ]"),
                    )
                    .child(glitch_logo(t))
                    .child(cy::kicker("Card battles · Rogue runs")),
            )
            // The game's version, in the top right corner.
            .child(div().absolute().top(px(24.0)).right(px(32.0)).font_family(theme::MONO).text_size(px(14.0)).text_color(theme::muted()).child(crate::updater::version()))
            .child({
                // "Press A to start", blinking (the mockup's cyBlink: full for
                // 0.6s, faint for 0.6s).
                let lit = (t / 1.2).fract() < 0.5;
                let word = |s: &'static str| div().font_family(theme::DISPLAY).text_size(px(13.0)).child(s);
                h_flex()
                    .absolute()
                    .left(px(MENU_LEFT))
                    .bottom(px(40.0))
                    .gap_2()
                    .items_center()
                    .text_color(theme::cy())
                    .opacity(if lit { 1.0 } else { 0.25 })
                    .child(word("P R E S S"))
                    .child(nav::glyph(&self.paths.glyphs, cx.global::<PadNav>(), PadButton::A))
                    .child(word("T O   S T A R T"))
            })
            .child(
                v_flex()
                    .absolute()
                    .left(px(MENU_LEFT))
                    .top(px(308.0))
                    .gap_3()
                    .children(MODES.iter().copied().enumerate().map(|(i, mode)| {
                        nav::menu_entry(Target::new(mode.name()).primary_if(i == 0), mode_icon(mode), mode.name(), sub(mode), false, cx, move |this, _, cx| {
                            if mode.is_run()
                                && let Some(why) = this.rogue_closed(mode)
                            {
                                this.screen = Screen::Title { error: Some(why) };
                                cx.notify();
                                return;
                            }
                            this.show_slots(mode, cx)
                        })
                    }))
                    .child({
                        let entry = nav::menu_entry(Target::new(collection::ENTRY), "workspace_premium", "Collection", "Spirits \u{b7} Sigils \u{b7} Achievements", false, cx, |this, _, cx| this.open_collection(cx));
                        // How many achievements are new since the last look.
                        entry.relative().children(collection::news_badge(self).map(|b| b.absolute().right(px(20.0)).top(px(24.0))))
                    })
                    .child(div().h_2())
                    .child(nav::menu_item(Target::new("settings"), "Settings", false, cx, |this, _, cx| {
                        this.screen = Screen::Settings(Section::default());
                        cx.notify();
                    }))
                    // (A page can't close itself.)
                    .children((!cfg!(target_family = "wasm")).then(|| nav::menu_item(Target::new("quit"), "Quit", false, cx, |this, _, cx| this.quit_to_desktop(cx))))
                    .children(error.map(|e| div().text_color(theme::c(theme::RED)).child(e.clone()))),
            )
    }
}
