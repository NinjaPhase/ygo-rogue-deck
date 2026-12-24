//! Settings on screen:
//! - the duel's pause menu (Resume, Settings, Title Screen, Desktop), with
//!   its quick settings pane (volume, animation speed, Save);
//! - the title menu's Settings screen, sectioned: the section buttons on
//!   the left, that section's settings on the right.
//!
//! A slider row (a volume or the animation speed) changes with Left /
//! Right on a controller or keyboard (see `AppView::adjust_focused`), or
//! with its ‹ › buttons by mouse.

use gpui_kit::base::{h_flex, v_flex};
use gpui_kit::component::StyledExt as _;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use crate::scale::px;

use crate::app::AppView;
use crate::widgets::text::{heading, subheading};
use crate::widgets::nav::{self, Target};
use crate::settings::{LEVEL_MAX, RelatedView, RouletteMode, Settings, Slider};
use crate::theme;

/// The pause menu's panel: centred, this far from the top.
const PAUSE_TOP: f32 = 140.0;
const PAUSE_W: f32 = 420.0;
const ROW_W: f32 = 380.0;
const ROW_H: f32 = 64.0;
/// The Settings screen's section column and settings column.
const SECTION_W: f32 = 240.0;
/// A setting's row in the panel (as wide as the panel: this is only its
/// width before layout stretches it).
const PANEL_W: f32 = 520.0;
/// The value box at the right of a setting's row: one width for all, so
/// they line up.
const VALUE_W: f32 = 150.0;
/// Pause menu targets sit above everything else in the duel.
const PAUSE_LAYER: u8 = 3;

thread_local! {
    /// The Settings screen's settings column, which scrolls when a section
    /// has more than fits (Display).
    static PANEL_SCROLL: ScrollHandle = ScrollHandle::new();
}

fn panel_scroll() -> ScrollHandle {
    PANEL_SCROLL.with(ScrollHandle::clone)
}

/// A target in the settings column: highlighting it scrolls it into view.
fn panel_target(key: &'static str) -> Target {
    Target::new(key).scroll(&panel_scroll())
}

/// What the duel's pause menu shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PausePane {
    Menu,
    Settings,
    /// Seeds only: the seed files to switch to.
    #[cfg(feature = "seed")]
    Seeds,
}

/// A part of the Settings screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Section {
    #[default]
    Display,
    Sound,
    /// Duel logs: sent to the telemetry server or not.
    Data,
    /// Updates on boot: pre-releases or not, and the version.
    Updates,
}

impl Section {
    /// Duel Logs only in builds that can send them.
    /// Updates only in builds that update.
    pub const ALL: &[Section] = match (cfg!(feature = "telemetry"), cfg!(feature = "updater")) {
        (true, true) => &[Section::Display, Section::Sound, Section::Data, Section::Updates],
        (true, false) => &[Section::Display, Section::Sound, Section::Data],
        (false, true) => &[Section::Display, Section::Sound, Section::Updates],
        (false, false) => &[Section::Display, Section::Sound],
    };

    pub fn name(self) -> &'static str {
        match self {
            Section::Display => "Display",
            Section::Sound => "Sound",
            Section::Data => "Duel Logs",
            Section::Updates => "Updates",
        }
    }

    /// Its button on the left.
    pub fn key(self) -> &'static str {
        match self {
            Section::Display => "section-display",
            Section::Sound => "section-sound",
            Section::Data => "section-data",
            Section::Updates => "section-updates",
        }
    }

    /// The setting to highlight on entering it.
    pub fn first(self) -> &'static str {
        match self {
            Section::Display => "display-window",
            Section::Sound => Slider::Music.key(),
            Section::Data => "logs-send",
            Section::Updates => "updates-pre",
        }
    }

    fn sliders(self) -> &'static [Slider] {
        match self {
            // Animation Speed is a button like the rest of the section's.
            Section::Display => &[],
            Section::Sound => &[Slider::Music, Slider::Sound],
            Section::Data | Section::Updates => &[],
        }
    }
}

/// Whether `key` is a setting on the Settings screen's right side (B from
/// there goes back to the sections).
pub fn in_panel(key: &str) -> bool {
    Slider::from_key(key).is_some() || key.starts_with("display-") || key.starts_with("logs-") || key.starts_with("updates-")
}

/// `value` of `max` as pips, with the number.
fn pips(value: u8, min: u8) -> Div {
    h_flex()
        .gap_1()
        .items_center()
        .children((min.max(1)..=LEVEL_MAX).map(|i| {
            div()
                .w(px(18.0))
                .h(px(10.0))
                .rounded_sm()
                .bg(if i <= value { theme::c(theme::GOLD) } else { hsla(0.0, 0.0, 1.0, 0.15) })
        }))
        .child(div().w(px(44.0)).text_right().font_bold().child(format!("{value}/{LEVEL_MAX}")))
}

/// A ‹ or › button that moves `slider` by `delta`.
fn arrow(slider: Slider, delta: i8, enabled: bool, cx: &mut Context<AppView>) -> Stateful<Div> {
    div()
        .id((slider.key(), (delta + 1) as usize))
        .size(px(28.0))
        .flex()
        .items_center()
        .justify_center()
        .rounded_md()
        .text_lg()
        .font_bold()
        .when(!enabled, |d| d.opacity(0.3))
        .when(enabled, |d| {
            d.cursor_pointer()
                .hover(|s| s.bg(hsla(0.0, 0.0, 1.0, 0.12)))
                .on_click(cx.listener(move |this, _, _, cx| {
                    // Not the row's click as well.
                    cx.stop_propagation();
                    this.change_setting(slider, delta);
                    cx.notify();
                }))
        })
        .child(if delta < 0 { "‹" } else { "›" })
}

/// A volume or speed row: label, ‹ pips ›. Only the arrows (or Left /
/// Right when highlighted) change it; the row itself does nothing.
pub fn slider_row(slider: Slider, s: &Settings, layer: u8, w: f32, cx: &mut Context<AppView>) -> Stateful<Div> {
    let v = slider.get(s);
    let content = h_flex()
        .size_full()
        .px_4()
        .gap_2()
        .items_center()
        .justify_between()
        .child(div().text_lg().text_color(white()).child(slider.label()))
        .child(
            h_flex()
                .gap_1()
                .items_center()
                .child(arrow(slider, -1, v > slider.min(), cx))
                .child(pips(v, slider.min()))
                .child(arrow(slider, 1, v < LEVEL_MAX, cx)),
        );
    // On the Settings screen (layer 0) it sits in the scrolling column.
    let target = if layer == 0 { panel_target(slider.key()) } else { Target::new(slider.key()).layer(layer) };
    nav::item(target, w, ROW_H, content, false, cx, |_, _, _| {})
}

/// The duel's pause menu (or its settings pane) over a dimmed duel.
/// `restart`: a seeded duel, which Restart takes back to its seed (and
/// Seeds switches to another). `seeds`: the Seeds pane's body.
pub fn pause_modal(pane: PausePane, s: &Settings, restart: bool, seeds: Option<Div>, cx: &mut Context<AppView>) -> Div {
    #[cfg(not(feature = "seed"))]
    let _ = seeds;
    let item = |key: &'static str, label: &'static str, primary: bool, cx: &mut Context<AppView>, on: fn(&mut AppView, &mut Window, &mut Context<AppView>)| {
        nav::menu_item(Target::new(key).layer(PAUSE_LAYER).primary_if(primary), label, false, cx, on)
    };
    let body = match pane {
        PausePane::Menu => v_flex()
            .gap_2()
            .items_center()
            .child(heading("Paused"))
            .child(div().h(px(8.0)))
            .child(item("pause-resume", "Resume", true, cx, |this, _, cx| this.set_pause(None, cx)))
            .when(restart, |d| d.child(item("pause-restart", "Restart", false, cx, |this, _, cx| this.restart_seed(cx))))
            .when(restart, |d| d.children(seeds_item(cx)))
            .child(item("pause-settings", "Settings", false, cx, |this, _, cx| {
                this.set_pause(Some(PausePane::Settings), cx)
            }))
            .child(item("pause-title", "Title Screen", false, cx, |this, _, cx| this.quit_to_title(cx)))
            .children((!cfg!(target_family = "wasm")).then(|| item("pause-desktop", "Desktop", false, cx, |this, _, cx| this.quit_to_desktop(cx))))
            .child(div().mt_2().text_sm().text_color(theme::muted()).child("The duel is saved: it carries on next time.")),
        #[cfg(feature = "seed")]
        PausePane::Seeds => seeds.unwrap_or_else(v_flex),
        PausePane::Settings => v_flex()
            .gap_2()
            .items_center()
            .child(heading("Settings"))
            .child(div().h(px(8.0)))
            .children(Slider::ALL.map(|sl| slider_row(sl, s, PAUSE_LAYER, ROW_W, cx)))
            .child(div().h(px(8.0)))
            .child(item("pause-save", "Save", false, cx, |this, _, cx| {
                this.save_settings();
                this.set_pause(Some(PausePane::Menu), cx)
            }))
            .child(item("pause-back", "Back", false, cx, |this, _, cx| {
                this.revert_settings();
                this.set_pause(Some(PausePane::Menu), cx)
            }))
            .child(div().mt_2().text_sm().text_color(theme::muted()).child("Left / Right to change. Back discards changes.")),
    };
    div()
        .absolute()
        .inset_0()
        .bg(theme::dimmer())
        // Block the duel underneath (clicks, hover and scrolling).
        .occlude()
        .child(
            v_flex()
                .absolute()
                .top(px(PAUSE_TOP))
                .left_0()
                .right_0()
                .items_center()
                .child(
                    v_flex()
                        .relative()
                        .w(px(PAUSE_W))
                        .p_6()
                        .items_center()
                        .text_color(theme::fg())
                        .child(crate::widgets::cy::plate(crate::widgets::cy::CUT, crate::widgets::cy::Paint::panel()))
                        .child(crate::widgets::cy::brackets(theme::cy(), 6.0))
                        .child(body),
                ),
        )
}

/// The pause menu's Seeds entry (seeds only): the list of seed files.
fn seeds_item(cx: &mut Context<AppView>) -> Option<Stateful<Div>> {
    #[cfg(feature = "seed")]
    return Some(nav::menu_item(Target::new("pause-seeds").layer(PAUSE_LAYER), "Seeds", false, cx, |this, _, cx| this.open_seed_list(cx)));
    #[cfg(not(feature = "seed"))]
    {
        let _ = cx;
        None
    }
}

/// A choice of two or more: a dot, a title and a line about it.
fn radio(
    key: &'static str,
    chosen: bool,
    title: &'static str,
    text: &'static str,
    cx: &mut Context<AppView>,
    on_pick: impl Fn(&mut AppView, &mut Window, &mut Context<AppView>) + 'static,
) -> Stateful<Div> {
    let content = h_flex()
        .size_full()
        .px_5()
        .gap_4()
        .items_center()
        .child(
            div()
                .flex_none()
                .size(px(20.0))
                .rounded_full()
                .border_2()
                .border_color(if chosen { theme::c(theme::GOLD) } else { theme::muted() })
                .when(chosen, |d| d.child(div().m(px(3.0)).size(px(10.0)).rounded_full().bg(theme::c(theme::GOLD)))),
        )
        .child(
            v_flex()
                .gap_1()
                .child(crate::widgets::cy::title(title, 17.0))
                .child(div().text_sm().text_color(theme::muted()).child(text)),
        );
    nav::item(panel_target(key), PANEL_W, 84.0, content, false, cx, on_pick).w_full()
}

/// An on / off setting: a title and a line about it, ON or OFF on the
/// right. Choosing it flips it.
fn toggle(
    key: &'static str,
    on: bool,
    title: &'static str,
    text: &'static str,
    cx: &mut Context<AppView>,
    on_pick: impl Fn(&mut AppView, &mut Window, &mut Context<AppView>) + 'static,
) -> Stateful<Div> {
    flip(key, if on { "ON" } else { "OFF" }, on, title, text, cx, on_pick)
}

/// A setting of two values: a title and a line about it, the value on the
/// right (gold when `lit`). Choosing it switches to the other.
fn flip(
    key: &'static str,
    value: &'static str,
    lit: bool,
    title: &'static str,
    text: &'static str,
    cx: &mut Context<AppView>,
    on_pick: impl Fn(&mut AppView, &mut Window, &mut Context<AppView>) + 'static,
) -> Stateful<Div> {
    let on = lit;
    let content = h_flex()
        .size_full()
        .px_5()
        .gap_4()
        .items_center()
        .justify_between()
        .child(
            v_flex()
                .gap_1()
                .child(crate::widgets::cy::title(title, 17.0))
                .child(div().text_sm().text_color(theme::muted()).child(text)),
        )
        .child(
            div()
                .flex_none()
                .w(px(VALUE_W))
                .px_2()
                .py_1()
                .rounded_sm()
                .border_2()
                .text_center()
                .font_bold()
                .border_color(if on { theme::c(theme::GOLD) } else { theme::muted() })
                .text_color(if on { theme::c(theme::GOLD) } else { theme::muted() })
                .child(value),
        );
    nav::item(panel_target(key), PANEL_W, 84.0, content, false, cx, on_pick).w_full()
}

/// The title menu's Settings screen. `send_logs`: duel logs go to the
/// telemetry server.
pub fn settings_screen(section: Section, s: &Settings, fullscreen: bool, send_logs: bool, cx: &mut Context<AppView>) -> Div {
    let sections = v_flex()
        .w(px(SECTION_W))
        .flex_none()
        .gap_2()
        .children(Section::ALL.iter().copied().enumerate().map(|(i, sec)| {
            let chosen = sec == section;
            // The open section: a magenta bar at its left edge.
            let content = h_flex()
                .size_full()
                .px_5()
                .gap_3()
                .items_center()
                .font_family(theme::DISPLAY)
                .font_weight(FontWeight::BOLD)
                .child(div().w(px(4.0)).h(px(18.0)).when(chosen, |d| d.bg(theme::mg())))
                .child(sec.name().to_uppercase());
            nav::item(
                Target::new(sec.key()).primary_if(i == 0),
                SECTION_W,
                nav::MENU_H,
                content,
                false,
                cx,
                move |this, window, cx| this.open_section(sec, window, cx),
            )
        }))
        .child(div().h(px(12.0)))
        .child(nav::item(
            Target::new("settings-back"),
            SECTION_W,
            nav::MENU_H,
            h_flex().size_full().px_5().gap_3().items_center().font_family(theme::DISPLAY).font_weight(FontWeight::BOLD).child(crate::widgets::cy::ico("arrow_back", 18.0)).child("BACK"),
            false,
            cx,
            |this, _, cx| this.close_settings(cx),
        ));

    let mut panel = v_flex().w_full().gap_2().pb_2();
    if section == Section::Display {
        let window_mode = |cx: &mut Context<AppView>| {
            let (value, text) = if fullscreen {
                ("FULLSCREEN", "The game fills the whole screen.")
            } else {
                ("WINDOWED", "The game in a window, sized to fit the screen.")
            };
            flip("display-window", value, true, "Display Mode", text, cx, move |this, window, cx| {
                let full = !fullscreen;
                if window.is_fullscreen() != full {
                    window.toggle_fullscreen();
                }
                this.settings.fullscreen = full;
                this.save_settings();
                cx.notify();
            })
        };
        // Choosing it steps up a level, from the fastest back to the
        // slowest; Left / Right step it too.
        let speed = s.speed;
        let anim_speed = |cx: &mut Context<AppView>| {
            let value = match speed {
                1 => "SLOWEST",
                2 => "SLOW",
                3 => "NORMAL",
                4 => "FAST",
                _ => "FASTEST",
            };
            flip(Slider::Speed.key(), value, true, "Animation Speed", "How fast cards move, attack and resolve. Left / Right to change.", cx, move |this, _, cx| {
                let delta = if speed >= LEVEL_MAX { 1 - LEVEL_MAX as i8 } else { 1 };
                this.change_setting(Slider::Speed, delta);
                cx.notify();
            })
        };
        let list = s.related_view == RelatedView::List;
        let related = |cx: &mut Context<AppView>| {
            let (value, text) = if list {
                ("LIST", "The trunk's Related cards: one compact line each.")
            } else {
                ("GRID", "The trunk's Related cards: pictures, four to a row.")
            };
            flip("display-related", value, true, "Related Cards", text, cx, move |this, _, cx| {
                this.settings.related_view = if list { RelatedView::Grid } else { RelatedView::List };
                this.save_settings();
                cx.notify();
            })
        };
        let card = s.vs_card;
        let vs_side = |cx: &mut Context<AppView>| {
            let (value, text) = if card {
                ("CARD", "Before a Rogue duel: your best monster's art on your side.")
            } else {
                ("DUELIST", "Before a Rogue duel: your run's duelist on your side.")
            };
            flip("display-vs", value, true, "VS Screen", text, cx, move |this, _, cx| {
                this.settings.vs_card = !card;
                this.save_settings();
                cx.notify();
            })
        };
        let mode = s.roulette;
        let roulette = |cx: &mut Context<AppView>| {
            let text = match mode {
                RouletteMode::ThreeD => "Spoils after a duel: a turning 3D carousel.",
                RouletteMode::Flat => "Spoils after a duel: a flat carousel, lighter.",
                RouletteMode::Slot => "Spoils after a duel: slot machine reels.",
            };
            flip("display-roulette", mode.label(), true, "Roulette Mode", text, cx, move |this, _, cx| {
                this.settings.roulette = mode.next();
                this.save_settings();
                cx.notify();
            })
        };
        panel = panel
            .child(window_mode(cx))
            .child(anim_speed(cx))
            .child(toggle("display-crt", s.crt, "CRT Overlay", "Fine scan lines and a dark vignette over the screen.", cx, |this, _, cx| {
                this.settings.crt = !this.settings.crt;
                this.save_settings();
                cx.notify();
            }))
            .child(related(cx))
            .child(vs_side(cx))
            .child(roulette(cx))
            .child(toggle(
                "display-glyphs",
                s.pad_glyphs,
                "Controller Glyphs",
                "Controller buttons in hints, even with no controller.",
                cx,
                |this, _, cx| {
                    this.settings.pad_glyphs = !this.settings.pad_glyphs;
                    this.save_settings();
                    cx.notify();
                },
            ));
    }
    if section == Section::Data {
        let option = |on: bool, title: &'static str, text: &'static str, cx: &mut Context<AppView>| {
            let key = if on { "logs-send" } else { "logs-keep" };
            radio(key, on == send_logs, title, text, cx, move |this, _, cx| {
                this.set_send_logs(on);
                cx.notify();
            })
        };
        panel = panel
            .child(option(true, "Send duel logs", "Finished duels and runs go to the developer, to improve the game.", cx))
            .child(if cfg!(target_family = "wasm") {
                option(false, "Don't send them", "Nothing about your duels leaves this browser.", cx)
            } else {
                option(false, "Keep them here", "Duels are still logged on this computer only.", cx)
            });
    }
    if section == Section::Updates {
        panel = panel.child(toggle(
            "updates-pre",
            s.update_prereleases,
            "Pre-release Updates",
            "On boot, update to test releases too, not only full ones.",
            cx,
            |this, _, cx| {
                this.settings.update_prereleases = !this.settings.update_prereleases;
                this.save_settings();
                cx.notify();
            },
        ));
    }
    panel = panel.children(section.sliders().iter().map(|&sl| slider_row(sl, s, 0, PANEL_W, cx).w_full()));
    let note = match section {
        Section::Display => None,
        Section::Sound => Some("Left / Right to change. 0 is off."),
        Section::Data => Some("A log has every move of the duel, both decks and this install's random id; nothing else."),
        Section::Updates => None,
    };
    let version = (section == Section::Updates).then(|| format!("This is {}. The game checks for a newer one each time it starts.", crate::updater::version()));
    panel = panel.children(version.map(|v| div().text_sm().text_color(theme::muted()).child(v)));
    panel = panel.children(note.map(|n| div().text_sm().text_color(theme::muted()).child(n)));

    crate::widgets::text::menu_screen()
        .child(heading("Settings"))
        .child(subheading("Changes are saved as you make them."))
        // The settings column scrolls (with room for the highlight's
        // brackets) when a section has more than fits.
        .child(
            // The panel takes the rest of the width, its bar at its right.
            h_flex().mt_4().flex_1().min_h_0().w_full().gap_8().items_start().child(sections).child(
                div()
                    .relative()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .child(
                        div()
                            .id("settings-panel")
                            .size_full()
                            .px(px(8.0))
                            .pt(px(8.0))
                            .overflow_y_scroll()
                            .track_scroll(&panel_scroll())
                            .child(panel),
                    )
                    .children(crate::widgets::card_detail::scrollbar(&panel_scroll()).map(|b| b.right(px(-12.0)))),
            ),
        )
}
