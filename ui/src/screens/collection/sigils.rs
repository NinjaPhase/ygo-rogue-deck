//! The Sigils tab: Spirit Mode's groups in a scrolling list, the chosen one's
//! sigils over its Ranks, and the sigil highlighted. What hasn't come up in
//! a run is a black shape and "???".

use super::*;
use crate::screens::spirit::color_of;
use crate::widgets::card_detail::scrollbar;

const LIST_W: f32 = 232.0;
const DETAIL_W: f32 = 318.0;
/// The groups' list: how many show at once, a row with the gap under it, and
/// how many stay in view past the one the controller is on.
const SHOWN: usize = 16;
const ROW: f32 = 36.0;
const AHEAD: usize = 3;
/// Room round the rows for the highlight.
const EDGE: f32 = 7.0;
const COLS: usize = 4;
const LINES: usize = 3;
const TILE_H: f32 = 100.0;
const GAP: f32 = 8.0;

pub(super) fn groups(data: &RogueData) -> impl Iterator<Item = &SigilDef> {
    data.sigils.iter().filter(|s| s.kind == SigilKind::Group && s.implemented)
}

/// How far down (px) the list is, from `now`, with the controller on group
/// `at` of `n`: it moves once fewer than [`AHEAD`] are in view past `at`.
fn scrolled(now: f32, at: usize, n: usize) -> f32 {
    let (at, n, shown, ahead) = (at as f32, n as f32, SHOWN as f32, AHEAD as f32);
    now.max((at + 1.0 + ahead - shown) * ROW).min((at - ahead) * ROW).min((n - shown) * ROW).max(0.0)
}

/// Keep the group the controller is on in view, the list first moved by `by`
/// rows.
fn follow(s: &CollectionState, at: usize, n: usize, by: f32) {
    let now = -crate::scale::design(s.groups_scroll.offset().y);
    s.groups_scroll.set_offset(point(px(0.0), px(-scrolled(now + by * ROW, at, n))));
}

/// The group a page `up` or down the list (`None`: at its end already).
pub(super) fn page(s: &CollectionState, n: usize, up: bool) -> Option<usize> {
    let to = if up { s.group.saturating_sub(SHOWN) } else { (s.group + SHOWN).min(n.saturating_sub(1)) };
    (to != s.group).then(|| {
        follow(s, to, n, if up { -(SHOWN as f32) } else { SHOWN as f32 });
        to
    })
}

fn of_group<'a>(data: &'a RogueData, group: &str) -> Vec<&'a SigilDef> {
    duel_core::rogue::real_sigils(data).filter(|s| s.groups.iter().any(|g| g == group)).collect()
}

pub(super) fn body(v: View, cx: &mut Context<AppView>) -> AnyElement {
    let all: Vec<_> = groups(v.spirit).collect();
    let at = v.s.group.min(all.len().saturating_sub(1));
    let Some(&g) = all.get(at) else { return div().into_any_element() };
    let rows: Vec<_> = all.iter().enumerate().map(|(i, g)| row(v, i, g, i == at, cx).mb(px(ROW - 32.0))).collect();
    // The scrolled area is a little bigger than the rows, so the highlight
    // round one isn't cut off.
    let list = v_flex().flex_none().w(px(LIST_W)).gap(px(10.0)).child(list_head("Groups", theme::cy(), String::new())).child(
        div()
            .relative()
            .w_full()
            .h(px(SHOWN as f32 * ROW))
            .child(
                div()
                    .id("col-groups")
                    .absolute()
                    .top(px(-EDGE))
                    .bottom(px(-EDGE))
                    .left(px(-EDGE))
                    .right(px(-EDGE))
                    .p(px(EDGE))
                    .overflow_y_scroll()
                    .track_scroll(&v.s.groups_scroll)
                    .children(rows)
                    // (Padding at the end isn't scrolled to.)
                    .child(div().h(px(EDGE))),
            )
            .child(div().absolute().top(px(-EDGE)).bottom(px(-EDGE)).right(px(-3.0)).w(px(0.0)).children(scrollbar(&v.s.groups_scroll))),
    );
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
        .children(count.map(|c| div().flex_none().w(px(34.0)).flex().justify_end().text_size(px(12.0)).text_color(theme::muted()).child(c)))
        .children(v.chosen(picked).then(chosen_mark));
    let n = groups(v.spirit).count();
    let target = v.in_list(Target::new(rail_key(i)).primary_if(picked).on_focus(move |this, _, _| {
        choose_group(this, i);
        if let Some(s) = this.collection() {
            follow(s, i, n, 0.0);
        }
    }));
    let pick = move |this: &mut AppView, _: &mut Window, cx: &mut Context<AppView>| {
        choose_group(this, i);
        enter(this, cx);
    };
    nav::tile(target, el, cx, Some(Box::new(pick)))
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
        .border_color(if v.chosen(picked) { theme::cy() } else { theme::cya(0.2) })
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
            if s.sigil != i {
                s.sigil = i;
                s.rewind();
            }
        }
    };
    nav::tile(v.in_pane(Target::new(tile_key(i)).primary_if(picked).on_focus(look).focus_on_hover()), el, cx, None)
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
    // The same places for every sigil, seen or not.
    let known = seen(&s.id);
    let value = if known {
        h_flex().gap(px(5.0)).items_center().text_color(gold()).child(cy::ico("monetization_on", 18.0)).child(cy::num(s.price.to_string(), 17.0))
    } else {
        div().font_family(theme::DISPLAY).font_weight(FontWeight::BOLD).text_size(px(15.0)).text_color(faint()).child("???")
    };
    let cost = h_flex()
        .w_full()
        .flex_none()
        .h(px(22.0))
        .gap(px(10.0))
        .items_center()
        .child(div().font_family(theme::DISPLAY).text_color(theme::muted()).child(cy::spaced("COST", 11.0, 0.16)))
        .child(value);
    let (title, text, color) = if known { (s.name.as_str(), s.text(), theme::c(theme::LIME)) } else { ("???", "Not seen yet.".into(), theme::muted()) };
    let pane = pane
        .child(picture)
        .child(v_flex().w_full().flex_none().gap(px(4.0)).child(name_line(title, DETAIL_W - 28.0)).child(cost))
        .child(text_box("col-text", text, color, lines(6), &v.s.text));
    if !known {
        return pane;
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
    pane.child(sect("Groups"))
        .child(v_flex().w_full().flex_none().gap(px(6.0)).children(groups))
        .children(starts.map(|c| fine(format!("{} starts with it.", c.name))))
}

#[cfg(test)]
mod tests {
    use super::{AHEAD, ROW, SHOWN, scrolled};

    #[test]
    fn the_list_moves_three_from_either_end() {
        let n = 31;
        let top = |now: f32, at: usize| scrolled(now * ROW, at, n) / ROW;
        // Down: still until 3 are left below.
        let mut now = 0.0;
        for at in 0..n {
            now = top(now, at);
            assert_eq!(now, (at + 1 + AHEAD).saturating_sub(SHOWN).min(n - SHOWN) as f32, "down to {at}");
        }
        // Back up: still until 3 are left above.
        for at in (0..n).rev() {
            now = top(now, at);
            assert_eq!(now, at.saturating_sub(AHEAD).min(n - SHOWN) as f32, "up to {at}");
        }
        // Fewer than fit never move.
        assert_eq!(scrolled(0.0, 9, 10), 0.0);
    }
}
