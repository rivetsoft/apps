//! Share by link: the panel for a note in a vault that syncs with Rivet Cloud. It goes through the
//! server's API (/api/v1/note-links), so the link, how long it works and turning it off are the
//! same as in the web app. Each request runs on a thread, with the server read from the keyring.

use std::sync::mpsc::{Receiver, channel};

use eframe::egui::{self, Key, Vec2};
use rivet_look::theme::{r_lg, r_sm, status};
use serde_json::{Value, json};

/// How long a link can work, as the server takes it (days; 0 is until it's turned off).
const DAYS: [(i64, &str); 4] = [(0, "Never"), (1, "In 1 day"), (7, "In 7 days"), (30, "In 30 days")];

#[derive(Clone, Debug, PartialEq)]
struct Link {
    id: String,
    url: String,
    expires: Option<i64>,
}

enum Ask {
    Look,
    Make,
    Days(i64),
    Regenerate,
    Stop,
}

pub(super) struct SharePanel {
    /// The vault's name on the server and the note's place in it.
    vault: String,
    path: String,
    title: String,
    link: Option<Link>,
    /// The server's address: whether it's https, and whether it's public.
    address: Option<(bool, bool)>,
    loaded: bool,
    busy: Option<Receiver<Result<Value, String>>>,
    error: Option<String>,
    /// When Copy Link was pressed, to say Copied for a moment.
    copied: Option<f64>,
    /// For screenshots: no server, only what the panel would show.
    sample: bool,
}

/// What the server's list says about one note's link.
fn link_of(got: &Value, vault: &str, path: &str) -> Option<Link> {
    let l = got["links"].as_array()?.iter().find(|l| l["vault"] == vault && l["path"] == path)?;
    Some(Link { id: l["id"].as_str()?.to_string(), url: l["url"].as_str()?.to_string(), expires: l["expires"].as_i64() })
}

fn enc(s: &str) -> String {
    s.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-._~".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect()
}

impl SharePanel {
    pub(super) fn new(vault: String, path: String, title: String, ctx: &egui::Context) -> SharePanel {
        let mut p = SharePanel { vault, path, title, link: None, address: None, loaded: false, busy: None, error: None, copied: None, sample: false };
        p.ask(Ask::Look, ctx);
        p
    }

    /// For screenshots: RIVET_NOTES_SHARE=on shows the note shared for 7 days on a public https
    /// server, =off not shared yet, =local shared on a server only this network reaches.
    pub(super) fn sample(mode: &str, title: String) -> SharePanel {
        let on = mode != "off";
        let url = if mode == "local" { "http://192.168.1.20:8080/s/3f9a1c07d2b84e6a" } else { "https://cloud.example.org/s/3f9a1c07d2b84e6a91c5d0e7b2f4a8c1" };
        let expires = (mode == "on").then(|| chrono::Local::now().timestamp() + 7 * 86_400);
        SharePanel { vault: "Notes".into(), path: String::new(), title, link: on.then(|| Link { id: "1".into(), url: url.into(), expires }), address: Some(if mode == "local" { (false, false) } else { (true, true) }), loaded: true, busy: None, error: None, copied: None, sample: true }
    }

    fn ask(&mut self, ask: Ask, ctx: &egui::Context) {
        if self.sample || self.busy.is_some() {
            return;
        }
        let (tx, rx) = channel();
        self.busy = Some(rx);
        self.error = None;
        let (vault, path, id) = (self.vault.clone(), self.path.clone(), self.link.as_ref().map(|l| l.id.clone()).unwrap_or_default());
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let r = (|| {
                let server = rivet_cloud_client::Server::saved().ok_or("This computer isn't paired with Rivet Cloud any more. Pair it in Preferences.")?;
                let one = format!("/api/v1/note-links/{}", enc(&id));
                match ask {
                    Ask::Look => None,
                    Ask::Make => Some(server.call("POST", "/api/v1/note-links", Some(json!({ "vault": vault, "path": path, "days": 0 })))),
                    Ask::Days(d) => Some(server.call("PATCH", &one, Some(json!({ "days": d })))),
                    Ask::Regenerate => Some(server.call("PATCH", &one, Some(json!({ "regenerate": true })))),
                    Ask::Stop => Some(server.call("DELETE", &one, None)),
                }
                .transpose()?;
                server.call("GET", "/api/v1/note-links", None)
            })();
            let _ = tx.send(r);
            ctx.request_repaint();
        });
    }

    fn take(&mut self) {
        let Some(rx) = &self.busy else { return };
        let Ok(r) = rx.try_recv() else { return };
        self.busy = None;
        self.loaded = true;
        match r {
            Ok(got) => {
                self.link = link_of(&got, &self.vault, &self.path);
                self.address = Some((got["address"]["https"].as_bool().unwrap_or(true), got["address"]["public"].as_bool().unwrap_or(true)));
            }
            Err(e) => self.error = Some(e),
        }
    }

    /// Draws the panel; false once it's closed.
    pub(super) fn show(&mut self, ctx: &egui::Context) -> bool {
        self.take();
        let mut open = true;
        let frame = egui::Frame::popup(&ctx.global_style()).inner_margin(egui::Margin::same(24)).corner_radius(r_lg());
        let now = ctx.input(|i| i.time);
        egui::Modal::new(egui::Id::unique("notes-share")).frame(frame).show(ctx, |ui| {
            ui.set_width(460.0);
            let v = ui.visuals().clone();
            let weak = v.weak_text_color();
            let busy = self.busy.is_some();
            ui.label(egui::RichText::new("Share Note").heading().color(v.strong_text_color()));
            ui.add_space(2.0);
            ui.add(egui::Label::new(egui::RichText::new(&self.title).color(weak)).truncate());
            ui.add_space(16.0);
            if !self.loaded {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label(egui::RichText::new("Asking Rivet Cloud…").color(weak));
                });
            } else {
                let mut on = self.link.is_some();
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.set_width(ui.available_width() - 48.0);
                        ui.label(egui::RichText::new("Share by link").color(v.strong_text_color()));
                        ui.label(egui::RichText::new("Anyone with the link can read this note, but not change it.").small().color(weak));
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if rivet_look::widgets::switch(ui, &mut on, !busy, "Share by link").clicked() {
                            self.ask(if on { Ask::Make } else { Ask::Stop }, ctx);
                        }
                    });
                });
                if let Some(link) = self.link.clone() {
                    ui.add_space(14.0);
                    ui.horizontal(|ui| {
                        let copied = self.copied.is_some_and(|t| now - t < 2.0);
                        let label = if copied { "Copied" } else { "Copy Link" };
                        let w = ui.available_width() - 110.0;
                        let mut url = link.url.clone();
                        ui.add(egui::TextEdit::singleline(&mut url).desired_width(w).font(egui::TextStyle::Monospace).min_size(Vec2::new(0.0, 30.0)).align(egui::Align2::LEFT_CENTER)).accessible_name("Link");
                        let b = egui::Button::new(egui::RichText::new(label).color(v.selection.stroke.color).strong()).fill(v.selection.bg_fill).corner_radius(r_sm()).min_size(Vec2::new(100.0, 30.0));
                        if ui.add(b).clicked() {
                            ctx.copy_text(link.url.clone());
                            self.copied = Some(now);
                            ctx.request_repaint_after(std::time::Duration::from_secs(2));
                        }
                    });
                    ui.add_space(14.0);
                    ui.horizontal(|ui| {
                        ui.label("Link expires");
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let shown = match link.expires {
                                None => "Never".to_string(),
                                Some(at) => chrono::DateTime::from_timestamp(at, 0).map(|d| d.with_timezone(&chrono::Local).format("On %B %-d, %-I:%M %p").to_string()).unwrap_or_default(),
                            };
                            ui.add_enabled_ui(!busy, |ui| {
                                egui::ComboBox::from_id_salt("share-days").selected_text(shown).width(170.0).show_ui(ui, |ui| {
                                    for (d, label) in DAYS {
                                        if ui.selectable_label(d == 0 && link.expires.is_none(), label).clicked() {
                                            self.ask(Ask::Days(d), ctx);
                                        }
                                    }
                                });
                            });
                        });
                    });
                    ui.add_space(10.0);
                    ui.horizontal(|ui| {
                        if ui.add_enabled(!busy, egui::Button::new("New Link").corner_radius(r_sm())).clicked() {
                            self.ask(Ask::Regenerate, ctx);
                        }
                        ui.label(egui::RichText::new("The old link stops working.").small().color(weak));
                    });
                }
                let warn = match self.address {
                    Some((false, _)) => Some("This server's address doesn't use https, so the note can be read on its way to whoever opens it. Set up https before sharing."),
                    Some((true, false)) => Some("Only devices that can reach this server's address, such as those on your network, can open the link."),
                    _ => None,
                };
                if let Some(w) = warn {
                    ui.add_space(14.0);
                    ui.add(egui::Label::new(egui::RichText::new(w).color(status(ctx).warning)).wrap());
                }
            }
            if let Some(e) = &self.error {
                ui.add_space(12.0);
                ui.add(egui::Label::new(egui::RichText::new(e).color(status(ctx).danger)).wrap());
            }
            ui.add_space(20.0);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.add(egui::Button::new("Done").corner_radius(r_sm()).min_size(Vec2::new(72.0, 30.0))).clicked() {
                    open = false;
                }
                if busy && self.loaded {
                    ui.spinner();
                }
            });
            if ui.input(|i| i.key_pressed(Key::Escape)) {
                open = false;
            }
        });
        open
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_the_note_in_the_list() {
        let got = json!({ "links": [{ "id": "a", "vault": "Work", "path": "Plans/Trip.md", "url": "https://c.example/s/1", "expires": null }, { "id": "b", "vault": "Notes", "path": "Plans/Trip.md", "url": "https://c.example/s/2", "expires": 99 }] });
        assert_eq!(link_of(&got, "Notes", "Plans/Trip.md"), Some(Link { id: "b".into(), url: "https://c.example/s/2".into(), expires: Some(99) }));
        assert_eq!(link_of(&got, "Work", "Plans/Trip.md").unwrap().expires, None);
        assert_eq!(link_of(&got, "Work", "Other.md"), None);
        assert_eq!(enc("a b/c"), "a%20b%2Fc");
    }
}
