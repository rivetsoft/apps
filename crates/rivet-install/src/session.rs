//! The desktop's place on the login screen. Installing Softcore here installs the Rivetsoft
//! desktop, so the login screen lists Rivetsoft, as rivet-desktop's package does, and never the
//! compositor on its own (that's Softcore's own `install --system`, or the softcore-session
//! package). Login managers (GDM, SDDM, LightDM, greetd's greeters and Rivet Greeter) list the
//! sessions in /usr/share/wayland-sessions, which only root can write, so this is the one step of
//! an install that asks for a password. It writes two files: the session entry, and a small
//! launcher in /usr/local/bin that starts the Softcore of whoever signs in (the one Rivet Manager
//! keeps in their ~/.local/bin) as Rivetsoft, so updates never need root again.
//!
//! Rivet Manager listed Softcore before (softcore.desktop and softcore-session); writing the
//! Rivetsoft entry takes those away, unless Softcore is installed for everyone by hand
//! (/usr/local/bin/softcore, `softcore install --system`, which writes the same entry), since
//! that is Softcore on its own. An entry that starts a copy installed by hand directly is set
//! aside, never deleted, and replaced by this one. Nothing here is written without asking: the
//! root part runs through pkexec, or sudo in a terminal, and when neither can ask, the exact
//! command to run is given instead.

use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use rivet_i18n::t;

/// Where login managers look for sessions.
const SESSIONS: &str = "usr/share/wayland-sessions";
/// Also read by GDM, SDDM and Rivet Greeter: an entry here is someone else's install.
const LOCAL_SESSIONS: &str = "usr/local/share/wayland-sessions";
/// The launcher the entry runs.
const LAUNCHER: &str = "usr/local/bin/rivetsoft-session";
/// rivet-desktop's, which starts the same way.
const PACKAGE_LAUNCHER: &str = "usr/bin/rivetsoft-session";
/// The session entry's file, in either folder.
const FILE: &str = "rivetsoft.desktop";
/// What the login screen calls the session, for sentences about it.
pub const NAME: &str = "Rivetsoft";

/// rivet-desktop's entry and launcher, the same files with this launcher's place.
const PACKAGE_ENTRY: &str = include_str!("../../../packaging/arch/rivet-desktop/rivetsoft.desktop");
const LAUNCHER_TEXT: &str = include_str!("../../../packaging/arch/rivet-desktop/rivetsoft-session");

fn entry_text() -> String {
    PACKAGE_ENTRY.replace(&format!("/{PACKAGE_LAUNCHER}"), &format!("/{LAUNCHER}")) + "X-Rivet-Welcome=true\n"
}

/// What Rivet Manager wrote before the Rivetsoft session: Softcore's own entry and launcher.
const OLD_FILE: &str = "softcore.desktop";
const OLD_LAUNCHER: &str = "usr/local/bin/softcore-session";
/// Softcore installed for everyone by hand, whose own installer writes that same entry.
const BY_HAND: &str = "usr/local/bin/softcore";

/// Rivet Manager's Softcore entry is still there, and isn't also Softcore's own installer's.
fn old_entry(root: &Path) -> bool {
    std::fs::read_to_string(root.join(SESSIONS).join(OLD_FILE)).is_ok_and(|t| ours(&t)) && !runnable(&root.join(BY_HAND))
}

/// Whether Rivet Manager puts Softcore on the login screen here: on Linux. On FreeBSD it installs
/// Softcore and leaves the login screen to Softcore's own install.sh, since login managers there
/// read /usr/local/share and this step writes /usr/share.
pub fn supported() -> bool {
    cfg!(target_os = "linux")
}

/// Whether the login screen lists Softcore.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    /// Rivet Manager's entry and launcher are in place, as they should be.
    Listed,
    /// Rivet Manager's entry is there, but older than this one, or its launcher isn't right.
    Changed,
    /// Nothing lists Softcore.
    Missing,
    /// Listed by an entry that starts one copy of Softcore directly (/usr/local/bin/softcore,
    /// from installing by hand), so the session never runs the one Rivet Manager updates.
    Bypassed,
    /// Listed by something else (Softcore's own installer for everyone, a package): left alone.
    Other,
}

impl Status {
    /// Softcore shows at login, one way or another.
    pub fn shown(self) -> bool {
        matches!(self, Status::Listed | Status::Other | Status::Bypassed)
    }

    /// This step has something to put in place.
    pub fn needs_writing(self) -> bool {
        matches!(self, Status::Changed | Status::Missing | Status::Bypassed)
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
        "bypassed" => Some(Status::Bypassed),
        _ => None,
    }
}

/// Checks (`RIVET_WELCOME_INSTALLED`) see no entry unless they pretend one, so a screenshot
/// doesn't depend on this computer's login screen.
pub fn status() -> Status {
    pretend().unwrap_or_else(|| {
        if std::env::var_os("RIVET_WELCOME_INSTALLED").is_some() {
            Status::Missing
        } else {
            status_in(Path::new("/"))
        }
    })
}

/// The program an entry's Exec line starts, without its arguments.
fn exec(text: &str) -> Option<&str> {
    text.lines()
        .find_map(|l| l.trim().strip_prefix("Exec="))?
        .split_whitespace()
        .next()
}

fn ours(text: &str) -> bool {
    text.lines().any(|l| l.trim() == "X-Rivet-Welcome=true")
}

/// An entry that starts the copy installed by hand, or whichever `softcore` comes first on the
/// login manager's PATH, instead of the launcher. A package's entry (/usr/bin) is left alone.
fn bypasses(text: &str) -> bool {
    !ours(text) && matches!(exec(text), Some("softcore" | "/usr/local/bin/softcore"))
}

/// The entries login managers read, in the order they look: /usr/local/share comes before
/// /usr/share in XDG_DATA_DIRS, so an entry there hides the other.
fn entries(root: &Path) -> [(PathBuf, Option<String>); 2] {
    [LOCAL_SESSIONS, SESSIONS].map(|dir| {
        let p = root.join(dir).join(FILE);
        let text = std::fs::read_to_string(&p).ok();
        (p, text)
    })
}

/// The same, under `root` (a test's folder, or `/`).
pub fn status_in(root: &Path) -> Status {
    let [(_, local), (_, system)] = entries(root);
    if local.as_deref().is_some_and(bypasses) || system.as_deref().is_some_and(bypasses) {
        return Status::Bypassed;
    }
    let Some(text) = system else {
        return if local.is_some() {
            Status::Other
        } else {
            Status::Missing
        };
    };
    if !ours(&text) {
        return Status::Other;
    }
    // The login manager runs the launcher as the person signing in, so everyone has to be
    // able to run it, not only its owner.
    let launcher = root.join(LAUNCHER);
    let runnable = std::fs::metadata(&launcher)
        .is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o005 == 0o005);
    let same = std::fs::read_to_string(&launcher).is_ok_and(|t| t == LAUNCHER_TEXT);
    if text == entry_text() && runnable && same && !old_entry(root) {
        Status::Listed
    } else {
        Status::Changed
    }
}

/// The root part of adding the entry, as a script for sh: both files from here-documents (so
/// nothing is copied from a folder anyone else could change), then their SELinux labels.
/// An entry that bypasses the launcher is first set aside beside itself as
/// rivetsoft.desktop.before-rivet, which login managers don't read, so nothing is deleted.
fn add_script(root: &Path) -> String {
    let p = |rel: &str| root.join(rel).display().to_string();
    let old = old_script(root);
    let (entry, launcher) = (p(&format!("{SESSIONS}/{FILE}")), p(LAUNCHER));
    let aside: String = entries(root)
        .iter()
        .filter(|(_, text)| text.as_deref().is_some_and(bypasses))
        .map(|(e, _)| {
            let e = e.display();
            format!("b='{e}.before-rivet'\nif [ -e \"$b\" ]; then b=\"$b.$(date +%s)\"; fi\nmv -f '{e}' \"$b\"\n")
        })
        .collect();
    format!(
        "set -e\numask 022\n{aside}mkdir -p '{sessions}' '{bin}'\ncat > '{launcher}.new' <<'RIVET_LAUNCHER'\n{LAUNCHER_TEXT}RIVET_LAUNCHER\nchmod 755 '{launcher}.new'\nmv -f '{launcher}.new' '{launcher}'\ncat > '{entry}.new' <<'RIVET_ENTRY'\n{text}RIVET_ENTRY\nchmod 644 '{entry}.new'\nmv -f '{entry}.new' '{entry}'\nif command -v restorecon >/dev/null 2>&1; then restorecon '{launcher}' '{entry}' >/dev/null 2>&1 || true; fi\n{old}",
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
        "set -e\nif grep -qx 'X-Rivet-Welcome=true' '{entry}' 2>/dev/null; then rm -f '{entry}'; fi\nrm -f '{launcher}'\n{old}",
        launcher = p(LAUNCHER),
        old = old_script(root),
    )
}

/// Rivet Manager's Softcore entry and launcher from before the Rivetsoft session go, checked
/// again as root: only its own (X-Rivet-Welcome), and not when Softcore is installed for
/// everyone by hand, whose installer wrote the same entry for Softcore on its own.
fn old_script(root: &Path) -> String {
    let p = |rel: &str| root.join(rel).display().to_string();
    let (entry, launcher, by_hand) = (p(&format!("{SESSIONS}/{OLD_FILE}")), p(OLD_LAUNCHER), p(BY_HAND));
    format!("if grep -qx 'X-Rivet-Welcome=true' '{entry}' 2>/dev/null && [ ! -x '{by_hand}' ]; then\n    rm -f '{entry}'\n    if grep -q '^# Written by Rivet Manager' '{launcher}' 2>/dev/null; then rm -f '{launcher}'; fi\nfi\n")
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
            Refusal::Declined => t!("refusal-declined").into(),
            Refusal::CantAsk(cmd) => t!("refusal-cant-ask", command = cmd.as_str()),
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
/// They stay while a Softcore installed for everyone is left (by hand, or a package), since
/// the launcher starts that one for people without their own.
pub fn remove(ask: Ask) -> Result<(), Refusal> {
    if !(status().ours() || old_entry(Path::new("/"))) || system_wide(Path::new("/")) {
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

fn system_wide(root: &Path) -> bool {
    SYSTEM_PROGRAMS.iter().any(|p| runnable(&root.join(p)))
}

/// Softcore installed for everyone, in the launcher's order after the person's own.
const SYSTEM_PROGRAMS: [&str; 2] = ["usr/local/bin/softcore", "usr/bin/softcore"];

fn runnable(p: &Path) -> bool {
    std::fs::metadata(p).is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
}

/// What signing in to Softcore starts for this person: the entry login managers use and the
/// program it ends up running (through the launcher, the one it picks). None when nothing
/// lists Softcore or the program it names isn't there.
pub fn runs() -> Option<(PathBuf, PathBuf)> {
    runs_in(Path::new("/"), &crate::local::bin_home())
}

/// The same, under `root`, for someone whose own programs are in `bin_home`.
pub fn runs_in(root: &Path, bin_home: &Path) -> Option<(PathBuf, PathBuf)> {
    let (entry, text) = entries(root).into_iter().find_map(|(p, t)| Some((p, t?)))?;
    let program = match exec(&text)? {
        e if e == format!("/{LAUNCHER}") || e == format!("/{PACKAGE_LAUNCHER}") => std::iter::once(bin_home.join("softcore"))
            .chain(SYSTEM_PROGRAMS.iter().map(|p| root.join(p)))
            .find(|p| runnable(p))?,
        e if e.starts_with('/') => root.join(e.trim_start_matches('/')),
        name => ["usr/local/bin", "usr/bin"]
            .iter()
            .map(|d| root.join(d).join(name))
            .find(|p| runnable(p))?,
    };
    runnable(&program).then_some((entry, program))
}

/// The Softcore compositors this person has running now, by the program each started from
/// (which reads `... (deleted)` once an update has replaced it), with its process's own copy
/// to ask its version.
pub fn running() -> Vec<(String, PathBuf)> {
    // SAFETY: getuid only reads.
    let me = unsafe { libc::getuid() };
    let Ok(procs) = std::fs::read_dir("/proc") else {
        return Vec::new();
    };
    procs
        .flatten()
        .filter(|d| {
            d.file_name()
                .to_string_lossy()
                .bytes()
                .all(|b| b.is_ascii_digit())
        })
        .filter(|d| {
            d.metadata()
                .is_ok_and(|m| std::os::unix::fs::MetadataExt::uid(&m) == me)
        })
        .filter_map(|d| {
            let exe = std::fs::read_link(d.path().join("exe")).ok()?;
            let shown = exe.display().to_string();
            if !shown.trim_end_matches(" (deleted)").ends_with("/softcore") {
                return None;
            }
            // Its helpers (softcore msg, softcore portal) are the same program; the compositor
            // is the one with no subcommand.
            let cmd = std::fs::read(d.path().join("cmdline")).ok()?;
            let first = cmd.split(|b| *b == 0).nth(1).unwrap_or_default();
            (first.is_empty() || first.starts_with(b"-")).then(|| (shown, d.path().join("exe")))
        })
        .collect()
}

/// The program that runs a script as root the way `ask` says, and its arguments: a shell that
/// reads the script from its standard input. None when nothing here can ask for a password.
fn root_shell(ask: Ask) -> Option<(&'static str, &'static [&'static str])> {
    match ask {
        Ask::None => Some(("/bin/sh", &["-s"])),
        Ask::Terminal => Some(("sudo", &["/bin/sh", "-s"])),
        Ask::Window if !on_path("pkexec") => None,
        Ask::Window => Some(("pkexec", &["/bin/sh", "-s"])),
    }
}

/// Runs `script` as root: the program that did (None when nothing can ask), and how it went.
/// The script goes to the shell on its standard input, never as a file's name: the copy kept in
/// the person's own folder can be rewritten by anything running as them while the password is
/// being asked for, and root would run whatever was there by then. sudo and polkit ask through
/// the terminal or the desktop, so standard input is free for it.
fn as_root(script: &str, ask: Ask) -> Option<(&'static str, std::io::Result<std::process::Output>)> {
    let (program, args) = root_shell(ask)?;
    let run = || {
        let mut child = Command::new(program).args(args).stdin(Stdio::piped()).stdout(Stdio::null()).stderr(Stdio::piped()).spawn()?;
        if let Some(mut stdin) = child.stdin.take() {
            // A shell that never started (the password wasn't given) has closed its end.
            let _ = std::io::Write::write_all(&mut stdin, script.as_bytes());
        }
        child.wait_with_output()
    };
    Some((program, run()))
}

/// Keep the script, run it as root the way `ask` says, and check the result under `root`.
fn run(script: &str, name: &str, ask: Ask, root: &Path, adding: bool) -> Result<(), Refusal> {
    let dir = script_dir();
    let file = dir.join(name);
    std::fs::create_dir_all(&dir)
        .and_then(|()| std::fs::write(&file, script))
        .map_err(|e| Refusal::Failed(t!("session-write", path = file.display().to_string(), error = e.to_string())))?;
    let by_hand = format!("sudo sh {}", file.display());
    let Some((program, out)) = as_root(script, ask) else {
        return Err(Refusal::CantAsk(by_hand));
    };
    let out = out.map_err(|e| Refusal::Failed(t!("session-run", program = program, error = e.to_string())))?;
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
            _ if last.is_empty() => Refusal::Failed(t!("session-folders").into()),
            _ => Refusal::Failed(t!("session-folders-said", detail = last)),
        });
    }
    match (adding, status_in(root)) {
        (true, Status::Listed) | (false, Status::Missing | Status::Other) => Ok(()),
        _ => Err(Refusal::Failed(t!("session-unchanged").into())),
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
        assert!(e.starts_with("[Desktop Entry]\nName=Rivetsoft\n"));
        assert!(e.contains("\nExec=/usr/local/bin/rivetsoft-session\n"));
        assert!(e.contains("\nTryExec=/usr/local/bin/rivetsoft-session\n"));
        assert!(e.contains("\nDesktopNames=Rivetsoft;softcore;\n"));
        assert!(e.ends_with("\nX-Rivet-Welcome=true\n"));
        assert!(LAUNCHER_TEXT.contains("\nexport XDG_CURRENT_DESKTOP=Rivetsoft:softcore XDG_SESSION_DESKTOP=rivetsoft\n"));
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
        std::fs::write(&entry, entry_text().replace("Name=Rivetsoft", "Name=Old")).unwrap();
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
        let theirs = "[Desktop Entry]\nName=Softcore\nExec=/usr/bin/softcore\n";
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

    /// rivet-desktop's package lists the same session, so the login screen starts the desktop
    /// the same way however it was installed: the same launcher, and the same entry but for
    /// where the launcher is and Rivet Manager's mark.
    #[test]
    fn rivet_desktop_lists_the_same_session() {
        let package = entry_text().replace("/usr/local/bin/", "/usr/bin/").replace("X-Rivet-Welcome=true\n", "");
        assert_eq!(package, PACKAGE_ENTRY);
        assert!(PACKAGE_ENTRY.contains("\nExec=/usr/bin/rivetsoft-session\n"));
        // The launcher starts Softcore the way Softcore's own does, with the desktop's names.
        let softcore = include_str!("../../../apps/softcore/data/softcore-session");
        let starts = |t: &str| t.lines().filter(|l| !l.starts_with('#') && !l.starts_with("export ") && !l.starts_with("echo ")).map(str::to_string).collect::<Vec<_>>();
        assert_eq!(starts(LAUNCHER_TEXT), starts(softcore));
        // Softcore's own entry isn't Rivet Manager's, which leaves it to whoever wrote it.
        assert!(!ours(include_str!("../../../apps/softcore/data/softcore-session.desktop")));
    }

    const OLD_ENTRY: &str = "[Desktop Entry]\nName=Softcore\nComment=A scrolling compositor: windows in columns on a strip you scroll through\nExec=/usr/local/bin/softcore-session\nTryExec=/usr/local/bin/softcore-session\nType=Application\nDesktopNames=softcore\nX-Rivet-Welcome=true\n";
    const OLD_LAUNCHER_TEXT: &str = "#!/bin/sh\n# Starts Softcore from the login screen for whoever signs in: their own copy, which Rivet\n# Welcome and rivetctl keep up to date in ~/.local/bin, or else one installed for everyone.\n# Written by Rivet Manager; removing Softcore there takes it away.\nexit 1\n";

    fn old(root: &Path) -> (PathBuf, PathBuf) {
        let (entry, launcher) = (root.join(SESSIONS).join(OLD_FILE), root.join(OLD_LAUNCHER));
        std::fs::create_dir_all(entry.parent().unwrap()).unwrap();
        std::fs::create_dir_all(launcher.parent().unwrap()).unwrap();
        std::fs::write(&entry, OLD_ENTRY).unwrap();
        std::fs::write(&launcher, OLD_LAUNCHER_TEXT).unwrap();
        (entry, launcher)
    }

    /// Updating from a Rivet Manager that listed Softcore: the login screen lists Rivetsoft in
    /// its place, and no Softcore entry is left behind.
    #[test]
    fn rivet_managers_softcore_entry_gives_way_to_rivetsoft() {
        let root = temp("old-entry");
        sh(&add_script(&root));
        assert_eq!(status_in(&root), Status::Listed);
        let (entry, launcher) = old(&root);
        assert_eq!(status_in(&root), Status::Changed);
        sh(&add_script(&root));
        assert_eq!(status_in(&root), Status::Listed);
        assert!(!entry.exists() && !launcher.exists());
        let _ = std::fs::remove_dir_all(&root);
        // The same from nothing listed yet.
        let root = temp("old-entry-only");
        let (entry, launcher) = old(&root);
        assert_eq!(status_in(&root), Status::Missing);
        sh(&add_script(&root));
        assert_eq!(status_in(&root), Status::Listed);
        assert!(!entry.exists() && !launcher.exists());
        // And taking Rivetsoft away takes an old one too.
        let (entry, _) = old(&root);
        sh(&remove_script(&root));
        assert_eq!(status_in(&root), Status::Missing);
        assert!(!entry.exists());
        let _ = std::fs::remove_dir_all(&root);
    }

    /// Softcore installed for everyone by hand writes the same entry for Softcore on its own:
    /// it stays beside Rivetsoft's, and so does a launcher someone else wrote.
    #[test]
    fn softcore_on_its_own_keeps_its_entry() {
        let root = temp("by-hand");
        let (entry, launcher) = old(&root);
        exe(&root.join(BY_HAND));
        assert_eq!(status_in(&root), Status::Missing);
        sh(&add_script(&root));
        assert_eq!(status_in(&root), Status::Listed);
        assert_eq!(std::fs::read_to_string(&entry).unwrap(), OLD_ENTRY);
        assert!(launcher.exists());
        sh(&remove_script(&root));
        assert!(entry.exists() && launcher.exists());
        // Without the hand-installed copy, the entry goes, but not a launcher Rivet Manager didn't write.
        std::fs::remove_file(root.join(BY_HAND)).unwrap();
        std::fs::write(&launcher, "#!/bin/sh\n# Someone's own.\n").unwrap();
        sh(&add_script(&root));
        assert!(!entry.exists() && launcher.exists());
        let _ = std::fs::remove_dir_all(&root);
    }

    fn exe(p: &Path) {
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, "#!/bin/sh\n").unwrap();
        std::fs::set_permissions(p, std::fs::Permissions::from_mode(0o755)).unwrap();
    }

    /// An entry from installing by hand starts /usr/local/bin/softcore, never the copy Rivet
    /// Manager updates. Adding sets it aside and puts the launcher's in its place; the program
    /// there stays.
    #[test]
    fn an_entry_that_starts_softcore_directly_is_set_aside() {
        let root = temp("bypassed");
        let mine = root.join("home/.local/bin");
        exe(&mine.join("softcore"));
        let system = root.join("usr/local/bin/softcore");
        exe(&system);
        let entry = root.join(SESSIONS).join(FILE);
        std::fs::create_dir_all(entry.parent().unwrap()).unwrap();
        let theirs =
            "[Desktop Entry]\nName=Softcore\nExec=/usr/local/bin/softcore\nType=Application\n";
        std::fs::write(&entry, theirs).unwrap();
        assert_eq!(status_in(&root), Status::Bypassed);
        assert!(
            status_in(&root).needs_writing()
                && status_in(&root).shown()
                && !status_in(&root).ours()
        );
        assert_eq!(runs_in(&root, &mine), Some((entry.clone(), system.clone())));
        sh(&add_script(&root));
        assert_eq!(status_in(&root), Status::Listed);
        assert_eq!(
            std::fs::read_to_string(root.join(SESSIONS).join("rivetsoft.desktop.before-rivet"))
                .unwrap(),
            theirs
        );
        assert!(system.is_file());
        assert_eq!(
            runs_in(&root, &mine),
            Some((entry.clone(), mine.join("softcore")))
        );
        // Without a copy of their own, someone signing in gets the one for everyone.
        assert_eq!(runs_in(&root, &root.join("nobody")), Some((entry, system)));
        // And removing Softcore from Rivet Manager leaves the login screen to that one.
        assert!(system_wide(&root));
        let _ = std::fs::remove_dir_all(&root);
    }

    /// One in /usr/local/share hides /usr/share's, so it is set aside too, and an earlier
    /// set-aside copy isn't overwritten.
    #[test]
    fn a_hiding_entry_is_set_aside_without_losing_an_earlier_one() {
        let root = temp("hiding");
        sh(&add_script(&root));
        let local = root.join(LOCAL_SESSIONS).join(FILE);
        std::fs::create_dir_all(local.parent().unwrap()).unwrap();
        std::fs::write(&local, "[Desktop Entry]\nExec=softcore --tty\n").unwrap();
        std::fs::write(
            root.join(LOCAL_SESSIONS)
                .join("rivetsoft.desktop.before-rivet"),
            "earlier",
        )
        .unwrap();
        assert_eq!(status_in(&root), Status::Bypassed);
        exe(&root.join("usr/bin/softcore"));
        assert_eq!(
            runs_in(&root, &root.join("nobody")).map(|(e, _)| e),
            Some(local.clone())
        );
        sh(&add_script(&root));
        assert_eq!(status_in(&root), Status::Listed);
        assert!(!local.exists());
        let kept: Vec<String> = std::fs::read_dir(local.parent().unwrap())
            .unwrap()
            .flatten()
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .collect();
        assert_eq!(kept.len(), 2, "{kept:?}");
        assert_eq!(
            std::fs::read_to_string(
                root.join(LOCAL_SESSIONS)
                    .join("rivetsoft.desktop.before-rivet")
            )
            .unwrap(),
            "earlier"
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn nothing_listed_runs_nothing() {
        let root = temp("runs-nothing");
        assert_eq!(runs_in(&root, &root.join("bin")), None);
        sh(&add_script(&root));
        assert_eq!(runs_in(&root, &root.join("bin")), None);
        assert!(!system_wide(&root));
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

    /// Root runs the script this program holds, handed over on standard input. The copy kept in
    /// the person's folder is only for running by hand: nothing that changes it is run as root.
    #[test]
    fn root_is_never_given_a_file_to_run() {
        for ask in [Ask::None, Ask::Terminal, Ask::Window] {
            let Some((_, args)) = root_shell(ask) else { continue };
            assert_eq!(args.last(), Some(&"-s"), "{ask:?}");
            assert!(args.iter().all(|a| *a == "/bin/sh" || *a == "-s"), "{ask:?}: {args:?}");
        }
        let root = temp("stdin");
        let (program, out) = as_root(&add_script(&root), Ask::None).unwrap();
        assert_eq!(program, "/bin/sh");
        assert!(out.unwrap().status.success());
        assert_eq!(status_in(&root), Status::Listed);
        // A script that fails says why, as before.
        let (_, out) = as_root("echo 'no room' >&2\nexit 3\n", Ask::None).unwrap();
        let out = out.unwrap();
        assert_eq!(out.status.code(), Some(3));
        assert_eq!(String::from_utf8_lossy(&out.stderr).trim(), "no room");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn refusals_say_what_to_do() {
        let r = Refusal::CantAsk("sudo sh /x".into()).reason();
        assert!(r.ends_with("run sudo sh /x in a terminal"), "{r}");
        assert_eq!(Refusal::Declined.reason(), "the password wasn't given");
    }
}
