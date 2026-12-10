//! The start page as a systemd user service, so it's there whenever the person is logged in:
//! `~/.config/systemd/user/rivet-bookmarks.service`, running `rivet-bookmarks serve`.
//!
//! The unit runs the installed program (~/.local/bin), not whichever copy turned it on, so a
//! build run from a source folder doesn't leave the start page pointing at a file that goes away.
//! An install or update (`--install-desktop-entry`) and opening the window both put a unit
//! that points elsewhere right, and an install restarts it so the new program serves the page.

use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use crate::store::{self, Settings};

pub const UNIT: &str = "rivet-bookmarks.service";

/// The first line of every unit this program writes, so a unit someone wrote by hand is left alone.
const MADE_BY: &str = "# Made by Rivet Bookmarks";

pub fn unit_path() -> PathBuf {
    rivet_xdg::places::config_home().join("systemd/user").join(UNIT)
}

/// The unit's text, running `exe`.
pub fn unit_text(exe: &Path) -> String {
    format!(
        "{MADE_BY} (Preferences, Start page). Turning the start page off there removes it.\n[Unit]\nDescription=Rivet Bookmarks start page\nAfter=default.target\n\n[Service]\nType=simple\nExecStart=\"{}\" serve\nRestart=on-failure\nRestartSec=3\n\n[Install]\nWantedBy=default.target\n",
        exe.display()
    )
}

/// The program a unit runs.
pub fn unit_program(text: &str) -> Option<PathBuf> {
    let line = text.lines().find_map(|l| l.trim().strip_prefix("ExecStart="))?.trim();
    let line = line.trim_start_matches(['-', '@', '+', '!', ':']);
    let path = match line.strip_prefix('"') {
        Some(rest) => rest.split('"').next()?,
        None => line.split_whitespace().next()?,
    };
    Some(PathBuf::from(path))
}

fn runnable(p: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    std::fs::metadata(p).is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
}

/// Where installs put the program: $XDG_BIN_HOME, else ~/.local/bin.
pub fn installed_program() -> PathBuf {
    std::env::var_os("XDG_BIN_HOME").filter(|d| !d.is_empty()).map(PathBuf::from).unwrap_or_else(|| rivet_xdg::places::home().join(".local/bin")).join("rivet-bookmarks")
}

/// What the unit should run: the installed program when there is one, else this one.
pub fn program() -> Result<PathBuf, String> {
    let installed = installed_program();
    if runnable(&installed) {
        return Ok(installed);
    }
    std::env::current_exe().and_then(std::fs::canonicalize).ok().filter(|p| runnable(p)).ok_or_else(|| "Couldn't find the rivet-bookmarks program. Install Rivet Bookmarks again, then turn the start page on.".to_string())
}

fn systemctl(args: &[&str]) -> Result<String, String> {
    let out = Command::new("systemctl").arg("--user").args(args).stdin(Stdio::null()).output().map_err(|_| "The start page needs systemd to run with your session, and it isn't running here.".to_string())?;
    let text = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if out.status.success() { Ok(text) } else { Err(String::from_utf8_lossy(&out.stderr).trim().to_string()) }
}

/// Start (or start again) the unit now, then wait a little to see it answer.
fn start_now() -> Result<(), String> {
    let _ = systemctl(&["reset-failed", UNIT]);
    systemctl(&["restart", UNIT]).map_err(|e| format!("The start page didn't start: {e}"))?;
    let until = Instant::now() + Duration::from_secs(4);
    loop {
        let s = status();
        match s.state {
            State::Running => return Ok(()),
            State::Failed(why) if Instant::now() > until - Duration::from_secs(2) => return Err(format!("The start page didn't start: {why}")),
            _ if Instant::now() > until => return Err(format!("The start page didn't start: {}", s.describe())),
            _ => std::thread::sleep(Duration::from_millis(200)),
        }
    }
}

/// Write the unit, and start it now and with each session.
pub fn install() -> Result<(), String> {
    rivet_xdg::install::refuse_dev("a service")?;
    let port = Settings::load().port;
    if answering(port) == Answer::Other {
        return Err(taken(port));
    }
    store::write_atomic(&unit_path(), &unit_text(&program()?)).map_err(|e| format!("Couldn't write the service: {e}"))?;
    systemctl(&["daemon-reload"])?;
    systemctl(&["enable", UNIT]).map_err(|e| format!("The start page couldn't be turned on: {e}"))?;
    start_now()
}

/// Stop it, and take the unit away.
pub fn remove() -> Result<(), String> {
    let _ = systemctl(&["disable", "--now", UNIT]);
    match std::fs::remove_file(unit_path()) {
        Ok(()) => {}
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => return Err(format!("Couldn't remove the service: {e}")),
    }
    let _ = systemctl(&["daemon-reload"]);
    let _ = systemctl(&["reset-failed", UNIT]);
    Ok(())
}

/// Start it now: turning it on first if it isn't.
pub fn start() -> Result<(), String> {
    if !unit_path().is_file() {
        return install();
    }
    repair(false)?;
    start_now()
}

/// Stop it until it's started again or the next login.
pub fn stop() -> Result<(), String> {
    systemctl(&["stop", UNIT]).map(|_| ()).map_err(|e| format!("Couldn't stop the start page: {e}"))
}

/// Make a unit this program wrote run the program it should, and start it again when that
/// changed or `restart` asks (an update, whose new program should serve the page). Nothing when
/// the start page isn't turned on, or the unit is someone's own. What it did, in words.
pub fn repair(restart: bool) -> Result<Option<String>, String> {
    if rivet_xdg::install::is_dev_build() {
        return Ok(None);
    }
    let Ok(text) = std::fs::read_to_string(unit_path()) else { return Ok(None) };
    if !text.starts_with(MADE_BY) {
        return Ok(None);
    }
    let exe = program()?;
    let changed = text != unit_text(&exe);
    if changed {
        store::write_atomic(&unit_path(), &unit_text(&exe)).map_err(|e| format!("Couldn't write the service: {e}"))?;
        systemctl(&["daemon-reload"])?;
    }
    let on = systemctl(&["is-enabled", UNIT]).is_ok_and(|s| s == "enabled");
    if !(on && (changed || restart)) {
        return Ok(changed.then(|| format!("The start page's service now runs {}.", exe.display())));
    }
    start_now()?;
    Ok(Some(if changed { format!("The start page's service now runs {}, and is running again.", exe.display()) } else { "The start page started again with the new program.".into() }))
}

/// Who answers on a port.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Answer {
    Nobody,
    /// A start page (this program's server: it serves this program's icon).
    Us,
    Other,
}

pub fn answering(port: u16) -> Answer {
    let Ok(mut s) = TcpStream::connect_timeout(&SocketAddr::from(([127, 0, 0, 1], port)), Duration::from_millis(250)) else { return Answer::Nobody };
    let _ = s.set_read_timeout(Some(Duration::from_secs(1)));
    let _ = s.set_write_timeout(Some(Duration::from_secs(1)));
    let _ = write!(s, "GET /favicon.svg HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n");
    let mut body = Vec::new();
    let _ = s.take(256 * 1024).read_to_end(&mut body);
    let body = String::from_utf8_lossy(&body);
    if body.starts_with("HTTP/1.1 200") && (body.ends_with(crate::gui::ICON.retro) || body.ends_with(crate::gui::ICON.modern)) { Answer::Us } else { Answer::Other }
}

fn taken(port: u16) -> String {
    format!("Another program is using port {port}. Choose another port in Preferences.")
}

/// How the start page is doing.
#[derive(Clone, Debug, PartialEq)]
pub enum State {
    /// Not running, and not turned on.
    Off,
    /// Turned on, and stopped for now (`service stop`).
    Stopped,
    Starting,
    Running,
    /// Running, but started by hand rather than by the service.
    ByHand,
    /// Turned on and not running, with the reason.
    Failed(String),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Status {
    /// The unit is there and turned on.
    pub on: bool,
    pub state: State,
    pub port: u16,
}

/// What systemd and the port say, gathered so the judgment can be tested.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Facts {
    pub unit: bool,
    pub enabled: bool,
    /// ActiveState: active, activating, inactive, failed…
    pub active: String,
    /// SubState: running, auto-restart, dead…
    pub sub: String,
    /// Result: success, exit-code, exec…
    pub result: String,
    /// The program the unit runs, when it isn't there.
    pub missing: Option<PathBuf>,
    /// The server's last word about why it stopped.
    pub said: Option<String>,
}

pub fn judge(f: &Facts, answer: Answer, port: u16) -> State {
    let up = f.active == "active" && f.sub == "running";
    let trying = f.active == "activating" || f.active == "failed" || (f.active == "inactive" && f.result != "success" && !f.result.is_empty());
    match answer {
        Answer::Us if up => return State::Running,
        Answer::Us => return State::ByHand,
        Answer::Other if f.unit && f.enabled => return State::Failed(taken(port)),
        Answer::Other => return State::Off,
        Answer::Nobody => {}
    }
    if !f.unit {
        return State::Off;
    }
    if let Some(p) = &f.missing {
        return State::Failed(format!("It runs {}, which isn't there any more. Restart it to run the installed program.", p.display()));
    }
    if up && !trying {
        return State::Starting;
    }
    if trying {
        let why = f.said.clone().unwrap_or_else(|| format!("It stopped ({}).", if f.result.is_empty() { f.active.as_str() } else { f.result.as_str() }));
        return State::Failed(why);
    }
    if f.enabled { State::Stopped } else { State::Off }
}

/// The server's own last error line, from the journal.
fn last_said() -> Option<String> {
    let out = Command::new("journalctl").args(["--user", "-u", UNIT, "-n", "30", "-o", "cat", "--no-pager"]).stdin(Stdio::null()).stderr(Stdio::null()).output().ok()?;
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    let line = text.lines().rev().find_map(|l| l.strip_prefix("rivet-bookmarks: ").filter(|l| !l.starts_with("the start page is at")))?;
    let mut line = line.trim().to_string();
    if let Some(c) = line.get(..1) {
        line.replace_range(..1, &c.to_uppercase());
    }
    if !line.ends_with('.') && !line.ends_with(')') {
        line.push('.');
    }
    Some(line)
}

/// How the start page is doing. Waits on systemctl and a connection: call it off the window's
/// thread, or rarely.
pub fn status() -> Status {
    let port = Settings::load().port;
    let text = std::fs::read_to_string(unit_path()).ok();
    let mut f = Facts { unit: text.is_some(), ..Default::default() };
    if f.unit {
        f.enabled = systemctl(&["is-enabled", UNIT]).is_ok_and(|s| s == "enabled");
        let show = systemctl(&["show", UNIT, "-p", "ActiveState,SubState,Result"]).unwrap_or_default();
        for (k, v) in show.lines().filter_map(|l| l.split_once('=')) {
            match k {
                "ActiveState" => f.active = v.into(),
                "SubState" => f.sub = v.into(),
                "Result" => f.result = v.into(),
                _ => {}
            }
        }
        f.missing = text.as_deref().and_then(unit_program).filter(|p| !runnable(p));
    }
    let answer = answering(port);
    if f.unit && answer == Answer::Nobody && f.active != "active" {
        f.said = last_said();
    }
    Status { on: f.unit && f.enabled, state: judge(&f, answer, port), port }
}

impl Status {
    pub fn describe(&self) -> String {
        let addr = Settings { port: self.port, ..Default::default() }.address();
        match &self.state {
            State::Running => format!("Running at {addr}, and starts with your session."),
            State::ByHand => format!("Running at {addr}, started by hand."),
            State::Starting => format!("Starting at {addr}…"),
            State::Stopped => "Stopped until you start it again or log in again.".into(),
            State::Failed(why) => format!("Not running. {why}"),
            State::Off => "Not running.".into(),
        }
    }

    pub fn failed(&self) -> bool {
        matches!(self.state, State::Failed(_))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_unit_runs_this_program() {
        let t = unit_text(Path::new("/opt/rivet bookmarks/rivet-bookmarks"));
        assert!(t.contains("ExecStart=\"/opt/rivet bookmarks/rivet-bookmarks\" serve\n"));
        assert!(t.contains("WantedBy=default.target"));
        assert!(t.starts_with(MADE_BY));
        assert_eq!(unit_program(&t), Some(PathBuf::from("/opt/rivet bookmarks/rivet-bookmarks")));
        assert_eq!(unit_program("[Service]\nExecStart=/usr/bin/rivet-bookmarks serve\n"), Some(PathBuf::from("/usr/bin/rivet-bookmarks")));
        assert_eq!(unit_program("[Service]\nExecStart=-/x/y serve\n"), Some(PathBuf::from("/x/y")));
    }

    #[test]
    fn states() {
        let on = Facts { unit: true, enabled: true, active: "active".into(), sub: "running".into(), result: "success".into(), ..Default::default() };
        assert_eq!(judge(&on, Answer::Us, 7718), State::Running);
        assert_eq!(judge(&on, Answer::Nobody, 7718), State::Starting);
        assert_eq!(judge(&Facts::default(), Answer::Nobody, 7718), State::Off);
        assert_eq!(judge(&Facts::default(), Answer::Us, 7718), State::ByHand);
        assert_eq!(judge(&Facts::default(), Answer::Other, 7718), State::Off);
        // A unit left by a build that's gone: systemd keeps trying to run a missing file.
        let gone = Facts { active: "activating".into(), sub: "auto-restart".into(), result: "exec".into(), missing: Some("/home/a/src/target/debug/rivet-bookmarks".into()), ..on.clone() };
        assert!(matches!(judge(&gone, Answer::Nobody, 7718), State::Failed(w) if w.contains("/home/a/src/target/debug/rivet-bookmarks, which isn't there")));
        // Another program holds the port.
        let busy = Facts { active: "activating".into(), sub: "auto-restart".into(), result: "exit-code".into(), ..on.clone() };
        assert_eq!(judge(&busy, Answer::Other, 7718), State::Failed(taken(7718)));
        let said = Facts { said: Some("Couldn't use port 7718: Permission denied.".into()), ..busy.clone() };
        assert_eq!(judge(&said, Answer::Nobody, 7718), State::Failed("Couldn't use port 7718: Permission denied.".into()));
        let stopped = Facts { active: "inactive".into(), sub: "dead".into(), ..on.clone() };
        assert_eq!(judge(&stopped, Answer::Nobody, 7718), State::Stopped);
    }

    #[test]
    fn status_words() {
        let s = Status { on: true, state: State::Running, port: 7718 };
        assert_eq!(s.describe(), "Running at http://127.0.0.1:7718/, and starts with your session.");
        assert_eq!(Status { on: false, state: State::Off, port: 7718 }.describe(), "Not running.");
    }

    #[test]
    fn knows_its_own_server() {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        std::thread::spawn(move || {
            for s in listener.incoming().flatten() {
                crate::serve::answer(s);
            }
        });
        assert_eq!(answering(port), Answer::Us);
        let other = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let oport = other.local_addr().unwrap().port();
        std::thread::spawn(move || {
            for mut s in other.incoming().flatten() {
                let _ = s.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nhi");
            }
        });
        assert_eq!(answering(oport), Answer::Other);
    }
}
