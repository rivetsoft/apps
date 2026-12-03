//! Rooms other people share with this person on Rivet Cloud, listed in the sidebar under Shared
//! with you once this computer is paired. Opening one reads its lines through the share and
//! follows that room's own event stream. A room shared to talk in has a message field; one
//! shared to read keeps the field turned off and says who shared it, as the phone app does.
//! Attachments in the room download through the share into the cache when they're shown, and a
//! room shared to talk in takes files with a message, as a room of the person's own does.
//! On a computer that isn't paired, nothing here asks the server anything.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use eframe::egui::{self, Pos2, Rect, RichText, Sense, Vec2};
use rivet_cloud_client::{Follow, Heard};
use rivet_look::fonts::ui_font;
use rivet_look::theme;
use serde_json::{Value, json};

use crate::gui::{App, Row, View, bubble, clock, day, day_rule, person_face, typing};
use crate::markdown;
use crate::remote::{Done, encoded};
use rivet_team::desk::{Face, Task, TaskState};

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
    /// What the open room shows: its chat, or its board or memory when the share shows them.
    pub pane: Pane,
    /// The open room's cards and memory, as the server last gave them.
    pub board: Option<Value>,
    pub memory: Option<Value>,
    /// A card being written for the open room's board, and which of its Rivets it's for.
    pub card: String,
    pub card_for: String,
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(crate) enum Pane {
    #[default]
    Chat,
    Board,
    Memory,
}

impl Pane {
    fn key(self) -> &'static str {
        match self {
            Pane::Chat => "chat",
            Pane::Board => "board",
            Pane::Memory => "memory",
        }
    }
}

impl SharedRooms {
    fn room(&self, share: &str) -> Option<&Value> {
        self.list.iter().find(|r| r["share"].as_str() == Some(share))
    }

    /// The open room, when it's shared to talk in: files may go with a message there.
    pub(crate) fn writable(&self) -> Option<String> {
        let share = self.open.clone()?;
        (self.room(&share)?["access"] == "edit").then_some(share)
    }
}

/// The key the files waiting in a shared room's composer are kept under, beside the
/// conversations' own.
pub(crate) fn pending_key(share: &str) -> String {
    format!("share:{share}")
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
        (s.pane, s.board, s.memory) = (Pane::Chat, None, None);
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

    /// Reads the open room's board or memory, when its share shows it.
    fn shared_extra(&mut self, pane: Pane) {
        let (Some(server), Some(share)) = (self.cloud.server.clone(), self.cloud.shared.open.clone()) else { return };
        if pane == Pane::Chat || self.checking {
            return;
        }
        let what = pane.key();
        self.cloud.run(&self.ctx, move || Done::SharedExtra(share.clone(), what, server.call("GET", &format!("/api/v1/shared-rooms/{share}/{what}"), None)));
    }

    fn add_card(&mut self) {
        let (Some(server), Some(share)) = (self.cloud.server.clone(), self.cloud.shared.open.clone()) else { return };
        let title = self.cloud.shared.card.trim().to_string();
        if title.is_empty() || self.cloud.shared.sending {
            return;
        }
        self.cloud.shared.sending = true;
        let rivet = self.cloud.shared.card_for.clone();
        self.cloud.run(&self.ctx, move || Done::SharedCard(share.clone(), server.call("POST", &format!("/api/v1/shared-rooms/{share}/board"), Some(json!({ "title": title, "rivet": rivet }))).map(drop)));
    }

    /// What came back from the server about shared rooms.
    pub(crate) fn shared_done(&mut self, done: Done) {
        match done {
            Done::SharedExtra(share, what, got) => {
                if self.cloud.shared.open.as_deref() != Some(share.as_str()) {
                    return;
                }
                match got {
                    Ok(v) if what == "board" => self.cloud.shared.board = Some(v),
                    Ok(v) => self.cloud.shared.memory = Some(v),
                    // The owner stopped showing it: back to the chat, and the list says what's shown now.
                    Err(e) => {
                        self.cloud.shared.pane = Pane::Chat;
                        self.note = Some(e);
                        self.shared_list();
                    }
                }
            }
            Done::SharedCard(share, got) => {
                self.cloud.shared.sending = false;
                match got {
                    Ok(()) => {
                        self.cloud.shared.card.clear();
                        if self.cloud.shared.open.as_deref() == Some(share.as_str()) {
                            self.shared_extra(Pane::Board);
                        }
                    }
                    Err(e) => self.note = Some(e),
                }
            }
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
            Done::SharedSent(share, text, files, Err(e)) => {
                self.cloud.shared.sending = false;
                if self.cloud.shared.open.as_deref() == Some(share.as_str()) && self.cloud.shared.draft.is_empty() {
                    self.cloud.shared.draft = text;
                }
                let key = pending_key(&share);
                if self.pending.get(&key).is_none_or(|p| p.is_empty()) && !files.is_empty() {
                    self.pending.insert(key, files);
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
                    // A Rivet moves its cards as it finishes.
                    if e["type"] == "ended" && self.cloud.shared.pane == Pane::Board {
                        self.shared_extra(Pane::Board);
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

    /// Where a shared room's attachments are kept on this computer once downloaded.
    fn shared_files(&self, share: &str) -> PathBuf {
        let root = if self.checking { self.data() } else { crate::settings::cloud_cache() };
        root.join("shared").join(share)
    }

    /// Downloads an attachment a shared room's line names into the cache, once, on a thread.
    fn shared_fetch(&mut self, share: &str, name: &str, to: &Path) {
        if self.checking || !self.cloud.fetching.insert(to.to_path_buf()) {
            return;
        }
        let Some(server) = self.cloud.server.clone() else { return };
        let (path, to) = (format!("/api/v1/shared-rooms/{share}/files/{}", encoded(name)), to.to_path_buf());
        self.cloud.run(&self.ctx, move || {
            let _ = server.download(&path, &to);
            Done::Fetched
        });
    }

    /// Sends the message: each waiting file first, which the server keeps in the room under the
    /// name it answers with (and the cache keeps a copy of), then the message naming them. What
    /// doesn't go is given back to the composer.
    fn send_shared(&mut self) {
        let (Some(server), Some(share)) = (self.cloud.server.clone(), self.cloud.shared.open.clone()) else { return };
        let text = self.cloud.shared.draft.trim().to_string();
        let key = pending_key(&share);
        if (text.is_empty() && self.pending.get(&key).is_none_or(|p| p.is_empty())) || self.cloud.shared.sending {
            return;
        }
        let files = self.pending.remove(&key).unwrap_or_default();
        self.cloud.shared.draft.clear();
        self.cloud.shared.sending = true;
        let cache = self.shared_files(&share);
        self.cloud.run(&self.ctx, move || {
            let mut names = Vec::new();
            for path in &files {
                let label = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                let unsent = |why: String| Done::SharedSent(share.clone(), text.clone(), files.clone(), Err(why));
                let bytes = match std::fs::read(path) {
                    Ok(b) => b,
                    Err(e) => return unsent(format!("{label} couldn't be read, so the message wasn't sent: {e}.")),
                };
                match server.send("POST", &format!("/api/v1/shared-rooms/{share}/files?name={}", encoded(&label)), Some(&bytes)) {
                    Ok((201, v)) => {
                        let name = v["name"].as_str().unwrap_or(&label).to_string();
                        if std::fs::create_dir_all(&cache).is_ok() {
                            let _ = std::fs::write(cache.join(&name), &bytes);
                        }
                        names.push(name);
                    }
                    Ok((status, v)) => return unsent(v["error"].as_str().map(str::to_string).unwrap_or_else(|| format!("{label} wasn't sent: the server answered {status}."))),
                    Err(e) => return unsent(e),
                }
            }
            let sent = server.call("POST", &format!("/api/v1/shared-rooms/{share}/messages"), Some(json!({ "text": text, "files": names }))).map(drop);
            let files = if sent.is_ok() { Vec::new() } else { files };
            Done::SharedSent(share, text, files, sent)
        });
    }

    /// Checks: two rooms shared with this person, Trip to read and Garden to talk in, and
    /// `shared-edit` opens Garden where `shared` opens Trip.
    pub(crate) fn sample_shared(&mut self, scene: &str) {
        let face = |name: &str, color: &str| json!({ "name": name, "face": { "pose": "wave", "color": color } });
        let at = self.now() - 3600;
        self.cloud.shared.list = vec![
            json!({ "share": "trip", "name": "Trip", "by": "Aaron", "access": "read", "busy": false, "lines": 4, "lead": "Nova", "members": [face("Nova", "#d53f8c"), face("Kai", "#0084b8"), face("Ada", "#e5a50a")], "last": { "speaker": "Ada", "text": "The hotel by the station has rooms on the 14th.", "at": at + 540 } }),
            json!({ "share": "garden", "name": "Garden", "by": "Kim", "access": "edit", "memory": true, "board": true, "busy": true, "lines": 3, "members": [face("Fern", "#26a269"), face("Moss", "#8f5ea2")], "last": { "speaker": "Fern", "text": "Plant the garlic before the first frost.", "at": at + 300 } }),
        ];
        let line = |speaker: &str, text: &str, at: u64, state: &str| json!({ "line": { "speaker": speaker, "text": text, "at": at, "state": state } });
        (self.cloud.shared.open, self.cloud.shared.lines) = if scene != "shared" {
            (
                Some("garden".into()),
                vec![
                    line("Kim", "@Fern when should the garlic go in?", at, "said"),
                    line("Fern", "Plant the garlic before the first frost. Set the cloves pointy end up, about 5 cm deep.", at + 300, "said"),
                    json!({ "line": { "speaker": "Sam", "text": "@Moss and the tomatoes for next year? The harvest cake came out well.", "at": at + 400, "state": "said", "files": ["harvest cake.png"] } }),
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
        // Test hook: RIVET_RIVETING_VIEW=shared-board and shared-memory show Garden's board and
        // memory, which Kim's share shows.
        if scene == "shared-board" || scene == "shared-memory" {
            let s = &mut self.cloud.shared;
            s.pane = if scene == "shared-board" { Pane::Board } else { Pane::Memory };
            let card = |title: &str, rivet: &str, state: &str| json!({ "title": title, "rivet": rivet, "state": state });
            s.board = Some(json!({ "tasks": [card("Order garlic bulbs", "Fern", "done"), card("Plan next year's tomato beds", "Moss", "working"), card("Find a cover for the raised bed", "Fern", "todo"), card("Ask about the water butt", "", "needs")] }));
            s.memory = Some(json!({ "items": [{ "text": "The garden faces south and gets sun from 10 to 4.", "pinned": true }, { "text": "Plant garlic before the first frost.", "pinned": false }, { "text": "Kim doesn't want anything sprayed.", "pinned": false }] }));
            s.card = "Mulch the strawberries".into();
            s.card_for = "Moss".into();
        }
        // Test hook: RIVET_RIVETING_VIEW=shared-files has a picture in a line of Garden and a
        // file waiting in its composer.
        if scene == "shared-edit" || scene == "shared-files" {
            let dir = self.shared_files("garden");
            let _ = std::fs::create_dir_all(&dir);
            let _ = rivet_kit::save_png(&dir.join("harvest cake.png"), &crate::gui::sample_cake());
            if scene == "shared-files" {
                let plan = dir.join("planting plan.md");
                let _ = std::fs::write(&plan, "# Spring\n\n- Garlic out in June\n- Tomatoes in May\n");
                self.pending.insert(pending_key("garden"), vec![plan]);
                self.cloud.shared.draft = "And this is what I'd plant where.".into();
            }
        }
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
            // The board and the memory, when the share shows them.
            let panes: Vec<(Pane, &str)> = [(Pane::Board, "Board"), (Pane::Memory, "Memory")].into_iter().filter(|(p, _)| room[p.key()] == true).collect();
            if !panes.is_empty() {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    for (pane, label) in [(Pane::Chat, "Chat")].into_iter().chain(panes).rev() {
                        if ui.selectable_label(self.cloud.shared.pane == pane, label).clicked() && self.cloud.shared.pane != pane {
                            self.cloud.shared.pane = pane;
                            self.shared_extra(pane);
                        }
                    }
                });
            }
        });
        ui.add_space(4.0);
        ui.separator();
        ui.add_space(4.0);
        match self.cloud.shared.pane {
            Pane::Board if room["board"] == true => return self.shared_board(ui, &room),
            Pane::Memory if room["memory"] == true => return self.shared_memory(ui, &room),
            _ => {}
        }

        egui::Panel::bottom("riveting-shared-composer").show_separator_line(false).frame(egui::Frame::NONE.inner_margin(egui::Margin { left: 0, right: 0, top: 10, bottom: 0 })).show(ui, |ui| {
            if !can_write {
                ui.label(RichText::new(format!("{by} shared this room with you to read.")).size(12.5).color(weak));
                ui.add_space(4.0);
            }
            let key = pending_key(&share);
            let waiting = self.pending.get(&key).cloned().unwrap_or_default();
            if can_write && !waiting.is_empty() {
                let mut drop = None;
                ui.horizontal_wrapped(|ui| {
                    for (k, path) in waiting.iter().enumerate() {
                        let name = path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
                        self.file_chip(ui, path, &name, "pending");
                        if ui.small_button("×").on_hover_text(format!("Don't attach {name}")).clicked() {
                            drop = Some(k);
                        }
                        ui.add_space(6.0);
                    }
                });
                if let Some(k) = drop
                    && let Some(list) = self.pending.get_mut(&key)
                {
                    list.remove(k);
                }
                ui.add_space(4.0);
            }
            if can_write && ui.ctx().input(|i| !i.raw.hovered_files.is_empty()) {
                ui.label(RichText::new("Drop to attach to this message").size(12.5).color(v.selection.bg_fill));
            }
            let mut send = false;
            let mut attach = false;
            ui.add_enabled_ui(can_write && !self.cloud.shared.sending, |ui| {
                ui.horizontal(|ui| {
                    if can_write && self.tool(ui, "mail-attachment-symbolic", "+", "Attach files", true, false) {
                        attach = true;
                    }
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
            if attach {
                self.pick_attachments(key);
            }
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
                if text.is_empty() && !working && line["files"].as_array().is_none_or(|f| f.is_empty()) {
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
                            if !text.is_empty() {
                                let failed = (line["state"] == "failed").then(|| theme::status(ui.ctx()).danger);
                                bubble(ui, false, !follows, max_w, |ui| markdown::show(ui, text, 14.0, failed));
                            }
                        }
                        let files: Vec<&str> = line["files"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
                        if !files.is_empty() {
                            let dir = self.shared_files(&share);
                            ui.horizontal_wrapped(|ui| {
                                for name in files {
                                    let path = dir.join(name);
                                    if !path.is_file() {
                                        self.shared_fetch(&share, name, &path);
                                    }
                                    if self.file_chip(ui, &path, name, "shared").clicked() {
                                        let _ = crate::files_view::open(&path);
                                    }
                                }
                            });
                        }
                    });
                });
            }
            ui.add_space(12.0);
        });
    }
}

impl App {
    /// A shared room's cards in the board's columns, with a field to add one on a share to write in.
    fn shared_board(&mut self, ui: &mut egui::Ui, room: &Value) {
        let weak = ui.visuals().weak_text_color();
        let members = members(room);
        if room["access"] == "edit" {
            let mut add = false;
            ui.horizontal(|ui| {
                let w = (ui.available_width() - 290.0).max(160.0);
                let field = ui.add(egui::TextEdit::singleline(&mut self.cloud.shared.card).char_limit(80).hint_text("A card for this room").desired_width(w)).accessible_name("Card title");
                add |= field.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                let shown = if self.cloud.shared.card_for.is_empty() { "For any of them".to_string() } else { format!("For {}", self.cloud.shared.card_for) };
                egui::ComboBox::from_id_salt("shared-card-for").selected_text(shown).width(160.0).show_ui(ui, |ui| {
                    ui.selectable_value(&mut self.cloud.shared.card_for, String::new(), "For any of them");
                    for (name, _) in &members {
                        ui.selectable_value(&mut self.cloud.shared.card_for, name.clone(), format!("For {name}"));
                    }
                });
                add |= ui.add_enabled(!self.cloud.shared.card.trim().is_empty() && !self.cloud.shared.sending, egui::Button::new("Add Card")).clicked();
            });
            if add {
                self.add_card();
            }
            ui.add_space(12.0);
        }
        let Some(board) = self.cloud.shared.board.clone() else {
            ui.label(RichText::new("Reading the board…").color(weak));
            return;
        };
        let tasks: Vec<Task> = board["tasks"].as_array().into_iter().flatten().filter_map(|t| Some(Task { title: t["title"].as_str()?.to_string(), rivet: t["rivet"].as_str().unwrap_or_default().to_string(), state: TaskState::parse(t["state"].as_str()?)?, conv: String::new() })).collect();
        if tasks.is_empty() {
            ui.label(RichText::new("No cards yet. They show here when a Rivet in the room puts one on the board.").color(weak));
            return;
        }
        let gap = 16.0;
        let w = ((ui.available_width() - gap * 3.0) / 4.0).max(150.0);
        egui::ScrollArea::both().id_salt("shared-board").auto_shrink([false, false]).show(ui, |ui| {
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                for state in TaskState::ALL {
                    let here: Vec<&Task> = tasks.iter().filter(|t| t.state == state).collect();
                    ui.vertical(|ui| {
                        ui.set_width(w);
                        ui.spacing_mut().item_spacing.y = 10.0;
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(state.label()).font(ui_font(14.0)).color(ui.visuals().strong_text_color()));
                            ui.label(RichText::new(here.len().to_string()).size(12.0).color(weak));
                        });
                        for t in here {
                            let face = members.iter().find(|m| m.0 == t.rivet).map(|m| Face { pose: String::new(), color: m.1, picture: String::new() });
                            self.card_with(ui, t, w, face);
                        }
                    });
                }
            });
        });
    }

    /// A shared room's memory, to read: pinned lines first, then the newest.
    fn shared_memory(&mut self, ui: &mut egui::Ui, room: &Value) {
        let v = ui.visuals().clone();
        ui.label(RichText::new("Room memory").font(ui_font(17.0)).color(v.strong_text_color()));
        ui.label(RichText::new(format!("Every Rivet in the room reads this before it answers there. {} shares it with you to read.", room["by"].as_str().unwrap_or_default())).size(12.5).color(v.weak_text_color()));
        ui.add_space(10.0);
        let Some(memory) = self.cloud.shared.memory.clone() else {
            ui.label(RichText::new("Reading the memory…").color(v.weak_text_color()));
            return;
        };
        let items: Vec<(String, bool)> = memory["items"].as_array().into_iter().flatten().filter_map(|it| Some((it["text"].as_str()?.to_string(), it["pinned"].as_bool().unwrap_or(false)))).collect();
        if items.is_empty() {
            ui.label(RichText::new("Nothing remembered yet.").color(v.weak_text_color()));
            return;
        }
        let pinned = items.iter().filter(|i| i.1);
        let rest = items.iter().filter(|i| !i.1).rev();
        egui::ScrollArea::vertical().id_salt("shared-memory").auto_shrink([false, false]).show(ui, |ui| {
            for (heading, list) in [("Pinned", pinned.collect::<Vec<_>>()), ("Newest first", rest.collect())] {
                if list.is_empty() {
                    continue;
                }
                ui.add_space(6.0);
                ui.label(RichText::new(heading).size(12.0).strong().color(v.weak_text_color()));
                for (text, _) in list {
                    ui.add(egui::Label::new(RichText::new(text).size(14.0)).wrap());
                }
            }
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

    #[test]
    fn files_go_with_a_message_only_in_a_room_shared_to_talk_in() {
        let mut s = SharedRooms { list: vec![json!({ "share": "trip", "access": "read" }), json!({ "share": "garden", "access": "edit" })], ..Default::default() };
        assert_eq!(s.writable(), None, "nothing open");
        s.open = Some("trip".into());
        assert_eq!(s.writable(), None);
        s.open = Some("garden".into());
        assert_eq!(s.writable().as_deref(), Some("garden"));
        assert_eq!(pending_key("garden"), "share:garden");
    }
}
