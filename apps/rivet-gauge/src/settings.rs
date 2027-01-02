//! Rivet Gauge's settings: `key=value` lines in `~/.config/rivet-gauge/settings`, read and written
//! by `rivet_xdg::settings`. The look (`rivet_look::live::Appearance`) is kept under the keys every
//! app uses, and the keys the person changed as `keys.ID=` lines. To add a setting: a field here
//! with its key (`rivet_app::Settings`).

use rivet_look::live::Appearance;

/// How often it reads the computer, in seconds, as Preferences offers it.
pub const EVERY: [u32; 3] = [1, 2, 5];

#[derive(Clone, Debug, PartialEq, rivet_app::Settings)]
#[settings(program = "rivet-gauge", words)]
pub struct Settings {
    #[look]
    pub look: Appearance,
    #[key("show_sidebar", default = true)]
    pub show_sidebar: bool,
    /// Seconds between readings: one of [EVERY].
    #[key("every", default = 2, with = every)]
    pub every: u32,
    /// Every user's processes, not only this user's.
    #[key("everyone")]
    pub everyone: bool,
    /// Ask before ending or force quitting a process.
    #[key("ask_first", default = true)]
    pub ask_first: bool,
    /// The processes as a tree, each under the one that started it.
    #[key("tree")]
    pub tree: bool,
    /// What AI assistants may use, on the AI Tools page.
    #[ai]
    pub ai: rivet_tools::Switches,
    /// Each action's keys, the person's changes kept as `keys.ID=` lines.
    #[keys(crate::keys::ALL)]
    pub keys: rivet_look::keys::Keymap,
    /// The file as it was read, so keys this version doesn't know are written back unchanged.
    #[file]
    file: rivet_app::settings::File,
}

/// The seconds between readings, only ever one of [EVERY].
mod every {
    use rivet_app::settings::File;

    pub fn read(file: &File, key: &str) -> Option<u32> {
        file.get(key)?.parse().ok().filter(|n| super::EVERY.contains(n))
    }

    pub fn write(every: &u32, file: &mut File, key: &str) {
        file.set(key, every);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_interval_it_doesnt_offer_is_two_seconds() {
        let mut file = rivet_xdg::settings::Settings::default();
        file.set("every", 7u32);
        assert_eq!(Settings::from_file(file).every, 2);
        assert!(Settings::default().ask_first && !Settings::default().everyone);
    }
}
