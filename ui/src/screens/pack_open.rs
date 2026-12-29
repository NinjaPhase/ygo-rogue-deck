//! The pack-opening modal: each bought pack's cards are dealt face down,
//! then turn over one at a time, pack by pack, each rarity with its own
//! effect (`pack_fx`), the ace cards with a popup; then a summary of every
//! card pulled. Both views share one fixed size so nothing jumps around.
//!
//! The cards are drawn in 3D by the scene renderer, onto a clear image
//! between the modal's plate and its words (see `app::pack`): gpui can't
//! turn things in 3D or add light.
//!
//! Holding Z, SPACE or the mouse button speeds the reveal up; A or ENTER
//! opens everything (straight to the summary); ENTER or ESC on the summary
//! closes it. On a controller: hold A to speed up, X (or Start) opens all,
//! B closes the summary. Z, A or a click ends an ace's popup early.

use std::cmp::Reverse;
use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Arc;
use duel_core::plat::time::Instant;

use duel_core::{CardDb, CardId, Rarity};
use gpui_kit::base::{h_flex, v_flex};
use crate::widgets::cy::Btn;
use gpui_kit::*;
use crate::scale::px;

use crate::app::AppView;
use crate::scene::gpu::Blend;
use crate::scene::sprites::{Pose, Sprite, glow};
use crate::screens::pack_fx::{self as fx, Ace, Moment, PopupSound};
use crate::widgets::nav::{self, Target};
use crate::paths::card_path;
use crate::widgets::card_detail::CARD_RATIO;
use crate::widgets::card_tile::card_tile;
use crate::files::img;

pub const MODAL_W: f32 = 860.0;
pub const MODAL_H: f32 = 600.0;
/// Card width in the opening view (5 on the top row, 4 below).
const CARD_W: f32 = 140.0;
const CARD_H: f32 = CARD_W * CARD_RATIO;
/// The cards' rows: the first's top, the gaps between cards and rows.
const GRID_TOP: f32 = 78.0;
const GAP_X: f32 = 16.0;
const GAP_Y: f32 = 18.0;
const SUMMARY_CARD_W: f32 = 84.0;
/// The summary's card info panel: its own panel at the modal's left, as
/// the pack viewer's and the Trunk's; its picture's width.
const INFO_W: f32 = 300.0;
const INFO_ART_W: f32 = 104.0;
const INFO_GAP: f32 = 16.0;

/// Dealing: the first card's start, then one after another.
const DEAL_START: f32 = 0.1;
const DEAL_GAP: f32 = 0.06;
const DEAL_SECS: f32 = 0.25;
/// After the deal, before the first card turns.
const DEAL_REST: f32 = 0.2;
/// Pause after a card's effect, and more after a pack's last card.
const PAUSE: f32 = 0.2;
const PAUSE_BIG: f32 = 0.4;
const PACK_PAUSE: f32 = 0.9;
/// Speeding up runs the clock this much faster.
const FAST: f32 = 4.0;

#[derive(Debug, Clone, Copy)]
pub struct PackCard {
    pub id: CardId,
    pub rarity: Rarity,
    /// The player owned no copy before this purchase (first copy only).
    pub new: bool,
}

/// When things happen to one card, in seconds on the pack's clock.
#[derive(Debug, Clone, Copy)]
struct Slot {
    deal: f32,
    /// Its build-up (Ultra and Secret; else the same as `flip`).
    pre: f32,
    flip: f32,
    /// Face up: its effect starts.
    post: f32,
    /// Its effect is over: an ace's popup comes.
    end: f32,
    /// The next card's turn.
    next: f32,
    ace: Option<Ace>,
}

/// An ace's popup over everything.
pub struct Popup {
    pub ace: Ace,
    pub card: CardId,
    pub at: Instant,
    /// Dismissed: fading out since then.
    pub closing: Option<Instant>,
    seed: u32,
    /// Its sounds played so far.
    heard: usize,
}

impl Popup {
    /// Seconds since it opened, and how visible it still is.
    pub fn age(&self, now: Instant) -> (f32, f32) {
        let t = now.saturating_duration_since(self.at).as_secs_f32();
        let alpha = self.closing.map_or(1.0, |c| 1.0 - now.saturating_duration_since(c).as_secs_f32() / fx::POPUP_OUT);
        (t, alpha.clamp(0.0, 1.0))
    }
}

/// Something to hear, as the reveal passes it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Cue {
    /// A card dealt.
    Deal,
    /// A build-up starting (Ultra, Secret).
    Build(Rarity),
    /// A card turning: the how-many-th this opening.
    Flip(u32),
    /// A card face up.
    Reveal(Rarity),
    /// A popup's sound.
    Popup(Ace, PopupSound),
    /// A popup going: its long sounds fade.
    PopupGone,
}

pub struct Opening {
    /// Each pack's set name.
    pub set_names: Vec<String>,
    /// And its code, where the pack's wrapper is shown (Spirit Mode's own).
    pub codes: Vec<String>,
    pub packs: Vec<Vec<PackCard>>,
    /// The pack on screen.
    pub pack: usize,
    /// Seconds into the pack on screen, on the reveal's clock: it runs
    /// faster while sped up and stops for a popup.
    pub clock: f32,
    /// The last frame's time.
    last: Option<Instant>,
    pub fast: bool,
    /// Showing the summary.
    pub done: bool,
    /// The card shown in the summary's info panel (default: the best pull),
    /// and since when (its name's marquee).
    pub selected: Option<CardId>,
    selected_since: Option<Instant>,
    pub summary_scroll: ScrollHandle,
    /// The info panel's text and name.
    info_text: ScrollHandle,
    info_name: ScrollHandle,
    /// The pack on screen's timeline, made on its first frame.
    plan: Vec<Slot>,
    pub popup: Option<Popup>,
    /// Cards turned so far (the flip sounds alternate).
    flips: u32,
    /// Cues waiting for the next frame (a popup cut short).
    pending: Vec<Cue>,
    /// The cards layer: drawn by the scene renderer each frame.
    pub frame: Option<Arc<RenderImage>>,
    /// Varies the effects from one opening to the next.
    seed: u32,
}

impl Opening {
    pub fn new(set_names: Vec<String>, packs: Vec<Vec<PackCard>>) -> Self {
        let done = packs.iter().all(Vec::is_empty);
        let seed = duel_core::plat::time::SystemTime::now()
            .duration_since(duel_core::plat::time::UNIX_EPOCH)
            .map_or(1, |d| d.subsec_nanos());
        Self {
            set_names,
            codes: Vec::new(),
            packs,
            pack: 0,
            clock: 0.0,
            last: None,
            fast: false,
            done,
            selected: None,
            selected_since: None,
            summary_scroll: ScrollHandle::new(),
            info_text: ScrollHandle::new(),
            info_name: ScrollHandle::new(),
            plan: Vec::new(),
            popup: None,
            flips: 0,
            pending: Vec::new(),
            frame: None,
            seed,
        }
    }

    /// Make the pack on screen's timeline (the ace cards need their names).
    pub fn prepare(&mut self, db: &CardDb) {
        if self.done || !self.plan.is_empty() {
            return;
        }
        let ace = |id| db.get(id).and_then(|c| Ace::of(&c.name));
        self.plan = plan(&self.packs[self.pack], ace);
    }

    /// Move the reveal on to `now`, returning what to play.
    pub fn advance(&mut self, now: Instant) -> Vec<Cue> {
        let mut cues = std::mem::take(&mut self.pending);
        let dt = self.last.map_or(0.0, |l| now.saturating_duration_since(l).as_secs_f32()).min(0.1);
        self.last = Some(now);
        if self.done || self.plan.is_empty() {
            return cues;
        }
        if let Some(p) = &mut self.popup {
            let (t, alpha) = p.age(now);
            let sounds = p.ace.sounds();
            while p.closing.is_none() && p.heard < sounds.len() && sounds[p.heard].0 <= t {
                cues.push(Cue::Popup(p.ace, sounds[p.heard].1));
                p.heard += 1;
            }
            if p.closing.is_none() && t >= p.ace.lasts() {
                p.closing = Some(now);
                cues.push(Cue::PopupGone);
            }
            if alpha <= 0.0 {
                self.popup = None;
            }
            // The reveal waits for the popup.
            return cues;
        }
        let from = self.clock;
        let mut to = from + dt * if self.fast { FAST } else { 1.0 };
        let crossed = |x: f32, to: f32| from < x && x <= to;
        // An ace stops the clock where its popup comes.
        let popup = self.plan.iter().enumerate().find(|(_, s)| s.ace.is_some() && crossed(s.end, to)).map(|(i, s)| (i, s.end));
        if let Some((_, end)) = popup {
            to = end;
        }
        let cards = &self.packs[self.pack];
        for (s, c) in self.plan.iter().zip(cards) {
            if crossed(s.deal, to) {
                cues.push(Cue::Deal);
            }
            if s.pre < s.flip && crossed(s.pre, to) {
                cues.push(Cue::Build(c.rarity));
            }
            if crossed(s.flip, to) {
                self.flips += 1;
                cues.push(Cue::Flip(self.flips));
            }
            if crossed(s.post, to) {
                cues.push(Cue::Reveal(c.rarity));
            }
        }
        self.clock = to;
        if let Some((i, _)) = popup {
            let card = cards[i].id;
            let ace = self.plan[i].ace.expect("found by its ace");
            self.popup = Some(Popup { ace, card, at: now, closing: None, seed: self.seed ^ card, heard: 1 });
            cues.push(Cue::Popup(ace, PopupSound::Open));
            return cues;
        }
        if self.plan.last().is_some_and(|s| self.clock >= s.next) {
            self.next_pack();
        }
        cues
    }

    fn next_pack(&mut self) {
        self.pack += 1;
        self.clock = 0.0;
        self.plan.clear();
        if self.pack >= self.packs.len() {
            self.pack = self.packs.len() - 1;
            self.done = true;
            self.fast = false;
        }
    }

    /// Speed the reveal up (while held) or back to normal.
    pub fn set_fast(&mut self, on: bool) {
        if !self.done {
            self.fast = on;
        }
    }

    /// End an ace's popup early.
    pub fn dismiss(&mut self) -> bool {
        match &mut self.popup {
            Some(p) if p.closing.is_none() => {
                p.closing = Some(Instant::now());
                self.pending.push(Cue::PopupGone);
                true
            }
            _ => false,
        }
    }

    /// Open everything at once.
    pub fn skip(&mut self) {
        if self.popup.take().is_some() {
            self.pending.push(Cue::PopupGone);
        }
        self.done = true;
        self.fast = false;
    }

    pub fn total_cards(&self) -> usize {
        self.packs.iter().map(Vec::len).sum()
    }

    /// Where card `i` of the pack on screen is in its turn.
    fn moment(&self, i: usize) -> Moment {
        let s = &self.plan[i];
        let c = self.clock;
        Moment {
            rarity: self.packs[self.pack][i].rarity,
            pre: (c >= s.pre).then_some(c - s.pre),
            post: (c >= s.post).then_some(c - s.post),
            seed: self.seed ^ (i as u32).wrapping_mul(0x01000193) ^ (self.pack as u32) << 24,
        }
    }

    /// The cards layer for an area `w` x `h` (logical pixels): the cards,
    /// their effects and any popup.
    pub fn sprites(&self, (w, h): (f32, f32), now: Instant) -> Vec<Sprite> {
        let mut out = Vec::new();
        if self.done || self.plan.is_empty() {
            return out;
        }
        let cards = &self.packs[self.pack];
        let moments: Vec<Moment> = (0..cards.len()).map(|i| self.moment(i)).collect();
        let (mx, my) = modal_origin((w, h), &moments);
        let dim = moments.iter().map(fx::dim).fold(0.0, f32::max);
        // A card's pose, or none before it is dealt.
        let pose = |i: usize| -> Option<(Pose, f32)> {
            let s = &self.plan[i];
            let since = self.clock - s.deal;
            if since < 0.0 {
                return None;
            }
            let d = fx::ease_out(since / DEAL_SECS);
            let [x, y, cw, ch] = card_rect(cards.len(), i);
            let (dx, dy, tilt) = fx::wobble(&moments[i]);
            let k = ((self.clock - s.flip) / (s.post - s.flip)).clamp(0.0, 1.0);
            let turn = if self.clock < s.flip { 0.0 } else { fx::turn(k) };
            let p = Pose { x: mx + x + cw / 2.0 + dx, y: my + y + ch / 2.0 + dy + 30.0 * (1.0 - d), w: cw, h: ch, turn, tilt };
            Some((p, d))
        };
        for (i, m) in moments.iter().enumerate() {
            if let Some((p, _)) = pose(i) {
                fx::rays(m, p.x, p.y, &mut out);
            }
        }
        // A Secret's card stays lit over the dimmed rest.
        let lifted = |i: usize| moments[i].rarity == Rarity::Secret && moments[i].pre.is_some();
        for top in [false, true] {
            if top && dim > 0.0 {
                out.push(Sprite::rect([0.0, 0.0, w, h], [0.0, 0.0, 0.0, 0.78 * dim], Blend::Normal));
            }
            for (i, m) in moments.iter().enumerate() {
                if lifted(i) != top {
                    continue;
                }
                let Some((p, d)) = pose(i) else { continue };
                if let Some((r, c)) = fx::halo(m) {
                    glow(fx::rect_of(&p), r, c, &mut out);
                }
                out.push(Sprite::Card { pose: p, face: cards[i].id, big: false, tint: [1.0, 1.0, 1.0, d], blend: Blend::Normal, hide_below: 0.0, clip: None });
                fx::over_card(m, &p, cards[i].id, &mut out);
            }
        }
        for (i, m) in moments.iter().enumerate() {
            if let Some((p, _)) = pose(i) {
                fx::sparks(m, p.x, p.y, p.w, p.h, &mut out);
            }
        }
        let flash = moments.iter().map(fx::stage_flash).fold(0.0, f32::max);
        if flash > 0.0 {
            out.push(Sprite::rect([0.0, 0.0, w, h], fx::rgba(0xffd6ee, flash), Blend::Normal));
        }
        if let Some(p) = &self.popup {
            let (t, alpha) = p.age(now);
            fx::popup_sprites(p.ace, p.card, p.seed, t, alpha, &fx::Frame::new(w, h), &mut out);
        }
        out
    }
}

/// The timeline of a pack's cards.
fn plan(cards: &[PackCard], ace: impl Fn(CardId) -> Option<Ace>) -> Vec<Slot> {
    let n = cards.len();
    let mut t = DEAL_START + DEAL_GAP * n.saturating_sub(1) as f32 + DEAL_SECS + DEAL_REST;
    cards
        .iter()
        .enumerate()
        .map(|(i, c)| {
            let r = c.rarity;
            let pre = t;
            let flip = pre + fx::pre_secs(r);
            let post = flip + fx::flip_secs(r);
            let end = post + fx::post_secs(r);
            let last = i + 1 == n;
            let next = end + if last { PACK_PAUSE } else if fx::big(r) { PAUSE_BIG } else { PAUSE };
            t = next;
            Slot { deal: DEAL_START + DEAL_GAP * i as f32, pre, flip, post, end, next, ace: ace(c.id) }
        })
        .collect()
}

/// Card `i` of `n`'s rectangle in the modal: x, y, w, h.
fn card_rect(n: usize, i: usize) -> [f32; 4] {
    let split = n.div_ceil(2).max(n.min(5));
    let (row, col, in_row) = if i < split { (0, i, split) } else { (1, i - split, n - split) };
    let rows = if n > split { 2 } else { 1 };
    let row_w = in_row as f32 * CARD_W + in_row.saturating_sub(1) as f32 * GAP_X;
    // One row sits in the middle of the two rows' space.
    let top = GRID_TOP + if rows == 1 { (CARD_H + GAP_Y) / 2.0 } else { 0.0 };
    [(MODAL_W - row_w) / 2.0 + col as f32 * (CARD_W + GAP_X), top + row as f32 * (CARD_H + GAP_Y), CARD_W, CARD_H]
}

/// The area the modal is centred in: the window above the controls ribbon.
pub fn area(window: &Window) -> (f32, f32) {
    let (w, h) = crate::scale::viewport(window);
    (w, (h - nav::RIBBON_H).max(1.0))
}

/// The modal's corner in the area, jolted by big reveals.
fn modal_origin((w, h): (f32, f32), moments: &[Moment]) -> (f32, f32) {
    let (jx, jy) = moments.iter().map(fx::jolt).fold((0.0, 0.0), |a, b| (a.0 + b.0, a.1 + b.1));
    ((w - MODAL_W) / 2.0 + jx, (h - MODAL_H) / 2.0 + jy)
}

pub fn rarity_color(r: Rarity) -> Hsla {
    match r {
        Rarity::Common => hsla(0.0, 0.0, 0.75, 1.0),
        Rarity::ShortPrint => hsla(0.0, 0.0, 0.9, 1.0),
        Rarity::Rare => rgb(0x60a5fa).into(),
        Rarity::Super => rgb(0xa78bfa).into(),
        Rarity::Ultra => rgb(0xfacc15).into(),
        Rarity::Secret => rgb(0xf472b6).into(),
    }
}

/// Handle a key press while the modal is open.
pub fn key_down(this: &mut AppView, key: &str, held: bool, cx: &mut Context<AppView>) {
    let Some(slot) = this.opening_mut() else { return };
    let Some(o) = slot else { return };
    match key {
        "space" | "z" if !o.done => {
            if !held && !o.dismiss() {
                o.set_fast(true);
            }
        }
        "a" | "enter" if !o.done => o.skip(),
        "enter" | "escape" if o.done => return close(this, cx),
        _ => return,
    }
    cx.notify();
}

/// Handle a key let go while the modal is open.
pub fn key_up(this: &mut AppView, key: &str, cx: &mut Context<AppView>) {
    if let Some(Some(o)) = this.opening_mut()
        && matches!(key, "space" | "z")
    {
        o.set_fast(false);
        cx.notify();
    }
}

/// The controller's A: hold to speed up; ends a popup. Whether an opening
/// took it.
pub fn press_a(this: &mut AppView) -> bool {
    match this.opening_mut() {
        Some(Some(o)) if !o.done => {
            if !o.dismiss() {
                o.set_fast(true);
            }
            true
        }
        _ => false,
    }
}

/// The controller's A let go.
pub fn release_a(this: &mut AppView) {
    if let Some(Some(o)) = this.opening_mut() {
        o.set_fast(false);
    }
}

fn select(this: &mut AppView, id: CardId, cx: &mut Context<AppView>) {
    if let Some(Some(o)) = this.opening_mut()
        && o.selected != Some(id)
    {
        o.selected = Some(id);
        o.selected_since = Some(Instant::now());
        o.info_text.set_offset(point(px(0.0), px(0.0)));
    }
    cx.notify();
}

fn close(this: &mut AppView, cx: &mut Context<AppView>) {
    if let Some(slot) = this.opening_mut() {
        *slot = None;
    }
    cx.notify();
}

/// The modal over a dimmed backdrop, filling its (relative) parent.
pub fn render(
    o: &Opening,
    focus: &FocusHandle,
    db: &CardDb,
    img_dir: &Path,
    pack_dir: &Path,
    window: &mut Window,
    cx: &mut Context<AppView>,
) -> Stateful<Div> {
    let area = area(window);
    let moments: Vec<Moment> = if o.done || o.plan.is_empty() { Vec::new() } else { (0..o.plan.len()).map(|i| o.moment(i)).collect() };
    let (mx, my) = modal_origin(area, &moments);
    let (jx, jy) = (mx - (area.0 - MODAL_W) / 2.0, my - (area.1 - MODAL_H) / 2.0);
    let body = if o.done {
        summary(o, db, img_dir, cx)
    } else {
        // Keep drawing while cards are turning.
        window.request_animation_frame();
        // The controller needs something to be on: A speeds up (see
        // `press_a`), X opens everything.
        let whole = Bounds::new(point(px(0.0), px(0.0)), window.viewport_size());
        nav::spot(Target::new("pack-reveal").layer(1), whole, cx, |_, _, _| {});
        opening(o, db, pack_dir)
    };
    let modal = v_flex()
        .id("pack-modal")
        .track_focus(focus)
        .on_key_down(cx.listener(|this, ev: &KeyDownEvent, _, cx| {
            key_down(this, &ev.keystroke.key, ev.is_held, cx);
        }))
        .on_key_up(cx.listener(|this, ev: &KeyUpEvent, _, cx| key_up(this, &ev.keystroke.key, cx)))
        .w(px(MODAL_W))
        .h(px(MODAL_H))
        .relative()
        .left(px(jx))
        .top(px(jy))
        .flex_none()
        .p_5()
        .gap_3()
        .text_color(crate::theme::fg())
        .child(crate::widgets::cy::plate(crate::widgets::cy::CUT, crate::widgets::cy::Paint::panel()))
        .child(crate::widgets::cy::brackets(crate::theme::cy(), 6.0))
        .child(body);
    // The summary's card: its own panel at the left.
    let info = o.done.then(|| summary_info(o, db, img_dir)).flatten();
    let modal = h_flex().gap(px(INFO_GAP)).items_center().children(info).child(modal);
    let held = |on: bool| move |this: &mut AppView, _: &MouseUpEvent, _: &mut Window, cx: &mut Context<AppView>| {
        if let Some(Some(o)) = this.opening_mut() {
            o.set_fast(on);
            cx.notify();
        }
    };
    div()
        .id("pack-modal-backdrop")
        .absolute()
        .inset_0()
        .flex()
        .items_center()
        .justify_center()
        .bg(crate::theme::dimmer())
        // Block the shop underneath (clicks, hover and scrolling).
        .occlude()
        // Holding the mouse button speeds up; a click ends a popup.
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|this, _: &MouseDownEvent, _, cx| {
                if let Some(Some(o)) = this.opening_mut()
                    && !o.done
                    && !o.dismiss()
                {
                    o.set_fast(true);
                    cx.notify();
                }
            }),
        )
        .on_mouse_up(MouseButton::Left, cx.listener(held(false)))
        .on_mouse_up_out(MouseButton::Left, cx.listener(held(false)))
        .child(modal)
        .children((!o.done).then(|| {
            let layer = o.frame.clone().map(|f| img(ImageSource::Render(f)).size_full());
            div().absolute().inset_0().children(layer)
        }))
        .children((!o.done).then(|| overlay(o, db, &moments, area, (mx, my))))
}

/// An opened pack's wrapper, and the most cards that leave room for it.
const WRAPPER_W: f32 = 92.0;
const WRAPPER_CARDS: usize = 9;

/// The opening's words: the set's name and the pack count. (The keys are
/// in the controls ribbon.)
/// One of Spirit Mode's own packs shows its wrapper too, in the room left of
/// the second row of cards.
fn opening(o: &Opening, db: &CardDb, pack_dir: &Path) -> Div {
    let set = o.codes.get(o.pack).and_then(|c| db.set(c)).filter(|s| s.is_spirit() && o.packs[o.pack].len() <= WRAPPER_CARDS);
    let wrapper = set.map(|s| crate::widgets::card_detail::pack_picture(pack_dir, s, WRAPPER_W, WRAPPER_W * 2.0).absolute().left(px(4.0)).bottom(px(86.0)));
    v_flex().relative().size_full().children(wrapper).child(
        h_flex()
            .justify_between()
            .child(crate::widgets::cy::title(o.set_names.get(o.pack).cloned().unwrap_or_default(), 22.0))
            .child(div().text_lg().child(format!("Pack {} / {}", o.pack + 1, o.packs.len()))),
    )
}

/// What gpui draws over the cards layer: the rarity badges and NEW
/// stamps, the "SECRET RARE" title and a popup's words.
fn overlay(o: &Opening, db: &CardDb, moments: &[Moment], area: (f32, f32), (mx, my): (f32, f32)) -> Div {
    let mut layer = div().absolute().inset_0();
    let cards = &o.packs[o.pack.min(o.packs.len() - 1)];
    let dim = moments.iter().map(fx::dim).fold(0.0, f32::max);
    // An ace's popup covers the cards (in the layer under this one): what
    // sits on them goes while it shows, and comes back as it fades.
    let now = Instant::now();
    let shown = 1.0 - o.popup.as_ref().map_or(0.0, |p| p.age(now).1);
    for (i, m) in moments.iter().enumerate() {
        let Some(t) = m.post else { continue };
        let [x, y, w, _] = card_rect(cards.len(), i);
        let (dx, dy, _) = fx::wobble(m);
        let (x, y) = (mx + x + dx, my + y + dy);
        let lit = shown * if m.rarity == Rarity::Secret { 1.0 } else { 1.0 - dim };
        if lit <= 0.01 {
            continue;
        }
        if let Some(text) = fx::badge(m.rarity) {
            // Pops in: 0, past full size, settling (0.32s).
            let u = (t / 0.32).clamp(0.0, 1.0);
            let s = if u < 0.6 { 1.3 * fx::ease(u / 0.6) } else { 1.3 - 0.3 * fx::ease((u - 0.6) / 0.4) };
            if s > 0.05 {
                layer = layer.child(badge(text, m.rarity, s).absolute().right(px(area.0 - (x + w + 9.0))).top(px(y - 9.0)).opacity(lit));
            }
        }
        if cards[i].new {
            layer = layer.child(
                div()
                    .absolute()
                    // Off the top-left corner, as the badge hangs off the
                    // top-right: clear of the card's name.
                    .left(px(x - 9.0))
                    .top(px(y - 9.0))
                    .px_1()
                    .bg(rgb(crate::theme::LIME))
                    .text_color(rgb(0x02070d))
                    .font_family(crate::theme::DISPLAY)
                    .font_weight(FontWeight::BOLD)
                    .text_size(px(10.0))
                    .opacity(lit)
                    .child("NEW"),
            );
        }
    }
    if let Some((alpha, wiped)) = moments.iter().find_map(fx::secret_title)
        && shown > 0.01
    {
        // Wiping in from the left: the title, cut to how much shows.
        let title = fx::chroma("Secret Rare", 46.0, 4.0, crate::theme::c(0xffffff));
        layer = layer.child(
            div()
                .absolute()
                .left_0()
                .right_0()
                .top(px((my - 64.0).max(6.0)))
                .flex()
                .justify_center()
                .opacity(alpha * shown)
                .child(div().w(px(560.0 * wiped)).overflow_hidden().child(div().w(px(560.0)).flex().justify_center().child(title))),
        );
    }
    if let Some(p) = &o.popup {
        let (t, alpha) = p.age(now);
        let (name, atk, def) = db.get(p.card).map_or((String::new(), 0, 0), |c| (c.name.clone(), c.atk, c.def));
        layer = layer.child(fx::popup_text(p.ace, &name, atk, def, t, alpha, &fx::Frame::new(area.0, area.1)));
    }
    layer
}

/// A rarity's corner badge, `s` times its size (also the shop's pack
/// window's).
pub(crate) fn badge(text: &'static str, r: Rarity, s: f32) -> Div {
    let bg: Background = match r {
        Rarity::Ultra => linear_gradient(135.0, linear_color_stop(rgb(0xfff2a8), 0.0), linear_color_stop(rgb(0xd89a00), 1.0)),
        Rarity::Secret => linear_gradient(135.0, linear_color_stop(rgb(0xff8ad8), 0.0), linear_color_stop(rgb(0x19f0ff), 1.0)),
        _ => rarity_color(r).into(),
    };
    div()
        .px(px(7.0 * s))
        .pt(px(3.0 * s))
        .pb(px(2.0 * s))
        .bg(bg)
        .text_color(rgb(0x02070d))
        .font_family(crate::theme::DISPLAY)
        .font_weight(FontWeight::EXTRA_BOLD)
        .text_size(px(12.0 * s))
        .line_height(px(14.0 * s))
        .child(text)
}

/// The cards pulled, one entry each: how many, the best rarity, whether
/// new; the rarest first.
fn pulled(o: &Opening, db: &CardDb) -> Vec<(CardId, u32, Rarity, bool)> {
    let mut pulled: BTreeMap<CardId, (u32, Rarity, bool)> = BTreeMap::new();
    for c in o.packs.iter().flatten() {
        let e = pulled.entry(c.id).or_insert((0, c.rarity, false));
        e.0 += 1;
        e.1 = e.1.max(c.rarity);
        e.2 |= c.new;
    }
    let name = |id: CardId| db.get(id).map(|c| c.name.clone()).unwrap_or_default();
    let mut list: Vec<(CardId, u32, Rarity, bool)> = pulled.into_iter().map(|(id, (n, r, new))| (id, n, r, new)).collect();
    list.sort_by_key(|&(id, _, r, new)| (Reverse(r), Reverse(new), name(id)));
    list
}

/// The summary's card info panel, beside the modal (as the pack viewer's
/// and the Trunk's): the name, the picture with its stats, the rarity
/// with the copies pulled, the text.
fn summary_info(o: &Opening, db: &CardDb, img_dir: &Path) -> Option<Div> {
    use crate::theme;
    use crate::widgets::{card_detail, cy};
    let list = pulled(o, db);
    let id = o.selected.or_else(|| list.first().map(|c| c.0))?;
    let &(_, n, r, new) = list.iter().find(|c| c.0 == id)?;
    let card = db.get(id)?;
    let name = card.name.clone();
    let copies = h_flex()
        .flex_none()
        .gap_2()
        .items_center()
        .child(card_detail::rarity_tag(r, true))
        .child(div().text_sm().text_color(theme::muted()).child(format!("×{n} pulled")))
        .children(new.then(|| div().text_sm().text_color(rgb(theme::LIME)).font_weight(FontWeight::BOLD).child("NEW")));
    Some(
        v_flex()
            .w(px(INFO_W))
            .h(px(MODAL_H))
            .flex_none()
            .relative()
            .p_5()
            .gap(px(10.0))
            .text_color(theme::fg())
            .child(cy::plate(cy::CUT, cy::Paint::panel()))
            .child(cy::brackets(theme::cy(), 6.0))
            .child(div().w_full().min_w_0().flex_none().child(crate::widgets::marquee::marquee("summary-card-name", &o.info_name, o.selected_since, move || cy::title(&name, 18.0))))
            .child(
                h_flex()
                    .flex_none()
                    .gap(px(14.0))
                    .items_start()
                    .child(card_detail::framed(card_path(img_dir, id).into(), INFO_ART_W))
                    .child(crate::widgets::card_info::stats_beside(card, None)),
            )
            .child(copies)
            .child(card_detail::text_box("summary-card-text", card.text.clone(), theme::fg(), 13.0, &o.info_text)),
    )
}

fn summary(o: &Opening, db: &CardDb, img_dir: &Path, cx: &mut Context<AppView>) -> Div {
    let list = pulled(o, db);
    let new_count = list.iter().filter(|c| c.3).count();
    let selected = o.selected.or_else(|| list.first().map(|c| c.0));
    let rare_count = o.packs.iter().flatten().filter(|c| c.rarity.is_rare_slot()).count();

    let tiles = list
        .into_iter()
        .enumerate()
        .map(|(i, (id, n, r, new))| {
            let badge = if new { format!("NEW ×{n}") } else { format!("×{n}") };
            let tile = card_tile(
                ("summary", id as usize),
                card_path(img_dir, id),
                SUMMARY_CARD_W,
                Some(badge),
                selected == Some(id),
                false,
            );
            let target = Target::new(("summary", id as usize))
                .layer(1)
                .primary_if(i == 0)
                .scroll(&o.summary_scroll)
                .on_focus(move |this, _, cx| select(this, id, cx));
            v_flex()
                .w(px(SUMMARY_CARD_W))
                .flex_none()
                .gap_1()
                .items_center()
                .child(nav::tile(target, tile, cx, Some(Box::new(move |this, _, cx| select(this, id, cx)))))
                .child(div().h(px(14.0)).text_xs().text_color(rarity_color(r)).child(r.label()))
        })
        .collect::<Vec<_>>();
    v_flex()
        .size_full()
        .gap_3()
        .child(
            h_flex()
                .justify_between()
                .items_end()
                .child(crate::widgets::cy::title("Opening summary", 22.0))
                .child(div().text_sm().text_color(hsla(0.0, 0.0, 1.0, 0.7)).child(format!(
                    "{} pack{} · {} cards · {} rare or better · {} new",
                    o.packs.len(),
                    if o.packs.len() == 1 { "" } else { "s" },
                    o.total_cards(),
                    rare_count,
                    new_count
                ))),
        )
        .child(
            h_flex()
                .flex_1()
                .min_h_0()
                .items_start()
                .gap_3()
                .child(
                    div()
                        .id("summary-grid")
                        .flex_1()
                        .min_w_0()
                        .h_full()
                        .overflow_y_scroll()
                        .track_scroll(&o.summary_scroll)
                        .child(h_flex().flex_wrap().gap_3().children(tiles)),
                ),
        )
        .child(
            h_flex().justify_end().child(nav::button(
                Target::new("summary-close").layer(1),
                Btn::new("summary-close").primary().label("Close"),
                false,
                cx,
                |this, _, cx| close(this, cx),
            )),
        )
}

#[cfg(test)]
mod tests {
    // Not `super::*`: gpui's `test` macro would shadow the built-in one.
    use std::time::Instant;

    use duel_core::{CardId, Rarity};

    use super::{Ace, Cue, DEAL_SECS, GRID_TOP, MODAL_H, MODAL_W, Opening, PackCard, Popup, PopupSound, card_rect, plan};

    fn opening(rarities: &[Rarity]) -> Opening {
        let cards = rarities.iter().enumerate().map(|(i, &rarity)| PackCard { id: i as CardId + 1, rarity, new: false }).collect();
        let mut o = Opening::new(vec!["Test".into()], vec![cards]);
        o.plan = plan(&o.packs[0], |_| None);
        o
    }

    /// Run the reveal in 10ms frames until `secs` (or it ends), collecting cues.
    fn run(o: &mut Opening, start: Instant, secs: f32) -> Vec<Cue> {
        let mut cues = Vec::new();
        let mut t = 0.0;
        while t <= secs && !o.done {
            cues.extend(o.advance(start + std::time::Duration::from_secs_f32(t)));
            t += 0.01;
        }
        cues
    }

    #[test]
    fn build_ups_come_before_the_big_flips() {
        let o = opening(&[Rarity::Common, Rarity::Ultra, Rarity::Secret]);
        let p = &o.plan;
        assert_eq!(p[0].pre, p[0].flip);
        assert!((p[1].flip - p[1].pre - 1.1).abs() < 1e-5);
        assert!((p[2].flip - p[2].pre - 1.4).abs() < 1e-5);
        assert!((p[0].post - p[0].flip - 0.3).abs() < 1e-5 && (p[1].post - p[1].flip - 0.6).abs() < 1e-5);
        // One after another, each dealt before any turns.
        assert!(p.windows(2).all(|w| w[0].next == w[1].pre));
        assert!(p.iter().all(|s| s.deal + DEAL_SECS < p[0].pre));
    }

    #[test]
    fn every_cue_plays_once() {
        let mut o = opening(&[Rarity::Common, Rarity::Rare, Rarity::Ultra]);
        let cues = run(&mut o, Instant::now(), 30.0);
        assert!(o.done);
        let count = |c: Cue| cues.iter().filter(|&&x| x == c).count();
        assert_eq!(count(Cue::Deal), 3);
        assert_eq!(count(Cue::Build(Rarity::Ultra)), 1);
        assert_eq!(cues.iter().filter(|c| matches!(c, Cue::Flip(_))).count(), 3);
        assert_eq!(count(Cue::Reveal(Rarity::Rare)), 1);
        assert_eq!(count(Cue::Reveal(Rarity::Ultra)), 1);
        // The build-up's sound comes before that card's flip.
        let build = cues.iter().position(|&c| c == Cue::Build(Rarity::Ultra)).unwrap();
        assert_eq!(cues[build + 1], Cue::Flip(3));
    }

    #[test]
    fn speeding_up_only_runs_the_clock_faster() {
        let start = Instant::now();
        let mut slow = opening(&[Rarity::Common; 9]);
        let mut fast = opening(&[Rarity::Common; 9]);
        fast.set_fast(true);
        fast.set_fast(true);
        run(&mut slow, start, 1.0);
        run(&mut fast, start, 1.0);
        assert!((fast.clock - 4.0 * slow.clock).abs() < 0.05, "{} vs {}", fast.clock, slow.clock);
        fast.set_fast(false);
        assert!(!fast.fast);
    }

    #[test]
    fn an_ace_stops_the_reveal_until_dismissed() {
        let cards = vec![PackCard { id: 1, rarity: Rarity::Common, new: false }, PackCard { id: 89631139, rarity: Rarity::Ultra, new: false }];
        let mut o = Opening::new(vec!["Test".into()], vec![cards]);
        o.plan = plan(&o.packs[0], |id| (id == 89631139).then_some(Ace::BlueEyes));
        let start = Instant::now();
        let cues = run(&mut o, start, 8.0);
        assert!(cues.contains(&Cue::Popup(Ace::BlueEyes, PopupSound::Open)));
        let p = o.popup.as_ref().expect("the popup is up");
        assert_eq!(p.card, 89631139);
        let held = o.clock;
        assert!((held - o.plan[1].end).abs() < 1e-5);
        assert!(o.dismiss());
        assert!(!o.dismiss());
        assert_eq!(o.advance(Instant::now()), vec![Cue::PopupGone]);
    }

    #[test]
    fn opening_all_ends_a_popup_and_shows_the_summary() {
        let mut o = opening(&[Rarity::Common]);
        o.skip();
        assert!(o.done);
        o.set_fast(true);
        assert!(!o.fast);
    }

    #[test]
    fn cards_sit_in_rows_inside_the_modal() {
        for n in [1, 5, 9] {
            for i in 0..n {
                let [x, y, w, h] = card_rect(n, i);
                assert!(x >= 0.0 && x + w <= MODAL_W && y >= GRID_TOP && y + h <= MODAL_H - 40.0, "{n} cards: #{i} at {x},{y}");
            }
        }
        // Five on top, four below.
        assert_eq!(card_rect(9, 4)[1], card_rect(9, 0)[1]);
        assert!(card_rect(9, 5)[1] > card_rect(9, 4)[1]);
    }

    /// With `PACK_OUT` set: the cards layer at moments worth looking at,
    /// drawn over the modal's dark backdrop, as PNGs in that folder.
    #[test]
    fn render_snapshots() {
        use std::path::Path;

        use crate::paths::ROOT;
        use crate::scene::Renderer;

        let Ok(out) = std::env::var("PACK_OUT") else { return };
        let mut r = Renderer::new(
            Path::new(&format!("{ROOT}/assets/textures/linkevo/Textures")),
            Path::new(&format!("{ROOT}/assets/img/cards_cropped")),
        )
        .unwrap();
        let (w, h) = (1280.0, 760.0);
        let card = |id, rarity| PackCard { id, rarity, new: false };
        let pack = |last: PackCard| {
            let mut v: Vec<PackCard> = [76184692, 32274490, 89091579, 40374923, 90357090, 9159938, 77827521].iter().map(|&id| card(id, Rarity::Common)).collect();
            v.insert(3, card(61854111, Rarity::ShortPrint));
            v.push(last);
            v
        };
        let save = |name: &str, o: &Opening, r: &mut Renderer, now: Instant| {
            r.preload_faces(o.packs.iter().flatten().map(|c| c.id));
            let c = r.render_sprites(w as usize, h as usize, 1.0, &o.sprites((w, h), now)).unwrap();
            // Over the backdrop's colour, as gpui would show it.
            let img = image::RgbaImage::from_fn(c.w as u32, c.h as u32, |x, y| {
                let i = (y as usize * c.w + x as usize) * 4;
                let (b, g, rr, a) = (c.px[i] as f32, c.px[i + 1] as f32, c.px[i + 2] as f32, c.px[i + 3] as f32 / 255.0);
                let bg = [8.0, 16.0, 26.0];
                image::Rgba([rr * a + bg[0] * (1.0 - a), g * a + bg[1] * (1.0 - a), b * a + bg[2] * (1.0 - a), 255.0].map(|v| v as u8))
            });
            img.save(format!("{out}/{name}.png")).unwrap();
        };
        let now = Instant::now();
        for (name, last, times) in [
            ("rare", card(37421579, Rarity::Rare), &[0.25, 0.3, 0.45, 0.7, 1.2][..]),
            ("super", card(45231177, Rarity::Super), &[0.05, 0.3, 1.0, 2.2][..]),
            ("ultra", card(6368038, Rarity::Ultra), &[-0.6, -0.2, 0.05, 0.25, 0.6, 1.5][..]),
            ("secret", card(39111158, Rarity::Secret), &[-0.9, -0.3, 0.05, 0.2, 0.5, 1.2][..]),
        ] {
            let mut o = Opening::new(vec!["Test".into()], vec![pack(last)]);
            o.plan = plan(&o.packs[0], |_| None);
            // Times are from the last card's reveal (negative: before it).
            let post = o.plan[8].post;
            for (k, t) in times.iter().enumerate() {
                o.clock = post + t;
                save(&format!("{name}_{k}"), &o, &mut r, now);
            }
        }
        // The deal, a card mid-turn, the SP's glint.
        let mut o = Opening::new(vec!["Test".into()], vec![pack(card(37421579, Rarity::Rare))]);
        o.plan = plan(&o.packs[0], |_| None);
        for (name, at) in [("deal", o.plan[4].deal + 0.1), ("turning", o.plan[1].flip + 0.15), ("sp", o.plan[3].post + 0.25)] {
            o.clock = at;
            save(name, &o, &mut r, now);
        }
        // Each ace's popup, part way in.
        for (ace, id, times) in [
            (Ace::BlueEyes, 89631139, &[0.1, 0.6, 1.6, 3.0][..]),
            (Ace::RedEyes, 74677422, &[0.4, 1.3, 3.0][..]),
            (Ace::DarkMagician, 46986414, &[0.6, 1.5, 3.0][..]),
            (Ace::Exodia, 33396948, &[0.5, 1.3, 2.5, 3.5][..]),
        ] {
            let mut o = Opening::new(vec!["Test".into()], vec![pack(card(id, Rarity::Ultra))]);
            o.plan = plan(&o.packs[0], |_| None);
            o.clock = o.plan[8].end;
            for (k, &t) in times.iter().enumerate() {
                let at = now - std::time::Duration::from_secs_f32(t);
                o.popup = Some(Popup { ace, card: id, at, closing: None, seed: 7, heard: 9 });
                save(&format!("ace_{ace:?}_{k}"), &o, &mut r, now);
            }
        }
    }
}
