//! The update screen, first on boot while the game checks for a newer
//! version and, if there is one, downloads and installs it (see
//! `crate::updater`). With none (or offline) it goes on to the title.

use std::time::Duration;

use gpui_kit::base::v_flex;
use gpui_kit::*;
use crate::scale::px;

use crate::app::{AppView, Screen};
use crate::theme;
use crate::updater::{self, Job, Status};
use crate::widgets::cy;
use crate::widgets::nav::{self, Target};
use crate::widgets::text::{heading, subheading};

/// How often the screen looks at the update's progress.
const POLL: Duration = Duration::from_millis(100);
const BAR_W: f32 = 560.0;

impl AppView {
    /// Open on the update screen and check for an update, if this build
    /// may update; else stay on the title.
    pub(crate) fn begin_update(&mut self, cx: &mut Context<Self>) {
        let Some(root) = updater::root() else { return };
        self.screen = Screen::Update(updater::start(root, self.settings.update_prereleases));
        self._update = Some(cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(POLL).await;
                let going = this.update(cx, |view, cx| view.poll_update(cx)).unwrap_or(false);
                if !going {
                    break;
                }
            }
        }));
    }

    /// Follow the update; returns false once it's done with.
    fn poll_update(&mut self, cx: &mut Context<Self>) -> bool {
        let Screen::Update(job) = &self.screen else { return false };
        let status = job.status();
        cx.notify();
        match status {
            Status::NoUpdate => self.screen = Screen::Title { error: None },
            Status::Failed(e) => self.screen = Screen::Title { error: Some(format!("The update failed: {e}")) },
            Status::Ready => match updater::relaunch() {
                Ok(()) => self.quit_to_desktop(cx),
                Err(e) => self.screen = Screen::Title { error: Some(format!("Updated; start the game again ({e})")) },
            },
            _ => return true,
        }
        false
    }

    /// Skip the update (Skip, or B): on to the title.
    pub(crate) fn skip_update(&mut self, cx: &mut Context<Self>) {
        if let Screen::Update(job) = &self.screen
            && job.status().skippable()
        {
            job.skip();
            self.screen = Screen::Title { error: None };
            cx.notify();
        }
    }
}

/// The screen for `job`.
pub(crate) fn render(job: &Job, t: f32, cx: &mut Context<AppView>) -> Div {
    let status = job.status();
    let mb = |b: u64| b as f64 / 1e6;
    let (title, line, share) = match &status {
        Status::Checking => ("Checking for updates".to_string(), format!("You have {}.", updater::version()), None),
        Status::Downloading { version, done, total } => {
            let share = if *total > 0 { (*done as f32 / *total as f32).clamp(0.0, 1.0) } else { 0.0 };
            (format!("Downloading {version}"), format!("{:.1} of {:.1} MB", mb(*done), mb(*total)), Some(share))
        }
        Status::Installing { version } => (format!("Installing {version}"), "The game starts again once it's in.".into(), Some(1.0)),
        _ => ("Starting".into(), String::new(), None),
    };
    // Checking: a short bar sweeping the track.
    let (left, width) = match share {
        Some(s) => (0.0, s),
        None => (((t / 1.4).fract() * 1.25 - 0.25).max(0.0), 0.25),
    };
    let bar = div()
        .relative()
        .w(px(BAR_W))
        .h(px(10.0))
        .border_1()
        .border_color(theme::cya(0.5))
        .bg(theme::c(theme::DEEP))
        .child(div().absolute().top_0().bottom_0().left(px(BAR_W * left)).w(px(BAR_W * width.min(1.0 - left))).bg(theme::cy()));
    let mut body = v_flex()
        .gap_4()
        .mt_8()
        .child(cy::kicker(title))
        .child(bar)
        .child(div().font_family(theme::MONO).text_color(theme::muted()).child(line));
    if status.skippable() {
        body = body.child(div().h_4()).child(nav::menu_item(Target::new("update-skip").primary_if(true), "Skip", false, cx, |this, _, cx| this.skip_update(cx)));
    }
    crate::widgets::text::menu_screen().child(heading("Update")).child(subheading("A new version is put in before the game starts.")).child(body)
}
