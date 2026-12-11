//! Change Address…, drawn the same wherever an app shows its Burrow Bubble connection: for a
//! server that moved to a new address. The person types the new one, and this computer stays
//! paired with nothing sent again (`Server::change_address`). When the server's answers send
//! requests on to a new address, it offers that one in one click instead of following it. When
//! the server at the new address doesn't know this computer, it offers to pair with it instead,
//! and Forget This Server… is there in every state.

use crate::Server;
use egui::RichText;
use std::sync::mpsc::{Receiver, channel};

/// What the person did with the connection, for the app to follow.
#[derive(Debug, PartialEq)]
pub enum Change {
    /// The connection is at this address now: the same server moved there, or this computer
    /// was paired again with the server there.
    Server(String),
    /// The connection is gone: the app shows that it isn't paired.
    Forgotten,
}

#[derive(Default)]
pub struct Address {
    open: bool,
    typed: String,
    busy: Option<Receiver<Result<Change, String>>>,
    error: Option<String>,
    done: Option<String>,
    /// The address last checked, when the server there didn't know this computer.
    unknown: Option<String>,
    /// Pair Again at This Address: the address, the pairing code and this computer's name.
    again: Option<(String, String, String)>,
    /// Forget This Server… asked, waiting for the person to confirm.
    forgetting: bool,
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
    /// For screenshots, as `BURROW_BUBBLE_ADDRESS` says: `open` the form with a new address typed,
    /// `http` typed as plain http, `redirect` the server sending requests on, `error` a refused
    /// address with Pair Again at This Address offered, `again` that pairing begun, `forget` the
    /// confirmation for Forget This Server. None when it isn't set.
    pub fn sample() -> Option<Address> {
        let mode = std::env::var("BURROW_BUBBLE_ADDRESS").ok()?;
        let mut a = Address {
            sample: Some(None),
            ..Address::default()
        };
        let refused = |a: &mut Address| {
            (a.open, a.typed) = (true, "cloud.example.net".into());
            a.error = Some(crate::UNKNOWN_HERE.into());
            a.unknown = Some("https://cloud.example.net".into());
        };
        match mode.as_str() {
            "open" => (a.open, a.typed) = (true, "cloud.example.net".into()),
            "http" => (a.open, a.typed) = (true, "http://192.168.1.20:7710".into()),
            "redirect" => a.sample = Some(Some("https://cloud.example.net".into())),
            "error" => refused(&mut a),
            "again" => {
                refused(&mut a);
                a.again = Some(("https://cloud.example.net".into(), "482 913".into(), "Latitude".into()));
            }
            "forget" => a.forgetting = true,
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

    /// Draws the actions under the connection's address, `current`: Change Address…, and
    /// Forget This Server… in every state, so a server that's gone never leaves the person stuck.
    pub fn show(&mut self, ui: &mut egui::Ui, current: &str) -> Option<Change> {
        self.draw(ui, current, true, &mut None)
    }

    /// The same without Forget This Server…, for a page that draws it last, with `forget_row`.
    /// `beside` is drawn on Change Address…'s row when that row shows, and taken; it's left
    /// for the caller to draw otherwise.
    pub fn show_without_forget(&mut self, ui: &mut egui::Ui, current: &str, beside: &mut Option<&mut dyn FnMut(&mut egui::Ui)>) -> Option<Change> {
        self.draw(ui, current, false, beside)
    }

    /// Forget This Server… on its own, and its question once pressed.
    pub fn forget_row(&mut self, ui: &mut egui::Ui, current: &str) {
        let busy = self.busy.is_some();
        if self.forgetting {
            self.confirm(ui, current, busy);
        } else {
            self.forget_button(ui, busy);
        }
    }

    /// The question Forget This Server… asks.
    fn confirm(&mut self, ui: &mut egui::Ui, current: &str, busy: bool) {
        let v = ui.visuals().clone();
        let line = |ui: &mut egui::Ui, text: &str, color| {
            ui.add(egui::Label::new(RichText::new(text).small().color(color)).wrap());
        };
        ui.label(RichText::new("Forget This Server").strong());
        line(ui, &format!("This computer stops syncing with {current}. What's already on it stays, and so does the server's copy."), v.weak_text_color());
        if let Some(e) = &self.error {
            line(ui, e, v.error_fg_color);
        }
        ui.horizontal(|ui| {
            let label = if busy { "Forgetting…" } else { "Forget Server" };
            if ui.add_enabled(!busy, egui::Button::new(RichText::new(label).color(v.error_fg_color))).clicked() {
                self.forget(ui.ctx(), current);
            }
            if ui.add_enabled(!busy, egui::Button::new("Keep It")).clicked() {
                (self.forgetting, self.error) = (false, None);
            }
        });
    }

    fn draw(&mut self, ui: &mut egui::Ui, current: &str, forget: bool, beside: &mut Option<&mut dyn FnMut(&mut egui::Ui)>) -> Option<Change> {
        let v = ui.visuals().clone();
        let weak = v.weak_text_color();
        let warning = rivet_look::theme::status(ui.ctx()).warning;
        let line = |ui: &mut egui::Ui, text: &str, color| {
            ui.add(egui::Label::new(RichText::new(text).small().color(color)).wrap());
        };
        let mut change = None;
        if let Some(rx) = &self.busy
            && let Ok(r) = rx.try_recv()
        {
            self.busy = None;
            match r {
                Ok(c) => {
                    let url = match &c {
                        Change::Server(url) => Some(url.clone()),
                        Change::Forgotten => None,
                    };
                    *self = Address { done: url, ..Address::default() };
                    change = Some(c);
                }
                Err(e) => {
                    if e != crate::UNKNOWN_HERE {
                        self.unknown = None;
                    }
                    self.error = Some(e);
                }
            }
        }
        let busy = self.busy.is_some();
        if change == Some(Change::Forgotten) {
            return change;
        }
        if self.forgetting && forget {
            self.confirm(ui, current, busy);
            return change;
        }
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
                if ui.add_enabled(!busy, egui::Button::new(if busy { "Checking…" } else { "Use the New Address" })).clicked() {
                    self.start(ui.ctx(), &new);
                }
            });
        }
        if !self.open {
            if let Some(url) = &self.done {
                line(ui, &format!("This computer now uses {url}. Each app takes the new address the next time it syncs."), weak);
            }
            if let Some(e) = self.error.as_ref().filter(|_| !self.forgetting) {
                line(ui, e, v.error_fg_color);
            }
            self.pair_again(ui, current, busy);
            ui.horizontal(|ui| {
                if ui.add_enabled(!busy, egui::Button::new("Change Address…")).clicked() {
                    *self = Address { open: true, typed: current.to_string(), sample: self.sample.take(), ..Address::default() };
                }
                if forget {
                    self.forget_button(ui, busy);
                }
                if let Some(beside) = beside.take() {
                    beside(ui);
                }
            });
            return change;
        }
        ui.horizontal(|ui| {
            ui.label("New address");
            ui.add_enabled(!busy && self.again.is_none(), egui::TextEdit::singleline(&mut self.typed).hint_text("cloud.example.com").desired_width(260.0));
        });
        if plain(&self.typed) {
            line(ui, PLAIN, warning);
        }
        line(ui, "For a server that moved: this computer stays paired, and nothing is sent again.", weak);
        if let Some(e) = &self.error {
            line(ui, e, v.error_fg_color);
        }
        if self.pair_again(ui, current, busy) {
            return change;
        }
        ui.horizontal(|ui| {
            let ready = !self.typed.trim().is_empty() && self.typed.trim().trim_end_matches('/') != current;
            if ui.add_enabled(ready && !busy, egui::Button::new(if busy { "Checking…" } else { "Change Address" })).clicked() {
                let typed = self.typed.clone();
                self.start(ui.ctx(), &typed);
            }
            if ui.add_enabled(!busy, egui::Button::new("Cancel")).clicked() {
                (self.open, self.error, self.unknown) = (false, None, None);
            }
            if forget {
                self.forget_button(ui, busy);
            }
        });
        change
    }

    /// Whether Forget This Server is waiting for the person to confirm, for an app that has
    /// more to say about what forgetting leaves behind.
    pub fn forgetting(&self) -> bool {
        self.forgetting
    }

    fn forget_button(&mut self, ui: &mut egui::Ui, busy: bool) {
        if ui.add_enabled(!busy, egui::Button::new("Forget This Server…")).clicked() {
            (self.forgetting, self.error, self.again) = (true, None, None);
        }
    }

    /// When the server at the address tried doesn't know this computer: the offer to pair with
    /// it instead, and its form once taken. True while the form shows.
    fn pair_again(&mut self, ui: &mut egui::Ui, current: &str, busy: bool) -> bool {
        let Some(url) = self.unknown.clone() else { return false };
        let weak = ui.visuals().weak_text_color();
        let Some((_, code, name)) = &mut self.again else {
            ui.add(egui::Label::new(RichText::new(format!("To use that server instead, pair this computer with it. This computer then stops using {current}.")).small().color(weak)).wrap());
            if ui.add_enabled(!busy, egui::Button::new("Pair Again at This Address")).clicked() {
                let name = std::fs::read_to_string("/etc/hostname").map(|h| h.trim().to_string()).unwrap_or_default();
                self.again = Some((url, String::new(), name));
            }
            return false;
        };
        egui::Grid::new("cloud-pair-again").num_columns(2).spacing([12.0, 8.0]).show(ui, |ui| {
            ui.label("Pairing code");
            ui.add_enabled(!busy, egui::TextEdit::singleline(code).hint_text("000 000").desired_width(200.0));
            ui.end_row();
            ui.label("This computer");
            ui.add_enabled(!busy, egui::TextEdit::singleline(name).desired_width(200.0));
            ui.end_row();
        });
        ui.add(egui::Label::new(RichText::new(format!("For a code, open {url} on a device paired with it, then Preferences, Devices and Pair a Device.")).small().color(weak)).wrap());
        let ready = !code.trim().is_empty() && !name.trim().is_empty();
        ui.horizontal(|ui| {
            if ui.add_enabled(ready && !busy, egui::Button::new(if busy { "Pairing…" } else { "Pair" })).clicked() {
                self.pair(ui.ctx());
            }
            if ui.add_enabled(!busy, egui::Button::new("Cancel")).clicked() {
                self.again = None;
            }
        });
        true
    }

    /// Checks the new address and moves there, on a thread.
    fn start(&mut self, ctx: &egui::Context, typed: &str) {
        let typed = typed.to_string();
        self.unknown = crate::address(&typed).ok();
        self.run(ctx, move || {
            Server::saved()
                .ok_or_else(|| "This computer isn't paired with a Burrow Bubble server.".to_string())
                .and_then(|s| s.change_address(&typed))
                .map(|s| Change::Server(s.url))
        });
    }

    /// Pairs with the server that didn't know this computer, which replaces the old pairing.
    fn pair(&mut self, ctx: &egui::Context) {
        let Some((url, code, name)) = self.again.clone() else { return };
        self.run(ctx, move || Server::pair(&url, &code, &name).map(|s| Change::Server(s.url)));
    }

    /// Forgets the server here, whether or not it's there to hear it.
    fn forget(&mut self, ctx: &egui::Context, current: &str) {
        let current = current.to_string();
        self.run(ctx, move || {
            match Server::saved() {
                Some(s) => s.forget(),
                None => crate::forget_here(&current),
            }
            .map(|_| Change::Forgotten)
        });
    }

    fn run(&mut self, ctx: &egui::Context, work: impl FnOnce() -> Result<Change, String> + Send + 'static) {
        self.error = None;
        if self.sample.is_some() {
            return;
        }
        let (tx, rx) = channel();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let _ = tx.send(work());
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
    /// For screenshots: `BURROW_BUBBLE_PAIR=code` shows a code made. None when it isn't set.
    pub fn sample() -> Option<PairCode> {
        let mode = std::env::var("BURROW_BUBBLE_PAIR").ok()?;
        Some(PairCode {
            code: (mode == "code").then(|| "482913".into()),
            choosing: mode == "choose",
            sample: true,
            ..PairCode::default()
        })
    }

    /// Whether it's only its button, which fits on a row with others.
    pub fn idle(&self) -> bool {
        !self.choosing && self.code.is_none() && self.error.is_none()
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
                .ok_or_else(|| "This computer isn't paired with a Burrow Bubble server.".to_string())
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
