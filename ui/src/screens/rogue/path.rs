//! Choosing the next opponent (Duel pressed): five cards, each a duelist
//! (hidden until revealed for coins) and the shop boost their win brings.
//! X describes a card's boost sigil in a modal.

use duel_core::CardDb;
use duel_core::rogue::{self, OpponentDeck, PathChoice, RogueData, RogueRun, SigilDef};
use gpui_kit::*;
use crate::scale::px;
use gpui_kit::base::{h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;

use crate::app::AppView;
use crate::gamepad::PadButton;
use crate::paths::Paths;
use crate::theme;
use crate::widgets::card_detail::{PACK_RATIO, text_box, text_box_with};
use crate::widgets::cy::{self, Btn};
use crate::widgets::modal::modal_shell;
use crate::widgets::nav::{self, PadNav, Target};
use super::{fusions, RogueState};
use super::actions::{choose_path, close_deck_view, close_path_info, leave_guidance, open_deck_view, open_path_info, reveal_path};
use super::ready::{danger, portrait, round_track};
use super::sigils::sigil_icon;
use crate::files::img;

/// An opponent's card (the mockup's `.scr-path .choice`).
const PATH_W: f32 = 220.0;
const PATH_H: f32 = 440.0;
const PATH_GAP: f32 = 18.0;
const PORTRAIT_H: f32 = 180.0;
/// The sigil modal: a fixed size whatever the sigil.
const INFO_W: f32 = 600.0;
const INFO_H: f32 = 268.0;
const INFO_ICON: f32 = 116.0;
/// The modal's close target: on a layer of its own, so the controller
/// can't move to the cards behind it.
pub(crate) const INFO_CLOSE: &str = "path-info-close";
/// Deck Spyglass's deck view, and its close target.
const DECK_W: f32 = 640.0;
const DECK_H: f32 = 520.0;
pub(crate) const DECK_CLOSE: &str = "path-deck-close";

/// The nav key of path `i`'s card.
pub(crate) fn path_key(i: usize) -> ElementId {
    ElementId::from(("path", i))
}

/// The path whose card the controller highlights.
pub(crate) fn focused_path(nav: &PadNav, paths: usize) -> Option<usize> {
    let f = nav.focused.as_ref()?;
    (0..paths).find(|&i| *f == path_key(i))
}

/// A path's boost sigil, if it brings one.
pub(crate) fn path_sigil<'a>(data: &'a RogueData, p: &PathChoice) -> Option<&'a SigilDef> {
    p.guidance.as_ref()?.sigil.as_deref().and_then(|s| data.sigil(s))
}

/// The hidden duelist's portrait: the backdrop, a big "?" and the reveal
/// price (a click pays it).
fn mystery_portrait(i: usize, price: u32, dirs: &Paths, cx: &mut Context<AppView>) -> Stateful<Div> {
    let nav = cx.global::<PadNav>();
    let badge = h_flex()
        .id(("path-reveal", i))
        .absolute()
        .bottom(px(12.0))
        .left_0()
        .right_0()
        .justify_center()
        .child(
            h_flex()
                .gap(px(6.0))
                .items_center()
                .px(px(12.0))
                .py(px(4.0))
                .bg(theme::ca(0x020c12, 0.9))
                .border_1()
                .border_color(theme::ca(theme::GOLD, 0.5))
                .cursor_pointer()
                .hover(|d| d.border_color(theme::c(theme::GOLD)))
                .child(div().size(px(20.0)).flex().items_center().justify_center().child(nav::glyph(&dirs.glyphs, nav, PadButton::Y)))
                .child(div().font_family(theme::DISPLAY).text_color(theme::fg()).child(cy::spaced("REVEAL", 12.0, 0.12)))
                .child(cy::ico("monetization_on", 16.0).text_color(rgb(theme::GOLD)))
                .child(cy::bold(12.0).text_color(rgb(theme::GOLD)).child(price.to_string())),
        )
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |this, _: &MouseDownEvent, _, cx| {
                cx.stop_propagation();
                reveal_path(this, i);
                cx.notify();
            }),
        );
    div()
        .id(("path-mystery", i))
        .relative()
        .flex_none()
        .w(px(PATH_W))
        .h(px(PORTRAIT_H))
        .overflow_hidden()
        .bg(theme::ca(0x020a10, 1.0))
        .child(img(dirs.ui_img.join("portrait_bg.png")).absolute().inset_0().size_full().opacity(0.35))
        .child(
            div()
                .absolute()
                .inset_0()
                .pb(px(30.0))
                .flex()
                .items_center()
                .justify_center()
                .child(cy::title("?", 96.0).text_color(theme::cya(0.55))),
        )
        .child(badge)
}

/// One boost on a lime-edged strip.
fn boost_line(icon: AnyElement, text: String) -> Div {
    h_flex()
        .h(px(26.0))
        .px(px(6.0))
        .gap(px(6.0))
        .items_center()
        .overflow_hidden()
        .border_l_2()
        .border_color(rgb(theme::LIME))
        .bg(linear_gradient(90.0, linear_color_stop(hsla(0.23, 1.0, 0.6, 0.12), 0.0), linear_color_stop(transparent_black(), 1.0)))
        .child(div().w(px(22.0)).flex_none().flex().justify_center().child(icon))
        .child(div().min_w_0().text_size(px(12.0)).whitespace_nowrap().text_ellipsis().overflow_hidden().child(text))
}

/// What path `i` brings: its shop boost, one lime-edged line each (a click
/// on the sigil describes it), or the final round's line.
pub(super) fn reward_lines(i: usize, p: &PathChoice, db: &CardDb, data: &RogueData, dirs: &Paths, cx: &mut Context<AppView>) -> Vec<AnyElement> {
    match &p.guidance {
        Some(g) => {
            let boost = g.category.as_deref().and_then(|c| data.category(c));
            let set = g.pack.as_deref().and_then(|c| db.set(c));
            let mut v = vec![boost_line(
                cy::ico("style", 18.0).text_color(theme::cy()).into_any_element(),
                boost.map_or_else(|| "Random cards".into(), |c| c.name.clone()),
            )
            .into_any_element()];
            if let Some(s) = set {
                v.push(
                    boost_line(
                        img(dirs.packs.join(&s.pack_image)).w(px(14.0)).h(px(14.0 * PACK_RATIO)).flex_none().object_fit(ObjectFit::Contain).into_any_element(),
                        s.name.clone(),
                    )
                    .into_any_element(),
                );
            }
            if let Some(s) = path_sigil(data, p) {
                // A click describes the sigil (and doesn't pick the path).
                v.push(
                    boost_line(sigil_icon(&dirs.sigils, s, 22.0).into_any_element(), s.name.clone())
                        .id(("path-sigil", i))
                        .cursor_pointer()
                        .hover(|d| d.bg(theme::ca(theme::LIME, 0.18)))
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |this, _: &MouseDownEvent, _, cx| {
                                cx.stop_propagation();
                                open_path_info(this, i);
                                cx.notify();
                            }),
                        )
                        .into_any_element(),
                );
            }
            v
        }
        None => vec![div().text_sm().text_color(theme::muted()).child("The final duel: win it all").into_any_element()],
    }
}

/// The heading over [`reward_lines`]: "Shop boost", or "Final round".
pub(super) fn reward_head(p: &PathChoice) -> Div {
    h_flex()
        .pt_1()
        .gap_2()
        .items_center()
        .child(cy::ico(if p.guidance.is_some() { "bolt" } else { "crown" }, 16.0).text_color(rgb(theme::LIME)))
        .child(div().font_family(theme::DISPLAY).font_weight(FontWeight::BOLD).text_xs().text_color(rgb(theme::LIME)).child(if p.guidance.is_some() { "SHOP BOOST" } else { "FINAL ROUND" }))
}

/// What the Challenge level adds to offered opponent `offer`: level 5's
/// sigil, and level 6's curse in the first round (kept all run).
pub(crate) fn challenge_lines(run: &RogueRun, db: &CardDb, data: &RogueData, offer: usize) -> Vec<Div> {
    let line = |icon: &str, color: Hsla, text: String| {
        h_flex()
            .gap_1()
            .items_center()
            .child(cy::ico(icon, 16.0).text_color(color))
            .child(div().min_w_0().font_family(theme::MONO).text_xs().whitespace_nowrap().text_ellipsis().overflow_hidden().child(text))
    };
    let mut out = Vec::new();
    if run.challenge >= rogue::OPPONENT_SIGIL_LEVEL
        && let Some(s) = run.offered(data, offer).and_then(|(_, deck)| rogue::opponent_sigil(db, data, deck))
    {
        out.push(line("auto_awesome", theme::mg(), format!("Holds {} (+{} ATK)", s.name, rogue::opponent_version(s).atk)));
    }
    if let Some(c) = run.path_curses.get(offer).and_then(|c| c.first()).and_then(|id| data.curse(id)) {
        out.push(line("skull", theme::ca(theme::BLOOD, 0.95), format!("{} · kept all run", c.name)));
    }
    out
}

pub(crate) fn path_screen(state: &RogueState, run: &RogueRun, db: &CardDb, data: &RogueData, dirs: &Paths, cx: &mut Context<AppView>) -> Div {
    let rounds = data.rounds();
    let round = data.round(run.round);
    let paths = run.paths(data);
    let cards: Vec<_> = paths
        .iter()
        .enumerate()
        .map(|(i, p)| {
            let (opp, _) = run.offered(data, p.opponent).unwrap_or_else(|| run.foe(data));
            let shown = run.sees(data, i);
            let (flames, word) = if shown { danger(round.tier) } else { (0, "Unknown") };
            let reward = reward_lines(i, p, db, data, dirs, cx);
            let hot = cx.global::<PadNav>().hot_t(&path_key(i));
            let name: AnyElement = if shown {
                // The name lights up (and glows) with the highlight.
                let name = opp.name.clone();
                let color = theme::mix(theme::fg(), theme::cy(), hot);
                let make = move || cy::title(&name, 17.0).whitespace_nowrap().text_ellipsis().overflow_hidden().text_color(color);
                if hot > 0.0 { cy::glow(make, theme::cy().opacity(hot)).into_any_element() } else { make().into_any_element() }
            } else {
                div().font_family(theme::DISPLAY).font_weight(FontWeight::BOLD).text_color(theme::muted()).child(cy::spaced("???", 17.0, 0.4)).into_any_element()
            };
            let pic = if shown && run.sees_decks(data) {
                div().relative().child(portrait(dirs, opp, PATH_W, PORTRAIT_H)).child(deck_badge(i, dirs, cx)).into_any_element()
            } else if shown {
                portrait(dirs, opp, PATH_W, PORTRAIT_H).into_any_element()
            } else {
                mystery_portrait(i, run.reveal_cost(data), dirs, cx).into_any_element()
            };
            let content = v_flex()
                .size_full()
                .child(div().flex_none().border_b_1().border_color(theme::cya(0.4)).child(pic))
                .child(
                    v_flex()
                        .flex_1()
                        .min_h_0()
                        .px(px(14.0))
                        .py(px(14.0))
                        .gap_2()
                        // One height revealed or not, so nothing under it moves.
                        .child(div().h(px(24.0)).flex().items_center().child(name))
                        .child(
                            h_flex()
                                .gap_1()
                                .items_center()
                                .children((0..3).map(|k| cy::ico("local_fire_department", 18.0).text_color(if k < flames { theme::c(0xff8a3d) } else { theme::cya(0.25) })))
                                .child(div().ml_2().font_family(theme::DISPLAY).text_xs().text_color(theme::muted()).child(word.to_uppercase())),
                        )
                        .child(crate::widgets::text::stat("favorite", rgb(theme::LIME).into(), format!("{} LP", run.enemy_lp(data))))
                        .children(if shown { challenge_lines(run, db, data, p.opponent) } else { Vec::new() })
                        .child(div().flex_1())
                        .child(cy::rule())
                        .child(reward_head(p))
                        .child(v_flex().gap_1().children(reward)),
                );
            nav::item(Target::new(path_key(i)).primary_if(i == 0), PATH_W, PATH_H, content, false, cx, move |this, _, cx| choose_path(this, i, cx))
        })
        .collect();
    let info = state.path_info.and_then(|i| Some((i, paths.get(i)?))).and_then(|(i, p)| {
        let s = path_sigil(data, p)?;
        let name = if run.sees(data, i) { run.offered(data, p.opponent).map_or("???".into(), |(o, _)| o.name.clone()) } else { "???".to_string() };
        Some(sigil_modal(i, s, name, state, run, data, dirs, cx))
    });
    let decks = state.deck_view.and_then(|i| {
        let (opp, deck) = run.offered(data, paths.get(i)?.opponent)?;
        Some(deck_modal(i, &opp.name, deck, db, state, dirs, cx))
    });
    let back = div().absolute().top(px(32.0)).right(px(40.0)).child(nav::button(
        Target::new("path-back"),
        Btn::new("path-back").icon("arrow_back").label("Back").small(),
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
                .child(cy::glow(|| cy::title("Choose your opponent", 34.0), theme::cy()))
                // Always there (unseen outside a Shadow Duel), so nothing moves.
                .child(cy::shadow_tag().when(!round.shadow, |d| d.opacity(0.0)))
                .child(div().mt_3().child(round_track(run, data)))
                .child(h_flex().mt_6().gap(px(PATH_GAP)).children(cards))
                .children(state.message.clone().map(|m| div().mt_3().text_sm().text_color(theme::c(theme::RED)).child(m))),
        )
        .child(back)
        .children(info)
        .children(decks)
}

/// Deck Spyglass: a badge on a duelist's portrait that shows their deck.
fn deck_badge(i: usize, dirs: &Paths, cx: &mut Context<AppView>) -> Stateful<Div> {
    let nav = cx.global::<PadNav>();
    h_flex()
        .id(("path-deck", i))
        .absolute()
        .bottom(px(12.0))
        .left_0()
        .right_0()
        .justify_center()
        .child(
            h_flex()
                .gap(px(6.0))
                .items_center()
                .px(px(12.0))
                .py(px(4.0))
                .bg(theme::ca(0x020c12, 0.9))
                .border_1()
                .border_color(theme::cya(0.5))
                .cursor_pointer()
                .hover(|d| d.border_color(theme::cy()))
                .child(div().size(px(20.0)).flex().items_center().justify_center().child(nav::glyph(&dirs.glyphs, nav, PadButton::Y)))
                .child(cy::ico("style", 16.0).text_color(theme::cy()))
                .child(div().font_family(theme::DISPLAY).text_color(theme::fg()).child(cy::spaced("DECK", 12.0, 0.12))),
        )
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |this, _: &MouseDownEvent, _, cx| {
                cx.stop_propagation();
                open_deck_view(this, i);
                cx.notify();
            }),
        )
}

/// Deck Spyglass's view of path `i`'s deck: its Main and Extra Deck, a
/// line per card, over the dimmed screen.
fn deck_modal(i: usize, name: &str, deck: &OpponentDeck, db: &CardDb, state: &RogueState, dirs: &Paths, cx: &mut Context<AppView>) -> Stateful<Div> {
    let nav = cx.global::<PadNav>();
    let close_glyph = nav::glyph(&dirs.glyphs, nav, PadButton::B);
    let close = nav::custom(
        Target::new(DECK_CLOSE).layer(1).primary(),
        true,
        div().id(DECK_CLOSE).size(px(28.0)).flex().items_center().justify_center().cursor_pointer().child(close_glyph),
        cx,
        Some(Box::new(move |this, _, _| close_deck_view(this, i))),
        None,
    );
    let title = deck.name.clone().map_or_else(|| name.to_string(), |d| format!("{name} · {d}"));
    let head = h_flex()
        .gap_2()
        .items_center()
        .child(cy::ico("style", 18.0).text_color(theme::cy()))
        .child(cy::label("Deck"))
        .child(div().min_w_0().font_weight(FontWeight::BOLD).text_color(theme::fg()).whitespace_nowrap().text_ellipsis().overflow_hidden().child(title))
        .child(div().flex_1())
        .child(close);
    let lines = |entries: &[duel_core::rogue::DeckEntry]| {
        entries
            .iter()
            .map(|e| {
                let card = db.get(e.id).map_or(e.name.clone(), |c| c.name.clone());
                h_flex()
                    .gap_2()
                    .text_size(px(13.0))
                    .child(div().w(px(26.0)).flex_none().font_family(theme::MONO).text_color(theme::cy()).child(format!("{}×", e.count)))
                    .child(div().min_w_0().text_color(theme::fg()).whitespace_nowrap().text_ellipsis().overflow_hidden().child(card))
            })
            .collect::<Vec<_>>()
    };
    let column = |label: String, entries: &[duel_core::rogue::DeckEntry]| {
        v_flex().flex_1().min_w_0().gap_1().child(div().pb_1().text_xs().text_color(theme::muted()).child(label)).children(lines(entries))
    };
    let extra: usize = deck.extra.iter().map(|e| e.count as usize).sum();
    let body = h_flex()
        .id("path-deck-list")
        .flex_1()
        .min_h_0()
        .items_start()
        .gap(px(24.0))
        .overflow_y_scroll()
        .track_scroll(&state.info_scroll)
        .child(column(format!("MAIN DECK · {}", deck.size()), &deck.main))
        .when(extra > 0, |d| d.child(column(format!("EXTRA DECK · {extra}"), &deck.extra)));
    let content = v_flex().size_full().px(px(26.0)).py(px(22.0)).gap(px(14.0)).child(head).child(cy::rule()).child(body);
    modal_shell("path-deck-view", DECK_W, DECK_H, 22.0, content, cx, move |this, _, _| close_deck_view(this, i))
}

/// RELIC INFO for path `i`'s boost sigil: its icon, name and what it does,
/// and where it comes from, over the dimmed screen. Its fusions are tiles
/// in the head (counted against the run's sigils); one pointed at (or RB)
/// shows its recipe in place of the text.
#[allow(clippy::too_many_arguments)]
pub(super) fn sigil_modal(i: usize, s: &SigilDef, opponent: String, state: &RogueState, run: &RogueRun, data: &RogueData, dirs: &Paths, cx: &mut Context<AppView>) -> Stateful<Div> {
    let owned: Vec<String> = run.held(data).map(|s| s.id.clone()).collect();
    let focus = fusions::focused(state, s, data);
    let tiles = fusions::tiles(Some("path-sigil-fusion"), s, data, &dirs.sigils, &owned, None, focus.map(|f| f.0), fusions::TILE, false, cx);
    let text = match focus {
        Some((_, f)) => text_box_with("path-sigil-text", fusions::recipe(&dirs.sigils, data, f, &owned, None, run.sigil_text(data, None, f)), theme::muted(), 14.0, &state.info_scroll),
        None => text_box("path-sigil-text", s.text(), rgb(theme::LIME).into(), 14.0, &state.info_scroll),
    };
    let nav = cx.global::<PadNav>();
    let close_glyph = nav::glyph(&dirs.glyphs, nav, PadButton::B);
    // The close target: reachable alone (layer 1), A or B closes.
    let close = nav::custom(
        Target::new(INFO_CLOSE).layer(1).primary(),
        true,
        div().id(INFO_CLOSE).size(px(28.0)).flex().items_center().justify_center().cursor_pointer().child(close_glyph),
        cx,
        Some(Box::new(move |this, _, _| close_path_info(this, i))),
        None,
    );
    let head = h_flex()
        .gap_2()
        .items_center()
        .child(cy::ico("auto_awesome", 18.0).text_color(theme::cy()))
        .child(cy::label(run.called().info))
        .child(div().flex_1())
        .children(tiles.map(|t| t.pt_0().mr(px(14.0))))
        .child(close);
    let body = h_flex()
        .flex_1()
        .min_h_0()
        .gap(px(18.0))
        .items_start()
        .child(
            div()
                .flex_none()
                .size(px(INFO_ICON))
                .flex()
                .items_center()
                .justify_center()
                .border_1()
                .border_color(theme::cya(0.3))
                .bg(theme::cya(0.06))
                .child(sigil_icon(&dirs.sigils, s, INFO_ICON - 28.0)),
        )
        .child(
            v_flex()
                .flex_1()
                .min_w_0()
                .h(px(INFO_ICON))
                .gap(px(6.0))
                .child(cy::bold(18.0).line_height(px(22.0)).text_color(white()).child(s.name.clone()))
                .child(text),
        );
    let source = h_flex()
        .pt(px(10.0))
        .gap_2()
        .items_center()
        .border_t_1()
        .border_dashed()
        .border_color(theme::cya(0.3))
        .text_xs()
        .text_color(theme::muted())
        .child(cy::ico("bolt", 16.0).text_color(rgb(theme::LIME)))
        .child("Shop boost · in the shop after you beat")
        .child(div().font_weight(FontWeight::BOLD).text_color(theme::fg()).child(opponent));
    let content = v_flex().size_full().px(px(26.0)).py(px(22.0)).gap(px(14.0)).child(head).child(body).child(source);
    modal_shell("path-sigil-info", INFO_W, INFO_H, 22.0, content, cx, move |this, _, _| close_path_info(this, i))
}
