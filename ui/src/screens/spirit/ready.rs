//! Between Duels: the menu, the Link circuit and the whole build by name.

use duel_core::CardDb;

use super::circuit::{H, W, circuit};
use super::side::{info, sidebar};
use super::*;
use crate::screens::rogue::actions::{enter_shop, press_duel};
use crate::widgets::cy::Kind;

const MENU_W: f32 = 236.0;
/// The circuit's left edge, and the sidebar's.
pub(super) const MID_X: f32 = 250.0;
pub(super) const SIDE_X: f32 = 824.0;
pub(super) const TOP: f32 = 20.0;
const INFO_Y: f32 = 494.0;
/// To just over a Shadow Duel round's warning strip.
const INFO_H: f32 = 178.0;

/// The circuit over the info box, and the sidebar with `foot` under it.
pub(super) fn middle_and_side(state: &RogueState, run: &RogueRun, build: &Build, dirs: &Paths, foot: Option<Div>, cx: &mut Context<AppView>) -> [Div; 3] {
    let at = |x: f32, y: f32| div().absolute().left(px(x)).top(px(y));
    [
        at(MID_X, 6.0).w(px(W)).h(px(H)).child(circuit(state, run, build, dirs)),
        at(MID_X, INFO_Y).w(px(W)).h(px(INFO_H)).child(cy::panel(div()).size_full().py(px(11.0)).child(info(state, run, build, dirs))),
        at(SIDE_X, TOP).w(px(STAGE_W - SIDE_X)).h(px(INFO_Y + INFO_H - TOP)).child(cy::panel(v_flex()).size_full().gap(px(10.0)).child(sidebar(state, build, dirs, cx)).children(foot)),
    ]
}

/// A menu entry: an icon, a name and a line under it.
#[allow(clippy::too_many_arguments)]
fn entry(
    target: Target,
    kind: Kind,
    h: f32,
    icon: &'static str,
    name: &str,
    sub: Option<String>,
    disabled: bool,
    cx: &mut Context<AppView>,
    on: impl Fn(&mut AppView, &mut Window, &mut Context<AppView>) + 'static,
    key: &ElementId,
) -> Stateful<Div> {
    let nav = cx.global::<PadNav>();
    let lit = if nav.gamepad() && !disabled && h <= 80.0 { nav.hot_t(key) } else { 0.0 };
    let dark = theme::c(theme::ON_LIT);
    let big = kind == Kind::Primary;
    let content = h_flex()
        .size_full()
        .px(px(14.0))
        .gap(px(12.0))
        .items_center()
        .child(cy::ico(icon, 22.0).text_color(theme::mix(theme::cy(), dark, lit)))
        .child(
            v_flex()
                .min_w_0()
                .child(cy::bold(if big { 21.0 } else { 15.0 }).line_height(px(if big { 25.0 } else { 18.0 })).child(name.to_uppercase()))
                .children(sub.map(|s| div().text_size(px(12.0)).line_height(px(15.0)).text_color(theme::mix(theme::muted(), dark.opacity(0.75), lit)).child(s))),
        );
    // On the menu the Duel Spirit is what is described.
    let target = target.focus_on_hover().on_focus(|this, _, _| look_at_spirit(this));
    nav::item_kind(target, kind, MENU_W, h, content, disabled, cx, on)
}

pub(crate) fn spirit_ready_screen(state: &RogueState, save: &SaveData, db: &CardDb, data: &RogueData, dirs: &Paths, cx: &mut Context<AppView>) -> Div {
    let Some(run) = &save.rogue else { return div() };
    let build = Build::of(&state.spirit, run, data);
    let round = data.round(run.round);
    let problem = save.deck_problem_short(db);
    let duel = problem.clone().unwrap_or_else(|| {
        let lp = run.enemy_lp(data);
        if round.shadow { format!("Shadow Duel \u{b7} {lp} LP") } else { format!("Round {} \u{b7} {lp} LP", run.round + 1) }
    });
    let shop = save.shop_offer().is_some();
    let spares = run.spares().len();
    let empty = run.slots(data).saturating_sub(run.sigils.len());
    let loadout = match (spares, empty) {
        (0, 0) => "No spares".to_string(),
        (0, 1) => "1 empty slot".into(),
        (0, n) => format!("{n} empty slots"),
        (1, _) => "1 spare".into(),
        (n, _) => format!("{n} spares"),
    };
    let ids = ["rogue-duel", "rogue-shop", "spirit-loadout", "rogue-trunk", "rogue-quit"].map(ElementId::from);
    let menu = v_flex()
        .absolute()
        .left_0()
        .top(px(TOP))
        .w(px(MENU_W))
        .gap(px(10.0))
        .child(entry(Target::new(ids[0].clone()).primary(), Kind::Primary, 80.0, "swords", "Duel", Some(duel), problem.is_some(), cx, |this, _, cx| press_duel(this, cx), &ids[0]))
        .child(entry(
            Target::new(ids[1].clone()),
            Kind::Normal,
            58.0,
            "storefront",
            "Shop",
            Some(if shop { "Cards, packs, sigils" } else { "Opens after your first win" }.into()),
            !shop,
            cx,
            |this, _, cx| {
                enter_shop(this);
                cx.notify();
            },
            &ids[1],
        ))
        .child(entry(Target::new(ids[2].clone()), Kind::Normal, 58.0, "auto_awesome", "Loadout", Some(loadout), false, cx, |this, _, _| open_loadout(this, None), &ids[2]))
        .child(entry(
            Target::new(ids[3].clone()).priority(if problem.is_some() { 2 } else { 0 }),
            Kind::Normal,
            58.0,
            "inventory_2",
            "Trunk",
            Some(format!("{} in Deck", save.deck.len())),
            false,
            cx,
            |this, _, cx| this.show_trunk(cx),
            &ids[3],
        ))
        .child(entry(Target::new(ids[4].clone()), Kind::Normal, 46.0, "logout", "Save & Quit", None, false, cx, |this, _, cx| this.save_and_quit(cx), &ids[4]));
    centred(stage().child(menu).children(middle_and_side(state, run, &build, dirs, None, cx)))
}
