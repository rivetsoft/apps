//! Preferences, Rivet Cloud: the server this computer is paired with, where the Rivets run,
//! Move My Rivets and Bring Them Back, and the providers on the server, which are installed and
//! signed in to from here once the computer is paired, before the Rivets move.

use crate::gui::App;
use crate::pair_view::PairDraft;
use eframe::egui;
use egui::RichText;
use serde_json::json;

/// A titled card on the page.
type Section<'a> = dyn Fn(&mut egui::Ui, &str, &mut dyn FnMut(&mut egui::Ui)) + 'a;

impl App {
    pub(crate) fn cloud_page(&mut self, ui: &mut egui::Ui) {
        let weak = ui.visuals().weak_text_color();
        let card = ui.visuals().faint_bg_color;
        let hint = |ui: &mut egui::Ui, text: &str| {
            ui.add(egui::Label::new(RichText::new(text).small().color(weak)).wrap());
        };
        let section = |ui: &mut egui::Ui, title: &str, body: &mut dyn FnMut(&mut egui::Ui)| {
            ui.label(RichText::new(title).strong().size(14.5));
            ui.add_space(4.0);
            egui::Frame::NONE.fill(card).corner_radius(rivet_look::theme::r_md()).inner_margin(egui::Margin::symmetric(18, 16)).show(ui, |ui| {
                ui.set_width(ui.available_width());
                body(ui);
            });
            ui.add_space(22.0);
        };
        ui.label(RichText::new("Rivet Cloud").size(20.0).strong());
        hint(ui, "Run your Rivets on your own server, even while this computer sleeps.");
        ui.add_space(14.0);

        let server = self.cloud.server.clone();
        let on_cloud = self.settings.on_cloud;
        let working = self.cloud.working.clone();
        let online = self.cloud.online == Some(true);
        let here = self.settings.desk.rivets.len();
        let (mut pair, mut move_up, mut back, mut use_it) = (false, false, false, false);
        let mut address = std::mem::take(&mut self.cloud.address);
        let mut pair_device = std::mem::take(&mut self.cloud.pair_device);
        let mut changed = None;
        section(ui, "Server", &mut |ui| match &server {
            Some(s) => {
                ui.label(format!("Paired with {} as {}.", s.url, s.device_name));
                ui.add_space(4.0);
                changed = address.show(ui, &s.url);
                if on_cloud && address.forgetting() {
                    hint(ui, "Your Rivets run on this server. Forgetting it leaves them there, and the copy this computer kept when they moved stays in its riveting.moved folder.");
                }
                pair_device.show(ui, &s.url);
            }
            None => {
                ui.label("This computer isn't paired with a server.");
                ui.add_space(6.0);
                pair = ui.button("Pair This Computer…").clicked();
            }
        });
        section(ui, "Where Rivets run", &mut |ui| {
            if let Some(w) = &working {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label(w);
                });
                return;
            }
            if on_cloud {
                ui.label("On Rivet Cloud.");
                ui.add_space(6.0);
                back = ui.add_enabled(online, egui::Button::new("Bring Them Back")).clicked();
                ui.add_space(2.0);
                hint(ui, "Brings every Rivet, chat and memory back here, and the server keeps its copy aside.");
                return;
            }
            ui.label("On this computer.");
            ui.add_space(6.0);
            if here == 0 {
                use_it = ui.add_enabled(server.is_some(), egui::Button::new("Use the Server's Rivets")).clicked();
                ui.add_space(2.0);
                hint(ui, "This computer has no Rivets of its own, so the window shows the server's.");
            } else {
                move_up = ui.add_enabled(server.is_some(), egui::Button::new("Move My Rivets")).clicked();
                ui.add_space(2.0);
                hint(ui, "Sends every Rivet, chat and memory to the server, and this computer keeps its copy aside.");
            }
        });
        if server.is_some() {
            self.providers_section(ui, &section, &hint);
            self.cloud_integrations(ui, &section, &hint);
        }
        self.cloud.address = address;
        self.cloud.pair_device = pair_device;
        match changed {
            Some(rivet_cloud_client::ui::address::Change::Server(_)) => self.server_moved(),
            Some(rivet_cloud_client::ui::address::Change::Forgotten) => self.server_forgotten(),
            None => {}
        }
        if pair {
            self.cloud.pair = Some(PairDraft::new(""));
        }
        if move_up {
            self.move_to_cloud();
        }
        if back {
            self.bring_back();
        }
        if use_it {
            self.switch(true);
        }
    }

    /// This computer's integrations beside the server's: each moves on the person's click, and
    /// its key goes with it only from Move With Key or Send Key.
    fn cloud_integrations(&mut self, ui: &mut egui::Ui, section: &Section, hint: &dyn Fn(&mut egui::Ui, &str)) {
        if self.integrations.list.is_empty() {
            return;
        }
        if self.cloud.integrations.is_none() && !self.cloud.reading_integrations && self.cloud.online == Some(true) {
            self.cloud.read_integrations(&self.ctx);
        }
        let listing = self.cloud.integrations.clone();
        let reading = self.cloud.reading_integrations;
        let mine = self.integrations.list.clone();
        let mut chosen: Option<(serde_json::Value, bool)> = None;
        section(ui, "Integrations on the server", &mut |ui| {
            hint(ui, "Your Rivets on the server reach only the integrations added there. A key goes only when you send it, and the server keeps it encrypted.");
            ui.add_space(8.0);
            let Some(listing) = &listing else {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label("Reading the server's integrations…");
                });
                return;
            };
            if let Some(why) = listing["error"].as_str() {
                hint(ui, why);
                return;
            }
            if let Some(note) = listing["note"].as_str() {
                hint(ui, note);
                ui.add_space(6.0);
            }
            let keys = listing["keys"].as_bool() == Some(true);
            let entry = |id: &str| listing["catalog"].as_array().into_iter().flatten().find(|e| e["id"] == id).cloned().unwrap_or_default();
            let there = |id: &str| listing["added"].as_array().into_iter().flatten().find(|x| x["id"] == id).cloned();
            for i in &mine {
                let e = entry(&i.entry);
                let needs_key = e["key"].as_str().is_some_and(|k| !k.is_empty()) && i.key_ref.is_empty();
                ui.horizontal(|ui| {
                    ui.label(RichText::new(&i.name).strong());
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.add_enabled_ui(!reading, |ui| match there(&i.id) {
                            Some(x) if x["key"] == true || !needs_key => {
                                ui.label("On the server");
                            }
                            Some(_) if keys => {
                                if ui.button("Send Key").on_hover_text(format!("Sends {}'s key from this computer's keyring", i.name)).clicked() {
                                    chosen = Some((rivet_integrations::record::to_json(i), true));
                                }
                            }
                            Some(_) => {
                                ui.label("On the server, without its key");
                            }
                            None if e["here"] != true => {
                                ui.label(RichText::new("Stays on this computer").weak()).on_hover_text("It signs in here, so it can't run on the server yet.");
                            }
                            None => {
                                if needs_key && keys && ui.button("Move With Key").clicked() {
                                    chosen = Some((rivet_integrations::record::to_json(i), true));
                                }
                                if ui.button("Move").on_hover_text("Adds it on the server without its key").clicked() {
                                    chosen = Some((rivet_integrations::record::to_json(i), false));
                                }
                            }
                        });
                    });
                });
            }
            if !keys {
                ui.add_space(6.0);
                hint(ui, "The server can't keep keys until its owner sets RIVET_CLOUD_SECRET_KEY.");
            }
        });
        if let Some((record, send_key)) = chosen {
            self.cloud.move_integration(&self.ctx, record, send_key);
        }
    }

    /// The providers on the server: Install, Sign In (with the code a provider asks for) and
    /// Sign Out.
    fn providers_section(&mut self, ui: &mut egui::Ui, section: &Section, hint: &dyn Fn(&mut egui::Ui, &str)) {
        let engines = self.cloud.engines.clone();
        let signing = self.cloud.signing.clone();
        let mut codes = std::mem::take(&mut self.cloud.codes);
        let online = self.cloud.online == Some(true);
        let down = if self.cloud.online == Some(false) { self.cloud.down.clone() } else { None };
        let mut calls: Vec<(&'static str, String, Option<serde_json::Value>)> = Vec::new();
        section(ui, "Providers on the server", &mut |ui| {
            if let Some(why) = &down {
                hint(ui, why);
                ui.add_space(6.0);
            }
            if engines.is_empty() {
                hint(ui, "The server hasn't said which providers it has yet.");
                return;
            }
            for (n, e) in engines.iter().enumerate() {
                let id = e["id"].as_str().unwrap_or_default().to_string();
                let name = e["name"].as_str().unwrap_or(&id).to_string();
                if n > 0 {
                    ui.separator();
                }
                ui.horizontal(|ui| {
                    ui.label(RichText::new(&name).strong());
                    let state = if e["installing"] == true {
                        "Installing…".to_string()
                    } else if e["installed"] != true {
                        "Not installed".to_string()
                    } else if signing.contains_key(&id) || e["signing_in"] == true {
                        "Signing in…".to_string()
                    } else if e["signed_in"] == true {
                        "Signed in".to_string()
                    } else {
                        "Not signed in".to_string()
                    };
                    ui.label(RichText::new(state).color(ui.visuals().weak_text_color()));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.add_enabled_ui(online, |ui| {
                            if e["installing"] == true {
                            } else if e["installed"] != true {
                                if ui.button("Install").clicked() {
                                    calls.push(("POST", format!("/api/v1/riveting/engines/{id}/install"), None));
                                }
                            } else if e["signed_in"] == true {
                                if ui.button("Sign Out").clicked() {
                                    calls.push(("DELETE", format!("/api/v1/riveting/engines/{id}/sign-in"), None));
                                }
                            } else if !signing.contains_key(&id) && ui.button("Sign In").clicked() {
                                calls.push(("POST", format!("/api/v1/riveting/engines/{id}/sign-in"), None));
                            }
                        });
                    });
                });
                let Some(s) = signing.get(&id) else { continue };
                if let Some(url) = s["url"].as_str() {
                    ui.horizontal_wrapped(|ui| {
                        ui.label("Open");
                        ui.hyperlink_to(rivet_team::desk::short(url, 60), url);
                        ui.label("and sign in with your account.");
                        if ui.small_button("Copy Link").clicked() {
                            ui.ctx().copy_text(url.to_string());
                        }
                    });
                }
                if let Some(code) = s["code"].as_str() {
                    ui.horizontal(|ui| {
                        ui.label("Then enter this code there:");
                        ui.label(RichText::new(code).monospace().strong());
                    });
                }
                if s["needs_code"] == true {
                    let typed = codes.entry(id.clone()).or_default();
                    ui.horizontal(|ui| {
                        ui.add(egui::TextEdit::singleline(typed).hint_text("The code the page shows").desired_width(240.0));
                        if ui.add_enabled(!typed.trim().is_empty(), egui::Button::new("Send Code")).clicked() {
                            calls.push(("POST", format!("/api/v1/riveting/engines/{id}/sign-in/code"), Some(json!({ "code": typed.trim() }))));
                            typed.clear();
                        }
                    });
                }
            }
        });
        self.cloud.codes = codes;
        for (method, path, body) in calls {
            self.cloud.call(&self.ctx, method, path, body);
        }
    }
}
