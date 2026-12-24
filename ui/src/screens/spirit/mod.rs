//! Spirit Mode's own screens (`docs/spirit/SPIRIT_MODE.md`): choosing a Duel
//! Spirit, the Link circuit between Duels, the Loadout and the buff after a
//! Shadow Duel. The rest of the run is Rogue Mode's (`screens::rogue`),
//! whose state holds this one's ([`SpiritUi`]).

use duel_core::rogue::{GroupRank, RogueData, RogueRun, SigilDef, Stage};
use duel_core::SaveData;
use gpui_kit::base::{h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::app::{AppView, Screen, now_seed};
use crate::gamepad::PadButton;
use crate::paths::Paths;
use crate::scale::px;
use crate::screens::rogue::actions::persist;
use crate::screens::rogue::{RogueState, ShopItem, sigil_icon};
use crate::sound::Sfx;
use crate::theme;
use crate::widgets::cy;
use crate::widgets::nav::{self, PadNav, Target};

mod buff;
mod circuit;
mod cutout;
mod loadout;
mod ready;
mod select;
mod side;

pub(crate) use buff::buff_screen;
pub(crate) use cutout::portrait;
pub(crate) use loadout::loadout_screen;
pub(crate) use ready::spirit_ready_screen;
pub(crate) use select::select_screen;

/// A Spirit's own colour, and what any Spirit can have.
pub(crate) const OWN: u32 = 0xb79bff;
pub(crate) const ANY: u32 = 0x9fc6cf;
pub(crate) const RANKS: [&str; 4] = ["", "I", "II", "III"];

/// What the info box describes.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum Look {
    #[default]
    Spirit,
    /// A sigil slot (with the spare being tried in it, if it is the one).
    Slot(usize),
    /// The sigil the one being tried takes the place of.
    Old,
    Group(String),
    Buff(String),
}

#[derive(Default)]
pub struct SpiritUi {
    pub look: Look,
    /// In the Loadout; `from_shop`: opened from the shop, so B goes back there.
    pub loadout: bool,
    pub from_shop: bool,
    /// The Loadout's chosen slot (`None`: the first empty one, else the first).
    pub slot: Option<usize>,
    /// The spare being tried in it (an id).
    pub trying: Option<String>,
    /// The buff highlighted, of those on offer.
    pub buff: usize,
    pub text: ScrollHandle,
}

/// A colour as the data writes it ("#b79bff").
pub(crate) fn color_of(def: &SigilDef) -> Hsla {
    u32::from_str_radix(def.color.trim_start_matches('#'), 16).map_or_else(|_| theme::c(if def.spirit.is_some() { OWN } else { ANY }), theme::c)
}

/// The run's sigils as the screens show them: what is in the slots, what
/// would be with the spare being tried, and what each group gains or loses.
pub(crate) struct Build<'a> {
    pub data: &'a RogueData,
    /// One for each slot.
    pub shown: Vec<Option<&'a SigilDef>>,
    /// The chosen slot, while a spare is tried in it, and what is there now.
    pub at: Option<usize>,
    pub old: Option<&'a SigilDef>,
    /// Each group before and after, in the order they have now, new ones last.
    pub groups: Vec<(&'a SigilDef, u32, u32)>,
    pub buffs: Vec<&'a SigilDef>,
}

impl<'a> Build<'a> {
    pub fn of(ui: &SpiritUi, run: &'a RogueRun, data: &'a RogueData) -> Self {
        let slots = run.slots(data).max(run.sigils.len());
        let trying = ui.trying.as_deref().filter(|id| ui.loadout && run.spares().iter().any(|s| s == id));
        let at = chosen_slot(ui, run, data);
        let mut ids: Vec<Option<&String>> = run.sigils.iter().map(Some).collect();
        ids.resize(slots, None);
        let old = trying.and_then(|_| ids[at]).and_then(|id| data.sigil(id));
        let mut next = run.sigils.clone();
        if let Some(id) = trying {
            if at < next.len() { next[at] = id.to_string() } else { next.push(id.to_string()) }
        }
        let shown = (0..slots).map(|i| if trying.is_some() && i == at { data.sigil(trying?) } else { data.sigil(ids[i]?) }).collect();
        let (before, after) = (run.group_ranks(data), data.group_ranks(&next));
        let rank = |l: &[GroupRank], id: &str| l.iter().find(|g| g.group.id == id).map_or(0, |g| g.rank);
        let new = after.iter().filter(|g| !before.iter().any(|b| b.group.id == g.group.id));
        let groups = before.iter().chain(new).map(|g| (g.group, rank(&before, &g.group.id), rank(&after, &g.group.id))).collect();
        Build { data, shown, at: trying.map(|_| at), old, groups, buffs: run.buffs(data).collect() }
    }

    /// Group `id`'s Rank with the spare being tried.
    pub fn rank(&self, id: &str) -> u32 {
        self.groups.iter().find(|g| g.0.id == id).map_or(0, |g| g.2)
    }
}

/// The Loadout's chosen slot.
pub(crate) fn chosen_slot(ui: &SpiritUi, run: &RogueRun, data: &RogueData) -> usize {
    let slots = run.slots(data);
    let empty = (run.sigils.len() < slots).then_some(run.sigils.len());
    // The empty ones come last, and a sigil goes in the first of them.
    ui.slot.filter(|&s| s < slots).map(|s| empty.map_or(s, |e| s.min(e))).or(empty).unwrap_or(0)
}

pub(crate) fn node_key(i: usize) -> ElementId {
    ("spirit-slot", i).into()
}

pub(crate) fn spare_key(i: usize) -> ElementId {
    ("spirit-spare", i).into()
}

/// Describe `look`; whether that is a change.
pub(crate) fn look(this: &mut AppView, look: Look) -> bool {
    let Some((state, _)) = this.rogue_mut() else { return false };
    if state.spirit.look == look {
        return false;
    }
    state.spirit.look = look;
    state.spirit.text.set_offset(point(px(0.0), px(0.0)));
    true
}

/// Open the Loadout: on slot `slot`, or with spare `spare` tried.
pub(crate) fn open_loadout(this: &mut AppView, slot: Option<usize>, spare: Option<&str>) {
    let Ok(data) = this.rogue_data() else { return };
    let Some((state, save)) = this.rogue_mut() else { return };
    let Some(run) = &save.rogue else { return };
    if !run.can_change_slots() || run.choice_pending() {
        return;
    }
    state.spirit.loadout = true;
    state.spirit.from_shop = std::mem::take(&mut state.in_shop);
    state.spirit.slot = slot;
    state.spirit.trying = spare.map(str::to_string);
    state.spirit.look = Look::Slot(chosen_slot(&state.spirit, run, &data));
    state.message = None;
    let i = spare.and_then(|id| run.spares().iter().position(|s| s == id)).unwrap_or(0);
    let key = if run.spares().is_empty() { node_key(chosen_slot(&state.spirit, run, &data)) } else { spare_key(i) };
    this.pending_focus = Some(key);
}

/// Leave the Loadout, to the shop or to Between Duels.
pub(crate) fn close_loadout(this: &mut AppView) {
    let Some((state, _)) = this.rogue_mut() else { return };
    let shop = state.spirit.from_shop;
    state.in_shop = shop;
    state.spirit = SpiritUi::default();
    if !shop {
        this.pending_focus = Some("spirit-loadout".into());
    }
}

/// Choose slot `i`: the next spare goes there.
pub(crate) fn choose_slot(this: &mut AppView, i: usize) {
    if let Some((state, _)) = this.rogue_mut() {
        state.spirit.slot = Some(i);
        state.spirit.trying = None;
    }
    look(this, Look::Slot(i));
}

/// Show the build with spare `id` in the chosen slot.
pub(crate) fn try_spare(this: &mut AppView, id: &str) {
    let Ok(data) = this.rogue_data() else { return };
    let Some((state, save)) = this.rogue_mut() else { return };
    let Some(run) = &save.rogue else { return };
    state.spirit.trying = Some(id.to_string());
    let at = chosen_slot(&state.spirit, run, &data);
    look(this, Look::Slot(at));
}

/// Put spare `id` in the chosen slot; what was there becomes a spare.
pub(crate) fn equip(this: &mut AppView, id: &str) {
    let Ok(data) = this.rogue_data() else { return };
    let Some((state, save)) = this.rogue_mut() else { return };
    let Some(run) = &mut save.rogue else { return };
    let at = chosen_slot(&state.spirit, run, &data);
    let Some(i) = run.spares().iter().position(|s| s == id) else { return };
    if run.put_in(&data, i, Some(at)).is_ok() {
        state.spirit.trying = None;
        // The next empty slot, if there is one.
        state.spirit.slot = (run.sigils.len() >= run.slots(&data)).then_some(at);
        state.spirit.look = Look::Slot(at);
        this.pending_focus = Some(node_key(at));
        persist(this);
    }
}

/// Take the chosen slot's sigil out: it becomes a spare.
pub(crate) fn take_out(this: &mut AppView) {
    let Ok(data) = this.rogue_data() else { return };
    let Some((state, save)) = this.rogue_mut() else { return };
    let Some(run) = &mut save.rogue else { return };
    let at = chosen_slot(&state.spirit, run, &data);
    if state.spirit.trying.is_none() && run.take_out(at).is_ok() {
        state.spirit.slot = None;
        let next = chosen_slot(&state.spirit, run, &data);
        state.spirit.look = Look::Slot(next);
        this.pending_focus = Some(node_key(next));
        persist(this);
    }
}

pub(crate) fn choose_buff(this: &mut AppView, id: &str) {
    let (Some(db), Ok(data)) = (this.db.clone(), this.rogue_data()) else { return };
    let Some((state, save)) = this.rogue_mut() else { return };
    match save.choose_buff(&db, &data, id) {
        Ok(()) => {
            state.spirit = SpiritUi::default();
            state.message = None;
        }
        Err(e) => state.message = Some(e.to_string()),
    }
    persist(this);
}

pub(crate) fn reroll_buffs(this: &mut AppView) {
    let Ok(data) = this.rogue_data() else { return };
    let Some((_, save)) = this.rogue_mut() else { return };
    if save.rogue.as_mut().is_some_and(|r| r.reroll_buffs(&data, now_seed()).is_ok()) {
        persist(this);
    }
}

/// Which of Spirit Mode's screens is up.
#[derive(Clone, Copy, PartialEq, Eq)]
enum On {
    Select,
    Buff,
    Loadout,
    Ready,
    Shop,
}

fn on_screen(this: &AppView) -> Option<On> {
    let Screen::Rogue(r) = &this.screen else { return None };
    let run = this.save.as_ref()?.rogue.as_ref()?;
    run.spirit.as_ref()?;
    if r.opening.is_some() || r.fusion.is_some() || r.pack_view.is_some() || run.stage == Stage::StarterPacks || run.is_over() {
        return None;
    }
    Some(match () {
        () if run.stage == Stage::ChooseCharacter => On::Select,
        () if run.buff_offer().is_some() => On::Buff,
        () if crate::screens::rogue::spoils::pending(run) || run.choice_pending() || r.guiding => return None,
        () if r.spirit.loadout => On::Loadout,
        () if r.in_shop => On::Shop,
        () => On::Ready,
    })
}

/// The spare the shop's info panel shows (X opens the Loadout on it).
pub(crate) fn shop_spare(state: &RogueState, run: &RogueRun) -> Option<String> {
    match &state.hovered {
        Some(ShopItem::Sigil(id)) if run.spares().contains(id) => Some(id.clone()),
        _ => None,
    }
}

/// Button `b` on one of Spirit Mode's screens: whether it did something
/// there (or is to do nothing), else it goes on to what every run's does.
pub(crate) fn press(this: &mut AppView, b: PadButton, cx: &mut Context<AppView>) -> bool {
    let Some(on) = on_screen(this) else { return false };
    match (on, b) {
        // No loadouts or Challenge levels to step through.
        (On::Select, PadButton::X | PadButton::Lb | PadButton::Rb) => return true,
        (On::Buff, PadButton::Y) => reroll_buffs(this),
        (On::Ready, PadButton::X) => crate::screens::rogue::actions::enter_shop(this),
        (On::Ready, PadButton::Lb) => open_loadout(this, None, None),
        (On::Ready, PadButton::Y) => this.show_trunk(cx),
        (On::Loadout, PadButton::X) => take_out(this),
        (On::Loadout, PadButton::Lb | PadButton::Rb) => step_slot(this, if b == PadButton::Lb { -1 } else { 1 }),
        (On::Loadout, PadButton::Y) => return true,
        (On::Shop, PadButton::X) => {
            let spare = match (&this.screen, this.save.as_ref().and_then(|s| s.rogue.as_ref())) {
                (Screen::Rogue(r), Some(run)) => shop_spare(r, run),
                _ => None,
            };
            let Some(id) = spare else { return false };
            open_loadout(this, None, Some(&id));
        }
        _ => return false,
    }
    this.audio.play(Sfx::Button);
    cx.notify();
    true
}

/// LB / RB in the Loadout: the slot before or after, keeping what is tried.
fn step_slot(this: &mut AppView, d: i32) {
    let Ok(data) = this.rogue_data() else { return };
    let Some((state, save)) = this.rogue_mut() else { return };
    let Some(run) = &save.rogue else { return };
    // The filled ones and the first empty one.
    let n = (run.sigils.len() + 1).min(run.slots(&data)) as i32;
    let at = (chosen_slot(&state.spirit, run, &data) as i32 + d).rem_euclid(n) as usize;
    state.spirit.slot = Some(at);
    let tried = state.spirit.trying.is_some();
    look(this, Look::Slot(at));
    if !tried {
        this.pending_focus = Some(node_key(at));
    }
}

/// The controls ribbon on Spirit Mode's screens (`None`: as any run's).
pub(crate) fn controls(this: &AppView, nav: &PadNav) -> Option<Vec<(PadButton, &'static str)>> {
    let run = this.save.as_ref()?.rogue.as_ref()?;
    let focused = |key: &str| nav.focused.as_ref().is_some_and(|k| k.to_string().starts_with(key));
    let Screen::Rogue(state) = &this.screen else { return None };
    Some(match on_screen(this)? {
        On::Select => vec![(PadButton::Dpad, "Move"), (PadButton::A, "Start run"), (PadButton::B, "Back")],
        On::Buff => {
            let mut v = vec![(PadButton::Dpad, "Move"), (PadButton::A, "Take buff")];
            if run.buff_offer().is_some_and(|o| o.rerolls_left > 0) {
                v.push((PadButton::Y, "Reroll (1)"));
            }
            v
        }
        On::Ready => {
            let mut v = vec![(PadButton::Dpad, "Look at each"), (PadButton::A, if focused("spirit-slot") { "Change slot" } else { "Choose" })];
            if run.shop_open() {
                v.push((PadButton::X, "Shop"));
            }
            v.extend([(PadButton::Lb, "Loadout"), (PadButton::Y, "Trunk")]);
            v
        }
        On::Loadout => {
            let data = this.rogue_data().ok()?;
            let mut v = vec![(PadButton::Dpad, "Move")];
            if state.spirit.trying.is_some() {
                v.push((PadButton::A, "Equip"));
            } else {
                if focused("spirit-slot") && !run.spares().is_empty() {
                    v.push((PadButton::A, "Choose a spare"));
                }
                if chosen_slot(&state.spirit, run, &data) < run.sigils.len() {
                    v.push((PadButton::X, "Take out"));
                }
            }
            v.extend([(PadButton::Lb, "Slot"), (PadButton::Rb, "Slot"), (PadButton::B, "Back")]);
            v
        }
        On::Shop => {
            shop_spare(state, run)?;
            vec![(PadButton::X, "Loadout"), (PadButton::Y, "Reroll"), (PadButton::B, "Back")]
        }
    })
}

// ---- small parts

/// A group's mark: its glyph in a small square of its colour, dim while it
/// has no Rank.
pub(crate) fn mark(group: &SigilDef, on: bool, size: f32) -> Div {
    let c = color_of(group);
    div()
        .flex_none()
        .size(px(size))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(4.0))
        .border_1()
        .border_color(c.opacity(0.6))
        .bg(c.opacity(0.18))
        .text_color(c)
        .when(!on, |d| d.opacity(0.45))
        .child(cy::ico(&group.glyph, size * 0.7))
}

/// The marks of the groups `sigil` belongs to; lit where `on` says so.
pub(crate) fn marks(data: &RogueData, sigil: &SigilDef, on: impl Fn(&str) -> bool, size: f32) -> Div {
    h_flex().flex_none().gap(px(4.0)).children(sigil.groups.iter().filter_map(|g| data.sigil(g)).map(|g| mark(g, on(&g.id), size)))
}

/// A Rank as three bars: `rank` of them lit, one gained since `was` green,
/// one lost red.
pub(crate) fn pips(color: Hsla, rank: u32, was: u32) -> Div {
    h_flex().flex_none().gap(px(3.0)).children((1..=3).map(|i| {
        let (edge, body): (Hsla, Hsla) = if i <= rank && i > was {
            (theme::c(theme::LIME), theme::c(theme::LIME))
        } else if i <= rank {
            (color, color)
        } else if i <= was {
            (theme::c(theme::RED), theme::ca(theme::RED, 0.45))
        } else {
            (color.opacity(0.5), transparent_black())
        };
        div().relative().w(px(18.0)).h(px(9.0)).child(cy::slant(3.0, cy::Paint { edge: edge.into(), body: if body.a == 0.0 { theme::c(theme::DEEP).into() } else { body.into() } }))
    }))
}

/// The shop's panel on `sigil`: its groups and their Ranks, raised (green)
/// if there is a free slot for it, and where it goes when bought.
pub(crate) fn shop_groups(run: &RogueRun, data: &RogueData, sigil: &SigilDef) -> Div {
    let owned = run.all_sigils().contains(&sigil.id);
    let free = run.sigils.len() < run.slots(data);
    let mut with = run.sigils.clone();
    if !owned && free {
        with.push(sigil.id.clone());
    }
    let rank = |ids: &[String], g: &str| data.group_ranks(ids).iter().find(|r| r.group.id == g).map_or(0, |r| r.rank);
    let rows = sigil.groups.iter().filter_map(|g| data.sigil(g)).map(|g| {
        h_flex()
            .w_full()
            .gap(px(8.0))
            .items_center()
            .child(mark(g, true, 20.0))
            .child(div().font_family(theme::BODY).font_weight(FontWeight::BOLD).text_size(px(13.5)).child(g.name.clone()))
            .child(div().flex_1())
            .child(pips(color_of(g), rank(&with, &g.id), rank(&run.sigils, &g.id)))
    });
    let says = match () {
        () if run.sigils.contains(&sigil.id) => "In a slot",
        () if owned => "One of your spares",
        () if free => "Goes in your empty slot",
        () => "Your slots are full: it becomes a spare",
    };
    v_flex().w_full().flex_none().gap(px(5.0)).children(rows).child(div().text_xs().text_color(theme::muted()).child(says))
}

/// A Spirit's card art, square.
pub(crate) fn art(dirs: &Paths, card: duel_core::CardId, w: f32, h: f32) -> Div {
    let path = dirs.img.join(format!("{card}.jpg"));
    let el = div().relative().flex_none().w(px(w)).h(px(h)).overflow_hidden();
    if path.is_file() {
        el.child(img(path).absolute().inset_0().size_full().object_fit(ObjectFit::Cover))
    } else {
        el.flex().items_center().justify_center().text_color(theme::muted()).child(cy::ico("person", h * 0.5))
    }
}

/// The run's status bar, with its sigil slots.
pub(crate) fn body_under_status(run: &RogueRun, save: &SaveData, data: &RogueData, body: Div) -> Div {
    crate::screens::rogue::ready::with_status(run, save, data, body)
}

/// The width the screens under the status bar are laid out in, centred in
/// a wider window.
pub(crate) const STAGE_W: f32 = 1216.0;

pub(crate) fn stage() -> Div {
    div().relative().w(px(STAGE_W)).h_full()
}

pub(crate) fn centred(stage: Div) -> Div {
    h_flex().flex_1().min_h_0().w_full().justify_center().items_start().child(stage)
}
