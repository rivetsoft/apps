//! Rivet Lockbox, Rivetsoft's keyring, from the shell's side. Three parts:
//!
//! - The prompter: the shell registers with the daemon (`RegisterPrompter`) whenever it's on
//!   the session bus, and draws its password questions in the same dialog as polkit's. The
//!   daemon calls `org.rivetsoft.Lockbox1.Prompter.Ask` with the question and a pipe; the
//!   answer goes into the pipe, never onto the bus. Only the daemon may ask.
//! - The lock screen: it says when the screen locks (`ScreenLocked`), and hands the password
//!   PAM accepted to `UnlockWithPassword` through a pipe, so the login collection unlocks too.
//! - Settings' Passwords page: a Secret Service client of the daemon, by its own name, so it
//!   reaches Rivet Lockbox even when another keyring answers as the Secret Service.
//!
//! The prompter and the lock screen never start the daemon; the Passwords page does, as an app
//! asking for a password would.

use rivet_i18n::t;
use std::collections::{HashMap, VecDeque};
use std::io::Write;

use zbus::blocking::Connection;
use zbus::zvariant::{ObjectPath, OwnedObjectPath, OwnedValue};

pub const NAME: &str = "org.rivetsoft.Lockbox1";
const PATH: &str = "/org/rivetsoft/Lockbox1";
const PROMPTER_IFACE: &str = "org.rivetsoft.Lockbox1.Prompter";
const AGENT_PATH: &str = "/org/rivet/Shell/KeyringPrompter";
const BASE: &str = "/org/freedesktop/secrets";
const SERVICE: &str = "org.freedesktop.Secret.Service";
const COLLECTION: &str = "org.freedesktop.Secret.Collection";
const ITEM: &str = "org.freedesktop.Secret.Item";
const PROMPT: &str = "org.freedesktop.Secret.Prompt";

/// Whether the daemon is on the bus, without starting it.
fn running(c: &Connection) -> bool {
    let Ok(dbus) = zbus::blocking::fdo::DBusProxy::new(c) else { return false };
    zbus::names::BusName::try_from(NAME).is_ok_and(|n| dbus.name_has_owner(n).unwrap_or(false))
}

/// Overwrites a string before it's let go, as far as a String allows.
fn wipe(s: &mut String) {
    // SAFETY: zero bytes are valid UTF-8.
    unsafe { s.as_bytes_mut() }.iter_mut().for_each(|b| *b = 0);
    s.clear();
}

// ---- the prompter

/// What the agent's thread tells the shell (through `Agent::on_event`).
pub enum Event {
    Ask(Question),
    /// The app no longer wants this one answered.
    Cancel(String),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Unlock,
    Create,
    Change,
}

/// One question from the daemon, and the pipe its answer goes into.
pub struct Question {
    /// The prompt's object path.
    id: String,
    kind: Kind,
    collection: String,
    app: String,
    wrong: bool,
    reply: std::fs::File,
}

/// Which password the dialog asks for now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Step {
    Current,
    New,
    Again,
}

struct Current {
    q: Question,
    step: Step,
    /// The new password typed once, kept to compare with the second time.
    new: String,
    /// The current password, for a change.
    old: String,
    view: crate::polkit::View,
}

impl Drop for Current {
    fn drop(&mut self) {
        wipe(&mut self.new);
        wipe(&mut self.old);
    }
}

pub struct Agent {
    queue: VecDeque<Question>,
    current: Option<Current>,
    round: u64,
}

impl Agent {
    /// Listens on the session bus, and registers with the daemon now if it's running and each
    /// time it starts. `send` gets each event (from other threads); hand them back through
    /// `on_event` on the shell's own thread.
    pub fn start(send: impl Fn(Event) + Send + Sync + 'static) -> Result<Agent, String> {
        let conn = Connection::session().map_err(|e| format!("no session bus ({e})"))?;
        // Listening before registering, so the first question isn't missed.
        let calls = zbus::blocking::MessageIterator::from(&conn);
        let c = conn.clone();
        std::thread::Builder::new().name("rivet-shell keyring".into()).spawn(move || listen(&c, calls, &send)).map_err(|e| e.to_string())?;
        std::thread::Builder::new().name("rivet-shell keyring watch".into()).spawn(move || watch(&conn)).map_err(|e| e.to_string())?;
        Ok(Agent { queue: VecDeque::new(), current: None, round: 1 << 32 })
    }

    /// What the dialog shows now (None: nothing is being asked).
    pub fn view(&self) -> Option<crate::polkit::View> {
        self.current.as_ref().map(|c| c.view.clone())
    }

    /// Takes an event in. True when what the dialog shows changed.
    pub fn on_event(&mut self, e: Event) -> bool {
        match e {
            Event::Ask(q) => {
                self.queue.push_back(q);
                self.next()
            }
            Event::Cancel(id) => {
                self.queue.retain(|q| q.id != id);
                if self.current.as_ref().is_some_and(|c| c.q.id == id) {
                    self.current = None;
                    self.next();
                    return true;
                }
                false
            }
        }
    }

    /// What was typed for the step showing.
    pub fn answer(&mut self, text: &str) {
        let Some(c) = self.current.as_mut() else { return };
        match (c.q.kind, c.step) {
            (Kind::Change, Step::Current) => {
                c.old = text.to_string();
                self.step(Step::New, None);
            }
            (_, Step::Current) => self.finish(text, None),
            (_, Step::New) => {
                c.new = text.to_string();
                self.step(Step::Again, None);
            }
            (_, Step::Again) if text != c.new => {
                wipe(&mut c.new);
                self.step(Step::New, Some(t!("keyring-the-passwords-didnt-match").to_string()));
            }
            (Kind::Change, Step::Again) => {
                let old = std::mem::take(&mut c.old);
                self.finish(&old, Some(text));
                let mut old = old;
                wipe(&mut old);
            }
            (_, Step::Again) => self.finish(text, None),
        }
    }

    /// The person said no (Cancel, Esc): the pipe closes unanswered, which the daemon takes as
    /// dismissed.
    pub fn cancel(&mut self) {
        self.current = None;
        self.next();
    }

    /// Writes the answer and closes the pipe.
    fn finish(&mut self, password: &str, new_password: Option<&str>) {
        let Some(mut c) = self.current.take() else { return };
        let mut line = match new_password {
            Some(n) => serde_json::json!({ "password": password, "new_password": n }),
            None => serde_json::json!({ "password": password }),
        }
        .to_string();
        line.push('\n');
        let _ = c.q.reply.write_all(line.as_bytes());
        wipe(&mut line);
        drop(c);
        self.next();
    }

    fn step(&mut self, step: Step, note: Option<String>) {
        self.round += 1;
        let round = self.round;
        let Some(c) = self.current.as_mut() else { return };
        c.step = step;
        c.view.round = round;
        c.view.prompt = Some(prompt_words(step).to_string());
        c.view.button = Some(button_words(c.q.kind, step).to_string());
        c.view.note = note.map(|n| (n, true));
    }

    /// Shows the next question waiting, when none is showing.
    fn next(&mut self) -> bool {
        if self.current.is_some() {
            return false;
        }
        let Some(q) = self.queue.pop_front() else { return false };
        let step = if q.kind == Kind::Create { Step::New } else { Step::Current };
        let view = crate::polkit::View { title: Some(title(q.kind, &q.collection)), message: message(q.kind, &q.app), ..Default::default() };
        let note = q.wrong.then(|| t!("keyring-wrong-password-try-again").to_string());
        self.current = Some(Current { q, step, new: String::new(), old: String::new(), view });
        self.step(step, note);
        true
    }
}

fn title(kind: Kind, collection: &str) -> String {
    match kind {
        Kind::Unlock => t!("keyring-unlock-collection", collection = collection),
        Kind::Create => t!("keyring-choose-a-password-for-collection", collection = collection),
        Kind::Change => t!("keyring-change-the-password-for-collection", collection = collection),
    }
}

fn message(kind: Kind, app: &str) -> String {
    match (kind, app.is_empty()) {
        (Kind::Unlock, false) => t!("keyring-app-wants-to-use-your-saved-passwords", app = app),
        (Kind::Unlock, true) => t!("keyring-an-app-wants-to-use-your-saved-passwords").to_string(),
        (Kind::Create, _) => t!("keyring-use-your-login-password-to-unlock-it-when-you-log-in").to_string(),
        (Kind::Change, _) => t!("keyring-apps-keep-their-saved-passwords").to_string(),
    }
}

fn prompt_words(step: Step) -> &'static str {
    match step {
        Step::Current => t!("keyring-password"),
        Step::New => t!("keyring-new-password"),
        Step::Again => t!("keyring-new-password-again"),
    }
}

fn button_words(kind: Kind, step: Step) -> &'static str {
    match (kind, step) {
        (Kind::Unlock, _) => t!("keyring-unlock"),
        (Kind::Change, Step::Again) => t!("keyring-change"),
        (Kind::Create, Step::Again) => t!("keyring-create"),
        _ => t!("keyring-next"),
    }
}

type AskBody = (String, String, String, String, bool, zbus::zvariant::OwnedFd);

/// The daemon's calls, on a thread: each becomes an event. Only the daemon is listened to, so
/// no other program can put a password dialog on the screen.
fn listen(conn: &Connection, calls: zbus::blocking::MessageIterator, send: &(dyn Fn(Event) + Send + Sync)) {
    for msg in calls {
        let Ok(msg) = msg else { break };
        let h = msg.header();
        if h.message_type() != zbus::message::Type::MethodCall || h.path().map(|p| p.as_str()) != Some(AGENT_PATH) {
            continue;
        }
        let from = h.sender().map(|s| s.to_string()).unwrap_or_default();
        let daemon: String = conn.call_method(Some("org.freedesktop.DBus"), "/org/freedesktop/DBus", Some("org.freedesktop.DBus"), "GetNameOwner", &(NAME,)).ok().and_then(|m| m.body().deserialize().ok()).unwrap_or_default();
        if from.is_empty() || from != daemon {
            let _ = conn.reply_error(&h, "org.freedesktop.DBus.Error.AccessDenied", &"Only Rivet Lockbox may ask");
            continue;
        }
        match (h.interface().map(|i| i.as_str()), h.member().map(|m| m.as_str())) {
            (Some(PROMPTER_IFACE), Some("Ask")) => match msg.body().deserialize::<AskBody>() {
                Ok((id, kind, collection, app, wrong, fd)) => {
                    let kind = match kind.as_str() {
                        "unlock" => Some(Kind::Unlock),
                        "create" => Some(Kind::Create),
                        "change" => Some(Kind::Change),
                        _ => None,
                    };
                    let _ = conn.reply(&h, &());
                    // An unknown question is left unanswered: the pipe closes, a dismissal.
                    if let Some(kind) = kind {
                        let reply = std::fs::File::from(std::os::fd::OwnedFd::from(fd));
                        send(Event::Ask(Question { id, kind, collection, app, wrong, reply }));
                    }
                }
                Err(e) => {
                    let _ = conn.reply_error(&h, "org.freedesktop.DBus.Error.InvalidArgs", &e.to_string());
                }
            },
            (Some(PROMPTER_IFACE), Some("Cancel")) => {
                if let Ok(id) = msg.body().deserialize::<String>() {
                    send(Event::Cancel(id));
                }
                let _ = conn.reply(&h, &());
            }
            _ => {
                let _ = conn.reply_error(&h, "org.freedesktop.DBus.Error.UnknownMethod", &"No such method");
            }
        }
    }
}

/// Registers with the daemon now if it's running, and again each time it starts.
fn watch(conn: &Connection) {
    let Ok(dbus) = zbus::blocking::fdo::DBusProxy::new(conn) else { return };
    let Ok(changes) = dbus.receive_name_owner_changed_with_args(&[(0, NAME)]) else { return };
    if running(conn) {
        register(conn);
    }
    for change in changes {
        if change.args().is_ok_and(|a| a.new_owner().is_some()) {
            register(conn);
        }
    }
}

fn register(conn: &Connection) {
    let Ok(path) = ObjectPath::try_from(AGENT_PATH) else { return };
    if let Err(e) = conn.call_method(Some(NAME), PATH, Some(NAME), "RegisterPrompter", &(path,)) {
        eprintln!("rivet-shell: keyring prompt: {e}");
    }
}

// ---- the lock screen

/// The screen locked: the daemon locks the keyring too when the person asked for that.
pub fn screen_locked() {
    std::thread::spawn(|| {
        let Ok(c) = Connection::session() else { return };
        if running(&c) {
            let _ = c.call_method(Some(NAME), PATH, Some(NAME), "ScreenLocked", &());
        }
    });
}

/// The lock screen accepted `password`: the login collection unlocks with it, if it's the
/// keyring's password too. Sent without waiting for the answer, so unlocking the screen
/// doesn't wait on the keyring.
pub fn unlock_with(password: &str) {
    let Ok(c) = Connection::session() else { return };
    if !running(&c) {
        return;
    }
    let Ok((read, mut write)) = std::io::pipe() else { return };
    // At most 4 KiB, well inside a pipe's buffer.
    if password.len() > 4096 || write.write_all(password.as_bytes()).is_err() {
        return;
    }
    drop(write);
    let fd = zbus::zvariant::OwnedFd::from(std::os::fd::OwnedFd::from(read));
    let msg = zbus::Message::method_call(PATH, "UnlockWithPassword").and_then(|b| b.destination(NAME)?.interface(NAME)?.with_flags(zbus::message::Flags::NoReplyExpected)?.build(&(fd,)));
    if let Ok(m) = msg {
        let _ = c.send(&m);
    }
}

// ---- Settings' Passwords page

/// Whether Rivet Lockbox is here: installed, or running.
pub fn installed() -> bool {
    crate::browser::on_path("rivet-lockbox").is_some() || Connection::session().is_ok_and(|c| running(&c))
}

/// What the daemon says about itself.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Status {
    /// Whether the daemon is running at all.
    pub running: bool,
    /// Whether it answers as the Secret Service.
    pub serving: bool,
    /// The program that does when it doesn't.
    pub other: String,
    pub collections: Vec<Collection>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Collection {
    pub id: String,
    pub label: String,
    pub locked: bool,
    /// Its passwords, while unlocked.
    pub items: Vec<Item>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Item {
    pub path: String,
    pub label: String,
    /// The app or service it's for, where its attributes say.
    pub app: String,
    /// The account or user name, where its attributes say.
    pub account: String,
    /// Seconds since 1970.
    pub modified: u64,
}

/// Everything the page shows. Starts the daemon when it's installed and not running, as an
/// app asking for a password would.
pub fn read() -> Status {
    let Ok(c) = Connection::session() else { return Status::default() };
    let Ok(m) = c.call_method(Some(NAME), PATH, Some(NAME), "Status", &()) else { return Status::default() };
    let Ok((serving, other, cols)) = m.body().deserialize::<(bool, String, Vec<(String, String, bool)>)>() else { return Status::default() };
    let collections = cols.into_iter().filter(|(id, _, _)| id != "session").map(|(id, label, locked)| Collection { items: if locked { Vec::new() } else { items(&c, &id) }, id, label, locked }).collect();
    Status { running: true, serving, other, collections }
}

fn get_all(c: &Connection, path: &str, iface: &str) -> HashMap<String, OwnedValue> {
    c.call_method(Some(NAME), path, Some("org.freedesktop.DBus.Properties"), "GetAll", &(iface,)).ok().and_then(|m| m.body().deserialize().ok()).unwrap_or_default()
}

fn items(c: &Connection, id: &str) -> Vec<Item> {
    let props = get_all(c, &format!("{BASE}/collection/{id}"), COLLECTION);
    let paths: Vec<OwnedObjectPath> = props.get("Items").and_then(|v| v.try_clone().ok()).and_then(|v| v.try_into().ok()).unwrap_or_default();
    let mut out: Vec<Item> = paths
        .iter()
        .map(|p| {
            let props = get_all(c, p.as_str(), ITEM);
            let label: String = props.get("Label").and_then(|v| v.try_clone().ok()).and_then(|v| v.try_into().ok()).unwrap_or_default();
            let modified: u64 = props.get("Modified").and_then(|v| v.try_clone().ok()).and_then(|v| v.try_into().ok()).unwrap_or_default();
            let attrs: HashMap<String, String> = props.get("Attributes").and_then(|v| v.try_clone().ok()).and_then(|v| v.try_into().ok()).unwrap_or_default();
            let (app, account) = describe(&attrs);
            Item { path: p.to_string(), label, app, account, modified }
        })
        .collect();
    out.sort_by_key(|i| i.label.to_lowercase());
    out
}

/// Who a password is for, from its attributes: the app or service, and the account.
fn describe(attrs: &HashMap<String, String>) -> (String, String) {
    let first = |keys: &[&str]| keys.iter().find_map(|k| attrs.get(*k).filter(|v| !v.is_empty()).cloned()).unwrap_or_default();
    let mut app = first(&["app_id", "application", "service", "server", "host", "domain", "origin_url", "url"]);
    if app.is_empty() {
        // The schema's last part: org.gnome.keyring.NetworkPassword says NetworkPassword.
        app = attrs.get("xdg:schema").and_then(|s| s.rsplit('.').next()).unwrap_or_default().to_string();
    }
    (app, first(&["account", "user", "username", "username_value", "login", "email"]))
}

/// Calls Prompt on what a call gave back, when it's a prompt. The dialog it opens is the
/// shell's own.
fn prompt(c: &Connection, path: &str) {
    if path != "/" && !path.is_empty() {
        let _ = c.call_method(Some(NAME), path, Some(PROMPT), "Prompt", &("",));
    }
}

/// Asks to unlock a collection, which brings up the password dialog.
pub fn unlock(id: &str) -> Result<(), String> {
    let c = Connection::session().map_err(|e| e.to_string())?;
    let p = ObjectPath::try_from(format!("{BASE}/collection/{id}")).map_err(|e| e.to_string())?;
    let m = c.call_method(Some(NAME), BASE, Some(SERVICE), "Unlock", &(vec![p],)).map_err(|e| e.to_string())?;
    let (_, prompt_path): (Vec<OwnedObjectPath>, OwnedObjectPath) = m.body().deserialize().map_err(|e| e.to_string())?;
    prompt(&c, prompt_path.as_str());
    Ok(())
}

/// Copies every password from the keyring that answers now into Rivet Lockbox, asking for
/// that keyring's password through its own window: (added, already here).
pub fn import() -> Result<(u32, u32), String> {
    let c = Connection::session().map_err(|e| e.to_string())?;
    let m = c.call_method(Some(NAME), PATH, Some(NAME), "Import", &()).map_err(|e| match e {
        zbus::Error::MethodError(_, Some(why), _) => why,
        e => e.to_string(),
    })?;
    m.body().deserialize().map_err(|e| e.to_string())
}

/// Locks every collection.
pub fn lock_all() -> Result<(), String> {
    let c = Connection::session().map_err(|e| e.to_string())?;
    c.call_method(Some(NAME), PATH, Some(NAME), "Lock", &()).map(|_| ()).map_err(|e| e.to_string())
}

/// Asks for a collection's password and a new one, in the dialog.
pub fn change_password(id: &str) -> Result<(), String> {
    let c = Connection::session().map_err(|e| e.to_string())?;
    let m = c.call_method(Some(NAME), PATH, Some(NAME), "ChangePassword", &(id,)).map_err(|e| e.to_string())?;
    let p: OwnedObjectPath = m.body().deserialize().map_err(|e| e.to_string())?;
    prompt(&c, p.as_str());
    Ok(())
}

/// Deletes a saved password.
pub fn delete(item: &str) -> Result<(), String> {
    let c = Connection::session().map_err(|e| e.to_string())?;
    let m = c.call_method(Some(NAME), item, Some(ITEM), "Delete", &()).map_err(|e| e.to_string())?;
    let p: OwnedObjectPath = m.body().deserialize().map_err(|e| e.to_string())?;
    prompt(&c, p.as_str());
    Ok(())
}

/// A saved password, read through a session of its own that closes after. None when it's
/// locked, gone or not text.
pub fn secret(item: &str) -> Option<String> {
    if !item.starts_with(BASE) {
        return None;
    }
    let c = Connection::session().ok()?;
    let m = c.call_method(Some(NAME), BASE, Some(SERVICE), "OpenSession", &("plain", zbus::zvariant::Value::from(""))).ok()?;
    let (_, session): (OwnedValue, OwnedObjectPath) = m.body().deserialize().ok()?;
    let got = c.call_method(Some(NAME), item, Some(ITEM), "GetSecret", &(&session,));
    let _ = c.call_method(Some(NAME), session.as_str(), Some("org.freedesktop.Secret.Session"), "Close", &());
    let (_, _, mut value, _): (OwnedObjectPath, Vec<u8>, Vec<u8>, String) = got.ok()?.body().deserialize().ok()?;
    let text = String::from_utf8(value.clone()).ok();
    value.iter_mut().for_each(|b| *b = 0);
    text
}

/// Settings' switches, in the daemon's settings file: (lock when the screen locks, lock before
/// suspend). Both are on until turned off.
pub fn settings() -> (bool, bool) {
    switches(&settings_path().and_then(|p| std::fs::read_to_string(p).ok()).unwrap_or_default())
}

fn switches(text: &str) -> (bool, bool) {
    let get = |key: &str| !text.lines().any(|l| l.split_once('=').is_some_and(|(k, v)| k.trim() == key && v.trim() == "false"));
    (get("lock_with_screen"), get("lock_on_suspend"))
}

/// Writes the switches and tells the daemon to read them again.
pub fn set_settings(with_screen: bool, on_suspend: bool) -> Result<(), String> {
    let path = settings_path().ok_or("no home folder")?;
    let text = with_switches(&std::fs::read_to_string(&path).unwrap_or_default(), with_screen, on_suspend);
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    std::fs::write(&path, text).map_err(|e| e.to_string())?;
    if let Ok(c) = Connection::session()
        && running(&c)
    {
        let _ = c.call_method(Some(NAME), PATH, Some(NAME), "Reload", &());
    }
    Ok(())
}

/// The settings file's text with the switches set, and every other line kept.
fn with_switches(old: &str, with_screen: bool, on_suspend: bool) -> String {
    let mut text: String = old.lines().filter(|l| !l.split_once('=').is_some_and(|(k, _)| matches!(k.trim(), "lock_with_screen" | "lock_on_suspend"))).map(|l| format!("{l}\n")).collect();
    text.push_str(&format!("lock_with_screen={with_screen}\nlock_on_suspend={on_suspend}\n"));
    text
}

fn settings_path() -> Option<std::path::PathBuf> {
    let config = std::env::var_os("XDG_CONFIG_HOME").map(std::path::PathBuf::from).filter(|p| p.is_absolute()).or_else(|| std::env::var_os("HOME").map(|h| std::path::Path::new(&h).join(".config")))?;
    Some(config.join("rivet-lockbox").join("settings"))
}

/// Made-up passwords, for pictures.
pub fn demo() -> Status {
    let item = |label: &str, app: &str, account: &str, days: u64| Item { path: String::new(), label: label.into(), app: app.into(), account: account.into(), modified: 1_798_000_000 - days * 86_400 };
    Status {
        running: true,
        serving: true,
        other: String::new(),
        collections: vec![Collection {
            id: "login".into(),
            label: "Login".into(),
            locked: false,
            items: vec![item("FTP: studio files", "rivet-ftp", "sam", 2), item("Mail: sam@example.com", "rivet-mail", "sam@example.com", 9), item("Home Wi-Fi", "NetworkPassword", "", 40), item("Nextcloud", "nextcloud", "sam", 120)],
        }],
    }
}

/// A made-up question, for pictures.
pub fn demo_view() -> crate::polkit::View {
    crate::polkit::View { title: Some(title(Kind::Unlock, "Login")), message: message(Kind::Unlock, "Rivet FTP"), prompt: Some(prompt_words(Step::Current).into()), button: Some(button_words(Kind::Unlock, Step::Current).into()), round: 1, ..Default::default() }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn agent() -> Agent {
        Agent { queue: VecDeque::new(), current: None, round: 0 }
    }

    fn ask(a: &mut Agent, kind: Kind) -> std::io::PipeReader {
        let (read, write) = std::io::pipe().unwrap();
        let reply = std::fs::File::from(std::os::fd::OwnedFd::from(write));
        a.on_event(Event::Ask(Question { id: "/p1".into(), kind, collection: "Login".into(), app: String::new(), wrong: false, reply }));
        read
    }

    fn answer(r: std::io::PipeReader) -> String {
        std::io::read_to_string(r).unwrap()
    }

    #[test]
    fn unlock_asks_once() {
        let mut a = agent();
        let r = ask(&mut a, Kind::Unlock);
        assert!(a.view().is_some());
        a.answer("hunter2");
        assert!(a.view().is_none());
        assert_eq!(answer(r), "{\"password\":\"hunter2\"}\n");
    }

    #[test]
    fn a_new_password_is_typed_twice() {
        let mut a = agent();
        let r = ask(&mut a, Kind::Create);
        a.answer("one");
        a.answer("two");
        let v = a.view().unwrap();
        assert!(v.note.is_some_and(|(_, bad)| bad), "a mismatch says so");
        a.answer("three");
        a.answer("three");
        assert!(a.view().is_none());
        assert_eq!(answer(r), "{\"password\":\"three\"}\n");
    }

    #[test]
    fn a_change_asks_for_the_old_one_first() {
        let mut a = agent();
        let r = ask(&mut a, Kind::Change);
        a.answer("old");
        a.answer("new");
        a.answer("new");
        let got: serde_json::Value = serde_json::from_str(&answer(r)).unwrap();
        assert_eq!(got, serde_json::json!({ "password": "old", "new_password": "new" }));
    }

    #[test]
    fn cancelled_or_dismissed_closes_the_pipe_unanswered() {
        let mut a = agent();
        let r = ask(&mut a, Kind::Unlock);
        a.cancel();
        assert_eq!(answer(r), "");
        let r = ask(&mut a, Kind::Unlock);
        assert!(a.on_event(Event::Cancel("/p1".into())));
        assert!(a.view().is_none());
        assert_eq!(answer(r), "");
    }

    #[test]
    fn who_a_password_is_for() {
        let attrs = |pairs: &[(&str, &str)]| pairs.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect::<HashMap<_, _>>();
        assert_eq!(describe(&attrs(&[("service", "rivet-ftp"), ("account", "sam")])), ("rivet-ftp".into(), "sam".into()));
        assert_eq!(describe(&attrs(&[("xdg:schema", "org.gnome.keyring.NetworkPassword"), ("user", "me")])), ("NetworkPassword".into(), "me".into()));
        assert_eq!(describe(&attrs(&[])), (String::new(), String::new()));
    }

    #[test]
    fn settings_keep_what_they_dont_know() {
        assert_eq!(switches(""), (true, true));
        let text = with_switches("future=1\nlock_on_suspend=true\n", false, true);
        assert_eq!(switches(&text), (false, true));
        assert!(text.contains("future=1") && text.matches("lock_on_suspend").count() == 1, "{text}");
    }
}
