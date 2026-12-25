//! The System User page: the person's picture and name, and the place the weather is for.

use rivet_i18n::t;
use rivet_look::chooser::{Ask, Filter};

use eframe::egui::{self, Sense, Vec2};

use super::controls::{self, Icon};
use super::{SettingsApp, hint, section, weather_opts};

#[derive(Default)]
pub(super) struct State {
    /// What went wrong with the last picture.
    pub(super) said: Option<String>,
}

impl SettingsApp {
    pub(super) fn user_page(&mut self, ui: &mut egui::Ui, accent: egui::Color32) {
        let shot = self.shot.is_some();
        let name = if shot { "Rivet".to_string() } else { crate::sys::user_name() };
        section(ui, "You", &mut |ui| {
            ui.horizontal(|ui| {
                let (r, _) = ui.allocate_exact_size(Vec2::splat(88.0), Sense::hover());
                crate::user::draw(ui, r.center(), 88.0, &name, accent);
                ui.add_space(10.0);
                ui.vertical(|ui| {
                    ui.add_space(8.0);
                    ui.label(egui::RichText::new(&name).size(18.0 * rivet_look::fonts::scale()).strong());
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        if controls::button_if(ui, !self.file_picker.busy(), Icon::Picture, t!("set-user-page-choose-a-picture")).clicked() && !shot {
                            self.file_picker.ask(super::Want::Face, Ask::open(t!("set-user-page-your-picture")).filter(Filter::pictures()).in_folder(Some(&rivet_xdg::places::home())));
                        }
                        if !shot && crate::user::own_face() && controls::button(ui, Icon::Off, t!("set-user-page-remove")).clicked() {
                            self.user.said = crate::user::remove_face().err().map(|e| t!("set-user-page-picture-couldnt-be-removed", e = e.to_string()));
                        }
                    });
                });
            });
            ui.add_space(6.0);
            hint(ui, t!("set-user-page-your-picture-shows-on-the-lock-screen-the-login"));
            if let Some(e) = &self.user.said {
                ui.add(egui::Label::new(egui::RichText::new(format!("{e}.")).size(12.0 * rivet_look::fonts::scale()).color(rivet_look::theme::status(ui.ctx()).danger)).wrap());
            }
        });
        section(ui, "Weather", &mut |ui| {
            weather_opts::options(ui, &mut self.s, 360.0);
        });
    }
}
