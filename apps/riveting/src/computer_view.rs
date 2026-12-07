//! The Computer section of a Rivet's page: its own computer on or off, its state and limits,
//! the folder the person shares with it, and its screen, a terminal or its files. Anything that asks
//! Podman or Docker, or the folder picker, runs on a thread of its own.

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use eframe::egui::{self, RichText, Sense, Vec2};
use rivet_computer::{Computer, Settings, Shared, State};

use crate::desk::Rivet;
use crate::gui::{App, disclosure};

/// What the section keeps between frames: a folder the picker chose, and the last problem.
#[derive(Clone, Default)]
pub struct ComputerUi {
    picked: Arc<Mutex<Option<PathBuf>>>,
    note: Arc<Mutex<String>>,
    /// The shared folder as last checked, and why it can't be shared when it is hidden from AI
    /// (empty when it can).
    hidden: Arc<Mutex<Option<(PathBuf, String)>>>,
}

impl ComputerUi {
    /// For screenshots: `path` shared and found hidden from AI.
    pub(crate) fn sample_hidden(&self, path: &std::path::Path) {
        if let Ok(mut h) = self.hidden.lock() {
            *h = Some((path.to_path_buf(), rivet_computer::hidden_from_ai(path)));
        }
    }
}

const CPUS: [u32; 4] = [1, 2, 4, 8];
const MEMORY_GB: [u32; 5] = [1, 2, 4, 8, 16];
const DISK_GB: [u32; 5] = [5, 10, 20, 50, 100];

impl App {
    /// Draws the section. Returns the Rivet's new computer settings when the person changed them.
    pub(crate) fn computer_section(&mut self, ui: &mut egui::Ui, r: &Rivet, cu: &ComputerUi) -> Option<Settings> {
        let weak = ui.visuals().weak_text_color();
        let hint = |ui: &mut egui::Ui, text: &str| {
            ui.add(egui::Label::new(RichText::new(text).small().color(weak)).wrap());
        };
        let runtime = match self.computers.runtime() {
            None => {
                hint(ui, "Looking for Podman or Docker…");
                return None;
            }
            Some(None) => {
                hint(ui, rivet_computer::MISSING);
                return None;
            }
            Some(Some(runtime)) => runtime,
        };
        let mut c = r.computer.clone();
        if let Some(path) = cu.picked.lock().ok().and_then(|mut p| p.take()) {
            c.shared = Some(Shared { path, writable: c.shared.as_ref().is_some_and(|s| s.writable) });
        }
        ui.checkbox(&mut c.on, format!("Give {} a computer of its own", r.name));
        hint(ui, &format!("{} works in a Linux container on this computer, with a shell, files and the internet. Nothing else of yours is in it.", r.name));
        if !c.on {
            return (c != r.computer).then_some(c);
        }
        ui.add_space(10.0);
        let state = self.computers.state(&r.id);
        ui.horizontal(|ui| {
            let (color, text) = match state {
                Some(State::Awake) => (rivet_look::theme::status(ui.ctx()).success, "On".to_string()),
                Some(State::Asleep) => (weak, format!("Asleep. It wakes when {} uses it.", r.name)),
                _ => (weak, format!("It's made the first time {} uses it.", r.name)),
            };
            let (dot, _) = ui.allocate_exact_size(Vec2::splat(12.0), Sense::hover());
            ui.painter().circle_filled(dot.center(), 4.0, color);
            ui.label(text);
        });
        ui.add_space(8.0);
        let made = matches!(state, Some(State::Awake | State::Asleep));
        let mut watch = None;
        // One under the other and as wide as the section, since three side by side don't fit.
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 6.0;
            let wide = Vec2::new(ui.available_width(), 28.0);
            let computer = Computer::new(runtime, &r.id, c.clone());
            // Watching never wakes or makes the computer: the viewer says when it's asleep.
            if ui.add(egui::Button::new("Watch Screen").min_size(wide)).clicked() && !self.checking {
                watch = Some(computer.clone());
            }
            if ui.add_enabled(made, egui::Button::new("Open Terminal").min_size(wide)).clicked() && !self.checking {
                let (computer, note) = (computer.clone(), cu.note.clone());
                std::thread::spawn(move || {
                    let result = computer.wake().and_then(|_| {
                        let shell = computer.shell_command();
                        let rivet_terminal = std::process::Command::new("rivet-terminal").arg("-e").args(&shell).stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).spawn();
                        if rivet_terminal.is_ok() { Ok(()) } else { rivet_xdg::launch::run_shell(&shell.join(" "), None, true) }
                    });
                    tell(&note, result.err());
                });
            }
            if ui.add_enabled(made, egui::Button::new("Show Files").min_size(wide)).clicked() && !self.checking {
                let note = cu.note.clone();
                std::thread::spawn(move || {
                    let result = match computer.home_on_disk() {
                        Some(p) => rivet_xdg::launch::open_url(&format!("file://{}", p.display())),
                        None => Err("Its files are kept where only the system can open them. Open Terminal to look at them.".to_string()),
                    };
                    tell(&note, result.err());
                });
            }
        });
        if let Some(computer) = watch {
            self.watch_screen(r, Box::new(crate::screen::Local::new(computer, &r.name)));
        }
        if let Some(note) = cu.note.lock().ok().map(|n| n.clone()).filter(|n| !n.is_empty()) {
            ui.add_space(4.0);
            ui.label(RichText::new(note).color(rivet_look::theme::status(ui.ctx()).danger));
        }
        if !made {
            hint(ui, &format!("Open Terminal and Show Files work once {} has used its computer.", r.name));
        }
        // Its size, network and shared folder, folded away until wanted.
        ui.add_space(6.0);
        if disclosure(ui, self.computer_advanced, RichText::new("Advanced"), ui.visuals().strong_text_color()).clicked() {
            self.computer_advanced = !self.computer_advanced;
        }
        if self.computer_advanced {
            ui.add_space(6.0);
            egui::Grid::new("riveting-computer").num_columns(2).spacing([12.0, 10.0]).min_col_width(80.0).show(ui, |ui| {
                ui.label("Processors");
                egui::ComboBox::from_id_salt("riveting-computer-cpus").selected_text(c.cpus.to_string()).width(120.0).show_ui(ui, |ui| {
                    for n in CPUS {
                        ui.selectable_value(&mut c.cpus, n, n.to_string());
                    }
                });
                ui.end_row();
                ui.label("Memory");
                egui::ComboBox::from_id_salt("riveting-computer-memory").selected_text(format!("{} GB", c.memory_mb / 1024)).width(120.0).show_ui(ui, |ui| {
                    for gb in MEMORY_GB {
                        ui.selectable_value(&mut c.memory_mb, gb * 1024, format!("{gb} GB"));
                    }
                });
                ui.end_row();
                ui.label("Disk");
                egui::ComboBox::from_id_salt("riveting-computer-disk").selected_text(format!("{} GB", c.disk_gb)).width(120.0).show_ui(ui, |ui| {
                    for gb in DISK_GB {
                        ui.selectable_value(&mut c.disk_gb, gb, format!("{gb} GB"));
                    }
                });
                ui.end_row();
            });
            ui.add_space(8.0);
            ui.label("Network");
            ui.checkbox(&mut c.network, "Can use the internet");
            ui.add_enabled_ui(c.network, |ui| ui.checkbox(&mut c.host, "Can reach programs running on this computer"));
            ui.add_space(8.0);
            ui.label("Shared folder");
            let shown = c.shared.as_ref().map(|s| s.path.display().to_string()).unwrap_or_else(|| "None".into());
            ui.add(egui::Label::new(RichText::new(shown).color(weak)).truncate());
            ui.horizontal(|ui| {
                if ui.button("Choose…").clicked() && !self.checking {
                    let picked = cu.picked.clone();
                    std::thread::spawn(move || {
                        if let Ok(paths) = rivet_xdg::portal::ask(&rivet_xdg::portal::Ask::folder("Share a Folder"), "")
                            && let (Some(p), Ok(mut slot)) = (paths.into_iter().next(), picked.lock())
                        {
                            *slot = Some(p);
                        }
                    });
                }
                if c.shared.is_some() && ui.button("Stop Sharing").clicked() {
                    c.shared = None;
                }
            });
            if let Some(s) = &c.shared {
                let known = cu.hidden.lock().ok().and_then(|h| h.clone()).filter(|(p, _)| *p == s.path);
                match known {
                    Some((_, why)) if !why.is_empty() => {
                        ui.add(egui::Label::new(RichText::new(why).color(rivet_look::theme::status(ui.ctx()).danger)).wrap());
                    }
                    Some(_) => {}
                    None if !self.checking => {
                        let (hidden, settings, ctx) = (cu.hidden.clone(), Settings { shared: Some(s.clone()), ..Settings::default() }, ui.ctx().clone());
                        if let Ok(mut h) = hidden.lock() {
                            *h = Some((s.path.clone(), String::new()));
                        }
                        std::thread::spawn(move || {
                            let why = settings.check_shared().err().unwrap_or_default();
                            if let (Ok(mut h), Some(s)) = (hidden.lock(), settings.shared) {
                                *h = Some((s.path, why));
                            }
                            ctx.request_repaint();
                        });
                    }
                    None => {}
                }
            }
            if let Some(s) = c.shared.as_mut() {
                egui::ComboBox::from_id_salt("riveting-computer-shared").selected_text(if s.writable { "Can change it" } else { "Read only" }).width(160.0).show_ui(ui, |ui| {
                    ui.selectable_value(&mut s.writable, false, "Read only");
                    ui.selectable_value(&mut s.writable, true, "Can change it");
                });
            }
            ui.add_space(4.0);
            hint(ui, &format!("Changes apply the next time {} uses its computer. Its home folder stays, with what it installed there.", r.name));
        }
        (c != r.computer).then_some(c)
    }
}

fn tell(note: &Mutex<String>, problem: Option<String>) {
    if let Ok(mut n) = note.lock() {
        *n = problem.unwrap_or_default();
    }
}
