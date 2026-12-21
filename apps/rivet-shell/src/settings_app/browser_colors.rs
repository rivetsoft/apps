//! Applications, Browser colors: Chromium, Chrome, Brave, Edge and Helium take the theme's colour.
//! What it does and the one-time password step are `crate::browser`'s.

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
const HELIUM: &str = "Helium keeps the color of the desktop's windows, so its tabs down the side don't turn black.";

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
                hint(ui, "Chromium, Chrome, Brave, Edge and Helium can take the theme's color. None of them is installed.");
                return;
            }
            controls::switch(ui, &mut self.s.browser_colors, format!("{} in the theme's color", list(&names)));
            hint(ui, "The browser changes with the wallpaper, and its menu says it is managed by your organization.");
            if !self.s.browser_colors {
                return;
            }
            ui.add_space(8.0);
            if !ready {
                let mut asking = ASKING.lock().unwrap_or_else(|e| e.into_inner());
                ui.horizontal(|ui| {
                    if controls::button_if(ui, !asking.running, Icon::Check, "Allow").clicked() {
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
                    ui.add(egui::Label::new("Rivet asks for your password once, to be allowed to set the browser's color.").wrap());
                });
                if let Some(why) = &asking.said {
                    ui.add(egui::Label::new(egui::RichText::new(format!("That didn't work: {why}.")).size(12.0).color(rivet_look::theme::status(ui.ctx()).danger)).wrap());
                }
                return;
            }
            rivet_look::prefs::grid(ui, "shell-browser-colors", |ui| {
                ui.label("Color");
                panel_editor::segmented(ui, &mut self.s.browser_accent, &[(false, "Windows"), (true, "Accent")]);
                ui.end_row();
                if self.s.settings_simple {
                    if self.s.browser_accent {
                        ui.label("Shade");
                        if let Some(i) = super::presets::row(ui, &super::presets::ACCENT_SHADES, super::presets::accent_shade(&self.s)) {
                            super::presets::set_accent_shade(&mut self.s, i);
                        }
                        ui.end_row();
                    } else if !darker_unused {
                        ui.label("Shade");
                        if let Some(i) = super::presets::row(ui, &super::presets::WINDOW_SHADES, super::presets::window_shade(&self.s)) {
                            super::presets::set_window_shade(&mut self.s, i);
                        }
                        ui.end_row();
                    }
                    return;
                }
                if self.s.browser_accent {
                    ui.label("Shade");
                    let words = |v: f64, _: std::ops::RangeInclusive<usize>| match v as i32 {
                        0 => "As it is".to_string(),
                        v if v < 0 => format!("{}% darker", -v),
                        v => format!("{v}% lighter"),
                    };
                    ui.add(egui::Slider::new(&mut self.s.browser_accent_shade, -100..=100).step_by(5.0).custom_formatter(words)).accessible_name("Shade");
                } else {
                    ui.label("Darker");
                    let helium = names.contains(&"Helium");
                    let slider = ui.add_enabled(!darker_unused, egui::Slider::new(&mut self.s.browser_darker, 0..=100).step_by(5.0).suffix("%")).accessible_name("Darker").on_disabled_hover_text(HELIUM);
                    slider.on_hover_text(if helium { HELIUM } else { "The browser draws its toolbar a step lighter than its window, so the toolbar stays dark gray." });
                }
                ui.end_row();
            });
            hint(ui, if self.s.browser_accent { "The whole browser window takes the accent, which is bright under most themes." } else { "The browser takes the color of the desktop's windows, so it is dark when they are, with the accent on its buttons." });
        });
    }
}

/// "Chromium", "Chromium and Brave", "Chromium, Chrome and Brave".
fn list(names: &[&str]) -> String {
    match names {
        [] => String::new(),
        [one] => one.to_string(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    }
}
