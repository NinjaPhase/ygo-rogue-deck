//! The Sigils tab: Spirit Mode's groups, 16 to a page, the chosen one's
//! sigils over its Ranks, and the sigil highlighted. What hasn't come up in
//! a run is a black shape and "???".

use super::*;
use crate::screens::spirit::color_of;

const LIST_W: f32 = 232.0;
const DETAIL_W: f32 = 318.0;
const PAGE: usize = 16;
const COLS: usize = 4;
const LINES: usize = 3;
const TILE_H: f32 = 100.0;
const GAP: f32 = 8.0;

pub(super) fn groups(data: &RogueData) -> impl Iterator<Item = &SigilDef> {
    data.sigils.iter().filter(|s| s.kind == SigilKind::Group && s.implemented)
}

fn of_group<'a>(data: &'a RogueData, group: &str) -> Vec<&'a SigilDef> {
    duel_core::rogue::real_sigils(data).filter(|s| s.groups.iter().any(|g| g == group)).collect()
}

pub(super) fn body(v: View, cx: &mut Context<AppView>) -> AnyElement {
    let all: Vec<_> = groups(v.spirit).collect();
    let at = v.s.group.min(all.len().saturating_sub(1));
    let Some(&g) = all.get(at) else { return div().into_any_element() };
    let (page, pages) = (at / PAGE, all.len().div_ceil(PAGE));
    let rows: Vec<_> = all.iter().enumerate().skip(page * PAGE).take(PAGE).map(|(i, g)| row(v, i, g, i == at, cx)).collect();
    let list = v_flex()
        .flex_none()
        .w(px(LIST_W))
        .gap(px(4.0))
        .child(list_head("Groups", theme::cy(), if pages > 1 { format!("{}/{pages}", page + 1) } else { String::new() }).mb(px(6.0)))
        .children(rows);
    let known = v.profile.knows_group(v.spirit, &g.id);
    let color = if known { color_of(g) } else { theme::c(0x7f9aa3) };
    let sigils = of_group(v.spirit, &g.id);
    let n = sigils.iter().filter(|s| seen(&s.id)).count();
    let shown = sigils.get(v.s.sigil.min(sigils.len().saturating_sub(1))).copied();
    let tiles = sigils.iter().enumerate().map(|(i, s)| tile(v, i, s, i == v.s.sigil, cx).into_any_element()).collect();
    let middle = v_flex()
        .flex_1()
        .min_w_0()
        .h_full()
        .gap(px(10.0))
        .child(list_head(if known { &g.name } else { "???" }, color, format!("{n} of {} seen", sigils.len())))
        .child(div().w_full().flex_none().h(px(LINES as f32 * (TILE_H + GAP) - GAP)).child(grid(tiles, COLS, TILE_H, GAP)))
        .child(ranks(v, g, known, color));
    h_flex().size_full().gap(px(16.0)).items_stretch().child(list).child(middle).child(detail(v, shown)).into_any_element()
}

fn best(v: View, group: &str) -> u32 {
    v.profile.spirit_ranks.get(group).copied().unwrap_or(0)
}

fn row(v: View, i: usize, g: &SigilDef, picked: bool, cx: &mut Context<AppView>) -> Stateful<Div> {
    let known = v.profile.knows_group(v.spirit, &g.id);
    let color = color_of(g);
    let edge = if known { color } else { theme::ca(0xaaebf5, 0.2) };
    let count = known.then(|| {
        let l = of_group(v.spirit, &g.id);
        format!("{}/{}", l.iter().filter(|s| seen(&s.id)).count(), l.len())
    });
    let el = h_flex()
        .id(rail_key(i))
        .w_full()
        .h(px(32.0))
        .px(px(7.0))
        .gap(px(7.0))
        .items_center()
        .border_l_2()
        .border_color(edge)
        .bg(linear_gradient(90.0, linear_color_stop(if known { color.opacity(0.2) } else { theme::ca(0x041620, 0.5) }, 0.0), linear_color_stop(theme::ca(0x041620, 0.5), 1.0)))
        .cursor_pointer()
        .child(cy::ico(if known { &g.glyph } else { "help" }, 17.0).text_color(if known { color } else { faint() }))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .font_family(theme::BODY)
                .font_weight(FontWeight::SEMIBOLD)
                .text_size(px(13.5))
                .text_color(if known { theme::fg() } else { faint() })
                .child(if known { g.name.clone() } else { "???".into() }),
        )
        .children(known.then(|| pips(color, best(v, &g.id))))
        .children(count.map(|c| div().flex_none().w(px(24.0)).flex().justify_end().text_size(px(12.0)).text_color(theme::muted()).child(c)))
        .when(picked, |d| d.child(div().absolute().inset_0().border_2().border_color(theme::cy())));
    let target = Target::new(rail_key(i)).group(RAIL).on_focus(move |this, _, _| choose_group(this, i));
    nav::tile(target, el, cx, Some(Box::new(move |this, _, _| choose_group(this, i))))
}

fn tile(v: View, i: usize, s: &SigilDef, picked: bool, cx: &mut Context<AppView>) -> Stateful<Div> {
    let known = seen(&s.id);
    let el = v_flex()
        .id(tile_key(i))
        .size_full()
        .p(px(6.0))
        .gap(px(5.0))
        .items_center()
        .justify_center()
        .border_1()
        .border_color(if picked { theme::cy() } else { theme::cya(0.2) })
        .bg(dark_fill())
        .child(art(&v.dirs.sigils, s, 62.0))
        .child(
            div()
                .w_full()
                .text_center()
                .font_family(theme::BODY)
                .font_weight(FontWeight::SEMIBOLD)
                .text_size(px(13.0))
                .line_height(px(14.5))
                .text_color(if known { theme::fg() } else { faint() })
                .child(if known { s.name.clone() } else { "???".into() }),
        );
    let look = move |this: &mut AppView, _: &mut Window, _: &mut Context<AppView>| {
        if let Some(s) = this.collection() {
            s.sigil = i;
        }
    };
    nav::tile(Target::new(tile_key(i)).group(TILES).primary_if(picked).on_focus(look).focus_on_hover(), el, cx, None)
}

fn ranks(v: View, g: &SigilDef, known: bool, color: Hsla) -> Div {
    let best = best(v, &g.id);
    let head = if known { format!("Ranks \u{b7} best reached: {}", if best > 0 { roman(best) } else { "none" }) } else { "Ranks".into() };
    let panel = v_flex()
        .w_full()
        .flex_1()
        .min_h_0()
        .px(px(12.0))
        .py(px(9.0))
        .gap(px(6.0))
        .border_1()
        .border_color(color.opacity(0.35))
        .bg(theme::ca(0x020a10, 0.55))
        .child(div().font_family(theme::DISPLAY).text_color(color).child(cy::spaced(&head.to_uppercase(), 10.5, 0.14)));
    if !known {
        return panel.child(fine("A group is shown once you have seen one of its sigils.".into()));
    }
    panel.children(g.ranks.iter().enumerate().map(|(i, t)| {
        let on = (i as u32) < best;
        h_flex()
            .w_full()
            .gap(px(10.0))
            .items_start()
            .text_size(px(12.0))
            .line_height(px(16.0))
            .text_color(if on { theme::fg() } else { theme::muted() })
            .child(div().flex_none().w(px(22.0)).font_family(theme::DISPLAY).font_weight(FontWeight::BOLD).text_size(px(11.0)).text_color(if on { color } else { faint() }).child(roman(i as u32 + 1)))
            .child(div().flex_1().min_w_0().child(t.clone()))
    }))
}

fn detail(v: View, s: Option<&SigilDef>) -> Div {
    let pane = pane(DETAIL_W);
    let Some(s) = s else { return pane };
    let picture = div().w_full().flex_none().h(px(150.0)).flex().items_center().justify_center().border_1().border_color(theme::cya(0.25)).bg(theme::cya(0.06)).child(art(&v.dirs.sigils, s, 138.0));
    if !seen(&s.id) {
        return pane
            .child(picture)
            .child(name("???", 19.0))
            .child(body_text("Not seen yet.".into(), theme::muted()))
            .child(fine("A sigil is shown here once its picture has come up in a run: in a shop, as a reward, or in a slot.".into()));
    }
    let groups = s.groups.iter().filter_map(|g| v.spirit.sigil(g)).map(|g| {
        let color = color_of(g);
        h_flex()
            .w_full()
            .h(px(34.0))
            .px(px(10.0))
            .gap(px(8.0))
            .items_center()
            .border_l_2()
            .border_color(color)
            .bg(color.opacity(0.13))
            .child(cy::ico(&g.glyph, 18.0).text_color(color))
            .child(div().flex_1().font_family(theme::BODY).font_weight(FontWeight::SEMIBOLD).text_size(px(14.0)).child(g.name.clone()))
            .child(pips(color, best(v, &g.id)))
    });
    let starts = in_game(v.spirit).find(|c| c.unlocked(v.profile) && c.loadouts.first().is_some_and(|l| l.relic == s.id));
    let note = format!("Usual price {} coins.{}", s.price, starts.map(|c| format!(" {} starts with it.", c.name)).unwrap_or_default());
    pane.child(picture)
        .child(name(&s.name, 19.0))
        .child(body_text(s.text(), theme::c(theme::LIME)))
        .child(sect("Groups"))
        .child(v_flex().w_full().flex_none().gap(px(6.0)).children(groups))
        .child(fine(note))
}
