//! The duel's 3D scene: its frame, and the cards the controller and mouse
//! can reach in it.

use std::sync::Arc;
use duel_core::plat::time::Instant;

use duel_core::CardRef;
use gpui_kit::*;
use crate::scale::px;

use crate::app::FrameKey;
use crate::app::{AppView, Screen};
use crate::battle::{Battle, PhaseChoice, SelKind};
use crate::scene::gpu::Canvas;
use crate::scene::{Renderer, View};
use crate::sound::Sfx;
use crate::widgets::nav::{self, PadNav, Target};
use super::hud_view::{build_hud, fx_view};
use crate::files::img;

/// The scene's controller highlight.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct PadFocus {
    card: Option<CardRef>,
}

pub(crate) fn card_key(r: CardRef) -> ElementId {
    ElementId::Name(format!("card:{}:{:?}:{}", r.player, r.loc, r.idx).into())
}

impl AppView {
    /// Re-render the 3D scene if anything it shows changed.
    pub(crate) fn scene_image(&mut self, pad: PadFocus, window: &mut Window) -> Option<Arc<RenderImage>> {
        let _s = duel_core::prof::span("scene");
        let vs = window.viewport_size();
        let (lw, lh) = (f32::from(vs.width), f32::from(vs.height));
        // The scene's 2D parts (the HUD, picking, the overlays) are laid
        // out in design pixels; it renders at the window's real size.
        self.view_size = crate::scale::viewport(window);
        let (pw, ph) = ((lw * window.scale_factor()).round() as usize, (lh * window.scale_factor()).round() as usize);
        let scale = window.scale_factor() * crate::scale::k();
        if pw == 0 || ph == 0 {
            return None;
        }
        let Screen::Battle(b) = &mut self.screen else { return None };
        // Choosing an equip's (or other effect's) target, or the card to
        // activate ("Activate the effect of a card?" Yes): they pulse.
        let targeting = b.selection.as_ref().is_some_and(|s| matches!(s.kind, SelKind::Target | SelKind::FieldPick { .. } | SelKind::Activation));
        let pulse = if targeting {
            Some(self.pulse_start.get_or_insert_with(Instant::now).elapsed().as_secs_f32())
        } else {
            self.pulse_start = None;
            None
        };
        // Start flights for cards just played from a hand.
        if let Some(r) = self.renderer.as_mut() {
            for play in b.plays.drain(..) {
                r.play(&play);
            }
        }
        let now = Instant::now();
        b.fx.update(now);
        if let Some(r) = self.renderer.as_mut() {
            for g in b.fx.take_moves() {
                r.send_to_pile(&g);
            }
            for d in b.fx.take_draws() {
                r.draw_card(&d);
            }
        }
        let b = &**b;
        let fx_busy = b.fx.busy();
        let selectable = {
            let _s = duel_core::prof::span("scene.selectable");
            b.selectable()
        };
        let hud = {
            let _s = duel_core::prof::span("scene.hud");
            build_hud(b, now)
        };
        let key: FrameKey = {
            let _s = duel_core::prof::span("scene.frame_key");
            (b.version, b.hover, pad.card, selectable.clone(), pw, ph, format!("{hud:?}"))
        };
        if !self.animating
            && !fx_busy
            && pulse.is_none()
            && let Some((k, img)) = &self.frame
            && *k == key
        {
            return Some(img.clone());
        }
        let renderer = self.renderer.as_mut()?;
        let selected = b.selection.as_ref().map(|s| s.picked.clone()).unwrap_or_default();
        let attackers = b.attack_markers();
        let draw = duel_core::prof::span("scene.render");
        let rendered = renderer.render(pw, ph, &View {
            duel: &b.duel,
            hover: b.hover,
            selectable: &selectable,
            selected: &selected,
            hand_pick: b.hand_picking(),
            hand_flash: b.hand_flashing(),
            attackers: &attackers,
            pad_focus: pad.card,
            target_pulse: pulse,
            fx: fx_view(b, now),
            hud: Some(hud),
            scale,
        });
        drop(draw);
        let frame = match rendered {
            Ok(r) => r,
            Err(e) => {
                eprintln!("scene render failed: {e}");
                self.animating = false;
                return self.frame.as_ref().map(|(_, img)| img.clone());
            }
        };
        self.animating = frame.moving || fx_busy || pulse.is_some();
        // The Shadow Duel marquee scrolls on (while the window is in front),
        // without counting as the scene moving.
        if self.animating || (crate::theme::shadow() && window.is_window_active()) {
            window.request_animation_frame();
        }
        let _s = duel_core::prof::span("scene.to_image");
        let picture = |c: Canvas| Some(Arc::new(RenderImage::new(vec![image::Frame::new(image::RgbaImage::from_raw(c.w as u32, c.h as u32, c.px)?)])));
        if let Some(old) = std::mem::replace(&mut self.over_frame, frame.over.and_then(picture)) {
            let _ = window.drop_image(old);
        }
        let img = picture(frame.field)?;
        if let Some((_, old)) = self.frame.replace((key, img.clone())) {
            let _ = window.drop_image(old);
        }
        Some(img)
    }

    /// What the controller highlights in the scene, if it is in use.
    pub(crate) fn pad_focus(&self, cx: &App) -> PadFocus {
        let nav = cx.global::<PadNav>();
        let Screen::Battle(b) = &self.screen else { return PadFocus::default() };
        PadFocus { card: b.hover.filter(|r| nav.is_focused(&card_key(*r))) }
    }

    /// Go to a phase (or end the turn) from the phase overlay, closing it.
    pub(crate) fn go_phase(&mut self, choice: PhaseChoice) {
        let action = self.battle_mut().and_then(|b| {
            b.phase_overlay = false;
            b.phase_choice_action(choice)
        });
        if let Some(a) = action {
            self.audio.play(Sfx::Button);
            if let Some(b) = self.battle_mut() {
                b.apply(a);
            }
        }
    }

    /// Make the scene's cards reachable by controller.
    pub(crate) fn register_scene_targets(&self, b: &Battle, cx: &App) {
        let (w, h) = self.view_size;
        for (r, rect) in Renderer::nav_points(w, h, &b.duel, b.hover, b.lifted()) {
            let bounds = Bounds::from_corners(point(px(rect[0]), px(rect[1])), point(px(rect[2]), px(rect[3])));
            // Left / right keep to a hand or a row of zones.
            let row = match (r.player, r.loc) {
                (0, duel_core::Location::Hand) => Some("hand-0"),
                (1, duel_core::Location::Hand) => Some("hand-1"),
                (0, duel_core::Location::Monster) => Some("monsters-0"),
                (1, duel_core::Location::Monster) => Some("monsters-1"),
                (0, duel_core::Location::SpellTrap) => Some("spells-0"),
                (1, duel_core::Location::SpellTrap) => Some("spells-1"),
                _ => None,
            };
            let target = Target::new(card_key(r));
            let target = if let Some(row) = row { target.row(row) } else { target };
            let target = target.on_focus(move |this, _, _| {
                if let Some(b) = this.battle_mut() {
                    b.set_hover(Some(r));
                }
            });
            nav::spot(target, bounds, cx, move |this, _, _| {
                if let Some(b) = this.battle_mut() {
                    b.click(Some(r));
                }
            });
        }
    }
}

/// The overlayer: effects that take the whole screen, over the panels but
/// under anything that asks or opens. The mouse goes through it.
pub(super) fn over_layer(over: Option<Arc<RenderImage>>) -> Option<Div> {
    over.map(|o| div().absolute().top_0().left_0().size_full().child(img(ImageSource::Render(o)).size_full()))
}

/// The scene's frame, taking the mouse: hover, click, and right-click
/// (cancel what is open, else the phase overlay).
pub(super) fn scene_layer(scene: Option<Arc<RenderImage>>, cx: &mut Context<AppView>) -> Stateful<Div> {
    div()
        .id("scene")
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .children(scene.map(|s| img(ImageSource::Render(s)).size_full()))
        .on_mouse_move(cx.listener(move |this, ev: &MouseMoveEvent, _, cx| {
            if cx.global::<PadNav>().gamepad() {
                return;
            }
            let (x, y) = (crate::scale::design(ev.position.x), crate::scale::design(ev.position.y));
            let (w, h) = this.view_size;
            let mut changed = false;
            if let Some(b) = this.battle_mut() {
                let hit = Renderer::pick(w, h, &b.duel, x, y, b.hover, b.lifted());
                changed |= b.set_hover(hit);
            }
            if changed {
                cx.notify();
            }
        }))
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |this, ev: &MouseDownEvent, _, cx| {
                let (x, y) = (crate::scale::design(ev.position.x), crate::scale::design(ev.position.y));
                let (w, h) = this.view_size;
                if let Some(b) = this.battle_mut() {
                    let hit = Renderer::pick(w, h, &b.duel, x, y, b.hover, b.lifted());
                    b.click(hit);
                    cx.notify();
                }
            }),
        )
        .on_mouse_down(
            MouseButton::Right,
            cx.listener(|this, _, _, cx| {
                let Some(b) = this.battle_mut() else { return };
                // A menu, a pick, a pile or the surrender question: cancel
                // it. With none open, the phase overlay.
                if b.menu.is_some() || b.selection.is_some() || b.viewer.is_some() || b.confirm_surrender {
                    b.cancel();
                } else {
                    this.toggle_phase_overlay(cx);
                }
                cx.notify();
            }),
        )
}
