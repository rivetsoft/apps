//! The Rivet Cloud card an app's Preferences shows, drawn the same in every app: pairing this
//! computer when it isn't paired yet, then the app's Sync settings switch and how its last pass
//! went. The app draws the card's heading and frame its own way.

use crate::Server;
use crate::settings::{self, Syncer};
use egui::RichText;
use std::sync::mpsc::{Receiver, channel};
use std::time::SystemTime;

pub mod address;

#[derive(Default)]
pub struct Card {
    /// The paired server's address: None while looking (it's in the keyring), Some(None) when
    /// this computer isn't paired.
    server: Option<Option<String>>,
    looking: Option<Receiver<Option<String>>>,
    pair_url: String,
    pair_code: String,
    pair_name: String,
    pairing: Option<Receiver<Result<String, String>>>,
    /// The switch as last read (its journal is a file).
    on: Option<bool>,
    error: Option<String>,
    /// For screenshots: no threads, and this line under the switch.
    sample: Option<String>,
    /// Change Address…, for a server that moved, and Pair a Device….
    address: address::Address,
    pair_device: address::PairCode,
}

impl Card {
    pub fn new() -> Card {
        Card { pair_name: std::fs::read_to_string("/etc/hostname").map(|h| h.trim().to_string()).unwrap_or_default(), ..Card::default() }
    }

    /// For screenshots: "none" a computer not paired yet, "off" paired with the switch off,
    /// anything else paired and syncing.
    pub fn sample(mode: &str) -> Card {
        Card { server: Some((mode != "none").then(|| "https://cloud.example.org".to_string())), pair_name: "Latitude".into(), on: Some(mode != "off" && mode != "none"), sample: Some("Up to date, 2 minutes ago.".into()), address: address::Address::sample().unwrap_or_default(), pair_device: address::PairCode::sample().unwrap_or_default(), ..Card::default() }
    }

    /// Draws the card for `app` (its settings folder's name, such as rivet-terminal).
    pub fn show(&mut self, ui: &mut egui::Ui, app: &str, syncer: Option<&Syncer>) {
        let weak = ui.visuals().weak_text_color();
        let hint = |ui: &mut egui::Ui, text: &str| {
            ui.add(egui::Label::new(RichText::new(text).small().color(weak)).wrap());
        };
        if self.sample.is_none() {
            self.look(ui.ctx(), app);
        }
        if let Some(e) = &self.error {
            ui.add(egui::Label::new(RichText::new(e).small().color(ui.visuals().error_fg_color)).wrap());
        }
        match self.server.clone() {
            None => {
                ui.label(RichText::new("Looking…").color(weak));
            }
            Some(Some(url)) => {
                ui.label(format!("Paired with {url}"));
                if let Some(new) = self.address.show(ui, &url) {
                    self.server = Some(Some(new));
                }
                self.pair_device.show(ui, &url);
                let mut on = self.on.unwrap_or(false);
                if ui.checkbox(&mut on, "Sync settings with Rivet Cloud").changed() && self.sample.is_none() {
                    let r = if on { settings::turn_on(app, &url) } else { settings::turn_off(app) };
                    self.error = r.err();
                    self.on = Some(settings::is_on(app));
                    if let Some(s) = syncer.filter(|_| on) {
                        s.kick();
                    }
                }
                hint(ui, "Keeps this app's look, fonts and keys the same on every paired computer, while window sizes and folders stay on each one. Turning it on takes the settings already on the server.");
                if on {
                    let line = match (&self.sample, syncer.and_then(Syncer::last)) {
                        (Some(s), _) => Some((s.clone(), false)),
                        (None, Some((at, Ok(s)))) => Some((format!("{} {}", s.trim_end_matches('.'), ago(at)), false)),
                        (None, Some((_, Err(e)))) => Some((e, true)),
                        (None, None) => None,
                    };
                    if let Some((line, bad)) = line {
                        ui.add(egui::Label::new(RichText::new(line).small().color(if bad { ui.visuals().error_fg_color } else { weak })).wrap());
                    }
                }
            }
            Some(None) => {
                let pairing = self.pairing.is_some();
                ui.add_enabled_ui(!pairing, |ui| {
                    egui::Grid::new(("cloud-pair", app)).num_columns(2).spacing([12.0, 8.0]).show(ui, |ui| {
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
                hint(ui, "To sync settings, pair this computer: on a device that's paired, open the server's page and choose Pair a Device, then Computer, for a code.");
                let ready = [&self.pair_url, &self.pair_code, &self.pair_name].iter().all(|s| !s.trim().is_empty());
                if ui.add_enabled(ready && !pairing, egui::Button::new(if pairing { "Pairing…" } else { "Pair" })).clicked() && self.sample.is_none() {
                    let (u, c, n) = (self.pair_url.clone(), self.pair_code.clone(), self.pair_name.clone());
                    let (tx, rx) = channel();
                    let ctx = ui.ctx().clone();
                    std::thread::spawn(move || {
                        let _ = tx.send(Server::pair(&u, &c, &n).map(|s| s.url));
                        ctx.request_repaint();
                    });
                    self.pairing = Some(rx);
                }
            }
        }
    }

    /// Looks for the paired server on a thread, and takes a pairing's result.
    fn look(&mut self, ctx: &egui::Context, app: &str) {
        if let Some(rx) = &self.pairing
            && let Ok(r) = rx.try_recv()
        {
            self.pairing = None;
            match r {
                Ok(url) => {
                    self.server = Some(Some(url));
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
        if self.on.is_none() {
            self.on = Some(settings::is_on(app));
        }
    }
}

fn ago(at: SystemTime) -> String {
    match at.elapsed().map(|d| d.as_secs()).unwrap_or(0) {
        0..60 => "just now.".into(),
        s if s < 120 => "a minute ago.".into(),
        s if s < 3600 => format!("{} minutes ago.", s / 60),
        s => format!("{} hours ago.", s / 3600),
    }
}
