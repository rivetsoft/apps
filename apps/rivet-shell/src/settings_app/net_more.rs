//! The Network page past joining and leaving: a saved connection's settings (addresses, DNS,
//! the proxy, joining by itself, metered), a network as a QR code, joining one that isn't
//! listed (hidden, or Enterprise), and the hotspot. NetworkManager does the work (`netcfg.rs`),
//! on threads, so the page never waits for it.

use rivet_i18n::t;
use std::sync::{Arc, Mutex};

use eframe::egui::{self, Color32, Rect, Sense, Vec2};

use super::connect::quiet;
use super::{SettingsApp, Want, controls, hint, section};
use crate::netcfg::{self, Details, EapMethod, Hotspot, Inner, Metered, Method, Security, WifiNew};

/// A QR code's width in squares, and each square dark or not.
type Qr = (usize, Vec<bool>);

#[derive(Default)]
struct Shared {
    /// A connection read for the editor: the row it belongs to, and it or what went wrong.
    loaded: Option<(String, Result<Details, String>)>,
    busy: bool,
    error: Option<String>,
    /// The code showing, and the row it belongs to.
    qr: Option<(String, Qr)>,
    /// None: this computer's Wi-Fi can't be a hotspot, or it isn't known yet.
    hotspot: Option<Hotspot>,
    /// The network typed in was joined.
    joined: bool,
}

/// The connection whose settings are open.
struct Open {
    /// The row: `wifi:NAME` or `wired:ADAPTER`.
    key: String,
    /// As NetworkManager has it (None: still being read), and as edited.
    before: Option<Details>,
    edit: Details,
}

pub(super) struct State {
    /// Screenshots: made-up settings, and nothing is run.
    demo: bool,
    shared: Arc<Mutex<Shared>>,
    open: Option<Open>,
    /// The network being typed in.
    join: Option<WifiNew>,
    hot_name: String,
    hot_password: String,
    /// The hotspot's fields were filled from how it was last set up.
    hot_filled: bool,
    read_at: f64,
}

const HOTSPOT_KEY: &str = "hotspot";

impl State {
    pub(super) fn new(demo: bool) -> State {
        let mut st = State { demo, shared: Arc::default(), open: None, join: None, hot_name: String::new(), hot_password: String::new(), hot_filled: false, read_at: -10.0 };
        if !demo {
            return st;
        }
        // Checks: RIVET_SHELL_SHOW=net-details, net-join or hotspot opens that part.
        let show = std::env::var("RIVET_SHELL_SHOW").unwrap_or_default();
        let home = t!("shot-home");
        let mut shared = Shared { hotspot: Some(Hotspot { device: "wlan0".into(), on: show == "hotspot", ssid: "Den".into(), password: "open sesame 42".into() }), ..Default::default() };
        match show.as_str() {
            "net-details" => {
                let d = Details { uuid: "1".into(), name: home.into(), wifi: true, key_mgmt: "wpa-psk".into(), autoconnect: true, v4: netcfg::Ip { method: Method::Manual, address: "192.168.1.24/24".into(), gateway: "192.168.1.1".into(), dns: "1.1.1.1, 9.9.9.9".into() }, ..Default::default() };
                let key = format!("wifi:{home}");
                shared.qr = netcfg::qr(&netcfg::qr_text(home, "WPA", "correct horse battery", false)).map(|q| (key.clone(), q));
                st.open = Some(Open { key, before: Some(d.clone()), edit: d });
            }
            "net-join" => st.join = Some(WifiNew { ssid: "Campus".into(), hidden: true, security: Security::Enterprise, eap: netcfg::Eap { identity: "ada@example.edu".into(), password: "secret".into(), ca_cert: "/home/ada/campus.pem".into(), ..Default::default() }, ..Default::default() }),
            "hotspot" => shared.qr = netcfg::qr(&netcfg::qr_text("Den", "WPA", "open sesame 42", false)).map(|q| (HOTSPOT_KEY.to_string(), q)),
            _ => {}
        }
        st.shared = Arc::new(Mutex::new(shared));
        st
    }

    /// Do `work` on a thread; what it returns then changes what the page shows.
    fn go(&self, ctx: &egui::Context, work: impl FnOnce() -> Box<dyn FnOnce(&mut Shared) + Send> + Send + 'static) {
        if self.demo {
            return;
        }
        if let Ok(mut s) = self.shared.lock() {
            s.busy = true;
            s.error = None;
        }
        let (shared, ctx) = (self.shared.clone(), ctx.clone());
        std::thread::spawn(move || {
            let then = work();
            if let Ok(mut s) = shared.lock() {
                s.busy = false;
                then(&mut s);
            }
            ctx.request_repaint();
        });
    }

    /// Each frame the Network page shows: read the hotspot every three seconds, and take in
    /// what the threads have read.
    pub(super) fn tend(&mut self, ctx: &egui::Context) {
        let now = ctx.input(|i| i.time);
        if !self.demo && now - self.read_at >= 3.0 {
            self.read_at = now;
            let (shared, ctx) = (self.shared.clone(), ctx.clone());
            std::thread::spawn(move || {
                static DEVICE: std::sync::OnceLock<Option<String>> = std::sync::OnceLock::new();
                let hotspot = DEVICE.get_or_init(netcfg::hotspot_device).as_deref().map(netcfg::hotspot);
                if let Ok(mut s) = shared.lock()
                    && s.hotspot != hotspot
                {
                    s.hotspot = hotspot;
                    ctx.request_repaint();
                }
            });
        }
        let Ok(mut s) = self.shared.lock() else { return };
        if let Some((key, read)) = s.loaded.take()
            && let Some(o) = self.open.as_mut().filter(|o| o.key == key)
        {
            match read {
                Ok(d) => {
                    o.edit = d.clone();
                    o.before = Some(d);
                }
                Err(e) => {
                    s.error = Some(e);
                    self.open = None;
                }
            }
        }
        if std::mem::take(&mut s.joined) {
            self.join = None;
        }
        if !self.hot_filled
            && let Some(h) = &s.hotspot
        {
            self.hot_filled = true;
            self.hot_name = if h.ssid.is_empty() { std::fs::read_to_string("/etc/hostname").map(|n| n.trim().to_string()).unwrap_or_default() } else { h.ssid.clone() };
            self.hot_password = h.password.clone();
        }
    }

    /// Whether the row `key`'s settings are open.
    pub(super) fn is_open(&self, key: &str) -> bool {
        self.open.as_ref().is_some_and(|o| o.key == key)
    }

    /// Open the settings of the connection called `name` under the row `key`, or close them.
    pub(super) fn toggle(&mut self, ctx: &egui::Context, key: &str, name: &str, wifi: bool) {
        if self.is_open(key) {
            self.open = None;
            return;
        }
        if self.demo {
            return;
        }
        self.open = Some(Open { key: key.to_string(), before: None, edit: Details::default() });
        if let Ok(mut s) = self.shared.lock() {
            s.qr = None;
        }
        let (key, name) = (key.to_string(), name.to_string());
        self.go(ctx, move || {
            let read = netcfg::find(&name, wifi).ok_or_else(|| t!("net-this-connection-isnt-saved").to_string()).and_then(|s| netcfg::read(&s.uuid));
            Box::new(move |s| s.loaded = Some((key, read)))
        });
    }

    /// Start typing in a network, with what is known of it filled in.
    pub(super) fn type_in(&mut self, n: WifiNew) {
        self.join = Some(n);
        if let Ok(mut s) = self.shared.lock() {
            s.error = None;
        }
    }

    /// The file picker chose a certificate or key for the network being typed in.
    pub(super) fn chose(&mut self, which: u8, path: &std::path::Path) {
        if let Some(j) = self.join.as_mut() {
            let path = path.to_string_lossy().into_owned();
            match which {
                0 => j.eap.ca_cert = path,
                1 => j.eap.client_cert = path,
                _ => j.eap.private_key = path,
            }
        }
    }
}

/// A choice from a short list, named for screen readers by `label`.
fn pick<T: PartialEq + Copy>(ui: &mut egui::Ui, id: &str, label: &str, value: &mut T, choices: &[(T, &str)]) {
    let now = choices.iter().find(|(v, _)| v == value).map_or("", |c| c.1);
    egui::ComboBox::from_id_salt(id)
        .selected_text(now)
        .show_ui(ui, |ui| {
            for (v, words) in choices {
                if ui.selectable_label(v == value, *words).clicked() {
                    *value = *v;
                }
            }
        })
        .response
        .accessible_name(label);
}

/// A text field in a grid's second column, named for screen readers by its label.
fn field(ui: &mut egui::Ui, value: &mut String, label: &str, example: &str, secret: bool) -> egui::Response {
    ui.add(egui::TextEdit::singleline(value).password(secret).hint_text(example).desired_width(240.0)).accessible_name(label)
}

/// A QR code, dark on white whatever the desktop's colors, so every phone reads it.
fn qr_code(ui: &mut egui::Ui, (width, squares): &Qr, name: &str) {
    let (edge, side) = (10.0, 172.0);
    let cell = ((side - 2.0 * edge) / *width as f32).floor().max(1.0);
    let side = cell * *width as f32 + 2.0 * edge;
    let (r, response) = ui.allocate_exact_size(Vec2::splat(side), Sense::hover());
    response.accessible_name(name);
    let p = ui.painter();
    p.rect_filled(r, rivet_look::theme::r_sm(), Color32::WHITE);
    for (i, _) in squares.iter().enumerate().filter(|(_, dark)| **dark) {
        let at = r.min + Vec2::new(edge + (i % width) as f32 * cell, edge + (i / width) as f32 * cell);
        p.rect_filled(Rect::from_min_size(at, Vec2::splat(cell)), 0.0, Color32::BLACK);
    }
}

/// What went wrong, in the danger color.
fn trouble(ui: &mut egui::Ui, text: &str) {
    ui.add(egui::Label::new(egui::RichText::new(text).size(12.0 * rivet_look::fonts::scale()).color(rivet_look::theme::status(ui.ctx()).danger)).wrap());
}

/// One protocol's rows in the settings grid.
fn ip_rows(ui: &mut egui::Ui, id: &str, label: &str, ip: &mut netcfg::Ip, auto: &str, examples: (&str, &str, &str)) {
    ui.label(label);
    pick(ui, id, label, &mut ip.method, &[(Method::Auto, auto), (Method::Manual, t!("set-net-manual")), (Method::Off, t!("set-net-off"))]);
    ui.end_row();
    if ip.method == Method::Manual {
        ui.label(t!("set-net-address"));
        field(ui, &mut ip.address, t!("set-net-address"), examples.0, false);
        ui.end_row();
        ui.label(t!("set-net-gateway"));
        field(ui, &mut ip.gateway, t!("set-net-gateway"), examples.1, false);
        ui.end_row();
    }
    if ip.method != Method::Off {
        ui.label(t!("set-net-dns-servers"));
        field(ui, &mut ip.dns, t!("set-net-dns-servers"), if ip.method == Method::Manual { examples.2 } else { t!("set-net-from-the-network") }, false);
        ui.end_row();
    }
}

impl SettingsApp {
    /// The settings of the row `key`'s connection, under it, while they are open.
    pub(super) fn net_details(&mut self, ui: &mut egui::Ui, key: &str) {
        if !self.net.is_open(key) {
            return;
        }
        let ctx = ui.ctx().clone();
        let simple = self.s.settings_simple;
        let (busy, error, qr) = match self.net.shared.lock() {
            Ok(s) => (s.busy, s.error.clone(), s.qr.as_ref().filter(|(k, _)| k == key).map(|(_, q)| q.clone())),
            Err(_) => return,
        };
        let Some(o) = self.net.open.as_mut() else { return };
        let Some(before) = o.before.clone() else {
            ui.horizontal(|ui| {
                ui.add_space(34.0);
                quiet(ui, t!("set-vpn-page-reading"));
            });
            return;
        };
        let (mut apply, mut share, mut close) = (false, false, false);
        ui.horizontal(|ui| {
            ui.add_space(34.0);
            ui.vertical(|ui| {
                ui.add_space(4.0);
                let d = &mut o.edit;
                rivet_look::prefs::grid(ui, &format!("shell-net-{key}"), |ui| {
                    ui.label(t!("set-net-join-by-itself"));
                    controls::switch(ui, &mut d.autoconnect, "").accessible_name(t!("set-net-join-by-itself"));
                    ui.end_row();
                    ui.label(t!("set-net-metered")).on_hover_text(t!("set-net-apps-that-check-hold-back-big-downloads-on-a-metered"));
                    pick(ui, "shell-net-metered", t!("set-net-metered"), &mut d.metered, &[(Metered::Auto, t!("set-net-automatic")), (Metered::Yes, t!("set-net-yes")), (Metered::No, t!("set-net-no"))]);
                    ui.end_row();
                    ip_rows(ui, "shell-net-v4", "IPv4", &mut d.v4, t!("set-net-automatic-dhcp"), ("192.168.1.24/24", "192.168.1.1", "1.1.1.1, 9.9.9.9"));
                    if !simple {
                        ip_rows(ui, "shell-net-v6", "IPv6", &mut d.v6, t!("set-net-automatic"), ("fd00::24/64", "fd00::1", "2606:4700:4700::1111"));
                        ui.label(t!("set-net-proxy"));
                        pick(ui, "shell-net-proxy", t!("set-net-proxy"), &mut d.proxy_auto, &[(false, t!("set-net-none")), (true, t!("set-net-automatic"))]);
                        ui.end_row();
                        if d.proxy_auto {
                            ui.label(t!("set-net-setup-address")).on_hover_text(t!("set-net-where-the-proxys-setup-file-is-empty-the-network-s"));
                            field(ui, &mut d.pac_url, t!("set-net-setup-address"), "http://proxy.example/setup.pac", false);
                            ui.end_row();
                        }
                    }
                });
                ui.add_space(6.0);
                let changed = *d != before;
                let problem = if changed { netcfg::problem(d) } else { None };
                if let Some(p) = problem {
                    trouble(ui, p);
                } else if let Some(e) = &error {
                    trouble(ui, &format!("{e}."));
                }
                ui.horizontal(|ui| {
                    apply = controls::primary_if(ui, changed && problem.is_none() && !busy, controls::Icon::Check, t!("set-net-apply")).clicked();
                    // A network that signs in with a name has no one password to hand over.
                    if before.wifi && before.key_mgmt != "wpa-eap" && qr.is_none() {
                        share = controls::button_if(ui, !busy, controls::Icon::Out, t!("set-net-share")).on_hover_text(t!("set-net-shows-a-code-a-phones-camera-reads-to-join")).clicked();
                    }
                    close = controls::button(ui, controls::Icon::Off, t!("set-net-close")).clicked();
                });
                if let Some(q) = &qr {
                    ui.add_space(6.0);
                    qr_code(ui, q, &t!("set-net-code-to-join", name = before.name.as_str()));
                    hint(ui, &t!("set-net-point-a-phones-camera-at-the-code-to-join", name = before.name.as_str()));
                }
                ui.add_space(6.0);
            });
        });
        let key = key.to_string();
        if apply {
            let after = o.edit.clone();
            self.net.go(&ctx, move || {
                let done = netcfg::apply(&before, &after);
                let read = netcfg::read(&after.uuid);
                Box::new(move |s| {
                    s.error = done.err();
                    // What was typed stays when it couldn't be saved.
                    if s.error.is_none() {
                        s.loaded = Some((key, read));
                    }
                })
            });
        } else if share {
            self.net.go(&ctx, move || {
                let code = netcfg::share(&["uuid", &before.uuid]).and_then(|text| netcfg::qr(&text).ok_or_else(|| t!("net-this-network-cant-be-shared-as-a-code").to_string()));
                Box::new(move |s| match code {
                    Ok(q) => s.qr = Some((key, q)),
                    Err(e) => s.error = Some(e),
                })
            });
        } else if close {
            self.net.open = None;
        }
    }

    /// Under the list of networks: the button that starts typing one in, or the form.
    pub(super) fn net_join(&mut self, ui: &mut egui::Ui, look_again: &mut bool) {
        let ctx = ui.ctx().clone();
        if self.net.join.is_none() {
            ui.horizontal(|ui| {
                *look_again = controls::button(ui, controls::Icon::Reset, t!("set-connect-look-again")).clicked();
                if controls::button(ui, controls::Icon::Plus, t!("set-net-join-another-network")).on_hover_text(t!("set-net-for-a-network-that-hides-its-name-or-signs-you-in")).clicked() {
                    self.net.join = Some(WifiNew { hidden: true, ..Default::default() });
                }
            });
            return;
        }
        let (busy, error) = self.net.shared.lock().map(|s| (s.busy, s.error.clone())).unwrap_or_default();
        let can_ask = !self.file_picker.busy() && self.shot.is_none();
        let Some(j) = self.net.join.as_mut() else { return };
        controls::rule(ui);
        let mut browse: Option<u8> = None;
        let mut file = |ui: &mut egui::Ui, value: &mut String, label: &str, which: u8| {
            ui.label(label);
            ui.horizontal(|ui| {
                field(ui, value, label, "", false);
                if ui.add_enabled_ui(can_ask, |ui| controls::icon_button(ui, controls::Icon::Folder)).inner.on_hover_text(t!("set-net-choose-a-file")).clicked() {
                    browse = Some(which);
                }
            });
            ui.end_row();
        };
        rivet_look::prefs::grid(ui, "shell-net-join", |ui| {
            ui.label(t!("set-net-network-name"));
            field(ui, &mut j.ssid, t!("set-net-network-name"), "", false);
            ui.end_row();
            ui.label(t!("set-net-security"));
            pick(ui, "shell-net-security", t!("set-net-security"), &mut j.security, &[(Security::Open, t!("set-net-none")), (Security::Password, t!("set-connect-password")), (Security::Wpa3, t!("set-net-password-wpa3-only")), (Security::Enterprise, t!("set-net-enterprise"))]);
            ui.end_row();
            match j.security {
                Security::Open => {}
                Security::Password | Security::Wpa3 => {
                    ui.label(t!("set-connect-password"));
                    field(ui, &mut j.password, t!("set-connect-password"), "", true);
                    ui.end_row();
                }
                Security::Enterprise => {
                    let e = &mut j.eap;
                    ui.label(t!("set-net-sign-in-with"));
                    pick(ui, "shell-net-eap", t!("set-net-sign-in-with"), &mut e.method, &[(EapMethod::Peap, "PEAP"), (EapMethod::Ttls, "TTLS"), (EapMethod::Tls, t!("set-net-a-certificate-tls"))]);
                    ui.end_row();
                    if e.method == EapMethod::Ttls {
                        ui.label(t!("set-net-password-sent-as"));
                        pick(ui, "shell-net-inner", t!("set-net-password-sent-as"), &mut e.inner, &[(Inner::Mschapv2, "MSCHAPv2"), (Inner::Pap, "PAP")]);
                        ui.end_row();
                    }
                    ui.label(t!("set-net-username"));
                    field(ui, &mut e.identity, t!("set-net-username"), "", false);
                    ui.end_row();
                    if e.method == EapMethod::Tls {
                        file(ui, &mut e.client_cert, t!("set-net-your-certificate"), 1);
                        file(ui, &mut e.private_key, t!("set-net-your-key"), 2);
                        ui.label(t!("set-net-keys-password"));
                        field(ui, &mut e.key_password, t!("set-net-keys-password"), "", true);
                        ui.end_row();
                    } else {
                        ui.label(t!("set-connect-password"));
                        field(ui, &mut e.password, t!("set-connect-password"), "", true);
                        ui.end_row();
                    }
                    file(ui, &mut e.ca_cert, t!("set-net-networks-certificate"), 0);
                }
            }
        });
        if j.security == Security::Enterprise && j.eap.ca_cert.trim().is_empty() {
            hint(ui, t!("set-net-without-its-certificate-the-network-isnt-checked-bef"));
        }
        if let Some(e) = &error {
            trouble(ui, &format!("{e}."));
        }
        ui.add_space(6.0);
        let (mut join, mut cancel) = (false, false);
        ui.horizontal(|ui| {
            join = controls::primary_if(ui, j.ready() && !busy, controls::Icon::Forward, if busy { t!("set-connect-connecting") } else { t!("set-connect-join") }).clicked();
            cancel = controls::button(ui, controls::Icon::Off, t!("set-connect-cancel")).clicked();
        });
        if let Some(which) = browse {
            let title = match which {
                0 => t!("set-net-networks-certificate"),
                1 => t!("set-net-your-certificate"),
                _ => t!("set-net-your-key"),
            };
            self.file_picker.ask(Want::NetFile(which), rivet_xdg::portal::Ask::open(title));
        } else if join {
            let n = j.clone();
            self.net.go(&ctx, move || {
                let done = netcfg::join(&n);
                Box::new(move |s| match done {
                    Ok(()) => s.joined = true,
                    Err(e) => s.error = Some(e),
                })
            });
        } else if cancel {
            self.net.join = None;
            if let Ok(mut s) = self.net.shared.lock() {
                s.error = None;
            }
        }
    }

    /// The hotspot's card, on a computer whose Wi-Fi can be one.
    pub(super) fn hotspot_card(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let (hotspot, busy, qr, error) = match self.net.shared.lock() {
            Ok(s) => (s.hotspot.clone(), s.busy, s.qr.as_ref().filter(|(k, _)| k == HOTSPOT_KEY).map(|(_, q)| q.clone()), s.error.clone()),
            Err(_) => return,
        };
        // What went wrong shows where it was asked for: here unless a form above is open.
        let error = error.filter(|_| self.net.open.is_none() && self.net.join.is_none());
        let Some(h) = hotspot else { return };
        let mut want: Option<bool> = None;
        section(ui, "Hotspot", &mut |ui| {
            let mut on = h.on;
            let ready = h.on || netcfg::hotspot_ready(&self.net.hot_name, &self.net.hot_password);
            if ui.add_enabled_ui(ready && !busy, |ui| controls::master(ui, &mut on, t!("set-net-hotspot"))).inner.changed() {
                want = Some(on);
            }
            controls::rule(ui);
            if h.on {
                rivet_look::prefs::grid(ui, "shell-net-hotspot-on", |ui| {
                    ui.label(t!("set-net-network-name"));
                    ui.label(&h.ssid);
                    ui.end_row();
                    ui.label(t!("set-connect-password"));
                    ui.label(&h.password);
                    ui.end_row();
                });
                if let Some(q) = &qr {
                    ui.add_space(6.0);
                    qr_code(ui, q, &t!("set-net-code-to-join", name = h.ssid.as_str()));
                }
            } else {
                rivet_look::prefs::grid(ui, "shell-net-hotspot", |ui| {
                    ui.label(t!("set-net-network-name"));
                    field(ui, &mut self.net.hot_name, t!("set-net-network-name"), "", false);
                    ui.end_row();
                    ui.label(t!("set-connect-password"));
                    field(ui, &mut self.net.hot_password, t!("set-connect-password"), t!("set-net-8-characters-or-more"), false);
                    ui.end_row();
                });
                hint(ui, t!("set-net-shares-this-computers-connection-wi-fi-leaves-its-ow"));
            }
            if let Some(e) = &error {
                trouble(ui, &format!("{e}."));
            }
        });
        // The code for the hotspot that is on: made here, from what was just read.
        if h.on && qr.is_none() && !self.net.demo {
            let code = netcfg::qr(&netcfg::qr_text(&h.ssid, "WPA", &h.password, false));
            if let (Some(q), Ok(mut s)) = (code, self.net.shared.lock()) {
                s.qr = Some((HOTSPOT_KEY.to_string(), q));
            }
        }
        if let Some(on) = want {
            let (device, name, password) = (h.device.clone(), self.net.hot_name.clone(), self.net.hot_password.clone());
            self.net.go(&ctx, move || {
                let done = netcfg::set_hotspot(&device, on, &name, &password);
                let now = netcfg::hotspot(&device);
                Box::new(move |s| {
                    s.error = done.err();
                    s.hotspot = Some(now);
                    if s.qr.as_ref().is_some_and(|(k, _)| k == HOTSPOT_KEY) {
                        s.qr = None;
                    }
                })
            });
        }
    }
}
