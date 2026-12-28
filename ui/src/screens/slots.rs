//! A mode's save slots, and how a new save starts.

use duel_core::rogue::RogueData;
use duel_core::save::{SLOTS, SaveSummary, SlotInfo};
use duel_core::{Mode, StartKind};
use gpui_kit::*;
use crate::scale::px;
use gpui_kit::base::{h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;

use crate::app::{AppView, Screen};
use crate::paths::Paths;
use crate::screens;
use crate::theme::{self, MENU_LEFT};
use crate::util::grouped;
use crate::widgets::cy::{self, Btn};
use crate::widgets::nav::{self, Target};
use crate::widgets::text::{menu_screen, screen_title, stat_fixed};
use crate::files::img;

/// A save slot entry, and a start option, as list items.
const SLOT_W: f32 = 532.0;

const SLOT_H: f32 = 228.0;

pub(crate) fn slot_key(slot: usize) -> ElementId {
    ("slot", slot).into()
}

/// The run's duelist panel's width.
const DUELIST_W: f32 = 168.0;
/// Sigils shown before the rest fold into a +N.
const SIGIL_FAN: usize = 8;
/// A fanned sigil token's size, and how much each covers the one before.
const SIGIL_TOKEN: f32 = 34.0;
const SIGIL_OVERLAP: f32 = 10.0;

/// A slot's number beside its body, padded.
fn padded(number: Div, body: impl IntoElement) -> Div {
    h_flex().size_full().p_5().gap_5().items_start().child(number).child(div().flex_1().h_full().child(body))
}

/// A Rogue run's slot: the duelist it is played as (portrait, slot number,
/// name), then the round, a Shadow Duel tag, coins and sigils. Not the next
/// opponent: one of five is picked at random, so naming it would give it
/// away. `hot`: how highlighted the slot is (0..1; the portrait brightens).
fn rogue_slot(slot: usize, s: &SaveSummary, data: Option<&RogueData>, rounds: u32, hot: f32, paths: &Paths) -> Div {
    let Some(r) = &s.rogue else { return div() };
    let next = (r.round + 1).min(rounds);
    let shadow = !r.over && data.is_some_and(|d| d.rounds.get(r.round as usize).is_some_and(|x| x.shadow));
    let who = data.zip(r.character.as_deref()).and_then(|(d, id)| d.character(id));
    let portrait = who.and_then(|c| paths.character(c));
    // Rounded to stay inside the plate's cut corner.
    let corner = px(24.0);
    let duelist = div()
        .relative()
        .flex_none()
        .w(px(DUELIST_W))
        .h_full()
        .overflow_hidden()
        .rounded_tl(corner)
        .border_r_1()
        .border_color(if hot > 0.5 { theme::cy() } else { theme::cya(0.38) })
        .bg(linear_gradient(180.0, linear_color_stop(theme::cya(0.18), 0.0), linear_color_stop(theme::ca(theme::DEEP, 0.6), 1.0)))
        .children(portrait.map(|p| {
            img(p).absolute().top_0().left_0().w(px(DUELIST_W)).h_full().rounded_tl(corner).object_fit(ObjectFit::Cover).opacity(0.7 + 0.3 * hot)
        }))
        .child(
            div()
                .absolute()
                .top(px(8.0))
                .right(px(12.0))
                .child(cy::num(format!("{:02}", slot + 1), 30.0).text_color(if hot > 0.5 { theme::cy() } else { theme::cya(0.8) })),
        )
        .children(who.map(|c| {
            div()
                .absolute()
                .left_0()
                .right_0()
                .bottom_0()
                .px_3()
                .pt(px(26.0))
                .pb(px(10.0))
                .bg(linear_gradient(180.0, linear_color_stop(transparent_black(), 0.0), linear_color_stop(theme::ca(0x02070d, 0.95), 0.6)))
                .child(cy::spaced(&c.name.to_uppercase(), if c.name.len() > 12 { 10.5 } else { 12.0 }, if c.name.len() > 12 { 0.06 } else { 0.14 }).font_family(theme::DISPLAY).font_weight(FontWeight::BOLD))
        }));
    let round = h_flex()
        .gap_2()
        .items_end()
        .child(div().font_family(theme::DISPLAY).text_size(px(13.0)).text_color(theme::muted()).child("ROUND"))
        .child(cy::num(next.to_string(), 30.0))
        .child(div().font_family(theme::DISPLAY).text_size(px(14.0)).text_color(theme::muted()).child(format!("/{rounds}")));
    let pips = h_flex().gap(px(3.0)).children((0..rounds).map(|i| {
        let c = if i < r.round { theme::cy() } else if i == r.round && !r.over { theme::mg() } else { theme::cya(0.18) };
        div().w(px(18.0)).h(px(6.0)).bg(c)
    }));
    // A finished run says how it ended where a Shadow Duel would show.
    let tag = if shadow {
        Some(cy::shadow_tag())
    } else if r.over {
        Some(cy::tag(r.stage, theme::cya(0.14), theme::cy()))
    } else {
        None
    };
    // Coins in a mono face, room for five digits (99,999), so the sigils
    // start at the same place in every slot.
    let coins = h_flex()
        .flex_none()
        .gap_1()
        .items_center()
        .text_color(theme::c(theme::GOLD))
        .child(cy::ico("monetization_on", 18.0))
        .child(div().w(px(70.0)).whitespace_nowrap().font_family(theme::MONO).text_size(px(20.0)).child(grouped(s.coins)));
    let main = v_flex()
        .flex_1()
        .min_w_0()
        .h_full()
        .py(px(22.0))
        .gap_3()
        .child(round)
        .child(pips)
        .children(tag.map(|t| h_flex().child(t)))
        .child(div().flex_1())
        .child(h_flex().gap_5().items_center().child(coins).children(data.map(|d| sigil_fan(&r.sigil_ids, d, &paths.sigils))));
    h_flex().size_full().pr_6().gap_5().child(duelist).child(main)
}

/// The run's sigils as round tokens overlapping like a hand of cards: up to
/// [`SIGIL_FAN`], else one fewer and a +N. Cursed ones (ringed red) lead, so
/// the +N never hides one.
fn sigil_fan(ids: &[String], data: &RogueData, dir: &std::path::Path) -> Div {
    let mut sigils: Vec<_> = ids.iter().filter_map(|id| data.sigil(id)).collect();
    sigils.sort_by_key(|s| !s.cursed);
    let shown = if sigils.len() > SIGIL_FAN { SIGIL_FAN - 1 } else { sigils.len() };
    let more = sigils.len() - shown;
    let token = |i: usize| div().flex_none().size(px(SIGIL_TOKEN)).rounded_full().when(i > 0, |d| d.ml(px(-SIGIL_OVERLAP)));
    h_flex()
        .items_center()
        .children(sigils[..shown].iter().enumerate().map(|(i, sg)| {
            token(i)
                .flex()
                .items_center()
                .justify_center()
                .bg(theme::c(theme::DEEP))
                .border_1()
                .border_color(if sg.cursed { theme::c(theme::BLOOD) } else { theme::cya(0.45) })
                .child(screens::rogue::sigil_icon(dir, sg, SIGIL_TOKEN - 2.0).rounded_full())
        }))
        .when(more > 0, |d| {
            d.child(
                token(0)
                    .ml(px(4.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .bg(theme::cya(0.1))
                    .border_1()
                    .border_color(theme::cya(0.38))
                    .text_color(theme::cy())
                    .child(cy::bold(13.0).child(format!("+{more}"))),
            )
        })
}

/// The delete prompt's line: a run's duelist, round, sigils and coins.
/// The Delete Slot box: one size for every save's text.
const DELETE_W: f32 = 460.0;
const DELETE_H: f32 = 340.0;

fn delete_text(mode: Mode, info: &SlotInfo, data: Option<&RogueData>) -> String {
    let SlotInfo::Used(s) = info else { return "The save in this slot will be gone for good.".to_string() };
    let Some(r) = &s.rogue else { return "The save in this slot will be gone for good.".to_string() };
    let who = data.zip(r.character.as_deref()).and_then(|(d, id)| d.character(id)).map(|c| format!("{} · ", c.name)).unwrap_or_default();
    let sigils = format!("{} {}", r.sigils, if r.sigils == 1 { mode.called().one } else { mode.called().many });
    format!("{who}Round {} · {sigils} · {} coins. This run is gone for good.", r.round + 1, grouped(s.coins))
}

impl AppView {
    pub(crate) fn render_slots(&self, mode: Mode, confirm: Option<usize>, error: Option<&String>, cx: &mut Context<Self>) -> Div {
        let slots = self.store.list(mode);
        let data = self.data_for(mode).ok();
        let data = data.as_deref();
        let rounds = data.map_or(9, |d| d.rounds());
        let items: Vec<Stateful<Div>> = (0..SLOTS)
            .map(|slot| {
                let info = &slots[slot];
                let used = matches!(info, SlotInfo::Used(_));
                let number = cy::num(format!("{:02}", slot + 1), 52.0).text_color(if used { theme::cy() } else { theme::cya(0.35) });
                let content: AnyElement = match info {
                    // A Rogue run: its duelist on the left, the run beside them.
                    SlotInfo::Used(s) if s.rogue.is_some() => {
                        let hot = cx.global::<nav::PadNav>().hot_t(&slot_key(slot));
                        rogue_slot(slot, s, data, rounds, hot, &self.paths).into_any_element()
                    }
                    SlotInfo::Used(s) => {
                        // Story: the record, big, and the win rate.
                        let played = s.wins + s.losses;
                        let rate = (s.wins * 100).checked_div(played).map_or_else(|| "No duels yet".to_string(), |p| format!("{p}% won"));
                        let col = v_flex()
                            .gap_2()
                            .child(
                                h_flex()
                                    .gap_2()
                                    .items_end()
                                    .child(cy::num(s.wins.to_string(), 30.0))
                                    .child(div().font_family(theme::DISPLAY).text_size(px(13.0)).text_color(theme::muted()).child("WINS"))
                                    .child(div().w(px(8.0)))
                                    .child(cy::num(s.losses.to_string(), 30.0).text_color(theme::muted()))
                                    .child(div().font_family(theme::DISPLAY).text_size(px(13.0)).text_color(theme::muted()).child("LOSSES")),
                            )
                            .child(div().text_sm().text_color(theme::muted()).child(rate.to_uppercase()))
                            .child(
                                h_flex()
                                    .mt_2()
                                    .gap_4()
                                    .child(stat_fixed("monetization_on", theme::c(theme::GOLD), s.coins.to_string(), 5))
                                    .child(stat_fixed("style", theme::cy(), s.deck_size.to_string(), 3))
                                    .child(stat_fixed("inventory_2", theme::cy(), s.owned.to_string(), 4)),
                            );
                        padded(number, col).into_any_element()
                    }
                    SlotInfo::Broken(e) => padded(number, div().text_sm().text_color(theme::c(theme::RED)).child(format!("Unreadable save: {e}"))).into_any_element(),
                    // The number sits in the corner, out of the flow, so "New
                    // run" centres on the whole slot.
                    SlotInfo::Empty => div()
                        .relative()
                        .size_full()
                        .child(div().absolute().top(px(20.0)).left(px(20.0)).child(number))
                        .child(
                            v_flex()
                                .size_full()
                                .items_center()
                                .justify_center()
                                .gap_1()
                                .text_color(theme::cy())
                                .child(cy::ico("add_circle", 26.0))
                                .child(cy::bold(17.0).child(if mode.is_run() { "NEW RUN" } else { "NEW GAME" }))
                                .child(div().text_xs().text_color(theme::muted()).child("EMPTY SLOT")),
                        )
                        .into_any_element(),
                };
                let delete = used.then(|| {
                    div()
                        .id(("trash", slot))
                        .absolute()
                        .top_3()
                        .right_3()
                        .size(px(34.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .border_1()
                        .border_color(theme::ca(theme::RED, 0.4))
                        .text_color(theme::c(theme::RED))
                        .cursor_pointer()
                        .hover(|s| s.bg(theme::ca(theme::RED, 0.3)))
                        .child(cy::ico("delete", 20.0))
                        .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                            cx.stop_propagation();
                            this.screen = Screen::Slots { mode, confirm_delete: Some(slot), error: None };
                            cx.notify();
                        }))
                });
                let content = div().relative().size_full().child(content).children(delete);
                nav::item(
                    Target::new(slot_key(slot)).primary_if(slot == 0),
                    SLOT_W,
                    SLOT_H,
                    content,
                    false,
                    cx,
                    move |this, _, cx| this.open_slot(mode, slot, cx),
                )
            })
            .collect();
        let modal = confirm.map(|slot| {
            nav::modal_centred(
                format!("Delete Slot {}?", slot + 1),
                delete_text(mode, &slots[slot], data),
                vec![
                    nav::menu_item(Target::new("delete-yes").layer(1), "Delete", false, cx, move |this, _, cx| {
                        this.delete_slot(mode, slot, cx)
                    }),
                    nav::menu_item(Target::new("delete-no").layer(1).priority(2), "Cancel", false, cx, move |this, _, _| {
                        this.screen = Screen::Slots { mode, confirm_delete: None, error: None };
                    }),
                ],
                DELETE_W,
                DELETE_H,
            )
        });
        let mut items = items.into_iter();
        let mut rows = v_flex().gap(px(22.0));
        for _ in 0..SLOTS.div_ceil(2) {
            rows = rows.child(h_flex().gap(px(22.0)).children(items.next()).children(items.next()));
        }
        div()
            .size_full()
            .relative()
            .child(
                // Centred across the window, the title over the grid's left edge.
                v_flex().size_full().pt(px(64.0)).px(px(MENU_LEFT)).items_center().child(
                    v_flex()
                        .gap_6()
                        .items_start()
                        .child(screen_title(crate::screens::title::mode_icon(mode), mode.name(), "Choose a save"))
                        .child(rows)
                        .children(error.map(|e| div().text_color(theme::c(theme::RED)).child(e.clone())))
                        .child(nav::button(Target::new("slots-back"), Btn::new("slots-back").icon("arrow_back").label("Back"), false, cx, |this, _, _| {
                            this.screen = Screen::Title { error: None };
                        })),
                ),
            )
            .children(modal)
    }

    pub(crate) fn render_new_save(&self, mode: Mode, slot: usize, start: StartKind, cx: &mut Context<Self>) -> Div {
        const OPT_W: f32 = 600.0;
        const OPT_H: f32 = 96.0;
        let option = |kind: StartKind, icon: &'static str, title: &str, text: String, cx: &mut Context<Self>| {
            let chosen = kind == start;
            let content = h_flex()
                .size_full()
                .px_5()
                .gap_4()
                .items_center()
                .child(
                    div()
                        .flex_none()
                        .size(px(44.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .border_1()
                        .border_color(if chosen { theme::mg() } else { theme::cya(0.4) })
                        .bg(theme::ca(theme::DEEP, 0.8))
                        .child(cy::ico(icon, 26.0).text_color(if chosen { theme::mg() } else { theme::cy() })),
                )
                .child(
                    v_flex()
                        .flex_1()
                        .min_w_0()
                        .gap_1()
                        .child(cy::title(title, 18.0))
                        .child(div().text_sm().text_color(theme::muted()).child(text)),
                )
                .child(
                    div()
                        .flex_none()
                        .size(px(24.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .border_1()
                        .border_color(if chosen { theme::mg() } else { theme::muted() })
                        .when(chosen, |d| d.bg(theme::mg()).child(cy::ico("check", 18.0).text_color(theme::c(theme::ON_LIT)))),
                );
            nav::item(
                Target::new(("start-kind", kind as usize)).primary_if(chosen),
                OPT_W,
                OPT_H,
                content,
                false,
                cx,
                move |this, _, _| this.screen = Screen::NewSave { mode, slot, start: kind, starter: 0 },
            )
        };
        let starter = option(
            StartKind::Starter,
            "style",
            "Starter deck",
            format!("A random 40-card Vol. 1 deck, ready to duel, and {} coins.", StartKind::Starter.coins()),
            cx,
        );
        let scratch = option(
            StartKind::Scratch,
            "inventory_2",
            "From scratch",
            format!("No cards. {} coins to buy packs and build your own 40-card deck.", StartKind::Scratch.coins()),
            cx,
        );
        menu_screen()
            .child(screen_title("add_circle", "New game", format!("{} · Slot {}", mode.name(), slot + 1)))
            .child(div().mt_2().child(cy::kicker("How do you want to start?")))
            .child(v_flex().mt_2().gap_3().child(starter).child(scratch))
            .child(
                h_flex()
                    .mt_4()
                    .gap_3()
                    .child(nav::button(
                        Target::new("new-start"),
                        Btn::new("new-start").primary().icon("play_arrow").label("Start"),
                        false,
                        cx,
                        move |this, _, cx| this.create_save(mode, slot, start, cx),
                    ))
                    .child(nav::button(
                        Target::new("new-back"),
                        Btn::new("new-back").icon("arrow_back").label("Back"),
                        false,
                        cx,
                        move |this, _, cx| this.show_slots(mode, cx),
                    )),
            )
    }
}
