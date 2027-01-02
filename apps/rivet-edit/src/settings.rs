//! Rivet Edit's settings, kept in `~/.config/rivet-edit/settings` as plain `key=value` lines
//! by `rivet_xdg::settings`, so keys this version doesn't know are kept. Checks (screenshot
//! runs) never save.

use std::path::PathBuf;
use std::sync::atomic::AtomicBool;

use rivet_look::live::Appearance;

/// The accent before a person picks one: Edit's own orange.
const ACCENT: [u8; 3] = [0xe6, 0x61, 0x00];

pub static NO_SAVE: AtomicBool = AtomicBool::new(false);

#[derive(Clone, Debug, PartialEq, rivet_app::Settings)]
#[settings(program = "rivet-edit", words, reload, hold = NO_SAVE)]
pub struct Settings {
    /// Style, light or dark, the accent, following the desktop's colors and the text size.
    #[look(accent = ACCENT)]
    pub look: Appearance,
    /// What AI assistants may use, on the AI Tools page (docs/app-tools.md).
    #[ai]
    pub ai: rivet_tools::Switches,
    #[key("builtin_icons", default = rivet_look::icons::IconSet::default().is_rivet())]
    pub builtin_icons: bool,
    /// Files and folders get Material Design icons in a colour per type (else the icon
    /// theme's).
    #[key("typed_icons", default = true)]
    pub typed_icons: bool,
    #[menubar]
    pub show_menubar: bool,
    #[key("show_sidebar", default = true)]
    pub show_sidebar: bool,
    #[key("show_statusbar", default = true)]
    pub show_statusbar: bool,
    /// The terminal panel's height, as last dragged. It stays on each computer.
    #[key("terminal_height", default = 240.0f32, range = 100.0..=2000.0)]
    pub terminal_height: f32,
    /// The code font (a monospace family; empty: the system's).
    #[key("code_font")]
    pub code_font: String,
    #[key("code_size", default = 14.0f32, range = 8.0..=32.0)]
    pub code_size: f32,
    /// The space each line of code takes, as a multiple of the font's own (1.0: as the font
    /// sets it).
    #[key("line_height", default = 1.0f32, range = 1.0..=2.0)]
    pub line_height: f32,
    /// Spaces a Tab key puts in (or a tab's width, with `use_tabs`), for new files and files
    /// whose indentation can't be told.
    #[key("tab_width", default = 4, range = 1..=8)]
    pub tab_width: usize,
    /// The Tab key puts in a tab rather than spaces (for new files and undetected ones).
    #[key("use_tabs")]
    pub use_tabs: bool,
    /// Follow each file's own indentation (tabs or spaces, and how many).
    #[key("detect_indent", default = true)]
    pub detect_indent: bool,
    /// Suggestions open as you type (Ctrl+Space always opens them).
    #[key("autocomplete", default = true)]
    pub autocomplete: bool,
    /// Use the language's server (completion and errors) when one is installed.
    #[key("lsp", default = true)]
    pub lsp: bool,
    /// Vim keys in the editor (Normal, Insert and Visual modes).
    #[key("vim_keys")]
    pub vim_keys: bool,
    /// Save formats the file first, with a formatter plugin for its language.
    #[key("format_on_save")]
    pub format_on_save: bool,
    #[key("word_wrap")]
    pub word_wrap: bool,
    #[key("line_numbers", default = true)]
    pub line_numbers: bool,
    /// The editor's color scheme by name (empty: follow the app's colors).
    #[key("code_scheme")]
    pub code_scheme: String,
    /// Folders and files opened before, newest first.
    #[key("recent", with = rivet_app::settings::units)]
    pub recent: Vec<PathBuf>,
    /// Each action's keys, with the person's changes (`keys.ID=` lines).
    #[keys(crate::keys::ALL)]
    pub keys: rivet_look::keys::Keymap,
    /// The file as it was read, so keys this version doesn't know are written back unchanged.
    #[file]
    pub(crate) file: rivet_app::settings::File,
}

fn path() -> PathBuf {
    rivet_xdg::settings::path(Settings::PROGRAM)
}

/// The settings that follow the person to other computers when settings sync is on. Recent
/// folders and files stay on each computer.
pub fn portable() -> burrow_bubble_client::settings::Portable {
    burrow_bubble_client::settings::Portable {
        app: Settings::PROGRAM,
        file: path(),
        keys: &[
            "theme",
            "accent",
            "follow_desktop_colors",
            "style",
            "text_size",
            "builtin_icons",
            "typed_icons",
            "show_menubar",
            "show_sidebar",
            "show_statusbar",
            "code_font",
            "code_size",
            "line_height",
            "tab_width",
            "use_tabs",
            "detect_indent",
            "autocomplete",
            "lsp",
            "vim_keys",
            "format_on_save",
            "word_wrap",
            "line_numbers",
            "code_scheme",
            "ai_tools",
            "ai_tools_ask",
            "ai_tools_off",
        ],
    }
}

impl Settings {
    /// Remember a folder or file as opened most recently.
    pub fn remember(&mut self, p: PathBuf) {
        self.recent.retain(|x| *x != p);
        self.recent.insert(0, p);
        self.recent.truncate(12);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_old_file_reads_as_it_did() {
        let f = rivet_xdg::settings::Settings::parse("theme=light\naccent=#3584e4\nshow_menubar=false\ntab_width=2\nrecent=/a\u{1f}/b c\ncode_scheme=Nord\n");
        let s = Settings::from_file(f);
        assert_eq!(s.look.mode, rivet_look::theme::Mode::Light);
        assert_eq!(s.look.accent, [0x35, 0x84, 0xe4]);
        assert!(!s.show_menubar);
        assert_eq!(s.tab_width, 2);
        assert_eq!(s.recent, vec![PathBuf::from("/a"), PathBuf::from("/b c")]);
        assert_eq!(s.code_scheme, "Nord");
    }

    #[test]
    fn changed_keys_are_read_and_written() {
        let f = rivet_xdg::settings::Settings::parse("keys.save_all=Ctrl+Shift+S\n");
        let mut s = Settings::from_file(f);
        assert_eq!(s.keys.text(&crate::keys::SAVE_ALL), "Ctrl+Shift+S");
        s.keys.set(&crate::keys::SAVE_AS, Vec::new());
        let mut out = rivet_xdg::settings::Settings::default();
        s.keys.store(&mut out);
        assert_eq!(out.get("keys.save_as"), Some(""));
    }

    #[test]
    fn the_terminal_keeps_its_height() {
        assert_eq!(Settings::default().terminal_height, 240.0);
        let s = Settings::from_file(rivet_xdg::settings::Settings::parse("terminal_height=312\n"));
        assert_eq!(s.terminal_height, 312.0);
        assert_eq!(Settings::from_file(rivet_xdg::settings::Settings::parse("terminal_height=5\n")).terminal_height, 100.0);
        assert!(!portable().keys.contains(&"terminal_height"), "each computer keeps its own");
    }

    #[test]
    fn a_new_file_has_the_bar_and_the_orange() {
        let s = Settings::default();
        assert!(s.show_menubar);
        assert_eq!(s.look.accent, ACCENT);
    }
}
