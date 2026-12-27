//! The small parts the Collection's tabs share.

use super::*;

pub(super) const GOLD_EDGE: f32 = 0.55;

/// A heading over a part of the detail pane, with a line to its right.
pub(super) fn sect(text: &str) -> Div {
    h_flex()
        .w_full()
        .flex_none()
        .gap(px(6.0))
        .items_center()
        .text_color(theme::muted())
        .child(div().flex_none().font_family(theme::DISPLAY).child(cy::spaced(&text.to_uppercase(), 11.0, 0.16)))
        .child(div().flex_1().h(px(1.0)).bg(theme::cya(0.18)))
}

/// A heading over a list, `note` at its right.
pub(super) fn list_head(text: &str, color: Hsla, note: String) -> Div {
    h_flex()
        .w_full()
        .flex_none()
        .h(px(20.0))
        .items_center()
        .justify_between()
        .child(div().font_family(theme::DISPLAY).font_weight(FontWeight::BOLD).text_color(color).child(cy::spaced(&text.to_uppercase(), 13.0, 0.18)))
        .child(div().text_size(px(12.0)).text_color(theme::muted()).child(note))
}

/// The pane at the right, `w` wide.
pub(super) fn pane(w: f32) -> Div {
    v_flex().relative().flex_none().w(px(w)).h_full().p(px(14.0)).gap(px(12.0)).child(cy::plate(cy::CUT, cy::Paint::panel()))
}

/// A name in the detail pane.
pub(super) fn name(text: &str, size: f32) -> Div {
    div().font_family(theme::DISPLAY).font_weight(FontWeight::EXTRA_BOLD).text_size(px(size)).line_height(px(size * 1.2)).child(text.to_uppercase())
}

pub(super) fn body_text(text: String, color: Hsla) -> Div {
    div()
        .w_full()
        .flex_none()
        .px(px(12.0))
        .py(px(10.0))
        .border_1()
        .border_color(theme::cya(0.22))
        .bg(theme::ca(0x020a10, 0.5))
        .text_size(px(13.5))
        .line_height(px(19.5))
        .text_color(color)
        .child(text)
}

/// `text` in a box `h` high whatever its length, so nothing below it moves:
/// a longer one scrolls (the right stick, the wheel), with a scrollbar.
pub(super) fn text_box(id: &'static str, text: String, color: Hsla, h: f32, scroll: &ScrollHandle) -> Div {
    div()
        .w_full()
        .flex_none()
        .h(px(h))
        .pl(px(12.0))
        .pr(px(14.0))
        .py(px(9.0))
        .border_1()
        .border_color(theme::cya(0.22))
        .bg(theme::ca(0x020a10, 0.5))
        .child(scrolling(id, text, color, scroll))
}

/// [`text_box`]'s text, filling its parent.
pub(super) fn scrolling(id: &'static str, text: String, color: Hsla, scroll: &ScrollHandle) -> Div {
    div()
        .relative()
        .size_full()
        .min_h_0()
        .child(div().id(id).size_full().overflow_y_scroll().track_scroll(scroll).text_size(px(13.5)).line_height(px(LINE)).text_color(color).child(text))
        .children(crate::widgets::card_detail::scrollbar(scroll))
}

const LINE: f32 = 19.0;

/// A [`text_box`]'s height to show `n` lines.
pub(super) fn lines(n: usize) -> f32 {
    n as f32 * LINE + 20.0
}

/// A name on one line `w` wide: smaller when it is long.
pub(super) fn name_line(text: &str, w: f32) -> Div {
    let size = (w / (0.79 * text.chars().count().max(1) as f32)).min(19.0);
    name(text, size).w_full().flex_none().h(px(23.0)).line_height(px(23.0)).whitespace_nowrap()
}

pub(super) fn fine(text: String) -> Div {
    div().w_full().flex_none().text_size(px(12.0)).line_height(px(17.5)).text_color(theme::muted()).child(text)
}

/// A small outlined state: an icon and a word.
pub(super) fn pill(icon: &str, text: &str, color: Hsla) -> Div {
    h_flex()
        .flex_none()
        .px(px(8.0))
        .py(px(3.0))
        .gap(px(5.0))
        .items_center()
        .border_1()
        .border_color(color.opacity(color.a * 0.6))
        .bg(color.opacity(0.07))
        .text_color(color)
        .font_family(theme::DISPLAY)
        .child(cy::ico(icon, 14.0))
        .child(cy::spaced(&text.to_uppercase(), 10.5, 0.14))
}

pub(super) fn gold() -> Hsla {
    theme::c(theme::GOLD)
}

/// The chosen entry of a list, everywhere on this screen.
pub(super) fn green() -> Hsla {
    theme::c(theme::LIME)
}

/// Laid over the chosen entry: a green edge and tint.
pub(super) fn chosen_mark() -> Div {
    div().absolute().inset(px(-1.0)).border_2().border_color(green()).bg(green().opacity(0.16))
}

pub(super) fn faint() -> Hsla {
    theme::ca(0xaaebf5, 0.34)
}

pub(super) fn dark_fill() -> Hsla {
    theme::ca(0x041620, 0.78)
}

pub(super) fn new_tag(text: &str) -> Div {
    div()
        .flex_none()
        .px(px(5.0))
        .py(px(1.0))
        .bg(theme::mg())
        .shadow(cy::halo(theme::mg().opacity(0.8), 12.0))
        .font_family(theme::DISPLAY)
        .font_weight(FontWeight::EXTRA_BOLD)
        .text_color(white())
        .child(cy::spaced(text, 9.0, 0.14))
}

/// How far, as a line: gold for a whole set.
pub(super) fn bar(have: usize, need: usize, golden: bool) -> Div {
    let (a, b) = if golden { (theme::c(0xffb52e), gold()) } else { (theme::cy(), theme::c(0x8af7ff)) };
    div().relative().w_full().h(px(5.0)).bg(theme::cya(0.12)).child(
        div().absolute().left_0().top_0().bottom_0().w(relative((have as f32 / need.max(1) as f32).min(1.0))).bg(linear_gradient(90.0, linear_color_stop(a, 0.0), linear_color_stop(b, 1.0))),
    )
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Medal {
    Locked,
    UnderWay,
    Earned,
}

/// An achievement's medal, `size` wide: `mark` is an icon's name, or a level.
pub(crate) fn medal(mark: &str, state: Medal, fresh: bool, size: f32) -> Div {
    let two = |a: Hsla, b: Hsla| linear_gradient(160.0, linear_color_stop(a, 0.0), linear_color_stop(b, 1.0));
    let dark = two(theme::c(0x0b2230), theme::c(0x04121b));
    let (edge, body, ink, glow) = match state {
        Medal::Locked => (theme::ca(0xaaebf5, 0.25).into(), dark, faint(), None),
        Medal::UnderWay => (two(theme::cy(), theme::cya(0.35)), dark, theme::cy(), None),
        Medal::Earned => (two(theme::c(0xfff2b0), theme::c(0xb9861a)), two(theme::c(0xffe27a), theme::c(0xb27c14)), theme::c(0x3a2500), Some(theme::ca(theme::GOLD, 0.35))),
    };
    let glow = if fresh { Some(theme::mg().opacity(0.7)) } else { glow };
    let shape = canvas(
        |_, _, _| {},
        move |b, _, window, _| {
            for (inset, bg) in [(0.0, edge), (2.0, body)] {
                let (x, y) = (b.origin.x + px(inset), b.origin.y + px(inset));
                let (w, h) = (b.size.width - px(inset * 2.0), b.size.height - px(inset * 2.0));
                let mut p = PathBuilder::fill();
                for (i, (fx, fy)) in [(0.25, 0.03), (0.75, 0.03), (1.0, 0.5), (0.75, 0.97), (0.25, 0.97), (0.0, 0.5)].into_iter().enumerate() {
                    let at = point(x + w * fx, y + h * fy);
                    if i == 0 { p.move_to(at) } else { p.line_to(at) }
                }
                p.close();
                if let Ok(path) = p.build() {
                    window.paint_path(path, bg);
                }
            }
        },
    );
    let mark = if mark.chars().all(|c| c.is_ascii_digit()) { cy::num(mark.to_string(), size * 0.4) } else { cy::ico(mark, size * 0.46) };
    div()
        .relative()
        .flex_none()
        .size(px(size))
        .flex()
        .items_center()
        .justify_center()
        // The glow, round behind the shape.
        .children(glow.map(|g| div().absolute().inset(px(size * 0.18)).rounded_full().shadow(cy::halo(g, size * 0.36))))
        .child(shape.absolute().inset_0())
        .child(mark.relative().text_color(ink))
}

/// The best Rank of a group, as three leaning marks in its colour.
pub(super) fn pips(color: Hsla, rank: u32) -> Div {
    h_flex().flex_none().gap(px(1.0)).children((0..3).map(|i| {
        let paint = if i < rank { cy::Paint { edge: color.into(), body: color.into() } } else { cy::Paint { edge: color.opacity(0.45).into(), body: theme::c(0x06141c).into() } };
        div().relative().w(px(11.0)).h(px(7.0)).child(cy::slant(2.5, paint))
    }))
}

/// A stretched row of `cols` boxes to each line, `h` high and `gap` apart.
pub(super) fn grid(items: Vec<AnyElement>, cols: usize, h: f32, gap: f32) -> Div {
    let mut lines = Vec::new();
    let mut items = items.into_iter();
    loop {
        let line: Vec<_> = items.by_ref().take(cols).collect();
        if line.is_empty() {
            break;
        }
        let spare = cols - line.len();
        let cell = || div().flex_1().flex_basis(px(0.0)).min_w_0().h_full();
        lines.push(h_flex().w_full().h(px(h)).gap(px(gap)).items_stretch().children(line.into_iter().map(|e| cell().child(e))).children((0..spare).map(|_| cell())));
    }
    v_flex().w_full().flex_none().gap(px(gap)).children(lines)
}

/// The glowing backdrop pictures stand on.
pub(super) fn backdrop(dirs: &Paths) -> Img {
    img(dirs.ui_img.join("portrait_bg.png")).absolute().inset_0().size_full().object_fit(ObjectFit::Cover)
}

/// A duelist's picture from the top, `w` wide: in black while `locked`,
/// greyed while not `won` with.
pub(super) fn duelist(dirs: &Paths, who: &CharacterDef, w: f32, locked: bool, won: bool) -> Img {
    let path = dirs.duelists.join(&who.portrait);
    let pic = if locked { img(crate::screens::spirit::black_shape(path)) } else { img(path) };
    pic.absolute().top_0().left_0().w(px(w)).h(px(w * 1.4)).object_fit(ObjectFit::Cover).when(!locked && !won, |p| p.grayscale(true).opacity(0.7))
}

/// The Rank a group's best is written as.
pub(super) fn roman(rank: u32) -> &'static str {
    crate::screens::spirit::RANKS[rank.min(3) as usize]
}
