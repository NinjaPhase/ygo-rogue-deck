//! The sigil-fusion modal: when owning every material of a fusion sigil
//! merges them (Light Orb + Dark Orb → Chaos Orb). The screen dims, the
//! materials stand on a wheel around the centre (for two, one at the top
//! and one at the bottom), rush into each other in a flash, and the fused
//! sigil pops out, shakes and settles. Its effect then fades in under it,
//! in a text box (it scrolls), with a Continue button that enables a
//! second after it appears.

use std::f32::consts::{PI, TAU};
use std::path::Path;
use duel_core::plat::time::Instant;

use duel_core::rogue::{Fusion, RogueData};
use gpui_kit::base::v_flex;
use crate::widgets::cy::Btn;
use gpui_kit::*;
use crate::scale::px;

use crate::app::AppView;
use crate::widgets::nav::{self, Target};
use crate::screens::rogue::sigil_icon;
use crate::util::progress;

/// The animation's square stage.
const STAGE: f32 = 430.0;
/// Distance of the materials from the centre.
const RADIUS: f32 = 145.0;
const MATERIAL: f32 = 120.0;
const RESULT: f32 = 170.0;
/// The effect's text box under it (scrolls: the right stick or the wheel).
const TEXT_W: f32 = 640.0;
const TEXT_H: f32 = 118.0;

// Timeline, in seconds from the start.
/// The dimmer and the materials fade in.
const FADE_END: f32 = 0.4;
/// The materials start rushing in.
const CLASH_START: f32 = 0.9;
/// They meet: the flash, and the fused sigil appears.
const CLASH_END: f32 = 1.4;
const FLASH: f32 = 0.45;
/// The fused sigil grows in, overshooting a little.
const POP: f32 = 0.3;
const SHAKE: f32 = 0.9;
const SHAKE_PX: f32 = 16.0;
const SHAKE_HZ: f32 = 13.0;
/// The effect text and the Continue button appear.
const TEXT_AT: f32 = CLASH_END + SHAKE + 0.1;
const TEXT_FADE: f32 = 0.4;
/// The Continue button enables a second after it appears.
const CLOSE_AT: f32 = TEXT_AT + 1.0;

#[derive(Debug, Clone)]
pub struct FusionAnim {
    pub fusion: Fusion,
    pub start: Instant,
}

impl FusionAnim {
    pub fn new(fusion: Fusion) -> Self {
        Self { fusion, start: Instant::now() }
    }

    fn t(&self) -> f32 {
        self.start.elapsed().as_secs_f32()
    }

    pub fn can_close(&self) -> bool {
        self.t() >= CLOSE_AT
    }
}

/// `x` from 0 at `a` to 1 at `b`, clamped.
fn close(this: &mut AppView) {
    if let Some((r, _)) = this.rogue_mut() {
        r.close_fusion();
    }
}

pub fn render(f: &FusionAnim, data: &RogueData, dir: &Path, text_scroll: &ScrollHandle, window: &mut Window, cx: &mut Context<AppView>) -> Stateful<Div> {
    let t = f.t();
    let can_close = t >= CLOSE_AT;
    if !can_close {
        window.request_animation_frame();
        // Nothing to move to yet: keep the controller off the screen below.
        let whole = Bounds::new(point(px(0.0), px(0.0)), window.viewport_size());
        nav::spot(Target::new("fusion-wait").layer(1), whole, cx, |_, _, _| {});
    }
    let centre = STAGE / 2.0;
    let mut stage = div().relative().w(px(STAGE)).h(px(STAGE)).flex_none();

    // The materials on their wheel, turning as they rush in.
    if t < CLASH_END {
        let appear = progress(t, 0.0, FADE_END);
        let rush = progress(t, CLASH_START, CLASH_END);
        let ease = rush * rush * rush;
        let r = RADIUS * (1.0 - ease);
        let spin = PI * ease;
        let n = f.fusion.materials.len().max(1) as f32;
        for (i, id) in f.fusion.materials.iter().enumerate() {
            let Some(s) = data.sigil(id) else { continue };
            // From the top, clockwise.
            let a = -PI / 2.0 + TAU * i as f32 / n + spin;
            let size = MATERIAL * (1.0 - 0.3 * ease);
            let (x, y) = (centre + r * a.cos() - size / 2.0, centre + r * a.sin() - size / 2.0);
            stage = stage.child(
                div().absolute().left(px(x)).top(px(y)).opacity(appear).child(sigil_icon(dir, s, size)),
            );
        }
    }

    // The fused sigil: pops in, shakes, settles.
    let result = data.sigil(&f.fusion.result);
    if t >= CLASH_END
        && let Some(s) = result
    {
        let p = progress(t, CLASH_END, CLASH_END + POP);
        // 0.3 → 1.15 → 1.0.
        let scale = if p < 0.7 { 0.3 + 0.85 * (p / 0.7) } else { 1.15 - 0.15 * ((p - 0.7) / 0.3) };
        let k = progress(t, CLASH_END, CLASH_END + SHAKE);
        let amp = SHAKE_PX * (1.0 - k) * (1.0 - k);
        let w = TAU * SHAKE_HZ * (t - CLASH_END);
        let (dx, dy) = (amp * w.sin(), amp * 0.5 * (w * 1.3).cos());
        let size = RESULT * scale;
        // A soft glow behind it.
        let glow = RESULT * 1.35;
        stage = stage
            .child(
                div()
                    .absolute()
                    .left(px(centre - glow / 2.0))
                    .top(px(centre - glow / 2.0))
                    .size(px(glow))
                    .rounded_full()
                    .bg(hsla(0.13, 0.9, 0.55, 0.18 * p)),
            )
            .child(
                div()
                    .absolute()
                    .left(px(centre - size / 2.0 + dx))
                    .top(px(centre - size / 2.0 + dy))
                    .child(sigil_icon(dir, s, size)),
            );
    }

    // The clash's flash, over the whole screen.
    let flash = progress(t, CLASH_END, CLASH_END + FLASH);
    let flash = (t >= CLASH_END && flash < 1.0).then(|| {
        div().absolute().inset_0().bg(hsla(0.0, 0.0, 1.0, 0.85 * (1.0 - flash)))
    });

    let text = (t >= TEXT_AT).then(|| {
        let a = progress(t, TEXT_AT, TEXT_AT + TEXT_FADE);
        let (name, effect) = result.map_or_else(|| (f.fusion.result.clone(), String::new()), |s| (s.name.clone(), s.text()));
        v_flex()
            .items_center()
            .gap_2()
            .opacity(a)
            .child(crate::widgets::cy::title(name, 30.0).text_color(rgb(crate::theme::GOLD)))
            // The effect in a text box (it scrolls).
            .child(
                v_flex()
                    .w(px(TEXT_W))
                    .h(px(TEXT_H))
                    .flex_none()
                    .child(crate::widgets::card_detail::text_box("fusion-text", effect, crate::theme::fg(), 15.0, text_scroll)),
            )
            .child(div().mt_1().child(nav::button(
                Target::new("fusion-close").layer(1).primary(),
                Btn::new("fusion-close").primary().label("Continue"),
                !can_close,
                cx,
                |this, _, _| close(this),
            )))
    });

    let dim = progress(t, 0.0, FADE_END);
    div()
        .id("fusion-backdrop")
        .absolute()
        .inset_0()
        .bg(hsla(0.62, 0.6, 0.03, 0.85 * dim))
        .text_color(white())
        // Block the screen underneath (clicks, hover and scrolling).
        .occlude()
        .child(
            v_flex()
                .size_full()
                .items_center()
                .justify_center()
                .gap_2()
                .child(div().text_sm().text_color(hsla(0.0, 0.0, 1.0, 0.6 * dim)).child("Sigil Fusion"))
                .child(stage)
                .child(div().h(px(36.0 + 8.0 + TEXT_H + 4.0 + 8.0 + 44.0)).children(text)),
        )
        .children(flash)
}
