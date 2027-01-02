//! Rivet Manager's settings for updates, as the Updates page changes them: the same file Manager,
//! its tray and rivet-tui read (rivet-install), one key at a time, so the rest of it stays.

use std::path::PathBuf;

use rivet_install::channel::{self, Channel};
use rivet_install::system::{self, Env, Platform};
use rivet_xdg::settings::{Settings, write_key};

/// Rivet Manager, when it's installed.
pub fn manager() -> Option<PathBuf> {
    rivet_xdg::launch::rivet_program("rivet-manager")
}

#[derive(Clone, Debug, PartialEq)]
pub struct Updates {
    pub tray: bool,
    pub notify: bool,
    pub check_hours: u32,
    pub channel: Channel,
    /// Whether Rivet Manager updates the system here.
    pub system_on: bool,
    pub platform: Platform,
}

/// What the file says, with Manager's own defaults.
fn from_text(text: &str, platform: Platform) -> Updates {
    let f = Settings::parse(text);
    let system_on = platform.backend.is_some() && f.get("system_updates").map_or(platform.ours(), |_| f.flag("system_updates", false));
    Updates { tray: f.flag("tray", true), notify: f.flag("notify", true), check_hours: f.value("check_hours", 6), channel: channel::from_settings(text), system_on, platform }
}

pub fn read() -> Result<Updates, String> {
    // What the system is doesn't change while Settings is open.
    static PLATFORM: std::sync::OnceLock<Platform> = std::sync::OnceLock::new();
    let platform = PLATFORM.get_or_init(|| system::platform(&Env::here())).clone();
    let text = match std::fs::read_to_string(channel::settings_path()) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(e) => return Err(e.to_string()),
    };
    Ok(from_text(&text, platform))
}

pub fn save(key: &str, value: impl std::fmt::Display) -> Result<(), String> {
    write_key(&channel::settings_path(), key, value).map_err(|e| e.to_string())
}

/// Turn the tray on (started now and at sign-in) or off (it sees the change and goes).
pub fn set_tray(on: bool) -> Result<(), String> {
    save("tray", on)?;
    let manager = manager();
    rivet_install::tray::set_autostart(on, manager.as_deref())?;
    if on && let Some(m) = manager {
        rivet_xdg::launch::spawn(&m, &["--tray".to_string()])?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn platform() -> Platform {
        system::platform(&Env { root: "/nonexistent".into(), programs: Some("/nonexistent".into()), cache: "/nonexistent".into(), desktop: String::new() })
    }

    #[test]
    fn reads_managers_file_with_its_defaults() {
        let u = from_text("", platform());
        assert!(u.tray && u.notify && u.check_hours == 6 && u.channel == Channel::Stable && !u.system_on);
        let u = from_text("tray=false\nnotify=false\ncheck_hours=0\nprereleases=true\nsystem_updates=true\n", platform());
        // Nothing to update through here, so system updates stay off whatever the file says.
        assert!(!u.tray && !u.notify && u.check_hours == 0 && u.channel == Channel::Pre && !u.system_on);
    }
}
