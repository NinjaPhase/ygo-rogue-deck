//! Controller navigation: which input is in use (mouse or gamepad), the
//! elements a controller can reach this frame, the highlighted one, and how
//! a direction moves the highlight between them.
//!
//! Views register reachable elements while rendering (`button`, `tile`,
//! `spot`); an invisible canvas child records each one's bounds when the
//! frame is laid out. Controller input then acts on the last frame drawn.
//! In mouse mode nothing is highlighted and elements behave as usual.

use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::rc::Rc;
use duel_core::plat::time::{Duration, Instant};

use gpui_kit::base::{h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use crate::scale::px;

use crate::app::AppView;
use crate::widgets::cy::{self, Btn, Kind};
use crate::gamepad::{Dir, PadButton};
use crate::theme;
use crate::files::img;

/// Pixels the mouse must travel to take over from the controller.
const MOUSE_SLOP: f32 = 4.0;
pub const RIBBON_H: f32 = 40.0;
/// How long the hover/highlight takes to light up or fade.
const HOT_TIME: Duration = Duration::from_millis(140);
/// A menu entry's size.
pub const MENU_W: f32 = 320.0;
pub const MENU_H: f32 = 46.0;

pub type Handler = Rc<dyn Fn(&mut AppView, &mut Window, &mut Context<AppView>)>;
/// What activating a `tile` does.
pub type Action = Box<dyn Fn(&mut AppView, &mut Window, &mut Context<AppView>)>;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum InputMode {
    #[default]
    Mouse,
    Gamepad,
}

/// One element the controller can reach.
#[derive(Clone)]
pub struct Entry {
    pub key: ElementId,
    /// Only the highest layer on screen is reachable (modals, menus).
    pub layer: u8,
    pub bounds: Rc<Cell<Option<Bounds<Pixels>>>>,
    pub activate: Option<Handler>,
    pub focus: Option<Handler>,
    /// The scroll area holding it, to bring it into view.
    pub scroll: Option<ScrollHandle>,
    /// Highlighted first when nothing (reachable) is: the highest wins.
    pub default: u8,
    /// Elements in the same column of a layout (e.g. the trunk's grid):
    /// moving sideways into another group keeps the height.
    pub group: Option<&'static str>,
    /// Elements in one row (e.g. a hand of cards): left and right stay in
    /// the row, leaving it only past its end.
    pub row: Option<&'static str>,
}

#[derive(Default)]
pub struct PadNav {
    pub mode: InputMode,
    /// A controller is plugged in.
    pub connected: bool,
    /// It is a PlayStation controller (glyphs).
    pub sony: bool,
    /// The last controller-style input came from the keyboard.
    pub keyboard: bool,
    /// Show controller glyphs anyway (the "Controller Glyphs" setting).
    pub force_glyphs: bool,
    /// A duel is on screen: Escape stands in for Start (the pause menu)
    /// and Enter for Select (the sigil drawer), and their key caps say so.
    pub duel_keys: bool,
    pub focused: Option<ElementId>,
    /// Centre and layer of the highlight when last seen, to stay nearby
    /// when its element goes away.
    pub last_at: Option<(f32, f32, u8)>,
    /// Where the mouse was when the controller took over.
    anchor: Option<Point<Pixels>>,
    /// Elements registered by the last render.
    entries: RefCell<Vec<Entry>>,
    /// Where the highlight was before it went up to a menu or modal, most
    /// recent last: it goes back there when that closes.
    pub returns: Vec<(ElementId, (f32, f32, u8))>,
    /// The element last highlighted in each column group.
    pub group_last: HashMap<&'static str, ElementId>,
    /// Items under the mouse.
    hovered: RefCell<HashSet<ElementId>>,
    /// How many times the mouse has moved onto an item.
    hover_enters: Cell<u32>,
    /// Each item's hover state and when it last changed (for the
    /// transition).
    hot: RefCell<HashMap<ElementId, (bool, Instant)>>,
    /// A transition is still running: draw another frame.
    pub animating: Cell<bool>,
}

impl Global for PadNav {}

impl PadNav {
    /// Whether hints show controller glyphs (else key caps): while a
    /// controller is what's in use, or always with the setting on.
    pub fn glyphs(&self) -> bool {
        self.force_glyphs || (self.connected && !self.keyboard)
    }

    pub fn gamepad(&self) -> bool {
        self.mode == InputMode::Gamepad
    }

    /// What the controller is on, or (in mouse mode) which time the mouse
    /// moved onto an item: it changes when the highlight moves.
    pub fn hot_key(&self) -> Option<String> {
        if self.gamepad() {
            self.focused.as_ref().map(ToString::to_string)
        } else {
            Some(format!("mouse:{}", self.hover_enters.get()))
        }
    }

    /// Whether `key` is highlighted now.
    pub fn is_focused(&self, key: &ElementId) -> bool {
        self.gamepad() && self.focused.as_ref() == Some(key)
    }

    /// Forget the last frame's elements (at the start of a render).
    pub fn begin_frame(&self) {
        self.entries.borrow_mut().clear();
        self.animating.set(false);
        let now = Instant::now();
        self.hot.borrow_mut().retain(|_, (on, at)| *on || now.duration_since(*at) < HOT_TIME);
    }

    /// Whether the mouse (in mouse mode) or the controller is on `key`.
    pub fn is_hot(&self, key: &ElementId) -> bool {
        if self.gamepad() {
            self.focused.as_ref() == Some(key)
        } else {
            self.hovered.borrow().contains(key)
        }
    }

    /// How far `key`'s highlight has come in: 0 = idle, 1 = fully
    /// highlighted, eased; it grows in over `HOT_TIME` and drops at once.
    pub fn hot_t(&self, key: &ElementId) -> f32 {
        let on = self.is_hot(key);
        let now = Instant::now();
        let dur = HOT_TIME.as_secs_f32();
        let mut hot = self.hot.borrow_mut();
        let progress = |(was, at): (bool, Instant)| {
            let k = (now.duration_since(at).as_secs_f32() / dur).min(1.0);
            if was { k } else { 1.0 - k }
        };
        let t = match hot.get(key).copied() {
            Some(state) if state.0 == on => progress(state),
            // Highlighted: grow in from wherever it got to.
            Some(state) if on => {
                let p = progress(state);
                hot.insert(key.clone(), (true, now - HOT_TIME.mul_f32(p)));
                p
            }
            // Left: drop at once, so only one item ever looks highlighted.
            Some(_) => {
                hot.insert(key.clone(), (false, now - HOT_TIME));
                0.0
            }
            // First seen: start where it is (no animation on screen entry).
            None => {
                hot.insert(key.clone(), (on, now - HOT_TIME));
                if on { 1.0 } else { 0.0 }
            }
        };
        if t > 0.0 && t < 1.0 {
            self.animating.set(true);
        }
        // Ease out.
        1.0 - (1.0 - t) * (1.0 - t)
    }

    fn set_hovered(&self, key: &ElementId, on: bool) {
        let mut h = self.hovered.borrow_mut();
        if on {
            // An item that went away under the mouse never heard it leave.
            h.clear();
            h.insert(key.clone());
            self.hover_enters.set(self.hover_enters.get() + 1);
        } else {
            h.remove(key);
        }
    }

    pub fn entries(&self) -> Vec<Entry> {
        self.entries.borrow().clone()
    }

    fn push(&self, e: Entry) {
        let mut v = self.entries.borrow_mut();
        // Keys are unique: the later registration wins.
        v.retain(|x| x.key != e.key);
        v.push(e);
    }

    pub fn entry(&self, key: &ElementId) -> Option<Entry> {
        self.entries.borrow().iter().find(|e| &e.key == key).cloned()
    }

    /// Switch to the controller. Returns whether the mode changed.
    pub fn use_gamepad(&mut self) -> bool {
        if self.gamepad() {
            return false;
        }
        self.mode = InputMode::Gamepad;
        self.anchor = None;
        true
    }

    /// Switch to the mouse, dropping the highlight.
    pub fn use_mouse(&mut self) -> bool {
        if !self.gamepad() {
            return false;
        }
        self.mode = InputMode::Mouse;
        self.focused = None;
        self.returns.clear();
        true
    }

    /// The mouse is at `pos`: whether it moved enough to take over.
    pub fn mouse_at(&mut self, pos: Point<Pixels>) -> bool {
        if !self.gamepad() {
            return false;
        }
        match self.anchor {
            None => {
                self.anchor = Some(pos);
                false
            }
            Some(a) => {
                let (dx, dy) = (f32::from(pos.x - a.x), f32::from(pos.y - a.y));
                dx.hypot(dy) > MOUSE_SLOP
            }
        }
    }
}

/// How a reachable element is registered.
pub struct Target {
    key: ElementId,
    layer: u8,
    default: u8,
    focus: Option<Handler>,
    scroll: Option<ScrollHandle>,
    group: Option<&'static str>,
    row: Option<&'static str>,
    /// The mouse moving onto it runs `focus` too.
    hover_focus: bool,
    /// The mouse only: the controller never highlights it.
    mouse_only: bool,
}

impl Target {
    pub fn new(key: impl Into<ElementId>) -> Self {
        Self {
            key: key.into(),
            layer: 0,
            default: 0,
            focus: None,
            scroll: None,
            group: None,
            row: None,
            hover_focus: false,
            mouse_only: false,
        }
    }

    /// Reachable by the mouse only: the controller's highlight never lands
    /// on it (a Cancel that B already does).
    pub fn mouse_only(mut self) -> Self {
        self.mouse_only = true;
        self
    }

    /// Run `on_focus` when the mouse moves onto it as well, for a screen
    /// that describes what is highlighted (`item`, `item_kind`, `tile`).
    /// Moving off keeps the last one described.
    pub fn focus_on_hover(mut self) -> Self {
        self.hover_focus = true;
        self
    }

    /// What the mouse moving onto it runs (`focus_on_hover`).
    fn on_enter(&self) -> Option<Handler> {
        self.focus.clone().filter(|_| self.hover_focus)
    }

    /// Put it in a row (see `Entry::row`).
    pub fn row(mut self, row: &'static str) -> Self {
        self.row = Some(row);
        self
    }

    /// Put it in a column group (see `Entry::group`).
    pub fn group(mut self, group: &'static str) -> Self {
        self.group = Some(group);
        self
    }

    pub fn layer(mut self, layer: u8) -> Self {
        self.layer = layer;
        self
    }

    /// Highlight this first on its screen.
    pub fn primary(self) -> Self {
        self.primary_if(true)
    }

    pub fn primary_if(self, yes: bool) -> Self {
        self.priority(if yes { 1 } else { 0 })
    }

    /// Like `primary`, winning over lower priorities.
    pub fn priority(mut self, p: u8) -> Self {
        self.default = self.default.max(p);
        self
    }

    /// Run when the controller highlights it.
    pub fn on_focus(mut self, f: impl Fn(&mut AppView, &mut Window, &mut Context<AppView>) + 'static) -> Self {
        self.focus = Some(Rc::new(f));
        self
    }

    pub fn scroll(mut self, handle: &ScrollHandle) -> Self {
        self.scroll = Some(handle.clone());
        self
    }

    /// Register; returns whether it is highlighted and the cell its
    /// bounds go in.
    fn register(self, activate: Option<Handler>, cx: &App) -> (bool, Rc<Cell<Option<Bounds<Pixels>>>>) {
        let nav = cx.global::<PadNav>();
        let bounds = Rc::new(Cell::new(None));
        let focused = nav.is_focused(&self.key);
        if self.mouse_only {
            return (false, bounds);
        }
        nav.push(Entry {
            key: self.key,
            layer: self.layer,
            bounds: bounds.clone(),
            activate,
            focus: self.focus,
            scroll: self.scroll,
            default: self.default,
            group: self.group,
            row: self.row,
        });
        (focused, bounds)
    }
}

/// An invisible child filling its parent that records the parent's bounds.
fn probe(cell: Rc<Cell<Option<Bounds<Pixels>>>>) -> impl IntoElement {
    canvas(move |b, _, _| cell.set(Some(b)), |_, _, _, _| {})
        .absolute()
        .top_0()
        .left_0()
        .size_full()
}

/// `on`, with the press sound first (a click or the controller's A).
fn clicky(on: impl Fn(&mut AppView, &mut Window, &mut Context<AppView>) + 'static) -> Handler {
    Rc::new(move |this: &mut AppView, window: &mut Window, cx: &mut Context<AppView>| {
        this.audio.play(crate::sound::Sfx::Button);
        on(this, window, cx)
    })
}

fn listener(
    h: &Handler,
    cx: &mut Context<AppView>,
) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static {
    let h = h.clone();
    cx.listener(move |this, _: &ClickEvent, window, cx| {
        h(this, window, cx);
        cx.notify();
    })
}

/// A button the mouse clicks and the controller reaches. `on` runs on
/// either (and the view redraws). Disabled buttons can't be reached.
/// Returns the wrapper: put sizing (`w_full`, `flex_1`) on it and on the
/// button.
pub fn button(
    target: Target,
    button: Btn,
    disabled: bool,
    cx: &mut Context<AppView>,
    on: impl Fn(&mut AppView, &mut Window, &mut Context<AppView>) + 'static,
) -> Div {
    if disabled {
        return div().relative().child(button.build(0.0, false, true));
    }
    let h = clicky(on);
    let key = target.key.clone();
    let (_, bounds) = target.register(Some(h.clone()), cx);
    let nav = cx.global::<PadNav>();
    let (t, lit) = (nav.hot_t(&key), nav.gamepad());
    let hover_key = key.clone();
    let button = button.build(t, lit, false).on_click(listener(&h, cx)).on_hover(move |on: &bool, window, cx| {
        cx.global::<PadNav>().set_hovered(&hover_key, *on);
        window.refresh();
    });
    div().relative().child(button).child(probe(bounds)).children((lit && t > 0.0).then(|| cursor(t)))
}

/// The controller's "▶" left of a highlighted button or menu entry.
fn cursor(t: f32) -> Div {
    div()
        .absolute()
        .left(px(-24.0))
        .top_0()
        .bottom_0()
        .flex()
        .items_center()
        .opacity(t)
        .text_size(px(14.0))
        .text_color(theme::cy())
        .child("▶")
}

/// A clickable box (card, pack, option) the controller reaches. With no
/// `on` it can still be highlighted (to show its details) but does nothing.
pub fn tile(
    target: Target,
    el: Stateful<Div>,
    cx: &mut Context<AppView>,
    on: Option<Action>,
) -> Stateful<Div> {
    tile_lit(target, el, cx, on, theme::cy())
}

/// A [`tile`] highlighted in `accent` (not the lead colour).
pub fn tile_lit(
    target: Target,
    el: Stateful<Div>,
    cx: &mut Context<AppView>,
    on: Option<Action>,
    accent: Hsla,
) -> Stateful<Div> {
    let h: Option<Handler> = on.map(|on| clicky(move |this, window, cx| on(this, window, cx)));
    let el = match &h {
        Some(h) => el.on_click(listener(h, cx)),
        None => el,
    };
    let key = target.key.clone();
    // `focus_on_hover`: the mouse describes it too (this sets `el`'s hover
    // listener: don't give it one of its own as well).
    let el = match target.on_enter() {
        Some(f) => el.on_hover(cx.listener(move |this, on: &bool, window, cx| {
            if *on {
                f(this, window, cx);
                cx.notify();
            }
        })),
        None => el,
    };
    let (_, bounds) = target.register(h, cx);
    // The controller's highlight grows in; the mouse's shows at once.
    let t = cx.global::<PadNav>().hot_t(&key);
    let group = SharedString::from(format!("tile:{key}"));
    let glow = div()
        .absolute()
        .top(px(-3.0))
        .bottom(px(-3.0))
        .left(px(-3.0))
        .right(px(-3.0))
        .border_2()
        .border_color(theme::mix(transparent_black(), accent, t))
        .bg(theme::mix(transparent_black(), accent.opacity(0.14), t))
        .group_hover(group.clone(), |s| s.border_color(accent).bg(accent.opacity(0.14)))
        .when(t > 0.0, |d| d.child(cy::brackets(accent.opacity(t), 6.0)));
    el.relative().group(group).child(probe(bounds)).child(glow)
}

/// A box that draws its own highlight (`el`, built with `hot_t` of its
/// key): the mouse clicks it and, when `reach`, the controller reaches it.
/// `on_enter` runs when the mouse moves onto it.
pub fn custom(
    target: Target,
    reach: bool,
    el: Stateful<Div>,
    cx: &mut Context<AppView>,
    on: Option<Action>,
    on_enter: Option<Action>,
) -> Stateful<Div> {
    let h: Option<Handler> = on.map(|on| clicky(move |this, window, cx| on(this, window, cx)));
    let key = target.key.clone();
    let el = match &h {
        Some(h) => el.on_click(listener(h, cx)),
        None => el,
    };
    let el = el.on_hover(cx.listener(move |this, on: &bool, window, cx| {
        cx.global::<PadNav>().set_hovered(&key, *on);
        if *on && let Some(f) = &on_enter {
            f(this, window, cx);
        }
        window.refresh();
    }));
    if !reach {
        return el;
    }
    let (_, bounds) = target.register(h, cx);
    el.relative().child(probe(bounds))
}

/// A panel-styled item of a fixed size (menu entry, save slot, option)
/// the mouse clicks and the controller reaches: a chamfered plate that
/// lights up when the controller highlights it (the mouse brightens its
/// edge), growing a little with a short transition; the layout around it
/// doesn't move. Disabled items are hatched dim and can't be reached.
pub fn item(
    target: Target,
    w: f32,
    h: f32,
    content: impl IntoElement,
    disabled: bool,
    cx: &mut Context<AppView>,
    on: impl Fn(&mut AppView, &mut Window, &mut Context<AppView>) + 'static,
) -> Stateful<Div> {
    item_kind(target, Kind::Normal, w, h, content, disabled, cx, on)
}

/// An `item` of a given `kind` (a primary entry has a magenta edge).
#[allow(clippy::too_many_arguments)]
pub fn item_kind(
    target: Target,
    kind: Kind,
    w: f32,
    h: f32,
    content: impl IntoElement,
    disabled: bool,
    cx: &mut Context<AppView>,
    on: impl Fn(&mut AppView, &mut Window, &mut Context<AppView>) + 'static,
) -> Stateful<Div> {
    let key = target.key.clone();
    // Enters (rises and fades in) after a screen change, after the one before.
    let (shown, below) = theme::entrance();
    let slot = div().id(key.clone()).relative().flex_none().w(px(w)).h(px(h)).top(px(below)).opacity(shown);
    if disabled {
        let (paint, text) = cy::look(kind, 0.0, false, true);
        return slot.child(div().absolute().inset_0().text_color(text).child(cy::plate(cy::CUT, paint)).child(content));
    }
    let h_ = clicky(on);
    let enter = target.on_enter();
    let (_, bounds) = target.register(Some(h_.clone()), cx);
    let nav = cx.global::<PadNav>();
    let (t, lit) = (nav.hot_t(&key), nav.gamepad());
    // Only entries light up solid; a big tile keeps its content readable.
    let big = h > 80.0;
    let (paint, text) = cy::look(kind, t, lit && !big, false);
    let hover_key = key.clone();
    slot.cursor_pointer()
        .on_hover(cx.listener(move |this, on: &bool, window, cx| {
            cx.global::<PadNav>().set_hovered(&hover_key, *on);
            if *on && let Some(f) = &enter {
                f(this, window, cx);
                cx.notify();
            }
            window.refresh();
        }))
        .on_click(listener(&h_, cx))
        .child(probe(bounds))
        .child(
            div()
                .absolute()
                .inset_0()
                .text_color(text)
                .when(big && t > 0.0, |d| {
                    d.shadow(vec![BoxShadow {
                        color: theme::cya(0.35 * t),
                        offset: point(px(0.0), px(0.0)),
                        blur_radius: px(26.0),
                        spread_radius: px(0.0),
                        inset: false,
                    }])
                })
                .child(cy::plate(cy::CUT, paint))
                .child(content)
                .when(t > 0.0, |d| d.child(cy::brackets(theme::cy().opacity(t), 6.0))),
        )
        .children((lit && t > 0.0).then(|| cursor(t)))
}

/// A menu entry: a label in an `item`.
pub fn menu_item(
    target: Target,
    label: impl Into<SharedString>,
    disabled: bool,
    cx: &mut Context<AppView>,
    on: impl Fn(&mut AppView, &mut Window, &mut Context<AppView>) + 'static,
) -> Stateful<Div> {
    let label: SharedString = label.into();
    let content = h_flex()
        .size_full()
        .px_5()
        .items_center()
        .font_family(theme::DISPLAY)
        .font_weight(FontWeight::BOLD)
        .text_size(px(16.0))
        .child(SharedString::from(label.to_uppercase()));
    item(target, MENU_W, MENU_H, content, disabled, cx, on)
}

/// A big menu entry: an icon, a label and a line under it.
pub fn menu_entry(
    target: Target,
    icon: &'static str,
    label: impl Into<SharedString>,
    sub: impl Into<SharedString>,
    disabled: bool,
    cx: &mut Context<AppView>,
    on: impl Fn(&mut AppView, &mut Window, &mut Context<AppView>) + 'static,
) -> Stateful<Div> {
    let kind = if target.default > 0 { Kind::Primary } else { Kind::Normal };
    let key = target.key.clone();
    let t = if disabled { 0.0 } else { cx.global::<PadNav>().hot_t(&key) };
    let lit = cx.global::<PadNav>().gamepad() && !disabled;
    let dark = theme::c(theme::ON_LIT);
    let lt = if lit { t } else { 0.0 };
    let label: SharedString = label.into();
    let content = h_flex()
        .size_full()
        .px_4()
        .gap_3()
        .items_center()
        .child(
            div()
                .flex_none()
                .size(px(38.0))
                .flex()
                .items_center()
                .justify_center()
                .text_color(theme::mix(theme::cy(), dark, lt))
                .child(cy::ico(icon, 22.0)),
        )
        .child(
            v_flex()
                .child(
                    div()
                        .font_family(theme::DISPLAY)
                        .font_weight(FontWeight::BOLD)
                        .text_size(px(17.0))
                        .child(SharedString::from(label.to_uppercase())),
                )
                .child(
                    div()
                        .font_family(theme::MONO)
                        .text_size(px(13.0))
                        .text_color(theme::mix(theme::muted(), dark.opacity(0.75), lt))
                        .child(sub.into()),
                ),
        );
    item_kind(target, kind, MENU_W + 100.0, 62.0, content, disabled, cx, on)
}

/// A dimmed backdrop over the whole screen with a panel `MENU_TOP` from the
/// top: a title, a line of text and the given items.
pub fn modal(title: impl Into<SharedString>, text: impl Into<SharedString>, items: Vec<Stateful<Div>>) -> Div {
    let title: SharedString = title.into();
    div()
        .absolute()
        .inset_0()
        .bg(theme::dimmer())
        .occlude()
        .child(
            v_flex()
                .absolute()
                .top(px(theme::MENU_TOP))
                .left(px(theme::MENU_LEFT))
                .w(px(MENU_W + 64.0))
                .p_6()
                .gap_3()
                .text_color(theme::fg())
                .child(cy::plate(cy::CUT, cy::Paint::panel()))
                .child(cy::kicker("Confirm"))
                .child(cy::title(title, 22.0))
                .child(div().text_sm().font_family(theme::MONO).text_color(theme::muted()).child(text.into()))
                .child(div().h_2())
                .children(items),
        )
}

/// `modal`'s box at a fixed `w` x `h`, centred in the window: the same
/// size whatever its text says, its choices at the bottom.
pub fn modal_centred(title: impl Into<SharedString>, text: impl Into<SharedString>, items: Vec<Stateful<Div>>, w: f32, h: f32) -> Div {
    let title: SharedString = title.into();
    div()
        .absolute()
        .inset_0()
        .bg(theme::dimmer())
        .occlude()
        .flex()
        .items_center()
        .justify_center()
        .child(
            v_flex()
                .relative()
                .w(px(w))
                .h(px(h))
                .p_6()
                .gap_3()
                .text_color(theme::fg())
                .child(cy::plate(cy::CUT, cy::Paint::panel()))
                .child(cy::kicker("Confirm"))
                .child(cy::title(title, 22.0))
                .child(div().text_sm().font_family(theme::MONO).text_color(theme::muted()).child(text.into()))
                .child(div().flex_1())
                .children(items),
        )
}

/// A reachable spot with no element of its own (drawn in the 3D scene).
pub fn spot(
    target: Target,
    bounds: Bounds<Pixels>,
    cx: &App,
    on: impl Fn(&mut AppView, &mut Window, &mut Context<AppView>) + 'static,
) {
    let (_, cell) = target.register(Some(Rc::new(on)), cx);
    cell.set(Some(bounds));
}

fn center(b: &Bounds<Pixels>) -> (f32, f32) {
    let c = b.center();
    (f32::from(c.x), f32::from(c.y))
}

/// The entries reachable now: laid out, in the highest layer.
pub fn reachable(entries: &[Entry]) -> Vec<&Entry> {
    let top = entries.iter().filter(|e| e.bounds.get().is_some()).map(|e| e.layer).max();
    entries
        .iter()
        .filter(|e| e.bounds.get().is_some() && Some(e.layer) == top)
        .collect()
}

/// The element to highlight when `focused` is not reachable: the layer's
/// default; else the one nearest `near` (where the highlight last was, if
/// in the same layer); else the first. `None` if `focused` is fine.
pub fn fallback(entries: &[Entry], focused: Option<&ElementId>, near: Option<(f32, f32, u8)>) -> Option<ElementId> {
    let r = reachable(entries);
    if focused.is_some_and(|f| r.iter().any(|e| &e.key == f)) {
        return None;
    }
    let best_default = r.iter().map(|e| e.default).max().unwrap_or(0);
    if best_default > 0 {
        return r.iter().find(|e| e.default == best_default).map(|e| e.key.clone());
    }
    let nearest = near.filter(|n| r.first().is_some_and(|e| e.layer == n.2)).and_then(|(x, y, _)| {
        r.iter()
            .filter_map(|e| {
                let (ex, ey) = center(&e.bounds.get()?);
                Some(((ex - x).hypot(ey - y), e))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, e)| e)
    });
    nearest.or(r.first()).map(|e| e.key.clone())
}

/// Where the highlight should go when `focused` is not reachable: back to
/// where it was before it went up to the menu or modal that closed (popping
/// `returns`; nearest to that spot if the element itself went away), else
/// `fallback`. `None` if `focused` is fine.
pub fn recover(
    entries: &[Entry],
    focused: Option<&ElementId>,
    near: Option<(f32, f32, u8)>,
    returns: &mut Vec<(ElementId, (f32, f32, u8))>,
) -> Option<ElementId> {
    let r = reachable(entries);
    if focused.is_some_and(|f| r.iter().any(|e| &e.key == f)) {
        return None;
    }
    let top = r.first().map(|e| e.layer);
    while let (Some((key, at)), Some(top)) = (returns.last().cloned(), top) {
        if at.2 < top {
            // Still in a menu above it.
            break;
        }
        returns.pop();
        if at.2 > top {
            continue;
        }
        if r.iter().any(|e| e.key == key) {
            return Some(key);
        }
        return fallback(entries, None, Some(at));
    }
    fallback(entries, focused, near)
}

/// Centre and layer of `key` this frame.
pub fn locate(entries: &[Entry], key: &ElementId) -> Option<(f32, f32, u8)> {
    let e = entries.iter().find(|e| &e.key == key)?;
    let (x, y) = center(&e.bounds.get()?);
    Some((x, y, e.layer))
}

/// The element `dir` of `from`: nearest along the direction, with sideways
/// distance counting double.
pub fn step(entries: &[Entry], from: &ElementId, dir: Dir) -> Option<ElementId> {
    let r = reachable(entries);
    let from_entry = r.iter().find(|e| &e.key == from)?;
    let origin = from_entry.bounds.get()?;
    let (ox, oy) = center(&origin);
    let (ux, uy) = match dir {
        Dir::Up => (0.0, -1.0),
        Dir::Down => (0.0, 1.0),
        Dir::Left => (-1.0, 0.0),
        Dir::Right => (1.0, 0.0),
    };
    let ahead = |e: &&&Entry| {
        e.key != *from
            && e.bounds.get().is_some_and(|b| {
                let (x, y) = center(&b);
                (x - ox) * ux + (y - oy) * uy > 1.0
            })
    };
    // Sideways along a row: the next one in it, whatever is nearer.
    if matches!(dir, Dir::Left | Dir::Right)
        && let Some(row) = from_entry.row
        && let Some(next) = r
            .iter()
            .filter(ahead)
            .filter(|e| e.row == Some(row))
            .filter_map(|e| Some((((center(&e.bounds.get()?).0) - ox).abs(), e)))
            .min_by(|a, b| a.0.total_cmp(&b.0))
    {
        return Some(next.1.key.clone());
    }
    let nearest = |only_rowless: bool| {
        r.iter()
            .filter(ahead)
            .filter(|e| !only_rowless || e.row.is_none())
            .filter_map(|e| {
                let (x, y) = center(&e.bounds.get()?);
                let (dx, dy) = (x - ox, y - oy);
                let along = dx * ux + dy * uy;
                let side = (dx * uy - dy * ux).abs();
                Some((along + 2.0 * side, e))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, e)| *e)
    };
    // Off a row's end sideways: what lies beside it (not into the row
    // below or above), if anything does.
    let off_row = from_entry.row.is_some() && matches!(dir, Dir::Left | Dir::Right);
    let best = off_row.then(|| nearest(true)).flatten().or_else(|| nearest(false))?;
    // Sideways into another column group: the one at the same height.
    let horizontal = matches!(dir, Dir::Left | Dir::Right);
    if horizontal && best.group.is_some() && best.group != from_entry.group {
        return r
            .iter()
            .filter(ahead)
            .filter(|e| e.group == best.group)
            .filter_map(|e| {
                let (x, y) = center(&e.bounds.get()?);
                Some((((y - oy).abs() / 4.0).round(), (x - ox).abs(), e))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)))
            .map(|(_, _, e)| e.key.clone());
    }
    Some(best.key.clone())
}

/// `step`, but moving into another column group goes back to the element
/// last highlighted there (`memory`), if it is still on screen.
pub fn step_remembering(
    entries: &[Entry],
    from: &ElementId,
    dir: Dir,
    memory: &HashMap<&'static str, ElementId>,
) -> Option<ElementId> {
    let next = step(entries, from, dir)?;
    let group_of = |k: &ElementId| entries.iter().find(|e| &e.key == k).and_then(|e| e.group);
    if let Some(g) = group_of(&next)
        && group_of(from) != Some(g)
        && let Some(back) = memory.get(g)
        && reachable(entries).iter().any(|e| &e.key == back)
    {
        return Some(back.clone());
    }
    Some(next)
}

/// Where a jump to one of `groups` lands (LB / RB on the trunk screen): the
/// first group, in order, with anything reachable; there the element last
/// highlighted (`memory`) if still on screen, else the group's top-left one.
pub fn group_target(entries: &[Entry], groups: &[&str], memory: &HashMap<&'static str, ElementId>) -> Option<ElementId> {
    let r = reachable(entries);
    groups.iter().find_map(|&g| {
        if let Some(back) = memory.get(g)
            && r.iter().any(|e| &e.key == back && e.group == Some(g))
        {
            return Some(back.clone());
        }
        r.iter()
            .filter(|e| e.group == Some(g))
            .filter_map(|e| {
                let (x, y) = center(&e.bounds.get()?);
                Some((y, x, e))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)))
            .map(|(_, _, e)| e.key.clone())
    })
}

/// Scroll `e`'s scroll area so `e` is in view.
pub fn scroll_into_view(e: &Entry) {
    let (Some(handle), Some(b)) = (&e.scroll, e.bounds.get()) else { return };
    let view = handle.bounds();
    let mut off = handle.offset();
    const MARGIN: f32 = 8.0;
    if b.top() < view.top() {
        off.y += view.top() - b.top() + px(MARGIN);
    } else if b.bottom() > view.bottom() {
        off.y -= b.bottom() - view.bottom() + px(MARGIN);
    } else {
        return;
    }
    off.y = off.y.min(px(0.0));
    handle.set_offset(off);
}

/// The key standing in for a controller button (`duel`: Start and Select
/// swap keys, see [`PadNav::duel_keys`]).
fn key_name(b: PadButton, duel: bool) -> &'static str {
    match b {
        PadButton::Start if duel => "Esc",
        PadButton::Select if duel => "Enter",
        PadButton::A => "Z",
        PadButton::B => "X",
        PadButton::X => "A",
        PadButton::Y => "S",
        PadButton::Start => "Enter",
        PadButton::Select => "Esc",
        PadButton::Dpad => "Arrows",
        PadButton::Lb => "Q",
        PadButton::Rb => "W",
        PadButton::Lt => "1",
        PadButton::Rt => "2",
    }
}

/// A key cap, for the ribbon in keyboard mode.
fn key_cap(text: &'static str) -> Div {
    div()
        .flex_none()
        .min_w(px(26.0))
        .h(px(24.0))
        .px_2()
        .flex()
        .items_center()
        .justify_center()
        .border_1()
        .border_color(theme::cya(0.6))
        .bg(theme::cya(0.12))
        .font_family(theme::MONO)
        .text_xs()
        .child(text)
}

/// A ribbon glyph's side.
const RIBBON_GLYPH: f32 = 22.0;

/// A button's glyph as the ribbon shows it: a little smaller, with a soft
/// cyan glow round it (the mockup's `drop-shadow`); a key cap glows too.
fn ribbon_glyph(dir: &Path, keyboard: bool, duel: bool, b: PadButton) -> Div {
    let glow = crate::widgets::cy::halo(theme::cya(0.6), 4.0);
    if keyboard {
        key_cap(key_name(b, duel)).shadow(glow)
    } else {
        div()
            .flex_none()
            .size(px(RIBBON_GLYPH))
            .rounded_full()
            .shadow(glow)
            .child(img(dir.join(b.glyph())).size(px(RIBBON_GLYPH)))
    }
}

/// The controls ribbon, as the mockup's: `[glyph] LABEL` for each control
/// (key caps when the keyboard stands in for the controller), the labels
/// uppercase, spaced and dim, over a dark fade with a faint cyan line.
pub fn ribbon(glyph_dir: &Path, sony: bool, keyboard: bool, duel: bool, items: &[(PadButton, &'static str)]) -> Div {
    let dir = glyph_dir.join(if sony { "ps" } else { "xbox" });
    h_flex()
        .w_full()
        .h(px(RIBBON_H))
        .flex_none()
        .px(px(32.0))
        .gap(px(24.0))
        .items_center()
        .justify_end()
        .bg(linear_gradient(180.0, linear_color_stop(theme::ca(theme::BG, 0.55), 0.0), linear_color_stop(theme::ca(theme::BG, 0.96), 0.6)))
        .border_t_1()
        .border_color(theme::cya(0.2))
        .font_family(theme::MONO)
        .font_weight(FontWeight::BOLD)
        .text_color(theme::muted().opacity(0.92))
        .children(items.iter().map(|&(b, label)| {
            h_flex()
                .gap(px(8.0))
                .items_center()
                .child(ribbon_glyph(&dir, keyboard, duel, b))
                .child(crate::widgets::cy::spaced(&label.to_uppercase(), 14.0, 0.12))
        }))
}

/// A button's glyph from `dir` (a pad's glyph folder), or its key cap when
/// the keyboard stands in for the controller.
pub fn button_glyph(dir: &Path, keyboard: bool, b: PadButton) -> AnyElement {
    glyph_for(dir, keyboard, false, b)
}

/// [`button_glyph`], with the duel's keys if `duel`.
fn glyph_for(dir: &Path, keyboard: bool, duel: bool, b: PadButton) -> AnyElement {
    if keyboard {
        key_cap(key_name(b, duel)).into_any_element()
    } else {
        img(dir.join(b.glyph())).size(px(26.0)).flex_none().into_any_element()
    }
}

/// `b`'s glyph as the ribbon shows it now: the connected pad's, or a key cap.
pub fn glyph(glyph_dir: &Path, nav: &PadNav, b: PadButton) -> AnyElement {
    let keyboard = !nav.glyphs();
    glyph_for(&glyph_dir.join(if nav.sony { "ps" } else { "xbox" }), keyboard, nav.duel_keys, b)
}

#[cfg(test)]
mod tests {
    // Not `super::*`: gpui's `test` macro would shadow the built-in one.
    use std::cell::Cell;
    use std::rc::Rc;

    use gpui_kit::{Bounds, ElementId, point, px, size};

    use super::{Entry, fallback, recover, step};
    use crate::gamepad::Dir;

    fn entry(key: &'static str, x: f32, y: f32, layer: u8) -> Entry {
        Entry {
            key: key.into(),
            layer,
            bounds: Rc::new(Cell::new(Some(Bounds::new(point(px(x), px(y)), size(px(20.0), px(20.0)))))),
            activate: None,
            focus: None,
            scroll: None,
            default: 0,
            group: None,
            row: None,
        }
    }

    #[test]
    fn sideways_stays_in_a_row_until_its_end() {
        // A fanned hand (h0..h2, the middle one raised) under a field zone
        // (f) nearer to h1 than h0 is.
        let mut v = vec![entry("h0", 0.0, 100.0, 0), entry("h1", 40.0, 90.0, 0), entry("h2", 80.0, 100.0, 0), entry("f", 20.0, 70.0, 0)];
        for e in v.iter_mut().take(3) {
            e.row = Some("hand");
        }
        let at = |k: &'static str, d| step(&v, &ElementId::from(k), d);
        assert_eq!(at("h1", Dir::Left), Some("h0".into()));
        assert_eq!(at("h0", Dir::Right), Some("h1".into()));
        // Past the end: the nearest thing that way, as usual.
        assert_eq!(at("h2", Dir::Right), None);
        // ... preferring what is outside the rows (g, beside the first row,
        // over r1 in the row under it).
        let mut v = vec![entry("a0", 100.0, 0.0, 0), entry("a1", 140.0, 0.0, 0), entry("r1", 60.0, 30.0, 0), entry("g", 40.0, 0.0, 0)];
        v[0].row = Some("a");
        v[1].row = Some("a");
        v[2].row = Some("b");
        assert_eq!(step(&v, &ElementId::from("a0"), Dir::Left), Some("g".into()));
        assert_eq!(at("h0", Dir::Up), Some("f".into()));
    }

    #[test]
    fn sideways_into_a_group_keeps_the_height() {
        // Trunk column (x 0) and deck column (x 300, rows every 30px). The
        // plain nearest pick from the low trunk card would be the deck's top
        // row; the group rule keeps the height.
        let mut v = vec![entry("t0", 0.0, 0.0, 0), entry("t1", 0.0, 200.0, 0)];
        for (i, y) in [0.0, 30.0, 60.0, 90.0, 120.0, 150.0, 180.0, 210.0].iter().enumerate() {
            let mut e = entry(["d0", "d1", "d2", "d3", "d4", "d5", "d6", "d7"][i], 300.0, *y, 0);
            e.group = Some("deck");
            v.push(e);
        }
        v[0].group = Some("trunk");
        v[1].group = Some("trunk");
        assert_eq!(step(&v, &id("t1"), Dir::Right), Some(id("d7")));
        assert_eq!(step(&v, &id("t0"), Dir::Right), Some(id("d0")));
        assert_eq!(step(&v, &id("d6"), Dir::Left), Some(id("t1")));

        // Going back into a group returns to where the highlight left it.
        let memory = std::collections::HashMap::from([("trunk", id("t0"))]);
        assert_eq!(super::step_remembering(&v, &id("d6"), Dir::Left, &memory), Some(id("t0")));
        // Not when moving within the group.
        assert_eq!(super::step_remembering(&v, &id("d6"), Dir::Down, &memory), Some(id("d7")));
    }

    #[test]
    fn group_jump_remembers_and_falls_back() {
        let mut v = Vec::new();
        for (k, g, x, y) in [("t1", "trunk", 30.0, 0.0), ("t0", "trunk", 0.0, 0.0), ("t2", "trunk", 0.0, 40.0), ("d0", "deck", 300.0, 0.0)] {
            let mut e = entry(k, x, y, 0);
            e.group = Some(g);
            v.push(e);
        }
        let none = std::collections::HashMap::new();
        // Nothing remembered: the top-left one.
        assert_eq!(super::group_target(&v, &["trunk"], &none), Some(id("t0")));
        let memory = std::collections::HashMap::from([("trunk", id("t2")), ("deck", id("gone"))]);
        assert_eq!(super::group_target(&v, &["trunk"], &memory), Some(id("t2")));
        // Remembered one gone: the top-left one.
        assert_eq!(super::group_target(&v, &["deck"], &memory), Some(id("d0")));
        // An empty group: the next one.
        assert_eq!(super::group_target(&v, &["extra", "deck"], &none), Some(id("d0")));
        assert_eq!(super::group_target(&v, &["extra"], &none), None);
    }

    #[test]
    fn closing_a_menu_returns_to_where_the_highlight_was() {
        let mut g = grid();
        let mut returns = vec![(id("e"), (60.0, 60.0, 0))];
        // The menu is still open: stay in it.
        g.push(entry("menu", 300.0, 300.0, 1));
        assert_eq!(recover(&g, Some(&id("menu")), None, &mut returns), None);
        assert_eq!(recover(&g, Some(&id("gone")), None, &mut returns), Some(id("menu")));
        assert_eq!(returns.len(), 1);
        // Closed: back to e (not the first element, a).
        g.pop();
        assert_eq!(recover(&g, Some(&id("menu")), None, &mut returns), Some(id("e")));
        assert!(returns.is_empty());
        // If e went away meanwhile, the one nearest to it.
        let mut returns = vec![(id("x"), (112.0, 58.0, 0))];
        assert_eq!(recover(&g, Some(&id("menu")), None, &mut returns), Some(id("f")));
    }

    fn id(s: &'static str) -> ElementId {
        s.into()
    }

    /// a b c
    /// d e f
    fn grid() -> Vec<Entry> {
        vec![
            entry("a", 0.0, 0.0, 0),
            entry("b", 50.0, 0.0, 0),
            entry("c", 100.0, 0.0, 0),
            entry("d", 0.0, 50.0, 0),
            entry("e", 50.0, 50.0, 0),
            entry("f", 100.0, 50.0, 0),
        ]
    }

    #[test]
    fn steps_through_a_grid() {
        let g = grid();
        assert_eq!(step(&g, &id("e"), Dir::Up), Some(id("b")));
        assert_eq!(step(&g, &id("e"), Dir::Left), Some(id("d")));
        assert_eq!(step(&g, &id("e"), Dir::Right), Some(id("f")));
        assert_eq!(step(&g, &id("b"), Dir::Down), Some(id("e")));
        assert_eq!(step(&g, &id("a"), Dir::Up), None);
        assert_eq!(step(&g, &id("c"), Dir::Right), None);
    }

    #[test]
    fn prefers_straight_over_diagonal() {
        // From a, right: b (straight, far) beats e (diagonal, near).
        let v = vec![entry("a", 0.0, 0.0, 0), entry("b", 120.0, 0.0, 0), entry("e", 50.0, 50.0, 0)];
        assert_eq!(step(&v, &id("a"), Dir::Right), Some(id("b")));
    }

    #[test]
    fn top_layer_only() {
        let mut g = grid();
        let mut m = entry("menu", 300.0, 300.0, 1);
        m.default = 1;
        g.push(m);
        g.push(entry("menu2", 300.0, 340.0, 1));
        assert_eq!(fallback(&g, Some(&id("e")), None), Some(id("menu")));
        assert_eq!(step(&g, &id("menu"), Dir::Down), Some(id("menu2")));
        assert_eq!(step(&g, &id("menu"), Dir::Left), None);
        assert_eq!(fallback(&g, Some(&id("menu2")), None), None);
    }

    #[test]
    fn fallback_prefers_default_then_nearest_then_first() {
        let mut g = grid();
        assert_eq!(fallback(&g, None, None), Some(id("a")));
        // Near where the highlight was (same layer only).
        assert_eq!(fallback(&g, Some(&id("gone")), Some((112.0, 58.0, 0))), Some(id("f")));
        assert_eq!(fallback(&g, Some(&id("gone")), Some((112.0, 58.0, 1))), Some(id("a")));
        g[4].default = 1;
        g[2].default = 2;
        assert_eq!(fallback(&g, Some(&id("gone")), Some((0.0, 0.0, 0))), Some(id("c")));
        // Not laid out yet: not reachable.
        g[2].bounds.set(None);
        assert_eq!(fallback(&g, None, None), Some(id("e")));
    }
}
