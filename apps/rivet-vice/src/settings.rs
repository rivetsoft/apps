//! Rivet Vice's settings: `key=value` lines in `~/.config/rivet-vice/settings`, read and written
//! by `rivet_xdg::settings`, which keeps the keys this version doesn't know. The look
//! (`rivet_look::live::Appearance`) is kept under the keys every app uses.

use rivet_look::live::Appearance;

pub const PROGRAM: &str = "rivet-vice";

#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    pub look: Appearance,
    /// The in-window menu bar; off by default, so the toolbar's menu button holds the menus.
    pub show_menubar: bool,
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
        let show_menubar = rivet_menu::bar::shown(file.get(rivet_menu::bar::KEY), PROGRAM);
        Settings { look: Appearance::load(&file), show_menubar, keys: rivet_look::keys::Keymap::load(crate::keys::ALL, &file), file }
    }

    pub fn save(&mut self) {
        self.look.store(&mut self.file);
        self.file.set(rivet_menu::bar::KEY, self.show_menubar);
        self.keys.store(&mut self.file);
        if let Err(e) = self.file.save(PROGRAM) {
            eprintln!("{PROGRAM}: {}", crate::t!("error-settings", error = e.to_string()));
        }
    }
}
