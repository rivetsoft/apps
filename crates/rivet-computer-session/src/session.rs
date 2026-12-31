//! The session: Softcore with no screen, drawing in software at a fixed size, with Rivet Shell,
//! under its own session bus. It's started by the first call that needs it and runs under a
//! small supervisor (`serve`), which stops it when it goes unused for a while. Everything it
//! keeps is in one folder ([dir]), which is in memory in a container, so a computer that sleeps
//! wakes with none.

use std::io::{BufRead, BufReader, Write};
use std::os::unix::fs::DirBuilderExt;
use std::os::unix::net::UnixStream;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant, SystemTime};

use serde_json::{Value, json};

/// The session's size, the design's: big enough for two windows side by side, small enough to
/// draw in software.
pub const SIZE: (u32, u32) = (1280, 800);
/// How long the session runs with no call, unless the start says otherwise.
pub const IDLE: u64 = 300;

/// Where the session keeps its files: RIVET_COMPUTER_SESSION_DIR, else /run/rivet-computer.
pub fn dir() -> PathBuf {
    std::env::var_os("RIVET_COMPUTER_SESSION_DIR").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("/run/rivet-computer"))
}

/// A running session, as its supervisor wrote it down.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Session {
    pub supervisor: i32,
    /// The process group of the session bus, Softcore and what they started.
    pub group: i32,
    pub wayland: PathBuf,
    pub softcore: PathBuf,
    pub size: (u32, u32),
}

impl Session {
    fn text(&self) -> String {
        format!("supervisor={}\ngroup={}\nwayland={}\nsoftcore={}\nsize={}x{}\n", self.supervisor, self.group, self.wayland.display(), self.softcore.display(), self.size.0, self.size.1)
    }

    pub fn parse(text: &str) -> Option<Session> {
        let get = |k: &str| text.lines().find_map(|l| l.strip_prefix(k)?.strip_prefix('='));
        let (w, h) = get("size")?.split_once('x')?;
        Some(Session { supervisor: get("supervisor")?.parse().ok()?, group: get("group")?.parse().ok()?, wayland: get("wayland")?.into(), softcore: get("softcore")?.into(), size: (w.parse().ok()?, h.parse().ok()?) })
    }
}

fn file(name: &str) -> PathBuf {
    dir().join(name)
}

fn alive(pid: i32) -> bool {
    pid > 0 && unsafe { libc::kill(pid, 0) } == 0
}

fn signal_group(group: i32, signal: i32) {
    if group > 1 {
        unsafe { libc::kill(-group, signal) };
    }
}

/// Asks Softcore something over its socket, as `softcore msg` does.
pub fn ask(socket: &Path, words: &[&str]) -> Result<Value, String> {
    let mut stream = UnixStream::connect(socket).map_err(|e| format!("The screen didn't answer ({e})."))?;
    stream.set_read_timeout(Some(Duration::from_secs(30))).map_err(|e| e.to_string())?;
    writeln!(stream, "{}", json!(words)).map_err(|e| e.to_string())?;
    let mut line = String::new();
    BufReader::new(&stream).read_line(&mut line).map_err(|e| format!("The screen didn't answer ({e})."))?;
    let v: Value = serde_json::from_str(line.trim()).map_err(|_| "The screen gave an answer that couldn't be read.".to_string())?;
    match v.get("error").and_then(Value::as_str) {
        Some(e) => Err(e.to_string()),
        None => Ok(v.get("ok").cloned().unwrap_or(Value::Null)),
    }
}

/// The running session, when there is one that answers.
pub fn running() -> Option<Session> {
    let s = Session::parse(&std::fs::read_to_string(file("session")).ok()?)?;
    (alive(s.supervisor) && ask(&s.softcore, &["version"]).is_ok()).then_some(s)
}

/// Marks the session used now, which keeps it from stopping.
pub fn touch() {
    let path = file("used");
    if let Ok(f) = std::fs::OpenOptions::new().create(true).truncate(false).write(true).open(&path) {
        let _ = f.set_modified(SystemTime::now());
    }
}

fn idle_for() -> Duration {
    std::fs::metadata(file("used")).and_then(|m| m.modified()).ok().and_then(|t| t.elapsed().ok()).unwrap_or_default()
}

/// The running session, started first when there's none. Also says how long starting took.
pub fn ensure(idle: u64) -> Result<(Session, Option<f64>), String> {
    touch_dir()?;
    if let Some(s) = running() {
        touch();
        return Ok((s, None));
    }
    let lock = file("starting");
    let began = Instant::now();
    loop {
        match std::fs::OpenOptions::new().write(true).create_new(true).open(&lock) {
            Ok(_) => break,
            // Another call is starting it: wait for that one.
            Err(_) if std::fs::metadata(&lock).and_then(|m| m.modified()).ok().and_then(|t| t.elapsed().ok()).is_some_and(|e| e < Duration::from_secs(90)) => {
                std::thread::sleep(Duration::from_millis(200));
                if let Some(s) = running() {
                    touch();
                    return Ok((s, None));
                }
            }
            Err(_) => {
                let _ = std::fs::remove_file(&lock);
            }
        }
    }
    let started = start(idle);
    let _ = std::fs::remove_file(&lock);
    started.map(|s| (s, Some(began.elapsed().as_secs_f64())))
}

pub(crate) fn touch_dir() -> Result<(), String> {
    std::fs::DirBuilder::new().recursive(true).mode(0o700).create(dir()).map_err(|e| format!("The screen couldn't start: {} can't be made ({e}).", dir().display()))
}

fn start(idle: u64) -> Result<Session, String> {
    stop();
    let log = std::fs::OpenOptions::new().create(true).write(true).truncate(true).open(file("log")).map_err(|e| e.to_string())?;
    let me = std::env::current_exe().map_err(|e| e.to_string())?;
    let mut c = Command::new(me);
    c.args(["serve", "--idle", &idle.to_string()]).stdin(Stdio::null()).stdout(log.try_clone().map_err(|e| e.to_string())?).stderr(log).process_group(0);
    let mut supervisor = c.spawn().map_err(|e| format!("The screen couldn't start: {e}"))?;
    let deadline = Instant::now() + Duration::from_secs(60);
    let session = loop {
        if let Some(s) = running() {
            break s;
        }
        if let Ok(Some(_)) = supervisor.try_wait() {
            return Err(format!("The screen couldn't start. It said: {}", last_line(&std::fs::read_to_string(file("log")).unwrap_or_default())));
        }
        if Instant::now() > deadline {
            stop();
            return Err("The screen took longer than 60 seconds to start, so it was stopped. Try again in a minute.".into());
        }
        std::thread::sleep(Duration::from_millis(100));
    };
    // Rivet Shell's panel and wallpaper, which make it a desktop, come a moment after Softcore.
    let shell = Instant::now() + Duration::from_secs(15);
    while Instant::now() < shell && ask(&session.softcore, &["layers"]).ok().and_then(|l| l.as_array().map(Vec::len)).unwrap_or(0) < 2 {
        std::thread::sleep(Duration::from_millis(100));
    }
    touch();
    Ok(session)
}

fn last_line(text: &str) -> String {
    text.lines().rev().find(|l| !l.trim().is_empty()).unwrap_or("nothing").trim().to_string()
}

/// Stops the session and what runs in it. Says whether one was running.
pub fn stop() -> bool {
    let Some(s) = std::fs::read_to_string(file("session")).ok().and_then(|t| Session::parse(&t)) else { return false };
    let _ = std::fs::remove_file(file("session"));
    let was = alive(s.supervisor);
    signal_group(s.group, libc::SIGTERM);
    let until = Instant::now() + Duration::from_secs(5);
    while Instant::now() < until && (alive(s.supervisor) || group_alive(s.group)) {
        std::thread::sleep(Duration::from_millis(100));
    }
    signal_group(s.group, libc::SIGKILL);
    if alive(s.supervisor) {
        unsafe { libc::kill(s.supervisor, libc::SIGKILL) };
    }
    was
}

fn group_alive(group: i32) -> bool {
    group > 1 && unsafe { libc::kill(-group, 0) } == 0
}

/// Quotes a word for `sh -c`.
pub fn quote(word: &str) -> String {
    format!("'{}'", word.replace('\'', "'\\''"))
}

/// The supervisor: starts the session, writes it down, and stops it when it has gone unused for
/// `idle` seconds, when it's told to stop, or when Softcore ends.
pub fn serve(idle: u64) -> Result<(), String> {
    touch_dir()?;
    let runtime = dir().join("runtime");
    let _ = std::fs::DirBuilder::new().recursive(true).mode(0o700).create(&runtime);
    // Blur and animations off: drawn in software, they cost about three times the CPU at rest.
    std::fs::write(file("softcore"), "blur=off\nanimations=off\n").map_err(|e| e.to_string())?;
    // The shell's own settings for this session: no dimming or locking when nobody types, since
    // nobody does between a Rivet's calls.
    let config = dir().join("config");
    std::fs::create_dir_all(config.join("rivet-shell")).map_err(|e| e.to_string())?;
    // The dock's pinned apps are the shell's own, with the web browser after them when the
    // computer has one.
    let dock = if which(crate::browser::PROGRAM) { format!("dock_apps=rivet-files,rivet-terminal,rivet-edit,rivet-notes,{}\n", crate::browser::APP_ID) } else { String::new() };
    std::fs::write(config.join("rivet-shell/settings"), format!("idle_on=false\n{dock}")).map_err(|e| e.to_string())?;
    let shell = format!("env XDG_CONFIG_HOME={} rivet-shell", quote(&config.to_string_lossy()));
    let (w, h) = SIZE;
    let softcore = ["softcore", "--headless", "--size", &format!("{w}x{h}"), "--spawn", &shell];
    let mut c = if which("dbus-run-session") { Command::new("dbus-run-session") } else { Command::new("softcore") };
    if which("dbus-run-session") {
        c.arg("--").args(softcore);
    } else {
        c.args(&softcore[1..]);
    }
    for k in ["WAYLAND_DISPLAY", "WAYLAND_SOCKET", "DISPLAY", "SOFTCORE_SOCKET", "DBUS_SESSION_BUS_ADDRESS"] {
        c.env_remove(k);
    }
    // The Rivetsoft desktop, as its login entry starts it: its apps open what rivet-desktop's
    // rivetsoft-mimeapps.list says.
    c.env("XDG_RUNTIME_DIR", &runtime).env("SOFTCORE_CONFIG", file("softcore")).env("XDG_CURRENT_DESKTOP", "Rivetsoft:softcore").env("XDG_SESSION_DESKTOP", "rivetsoft").stdin(Stdio::null()).stdout(Stdio::piped()).process_group(0);
    if let Some(home) = std::env::var_os("HOME") {
        c.current_dir(home);
    }
    let mut child = c.spawn().map_err(|e| format!("Softcore couldn't start: {e}"))?;
    let group = child.id() as i32;
    let mut out = BufReader::new(child.stdout.take().ok_or("Softcore gave no output.")?);
    let (mut wayland, mut socket) = (None, None);
    let mut line = String::new();
    while (wayland.is_none() || socket.is_none()) && out.read_line(&mut line).unwrap_or(0) > 0 {
        if let Some(v) = line.trim().strip_prefix("WAYLAND_DISPLAY=") {
            wayland = Some(runtime.join(v));
        } else if let Some(v) = line.trim().strip_prefix("SOFTCORE_SOCKET=") {
            socket = Some(PathBuf::from(v));
        } else {
            print!("{line}");
        }
        line.clear();
    }
    let (Some(wayland), Some(softcore)) = (wayland, socket) else {
        signal_group(group, libc::SIGKILL);
        return Err("Softcore ended before it was up.".into());
    };
    std::thread::spawn(move || {
        let _ = std::io::copy(&mut out, &mut std::io::stdout());
    });
    let session = Session { supervisor: std::process::id() as i32, group, wayland, softcore, size: SIZE };
    let tmp = file("session.new");
    std::fs::write(&tmp, session.text()).and_then(|_| std::fs::rename(&tmp, file("session"))).map_err(|e| e.to_string())?;
    touch();
    let idle = Duration::from_secs(idle.max(10));
    let why = loop {
        std::thread::sleep(Duration::from_secs(2));
        if let Ok(Some(_)) = child.try_wait() {
            break "Softcore ended";
        }
        if std::fs::read_to_string(file("session")).ok().and_then(|t| Session::parse(&t)) != Some(session.clone()) {
            break "told to stop";
        }
        if idle_for() > idle {
            break "unused";
        }
    };
    println!("rivet-computer-session: stopping the session ({why})");
    if std::fs::read_to_string(file("session")).ok().and_then(|t| Session::parse(&t)) == Some(session.clone()) {
        let _ = std::fs::remove_file(file("session"));
    }
    signal_group(group, libc::SIGTERM);
    let until = Instant::now() + Duration::from_secs(5);
    while Instant::now() < until && group_alive(group) {
        let _ = child.try_wait();
        std::thread::sleep(Duration::from_millis(100));
    }
    signal_group(group, libc::SIGKILL);
    let _ = child.wait();
    Ok(())
}

pub(crate) fn which(program: &str) -> bool {
    std::env::var_os("PATH").is_some_and(|p| std::env::split_paths(&p).any(|d| d.join(program).is_file()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_session_is_written_down_and_read_back() {
        let s = Session { supervisor: 12, group: 13, wayland: "/run/rivet-computer/runtime/wayland-1".into(), softcore: "/run/rivet-computer/runtime/softcore.sock".into(), size: (1280, 800) };
        assert_eq!(Session::parse(&s.text()), Some(s));
        assert_eq!(Session::parse("supervisor=1\n"), None);
    }

    #[test]
    fn words_are_quoted_for_the_shell() {
        assert_eq!(quote("Notes"), "'Notes'");
        assert_eq!(quote("it's $HOME"), "'it'\\''s $HOME'");
    }
}
