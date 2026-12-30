//! The Updates page, there when Rivet Manager is installed: system and Flatpak updates, the
//! tray and how often it looks, and which versions of the apps to get. Each app's own channel
//! stays in Manager.

use eframe::egui;
use rivet_i18n::t;
use rivet_install::channel::Channel;
use rivet_install::system::{self, System};
use rivet_look::widgets;

use super::datetime_page::failed;
use super::remote::Remote;
use super::{SettingsApp, controls, hint, section};
use crate::updates::{self, Updates};

pub(super) struct State {
    updates: Remote<Updates>,
    demo: bool,
}

impl State {
    pub(super) fn new(shot: bool) -> State {
        if !shot {
            return State { updates: Remote::default(), demo: false };
        }
        // Checks: RIVET_SHELL_UPDATES=other shows a Linux whose updates Manager leaves be.
        let other = std::env::var("RIVET_SHELL_UPDATES").as_deref() == Ok("other");
        let platform = system::sample(if other { "other" } else { "mixtape" }).0;
        let sample = Updates { tray: true, notify: true, check_hours: 6, channel: Channel::Stable, system_on: platform.backend.is_some(), platform };
        State { updates: Remote::sample(sample), demo: true }
    }
}

enum Ask {
    Key(&'static str, String),
    Tray(bool),
    Open,
    Manager(&'static str),
}

fn every(hours: u32) -> String {
    match hours {
        0 => t!("set-updates-only-at-sign-in").to_string(),
        24 => t!("set-updates-every-day").to_string(),
        h => t!("set-updates-every-hours", count = h),
    }
}

impl SettingsApp {
    pub(super) fn updates_page(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let demo = self.updates.demo;
        let remote = &mut self.updates.updates;
        remote.tend(&ctx, updates::read);
        let error = remote.error.clone();
        let Some(u) = remote.value.clone() else {
            if let Some(e) = &error {
                failed(ui, e);
            }
            return;
        };
        let mut ask = None;
        let p = &u.platform;
        section(ui, "System updates", &mut |ui| {
            if !p.ours()
                && let Some(other) = &p.other
            {
                ui.horizontal(|ui| {
                    ui.label(t!("set-updates-other", updater = other.name));
                    if controls::button(ui, controls::Icon::Out, &t!("set-updates-open", updater = other.name)).clicked() {
                        ask = Some(Ask::Open);
                    }
                });
                ui.add_space(6.0);
            }
            let mut on = u.system_on;
            ui.add_enabled_ui(p.backend.is_some(), |ui| {
                if controls::switch(ui, &mut on, t!("set-updates-system-on")).changed() {
                    ask = Some(Ask::Key("system_updates", on.to_string()));
                }
            });
            hint(
                ui,
                &match (p.system, p.backend) {
                    (System::Image, _) => t!("set-updates-image").to_string(),
                    (System::Live, _) => t!("set-updates-live").to_string(),
                    (_, None) => t!("set-updates-needs-packagekit").to_string(),
                    (System::Mixtape, Some(_)) => t!("set-updates-mixtape").to_string(),
                    (_, Some(b)) => t!("set-updates-through", program = b.name()),
                },
            );
            ui.add_space(8.0);
            if controls::button(ui, controls::Icon::Out, t!("set-updates-manager")).clicked() {
                ask = Some(Ask::Manager(if u.system_on { "--system" } else { "" }));
            }
        });
        section(ui, "Tray", &mut |ui| {
            let mut tray = u.tray;
            if controls::switch(ui, &mut tray, t!("set-updates-tray")).changed() {
                ask = Some(Ask::Tray(tray));
            }
            hint(ui, t!("set-updates-tray-hint"));
            ui.add_space(6.0);
            ui.add_enabled_ui(u.tray, |ui| {
                let mut notify = u.notify;
                if controls::switch(ui, &mut notify, t!("set-updates-notify")).changed() {
                    ask = Some(Ask::Key("notify", notify.to_string()));
                }
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.label(t!("set-updates-look-for"));
                    egui::ComboBox::from_id_salt("shell-check-hours")
                        .selected_text(every(u.check_hours))
                        .show_ui(ui, |ui| {
                            for h in [0, 3, 6, 12, 24] {
                                if ui.selectable_label(h == u.check_hours, every(h)).clicked() && h != u.check_hours {
                                    ask = Some(Ask::Key("check_hours", h.to_string()));
                                }
                            }
                        })
                        .response
                        .accessible_name(t!("set-updates-look-for"));
                });
            });
        });
        section(ui, "Versions", &mut |ui| {
            let mut channel = u.channel;
            widgets::segmented(ui, &mut channel, &[(Channel::Stable, t!("set-updates-stable")), (Channel::Pre, t!("set-updates-alpha")), (Channel::Edge, t!("set-updates-edge"))]);
            if channel != u.channel {
                ask = Some(Ask::Key("channel", channel.key().to_string()));
            }
            ui.add_space(4.0);
            hint(
                ui,
                match channel {
                    Channel::Stable => t!("set-updates-stable-hint"),
                    Channel::Pre => t!("set-updates-alpha-hint"),
                    Channel::Edge => t!("set-updates-edge-hint"),
                },
            );
            if let Some(e) = &error {
                failed(ui, e);
            }
        });
        let Some(ask) = ask.filter(|_| !demo) else { return };
        let done = match ask {
            Ask::Key(key, value) => updates::save(key, value),
            Ask::Tray(on) => updates::set_tray(on),
            Ask::Open => u.platform.other.as_ref().map_or(Ok(()), |o| o.open()),
            Ask::Manager(view) => match updates::manager() {
                Some(m) => rivet_xdg::launch::spawn(&m, &Some(view.to_string()).filter(|v| !v.is_empty()).into_iter().collect::<Vec<_>>()),
                None => Ok(()),
            },
        };
        let remote = &mut self.updates.updates;
        remote.error = done.err();
        // Shown at once, as the file now has it.
        if let Ok(now) = updates::read() {
            remote.value = Some(now);
        }
    }
}
