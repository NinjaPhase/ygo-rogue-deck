//! The app: one view (`AppView`) holding the screen that's up, the open
//! save and what every screen shares. Its methods are split by concern:
//! menus and saves (`flow`), duels (`duel`), input (`input`, `controls`),
//! settings (`prefs`), screen changes (`transition`) and duel logs
//! (`telemetry`). The screens draw in `crate::screens`.

use std::sync::Arc;
use duel_core::plat::time::Instant;

use duel_core::log;
use duel_core::rogue::{self, RogueData};
use duel_core::save::SaveStore;
use duel_core::{CardDb, CardRef, Mode, SaveData, StartKind};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use crate::scale::px;
use gpui_kit::component::ActiveTheme;

use crate::battle::Battle;
use crate::gamepad::PadButton;
use crate::paths::{self, Paths};
use crate::scene::{HUMAN, Renderer};
use crate::screens::pack_open::Opening;
use crate::screens::rogue::RogueState;
use crate::screens::settings::Section;
use crate::screens::shop::{self, ShopState};
use crate::screens::trunk::{self, SortBy, TrunkFilter, TrunkState};
use crate::screens::vs_intro::{self, VsIntro};
use crate::screens;
use crate::settings::Settings;
use crate::sound::{Audio, Bgm, Sfx};
use crate::theme;
use crate::widgets::backdrop;
use crate::widgets::nav::{self, PadNav};

#[cfg(feature = "control")]
mod control;
mod controls;
mod duel;
mod flow;
mod input;
mod pack;
mod prefs;
#[cfg(feature = "seed")]
mod seed;
pub(crate) mod telemetry;
mod transition;

use telemetry::telemetry_file;

/// Builds a duel from the decks and config a duel would start with (see
/// [`AppView::seed_board`]).
pub(crate) type BoardBuilder = Box<dyn FnOnce(CardDb, [Vec<duel_core::CardId>; 2], duel_core::DuelConfig) -> Result<duel_core::Duel, String>>;
use transition::{POP_GAP, WIPE, wipe};

/// Story Mode's data (`paths::story_dir`).
fn load_story_data() -> Result<Arc<duel_core::story::StoryData>, String> {
    let dir = paths::story_dir();
    duel_core::story::StoryData::load(&dir).map(Arc::new).map_err(|e| format!("Story data ({}): {e}", dir.display()))
}

/// Rogue Mode's data (`paths::rogue_dir`).
fn load_rogue_data() -> Result<Arc<RogueData>, String> {
    let dir = paths::rogue_dir();
    RogueData::load(&dir).map(Arc::new).map_err(|e| format!("Rogue data ({}): {e}", dir.display()))
}

/// Spirit Mode's data: its own sigils and Spirits on Rogue Mode's run
/// (`paths::spirit_dir`).
fn load_spirit_data() -> Result<Arc<RogueData>, String> {
    let dir = paths::spirit_dir();
    RogueData::load_spirit(paths::rogue_dir(), &dir).map(Arc::new).map_err(|e| format!("Spirit data ({}): {e}", dir.display()))
}

/// A seed from the clock.
pub fn now_seed() -> u64 {
    duel_core::plat::time::SystemTime::now()
        .duration_since(duel_core::plat::time::UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0)
}

pub(crate) enum Screen {
    /// Checking for, downloading and installing an update, on boot.
    Update(crate::updater::Job),
    /// Pick Story or Rogue Mode.
    Title { error: Option<String> },
    /// The profile's Duel Spirits, sigils and achievements.
    Collection(screens::collection::CollectionState),
    /// Display options.
    Settings(Section),
    /// The mode's save slots.
    Slots {
        mode: Mode,
        /// The slot whose Delete is waiting for confirmation.
        confirm_delete: Option<usize>,
        error: Option<String>,
    },
    /// Choosing how a new save starts (Story: `starter`, the Initial
    /// Deck highlighted).
    NewSave { mode: Mode, slot: usize, start: StartKind, starter: usize },
    /// Story Mode's character select: who to duel.
    StorySelect(screens::story::SelectState),
    /// Story Mode's card roulette after a won duel.
    StorySpoils(screens::rogue::spoils::StorySpoilsState),
    /// The open save's menu.
    Hub { notice: Option<String> },
    Trunk(TrunkState),
    Shop(ShopState),
    /// A Rogue run's screens (by the run's stage).
    Rogue(RogueState),
    /// The VS screen before a Rogue duel (holding the duel).
    Versus(Box<VsIntro>),
    Battle(Box<Battle>),
    /// Duelists just unlocked, one screen each.
    Unlock(Box<screens::unlock::UnlockState>),
}

/// Cache key for the rendered scene.
pub(crate) type FrameKey = (u64, Option<CardRef>, Option<CardRef>, Vec<CardRef>, usize, usize, String);

pub struct AppView {
    pub(crate) screen: Screen,
    /// Toasts asked for where the app isn't to hand (see [`AppView::toast`]),
    /// shown on the next frame.
    pub(crate) toasts: Vec<(crate::widgets::toast::ToastKind, String)>,
    pub(crate) store: SaveStore,
    /// The open save (Hub, Trunk, Shop and Battle screens).
    pub(crate) save: Option<SaveData>,
    /// The card database, loaded once.
    pub(crate) db: Option<Arc<CardDb>>,
    /// Rogue Mode's sigils and opponents (or why they could not be read).
    pub(crate) rogue_data: Result<Arc<RogueData>, String>,
    /// Spirit Mode's. Read either through [`AppView::rogue_data`] (the open
    /// save's) or [`AppView::data_for`].
    pub(crate) spirit_data: Result<Arc<RogueData>, String>,
    /// Story Mode's Initial Decks and duelists (or why they could not be read).
    pub(crate) story_data: Result<Arc<duel_core::story::StoryData>, String>,
    /// The image folders.
    pub(crate) paths: Paths,
    /// Steps of the duel on screen last written to the save (quick-save).
    pub(crate) saved_steps: Option<usize>,
    /// The settings in effect (changes show at once).
    pub(crate) settings: Settings,
    /// The settings as last saved (the pause pane's Back returns to them).
    pub(crate) saved_settings: Settings,
    /// Coins earned by the duel on screen, row by row, once it is recorded.
    pub(crate) reward: Option<rogue::Scorecard>,
    /// A note under the scorecard (set with `reward`): the deck minimum
    /// went up after a boss.
    pub(crate) reward_notice: Option<String>,
    /// Duelists the profile has opened (ids) whose unlock screen is still
    /// to come: after the Victory scorecard while the run goes on, else
    /// after Finish run.
    pub(crate) pending_unlocks: Vec<String>,
    /// A Rogue run's LP after the duel (carried, healed).
    pub(crate) reward_lp: Option<String>,
    /// The victory screen's heading lines (round · kind, who fell when),
    /// and when it opened (its rows tally in).
    pub(crate) reward_meta: Option<(String, String, bool)>,
    pub(crate) reward_at: Option<Instant>,
    /// The win modal's scorecard table.
    pub(crate) reward_scroll: ScrollHandle,
    /// The duel's card info panel's text.
    pub(crate) detail_scroll: ScrollHandle,
    /// A duel prompt's list (the chain, card names, cards to pick).
    pub(crate) prompt_scroll: ScrollHandle,
    /// The duel's card list (a Graveyard, cards to pick from a pile).
    pub(crate) list_scroll: ScrollHandle,
    /// The duel's pick grid's scroll, and which pick (and tab) it shows.
    pub(crate) pick_scroll: ScrollHandle,
    pub(crate) pick_shown: Option<String>,
    /// The duel's sigil drawer's list.
    pub(crate) sigil_scroll: ScrollHandle,
    /// The duel information screen's step list, the step shown in full,
    /// its information tab, and the step the list was last scrolled to.
    pub(crate) log_scroll: ScrollHandle,
    pub(crate) log_detail_scroll: ScrollHandle,
    pub(crate) info_scroll: ScrollHandle,
    pub(crate) log_shown: Option<(usize, usize)>,
    /// The card `detail_scroll` was last scrolled for (a new card's text
    /// starts at the top).
    detail_for: Option<duel_core::CardId>,
    /// The info panel's name (a marquee when it doesn't fit), and when its
    /// card came up (a new one starts with the wait).
    pub(crate) detail_name_scroll: ScrollHandle,
    pub(crate) detail_since: Option<Instant>,
    pub(crate) renderer: Option<Renderer>,
    pub(crate) frame: Option<(FrameKey, Arc<RenderImage>)>,
    /// The duel's overlayer, drawn with that frame (see `scene::Frame::over`).
    pub(crate) over_frame: Option<Arc<RenderImage>>,
    /// The last frame had cards in motion: draw again next frame.
    pub(crate) animating: bool,
    /// Logical window size used for the last frame (for mouse picking).
    pub(crate) view_size: (f32, f32),
    /// Keeps the auto-advance loop alive; dropping it cancels the loop.
    pub(crate) _ticker: Option<Task<()>>,
    /// Following the update on boot.
    pub(crate) _update: Option<Task<()>>,
    pub(crate) audio: Audio,
    /// Which screen was drawn last (to start the page wipe on a change)
    /// and when the wipe started.
    pub(crate) last_screen: String,
    pub(crate) wipe_at: Option<Instant>,
    /// When the screen last changed (things enter after it).
    pub(crate) screen_at: Instant,
    /// A scenario's duel is shown as a Shadow Duel.
    pub(crate) scenario_shadow: bool,
    /// `duel_ui seed`: lays out the board of the next duel to start, in
    /// place of a fresh deal.
    pub(crate) seed_board: Option<BoardBuilder>,
    /// `duel_ui seed`: the duel starts whatever the deck rules say, and one
    /// on a laid-out board is never quick-saved (its record doesn't
    /// replay to it).
    pub(crate) seeded: bool,
    /// `duel_ui seed`: the seed file (its `seed` filled in when it was left
    /// out), for the pause menu's Restart.
    #[cfg(feature = "seed")]
    pub(crate) seed_file: Option<serde_json::Value>,
    /// `duel_ui seed`: the seed file's path; the pause menu's Seeds lists
    /// the seeds beside it.
    #[cfg(feature = "seed")]
    pub(crate) seed_path: Option<std::path::PathBuf>,
    /// The pause menu's Seeds: each seed file there and its name, read when
    /// the list opens, and why the last one picked couldn't be opened.
    #[cfg(feature = "seed")]
    pub(crate) seed_list: Vec<(std::path::PathBuf, String)>,
    #[cfg(feature = "seed")]
    pub(crate) seed_error: Option<String>,
    pub(crate) no_quicksave: bool,
    /// Entrances on this screen already given their pop-in sound, and when
    /// the last one played.
    pub(crate) popped: u32,
    pub(crate) pop_at: Option<Instant>,
    /// What was highlighted last frame (a new highlight makes a sound).
    /// (Also whether the controller was in use: switching makes no sound.)
    pub(crate) last_hot: (Option<String>, bool),
    /// Feeds controller input to the view.
    pub(crate) _pad: Option<Task<()>>,
    /// Holds keyboard focus when nothing else does, so the keys that stand
    /// in for a controller always arrive.
    pub(crate) root_focus: Option<FocusHandle>,
    /// Where the controller's highlight should go once that element is on
    /// screen (the first target of a choice that just started).
    pub(crate) pending_focus: Option<ElementId>,
    /// When the current target choice started (its targets pulse).
    pub(crate) pulse_start: Option<Instant>,
    /// The trunk's and the deck's sorts and the filters, kept between visits.
    pub(crate) trunk_prefs: (SortBy, SortBy, TrunkFilter),
    /// The Rogue profile: each duelist's Challenge levels beaten.
    pub(crate) profile: duel_core::rogue::Profile,
    /// The achievements earned (ids), as last looked: a new one gets a toast.
    pub(crate) earned: std::collections::BTreeSet<String>,
    /// Whether sigils seen are written to the profile (not in scenario runs,
    /// which share the player's saves folder).
    keep_seen: bool,
    /// Y is held on the trunk; `true` once the hold opened the sort list.
    pub(crate) y_hold: Option<bool>,
    /// Opens the sort list when Y has been held long enough.
    pub(crate) _y_timer: Option<Task<()>>,
    /// A or B held in a duel (for the chain modes), until released.
    pub(crate) chain_hold: Option<PadButton>,
    pub(crate) _chain_timer: Option<Task<()>>,
    /// This install's id and whether duel logs are sent
    /// (in `saves/settings.txt`).
    pub(crate) telemetry: log::Telemetry,
}

impl AppView {
    pub fn new() -> Self {
        Self::with_audio(Audio::new(&paths::sound_dir()))
    }

    /// For `duel_ui scenario --headed`: no sound and no controller.
    #[cfg(feature = "scenario")]
    pub(crate) fn for_scenarios() -> Self {
        let mut view = Self::with_audio(Audio::silent());
        // Controllers are never read (`start_pad` sees one is running).
        view._pad = Some(Task::ready(()));
        view.keep_seen = false;
        view
    }

    fn with_audio(audio: Audio) -> Self {
        let mut view = Self {
            screen: Screen::Title { error: None },
            store: SaveStore::new(paths::saves_dir()),
            save: None,
            db: None,
            rogue_data: load_rogue_data(),
            spirit_data: load_spirit_data(),
            story_data: load_story_data(),
            paths: Paths::from_env(),
            saved_steps: None,
            settings: Settings::default(),
            saved_settings: Settings::default(),
            reward: None,
            reward_notice: None,
            pending_unlocks: Vec::new(),
            reward_lp: None,
            reward_meta: None,
            reward_at: None,
            reward_scroll: ScrollHandle::new(),
            detail_scroll: ScrollHandle::new(),
            prompt_scroll: ScrollHandle::new(),
            list_scroll: ScrollHandle::new(),
            pick_scroll: ScrollHandle::new(),
            pick_shown: None,
            sigil_scroll: ScrollHandle::new(),
            log_scroll: ScrollHandle::new(),
            log_detail_scroll: ScrollHandle::new(),
            info_scroll: ScrollHandle::new(),
            log_shown: None,
            detail_for: None,
            detail_name_scroll: ScrollHandle::new(),
            detail_since: None,
            toasts: Vec::new(),
            renderer: None,
            frame: None,
            over_frame: None,
            animating: false,
            view_size: (1.0, 1.0),
            _ticker: None,
            _update: None,
            audio,
            last_screen: String::new(),
            wipe_at: None,
            screen_at: Instant::now(),
            scenario_shadow: false,
            seed_board: None,
            seeded: false,
            #[cfg(feature = "seed")]
            seed_file: None,
            #[cfg(feature = "seed")]
            seed_path: None,
            #[cfg(feature = "seed")]
            seed_list: Vec::new(),
            #[cfg(feature = "seed")]
            seed_error: None,
            no_quicksave: false,
            popped: 0,
            pop_at: None,
            last_hot: (None, false),
            _pad: None,
            root_focus: None,
            pending_focus: None,
            pulse_start: None,
            trunk_prefs: Default::default(),
            profile: SaveStore::new(paths::saves_dir()).load_profile().unwrap_or_default(),
            earned: Default::default(),
            keep_seen: true,
            y_hold: None,
            _y_timer: None,
            chain_hold: None,
            _chain_timer: None,
            telemetry: log::Telemetry::load_or_create(&telemetry_file()),
        };
        crate::screens::rogue::fusions::load_seen(&view.profile);
        view.settle_achievements();
        let settings = Settings::load();
        view.saved_settings = settings;
        view.apply_settings(settings);
        view
    }

    /// A seeded duel, which the pause menu's Restart takes back to its seed.
    pub(crate) fn can_restart(&self) -> bool {
        #[cfg(feature = "seed")]
        return self.seed_file.is_some();
        #[cfg(not(feature = "seed"))]
        false
    }

    /// Without the `seed` feature there is no seed to go back to.
    #[cfg(not(feature = "seed"))]
    pub(crate) fn restart_seed(&mut self, _cx: &mut Context<Self>) {}

    pub(crate) fn battle_mut(&mut self) -> Option<&mut Battle> {
        match &mut self.screen {
            Screen::Battle(b) => Some(b),
            _ => None,
        }
    }

    pub(crate) fn trunk_mut(&mut self) -> Option<(&mut TrunkState, &mut SaveData)> {
        match (&mut self.screen, &mut self.save) {
            (Screen::Trunk(t), Some(s)) => Some((t, s)),
            _ => None,
        }
    }

    pub(crate) fn shop_mut(&mut self) -> Option<(&mut ShopState, &mut SaveData)> {
        match (&mut self.screen, &mut self.save) {
            (Screen::Shop(t), Some(s)) => Some((t, s)),
            _ => None,
        }
    }

    pub(crate) fn rogue_mut(&mut self) -> Option<(&mut RogueState, &mut SaveData)> {
        match (&mut self.screen, &mut self.save) {
            (Screen::Rogue(t), Some(s)) => Some((t, s)),
            _ => None,
        }
    }

    /// The pack-opening modal's slot on the current screen.
    pub(crate) fn opening_mut(&mut self) -> Option<&mut Option<Opening>> {
        match &mut self.screen {
            Screen::Shop(s) => Some(&mut s.opening),
            Screen::Rogue(s) => Some(&mut s.opening),
            _ => None,
        }
    }

    /// The card database, loading it the first time.
    pub(crate) fn card_db(&mut self) -> Result<Arc<CardDb>, String> {
        if let Some(db) = &self.db {
            return Ok(db.clone());
        }
        let db = paths::load_db()?;
        if db.is_empty() {
            return Err("the card database is empty".into());
        }
        // The runs offer only what works with these cards.
        for data in [&mut self.rogue_data, &mut self.spirit_data] {
            if let Ok(d) = data {
                let mut gated = (**d).clone();
                gated.gate(&db);
                *data = Ok(Arc::new(gated));
            }
        }
        let db = Arc::new(db);
        self.db = Some(db.clone());
        Ok(db)
    }

    /// Why Rogue Mode (or Spirit Mode) can't be opened (`None`: it can): it is Under
    /// Construction while no duelist's cards and relic all work, or no
    /// opponent's deck for the first duel does (see `RogueData::gate`).
    /// Loads the card database.
    pub(crate) fn rogue_closed(&mut self, mode: Mode) -> Option<String> {
        if let Err(e) = self.card_db() {
            return Some(e);
        }
        // Unreadable data is reported where it is used, as before.
        let data = self.data_for(mode).ok()?;
        (!data.runs_open()).then(|| {
            format!("{} is Under Construction: no duelist's cards and relic all work in the new duel engine yet.", mode.name())
        })
    }

    /// Rogue Mode's data, or why it could not be read.
    /// Choosing the opponent: the path whose card the controller highlights.
    pub(crate) fn focused_path(&self, cx: &App) -> Option<usize> {
        let data = self.rogue_data().ok()?;
        let n = self.save.as_ref()?.rogue.as_ref()?.paths(&data).len();
        crate::screens::rogue::path::focused_path(cx.global::<crate::widgets::nav::PadNav>(), n)
    }

    /// On a Shadow Duel's boss screen (Duel pressed before a Shadow Duel).
    pub(crate) fn shadow_guiding(&self) -> bool {
        let Screen::Rogue(r) = &self.screen else { return false };
        let Ok(data) = self.rogue_data() else { return false };
        r.guiding && self.save.as_ref().and_then(|s| s.rogue.as_ref()).is_some_and(|run| run.is_shadow(&data))
    }

    /// On Set It Up's card screen.
    pub(crate) fn set_it_up_pending(&self) -> bool {
        self.save.as_ref().and_then(|s| s.rogue.as_ref()).is_some_and(|r| r.cursed_offer.is_none() && r.set_it_up_pending())
    }

    /// On the Choose-a-cursed-sigil screen: its rerolls left.
    pub(crate) fn cursed_rerolls(&self) -> Option<u32> {
        let Screen::Rogue(_) = &self.screen else { return None };
        let run = self.save.as_ref()?.rogue.as_ref()?;
        run.cursed_offer.as_ref().filter(|_| run.stage == duel_core::rogue::Stage::Ready).map(|o| o.rerolls_left)
    }

    /// The run data of `mode`'s saves.
    pub(crate) fn data_for(&self, mode: Mode) -> Result<Arc<RogueData>, String> {
        if mode == Mode::Spirit { self.spirit_data.clone() } else { self.rogue_data.clone() }
    }

    /// The open save's run data (Rogue Mode's with none open), or why it
    /// could not be read.
    pub(crate) fn rogue_data(&self) -> Result<Arc<RogueData>, String> {
        self.data_for(self.save.as_ref().map_or(Mode::Rogue, |s| s.mode))
    }
}

impl AppView {
    /// Show a toast (on the next frame).
    pub(crate) fn toast(&mut self, kind: crate::widgets::toast::ToastKind, text: impl Into<String>) {
        self.toasts.push((kind, text.into()));
    }
}

impl Render for AppView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // The profiler (F3): the frame before is over; this one is timed.
        duel_core::prof::end_frame();
        let _frame = duel_core::prof::span(duel_core::prof::FRAME_SPAN);
        crate::scale::update(window);
        cx.global_mut::<PadNav>().force_glyphs = self.settings.pad_glyphs;
        cx.global_mut::<PadNav>().duel_keys = matches!(self.screen, Screen::Battle(_));
        // Sigils whose pictures were drawn for the first time (the last
        // frame): kept in the profile, for every run and save slot.
        if let Some(seen) = crate::screens::rogue::fusions::take_seen().filter(|_| self.keep_seen) {
            self.profile.seen_sigils = seen;
            let _ = self.store.save_profile(&self.profile);
            self.note_earned();
        }
        // Sounds of effects that started, and the music for the moment.
        let now = Instant::now();
        {
            let _s = duel_core::prof::span("record_duel");
            self.record_duel();
        }
        // The info panel's ATK/DEF for a card the human could play.
        if let Some(b) = self.battle_mut() {
            let _s = duel_core::prof::span("battle.preview");
            b.refresh_preview();
        }
        if let Screen::Battle(b) = &self.screen
            && b.detail != self.detail_for
        {
            self.detail_for = b.detail;
            self.detail_since = Some(Instant::now());
            self.detail_scroll.set_offset(point(px(0.0), px(0.0)));
            self.sigil_scroll.set_offset(point(px(0.0), px(0.0)));
        }
        // The shop's info panel names another item: its name's marquee
        // starts over.
        if let Screen::Rogue(r) = &mut self.screen
            && r.hovered != r.name_for
        {
            r.name_for = r.hovered.clone();
            r.name_since = Some(Instant::now());
            r.name_scroll.set_offset(point(px(0.0), px(0.0)));
        }
        if matches!(&self.screen, Screen::Versus(v) if v.done()) {
            self.finish_versus(cx);
        }
        let bgm = match &mut self.screen {
            Screen::Update(_)
            | Screen::Title { .. }
            | Screen::Collection(_)
            | Screen::Settings(_)
            | Screen::Slots { .. }
            | Screen::NewSave { .. }
            | Screen::Hub { .. }
            | Screen::StorySelect(_) => Bgm::Menu,
            Screen::StorySpoils(_) => Bgm::Deck,
            Screen::Trunk(_) => Bgm::Deck,
            // The run's music plays on until the duel's starts.
            Screen::Versus(v) => {
                if v.take_punch() {
                    self.audio.play(Sfx::Summon);
                }
                Bgm::Deck
            }
            Screen::Rogue(_) | Screen::Shop(_) | Screen::Unlock(_) => Bgm::Deck,
            Screen::Battle(b) => {
                b.fx.update(now);
                for s in b.fx.take_sounds() {
                    self.audio.play(s);
                }
                for (s, gain, rate) in b.fx.take_mixed() {
                    self.audio.play_with(s, rate, gain, 0.0, false);
                }
                // One looped track for the whole duel (picked at its start).
                match b.duel.result {
                    Some(duel_core::DuelResult::Win { winner, .. }) if !b.fx.busy() => {
                        if winner == HUMAN { Bgm::Win } else { Bgm::Lose }
                    }
                    _ => Bgm::Duel,
                }
            }
        };
        // The pack opening (shop and Rogue): its reveal, sounds and cards.
        self.tick_opening(window);
        // The card roulette after a won duel: its reels, sounds and 3D layer.
        screens::rogue::spoils::tick(self, window);
        // The Related panel has slid away.
        if let Screen::Trunk(t) = &mut self.screen
            && t.related.as_ref().is_some_and(|r| r.gone())
        {
            t.related = None;
        }
        self.audio.set_bgm(bgm);
        self.audio.poll();
        self.start_pad(window, cx);
        // Elements the controller can reach are registered anew each frame.
        cx.global::<PadNav>().begin_frame();
        let shadow = self.shadow_screen();
        theme::set_shadow(shadow);
        let key = self.screen_key();
        if key != self.last_screen {
            // No wipe for the very first screen.
            if !self.last_screen.is_empty() {
                self.wipe_at = Some(now);
                self.audio.play(Sfx::Whoosh);
            }
            self.last_screen = key;
            self.screen_at = now;
            self.popped = 0;
        }
        let age = now.duration_since(self.screen_at).as_secs_f32();
        theme::set_screen_age(age);
        let wipe_t = self.wipe_at.map(|at| now.duration_since(at).as_secs_f32()).filter(|&t| t < WIPE);
        if wipe_t.is_none() {
            self.wipe_at = None;
        }
        let body = match &self.screen {
            Screen::Update(job) => screens::update::render(job, age, cx),
            Screen::Title { error } => {
                let e = error.clone();
                let asks = self.asks_to_send();
                self.render_title(e.as_ref(), cx).children(asks.then(|| screens::consent::popup(cx)))
            }
            Screen::Collection(s) => match (self.data_for(Mode::Rogue), self.data_for(Mode::Spirit)) {
                (Ok(rogue), Ok(spirit)) => screens::collection::render(s, &self.profile, &rogue, &spirit, &self.achievements(), &self.paths, cx),
                _ => div(),
            },
            &Screen::Settings(sec) => {
                screens::settings::settings_screen(sec, &self.settings, window.is_fullscreen(), self.telemetry.enabled, cx)
            }
            Screen::Slots { mode, confirm_delete, error } => {
                let (m, c, e) = (*mode, *confirm_delete, error.clone());
                self.render_slots(m, c, e.as_ref(), cx)
            }
            &Screen::NewSave { mode: Mode::Story, slot, starter, .. } => self.render_story_new_save(slot, starter, cx),
            &Screen::NewSave { mode, slot, start, .. } => self.render_new_save(mode, slot, start, cx),
            Screen::StorySelect(s) => self.render_story_select(s, cx),
            Screen::StorySpoils(s) => match (&self.save, &self.db) {
                (Some(save), Some(db)) => screens::rogue::spoils::spoils_screen(
                    s.roulette.as_deref(),
                    save,
                    db,
                    &self.paths,
                    self.settings.roulette,
                    window,
                    cx,
                )
                .children(s.message.clone().map(|m| div().absolute().bottom_4().left_4().text_color(theme::c(theme::RED)).child(m))),
                _ => div(),
            },
            Screen::Hub { notice } => {
                let n = notice.clone();
                self.render_hub(n.as_ref(), cx)
            }
            Screen::Trunk(t) => match (&self.save, &self.db) {
                (Some(save), Some(db)) => {
                    let data = self.rogue_data().ok();
                    let rogue = save.rogue.as_ref().zip(data.as_deref());
                    let view = self.settings.related_view;
                    trunk::render(t, save, db, &self.paths.img, rogue, &self.paths.sigils, &self.paths.glyphs, view, cx)
                }
                _ => div(),
            },
            Screen::Shop(t) => match (&self.save, &self.db) {
                (Some(save), Some(db)) => {
                    let cover = self.paths.cover();
                    shop::render(t, save, db, &self.paths.img, &self.paths.packs, &self.paths.glyphs, &cover, window, cx)
                }
                _ => div(),
            },
            Screen::Rogue(r) => match (&self.save, &self.db, &self.rogue_data()) {
                (Some(save), Some(db), Ok(data)) => {
                    screens::rogue::render(r, &self.profile, save, db, data, &self.paths, self.settings.roulette, window, cx)
                }
                (_, _, Err(e)) => div().p_4().text_color(gpui_kit::red()).child(e.clone()),
                _ => div(),
            },
            Screen::Versus(v) => div().size_full().child(vs_intro::render(v, window, cx)),
            Screen::Unlock(u) => match (&self.db, &self.data_for(u.mode)) {
                (Some(db), Ok(data)) => screens::unlock::render(u, &self.profile, db, data, &self.paths, cx),
                _ => div(),
            },
            Screen::Battle(_) => {
                let _s = duel_core::prof::span("battle.ui");
                self.render_battle(window, cx)
            }
        };
        // A pop as each menu entry enters. Entries starting close together
        // share one, and entries that appear once the screen has settled
        // (a menu opening) make none.
        let begun = theme::entrances_begun();
        if age < theme::ENTRANCE_SECS && begun > self.popped {
            if self.pop_at.is_none_or(|at| now.duration_since(at) >= POP_GAP) {
                self.audio.play(Sfx::PopIn);
                self.pop_at = Some(now);
            }
            self.popped = begun;
        }
        // A tick as the highlight moves onto another button (not as a new
        // screen puts it on its first one).
        let hot = (cx.global::<PadNav>().hot_key(), cx.global::<PadNav>().gamepad());
        let moved = hot.1 == self.last_hot.1 && hot.0 != self.last_hot.0 && hot.0.is_some();
        if moved && age > theme::ENTRANCE_START {
            self.audio.play(Sfx::Select);
        }
        self.last_hot = hot;
        let nav = cx.global::<PadNav>();
        // Always shown: controller glyphs while a controller is what's in
        // use (or the setting asks), key caps otherwise.
        let glyphs = nav.glyphs();
        let ribbon = nav::ribbon(&self.paths.glyphs, nav.sony, !glyphs, nav.duel_keys, &self.pad_controls(nav));
        // The menu backdrop drifts and the title's cards float for as long as
        // they're up (the duel's scene draws its own frames); not while the
        // window is in the background.
        let battle = matches!(self.screen, Screen::Battle(_));
        if !battle {
            crate::scene::place(None);
        }
        // In the duel: the info panel's name sliding (too long to fit).
        let name_slides = battle && crate::widgets::marquee::overflows(&self.detail_name_scroll);
        let idle_fx = (!battle || name_slides) && window.is_window_active();
        if nav.animating.get() || wipe_t.is_some() || age < theme::ENTRANCE_SECS || idle_fx {
            window.request_animation_frame();
        }
        // The duel's scene fills the window under the ribbon; other screens
        // end above it.
        let content_bottom = if battle { 0.0 } else { nav::RIBBON_H };
        // The BOSS PROTOCOL marquee: Shadow Duel screens, not a lost run's
        // (red too) nor the duel, which has its own Shadow Duel look.
        let lost = self.save.as_ref().and_then(|s| s.rogue.as_ref()).is_some_and(|r| r.stage == rogue::Stage::Lost);
        let marquee = shadow && !battle && !lost;
        // Any real mouse movement or click hands control back to the mouse,
        // wherever it happens (overlays occlude the root's own listeners).
        let view = cx.entity().downgrade();
        let mouse_watch = canvas(
            |_, _, _| {},
            move |_, _, window, _| {
                let v = view.clone();
                window.on_mouse_event(move |ev: &MouseMoveEvent, phase, _, cx| {
                    if phase == DispatchPhase::Capture {
                        let _ = v.update(cx, |this, cx| this.mouse_seen(ev.position, false, cx));
                    }
                });
                window.on_mouse_event(move |ev: &MouseDownEvent, phase, _, cx| {
                    if phase == DispatchPhase::Capture {
                        let _ = view.update(cx, |this, cx| this.mouse_seen(ev.position, true, cx));
                    }
                });
            },
        )
        .absolute()
        .size_0();
        // Keys reach the root unless the pack-opening modal holds focus. A
        // closed modal can leave focus on a handle nothing draws any more,
        // which would swallow every key.
        let modal_open = matches!(self.opening_mut(), Some(Some(_)));
        let root_focus = self.root_focus.get_or_insert_with(|| cx.focus_handle()).clone();
        if !modal_open && !root_focus.is_focused(window) {
            root_focus.focus(window, cx);
        }
        for (kind, text) in std::mem::take(&mut self.toasts) {
            crate::widgets::toast::push(cx, kind, text);
        }
        let toasts = crate::widgets::toast::layer(window, cx);
        div()
            .size_full()
            .relative()
            .track_focus(&root_focus)
            .on_key_down(cx.listener(|this, ev: &KeyDownEvent, window, cx| this.on_key(ev, window, cx)))
            .on_key_up(cx.listener(|this, ev: &KeyUpEvent, window, cx| this.on_key_up(ev, window, cx)))
            .when(!(battle && crate::scene::on_page()), |d| d.bg(cx.theme().background))
            .text_color(cx.theme().foreground)
            .font_family(theme::MONO)
            .children((!battle).then(|| {
                let bg = self.paths.ui_img.join(if shadow { "bg_shadow.png" } else { "bg.png" });
                backdrop::backdrop(bg, shadow)
            }))
            .child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .right_0()
                    .bottom(px(content_bottom))
                    .child(body),
            )
            .children(marquee.then(|| backdrop::shadow_marquee(nav::RIBBON_H)))
            .children(wipe_t.map(wipe))
            .children(toasts)
            .child(mouse_watch)
            .child(div().absolute().left_0().right_0().bottom_0().occlude().child(ribbon))
            .children(self.settings.crt.then(backdrop::crt_overlay))
            .children(crate::widgets::profiler::overlay())
    }
}
