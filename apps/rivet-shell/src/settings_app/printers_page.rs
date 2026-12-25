//! The Printers page: each CUPS printer with its state and queue, and adding one (`printers.rs`).
//! Read on a thread, only while the page shows.

use rivet_i18n::t;
use std::sync::{Arc, Mutex};

use eframe::egui;

use super::connect::{quiet, row};
use super::{SettingsApp, controls, hint, section};
use crate::glyph;
use crate::printers::{self, FindError, Found, Job, Printer, Printers};

/// What a change was asked from, so only that card says how it went.
const ADDING: &str = "";

#[derive(Default)]
struct Shared {
    printers: Printers,
    /// Read at least once, and a reading under way.
    read: bool,
    reading: bool,
    /// The queue (or `ADDING`) a change is running for.
    busy: Option<String>,
    /// What went wrong, and the card it happened on.
    error: Option<(String, String)>,
    found: Option<Vec<Found>>,
    searching: bool,
    /// CUPS lets only an administrator look for printers.
    search_needs_admin: bool,
}

pub(super) struct State {
    /// Screenshots: made-up printers, and nothing is run.
    demo: bool,
    shared: Arc<Mutex<Shared>>,
    read_at: f64,
    /// The address being typed.
    address: String,
    /// The queue Remove was pressed for, to be asked again.
    removing: Option<String>,
}

impl State {
    pub(super) fn new(demo: bool) -> State {
        let mut shared = Shared::default();
        let mut removing = None;
        if demo {
            // Checks: RIVET_SHELL_PRINTERS=missing|stopped|none shows the page without printers,
            // =add with some found, =remove with Remove's question.
            let how = std::env::var("RIVET_SHELL_PRINTERS").unwrap_or_default();
            shared.read = true;
            shared.printers = match how.as_str() {
                "missing" => Printers::Missing,
                "stopped" => Printers::Stopped,
                "none" => Printers::None,
                _ => printers::demo(),
            };
            if how == "add" {
                shared.printers = Printers::None;
                shared.found = Some(printers::demo_found());
            }
            if how == "remove" {
                removing = Some("Office".to_string());
            }
        }
        State { demo, shared: Arc::new(Mutex::new(shared)), read_at: -10.0, address: String::new(), removing }
    }

    /// Each frame the page shows: read again every three seconds, one reading at a time.
    pub(super) fn tend(&mut self, ctx: &egui::Context) {
        let now = ctx.input(|i| i.time);
        if self.demo || now - self.read_at < 3.0 {
            return;
        }
        let Ok(mut s) = self.shared.lock() else { return };
        if s.reading {
            return;
        }
        (s.reading, self.read_at) = (true, now);
        drop(s);
        let (shared, ctx) = (self.shared.clone(), ctx.clone());
        std::thread::spawn(move || {
            let printers = printers::read();
            if let Ok(mut s) = shared.lock() {
                (s.printers, s.read, s.reading) = (printers, true, false);
            }
            ctx.request_repaint();
        });
    }

    /// Do `work` on a thread for the card `on`, then read again.
    fn run(&mut self, ctx: &egui::Context, on: &str, work: impl FnOnce() -> Result<(), String> + Send + 'static) {
        if self.demo {
            return;
        }
        let on = on.to_string();
        if let Ok(mut s) = self.shared.lock() {
            s.busy = Some(on.clone());
            s.error = None;
        }
        let (shared, ctx) = (self.shared.clone(), ctx.clone());
        std::thread::spawn(move || {
            let result = work();
            let printers = printers::read();
            if let Ok(mut s) = shared.lock() {
                s.busy = None;
                s.error = result.err().map(|e| (on, e));
                s.printers = printers;
            }
            ctx.request_repaint();
        });
    }

    fn find(&mut self, ctx: &egui::Context, as_admin: bool) {
        if self.demo {
            return;
        }
        if let Ok(mut s) = self.shared.lock() {
            s.searching = true;
            s.error = None;
        }
        let (shared, ctx) = (self.shared.clone(), ctx.clone());
        std::thread::spawn(move || {
            let result = printers::find(as_admin);
            if let Ok(mut s) = shared.lock() {
                s.searching = false;
                match result {
                    Ok(found) => (s.found, s.search_needs_admin) = (Some(found), false),
                    Err(FindError::NeedsAdmin) => s.search_needs_admin = true,
                    Err(FindError::Other(e)) => s.error = Some((ADDING.to_string(), e)),
                }
            }
            ctx.request_repaint();
        });
    }
}

fn state_word(state: printers::State) -> &'static str {
    match state {
        printers::State::Ready => t!("set-printers-ready"),
        printers::State::Printing => t!("set-printers-printing"),
        printers::State::Paused => t!("set-printers-paused"),
        printers::State::Offline => t!("set-printers-offline"),
        printers::State::OutOfPaper => t!("set-printers-out-of-paper"),
        printers::State::Attention => t!("set-printers-needs-attention"),
    }
}

fn job_line(job: &Job) -> String {
    let state = if job.printing {
        t!("set-printers-printing")
    } else if job.held {
        t!("set-printers-paused")
    } else {
        t!("set-printers-waiting")
    };
    format!("{state} · {} · {}", job.owner, rivet_i18n::fmt::size(job.bytes))
}

fn trouble(ui: &mut egui::Ui, error: &str) {
    ui.add_space(4.0);
    ui.add(egui::Label::new(egui::RichText::new(format!("{error}.")).size(12.0 * rivet_look::fonts::scale()).color(rivet_look::theme::status(ui.ctx()).danger)).wrap());
}

fn open(url: &str) {
    crate::sys::spawn("xdg-open", &[url]);
}

/// What one press on a printer's card asks for.
enum Ask {
    Default,
    Pause(bool),
    TestPage,
    Confirm,
    Keep,
    Remove,
    Cancel(String),
    Hold(String, bool),
}

/// One printer's card: how it is, what can be done with it, and what waits in its queue.
fn printer_card(ui: &mut egui::Ui, p: &Printer, busy: bool, removing: bool, error: Option<&str>) -> Option<Ask> {
    let mut ask = None;
    let can_test = printers::test_page_file().is_some();
    let ready = p.state != printers::State::Paused;
    section(ui, p.title(), &mut |ui| {
        let printing = p.state == printers::State::Printing;
        let detail = [if p.default { t!("set-printers-default") } else { "" }, p.location.as_str()].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(" · ");
        row(ui, &|painter, c, col| glyph::printer(painter, c, col), state_word(p.state), &detail, printing, &mut |_| {});
        // The whole row is greyed at once: a button greyed by itself doesn't wrap.
        ui.add_enabled_ui(!busy, |ui| {
            ui.horizontal_wrapped(|ui| {
                if removing {
                    ui.label(t!("set-printers-remove-this-printer", name = p.title()));
                    if controls::danger(ui, t!("set-printers-remove")).clicked() {
                        ask = Some(Ask::Remove);
                    }
                    if controls::button(ui, controls::Icon::Back, t!("set-printers-keep-it")).clicked() {
                        ask = Some(Ask::Keep);
                    }
                    return;
                }
                if !p.default && controls::button(ui, controls::Icon::Check, t!("set-printers-set-as-default")).clicked() {
                    ask = Some(Ask::Default);
                }
                let (icon, label) = if ready { (controls::Icon::Off, t!("set-printers-pause-printer")) } else { (controls::Icon::Play, t!("set-printers-resume-printer")) };
                if controls::button(ui, icon, label).clicked() {
                    ask = Some(Ask::Pause(ready));
                }
                if can_test && controls::button(ui, controls::Icon::Play, t!("set-printers-print-test-page")).clicked() {
                    ask = Some(Ask::TestPage);
                }
                if controls::button(ui, controls::Icon::Out, t!("set-printers-advanced-settings")).on_hover_text(t!("set-printers-opens-cups-in-the-browser")).clicked() {
                    open(&printers::web_page(Some(&p.name)));
                }
                if controls::danger(ui, t!("set-printers-remove")).clicked() {
                    ask = Some(Ask::Confirm);
                }
            });
        });
        if let Some(e) = error {
            trouble(ui, e);
        }
        if p.jobs.is_empty() {
            return;
        }
        controls::rule(ui);
        controls::subhead(ui, t!("set-printers-queue"));
        for job in &p.jobs {
            let title = if job.title.is_empty() { job.id.as_str() } else { job.title.as_str() };
            row(ui, &|painter, c, col| glyph::page(painter, c, col), title, &job_line(job), job.printing, &mut |ui| {
                if controls::button_if(ui, !busy, controls::Icon::Off, t!("set-printers-cancel-job")).clicked() {
                    ask = Some(Ask::Cancel(job.id.clone()));
                }
                // CUPS holds only a job that hasn't started.
                if !job.printing {
                    let (icon, label) = if job.held { (controls::Icon::Play, t!("set-printers-resume-job")) } else { (controls::Icon::Off, t!("set-printers-pause-job")) };
                    if controls::button_if(ui, !busy, icon, label).clicked() {
                        ask = Some(Ask::Hold(job.id.clone(), !job.held));
                    }
                }
            });
        }
    });
    ask
}

impl SettingsApp {
    pub(super) fn printers_page(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        self.printers.tend(&ctx);
        let (all, read, busy, error, found, searching, needs_admin) = match self.printers.shared.lock() {
            Ok(s) => (s.printers.clone(), s.read, s.busy.clone(), s.error.clone(), s.found.clone(), s.searching, s.search_needs_admin),
            Err(_) => return,
        };
        if !read {
            section(ui, "Printers", &mut |ui| quiet(ui, t!("set-printers-reading")));
            return;
        }
        let simple = self.s.settings_simple;
        let error_on = |card: &str| error.as_ref().filter(|(on, _)| on == card).map(|(_, e)| e.as_str());
        match &all {
            Printers::Missing => {
                section(ui, "Printers", &mut |ui| {
                    quiet(ui, t!("set-printers-printing-needs-cups"));
                    hint(ui, t!("set-printers-install-the-cups-package"));
                });
                return;
            }
            Printers::Stopped => {
                section(ui, "Printers", &mut |ui| {
                    quiet(ui, t!("set-printers-cups-isnt-running"));
                    // Simple says where the command is; Advanced shows it.
                    if simple {
                        hint(ui, t!("set-printers-advanced-has-the-command"));
                        return;
                    }
                    hint(ui, t!("set-printers-install-cups-then-start-it"));
                    // The command is systemd's; elsewhere the hint above is all there is.
                    static SYSTEMD: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
                    if *SYSTEMD.get_or_init(|| std::path::Path::new("/run/systemd/system").is_dir() || std::env::args().any(|a| a == "--screenshot")) {
                        controls::command(ui, t!("set-printers-start-cups"), "sudo systemctl enable --now cups");
                    }
                });
                return;
            }
            Printers::None => section(ui, "Printers", &mut |ui| quiet(ui, t!("set-printers-no-printers-yet"))),
            Printers::List(list) => {
                for p in list {
                    let removing = self.printers.removing.as_deref() == Some(p.name.as_str());
                    let Some(ask) = printer_card(ui, p, busy.is_some(), removing, error_on(&p.name)) else { continue };
                    let name = p.name.clone();
                    match ask {
                        Ask::Default => self.printers.run(&ctx, &p.name, move || printers::set_default(&name)),
                        Ask::Pause(on) => self.printers.run(&ctx, &p.name, move || printers::set_paused(&name, on)),
                        Ask::TestPage => self.printers.run(&ctx, &p.name, move || printers::test_page(&name)),
                        Ask::Confirm => self.printers.removing = Some(name),
                        Ask::Keep => self.printers.removing = None,
                        Ask::Remove => {
                            self.printers.removing = None;
                            self.printers.run(&ctx, &p.name, move || printers::remove(&name));
                        }
                        Ask::Cancel(job) => self.printers.run(&ctx, &p.name, move || printers::cancel(&job)),
                        Ask::Hold(job, held) => self.printers.run(&ctx, &p.name, move || printers::hold(&job, held)),
                    }
                }
            }
        }

        let known: Vec<String> = match &all {
            Printers::List(list) => list.iter().map(|p| p.uri.clone()).collect(),
            _ => Vec::new(),
        };
        let mut add: Option<Found> = None;
        let mut find: Option<bool> = None;
        let adding = busy.as_deref() == Some(ADDING);
        section(ui, "Add a printer", &mut |ui| {
            ui.horizontal_wrapped(|ui| {
                let label = if searching { t!("set-printers-looking") } else { t!("set-printers-find-printers") };
                if controls::primary_if(ui, !searching && busy.is_none(), controls::Icon::Plus, label).clicked() {
                    find = Some(false);
                }
                if needs_admin && controls::button_if(ui, !searching, controls::Icon::Forward, t!("set-printers-find-as-administrator")).clicked() {
                    find = Some(true);
                }
            });
            if needs_admin {
                hint(ui, t!("set-printers-finding-printers-needs-an-administrator"));
            }
            if let Some(found) = &found {
                let new: Vec<&Found> = found.iter().filter(|f| !known.contains(&f.uri)).collect();
                if new.is_empty() {
                    quiet(ui, t!("set-printers-no-new-printers-found"));
                }
                for f in new {
                    row(ui, &|painter, c, col| glyph::printer(painter, c, col), &f.name, &f.uri, false, &mut |ui| {
                        if controls::button_if(ui, busy.is_none(), controls::Icon::Plus, t!("set-printers-add")).clicked() {
                            add = Some(f.clone());
                        }
                    });
                }
            }
            controls::rule(ui);
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut self.printers.address).hint_text(t!("set-printers-address")).desired_width(220.0)).accessible_name(t!("set-printers-address"));
                let typed = printers::address(&self.printers.address);
                if controls::button_if(ui, busy.is_none() && typed.is_some(), controls::Icon::Plus, t!("set-printers-add")).clicked() {
                    add = typed;
                }
            });
            hint(ui, t!("set-printers-a-host-name-or-a-device-address"));
            if adding {
                quiet(ui, t!("set-printers-adding"));
            }
            if let Some(e) = error_on(ADDING) {
                trouble(ui, e);
            }
        });
        if let Some(as_admin) = find {
            self.printers.find(&ctx, as_admin);
        }
        if let Some(f) = add {
            self.printers.address.clear();
            self.printers.run(&ctx, ADDING, move || printers::add(&f));
        }
    }
}
