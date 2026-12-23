//! Rivet Edit's settings, kept in `~/.config/rivet-edit/settings` as plain `key=value` lines
//! by `rivet_xdg::settings`, so keys this version doesn't know are kept. Checks (screenshot
//! runs) never save.

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};

use rivet_look::live::Appearance;

pub const PROGRAM: &str = "rivet-edit";

/// The accent before a person picks one: Edit's own orange.
const ACCENT: [u8; 3] = [0xe6, 0x61, 0x00];

pub static NO_SAVE: AtomicBool = AtomicBool::new(false);

#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    /// Style, light or dark, the accent, following the desktop's colors and the text size.
    pub look: Appearance,
    /// What AI assistants may use, on the AI Tools page (docs/app-tools.md).
    pub ai: rivet_tools::Switches,
    pub builtin_icons: bool,
    /// Files and folders get Material Design icons in a colour per type (else the icon
    /// theme's).
    pub typed_icons: bool,
    pub show_menubar: bool,
    pub show_sidebar: bool,
    pub show_statusbar: bool,
    /// The terminal panel's height, as last dragged. It stays on each computer.
    pub terminal_height: f32,
    /// The code font (a monospace family; empty: the system's).
    pub code_font: String,
    pub code_size: f32,
    /// The space each line of code takes, as a multiple of the font's own (1.0: as the font
    /// sets it).
    pub line_height: f32,
    /// Spaces a Tab key puts in (or a tab's width, with `use_tabs`), for new files and files
    /// whose indentation can't be told.
    pub tab_width: usize,
    /// The Tab key puts in a tab rather than spaces (for new files and undetected ones).
    pub use_tabs: bool,
    /// Follow each file's own indentation (tabs or spaces, and how many).
    pub detect_indent: bool,
    /// Suggestions open as you type (Ctrl+Space always opens them).
    pub autocomplete: bool,
    /// Use the language's server (completion and errors) when one is installed.
    pub lsp: bool,
    /// Vim keys in the editor (Normal, Insert and Visual modes).
    pub vim_keys: bool,
    /// Save formats the file first, with a formatter plugin for its language.
    pub format_on_save: bool,
    pub word_wrap: bool,
    pub line_numbers: bool,
    /// The editor's color scheme by name (empty: follow the app's colors).
    pub code_scheme: String,
    /// Folders and files opened before, newest first.
    pub recent: Vec<PathBuf>,
    /// Each action's keys, with the person's changes (`keys.ID=` lines).
    pub keys: rivet_look::keys::Keymap,
}

impl Default for Settings {
    fn default() -> Self {
        Settings::from_file(&rivet_xdg::settings::Settings::default())
    }
}

fn path() -> PathBuf {
    rivet_xdg::settings::path(PROGRAM)
}

/// The settings that follow the person to other computers when settings sync is on. Recent
/// folders and files stay on each computer.
pub fn portable() -> burrow_bubble_client::settings::Portable {
    burrow_bubble_client::settings::Portable {
        app: PROGRAM,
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

const SEP: char = '\u{1f}';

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
            ai: rivet_tools::Switches::from_file(f),
            builtin_icons: f.flag("builtin_icons", rivet_look::icons::IconSet::default().is_rivet()),
            typed_icons: f.flag("typed_icons", true),
            show_menubar: rivet_menu::bar::shown(f.get(rivet_menu::bar::KEY), PROGRAM),
            show_sidebar: f.flag("show_sidebar", true),
            show_statusbar: f.flag("show_statusbar", true),
            terminal_height: f.value("terminal_height", 240.0f32).clamp(100.0, 2000.0),
            code_font: f.text_or("code_font", ""),
            code_size: f.value("code_size", 14.0f32).clamp(8.0, 32.0),
            line_height: f.value("line_height", 1.0f32).clamp(1.0, 2.0),
            tab_width: f.value("tab_width", 4usize).clamp(1, 8),
            use_tabs: f.flag("use_tabs", false),
            detect_indent: f.flag("detect_indent", true),
            autocomplete: f.flag("autocomplete", true),
            lsp: f.flag("lsp", true),
            vim_keys: f.flag("vim_keys", false),
            format_on_save: f.flag("format_on_save", false),
            word_wrap: f.flag("word_wrap", false),
            line_numbers: f.flag("line_numbers", true),
            code_scheme: f.text_or("code_scheme", ""),
            recent: f.get("recent").unwrap_or("").split(SEP).filter(|x| !x.is_empty()).map(PathBuf::from).collect(),
            keys: rivet_look::keys::Keymap::load(crate::keys::ALL, f),
        }
    }

    /// Writes every key into the file as it is on disk now, keeping the keys it doesn't know.
    pub fn save(&self) {
        if NO_SAVE.load(Ordering::Relaxed) {
            return;
        }
        let mut f = rivet_xdg::settings::Settings::load(PROGRAM);
        self.look.store(&mut f);
        self.ai.store(&mut f);
        f.set("builtin_icons", self.builtin_icons);
        f.set("typed_icons", self.typed_icons);
        f.set(rivet_menu::bar::KEY, self.show_menubar);
        f.set("show_sidebar", self.show_sidebar);
        f.set("show_statusbar", self.show_statusbar);
        f.set("terminal_height", self.terminal_height);
        f.set("code_font", &self.code_font);
        f.set("code_size", self.code_size);
        f.set("line_height", self.line_height);
        f.set("tab_width", self.tab_width);
        f.set("use_tabs", self.use_tabs);
        f.set("detect_indent", self.detect_indent);
        f.set("autocomplete", self.autocomplete);
        f.set("lsp", self.lsp);
        f.set("vim_keys", self.vim_keys);
        f.set("format_on_save", self.format_on_save);
        f.set("word_wrap", self.word_wrap);
        f.set("line_numbers", self.line_numbers);
        f.set("code_scheme", &self.code_scheme);
        f.set("recent", self.recent.iter().map(|p| p.to_string_lossy().replace(['\n', SEP], " ")).collect::<Vec<_>>().join(&SEP.to_string()));
        self.keys.store(&mut f);
        if let Err(e) = f.save(PROGRAM) {
            eprintln!("{PROGRAM}: couldn't save the settings: {e}");
        }
    }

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
        let s = Settings::from_file(&f);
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
        let mut s = Settings::from_file(&f);
        assert_eq!(s.keys.text(&crate::keys::SAVE_ALL), "Ctrl+Shift+S");
        s.keys.set(&crate::keys::SAVE_AS, Vec::new());
        let mut out = rivet_xdg::settings::Settings::default();
        s.keys.store(&mut out);
        assert_eq!(out.get("keys.save_as"), Some(""));
    }

    #[test]
    fn the_terminal_keeps_its_height() {
        assert_eq!(Settings::default().terminal_height, 240.0);
        let s = Settings::from_file(&rivet_xdg::settings::Settings::parse("terminal_height=312\n"));
        assert_eq!(s.terminal_height, 312.0);
        assert_eq!(Settings::from_file(&rivet_xdg::settings::Settings::parse("terminal_height=5\n")).terminal_height, 100.0);
        assert!(!portable().keys.contains(&"terminal_height"), "each computer keeps its own");
    }

    #[test]
    fn a_new_file_has_the_bar_and_the_orange() {
        let s = Settings::default();
        assert!(s.show_menubar);
        assert_eq!(s.look.accent, ACCENT);
    }
}
