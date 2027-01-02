//! Rivet Color's window settings, kept in `~/.config/rivet-color/settings` beside `format` by
//! `rivet_xdg::settings`, so keys this version doesn't know are written back as they were.
//! Checks (screenshot runs) never save.

use std::sync::atomic::Ordering;

use rivet_look::live::Appearance;

use crate::store::NO_SAVE;

pub const PROGRAM: &str = "rivet-color";

/// Pink, the accent before one could be picked.
const ACCENT: [u8; 3] = [0xd5, 0x3f, 0x8c];

#[derive(Clone, Debug)]
pub struct Settings {
    pub look: Appearance,
    pub show_menubar: bool,
    /// Each action's keys, the person's changes kept as `keys.ID=` lines.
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

    fn from_file(file: rivet_xdg::settings::Settings) -> Settings {
        let mut look = Appearance::load(&file);
        if file.get("accent").is_none() {
            look.accent = ACCENT;
        }
        Settings { look, show_menubar: rivet_menu::bar::shown(file.get(rivet_menu::bar::KEY), PROGRAM), keys: rivet_look::keys::Keymap::load(crate::keys::ALL, &file), ai: rivet_tools::Switches::from_file(&file), file }
    }

    fn store(&mut self) {
        self.look.store(&mut self.file);
        if self.file.get(rivet_menu::bar::KEY).is_some() || self.show_menubar != rivet_menu::bar::default_for(PROGRAM) {
            self.file.set(rivet_menu::bar::KEY, self.show_menubar);
        }
        self.keys.store(&mut self.file);
        self.ai.store(&mut self.file);
    }

    /// Save, read again first so the format written meanwhile (Copy as, or the panel) is kept.
    pub fn save(&mut self) {
        if NO_SAVE.load(Ordering::Relaxed) {
            return;
        }
        self.file = rivet_xdg::settings::Settings::load(PROGRAM);
        self.store();
        if let Err(e) = self.file.save(PROGRAM) {
            eprintln!("{PROGRAM}: {}", crate::t!("error-settings", error = e.to_string()));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rivet_look::theme::Mode;

    fn parse(text: &str) -> Settings {
        Settings::from_file(rivet_xdg::settings::Settings::parse(text))
    }

    #[test]
    fn an_earlier_file_follows_the_desktop_in_pink() {
        let s = parse("format=rgb\n");
        assert_eq!(s.look.mode, Mode::System);
        assert!(s.look.follow_desktop_colors);
        assert_eq!(s.look.accent, ACCENT);
        assert!(!s.show_menubar);
    }

    #[test]
    fn the_format_and_unknown_keys_are_kept() {
        let mut s = parse("format=oklch\nlater=1\ntheme=dark\n");
        assert_eq!(s.look.mode, Mode::Dark);
        s.look.mode = Mode::Light;
        s.store();
        let text = s.file.text();
        assert!(text.contains("format=oklch") && text.contains("later=1"));
        assert_eq!(parse(&text).look.mode, Mode::Light);
    }
}
