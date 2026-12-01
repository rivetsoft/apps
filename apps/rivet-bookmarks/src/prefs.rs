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
            ..Default::default()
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
        let weak = ui.visuals().weak_text_color();
        let addr = self.s.address();

        Self::section(ui, "Style");
        if rivet_look::style::choice(ui, &mut self.s.style) {
            self.save_settings();
        }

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
