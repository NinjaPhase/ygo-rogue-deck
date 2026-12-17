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
    let panel = div()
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
        .child(body);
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
        .child(panel)
}
