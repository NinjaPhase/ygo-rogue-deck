//! Sigil fusions on a sigil's info (docs/design/ui/sigil-fusions): one
//! tile per fusion the sigil is a material of. A tile is the fusion's
//! picture, a black silhouette until the profile has seen it, in colour
//! after; its badge (top left) is the materials held this run / the
//! materials the fusion needs. Pointing at a tile (or RB) shows the
//! fusion's recipe in the info's text box.
//!
//! "Seen" is profile wide (`Profile::seen_sigils`): a sigil is seen once its
//! picture has been drawn ([`super::sigil_icon`] marks it), in any run and
//! any save slot. A silhouette never marks anything.

use std::cell::{Cell, RefCell};
use std::collections::{BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use duel_core::rogue::{Profile, RogueData, SigilDef};
use gpui_kit::*;
use crate::scale::px;
use gpui_kit::base::{h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;

use crate::app::AppView;
use crate::theme;
use crate::widgets::cy;
use super::sigils::sigil_icon;
use crate::files::img;

/// Tile sizes: the info panes' header, the shop's corner; the offer cards.
pub const TILE: f32 = 40.0;
pub const TILE_SMALL: f32 = 30.0;
/// A material in a recipe.
const MAT: f32 = 28.0;
/// Side of the silhouettes made (2x the biggest tile, for a sharp screen).
const ART_SIDE: u32 = 112;
/// A silhouette's cyan edge, in its pixels (about 1 on screen).
const RIM: i32 = 5;

/// A silhouette, and whether its picture is square art (darkened, a "?").
type DarkArt = (Arc<RenderImage>, bool);

thread_local! {
    /// The profile's seen set, live: drawing marks sigils here.
    static SEEN: RefCell<BTreeSet<String>> = const { RefCell::new(BTreeSet::new()) };
    /// Something was marked since the profile last took the set.
    static DIRTY: Cell<bool> = const { Cell::new(false) };
    /// Silhouettes by picture, and whether the picture has no transparency
    /// (square art: darkened instead, with a "?" over it).
    static DARK: RefCell<HashMap<PathBuf, Option<DarkArt>>> = RefCell::new(HashMap::new());
}

/// Start from the profile's seen set (at start-up).
pub fn load_seen(profile: &Profile) {
    SEEN.with(|s| *s.borrow_mut() = profile.seen_sigils.clone());
}

/// Sigil `id`'s picture was drawn.
pub fn mark_seen(id: &str) {
    SEEN.with(|s| {
        if !s.borrow().contains(id) {
            s.borrow_mut().insert(id.to_string());
            DIRTY.with(|d| d.set(true));
        }
    });
}

pub fn seen(id: &str) -> bool {
    SEEN.with(|s| s.borrow().contains(id))
}

/// The seen set, if sigils were marked since the last call (to save).
pub fn take_seen() -> Option<BTreeSet<String>> {
    DIRTY.with(|d| d.replace(false)).then(|| SEEN.with(|s| s.borrow().clone()))
}

/// The materials of `f` among `owned` (sigil ids).
pub fn held(f: &SigilDef, owned: &[String]) -> usize {
    f.fusion.iter().filter(|m| owned.contains(m)).count()
}

/// Whether gaining `adding` (a sigil on offer) would complete `f`.
fn completes(f: &SigilDef, owned: &[String], adding: Option<&str>) -> bool {
    adding.is_some_and(|a| !owned.iter().any(|o| o == a) && f.fusion.iter().any(|m| m == a) && held(f, owned) + 1 == f.fusion.len())
}

/// `path`'s picture for a sigil not seen yet: its shape in black, or, for
/// square art with nothing to cut out, darkened (the `bool`).
fn dark_art(path: &Path) -> Option<DarkArt> {
    DARK.with(|c| {
        c.borrow_mut()
            .entry(path.to_path_buf())
            .or_insert_with(|| {
                let src = crate::files::open_image(path).ok()?.thumbnail(ART_SIDE, ART_SIDE).to_rgba8();
                let clear = src.pixels().filter(|p| p[3] < 16).count();
                let square = clear * 50 < (src.width() * src.height()) as usize;
                let mut out = src.clone();
                let (w, h) = (src.width() as i32, src.height() as i32);
                let solid = |x: i32, y: i32| x >= 0 && y >= 0 && x < w && y < h && src.get_pixel(x as u32, y as u32)[3] >= 128;
                for (x, y, p) in out.enumerate_pixels_mut() {
                    // BGRA, as gpui wants (grey and black read the same).
                    *p = if square {
                        let l = ((p[0] as f32 * 0.3 + p[1] as f32 * 0.59 + p[2] as f32 * 0.11) * 0.2) as u8;
                        image::Rgba([l, l, l, 255])
                    } else if solid(x as i32, y as i32) && near_clear(x as i32, y as i32, &solid) {
                        // The shape's edge, in cyan, so the black reads on a dark tile.
                        image::Rgba([0xff, 0xf0, 0x19, 0xe0])
                    } else {
                        image::Rgba([0, 0, 0, p[3]])
                    };
                }
                Some((Arc::new(RenderImage::new(vec![image::Frame::new(out)])), square))
            })
            .clone()
    })
}

/// Whether a clear pixel is within [`RIM`] of (`x`, `y`).
fn near_clear(x: i32, y: i32, solid: &impl Fn(i32, i32) -> bool) -> bool {
    (-RIM..=RIM).any(|dy| (-RIM..=RIM).any(|dx| dx * dx + dy * dy <= RIM * RIM && !solid(x + dx, y + dy)))
}

/// A sigil's picture as a tile shows it: in colour once seen, a silhouette
/// (or darkened square art under a "?") before. Marks nothing seen.
pub(crate) fn art(dir: &Path, s: &SigilDef, size: f32) -> Div {
    let inner = size * 0.84;
    let pic = div().size(px(inner)).flex().items_center().justify_center();
    if seen(&s.id) {
        return pic.child(sigil_icon(dir, s, inner));
    }
    match dark_art(&dir.join(&s.icon)) {
        Some((img_, square)) => pic
            .relative()
            .child(img(img_).size(px(inner)).object_fit(ObjectFit::Contain))
            .when(square, |d| {
                d.child(div().absolute().inset_0().flex().items_center().justify_center().child(cy::ico("help", inner * 0.5).text_color(theme::cya(0.75))))
            }),
        None => pic,
    }
}

/// The badge over a tile's top-left corner: `have`/`need`. Grey at 0, cyan
/// with some held, lime when the sigil on offer completes the fusion.
fn badge(have: usize, need: usize, ready: bool, size: f32) -> Div {
    let small = size < TILE;
    let (bg, edge, ink) = if ready {
        (theme::c(theme::LIME), theme::c(theme::LIME), theme::c(theme::ON_LIT))
    } else if have > 0 {
        (theme::cy(), theme::cy(), theme::c(theme::ON_LIT))
    } else {
        (theme::ca(0x0c2a36, 1.0), theme::cya(0.45), theme::muted())
    };
    h_flex()
        .absolute()
        .top(px(if small { -7.0 } else { -8.0 }))
        .left(px(if small { -8.0 } else { -9.0 }))
        .h(px(if small { 13.0 } else { 15.0 }))
        .px(px(if small { 3.0 } else { 5.0 }))
        .items_center()
        .bg(bg)
        .border_1()
        .border_color(edge)
        .font_family(theme::MONO)
        .text_size(px(if small { 10.0 } else { 11.0 }))
        .line_height(px(11.0))
        .text_color(ink)
        .child(div().font_weight(FontWeight::BOLD).child(have.to_string()))
        .child(format!("/{need}"))
}

/// One fusion's tile, `size` square.
fn tile(dir: &Path, f: &SigilDef, have: usize, ready: bool, focus: bool, size: f32) -> Div {
    let edge = if ready {
        theme::c(theme::LIME)
    } else if focus {
        theme::cy()
    } else if seen(&f.id) {
        theme::cya(0.4)
    } else {
        theme::cya(0.22)
    };
    // The badge beside the box, not in it: a border is drawn over children.
    let frame = div()
        .size_full()
        .flex()
        .items_center()
        .justify_center()
        .border_1()
        .border_color(edge)
        .bg(if ready { theme::ca(theme::LIME, 0.1) } else { theme::ca(0x02080c, 0.95) })
        .when(focus, |d| d.border_2())
        .when(ready || focus, |d| {
            d.shadow(vec![BoxShadow {
                color: if ready { theme::ca(theme::LIME, 0.45) } else { theme::cya(0.5) },
                offset: point(px(0.0), px(0.0)),
                blur_radius: px(10.0),
                spread_radius: px(0.0),
                inset: false,
            }])
        })
        .child(art(dir, f, size));
    div().relative().flex_none().size(px(size)).child(frame).child(badge(have, f.fusion.len(), ready, size))
}

/// The tiles for `sigil`'s fusions (`None`: it is in none). `owned`: the
/// run's sigil ids; `adding`: a sigil on offer (lime when it completes one);
/// `focus`: the tile whose recipe shows. With `key`, pointing at a tile
/// focuses it.
#[allow(clippy::too_many_arguments)]
pub fn tiles(
    key: Option<&'static str>,
    sigil: &SigilDef,
    data: &RogueData,
    dir: &Path,
    owned: &[String],
    adding: Option<&str>,
    focus: Option<usize>,
    size: f32,
    column: bool,
    cx: &mut Context<AppView>,
) -> Option<Div> {
    let list = data.fusions_of(&sigil.id);
    if list.is_empty() {
        return None;
    }
    let gap = if size < TILE { 12.0 } else { 14.0 };
    let row = if column { v_flex() } else { h_flex() }.flex_none().gap(px(gap)).pt(px(8.0)).pl(px(9.0));
    Some(row.children(list.iter().enumerate().map(|(i, f)| {
        let t = tile(dir, f, held(f, owned), completes(f, owned, adding), focus == Some(i), size);
        match key {
            Some(key) => {
                let id = sigil.id.clone();
                div()
                    .id((key, i))
                    .on_hover(cx.listener(move |this, hovered: &bool, _, cx| {
                        if cx.global::<crate::widgets::nav::PadNav>().gamepad() {
                            return;
                        }
                        if set_focus(this, &id, i, *hovered) {
                            cx.notify();
                        }
                    }))
                    .child(t)
                    .into_any_element()
            }
            None => t.into_any_element(),
        }
    })))
}

/// The fusion of `sigil` whose recipe shows (`fusion_focus`).
pub fn focused<'a>(state: &super::RogueState, sigil: &SigilDef, data: &'a RogueData) -> Option<(usize, &'a SigilDef)> {
    let (id, i) = state.fusion_focus.as_ref()?;
    (id == &sigil.id).then(|| data.fusions_of(id).get(*i).map(|f| (*i, *f))).flatten()
}

/// Pointing at (or off) tile `i` of `sigil`'s fusions.
fn set_focus(this: &mut AppView, sigil: &str, i: usize, on: bool) -> bool {
    let Some((state, _)) = this.rogue_mut() else { return false };
    let now = state.fusion_focus.as_ref().is_some_and(|(s, k)| s == sigil && *k == i);
    if on == now {
        return false;
    }
    state.fusion_focus = on.then(|| (sigil.to_string(), i));
    true
}

/// RB: the next of `sigil`'s fusions to show the recipe of, then none.
pub fn cycle(state: &mut super::RogueState, sigil: &SigilDef, data: &RogueData) -> bool {
    let n = data.fusions_of(&sigil.id).len();
    if n == 0 {
        return false;
    }
    let next = match &state.fusion_focus {
        Some((id, i)) if id == &sigil.id => (*i + 1 < n).then_some(*i + 1),
        _ => Some(0),
    };
    state.fusion_focus = next.map(|i| (sigil.id.clone(), i));
    true
}

/// A material in a recipe: its picture (a silhouette until seen), a tick if
/// held, a ring if it is the sigil being read.
fn material(dir: &Path, m: &SigilDef, has: bool, this_one: bool) -> Div {
    let edge = if this_one {
        theme::cy()
    } else if has {
        theme::ca(theme::LIME, 0.7)
    } else if m.cursed {
        theme::ca(theme::BLOOD, 0.6)
    } else {
        theme::cya(0.22)
    };
    div()
        .relative()
        .flex_none()
        .size(px(MAT))
        .flex()
        .items_center()
        .justify_center()
        .border_1()
        .border_color(edge)
        .bg(theme::ca(0x02080c, 0.95))
        .child(art(dir, m, MAT))
        .when(has, |d| {
            d.child(
                div()
                    .absolute()
                    .right(px(-5.0))
                    .bottom(px(-5.0))
                    .size(px(14.0))
                    .rounded_full()
                    .bg(theme::c(theme::LIME))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(cy::ico("check", 11.0).text_color(theme::c(theme::ON_LIT))),
            )
        })
}

/// A row of materials (`this_one`: the sigil being read, counted as held).
pub fn materials(dir: &Path, data: &RogueData, f: &SigilDef, owned: &[String], this_one: Option<&str>) -> Div {
    h_flex().flex_wrap().gap(px(9.0)).pt(px(4.0)).pb(px(4.0)).pl(px(2.0)).children(f.fusion.iter().filter_map(|m| data.sigil(m)).map(|m| {
        let me = this_one == Some(m.id.as_str());
        material(dir, m, me || owned.contains(&m.id), me)
    }))
}

/// Fusion `f`'s recipe, for a text box: its name ("???" until seen), the
/// materials held / needed, each material, and what it does (hidden until
/// seen). `this_one`: the sigil being read (counted as held).
pub fn recipe(dir: &Path, data: &RogueData, f: &SigilDef, owned: &[String], this_one: Option<&str>, text: String) -> Div {
    let known = seen(&f.id);
    let have = f.fusion.iter().filter(|m| owned.contains(m) || this_one == Some(m.as_str())).count();
    let need = f.fusion.len();
    let name = if known { f.name.clone() } else { "? ? ?".to_string() };
    v_flex()
        .w_full()
        .gap(px(5.0))
        .child(
            h_flex()
                .w_full()
                .items_center()
                .gap_2()
                .child(cy::bold(14.0).text_color(if known { theme::fg() } else { theme::muted() }).child(name))
                .child(div().flex_1())
                .child(
                    h_flex()
                        .text_xs()
                        .text_color(theme::muted())
                        .child(div().text_color(rgb(theme::LIME)).child(have.to_string()))
                        .child(format!("/{need} \u{b7} {} more", need - have)),
                ),
        )
        .child(materials(dir, data, f, owned, this_one))
        .child(if known {
            div().text_color(rgb(theme::LIME)).child(text)
        } else {
            div().italic().text_color(theme::muted()).child("Not seen yet.")
        })
}
