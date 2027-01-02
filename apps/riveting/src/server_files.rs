//! The files in a server Rivet's computer, in the Files view: its home folder, a folder at a
//! time, as Burrow Bubble lists it. A file opens in the desktop's app for it or is saved as a copy,
//! and a computer the server lets write can add one to the folder shown. Every request runs on a
//! thread of its own.
//!
//! Looking never wakes a computer: one that's asleep says so, with Wake Computer beside it.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use burrow_bubble_client::Server;
use eframe::egui::{self, RichText};
use rivet_look::theme::r_md;
use serde_json::Value;

use crate::files_view::Picked;
use crate::gui::App;

/// How often a folder that's shown is listed again.
const EVERY: Duration = Duration::from_secs(10);

/// What a Rivet may be shown of its computer's files, from what the server says this device may
/// do: nothing on a server that doesn't offer them, else whether it may write too. A window
/// never offers what the server would refuse.
pub(crate) fn offered(computers: &Value) -> Option<bool> {
    match computers["files"].as_str() {
        Some("write") => Some(true),
        Some("read") => Some(false),
        _ => None,
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Entry {
    pub name: String,
    /// "folder", "file", "link" or "other".
    pub kind: String,
    pub size: u64,
    pub changed: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Listed {
    /// The computer is asleep, with the server's sentence.
    Asleep(String),
    Folder {
        path: String,
        entries: Vec<Entry>,
        more: bool,
        write: bool,
    },
}

/// What the server answered for a folder.
pub(crate) fn listed(v: &Value) -> Listed {
    if v["state"] == "asleep" {
        return Listed::Asleep(v["sentence"].as_str().unwrap_or_default().to_string());
    }
    let entries = v["entries"].as_array().into_iter().flatten().filter_map(|e| Some(Entry { name: e["name"].as_str()?.to_string(), kind: e["kind"].as_str()?.to_string(), size: e["size"].as_u64().unwrap_or(0), changed: e["changed"].as_u64().unwrap_or(0) })).collect();
    Listed::Folder { path: v["path"].as_str().unwrap_or_default().to_string(), entries, more: v["more"] == true, write: v["write"] == true }
}

/// One Rivet's computer in the Files view: the folder shown, and what the server last said.
#[derive(Clone, Default)]
pub(crate) struct Place {
    /// The folder shown, from the home folder. Empty is the home folder.
    pub path: String,
    asked: Option<Instant>,
    asking: bool,
    pub listed: Option<Result<Listed, String>>,
    waking: bool,
}

#[derive(Clone, Default)]
pub(crate) struct ServerFiles {
    pub places: Arc<Mutex<HashMap<String, Place>>>,
    /// The Rivet whose computer Show Files asked for, until the Files view has scrolled to it.
    pub show: Option<String>,
}

/// A path as part of an address.
pub(crate) fn enc(s: &str) -> String {
    s.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-._~".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect()
}

fn joined(folder: &str, name: &str) -> String {
    if folder.is_empty() { name.to_string() } else { format!("{folder}/{name}") }
}

/// The folders from the home folder down to `path`: each one's name and its own path.
pub(crate) fn crumbs(path: &str) -> Vec<(String, String)> {
    let mut out = vec![("Home".to_string(), String::new())];
    let mut so_far = String::new();
    for part in path.split('/').filter(|p| !p.is_empty()) {
        so_far = joined(&so_far, part);
        out.push((part.to_string(), so_far.clone()));
    }
    out
}

fn files_path(rivet: &str) -> String {
    format!("/api/v1/riveting/rivets/{rivet}/files")
}

impl App {
    /// The Rivets whose computers' files the server offers this device, with whether it may
    /// write: none while the Rivets are here, or on a server that doesn't offer them.
    fn server_computers(&self) -> Vec<(String, String)> {
        if !self.settings.on_cloud || offered(&self.cloud.computers).is_none() {
            return Vec::new();
        }
        self.settings.desk.visible().filter(|r| r.computer.on).map(|r| (r.id.clone(), r.name.clone())).collect()
    }

    pub(crate) fn has_server_files(&self) -> bool {
        !self.server_computers().is_empty()
    }

    /// Opens the Files view at a server Rivet's computer.
    pub(crate) fn show_server_files(&mut self, rivet: &str) {
        self.server_files.show = Some(rivet.to_string());
        self.view = crate::gui::View::Files;
        self.details_over = false;
    }

    /// Shows another folder of a Rivet's computer.
    fn go_to(&mut self, rivet: &str, path: &str) {
        if let Ok(mut places) = self.server_files.places.lock() {
            let place = places.entry(rivet.to_string()).or_default();
            *place = Place { path: path.to_string(), ..Place::default() };
        }
    }

    /// Lists each shown folder again when it was last listed a while ago, on a thread.
    fn ask_server_files(&mut self) {
        if self.checking || self.cloud.online != Some(true) {
            return;
        }
        let Some(server) = self.cloud.server.clone() else { return };
        self.ctx.request_repaint_after(EVERY);
        for (id, _) in self.server_computers() {
            let Ok(mut places) = self.server_files.places.lock() else { return };
            let place = places.entry(id.clone()).or_default();
            if place.asking || place.asked.is_some_and(|t| t.elapsed() < EVERY) {
                continue;
            }
            (place.asking, place.asked) = (true, Some(Instant::now()));
            let (server, store, ctx, path) = (server.clone(), self.server_files.places.clone(), self.ctx.clone(), place.path.clone());
            std::thread::spawn(move || {
                let got = server.call("GET", &format!("{}?path={}", files_path(&id), enc(&path)), None).map(|v| listed(&v));
                if let Ok(mut places) = store.lock()
                    && let Some(place) = places.get_mut(&id)
                {
                    place.asking = false;
                    // The person may have moved on to another folder meanwhile.
                    if place.path == path {
                        place.listed = Some(got);
                    } else {
                        place.asked = None;
                    }
                }
                ctx.request_repaint();
            });
        }
    }

    /// Lists a Rivet's folder again now.
    fn list_again(store: &Mutex<HashMap<String, Place>>, rivet: &str) {
        if let Ok(mut places) = store.lock()
            && let Some(place) = places.get_mut(rivet)
        {
            place.asked = None;
        }
    }

    /// Wakes a Rivet's computer at the person's word, as the screen's viewer does.
    fn wake_server_computer(&mut self, rivet: &str) {
        let Some(server) = self.cloud.server.clone() else { return };
        if let Ok(mut places) = self.server_files.places.lock() {
            places.entry(rivet.to_string()).or_default().waking = true;
        }
        let (store, ctx, tx, id) = (self.server_files.places.clone(), self.ctx.clone(), self.picked_tx.clone(), rivet.to_string());
        std::thread::spawn(move || {
            let woke = server.call("POST", &format!("/api/v1/riveting/rivets/{id}/screen/wake"), None);
            if let Ok(mut places) = store.lock()
                && let Some(place) = places.get_mut(&id)
            {
                (place.waking, place.asked) = (false, None);
            }
            if let Err(e) = woke {
                let _ = tx.send(Picked::Saved(Some(e)));
            }
            ctx.request_repaint();
        });
    }

    /// Opens a file in a server Rivet's computer, or asks where to save a copy of it: it's
    /// fetched to a folder under `files_view::scratch` first.
    fn server_file(&mut self, rivet: &str, file: &str, save: bool) {
        let Some(server) = self.cloud.server.clone() else { return };
        if self.checking {
            return;
        }
        let (tx, ctx, rivet, file) = (self.picked_tx.clone(), self.ctx.clone(), rivet.to_string(), file.to_string());
        let to = if in_home(&file) { crate::files_view::scratch().map(|d| d.join("computer").join(format!("server-{rivet}")).join(&file)) } else { Err("That isn't a file in its home folder.".to_string()) };
        std::thread::spawn(move || {
            let name = file.rsplit('/').next().unwrap_or(&file).to_string();
            let to = match to {
                Ok(to) => to,
                Err(e) => {
                    let _ = tx.send(Picked::Saved(Some(format!("{name} couldn't be copied out of the computer. {e}"))));
                    ctx.request_repaint();
                    return;
                }
            };
            let result = match fetch(&server, &rivet, &file, &to) {
                Ok(()) if save => {
                    let _ = tx.send(Picked::Fetched(to));
                    ctx.request_repaint();
                    return;
                }
                Ok(()) => crate::files_view::open(&to).err(),
                Err(e) => Some(format!("{name} couldn't be copied out of the computer. {e}")),
            };
            let _ = tx.send(Picked::Saved(result));
            ctx.request_repaint();
        });
    }

    /// Asks for a file on this desktop and writes it into the folder shown.
    fn add_server_file(&mut self, rivet: &str, folder: &str) {
        if self.cloud.server.is_none() || self.checking {
            return;
        }
        self.chooser.ask(crate::files_view::Pick::ServerFile(rivet.to_string(), folder.to_string()), rivet_xdg::portal::Ask::open("Add a File"));
    }

    /// Writes the file picked for Add a File into the folder shown, on its own thread.
    pub(crate) fn put_server_file(&mut self, rivet: &str, folder: &str, from: PathBuf) {
        let Some(server) = self.cloud.server.clone() else { return };
        let (tx, ctx, store, rivet, folder) = (self.picked_tx.clone(), self.ctx.clone(), self.server_files.places.clone(), rivet.to_string(), folder.to_string());
        std::thread::spawn(move || {
            let name = from.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
            let result = std::fs::read(&from).map_err(|e| e.to_string()).and_then(|bytes| put(&server, &rivet, &joined(&folder, &name), &bytes));
            App::list_again(&store, &rivet);
            let _ = tx.send(Picked::Saved(result.err().map(|e| format!("{name} couldn't be added. {e}"))));
            ctx.request_repaint();
        });
    }

    /// For screenshots: Nova's computer on the server with a few files, and Ada's asleep.
    pub(crate) fn sample_server_files(&mut self) {
        let at = self.now();
        let entry = |name: &str, kind: &str, size: u64, ago: u64| Entry { name: name.into(), kind: kind.into(), size, changed: at - ago };
        let entries = vec![entry("assets", "folder", 0, 7_200), entry("index.html", "file", 4_812, 600), entry("rsvp.js", "file", 1_930, 660), entry("style.css", "file", 2_204, 5_400), entry("guests.csv", "file", 412, 90_000)];
        let write = offered(&self.cloud.computers) == Some(true);
        if let Ok(mut places) = self.server_files.places.lock() {
            places.insert("nova".into(), Place { path: "site".into(), listed: Some(Ok(Listed::Folder { path: "site".into(), entries, more: false, write })), ..Place::default() });
            places.insert("ada".into(), Place { listed: Some(Ok(Listed::Asleep("Ada's computer is asleep. Wake it to see its files.".into()))), ..Place::default() });
        }
    }

    /// The Files view's part for the server's computers: one section for each Rivet with one.
    pub(crate) fn server_files_sections(&mut self, ui: &mut egui::Ui) {
        self.ask_server_files();
        let v = ui.visuals().clone();
        let weak = v.weak_text_color();
        let now = self.now();
        let offline = self.cloud.online != Some(true);
        for (id, name) in self.server_computers() {
            let place = self.server_files.places.lock().ok().and_then(|p| p.get(&id).cloned()).unwrap_or_default();
            let head = ui.label(RichText::new(format!("{name}'s computer")).strong().size(14.0 * rivet_look::fonts::scale()));
            if self.server_files.show.as_deref() == Some(id.as_str()) {
                head.scroll_to_me(Some(egui::Align::TOP));
                self.server_files.show = None;
            }
            ui.add_space(4.0);
            egui::Frame::NONE.fill(v.faint_bg_color).corner_radius(r_md()).inner_margin(egui::Margin::symmetric(10, 6)).show(ui, |ui| {
                ui.set_width(ui.available_width());
                let quiet = |ui: &mut egui::Ui, text: &str| {
                    ui.add_space(4.0);
                    ui.label(RichText::new(text).size(12.5 * rivet_look::fonts::scale()).color(weak));
                    ui.add_space(4.0);
                };
                let (path, entries, more, write) = match &place.listed {
                    None if offline => return quiet(ui, "Its files show here once the server can be reached."),
                    None => return quiet(ui, "Looking at its files…"),
                    Some(Err(e)) => {
                        quiet(ui, &format!("Its files couldn't be listed. {e}"));
                        if !place.path.is_empty() && ui.small_button("Back to Home").clicked() {
                            self.go_to(&id, "");
                        }
                        return;
                    }
                    Some(Ok(Listed::Asleep(sentence))) => {
                        quiet(ui, sentence);
                        if ui.add_enabled(!place.waking && !offline, egui::Button::new(if place.waking { "Waking…" } else { "Wake Computer" })).clicked() && !self.checking {
                            self.wake_server_computer(&id);
                        }
                        ui.add_space(4.0);
                        return;
                    }
                    Some(Ok(Listed::Folder { path, entries, more, write })) => (path.clone(), entries.clone(), *more, *write),
                };
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 4.0;
                    let trail = crumbs(&path);
                    let last = trail.len() - 1;
                    for (n, (label, to)) in trail.into_iter().enumerate() {
                        if n > 0 {
                            ui.label(RichText::new("›").color(weak));
                        }
                        if n == last {
                            ui.label(RichText::new(label).strong());
                        } else if ui.link(label).clicked() {
                            self.go_to(&id, &to);
                        }
                    }
                    if write {
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.add_enabled(!offline, egui::Button::new("Add File…").small()).on_hover_text(format!("Copy a file from this computer into this folder of {name}'s.")).clicked() {
                                self.add_server_file(&id, &path);
                            }
                        });
                    }
                });
                ui.add_space(4.0);
                if entries.is_empty() {
                    return quiet(ui, &if path.is_empty() { format!("No files in {name}'s computer yet.") } else { "This folder is empty.".to_string() });
                }
                let folder_icon = self.icon(ui.ctx(), "folder-symbolic");
                for e in &entries {
                    let full = joined(&path, &e.name);
                    ui.horizontal(|ui| {
                        if e.kind == "file" {
                            let chip = self.sized_chip(ui, Path::new(&e.name), &e.name, Some(e.size), "server");
                            ui.vertical(|ui| {
                                ui.add_space(4.0);
                                ui.label(RichText::new(format!("Changed {}", crate::gui::when(e.changed, now))).size(12.0 * rivet_look::fonts::scale()).color(weak));
                                ui.horizontal(|ui| {
                                    let open = ui.small_button("Open").clicked() || chip.clicked();
                                    let save = ui.small_button("Save As…").clicked();
                                    if open || save {
                                        self.server_file(&id, &full, save);
                                    }
                                });
                            });
                        } else {
                            let text = RichText::new(&e.name).size(13.0 * rivet_look::fonts::scale());
                            let button = match (&folder_icon, e.kind.as_str()) {
                                (Some(icon), "folder") => egui::Button::image_and_text(egui::Image::new(icon).fit_to_exact_size(egui::Vec2::splat(16.0)).tint(v.text_color()), text),
                                _ => egui::Button::new(text),
                            };
                            let opens = e.kind != "other";
                            let hover = if e.kind == "link" { "A link. It opens when it leads somewhere in the home folder." } else { "Open this folder" };
                            let resp = ui.add_enabled(opens, button.min_size(egui::Vec2::new(140.0, 30.0)));
                            if opens && resp.on_hover_text(hover).clicked() {
                                self.go_to(&id, &full);
                            }
                            let what = match e.kind.as_str() {
                                "folder" => "Folder",
                                "link" => "Link",
                                _ => "Not a file or folder",
                            };
                            ui.label(RichText::new(format!("{what} · changed {}", crate::gui::when(e.changed, now))).size(12.0 * rivet_look::fonts::scale()).color(weak));
                        }
                    });
                    ui.add_space(4.0);
                }
                if more {
                    quiet(ui, "This folder holds more than the 2,000 entries shown.");
                }
            });
            ui.add_space(14.0);
        }
    }
}

/// Whether a path the server gives names a file in the computer's home folder, so joining it to
/// a folder here stays in that folder: not absolute, and with no `..` or empty part.
fn in_home(file: &str) -> bool {
    !file.starts_with('/') && !file.split('/').any(|p| p == ".." || p.is_empty())
}

/// Fetches one file from a Rivet's computer to `to`. Err is the server's sentence.
pub(crate) fn fetch(server: &Server, rivet: &str, file: &str, to: &Path) -> Result<(), String> {
    let path = format!("{}/content?path={}", files_path(rivet), enc(file));
    server.download(&path, to).map_err(|e| {
        // A refusal comes as a sentence, which a download to a file doesn't read.
        if e.starts_with("The server answered") { server.call("GET", &path, None).err().unwrap_or(e) } else { e }
    })
}

/// Writes one file into a Rivet's computer. Err is the server's sentence.
pub(crate) fn put(server: &Server, rivet: &str, file: &str, bytes: &[u8]) -> Result<(), String> {
    match server.send("PUT", &format!("{}/content?path={}", files_path(rivet), enc(file)), Some(bytes))? {
        (201, _) => Ok(()),
        (status, answer) => Err(answer["error"].as_str().map(str::to_string).unwrap_or_else(|| format!("The server answered {status}."))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_server_file_path_that_leaves_its_folder_is_refused() {
        for file in ["/etc/passwd", "/", "..", "../notes.md", "plans/../../notes.md", "plans/..", "plans//notes.md", "plans/", ""] {
            assert!(!in_home(file), "{file:?} is refused");
        }
        for file in ["notes.md", "plans/notes.md", ".config/app/settings", "..notes", "a..b/c...md"] {
            assert!(in_home(file), "{file:?} is a file in the home folder");
        }
    }

    #[test]
    fn a_window_offers_only_what_the_server_says_this_device_may_do() {
        assert_eq!(offered(&json!({ "where": "server", "terminal": true, "files": "write" })), Some(true));
        assert_eq!(offered(&json!({ "where": "server", "terminal": false, "files": "read" })), Some(false), "a device paired as a phone reads");
        assert_eq!(offered(&json!({ "where": "server" })), None, "a server from before it offered files");
        assert_eq!(offered(&Value::Null), None, "a server with no computers");
    }

    #[test]
    fn the_servers_answer_is_read_as_a_folder_or_as_asleep() {
        let v = json!({ "state": "listed", "rivet": "Ada", "path": "site", "more": false, "write": true, "entries": [{ "name": "assets", "kind": "folder", "size": 0, "changed": 5 }, { "name": "index.html", "kind": "file", "size": 4812, "changed": 9 }] });
        assert_eq!(listed(&v), Listed::Folder { path: "site".into(), more: false, write: true, entries: vec![Entry { name: "assets".into(), kind: "folder".into(), size: 0, changed: 5 }, Entry { name: "index.html".into(), kind: "file".into(), size: 4812, changed: 9 }] });
        assert_eq!(listed(&json!({ "state": "asleep", "sentence": "Ada's computer is asleep. Wake it to see its files." })), Listed::Asleep("Ada's computer is asleep. Wake it to see its files.".into()));
    }

    #[test]
    fn paths_are_joined_split_and_encoded() {
        assert_eq!(crumbs(""), [("Home".to_string(), String::new())]);
        assert_eq!(crumbs("site/assets"), [("Home".to_string(), String::new()), ("site".to_string(), "site".to_string()), ("assets".to_string(), "site/assets".to_string())]);
        assert_eq!((joined("", "a.txt"), joined("site", "a.txt")), ("a.txt".to_string(), "site/a.txt".to_string()));
        assert_eq!(enc("site/My file & more.txt"), "site%2FMy%20file%20%26%20more.txt");
        assert_eq!(enc("../über"), "..%2F%C3%BCber");
    }
}
