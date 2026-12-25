//! The Online Accounts page, the same in Rivet Manager's settings and Rivet Shell's Settings: every
//! account on this computer with the apps using it, Add Account, Reconnect or New Password, and
//! Remove, which removes it for every app after saying which ones use it; then the person's own
//! Google and Microsoft apps. It reads the shared store, so an account added in an app shows here
//! within seconds, and one added here shows in the apps.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use egui::RichText;
use rivet_i18n::t;
use rivet_look::{dialog, widgets};

use super::setup::{Picked, Setup};
use super::{app_names, hint, problem};
use crate::oauth::Provider;
use crate::store::{self, Entry, Kind};

/// How the app draws a titled card, so the page's cards match its other pages'.
pub type Section<'a> = &'a dyn Fn(&mut egui::Ui, &str, &mut dyn FnMut(&mut egui::Ui));

/// The page's icon in a list of pages, as icon names to try in order.
pub const ICONS: &[&str] = &["goa-panel-symbolic", "system-users-symbolic", "avatar-default-symbolic"];

type Done = Arc<Mutex<Option<Result<String, String>>>>;

/// Work on a thread: adding, reconnecting or a new password.
struct Job {
    done: Done,
    cancel: Arc<AtomicBool>,
    /// The account it's for, so its row shows it; none while adding.
    for_id: Option<String>,
}

#[derive(Default)]
pub struct Page {
    adding: Option<Setup>,
    job: Option<Job>,
    removing: Option<Entry>,
    new_password: Option<(Entry, String)>,
    said: Option<(bool, String)>,
    entries: Vec<Entry>,
    own: Vec<(Provider, String)>,
    stamp: Option<u64>,
    /// For screenshots: these accounts and apps, nothing read.
    sample: bool,
}

impl Page {
    /// For screenshots: sample accounts and own apps, and the Add Account setup open when `adding`.
    pub fn sample(entries: Vec<Entry>, own: Vec<(Provider, String)>, adding: Option<Setup>) -> Page {
        Page { entries, own, adding, sample: true, stamp: Some(0), ..Default::default() }
    }

    /// For screenshots, the same in every app that shows the page: a Gmail account signed in with
    /// the person's own Google app and an iCloud app password; `add` opens Add Account.
    pub fn sample_named(which: &str) -> Page {
        use super::setup::sample_entry;
        use crate::Service;
        use crate::hosts::{GOOGLE, ICLOUD};
        let entries = vec![sample_entry("rivet@gmail.com", GOOGLE, vec![Service::Calendar, Service::Mail, Service::Contacts], true), sample_entry("rivet@icloud.com", ICLOUD, vec![Service::Mail, Service::Calendar], false)];
        let adding = (which == "add").then(|| Setup::new(None).sample(&[Provider::Google], entries.clone()));
        Page::sample(entries, vec![(Provider::Google, "1234567890-abc.apps.googleusercontent.com".into())], adding)
    }

    fn refresh(&mut self) {
        if self.sample {
            return;
        }
        let now = store::stamp();
        if self.stamp != Some(now) {
            self.stamp = Some(now);
            self.entries = store::all();
            self.own = [Provider::Google, Provider::Microsoft].into_iter().filter_map(|p| crate::clients::get_id(p).map(|id| (p, id))).collect();
        }
    }

    fn run(&mut self, ctx: &egui::Context, for_id: Option<String>, work: impl FnOnce(&AtomicBool) -> Result<String, String> + Send + 'static) {
        let done: Done = Arc::default();
        let cancel = Arc::new(AtomicBool::new(false));
        let (d, c, ctx) = (done.clone(), cancel.clone(), ctx.clone());
        std::thread::spawn(move || {
            let got = work(&c);
            if let Ok(mut x) = d.lock() {
                *x = Some(got);
            }
            ctx.request_repaint();
        });
        self.job = Some(Job { done, cancel, for_id });
    }

    fn poll(&mut self) {
        let Some(job) = &self.job else { return };
        let Some(got) = job.done.lock().ok().and_then(|mut d| d.take()) else { return };
        let adding = job.for_id.is_none();
        self.job = None;
        self.stamp = None;
        match got {
            Ok(said) => {
                if adding {
                    self.adding = None;
                }
                self.said = Some((true, said));
            }
            Err(e) => match self.adding.as_mut().filter(|_| adding) {
                Some(s) => {
                    s.busy = false;
                    s.waiting = false;
                    s.problem = Some(e);
                }
                None => self.said = Some((false, e)),
            },
        }
    }

    /// The card of the person's own Google and Microsoft apps.
    fn own_apps(&mut self, ui: &mut egui::Ui, section: Section) {
        section(ui, t!("section-own-apps"), &mut |ui| {
            for p in [Provider::Google, Provider::Microsoft] {
                ui.horizontal(|ui| {
                    ui.label(p.name());
                    match self.own.iter().find(|(q, _)| *q == p) {
                        Some((_, id)) => {
                            ui.add(egui::Label::new(RichText::new(id).monospace().size(12.0 * rivet_look::fonts::scale())).truncate());
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if ui.add(rivet_look::widgets::with_role(ui, egui::Button::new(t!("button-forget")), rivet_look::glow::Role::Danger)).on_hover_text(t!("tip-forget")).clicked() && !self.sample {
                                    let _ = crate::clients::clear(p);
                                    self.stamp = None;
                                }
                            });
                        }
                        None => {
                            ui.label(RichText::new(t!("own-app-not-set-up")).color(ui.visuals().weak_text_color()));
                        }
                    }
                });
            }
            hint(ui, t!("own-apps-hint"));
        });
    }

    /// Draw the page's cards with the app's `section`. `own_apps` is whether the card of the
    /// person's own Google and Microsoft apps is drawn: an app with a simple view leaves it out there.
    pub fn show(&mut self, ui: &mut egui::Ui, section: Section, own_apps: bool) {
        self.refresh();
        self.poll();
        let ctx = ui.ctx().clone();
        let mut add: Option<Picked> = None;
        let mut reconnect: Option<Entry> = None;
        section(ui, t!("section-accounts"), &mut |ui| {
            if let Some(setup) = self.adding.as_mut() {
                match setup.show(ui) {
                    Some(Picked::Cancel) => {
                        if let Some(j) = &self.job {
                            j.cancel.store(true, Ordering::Relaxed);
                        }
                        self.adding = None;
                    }
                    p => add = p,
                }
                return;
            }
            if self.entries.is_empty() {
                hint(ui, t!("accounts-none"));
            }
            let busy = self.job.as_ref().and_then(|j| j.for_id.clone());
            for (i, e) in self.entries.iter().enumerate() {
                if i > 0 {
                    ui.separator();
                }
                // The buttons are placed first, so the account's lines wrap in the room left of
                // them however long the words are.
                egui::Sides::new().shrink_left().show(
                    ui,
                    |ui| {
                        ui.vertical(|ui| {
                            ui.horizontal(|ui| {
                                ui.label(RichText::new(&e.user).strong());
                                widgets::tag(ui, host_name(e.host), ui.visuals().selection.bg_fill);
                            });
                            hint(ui, &describe(e));
                        });
                    },
                    |ui| {
                        if ui.add_enabled(busy.is_none(), egui::Button::new(t!("button-remove"))).clicked() {
                            self.removing = Some(e.clone());
                        }
                        let again = match e.kind {
                            Kind::SignIn(_) => t!("button-reconnect"),
                            Kind::Password(_) => t!("button-new-password"),
                        };
                        if busy.as_deref() == Some(e.id.as_str()) {
                            widgets::spinner(ui);
                        } else if ui.add_enabled(busy.is_none(), egui::Button::new(again)).clicked() {
                            reconnect = Some(e.clone());
                        }
                    },
                );
            }
            if let Some((ok, said)) = &self.said {
                if *ok { hint(ui, said) } else { problem(ui, said) }
            }
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                if ui.add_enabled(self.job.is_none(), egui::Button::new(t!("button-add-account"))).clicked() {
                    self.adding = Some(Setup::new(None));
                    self.said = None;
                }
                super::link(ui, t!("link-help"), super::DOCS);
            });
        });
        if own_apps {
            self.own_apps(ui, section);
        }
        if let Some(p) = add {
            self.add(&ctx, p);
        }
        if let Some(e) = reconnect {
            match &e.kind {
                Kind::SignIn(s) => {
                    let s = s.clone();
                    self.said = None;
                    self.run(&ctx, Some(e.id.clone()), move |cancel| crate::signins::reconnect(&s, cancel).map(|s| t!("said-reconnected", user = s.user)));
                }
                Kind::Password(_) => self.new_password = Some((e, String::new())),
            }
        }
        self.remove_window(&ctx);
        self.password_window(&ctx);
    }

    fn add(&mut self, ctx: &egui::Context, picked: Picked) {
        let Some(setup) = self.adding.as_mut() else { return };
        if self.sample {
            return;
        }
        match picked {
            Picked::SignIn { provider, client, own, services } => {
                setup.waiting = true;
                self.run(ctx, None, move |cancel| {
                    let tokens = crate::oauth::sign_in_services(provider, &client, &services, cancel)?;
                    if tokens.email.is_empty() {
                        return Err(t!("error-no-email", provider = provider.name()));
                    }
                    let s = crate::signins::keep_for(provider, &tokens.email, &client, own, &services, None, &tokens)?;
                    Ok(t!("said-added", user = s.user))
                });
            }
            Picked::Password { account, password } => {
                setup.busy = true;
                self.run(ctx, None, move |_| {
                    crate::verify::check(&account, &password, None)?;
                    let a = crate::passwords::keep(&account, &password, None)?;
                    Ok(t!("said-added", user = a.user))
                });
            }
            Picked::Existing(_) | Picked::Lookup(_) | Picked::Extra(_) | Picked::Cancel => {}
        }
    }

    fn remove_window(&mut self, ctx: &egui::Context) {
        let Some(e) = self.removing.clone() else { return };
        let title = t!("remove-title", user = e.user.as_str());
        let line = if e.apps().is_empty() { t!("remove-unused", provider = host_name(e.host)) } else { t!("remove-used", apps = app_names(e.apps()), count = e.apps().len(), provider = host_name(e.host)) };
        let q = dialog::Question::danger(&title, t!("remove-button")).line(&line);
        let Some(a) = dialog::confirm(ctx, ("accounts-remove", &e.id), &q) else { return };
        self.removing = None;
        if a == dialog::Answer::Yes && !self.sample {
            self.said = match store::remove(&e.id) {
                Ok(()) => Some((true, t!("said-removed", user = e.user.as_str()))),
                Err(err) => Some((false, t!("error-remove", user = e.user.as_str(), error = err))),
            };
            self.stamp = None;
        }
    }

    fn password_window(&mut self, ctx: &egui::Context) {
        let Some((e, mut text)) = self.new_password.take() else { return };
        let title = t!("password-title", user = e.user.as_str());
        let q = dialog::Question::new(&title, t!("password-save"));
        match dialog::ask_secret(ctx, ("accounts-password", &e.id), &q, &mut text, t!("field-app-password")) {
            None => self.new_password = Some((e, text)),
            Some(dialog::Answer::No) => {}
            Some(dialog::Answer::Yes) => {
                let Kind::Password(a) = e.kind.clone() else { return };
                self.said = None;
                self.run(ctx, Some(e.id.clone()), move |_| {
                    crate::verify::check(&a, &text, None)?;
                    crate::passwords::set_password(&a.id, &text)?;
                    Ok(t!("said-password-saved", user = a.user))
                });
            }
        }
    }
}

/// An account's second line: the apps using it, and how it signs in.
fn describe(e: &Entry) -> String {
    let used = if e.apps().is_empty() { "none" } else { "some" };
    let how = match &e.kind {
        Kind::SignIn(_) if e.own_app() => "own",
        Kind::SignIn(_) => "rivet",
        Kind::Password(_) => "password",
    };
    t!("account-line", used = used, apps = app_names(e.apps()), count = e.apps().len(), how = how)
}

/// A provider's name as shown: Other is a word, the rest are names.
pub(crate) fn host_name(h: crate::hosts::Host) -> &'static str {
    if h.key == crate::hosts::OTHER.key { t!("host-other") } else { h.name }
}
