//! A modal's frame (the mockups' `.modal-dim` and a chamfered panel): the
//! screen dimmed and blurred out behind a panel of a fixed size, centred
//! above the controls ribbon. A click on the dim closes it.

use gpui_kit::*;
use crate::scale::px;

use crate::app::AppView;
use crate::theme;
use crate::widgets::cy;

/// `body` on a `w` × `h` panel, its corners cut `cut` deep, over a dim
/// filling the (relative) parent. `on_close` runs on a click (either
/// button) on the dim, outside the panel.
pub fn modal_shell(
    id: impl Into<ElementId>,
    w: f32,
    h: f32,
    cut: f32,
    body: impl IntoElement,
    cx: &mut Context<AppView>,
    on_close: impl Fn(&mut AppView, &mut Window, &mut Context<AppView>) + 'static,
) -> Stateful<Div> {
    modal_panels(id, vec![(w, h, body.into_any_element())], cut, cx, on_close)
}

/// Several panels side by side over one dim (each `w` × `h` with its
/// `body`, `PANEL_GAP` apart), as [`modal_shell`]'s one: a seeded duel's
/// set list beside its card search.
pub fn modal_panels(
    id: impl Into<ElementId>,
    panels: Vec<(f32, f32, AnyElement)>,
    cut: f32,
    cx: &mut Context<AppView>,
    on_close: impl Fn(&mut AppView, &mut Window, &mut Context<AppView>) + 'static,
) -> Stateful<Div> {
    let on_close = std::rc::Rc::new(on_close);
    let on_right = on_close.clone();
    let left = cx.listener(move |this, _: &MouseDownEvent, window, cx| {
        on_close(this, window, cx);
        cx.notify();
    });
    let right = cx.listener(move |this, _: &MouseDownEvent, window, cx| {
        on_right(this, window, cx);
        cx.notify();
    });
    let panels = panels.into_iter().map(|(w, h, body)| {
        div()
            .relative()
            .flex_none()
            .w(px(w))
            .h(px(h))
            .occlude()
            // Clicks on the panel stay on it.
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_mouse_down(MouseButton::Right, |_, _, cx| cx.stop_propagation())
            .shadow(cy::halo(hsla(0.0, 0.0, 0.0, 0.7), 50.0))
            .child(cy::plate(cut, cy::Paint::panel()))
            .child(body)
    });
    div()
        .id(id.into())
        .absolute()
        .inset_0()
        .flex()
        .items_center()
        .justify_center()
        .bg(theme::dimmer())
        .occlude()
        .on_mouse_down(MouseButton::Left, left)
        .on_mouse_down(MouseButton::Right, right)
        .gap(px(PANEL_GAP))
        .children(panels)
}

/// The space between [`modal_panels`]' panels.
pub const PANEL_GAP: f32 = 16.0;
