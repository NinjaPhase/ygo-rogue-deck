//! The Loadout: the spares at the left, tried in a slot of the circuit
//! before they are equipped there.

use super::ready::{TOP, middle_and_side};
use super::*;
use crate::widgets::cy::Btn;

const SPARE_W: f32 = 236.0;
/// Room for all nine sigils that can be spares at once.
const SPARE_H: f32 = 54.0;

pub(crate) fn loadout_screen(state: &RogueState, run: &RogueRun, data: &RogueData, dirs: &Paths, cx: &mut Context<AppView>) -> Div {
    let ui = &state.spirit;
    let build = Build::of(ui, run, data);
    let at = chosen_slot(ui, run, data);
    let spares: Vec<Stateful<Div>> = run
        .spares()
        .iter()
        .enumerate()
        .filter_map(|(i, id)| Some((i, data.sigil(id)?)))
        .map(|(i, s)| {
            let tried = build.at.is_some() && ui.trying.as_deref() == Some(s.id.as_str());
            let member = matches!(&ui.look, Look::Group(g) if s.groups.contains(g));
            let el = h_flex()
                .id(spare_key(i))
                .relative()
                .w(px(SPARE_W))
                .h(px(SPARE_H))
                .px(px(10.0))
                .gap(px(10.0))
                .items_center()
                .cursor_pointer()
                .child(cy::plate(8.0, cy::Paint::flat(if tried { theme::c(theme::LIME) } else if member { theme::cy() } else { theme::cya(0.35) })))
                .child(sigil_icon(&dirs.sigils, s, 38.0))
                .child(
                    v_flex()
                        .min_w_0()
                        .gap(px(3.0))
                        .child(div().font_family(theme::BODY).font_weight(FontWeight::BOLD).text_size(px(13.5)).line_height(px(16.0)).whitespace_nowrap().child(s.name.clone()))
                        .child(marks(data, s, |_| true, 17.0)),
                );
            let (id, id2) = (s.id.clone(), s.id.clone());
            let target = Target::new(spare_key(i)).group("spirit-spares").primary_if(i == 0).focus_on_hover().on_focus(move |this, _, _| try_spare(this, &id));
            nav::tile(target, el, cx, Some(Box::new(move |this, _, _| equip(this, &id2))))
        })
        .collect();
    let n = spares.len();
    let list = v_flex()
        .absolute()
        .left_0()
        .top(px(TOP))
        .w(px(SPARE_W))
        .gap(px(7.0))
        .child(h_flex().h(px(24.0)).w_full().child(cy::section_head("inventory_2", "Spares")).child(div().flex_1()).child(div().text_sm().child(n.to_string())))
        .children(spares)
        .when(n == 0, |d| d.child(div().text_size(px(13.0)).text_color(theme::muted()).child("No spares. A sigil you buy with your slots full, or take out, waits here.")));

    let glyph = |b: PadButton, cx: &mut Context<AppView>| div().ml_auto().size(px(18.0)).flex_none().child(nav::glyph(&dirs.glyphs, cx.global::<PadNav>(), b));
    let foot = match (build.at.and_then(|i| build.shown[i]), run.sigils.get(at).and_then(|id| data.sigil(id))) {
        (Some(s), _) => {
            let id = s.id.clone();
            let end = glyph(PadButton::A, cx);
            Some(nav::button(Target::new("spirit-equip").mouse_only(), Btn::new("spirit-equip").primary().w_full().icon("check").label(format!("Equip {}", s.name)).child(end), false, cx, move |this, _, _| equip(this, &id)))
        }
        (None, Some(s)) => {
            let end = glyph(PadButton::X, cx);
            Some(nav::button(Target::new("spirit-out").mouse_only(), Btn::new("spirit-out").w_full().icon("logout").label(format!("Take out {}", s.name)).child(end), false, cx, |this, _, _| take_out(this)))
        }
        _ => None,
    };
    let back = nav::button(Target::new("spirit-back").mouse_only(), Btn::new("spirit-back").small().icon("arrow_back").label("Back"), false, cx, |this, _, _| close_loadout(this));
    let foot = v_flex().w_full().flex_none().gap(px(8.0)).children(foot.map(|b| b.w_full())).child(h_flex().justify_end().child(back));
    centred(stage().child(list).children(middle_and_side(state, run, &build, dirs, Some(foot), cx)))
}
