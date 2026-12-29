//! The question over the title, the first time: may the player's duels be
//! sent? Nothing is until they say so (`duel_core::log::Telemetry::asks`).
//!
//! Its two answers look alike, neither is a way out by accident (B does
//! nothing), and what is sent is told in the open.

use gpui_kit::base::{h_flex, v_flex};
use gpui_kit::*;

use crate::app::AppView;
use crate::scale::px;
use crate::theme;
use crate::widgets::cy;
use crate::widgets::nav::{self, MENU_W, Target};

const W: f32 = 2.0 * MENU_W + 88.0;
const H: f32 = 550.0;

/// What the logs are for: an icon, what they do, and how.
const WHY: [(&str, &str, &str); 4] = [
    ("style", "Fix cards", "that don't work as they should"),
    ("target", "Make the AI smarter", "by seeing where it plays badly"),
    ("tune", "Balance runs", "by finding unfair losses, and relics or sigils too strong or weak"),
    ("timer", "Find slowdowns", "so Duels run smoothly"),
];

const INTRO: &str = "Your Duels make a real difference. This is a small project, and real Duels are how we:";

const WHAT: &str = "The Decks, every play, the result and the timings of your Duels and runs. \
    They are sent under a random player id, not your name.";

pub(crate) fn popup(cx: &mut Context<AppView>) -> Div {
    let line = |text: &'static str| div().w_full().text_size(px(15.0)).line_height(px(21.0)).child(text);
    let why = WHY.map(|(icon, lead, how)| {
        h_flex()
            .h(px(36.0))
            .gap_3()
            .items_center()
            .child(div().w(px(26.0)).flex_none().text_color(theme::cy()).child(cy::ico(icon, 24.0)))
            .child(cy::bold(15.0).flex_none().text_color(theme::fg()).child(lead))
            .child(div().text_size(px(15.0)).text_color(theme::muted()).whitespace_nowrap().child(how))
    });
    let answer = |key: &'static str, label: &'static str, yes: bool, cx: &mut Context<AppView>| {
        nav::menu_item(Target::new(key).layer(1), label, false, cx, move |this, _, cx| {
            this.set_send_logs(yes);
            cx.notify();
        })
    };
    let (share, keep) = (answer("consent-yes", "Share my Duels", true, cx), answer("consent-no", "Don't share", false, cx));
    div().absolute().inset_0().bg(theme::dimmer()).occlude().flex().items_center().justify_center().child(
        v_flex()
            .relative()
            .w(px(W))
            .h(px(H))
            .p_8()
            .gap_3()
            .text_color(theme::fg())
            .child(cy::plate(cy::CUT, cy::Paint::panel()))
            .child(cy::kicker("Before you play"))
            .child(cy::title("Help us make the game better", 26.0))
            .child(line(INTRO))
            .child(v_flex().children(why))
            .child(cy::rule())
            .child(cy::label("What we get"))
            .child(line(WHAT))
            .child(line("You can change this any time in Settings, under Duel Logs.").text_color(theme::muted()))
            .child(div().flex_1())
            .child(h_flex().w_full().justify_between().child(share).child(keep)),
    )
}
