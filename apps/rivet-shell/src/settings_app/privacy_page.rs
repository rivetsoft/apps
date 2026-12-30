//! The Privacy page: what apps asked the desktop through its portal and were answered (take
//! screenshots without asking, set the wallpaper, the camera), each one reset so the app is
//! asked again, and the launchers apps added to the launcher. The Notifications page uses the
//! same reading for each app's notifications. All of it is xdg-desktop-portal's own
//! (`portal::store`), so it's shown only where Rivet Shell answers the portal, and read on a
//! thread only while one of those pages shows.

use rivet_i18n::t;
use std::sync::{Arc, Mutex};

use eframe::egui::{self, Vec2};

use super::{SettingsApp, controls, hint, section};
use crate::portal::store::{self, Answer, Kind, Launcher};

#[derive(Default)]
struct Shared {
    answers: Vec<Answer>,
    launchers: Vec<Launcher>,
    read: bool,
    reading: bool,
    busy: bool,
    error: Option<String>,
}

pub(super) struct State {
    /// Screenshots: made-up apps, and nothing is read or changed.
    demo: bool,
    shared: Arc<Mutex<Shared>>,
    read_at: f64,
}

/// What each kind lets an app do, as a line under the app.
fn kind_words(kind: Kind) -> &'static str {
    match kind {
        Kind::Screenshot => t!("set-privacy-screenshots"),
        Kind::Wallpaper => t!("set-privacy-wallpaper"),
        Kind::Notifications => t!("set-privacy-notifications"),
        Kind::Background => t!("set-privacy-background"),
        Kind::Location => t!("set-privacy-location"),
        Kind::Camera => t!("set-privacy-camera"),
        Kind::Microphone => t!("set-privacy-microphone"),
        Kind::Speakers => t!("set-privacy-speakers"),
    }
}

/// An app's name and icon from its id: its desktop entry's, else the id's last part. Apps
/// outside a sandbox share the empty id.
fn app_name(demo: bool, id: &str) -> (String, String) {
    if id.is_empty() {
        return (t!("set-privacy-unsandboxed").to_string(), "application-x-executable".into());
    }
    if !demo && let Some(a) = rivet_xdg::launch::window_app(id) {
        return (a.name, a.icon);
    }
    let last = id.rsplit('.').next().unwrap_or(id);
    let mut c = last.chars();
    let name = c.next().map(|f| f.to_uppercase().chain(c).collect()).unwrap_or_default();
    (name, id.to_string())
}

impl State {
    pub(super) fn new(demo: bool) -> State {
        let mut shared = Shared::default();
        if demo {
            let a = |kind, app: &str, allowed| Answer { kind, app: app.into(), allowed };
            shared.answers = vec![
                a(Kind::Screenshot, "org.mozilla.firefox", true),
                a(Kind::Camera, "org.mozilla.firefox", true),
                a(Kind::Microphone, "org.mozilla.firefox", false),
                a(Kind::Wallpaper, "org.gimp.GIMP", true),
                a(Kind::Notifications, "org.mozilla.firefox", true),
                a(Kind::Notifications, "org.telegram.desktop", true),
                a(Kind::Notifications, "com.valvesoftware.Steam", false),
            ];
            shared.launchers = vec![Launcher { id: "org.mozilla.firefox.rivetsoft.desktop".into(), name: "Rivetsoft".into(), icon: "web-browser".into() }];
            shared.read = true;
        }
        State { demo, shared: Arc::new(Mutex::new(shared)), read_at: -10.0 }
    }

    /// Each frame a page that uses it shows: read again every three seconds, one reading at a time.
    fn tend(&mut self, ctx: &egui::Context) {
        let now = ctx.input(|i| i.time);
        if self.demo || now - self.read_at < 3.0 {
            return;
        }
        let Ok(mut s) = self.shared.lock() else { return };
        if s.reading || s.busy {
            return;
        }
        (s.reading, self.read_at) = (true, now);
        drop(s);
        let (shared, ctx) = (self.shared.clone(), ctx.clone());
        std::thread::spawn(move || {
            let (answers, launchers) = read();
            if let Ok(mut s) = shared.lock() {
                match answers {
                    Ok(a) => (s.answers, s.error) = (a, None),
                    Err(e) => s.error = Some(e),
                }
                (s.launchers, s.read, s.reading) = (launchers, true, false);
            }
            ctx.request_repaint();
        });
    }

    /// Do `work` on a thread, then read again.
    fn run(&mut self, ctx: &egui::Context, work: impl FnOnce(&zbus::blocking::Connection) -> Result<(), String> + Send + 'static) {
        if self.demo {
            return;
        }
        if let Ok(mut s) = self.shared.lock() {
            (s.busy, s.error) = (true, None);
        }
        let (shared, ctx) = (self.shared.clone(), ctx.clone());
        std::thread::spawn(move || {
            let done = zbus::blocking::Connection::session().map_err(|e| e.to_string()).and_then(|bus| work(&bus));
            let (answers, launchers) = read();
            if let Ok(mut s) = shared.lock() {
                s.busy = false;
                s.error = done.err().or(answers.as_ref().err().cloned());
                if let Ok(a) = answers {
                    s.answers = a;
                }
                s.launchers = launchers;
            }
            ctx.request_repaint();
        });
    }
}

fn read() -> (Result<Vec<Answer>, String>, Vec<Launcher>) {
    let answers = zbus::blocking::Connection::session().map_err(|e| e.to_string()).and_then(|bus| store::answers(&bus));
    (answers, store::launchers(&rivet_xdg::places::data_home()))
}

fn trouble(ui: &mut egui::Ui, error: &str) {
    ui.add_space(4.0);
    ui.add(egui::Label::new(egui::RichText::new(t!("set-privacy-couldnt", e = error)).size(12.0 * rivet_look::fonts::scale()).color(rivet_look::theme::status(ui.ctx()).danger)).wrap());
}

impl SettingsApp {
    /// An app's icon, 24 points across.
    fn privacy_icon(&mut self, ui: &mut egui::Ui, icon: &str) {
        let ctx = ui.ctx().clone();
        let px = (24.0 * ctx.pixels_per_point()).round() as u32;
        let tex = if icon.starts_with('/') { self.icons.texture_from_path(&ctx, std::path::Path::new(icon), px) } else { self.icons.texture(&ctx, &[icon], px) };
        let tex = tex.or_else(|| self.icons.texture(&ctx, &["application-x-executable"], px));
        let (r, _) = ui.allocate_exact_size(Vec2::splat(24.0), egui::Sense::hover());
        if let Some(t) = tex {
            ui.painter().image(t.id(), r, egui::Rect::from_min_max(egui::Pos2::ZERO, egui::Pos2::new(1.0, 1.0)), egui::Color32::WHITE);
        }
    }

    pub(super) fn privacy_page(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        self.privacy.tend(&ctx);
        let (answers, launchers, read, busy, error) = {
            let s = self.privacy.shared.lock().map(|s| (s.answers.clone(), s.launchers.clone(), s.read, s.busy, s.error.clone()));
            s.unwrap_or_default()
        };
        let demo = self.privacy.demo;
        // Each app with what it was answered, notifications left to the Notifications page.
        let mut apps: Vec<(String, Vec<&Answer>)> = Vec::new();
        for a in answers.iter().filter(|a| a.kind != Kind::Notifications) {
            match apps.iter_mut().find(|(id, _)| *id == a.app) {
                Some((_, kinds)) => kinds.push(a),
                None => apps.push((a.app.clone(), vec![a])),
            }
        }
        let mut forget: Option<(Kind, String)> = None;
        section(ui, "App permissions", &mut |ui| {
            if read && apps.is_empty() {
                hint(ui, t!("set-privacy-none-asked"));
            }
            for (i, (id, kinds)) in apps.iter().enumerate() {
                if i > 0 {
                    ui.add_space(6.0);
                }
                let (name, icon) = app_name(demo, id);
                ui.horizontal(|ui| {
                    self.privacy_icon(ui, &icon);
                    ui.label(egui::RichText::new(name.as_str()).strong());
                });
                for a in kinds {
                    ui.horizontal(|ui| {
                        ui.add_space(32.0);
                        ui.label(kind_words(a.kind));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.add_enabled_ui(!busy, |ui| {
                                if controls::quiet(ui, controls::Icon::Reset, t!("set-privacy-ask-again")).on_hover_text(t!("set-privacy-ask-again-hint")).clicked() {
                                    forget = Some((a.kind, a.app.clone()));
                                }
                            });
                            let word = if a.allowed { t!("set-privacy-allowed") } else { t!("set-privacy-not-allowed") };
                            ui.label(egui::RichText::new(word).color(ui.visuals().weak_text_color()));
                        });
                    });
                }
            }
            if let Some(e) = &error {
                trouble(ui, e);
            }
        });
        let mut remove: Option<Launcher> = None;
        section(ui, "Added apps", &mut |ui| {
            if read && launchers.is_empty() {
                hint(ui, t!("set-privacy-no-launchers"));
            }
            for l in &launchers {
                ui.horizontal(|ui| {
                    self.privacy_icon(ui, &l.icon);
                    ui.label(l.name.as_str());
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if controls::trash(ui, !busy, &t!("set-privacy-remove-launcher", name = l.name.as_str())).clicked() {
                            remove = Some(l.clone());
                        }
                    });
                });
            }
            if !launchers.is_empty() {
                ui.add_space(4.0);
                hint(ui, t!("set-privacy-launchers-hint"));
            }
        });
        if let Some((kind, app)) = forget {
            self.privacy.run(&ctx, move |bus| store::forget(bus, kind, &app));
        }
        if let Some(l) = remove {
            self.privacy.run(&ctx, move |_| store::remove(&rivet_xdg::places::data_home(), &l));
        }
    }

    /// The Notifications page's card for apps that notify through the portal: each one's
    /// notifications on or off, as the portal keeps it.
    pub(super) fn portal_notifications_section(&mut self, ui: &mut egui::Ui) {
        if !(self.privacy.demo || store::answering()) {
            return;
        }
        let ctx = ui.ctx().clone();
        self.privacy.tend(&ctx);
        let (answers, read, busy, error) = {
            let s = self.privacy.shared.lock().map(|s| (s.answers.iter().filter(|a| a.kind == Kind::Notifications).cloned().collect::<Vec<_>>(), s.read, s.busy, s.error.clone()));
            s.unwrap_or_default()
        };
        let demo = self.privacy.demo;
        let mut set: Option<(String, bool)> = None;
        section(ui, "Apps", &mut |ui| {
            if read && answers.is_empty() {
                hint(ui, t!("set-privacy-no-notifying-apps"));
            }
            for a in &answers {
                let (name, icon) = app_name(demo, &a.app);
                ui.horizontal(|ui| {
                    self.privacy_icon(ui, &icon);
                    ui.label(name.as_str());
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let mut on = a.allowed;
                        ui.add_enabled_ui(!busy, |ui| {
                            if rivet_look::widgets::switch(ui, &mut on, true, &name).changed() {
                                set = Some((a.app.clone(), on));
                            }
                        });
                    });
                });
            }
            if let Some(e) = &error {
                trouble(ui, e);
            }
        });
        if let Some((app, on)) = set {
            if let Ok(mut s) = self.privacy.shared.lock()
                && let Some(a) = s.answers.iter_mut().find(|a| a.kind == Kind::Notifications && a.app == app)
            {
                a.allowed = on;
            }
            self.privacy.run(&ctx, move |bus| store::set(bus, Kind::Notifications, &app, on));
        }
    }
}
