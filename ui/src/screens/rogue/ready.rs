//! Between rounds: the status bar, the next opponent and the round track.

use std::path::Path;

use duel_core::card::{CardDb, CardKind};
use duel_core::rogue::{self, OpponentDef, RogueData, RogueRun};
use duel_core::SaveData;
use gpui_kit::*;
use crate::scale::px;
use gpui_kit::base::{h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;

use crate::app::AppView;
use crate::paths::{Paths, card_art_path};
use crate::theme;
use crate::widgets::card_detail::card_image;
use crate::widgets::cy;
use crate::widgets::deck_stats::kind_ratio;
use crate::widgets::nav::{self, Target};
use super::actions::{enter_shop, press_duel};
use super::sigils::sigil_column;
use super::RogueState;
use crate::files::{Files, img};

/// The round screen's columns: the opponent and menu, the sigil panel.
const LEFT_W: f32 = 420.0;
/// The status bar between rounds.
const STATUS_H: f32 = 64.0;

/// "ROUND 3 /9" and the run's progress: a segment per round, the won ones
/// lit, the next in magenta.
pub(crate) fn round_meter(run: &RogueRun, data: &RogueData) -> Div {
    let rounds = data.rounds();
    // The labels sit on the big number's baseline: each line as tall as its
    // text, and Orbitron's baseline about a fifth up from the bottom.
    let big = 32.0;
    let small = |size: f32, text: String| {
        div()
            .font_family(theme::DISPLAY)
            .text_size(px(size))
            .line_height(px(size))
            .pb(px((big - size) * 0.2))
            .text_color(theme::muted())
            .child(text)
    };
    h_flex()
        .gap_3()
        .items_center()
        .child(
            h_flex()
                .gap_2()
                .items_end()
                .child(small(13.0, "ROUND".into()))
                .child(cy::num((run.round + 1).min(rounds).to_string(), big).line_height(px(big)))
                .child(small(14.0, format!("/{rounds}"))),
        )
        .child(h_flex().gap(px(3.0)).children((0..rounds).map(|i| {
            let c = if i < run.round {
                theme::cy()
            } else if i == run.round {
                theme::mg()
            } else if data.round(i).shadow {
                theme::ca(theme::BLOOD, 0.35)
            } else {
                theme::cya(0.16)
            };
            div().w(px(18.0)).h(px(6.0)).bg(c)
        })))
}

/// The run's status between rounds: round, coins, deck, sigils.
pub(crate) fn status_bar(run: &RogueRun, save: &SaveData, data: &RogueData) -> Div {
    let deck_ok = save.deck.len() >= save.deck_min();
    // Spirit Mode: of its slots.
    let sigils = if run.spirit.is_some() { format!("{}/{}", run.sigils.len(), run.slots(data)) } else { run.held(data).count().to_string() };
    let label = |t: &str| div().font_family(theme::MONO).text_xs().text_color(theme::muted()).child(t.to_string());
    h_flex()
        .w_full()
        .flex_none()
        .h(px(STATUS_H))
        .px(px(theme::MENU_LEFT))
        .gap_6()
        .items_center()
        .border_b_1()
        .border_color(theme::cya(0.25))
        .bg(linear_gradient(180.0, linear_color_stop(theme::ca(theme::DEEP, 0.95), 0.0), linear_color_stop(theme::ca(theme::BG, 0.7), 1.0)))
        .child(round_meter(run, data))
        .when(data.round(run.round).shadow && !run.is_over(), |d| d.child(cy::shadow_tag()))
        // The Challenge level, and level 6's curses kept for every duel.
        .when(run.challenge > 0, |d| {
            d.child(
                h_flex()
                    .gap_1()
                    .items_center()
                    .child(crate::widgets::text::stat("local_fire_department", theme::c(0xffb04d), format!("LV. {}", run.challenge)))
                    .child(label("CHALLENGE")),
            )
        })
        .when(!run.persistent_curses.is_empty(), |d| {
            let names: Vec<String> = rogue::tally(data, &run.persistent_curses)
                .into_iter()
                .map(|(c, n)| if n > 1 { format!("{} \u{d7}{n}", c.name) } else { c.name.clone() })
                .collect();
            d.child(crate::widgets::text::stat("skull", theme::ca(theme::BLOOD, 0.95), names.join(" · ")))
        })
        .child(div().flex_1())
        .child(
            h_flex()
                .gap_1()
                .items_center()
                .child(crate::widgets::text::stat_fixed(
                    "favorite",
                    if run.lp < 2000 { rgb(theme::RED).into() } else { theme::cy() },
                    run.lp.to_string(),
                    5,
                ))
                .child(label("LP")),
        )
        .child(crate::widgets::text::stat_fixed("monetization_on", rgb(theme::GOLD).into(), save.coins.to_string(), 5).text_color(rgb(theme::GOLD)))
        .child(
            h_flex()
                .gap_1()
                .items_center()
                .child(crate::widgets::text::stat_fixed("style", if deck_ok { theme::cy() } else { rgb(theme::RED).into() }, format!("{}/{}", save.deck.len(), save.deck_min()), 5))
                .child(label("DECK")),
        )
        .child(
            h_flex()
                .gap_1()
                .items_center()
                .child(crate::widgets::text::stat_fixed("auto_awesome", theme::mg(), sigils, if run.spirit.is_some() { 3 } else { 2 }))
                .child(label(run.called().uppers)),
        )
}

/// `body` under the status bar. (A Shadow Duel round's hazard marquee is
/// drawn over every Shadow Duel screen: `backdrop::shadow_marquee`.)
pub(crate) fn with_status(run: &RogueRun, save: &SaveData, data: &RogueData, body: Div) -> Div {
    v_flex().flex_1().min_h_0().w_full().child(status_bar(run, save, data)).child(body)
}

/// "Fair", "Tough" or "Brutal" by the tier of the opponents' decks, with
/// a count of flames.
pub(crate) fn danger(tier: u32) -> (usize, &'static str) {
    match tier {
        0 | 1 => (1, "Fair"),
        2 => (2, "Tough"),
        _ => (3, "Brutal"),
    }
}

/// An image's size in pixels, read once per file.
pub(crate) fn image_size(path: &Path) -> Option<(f32, f32)> {
    use std::collections::HashMap;
    use std::sync::{Mutex, OnceLock};
    static SIZES: OnceLock<Mutex<HashMap<std::path::PathBuf, Option<(f32, f32)>>>> = OnceLock::new();
    let mut sizes = SIZES.get_or_init(Default::default).lock().ok()?;
    *sizes
        .entry(path.to_path_buf())
        .or_insert_with(|| crate::files::image_size(path).ok().map(|(w, h)| (w as f32, h as f32)))
}

/// In a framed portrait, the face is this share of the box's height...
pub(crate) const FACE_SHARE: f32 = 0.40;

/// ...with its centre this far down the box.
pub(crate) const FACE_Y: f32 = 0.46;

/// A duelist's portrait, `w` × `h`, over the portrait backdrop (a glow,
/// scan lines and a hex grid; red in a Shadow Duel). With `face` set the
/// head is framed: the face fills `FACE_SHARE` of the height, centred;
/// otherwise the picture is cropped from the top.
pub(crate) fn portrait(dirs: &Paths, opp: &OpponentDef, w: f32, h: f32) -> Div {
    portrait_file(dirs, opp.portrait.as_deref(), opp.face, w, h)
}

/// A portrait from its file in the duelists' folder and its face crop (see
/// `OpponentDef::face`); a figure when the file isn't there.
pub(crate) fn portrait_file(dirs: &Paths, file: Option<&str>, face: Option<[u16; 3]>, w: f32, h: f32) -> Div {
    let path = file.map(|f| dirs.duelists.join(f)).filter(|p| p.file_on_disk());
    let bg = dirs.ui_img.join(if theme::shadow() { "portrait_bg_shadow.png" } else { "portrait_bg.png" });
    let pic = match (path, face) {
        (Some(p), Some(face)) if face[2] > 0 && image_size(&p).is_some() => {
            let [fx, fy, fh] = face.map(|v| v as f32 / 1000.0);
            let (iw, ih) = image_size(&p).unwrap_or((1.0, 1.0));
            let (ph, pw) = (FACE_SHARE * h / fh, FACE_SHARE * h / fh * iw / ih);
            img(p).absolute().left(px(w / 2.0 - fx * pw)).top(px(FACE_Y * h - fy * ph)).w(px(pw)).h(px(ph)).into_any_element()
        }
        (Some(p), _) => img(p).absolute().top_0().left_0().w(px(w)).h(px(w * 1.4)).object_fit(ObjectFit::Cover).into_any_element(),
        (None, _) => div().size_full().flex().items_center().justify_center().text_color(theme::cya(0.6)).child(cy::ico("person", h * 0.5)).into_any_element(),
    };
    div()
        .relative()
        .flex_none()
        .w(px(w))
        .h(px(h))
        .overflow_hidden()
        .child(img(bg).absolute().inset_0().size_full())
        .child(pic)
}

/// The ace on the deck card: the deck's strongest monster (by ATK).
const ACE_W: f32 = 84.0;

/// "Your deck" (known before the duel; the opponent is picked after Duel):
/// its ace, the count and its make-up.
fn deck_card(save: &SaveData, db: &CardDb, dirs: &Paths, shadow: bool) -> Div {
    let cards = || save.deck.iter().filter_map(|&id| db.get(id).map(|c| (id, c)));
    let kinds = |k: CardKind| cards().filter(|(_, c)| c.kind == k).count();
    let ace = cards().filter(|(_, c)| c.kind == CardKind::Monster).max_by_key(|(_, c)| c.atk).map(|(id, _)| id);
    let n = save.deck.len();
    let count_color = if n >= save.deck_min() { theme::fg() } else { theme::c(theme::RED) };
    cy::panel(h_flex())
        .w(px(LEFT_W))
        .gap_4()
        .items_start()
        .children(ace.map(|id| {
            let art = save.deck_arts.get(&id).and_then(|a| a.keys().next()).map(String::as_str);
            div().flex_none().border_1().border_color(theme::cya(0.5)).child(card_image(card_art_path(&dirs.img, id, art), ACE_W))
        }))
        .child(
            v_flex()
                .flex_1()
                .min_w_0()
                .gap(px(6.0))
                .child(cy::title("Your deck", 24.0))
                .child(
                    h_flex()
                        .gap_2()
                        .items_end()
                        .child(cy::num(n.to_string(), 28.0).line_height(px(28.0)).text_color(count_color))
                        .child(div().pb(px(28.0 * 0.2 - 13.0 * 0.2)).text_size(px(13.0)).line_height(px(13.0)).text_color(theme::muted()).child("cards")),
                )
                .child(kind_ratio(kinds(CardKind::Monster), kinds(CardKind::Spell), kinds(CardKind::Trap)))
                .when(shadow, |d| {
                    d.child(
                        h_flex()
                            .gap_2()
                            .items_start()
                            .child(cy::ico("skull", 16.0).text_color(theme::cy()))
                            .child(div().text_xs().text_color(theme::muted()).child("Boss duel")),
                    )
                }),
        )
}

pub(crate) fn ready_screen(state: &RogueState, save: &SaveData, db: &CardDb, data: &RogueData, dirs: &Paths, cx: &mut Context<AppView>) -> Div {
    let Some(run) = &save.rogue else { return div() };
    let round = data.round(run.round);
    let problem = save.deck_problem_short(db);
    let shop = save.shop_offer();
    let shop_sub = match shop {
        Some(o) => format!("{} cards · {} packs · {} {}", o.cards.len(), o.packs.len(), o.sigils.len(), run.called().many),
        None => "Opens after your first win".to_string(),
    };
    let duel_sub = problem.clone().unwrap_or_else(|| {
        let lp = run.enemy_lp(data);
        if round.shadow { format!("Shadow Duel · {lp} LP") } else { format!("Round {} · {lp} LP", run.round + 1) }
    });
    let card = deck_card(save, db, dirs, round.shadow);
    let left = v_flex()
        .w(px(LEFT_W))
        .flex_none()
        .gap_3()
        .child(card)
        .child(div().h_2())
        .child(nav::menu_entry(
            Target::new("rogue-duel").primary(),
            "swords",
            "Duel",
            duel_sub,
            problem.is_some(),
            cx,
            |this, _, cx| press_duel(this, cx),
        ))
        // Disabled in round 1: never highlighted, so the controller skips it.
        .child(nav::menu_entry(Target::new("rogue-shop"), "shopping_bag", "Shop", shop_sub, shop.is_none(), cx, |this, _, cx| {
            enter_shop(this);
            cx.notify();
        }))
        .child(nav::menu_entry(
            Target::new("rogue-trunk").priority(if problem.is_some() { 2 } else { 0 }),
            "inventory_2",
            "Trunk",
            format!("{} in deck", save.deck.len()),
            false,
            cx,
            |this, _, cx| this.show_trunk(cx),
        ))
        .child(div().h_2())
        .child(nav::menu_item(Target::new("rogue-quit"), "Save & Quit", false, cx, |this, _, cx| this.save_and_quit(cx)));
    h_flex()
        .flex_1()
        .min_h_0()
        .w_full()
        .px(px(theme::MENU_LEFT))
        .pt(px(40.0))
        .pb_6()
        .gap(px(110.0))
        .items_start()
        .child(left)
        // The sigils keep to the right edge, however wide the window.
        .child(div().flex_1())
        .child(sigil_column(state, run, db, data, &dirs.sigils, cx))
}

/// The run's rounds as a track of hexagons joined by dashes: won ones
/// checked, the next lit and larger, Shadow Duels in red, the last a crown.
pub(crate) fn round_track(run: &RogueRun, data: &RogueData) -> Div {
    let rounds = data.rounds();
    let mut track = h_flex().items_center();
    for i in 0..rounds {
        if i > 0 {
            // The link into round i: lit up to the next duel.
            let c = theme::cya(if i <= run.round { 0.75 } else { 0.3 });
            track = track.child(h_flex().w(px(30.0)).justify_center().gap(px(3.0)).children((0..4).map(|_| div().w(px(4.0)).h(px(2.0)).bg(c))));
        }
        let shadow = data.round(i).shadow;
        let (edge, body, text) = if i < run.round {
            (theme::cy(), theme::cya(0.3), theme::fg())
        } else if i == run.round {
            (theme::c(0xbffaff), theme::cy(), theme::c(theme::ON_LIT))
        } else if shadow {
            (theme::ca(theme::BLOOD, 0.85), theme::ca(0x3a0410, 0.95), theme::c(0xff8a9e))
        } else {
            (theme::cya(0.45), theme::ca(theme::DEEP, 0.95), theme::muted())
        };
        let inner: AnyElement = if i < run.round {
            cy::ico("check", 18.0).into_any_element()
        } else if i + 1 == rounds {
            cy::ico("crown", 18.0).into_any_element()
        } else {
            cy::bold(14.0).child((i + 1).to_string()).into_any_element()
        };
        let size = if i == run.round { 50.0 } else { 40.0 };
        track = track.child(
            div()
                .relative()
                .size(px(size))
                .flex()
                .items_center()
                .justify_center()
                .text_color(text)
                .child(cy::hex(edge.into(), body.into(), 1.5))
                .child(inner),
        );
    }
    track
}
