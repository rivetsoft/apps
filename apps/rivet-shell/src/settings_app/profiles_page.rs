//! The Import / Export page: the shell's setup as a profile (`crate::profile`), exported to a file and
//! imported from one, and, with Burrow Bubble paired, saved to the server and pulled down from it.
//! A profile is previewed before it's applied, and the setup it replaces is kept for Undo. Files
//! and the server are read and written on a thread.

use std::sync::mpsc::{Receiver, Sender, channel};

use burrow_bubble_client::Server;
use eframe::egui;
use rivet_look::style::{Strength, Style};

use super::connect::quiet;
use super::{SettingsApp, controls, hint, section};
use crate::config::Settings;
use crate::profile::{self, Backup, Profile};

/// A profile on the server, as its list has it.
#[derive(Clone, Debug)]
struct Entry {
    id: String,
    name: String,
    computer: String,
    made: i64,
}

/// A profile opened to see what it changes before it's applied.
struct Preview {
    profile: Profile,
    changes: Vec<(&'static str, usize)>,
}

enum Done {
    Paired(Option<Server>),
    List(Result<Vec<Entry>, String>),
    Opened(Result<Profile, String>),
    Exported(Result<String, String>),
    Saved(Result<String, String>),
    Deleted(Result<(), String>),
}

pub(super) struct State {
    /// Screenshots: a made-up server and backup, and nothing is read or written.
    sample: bool,
    /// The name a profile is exported or saved under.
    name: String,
    preview: Option<Preview>,
    backup: Option<Backup>,
    /// The paired server, once looked for (None inside: not paired).
    server: Option<Option<Server>>,
    list: Option<Result<Vec<Entry>, String>>,
    /// What's being done on the thread, as said meanwhile.
    busy: Option<&'static str>,
    /// What happened last, and whether it went wrong.
    said: Option<(String, bool)>,
    /// The server profile Delete asks about.
    sure: Option<String>,
    started: bool,
    tx: Sender<Done>,
    rx: Receiver<Done>,
}

fn look_now() -> profile::Look {
    (rivet_look::style::desktop(), rivet_look::style::strength(), rivet_look::glass::desktop())
}

fn now() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0)
}

/// A day as the page shows it: December 16, 2026.
fn day(at: i64) -> String {
    chrono::DateTime::from_timestamp(at, 0).map(|d| d.with_timezone(&chrono::Local).format("%B %-d, %Y").to_string()).unwrap_or_default()
}

/// The server's list, keeping only entries with an id the server makes.
fn entries(v: &serde_json::Value) -> Vec<Entry> {
    let text = |e: &serde_json::Value, k: &str| e[k].as_str().unwrap_or_default().chars().filter(|c| !c.is_control()).take(80).collect::<String>();
    v["profiles"].as_array().into_iter().flatten().filter(|e| e["id"].as_str().is_some_and(|id| id.len() == 32 && id.bytes().all(|b| b.is_ascii_hexdigit()))).map(|e| Entry { id: text(e, "id"), name: text(e, "name"), computer: text(e, "computer"), made: e["made"].as_i64().unwrap_or(0) }).collect()
}

impl State {
    pub(super) fn new(shot: bool) -> State {
        let (tx, rx) = channel();
        let mut st = State { sample: shot, name: profile::this_computer(), preview: None, backup: None, server: None, list: None, busy: None, said: None, sure: None, started: false, tx, rx };
        if shot {
            // Checks: RIVET_SHELL_PROFILES=none shows a computer not paired with nothing to undo;
            // =preview opens a profile from the server to apply.
            let mode = std::env::var("RIVET_SHELL_PROFILES").unwrap_or_default();
            st.name = "Studio".into();
            st.started = true;
            if mode != "none" {
                let day = 86_400;
                let at = 1_797_379_200;
                st.server = Some(Server::with_token("https://burrow.example.net", "sample").ok());
                st.list = Some(Ok(vec![
                    Entry { id: "1".into(), name: "Studio".into(), computer: "studio-desktop".into(), made: at },
                    Entry { id: "2".into(), name: "Laptop".into(), computer: "thinkpad".into(), made: at - 3 * day },
                    Entry { id: "3".into(), name: "Living room".into(), computer: "htpc".into(), made: at - 20 * day },
                ]));
                st.backup = Some(Backup { applied: "Laptop".into(), made: at - day, style: Style::Modern, strength: Strength::Calm, glass: Default::default(), settings: String::new() });
            } else {
                st.server = Some(None);
            }
            if mode == "preview" {
                let profile = Profile { name: "Laptop".into(), computer: "thinkpad".into(), made: 1_797_120_000, style: Some(Style::Retro), strength: None, glass: None, screens: Vec::new(), settings: String::new(), pictures: Vec::new(), left: vec!["wallpaper".into()] };
                let changes = vec![("Panels", 6), ("Dock", 2), ("Look", 4), ("Plugins", 1)];
                st.preview = Some(Preview { profile, changes });
            }
        }
        st
    }

    /// Do `work` on a thread, saying `busy` meanwhile.
    fn run(&mut self, ctx: &egui::Context, busy: &'static str, work: impl FnOnce() -> Done + Send + 'static) {
        if self.sample || self.busy.is_some() {
            return;
        }
        self.busy = Some(busy);
        self.said = None;
        let (tx, ctx) = (self.tx.clone(), ctx.clone());
        std::thread::spawn(move || {
            let _ = tx.send(work());
            ctx.request_repaint();
        });
    }

    fn refresh(&mut self, ctx: &egui::Context) {
        let Some(Some(server)) = self.server.clone() else { return };
        self.run(ctx, "Reading the server's profiles…", move || Done::List(server.call("GET", "/api/v1/shell-profiles", None).map(|v| entries(&v))));
    }

    /// Opens a profile to preview against the setup now.
    fn open(&mut self, p: Profile, s: &Settings, screens: &[String]) {
        let new = p.applied(s, screens, &profile::pictures_dir());
        let changes = profile::changes(s, look_now(), &new, (p.style, p.strength, p.glass));
        self.preview = Some(Preview { profile: p, changes });
    }
}

impl SettingsApp {
    /// What the thread finished.
    fn profiles_done(&mut self, ctx: &egui::Context) {
        while let Ok(done) = self.profiles.rx.try_recv() {
            let st = &mut self.profiles;
            st.busy = None;
            match done {
                Done::Paired(server) => {
                    st.server = Some(server);
                    st.refresh(ctx);
                }
                Done::List(list) => st.list = Some(list),
                Done::Opened(Ok(p)) => {
                    let screens = self.screens.clone();
                    self.profiles.open(p, &self.s, &screens);
                }
                Done::Opened(Err(e)) | Done::Exported(Err(e)) | Done::Saved(Err(e)) | Done::Deleted(Err(e)) => st.said = Some((e, true)),
                Done::Exported(Ok(name)) => st.said = Some((format!("Exported {name}."), false)),
                Done::Saved(Ok(name)) => {
                    st.said = Some((format!("Saved {name} to Burrow Bubble."), false));
                    st.refresh(ctx);
                }
                Done::Deleted(Ok(())) => st.refresh(ctx),
            }
        }
    }

    /// The file picker chose where to export a profile.
    pub(super) fn export_profile(&mut self, ctx: &egui::Context, path: std::path::PathBuf) {
        let (s, screens, name, look) = (self.s.clone(), self.screens.clone(), self.profiles.name.clone(), look_now());
        self.profiles.run(ctx, "Exporting…", move || {
            let p = Profile::capture(&s, &name, &profile::this_computer(), &screens, look, now());
            Done::Exported(p.write(&path).map(|_| p.name))
        });
    }

    /// The file picker chose a profile to import.
    pub(super) fn import_profile(&mut self, ctx: &egui::Context, path: std::path::PathBuf) {
        self.profiles.run(ctx, "Opening…", move || Done::Opened(Profile::read(&path)));
    }

    /// Applies the profile previewed, keeping the setup it replaces for Undo.
    fn apply_profile(&mut self) {
        let Some(pv) = self.profiles.preview.take() else { return };
        if self.profiles.sample {
            return;
        }
        let dir = profile::pictures_dir();
        let backup = Backup::of(&self.s, look_now(), &pv.profile.name, now());
        if let Err(e) = pv.profile.write_pictures(&dir).and_then(|_| backup.save(&Backup::path())) {
            self.profiles.said = Some((e, true));
            return;
        }
        self.s = pv.profile.applied(&self.s, &self.screens, &dir);
        let styled = pv.profile.style.map_or(Ok(()), rivet_look::style::set_desktop).and_then(|_| pv.profile.strength.map_or(Ok(()), rivet_look::style::set_strength)).and_then(|_| pv.profile.glass.map_or(Ok(()), rivet_look::glass::set_desktop));
        profile::tidy_pictures(&dir, &self.s, Some(&backup));
        self.profiles.backup = Some(backup);
        self.profiles.said = Some(match styled {
            Ok(()) => (format!("Applied {}.", pv.profile.name), false),
            Err(e) => (format!("Applied {}, but couldn't change the style: {e}", pv.profile.name), true),
        });
    }

    /// Puts back the setup the last profile replaced.
    fn undo_profile(&mut self) {
        let Some(b) = self.profiles.backup.take() else { return };
        if self.profiles.sample {
            return;
        }
        self.s = b.restored(&self.s);
        let _ = rivet_look::style::set_desktop(b.style).and_then(|_| rivet_look::style::set_strength(b.strength)).and_then(|_| rivet_look::glass::set_desktop(b.glass));
        let _ = std::fs::remove_file(Backup::path());
        profile::tidy_pictures(&profile::pictures_dir(), &self.s, None);
        self.profiles.said = Some((format!("Put back the setup from before {}.", b.applied), false));
    }

    pub(super) fn profiles_page(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        if !self.profiles.started {
            self.profiles.started = true;
            self.profiles.backup = Backup::load(&Backup::path());
            self.profiles.run(&ctx, "Looking for Burrow Bubble…", || Done::Paired(Server::saved()));
        }
        self.profiles_done(&ctx);
        let busy = self.profiles.busy;

        if self.profiles.preview.is_some() {
            self.profile_preview(ui);
        }

        let mut export = false;
        let mut import = false;
        section(ui, "This computer", &mut |ui| {
            rivet_look::prefs::grid(ui, "shell-profile-name", |ui| {
                ui.label("Profile name");
                ui.add(egui::TextEdit::singleline(&mut self.profiles.name).char_limit(profile::MAX_NAME).desired_width(240.0)).accessible_name("Profile name");
                ui.end_row();
            });
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                export = controls::button_if(ui, busy.is_none(), controls::Icon::Download, "Export…").clicked();
                import = controls::button_if(ui, busy.is_none(), controls::Icon::Folder, "Import…").clicked();
            });
            ui.add_space(4.0);
            hint(ui, "Screens, network and idle times stay with each computer.");
        });
        if export {
            let name = profile::file_name(&self.profiles.name);
            let filter = rivet_xdg::portal::Filter::new("Rivet Shell profiles").exts(&[profile::EXT]);
            self.file_picker.ask(super::Want::ExportProfile, rivet_xdg::portal::Ask::save("Export Profile", &name).filter(filter));
        }
        if import {
            let filter = rivet_xdg::portal::Filter::new("Rivet Shell profiles").exts(&[profile::EXT]);
            self.file_picker.ask(super::Want::ImportProfile, rivet_xdg::portal::Ask::open("Import Profile").filter(filter));
        }

        if let Some(b) = self.profiles.backup.clone() {
            let mut undo = false;
            section(ui, "Undo", &mut |ui| {
                ui.horizontal(|ui| {
                    undo = controls::button_if(ui, busy.is_none(), controls::Icon::Reset, "Undo").clicked();
                    ui.label(format!("Puts back your setup from before {} was applied on {}.", b.applied, day(b.made)));
                });
            });
            if undo {
                self.undo_profile();
            }
        }

        self.profiles_server(ui);

        if let Some(b) = busy {
            quiet(ui, b);
        } else if let Some((text, bad)) = &self.profiles.said {
            let col = if *bad { rivet_look::theme::status(&ctx).danger } else { ui.visuals().weak_text_color() };
            ui.add_space(4.0);
            ui.add(egui::Label::new(egui::RichText::new(text).size(12.5).color(col)).wrap());
        }
    }

    /// The profile opened: what applying it changes, with Apply and Cancel.
    fn profile_preview(&mut self, ui: &mut egui::Ui) {
        let Some(pv) = &self.profiles.preview else { return };
        let (mut apply, mut cancel) = (false, false);
        let from = if pv.profile.computer.is_empty() { day(pv.profile.made) } else { format!("From {} · {}", pv.profile.computer, day(pv.profile.made)) };
        section(ui, &format!("Apply {}?", pv.profile.name), &mut |ui| {
            hint(ui, &from);
            ui.add_space(6.0);
            if pv.changes.is_empty() {
                quiet(ui, "It's the same as your setup now.");
            } else {
                rivet_look::prefs::grid(ui, "shell-profile-changes", |ui| {
                    for (area, n) in &pv.changes {
                        ui.label(*area);
                        ui.label(egui::RichText::new(if *n == 1 { "1 setting changes".to_string() } else { format!("{n} settings change") }).color(ui.visuals().weak_text_color()));
                        ui.end_row();
                    }
                });
            }
            if pv.profile.left.iter().any(|k| k == "wallpaper") {
                ui.add_space(4.0);
                hint(ui, "Its wallpaper didn't come with it, so yours stays.");
            }
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                apply = controls::primary(ui, controls::Icon::Check, "Apply").clicked();
                cancel = controls::button(ui, controls::Icon::Off, "Cancel").clicked();
            });
            ui.add_space(4.0);
            hint(ui, "Your setup now is kept, so you can undo this.");
        });
        if apply {
            self.apply_profile();
        } else if cancel {
            self.profiles.preview = None;
        }
    }

    /// Burrow Bubble's profiles, when this computer is paired.
    fn profiles_server(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let st = &mut self.profiles;
        let busy = st.busy;
        let Some(server) = st.server.clone() else { return };
        let Some(server) = server else {
            section(ui, "Burrow Bubble", &mut |ui| quiet(ui, "Pair this computer on the Burrow Bubble page to keep profiles on your server."));
            return;
        };
        let (mut save, mut pull, mut delete, mut ask) = (false, None, None, None);
        let list = st.list.clone();
        let sure = st.sure.clone();
        section(ui, "Burrow Bubble", &mut |ui| {
            save = controls::primary_if(ui, busy.is_none() && !st.name.trim().is_empty(), controls::Icon::Plus, "Save to Burrow Bubble").clicked();
            ui.add_space(8.0);
            match &list {
                None => quiet(ui, "Reading…"),
                Some(Err(e)) => quiet(ui, e),
                Some(Ok(l)) if l.is_empty() => quiet(ui, "No profiles on the server yet."),
                Some(Ok(l)) => {
                    for e in l {
                        controls::rule(ui);
                        ui.horizontal(|ui| {
                            ui.vertical(|ui| {
                                ui.label(egui::RichText::new(&e.name).strong());
                                ui.label(egui::RichText::new(format!("From {} · {}", e.computer, day(e.made))).size(12.0).color(ui.visuals().weak_text_color()));
                            });
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if sure.as_deref() == Some(e.id.as_str()) {
                                    if controls::danger_if(ui, busy.is_none(), "Delete Profile").clicked() {
                                        delete = Some(e.id.clone());
                                    }
                                    if controls::button(ui, controls::Icon::Back, "Keep It").clicked() {
                                        ask = Some(None);
                                    }
                                } else {
                                    if controls::danger_if(ui, busy.is_none(), "Delete").clicked() {
                                        ask = Some(Some(e.id.clone()));
                                    }
                                    if controls::button_if(ui, busy.is_none(), controls::Icon::Download, "Preview").clicked() {
                                        pull = Some(e.id.clone());
                                    }
                                }
                            });
                        });
                    }
                }
            }
        });
        if let Some(a) = ask {
            st.sure = a;
        }
        if save {
            let (s, screens, name, look, server) = (self.s.clone(), self.screens.clone(), self.profiles.name.clone(), look_now(), server.clone());
            self.profiles.run(&ctx, "Saving to Burrow Bubble…", move || {
                let p = Profile::capture(&s, &name, &profile::this_computer(), &screens, look, now());
                Done::Saved(server.call("POST", "/api/v1/shell-profiles", Some(p.to_json())).map(|_| p.name))
            });
        } else if let Some(id) = pull {
            let server = server.clone();
            self.profiles.run(&ctx, "Downloading…", move || Done::Opened(server.call("GET", &format!("/api/v1/shell-profiles/{id}"), None).and_then(|v| Profile::from_json(&v))));
        } else if let Some(id) = delete {
            self.profiles.sure = None;
            self.profiles.run(&ctx, "Deleting…", move || Done::Deleted(server.call("DELETE", &format!("/api/v1/shell-profiles/{id}"), None).map(|_| ())));
        }
    }
}
