//! The run is over: its grade, its numbers, its best card and sigils.

use duel_core::rogue::{RogueData, RogueRun, SigilDef, Stage};
use duel_core::{CardDb, SaveData};
use gpui_kit::*;
use crate::scale::px;
use gpui_kit::base::{h_flex, v_flex};

use crate::app::AppView;
use crate::paths::{Paths, card_art_path};
use crate::theme;
use crate::util::grouped;
use crate::widgets::card_detail;
use crate::widgets::cy::{self, Btn};
use crate::widgets::nav::{self, Target};
use super::ready::portrait;
use super::sigils::sigil_icon;
use super::RogueState;

/// The run is over: its grade, its numbers, its best card and sigils,
/// and (lost) how it ended.
pub(crate) fn end_screen(state: &RogueState, save: &SaveData, db: &CardDb, data: &RogueData, dirs: &Paths, cx: &mut Context<AppView>) -> Div {
    let rounds = data.rounds();
    let Some(run) = &save.rogue else { return div() };
    let won = run.stage == Stage::Won;
    let headline = if won {
        format!("All {rounds} duelists beaten")
    } else {
        format!("Fell in round {} of {rounds}", run.round + 1)
    };
    let left = v_flex()
        .flex_none()
        .w(px(692.0))
        .gap_3()
        .child(cy::kicker(format!("{} · Slot {:02}", save.mode.name(), save.slot + 1)))
        .child(
            h_flex()
                .gap_4()
                .items_end()
                .child(big_title(won, if won { "Run complete" } else { "Run over" }, 64.0))
                .children((!won).then(|| {
                    div().pb_3().font_family(theme::DISPLAY).font_weight(FontWeight::BOLD).text_color(theme::c(theme::BLOOD)).child("// SIGNAL LOST")
                })),
        )
        .child(
            div()
                .font_family(theme::MONO)
                .text_color(if won { theme::c(theme::LIME) } else { theme::c(0xd8a0aa) })
                .child(headline.to_uppercase()),
        )
        .children((!won).then(|| round_pips(run, data, rounds)))
        .child(div().mt_2().child(stat_tiles(save, run, rounds)))
        .child(h_flex().mt_2().gap_4().children(mvp_panel(run, db, dirs)).child(sigils_panel(run, data, dirs, &state.end_sigils)));
    let right = v_flex()
        .flex_1()
        .min_w_0()
        .h_full()
        .items_center()
        .gap_5()
        .child(grade_badge(run.grade().unwrap_or('-'), won))
        .children((!won).then(|| fate_panel(run, db, data, dirs)).flatten())
        .child(div().flex_1())
        .child(
            v_flex()
                .items_end()
                .gap_2()
                .child(nav::button(
                    Target::new("finish-run").primary(),
                    Btn::new("finish-run").primary().icon("flag").label("Finish run"),
                    false,
                    cx,
                    |this, _, cx| this.finish_run(cx),
                ))
                .child(div().text_xs().text_color(theme::muted()).child("Finishing clears this save slot.")),
        );
    h_flex()
        .flex_1()
        .min_h_0()
        .w_full()
        .pl(px(96.0))
        .pr(px(64.0))
        .pt(px(56.0))
        .pb_6()
        .gap_8()
        .child(left)
        .child(right)
}

/// A title in heavy capitals over a magenta echo; cyan for a win, rose
/// for a loss.
fn big_title(won: bool, text: &str, size: f32) -> Div {
    let layer = |c: Hsla, dx: f32| {
        div()
            .absolute()
            .left(px(dx))
            .top_0()
            .font_family(theme::DISPLAY)
            .font_weight(FontWeight::BLACK)
            .text_size(px(size))
            .line_height(px(size * 1.1))
            .whitespace_nowrap()
            .text_color(c)
            .child(text.to_uppercase())
    };
    div()
        .relative()
        .h(px(size * 1.1))
        .w(px(size * 0.82 * text.len() as f32))
        .child(layer(theme::mg().opacity(0.7), 4.0))
        .child(layer(if won { theme::cy() } else { theme::c(0xd8a0aa) }, 0.0))
}

/// Round pips: cleared, the round lost, the rest.
fn round_pips(run: &RogueRun, data: &RogueData, rounds: u32) -> Div {
    let won = run.stage == Stage::Won;
    h_flex().gap_1().children((0..rounds).map(|i| {
        let (edge, body, inner): (Hsla, Hsla, AnyElement) = if i < run.round {
            (theme::c(theme::LIME).opacity(0.7), theme::ca(0x0f3a2c, 0.9), cy::ico("check", 16.0).text_color(theme::c(theme::LIME)).into_any_element())
        } else if i == run.round && !won {
            (theme::c(theme::BLOOD), theme::ca(theme::BLOOD, 0.85), cy::ico("close", 16.0).text_color(theme::fg()).into_any_element())
        } else {
            let c = if data.round(i).shadow { theme::ca(theme::BLOOD, 0.7) } else { theme::cya(0.3) };
            (c, theme::ca(theme::BG, 0.8), div().text_xs().text_color(theme::muted()).child((i + 1).to_string()).into_any_element())
        };
        div()
            .relative()
            .size(px(28.0))
            .flex()
            .items_center()
            .justify_center()
            .child(cy::hex(edge.into(), body.into(), 1.5))
            .child(inner)
    }))
}

/// A stat tile: an icon, a big number and its label.
fn stat_tile(icon: &str, value: String, label: &str, color: Hsla) -> Div {
    v_flex()
        .w(px(222.0))
        .h(px(102.0))
        .px_4()
        .py_3()
        .gap_1()
        .bg(theme::cya(0.07))
        .border_l_2()
        .border_color(theme::cy())
        .child(cy::ico(icon, 20.0).text_color(theme::cy()))
        .child(cy::num(value, 30.0).text_color(color))
        .child(div().font_family(theme::MONO).text_xs().text_color(theme::muted()).child(label.to_uppercase()))
}

/// The run's numbers, two rows of three.
fn stat_tiles(save: &SaveData, run: &RogueRun, rounds: u32) -> Div {
    let st = &run.stats;
    let fg = theme::fg();
    v_flex()
        .gap_3()
        .child(
            h_flex()
                .gap_3()
                .child(stat_tile("flag", format!("{}/{rounds}", run.round), "Rounds cleared", fg))
                .child(stat_tile("emoji_events", format!("{}-{}", save.wins, save.losses), "Record", fg))
                .child(stat_tile("monetization_on", grouped(run.earned), "Coins earned", theme::c(theme::GOLD))),
        )
        .child(
            h_flex()
                .gap_3()
                .child(stat_tile("style", grouped(save.summary().owned as u32), "Cards collected", fg))
                .child(stat_tile("bolt", grouped(st.damage), "Damage dealt", fg))
                .child(stat_tile("hourglass_top", st.turns.to_string(), "Turns", fg)),
        )
}

/// The card that did the most damage.
fn mvp_panel(run: &RogueRun, db: &CardDb, dirs: &Paths) -> Option<Div> {
    run.stats.mvp().and_then(|(id, dmg, attacks)| Some((db.get(id)?, id, dmg, attacks))).map(|(card, id, dmg, attacks)| {
        cy::panel(h_flex())
            .w(px(350.0))
            .h(px(168.0))
            .gap_4()
            .items_center()
            .child(card_detail::card_image(card_art_path(&dirs.img, id, None), 96.0).flex_none())
            .child(
                v_flex()
                    .gap_1()
                    .min_w_0()
                    .child(
                        h_flex()
                            .gap_2()
                            .items_center()
                            .child(cy::ico("star", 14.0).text_color(theme::c(theme::GOLD)))
                            .child(div().font_family(theme::MONO).text_xs().text_color(theme::muted()).child("MVP CARD")),
                    )
                    .child(cy::title(&card.name, 18.0).whitespace_normal())
                    .child(div().text_sm().text_color(theme::c(theme::LIME)).child(format!(
                        "{} damage · {attacks} attack{}",
                        grouped(dmg),
                        if attacks == 1 { "" } else { "s" }
                    ))),
            )
    })
}

/// The sigils the run ended with; past two rows they scroll (the right
/// stick or the wheel).
fn sigils_panel(run: &RogueRun, data: &RogueData, dirs: &Paths, scroll: &ScrollHandle) -> Div {
    let owned: Vec<&SigilDef> = run.held(data).collect();
    // Spirit Mode: the groups they made active, and the Spirit's buffs, too.
    let groups = run.group_ranks(data).into_iter().filter(|g| g.rank > 0).map(|g| g.group);
    let more: Vec<&SigilDef> = if run.spirit.is_some() { groups.chain(run.buffs(data)).collect() } else { Vec::new() };
    cy::panel(v_flex())
        .w(px(326.0))
        .h(px(168.0))
        .gap_3()
        .child(
            h_flex()
                .gap_2()
                .items_center()
                .pb_2()
                .border_b_1()
                .border_color(theme::cya(0.2))
                .child(cy::ico("auto_awesome", 16.0).text_color(theme::mg()))
                .child(cy::label(if run.spirit.is_some() { "Sigils, groups, buffs" } else { run.called().titles }))
                .child(div().flex_1())
                .child(div().px_2().bg(theme::cya(0.15)).font_family(theme::DISPLAY).text_xs().child((owned.len() + more.len()).to_string())),
        )
        .child(if owned.is_empty() && more.is_empty() {
            div().text_sm().text_color(theme::muted()).child(format!("No {} this run.", run.called().many)).into_any_element()
        } else {
            div()
                .id("end-sigils")
                .flex_1()
                .min_h_0()
                .overflow_y_scroll()
                .track_scroll(scroll)
                .child(h_flex().gap_2().flex_wrap().children(owned.iter().chain(&more).map(|s| sigil_icon(&dirs.sigils, s, 40.0))))
                .into_any_element()
        })
}

/// The grade, in a hexagon.
fn grade_badge(grade: char, won: bool) -> Div {
    div()
        .relative()
        .size(px(228.0))
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .child(cy::hex(
            linear_gradient(180.0, linear_color_stop(theme::cy(), 0.0), linear_color_stop(theme::mg(), 1.0)),
            linear_gradient(180.0, linear_color_stop(theme::ca(if won { 0x0a5064 } else { 0x5a0a1c }, 0.95), 0.0), linear_color_stop(theme::ca(theme::BG, 0.95), 1.0)),
            2.0,
        ))
        .child(div().font_family(theme::DISPLAY).text_xs().text_color(theme::muted()).child("RANK"))
        .child(
            div()
                .relative()
                .w(px(110.0))
                .h(px(124.0))
                .child(
                    div()
                        .absolute()
                        .left(px(5.0))
                        .top_0()
                        .font_family(theme::DISPLAY)
                        .font_weight(FontWeight::BLACK)
                        .text_size(px(112.0))
                        .line_height(px(124.0))
                        .text_color(theme::mg().opacity(0.7))
                        .child(grade.to_string()),
                )
                .child(
                    div()
                        .absolute()
                        .left_0()
                        .top_0()
                        .w_full()
                        .font_family(theme::DISPLAY)
                        .font_weight(FontWeight::BLACK)
                        .text_size(px(112.0))
                        .line_height(px(124.0))
                        .text_color(theme::fg())
                        .child(grade.to_string()),
                ),
        )
}

/// Lost: who did it, and how.
fn fate_panel(run: &RogueRun, db: &CardDb, data: &RogueData, dirs: &Paths) -> Option<Div> {
    run.fate.as_ref().map(|f| {
        let opp = data.opponents.iter().find(|o| o.name == f.opponent);
        let blow = f.final_blow.map(|b| {
            let what = b.card.and_then(|c| db.get(c)).map(|c| c.name.clone());
            let how = if b.direct { "direct attack" } else if b.battle { "battle damage" } else { "effect damage" };
            let text = match what {
                Some(name) => format!("{name} · {} {how}", grouped(b.damage)),
                None => format!("{} {how}", grouped(b.damage)),
            };
            h_flex()
                .gap_2()
                .items_start()
                .child(cy::ico("swords", 16.0).text_color(theme::c(theme::BLOOD)))
                .child(div().text_sm().child(text))
        });
        h_flex()
            .relative()
            .w_full()
            .p_4()
            .gap_3()
            .items_start()
            .child(cy::plate(cy::CUT, cy::Paint::flat(theme::ca(theme::BLOOD, 0.8))))
            .children(opp.map(|o| portrait(dirs, o, 72.0, 92.0)))
            .child(
                v_flex()
                    .flex_1()
                    .min_w_0()
                    .gap_1()
                    .child(cy::kicker("Defeated by"))
                    .child(cy::title(&f.opponent, 20.0).whitespace_normal())
                    .child(
                        div()
                            .font_family(theme::DISPLAY)
                            .text_xs()
                            .text_color(theme::c(theme::BLOOD))
                            .child(format!("ROUND {} · {}", f.round + 1, if f.shadow { "SHADOW DUEL" } else { "DUEL" })),
                    )
                    .children(blow)
                    .child(div().text_xs().text_color(theme::muted()).child(format!(
                        "{} had {} LP left",
                        f.opponent,
                        grouped(f.opponent_lp_left)
                    ))),
            )
    })
}
