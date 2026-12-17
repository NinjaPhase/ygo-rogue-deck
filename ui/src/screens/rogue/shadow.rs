//! A Shadow Duel round (Duel pressed): no choice of opponent. One boss,
//! drawn from the round's tier and rerolled for coins (with new curses),
//! the curses they bring and the shop boost their win brings. X describes the
//! boost's sigil in a modal, as on Choose your opponent.

use duel_core::rogue::{self, RogueData, RogueRun};
use duel_core::{CardDb, SaveData};
use gpui_kit::*;
use crate::scale::px;
use gpui_kit::base::{h_flex, v_flex};

use crate::app::AppView;
use crate::gamepad::PadButton;
use crate::paths::Paths;
use crate::theme;
use crate::widgets::cy::{self, Btn, Kind};
use crate::widgets::nav::{self, PadNav, Target};
use super::RogueState;
use super::actions::{choose_path, leave_guidance, reroll_boss};
use super::path::{path_sigil, reward_head, reward_lines, sigil_modal};
use super::ready::{danger, portrait, round_track};

/// The boss's card (the mockup's `.sd-duelist`).
const CARD_W: f32 = 340.0;
const CARD_H: f32 = 500.0;
const PORTRAIT_H: f32 = 210.0;
/// The curses and the buttons, right of the card.
const RIGHT_W: f32 = 600.0;
const GAP: f32 = 30.0;
const CURSES_H: f32 = 334.0;
const DUEL_H: f32 = 76.0;
const REROLL_H: f32 = 60.0;

pub(crate) const DUEL_KEY: &str = "shadow-duel";
pub(crate) const REROLL_KEY: &str = "shadow-reroll";

pub(crate) fn shadow_screen(state: &RogueState, save: &SaveData, run: &RogueRun, db: &CardDb, data: &RogueData, dirs: &Paths, cx: &mut Context<AppView>) -> Div {
    let rounds = data.rounds();
    let round = data.round(run.round);
    let paths = run.paths(data);
    let (boss, _) = run.foe(data);
    let path = paths.first();

    // The boss: portrait (tagged), name, danger, LP, then what beating them brings.
    let (flames, word) = danger(round.tier);
    let reward: Vec<AnyElement> = path.map(|p| reward_lines(0, p, db, data, dirs, cx)).unwrap_or_default();
    let card = v_flex()
        .relative()
        .flex_none()
        .w(px(CARD_W))
        .h(px(CARD_H))
        .child(cy::plate(cy::CUT, cy::Paint::panel()))
        .child(
            div()
                .relative()
                .flex_none()
                .border_b_1()
                .border_color(theme::ca(theme::BLOOD, 0.5))
                .child(portrait(dirs, boss, CARD_W, PORTRAIT_H))
                .child(div().absolute().top(px(12.0)).left(px(12.0)).child(cy::shadow_tag())),
        )
        .child(
            v_flex()
                .flex_1()
                .min_h_0()
                .px(px(20.0))
                .py(px(18.0))
                .gap_2()
                .child(cy::title(&boss.name, 22.0).whitespace_nowrap().text_ellipsis().overflow_hidden())
                .child(
                    h_flex()
                        .gap_1()
                        .items_center()
                        .children((0..3).map(|k| cy::ico("local_fire_department", 18.0).text_color(if k < flames { theme::c(0xff8a3d) } else { theme::cya(0.25) })))
                        .child(div().ml_2().font_family(theme::DISPLAY).text_xs().text_color(theme::muted()).child(word.to_uppercase())),
                )
                .child(crate::widgets::text::stat("favorite", rgb(theme::LIME).into(), format!("{} LP", run.enemy_lp(data))))
                .children(path.map(|p| super::path::challenge_lines(run, db, data, p.opponent)).unwrap_or_default())
                .child(div().flex_1())
                .child(cy::rule())
                .children(path.map(reward_head))
                .child(v_flex().gap_1().children(reward)),
        );

    // Curses: what this boss brings (a curse drawn twice shows ×2).
    let skull = |dim: bool| {
        div()
            .flex_none()
            .size(px(34.0))
            .flex()
            .items_center()
            .justify_center()
            .border_1()
            .border_color(theme::ca(theme::BLOOD, if dim { 0.4 } else { 0.7 }))
            .bg(theme::ca(theme::BLOOD, if dim { 0.0 } else { 0.12 }))
            .text_color(theme::ca(theme::BLOOD, if dim { 0.6 } else { 0.95 }))
            .child(cy::ico("skull", 18.0))
    };
    // Protection Charm lifts some for this Shadow Duel: listed last, struck.
    let lifted_at = run.warded_curses(data);
    let lifted: Vec<String> = lifted_at.iter().filter_map(|&i| run.curses.get(i).cloned()).collect();
    let charm = run
        .held(data)
        .find(|s| s.run.iter().any(|e| matches!(e, rogue::RunEffect::WardCurses { .. })))
        .map_or_else(|| "Protection Charm".to_string(), |s| s.name.clone());
    let tally = rogue::tally(data, &run.duel_curses(data));
    let lifted_rows: Vec<AnyElement> = rogue::tally(data, &lifted)
        .into_iter()
        .map(|(def, n)| {
            let name = if n > 1 { format!("{} \u{d7}{n}", def.name) } else { def.name.clone() };
            h_flex()
                .gap_3()
                .items_start()
                .opacity(0.55)
                .child(skull(true))
                .child(
                    v_flex()
                        .flex_1()
                        .min_w_0()
                        .child(cy::bold(15.0).text_color(theme::muted()).line_through().child(name))
                        .child(div().text_xs().text_color(rgb(theme::LIME)).child(format!("Lifted by {charm} for this Duel."))),
                )
                .into_any_element()
        })
        .collect();
    let rows: Vec<AnyElement> = if tally.is_empty() && !lifted_rows.is_empty() {
        Vec::new()
    } else if tally.is_empty() {
        vec![h_flex()
            .gap_3()
            .items_center()
            .py_2()
            .child(skull(true))
            .child(
                v_flex()
                    .child(cy::bold(15.0).text_color(theme::muted()).child("No curses"))
                    .child(div().text_xs().text_color(theme::muted()).child("This boss duels as is.")),
            )
            .into_any_element()]
    } else {
        tally
            .iter()
            .map(|(def, n)| {
                // As amplified from Challenge level 2.
                let def = def.at(run.challenge);
                let name = if *n > 1 { format!("{} \u{d7}{n}", def.name) } else { def.name.clone() };
                let text = if *n > 1 && !def.unique { format!("{} Applies {n} times.", def.text) } else { def.text.clone() };
                h_flex()
                    .gap_3()
                    .items_start()
                    .child(skull(false))
                    .child(
                        v_flex()
                            .flex_1()
                            .min_w_0()
                            .child(cy::bold(15.0).child(name))
                            .child(div().text_xs().text_color(theme::muted()).child(text)),
                    )
                    .into_any_element()
            })
            .collect()
    };
    let curses = cy::panel(v_flex().w(px(RIGHT_W)).h(px(CURSES_H)).gap_3())
        .child(cy::section_head("skull", "Curses"))
        .child(cy::rule())
        .child(v_flex().id("shadow-curses").flex_1().min_h_0().overflow_y_scroll().gap_3().children(rows).children(lifted_rows));

    let nav = cx.global::<PadNav>();
    let glyph = |b| div().flex_none().size(px(22.0)).flex().items_center().justify_center().child(nav::glyph(&dirs.glyphs, nav, b));
    let duel_glyph = glyph(PadButton::A);
    let reroll_glyph = glyph(PadButton::Y);
    let price = run.boss_reroll_cost(data);
    let afford = save.coins >= price;
    let duel = nav::item_kind(
        Target::new(DUEL_KEY).primary(),
        Kind::Primary,
        RIGHT_W,
        DUEL_H,
        h_flex()
            .size_full()
            .px(px(22.0))
            .gap_3()
            .items_center()
            .child(cy::ico("swords", 26.0))
            .child(div().font_family(theme::DISPLAY).font_weight(FontWeight::BOLD).child(cy::spaced("DUEL", 22.0, 0.14)))
            .child(div().flex_1())
            .child(duel_glyph),
        false,
        cx,
        |this, _, cx| choose_path(this, 0, cx),
    );
    let reroll = nav::item_kind(
        Target::new(REROLL_KEY),
        Kind::Normal,
        RIGHT_W,
        REROLL_H,
        h_flex()
            .size_full()
            .px(px(18.0))
            .gap_3()
            .items_center()
            .child(
                div()
                    .flex_none()
                    .size(px(34.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .border_1()
                    .border_color(theme::cya(0.35))
                    .bg(theme::cya(0.1))
                    .text_color(theme::cy())
                    .child(cy::ico("refresh", 20.0)),
            )
            .child(
                v_flex()
                    .child(div().font_family(theme::DISPLAY).font_weight(FontWeight::BOLD).text_size(px(17.0)).child("REROLL"))
                    .child(div().font_family(theme::MONO).text_size(px(13.0)).text_color(theme::muted()).child("Draw another duelist and curses")),
            )
            .child(div().flex_1())
            .child(
                h_flex()
                    .gap_1()
                    .items_center()
                    .text_color(if afford { theme::c(theme::GOLD) } else { theme::c(theme::RED) })
                    .child(cy::ico("monetization_on", 18.0))
                    .child(cy::bold(15.0).child(price.to_string())),
            )
            .child(reroll_glyph),
        !afford,
        cx,
        |this, _, cx| {
            reroll_boss(this);
            cx.notify();
        },
    );
    let right = v_flex()
        .relative()
        .flex_none()
        .w(px(RIGHT_W))
        .h(px(CARD_H))
        .child(curses)
        .child(div().flex_1())
        .child(duel)
        .child(div().h(px(12.0)))
        .child(reroll)
        // Why a reroll failed, under it (the layout doesn't move).
        .children(state.message.clone().map(|m| {
            div().absolute().top(px(CARD_H + 10.0)).right_0().text_sm().text_color(theme::c(theme::RED)).child(m)
        }));

    let info = state.path_info.and_then(|i| {
        let s = path_sigil(data, paths.get(i)?)?;
        Some(sigil_modal(i, s, boss.name.clone(), state, run, data, dirs, cx))
    });
    let back = div().absolute().top(px(32.0)).right(px(40.0)).child(nav::button(
        Target::new("shadow-back"),
        Btn::new("shadow-back").icon("arrow_back").label("Back").small(),
        false,
        cx,
        |this, _, cx| {
            leave_guidance(this);
            cx.notify();
        },
    ));
    div()
        .relative()
        .flex_1()
        .min_h_0()
        .w_full()
        .child(
            v_flex()
                .size_full()
                .pt(px(30.0))
                .items_center()
                .gap_2()
                .child(cy::kicker(format!("Round {} of {rounds}", run.round + 1)))
                .child(cy::glow(|| cy::title("Shadow Duel", 34.0), theme::ca(theme::BLOOD, 0.9)))
                .child(div().mt_3().child(round_track(run, data)))
                .child(h_flex().mt_6().gap(px(GAP)).items_start().child(card).child(right)),
        )
        .child(back)
        .children(info)
}
