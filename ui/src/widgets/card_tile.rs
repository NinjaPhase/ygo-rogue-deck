//! Card pictures as tiles: the plain tile (shop, pack opening), the
//! trunk's small card with its copy badges, a deck card, and an empty deck
//! slot. See the mockup's `.mini`, `.dcard`, `.d-slot` and `.ex-slot`
//! (docs/design/ui-themes/themes/cyberse.css).


use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use crate::scale::px;

use crate::theme;
use crate::widgets::card_detail::CARD_RATIO;
use crate::widgets::cy;
use crate::files::img;

/// A card picture of width `w`, with an optional corner badge.
pub fn card_tile(
    id: impl Into<ElementId>,
    path: ImageSource,
    w: f32,
    badge: Option<String>,
    selected: bool,
    dim: bool,
) -> Stateful<Div> {
    let border = if selected { theme::cy() } else { hsla(0.0, 0.0, 1.0, 0.08) };
    div()
        .id(id)
        .relative()
        .flex_none()
        .w(px(w))
        .h(px(w * CARD_RATIO))
        .border_2()
        .border_color(border)
        .cursor_pointer()
        .opacity(if dim { 0.4 } else { 1.0 })
        .child(img(path).size_full().object_fit(ObjectFit::Contain))
        .children(badge.map(|b| {
            div()
                .absolute()
                .top(px(-4.0))
                .right(px(-4.0))
                .px_1()
                .bg(theme::cy())
                .font_family(theme::DISPLAY)
                .font_weight(FontWeight::BOLD)
                .text_size(px(10.0))
                .text_color(theme::c(theme::ON_LIT))
                .child(b)
        }))
}

/// A small count on a leaning plate (`×2`, the copies in the deck).
pub fn count_badge(text: impl Into<SharedString>, bg: Hsla, fg: Hsla) -> Div {
    div()
        .relative()
        .flex_none()
        .h(px(12.0))
        .px(px(5.0))
        .flex()
        .items_center()
        .child(cy::slant(3.0, cy::Paint { edge: bg.into(), body: bg.into() }))
        .child(
            div()
                .relative()
                .font_family(theme::DISPLAY)
                .font_weight(FontWeight::BOLD)
                .text_size(px(9.0))
                .line_height(px(12.0))
                .text_color(fg)
                .child(text.into()),
        )
}

/// A card picture filling its parent, outlined; highlighted by `t` (a
/// 2px lit edge and a glow).
fn picture(path: Option<ImageSource>, t: f32) -> Div {
    div()
        .size_full()
        .border_1()
        .border_color(theme::cya(0.25))
        .children(path.map(|p| img(p).size_full().object_fit(ObjectFit::Contain)))
        .when(t > 0.0, |d| d.border_2().border_color(theme::mix(theme::cya(0.25), theme::cy(), t)).shadow(cy::halo(theme::cya(0.75 * t), 20.0)))
}

/// A trunk card `w` wide: `left` copies still in the trunk (`×N` at its
/// top right), `in_deck` copies in the deck (a lime badge at its foot). A
/// ghost (none left) keeps its place, faded with a dashed edge, its badge
/// still bright. `dim`: can't go in the deck. Highlighted by `t`: it grows
/// a tenth, lit, with corner ticks. `path` `None`: the picture is left
/// out (a tile scrolled out of view, so its face isn't drawn yet).
pub fn mini_card(id: impl Into<ElementId>, path: Option<ImageSource>, w: f32, left: u32, in_deck: usize, dim: bool, t: f32) -> Stateful<Div> {
    let ghost = left == 0;
    let grow = 0.05 * w * t;
    let card = picture(path, t)
        .absolute()
        .left(px(-grow))
        .right(px(-grow))
        .top(px(-grow * CARD_RATIO))
        .bottom(px(-grow * CARD_RATIO))
        .when(ghost, |d| d.opacity(0.28).border_dashed().border_color(hsla(0.0, 0.0, 1.0, 0.5)))
        .when(dim && !ghost, |d| d.opacity(0.4));
    div()
        .id(id)
        .relative()
        .flex_none()
        .w(px(w))
        .h(px(w * CARD_RATIO))
        .cursor_pointer()
        .child(card)
        .when(t > 0.0, |d| d.child(cy::ticks(theme::cy().opacity(t), 10.0, [9.0, 8.0, 4.0, 8.0])))
        .when(left > 0, |d| {
            d.child(div().absolute().top(px(-5.0)).right(px(-4.0)).child(count_badge(format!("×{left}"), theme::cy(), theme::c(theme::ON_LIT))))
        })
        .when(in_deck > 0, |d| {
            d.child(
                div()
                    .absolute()
                    .bottom(px(3.0))
                    .left_0()
                    .right_0()
                    .flex()
                    .justify_center()
                    .child(count_badge(in_deck.to_string(), theme::c(theme::LIME), theme::c(0x0b1a00))),
            )
        })
}

/// A card in a deck grid, `w` wide; highlighted by `t`.
pub fn deck_card(id: impl Into<ElementId>, path: ImageSource, w: f32, t: f32) -> Stateful<Div> {
    div()
        .id(id)
        .relative()
        .flex_none()
        .w(px(w))
        .h(px(w * CARD_RATIO))
        .cursor_pointer()
        .child(picture(Some(path), t))
        .when(t > 0.0, |d| d.child(cy::ticks(theme::cy().opacity(t), 8.0, [4.0; 4])))
}

/// Which deck an empty slot belongs to.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SlotKind {
    /// Faint dashed cyan.
    Main,
    /// Dashed magenta over magenta hatching.
    Extra,
}

/// An empty card slot `w` wide.
pub fn card_slot(kind: SlotKind, w: f32) -> Div {
    let slot = div().relative().flex_none().w(px(w)).h(px(w * CARD_RATIO)).border_1().border_dashed();
    match kind {
        SlotKind::Main => slot.border_color(theme::cya(0.16)).bg(theme::cya(0.025)),
        SlotKind::Extra => slot.border_color(theme::mg().opacity(0.35)).child(hatch(theme::mg().opacity(0.06))),
    }
}

/// Stripes leaning `\`, 8px wide every 16px, filling the (relative) parent.
fn hatch(color: Hsla) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        move |b, _, window, _| {
            window.with_content_mask(Some(ContentMask { bounds: b }), |window| {
                let (x0, y0, w, h) = (b.origin.x, b.origin.y, crate::scale::design(b.size.width), crate::scale::design(b.size.height));
                let mut x = -h;
                while x < w {
                    let mut p = PathBuilder::fill();
                    p.move_to(point(x0 + px(x), y0));
                    p.line_to(point(x0 + px(x + 8.0), y0));
                    p.line_to(point(x0 + px(x + 8.0 + h), y0 + px(h)));
                    p.line_to(point(x0 + px(x + h), y0 + px(h)));
                    p.close();
                    if let Ok(path) = p.build() {
                        window.paint_path(path, color);
                    }
                    x += 16.0;
                }
            });
        },
    )
    .absolute()
    .inset_0()
}
