//! The login screen as Settings sees it: whether Rivet Greeter is installed and set up, what
//! greetd's settings say (rivet_lockscreen::greetd_config), and the changes to them, made by
//! `rivet-greeter configure` as root through pkexec, so the password window is the desktop's.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use rivet_i18n::t;
use rivet_lockscreen::{greetd_config, handoff};

/// Where the program is for everyone; only one of these is run as root.
const SYSTEM: [&str; 2] = ["/usr/local/bin/rivet-greeter", "/usr/bin/rivet-greeter"];

/// Rivet Greeter installed for everyone.
pub fn program() -> Option<PathBuf> {
    SYSTEM.iter().map(PathBuf::from).find(|p| p.is_file())
}

/// Whether this Rivet Greeter has `configure` (ones from before don't).
fn configures(program: &Path) -> bool {
    static KNOWN: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *KNOWN.get_or_init(|| Command::new(program).arg("--help").stdin(Stdio::null()).output().is_ok_and(|o| String::from_utf8_lossy(&o.stdout).contains("rivet-greeter configure")))
}

#[derive(Clone, Debug)]
pub struct Login {
    pub configures: bool,
    /// The shared folder the login screen reads wallpapers from is there.
    pub set_up: bool,
    /// greetd's settings; an error when they can't be read.
    pub greetd: Result<greetd_config::Read, String>,
    /// Another program is the computer's login screen.
    pub other_manager: bool,
    pub undo: bool,
    pub sessions: Vec<handoff::Session>,
    pub accounts: Vec<(String, String)>,
    pub hidden: Vec<String>,
    pub me: String,
    /// The desktop running now.
    pub session: Option<String>,
}

pub fn read() -> Result<Login, String> {
    let path = greetd_config::path();
    let greetd = std::fs::read_to_string(&path).map_err(|e| e.to_string()).and_then(|t| greetd_config::read(&t));
    let manager = std::fs::read_link("/etc/systemd/system/display-manager.service").ok();
    Ok(Login {
        configures: program().is_some_and(|p| configures(&p)),
        set_up: handoff::dir().is_dir(),
        greetd,
        other_manager: manager.is_some_and(|m| m.file_name().is_some_and(|n| n != "greetd.service")),
        undo: greetd_config::backup_path(&path).is_file(),
        sessions: handoff::sessions(),
        accounts: handoff::accounts(),
        hidden: handoff::hidden(),
        me: rivet_lockscreen::login_name(),
        session: handoff::session_now(),
    })
}

/// `rivet-greeter WORDS` as root, asking for the password.
pub fn as_root(words: Vec<String>) -> Result<(), String> {
    let program = program().ok_or_else(|| t!("login-not-installed").to_string())?;
    let out = Command::new("pkexec").arg(program).args(&words).stdin(Stdio::null()).output().map_err(|e| e.to_string())?;
    match out.status.code() {
        Some(0) => Ok(()),
        // pkexec's own: the password window was closed, or the password was refused.
        Some(126 | 127) => Err(t!("sysbus-not-allowed").to_string()),
        _ => Err(String::from_utf8_lossy(&out.stderr).lines().last().unwrap_or_default().to_string()),
    }
}
