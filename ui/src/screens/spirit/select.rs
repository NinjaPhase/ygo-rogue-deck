//! A new run: choose a Duel Spirit. Laid out as Rogue Mode's Choose a
//! duelist (`rogue::character`), with the Spirit's focus, passive and starting
//! sigil in place of a relic and Challenge levels. Those not in the game yet
//! (`soon.json`) aren't shown.

use duel_core::CardDb;
use duel_core::rogue::{CharacterDef, Profile};

use super::*;
use crate::paths::card_path;
use crate::screens::rogue::actions::{choose_character, focus_duelist};
use crate::screens::rogue::character::{START_RUN, tile_key};
use crate::widgets::card_detail::card_image;
use crate::widgets::cy::Btn;
use crate::widgets::tilted::tilted_pack;

const GAP: f32 = 8.0;
const GRID_W: f32 = 384.0;
const GRID_H: f32 = 480.0;
const PACK_W: f32 = 56.0;
const PACK_H: f32 = 102.0;

/// A tile's size where the grid holds `n`: 3 lines of 3, 4 of 4, 5 of 5...
fn tile_size(n: usize) -> (f32, f32) {
    let side = (3..).find(|s| s * s >= n).unwrap_or(3) as f32;
    (GRID_W / side - GAP, GRID_H / side - GAP)
}

pub(crate) fn select_screen(state: &RogueState, profile: &Profile, db: &CardDb, data: &RogueData, dirs: &Paths, cx: &mut Context<AppView>) -> Div {
    let all = &data.characters;
    let pick = state.duelist.min(all.len().saturating_sub(1));
    let Some(who) = all.get(pick) else { return div() };
    let open = all.iter().filter(|c| c.open(profile)).count();
    let known = all.iter().filter(|c| c.playable()).count();
    let locked = known - open;
    let counts = [Some(format!("New run \u{b7} {open} of {known} ready")), (locked > 0).then(|| format!("{locked} locked"))];
    let header = h_flex()
        .w_full()
        .items_end()
        .gap_4()
        .child(cy::title("Choose a Spirit", 38.0))
        .child(div().pb_1().child(cy::kicker(counts.into_iter().flatten().collect::<Vec<_>>().join(" \u{b7} "))))
        .child(div().flex_1())
        .child(nav::button(Target::new("duelist-back"), Btn::new("duelist-back").icon("arrow_back").label("Back").small(), false, cx, |this, _, cx| {
            let _ = this.write_save();
            this.show_slots(duel_core::Mode::Spirit, cx);
        }));
    let size = tile_size(known);
    let tiles: Vec<_> = all.iter().enumerate().filter(|(_, c)| c.playable()).map(|(i, c)| tile(i, c, size, c.open(profile), i == pick, dirs, cx)).collect();
    let ready = who.open(profile);
    let status = if ready {
        h_flex().gap_1().items_center().text_color(rgb(theme::LIME)).child(cy::ico("check", 14.0)).child(cy::spaced("READY", 11.0, 0.14))
    } else {
        h_flex().gap_1().items_center().text_color(theme::muted()).child(cy::ico("lock", 14.0)).child(cy::spaced("LOCKED", 11.0, 0.14))
    };
    let name_bar = h_flex()
        .w_full()
        .h(px(42.0))
        .px_4()
        .items_center()
        .justify_between()
        .gap_3()
        .border_l_2()
        .border_color(theme::cy())
        .bg(theme::cya(0.07))
        .child(cy::bold(if who.name.len() > 20 { 13.0 } else { 17.0 }).child(who.name.to_uppercase()))
        .child(status);
    let left = v_flex()
        .flex_none()
        .w(px(GRID_W))
        .gap_3()
        .child(h_flex().h(px(GRID_H)).content_start().flex_wrap().gap(px(GAP)).p(px(3.0)).children(tiles))
        .child(name_bar);
    let id = who.id.clone();
    let start = nav::button(Target::new(START_RUN).primary_if(ready), Btn::new("start-run-btn").label("Start run").icon("flag").primary(), !ready, cx, move |this, window, cx| {
        choose_character(this, &id, window, cx)
    });
    v_flex()
        .flex_1()
        .min_h_0()
        .w_full()
        .px(px(40.0))
        .pt(px(28.0))
        .gap_5()
        .child(header)
        .child(h_flex().w_full().gap_6().items_start().child(left).child(kit(who, ready, db, data, dirs)))
        .child(h_flex().w_full().justify_end().child(start))
}

fn tile(i: usize, c: &CharacterDef, (w, h): (f32, f32), open: bool, picked: bool, dirs: &Paths, cx: &mut Context<AppView>) -> Stateful<Div> {
    let el = div()
        .id(tile_key(i))
        .relative()
        .flex_none()
        .w(px(w))
        .h(px(h))
        .overflow_hidden()
        .border_1()
        .border_color(if picked { theme::cy() } else { theme::cya(0.22) })
        .bg(theme::cya(0.05))
        .cursor_pointer()
        // Locked: blacked out.
        .child(portrait(dirs, c, w - 2.0, h - 2.0, !open))
        .when(!open, |d| d.child(div().absolute().right(px(6.0)).bottom(px(6.0)).text_color(theme::cy()).child(cy::ico("lock", 20.0))));
    let target = Target::new(tile_key(i)).group("duelists").primary_if(picked).on_focus(move |this, _, _| focus_duelist(this, i));
    nav::tile(
        target,
        el,
        cx,
        Some(Box::new(move |this, _, _| {
            focus_duelist(this, i);
            if open {
                this.pending_focus = Some(ElementId::from(START_RUN));
            }
        })),
    )
}

/// The Spirit's focus, passive, starting packs and staples, and at the right
/// its picture and starting sigil.
fn kit(who: &CharacterDef, ready: bool, db: &CardDb, data: &RogueData, dirs: &Paths) -> Div {
    let panel = cy::panel(h_flex()).flex_1().min_w_0().h(px(GRID_H + 54.0)).items_start().gap_5();
    let Some(spirit) = &who.spirit else { return panel };
    let Some(l) = who.loadouts.first().filter(|_| ready) else {
        return panel.items_center().justify_center().child(
            v_flex()
                .items_center()
                .gap_2()
                .child(portrait(dirs, who, 300.0, 300.0, true))
                .child(cy::bold(20.0).mt_2().child("LOCKED"))
                .child(div().text_color(theme::muted()).child(format!("Focus: {}", spirit.focus)))
                .children(who.how_to_unlock().map(|u| div().text_size(px(15.0)).text_color(theme::c(0xffb0bf)).child(u))),
        );
    };
    // A long passive leaves less room: smaller text, packs and cards.
    let passive = data.sigil(&spirit.passive).map(|p| p.text()).unwrap_or_default();
    let long = passive.len() > 260;
    let longest = passive.len() > 500;
    let by = if long { 0.72 } else { 1.0 };
    let body = |t: String| div().w_full().p(px(10.0)).border_1().border_color(theme::cya(0.25)).bg(theme::ca(0x020a10, 0.5)).text_size(px(if longest { 12.0 } else if long { 12.5 } else { 13.5 })).line_height(px(if longest { 15.0 } else if long { 16.0 } else { 18.0 })).child(t);
    let sets: Vec<_> = l.packs.iter().map(|code| (code.clone(), db.set(code))).collect();
    let mid = (sets.len() as f32 - 1.0) / 2.0;
    let fan = div().relative().flex_none().w(px(190.0 * by)).h(px(114.0 * by)).children(sets.iter().enumerate().filter_map(|(k, (_, s))| Some((k, (*s)?))).flat_map(|(k, s)| {
        tilted_pack(&dirs.packs, s, (k as f32 * 36.0 + 18.0) * by, 5.0 * by, PACK_W * by, PACK_H * by, (k as f32 - mid) * 7.0, (0.5, 0.9))
    }));
    let names = v_flex().gap(px(5.0)).children(sets.iter().enumerate().map(|(k, (code, s))| {
        h_flex()
            .gap_2()
            .items_center()
            .child(div().w(px(16.0)).flex().justify_end().font_family(theme::DISPLAY).text_size(px(11.0)).text_color(theme::cy()).child(format!("{}.", k + 1)))
            .child(div().text_size(px(13.0)).line_height(px(17.0)).child(s.map_or(code.clone(), |s| s.name.clone())))
    }));
    let staples = h_flex().gap(px(10.0)).children(l.staples.iter().map(|id| div().flex_none().border_1().border_color(theme::cya(0.25)).child(card_image(card_path(&dirs.img, *id), if long { 46.0 } else { 58.0 }))));
    let part = |icon: &str, name: &str| v_flex().w_full().gap(px(7.0)).child(cy::section_head(icon, name));
    let left = v_flex()
        .flex_1()
        .min_w_0()
        .gap(px(if longest { 5.0 } else if passive.len() > 200 { 7.0 } else { 14.0 }))
        .child(
            v_flex().gap(px(6.0)).child(cy::title(&who.name, 26.0)).map(|d| {
                let (head, focus) = (cy::section_head("target", "Focus"), div().text_size(px(14.0)).child(spirit.focus.clone()));
                // Beside its heading, to leave a very long passive the room.
                if longest { d.child(h_flex().gap(px(16.0)).items_center().child(head).child(focus)) } else { d.child(head).child(focus) }
            }),
        )
        .child(part("auto_awesome", "Passive").child(body(passive)))
        .child(part("layers", "Starting packs").child(h_flex().gap(px(20.0)).items_center().child(fan).child(names)))
        .child(part("style", "Staple cards").child(staples));
    let relic = data.sigil(&l.relic).map(|s| {
        part("diamond", "Starting sigil").child(
            h_flex().w_full().gap(px(10.0)).items_start().child(sigil_icon(&dirs.sigils, s, 44.0)).child(
                v_flex()
                    .flex_1()
                    .min_w_0()
                    .child(div().font_family(theme::BODY).font_weight(FontWeight::BOLD).text_size(px(14.5)).line_height(px(20.0)).text_color(theme::cy()).child(s.name.clone()))
                    .child(div().text_size(px(13.0)).line_height(px(17.0)).child(s.text())),
            ),
        )
    });
    let right = v_flex()
        .flex_none()
        .w(px(268.0))
        .h_full()
        .pl(px(20.0))
        .gap(px(14.0))
        .border_l_1()
        .border_color(theme::cya(0.2))
        .child(portrait(dirs, who, 246.0, 290.0, false))
        .children(relic);
    panel.child(left).child(right)
}

#[cfg(test)]
mod tests {
    use super::{GAP, GRID_H, GRID_W, tile_size};

    /// Every Spirit's tile is inside the grid, not over the name below it.
    #[test]
    fn the_tiles_fit_the_grid() {
        for n in 1..=40 {
            let (w, h) = tile_size(n);
            let cols = ((GRID_W - 6.0 + GAP) / (w + GAP)).floor() as usize;
            assert!(n.div_ceil(cols) as f32 * (h + GAP) <= GRID_H + 0.1, "{n}");
        }
        assert_eq!((tile_size(9), tile_size(10)), ((120.0, 152.0), (88.0, 112.0)));
    }
}
