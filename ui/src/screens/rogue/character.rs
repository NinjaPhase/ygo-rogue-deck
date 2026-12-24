//! A new run's first screen: choose a duelist (the grid, left) and see
//! their kit (right): the loadout's starting packs, staple cards and
//! starting relic, and the Challenge level (LB / RB). X (or a click on its
//! tab) shows the other loadout; Loadout II is locked until a run is won as
//! them at Challenge Lv. 2, but can still be looked at.

use duel_core::rogue::{CHALLENGE_LEVELS, CHALLENGE_TOP, CharacterDef, Profile, RogueData, challenge_modifiers};
use duel_core::CardDb;
use gpui_kit::*;
use crate::scale::px;
use gpui_kit::base::{h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;

use crate::app::AppView;
use crate::paths::{card_path, Paths};
use crate::theme;
use crate::gamepad::PadButton;
use crate::widgets::card_detail::{card_image, text_box, text_box_with};
use crate::widgets::tilted::tilted;
use crate::widgets::cy::{self, Btn};
use crate::widgets::nav::{self, PadNav, Target};
use super::actions::{choose_character, focus_duelist, step_challenge};
use super::sigils::sigil_icon;
use super::{fusions, RogueState};
use crate::files::{Files, img};

/// Duelists per grid row, and a tile's size.
const COLS: usize = 6;
const TILE_W: f32 = 56.0;
const TILE_H: f32 = 72.0;
const TILE_GAP: f32 = 8.0;
/// The grid's height (rows past it scroll).
const GRID_H: f32 = 6.0 * (TILE_H + TILE_GAP);
/// The pack fan (the mockup's .pack-fan / .pf-pack).
const PACK_W: f32 = 64.0;
const PACK_H: f32 = 116.0;
const FAN_W: f32 = 210.0;
const FAN_H: f32 = 126.0;
const FAN_STEP: f32 = 40.0;
const FAN_DEG: f32 = 7.0;
const STAPLE_W: f32 = 62.0;
/// The relic's square, as tall as its name and text box.
const RELIC_SIDE: f32 = 93.0;
const AMBER: u32 = 0xff9a3c;

/// The Start run button's key.
pub(crate) const START_RUN: &str = "start-run";

/// The grid key of duelist `i`.
pub(crate) fn tile_key(i: usize) -> ElementId {
    ElementId::from(("duelist", i))
}

pub(crate) fn character_screen(state: &RogueState, profile: &Profile, db: &CardDb, data: &RogueData, dirs: &Paths, cx: &mut Context<AppView>) -> Div {
    let all = &data.characters;
    let pick = state.duelist.min(all.len().saturating_sub(1));
    let Some(who) = all.get(pick) else { return div() };
    let open = all.iter().filter(|c| c.open(profile)).count();
    let soon = all.iter().filter(|c| !c.playable()).count();
    let building = all.iter().filter(|c| c.under_construction()).count();
    let header = h_flex()
        .w_full()
        .items_end()
        .gap_4()
        .child(cy::title("Choose a duelist", 38.0))
        .child(div().pb_1().child(cy::kicker(format!(
            "New run · {open} of {} unlocked · {building} under construction · {} coming soon",
            all.len(),
            soon - building
        ))))
        .child(div().flex_1())
        // As B from the duelists: back to the saves (the run waits here).
        .child(nav::button(Target::new("duelist-back"), Btn::new("duelist-back").icon("arrow_back").label("Back").small(), false, cx, |this, _, cx| {
            let _ = this.write_save();
            this.show_slots(this.save.as_ref().map_or(duel_core::Mode::Rogue, |s| s.mode), cx);
        }));

    let tiles = all.iter().enumerate().map(|(i, c)| duelist_tile(i, c, c.open(profile), i == pick, state, dirs, cx));
    let grid = div()
        .id("duelist-grid")
        .h(px(GRID_H))
        .w(px(COLS as f32 * (TILE_W + TILE_GAP) + 4.0))
        .overflow_y_scroll()
        .track_scroll(&state.duelist_scroll)
        .child(
            h_flex()
                .flex_wrap()
                .gap(px(TILE_GAP))
                .p(px(3.0))
                .w(px(COLS as f32 * (TILE_W + TILE_GAP)))
                .children(tiles),
        );
    let status = if who.open(profile) {
        h_flex().gap_1().items_center().text_color(rgb(theme::LIME)).child(cy::ico("check", 14.0)).child(cy::spaced("UNLOCKED", 11.0, 0.14))
    } else if who.playable() {
        // In the game, but its unlock rule isn't met yet.
        h_flex()
            .gap_1()
            .items_center()
            .text_color(rgb(theme::RED))
            .child(cy::ico("lock", 14.0))
            .child(cy::spaced("LOCKED", 11.0, 0.14))
    } else if who.under_construction() {
        // In the data, but their cards or relic don't work yet.
        under_construction(14.0, 11.0)
    } else {
        h_flex().gap_1().items_center().text_color(theme::muted()).child(cy::ico("hourglass_top", 14.0)).child(cy::spaced("COMING SOON", 11.0, 0.14))
    };
    let name_bar = h_flex()
        .w_full()
        .h(px(42.0))
        .px_4()
        .items_center()
        .justify_between()
        .gap_3()
        .border_l_2()
        .border_color(theme::cy())
        .bg(theme::cya(0.07))
        .child(cy::bold(18.0).child(who.name.to_uppercase()))
        .child(status);
    let left = v_flex().relative().flex_none().gap_3().child(grid).child(name_bar);

    let unlocked = profile.unlocked(&who.id);
    let pick = ChallengePick { level: state.challenge.unwrap_or(unlocked).min(unlocked), unlocked, beaten: profile.highest(&who.id) };
    let kit = kit_panel(who, state, profile, pick, db, data, dirs, cx);
    let start_disabled = !who.open(profile) || !who.loadout_open(state.loadout, profile);
    let id = who.id.clone();
    let start = nav::button(
        Target::new(START_RUN).primary_if(!start_disabled),
        Btn::new("start-run-btn").label("Start run").icon("flag").primary(),
        start_disabled,
        cx,
        move |this, window, cx| choose_character(this, &id, window, cx),
    );

    v_flex()
        .flex_1()
        .min_h_0()
        .w_full()
        .px(px(40.0))
        .pt(px(28.0))
        .gap_5()
        .child(header)
        .child(h_flex().w_full().gap_6().items_start().child(left).child(kit))
        .child(h_flex().w_full().justify_end().child(start))
}

/// Duelist `i`'s tile; `open`: a run can start as them now.
fn duelist_tile(i: usize, c: &CharacterDef, open: bool, picked: bool, state: &RogueState, dirs: &Paths, cx: &mut Context<AppView>) -> Stateful<Div> {
    let path = dirs.duelists.join(&c.portrait);
    let pic = if path.file_on_disk() {
        img(path)
            .absolute()
            .top_0()
            .left_0()
            .w(px(TILE_W))
            .h(px(TILE_W * 1.4))
            .object_fit(ObjectFit::Cover)
            .grayscale(!open)
            .opacity(if open { 1.0 } else { 0.4 })
            .into_any_element()
    } else {
        div().size_full().flex().items_center().justify_center().text_color(theme::muted()).child(cy::bold(16.0).child(initials(&c.name))).into_any_element()
    };
    let el = div()
        .id(tile_key(i))
        .relative()
        .flex_none()
        .w(px(TILE_W))
        .h(px(TILE_H))
        .overflow_hidden()
        .border_1()
        .border_color(if picked { theme::cy() } else { theme::cya(0.22) })
        .bg(theme::cya(0.05))
        .cursor_pointer()
        .child(pic)
        .when(!open, |d| {
            let (icon, color) = if c.under_construction() { ("science", rgb(AMBER).into()) } else { ("lock", theme::cya(0.7)) };
            d.child(div().absolute().inset_0().flex().items_center().justify_center().text_color(color).child(cy::ico(icon, 18.0)))
        });
    let target = Target::new(tile_key(i)).group("duelists").scroll(&state.duelist_scroll).primary_if(picked).on_focus(move |this, _, _| focus_duelist(this, i));
    // Picking an unlocked duelist (A): on to Start run; B comes back.
    nav::tile(
        target,
        el,
        cx,
        Some(Box::new(move |this, _, _| {
            focus_duelist(this, i);
            if open {
                this.pending_focus = Some(ElementId::from(START_RUN));
            }
        })),
    )
}

fn initials(name: &str) -> String {
    name.split_whitespace().filter(|w| w.starts_with(char::is_uppercase)).filter_map(|w| w.chars().next()).take(2).collect()
}

/// A section's heading inside the kit panel.
fn head(icon: &str, text: &str) -> Div {
    cy::section_head(icon, text)
}

#[allow(clippy::too_many_arguments)]
fn kit_panel(who: &CharacterDef, state: &RogueState, profile: &Profile, pick: ChallengePick, db: &CardDb, data: &RogueData, dirs: &Paths, cx: &mut Context<AppView>) -> Div {
    let shown = state.loadout.min(who.loadouts.len().saturating_sub(1));
    let loadout = who.loadout(shown);
    let tab = |i: usize, name: &str, sub: AnyElement, on: bool| {
        v_flex()
            .id(("loadout-tab", i))
            .cursor_pointer()
            .on_click(cx.listener(move |this, _, _, cx| {
                super::actions::pick_loadout(this, i);
                cx.notify();
            }))
            .w(px(190.0))
            .h(px(44.0))
            .px_3()
            .justify_center()
            .border_1()
            .border_color(if on { theme::cy() } else { theme::cya(0.2) })
            .bg(if on { theme::cya(0.12) } else { transparent_black() })
            .when(!on, |d| d.opacity(0.6))
            .child(cy::bold(14.0).child(name.to_uppercase()))
            .child(sub)
    };
    let lock = || h_flex().gap_1().text_xs().text_color(rgb(theme::RED)).child(cy::ico("lock", 12.0)).child(format!("Beat Challenge Lv. {}", duel_core::rogue::LOADOUT_II_LEVEL));
    let name = |i: usize| -> AnyElement {
        match who.loadout(i) {
            // Its cards or relic don't work yet.
            Some(l) if !l.ready => h_flex()
                .gap_1()
                .text_xs()
                .text_color(rgb(AMBER))
                .child(cy::ico("science", 12.0))
                .child(format!("{}: Under Construction", l.name))
                .into_any_element(),
            l => div().text_xs().text_color(theme::cy()).child(l.map_or("—".to_string(), |l| l.name.clone())).into_any_element(),
        }
    };
    // Loadout II: its name once open; locked, the lock (its name is shown
    // when it is picked to look at).
    let second = if who.loadout_open(1, profile) || (shown == 1 && who.loadouts.len() > 1) {
        if who.loadout_open(1, profile) || who.loadout(1).is_some_and(|l| !l.ready) {
            name(1)
        } else {
            h_flex().gap_1().child(cy::ico("lock", 12.0).text_color(rgb(theme::RED))).child(name(1)).into_any_element()
        }
    } else if who.loadout(1).is_some_and(|l| !l.ready) {
        name(1)
    } else {
        lock().into_any_element()
    };
    let tabs = h_flex()
        .gap_2()
        .child(tab(0, "Loadout I", name(0), shown == 0))
        .child(tab(1, "Loadout II", second, shown == 1));

    // An Under Construction duelist's kit is shown too, to look at.
    let body: Div = match loadout.filter(|_| who.playable() || who.under_construction()) {
        Some(l) => {
            let sets: Vec<_> = l.packs.iter().map(|code| (code.clone(), db.set(code))).collect();
            // The mockup's .pack-fan: each pack turned a little more,
            // about a point low in it, the last on top.
            let mid = (sets.len() as f32 - 1.0) / 2.0;
            let fan = div().relative().flex_none().w(px(FAN_W)).h(px(FAN_H)).children(sets.iter().enumerate().filter_map(|(k, (_, s))| {
                let path = dirs.packs.join(&(*s)?.pack_image);
                tilted(&path, k as f32 * FAN_STEP + 22.0, 4.0, PACK_W, PACK_H, (k as f32 - mid) * FAN_DEG, (0.5, 0.9))
            }));
            // The mockup's .pf-names: a numbered list, the numbers in the
            // display face.
            // Ryou Bakura's and Copycat's starts name no packs.
            let note = if l.random_packs {
                Some(format!("{} random packs, any booster", duel_core::rogue::START_PACKS))
            } else if l.one_booster() {
                Some(format!("{} of one random duelist's booster", duel_core::rogue::START_PACKS))
            } else if l.copies_deck {
                Some("None: each duel borrows the opponent's Deck".to_string())
            } else {
                None
            };
            let names = v_flex().gap(px(5.0)).children(note.map(|n| div().font_family(theme::MONO).text_size(px(13.0)).line_height(px(17.0)).text_color(theme::fg()).child(n))).children(sets.iter().enumerate().map(|(k, (code, s))| {
                h_flex()
                    .gap_2()
                    .items_center()
                    .child(div().w(px(16.0)).flex().justify_end().font_family(theme::DISPLAY).text_size(px(11.0)).text_color(theme::cy()).child(format!("{}.", k + 1)))
                    .child(div().font_family(theme::MONO).text_size(px(13.0)).line_height(px(17.0)).text_color(theme::fg()).child(s.map_or(code.clone(), |s| s.name.clone())))
            }));
            let staples = h_flex().gap(px(10.0)).children(l.staples.iter().map(|id| {
                div().flex_none().border_1().border_color(theme::cya(0.25)).child(card_image(card_path(&dirs.img, *id), STAPLE_W))
            }));
            let relic = data.sigil(&l.relic);
            // Its fusions (no run yet: the relic counts as held). Pointed
            // at, one shows its recipe in place of the relic's text.
            let held: Vec<String> = relic.map(|s| vec![s.id.clone()]).unwrap_or_default();
            let focus = relic.and_then(|s| fusions::focused(state, s, data));
            let tiles = relic.and_then(|s| fusions::tiles(Some("relic-fusion"), s, data, &dirs.sigils, &held, None, focus.map(|f| f.0), fusions::TILE, false, cx));
            let relic_text = match (relic, focus) {
                (Some(s), Some((_, f))) => text_box_with("relic-text", fusions::recipe(&dirs.sigils, data, f, &held, Some(&s.id), f.text()), theme::muted(), 13.0, &state.relic_scroll),
                // Fortune's Favorite: the relic comes with the booster.
                _ if l.one_booster() && relic.is_none() => text_box("relic-text", "A relic for an archetype in the booster drawn, given when the packs open.".to_string(), theme::muted(), 13.0, &state.relic_scroll),
                _ => text_box("relic-text", relic.map_or(String::new(), |s| s.text()), theme::muted(), 13.0, &state.relic_scroll),
            };
            // The mockup's .rl-row: the sigil in a square as tall as the
            // name and text box beside it.
            let relic_row = h_flex()
                .w_full()
                .h(px(RELIC_SIDE))
                .gap(px(14.0))
                .items_start()
                .child(
                    div()
                        .flex_none()
                        .size(px(RELIC_SIDE))
                        .flex()
                        .items_center()
                        .justify_center()
                        .border_1()
                        .border_color(theme::cya(0.3))
                        .bg(theme::cya(0.06))
                        .children(relic.map(|s| sigil_icon(&dirs.sigils, s, RELIC_SIDE - 22.0))),
                )
                .child(
                    v_flex()
                        .flex_1()
                        .min_w_0()
                        .h_full()
                        .gap(px(4.0))
                        .child(cy::bold(14.0).line_height(px(17.0)).text_color(white()).child(relic.map_or_else(|| if l.one_booster() { "Random archetype relic".to_string() } else { l.relic.clone() }, |s| s.name.clone())))
                        .child(relic_text),
                );
            v_flex()
                .w_full()
                .gap(px(12.0))
                .child(v_flex().gap_2().child(head("layers", "Starting packs")).child(h_flex().gap(px(26.0)).items_center().child(fan).child(names)))
                .child(v_flex().gap_2().child(head("style", "Staple cards")).child(staples))
                .child(v_flex().gap_2().child(h_flex().items_end().child(head("auto_awesome", "Starting relic")).child(div().flex_1()).children(tiles.map(|t| t.pt_0()))).child(relic_row))
        }
        None => {
            let mut card = v_flex()
                .mt_6()
                .p_6()
                .gap_2()
                .items_center()
                .border_1()
                .border_color(theme::cya(0.25))
                .bg(theme::cya(0.05))
                .child(cy::ico("hourglass_top", 34.0).text_color(theme::cy()))
                .child(cy::bold(18.0).child("COMING SOON"))
                .child(div().text_sm().text_color(theme::muted()).child(format!("{} isn't in the game yet", who.name)));
            if let Some(u) = &who.unlock {
                card = card.child(h_flex().mt_2().gap_1().text_sm().text_color(rgb(theme::AMBER)).child(cy::ico("lock", 14.0)).child(u.clone()));
            }
            card
        }
    };

    // A locked duelist (the mockup's .ck-lockcard over .ch-kit.is-locked):
    // the kit dimmed, and a red card over it saying how to unlock them.
    let locked = who.playable() && !who.unlocked(profile);
    let left = v_flex().flex_1().min_w_0().gap_4().child(tabs).child(body).when(locked, |d| d.opacity(0.22));
    let challenge = challenge_panel(pick, dirs, cx).when(locked, |d| d.opacity(0.22));
    let lock_card = locked.then(|| {
        div().absolute().top_0().left_0().size_full().flex().items_center().justify_center().child(
            v_flex()
                .w(px(360.0))
                .p(px(24.0))
                .gap(px(8.0))
                .items_center()
                .border_1()
                .border_color(rgb(theme::RED))
                .bg(theme::ca(0x1e020a, 0.94))
                .shadow(cy::halo(theme::ca(theme::RED, 0.35), 30.0))
                .child(cy::ico("lock", 38.0).text_color(rgb(theme::RED)))
                .child(cy::spaced("LOCKED", 20.0, 0.2).text_color(white()))
                .children(who.unlock.clone().map(|u| div().text_size(px(15.0)).text_center().text_color(theme::c(0xffb0bf)).child(u))),
        )
    });
    // The plate first: children added after it paint over it.
    cy::panel(h_flex()).relative().flex_1().min_w_0().h(px(GRID_H + 54.0)).items_start().gap_5().child(left).child(challenge).children(lock_card)
}

/// A hexagon filling its (relative) parent, pointed top and bottom (the
/// mockup's `clip-path: polygon(50% 0, 100% 25%, 100% 75%, 50% 100%, 0 75%, 0 25%)`).
fn hexagon(fill: Hsla) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        move |b, _, window, _| {
            let (x, y, w, h) = (b.origin.x, b.origin.y, b.size.width, b.size.height);
            let corners = [(0.5, 0.0), (1.0, 0.25), (1.0, 0.75), (0.5, 1.0), (0.0, 0.75), (0.0, 0.25)];
            let mut p = PathBuilder::fill();
            for (i, (fx, fy)) in corners.iter().enumerate() {
                let pt = point(x + w * *fx, y + h * *fy);
                if i == 0 { p.move_to(pt) } else { p.line_to(pt) }
            }
            p.close();
            if let Ok(path) = p.build() {
                window.paint_path(path, fill);
            }
        },
    )
    .absolute()
    .inset_0()
}

/// A hexagon `w`×`h` holding `content`.
fn hex_badge(w: f32, h: f32, fill: Hsla, content: impl IntoElement) -> Div {
    div().relative().flex_none().w(px(w)).h(px(h)).child(hexagon(fill)).child(div().absolute().inset_0().flex().items_center().justify_center().child(content))
}

/// The dashed amber link between two level hexagons (`.lv-pips .link`).
fn link() -> impl IntoElement {
    canvas(
        |_, _, _| {},
        |b, _, window, _| {
            let y = b.origin.y + b.size.height / 2.0 - px(1.0);
            let mut x = b.origin.x;
            while x < b.origin.x + b.size.width {
                let w = (b.origin.x + b.size.width - x).min(px(4.0));
                window.paint_quad(fill(Bounds::new(point(x, y), size(w, px(2.0))), theme::ca(AMBER, 0.5)));
                x += px(7.0);
            }
        },
    )
    .flex_1()
    .h(px(10.0))
}

/// The Challenge level picked for the run (LB / RB), with the modifiers
/// it brings. `beaten`: the highest the duelist has won a run at.
fn challenge_panel(pick: ChallengePick, dirs: &Paths, cx: &mut Context<AppView>) -> Div {
    let ChallengePick { level, unlocked, beaten } = pick;
    let amber = theme::c(AMBER);
    let dark = theme::c(0x2a1200);
    let mut pips = h_flex().w_full().items_center();
    for k in 0..CHALLENGE_LEVELS.len() as u8 {
        if k > 0 {
            pips = pips.child(link());
        }
        let number = |size: f32, color: Hsla| cy::bold(size).font_weight(FontWeight::EXTRA_BOLD).text_color(color).child(k.to_string());
        let won = beaten.is_some_and(|b| k <= b);
        pips = pips.child(if k == level {
            hex_badge(34.0, 38.0, amber, number(15.0, dark)).shadow(cy::halo(theme::ca(AMBER, 0.5), 10.0))
        } else if won {
            hex_badge(28.0, 32.0, theme::ca(AMBER, 0.55), number(12.0, dark))
        } else if k <= unlocked {
            hex_badge(28.0, 32.0, theme::ca(0x041c28, 0.9), number(12.0, theme::c(0xffb04d)))
        } else {
            hex_badge(28.0, 32.0, theme::ca(0x041c28, 0.9), cy::ico("lock", 14.0).text_color(hsla(0.54, 0.4, 0.86, 0.35)))
        });
    }
    let nav = cx.global::<PadNav>();
    let (lb, rb) = (nav::glyph(&dirs.glyphs, nav, PadButton::Lb), nav::glyph(&dirs.glyphs, nav, PadButton::Rb));
    let step = |id: &'static str, glyph: AnyElement, d: i32, enabled: bool| {
        div()
            .id(id)
            .when(!enabled, |el| el.opacity(0.3))
            .when(enabled, |el| el.cursor_pointer())
            .child(glyph)
            .on_click(cx.listener(move |this, _, _, cx| {
                if step_challenge(this, d) {
                    this.audio.play(crate::sound::Sfx::Button);
                }
                cx.notify();
            }))
    };
    // "Lv." sits on the big number's baseline: both lines are as tall as
    // their text, and Orbitron's baseline is about a fifth up from the bottom.
    let big = 40.0;
    let shown = h_flex()
        .items_end()
        .gap(px(6.0))
        .child(div().font_family(theme::DISPLAY).text_size(px(13.0)).line_height(px(13.0)).pb(px(big * 0.2 - 13.0 * 0.2)).text_color(theme::muted()).child(cy::spaced("LV.", 13.0, 0.1)))
        .child(cy::num(level.to_string(), big).line_height(px(big)).text_color(theme::c(0xffb04d)));
    let row = |l: u8, text: &'static str| {
        h_flex()
            .w_full()
            .gap(px(10.0))
            .items_center()
            .px(px(10.0))
            .py(px(6.0))
            .border_l_2()
            .border_color(theme::c(0xffb04d))
            .bg(theme::ca(AMBER, 0.14))
            .child(hex_badge(20.0, 22.0, theme::c(0xffb04d), cy::bold(11.0).font_weight(FontWeight::EXTRA_BOLD).text_color(dark).child(l.to_string())))
            .child(div().flex_1().min_w_0().font_family(theme::MONO).text_size(px(12.0)).line_height(px(15.0)).text_color(theme::fg()).child(text))
    };
    let modifiers = challenge_modifiers(level);
    let mut list = v_flex().w_full().gap(px(6.0));
    if modifiers.is_empty() {
        list = list.child(row(0, CHALLENGE_LEVELS[0]));
    }
    for (l, text) in modifiers {
        list = list.child(row(l, text));
    }
    let note = match beaten {
        Some(b) if b >= CHALLENGE_TOP => "Every level beaten".to_string(),
        Some(b) => format!("Highest beaten: Lv. {b}"),
        None => "Win a run to unlock the next level".to_string(),
    };
    v_flex()
        .flex_none()
        .w(px(270.0))
        .h_full()
        .pl(px(20.0))
        .gap(px(12.0))
        .border_l_1()
        .border_color(theme::cya(0.2))
        .child(h_flex().gap_2().items_center().text_color(amber).child(cy::ico("local_fire_department", 16.0)).child(cy::bold(12.0).child(cy::spaced("CHALLENGE LEVEL", 12.0, 0.14))))
        .child(
            h_flex()
                .w_full()
                .justify_center()
                .items_center()
                .gap(px(22.0))
                .child(step("challenge-down", lb.into_any_element(), -1, level > 0))
                .child(shown)
                .child(step("challenge-up", rb.into_any_element(), 1, level < unlocked)),
        )
        .child(pips)
        .child(list)
        .child(div().flex_1())
        .child(div().font_family(theme::MONO).text_size(px(12.0)).text_color(theme::muted()).child(note))
}

/// What the Challenge panel shows (see [`challenge_panel`]).
#[derive(Clone, Copy)]
pub(crate) struct ChallengePick {
    pub level: u8,
    pub unlocked: u8,
    pub beaten: Option<u8>,
}

/// The Under Construction mark: in the data, but its cards or sigils
/// aren't scripted yet (see `RogueData::gate`).
fn under_construction(icon: f32, text: f32) -> Div {
    h_flex().gap_1().items_center().text_color(rgb(AMBER)).child(cy::ico("science", icon)).child(cy::spaced("UNDER CONSTRUCTION", text, 0.14))
}
