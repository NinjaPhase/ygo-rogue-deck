//! A sigil's choice, shown over the run's screens until it is answered:
//! Relic Picker's sigils (with its reroll), Card Picker's any card (a set
//! list and its cards, or typed letters searching every card), Name
//! Changer's archetype, DNA Rewrite's Type, Weighted Coins' face and
//! Weighted Dice's number. Each answer is saved at once.

use duel_core::rogue::{self, ChoiceKind, Chosen, PendingChoice, RogueData, RogueRun, SigilDef, Stage};
use duel_core::{CardDb, CardId, SaveData};
use gpui_kit::*;
use crate::scale::px;
use gpui_kit::base::{h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;

use crate::app::{AppView, Screen, now_seed};
use crate::paths::{Paths, card_art_path, card_path};
use crate::screens::sigil_fusion::FusionAnim;
use crate::theme;
use crate::widgets::card_detail;
use crate::widgets::card_tile::card_tile;
use crate::widgets::cy::{self, Btn};
use crate::widgets::nav::{self, Action, Target};
use super::actions::persist;
use super::sigils::sigil_icon;
use super::RogueState;

/// A sigil on offer, as a card (as the starting sigil's).
const SIGIL_W: f32 = 300.0;
const SIGIL_H: f32 = 300.0;
const PICK_ICON: f32 = 56.0;
/// Card Picker: the set list, the cards' width, the shown card's panel.
const SETS_W: f32 = 210.0;
const PICK_CARD_W: f32 = 76.0;
const PICK_COLS: usize = 6;
const PICK_GAP: f32 = 8.0;
/// Lucky Loot's picked card.
const SHOWN_W: f32 = 180.0;
/// Card Picker's card info pane (left) and its picture.
const INFO_W: f32 = 260.0;
const INFO_ART_W: f32 = 104.0;
/// The most cards a search shows.
const SEARCH_MAX: usize = 120;
/// A word option (archetype, Type): this big; this many to a row.
const WORD_W: f32 = 230.0;
const WORD_H: f32 = 48.0;
const WORD_COLS: usize = 5;

/// Whether the choice screen shows (a choice waits, and the run goes on).
pub(crate) fn showing(save: &SaveData) -> bool {
    save.rogue.as_ref().is_some_and(|r| !r.is_over() && r.stage != Stage::ChooseCharacter && r.pending_choice().is_some())
}

/// Whether the Rogue screen shows a choice now (the shop's, the round
/// screen's buttons wait under it).
pub(crate) fn on_screen(this: &AppView) -> bool {
    matches!(this.screen, Screen::Rogue(_)) && this.save.as_ref().is_some_and(showing)
}

/// Y on the choice screen: Relic Picker's reroll. Returns whether the
/// choice screen took it.
pub(crate) fn pad_y(this: &mut AppView) -> bool {
    if !on_screen(this) {
        return false;
    }
    let busy = this.rogue_mut().is_some_and(|(r, _)| r.opening.is_some() || r.fusion.is_some());
    let can = this.save.as_ref().and_then(|s| s.rogue.as_ref()?.pending_choice()).is_some_and(|p| p.kind == ChoiceKind::Sigil && p.rerolls > 0);
    if can && !busy {
        reroll_offer(this);
    }
    true
}

/// Whether typed letters search the waiting choice (then Enter picks, as
/// the keys standing in for A are typed).
pub(crate) fn typing(this: &mut AppView) -> bool {
    typing_kind(this).is_some()
}

/// The waiting choice's kind, if typing searches it (Card Picker, Name
/// Changer) and nothing is open over it.
fn typing_kind(this: &mut AppView) -> Option<ChoiceKind> {
    let (state, save) = this.rogue_mut()?;
    if state.opening.is_some() || state.fusion.is_some() || !showing(save) {
        return None;
    }
    let kind = save.rogue.as_ref()?.pending_choice()?.kind;
    matches!(kind, ChoiceKind::Card | ChoiceKind::Archetype).then_some(kind)
}

/// A key typed on a choice that searches: letters, digits, space and
/// punctuation go into the search, Backspace takes one off, Escape clears
/// it. Returns whether it was used (Arrows, Enter and the rest are left to
/// the controller keys).
pub(crate) fn type_key(this: &mut AppView, key: &str) -> bool {
    if typing_kind(this).is_none() {
        return false;
    }
    let Some((state, _)) = this.rogue_mut() else { return false };
    match key {
        "backspace" => {
            state.pick_search.pop();
        }
        "escape" if !state.pick_search.is_empty() => state.pick_search.clear(),
        "space" => state.pick_search.push(' '),
        k if k.chars().count() == 1 && k.chars().all(|c| !c.is_control()) => state.pick_search.push_str(k),
        _ => return false,
    }
    state.pick_card = None;
    true
}

fn clear_pick(state: &mut RogueState) {
    state.pick_search.clear();
    state.pick_card = None;
    state.pick_confirm = None;
}

/// Whether Card Picker's choice is on screen.
pub(crate) fn picking_card(this: &AppView) -> bool {
    this.save.as_ref().and_then(|s| s.rogue.as_ref()).and_then(|r| r.pending_choice()).is_some_and(|p| p.kind == ChoiceKind::Card)
}

/// Card Picker's info pane shows `id` (pointed at or highlighted).
fn show_pick(this: &mut AppView, id: CardId) {
    if let Some((state, _)) = this.rogue_mut()
        && state.pick_card != Some(id)
    {
        state.pick_card = Some(id);
        state.pick_since = Some(duel_core::plat::time::Instant::now());
        state.pick_name.set_offset(point(px(0.0), px(0.0)));
        state.pick_text.set_offset(point(px(0.0), px(0.0)));
    }
}

/// Card Picker: "Are you sure?" over the screen for the card clicked:
/// Yes adds it to the card pool, No (or B, or a click outside) goes back.
pub(crate) fn confirm_modal(state: &RogueState, db: &CardDb, dirs: &Paths, cx: &mut Context<AppView>) -> Option<Stateful<Div>> {
    let id = state.pick_confirm?;
    let c = db.get(id)?;
    let no = nav::button(Target::new("pick-no").layer(1), Btn::new("pick-no").label("No"), false, cx, |this, _, _| {
        if let Some((s, _)) = this.rogue_mut() {
            s.pick_confirm = None;
        }
    });
    let yes = nav::button(Target::new("pick-yes").layer(1).primary(), Btn::new("pick-yes").primary().icon("add").label("Yes"), false, cx, move |this, _, _| {
        pick_card(this, id)
    });
    let body = v_flex()
        .size_full()
        .p(px(24.0))
        .gap(px(16.0))
        .child(cy::title("Are you sure?", 24.0))
        .child(
            h_flex()
                .gap(px(16.0))
                .items_center()
                .child(card_detail::framed(card_path(&dirs.img, id), 96.0))
                .child(
                    v_flex()
                        .flex_1()
                        .min_w_0()
                        .gap_1()
                        .child(cy::bold(17.0).child(c.name.clone()))
                        .child(div().text_sm().text_color(theme::muted()).child("is added to your card pool.")),
                ),
        )
        .child(div().flex_1())
        .child(h_flex().gap_3().justify_end().child(no).child(yes));
    Some(crate::widgets::modal::modal_shell("pick-confirm", 480.0, 300.0, 18.0, body, cx, |this, _, _| {
        if let Some((s, _)) = this.rogue_mut() {
            s.pick_confirm = None;
        }
    }))
}

/// Take sigil `id` from Relic Picker's offer.
fn take_sigil(this: &mut AppView, id: &str) {
    let Some(db) = this.db.clone() else { return };
    let Ok(data) = this.rogue_data() else { return };
    let Some((state, save)) = this.rogue_mut() else { return };
    match save.take_offered_sigil(&db, &data, id) {
        Ok(f) => state.fusion = f.map(FusionAnim::new),
        Err(()) => {
            state.message = Some("That sigil isn't on offer.".into());
            return;
        }
    }
    persist(this);
}

/// Reroll Relic Picker's offer.
fn reroll_offer(this: &mut AppView) {
    let Some(db) = this.db.clone() else { return };
    let Ok(data) = this.rogue_data() else { return };
    let Some((state, save)) = this.rogue_mut() else { return };
    match save.reroll_choice(&db, &data, now_seed()) {
        Ok(()) => persist(this),
        Err(e) => state.message = Some(e.to_string()),
    }
}

/// Roll the offer if it hasn't been (saving does).
fn roll_offer(this: &mut AppView) {
    persist(this);
}

/// Add card `id` to the card pool (Card Picker).
fn pick_card(this: &mut AppView, id: CardId) {
    let Some(db) = this.db.clone() else { return };
    let Ok(data) = this.rogue_data() else { return };
    let Some((state, save)) = this.rogue_mut() else { return };
    match save.pick_any_card(&db, &data, id) {
        Ok(()) => {
            let name = db.get(id).map_or_else(|| id.to_string(), |c| c.name.clone());
            clear_pick(state);
            persist(this);
            if let Some((state, _)) = this.rogue_mut()
                && state.message.is_none()
            {
                state.message = Some(format!("\"{name}\" was added to your trunk."));
            }
        }
        Err(()) => state.message = Some("That card can't be picked.".into()),
    }
}

/// Copy sigil `id` in the next duel (Copycat Mirror).
fn copy_sigil(this: &mut AppView, id: String) {
    let Some((state, save)) = this.rogue_mut() else { return };
    match save.rogue.as_mut().map(|r| r.answer_copy(&id)) {
        Some(Ok(())) => persist(this),
        _ => state.message = Some("That sigil can't be copied.".into()),
    }
}

/// Add copies of card `id` from the beaten Deck to the card pool (Lucky
/// Loot).
fn pick_loot(this: &mut AppView, id: CardId) {
    let Some(db) = this.db.clone() else { return };
    let Ok(data) = this.rogue_data() else { return };
    let Some((state, save)) = this.rogue_mut() else { return };
    match save.pick_loot_card(&data, id) {
        Ok(()) => {
            let name = db.get(id).map_or_else(|| id.to_string(), |c| c.name.clone());
            clear_pick(state);
            persist(this);
            if let Some((state, _)) = this.rogue_mut()
                && state.message.is_none()
            {
                state.message = Some(format!("\"{name}\" was added to your trunk."));
            }
        }
        Err(e) => state.message = Some(e.to_string()),
    }
}

/// Answer the waiting choice with `value`.
fn answer(this: &mut AppView, value: Chosen) {
    let Some(db) = this.db.clone() else { return };
    let Ok(data) = this.rogue_data() else { return };
    let Some((state, save)) = this.rogue_mut() else { return };
    match save.answer_choice(&db, &data, value) {
        Ok(()) => {
            clear_pick(state);
            persist(this);
        }
        Err(()) => state.message = Some("That doesn't answer the choice.".into()),
    }
}

/// The choice screen.
pub(crate) fn choice_screen(
    state: &RogueState,
    run: &RogueRun,
    p: &PendingChoice,
    db: &CardDb,
    data: &RogueData,
    dirs: &Paths,
    cx: &mut Context<AppView>,
) -> Div {
    let asker = data.sigil(&p.sigil);
    let more = run.pending.len().saturating_sub(1);
    let kicker = match (asker, more) {
        (Some(s), 0) => s.name.clone(),
        (Some(s), n) => format!("{} · {n} more choice{} after this", s.name, if n == 1 { "" } else { "s" }),
        (None, _) => "Sigil".into(),
    };
    let head = h_flex()
        .w_full()
        .gap_4()
        .items_center()
        .children(asker.map(|s| {
            div()
                .flex_none()
                .size(px(72.0))
                .flex()
                .items_center()
                .justify_center()
                .border_1()
                .border_color(theme::cya(0.35))
                .bg(theme::cya(0.06))
                .child(sigil_icon(&dirs.sigils, s, 56.0))
        }))
        .child(
            v_flex()
                .flex_1()
                .min_w_0()
                .gap_1()
                .child(cy::kicker(kicker))
                .child(cy::title(p.kind.prompt(), 30.0))
                .children(asker.map(|s| div().text_sm().text_color(rgb(theme::LIME)).child(run.as_rolled(s).text()))),
        );
    let body = match p.kind {
        ChoiceKind::Sigil => sigil_offer(run, p, data, dirs, cx),
        ChoiceKind::Card => card_picker(state, db, dirs, cx),
        ChoiceKind::Archetype => {
            let all = state.archetypes.get_or_init(|| rogue::archetypes(db, data));
            let q = state.pick_search.to_lowercase();
            let shown: Vec<(String, String)> =
                all.iter().filter(|a| q.is_empty() || a.to_lowercase().contains(&q)).map(|a| (format!("\"{a}\""), a.clone())).collect();
            v_flex()
                .flex_1()
                .min_h_0()
                .gap_2()
                .child(search_line(state, "Type to filter the archetypes"))
                .child(word_grid("pick-arch", shown, &state.choice_scroll, cx, |this, v| answer(this, Chosen::Archetype(v))))
        }
        ChoiceKind::Race => {
            let races: Vec<(String, String)> = duel_core::effects::RACES.iter().map(|r| (rogue::race_label(r), r.to_string())).collect();
            v_flex().flex_1().min_h_0().child(word_grid("pick-race", races, &state.choice_scroll, cx, |this, v| answer(this, Chosen::Race(v))))
        }
        ChoiceKind::Coin => {
            let faces = [(true, "Heads", "toll"), (false, "Tails", "radio_button_unchecked")];
            h_flex().mt_8().gap_6().justify_center().children(faces.into_iter().enumerate().map(|(i, (heads, name, icon))| {
                big_option(("pick-coin", i), i == 0, icon, name, cx, move |this| answer(this, Chosen::Coin(heads)))
            }).collect::<Vec<_>>())
        }
        ChoiceKind::Die => h_flex().mt_8().gap_4().justify_center().children((1..=6u8).map(|n| {
            big_option(("pick-die", n as usize), n == 1, "casino", &n.to_string(), cx, move |this| answer(this, Chosen::Die(n)))
        }).collect::<Vec<_>>()),
        // Golden Card Sleeve marks its card in the trunk.
        ChoiceKind::DeckCard => div().text_color(theme::muted()).child("Mark the card in your trunk."),
        // Copycat Mirror: the held sigils, in the order gained.
        ChoiceKind::CopySigil => {
            let sigils: Vec<(String, String)> =
                p.options.iter().map(|id| (data.sigil(id).map_or_else(|| id.clone(), |s| s.name.clone()), id.clone())).collect();
            v_flex().flex_1().min_h_0().child(word_grid("pick-copy", sigils, &state.choice_scroll, cx, copy_sigil))
        }
        ChoiceKind::LootCard => loot_picker(state, p, db, dirs, cx),
    };
    v_flex()
        .flex_1()
        .min_h_0()
        .w_full()
        .px(px(theme::MENU_LEFT))
        .pt(px(40.0))
        .pb_4()
        .gap_4()
        .child(head)
        .child(cy::rule())
        .child(body)
}

/// A square option with an icon and a word (a coin face, a die number).
fn big_option(
    key: (&'static str, usize),
    first: bool,
    icon: &'static str,
    word: &str,
    cx: &mut Context<AppView>,
    on: impl Fn(&mut AppView) + 'static,
) -> Stateful<Div> {
    let content = v_flex()
        .size_full()
        .gap_3()
        .items_center()
        .justify_center()
        .child(cy::ico(icon, 48.0).text_color(theme::cy()))
        .child(cy::bold(22.0).child(word.to_uppercase()));
    nav::item(Target::new(key).row("pick-big").primary_if(first), 170.0, 170.0, content, false, cx, move |this, _, _| on(this))
}

/// Words to pick from (label, value), in a scrolling grid.
fn word_grid(
    key: &'static str,
    words: Vec<(String, String)>,
    scroll: &ScrollHandle,
    cx: &mut Context<AppView>,
    pick: fn(&mut AppView, String),
) -> Stateful<Div> {
    let empty = words.is_empty();
    let tiles: Vec<Stateful<Div>> = words
        .into_iter()
        .enumerate()
        .map(|(i, (label, value))| {
            let content = h_flex().size_full().px_4().items_center().child(cy::bold(14.0).truncate().child(label));
            nav::item(Target::new((key, i)).group(key).scroll(scroll).primary_if(i == 0), WORD_W, WORD_H, content, false, cx, move |this, _, _| {
                pick(this, value.clone())
            })
        })
        .collect();
    let w = WORD_COLS as f32 * (WORD_W + PICK_GAP);
    div()
        .id(key)
        .flex_1()
        .min_h_0()
        .w(px(w + 30.0))
        .overflow_y_scroll()
        .track_scroll(scroll)
        .child(h_flex().w(px(w)).p(px(4.0)).flex_wrap().gap(px(PICK_GAP)).children(tiles))
        .when(empty, |d| d.child(div().text_sm().text_color(theme::muted()).child("Nothing matches.")))
}

/// The typed search, with what typing does.
fn search_line(state: &RogueState, hint: &str) -> Div {
    let typed = !state.pick_search.is_empty();
    h_flex()
        .h(px(36.0))
        .px_3()
        .gap_2()
        .items_center()
        .border_1()
        .border_color(if typed { theme::cy() } else { theme::cya(0.3) })
        .bg(theme::cya(0.05))
        .child(cy::ico("search", 18.0).text_color(theme::cy()))
        .child(if typed {
            div().font_family(theme::MONO).child(format!("{}\u{258f}", state.pick_search))
        } else {
            div().text_sm().text_color(theme::muted()).child(hint.to_string())
        })
        .when(typed, |d| d.child(div().flex_1()).child(div().text_xs().text_color(theme::muted()).child("Backspace · Esc clears")))
}

/// Relic Picker: the sigils on offer, and its reroll.
fn sigil_offer(run: &RogueRun, p: &PendingChoice, data: &RogueData, dirs: &Paths, cx: &mut Context<AppView>) -> Div {
    let offers: Vec<&SigilDef> = p.options.iter().filter_map(|id| data.sigil(id)).collect();
    if offers.is_empty() {
        return v_flex().mt_8().gap_3().items_center().child(div().text_color(theme::muted()).child("The offer hasn't been rolled yet.")).child(
            nav::button(Target::new("choice-roll").primary(), Btn::new("choice-roll").icon("casino").label("Roll the offer").primary(), false, cx, |this, _, _| {
                roll_offer(this)
            }),
        );
    }
    let owned: Vec<String> = run.held(data).map(|s| s.id.clone()).collect();
    let cards = h_flex().gap_6().children(offers.into_iter().enumerate().map(|(i, sigil)| {
        let content = v_flex()
            .size_full()
            .p_5()
            .gap_3()
            .items_center()
            .child(
                div()
                    .mt_4()
                    .size(px(PICK_ICON + 40.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .border_1()
                    .border_color(theme::cya(0.35))
                    .bg(theme::cya(0.06))
                    .child(sigil_icon(&dirs.sigils, sigil, PICK_ICON + 20.0)),
            )
            .child(cy::bold(17.0).mt_2().text_center().child(sigil.name.to_uppercase()))
            .child(div().text_sm().text_center().text_color(rgb(theme::LIME)).child(run.as_rolled(sigil).text()))
            // Its fusions, along the bottom (lime: taking it fuses them).
            .child(div().flex_1())
            .children(super::fusions::tiles(None, sigil, data, &dirs.sigils, &owned, Some(&sigil.id), None, super::fusions::TILE_SMALL, false, cx));
        let id = sigil.id.clone();
        nav::item(Target::new(("choice-sigil", i)).row("choice-sigils").primary_if(i == 0), SIGIL_W, SIGIL_H, content, false, cx, move |this, _, _| {
            take_sigil(this, &id)
        })
    }).collect::<Vec<_>>());
    let reroll = nav::button(
        Target::new("choice-reroll"),
        Btn::new("choice-reroll").icon("casino").label(format!("Reroll · {} left", p.rerolls)).small(),
        p.rerolls == 0,
        cx,
        |this, _, _| reroll_offer(this),
    );
    v_flex().mt_4().gap_6().items_center().child(cards).child(reroll)
}

/// Card Picker: the sets (left), the cards of the one picked or those the
/// search finds (middle), the card picked and its button (right).
fn card_picker(state: &RogueState, db: &CardDb, dirs: &Paths, cx: &mut Context<AppView>) -> Div {
    let sets: Vec<&duel_core::card::CardSet> = db.sets().iter().filter(|s| s.cards.iter().any(|(id, _)| db.is_ready(*id) && db.get(*id).is_some_and(|c| !c.is_token()))).collect();
    let set = state.pick_set.as_deref().and_then(|c| sets.iter().find(|s| s.code == c)).or(sets.first()).copied();
    let searching = !state.pick_search.is_empty();
    // The cards shown: (id, art).
    let cards: Vec<(CardId, Option<&str>)> = if searching {
        let q = state.pick_search.to_lowercase();
        let mut found: Vec<(&str, CardId)> = db
            .acquirable_ids()
            .into_iter()
            .filter_map(|id| db.get(id).filter(|c| !c.is_token() && c.name.to_lowercase().contains(&q)).map(|c| (c.name.as_str(), id)))
            .collect();
        found.sort_unstable();
        found.dedup_by_key(|(n, _)| *n);
        found.into_iter().take(SEARCH_MAX).map(|(_, id)| (id, None)).collect()
    } else {
        let mut seen = Vec::new();
        set.map(|s| {
            s.cards
                .iter()
                .filter(|(id, _)| db.is_ready(*id) && db.get(*id).is_some_and(|c| !c.is_token()))
                .filter(|(id, _)| {
                    let new = !seen.contains(id);
                    seen.push(*id);
                    new
                })
                .map(|(id, _)| (*id, s.art(*id)))
                .collect()
        })
        .unwrap_or_default()
    };

    let set_rows: Vec<Stateful<Div>> = sets
        .iter()
        .enumerate()
        .map(|(i, s)| {
            let on = !searching && set.is_some_and(|x| x.code == s.code);
            let row = h_flex()
                .id(("pick-set", i))
                .w_full()
                .h(px(32.0))
                .px_3()
                .gap_2()
                .items_center()
                .cursor_pointer()
                .border_l_2()
                .border_color(if on { theme::cy() } else { transparent_black() })
                .when(on, |d| d.bg(theme::cya(0.16)))
                .hover(|d| d.border_color(theme::cy()))
                .child(div().flex_none().w(px(50.0)).font_family(theme::MONO).text_xs().text_color(theme::muted()).child(s.code.clone()))
                .child(div().flex_1().min_w_0().text_sm().truncate().text_color(if on { theme::cy() } else { theme::fg() }).child(s.name.clone()));
            let code = s.code.clone();
            let on: Action = Box::new(move |this: &mut AppView, _: &mut Window, _: &mut Context<AppView>| {
                if let Some((state, _)) = this.rogue_mut() {
                    state.pick_set = Some(code.clone());
                    clear_pick(state);
                }
            });
            nav::tile(Target::new(("pick-set", i)).group("pick-sets").scroll(&state.sets_scroll).primary_if(i == 0 && !searching), row, cx, Some(on))
        })
        .collect();
    let set_list = cy::panel(v_flex())
        .flex_none()
        .w(px(SETS_W))
        .h_full()
        .gap_2()
        .child(h_flex().gap_2().items_center().child(cy::ico("inventory_2", 16.0).text_color(theme::cy())).child(cy::label("Sets")))
        // In a dimmed box, one after another, its scroll rail beside them.
        .child(
            h_flex()
                .flex_1()
                .min_h_0()
                .w_full()
                .items_stretch()
                .gap(px(4.0))
                .p(px(4.0))
                .bg(theme::ca(0x000000, 0.55))
                .border_1()
                .border_color(theme::cya(0.14))
                .child(
                    div()
                        .id("pick-sets")
                        .flex_1()
                        .min_w_0()
                        .h_full()
                        .overflow_y_scroll()
                        .track_scroll(&state.sets_scroll)
                        .child(v_flex().children(set_rows)),
                )
                .child(card_detail::scroll_rail(&state.sets_scroll)),
        );

    let img_dir = &dirs.img;
    let n = cards.len();
    let tiles: Vec<Stateful<Div>> = cards
        .iter()
        .enumerate()
        .map(|(i, &(id, art))| {
            let shown = state.pick_card == Some(id);
            let tile = card_tile(("pick-card", i), card_art_path(img_dir, id, art), PICK_CARD_W, None, shown, false);
            // A click (A): "Are you sure?".
            let on: Action = Box::new(move |this: &mut AppView, _: &mut Window, _: &mut Context<AppView>| {
                show_pick(this, id);
                if let Some((state, _)) = this.rogue_mut() {
                    state.pick_confirm = Some(id);
                }
            });
            let target = Target::new(("pick-card", i))
                .group("pick-cards")
                .scroll(&state.cards_scroll)
                .primary_if(i == 0 && searching)
                .focus_on_hover()
                .on_focus(move |this, _, _| show_pick(this, id));
            nav::tile(target, tile, cx, Some(on))
        })
        .collect();
    let grid_w = PICK_COLS as f32 * (PICK_CARD_W + PICK_GAP);
    let middle = v_flex()
        .flex_none()
        .w(px(grid_w + 30.0))
        .h_full()
        .gap_2()
        .child(search_line(state, "Type a card's name to search every card"))
        .child(
            div()
                .id("pick-cards")
                .flex_1()
                .min_h_0()
                .overflow_y_scroll()
                .track_scroll(&state.cards_scroll)
                .child(h_flex().w(px(grid_w)).p(px(4.0)).flex_wrap().gap(px(PICK_GAP)).children(tiles))
                .when(n == 0, |d| d.child(div().text_sm().text_color(theme::muted()).child("No card matches."))),
        );

    // The left: the card pointed at, as the Trunk's card panel.
    let info = cy::panel(v_flex()).flex_none().w(px(INFO_W)).h_full().gap(px(10.0)).child(match state.pick_card.and_then(|id| Some((id, db.get(id)?))) {
        Some((id, c)) => {
            let name = c.name.clone();
            v_flex()
                .size_full()
                .gap(px(10.0))
                .child(div().w_full().min_w_0().flex_none().child(crate::widgets::marquee::marquee("pick-info-name", &state.pick_name, state.pick_since, move || cy::title(&name, 18.0))))
                .child(h_flex().flex_none().gap(px(12.0)).items_start().child(card_detail::framed(card_path(img_dir, id), INFO_ART_W)).child(crate::widgets::card_info::stats_beside(c, None)))
                .child(card_detail::text_box("pick-info-text", c.text.clone(), theme::fg(), 13.0, &state.pick_text))
                .into_any_element()
        }
        None => div().size_full().flex().items_center().justify_center().text_sm().text_color(theme::muted()).child("Point at a card").into_any_element(),
    });
    h_flex().flex_1().min_h_0().w_full().gap(px(18.0)).items_start().child(info).child(set_list).child(middle)
}

/// Lucky Loot: the beaten opponent's Deck, one card of each, and the card
/// picked.
fn loot_picker(state: &RogueState, p: &PendingChoice, db: &CardDb, dirs: &Paths, cx: &mut Context<AppView>) -> Div {
    let cards: Vec<CardId> = p.options.iter().filter_map(|o| o.parse().ok()).collect();
    let img_dir = &dirs.img;
    let tiles: Vec<Stateful<Div>> = cards
        .iter()
        .enumerate()
        .map(|(i, &id)| {
            let tile = card_tile(("loot-card", i), card_art_path(img_dir, id, None), PICK_CARD_W, None, state.pick_card == Some(id), false);
            let on: Action = Box::new(move |this: &mut AppView, _: &mut Window, _: &mut Context<AppView>| {
                if let Some((state, _)) = this.rogue_mut() {
                    state.pick_card = Some(id);
                }
            });
            nav::tile(Target::new(("loot-card", i)).group("loot-cards").scroll(&state.cards_scroll).primary_if(i == 0), tile, cx, Some(on))
        })
        .collect();
    let grid_w = PICK_COLS as f32 * (PICK_CARD_W + PICK_GAP);
    let middle = v_flex()
        .flex_none()
        .w(px(grid_w + 30.0))
        .h_full()
        .gap_2()
        .child(cy::kicker(format!("{} cards", cards.len())))
        .child(
            div()
                .id("loot-cards")
                .flex_1()
                .min_h_0()
                .overflow_y_scroll()
                .track_scroll(&state.cards_scroll)
                .child(h_flex().w(px(grid_w)).p(px(4.0)).flex_wrap().gap(px(PICK_GAP)).children(tiles)),
        );
    let shown = state.pick_card.filter(|id| cards.contains(id));
    let side = cy::panel(v_flex())
        .flex_none()
        .w(px(SHOWN_W + 32.0))
        .gap_3()
        .items_center()
        .child(match shown {
            Some(id) => card_detail::card_image(card_path(img_dir, id), SHOWN_W).into_any_element(),
            None => div()
                .w(px(SHOWN_W))
                .h(px(SHOWN_W * card_detail::CARD_RATIO))
                .flex()
                .items_center()
                .justify_center()
                .border_1()
                .border_color(theme::cya(0.2))
                .text_sm()
                .text_color(theme::muted())
                .child("Pick a card")
                .into_any_element(),
        })
        .child(cy::bold(15.0).w_full().text_center().child(shown.and_then(|id| db.get(id)).map_or_else(|| "\u{2014}".to_string(), |c| c.name.clone())))
        .child(nav::button(
            Target::new("loot-card-take").priority(2),
            Btn::new("loot-card-take").primary().icon("add").label("Add to card pool"),
            shown.is_none(),
            cx,
            move |this, _, _| {
                if let Some(id) = shown {
                    pick_loot(this, id)
                }
            },
        ));
    h_flex().flex_1().min_h_0().w_full().gap(px(18.0)).items_start().child(middle).child(side)
}
