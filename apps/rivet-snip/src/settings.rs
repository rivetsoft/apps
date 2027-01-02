//! Rivet Snip's settings, kept in `~/.config/rivet-snip/settings` as plain `key=value` lines by
//! `rivet_xdg::settings`, so keys this version doesn't know are written back as they were.
//! Checks (screenshot runs) never save.

use std::sync::atomic::{AtomicBool, Ordering};

use rivet_look::live::Appearance;

pub const PROGRAM: &str = "rivet-snip";

/// Orange, the accent before one was picked.
const ACCENT: [u8; 3] = [0xe6, 0x61, 0x00];

pub static NO_SAVE: AtomicBool = AtomicBool::new(false);

#[derive(Clone, Debug)]
pub struct Settings {
    pub look: Appearance,
    /// Where Save puts a picture that didn't come from a file (empty: Screenshots in Pictures).
    pub save_dir: String,
    /// Close the window once the picture is on the clipboard.
    pub close_after_copy: bool,
    /// The colour and thickness last drawn with, by their place in the lists.
    pub color: usize,
    pub width: usize,
    pub show_menubar: bool,
    /// What Record last recorded: screen, window or region.
    pub record_target: String,
    pub record_microphone: bool,
    /// What the computer plays.
    pub record_computer: bool,
    /// WebM in place of MP4.
    pub record_webm: bool,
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
        Settings {
            look,
            save_dir: file.text_or("save_dir", ""),
            close_after_copy: file.flag("close_after_copy", false),
            color: file.value("color", 0),
            width: file.value("width", 1),
            show_menubar: rivet_menu::bar::shown(file.get(rivet_menu::bar::KEY), PROGRAM),
            record_target: file.text_or("record_target", "screen"),
            record_microphone: file.flag("record_microphone", false),
            record_computer: file.flag("record_computer_sound", false),
            record_webm: file.flag("record_webm", false),
            keys: rivet_look::keys::Keymap::load(crate::keys::ALL, &file),
            ai: rivet_tools::Switches::from_file(&file),
            file,
        }
    }

    /// The file's text with these settings in it.
    fn store(&mut self) {
        self.look.store(&mut self.file);
        self.file.set("save_dir", &self.save_dir);
        self.file.set("close_after_copy", self.close_after_copy);
        self.file.set("color", self.color);
        self.file.set("width", self.width);
        if self.file.get(rivet_menu::bar::KEY).is_some() || self.show_menubar != rivet_menu::bar::default_for(PROGRAM) {
            self.file.set(rivet_menu::bar::KEY, self.show_menubar);
        }
        self.file.set("record_target", &self.record_target);
        self.file.set("record_microphone", self.record_microphone);
        self.file.set("record_computer_sound", self.record_computer);
        self.file.set("record_webm", self.record_webm);
        self.keys.store(&mut self.file);
        self.ai.store(&mut self.file);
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
        let s = parse("theme=dark\naccent=#010203\nfollow_desktop_colors=false\ntext_size=14\nsave_dir=~/Pictures/Shots\nclose_after_copy=true\ncolor=4\nwidth=2\n");
        assert_eq!(s.look.mode, Mode::Dark);
        assert_eq!(s.look.accent, [1, 2, 3]);
        assert!(!s.look.follow_desktop_colors);
        assert_eq!(s.look.text_size, 14.0);
        assert_eq!(s.save_dir, "~/Pictures/Shots");
        assert!(s.close_after_copy);
        assert_eq!((s.color, s.width), (4, 2));
        assert!(!s.show_menubar);
    }

    #[test]
    fn a_new_file_starts_orange() {
        let s = parse("");
        assert_eq!(s.look.accent, ACCENT);
        assert_eq!(s.width, 1);
    }

    #[test]
    fn keys_it_doesnt_know_are_kept() {
        let mut s = parse("later_thing=1\nwidth=2\n");
        assert_eq!(s.width, 2);
        s.color = 3;
        s.store();
        let text = s.file.text();
        assert!(text.contains("later_thing=1"));
        assert_eq!(parse(&text).color, 3);
    }
}
