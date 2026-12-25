//! Settings' Accessibility page: high contrast, a text size for every app and less motion, for
//! the whole desktop. Kept in the look file every Rivet app watches (`rivet_look::a11y::Desktop`),
//! so running apps change at once, and Softcore tells other apps through its portal.

use eframe::egui::{self, Color32};
use rivet_i18n::t;
use rivet_look::a11y::{Desktop, TEXT_SIZES};

use super::panel_editor::segmented_rows;
use super::{SettingsApp, controls, hint, section, softcore_page};

/// Softcore's zoom and typing settings, shown here when the running Softcore has them.
const ZOOM: [&str; 3] = ["zoom_follows", "zoom_step", "zoom_max"];
const TYPING: [&str; 5] = ["sticky_keys", "slow_keys", "slow_keys_delay", "bounce_keys", "bounce_keys_delay"];

/// The page's choices as the look file has them; in a screenshot, as `RIVET_HIGH_CONTRAST`,
/// `RIVET_REDUCED_MOTION` and `RIVET_TEXT_SCALE` set them.
pub(super) fn load(shot: bool) -> Desktop {
    if shot {
        let on = |k: &str| std::env::var(k).is_ok_and(|v| v == "1");
        return Desktop { high_contrast: on("RIVET_HIGH_CONTRAST"), reduced_motion: on("RIVET_REDUCED_MOTION"), text_scale: rivet_look::a11y::text_scale() };
    }
    rivet_look::a11y::desktop()
}

impl SettingsApp {
    pub(super) fn access_page(&mut self, ui: &mut egui::Ui, accent: Color32) {
        let was = self.access;
        let a = &mut self.access;
        section(ui, "Seeing", &mut |ui| {
            controls::switch(ui, &mut a.high_contrast, t!("set-access-high-contrast"));
            hint(ui, t!("set-access-high-contrast-hint"));
            ui.add_space(10.0);
            rivet_look::prefs::grid(ui, "shell-access-text", |ui| {
                ui.label(t!("set-access-text-size"));
                let mut pct = a.text_percent();
                let labels: Vec<(u32, String)> = TEXT_SIZES.iter().map(|p| (*p, format!("{p}%"))).collect();
                let choices: Vec<(u32, &str)> = labels.iter().map(|(p, l)| (*p, l.as_str())).collect();
                segmented_rows(ui, &mut pct, &choices, ui.available_width());
                if pct != a.text_percent() {
                    a.text_scale = pct as f32 / 100.0;
                }
                ui.end_row();
            });
            hint(ui, t!("set-access-text-size-hint"));
        });
        section(ui, "Motion", &mut |ui| {
            controls::switch(ui, &mut a.reduced_motion, t!("set-access-reduce-motion"));
            hint(ui, t!("set-access-reduce-motion-hint"));
        });
        if softcore_page::offers(ui, &ZOOM) {
            section(ui, "Zoom", &mut |ui| {
                hint(ui, t!("set-access-zoom-keys"));
                ui.add_space(6.0);
                softcore_page::rows(ui, "softcore-zoom", &ZOOM, accent);
            });
        }
        if softcore_page::offers(ui, &TYPING) {
            section(ui, "Typing", &mut |ui| {
                softcore_page::rows(ui, "softcore-typing", &TYPING, accent);
            });
        }
        let s = &mut self.s;
        section(ui, "On-screen keyboard", &mut |ui| {
            controls::switch(ui, &mut s.osk, t!("set-access-osk"));
            hint(ui, t!("set-access-osk-hint"));
            if !s.osk {
                return;
            }
            ui.add_space(10.0);
            controls::switch(ui, &mut s.osk_auto, t!("set-access-osk-auto"));
            controls::switch(ui, &mut s.osk_float, t!("set-access-osk-float"));
            ui.add_space(6.0);
            rivet_look::prefs::grid(ui, "shell-access-osk", |ui| {
                ui.label(t!("set-access-osk-size"));
                let labels: Vec<(u32, String)> = crate::osk::SIZES.iter().map(|p| (*p, format!("{p}%"))).collect();
                let choices: Vec<(u32, &str)> = labels.iter().map(|(p, l)| (*p, l.as_str())).collect();
                segmented_rows(ui, &mut s.osk_size, &choices, ui.available_width());
                ui.end_row();
            });
            ui.add_space(6.0);
            controls::switch(ui, &mut s.osk_dwell, t!("set-access-osk-dwell"));
            hint(ui, t!("set-access-osk-dwell-hint"));
            if s.osk_dwell {
                rivet_look::prefs::grid(ui, "shell-access-osk-dwell", |ui| {
                    ui.label(t!("set-access-osk-dwell-time"));
                    let labels: Vec<(u32, String)> = crate::osk::DWELLS.iter().map(|ms| (*ms, t!("set-access-osk-seconds", seconds = format!("{}", *ms as f32 / 1000.0)))).collect();
                    let choices: Vec<(u32, &str)> = labels.iter().map(|(p, l)| (*p, l.as_str())).collect();
                    segmented_rows(ui, &mut s.osk_dwell_ms, &choices, ui.available_width());
                    ui.end_row();
                });
            }
        });
        if self.access != was && self.shot.is_none() {
            let _ = rivet_look::a11y::set_desktop(self.access);
        }
    }
}
