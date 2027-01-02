//! `softcore install`: the files a session needs outside Softcore itself, which a package
//! would otherwise put in place. Without them apps can't reach the desktop's portal (the
//! file picker, screen sharing), and login managers don't list Softcore.
//!
//! For one person it writes the session's files under their home. With `--system`, as root,
//! it installs Softcore for everyone: the program itself, those files, and the entry that
//! puts Softcore in a login manager's list of sessions. That entry is for Softcore on its own:
//! the Rivetsoft desktop has its own, Rivetsoft, which Rivet Manager, rivet-tui and rivet-desktop
//! put there instead. The entry starts a small launcher, /usr/local/bin/softcore-session, which
//! runs the Softcore of whoever signs in (the one Rivet Manager and rivet-tui keep up to date in
//! ~/.local/bin) and only else this one, so the session never stays on an old copy.
//!
//! Both also install Rivet's four cursor themes as ordinary ones (rivet-cursor's export), so
//! apps that load their cursor themselves (GTK 3, Xwayland) and other desktops have them too.

use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

const TARGET: &str = include_str!("../data/softcore-session.target");
const PORTAL: &str = include_str!("../data/softcore.portal");
const PORTALS_CONF: &str = include_str!("../data/softcore-portals.conf");
const ENTRY: &str = include_str!("../data/softcore-session.desktop");
const LAUNCHER: &str = include_str!("../data/softcore-session");

/// Where the program goes for everyone.
const PROGRAM: &str = "/usr/local/bin/softcore";

/// Where shared files go for everyone: FreeBSD keeps /usr/share for the base system, and what is
/// added (login managers, the portal, Xcursor) looks in /usr/local/share.
const SHARE: &str = if cfg!(target_os = "freebsd") { "/usr/local/share" } else { "/usr/share" };

/// A place on this machine, or under `DESTDIR` for someone making a package.
fn rooted(path: &str) -> PathBuf {
    match std::env::var_os("DESTDIR").filter(|d| !d.is_empty()) {
        Some(d) => PathBuf::from(d).join(path.trim_start_matches('/')),
        None => PathBuf::from(path),
    }
}

/// Where each file goes, and what is in it.
fn files(system: bool) -> Vec<(PathBuf, String)> {
    if system {
        let mut files = vec![
            (rooted(&format!("{SHARE}/xdg-desktop-portal/portals/softcore.portal")), PORTAL.into()),
            (rooted(&format!("{SHARE}/xdg-desktop-portal/softcore-portals.conf")), PORTALS_CONF.into()),
            (rooted("/usr/local/bin/softcore-session"), LAUNCHER.into()),
            (rooted(&format!("{SHARE}/wayland-sessions/softcore.desktop")), ENTRY.into()),
        ];
        // No systemd off Linux, so no session target.
        if cfg!(target_os = "linux") {
            files.insert(0, (rooted("/usr/lib/systemd/user/softcore-session.target"), TARGET.into()));
        }
        files
    } else {
        let (config, data) = (rivet_xdg::places::config_home(), rivet_xdg::places::data_home());
        let mut files = vec![(data.join("xdg-desktop-portal/portals/softcore.portal"), PORTAL.into()), (config.join("xdg-desktop-portal/softcore-portals.conf"), PORTALS_CONF.into())];
        if cfg!(target_os = "linux") {
            files.insert(0, (config.join("systemd/user/softcore-session.target"), TARGET.into()));
        }
        files
    }
}

/// A script (the launcher) is written so everyone can run it: the login manager runs it as
/// whoever signs in.
fn write(path: &Path, text: &str) -> Result<&'static str, String> {
    let mode = if text.starts_with("#!") { 0o755 } else { 0o644 };
    let have_mode = std::fs::metadata(path).map(|m| m.permissions().mode() & 0o777).ok();
    match std::fs::read_to_string(path) {
        Ok(have) if have == text && have_mode == Some(mode) => return Ok("as it should be"),
        _ => {}
    }
    let was_there = path.exists();
    if let Some(d) = path.parent() {
        std::fs::create_dir_all(d).map_err(|e| format!("couldn't make {}: {e}", d.display()))?;
    }
    std::fs::write(path, text).and_then(|_| std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode))).map_err(|e| format!("couldn't write {}: {e}", path.display()))?;
    Ok(if was_there { "brought up to date" } else { "written" })
}

/// Put this program where everyone can run it. Written beside its place and moved in, so a
/// Softcore that is running from there goes on running the one it started as.
fn program(to: &Path) -> Result<&'static str, String> {
    let from = std::env::current_exe().map_err(|e| format!("couldn't find this program: {e}"))?;
    if from.canonicalize().ok() == to.canonicalize().ok() {
        return Ok("this is it");
    }
    let bytes = std::fs::read(&from).map_err(|e| format!("couldn't read {}: {e}", from.display()))?;
    if std::fs::read(to).is_ok_and(|have| have == bytes) {
        return Ok("as it should be");
    }
    let was_there = to.exists();
    if let Some(d) = to.parent() {
        std::fs::create_dir_all(d).map_err(|e| format!("couldn't make {}: {e}", d.display()))?;
    }
    let beside = to.with_extension("new");
    std::fs::write(&beside, &bytes).and_then(|_| std::fs::set_permissions(&beside, std::fs::Permissions::from_mode(0o755))).and_then(|_| std::fs::rename(&beside, to)).map_err(|e| {
        let _ = std::fs::remove_file(&beside);
        format!("couldn't write {}: {e}", to.display())
    })?;
    Ok(if was_there { "brought up to date" } else { "written" })
}

/// Where Rivet's cursor themes go: where Xcursor and hyprcursor look, for one person or for
/// everyone (on Linux not /usr/local/share, which Xcursor doesn't look in; FreeBSD's looks only
/// there).
fn cursor_icons(system: bool) -> PathBuf {
    if system { rooted(&format!("{SHARE}/icons")) } else { rivet_xdg::places::data_home().join("icons") }
}

fn cursor_themes(system: bool, remove: bool, say: &mut dyn FnMut(&Path, Result<&str, String>)) {
    use rivet_cursor::export;
    let icons = cursor_icons(system);
    for look in rivet_cursor::Look::ALL {
        let id = rivet_cursor::rivet_id(look);
        let folder = icons.join(export::folder_name(&id));
        let done = if remove {
            match export::remove(&id, &icons) {
                Ok(Some(_)) => Ok("taken away"),
                Ok(None) => Ok("wasn't there"),
                Err(e) => Err(format!("couldn't take {} away: {e}", folder.display())),
            }
        } else {
            let name = rivet_cursor::rivet_name(look);
            let was_there = export::written_id(&folder).is_some();
            export::write(&rivet_cursor::Theme::rivet(look, rivet_cursor::DEFAULT_ACCENT), &id, &name, &icons, &export::Options::default()).map(|_| if was_there { "brought up to date" } else { "written" }).map_err(|e| format!("couldn't write {}: {e}", folder.display()))
        };
        say(&folder, done);
    }
}

const USAGE: &str = "\
softcore install              For you: the session target, the portal files and Rivet's
                              cursor themes
softcore install --system     For everyone, as root: the program, those files, and the entry
                              that puts Softcore in the login manager's list (it starts your
                              own Softcore when you have one, else this one)
softcore uninstall [--system] Take them away again
";

pub fn run(args: &[String], remove: bool) -> i32 {
    let system = match args {
        [] => false,
        [a] if a == "--system" => true,
        _ => {
            eprint!("{USAGE}");
            return 2;
        }
    };
    let mut failed = false;
    let mut say = |path: &Path, done: Result<&str, String>| match done {
        Ok(how) => println!("{}: {how}", path.display()),
        Err(e) => {
            eprintln!("softcore: {e}");
            failed = true;
        }
    };
    let mut paths: Vec<(PathBuf, String)> = files(system);
    if remove {
        if system {
            paths.push((rooted(PROGRAM), String::new()));
        }
        for (path, _) in &paths {
            let done = match std::fs::remove_file(path) {
                Ok(()) => Ok("taken away"),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok("wasn't there"),
                Err(e) => Err(format!("couldn't take {} away: {e}", path.display())),
            };
            say(path, done);
        }
        cursor_themes(system, true, &mut say);
    } else {
        if system {
            let to = rooted(PROGRAM);
            say(&to, program(&to));
        }
        for (path, text) in &paths {
            say(path, write(path, text));
        }
        cursor_themes(system, false, &mut say);
    }
    if !system && cfg!(target_os = "linux") {
        // systemd reads unit files when told to.
        let _ = std::process::Command::new("systemctl").args(["--user", "daemon-reload"]).status();
    }
    if failed {
        if system && unsafe { libc::geteuid() } != 0 && std::env::var_os("DESTDIR").is_none() {
            eprintln!("\nInstalling for everyone needs root: sudo {} install --system", std::env::current_exe().map(|e| e.display().to_string()).unwrap_or_else(|_| "softcore".into()));
        }
        return 1;
    }
    if !remove {
        println!(
            "{}",
            if system { "\nSoftcore is in the login manager's list of sessions from the next time you log out." } else { "\nThis takes effect the next time Softcore starts on displays of its own.\nTo install Softcore for everyone and list it in the login manager: sudo softcore install --system" }
        );
    }
    0
}

/// The entries login managers read that start Softcore, the Rivetsoft desktop's first, each in
/// the order they look (/usr/local/share comes first in XDG_DATA_DIRS and hides the other).
const ENTRIES: [&str; 4] = ["/usr/local/share/wayland-sessions/rivetsoft.desktop", "/usr/share/wayland-sessions/rivetsoft.desktop", "/usr/local/share/wayland-sessions/softcore.desktop", "/usr/share/wayland-sessions/softcore.desktop"];

/// The launchers an entry can start, which run your own Softcore first: Softcore's own, which
/// `install --system` writes, and the Rivetsoft desktop's, which Rivet Manager writes; and the
/// Arch packages' of each.
const LAUNCHERS: [&str; 4] = ["/usr/local/bin/softcore-session", "/usr/bin/softcore-session", "/usr/local/bin/rivetsoft-session", "/usr/bin/rivetsoft-session"];

fn runnable(p: &Path) -> bool {
    std::fs::metadata(p).is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
}

/// What signing in to Softcore starts for this person: the entry, and the program it ends up
/// running (through the launcher, the one the launcher picks).
fn session(root: &Path, bin_home: &Path) -> Option<(PathBuf, PathBuf)> {
    let (entry, text) = ENTRIES.iter().map(|e| root.join(e.trim_start_matches('/'))).find_map(|p| Some((p.clone(), std::fs::read_to_string(&p).ok()?)))?;
    let exec = text.lines().find_map(|l| l.trim().strip_prefix("Exec="))?.split_whitespace().next()?.to_string();
    let system = ["usr/local/bin/softcore", "usr/bin/softcore"].map(|p| root.join(p));
    let program = if LAUNCHERS.contains(&exec.as_str()) {
        std::iter::once(bin_home.join("softcore")).chain(system).find(|p| runnable(p))?
    } else if exec.starts_with('/') {
        root.join(exec.trim_start_matches('/'))
    } else {
        ["usr/local/bin", "usr/bin"].iter().map(|d| root.join(d).join(&exec)).find(|p| runnable(p))?
    };
    Some((entry, program))
}

fn bin_home() -> PathBuf {
    std::env::var_os("XDG_BIN_HOME").map(PathBuf::from).filter(|p| p.is_absolute()).unwrap_or_else(|| rivet_xdg::places::home().join(".local/bin"))
}

fn version_of(program: &Path) -> String {
    std::process::Command::new(program)
        .arg("--version")
        .stdin(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .output()
        .ok()
        .and_then(|o| String::from_utf8_lossy(&o.stdout).lines().next().map(|l| l.trim_start_matches("softcore ").to_string()))
        .filter(|v| !v.is_empty())
        .unwrap_or_else(|| "of an unknown version".into())
}

/// `softcore doctor`: this program, and the one the login screen's session starts. 1 when they
/// differ, so a script can tell.
pub fn doctor() -> i32 {
    let me = std::env::current_exe().ok();
    let shown = me.as_ref().map_or_else(|| "softcore".into(), |p| p.display().to_string());
    println!("This is {shown} {}.", env!("CARGO_PKG_VERSION"));
    let Some((entry, program)) = session(Path::new("/"), &bin_home()) else {
        println!("The login screen doesn't list Rivetsoft or Softcore, or the program its entry names isn't there.\nRivet Manager and rivet-tui list Rivetsoft when they install Softcore; sudo softcore install --system lists this one as Softcore.");
        return 1;
    };
    println!("Your Softcore session runs {} {} ({}).", program.display(), version_of(&program), entry.display());
    if program.canonicalize().ok() == me.and_then(|m| m.canonicalize().ok()) {
        println!("That's this one.");
        0
    } else {
        println!("That's not this one. Rivet Manager's Doctor, or rivet-tui install softcore, points the login screen at the Softcore you installed; sign out and back in after.");
        1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn exe(p: &Path) {
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, "#!/bin/sh\n").unwrap();
        std::fs::set_permissions(p, std::fs::Permissions::from_mode(0o755)).unwrap();
    }

    #[test]
    fn the_entry_for_everyone_starts_the_launcher() {
        let files = files(true);
        let entry = files.iter().find(|(p, _)| p.ends_with("wayland-sessions/softcore.desktop")).unwrap();
        assert!(entry.1.contains("\nExec=/usr/local/bin/softcore-session\n"));
        let launcher = files.iter().find(|(p, _)| p.ends_with("usr/local/bin/softcore-session")).unwrap();
        assert!(launcher.1.starts_with("#!/bin/sh\n"));
        let dir = std::env::temp_dir().join(format!("softcore-install-write-{}", std::process::id()));
        let path = dir.join("softcore-session");
        assert_eq!(write(&path, LAUNCHER), Ok("written"));
        assert_eq!(std::fs::metadata(&path).unwrap().permissions().mode() & 0o777, 0o755);
        assert_eq!(write(&path, LAUNCHER), Ok("as it should be"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_session_runs_your_own_copy_through_the_launcher() {
        let root = std::env::temp_dir().join(format!("softcore-install-session-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let mine = root.join("home/.local/bin");
        let entry = root.join("usr/share/wayland-sessions/softcore.desktop");
        assert_eq!(session(&root, &mine), None);
        std::fs::create_dir_all(entry.parent().unwrap()).unwrap();
        // An entry from before the launcher: always the copy for everyone.
        std::fs::write(&entry, "[Desktop Entry]\nExec=/usr/local/bin/softcore\n").unwrap();
        exe(&root.join("usr/local/bin/softcore"));
        exe(&mine.join("softcore"));
        assert_eq!(session(&root, &mine), Some((entry.clone(), root.join("usr/local/bin/softcore"))));
        std::fs::write(&entry, ENTRY).unwrap();
        assert_eq!(session(&root, &mine), Some((entry.clone(), mine.join("softcore"))));
        assert_eq!(session(&root, &root.join("nobody")), Some((entry.clone(), root.join("usr/local/bin/softcore"))));
        // The Arch package's entry starts its launcher in /usr/bin, which picks the same way.
        std::fs::write(&entry, "[Desktop Entry]\nExec=/usr/bin/softcore-session\n").unwrap();
        assert_eq!(session(&root, &mine), Some((entry, mine.join("softcore"))));
        // The Rivetsoft desktop's entry comes first, and its launcher picks the same way too.
        let desktop = root.join("usr/share/wayland-sessions/rivetsoft.desktop");
        std::fs::write(&desktop, "[Desktop Entry]\nName=Rivetsoft\nExec=/usr/bin/rivetsoft-session\n").unwrap();
        assert_eq!(session(&root, &mine), Some((desktop, mine.join("softcore"))));
        let _ = std::fs::remove_dir_all(&root);
    }

    /// Every interface xdg-desktop-portal has is named, and each goes to a backend of
    /// Rivetsoft's own or to none; the keyring goes to Rivet Lockbox first, and to another
    /// keyring only where it isn't installed (docs/portal.md).
    #[test]
    fn every_portal_goes_to_rivetsofts_own_backends() {
        const EVERY: &[&str] =
            &["Access", "Account", "AppChooser", "Background", "Clipboard", "DynamicLauncher", "Email", "FileChooser", "GlobalShortcuts", "Inhibit", "InputCapture", "Lockdown", "Notification", "Print", "RemoteDesktop", "ScreenCast", "Screenshot", "Secret", "Settings", "Usb", "Wallpaper"];
        let ours = ["softcore", "rivet", "rivet-shell", "none"];
        let lines: Vec<(&str, &str)> = PORTALS_CONF.lines().filter(|l| !l.starts_with('#') && !l.starts_with('[')).filter_map(|l| l.split_once('=')).collect();
        for (key, backends) in &lines {
            let backends: Vec<&str> = backends.split(';').filter(|b| !b.is_empty()).collect();
            assert!(!backends.is_empty(), "{key} names no backend");
            if *key == "org.freedesktop.impl.portal.Secret" {
                assert_eq!(backends.first(), Some(&"rivet-lockbox"), "the keyring goes to Rivet Lockbox first");
                continue;
            }
            for b in backends {
                assert!(ours.contains(&b), "{key} goes to {b}");
            }
        }
        for name in EVERY {
            let key = format!("org.freedesktop.impl.portal.{name}");
            assert!(lines.iter().any(|(k, _)| *k == key), "{key} isn't named");
        }
        assert!(lines.iter().any(|(k, _)| *k == "default"));
    }
}
