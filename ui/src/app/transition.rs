//! Screen changes: which screen is up, the Shadow Duel look and the page
//! wipe.

use std::time::Duration;

use duel_core::rogue;
use gpui_kit::*;

use crate::theme;
use crate::util::smoothstep;
use super::{AppView, Screen};

/// How long the page wipe takes.
pub(crate) const WIPE: f32 = 0.5;

/// The least time between two pop-in sounds.
pub(crate) const POP_GAP: Duration = Duration::from_millis(90);

/// The page wipe: five full-height strips in the lead colour that drop
/// away one after another, each with a bright leading edge. `t`: seconds
/// since the screen changed.
pub(crate) fn wipe(t: f32) -> Div {
    let w = 1.0 / 5.0;
    div().absolute().inset_0().children((0..5).map(|i| {
        let k = ((t - i as f32 * 0.045) / (WIPE - 0.18)).clamp(0.0, 1.0);
        let drop = smoothstep(k);
        div()
            .absolute()
            .left(relative(i as f32 * w))
            .w(relative(w + 0.002))
            .top(relative(drop))
            .h(relative(1.0))
            .bg(linear_gradient(
                180.0,
                linear_color_stop(theme::cya(0.95), 0.0),
                linear_color_stop(theme::ca(theme::DEEP, 0.98), 0.08),
            ))
    }))
}

impl AppView {
    /// What screen is up, for the page wipe: the screen, plus the Rogue
    /// run's stage and pane.
    pub(crate) fn screen_key(&self) -> String {
        let base = format!("{:?}", std::mem::discriminant(&self.screen));
        match &self.screen {
            Screen::Rogue(r) => {
                let stage = self.save.as_ref().and_then(|s| s.rogue.as_ref()).map(|run| format!("{:?}", std::mem::discriminant(&run.stage)));
                let spoils = self.save.as_ref().and_then(|s| s.rogue.as_ref()).is_some_and(crate::screens::rogue::spoils::pending);
                format!("{base}{stage:?}{}{}{}{spoils}", r.in_shop, r.guiding, r.spirit.loadout)
            }
            Screen::Slots { mode, .. } => format!("{base}{mode:?}"),
            Screen::Unlock(u) => format!("{base}{}", u.at),
            _ => base,
        }
    }

    /// Whether this screen is drawn in Shadow Duel red: a Rogue run's
    /// round screen, VS screen and duel when the round is a Shadow Duel.
    pub(crate) fn shadow_screen(&self) -> bool {
        let Some(run) = self.save.as_ref().and_then(|s| s.rogue.as_ref()) else {
            return self.scenario_shadow && matches!(self.screen, Screen::Battle(_));
        };
        let Ok(data) = &self.rogue_data() else { return false };
        let shadow = |round: u32| data.rounds.get(round as usize).is_some_and(|r| r.shadow);
        match &self.screen {
            Screen::Versus(v) => v.info.shadow,
            // A lost run ends in red, whatever the round, and so does the
            // cursed sigil pick after a won Shadow Duel.
            // A buff for the Duel Spirit isn't a curse.
            Screen::Rogue(_) if run.buff_offer().is_some() => false,
            // The card roulette: red after a Shadow Duel, whatever comes next.
            Screen::Rogue(_) if crate::screens::rogue::spoils::pending(run) => run.spoils.as_ref().is_some_and(|s| s.shadow),
            Screen::Rogue(r) => {
                run.stage == rogue::Stage::Lost
                    || run.choice_pending()
                    || (!r.in_shop && run.stage == rogue::Stage::Ready && shadow(run.round))
            }
            // Once a won duel is recorded (its reward set) the run has
            // moved on a round.
            Screen::Battle(_) => {
                if self.reward.is_none() || run.stage == rogue::Stage::Lost {
                    shadow(run.round)
                } else {
                    run.round > 0 && shadow(run.round - 1)
                }
            }
            _ => false,
        }
    }
}
