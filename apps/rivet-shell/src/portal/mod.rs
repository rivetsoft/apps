//! `rivet-shell portal`: Rivet Shell's backend for xdg-desktop-portal, the questions apps that
//! aren't Rivet's ask the desktop. Softcore's own backend (`softcore portal`) shares the screen,
//! takes screenshots and says how the desktop looks; Rivet Files picks files; this one asks
//! the rest, in windows drawn in Rivet's look:
//!
//! - `org.freedesktop.impl.portal.Access`: may this app do something (take a screenshot
//!   without asking, set the wallpaper, use the camera)?
//! - `org.freedesktop.impl.portal.AppChooser`: which app opens this file or link?
//! - `org.freedesktop.impl.portal.Account`: may this app have your name and picture?
//! - `org.freedesktop.impl.portal.DynamicLauncher`: add this app or web app to your apps?
//! - `org.freedesktop.impl.portal.Print`: which printer, how many copies, which pages; then the
//!   file the app drew goes to CUPS with `lp` (`print.rs`, and the queues from `printers.rs`,
//!   which Settings' Printers page uses too).
//!
//! The session bus starts it when the portal first asks (its .service file), and it goes after
//! a while with nothing asked. Each question is a window of its own: a `rivet-shell
//! portal-dialog` process (`dialog.rs`), told what to ask on standard input as one line of
//! JSON and answering on standard output, so a question that never comes back costs one
//! process, never the service. A request's `Close` (the app gave up) closes its window.

pub mod ask;
pub mod dialog;
pub mod print;

use std::collections::HashMap;
use std::io::Write;
use std::path::PathBuf;
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use serde_json::{Value as Json, json};
use zbus::zvariant::{OwnedObjectPath, OwnedValue, Value};

pub const BUS_NAME: &str = "org.freedesktop.impl.portal.desktop.rivetshell";
const PATH: &str = "/org/freedesktop/portal/desktop";
/// Go when nothing has been asked for this long (the bus starts it again when needed).
const IDLE_EXIT: Duration = Duration::from_secs(10 * 60);

pub const RESPONSE_OK: u32 = 0;
pub const RESPONSE_CANCELLED: u32 = 1;
pub const RESPONSE_OTHER: u32 = 2;

pub type Dict = HashMap<String, OwnedValue>;

/// A window on screen: its process, and its standard input for changes to the question.
struct Open {
    pid: u32,
    input: Option<ChildStdin>,
}

#[derive(Clone, Default)]
pub struct Shared {
    /// Questions on screen, by their request's path.
    open: Arc<Mutex<HashMap<String, Open>>>,
    last_used: Arc<Mutex<Option<Instant>>>,
    /// Print settings chosen in PreparePrint, by the token the app brings back to Print.
    tokens: Arc<Mutex<HashMap<u32, print::Job>>>,
    /// The program that asks, for tests: this one's `portal-dialog` otherwise.
    asker: Option<Arc<PathBuf>>,
}

impl Shared {
    fn touch(&self) {
        *self.last_used.lock().unwrap_or_else(|e| e.into_inner()) = Some(Instant::now());
    }

    fn busy(&self) -> bool {
        !self.open.lock().unwrap_or_else(|e| e.into_inner()).is_empty()
    }

    fn idle(&self) -> bool {
        self.last_used.lock().unwrap_or_else(|e| e.into_inner()).is_some_and(|t| t.elapsed() > IDLE_EXIT)
    }

    /// Tell the window for `handle` something more (new choices), if it's still open.
    fn tell(&self, handle: &str, line: &Json) {
        if let Some(open) = self.open.lock().unwrap_or_else(|e| e.into_inner()).get_mut(handle)
            && let Some(input) = open.input.as_mut()
        {
            let _ = writeln!(input, "{line}");
        }
    }

    /// Ask `question` in a window and wait for the answer, with `handle`'s Request object
    /// served meanwhile so the app can call it off. Gives the portal's response number, and
    /// the window's answer when there is one.
    pub async fn ask(&self, conn: &zbus::Connection, handle: &OwnedObjectPath, question: Json) -> (u32, Json) {
        self.touch();
        let key = handle.as_str().to_string();
        let server = conn.object_server();
        let _ = server.at(handle.clone(), RequestObject { shared: self.clone(), handle: key.clone() }).await;
        let answer = match self.start(&key, &question) {
            Some(child) => finish(child).await,
            None => None,
        };
        let _ = server.remove::<RequestObject, _>(handle.clone()).await;
        self.open.lock().unwrap_or_else(|e| e.into_inner()).remove(&key);
        self.touch();
        match answer {
            None => (RESPONSE_OTHER, Json::Null),
            Some(a) if a.get("answer").and_then(Json::as_str) == Some("yes") => (RESPONSE_OK, a),
            Some(_) => (RESPONSE_CANCELLED, Json::Null),
        }
    }

    fn start(&self, key: &str, question: &Json) -> Option<Child> {
        let mut command = match &self.asker {
            Some(p) => Command::new(p.as_path()),
            None => {
                let mut c = Command::new(own_program());
                c.arg("portal-dialog");
                c
            }
        };
        let mut child = command.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::inherit()).spawn().ok()?;
        let mut input = child.stdin.take();
        if let Some(i) = input.as_mut() {
            let _ = writeln!(i, "{question}");
        }
        self.open.lock().unwrap_or_else(|e| e.into_inner()).insert(key.to_string(), Open { pid: child.id(), input });
        Some(child)
    }
}

/// Wait for a window without holding up the bus, and read its answer: one line of JSON. None
/// when it couldn't be waited for or said nothing that can be read.
async fn finish(mut child: Child) -> Option<Json> {
    use std::io::Read;
    let reader = child.stdout.take().map(|mut out| {
        std::thread::spawn(move || {
            let mut text = String::new();
            let _ = out.read_to_string(&mut text);
            text
        })
    });
    loop {
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) => async_io::Timer::after(Duration::from_millis(80)).await,
            Err(_) => return None,
        };
    }
    let text = reader.and_then(|r| r.join().ok()).unwrap_or_default();
    // A window closed by its title bar, or stopped by Close, says nothing: cancelled.
    Some(text.lines().rev().find_map(|l| serde_json::from_str(l).ok()).unwrap_or(json!({ "answer": "no" })))
}

/// This program (or the AppImage it came from): the one the service was started with comes
/// first, since an update replaces its file while it runs and `current_exe` then points at
/// the old, deleted one.
fn own_program() -> PathBuf {
    if let (Some(img), Some(dir)) = (std::env::var_os("APPIMAGE"), std::env::var_os("APPDIR"))
        && std::env::current_exe().is_ok_and(|e| e.starts_with(&dir))
    {
        return PathBuf::from(img);
    }
    if let Some(arg0) = std::env::args_os().next().map(PathBuf::from)
        && arg0.is_absolute()
        && arg0.is_file()
    {
        return arg0;
    }
    match std::env::current_exe() {
        Ok(e) => {
            let s = e.to_string_lossy();
            PathBuf::from(s.strip_suffix(" (deleted)").unwrap_or(&s).to_string())
        }
        Err(_) => PathBuf::from("rivet-shell"),
    }
}

/// The per-request object the portal calls `Close` on when the app gives up.
struct RequestObject {
    shared: Shared,
    handle: String,
}

#[zbus::interface(name = "org.freedesktop.impl.portal.Request")]
impl RequestObject {
    async fn close(&self) {
        if let Some(open) = self.shared.open.lock().unwrap_or_else(|e| e.into_inner()).get(&self.handle) {
            // SAFETY: plain kill(2) on a window process this service started.
            unsafe {
                libc::kill(open.pid as i32, libc::SIGTERM);
            }
        }
    }
}

/// Run `work` on a thread of its own (it runs programs and waits) without holding up the bus.
async fn off_thread<T: Send + 'static>(work: impl FnOnce() -> T + Send + 'static) -> Option<T> {
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let _ = tx.send(work());
    });
    loop {
        match rx.try_recv() {
            Ok(v) => return Some(v),
            Err(std::sync::mpsc::TryRecvError::Disconnected) => return None,
            Err(std::sync::mpsc::TryRecvError::Empty) => async_io::Timer::after(Duration::from_millis(50)).await,
        };
    }
}

pub fn get<T>(o: &Dict, key: &str) -> Option<T>
where
    T: TryFrom<OwnedValue>,
{
    o.get(key)?.try_clone().ok()?.try_into().ok()
}

pub fn owned(v: Value<'_>) -> OwnedValue {
    v.try_to_owned().expect("a value with no file descriptors can be kept")
}

// ------------------------------------------------------------------ Access

struct Access {
    shared: Shared,
}

#[zbus::interface(name = "org.freedesktop.impl.portal.Access")]
impl Access {
    #[allow(clippy::too_many_arguments)]
    async fn access_dialog(&self, #[zbus(connection)] conn: &zbus::Connection, handle: OwnedObjectPath, app_id: String, _parent_window: String, title: String, subtitle: String, body: String, options: Dict) -> (u32, Dict) {
        let choices: Vec<ask::AccessChoice> = get(&options, "choices").unwrap_or_default();
        let question = ask::access(&app_id, &title, &subtitle, &body, get(&options, "grant_label"), get(&options, "deny_label"), get(&options, "icon"), &choices);
        let (response, answer) = self.shared.ask(conn, &handle, question).await;
        let mut results = Dict::new();
        if response == RESPONSE_OK {
            let chosen = ask::chosen(&answer, &choices);
            results.insert("choices".into(), owned(Value::from(chosen)));
        }
        (response, results)
    }
}

// ------------------------------------------------------------------ AppChooser

struct AppChooser {
    shared: Shared,
}

#[zbus::interface(name = "org.freedesktop.impl.portal.AppChooser")]
impl AppChooser {
    async fn choose_application(&self, #[zbus(connection)] conn: &zbus::Connection, handle: OwnedObjectPath, app_id: String, _parent_window: String, choices: Vec<String>, options: Dict) -> (u32, Dict) {
        let question = ask::apps(&app_id, &choices, get(&options, "last_choice"), get(&options, "content_type"), get(&options, "uri"), get(&options, "filename"));
        let (response, answer) = self.shared.ask(conn, &handle, question).await;
        let mut results = Dict::new();
        match answer.get("choice").and_then(Json::as_str) {
            Some(choice) if response == RESPONSE_OK => {
                results.insert("choice".into(), owned(Value::from(choice.to_string())));
            }
            _ if response == RESPONSE_OK => return (RESPONSE_CANCELLED, results),
            _ => {}
        }
        (response, results)
    }

    /// Apps installed while the question is open.
    async fn update_choices(&self, handle: OwnedObjectPath, choices: Vec<String>) {
        self.shared.tell(handle.as_str(), &json!({ "choices": choices }));
    }
}

// ------------------------------------------------------------------ Account

struct Account {
    shared: Shared,
}

#[zbus::interface(name = "org.freedesktop.impl.portal.Account")]
impl Account {
    async fn get_user_information(&self, #[zbus(connection)] conn: &zbus::Connection, handle: OwnedObjectPath, app_id: String, _window: String, options: Dict) -> (u32, Dict) {
        let me = ask::Me::now();
        let question = ask::account(&app_id, get(&options, "reason"), &me);
        let (response, _) = self.shared.ask(conn, &handle, question).await;
        let mut results = Dict::new();
        if response == RESPONSE_OK {
            for (k, v) in me.results() {
                results.insert(k.into(), owned(Value::from(v)));
            }
        }
        (response, results)
    }
}

// ------------------------------------------------------------------ DynamicLauncher

struct DynamicLauncher {
    shared: Shared,
}

/// Application (1) and web app (2).
const LAUNCHER_TYPES: u32 = 1 | 2;

#[zbus::interface(name = "org.freedesktop.impl.portal.DynamicLauncher")]
impl DynamicLauncher {
    #[allow(clippy::too_many_arguments)]
    async fn prepare_install(&self, #[zbus(connection)] conn: &zbus::Connection, handle: OwnedObjectPath, app_id: String, _parent_window: String, name: String, icon_v: OwnedValue, options: Dict) -> (u32, Dict) {
        let picture = ask::icon_bytes(&icon_v);
        let question = ask::launcher(&app_id, &name, picture.as_deref(), get(&options, "launcher_type").unwrap_or(1), get(&options, "target"), get(&options, "editable_name").unwrap_or(true));
        let (response, answer) = self.shared.ask(conn, &handle, question).await;
        let mut results = Dict::new();
        if response == RESPONSE_OK {
            let chosen = answer.get("name").and_then(Json::as_str).map(str::trim).filter(|n| !n.is_empty()).unwrap_or(&name).to_string();
            results.insert("name".into(), owned(Value::from(chosen)));
            if let Ok(icon) = icon_v.try_clone() {
                results.insert("icon".into(), owned(Value::Value(Box::new(Value::from(icon)))));
            }
        }
        (response, results)
    }

    /// Installing without the question is for the desktop's own software center; Rivet has
    /// none, so every app asks.
    async fn request_install_token(&self, _app_id: String, _options: Dict) -> u32 {
        RESPONSE_OTHER
    }

    #[zbus(property, name = "SupportedLauncherTypes")]
    fn supported_launcher_types(&self) -> u32 {
        LAUNCHER_TYPES
    }

    #[zbus(property, name = "version")]
    fn version(&self) -> u32 {
        1
    }
}

// ------------------------------------------------------------------ Print

struct Print {
    shared: Shared,
}

impl Print {
    /// Show the print window for `job`; the job as chosen, or the response when it wasn't.
    async fn choose(&self, conn: &zbus::Connection, handle: &OwnedObjectPath, app_id: &str, title: &str, job: print::Job) -> Result<print::Job, u32> {
        let printers = off_thread(|| match crate::printers::read() {
            crate::printers::Printers::List(l) => l,
            _ => Vec::new(),
        })
        .await
        .unwrap_or_default();
        let mut job = job;
        if !printers.iter().any(|p| p.name == job.printer) {
            job.printer = printers.iter().find(|p| p.default).or(printers.first()).map(|p| p.name.clone()).unwrap_or_default();
        }
        let question = ask::print(app_id, title, &printers, &job);
        match self.shared.ask(conn, handle, question).await {
            (RESPONSE_OK, answer) => Ok(print::Job::from_json(&answer["job"], &job)),
            (response, _) => Err(response),
        }
    }
}

/// A token for a job: a number no other app can guess.
fn token() -> u32 {
    use std::io::Read;
    let mut b = [0u8; 4];
    let _ = std::fs::File::open("/dev/urandom").and_then(|mut f| f.read_exact(&mut b));
    u32::from_ne_bytes(b).max(1)
}

#[zbus::interface(name = "org.freedesktop.impl.portal.Print")]
impl Print {
    #[allow(clippy::too_many_arguments)]
    async fn prepare_print(&self, #[zbus(connection)] conn: &zbus::Connection, handle: OwnedObjectPath, app_id: String, _parent_window: String, title: String, settings: Dict, _page_setup: Dict, _options: Dict) -> (u32, Dict) {
        let was = print::Job::from_settings(|k| get::<String>(&settings, k), "");
        let job = match self.choose(conn, &handle, &app_id, &title, was).await {
            Ok(j) => j,
            Err(response) => return (response, Dict::new()),
        };
        let mut results = Dict::new();
        let settings: HashMap<String, Value> = job.settings().into_iter().map(|(k, v)| (k.to_string(), Value::from(v))).collect();
        let (strings, numbers) = job.page_setup();
        let mut setup: HashMap<String, Value> = strings.into_iter().map(|(k, v)| (k.to_string(), Value::from(v))).collect();
        setup.extend(numbers.into_iter().map(|(k, v)| (k.to_string(), Value::from(v))));
        results.insert("settings".into(), owned(Value::from(settings)));
        results.insert("page-setup".into(), owned(Value::from(setup)));
        let t = token();
        self.shared.tokens.lock().unwrap_or_else(|e| e.into_inner()).insert(t, job);
        results.insert("token".into(), OwnedValue::from(t));
        (RESPONSE_OK, results)
    }

    #[allow(clippy::too_many_arguments)]
    async fn print(&self, #[zbus(connection)] conn: &zbus::Connection, handle: OwnedObjectPath, app_id: String, _parent_window: String, title: String, fd: zbus::zvariant::OwnedFd, options: Dict) -> (u32, Dict) {
        let kept = get::<u32>(&options, "token").and_then(|t| self.shared.tokens.lock().unwrap_or_else(|e| e.into_inner()).remove(&t));
        let job = match kept {
            Some(j) => j,
            // No token: the app didn't ask first, so the window asks now.
            None => match self.choose(conn, &handle, &app_id, &title, print::Job::from_settings(|_| None, "")).await {
                Ok(j) => j,
                Err(response) => return (response, Dict::new()),
            },
        };
        let fd: std::os::fd::OwnedFd = fd.into();
        let printed = off_thread(move || send(fd, &job, &title)).await.unwrap_or_else(|| Err("stopped".into()));
        match printed {
            Ok(()) => (RESPONSE_OK, Dict::new()),
            Err(e) => {
                eprintln!("rivet-shell portal: couldn't print: {e}");
                (RESPONSE_OTHER, Dict::new())
            }
        }
    }
}

/// The file the app drew, copied out of `fd` into a file of this person's own, and sent.
fn send(fd: std::os::fd::OwnedFd, job: &print::Job, title: &str) -> Result<(), String> {
    use std::io::Read;
    use std::os::unix::fs::OpenOptionsExt;
    let dir = std::env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
    let file = dir.join(format!("rivet-shell-print-{}-{}", std::process::id(), token()));
    let mut out = std::fs::OpenOptions::new().write(true).create_new(true).mode(0o600).open(&file).map_err(|e| e.to_string())?;
    // At most 1 GB: more than any document an app sends.
    let copied = std::io::copy(&mut std::fs::File::from(fd).take(1 << 30), &mut out).map_err(|e| e.to_string());
    drop(out);
    let sent = copied.and_then(|_| crate::printers::print(&job.printer, &file, &job.lp_args(title)));
    let _ = std::fs::remove_file(&file);
    sent
}

/// The service on `builder`'s bus, with every interface it answers.
fn serve(builder: zbus::blocking::connection::Builder<'_>, shared: &Shared) -> zbus::Result<zbus::blocking::Connection> {
    builder
        .name(BUS_NAME)?
        .serve_at(PATH, Access { shared: shared.clone() })?
        .serve_at(PATH, AppChooser { shared: shared.clone() })?
        .serve_at(PATH, Account { shared: shared.clone() })?
        .serve_at(PATH, DynamicLauncher { shared: shared.clone() })?
        .serve_at(PATH, Print { shared: shared.clone() })?
        .build()
}

/// Serve the portal until nothing has been asked for a while.
pub fn run() -> std::process::ExitCode {
    let shared = Shared::default();
    let conn = match zbus::blocking::connection::Builder::session().and_then(|b| serve(b, &shared)) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("rivet-shell portal: couldn't start on the session bus: {e}");
            return std::process::ExitCode::FAILURE;
        }
    };
    shared.touch();
    let me = conn.unique_name().map(|n| n.to_string());
    loop {
        std::thread::sleep(Duration::from_secs(20));
        let busy = shared.busy();
        if shared.idle() && !busy {
            return std::process::ExitCode::SUCCESS;
        }
        // A newer copy has the name (the bus started it after an update): leave to it.
        let owner = zbus::blocking::fdo::DBusProxy::new(&conn).ok().and_then(|p| p.get_name_owner(BUS_NAME.try_into().ok()?).ok()).map(|o| o.to_string());
        if !busy && owner.is_some() && owner != me {
            return std::process::ExitCode::SUCCESS;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use zbus::zvariant::ObjectPath;

    /// The service on a bus of the test's own, asking through a script that answers `answer`
    /// and keeps the question it was asked in `asked`.
    fn service(answer: &str) -> Option<(crate::testbus::Bus, zbus::blocking::Connection, zbus::blocking::Connection, PathBuf)> {
        use std::os::unix::fs::PermissionsExt;
        let bus = crate::testbus::Bus::start()?;
        let dir = std::env::temp_dir().join(format!("rivet-portal-{}-{}", std::process::id(), answer.len()));
        std::fs::create_dir_all(&dir).unwrap();
        let script = dir.join("ask");
        let asked = dir.join("asked");
        std::fs::write(&script, format!("#!/bin/sh\nhead -n 1 > '{}'\necho '{answer}'\n", asked.display())).unwrap();
        std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
        let shared = Shared { asker: Some(Arc::new(script)), ..Default::default() };
        let conn = serve(zbus::blocking::connection::Builder::address(bus.address()).unwrap(), &shared).unwrap();
        let client = bus.connect();
        Some((bus, conn, client, asked))
    }

    fn call<B: zbus::export::serde::Serialize + zbus::zvariant::DynamicType>(client: &zbus::blocking::Connection, iface: &str, method: &str, body: &B) -> (u32, Dict) {
        let reply = client.call_method(Some(BUS_NAME), PATH, Some(iface), method, body).unwrap();
        reply.body().deserialize::<(u32, Dict)>().unwrap()
    }

    #[test]
    fn an_app_is_chosen_through_the_window() {
        let Some((_bus, _conn, client, asked)) = service(r#"{"answer":"yes","choice":"rivet-reader"}"#) else { return };
        let handle = ObjectPath::try_from("/org/freedesktop/portal/desktop/request/1_1/t").unwrap();
        let mut options = HashMap::<&str, Value>::new();
        options.insert("filename", Value::from("report.pdf"));
        let (response, results) = call(&client, "org.freedesktop.impl.portal.AppChooser", "ChooseApplication", &(handle, "org.example.App", "", vec!["rivet-reader", "rivet-edit"], options));
        assert_eq!(response, RESPONSE_OK);
        assert_eq!(get::<String>(&results, "choice").as_deref(), Some("rivet-reader"));
        let q: Json = serde_json::from_str(&std::fs::read_to_string(asked).unwrap()).unwrap();
        assert_eq!((q["kind"].as_str(), q["file"].as_str()), (Some("apps"), Some("report.pdf")));
    }

    #[test]
    fn a_denied_question_is_cancelled_with_no_results() {
        let Some((_bus, _conn, client, _)) = service(r#"{"answer":"no"}"#) else { return };
        let handle = ObjectPath::try_from("/org/freedesktop/portal/desktop/request/1_1/u").unwrap();
        let (response, results) = call(&client, "org.freedesktop.impl.portal.Access", "AccessDialog", &(handle, "org.example.App", "", "Take screenshots?", "", "", HashMap::<&str, Value>::new()));
        assert_eq!(response, RESPONSE_CANCELLED);
        assert!(results.is_empty());
    }

    #[test]
    #[allow(clippy::type_complexity)]
    fn access_gives_back_every_choice() {
        let Some((_bus, _conn, client, _)) = service(r#"{"answer":"yes","choices":{"remember":"false"}}"#) else { return };
        let handle = ObjectPath::try_from("/org/freedesktop/portal/desktop/request/1_1/v").unwrap();
        let mut options = HashMap::<&str, Value>::new();
        let choices: Vec<(&str, &str, Vec<(&str, &str)>, &str)> = vec![("remember", "Remember", vec![], "true"), ("size", "Size", vec![("s", "Small"), ("l", "Large")], "s")];
        options.insert("choices", Value::from(choices));
        let (response, results) = call(&client, "org.freedesktop.impl.portal.Access", "AccessDialog", &(handle, "org.example.App", "", "Take screenshots?", "", "", options));
        assert_eq!(response, RESPONSE_OK);
        assert_eq!(get::<Vec<(String, String)>>(&results, "choices"), Some(vec![("remember".into(), "false".into()), ("size".into(), "s".into())]));
    }

    #[test]
    fn printing_is_prepared_with_a_token() {
        let Some((_bus, _conn, client, asked)) = service(r#"{"answer":"yes","job":{"printer":"Office","copies":2,"paper":"iso_a5","sides":"long"}}"#) else { return };
        let handle = ObjectPath::try_from("/org/freedesktop/portal/desktop/request/1_1/p").unwrap();
        let mut settings = HashMap::<&str, Value>::new();
        settings.insert("n-copies", Value::from("3"));
        let reply = client.call_method(Some(BUS_NAME), PATH, Some("org.freedesktop.impl.portal.Print"), "PreparePrint", &(handle, "org.example.App", "", "Trip report", settings, HashMap::<&str, Value>::new(), HashMap::<&str, Value>::new())).unwrap();
        let (response, results) = reply.body().deserialize::<(u32, Dict)>().unwrap();
        assert_eq!(response, RESPONSE_OK);
        let s: HashMap<String, String> = get(&results, "settings").unwrap();
        assert_eq!((s["printer"].as_str(), s["n-copies"].as_str(), s["paper-format"].as_str(), s["duplex"].as_str()), ("Office", "2", "iso_a5", "horizontal"));
        assert!(get::<u32>(&results, "token").is_some_and(|t| t > 0));
        let setup: HashMap<String, OwnedValue> = get(&results, "page-setup").unwrap();
        assert_eq!(get::<f64>(&setup, "Width"), Some(148.0));
        let q: Json = serde_json::from_str(&std::fs::read_to_string(asked).unwrap()).unwrap();
        assert_eq!((q["kind"].as_str(), q["job"]["copies"].as_u64()), (Some("print"), Some(3)));
    }

    #[test]
    fn a_launcher_comes_back_with_its_name_and_icon() {
        let Some((_bus, _conn, client, _)) = service(r#"{"answer":"yes","name":"Harbor Maps"}"#) else { return };
        let handle = ObjectPath::try_from("/org/freedesktop/portal/desktop/request/1_1/w").unwrap();
        let icon = Value::from(("bytes", Value::from(vec![137u8, 80, 78, 71])));
        let (response, results) = call(&client, "org.freedesktop.impl.portal.DynamicLauncher", "PrepareInstall", &(handle, "org.example.App", "", "Maps", icon, HashMap::<&str, Value>::new()));
        assert_eq!(response, RESPONSE_OK);
        assert_eq!(get::<String>(&results, "name").as_deref(), Some("Harbor Maps"));
        assert!(results.contains_key("icon"));
    }
}
