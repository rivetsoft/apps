//! Adding an account, the same in every app: accounts already added on this computer first, then
//! the providers. Picking Google or Microsoft offers the ways in that provider allows: Rivet's
//! quick sign-in (when this build has Rivet's app), the person's own app, and for Gmail an app
//! password; iCloud, Yahoo, Fastmail and AOL take an app password; Other takes a server and a
//! password. The app draws it in its own window, does what was picked (`Picked`) and tells it
//! how that went (`busy`, `waiting`, `problem`).

use egui::{RichText, Vec2};
use rivet_i18n::t;
use rivet_look::widgets;

use super::{hint, link, problem};
use crate::hosts::{self, Host};
use crate::oauth::{Audience, Client, Provider, Service};
use crate::passwords::PasswordAccount;
use crate::store::{self, Entry, Kind};

/// What the person picked, for the app to do.
#[derive(Clone, Debug, PartialEq)]
pub enum Picked {
    /// An account already added, by another app or on the Online Accounts page.
    Existing(Entry),
    /// Sign in in the browser as `client` (the person's own app when `own`), for `services`.
    SignIn { provider: Provider, client: Client, own: bool, services: Vec<Service> },
    /// An account with a password, checked and kept by the app.
    Password { account: PasswordAccount, password: String },
    /// Mail's Other: find the servers for this address, then call [`Setup::found_servers`].
    Lookup(String),
    /// One of the app's own choices ([`Setup::extra`]).
    Extra(&'static str),
    /// Cancel (or Stop, while the browser is open) was pressed: the app stops what it started
    /// and closes the setup.
    Cancel,
}

/// How a Google or Microsoft account signs in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Route {
    Quick,
    Own,
    AppPassword,
}

/// A mail server's fields.
#[derive(Clone, Debug, Default)]
struct ServerField {
    host: String,
    port: String,
    security: &'static str,
}

impl ServerField {
    fn key(&self) -> String {
        if self.host.trim().is_empty() { String::new() } else { format!("{}:{}:{}", self.host.trim(), self.port.trim(), self.security) }
    }

    fn set(&mut self, key: &str) {
        if let Some((h, p, s)) = crate::passwords::mail_server(key) {
            self.host = h;
            self.port = p.to_string();
            self.security = match s {
                "starttls" => "starttls",
                "plain" => "plain",
                _ => "tls",
            };
        }
    }
}

const SECURITY: [&str; 3] = ["tls", "starttls", "plain"];

/// A connection security's name in its menu.
fn security_label(key: &str) -> &'static str {
    match key {
        "starttls" => "STARTTLS",
        "plain" => t!("security-none"),
        _ => "TLS",
    }
}

/// The account setup's state, kept by the app while its window is open.
pub struct Setup {
    service: Option<Service>,
    host: Option<Host>,
    route: Route,
    /// The app is adding the account: the fields are held.
    pub busy: bool,
    /// The browser is open to sign in.
    pub waiting: bool,
    /// What went wrong the last time, under the fields.
    pub problem: Option<String>,
    /// A name the app asks for too (Mail's "Your name"), with its label and hint.
    pub name: String,
    name_field: Option<(&'static str, &'static str)>,
    address: String,
    password: String,
    own: Client,
    imap: ServerField,
    smtp: ServerField,
    /// Mail's Other: a user name when the server doesn't sign in with the address.
    user: String,
    dav: String,
    show_servers: bool,
    /// The Online Accounts page's sign-ins: which apps it's for.
    services: Vec<Service>,
    usable: Vec<Entry>,
    stamp: Option<u64>,
    extras: Vec<(&'static str, &'static str)>,
    looked_up: String,
    /// For screenshots: the providers this build has Rivet's own app for, and no keyring or
    /// files read.
    sample: Option<Vec<Provider>>,
}

impl Setup {
    /// The setup for `service`'s app, or for the Online Accounts page (none: any app).
    pub fn new(service: Option<Service>) -> Setup {
        Setup {
            service,
            host: None,
            route: Route::Quick,
            busy: false,
            waiting: false,
            problem: None,
            name: String::new(),
            name_field: None,
            address: String::new(),
            password: String::new(),
            own: Client::default(),
            imap: ServerField { port: "993".into(), security: "tls", ..Default::default() },
            smtp: ServerField { port: "465".into(), security: "tls", ..Default::default() },
            user: String::new(),
            dav: String::new(),
            show_servers: false,
            services: vec![Service::Mail, Service::Calendar, Service::Contacts],
            usable: Vec::new(),
            stamp: None,
            extras: Vec::new(),
            looked_up: String::new(),
            sample: None,
        }
    }

    /// Ask for a name as well, under `label` with `hint` in the empty field.
    pub fn ask_name(mut self, label: &'static str, hint: &'static str) -> Setup {
        self.name_field = Some((label, hint));
        self
    }

    /// One of the app's own choices among the providers (Calendar's Burrow Bubble).
    pub fn extra(mut self, key: &'static str, label: &'static str) -> Setup {
        self.extras.push((key, label));
        self
    }

    /// Start at a provider instead of the list.
    pub fn at(mut self, host: Host) -> Setup {
        self.pick(host);
        self
    }

    /// For screenshots: sample accounts instead of this computer's, and the providers this build
    /// has Rivet's own app for (release builds: Google).
    pub fn sample(mut self, builtin: &[Provider], usable: Vec<Entry>) -> Setup {
        self.sample = Some(builtin.to_vec());
        self.usable = usable.into_iter().filter(|e| self.service.is_none_or(|s| e.usable_for(s))).collect();
        self.stamp = Some(0);
        self
    }

    /// For screenshots: fields filled in as someone would.
    pub fn sample_fields(mut self, address: &str, client_id: &str) -> Setup {
        self.address = address.into();
        self.password = "abcdefghijklmnop".into();
        self.own.id = client_id.into();
        self.own.secret = if client_id.is_empty() { String::new() } else { "GOCSPX-sample".into() };
        self
    }

    /// For screenshots: Other's server settings open.
    pub fn show_servers(mut self) -> Setup {
        self.show_servers = true;
        self
    }

    /// For screenshots: the way in shown for Google or Microsoft (`quick`, `own`, `password`).
    pub fn sample_route(mut self, route: &str) -> Setup {
        self.route = match route {
            "own" => Route::Own,
            "password" => Route::AppPassword,
            _ => Route::Quick,
        };
        self
    }

    /// The window's title for where the setup is.
    pub fn title(&self) -> String {
        match self.host {
            None => t!("setup-title").into(),
            Some(h) if h.key == hosts::OTHER.key => t!("setup-title").into(),
            Some(h) => t!("setup-title-provider", article = if h.name.starts_with(['A', 'E', 'I', 'O', 'U', 'i']) { "an" } else { "a" }, provider = h.name),
        }
    }

    /// About how tall the setup is where it is, for the app's window.
    pub fn height(&self) -> f32 {
        let base = match self.host {
            None => 150.0 + 34.0 * self.usable.len().min(4) as f32 + if self.usable.is_empty() { 0.0 } else { 30.0 },
            Some(h) if h.oauth.is_some() => match self.route {
                Route::Quick => 210.0,
                Route::Own => 290.0,
                Route::AppPassword => 250.0,
            },
            Some(h) if h.key == hosts::OTHER.key => {
                if self.service == Some(Service::Mail) || self.service.is_none() {
                    if self.show_servers || self.service.is_none() { 360.0 } else { 250.0 }
                } else {
                    260.0
                }
            }
            Some(_) => 230.0,
        };
        base + if self.name_field.is_some() && self.host.is_some() { 36.0 } else { 0.0 } + if self.problem.is_some() { 22.0 } else { 0.0 }
    }

    /// Whether the person is back at the list of providers.
    pub fn at_start(&self) -> bool {
        self.host.is_none()
    }

    /// The servers the app found for Mail's Other.
    pub fn found_servers(&mut self, imap: &str, smtp: &str) {
        self.imap.set(imap);
        self.smtp.set(smtp);
    }

    /// The address typed, for the app's own lookups.
    pub fn address(&self) -> &str {
        self.address.trim()
    }

    fn builtin(&self, p: Provider) -> bool {
        match &self.sample {
            Some(b) => b.contains(&p),
            None => p.builtin().is_some(),
        }
    }

    fn pick(&mut self, h: Host) {
        self.host = Some(h);
        self.problem = None;
        if let Some(p) = h.oauth {
            if self.sample.is_none()
                && let Some(c) = crate::clients::get(p)
            {
                self.own = c;
            }
            self.route = if self.builtin(p) {
                Route::Quick
            } else if self.sample.is_none() && crate::clients::has(p) {
                Route::Own
            } else if h.password_for(self.service.unwrap_or(Service::Mail)) && self.service.is_some() {
                Route::AppPassword
            } else {
                Route::Own
            };
        }
        if let Some(s) = h.imap {
            self.imap = ServerField { host: s.host.into(), port: s.port.to_string(), security: if s.tls { "tls" } else { "starttls" } };
        }
        if let Some(s) = h.smtp {
            self.smtp = ServerField { host: s.host.into(), port: s.port.to_string(), security: if s.tls { "tls" } else { "starttls" } };
        }
    }

    fn refresh(&mut self) {
        // The Online Accounts page lists every account itself.
        if self.sample.is_some() || self.service.is_none() {
            return;
        }
        let now = store::stamp();
        if self.stamp != Some(now) {
            self.stamp = Some(now);
            let service = self.service;
            self.usable = store::all().into_iter().filter(|e| service.is_none_or(|s| e.usable_for(s) && !e.apps().contains(&s))).collect();
        }
    }

    /// Draw the setup and its buttons. Gives what was picked, for the app to do.
    pub fn show(&mut self, ui: &mut egui::Ui) -> Option<Picked> {
        self.refresh();
        ui.spacing_mut().item_spacing = Vec2::new(8.0, 10.0);
        let mut picked = None;
        let held = self.busy || self.waiting;
        ui.add_enabled_ui(!held, |ui| match self.host {
            None => picked = self.list(ui),
            Some(h) => picked = self.provider(ui, h),
        });
        if self.waiting {
            hint(ui, t!("setup-waiting"));
        }
        if let Some(p) = &self.problem {
            problem(ui, p);
        }
        let mut cancel = false;
        ui.horizontal(|ui| {
            if self.host.is_none() {
                link(ui, t!("link-help"), super::DOCS);
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if let Some(h) = self.host {
                    let (label, ready) = self.action(h);
                    if ui.add_enabled_ui(!held && ready, |ui| widgets::primary_button(ui, label)).inner.clicked() {
                        picked = self.picked(h);
                    }
                }
                if ui.button(if self.waiting { t!("button-stop") } else { rivet_look::dialog::cancel() }).clicked() {
                    cancel = true;
                }
                if self.host.is_some() && !held && ui.button(t!("button-back")).clicked() {
                    self.host = None;
                    self.problem = None;
                }
            });
        });
        if cancel { Some(Picked::Cancel) } else { picked }
    }

    /// The first step: accounts already here, then the providers.
    fn list(&mut self, ui: &mut egui::Ui) -> Option<Picked> {
        let mut picked = None;
        let weak = ui.visuals().weak_text_color();
        if !self.usable.is_empty() {
            ui.label(RichText::new(t!("setup-already")).size(12.0 * rivet_look::fonts::scale()).strong().color(weak));
            for e in self.usable.iter().take(4) {
                ui.horizontal(|ui| {
                    ui.label(&e.user);
                    ui.label(RichText::new(e.host.name).color(weak).size(12.5 * rivet_look::fonts::scale()));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button(t!("button-use")).clicked() {
                            picked = Some(Picked::Existing(e.clone()));
                        }
                    });
                });
            }
            ui.add_space(4.0);
            ui.label(RichText::new(t!("setup-add-another")).size(12.0 * rivet_look::fonts::scale()).strong().color(weak));
        }
        let service = self.service;
        let hosts: Vec<Host> = hosts::ALL.into_iter().filter(|h| service.is_none_or(|s| h.serves(s))).collect();
        let mut chosen = None;
        ui.horizontal_wrapped(|ui| {
            for h in &hosts {
                if ui.button(if h.key == hosts::OTHER.key { t!("button-other-server") } else { h.name }).clicked() {
                    chosen = Some(*h);
                }
            }
            for (key, label) in &self.extras {
                if ui.button(*label).clicked() {
                    picked = Some(Picked::Extra(key));
                }
            }
        });
        if let Some(h) = chosen {
            self.pick(h);
        }
        picked
    }

    /// The ways into a Google or Microsoft account this provider and build allow.
    fn routes(&self, p: Provider, h: Host) -> Vec<(Route, &'static str)> {
        let mut out = Vec::new();
        if self.builtin(p) {
            out.push((Route::Quick, t!("route-quick")));
        }
        out.push((Route::Own, t!("route-own")));
        if h.password_for(Service::Mail) && self.service.is_none_or(|s| h.password_for(s)) {
            out.push((Route::AppPassword, t!("route-app-password")));
        }
        out
    }

    fn provider(&mut self, ui: &mut egui::Ui, h: Host) -> Option<Picked> {
        if let Some((label, empty)) = self.name_field {
            egui::Grid::new("setup-name").num_columns(2).spacing([12.0, 10.0]).min_col_width(96.0).show(ui, |ui| {
                ui.label(label);
                ui.add(egui::TextEdit::singleline(&mut self.name).hint_text(empty).desired_width(260.0)).accessible_name(label);
                ui.end_row();
            });
        }
        match h.oauth {
            Some(p) => self.signs_in(ui, p, h),
            None if h.key == hosts::OTHER.key => self.other(ui),
            None => {
                self.password_fields(ui, t!("field-app-password"));
                hint(ui, &t!("hint-app-password", provider = h.name));
                if let Some(url) = h.app_password {
                    link(ui, t!("link-make-app-password"), url);
                }
                None
            }
        }
    }

    fn signs_in(&mut self, ui: &mut egui::Ui, p: Provider, h: Host) -> Option<Picked> {
        let routes = self.routes(p, h);
        if !routes.iter().any(|(r, _)| *r == self.route) {
            self.route = routes[0].0;
        }
        if routes.len() > 1 {
            let before = self.route;
            widgets::segmented(ui, &mut self.route, &routes);
            if self.route != before {
                self.problem = None;
            }
        }
        match self.route {
            Route::Quick => {
                match p {
                    Provider::Google => hint(ui, t!("hint-quick-google")),
                    Provider::Microsoft => hint(ui, t!("hint-quick-microsoft")),
                }
                self.uses(ui);
            }
            Route::Own => {
                egui::Grid::new("setup-own").num_columns(2).spacing([12.0, 10.0]).min_col_width(96.0).show(ui, |ui| {
                    ui.label(t!("field-client-id"));
                    let r = ui.add(egui::TextEdit::singleline(&mut self.own.id).desired_width(260.0)).accessible_name(t!("field-client-id"));
                    // Google's console downloads the client as a JSON file: pasting it fills both.
                    if r.changed()
                        && let Some(c) = Client::from_json(&self.own.id)
                    {
                        self.own.id = c.id;
                        self.own.secret = c.secret;
                    }
                    ui.end_row();
                    if p.wants_secret() {
                        ui.label(t!("field-client-secret"));
                        ui.add(egui::TextEdit::singleline(&mut self.own.secret).password(true).desired_width(260.0)).accessible_name(t!("field-client-secret"));
                        ui.end_row();
                    } else {
                        ui.label(t!("field-accounts"));
                        let shown = audience_label(self.own.audience);
                        widgets::choice(ui, "setup-audience", shown, 244.0, 24.0, |ui| {
                            for a in Audience::ALL {
                                ui.selectable_value(&mut self.own.audience, a, audience_label(a));
                            }
                        });
                        ui.end_row();
                    }
                });
                self.uses(ui);
                hint(ui, &t!("hint-own-app", provider = p.name()));
                link(ui, &t!("link-own-app", provider = p.name()), &crate::own_app_docs(p));
            }
            Route::AppPassword => {
                self.password_fields(ui, t!("field-app-password"));
                hint(ui, t!("hint-two-step"));
                if let Some(url) = h.app_password {
                    link(ui, t!("link-make-app-password"), url);
                }
            }
        }
        if p == Provider::Microsoft {
            hint(ui, t!("hint-microsoft-browser"));
        } else if self.service.is_some_and(|s| s != Service::Mail && s != Service::Rivets) && self.route != Route::AppPassword && h.password_for(Service::Mail) {
            hint(ui, t!("hint-google-mail-only"));
        }
        None
    }

    /// The Online Accounts page's sign-in: which apps it's for, all in one consent.
    fn uses(&mut self, ui: &mut egui::Ui) {
        if self.service.is_some() {
            return;
        }
        ui.horizontal(|ui| {
            ui.label(t!("field-use-for"));
            for s in [Service::Mail, Service::Calendar, Service::Contacts] {
                let mut on = self.services.contains(&s);
                if widgets::checkbox(ui, &mut on, None, super::short_name(s)).changed() {
                    if on {
                        self.services.push(s);
                    } else {
                        self.services.retain(|x| *x != s);
                    }
                }
            }
        });
    }

    fn password_fields(&mut self, ui: &mut egui::Ui, password: &str) {
        egui::Grid::new("setup-password").num_columns(2).spacing([12.0, 10.0]).min_col_width(96.0).show(ui, |ui| {
            ui.label(t!("field-address"));
            ui.add(egui::TextEdit::singleline(&mut self.address).hint_text("name@example.com").desired_width(260.0)).accessible_name(t!("field-address"));
            ui.end_row();
            ui.label(password);
            ui.add(egui::TextEdit::singleline(&mut self.password).password(true).desired_width(260.0)).accessible_name(password);
            ui.end_row();
        });
    }

    /// Any other server: Mail's address, password and servers, or a calendar or contacts
    /// server's address, user name and password. The Online Accounts page asks for all of them.
    fn other(&mut self, ui: &mut egui::Ui) -> Option<Picked> {
        let mut picked = None;
        let mail = self.service.is_none_or(|s| s == Service::Mail);
        let dav = self.service.is_none_or(|s| s == Service::Calendar || s == Service::Contacts);
        egui::Grid::new("setup-other").num_columns(2).spacing([12.0, 10.0]).min_col_width(96.0).show(ui, |ui| {
            if dav && !mail {
                ui.label(t!("field-server"));
                ui.add(egui::TextEdit::singleline(&mut self.dav).hint_text("dav.example.org").desired_width(260.0)).accessible_name(t!("field-server"));
                ui.end_row();
            }
            let label = if mail { t!("field-address") } else { t!("field-user-name") };
            ui.label(label);
            let r = ui.add(egui::TextEdit::singleline(&mut self.address).hint_text(if mail { "name@example.com" } else { "" }).desired_width(260.0)).accessible_name(label);
            if mail && self.service.is_some() && r.lost_focus() && self.address.contains('@') && self.looked_up != self.address.trim() {
                self.looked_up = self.address.trim().to_string();
                picked = Some(Picked::Lookup(self.looked_up.clone()));
            }
            ui.end_row();
            ui.label(t!("field-password"));
            ui.add(egui::TextEdit::singleline(&mut self.password).password(true).desired_width(260.0)).accessible_name(t!("field-password"));
            ui.end_row();
        });
        if mail {
            if self.service.is_some() {
                widgets::checkbox(ui, &mut self.show_servers, None, t!("check-server-settings"));
            }
            if self.show_servers || self.service.is_none() {
                egui::Grid::new("setup-servers").num_columns(4).spacing([8.0, 8.0]).show(ui, |ui| {
                    for (label, f) in [(t!("field-incoming"), &mut self.imap), (t!("field-outgoing"), &mut self.smtp)] {
                        ui.label(label);
                        ui.add_sized([170.0, 24.0], egui::TextEdit::singleline(&mut f.host)).accessible_name(label);
                        ui.add_sized([52.0, 24.0], egui::TextEdit::singleline(&mut f.port)).accessible_name(t!("field-port"));
                        let shown = security_label(f.security);
                        widgets::choice(ui, label, shown, 84.0, 24.0, |ui| {
                            for k in SECURITY {
                                ui.selectable_value(&mut f.security, k, security_label(k));
                            }
                        });
                        ui.end_row();
                    }
                    ui.label(t!("field-user-name"));
                    ui.add_sized([170.0, 24.0], egui::TextEdit::singleline(&mut self.user).hint_text(t!("hint-your-address"))).accessible_name(t!("field-user-name"));
                    ui.end_row();
                });
            }
        }
        if self.service.is_none() {
            egui::Grid::new("setup-dav").num_columns(2).spacing([12.0, 10.0]).min_col_width(96.0).show(ui, |ui| {
                ui.label(t!("field-calendars"));
                ui.add(egui::TextEdit::singleline(&mut self.dav).hint_text(t!("hint-optional-dav")).desired_width(260.0)).accessible_name(t!("name-dav-server"));
                ui.end_row();
            });
        }
        hint(ui, t!("hint-keyring"));
        picked
    }

    /// The main button's label, and whether it can be pressed.
    fn action(&self, h: Host) -> (&'static str, bool) {
        let password_ready = self.address.trim().len() > 2 && !self.password.is_empty();
        match h.oauth {
            Some(p) => match self.route {
                Route::AppPassword => (if self.busy { t!("button-adding") } else { t!("button-add") }, password_ready),
                route => {
                    let own_ready = route == Route::Quick || (!self.own.id.trim().is_empty() && (!p.wants_secret() || !self.own.secret.trim().is_empty()));
                    (if self.waiting { t!("button-signing-in") } else { t!("button-sign-in") }, own_ready && (self.service.is_some() || !self.services.is_empty()))
                }
            },
            None if h.key == hosts::OTHER.key => {
                let servers = match self.service {
                    Some(Service::Mail) => !self.imap.host.trim().is_empty() && !self.smtp.host.trim().is_empty(),
                    Some(_) => !self.dav.trim().is_empty(),
                    None => !self.imap.host.trim().is_empty() || !self.dav.trim().is_empty(),
                };
                (if self.busy { t!("button-adding") } else { t!("button-add") }, password_ready && servers)
            }
            None => (if self.busy { t!("button-adding") } else { t!("button-add") }, password_ready && self.address.contains('@')),
        }
    }

    fn picked(&mut self, h: Host) -> Option<Picked> {
        self.problem = None;
        let services = match self.service {
            Some(s) => vec![s],
            None => self.services.clone(),
        };
        if let Some(p) = h.oauth
            && self.route != Route::AppPassword
        {
            let (client, own) = match self.route {
                Route::Own => (Client { id: self.own.id.trim().to_string(), secret: self.own.secret.trim().to_string(), audience: self.own.audience }, true),
                _ => (p.builtin().unwrap_or_default(), false),
            };
            return Some(Picked::SignIn { provider: p, client, own, services });
        }
        let user = self.address.trim();
        let mut account = PasswordAccount::at(&h, user);
        if h.key == hosts::OTHER.key {
            account.imap = self.imap.key();
            account.smtp = self.smtp.key();
            let dav = self.dav.trim().to_string();
            match self.service {
                Some(Service::Calendar) => account.caldav = dav,
                Some(Service::Contacts) => account.carddav = dav,
                Some(_) => {}
                None => {
                    account.caldav = dav.clone();
                    account.carddav = dav;
                }
            }
            if self.service.is_some_and(|s| s != Service::Mail) {
                account.imap.clear();
                account.smtp.clear();
            } else if !self.user.trim().is_empty() && self.user.trim() != user {
                account.address = user.to_string();
                account.user = self.user.trim().to_string();
                account.id = crate::passwords::id_for(h.key, &account.user);
            }
        }
        Some(Picked::Password { account, password: self.password.clone() })
    }
}

fn audience_label(a: Audience) -> &'static str {
    match a {
        Audience::Any => t!("audience-any"),
        Audience::Personal => t!("audience-personal"),
        Audience::Work => t!("audience-work"),
    }
}

/// A sample account for screenshots.
pub fn sample_entry(user: &str, host: Host, apps: Vec<Service>, own: bool) -> Entry {
    let kind = match host.oauth {
        Some(p) => {
            let mut s = crate::signins::merged_for(None, p, user, if own { "own" } else { "" }, &apps, None);
            s.apps = apps;
            Kind::SignIn(s)
        }
        None => {
            let mut a = PasswordAccount::at(&host, user);
            a.apps = apps;
            Kind::Password(a)
        }
    };
    Entry { id: format!("{}:{user}", host.key), user: user.into(), host, kind }
}
