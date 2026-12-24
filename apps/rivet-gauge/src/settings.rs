//! Rivet Gauge's settings: `key=value` lines in `~/.config/rivet-gauge/settings`, read and written
//! by `rivet_xdg::settings`. The look (`rivet_look::live::Appearance`) is kept under the keys every
//! app uses, and the keys the person changed as `keys.ID=` lines. To add a setting: a field here, a line in `from_file` and a line in `save`.

use rivet_look::live::Appearance;

pub const PROGRAM: &str = "rivet-gauge";

/// How often it reads the computer, in seconds, as Preferences offers it.
pub const EVERY: [u32; 3] = [1, 2, 5];

#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    pub look: Appearance,
    pub show_sidebar: bool,
    /// Seconds between readings: one of [EVERY].
    pub every: u32,
    /// Every user's processes, not only this user's.
    pub everyone: bool,
    /// Ask before ending or force quitting a process.
    pub ask_first: bool,
    /// The processes as a tree, each under the one that started it.
    pub tree: bool,
    /// What AI assistants may use, on the AI Tools page.
    pub ai: rivet_tools::Switches,
    /// Each action's keys, the person's changes kept as `keys.ID=` lines.
    pub keys: rivet_look::keys::Keymap,
    /// The file as it was read, so keys this version doesn't know are written back unchanged.
    file: rivet_xdg::settings::Settings,
}

impl Default for Settings {
    fn default() -> Self {
        Settings::from_file(rivet_xdg::settings::Settings::default())
    }
}

impl Settings {
    pub fn load() -> Settings {
        Settings::from_file(rivet_xdg::settings::Settings::load(PROGRAM))
    }

    fn from_file(file: rivet_xdg::settings::Settings) -> Settings {
        let every = file.value("every", 2u32);
        Settings {
            look: Appearance::load(&file),
            show_sidebar: file.flag("show_sidebar", true),
            every: if EVERY.contains(&every) { every } else { 2 },
            everyone: file.flag("everyone", false),
            ask_first: file.flag("ask_first", true),
            tree: file.flag("tree", false),
            ai: rivet_tools::Switches::from_file(&file),
            keys: rivet_look::keys::Keymap::load(crate::keys::ALL, &file),
            file,
        }
    }

    /// Writes the file; nothing is written in screenshot runs.
    pub fn save(&mut self) {
        self.look.store(&mut self.file);
        self.file.set("show_sidebar", self.show_sidebar);
        self.file.set("every", self.every);
        self.file.set("everyone", self.everyone);
        self.file.set("ask_first", self.ask_first);
        self.file.set("tree", self.tree);
        self.ai.store(&mut self.file);
        self.keys.store(&mut self.file);
        if let Err(e) = self.file.save(PROGRAM) {
            eprintln!("{PROGRAM}: couldn't save the settings: {e}");
        }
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
