//! The start page as a systemd user service, so it's there whenever the person is logged in:
//! `~/.config/systemd/user/rivet-bookmarks.service`, running `rivet-bookmarks serve`. Also
//! HomeLink's service, which an import from HomeLink offers to stop.

use std::net::{SocketAddr, TcpStream};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::Duration;

use crate::import;
use crate::store::{self, Settings};

pub const UNIT: &str = "rivet-bookmarks.service";

pub fn unit_path() -> PathBuf {
    rivet_xdg::places::config_home().join("systemd/user").join(UNIT)
}

/// The unit's text, running this program.
pub fn unit_text(exe: &std::path::Path) -> String {
    format!(
        "# Made by Rivet Bookmarks (Preferences, Start page). Turning the start page off there removes it.\n[Unit]\nDescription=Rivet Bookmarks start page\nAfter=default.target\n\n[Service]\nType=simple\nExecStart=\"{}\" serve\nRestart=on-failure\nRestartSec=3\n\n[Install]\nWantedBy=default.target\n",
        exe.display()
    )
}

fn systemctl(user: bool, args: &[&str]) -> Result<String, String> {
    let mut cmd = Command::new("systemctl");
    if user {
        cmd.arg("--user");
    }
    let out = cmd.args(args).stdin(Stdio::null()).output().map_err(|_| "This needs systemd, which isn't running here.".to_string())?;
    let text = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if out.status.success() { Ok(text) } else { Err(String::from_utf8_lossy(&out.stderr).trim().to_string()) }
}

/// Write the unit, and start it now and with each session.
pub fn install() -> Result<(), String> {
    let exe = std::env::current_exe().and_then(std::fs::canonicalize).map_err(|e| format!("Couldn't find this program: {e}"))?;
    store::write_atomic(&unit_path(), &unit_text(&exe)).map_err(|e| format!("Couldn't write the service: {e}"))?;
    systemctl(true, &["daemon-reload"])?;
    systemctl(true, &["enable", "--now", UNIT]).map_err(|e| format!("The start page didn't start: {e}"))?;
    // Already running from before: start it again, so a new port or program is taken up.
    let _ = systemctl(true, &["restart", UNIT]);
    Ok(())
}

/// Stop it, and take the unit away.
pub fn remove() -> Result<(), String> {
    let _ = systemctl(true, &["disable", "--now", UNIT]);
    match std::fs::remove_file(unit_path()) {
        Ok(()) => {}
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => return Err(format!("Couldn't remove the service: {e}")),
    }
    let _ = systemctl(true, &["daemon-reload"]);
    Ok(())
}

/// Something answers on the start page's port.
pub fn listening(port: u16) -> bool {
    TcpStream::connect_timeout(&SocketAddr::from(([127, 0, 0, 1], port)), Duration::from_millis(250)).is_ok()
}

#[derive(Clone, Debug, PartialEq)]
pub struct Status {
    /// The unit is there and turned on.
    pub installed: bool,
    pub active: bool,
    /// The port answers (the service, or a `serve` started by hand).
    pub listening: bool,
    pub port: u16,
}

impl Status {
    pub fn describe(&self) -> String {
        let addr = Settings { port: self.port, ..Default::default() }.address();
        match (self.installed, self.listening) {
            (true, true) => format!("Running at {addr}, and starts with your session."),
            (true, false) => format!("Turned on, but not answering at {addr}. Check it with: systemctl --user status {UNIT}"),
            (false, true) => format!("Running at {addr}, started by hand."),
            (false, false) => "Not running.".into(),
        }
    }
}

/// How the start page is doing. Waits on systemctl and a connection: call it off the window's
/// thread, or rarely.
pub fn status() -> Status {
    let port = Settings::load().port;
    let installed = unit_path().is_file() && systemctl(true, &["is-enabled", UNIT]).is_ok_and(|s| s == "enabled");
    let active = systemctl(true, &["is-active", UNIT]).is_ok_and(|s| s == "active");
    Status { installed, active, listening: listening(port), port }
}

/// HomeLink's service is running.
pub fn unit_active(svc: &import::Service) -> bool {
    systemctl(svc.user, &["is-active", &svc.unit]).is_ok_and(|s| s == "active")
}

/// Stop HomeLink's service and keep it from starting again. Its files are left as they are; a
/// service of the system's asks for the password (pkexec).
pub fn stop_homelink(svc: &import::Service) -> Result<(), String> {
    let r = if svc.user {
        systemctl(true, &["disable", "--now", &svc.unit]).map(|_| ())
    } else {
        let out = Command::new("pkexec").args(["systemctl", "disable", "--now", &svc.unit]).stdin(Stdio::null()).output().map_err(|_| "Stopping a service of the system's needs pkexec, which isn't installed.".to_string())?;
        if out.status.success() { Ok(()) } else { Err(String::from_utf8_lossy(&out.stderr).trim().to_string()) }
    };
    r.map_err(|e| if e.is_empty() { "HomeLink kept running.".into() } else { format!("HomeLink kept running: {e}") })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_unit_runs_this_program() {
        let t = unit_text(std::path::Path::new("/opt/rivet bookmarks/rivet-bookmarks"));
        assert!(t.contains("ExecStart=\"/opt/rivet bookmarks/rivet-bookmarks\" serve\n"));
        assert!(t.contains("WantedBy=default.target"));
    }

    #[test]
    fn status_words() {
        let s = Status { installed: true, active: true, listening: true, port: 7718 };
        assert_eq!(s.describe(), "Running at http://127.0.0.1:7718/, and starts with your session.");
        assert_eq!(Status { installed: false, active: false, listening: false, port: 7718 }.describe(), "Not running.");
    }
}
