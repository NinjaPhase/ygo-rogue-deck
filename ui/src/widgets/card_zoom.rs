//! A card's details, big enough to read (the Cyberse mockup's `.cardzoom`,
//! the `trunk-detail` screen in docs/design/ui-themes): the card at full
//! size, its rarity and set, name, stars, Attribute / Type / kind, ATK and
//! DEF (raised by sigils in lime, the printed value struck after it), the
//! sigils raising it, its whole text in a box that scrolls, how many copies
//! are where, and Back. With a list behind it, "2 / 42" and arrows step to
//! the previous / next card in place.
//!
//! The screen showing it builds a [`CardZoom`] and puts the result in a
//! [`modal_shell`](crate::widgets::modal::modal_shell).

use std::path::Path;
use std::rc::Rc;

use duel_core::card::{CardData, Rarity};
use gpui_kit::*;
use crate::scale::px;
use gpui_kit::base::{h_flex, v_flex};

use crate::app::AppView;
use crate::gamepad::PadButton;
use crate::theme;
use crate::widgets::card_detail::{framed, meta_line_sized, set_line, stat_struck, text_box};
use crate::widgets::cy::{self, Btn};
use crate::widgets::nav::{self, PadNav, Target};
use crate::widgets::sigil_list::{SigilBonus, sigil_list};

/// The panel's size.
pub const ZOOM_W: f32 = 900.0;
pub const ZOOM_H: f32 = 560.0;
/// Its corners' cut.
pub const ZOOM_CUT: f32 = 24.0;
const ART_W: f32 = 300.0;

/// Copies of the card: in the deck, in the trunk, owned.
#[derive(Debug, Clone, Copy)]
pub struct Copies {
    pub in_deck: usize,
    pub in_trunk: u32,
    pub owned: usize,
}

/// What a card's detail shows.
pub struct CardZoom<'a> {
    pub card: &'a CardData,
    pub art: ImageSource,
    pub rarity: Option<Rarity>,
    /// "LOB-007 · Legend of Blue Eyes White Dragon".
    pub set: Option<String>,
    /// ATK / DEF with sigils (`None`: as printed).
    pub stats: Option<(i32, i32)>,
    pub sigils: Vec<SigilBonus>,
    /// What they are called.
    pub called: &'static duel_core::rogue::Called,
    /// The sigils' sum ("+1,600 ATK · +400 DEF").
    pub sigil_total: String,
    pub copies: Option<Copies>,
    /// Where it is in the list stepped through: (1-based, of).
    pub step: Option<(usize, usize)>,
    pub text_scroll: &'a ScrollHandle,
    pub sigil_scroll: &'a ScrollHandle,
    /// Controller glyphs (the pad's folder).
    pub glyph_dir: &'a Path,
}

type Run = Rc<dyn Fn(&mut AppView, &mut Window, &mut Context<AppView>)>;
type Step = Rc<dyn Fn(&mut AppView, i32, &mut Window, &mut Context<AppView>)>;

/// `b`'s glyph, `size` square.
fn glyph(dir: &Path, b: PadButton, size: f32, cx: &App) -> Div {
    div().flex_none().size(px(size)).flex().items_center().justify_center().child(nav::glyph(dir, cx.global::<PadNav>(), b))
}

/// A small clickable arrow (stepping with the mouse).
fn arrow(id: &'static str, icon: &'static str, d: i32, step: &Step, cx: &mut Context<AppView>) -> Stateful<Div> {
    let step = step.clone();
    div()
        .id(id)
        .flex_none()
        .size(px(28.0))
        .flex()
        .items_center()
        .justify_center()
        .text_color(theme::cya(0.6))
        .cursor_pointer()
        .hover(|d| d.text_color(theme::cy()).bg(theme::cya(0.1)))
        .child(cy::ico(icon, 16.0))
        .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
            step(this, d, window, cx);
            cx.notify();
        }))
}

/// The detail's content (fills the modal's panel). `on_close`: Back, or
/// the Select glyph clicked; `on_step`: an arrow clicked (-1 or +1).
/// `action`: the screen's own button (or mark), left of Back.
pub fn card_zoom(
    z: &CardZoom,
    action: Option<AnyElement>,
    cx: &mut Context<AppView>,
    on_close: impl Fn(&mut AppView, &mut Window, &mut Context<AppView>) + 'static,
    on_step: impl Fn(&mut AppView, i32, &mut Window, &mut Context<AppView>) + 'static,
) -> Div {
    let c = z.card;
    let close: Run = Rc::new(on_close);
    let step: Step = Rc::new(on_step);

    let art = v_flex()
        .flex_none()
        .w(px(ART_W))
        .gap(px(14.0))
        .items_center()
        .child(framed(z.art.clone(), ART_W))
        .children(z.step.map(|(at, of)| {
            h_flex()
                .gap_2()
                .items_center()
                .font_family(theme::DISPLAY)
                .text_size(px(13.0))
                .text_color(theme::muted())
                .child(arrow("zoom-prev", "arrow_back", -1, &step, cx))
                .child(glyph(z.glyph_dir, PadButton::Dpad, 22.0, cx))
                .child(h_flex().gap_1().child(cy::bold(13.0).text_color(theme::fg()).child(at.to_string())).child(format!("/ {of}")))
                .child(arrow("zoom-next", "arrow_forward", 1, &step, cx))
        }));

    let select_close = {
        let close = close.clone();
        glyph(z.glyph_dir, PadButton::Select, 24.0, cx).id("zoom-select").cursor_pointer().on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
            close(this, window, cx);
            cx.notify();
        }))
    };
    let top = h_flex().w_full().gap_3().items_center().child(set_line(z.rarity, z.set.as_deref()).flex_1()).child(select_close);

    let (atk, def) = z.stats.unwrap_or((c.atk, c.def));
    let stats = c.is_monster().then(|| h_flex().gap(px(24.0)).child(stat_struck(true, c.atk, atk, 24.0)).child(stat_struck(false, c.def, def, 24.0)));

    let count = |label: &str, n: String, color: Hsla| {
        v_flex()
            .gap(px(2.0))
            .child(div().font_family(theme::DISPLAY).text_color(theme::muted()).whitespace_nowrap().child(cy::spaced(&label.to_uppercase(), 11.0, 0.16)))
            .child(cy::num(n, 22.0).text_color(color))
    };
    let back = {
        let close = close.clone();
        nav::button(
            Target::new("zoom-back").layer(1).primary(),
            Btn::new("zoom-back").icon("arrow_back").label("Back").small().child(glyph(z.glyph_dir, PadButton::B, 20.0, cx).ml_1()),
            false,
            cx,
            move |this, window, cx| close(this, window, cx),
        )
    };
    let foot = h_flex()
        .w_full()
        .flex_none()
        .gap(px(22.0))
        .items_center()
        .pt(px(12.0))
        .border_t_1()
        .border_dashed()
        .border_color(theme::cya(0.25))
        .children(z.copies.map(|k| {
            h_flex()
                .gap(px(22.0))
                .child(count("In deck", k.in_deck.to_string(), theme::c(theme::LIME)))
                .child(count("In trunk", k.in_trunk.to_string(), theme::fg()))
                .child(count("Owned", k.owned.to_string(), theme::fg()))
        }))
        .child(div().flex_1())
        .children(action)
        .child(back);

    let body = v_flex()
        .flex_1()
        .min_w_0()
        .h_full()
        .gap(px(10.0))
        .child(top)
        .child(cy::title(&c.name, 26.0).truncate())
        .child(meta_line_sized(c, 15.0, 22.0, 22.0, true))
        .children(stats)
        .children(sigil_list(&z.sigils, z.called, &z.sigil_total, z.sigil_scroll))
        .child(text_box("zoom-text", c.text.clone(), theme::fg(), 16.0, z.text_scroll))
        .child(foot);

    h_flex().relative().size_full().p(px(28.0)).gap(px(28.0)).child(art).child(body)
}

/// A card's set line: "LOB-007 · Legend of Blue Eyes White Dragon" (its
/// number in the set), or the code alone if the set isn't known.
pub fn set_text(code: &str, number: Option<usize>, name: Option<&str>) -> String {
    let code = code.to_uppercase();
    let code = match number {
        Some(n) => format!("{code}-{n:03}"),
        None => code,
    };
    match name {
        Some(name) => format!("{code} · {name}"),
        None => code,
    }
}
