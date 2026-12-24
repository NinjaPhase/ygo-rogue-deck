//! The sidebar (Sigils, Groups and Buffs by name) and the info box that
//! describes what is highlighted, on Between Duels and in the Loadout.

use super::*;
use crate::widgets::card_detail::text_box_with;

/// A row's height and the gap under it; the Loadout's from 5 slots on, so
/// that all of them fit over its buttons.
const ROW: (f32, f32) = (36.0, 4.0);
const LOW_ROW: (f32, f32) = (29.0, 3.0);

fn row_size(ui: &SpiritUi, slots: usize) -> (f32, f32) {
    if ui.loadout && slots >= 5 { LOW_ROW } else { ROW }
}

/// A row's look: what changes with the spare being tried is green or red.
#[derive(Clone, Copy, PartialEq)]
enum Change {
    None,
    Add,
    Cut,
}

struct Row {
    key: ElementId,
    look: Look,
    icon: AnyElement,
    name: String,
    color: Hsla,
    change: Change,
    end: Option<Div>,
    /// Nothing in force here (an empty slot, a group with no Rank).
    dim: bool,
    strike: bool,
    h: f32,
}

fn row(r: Row, ui: &SpiritUi, hi: bool, cx: &mut Context<AppView>) -> Stateful<Div> {
    let color = match r.change {
        Change::None => r.color,
        Change::Add => theme::c(theme::LIME),
        Change::Cut => theme::c(theme::RED),
    };
    let sel = ui.look == r.look;
    let strong = if sel { 0.3 } else if hi || r.change != Change::None { 0.24 } else { 0.09 };
    let el = h_flex()
        .id(r.key.clone())
        .w_full()
        .flex_none()
        .h(px(r.h))
        .pl(px(10.0))
        .pr(px(12.0))
        .gap(px(11.0))
        .items_center()
        .border_l_2()
        .border_color(if sel || hi { color } else { color.opacity(0.5) })
        .bg(linear_gradient(90.0, linear_color_stop(color.opacity(strong), 0.0), linear_color_stop(color.opacity(if sel { 0.12 } else { 0.0 }), 1.0)))
        .child(div().w(px(26.0)).flex_none().flex().justify_center().when(r.dim, |d| d.opacity(0.5)).child(r.icon))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .font_family(theme::BODY)
                .font_weight(FontWeight::BOLD)
                .text_size(px(14.5))
                .text_color(if r.change == Change::None { theme::fg() } else { color })
                .when(r.dim, |d| d.opacity(0.55))
                .when(r.strike, |d| d.line_through())
                .child(r.name),
        )
        .children(r.end);
    let look_at = r.look.clone();
    let target = Target::new(r.key).group("spirit-side").focus_on_hover().on_focus(move |this, _, _| {
        look(this, look_at.clone());
    });
    nav::tile_lit(target, el, cx, None, color)
}

/// The whole build by name. In the Loadout, with a spare being tried, what
/// it adds is green and what it takes away red.
pub(super) fn sidebar(state: &RogueState, build: &Build, dirs: &Paths, cx: &mut Context<AppView>) -> Div {
    let ui = &state.spirit;
    let in_group = |s: Option<&SigilDef>| matches!(&ui.look, Look::Group(g) if s.is_some_and(|s| s.groups.contains(g)));
    let of_sigil = |g: &str| match &ui.look {
        Look::Slot(i) => build.shown.get(*i).copied().flatten().is_some_and(|s| s.groups.iter().any(|x| x == g)),
        Look::Old => build.old.is_some_and(|s| s.groups.iter().any(|x| x == g)),
        _ => false,
    };
    let (h, gap) = row_size(ui, build.shown.len());
    let sign = |t: &str, c: u32| cy::bold(18.0).text_color(theme::c(c)).child(t.to_string());
    let mut sigils = Vec::new();
    for (i, s) in build.shown.iter().enumerate() {
        let tried = build.at == Some(i);
        sigils.push(row(
            Row {
                key: ("side-slot", i).into(),
                look: Look::Slot(i),
                icon: match s {
                    Some(s) => sigil_icon(&dirs.sigils, s, 25.0).into_any_element(),
                    None => cy::ico("add_circle", 20.0).text_color(theme::cy()).into_any_element(),
                },
                name: s.map_or("Empty slot".into(), |s| s.name.clone()),
                color: theme::cy(),
                change: if tried { Change::Add } else { Change::None },
                end: tried.then(|| sign("+", theme::LIME)),
                dim: s.is_none(),
                strike: false,
                h,
            },
            ui,
            in_group(*s),
            cx,
        ));
        if let Some(old) = build.old.filter(|_| tried) {
            sigils.push(row(
                Row {
                    key: "side-old".into(),
                    look: Look::Old,
                    icon: sigil_icon(&dirs.sigils, old, 25.0).into_any_element(),
                    name: old.name.clone(),
                    color: theme::cy(),
                    change: Change::Cut,
                    end: Some(sign("\u{2212}", theme::RED)),
                    dim: false,
                    strike: true,
                    h,
                },
                ui,
                in_group(Some(old)),
                cx,
            ));
        }
    }
    let rank = |r: u32| if r == 0 { "Off" } else { RANKS[r as usize] };
    let groups: Vec<_> = build
        .groups
        .iter()
        .enumerate()
        .map(|(i, &(g, was, now))| {
            let color = color_of(g);
            let change = if now > was { Change::Add } else if now < was { Change::Cut } else { Change::None };
            let shift = (now != was).then(|| cy::bold(12.0).text_color(theme::c(if now > was { theme::LIME } else { theme::RED })).child(format!("{} \u{2192} {}", rank(was), rank(now))));
            row(
                Row {
                    key: ("side-group", i).into(),
                    look: Look::Group(g.id.clone()),
                    icon: cy::ico(&g.glyph, 20.0).text_color(color).into_any_element(),
                    name: g.name.clone(),
                    color,
                    change,
                    end: Some(h_flex().flex_none().gap(px(10.0)).items_center().children(shift).child(pips(color, now, was))),
                    dim: now == 0 && was == 0,
                    strike: false,
                    h,
                },
                ui,
                of_sigil(&g.id),
                cx,
            )
        })
        .collect();
    let buffs: Vec<_> = build
        .buffs
        .iter()
        .enumerate()
        .map(|(i, b)| {
            let color = color_of(b);
            row(
                Row {
                    key: ("side-buff", i).into(),
                    look: Look::Buff(b.id.clone()),
                    icon: cy::ico(&b.glyph, 20.0).text_color(color).into_any_element(),
                    name: b.name.clone(),
                    color,
                    change: Change::None,
                    end: None,
                    dim: false,
                    strike: false,
                    h,
                },
                ui,
                false,
                cx,
            )
        })
        .collect();
    let none = |t: &str| div().pl(px(12.0)).text_sm().text_color(theme::muted()).child(t.to_string());
    let part = |icon: &str, name: &str, rows: Vec<Stateful<Div>>, empty: &str| {
        let bare = rows.is_empty();
        v_flex().w_full().flex_none().gap(px(gap)).child(div().h(px(22.0)).child(cy::section_head(icon, name))).children(rows).when(bare, |d| d.child(none(empty)))
    };
    v_flex()
        .w_full()
        .flex_1()
        .min_h_0()
        .gap(px(8.0))
        .child(part("auto_awesome", "Sigils", sigils, ""))
        .child(part("layers", "Groups", groups, "2 sigils of the same group make it active"))
        .child(part("flare", "Buffs", buffs, "None yet"))
}

/// What is highlighted: an icon, its name and what it does. A group shows
/// each of its Ranks, the next one dimmed, one gained green, one lost red.
pub(super) fn info(state: &RogueState, run: &RogueRun, build: &Build, dirs: &Paths) -> Div {
    let ui = &state.spirit;
    let line = |t: String, c: Hsla| div().w_full().text_color(c).child(t);
    let note = |t: String| div().mt(px(6.0)).text_size(px(12.5)).text_color(theme::muted()).child(t);
    let glyph = |g: &str, c: Hsla, s: f32| cy::ico(g, s).text_color(c).into_any_element();
    let (square, side, name, end, body, color): (AnyElement, f32, String, Div, Div, Hsla) = match &ui.look {
        Look::Group(id) if build.data.sigil(id).is_some() => {
            let g = build.data.sigil(id).expect("checked");
            let color = color_of(g);
            let (was, now) = build.groups.iter().find(|x| &x.0.id == id).map_or((0, 0), |x| (x.1, x.2));
            let word = |r: u32| if r == 0 { "Off".to_string() } else { format!("Rank {}", RANKS[r as usize]) };
            let says = match () {
                () if was != now => format!("{} \u{2192} {}", word(was), word(now)),
                () if now == 0 => "Needs 2 sigils".into(),
                () => word(now),
            };
            let shown = (now + 1).max(was).min(3);
            let rows = (1..=shown).map(|r| {
                let c = if r <= now && r > was { theme::c(theme::LIME) } else if r > now && r <= was { theme::c(0xff8ea2) } else { theme::fg() };
                h_flex()
                    .w_full()
                    .items_start()
                    .when(r > now && r > was, |d| d.opacity(0.5))
                    .child(cy::bold(11.0).flex_none().w(px(24.0)).line_height(px(15.0)).text_color(if c == theme::fg() { color } else { c }).child(RANKS[r as usize]))
                    .child(div().flex_1().min_w_0().text_size(px(12.5)).line_height(px(15.0)).text_color(c).child(g.ranks[r as usize - 1].clone()))
            });
            let end = h_flex().gap(px(8.0)).items_center().child(pips(color, now, was)).child(says);
            (glyph(&g.glyph, color, 27.0), 44.0, g.name.clone(), end, v_flex().w_full().gap(px(3.0)).children(rows), color)
        }
        Look::Buff(id) if build.data.sigil(id).is_some() => {
            let b = build.data.sigil(id).expect("checked");
            let whose = b.spirit.as_deref().and_then(|s| build.data.character(s)).map_or("Any Spirit".to_string(), |c| c.name.clone());
            (glyph(&b.glyph, color_of(b), 48.0), 93.0, b.name.clone(), div().child(whose), div().w_full().child(line(b.text(), theme::fg())), color_of(b))
        }
        look @ (Look::Slot(_) | Look::Old) => {
            let i = match look {
                Look::Slot(i) => Some(*i),
                _ => None,
            };
            let sigil = i.map_or(build.old, |i| build.shown.get(i).copied().flatten());
            match sigil {
                Some(s) => {
                    let place = i.map_or("Becomes a spare".to_string(), |i| format!("Slot {}", i + 1));
                    let tags = h_flex().mt(px(8.0)).gap(px(6.0)).flex_wrap().children(s.groups.iter().filter_map(|g| build.data.sigil(g)).map(|g| {
                        let c = color_of(g);
                        h_flex().gap(px(5.0)).pl(px(5.0)).pr(px(8.0)).py(px(1.0)).items_center().border_1().border_color(c.opacity(0.5)).bg(c.opacity(0.12)).text_color(c).text_size(px(12.5)).child(cy::ico(&g.glyph, 15.0)).child(g.name.clone())
                    }));
                    (sigil_icon(&dirs.sigils, s, 71.0).into_any_element(), 93.0, s.name.clone(), div().child(place), div().w_full().child(line(s.text(), theme::fg())).child(tags), theme::cy())
                }
                None => {
                    let what = if run.spares().is_empty() { "A sigil you buy goes here." } else { "Put a spare here in the Loadout." };
                    (glyph("add_circle", theme::cy(), 48.0), 93.0, "Empty slot".into(), div().child(format!("Slot {}", i.unwrap_or(0) + 1)), div().child(line(what.into(), theme::fg())), theme::cy())
                }
            }
        }
        _ => match run.duel_spirit(build.data) {
            Some((c, s)) => {
                let passive = build.data.sigil(&s.passive).map(|p| p.text()).unwrap_or_default();
                // The next Shadow Duel, while one opens a slot.
                let boss = (run.round..build.data.rounds().saturating_sub(1)).find(|&r| build.data.round(r).shadow);
                let next = boss.map(|r| note(format!("Win round {} for a buff and a sigil slot", r + 1)));
                (portrait(dirs, c, 91.0, 91.0, false).into_any_element(), 93.0, c.name.clone(), div().child(format!("Focus: {}", s.focus)), div().w_full().child(line(passive, theme::fg())).children(next), theme::c(OWN))
            }
            None => return div(),
        },
    };
    h_flex()
        .size_full()
        .gap(px(14.0))
        .items_start()
        .child(div().flex_none().size(px(side)).flex().items_center().justify_center().border_1().border_color(color.opacity(0.55)).bg(color.opacity(0.1)).child(square))
        .child(
            v_flex()
                .flex_1()
                .min_w_0()
                .h_full()
                .gap(px(6.0))
                .child(
                    h_flex()
                        .w_full()
                        .flex_none()
                        .gap(px(9.0))
                        .items_center()
                        .child(div().font_family(theme::BODY).font_weight(FontWeight::BOLD).text_size(px(16.0)).line_height(px(20.0)).child(name))
                        .child(div().flex_1())
                        .child(end.text_size(px(13.0)).text_color(theme::muted())),
                )
                .child(text_box_with("spirit-info", body, theme::fg(), 13.5, &ui.text)),
        )
}
