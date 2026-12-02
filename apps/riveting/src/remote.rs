//! The window when the Rivets run on Rivet Cloud: it stops running engines and shows the
//! server's Rivets, drawn the same way. It reads them once into the read cache (the data
//! folder's files, from the server's export), then follows the event stream and applies each
//! line as it comes. Sending, Stop and the token form go to the server. While the server can't
//! be reached the cache is shown, read only.
//!
//! Every request runs on a thread of its own and reports back here, so a frame never waits.

use crate::gui::App;
use crate::settings;
use eframe::egui;
use rivet_cloud_client::{Follow, Heard, Server};
use rivet_team::desk::{Aside, Conv, Desk, Line, LineState};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, Sender, channel};

/// What a request on its own thread brought back.
pub(crate) enum Done {
    /// The Rivets as the server has them, read into the cache, and the event to follow from.
    Synced(Result<(Desk, u64, BTreeSet<String>), String>),
    /// This computer was paired, or pairing failed.
    Paired(Result<Server, String>),
    /// Move My Rivets or Bring Them Back finished.
    Moved(Result<bool, String>),
    Engines(Vec<Value>),
    /// Something to say in the window's note, such as a send that didn't go.
    Note(String),
}

pub(crate) struct Cloud {
    pub server: Option<Server>,
    follow: Option<Follow>,
    /// None while connecting.
    pub online: Option<bool>,
    pub down: Option<String>,
    busy: BTreeSet<String>,
    tx: Sender<Done>,
    rx: Receiver<Done>,
    /// The engines on the server, as it last said.
    pub engines: Vec<Value>,
    /// Each engine's sign-in that is running: what it last asked for.
    pub signing: BTreeMap<String, Value>,
    /// A code being typed for an engine's sign-in.
    pub codes: BTreeMap<String, String>,
    /// Something long under way, such as moving the Rivets, said in Preferences.
    pub working: Option<String>,
    syncing: bool,
    pub(crate) pair: Option<crate::pair_view::PairDraft>,
}

impl Cloud {
    pub fn new(checking: bool) -> Cloud {
        let (tx, rx) = channel();
        Cloud { server: if checking { None } else { Server::saved() }, follow: None, online: None, down: None, busy: BTreeSet::new(), tx, rx, engines: Vec::new(), signing: BTreeMap::new(), codes: BTreeMap::new(), working: None, syncing: false, pair: None }
    }

    /// Runs a request on its own thread; what it returns comes back to [`App::cloud_poll`].
    pub fn run(&self, ctx: &egui::Context, job: impl FnOnce() -> Done + Send + 'static) {
        let (tx, ctx) = (self.tx.clone(), ctx.clone());
        std::thread::spawn(move || {
            let _ = tx.send(job());
            ctx.request_repaint();
        });
    }

    /// Calls the server on a thread, saying only what went wrong.
    pub fn call(&self, ctx: &egui::Context, method: &'static str, path: String, body: Option<Value>) {
        let Some(server) = self.server.clone() else { return };
        self.run(ctx, move || match server.call(method, &path, body) {
            Ok(_) => Done::Engines(Vec::new()),
            Err(e) => Done::Note(e),
        });
    }
}

/// A line from the server's JSON.
fn line_of(v: &Value) -> Line {
    let text = |k: &str| v[k].as_str().unwrap_or_default().to_string();
    let state = match v["state"].as_str() {
        Some("working") => LineState::Working,
        Some("failed") => LineState::Failed,
        Some("note") => LineState::Note,
        _ => LineState::Said,
    };
    Line {
        speaker: text("speaker"),
        text: text("text"),
        reasoning: text("reasoning"),
        secs: v["secs"].as_u64().unwrap_or(0) as u32,
        state,
        at: v["at"].as_u64().unwrap_or(0),
        aside: v["aside"]["conv"].as_str().and_then(|c| c.strip_prefix("side:")).map(|side| Aside { side: side.to_string(), from: v["aside"]["from"].as_u64().unwrap_or(0) as usize }),
        reply: v["reply"].as_u64().map(|r| r as usize),
        reactions: v["reactions"].as_array().map(|a| a.iter().filter_map(|r| r.as_str().map(str::to_string)).collect()).unwrap_or_default(),
        files: v["files"].as_array().map(|a| a.iter().filter_map(|r| r.as_str().map(str::to_string)).collect()).unwrap_or_default(),
        noted: None,
    }
}

/// Writes the server's files into a folder, replacing what was there, and reads the Rivets
/// from it.
fn unpack(files: &Value, into: &Path) -> Result<Desk, String> {
    let fresh = into.with_extension("new");
    let _ = std::fs::remove_dir_all(&fresh);
    for f in files["files"].as_array().ok_or("The server sent no files.")? {
        let path = f["path"].as_str().unwrap_or_default();
        if path.split('/').any(|p| p.is_empty() || p == ".." || p == ".") {
            return Err(format!("The server sent a file this can't keep: {path}"));
        }
        let bytes = f["base64"].as_str().and_then(unbase64).ok_or("The server sent a file this can't read.")?;
        let to = fresh.join(path);
        std::fs::create_dir_all(to.parent().expect("a folder")).map_err(|e| e.to_string())?;
        std::fs::write(&to, bytes).map_err(|e| e.to_string())?;
    }
    std::fs::create_dir_all(&fresh).map_err(|e| e.to_string())?;
    let _ = std::fs::remove_dir_all(into);
    std::fs::rename(&fresh, into).map_err(|e| e.to_string())?;
    let mut desk = Desk::empty();
    rivet_team::store::read_data(&mut desk, Default::default(), into);
    Ok(desk)
}

fn unbase64(text: &str) -> Option<Vec<u8>> {
    let value = |c: u8| match c {
        b'A'..=b'Z' => Some(c - b'A'),
        b'a'..=b'z' => Some(c - b'a' + 26),
        b'0'..=b'9' => Some(c - b'0' + 52),
        b'+' => Some(62),
        b'/' => Some(63),
        _ => None,
    };
    let text = text.trim_end_matches('=').as_bytes();
    let mut out = Vec::with_capacity(text.len() * 3 / 4);
    for chunk in text.chunks(4) {
        let n = chunk.iter().try_fold(0u32, |n, c| Some(n << 6 | value(*c)? as u32))? << (6 * (4 - chunk.len()));
        let bytes = [(n >> 16) as u8, (n >> 8) as u8, n as u8];
        match chunk.len() {
            4 => out.extend_from_slice(&bytes),
            3 => out.extend_from_slice(&bytes[..2]),
            2 => out.push(bytes[0]),
            _ => return None,
        }
    }
    Some(out)
}

fn base64(bytes: &[u8]) -> String {
    const ABC: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len() * 4 / 3 + 4);
    for chunk in bytes.chunks(3) {
        let n = (chunk[0] as u32) << 16 | (*chunk.get(1).unwrap_or(&0) as u32) << 8 | *chunk.get(2).unwrap_or(&0) as u32;
        for i in 0..4 {
            out.push(if i <= chunk.len() { ABC[(n >> (18 - 6 * i) & 63) as usize] as char } else { '=' });
        }
    }
    out
}

/// What Move My Rivets carries: the same files the server takes, from the data folder.
const MOVED: &[&str] = &["rivets.conf", "computers.conf", "chats", "rooms", "sides", "tasks", "seen", "memory", "files", "rivets"];

fn pack(data: &Path) -> Result<Value, String> {
    fn walk(root: &Path, dir: &Path, out: &mut Vec<Value>) -> std::io::Result<()> {
        for entry in std::fs::read_dir(dir)?.flatten() {
            let (path, kind) = (entry.path(), entry.file_type()?);
            let rel = path.strip_prefix(root).expect("under the root").to_string_lossy().into_owned();
            if rel.split('/').any(|p| p.starts_with('.')) {
                continue;
            }
            if kind.is_dir() {
                walk(root, &path, out)?;
            } else if kind.is_file() {
                out.push(json!({ "path": rel, "base64": base64(&std::fs::read(&path)?) }));
            }
        }
        Ok(())
    }
    let mut files = Vec::new();
    for name in MOVED {
        let path = data.join(name);
        if path.is_dir() {
            walk(data, &path, &mut files).map_err(|e| e.to_string())?;
        } else if path.is_file() {
            files.push(json!({ "path": name, "base64": base64(&std::fs::read(&path).map_err(|e| e.to_string())?) }));
        }
    }
    Ok(json!({ "files": files }))
}

/// The folder a moved copy is kept in, beside the original: `riveting.moved-2026-12-02`.
fn aside(data: &Path) -> PathBuf {
    let date = chrono::Local::now().format("%Y-%m-%d-%H%M%S");
    data.with_file_name(format!("riveting.moved-{date}"))
}

/// Reads the Rivets from the server into a folder, with the event to follow from and the
/// conversations a Rivet is answering in.
fn read_server(server: &Server, into: &Path) -> Result<(Desk, u64, BTreeSet<String>), String> {
    // The event to follow from is read first, so nothing that changes during the read is missed.
    let overview = server.call("GET", "/api/v1/riveting", None)?;
    let files = server.call("GET", "/api/v1/riveting/export?light=1", None)?;
    let desk = unpack(&files, into)?;
    let busy = overview["busy"].as_array().into_iter().flatten().filter_map(|c| c.as_str().map(str::to_string)).collect();
    Ok((desk, overview["event"].as_u64().unwrap_or(0), busy))
}

/// Move My Rivets, from the data folder holding `count` Rivets: true once they run on the server.
fn move_up(server: &Server, data: &Path, count: usize) -> Result<bool, String> {
    let moved = server.call("POST", "/api/v1/riveting/import", Some(pack(data)?))?;
    if moved["rivets"].as_u64() != Some(count as u64) {
        return Err(format!("The server has {} of your {count} Rivets, so this computer's copy stays where it is.", moved["rivets"]));
    }
    std::fs::rename(data, aside(data)).map_err(|e| format!("Your Rivets are on the server, but this computer's copy couldn't be set aside: {e}"))?;
    Ok(true)
}

/// Bring Them Back, into the data folder: false once they run here again.
fn bring_down(server: &Server, data: &Path) -> Result<bool, String> {
    let mut here = Desk::empty();
    rivet_team::store::read_data(&mut here, Default::default(), data);
    if !here.rivets.is_empty() {
        return Err("This computer already has Rivets of its own, so the server's stay there. Move these to the server first, or set them aside.".into());
    }
    // Everything comes into a folder of its own first, and takes the data folder's
    // place only once every Rivet is there.
    let coming = data.with_file_name("riveting.coming-back");
    let files = server.call("GET", "/api/v1/riveting/export", None)?;
    let desk = unpack(&files, &coming)?;
    let overview = server.call("GET", "/api/v1/riveting", None)?;
    if overview["rivets"].as_array().map(Vec::len) != Some(desk.rivets.len()) {
        let _ = std::fs::remove_dir_all(&coming);
        return Err("Not every Rivet came back, so they stay on the server. Try again.".into());
    }
    if data.exists() {
        std::fs::rename(data, aside(data)).map_err(|e| e.to_string())?;
    }
    std::fs::rename(&coming, data).map_err(|e| e.to_string())?;
    if let Err(e) = server.call("POST", "/api/v1/riveting/set-aside", None) {
        // The server still runs them, so this computer's copy mustn't run too.
        if std::fs::rename(data, &coming).is_ok() {
            let _ = std::fs::remove_dir_all(&coming);
        }
        return Err(format!("Your Rivets stay on the server: it couldn't set its copy aside. {e}"));
    }
    Ok(false)
}

impl App {
    /// Whether a conversation has a Rivet answering, here or on the server.
    pub(crate) fn busy_in(&self, conv: &Conv) -> bool {
        if self.settings.on_cloud { self.cloud.busy.contains(&conv.key()) } else { self.team.busy_in(conv) }
    }

    pub(crate) fn busy(&self) -> bool {
        if self.settings.on_cloud { !self.cloud.busy.is_empty() } else { self.team.busy() }
    }

    /// Reads the Rivets from the server into the read cache, then follows its events.
    pub(crate) fn cloud_sync(&mut self) {
        if self.checking || self.cloud.syncing || !self.settings.on_cloud {
            return;
        }
        let Some(server) = self.cloud.server.clone() else {
            self.cloud.online = Some(false);
            self.cloud.down = Some("This computer isn't paired with a Rivet Cloud server. Pair it in Preferences, under Rivet Cloud.".into());
            return;
        };
        self.cloud.syncing = true;
        self.cloud.run(&self.ctx, move || Done::Synced(read_server(&server, &settings::cloud_cache())));
        let Some(server) = self.cloud.server.clone() else { return };
        self.cloud.run(&self.ctx, move || Done::Engines(server.call("GET", "/api/v1/riveting/engines", None).ok().and_then(|v| v["engines"].as_array().cloned()).unwrap_or_default()));
    }

    /// What came back from the server since the last frame. Returns false when the Rivets run
    /// here, for the caller to read the engines instead.
    pub(crate) fn cloud_poll(&mut self) {
        while let Ok(done) = self.cloud.rx.try_recv() {
            match done {
                Done::Synced(result) => {
                    self.cloud.syncing = false;
                    match result {
                        Ok((desk, last, busy)) if self.settings.on_cloud => {
                            let (person, files) = (self.settings.desk.person.clone(), self.settings.desk.files.clone());
                            self.settings.desk = Desk { person, files, ..desk };
                            self.cloud.busy = busy;
                            if let Some(server) = &self.cloud.server {
                                let ctx = self.ctx.clone();
                                self.cloud.follow = Some(server.follow(last, Some(std::sync::Arc::new(move || ctx.request_repaint()))));
                            }
                        }
                        Ok(_) => {}
                        Err(e) => {
                            self.cloud.online = Some(false);
                            self.cloud.down = Some(e);
                        }
                    }
                }
                Done::Paired(Ok(server)) => {
                    self.cloud.server = Some(server);
                    self.cloud.pair = None;
                    self.cloud.follow = None;
                    self.cloud_sync();
                }
                Done::Paired(Err(e)) => {
                    if let Some(p) = self.cloud.pair.as_mut() {
                        p.error = Some(e);
                        p.busy = false;
                    }
                }
                Done::Moved(result) => {
                    self.cloud.working = None;
                    match result {
                        Ok(on_cloud) => self.switch(on_cloud),
                        Err(e) => self.note = Some(e),
                    }
                }
                Done::Engines(list) if !list.is_empty() => self.cloud.engines = list,
                Done::Engines(_) => {}
                Done::Note(e) => self.note = Some(e),
            }
        }
        let heard: Vec<Heard> = self.cloud.follow.as_ref().map(|f| f.rx.try_iter().collect()).unwrap_or_default();
        let mut finished = false;
        for h in heard {
            match h {
                Heard::Up => {
                    if self.cloud.online == Some(false) {
                        // Back after a drop: read everything again rather than trust the gap.
                        self.cloud.follow = None;
                        self.cloud.online = Some(true);
                        self.cloud.down = None;
                        self.cloud_sync();
                        return;
                    }
                    self.cloud.online = Some(true);
                    self.cloud.down = None;
                }
                Heard::Down(why) => {
                    self.cloud.online = Some(false);
                    self.cloud.down = Some(why);
                    self.cloud.busy.clear();
                }
                Heard::Event(e) => finished |= self.cloud_event(&e),
            }
        }
        if finished {
            self.save();
        }
    }

    /// One event from the server. Returns whether a line was finished, for the cache.
    fn cloud_event(&mut self, e: &Value) -> bool {
        let conv = e["conv"].as_str().and_then(Conv::parse);
        match (e["type"].as_str().unwrap_or_default(), conv) {
            ("line", Some(conv)) => {
                let line = line_of(&e["line"]);
                let i = e["index"].as_u64().unwrap_or(0) as usize;
                let known = match &conv {
                    Conv::Chat(id) => self.settings.desk.rivet(id).is_some(),
                    Conv::Room(id) => self.settings.desk.room(id).is_some(),
                    Conv::Side(id) => self.settings.desk.side(id).is_some(),
                };
                let len = self.settings.desk.lines(&conv).len();
                if !known || i > len {
                    self.resync();
                    return false;
                }
                let done = line.state != LineState::Working;
                if i == len {
                    self.settings.desk.push(&conv, line);
                } else if let Some(l) = self.settings.desk.lines_mut(&conv).and_then(|l| l.get_mut(i)) {
                    *l = line;
                }
                done
            }
            ("count", Some(conv)) => {
                let n = e["count"].as_u64().unwrap_or(0) as usize;
                if let Some(l) = self.settings.desk.lines_mut(&conv) {
                    l.truncate(n);
                }
                true
            }
            ("busy", Some(conv)) => self.cloud.busy.insert(conv.key()) && false,
            ("idle", Some(conv)) => self.cloud.busy.remove(&conv.key()) && false,
            ("ask", _) => {
                let ask = rivet_engine::TokenAsk { id: e["id"].as_str().unwrap_or_default().into(), engine: e["engine"].as_str().unwrap_or_default().into(), sentence: e["sentence"].as_str().unwrap_or_default().into() };
                self.ask_token(e["rivet"].as_str().unwrap_or_default().to_string(), ask);
                false
            }
            ("missing", _) => {
                self.note = Some(e["sentence"].as_str().unwrap_or_default().to_string());
                false
            }
            ("refused", _) => {
                self.note = Some(format!("{} asked to run {}. Rivets can't run commands on the server yet, so it didn't run.", e["name"].as_str().unwrap_or_default(), e["detail"].as_str().unwrap_or_default()));
                false
            }
            ("engine", _) => {
                if let Some(row) = self.cloud.engines.iter_mut().find(|r| r["id"] == e["engine"]) {
                    for (k, v) in e.as_object().into_iter().flatten().filter(|(k, _)| *k != "type" && *k != "engine") {
                        row[k] = v.clone();
                    }
                }
                if e.get("error").is_some() {
                    self.note = Some(format!("{} couldn't be installed on the server. Its log has the details.", e["engine"].as_str().unwrap_or_default()));
                }
                false
            }
            ("sign-in", _) => {
                let engine = e["engine"].as_str().unwrap_or_default().to_string();
                match e["state"].as_str() {
                    Some("waiting") | Some("starting") => {
                        self.cloud.signing.insert(engine, e.clone());
                    }
                    Some("done") => {
                        self.cloud.signing.remove(&engine);
                        if let Some(row) = self.cloud.engines.iter_mut().find(|r| r["id"] == engine.as_str()) {
                            row["signed_in"] = json!(true);
                        }
                    }
                    _ => {
                        self.cloud.signing.remove(&engine);
                        self.note = Some(format!("Signing in to {engine} didn't finish. {}", e["text"].as_str().unwrap_or_default().lines().last().unwrap_or_default()));
                    }
                }
                false
            }
            ("rivets" | "rooms" | "reload", _) => {
                self.resync();
                false
            }
            _ => false,
        }
    }

    fn resync(&mut self) {
        self.cloud.follow = None;
        self.cloud_sync();
    }

    /// Sends a message to the server. Attachments stay on this computer for now.
    pub(crate) fn cloud_send(&mut self, conv: &Conv, text: String, files: bool) -> bool {
        if files {
            self.note = Some("Attachments don't go to Rivet Cloud yet. Send the message without them.".into());
            return false;
        }
        if self.cloud.online != Some(true) {
            self.note = Some("Rivet Cloud isn't reachable, so the message wasn't sent.".into());
            return false;
        }
        self.cloud.busy.insert(conv.key());
        self.cloud.call(&self.ctx, "POST", format!("/api/v1/riveting/chats/{}/messages", conv.key()), Some(json!({ "text": text })));
        true
    }

    pub(crate) fn cloud_stop(&mut self, conv: &Conv) {
        self.cloud.call(&self.ctx, "POST", format!("/api/v1/riveting/chats/{}/stop", conv.key()), None);
    }

    /// The token form's answer, for a Rivet on the server; empty closes the ask.
    pub(crate) fn cloud_token(&mut self, rivet: &str, value: String) {
        self.cloud.call(&self.ctx, "POST", format!("/api/v1/riveting/rivets/{rivet}/token"), Some(json!({ "token": value })));
    }

    /// Shows the Rivets from here or from the server, and saves the choice.
    pub(crate) fn switch(&mut self, on_cloud: bool) {
        self.cloud.follow = None;
        self.cloud.busy.clear();
        self.cloud.online = None;
        self.settings.on_cloud = on_cloud;
        let mut desk = Desk::empty();
        self.settings.migrated = rivet_team::store::read_data(&mut desk, Default::default(), &self.settings.data_folder());
        self.settings.desk = desk;
        self.memories = rivet_team::memory::Memories::at(self.settings.data_folder().join("memory"));
        self.shown.clear();
        self.open = None;
        self.save();
        self.cloud_sync();
    }

    /// Move My Rivets: sends every Rivet, chat, room, card and memory to the server, checks the
    /// server has as many Rivets, then keeps this computer's copy aside and shows the server's.
    pub(crate) fn move_to_cloud(&mut self) {
        let Some(server) = self.cloud.server.clone() else { return };
        if self.team.busy() {
            self.note = Some("Your Rivets are still answering. Stop them or let them finish, then move them.".into());
            return;
        }
        let data = settings::data_dir();
        let count = self.settings.desk.rivets.len();
        self.cloud.working = Some("Moving your Rivets to Rivet Cloud…".into());
        self.cloud.run(&self.ctx, move || Done::Moved(move_up(&server, &data, count)));
    }

    /// Bring Them Back: copies everything from the server into this computer's data folder,
    /// then the server keeps its copy aside, and the Rivets run here again.
    pub(crate) fn bring_back(&mut self) {
        let Some(server) = self.cloud.server.clone() else { return };
        self.cloud.working = Some("Bringing your Rivets back…".into());
        self.cloud.run(&self.ctx, move || Done::Moved(bring_down(&server, &settings::data_dir())));
    }

    /// A sample server for screenshot runs, as RIVET_RIVETING_CLOUD picks.
    pub(crate) fn sample_cloud(&mut self, scene: &str) {
        let Ok(mut server) = Server::with_token("https://cloud.example.com", "") else { return };
        server.device_name = "Laptop".into();
        self.cloud.server = Some(server);
        self.settings.on_cloud = matches!(scene, "server" | "offline");
        self.cloud.online = Some(scene != "offline");
        if scene == "offline" {
            self.cloud.down = Some("The server can't be reached.".into());
        }
        if scene == "pair" {
            self.cloud.server = None;
            self.cloud.pair = Some(crate::pair_view::PairDraft { address: "https://cloud.example.com".into(), code: "482913".into(), name: "Laptop".into(), ..crate::pair_view::PairDraft::new("") });
        }
        let engine = |id: &str, name: &str, installed: bool, signed_in: bool| json!({ "id": id, "name": name, "installed": installed, "signed_in": signed_in, "installing": false, "signing_in": false });
        self.cloud.engines = vec![engine("claude", "Claude", true, true), engine("codex", "Codex", true, false), engine("grok", "Grok", false, false)];
        self.cloud.signing.insert("codex".into(), json!({ "state": "waiting", "url": "https://auth.openai.com/codex/device", "code": "EE6S-JNXQP", "needs_code": false }));
    }

    /// The line above the composer while the Rivets run on the server. Returns whether the
    /// composer is off because the server can't be reached.
    pub(crate) fn cloud_status(&mut self, ui: &mut egui::Ui) -> bool {
        if !self.settings.on_cloud {
            return false;
        }
        let weak = ui.visuals().weak_text_color();
        let (text, off) = match self.cloud.online {
            Some(true) => return false,
            None => ("Connecting to Rivet Cloud…".to_string(), true),
            Some(false) => (format!("Rivet Cloud can't be reached, so this shows your Rivets as you last saw them.{}", self.cloud.down.as_ref().filter(|d| d.contains("Pair")).map(|d| format!(" {d}")).unwrap_or_default()), true),
        };
        ui.add(egui::Label::new(egui::RichText::new(text).size(12.5).color(weak)).wrap());
        off
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folder(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("riveting-remote-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn what_moves_comes_back_the_same() {
        let dir = folder("pack");
        let data = dir.join("riveting");
        let desk = Desk::sample();
        rivet_team::store::write_data(&desk, &data).unwrap();
        std::fs::create_dir_all(data.join("memory")).unwrap();
        std::fs::write(data.join("memory/note.md"), "Sam likes Lilia.\n").unwrap();
        std::fs::write(data.join("stray"), "not Riveting's").unwrap();
        let packed = pack(&data).unwrap();
        assert!(packed["files"].as_array().unwrap().iter().all(|f| f["path"] != "stray"), "only Riveting's own files move");
        let back = unpack(&packed, &dir.join("back")).unwrap();
        assert_eq!(back.rivets.len(), desk.rivets.len());
        assert_eq!(back.rooms.len(), desk.rooms.len());
        assert_eq!(std::fs::read_to_string(dir.join("back/memory/note.md")).unwrap(), "Sam likes Lilia.\n");
        let bad = json!({ "files": [{ "path": "../escape", "base64": "" }] });
        assert!(unpack(&bad, &dir.join("bad")).is_err(), "a path out of the folder is refused");
        assert!(!dir.join("escape").exists());
        for bytes in [&b""[..], b"a", b"ab", b"abc", b"abcd", &[0, 255, 128, 7, 9]] {
            assert_eq!(unbase64(&base64(bytes)).as_deref(), Some(bytes));
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Against a running server: RIVET_CLOUD_E2E_URL and RIVET_CLOUD_E2E_TOKEN, for an
    /// instance with no Rivets yet. Moves the sample Rivets up, reads them as the window does,
    /// and brings them back.
    #[test]
    #[ignore]
    fn rivets_move_to_a_live_server_and_back() {
        let url = std::env::var("RIVET_CLOUD_E2E_URL").unwrap();
        let server = Server::with_token(&url, &std::env::var("RIVET_CLOUD_E2E_TOKEN").unwrap()).unwrap();
        let dir = folder("live");
        let data = dir.join("riveting");
        let desk = Desk::sample();
        rivet_team::store::write_data(&desk, &data).unwrap();
        assert_eq!(move_up(&server, &data, desk.rivets.len()), Ok(true));
        assert!(!data.exists(), "this computer's copy is set aside");
        let kept: Vec<_> = std::fs::read_dir(&dir).unwrap().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect();
        assert!(kept.iter().any(|n| n.starts_with("riveting.moved-")), "{kept:?}");
        assert!(move_up(&server, &kept.iter().map(|n| dir.join(n)).next().unwrap(), desk.rivets.len()).is_err(), "a second move is refused");

        let (cached, last, _) = read_server(&server, &dir.join("cache")).unwrap();
        assert_eq!(cached.rivets.len(), desk.rivets.len());
        assert!(last > 0);
        assert!(!dir.join("cache/files").exists(), "the read cache leaves attachments on the server");

        let follow = server.follow(last, None);
        let conv = Conv::Chat(desk.rivets[0].id.clone());
        server.call("POST", &format!("/api/v1/riveting/chats/{}/messages", conv.key()), Some(json!({ "text": "Hello from the test" }))).unwrap();
        let mut said = None;
        let until = std::time::Instant::now() + std::time::Duration::from_secs(30);
        while said.is_none() && std::time::Instant::now() < until {
            if let Ok(Heard::Event(e)) = follow.rx.recv_timeout(std::time::Duration::from_secs(1))
                && e["type"] == "line"
                && e["conv"] == conv.key().as_str()
            {
                said = Some(line_of(&e["line"]));
            }
        }
        assert_eq!(said.map(|l| l.text), Some("Hello from the test".to_string()));
        drop(follow);

        assert_eq!(bring_down(&server, &data), Ok(false));
        let mut here = Desk::empty();
        rivet_team::store::read_data(&mut here, Default::default(), &data);
        assert_eq!(here.rivets.len(), desk.rivets.len());
        assert_eq!(server.call("GET", "/api/v1/riveting", None).unwrap()["rivets"].as_array().map(Vec::len), Some(0), "the server set its copy aside");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
