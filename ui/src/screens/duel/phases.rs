//! The phase overlay: X (or a right click) on the player's own actions
//! opens a centred modal with the phase track's chips in a row (DP SP M1
//! BP M2 EP, then End Turn) and Close under them, the full width. The chips
//! that can't be chosen now are greyed, the current phase is solid, and the
//! next one is lit first so that opening it and pressing A moves on. A runs
//! the highlighted chip, B (or a click outside) closes it.

use std::path::Path;

use gpui_kit::*;
use crate::scale::px;
use gpui_kit::base::v_flex;

use crate::app::AppView;
use crate::battle::{Battle, PhaseChoice, PhaseRow};
use crate::gamepad::PadButton;
use crate::scene::hud::{self, PHASES};
use crate::theme;
use crate::widgets::cy::{self, Btn, Paint};
use crate::widgets::nav::{self, PadNav, Target};

/// A chip's size, and the gap between chips.
const CHIP_W: f32 = 64.0;
const CHIP_H: f32 = 52.0;
const CHIP_GAP: f32 = 6.0;
/// The row of chips: `PHASES` and End Turn.
const ROW_W: f32 = (PHASES.len() + 1) as f32 * CHIP_W + PHASES.len() as f32 * CHIP_GAP;
/// The Close button's height, the gap above it, and the panel's padding.
const CLOSE_H: f32 = 44.0;
const GAP: f32 = 12.0;
const PAD: f32 = 24.0;

/// A choice's place in the row: the phases in order, then End Turn.
fn row_index(c: PhaseChoice) -> usize {
    match c {
        PhaseChoice::Phase(p) => PHASES.iter().position(|(x, _)| *x == p).unwrap_or(0),
        PhaseChoice::EndTurn => PHASES.len(),
    }
}

fn row_key(i: usize) -> ElementId {
    ("phase", i).into()
}

/// What a chip shows: the phase's initials, or End Turn's hourglass.
fn chip_face(c: PhaseChoice) -> Div {
    match c {
        PhaseChoice::Phase(_) => cy::bold(17.0).child(PHASES[row_index(c)].1),
        PhaseChoice::EndTurn => cy::ico("hourglass_top", 22.0),
    }
}

/// `face`, centred in a chip.
fn centred(face: Div) -> Div {
    div().size_full().flex().items_center().justify_center().child(face)
}

/// Where the duel is: a solid chip, as in the track.
fn current_chip(face: Div) -> Div {
    let solid = Paint { edge: theme::cy().into(), body: theme::cy().into() };
    div()
        .relative()
        .flex_none()
        .w(px(CHIP_W))
        .h(px(CHIP_H))
        .text_color(theme::c(theme::ON_LIT))
        .child(cy::plate(cy::CUT, solid))
        .child(centred(face))
}

impl AppView {
    /// X or a right click on the duel: open the overlay (on the next phase,
    /// for the controller) when the human can use it, else close it.
    pub(crate) fn toggle_phase_overlay(&mut self, cx: &App) {
        let gamepad = cx.global::<PadNav>().gamepad();
        let Some(b) = self.battle_mut() else { return };
        if b.phase_overlay {
            b.phase_overlay = false;
            return;
        }
        if !b.can_open_phase_overlay() {
            return;
        }
        b.phase_overlay = true;
        let first = b.default_phase();
        if gamepad && let Some(c) = first {
            self.pending_focus = Some(row_key(row_index(c)));
        }
    }
}

/// One chip: solid if the duel is in it, else a plate the mouse and the
/// controller reach (greyed and unreachable when it can't be chosen now).
fn chip(row: &PhaseRow, default: Option<usize>, cx: &mut Context<AppView>) -> AnyElement {
    let choice = row.choice;
    let i = row_index(choice);
    if row.current {
        return current_chip(chip_face(choice)).into_any_element();
    }
    nav::item(
        Target::new(row_key(i)).layer(1).primary_if(default == Some(i)),
        CHIP_W,
        CHIP_H,
        centred(chip_face(choice)),
        !row.enabled,
        cx,
        move |this, _, _| this.go_phase(choice),
    )
    .into_any_element()
}

/// The overlay, once open (`w` x `h`: the window).
pub(super) fn phase_overlay(b: &Battle, w: f32, h: f32, glyphs: &Path, cx: &mut Context<AppView>) -> Option<Div> {
    if !b.phase_overlay {
        return None;
    }
    let rows = b.phase_choices();
    let default = b.default_phase().map(row_index);
    let glyph_b = nav::glyph(glyphs, cx.global::<PadNav>(), PadButton::B);

    let tall = 2.0 * PAD + CHIP_H + GAP + CLOSE_H;
    let left = ((w - ROW_W - 2.0 * PAD) / 2.0).max(0.0);
    let top = ((h - nav::RIBBON_H - tall) / 2.0).max(hud::EDGE);

    let chips: Vec<AnyElement> = rows.iter().map(|row| chip(row, default, cx)).collect();
    let close = nav::button(
        Target::new("phase-close").layer(1),
        Btn::new("phase-close").w_full().icon("close").label("Close").child(div().flex_1().flex().justify_end().child(glyph_b)),
        false,
        cx,
        |this, _, _| {
            if let Some(b) = this.battle_mut() {
                b.phase_overlay = false;
            }
        },
    )
    .w_full();

    // A click outside the panel (either button) closes it.
    let dismiss = |this: &mut AppView, _: &MouseDownEvent, _: &mut Window, cx: &mut Context<AppView>| {
        if let Some(b) = this.battle_mut() {
            b.phase_overlay = false;
        }
        cx.notify();
    };
    let backdrop = div()
        .absolute()
        .inset_0()
        .bg(theme::dimmer())
        .occlude()
        .on_mouse_down(MouseButton::Left, cx.listener(dismiss))
        .on_mouse_down(MouseButton::Right, cx.listener(dismiss));
    let panel = v_flex()
        .absolute()
        .left(px(left))
        .top(px(top))
        .w(px(ROW_W + 2.0 * PAD))
        .p(px(PAD))
        .gap(px(GAP))
        .text_color(theme::fg())
        .occlude()
        .child(cy::plate(cy::CUT, Paint::panel()))
        .child(div().flex().gap(px(CHIP_GAP)).children(chips))
        .child(close);
    Some(div().absolute().inset_0().child(backdrop).child(panel))
}
