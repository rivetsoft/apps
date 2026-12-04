//! The Rivet Cloud page: whether this computer is paired and with whom, pairing and the
//! connection's actions, and for each installed app that syncs, its switches, its last sync and
//! which of its things AI can read. Every switch goes through rivet-cloud-client, the same ones
//! each app's Preferences turn, so the page never reads an app's own files.

use std::sync::mpsc::{Receiver, channel};
use std::time::Duration;

use eframe::egui::{self, RichText};
use rivet_cloud_client::apps::{self, App, Part};
use rivet_cloud_client::ui::page::{self, Page};
use rivet_cloud_client::{Server, ai, settings, status};
use rivet_look::fonts;
use rivet_look::theme::status as colors;

/// Who the server says this computer signs in as.
#[derive(Clone)]
struct Me {
    person: String,
}

/// For screenshots: each app's switches and last sync, made up.
struct Sample {
    switches: Vec<(&'static str, Option<bool>, bool)>,
}

pub struct CloudPage {
    page: Page,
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
        CloudPage { page: Page::new(), me: None, me_rx: None, installed: None, installed_rx: None, ai: ai::Shared::new(Some(std::sync::Arc::new(move || c.request_repaint())), None), ai_for: None, error: None, sample: None }
    }

    /// For screenshots: RIVET_MANAGER_CLOUD=none a computer not paired, =bare paired with none
    /// of the apps that sync installed, anything else paired with every one of them.
    pub fn sample() -> CloudPage {
        let mode = std::env::var("RIVET_MANAGER_CLOUD").unwrap_or_default();
        let paired = mode != "none";
        let mut access = ai::Access::sample("notes", true, &[("Notes", true, false), ("Journal", false, false)]);
        let more = ai::Access::sample("calendar", false, &[("Personal", true, false), ("Work", false, false)]);
        access.apps.extend(more.apps);
        access.items.extend(more.items);
        access.apps.insert("bookmarks".into(), ai::Switch { on: false, set: false });
        CloudPage {
            page: Page::sample(&mode),
            me: paired.then(|| ("https://cloud.example.org".to_string(), Ok(Me { person: "Sam Rivera".into() }))),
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
            let r = server.call("GET", "/api/v1/me", None).map(|v| Me { person: v["person"]["name"].as_str().unwrap_or_default().to_string() });
            let _ = tx.send((server.url, r));
            ctx.request_repaint();
        });
        self.me_rx = Some(rx);
    }

    pub fn show(&mut self, ui: &mut egui::Ui) {
        let url = self.page.server().map(str::to_string);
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
                    let me = url.as_ref().map(|url| self.me.as_ref().filter(|(u, _)| u == url).map(|(_, r)| r.clone()));
                    let asking = self.me_rx.is_some();
                    let again = std::cell::Cell::new(false);
                    // The page's cards, drawn as Manager's; the Server card also says whether the
                    // server answers.
                    let section = |ui: &mut egui::Ui, title: &str, body: &mut dyn FnMut(&mut egui::Ui)| {
                        super::section(ui, title, 0, |ui| {
                            body(ui);
                            if title == "Server"
                                && let Some(me) = &me
                            {
                                ui.add_space(6.0);
                                again.set(connection(ui, me.as_ref(), asking));
                            }
                        });
                    };
                    let app = page::App { id: "manager", why: "Rivet Cloud is a server you host yourself. Pair this computer with it to keep your apps the same on every device.", settings: None, status: None, ai: None };
                    let mut page = std::mem::take(&mut self.page);
                    page.show_with(ui, &section, &app, None, &mut |ui| {
                        if let Some(url) = &url {
                            self.apps(ui, url);
                        }
                    });
                    self.page = page;
                    if again.get() && self.sample.is_none() {
                        self.ask_me(ui.ctx());
                    }
                });
            });
        });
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
                let mut data_on = false;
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
                    data_on = switch.unwrap_or(false);
                    ui.add_space(6.0);
                }
                let mut settings_on = false;
                if app.settings {
                    settings_on = match &self.sample {
                        Some(s) => s.switches.iter().any(|(id, _, set)| *id == app.id && *set),
                        None => settings::is_on(app.id),
                    };
                    let mut on = settings_on;
                    if ui.checkbox(&mut on, "Sync settings").changed() && self.sample.is_none() {
                        self.error = if on { settings::turn_on(app.id, url) } else { settings::turn_off(app.id) }.err();
                    }
                    ui.label(weak("Its look, fonts and keys. Turning it on takes the settings already on the server."));
                    ui.add_space(6.0);
                }
                let status = self.status(app, data_on, settings_on);
                ui.horizontal(|ui| page::status_line(ui, status.as_ref()));
                if let Some(name) = app.ai.filter(|_| data_on) {
                    ui.add_space(6.0);
                    let items: Vec<(String, String)> = self.ai.access().and_then(|a| a.items.get(name).cloned()).unwrap_or_default().into_iter().map(|i| (i.name, i.id)).collect();
                    page::ai_switches(ui, app.id, &page::Ai { shared: &self.ai, app: name, items: &items });
                }
            });
        }
        ui.label(weak("Each app has these switches too. An app that's open takes a change at its next sync."));
        ui.add_space(8.0);
    }

    /// How the app's sync is going, from what its passes noted: the same line its own
    /// Preferences show.
    fn status(&self, app: &App, data_on: bool, settings_on: bool) -> Option<status::Status> {
        let on = data_on || settings_on;
        if self.sample.is_some() {
            return Some(status::Status::sample_of(if on { "synced" } else { "off" }, ""));
        }
        let mut s = status::Status::for_pairing(on)?;
        for (part, on) in [(Part::Data, data_on), (Part::Settings, settings_on)] {
            if on && let Some(last) = apps::last(app.id, part) {
                let synced = s.synced;
                s = s.with_pass(Some(&(last.at, last.result)), synced);
            }
        }
        Some(s)
    }
}

/// Whether the server answers, and who it says this is. True when Check Again was pressed.
fn connection(ui: &mut egui::Ui, me: Option<&Result<Me, String>>, asking: bool) -> bool {
    let v = ui.visuals().clone();
    let small = |t: String| RichText::new(t).font(fonts::ui_font(12.0));
    ui.horizontal_wrapped(|ui| match me {
        None => {
            ui.add(egui::Spinner::new().size(12.0));
            ui.label(small("Checking the server…".into()).color(v.weak_text_color()));
        }
        Some(Ok(m)) => {
            ui.label(small("●".into()).color(colors(ui.ctx()).success));
            ui.label(small(if m.person.is_empty() { "Connected.".to_string() } else { format!("Connected as {}.", m.person) }));
        }
        Some(Err(e)) => {
            ui.label(small("●".into()).color(colors(ui.ctx()).danger));
            let text = if status::unreachable(e) { format!("{} Apps send their changes when it's back.", status::UNREACHABLE) } else { e.clone() };
            ui.add(egui::Label::new(small(text).color(colors(ui.ctx()).danger)).wrap());
        }
    });
    matches!(me, Some(Err(_))) && !asking && ui.button("Check Again").clicked()
}
