//! The Achievements tab: Spirit or Rogue Mode's (X), the sets, the chosen
//! one's achievements, and the one highlighted.

use super::*;
use crate::screens::spirit::portrait;
use duel_core::rogue::CHALLENGE_TOP;

const RAIL_W: f32 = 212.0;
const DETAIL_W: f32 = 318.0;
/// More than these are drawn smaller, 4 to a line.
const BIG: usize = 15;

fn state(a: &Achievement) -> Medal {
    if a.earned() {
        Medal::Earned
    } else if a.have > 0 {
        Medal::UnderWay
    } else {
        Medal::Locked
    }
}

/// A medal's mark: a Challenge level is its number.
fn mark(a: &Achievement) -> &str {
    if a.set == AchievementSet::Challenge { a.id.rsplit(':').next().unwrap_or_default() } else { &a.icon }
}

fn person<'a>(v: View<'a>, a: &Achievement, id: Option<&String>) -> Option<&'a CharacterDef> {
    let data = if a.set.mode() == Mode::Spirit { v.spirit } else { v.rogue };
    data.character(id?)
}

pub(super) fn body(v: View, cx: &mut Context<AppView>) -> AnyElement {
    let list: Vec<_> = v.all.iter().filter(|a| a.set == v.s.set).collect();
    let at = v.s.at.min(list.len().saturating_sub(1));
    let earned = list.iter().filter(|a| a.earned()).count();
    let mut tiles: Vec<AnyElement> = list
        .iter()
        .enumerate()
        .map(|(i, a)| {
            let picked = v.chosen(i == at);
            let el = match a.set {
                AchievementSet::Spirits | AchievementSet::InPerson => spirit_tile(v, i, a, picked),
                AchievementSet::Duelists => duelist_tile(v, i, a, picked),
                _ => medal_tile(v, i, a, picked, list.len() > BIG),
            };
            let target = v.in_pane(Target::new(tile_key(i)).primary_if(i == at).on_focus(move |this, _, _| look_at(this, i)).focus_on_hover());
            nav::tile(target, el, cx, None).into_any_element()
        })
        .collect();
    let tiles = match v.s.set {
        AchievementSet::Spirits | AchievementSet::InPerson => grid(tiles, 3, 136.0, 10.0),
        AchievementSet::Duelists => {
            // Those still to come, with nothing to win.
            tiles.extend(v.rogue.characters.iter().filter(|c| !in_game(v.rogue).any(|x| x.id == c.id)).map(|c| soon(v, c).into_any_element()));
            grid(tiles, 6, 88.0, 8.0)
        }
        // The groups: 7 lines.
        _ if list.len() > 24 => grid(tiles, 4, 73.0, 8.0),
        _ if list.len() > BIG => grid(tiles, 4, 87.0, 8.0),
        _ => grid(tiles, 3, 100.0, 10.0),
    };
    let middle = v_flex().flex_1().min_w_0().h_full().gap(px(10.0)).child(list_head(v.s.set.name(), theme::cy(), format!("{earned} of {} earned", list.len()))).child(tiles);
    h_flex().size_full().gap(px(16.0)).items_stretch().child(rail(v, cx)).child(middle).child(list.get(at).map_or_else(|| pane(DETAIL_W), |a| detail(v, a))).into_any_element()
}

// ---- the sets

fn rail(v: View, cx: &mut Context<AppView>) -> Div {
    let mode = v.s.set.mode();
    let of_mode: Vec<_> = v.all.iter().filter(|a| a.set.mode() == mode).collect();
    let done = of_mode.iter().filter(|a| a.earned()).count();
    let x = nav::glyph(&v.dirs.glyphs, cx.global::<PadNav>(), PadButton::X);
    let mut side = |m: Mode, text: &'static str| {
        let on = m == mode;
        let lit = linear_gradient(90.0, linear_color_stop(theme::cy(), 0.0), linear_color_stop(theme::c(0x8af7ff), 1.0));
        let news = v.all.iter().any(|a| a.set.mode() == m && v.profile.is_news(a));
        let el = div()
            .id(text)
            .relative()
            .flex_1()
            .h(px(32.0))
            .flex()
            .items_center()
            .justify_center()
            .border_1()
            .border_color(theme::cya(0.2))
            .cursor_pointer()
            .font_family(theme::DISPLAY)
            .font_weight(FontWeight::BOLD)
            .map(|d| if on { d.bg(lit).text_color(theme::c(theme::ON_LIT)) } else { d.bg(dark_fill()).text_color(theme::muted()) })
            .child(cy::spaced(&text.to_uppercase(), 11.5, 0.12))
            .children((news && !on).then(|| new_tag("NEW").absolute().top(px(-10.0)).right(px(-4.0))));
        nav::custom(Target::new(text), false, el, cx, Some(Box::new(move |this, _, cx| switch_mode(this, m, cx))), None)
    };
    let switch = h_flex().w_full().flex_none().gap(px(6.0)).items_center().child(side(Mode::Spirit, "Spirit")).child(x).child(side(Mode::Rogue, "Rogue"));
    let share = done as f32 / of_mode.len().max(1) as f32;
    let total = h_flex()
        .relative()
        .w_full()
        .flex_none()
        .h(px(92.0))
        .px(px(14.0))
        .gap(px(14.0))
        .items_center()
        .child(cy::plate(cy::CUT, cy::Paint::panel()))
        .child(ring(share))
        .child(
            v_flex()
                .child(cy::num(format!("{done}/{}", of_mode.len()), 21.0).text_color(gold()))
                .child(div().text_color(theme::muted()).child(cy::spaced(if mode == Mode::Spirit { "SPIRIT MODE" } else { "ROGUE MODE" }, 11.0, 0.12))),
        );
    let rows: Vec<_> = sets(mode).iter().enumerate().map(|(i, &set)| set_row(v, i, set, cx)).collect();
    v_flex()
        .flex_none()
        .w(px(RAIL_W))
        .h_full()
        .gap(px(12.0))
        .child(switch)
        .child(total)
        .child(v_flex().w_full().gap(px(8.0)).children(rows))
        .child(div().flex_1())
        .child(div().text_size(px(11.0)).line_height(px(16.0)).text_color(faint()).child("Every save slot and every run counts."))
}

fn set_row(v: View, i: usize, set: AchievementSet, cx: &mut Context<AppView>) -> Stateful<Div> {
    let list: Vec<_> = v.all.iter().filter(|a| a.set == set).collect();
    let done = list.iter().filter(|a| a.earned()).count();
    let news = list.iter().any(|a| v.profile.is_news(a));
    let on = set == v.s.set;
    let el = v_flex()
        .id(rail_key(i))
        .relative()
        .w_full()
        .h(px(50.0))
        .px(px(12.0))
        .justify_center()
        .gap(px(8.0))
        .border_1()
        .border_color(theme::cya(0.2))
        .bg(dark_fill())
        .cursor_pointer()
        .child(
            h_flex()
                .w_full()
                .gap(px(8.0))
                .items_center()
                .child(cy::ico(set.icon(), 19.0).text_color(if done == list.len() { gold() } else { theme::cy() }))
                .child(div().flex_1().font_family(theme::DISPLAY).font_weight(FontWeight::BOLD).child(cy::spaced(&set.name().to_uppercase(), 12.5, 0.1)))
                .child(h_flex().text_size(px(13.0)).child(div().text_color(gold()).child(done.to_string())).child(div().text_color(theme::muted()).child(format!("/{}", list.len())))),
        )
        .child(bar(done, list.len(), true))
        .children(v.chosen(on).then(chosen_mark))
        .children(news.then(|| new_tag("NEW").absolute().top(px(-10.0)).right(px(-5.0))));
    let target = v.in_list(Target::new(rail_key(i)).primary_if(on).on_focus(move |this, _, _| choose_set(this, set)));
    let pick = move |this: &mut AppView, _: &mut Window, cx: &mut Context<AppView>| {
        choose_set(this, set);
        enter(this, cx);
    };
    nav::tile(target, el, cx, Some(Box::new(pick)))
}

/// The share earned, as a ring.
fn ring(share: f32) -> Div {
    let arc = canvas(
        |_, _, _| {},
        move |b, _, window, _| {
            let (cx, cy, r) = (b.origin.x + b.size.width / 2.0, b.origin.y + b.size.height / 2.0, 26.0);
            let mut line = |to: f32, color: Hsla| {
                if to <= 0.0 {
                    return;
                }
                let steps = (to * 72.0).ceil() as usize;
                let at = |k: usize| {
                    let a = to * k as f32 / steps as f32 * std::f32::consts::TAU;
                    point(cx + px(r * a.sin()), cy - px(r * a.cos()))
                };
                let mut p = PathBuilder::stroke(px(6.0));
                p.move_to(at(0));
                (1..=steps).for_each(|k| p.line_to(at(k)));
                if let Ok(path) = p.build() {
                    window.paint_path(path, color);
                }
            };
            line(1.0, theme::cya(0.15));
            line(share.min(1.0), theme::c(theme::GOLD));
        },
    );
    div().relative().flex_none().size(px(64.0)).flex().items_center().justify_center().child(arc.absolute().inset_0()).child(cy::num(format!("{}%", (share * 100.0) as u32), 14.0))
}

// ---- the tiles

fn medal_tile(v: View, i: usize, a: &Achievement, picked: bool, small: bool) -> Stateful<Div> {
    let (fresh, st) = (v.profile.is_news(a), state(a));
    let edge = if picked { theme::cy() } else if fresh { theme::mg() } else if a.earned() { gold().opacity(0.45) } else { theme::cya(0.2) };
    let fill: Background = if a.earned() { linear_gradient(160.0, linear_color_stop(theme::ca(0x3c2e08, 0.7), 0.0), linear_color_stop(theme::ca(0x041620, 0.8), 0.6)) } else { dark_fill().into() };
    let whose = person(v, a, a.about.as_ref()).filter(|_| a.set == AchievementSet::Mastery);
    let foot = if a.earned() {
        h_flex().gap(px(4.0)).items_center().text_color(gold()).font_family(theme::DISPLAY).child(cy::ico("check", 15.0)).child(cy::spaced("EARNED", 10.5, 0.14))
    } else if a.veiled {
        div().text_color(faint()).font_family(theme::DISPLAY).child(cy::spaced("HIDDEN", 10.5, 0.14))
    } else if let Some(c) = whose {
        // Done or not: whose it is says more than 0/1.
        let open = c.unlocked(v.profile);
        div().w_full().truncate().text_size(px(12.0)).text_color(if open { theme::cy() } else { faint() }).child(if open { c.name.clone() } else { "Locked Spirit".into() })
    } else {
        let count = div().flex_none().text_size(px(12.0)).text_color(if a.have > 0 { theme::cy() } else { faint() }).child(format!("{}/{}", a.have, a.need));
        h_flex().w_full().gap(px(8.0)).items_center().child(div().flex_1().child(bar(a.have as usize, a.need as usize, false))).child(count)
    };
    // Who it unlocks, in its corner.
    let reward = person(v, a, a.reward.first()).map(|c| {
        div()
            .absolute()
            .right(px(8.0))
            .top(px(8.0))
            .size(px(24.0))
            .overflow_hidden()
            .border_1()
            .border_color(theme::cya(0.35))
            .bg(theme::ca(0x020a10, 0.8))
            .child(if c.spirit.is_some() {
                portrait(v.dirs, c, 22.0, 22.0, !c.unlocked(v.profile)).into_any_element()
            } else {
                duelist(v.dirs, c, 22.0, !c.unlocked(v.profile), true).into_any_element()
            })
    });
    let has_reward = reward.is_some();
    h_flex()
        .id(tile_key(i))
        .relative()
        .size_full()
        .px(px(if small { 8.0 } else { 11.0 }))
        .gap(px(if small { 8.0 } else { 11.0 }))
        .items_center()
        .border_1()
        .border_color(edge)
        .bg(fill)
        .when(fresh, |d| d.shadow(cy::halo(theme::mg().opacity(0.35), 16.0)))
        .child(medal(mark(a), st, fresh, if small { 40.0 } else { 50.0 }))
        .child(
            v_flex()
                .flex_1()
                .min_w_0()
                .h_full()
                .py(px(if small { 9.0 } else { 11.0 }))
                .child(
                    div()
                        .w_full()
                        .flex_1()
                        .flex()
                        .items_center()
                        .when(has_reward, |d| d.pr(px(24.0)))
                        .font_family(theme::BODY)
                        .font_weight(FontWeight::BOLD)
                        .text_size(px(if small { 13.5 } else { 16.0 }))
                        .line_height(px(if small { 16.5 } else { 19.0 }))
                        .text_color(if st == Medal::Locked { theme::muted() } else { theme::fg() })
                        .child(div().w_full().min_w_0().child(a.name.clone())),
                )
                .child(foot),
        )
        .children(reward)
        .children(fresh.then(|| new_tag("NEW").absolute().top(px(-7.0)).left(px(10.0))))
}

fn spirit_tile(v: View, i: usize, a: &Achievement, picked: bool) -> Stateful<Div> {
    let c = person(v, a, a.about.as_ref());
    let open = c.is_some_and(|c| c.unlocked(v.profile));
    let (icon, color) = if a.earned() { ("trophy", gold()) } else { (if open { "lock_open" } else { "lock" }, faint()) };
    div()
        .id(tile_key(i))
        .relative()
        .size_full()
        .border_1()
        .border_color(if picked { theme::cy() } else if a.earned() { gold().opacity(GOLD_EDGE) } else { theme::cya(0.25) })
        .bg(theme::c(0x04121b))
        .child(backdrop(v.dirs))
        .child(div().absolute().top_0().left_0().right_0().bottom(px(33.0)).flex().items_center().justify_center().children(c.map(|c| portrait(v.dirs, c, 170.0, 98.0, !open))))
        .child(
            h_flex()
                .absolute()
                .left_0()
                .right_0()
                .bottom_0()
                .h(px(33.0))
                .px(px(10.0))
                .gap(px(6.0))
                .items_center()
                .bg(theme::ca(theme::BG, 0.85))
                .font_family(theme::BODY)
                .font_weight(FontWeight::BOLD)
                .text_size(px(if a.set == AchievementSet::InPerson { 12.5 } else { 14.0 }))
                .child(div().flex_1().min_w_0().truncate().child(a.name.clone()))
                .child(cy::ico(icon, 18.0).text_color(color)),
        )
        .children(v.profile.is_news(a).then(|| new_tag("NEW").absolute().top(px(-7.0)).left(px(10.0))))
}

/// The duelists' tiles are cropped from the top; about this wide.
const FACE_W: f32 = 104.0;

fn duelist_tile(v: View, i: usize, a: &Achievement, picked: bool) -> Stateful<Div> {
    let c = person(v, a, a.about.as_ref());
    let open = c.is_some_and(|c| c.unlocked(v.profile));
    let best = c.and_then(|c| v.profile.highest(&c.id));
    let levels = (0..=CHALLENGE_TOP).map(|l| div().flex_1().h_full().bg(if best.is_some_and(|b| l <= b) { gold() } else { theme::ca(0xaaebf5, 0.18) }));
    div()
        .id(tile_key(i))
        .relative()
        .size_full()
        .border_1()
        .border_color(if picked { theme::cy() } else if a.earned() { gold().opacity(GOLD_EDGE) } else { theme::cya(0.22) })
        .bg(theme::c(0x04121b))
        .child(
            div().absolute().inset_0().overflow_hidden().child(backdrop(v.dirs)).child(div().absolute().inset_0().flex().justify_center().child(
                div().relative().flex_none().w(px(FACE_W)).h_full().children(c.map(|c| duelist(v.dirs, c, FACE_W, !open, a.earned()))),
            )),
        )
        .children((!open).then(|| div().absolute().right(px(4.0)).top(px(4.0)).text_color(theme::muted()).child(cy::ico("lock", 15.0))))
        .child(h_flex().absolute().left_0().right_0().bottom_0().h(px(16.0)).px(px(5.0)).py(px(4.0)).gap(px(2.0)).bg(theme::ca(theme::BG, 0.8)).children(levels))
        .children(v.profile.is_news(a).then(|| new_tag("NEW").absolute().top(px(-7.0)).left(px(4.0))))
}

fn soon(v: View, c: &CharacterDef) -> Div {
    div()
        .relative()
        .size_full()
        .overflow_hidden()
        .border_1()
        .border_dashed()
        .border_color(theme::cya(0.22))
        .child(div().absolute().inset_0().flex().justify_center().opacity(0.4).child(div().relative().w(px(FACE_W)).h_full().child(duelist(v.dirs, c, FACE_W, true, false))))
        .child(v_flex().absolute().inset_0().items_center().justify_center().gap(px(3.0)).text_color(theme::muted()).font_family(theme::DISPLAY).child(cy::spaced("COMING", 9.0, 0.14)).child(cy::spaced("SOON", 9.0, 0.14)))
}

// ---- the one highlighted

/// The details. Each part has one height and one place throughout a set, so
/// nothing moves from one achievement to the next: only the last parts can be
/// missing, and long texts scroll.
fn detail(v: View, a: &Achievement) -> Div {
    let status = match state(a) {
        Medal::Earned => pill("check", "Earned", gold()),
        _ if a.veiled => pill("lock", "Hidden", theme::muted()),
        Medal::UnderWay => pill("trending_up", "In progress", theme::cy()),
        Medal::Locked => pill("lock", "Not yet", theme::muted()),
    };
    let text = text_box("col-text", format!("{}.", a.text), theme::c(theme::LIME), lines(if a.set == AchievementSet::Mastery { 5 } else { 3 }), &v.s.text);
    let gives = v.all.iter().any(|x| x.set == a.set && !x.reward.is_empty());
    let reward = gives.then(|| reward(v, a.reward.iter().filter_map(|id| person(v, a, Some(id))).collect()));
    let about = person(v, a, a.about.as_ref()).filter(|_| matches!(a.set, AchievementSet::Spirits | AchievementSet::InPerson | AchievementSet::Duelists));
    let pane = pane(DETAIL_W);
    let Some(c) = about else {
        let head = h_flex().w_full().flex_none().h(px(84.0)).gap(px(14.0)).items_center().child(medal(mark(a), state(a), false, 84.0)).child(
            v_flex().flex_1().min_w_0().gap(px(6.0)).items_start().child(name(&a.name, 16.0)).child(status),
        );
        let big = |t: String, c: Hsla| cy::bold(30.0).text_color(c).child(t);
        let count = if a.veiled {
            h_flex().child(big("???".into(), faint()))
        } else if a.earned() {
            h_flex().child(big(if a.need > 1 { format!("{}/{}", a.need, a.need) } else { "DONE".into() }, gold()))
        } else {
            h_flex().gap(px(8.0)).child(big(a.have.to_string(), theme::cy())).child(div().font_family(theme::DISPLAY).text_size(px(15.0)).text_color(theme::muted()).child(format!("/ {}", a.need)))
        };
        let progress = v_flex()
            .w_full()
            .flex_none()
            .gap(px(8.0))
            .child(sect("Progress"))
            .child(count.h(px(38.0)).items_center())
            .child(bar(a.have as usize, a.need as usize, a.earned()));
        let notes = note(v, a).map(|t| under("Details", text_box("col-notes", t, theme::muted(), lines(4), &v.s.notes)));
        let whose = person(v, a, a.about.as_ref()).filter(|c| a.set == AchievementSet::Mastery && c.unlocked(v.profile)).map(|c| under("Duel Spirit", rewarded(v, c, 76.0)));
        return pane.child(head).child(text).child(progress).children(reward).children(whose).children(notes).children(mosaic(a));
    };
    let open = c.unlocked(v.profile);
    let spirit = a.set != AchievementSet::Duelists;
    let title = match a.set {
        AchievementSet::InPerson => &a.name,
        _ if spirit && !open => "???",
        _ => &c.name,
    };
    let who = if spirit {
        div().absolute().right(px(6.0)).top_0().bottom_0().flex().items_center().child(portrait(v.dirs, c, 170.0, 138.0, !open))
    } else {
        div().absolute().right(px(6.0)).top_0().w(px(170.0)).h_full().child(duelist(v.dirs, c, 170.0, !open, a.earned()))
    };
    let shade = linear_gradient(0.0, linear_color_stop(theme::ca(theme::BG, 0.85), 0.0), linear_color_stop(theme::ca(theme::BG, 0.0), 1.0));
    let picture = div()
        .relative()
        .w_full()
        .flex_none()
        .h(px(150.0))
        .overflow_hidden()
        .border_1()
        .border_color(if a.earned() { gold().opacity(0.5) } else { theme::cya(0.25) })
        .child(backdrop(v.dirs))
        .child(who)
        .child(div().absolute().left_0().right_0().bottom_0().h(px(84.0)).bg(shade))
        .child(
            v_flex()
                .absolute()
                .left(px(12.0))
                .right(px(12.0))
                .bottom(px(10.0))
                .gap(px(5.0))
                .items_start()
                .child(name_line(title, DETAIL_W - 54.0))
                .child(status.bg(theme::ca(theme::BG, 0.7))),
        );
    let pane = pane.child(picture).child(text);
    if spirit {
        return pane.children(reward);
    }
    let best = v.profile.highest(&c.id);
    let next = best.map_or(0, |b| b + 1);
    let levels = h_flex().w_full().flex_none().gap(px(5.0)).children((0..=CHALLENGE_TOP).map(|l| {
        let color = if best.is_some_and(|b| l <= b) { gold() } else if l == next { theme::cy() } else { faint() };
        v_flex()
            .flex_1()
            .h(px(34.0))
            .items_center()
            .justify_center()
            .border_1()
            .border_color(color.opacity(color.a * 0.6))
            .text_color(color)
            .font_family(theme::DISPLAY)
            .child(div().text_size(px(13.0)).line_height(px(15.0)).font_weight(FontWeight::BOLD).child(l.to_string()))
            .child(div().text_size(px(8.0)).line_height(px(10.0)).child("LV"))
    }));
    let how = c.unlock.as_ref().map_or("Unlocked from the start.".to_string(), |u| format!("{}.", u.trim_end_matches('.')));
    let how = text_box("col-notes", how, if open { theme::c(theme::LIME) } else { theme::fg() }, lines(3), &v.s.notes);
    pane.child(under("Challenge levels won", levels)).children(reward).child(under(if open { "How it was unlocked" } else { "How to unlock" }, how))
}

/// A part of the details under its heading.
fn under(text: &str, part: Div) -> Div {
    v_flex().w_full().flex_none().gap(px(12.0)).child(sect(text)).child(part)
}

/// What a count is of, where its text doesn't say.
fn note(v: View, a: &Achievement) -> Option<String> {
    let feat = |id: &str| v.profile.feat(id);
    let left = a.need - a.have;
    Some(match (a.set, a.id.split(':').nth(1)?) {
        _ if a.veiled => return None,
        (AchievementSet::Groups, _) => "The best Rank reached in a Duel, in any run.".into(),
        (AchievementSet::Feats, "dice_and_coins") => format!("Dice rolled: {}. Coins tossed: {}. The smaller counts.", feat("dice_rolled"), feat("coins_tossed")),
        (AchievementSet::Feats, "singles_bought") if left > 0 => format!("Added up across runs. {left} to go."),
        (AchievementSet::Challenge, _) => {
            let levels = &v.profile.character_levels;
            let level: u8 = mark(a).parse().ok()?;
            let won = levels.values().filter(|&&l| l >= level).count();
            let best = levels.values().max().map_or("none".into(), |b| format!("Lv. {b}"));
            format!("{}Best so far: {best}. Won at Lv. {level} or above by {won} of {} duelists.", if level > 0 { "Each level keeps the ones below it. " } else { "" }, in_game(v.rogue).count())
        }
        (AchievementSet::Sigils, _) | (AchievementSet::Discoveries, "third" | "two_thirds" | "sigils") => {
            format!("A {} is seen once its picture has been shown: owned, in a shop, offered, or an opponent's.", a.set.mode().called().one)
        }
        (AchievementSet::Mastery, _) => {
            let c = person(v, a, a.about.as_ref())?;
            if c.unlocked(v.profile) { format!("Counts only with {} as your Duel Spirit.", c.name) } else { "Unlock its Spirit to see what it is.".into() }
        }
        (AchievementSet::Discoveries, "used_third" | "used_two_thirds" | "used_sigils") => "Added up across runs. Every sigil in your slots counts when you win a Duel; spares don't.".into(),
        (AchievementSet::Discoveries, "groups_third" | "groups_two_thirds" | "groups_won") => "Added up across runs. Every group at Rank I or higher in a Duel counts when you win it.".into(),
        (AchievementSet::Discoveries, "buffs") => "Buffs are offered after a won Shadow Duel.".into(),
        _ => return None,
    })
}

/// A mark for each sigil to see, those seen lit.
fn mosaic(a: &Achievement) -> Option<Div> {
    let counts = a.set == AchievementSet::Sigils || (a.set == AchievementSet::Discoveries && a.id.ends_with("sigils"));
    let (have, need) = (a.have as usize, a.need as usize);
    const COLS: usize = 29;
    const STEP: f32 = 10.0;
    counts.then(|| {
        div().w_full().flex_none().h(px(need.div_ceil(COLS) as f32 * STEP)).child(
            canvas(
                |_, _, _| {},
                move |b, _, window, _| {
                    for i in 0..need {
                        let at = point(b.origin.x + px((i % COLS) as f32 * STEP), b.origin.y + px((i / COLS) as f32 * STEP));
                        window.paint_quad(fill(Bounds::new(at, size(px(7.0), px(7.0))), if i < have { theme::cy() } else { theme::ca(0xaaebf5, 0.12) }));
                    }
                },
            )
            .size_full(),
        )
    })
}

/// Who it unlocks, one under another, or that it unlocks no one: as high as
/// for one.
fn reward(v: View, who: Vec<&CharacterDef>) -> Div {
    const H: f32 = 76.0;
    if who.is_empty() {
        let none = h_flex().w_full().h(px(H)).items_center().justify_center().border_1().border_dashed().border_color(theme::cya(0.18)).text_size(px(13.0)).text_color(faint()).child("Unlocks nothing");
        return under("Reward", none);
    }
    under("Reward", v_flex().w_full().gap(px(8.0)).children(who.into_iter().map(|c| rewarded(v, c, H))))
}

fn rewarded(v: View, c: &CharacterDef, h: f32) -> Div {
    let (open, spirit) = (c.unlocked(v.profile), c.spirit.is_some());
    let picture = div().relative().flex_none().size(px(58.0)).overflow_hidden().border_1().border_color(theme::cya(0.35)).child(backdrop(v.dirs)).child(if spirit {
        div().absolute().inset_0().child(portrait(v.dirs, c, 56.0, 56.0, !open)).into_any_element()
    } else {
        duelist(v.dirs, c, 56.0, !open, true).into_any_element()
    });
    let kind = format!("{} {}", if open { "Unlocked" } else { "Unlocks" }, if spirit { "Spirit" } else { "duelist" });
    h_flex()
        .w_full()
        .h(px(h))
        .p(px(8.0))
        .gap(px(12.0))
        .items_center()
        .border_1()
        .border_color(theme::cya(0.22))
        .bg(theme::ca(0x020a10, 0.5))
        .child(picture)
        .child(
            v_flex()
                .flex_1()
                .min_w_0()
                .gap(px(2.0))
                .child(div().font_family(theme::DISPLAY).text_color(theme::muted()).child(cy::spaced(&kind.to_uppercase(), 10.0, 0.12)))
                .child(div().font_family(theme::BODY).font_weight(FontWeight::BOLD).text_size(px(16.0)).text_color(if open { gold() } else { theme::fg() }).child(if open { c.name.clone() } else { "???".into() })),
        )
        .child(cy::ico(if open { "check" } else { "lock" }, 22.0).text_color(if open { gold() } else { faint() }))
}
