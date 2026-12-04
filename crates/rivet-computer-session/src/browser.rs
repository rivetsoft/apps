//! The web browser in a Rivet's computer: Chromium, started the first time a browser tool or
//! the person asks for it, and driven over its DevTools pipe ([crate::cdp]).
//!
//! One small program, the keeper (`browser serve`), starts Chromium and holds the pipe, so every
//! browser tool reaches the same browser: each `rivet-computer-session browser VERB` asks the
//! keeper over a socket in the session's folder, which only the Rivet's user in the computer
//! can open, and prints its answer as one line of JSON. While the screen runs, Chromium is a window on it, so
//! a person watching sees what the Rivet does and can take over; without the screen it runs
//! with no window. When the screen starts or stops, the next call starts Chromium again the
//! other way and opens the same pages. Chromium's entry in the dock and launcher asks the
//! keeper too (`browser show`), so a person never starts a second browser the tools can't see.
//!
//! Chromium always runs inside its own sandbox here, and is never started with --no-sandbox.
//! That sandbox makes a user namespace and then chroots inside it, which the plain user a
//! Rivet's programs run as may do in a computer (the container keeps the chroot call for that,
//! and the user holds no capability outside a namespace it made). Where the sandbox can't come
//! up (root, a machine that forbids user namespaces, a container that refuses the chroot)
//! there is no browser: the keeper stops Chromium and the tools say [UNSAFE].

use std::collections::HashMap;
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::{UnixListener, UnixStream};
use std::os::unix::process::CommandExt;
use std::path::{Component, Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use crate::cdp::{CLOSED, CRASHED, Cdp, SLOW};
use crate::session::{self, Session};

/// The browser's program, from Debian's package.
pub const PROGRAM: &str = "chromium";
/// The app id of its windows.
pub const APP_ID: &str = "chromium";
/// What runs in a page to read it ([Chrome::world]).
const SCRIPT: &str = include_str!("page.js");
/// How long the browser runs without a window and without a call. With a window it stops when
/// the screen does.
const IDLE: Duration = Duration::from_secs(session::IDLE);
/// How long a page may take to load before its tool answers with what there is.
const LOAD: Duration = Duration::from_secs(30);
/// How long a quick question to the browser may take.
const QUICK: Duration = Duration::from_secs(20);
/// The most of a page one reading gives, in characters.
const READING: usize = 6000;
/// The tallest picture of a whole page, in pixels.
const TALLEST: f64 = 6000.0;
/// The largest file browser_download saves.
const LARGEST: u64 = 2 * 1024 * 1024 * 1024;
/// Where pictures of a page are saved, from the home folder.
const PICTURE: &str = ".cache/rivet-computer/page.png";
/// Chromium's flags in a Rivet's computer, besides the ones that say where it draws.
/// They keep it small and quiet: no first-run pages, no keyring to ask, nothing fetched in the
/// background, and a JavaScript heap of at most 512 MB a page, so one page can't take the whole
/// computer's memory. Nothing here turns its sandbox off, and nothing may: see the top of
/// this file.
const FLAGS: [&str; 9] = [
    "--remote-debugging-pipe",
    "--no-first-run",
    "--no-default-browser-check",
    "--password-store=basic",
    "--disable-background-networking",
    "--disable-component-update",
    "--disable-features=Translate,MediaRouter,OptimizationHints",
    "--renderer-process-limit=4",
    "--js-flags=--max-old-space-size=512",
];

/// What the browser tools say on a computer where Chromium's sandbox can't start.
pub const UNSAFE: &str = "The web browser can't run safely on this computer: its sandbox couldn't start here, and it never runs without one. Tell the person.";

/// Whether what Chromium printed says its sandbox couldn't come up.
fn sandbox_failed(log: &str) -> bool {
    let log = log.to_ascii_lowercase();
    ["no usable sandbox", "sys_chroot", "without --no-sandbox", "zygote", "namespace sandbox", "sandbox_linux", "credentials.cc"].iter().any(|mark| log.contains(mark))
}

/// Whether the Chromium started as `browser` put its helpers in a user namespace of their own,
/// which is its sandbox's first layer: every page runs under a zygote that is in one. None
/// while no such helper has started yet.
fn in_a_namespace(browser: u32) -> Option<bool> {
    let ours = std::fs::read_link("/proc/self/ns/user").ok()?;
    let mut found = None;
    for entry in std::fs::read_dir("/proc").ok()?.flatten() {
        let dir = entry.path();
        let Ok(line) = std::fs::read(dir.join("cmdline")) else { continue };
        let line = String::from_utf8_lossy(&line).replace('\0', " ");
        let parent = std::fs::read_to_string(dir.join("stat")).ok().and_then(|s| s.rsplit_once(") ")?.1.split(' ').nth(1)?.parse::<u32>().ok());
        if parent != Some(browser) || !line.contains("--type=zygote") || line.contains("--no-zygote-sandbox") {
            continue;
        }
        match std::fs::read_link(dir.join("ns/user")) {
            Ok(theirs) if theirs != ours => found = Some(true),
            _ => return Some(false),
        }
    }
    found
}

fn home() -> PathBuf {
    std::env::var_os("HOME").map(PathBuf::from).unwrap_or_else(|| "/home/rivet".into())
}

fn socket() -> PathBuf {
    session::dir().join("browser.sock")
}

/// Whether the computer has the browser at all.
pub fn installed() -> bool {
    session::which(PROGRAM)
}

/// One `browser` command from the command line: its answer, to print.
pub fn command(words: &[&str]) -> Result<Option<Value>, String> {
    let Some((verb, rest)) = words.split_first() else { return Err("browser needs something to do: open, read, click, fill, back, tabs, switch_tab, close_tab, picture, download, show, status or stop.".into()) };
    if *verb == "serve" {
        serve()?;
        return Ok(None);
    }
    let args = match *verb {
        "show" => json!({"url": rest.first()}),
        "status" | "stop" | "sandbox" => json!({}),
        _ => {
            let mut text = String::new();
            std::io::Read::read_to_string(&mut std::io::stdin(), &mut text).map_err(|e| e.to_string())?;
            if text.trim().is_empty() { json!({}) } else { serde_json::from_str(&text).map_err(|_| "The browser tool's input wasn't JSON.".to_string())? }
        }
    };
    if !installed() {
        return Err("This computer has no web browser.".into());
    }
    if matches!(*verb, "status" | "stop") && UnixStream::connect(socket()).is_err() {
        return Ok(Some(json!({"running": false})));
    }
    let limit = args["timeout_secs"].as_u64().unwrap_or(0) + 110;
    ask(verb, &args, Duration::from_secs(limit)).map(Some)
}

/// Asks the keeper, starting it first when it isn't running.
fn ask(verb: &str, args: &Value, limit: Duration) -> Result<Value, String> {
    let mut stream = match UnixStream::connect(socket()) {
        Ok(s) => s,
        Err(_) => {
            session::touch_dir()?;
            let log = std::fs::OpenOptions::new().create(true).append(true).open(session::dir().join("browser.log")).map_err(|e| e.to_string())?;
            let me = std::env::current_exe().map_err(|e| e.to_string())?;
            Command::new(me).args(["browser", "serve"]).stdin(Stdio::null()).stdout(log.try_clone().map_err(|e| e.to_string())?).stderr(log).process_group(0).spawn().map_err(|e| format!("The browser couldn't start: {e}"))?;
            let until = Instant::now() + Duration::from_secs(10);
            loop {
                std::thread::sleep(Duration::from_millis(50));
                match UnixStream::connect(socket()) {
                    Ok(s) => break s,
                    Err(e) if Instant::now() > until => return Err(format!("The browser couldn't start ({e}).")),
                    Err(_) => {}
                }
            }
        }
    };
    stream.set_read_timeout(Some(limit)).map_err(|e| e.to_string())?;
    writeln!(stream, "{}", json!({"verb": verb, "args": args})).map_err(|e| e.to_string())?;
    let mut line = String::new();
    BufReader::new(&stream).read_line(&mut line).map_err(|_| format!("The browser took longer than {} seconds, so its tool stopped waiting. Try again.", limit.as_secs()))?;
    let v: Value = serde_json::from_str(line.trim()).map_err(|_| "The browser gave an answer that couldn't be read.".to_string())?;
    match v.get("error").and_then(Value::as_str) {
        Some(e) => Err(e.to_string()),
        None => Ok(v.get("ok").cloned().unwrap_or(Value::Null)),
    }
}

/// The keeper: answers one call at a time until the browser has stopped and nothing asks.
fn serve() -> Result<(), String> {
    session::touch_dir()?;
    // Only one keeper: the lock is held until this process ends.
    let lock = std::fs::OpenOptions::new().create(true).truncate(false).write(true).open(session::dir().join("browser.lock")).map_err(|e| e.to_string())?;
    if unsafe { libc::flock(std::os::fd::AsRawFd::as_raw_fd(&lock), libc::LOCK_EX | libc::LOCK_NB) } != 0 {
        return Ok(());
    }
    let _ = std::fs::remove_file(socket());
    let listener = UnixListener::bind(socket()).map_err(|e| format!("The browser couldn't start: {e}"))?;
    listener.set_nonblocking(true).map_err(|e| e.to_string())?;
    let mut keeper = Keeper { chrome: None, restore: Vec::new(), last: Instant::now(), noted: Instant::now(), killed: oom_kills() };
    loop {
        match listener.accept() {
            Ok((stream, _)) => {
                let _ = stream.set_nonblocking(false);
                keeper.answer(stream);
                keeper.last = Instant::now();
            }
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                std::thread::sleep(Duration::from_millis(100));
                keeper.tick();
                if keeper.chrome.is_none() && keeper.last.elapsed() > Duration::from_secs(30) {
                    break;
                }
            }
            Err(_) => break,
        }
    }
    keeper.stop();
    let _ = std::fs::remove_file(socket());
    Ok(())
}

struct Keeper {
    chrome: Option<Chrome>,
    /// The pages to open again when the browser is next started, and which was the current one.
    restore: Vec<String>,
    last: Instant,
    /// When the open pages were last noted for [Keeper::restore].
    noted: Instant,
    /// How many programs the kernel had stopped for memory when the last call ended, so a page
    /// lost between two calls is still said to be lost for memory.
    killed: u64,
}

impl Keeper {
    fn answer(&mut self, mut stream: UnixStream) {
        let mut line = String::new();
        let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
        // A connection that says nothing is someone asking whether the keeper is there.
        if BufReader::new(&stream).read_line(&mut line).is_err() || line.trim().is_empty() {
            return;
        }
        let asked: Value = serde_json::from_str(line.trim()).unwrap_or(Value::Null);
        let out = match self.run(asked["verb"].as_str().unwrap_or(""), &asked["args"]) {
            Ok(v) => json!({"ok": v}),
            Err(e) => json!({"error": e}),
        };
        let _ = writeln!(stream, "{out}");
    }

    fn stop(&mut self) {
        if let Some(mut c) = self.chrome.take() {
            c.close();
        }
    }

    /// Between calls: notices a browser that ended, names downloads the person started, and
    /// stops a browser with no window that nothing has used for a while.
    fn tick(&mut self) {
        let Some(c) = &mut self.chrome else { return };
        if let Ok(Some(_)) = c.child.try_wait() {
            // Closed by the person while the screen runs: its pages aren't opened again.
            if !c.headless && session::running().is_some() {
                self.restore.clear();
            }
            self.chrome = None;
            return;
        }
        c.cdp.pump(Duration::ZERO);
        c.downloads();
        if (c.headless && self.last.elapsed() > IDLE) || (!c.headless && self.last.elapsed() > Duration::from_secs(3) && session::running().is_none()) {
            self.stop();
        } else if self.noted.elapsed() > Duration::from_secs(2) {
            // The person may have gone to other pages in the window since the last call.
            self.note();
        }
    }

    /// Notes the pages open now, to open again in the next browser. A browser that's going
    /// answers with none, and what was noted before stays.
    fn note(&mut self) {
        self.noted = Instant::now();
        if let Some(c) = &mut self.chrome {
            let open = c.addresses();
            if !open.is_empty() {
                self.restore = open;
            }
        }
    }

    fn run(&mut self, verb: &str, args: &Value) -> Result<Value, String> {
        match verb {
            "stop" => {
                self.restore.clear();
                let was = self.chrome.is_some();
                self.stop();
                return Ok(json!({"stopped": was}));
            }
            "status" => return Ok(json!({"running": self.chrome.is_some(), "window": self.chrome.as_ref().is_some_and(|c| !c.headless)})),
            "show" | "open" | "read" | "click" | "fill" | "back" | "tabs" | "switch_tab" | "close_tab" | "picture" | "download" | "sandbox" => {}
            other => return Err(format!("The browser has no {other}.")),
        }
        let screen = session::running();
        if screen.is_some() {
            session::touch();
        }
        if verb == "show" && screen.is_none() {
            return Err("The screen isn't running, so there's nowhere to show the browser.".into());
        }
        if let Some(c) = &mut self.chrome {
            if let Ok(Some(_)) = c.child.try_wait() {
                self.chrome = None;
            } else if c.headless == screen.is_some() {
                self.note();
                self.stop();
            }
        }
        let mut started = false;
        if self.chrome.is_none() {
            println!("rivet-computer-session: starting Chromium {} for {verb}", if screen.is_some() { "on the screen" } else { "with no window" });
            let mut c = Chrome::start(screen.as_ref())?;
            c.reopen(std::mem::take(&mut self.restore));
            self.chrome = Some(c);
            started = true;
        }
        let Some(c) = self.chrome.as_mut() else { return Err(CLOSED.into()) };
        // The kernel stopped something for memory since the last call that worked: when it was
        // this page, say so now instead of waiting on a page that will never answer.
        let lost = oom_kills() > self.killed && matches!(verb, "read" | "click" | "fill" | "back" | "picture") && c.eval("1", false, Duration::from_secs(3)).is_err();
        let out = match verb {
            _ if lost => Err(CRASHED.into()),
            "show" => c.show(args["url"].as_str(), started),
            "sandbox" => c.sandbox(),
            _ => c.verb(verb, args),
        };
        let out = out.map_err(|e| {
            let memory = if oom_kills() > self.killed { ", because your computer ran out of memory" } else { "" };
            let crashed = c.crashed();
            if e == CLOSED || matches!(c.child.try_wait(), Ok(Some(_))) {
                format!("The browser closed while it worked{memory}. Your next browser tool starts it again.")
            } else if crashed || e == CRASHED || e.contains("crashed") || (e.starts_with(SLOW) && !memory.is_empty()) {
                format!("The page crashed{memory}. Close tabs you don't need with browser_close_tab and open the page again, or ask the person to give your computer more memory.")
            } else if e.starts_with(SLOW) {
                "The page didn't answer in time. It may be busy or stuck: try again, or open it again with browser_open.".to_string()
            } else {
                e
            }
        });
        if out.is_ok() && verb != "tabs" {
            self.killed = oom_kills();
        }
        if matches!(c.child.try_wait(), Ok(Some(_))) {
            self.chrome = None;
        } else if c.order.is_empty() && c.tabs().is_ok_and(|t| t.is_empty()) {
            self.restore.clear();
            self.stop();
        } else {
            self.restore = c.addresses();
        }
        out
    }
}

/// How many times the kernel has stopped a program in this computer for memory.
fn oom_kills() -> u64 {
    std::fs::read_to_string("/sys/fs/cgroup/memory.events").ok().and_then(|t| t.lines().find_map(|l| l.strip_prefix("oom_kill ")?.trim().parse().ok())).unwrap_or(0)
}

struct Tab {
    id: String,
    title: String,
    url: String,
}

/// A running Chromium.
struct Chrome {
    child: Child,
    cdp: Cdp,
    /// It has no window.
    headless: bool,
    /// The tabs' targets, in the order they were opened: a tab's number is its place here.
    order: Vec<String>,
    current: String,
    /// The pages attached to, by target.
    sessions: HashMap<String, String>,
    /// Downloads under way, by Chromium's id: the name the page suggested.
    loading: HashMap<String, String>,
    /// Downloads that finished since they were last told of, as paths from the home folder.
    saved: Vec<String>,
}

impl Chrome {
    fn start(screen: Option<&Session>) -> Result<Chrome, String> {
        // Chromium refuses its sandbox to root, and there is no browser without it.
        if unsafe { libc::getuid() } == 0 {
            return Err(UNSAFE.into());
        }
        let home = home();
        let profile = home.join(".config/chromium");
        let downloads = home.join("Downloads");
        for dir in [&profile, &downloads] {
            std::fs::create_dir_all(dir).map_err(|e| format!("The browser couldn't start: {} can't be made ({e}).", dir.display()))?;
        }
        // Only the keeper starts Chromium, so a lock in its profile is left from a browser that
        // ended with the computer.
        for stale in ["SingletonLock", "SingletonSocket", "SingletonCookie"] {
            let _ = std::fs::remove_file(profile.join(stale));
        }
        let log = std::fs::OpenOptions::new().create(true).write(true).truncate(true).open(session::dir().join("chromium.log")).map_err(|e| e.to_string())?;
        let mut c = Command::new(PROGRAM);
        c.args(FLAGS).arg(format!("--user-data-dir={}", profile.display()));
        for k in ["WAYLAND_DISPLAY", "WAYLAND_SOCKET", "DISPLAY"] {
            c.env_remove(k);
        }
        match screen {
            Some(s) => {
                c.arg("--ozone-platform=wayland");
                c.env("WAYLAND_DISPLAY", s.wayland.file_name().unwrap_or_default()).env("XDG_RUNTIME_DIR", s.wayland.parent().unwrap_or(Path::new("/")));
            }
            None => {
                c.args(["--headless", "--window-size=1280,800"]);
            }
        }
        c.arg("about:blank").current_dir(&home).stdin(Stdio::null()).stdout(log.try_clone().map_err(|e| e.to_string())?).stderr(log).process_group(0);
        let (child, cdp) = Cdp::spawn(c).map_err(|e| format!("The browser couldn't start: {e}"))?;
        let mut chrome = Chrome { child, cdp, headless: screen.is_none(), order: Vec::new(), current: String::new(), sessions: HashMap::new(), loading: HashMap::new(), saved: Vec::new() };
        let ready = chrome.cdp.call("Browser.setDownloadBehavior", json!({"behavior": "allowAndName", "downloadPath": downloads, "eventsEnabled": true}), None, Duration::from_secs(40));
        let until = Instant::now() + Duration::from_secs(20);
        while ready.is_ok() && chrome.tabs().is_ok_and(|t| t.is_empty()) && Instant::now() < until {
            std::thread::sleep(Duration::from_millis(100));
        }
        if ready.is_err() || chrome.order.is_empty() {
            chrome.close();
            let said = std::fs::read_to_string(session::dir().join("chromium.log")).unwrap_or_default();
            if sandbox_failed(&said) {
                return Err(UNSAFE.into());
            }
            return Err(format!("The browser couldn't start. It said: {}", said.lines().rev().find(|l| !l.trim().is_empty()).unwrap_or("nothing").trim()));
        }
        // It answered, so its helpers are up: they must be in a namespace of their own, or
        // this Chromium came up without its sandbox and is stopped before it opens a page.
        let until = Instant::now() + Duration::from_secs(5);
        let mut sandboxed = in_a_namespace(chrome.child.id());
        while sandboxed.is_none() && Instant::now() < until {
            std::thread::sleep(Duration::from_millis(100));
            sandboxed = in_a_namespace(chrome.child.id());
        }
        if sandboxed != Some(true) {
            chrome.close();
            return Err(UNSAFE.into());
        }
        Ok(chrome)
    }

    /// What Chromium's own chrome://sandbox page says, for checks: which of its sandbox's layers
    /// are on. Read in a tab of its own, which is closed again.
    fn sandbox(&mut self) -> Result<Value, String> {
        let made = self.cdp.call("Target.createTarget", json!({"url": "chrome://sandbox", "background": true}), None, QUICK)?;
        let id = made["targetId"].as_str().unwrap_or_default().to_string();
        let got = self.cdp.call("Target.attachToTarget", json!({"targetId": id, "flatten": true}), None, QUICK)?;
        let session = got["sessionId"].as_str().unwrap_or_default().to_string();
        let until = Instant::now() + QUICK;
        let mut text = String::new();
        while !text.contains("sandboxed") && Instant::now() < until {
            std::thread::sleep(Duration::from_millis(200));
            let read = self.cdp.call("Runtime.evaluate", json!({"expression": "document.body ? document.body.innerText : ''", "returnByValue": true}), Some(&session), QUICK);
            text = read.ok().and_then(|r| r["result"]["value"].as_str().map(str::to_string)).unwrap_or_default();
        }
        let _ = self.cdp.call("Target.closeTarget", json!({"targetId": id}), None, QUICK);
        Ok(json!({"say": text}))
    }

    fn close(&mut self) {
        let _ = self.cdp.call("Browser.close", json!({}), None, Duration::from_secs(5));
        let until = Instant::now() + Duration::from_secs(5);
        while Instant::now() < until && matches!(self.child.try_wait(), Ok(None)) {
            std::thread::sleep(Duration::from_millis(50));
        }
        unsafe { libc::kill(-(self.child.id() as i32), libc::SIGKILL) };
        let _ = self.child.wait();
    }

    /// The tabs as they are now, in the order they were opened.
    fn tabs(&mut self) -> Result<Vec<Tab>, String> {
        let got = self.cdp.call("Target.getTargets", json!({}), None, QUICK)?;
        let pages: Vec<Tab> =
            got["targetInfos"].as_array().into_iter().flatten().filter(|t| t["type"] == "page").map(|t| Tab { id: t["targetId"].as_str().unwrap_or_default().to_string(), title: t["title"].as_str().unwrap_or_default().to_string(), url: t["url"].as_str().unwrap_or_default().to_string() }).collect();
        self.order.retain(|id| pages.iter().any(|p| p.id == *id));
        for p in &pages {
            if !self.order.contains(&p.id) {
                self.order.push(p.id.clone());
            }
        }
        self.sessions.retain(|id, _| self.order.contains(id));
        if !self.order.contains(&self.current) {
            self.current = self.order.last().cloned().unwrap_or_default();
        }
        let mut tabs: Vec<Tab> = pages;
        tabs.sort_by_key(|t| self.order.iter().position(|id| *id == t.id));
        Ok(tabs)
    }

    /// The addresses of the open tabs, the current one first.
    fn addresses(&mut self) -> Vec<String> {
        let current = self.current.clone();
        let mut tabs = self.tabs().unwrap_or_default();
        tabs.sort_by_key(|t| t.id != current);
        tabs.into_iter().map(|t| t.url).filter(|u| u.starts_with("http") || u.starts_with("file:")).collect()
    }

    /// Opens pages a browser before this one had open: the first in this one's tab, which stays
    /// the current one.
    fn reopen(&mut self, addresses: Vec<String>) {
        for (i, url) in addresses.iter().enumerate() {
            if i == 0 {
                if let Ok(s) = self.session() {
                    let _ = self.cdp.call("Page.navigate", json!({"url": url}), Some(&s), LOAD);
                }
            } else {
                let _ = self.cdp.call("Target.createTarget", json!({"url": url, "background": true}), None, QUICK);
            }
        }
        let _ = self.tabs();
    }

    /// The current tab's session, attaching to it first.
    fn session(&mut self) -> Result<String, String> {
        if self.current.is_empty() || !self.order.contains(&self.current) {
            self.tabs()?;
        }
        if self.current.is_empty() {
            return Err("The browser has no tab open. Open a page with browser_open.".into());
        }
        if let Some(s) = self.sessions.get(&self.current) {
            return Ok(s.clone());
        }
        let got = self.cdp.call("Target.attachToTarget", json!({"targetId": self.current, "flatten": true}), None, QUICK)?;
        let s = got["sessionId"].as_str().ok_or("The browser didn't let its tab be used.")?.to_string();
        self.cdp.call("Page.enable", json!({}), Some(&s), QUICK)?;
        // Says when the page crashes, which is how running out of memory shows.
        self.cdp.call("Inspector.enable", json!({}), Some(&s), QUICK)?;
        self.sessions.insert(self.current.clone(), s.clone());
        Ok(s)
    }

    /// Whether the current tab's page has crashed since this was last asked.
    fn crashed(&mut self) -> bool {
        let session = self.sessions.get(&self.current).cloned();
        let before = self.cdp.events.len();
        let current = self.current.clone();
        self.cdp.events.retain(|e| !(e["method"] == "Inspector.targetCrashed" && e["sessionId"].as_str() == session.as_deref() || e["method"] == "Target.targetCrashed" && e["params"]["targetId"].as_str() == Some(current.as_str())));
        self.cdp.events.len() < before
    }

    fn eval(&mut self, expression: &str, world: bool, limit: Duration) -> Result<Value, String> {
        let s = self.session()?;
        let mut params = json!({"expression": expression, "returnByValue": true, "awaitPromise": true});
        if world {
            params["contextId"] = self.world(&s)?.into();
        }
        let r = self.cdp.call("Runtime.evaluate", params, Some(&s), limit)?;
        match r.get("exceptionDetails") {
            Some(e) => Err(format!("The page couldn't be read: {}", e["exception"]["description"].as_str().or(e["text"].as_str()).unwrap_or("its script failed").lines().next().unwrap_or_default())),
            None => Ok(r["result"]["value"].clone()),
        }
    }

    /// A place in the page for the tools' own script, which the page's scripts can't see or
    /// change. Chromium keeps one by this name for each page, so what the script remembers (the
    /// numbers it gave) lasts until the page goes.
    fn world(&mut self, session: &str) -> Result<i64, String> {
        let tree = self.cdp.call("Page.getFrameTree", json!({}), Some(session), QUICK)?;
        let frame = tree["frameTree"]["frame"]["id"].as_str().unwrap_or_default().to_string();
        let made = self.cdp.call("Page.createIsolatedWorld", json!({"frameId": frame, "worldName": "rivet"}), Some(session), QUICK)?;
        made["executionContextId"].as_i64().ok_or_else(|| "The page couldn't be read.".to_string())
    }

    /// Runs one of the script's functions in the page: `read()`, `at(3)`.
    fn script(&mut self, call: &str) -> Result<Value, String> {
        let text = self.eval(&format!("{SCRIPT}\nJSON.stringify(__rivet.{call})"), true, QUICK)?;
        serde_json::from_str(text.as_str().unwrap_or("null")).map_err(|_| "The page couldn't be read.".to_string())
    }

    /// Whether the page has loaded, its address, when it began, and the server's status for it.
    /// None while one page is going and the next hasn't come.
    fn state(&mut self) -> Option<(bool, String, f64, u64)> {
        let v = self.eval("JSON.stringify([document.readyState, location.href, performance.timeOrigin, (performance.getEntriesByType('navigation')[0] || {}).responseStatus || 0])", false, Duration::from_secs(5)).ok()?;
        let v: Value = serde_json::from_str(v.as_str()?).ok()?;
        Some((v[0] == "complete", v[1].as_str()?.to_string(), v[2].as_f64()?, v[3].as_u64().unwrap_or(0)))
    }

    /// Waits for the page to finish loading. False when it hadn't in time.
    fn settle(&mut self, limit: Duration) -> bool {
        let until = Instant::now() + limit;
        while Instant::now() < until {
            if self.state().is_some_and(|s| s.0) {
                // A moment for a page that draws itself with scripts after it loads.
                self.cdp.pump(Duration::from_millis(250));
                return true;
            }
            self.cdp.pump(Duration::from_millis(100));
        }
        false
    }

    /// Gives each finished download the name its page suggested, and keeps it for the next
    /// answer. Chromium saves a download under its own id, so two never collide.
    fn downloads(&mut self) {
        let dir = home().join("Downloads");
        let events: Vec<Value> = self.cdp.events.iter().filter(|e| e["method"].as_str().is_some_and(|m| m.starts_with("Browser.download"))).cloned().collect();
        self.cdp.events.retain(|e| !e["method"].as_str().is_some_and(|m| m.starts_with("Browser.download")));
        for e in events {
            let p = &e["params"];
            let guid = p["guid"].as_str().unwrap_or_default().to_string();
            if e["method"] == "Browser.downloadWillBegin" {
                self.loading.insert(guid, p["suggestedFilename"].as_str().unwrap_or("download").to_string());
            } else if p["state"] == "completed" {
                let name = self.loading.remove(&guid).unwrap_or_else(|| "download".into());
                let to = unique(&dir.join(file_name(&name)));
                if std::fs::rename(dir.join(&guid), &to).is_ok() {
                    self.saved.push(format!("Downloads/{}", to.file_name().unwrap_or_default().to_string_lossy()));
                }
            } else if p["state"] == "canceled" {
                self.loading.remove(&guid);
                let _ = std::fs::remove_file(dir.join(&guid));
            }
        }
    }

    /// What an action led to, in words, then the page as it is now: a new page, a new tab, a
    /// download, or the same page changed.
    fn after(&mut self, what: &str, was: Option<(bool, String, f64, u64)>, tabs: &[String]) -> Result<Value, String> {
        let until = Instant::now() + Duration::from_millis(1500);
        let mut moved = false;
        while Instant::now() < until && !moved {
            self.cdp.pump(Duration::from_millis(100));
            let now = self.state();
            moved = now.is_none() || now.as_ref().map(|n| (&n.1, n.2)) != was.as_ref().map(|w| (&w.1, w.2)) || !self.loading.is_empty() || self.cdp.events.iter().any(|e| e["method"] == "Browser.downloadWillBegin") || self.tabs()?.iter().any(|t| !tabs.contains(&t.id));
        }
        let mut said = vec![what.to_string()];
        self.downloads();
        let until = Instant::now() + Duration::from_secs(60);
        while !self.loading.is_empty() && Instant::now() < until {
            self.cdp.pump(Duration::from_millis(200));
            self.downloads();
        }
        if !self.loading.is_empty() {
            said.push("A download started and is still coming in; it will be in Downloads in your home folder.".into());
        }
        if let Some(new) = self.tabs()?.into_iter().find(|t| !tabs.contains(&t.id)) {
            self.current = new.id;
            said.push("It opened a new tab, which is the current one now.".into());
        }
        if moved && !self.settle(LOAD) {
            said.push("The page is still loading; this is what it has so far.".into());
        }
        let reading = self.reading(0)?;
        Ok(json!({"say": format!("{}\n\n{reading}", said.join(" "))}))
    }

    /// What every answer says first when something happened outside the call: a download that
    /// finished, a box a page put up.
    fn news(&mut self) -> String {
        self.downloads();
        let mut out = String::new();
        for file in self.saved.drain(..) {
            out.push_str(&format!("A download finished: it's in your home folder as {file}.\n"));
        }
        for said in self.cdp.boxes.drain(..) {
            out.push_str(&format!("The page put up a box that said \"{}\", which was accepted.\n", said.chars().take(300).collect::<String>()));
        }
        out
    }

    /// The current page as text, from character `start`: which tab it is, its title and
    /// address, then its text with the numbers.
    fn reading(&mut self, start: usize) -> Result<String, String> {
        let page = self.script("read()")?;
        let tabs = self.tabs()?;
        let place = self.order.iter().position(|id| *id == self.current).map_or(1, |i| i + 1);
        let status = self.state().map_or(0, |s| s.3);
        let text: Vec<char> = page["text"].as_str().unwrap_or_default().chars().collect();
        let mut out = self.news();
        out.push_str(&format!("Tab {place} of {}: {}\nAddress: {}\n", tabs.len(), page["title"].as_str().filter(|t| !t.is_empty()).unwrap_or("untitled"), page["url"].as_str().unwrap_or_default()));
        if status >= 400 {
            out.push_str(&format!("The server answered {status} for this address.\n"));
        }
        if start >= text.len() && !text.is_empty() {
            return Err(format!("The page has {} characters of text, so there's nothing from {start}.", text.len()));
        }
        if text.is_empty() {
            out.push_str("\nThe page has no text. browser_picture shows what it looks like.");
            return Ok(out);
        }
        let mut end = (start + READING).min(text.len());
        if end < text.len()
            && let Some(line) = text[start..end].iter().rposition(|c| *c == '\n').filter(|at| *at > READING / 2)
        {
            end = start + line;
        }
        out.push('\n');
        out.extend(&text[start..end]);
        if end < text.len() {
            out.push_str(&format!("\n\n[The page goes on: {} of its {} characters are above. browser_read with start {} gives the next part.]", end - start, text.len(), end + 1));
        }
        Ok(out)
    }

    fn show(&mut self, url: Option<&str>, started: bool) -> Result<Value, String> {
        if let Some(url) = url.filter(|u| !u.trim().is_empty()) {
            let url = address(url)?;
            let made = self.cdp.call("Target.createTarget", json!({"url": url}), None, QUICK)?;
            self.current = made["targetId"].as_str().unwrap_or_default().to_string();
        }
        Ok(json!({"started": started}))
    }

    fn verb(&mut self, verb: &str, args: &Value) -> Result<Value, String> {
        let number = |key: &str, what: &str| args[key].as_u64().ok_or_else(|| format!("{what} needs {key}: a whole number."));
        self.tabs()?;
        self.cdp.events.retain(|e| e["method"].as_str().is_some_and(|m| m.starts_with("Browser.download")));
        match verb {
            "open" => {
                let url = address(args["url"].as_str().unwrap_or_default())?;
                if args["new_tab"].as_bool() == Some(true) {
                    let made = self.cdp.call("Target.createTarget", json!({"url": "about:blank"}), None, QUICK)?;
                    self.current = made["targetId"].as_str().unwrap_or_default().to_string();
                    self.tabs()?;
                }
                let s = self.session()?;
                if !self.headless {
                    let _ = self.cdp.call("Target.activateTarget", json!({"targetId": self.current}), None, QUICK);
                }
                let went = self.cdp.call("Page.navigate", json!({"url": url}), Some(&s), LOAD)?;
                let error = went["errorText"].as_str().unwrap_or_default();
                if error == "net::ERR_ABORTED" {
                    // What Chromium says of an address that turned out to be a file to save.
                    let tabs = self.order.clone();
                    let was = self.state();
                    return self.after(&format!("{url} is a file to save, not a page."), was, &tabs);
                }
                if !error.is_empty() {
                    return Err(format!("{url} couldn't be opened: {}.", why(error)));
                }
                let loaded = self.settle(LOAD);
                let reading = self.reading(0)?;
                Ok(json!({"say": format!("{}{reading}", if loaded { "" } else { "The page is still loading; this is what it has so far.\n" })}))
            }
            "read" => Ok(json!({"say": self.reading(args["start"].as_u64().unwrap_or(1).saturating_sub(1) as usize)?})),
            "click" => {
                let n = number("number", "browser_click")?;
                let at = self.script(&format!("at({n})"))?;
                if at["gone"] == true {
                    return Err(gone(n));
                }
                if at["disabled"] == true {
                    return Err(format!("Number {n} is turned off on the page, so it can't be clicked."));
                }
                if at["kind"] == "file" {
                    return Err(format!("Number {n} picks a file to send, which the browser tools can't do yet."));
                }
                let (tabs, was, s) = (self.order.clone(), self.state(), self.session()?);
                if at["reached"] == true {
                    for (kind, buttons) in [("mouseMoved", 0), ("mousePressed", 1), ("mouseReleased", 0)] {
                        self.cdp.call("Input.dispatchMouseEvent", json!({"type": kind, "x": at["x"], "y": at["y"], "button": if kind == "mouseMoved" { "none" } else { "left" }, "buttons": buttons, "clickCount": 1}), Some(&s), QUICK)?;
                    }
                } else {
                    self.script(&format!("click({n})"))?;
                }
                let words = at["words"].as_str().filter(|w| !w.is_empty()).map(|w| format!(" \"{w}\"")).unwrap_or_default();
                self.after(&format!("Clicked number {n}{words}."), was, &tabs)
            }
            "fill" => {
                let n = number("number", "browser_fill")?;
                let text = args["text"].as_str().ok_or("browser_fill needs text: what to put in the field.")?;
                let filled = self.script(&format!("fill({n}, {})", json!(text)))?;
                if filled["gone"] == true {
                    return Err(gone(n));
                }
                match filled["error"].as_str() {
                    Some("locked") => return Err(format!("Number {n} can't be changed: the page has it turned off or read-only.")),
                    Some("file") => return Err(format!("Number {n} picks a file to send, which the browser tools can't do yet.")),
                    Some("option") => return Err(format!("Number {n} has no choice like that. Its choices: {}.", filled["options"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<Vec<_>>().join(" | "))),
                    Some(_) => return Err(format!("Number {n} isn't a field. Use browser_click on it.")),
                    None => {}
                }
                let s = self.session()?;
                if filled["insert"] == true {
                    let typed = if text.is_empty() { self.key(&s, "Delete", 46, "") } else { self.cdp.call("Input.insertText", json!({"text": text}), Some(&s), QUICK).map(|_| ()) };
                    typed?;
                }
                let what = match filled["held"].as_str() {
                    Some(held) => format!("Number {n} now holds \"{held}\"."),
                    None => format!("Put {} characters in number {n}.", text.chars().count()),
                };
                if args["submit"].as_bool() != Some(true) {
                    return Ok(json!({"say": format!("{}{what}", self.news())}));
                }
                let (tabs, was) = (self.order.clone(), self.state());
                if self.script(&format!("submit({n})"))? != true {
                    self.key(&s, "Enter", 13, "\r")?;
                }
                self.after(&format!("{what} Sent its form."), was, &tabs)
            }
            "back" => {
                let s = self.session()?;
                let history = self.cdp.call("Page.getNavigationHistory", json!({}), Some(&s), QUICK)?;
                let at = history["currentIndex"].as_u64().unwrap_or(0) as usize;
                let Some(entry) = at.checked_sub(1).and_then(|i| history["entries"].get(i)) else { return Err("There's no page to go back to in this tab.".into()) };
                let (tabs, was) = (self.order.clone(), self.state());
                self.cdp.call("Page.navigateToHistoryEntry", json!({"entryId": entry["id"]}), Some(&s), QUICK)?;
                self.after("Went back.", was, &tabs)
            }
            "tabs" => {
                let tabs = self.tabs()?;
                let lines: Vec<String> = tabs.iter().enumerate().map(|(i, t)| format!("Tab {}{}: {}\n  {}", i + 1, if t.id == self.current { ", the current one" } else { "" }, if t.title.is_empty() { "untitled" } else { &t.title }, t.url)).collect();
                Ok(json!({"say": format!("{}{}", self.news(), lines.join("\n"))}))
            }
            "switch_tab" | "close_tab" => {
                let n = number("tab", &format!("browser_{verb}"))? as usize;
                let tabs = self.tabs()?;
                let Some(tab) = n.checked_sub(1).and_then(|i| tabs.get(i)) else { return Err(format!("There's no tab {n}. There {} open; browser_tabs lists them.", if tabs.len() == 1 { "is 1 tab".to_string() } else { format!("are {} tabs", tabs.len()) })) };
                if verb == "close_tab" {
                    self.cdp.call("Target.closeTarget", json!({"targetId": tab.id}), None, QUICK)?;
                    self.cdp.pump(Duration::from_millis(300));
                    let left = self.tabs().map(|t| t.len()).unwrap_or(0);
                    return Ok(
                        json!({"say": if left == 0 { format!("Closed tab {n}, the last one, so the browser closed. browser_open starts it again.") } else { format!("Closed tab {n}. {} left; browser_tabs lists them.", if left == 1 { "1 tab is".to_string() } else { format!("{left} tabs are") }) }}),
                    );
                }
                self.current = tab.id.clone();
                let _ = self.cdp.call("Target.activateTarget", json!({"targetId": self.current}), None, QUICK);
                Ok(json!({"say": self.reading(0)?}))
            }
            "picture" => {
                let s = self.session()?;
                let mut params = json!({"format": "png"});
                if args["whole_page"].as_bool() == Some(true) {
                    let m = self.cdp.call("Page.getLayoutMetrics", json!({}), Some(&s), QUICK)?;
                    let (w, h) = (m["cssContentSize"]["width"].as_f64().unwrap_or(1280.0), m["cssContentSize"]["height"].as_f64().unwrap_or(800.0));
                    params["captureBeyondViewport"] = true.into();
                    params["clip"] = json!({"x": 0, "y": 0, "width": w, "height": h.min(TALLEST), "scale": 1});
                }
                let shot = self.cdp.call("Page.captureScreenshot", params, Some(&s), Duration::from_secs(60))?;
                let png = unbase64(shot["data"].as_str().unwrap_or_default());
                let file = home().join(PICTURE);
                if let Some(dir) = file.parent() {
                    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
                }
                std::fs::write(&file, &png).map_err(|e| format!("The picture couldn't be saved: {e}"))?;
                let tab = self.tabs()?.into_iter().find(|t| t.id == self.current);
                Ok(json!({"file": PICTURE, "bytes": png.len(), "say": format!("{}The page {} at {}", self.news(), tab.as_ref().map_or("", |t| t.title.as_str()), tab.as_ref().map_or("", |t| t.url.as_str()))}))
            }
            "download" => self.download(args),
            other => Err(format!("The browser has no {other}.")),
        }
    }

    fn key(&mut self, session: &str, key: &str, code: u32, text: &str) -> Result<(), String> {
        for kind in ["keyDown", "keyUp"] {
            let mut params = json!({"type": kind, "key": key, "code": key, "windowsVirtualKeyCode": code, "nativeVirtualKeyCode": code});
            if kind == "keyDown" && !text.is_empty() {
                params["text"] = text.into();
            }
            self.cdp.call("Input.dispatchKeyEvent", params, Some(session), QUICK)?;
        }
        Ok(())
    }

    /// Fetches an address with the browser, so with the page's cookies, and saves it in the home
    /// folder: in Downloads under its own name, or where `to` says.
    fn download(&mut self, args: &Value) -> Result<Value, String> {
        let url = address(args["url"].as_str().unwrap_or_default())?;
        let limit = Duration::from_secs(args["timeout_secs"].as_u64().unwrap_or(120).clamp(1, 1800));
        let s = self.session()?;
        let tree = self.cdp.call("Page.getFrameTree", json!({}), Some(&s), QUICK)?;
        let frame = tree["frameTree"]["frame"]["id"].as_str().unwrap_or_default().to_string();
        let got = self.cdp.call("Network.loadNetworkResource", json!({"frameId": frame, "url": url, "options": {"disableCache": false, "includeCredentials": true}}), Some(&s), limit)?;
        let r = &got["resource"];
        if r["success"] != true {
            let status = r["httpStatusCode"].as_u64().unwrap_or(0);
            return Err(if status >= 400 { format!("{url} couldn't be downloaded: the server answered {status}.") } else { format!("{url} couldn't be downloaded: {}.", why(r["netErrorName"].as_str().unwrap_or("it didn't come"))) });
        }
        let stream = r["stream"].as_str().ok_or("The download came with nothing in it.")?.to_string();
        let named = r["headers"].as_object().into_iter().flatten().find(|(k, _)| k.eq_ignore_ascii_case("content-disposition")).and_then(|(_, v)| disposition(v.as_str()?));
        let name = named.unwrap_or_else(|| file_name(url.split(['?', '#']).next().unwrap_or_default().trim_end_matches('/').rsplit('/').next().unwrap_or_default()));
        let to = match args["to"].as_str().map(str::trim).filter(|t| !t.is_empty()) {
            Some(to) => confined(to, &name)?,
            None => unique(&confined("Downloads", &name)?),
        };
        let part = to.with_file_name(format!(".{}.part", to.file_name().unwrap_or_default().to_string_lossy()));
        let mut file = std::fs::File::create(&part).map_err(|e| format!("The download couldn't be saved: {e}"))?;
        let (began, mut size) = (Instant::now(), 0u64);
        let done = loop {
            let chunk = match self.cdp.call("IO.read", json!({"handle": stream, "size": 1 << 20}), Some(&s), limit) {
                Ok(c) => c,
                Err(e) => break Err(e),
            };
            let data = chunk["data"].as_str().unwrap_or_default();
            let bytes = if chunk["base64Encoded"] == true { unbase64(data) } else { data.as_bytes().to_vec() };
            size += bytes.len() as u64;
            if let Err(e) = file.write_all(&bytes) {
                break Err(format!("The download couldn't be saved: {e}"));
            }
            if chunk["eof"] == true {
                break Ok(());
            }
            if size > LARGEST {
                break Err("The file is over 2 GB, the most the browser saves, so it was stopped.".to_string());
            }
            if began.elapsed() > limit {
                break Err(format!("The download took longer than {} seconds, so it was stopped. Give timeout_secs for a longer wait.", limit.as_secs()));
            }
        };
        let _ = self.cdp.call("IO.close", json!({"handle": stream}), Some(&s), QUICK);
        drop(file);
        if let Err(e) = done.and_then(|_| std::fs::rename(&part, &to).map_err(|e| format!("The download couldn't be saved: {e}"))) {
            let _ = std::fs::remove_file(&part);
            return Err(e);
        }
        let shown = to.strip_prefix(home().canonicalize().unwrap_or_else(|_| home())).unwrap_or(&to).display().to_string();
        Ok(json!({"say": format!("{}Saved {} in your home folder as {shown}.", self.news(), amount(size)), "path": shown, "bytes": size}))
    }
}

fn gone(n: u64) -> String {
    format!("There's no number {n} on the page now. Read it again with browser_read: a page that loaded again numbers its links afresh.")
}

/// A size in words.
fn amount(bytes: u64) -> String {
    match bytes {
        b if b < 1024 => format!("{b} bytes"),
        b if b < 1024 * 1024 => format!("{:.1} KB", b as f64 / 1024.0),
        b => format!("{:.1} MB", b as f64 / 1048576.0),
    }
}

/// Chromium's reason a page didn't open, in words, with its own name for it after.
fn why(error: &str) -> String {
    let words = match error.trim_start_matches("net::") {
        "ERR_NAME_NOT_RESOLVED" => "no site was found by that name",
        "ERR_INTERNET_DISCONNECTED" | "ERR_NETWORK_CHANGED" | "ERR_ADDRESS_UNREACHABLE" | "ERR_NETWORK_UNREACHABLE" | "ERR_NETWORK_ACCESS_DENIED" => "the network can't be reached",
        "ERR_CONNECTION_REFUSED" => "nothing answers at that address",
        "ERR_CONNECTION_TIMED_OUT" | "ERR_TIMED_OUT" => "the site took too long to answer",
        "ERR_FILE_NOT_FOUND" => "there's no file there",
        "ERR_BLOCKED_BY_ADMINISTRATOR" | "ERR_BLOCKED_BY_CLIENT" => "the browser doesn't open that kind of address",
        e if e.starts_with("ERR_CERT_") || e.starts_with("ERR_SSL_") => "the site's certificate couldn't be trusted",
        _ => return error.to_string(),
    };
    format!("{words} ({error})")
}

/// An address as the browser takes it: http, https and file as they are, a path as a file, and
/// a bare site name with https in front.
fn address(url: &str) -> Result<String, String> {
    let u = url.trim();
    if u.is_empty() {
        return Err("Give an address to open, like https://example.com.".into());
    }
    let lower = u.to_ascii_lowercase();
    if lower == "about:blank" || ["http://", "https://", "file://"].iter().any(|s| lower.starts_with(s)) {
        return Ok(u.to_string());
    }
    if u.starts_with('/') {
        return Ok(format!("file://{u}"));
    }
    if let Some(rest) = u.strip_prefix("~/") {
        return Ok(format!("file://{}", home().join(rest).display()));
    }
    // "site:8080" and "example.com:8443/x" are a site and its port, not a kind of address.
    let port = |rest: &str| rest.split('/').next().is_some_and(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()));
    let scheme = lower.split_once(':').filter(|(s, rest)| !s.is_empty() && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'+' || b == b'-') && !port(rest));
    match scheme {
        Some((s, _)) => Err(format!("The browser tools open http, https and file addresses, not {s}: ones.")),
        None if lower.starts_with("localhost") || lower.starts_with("127.") || lower.starts_with("[::1]") => Ok(format!("http://{u}")),
        None => Ok(format!("https://{u}")),
    }
}

/// A name safe for a file in a folder: no folders in it, no dots alone, never empty.
fn file_name(name: &str) -> String {
    let decoded = percent(name);
    let clean: String = decoded.rsplit(['/', '\\']).next().unwrap_or_default().chars().filter(|c| !c.is_control()).take(180).collect();
    let clean = clean.trim().trim_start_matches('.').to_string();
    if clean.is_empty() { "download".into() } else { clean }
}

/// %41 as A, where what comes out is text.
fn percent(text: &str) -> String {
    let bytes = text.as_bytes();
    let (mut out, mut i) = (Vec::with_capacity(bytes.len()), 0);
    while i < bytes.len() {
        let hex = (bytes[i] == b'%').then(|| text.get(i + 1..i + 3).and_then(|h| u8::from_str_radix(h, 16).ok())).flatten();
        out.push(hex.unwrap_or(bytes[i]));
        i += if hex.is_some() { 3 } else { 1 };
    }
    String::from_utf8(out).unwrap_or_else(|_| text.to_string())
}

/// The file name a server gave with a download.
fn disposition(header: &str) -> Option<String> {
    let starred = header.split(';').map(str::trim).find_map(|p| p.strip_prefix("filename*=")).and_then(|v| v.rsplit('\'').next()).map(percent);
    let plain = header.split(';').map(str::trim).find_map(|p| p.strip_prefix("filename=")).map(|v| v.trim_matches('"').to_string());
    starred.or(plain).map(|n| file_name(&n)).filter(|n| n != "download")
}

/// `path`, or the first of "name (1).ext", "name (2).ext" that isn't there yet.
fn unique(path: &Path) -> PathBuf {
    if !path.exists() {
        return path.to_path_buf();
    }
    let stem = path.file_stem().unwrap_or_default().to_string_lossy().to_string();
    let ext = path.extension().map(|e| format!(".{}", e.to_string_lossy())).unwrap_or_default();
    (1..).map(|n| path.with_file_name(format!("{stem} ({n}){ext}"))).find(|p| !p.exists()).unwrap_or_else(|| path.to_path_buf())
}

/// Where a download is saved: `to` inside the home folder, a relative path from it. A folder
/// (one that's there, or a path ending in /) gets the file's own `name` in it. Err when the
/// place is outside the home folder, by its name or through a link.
fn confined(to: &str, name: &str) -> Result<PathBuf, String> {
    let outside = || "Downloads are saved only in your home folder. Give a place inside it.".to_string();
    let home = home().canonicalize().map_err(|e| e.to_string())?;
    let path = match to.strip_prefix("~/") {
        Some(rest) => home.join(rest),
        None => home.join(to),
    };
    if path.components().any(|c| matches!(c, Component::ParentDir)) {
        return Err(outside());
    }
    let path = if to.ends_with('/') || path.is_dir() { path.join(name) } else { path };
    let dir = path.parent().ok_or_else(outside)?;
    // Checked before anything is made, so a place outside the home folder gets no folders.
    let mut there = dir;
    while !there.exists() {
        there = there.parent().ok_or_else(outside)?;
    }
    if !there.canonicalize().map_err(|e| e.to_string())?.starts_with(&home) {
        return Err(outside());
    }
    std::fs::create_dir_all(dir).map_err(|e| format!("The download couldn't be saved: {e}"))?;
    let dir = dir.canonicalize().map_err(|e| e.to_string())?;
    if !dir.starts_with(&home) {
        return Err(outside());
    }
    Ok(dir.join(path.file_name().ok_or_else(outside)?))
}

/// Base64 as Chromium sends pictures and files; what isn't base64 is skipped.
fn unbase64(text: &str) -> Vec<u8> {
    let mut out = Vec::with_capacity(text.len() / 4 * 3);
    let (mut held, mut bits) = (0u32, 0);
    for b in text.bytes() {
        let v = match b {
            b'A'..=b'Z' => b - b'A',
            b'a'..=b'z' => b - b'a' + 26,
            b'0'..=b'9' => b - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => continue,
        };
        held = held << 6 | u32::from(v);
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((held >> bits) as u8);
            held &= (1 << bits) - 1;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chromium_never_gets_a_flag_that_turns_its_sandbox_off_and_a_sandbox_that_fails_is_known() {
        assert!(FLAGS.iter().all(|f| !f.contains("sandbox") && !f.contains("disable-seccomp") && !f.contains("single-process") && !f.contains("no-zygote")), "{FLAGS:?}");
        for said in [
            "Check failed: sys_chroot(\"/proc/self/fdinfo/\") == 0",
            "[489:489:1204/043836.845747:FATAL:content/browser/zygote_host/zygote_host_impl_linux.cc:254] Failed to receive hello message from zygote",
            "[551:551:1204/043837.776772:ERROR:content/browser/zygote_host/zygote_host_impl_linux.cc:130] No usable sandbox! If this is a Debian system, please install the chromium-sandbox package to solve this problem.",
            "[12:12:1204/043835.1:ERROR:content/browser/zygote_host/zygote_host_impl_linux.cc:101] Running as root without --no-sandbox is not supported. See https://crbug.com/638180.",
        ] {
            assert!(sandbox_failed(said), "{said}");
        }
        assert!(!sandbox_failed("[1:1:1204/0.1:ERROR:ui/ozone/platform/wayland/common/drm_render_node_path_finder.cc:40] drmGetDevices2() has not found any devices") && !sandbox_failed(""));
        assert!(UNSAFE.starts_with("The web browser can't run safely on this computer"));
    }

    #[test]
    fn addresses_are_http_https_or_files_and_a_bare_name_gets_https() {
        assert_eq!(address("example.com/a?b=1").unwrap(), "https://example.com/a?b=1");
        assert_eq!(address(" https://example.com ").unwrap(), "https://example.com");
        assert_eq!(address("localhost:8000/x").unwrap(), "http://localhost:8000/x");
        assert_eq!(address("example.com:8443").unwrap(), "https://example.com:8443");
        assert_eq!(address("127.0.0.1:8000").unwrap(), "http://127.0.0.1:8000");
        assert_eq!(address("/home/rivet/a.html").unwrap(), "file:///home/rivet/a.html");
        assert_eq!(address("about:blank").unwrap(), "about:blank");
        for refused in ["chrome://settings", "javascript:alert(1)", "data:text/html,hi", "view-source:https://example.com"] {
            assert!(address(refused).unwrap_err().starts_with("The browser tools open http, https and file addresses"), "{refused}");
        }
        assert!(address("  ").is_err());
    }

    #[test]
    fn a_downloads_name_has_no_folders_in_it() {
        assert_eq!(file_name("report%20final.pdf"), "report final.pdf");
        assert_eq!(file_name("../../etc/passwd"), "passwd");
        assert_eq!(file_name("..%2F..%2Fx"), "x");
        assert_eq!(file_name(".bashrc"), "bashrc");
        assert_eq!(file_name(""), "download");
        assert_eq!(disposition("attachment; filename=\"a b.csv\"").as_deref(), Some("a b.csv"));
        assert_eq!(disposition("attachment; filename*=UTF-8''na%C3%AFve.txt; filename=x.txt").as_deref(), Some("naïve.txt"));
        assert_eq!(disposition("inline"), None);
    }

    #[test]
    fn a_download_is_saved_only_inside_the_home_folder() {
        let dir = std::env::temp_dir().join(format!("rivet-browser-test-{}", std::process::id()));
        let home = dir.join("home");
        std::fs::create_dir_all(home.join("Downloads")).unwrap();
        std::fs::create_dir_all(dir.join("outside")).unwrap();
        std::os::unix::fs::symlink(dir.join("outside"), home.join("way-out")).unwrap();
        // HOME is this test's alone: the other tests here don't read it.
        unsafe { std::env::set_var("HOME", &home) };
        let real = home.canonicalize().unwrap();
        assert_eq!(confined("Downloads", "a.txt").unwrap(), real.join("Downloads/a.txt"));
        assert_eq!(confined("site/data/", "a.txt").unwrap(), real.join("site/data/a.txt"));
        assert_eq!(confined("~/notes/b.txt", "a.txt").unwrap(), real.join("notes/b.txt"));
        for outside in ["../x.txt", "Downloads/../../x.txt", "way-out/x.txt", "way-out/deeper/x.txt"] {
            assert!(confined(outside, "a.txt").unwrap_err().starts_with("Downloads are saved only in your home folder"), "{outside}");
        }
        assert!(!dir.join("outside/deeper").exists(), "nothing is made outside the home folder");
        std::fs::write(real.join("Downloads/a.txt"), "x").unwrap();
        assert_eq!(unique(&real.join("Downloads/a.txt")), real.join("Downloads/a (1).txt"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn base64_comes_back_as_bytes_and_reasons_come_in_words() {
        assert_eq!(unbase64("aGVsbG8sIHdvcmxk"), b"hello, world");
        assert_eq!(unbase64("aGk=\n"), b"hi");
        assert_eq!(why("net::ERR_NAME_NOT_RESOLVED"), "no site was found by that name (net::ERR_NAME_NOT_RESOLVED)");
        assert_eq!(why("net::ERR_SOMETHING_NEW"), "net::ERR_SOMETHING_NEW");
        assert_eq!(amount(2048), "2.0 KB");
    }
}
