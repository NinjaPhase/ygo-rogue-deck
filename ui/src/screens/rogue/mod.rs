//! Rogue Mode screens, by the run's stage: choosing a duelist (or, for
//! older runs, the first sigil),
//! opening the starting packs, the run hub, the shop between rounds, and
//! the end of the run.

use character::character_screen;
use choose::{choose_cursed_screen, choose_sigil_screen, set_it_up_screen, starter_screen};
use duel_core::rogue::{RogueData, Stage};
use duel_core::{CardDb, SaveData};
use end::end_screen;
use gpui_kit::*;
use crate::scale::px;
use gpui_kit::base::v_flex;
use path::path_screen;
use ready::{ready_screen, with_status};
use shadow::shadow_screen;
use shop::shop_screen;

use crate::app::AppView;
use crate::paths::Paths;
use crate::screens::pack_open::{self, Opening};
use crate::screens::sigil_fusion::{self, FusionAnim};
use crate::theme;

pub(crate) mod actions;
pub(crate) mod character;
pub(crate) mod choice;
mod choose;
mod end;
pub(crate) mod fusions;
pub(crate) mod path;
pub(crate) mod ready;
pub(crate) mod shadow;
mod shop;
mod sigils;
pub(crate) mod spoils;

pub(crate) use actions::reroll;
pub use sigils::{boosting_sigils, cursed_parts, sigil_icon, skull_mark};

/// How the shop's pack window orders its cards: by rarity (the rarest
/// first), or by one of the Trunk's sorts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PackSort {
    Rarity,
    Trunk(crate::screens::trunk::SortBy),
}

impl PackSort {
    /// Rarity, then the Trunk's sorts (but Newest: a pack's cards weren't
    /// received).
    pub fn all() -> Vec<PackSort> {
        use crate::screens::trunk::SortBy;
        std::iter::once(PackSort::Rarity).chain(SortBy::ALL.into_iter().filter(|&s| s != SortBy::Newest).map(PackSort::Trunk)).collect()
    }

    pub fn label(self) -> &'static str {
        match self {
            PackSort::Rarity => "Rarity",
            PackSort::Trunk(s) => s.label(),
        }
    }

    /// The next sort, round in a circle (Y on a controller).
    pub fn next(self) -> Self {
        let all = Self::all();
        let i = all.iter().position(|&s| s == self).unwrap_or(0);
        all[(i + 1) % all.len()]
    }
}

/// Something in the shop, for the info panel.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ShopItem {
    /// A card, by its place in the offer (a sigil's card may repeat one of
    /// the shop's own).
    Card(usize),
    /// A pack, by its place in the offer.
    Pack(usize),
    /// A sigil id.
    Sigil(String),
    /// The Starter or Structure Deck (Structured Approach).
    Deck,
}

pub struct RogueState {
    pub opening: Option<Opening>,
    /// Takes keyboard input for the opening modal.
    pub focus: FocusHandle,
    pub message: Option<String>,
    /// The shop item shown in the info panel.
    pub hovered: Option<ShopItem>,
    /// The info panel's name, sliding when too long to fit (a marquee),
    /// and since when the item it names has shown (`name_for`).
    pub name_scroll: ScrollHandle,
    pub name_since: Option<std::time::Instant>,
    pub name_for: Option<ShopItem>,
    /// The shop's pack `i` opened to see its cards (Check), the card shown
    /// in its info panel (and since when, for its name's marquee), and
    /// the list's and the text's scrolls.
    pub pack_view: Option<usize>,
    pub pack_card: Option<(duel_core::CardId, duel_core::Rarity)>,
    pub pack_since: Option<std::time::Instant>,
    pub pack_scroll: ScrollHandle,
    pub pack_text: ScrollHandle,
    pub pack_name: ScrollHandle,
    /// The pack window's order (Rarity first; Y steps on) and whether its
    /// list of sorts is open.
    pub pack_sort: PackSort,
    pub pack_sort_open: bool,
    /// The sigil fusion's effect text's scroll.
    pub fusion_text: ScrollHandle,
    pub shop_scroll: ScrollHandle,
    /// The shop info panel's text (the right stick scrolls it).
    pub shop_text: ScrollHandle,
    /// Sigils merging (the fusion modal), until closed.
    pub fusion: Option<FusionAnim>,
    /// Visiting the shop (between rounds).
    pub in_shop: bool,
    /// Choosing guidance for the next duel (the round screen's right pane).
    pub guiding: bool,
    /// Checking sigils with the controller (Y): the highlight moves over
    /// the round screen's sigil grid only.
    pub checking: bool,
    /// The sigil described under the grid (highlighted or under the mouse).
    pub checked: Option<String>,
    /// The duelist shown on the Choose-a-duelist screen (an index into
    /// `RogueData::characters`), and its grid's scroll.
    pub duelist: usize,
    pub duelist_scroll: ScrollHandle,
    /// The Challenge level picked for the run (`None`: the highest the
    /// duelist has unlocked).
    pub challenge: Option<u8>,
    /// The loadout picked for the run (X): 0 is Loadout I.
    pub loadout: usize,
    /// The duelist's relic text.
    pub relic_scroll: ScrollHandle,
    /// SIGIL INFO's text.
    pub info_scroll: ScrollHandle,
    /// Choosing the opponent: the path whose boost sigil is described in
    /// the modal (X).
    pub path_info: Option<usize>,
    /// Card Picker: the set shown, the card picked, and what was typed
    /// (searching every card; Name Changer's archetypes too).
    pub pick_set: Option<String>,
    pub pick_card: Option<duel_core::CardId>,
    /// Card Picker: the card clicked, asking "Are you sure?" before it is
    /// added; the info pane's name marquee (since when) and text scroll.
    pub pick_confirm: Option<duel_core::CardId>,
    pub pick_since: Option<std::time::Instant>,
    pub pick_name: ScrollHandle,
    pub pick_text: ScrollHandle,
    pub pick_search: String,
    pub sets_scroll: ScrollHandle,
    pub cards_scroll: ScrollHandle,
    /// A choice's grid of words (archetypes, Types).
    pub choice_scroll: ScrollHandle,
    /// The archetypes Name Changer offers (worked out once).
    pub archetypes: std::cell::OnceCell<Vec<String>>,
    /// The cursed sigil highlighted on the Choose-a-cursed-sigil screen,
    /// described in the box under the three.
    pub cursed_focus: usize,
    pub cursed_scroll: ScrollHandle,
    /// The card highlighted on Set It Up's screen, and its scroll.
    pub set_it_up_focus: Option<duel_core::CardId>,
    pub set_it_up_scroll: ScrollHandle,
    /// The run-over screen's sigils, when more than fit.
    pub end_sigils: ScrollHandle,
    /// Choosing the opponent with Deck Spyglass: the path whose deck is
    /// shown in the modal (Y).
    pub deck_view: Option<usize>,
    /// The fusion whose recipe a sigil's info shows instead of its text:
    /// the sigil, and which of its fusions (pointed at, or RB).
    pub fusion_focus: Option<(String, usize)>,
    /// The card roulette after a won duel (the run's spoils), while up.
    pub spoils: Option<Box<spoils::Roulette>>,
}

impl RogueState {
    pub fn new(cx: &mut App) -> Self {
        Self {
            opening: None,
            focus: cx.focus_handle(),
            message: None,
            hovered: None,
            name_scroll: ScrollHandle::new(),
            name_since: None,
            name_for: None,
            pack_view: None,
            pack_card: None,
            pack_since: None,
            pack_scroll: ScrollHandle::new(),
            pack_text: ScrollHandle::new(),
            pack_name: ScrollHandle::new(),
            pack_sort: PackSort::Rarity,
            pack_sort_open: false,
            fusion_text: ScrollHandle::new(),
            shop_scroll: ScrollHandle::new(),
            shop_text: ScrollHandle::new(),
            fusion: None,
            in_shop: false,
            guiding: false,
            checking: false,
            checked: None,
            duelist: 0,
            challenge: None,
            loadout: 0,
            duelist_scroll: ScrollHandle::new(),
            relic_scroll: ScrollHandle::new(),
            info_scroll: ScrollHandle::new(),
            path_info: None,
            pick_set: None,
            pick_card: None,
            pick_confirm: None,
            pick_since: None,
            pick_name: ScrollHandle::new(),
            pick_text: ScrollHandle::new(),
            pick_search: String::new(),
            sets_scroll: ScrollHandle::new(),
            cards_scroll: ScrollHandle::new(),
            choice_scroll: ScrollHandle::new(),
            archetypes: std::cell::OnceCell::new(),
            cursed_focus: 0,
            cursed_scroll: ScrollHandle::new(),
            set_it_up_focus: None,
            set_it_up_scroll: ScrollHandle::new(),
            end_sigils: ScrollHandle::new(),
            deck_view: None,
            fusion_focus: None,
            spoils: None,
        }
    }

    /// Start checking sigils (Y on the round screen), if there are any.
    pub fn start_check(&mut self, save: &SaveData) {
        let on_round_screen = !self.in_shop && !self.guiding && self.opening.is_none() && self.fusion.is_none();
        if let Some(r) = save.rogue.as_ref().filter(|r| on_round_screen && r.stage == Stage::Ready && !r.choice_pending() && !r.sigils.is_empty()) {
            self.checking = true;
            // Described at once: the first row is where the highlight lands.
            self.checked = r.sigils.first().cloned();
        }
    }

    /// Stop checking sigils (B).
    pub fn stop_check(&mut self) {
        self.checking = false;
        self.checked = None;
    }

    /// Leave the shop for the round screen.
    pub fn leave_shop(&mut self) {
        self.in_shop = false;
        self.hovered = None;
    }

    /// Close the fusion modal, once its Close button is enabled.
    pub fn close_fusion(&mut self) {
        if self.fusion.as_ref().is_some_and(FusionAnim::can_close) {
            // The next fusion the same gain completed, if any.
            self.fusion = self.fusion.take().and_then(|f| f.fusion.then).map(|f| FusionAnim::new(*f));
            self.fusion_text.set_offset(point(px(0.0), px(0.0)));
        }
    }
}

pub fn render(
    state: &RogueState,
    profile: &duel_core::rogue::Profile,
    save: &SaveData,
    db: &CardDb,
    data: &RogueData,
    dirs: &Paths,
    roulette: crate::settings::RouletteMode,
    window: &mut Window,
    cx: &mut Context<AppView>,
) -> Div {
    let Some(run) = &save.rogue else { return div() };
    // A sigil's choice waits: it comes first (over the shop too).
    let pending = run.pending_choice().filter(|_| choice::showing(save));
    let body = match &run.stage {
        _ if pending.is_some() => choice::choice_screen(state, run, pending.expect("checked"), db, data, dirs, cx),
        Stage::ChooseCharacter => character_screen(state, profile, db, data, dirs, cx),
        Stage::ChooseSigil { offers } => choose_sigil_screen(offers, run, data, &dirs.sigils, cx),
        // After a won Shadow Duel: a cursed sigil must be taken first.
        Stage::Ready if run.cursed_offer.is_some() => choose_cursed_screen(state, run, data, &dirs.sigils, cx),
        // After a won duel (and its cursed sigil): the card roulette.
        _ if spoils::pending(run) => spoils::spoils_screen(state.spoils.as_deref(), save, db, dirs, roulette, window, cx),
        Stage::Ready if run.set_it_up_pending() => set_it_up_screen(state, save, db, &dirs.img, cx),
        Stage::StarterPacks => starter_screen(run, db, data, cx),
        Stage::Ready | Stage::Shop(_) if state.in_shop && save.shop_offer().is_some() => {
            with_status(run, save, data, shop_screen(state, save, db, data, dirs, cx))
        }
        Stage::Ready if state.guiding && run.is_shadow(data) => shadow_screen(state, save, run, db, data, dirs, cx),
        Stage::Ready if state.guiding && run.paths(data).len() > 1 => path_screen(state, run, db, data, dirs, cx),
        Stage::Ready | Stage::Shop(_) => with_status(run, save, data, ready_screen(state, save, db, data, dirs, cx)),
        Stage::Won | Stage::Lost => end_screen(state, save, db, data, dirs, cx),
    };
    let modal = state
        .opening
        .as_ref()
        .map(|o| pack_open::render(o, &state.focus, db, &dirs.img, &dirs.cover(), window, cx));
    let fusion = state.fusion.as_ref().map(|f| sigil_fusion::render(f, data, &dirs.sigils, &state.fusion_text, window, cx));
    // Card Picker's "Are you sure?".
    let pick_confirm = pending.and_then(|_| choice::confirm_modal(state, db, dirs, cx));
    // The shop's Check on a pack: its cards.
    let pack_view = save.shop_offer().filter(|_| state.in_shop).and_then(|o| shop::pack_modal(state, o, db, data, dirs, cx));
    div()
        .relative()
        .size_full()
        .text_color(theme::fg())
        .child(
            v_flex()
                .size_full()
                .child(body)
                .children(state.message.clone().filter(|_| !state.guiding).map(|m| div().px(px(theme::MENU_LEFT)).py_2().text_sm().text_color(rgb(theme::RED)).child(m))),
        )
        .children(pack_view)
        .children(pick_confirm)
        .children(modal)
        .children(fusion)
}
