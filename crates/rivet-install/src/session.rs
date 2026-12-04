//! A compositor's place on the login screen. Login managers (GDM, SDDM, LightDM, greetd's
//! greeters and Rivet Greeter) list the sessions in /usr/share/wayland-sessions, which only root
//! can write, so this is the one step of an install that asks for a password. It writes two
//! files: the session entry, and a small launcher in /usr/local/bin that starts the Softcore of
//! whoever signs in (the one Rivet Manager keeps in their ~/.local/bin), so updates never need
//! root again. Nothing here is written without asking: the root part runs through pkexec, or
//! sudo in a terminal, and when neither can ask, the exact command to run is given instead.

use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// Where login managers look for sessions.
const SESSIONS: &str = "usr/share/wayland-sessions";
/// Also read by GDM, SDDM and Rivet Greeter: an entry here is someone else's install.
const LOCAL_SESSIONS: &str = "usr/local/share/wayland-sessions";
/// The launcher the entry runs.
const LAUNCHER: &str = "usr/local/bin/softcore-session";
/// The session entry's file, in either folder.
const FILE: &str = "softcore.desktop";

fn entry_text() -> String {
    format!(
        "[Desktop Entry]\nName=Softcore\nComment=The scrolling-tiling compositor for the Rivet desktop\nExec=/{LAUNCHER}\nTryExec=/{LAUNCHER}\nType=Application\nDesktopNames=softcore\nX-Rivet-Welcome=true\n"
    )
}

const LAUNCHER_TEXT: &str = r#"#!/bin/sh
# Starts Softcore from the login screen for whoever signs in: their own copy, which Rivet
# Welcome and rivetctl keep up to date in ~/.local/bin, or else one installed for everyone.
# Written by Rivet Manager; removing Softcore there takes it away.
for program in "${XDG_BIN_HOME:-$HOME/.local/bin}/softcore" /usr/local/bin/softcore /usr/bin/softcore; do
    [ -x "$program" ] && exec "$program" "$@"
done
echo "softcore-session: Softcore isn't installed for $(id -un); install it with Rivet Manager or rivetctl" >&2
exit 1
"#;

/// Whether the login screen lists Softcore.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    /// Rivet Manager's entry and launcher are in place, as they should be.
    Listed,
    /// Rivet Manager's entry is there, but older than this one, or its launcher isn't right.
    Changed,
    /// Nothing lists Softcore.
    Missing,
    /// Listed by something else (Softcore's own installer for everyone, a package): left alone.
    Other,
}

impl Status {
    /// Softcore shows at login, one way or another.
    pub fn shown(self) -> bool {
        matches!(self, Status::Listed | Status::Other)
    }

    /// This step has something to put in place.
    pub fn needs_writing(self) -> bool {
        matches!(self, Status::Changed | Status::Missing)
    }

    /// Rivet Manager's files are there, to take away on removal.
    pub fn ours(self) -> bool {
        matches!(self, Status::Listed | Status::Changed)
    }
}

/// Checks: `RIVET_WELCOME_SESSION=listed|missing|changed|other` pretends.
fn pretend() -> Option<Status> {
    match std::env::var("RIVET_WELCOME_SESSION").ok()?.as_str() {
        "listed" => Some(Status::Listed),
        "missing" => Some(Status::Missing),
        "changed" => Some(Status::Changed),
        "other" => Some(Status::Other),
        _ => None,
    }
}

pub fn status() -> Status {
    pretend().unwrap_or_else(|| status_in(Path::new("/")))
}

/// The same, under `root` (a test's folder, or `/`).
pub fn status_in(root: &Path) -> Status {
    let Ok(text) = std::fs::read_to_string(root.join(SESSIONS).join(FILE)) else {
        return if root.join(LOCAL_SESSIONS).join(FILE).is_file() {
            Status::Other
        } else {
            Status::Missing
        };
    };
    if !text.lines().any(|l| l.trim() == "X-Rivet-Welcome=true") {
        return Status::Other;
    }
    // The login manager runs the launcher as the person signing in, so everyone has to be
    // able to run it, not only its owner.
    let launcher = root.join(LAUNCHER);
    let runnable = std::fs::metadata(&launcher)
        .is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o005 == 0o005);
    let same = std::fs::read_to_string(&launcher).is_ok_and(|t| t == LAUNCHER_TEXT);
    if text == entry_text() && runnable && same {
        Status::Listed
    } else {
        Status::Changed
    }
}

/// The root part of adding the entry, as a script for sh: both files from here-documents (so
/// nothing is copied from a folder anyone else could change), then their SELinux labels.
fn add_script(root: &Path) -> String {
    let p = |rel: &str| root.join(rel).display().to_string();
    let (entry, launcher) = (p(&format!("{SESSIONS}/{FILE}")), p(LAUNCHER));
    format!(
        "set -e\numask 022\nmkdir -p '{sessions}' '{bin}'\ncat > '{launcher}.new' <<'RIVET_LAUNCHER'\n{LAUNCHER_TEXT}RIVET_LAUNCHER\nchmod 755 '{launcher}.new'\nmv -f '{launcher}.new' '{launcher}'\ncat > '{entry}.new' <<'RIVET_ENTRY'\n{text}RIVET_ENTRY\nchmod 644 '{entry}.new'\nmv -f '{entry}.new' '{entry}'\nif command -v restorecon >/dev/null 2>&1; then restorecon '{launcher}' '{entry}' >/dev/null 2>&1 || true; fi\n",
        sessions = p(SESSIONS),
        bin = p("usr/local/bin"),
        text = entry_text(),
    )
}

/// Taking them away: only Rivet Manager's entry, never one something else put there.
fn remove_script(root: &Path) -> String {
    let p = |rel: &str| root.join(rel).display().to_string();
    let entry = p(&format!("{SESSIONS}/{FILE}"));
    format!(
        "set -e\nif grep -qx 'X-Rivet-Welcome=true' '{entry}' 2>/dev/null; then rm -f '{entry}'; fi\nrm -f '{launcher}'\n",
        launcher = p(LAUNCHER),
    )
}

/// Where the scripts are kept, so the command given when nothing can ask for a password still
/// works later, by hand.
fn script_dir() -> PathBuf {
    crate::paths::data().join("softcore")
}

/// How the password is asked for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ask {
    /// pkexec: the desktop's password window.
    Window,
    /// sudo, in this terminal.
    Terminal,
    /// Already root: no password.
    None,
}

/// Set by a program that owns the whole terminal (rivetctl's full-screen list), where sudo's
/// prompt would land in the middle of the screen: the password window is used instead.
static NO_SUDO: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Ask in the desktop's password window even from a terminal.
pub fn ask_in_window() {
    NO_SUDO.store(true, std::sync::atomic::Ordering::Relaxed);
}

impl Ask {
    /// The way that fits the program using the engine: sudo when rivetctl runs in a terminal,
    /// pkexec otherwise (Rivet Manager, rivetctl's full-screen list and MCP server).
    pub fn here() -> Ask {
        // SAFETY: geteuid and isatty only read.
        if unsafe { libc::geteuid() } == 0 {
            return Ask::None;
        }
        let terminal = unsafe { libc::isatty(0) == 1 && libc::isatty(2) == 1 };
        let window_only = NO_SUDO.load(std::sync::atomic::Ordering::Relaxed);
        if crate::host().app != "manager" && terminal && !window_only && on_path("sudo") {
            Ask::Terminal
        } else {
            Ask::Window
        }
    }
}

fn on_path(program: &str) -> bool {
    std::env::var_os("PATH").is_some_and(|p| {
        std::env::split_paths(&p).any(|d| {
            std::fs::metadata(d.join(program)).is_ok_and(|m| m.permissions().mode() & 0o111 != 0)
        })
    })
}

/// Why the step didn't happen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// The person closed the password window or gave the wrong password.
    Declined,
    /// Nothing could ask for a password (no polkit agent, no terminal): run this instead.
    CantAsk(String),
    /// It ran and failed: what went wrong.
    Failed(String),
}

impl Refusal {
    /// Follows "Softcore is installed, but it won't show at login yet: ".
    pub fn reason(&self) -> String {
        match self {
            Refusal::Declined => "the password wasn't given".into(),
            Refusal::CantAsk(cmd) => {
                format!("nothing here can ask for your password, so run {cmd} in a terminal")
            }
            Refusal::Failed(e) => e.clone(),
        }
    }
}

/// Write the entry and launcher when they need it (so an update rewrites them only when they've
/// changed), and check that they're there afterwards.
pub fn add(ask: Ask) -> Result<(), Refusal> {
    if !status().needs_writing() {
        return Ok(());
    }
    let root = Path::new("/");
    run(&add_script(root), "add-to-login.sh", ask, root, true)
}

/// Take Rivet Manager's entry and launcher away, when they're there.
pub fn remove(ask: Ask) -> Result<(), Refusal> {
    if !status().ours() {
        return Ok(());
    }
    let root = Path::new("/");
    run(
        &remove_script(root),
        "remove-from-login.sh",
        ask,
        root,
        false,
    )
}

/// Keep the script, run it as root the way `ask` says, and check the result under `root`.
fn run(script: &str, name: &str, ask: Ask, root: &Path, adding: bool) -> Result<(), Refusal> {
    let dir = script_dir();
    let file = dir.join(name);
    std::fs::create_dir_all(&dir)
        .and_then(|()| std::fs::write(&file, script))
        .map_err(|e| Refusal::Failed(format!("couldn't write {}: {e}", file.display())))?;
    let path = file.display().to_string();
    let by_hand = format!("sudo sh {path}");
    let (program, args): (&str, Vec<String>) = match ask {
        Ask::None => ("sh", vec![path]),
        Ask::Terminal => ("sudo", vec!["sh".into(), path]),
        Ask::Window if !on_path("pkexec") => return Err(Refusal::CantAsk(by_hand)),
        Ask::Window => ("pkexec", vec!["/bin/sh".into(), path]),
    };
    let mut cmd = Command::new(program);
    cmd.args(&args).stdout(Stdio::null()).stderr(Stdio::piped());
    // sudo asks in this terminal, so it keeps it.
    if ask != Ask::Terminal {
        cmd.stdin(Stdio::null());
    }
    let out = cmd
        .output()
        .map_err(|e| Refusal::Failed(format!("couldn't run {program}: {e}")))?;
    let said = String::from_utf8_lossy(&out.stderr);
    let last = said
        .lines()
        .rfind(|l| !l.trim().is_empty())
        .unwrap_or("")
        .trim()
        .to_string();
    if !out.status.success() {
        return Err(match (ask, out.status.code()) {
            // pkexec: 126 when the window was closed or the password was wrong, 127 when no
            // polkit agent is running to show one.
            (Ask::Window, Some(126)) => Refusal::Declined,
            (Ask::Window, Some(127)) => Refusal::CantAsk(by_hand),
            (Ask::Terminal, _) if last.contains("incorrect password") => Refusal::Declined,
            _ if last.is_empty() => {
                Refusal::Failed("the system's folders couldn't be changed".into())
            }
            _ => Refusal::Failed(format!("the system's folders couldn't be changed ({last})")),
        });
    }
    match (adding, status_in(root)) {
        (true, Status::Listed) | (false, Status::Missing | Status::Other) => Ok(()),
        _ => Err(Refusal::Failed(
            "the login screen's folder didn't change as it should have".into(),
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("rivet-session-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn sh(script: &str) {
        assert!(
            Command::new("sh")
                .arg("-c")
                .arg(script)
                .status()
                .unwrap()
                .success()
        );
    }

    #[test]
    fn the_entry_starts_the_launcher_by_its_whole_path() {
        let e = entry_text();
        assert!(e.contains("\nExec=/usr/local/bin/softcore-session\n"));
        assert!(e.contains("\nTryExec=/usr/local/bin/softcore-session\n"));
        assert!(e.contains("\nDesktopNames=softcore\n"));
        assert!(LAUNCHER_TEXT.starts_with("#!/bin/sh\n"));
        assert!(LAUNCHER_TEXT.contains("/.local/bin}/softcore"));
    }

    /// The launcher runs the copy in the home of whoever signs in, or says plainly that there
    /// isn't one.
    #[test]
    fn the_launcher_starts_your_own_softcore() {
        let home = temp("launcher");
        let launcher = home.join("softcore-session");
        std::fs::write(&launcher, LAUNCHER_TEXT).unwrap();
        let run = || {
            Command::new("sh")
                .arg(&launcher)
                .arg("--version")
                .env("HOME", &home)
                .env_remove("XDG_BIN_HOME")
                .output()
                .unwrap()
        };
        if !Path::new("/usr/local/bin/softcore").exists()
            && !Path::new("/usr/bin/softcore").exists()
        {
            let out = run();
            assert!(!out.status.success());
            assert!(String::from_utf8_lossy(&out.stderr).contains("isn't installed for"));
        }
        let bin = home.join(".local/bin/softcore");
        std::fs::create_dir_all(bin.parent().unwrap()).unwrap();
        // Written by a shell, not by this process: a test on another thread that starts a program
        // while this one holds the file open for writing would make running it fail as busy.
        let mut writer = std::process::Command::new("sh").args(["-c", "cat > \"$1\" && chmod 755 \"$1\"", "sh"]).arg(&bin).stdin(std::process::Stdio::piped()).spawn().unwrap();
        std::io::Write::write_all(&mut writer.stdin.take().unwrap(), b"#!/bin/sh\necho \"softcore 9.9.9 $*\"\n").unwrap();
        assert!(writer.wait().unwrap().success());
        let out = run();
        assert_eq!(
            String::from_utf8_lossy(&out.stdout),
            "softcore 9.9.9 --version\n"
        );
        let _ = std::fs::remove_dir_all(&home);
    }

    #[test]
    fn adding_writes_both_files_and_updates_only_what_changed() {
        let root = temp("add");
        assert_eq!(status_in(&root), Status::Missing);
        sh(&add_script(&root));
        assert_eq!(status_in(&root), Status::Listed);
        let launcher = root.join(LAUNCHER);
        let entry = root.join(SESSIONS).join(FILE);
        let mode = |p: &Path| std::fs::metadata(p).unwrap().permissions().mode() & 0o777;
        assert_eq!((mode(&launcher), mode(&entry)), (0o755, 0o644));
        assert_eq!(std::fs::read_to_string(&launcher).unwrap(), LAUNCHER_TEXT);
        assert_eq!(std::fs::read_to_string(&entry).unwrap(), entry_text());
        // A launcher only its owner can run doesn't count: the login manager runs it as you.
        std::fs::set_permissions(&launcher, std::fs::Permissions::from_mode(0o700)).unwrap();
        assert_eq!(status_in(&root), Status::Changed);
        sh(&add_script(&root));
        // An older entry of ours needs writing again; the current one doesn't.
        std::fs::write(&entry, entry_text().replace("Name=Softcore", "Name=Old")).unwrap();
        assert!(status_in(&root).needs_writing());
        sh(&add_script(&root));
        assert_eq!(status_in(&root), Status::Listed);
        assert!(!status_in(&root).needs_writing());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn someone_elses_entry_is_left_alone() {
        let root = temp("other");
        let entry = root.join(SESSIONS).join(FILE);
        std::fs::create_dir_all(entry.parent().unwrap()).unwrap();
        let theirs = "[Desktop Entry]\nName=Softcore\nExec=/usr/local/bin/softcore\n";
        std::fs::write(&entry, theirs).unwrap();
        assert_eq!(status_in(&root), Status::Other);
        assert!(status_in(&root).shown() && !status_in(&root).ours());
        // Removing never takes it.
        sh(&remove_script(&root));
        assert_eq!(std::fs::read_to_string(&entry).unwrap(), theirs);
        // One in /usr/local/share counts as listed too.
        std::fs::remove_file(&entry).unwrap();
        let local = root.join(LOCAL_SESSIONS).join(FILE);
        std::fs::create_dir_all(local.parent().unwrap()).unwrap();
        std::fs::write(&local, theirs).unwrap();
        assert_eq!(status_in(&root), Status::Other);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn removing_takes_both_away() {
        let root = temp("remove");
        sh(&add_script(&root));
        sh(&remove_script(&root));
        assert_eq!(status_in(&root), Status::Missing);
        assert!(!root.join(LAUNCHER).exists());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn refusals_say_what_to_do() {
        let r = Refusal::CantAsk("sudo sh /x".into()).reason();
        assert!(r.ends_with("run sudo sh /x in a terminal"), "{r}");
        assert_eq!(Refusal::Declined.reason(), "the password wasn't given");
    }
}
