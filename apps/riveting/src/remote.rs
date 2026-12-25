//! The window when the Rivets run on Burrow Bubble: it stops running engines and shows the
//! server's Rivets, drawn the same way. It reads them once into the read cache (the data
//! folder's files, from the server's export), then follows the event stream and applies each
//! line as it comes. Sending, Stop and the token form go to the server. Attachments go up with
//! the message they're in, and one sent from elsewhere is downloaded into the cache when its
//! chat shows it. While the server can't be reached the cache is shown, read only.
//!
//! Every request runs on a thread of its own and reports back here, so a frame never waits.

use crate::gui::App;
use crate::settings;
use burrow_bubble_client::{Follow, Heard, Server};
use eframe::egui;
use rivet_team::desk::{Aside, Conv, Desk, Layout, Line, LineState, Rivet, Room};
use rivet_team::memory::Whose;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::{Duration, Instant};

/// A read of the server: its Rivets, the event to follow from, the conversations a Rivet is
/// answering in, and its overview.
type Read = (Desk, u64, BTreeSet<String>, Value);

/// What a request on its own thread brought back.
pub(crate) enum Done {
    /// The Rivets as the server has them, read into the cache, and the event to follow from.
    Synced(Result<Box<Read>, String>),
    /// The server's overview, read again for what it says about the Rivets' computers.
    Computers(Result<Value, String>),
    /// This computer was paired, or pairing failed.
    /// Move My Rivets or Bring Them Back finished.
    Moved(Result<bool, String>),
    /// The providers on the server, or a call that said nothing worth keeping.
    Engines(Vec<Value>),
    /// While the Rivets run here: the providers on the server and the event to follow from.
    Providers(Result<(Vec<Value>, u64), String>),
    /// Something to say in the window's note, such as a send that didn't go.
    Note(String),
    /// A message that didn't go, by its conversation's key, given back to the composer with why.
    Unsent { key: String, text: String, files: Vec<PathBuf>, why: String },
    /// An attachment finished downloading into the cache, or couldn't be.
    Fetched,
    /// Changes made in the window were sent to the server, or one of them failed.
    Pushed(Result<(), String>),
    /// The server's integrations and its library, as `/api/v1/integrations` gives them.
    Integrations(Result<Value, String>),
    /// The rooms shared with this person.
    SharedRooms(Result<Vec<Value>, String>),
    /// A shared room's lines, by its share.
    SharedLines(String, Result<Value, String>),
    /// A message sent in a shared room, by its share, with its text to give back if it didn't go.
    SharedSent(String, String, Vec<PathBuf>, Result<(), String>),
    /// A shared room's board or memory (`what`), by its share.
    SharedExtra(String, &'static str, Result<Value, String>),
    /// A card added to a shared room's board, by its share, or why it wasn't.
    SharedCard(String, Result<(), String>),
    /// The server's routines, webhooks and suggested routines.
    Routines(Result<Value, String>),
    /// A routine was saved on the server, or why not.
    RoutineSaved(Result<Value, String>),
    /// A webhook was saved or given a new address; a new one's secret comes once.
    HookSaved(Result<Value, String>),
    /// The person's apps that can start a routine with an app event, for the routine editor.
    EventApps(Result<Vec<rivet_integrations::Integration>, String>),
    /// An app's kinds of event, by its slug.
    EventKinds(String, Result<Vec<crate::app_events::Kind>, String>),
    /// A card was added, changed or deleted on the server, or wasn't.
    Card(crate::cloud_board::CardDone),
}

/// What the window can change about the server's Rivets, as the server last had it: each
/// Rivet's and room's settings, by id, and each memory's text, by whose it is. The window's
/// changes are found against it and sent; while the server can't be reached they are undone.
#[derive(Clone, Default)]
pub(crate) struct Base {
    rivets: BTreeMap<String, Value>,
    rooms: BTreeMap<String, Value>,
    memory: BTreeMap<String, String>,
    /// The sidebar's pinned Rivets and sections.
    layout: Layout,
    /// The Rivets and rooms themselves, to put back.
    whole: (Vec<Rivet>, Vec<Room>),
}

/// Rooms' lines change as Rivets answer, so only the settings, the layout and memories count.
impl PartialEq for Base {
    fn eq(&self, other: &Base) -> bool {
        (&self.rivets, &self.rooms, &self.memory, &self.layout) == (&other.rivets, &other.rooms, &other.memory, &other.layout)
    }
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
    /// The providers on the server, as it last said.
    pub engines: Vec<Value>,
    /// Each provider's sign-in that is running: what it last asked for.
    pub signing: BTreeMap<String, Value>,
    /// A code being typed for a provider's sign-in.
    pub codes: BTreeMap<String, String>,
    /// Something long under way, such as moving the Rivets, said in Preferences.
    pub working: Option<String>,
    syncing: bool,
    /// The server's Rivets as last read, and when the window's differed from them.
    base: Option<Base>,
    changed_at: Option<Instant>,
    checked_at: Option<Instant>,
    pushing: bool,
    /// A read from the server waits for the window's changes to go first.
    want_sync: bool,
    /// Attachments asked for from the server since the last read, by where they go in the cache.
    pub(crate) fetching: BTreeSet<PathBuf>,
    /// Change Address…, for a server that moved.
    /// The Burrow Bubble page of Preferences.
    pub(crate) page: burrow_bubble_client::ui::page::Page,
    /// The server's integrations as last read, and whether a read is under way.
    pub integrations: Option<Value>,
    pub reading_integrations: bool,
    /// Rooms other people share with this person.
    pub shared: crate::shared_view::SharedRooms,
    /// What the server says about computers for Rivets (where they run and their limits): null
    /// when its owner set none up.
    pub computers: Value,
    /// Each Rivet's computer as the server last said, by the Rivet's id: whether it runs, where,
    /// why its last start failed and the tools it listed.
    pub rivet_computers: BTreeMap<String, Value>,
    /// When that was last read, and whether a read is under way.
    computers_read: Option<Instant>,
    reading_computers: bool,
    /// What the server says this computer may do to cards on the board.
    pub(crate) cards: crate::cloud_board::May,
}

impl Cloud {
    pub fn new(checking: bool) -> Cloud {
        let (tx, rx) = channel();
        // This desktop's colors, for the web app's "Follow your desktop" (only while paired).
        if !checking {
            burrow_bubble_client::desktop::keep_sending();
        }
        Cloud {
            server: if checking { None } else { Server::saved() },
            page: if checking { burrow_bubble_client::ui::page::Page::sample("none") } else { burrow_bubble_client::ui::page::Page::new() },
            follow: None,
            online: None,
            down: None,
            busy: BTreeSet::new(),
            tx,
            rx,
            engines: Vec::new(),
            signing: BTreeMap::new(),
            codes: BTreeMap::new(),
            working: None,
            computers: Value::Null,
            rivet_computers: BTreeMap::new(),
            computers_read: None,
            reading_computers: false,
            cards: Default::default(),
            syncing: false,
            base: None,
            changed_at: None,
            checked_at: None,
            pushing: false,
            want_sync: false,
            fetching: BTreeSet::new(),
            integrations: None,
            reading_integrations: false,
            shared: Default::default(),
        }
    }

    /// Reads the server's integrations.
    pub fn read_integrations(&mut self, ctx: &egui::Context) {
        let Some(server) = self.server.clone() else { return };
        self.reading_integrations = true;
        self.run(ctx, move || Done::Integrations(server.call("GET", "/api/v1/integrations", None)));
    }

    /// Moves one of this computer's integrations to the server, with its key when the person
    /// chose to send it, then reads the server's integrations again.
    pub fn move_integration(&mut self, ctx: &egui::Context, record: Value, send_key: bool) {
        use rivet_integrations::secrets::Secrets;
        let Some(server) = self.server.clone() else { return };
        self.reading_integrations = true;
        let id = record["id"].as_str().unwrap_or_default().to_string();
        self.run(ctx, move || {
            let key = if send_key { rivet_integrations::secrets::Keyring.get(&id) } else { None };
            if send_key && key.is_none() {
                return Done::Integrations(server.call("GET", "/api/v1/integrations", None).map(|mut v| {
                    v["note"] = json!("This computer's keyring has no key for it. Add its key in Integrations first.");
                    v
                }));
            }
            let sent = server.call("POST", "/api/v1/integrations/import", Some(json!({ "integrations": [record] })));
            let keyed = match (sent, key) {
                (Ok(_), Some(key)) => server.call("PUT", &format!("/api/v1/integrations/{id}/secret"), Some(json!({ "key": key }))).map(|_| ()),
                (sent, _) => sent.map(|_| ()),
            };
            match (keyed, server.call("GET", "/api/v1/integrations", None)) {
                (Err(e), _) | (Ok(()), Err(e)) => Done::Integrations(Err(e)),
                (Ok(()), listing) => Done::Integrations(listing),
            }
        });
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
        noted: v["noted"].as_object().map(|n| rivet_team::desk::Noted { whose: n["whose"].as_str().unwrap_or_default().into(), text: n["text"].as_str().unwrap_or_default().into(), undone: n["undone"] == true }),
        run: v["run"].as_str().map(str::to_string),
        change: v["change"].as_str().map(str::to_string),
        heard: None,
    }
}

/// What the window can change about these Rivets, for [`Base`].
#[cfg(test)]
fn base_of(desk: &Desk, memories: &rivet_team::memory::Memories) -> Base {
    base_with(desk, memories, false)
}

/// The same, with each Rivet's computer when the server has computers for Rivets.
fn base_with(desk: &Desk, memories: &rivet_team::memory::Memories, computers: bool) -> Base {
    let rivets = desk.rivets.iter().map(|r| (r.id.clone(), rivet_json(r, computers))).collect();
    let rooms = desk.rooms.iter().map(|r| (r.id.clone(), json!({ "name": r.name, "members": r.members, "lead": r.lead }))).collect();
    let whose = desk.rivets.iter().map(|r| Whose::Rivet(r.id.clone())).chain(desk.rooms.iter().map(|r| Whose::Room(r.id.clone()))).chain([Whose::Shared]);
    let memory = whose.filter_map(|w| std::fs::read_to_string(memories.path(&w)).ok().map(|t| (w.key(), t))).collect();
    Base { rivets, rooms, memory, layout: desk.layout.clone(), whole: (desk.rivets.clone(), desk.rooms.clone()) }
}

/// A Rivet's settings as the server takes them.
fn rivet_json(r: &Rivet, computers: bool) -> Value {
    let [a, b, c] = r.face.color;
    let mut v =
        json!({ "name": r.name, "title": r.title, "soul": r.soul, "model": r.model, "replies": r.replies.name(), "archived": r.archived, "face": { "pose": r.face.pose, "color": format!("#{a:02x}{b:02x}{c:02x}"), "picture": r.face.picture }, "may": { "own": r.may.own, "others": r.may.others } });
    // A server with no computers refuses a change to one, so it's sent only to one that has them.
    if computers {
        v["computer"] = json!({ "on": r.computer.on, "memory_mb": r.computer.memory_mb, "cpus": r.computer.cpus, "network": r.computer.network, "blocked": r.computer.blocked });
    }
    v
}

/// What an overview says about computers: the server's own line, and each Rivet's by its id.
fn computers_of(overview: &Value) -> (Value, BTreeMap<String, Value>) {
    let rivets = overview["rivets"].as_array().into_iter().flatten().filter_map(|r| Some((r["id"].as_str()?.to_string(), r["computer"].clone()))).filter(|(_, c)| !c.is_null()).collect();
    (overview["computers"].clone(), rivets)
}

/// The requests that make the server's Rivets, rooms and memories what the window has:
/// Rivets first, since rooms name them, and memories last.
fn changes(base: &Base, now: &Base) -> Vec<(&'static str, String, Option<Value>)> {
    let mut calls = Vec::new();
    for (id, r) in &now.rivets {
        match base.rivets.get(id) {
            None => {
                calls.push(("POST", "/api/v1/riveting/rivets".to_string(), Some(json!({ "name": r["name"], "title": r["title"], "soul": r["soul"], "model": r["model"] }))));
                calls.push(("PATCH", format!("/api/v1/riveting/rivets/{id}"), Some(r.clone())));
            }
            Some(old) if old != r => calls.push(("PATCH", format!("/api/v1/riveting/rivets/{id}"), Some(r.clone()))),
            Some(_) => {}
        }
    }
    for (id, r) in &now.rooms {
        match base.rooms.get(id) {
            None => calls.push(("POST", "/api/v1/riveting/rooms".to_string(), Some(r.clone()))),
            Some(old) if old != r => calls.push(("PATCH", format!("/api/v1/riveting/rooms/{id}"), Some(r.clone()))),
            Some(_) => {}
        }
    }
    calls.extend(base.rooms.keys().filter(|id| !now.rooms.contains_key(*id)).map(|id| ("DELETE", format!("/api/v1/riveting/rooms/{id}"), None)));
    calls.extend(base.rivets.keys().filter(|id| !now.rivets.contains_key(*id)).map(|id| ("DELETE", format!("/api/v1/riveting/rivets/{id}"), None)));
    if now.layout != base.layout {
        calls.push(("PUT", "/api/v1/riveting/layout".to_string(), Some(now.layout.json())));
    }
    for (key, text) in &now.memory {
        if base.memory.get(key) != Some(text) {
            calls.push(("PUT", format!("/api/v1/riveting/memory/{key}"), Some(json!({ "text": text }))));
        }
    }
    let gone = |key: &str| match Whose::parse(key) {
        Some(Whose::Rivet(id)) => !now.rivets.contains_key(&id),
        Some(Whose::Room(id)) => !now.rooms.contains_key(&id),
        Some(Whose::Shared) => false,
        None => true,
    };
    calls.extend(base.memory.keys().filter(|k| !now.memory.contains_key(*k) && !gone(k)).map(|k| ("PUT", format!("/api/v1/riveting/memory/{k}"), Some(json!({ "text": "" })))));
    calls
}

/// A name for a request's path or query: letters, digits and a few marks as they are, the rest
/// percent-encoded.
pub(crate) fn encoded(name: &str) -> String {
    name.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-._~".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect()
}

/// Writes the server's files into a folder, replacing what was there but the attachments
/// already downloaded, and reads the Rivets from it.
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
    if into.join("files").is_dir() && !fresh.join("files").exists() {
        let _ = std::fs::rename(into.join("files"), fresh.join("files"));
    }
    let _ = std::fs::remove_dir_all(into);
    std::fs::rename(&fresh, into).map_err(|e| e.to_string())?;
    let mut desk = Desk::empty();
    rivet_team::store::read_data(&mut desk, Default::default(), into);
    Ok(desk)
}

pub(crate) fn unbase64(text: &str) -> Option<Vec<u8>> {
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
const MOVED: &[&str] = &["rivets.conf", "computers.conf", "chats", "rooms", "sides", "tasks", "seen", "layout", "memory", "files", "rivets", "offers", "changes", "faces"];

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
fn read_server(server: &Server, into: &Path) -> Result<Read, String> {
    // The event to follow from is read first, so nothing that changes during the read is missed.
    let overview = server.call("GET", "/api/v1/riveting", None)?;
    let files = server.call("GET", "/api/v1/riveting/export?light=1", None)?;
    let desk = unpack(&files, into)?;
    let busy = overview["busy"].as_array().into_iter().flatten().filter_map(|c| c.as_str().map(str::to_string)).collect();
    Ok((desk, overview["event"].as_u64().unwrap_or(0), busy, overview))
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
        if self.checking || self.cloud.syncing {
            return;
        }
        if !self.settings.on_cloud {
            self.watch_providers();
            return;
        }
        let Some(server) = self.cloud.server.clone() else {
            self.cloud.online = Some(false);
            self.cloud.down = Some("This computer isn't paired with a Burrow Bubble server. Pair it in Preferences, under Burrow Bubble.".into());
            return;
        };
        self.cloud.syncing = true;
        self.cloud.fetching.clear();
        self.cloud.run(&self.ctx, move || Done::Synced(read_server(&server, &settings::cloud_cache()).map(Box::new)));
        let Some(server) = self.cloud.server.clone() else { return };
        self.cloud.run(&self.ctx, move || Done::Engines(server.call("GET", "/api/v1/riveting/engines", None).ok().and_then(|v| v["engines"].as_array().cloned()).unwrap_or_default()));
    }

    /// While the Rivets run here, a paired computer still follows the server for its providers,
    /// so they can be installed and signed in to before the Rivets move.
    fn watch_providers(&mut self) {
        let Some(server) = self.cloud.server.clone() else { return };
        if self.cloud.follow.is_some() {
            return;
        }
        self.cloud.syncing = true;
        self.cloud.run(&self.ctx, move || Done::Providers(server.call("GET", "/api/v1/riveting", None).map(|v| (v["engines"].as_array().cloned().unwrap_or_default(), v["event"].as_u64().unwrap_or(0)))));
    }

    /// Preferences paired this computer, took the server's new address or forgot the server.
    pub(crate) fn server_changed(&mut self) {
        match (self.cloud.server.is_some(), Server::saved()) {
            (_, None) => self.server_forgotten(),
            (true, Some(_)) => self.server_moved(),
            (false, Some(server)) => {
                self.cloud.server = Some(server);
                self.cloud.follow = None;
                self.cloud_sync();
            }
        }
    }

    /// The server moved and this computer took its new address: follows it there.
    pub(crate) fn server_moved(&mut self) {
        self.cloud.server = Server::saved();
        self.close_shared();
        self.cloud.shared = Default::default();
        self.cloud.follow = None;
        self.cloud.online = None;
        self.cloud.down = None;
        self.cloud_sync();
    }

    /// Forget This Server, done in Preferences: stops following it and drops what it said. With
    /// the Rivets on the server, the window goes back to this computer's own.
    pub(crate) fn server_forgotten(&mut self) {
        self.cloud.server = None;
        self.close_shared();
        self.cloud.shared = Default::default();
        self.cloud.follow = None;
        self.cloud.online = None;
        self.cloud.engines.clear();
        self.cloud.signing.clear();
        if self.settings.on_cloud {
            self.switch(false);
        }
    }

    /// What came back from the server since the last frame.
    pub(crate) fn cloud_poll(&mut self) {
        self.shared_poll();
        while let Ok(done) = self.cloud.rx.try_recv() {
            match done {
                Done::Synced(result) => {
                    self.cloud.syncing = false;
                    match result.map(|b| *b) {
                        Ok(_) if self.cloud.base.as_ref().is_some_and(|b| *b != self.base_now()) => {
                            // Changed in the window while this was read: those go first.
                            self.cloud.want_sync = true;
                        }
                        Ok((desk, last, busy, overview)) if self.settings.on_cloud => {
                            let (person, files) = (self.settings.desk.person.clone(), self.settings.desk.files.clone());
                            self.settings.desk = Desk { person, files, ..desk };
                            self.cloud.busy = busy;
                            (self.cloud.computers, self.cloud.rivet_computers) = computers_of(&overview);
                            self.cloud.cards = crate::cloud_board::May::of(&overview);
                            self.send_zone(&overview);
                            self.cloud.computers_read = Some(Instant::now());
                            self.cloud.base = Some(self.base_now());
                            if let Some(server) = &self.cloud.server {
                                let ctx = self.ctx.clone();
                                self.cloud.follow = Some(server.follow(last, Some(std::sync::Arc::new(move || ctx.request_repaint()))));
                            }
                            self.read_routines();
                        }
                        // Moved or brought back while this was read: read what now applies.
                        Ok(_) => self.cloud_sync(),
                        Err(e) => {
                            self.cloud.online = Some(false);
                            self.cloud.down = Some(e);
                        }
                    }
                }
                d @ (Done::SharedRooms(_) | Done::SharedLines(..) | Done::SharedSent(..) | Done::SharedExtra(..) | Done::SharedCard(..)) => self.shared_done(d),
                d @ (Done::Routines(_) | Done::RoutineSaved(_) | Done::HookSaved(_) | Done::EventApps(_) | Done::EventKinds(..)) => self.routines_done(d),
                Done::Card(done) => self.card_done(done),
                Done::Integrations(result) => {
                    self.cloud.reading_integrations = false;
                    match result {
                        Ok(v) => self.cloud.integrations = Some(v),
                        Err(e) => self.cloud.integrations = Some(json!({ "error": e })),
                    }
                }
                Done::Computers(result) => {
                    self.cloud.reading_computers = false;
                    self.cloud.computers_read = Some(Instant::now());
                    // Whether a computer runs is all that's taken: its settings come with the Rivets.
                    if let (Ok(overview), true) = (result, self.settings.on_cloud) {
                        let (server, rivets) = computers_of(&overview);
                        if server.is_null() == self.cloud.computers.is_null() {
                            (self.cloud.computers, self.cloud.rivet_computers) = (server, rivets);
                        } else {
                            // Its owner set computers up, or took them away: read everything again.
                            self.resync();
                        }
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
                Done::Providers(result) => {
                    self.cloud.syncing = false;
                    match result {
                        Ok((list, last)) if !self.settings.on_cloud && self.cloud.follow.is_none() => {
                            self.cloud.engines = list;
                            if let Some(server) = &self.cloud.server {
                                let ctx = self.ctx.clone();
                                self.cloud.follow = Some(server.follow(last, Some(std::sync::Arc::new(move || ctx.request_repaint()))));
                            }
                        }
                        // Moved or brought back while this was read: read what now applies.
                        Ok(_) => self.cloud_sync(),
                        Err(e) => {
                            self.cloud.online = Some(false);
                            self.cloud.down = Some(e);
                        }
                    }
                }
                Done::Note(e) => self.note = Some(e),
                Done::Unsent { key, text, files, why } => {
                    self.cloud.busy.remove(&key);
                    if self.composers.get(&key).is_none_or(|t| t.trim().is_empty()) {
                        self.composers.insert(key.clone(), text);
                    }
                    if self.pending.get(&key).is_none_or(|p| p.is_empty()) && !files.is_empty() {
                        self.pending.insert(key, files);
                    }
                    self.note = Some(why);
                }
                Done::Fetched => {}
                Done::Pushed(result) => {
                    self.cloud.pushing = false;
                    if let Err(e) = result {
                        self.note = Some(format!("A change couldn't be saved on Burrow Bubble, so the window shows the server's Rivets again. {e}"));
                        self.cloud.want_sync = true;
                    }
                }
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
                // While the Rivets run here, only what the server says about its providers counts.
                Heard::Event(e) if !self.settings.on_cloud && !matches!(e["type"].as_str(), Some("engine" | "sign-in")) => {}
                Heard::Event(e) => finished |= self.cloud_event(&e),
            }
        }
        if finished {
            self.save();
        }
        self.cloud_push();
    }

    /// Tells a server that reads due days on the person's clock which zone this computer is in,
    /// and whether it tells the time in 12 or 24 hours, when it has another or none. A server
    /// from before the board's API isn't told.
    fn send_zone(&mut self, overview: &Value) {
        let zone = rivet_team::routines::local_zone();
        let hours = self.settings.desk.twelve.map(|t| if t { 12 } else { 24 });
        if self.checking || overview.get("board").is_none() || (overview["zone"] == zone.as_str() && (hours.is_none() || overview["hours"] == json!(hours))) {
            return;
        }
        let Some(server) = self.cloud.server.clone() else { return };
        self.cloud.run(&self.ctx, move || {
            let _ = server.call("PUT", "/api/v1/riveting/zone", Some(json!({ "zone": zone, "hours": hours })));
            Done::Fetched
        });
    }

    /// The server's Rivets as the window has them now, for [`Base`].
    fn base_now(&self) -> Base {
        base_with(&self.settings.desk, &self.memories, !self.cloud.computers.is_null())
    }

    /// Reads what the server says about the Rivets' computers again when it was last read a
    /// while ago: whether one runs changes without an event. Called while a computer is shown.
    pub(crate) fn cloud_computers(&mut self) {
        const EVERY: Duration = Duration::from_secs(5);
        self.ctx.request_repaint_after(EVERY);
        if self.checking || self.cloud.reading_computers || self.cloud.syncing || self.cloud.online != Some(true) || self.cloud.computers_read.is_some_and(|t| t.elapsed() < EVERY) {
            return;
        }
        let Some(server) = self.cloud.server.clone() else { return };
        self.cloud.reading_computers = true;
        self.cloud.run(&self.ctx, move || Done::Computers(server.call("GET", "/api/v1/riveting", None)));
    }

    /// Takes the server's Rivets as they are shown now as the ones it has, as after a read.
    pub(crate) fn cloud_base(&mut self) {
        if self.settings.on_cloud && !self.checking {
            self.cloud.base = Some(self.base_now());
        }
    }

    /// Sends what changed in the window since the last read, a moment after the last change,
    /// so typing a name is one request. While the server can't be reached the change is undone.
    fn cloud_push(&mut self) {
        if !self.settings.on_cloud || self.cloud.pushing || self.cloud.syncing {
            return;
        }
        let Some(base) = self.cloud.base.clone() else { return };
        if self.cloud.checked_at.is_some_and(|t| t.elapsed() < Duration::from_millis(400)) {
            self.ctx.request_repaint_after(Duration::from_millis(400));
            return;
        }
        self.cloud.checked_at = Some(Instant::now());
        let now = self.base_now();
        if now == base {
            self.cloud.changed_at = None;
            if std::mem::take(&mut self.cloud.want_sync) {
                self.resync();
            }
            return;
        }
        if self.cloud.online != Some(true) {
            self.settings.desk.rivets = base.whole.0.clone();
            self.settings.desk.rooms = base.whole.1.clone();
            self.settings.desk.layout = base.layout.clone();
            for (key, text) in &base.memory {
                if let Some(w) = Whose::parse(key) {
                    let _ = rivet_team::store::put(&self.memories.path(&w), text);
                }
            }
            self.cloud.changed_at = None;
            self.note = Some("Burrow Bubble can't be reached, so your Rivets can't be changed until it's back.".into());
            self.save();
            return;
        }
        let since = *self.cloud.changed_at.get_or_insert_with(Instant::now);
        if since.elapsed() < Duration::from_millis(800) {
            self.ctx.request_repaint_after(Duration::from_millis(400));
            return;
        }
        let Some(server) = self.cloud.server.clone() else { return };
        let calls = changes(&base, &now);
        // A changed picture face goes as a file of its own once its Rivet is there: the file
        // when there is one, or a request to take it off.
        let picture = |b: &Base, id: &str| b.rivets.get(id).and_then(|r| r["face"]["picture"].as_str().map(str::to_string)).unwrap_or_default();
        let faces: Vec<(String, Option<PathBuf>)> = now.rivets.keys().filter(|id| picture(&base, id) != picture(&now, id)).map(|id| (id.clone(), self.settings.desk.picture_file(id).filter(|_| !picture(&now, id).is_empty()))).collect();
        self.cloud.base = Some(now);
        self.cloud.changed_at = None;
        self.cloud.pushing = true;
        self.cloud.run(&self.ctx, move || {
            Done::Pushed(calls.into_iter().try_for_each(|(method, path, body)| server.call(method, &path, body).map(drop)).and_then(|()| {
                faces.into_iter().try_for_each(|(id, file)| {
                    let path = format!("/api/v1/riveting/rivets/{id}/face");
                    let Some(file) = file else { return server.call("DELETE", &path, None).map(drop) };
                    let png = std::fs::read(&file).map_err(|e| format!("The face couldn't be read: {e}"))?;
                    match server.send("PUT", &path, Some(&png))? {
                        (204, _) => Ok(()),
                        (status, v) => Err(v["error"].as_str().map(str::to_string).unwrap_or_else(|| format!("The face wasn't sent: the server answered {status}."))),
                    }
                })
            }))
        });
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
                // A Rivet kept a note: its memory changed on the server, so read it again.
                let noted = done && line.noted.is_some();
                // A one-off on the server came due: its run line is new, and says "Reminder: NAME".
                if i == len
                    && let Some((rivet, note)) = crate::late_view::due_heard(&self.routines.book, &self.settings.desk, &line)
                {
                    self.tell_due(rivet, note);
                }
                if i == len {
                    self.settings.desk.push(&conv, line);
                } else if let Some(l) = self.settings.desk.lines_mut(&conv).and_then(|l| l.get_mut(i)) {
                    *l = line;
                }
                if noted {
                    self.resync();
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
            ("answered", _) => {
                self.answered(e["rivet"].as_str().unwrap_or_default());
                false
            }
            ("routines", _) => {
                self.read_routines();
                false
            }
            // Cards changed, by a Rivet or on any device: the window's copy follows.
            ("board", _) => {
                let before = self.settings.desk.tasks.clone();
                let changed = crate::cloud_board::heard(&mut self.settings.desk, e);
                if changed {
                    self.late_heard(&before);
                }
                changed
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
                    self.note = Some(format!("{} couldn't be installed on the server. Its log has the details.", self.provider_name(&e["engine"])));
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
                        self.note = Some(format!("Signing in to {} didn't finish. {}", self.provider_name(&e["engine"]), e["text"].as_str().unwrap_or_default().lines().last().unwrap_or_default()));
                    }
                }
                false
            }
            ("rivets" | "rooms" | "layout" | "reload" | "offers" | "changes", _) => {
                self.resync();
                false
            }
            _ => false,
        }
    }

    /// A provider's name as the server gave it, from its id in an event.
    fn provider_name(&self, id: &Value) -> String {
        let row = self.cloud.engines.iter().find(|r| r["id"] == *id);
        row.and_then(|r| r["name"].as_str()).or(id.as_str()).unwrap_or_default().to_string()
    }

    fn resync(&mut self) {
        if self.cloud.pushing || self.cloud.base.as_ref().is_some_and(|b| *b != self.base_now()) {
            self.cloud.want_sync = true;
            return;
        }
        self.cloud.follow = None;
        self.cloud_sync();
    }

    /// Sends a message to the server: each attachment first, which the server keeps under the
    /// name it answers with (and the cache keeps a copy of, to show at once), then the message
    /// naming them. One that doesn't go is given back to the composer.
    pub(crate) fn cloud_send(&mut self, conv: &Conv, text: String, files: Vec<PathBuf>) -> bool {
        let Some(server) = self.cloud.server.clone().filter(|_| self.cloud.online == Some(true)) else {
            self.note = Some("Burrow Bubble isn't reachable, so the message wasn't sent.".into());
            return false;
        };
        let key = conv.key();
        self.cloud.busy.insert(key.clone());
        let cache = rivet_team::files::folder(&settings::cloud_cache().join("files"), conv);
        self.cloud.run(&self.ctx, move || {
            let mut names = Vec::new();
            for path in &files {
                let label = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                let unsent = |why: String| Done::Unsent { key: key.clone(), text: text.clone(), files: files.clone(), why };
                let bytes = match std::fs::read(path) {
                    Ok(b) => b,
                    Err(e) => return unsent(format!("{label} couldn't be read, so the message wasn't sent: {e}.")),
                };
                match server.send("POST", &format!("/api/v1/riveting/chats/{key}/files?name={}", encoded(&label)), Some(&bytes)) {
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
            match server.call("POST", &format!("/api/v1/riveting/chats/{key}/messages"), Some(json!({ "text": text, "files": names }))) {
                Ok(_) => Done::Engines(Vec::new()),
                Err(why) => Done::Unsent { key: key.clone(), text: text.clone(), files: Vec::new(), why },
            }
        });
        true
    }

    /// Downloads an attachment the chat shows into the cache, once per read of the server, on a
    /// thread. The chat shows it when it's there.
    pub(crate) fn cloud_fetch(&mut self, conv: &Conv, name: &str, to: &Path) {
        if !self.settings.on_cloud || self.cloud.online != Some(true) || !self.cloud.fetching.insert(to.to_path_buf()) {
            return;
        }
        let Some(server) = self.cloud.server.clone() else { return };
        let (path, to) = (format!("/api/v1/riveting/chats/{}/files/{}", conv.key(), encoded(name)), to.to_path_buf());
        self.cloud.run(&self.ctx, move || {
            let _ = server.download(&path, &to);
            Done::Fetched
        });
    }

    pub(crate) fn cloud_stop(&mut self, conv: &Conv) {
        self.cloud.call(&self.ctx, "POST", format!("/api/v1/riveting/chats/{}/stop", conv.key()), None);
    }

    /// A reaction on the server: added there, or taken off. Returns false when the Rivets run
    /// here.
    pub(crate) fn cloud_react(&mut self, conv: &Conv, i: usize, emoji: &str) -> bool {
        if !self.settings.on_cloud {
            return false;
        }
        if self.cloud.online != Some(true) {
            self.note = Some("Burrow Bubble can't be reached, so the reaction wasn't added.".into());
            return true;
        }
        self.cloud.call(&self.ctx, "POST", format!("/api/v1/riveting/chats/{}/lines/{i}/reactions", conv.key()), Some(json!({ "emoji": emoji })));
        true
    }

    /// Undo on a noted line, on the server. Returns false when the Rivets run here.
    pub(crate) fn cloud_undo(&mut self, conv: &Conv, i: usize) -> bool {
        if !self.settings.on_cloud {
            return false;
        }
        if self.cloud.online != Some(true) {
            self.note = Some("Burrow Bubble can't be reached, so the note stays until it's back.".into());
            return true;
        }
        self.cloud.call(&self.ctx, "POST", format!("/api/v1/riveting/chats/{}/lines/{i}/undo-note", conv.key()), None);
        true
    }

    /// The token form's answer, for a Rivet on the server; empty closes the ask.
    pub(crate) fn cloud_token(&mut self, rivet: &str, value: String) {
        self.cloud.call(&self.ctx, "POST", format!("/api/v1/riveting/rivets/{rivet}/token"), Some(json!({ "token": value })));
    }

    /// Shows the Rivets from here or from the server, and saves the choice.
    pub(crate) fn switch(&mut self, on_cloud: bool) {
        self.cloud.follow = None;
        self.cloud.base = None;
        self.cloud.busy.clear();
        self.cloud.online = None;
        self.settings.on_cloud = on_cloud;
        let mut desk = Desk::empty();
        self.settings.migrated = rivet_team::store::read_data(&mut desk, Default::default(), &self.settings.data_folder());
        self.settings.desk = desk;
        self.memories = rivet_team::memory::Memories::at(self.settings.data_folder().join("memory"));
        // The server's routines are read once it's followed; this computer's are in its data folder.
        self.routines = if on_cloud { Default::default() } else { crate::routines_view::Routines::load(&settings::data_dir()) };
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
        self.cloud.working = Some("Moving your Rivets to Burrow Bubble…".into());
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
        self.cloud.page = burrow_bubble_client::ui::page::Page::sample(if scene == "pair" { "none" } else { "" });
        if scene == "pair" {
            self.cloud.server = None;
        }
        // A server whose owner set computers up beside it: Nova's runs, Ada's couldn't start.
        if scene == "server" {
            let tools: Vec<Value> = crate::computer_tools_view::sample_list().iter().map(|t| json!({ "app": t.app, "name": t.name, "about": t.about })).collect();
            let computer = |running: bool, failed: Value| json!({ "on": true, "memory_mb": 4096, "cpus": 2, "network": true, "running": running, "failed": failed, "where": "server", "tools": tools });
            self.cloud.cards = crate::cloud_board::May::ALL;
            self.cloud.computers = json!({ "where": "server", "running": 1, "most": 2, "memory_mb": 4096, "cpus": 2, "hours_used": 6.5, "hours": 40, "terminal": true, "files": "write" });
            self.cloud.rivet_computers = [("nova".to_string(), computer(true, Value::Null)), ("ada".to_string(), computer(false, json!("The image couldn't be pulled.")))].into();
        }
        let models = |id: &str| -> Vec<Value> {
            let p = crate::providers::ALL.into_iter().find(|p| crate::providers::id(*p) == id).unwrap_or(rivet_engine::Protocol::Claude);
            crate::providers::catalog(p).iter().map(|m| json!({ "id": m.id, "name": m.name, "older": m.older, "reasoning": m.reasoning, "on": true, "locked": null })).collect()
        };
        let engine = |id: &str, name: &str, installed: bool, signed_in: bool| json!({ "id": id, "name": name, "installed": installed, "signed_in": signed_in, "installing": false, "signing_in": false, "models": models(id) });
        self.cloud.engines = vec![engine("claude", "Claude", true, true), engine("codex", "Codex", true, false), engine("grok", "Grok", false, false)];
        self.cloud.signing.insert("codex".into(), json!({ "state": "waiting", "url": "https://auth.openai.com/codex/device", "code": "EE6S-JNXQP", "needs_code": false }));
        let entry = |id: &str, key: &str, here: bool| json!({ "id": id, "key": key, "here": here });
        let catalog = [entry("github", "Personal access token", true), entry("hugging-face", "Access token", true), entry("linear", "", false), entry("activepieces", "", true)];
        self.cloud.integrations = Some(json!({ "keys": true, "catalog": catalog, "added": [{ "id": "github", "key": true }], "activepieces": { "url": "https://automations.example.com", "up": true } }));
    }

    /// How the window's link with Burrow Bubble stands, for the sync icon in the toolbar: only
    /// while the Rivets run on the server.
    pub(crate) fn cloud_sync_status(&self) -> Option<burrow_bubble_client::status::Status> {
        use std::time::{Duration, SystemTime};
        let server = self.cloud.server.as_ref().filter(|_| self.settings.on_cloud)?;
        let now = SystemTime::now();
        Some(burrow_bubble_client::status::Status {
            server: server.url.clone(),
            device: server.device_name.clone(),
            on: true,
            what: "your Rivets".into(),
            syncing: self.cloud.online.is_none().then(|| now - Duration::from_secs(1)),
            synced: (self.cloud.online == Some(true)).then_some(now),
            error: (self.cloud.online == Some(false)).then(|| burrow_bubble_client::status::UNREACHABLE.to_string()),
            sample: self.checking,
            ..Default::default()
        })
    }

    /// The line above the composer while the Rivets run on the server. Returns whether the
    /// composer is off because the server can't be reached.
    pub(crate) fn cloud_status(&mut self, ui: &mut egui::Ui) -> bool {
        if !self.settings.on_cloud {
            return false;
        }
        use burrow_bubble_client::status::{State, UNREACHABLE};
        let weak = ui.visuals().weak_text_color();
        // The states and words every app's sync icon uses: syncing while it connects, offline
        // with what that means here.
        let (state, text) = match self.cloud.online {
            Some(true) => return false,
            None => (State::Syncing, "Connecting to Burrow Bubble…".to_string()),
            Some(false) => (State::Offline, format!("{UNREACHABLE} This shows your Rivets as you last saw them.{}", self.cloud.down.as_ref().filter(|d| d.contains("Pair")).map(|d| format!(" {d}")).unwrap_or_default())),
        };
        ui.horizontal(|ui| {
            let ctx = ui.ctx().clone();
            let (r, _) = ui.allocate_exact_size(egui::Vec2::splat(16.0), egui::Sense::hover());
            let turn = (ctx.input(|i| i.time) as f32 * 0.9).fract();
            burrow_bubble_client::ui::sync_status::paint(&ctx, ui.painter(), r, state, ui.visuals().extreme_bg_color, turn);
            if state == State::Syncing {
                ctx.request_repaint_after(std::time::Duration::from_millis(33));
            }
            ui.add(egui::Label::new(egui::RichText::new(text).size(12.5 * rivet_look::fonts::scale()).color(weak)).wrap());
        });
        true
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
    fn the_window_sends_only_what_changed() {
        let dir = folder("changes");
        let mems = rivet_team::memory::Memories::at(dir.join("memory"));
        let mut desk = Desk::sample();
        let base = base_of(&desk, &mems);
        assert!(changes(&base, &base_of(&desk, &mems)).is_empty());
        desk.rooms[0].lines.push(Line::said("Nova", "a new line"));
        assert!(base_of(&desk, &mems) == base, "lines aren't settings");
        let nova = desk.rivets[0].id.clone();
        desk.rivets[0].name = "Nova Ray".into();
        let gone = desk.rooms[0].id.clone();
        desk.delete_room(&gone);
        let calls = changes(&base, &base_of(&desk, &mems));
        let summary: Vec<(&str, &str)> = calls.iter().map(|(m, p, _)| (*m, p.as_str())).collect();
        assert_eq!(summary, vec![("PATCH", format!("/api/v1/riveting/rivets/{nova}").as_str()), ("DELETE", format!("/api/v1/riveting/rooms/{gone}").as_str())]);
        assert_eq!(calls[0].2.as_ref().unwrap()["name"], "Nova Ray");
        let before = base_of(&desk, &mems);
        desk.pin("kai", 0);
        let dev = desk.add_section("Dev").unwrap();
        desk.put_in_section("milo", Some(&dev), 0);
        let calls = changes(&before, &base_of(&desk, &mems));
        assert_eq!(calls.len(), 1, "the layout goes as one request");
        assert_eq!((calls[0].0, calls[0].1.as_str()), ("PUT", "/api/v1/riveting/layout"));
        assert_eq!(Layout::from_json(calls[0].2.as_ref().unwrap()), desk.layout);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_computer_is_sent_only_to_a_server_that_has_them() {
        let dir = folder("computer");
        let mems = rivet_team::memory::Memories::at(dir.join("memory"));
        let mut desk = Desk::sample();
        let (plain, with) = (base_of(&desk, &mems), base_with(&desk, &mems, true));
        desk.rivets[0].computer.on = !desk.rivets[0].computer.on;
        desk.rivets[0].computer.blocked = vec!["run".into()];
        assert!(changes(&plain, &base_of(&desk, &mems)).is_empty(), "a server with no computers is sent nothing about one");
        let calls = changes(&with, &base_with(&desk, &mems, true));
        assert_eq!(calls.len(), 1, "{calls:?}");
        let (method, path, body) = &calls[0];
        assert_eq!((*method, path.as_str()), ("PATCH", format!("/api/v1/riveting/rivets/{}", desk.rivets[0].id).as_str()));
        let sent = &body.as_ref().unwrap()["computer"];
        assert_eq!((sent["on"].as_bool(), &sent["blocked"]), (Some(desk.rivets[0].computer.on), &json!(["run"])));
        let overview = json!({ "computers": { "where": "server" }, "rivets": [{ "id": "nova", "computer": { "running": true } }, { "id": "ada", "computer": null }] });
        let (server, rivets) = computers_of(&overview);
        assert_eq!((server["where"].as_str(), rivets.len(), rivets["nova"]["running"].as_bool()), (Some("server"), 1, Some(true)));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn what_moves_comes_back_the_same() {
        let dir = folder("pack");
        let data = dir.join("riveting");
        let mut desk = Desk { files: data.join("files"), ..Desk::sample() };
        desk.set_picture("nova", b"\x89PNG\r\n\x1a\nface").unwrap();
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
        assert_eq!(back.rivet("nova").unwrap().face, desk.rivet("nova").unwrap().face);
        assert!(dir.join("back/faces/nova.png").is_file(), "a picture face moves with its Rivet");
        std::fs::create_dir_all(dir.join("back/files/chat-nova")).unwrap();
        std::fs::write(dir.join("back/files/chat-nova/cake.png"), "downloaded").unwrap();
        unpack(&packed, &dir.join("back")).unwrap();
        assert!(dir.join("back/files/chat-nova/cake.png").is_file(), "a read of the server keeps attachments already downloaded");
        assert_eq!(encoded("red square.png"), "red%20square.png");
        let bad = json!({ "files": [{ "path": "../escape", "base64": "" }] });
        assert!(unpack(&bad, &dir.join("bad")).is_err(), "a path out of the folder is refused");
        assert!(!dir.join("escape").exists());
        for bytes in [&b""[..], b"a", b"ab", b"abc", b"abcd", &[0, 255, 128, 7, 9]] {
            assert_eq!(unbase64(&base64(bytes)).as_deref(), Some(bytes));
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Against a running server: BURROW_BUBBLE_E2E_URL and BURROW_BUBBLE_E2E_TOKEN, for an
    /// instance with no Rivets yet. Moves the sample Rivets up, reads them as the window does,
    /// and brings them back.
    #[test]
    #[ignore]
    fn rivets_move_to_a_live_server_and_back() {
        let url = std::env::var("BURROW_BUBBLE_E2E_URL").unwrap();
        let server = Server::with_token(&url, &std::env::var("BURROW_BUBBLE_E2E_TOKEN").unwrap()).unwrap();
        let dir = folder("live");
        let data = dir.join("riveting");
        let desk = Desk::sample();
        rivet_team::store::write_data(&desk, &data).unwrap();
        assert_eq!(move_up(&server, &data, desk.rivets.len()), Ok(true));
        assert!(!data.exists(), "this computer's copy is set aside");
        let kept: Vec<_> = std::fs::read_dir(&dir).unwrap().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect();
        assert!(kept.iter().any(|n| n.starts_with("riveting.moved-")), "{kept:?}");
        assert!(move_up(&server, &kept.iter().map(|n| dir.join(n)).next().unwrap(), desk.rivets.len()).is_err(), "a second move is refused");

        let (cached, last, _, _) = read_server(&server, &dir.join("cache")).unwrap();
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

        // Changes made in the window reach the server.
        let cache = dir.join("cache");
        let mems = rivet_team::memory::Memories::at(cache.join("memory"));
        let (mut shown, _, _, _) = read_server(&server, &cache).unwrap();
        let base = base_of(&shown, &mems);
        let (first, second) = (shown.rivets[0].id.clone(), shown.rivets[1].id.clone());
        shown.edit(&first, rivet_team::desk::Edit { name: "Nova Ray".into(), title: "Trips".into(), soul: shown.rivets[0].soul.clone(), model: shown.rivets[0].model.clone(), replies: shown.rivets[0].replies }).unwrap();
        shown.archive(&second);
        let room = shown.add_room(rivet_team::desk::RoomEdit { name: "Test room".into(), members: vec![first.clone(), shown.rivets[2].id.clone()], lead: Some(first.clone()) }).unwrap();
        let whose = Whose::Rivet(first.clone());
        mems.write(&whose, "Nova Ray", &rivet_team::memory::Memory::parse("- Likes window seats.\n")).unwrap();
        let calls = changes(&base, &base_of(&shown, &mems));
        assert_eq!(calls.len(), 4, "{calls:?}");
        for (method, path, body) in calls {
            server.call(method, &path, body).unwrap();
        }
        let (mut after, _, _, overview) = read_server(&server, &dir.join("again")).unwrap();
        assert_eq!(after.rivet(&first).map(|r| (r.name.as_str(), r.title.as_str())), Some(("Nova Ray", "Trips")));
        assert!(after.rivet(&second).unwrap().archived);
        assert_eq!(after.room(&room).map(|r| r.lead.clone()), Some(Some(first.clone())));
        assert!(std::fs::read_to_string(rivet_team::memory::Memories::at(dir.join("again/memory")).path(&whose)).unwrap().contains("window seats"));
        assert!(changes(&base_of(&after, &rivet_team::memory::Memories::at(dir.join("again/memory"))), &base_of(&after, &rivet_team::memory::Memories::at(dir.join("again/memory")))).is_empty());

        // On a server whose owner set computers up, a Rivet's computer is read and changed too.
        let (server_says, theirs) = computers_of(&overview);
        if !server_says.is_null() {
            assert_eq!(theirs.get(&first).map(|c| c["on"].as_bool()), Some(Some(false)), "{theirs:?}");
            let mems = rivet_team::memory::Memories::at(dir.join("again/memory"));
            let base = base_with(&after, &mems, true);
            let nova = after.rivets.iter_mut().find(|r| r.id == first).unwrap();
            nova.computer.on = true;
            nova.computer.network = false;
            nova.computer.blocked = vec!["run".into()];
            let calls = changes(&base, &base_with(&after, &mems, true));
            assert_eq!(calls.len(), 1, "{calls:?}");
            for (method, path, body) in calls {
                server.call(method, &path, body).unwrap();
            }
            let (third, _, _, overview) = read_server(&server, &dir.join("third")).unwrap();
            let c = &third.rivet(&first).unwrap().computer;
            assert_eq!((c.on, c.network, c.blocked.as_slice()), (true, false, &["run".to_string()][..]), "the server's file brings the change back");
            let said = &computers_of(&overview).1[&first];
            assert_eq!((said["on"].as_bool(), said["network"].as_bool(), said["running"].as_bool(), said["where"].as_str()), (Some(true), Some(false), Some(false), server_says["where"].as_str()));
            assert!(changes(&base_with(&third, &mems, true), &base_with(&third, &mems, true)).is_empty());
        }

        assert_eq!(bring_down(&server, &data), Ok(false));
        let mut here = Desk::empty();
        rivet_team::store::read_data(&mut here, Default::default(), &data);
        assert_eq!(here.rivets.len(), desk.rivets.len());
        assert_eq!(server.call("GET", "/api/v1/riveting", None).unwrap()["rivets"].as_array().map(Vec::len), Some(0), "the server set its copy aside");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
