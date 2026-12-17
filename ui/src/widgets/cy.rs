//! Cyberse Link widgets: chamfered plates (corners cut top-left and
//! bottom-right) with a 1px lit edge, corner brackets, icon glyphs, chips,
//! tags, pips and the button. Colours come from `theme`, so they follow
//! Shadow Duel mode. See `docs/design/ui-themes/themes/cyberse.css`.

use gpui_kit::base::{h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use crate::scale::px;

use crate::theme::{self, DISPLAY, ICONS, MONO};

/// A plate's corner cut.
pub const CUT: f32 = 14.0;

/// Fill a chamfered box `inset` pixels inside `b` with `bg`: `cut` off its
/// top-left and bottom-right corners.
pub fn paint_chamfer(window: &mut Window, b: Bounds<Pixels>, cut: f32, inset: f32, bg: impl Into<Background>) {
    let (x0, y0) = (b.origin.x + px(inset), b.origin.y + px(inset));
    let (x1, y1) = (b.origin.x + b.size.width - px(inset), b.origin.y + b.size.height - px(inset));
    let k = px((cut - inset * 0.5).max(0.0));
    let mut p = PathBuilder::fill();
    p.move_to(point(x0 + k, y0));
    p.line_to(point(x1, y0));
    p.line_to(point(x1, y1 - k));
    p.line_to(point(x1 - k, y1));
    p.line_to(point(x0, y1));
    p.line_to(point(x0, y0 + k));
    p.close();
    if let Ok(path) = p.build() {
        window.paint_path(path, bg);
    }
}

/// How a plate is painted: its edge, then its body 1px inside.
#[derive(Clone, Copy)]
pub struct Paint {
    pub edge: Background,
    pub body: Background,
}

impl Paint {
    /// A panel: an edge running cyan → faint → magenta, a dark teal body.
    pub fn panel() -> Self {
        let (a, b) = theme::fill();
        Self {
            edge: linear_gradient(
                135.0,
                linear_color_stop(theme::cy(), 0.0),
                linear_color_stop(theme::mg(), 1.0),
            ),
            body: linear_gradient(160.0, linear_color_stop(a, 0.0), linear_color_stop(b, 1.0)),
        }
    }

    /// A plain plate with a flat edge colour.
    pub fn flat(edge: Hsla) -> Self {
        let (a, b) = theme::fill();
        Self {
            edge: edge.into(),
            body: linear_gradient(90.0, linear_color_stop(a, 0.0), linear_color_stop(b, 1.0)),
        }
    }
}

/// A chamfered plate filling its (relative) parent, painted behind the
/// content that follows it.
pub fn plate(cut: f32, paint: Paint) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        move |b, _, window, _| {
            paint_chamfer(window, b, cut, 0.0, paint.edge);
            paint_chamfer(window, b, cut, 1.0, paint.body);
        },
    )
    .absolute()
    .inset_0()
}

/// A pointy-topped hexagon filling its (relative) parent: `edge`, then
/// `body` `width` pixels inside.
pub fn hex(edge: Background, body: Background, width: f32) -> impl IntoElement {
    let paint = move |window: &mut Window, b: Bounds<Pixels>, inset: f32, bg: Background| {
        let (cx, cy) = (b.origin.x + b.size.width / 2.0, b.origin.y + b.size.height / 2.0);
        let r = crate::scale::design(b.size.width.min(b.size.height)) / 2.0 - inset;
        let mut p = PathBuilder::fill();
        for i in 0..6 {
            let a = std::f32::consts::FRAC_PI_3 * i as f32 - std::f32::consts::FRAC_PI_2;
            let pt = point(cx + px(r * a.cos()), cy + px(r * a.sin()));
            if i == 0 { p.move_to(pt) } else { p.line_to(pt) }
        }
        p.close();
        if let Ok(path) = p.build() {
            window.paint_path(path, bg);
        }
    };
    canvas(
        |_, _, _| {},
        move |b, _, window, _| {
            paint(window, b, 0.0, edge);
            paint(window, b, width, body);
        },
    )
    .absolute()
    .inset_0()
}

/// Corner brackets `out` pixels outside the (relative) parent: top-right
/// and bottom-left, in `color`.
pub fn brackets(color: Hsla, out: f32) -> Div {
    let arm = |w: f32, h: f32| div().absolute().w(px(w)).h(px(h)).bg(color);
    let o = px(-out);
    div()
        .absolute()
        .top(o)
        .left(o)
        .right(o)
        .bottom(o)
        .child(arm(16.0, 2.0).top_0().right_0())
        .child(arm(2.0, 16.0).top_0().right_0())
        .child(arm(16.0, 2.0).bottom_0().left_0())
        .child(arm(2.0, 16.0).bottom_0().left_0())
}

/// A band of light sweeping left to right across the parent every 1.8s (in
/// the first 60% of it, then resting), `color` at its middle. Kept off the
/// chamfered corners, `cut` deep.
pub fn shine(clock: f32, color: Hsla, cut: f32) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        move |b, _, window, _| {
            let k = (clock / 1.8).fract() / 0.6;
            if k >= 1.0 {
                return;
            }
            let (x0, w) = (crate::scale::design(b.origin.x), crate::scale::design(b.size.width));
            let band = w * 0.4;
            let left = x0 - w * 0.5 + k * w * 1.7;
            let clear = color.opacity(0.0);
            let (top, h) = (b.origin.y + px(1.0), b.size.height - px(2.0));
            let (lo, hi) = (x0 + cut * 0.5, x0 + w - cut * 0.5);
            for (a, z, from, to) in [(left, left + band / 2.0, clear, color), (left + band / 2.0, left + band, color, clear)] {
                let (a2, z2) = (a.max(lo), z.min(hi));
                if z2 <= a2 {
                    continue;
                }
                // The gradient keeps its full span, only clipped at the edges.
                let mix = |x: f32| {
                    let f = ((x - a) / (z - a)).clamp(0.0, 1.0);
                    theme::mix(from, to, f)
                };
                window.paint_quad(fill(
                    Bounds::new(point(px(a2), top), size(px(z2 - a2), h)),
                    linear_gradient(90.0, linear_color_stop(mix(a2), 0.0), linear_color_stop(mix(z2), 1.0)),
                ));
            }
        },
    )
    .absolute()
    .inset_0()
}

/// A parallelogram leaning right (`/`), `lean` pixels across at the top and
/// bottom: edge, then body 1px inside. The mockup's notices and tiers.
pub fn slant(lean: f32, paint: Paint) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        move |b, _, window, _| {
            paint_slant(window, b, lean, 0.0, paint.edge);
            paint_slant(window, b, lean, 1.0, paint.body);
        },
    )
    .absolute()
    .inset_0()
}

pub fn paint_slant(window: &mut Window, b: Bounds<Pixels>, lean: f32, inset: f32, bg: impl Into<Background>) {
    let (x0, y0) = (b.origin.x + px(inset), b.origin.y + px(inset));
    let (x1, y1) = (b.origin.x + b.size.width - px(inset), b.origin.y + b.size.height - px(inset));
    let k = px(lean);
    let mut p = PathBuilder::fill();
    p.move_to(point(x0 + k, y0));
    p.line_to(point(x1, y0));
    p.line_to(point(x1 - k, y1));
    p.line_to(point(x0, y1));
    p.close();
    if let Ok(path) = p.build() {
        window.paint_path(path, bg);
    }
}

/// Text spaced out a fraction `em` of `size` between letters (CSS
/// `letter-spacing`, which GPUI lacks): one box per character. The font,
/// colour and size come from the parent.
pub fn spaced(text: &str, size: f32, em: f32) -> Div {
    let gap = size * em;
    h_flex().text_size(px(size)).children(text.chars().map(|ch| {
        if ch == ' ' {
            div().w(px(size * 0.3 + gap))
        } else {
            div().mr(px(gap)).child(ch.to_string())
        }
    }))
}

/// One line of text made by `make`, with a soft `color` glow round it, as
/// the mockup's titles have (`text-shadow`). GPUI has no text shadow, so the
/// glow is faint copies of the text a little way off in every direction.
pub fn glow(make: impl Fn() -> Div, color: Hsla) -> Div {
    let mut d = div().relative();
    for (r, a) in [(3.5, 0.07), (1.8, 0.12)] {
        for k in 0..8 {
            let ang = k as f32 * std::f32::consts::TAU / 8.0;
            d = d.child(make().absolute().left(px(r * ang.cos())).top(px(r * ang.sin())).text_color(color.opacity(a)));
        }
    }
    // The text itself, in the flow, sizes the box.
    d.child(make())
}

/// The icon font's codepoint for `name` (Material Symbols names).
pub fn glyph(name: &str) -> char {
    let cp = match name {
        "add_circle" => 0xe147,
        "arrow_back" => 0xe5c4,
        "arrow_forward" => 0xe5c8,
        "auto_awesome" => 0xe65f,
        "back_hand" => 0xe764,
        "bolt" => 0xea0b,
        "casino" => 0xeb40,
        "category" => 0xe574,
        "check" => 0xe5ca,
        "chevron_right" => 0xe409,
        "close" => 0xe14c,
        "crown" => 0xecb3,
        "deceased" => 0xe0a5,
        "delete" => 0xe872,
        "diamond" => 0xead5,
        "emoji_events" | "trophy" => 0xe71a,
        "expand_less" => 0xe5ce,
        "expand_more" => 0xe5cf,
        "favorite" => 0xe87d,
        "filter_list" => 0xe152,
        "flag" => 0xe153,
        "flare" => 0xe3e4,
        "fullscreen" => 0xe5d0,
        "group" => 0xe7ef,
        "heart_broken" => 0xeac2,
        "help" => 0xe887,
        "home" => 0xe88a,
        "hourglass_top" => 0xea5b,
        "info" => 0xe88e,
        "inventory_2" => 0xe1a1,
        "keyboard_double_arrow_right" => 0xeac9,
        "layers" => 0xe53b,
        "local_fire_department" => 0xef55,
        "local_police" => 0xef56,
        "lock" => 0xe897,
        "lock_open" => 0xe898,
        "logout" => 0xe9ba,
        "menu_book" => 0xea19,
        "military_tech" => 0xea3f,
        "monetization_on" => 0xe263,
        "north_east" => 0xf1e1,
        "pause" => 0xe034,
        "person" => 0xe7fd,
        "play_arrow" => 0xe037,
        "refresh" => 0xe5d5,
        "remove_circle" => 0xe15c,
        "replay" => 0xe042,
        "save" => 0xe161,
        "schedule" => 0xe8b5,
        "science" => 0xea4b,
        "sell" => 0xf05b,
        "sentiment_dissatisfied" => 0xe811,
        "settings" => 0xe8b8,
        "shield" => 0xe9e0,
        "shopping_bag" => 0xf1cc,
        "skull" => 0xf89a,
        "sort" => 0xe164,
        "sports_esports" => 0xea28,
        "stacks" => 0xf500,
        "star" => 0xe838,
        "storefront" => 0xea12,
        "style" => 0xe41d,
        "swap_vert" => 0xe0c3,
        "swords" => 0xf889,
        "sync" => 0xe627,
        "target" => 0xe719,
        "timer" => 0xe425,
        "trending_up" => 0xe8e5,
        "tune" => 0xe429,
        "videogame_asset" => 0xe338,
        "visibility" => 0xe8f4,
        "volume_up" => 0xe050,
        "warning" => 0xe002,
        "whatshot" => 0xe80e,
        "workspace_premium" => 0xe7af,
        _ => 0xe887,
    };
    char::from_u32(cp).unwrap_or('?')
}

/// An icon, `size` pixels.
pub fn ico(name: &str, size: f32) -> Div {
    div()
        .flex_none()
        .font_family(ICONS)
        .text_size(px(size))
        .line_height(px(size))
        .child(glyph(name).to_string())
}

/// A heading: Orbitron, upper case.
pub fn title(text: impl AsRef<str>, size: f32) -> Div {
    div()
        .font_family(DISPLAY)
        .font_weight(FontWeight::BLACK)
        .text_size(px(size))
        .line_height(px(size * 1.1))
        .whitespace_nowrap()
        .text_color(theme::fg())
        .child(text.as_ref().to_uppercase())
}

/// A small section label: Orbitron, upper case, in the lead colour.
pub fn label(text: impl AsRef<str>) -> Div {
    div()
        .font_family(DISPLAY)
        .font_weight(FontWeight::BOLD)
        .text_size(px(12.0))
        .text_color(theme::cy())
        .child(text.as_ref().to_uppercase())
}

/// A muted line above a heading: "// TEXT", the slashes in magenta.
pub fn kicker(text: impl AsRef<str>) -> Div {
    h_flex()
        .gap_1()
        .font_family(MONO)
        .text_size(px(13.0))
        .text_color(theme::muted())
        .child(div().text_color(theme::mg()).child("//"))
        .child(spaced(&text.as_ref().to_uppercase(), 13.0, 0.15))
}

/// Bold display-face text `size` px high (names, prices, counts); its
/// text is added as a child.
pub fn bold(size: f32) -> Div {
    div().font_family(DISPLAY).font_weight(FontWeight::BOLD).text_size(px(size))
}

/// A section's heading: an icon and spaced capitals, in cyan.
pub fn section_head(icon: &str, text: &str) -> Div {
    h_flex().gap_2().items_center().text_color(theme::cy()).child(ico(icon, 18.0)).child(
        div().font_family(DISPLAY).font_weight(FontWeight::BOLD).child(spaced(&text.to_uppercase(), 13.0, 0.14)),
    )
}

/// `d` as a panel: padded, on a chamfered panel plate.
pub fn panel(d: Div) -> Div {
    d.relative().p_4().child(plate(CUT, Paint::panel()))
}

/// A big number (LP, coins, rounds).
pub fn num(text: impl Into<SharedString>, size: f32) -> Div {
    div()
        .font_family(DISPLAY)
        .font_weight(FontWeight::BLACK)
        .text_size(px(size))
        .child(text.into())
}

/// A [`num`] whose characters each take the same width, so figures
/// stacked in a column line up: Orbitron has no tabular figures (its 1 is
/// half a 0's width).
pub fn tab_num(text: impl AsRef<str>, size: f32) -> Div {
    h_flex()
        .font_family(DISPLAY)
        .font_weight(FontWeight::BLACK)
        .text_size(px(size))
        .children(text.as_ref().chars().map(|ch| div().flex_none().w(px(size * 0.86)).flex().justify_center().child(ch.to_string())))
}

/// A short upper-case tag on a solid colour, e.g. "SHADOW DUEL".
pub fn tag(text: impl AsRef<str>, bg: Hsla, fg: Hsla) -> Div {
    h_flex()
        .flex_none()
        .px_2()
        .py(px(2.0))
        .gap_1()
        .items_center()
        .bg(bg)
        .font_family(DISPLAY)
        .font_weight(FontWeight::BOLD)
        .text_size(px(11.0))
        .text_color(fg)
        .child(text.as_ref().to_uppercase())
}

/// The Shadow Duel tag.
pub fn shadow_tag() -> Div {
    tag("Shadow duel", theme::c(theme::BLOOD), white()).child(ico("local_fire_department", 13.0))
}

/// A thin dashed-looking divider in the lead colour.
pub fn rule() -> Div {
    div().w_full().h(px(1.0)).bg(theme::cya(0.3))
}

/// A plate's paint and its text colour for a `kind` of control
/// highlighted by `t` (0..1): `lit` by the controller (a solid lit
/// plate), else by the mouse (a brighter edge).
pub fn look(kind: Kind, t: f32, lit: bool, disabled: bool) -> (Paint, Hsla) {
    let lit_t = if lit && !disabled { t } else { 0.0 };
    let hover_t = if lit || disabled { 0.0 } else { t };
    let (a, b) = theme::fill();
    let dark = theme::c(theme::ON_LIT);
    let edge: Background = if disabled {
        hsla(0.52, 0.3, 0.85, 0.15).into()
    } else if lit_t > 0.5 {
        theme::c(0xbffaff).into()
    } else {
        match kind {
            Kind::Primary => linear_gradient(
                90.0,
                linear_color_stop(theme::mg(), 0.0),
                linear_color_stop(theme::cy(), 1.0),
            ),
            Kind::Danger => theme::c(theme::RED).into(),
            Kind::Ghost => theme::cya(0.18 + 0.6 * hover_t).into(),
            // As the panels: cyan running to magenta at the bottom-right.
            Kind::Normal => linear_gradient(
                135.0,
                linear_color_stop(theme::cya(0.5 + 0.5 * hover_t), 0.0),
                linear_color_stop(theme::mg().opacity(0.6 + 0.4 * hover_t), 1.0),
            ),
        }
    };
    let body: Background = if disabled {
        hsla(0.55, 0.4, 0.07, 0.95).into()
    } else if lit_t > 0.0 {
        let (l0, l1) = if theme::shadow() {
            (theme::mg(), theme::c(theme::AMBER))
        } else if kind == Kind::Primary {
            (theme::c(0xff7ae6), theme::c(theme::ACCENT))
        } else {
            (theme::cy(), theme::c(theme::ACCENT))
        };
        linear_gradient(
            90.0,
            linear_color_stop(theme::mix(a, l0, lit_t), 0.0),
            linear_color_stop(theme::mix(b, l1, lit_t), 1.0),
        )
    } else {
        match kind {
            Kind::Primary => linear_gradient(
                90.0,
                linear_color_stop(theme::ca(0x460a40, 0.95), 0.0),
                linear_color_stop(theme::ca(0x053242, 0.95), 1.0),
            ),
            Kind::Danger => linear_gradient(
                90.0,
                linear_color_stop(theme::ca(0x500818, 0.95), 0.0),
                linear_color_stop(theme::ca(0x28040e, 0.95), 1.0),
            ),
            _ => linear_gradient(
                90.0,
                // Opaque, so a glow behind it doesn't wash it out.
                linear_color_stop(theme::mix(a, theme::mix(a, theme::cy2().opacity(a.a), 0.35), hover_t), 0.0),
                linear_color_stop(b, 1.0),
            ),
        }
    };
    let text = if disabled {
        hsla(0.52, 0.3, 0.85, 0.3)
    } else {
        theme::mix(theme::fg(), dark, lit_t)
    };
    (Paint { edge, body }, text)
}

/// What kind of button.
#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum Kind {
    #[default]
    Normal,
    /// The main action: a magenta → cyan edge.
    Primary,
    Danger,
    /// Quiet: no plate until highlighted.
    Ghost,
}

/// A Cyberse button: a chamfered plate holding an optional icon socket, a
/// label (Orbitron, upper case) and an optional line under it. Built like
/// gpui-component's `Button`; `nav::button` makes it reachable.
#[derive(IntoElement)]
pub struct Btn {
    id: ElementId,
    label: Option<SharedString>,
    icon: Option<&'static str>,
    child: Option<AnyElement>,
    kind: Kind,
    small: bool,
    full: bool,
    on_click: Option<ClickHandler>,
}

type ClickHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

impl Btn {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            label: None,
            icon: None,
            child: None,
            kind: Kind::Normal,
            small: false,
            full: false,
            on_click: None,
        }
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn icon(mut self, icon: &'static str) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Content in place of a label.
    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.child = Some(child.into_any_element());
        self
    }

    pub fn primary(mut self) -> Self {
        self.kind = Kind::Primary;
        self
    }

    pub fn danger(mut self) -> Self {
        self.kind = Kind::Danger;
        self
    }

    pub fn small(mut self) -> Self {
        self.small = true;
        self
    }

    pub fn w_full(mut self) -> Self {
        self.full = true;
        self
    }

    /// The button highlighted by `t` (0..1); `lit`: by the controller (a
    /// solid lit plate), else by the mouse (a brighter edge).
    pub fn build(self, t: f32, lit: bool, disabled: bool) -> Stateful<Div> {
        let lit_t = if lit && !disabled { t } else { 0.0 };
        let dark = theme::c(theme::ON_LIT);
        let lead = match self.kind {
            Kind::Danger => theme::c(theme::RED),
            _ => theme::cy(),
        };
        let (paint, text) = look(self.kind, t, lit, disabled);
        let (h, size, cut) = if self.small {
            (30.0, 12.0, 8.0)
        } else {
            (44.0, 15.0, CUT)
        };
        let icon = self.icon.map(|name| {
            let socket = if self.small { 0.0 } else { 30.0 };
            div()
                .flex_none()
                .when(socket > 0.0, |d| {
                    d.size(px(socket))
                        .flex()
                        .items_center()
                        .justify_center()
                        .border_1()
                        .border_color(theme::mix(theme::cya(0.35), dark.opacity(0.4), lit_t))
                        .bg(theme::mix(theme::cya(0.1), dark.opacity(0.12), lit_t))
                })
                .text_color(if disabled {
                    text
                } else {
                    theme::mix(lead, dark, lit_t)
                })
                .child(ico(name, if self.small { 16.0 } else { 19.0 }))
        });
        let words = v_flex()
            .justify_center()
            .children(self.label.map(|l| {
                div()
                    .font_family(DISPLAY)
                    .font_weight(FontWeight::BOLD)
                    .text_size(px(size))
                    .whitespace_nowrap()
                    .child(SharedString::from(l.to_uppercase()))
            }))
            ;
        let ghost_idle = self.kind == Kind::Ghost && t == 0.0 && !disabled;
        let el = div()
            .id(self.id)
            .relative()
            .flex_none()
            .min_h(px(h))
            .when(self.full, |d| d.w_full())
            .px(px(if self.small { 10.0 } else { 14.0 }))
            .flex()
            .flex_row()
            .items_center()
            .justify_center()
            .gap_2()
            .text_color(text)
            .when(!ghost_idle, |d| d.child(plate(cut, paint)))
            .when(ghost_idle, |d| {
                d.child(plate(
                    cut,
                    Paint {
                        edge: theme::cya(0.18).into(),
                        body: theme::ca(theme::DEEP, 0.6).into(),
                    },
                ))
            })
            .children(icon)
            .child(words)
            .children(self.child)
            .when(!disabled && t > 0.0, |d| {
                // The mockup's sweep of light across, every 1.8s, and the
                // brackets breathing out and back each 1.2s.
                let clock = crate::widgets::backdrop::clock();
                let breathe = 0.5 - 0.5 * (clock * std::f32::consts::TAU / 1.2).cos();
                d.child(shine(clock, if lit_t > 0.5 { gpui_kit::white().opacity(0.45 * t) } else { theme::cya(0.35 * t) }, cut))
                    .child(brackets(lead.opacity(t), 5.0 + 4.0 * breathe * lit_t.max(0.4)))
            });
        let el = if disabled { el } else { el.cursor_pointer() };
        match self.on_click {
            Some(f) if !disabled => el.on_click(f),
            _ => el,
        }
    }
}

impl RenderOnce for Btn {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        self.build(0.0, false, false)
    }
}

/// A chamfered plate like `plate`, its edge `width` pixels thick (a picked
/// option's 2px gold edge).
pub fn plate_edged(cut: f32, paint: Paint, width: f32) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        move |b, _, window, _| {
            paint_chamfer(window, b, cut, 0.0, paint.edge);
            paint_chamfer(window, b, cut, width, paint.body);
        },
    )
    .absolute()
    .inset_0()
}

/// A soft glow all round a box (CSS `box-shadow: 0 0 blur color`).
pub fn halo(color: Hsla, blur: f32) -> Vec<BoxShadow> {
    vec![BoxShadow {
        color,
        offset: point(px(0.0), px(0.0)),
        blur_radius: px(blur),
        spread_radius: px(0.0),
        inset: false,
    }]
}

/// Corner ticks at the top-left and bottom-right of the (relative) parent,
/// `arm` long, `out` pixels outside it on each side (top, right, bottom,
/// left): the mockup's highlight marks on small tiles and options.
pub fn ticks(color: Hsla, arm: f32, out: [f32; 4]) -> Div {
    let line = |w: f32, h: f32| div().absolute().w(px(w)).h(px(h)).bg(color);
    div()
        .absolute()
        .top(px(-out[0]))
        .right(px(-out[1]))
        .bottom(px(-out[2]))
        .left(px(-out[3]))
        .child(line(arm, 2.0).top_0().left_0())
        .child(line(2.0, arm).top_0().left_0())
        .child(line(arm, 2.0).bottom_0().right_0())
        .child(line(2.0, arm).bottom_0().right_0())
}

/// A popup's box (the mockup's `.popover`): a near-opaque plate with a
/// cyan edge, dropped shadow, swallowing clicks. Children stack in a column.
pub fn popover() -> Div {
    v_flex()
        .relative()
        .p_3()
        .gap_2()
        .shadow(vec![BoxShadow {
            color: hsla(0.0, 0.0, 0.0, 0.7),
            offset: point(px(0.0), px(16.0)),
            blur_radius: px(40.0),
            spread_radius: px(0.0),
            inset: false,
        }])
        .child(plate(10.0, Paint { edge: theme::cya(0.55).into(), body: theme::ca(0x020e16, 0.97).into() }))
        .occlude()
}

/// A popup's heading: small spaced capitals, dim.
pub fn popover_title(text: &str) -> Div {
    div()
        .relative()
        .font_family(DISPLAY)
        .font_weight(FontWeight::BOLD)
        .text_color(theme::muted())
        .child(spaced(&text.to_uppercase(), 11.0, 0.16))
}

/// The look of a popup's option (the mockup's `.popt`) behind its content:
/// highlighted by `t` (cyan edge, tint, glow and corner ticks), `picked`
/// with a 2px gold edge and a gold tint.
pub fn option_plate(picked: bool, t: f32) -> Div {
    let gold = theme::c(theme::GOLD);
    let base = theme::ca(0x041c28, 0.8);
    let edge = if picked { gold } else { theme::mix(theme::cya(0.22), theme::cy(), t) };
    let body = if picked { theme::mix(base, gold.opacity(0.9), 0.14) } else { base };
    let body = theme::mix(body, theme::cya(0.9), 0.18 * t);
    div()
        .absolute()
        .inset_0()
        .when(t > 0.0, |d| d.shadow(halo(theme::cya(0.45 * t), 14.0)))
        .child(plate_edged(6.0, Paint { edge: edge.into(), body: body.into() }, if picked { 2.0 } else { 1.0 }))
        .when(t > 0.0, |d| d.child(ticks(theme::cy().opacity(t), 9.0, [-2.0; 4])))
}

/// The look of a small icon toggle (the trunk's filter buttons, the
/// mockup's `.tf`) behind its content: `on` (in force) a solid cyan plate,
/// `open` (its popup showing) glowing, highlighted by `t`.
pub fn toggle_plate(on: bool, open: bool, t: f32) -> Div {
    let paint = if on {
        Paint { edge: theme::cy().into(), body: theme::cy().into() }
    } else {
        Paint {
            edge: theme::mix(theme::cya(0.22), theme::cy(), t).into(),
            body: theme::mix(theme::ca(0x041c28, 0.7), theme::cya(0.9), 0.15 * t).into(),
        }
    };
    div()
        .absolute()
        .inset_0()
        .when(open || t > 0.0, |d| d.shadow(halo(theme::cya(if open { 0.6 } else { 0.45 * t }), 16.0)))
        .child(plate(6.0, paint))
        .when(t > 0.0, |d| d.child(ticks(theme::cy().opacity(t), 8.0, [3.0; 4])))
}

/// A labelled drop-down's box (the trunk's sort box, the mockup's
/// `.sortbox`): an icon, a dim label, the value in bold capitals and the
/// button that opens it; lit while `open`.
pub fn select_box(id: impl Into<ElementId>, icon: &str, label: &str, value: &str, button: AnyElement, open: bool) -> Stateful<Div> {
    let edge = if open { theme::cy() } else { theme::cya(0.25) };
    h_flex()
        .id(id.into())
        .relative()
        .flex_none()
        .h(px(40.0))
        .px(px(14.0))
        .gap_2()
        .items_center()
        .cursor_pointer()
        .when(open, |d| d.shadow(halo(theme::cya(0.4), 16.0)))
        .child(plate(10.0, Paint { edge: edge.into(), body: theme::ca(0x041c28, 0.85).into() }))
        .child(ico(icon, 18.0).text_color(theme::cy()))
        .child(div().font_family(MONO).text_color(theme::muted()).child(spaced(&label.to_uppercase(), 12.0, 0.14)))
        .child(
            div()
                .flex_1()
                .font_family(DISPLAY)
                .font_weight(FontWeight::BOLD)
                .text_color(theme::fg())
                .child(spaced(&value.to_uppercase(), 13.0, 0.1)),
        )
        .child(button)
}
