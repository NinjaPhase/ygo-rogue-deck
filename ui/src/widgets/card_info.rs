//! A card's picture with its stats beside it, as the trunk's card panel
//! and the duel's info panel show it: level, Attribute and Type icons,
//! then ATK and DEF (lime raised, red lowered); a spell's or trap's icons.

use duel_core::card::{CardData, CardKind};
use gpui_kit::*;
use crate::scale::px;
use gpui_kit::base::{h_flex, v_flex};

use crate::theme;
use crate::widgets::card_icons::{self, attribute_icon, st_icon, type_icon};
use crate::widgets::cy;

/// The icons beside it.
const ICON: f32 = 26.0;
/// The figures beside them.
const FIG: f32 = 22.0;

/// One line beside the picture, ruled off from the one above unless
/// `first`.
pub fn stat_line(first: bool) -> Div {
    let line = h_flex().w_full().items_center().gap(px(8.0)).h(px(32.0));
    if first { line } else { line.h(px(40.0)).pt(px(8.0)).border_t_1().border_color(theme::cya(0.12)) }
}

/// ATK or DEF: its icon, the figure at the right; lime when raised (by
/// sigils, equips...), red when lowered, gold as printed.
pub fn stat(atk: bool, printed: i32, now: i32) -> Div {
    let rel = if atk { "stats/stat_atk.png" } else { "stats/stat_def.png" };
    let color = match now.cmp(&printed) {
        std::cmp::Ordering::Greater => theme::c(theme::LIME),
        std::cmp::Ordering::Less => theme::c(theme::RED),
        std::cmp::Ordering::Equal => theme::c(theme::GOLD),
    };
    let text = if now < 0 { "?".to_string() } else { now.to_string() };
    stat_line(false).children(card_icons::icon(rel, ICON)).child(div().flex_1()).child(cy::tab_num(text, FIG).text_color(color))
}

/// What is beside the picture: a monster's level (one star and the
/// number), Attribute and Type icons, ATK, DEF; a spell's or trap's
/// icons.
pub fn stats_beside(c: &CardData, stats: Option<(i32, i32)>) -> Div {
    let col = v_flex().flex_1().min_w_0().gap(px(10.0)).pt(px(2.0));
    let kinds = |icons: Vec<Option<Img>>| h_flex().ml_auto().gap(px(6.0)).children(icons.into_iter().flatten());
    match c.kind {
        CardKind::Monster => {
            let race = c.race.clone().unwrap_or_default();
            let (atk, def) = stats.unwrap_or((c.atk, c.def));
            let level = stat_line(true)
                .child(h_flex().gap(px(8.0)).items_center().children(card_icons::icon("stats/stat_level.png", ICON)).child(cy::tab_num(c.level.to_string(), FIG).text_color(theme::fg())))
                .child(kinds(vec![attribute_icon(c).and_then(|a| card_icons::icon(&a, ICON)), card_icons::icon(&type_icon(&race), ICON)]));
            col.child(level).child(stat(true, c.atk, atk)).child(stat(false, c.def, def))
        }
        // No words: the SPELL / TRAP icon, and the kind's symbol where a
        // monster's Type is (none for a Normal one).
        CardKind::Sigil => col,
        CardKind::Spell | CardKind::Trap => {
            let symbol = c.subtypes.iter().find_map(|s| st_icon(*s)).and_then(|r| card_icons::icon(r, ICON));
            col.child(stat_line(true).child(kinds(vec![attribute_icon(c).and_then(|a| card_icons::icon(&a, ICON)), symbol])))
        }
    }
}
