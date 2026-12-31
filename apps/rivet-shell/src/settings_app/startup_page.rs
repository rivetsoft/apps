//! The Startup Apps page: what opens when you sign in (XDG autostart, `rivet_xdg::autostart`),
//! turned on and off, added and removed. The folders are read again when they change.

use eframe::egui::{self, Vec2};
use rivet_i18n::t;
use rivet_xdg::autostart::{Entry, Startup};
use rivet_xdg::launch::DesktopApp;

use super::datetime_page::failed;
use super::search_menu::search_menu;
use super::{SettingsApp, controls, hint, section};

#[derive(Default)]
pub(super) struct State {
    /// Screenshots: made-up entries, and nothing is written.
    demo: bool,
    startup: Option<Startup>,
    stamp: Vec<(std::path::PathBuf, Option<std::time::SystemTime>)>,
    checked: f64,
    /// The command being added, and its name; open while `adding`.
    adding: bool,
    name: String,
    command: String,
    error: Option<String>,
}

fn sample() -> Startup {
    let e = |file: &str, name: &str, comment: &str, icon: &str, on: bool, own: bool| Entry { file: file.into(), name: name.into(), comment: comment.into(), icon: icon.into(), exec: file.into(), on, own, system: !own, ..Entry::default() };
    Startup::listing(vec![
        e("backup.desktop", "Back up photos", "", "system-run", false, true),
        e("nm-applet.desktop", "Network", "Manage your network connections", "nm-device-wireless", true, false),
        e("rivet-manager-tray.desktop", "Rivet Manager", "Checks for new versions of Rivetsoft's apps", "rivet-manager", true, true),
        e("syncthing-start.desktop", "Syncthing", "Keeps your folders in step", "syncthing", true, false),
    ])
}

impl State {
    pub(super) fn new(shot: bool) -> State {
        // Checks: RIVET_SHELL_STARTUP=none shows nothing set to start, =add the command's fields.
        let how = if shot { std::env::var("RIVET_SHELL_STARTUP").unwrap_or_default() } else { String::new() };
        let startup = shot.then(|| if how == "none" { Startup::listing(Vec::new()) } else { sample() });
        State { demo: shot, startup, adding: how == "add", ..State::default() }
    }

    /// Read on the first frame, then again when a folder or an entry changes.
    fn tend(&mut self, ctx: &egui::Context) {
        if self.demo {
            return;
        }
        let now = ctx.input(|i| i.time);
        match &mut self.startup {
            None => {
                let s = Startup::load();
                (self.stamp, self.checked) = (s.stamp(), now);
                self.startup = Some(s);
            }
            Some(s) if now - self.checked >= 1.0 => {
                self.checked = now;
                if s.stamp() != self.stamp {
                    s.reload();
                    self.stamp = s.stamp();
                }
            }
            Some(_) => {}
        }
        ctx.request_repaint_after(std::time::Duration::from_secs(1));
    }

    /// Say how a change went, and take in what it wrote.
    fn done<T>(&mut self, result: std::io::Result<T>) -> bool {
        self.error = result.as_ref().err().map(|e| e.to_string());
        if let Some(s) = &self.startup {
            self.stamp = s.stamp();
        }
        result.is_ok()
    }
}

/// What a row or the list was asked to do.
enum Ask {
    Turn(usize, bool),
    Remove(usize),
    App(Box<DesktopApp>),
    Command,
}

impl SettingsApp {
    pub(super) fn startup_page(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        self.startup.tend(&ctx);
        let Some(entries) = self.startup.startup.as_ref().map(|s| s.entries.clone()) else { return };
        // The system's own helpers are there for Advanced only.
        let simple = self.s.settings_simple;
        let shown: Vec<(usize, Entry)> = entries.iter().cloned().enumerate().filter(|(_, e)| e.own || (!(simple && e.background) && e.installed())).collect();
        let icons: Vec<Option<egui::TextureHandle>> = shown.iter().map(|(_, e)| self.app_texture(&ctx, &as_app(e), 24.0)).collect();
        let mut ask = None;
        section(ui, "Startup apps", &mut |ui| {
            if shown.is_empty() {
                hint(ui, t!("set-startup-none"));
            }
            for ((i, e), icon) in shown.iter().zip(&icons) {
                ui.push_id(&e.file, |ui| {
                    ui.horizontal(|ui| {
                        ui.set_min_height(36.0);
                        let (r, _) = ui.allocate_exact_size(Vec2::splat(24.0), egui::Sense::hover());
                        if let Some(t) = icon {
                            ui.painter().image(t.id(), r, egui::Rect::from_min_max(egui::Pos2::ZERO, egui::Pos2::new(1.0, 1.0)), egui::Color32::WHITE);
                        }
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let mut on = e.on;
                            if rivet_look::widgets::switch(ui, &mut on, true, &e.name).changed() {
                                ask = Some(Ask::Turn(*i, on));
                            }
                            if e.removable() && controls::trash(ui, true, &t!("set-startup-remove", name = e.name.clone())).clicked() {
                                ask = Some(Ask::Remove(*i));
                            }
                            ui.with_layout(egui::Layout::top_down(egui::Align::Min), |ui| {
                                if e.comment.is_empty() {
                                    ui.add_space(9.0);
                                }
                                ui.add(egui::Label::new(e.name.as_str()).truncate());
                                if !e.comment.is_empty() {
                                    ui.add(egui::Label::new(egui::RichText::new(e.comment.as_str()).size(12.0 * rivet_look::fonts::scale()).weak()).truncate());
                                }
                            });
                        });
                    });
                });
            }
            if let Some(e) = &self.startup.error {
                failed(ui, e);
            }
        });
        let listed: Vec<&str> = entries.iter().map(|e| e.name.as_str()).collect();
        let apps: Vec<(String, String)> = self.apps.iter().filter(|a| !a.terminal && !listed.contains(&a.name.as_str())).map(|a| (a.id.clone(), a.name.clone())).collect();
        let state = &mut self.startup;
        let all = &self.apps;
        section(ui, "Add", &mut |ui| {
            if let Some(id) = search_menu(ui, "shell-startup-app", t!("set-startup-add-app"), t!("set-startup-add-app"), &apps, "")
                && let Some(a) = all.iter().find(|a| a.id == id)
            {
                ask = Some(Ask::App(Box::new(a.clone())));
            }
            ui.add_space(8.0);
            controls::fold(ui, &mut state.adding, t!("set-startup-add-command"));
            if !state.adding {
                return;
            }
            rivet_look::prefs::grid(ui, "shell-startup-command", |ui| {
                ui.label(t!("set-startup-name"));
                ui.add(egui::TextEdit::singleline(&mut state.name).desired_width(320.0)).accessible_name(t!("set-startup-name"));
                ui.end_row();
                ui.label(t!("set-startup-command"));
                ui.add(egui::TextEdit::singleline(&mut state.command).desired_width(320.0)).accessible_name(t!("set-startup-command"));
                ui.end_row();
            });
            ui.add_space(8.0);
            let ready = !state.name.trim().is_empty() && !state.command.trim().is_empty();
            if controls::button_if(ui, ready, controls::Icon::Plus, t!("set-startup-add")).clicked() {
                ask = Some(Ask::Command);
            }
        });
        if let Some(ask) = ask {
            self.startup_change(ask);
        }
    }

    fn startup_change(&mut self, ask: Ask) {
        let state = &mut self.startup;
        let demo = state.demo;
        let Some(s) = state.startup.as_mut() else { return };
        match ask {
            Ask::Turn(i, on) => {
                let r = s.set(i, on, !demo);
                state.done(r);
            }
            _ if demo => {}
            Ask::Remove(i) => {
                let r = s.remove(i);
                state.done(r);
            }
            Ask::App(app) => {
                let r = s.add_app(&app);
                state.done(r);
            }
            Ask::Command => {
                let r = s.add(&state.name, &state.command, "", "");
                if state.done(r) {
                    (state.name, state.command, state.adding) = (String::new(), String::new(), false);
                }
            }
        }
    }
}

/// An entry as an app, for its icon.
fn as_app(e: &Entry) -> DesktopApp {
    DesktopApp { id: e.file.clone(), name: e.name.clone(), exec: e.exec.clone(), icon: e.icon.clone(), mimes: Vec::new(), categories: Vec::new(), terminal: false }
}

/// Whether this session runs what's listed here: Softcore does, and so does any that brings up
/// systemd's autostart target.
pub(super) fn available() -> bool {
    super::softcore_page::available() || std::process::Command::new("systemctl").args(["--user", "is-active", "--quiet", "xdg-desktop-autostart.target"]).status().is_ok_and(|s| s.success())
}
