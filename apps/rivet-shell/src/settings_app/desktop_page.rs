//! Settings' Desktop page: the overview the clock can open (its tabs and dashboard), and the HUD.

use eframe::egui::{self, Vec2};
use rivet_i18n::t;

use super::panel_editor::segmented;
use super::{SettingsApp, controls, hint, section};
use crate::config::{Board, Corner, OverviewTab, default_dash, default_widgets};

impl SettingsApp {
    pub(super) fn desktop_page(&mut self, ui: &mut egui::Ui) {
        section(ui, "Overview", &mut |ui| {
            controls::switch(ui, &mut self.s.clock_overview, t!("settings-open-the-overview-from-the-clock"));
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if controls::button(ui, controls::Icon::Out, t!("settings-customize-the-overview")).clicked() {
                    self.board_ask = Some("overview edit");
                }
                let changed = self.s.overview_items != default_dash() || self.s.overview_tabs != OverviewTab::ALL.map(|t| (t, true));
                if changed && controls::button(ui, controls::Icon::Reset, t!("settings-reset-the-overview")).clicked() {
                    self.s.overview_items = default_dash();
                    self.s.overview_tabs = OverviewTab::ALL.into_iter().map(|t| (t, true)).collect();
                }
            });
            let (simple, cmd) = (self.s.settings_simple, "rivet-shell msg overview");
            if !simple || super::shortcuts::any(&[cmd]) {
                ui.add_space(10.0);
                super::shortcuts::row(ui, simple, t!("settings-open-the-overview"), cmd);
            }
        });
        section(ui, "Overview tabs", &mut |ui| {
            let n = self.s.overview_tabs.len();
            let mut swap = None;
            for (i, (tab, on)) in self.s.overview_tabs.iter_mut().enumerate() {
                let tab = *tab;
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(8.0, 6.0);
                    let up = ui.add_enabled(i > 0, egui::Button::new("↑").small()).accessible_name(t!("overview-move-earlier"));
                    let down = ui.add_enabled(i + 1 < n, egui::Button::new("↓").small()).accessible_name(t!("overview-move-later"));
                    if up.on_hover_text(t!("overview-move-earlier")).clicked() {
                        swap = Some((i - 1, i));
                    }
                    if down.on_hover_text(t!("overview-move-later")).clicked() {
                        swap = Some((i, i + 1));
                    }
                    controls::switch(ui, on, tab.label());
                });
            }
            if let Some((a, b)) = swap {
                self.s.overview_tabs.swap(a, b);
            }
        });
        section(ui, "HUD", &mut |ui| {
            hint(ui, t!("settings-a-screen-of-widgets-that-opens-over-your-windows"));
            ui.add_space(8.0);
            rivet_look::prefs::grid(ui, "shell-hud", |ui| {
                ui.label(t!("settings-widgets"));
                ui.label(self.widget_names(Board::Hud));
                ui.end_row();
                ui.label(t!("settings-open-from-a-corner"));
                corners(ui, &mut self.s.hud_corner);
                ui.end_row();
            });
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if controls::button(ui, controls::Icon::Out, t!("settings-edit-the-hud")).clicked() {
                    self.board_ask = Some("hud edit");
                }
                if self.s.widgets.iter().filter(|w| w.board == Board::Hud).ne(default_widgets().iter().filter(|w| w.board == Board::Hud))
                    && controls::button(ui, controls::Icon::Reset, t!("settings-reset-the-hud")).on_hover_text(t!("settings-puts-back-the-widgets-a-new-setup-has-where-it-h")).clicked()
                {
                    self.s.widgets.retain(|w| w.board != Board::Hud);
                    self.s.widgets.extend(default_widgets().into_iter().filter(|w| w.board == Board::Hud));
                }
            });
            let (simple, cmd) = (self.s.settings_simple, "rivet-shell msg hud");
            let has_keys = super::shortcuts::any(&[cmd]);
            if !simple || has_keys {
                ui.add_space(10.0);
                if !has_keys {
                    hint(ui, t!("settings-to-open-it-with-a-key-bind-this-in-your-composit"));
                    ui.add_space(6.0);
                }
                super::shortcuts::row(ui, simple, t!("settings-open-the-hud"), cmd);
            }
        });
        // Under Softcore, how it places windows and reads the keyboard and touchpad, here
        // with the rest of the desktop; every one of them is on the Softcore page too.
        if super::softcore_page::available() {
            let accent = ui.visuals().selection.bg_fill;
            section(ui, "Windows", &mut |ui| {
                super::softcore_page::rows(ui, "softcore-windows", &super::softcore_page::WINDOWS, accent);
            });
            section(ui, "Keyboard and touchpad", &mut |ui| {
                super::softcore_page::rows(ui, "softcore-input", &super::softcore_page::INPUT, accent);
            });
        }
        section(ui, "Input methods", &mut |ui| input_methods(ui));
    }
}

/// The corner choices in a row, or in two when the words are too long for one.
fn corners(ui: &mut egui::Ui, value: &mut Corner) {
    let choices = [(Corner::Off, t!("settings-off")), (Corner::TopLeft, t!("settings-top-left")), (Corner::TopRight, t!("settings-top-right")), (Corner::BottomLeft, t!("settings-bottom-left")), (Corner::BottomRight, t!("settings-bottom-right"))];
    let wide: f32 = choices.iter().map(|(_, w)| ui.painter().layout_no_wrap(w.to_string(), rivet_look::fonts::ui_font(13.0), egui::Color32::WHITE).size().x + 24.0).sum::<f32>() + 4.0;
    if ui.cursor().left() + wide <= ui.clip_rect().right() - 8.0 {
        segmented(ui, value, &choices);
    } else {
        ui.vertical(|ui| {
            segmented(ui, value, &choices[..3]);
            segmented(ui, value, &choices[3..]);
        });
    }
}

/// Which input method there is (fcitx5 or IBus), and under Softcore whether it starts with
/// the session. Looked for every couple of seconds while the page shows.
fn input_methods(ui: &mut egui::Ui) {
    use crate::input_source::{self, Engine, Found};
    use std::sync::Mutex;
    use std::time::{Duration, Instant};
    static FOUND: Mutex<Option<(Instant, Found)>> = Mutex::new(None);
    let found = {
        let mut kept = FOUND.lock().unwrap_or_else(|e| e.into_inner());
        match *kept {
            Some((at, f)) if at.elapsed() < Duration::from_secs(2) => f,
            _ => {
                let f = input_source::found();
                *kept = Some((Instant::now(), f));
                f
            }
        }
    };
    ui.ctx().request_repaint_after(Duration::from_secs(2));
    // The one running, else the one installed, fcitx5 first.
    let engine = if found.fcitx5_running {
        Some(Engine::Fcitx5)
    } else if found.ibus_running {
        Some(Engine::Ibus)
    } else if found.fcitx5 {
        Some(Engine::Fcitx5)
    } else if found.ibus {
        Some(Engine::Ibus)
    } else {
        None
    };
    let Some(engine) = engine else {
        hint(ui, t!("set-input-none"));
        return;
    };
    let name = if engine == Engine::Fcitx5 { "fcitx5" } else { "IBus" };
    let is_running = if engine == Engine::Fcitx5 { found.fcitx5_running } else { found.ibus_running };
    ui.label(if is_running { t!("set-input-running", name = name) } else { t!("set-input-not-running", name = name) });
    if super::softcore_page::available() {
        let path = softcore_settings::config_file();
        if let Ok(mut file) = softcore_settings::SettingsFile::load(&path) {
            let mut on = input_source::starts(&file, engine);
            ui.add_space(6.0);
            if controls::switch(ui, &mut on, t!("set-input-start", name = name)).changed() {
                input_source::set_start(&mut file, engine, on);
                if let Err(e) = file.save() {
                    eprintln!("rivet-shell: couldn't write {}: {e}", path.display());
                }
                // Now too, not only at the next login.
                if on
                    && !is_running
                    && let Some((command, xmodifiers)) = input_source::session_lines(engine)
                {
                    let mut words = command.split(' ');
                    if let Some(program) = words.next() {
                        let _ = std::process::Command::new(program).args(words).env("XMODIFIERS", xmodifiers).stdin(std::process::Stdio::null()).spawn();
                    }
                }
            }
            hint(ui, t!("set-input-start-hint"));
        }
    }
    if let Some(program) = input_source::configure(engine) {
        ui.add_space(6.0);
        if controls::button(ui, controls::Icon::Out, t!("set-input-configure")).clicked() {
            let _ = std::process::Command::new(program).stdin(std::process::Stdio::null()).spawn();
        }
    }
}
