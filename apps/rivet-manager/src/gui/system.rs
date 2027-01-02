//! The System view: the system's own updates, on Rivet Mixtape or where the person turned them
//! on. What would change with its size, one Update button for the packages and Flatpak's apps,
//! and what to know before and after: a restart, snapshots to go back to, settings files to
//! merge. It works through rivet-install's system, the same as `rivet-tui system-update`.
//! Elsewhere there's only a card on Settings, Updates, naming the system's own updater.

use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use eframe::egui::{self, Align, Layout, RichText};
use rivet_i18n::t;
use rivet_install::system::{self, Ask, Check, Env, Outcome, Platform, Step};
use rivet_look::theme::{r_button, status};
use rivet_look::{fonts, widgets};

enum Msg {
    Platform(Box<Platform>),
    Checked(Result<Check, String>),
    Step(Step),
    Done(Result<Outcome, system::Problem>),
}

pub struct SystemPage {
    env: Env,
    /// What this computer is, once looked at.
    platform: Option<Platform>,
    /// Rivet Manager updates the system here.
    on: bool,
    found: Option<Check>,
    checking: bool,
    /// Why the last look or update failed.
    error: Option<String>,
    /// An update under way: where it is, and the last line the package manager printed.
    running: Option<(String, String)>,
    /// How the last update went.
    done: Option<Outcome>,
    /// A note under the Settings card (the updater didn't open, the restart didn't happen).
    note: Option<String>,
    tx: Sender<Msg>,
    rx: Receiver<Msg>,
    ctx: egui::Context,
    /// For screenshots: made-up updates, and nothing runs.
    sample: bool,
}

impl SystemPage {
    pub fn new(ctx: &egui::Context) -> SystemPage {
        let (tx, rx) = channel();
        let env = Env::here();
        let page = SystemPage { found: system::last_check(&env), env, platform: None, on: false, checking: false, error: None, running: None, done: None, note: None, tx, rx, ctx: ctx.clone(), sample: false };
        let (tx, env, ctx) = (page.tx.clone(), page.env.clone(), ctx.clone());
        std::thread::spawn(move || {
            let _ = tx.send(Msg::Platform(Box::new(system::platform(&env))));
            ctx.request_repaint();
        });
        page
    }

    /// Checks: RIVET_MANAGER_SYSTEM names the scene: mixtape (updates waiting), updating, done,
    /// uptodate, locked, other (another Linux, off), on (another Linux, turned on) or freebsd.
    pub fn sample(ctx: &egui::Context) -> SystemPage {
        let scene = std::env::var("RIVET_MANAGER_SYSTEM").unwrap_or_default();
        let (platform, mut found) = system::sample(match scene.as_str() {
            "other" | "on" => "other",
            "freebsd" => "freebsd",
            _ => "mixtape",
        });
        let (tx, rx) = channel();
        let mut page = SystemPage { env: Env::here(), on: !matches!(scene.as_str(), "other" | ""), platform: Some(platform), found: None, checking: false, error: None, running: None, done: None, note: None, tx, rx, ctx: ctx.clone(), sample: true };
        // Without a scene the view isn't there, as on a computer that isn't a Mixtape.
        if scene.is_empty() {
            page.platform = Some(system::sample("other").0);
        }
        match scene.as_str() {
            "updating" => page.running = Some((Step::Packages.label(), "( 4/8) upgrading pipewire".into())),
            "done" => {
                page.done = Some(Outcome { updated: found.changes.len(), reboot: found.reboot, pacnew: vec!["/etc/pacman.conf.pacnew".into()], flatpak_error: None });
                found.changes.clear();
            }
            "uptodate" | "on" => found.changes.clear(),
            "locked" => page.error = Some(system::Problem::Locked(system::Lock::Busy("pamac".into())).text()),
            _ => {}
        }
        found.when = now().saturating_sub(180);
        page.found = Some(found);
        page
    }

    /// The settings changed elsewhere: whether system updates are Manager's job is read again.
    pub fn reload(&mut self) {
        if let Some(p) = self.platform.as_ref().filter(|_| !self.sample) {
            let on = system::enabled(p);
            let turned_on = on && !self.on;
            self.on = on;
            if turned_on {
                self.check();
            }
        }
    }

    /// The System view is among the views.
    pub fn shown(&self) -> bool {
        self.on && self.platform.is_some()
    }

    /// The system's update is running.
    pub fn busy(&self) -> bool {
        !self.sample && self.running.is_some()
    }

    fn check(&mut self) {
        let Some(p) = self.platform.clone() else { return };
        if self.sample || self.checking || self.running.is_some() {
            return;
        }
        self.checking = true;
        let (tx, env, ctx) = (self.tx.clone(), self.env.clone(), self.ctx.clone());
        std::thread::spawn(move || {
            let _ = tx.send(Msg::Checked(system::check(&env, &p)));
            ctx.request_repaint();
        });
    }

    /// Install what the last look found. The password window opens from here.
    pub fn update(&mut self) {
        let (Some(p), Some(found)) = (self.platform.clone(), self.found.clone()) else { return };
        if self.sample || !self.on || self.running.is_some() || found.changes.is_empty() {
            return;
        }
        self.running = Some((Step::Packages.label(), String::new()));
        self.error = None;
        self.done = None;
        let (tx, env, ctx) = (self.tx.clone(), self.env.clone(), self.ctx.clone());
        std::thread::spawn(move || {
            let said = {
                let (tx, ctx) = (tx.clone(), ctx.clone());
                move |s: Step| {
                    let _ = tx.send(Msg::Step(s));
                    ctx.request_repaint();
                }
            };
            let out = system::update(&env, &p, &found, Ask::here(), &said);
            let _ = tx.send(Msg::Done(out));
            ctx.request_repaint();
        });
    }

    pub fn poll(&mut self) {
        while let Ok(m) = self.rx.try_recv() {
            match m {
                Msg::Platform(p) => {
                    self.on = system::enabled(&p);
                    self.platform = Some(*p);
                    // The last look is shown until this one answers, when it's getting old.
                    if self.on && self.found.as_ref().is_none_or(|f| now().saturating_sub(f.when) > 1800) {
                        self.check();
                    }
                }
                Msg::Checked(r) => {
                    self.checking = false;
                    match r {
                        Ok(f) => {
                            self.found = Some(f);
                            self.error = None;
                        }
                        Err(e) => self.error = Some(t!("system-check-failed", error = e)),
                    }
                }
                Msg::Step(Step::Line(l)) => {
                    if let Some(r) = &mut self.running {
                        r.1 = l;
                    }
                }
                Msg::Step(s) => self.running = Some((s.label(), String::new())),
                Msg::Done(r) => {
                    self.running = None;
                    match r {
                        Ok(out) => {
                            self.done = Some(out);
                            self.found = Some(Check { when: now(), ..Default::default() });
                        }
                        Err(e) => self.error = Some(e.text()),
                    }
                }
            }
        }
    }

    pub fn show(&mut self, ui: &mut egui::Ui) {
        let v = ui.visuals().clone();
        let weak = v.weak_text_color();
        let colors = status(ui.ctx());
        let Some(p) = self.platform.clone() else { return };
        let (mut check, mut update, mut restart) = (false, false, false);
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            let w = ui.available_width().min(680.0);
            let pad = ((ui.available_width() - w) / 2.0).max(0.0);
            ui.horizontal_top(|ui| {
                ui.add_space(pad);
                ui.vertical(|ui| {
                    ui.set_width(w);
                    ui.add_space(6.0);
                    let busy = self.running.is_some();
                    let headline = match (&self.running, &self.done, &self.found) {
                        (Some((step, _)), _, _) => step.clone(),
                        (None, Some(_), _) => t!("system-updated").to_string(),
                        (None, None, Some(f)) => f.summary(),
                        (None, None, None) => t!("system-looking").to_string(),
                    };
                    super::card(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.vertical(|ui| {
                                ui.set_max_width((ui.available_width() - 250.0).max(160.0));
                                ui.add(egui::Label::new(RichText::new(headline).font(fonts::ui_font(16.0)).strong().color(v.strong_text_color())).wrap());
                                let under = match (&self.running, &self.found) {
                                    (Some((_, line)), _) => line.clone(),
                                    (None, _) if self.checking => t!("system-looking").to_string(),
                                    (None, Some(f)) => t!("system-on-checked", system = p.name.as_str(), ago = crate::releases::ago(UNIX_EPOCH + Duration::from_secs(f.when))),
                                    (None, None) => p.name.clone(),
                                };
                                ui.add(egui::Label::new(RichText::new(under).font(fonts::ui_font(12.5)).color(weak)).truncate());
                            });
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                let waiting = self.found.as_ref().is_some_and(|f| !f.changes.is_empty());
                                if self.done.as_ref().is_some_and(|d| d.reboot.is_some()) {
                                    restart = super::primary(ui, t!("system-restart"));
                                } else if waiting {
                                    ui.add_enabled_ui(!busy, |ui| update = super::primary(ui, t!("system-update")));
                                }
                                if ui.add_enabled(!busy && !self.checking, egui::Button::new(t!("system-check-again")).corner_radius(r_button())).clicked() {
                                    check = true;
                                }
                                if busy || self.checking {
                                    widgets::spinner(ui);
                                }
                            });
                        });
                        let line = |ui: &mut egui::Ui, text: &str, color: egui::Color32| {
                            ui.add_space(6.0);
                            ui.add(egui::Label::new(RichText::new(text).font(fonts::ui_font(12.5)).color(color)).wrap());
                        };
                        if let Some(e) = &self.error {
                            line(ui, e, colors.danger);
                        }
                        if let Some(d) = &self.done {
                            if let Some(r) = d.reboot {
                                line(ui, r.now(), colors.warning);
                            }
                            for note in [d.flatpak_note(), d.pacnew_note()].into_iter().flatten() {
                                line(ui, &note, v.text_color());
                            }
                        } else if let Some(f) = self.found.as_ref().filter(|f| !f.changes.is_empty()) {
                            if let Some(r) = f.reboot {
                                line(ui, r.ahead(), colors.warning);
                            }
                            if let Some(s) = &f.snapshots {
                                line(ui, &system::snapshots_note(s), weak);
                            }
                            if let Some(e) = &f.flatpak_error {
                                line(ui, &t!("system-flatpak-check-failed", error = e.as_str()), colors.warning);
                            }
                        }
                        if let Some(n) = &self.note {
                            line(ui, n, colors.danger);
                        }
                    });
                    let Some(f) = self.found.as_ref().filter(|f| !f.changes.is_empty()) else { return };
                    // The packages by where they come from, in the order they were first seen.
                    let mut sources: Vec<&str> = Vec::new();
                    for c in &f.changes {
                        if !sources.contains(&c.source.as_str()) {
                            sources.push(&c.source);
                        }
                    }
                    for (n, source) in sources.into_iter().enumerate() {
                        super::section(ui, source, n, |ui| {
                            for c in f.changes.iter().filter(|c| c.source == source) {
                                ui.horizontal(|ui| {
                                    ui.add(egui::Label::new(RichText::new(&c.name).font(fonts::ui_font(13.5)).color(v.strong_text_color())).truncate());
                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        let size = c.size.map(rivet_i18n::fmt::size).unwrap_or_default();
                                        ui.allocate_ui_with_layout(egui::vec2(72.0, 18.0), Layout::right_to_left(Align::Center), |ui| {
                                            ui.label(RichText::new(size).font(fonts::ui_font(12.5)).color(weak));
                                        });
                                        let version = match &c.from {
                                            Some(from) => format!("{from} → {}", c.to),
                                            None => c.to.clone(),
                                        };
                                        ui.add(egui::Label::new(RichText::new(version).font(fonts::ui_font(12.5)).color(weak)).truncate());
                                    });
                                });
                            }
                        });
                    }
                });
            });
        });
        if check {
            self.done = None;
            self.error = None;
            self.check();
        }
        if update {
            self.update();
        }
        if restart && !self.sample {
            self.note = system::restart(&self.env).err();
        }
        if self.running.is_some() || self.checking {
            ui.ctx().request_repaint_after(Duration::from_millis(150));
        }
    }

    /// The card on Settings, Updates: whose job the system's updates are, and the switch.
    pub fn settings_card(&mut self, ui: &mut egui::Ui) {
        let Some(p) = self.platform.clone() else { return };
        let weak = ui.visuals().weak_text_color();
        let hint = |ui: &mut egui::Ui, text: &str| {
            ui.add(egui::Label::new(RichText::new(text).small().color(weak)).wrap());
        };
        rivet_look::prefs::card(ui, t!("settings-system"), |ui| {
            if !p.ours()
                && let Some(u) = &p.other
            {
                ui.horizontal(|ui| {
                    ui.label(t!("settings-system-other", updater = u.name));
                    if ui.add(egui::Button::new(t!("settings-system-open", updater = u.name)).corner_radius(r_button())).clicked() && !self.sample {
                        self.note = u.open().err().map(|e| t!("settings-system-open-failed", updater = u.name, error = e));
                    }
                });
                ui.add_space(6.0);
            }
            let mut on = self.on;
            ui.add_enabled(p.backend.is_some(), egui::Checkbox::new(&mut on, t!("settings-system-on")));
            hint(
                ui,
                &match (p.system, p.backend) {
                    (system::System::Image, _) => t!("settings-system-image").to_string(),
                    (system::System::Live, _) => t!("settings-system-live").to_string(),
                    (_, None) => t!("settings-system-needs-packagekit").to_string(),
                    (system::System::Mixtape, Some(_)) => t!("settings-system-mixtape").to_string(),
                    (_, Some(b)) => t!("settings-system-through", program = b.name()),
                },
            );
            if let Some(n) = &self.note {
                ui.label(RichText::new(n).small().color(status(ui.ctx()).danger));
            }
            if on != self.on {
                self.on = on;
                if !self.sample {
                    if let Err(e) = system::set_enabled(on) {
                        eprintln!("rivet-manager: couldn't save the settings: {e}");
                    }
                    if on {
                        self.check();
                    }
                }
            }
        });
    }
}

fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}
