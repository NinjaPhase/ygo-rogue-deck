//! The Spirits tab: each Duel Spirit in the game, the chosen one's picture,
//! and what it brings. One box describes its passive or the buff
//! highlighted, so nothing moves.

use super::*;
use crate::screens::rogue::sigil_picture;
use crate::screens::spirit::{color_of, portrait};

const LIST_W: f32 = 212.0;
const COLS: usize = 3;
const DETAIL_W: f32 = 468.0;

pub(super) fn body(v: View, who: &[&CharacterDef], cx: &mut Context<AppView>) -> AnyElement {
    let at = v.s.spirit.min(who.len().saturating_sub(1));
    let Some(&c) = who.get(at) else { return div().into_any_element() };
    let tiles = who.iter().enumerate().map(|(i, c)| tile(v, i, c, i == at, cx).into_any_element()).collect();
    let list = v_flex().flex_none().w(px(LIST_W)).gap(px(10.0)).child(list_head("Spirits", theme::cy(), String::new())).child(grid(tiles, COLS, 66.0, 7.0));
    h_flex().size_full().gap(px(16.0)).items_stretch().child(list).child(stage(v, c)).child(detail(v, c, cx)).into_any_element()
}

fn tile(v: View, i: usize, c: &CharacterDef, picked: bool, cx: &mut Context<AppView>) -> Stateful<Div> {
    let (open, won) = (c.unlocked(v.profile), v.profile.spirits_won.contains(&c.id));
    let edge = if won { gold().opacity(GOLD_EDGE) } else { theme::cya(0.25) };
    let mark = if won { Some(("trophy", gold())) } else { (!open).then(|| ("lock", theme::muted())) };
    let el = div()
        .id(rail_key(i))
        .relative()
        .size_full()
        .border_1()
        .border_color(edge)
        .bg(theme::c(0x04121b))
        .cursor_pointer()
        .child(backdrop(v.dirs))
        .child(div().absolute().inset_0().flex().items_center().justify_center().child(portrait(v.dirs, c, 58.0, 58.0, !open)))
        .children(mark.map(|(icon, color)| div().absolute().right(px(3.0)).bottom(px(3.0)).text_color(color).child(cy::ico(icon, 15.0))))
        .children(v.chosen(picked).then(chosen_mark));
    let target = v.in_list(Target::new(rail_key(i)).primary_if(picked).on_focus(move |this, _, _| choose_spirit(this, i)));
    let pick = move |this: &mut AppView, _: &mut Window, cx: &mut Context<AppView>| {
        choose_spirit(this, i);
        enter(this, cx);
    };
    nav::tile(target, el, cx, Some(Box::new(pick)))
}

/// The Spirit itself, over its name.
fn stage(v: View, c: &CharacterDef) -> Div {
    let (open, won) = (c.unlocked(v.profile), v.profile.spirits_won.contains(&c.id));
    let focus = c.spirit.as_ref().map(|s| s.focus.as_str()).unwrap_or_default();
    let state = if won {
        pill("trophy", "Run won", gold())
    } else if open {
        pill("lock_open", "Unlocked", theme::cy())
    } else {
        pill("lock", "Locked", theme::muted())
    };
    let ring = canvas(
        |_, _, _| {},
        |b, _, window, _| {
            // Dashes round the picture.
            let (cx, cy, r) = (b.origin.x + b.size.width / 2.0, b.origin.y + b.size.height / 2.0, 185.0);
            const DASHES: usize = 72;
            let at = |a: f32| point(cx + px(r * a.cos()), cy + px(r * a.sin()));
            for i in 0..DASHES {
                let a = i as f32 / DASHES as f32 * std::f32::consts::TAU;
                let mut p = PathBuilder::stroke(px(2.0));
                p.move_to(at(a));
                p.line_to(at(a + 0.6 / DASHES as f32 * std::f32::consts::TAU));
                if let Ok(path) = p.build() {
                    window.paint_path(path, theme::cya(0.3));
                }
            }
        },
    );
    div()
        .relative()
        .flex_1()
        .min_w_0()
        .h_full()
        .border_1()
        .border_color(theme::cya(0.18))
        .bg(theme::ca(0x041620, 0.55))
        .overflow_hidden()
        .child(
            div().absolute().top_0().left_0().right_0().bottom(px(74.0)).flex().items_center().justify_center().child(
                div()
                    .relative()
                    .size(px(370.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(div().absolute().inset(px(90.0)).rounded_full().bg(theme::cya(0.06)).shadow(cy::halo(theme::cya(0.28), 90.0)))
                    .child(ring.absolute().inset_0())
                    .child(portrait(v.dirs, c, 330.0, 320.0, !open)),
            ),
        )
        .child(
            h_flex()
                .absolute()
                .left_0()
                .right_0()
                .bottom_0()
                .h(px(74.0))
                .px(px(16.0))
                .gap(px(10.0))
                .items_center()
                .justify_between()
                .border_l_2()
                .border_color(theme::cy())
                .bg(theme::ca(0x020a10, 0.88))
                .child(
                    v_flex()
                        .flex_1()
                        .min_w_0()
                        .gap(px(4.0))
                        .child(name(if open { &c.name } else { "???" }, 20.0))
                        .child(div().text_size(px(12.5)).text_color(theme::muted()).child(if open { format!("Focus: {focus}") } else { "Locked".into() })),
                )
                .child(state),
        )
}

fn detail(v: View, c: &CharacterDef, cx: &mut Context<AppView>) -> Div {
    let pane = pane(DETAIL_W).gap(px(11.0));
    let Some(spirit) = c.spirit.as_ref().filter(|_| c.unlocked(v.profile)) else {
        let how = match c.unlock.as_deref() {
            Some("???") | None => "???".to_string(),
            Some(u) => format!("{}.", u.trim_end_matches('.')),
        };
        return pane.child(sect("How to unlock")).child(body_text(how, theme::c(theme::LIME))).child(fine("Its passive, starting sigil and buffs are shown once it is unlocked.".into()));
    };
    let buffs = || v.spirit.sigils.iter().filter(|b| b.kind == SigilKind::Buff && b.implemented);
    let (own, any): (Vec<_>, Vec<_>) = buffs().filter(|b| b.spirit.as_ref().is_none_or(|s| *s == c.id)).partition(|b| b.spirit.is_some());
    let shown = v.s.buff.and_then(|i| own.iter().chain(&any).nth(i).copied());
    let (icon, title, note, text) = match shown {
        Some(b) if v.profile.buffs_offered.contains(&b.id) => {
            let taken = v.profile.buffs_taken.contains(&b.id);
            (b.glyph.as_str(), b.name.as_str(), if taken { "Taken before" } else { "Offered, never taken" }, b.text())
        }
        Some(_) => ("help", "???", "Never offered", "Buffs are offered after a won Shadow Duel.".into()),
        None => ("auto_awesome", "Passive", "Always on", v.spirit.sigil(&spirit.passive).map(|p| p.text()).unwrap_or_default()),
    };
    let info = v_flex()
        .w_full()
        .flex_none()
        .h(px(142.0))
        .px(px(12.0))
        .py(px(10.0))
        .gap(px(7.0))
        .border_1()
        .border_color(theme::cya(0.25))
        .bg(theme::ca(0x020a10, 0.55))
        .child(
            h_flex()
                .w_full()
                .gap(px(7.0))
                .items_center()
                .child(cy::ico(icon, 18.0).text_color(theme::cy()))
                .child(div().font_family(theme::BODY).font_weight(FontWeight::BOLD).text_size(px(15.0)).child(title.to_string()))
                .child(div().flex_1())
                .child(div().text_size(px(12.0)).text_color(theme::muted()).child(note)),
        )
        .child(div().w_full().flex_1().min_h_0().pr(px(4.0)).child(scrolling("col-info", text, theme::fg(), &v.s.text)));
    let relic = c.loadouts.first().and_then(|l| v.spirit.sigil(&l.relic)).map(|s| {
        let chips = s.groups.iter().filter(|g| v.profile.knows_group(v.spirit, g)).filter_map(|g| v.spirit.sigil(g)).map(|g| {
            let color = color_of(g);
            div().size(px(22.0)).flex().items_center().justify_center().border_1().border_color(color).bg(color.opacity(0.18)).text_color(color).child(cy::ico(&g.glyph, 14.0))
        });
        h_flex()
            .w_full()
            .flex_none()
            .h(px(42.0))
            .gap(px(12.0))
            .items_center()
            .child(sigil_picture(&v.dirs.sigils, s, 42.0))
            .child(div().font_family(theme::BODY).font_weight(FontWeight::BOLD).text_size(px(15.5)).child(s.name.clone()))
            .child(h_flex().gap(px(5.0)).children(chips))
    });
    let (n, own_len) = (own.len(), own.len().div_ceil(2));
    let mut boxes = |list: &[&SigilDef], from: usize| grid(list.iter().enumerate().map(|(i, b)| buff(v, from + i, b, cx).into_any_element()).collect(), 2, 33.0, 6.0);
    let mine = if own_len == 0 { fine("None yet: it is offered the ones below.".into()) } else { boxes(&own, 0) };
    let every = boxes(&any, n);
    pane.child(sect("Passive and buffs"))
        .child(info)
        .child(sect("Starting sigil"))
        .children(relic)
        .child(sect("Its own buffs"))
        .child(mine)
        .child(sect("Buffs any Spirit can have"))
        .child(every)
}

fn buff(v: View, i: usize, b: &SigilDef, cx: &mut Context<AppView>) -> Stateful<Div> {
    let known = v.profile.buffs_offered.contains(&b.id);
    let el = h_flex()
        .id(buff_key(i))
        .size_full()
        .px(px(9.0))
        .gap(px(8.0))
        .items_center()
        .border_1()
        .border_color(if v.s.buff == Some(i) { theme::cy() } else { theme::cya(0.2) })
        .bg(dark_fill())
        .font_family(theme::BODY)
        .font_weight(FontWeight::SEMIBOLD)
        .text_size(px(13.5))
        .text_color(if known { theme::fg() } else { faint() })
        .child(cy::ico(if known { &b.glyph } else { "help" }, 18.0).when(known, |d| d.text_color(theme::cy())))
        .child(div().flex_1().min_w_0().truncate().child(if known { b.name.clone() } else { "???".into() }))
        .children(v.profile.buffs_taken.contains(&b.id).then(|| cy::ico("check", 16.0).text_color(gold())));
    let look = move |this: &mut AppView, _: &mut Window, _: &mut Context<AppView>| {
        if let Some(s) = this.collection() {
            if s.buff != Some(i) {
                s.buff = Some(i);
                s.rewind();
            }
        }
    };
    let target = v.in_pane(Target::new(buff_key(i)).primary_if(i == 0).on_focus(look).focus_on_hover());
    nav::tile(target, el, cx, None)
}
