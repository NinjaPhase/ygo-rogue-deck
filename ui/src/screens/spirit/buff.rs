//! After a won Shadow Duel: 1 of 3 buffs for the Duel Spirit, kept for the
//! rest of the run (Y rerolls them once).

use super::*;
use crate::widgets::cy::Btn;
use crate::widgets::hex_art::{hex_art, hex_fill};

const CARD_W: f32 = 288.0;
const CARD_H: f32 = 372.0;

pub(crate) fn buff_screen(state: &RogueState, run: &RogueRun, data: &RogueData, dirs: &Paths, cx: &mut Context<AppView>) -> Div {
    let (Some(offer), Some((who, spirit))) = (run.buff_offer(), run.duel_spirit(data)) else { return div() };
    let own = theme::c(OWN);
    let held: Vec<_> = run.buffs(data).collect();
    let left = v_flex()
        .absolute()
        .left_0()
        .top(px(30.0))
        .w(px(256.0))
        .items_center()
        .gap(px(10.0))
        .child(
            div()
                .relative()
                .w(px(230.0))
                .h(px(236.0))
                .flex()
                .items_center()
                .justify_center()
                .child(hex_fill(own, 0.0))
                .children(hex_art(&dirs.img.join(format!("{}.jpg", spirit.card)), 222.0, 228.0)),
        )
        .child(div().font_family(theme::BODY).font_weight(FontWeight::BOLD).text_size(px(18.0)).child(who.name.clone()))
        .child(
            v_flex()
                .w_full()
                .mt(px(8.0))
                .gap(px(7.0))
                .child(cy::section_head("auto_awesome", "Buffs so far"))
                .when(held.is_empty(), |d| d.child(div().text_sm().text_color(theme::muted()).child("None yet")))
                .children(held.iter().map(|b| {
                    h_flex().w_full().gap(px(8.0)).items_start().child(mark(b, true, 20.0)).child(
                        v_flex()
                            .flex_1()
                            .min_w_0()
                            .child(div().font_family(theme::BODY).font_weight(FontWeight::BOLD).text_size(px(14.0)).line_height(px(20.0)).text_color(color_of(b)).child(b.name.clone()))
                            .child(div().text_size(px(13.0)).line_height(px(17.0)).child(b.text())),
                    )
                })),
        );
    let focus = state.spirit.buff.min(offer.options.len().saturating_sub(1));
    let cards: Vec<_> = offer
        .options
        .iter()
        .filter_map(|id| data.sigil(id))
        .enumerate()
        .map(|(i, b)| {
            let c = color_of(b);
            let on = i == focus;
            let whose = b.spirit.as_deref().and_then(|s| data.character(s)).map_or("Any Spirit".to_string(), |c| c.name.clone());
            let content = v_flex()
                .size_full()
                .px(px(20.0))
                .pt(px(24.0))
                .pb(px(16.0))
                .items_center()
                .child(
                    div()
                        .relative()
                        .w(px(92.0))
                        .h(px(100.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(hex_fill(if on { c } else { theme::mix(theme::c(theme::DEEP), c, 0.2) }, 0.0))
                        .child(cy::ico(&b.glyph, 44.0).text_color(if on { theme::c(theme::DEEP) } else { c })),
                )
                .child(cy::bold(18.0).mt(px(18.0)).mb(px(12.0)).text_center().child(b.name.to_uppercase()))
                .child(div().w_full().text_center().text_size(px(15.0)).line_height(px(21.0)).child(b.text()))
                .child(div().flex_1())
                .child(div().text_size(px(12.5)).text_color(c).child(whose));
            let id = b.id.clone();
            nav::item(
                Target::new(("buff-pick", i))
                    .primary_if(on)
                    .on_focus(move |this, _, _| {
                        if let Some((state, _)) = this.rogue_mut() {
                            state.spirit.buff = i;
                        }
                    })
                    .focus_on_hover(),
                CARD_W,
                CARD_H,
                content,
                false,
                cx,
                move |this, _, _| choose_buff(this, &id),
            )
        })
        .collect();
    let rerolls = offer.rerolls_left;
    let key = div().size(px(18.0)).flex_none().child(nav::glyph(&dirs.glyphs, cx.global::<PadNav>(), PadButton::Y));
    let reroll = nav::button(
        Target::new("buff-reroll"),
        Btn::new("buff-reroll").icon("refresh").label("Reroll").child(h_flex().ml_2().gap_2().items_center().child(div().text_size(px(12.5)).child(format!("{rerolls} left"))).child(key)),
        rerolls == 0,
        cx,
        |this, _, _| reroll_buffs(this),
    );
    let slot = run.slots(data);
    let main = v_flex()
        .absolute()
        .left(px(304.0))
        .top(px(28.0))
        .w(px(STAGE_W - 304.0))
        .child(cy::kicker("Shadow Duel won"))
        .child(cy::title("Choose a buff", 38.0))
        .child(
            h_flex()
                .gap_2()
                .text_color(theme::muted())
                .child("Your Spirit keeps it for the rest of the run.")
                .child(div().font_weight(FontWeight::BOLD).text_color(theme::c(theme::LIME)).child(format!("Sigil slot {slot} opens too."))),
        )
        .child(h_flex().mt(px(20.0)).gap(px(24.0)).children(cards))
        .child(h_flex().mt(px(20.0)).justify_end().child(reroll));
    centred(stage().child(left).child(main))
}
