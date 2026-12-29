//! What the duel asks: the selection in progress (a banner at the top of
//! the field), a response window (Yes / No, the chain under the event), a
//! window drawn as a modal (see `choices`), "Discard these cards?", and the
//! FULL / NO CHAIN badge. Buttons always go under the question.

use gpui_kit::*;
use crate::scale::px;
use gpui_kit::base::{h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;

use crate::app::AppView;
use crate::battle::{Battle, ChainMode, Face, Look, SelKind, Then, WindowPrompt, split_head};
use crate::gamepad::PadButton;
use crate::scene::HUMAN;
use crate::theme;
use crate::widgets::card_detail;
use crate::widgets::cy::{self, Paint};
use crate::widgets::nav::{self, Target};
use super::DETAIL_W;
use super::ask::{self, Ask, Strip};
use super::choices;

/// Yes / No's width, one above the other.
const STACKED_W: f32 = 200.0;

/// Yes / No's width side by side (a sigil's question).
const YES_NO_W: f32 = 170.0;

/// The response window's width.
const WINDOW_W: f32 = 500.0;
/// A chain row's height, and how many show before the list scrolls.
const LINK_H: f32 = 36.0;
const LINKS_SHOWN: f32 = 3.0;

/// A card's width in the "Discard these cards?" preview.
const PREVIEW_W: f32 = 120.0;

/// "Discard these cards?", once a hand pick has all its cards: the asking
/// card, the cards picked, then No (back to picking) and Yes (the
/// controller starts on it).
pub(super) fn pick_modal(ask: &Ask, cx: &mut Context<AppView>) -> Option<Div> {
    let b = ask.b;
    let (title, cards) = b.pick_confirm()?;
    let head = b.selection_head();
    let n = cards.len();
    // "Discard these cards?" -> "Discard these 2 cards?".
    let question = if n > 1 { title.replace("these cards", &format!("these {n} cards")) } else { title.replace("these cards", "this card") };
    // The answer: the title's verb (Choose, Discard, Tribute).
    let verb = title.split(' ').next().unwrap_or("Choose").to_string();
    let strip = Strip::of(ask, head.as_ref(), split_head("", &question));
    let preview = cards.into_iter().map(|id| {
        let path = ask.card_path(Some(id));
        v_flex()
            .items_center()
            .gap_2()
            .child(
                div()
                    .border_2()
                    .border_color(theme::mg())
                    .shadow(cy::halo(theme::mg().opacity(0.55), 22.0))
                    .children(path.map(|p| card_detail::card_image(p, PREVIEW_W))),
            )
            .child(cy::bold(12.0).text_color(theme::fg()).child(b.card_name(id).to_uppercase()))
    });
    let no = ask::button(ask, "pick-no", "No", false, Some(PadButton::B), Some(180.0), |t| t.layer(2), cx, |this, _, _| {
        if let Some(b) = this.battle_mut() {
            b.cancel();
        }
    });
    let yes = ask::button(ask, "pick-yes", &verb, true, Some(PadButton::A), Some(190.0), |t| t.layer(2).primary(), cx, |this, _, _| {
        if let Some(b) = this.battle_mut() {
            b.finish();
        }
    });
    Some(ask::modal(640.0,
        v_flex()
            .gap(px(14.0))
            .child(ask::modal_head(ask::strip(strip, 62.0, 18.0)))
            .child(h_flex().gap(px(22.0)).justify_center().py_1().children(preview))
            .children(ask::footer(vec![no, yes], false)),
    ))
}

/// An optional choice's question ("Would you like to Set a Spell/Trap
/// card?") before its cards are picked: a modal that holds the controller
/// until it is answered, No and Yes (the controller starts on it).
pub(super) fn optional_modal(ask: &Ask, cx: &mut Context<AppView>) -> Option<Div> {
    let b = ask.b;
    let question = b.optional_ask()?;
    let sel = b.selection.as_ref()?;
    let id = sel.source.and_then(|s| b.duel.card_at(s));
    let name = id.map(|id| b.card_name(id)).unwrap_or_default();
    let strip = Strip::new(ask, id, "Effect", split_head(&name, &question));
    let no = ask::button(ask, "optional-no", "No", false, Some(PadButton::B), Some(180.0), |t| t.layer(2), cx, |this, _, _| {
        if let Some(b) = this.battle_mut() {
            b.answer_optional(false);
        }
    });
    let yes = ask::button(ask, "optional-yes", "Yes", true, Some(PadButton::A), Some(190.0), |t| t.layer(2).primary(), cx, |this, _, _| {
        if let Some(b) = this.battle_mut() {
            b.answer_optional(true);
        }
    });
    Some(ask::modal(560.0, v_flex().gap(px(14.0)).child(ask::modal_head(ask::strip(strip, 62.0, 18.0))).children(ask::footer(vec![no, yes], false))))
}

/// The selection in progress (unless `list_open`: the card list asks it)
/// as a banner, or a response window.
pub(super) fn prompt_layer(ask: &Ask, list_open: bool, scroll: &ScrollHandle, cx: &mut Context<AppView>) -> Option<Div> {
    let b = ask.b;
    if b.selection.is_some() {
        // An optional choice's question: its modal asks instead.
        if b.optional_ask().is_some() {
            return None;
        }
        return (!list_open).then(|| selection_banner(ask, cx)).flatten();
    }
    let wp = b.window_prompt()?;
    match wp.look {
        Look::Buttons => Some(response_window(ask, wp, scroll, cx)),
        Look::Banner => Some(window_banner(ask, wp, cx)),
        _ => Some(choices::choice_modal(ask, wp, scroll, cx)),
    }
}

/// The selection banner: the asking card, the question, the picks
/// counted; Done (once the picks make an action) and Cancel (unless the
/// choice is mandatory) under them.
fn selection_banner(ask: &Ask, cx: &mut Context<AppView>) -> Option<Div> {
    let b = ask.b;
    let sel = b.selection.as_ref()?;
    let head = b.selection_head()?;
    let hand_pick = matches!(sel.kind, SelKind::HandPick { .. });
    let count = head.count;
    let strip = Strip::of(ask, Some(&head), head.head.clone()).count(count);
    let mut buttons = Vec::new();
    // Every Fusion Material picked: the highlight goes to Done and stays on
    // these two, in a layer over the field's.
    let held = b.materials_held();
    if held {
        buttons.push(ask::button(ask, "cancel-sel", "Cancel", false, Some(PadButton::B), Some(180.0), |t| t.layer(1), cx, |this, _, _| {
            if let Some(b) = this.battle_mut() {
                b.cancel();
            }
        }));
    }
    if b.done_in_bar() {
        let good = b.duel.pick_prompt().is_some_and(|(_, good)| good);
        let label = if b.duel.pick_ritual().is_some() {
            "Tribute"
        } else if hand_pick && !good {
            "Discard"
        } else if hand_pick {
            "Choose"
        } else {
            "Done"
        };
        buttons.push(ask::button(ask, "done-sel", label, true, None, Some(150.0), |t| if held { t.layer(1).primary() } else { t }, cx, |this, _, _| {
            if let Some(b) = this.battle_mut() {
                b.done();
            }
        }));
    }
    if !sel.forced {
        // B cancels: the controller's highlight stays on the cards.
        buttons.push(ask::button(ask, "cancel-sel", "Cancel", false, Some(PadButton::B), Some(180.0), |t| t.mouse_only(), cx, |this, _, _| {
            if let Some(b) = this.battle_mut() {
                b.cancel();
            }
        }));
    }
    Some(ask::banner(ask, ask::strip(strip, 52.0, 16.0), buttons))
}

/// A window answered on the field or in the hand (Ultimate Offering's
/// extra summon): a banner, its text options as buttons under it.
fn window_banner(ask: &Ask, wp: WindowPrompt, cx: &mut Context<AppView>) -> Div {
    let name = wp.source.map(|id| ask.b.card_name(id)).unwrap_or_default();
    let strip = Strip::new(ask, wp.source, wp.what, wp.head(&name));
    let buttons = option_buttons(ask, &wp, |f| *f == Face::Text, false, cx);
    ask::banner(ask, ask::strip(strip, 52.0, 16.0), buttons)
}

/// `wp`'s options whose faces pass `keep`, as buttons for under a prompt:
/// the default one primary with the A glyph.
pub(super) fn option_buttons(
    ask: &Ask,
    wp: &WindowPrompt,
    keep: impl Fn(&Face) -> bool,
    glyph_default: bool,
    cx: &mut Context<AppView>,
) -> Vec<Div> {
    wp.options
        .iter()
        .zip(&wp.faces)
        .enumerate()
        .filter(|(_, (_, f))| keep(f))
        .map(|(i, ((label, then), _))| {
            let then = then.clone();
            let default = i == wp.focus;
            let glyph = (default && glyph_default).then_some(PadButton::A);
            ask::button(ask, ("resp", i), label.clone(), default, glyph, Some(170.0), |t| t.layer(1).primary_if(default), cx, move |this, _, _| {
                if let Some(b) = this.battle_mut() {
                    b.run(then.clone());
                }
            })
        })
        .collect()
}

/// The response window at the top of the field: what happened (or the
/// asking card), the chain (its links newest first, scrolling past
/// three), the question and the answers.
fn response_window(ask: &Ask, wp: WindowPrompt, scroll: &ScrollHandle, cx: &mut Context<AppView>) -> Div {
    let b = ask.b;
    let (event, question) = wp.event_and_question();
    let (event, question) = (event.map(str::to_string), question.to_string());
    let line = |text: String| div().font_family(theme::MONO).text_size(px(14.0)).text_color(theme::muted()).text_center().child(text);
    let ask_line = |text: String| {
        div().font_family(theme::DISPLAY).font_weight(FontWeight::BOLD).text_size(px(16.0)).text_color(theme::fg()).text_center().child(text)
    };
    // With the asking card known: its strip, the question in it. Else
    // what happened, the chain, then the question.
    let (top, question_line) = match wp.source {
        Some(id) => {
            let head = split_head(&b.card_name(id), &question);
            (Some(ask::strip(Strip::new(ask, Some(id), wp.what, head), 46.0, 16.0)), None)
        }
        None => (event.map(line), Some(ask_line(question))),
    };
    let chain = (!wp.chain.is_empty()).then(|| chain_box(ask, &wp, scroll, cx));

    let many = wp.options.len() > 8;
    let (focus, stacked) = (wp.focus, wp.stacked);
    // Yes / No side by side (a sigil's question): the default highlighted
    // all the same.
    let no = wp.no_index();
    let yes_no = !stacked && no.is_some();
    let rows: Vec<Div> = wp
        .options
        .iter()
        .enumerate()
        .map(|(i, (label, then))| {
            let then = then.clone();
            let pass = matches!(
                then,
                Then::Apply(duel_core::Action::Pass | duel_core::Action::NextPhase | duel_core::Action::EndTurn)
            );
            // Yes / No: the default (Yes) is drawn highlighted, as A runs
            // it, No with B; the glyphs at the edge, the labels centred.
            let primary = if stacked || yes_no { i == focus } else { !pass };
            let glyph = if (stacked || yes_no) && i == focus {
                Some(PadButton::A)
            } else if no == Some(i) {
                Some(PadButton::B)
            } else {
                None
            };
            let width = if stacked { Some(STACKED_W) } else if yes_no { Some(YES_NO_W) } else { None };
            ask::button(ask, ("resp", i), label.clone(), primary, glyph, width, |t| t.layer(1).primary_if(i == focus), cx, move |this, _, _| {
                if let Some(b) = this.battle_mut() {
                    b.run(then.clone());
                }
            })
        })
        .collect();
    let answers = if stacked {
        v_flex().items_center().gap(px(6.0)).children(rows)
    } else {
        let row = h_flex().id("resp-list").gap(px(if yes_no { 12.0 } else { 8.0 })).justify_center().flex_wrap();
        let row = if many { row.max_h(px(260.0)).overflow_y_scroll() } else { row };
        div().child(row.children(rows))
    };
    h_flex()
        .absolute()
        .top(px(74.0))
        .left(px(DETAIL_W + 10.0))
        .right(px(ask.top_right()))
        .justify_center()
        .child(
            v_flex()
                .relative()
                .w(px(WINDOW_W))
                .max_w_full()
                .px(px(20.0))
                .pt(px(14.0))
                .pb(px(16.0))
                .gap(px(10.0))
                .occlude()
                .shadow(cy::halo(hsla(0.0, 0.0, 0.0, 0.6), 30.0))
                .child(cy::plate(12.0, Paint::panel()))
                .children(top)
                .children(chain)
                .children(question_line)
                .child(answers),
        )
}

/// The chain so far: a header, then a row per link, newest (resolving
/// first) on top in magenta, each with its card's art, name and who
/// activated it. Past three rows it scrolls; the rows can be highlighted
/// (the card panel shows the card).
fn chain_box(ask: &Ask, wp: &WindowPrompt, scroll: &ScrollHandle, cx: &mut Context<AppView>) -> Div {
    let b = ask.b;
    let n = wp.chain.len();
    let links: Vec<_> = wp.chain.iter().cloned().enumerate().rev().collect();
    let rows = links.into_iter().map(|(i, link)| {
        let newest = i + 1 == n;
        let mine = link.player == HUMAN;
        let who = if mine { "You".to_string() } else { b.opponent_name.clone() };
        let id = link.card;
        let row = h_flex()
            .id(("chain-link", i))
            .relative()
            .flex_none()
            .h(px(LINK_H))
            .pr(px(10.0))
            .gap(px(10.0))
            .items_center()
            .bg(if newest { theme::mg().opacity(0.22) } else { theme::ca(0x041c28, 0.7) })
            .when(newest, |d| d.border_l_2().border_color(theme::mg()))
            .when(!newest, |d| d.opacity(0.8))
            .child(
                div()
                    .w(px(26.0))
                    .flex_none()
                    .flex()
                    .justify_center()
                    .child(cy::num((i + 1).to_string(), 16.0).text_color(if newest { theme::mg() } else { theme::cy() })),
            )
            .child(ask::thumb(ask, Some(id), 30.0))
            .child(div().flex_1().min_w_0().truncate().font_family(theme::MONO).text_size(px(14.0)).text_color(theme::fg()).child(b.card_name(id)))
            .children(b.sigil_badge(id).map(|s| {
                let (icon, label, color) = if s.curse { ("skull", "CURSE", theme::c(theme::BLOOD)) } else { ("auto_awesome", b.called().upper, theme::cy()) };
                h_flex().flex_none().gap(px(3.0)).items_center().text_color(color).child(cy::ico(icon, 14.0)).child(cy::spaced(label, 10.0, 0.12))
            }))
            .child(if mine {
                cy::tag(&who, theme::cy(), theme::c(theme::ON_LIT))
            } else {
                cy::tag(&who, theme::mg(), white())
            });
        let target = Target::new(("chain-link", i)).layer(1).scroll(scroll).on_focus(move |this, _, _| {
            if let Some(b) = this.battle_mut() {
                b.detail = Some(id);
                b.detail_at = None;
            }
        });
        nav::tile(target, row, cx, None)
    });
    let header = h_flex()
        .justify_between()
        .items_baseline()
        .child(
            div()
                .font_family(theme::DISPLAY)
                .font_weight(FontWeight::BOLD)
                .text_color(theme::cy())
                .child(cy::spaced(&format!("CHAIN · {n} LINK{}", if n == 1 { "" } else { "S" }), 11.0, 0.2)),
        )
        .child(div().font_family(theme::MONO).text_color(theme::muted()).child(cy::spaced("RESOLVES TOP FIRST", 11.0, 0.1)));
    let shown = LINKS_SHOWN.min(n as f32);
    v_flex()
        .gap(px(6.0))
        .px(px(10.0))
        .pt(px(8.0))
        .pb(px(10.0))
        .bg(theme::ca(0x000a10, 0.55))
        .border_1()
        .border_color(theme::cya(0.2))
        .child(header)
        .child(
            div()
                .relative()
                .child(
                    v_flex()
                        .id("chain-list")
                        .gap(px(4.0))
                        .h(px(shown * LINK_H + (shown - 1.0).max(0.0) * 4.0))
                        .overflow_y_scroll()
                        .track_scroll(scroll)
                        .pr(px(if n as f32 > LINKS_SHOWN { 10.0 } else { 0.0 }))
                        .children(rows),
                )
                .children(card_detail::scrollbar(scroll)),
        )
}

/// FULL CHAIN / NO CHAIN while A / B is held: under the duel track, as
/// wide as it.
pub(super) fn chain_badge(b: &Battle, w: f32) -> Option<Div> {
    let track = crate::scene::hud::track_rect(w);
    b.chain_mode.map(|m| {
        let (text, color) = match m {
            ChainMode::Full => ("FULL CHAIN // stopping at every chance to respond", rgb(theme::LIME)),
            ChainMode::Skip => ("NO CHAIN // not responding", rgb(theme::RED)),
        };
        h_flex().absolute().top(px(track[3] + 6.0)).left(px(track[0])).w(px(track[2] - track[0])).justify_center().child(
            div()
                .w_full()
                .flex()
                .justify_center()
                .px_3()
                .py_1()
                .bg(theme::ca(theme::BG, 0.9))
                .border_1()
                .border_color(color)
                .text_sm()
                .text_color(color)
                .child(text),
        )
    })
}

