//! Rivet Long Shot's settings, kept in `~/.config/rivet-longshot/settings` as plain `key=value`
//! lines by `rivet_xdg::settings`, so keys this version doesn't know are written back as they
//! were. Checks (screenshot runs) never save.

use std::sync::atomic::AtomicBool;

use rivet_look::live::Appearance;

/// Blue, the accent before one was picked.
const ACCENT: [u8; 3] = [0x00, 0x84, 0xb8];

pub static NO_SAVE: AtomicBool = AtomicBool::new(false);

#[derive(Clone, Debug, rivet_app::Settings)]
#[settings(program = "rivet-longshot", words, hold = NO_SAVE)]
pub struct Settings {
    #[look(accent = ACCENT)]
    pub look: Appearance,
    /// The details panel is open.
    #[key("details")]
    pub details: bool,
    /// The strip of thumbnails along the bottom is shown.
    #[key("strip", default = true)]
    pub strip: bool,
    /// Seconds each picture stays up in a slideshow.
    #[key("slideshow_seconds", default = 5, range = 1..=600)]
    pub slideshow_seconds: u32,
    #[menubar]
    pub show_menubar: bool,
    /// The keys, with the person's own (`keys.ID=` lines).
    #[keys(crate::keys::ALL)]
    pub keys: rivet_look::keys::Keymap,
    /// What AI assistants may do with the app's tools: the AI Tools page.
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
