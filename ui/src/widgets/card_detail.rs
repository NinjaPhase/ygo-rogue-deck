//! A card's details in the Cyberse style (the mockup's `.inspect` panel,
//! docs/design/ui-themes/themes/cyberse.css): its picture framed in cyan light,
//! a rarity bar, its name, its stars, Attribute and Type, and ATK/DEF in
//! big figures, a stat raised by sigils in green ("2300 → 2600").
//! The shop and the trunk both show cards this way.


use duel_core::card::{CardData, CardKind, Rarity, Subtype};
use gpui_kit::base::{h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use crate::scale::px;

use crate::widgets::card_icons;
use crate::widgets::cy;
use crate::theme;
use crate::files::img;

/// Card height / width.
pub const CARD_RATIO: f32 = 1.457;
/// Pack art is 400×733: height / width.
pub const PACK_RATIO: f32 = 733.0 / 400.0;

/// A pack's picture, fitted to `w`×`h`: Spirit Mode's of two halves is one
/// picture over another.
pub fn pack_picture(dir: &std::path::Path, set: &duel_core::card::CardSet, w: f32, h: f32) -> Div {
    let layer = |p: &str| img(dir.join(p)).absolute().top_0().left_0().size_full().object_fit(ObjectFit::Contain);
    div().relative().flex_none().w(px(w)).h(px(h)).children(set.pack_images().map(layer).collect::<Vec<_>>())
}

/// A rarity as the mockup tags it: Ultra (and Secret) in a pink → yellow
/// shimmer, Super in cyan, Rare in blue, the rest outlined. `long`: the
/// full name ("ULTRA RARE") across the width, as over the detail; else the
/// short one ("ULTRA"), as under a card for sale.
pub fn rarity_tag(r: Rarity, long: bool) -> Div {
    let text = if long {
        r.label().to_uppercase()
    } else {
        match r {
            Rarity::Common => "COMMON",
            Rarity::ShortPrint => "SHORT PRINT",
            Rarity::Rare => "RARE",
            Rarity::Super => "SUPER",
            Rarity::Ultra => "ULTRA",
            Rarity::Secret => "SECRET",
        }
        .to_string()
    };
    let tag = div()
        .flex()
        .items_center()
        .px(px(6.0))
        .h(px(15.0))
        .font_family(theme::DISPLAY)
        .font_weight(FontWeight::BOLD)
        .child(cy::spaced(&text, 9.0, 0.14));
    match r {
        Rarity::Ultra | Rarity::Secret => tag
            .text_color(theme::c(0x1a0016))
            .bg(linear_gradient(90.0, linear_color_stop(theme::c(0xff8af0), 0.0), linear_color_stop(theme::c(0xfff38a), 1.0))),
        Rarity::Super => tag.text_color(theme::c(theme::ON_LIT)).bg(theme::cy()),
        Rarity::Rare => tag.text_color(gpui_kit::white()).bg(theme::c(0x3156d6)),
        Rarity::Common | Rarity::ShortPrint => tag.text_color(theme::muted()).border_1().border_color(hsla(0.52, 0.6, 0.8, 0.3)),
    }
}

/// A card's picture `w` wide, at the card's shape.
pub fn card_image(path: impl Into<ImageSource>, w: f32) -> Img {
    img(path).w(px(w)).h(px(w * CARD_RATIO)).object_fit(ObjectFit::Contain)
}

/// A card's picture `w` wide, outlined in cyan with a glow round it.
pub fn framed(path: ImageSource, w: f32) -> Div {
    div()
        .flex_none()
        .w(px(w))
        .h(px(w * CARD_RATIO))
        .border_1()
        .border_color(theme::cy())
        .shadow(vec![BoxShadow {
            color: theme::cya(0.4),
            offset: point(px(0.0), px(0.0)),
            blur_radius: px(24.0),
            spread_radius: px(0.0),
            inset: false,
        }])
        .child(img(path).size_full().object_fit(ObjectFit::Contain))
}

/// An Attribute's colour.
pub fn attr_color(attr: &str) -> Hsla {
    theme::c(match attr.to_ascii_uppercase().as_str() {
        "DARK" => 0xc58bff,
        "LIGHT" => 0xffe680,
        "FIRE" => 0xff7a45,
        "WATER" => 0x4fc3ff,
        "EARTH" => 0xd2a86e,
        "WIND" => 0x7dff9a,
        "DIVINE" => theme::GOLD,
        _ => 0xaaeef5,
    })
}

/// An icon from the card icon set (`assets/img/icons`), or nothing.
fn icon(rel: &str, size: f32) -> Option<Img> {
    card_icons::icon(rel, size)
}


/// A monster's kind word: Fusion, Ritual, Toon, Spirit, Union, Flip,
/// Effect or Normal.
pub fn monster_kind(c: &CardData) -> &'static str {
    let has = |s: Subtype| c.subtypes.contains(&s);
    [
        (Subtype::Fusion, "Fusion"),
        (Subtype::Ritual, "Ritual"),
        (Subtype::Toon, "Toon"),
        (Subtype::Spirit, "Spirit"),
        (Subtype::Union, "Union"),
        (Subtype::Flip, "Flip"),
        (Subtype::Effect, "Effect"),
    ]
    .into_iter()
    .find(|(s, _)| has(*s))
    .map_or("Normal", |(_, k)| k)
}

/// [`meta_line`] at a size: `text` px words, `icon` px icons and `star` px
/// stars. `kind`: a monster's kind word ("/ NORMAL") after its Type.
pub fn meta_line_sized(c: &CardData, text: f32, icon_px: f32, star: f32, kind: bool) -> Div {
    let line = h_flex().gap_2().items_center().flex_wrap().font_family(theme::MONO).text_size(px(text));
    let labelled = |rel: Option<String>, label: String, color: Hsla| {
        h_flex().gap_1().items_center().text_color(color).children(rel.and_then(|r| icon(&r, icon_px))).child(label)
    };
    let sep = || div().text_color(theme::muted()).child("/");
    match c.kind {
        CardKind::Monster => {
            let attr = c.attribute.clone().unwrap_or_default().to_uppercase();
            let race = c.race.clone().unwrap_or_default();
            let race_label = duel_core::rogue::race_label(&race).to_uppercase();
            let stars = (0..c.level.min(12)).map(|_| match icon("stats/stat_level.png", star) {
                Some(i) => i.into_any_element(),
                None => cy::ico("star", star).text_color(theme::c(theme::GOLD)).into_any_element(),
            });
            let line = line
                .child(labelled(card_icons::attribute_icon(c), attr.clone(), attr_color(&attr)))
                .when(kind, |d| d.child(sep()))
                .child(labelled(Some(card_icons::type_icon(&race)), race_label, theme::muted()))
                .when(kind, |d| d.child(sep()).child(div().text_color(theme::muted()).child(monster_kind(c).to_uppercase())));
            v_flex().gap_1().child(h_flex().gap(px(1.0)).children(stars)).child(line)
        }
        CardKind::Sigil => line.child(div().text_color(theme::muted()).child("SIGIL")),
        CardKind::Spell | CardKind::Trap => {
            let (kind_word, color) = if c.kind == CardKind::Spell { ("SPELL", 0x3ddc97) } else { ("TRAP", 0xff5fb0) };
            let first = c.subtypes.first().copied();
            let sub = match first {
                Some(Subtype::QuickPlay) => "QUICK-PLAY".to_string(),
                Some(s) if card_icons::st_icon(s).is_some() => format!("{s:?}").to_uppercase(),
                _ => "NORMAL".to_string(),
            };
            line.child(labelled(card_icons::attribute_icon(c), kind_word.to_string(), theme::c(color)))
                .when(kind, |d| d.child(sep()))
                .child(labelled(first.and_then(card_icons::st_icon).map(str::to_string), sub, theme::muted()))
        }
    }
}

/// `n` with thousands separators ("2,600"); "?" when unknown (negative).
pub fn thousands(n: i32) -> String {
    if n < 0 {
        return "?".to_string();
    }
    let digits = n.to_string();
    let mut out = String::new();
    for (i, ch) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

/// One stat in big figures, its icon first (the mockup's `.cz-stats`):
/// `now`, lime when raised (red when lowered) with the printed value
/// struck through after it; else gold.
pub fn stat_struck(atk_side: bool, printed: i32, now: i32, size: f32) -> Div {
    let rel = if atk_side { "stats/stat_atk.png" } else { "stats/stat_def.png" };
    let color = match now.cmp(&printed) {
        std::cmp::Ordering::Greater => theme::c(theme::LIME),
        std::cmp::Ordering::Less => theme::c(theme::RED),
        std::cmp::Ordering::Equal => theme::c(theme::GOLD),
    };
    h_flex()
        .gap(px(6.0))
        .items_center()
        .children(icon(rel, size))
        .child(cy::num(thousands(now), size).text_color(color))
        .when(now != printed, |d| {
            d.child(cy::bold(size * 0.55).ml_1().text_color(theme::muted()).line_through().child(thousands(printed)))
        })
}

/// A card's rarity tag and set: "[ULTRA] LOB-007 · Legend of Blue Eyes
/// White Dragon".
pub fn set_line(rarity: Option<Rarity>, set: Option<&str>) -> Div {
    h_flex()
        .gap_3()
        .items_center()
        .min_w_0()
        .children(rarity.map(|r| rarity_tag(r, false)))
        .children(set.map(|s| div().min_w_0().truncate().font_family(theme::MONO).text_size(px(12.0)).text_color(theme::muted()).child(s.to_string())))
}

/// A bar that scrolls `handle`'s content, drawn at the right of its
/// (relative) parent: a thin track and a thumb sized to the view, from the
/// last layout. Nothing when everything fits.
pub fn scrollbar(handle: &ScrollHandle) -> Option<Div> {
    let max = crate::scale::design(handle.max_offset().y);
    let view = crate::scale::design(handle.bounds().size.height);
    (max > 1.0 && view > 0.0).then(|| {
        let thumb = (view * view / (view + max)).max(24.0);
        let at = (-crate::scale::design(handle.offset().y) / max).clamp(0.0, 1.0) * (view - thumb);
        div()
            .absolute()
            .top_0()
            .bottom_0()
            .right(px(-8.0))
            .w(px(4.0))
            .bg(theme::cya(0.1))
            .child(div().absolute().left_0().w_full().top(px(at)).h(px(thumb)).bg(theme::cya(0.7)))
    })
}

/// A card's text in an inset box (the mockup's `.tdi-text`, shared by the
/// trunk, shop and duel details): `size` px mono in `color`, filling the
/// room it is given, scrolled by `handle` (the right stick), with a thin
/// bar at its right when it overflows.
pub fn text_box(id: impl Into<ElementId>, text: impl Into<SharedString>, color: Hsla, size: f32, handle: &ScrollHandle) -> Div {
    text_box_with(id, text.into(), color, size, handle)
}

/// [`text_box`] with the `marks` ranges of `text` lit up in `mark`.
pub fn text_box_marked(
    id: impl Into<ElementId>,
    text: impl Into<SharedString>,
    marks: Vec<std::ops::Range<usize>>,
    mark: Hsla,
    color: Hsla,
    size: f32,
    handle: &ScrollHandle,
) -> Div {
    let style = HighlightStyle {
        color: Some(mark),
        background_color: Some(mark.opacity(0.16)),
        font_weight: Some(FontWeight::BOLD),
        ..Default::default()
    };
    let text = StyledText::new(text.into()).with_highlights(marks.into_iter().map(|r| (r, style)));
    text_box_with(id, text, color, size, handle)
}

/// [`text_box`] around any element (its lines at `size`, in `color`).
pub fn text_box_with(id: impl Into<ElementId>, text: impl IntoElement, color: Hsla, size: f32, handle: &ScrollHandle) -> Div {
    div()
        .relative()
        .flex_1()
        .min_h_0()
        .pl(px(8.0))
        .pr(px(14.0))
        .py(px(5.0))
        .bg(theme::ca(0x000a10, 0.55))
        .border_1()
        .border_color(theme::cya(0.2))
        .child(
            div()
                .relative()
                .size_full()
                .child(
                    div()
                        .id(id.into())
                        .size_full()
                        .overflow_y_scroll()
                        .track_scroll(handle)
                        .font_family(theme::MONO)
                        .text_size(px(size))
                        .line_height(px((size * 1.3).round()))
                        .text_color(color)
                        .child(text),
                )
                .children(scrollbar(handle)),
        )
}

/// A list's scroll rail (the mockup's `.td-bar`), set beside the list it
/// scrolls: an arrow at each end, bright while there is more that way, and
/// a lit thumb sized to the view, from `handle`'s last layout. It shows
/// (a full thumb) when everything fits.
pub fn scroll_rail(handle: &ScrollHandle) -> Div {
    let max = crate::scale::design(handle.max_offset().y).max(0.0);
    let view = crate::scale::design(handle.bounds().size.height);
    let at = (-crate::scale::design(handle.offset().y)).clamp(0.0, max);
    let (size, top) = if max > 1.0 && view > 0.0 { (view / (view + max), at / (view + max)) } else { (1.0, 0.0) };
    let arrow = |up: bool, lit: bool| {
        let color = if lit { theme::cy() } else { theme::cya(0.3) };
        canvas(
            |_, _, _| {},
            move |b, _, window, _| {
                let (x0, y0) = (b.origin.x, b.origin.y);
                let (w, h) = (b.size.width, b.size.height);
                let mut p = PathBuilder::fill();
                if up {
                    p.move_to(point(x0 + w / 2.0, y0));
                    p.line_to(point(x0 + w, y0 + h));
                    p.line_to(point(x0, y0 + h));
                } else {
                    p.move_to(point(x0, y0));
                    p.line_to(point(x0 + w, y0));
                    p.line_to(point(x0 + w / 2.0, y0 + h));
                }
                p.close();
                if let Ok(path) = p.build() {
                    window.paint_path(path, color);
                }
            },
        )
        .flex_none()
        .w(px(10.0))
        .h(px(7.0))
    };
    v_flex()
        .flex_none()
        .w(px(14.0))
        .h_full()
        .pt(px(4.0))
        .items_center()
        .child(arrow(true, at > 1.0))
        .child(
            div()
                .relative()
                .flex_1()
                .w(px(6.0))
                .my(px(4.0))
                .bg(theme::cya(0.08))
                .border_1()
                .border_color(theme::cya(0.18))
                .child(
                    div()
                        .absolute()
                        .left_0()
                        .right_0()
                        .top(relative(top))
                        .h(relative(size))
                        .bg(linear_gradient(180.0, linear_color_stop(theme::cy(), 0.0), linear_color_stop(theme::cy2(), 1.0)))
                        .shadow(cy::halo(theme::cya(0.6), 8.0)),
                ),
        )
        .child(arrow(false, at < max - 1.0))
}
