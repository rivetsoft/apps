//! Building an app from source in the window: what's needed, asked before it starts; the build
//! itself, with cargo's progress, its output and a way to stop it; and how it went. The work is
//! rivet-install's `build`, on a thread of its own, under the same lock as rivet-tui and the tray.

use std::collections::HashMap;
use std::sync::mpsc::{Receiver, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use eframe::egui::{self, RichText};
use rivet_i18n::t;
use rivet_install::build::{self, Cancel};
use rivet_install::doctor::{self, BuildNeed, Manager};
use rivet_look::a11y::Access;
use rivet_look::dialog::{self, Answer, Question};
use rivet_look::theme::{r_button, status};
use rivet_look::{fonts, widgets};

use super::{ManagerApp, primary};
use crate::install::Stage;

/// Lines of output kept on screen; the log file has them all.
const LINES: usize = 500;

/// The question before a build.
struct Ask {
    id: String,
    needs: Option<Vec<BuildNeed>>,
    rx: Option<Receiver<Vec<BuildNeed>>>,
    /// Build this app's updates too, not only this time.
    keep: bool,
}

/// One build, running or done.
struct Run {
    version: String,
    cancel: Cancel,
    log: Arc<Mutex<Vec<String>>>,
    started: Instant,
    /// How it ended and how long it took.
    ended: Option<(Stage, Duration)>,
}

#[derive(Default)]
pub struct Building {
    ask: Option<Ask>,
    runs: HashMap<String, Run>,
    /// Each app's own answer to "build it?", read with the rows.
    pub own: HashMap<String, bool>,
    /// The app whose build fills the Apps view.
    pub shown: Option<String>,
    /// The window was asked to close while building: ask first, then wait for the builds to stop.
    close_ask: bool,
    closing: bool,
    /// How much room the build files take, once looked at; and the look, or their removal, under way.
    size: Option<u64>,
    size_rx: Option<Receiver<Result<u64, String>>>,
    /// Why they couldn't be removed.
    clean_error: Option<String>,
}

impl Building {
    pub fn asking(&self) -> bool {
        self.ask.is_some() || self.close_ask
    }

    /// The app has a build to show.
    pub fn has(&self, id: &str) -> bool {
        self.runs.contains_key(id)
    }

    pub fn forget(&mut self, id: &str) {
        self.runs.remove(id);
    }

    pub fn cancel(&self, id: &str) {
        if let Some(r) = self.runs.get(id) {
            r.cancel.cancel();
        }
    }

    pub(super) fn running(&self) -> bool {
        self.runs.values().any(|r| r.ended.is_none())
    }

    /// The app is being built now.
    pub(super) fn at_work(&self, id: &str) -> bool {
        self.runs.get(id).is_some_and(|r| r.ended.is_none())
    }

    /// The window stays after all: it isn't closing once the builds have stopped.
    pub(super) fn stay(&mut self) {
        self.closing = false;
    }

    /// Look at how much room the build files take (`clean`: remove them first), off the thread
    /// that draws.
    fn measure(&mut self, ctx: &egui::Context, clean: bool) {
        if self.size_rx.is_some() {
            return;
        }
        let (tx, rx) = channel();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let cleaned = if clean { build::clean() } else { Ok(()) };
            let _ = tx.send(cleaned.map(|()| build::disk_use()));
            ctx.request_repaint();
        });
        self.size_rx = Some(rx);
    }
}

/// "2:05", or "1:02:05" past the hour.
fn clock(d: Duration) -> String {
    let s = d.as_secs();
    if s >= 3600 { format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60) } else { format!("{}:{:02}", s / 60, s % 60) }
}

impl ManagerApp {
    /// Whether installing or updating the app builds it.
    pub(super) fn builds(&self, id: &str) -> bool {
        crate::catalog::builds_here() && self.building.own.get(id).copied().unwrap_or(self.s.build_from_source)
    }

    /// Ask before building: what's needed is looked at off this thread.
    pub(super) fn ask_build(&mut self, i: usize) {
        let Some(row) = self.rows.get(i) else { return };
        let id = row.entry.id.clone();
        if self.jobs.contains_key(&id) {
            return;
        }
        let (tx, rx) = channel();
        let (ctx, of) = (self.ctx.clone(), id.clone());
        std::thread::spawn(move || {
            let _ = tx.send(doctor::build_needs(&of));
            ctx.request_repaint();
        });
        self.building.ask = Some(Ask { id, needs: None, rx: Some(rx), keep: true });
    }

    /// Build the release the app's card offers, now.
    pub(super) fn start_build(&mut self, i: usize) {
        let Some(row) = self.rows.get(i) else { return };
        let Some((rel, version)) = row.update().or(row.latest.as_ref()) else { return };
        let id = row.entry.id.clone();
        if self.shot.is_some() || self.jobs.contains_key(&id) {
            return;
        }
        let cancel = Cancel::default();
        let log: Arc<Mutex<Vec<String>>> = Arc::default();
        let (lines, ctx) = (log.clone(), self.ctx.clone());
        let line = move |l: &str| {
            // The progress line is drawn as the bar.
            if build::crate_count(l).is_some() {
                return;
            }
            if let Ok(mut g) = lines.lock() {
                g.push(l.to_string());
                if g.len() > LINES {
                    g.remove(0);
                }
            }
        };
        let saw = row.installed.as_ref().and_then(|i| i.version.as_ref());
        let p = build::start(&row.entry, rel, saw, cancel.clone(), line, move || ctx.request_repaint());
        self.building.runs.insert(id.clone(), Run { version: version.label(), cancel, log, started: Instant::now(), ended: None });
        self.notes.remove(&id);
        self.jobs.insert(id, p);
    }

    pub(super) fn build_finished(&mut self, id: &str, stage: &Stage) {
        if let Some(r) = self.building.runs.get_mut(id) {
            r.ended = Some((stage.clone(), r.started.elapsed()));
        }
    }

    pub(super) fn download_instead(&mut self, i: usize) {
        let Some(row) = self.rows.get(i) else { return };
        let (id, title) = (row.entry.id.clone(), row.entry.title.clone());
        self.set_builds(&id, false);
        self.notes.entry(id).or_insert_with(|| (t!("note-downloads", app = title.as_str()), false));
    }

    /// The Building card's line about the build files: how much room they take and a button
    /// that removes them.
    pub(super) fn build_files(&mut self, ui: &mut egui::Ui) {
        if let Some(rx) = &self.building.size_rx
            && let Ok(r) = rx.try_recv()
        {
            self.building.size_rx = None;
            match r {
                Ok(n) => {
                    self.building.size = Some(n);
                    self.building.clean_error = None;
                }
                Err(e) => self.building.clean_error = Some(e),
            }
        }
        if self.building.size.is_none() && self.building.clean_error.is_none() {
            if self.shot.is_some() {
                self.building.size = std::env::var("RIVET_MANAGER_BUILD_FILES").ok().and_then(|n| n.parse().ok()).or(Some(0));
            } else {
                self.building.measure(ui.ctx(), false);
            }
        }
        let busy = self.building.size_rx.is_some() || self.building.running();
        if let Some(n) = self.building.size.filter(|n| *n > 0) {
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.label(t!("settings-build-files", size = crate::install::size(n)));
                if ui.add_enabled(!busy, egui::Button::new(t!("settings-build-remove")).corner_radius(r_button())).clicked() && self.shot.is_none() {
                    self.building.measure(ui.ctx(), true);
                }
                if self.building.size_rx.is_some() {
                    widgets::spinner(ui);
                }
            });
        }
        if let Some(e) = &self.building.clean_error {
            ui.label(RichText::new(e).small().color(status(ui.ctx()).danger));
        }
    }

    /// Once nothing is set to build from source, its files go: they can take gigabytes.
    pub(super) fn clean_if_unused(&mut self) {
        if self.shot.is_some() || self.building.running() || build::any_wanted() {
            return;
        }
        self.building.measure(&self.ctx.clone(), true);
    }

    fn set_builds(&mut self, id: &str, source: bool) {
        // Following the switch for every app needs no answer of its own.
        let answer = (source != self.s.build_from_source).then_some(source);
        match answer {
            Some(a) => self.building.own.insert(id.to_string(), a),
            None => self.building.own.remove(id),
        };
        if self.shot.is_none()
            && let Err(e) = build::set_own(id, answer)
        {
            self.notes.insert(id.to_string(), (e, true));
        }
        if !source {
            self.clean_if_unused();
        }
    }

    /// The question before a build, and the one before closing over a build.
    pub(super) fn build_dialogs(&mut self, ctx: &egui::Context) {
        if ctx.input(|i| i.viewport().close_requested()) && self.building.running() {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.building.close_ask = !self.building.closing;
        }
        if self.building.close_ask {
            let title = t!("build-close-title");
            let q = Question::new(title, t!("build-close-yes")).line(t!("build-close-line")).no(t!("build-close-no"));
            match dialog::confirm(ctx, "manager-build-close", &q) {
                Some(Answer::Yes) => {
                    for r in self.building.runs.values() {
                        r.cancel.cancel();
                    }
                    self.building.close_ask = false;
                    self.building.closing = true;
                }
                Some(Answer::No) => self.building.close_ask = false,
                None => {}
            }
        }
        // Closed once every build has put back what was there.
        if self.building.closing && !self.building.running() {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
        self.ask_dialog(ctx);
    }

    fn ask_dialog(&mut self, ctx: &egui::Context) {
        let Some(mut ask) = self.building.ask.take() else { return };
        if let Some(rx) = &ask.rx
            && let Ok(needs) = rx.try_recv()
        {
            ask.needs = Some(needs);
            ask.rx = None;
        }
        let Some(i) = self.rows.iter().position(|r| r.entry.id == ask.id) else { return };
        let row = &self.rows[i];
        let version = row.update().or(row.latest.as_ref()).map(|(_, v)| v.label()).unwrap_or_default();
        let title = t!("build-title", app = row.entry.title.as_str());
        let line = t!("build-line", version = version);
        let q = Question::new(&title, t!("build-start")).line(&line);
        // git and Rust or nothing builds; a library or compiler this check misses (found
        // another way) shouldn't stop a build that would work.
        let ready = ask.needs.as_ref().is_some_and(|n| n.iter().filter(|n| matches!(n.name.as_str(), "git" | "Rust")).all(|n| n.here));
        let answer = dialog::form(ctx, "manager-build-ask", &q, ready, |ui| {
            ui.add_space(12.0);
            match &ask.needs {
                None => {
                    ui.horizontal(|ui| {
                        widgets::spinner(ui);
                        ui.label(t!("build-looking"));
                    });
                }
                Some(needs) => needs_list(ui, needs),
            }
            ui.add_space(10.0);
            ui.checkbox(&mut ask.keep, t!("build-keep"));
            false
        });
        match answer {
            Some(Answer::Yes) => {
                self.set_builds(&ask.id, ask.keep);
                self.building.shown = Some(ask.id.clone());
                self.start_build(i);
            }
            Some(Answer::No) => {}
            None => self.building.ask = Some(ask),
        }
    }

    /// The build that fills the Apps view.
    pub(super) fn build_view(&mut self, ui: &mut egui::Ui) {
        let Some(id) = self.building.shown.clone() else { return };
        let found = self.rows.iter().position(|r| r.entry.id == id).filter(|_| self.building.has(&id));
        let Some(i) = found else {
            self.building.shown = None;
            return;
        };
        let title = self.rows[i].entry.title.clone();
        let stage = self.jobs.get(&id).and_then(|p| p.lock().ok().map(|s| s.clone()));
        let tex = self.app_texture(&ui.ctx().clone(), i, 40.0);
        let run = &self.building.runs[&id];
        let log = run.log.lock().map(|l| l.clone()).unwrap_or_default();
        let version = run.version.clone();
        let ended = run.ended.clone();
        let took = ended.as_ref().map_or_else(|| run.started.elapsed(), |e| e.1);
        let weak = ui.visuals().weak_text_color();
        let st = status(ui.ctx());
        let (mut back, mut stop, mut again, mut open) = (false, false, false, false);
        ui.horizontal(|ui| {
            back = ui.add(egui::Button::new(t!("build-back")).corner_radius(r_button())).clicked();
        });
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            if let Some(t) = &tex {
                ui.add(egui::Image::from_texture(t).fit_to_exact_size(egui::Vec2::splat(40.0)));
            }
            ui.vertical(|ui| {
                ui.label(RichText::new(t!("build-title", app = title.as_str())).heading().color(ui.visuals().strong_text_color()));
                ui.label(RichText::new(t!("build-meta", version = version, time = clock(took), count = build::jobs())).font(fonts::ui_font(12.5)).color(weak));
            });
        });
        ui.add_space(10.0);
        match &ended {
            None => {
                let stage = stage.unwrap_or(Stage::Building { done: 0, total: 0 });
                let label = stage.label();
                ui.label(&label).announce();
                ui.add_space(4.0);
                widgets::progress_bar(ui, stage.fraction(), 8.0, &label);
                ui.add_space(8.0);
                stop = ui.add(egui::Button::new(t!("build-stop")).corner_radius(r_button())).clicked();
            }
            Some((end, _)) => {
                let (headline, color, detail) = match end {
                    Stage::Done(v) => (t!("build-done", app = title.as_str(), version = v.label()), st.success, None),
                    Stage::Unlisted(_, e) => (e.clone(), st.warning, None),
                    Stage::Cancelled => (t!("build-stopped").to_string(), ui.visuals().text_color(), None),
                    Stage::Failed(e) => (t!("build-couldnt", app = title.as_str()), st.danger, Some((e.clone(), doctor::build_missing(&log, Manager::here())))),
                    _ => (String::new(), weak, None),
                };
                ui.label(RichText::new(headline).font(fonts::ui_font(15.0)).strong().color(color)).announce();
                if let Some((error, missing)) = detail {
                    ui.add(egui::Label::new(error).wrap());
                    if let Some(m) = missing {
                        ui.add(egui::Label::new(RichText::new(m).color(st.warning)).wrap().selectable(true));
                    }
                }
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if matches!(end, Stage::Failed(_) | Stage::Cancelled) {
                        again = primary(ui, t!("build-again"));
                    }
                    open = ui.add(egui::Button::new(t!("build-log")).corner_radius(r_button())).clicked();
                });
            }
        }
        ui.add_space(10.0);
        egui::Frame::NONE.fill(ui.visuals().extreme_bg_color).corner_radius(rivet_look::theme::r_md()).inner_margin(egui::Margin::same(10)).show(ui, |ui| {
            ui.set_min_size(ui.available_size());
            egui::ScrollArea::vertical().auto_shrink([false, false]).stick_to_bottom(true).show(ui, |ui| {
                for l in &log {
                    ui.add(egui::Label::new(RichText::new(l).monospace().size(12.0 * rivet_look::fonts::scale()).color(weak)).wrap());
                }
            });
        });
        if back {
            self.building.shown = None;
        }
        if stop {
            self.building.cancel(&id);
        }
        if again {
            self.building.forget(&id);
            self.ask_build(i);
            self.building.shown = None;
        }
        if open && self.shot.is_none() {
            super::open_url(&build::log_path(&id).display().to_string());
        }
    }

    /// Checks: RIVET_MANAGER_BUILD=ask, running, done or failed shows Rivet Fetch's build.
    pub(super) fn sample_build(&mut self) {
        let Ok(what) = std::env::var("RIVET_MANAGER_BUILD") else { return };
        let Some(i) = self.rows.iter().position(|r| r.entry.id == "fetch") else { return };
        let id = "fetch".to_string();
        let title = self.rows[i].entry.title.clone();
        let version = self.rows[i].latest.as_ref().map(|(_, v)| v.clone());
        let Some(version) = version else { return };
        if what == "ask" {
            self.building.ask = Some(Ask { id, needs: Some(doctor::build_needs("fetch")), rx: None, keep: true });
            return;
        }
        let mut log: Vec<String> = ["Getting the newest source…", "   Compiling libc v0.2.191", "   Compiling rivet-xdg v0.2.0", "   Compiling rivet-fetch v0.2.0"].map(String::from).to_vec();
        let ended = match what.as_str() {
            "done" => {
                log.push("    Finished `release` profile [optimized] target(s) in 1m 12s".into());
                Some((Stage::Done(version.clone()), Duration::from_secs(74)))
            }
            "failed" => {
                log.push("error: linker `cc` not found".into());
                Some((Stage::Failed(format!("{title} didn't build from rivet-fetch-v0.1.1 (97fe667)")), Duration::from_secs(31)))
            }
            _ => {
                self.jobs.insert(id.clone(), Arc::new(Mutex::new(Stage::Building { done: 41, total: 63 })));
                None
            }
        };
        let started = Instant::now().checked_sub(Duration::from_secs(52)).unwrap_or_else(Instant::now);
        self.building.runs.insert(id.clone(), Run { version: version.label(), cancel: Cancel::default(), log: Arc::new(Mutex::new(log)), started, ended });
        self.building.shown = (what != "card").then_some(id);
    }
}

/// What a build needs, each said to be found or missing, with the command for what's missing.
fn needs_list(ui: &mut egui::Ui, needs: &[BuildNeed]) {
    let st = status(ui.ctx());
    for n in needs {
        let name = match n.name.as_str() {
            "Rust" => t!("build-need-rust", version = build::RUST),
            "C compiler" => t!("build-need-compiler").to_string(),
            other => other.to_string(),
        };
        let (word, color) = if n.here { (t!("build-found"), st.success) } else { (t!("build-missing"), st.danger) };
        ui.horizontal(|ui| {
            ui.label(name);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(RichText::new(word).color(color));
            });
        });
        if let Some(c) = &n.command {
            ui.horizontal(|ui| {
                ui.add(egui::Label::new(RichText::new(c.as_str()).monospace().small()).wrap());
                if ui.small_button(t!("build-copy")).clicked() {
                    ui.ctx().copy_text(c.to_string());
                }
            });
        }
    }
}
