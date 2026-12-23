//! Rivet Manager's settings, kept in `~/.config/rivet-welcome/settings` as plain `key=value`
//! lines, read and written by `rivet_xdg::settings`. Checks (screenshot runs) never save. The tray
//! reads the same file, and goes away when it's turned off here.

use std::path::PathBuf;

use rivet_i18n::t;
use rivet_look::live::Appearance;

/// Which versions to install: the channel every app follows (rivet-install keeps it, and each
/// app's own).
pub use rivet_install::channel::Channel;

/// Rivet Manager's accent when none was chosen: orange.
const ACCENT: [u8; 3] = [0xe6, 0x61, 0x00];

#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    pub look: Appearance,
    /// What AI assistants may use, on the AI Tools page (docs/app-tools.md).
    pub ai: rivet_tools::Switches,
    /// Keep the tray icon, started when you sign in.
    pub tray: bool,
    /// Say so (a desktop notification) when there are updates.
    pub notify: bool,
    /// Look again every this many hours while signed in (0: only when the tray starts).
    pub check_hours: u32,
    pub channel: Channel,
    /// Build apps from source rather than download them (each app can say otherwise).
    pub build_from_source: bool,
    /// The introduction was seen (finished or skipped), so it doesn't open again on its own.
    pub intro_seen: bool,
    /// Each action's keys, the person's changes kept as `keys.ID=` lines.
    pub keys: rivet_look::keys::Keymap,
}

impl Default for Settings {
    fn default() -> Self {
        Settings::parse("")
    }
}

pub fn path() -> PathBuf {
    rivet_install::channel::settings_path()
}

/// Never save from now on in this process (screenshot runs).
pub fn hold() {
    rivet_xdg::settings::hold();
}

pub fn held() -> bool {
    rivet_xdg::settings::held()
}

impl Settings {
    pub fn load() -> Settings {
        std::fs::read_to_string(path()).map(|t| Settings::parse(&t)).unwrap_or_default()
    }

    fn parse(text: &str) -> Settings {
        let f = rivet_xdg::settings::Settings::parse(text);
        let mut look = Appearance::load(&f);
        if f.get("accent").is_none() {
            look.accent = ACCENT;
        }
        Settings {
            look,
            ai: rivet_tools::Switches::from_file(&f),
            tray: f.flag("tray", true),
            notify: f.flag("notify", true),
            check_hours: f.value("check_hours", 6),
            // With Rivet Manager 0.4.0's switch, before there were channels.
            channel: rivet_install::channel::from_settings(text),
            build_from_source: rivet_install::build::every_app_in(text),
            intro_seen: f.flag("intro_seen", false),
            keys: rivet_look::keys::Keymap::load(crate::keys::ALL, &f),
        }
    }

    /// Writes the file over what's there now, so keys the tray or a newer version wrote stay.
    pub fn save(&self) {
        let p = path();
        let mut f = rivet_xdg::settings::Settings::read(&p);
        self.look.store(&mut f);
        self.ai.store(&mut f);
        f.set("tray", self.tray);
        f.set("notify", self.notify);
        f.set("check_hours", self.check_hours);
        f.set("channel", self.channel.key());
        f.set("build_from_source", self.build_from_source);
        f.set("intro_seen", self.intro_seen);
        self.keys.store(&mut f);
        if let Err(e) = f.write(&p) {
            eprintln!("rivet-manager: couldn't save the settings: {e}");
        }
    }
}

/// Start the tray when you sign in, or don't.
pub fn set_autostart(on: bool) -> Result<(), String> {
    if held() {
        return Ok(());
    }
    rivet_xdg::install::refuse_dev("a sign-in entry")?;
    let p = rivet_install::paths::tray_autostart();
    // Rivet Welcome's entry, from before the rename, is replaced either way.
    let old = rivet_install::paths::old_tray_autostart();
    if let Err(e) = std::fs::remove_file(&old)
        && e.kind() != std::io::ErrorKind::NotFound
    {
        return Err(t!("error-remove", path = old.display().to_string(), error = e.to_string()));
    }
    if !on {
        return match std::fs::remove_file(&p) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
                Err(t!("error-remove", path = p.display().to_string(), error = e.to_string()))
            }
            _ => Ok(()),
        };
    }
    let exe = crate::local::this_exe().ok_or(t!("error-no-program"))?;
    let text = include_str!("../data/rivet-manager-tray.desktop")
        .replace("Exec=rivet-manager", &format!("Exec=\"{}\"", exe.display()));
    if let Some(d) = p.parent() {
        std::fs::create_dir_all(d).map_err(|e| e.to_string())?;
    }
    std::fs::write(&p, text).map_err(|e| t!("error-write", path = p.display().to_string(), error = e.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_keep_the_tray() {
        let s = Settings::default();
        assert!(s.tray && s.notify && s.check_hours == 6 && s.channel == Channel::Stable);
        assert_eq!(s.look.accent, ACCENT);
    }

    #[test]
    fn the_look_round_trips() {
        let s = Settings::parse("theme=dark\naccent=#3584e4\nfollow_desktop_colors=false\ntray=false\ncheck_hours=12");
        assert_eq!(s.look.mode, rivet_look::theme::Mode::Dark);
        assert_eq!(s.look.accent, [0x35, 0x84, 0xe4]);
        assert!(!s.look.follow_desktop_colors && !s.tray && s.check_hours == 12);
    }

    #[test]
    fn channels_round_trip_and_0_4_0_settings_carry_over() {
        for c in [Channel::Stable, Channel::Pre, Channel::Edge] {
            let line = format!("channel={}", c.key());
            assert_eq!(Settings::parse(&line).channel, c);
        }
        assert_eq!(Settings::parse("prereleases=true").channel, Channel::Pre);
        assert_eq!(
            Settings::parse("prereleases=false").channel,
            Channel::Stable
        );
        assert_eq!(
            Settings::parse("channel=edge\nprereleases=false").channel,
            Channel::Edge
        );
    }
}
