//! Night Light on the Displays page: its warmth and when it comes on (see night.rs).

use eframe::egui;
use rivet_i18n::t;

use super::{Page, SettingsApp, hint, section};
use crate::night::{self, Schedule};

fn clock(minutes: u32) -> String {
    format!("{:02}:{:02}", minutes / 60, minutes % 60)
}

/// A time of day, in half hours (one set by hand that isn't among them shows too).
fn time_combo(ui: &mut egui::Ui, id: &str, name: &str, v: &mut u32) {
    egui::ComboBox::from_id_salt(id)
        .selected_text(clock(*v))
        .width(90.0)
        .show_ui(ui, |ui| {
            let mut all: Vec<u32> = (0..48).map(|h| h * 30).collect();
            if !all.contains(v) {
                all.push(*v);
                all.sort();
            }
            for t in all {
                ui.selectable_value(v, t, clock(t));
            }
        })
        .response
        .accessible_name(name);
}

impl SettingsApp {
    /// Nothing where the compositor can't have its displays tinted.
    pub(super) fn night_section(&mut self, ui: &mut egui::Ui) {
        if self.shot.is_none() && !night::supported() {
            return;
        }
        // Looked for now and then, not every frame.
        let now = ui.input(|i| i.time);
        let key = egui::Id::unique("night-other");
        let found = match ui.data(|d| d.get_temp::<(f64, Option<&'static str>)>(key)) {
            Some((at, found)) if now - at < 3.0 => found,
            _ => {
                let found = if self.shot.is_some() { None } else { night::other_program() };
                ui.data_mut(|d| d.insert_temp(key, (now, found)));
                found
            }
        };
        // Or a program Softcore says holds a screen's ramp (the shell's own is the shell's).
        let other = found.map(String::from).or_else(|| self.disp.gamma_holder());
        let mut choose_place = false;
        section(ui, "Night Light", &mut |ui| {
            let s = &mut self.s;
            rivet_look::prefs::grid(ui, "shell-night", |ui| {
                ui.label(t!("settings-warmth"));
                ui.add(egui::Slider::new(&mut s.night_kelvin, 2500..=6000).step_by(100.0).suffix(" K")).accessible_name(t!("settings-warmth"));
                ui.end_row();
                ui.label(t!("set-night-schedule"));
                super::panel_editor::segmented(ui, &mut s.night_schedule, &[(Schedule::Manual, t!("set-night-by-hand")), (Schedule::Sun, t!("set-night-sunset-to-sunrise")), (Schedule::Times, t!("set-night-set-times"))]);
                ui.end_row();
                match s.night_schedule {
                    Schedule::Manual => {}
                    Schedule::Sun => {
                        ui.label(t!("set-night-place"));
                        ui.horizontal(|ui| {
                            if s.weather_at.is_some() {
                                ui.label(s.weather_place.as_str());
                            }
                            let label = if s.weather_at.is_some() { t!("set-night-change-place") } else { t!("set-night-choose-place") };
                            if super::controls::button(ui, super::controls::Icon::Forward, label).clicked() {
                                choose_place = true;
                            }
                        });
                        ui.end_row();
                    }
                    Schedule::Times => {
                        ui.label(t!("set-night-from"));
                        time_combo(ui, "night-from", t!("set-night-from"), &mut s.night_from);
                        ui.end_row();
                        ui.label(t!("set-night-until"));
                        time_combo(ui, "night-to", t!("set-night-until"), &mut s.night_to);
                        ui.end_row();
                    }
                }
            });
            match &other {
                Some(name) => hint(ui, &t!("set-night-other-program", program = name.as_str())),
                None => hint(ui, t!("settings-turn-night-light-on-in-quick-settings")),
            }
        });
        if choose_place {
            self.page = Page::User;
        }
    }
}
