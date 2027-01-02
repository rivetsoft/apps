//! Rivet Manager's settings, kept in `~/.config/rivet-welcome/settings` as plain `key=value`
//! lines, read and written by `rivet_xdg::settings`. Checks (screenshot runs) never save. The tray
//! reads the same file, and goes away when it's turned off here.

use std::path::PathBuf;

use rivet_look::live::Appearance;

/// Which versions to install: the channel every app follows (rivet-install keeps it, and each
/// app's own).
pub use rivet_install::channel::Channel;

/// Rivet Manager's accent when none was chosen: orange.
const ACCENT: [u8; 3] = [0xe6, 0x61, 0x00];

#[derive(Clone, Debug, PartialEq, rivet_app::Settings)]
#[settings(program = "rivet-manager", words, reload, path = path)]
pub struct Settings {
    #[look(accent = ACCENT)]
    pub look: Appearance,
    /// What AI assistants may use, on the AI Tools page (docs/app-tools.md).
    #[ai]
    pub ai: rivet_tools::Switches,
    /// Keep the tray icon, started when you sign in.
    #[key("tray", default = true)]
    pub tray: bool,
    /// Say so (a desktop notification) when there are updates.
    #[key("notify", default = true)]
    pub notify: bool,
    /// Look again every this many hours while signed in (0: only when the tray starts).
    #[key("check_hours", default = 6)]
    pub check_hours: u32,
    #[key("channel", with = channel)]
    pub channel: Channel,
    /// Build apps from source rather than download them (each app can say otherwise).
    #[key("build_from_source", with = build_from_source)]
    pub build_from_source: bool,
    /// The introduction was seen (finished or skipped), so it doesn't open again on its own.
    #[key("intro_seen")]
    pub intro_seen: bool,
    /// Each action's keys, the person's changes kept as `keys.ID=` lines.
    #[keys(crate::keys::ALL)]
    pub keys: rivet_look::keys::Keymap,
    /// The file as it was read, so keys this version doesn't know are written back unchanged.
    #[file]
    pub(crate) file: rivet_app::settings::File,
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

/// The channel as rivet-install reads it, with Rivet Manager 0.4.0's switch, before there were
/// channels.
mod channel {
    use rivet_app::settings::File;
    use rivet_install::channel::{Channel, from_settings};

    pub fn read(file: &File, _: &str) -> Option<Channel> {
        Some(from_settings(&file.text()))
    }

    pub fn write(channel: &Channel, file: &mut File, key: &str) {
        file.set(key, channel.key());
    }
}

/// The switch as rivet-install reads it.
mod build_from_source {
    use rivet_app::settings::File;

    pub fn read(file: &File, _: &str) -> Option<bool> {
        Some(rivet_install::build::every_app_in(&file.text()))
    }

    pub fn write(on: &bool, file: &mut File, key: &str) {
        file.set(key, on);
    }
}

#[cfg(test)]
impl Settings {
    fn parse(text: &str) -> Settings {
        Settings::from_file(rivet_app::settings::File::parse(text))
    }
}

/// Start the tray when you sign in, or don't.
pub fn set_autostart(on: bool) -> Result<(), String> {
    if held() {
        return Ok(());
    }
    rivet_xdg::install::refuse_dev("a sign-in entry")?;
    rivet_install::tray::set_autostart(on, crate::local::this_exe().as_deref())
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
        assert_eq!(Settings::parse("prereleases=false").channel, Channel::Stable);
        assert_eq!(Settings::parse("channel=edge\nprereleases=false").channel, Channel::Edge);
    }
}
