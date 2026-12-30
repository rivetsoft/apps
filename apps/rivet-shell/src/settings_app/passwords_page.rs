//! The Passwords page: what Rivet Lockbox keeps (keyring.rs is the side that talks to it), with
//! Copy and Delete, each asked about first, Unlock for a locked keyring, a new keyring password
//! and when it locks. Only there when Rivet Lockbox is. Read on a thread, only while the page
//! shows. Passwords are never read here: Copy asks the shell, which reads the one password and
//! holds the clipboard for it.

use rivet_i18n::t;
use std::sync::{Arc, Mutex};

use eframe::egui;

use super::connect::{quiet, row};
use super::{SettingsApp, controls, hint, section};
use crate::glyph;
use crate::keyring::{self, Status};

#[derive(Default)]
struct Shared {
    status: Status,
    /// Read at least once.
    read: bool,
    error: Option<String>,
    /// The last import's counts: (added, already here).
    imported: Option<(u32, u32)>,
    importing: bool,
}

/// What's being asked about one password.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Ask {
    Copy,
    Delete,
}

pub(super) struct State {
    /// Screenshots: made-up passwords, and nothing is run.
    demo: bool,
    shared: Arc<Mutex<Shared>>,
    read_at: f64,
    find: String,
    /// The password being asked about (its object path), and what for.
    asking: Option<(String, Ask)>,
    /// The password last copied, and when.
    copied: Option<(String, f64)>,
    /// (lock when the screen locks, lock before sleep), as the settings file has them.
    switches: Option<(bool, bool)>,
}

impl State {
    pub(super) fn new(demo: bool) -> State {
        let shared = Shared { status: if demo { keyring::demo() } else { Status::default() }, read: demo, ..Default::default() };
        State { demo, shared: Arc::new(Mutex::new(shared)), read_at: -10.0, find: String::new(), asking: None, copied: None, switches: None }
    }

    /// Each frame the page shows: read again every three seconds.
    fn tend(&mut self, ctx: &egui::Context) {
        let now = ctx.input(|i| i.time);
        if self.demo || now - self.read_at < 3.0 {
            return;
        }
        self.read_at = now;
        let (shared, ctx) = (self.shared.clone(), ctx.clone());
        std::thread::spawn(move || {
            let status = keyring::read();
            if let Ok(mut s) = shared.lock() {
                s.status = status;
                s.read = true;
            }
            ctx.request_repaint();
        });
    }

    /// Do `work` on a thread, then read again soon; what went wrong shows on the page.
    fn run(&mut self, ctx: &egui::Context, work: impl FnOnce() -> Result<(), String> + Send + 'static) {
        if self.demo {
            return;
        }
        let (shared, ctx) = (self.shared.clone(), ctx.clone());
        std::thread::spawn(move || {
            let result = work();
            let status = keyring::read();
            if let Ok(mut s) = shared.lock() {
                s.error = result.err();
                s.status = status;
            }
            ctx.request_repaint();
        });
    }
}

/// Whether a password matches what's typed in the search field.
fn matches(i: &keyring::Item, find: &str) -> bool {
    let find = find.trim().to_lowercase();
    find.is_empty() || [&i.label, &i.app, &i.account].iter().any(|s| s.to_lowercase().contains(&find))
}

/// The line under a password: who it's for, and when it changed.
fn detail(i: &keyring::Item) -> String {
    let mut parts: Vec<String> = [&i.app, &i.account].iter().filter(|s| !s.is_empty()).map(|s| s.to_string()).collect();
    if let Some(when) = chrono::DateTime::from_timestamp(i.modified as i64, 0).filter(|_| i.modified > 0) {
        let date = rivet_i18n::fmt::date(&when.with_timezone(&chrono::Local));
        parts.push(t!("set-passwords-changed-date", date = date.as_str()));
    }
    parts.join(" · ")
}

impl SettingsApp {
    pub(super) fn passwords_page(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        self.passwords.tend(&ctx);
        let (status, read, error, imported, importing) = match self.passwords.shared.lock() {
            Ok(s) => (s.status.clone(), s.read, s.error.clone(), s.imported, s.importing),
            Err(_) => return,
        };
        if !read {
            section(ui, "Saved passwords", &mut |ui| quiet(ui, t!("set-passwords-reading")));
            return;
        }
        if !status.running {
            section(ui, "Saved passwords", &mut |ui| quiet(ui, t!("set-passwords-the-keyring-isnt-running")));
            return;
        }
        let now = ctx.input(|i| i.time);
        let st = &mut self.passwords;
        if st.copied.as_ref().is_some_and(|(_, at)| now - at > keyring_clears()) {
            st.copied = None;
        }
        let (mut unlock, mut copy, mut delete, mut import) = (None::<String>, None::<String>, None::<String>, false);
        section(ui, "Saved passwords", &mut |ui| {
            if !status.serving && !status.other.is_empty() {
                hint(ui, &t!("set-passwords-other-keyring-answers", other = status.other.as_str()));
                if controls::button_if(ui, !importing, controls::Icon::Download, t!("set-passwords-import-passwords")).clicked() {
                    import = true;
                }
                if importing {
                    quiet(ui, &t!("set-passwords-importing", other = status.other.as_str()));
                }
                if let Some((added, here)) = imported {
                    quiet(ui, &t!("set-passwords-imported-counts", added = added as i64, here = here as i64));
                }
                ui.add_space(6.0);
            }
            let any = status.collections.iter().any(|c| !c.items.is_empty());
            if any {
                ui.add(egui::TextEdit::singleline(&mut st.find).hint_text(t!("set-passwords-search")).desired_width(260.0)).accessible_name(t!("set-passwords-search"));
                ui.add_space(4.0);
            }
            if status.collections.is_empty() {
                quiet(ui, t!("set-passwords-none-yet"));
            }
            for c in &status.collections {
                if c.locked {
                    row(ui, &|p, at, col| glyph::lock(p, at, col), &c.label, t!("set-passwords-locked"), false, &mut |ui| {
                        if controls::button(ui, controls::Icon::Forward, t!("set-passwords-unlock")).clicked() {
                            unlock = Some(c.id.clone());
                        }
                    });
                    continue;
                }
                if c.items.is_empty() && status.collections.len() == 1 {
                    quiet(ui, t!("set-passwords-none-yet"));
                }
                for i in c.items.iter().filter(|i| matches(i, &st.find)) {
                    let asking = st.asking.as_ref().filter(|(p, _)| *p == i.path).map(|(_, a)| *a);
                    let copied = st.copied.as_ref().is_some_and(|(p, _)| *p == i.path);
                    let line = if copied { t!("set-passwords-copied-cleared-in-30-seconds").to_string() } else { detail(i) };
                    let label = if i.label.is_empty() { t!("set-passwords-untitled") } else { i.label.as_str() };
                    row(ui, &|p, at, col| glyph::lock(p, at, col), label, &line, false, &mut |ui| match asking {
                        None => {
                            if controls::button(ui, controls::Icon::Copy, t!("set-passwords-copy")).clicked() {
                                st.asking = Some((i.path.clone(), Ask::Copy));
                            }
                            if controls::trash(ui, true, t!("set-passwords-delete")).clicked() {
                                st.asking = Some((i.path.clone(), Ask::Delete));
                            }
                        }
                        Some(Ask::Copy) => {
                            if controls::primary(ui, controls::Icon::Copy, t!("set-passwords-copy-password")).clicked() {
                                copy = Some(i.path.clone());
                            }
                            if controls::button(ui, controls::Icon::Back, t!("set-passwords-keep")).clicked() {
                                st.asking = None;
                            }
                        }
                        Some(Ask::Delete) => {
                            if controls::danger(ui, t!("set-passwords-delete")).clicked() {
                                delete = Some(i.path.clone());
                            }
                            if controls::button(ui, controls::Icon::Back, t!("set-passwords-keep")).clicked() {
                                st.asking = None;
                            }
                        }
                    });
                    match asking {
                        Some(Ask::Copy) => hint(ui, t!("set-passwords-it-leaves-the-clipboard-after-30-seconds")),
                        Some(Ask::Delete) => hint(ui, t!("set-passwords-apps-will-ask-for-it-again")),
                        None => {}
                    }
                }
            }
            if let Some(e) = &error {
                ui.add_space(4.0);
                ui.add(egui::Label::new(egui::RichText::new(format!("{} {e}", t!("set-passwords-that-didnt-work"))).size(12.0 * rivet_look::fonts::scale()).color(rivet_look::theme::status(ui.ctx()).danger)).wrap());
            }
        });

        let login = status.collections.iter().find(|c| c.id == "login").or(status.collections.first()).map(|c| c.id.clone());
        let any_open = status.collections.iter().any(|c| !c.locked);
        let (mut change, mut lock_now) = (false, false);
        let switches = st.switches.get_or_insert_with(|| if st.demo { (true, true) } else { keyring::settings() });
        let mut changed = false;
        section(ui, "Keyring", &mut |ui| {
            ui.horizontal_wrapped(|ui| {
                if controls::button_if(ui, login.is_some(), controls::Icon::Sliders, t!("set-passwords-change-password")).clicked() {
                    change = true;
                }
                if controls::button_if(ui, any_open, controls::Icon::Off, t!("set-passwords-lock-now")).clicked() {
                    lock_now = true;
                }
            });
            controls::rule(ui);
            changed |= controls::switch(ui, &mut switches.0, t!("set-passwords-lock-when-the-screen-locks")).changed();
            changed |= controls::switch(ui, &mut switches.1, t!("set-passwords-lock-before-the-computer-sleeps")).changed();
        });
        let switches = *switches;

        if import && !self.passwords.demo {
            if let Ok(mut s) = self.passwords.shared.lock() {
                s.importing = true;
                s.error = None;
            }
            let (shared, ctx) = (self.passwords.shared.clone(), ctx.clone());
            std::thread::spawn(move || {
                let result = keyring::import();
                let status = keyring::read();
                if let Ok(mut s) = shared.lock() {
                    s.importing = false;
                    match result {
                        Ok(counts) => s.imported = Some(counts),
                        Err(e) => s.error = Some(e),
                    }
                    s.status = status;
                }
                ctx.request_repaint();
            });
        }
        if let Some(id) = unlock {
            self.passwords.run(&ctx, move || keyring::unlock(&id));
        }
        if let Some(path) = copy {
            self.passwords.asking = None;
            if !self.passwords.demo {
                match crate::ipc::send(&format!("keyring copy {path}")) {
                    Ok(()) => self.passwords.copied = Some((path, now)),
                    Err(e) => self.passwords.shared.lock().map(|mut s| s.error = Some(e)).unwrap_or(()),
                }
            }
        }
        if let Some(path) = delete {
            self.passwords.asking = None;
            self.passwords.run(&ctx, move || keyring::delete(&path));
        }
        if change && let Some(id) = login {
            self.passwords.run(&ctx, move || keyring::change_password(&id));
        }
        if lock_now {
            self.passwords.run(&ctx, keyring::lock_all);
        }
        if changed {
            self.passwords.run(&ctx, move || keyring::set_settings(switches.0, switches.1));
        }
        if self.passwords.copied.is_some() {
            ctx.request_repaint_after(std::time::Duration::from_secs(1));
        }
    }
}

fn keyring_clears() -> f64 {
    crate::clip::SECRET_FOR.as_secs_f64()
}
