//! A duelist unlocked (or a Duel Spirit, whose picture and kit are
//! `spirit::unlock`'s): one screen for each the profile has just opened,
//! after the run-end screen (a run won as the duelist before them in the
//! chain) or after a duel's Victory scorecard (a feat). The mockup is
//! `docs/design/ui-themes/unlock.js`.
//!
//! The reveal, in seconds from the screen's start: the frame comes in
//! holding the duelist's silhouette and a lock (0–0.5); the lock shakes
//! (0.5–0.9) and bursts (0.95: shackle up, body down, shards, a flash,
//! shockwave rings); a scan line sweeps down leaving the portrait in colour
//! (1.05–1.75); the name stamps in; the right column comes in from 1.4.
//! Rays turn and sparks rise for as long as it's up. A (Continue) before
//! the reveal is done skips to its end.

use duel_core::plat::time::{Duration, Instant};

use duel_core::rogue::{CharacterDef, Loadout, Profile, RogueData, UnlockRule};
use duel_core::{CardDb, Mode};
use gpui_kit::*;
use crate::scale::px;
use gpui_kit::base::{h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;

use crate::app::AppView;
use crate::paths::{card_path, Paths};
use crate::screens::rogue::sigil_icon;
use crate::screens::spirit;
use crate::theme;
use crate::widgets::backdrop;
use crate::widgets::card_detail::{card_image, text_box};
use crate::widgets::cy::{self, Btn};
use crate::widgets::nav::{self, Target};
use crate::widgets::tilted::tilted;
use crate::files::{Files, img};

/// Seconds until the reveal is over (A skips to here).
pub(crate) const REVEAL_SECS: f32 = 2.4;
pub(crate) const BURST: f32 = 0.95;
pub(crate) const WIPE_AT: f32 = 1.05;
pub(crate) const WIPE_SECS: f32 = 0.7;
const RIGHT_AT: f32 = 1.4;

/// The portrait frame (the mockup's .ul-frame) and where it stands.
const FRAME_X: f32 = 110.0;
const FRAME_Y: f32 = 60.0;
const FRAME_W: f32 = 380.0;
const FRAME_H: f32 = 480.0;
const PLATE_W: f32 = FRAME_W + 120.0;
/// The right column.
const RIGHT_X: f32 = 590.0;
const RIGHT_W: f32 = 600.0;
/// The pack fan and the staple cards.
const PACK_W: f32 = 72.0;
const PACK_H: f32 = 132.0;
const FAN_W: f32 = 168.0;
const FAN_H: f32 = 150.0;
const STAPLE_W: f32 = 92.0;
/// Room beside the fan for the staples (Mokuba's 4 come out smaller).
const STAPLES_ROOM: f32 = 370.0;
const RELIC_SIDE: f32 = 84.0;

/// Where Continue goes after the last unlock.
pub(crate) enum AfterUnlock {
    /// The run's hub (a run still going, after a duel's Victory).
    Hub,
    /// The save slots (after Finish run), with Finish's error, if any.
    Slots { mode: Mode, error: Option<String> },
}

pub(crate) struct UnlockState {
    /// The mode they are of: its duelists, or its Spirits.
    pub mode: Mode,
    /// The duelists unlocked (their ids), shown one after another.
    pub ids: Vec<String>,
    /// The one on screen.
    pub at: usize,
    /// When it came up.
    pub started: Instant,
    pub then: AfterUnlock,
    pub relic_scroll: ScrollHandle,
}

impl UnlockState {
    pub(crate) fn new(mode: Mode, ids: Vec<String>, then: AfterUnlock) -> Self {
        Self { mode, ids, at: 0, started: Instant::now(), then, relic_scroll: ScrollHandle::new() }
    }

    /// Seconds since the one on screen came up.
    fn t(&self) -> f32 {
        self.started.elapsed().as_secs_f32()
    }

    /// A: skip the reveal to its end (`true`), else nothing to skip.
    pub(crate) fn skip(&mut self) -> bool {
        if self.t() >= REVEAL_SECS {
            return false;
        }
        self.started = Instant::now() - Duration::from_secs_f32(REVEAL_SECS);
        true
    }

    /// On to the next unlock (`true`), or none is left.
    pub(crate) fn next(&mut self) -> bool {
        if self.at + 1 >= self.ids.len() {
            return false;
        }
        self.at += 1;
        self.started = Instant::now();
        self.relic_scroll = ScrollHandle::new();
        true
    }
}

pub(crate) fn ease(x: f32) -> f32 {
    1.0 - (1.0 - x.clamp(0.0, 1.0)).powi(3)
}

/// 0 → 1 over `secs` from `at`.
pub(crate) fn span(t: f32, at: f32, secs: f32) -> f32 {
    ((t - at) / secs).clamp(0.0, 1.0)
}

pub(crate) fn render(state: &UnlockState, profile: &Profile, db: &CardDb, data: &RogueData, dirs: &Paths, cx: &mut Context<AppView>) -> Div {
    let Some(who) = state.ids.get(state.at).and_then(|id| data.character(id)) else { return div() };
    let t = state.t();
    let is_spirit = who.spirit.is_some();
    // Spirits not in the game yet aren't counted, as they aren't shown.
    let all: Vec<_> = data.characters.iter().filter(|c| !is_spirit || c.playable()).collect();
    let open = all.iter().filter(|c| c.open(profile)).count();
    // The count before this one: the later ones in the queue aren't in yet.
    let now = open.saturating_sub(state.ids.len() - 1 - state.at);
    let number = all.iter().position(|c| c.id == who.id).map_or(0, |i| i + 1);

    let (lead, middle) = if is_spirit { (spirit::LEAD, spirit::MIDDLE) } else { (theme::LIME, (FRAME_X + FRAME_W / 2.0, FRAME_Y + FRAME_H * 0.46)) };
    let (stage, bloom) = if is_spirit {
        (spirit::unlock_stage(who, t, dirs), (middle.0 / 1280.0, middle.1 / 800.0))
    } else {
        (stage(who, number, t, dirs), (0.234, 0.45))
    };

    div()
        .relative()
        .size_full()
        .overflow_hidden()
        // The bloom and rays behind the portrait, from the burst on.
        .child(div().absolute().inset_0().opacity(span(t, 1.0, 0.8)).child(backdrop::rays(bloom, 0.55, lead)))
        .child(sparks(t, lead))
        .child(rings(t, middle, lead))
        .child(stage)
        .child(right_column(state, who, now, all.len(), db, data, dirs, t))
        .child(
            div()
                .absolute()
                .right(px(90.0))
                .bottom(px(24.0))
                .opacity(ease((t - RIGHT_AT - 0.9) / 0.4))
                .child(nav::button(
                    Target::new("unlock-continue").primary(),
                    Btn::new("unlock-continue").primary().icon("arrow_forward").label("Continue"),
                    false,
                    cx,
                    |this, _, cx| this.unlock_continue(cx),
                )),
        )
        // The burst's flash, over everything.
        .child(div().absolute().inset_0().bg(theme::c(if is_spirit { 0xeee4ff } else { 0xeaffc4 })).opacity(flash(t)))
}

/// The burst's flash: up fast, then fading.
fn flash(t: f32) -> f32 {
    let k = (t - BURST) / 0.7;
    if !(0.0..1.0).contains(&k) {
        return 0.0;
    }
    if k < 0.12 { 0.75 * k / 0.12 } else { 0.75 * (1.0 - (k - 0.12) / 0.88) }
}

/// Sparks rising behind the portrait (a fixed scatter, so it's the same
/// every time), from the burst on.
fn sparks(t: f32, lead: u32) -> impl IntoElement {
    let clock = backdrop::clock();
    let show = span(t, 1.0, 0.4);
    canvas(
        |_, _, _| {},
        move |b, _, window, _| {
            if show <= 0.0 {
                return;
            }
            let (ox, oy) = (crate::scale::design(b.origin.x), crate::scale::design(b.origin.y));
            let h = crate::scale::design(b.size.height);
            for k in 0..34u32 {
                let x = 40.0 + ((k * 37 + 11) % 100) as f32 * 5.2;
                let secs = 2.6 + ((k * 7) % 10) as f32 / 4.0;
                let wait = ((k * 13) % 30) as f32 / 10.0;
                let f = ((clock + wait) / secs).fract();
                let alpha = if f < 0.1 { f / 0.1 } else { 1.0 - f } * show;
                let size = 2.0 + (k % 3) as f32;
                let color = match k % 4 {
                    0 => theme::c(theme::GOLD),
                    1 => theme::c(0xffffff),
                    _ => theme::c(lead),
                };
                let (cx, cy) = (ox + x + 24.0 * f, oy + h + 10.0 - f * (h + 20.0));
                let glow = Bounds::new(point(px(cx - size * 2.0), px(cy - size * 2.0)), size2(px(size * 4.0)));
                window.paint_quad(fill(glow, color.opacity(alpha * 0.18)).corner_radii(px(size * 2.0)));
                let dot = Bounds::new(point(px(cx - size / 2.0), px(cy - size / 2.0)), size2(px(size)));
                window.paint_quad(fill(dot, color.opacity(alpha)).corner_radii(px(size / 2.0)));
            }
        },
    )
    .absolute()
    .inset_0()
}

fn size2(s: Pixels) -> Size<Pixels> {
    size(s, s)
}

/// The portrait frame with its lock, and the name plate under it.
fn stage(who: &CharacterDef, number: usize, t: f32, dirs: &Paths) -> Div {
    let path = dirs.duelists.join(&who.portrait);
    let have = path.file_on_disk();
    let portrait = |p: &std::path::Path| img(p.to_path_buf()).absolute().top_0().left_0().w(px(FRAME_W)).h(px(FRAME_H)).object_fit(ObjectFit::Cover);
    // In: from the left, a jolt; then the shake before the burst.
    let in_k = span(t, 0.0, 0.5);
    let shake = if (0.5..0.9).contains(&t) { ((t - 0.5) * 70.0).sin() * 5.0 * (1.0 - (t - 0.5) / 0.4) } else { 0.0 };
    let dx = -26.0 * (1.0 - ease(in_k)) + shake;
    let lit = span(t, BURST, 0.2);
    let wipe = ease(span(t, WIPE_AT, WIPE_SECS));
    // The new colours glare white at first, then settle.
    let glare = (1.0 - span(t, WIPE_AT, 1.2)) * 0.7;
    let edge = if lit > 0.0 { theme::c(theme::LIME).opacity(0.5 + 0.5 * lit) } else { theme::ca(0x6a7c84, 0.9) };

    let mut frame = div()
        .absolute()
        .left(px(FRAME_X + dx))
        .top(px(FRAME_Y))
        .w(px(FRAME_W))
        .h(px(FRAME_H))
        .opacity(in_k)
        .overflow_hidden()
        .border_2()
        .border_color(edge)
        .bg(theme::c(0x03141c))
        .when(lit > 0.0, |d| d.shadow(cy::halo(theme::c(theme::LIME).opacity(0.35 * lit), 30.0)));
    if have {
        // Locked: the silhouette.
        frame = frame
            .child(portrait(&path).grayscale(true).opacity(0.22))
            .child(div().absolute().inset_0().bg(theme::ca(0x02121a, 0.55)))
            // Unlocked: the portrait in colour, wiped in from the top.
            .child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .w(px(FRAME_W))
                    .h(px(FRAME_H * wipe))
                    .overflow_hidden()
                    .child(portrait(&path))
                    .child(div().absolute().inset_0().bg(theme::c(0xf4ffe0)).opacity(glare)),
            );
    }
    // The scan line at the wipe's edge.
    if wipe > 0.0 && wipe < 1.0 {
        frame = frame.child(
            div()
                .absolute()
                .left_0()
                .top(px(FRAME_H * wipe - 2.0))
                .w(px(FRAME_W))
                .h(px(3.0))
                .bg(white())
                .shadow(cy::halo(theme::c(theme::LIME), 18.0)),
        );
    }
    frame = frame.child(lock(t, (FRAME_W / 2.0, FRAME_H * 0.46), theme::LIME)).child(
        div()
            .absolute()
            .right(px(14.0))
            .top(px(12.0))
            .px_2()
            .py_1()
            .border_1()
            .border_color(theme::cya(0.38))
            .bg(theme::ca(0x020c12, 0.8))
            .font_family(theme::DISPLAY)
            .text_color(theme::muted())
            .child(cy::spaced(&format!("NO. {number:02}"), 12.0, 0.2)),
    );

    div()
        .absolute()
        .inset_0()
        .child(frame)
        .child(plate(&who.name, FRAME_X + FRAME_W / 2.0, FRAME_Y + FRAME_H + 18.0, theme::c(theme::LIME), theme::c(theme::LIME), t))
}

/// The name plate, its middle at `x`: it stamps in once the portrait is lit.
pub(crate) fn plate(name: &str, x: f32, top: f32, color: Hsla, glow: Hsla, t: f32) -> Div {
    let k = ease(span(t, 1.55, 0.45));
    let lime = theme::c(theme::LIME);
    v_flex()
        .absolute()
        .left(px(x - PLATE_W / 2.0))
        .top(px(top - 14.0 * (1.0 - k)))
        .w(px(PLATE_W))
        .items_center()
        .gap(px(10.0))
        .opacity(k)
        .child(cy::glow(|| cy::title(name, if name.len() > 21 { 29.0 } else { 34.0 }).text_color(color), glow.opacity(0.5)))
        .child(
            h_flex()
                .relative()
                .h(px(30.0))
                .px_4()
                .gap_2()
                .items_center()
                .text_color(theme::c(0x0b1a00))
                .child(cy::slant(8.0, cy::Paint { edge: lime.into(), body: lime.into() }))
                .child(cy::ico("check", 16.0))
                .child(div().font_family(theme::DISPLAY).font_weight(FontWeight::BOLD).child(cy::spaced("NOW PLAYABLE", 12.0, 0.22))),
        )
}

/// The lock over the silhouette, its middle at (`cx`, `cy`): shaking, then bursting apart (shackle up
/// and left, body down and right, shards out).
pub(crate) fn lock(t: f32, (cx, cy): (f32, f32), lead: u32) -> Div {
    let k = span(t, BURST, 0.55);
    if k >= 1.0 {
        return div();
    }
    let metal = theme::c(0xcfe9ef);
    let shackle_k = k;
    let body_k = k * k;
    let shackle = div()
        .absolute()
        .left(px(cx - 26.0 - 60.0 * shackle_k))
        .top(px(cy - 82.0 - 120.0 * shackle_k))
        .w(px(52.0))
        .h(px(56.0))
        .border_l(px(9.0))
        .border_r(px(9.0))
        .border_t(px(9.0))
        .border_color(metal)
        .rounded_tl(px(26.0))
        .rounded_tr(px(26.0))
        .opacity(1.0 - shackle_k);
    let body = div()
        .absolute()
        .left(px(cx - 46.0 + 30.0 * body_k))
        .top(px(cy - 34.0 + 180.0 * body_k))
        .w(px(92.0))
        .h(px(76.0))
        .flex()
        .items_center()
        .justify_center()
        .bg(if k > 0.0 && k < 0.15 { white() } else { metal })
        .shadow(cy::halo(theme::cya(0.7), 24.0))
        .text_color(theme::c(0x02121a))
        .opacity(1.0 - body_k)
        .child(cy::ico("lock", 44.0));
    let shards = canvas(
        |_, _, _| {},
        move |b, _, window, _| {
            let s = span(t, BURST, 0.6);
            if s <= 0.0 || s >= 1.0 {
                return;
            }
            let (ox, oy) = (crate::scale::design(b.origin.x) + cx, crate::scale::design(b.origin.y) + cy);
            for i in 0..12 {
                let a = ((i * 30 + 8) as f32).to_radians();
                let (r0, r1) = (10.0 + 200.0 * s, 10.0 + 200.0 * s + 36.0 * s.max(0.2));
                let w = 4.0;
                let (dx, dy) = (a.cos(), a.sin());
                let (nx, ny) = (-dy * w / 2.0, dx * w / 2.0);
                let mut p = PathBuilder::fill();
                p.move_to(point(px(ox + dx * r0 + nx), px(oy + dy * r0 + ny)));
                p.line_to(point(px(ox + dx * r1 + nx), px(oy + dy * r1 + ny)));
                p.line_to(point(px(ox + dx * r1 - nx), px(oy + dy * r1 - ny)));
                p.line_to(point(px(ox + dx * r0 - nx), px(oy + dy * r0 - ny)));
                p.close();
                if let Ok(path) = p.build() {
                    window.paint_path(path, theme::c(lead).opacity(1.0 - s));
                }
            }
        },
    )
    .absolute()
    .inset_0();
    div().absolute().inset_0().child(shards).child(shackle).child(body)
}

/// Shockwave rings from the lock at `middle`, growing and fading after the burst.
fn rings(t: f32, middle: (f32, f32), lead: u32) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        move |b, _, window, _| {
            let (ox, oy) = (crate::scale::design(b.origin.x) + middle.0, crate::scale::design(b.origin.y) + middle.1);
            for (i, (delay, width, color)) in [(0.0, 3.0, lead), (0.13, 3.0, theme::CYAN), (0.27, 1.5, lead)].into_iter().enumerate() {
                let k = span(t, BURST + delay, 1.0);
                if k <= 0.0 || k >= 1.0 {
                    continue;
                }
                let r = 18.0 + 340.0 * ease(k) + i as f32;
                let mut p = PathBuilder::stroke(px(width));
                for s in 0..=72 {
                    let a = s as f32 * std::f32::consts::TAU / 72.0;
                    let q = point(px(ox + r * a.cos()), px(oy + r * a.sin()));
                    if s == 0 { p.move_to(q) } else { p.line_to(q) }
                }
                if let Ok(path) = p.build() {
                    window.paint_path(path, theme::c(color).opacity(1.0 - k));
                }
            }
        },
    )
    .absolute()
    .inset_0()
}

/// The title with the roster count beside it, what unlocked them, and their
/// Loadout I kit: packs, staple cards, the starting relic.
#[allow(clippy::too_many_arguments)]
fn right_column(state: &UnlockState, who: &CharacterDef, now: usize, total: usize, db: &CardDb, data: &RogueData, dirs: &Paths, t: f32) -> Div {
    // Each part comes in from the left after the one before.
    let enter = |i: usize, d: Div| {
        let k = ease((t - RIGHT_AT - i as f32 * 0.09) / 0.45);
        d.opacity(k).left(px(-26.0 * (1.0 - k)))
    };
    let is_spirit = who.spirit.is_some();
    let (title, count, icon) = if is_spirit { ("New Spirit", "DUEL SPIRITS", "auto_awesome") } else { ("New duelist", "DUELISTS", "swords") };
    let (kicker, label) = match &who.unlock_by {
        Some(UnlockRule::Feat { .. }) => ("Feat complete · access granted", "Feat"),
        Some(UnlockRule::Level(_)) => ("Challenge cleared · access granted", "Unlocked by"),
        _ => ("Run complete · access granted", "Unlocked by"),
    };
    let queue = (state.ids.len() > 1).then(|| {
        h_flex()
            .gap(px(6.0))
            .items_center()
            .children((0..state.ids.len()).map(|k| div().w(px(26.0)).h(px(6.0)).bg(if k <= state.at { theme::c(theme::LIME) } else { theme::cya(0.18) })))
            .child(div().ml_2().font_family(theme::DISPLAY).text_color(theme::muted()).child(cy::spaced(&format!("UNLOCK {} / {}", state.at + 1, state.ids.len()), 11.0, 0.2)))
    });
    let heading = v_flex()
        .flex_none()
        .gap(px(6.0))
        .child(div().text_color(theme::c(theme::LIME)).child(cy::kicker(kicker)))
        .child(cy::title(title, 40.0))
        .child(cy::title("unlocked", 40.0).text_color(theme::cy()));
    // The roster: the duelists open, the new one a lime segment.
    let gain = ease(span(t, 2.2, 0.5));
    let segs = 36.min(total.max(1));
    let per = total as f32 / segs as f32;
    let bar = h_flex().w_full().h(px(10.0)).gap(px(2.0)).children((0..segs).map(|i| {
        let at = (i as f32 + 0.5) * per;
        let color = if at <= now.saturating_sub(1) as f32 {
            theme::c(theme::CYAN).opacity(0.7)
        } else if at <= now as f32 {
            theme::c(theme::LIME).opacity(gain)
        } else {
            theme::cya(0.1)
        };
        let seg = div().flex_1().h_full();
        // One a Spirit: long enough to slant.
        if is_spirit { seg.relative().child(cy::slant(4.0, cy::Paint { edge: color.into(), body: color.into() })) } else { seg.bg(color) }
    }));
    let roster = v_flex()
        .flex_1()
        .min_w_0()
        .pb(px(6.0))
        .gap(px(8.0))
        .child(
            h_flex()
                .items_end()
                .justify_between()
                .child(h_flex().gap_2().items_center().text_color(theme::muted()).child(cy::ico(icon, 18.0).text_color(theme::cy())).child(div().font_family(theme::DISPLAY).child(cy::spaced(count, 11.0, 0.22))))
                .child(h_flex().items_end().gap_1().child(cy::num(now.to_string(), 26.0).text_color(theme::c(theme::LIME))).child(div().pb(px(3.0)).font_family(theme::DISPLAY).text_color(theme::muted()).child(format!("/ {total}")))),
        )
        .child(bar);
    let how = cy::panel(h_flex())
        .gap_4()
        .items_center()
        .child(
            div()
                .relative()
                .flex_none()
                .size(px(46.0))
                .child(cy::hex(theme::c(theme::LIME).into(), theme::c(theme::LIME).into(), 0.0))
                .child(div().absolute().inset_0().flex().items_center().justify_center().text_color(theme::c(0x0b1a00)).child(cy::ico("check", 28.0))),
        )
        .child(
            v_flex()
                .min_w_0()
                .gap(px(3.0))
                .child(div().font_family(theme::DISPLAY).text_color(theme::muted()).child(cy::spaced(&label.to_uppercase(), 10.0, 0.24)))
                .child(cy::bold(17.0).text_color(white()).child(who.how_unlocked().to_string())),
        );
    v_flex()
        .absolute()
        .left(px(RIGHT_X))
        .top(px(44.0))
        .w(px(RIGHT_W))
        .gap(px(14.0))
        .children(queue.map(|q| enter(0, q.relative())))
        .child(enter(0, h_flex().relative().items_end().gap(px(28.0)).child(heading).child(roster)))
        .child(enter(2, how.relative()))
        .children(if is_spirit { spirit::unlock_kit(who, db, data, dirs) } else { kit(state, who, db, data, dirs) }.map(|k| enter(3, k.relative())))
}

/// A loadout's packs, fanned, with its staple cards beside them, all `size`
/// times their size.
pub(crate) fn kit_cards(l: &Loadout, size: f32, db: &CardDb, dirs: &Paths) -> Div {
    let sets: Vec<_> = l.packs.iter().filter_map(|code| db.set(code)).collect();
    let mid = (sets.len() as f32 - 1.0) / 2.0;
    let fan = div().relative().flex_none().w(px(FAN_W * size)).h(px(FAN_H * size)).children(sets.iter().enumerate().filter_map(|(k, s)| {
        tilted(&dirs.packs.join(&s.pack_image), (10.0 + k as f32 * 24.0) * size, 6.0 * size, PACK_W * size, PACK_H * size, (k as f32 - mid) * 7.0, (0.5, 1.2))
    }));
    let note = if l.random_packs {
        format!("{} random packs", duel_core::rogue::START_PACKS)
    } else {
        format!("{} starting packs", l.packs.len())
    };
    let n = l.staples.len().max(1) as f32;
    let staple_w = size * STAPLE_W.min((STAPLES_ROOM - 12.0 * (n - 1.0)) / n - 2.0);
    let sub = |s: &str| div().font_family(theme::DISPLAY).text_color(theme::muted()).child(cy::spaced(&s.to_uppercase(), 10.0, 0.24));
    // No narrower than the line under them.
    let packs = v_flex().flex_none().w(px((FAN_W * size).max(130.0))).items_center().gap(px(8.0)).child(fan).child(sub(&note));
    let staples = v_flex()
        .flex_1()
        .min_w_0()
        .gap(px(8.0))
        .child(sub("Staple cards"))
        .child(h_flex().gap(px(12.0)).children(l.staples.iter().map(|id| div().flex_none().border_1().border_color(theme::cya(0.25)).child(card_image(card_path(&dirs.img, *id), staple_w)))));
    h_flex().gap(px(22.0)).items_start().child(packs).child(staples)
}

/// Loadout I: its packs fanned with the staple cards beside them, then the
/// starting relic in the Choose-a-duelist relic box.
fn kit(state: &UnlockState, who: &CharacterDef, db: &CardDb, data: &RogueData, dirs: &Paths) -> Option<Div> {
    let l = who.loadout(0)?;
    let relic = data.sigil(&l.relic);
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
                .child(cy::bold(14.0).line_height(px(17.0)).text_color(white()).child(relic.map_or_else(|| l.relic.clone(), |s| s.name.clone())))
                .child(text_box("unlock-relic-text", relic.map_or(String::new(), |s| s.text()), theme::muted(), 13.0, &state.relic_scroll)),
        );
    Some(
        cy::panel(v_flex())
            .gap(px(12.0))
            .child(
                h_flex()
                    .pb(px(8.0))
                    .border_b_1()
                    .border_color(theme::cya(0.3))
                    .items_center()
                    .child(cy::section_head("layers", "Starting kit"))
                    .child(div().flex_1())
                    .child(div().font_family(theme::MONO).text_size(px(13.0)).text_color(theme::fg()).child(format!("Loadout I · {}", l.name))),
            )
            .child(kit_cards(l, 1.0, db, dirs))
            .child(
                v_flex()
                    .pt(px(12.0))
                    .gap_2()
                    .border_t_1()
                    .border_color(theme::cya(0.3))
                    .child(cy::section_head("auto_awesome", "Starting relic"))
                    .child(relic_row),
            ),
    )
}
