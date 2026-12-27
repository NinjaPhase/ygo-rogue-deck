//! A card's kind drawn with icons (from Yugioh-Icons, `assets/img/icons/ygo`):
//! a monster's level stars, attribute and type, and ATK/DEF; a spell's or
//! trap's icon and kind. Shown in the card info panels.

use std::path::PathBuf;

use duel_core::CardData;
use duel_core::card::{CardKind, Subtype};
use gpui_kit::base::{h_flex, v_flex};
use gpui_kit::component::StyledExt as _;
use gpui_kit::*;
use crate::scale::px;

use crate::theme;

#[cfg(test)]
use crate::paths::ROOT;
use crate::files::{Files, img};

/// Attribute, type and stat icons.
const ICON: f32 = 18.0;
/// Level stars.
const STAR: f32 = 16.0;
/// The attribute (EARTH, SPELL, ...) and a stat (ATK 1200) take a fixed
/// width, so what follows them stays put from card to card.
const ATTR_W: f32 = 76.0;
const STAT_W: f32 = 76.0;

/// UI icons: `DUEL_ICONS`, or `assets/img/icons`.
pub fn icons_dir() -> PathBuf {
    crate::paths::path_from("DUEL_ICONS", "assets/img/icons")
}

/// An icon's path under `ygo/`.
fn ygo(rel: &str) -> PathBuf {
    icons_dir().join("ygo").join(rel)
}

/// The attribute icon: the monster's attribute, or SPELL / TRAP.
pub fn attribute_icon(c: &CardData) -> Option<String> {
    match c.kind {
        CardKind::Spell => Some("attributes/att_spell.png".into()),
        CardKind::Trap => Some("attributes/att_trap.png".into()),
        CardKind::Sigil => None,
        CardKind::Monster => c.attribute.as_ref().map(|a| format!("attributes/att_{}.png", a.to_lowercase())),
    }
}

/// The monster type icon for a race as the database names it.
pub fn type_icon(race: &str) -> String {
    let name = race.to_lowercase().replace(['-', ' '], "_");
    let name = if name == "winged" { "winged_beast".to_string() } else { name };
    format!("monster_types/type_{name}.png")
}

/// The spell/trap type icon (none for Normal ones).
pub fn st_icon(s: Subtype) -> Option<&'static str> {
    Some(match s {
        Subtype::Equip => "st_types/st_equip.png",
        Subtype::Field => "st_types/st_field.png",
        Subtype::Continuous => "st_types/st_continuous.png",
        Subtype::QuickPlay => "st_types/st_quickplay.png",
        Subtype::Counter => "st_types/st_counter.png",
        Subtype::Ritual => "st_types/st_ritual.png",
        _ => return None,
    })
}

/// "sea serpent" -> "Sea Serpent", "beast-warrior" -> "Beast-Warrior".
pub(crate) fn title(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut up = true;
    for ch in s.chars() {
        out.extend(if up { ch.to_uppercase().collect::<Vec<_>>() } else { vec![ch] });
        up = ch == ' ' || ch == '-';
    }
    out
}

/// An icon of `size`, or nothing if its file is missing (the label next to
/// it still says what it is).
pub(crate) fn icon(rel: &str, size: f32) -> Option<Img> {
    let path = ygo(rel);
    path.on_disk().then(|| img(path).size(px(size)).flex_none())
}

/// `[icon] label`.
fn labelled(rel: Option<&str>, label: String) -> Div {
    h_flex()
        .gap_1()
        .items_center()
        .children(rel.and_then(|r| icon(r, ICON)))
        .child(label)
}

/// `[ATK or DEF icon] value` in `color`; `atk` picks the icon. Falls back
/// to "ATK" / "DEF" text when the icon is missing.
pub fn stat_row(atk: bool, value: impl Into<SharedString>, color: Hsla) -> Div {
    let rel = if atk { "stats/stat_atk.png" } else { "stats/stat_def.png" };
    let label = if atk { "ATK" } else { "DEF" };
    h_flex()
        .gap_1()
        .items_center()
        .text_sm()
        .font_bold()
        .text_color(color)
        .w(px(STAT_W))
        .flex_none()
        .child(icon(rel, ICON).map_or_else(|| div().child(label).into_any_element(), IntoElement::into_any_element))
        .child(value.into())
}

/// A raised ATK/DEF (green).
pub const RAISED: u32 = 0x4ade80;

/// The rows that describe what kind of card `c` is: for a monster its level
/// stars, `attribute / type` and ATK/DEF; for a spell or trap
/// `SPELL / Equip`.
pub fn card_meta(c: &CardData) -> Div {
    card_meta_with(c, None)
}

/// [`card_meta`], with a monster's effective ATK/DEF (e.g. with sigils)
/// shown in place of the printed ones: green where raised.
pub fn card_meta_with(c: &CardData, stats: Option<(i32, i32)>) -> Div {
    let line = || h_flex().gap_2().items_center().text_xs().text_color(white());
    match c.kind {
        CardKind::Monster => {
            let attr = c.attribute.clone().unwrap_or_default().to_uppercase();
            let race = c.race.clone().unwrap_or_default();
            let stars = (0..c.level).filter_map(|_| icon("stats/stat_level.png", STAR)).collect::<Vec<_>>();
            let stars = if stars.len() == c.level as usize {
                h_flex().gap_0p5().flex_wrap().children(stars)
            } else {
                div().text_xs().child(format!("Level {}", c.level))
            };
            let (atk, def) = stats.unwrap_or((c.atk, c.def));
            let stat_color = |now: i32, printed: i32| {
                if now > printed { rgb(RAISED).into() } else { theme::c(theme::GOLD) }
            };
            v_flex()
                .gap_1()
                .child(stars)
                .child(
                    line()
                        .child(labelled(attribute_icon(c).as_deref(), attr).w(px(ATTR_W)).flex_none())
                        .child("/")
                        .child(labelled(Some(&type_icon(&race)), title(&race))),
                )
                .child(
                    h_flex()
                        .gap_2()
                        .child(stat_row(true, atk.to_string(), stat_color(atk, c.atk)))
                        .child(stat_row(false, def.to_string(), stat_color(def, c.def))),
                )
        }
        CardKind::Sigil => line().child("SIGIL"),
        CardKind::Spell | CardKind::Trap => {
            let kind = if c.kind == CardKind::Spell { "SPELL" } else { "TRAP" };
            let sub = c.subtypes.first().copied().filter(|s| st_icon(*s).is_some());
            let sub_name = match sub {
                Some(Subtype::QuickPlay) => "Quick-Play".to_string(),
                Some(s) => format!("{s:?}"),
                None => "Normal".to_string(),
            };
            line()
                .child(labelled(attribute_icon(c).as_deref(), kind.to_string()).w(px(ATTR_W)).flex_none())
                .child("/")
                .child(labelled(sub.and_then(st_icon), sub_name))
        }
    }
}

#[cfg(test)]
mod tests {
    // Not `super::*`: gpui's `test` macro would shadow the built-in one.
    use duel_core::card::Subtype;

    use super::{ROOT, attribute_icon, st_icon, title, type_icon, ygo};

    #[test]
    fn names_map_to_icon_files() {
        assert_eq!(type_icon("winged"), "monster_types/type_winged_beast.png");
        assert_eq!(type_icon("beast-warrior"), "monster_types/type_beast_warrior.png");
        assert_eq!(type_icon("sea serpent"), "monster_types/type_sea_serpent.png");
        assert_eq!(title("sea serpent"), "Sea Serpent");
        assert_eq!(title("beast-warrior"), "Beast-Warrior");
        assert_eq!(st_icon(Subtype::Normal), None);
    }

    /// Every attribute, type and spell/trap kind in the card database has
    /// an icon on disk.
    #[test]
    fn every_card_in_the_database_has_its_icons() {
        let db_path = format!("{ROOT}/assets/data/cards/cards.db");
        if !std::path::Path::new(&db_path).exists() || !ygo("stats").exists() {
            return; // assets not present
        }
        let db = duel_core::CardDb::load(&db_path).unwrap();
        let mut missing = Vec::new();
        for c in db.ids().into_iter().filter_map(|id| db.get(id)) {
            let mut want: Vec<String> = attribute_icon(c).into_iter().collect();
            if let Some(r) = &c.race {
                want.push(type_icon(r));
            }
            want.extend(c.subtypes.iter().filter_map(|s| st_icon(*s)).map(String::from));
            for rel in want {
                if !ygo(&rel).exists() && !missing.contains(&rel) {
                    missing.push(rel);
                }
            }
        }
        assert!(missing.is_empty(), "missing icons: {missing:?}");
    }
}
