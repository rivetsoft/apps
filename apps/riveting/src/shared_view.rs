//! Rooms other people share with this person on Rivet Cloud, listed in the sidebar under Shared
//! with you once this computer is paired. Opening one reads its lines through the share and
//! follows that room's own event stream. A room shared to talk in has a message field; one
//! shared to read keeps the field turned off and says who shared it, as the phone app does.
//! On a computer that isn't paired, nothing here asks the server anything.

use std::time::{Duration, Instant};

use eframe::egui::{self, Pos2, Rect, RichText, Sense, Vec2};
use rivet_cloud_client::{Follow, Heard};
use rivet_look::fonts::ui_font;
use rivet_look::theme;
use serde_json::{Value, json};

use crate::gui::{App, Row, View, bubble, clock, day, day_rule, person_face, typing};
use crate::markdown;
use crate::remote::Done;

/// How often the list is read again while nothing on the server says it changed.
const LIST_EVERY: Duration = Duration::from_secs(60);

/// The lines read at most when a room opens: the newest ones.
const LINES: u64 = 200;

#[derive(Default)]
pub(crate) struct SharedRooms {
    /// The rooms, as the server last listed them.
    pub list: Vec<Value>,
    /// The open room, by its share.
    pub open: Option<String>,
    /// The open room's lines, as the server gave them.
    pub lines: Vec<Value>,
    follow: Option<Follow>,
    pub draft: String,
    listing: bool,
    reading: bool,
    /// A change heard while the lines were being read: they're read again once that's done.
    stale: bool,
    sending: bool,
    listed_at: Option<Instant>,
}

impl SharedRooms {
    fn room(&self, share: &str) -> Option<&Value> {
        self.list.iter().find(|r| r["share"].as_str() == Some(share))
    }
}

/// "#rrggbb" as a color, for a Rivet's face.
fn rgb(s: &str) -> Option<[u8; 3]> {
    let s = s.strip_prefix('#').filter(|s| s.len() == 6)?;
    let n = u32::from_str_radix(s, 16).ok()?;
    Some([(n >> 16) as u8, (n >> 8) as u8, n as u8])
}

/// A room's Rivets, by name, with their faces' colors.
fn members(room: &Value) -> Vec<(String, [u8; 3])> {
    room["members"].as_array().into_iter().flatten().filter_map(|m| Some((m["name"].as_str()?.to_string(), rgb(m["face"]["color"].as_str()?)?))).collect()
}

/// A room's row in the sidebar: its Rivets' faces, its name, who shared it and its last line.
pub(crate) fn row(room: &Value) -> Option<Row> {
    let share = room["share"].as_str()?.to_string();
    let last = &room["last"];
    let text = last["text"].as_str().unwrap_or_default().lines().find(|t| !t.trim().is_empty()).unwrap_or_default().trim().to_string();
    let preview = match last["speaker"].as_str() {
        Some(s) if !s.is_empty() && !text.is_empty() => format!("{s}: {text}"),
        _ => text,
    };
    // Another person's Rivets show as drawings: their pictures stay on their server.
    let faces = members(room).into_iter().map(|m| crate::desk::Face { pose: "solo".into(), color: m.1, picture: String::new() }).collect();
    Some(Row::shared(share, room["name"].as_str().unwrap_or_default().to_string(), format!("by {}", room["by"].as_str().unwrap_or_default()), preview, last["at"].as_u64().unwrap_or(0), room["busy"].as_bool().unwrap_or(false), faces))
}

impl App {
    /// Reads the rooms shared with this person, when this computer is paired.
    pub(crate) fn shared_list(&mut self) {
        let Some(server) = self.cloud.server.clone() else { return };
        if self.cloud.shared.listing {
            return;
        }
        self.cloud.shared.listing = true;
        self.cloud.shared.listed_at = Some(Instant::now());
        self.cloud.run(&self.ctx, move || Done::SharedRooms(server.call("GET", "/api/v1/shared-rooms", None).map(|v| v["rooms"].as_array().cloned().unwrap_or_default())));
    }

    fn shared_lines(&mut self) {
        let (Some(server), Some(share)) = (self.cloud.server.clone(), self.cloud.shared.open.clone()) else { return };
        if self.cloud.shared.reading {
            self.cloud.shared.stale = true;
            return;
        }
        self.cloud.shared.reading = true;
        let count = self.cloud.shared.room(&share).and_then(|r| r["lines"].as_u64()).unwrap_or(0);
        let path = format!("/api/v1/shared-rooms/{share}/lines?from={}&limit={LINES}", count.saturating_sub(LINES));
        self.cloud.run(&self.ctx, move || Done::SharedLines(share, server.call("GET", &path, None)));
    }

    /// Opens a shared room: its lines, and its events from the server.
    pub(crate) fn open_shared(&mut self, share: &str) {
        let Some(server) = self.cloud.server.clone() else { return };
        let event = self.cloud.shared.room(share).and_then(|r| r["event"].as_u64()).unwrap_or(0);
        self.open = None;
        self.view = View::Chat;
        let s = &mut self.cloud.shared;
        if s.open.as_deref() != Some(share) {
            s.draft.clear();
        }
        s.open = Some(share.to_string());
        s.lines.clear();
        let ctx = self.ctx.clone();
        s.follow = Some(server.follow_at(&format!("/api/v1/shared-rooms/{share}/events"), event, Some(std::sync::Arc::new(move || ctx.request_repaint()))));
        self.shared_lines();
    }

    /// Closes the open shared room, as when a Rivet or a room of this person's own opens.
    pub(crate) fn close_shared(&mut self) {
        let s = &mut self.cloud.shared;
        s.open = None;
        s.follow = None;
        s.lines.clear();
    }

    /// What came back from the server about shared rooms.
    pub(crate) fn shared_done(&mut self, done: Done) {
        match done {
            Done::SharedRooms(Ok(list)) => {
                self.cloud.shared.listing = false;
                if let Some(share) = self.cloud.shared.open.clone()
                    && !list.iter().any(|r| r["share"].as_str() == Some(share.as_str()))
                {
                    let name = self.cloud.shared.room(&share).and_then(|r| r["name"].as_str()).unwrap_or("That room").to_string();
                    self.close_shared();
                    self.note = Some(format!("{name} isn't shared with you any more."));
                }
                self.cloud.shared.list = list;
            }
            Done::SharedRooms(Err(_)) => self.cloud.shared.listing = false,
            Done::SharedLines(share, got) => {
                self.cloud.shared.reading = false;
                if self.cloud.shared.open.as_deref() != Some(share.as_str()) {
                    return;
                }
                match got {
                    Ok(v) => self.cloud.shared.lines = v["lines"].as_array().cloned().unwrap_or_default(),
                    // Ended or gone: the list says which.
                    Err(_) => self.shared_list(),
                }
                if std::mem::take(&mut self.cloud.shared.stale) {
                    self.shared_lines();
                }
            }
            Done::SharedSent(share, text, Err(e)) => {
                self.cloud.shared.sending = false;
                if self.cloud.shared.open.as_deref() == Some(share.as_str()) && self.cloud.shared.draft.is_empty() {
                    self.cloud.shared.draft = text;
                }
                self.note = Some(e);
            }
            Done::SharedSent(..) => self.cloud.shared.sending = false,
            _ => {}
        }
    }

    /// Every frame: what the open room's event stream said, and the list read again now and then.
    pub(crate) fn shared_poll(&mut self) {
        if self.cloud.server.is_none() {
            return;
        }
        if self.cloud.shared.listed_at.is_none_or(|t| t.elapsed() > LIST_EVERY) {
            self.shared_list();
        }
        let heard: Vec<Heard> = self.cloud.shared.follow.as_ref().map(|f| f.rx.try_iter().collect()).unwrap_or_default();
        for h in heard {
            match h {
                Heard::Event(e) => {
                    let busy = match e["type"].as_str() {
                        Some("busy") => Some(true),
                        Some("idle") => Some(false),
                        _ => None,
                    };
                    if let (Some(b), Some(share)) = (busy, self.cloud.shared.open.clone())
                        && let Some(r) = self.cloud.shared.list.iter_mut().find(|r| r["share"].as_str() == Some(share.as_str()))
                    {
                        r["busy"] = json!(b);
                    }
                    if e["type"] == "reload" {
                        self.shared_list();
                    }
                    self.shared_lines();
                }
                // A share that ends closes its stream: the list says whether it's still there.
                Heard::Down(_) => self.shared_list(),
                Heard::Up => {}
            }
        }
        self.ctx.request_repaint_after(LIST_EVERY);
    }

    fn send_shared(&mut self) {
        let (Some(server), Some(share)) = (self.cloud.server.clone(), self.cloud.shared.open.clone()) else { return };
        let text = self.cloud.shared.draft.trim().to_string();
        if text.is_empty() || self.cloud.shared.sending {
            return;
        }
        self.cloud.shared.draft.clear();
        self.cloud.shared.sending = true;
        self.cloud.run(&self.ctx, move || {
            let sent = server.call("POST", &format!("/api/v1/shared-rooms/{share}/messages"), Some(json!({ "text": text }))).map(drop);
            Done::SharedSent(share, text, sent)
        });
    }

    /// Checks: two rooms shared with this person, Trip to read and Garden to talk in, and
    /// `shared-edit` opens Garden where `shared` opens Trip.
    pub(crate) fn sample_shared(&mut self, scene: &str) {
        let face = |name: &str, color: &str| json!({ "name": name, "face": { "pose": "wave", "color": color } });
        let at = self.now() - 3600;
        self.cloud.shared.list = vec![
            json!({ "share": "trip", "name": "Trip", "by": "Aaron", "access": "read", "busy": false, "lines": 4, "lead": "Nova", "members": [face("Nova", "#d53f8c"), face("Kai", "#0084b8"), face("Ada", "#e5a50a")], "last": { "speaker": "Ada", "text": "The hotel by the station has rooms on the 14th.", "at": at + 540 } }),
            json!({ "share": "garden", "name": "Garden", "by": "Kim", "access": "edit", "busy": true, "lines": 3, "members": [face("Fern", "#26a269"), face("Moss", "#8f5ea2")], "last": { "speaker": "Fern", "text": "Plant the garlic before the first frost.", "at": at + 300 } }),
        ];
        let line = |speaker: &str, text: &str, at: u64, state: &str| json!({ "line": { "speaker": speaker, "text": text, "at": at, "state": state } });
        (self.cloud.shared.open, self.cloud.shared.lines) = if scene == "shared-edit" {
            (
                Some("garden".into()),
                vec![
                    line("Kim", "@Fern when should the garlic go in?", at, "said"),
                    line("Fern", "Plant the garlic before the first frost. Set the cloves pointy end up, about 5 cm deep.", at + 300, "said"),
                    line("Sam", "@Moss and the tomatoes for next year?", at + 400, "said"),
                    line("Moss", "", at + 410, "working"),
                ],
            )
        } else {
            (
                Some("trip".into()),
                vec![
                    line("Aaron", "@everyone we need a plan for the conference week.", at, "said"),
                    line("Nova", "I'll split it: Kai takes the trains, Ada the hotel.", at + 60, "said"),
                    line("Kai", "The 08:10 train gets in at 11:45, with time before the first talk.", at + 420, "said"),
                    line("Ada", "The hotel by the station has rooms on the 14th, **€96** a night with breakfast.", at + 540, "said"),
                ],
            )
        };
        self.open = None;
    }

    /// The open shared room: who shared it and its Rivets, its lines, and the message field.
    pub(crate) fn shared_room(&mut self, ui: &mut egui::Ui) {
        let Some(share) = self.cloud.shared.open.clone() else { return };
        let room = self.cloud.shared.room(&share).cloned().unwrap_or(Value::Null);
        let v = ui.visuals().clone();
        let weak = v.weak_text_color();
        let (name, by) = (room["name"].as_str().unwrap_or_default().to_string(), room["by"].as_str().unwrap_or_default().to_string());
        let can_write = room["access"] == "edit";
        let members = members(&room);

        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            let shown: Vec<[u8; 3]> = members.iter().take(4).map(|m| m.1).collect();
            if !shown.is_empty() {
                let (size, step) = (22.0, 15.0);
                let (row, _) = ui.allocate_exact_size(Vec2::new(size + step * (shown.len() - 1) as f32, size), Sense::hover());
                for (k, c) in shown.iter().enumerate() {
                    self.faces.small(ui, Rect::from_min_size(Pos2::new(row.left() + step * k as f32, row.top()), Vec2::splat(size)), *c);
                }
            }
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                ui.add(egui::Label::new(RichText::new(&name).font(ui_font(17.0)).color(v.strong_text_color())).truncate().selectable(false));
                let rivets = if members.len() == 1 { "1 Rivet".to_string() } else { format!("{} Rivets", members.len()) };
                let mut sub = format!("Shared by {by} · {rivets}");
                if let Some(lead) = room["lead"].as_str() {
                    sub.push_str(&format!(" · led by {lead}"));
                }
                ui.add(egui::Label::new(RichText::new(sub).size(12.0).color(weak)).truncate().selectable(false));
            });
        });
        ui.add_space(4.0);
        ui.separator();
        ui.add_space(4.0);

        egui::Panel::bottom("riveting-shared-composer").show_separator_line(false).frame(egui::Frame::NONE.inner_margin(egui::Margin { left: 0, right: 0, top: 10, bottom: 0 })).show(ui, |ui| {
            if !can_write {
                ui.label(RichText::new(format!("{by} shared this room with you to read.")).size(12.5).color(weak));
                ui.add_space(4.0);
            }
            let mut send = false;
            ui.add_enabled_ui(can_write && !self.cloud.shared.sending, |ui| {
                ui.horizontal(|ui| {
                    let w = ui.available_width() - 70.0;
                    let field = ui.add(egui::TextEdit::multiline(&mut self.cloud.shared.draft).hint_text("Message the room").desired_rows(1).desired_width(w).return_key(None)).accessible_name("Message");
                    if field.has_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter) && !i.modifiers.shift) {
                        send = true;
                    }
                    if ui.add_sized([62.0, 30.0], egui::Button::new("Send")).clicked() {
                        send = true;
                    }
                });
            });
            if send {
                self.send_shared();
            }
        });

        let lines = self.cloud.shared.lines.clone();
        if lines.is_empty() {
            ui.add_space((ui.available_height() * 0.3).max(24.0));
            ui.vertical_centered(|ui| {
                ui.label(RichText::new(if self.cloud.shared.reading { "Reading the room…" } else { "Nothing here yet." }).color(weak));
            });
            return;
        }
        let me = self.me();
        let now = self.now();
        egui::ScrollArea::vertical().id_salt(("shared-room", share.clone())).auto_shrink([false, false]).stick_to_bottom(true).show(ui, |ui| {
            ui.set_max_width(ui.available_width().min(760.0));
            let mut shown_day = None;
            let mut prev: Option<(String, u64)> = None;
            for item in &lines {
                let line = &item["line"];
                let (speaker, text, at) = (line["speaker"].as_str().unwrap_or_default(), line["text"].as_str().unwrap_or_default(), line["at"].as_u64().unwrap_or(0));
                let working = line["state"] == "working";
                if at > 0 && !working {
                    let d = day(at, now);
                    if shown_day.as_ref() != Some(&d) {
                        day_rule(ui, &d);
                        shown_day = Some(d);
                    }
                }
                if speaker.is_empty() {
                    if !text.is_empty() {
                        ui.add_space(10.0);
                        ui.horizontal(|ui| {
                            ui.add_space(48.0);
                            ui.add(egui::Label::new(RichText::new(text).size(13.0).italics().color(weak)).wrap());
                        });
                    }
                    prev = None;
                    continue;
                }
                if text.is_empty() && !working {
                    continue;
                }
                let follows = prev.as_ref().is_some_and(|(s, t)| s == speaker && at.saturating_sub(*t) < 600);
                prev = Some((speaker.to_string(), at));
                ui.add_space(if follows { 3.0 } else { 14.0 });
                let max_w = (ui.available_width() * 0.78).min(580.0);
                ui.horizontal_top(|ui| {
                    let face = 36.0;
                    let (fr, _) = ui.allocate_exact_size(Vec2::new(face + 4.0, if follows { 4.0 } else { face + 4.0 }), Sense::hover());
                    if !follows {
                        let fr = Rect::from_min_size(fr.min, Vec2::splat(face));
                        match members.iter().find(|m| m.0 == speaker) {
                            Some(m) => self.faces.small(ui, fr, m.1),
                            // A person: the one who shared the room, or someone else it's shared with.
                            None => person_face(ui, fr, &(speaker.chars().next().map(|c| c.to_uppercase().to_string()).unwrap_or_default(), me.1)),
                        }
                    }
                    ui.add_space(6.0);
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 3.0;
                        if !follows {
                            ui.horizontal(|ui| {
                                ui.label(RichText::new(speaker).font(ui_font(14.0)).color(v.strong_text_color()));
                                if at > 0 && !working {
                                    ui.label(RichText::new(clock(at)).size(11.5).color(weak));
                                }
                            });
                        }
                        if working && text.is_empty() {
                            bubble(ui, false, !follows, 80.0, |ui| typing(ui, weak));
                        } else {
                            let failed = (line["state"] == "failed").then(|| theme::status(ui.ctx()).danger);
                            bubble(ui, false, !follows, max_w, |ui| markdown::show(ui, text, 14.0, failed));
                        }
                    });
                });
            }
            ui.add_space(12.0);
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_shared_room_is_listed_with_who_shared_it_and_its_last_line() {
        let room = json!({ "share": "s1", "conv": "share:s1", "name": "Trip", "by": "Aaron", "access": "read", "busy": false, "lines": 2,
            "members": [{ "name": "Nova", "face": { "pose": "wave", "color": "#d53f8c" } }, { "name": "Kai", "face": { "pose": "think", "color": "#0084b8" } }],
            "last": { "speaker": "Nova", "text": "On it\nmore", "at": 1_800_000_000u64 } });
        let r = row(&room).unwrap();
        assert_eq!((r.share.as_deref(), r.name.as_str(), r.title.as_str(), r.preview.as_str(), r.at), (Some("s1"), "Trip", "by Aaron", "Nova: On it", 1_800_000_000));
        assert_eq!(r.faces.iter().map(|f| f.color).collect::<Vec<_>>(), vec![[0xd5, 0x3f, 0x8c], [0x00, 0x84, 0xb8]]);
        assert!(row(&json!({ "name": "No share" })).is_none());
    }
}
