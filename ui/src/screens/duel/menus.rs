//! The duel's menus: a card's commands, the Menu button (the pause menu),
//! and the surrender question.

use gpui_kit::*;
use crate::scale::px;
use gpui_kit::base::v_flex;

use std::path::Path;

use crate::app::AppView;
use duel_core::Location;

use crate::battle::Battle;
use crate::gamepad::PadButton;
use crate::scene::{Renderer, hud};
use crate::screens::settings::PausePane;
use crate::widgets::cy::Btn;
use crate::widgets::nav::{self, PadNav, Target};
use super::scene::card_key;

/// The command menu's rows: their width, and the gap between them.
const MENU_W: f32 = 300.0;
const MENU_ROW: f32 = 44.0;
const MENU_GAP: f32 = 8.0;

/// A command's icon, from its label.
fn command_icon(label: &str) -> Option<&'static str> {
    let l = label.to_lowercase();
    Some(if l.contains("special") {
        "auto_awesome"
    } else if l.contains("summon") {
        "north_east"
    } else if l.starts_with("set") {
        "layers"
    } else if l.contains("activate") {
        "bolt"
    } else if l.contains("attack") && !l.starts_with("to ") {
        "swords"
    } else if l.starts_with("to ") {
        "sync"
    } else if l.contains("surrender") {
        "flag"
    } else if l.starts_with("ride") {
        "group"
    } else if l == "relic" || l == "sigil" {
        "auto_awesome"
    } else if l == "check" {
        "visibility"
    } else {
        return None;
    })
}

/// A row's controller glyph, pushed to its right end.
fn row_glyph(glyph: AnyElement) -> Div {
    div().flex_1().flex().justify_end().child(glyph)
}

/// The gap between a card and its menu.
const MENU_MARGIN: f32 = 12.0;

/// Where a menu `size` big (w, h) goes next to the card at screen box
/// `card` (x0 y0 x1 y1) in a window `win` big: above a hand card, centred
/// on it; right of a field card, level with its top, on its left side when
/// there is no room. Always on screen (`hud::EDGE` from the sides, and
/// above the controls ribbon). Returns the top left.
fn menu_origin(card: [f32; 4], in_hand: bool, size: (f32, f32), win: (f32, f32)) -> (f32, f32) {
    let (mw, mh) = size;
    let (w, h) = win;
    let (min_x, max_x) = (hud::EDGE, (w - hud::EDGE - mw).max(hud::EDGE));
    let (min_y, max_y) = (hud::EDGE, (h - nav::RIBBON_H - hud::EDGE - mh).max(hud::EDGE));
    let (left, top) = if in_hand {
        ((card[0] + card[2]) / 2.0 - mw / 2.0, card[1] - MENU_MARGIN - mh)
    } else {
        let right = card[2] + MENU_MARGIN;
        let left = if right <= max_x { right } else { card[0] - MENU_MARGIN - mw };
        (left, card[1])
    };
    (left.clamp(min_x, max_x), top.clamp(min_y, max_y))
}

/// The command menu: big rows next to the card it was opened for (`w` x
/// `h`: the window), the last row Cancel. A runs the highlighted row, B
/// cancels: B's glyph shows on Cancel.
pub(super) fn command_menu(b: &Battle, w: f32, h: f32, glyphs: &Path, cx: &mut Context<AppView>) -> Option<Div> {
    b.menu.as_ref().map(|m| {
        let rows = m.items.len() + 1;
        let tall = rows as f32 * MENU_ROW + (rows - 1) as f32 * MENU_GAP;
        let in_hand = m.at.loc == Location::Hand;
        let (left, top) = match Renderer::card_rect(w, h, &b.duel, m.at, in_hand.then_some(m.at)) {
            Some(card) => menu_origin(card, in_hand, (MENU_W, tall), (w, h)),
            // The card is nowhere to be seen: where the hand ends.
            None => {
                let (_, hand_top) = Renderer::project(w, h, 6.5, 3.45);
                ((w - hud::EDGE - 24.0 - MENU_W).max(0.0), (hand_top - 10.0 - tall).max(hud::EDGE))
            }
        };
        let glyph_b = nav::glyph(glyphs, cx.global::<PadNav>(), PadButton::B);
        v_flex()
            .absolute()
            .left(px(left))
            .top(px(top))
            .w(px(MENU_W))
            .gap(px(MENU_GAP))
            .occlude()
            .children(m.items.iter().enumerate().map(|(i, item)| {
                let mut btn = Btn::new(("cmd", i)).w_full().label(item.label.clone());
                if let Some(icon) = command_icon(&item.label) {
                    btn = btn.icon(icon);
                }
                // Room for a glyph, so every label sits at the left.
                btn = btn.child(div().flex_1());
                nav::button(
                    Target::new(("cmd", i)).layer(1).primary_if(i == 0),
                    btn,
                    false,
                    cx,
                    move |this, _, cx| {
                        let first = this.battle_mut().and_then(|b| {
                            b.choose_menu(i);
                            b.first_option()
                        });
                        // Attack / equip: straight to the first target.
                        if let Some(r) = first
                            && cx.global::<PadNav>().gamepad()
                        {
                            this.pending_focus = Some(card_key(r));
                        }
                    },
                )
                .w_full()
            }))
            .child(
                nav::button(
                    Target::new("cmd-cancel").layer(1),
                    Btn::new("cmd-cancel").w_full().icon("close").label("Cancel").child(row_glyph(glyph_b)),
                    false,
                    cx,
                    |this, _, _| {
                        if let Some(b) = this.battle_mut() {
                            b.cancel();
                        }
                    },
                )
                .w_full(),
            )
    })
}

/// The pause menu's button, for the mouse (Select / Escape on a controller
/// or keyboard).
pub(super) fn menu_button(bottom: f32, cx: &mut Context<AppView>) -> Div {
    div().absolute().right_3().bottom(px(bottom)).occlude().child(nav::button(
        Target::new("pause-open"),
        Btn::new("pause-open").icon("pause").label("Menu").small(),
        false,
        cx,
        |this, _, cx| this.set_pause(Some(PausePane::Menu), cx),
    ))
}

/// The sigils that can be used now, over the pause menu's button (RB on a
/// controller); nothing while there are none.
pub(super) fn sigils_button(b: &Battle, bottom: f32, glyphs: &Path, cx: &mut Context<AppView>) -> Option<Div> {
    b.usable_sigils()?;
    let glyph = nav::glyph(glyphs, cx.global::<PadNav>(), PadButton::Rb);
    Some(div().absolute().right_3().bottom(px(bottom + 48.0)).occlude().child(nav::button(
        Target::new("sigils-open"),
        Btn::new("sigils-open").icon("auto_awesome").label(b.called().titles).small().child(glyph),
        false,
        cx,
        |this, _, _| {
            if let Some(b) = this.battle_mut() {
                b.open_sigils();
            }
        },
    )))
}

/// "Surrender?", once asked.
pub(super) fn surrender_modal(b: &Battle, cx: &mut Context<AppView>) -> Option<Div> {
    b.confirm_surrender.then(|| {
        nav::modal(
            "Surrender?",
            "You will lose this duel.",
            vec![
                nav::menu_item(Target::new("surrender-yes").layer(2), "Surrender", false, cx, |this, _, _| {
                    if let Some(b) = this.battle_mut() {
                        b.surrender();
                    }
                }),
                nav::menu_item(Target::new("surrender-no").layer(2).priority(2), "Cancel", false, cx, |this, _, _| {
                    if let Some(b) = this.battle_mut() {
                        b.confirm_surrender = false;
                    }
                }),
            ],
        )
    })
}

#[cfg(test)]
mod tests {
    // Not `super::*`: gpui's `test` macro would shadow the built-in one.
    use super::{MENU_W, menu_origin};
    use crate::scene::hud;
    use crate::widgets::nav;

    const WIN: (f32, f32) = (1280.0, 800.0);
    const SIZE: (f32, f32) = (MENU_W, 140.0);

    fn on_screen(o: (f32, f32)) -> bool {
        o.0 >= hud::EDGE
            && o.1 >= hud::EDGE
            && o.0 + SIZE.0 <= WIN.0 - hud::EDGE
            && o.1 + SIZE.1 <= WIN.1 - nav::RIBBON_H - hud::EDGE
    }

    #[test]
    fn a_hand_card_opens_its_menu_above_it_centred() {
        let card = [600.0, 640.0, 680.0, 740.0];
        let (x, y) = menu_origin(card, true, SIZE, WIN);
        assert_eq!(x + SIZE.0 / 2.0, 640.0);
        assert!(y + SIZE.1 <= card[1], "does not cover the card");
        assert!(on_screen((x, y)));
    }

    #[test]
    fn the_end_of_the_hand_keeps_the_menu_on_screen() {
        let card = [1180.0, 640.0, 1260.0, 740.0];
        let o = menu_origin(card, true, SIZE, WIN);
        assert!(on_screen(o));
        let first = menu_origin([20.0, 640.0, 100.0, 740.0], true, SIZE, WIN);
        assert!(on_screen(first));
    }

    #[test]
    fn a_field_card_opens_its_menu_on_its_right_then_its_left() {
        let card = [400.0, 300.0, 480.0, 400.0];
        let (x, y) = menu_origin(card, false, SIZE, WIN);
        assert!(x >= card[2], "right of the card");
        assert_eq!(y, card[1], "level with its top");
        let far = [1100.0, 300.0, 1180.0, 400.0];
        let (x, _) = menu_origin(far, false, SIZE, WIN);
        assert!(x + SIZE.0 <= far[0], "no room on the right: left of the card");
        assert!(on_screen(menu_origin(far, false, SIZE, WIN)));
    }

    #[test]
    fn a_tall_menu_low_on_the_field_is_pulled_up() {
        let card = [400.0, 700.0, 480.0, 790.0];
        assert!(on_screen(menu_origin(card, false, SIZE, WIN)));
        // Smaller than the window by a lot: still clamped.
        assert!(on_screen(menu_origin([10.0, 5.0, 60.0, 50.0], false, SIZE, WIN)));
    }
}
