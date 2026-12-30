//! Make Rivet the desktop's file picker, or stop.
//!
//! Turning it on writes three things, all in the user's own folders:
//! * `~/.local/share/xdg-desktop-portal/portals/rivet.portal` — tells the portal Rivet exists;
//! * `~/.local/share/dbus-1/services/org.freedesktop.impl.portal.desktop.rivet.service` — lets
//!   the session bus start `rivet-files --portal` when a picker is needed;
//! * a `FileChooser=rivet;…;` line in `~/.config/xdg-desktop-portal/<desktop>-portals.conf`
//!   (or `portals.conf`), with the pickers used before kept after it as fallbacks.
//!
//! What it changed is remembered in `~/.local/state/rivet-files/portal-install`, so turning it off puts
//! the original line back and removes only the files it made. Then the portal is restarted.

use std::path::{Path, PathBuf};

use rivet_i18n::t;

use crate::places;

const PORTAL_NAME: &str = "rivet";
const INTERFACE: &str = "org.freedesktop.impl.portal.FileChooser";
const SERVICE_FILE: &str = "org.freedesktop.impl.portal.desktop.rivet.service";

#[derive(Clone, Debug, PartialEq)]
pub enum Status {
    /// Rivet answers file-picker requests.
    On,
    /// Another picker does (its name, if known).
    Off(Option<String>),
    /// Can't be set up from here (inside Flatpak, or a portal folder the system controls).
    Unavailable(String),
}

fn portal_file() -> PathBuf {
    places::data_home().join("xdg-desktop-portal/portals/rivet.portal")
}

fn service_file() -> PathBuf {
    places::data_home().join("dbus-1/services").join(SERVICE_FILE)
}

fn state_file() -> PathBuf {
    places::state_home().join("rivet-files/portal-install")
}

/// Desktop names from XDG_CURRENT_DESKTOP, lower-case ("niri", "gnome").
fn desktops() -> Vec<String> {
    std::env::var("XDG_CURRENT_DESKTOP")
        .unwrap_or_default()
        .split(':')
        .map(|d| d.trim().to_lowercase())
        .filter(|d| !d.is_empty() && d.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_'))
        .collect()
}

/// The config file to edit: the first `<desktop>-portals.conf` that exists, else `portals.conf`
/// if it exists, else a new one for the desktop.
fn target_config() -> PathBuf {
    let dir = places::config_home().join("xdg-desktop-portal");
    let mut names: Vec<String> = desktops().iter().map(|d| format!("{d}-portals.conf")).collect();
    names.push("portals.conf".into());
    names.iter().map(|n| dir.join(n)).find(|p| p.is_file()).unwrap_or_else(|| dir.join(&names[0]))
}

/// The `key=value` in `[preferred]`, if any.
fn preferred(text: &str, key: &str) -> Option<String> {
    let mut in_group = false;
    for line in text.lines() {
        let t = line.trim();
        if t.starts_with('[') {
            in_group = t == "[preferred]";
        } else if in_group
            && let Some((k, v)) = t.split_once('=')
            && k.trim() == key
        {
            return Some(v.trim().to_string());
        }
    }
    None
}

/// Set (or with None, remove) `key=value` in `[preferred]`, keeping everything else as it was.
fn set_preferred(text: &str, key: &str, value: Option<&str>) -> String {
    let mut out: Vec<String> = Vec::new();
    let mut in_group = false;
    let mut group_seen = false;
    let mut done = false;
    let lines: Vec<&str> = text.lines().collect();
    for (i, line) in lines.iter().enumerate() {
        let t = line.trim();
        if t.starts_with('[') {
            // Leaving [preferred] without having found the key: add it at the group's end.
            if in_group && !done {
                if let Some(v) = value {
                    while out.last().is_some_and(|l| l.trim().is_empty()) {
                        out.pop();
                    }
                    out.push(format!("{key}={v}"));
                    out.push(String::new());
                }
                done = true;
            }
            in_group = t == "[preferred]";
            group_seen |= in_group;
        } else if in_group && t.split_once('=').is_some_and(|(k, _)| k.trim() == key) {
            if let Some(v) = value {
                out.push(format!("{key}={v}"));
            }
            done = true;
            continue;
        }
        out.push(line.to_string());
        if i + 1 == lines.len() && in_group && !done {
            if let Some(v) = value {
                out.push(format!("{key}={v}"));
            }
            done = true;
        }
    }
    if !group_seen
        && let Some(v) = value
    {
        if out.last().is_some_and(|l| !l.trim().is_empty()) {
            out.push(String::new());
        }
        out.push("[preferred]".into());
        out.push(format!("{key}={v}"));
    }
    let mut s = out.join("\n");
    s.push('\n');
    s
}

/// The pickers in use before Rivet, to keep after it as fallbacks: from the user's config, else
/// the desktop's defaults in /etc or /usr/share.
fn previous_backends(user_text: &str) -> Vec<String> {
    let mut texts = vec![user_text.to_string()];
    for d in desktops() {
        for base in ["/etc/xdg-desktop-portal", "/usr/share/xdg-desktop-portal"] {
            texts.push(std::fs::read_to_string(Path::new(base).join(format!("{d}-portals.conf"))).unwrap_or_default());
        }
    }
    for base in ["/etc/xdg-desktop-portal", "/usr/share/xdg-desktop-portal"] {
        texts.push(std::fs::read_to_string(Path::new(base).join("portals.conf")).unwrap_or_default());
    }
    for t in texts {
        if let Some(v) = preferred(&t, INTERFACE).or_else(|| preferred(&t, "default")) {
            // No wildcard: `*` would hand the picker to whichever backend happens to be
            // installed, another desktop's included.
            let list: Vec<String> = v.split(';').map(|s| s.trim().to_string()).filter(|s| !s.is_empty() && s != PORTAL_NAME && s != "*").collect();
            if !list.is_empty() {
                return list;
            }
        }
    }
    Vec::new()
}

/// The portals.conf texts xdg-desktop-portal looks through, in its order: the person's own,
/// then the system's (/etc, then the packages' in /usr/share), each desktop's before the
/// plain one. It reads the first that exists.
fn confs() -> Vec<String> {
    let mut dirs = vec![places::config_home().join("xdg-desktop-portal")];
    dirs.extend(["/etc/xdg-desktop-portal", "/usr/share/xdg-desktop-portal"].map(PathBuf::from));
    let mut names: Vec<String> = desktops().iter().map(|d| format!("{d}-portals.conf")).collect();
    names.push("portals.conf".into());
    dirs.iter().flat_map(|d| names.iter().map(move |n| d.join(n))).filter_map(|p| std::fs::read_to_string(p).ok()).collect()
}

/// Whether the conf the portal reads first sends the file picker to Rivet first.
fn chooses_rivet(confs: &[String]) -> bool {
    let Some(first) = confs.first() else { return false };
    let line = preferred(first, INTERFACE).or_else(|| preferred(first, "default"));
    line.and_then(|v| v.split(';').map(str::trim).find(|s| !s.is_empty()).map(str::to_string)).as_deref() == Some(PORTAL_NAME)
}

/// Whether a `rivet.portal` is installed: this person's, or the system's (Rivet Files' package).
fn portal_installed() -> bool {
    portal_file().is_file() || places::host_data_dirs().iter().any(|d| d.join("xdg-desktop-portal/portals/rivet.portal").is_file())
}

/// The command the bus runs to start the picker service.
fn exec() -> Option<String> {
    // .service Exec lines have no quoting rules worth trusting: the path must be plain.
    let plain = |p: &Path| !p.to_string_lossy().chars().any(|c| c.is_whitespace() || "\"'\\".contains(c));
    if let (Some(img), Some(dir)) = (std::env::var_os("APPIMAGE"), std::env::var_os("APPDIR"))
        && std::env::current_exe().is_ok_and(|e| e.starts_with(&dir))
    {
        let img = PathBuf::from(img);
        return plain(&img).then(|| format!("{} --portal", img.display()));
    }
    let exe = std::env::current_exe().ok()?.canonicalize().ok()?;
    if plain(&exe) {
        return Some(format!("{} --portal", exe.display()));
    }
    // This copy's path has a space: use a `rivet-files` command on PATH that runs this same program
    // (the link Preferences → System makes, for instance).
    std::env::var_os("PATH")?
        .to_string_lossy()
        .split(':')
        .map(|d| Path::new(d).join("rivet-files"))
        .find(|c| plain(c) && c.canonicalize().is_ok_and(|r| r == exe))
        .map(|c| format!("{} --portal", c.display()))
}

pub fn status() -> Status {
    if places::in_flatpak() {
        return Status::Unavailable(t!("picker-unavailable-flatpak").into());
    }
    if std::env::var_os("XDG_DESKTOP_PORTAL_DIR").is_some() {
        return Status::Unavailable(t!("picker-unavailable-system").into());
    }
    let text = std::fs::read_to_string(target_config()).unwrap_or_default();
    let first = preferred(&text, INTERFACE).and_then(|v| v.split(';').map(|s| s.trim().to_string()).find(|s| !s.is_empty()));
    // Rivet's own setup, or the system's: a Softcore session's conf names Rivet, and the
    // package installs rivet.portal and its service for everyone.
    let own = first.as_deref() == Some(PORTAL_NAME) && portal_file().is_file() && service_file().is_file();
    if own || (chooses_rivet(&confs()) && portal_installed()) {
        Status::On
    } else {
        Status::Off(first.or_else(|| previous_backends(&text).into_iter().find(|b| b != "*")))
    }
}

/// When the program Rivet was the file picker with is gone (an update renamed it `rivet-files`,
/// or moved it), point the session bus at this one, so other apps' Open windows keep working.
pub fn repair() {
    if places::in_flatpak() || !state_file().is_file() || rivet_xdg::install::is_dev_build() {
        return;
    }
    let Ok(text) = std::fs::read_to_string(service_file()) else { return };
    let gone = text.lines().find_map(|l| l.strip_prefix("Exec=")).and_then(|e| e.split_whitespace().next()).is_some_and(|p| !Path::new(p).is_file());
    if gone && let Some(exec) = exec() {
        let _ = std::fs::write(service_file(), format!("[D-BUS Service]\nName={}\nExec={exec}\n", crate::portal::BUS_NAME));
    }
}

/// Make Rivet the file picker.
pub fn enable() -> Result<(), String> {
    rivet_xdg::install::refuse_dev(t!("desktop-dev-picker"))?;
    if let Status::Unavailable(why) = status() {
        return Err(why);
    }
    let exec = exec().ok_or(t!("picker-error-path"))?;
    let config = target_config();
    if std::fs::symlink_metadata(&config).is_ok_and(|m| m.file_type().is_symlink()) {
        return Err(t!("picker-error-link", path = config.display().to_string()));
    }
    let original = std::fs::read_to_string(&config).ok();
    let text = original.clone().unwrap_or_default();
    let mut chain = vec![PORTAL_NAME.to_string()];
    chain.extend(previous_backends(&text));
    let line = format!("{};", chain.join(";"));
    let write = |p: &Path, s: &str| -> Result<(), String> {
        if let Some(d) = p.parent() {
            std::fs::create_dir_all(d).map_err(|e| format!("{}: {e}", d.display()))?;
        }
        std::fs::write(p, s).map_err(|e| format!("{}: {e}", p.display()))
    };
    // Remember what was there (only the first time, so turning it off restores the real original).
    let made_portal = !portal_file().exists();
    let made_service = !service_file().exists();
    if !state_file().exists() {
        let old = preferred(&text, INTERFACE).unwrap_or_default();
        let state = format!(
            "config={}\nhad_file={}\nhad_line={}\nline={old}\nmade_portal={}\nmade_service={}\n",
            config.display(),
            original.is_some() as u8,
            preferred(&text, INTERFACE).is_some() as u8,
            made_portal as u8,
            made_service as u8
        );
        write(&state_file(), &state)?;
    }
    write(&portal_file(), &format!("[portal]\nDBusName={}\nInterfaces={INTERFACE};\n", crate::portal::BUS_NAME))?;
    write(&service_file(), &format!("[D-BUS Service]\nName={}\nExec={exec}\n", crate::portal::BUS_NAME))?;
    write(&config, &set_preferred(&text, INTERFACE, Some(&line)))?;
    restart_portal();
    Ok(())
}

/// Stop being the file picker: put back what was there before.
pub fn disable() -> Result<(), String> {
    let state = std::fs::read_to_string(state_file()).unwrap_or_default();
    let field = |k: &str| state.lines().find_map(|l| l.strip_prefix(&format!("{k}=")).map(|v| v.to_string()));
    let config = field("config").map(PathBuf::from).unwrap_or_else(target_config);
    if let Ok(text) = std::fs::read_to_string(&config) {
        let restored = if state.is_empty() {
            // Rivet didn't set this up (or forgot how): only take "rivet" out of the list.
            without_rivet(&text)
        } else if field("had_line").as_deref() == Some("1") {
            set_preferred(&text, INTERFACE, field("line").as_deref())
        } else {
            set_preferred(&text, INTERFACE, None)
        };
        // A file Rivet created that now says nothing but an empty [preferred] goes away.
        let empty = restored.lines().all(|l| l.trim().is_empty() || l.trim() == "[preferred]");
        if empty && field("had_file").as_deref() == Some("0") {
            let _ = std::fs::remove_file(&config);
        } else {
            std::fs::write(&config, restored).map_err(|e| format!("{}: {e}", config.display()))?;
        }
    }
    if field("made_portal").as_deref() != Some("0") {
        let _ = std::fs::remove_file(portal_file());
    }
    if field("made_service").as_deref() != Some("0") {
        let _ = std::fs::remove_file(service_file());
    }
    let _ = std::fs::remove_file(state_file());
    restart_portal();
    Ok(())
}

/// The config with "rivet" removed from the FileChooser list (the rest left as it was); the
/// line goes only if nothing else was on it.
fn without_rivet(text: &str) -> String {
    let Some(v) = preferred(text, INTERFACE) else { return text.to_string() };
    let rest: Vec<&str> = v.split(';').map(|s| s.trim()).filter(|s| !s.is_empty() && *s != PORTAL_NAME).collect();
    if rest.len() == v.split(';').filter(|s| !s.trim().is_empty()).count() {
        return text.to_string();
    }
    if rest.is_empty() {
        set_preferred(text, INTERFACE, None)
    } else {
        set_preferred(text, INTERFACE, Some(&format!("{};", rest.join(";"))))
    }
}

/// The portal reads its configuration when it starts.
fn restart_portal() {
    // Test hook for checks: leave the running portal alone.
    if std::env::var_os("RIVET_NO_PORTAL_RESTART").is_some() {
        return;
    }
    // The session bus reads its list of startable services on demand only: without this, the
    // portal's first call says Rivet's picker "is not activatable".
    if let Ok(conn) = zbus::blocking::Connection::session()
        && let Ok(proxy) = zbus::blocking::fdo::DBusProxy::new(&conn)
    {
        let _ = proxy.reload_config();
    }
    let _ = std::process::Command::new("systemctl")
        .args(["--user", "restart", "xdg-desktop-portal.service"])
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status();
}

#[cfg(test)]
mod tests {
    use super::*;

    const CONF: &str = "[preferred]\ndefault=gtk;gnome;\norg.freedesktop.impl.portal.FileChooser=dfiles;gnome;\n";

    #[test]
    fn reads_and_replaces_the_preferred_line() {
        assert_eq!(preferred(CONF, INTERFACE).as_deref(), Some("dfiles;gnome;"));
        let on = set_preferred(CONF, INTERFACE, Some("rivet;dfiles;gnome;"));
        assert_eq!(preferred(&on, INTERFACE).as_deref(), Some("rivet;dfiles;gnome;"));
        assert_eq!(preferred(&on, "default").as_deref(), Some("gtk;gnome;"));
        let back = set_preferred(&on, INTERFACE, Some("dfiles;gnome;"));
        assert_eq!(back, CONF);
    }

    #[test]
    fn adds_the_line_or_the_group_when_missing() {
        let t = set_preferred("[preferred]\ndefault=gtk;\n", INTERFACE, Some("rivet;*;"));
        assert_eq!(preferred(&t, INTERFACE).as_deref(), Some("rivet;*;"));
        let t = set_preferred("", INTERFACE, Some("rivet;*;"));
        assert_eq!(t, "[preferred]\norg.freedesktop.impl.portal.FileChooser=rivet;*;\n");
        // Removing it again leaves the rest alone.
        let t = set_preferred("[preferred]\ndefault=gtk;\norg.freedesktop.impl.portal.FileChooser=rivet;\n", INTERFACE, None);
        assert_eq!(t, "[preferred]\ndefault=gtk;\n");
    }

    #[test]
    fn turning_off_without_a_record_only_removes_rivet() {
        let mine = "[preferred]\norg.freedesktop.impl.portal.FileChooser=gnome;\n";
        assert_eq!(without_rivet(mine), mine);
        let with = "[preferred]\norg.freedesktop.impl.portal.FileChooser=rivet;dfiles;gnome;\n";
        assert_eq!(preferred(&without_rivet(with), INTERFACE).as_deref(), Some("dfiles;gnome;"));
        let only = "[preferred]\ndefault=gtk;\norg.freedesktop.impl.portal.FileChooser=rivet;\n";
        assert_eq!(without_rivet(only), "[preferred]\ndefault=gtk;\n");
    }

    #[test]
    fn previous_pickers_skip_rivet() {
        let t = "[preferred]\norg.freedesktop.impl.portal.FileChooser=rivet;dfiles;gnome;\n";
        assert_eq!(previous_backends(t), vec!["dfiles".to_string(), "gnome".to_string()]);
        let t = "[preferred]\norg.freedesktop.impl.portal.FileChooser=rivet;dfiles;*;\n";
        assert_eq!(previous_backends(t), vec!["dfiles".to_string()]);
    }

    #[test]
    fn the_first_conf_found_decides() {
        let system = "[preferred]\ndefault=rivet-shell;softcore;rivet;\norg.freedesktop.impl.portal.FileChooser=rivet\n".to_string();
        assert!(chooses_rivet(std::slice::from_ref(&system)));
        // The person's own conf comes first and wins, whatever the system's says.
        let mine = "[preferred]\norg.freedesktop.impl.portal.FileChooser=gnome;\n".to_string();
        assert!(!chooses_rivet(&[mine, system.clone()]));
        assert!(chooses_rivet(&["[preferred]\ndefault=rivet;gtk;\n".to_string()]));
        assert!(!chooses_rivet(&[]));
    }
}
