//! Rivet Long Shot's settings, kept in `~/.config/rivet-longshot/settings` as plain `key=value`
//! lines by `rivet_xdg::settings`, so keys this version doesn't know are written back as they
//! were. Checks (screenshot runs) never save.

use std::sync::atomic::{AtomicBool, Ordering};

use rivet_look::live::Appearance;

pub const PROGRAM: &str = "rivet-longshot";

/// Blue, the accent before one was picked.
const ACCENT: [u8; 3] = [0x00, 0x84, 0xb8];

pub static NO_SAVE: AtomicBool = AtomicBool::new(false);

#[derive(Clone, Debug)]
pub struct Settings {
    pub look: Appearance,
    /// The details panel is open.
    pub details: bool,
    /// The strip of thumbnails along the bottom is shown.
    pub strip: bool,
    /// Seconds each picture stays up in a slideshow.
    pub slideshow_seconds: u32,
    pub show_menubar: bool,
    /// The keys, with the person's own (`keys.ID=` lines).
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
        let mut look = Appearance::load(&file);
        if file.get("accent").is_none() {
            look.accent = ACCENT;
        }
        Settings {
            look,
            details: file.flag("details", false),
            strip: file.flag("strip", true),
            slideshow_seconds: file.value("slideshow_seconds", 5u32).clamp(1, 600),
            show_menubar: rivet_menu::bar::shown(file.get(rivet_menu::bar::KEY), PROGRAM),
            keys: rivet_look::keys::Keymap::load(crate::keys::ALL, &file),
            file,
        }
    }

    fn store(&mut self) {
        self.look.store(&mut self.file);
        self.file.set("details", self.details);
        self.file.set("strip", self.strip);
        self.file.set("slideshow_seconds", self.slideshow_seconds);
        if self.file.get(rivet_menu::bar::KEY).is_some() || self.show_menubar != rivet_menu::bar::default_for(PROGRAM) {
            self.file.set(rivet_menu::bar::KEY, self.show_menubar);
        }
        self.keys.store(&mut self.file);
    }

    pub fn save(&mut self) {
        self.store();
        if NO_SAVE.load(Ordering::Relaxed) {
            return;
        }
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
    fn an_earlier_file_loads_with_its_values() {
        let s = parse("theme=dark\naccent=#010203\nfollow_desktop_colors=false\ntext_size=14\ndetails=true\nstrip=false\nslideshow_seconds=9\n");
        assert_eq!(s.look.mode, Mode::Dark);
        assert_eq!(s.look.accent, [1, 2, 3]);
        assert!(!s.look.follow_desktop_colors);
        assert_eq!(s.look.text_size, 14.0);
        assert!(s.details);
        assert!(!s.strip);
        assert_eq!(s.slideshow_seconds, 9);
        assert!(!s.show_menubar);
    }

    #[test]
    fn a_new_file_has_the_defaults() {
        let s = parse("unknown=1\n");
        assert_eq!(s.look.accent, ACCENT);
        assert!(!s.details && s.strip);
        assert_eq!(s.slideshow_seconds, 5);
    }

    #[test]
    fn keys_it_doesnt_know_are_kept() {
        let mut s = parse("unknown=1\nstrip=false\n");
        s.details = true;
        s.store();
        let text = s.file.text();
        assert!(text.contains("unknown=1"));
        let back = parse(&text);
        assert!(back.details && !back.strip);
    }
}
