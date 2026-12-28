//! A won Rogue duel's coins: the scorecard modal.

use std::path::PathBuf;

use duel_core::rogue;
use gpui_kit::*;
use crate::scale::px;
use gpui_kit::base::{h_flex, v_flex};
use gpui_kit::component::StyledExt as _;
use gpui_kit::prelude::FluentBuilder as _;

use crate::app::AppView;
use crate::battle::Battle;
use crate::scene::HUMAN;
use crate::theme;
use crate::widgets::backdrop;
use crate::widgets::cy::{self, Btn};
use crate::widgets::nav::{self, Target};

/// Seconds between one scorecard row tallying in and the next.
const ROW_STEP: f32 = 0.06;
/// The scorecard's rows scroll past this height.
const REWARD_TABLE_H: f32 = 330.0;
/// Seconds a row takes to come in.
const ROW_IN: f32 = 0.25;
/// Seconds before the first row (the heading comes in first).
const VICTORY_IN: f32 = 0.45;

/// Seconds until the whole scorecard has tallied in.
pub(crate) fn victory_tally_secs(score: &rogue::Scorecard) -> f32 {
    VICTORY_IN + score.lines.len() as f32 * ROW_STEP + ROW_IN
}

/// A won duel's full-screen scorecard: the coins it earned, row by row,
/// tallied in. `meta`: round · kind, who fell when, a Shadow Duel.
/// `t`: seconds since it opened.
#[allow(clippy::too_many_arguments)]
pub(crate) fn victory_screen(
    meta: &(String, String, bool),
    score: &rogue::Scorecard,
    called: &rogue::Called,
    notice: Option<&str>,
    lp: Option<&str>,
    scroll: &ScrollHandle,
    t: f32,
    bg: PathBuf,
    cx: &mut Context<AppView>,
) -> Div {
    let ease = |x: f32| 1.0 - (1.0 - x.clamp(0.0, 1.0)).powi(3);
    let head_t = ease(t / VICTORY_IN);
    // Rows by section, the sections split over two columns.
    let mut sections: Vec<(rogue::Section, Vec<&rogue::ScoreLine>)> = Vec::new();
    for line in &score.lines {
        match sections.last_mut() {
            Some((s, rows)) if *s == line.section => rows.push(line),
            _ => sections.push((line.section, vec![line])),
        }
    }
    let weight = |s: &(rogue::Section, Vec<&rogue::ScoreLine>)| s.1.len() + 1;
    let total: usize = sections.iter().map(weight).sum();
    let mut split = sections.len();
    let mut acc = 0;
    for (i, s) in sections.iter().enumerate() {
        if acc * 2 >= total {
            split = i;
            break;
        }
        acc += weight(s);
    }
    let right = sections.split_off(split);
    let mut index = 0usize;
    let mut column = |secs: Vec<(rogue::Section, Vec<&rogue::ScoreLine>)>| {
        let mut col = v_flex().flex_1().min_w_0().gap_1();
        for (section, rows) in secs {
            col = col.child(
                div()
                    .mt_2()
                    .pb_1()
                    .border_b_1()
                    .border_color(theme::cya(0.18))
                    .font_family(theme::DISPLAY)
                    .font_weight(FontWeight::BOLD)
                    .text_color(theme::cy())
                    .child(cy::spaced(&section.title(called).to_uppercase(), 11.0, 0.2)),
            );
            for line in rows {
                // Wiped in from the left in five steps, as the mockup's rows.
                let row_k = ((t - VICTORY_IN - index as f32 * ROW_STEP) / ROW_IN).clamp(0.0, 1.0);
                let row_t = (row_k * 5.0).ceil() / 5.0;
                index += 1;
                let neg = line.coins < 0;
                let coins = if neg { format!("\u{2212}{}", -line.coins) } else { format!("+{}", line.coins) };
                let color = if neg { theme::c(theme::RED) } else { theme::c(theme::GOLD) };
                let marks = match line.tiers {
                    // Leaning bars, lit lime up to the tier reached.
                    Some((got, of)) => h_flex().w(px(64.0)).justify_end().gap(px(2.0)).children((0..of.min(8)).map(|i| {
                        let c = if i < got { theme::c(theme::LIME) } else { theme::cya(0.15) };
                        div().relative().w(px(8.0)).h(px(7.0)).child(cy::slant(2.5, cy::Paint { edge: c.into(), body: c.into() }))
                    })),
                    None if !neg && line.section != rogue::Section::Cap => {
                        h_flex().w(px(64.0)).justify_center().child(cy::ico("star", 16.0).text_color(theme::c(theme::GOLD)))
                    }
                    None => h_flex().w(px(64.0)),
                };
                let row = h_flex()
                        .w(relative(1.0 / row_t.max(0.2)))
                        .h(px(26.0))
                        .flex_none()
                        .gap_3()
                        .items_center()
                        .text_sm()
                        .border_b_1()
                        .border_color(theme::cya(0.07))
                        .child(div().flex_1().min_w_0().truncate().text_color(theme::fg()).child(line.label.clone()))
                        .child(div().text_xs().text_color(theme::muted()).child(line.value.clone()))
                        .child(marks)
                        .child(
                            div()
                                .w(px(52.0))
                                .flex()
                                .justify_end()
                                .font_family(theme::DISPLAY)
                                .font_weight(FontWeight::BOLD)
                                .text_color(color)
                                .child(coins),
                        );
                col = col.child(
                    div()
                        .h(px(26.0))
                        .w(relative(row_t))
                        .overflow_hidden()
                        .when(row_t == 0.0, |d| d.invisible())
                        // The edge being wiped in glows.
                        .when(row_t > 0.0 && row_t < 1.0, |d| d.border_r_2().border_color(theme::cy()))
                        .child(row),
                );
            }
        }
        col
    };
    let left_col = column(sections);
    let right_col = column(right);
    // The coin count runs up with the rows.
    let shown = (score.total as f32 * ease((t - VICTORY_IN) / (score.lines.len() as f32 * ROW_STEP + ROW_IN))).round() as u32;
    let milestones = score.milestones();
    let title_size = 104.0;
    let line_h = title_size * 1.05;
    let title = |c: Hsla, dx: f32| {
        div()
            .absolute()
            .left(px(dx))
            .top_0()
            .font_family(theme::DISPLAY)
            .font_weight(FontWeight::BLACK)
            .text_size(px(title_size))
            .line_height(px(line_h))
            .whitespace_nowrap()
            .text_color(c)
            .child("VICTORY")
    };
    // The title's fill runs white → pale cyan → cyan → deep teal: the text
    // in cyan, with bands of the others over it, each clipped to its part.
    let band = |from: f32, to: f32, c: Hsla| {
        div()
            .absolute()
            .left_0()
            .right_0()
            .top(px(from * line_h))
            .h(px((to - from) * line_h))
            .overflow_hidden()
            .child(div().absolute().left_0().right_0().top(px(-from * line_h)).h(px(line_h)).child(title(c, 0.0)))
    };
    // Coming in (the mockup's cyIn): from the left, overshooting, a jolt.
    let jolt = match t {
        t if t < 0.2 => -26.0 * (1.0 - t / 0.2),
        t if t < 0.27 => 4.0,
        t if t < 0.33 => -3.0,
        t if t < 0.4 => 2.0,
        _ => 0.0,
    };
    let flash = (1.0 - t / 0.3).clamp(0.0, 1.0);
    // The panel comes in just after the title, the footer once the rows have.
    let panel_t = ease((t - 0.15) / 0.4);
    let foot_t = ease((t - VICTORY_IN - score.lines.len() as f32 * ROW_STEP) / 0.4);
    v_flex()
        .absolute()
        .inset_0()
        .items_center()
        .pt(px(28.0))
        .pb(px(nav::RIBBON_H + 18.0))
        .px(px(120.0))
        .gap_3()
        .bg(theme::c(theme::BG))
        .occlude()
        .child(backdrop::backdrop(bg, meta.2))
        .child(backdrop::rays((0.5, 0.26), 0.65, if meta.2 { theme::BLOOD } else { theme::CYAN }))
        .child(
            div()
                .font_family(theme::MONO)
                .text_color(theme::c(theme::LIME))
                .opacity(head_t)
                .child(cy::spaced(&meta.0.to_uppercase(), 15.0, 0.5)),
        )
        .child(
            // Chromatic copies either side (magenta right, cyan left) and a
            // glow behind.
            div()
                .relative()
                .w(px(title_size * 5.6))
                .h(px(line_h))
                .opacity(head_t)
                .left(px(jolt))
                .child(cy::glow(|| title(theme::cy(), 0.0).relative(), theme::cy().opacity(0.6)).absolute().inset_0())
                .child(title(theme::mg().opacity(0.7), 5.0))
                .child(title(theme::cy().opacity(0.5), -4.0))
                .child(title(theme::cy(), 0.0))
                .child(band(0.0, 0.47, theme::c(0xe8feff)))
                .child(band(0.47, 0.55, theme::c(0xb7fbff)))
                .child(band(0.72, 1.0, theme::c(0x0fb4cc)))
                .when(flash > 0.0, |d| d.child(title(gpui_kit::white().opacity(flash), 0.0))),
        )
        .child(
            div()
                .text_color(theme::muted())
                .opacity(head_t)
                .child(cy::spaced(&meta.1.to_uppercase(), 14.0, 0.3)),
        )
        .child(
            v_flex()
                .relative()
                .w_full()
                .flex_shrink(1.0)
                .min_h_0()
                .mt(px(8.0 + 24.0 * (1.0 - panel_t)))
                .opacity(panel_t)
                .px_6()
                .py_4()
                .gap_2()
                .child(cy::plate(cy::CUT * 1.4, cy::Paint::panel()))
                .child(
                    h_flex()
                        .w_full()
                        .items_center()
                        .gap_3()
                        .pb_3()
                        .border_b_1()
                        .border_color(theme::cya(0.25))
                        .child(div().font_family(theme::DISPLAY).text_color(theme::muted()).child(cy::spaced("COINS EARNED", 12.0, 0.24)))
                        .child(cy::ico("monetization_on", 34.0).text_color(theme::c(theme::GOLD)))
                        .child({
                            let n = format!("+{shown}");
                            // A soft gold halo (copies of text that changes
                            // every frame, as cy::glow makes, leave ghosts).
                            cy::num(n, 40.0).text_color(theme::c(theme::GOLD)).rounded(px(20.0)).shadow(vec![BoxShadow {
                                color: theme::c(theme::GOLD).opacity(0.16 * panel_t),
                                offset: point(px(0.0), px(0.0)),
                                blur_radius: px(22.0),
                                spread_radius: px(-4.0),
                                inset: false,
                            }])
                        })
                        .child(div().flex_1())
                        .children((milestones > 0).then(|| {
                            div()
                                .font_family(theme::MONO)
                                .text_sm()
                                .text_color(theme::c(theme::LIME))
                                .child(format!("{milestones} MILESTONE{} REACHED", if milestones == 1 { "" } else { "S" }))
                        })),
                )
                .child(
                    div()
                        .id("reward-table")
                        .max_h(px(REWARD_TABLE_H))
                        .overflow_y_scroll()
                        .track_scroll(scroll)
                        .child(h_flex().w_full().items_start().gap_10().child(left_col).child(right_col)),
                ),
        )
        .child(div().flex_1())
        .child(
            h_flex()
                .w_full()
                .items_center()
                .opacity(foot_t)
                .mt(px(20.0 * (1.0 - foot_t)))
                .child(match notice {
                    Some(n) => h_flex()
                        .relative()
                        .h(px(40.0))
                        .px_5()
                        .gap_3()
                        .items_center()
                        .child(cy::slant(10.0, cy::Paint { edge: theme::ca(theme::BLOOD, 0.5).into(), body: theme::ca(0x2a0710, 0.9).into() }))
                        .child(cy::ico("skull", 18.0).text_color(theme::c(theme::BLOOD)))
                        .child(div().font_family(theme::DISPLAY).text_sm().text_color(theme::fg()).child(n.to_uppercase())),
                    None => h_flex(),
                })
                // A Rogue run's LP, carried to the next duel.
                .children(lp.map(|n| {
                    h_flex()
                        .relative()
                        .h(px(40.0))
                        .px_5()
                        .gap_3()
                        .items_center()
                        .child(cy::slant(10.0, cy::Paint { edge: theme::cya(0.5).into(), body: theme::ca(theme::DEEP, 0.9).into() }))
                        .child(cy::ico("favorite", 18.0).text_color(theme::cy()))
                        .child(div().font_family(theme::DISPLAY).text_sm().text_color(theme::fg()).child(n.to_uppercase()))
                }))
                .child(div().flex_1())
                .child(nav::button(
                    Target::new("reward-continue").layer(2).primary(),
                    Btn::new("reward-continue").primary().icon("arrow_forward").label("Continue"),
                    false,
                    cx,
                    |this, _, cx| this.after_reward(cx),
                )),
        )
}

impl AppView {
    /// Shown once the last effects (the final hit, the result banner) end:
    /// a win's coins in a modal with the scorecard, else the result alone.
    pub(super) fn result_layer(&self, b: &Battle, window: &mut Window, cx: &mut Context<AppView>) -> Option<Div> {
    let won = b.duel.result.is_some_and(|r| r.won_by(HUMAN));
    b.result_text().filter(|_| !b.fx.busy()).map(|r| {
        let overlay = v_flex()
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .items_center()
            .justify_center()
            .gap_4()
            .bg(hsla(0.0, 0.0, 0.0, 0.55))
            .occlude();
        match self.reward.as_ref().filter(|s| won && !s.lines.is_empty()) {
            Some(score) => {
                let t = self.reward_at.map_or(f32::MAX, |at| at.elapsed().as_secs_f32());
                // The rays turn and the button shines for as long as it's up.
                if t < victory_tally_secs(score) || window.is_window_active() {
                    window.request_animation_frame();
                }
                let meta = self.reward_meta.clone().unwrap_or_else(|| (String::new(), r.clone(), false));
                let bg = self.paths.ui_img.join(if meta.2 { "bg_shadow.png" } else { "bg.png" });
                overlay.child(victory_screen(&meta, score, b.called(), self.reward_notice.as_deref(), self.reward_lp.as_deref(), &self.reward_scroll, t, bg, cx))
            }
            None => overlay
                .child(div().text_3xl().font_bold().text_color(white()).child(r))
                .children(self.reward.as_ref().filter(|s| s.total > 0).map(|s| {
                    div().text_lg().text_color(theme::c(theme::GOLD)).child(format!("+{} coins", s.total))
                }))
                .child(nav::button(
                    Target::new("back").layer(2).primary(),
                    Btn::new("back").primary().label("Back"),
                    false,
                    cx,
                    |this, _, cx| this.after_reward(cx),
                )),
        }
    })
    }
}
