//! Preferences, and the pieces of the window that belong to the start page: running it with
//! the session, the address and how the page behaves, making it a browser's home page, and
//! the offer to stop HomeLink after importing from it.

use std::sync::mpsc::{Receiver, channel};
use std::time::Instant;

use eframe::egui::{self, Key, Vec2};
use rivet_look::fonts::ui_font;
use rivet_look::windows::{self, WinState};

use crate::browsers::{self, Browser, Kind};
use crate::gui::BookmarksApp;
use crate::service::{self, Status};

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
}

impl State {
    /// For screenshots: the start page running, Firefox using it and Chromium open.
    pub fn sample() -> State {
        let home = std::path::PathBuf::from("/home/you");
        State {
            status: Some(Status { installed: true, active: true, listening: true, port: crate::store::DEFAULT_PORT }),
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
        let status = self.ps.status.clone();
        let line = match &status {
            Some(s) => s.describe(),
            None => "Looking…".into(),
        };
        ui.label(egui::RichText::new(line).color(if status.as_ref().is_some_and(|s| s.listening) { ui.visuals().text_color() } else { weak }));
        let mut on = status.as_ref().is_some_and(|s| s.installed);
        if ui.checkbox(&mut on, "Run the start page whenever you're logged in").changed() && live {
            let r = if on { service::install() } else { service::remove() };
            match r {
                Ok(()) => self.say(if on { format!("The start page is running at {addr}") } else { "The start page stopped.".into() }, false),
                Err(e) => self.say(e, true),
            }
            self.ps.ask_now();
        }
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
                            if live
                                && status.as_ref().is_some_and(|s| s.installed)
                                && let Err(e) = service::install()
                            {
                                self.say(e, true);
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

        Self::section(ui, "HomeLink");
        match self.homelink.clone() {
            Some(h) => {
                Self::hint(ui, &format!("Found in {}. Its files are only read.", h.dir.display()));
                if ui.button("Import from HomeLink").clicked() {
                    self.start_import(h.dir, ctx);
                }
            }
            None => Self::hint(ui, "No HomeLink found. Import from HomeLink in the ☰ menu lets you choose its folder."),
        }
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

    /// After an import from HomeLink: stop its service?
    pub(crate) fn extra_windows(&mut self, ctx: &egui::Context) {
        let Some(svc) = self.offer_stop.clone() else { return };
        let chrome = windows::Chrome { title: "Stop HomeLink".into(), icon: None, close: None, flush: false };
        let mut win = WinState::new(75, Vec2::new(420.0, 190.0));
        let mut act = None;
        let addr = self.s.address();
        let shown = windows::show(ctx, &mut win, &chrome, ctx.content_rect().shrink(16.0), Vec2::new(360.0, 170.0), |ui| {
            let v = ui.visuals().clone();
            ui.spacing_mut().item_spacing = Vec2::new(8.0, 8.0);
            ui.label(egui::RichText::new("Stop HomeLink now that your links are here?").font(ui_font(14.5)).color(v.strong_text_color()));
            ui.add(egui::Label::new(egui::RichText::new(format!("HomeLink's page stops answering and its files stay as they are. The start page is at {addr}.")).color(v.weak_text_color())).wrap());
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                if ui.button("Stop HomeLink").clicked() {
                    act = Some(true);
                }
                if ui.button("Keep It Running").clicked() || ui.input(|i| i.key_pressed(Key::Escape)) {
                    act = Some(false);
                }
            });
        });
        if !shown.open || act.is_some() {
            self.offer_stop = None;
        }
        if act == Some(true) && self.live() {
            match service::stop_homelink(&svc) {
                Ok(()) => self.say("HomeLink stopped. Its files are as they were.", false),
                Err(e) => self.say(e, true),
            }
        }
    }
}
