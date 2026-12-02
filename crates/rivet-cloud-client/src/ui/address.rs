//! Change Address…, drawn the same wherever an app shows its Rivet Cloud connection: for a
//! server that moved to a new address. The person types the new one, and this computer stays
//! paired with nothing sent again (`Server::change_address`). When the server's answers send
//! requests on to a new address, it offers that one in one click instead of following it.

use crate::Server;
use egui::RichText;
use std::sync::mpsc::{Receiver, channel};

#[derive(Default)]
pub struct Address {
    open: bool,
    typed: String,
    busy: Option<Receiver<Result<String, String>>>,
    error: Option<String>,
    done: Option<String>,
    /// For screenshots: no threads, and this address offered as where the server went.
    sample: Option<Option<String>>,
}

/// Whether an address is plain http, which the phone app and notifications can't use.
fn plain(url: &str) -> bool {
    url.trim().starts_with("http://")
}

const PLAIN: &str =
    "This address isn't encrypted. The phone app and notifications need an https address.";

impl Address {
    /// For screenshots, as `RIVET_CLOUD_ADDRESS` says: `open` the form with a new address typed,
    /// `http` typed as plain http, `redirect` the server sending requests on, `error` a refused
    /// address. None when it isn't set.
    pub fn sample() -> Option<Address> {
        let mode = std::env::var("RIVET_CLOUD_ADDRESS").ok()?;
        let mut a = Address {
            sample: Some(None),
            ..Address::default()
        };
        match mode.as_str() {
            "open" => (a.open, a.typed) = (true, "cloud.example.net".into()),
            "http" => (a.open, a.typed) = (true, "http://192.168.1.20:7710".into()),
            "redirect" => a.sample = Some(Some("https://cloud.example.net".into())),
            "error" => {
                (a.open, a.typed) = (true, "cloud.example.net".into());
                a.error = Some("The server at that address doesn't know this computer, so it's another server. Check the address.".into());
            }
            _ => {}
        }
        Some(a)
    }

    /// The form already open, for a window that is only about the address.
    pub fn opened(current: &str) -> Address {
        Address {
            open: true,
            typed: current.to_string(),
            ..Address::default()
        }
    }

    /// Draws the action under the connection's address, `current`. Gives the new address once
    /// the server has moved there.
    pub fn show(&mut self, ui: &mut egui::Ui, current: &str) -> Option<String> {
        let v = ui.visuals().clone();
        let weak = v.weak_text_color();
        let warning = rivet_look::theme::status(ui.ctx()).warning;
        let line = |ui: &mut egui::Ui, text: &str, color| {
            ui.add(egui::Label::new(RichText::new(text).small().color(color)).wrap());
        };
        let mut moved = None;
        if let Some(rx) = &self.busy
            && let Ok(r) = rx.try_recv()
        {
            self.busy = None;
            match r {
                Ok(url) => {
                    (self.open, self.error, self.done) = (false, None, Some(url.clone()));
                    moved = Some(url);
                }
                Err(e) => self.error = Some(e),
            }
        }
        let busy = self.busy.is_some();
        if plain(current) {
            line(ui, PLAIN, warning);
        }
        let went = match &self.sample {
            Some(s) => s.clone(),
            None => crate::redirected(current),
        };
        if let Some(new) = went.filter(|_| !self.open) {
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new(format!("The server answers at {new} now.")).color(warning));
                if ui
                    .add_enabled(
                        !busy,
                        egui::Button::new(if busy {
                            "Checking…"
                        } else {
                            "Use the New Address"
                        }),
                    )
                    .clicked()
                {
                    self.start(ui.ctx(), &new);
                }
            });
        }
        if !self.open {
            if let Some(url) = &self.done {
                line(
                    ui,
                    &format!(
                        "This computer now uses {url}. Each app takes the new address the next time it syncs."
                    ),
                    weak,
                );
            }
            if let Some(e) = &self.error {
                line(ui, e, v.error_fg_color);
            }
            if ui
                .add_enabled(!busy, egui::Button::new("Change Address…"))
                .clicked()
            {
                (self.open, self.typed, self.error, self.done) =
                    (true, current.to_string(), None, None);
            }
            return moved;
        }
        ui.horizontal(|ui| {
            ui.label("New address");
            ui.add_enabled(
                !busy,
                egui::TextEdit::singleline(&mut self.typed)
                    .hint_text("cloud.example.com")
                    .desired_width(260.0),
            );
        });
        if plain(&self.typed) {
            line(ui, PLAIN, warning);
        }
        line(
            ui,
            "For a server that moved: this computer stays paired, and nothing is sent again.",
            weak,
        );
        if let Some(e) = &self.error {
            line(ui, e, v.error_fg_color);
        }
        ui.horizontal(|ui| {
            let ready =
                !self.typed.trim().is_empty() && self.typed.trim().trim_end_matches('/') != current;
            if ui
                .add_enabled(
                    ready && !busy,
                    egui::Button::new(if busy {
                        "Checking…"
                    } else {
                        "Change Address"
                    }),
                )
                .clicked()
            {
                let typed = self.typed.clone();
                self.start(ui.ctx(), &typed);
            }
            if ui.add_enabled(!busy, egui::Button::new("Cancel")).clicked() {
                (self.open, self.error) = (false, None);
            }
        });
        moved
    }

    /// Checks the new address and moves there, on a thread.
    fn start(&mut self, ctx: &egui::Context, typed: &str) {
        self.error = None;
        if self.sample.is_some() {
            return;
        }
        let (tx, rx) = channel();
        let (ctx, typed) = (ctx.clone(), typed.to_string());
        std::thread::spawn(move || {
            let r = Server::saved()
                .ok_or_else(|| "This computer isn't paired with a Rivet Cloud server.".to_string())
                .and_then(|s| s.change_address(&typed))
                .map(|s| s.url);
            let _ = tx.send(r);
            ctx.request_repaint();
        });
        self.busy = Some(rx);
    }
}

/// Pair a Device…: a pairing code from this computer, for a phone or computer to pair with,
/// such as a browser on the server's new address.
#[derive(Default)]
pub struct PairCode {
    choosing: bool,
    asking: Option<Receiver<Result<String, String>>>,
    code: Option<String>,
    error: Option<String>,
    /// For screenshots: no threads.
    sample: bool,
}

impl PairCode {
    /// For screenshots: `RIVET_CLOUD_PAIR=code` shows a code made. None when it isn't set.
    pub fn sample() -> Option<PairCode> {
        let mode = std::env::var("RIVET_CLOUD_PAIR").ok()?;
        Some(PairCode {
            code: (mode == "code").then(|| "482913".into()),
            choosing: mode == "choose",
            sample: true,
            ..PairCode::default()
        })
    }

    /// Draws the action for the server at `url`.
    pub fn show(&mut self, ui: &mut egui::Ui, url: &str) {
        let weak = ui.visuals().weak_text_color();
        if let Some(rx) = &self.asking
            && let Ok(r) = rx.try_recv()
        {
            self.asking = None;
            match r {
                Ok(c) => (self.code, self.error) = (Some(c), None),
                Err(e) => self.error = Some(e),
            }
        }
        if let Some(code) = &self.code {
            let shown = if code.len() == 6 {
                format!("{} {}", &code[..3], &code[3..])
            } else {
                code.clone()
            };
            ui.label(RichText::new(shown).monospace().size(22.0).strong());
            ui.add(egui::Label::new(RichText::new(format!("On the new device, open {url} and enter this code. It works once, for 2 minutes.")).small().color(weak)).wrap());
            if ui.button("Done").clicked() {
                self.code = None;
            }
            return;
        }
        if let Some(e) = &self.error {
            ui.add(
                egui::Label::new(RichText::new(e).small().color(ui.visuals().error_fg_color))
                    .wrap(),
            );
        }
        let busy = self.asking.is_some();
        if !self.choosing {
            if ui
                .add_enabled(
                    !busy,
                    egui::Button::new(if busy {
                        "Making a Code…"
                    } else {
                        "Pair a Device…"
                    }),
                )
                .clicked()
            {
                self.choosing = true;
            }
            return;
        }
        ui.horizontal(|ui| {
            ui.label("Pair a");
            for (kind, label) in [("phone", "Phone"), ("computer", "Computer")] {
                if ui.button(label).clicked() {
                    self.choosing = false;
                    self.ask(ui.ctx(), kind);
                }
            }
            if ui.button("Cancel").clicked() {
                self.choosing = false;
            }
        });
        ui.add(
            egui::Label::new(
                RichText::new("A computer can pair and forget devices; a phone can't.")
                    .small()
                    .color(weak),
            )
            .wrap(),
        );
    }

    fn ask(&mut self, ctx: &egui::Context, kind: &str) {
        if self.sample {
            return;
        }
        let (tx, rx) = channel();
        let (ctx, kind) = (ctx.clone(), kind.to_string());
        std::thread::spawn(move || {
            let r = Server::saved()
                .ok_or_else(|| "This computer isn't paired with a Rivet Cloud server.".to_string())
                .and_then(|s| {
                    s.call(
                        "POST",
                        "/api/v1/pairings",
                        Some(serde_json::json!({ "kind": kind })),
                    )
                })
                .and_then(|v| {
                    v["code"]
                        .as_str()
                        .map(str::to_string)
                        .ok_or_else(|| "The server didn't give a code. Try again.".to_string())
                });
            let _ = tx.send(r);
            ctx.request_repaint();
        });
        self.asking = Some(rx);
    }
}
