//! The panels beside the scene: the card detail (left) and the
//! opponent's portrait (right).

use std::path::Path;

use duel_core::rogue::{Called, SigilDef};
use gpui_kit::*;
use crate::scale::px;
use gpui_kit::base::{h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;

use crate::app::{AppView, Screen};
use crate::battle::{Battle, SigilBadge};
use crate::theme;
use crate::widgets::card_detail;
use crate::scene::hud;
use crate::widgets::card_info::stats_beside;
use crate::widgets::cy;
use crate::widgets::marquee::marquee;
use crate::gamepad::PadButton;
use crate::widgets::nav::{self, PadNav};
use super::DETAIL_W;
use crate::files::img;


impl AppView {
    /// The card info panel (top left, as in the trunk): the card under the
    /// pointer or highlight; its name, its picture with level, Attribute,
    /// Type and ATK/DEF beside it (lime raised, red lowered: by sigils in
    /// hand, by anything on the field), its text, and a one-line badge for
    /// the sigils and curses changing it (Select opens them beside the
    /// panel).
    pub(super) fn detail_panel(&self, b: &Battle, cx: &mut Context<AppView>) -> Option<Stateful<Div>> {
        // A sigil or curse (either player's): its face, whose it is, its
        // name and effect.
        if let Some(s) = b.detail.and_then(|id| b.sigil_badge(id)) {
            // Whose, on its foot, when it isn't yours.
            let theirs = (s.owner != crate::scene::HUMAN).then(|| cy::tag(&b.sigil_owner(s), theme::ca(0xa3123a, 1.0), white()));
            return Some(detail_frame(
                self.view_size.1,
                v_flex()
                    .size_full()
                    .gap(px(10.0))
                    .child(marquee("detail-name", &self.detail_name_scroll, self.detail_since, || cy::title(&s.name, 18.0)).flex_none())
                    .child(sigil_medal(s).children(theirs.map(|t| div().absolute().bottom_0().left_0().right_0().flex().justify_center().child(t))))
                    .child(card_detail::text_box("detail-text", s.text.clone(), theme::fg(), 15.0, &self.detail_scroll)),
            ));
        }
        let id = b.detail?;
        let info = b.card_info(id)?;
        let card = b.duel.card(id)?;
        // A Token on the field: its own artwork (each Sheep its colour).
        let token_from = b.detail_token();
        let path = self.renderer.as_ref()?.textures.card_path_on_field(id, token_from);
        // A monster in the human's hand (or one they are picking from a
        // pile): its stats if they played it now. On the field: what it
        // has now.
        let stats = b.detail_field_stats().or_else(|| b.detail_preview());
        // What effects made it on the field: its Level, Type and Attribute.
        let now = b.detail_field_card(card);
        let card = now.as_ref().unwrap_or(card);
        let sigils = self.detail_sigils(b);
        // On the field: its timer and counters, a short badge on the
        // picture's top right (as the field shows them).
        let badges = b
            .detail_at
            .filter(|&r| b.duel.card_at(r) == Some(id))
            .and_then(|r| super::hud_view::badges(b, duel_core::plat::time::Instant::now()).into_iter().find(|x| x.r == r));
        let art = div().relative().flex_none().child(card_detail::framed(path, ART_W)).children(badges.map(|x| art_badges(&x)));
        Some(detail_frame(
            self.view_size.1,
            v_flex()
                .size_full()
                .gap(px(10.0))
                .child(marquee("detail-name", &self.detail_name_scroll, self.detail_since, || cy::title(&info.name, 18.0)).flex_none())
                .child(h_flex().flex_none().gap(px(14.0)).items_start().child(art).child(stats_beside(card, stats)))
                .child(card_detail::text_box("detail-text", info.text, theme::fg(), 15.0, &self.detail_scroll))
                .children((!sigils.is_empty()).then(|| sigil_badge(&sigils, b.called(), b.sigil_panel, &self.paths.glyphs, cx))),
        ))
    }

    /// Select (or a click on the badge): open or close the sigil drawer,
    /// while sigils or curses change the detail card (else nothing).
    pub(crate) fn toggle_sigil_drawer(&mut self) {
        let Screen::Battle(b) = &self.screen else { return };
        if self.detail_sigils(b).is_empty() {
            return;
        }
        let open = !b.sigil_panel;
        if open {
            self.sigil_scroll.set_offset(point(px(0.0), px(0.0)));
        }
        if let Some(b) = self.battle_mut() {
            b.sigil_panel = open;
        }
    }

    /// The sigils and curses, of both players, changing the detail card,
    /// each with what it does now: a face-up monster on either field, one in
    /// the human's hand, or one in a pile they are picking from.
    pub(crate) fn detail_sigils(&self, b: &Battle) -> Vec<(SigilBadge, String)> {
        let data = self.rogue_data().ok();
        let run = self.save.as_ref().and_then(|s| s.rogue.as_ref());
        b.detail_changed_by()
            .map(|s| {
                // The run's: its choice or copy too.
                let text = match (&data, run, &s.def) {
                    (Some(data), Some(run), Some(def)) if s.owner == crate::scene::HUMAN => run.sigil_text(data, None, def),
                    _ => s.text.clone(),
                };
                (s.clone(), text)
            })
            .collect()
    }

    /// The sigil drawer (Select, while the detail card has sigils): docked
    /// to the info panel's right, under the duel track, as tall as the info
    /// panel reaches. One row a sigil, its icon, name and effect (a cursed
    /// one's boon and curse); the list scrolls with the right stick and the
    /// wheel. It follows the detail card.
    pub(super) fn sigil_drawer(&self, b: &Battle, cx: &mut Context<AppView>) -> Option<Stateful<Div>> {
        if !b.sigil_panel {
            return None;
        }
        let sigils = self.detail_sigils(b);
        if sigils.is_empty() {
            return None;
        }
        let dir = &self.paths.sigils;
        let rows = v_flex().w_full().gap(px(8.0)).children(sigils.iter().map(|(s, text)| {
            let theirs = (s.owner != crate::scene::HUMAN).then(|| b.sigil_owner(s));
            match &s.def {
                Some(def) => drawer_row(dir, def, text, theirs),
                None => super::log_screen::badge_row(&s.name, text, s.curse, None),
            }
        }));
        let top = DRAWER_TOP;
        let bottom = hud::EDGE + detail_height(self.view_size.1);
        let close = nav::glyph(&self.paths.glyphs, cx.global::<PadNav>(), PadButton::Select);
        Some(
            div()
                .id("sigil-drawer")
                .absolute()
                .top(px(top))
                .left(px(DETAIL_W + DRAWER_GAP))
                .w(px(DRAWER_W))
                .h(px((bottom - top).max(160.0)))
                .p(px(12.0))
                .occlude()
                .child(cy::plate(16.0, cy::Paint::panel()))
                .child(
                    v_flex()
                        .relative()
                        .size_full()
                        .gap(px(8.0))
                        .child(
                            h_flex()
                                .flex_none()
                                .gap(px(6.0))
                                .items_center()
                                .child(cy::ico("auto_awesome", 16.0).text_color(theme::mg()))
                                .child(cy::label(format!("{} on this card", b.called().titles)).flex_1().min_w_0().truncate())
                                .child(div().px(px(8.0)).bg(theme::cya(0.14)).font_family(theme::MONO).text_size(px(14.0)).text_color(theme::fg()).child(sigils.len().to_string())),
                        )
                        .child(card_detail::text_box_with("sigil-list", rows, theme::fg(), 13.0, &self.sigil_scroll))
                        .child(
                            h_flex()
                                .flex_none()
                                .justify_end()
                                .items_center()
                                .gap(px(6.0))
                                .pt(px(6.0))
                                .border_t_1()
                                .border_dashed()
                                .border_color(theme::cya(0.25))
                                .child(div().size(px(20.0)).flex().items_center().justify_center().child(close))
                                .child(cy::spaced("CLOSE", 10.0, 0.16).font_family(theme::DISPLAY).text_color(theme::muted())),
                        ),
                ),
        )
    }
}

/// The sigil drawer's width, and its gap from the info panel.
const DRAWER_W: f32 = 300.0;
const DRAWER_GAP: f32 = 10.0;
/// The drawer's top: under the duel track (`hud`'s TRACK_TOP + its height).
const DRAWER_TOP: f32 = 66.0;
/// Most sigil icons the badge shows, and how many when "+N" follows them.
const BADGE_ICONS: usize = 4;
const BADGE_ICONS_MORE: usize = 2;
/// The badge's room for the count: three digits (runs reach 300 sigils).
const COUNT_W: f32 = 36.0;

/// The info panel's foot while sigils or curses change its card: one line however
/// many there are. Up to four icons overlapped (a cursed one ringed red),
/// "+N" past them, the count, and Select; lit while the drawer is open. A
/// click opens or closes the drawer too.
fn sigil_badge(sigils: &[(SigilBadge, String)], called: &Called, open: bool, glyphs: &Path, cx: &mut Context<AppView>) -> Stateful<Div> {
    let shown = if sigils.len() > BADGE_ICONS { BADGE_ICONS_MORE } else { BADGE_ICONS };
    let chips = sigils.iter().take(shown).enumerate().map(|(i, (s, _))| {
        let red = s.curse || s.def.as_ref().is_some_and(|d| d.cursed);
        let ring = if red { theme::ca(theme::BLOOD, 0.8) } else { theme::cya(0.5) };
        div()
            .size(px(26.0))
            .flex_none()
            .when(i > 0, |d| d.ml(px(-8.0)))
            .rounded_full()
            .border_1()
            .border_color(ring)
            .bg(theme::ca(theme::BG, 0.95))
            .flex()
            .items_center()
            .justify_center()
            .child(if s.curse {
                cy::ico("skull", 17.0).text_color(theme::ca(0xffd0d8, 1.0)).into_any_element()
            } else {
                img(s.icon.clone()).size(px(20.0)).flex_none().object_fit(ObjectFit::Contain).into_any_element()
            })
    });
    let more = sigils.len().saturating_sub(shown);
    let curses = sigils.iter().filter(|(s, _)| s.curse).count();
    let word = match (sigils.len(), curses) {
        (1, 0) => called.upper,
        (1, _) => "CURSE",
        (n, c) if n == c => "CURSES",
        _ => called.uppers,
    };
    let edge = if open { theme::cy() } else { theme::cya(0.3) };
    h_flex()
        .id("sigil-badge")
        .flex_none()
        .h(px(36.0))
        .pl(px(6.0))
        .pr(px(8.0))
        .gap(px(10.0))
        .items_center()
        .border_1()
        .border_color(edge)
        .bg(if open { theme::cya(0.16) } else { theme::ca(0x000a10, 0.6) })
        .cursor_pointer()
        .child(h_flex().items_center().children(chips))
        .children((more > 0).then(|| div().font_family(theme::DISPLAY).text_size(px(12.0)).text_color(theme::cy()).child(format!("+{more}"))))
        // The count right-aligned in room for three digits, so the word
        // keeps its place from 1 to 300.
        .child(
            h_flex()
                .ml_auto()
                .items_center()
                .font_family(theme::DISPLAY)
                .font_weight(FontWeight::BOLD)
                .text_color(theme::fg())
                .child(h_flex().flex_none().w(px(COUNT_W)).justify_end().child(cy::spaced(&sigils.len().to_string(), 12.0, 0.14)))
                .child(div().w(px(4.0)))
                .child(cy::spaced(word, 12.0, 0.14)),
        )
        .child(div().flex_none().size(px(22.0)).flex().items_center().justify_center().child(nav::glyph(glyphs, cx.global::<PadNav>(), PadButton::Select)))
        .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
            this.toggle_sigil_drawer();
            cx.notify();
        }))
}

/// One of the drawer's rows: the sigil's icon in a square, its name, and
/// its effect (a cursed one's boon and curse), a lime edge (red if cursed).
/// `theirs`: whose, when it isn't the human's.
pub(super) fn drawer_row(dir: &Path, s: &SigilDef, text: &str, theirs: Option<String>) -> Div {
    sigil_row(dir, s, text, theirs, None)
}

/// [`drawer_row`], and `off`: why the sigil does nothing (more) in this
/// Duel. It is grey then, as its medal went.
pub(super) fn sigil_row(dir: &Path, s: &SigilDef, text: &str, theirs: Option<String>, off: Option<&str>) -> Div {
    let edge = if off.is_some() { theme::muted() } else if s.cursed { theme::c(theme::BLOOD) } else { theme::c(theme::LIME) };
    let effect = match s.parts() {
        Some((boon, curse)) => crate::screens::rogue::cursed_parts(boon, curse, 12.0).into_any_element(),
        None => div().w_full().text_size(px(12.0)).line_height(px(16.0)).text_color(theme::muted()).child(text.to_string()).into_any_element(),
    };
    h_flex()
        .w_full()
        .gap(px(10.0))
        .items_start()
        .p(px(8.0))
        .border_l_2()
        .border_color(edge)
        .bg(if s.cursed { theme::ca(theme::BLOOD, 0.1) } else { theme::ca(0x000a10, 0.55) })
        .child(
            div()
                .size(px(40.0))
                .flex_none()
                .flex()
                .items_center()
                .justify_center()
                .border_1()
                .border_color(if s.cursed { theme::ca(theme::BLOOD, 0.6) } else { theme::cya(0.38) })
                .bg(theme::ca(0x041c28, 0.85))
                .child(crate::screens::rogue::sigil_icon(dir, s, 34.0).grayscale(off.is_some()).opacity(if off.is_some() { 0.55 } else { 1.0 })),
        )
        .child(
            v_flex()
                .flex_1()
                .min_w_0()
                .gap(px(3.0))
                .child(
                    h_flex()
                        .gap(px(6.0))
                        .items_center()
                        .child(cy::title(&s.name, 12.0).min_w_0().truncate())
                        .children(s.cursed.then(|| cy::ico("skull", 14.0).text_color(theme::c(theme::BLOOD)))),
                )
                .children(theirs.map(|w| h_flex().child(cy::tag(&w, theme::ca(0xa3123a, 1.0), white()))))
                .children(off.map(|why| h_flex().child(cy::tag(why, theme::ca(theme::BLOOD, 0.35), theme::fg()).child(cy::ico("lock", 12.0)))))
                .child(div().w_full().when(off.is_some(), |d| d.opacity(0.5)).child(effect)),
        )
}

/// The info panel's picture width.
const ART_W: f32 = crate::widgets::card_size::LG;
/// The info panel's height at most; less in a short window, to leave the
/// name plate room below it.
const DETAIL_H: f32 = 462.0;

/// The info panel's height in a window `h` tall.
/// The info panel's badges for a field card, stacked at its picture's top
/// right: the number alone (no pips, no limit), coloured as on the field:
/// a timer gold (red on its last turn), a doom red, Spell Counters cyan
/// (lime at their limit), other counters lime.
fn art_badges(x: &hud::CardBadges) -> Div {
    let pill = |icon: Div, n: u32, color: u32, edge: u32| {
        h_flex()
            .flex_none()
            .gap(px(3.0))
            .items_center()
            .px(px(5.0))
            .py(px(2.0))
            .bg(theme::ca(theme::BG, 0.95))
            .border_1()
            .border_color(theme::ca(edge, 0.85))
            .text_color(theme::c(color))
            .child(icon)
            .child(div().font_family(theme::DISPLAY).font_weight(FontWeight::BLACK).text_size(px(15.0)).line_height(px(16.0)).child(n.to_string()))
    };
    let mut col = v_flex().absolute().top(px(3.0)).right(px(3.0)).gap(px(3.0)).items_end();
    if let Some(t) = x.timer {
        let c = if t.n <= 1 { theme::RED } else { theme::GOLD };
        let edge = if t.n <= 1 || x.r.player == crate::scene::HUMAN { c } else { theme::MAGENTA };
        col = col.child(pill(cy::ico("hourglass_top", 16.0), t.n, c, edge));
    }
    if let Some(d) = x.doom {
        col = col.child(pill(cy::ico("skull", 16.0), d.n, if d.n <= 1 { theme::FG } else { 0xffd0d8 }, theme::RED));
    }
    if let Some(n) = x.counter {
        let full = x.spell && n.max.is_some_and(|m| n.n >= m);
        let c = if !x.spell || full { theme::LIME } else { theme::CYAN };
        let mark = if x.spell { cy::ico("diamond", 14.0) } else { div().flex_none().size(px(8.0)).rounded_full().bg(theme::c(c)) };
        col = col.child(pill(mark, n.n, c, c));
    }
    col
}

fn detail_height(h: f32) -> f32 {
    DETAIL_H.min(h - hud::PLATE_H - nav::RIBBON_H - 12.0 - 3.0 * hud::EDGE).max(200.0)
}

/// How tall the info panel's sigil is.
const MEDAL_H: f32 = 190.0;

/// A sigil's or curse's face in the info panel: its icon (or a skull) in a
/// hexagon, the shape it has as it works. Magenta the opponent's, red a
/// curse or a cursed sigil.
fn sigil_medal(s: &SigilBadge) -> Div {
    let medal = s.medal();
    let edge = if s.curse || medal.cursed {
        theme::c(theme::BLOOD)
    } else if s.owner != crate::scene::HUMAN {
        theme::mg()
    } else {
        theme::cy()
    };
    let face = if s.curse {
        cy::ico("skull", MEDAL_H * 0.55).text_color(edge).into_any_element()
    } else {
        img(s.icon.clone()).size(px(MEDAL_H * 0.62)).object_fit(ObjectFit::Contain).into_any_element()
    };
    div()
        .relative()
        .flex_none()
        .w_full()
        .h(px(MEDAL_H))
        .child(cy::hex(edge.into(), theme::ca(0x04161f, 1.0).into(), 4.0))
        .child(div().absolute().inset_0().flex().items_center().justify_center().child(face))
}

/// The info panel's chamfered box at the top left, holding `content`.
fn detail_frame(h: f32, content: Div) -> Stateful<Div> {
    let height = detail_height(h);
    div()
        .id("detail")
        .absolute()
        .top(px(hud::EDGE))
        .left(px(hud::EDGE))
        .w(px(DETAIL_W - hud::EDGE))
        .h(px(height))
        .p(px(12.0))
        .occlude()
        .child(cy::plate(16.0, cy::Paint::panel()))
        .child(div().relative().size_full().child(content))
}

/// A duelist's picture in a chamfered box `hud::AVATAR` square at
/// (`left`, `top`). The picture is taller than the box and cropped from the
/// top, so a bust shows its face.
fn portrait_box(id: &'static str, path: std::path::PathBuf, left: f32, top: f32, edge: Hsla) -> Stateful<Div> {
    let side = hud::AVATAR;
    div()
        .id(id)
        .absolute()
        .left(px(left))
        .top(px(top))
        .size(px(side))
        .occlude()
        .child(cy::plate(14.0, cy::Paint::flat(edge)))
        .child(
            div()
                .absolute()
                .inset(px(2.0))
                .overflow_hidden()
                .child(img(path).absolute().top_0().left_0().w(px(side - 4.0)).h(px((side - 4.0) * 4.0 / 3.0)).object_fit(ObjectFit::Cover)),
        )
}

/// The opponent's picture, right of their name plate (top right).
pub(super) fn opponent_portrait(b: &Battle, w: f32) -> Option<Stateful<Div>> {
    let edge = if theme::shadow() { rgb(theme::BLOOD).into() } else { theme::mg() };
    b.opponent_portrait.clone().map(|p| portrait_box("opponent-portrait", p, w - hud::EDGE - hud::AVATAR, hud::EDGE, edge))
}

/// The human's character, left of their name plate (bottom left).
pub(super) fn player_portrait(b: &Battle, h: f32) -> Option<Stateful<Div>> {
    let plate = hud::human_plate(h, true);
    b.player_portrait.clone().map(|p| portrait_box("player-portrait", p, hud::EDGE, plate[3] - hud::AVATAR, theme::cy()))
}
