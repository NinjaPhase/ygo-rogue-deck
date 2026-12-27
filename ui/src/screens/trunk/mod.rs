//! The trunk, in the Cyberse mockup's deck-first layout (the `trunk` screen
//! in docs/design/ui-themes): the player's cards are a column of
//! small cards (left); the shown card has its own panel beside it, so
//! pointing around the trunk and reading the card stay in one place; the
//! deck fills the rest, a grid of every copy that scrolls over the extra
//! deck's two fixed rows. Pointing at a card shows it in its panel, with ATK/DEF raised by
//! the run's sigils in lime, its text in a big box the right stick
//! scrolls; one click (A) moves a copy between trunk and deck. SELECT (or
//! a right-click) opens the card's details over the screen (`zoom`).
//!
//! The filter buttons (icons, top of the trunk column) change only what
//! the trunk shows; the two sort boxes (header) order the trunk (left) and
//! the deck (right). A pick filters at once;
//! "None" clears that filter. With a mouse they are ordinary buttons. On a
//! controller they are out of the highlight's way: X goes to and leaves
//! the filter buttons, Y cycles the sort of the side the highlight is on
//! (trunk or deck) and holding Y opens its list of sorts. RB jumps the highlight to the deck, back to the card it was last
//! on there. LB slides in the highlighted card's Related cards over the
//! trunk column (`related`).

use std::path::Path;

use duel_core::rogue::{RogueData, RogueRun};
use duel_core::{CardData, CardDb, CardId, SaveData};
use gpui_kit::*;
use crate::scale::px;
use gpui_kit::base::{h_flex, v_flex};

use crate::app::AppView;
use crate::gamepad::PadButton;
use crate::settings::RelatedView;
use crate::theme;
use crate::widgets::cy::{self, Btn};
use crate::widgets::nav::{self, PadNav, Target};

mod filter;
mod deck;
mod filters;
mod grid;
mod info;
mod related;
mod sort;
mod state;
mod zoom;
#[cfg(test)]
mod tests;

pub use filter::{FilterKind, TrunkFilter};
pub use sort::{SortBy, sigil_bonus, sort_key_by};
pub use state::{Popup, SortSide, TrunkEntry, TrunkState, trunk_entries};
pub(crate) use info::mark_zoomed_golden;
pub(crate) use state::{close_related, close_zoom, flip_related, open_related, open_zoom, open_zoom_on_selected, step_zoom};
use filters::sort_boxes;
use state::with_trunk;

/// The screen's side margins.
const MARGIN: f32 = 40.0;
/// The left column (the trunk).
const SIDE_W: f32 = 336.0;
/// The shown card's panel (right).
const CARD_PANEL_W: f32 = 300.0;
/// The trunk's small cards: this many to a row, each this wide.
const MINI_COLS: usize = 4;
const MINI_W: f32 = crate::widgets::card_size::MD;
/// The deck grid: this many to a row, each this wide.
const DECK_COLS: usize = 10;
const DECK_CARD_W: f32 = crate::widgets::card_size::SM;
/// A popup's options: this far apart.
const GAP: f32 = 10.0;

/// A monster's stats with the run's sigils (`None`: none boost it), and
/// the list of those sigils, for a card info panel.
pub fn sigil_view(c: &CardData, rogue: Option<(&RogueRun, &RogueData)>, sigil_dir: &Path) -> (Option<(i32, i32)>, Option<Div>) {
    let Some((run, data)) = rogue.filter(|_| c.is_monster()) else { return (None, None) };
    let sigils: Vec<_> = run.sigils_for(data, c).into_iter().map(|s| (s, run.sigil_text(data, None, s))).collect();
    (sigil_stats(c, rogue), crate::screens::rogue::boosting_sigils(sigil_dir, &sigils))
}

/// A monster's stats with the run's sigils (`None`: none boost it, or no run).
pub fn sigil_stats(c: &CardData, rogue: Option<(&RogueRun, &RogueData)>) -> Option<(i32, i32)> {
    let (run, data) = rogue.filter(|_| c.is_monster())?;
    let (a, d) = run.sigil_bonus(data, c);
    (a != 0 || d != 0).then_some((c.atk + a, c.def + d))
}

/// Bounty List's objective for the next duel, in the header.
fn bounty_chip(b: &duel_core::rogue::Bounty) -> Div {
    let gold = theme::c(theme::GOLD);
    h_flex()
        .flex_shrink(1.0)
        .min_w_0()
        .max_w(px(620.0))
        .gap_2()
        .px_3()
        .py_1()
        .items_center()
        .border_1()
        .border_color(gold.opacity(0.5))
        .bg(gold.opacity(0.08))
        .child(cy::ico("flag", 18.0).text_color(gold))
        .child(
            v_flex()
                .min_w_0()
                .child(div().text_sm().text_color(gold).truncate().child(format!("Bounty: {} · {} coins", b.title, b.reward)))
                .child(div().text_xs().text_color(theme::muted()).truncate().child(b.description.clone())),
        )
}

/// A tile id unique to a card and art.
fn tile_key(id: CardId, art: Option<&str>) -> usize {
    let variant = art.map_or(0, |a| 1 + a.bytes().fold(0usize, |h, b| h.wrapping_mul(31).wrapping_add(b as usize)) % 15);
    id as usize * 16 + variant
}

/// What the trunk's panels draw from. `rogue`: the open run and Rogue
/// data, to show sigil boosts on cards.
#[derive(Clone, Copy)]
struct TrunkView<'a> {
    state: &'a TrunkState,
    save: &'a SaveData,
    db: &'a CardDb,
    img_dir: &'a Path,
    rogue: Option<(&'a RogueRun, &'a RogueData)>,
    sigil_dir: &'a Path,
    /// Controller glyphs (the pad's folder).
    glyph_dir: &'a Path,
}

/// A trunk panel's frame, corners cut `cut` deep.
fn panel_plate(cut: f32) -> impl IntoElement {
    cy::plate(cut, cy::Paint::panel())
}

/// `b`'s glyph as the ribbon shows it.
fn glyph(view: TrunkView, b: PadButton, cx: &App) -> AnyElement {
    let nav = cx.global::<PadNav>();
    let keyboard = !nav.glyphs();
    let dir = view.glyph_dir.join(if nav.sony { "ps" } else { "xbox" });
    div().flex_none().size(px(20.0)).flex().items_center().justify_center().child(nav::button_glyph(&dir, keyboard, b)).into_any_element()
}

/// How many copies of `id` are in the deck (main and extra).
fn in_deck(save: &SaveData, id: CardId) -> usize {
    save.deck.iter().chain(&save.extra).filter(|&&c| c == id).count()
}

/// `rogue`: the open run and Rogue data, to show sigil boosts on cards.
#[allow(clippy::too_many_arguments)]
pub fn render(
    state: &TrunkState,
    save: &SaveData,
    db: &CardDb,
    img_dir: &Path,
    rogue: Option<(&RogueRun, &RogueData)>,
    sigil_dir: &Path,
    glyph_dir: &Path,
    related_view: RelatedView,
    cx: &mut Context<AppView>,
) -> Div {
    let (trunk, count_text) = grid::shown_entries(state, save, db, rogue.map(|(_, d)| d));
    let view = TrunkView { state, save, db, img_dir, rogue, sigil_dir, glyph_dir };
    // The Related panel slides over the trunk column; once it covers it,
    // the trunk's cards leave (out of the highlight's way).
    let related = state.related.as_ref().and_then(|r| related::related_panel(view, r, related_view, cx));
    let covered = state.related.as_ref().is_some_and(|r| r.covers());
    let under = state.related.as_ref().map_or(1.0, |r| (1.0 - r.slid()).clamp(0.0, 1.0));
    let trunk_panel = (!covered).then(|| v_flex().size_full().opacity(0.25 + 0.75 * under).child(grid::trunk_panel(view, &trunk, cx)));
    let info_panel = info::info_panel(view, cx);
    let deck_panel = deck::deck_panel(view, cx);
    let zoom = zoom::zoom_modal(view, cx);

    // An open popup closes on a click anywhere outside it.
    let backdrop = state.popup.is_some().then(|| {
        div()
            .absolute()
            .inset_0()
            .occlude()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _: &MouseDownEvent, _, cx| {
                    with_trunk(this, |t| t.popup = None);
                    cx.notify();
                }),
            )
    });

    let header = h_flex()
        .flex_none()
        .mx(px(MARGIN))
        .mt(px(24.0))
        .h(px(56.0))
        .gap_4()
        .items_center()
        .border_b_1()
        .border_color(theme::cya(0.25))
        .child(cy::ico("inventory_2", 32.0).text_color(theme::cy()))
        .child(cy::glow(|| cy::title("Trunk", 30.0), theme::cy().opacity(0.6)))
        .child(cy::kicker(count_text))
        .children(rogue.and_then(|(run, _)| run.bounty.as_ref()).map(bounty_chip))
        .child(div().flex_1())
        .child(sort_boxes(view, cx))
        .child(nav::button(Target::new("trunk-back"), Btn::new("trunk-back").icon("arrow_back").label("Back").small(), false, cx, |this, _, cx| {
            this.leave_trunk(cx)
        }));

    v_flex()
        .size_full()
        .relative()
        .child(header)
        .child(
            h_flex()
                .flex_1()
                .min_h_0()
                .w_full()
                .px(px(MARGIN))
                .pt(px(16.0))
                .pb(px(14.0))
                .gap(px(18.0))
                .child(v_flex().relative().flex_none().w(px(SIDE_W)).h_full().children(trunk_panel).children(related))
                .child(info_panel)
                .child(deck_panel),
        )
        .children(backdrop)
        .children(zoom)
}
