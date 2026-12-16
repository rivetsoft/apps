//! The Burrow Bubble page: the same card every Rivet app's Preferences shows for pairing this
//! computer with a Burrow Bubble server, through the same connection file and keyring token, then
//! how each installed app that syncs is doing. The switches stay in each app and Rivet Manager.

use std::time::Duration;

use burrow_bubble_client::apps::{self, App, Part};
use burrow_bubble_client::ui::page;
use burrow_bubble_client::{settings, status};
use eframe::egui;

use super::{SettingsApp, controls, hint, section};

/// The page's state: the shared card, and the apps that sync found on this computer.
#[derive(Default)]
pub(super) struct State {
    page: page::Page,
    installed: Option<Vec<App>>,
    sample: bool,
}

impl State {
    pub(super) fn new(shot: bool) -> State {
        if shot {
            let mode = std::env::var("RIVET_SHELL_CLOUD").unwrap_or_default();
            return State { page: page::Page::sample(&mode), installed: Some(apps::ALL.to_vec()), sample: true };
        }
        State { page: page::Page::new(), installed: None, sample: false }
    }

    /// How the app's sync is going, from what its passes noted: the line its own Preferences show.
    fn status(&self, app: &App) -> Option<status::Status> {
        let data_on = app.data.is_some() && apps::on(app);
        let settings_on = app.settings && settings::is_on(app.id);
        if self.sample {
            return Some(status::Status::sample_of(if app.data.is_some() || app.id == "rivet-edit" { "synced" } else { "off" }, ""));
        }
        let mut s = status::Status::for_pairing(data_on || settings_on)?;
        for (part, on) in [(Part::Data, data_on), (Part::Settings, settings_on)] {
            if on && let Some(last) = apps::last(app.id, part) {
                let synced = s.synced;
                s = s.with_pass(Some(&(last.at, last.result)), synced);
            }
        }
        Some(s)
    }
}

impl SettingsApp {
    pub(super) fn burrow_page(&mut self, ui: &mut egui::Ui) {
        let b = &mut self.burrow;
        if !b.sample {
            // A switch turned in an app, or a pass it finished, shows here too.
            ui.ctx().request_repaint_after(Duration::from_secs(2));
        }
        let installed = b.installed.get_or_insert_with(|| apps::ALL.into_iter().filter(|a| crate::browser::on_path(a.bin).is_some()).collect()).clone();
        let app = page::App { id: "rivet-shell", why: "Burrow Bubble is a server you host yourself. Pair this computer with it to keep your Rivet apps the same on every device.", settings: None, status: None, ai: None };
        let paired = b.page.server().is_some();
        let lines: Vec<(App, Option<status::Status>)> = installed.iter().map(|a| (*a, b.status(a))).collect();
        let mut profiles = false;
        b.page.show_with(ui, &section, &app, None, &mut |ui| {
            section(ui, "Your setup", &mut |ui| {
                ui.add(egui::Label::new("Save your desktop setup to Burrow Bubble, then pull it down on another computer.").wrap());
                ui.add_space(4.0);
                profiles = controls::button(ui, controls::Icon::Forward, "Open Import / Export").clicked();
            });
            if !paired {
                return;
            }
            section(ui, "Apps", &mut |ui| {
                if lines.is_empty() {
                    ui.label("Notes, Calendar, Bookmarks, Edit and Terminal sync once they're installed.");
                    return;
                }
                egui::Grid::new("shell-burrow-apps").num_columns(2).spacing([24.0, 8.0]).show(ui, |ui| {
                    for (a, s) in &lines {
                        ui.label(a.name);
                        ui.horizontal(|ui| {
                            if page::status_line(ui, s.as_ref()).is_none() {
                                ui.label(egui::RichText::new("Sync is off.").color(ui.visuals().weak_text_color()));
                            }
                        });
                        ui.end_row();
                    }
                });
                ui.add_space(4.0);
                hint(ui, "Turn each app's sync on or off in its Preferences or in Rivet Manager.");
            });
        });
        if profiles {
            self.page = super::Page::Profiles;
        }
    }
}
