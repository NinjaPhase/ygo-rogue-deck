//! The Link circuit: the Duel Spirit in the middle and its sigil slots
//! round it, as many corners as there are slots (a triangle at first, a
//! hexagon at most), those of an active group joined in its colour.

use super::*;
use crate::widgets::hex_art::{hex_art, hex_fill};

pub(super) const W: f32 = 560.0;
pub(super) const H: f32 = 480.0;
const CX: f32 = 280.0;
const NODE_W: f32 = 150.0;
const HEX_W: f32 = 82.0;
const HEX_H: f32 = 88.0;

/// Where the slots are, and the Spirit's height: [first angle, across,
/// down, middle] by the number of slots.
fn layout(n: usize) -> (Vec<(f32, f32)>, f32) {
    let [from, rx, ry, cy] = match n {
        0..=3 => [-90.0, 214.0, 200.0, 272.0],
        4 => [-135.0, 222.0, 206.0, 246.0],
        5 => [-90.0, 208.0, 186.0, 246.0],
        _ => [-120.0, 195.0, 174.0, 246.0],
    };
    let at = (0..n)
        .map(|i| {
            let a = (from + i as f32 * 360.0 / n as f32).to_radians();
            (CX + rx * a.cos(), cy + ry * a.sin() - 12.0)
        })
        .collect();
    (at, cy)
}

/// The groups to light: the one described, or those of the sigil described.
fn lit(look: &Look, build: &Build) -> Vec<String> {
    match look {
        Look::Group(g) => vec![g.clone()],
        Look::Slot(i) => build.shown.get(*i).copied().flatten().map(|s| s.groups.clone()).unwrap_or_default(),
        Look::Old => build.old.map(|s| s.groups.clone()).unwrap_or_default(),
        _ => Vec::new(),
    }
}

/// The circuit's lines: the shape, a dashed line to each sigil, and an arc
/// between neighbours of an active group.
fn wires(at: Vec<(f32, f32)>, cy: f32, filled: Vec<bool>, links: Vec<(usize, usize, f32, Hsla, bool)>) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        move |b, _, window, _| {
            let p = |x: f32, y: f32| point(b.origin.x + px(x), b.origin.y + px(y));
            let mut shape = PathBuilder::fill();
            let mut edge = PathBuilder::stroke(px(1.5));
            for (i, &(x, y)) in at.iter().enumerate() {
                if i == 0 {
                    shape.move_to(p(x, y));
                    edge.move_to(p(x, y));
                } else {
                    shape.line_to(p(x, y));
                    edge.line_to(p(x, y));
                }
            }
            shape.close();
            edge.close();
            if let Ok(s) = shape.build() {
                window.paint_path(s, theme::cya(0.035));
            }
            if let Ok(s) = edge.build() {
                window.paint_path(s, theme::cya(0.2));
            }
            for (&(x, y), _) in at.iter().zip(&filled).filter(|(_, f)| **f) {
                let mut l = PathBuilder::stroke(px(2.0)).dash_array(&[px(3.0), px(6.0)]);
                l.move_to(p(CX, cy));
                l.line_to(p(x, y));
                if let Ok(l) = l.build() {
                    window.paint_path(l, theme::cya(0.25));
                }
            }
            for &(i, j, push, color, hi) in &links {
                let ((x1, y1), (x2, y2)) = (at[i], at[j]);
                let (mx, my) = ((x1 + x2) / 2.0, (y1 + y2) / 2.0);
                let d = (mx - CX).hypot(my - cy).max(1.0);
                let mid = p(mx + (mx - CX) / d * push, my + (my - cy) / d * push);
                // A lit one glows: wider, fainter strokes under it.
                let strokes: &[(f32, f32)] = if hi { &[(12.0, 0.10), (8.0, 0.18), (4.0, 1.0)] } else { &[(2.0, 0.45)] };
                for &(w, a) in strokes {
                    let mut l = PathBuilder::stroke(px(w));
                    l.move_to(p(x1, y1));
                    l.curve_to(p(x2, y2), mid);
                    if let Ok(l) = l.build() {
                        window.paint_path(l, color.opacity(a));
                    }
                }
            }
        },
    )
    .absolute()
    .inset_0()
}

/// The dashed ring round the Spirit.
fn ring(cy: f32) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        move |b, _, window, _| {
            let mut l = PathBuilder::stroke(px(3.0)).dash_array(&[px(2.0), px(10.0)]);
            for i in 0..=96 {
                let a = i as f32 / 96.0 * std::f32::consts::TAU;
                let pt = point(b.origin.x + px(CX + 88.0 * a.cos()), b.origin.y + px(cy + 88.0 * a.sin()));
                if i == 0 { l.move_to(pt) } else { l.line_to(pt) }
            }
            if let Ok(l) = l.build() {
                window.paint_path(l, theme::cya(0.4));
            }
        },
    )
    .absolute()
    .inset_0()
}

/// The circuit. In the Loadout a slot is chosen; between Duels it opens
/// the Loadout on itself.
pub(super) fn circuit(state: &RogueState, run: &RogueRun, build: &Build, dirs: &Paths, cx: &mut Context<AppView>) -> Div {
    let ui = &state.spirit;
    let n = build.shown.len();
    let (at, cy) = layout(n);
    let lit = lit(&ui.look, build);
    // Each active group joins its sigils in a loop; lines between the same
    // two are pushed apart.
    let mut links = Vec::new();
    for (group, ..) in build.groups.iter().filter(|g| g.2 > 0) {
        let mem: Vec<usize> = (0..n).filter(|&i| build.shown[i].is_some_and(|s| s.groups.contains(&group.id))).collect();
        for k in 0..mem.len() {
            if mem.len() == 2 && k == 1 {
                break;
            }
            let (a, b) = (mem[k].min(mem[(k + 1) % mem.len()]), mem[k].max(mem[(k + 1) % mem.len()]));
            let same = links.iter().filter(|l: &&(usize, usize, f32, Hsla, bool)| (l.0, l.1) == (a, b)).count();
            links.push((a, b, 16.0 * (same + 1) as f32, color_of(group), lit.contains(&group.id)));
        }
    }
    // The lit ones on top.
    links.sort_by_key(|l| l.4);
    let filled = build.shown.iter().map(Option::is_some).collect();

    let own = theme::c(OWN);
    let spirit = run.duel_spirit(build.data);
    let on_spirit = ui.look == Look::Spirit;
    let core_art = spirit.and_then(|(_, s)| hex_art(&dirs.img.join(format!("{}.jpg", s.card)), 126.0, 134.0));
    let core = div()
        .id("spirit-core")
        .relative()
        .w(px(134.0))
        .h(px(142.0))
        .flex()
        .items_center()
        .justify_center()
        .child(hex_fill(if on_spirit { white() } else { own }, 0.0))
        .children(core_art);
    let core = nav::custom(
        Target::new("spirit-core").on_focus(|this, _, _| {
            look(this, Look::Spirit);
        }),
        true,
        core,
        cx,
        None,
        Some(Box::new(|this, _, cx| {
            if look(this, Look::Spirit) {
                cx.notify();
            }
        })),
    );
    let name = spirit.map(|(c, _)| {
        div().absolute().left(px(CX - 100.0)).top(px(cy + 57.0)).w(px(200.0)).flex().justify_center().child(
            div().px(px(10.0)).py(px(3.0)).bg(theme::c(theme::DEEP)).border_1().border_color(theme::cya(0.4)).font_family(theme::BODY).font_weight(FontWeight::BOLD).text_size(px(13.0)).line_height(px(17.0)).child(c.name.clone()),
        )
    });
    let nodes: Vec<_> = (0..n)
        .map(|i| {
            let (x, y) = at[i];
            div().absolute().left(px(x - NODE_W / 2.0)).top(px(y - HEX_H / 2.0)).child(node(ui, build, i, &lit, dirs, cx))
        })
        .collect();
    div()
        .relative()
        .w(px(W))
        .h(px(H))
        .child(wires(at, cy, filled, links))
        .child(div().absolute().left(px(CX - 80.0)).top(px(cy - 80.0)).size(px(160.0)).rounded_full().border_1().border_color(theme::cya(0.35)).bg(theme::ca(0x020a10, 0.85)))
        .child(ring(cy))
        .child(div().absolute().left(px(CX - 67.0)).top(px(cy - 71.0)).child(core))
        .children(name)
        .children(nodes)
}

/// Slot `i`: its sigil on a hexagon, its name and its groups' marks.
fn node(ui: &SpiritUi, build: &Build, i: usize, lit: &[String], dirs: &Paths, cx: &mut Context<AppView>) -> Stateful<Div> {
    let sigil = build.shown[i];
    let tried = build.at == Some(i);
    // The slot described, or the Loadout's chosen one.
    let sel = !tried && ui.look == Look::Slot(i);
    let chosen = !tried && ui.loadout && build.at.is_none() && ui.slot == Some(i);
    let member = matches!(ui.look, Look::Group(_)) && sigil.is_some_and(|s| s.groups.iter().any(|g| lit.contains(g)));
    let t = cx.global::<PadNav>().hot_t(&node_key(i));
    let (top, bottom) = match () {
        () if tried => (theme::c(theme::LIME), theme::c(0x5d8f12)),
        () if sel || t > 0.5 => (theme::cy(), theme::c(0x0a8ba0)),
        () if member => (theme::c(0x1b7f95), theme::c(0x0b3947)),
        () => (theme::c(0x0c3a4a), theme::c(0x05161f)),
    };
    let edge = if tried { theme::c(theme::LIME) } else if sel || chosen || t > 0.0 { theme::cy() } else { theme::cya(0.25) };
    let name_color = if tried { theme::c(theme::LIME) } else if sel || member || t > 0.5 { theme::cy() } else { theme::fg() };
    let dark = theme::c(theme::ON_LIT);
    let hex = div()
        .relative()
        .flex_none()
        .w(px(HEX_W))
        .h(px(HEX_H))
        .flex()
        .items_center()
        .justify_center()
        .child(hex_fill(edge, 0.0))
        .child(hex_fill(linear_gradient(180.0, linear_color_stop(top, 0.0), linear_color_stop(bottom, 1.0)), 1.5))
        .child(match sigil {
            Some(s) => sigil_icon(&dirs.sigils, s, 52.0).into_any_element(),
            None => cy::ico("add_circle", 32.0).text_color(if sel || tried { dark } else { theme::cya(0.6) }).into_any_element(),
        });
    let label = div()
        .px(px(6.0))
        .bg(theme::ca(0x02090f, 0.9))
        .font_family(theme::BODY)
        .font_weight(FontWeight::BOLD)
        .text_size(px(13.0))
        .line_height(px(18.0))
        .whitespace_nowrap()
        .text_color(name_color)
        .child(sigil.map_or("Empty slot".to_string(), |s| s.name.clone()));
    let el = v_flex()
        .id(node_key(i))
        .w(px(NODE_W))
        .items_center()
        .gap(px(2.0))
        .cursor_pointer()
        .child(hex)
        .child(label)
        .children(sigil.map(|s| marks(build.data, s, |g| build.rank(g) > 0, 20.0)));
    let loadout = ui.loadout;
    let target = Target::new(node_key(i)).group("spirit-slots").on_focus(move |this, _, _| {
        // The controller's highlight chooses the slot too.
        if loadout { choose_slot(this, i) } else { let _ = look(this, Look::Slot(i)); }
    });
    nav::custom(
        target,
        true,
        el,
        cx,
        Some(Box::new(move |this, _, _| {
            if loadout {
                choose_slot(this, i);
                // On to the spares: the next one picked goes here.
                if this.rogue_mut().is_some_and(|(_, s)| s.rogue.as_ref().is_some_and(|r| !r.spares().is_empty())) {
                    this.pending_focus = Some(spare_key(0));
                }
            } else {
                open_loadout(this, Some(i), None);
            }
        })),
        Some(Box::new(move |this, _, cx| {
            // The mouse only reads it (until it clicks).
            if this.rogue_mut().is_some_and(|(s, _)| s.spirit.trying.is_none()) && look(this, Look::Slot(i)) {
                cx.notify();
            }
        })),
    )
}
