//! The Loadout: the slots and the spares in one list at the left. A sigil
//! pressed in a slot is taken out, a spare is put in the first empty slot.

use super::ready::{TOP, middle_and_side};
use super::*;
use crate::widgets::cy::Btn;

const LIST_W: f32 = 240.0;
const LIST_H: f32 = 652.0;
/// Six slots and nine spares fit without scrolling.
const ROW_H: f32 = 33.0;
/// Between rows, and round them for the highlight's edge.
const GAP: f32 = 5.0;

/// A row of the list: a sigil and its groups, or an empty slot.
fn row(target: Target, key: ElementId, sigil: Option<&SigilDef>, edge: Hsla, data: &RogueData, dirs: &Paths, cx: &mut Context<AppView>, on: Option<nav::Action>) -> Stateful<Div> {
    let icon = match sigil {
        Some(s) => sigil_icon(&dirs.sigils, s, 25.0).into_any_element(),
        None => cy::ico("add_circle", 20.0).text_color(theme::cya(0.6)).into_any_element(),
    };
    let el = h_flex()
        .id(key)
        .relative()
        .flex_none()
        .w_full()
        .h(px(ROW_H))
        .px(px(9.0))
        .gap(px(8.0))
        .items_center()
        .when(on.is_some(), |d| d.cursor_pointer())
        .child(cy::plate(7.0, cy::Paint::flat(edge)))
        .child(div().relative().w(px(25.0)).flex_none().flex().justify_center().child(icon))
        .child(
            div()
                .relative()
                .flex_1()
                .min_w_0()
                .truncate()
                .font_family(theme::BODY)
                .font_weight(FontWeight::BOLD)
                .text_size(px(13.5))
                .when(sigil.is_none(), |d| d.text_color(theme::muted()))
                .child(sigil.map_or("Empty Slot".to_string(), |s| s.name.clone())),
        )
        .children(sigil.map(|s| marks(data, s, |_| true, 16.0).relative()));
    nav::tile(target.focus_on_hover(), el, cx, on)
}

pub(crate) fn loadout_screen(state: &RogueState, run: &RogueRun, data: &RogueData, dirs: &Paths, cx: &mut Context<AppView>) -> Div {
    let ui = &state.spirit;
    let build = Build::of(ui, run, data);
    // A sigil of the group described stands out; the slot a spare would go
    // in is green, as the spare is.
    let edge = |s: Option<&SigilDef>, to: bool| match () {
        () if to => theme::c(theme::LIME),
        () if matches!(&ui.look, Look::Group(g) if s.is_some_and(|s| s.groups.contains(g))) => theme::cy(),
        () => theme::cya(if s.is_some() { 0.35 } else { 0.18 }),
    };
    let slots: Vec<_> = (0..build.shown.len())
        .map(|i| {
            let s = run.sigils.get(i).and_then(|id| data.sigil(id));
            let target = Target::new(node_key(i)).primary_if(i == 0).on_focus(move |this, _, _| look_at_slot(this, i));
            let on: Option<nav::Action> = s.map(|_| Box::new(move |this: &mut AppView, _: &mut Window, _: &mut Context<AppView>| take_out(this, i)) as nav::Action);
            row(target, node_key(i), s, edge(s, build.at == Some(i)), data, dirs, cx, on)
        })
        .collect();
    let spares: Vec<_> = run
        .spares()
        .iter()
        .enumerate()
        .filter_map(|(i, id)| Some((i, data.sigil(id)?)))
        .map(|(i, s)| {
            let id = s.id.clone();
            let tried = build.at.is_some() && ui.trying.as_deref() == Some(s.id.as_str());
            let target = Target::new(spare_key(i)).scroll(&ui.spares).on_focus(move |this, _, _| look_at_spare(this, &id));
            row(target, spare_key(i), Some(s), edge(Some(s), tried), data, dirs, cx, Some(Box::new(move |this, _, _| equip(this, i))))
        })
        .collect();
    let head = |icon: &str, name: &str, n: String| h_flex().flex_none().h(px(22.0)).w_full().px(px(GAP)).child(cy::section_head(icon, name)).child(div().flex_1()).child(div().text_sm().child(n));
    let none = spares.is_empty();
    let list = v_flex()
        .absolute()
        .left(px(-GAP))
        .top(px(TOP))
        .w(px(LIST_W + GAP * 2.0))
        .h(px(LIST_H))
        .child(head("auto_awesome", "Slots", format!("{}/{}", run.sigils.len(), build.shown.len())))
        .child(v_flex().flex_none().w_full().p(px(GAP)).gap(px(GAP)).children(slots))
        .child(head("inventory_2", "Spares", run.spares().len().to_string()).mt(px(6.0)))
        .child(
            v_flex()
                .id("spirit-spares")
                .flex_1()
                .min_h_0()
                .w_full()
                .p(px(GAP))
                .gap(px(GAP))
                .overflow_y_scroll()
                .track_scroll(&ui.spares)
                .children(spares)
                .when(none, |d| d.child(div().text_size(px(13.0)).text_color(theme::muted()).child("No spares. A sigil you take out, or buy with your slots full, waits here."))),
        );
    let back = nav::button(Target::new("spirit-back").mouse_only(), Btn::new("spirit-back").small().icon("arrow_back").label("Back"), false, cx, |this, _, _| close_loadout(this));
    let foot = h_flex().w_full().flex_none().justify_end().child(back);
    centred(stage().child(list).children(middle_and_side(state, run, &build, dirs, Some(foot), cx)))
}
