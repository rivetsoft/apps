//! Applications, Browser colors: Chromium, Chrome, Brave, Edge and Helium take the theme's colour.
//! What it does and the one-time password step are `crate::browser`'s.

use rivet_i18n::t;
use std::sync::Mutex;

use eframe::egui;

use super::controls::{self, Icon};
use super::{SettingsApp, hint, panel_editor, section};

/// The one-time step, while it runs and how it ended.
#[derive(Default)]
struct Asking {
    running: bool,
    /// Why it didn't work, when it didn't.
    said: Option<String>,
}

static ASKING: Mutex<Asking> = Mutex::new(Asking { running: false, said: None });

/// When the browsers were looked for, their names, whether Rivet may colour them all, and
/// whether Darker changes none of them.
type Found = (f64, Vec<&'static str>, bool, bool);

/// Why Darker doesn't reach Helium.
fn helium_note() -> &'static str {
    t!("set-browser-colors-helium-keeps")
}

impl SettingsApp {
    pub(super) fn browser_colors_section(&mut self, ui: &mut egui::Ui) {
        let checking = crate::config::NO_SAVE.load(std::sync::atomic::Ordering::Relaxed);
        let ctx = ui.ctx().clone();
        // Which browsers are here and whether Rivet may colour them: looked at every two
        // seconds (the path and a file), and never in checks, which show one that is ready.
        let key = egui::Id::unique("browser-colors-found");
        let now = ctx.input(|i| i.time);
        // Darker is left out of Helium's colour; with only Helium's folder there, it does nothing.
        let (names, ready, darker_unused) = match ctx.data(|d| d.get_temp::<Found>(key)) {
            Some((at, names, ready, unused)) if now - at < 2.0 => (names, ready, unused),
            _ => {
                let (names, ready, unused) = if checking {
                    (vec!["Chromium", "Brave", "Helium"], std::env::var("RIVET_SHELL_BROWSER").as_deref() != Ok("ask"), false)
                } else {
                    let all = crate::browser::found();
                    let mut names: Vec<&'static str> = all.iter().map(|b| b.name).collect();
                    names.dedup();
                    (names, !all.is_empty() && all.iter().all(|b| b.ready()), crate::browser::darker_unused(&all))
                };
                ctx.data_mut(|d| d.insert_temp(key, (now, names.clone(), ready, unused)));
                (names, ready, unused)
            }
        };
        // Checks: RIVET_SHELL_BROWSER=1 shows it turned on, =ask before the password was given.
        if checking && std::env::var_os("RIVET_SHELL_BROWSER").is_some() {
            self.s.browser_colors = true;
        }
        section(ui, "Browser colors", &mut |ui| {
            if names.is_empty() {
                hint(ui, t!("set-browser-colors-chromium-chrome-brave-edge-and-helium-can-take-t"));
                return;
            }
            controls::switch(ui, &mut self.s.browser_colors, t!("set-browser-colors-in-the-themes-color", browsers = list(&names)));
            hint(ui, t!("set-browser-colors-the-browser-changes-with-the-wallpaper-and-its-m"));
            if !self.s.browser_colors {
                return;
            }
            ui.add_space(8.0);
            if !ready {
                let mut asking = ASKING.lock().unwrap_or_else(|e| e.into_inner());
                ui.horizontal(|ui| {
                    if controls::button_if(ui, !asking.running, Icon::Check, t!("set-browser-colors-allow")).clicked() {
                        asking.running = true;
                        asking.said = None;
                        let (s, ctx) = (self.s.clone(), ctx.clone());
                        std::thread::spawn(move || {
                            let done = crate::browser::allow();
                            if done.is_ok() {
                                crate::browser::apply(&s);
                            }
                            let mut asking = ASKING.lock().unwrap_or_else(|e| e.into_inner());
                            asking.running = false;
                            asking.said = done.err();
                            // Look again now, not in two seconds.
                            ctx.data_mut(|d| d.remove::<Found>(key));
                            ctx.request_repaint();
                        });
                    }
                    ui.add(egui::Label::new(t!("set-browser-colors-password-once")).wrap());
                });
                if let Some(why) = &asking.said {
                    ui.add(egui::Label::new(egui::RichText::new(t!("set-browser-colors-that-didnt-work", why = why.to_string())).size(12.0 * rivet_look::fonts::scale()).color(rivet_look::theme::status(ui.ctx()).danger)).wrap());
                }
                return;
            }
            rivet_look::prefs::grid(ui, "shell-browser-colors", |ui| {
                ui.label(t!("set-browser-colors-color"));
                panel_editor::segmented(ui, &mut self.s.browser_accent, &[(false, t!("set-browser-colors-windows")), (true, t!("set-browser-colors-accent"))]);
                ui.end_row();
                if self.s.settings_simple {
                    if self.s.browser_accent {
                        ui.label(t!("set-browser-colors-shade"));
                        if let Some(i) = super::presets::row(ui, &super::presets::ACCENT_SHADES, super::presets::accent_shade(&self.s)) {
                            super::presets::set_accent_shade(&mut self.s, i);
                        }
                        ui.end_row();
                    } else if !darker_unused {
                        ui.label(t!("set-browser-colors-shade"));
                        if let Some(i) = super::presets::row(ui, &super::presets::WINDOW_SHADES, super::presets::window_shade(&self.s)) {
                            super::presets::set_window_shade(&mut self.s, i);
                        }
                        ui.end_row();
                    }
                    return;
                }
                if self.s.browser_accent {
                    ui.label(t!("set-browser-colors-shade"));
                    let words = |v: f64, _: std::ops::RangeInclusive<usize>| match v as i32 {
                        0 => t!("set-browser-colors-as-it-is").to_string(),
                        v if v < 0 => t!("set-browser-colors-percent-darker", percent = (-v).to_string()),
                        v => t!("set-browser-colors-percent-lighter", percent = v.to_string()),
                    };
                    ui.add(egui::Slider::new(&mut self.s.browser_accent_shade, -100..=100).step_by(5.0).custom_formatter(words)).accessible_name(t!("set-browser-colors-shade"));
                } else {
                    ui.label(t!("set-browser-colors-darker"));
                    let helium = names.contains(&"Helium");
                    let slider = ui.add_enabled(!darker_unused, egui::Slider::new(&mut self.s.browser_darker, 0..=100).step_by(5.0).suffix("%")).accessible_name(t!("set-browser-colors-darker")).on_disabled_hover_text(helium_note());
                    slider.on_hover_text(if helium { helium_note() } else { t!("set-browser-colors-the-browser-draws-its-toolbar-a-step-lighter-tha") });
                }
                ui.end_row();
            });
            hint(ui, if self.s.browser_accent { t!("set-browser-colors-the-whole-browser-window-takes-the-accent-which") } else { t!("set-browser-colors-the-browser-takes-the-color-of-the-desktops-wind") });
        });
    }
}

/// "Chromium", "Chromium and Brave", "Chromium, Chrome and Brave".
fn list(names: &[&str]) -> String {
    match names {
        [] => String::new(),
        [one] => one.to_string(),
        [rest @ .., last] => t!("set-panel-editor-and", first = rest.join(t!("set-panel-editor-list-sep")), last = last.to_string()),
    }
}
