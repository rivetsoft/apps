//! Preferences, and the pieces of the window that belong to the start page: running it with
//! the session, the address and how the page behaves, and making it a browser's home page.

use std::sync::mpsc::{Receiver, channel};
use std::time::Instant;

use eframe::egui;
use rivet_look::fonts::ui_font;

use crate::browsers::{self, Browser, Kind};
use crate::gui::BookmarksApp;
use crate::service::{self, State as Run, Status};

/// What Preferences shows about the start page and the browsers, looked at now and then.
#[derive(Default)]
pub struct State {
    pub status: Option<Status>,
    asking: Option<Receiver<Status>>,
    asked: Option<Instant>,
    pub browsers: Vec<Browser>,
    looked: Option<Instant>,
    /// The port as typed.
    port: String,
    /// Turning the start page on or off, or restarting it, on its own thread: what to say after.
    doing: Option<Receiver<Result<String, String>>>,
    /// The Rivet Cloud server this computer is paired with: None until looked at.
    pub server: Option<Option<String>>,
    server_rx: Option<Receiver<Option<String>>>,
    /// Pairing as typed, and the pairing on its thread.
    pair_url: String,
    pair_code: String,
    pair_name: String,
    pairing: Option<Receiver<Result<String, String>>>,
    /// For screenshots: what the last sync said.
    sample_last: Option<Result<String, String>>,
}

impl State {
    /// For screenshots: the start page running, Firefox using it and Chromium open.
    /// RIVET_BOOKMARKS_SERVICE=failed shows a start page left pointing at a build that's gone.
    pub fn sample() -> State {
        let home = std::path::PathBuf::from("/home/you");
        let state = match std::env::var("RIVET_BOOKMARKS_SERVICE").as_deref() {
            Ok("failed") => Run::Failed("It runs /home/you/src/apps/target/debug/rivet-bookmarks, which isn't there any more. Restart it to run the installed program.".into()),
            _ => Run::Running,
        };
        State {
            status: Some(Status { on: true, state, port: crate::store::DEFAULT_PORT }),
            browsers: vec![Browser { name: "Firefox".into(), kind: Kind::Firefox, root: home.join(".mozilla/firefox"), profile: None }, Browser { name: "Chromium".into(), kind: Kind::Chromium, root: home.join(".config/chromium"), profile: None }],
            looked: Some(Instant::now()),
            asked: Some(Instant::now()),
            // RIVET_BOOKMARKS_CLOUD=none shows a computer that isn't paired yet.
            server: Some(match std::env::var("RIVET_BOOKMARKS_CLOUD").as_deref() {
                Ok("none") => None,
                _ => Some("https://cloud.example.org".into()),
            }),
            pair_name: "Latitude".into(),
            sample_last: Some(Ok("Up to date.".into())),
            ..Default::default()
        }
    }

    /// Look for the paired server on a thread, as it's in the keyring.
    fn look_for_server(&mut self, ctx: &egui::Context) {
        if let Some(rx) = &self.server_rx
            && let Ok(s) = rx.try_recv()
        {
            self.server = Some(s);
            self.server_rx = None;
        }
        if self.server.is_none() && self.server_rx.is_none() {
            let (tx, rx) = channel();
            let ctx = ctx.clone();
            std::thread::spawn(move || {
                let _ = tx.send(rivet_cloud_client::Server::saved().map(|s| s.url));
                ctx.request_repaint();
            });
            self.server_rx = Some(rx);
        }
    }

    /// Look again, at most every two seconds, on a thread for the service.
    fn refresh(&mut self, ctx: &egui::Context, live: bool) {
        if !live {
            return;
        }
        if let Some(rx) = &self.asking
            && let Ok(s) = rx.try_recv()
        {
            self.status = Some(s);
            self.asking = None;
        }
        if self.asking.is_none() && self.asked.is_none_or(|t| t.elapsed().as_secs_f32() > 2.0) {
            self.asked = Some(Instant::now());
            let (tx, rx) = channel();
            let ctx = ctx.clone();
            std::thread::spawn(move || {
                let _ = tx.send(service::status());
                ctx.request_repaint();
            });
            self.asking = Some(rx);
        }
        if self.looked.is_none_or(|t| t.elapsed().as_secs_f32() > 2.0) {
            self.looked = Some(Instant::now());
            self.browsers = browsers::found(&rivet_xdg::places::home());
        }
        ctx.request_repaint_after(std::time::Duration::from_secs(2));
    }

    fn ask_now(&mut self) {
        self.asked = None;
        self.looked = None;
    }

    /// Run a change to the service off the window's thread; its outcome is said when it's done.
    fn run(&mut self, ctx: &egui::Context, job: impl FnOnce() -> Result<String, String> + Send + 'static) {
        let (tx, rx) = channel();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let _ = tx.send(job());
            ctx.request_repaint();
        });
        self.doing = Some(rx);
    }
}

impl BookmarksApp {
    pub(crate) fn prefs(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let live = self.live();
        self.ps.refresh(ctx, live);
        if live {
            self.ps.look_for_server(ctx);
        }
        let weak = ui.visuals().weak_text_color();
        let addr = self.s.address();

        Self::section(ui, "Style");
        if rivet_look::style::choice(ui, &mut self.s.style) {
            self.save_settings();
        }

        self.cloud_prefs(ui, ctx);

        Self::section(ui, "Start page");
        if let Some(rx) = &self.ps.doing
            && let Ok(r) = rx.try_recv()
        {
            self.ps.doing = None;
            match r {
                Ok(t) => self.say(t, false),
                Err(e) => self.say(e, true),
            }
            self.ps.ask_now();
        }
        let busy = self.ps.doing.is_some();
        let status = self.ps.status.clone();
        let (line, color) = match &status {
            _ if busy => ("Working…".to_string(), weak),
            None => ("Looking…".into(), weak),
            Some(s) => (
                s.describe(),
                match s.state {
                    Run::Failed(_) => ui.visuals().error_fg_color,
                    Run::Running | Run::ByHand => ui.visuals().text_color(),
                    _ => weak,
                },
            ),
        };
        ui.add(egui::Label::new(egui::RichText::new(line).color(color)).wrap());
        let mut on = status.as_ref().is_some_and(|s| s.on);
        ui.horizontal(|ui| {
            ui.add_enabled_ui(!busy, |ui| {
                if ui.checkbox(&mut on, "Run the start page whenever you're logged in").changed() && live {
                    let addr = addr.clone();
                    self.ps.run(ui.ctx(), move || if on { service::install().map(|_| format!("The start page is running at {addr}")) } else { service::remove().map(|_| "The start page stopped.".into()) });
                }
                if on && ui.button("Restart").on_hover_text("Stop the start page and start it again").clicked() && live {
                    let addr = addr.clone();
                    self.ps.run(ui.ctx(), move || service::start().map(|_| format!("The start page is running at {addr}")));
                }
            });
        });
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new(&addr).monospace());
            if ui.small_button("Copy").clicked() {
                ui.ctx().copy_text(addr.clone());
                self.say("Copied the start page's address.", false);
            }
            if ui.small_button("Open").clicked()
                && let Err(e) = crate::open_link(&addr)
            {
                self.say(e, true);
            }
        });
        ui.horizontal(|ui| {
            ui.label("Port");
            if self.ps.port.is_empty() {
                self.ps.port = self.s.port.to_string();
            }
            let field = ui.add(egui::TextEdit::singleline(&mut self.ps.port).desired_width(70.0)).accessible_name("Port");
            if field.lost_focus() {
                match self.ps.port.trim().parse::<u16>() {
                    Ok(p) if p >= 1024 => {
                        if p != self.s.port {
                            self.s.port = p;
                            self.save_settings();
                            if live && status.as_ref().is_some_and(|s| s.on) {
                                self.ps.run(ui.ctx(), || service::install().map(|_| "The start page moved to its new port.".into()));
                            }
                            // Browsers using the start page get the new address; an open
                            // Chromium can't be changed, and says so.
                            if live {
                                let addr = self.s.address();
                                for b in self.ps.browsers.clone().iter().filter(|b| b.is_on()) {
                                    if let Err(e) = b.turn_on(&addr) {
                                        self.say(e, true);
                                    }
                                }
                            }
                            self.ps.ask_now();
                        }
                    }
                    _ => {
                        self.ps.port = self.s.port.to_string();
                        self.say("Choose a port from 1024 to 65535.", true);
                    }
                }
            }
        });
        Self::hint(ui, "Change it only if another program uses 7718.");
        ui.label(egui::RichText::new("Title").color(weak));
        if ui.add(egui::TextEdit::singleline(&mut self.s.title).desired_width(f32::INFINITY)).accessible_name("Title").lost_focus() {
            self.save_settings();
        }
        ui.label(egui::RichText::new("Web search").color(weak));
        let mut search = self.s.search.clone();
        if ui.add(egui::TextEdit::singleline(&mut search).desired_width(f32::INFINITY)).accessible_name("Web search").changed() && search.contains("%s") {
            self.s.search = search;
            self.save_settings();
        }
        Self::hint(ui, "The address a search goes to, with %s where the words go.");
        if ui.checkbox(&mut self.s.new_tab, "Open links in a new tab").changed() {
            self.save_settings();
        }
        if ui.checkbox(&mut self.s.favorites_first, "Show only favorites at first").changed() {
            self.save_settings();
        }

        Self::section(ui, "Browser home page");
        Self::hint(ui, "Close a browser before turning this off. An open browser puts the start page back when it quits.");
        ui.add_space(2.0);
        let found = self.ps.browsers.clone();
        if found.is_empty() {
            ui.label(egui::RichText::new("No browser found here.").color(weak));
        }
        let mut changed = false;
        for b in &found {
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(&b.name).font(ui_font(13.5)));
                let running = live && b.running();
                let on = if live { b.is_on() } else { b.kind == Kind::Firefox };
                let (state, can) = match (&b.profile, on) {
                    (None, _) if live => ("Open it once, then come back".to_string(), false),
                    (_, true) => ("Uses the start page".into(), true),
                    _ => (String::new(), true),
                };
                ui.label(egui::RichText::new(state).color(weak));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if !can {
                        return;
                    }
                    let blocked = running && (on || b.kind == Kind::Chromium);
                    let label = if on { "Stop Using" } else { "Use as Home Page" };
                    let tip = if blocked {
                        format!("Close {} first", b.name)
                    } else if !on && b.kind == Kind::Firefox && running {
                        format!("{} takes it up when it starts again", b.name)
                    } else {
                        String::new()
                    };
                    let resp = ui.add_enabled(!blocked, egui::Button::new(label));
                    let resp = if tip.is_empty() { resp } else { resp.on_hover_text(&tip).on_disabled_hover_text(&tip) };
                    if resp.clicked() && live {
                        let r = if on { b.turn_off() } else { b.turn_on(&addr) };
                        match r {
                            Ok(()) if on => self.say(format!("{} no longer opens the start page.", b.name), false),
                            Ok(()) if running => self.say(format!("{} opens the start page from its next start.", b.name), false),
                            Ok(()) => self.say(format!("{} opens the start page now.", b.name), false),
                            Err(e) => self.say(e, true),
                        }
                        changed = true;
                    }
                    if running {
                        ui.label(egui::RichText::new("Running").color(weak).small());
                    }
                });
            });
        }
        if changed {
            self.ps.ask_now();
        }
        Self::hint(ui, &format!("Another browser: in its settings, set the home page to {addr}"));
    }

    /// Rivet Cloud: pairing this computer, and the switch that syncs the bookmarks.
    fn cloud_prefs(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let live = self.live();
        let weak = ui.visuals().weak_text_color();
        Self::section(ui, "Rivet Cloud");
        if let Some(rx) = &self.ps.pairing
            && let Ok(r) = rx.try_recv()
        {
            self.ps.pairing = None;
            match r {
                Ok(url) => {
                    self.ps.server = Some(Some(url.clone()));
                    self.ps.pair_code.clear();
                    self.say(format!("Paired with {url}."), false);
                }
                Err(e) => self.say(e, true),
            }
        }
        let Some(server) = self.ps.server.clone() else {
            ui.label(egui::RichText::new("Looking…").color(weak));
            return;
        };
        let Some(url) = server else {
            let pairing = self.ps.pairing.is_some();
            if self.ps.pair_name.is_empty() {
                self.ps.pair_name = std::fs::read_to_string("/etc/hostname").map(|h| h.trim().to_string()).unwrap_or_default();
            }
            ui.add_enabled_ui(!pairing, |ui| {
                egui::Grid::new("cloud-pair").num_columns(2).spacing([12.0, 8.0]).show(ui, |ui| {
                    ui.label("Server");
                    ui.add(egui::TextEdit::singleline(&mut self.ps.pair_url).hint_text("cloud.example.com").desired_width(260.0)).accessible_name("Server");
                    ui.end_row();
                    ui.label("Pairing code");
                    ui.add(egui::TextEdit::singleline(&mut self.ps.pair_code).hint_text("000 000").desired_width(260.0)).accessible_name("Pairing code");
                    ui.end_row();
                    ui.label("This computer");
                    ui.add(egui::TextEdit::singleline(&mut self.ps.pair_name).desired_width(260.0)).accessible_name("This computer");
                    ui.end_row();
                });
            });
            Self::hint(ui, "To sync your bookmarks, pair this computer: on a device that's paired, open the server's page and choose Pair a Device, then Computer, for a code.");
            let ready = !self.ps.pair_url.trim().is_empty() && !self.ps.pair_code.trim().is_empty() && !self.ps.pair_name.trim().is_empty();
            if ui.add_enabled(ready && !pairing, egui::Button::new(if pairing { "Pairing…" } else { "Pair" })).clicked() && live {
                let (u, c, n) = (self.ps.pair_url.clone(), self.ps.pair_code.clone(), self.ps.pair_name.clone());
                let (tx, rx) = channel();
                let ctx = ctx.clone();
                std::thread::spawn(move || {
                    let _ = tx.send(rivet_cloud_client::Server::pair(&u, &c, &n).map(|s| s.url));
                    ctx.request_repaint();
                });
                self.ps.pairing = Some(rx);
            }
            return;
        };
        ui.label(egui::RichText::new(format!("Paired with {url}")).color(weak));
        if ui.checkbox(&mut self.s.sync, "Sync bookmarks").changed() {
            self.save_settings();
            if self.s.sync {
                if let Some(s) = &self.syncer {
                    s.kick();
                }
            } else {
                self.say("Sync is off. Your bookmarks stay here, and the server keeps its copy.", false);
            }
        }
        Self::hint(ui, &format!("Keeps your bookmarks the same on every paired device, and shows them as a start page at {url}/start."));
        if !self.s.sync {
            return;
        }
        let last = match &self.syncer {
            Some(s) => s.last.lock().unwrap_or_else(|e| e.into_inner()).as_ref().map(|(at, r)| (Some(*at), r.clone())),
            None => self.ps.sample_last.clone().map(|r| (None, r)),
        };
        ui.horizontal(|ui| {
            let (line, color) = match &last {
                None => ("Syncing…".to_string(), weak),
                Some((at, Ok(t))) => (format!("{} {t}", ago(*at)), weak),
                Some((_, Err(e))) => (e.clone(), ui.visuals().error_fg_color),
            };
            ui.add(egui::Label::new(egui::RichText::new(line).color(color)).wrap());
            if ui.small_button("Sync Now").clicked()
                && let Some(s) = &self.syncer
            {
                s.kick();
            }
        });
    }

    /// The ☰ menu's start page item.
    pub(crate) fn menu_extra(&mut self, ui: &mut egui::Ui) {
        if ui.button("Open the Start Page").clicked() {
            if let Err(e) = crate::open_link(&self.s.address()) {
                self.say(e, true);
            }
            ui.close();
        }
    }
}

/// When the last sync was, in words.
fn ago(at: Option<std::time::SystemTime>) -> String {
    match at.and_then(|t| t.elapsed().ok()).map_or(0, |d| d.as_secs()) {
        0..60 => "Synced just now.".into(),
        60..120 => "Synced a minute ago.".into(),
        s if s < 3600 => format!("Synced {} minutes ago.", s / 60),
        _ => "Synced over an hour ago.".into(),
    }
}
