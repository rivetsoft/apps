//! Rivet Terminal's settings, kept in `~/.config/rivet-terminal/settings` as plain `key=value`
//! lines by `rivet_xdg::settings`, so keys this version doesn't know are kept. Checks
//! (screenshot runs) never save.

use std::path::PathBuf;

use rivet_look::live::Appearance;
use rivet_term::{CursorStyle, MAX_SCROLLBACK};

pub const PROGRAM: &str = "rivet-terminal";

/// The accent before a person picks one: Terminal's own orange.
const ACCENT: [u8; 3] = [0xe6, 0x61, 0x00];

#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    /// Style, light or dark, the accent, following the desktop's colors and the text size.
    pub look: Appearance,
    pub builtin_icons: bool,
    pub show_menubar: bool,
    /// The terminal's font (a monospace family; empty: the system's) and size.
    pub font: String,
    pub font_size: f32,
    /// A colour scheme by name (empty: follow the app's colours).
    pub scheme: String,
    pub cursor: CursorStyle,
    pub bold_is_bright: bool,
    /// Room around the text, in points.
    pub padding: f32,
    /// Lines of scrollback.
    pub scrollback: usize,
    /// The program to start (empty: your login shell).
    pub shell: String,
    pub copy_on_select: bool,
    pub visual_bell: bool,
    /// Ask before closing a tab or window where something is still running.
    pub confirm_close: bool,
    /// Each action's keys, with the person's changes (`keys.ID=` lines).
    pub keys: rivet_look::keys::Keymap,
    /// What AI assistants may do with the app's tools: the AI Tools page.
    pub ai: rivet_tools::Switches,
}

impl Default for Settings {
    fn default() -> Self {
        Settings::from_file(&rivet_xdg::settings::Settings::default())
    }
}

fn path() -> PathBuf {
    rivet_xdg::settings::path(PROGRAM)
}

/// The settings that follow the person to other computers when settings sync is on. The shell
/// to run stays on each computer.
pub fn portable() -> burrow_bubble_client::settings::Portable {
    burrow_bubble_client::settings::Portable {
        app: PROGRAM,
        file: path(),
        keys: &["theme", "accent", "follow_desktop_colors", "style", "text_size", "builtin_icons", "show_menubar", "font", "font_size", "scheme", "cursor", "bold_is_bright", "padding", "scrollback", "copy_on_select", "visual_bell", "confirm_close"],
    }
}

impl Settings {
    pub fn load() -> Settings {
        Settings::from_file(&rivet_xdg::settings::Settings::load(PROGRAM))
    }

    fn from_file(f: &rivet_xdg::settings::Settings) -> Settings {
        let mut look = Appearance::load(f);
        if f.get("accent").is_none() {
            look.accent = ACCENT;
        }
        Settings {
            look,
            builtin_icons: f.flag("builtin_icons", rivet_look::icons::IconSet::default().is_rivet()),
            show_menubar: rivet_menu::bar::shown(f.get(rivet_menu::bar::KEY), PROGRAM),
            font: f.text_or("font", ""),
            font_size: f.value("font_size", 13.0f32).clamp(6.0, 48.0),
            scheme: f.text_or("scheme", ""),
            cursor: CursorStyle::from_name(f.get("cursor").unwrap_or("")),
            bold_is_bright: f.flag("bold_is_bright", true),
            padding: f.value("padding", 10.0f32).clamp(0.0, 40.0),
            scrollback: f.value("scrollback", 10_000usize).clamp(100, MAX_SCROLLBACK),
            shell: f.text_or("shell", ""),
            copy_on_select: f.flag("copy_on_select", false),
            visual_bell: f.flag("visual_bell", true),
            confirm_close: f.flag("confirm_close", true),
            keys: rivet_look::keys::Keymap::load(crate::keys::ALL, f).ctrl_needs_shift(),
            ai: rivet_tools::Switches::from_file(f),
        }
    }

    /// Writes every key into the file as it is on disk now, keeping the keys it doesn't know.
    /// Nothing is written in screenshot runs.
    pub fn save(&self) {
        let mut f = rivet_xdg::settings::Settings::load(PROGRAM);
        self.look.store(&mut f);
        f.set("builtin_icons", self.builtin_icons);
        f.set(rivet_menu::bar::KEY, self.show_menubar);
        f.set("font", &self.font);
        f.set("font_size", self.font_size);
        f.set("scheme", &self.scheme);
        f.set("cursor", self.cursor.name());
        f.set("bold_is_bright", self.bold_is_bright);
        f.set("padding", self.padding);
        f.set("scrollback", self.scrollback);
        f.set("shell", &self.shell);
        f.set("copy_on_select", self.copy_on_select);
        f.set("visual_bell", self.visual_bell);
        f.set("confirm_close", self.confirm_close);
        self.keys.store(&mut f);
        self.ai.store(&mut f);
        if let Err(e) = f.save(PROGRAM) {
            eprintln!("{PROGRAM}: couldn't save the settings: {e}");
        }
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
        let s = Settings::from_file(&f);
        assert_eq!(s.look.mode, rivet_look::theme::Mode::Dark);
        assert_eq!(s.look.accent, [0x35, 0x84, 0xe4]);
        assert!(!s.look.follow_desktop_colors && s.show_menubar && !s.confirm_close);
        assert_eq!(s.font, "Iosevka Term");
        assert_eq!(s.scrollback, 100);
        assert_eq!(s.cursor, CursorStyle::Beam);
    }
}
