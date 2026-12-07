//! The Computer section of a Rivet's page while the Rivets run on Rivet Cloud: the Rivet's
//! computer is the server's (beside it, in the owner's Incus or at Boat), so this shows what the
//! server says about it and sends each change there. The server keeps a size within its limits.

use eframe::egui::{self, RichText, Sense, Vec2};
use rivet_computer::Settings;
use rivet_computer::mcp::Listed;
use serde_json::Value;

use crate::desk::Rivet;
use crate::gui::{App, disclosure};

const CPUS: [u32; 4] = [1, 2, 4, 8];
const MEMORY_GB: [u32; 5] = [1, 2, 4, 8, 16];

/// Where the server's computers run, in the words that follow "a computer of its own".
fn place(wher: &str) -> &'static str {
    match wher {
        "boat" => "at Boat",
        "incus" => "in the server's Incus",
        _ => "on your Rivet Cloud server",
    }
}

/// Memory in gigabytes: "4 GB", or "1.5 GB" for a limit between the sizes offered.
fn gb(mb: u32) -> String {
    if mb.is_multiple_of(1024) { format!("{} GB", mb / 1024) } else { format!("{:.1} GB", mb as f32 / 1024.0) }
}

/// Where a computer at Boat stands with Boat's 14 days, as the web app says it.
fn boat_line(c: &Value) -> String {
    let history = if c["history"].as_bool() == Some(true) { " Boat keeps a 7-day history of what it prints until the owner makes it again." } else { "" };
    let line = match (c["keep_alive"].as_bool() == Some(true), c["kept"].as_i64()) {
        (false, _) => "At Boat, which may remove it after 14 days unused.".to_string(),
        (true, None) => "At Boat. Woken for a minute every 10 days unused, which Boat bills for.".to_string(),
        (true, Some(at)) => {
            let day = chrono::DateTime::from_timestamp(at, 0).map(|d| d.with_timezone(&chrono::Local).format("%b %-d").to_string()).unwrap_or_default();
            format!("At Boat. Last kept alive {day}; Boat bills for that minute.")
        }
    };
    line + history
}

impl App {
    /// The tools a Rivet's computer on the server listed last, or None when it never has.
    pub(crate) fn server_computer_tools(&self, rivet: &str) -> Option<Vec<Listed>> {
        let text = |v: &Value| v.as_str().unwrap_or_default().to_string();
        let tools = self.cloud.rivet_computers.get(rivet)?["tools"].as_array()?;
        Some(tools.iter().map(|t| Listed { app: text(&t["app"]), name: text(&t["name"]), about: text(&t["about"]) }).collect())
    }

    /// Draws the section. Returns the Rivet's new computer settings when the person changed them.
    pub(crate) fn server_computer_section(&mut self, ui: &mut egui::Ui, r: &Rivet) -> Option<Settings> {
        self.cloud_computers();
        let weak = ui.visuals().weak_text_color();
        let hint = |ui: &mut egui::Ui, text: &str| {
            ui.add(egui::Label::new(RichText::new(text).small().color(weak)).wrap());
        };
        let all = self.cloud.computers.clone();
        let said = self.cloud.rivet_computers.get(&r.id).cloned().unwrap_or(Value::Null);
        let wher = said["where"].as_str().or(all["where"].as_str()).unwrap_or_default().to_string();
        let offline = self.cloud.online != Some(true);
        let mut c = r.computer.clone();
        ui.add_enabled(!offline, egui::Checkbox::new(&mut c.on, format!("Give {} a computer of its own", r.name)));
        hint(ui, &format!("{} works in a Linux computer {}, with a shell, files and the Rivet apps. None of your files are in it.", r.name, place(&wher)));
        if !c.on {
            return (c != r.computer).then_some(c);
        }
        ui.add_space(10.0);
        let danger = rivet_look::theme::status(ui.ctx()).danger;
        let failed = said["failed"].as_str().filter(|f| !f.is_empty());
        ui.horizontal(|ui| {
            let (color, text) = match (failed, said["running"].as_bool()) {
                (Some(_), _) => (danger, "Couldn't start".to_string()),
                (None, Some(true)) => (rivet_look::theme::status(ui.ctx()).success, "On".to_string()),
                _ => (weak, format!("Asleep. It wakes when {} uses it.", r.name)),
            };
            let (dot, _) = ui.allocate_exact_size(Vec2::splat(12.0), Sense::hover());
            ui.painter().circle_filled(dot.center(), 4.0, color);
            ui.label(text);
        });
        if let Some(why) = failed {
            ui.add(egui::Label::new(RichText::new(format!("The server's owner needs to look at it. {why}")).small().color(danger)).wrap());
        }
        ui.add_space(8.0);
        // As the web app offers it: whenever the Rivet has a computer. The viewer says when it's
        // asleep, and watching never wakes it.
        // A terminal and the files are offered only where the server says this device may have
        // them: a computer paired as a phone gets no terminal, and an older server offers neither.
        let (mut watch, mut terminal, mut files) = (false, false, false);
        // One under the other and as wide as the section, since three side by side don't fit.
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 6.0;
            let wide = Vec2::new(ui.available_width(), 28.0);
            watch = ui.add_enabled(!offline, egui::Button::new("Watch Screen").min_size(wide)).clicked();
            terminal = all["terminal"] == true && ui.add_enabled(!offline, egui::Button::new("Open Terminal").min_size(wide)).clicked();
            files = crate::server_files::offered(&all).is_some() && ui.add_enabled(!offline, egui::Button::new("Show Files").min_size(wide)).clicked();
        });
        // Its size and network, folded away until wanted.
        ui.add_space(6.0);
        if disclosure(ui, self.computer_advanced, RichText::new("Advanced"), ui.visuals().strong_text_color()).clicked() {
            self.computer_advanced = !self.computer_advanced;
        }
        if self.computer_advanced {
            ui.add_space(6.0);
            if wher == "boat" {
                // Boat's computers come in the one size the server's owner chose.
                let (mb, cpus) = (said["memory_mb"].as_u64().or(all["memory_mb"].as_u64()).unwrap_or(0), said["cpus"].as_u64().or(all["cpus"].as_u64()).unwrap_or(0));
                ui.label(format!("{cpus} processors and {} of memory", gb(mb as u32)));
                hint(ui, &boat_line(&said));
            } else {
                let most_cpus = all["cpus"].as_u64().map_or(u32::MAX, |n| n as u32);
                let most_mb = all["memory_mb"].as_u64().map_or(u32::MAX, |n| n as u32);
                // What the server gives it now, which is its limit when the setting asks for more.
                let cpus = c.cpus.min(most_cpus);
                let memory_mb = c.memory_mb.min(most_mb);
                ui.add_enabled_ui(!offline, |ui| {
                    egui::Grid::new("riveting-server-computer").num_columns(2).spacing([12.0, 10.0]).min_col_width(80.0).show(ui, |ui| {
                        ui.label("Processors");
                        egui::ComboBox::from_id_salt("riveting-server-computer-cpus").selected_text(cpus.to_string()).width(120.0).show_ui(ui, |ui| {
                            for n in CPUS.into_iter().filter(|n| *n <= most_cpus) {
                                if ui.selectable_label(cpus == n, n.to_string()).clicked() {
                                    c.cpus = n;
                                }
                            }
                        });
                        ui.end_row();
                        ui.label("Memory");
                        egui::ComboBox::from_id_salt("riveting-server-computer-memory").selected_text(gb(memory_mb)).width(120.0).show_ui(ui, |ui| {
                            for gb in MEMORY_GB.into_iter().filter(|gb| gb * 1024 <= most_mb) {
                                if ui.selectable_label(memory_mb == gb * 1024, format!("{gb} GB")).clicked() {
                                    c.memory_mb = gb * 1024;
                                }
                            }
                        });
                        ui.end_row();
                    });
                });
                hint(ui, "The server's owner sets the most a computer gets.");
            }
            ui.add_space(8.0);
            ui.add_enabled(!offline, egui::Checkbox::new(&mut c.network, "Can use the internet"));
            ui.add_space(4.0);
            hint(ui, &format!("Changes apply the next time {} uses its computer. Its home folder stays, with what it installed there.", r.name));
            if let (Some(used), Some(hours)) = (all["hours_used"].as_f64(), all["hours"].as_f64()) {
                hint(ui, &format!("Your Rivets' computers have run {used} of {hours} hours this month."));
            }
        }
        if !self.checking
            && let Some(server) = self.cloud.server.clone()
        {
            if watch {
                self.watch_screen(r, Box::new(crate::screen::OnServer::new(server, &r.id, &r.name)));
            } else if terminal {
                self.open_server_terminal(r, server);
            } else if files {
                self.show_server_files(&r.id);
            }
        }
        (c != r.computer).then_some(c)
    }
}
