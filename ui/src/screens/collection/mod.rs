//! The Collection (from the title menu): the Duel Spirits, Spirit Mode's
//! sigils and both modes' achievements, for the whole profile. Laid out as
//! `docs/design/ui/collection`; see `docs/spirit/COLLECTION.md`.
//!
//! Looking here changes nothing but which achievements are NEW: a sigil's
//! picture is drawn with [`art`], which doesn't mark it seen.

use duel_core::rogue::{Achievement, AchievementSet, CharacterDef, Profile, RogueData, SigilDef, SigilKind, achievements, earned_ids, in_game};
use duel_core::Mode;
use gpui_kit::base::{h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::app::{AppView, Screen};
use crate::files::img;
use crate::gamepad::PadButton;
use crate::paths::Paths;
use crate::scale::px;
use crate::screens::rogue::fusions::{art, seen};
use crate::sound::Sfx;
use crate::theme;
use crate::widgets::cy;
use crate::widgets::nav::{self, PadNav, Target};
use crate::widgets::toast::ToastKind;

mod achievements;
mod parts;
mod sigils;
mod spirits;

pub(crate) use parts::{Medal, medal};
use parts::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Spirits,
    Sigils,
    Achievements,
}

impl Tab {
    const ALL: [Tab; 3] = [Tab::Spirits, Tab::Sigils, Tab::Achievements];

    fn name(self) -> &'static str {
        match self {
            Tab::Spirits => "Spirits",
            Tab::Sigils => "Sigils",
            Tab::Achievements => "Achievements",
        }
    }

    fn icon(self) -> &'static str {
        match self {
            Tab::Spirits => "auto_awesome",
            Tab::Sigils => "flare",
            Tab::Achievements => "trophy",
        }
    }
}

pub struct CollectionState {
    pub tab: Tab,
    /// The Duel Spirit shown.
    pub spirit: usize,
    /// The controller is among the buffs (Y), not the Spirits.
    pub in_buffs: bool,
    /// The buff described (its place), else the passive.
    pub buff: Option<usize>,
    pub group: usize,
    /// The sigil shown, of the group's.
    pub sigil: usize,
    pub set: AchievementSet,
    /// The achievement shown, of the set's.
    pub at: usize,
}

impl Default for CollectionState {
    fn default() -> Self {
        Self { tab: Tab::Spirits, spirit: 0, in_buffs: false, buff: None, group: 0, sigil: 0, set: AchievementSet::Spirits, at: 0 }
    }
}

/// The title menu's entry.
pub(crate) const ENTRY: &str = "collection";
/// The lists the controller moves between.
const TILES: &str = "col-tiles";
const RAIL: &str = "col-rail";
const BUFFS: &str = "col-buffs";

fn tile_key(i: usize) -> ElementId {
    ("col-tile", i).into()
}

fn rail_key(i: usize) -> ElementId {
    ("col-rail", i).into()
}

fn buff_key(i: usize) -> ElementId {
    ("col-buff", i).into()
}

// ---- what the app does

impl AppView {
    /// Every achievement as the profile has them (none: data unread).
    pub(crate) fn achievements(&self) -> Vec<Achievement> {
        match (self.data_for(Mode::Rogue), self.data_for(Mode::Spirit)) {
            (Ok(rogue), Ok(spirit)) => achievements(&self.profile, &rogue, &spirit),
            _ => Vec::new(),
        }
    }

    /// At start-up: what is earned already is no news.
    pub(crate) fn settle_achievements(&mut self) {
        let all = self.achievements();
        if !all.is_empty() {
            self.profile.settle_looked(&all);
        }
        self.earned = earned_ids(&all);
    }

    /// The profile changed: a toast for each achievement that earned.
    pub(crate) fn note_earned(&mut self) {
        let all = self.achievements();
        let new: Vec<_> = all.iter().filter(|a| a.earned() && !self.earned.contains(&a.id)).collect();
        for a in new {
            self.toast(ToastKind::Achievement { icon: a.icon.clone(), text: format!("{}.", a.text) }, a.name.clone());
        }
        self.earned.extend(earned_ids(&all));
    }

    /// The open run's buffs (had and on offer) are known from now on.
    pub(crate) fn note_buffs(&mut self) {
        let Some(run) = self.save.as_ref().and_then(|s| s.rogue.as_ref()) else { return };
        if self.profile.note_buffs(run) {
            let _ = self.store.save_profile(&self.profile);
            self.note_earned();
        }
    }

    pub(crate) fn open_collection(&mut self, cx: &mut Context<Self>) {
        // The cards decide what is in the game.
        let e = self.card_db().err().or_else(|| self.data_for(Mode::Rogue).err()).or_else(|| self.data_for(Mode::Spirit).err());
        self.screen = match e {
            Some(e) => Screen::Title { error: Some(e) },
            None => Screen::Collection(CollectionState::default()),
        };
        self.pending_focus = Some(tile_key(0));
        cx.notify();
    }

    fn collection(&mut self) -> Option<&mut CollectionState> {
        match &mut self.screen {
            Screen::Collection(s) => Some(s),
            _ => None,
        }
    }
}

fn close(this: &mut AppView, cx: &mut Context<AppView>) {
    this.screen = Screen::Title { error: None };
    this.pending_focus = Some(ElementId::from(ENTRY));
    cx.notify();
}

fn set_tab(this: &mut AppView, tab: Tab, cx: &mut Context<AppView>) {
    let Some(s) = this.collection() else { return };
    if s.tab == tab {
        return;
    }
    s.tab = tab;
    s.in_buffs = false;
    s.buff = None;
    let (at, rail) = match tab {
        Tab::Spirits => (s.spirit, 0),
        Tab::Sigils => (s.sigil, s.group),
        Tab::Achievements => (s.at, set_place(s.set)),
    };
    settle(this, tile_key(at), rail, cx);
}

/// The highlight goes to `tile`; going back to the list at the left finds
/// row `rail`.
fn settle(this: &mut AppView, tile: ElementId, rail: usize, cx: &mut Context<AppView>) {
    let last = &mut cx.global_mut::<PadNav>().group_last;
    last.insert(RAIL, rail_key(rail));
    last.insert(TILES, tile.clone());
    this.pending_focus = Some(tile);
    cx.notify();
}

fn sets(mode: Mode) -> &'static [AchievementSet] {
    if mode == Mode::Spirit { &AchievementSet::SPIRIT } else { &AchievementSet::ROGUE }
}

fn set_place(set: AchievementSet) -> usize {
    sets(set.mode()).iter().position(|&s| s == set).unwrap_or(0)
}

fn choose_set(this: &mut AppView, set: AchievementSet) {
    if let Some(s) = this.collection()
        && s.set != set
    {
        (s.set, s.at) = (set, 0);
    }
}

fn switch_mode(this: &mut AppView, mode: Mode, cx: &mut Context<AppView>) {
    choose_set(this, sets(mode)[0]);
    settle(this, tile_key(0), 0, cx);
}

fn choose_group(this: &mut AppView, group: usize) {
    if let Some(s) = this.collection()
        && s.group != group
    {
        (s.group, s.sigil) = (group, 0);
    }
}

fn choose_spirit(this: &mut AppView, i: usize) {
    if let Some(s) = this.collection() {
        (s.spirit, s.in_buffs, s.buff) = (i, false, None);
    }
}

/// Achievement `i` of the set is highlighted: no longer NEW.
fn look_at(this: &mut AppView, i: usize) {
    let Some(s) = this.collection() else { return };
    s.at = i;
    let set = s.set;
    let Some(a) = this.achievements().into_iter().filter(|a| a.set == set).nth(i) else { return };
    if this.profile.look_at(&a) {
        let _ = this.store.save_profile(&this.profile);
    }
}

/// In and out of the Spirit's buffs (Y); whether there are any to look at.
fn toggle_buffs(this: &mut AppView, cx: &mut Context<AppView>) -> bool {
    let Ok(data) = this.data_for(Mode::Spirit) else { return false };
    let Screen::Collection(s) = &mut this.screen else { return false };
    if !in_game(&data).nth(s.spirit).is_some_and(|c| c.unlocked(&this.profile)) {
        return false;
    }
    s.in_buffs = !s.in_buffs;
    s.buff = s.in_buffs.then_some(0);
    this.pending_focus = Some(if s.in_buffs { buff_key(0) } else { tile_key(s.spirit) });
    cx.notify();
    true
}

/// Button `b`, on the Collection: whether it is this screen's own.
pub(crate) fn press(this: &mut AppView, b: PadButton, cx: &mut Context<AppView>) -> bool {
    let groups = this.data_for(Mode::Spirit).map_or(0, |d| sigils::groups(&d).count());
    let Some(s) = this.collection() else { return false };
    let step = |at: usize, n: usize, back: bool| if back { (at + n - 1) % n.max(1) } else { (at + 1) % n.max(1) };
    let done = match (b, s.tab) {
        (PadButton::Lt | PadButton::Rt, tab) => {
            let at = Tab::ALL.iter().position(|&t| t == tab).unwrap_or(0);
            set_tab(this, Tab::ALL[step(at, Tab::ALL.len(), b == PadButton::Lt)], cx);
            true
        }
        (PadButton::Lb | PadButton::Rb, Tab::Sigils) if groups > 0 => {
            let to = step(s.group, groups, b == PadButton::Lb);
            choose_group(this, to);
            settle(this, tile_key(0), to, cx);
            true
        }
        (PadButton::Lb | PadButton::Rb, Tab::Achievements) => {
            let all = sets(s.set.mode());
            let to = step(set_place(s.set), all.len(), b == PadButton::Lb);
            choose_set(this, all[to]);
            settle(this, tile_key(0), to, cx);
            true
        }
        (PadButton::X, Tab::Achievements) => {
            let mode = if s.set.mode() == Mode::Spirit { Mode::Rogue } else { Mode::Spirit };
            switch_mode(this, mode, cx);
            true
        }
        (PadButton::Y, Tab::Spirits) => toggle_buffs(this, cx),
        (PadButton::B, Tab::Spirits) if s.in_buffs => toggle_buffs(this, cx),
        (PadButton::B, _) => {
            close(this, cx);
            true
        }
        (PadButton::X | PadButton::Y | PadButton::Lb | PadButton::Rb | PadButton::Start | PadButton::Select, _) => return true,
        _ => return false,
    };
    if done {
        this.audio.play(Sfx::Button);
    }
    true
}

/// The ribbon's controls.
pub(crate) fn controls(this: &AppView, s: &CollectionState) -> Vec<(PadButton, &'static str)> {
    let mut v = vec![(PadButton::Dpad, "Move")];
    match s.tab {
        Tab::Spirits if s.in_buffs => v.push((PadButton::Y, "Back to Spirits")),
        Tab::Spirits => {
            let open = this.data_for(Mode::Spirit).is_ok_and(|d| in_game(&d).nth(s.spirit).is_some_and(|c| c.unlocked(&this.profile)));
            v.extend(open.then_some((PadButton::Y, "Look at buffs")));
        }
        Tab::Sigils => v.extend([(PadButton::Lb, ""), (PadButton::Rb, "Group")]),
        Tab::Achievements => v.extend([(PadButton::Lb, ""), (PadButton::Rb, "Set"), (PadButton::X, "Spirit / Rogue")]),
    }
    v.push((PadButton::B, "Back"));
    v
}

// ---- drawing

/// What every part of the screen draws from.
#[derive(Clone, Copy)]
struct View<'a> {
    s: &'a CollectionState,
    profile: &'a Profile,
    rogue: &'a RogueData,
    spirit: &'a RogueData,
    dirs: &'a Paths,
    all: &'a [Achievement],
}

pub(crate) fn render(s: &CollectionState, profile: &Profile, rogue: &RogueData, spirit: &RogueData, all: &[Achievement], dirs: &Paths, cx: &mut Context<AppView>) -> Div {
    let v = View { s, profile, rogue, spirit, dirs, all };
    let (have, of, body) = match s.tab {
        Tab::Spirits => {
            let who: Vec<_> = in_game(spirit).collect();
            let won = who.iter().filter(|c| profile.spirits_won.contains(&c.id)).count();
            (won, format!("of {} won with", who.len()), spirits::body(v, &who, cx))
        }
        Tab::Sigils => {
            let every = duel_core::rogue::real_sigils(spirit);
            let (n, seen) = every.fold((0, 0), |(n, k), d| (n + 1, k + usize::from(seen(&d.id))));
            (seen, format!("of {n} sigils seen"), sigils::body(v, cx))
        }
        Tab::Achievements => (all.iter().filter(|a| a.earned()).count(), format!("of {} achievements", all.len()), achievements::body(v, cx)),
    };
    let small = |t: String| cy::spaced(&t.to_uppercase(), 12.0, 0.2);
    let head = h_flex()
        .absolute()
        .left(px(40.0))
        .right(px(40.0))
        .top(px(26.0))
        .h(px(54.0))
        .gap(px(14.0))
        .items_center()
        .border_b_1()
        .border_color(theme::cya(0.2))
        .child(cy::ico("workspace_premium", 34.0).text_color(theme::cy()))
        .child(cy::title("Collection", 30.0))
        .child(h_flex().gap(px(8.0)).text_color(theme::muted()).child(div().text_color(theme::mg()).child("//")).child(small(have.to_string()).text_color(theme::c(theme::GOLD))).child(small(of)))
        .child(div().flex_1())
        .child(nav::button(Target::new("col-back").mouse_only(), cy::Btn::new("col-back").icon("arrow_back").label("Back").small(), false, cx, |this, _, cx| close(this, cx)));
    let news = all.iter().any(|a| profile.is_news(a));
    let pad = cx.global::<PadNav>();
    let (lt, rt) = (nav::glyph(&dirs.glyphs, pad, PadButton::Lt), nav::glyph(&dirs.glyphs, pad, PadButton::Rt));
    let tabs: Vec<_> = Tab::ALL.into_iter().map(|t| tab(t, t == s.tab, news && t == Tab::Achievements, cx)).collect();
    div()
        .size_full()
        .relative()
        .font_family(theme::MONO)
        .child(head)
        .child(h_flex().absolute().left(px(40.0)).right(px(40.0)).top(px(92.0)).h(px(34.0)).gap(px(10.0)).items_center().child(lt).children(tabs).child(rt))
        .child(h_flex().absolute().left(px(40.0)).right(px(40.0)).top(px(140.0)).bottom(px(14.0)).gap(px(16.0)).items_stretch().child(body))
}

fn tab(t: Tab, on: bool, news: bool, cx: &mut Context<AppView>) -> Stateful<Div> {
    let lit = linear_gradient(90.0, linear_color_stop(theme::cy(), 0.0), linear_color_stop(theme::c(0x8af7ff), 1.0));
    let paint = if on { cy::Paint { edge: lit, body: lit } } else { cy::Paint::flat(theme::cya(0.2)) };
    let el = h_flex()
        .id(t.name())
        .relative()
        .h(px(34.0))
        .px(px(22.0))
        .gap(px(8.0))
        .items_center()
        .cursor_pointer()
        .text_color(if on { theme::c(theme::ON_LIT) } else { theme::muted() })
        .child(cy::slant(10.0, paint))
        .child(cy::ico(t.icon(), 18.0))
        .child(cy::bold(13.0).child(cy::spaced(&t.name().to_uppercase(), 13.0, 0.18)))
        .children(news.then(|| new_tag("NEW").absolute().top(px(-11.0)).right(px(2.0))));
    nav::custom(Target::new(t.name()), false, el, cx, Some(Box::new(move |this, _, cx| set_tab(this, t, cx))), None)
}

/// The title's badge: how many achievements are NEW.
pub(crate) fn news_badge(this: &AppView) -> Option<Div> {
    let n = this.achievements().iter().filter(|a| this.profile.is_news(a)).count();
    (n > 0).then(|| new_tag(&format!("{n} NEW")))
}

#[cfg(test)]
mod tests {
    // (Not `*`: gpui has a `test` of its own.)
    use super::{AchievementSet, Profile, RogueData, Tab, achievements, cy, sigils};

    /// A name the font table doesn't have is drawn as "help".
    #[test]
    fn every_icon_is_in_the_font() {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/data");
        let rogue = RogueData::load(format!("{dir}/rogue")).unwrap();
        let spirit = RogueData::load_spirit(format!("{dir}/rogue"), format!("{dir}/spirit")).unwrap();
        // Everything named: each group ranked, and the hidden ones earned.
        let mut p = Profile::default();
        for g in sigils::groups(&spirit) {
            p.spirit_ranks.insert(g.id.clone(), 3);
        }
        for (deed, _) in duel_core::rogue::HIDDEN {
            p.feats.insert(deed.to_string(), 1);
        }
        let all = achievements(&p, &rogue, &spirit);
        assert!(all.iter().all(|a| !a.veiled));
        let missing = cy::glyph("no such icon");
        let sets = AchievementSet::SPIRIT.iter().chain(&AchievementSet::ROGUE).map(|s| s.icon());
        let tabs = Tab::ALL.iter().map(|t| t.icon());
        for icon in all.iter().map(|a| a.icon.as_str()).chain(sets).chain(tabs).filter(|&i| i != "help") {
            assert_ne!(cy::glyph(icon), missing, "{icon}");
        }
    }
}
