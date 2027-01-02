//! Rivet Reader's settings: `key=value` lines in `~/.config/rivet-reader/settings`, read and
//! written by `rivet_xdg::settings`, which keeps the keys this version doesn't know. The look
//! (`rivet_look::live::Appearance`) is kept under the keys every app uses.

use rivet_look::live::Appearance;

pub const PROGRAM: &str = "rivet-reader";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DarkPages {
    /// Dark pages when the desktop is dark.
    Auto,
    On,
    Off,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Pages,
    Outline,
    Hidden,
}

impl Side {
    pub fn key(self) -> &'static str {
        match self {
            Side::Pages => "pages",
            Side::Outline => "outline",
            Side::Hidden => "hidden",
        }
    }

    pub fn from_key(k: &str) -> Option<Side> {
        match k {
            "pages" => Some(Side::Pages),
            "outline" => Some(Side::Outline),
            "hidden" => Some(Side::Hidden),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    pub continuous: bool,
    pub dark_pages: DarkPages,
    pub sidebar: Side,
    pub look: Appearance,
    /// The in-window menu bar; off by default, so the toolbar's menu button holds the menus.
    pub show_menubar: bool,
    /// The bar along the bottom with the page and the zoom; on by default.
    pub show_statusbar: bool,
    /// The keys, with the person's own (`keys.ID=` lines).
    pub keys: rivet_look::keys::Keymap,
    /// What AI assistants may do with the app's tools: the AI Tools page.
    pub ai: rivet_tools::Switches,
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

    #[cfg(test)]
    pub fn parse(text: &str) -> Settings {
        Settings::from_file(rivet_xdg::settings::Settings::parse(text))
    }

    fn from_file(file: rivet_xdg::settings::Settings) -> Settings {
        let dark_pages = match file.get("dark_pages") {
            Some("on") => DarkPages::On,
            Some("off") => DarkPages::Off,
            _ => DarkPages::Auto,
        };
        Settings {
            continuous: file.get("view") != Some("single"),
            dark_pages,
            sidebar: file.get("sidebar").and_then(Side::from_key).unwrap_or(Side::Pages),
            look: Appearance::load(&file),
            show_menubar: rivet_menu::bar::shown(file.get(rivet_menu::bar::KEY), PROGRAM),
            show_statusbar: file.flag("show_statusbar", true),
            keys: rivet_look::keys::Keymap::load(crate::keys::ALL, &file),
            ai: rivet_tools::Switches::from_file(&file),
            file,
        }
    }

    /// The file as it is written, keys this version doesn't know included.
    #[cfg(test)]
    pub fn text(&mut self) -> String {
        self.store();
        self.file.text()
    }

    fn store(&mut self) {
        let dark = match self.dark_pages {
            DarkPages::Auto => "auto",
            DarkPages::On => "on",
            DarkPages::Off => "off",
        };
        self.file.set("view", if self.continuous { "continuous" } else { "single" });
        self.file.set("dark_pages", dark);
        self.file.set("sidebar", self.sidebar.key());
        self.look.store(&mut self.file);
        self.file.set(rivet_menu::bar::KEY, self.show_menubar);
        self.file.set("show_statusbar", self.show_statusbar);
        self.keys.store(&mut self.file);
        self.ai.store(&mut self.file);
    }

    pub fn save(&mut self) {
        self.store();
        if let Err(e) = self.file.save(PROGRAM) {
            eprintln!("{PROGRAM}: {}", crate::t!("error-settings", error = e.to_string()));
        }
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
