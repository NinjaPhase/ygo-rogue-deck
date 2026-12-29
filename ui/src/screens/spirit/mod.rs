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
use crate::files::{Files, img};

mod buff;
mod circuit;
mod cutout;
mod loadout;
mod ready;
mod select;
mod side;
mod unlock;

pub(crate) use buff::buff_screen;
pub(crate) use cutout::{black_shape, portrait};
pub(crate) use loadout::loadout_screen;
pub(crate) use ready::spirit_ready_screen;
pub(crate) use select::select_screen;
pub(crate) use unlock::{LEAD, MIDDLE, unlock_kit, unlock_stage};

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
    /// A spare, in the Loadout's list.
    Spare(String),
    Group(String),
    Buff(String),
}

#[derive(Default)]
pub struct SpiritUi {
    pub look: Look,
    /// In the Loadout; `from_shop`: opened from the shop, so B goes back there.
    pub loadout: bool,
    pub from_shop: bool,
    /// The build at the right is being looked through (Y): the highlight
    /// stays in it. What was described before.
    pub viewing: Option<Look>,
    /// The spare last highlighted in the Loadout (an id): shown in the first
    /// empty slot, if there is one.
    pub trying: Option<String>,
    /// The Loadout's list of spares, when there are too many to show.
    pub spares: ScrollHandle,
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
    /// The slot a spare is being tried in.
    pub at: Option<usize>,
    /// Each group before and after, in the order they have now, new ones last.
    pub groups: Vec<(&'a SigilDef, u32, u32)>,
    pub buffs: Vec<&'a SigilDef>,
}

impl<'a> Build<'a> {
    pub fn of(ui: &SpiritUi, run: &'a RogueRun, data: &'a RogueData) -> Self {
        let slots = run.slots(data).max(run.sigils.len());
        let trying = ui.trying.as_ref().filter(|id| ui.loadout && run.sigils.len() < slots && run.spares().contains(id));
        let next: Vec<String> = run.sigils.iter().chain(trying).cloned().collect();
        let shown = (0..slots).map(|i| data.sigil(next.get(i)?)).collect();
        let (before, after) = (run.group_ranks(data), run.group_ranks_with(data, &next));
        let rank = |l: &[GroupRank], id: &str| l.iter().find(|g| g.group.id == id).map_or(0, |g| g.rank);
        let new = after.iter().filter(|g| !before.iter().any(|b| b.group.id == g.group.id));
        let groups = before.iter().chain(new).map(|g| (g.group, rank(&before, &g.group.id), rank(&after, &g.group.id))).collect();
        Build { data, shown, at: trying.map(|_| run.sigils.len()), groups, buffs: run.buffs(data).collect() }
    }

    /// Group `id`'s Rank with the spare being tried.
    pub fn rank(&self, id: &str) -> u32 {
        self.groups.iter().find(|g| g.0.id == id).map_or(0, |g| g.2)
    }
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

/// Look through the build at the right: the highlight goes there.
pub(crate) fn view_build(this: &mut AppView) {
    if let Some((state, _)) = this.rogue_mut()
        && state.spirit.viewing.is_none()
    {
        state.spirit.viewing = Some(state.spirit.look.clone());
    }
}

/// Back from the build at the right, to what was highlighted before.
/// Whether it was being looked through.
pub(crate) fn leave_build(this: &mut AppView) -> bool {
    let Some(before) = this.rogue_mut().and_then(|(state, _)| state.spirit.viewing.take()) else { return false };
    look(this, before);
    true
}

/// Describe the Duel Spirit (Between Duels, off the build at the right).
pub(crate) fn look_at_spirit(this: &mut AppView) {
    if let Some((state, _)) = this.rogue_mut() {
        state.spirit.viewing = None;
    }
    look(this, Look::Spirit);
}

/// Open the Loadout: on its first slot, or on spare `spare`.
pub(crate) fn open_loadout(this: &mut AppView, spare: Option<&str>) {
    let Some((state, save)) = this.rogue_mut() else { return };
    let Some(run) = &save.rogue else { return };
    if !run.can_change_slots() || run.choice_pending() {
        return;
    }
    let from_shop = std::mem::take(&mut state.in_shop);
    state.spirit = SpiritUi { loadout: true, from_shop, ..SpiritUi::default() };
    state.message = None;
    match spare.and_then(|id| run.spares().iter().position(|s| s == id)) {
        Some(i) => highlight_spare(this, i),
        None => highlight_slot(this, 0),
    }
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

/// Describe slot `i` of the Loadout's list.
pub(crate) fn look_at_slot(this: &mut AppView, i: usize) {
    if let Some((state, _)) = this.rogue_mut() {
        state.spirit.trying = None;
        state.spirit.viewing = None;
    }
    look(this, Look::Slot(i));
}

/// Describe spare `id`, and show the build with it in the first empty slot.
pub(crate) fn look_at_spare(this: &mut AppView, id: &str) {
    if let Some((state, _)) = this.rogue_mut() {
        state.spirit.trying = Some(id.to_string());
        state.spirit.viewing = None;
    }
    look(this, Look::Spare(id.to_string()));
}

fn highlight_slot(this: &mut AppView, i: usize) {
    look_at_slot(this, i);
    this.pending_focus = Some(node_key(i));
}

fn highlight_spare(this: &mut AppView, i: usize) {
    let id = this.rogue_mut().and_then(|(_, save)| save.rogue.as_ref()?.spares().get(i).cloned());
    if let Some(id) = id {
        look_at_spare(this, &id);
        this.pending_focus = Some(spare_key(i));
    }
}

/// Put spare `i` in the first empty slot. The highlight stays in the list,
/// on the next spare.
pub(crate) fn equip(this: &mut AppView, i: usize) {
    let Ok(data) = this.rogue_data() else { return };
    let Some((_, save)) = this.rogue_mut() else { return };
    let Some(run) = &mut save.rogue else { return };
    if run.put_in(&data, i, None).is_err() {
        if run.sigils.len() >= run.slots(&data) {
            this.toast(crate::widgets::toast::ToastKind::Warn, "Your slots are full: take a sigil out first");
        }
        return;
    }
    let (slot, spares) = (run.sigils.len() - 1, run.spares().len());
    if spares == 0 { highlight_slot(this, slot) } else { highlight_spare(this, i.min(spares - 1)) }
    persist(this);
}

/// Take slot `i`'s sigil out: it becomes the last spare. The highlight stays
/// on the slot, which holds the sigil after it now.
pub(crate) fn take_out(this: &mut AppView, i: usize) {
    let Some((_, save)) = this.rogue_mut() else { return };
    if save.rogue.as_mut().is_some_and(|run| run.take_out(i).is_ok()) {
        highlight_slot(this, i);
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
    this.note_buffs();
}

pub(crate) fn reroll_buffs(this: &mut AppView) {
    let Ok(data) = this.rogue_data() else { return };
    let Some((_, save)) = this.rogue_mut() else { return };
    if save.rogue.as_mut().is_some_and(|r| r.reroll_buffs(&data, now_seed()).is_ok()) {
        persist(this);
        this.note_buffs();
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
    let viewing = matches!(&this.screen, Screen::Rogue(r) if r.spirit.viewing.is_some());
    match (on, b) {
        (On::Ready | On::Loadout, PadButton::Y | PadButton::B) if viewing => {
            leave_build(this);
        }
        // Nothing else leaves the build at the right.
        (On::Ready | On::Loadout, _) if viewing => return true,
        (On::Ready | On::Loadout, PadButton::Y) => view_build(this),
        // No loadouts or Challenge levels to step through.
        (On::Select, PadButton::X | PadButton::Lb | PadButton::Rb) => return true,
        (On::Buff, PadButton::Y) => reroll_buffs(this),
        (On::Ready, PadButton::X) => crate::screens::rogue::actions::enter_shop(this),
        (On::Ready, PadButton::Lb) => open_loadout(this, None),
        (On::Ready, PadButton::Rb) => this.show_trunk(cx),
        (On::Loadout, PadButton::X | PadButton::Lb | PadButton::Rb) => return true,
        (On::Shop, PadButton::X) => {
            let spare = match (&this.screen, this.save.as_ref().and_then(|s| s.rogue.as_ref())) {
                (Screen::Rogue(r), Some(run)) => shop_spare(r, run),
                _ => None,
            };
            let Some(id) = spare else { return false };
            open_loadout(this, Some(&id));
        }
        _ => return false,
    }
    this.audio.play(Sfx::Button);
    cx.notify();
    true
}

/// The controls ribbon on Spirit Mode's screens (`None`: as any run's).
pub(crate) fn controls(this: &AppView, nav: &PadNav) -> Option<Vec<(PadButton, &'static str)>> {
    let run = this.save.as_ref()?.rogue.as_ref()?;
    let focused = |key: &str| nav.focused.as_ref().is_some_and(|k| k.to_string().starts_with(key));
    let Screen::Rogue(state) = &this.screen else { return None };
    Some(match on_screen(this)? {
        On::Ready | On::Loadout if state.spirit.viewing.is_some() => vec![(PadButton::Dpad, "Look at each"), (PadButton::Y, "Back"), (PadButton::B, "Back")],
        On::Select => vec![(PadButton::Dpad, "Move"), (PadButton::A, "Start run"), (PadButton::B, "Back")],
        On::Buff => {
            let mut v = vec![(PadButton::Dpad, "Move"), (PadButton::A, "Take buff")];
            if run.buff_offer().is_some_and(|o| o.rerolls_left > 0) {
                v.push((PadButton::Y, "Reroll (1)"));
            }
            v
        }
        On::Ready => {
            let mut v = vec![(PadButton::Dpad, "Move"), (PadButton::A, "Choose"), (PadButton::Y, "Check")];
            if run.shop_open() {
                v.push((PadButton::X, "Shop"));
            }
            v.extend([(PadButton::Lb, "Loadout"), (PadButton::Rb, "Trunk")]);
            v
        }
        On::Loadout => {
            let mut v = vec![(PadButton::Dpad, "Move")];
            let slot = |i: usize| nav.focused == Some(node_key(i));
            if focused("spirit-spare") {
                let room = this.rogue_data().is_ok_and(|data| run.sigils.len() < run.slots(&data));
                v.extend(room.then_some((PadButton::A, "Put in")));
            } else if (0..run.sigils.len()).any(slot) {
                v.push((PadButton::A, "Take out"));
            }
            v.extend([(PadButton::Y, "Check"), (PadButton::B, "Back")]);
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
    let rank = |ids: &[String], g: &str| run.group_ranks_with(data, ids).iter().find(|r| r.group.id == g).map_or(0, |r| r.rank);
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
    if path.file_on_disk() {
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
