//! The app menu item's side of the bus: Rivet Shell is `com.canonical.AppMenu.Registrar` while
//! a panel has the item, keeps each app's registration with its process, and reads the focused
//! window's menus (`com.canonical.dbusmenu`) from the app that registered for that process.
//! Owning the name is also how Rivet apps (and Qt's) know to hide their own menu bars, so the
//! name is given up as soon as no panel has the item. docs/app-menu.md has the design.

use rivet_i18n::t;
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use zbus::blocking::Connection;
use zbus::message::Type as MsgType;
use zbus::zvariant::{OwnedObjectPath, OwnedValue, Value};

use crate::tray::MenuItem;

const REGISTRAR: &str = "com.canonical.AppMenu.Registrar";
const REGISTRAR_PATH: &str = "/com/canonical/AppMenu/Registrar";
const MENU: &str = "com.canonical.dbusmenu";

/// What the panel and the menu popups show.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct AppMenus {
    /// The shell holds the registrar (a panel has the item).
    pub on: bool,
    /// The focused app's menus, each with its rows (empty: it shares none).
    pub menus: Vec<MenuItem>,
    /// Counts the focused app's requests to open its menus with the keyboard (F10 in the app).
    pub asked: u64,
}

/// One app window's menus, as registered.
#[derive(Clone, Debug, PartialEq)]
struct Reg {
    sender: String,
    window: u32,
    path: String,
    pid: Option<u32>,
    /// The program's name, for compositors that don't say which process has the focus.
    program: String,
    /// Later registrations win among one process's.
    order: u64,
}

/// What was asked of the menus.
#[derive(Clone, Debug, PartialEq)]
pub enum Job {
    /// A menu is about to open (by id): the app may fill it afresh.
    Open(i32),
    Click(i32),
}

enum Ev {
    Own(bool),
    Focus(Option<u32>, String),
    Registered(String, u32, String),
    Unregistered(String, u32),
    Gone(String),
    /// The matched app's menus changed (sender).
    Changed(String),
    /// An app asks for its menus to open (sender).
    Activate(String),
    Do(Job),
}

#[derive(Clone)]
pub struct AppMenuLive {
    state: Arc<Mutex<AppMenus>>,
    generation: Arc<AtomicU64>,
    started: Arc<AtomicBool>,
    tx: Arc<Mutex<Option<Sender<Ev>>>>,
    wake: Arc<dyn Fn() + Send + Sync>,
    /// What was last asked, so the same isn't sent again every frame.
    last: Arc<Mutex<(bool, Option<u32>, String)>>,
}

impl AppMenuLive {
    pub fn new(wake: impl Fn() + Send + Sync + 'static) -> AppMenuLive {
        AppMenuLive { state: Arc::default(), generation: Arc::default(), started: Arc::default(), tx: Arc::default(), wake: Arc::new(wake), last: Arc::default() }
    }
    pub fn get(&self) -> AppMenus {
        self.state.lock().map(|s| s.clone()).unwrap_or_default()
    }
    pub fn generation(&self) -> u64 {
        self.generation.load(Ordering::Relaxed)
    }
    /// Whether a panel has the item: the shell takes the registrar's name, or gives it up.
    pub fn set(&self, on: bool) {
        if !on && !self.started.load(Ordering::Relaxed) {
            return;
        }
        if let Ok(mut l) = self.last.lock() {
            if l.0 == on {
                return;
            }
            l.0 = on;
        }
        self.start();
        self.send(Ev::Own(on));
    }
    /// The focused window's process and app id.
    pub fn focus(&self, pid: Option<u32>, app: &str) {
        if !self.started.load(Ordering::Relaxed) {
            return;
        }
        if let Ok(mut l) = self.last.lock() {
            if l.1 == pid && l.2 == app {
                return;
            }
            (l.1, l.2) = (pid, app.to_string());
        }
        self.send(Ev::Focus(pid, app.to_string()));
    }
    pub fn run(&self, job: Job) {
        self.send(Ev::Do(job));
    }
    fn send(&self, ev: Ev) {
        if let Ok(t) = self.tx.lock()
            && let Some(t) = t.as_ref()
        {
            let _ = t.send(ev);
        }
    }
    fn start(&self) {
        if self.started.swap(true, Ordering::Relaxed) {
            return;
        }
        let (tx, rx) = channel::<Ev>();
        if let Ok(mut t) = self.tx.lock() {
            *t = Some(tx.clone());
        }
        let l = self.clone();
        let _ = std::thread::Builder::new().name("rivet-shell app menu".into()).spawn(move || {
            if let Err(e) = run(&l, tx, rx) {
                eprintln!("rivet-shell: app menu: {e}");
            }
        });
    }
    fn edit(&self, f: impl FnOnce(&mut AppMenus)) {
        let changed = match self.state.lock() {
            Ok(mut s) => {
                let before = s.clone();
                f(&mut s);
                *s != before
            }
            Err(_) => false,
        };
        if changed {
            self.generation.fetch_add(1, Ordering::Relaxed);
            (self.wake)();
        }
    }
}

// ------------------------------------------------------------------ the registrar

struct Registrar {
    regs: Arc<Mutex<Vec<Reg>>>,
    tx: Mutex<Sender<Ev>>,
}

#[zbus::interface(name = "com.canonical.AppMenu.Registrar")]
impl Registrar {
    fn register_window(&self, window_id: u32, menu_object_path: OwnedObjectPath, #[zbus(header)] hdr: zbus::message::Header<'_>) {
        let Some(sender) = hdr.sender().map(|s| s.to_string()) else { return };
        if let Ok(tx) = self.tx.lock() {
            let _ = tx.send(Ev::Registered(sender, window_id, menu_object_path.to_string()));
        }
    }
    fn unregister_window(&self, window_id: u32, #[zbus(header)] hdr: zbus::message::Header<'_>) {
        let Some(sender) = hdr.sender().map(|s| s.to_string()) else { return };
        if let Ok(tx) = self.tx.lock() {
            let _ = tx.send(Ev::Unregistered(sender, window_id));
        }
    }
    fn get_menu_for_window(&self, window_id: u32) -> zbus::fdo::Result<(String, OwnedObjectPath)> {
        let regs = self.regs.lock().map_err(|_| zbus::fdo::Error::Failed("busy".into()))?;
        let r = regs.iter().filter(|r| r.window == window_id).max_by_key(|r| r.order).ok_or_else(|| zbus::fdo::Error::Failed(t!("appmenu-no-menu-for-that-window").into()))?;
        let path = OwnedObjectPath::try_from(r.path.as_str()).map_err(|e| zbus::fdo::Error::Failed(e.to_string()))?;
        Ok((r.sender.clone(), path))
    }
}

/// Signals matching `rule`, each turned into an event by `f`, on a thread of their own.
fn listen(conn: &Connection, rule: zbus::MatchRule<'static>, tx: Sender<Ev>, f: impl Fn(&zbus::Message) -> Option<Ev> + Send + 'static) -> Result<(), String> {
    let it = zbus::blocking::MessageIterator::for_match_rule(rule, conn, Some(256)).map_err(|e| e.to_string())?;
    std::thread::Builder::new()
        .name("rivet-shell app menu signals".into())
        .spawn(move || {
            for m in it.flatten() {
                if let Some(ev) = f(&m)
                    && tx.send(ev).is_err()
                {
                    break;
                }
            }
        })
        .map_err(|e| e.to_string())?;
    Ok(())
}

fn sender_of(m: &zbus::Message) -> Option<String> {
    m.header().sender().map(|s| s.to_string())
}

fn pid_of(conn: &Connection, name: &str) -> Option<u32> {
    let m = conn.call_method(Some("org.freedesktop.DBus"), "/org/freedesktop/DBus", Some("org.freedesktop.DBus"), "GetConnectionUnixProcessID", &(name,)).ok()?;
    m.body().deserialize::<u32>().ok()
}

fn program_of(pid: u32) -> String {
    std::fs::read_link(format!("/proc/{pid}/exe")).ok().and_then(|p| p.file_name().map(|n| n.to_string_lossy().to_lowercase())).unwrap_or_default()
}

/// Which registration is the focused window's: its process's newest, else (no process from
/// the compositor) one whose program is named as the app id.
fn matched<'a>(regs: &'a [Reg], pid: Option<u32>, app: &str) -> Option<&'a Reg> {
    if let Some(pid) = pid {
        return regs.iter().filter(|r| r.pid == Some(pid)).max_by_key(|r| r.order);
    }
    if app.is_empty() {
        return None;
    }
    let short = app.rsplit('.').next().unwrap_or(app);
    regs.iter().filter(|r| !r.program.is_empty() && (r.program == app || r.program == short)).max_by_key(|r| r.order)
}

fn read(conn: &Connection, r: &Reg, about: bool) -> Vec<MenuItem> {
    if about {
        let _ = conn.call_method(Some(r.sender.as_str()), r.path.as_str(), Some(MENU), "AboutToShow", &(0i32,));
    }
    let Ok(m) = conn.call_method(Some(r.sender.as_str()), r.path.as_str(), Some(MENU), "GetLayout", &(0i32, -1i32, Vec::<String>::new())) else { return Vec::new() };
    #[allow(clippy::type_complexity)]
    let Ok((_rev, (_id, _props, kids))) = m.body().deserialize::<(u32, (i32, HashMap<String, OwnedValue>, Vec<OwnedValue>))>() else { return Vec::new() };
    kids.iter().filter_map(|k| crate::tray::menu_item(k)).collect()
}

fn run(l: &AppMenuLive, tx: Sender<Ev>, rx: Receiver<Ev>) -> Result<(), String> {
    let regs: Arc<Mutex<Vec<Reg>>> = Arc::default();
    let registrar = Registrar { regs: regs.clone(), tx: Mutex::new(tx.clone()) };
    let conn = zbus::blocking::connection::Builder::session().and_then(|b| b.method_timeout(Duration::from_secs(2)).serve_at(REGISTRAR_PATH, registrar)).and_then(|b| b.build()).map_err(|e| format!("no session bus ({e})"))?;
    let gone = zbus::MatchRule::builder().msg_type(MsgType::Signal).sender("org.freedesktop.DBus").and_then(|b| b.interface("org.freedesktop.DBus")).and_then(|b| b.member("NameOwnerChanged")).map_err(|e| e.to_string())?.build();
    listen(&conn, gone, tx.clone(), |m| {
        let (name, _, new): (String, String, String) = m.body().deserialize().ok()?;
        (name.starts_with(':') && new.is_empty()).then_some(Ev::Gone(name))
    })?;
    let menus = zbus::MatchRule::builder().msg_type(MsgType::Signal).interface(MENU).map_err(|e| e.to_string())?.build();
    listen(&conn, menus, tx.clone(), |m| {
        let sender = sender_of(m)?;
        match m.header().member()?.as_str() {
            "LayoutUpdated" | "ItemsPropertiesUpdated" => Some(Ev::Changed(sender)),
            "ItemActivationRequested" => Some(Ev::Activate(sender)),
            _ => None,
        }
    })?;
    let mut own = false;
    let mut order = 0u64;
    let (mut pid, mut app) = (None::<u32>, String::new());
    let mut current: Option<Reg> = None;
    let mut dirty = false;
    loop {
        let ev = match rx.recv_timeout(Duration::from_millis(if dirty { 40 } else { 60_000 })) {
            Ok(ev) => ev,
            Err(RecvTimeoutError::Timeout) => {
                if dirty {
                    dirty = false;
                    let rows = current.as_ref().map(|r| read(&conn, r, false)).unwrap_or_default();
                    l.edit(|s| s.menus = rows);
                }
                continue;
            }
            Err(RecvTimeoutError::Disconnected) => return Ok(()),
        };
        let mut rematch = false;
        match ev {
            Ev::Own(on) => {
                use zbus::fdo::{RequestNameFlags, RequestNameReply};
                if on {
                    own = matches!(conn.request_name_with_flags(REGISTRAR, RequestNameFlags::DoNotQueue.into()), Ok(RequestNameReply::PrimaryOwner | RequestNameReply::AlreadyOwner));
                    if !own {
                        eprintln!("rivet-shell: app menu: another program shows apps' menus already");
                    }
                } else {
                    let _ = conn.release_name(REGISTRAR);
                    own = false;
                    if let Ok(mut r) = regs.lock() {
                        r.clear();
                    }
                }
                l.edit(|s| s.on = own);
                rematch = true;
            }
            Ev::Focus(p, a) => {
                (pid, app) = (p, a);
                rematch = true;
            }
            Ev::Registered(sender, window, path) => {
                order += 1;
                let p = pid_of(&conn, &sender);
                let program = p.map(program_of).unwrap_or_default();
                if let Ok(mut r) = regs.lock() {
                    r.retain(|x| !(x.sender == sender && x.window == window));
                    r.push(Reg { sender, window, path, pid: p, program, order });
                }
                rematch = true;
            }
            Ev::Unregistered(sender, window) => {
                if let Ok(mut r) = regs.lock() {
                    r.retain(|x| !(x.sender == sender && x.window == window));
                }
                rematch = true;
            }
            Ev::Gone(name) => {
                if let Ok(mut r) = regs.lock() {
                    let before = r.len();
                    r.retain(|x| x.sender != name);
                    rematch = r.len() != before;
                }
            }
            Ev::Changed(sender) => {
                if current.as_ref().is_some_and(|r| r.sender == sender) {
                    dirty = true;
                }
            }
            Ev::Activate(sender) => {
                if current.as_ref().is_some_and(|r| r.sender == sender) {
                    l.edit(|s| s.asked += 1);
                }
            }
            Ev::Do(Job::Open(id)) => {
                if let Some(r) = current.as_ref() {
                    let changed = conn.call_method(Some(r.sender.as_str()), r.path.as_str(), Some(MENU), "AboutToShow", &(id,)).ok().and_then(|m| m.body().deserialize::<bool>().ok()).unwrap_or(false);
                    if changed {
                        dirty = true;
                    }
                }
            }
            Ev::Do(Job::Click(id)) => {
                if let Some(r) = current.as_ref() {
                    let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs() as u32).unwrap_or(0);
                    let _ = conn.call_method(Some(r.sender.as_str()), r.path.as_str(), Some(MENU), "Event", &(id, "clicked", Value::from(0i32), stamp));
                }
            }
        }
        if rematch {
            let next = if own { regs.lock().ok().and_then(|r| matched(&r, pid, &app).cloned()) } else { None };
            if next != current {
                current = next;
                dirty = false;
                let rows = current.as_ref().map(|r| read(&conn, r, true)).unwrap_or_default();
                l.edit(|s| s.menus = rows);
            }
        }
    }
}

/// Rivet Files' menus, for checks (screenshots): File, Edit, View, Go, Bookmarks and Help.
pub fn demo_files() -> Vec<MenuItem> {
    use crate::tray::Toggle;
    let mut id = 0;
    let mut next = || {
        id += 1;
        id
    };
    let mut item = |label: &str, keys: &str, enabled: bool| MenuItem { id: next(), label: label.into(), keys: keys.into(), enabled, ..Default::default() };
    let sep = MenuItem { separator: true, ..Default::default() };
    let file = vec![
        item(t!("appmenu-create-new-folder"), "Ctrl+N", true),
        item(t!("appmenu-create-new-document"), "", true),
        sep.clone(),
        item(t!("appmenu-new-window"), "Shift+Ctrl+N", true),
        item(t!("appmenu-new-tab"), "Ctrl+T", true),
        item(t!("appmenu-open-in-terminal"), "", true),
        sep.clone(),
        item(t!("appmenu-properties"), "Ctrl+I", true),
        sep.clone(),
        item(t!("appmenu-close-tab"), "Ctrl+W", true),
        item(t!("appmenu-close-window"), "Ctrl+Q", true),
    ];
    let edit = vec![
        item(t!("appmenu-undo-rename"), "Ctrl+Z", true),
        item(t!("appmenu-redo"), "Shift+Ctrl+Z", false),
        sep.clone(),
        item(t!("appmenu-cut"), "Ctrl+X", true),
        item(t!("appmenu-copy"), "Ctrl+C", true),
        item(t!("appmenu-paste"), "Ctrl+V", false),
        sep.clone(),
        item(t!("appmenu-select-all"), "Ctrl+A", true),
        item(t!("appmenu-copy-location"), "", true),
        sep.clone(),
        item(t!("appmenu-rename"), "F2", true),
        item(t!("appmenu-move-to-trash"), "Delete", true),
        item(t!("appmenu-delete-permanently"), "Shift+Delete", true),
        sep.clone(),
        item(t!("appmenu-preferences"), "Ctrl+,", true),
    ];
    let radio = |m: MenuItem, on: bool| MenuItem { toggle: Toggle::Radio, checked: on, ..m };
    let check = |m: MenuItem, on: bool| MenuItem { toggle: Toggle::Check, checked: on, ..m };
    let view = vec![
        item(t!("appmenu-reload"), "F5", true),
        sep.clone(),
        radio(item(t!("appmenu-icons"), "Ctrl+1", true), false),
        radio(item(t!("appmenu-list"), "Ctrl+2", true), true),
        radio(item(t!("appmenu-compact"), "Ctrl+3", true), false),
        radio(item(t!("appmenu-columns"), "Ctrl+4", true), false),
        sep.clone(),
        check(item(t!("appmenu-show-hidden-files"), "Ctrl+H", true), false),
        check(item(t!("appmenu-picture-thumbnails"), "", true), true),
        check(item(t!("appmenu-sidebar"), "F9", true), true),
        check(item(t!("appmenu-peek"), "F11", true), false),
        check(item(t!("appmenu-statusbar"), "F8", true), true),
        check(item(t!("appmenu-split-view"), "F3", true), false),
        sep.clone(),
        item(t!("appmenu-quick-open"), "Ctrl+P", true),
        item(t!("appmenu-quick-actions"), "Ctrl+Shift+P", true),
    ];
    let go = vec![
        item(t!("appmenu-back"), "Alt+Left", true),
        item(t!("appmenu-forward"), "Alt+Right", false),
        item(t!("appmenu-open-parent"), "Alt+Up", true),
        sep.clone(),
        item(t!("appmenu-home"), "Alt+Home", true),
        item(t!("appmenu-file-system"), "", true),
        item(t!("appmenu-recent"), "", true),
        item(t!("appmenu-trash"), "", true),
        sep.clone(),
        item(t!("appmenu-location"), "Ctrl+L", true),
        item(t!("appmenu-search-for-files"), "Ctrl+F", true),
    ];
    let marks = vec![item(t!("appmenu-add-to-bookmarks"), "Ctrl+D", true), sep.clone(), item(t!("appmenu-documents"), "", true), item(t!("appmenu-projects"), "", true), item(t!("appmenu-photos"), "", true)];
    let help = vec![item(t!("appmenu-keyboard-shortcuts"), "F1", true), sep, item(t!("appmenu-about-rivet"), "", true)];
    [(t!("appmenu-file"), file), (t!("appmenu-edit"), edit), (t!("appmenu-view"), view), (t!("appmenu-go"), go), (t!("appmenu-bookmarks"), marks), (t!("appmenu-help"), help)].into_iter().map(|(label, children)| MenuItem { children, ..item(label, "", true) }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reg(sender: &str, pid: Option<u32>, program: &str, order: u64) -> Reg {
        Reg { sender: sender.into(), window: 0, path: "/MenuBar".into(), pid, program: program.into(), order }
    }

    #[test]
    fn the_focused_process_newest_first() {
        let regs = [reg(":1.1", Some(10), "rivet-files", 1), reg(":1.2", Some(20), "rivet-edit", 2), reg(":1.3", Some(20), "rivet-edit", 3)];
        assert_eq!(matched(&regs, Some(10), "rivet-files").map(|r| r.sender.as_str()), Some(":1.1"));
        assert_eq!(matched(&regs, Some(20), "").map(|r| r.sender.as_str()), Some(":1.3"));
        assert_eq!(matched(&regs, Some(30), "rivet-edit"), None);
        // No process from the compositor: by program name.
        assert_eq!(matched(&regs, None, "rivet-edit").map(|r| r.sender.as_str()), Some(":1.3"));
        assert_eq!(matched(&regs, None, "io.github.rivetsoft.rivet-edit").map(|r| r.sender.as_str()), Some(":1.3"));
        assert_eq!(matched(&regs, None, ""), None);
    }
}
