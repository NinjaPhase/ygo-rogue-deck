//! The Related slideout (Trunk "Related" tabs in docs/design/ui-themes,
//! the `trunk-related*` screens): LB on a card
//! slides a panel the trunk column's size in from the left, over the trunk,
//! listing the cards related to it (`card_relations`, built by
//! tools/cards/relations.py) in sections, most related first: the cards
//! that name it, its archetype, its Type, Attribute, Level, … any monster.
//! Sections with no cards are left out and the rest numbered 1.. in order.
//!
//! X flips between the cards you own and those you don't. A (or a click)
//! puts an owned copy in the deck, which stays in view. The card panel
//! (right) shows the highlighted card with the words that relate it lit
//! up. B or LB slides the panel away, the highlight going back to the card
//! it was opened on. Pictures four to a row or a compact list, by the
//! Display setting.

use std::collections::HashSet;
use std::time::{Duration, Instant};

use duel_core::card::{CardKind, Link, Relation};
use duel_core::{CardData, CardDb, CardId, SaveData};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use crate::scale::px;
use gpui_kit::base::{h_flex, v_flex};

use crate::app::AppView;
use crate::gamepad::PadButton;
use crate::paths::card_art_path;
use crate::screens::pack_fx::{ease_in_out, ease_out};
use crate::settings::{self, RelatedView};
use crate::theme;
use crate::widgets::card_detail;
use crate::widgets::card_icons::{self, attribute_icon, st_icon, type_icon};
use crate::widgets::card_tile::{count_badge, mini_card};
use crate::widgets::cy;
use crate::widgets::nav::{self, PadNav, Target};
use super::state::{add, select};
use super::{MINI_COLS, MINI_W, SIDE_W, TrunkView, glyph, in_deck, panel_plate};

/// The slide in, and out.
const OPEN: Duration = Duration::from_millis(260);
const CLOSE: Duration = Duration::from_millis(180);
/// The list's fade in after X flips it.
const FLIP: Duration = Duration::from_millis(160);
/// The lime flash on a card just put in the deck.
const ADDED: Duration = Duration::from_millis(700);
/// A list row's height, and its picture.
const ROW_H: f32 = 34.0;
const THUMB: f32 = crate::widgets::card_size::XS;

/// The open slideout.
#[derive(Debug)]
pub struct Related {
    /// The card it lists the relations of.
    pub card: CardId,
    /// The tile it was opened from, for the highlight to go back to.
    pub from: Option<ElementId>,
    /// Owned cards (else the ones not owned).
    pub owned: bool,
    pub scroll: ScrollHandle,
    pub opened: Instant,
    /// When it began to slide away.
    pub closing: Option<Instant>,
    /// When the list last changed (opened or flipped), for its fade.
    pub shown: Instant,
    /// The card last put in the deck from here, and when.
    pub added: Option<(CardId, Instant)>,
}

/// `t` of `d` at the animation speed, 0 to 1.
fn progress(since: Instant, d: Duration) -> f32 {
    let d = settings::scaled(d).as_secs_f32();
    if d <= 0.0 { 1.0 } else { (since.elapsed().as_secs_f32() / d).clamp(0.0, 1.0) }
}

/// Eased out with a little overshoot past 1.
fn back_out(t: f32) -> f32 {
    let (c1, u) = (1.1, t - 1.0);
    1.0 + (c1 + 1.0) * u * u * u + c1 * u * u
}

impl Related {
    pub fn new(card: CardId, from: Option<ElementId>, owned: bool) -> Self {
        let now = Instant::now();
        Self { card, from, owned, scroll: ScrollHandle::new(), opened: now, closing: None, shown: now, added: None }
    }

    /// How far in it has slid: 0 (out of sight) to 1 (over the trunk),
    /// a touch past 1 as it lands.
    pub fn slid(&self) -> f32 {
        match self.closing {
            Some(at) => 1.0 - ease_in_out(progress(at, CLOSE)),
            None => back_out(ease_out(progress(self.opened, OPEN))),
        }
    }

    /// Fully over the trunk (the trunk's cards then leave the screen).
    pub fn covers(&self) -> bool {
        self.closing.is_none() && progress(self.opened, OPEN) >= 1.0
    }

    /// It has slid away: time to drop it.
    pub fn gone(&self) -> bool {
        self.closing.is_some_and(|at| progress(at, CLOSE) >= 1.0)
    }

    /// Something in it still moves: the slide, the list's fade, a flash.
    pub fn moving(&self) -> bool {
        self.closing.is_some()
            || progress(self.opened, OPEN) < 1.0
            || progress(self.shown, FLIP) < 1.0
            || self.added.is_some_and(|(_, at)| progress(at, ADDED) < 1.0)
    }

    pub fn is_closing(&self) -> bool {
        self.closing.is_some()
    }

    /// X: the other list, from its top.
    pub fn flip(&mut self) {
        self.owned = !self.owned;
        self.shown = Instant::now();
        self.scroll.set_offset(point(px(0.0), px(0.0)));
    }

    /// The lime flash on `id`, 1 just after it went in the deck, to 0.
    pub fn added_t(&self, id: CardId) -> f32 {
        match self.added {
            Some((a, at)) if a == id => 1.0 - progress(at, ADDED),
            _ => 0.0,
        }
    }
}

/// One section: how its cards relate, and the cards.
#[derive(Debug)]
pub struct Section<'a> {
    pub link: Link,
    pub cards: Vec<&'a Relation>,
}

/// Owned: you have a copy (deck or trunk).
fn owned(save: &SaveData, id: CardId) -> bool {
    save.owned(id) > 0
}

/// The cards related to `card` you own (`want_owned`) or don't, by
/// section in list order, empty sections left out. Prints of one card
/// count once (the first that fits).
pub fn sections<'a>(db: &'a CardDb, save: &SaveData, card: CardId, want_owned: bool) -> Vec<Section<'a>> {
    let mut names = HashSet::new();
    let mut out: Vec<Section> = Vec::new();
    for r in db.related(card) {
        let Some(c) = db.get(r.id) else { continue };
        if owned(save, r.id) != want_owned || !names.insert(c.name.as_str()) {
            continue;
        }
        match out.last_mut() {
            Some(s) if s.link == r.link => s.cards.push(r),
            _ => out.push(Section { link: r.link, cards: vec![r] }),
        }
    }
    out
}

/// How many related cards are owned, and not.
pub fn counts(db: &CardDb, save: &SaveData, card: CardId) -> (usize, usize) {
    let n = |o| sections(db, save, card, o).iter().map(|s| s.cards.len()).sum();
    (n(true), n(false))
}

/// A related card's tile key.
pub fn key(id: CardId) -> ElementId {
    ("related", id as usize).into()
}

/// The first card listed, for the highlight.
pub fn first_key(db: &CardDb, save: &SaveData, card: CardId, want_owned: bool) -> Option<ElementId> {
    sections(db, save, card, want_owned).first().and_then(|s| s.cards.first()).map(|r| key(r.id))
}

/// The art a copy put in the deck from here takes: the trunk's first.
fn trunk_art(save: &SaveData, id: CardId) -> Option<String> {
    save.trunk_arts(id).into_iter().find(|(_, n)| *n > 0).and_then(|(a, _)| a)
}

/// A or a click on an owned card: a copy into the deck, with a flash.
fn add_related(this: &mut AppView, id: CardId) {
    let Some((_, save)) = this.trunk_mut() else { return };
    if save.in_trunk(id) == 0 {
        return;
    }
    let art = trunk_art(save, id);
    let before = save.deck.len() + save.extra.len();
    add(this, id, art.clone());
    let Some((t, save)) = this.trunk_mut() else { return };
    if save.deck.len() + save.extra.len() > before
        && let Some(r) = t.related.as_mut()
    {
        r.added = Some((id, Instant::now()));
    }
    t.selected_art = art;
}

/// What a section is about, as its heading says it.
fn label(link: Link, c: &CardData) -> String {
    let sub = c.subtypes.iter().find_map(|s| {
        let s = format!("{s:?}");
        (s != "Normal" && s != "Effect").then_some(s)
    });
    let kind = if c.kind == CardKind::Trap { "Trap" } else { "Spell" };
    match link {
        Link::Name => format!("\u{201c}{}\u{201d}", c.name),
        Link::Archetype => format!("{} archetype", c.name),
        Link::Race => c.race.as_deref().map(race_word).unwrap_or_default(),
        Link::Attribute => c.attribute.clone().unwrap_or_default().to_uppercase(),
        Link::Level => format!("Level {}", c.level),
        Link::Normal => "Normal Monster".into(),
        Link::Kind => match sub.as_deref() {
            Some("QuickPlay") => format!("Quick-Play {kind}"),
            Some(s) => format!("{s} {kind}"),
            None => kind.into(),
        },
        Link::SpellTrap => "Spell & Trap".into(),
        Link::AnySpell => "Any Spell".into(),
        Link::AnyTrap => "Any Trap".into(),
        Link::AnyMonster => "Any monster".into(),
    }
}

/// A Type as cards print it: `beast-warrior` → `Beast-Warrior`.
fn race_word(r: &str) -> String {
    if r == "winged" {
        return "Winged Beast".into();
    }
    let mut out = String::new();
    let mut up = true;
    for ch in r.chars() {
        out.extend(if up { ch.to_uppercase().collect::<Vec<_>>() } else { vec![ch] });
        up = ch == '-' || ch == ' ';
    }
    out
}

/// A section heading's picture: the card's own art for a name, the Type,
/// Attribute, level or spell icons, else a symbol.
fn link_icon(link: Link, c: &CardData, view: TrunkView) -> AnyElement {
    let icon = |rel: &str| card_icons::icon(rel, 18.0).map(IntoElement::into_any_element);
    let symbol = |name: &str| cy::ico(name, 16.0).text_color(theme::cy()).into_any_element();
    let found = match link {
        Link::Name | Link::Archetype => Some(thumb(card_art_path(view.img_dir, c.id, None), 18.0).into_any_element()),
        Link::Race => c.race.as_deref().and_then(|r| icon(&type_icon(r))),
        Link::Attribute => attribute_icon(c).and_then(|a| icon(&a)),
        Link::Level => icon("stats/stat_level.png"),
        Link::Kind => c.subtypes.iter().find_map(|s| st_icon(*s)).and_then(icon),
        Link::AnySpell => icon("attributes/att_spell.png"),
        Link::AnyTrap => icon("attributes/att_trap.png"),
        Link::SpellTrap => None,
        Link::Normal => Some(symbol("style")),
        Link::AnyMonster => Some(symbol("swords")),
    };
    found.unwrap_or_else(|| symbol("layers"))
}

/// A card's artwork window, cropped square from its scan, `size` across.
fn thumb(path: ImageSource, size: f32) -> Div {
    // The art sits about 12% in from the sides and 18% down the card.
    let w = size / 0.76;
    let h = w * card_detail::CARD_RATIO;
    div()
        .relative()
        .flex_none()
        .size(px(size))
        .overflow_hidden()
        .border_1()
        .border_color(theme::cya(0.3))
        .child(img(path).absolute().left(px(-0.12 * w)).top(px(-0.18 * h)).w(px(w)).h(px(h)))
}

/// A section's heading: its number, picture, what it is, how many.
fn heading(n: usize, link: Link, c: &CardData, count: usize, view: TrunkView, accent: Hsla) -> Div {
    h_flex()
        .w_full()
        .gap(px(8.0))
        .items_center()
        .pb(px(4.0))
        .border_b_1()
        .border_color(accent.opacity(0.25))
        .child(cy::tab_num(n.to_string(), 14.0).text_color(accent))
        .child(link_icon(link, c, view))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .overflow_hidden()
                .whitespace_nowrap()
                .font_family(theme::DISPLAY)
                .font_weight(FontWeight::BOLD)
                .text_size(px(12.0))
                .text_color(theme::fg())
                .child(label(link, c)),
        )
        .child(cy::tab_num(count.to_string(), 12.0).text_color(theme::muted()))
}

/// One card, as a picture or a line; a nav target either way.
fn card_el(r: &Relation, rel: &Related, list: bool, view: TrunkView, cx: &mut Context<AppView>) -> Stateful<Div> {
    let TrunkView { save, db, img_dir, .. } = view;
    let id = r.id;
    let key = key(id);
    let t = cx.global::<PadNav>().hot_t(&key);
    let have = owned(save, id);
    let left = save.in_trunk(id);
    let deck = in_deck(save, id);
    let path = card_art_path(img_dir, id, None);
    let flash = rel.added_t(id);
    let el = if list {
        let name = db.get(id).map(|c| c.name.clone()).unwrap_or_default();
        let edge = if have { theme::cy() } else { theme::mg() };
        div()
            .id(key.clone())
            .relative()
            .flex_none()
            .w_full()
            .h(px(ROW_H))
            .px(px(4.0))
            .flex()
            .items_center()
            .gap(px(8.0))
            .cursor_pointer()
            .border_1()
            .border_color(theme::mix(theme::cya(0.08), edge, t))
            .bg(theme::mix(theme::ca(0x000a10, 0.35), edge.opacity(0.14), t))
            .when(flash > 0.0, |d| d.bg(theme::c(theme::LIME).opacity(0.35 * flash)))
            .child(thumb(path, THUMB).when(!have, |d| d.opacity(0.45)))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .font_family(theme::BODY)
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_size(px(14.0))
                    .text_color(if have { theme::fg() } else { theme::muted() })
                    .child(name),
            )
            .when(left > 0, |d| d.child(count_badge(format!("×{left}"), theme::cy(), theme::c(theme::ON_LIT))))
            .when(deck > 0, |d| d.child(count_badge(deck.to_string(), theme::c(theme::LIME), theme::c(0x0b1a00))))
    } else {
        let dim = have && left > 0 && save.can_add(db, id).is_err();
        // Not owned: a faded ghost, its edge magenta when lit.
        mini_card(key.clone(), path, MINI_W, left, deck, dim, t)
            .when(!have && t > 0.0, |d| d.child(div().absolute().inset_0().border_2().border_color(theme::mg().opacity(t))))
            .when(flash > 0.0, |d| d.child(div().absolute().inset_0().bg(theme::c(theme::LIME).opacity(0.45 * flash))))
    };
    let target = Target::new(key).group("related").scroll(&rel.scroll).on_focus(move |this, _, _| {
        select(this, id, None);
    });
    let activate: Option<nav::Action> = (have && left > 0).then(|| -> nav::Action { Box::new(move |this, _, _| add_related(this, id)) });
    let hover: nav::Action = Box::new(move |this, _, cx| {
        if !cx.global::<PadNav>().gamepad() {
            select(this, id, None);
        }
    });
    nav::custom(target, true, el, cx, activate, Some(hover))
}

/// The slideout, `rel` open on the trunk; `None` once it has gone.
pub(super) fn related_panel(view: TrunkView, rel: &Related, mode: RelatedView, cx: &mut Context<AppView>) -> Option<Div> {
    let TrunkView { save, db, img_dir, .. } = view;
    let card = db.get(rel.card)?;
    let accent = if rel.owned { theme::cy() } else { theme::mg() };
    let list = mode == RelatedView::List;
    let shown = sections(db, save, rel.card, rel.owned);
    let (n_owned, n_unowned) = counts(db, save, rel.card);

    let close = |this: &mut AppView, _: &MouseDownEvent, _: &mut Window, cx: &mut Context<AppView>| {
        super::state::close_related(this);
        cx.notify();
    };
    let head = h_flex()
        .flex_none()
        .w_full()
        .gap(px(10.0))
        .items_center()
        .child(cy::ico("stacks", 24.0).text_color(accent))
        .child(
            v_flex()
                .flex_1()
                .min_w_0()
                .child(cy::title("Related", 18.0))
                .child(
                    h_flex()
                        .gap(px(6.0))
                        .items_center()
                        .min_w_0()
                        .child(div().text_size(px(12.0)).text_color(theme::muted()).child("to"))
                        .child(thumb(card_art_path(img_dir, card.id, None), 16.0))
                        .child(
                            div()
                                .min_w_0()
                                .overflow_hidden()
                                .whitespace_nowrap()
                                .font_family(theme::BODY)
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_size(px(13.0))
                                .text_color(theme::fg())
                                .child(card.name.clone()),
                        ),
                ),
        )
        .child(div().id("related-close").cursor_pointer().on_mouse_down(MouseButton::Left, cx.listener(close)).child(glyph(view, PadButton::B, cx)));

    // Owned N | Unowned N, X flips.
    let half = |own: bool, n: usize, cx: &mut Context<AppView>| {
        let on = own == rel.owned;
        let color = if own { theme::cy() } else { theme::mg() };
        div()
            .id(if own { "related-owned" } else { "related-unowned" })
            .flex_1()
            .h(px(28.0))
            .flex()
            .items_center()
            .justify_center()
            .gap(px(6.0))
            .cursor_pointer()
            .border_1()
            .border_color(if on { color } else { theme::cya(0.15) })
            .bg(if on { color.opacity(0.16) } else { theme::ca(0x000a10, 0.3) })
            .font_family(theme::DISPLAY)
            .font_weight(FontWeight::BOLD)
            .text_size(px(11.0))
            .text_color(if on { theme::fg() } else { theme::muted() })
            .child(if own { "OWNED" } else { "UNOWNED" })
            .child(cy::tab_num(n.to_string(), 12.0).text_color(if on { color } else { theme::muted() }))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, _: &MouseDownEvent, _, cx| {
                    if this.trunk_mut().and_then(|(t, _)| t.related.as_ref()).is_some_and(|r| r.owned != own) {
                        super::state::flip_related(this);
                    }
                    cx.notify();
                }),
            )
    };
    let seg = h_flex()
        .flex_none()
        .w_full()
        .gap(px(6.0))
        .items_center()
        .child(half(true, n_owned, cx))
        .child(half(false, n_unowned, cx))
        .child(glyph(view, PadButton::X, cx));

    let mut body = v_flex().w_full().px(px(4.0)).pt(px(8.0)).pb(px(24.0)).gap(px(14.0));
    for (i, s) in shown.iter().enumerate() {
        let cards: Vec<_> = s.cards.iter().map(|r| card_el(r, rel, list, view, cx)).collect();
        let mut sec = v_flex().w_full().gap(px(8.0)).child(heading(i + 1, s.link, card, s.cards.len(), view, accent));
        if list {
            sec = sec.child(v_flex().w_full().gap(px(4.0)).children(cards));
        } else {
            let mut it = cards.into_iter().peekable();
            while it.peek().is_some() {
                let row: Vec<_> = it.by_ref().take(MINI_COLS).collect();
                let pad = MINI_COLS - row.len();
                sec = sec.child(
                    h_flex().w_full().justify_between().children(row).children((0..pad).map(|_| div().flex_none().w(px(MINI_W)))),
                );
            }
        }
        body = body.child(sec);
    }
    if shown.is_empty() {
        let text = if rel.owned { "You own none of the cards related to this one." } else { "You own every card related to this one." };
        body = body.child(div().px_2().text_sm().text_color(theme::muted()).child(text));
    }
    let fade = ease_out(progress(rel.shown, FLIP));
    let scroll = h_flex()
        .relative()
        .flex_1()
        .min_h_0()
        .gap(px(6.0))
        .child(
            div()
                .id("related-scroll")
                .flex_1()
                .min_w_0()
                .h_full()
                .overflow_y_scroll()
                .track_scroll(&rel.scroll)
                .opacity(fade)
                .child(body),
        )
        .child(card_detail::scroll_rail(&rel.scroll));

    let slid = rel.slid();
    Some(
        v_flex()
            .absolute()
            .top_0()
            .bottom_0()
            .left(px(-(SIDE_W + super::MARGIN) * (1.0 - slid)))
            .w(px(SIDE_W))
            .p(px(12.0))
            .gap(px(10.0))
            .opacity(slid.clamp(0.0, 1.0))
            .occlude()
            .child(panel_plate(16.0))
            .child(div().absolute().top_0().bottom_0().right_0().w(px(2.0)).bg(accent.opacity(0.6)))
            .child(head)
            .child(seg)
            .child(scroll),
    )
}

/// The ranges of `words` in `text`, first found first, none overlapping.
pub fn marks(text: &str, words: &[String]) -> Vec<std::ops::Range<usize>> {
    let mut out: Vec<std::ops::Range<usize>> = Vec::new();
    for w in words.iter().filter(|w| !w.is_empty()) {
        for (at, _) in text.match_indices(w.as_str()) {
            let r = at..at + w.len();
            if !out.iter().any(|o| o.start < r.end && r.start < o.end) {
                out.push(r);
            }
        }
    }
    out.sort_by_key(|r| r.start);
    out
}

/// The words that relate the shown card, while it is listed in `rel`.
pub fn matched<'a>(db: &'a CardDb, rel: &Related, id: CardId) -> Option<&'a [String]> {
    db.related(rel.card).iter().find(|r| r.id == id).map(|r| r.matched.as_slice())
}
