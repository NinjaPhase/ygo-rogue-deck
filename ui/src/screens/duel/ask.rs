//! The parts every duel prompt is built from (see
//! `docs/design/ui-themes/prompts.js`): the asking card's strip (its art,
//! its name over the question, an aside as a hint, the picks counted), the
//! banner at the top of the field and the modal over it, the buttons under
//! them, and the card tiles of a pick.

use std::path::Path;

use gpui_kit::*;
use crate::scale::px;
use gpui_kit::base::{h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;

use duel_core::{CardId, CardRef};

use crate::app::AppView;
use crate::battle::{Battle, Head, PromptHead, SigilBadge};
use crate::gamepad::PadButton;
use crate::paths::Paths;
use crate::scene::{Renderer, hud};
use crate::theme;
use crate::widgets::card_detail::{self, CARD_RATIO};
use crate::widgets::cy::{self, Btn, Paint};
use crate::widgets::nav::{self, PadNav, Target};
use super::DETAIL_W;
use crate::files::img;

/// What a prompt is drawn with: the duel, card pictures, the glyphs, the
/// window's size.
pub(super) struct Ask<'a> {
    pub b: &'a Battle,
    pub renderer: Option<&'a Renderer>,
    pub paths: &'a Paths,
    pub w: f32,
    pub h: f32,
}

impl Ask<'_> {
    /// Card `id`'s picture (none: the card back).
    pub fn card_path(&self, id: Option<CardId>) -> Option<ImageSource> {
        match id {
            Some(id) => self.renderer.map(|r| r.textures.card_path(id)),
            None => Some(self.paths.cover().into()),
        }
    }

    /// The picture of card `id` at `r`: a Token's own artwork.
    pub fn card_at(&self, r: CardRef, id: CardId) -> Option<ImageSource> {
        self.renderer.map(|x| x.textures.card_path_on_field(id, self.b.token_from(r, id)))
    }

    pub fn glyphs(&self) -> &Path {
        &self.paths.glyphs
    }

    /// The banner's and the top window's right edge: clear of the
    /// opponent's name plate.
    pub fn top_right(&self) -> f32 {
        let plate = hud::opponent_plate(self.w, true);
        (self.w - plate[0] + 12.0).max(0.0)
    }
}

/// The asking card's strip: what goes in it.
pub(super) struct Strip {
    pub art: Option<ImageSource>,
    /// A sigil or curse asking: its face (icon or skull) instead of `art`.
    pub face: Option<SigilBadge>,
    /// A rule asking (the hand size limit): its icon in a card's frame.
    pub rule: Option<&'static str>,
    /// The art's height over its width: a card's, or 1 (a sigil's icon).
    pub ratio: f32,
    pub name: String,
    pub what: &'static str,
    pub head: Head,
    pub count: Option<(usize, usize)>,
}

impl Strip {
    pub fn new(ask: &Ask, source: Option<CardId>, what: &'static str, head: Head) -> Self {
        // A sigil or curse: its icon or skull (not a blank card) and name.
        if let Some(s) = source.and_then(|id| ask.b.sigil_badge(id)) {
            let what = if s.curse { "Curse" } else { what };
            return Self { art: None, face: Some(s.clone()), rule: None, ratio: 1.0, name: s.name.clone(), what, head, count: None };
        }
        let name = source.map(|id| ask.b.card_name(id)).unwrap_or_default();
        Self { art: source.and_then(|id| ask.card_path(Some(id))), face: None, rule: None, ratio: CARD_RATIO, name, what, head, count: None }
    }

    /// The strip of a selection's heading `h`, with `head` as its question:
    /// the rule's face and name when a rule asks, else the card's.
    pub fn of(ask: &Ask, h: Option<&PromptHead>, head: Head) -> Self {
        let what = h.map_or("", |h| h.what);
        match h.and_then(|h| h.rule) {
            Some((name, icon)) => {
                Self { art: None, face: None, rule: Some(icon), ratio: CARD_RATIO, name: name.to_string(), what, head, count: None }
            }
            None => Self::new(ask, h.and_then(|h| h.source), what, head),
        }
    }

    pub fn count(mut self, count: Option<(usize, usize)>) -> Self {
        self.count = count;
        self
    }
}

/// The strip: the card's art (`art_w` wide), its name in magenta capitals
/// with `// what` after it, the question under them, the hint under that
/// with an info mark, and the picks counted on the right.
pub(super) fn strip(s: Strip, art_w: f32, q_size: f32) -> Div {
    let face = s.face.as_ref().map(|f| sigil_art(f, art_w));
    let rule = s.rule.map(|icon| rule_art(icon, art_w, art_w * s.ratio));
    let art = s.art.map(|p| {
        div()
            .flex_none()
            .w(px(art_w))
            .h(px(art_w * s.ratio))
            .border_1()
            .border_color(theme::cy())
            .shadow(cy::halo(theme::cya(0.35), 16.0))
            .child(img(p).size_full().object_fit(ObjectFit::Contain))
    });
    let kicker = (!s.name.is_empty() || !s.what.is_empty()).then(|| {
        h_flex()
            .gap_2()
            .items_baseline()
            .min_w_0()
            .child(
                div()
                    .min_w_0()
                    .truncate()
                    .font_family(theme::DISPLAY)
                    .font_weight(FontWeight::EXTRA_BOLD)
                    .text_color(theme::mg())
                    .child(cy::spaced(&s.name.to_uppercase(), 13.0, 0.12)),
            )
            .when(!s.what.is_empty(), |d| {
                d.child(
                    h_flex()
                        .flex_none()
                        .gap_1()
                        .font_family(theme::MONO)
                        .text_color(theme::muted())
                        .child(div().text_color(theme::mg().opacity(0.6)).text_size(px(11.0)).child("//"))
                        .child(cy::spaced(&s.what.to_uppercase(), 11.0, 0.16)),
                )
            })
    });
    let question = div()
        .font_family(theme::DISPLAY)
        .font_weight(FontWeight::BOLD)
        .text_size(px(q_size))
        .line_height(px(q_size * 1.35))
        .text_color(theme::fg())
        .child(s.head.question);
    let hint = s.head.hint.map(|h| {
        h_flex()
            .gap(px(6.0))
            .items_start()
            .child(
                div()
                    .flex_none()
                    .mt(px(2.0))
                    .size(px(16.0))
                    .rounded_full()
                    .bg(theme::cy())
                    .text_color(theme::c(theme::ON_LIT))
                    .flex()
                    .items_center()
                    .justify_center()
                    .font_family(theme::DISPLAY)
                    .font_weight(FontWeight::BOLD)
                    .text_size(px(11.0))
                    .child("i"),
            )
            .child(div().font_family(theme::MONO).text_size(px(13.0)).line_height(px(18.0)).text_color(theme::muted()).child(h))
    });
    let count = s.count.map(|(n, of)| {
        h_flex()
            .flex_none()
            .items_baseline()
            .gap_1()
            .px_1()
            .child(cy::num(n.to_string(), 30.0).text_color(theme::c(theme::LIME)))
            .child(cy::bold(15.0).text_color(theme::muted()).child(format!("/ {of}")))
    });
    h_flex()
        .gap(px(14.0))
        .items_center()
        .min_w_0()
        .children(face)
        .children(rule)
        .children(art)
        .child(v_flex().flex_1().min_w_0().gap(px(4.0)).children(kicker).child(question).children(hint))
        .children(count)
}

/// A button under a prompt, `glyph` (the controller button that runs it)
/// at its right edge so the label stays centred.
#[allow(clippy::too_many_arguments)]
pub(super) fn button(
    ask: &Ask,
    key: impl Into<ElementId>,
    label: impl Into<SharedString>,
    primary: bool,
    glyph: Option<PadButton>,
    width: Option<f32>,
    target: impl FnOnce(Target) -> Target,
    cx: &mut Context<AppView>,
    on: impl Fn(&mut AppView, &mut Window, &mut Context<AppView>) + 'static,
) -> Div {
    let key: ElementId = key.into();
    let glyph = glyph.map(|g| nav::glyph(ask.glyphs(), cx.global::<PadNav>(), g));
    let btn = Btn::new(key.clone()).label(label);
    let btn = if width.is_some() { btn.w_full() } else { btn };
    // Room for the glyph on the right, matched on the left.
    let btn = if glyph.is_some() && width.is_none() { btn.child(div().w(px(18.0))) } else { btn };
    let btn = if primary { btn.primary() } else { btn };
    let btn = match glyph {
        Some(g) => btn.child(div().absolute().right(px(12.0)).top_0().bottom_0().flex().items_center().child(g)),
        None => btn,
    };
    let el = nav::button(target(Target::new(key)), btn, false, cx, on);
    match width {
        Some(w) => el.w(px(w)),
        None => el,
    }
}

/// A row of buttons under a prompt, right-aligned, a dashed line over them
/// (`ruled`).
pub(super) fn footer(buttons: Vec<Div>, ruled: bool) -> Option<Div> {
    (!buttons.is_empty()).then(|| {
        h_flex()
            .justify_end()
            .gap_2()
            .when(ruled, |d| d.pt(px(10.0)).border_t_1().border_dashed().border_color(theme::cya(0.3)))
            .children(buttons)
    })
}

/// The banner at the top of the field (a choice made on the field or in
/// the hand): the strip, the buttons under it. The field stays visible.
pub(super) fn banner(ask: &Ask, strip: Div, buttons: Vec<Div>) -> Div {
    h_flex()
        .absolute()
        .top(px(78.0))
        .left(px(DETAIL_W + 10.0))
        .right(px(ask.top_right()))
        .justify_center()
        .child(
            v_flex()
                .relative()
                .w(px(610.0))
                .max_w_full()
                .pl(px(12.0))
                .pr(px(16.0))
                .py(px(12.0))
                .gap(px(10.0))
                .occlude()
                .shadow(cy::halo(hsla(0.0, 0.0, 0.0, 0.6), 30.0))
                .child(cy::plate(12.0, Paint::panel()))
                .child(strip)
                .children(footer(buttons, true)),
        )
}

/// A modal over the field, `w` wide, the field dimmed (but not the card
/// panel on the left, which describes what is highlighted).
///
/// The dim covers the whole screen; the modal is centred right of the card
/// info panel, which the duel screen draws over the dim (it shows the card
/// pointed at in the modal).
pub(super) fn modal(w: f32, content: Div) -> Div {
    div()
        .absolute()
        .top_0()
        .bottom(px(nav::RIBBON_H))
        .left_0()
        .right_0()
        .pl(px(DETAIL_W + 10.0))
        .flex()
        .items_center()
        .justify_center()
        .bg(theme::dimmer())
        .occlude()
        .child(
            v_flex()
                .relative()
                .w(px(w))
                .px(px(24.0))
                .pt(px(20.0))
                .pb(px(18.0))
                .gap(px(14.0))
                .shadow(cy::halo(hsla(0.0, 0.0, 0.0, 0.7), 40.0))
                .child(cy::plate(16.0, Paint::panel()))
                .child(content),
        )
}

/// A strip with the dashed line under it, as a modal's heading.
pub(super) fn modal_head(strip: Div) -> Div {
    strip.pb(px(14.0)).border_b_1().border_dashed().border_color(theme::cya(0.3))
}

/// A card's picture cropped to its artwork, `s` pixels square.
pub(super) fn art_crop(path: Option<ImageSource>, s: f32) -> Div {
    let w = s / 0.76;
    div()
        .flex_none()
        .relative()
        .size(px(s))
        .overflow_hidden()
        .border_1()
        .border_color(theme::cya(0.5))
        .children(path.map(|p| {
            img(p)
                .absolute()
                .left(px(-0.12 * w))
                .top(px(-0.185 * w * CARD_RATIO))
                .w(px(w))
                .h(px(w * CARD_RATIO))
                .object_fit(ObjectFit::Contain)
        }))
}

/// How a pick's card tile looks.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum TileState {
    /// It can be picked.
    Can,
    /// It can't (shown dimmed, still described when highlighted).
    Off,
    /// Picked: a check mark.
    Picked,
}

/// Card tile width in the duel's card lists.
pub(super) const TILE_W: f32 = 86.0;

/// A card tile `w` wide (`TILE_W`, or a `card_size`): the picture, dimmed
/// when it can't be picked, a check when picked, and `badge` (ATK,
/// "Newest") on it.
pub(super) fn tile_body(id: impl Into<ElementId>, w: f32, path: Option<ImageSource>, state: TileState, badge: Option<Div>) -> Stateful<Div> {
    let picked = state == TileState::Picked;
    div()
        .id(id)
        .relative()
        .flex_none()
        .w(px(w))
        .h(px(w * CARD_RATIO))
        .when(state != TileState::Off, |d| d.cursor_pointer())
        .child(
            div()
                .size_full()
                .border_1()
                .border_color(if picked { theme::mg() } else { theme::cya(0.25) })
                .when(picked, |d| d.border_2().shadow(cy::halo(theme::mg().opacity(0.7), 20.0)))
                .when(state == TileState::Off, |d| d.opacity(0.3))
                .children(path.map(|p| card_detail::card_image(p, w - 2.0))),
        )
        .when(picked, |d| {
            d.child(
                div()
                    .absolute()
                    .top(px(-7.0))
                    .right(px(-7.0))
                    .size(px(24.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .bg(theme::mg())
                    .text_color(white())
                    .child(cy::ico("check", 18.0)),
            )
        })
        .children(badge)
}

/// A sigil's tile in a card list, a card's size: its icon and its name.
pub(super) fn sigil_tile(id: impl Into<ElementId>, w: f32, s: &SigilBadge, badge: Option<Div>) -> Stateful<Div> {
    // Smaller for a long word, which would break in two (Storybook).
    let longest = s.name.split_whitespace().map(|x| x.chars().count()).max().unwrap_or(1);
    let size = ((w - 14.0) / (0.62 * longest as f32)).clamp(8.0, 12.0);
    div()
        .id(id)
        .relative()
        .flex_none()
        .w(px(w))
        .h(px(w * CARD_RATIO))
        .cursor_pointer()
        .border_1()
        .border_color(theme::cya(0.25))
        .bg(theme::ca(theme::BG, 0.92))
        .p(px(6.0))
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(6.0))
        .child(sigil_art(s, w * 0.6))
        .child(div().w_full().text_center().text_size(px(size)).line_height(px(14.0)).text_color(theme::fg()).child(s.name.clone()))
        .children(badge)
}

/// A sigil's or curse's art, `size` square: the sigil's icon in a cyan
/// frame, or a curse's skull on blood red (it has no card picture).
pub(crate) fn sigil_art(s: &SigilBadge, size: f32) -> Div {
    let frame = div().flex_none().size(px(size)).flex().items_center().justify_center().overflow_hidden().border_1();
    if s.curse {
        frame
            .border_color(theme::c(theme::BLOOD))
            .bg(theme::ca(0x3a0610, 0.95))
            .shadow(cy::halo(theme::ca(theme::BLOOD, 0.45), size * 0.3))
            .text_color(theme::ca(0xffd0d8, 1.0))
            .child(cy::ico("skull", size * 0.7))
    } else {
        frame
            .border_color(theme::cy())
            .bg(theme::ca(0x04121c, 0.9))
            .shadow(cy::halo(theme::cya(0.35), size * 0.3))
            .child(img(s.icon.clone()).size(px(size * 0.88)).object_fit(ObjectFit::Contain))
    }
}

/// A rule's face (the hand size limit): its icon centred in a card-sized
/// frame, lit like a card's.
fn rule_art(icon: &'static str, w: f32, h: f32) -> Div {
    div()
        .flex_none()
        .w(px(w))
        .h(px(h))
        .flex()
        .items_center()
        .justify_center()
        .border_1()
        .border_color(theme::cy())
        .bg(theme::ca(0x04121c, 0.9))
        .shadow(cy::halo(theme::cya(0.35), 16.0))
        .text_color(theme::cy())
        .child(cy::ico(icon, w * 0.62))
}

/// Card `id`'s art window, `s` square: a sigil's or curse's face, else
/// the crop of its picture.
pub(super) fn thumb(ask: &Ask, id: Option<CardId>, s: f32) -> Div {
    match id.and_then(|id| ask.b.sigil_badge(id)) {
        Some(badge) => sigil_art(badge, s),
        None => art_crop(ask.card_path(id), s),
    }
}
