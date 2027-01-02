//! Rivet Reader's settings: `key=value` lines in `~/.config/rivet-reader/settings`, read and
//! written by `rivet_xdg::settings`, which keeps the keys this version doesn't know. The look
//! (`rivet_look::live::Appearance`) is kept under the keys every app uses.

use rivet_look::live::Appearance;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, rivet_app::Keyed)]
pub enum DarkPages {
    /// Dark pages when the desktop is dark.
    #[default]
    Auto,
    On,
    Off,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, rivet_app::Keyed)]
pub enum Side {
    #[default]
    Pages,
    Outline,
    Hidden,
}

#[derive(Clone, Debug, PartialEq, rivet_app::Settings)]
#[settings(program = "rivet-reader", words)]
pub struct Settings {
    #[key("view", default = true, with = view)]
    pub continuous: bool,
    #[key("dark_pages")]
    pub dark_pages: DarkPages,
    #[key("sidebar")]
    pub sidebar: Side,
    #[look]
    pub look: Appearance,
    /// The in-window menu bar; off by default, so the toolbar's menu button holds the menus.
    #[menubar]
    pub show_menubar: bool,
    /// The bar along the bottom with the page and the zoom; on by default.
    #[key("show_statusbar", default = true)]
    pub show_statusbar: bool,
    /// The keys, with the person's own (`keys.ID=` lines).
    #[keys(crate::keys::ALL)]
    pub keys: rivet_look::keys::Keymap,
    /// What AI assistants may use, on the AI Tools page (docs/app-tools.md).
    #[ai]
    pub ai: rivet_tools::Switches,
    /// The file as it was read, so keys this version doesn't know are written back unchanged.
    #[file]
    file: rivet_app::settings::File,
}

/// Pages one under the other ("continuous") or one at a time ("single").
mod view {
    use rivet_app::settings::File;

    pub fn read(file: &File, key: &str) -> Option<bool> {
        Some(file.get(key)? != "single")
    }

    pub fn write(continuous: &bool, file: &mut File, key: &str) {
        file.set(key, if *continuous { "continuous" } else { "single" });
    }
}

#[cfg(test)]
impl Settings {
    pub fn parse(text: &str) -> Settings {
        Settings::from_file(rivet_app::settings::File::parse(text))
    }

    /// The file as it is written, keys this version doesn't know included.
    pub fn text(&mut self) -> String {
        self.store();
        self.file.text()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip() {
        let mut s = Settings { continuous: false, dark_pages: DarkPages::On, sidebar: Side::Outline, show_statusbar: false, ..Settings::default() };
        let back = Settings::parse(&s.text());
        assert_eq!((back.continuous, back.dark_pages, back.sidebar, back.show_statusbar), (s.continuous, s.dark_pages, s.sidebar, s.show_statusbar));
        assert!(!Settings::parse("view=single\nsomething_new=1\n").continuous);
        assert!(Settings::parse("view=single\nsomething_new=1\n").text().contains("something_new=1"));
        let d = Settings::parse("");
        assert_eq!((d.continuous, d.dark_pages, d.sidebar, d.show_statusbar), (true, DarkPages::Auto, Side::Pages, true));
    }
}
