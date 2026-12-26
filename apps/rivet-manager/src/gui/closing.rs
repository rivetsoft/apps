//! Closing the window over an install or a system update. Neither can stop halfway without
//! leaving an app or the system half updated, so the window asks, then stays until what's
//! running is done and closes itself. A build can stop, so it's asked about first
//! (`building`), and this once it has.

use eframe::egui;
use rivet_i18n::t;
use rivet_look::dialog::{self, Answer, Question};

use super::ManagerApp;

/// What the window would be closing over.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Busy {
    /// Apps going in.
    Apps,
    /// The system's own update.
    System,
}

#[derive(Default)]
pub struct Closing {
    /// The question that's up.
    ask: Option<Busy>,
    /// Answered: the window closes once nothing is running.
    when_done: bool,
}

impl Closing {
    pub fn asking(&self) -> bool {
        self.ask.is_some()
    }
}

/// The question about closing over `busy`.
pub(super) fn question(busy: Busy) -> Question<'static> {
    match busy {
        Busy::Apps => Question::new(t!("install-close-title"), t!("install-close-yes")).line(t!("install-close-line")).no(t!("install-close-no")),
        Busy::System => Question::new(t!("system-close-title"), t!("system-close-yes")).line(t!("system-close-line")).no(t!("system-close-no")),
    }
}

impl ManagerApp {
    /// What's running that can't be left halfway: apps being installed or updated (a build is
    /// `building`'s to ask about), else the system's update.
    fn busy(&self) -> Option<Busy> {
        if self.shot.is_some() {
            None
        } else if self.jobs.keys().any(|id| !self.building.at_work(id)) {
            Some(Busy::Apps)
        } else if self.system.busy() {
            Some(Busy::System)
        } else {
            None
        }
    }

    /// The question before closing over an install or a system update, and the close once
    /// they're done.
    pub(super) fn close_dialogs(&mut self, ctx: &egui::Context) {
        let busy = self.busy();
        if let Some(what) = busy
            && !self.building.running()
            && ctx.input(|i| i.viewport().close_requested())
        {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            if !self.closing.when_done {
                self.closing.ask = Some(what);
            }
        }
        if self.closing.ask.is_some() {
            // It finished while the question was up: there's nothing left to ask about.
            self.closing.ask = busy;
        }
        if let Some(what) = self.closing.ask {
            match dialog::confirm(ctx, "manager-install-close", &question(what)) {
                Some(Answer::Yes) => {
                    self.closing.ask = None;
                    self.closing.when_done = true;
                    self.building.stay();
                }
                Some(Answer::No) => {
                    self.closing.ask = None;
                    self.building.stay();
                }
                None => {}
            }
        }
        if self.closing.when_done && busy.is_none() && !self.building.running() {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }
}
