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
        Settings { look: Appearance::load(&file), show_menubar, file }
    }

    pub fn save(&mut self) {
        self.look.store(&mut self.file);
        self.file.set(rivet_menu::bar::KEY, self.show_menubar);
        if let Err(e) = self.file.save(PROGRAM) {
            eprintln!("{PROGRAM}: couldn't save the settings: {e}");
        }
    }
}
