//! The duel information screen (Y): tabs along the top between LB and RB.
//! Duel Information shows both players' LP and piles, the human's sigils
//! and the opponent's curses; the Duel Log lists the duel turn by turn,
//! a step picked with up / down (left / right a turn) shown in full beside
//! the list.

use gpui_kit::*;
use crate::scale::px;
use gpui_kit::base::{h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;

use duel_core::rogue::{self, RogueData, RogueRun};
use duel_core::*;

use crate::app::{AppView, Screen};
use crate::battle::{AI_SEAT, Battle, DuelLog, LogLine, LogStep, LogTab, Seg, Tone};
use crate::scene::HUMAN;
use crate::theme;
use crate::widgets::tabs;
use crate::widgets::{card_detail, cy, modal, nav};
use crate::gamepad::PadButton;
use crate::widgets::nav::PadNav;

/// The step list's width, out of the panel's.
const LIST_SHARE: f32 = 0.44;

/// A player's colour: cyan for the human, magenta for the opponent.
fn player_color(p: PlayerId) -> Hsla {
    if p == HUMAN { theme::cy() } else { theme::mg() }
}

fn tone_color(t: Tone) -> Hsla {
    match t {
        Tone::Plain => theme::fg(),
        Tone::Phase => theme::muted(),
        Tone::Chain => theme::c(theme::GOLD),
        Tone::Bad => theme::c(theme::RED),
        Tone::Good => theme::c(theme::LIME),
    }
}

/// The row of the step list (turn headings and steps) the step `at` is.
fn list_row(log: &DuelLog, at: (usize, usize)) -> usize {
    let before: usize = log.turns[..at.0].iter().filter(|t| !t.steps.is_empty()).map(|t| 1 + t.steps.len()).sum();
    before + 1 + at.1
}

/// Short phase names for the step list.
fn phase_tag(p: Phase) -> &'static str {
    match p {
        Phase::Draw => "DP",
        Phase::Standby => "SP",
        Phase::Main1 => "M1",
        Phase::Battle => "BP",
        Phase::Main2 => "M2",
        Phase::End => "EP",
    }
}

/// `segs` with names put in, cards and players lit up.
fn styled(b: &Battle, segs: &[Seg]) -> StyledText {
    let mut text = String::new();
    let mut marks = Vec::new();
    for s in segs {
        let start = text.len();
        match s {
            Seg::Text(s) => text.push_str(s),
            Seg::Who(p) | Seg::Whose(p) => {
                text.push_str(&if matches!(s, Seg::Who(_)) { b.name(*p) } else { b.possessive(*p) });
                let style = HighlightStyle { color: Some(player_color(*p)), font_weight: Some(FontWeight::BOLD), ..Default::default() };
                marks.push((start..text.len(), style));
            }
            Seg::Card(c) => {
                text.push_str(&b.card_name(*c));
                let style = HighlightStyle { color: Some(theme::c(theme::GOLD)), font_weight: Some(FontWeight::BOLD), ..Default::default() };
                marks.push((start..text.len(), style));
            }
        }
    }
    StyledText::new(text).with_highlights(marks)
}

impl AppView {
    /// Before drawing: a newly picked step (or the screen just opened)
    /// scrolls the step list to it and its details to their top.
    pub(super) fn sync_log_scroll(&mut self) {
        let shown = match &self.screen {
            Screen::Battle(b) => b.log_view.filter(|v| v.tab == LogTab::Log).and_then(|_| b.log_at()).map(|at| (at, list_row(&b.log, at))),
            _ => None,
        };
        if shown.map(|s| s.0) != self.log_shown {
            if let Some((_, row)) = shown {
                self.log_scroll.scroll_to_item(row);
                self.log_detail_scroll.set_offset(point(px(0.0), px(0.0)));
            }
            self.log_shown = shown.map(|s| s.0);
        }
    }

    /// The duel information screen, while it is open.
    pub(super) fn log_screen(&self, b: &Battle, cx: &mut Context<AppView>) -> Option<Stateful<Div>> {
        let view = b.log_view?;
        let (w, h) = self.view_size;
        let pw = (w - 80.0).clamp(640.0, 1240.0);
        let ph = (h - nav::RIBBON_H - 60.0).clamp(380.0, 760.0);
        let body = match view.tab {
            LogTab::Info => self.info_tab(b),
            LogTab::Log => self.log_tab(b, pw, cx),
        };
        let panel = v_flex()
            .absolute()
            .inset_0()
            .p(px(18.0))
            .gap(px(12.0))
            .child(self.log_tabs(view.tab, cx))
            .child(div().flex_1().min_h_0().child(body))
            .child(h_flex().flex_none().justify_end().child(self.close_button(cx)));
        Some(modal::modal_shell("duel-info", pw, ph, 18.0, panel, cx, |this, _, _| {
            if let Some(b) = this.battle_mut() {
                b.log_view = None;
                b.version += 1;
            }
        }))
    }

    /// The Close button, bottom right: B's glyph and CLOSE.
    fn close_button(&self, cx: &mut Context<AppView>) -> Stateful<Div> {
        let glyph = nav::glyph(&self.paths.glyphs, cx.global::<PadNav>(), PadButton::B);
        h_flex()
            .id("duel-info-close")
            .flex_none()
            .h(px(36.0))
            .px(px(14.0))
            .gap(px(8.0))
            .items_center()
            .bg(theme::ca(0x041c28, 0.6))
            .border_1()
            .border_color(theme::cya(0.3))
            .text_color(theme::fg())
            .cursor_pointer()
            .hover(|d| d.bg(theme::cya(0.14)).border_color(theme::cy()))
            .child(div().size(px(20.0)).flex().items_center().justify_center().child(glyph))
            .child(cy::bold(12.0).child(cy::spaced("CLOSE", 12.0, 0.16)))
            .on_click(cx.listener(|this, _, _, cx| {
                if let Some(b) = this.battle_mut() {
                    b.log_view = None;
                    b.version += 1;
                }
                cx.notify();
            }))
    }

    /// LB, the tabs (sharing the width), RB.
    fn log_tabs(&self, open: LogTab, cx: &mut Context<AppView>) -> Div {
        let pad = cx.global::<PadNav>();
        let (lb, rb) = (nav::glyph(&self.paths.glyphs, pad, PadButton::Lb), nav::glyph(&self.paths.glyphs, pad, PadButton::Rb));
        let tab = |t: LogTab, cx: &mut Context<AppView>| {
            let icon = match t {
                LogTab::Info => "info",
                LogTab::Log => "menu_book",
            };
            tabs::tab(("log-tab", t as usize), Some(icon), t.label(), None, t == open).on_click(cx.listener(move |this, _, _, cx| {
                if let Some(v) = this.battle_mut().and_then(|b| b.log_view.as_mut()) {
                    v.tab = t;
                }
                cx.notify();
            }))
        };
        let row: Vec<_> = LogTab::ALL.into_iter().map(|t| tab(t, cx)).collect();
        tabs::tab_row(lb, row, rb)
    }

    // ------------------------------------------------------------ information

    fn info_tab(&self, b: &Battle) -> Div {
        let run = self.save.as_ref().and_then(|s| s.rogue.as_ref());
        let data = self.rogue_data().ok();
        let rogue = run.zip(data.as_deref());
        let sigils = self.info_sigils(b, rogue);
        let curses = self.info_curses(b, rogue);
        let head = if b.sigils.iter().any(|s| s.owner == AI_SEAT && !s.curse) {
            ("auto_awesome", format!("Opponent's {} & curses", b.called().many))
        } else {
            ("skull", "Opponent's curses".to_string())
        };
        let lists = h_flex()
            .w_full()
            .gap(px(16.0))
            .items_start()
            .child(v_flex().flex_1().min_w_0().gap(px(8.0)).child(cy::section_head("auto_awesome", &format!("Your {}", b.called().many))).child(sigils))
            .child(v_flex().flex_1().min_w_0().gap(px(8.0)).child(cy::section_head(head.0, &head.1)).child(curses));
        h_flex()
            .size_full()
            .gap(px(16.0))
            .items_start()
            .child(self.info_duel(b, rogue))
            .child(
                div().flex_1().min_w_0().h_full().pr(px(14.0)).child(scroll_area("duel-info-lists", &self.info_scroll, vec![lists.into_any_element()])),
            )
    }

    /// The duel at a glance: turn and phase, each player's LP and piles.
    fn info_duel(&self, b: &Battle, rogue: Option<(&RogueRun, &RogueData)>) -> Div {
        let d = &b.duel;
        let row = |label: &str, value: String| {
            h_flex()
                .w_full()
                .justify_between()
                .text_size(px(13.0))
                .child(div().text_color(theme::muted()).child(label.to_string()))
                .child(div().font_family(theme::MONO).text_color(theme::fg()).child(value))
        };
        let player = |p: PlayerId| {
            let pl = &d.players[p];
            let mut col = v_flex()
                .w_full()
                .gap(px(4.0))
                .p(px(10.0))
                .border_l_2()
                .border_color(player_color(p))
                .bg(theme::ca(0x000a10, 0.55))
                .child(
                    h_flex()
                        .justify_between()
                        .items_center()
                        .child(cy::title(b.name(p), 14.0).text_color(player_color(p)).min_w_0().truncate())
                        .child(cy::num(pl.lp.to_string(), 20.0)),
                )
                .child(row("Hand", pl.hand.len().to_string()))
                .child(row("Deck", pl.deck.len().to_string()))
                .child(row("Graveyard", pl.graveyard.len().to_string()))
                .child(row("Banished", pl.banished.len().to_string()));
            if !pl.extra.is_empty() {
                col = col.child(row("Extra Deck", pl.extra.len().to_string()));
            }
            col
        };
        let turn = if d.turn == 0 { "Not started".to_string() } else { format!("{} · {} Phase", d.turn, d.phase.label()) };
        let mut col = v_flex()
            .flex_none()
            .w(px(280.0))
            .gap(px(10.0))
            .child(cy::section_head("swords", "Duel"))
            .child(row("Turn", turn))
            .child(row("Turn player", b.name(d.turn_player)));
        if let Some((run, data)) = rogue {
            col = col.child(row("Round", (run.round + 1).to_string()));
            if run.challenge > 0 {
                col = col.child(row("Challenge", run.challenge.to_string()));
            }
            if run.is_shadow(data) {
                col = col.child(h_flex().child(cy::shadow_tag()));
            }
        }
        col.child(player(HUMAN)).child(player(AI_SEAT))
    }

    /// The human's sigils: a Rogue run's all (with duel effects or not),
    /// else those in the duel.
    fn info_sigils(&self, b: &Battle, rogue: Option<(&RogueRun, &RogueData)>) -> Div {
        let dir = &self.paths.sigils;
        let list = v_flex().w_full().gap(px(8.0));
        if let Some((run, data)) = rogue {
            let held: Vec<_> = run.held(data).collect();
            if held.is_empty() {
                return list.child(empty(&format!("No {} yet.", b.called().many)));
            }
            let sealed = rogue::sealed_now(run, data);
            return list.children(held.into_iter().enumerate().map(|(i, s)| {
                let text = run.sigil_text(data, None, s);
                let used = || b.sigils.iter().any(|x| x.owner == HUMAN && x.def.as_ref().is_some_and(|d| d.id == s.id) && b.sigil_spent(x));
                let off = if sealed.contains(&i) { Some("Sealed by Relic Seal") } else { used().then_some("Used up") };
                super::panels::sigil_row(dir, s, &text, None, off)
            }));
        }
        let mine: Vec<_> = b.sigils.iter().filter(|s| s.owner == HUMAN).collect();
        if mine.is_empty() {
            return list.child(empty(&format!("No {} in this duel.", b.called().many)));
        }
        list.children(mine.into_iter().map(|s| sigil_row(dir, s, b.sigil_spent(s))))
    }

    /// The opponent's curses (a Shadow Duel's), and any sigils of theirs in
    /// the duel.
    fn info_curses(&self, b: &Battle, rogue: Option<(&RogueRun, &RogueData)>) -> Div {
        let mut list = v_flex().w_full().gap(px(8.0));
        let mut any = false;
        let mut tallied = false;
        if let Some((run, data)) = rogue
            && run.is_shadow(data)
        {
            for (def, n) in rogue::tally(data, &run.duel_curses(data)) {
                let def = def.at(run.challenge);
                list = list.child(badge_row(&def.name, &def.text, true, (n > 1).then_some(n)));
                any = true;
                tallied = true;
            }
        }
        // Sigils in the opponent's sigil zone: a sigil of theirs, or a
        // curse's duel card when the curses aren't listed above.
        for s in b.sigils.iter().filter(|s| s.owner == AI_SEAT && !(s.curse && tallied)) {
            list = list.child(sigil_row(&self.paths.sigils, s, b.sigil_spent(s)));
            any = true;
        }
        if !any {
            list = list.child(empty("No curses this duel."));
        }
        list
    }

    // ------------------------------------------------------------ log

    fn log_tab(&self, b: &Battle, pw: f32, cx: &mut Context<AppView>) -> Div {
        let at = b.log_at();
        let mut rows: Vec<AnyElement> = Vec::new();
        for (ti, turn) in b.log.turns.iter().enumerate() {
            if turn.steps.is_empty() {
                continue;
            }
            let head = match turn.player {
                Some(p) => h_flex()
                    .gap(px(8.0))
                    .child(format!("TURN {}", turn.turn))
                    .child(div().text_color(player_color(p)).child(b.name(p).to_uppercase())),
                None => h_flex().child("BEFORE THE FIRST TURN"),
            };
            rows.push(
                h_flex()
                    .w_full()
                    .pt(px(10.0))
                    .pb(px(4.0))
                    .gap(px(8.0))
                    .items_center()
                    .font_family(theme::DISPLAY)
                    .font_weight(FontWeight::BOLD)
                    .text_size(px(12.0))
                    .text_color(theme::muted())
                    .child(head)
                    .child(div().flex_1().h(px(1.0)).bg(theme::cya(0.2)))
                    .into_any_element(),
            );
            for (si, step) in turn.steps.iter().enumerate() {
                rows.push(step_row(b, step, (ti, si), at == Some((ti, si)), cx).into_any_element());
            }
        }
        if rows.is_empty() {
            rows.push(empty("Nothing has happened yet.").into_any_element());
        }
        let list = div()
            .flex_none()
            .w(px((pw - 36.0) * LIST_SHARE))
            .h_full()
            .pr(px(14.0))
            .child(scroll_area("duel-log-list", &self.log_scroll, rows));
        let detail = match at.and_then(|at| Some((at, b.log.step(at)?))) {
            Some((at, step)) => self.step_detail(b, at, step),
            None => div(),
        };
        h_flex()
            .size_full()
            .gap(px(16.0))
            .child(list)
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .p(px(14.0))
                    .pr(px(20.0))
                    .bg(theme::ca(0x000a10, 0.55))
                    .border_1()
                    .border_color(theme::cya(0.18))
                    .child(scroll_area("duel-log-detail", &self.log_detail_scroll, vec![detail.into_any_element()])),
            )
    }

    /// A step in full: who did what, every line of what it caused, LP
    /// afterwards and the cards it named.
    fn step_detail(&self, b: &Battle, at: (usize, usize), step: &LogStep) -> Div {
        let turn = &b.log.turns[at.0];
        let all = b.log.steps();
        let n = all.iter().position(|&s| s == at).unwrap_or(0) + 1;
        let when = if turn.turn == 0 {
            format!("Duel start · step {n} of {}", all.len())
        } else {
            format!("Turn {} · {} Phase · step {n} of {}", turn.turn, step.phase.label(), all.len())
        };
        let who = match step.actor {
            Some(p) => div().text_color(player_color(p)).child(b.name(p)),
            None => div().text_color(theme::muted()).child("The duel"),
        };
        let lines = v_flex().w_full().gap(px(5.0)).children(step.lines.iter().map(|l| line_row(b, l)));
        let lp = |p: PlayerId| {
            h_flex()
                .gap(px(6.0))
                .items_center()
                .child(div().text_color(player_color(p)).child(b.name(p)))
                .child(cy::num(step.lp[p].to_string(), 16.0))
        };
        let cards = step.cards();
        v_flex()
            .w_full()
            .gap(px(10.0))
            .child(cy::kicker(when))
            .child(
                v_flex()
                    .gap(px(2.0))
                    .child(cy::bold(13.0).child(who))
                    .child(div().text_size(px(18.0)).line_height(px(24.0)).text_color(theme::fg()).child(styled(b, &step.title))),
            )
            .child(cy::rule())
            .child(lines)
            .child(cy::rule())
            .child(h_flex().gap(px(18.0)).text_size(px(13.0)).child(cy::label("LP after")).child(lp(HUMAN)).child(lp(AI_SEAT)))
            .children((!cards.is_empty()).then(|| {
                v_flex().gap(px(8.0)).child(cy::label("Cards in this step")).children(cards.into_iter().filter_map(|c| {
                    let info = b.card_info(c)?;
                    let text = b.sigil_badge(c).map_or(info.text, |s| s.text.clone());
                    Some(
                        v_flex()
                            .w_full()
                            .gap(px(3.0))
                            .p(px(8.0))
                            .border_l_2()
                            .border_color(theme::ca(theme::GOLD, 0.6))
                            .bg(theme::ca(theme::GOLD, 0.05))
                            .child(cy::bold(13.0).text_color(theme::c(theme::GOLD)).child(info.name))
                            .child(div().w_full().text_size(px(12.0)).line_height(px(16.0)).text_color(theme::muted()).child(text)),
                    )
                }))
            }))
    }
}

/// `rows` scrolling in the room they are given (by `handle`: the right
/// stick, the wheel), with the thin scrollbar just right of them when they
/// overflow. The rows are the scrolled element's own children, so
/// `handle.scroll_to_item` counts them.
fn scroll_area(id: &'static str, handle: &ScrollHandle, rows: Vec<AnyElement>) -> Div {
    div()
        .relative()
        .size_full()
        .child(div().id(id).size_full().overflow_y_scroll().track_scroll(handle).children(rows))
        .children(card_detail::scrollbar(handle))
}

/// A step in the list: who (a colour bar), the phase, what was done.
fn step_row(b: &Battle, step: &LogStep, at: (usize, usize), on: bool, cx: &mut Context<AppView>) -> Stateful<Div> {
    let bar = step.actor.map_or(theme::cya(0.25), player_color);
    h_flex()
        .id(("log-step", at.0 * 10_000 + at.1))
        .w_full()
        .min_h(px(30.0))
        .px(px(8.0))
        .gap(px(8.0))
        .items_center()
        .border_l_2()
        .border_color(bar)
        .cursor_pointer()
        .when(on, |d| d.bg(theme::cya(0.16)).border_1().border_color(theme::cy()))
        .when(!on, |d| d.hover(|d| d.bg(theme::cya(0.06))))
        .child(div().flex_none().w(px(22.0)).font_family(theme::MONO).text_size(px(11.0)).text_color(theme::muted()).child(phase_tag(step.phase)))
        .child(div().flex_1().min_w_0().truncate().text_size(px(13.0)).text_color(theme::fg()).child(styled(b, &step.title)))
        .children((step.lines.len() > 1).then(|| {
            div().flex_none().font_family(theme::MONO).text_size(px(11.0)).text_color(theme::muted()).child(step.lines.len().to_string())
        }))
        .on_click(cx.listener(move |this, _, _, cx| {
            if let Some(v) = this.battle_mut().and_then(|b| b.log_view.as_mut()) {
                v.at = Some(at);
            }
            cx.notify();
        }))
}

/// One line of a step: a mark in its tone, indented under a chain link.
fn line_row(b: &Battle, l: &LogLine) -> Div {
    let color = tone_color(l.tone);
    let mark = match l.tone {
        Tone::Chain => "stacks",
        Tone::Bad => "warning",
        Tone::Good => "favorite",
        Tone::Phase => "schedule",
        Tone::Plain => "chevron_right",
    };
    h_flex()
        .w_full()
        .gap(px(8.0))
        .items_start()
        .when(l.nested, |d| d.pl(px(22.0)))
        .child(cy::ico(mark, 15.0).flex_none().mt(px(2.0)).text_color(color))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .text_size(px(14.0))
                .line_height(px(19.0))
                .text_color(if l.tone == Tone::Plain { theme::fg() } else { color })
                .child(styled(b, &l.segs)),
        )
}

/// A sigil or curse in the duel, in the information tab. `spent`: it does
/// nothing more in this Duel.
fn sigil_row(dir: &std::path::Path, s: &crate::battle::SigilBadge, spent: bool) -> Div {
    match &s.def {
        Some(def) => super::panels::sigil_row(dir, def, &s.text, None, spent.then_some("Used up")),
        None => badge_row(&s.name, &s.text, s.curse, None),
    }
}

/// A curse in the information tab.
pub(super) fn badge_row(name: &str, text: &str, curse: bool, count: Option<usize>) -> Div {
    let edge = if curse { theme::c(theme::BLOOD) } else { theme::c(theme::LIME) };
    h_flex()
        .w_full()
        .gap(px(10.0))
        .items_start()
        .p(px(8.0))
        .border_l_2()
        .border_color(edge)
        .bg(if curse { theme::ca(theme::BLOOD, 0.1) } else { theme::ca(0x000a10, 0.55) })
        .children(curse.then(|| crate::screens::rogue::skull_mark(34.0)))
        .child(
            v_flex()
                .flex_1()
                .min_w_0()
                .gap(px(3.0))
                .child(
                    h_flex()
                        .gap(px(6.0))
                        .items_center()
                        .child(cy::title(name, 12.0).min_w_0().truncate())
                        .children(count.map(|n| cy::tag(format!("×{n}"), theme::ca(theme::BLOOD, 0.3), theme::fg()))),
                )
                .child(div().w_full().text_size(px(12.0)).line_height(px(16.0)).text_color(theme::muted()).child(text.to_string())),
        )
}

fn empty(text: &str) -> Div {
    div().p(px(10.0)).text_size(px(13.0)).text_color(theme::muted()).child(text.to_string())
}
