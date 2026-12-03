//! The Rivet Cloud page: whether this computer is paired and with whom, pairing and the
//! connection's actions, and for each installed app that syncs, its switches, its last sync and
//! which of its things AI can read. Every switch goes through rivet-cloud-client, the same ones
//! each app's Preferences turn, so the page never reads an app's own files.

use std::sync::mpsc::{Receiver, channel};
use std::time::{Duration, SystemTime};

use eframe::egui::{self, RichText};
use rivet_cloud_client::apps::{self, App, Part};
use rivet_cloud_client::ui::Pairing;
use rivet_cloud_client::{Server, ai, settings, status};
use rivet_look::fonts;
use rivet_look::theme::status as colors;

/// Who the server says this computer signs in as.
#[derive(Clone)]
struct Me {
    person: String,
    device: String,
}

/// For screenshots: each app's switches and last sync, made up.
struct Sample {
    switches: Vec<(&'static str, Option<bool>, bool)>,
}

pub struct CloudPage {
    pairing: Pairing,
    /// What the server said for this address, or why it couldn't be asked.
    me: Option<(String, Result<Me, String>)>,
    me_rx: Option<Receiver<(String, Result<Me, String>)>>,
    /// The apps that sync and are installed: None until looked for.
    installed: Option<Vec<App>>,
    installed_rx: Option<Receiver<Vec<App>>>,
    ai: ai::Shared,
    /// The address the AI switches were asked of.
    ai_for: Option<String>,
    error: Option<String>,
    sample: Option<Sample>,
}

impl CloudPage {
    pub fn new(ctx: &egui::Context) -> CloudPage {
        let c = ctx.clone();
        CloudPage { pairing: Pairing::new(), me: None, me_rx: None, installed: None, installed_rx: None, ai: ai::Shared::new(Some(std::sync::Arc::new(move || c.request_repaint())), None), ai_for: None, error: None, sample: None }
    }

    /// For screenshots: RIVET_WELCOME_CLOUD=none a computer not paired, =bare paired with none
    /// of the apps that sync installed, anything else paired with every one of them.
    pub fn sample() -> CloudPage {
        let mode = std::env::var("RIVET_WELCOME_CLOUD").unwrap_or_default();
        let paired = mode != "none";
        let mut access = ai::Access::sample("notes", true, &[("Notes", true, false), ("Journal", false, false)]);
        let more = ai::Access::sample("calendar", false, &[("Personal", true, false), ("Work", false, false)]);
        access.apps.extend(more.apps);
        access.items.extend(more.items);
        access.apps.insert("bookmarks".into(), ai::Switch { on: false, set: false });
        CloudPage {
            pairing: Pairing::sample(paired),
            me: paired.then(|| ("https://cloud.example.org".to_string(), Ok(Me { person: "Sam Rivera".into(), device: "Latitude".into() }))),
            me_rx: None,
            installed: Some(if mode == "bare" { Vec::new() } else { apps::ALL.to_vec() }),
            installed_rx: None,
            ai: ai::Shared::sample(access),
            ai_for: Some("https://cloud.example.org".into()),
            error: None,
            sample: Some(Sample { switches: vec![("rivet-bookmarks", Some(true), false), ("rivet-calendar", Some(true), false), ("rivet-notes", Some(true), true), ("rivet-edit", None, false), ("rivet-terminal", None, true)] }),
        }
    }

    /// Asks again what isn't known yet, or has changed: the apps installed, who the server says
    /// this is, and the AI switches.
    fn look(&mut self, ctx: &egui::Context, url: Option<&str>) {
        if self.sample.is_some() {
            return;
        }
        if let Some(rx) = &self.installed_rx
            && let Ok(list) = rx.try_recv()
        {
            self.installed = Some(list);
            self.installed_rx = None;
        }
        if self.installed.is_none() && self.installed_rx.is_none() {
            let (tx, rx) = channel();
            let ctx = ctx.clone();
            std::thread::spawn(move || {
                let _ = tx.send(apps::ALL.into_iter().filter(|a| rivet_install::local::find(a.bin).is_some()).collect());
                ctx.request_repaint();
            });
            self.installed_rx = Some(rx);
        }
        if let Some(rx) = &self.me_rx
            && let Ok(me) = rx.try_recv()
        {
            self.me = Some(me);
            self.me_rx = None;
        }
        let Some(url) = url else { return };
        if self.me.as_ref().is_none_or(|(u, _)| u != url) && self.me_rx.is_none() {
            self.ask_me(ctx);
        }
        if self.ai_for.as_deref() != Some(url) {
            self.ai_for = Some(url.to_string());
            self.ai.refresh();
        }
    }

    fn ask_me(&mut self, ctx: &egui::Context) {
        let (tx, rx) = channel();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let Some(server) = Server::saved() else { return };
            let r = server.call("GET", "/api/v1/me", None).map(|v| Me { person: v["person"]["name"].as_str().unwrap_or_default().to_string(), device: v["device"]["name"].as_str().unwrap_or_default().to_string() });
            let _ = tx.send((server.url, r));
            ctx.request_repaint();
        });
        self.me_rx = Some(rx);
    }

    pub fn show(&mut self, ui: &mut egui::Ui) {
        let v = ui.visuals().clone();
        let weak = |t: &str| RichText::new(t).font(fonts::ui_font(12.0)).color(v.weak_text_color());
        let url = self.pairing.server().map(str::to_string);
        self.look(ui.ctx(), url.as_deref());
        if self.sample.is_none() {
            // A switch turned in an app's Preferences shows here too.
            ui.ctx().request_repaint_after(Duration::from_secs(2));
        }
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            let w = ui.available_width().min(680.0);
            let pad = ((ui.available_width() - w) / 2.0).max(0.0);
            ui.horizontal_top(|ui| {
                ui.add_space(pad);
                ui.vertical(|ui| {
                    ui.set_width(w);
                    let mut paired = None;
                    super::section(ui, "Rivet Cloud", 0, |ui| {
                        if !self.pairing.server().is_some() {
                            ui.label(weak("Rivet Cloud is a server you host yourself. Pair this computer with it to keep your apps the same on every device."));
                            ui.add_space(6.0);
                        }
                        paired = self.pairing.show(ui, "welcome", "For a code, open the server's page on a device that's paired, then choose Pair a Device and Computer.");
                        if let Some(url) = &paired {
                            ui.add_space(6.0);
                            self.connection(ui, url);
                        }
                    });
                    let Some(url) = paired else { return };
                    self.apps(ui, &url);
                });
            });
        });
    }

    /// Whether the server answers, and who it says this is.
    fn connection(&mut self, ui: &mut egui::Ui, url: &str) {
        let v = ui.visuals().clone();
        let small = |t: String| RichText::new(t).font(fonts::ui_font(12.0));
        let me = self.me.as_ref().filter(|(u, _)| u == url).map(|(_, r)| r.clone());
        ui.horizontal_wrapped(|ui| match &me {
            None => {
                ui.add(egui::Spinner::new().size(12.0));
                ui.label(small("Checking the server…".into()).color(v.weak_text_color()));
            }
            Some(Ok(m)) => {
                ui.label(small("●".into()).color(colors(ui.ctx()).success));
                let who = if m.person.is_empty() { "Connected".to_string() } else { format!("Connected as {}", m.person) };
                let device = if m.device.is_empty() { String::new() } else { format!(", on this computer named {}", m.device) };
                ui.label(small(format!("{who}{device}.")));
            }
            Some(Err(e)) => {
                ui.label(small("●".into()).color(colors(ui.ctx()).danger));
                let text = if status::unreachable(e) { format!("{} Apps send their changes when it's back.", status::UNREACHABLE) } else { e.clone() };
                ui.add(egui::Label::new(small(text).color(colors(ui.ctx()).danger)).wrap());
            }
        });
        if matches!(me, Some(Err(_))) && self.me_rx.is_none() && ui.button("Check Again").clicked() && self.sample.is_none() {
            self.ask_me(ui.ctx());
        }
    }

    /// Each installed app that syncs, with its switches.
    fn apps(&mut self, ui: &mut egui::Ui, url: &str) {
        let v = ui.visuals().clone();
        let weak = |t: &str| RichText::new(t).font(fonts::ui_font(12.0)).color(v.weak_text_color());
        let Some(list) = self.installed.clone() else {
            ui.horizontal(|ui| {
                ui.add(egui::Spinner::new().size(14.0));
                ui.label(weak("Looking for the apps that sync…"));
            });
            return;
        };
        if list.is_empty() {
            super::section(ui, "Apps", 1, |ui| {
                ui.label("No app that syncs is installed yet. Install Rivet Notes, Calendar, Bookmarks, Edit or Terminal on the Apps page.");
            });
            return;
        }
        if let Some(e) = &self.error {
            ui.label(RichText::new(e).color(v.error_fg_color));
        }
        for (i, app) in list.iter().enumerate() {
            super::section(ui, app.name, i + 1, |ui| {
                ui.spacing_mut().item_spacing.y = 4.0;
                if let Some(data) = app.data {
                    let switch = match &self.sample {
                        Some(s) => s.switches.iter().find(|(id, ..)| *id == app.id).and_then(|(_, d, _)| *d),
                        None => apps::switch(app.id),
                    };
                    match switch {
                        Some(mut on) => {
                            if ui.checkbox(&mut on, data.label).changed() && self.sample.is_none() {
                                self.error = apps::set(app.id, on).err();
                            }
                        }
                        None => {
                            ui.add_enabled(false, egui::Checkbox::new(&mut apps::on(app), data.label));
                            ui.label(weak(&format!("Update {} and open it once to turn this on or off here.", app.name)));
                        }
                    }
                    ui.label(weak(data.what));
                    if switch.unwrap_or(false) {
                        self.last(ui, app, Part::Data);
                    }
                    ui.add_space(6.0);
                }
                if app.settings {
                    let mut on = match &self.sample {
                        Some(s) => s.switches.iter().any(|(id, _, set)| *id == app.id && *set),
                        None => settings::is_on(app.id),
                    };
                    if ui.checkbox(&mut on, "Sync settings").changed() && self.sample.is_none() {
                        self.error = if on { settings::turn_on(app.id, url) } else { settings::turn_off(app.id) }.err();
                    }
                    ui.label(weak("Its look, fonts and keys. Turning it on takes the settings already on the server."));
                    if on {
                        self.last(ui, app, Part::Settings);
                    }
                    ui.add_space(6.0);
                }
                if let Some(name) = app.ai {
                    self.ai_switches(ui, app, name);
                }
            });
        }
        ui.label(weak("Each app has these switches too. An app that's open takes a change at its next sync."));
    }

    /// When the last sync was, or its error.
    fn last(&self, ui: &mut egui::Ui, app: &App, part: Part) {
        let v = ui.visuals().clone();
        let small = |t: String| RichText::new(t).font(fonts::ui_font(12.0));
        let now = SystemTime::now();
        let last = match &self.sample {
            Some(_) => Some(apps::Last { at: now - Duration::from_secs(if part == Part::Data { 150 } else { 40 * 60 }), result: Ok(if app.id == "rivet-notes" && part == Part::Data { "Synced 2 vaults.".into() } else { "Up to date.".into() }) }),
            None => apps::last(app.id, part),
        };
        let line = match last {
            None => small("Not synced yet.".into()).color(v.weak_text_color()),
            Some(apps::Last { at, result: Ok(said) }) => small(format!("Last synced {}. {said}", status::ago(at, now))).color(v.weak_text_color()),
            Some(apps::Last { result: Err(e), .. }) => small(format!("Couldn't sync: {e}")).color(v.error_fg_color),
        };
        ui.add(egui::Label::new(line).wrap());
    }

    /// The app's switch for AI, and one for each of its things the server lists.
    fn ai_switches(&self, ui: &mut egui::Ui, app: &App, name: &str) {
        rivet_cloud_client::ui::ai::app_switch(ui, &self.ai, name);
        let items = self.ai.access().and_then(|a| a.items.get(name).cloned()).unwrap_or_default();
        if items.is_empty() {
            return;
        }
        ui.indent((app.id, "ai-items"), |ui| {
            ui.visuals_mut().indent_has_left_vline = false;
            for item in &items {
                ui.horizontal(|ui| {
                    ui.label(&item.name);
                    rivet_cloud_client::ui::ai::item_switch(ui, &self.ai, name, &item.id);
                });
            }
        });
    }
}
