//! The Network and Bluetooth pages: Wi-Fi networks and Bluetooth devices as lists, with the same
//! listing and joining the panel's popups use (`radio.rs`), read only while one of the two pages
//! is showing.

use rivet_i18n::t;
use std::sync::{Arc, Mutex};

use eframe::egui::{self, Color32, Pos2, Sense, Vec2};

use super::{SettingsApp, controls, section};
use crate::bluez::{self, Answer, Ask};
use crate::glyph;
use crate::radio::{self, BtDevice, Job, Link, RadioLive, Radios, WifiNet, Wired};

/// What the open device's settings show beyond the list, read on a thread.
#[derive(Default)]
struct BtMore {
    /// A headset's or speaker's sound, and whose it is.
    sound: Option<(String, Option<bluez::Sound>)>,
    /// Whether files can be sent from here (None: not known yet).
    can_send: Option<bool>,
}

/// Whether Wi-Fi and Bluetooth are on (None: not known yet, or there is no such radio).
#[derive(Clone, Copy, Default)]
struct Power {
    wifi: Option<bool>,
    bt: Option<bool>,
}

pub(super) struct State {
    /// The thread that lists and connects; started the first time a page needs it.
    live: Option<RadioLive>,
    /// Screenshots: made-up networks and devices, and nothing is run.
    demo: Option<Radios>,
    power: Arc<Mutex<Power>>,
    /// When the switches were last read, and when one was last pressed (what was pressed shows
    /// until the radio has had time to follow).
    read_at: f64,
    pressed: Option<(u8, bool, f64)>,
    /// The network a password is being typed for, and what is typed.
    ask: Option<(String, String)>,
    /// The Bluetooth device whose settings are open (its address).
    bt_open: Option<String>,
    bt_more: Arc<Mutex<BtMore>>,
    bt_read_at: f64,
    /// The code being typed for a device that asks for one.
    bt_code: String,
    /// Trust as last switched (the device, on, when), shown until BlueZ has followed.
    bt_trust: Option<(String, bool, f64)>,
}

impl State {
    pub(super) fn new(demo: bool) -> State {
        let mut st = State {
            live: None,
            demo: demo.then(crate::shot::demo_radios),
            power: Arc::new(Mutex::new(if demo { Power { wifi: Some(true), bt: Some(true) } } else { Power::default() })),
            read_at: -10.0,
            pressed: None,
            ask: None,
            bt_open: None,
            bt_more: Arc::default(),
            bt_read_at: -10.0,
            bt_code: String::new(),
            bt_trust: None,
        };
        // Checks: RIVET_SHELL_SHOW=bt-details opens the first device's settings, and bt-pair
        // has the device nearby ask whether its code matches.
        if let Some(radios) = st.demo.as_mut() {
            match std::env::var("RIVET_SHELL_SHOW").as_deref() {
                Ok("bt-details") => {
                    let mac = radios.bt.first().map(|d| d.mac.clone()).unwrap_or_default();
                    let profile = |name: &str, label: String| bluez::Profile { name: name.into(), label };
                    let sound = bluez::Sound { card: String::new(), active: "a2dp-sink".into(), profiles: vec![profile("a2dp-sink", format!("{} (AAC)", t!("bt-sound-music"))), profile("headset-head-unit", format!("{} (mSBC)", t!("bt-sound-calls")))] };
                    st.bt_more = Arc::new(Mutex::new(BtMore { sound: Some((mac.clone(), Some(sound))), can_send: Some(true) }));
                    st.bt_open = Some(mac);
                }
                Ok("bt-pair") => {
                    radios.bt_ask = radios.bt.iter().find(|d| !d.paired).map(|d| (d.mac.clone(), Ask::Confirm("482913".into())));
                    radios.busy = radios.bt_ask.as_ref().map(|(mac, _)| mac.clone());
                }
                _ => {}
            }
        }
        st
    }

    /// The file picker chose a file for the device at `mac`.
    pub(super) fn send_file(&self, mac: String, file: std::path::PathBuf) {
        self.run(Job::BtSend(mac, file));
    }

    /// Each frame: list what the page showing needs (`radio::WIFI`, `radio::BT`), or stop
    /// (`radio::NONE`).
    pub(super) fn tend(&mut self, ctx: &egui::Context, which: u8) {
        if self.demo.is_some() {
            return;
        }
        if which == radio::NONE {
            if let Some(l) = &self.live {
                l.want(radio::NONE);
            }
            return;
        }
        let live = self.live.get_or_insert_with(|| {
            let ctx = ctx.clone();
            radio::start(move || ctx.request_repaint())
        });
        live.want(which);
        let now = ctx.input(|i| i.time);
        // The open device's sound, and whether files can be sent, every three seconds.
        if which == radio::BT
            && now - self.bt_read_at >= 3.0
            && let Some(mac) = self.bt_open.clone()
        {
            self.bt_read_at = now;
            let (more, ctx) = (self.bt_more.clone(), ctx.clone());
            std::thread::spawn(move || {
                let known = more.lock().ok().and_then(|m| m.can_send);
                let (sound, can_send) = (bluez::sound(&mac), known.unwrap_or_else(bluez::can_send));
                if let Ok(mut m) = more.lock() {
                    m.sound = Some((mac, sound));
                    m.can_send = Some(can_send);
                }
                ctx.request_repaint();
            });
        }
        // The switches, every two seconds, on a thread: the tools that answer can be slow.
        if now - self.read_at >= 2.0 {
            self.read_at = now;
            let (power, ctx) = (self.power.clone(), ctx.clone());
            std::thread::spawn(move || {
                let read = if which == radio::WIFI { crate::sys::wifi_radio() } else { crate::sys::bluetooth() };
                if let Ok(mut p) = power.lock() {
                    let slot = if which == radio::WIFI { &mut p.wifi } else { &mut p.bt };
                    if *slot != read {
                        *slot = read;
                        ctx.request_repaint();
                    }
                }
            });
        }
    }

    fn radios(&self) -> Radios {
        self.demo.clone().or_else(|| self.live.as_ref().map(|l| l.get())).unwrap_or_default()
    }

    fn run(&self, job: Job) {
        if let Some(l) = &self.live {
            l.run(job);
        }
    }

    /// Whether a radio is on: what was pressed a moment ago, or what was read.
    fn on(&self, which: u8, now: f64) -> Option<bool> {
        if let Some((w, on, at)) = self.pressed
            && w == which
            && now - at < 4.0
        {
            return Some(on);
        }
        let p = self.power.lock().map(|p| *p).unwrap_or_default();
        if which == radio::WIFI { p.wifi } else { p.bt }
    }

    fn press(&mut self, which: u8, on: bool, now: f64) {
        self.pressed = Some((which, on, now));
        if self.demo.is_none() {
            if which == radio::WIFI {
                crate::sys::set_wifi(on)
            } else {
                crate::sys::set_bluetooth(on)
            }
            if on {
                self.run(if which == radio::WIFI { Job::WifiRescan } else { Job::BtScan });
            }
        }
    }
}

/// One network or device: its symbol, its name over a quieter line, and its buttons at the far end.
pub(super) fn row(ui: &mut egui::Ui, icon: &dyn Fn(&egui::Painter, Pos2, Color32), title: &str, sub: &str, strong: bool, buttons: &mut dyn FnMut(&mut egui::Ui)) {
    let v = ui.visuals().clone();
    ui.horizontal(|ui| {
        let (r, _) = ui.allocate_exact_size(Vec2::new(26.0, 38.0), Sense::hover());
        icon(ui.painter(), r.center(), if strong { v.selection.bg_fill } else { v.text_color() });
        // The buttons first, from the far end, so the words take what is left and are cut short
        // with … when that isn't enough.
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            buttons(ui);
            ui.with_layout(egui::Layout::top_down(egui::Align::LEFT), |ui| {
                ui.spacing_mut().item_spacing.y = 1.0;
                ui.add_space(if sub.is_empty() { 10.0 } else { 3.0 });
                let name = egui::RichText::new(title).size(13.5 * rivet_look::fonts::scale());
                ui.add(egui::Label::new(if strong { name.strong() } else { name }).truncate());
                if !sub.is_empty() {
                    ui.add(egui::Label::new(egui::RichText::new(sub).size(11.5 * rivet_look::fonts::scale()).color(v.weak_text_color())).truncate()).on_hover_text(sub);
                }
            });
        });
    });
}

/// A quiet line where a list would be: nothing found, still looking, the radio is off.
pub(super) fn quiet(ui: &mut egui::Ui, text: &str) {
    ui.add_space(4.0);
    ui.label(egui::RichText::new(text).size(12.5 * rivet_look::fonts::scale()).color(ui.visuals().weak_text_color()));
}

/// What went wrong last, in the danger colour.
fn trouble(ui: &mut egui::Ui, error: &Option<String>) {
    if let Some(e) = error {
        ui.add_space(4.0);
        ui.add(egui::Label::new(egui::RichText::new(format!("{e}.")).size(12.0 * rivet_look::fonts::scale()).color(rivet_look::theme::status(ui.ctx()).danger)).wrap());
    }
}

impl SettingsApp {
    pub(super) fn network_page(&mut self, ui: &mut egui::Ui) {
        let now = ui.input(|i| i.time);
        let radios = self.conn.radios();
        let wifi = self.conn.on(radio::WIFI, now);
        self.net.tend(ui.ctx());
        if !radios.wired.is_empty() {
            section(ui, "Wired", &mut |ui| {
                for w in &radios.wired {
                    self.wired_row(ui, w, &radios.busy, radios.wired.len() > 1);
                }
                // Without Wi-Fi there is no card below to say what went wrong.
                if wifi.is_none() {
                    trouble(ui, &radios.error);
                }
            });
            // A computer with a cable and no Wi-Fi has nothing more to show.
            if wifi.is_none() {
                return;
            }
        }
        section(ui, "Wi-Fi", &mut |ui| {
            let Some(mut on) = wifi else {
                quiet(ui, t!("set-connect-wi-fi-isnt-available-on-this-computer"));
                return;
            };
            if controls::master(ui, &mut on, t!("set-connect-wi-fi")).changed() {
                self.conn.press(radio::WIFI, on, now);
            }
            controls::rule(ui);
            if !on {
                quiet(ui, t!("set-connect-turn-wi-fi-on-to-see-networks"));
                return;
            }
            if radios.wifi.is_empty() {
                quiet(ui, if radios.wifi_read { t!("set-connect-no-networks-found") } else { t!("set-connect-looking-for-networks") });
            }
            for n in &radios.wifi {
                self.wifi_row(ui, n, &radios.busy);
            }
            trouble(ui, &radios.error);
            ui.add_space(6.0);
            let mut again = false;
            self.net_join(ui, &mut again);
            if again {
                self.conn.run(Job::WifiRescan);
            }
        });
        if wifi == Some(true) {
            self.hotspot_card(ui);
        }
    }

    fn wired_row(&mut self, ui: &mut egui::Ui, w: &Wired, busy: &Option<String>, several: bool) {
        let working = busy.as_deref() == Some(w.device.as_str());
        let sub = match w.link {
            Link::Connected if working => t!("set-connect-disconnecting").to_string(),
            Link::Connected => {
                let mut parts = vec![t!("set-connect-connected").to_string()];
                if w.speed > 0 {
                    parts.push(if w.speed >= 1000 { t!("set-connect-gbps", speed = rivet_i18n::fmt::decimal(w.speed as f64 / 1000.0, if w.speed.is_multiple_of(1000) { 0 } else { 1 })) } else { t!("set-connect-mbps", speed = w.speed.to_string()) });
                }
                if !w.address.is_empty() {
                    parts.push(w.address.clone());
                }
                parts.join(" · ")
            }
            Link::Connecting => t!("set-connect-connecting").to_string(),
            Link::Idle if working => t!("set-connect-connecting").to_string(),
            Link::Idle => t!("set-connect-not-connected").to_string(),
            Link::Unplugged => t!("set-connect-no-cable-plugged-in").to_string(),
        };
        // The connection's name when one is in use. Otherwise what it is, with the adapter's own
        // name only when there are several to tell apart.
        let title = match (w.name.is_empty(), several) {
            (false, _) => w.name.clone(),
            (true, false) => t!("set-connect-ethernet").to_string(),
            (true, true) => t!("set-connect-ethernet-device", device = w.device.as_str()),
        };
        let mut job = None;
        let mut details = false;
        row(ui, &|p, c, col| glyph::wired(p, c, col), &title, &sub, w.link == Link::Connected, &mut |ui| {
            match w.link {
                Link::Connected | Link::Connecting => {
                    if controls::button_if(ui, !working, controls::Icon::Off, t!("set-connect-disconnect")).clicked() {
                        job = Some(Job::WiredDisconnect(w.device.clone()));
                    }
                }
                Link::Idle => {
                    if controls::button_if(ui, !working, controls::Icon::Forward, t!("set-connect-connect")).clicked() {
                        job = Some(Job::WiredConnect(w.device.clone()));
                    }
                }
                Link::Unplugged => {}
            }
            // A connection in use has settings to open: addresses, DNS, the proxy.
            if !w.name.is_empty() {
                details = controls::button(ui, controls::Icon::Sliders, t!("set-net-details")).clicked();
            }
        });
        let key = format!("wired:{}", w.device);
        if details {
            self.net.toggle(ui.ctx(), &key, &w.name, false);
        }
        self.net_details(ui, &key);
        if let Some(j) = job {
            self.conn.run(j);
        }
    }

    fn wifi_row(&mut self, ui: &mut egui::Ui, n: &WifiNet, busy: &Option<String>) {
        let joining = busy.as_deref() == Some(n.ssid.as_str());
        let sub = match (joining, n.active, n.saved, n.secure) {
            (true, ..) => t!("set-connect-connecting"),
            (_, true, ..) => t!("set-connect-connected"),
            (_, _, true, _) => t!("set-connect-saved"),
            (_, _, _, true) => t!("set-connect-secured"),
            _ => t!("set-connect-open"),
        };
        let signal = n.signal;
        let mut job = None;
        let mut ask = false;
        let (mut details, mut type_in) = (false, false);
        row(ui, &|p, c, col| glyph::wifi_signal(p, c, col, signal), &n.ssid, sub, n.active, &mut |ui| {
            if n.active {
                if controls::button(ui, controls::Icon::Off, t!("set-connect-disconnect")).clicked() {
                    job = Some(Job::WifiDisconnect);
                }
            } else if controls::button_if(ui, !joining, controls::Icon::Forward, t!("set-connect-join")).clicked() {
                // A new secured network asks for its password first, and one that signs people
                // in by name for the rest too.
                if n.enterprise && !n.saved {
                    type_in = true;
                } else if n.secure && !n.saved {
                    ask = true;
                } else {
                    job = Some(Job::WifiConnect { ssid: n.ssid.clone(), password: None });
                }
            }
            if n.saved && controls::button(ui, controls::Icon::Trash, t!("set-connect-forget")).on_hover_text(t!("set-connect-forgets-the-password-so-joining-asks-for-it-agai")).clicked() {
                job = Some(Job::WifiForget(n.ssid.clone()));
            }
            if n.saved {
                details = controls::button(ui, controls::Icon::Sliders, t!("set-net-details")).clicked();
            }
        });
        let key = format!("wifi:{}", n.ssid);
        if details {
            self.net.toggle(ui.ctx(), &key, &n.ssid, true);
        }
        if type_in {
            self.net.type_in(crate::netcfg::WifiNew { ssid: n.ssid.clone(), security: crate::netcfg::Security::Enterprise, ..Default::default() });
        }
        self.net_details(ui, &key);
        if ask {
            self.conn.ask = Some((n.ssid.clone(), String::new()));
        }
        if self.conn.ask.as_ref().is_some_and(|(ssid, _)| *ssid == n.ssid) {
            let mut done = false;
            ui.horizontal(|ui| {
                ui.add_space(34.0);
                let Some((_, typed)) = self.conn.ask.as_mut() else { return };
                let field = ui.add(egui::TextEdit::singleline(typed).password(true).hint_text(t!("set-connect-password")).desired_width(220.0)).accessible_name(t!("set-connect-password"));
                if ask {
                    field.request_focus();
                }
                let enter = field.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                if (controls::primary_if(ui, !typed.is_empty(), controls::Icon::Forward, t!("set-connect-join")).clicked() || enter) && !typed.is_empty() {
                    job = Some(Job::WifiConnect { ssid: n.ssid.clone(), password: Some(typed.clone()) });
                    done = true;
                }
                if controls::button(ui, controls::Icon::Off, t!("set-connect-cancel")).clicked() {
                    done = true;
                }
            });
            if done {
                self.conn.ask = None;
            }
        }
        if let Some(j) = job {
            self.conn.run(j);
        }
    }

    pub(super) fn bluetooth_page(&mut self, ui: &mut egui::Ui) {
        let now = ui.input(|i| i.time);
        let radios = self.conn.radios();
        let Some(mut on) = self.conn.on(radio::BT, now) else {
            section(ui, "Bluetooth", &mut |ui| quiet(ui, t!("set-connect-no-bluetooth-adapter-was-found-on-this-computer")));
            return;
        };
        section(ui, "Bluetooth", &mut |ui| {
            if controls::master(ui, &mut on, "Bluetooth").changed() {
                self.conn.press(radio::BT, on, now);
            }
            if !on {
                controls::rule(ui);
                quiet(ui, t!("set-connect-turn-bluetooth-on-to-see-devices"));
            }
        });
        if !on {
            return;
        }
        let (mine, others): (Vec<&BtDevice>, Vec<&BtDevice>) = radios.bt.iter().partition(|d| d.paired);
        section(ui, "My devices", &mut |ui| {
            if mine.is_empty() {
                quiet(ui, if radios.bt_read { t!("set-connect-none-paired-yet-pair-one-from-the-devices-nearby") } else { t!("set-connect-looking-for-devices") });
            }
            for d in &mine {
                self.bt_row(ui, d, &radios);
            }
            trouble(ui, &radios.error);
        });
        section(ui, "Devices nearby", &mut |ui| {
            if others.is_empty() {
                quiet(ui, if radios.bt_scanning || !radios.bt_read { t!("set-connect-looking-for-devices") } else { t!("set-connect-none-found-make-the-device-discoverable-then-loo") });
            }
            for d in &others {
                self.bt_row(ui, d, &radios);
            }
            ui.add_space(6.0);
            if controls::button_if(ui, !radios.bt_scanning, controls::Icon::Reset, if radios.bt_scanning { t!("set-connect-looking") } else { t!("set-connect-look-again") }).clicked() {
                self.conn.run(Job::BtScan);
            }
        });
    }

    fn bt_row(&mut self, ui: &mut egui::Ui, d: &BtDevice, radios: &Radios) {
        let now = ui.input(|i| i.time);
        let working = radios.busy.as_deref() == Some(d.mac.as_str());
        let status = match (working, d.connected, d.paired) {
            (true, true, _) => t!("set-connect-disconnecting"),
            (true, _, true) => t!("set-connect-connecting"),
            (true, ..) => t!("set-connect-pairing"),
            (_, true, _) => t!("set-connect-connected"),
            (_, _, true) => t!("set-connect-not-connected"),
            _ => "",
        };
        let sub = match d.battery.filter(|_| d.connected && !working) {
            Some(pct) => format!("{status} · {}", t!("set-bt-battery", pct = pct.to_string())),
            None => status.to_string(),
        };
        let mut job = None;
        let mut details = false;
        row(ui, &|p, c, col| glyph::bluetooth(p, c, col, true), &d.name, &sub, d.connected, &mut |ui| {
            if d.connected {
                if controls::button_if(ui, !working, controls::Icon::Off, t!("set-connect-disconnect")).clicked() {
                    job = Some(Job::BtDisconnect(d.mac.clone()));
                }
            } else if controls::button_if(ui, !working, controls::Icon::Forward, if d.paired { t!("set-connect-connect") } else { t!("set-connect-pair") }).clicked() {
                job = Some(if d.paired { Job::BtConnect(d.mac.clone()) } else { Job::BtPair(d.mac.clone()) });
            }
            if d.paired && controls::button(ui, controls::Icon::Trash, t!("set-connect-forget")).on_hover_text(t!("set-connect-removes-the-pairing-so-the-device-has-to-be-pair")).clicked() {
                job = Some(Job::BtForget(d.mac.clone()));
            }
            if d.paired {
                details = controls::button(ui, controls::Icon::Sliders, t!("set-net-details")).clicked();
            }
        });
        if details {
            self.conn.bt_open = if self.conn.bt_open.as_deref() == Some(d.mac.as_str()) { None } else { Some(d.mac.clone()) };
            self.conn.bt_read_at = -10.0;
        }
        // What pairing needs of the person: a code to compare, to type there, or to type here.
        if let Some((_, ask)) = radios.bt_ask.as_ref().filter(|(mac, _)| *mac == d.mac) {
            ui.horizontal(|ui| {
                ui.add_space(34.0);
                let mut answer = None;
                match ask {
                    Ask::Confirm(code) => {
                        ui.label(t!("set-bt-does-name-show-code", name = d.name.as_str(), code = code.as_str()));
                        if controls::primary(ui, controls::Icon::Check, t!("set-connect-pair")).clicked() {
                            answer = Some(Answer::Yes);
                        }
                        if controls::button(ui, controls::Icon::Off, t!("set-bt-dont-pair")).clicked() {
                            answer = Some(Answer::No);
                        }
                    }
                    Ask::Show(code) => {
                        ui.label(t!("set-bt-type-code-on-name-then-press-enter", name = d.name.as_str(), code = code.as_str()));
                    }
                    Ask::Pin | Ask::Passkey => {
                        let words = if *ask == Ask::Pin { t!("set-bt-the-devices-pin") } else { t!("set-bt-the-code-the-device-shows") };
                        let field = ui.add(egui::TextEdit::singleline(&mut self.conn.bt_code).hint_text(words).desired_width(200.0)).accessible_name(words);
                        let enter = field.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                        let typed = !self.conn.bt_code.trim().is_empty();
                        if (controls::primary_if(ui, typed, controls::Icon::Check, t!("set-connect-pair")).clicked() || enter) && typed {
                            answer = Some(Answer::Code(self.conn.bt_code.trim().to_string()));
                        }
                        if controls::button(ui, controls::Icon::Off, t!("set-bt-dont-pair")).clicked() {
                            answer = Some(Answer::No);
                        }
                    }
                }
                if let Some(a) = answer {
                    self.conn.bt_code.clear();
                    self.conn.run(Job::BtAnswer(a));
                }
            });
        }
        if d.paired && self.conn.bt_open.as_deref() == Some(d.mac.as_str()) {
            let (sound, can_send) = self.conn.bt_more.lock().map(|m| (m.sound.as_ref().filter(|(mac, _)| *mac == d.mac).and_then(|(_, s)| s.clone()), m.can_send)).unwrap_or_default();
            let can_ask = !self.file_picker.busy();
            let mut send = false;
            ui.horizontal(|ui| {
                ui.add_space(34.0);
                ui.vertical(|ui| {
                    ui.add_space(4.0);
                    rivet_look::prefs::grid(ui, &format!("shell-bt-{}", d.mac), |ui| {
                        ui.label(t!("set-bt-connect-by-itself")).on_hover_text(t!("set-bt-the-device-connects-when-its-on-and-in-range"));
                        let mut trusted = self.conn.bt_trust.as_ref().filter(|(mac, _, at)| *mac == d.mac && now - at < 4.0).map_or(d.trusted, |t| t.1);
                        if controls::switch(ui, &mut trusted, "").accessible_name(t!("set-bt-connect-by-itself")).changed() {
                            self.conn.bt_trust = Some((d.mac.clone(), trusted, now));
                            job = Some(Job::BtTrust(d.mac.clone(), trusted));
                        }
                        ui.end_row();
                        if let Some(sound) = sound.as_ref().filter(|s| d.connected && s.profiles.len() > 1) {
                            ui.label(t!("set-bt-sound"));
                            let mut pick: Option<String> = None;
                            egui::ComboBox::from_id_salt(("shell-bt-sound", &d.mac))
                                .selected_text(sound.profiles.iter().find(|p| p.name == sound.active).map_or(sound.active.as_str(), |p| p.label.as_str()))
                                .show_ui(ui, |ui| {
                                    for p in &sound.profiles {
                                        if ui.selectable_label(p.name == sound.active, &p.label).clicked() && p.name != sound.active {
                                            pick = Some(p.name.clone());
                                        }
                                    }
                                })
                                .response
                                .accessible_name(t!("set-bt-sound"));
                            if let Some(name) = pick {
                                // Shown at once; the next reading says whether it took.
                                if let Ok(mut m) = self.conn.bt_more.lock()
                                    && let Some((_, Some(s))) = m.sound.as_mut()
                                {
                                    s.active = name.clone();
                                }
                                if self.conn.demo.is_none() {
                                    let card = sound.card.clone();
                                    std::thread::spawn(move || bluez::set_sound(&card, &name));
                                }
                            }
                            ui.end_row();
                        }
                    });
                    ui.add_space(4.0);
                    let sending = radios.bt_sending.as_ref().filter(|(mac, ..)| *mac == d.mac);
                    match can_send {
                        Some(true) => send = controls::button_if(ui, can_ask && radios.bt_sending.is_none(), controls::Icon::Out, t!("set-bt-send-a-file")).clicked(),
                        Some(false) => quiet(ui, t!("set-bt-install-bluez-obex-to-send-files")),
                        None => {}
                    }
                    if let Some((_, sent, size)) = sending {
                        quiet(ui, &if *size > 0 { t!("set-bt-sending-pct", pct = (sent * 100 / size).min(100).to_string()) } else { t!("set-bt-sending").to_string() });
                    } else if radios.bt_sent.as_deref() == Some(d.mac.as_str()) {
                        quiet(ui, t!("set-bt-sent"));
                    }
                    ui.add_space(6.0);
                });
            });
            if send && self.shot.is_none() {
                self.file_picker.ask(super::Want::BtFile(d.mac.clone()), rivet_xdg::portal::Ask::open(t!("set-bt-send-a-file")));
            }
        }
        if let Some(j) = job {
            self.conn.run(j);
        }
    }
}
