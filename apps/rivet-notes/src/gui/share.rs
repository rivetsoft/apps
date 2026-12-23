//! Share by link: the panel for a note in a vault that syncs with Burrow Bubble. It goes through the
//! server's API (/api/v1/note-links), so the link, how long it works and turning it off are the
//! same as in the web app. Each request runs on a thread, with the server read from the keyring.

use rivet_i18n::t;
use std::sync::mpsc::{Receiver, channel};

use eframe::egui::{self, Key, Vec2};
use rivet_look::theme::{r_sm, status};
use serde_json::{Value, json};

/// How long a link can work, as the server takes it (days; 0 is until it's turned off).
const DAYS: [i64; 4] = [0, 1, 7, 30];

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
    /// Whether anyone but the server's own computer can open its links.
    outside: bool,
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
        let mut p = SharePanel { vault, path, title, link: None, outside: true, loaded: false, busy: None, error: None, copied: None, sample: false };
        p.ask(Ask::Look, ctx);
        p
    }

    /// For screenshots: RIVET_NOTES_SHARE=on shows the note shared for 7 days, =off not shared
    /// yet, =local not shared on a server only its own computer reaches.
    pub(super) fn sample(mode: &str, title: String) -> SharePanel {
        let on = mode == "on";
        let url = "https://cloud.example.org/s/3f9a1c07d2b84e6a91c5d0e7b2f4a8c1";
        let expires = (mode == "on").then(|| chrono::Local::now().timestamp() + 7 * 86_400);
        SharePanel { vault: "Notes".into(), path: String::new(), title, link: on.then(|| Link { id: "1".into(), url: url.into(), expires }), outside: mode != "local", loaded: true, busy: None, error: None, copied: None, sample: true }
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
                let server = burrow_bubble_client::Server::saved().ok_or(t!("share-not-paired"))?;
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
                self.outside = got["address"]["outside"].as_bool().unwrap_or(true);
            }
            Err(e) => self.error = Some(e),
        }
    }

    /// Draws the panel; false once it's closed.
    pub(super) fn show(&mut self, ctx: &egui::Context) -> bool {
        self.take();
        let mut open = true;
        let now = ctx.input(|i| i.time);
        rivet_look::dialog::modal(ctx, "notes-share", |ui| {
            ui.set_width(460.0);
            let v = ui.visuals().clone();
            let weak = v.weak_text_color();
            let busy = self.busy.is_some();
            ui.label(egui::RichText::new(t!("share-title")).heading().color(v.strong_text_color()));
            ui.add_space(2.0);
            ui.add(egui::Label::new(egui::RichText::new(&self.title).color(weak)).truncate());
            ui.add_space(16.0);
            if !self.loaded {
                ui.horizontal(|ui| {
                    rivet_look::widgets::spinner(ui);
                    ui.label(egui::RichText::new(t!("share-asking")).color(weak));
                });
            } else {
                let mut on = self.link.is_some();
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.set_width(ui.available_width() - 48.0);
                        ui.label(egui::RichText::new(t!("share-by-link")).color(v.strong_text_color()));
                        ui.label(egui::RichText::new(t!("share-by-link-line")).small().color(weak));
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let here = !on && !self.outside;
                        let mut switch = rivet_look::widgets::switch(ui, &mut on, !busy && !here, t!("share-by-link"));
                        if here {
                            switch = switch.on_hover_text(t!("share-here-only"));
                        }
                        if switch.clicked() {
                            self.ask(if on { Ask::Make } else { Ask::Stop }, ctx);
                        }
                    });
                });
                if let Some(link) = self.link.clone() {
                    ui.add_space(14.0);
                    ui.horizontal(|ui| {
                        let copied = self.copied.is_some_and(|t| now - t < 2.0);
                        let label = if copied { t!("share-copied") } else { t!("share-copy-link") };
                        let w = ui.available_width() - 110.0;
                        let mut url = link.url.clone();
                        ui.add(egui::TextEdit::singleline(&mut url).desired_width(w).font(egui::TextStyle::Monospace).min_size(Vec2::new(0.0, 30.0)).align(egui::Align2::LEFT_CENTER)).accessible_name(t!("prop-type-link"));
                        let b = rivet_look::widgets::primary(ui, egui::Button::new(egui::RichText::new(label).color(v.selection.stroke.color).strong())).corner_radius(r_sm()).min_size(Vec2::new(100.0, 30.0));
                        if ui.add(b).clicked() {
                            ctx.copy_text(link.url.clone());
                            self.copied = Some(now);
                            ctx.request_repaint_after(std::time::Duration::from_secs(2));
                        }
                    });
                    ui.add_space(14.0);
                    ui.horizontal(|ui| {
                        ui.label(t!("share-expires"));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let shown = match link.expires {
                                None => t!("share-never").to_string(),
                                Some(at) => chrono::DateTime::from_timestamp(at, 0).map(|d| d.with_timezone(&chrono::Local)).map(|d| t!("share-expires-on", date = crate::when::day_month(d.date_naive()), time = rivet_i18n::fmt::time(&d))).unwrap_or_default(),
                            };
                            ui.add_enabled_ui(!busy, |ui| {
                                egui::ComboBox::from_id_salt("share-days").selected_text(shown).width(170.0).show_ui(ui, |ui| {
                                    for d in DAYS {
                                        let label = if d == 0 { t!("share-never").to_string() } else { t!("share-in-days", count = d) };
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
                        if ui.add_enabled(!busy, egui::Button::new(t!("share-new-link")).corner_radius(r_sm())).on_hover_text(t!("share-new-link-tip")).clicked() {
                            self.ask(Ask::Regenerate, ctx);
                        }
                    });
                }
            }
            if let Some(e) = &self.error {
                ui.add_space(12.0);
                ui.add(egui::Label::new(egui::RichText::new(e).color(status(ctx).danger)).wrap());
            }
            ui.add_space(20.0);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.add(egui::Button::new(t!("share-done")).corner_radius(r_sm()).min_size(Vec2::new(72.0, 30.0))).clicked() {
                    open = false;
                }
                if busy && self.loaded {
                    rivet_look::widgets::spinner(ui);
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
