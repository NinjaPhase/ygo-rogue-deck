//! Sigils: their icons, the run's sigil column and the info box under it.

use std::path::Path;

use duel_core::rogue::{RogueData, RogueRun, SigilDef};
use duel_core::CardDb;
use gpui_kit::*;
use crate::scale::px;
use gpui_kit::base::{h_flex, v_flex};
use gpui_kit::component::StyledExt as _;
use gpui_kit::prelude::FluentBuilder as _;

use crate::app::AppView;
use crate::theme;
use crate::widgets::card_detail::{text_box, text_box_with};
use crate::widgets::cy;
use crate::widgets::nav::{self, Target};
use super::actions::check;
use super::{fusions, RogueState};
use crate::files::img;

const SIDE_ICON: f32 = 40.0;
const SIDE_W: f32 = 556.0;
const SIGIL_ROW_H: f32 = 64.0;
/// SIGIL INFO's icon square; the name and text box beside it are as tall,
/// so the box keeps one height and the rows above don't jump.
const INFO_SIDE: f32 = 93.0;
/// SIGIL INFO's height under its head: one for every sigil, tall enough for
/// a cursed one's boon and curse (longer ones scroll).
const INFO_H: f32 = 130.0;
/// A cursed sigil's skull mark and its curse's text.
const CURSE_TEXT: u32 = 0xff8a9e;

/// A cursed sigil's skull mark: a hexagon, as the curses'.
pub fn skull_mark(size: f32) -> Div {
    div()
        .flex_none()
        .size(px(size))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(size * 0.3))
        .border_1()
        .border_color(theme::c(theme::BLOOD))
        .bg(theme::ca(0x3c0410, 0.9))
        .child(cy::ico("skull", size * 0.6).text_color(theme::c(CURSE_TEXT)))
}

/// A cursed sigil's boon and curse, each under its header (`size`: the
/// text's).
pub fn cursed_parts(boon: &str, curse: &str, size: f32) -> Div {
    let head = |icon: &str, label: &str, color: Hsla| {
        h_flex()
            .gap_1()
            .items_center()
            .child(cy::ico(icon, size + 2.0).text_color(color))
            .child(cy::spaced(label, size - 1.0, 0.16).font_family(theme::DISPLAY).text_color(color))
    };
    let lime = theme::c(theme::LIME);
    let blood = theme::c(theme::BLOOD);
    v_flex()
        .w_full()
        .gap(px(3.0))
        .child(head("auto_awesome", "BOON", lime))
        .child(div().w_full().text_color(lime).child(boon.to_string()))
        .child(div().mt(px(4.0)).pt(px(4.0)).border_t_1().border_color(blood.opacity(0.3)).child(head("skull", "CURSE", blood)))
        .child(div().w_full().text_color(theme::c(CURSE_TEXT)).child(curse.to_string()))
}

/// A fusion's text, then the sigils it was made from.
fn made_from(dir: &Path, data: &RogueData, f: &SigilDef, text: String) -> Div {
    v_flex()
        .w_full()
        .gap(px(6.0))
        .child(div().w_full().child(text))
        .child(
            h_flex()
                .gap_1()
                .items_center()
                .child(cy::ico("science", 13.0).text_color(theme::cy()))
                .child(cy::spaced("MADE FROM", 10.0, 0.18).font_family(theme::DISPLAY).text_color(theme::muted())),
        )
        .child(fusions::materials(dir, data, f, &f.fusion, None))
}

/// A sigil's icon, `size` square. Drawing it marks the sigil seen (its
/// fusion tiles show in colour from then on, see `fusions`).
pub fn sigil_icon(dir: &Path, sigil: &SigilDef, size: f32) -> Img {
    super::fusions::mark_seen(&sigil.id);
    sigil_picture(dir, sigil, size)
}

/// [`sigil_icon`], without marking the sigil seen (the Collection).
pub fn sigil_picture(dir: &Path, sigil: &SigilDef, size: f32) -> Img {
    img(dir.join(&sigil.icon)).size(px(size)).flex_none().object_fit(ObjectFit::Contain)
}

/// The sigils boosting a card, for its info panel: icon, name and effect
/// (`RogueRun::sigil_text`) per row (`None`: no sigils).
pub fn boosting_sigils(dir: &Path, sigils: &[(&SigilDef, String)]) -> Option<Div> {
    (!sigils.is_empty()).then(|| {
        v_flex().gap_1().children(sigils.iter().map(|(s, text)| {
            h_flex()
                .gap_2()
                .items_start()
                .child(sigil_icon(dir, s, 20.0))
                .child(
                    v_flex()
                        .flex_1()
                        .min_w_0()
                        .child(div().text_xs().font_bold().text_color(rgb(crate::widgets::card_icons::RAISED)).child(s.name.clone()))
                        .child(div().text_xs().text_color(theme::muted()).child(text.clone())),
                )
        }))
    })
}

/// The owned sigils, one per row by name, and the
/// one being checked described under them (SIGIL INFO). The
/// controller reaches the rows only while checking (Y); the mouse checks
/// the row under it.
pub(crate) fn sigil_column(state: &RogueState, run: &RogueRun, db: &CardDb, data: &RogueData, dir: &Path, cx: &mut Context<AppView>) -> Div {
    // As held (Magic Mirror's copy isn't listed twice); what each does
    // now (Pure Chaos's roll, a choice made) shows under SIGIL INFO.
    let owned: Vec<&SigilDef> = run.held(data).collect();
    let rows: Vec<Stateful<Div>> = owned
        .iter()
        .enumerate()
        .map(|(i, s)| {
            let id = s.id.clone();
            let checked = state.checked.as_deref() == Some(s.id.as_str());
            // A cursed sigil's row is red, with a skull mark.
            let edge = |a: f32| if s.cursed { theme::ca(theme::BLOOD, a) } else { theme::cya(a) };
            let row = h_flex()
                .id(("rogue-sigil", i))
                .w_full()
                .h(px(SIGIL_ROW_H))
                .px_3()
                .gap_3()
                .items_center()
                .border_l_2()
                .border_color(if checked || s.cursed { edge(1.0) } else { edge(0.45) })
                .bg(linear_gradient(90.0, linear_color_stop(edge(if s.cursed { 0.24 } else if checked { 0.16 } else { 0.07 }), 0.0), linear_color_stop(transparent_black(), 1.0)))
                .hover(move |d| d.border_color(edge(1.0)))
                .child(sigil_icon(dir, s, SIDE_ICON))
                // The name only: what it does shows under SIGIL INFO.
                .child(cy::bold(14.0).flex_1().min_w_0().child(s.name.clone()))
                .when(s.cursed, |d| d.child(skull_mark(24.0)))
                .on_hover(cx.listener({
                    let id = id.clone();
                    move |this, hovered: &bool, _, cx| {
                        if cx.global::<crate::widgets::nav::PadNav>().gamepad() {
                            return;
                        }
                        let changed = if *hovered {
                            check(this, Some(id.clone()))
                        } else {
                            this.rogue_mut().is_some_and(|(st, _)| st.checked.as_deref() == Some(id.as_str())) && check(this, None)
                        };
                        if changed {
                            cx.notify();
                        }
                    }
                }));
            if !state.checking {
                return row;
            }
            let target = Target::new(("rogue-sigil", i)).layer(1).primary_if(i == 0).on_focus(move |this, _, _| {
                check(this, Some(id.clone()));
            });
            // A cursed sigil's highlight is red too.
            nav::tile_lit(target, row, cx, None, if s.cursed { theme::c(theme::BLOOD) } else { theme::cy() })
        })
        .collect();
    cy::panel(v_flex())
        .w(px(SIDE_W))
        .flex_none()
        .h_full()
        .gap_2()
        .child(
            h_flex()
                .pb_2()
                .gap_2()
                .items_center()
                .border_b_1()
                .border_color(theme::cya(0.25))
                .child(cy::ico("auto_awesome", 18.0).text_color(theme::cy()))
                .child(cy::label(run.called().titles))
                .child(div().flex_1())
                .child(div().px_2().bg(theme::cya(0.14)).text_sm().child(owned.len().to_string())),
        )
        .child(v_flex().flex_1().min_h_0().gap_2().children(rows))
        .when(owned.is_empty(), |d| d.child(div().text_sm().text_color(theme::muted()).child(format!("No {} yet. The shop sells them.", run.called().many))))
        .child(sigil_info(state, run, db, data, &owned, dir, cx))
}

/// RELIC INFO: the checked sigil's icon in a square, its name and what it
/// does in a scrolling box beside it (laid out like the duelist screen's
/// starting relic); before one is checked, the same layout left empty. The
/// fusions it is a material of are tiles in the head; one pointed at (or
/// RB) shows its recipe in the box. A fusion lists what it was made from.
pub(crate) fn sigil_info(state: &RogueState, run: &RogueRun, db: &CardDb, data: &RogueData, owned: &[&SigilDef], dir: &Path, cx: &mut Context<AppView>) -> Div {
    let checked = state.checked.as_deref().and_then(|id| owned.iter().find(|s| s.id == id));
    let cursed = checked.and_then(|s| s.parts());
    let ids: Vec<String> = owned.iter().map(|s| s.id.clone()).collect();
    let focus = checked.and_then(|s| fusions::focused(state, s, data));
    let tiles = checked.and_then(|s| fusions::tiles(Some("sigil-info-fusion"), s, data, dir, &ids, None, focus.map(|f| f.0), fusions::TILE, false, cx));
    let head = h_flex()
        .gap_2()
        .items_center()
        .min_h(px(22.0))
        .child(cy::ico(if cursed.is_some() { "skull" } else { "info" }, 16.0).text_color(if cursed.is_some() { theme::c(theme::BLOOD) } else { theme::cy() }))
        .child(cy::label(if cursed.is_some() { "Cursed relic" } else { run.called().info }).when(cursed.is_some(), |d| d.text_color(theme::c(theme::BLOOD))))
        .child(div().flex_1())
        .children(tiles.map(|t| t.pt_0()));
    // Nothing checked: the same layout, empty (a dash for the name).
    let (name, text) = match checked {
        Some(s) => (s.name.clone(), run.sigil_text(data, Some(db), s)),
        None => ("\u{2014}".to_string(), String::new()),
    };
    let body = h_flex()
        .w_full()
        .h(px(INFO_H))
        .gap(px(14.0))
        .items_start()
        .child(
            div()
                .flex_none()
                .size(px(INFO_SIDE))
                .flex()
                .items_center()
                .justify_center()
                .border_1()
                .border_color(if cursed.is_some() { theme::ca(theme::BLOOD, 0.35) } else { theme::cya(0.3) })
                .bg(if cursed.is_some() { theme::ca(theme::BLOOD, 0.06) } else { theme::cya(0.06) })
                .children(checked.map(|s| sigil_icon(dir, s, INFO_SIDE - 22.0))),
        )
        .child(
            v_flex()
                .flex_1()
                .min_w_0()
                .h_full()
                .gap(px(4.0))
                .child(cy::bold(14.0).line_height(px(17.0)).text_color(if checked.is_some() { white() } else { theme::muted() }).child(name))
                .child(match (focus, cursed, checked.filter(|s| s.is_fusion())) {
                    (Some((_, f)), _, _) => {
                        let what = run.sigil_text(data, Some(db), f);
                        let this_one = checked.map(|s| s.id.as_str());
                        text_box_with("sigil-info-text", fusions::recipe(dir, data, f, &ids, this_one, what), theme::muted(), 13.0, &state.info_scroll)
                    }
                    (_, Some((boon, curse)), _) => text_box_with("sigil-info-text", cursed_parts(boon, curse, 13.0), theme::muted(), 13.0, &state.info_scroll),
                    (_, None, Some(f)) => text_box_with("sigil-info-text", made_from(dir, data, f, text), theme::muted(), 13.0, &state.info_scroll),
                    _ => text_box("sigil-info-text", text, theme::muted(), 13.0, &state.info_scroll),
                }),
        );
    // A cursed sigil's box is red.
    let panel = match cursed {
        Some(_) => v_flex().relative().p_4().child(cy::plate(
            cy::CUT,
            cy::Paint {
                edge: theme::ca(theme::BLOOD, 0.7).into(),
                body: linear_gradient(160.0, linear_color_stop(theme::ca(0x2a0610, 0.95), 0.0), linear_color_stop(theme::ca(0x12030a, 0.95), 1.0)),
            },
        )),
        None => cy::panel(v_flex()),
    };
    panel.w_full().flex_none().gap_2().child(head).child(body)
}
