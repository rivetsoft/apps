//! Rivet Terminal's settings, kept in `~/.config/rivet-terminal/settings` as plain `key=value`
//! lines by `rivet_xdg::settings`, so keys this version doesn't know are kept. Checks
//! (screenshot runs) never save.

use std::path::PathBuf;

use rivet_look::live::Appearance;
use rivet_term::{CursorStyle, MAX_SCROLLBACK};

/// The accent before a person picks one: Terminal's own orange.
const ACCENT: [u8; 3] = [0xe6, 0x61, 0x00];

#[derive(Clone, Debug, PartialEq, rivet_app::Settings)]
#[settings(program = "rivet-terminal", words, reload)]
pub struct Settings {
    /// Style, light or dark, the accent, following the desktop's colors and the text size.
    #[look(accent = ACCENT)]
    pub look: Appearance,
    #[key("builtin_icons", default = rivet_look::icons::IconSet::default().is_rivet())]
    pub builtin_icons: bool,
    #[menubar]
    pub show_menubar: bool,
    /// The terminal's font (a monospace family; empty: the system's) and size.
    #[key("font")]
    pub font: String,
    #[key("font_size", default = 13.0f32, range = 6.0..=48.0)]
    pub font_size: f32,
    /// A colour scheme by name (empty: follow the app's colours).
    #[key("scheme")]
    pub scheme: String,
    #[key("cursor", with = cursor)]
    pub cursor: CursorStyle,
    #[key("bold_is_bright", default = true)]
    pub bold_is_bright: bool,
    /// Room around the text, in points.
    #[key("padding", default = 10.0f32, range = 0.0..=40.0)]
    pub padding: f32,
    /// Lines of scrollback.
    #[key("scrollback", default = 10_000, range = 100..=MAX_SCROLLBACK)]
    pub scrollback: usize,
    /// The program to start (empty: your login shell).
    #[key("shell")]
    pub shell: String,
    #[key("copy_on_select")]
    pub copy_on_select: bool,
    #[key("visual_bell", default = true)]
    pub visual_bell: bool,
    /// Ask before closing a tab or window where something is still running.
    #[key("confirm_close", default = true)]
    pub confirm_close: bool,
    /// Each action's keys, with the person's changes (`keys.ID=` lines).
    #[keys(crate::keys::ALL, ctrl_needs_shift)]
    pub keys: rivet_look::keys::Keymap,
    /// What AI assistants may do with the app's tools: the AI Tools page.
    #[ai]
    pub ai: rivet_tools::Switches,
    /// The file as it was read, so keys this version doesn't know are written back unchanged.
    #[file]
    pub(crate) file: rivet_app::settings::File,
}

fn path() -> PathBuf {
    rivet_xdg::settings::path(Settings::PROGRAM)
}

/// The settings that follow the person to other computers when settings sync is on. The shell
/// to run stays on each computer.
pub fn portable() -> burrow_bubble_client::settings::Portable {
    burrow_bubble_client::settings::Portable {
        app: Settings::PROGRAM,
        file: path(),
        keys: &["theme", "accent", "follow_desktop_colors", "style", "text_size", "builtin_icons", "show_menubar", "font", "font_size", "scheme", "cursor", "bold_is_bright", "padding", "scrollback", "copy_on_select", "visual_bell", "confirm_close"],
    }
}

/// The cursor's shape by name.
mod cursor {
    use rivet_app::settings::File;
    use rivet_term::CursorStyle;

    pub fn read(file: &File, key: &str) -> Option<CursorStyle> {
        file.get(key).map(CursorStyle::from_name)
    }

    pub fn write(cursor: &CursorStyle, file: &mut File, key: &str) {
        file.set(key, cursor.name());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_sane() {
        let s = Settings::default();
        assert_eq!(s.cursor, CursorStyle::Block);
        assert!(s.scrollback >= 1000 && s.font_size > 8.0);
        assert_eq!(s.look.accent, ACCENT);
        assert!(!s.show_menubar);
    }

    #[test]
    fn an_old_file_reads_as_it_did() {
        let f = rivet_xdg::settings::Settings::parse("theme=dark\naccent=#3584e4\nfollow_desktop_colors=false\nshow_menubar=true\nfont=Iosevka Term\nscrollback=50\ncursor=beam\nconfirm_close=false\n");
        let s = Settings::from_file(f);
        assert_eq!(s.look.mode, rivet_look::theme::Mode::Dark);
        assert_eq!(s.look.accent, [0x35, 0x84, 0xe4]);
        assert!(!s.look.follow_desktop_colors && s.show_menubar && !s.confirm_close);
        assert_eq!(s.font, "Iosevka Term");
        assert_eq!(s.scrollback, 100);
        assert_eq!(s.cursor, CursorStyle::Beam);
    }
}
