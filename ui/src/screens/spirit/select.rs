//! A new run: choose a Duel Spirit. Laid out as Rogue Mode's Choose a
//! duelist (`rogue::character`), with the Spirit's focus, passive, starting
//! sigil and own buffs in place of a relic and Challenge levels.

use duel_core::CardDb;
use duel_core::rogue::{CharacterDef, Profile, SigilKind};

use super::*;
use crate::paths::card_path;
use crate::screens::rogue::actions::{choose_character, focus_duelist};
use crate::screens::rogue::character::{START_RUN, tile_key};
use crate::widgets::card_detail::card_image;
use crate::widgets::cy::Btn;
use crate::widgets::tilted::tilted;
use crate::files::{Files, img};

const COLS: usize = 6;
const TILE_W: f32 = 56.0;
const TILE_H: f32 = 72.0;
const GAP: f32 = 8.0;
const GRID_H: f32 = 6.0 * (TILE_H + GAP);
const PACK_W: f32 = 56.0;
const PACK_H: f32 = 102.0;

pub(crate) fn select_screen(state: &RogueState, profile: &Profile, db: &CardDb, data: &RogueData, dirs: &Paths, cx: &mut Context<AppView>) -> Div {
    let all = &data.characters;
    let pick = state.duelist.min(all.len().saturating_sub(1));
    let Some(who) = all.get(pick) else { return div() };
    let open = all.iter().filter(|c| c.open(profile)).count();
    let soon = all.iter().filter(|c| !c.playable()).count();
    let locked = all.len() - open - soon;
    let counts = [Some(format!("New run \u{b7} {open} of {} ready", all.len())), (locked > 0).then(|| format!("{locked} locked")), (soon > 0).then(|| format!("{soon} coming soon"))];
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
    let tiles: Vec<_> = all.iter().enumerate().map(|(i, c)| tile(i, c, c.open(profile), i == pick, dirs, cx)).collect();
    let ready = who.open(profile);
    let status = if ready {
        h_flex().gap_1().items_center().text_color(rgb(theme::LIME)).child(cy::ico("check", 14.0)).child(cy::spaced("READY", 11.0, 0.14))
    } else {
        let (icon, says) = if who.playable() { ("lock", "LOCKED") } else { ("hourglass_top", "COMING SOON") };
        h_flex().gap_1().items_center().text_color(theme::muted()).child(cy::ico(icon, 14.0)).child(cy::spaced(says, 11.0, 0.14))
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
        .w(px(COLS as f32 * (TILE_W + GAP)))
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

fn tile(i: usize, c: &CharacterDef, open: bool, picked: bool, dirs: &Paths, cx: &mut Context<AppView>) -> Stateful<Div> {
    // In the game (locked: blacked out), or the card's art, faded.
    let known = c.playable();
    let path = c.spirit.as_ref().filter(|_| !known).map(|s| dirs.img.join(format!("{}.jpg", s.card))).filter(|p| p.file_on_disk());
    let el = div()
        .id(tile_key(i))
        .relative()
        .flex_none()
        .w(px(TILE_W))
        .h(px(TILE_H))
        .overflow_hidden()
        .border_1()
        .border_color(if picked { theme::cy() } else { theme::cya(0.22) })
        .bg(theme::cya(0.05))
        .cursor_pointer()
        .when(known, |d| d.child(portrait(dirs, c, TILE_W - 2.0, TILE_H - 2.0, !open)))
        .when(known && !open, |d| d.child(div().absolute().right(px(2.0)).bottom(px(2.0)).text_color(theme::cy()).child(cy::ico("lock", 14.0))))
        .children(path.map(|p| img(p).absolute().inset_0().size_full().object_fit(ObjectFit::Cover).grayscale(true).opacity(0.4)))
        .when(!known, |d| d.child(div().absolute().inset_0().flex().items_center().justify_center().text_color(theme::cya(0.7)).child(cy::ico("hourglass_top", 18.0))));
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
/// its picture, starting sigil and the buffs only it can be offered.
fn kit(who: &CharacterDef, ready: bool, db: &CardDb, data: &RogueData, dirs: &Paths) -> Div {
    let panel = cy::panel(h_flex()).flex_1().min_w_0().h(px(GRID_H + 54.0)).items_start().gap_5();
    let Some(spirit) = &who.spirit else { return panel };
    let Some(l) = who.loadouts.first().filter(|_| ready) else {
        return panel.items_center().justify_center().child(
            v_flex()
                .items_center()
                .gap_2()
                .child(if who.playable() { portrait(dirs, who, 300.0, 300.0, true) } else { art(dirs, spirit.card, 200.0, 200.0).opacity(0.45) })
                .child(cy::bold(20.0).mt_2().child(if who.playable() { "LOCKED" } else { "COMING SOON" }))
                .child(div().text_color(theme::muted()).child(format!("Focus: {}", spirit.focus))),
        );
    };
    let body = |t: String| div().w_full().p(px(10.0)).border_1().border_color(theme::cya(0.25)).bg(theme::ca(0x020a10, 0.5)).text_size(px(13.5)).line_height(px(18.0)).child(t);
    let sets: Vec<_> = l.packs.iter().map(|code| (code.clone(), db.set(code))).collect();
    let mid = (sets.len() as f32 - 1.0) / 2.0;
    let fan = div().relative().flex_none().w(px(190.0)).h(px(114.0)).children(sets.iter().enumerate().filter_map(|(k, (_, s))| {
        tilted(&dirs.packs.join(&(*s)?.pack_image), k as f32 * 36.0 + 18.0, 5.0, PACK_W, PACK_H, (k as f32 - mid) * 7.0, (0.5, 0.9))
    }));
    let names = v_flex().gap(px(5.0)).children(sets.iter().enumerate().map(|(k, (code, s))| {
        h_flex()
            .gap_2()
            .items_center()
            .child(div().w(px(16.0)).flex().justify_end().font_family(theme::DISPLAY).text_size(px(11.0)).text_color(theme::cy()).child(format!("{}.", k + 1)))
            .child(div().text_size(px(13.0)).line_height(px(17.0)).child(s.map_or(code.clone(), |s| s.name.clone())))
    }));
    let staples = h_flex().gap(px(10.0)).children(l.staples.iter().map(|id| div().flex_none().border_1().border_color(theme::cya(0.25)).child(card_image(card_path(&dirs.img, *id), 58.0))));
    let part = |icon: &str, name: &str| v_flex().w_full().gap(px(7.0)).child(cy::section_head(icon, name));
    let left = v_flex()
        .flex_1()
        .min_w_0()
        .gap(px(14.0))
        .child(
            v_flex().gap(px(6.0)).child(cy::title(&who.name, 26.0)).child(cy::section_head("target", "Focus")).child(div().text_size(px(14.0)).child(spirit.focus.clone())),
        )
        .child(part("auto_awesome", "Passive").child(body(data.sigil(&spirit.passive).map(|p| p.text()).unwrap_or_default())))
        .child(part("layers", "Starting packs").child(h_flex().gap(px(20.0)).items_center().child(fan).child(names)))
        .child(part("style", "Staple cards").child(staples));
    let own: Vec<_> = data.sigils.iter().filter(|b| b.kind == SigilKind::Buff && b.spirit.as_deref() == Some(who.id.as_str())).collect();
    // As tall as what is under it leaves room for.
    let tall = if own.is_empty() { 290.0 } else { 120.0 };
    let row = |mark: AnyElement, name: &str, color: Hsla, text: String| {
        h_flex().w_full().gap(px(10.0)).items_start().child(mark).child(
            v_flex()
                .flex_1()
                .min_w_0()
                .child(div().font_family(theme::BODY).font_weight(FontWeight::BOLD).text_size(px(14.5)).line_height(px(20.0)).text_color(color).child(name.to_string()))
                .child(div().text_size(px(13.0)).line_height(px(17.0)).child(text)),
        )
    };
    let relic = data.sigil(&l.relic).map(|s| part("diamond", "Starting sigil").child(row(sigil_icon(&dirs.sigils, s, 44.0).into_any_element(), &s.name, theme::cy(), s.text())));
    let right = v_flex()
        .flex_none()
        .w(px(268.0))
        .h_full()
        .pl(px(20.0))
        .gap(px(14.0))
        .border_l_1()
        .border_color(theme::cya(0.2))
        .child(portrait(dirs, who, 246.0, tall, false))
        .children(relic)
        .when(!own.is_empty(), |d| {
            d.child(cy::section_head("flare", "Own buffs"))
                .child(div().text_size(px(12.5)).text_color(theme::muted()).child("After each Shadow Duel you choose 1 of 3 buffs. 2 of them are from these."))
                .children(own.iter().map(|b| row(mark(b, true, 24.0).into_any_element(), &b.name, color_of(b), b.text())))
        });
    panel.child(left).child(right)
}
