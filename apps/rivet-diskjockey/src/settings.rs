//! Rivet Disk Jockey's settings: `key=value` lines in `~/.config/rivet-diskjockey/settings`, read and written
//! by `rivet_xdg::settings`. The look (`rivet_look::live::Appearance`) is kept under the keys every
//! app uses, and the keys the person changed as `keys.ID=` lines. To add a setting: a field here, a line in `from_file` and a line in `save`.

use rivet_look::live::Appearance;

pub const PROGRAM: &str = "rivet-diskjockey";

#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    pub look: Appearance,
    pub show_sidebar: bool,
    /// Read the drive back after writing an image, and compare.
    pub verify: bool,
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
        Settings { look: Appearance::load(&file), show_sidebar: file.flag("show_sidebar", true), verify: file.flag("verify", true), ai: rivet_tools::Switches::from_file(&file), keys: rivet_look::keys::Keymap::load(crate::keys::ALL, &file), file }
    }

    /// Writes the file; nothing is written in screenshot runs.
    pub fn save(&mut self) {
        self.look.store(&mut self.file);
        self.file.set("show_sidebar", self.show_sidebar);
        self.file.set("verify", self.verify);
        self.ai.store(&mut self.file);
        self.keys.store(&mut self.file);
        if let Err(e) = self.file.save(PROGRAM) {
            eprintln!("{PROGRAM}: couldn't save the settings: {e}");
        }
    }
}
