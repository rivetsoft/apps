//! Rivet Contacts' settings: `key=value` lines in `~/.config/rivet-contacts/settings`, read and
//! written by `rivet_xdg::settings`, so keys this version doesn't know are written back unchanged.
//! The look (`rivet_look::live::Appearance`) is kept under the keys every app uses. Screenshot runs
//! never save (`rivet_xdg::settings::hold`).

use std::path::PathBuf;

use rivet_look::live::Appearance;

pub const PROGRAM: &str = "rivet-contacts";

/// The accent before one is picked.
const ACCENT: [u8; 3] = [0xe0, 0x57, 0x3f];

#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    pub look: Appearance,
    pub show_sidebar: bool,
    /// The menu bar over the toolbar (off: the toolbar's menu button).
    pub show_menubar: bool,
    /// Group names with no one in them yet, so a new group stays until someone is added.
    pub groups: Vec<String>,
    /// Where the address books are (empty: Rivet's own folder).
    pub folder: String,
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
        let mut look = Appearance::load(&file);
        // Before the Appearance page, Contacts was dark until light was picked.
        if file.get("theme").is_none() {
            look.mode = rivet_look::theme::Mode::Dark;
        }
        // Earlier versions wrote the accent without its #, and orange was the accent before one was picked.
        look.accent = file.get("accent").and_then(parse_color).unwrap_or(ACCENT);
        Settings {
            look,
            show_sidebar: file.flag("show_sidebar", true),
            show_menubar: rivet_menu::bar::shown(file.get(rivet_menu::bar::KEY), PROGRAM),
            groups: file.text_or("groups", "").split(',').map(|g| g.trim().to_string()).filter(|g| !g.is_empty()).collect(),
            folder: file.text_or("folder", ""),
            file,
        }
    }

    pub fn save(&mut self) {
        self.look.store(&mut self.file);
        self.file.set("show_sidebar", self.show_sidebar);
        if self.file.get(rivet_menu::bar::KEY).is_some() || self.show_menubar != rivet_menu::bar::default_for(PROGRAM) {
            self.file.set(rivet_menu::bar::KEY, self.show_menubar);
        }
        self.file.set("groups", self.groups.join(","));
        self.file.set("folder", &self.folder);
        if let Err(e) = self.file.save(PROGRAM) {
            eprintln!("{PROGRAM}: couldn't save the settings: {e}");
        }
    }

    pub fn root(&self) -> PathBuf {
        if self.folder.is_empty() { rivet_card::default_root() } else { PathBuf::from(&self.folder) }
    }
}

fn parse_color(s: &str) -> Option<[u8; 3]> {
    let h = s.trim().trim_start_matches('#');
    if h.len() != 6 {
        return None;
    }
    let n = |i: usize| u8::from_str_radix(h.get(i..i + 2)?, 16).ok();
    Some([n(0)?, n(2)?, n(4)?])
}

#[cfg(test)]
mod tests {
    use super::*;
    use rivet_look::theme::Mode;

    fn parse(text: &str) -> Settings {
        Settings::from_file(rivet_xdg::settings::Settings::parse(text))
    }

    #[test]
    fn an_earlier_file_loads_with_its_values() {
        let s = parse("theme=light\naccent=010203\nfollow_desktop_colors=false\ntext_size=15\nshow_sidebar=false\ngroups=Friends,Work\nfolder=/tmp/books\n");
        assert_eq!(s.look.mode, Mode::Light);
        assert_eq!(s.look.accent, [1, 2, 3]);
        assert!(!s.look.follow_desktop_colors);
        assert_eq!(s.look.text_size, 15.0);
        assert!(!s.show_sidebar);
        assert_eq!(s.groups, vec!["Friends".to_string(), "Work".to_string()]);
        assert_eq!(s.folder, "/tmp/books");
        assert!(!s.show_menubar);
    }

    #[test]
    fn a_new_file_starts_dark_and_orange() {
        let s = parse("");
        assert_eq!(s.look.mode, Mode::Dark);
        assert_eq!(s.look.accent, ACCENT);
        assert_eq!(parse("accent=#010203\n").look.accent, [1, 2, 3]);
    }

    #[test]
    fn keys_it_doesnt_know_are_kept() {
        let mut s = parse("future=1\ntheme=dark\n");
        assert_eq!(s.look.mode, Mode::Dark);
        s.look.store(&mut s.file);
        s.file.set("show_sidebar", s.show_sidebar);
        assert!(s.file.text().contains("future=1"));
        assert_eq!(parse(&s.file.text()).look.mode, Mode::Dark);
    }
}
