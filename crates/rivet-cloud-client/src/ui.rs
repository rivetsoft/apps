//! The Rivet Cloud card an app's Preferences shows, drawn the same in every app: pairing this
//! computer when it isn't paired yet, then the app's Sync settings switch and how its last pass
//! went. The app draws the card's heading and frame its own way.

pub mod ai;
pub mod sync_status;

use crate::Server;
use crate::settings::{self, Syncer};
use egui::RichText;
use std::sync::mpsc::{Receiver, channel};
use std::time::SystemTime;

pub mod address;

/// Pairing this computer, drawn the same wherever it's offered: the form while it isn't paired,
/// and once it is, the server's address with Change Address…, Forget This Server… and Pair a
/// Device….
#[derive(Default)]
pub struct Pairing {
    /// The paired server's address: None while looking (it's in the keyring), Some(None) when
    /// this computer isn't paired.
    server: Option<Option<String>>,
    looking: Option<Receiver<Option<String>>>,
    pair_url: String,
    pair_code: String,
    pair_name: String,
    pairing: Option<Receiver<Result<String, String>>>,
    error: Option<String>,
    /// For screenshots: no threads.
    sample: bool,
    address: address::Address,
    pair_device: address::PairCode,
}

impl Pairing {
    pub fn new() -> Pairing {
        Pairing { pair_name: std::fs::read_to_string("/etc/hostname").map(|h| h.trim().to_string()).unwrap_or_default(), ..Pairing::default() }
    }

    /// For screenshots: paired with cloud.example.org, or not paired.
    pub fn sample(paired: bool) -> Pairing {
        Pairing { server: Some(paired.then(|| "https://cloud.example.org".to_string())), pair_name: "Latitude".into(), sample: true, address: address::Address::sample().unwrap_or_default(), pair_device: address::PairCode::sample().unwrap_or_default(), ..Pairing::default() }
    }

    /// The paired server's address as last looked at: None while looking or not paired.
    pub fn server(&self) -> Option<&str> {
        self.server.as_ref()?.as_deref()
    }

    /// Whether it has looked yet.
    pub fn looked(&self) -> bool {
        self.server.is_some()
    }

    /// Draws it, with the hint under the form saying what pairing is for. Gives the paired
    /// server's address once it's paired, after its actions, for the caller to draw what syncs.
    pub fn show(&mut self, ui: &mut egui::Ui, id: &str, hint: &str) -> Option<String> {
        let weak = ui.visuals().weak_text_color();
        if !self.sample {
            self.look(ui.ctx());
        }
        if let Some(e) = &self.error {
            ui.add(egui::Label::new(RichText::new(e).small().color(ui.visuals().error_fg_color)).wrap());
        }
        match self.server.clone() {
            None => {
                ui.label(RichText::new("Looking…").color(weak));
                None
            }
            Some(Some(url)) => {
                ui.label(format!("Paired with {url}"));
                match self.address.show(ui, &url) {
                    Some(address::Change::Server(new)) => self.server = Some(Some(new)),
                    Some(address::Change::Forgotten) => self.server = Some(None),
                    None => {}
                }
                let url = self.server().map(str::to_string)?;
                self.pair_device.show(ui, &url);
                Some(url)
            }
            Some(None) => {
                let pairing = self.pairing.is_some();
                ui.add_enabled_ui(!pairing, |ui| {
                    egui::Grid::new(("cloud-pair", id)).num_columns(2).spacing([12.0, 8.0]).show(ui, |ui| {
                        ui.label("Server");
                        ui.add(egui::TextEdit::singleline(&mut self.pair_url).hint_text("cloud.example.com").desired_width(240.0));
                        ui.end_row();
                        ui.label("Pairing code");
                        ui.add(egui::TextEdit::singleline(&mut self.pair_code).hint_text("000 000").desired_width(240.0));
                        ui.end_row();
                        ui.label("This computer");
                        ui.add(egui::TextEdit::singleline(&mut self.pair_name).desired_width(240.0));
                        ui.end_row();
                    });
                });
                ui.add(egui::Label::new(RichText::new(hint).small().color(weak)).wrap());
                let ready = [&self.pair_url, &self.pair_code, &self.pair_name].iter().all(|s| !s.trim().is_empty());
                if ui.add_enabled(ready && !pairing, egui::Button::new(if pairing { "Pairing…" } else { "Pair" })).clicked() && !self.sample {
                    let (u, c, n) = (self.pair_url.clone(), self.pair_code.clone(), self.pair_name.clone());
                    let (tx, rx) = channel();
                    let ctx = ui.ctx().clone();
                    std::thread::spawn(move || {
                        let _ = tx.send(Server::pair(&u, &c, &n).map(|s| s.url));
                        ctx.request_repaint();
                    });
                    self.pairing = Some(rx);
                }
                None
            }
        }
    }

    /// Looks for the paired server on a thread, and takes a pairing's result.
    fn look(&mut self, ctx: &egui::Context) {
        if let Some(rx) = &self.pairing
            && let Ok(r) = rx.try_recv()
        {
            self.pairing = None;
            match r {
                Ok(url) => {
                    self.server = Some(Some(url));
                    self.pair_code.clear();
                    self.error = None;
                }
                Err(e) => self.error = Some(e),
            }
        }
        if let Some(rx) = &self.looking
            && let Ok(s) = rx.try_recv()
        {
            self.server = Some(s);
            self.looking = None;
        }
        if self.server.is_none() && self.looking.is_none() {
            let (tx, rx) = channel();
            let ctx = ctx.clone();
            std::thread::spawn(move || {
                let _ = tx.send(Server::saved().map(|s| s.url));
                ctx.request_repaint();
            });
            self.looking = Some(rx);
        }
    }
}

#[derive(Default)]
pub struct Card {
    pairing: Pairing,
    error: Option<String>,
    /// For screenshots: the switch, and this line under it.
    sample: Option<(bool, String)>,
}

impl Card {
    pub fn new() -> Card {
        Card { pairing: Pairing::new(), ..Card::default() }
    }

    /// For screenshots: "none" a computer not paired yet, "off" paired with the switch off,
    /// anything else paired and syncing.
    pub fn sample(mode: &str) -> Card {
        Card { pairing: Pairing::sample(mode != "none"), sample: Some((mode != "off" && mode != "none", "Up to date, 2 minutes ago.".into())), ..Card::default() }
    }

    /// Draws the card for an app (its settings folder's name, such as rivet-terminal).
    pub fn show(&mut self, ui: &mut egui::Ui, app: &str, syncer: Option<&Syncer>) {
        let weak = ui.visuals().weak_text_color();
        let hint = |ui: &mut egui::Ui, text: &str| {
            ui.add(egui::Label::new(RichText::new(text).small().color(weak)).wrap());
        };
        let Some(url) = self.pairing.show(ui, app, "To sync settings, pair this computer: on a device that's paired, open the server's page and choose Pair a Device, then Computer, for a code.") else { return };
        if let Some(e) = &self.error {
            ui.add(egui::Label::new(RichText::new(e).small().color(ui.visuals().error_fg_color)).wrap());
        }
        // Read every frame (a file is there or not), so a change made in Rivet Welcome shows here.
        let mut on = match &self.sample {
            Some((on, _)) => *on,
            None => settings::is_on(app),
        };
        if ui.checkbox(&mut on, "Sync settings with Rivet Cloud").changed() && self.sample.is_none() {
            let r = if on { settings::turn_on(app, &url) } else { settings::turn_off(app) };
            self.error = r.err();
            if let Some(s) = syncer.filter(|_| on) {
                s.kick();
            }
        }
        hint(ui, "Keeps this app's look, fonts and keys the same on every paired computer, while window sizes and folders stay on each one. Turning it on takes the settings already on the server.");
        if on {
            let line = match (&self.sample, syncer.and_then(Syncer::last)) {
                (Some((_, s)), _) => Some((s.clone(), false)),
                (None, Some((at, Ok(s)))) => Some((format!("{} {}.", s.trim_end_matches('.'), crate::status::ago(at, SystemTime::now())), false)),
                (None, Some((_, Err(e)))) => Some((e, true)),
                (None, None) => None,
            };
            if let Some((line, bad)) = line {
                ui.add(egui::Label::new(RichText::new(line).small().color(if bad { ui.visuals().error_fg_color } else { weak })).wrap());
            }
        }
    }
}
