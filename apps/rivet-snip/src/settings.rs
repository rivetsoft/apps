//! Rivet Snip's settings, kept in `~/.config/rivet-snip/settings` as plain `key=value` lines by
//! `rivet_xdg::settings`, so keys this version doesn't know are written back as they were.
//! Checks (screenshot runs) never save.

use std::sync::atomic::AtomicBool;

use rivet_look::live::Appearance;

/// Orange, the accent before one was picked.
const ACCENT: [u8; 3] = [0xe6, 0x61, 0x00];

pub static NO_SAVE: AtomicBool = AtomicBool::new(false);

#[derive(Clone, Debug, rivet_app::Settings)]
#[settings(program = "rivet-snip", words, hold = NO_SAVE)]
pub struct Settings {
    #[look(accent = ACCENT)]
    pub look: Appearance,
    /// Where Save puts a picture that didn't come from a file (empty: Screenshots in Pictures).
    #[key("save_dir")]
    pub save_dir: String,
    /// Close the window once the picture is on the clipboard.
    #[key("close_after_copy")]
    pub close_after_copy: bool,
    /// The colour and thickness last drawn with, by their place in the lists.
    #[key("color")]
    pub color: usize,
    #[key("width", default = 1)]
    pub width: usize,
    #[menubar]
    pub show_menubar: bool,
    /// What Record last recorded: screen, window or region.
    #[key("record_target", default = "screen".to_string())]
    pub record_target: String,
    #[key("record_microphone")]
    pub record_microphone: bool,
    /// What the computer plays.
    #[key("record_computer_sound")]
    pub record_computer: bool,
    /// WebM in place of MP4.
    #[key("record_webm")]
    pub record_webm: bool,
    /// Each action's keys, the person's changes kept as `keys.ID=` lines.
    #[keys(crate::keys::ALL)]
    pub keys: rivet_look::keys::Keymap,
    /// What AI assistants may use, on the AI Tools page (docs/app-tools.md).
    #[ai]
    pub ai: rivet_tools::Switches,
    /// The file as it was read, so keys this version doesn't know are written back unchanged.
    #[file]
    file: rivet_app::settings::File,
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
